//! Immutable evidence with per-company, per-period duplicate and decision controls.
use super::*;
use serde_json::{json, Value};
use std::process::Stdio;
use tokio::{
    io::AsyncWriteExt,
    process::Command,
    sync::Semaphore,
    time::{timeout, Duration},
};
static WORKERS: Semaphore = Semaphore::const_new(2);
pub const LIMIT: usize = 8_000_000;
pub(super) fn checksum(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

async fn extract(bytes: &[u8], kind: &str, scope: &str, p: &Profile) -> Result<Value> {
    let _slot = WORKERS.try_acquire().map_err(|_| anyhow::anyhow!("busy"))?;
    let mut cmd = if let Some(worker) = std::env::var_os("ACCOTECH_DOCUMENT_WORKER") {
        Command::new(worker)
    } else {
        let mut c =
            Command::new(std::env::var_os("ACCOTECH_PYTHON").unwrap_or_else(|| "python3".into()));
        c.args(["-B", "workers/documents.py"]);
        c
    };
    cmd.env_clear();
    for name in [
        "PATH",
        "HOME",
        "SystemRoot",
        "TEMP",
        "TMP",
        "TMPDIR",
        "TESSDATA_PREFIX",
        "ACCOTECH_TESSERACT",
        "LANG",
    ] {
        if let Some(v) = std::env::var_os(name) {
            cmd.env(name, v);
        }
    }
    let mut child = cmd
        .args([kind, scope, &p.period, &p.currency])
        .env("OMP_THREAD_LIMIT", "1")
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| anyhow::anyhow!("worker missing"))?;
    let mut input = child.stdin.take().unwrap();
    let out = timeout(Duration::from_secs(70), async {
        input.write_all(bytes).await?;
        drop(input);
        child.wait_with_output().await
    })
    .await??;
    ensure!(out.status.code() != Some(3), "ocr unavailable");
    ensure!(
        out.status.success() && out.stdout.len() <= 4_000_000,
        "invalid file"
    );
    Ok(serde_json::from_slice(&out.stdout)?)
}

pub(super) fn fingerprint(scope: &str, id: &str, extraction: &str, graph: &str) -> String {
    digest(&format!(
        "{scope}/{id}/{}/{}",
        digest(extraction),
        digest(graph)
    ))
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub fingerprint: String,
    pub approve: bool,
    pub note: String,
}
impl Context {
    pub async fn import_document(&self, name: &str, bytes: &[u8]) -> Result<Value> {
        let p = self.profile().await?;
        ensure!(p.client == "synthetic" && p.role == "operator", "denied");
        ensure!(
            !bytes.is_empty()
                && bytes.len() <= LIMIT
                && name.len() <= 240
                && !name.contains(['/', '\\'])
                && !name.chars().any(char::is_control),
            "invalid file"
        );
        let kind = name
            .rsplit_once('.')
            .map(|v| v.1.to_lowercase())
            .unwrap_or_default();
        ensure!(
            matches!(
                kind.as_str(),
                "pdf" | "csv" | "xlsx" | "png" | "jpg" | "jpeg"
            ),
            "unsupported"
        );
        let id = checksum(bytes);
        let exists = sqlx::query("SELECT 1 FROM documents WHERE scope=? AND id=?")
            .bind(&self.scope)
            .bind(&id)
            .fetch_optional(&self.db)
            .await?;
        if exists.is_some() {
            return Ok(json!({"id":id,"duplicate":true}));
        }
        let mut data = extract(bytes, &kind, &self.scope, &p).await?;
        let graph = data["rdf"]
            .take()
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("no graph"))?
            .to_owned();
        data.as_object_mut().unwrap().remove("rdf");
        let mut blocked = data["conforms"] != true;
        let records = data["records"]
            .as_array_mut()
            .ok_or_else(|| anyhow::anyhow!("missing records"))?;
        ensure!((1..=100).contains(&records.len()), "invalid records");
        let mut tx = self.begin("operator").await?;
        let existing = sqlx::query("SELECT 1 FROM documents WHERE scope=? AND id=?")
            .bind(&self.scope)
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await?;
        if existing.is_some() {
            return Ok(json!({"id":id,"duplicate":true}));
        }
        let mut keys = std::collections::HashSet::new();
        for record in records {
            let identity = record["identity"].take();
            let issues = record["issues"]
                .as_array_mut()
                .ok_or_else(|| anyhow::anyhow!("missing checks"))?;
            if let Some(key) = identity.as_str() {
                let conflict: Option<String> =
                    sqlx::query_scalar("SELECT id FROM document_keys WHERE scope=? AND business=?")
                        .bind(&self.scope)
                        .bind(key)
                        .fetch_optional(&mut *tx)
                        .await?;
                if let Some(other) = conflict {
                    issues.push(json!(format!("Duplicate candidate: {other}")))
                }
                if !keys.insert(key.to_owned()) {
                    issues.push(json!("Duplicate within this file"))
                }
            } else {
                issues.push(json!("Missing issuer or document number"))
            }
            blocked |= !issues.is_empty();
        }
        let extraction = serde_json::to_string(&data)?;
        let hash = fingerprint(&self.scope, &id, &extraction, &graph);
        let state = if blocked { "blocked" } else { "pending" };
        sqlx::query("INSERT INTO documents(scope,id,author,filename,original,extraction,graph,fingerprint,state) VALUES(?,?,?,?,?,?,?,?,?)")
 .bind(&self.scope).bind(&id).bind(&self.actor).bind(name).bind(bytes).bind(extraction).bind(graph).bind(hash).bind(state).execute(&mut *tx).await?;
        if !blocked {
            for key in keys {
                sqlx::query("INSERT INTO document_keys VALUES(?,?,?)")
                    .bind(&self.scope)
                    .bind(key)
                    .bind(&id)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        self.audit(&mut tx, "document.import", &id).await?;
        tx.commit().await?;
        Ok(json!({"id":id,"duplicate":false,"state":state}))
    }
    pub async fn documents(&self) -> Result<Vec<Value>> {
        self.profile().await?;
        let rows=sqlx::query("SELECT id,filename,state,created,json_array_length(extraction,'$.records') AS count FROM documents WHERE scope=? ORDER BY rowid DESC")
 .bind(&self.scope).fetch_all(&self.db).await?;
        Ok(rows.iter().map(|r|json!({"id":r.get::<String,_>("id"),"filename":r.get::<String,_>("filename"),"created":r.get::<i64,_>("created"),"state":r.get::<String,_>("state"),"count":r.get::<i64,_>("count")})).collect())
    }
    pub async fn document(&self, id: &str) -> Result<Value> {
        self.profile().await?;
        let row=sqlx::query("SELECT extraction,fingerprint,reviewer,note,decided,filename,state FROM documents WHERE scope=? AND id=?")
 .bind(&self.scope).bind(id).fetch_one(&self.db).await?;
        let body: Value = serde_json::from_str(row.get("extraction"))?;
        Ok(
            json!({"id":id,"data":body,"state":row.get::<String,_>("state"),"filename":row.get::<String,_>("filename"),
 "fingerprint":row.get::<String,_>("fingerprint"),"reviewer":row.get::<Option<String>,_>("reviewer"),
 "note":row.get::<Option<String>,_>("note"),"decided":row.get::<Option<i64>,_>("decided")}),
        )
    }
    pub async fn download(&self, id: &str, graph: bool) -> Result<Vec<u8>> {
        let mut tx = self.begin("").await?;
        let row=sqlx::query("SELECT original,graph,state,extraction,fingerprint FROM documents WHERE scope=? AND id=?")
 .bind(&self.scope).bind(id).fetch_one(&mut *tx).await?;
        let bytes: Vec<u8> = row.get("original");
        ensure!(checksum(&bytes) == id, "invalid source");
        let data = if graph {
            ensure!(
                row.get::<&str, _>("state") == "approved"
                    && row.get::<&str, _>("fingerprint")
                        == fingerprint(&self.scope, id, row.get("extraction"), row.get("graph")),
                "unapproved graph"
            );
            row.get::<String, _>("graph").into_bytes()
        } else {
            bytes
        };
        self.audit(
            &mut tx,
            if graph {
                "document.graph"
            } else {
                "document.original"
            },
            id,
        )
        .await?;
        tx.commit().await?;
        Ok(data)
    }
    pub async fn decide_document(&self, id: &str, d: Decision) -> Result<()> {
        ensure!(
            d.note.len() <= 512 && (d.approve || !d.note.trim().is_empty()),
            "reason required"
        );
        let mut tx = self.begin("reviewer").await?;
        let row=sqlx::query("SELECT original,extraction,graph,state FROM documents WHERE scope=? AND id=? AND fingerprint=? AND author!=? AND state IN ('pending','blocked')")
 .bind(&self.scope).bind(id).bind(&d.fingerprint).bind(&self.actor).fetch_one(&mut *tx).await?;
        ensure!(
            checksum(row.get("original")) == id
                && d.fingerprint
                    == fingerprint(&self.scope, id, row.get("extraction"), row.get("graph")),
            "changed evidence"
        );
        ensure!(
            !d.approve || row.get::<&str, _>("state") == "pending",
            "blocked"
        );
        let state = if d.approve { "approved" } else { "rejected" };
        sqlx::query("UPDATE documents SET state=?,reviewer=?,decided=unixepoch(),note=? WHERE scope=? AND id=?")
 .bind(state).bind(&self.actor).bind(d.note).bind(&self.scope).bind(id).execute(&mut *tx).await?;
        if !d.approve {
            sqlx::query("DELETE FROM document_keys WHERE scope=? AND id=?")
                .bind(&self.scope)
                .bind(id)
                .execute(&mut *tx)
                .await?;
        }
        self.audit(&mut tx, &format!("document.{state}"), id)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}
