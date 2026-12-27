//! A13 broker. Only SQLite-approved, live revisions may be returned to a caller.
use super::*;
use serde::Deserialize;

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum Kind {
    M01,
    M02,
    M03,
    M04,
    M05,
    M06,
    M07,
    M08,
    M09,
    M10,
    M11,
    M12,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub kind: Kind,
    pub key: String,
    pub summary: String,
    pub source: String,
    pub ttl_seconds: i64,
}
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Fact {
    pub key: String,
    pub revision: i64,
    pub summary: String,
    pub source: String,
    pub kind: String,
}
fn shared(kind: &str) -> bool {
    matches!(
        kind,
        "M03" | "M04" | "M05" | "M06" | "M08" | "M09" | "M11" | "M12"
    )
}
fn code(k: Kind) -> String {
    format!("{k:?}")
}
/// No credentials or storage access for workers. Stable document IDs allow replay.
pub trait Hindsight: Sync {
    fn retain(&self, bank: &str, document: &str, approved_summary: &str) -> Result<()>;
    fn recall(&self, bank: &str, query: &str) -> Result<Vec<String>>;
    fn revoke(&self, bank: &str, document: &str) -> Result<()>;
}
fn document(scope: &str, key: &str, rev: i64) -> String {
    digest(&format!("{scope}:{key}:{rev}"))
}
async fn queue(tx: &mut Tx, scope: &str, key: &str, rev: i64, op: &str) -> Result<()> {
    sqlx::query(
        r#"INSERT OR IGNORE INTO outbox(scope,key,revision,operation)
             SELECT scope,key,revision,?
             FROM facts
             WHERE scope=?
             AND key=?
             AND revision=?
             AND kind NOT IN ('M07','M10')
             AND (exportable=1 OR ?='retain')"#,
    )
    .bind(op)
    .bind(scope)
    .bind(key)
    .bind(rev)
    .bind(op)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
impl Context {
    pub async fn remember(&self, k: Kind, session: &str, value: &str, ttl: i64) -> Result<()> {
        ensure!(
            matches!(k, Kind::M01 | Kind::M02) && (1..=86400).contains(&ttl),
            "session policy"
        );
        let mut tx = self.begin("operator").await?;
        if matches!(k, Kind::M01) {
            sqlx::query(
                "SELECT 1 FROM jobs WHERE scope=? AND run=? AND state IN ('queued','running')",
            )
            .bind(&self.scope)
            .bind(session)
            .fetch_one(&mut *tx)
            .await?;
        }
        sqlx::query("INSERT OR REPLACE INTO transient VALUES(?,?,?,?,?,unixepoch()+?)")
            .bind(&self.scope)
            .bind(&self.actor)
            .bind(code(k))
            .bind(session)
            .bind(value)
            .bind(ttl)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn temporary(&self, k: Kind, session: &str) -> Result<Option<String>> {
        let mut tx = self.begin("operator").await?;
        let value = sqlx::query_scalar(
            r#"SELECT value
             FROM transient
             WHERE scope=?
             AND actor=?
             AND kind=?
             AND session=?
             AND expires>unixepoch()"#,
        )
        .bind(&self.scope)
        .bind(&self.actor)
        .bind(code(k))
        .bind(session)
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(value)
    }
    pub async fn propose(&self, d: &Draft) -> Result<i64> {
        ensure!(
            !matches!(d.kind, Kind::M01 | Kind::M02)
                && !d.key.trim().is_empty()
                && !d.source.trim().is_empty()
                && (1..=31536000).contains(&d.ttl_seconds),
            "invalid proposal"
        );
        ensure!(
            !d.summary.trim().is_empty()
                && d.summary.len() <= 512
                && !d.summary.contains(['\n', '\r']),
            "short summaries only"
        );
        let mut tx = self.begin("operator").await?;
        let rev: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(revision),0)+1 FROM facts WHERE scope=? AND key=?",
        )
        .bind(&self.scope)
        .bind(&d.key)
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query(r#"INSERT INTO facts(scope,key,revision,kind,summary,source,author,reviewer,expires,state) VALUES(?,?,?,?,?,?,?,NULL,unixepoch()+?,'draft')"#)
            .bind(&self.scope)
            .bind(&d.key)
            .bind(rev)
            .bind(code(d.kind))
            .bind(&d.summary)
            .bind(&d.source)
            .bind(&self.actor)
            .bind(d.ttl_seconds)
            .execute(&mut *tx)
            .await?;
        self.audit(&mut tx, "propose", &document(&self.scope, &d.key, rev))
            .await?;
        tx.commit().await?;
        Ok(rev)
    }
    pub async fn revisions(
        &self,
        key: &str,
    ) -> Result<Vec<(i64, String, Option<String>, String, String)>> {
        let mut tx = self.begin("reviewer").await?;
        let rows = sqlx::query_as(
            r#"SELECT revision,kind,summary,source,state
             FROM facts
             WHERE scope=?
             AND key=?
             ORDER BY revision DESC"#,
        )
        .bind(&self.scope)
        .bind(key)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(rows)
    }
    pub async fn approve(&self, key: &str, rev: i64) -> Result<()> {
        let mut tx = self.begin("reviewer").await?;
        let old: Option<i64> = sqlx::query_scalar(
            r#"UPDATE facts
             SET state='superseded'
             WHERE scope=?
             AND key=?
             AND state='approved'
             RETURNING revision"#,
        )
        .bind(&self.scope)
        .bind(key)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(previous) = old {
            queue(&mut tx, &self.scope, key, previous, "revoke").await?;
        }
        let kind: String = sqlx::query_scalar(
            r#"UPDATE facts
             SET state='approved',reviewer=?
             WHERE scope=?
             AND key=?
             AND revision=?
             AND state='draft'
             AND expires>unixepoch()
             AND revision=(SELECT MAX(revision)
             FROM facts
             WHERE scope=?
             AND key=?)
             RETURNING kind"#,
        )
        .bind(&self.actor)
        .bind(&self.scope)
        .bind(key)
        .bind(rev)
        .bind(&self.scope)
        .bind(key)
        .fetch_one(&mut *tx)
        .await?;
        let summary: String =
            sqlx::query_scalar("SELECT summary FROM facts WHERE scope=? AND key=? AND revision=?")
                .bind(&self.scope)
                .bind(key)
                .bind(rev)
                .fetch_one(&mut *tx)
                .await?;
        if shared(&kind)
            && summary.starts_with("SYNTHETIC ")
            && summary.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')
        {
            sqlx::query("UPDATE facts SET exportable=1 WHERE scope=? AND key=? AND revision=?")
                .bind(&self.scope)
                .bind(key)
                .bind(rev)
                .execute(&mut *tx)
                .await?;
            queue(&mut tx, &self.scope, key, rev, "retain").await?;
        }
        self.audit(&mut tx, "approve", &document(&self.scope, key, rev))
            .await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn revoke(&self, key: &str, rev: i64, erase: bool) -> Result<()> {
        let mut tx = self.begin("reviewer").await?;
        let r = sqlx::query(
            r#"UPDATE facts
             SET state='revoked',summary=CASE WHEN ? THEN NULL ELSE summary END
             WHERE scope=?
             AND key=?
             AND revision=?"#,
        )
        .bind(erase)
        .bind(&self.scope)
        .bind(key)
        .bind(rev)
        .execute(&mut *tx)
        .await?;
        ensure!(r.rows_affected() == 1, "unknown revision");
        queue(&mut tx, &self.scope, key, rev, "revoke").await?;
        self.audit(
            &mut tx,
            if erase { "purge" } else { "revoke" },
            &document(&self.scope, key, rev),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn recall(&self, query: &str, remote: Option<&dyn Hindsight>) -> Result<Vec<Fact>> {
        let role = self.profile().await?.role;
        ensure!(role == "operator" || role == "reviewer", "denied");
        let hints = remote
            .and_then(|r| r.recall(&self.scope, query).ok())
            .unwrap_or_default();
        self.filtered_recall(query, hints).await
    }
    pub(crate) async fn filtered_recall(
        &self,
        query: &str,
        hints: Vec<String>,
    ) -> Result<Vec<Fact>> {
        let rows = sqlx::query(
            r#"SELECT key,revision,summary,source,kind,exportable
             FROM facts
             WHERE scope=?
             AND state='approved'
             AND expires>unixepoch()
             ORDER BY rowid DESC"#,
        )
        .bind(&self.scope)
        .fetch_all(&self.db)
        .await?;
        let mut results = vec![];
        for row in rows {
            let f = Fact {
                key: row.get(0),
                revision: row.get(1),
                summary: row.get(2),
                source: row.get(3),
                kind: row.get(4),
            };
            let hit = row.get::<bool, _>(5)
                && shared(&f.kind)
                && hints.contains(&document(&self.scope, &f.key, f.revision));
            if hit || f.key == query || f.summary.to_lowercase().contains(&query.to_lowercase()) {
                results.push((!hit, f));
            }
        }
        results.sort_by_key(|(local, _)| *local);
        Ok(results.into_iter().take(5).map(|(_, f)| f).collect())
    }
    /// Advisory extract only. Reviewers explicitly propose any downstream change.
    pub async fn reflect(&self, query: &str) -> Result<String> {
        let facts = self.recall(query, None).await?;
        Ok(format!(
            "Draft for review\n{}",
            facts
                .iter()
                .map(|f| format!("{} [{} r{}]", f.summary, f.source, f.revision))
                .collect::<Vec<_>>()
                .join("\n")
        ))
    }
    pub async fn expire(&self) -> Result<()> {
        let mut tx = self.begin("reviewer").await?;
        sqlx::query("DELETE FROM transient WHERE scope=? AND expires<=unixepoch()")
            .bind(&self.scope)
            .execute(&mut *tx)
            .await?;
        let expired: Vec<(String, i64)> = sqlx::query_as(
            r#"UPDATE facts
             SET state='expired'
             WHERE scope=?
             AND expires<=unixepoch()
             AND state IN ('approved','draft')
             RETURNING key,revision"#,
        )
        .bind(&self.scope)
        .fetch_all(&mut *tx)
        .await?;
        for (k, v) in expired {
            queue(&mut tx, &self.scope, &k, v, "revoke").await?;
            self.audit(&mut tx, "expire", &document(&self.scope, &k, v))
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
    pub async fn sync_one(&self, remote: &dyn Hindsight) -> Result<bool> {
        self.expire().await?;
        let mut tx = self.begin("reviewer").await?;
        let row = sqlx::query(
            r#"SELECT seq,key,revision,operation,summary,state
             FROM outbox
             JOIN facts USING(scope,key,revision)
             WHERE scope=?
             ORDER BY seq LIMIT 1"#,
        )
        .bind(&self.scope)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(row) = row else { return Ok(false) };
        let doc = document(&self.scope, row.get(1), row.get(2));
        if row.get::<&str, _>(3) == "revoke" {
            remote.revoke(&self.scope, &doc)?;
        } else if row.get::<&str, _>(5) == "approved" {
            let summary: &str = row.get(4);
            // Only opt-in, reviewed synthetic labels may leave this local build.
            ensure!(
                summary.starts_with("SYNTHETIC ")
                    && summary.chars().all(|c| c.is_ascii_alphabetic() || c == ' '),
                "restricted summary"
            );
            remote.retain(&self.scope, &doc, summary)?;
        }
        sqlx::query("DELETE FROM outbox WHERE seq=?")
            .bind(row.get::<i64, _>(0))
            .execute(&mut *tx)
            .await?;
        self.audit(&mut tx, "memory_sync", &doc).await?;
        tx.commit().await?;
        Ok(true)
    }
}
