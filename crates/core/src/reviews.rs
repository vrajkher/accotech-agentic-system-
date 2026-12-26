//! Decisions authorize one local report only. There is no external execution path.
use super::*;
use finance::Worksheet;
use serde::Deserialize;
use serde_json::{json, Value};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Submission {
    pub sheet: Worksheet,
    pub prior: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub ticket: String,
    pub fingerprint: String,
    pub approve: bool,
    pub note: String,
}

impl Context {
    async fn snapshot(&self, tx: &mut Tx, p: &Profile, w: &Worksheet) -> Result<String> {
        let (amount, source): (String, String) =
            sqlx::query_as("SELECT amount,source FROM ledger WHERE scope=? AND reference=?")
                .bind(&self.scope)
                .bind(&w.reference)
                .fetch_one(&mut **tx)
                .await?;
        let result = w.calculate(p, &amount, &source)?;
        Ok(serde_json::to_string(&json!({"sheet":w,
            "report":result,
            "client":p.client,
            "company":p.company,
            "operation":"release-local-report"}))?)
    }
    async fn expire_pending(&self, tx: &mut Tx) -> Result<()> {
        let expired:Vec<String>=sqlx::query_scalar("UPDATE reviews SET state='expired' WHERE scope=? AND state='pending' AND expires<=unixepoch() RETURNING ticket")
 .bind(&self.scope).fetch_all(&mut **tx).await?;
        for ticket in expired {
            self.audit(tx, "review.expired", &ticket).await?;
        }
        Ok(())
    }
    pub async fn submit_review(&self, request: Submission) -> Result<String> {
        let profile = self.profile().await?;
        let mut tx = self.begin("operator").await?;
        self.expire_pending(&mut tx).await?;
        let w = request.sheet;
        let snapshot = self.snapshot(&mut tx, &profile, &w).await?;
        let business = if w.kind == "invoice" {
            json!([
                "invoice",
                w.inputs["supplier"].to_lowercase(),
                w.inputs["invoice"].to_lowercase()
            ])
        } else {
            json!([w.kind, w.reference])
        };
        if let Some(prior) = &request.prior {
            sqlx::query("SELECT 1 FROM reviews WHERE scope=? AND ticket=? AND state IN ('returned','expired') AND kind=? AND reference=?")
 .bind(&self.scope).bind(prior).bind(&w.kind).bind(&w.reference).fetch_one(&mut *tx).await?;
        }
        let ticket = id();
        let fingerprint = digest(&format!("{}:{ticket}:{snapshot}", self.scope));
        sqlx::query("INSERT INTO reviews(scope,ticket,author,reference,kind,business_key,payload,fingerprint,prior,expires)
 VALUES(?,?,?,?,?,?,?,?,?,unixepoch()+86400)").bind(&self.scope).bind(&ticket).bind(&self.actor).bind(&w.reference).bind(&w.kind).bind(business.to_string()).bind(snapshot).bind(&fingerprint).bind(request.prior).execute(&mut *tx).await?;
        self.audit(
            &mut tx,
            "review.request",
            &format!("{ticket}/{fingerprint}"),
        )
        .await?;
        tx.commit().await?;
        Ok(ticket)
    }
    pub async fn decide(&self, d: &Decision) -> Result<Option<String>> {
        let profile = self.profile().await?;
        let mut tx = self.begin("reviewer").await?;
        ensure!(
            d.note.len() <= 512 && (d.approve || !d.note.trim().is_empty()),
            "return reason required"
        );
        let r=sqlx::query("SELECT payload,state,author,receipt,note,reviewer FROM reviews
 WHERE scope=? AND ticket=? AND fingerprint=? AND author!=? AND (state!='pending' OR expires>unixepoch())")
 .bind(&self.scope).bind(&d.ticket).bind(&d.fingerprint).bind(&self.actor).fetch_one(&mut *tx).await?;
        let state = if d.approve { "approved" } else { "returned" };
        if r.get::<&str, _>("state") == state {
            ensure!(
                r.get::<String, _>("reviewer") == self.actor
                    && r.get::<String, _>("note") == d.note,
                "different decision"
            );
            return Ok(r.get("receipt"));
        }
        ensure!(
            r.get::<&str, _>("state") == "pending",
            "decision already made"
        );
        let payload: String = r.get("payload");
        if d.approve {
            let data: Value = serde_json::from_str(&payload)?;
            let w: Worksheet = serde_json::from_value(data["sheet"].clone())?;
            let current = self.snapshot(&mut tx, &profile, &w).await?;
            ensure!(
                current == payload
                    && digest(&format!("{}:{}:{current}", self.scope, d.ticket)) == d.fingerprint,
                "stale evidence"
            );
        }
        let receipt = d.approve.then(id);
        let saved: Option<String> = sqlx::query_scalar(
            "UPDATE reviews SET state=?,reviewer=?,decided=unixepoch(),note=?,receipt=?
 WHERE scope=? AND ticket=? AND state='pending' AND expires>unixepoch() RETURNING receipt",
        )
        .bind(state)
        .bind(&self.actor)
        .bind(&d.note)
        .bind(&receipt)
        .bind(&self.scope)
        .bind(&d.ticket)
        .fetch_one(&mut *tx)
        .await?;
        ensure!(saved == receipt, "receipt mismatch");
        self.audit(
            &mut tx,
            &format!("review.{state}"),
            &format!("{}/{}", d.ticket, d.fingerprint),
        )
        .await?;
        tx.commit().await?;
        Ok(saved)
    }
    pub async fn reviews(&self) -> Result<Vec<Value>> {
        let mut tx = self.begin("").await?;
        let rows = sqlx::query("SELECT *,CASE WHEN state='pending' AND expires<=unixepoch() THEN 'expired' ELSE state END AS visible_state FROM reviews WHERE scope=? ORDER BY rowid DESC")
            .bind(&self.scope)
            .fetch_all(&mut *tx)
            .await?;
        let mut reports = vec![];
        for r in rows {
            let payload: Value = serde_json::from_str(r.get("payload"))?;
            reports.push(json!({"ticket":r.get::<String,_>("ticket"),
            "state":r.get::<String,_>("visible_state"),
            "fingerprint":r.get::<String,_>("fingerprint"),
            "created":r.get::<i64,_>("created"),
            "expires":r.get::<i64,_>("expires"),
            "note":r.get::<Option<String>,_>("note"),
            "receipt":r.get::<Option<String>,_>("receipt"),
            "prior":r.get::<Option<String>,_>("prior"),
            "reviewer":r.get::<Option<String>,_>("reviewer"),
            "author":r.get::<String,_>("author"),
            "decided":r.get::<Option<i64>,_>("decided"),
            "payload":payload}));
        }
        tx.commit().await?;
        Ok(reports)
    }
}
