//! OpenClaw credentials can only request a fixed read-only workflow or collect one reviewed reply.
use super::*;
use crate::planner::{Goal, Provider};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    channel: String,
    account: String,
    sender: String,
    conversation: String,
    thread: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    route: Route,
    refs: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    route: Route,
    event: String,
    action: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verdict {
    pub id: String,
    pub fingerprint: String,
    pub approve: bool,
}

fn valid_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 160 && s.trim() == s && !s.chars().any(char::is_control)
}
fn fingerprint(id: &str, binding: &str, raw: &str) -> String {
    digest(&format!("{id}/{binding}/{raw}"))
}

impl Context {
    /// Local provisioning only. No operator token is given to the channel runtime.
    pub async fn bind_channel(&self, b: Binding) -> Result<Value> {
        let profile = self.profile().await?;
        ensure!(profile.client == "synthetic", "synthetic scopes only");
        let route = b.route;
        ensure!(
            [
                &route.channel,
                &route.account,
                &route.sender,
                &route.conversation,
                &route.thread
            ]
            .iter()
            .all(|s| valid_id(s)),
            "bad route"
        );
        crate::analysis::plan(&profile, "validation", &b.refs, false)?;
        let mut tx = self.begin("operator").await?;
        for key in &b.refs {
            sqlx::query("SELECT 1 FROM ledger WHERE scope=? AND reference=?")
                .bind(&self.scope)
                .bind(key)
                .fetch_one(&mut *tx)
                .await?;
        }
        let binding = id();
        let token = format!("{}{}", id(), id());
        sqlx::query("INSERT INTO channel_bindings(id,scope,actor,route,token_hash,refs) VALUES(?,?,?,?,?,?)")
 .bind(&binding).bind(&self.scope).bind(&self.actor).bind(serde_json::to_string(&route)?).bind(digest(&token)).bind(serde_json::to_string(&b.refs)?).execute(&mut *tx).await?;
        self.audit(&mut tx, "channel.bind", &binding).await?;
        tx.commit().await?;
        Ok(json!({"binding":binding,"token":token}))
    }
    pub async fn unbind_channel(&self, binding: &str) -> Result<()> {
        let mut tx = self.begin("operator").await?;
        let n=sqlx::query("UPDATE channel_bindings SET enabled=0 WHERE id=? AND scope=? AND actor=? AND enabled=1")
 .bind(binding).bind(&self.scope).bind(&self.actor).execute(&mut *tx).await?;
        ensure!(n.rows_affected() == 1, "unknown binding");
        self.audit(&mut tx, "channel.revoke", binding).await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn inbox(&self) -> Result<Vec<Value>> {
        let mut tx = self.begin("").await?;
        let rows=sqlx::query("SELECT w.id,w.snapshot,w.fingerprint,w.receipt,w.expires,w.intent,
 CASE WHEN w.state IN ('rejected','handed_off') THEN w.state WHEN b.enabled=0 THEN 'revoked'
 WHEN w.expires<=unixepoch() THEN 'expired' ELSE w.state END AS status
 FROM channel_work w JOIN channel_bindings b ON b.id=w.binding WHERE b.scope=? ORDER BY w.rowid DESC")
 .bind(&self.scope).fetch_all(&mut *tx).await?;
        let mut list = vec![];
        for row in rows {
            let snapshot: Value =
                serde_json::from_str(row.get::<Option<&str>, _>("snapshot").unwrap_or("null"))?;
            list.push(json!({"id":row.get::<&str,_>("id"),"state":row.get::<&str,_>("status"),
 "snapshot":snapshot,"fingerprint":row.get::<Option<&str>,_>("fingerprint"),
 "receipt":row.get::<Option<&str>,_>("receipt"),"intent":row.get::<&str,_>("intent"),"expires":row.get::<i64,_>("expires")}));
        }
        tx.commit().await?;
        Ok(list)
    }
    pub async fn channel_decision(&self, v: Verdict) -> Result<()> {
        let mut tx = self.begin("reviewer").await?;
        let state = if v.approve { "approved" } else { "rejected" };
        let row = sqlx::query(
            "UPDATE channel_work SET reviewer=?,state=?,decided=unixepoch()
 WHERE id=? AND fingerprint=? AND state='review' AND expires>unixepoch()
 AND binding IN (SELECT id FROM channel_bindings WHERE scope=? AND enabled=1 AND actor!=?)
 RETURNING binding,snapshot",
        )
        .bind(&self.actor)
        .bind(state)
        .bind(&v.id)
        .bind(&v.fingerprint)
        .bind(&self.scope)
        .bind(&self.actor)
        .fetch_one(&mut *tx)
        .await?;
        ensure!(
            v.fingerprint == fingerprint(&v.id, row.get("binding"), row.get("snapshot")),
            "stale"
        );
        self.audit(&mut tx, &format!("channel.{state}"), &v.id)
            .await?;
        tx.commit().await?;
        Ok(())
    }
    async fn draft_reply(
        &self,
        run: &str,
        route: &Route,
        refs: Vec<String>,
        intent: &str,
    ) -> Result<String> {
        let plan = self
            .plan_goal(Goal {
                goal: intent.into(),
                run_id: run.into(),
                input_refs: refs.clone(),
                provider: Provider::Offline,
                consent: false,
            })
            .await?;
        self.submit(&plan.tasks).await?;
        let status = self.resume(run).await?;
        let raw = status
            .iter()
            .find(|r| r.0 == "report" && r.1 == "completed")
            .and_then(|r| r.3.as_ref())
            .ok_or_else(|| anyhow::anyhow!("missing report"))?;
        let result: Value = serde_json::from_str(raw)?;
        let report = &result["analysis"]["report"];
        ensure!(
            result["verified"] == true
                && report["verified_by"] == "A09"
                && result["source_refs"] == json!(refs),
            "missing verification"
        );
        let (facts, mode) = self.broker_recall("ledger").await?;
        let focus = if crate::hermes::enabled() {
            crate::hermes::advise(run, report, facts.len()).await?
        } else {
            "local".into()
        };
        let net = report["totals"]["net"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("missing total"))?;
        let p = self.profile().await?;
        let mut text = format!(
            "{} · {} · {} selected rows · Net {} {}",
            p.company,
            p.period,
            refs.len(),
            p.currency,
            net
        );
        if let Some(rows) = report["review_candidates"].as_array() {
            text.push_str(&format!(" · {} rows to review", rows.len()));
        }
        Ok(serde_json::to_string(
            &json!({"destination":route,"text":text,"report":report,"references":refs,"advice":focus,"memory":mode,"version":1}),
        )?)
    }
}

impl Store {
    pub async fn channel(&self, token: &str, event: Event) -> Result<Value> {
        ensure!(
            valid_id(&event.event)
                && matches!(event.action.as_str(), "summary" | "risk" | "collect"),
            "invalid command"
        );
        let route = serde_json::to_string(&event.route)?;
        let key = digest(&serde_json::to_string(&(
            &event.route.channel,
            &event.route.account,
            &event.event,
        ))?);
        let mut tx = self.0.begin_with("BEGIN IMMEDIATE").await?;
        let b=sqlx::query("SELECT b.id,b.scope,b.actor,b.refs FROM channel_bindings b JOIN membership m
 ON b.scope=m.scope AND b.actor=m.actor WHERE b.route=? AND b.token_hash=? AND b.enabled=1 AND m.role='operator'")
 .bind(route).bind(digest(token)).fetch_one(&mut *tx).await?;
        let binding: &str = b.get("id");
        let ctx = Context {
            db: self.0.clone(),
            scope: b.get("scope"),
            actor: b.get("actor"),
        };
        if event.action == "collect" {
            let receipt = id();
            let row = sqlx::query(
                "UPDATE channel_work SET state='handed_off',receipt=?
 WHERE event_key=? AND binding=? AND state='approved' AND expires>unixepoch()
 RETURNING snapshot,fingerprint,id",
            )
            .bind(&receipt)
            .bind(&key)
            .bind(binding)
            .fetch_one(&mut *tx)
            .await?;
            let raw: &str = row.get("snapshot");
            ensure!(
                fingerprint(row.get("id"), binding, raw) == row.get::<String, _>("fingerprint"),
                "changed"
            );
            let snapshot: Value = serde_json::from_str(raw)?;
            ensure!(
                snapshot["destination"] == json!(event.route),
                "wrong destination"
            );
            ctx.audit(
                &mut tx,
                "channel.handoff",
                &format!("{}/{}", row.get::<&str, _>("id"), receipt),
            )
            .await?;
            tx.commit().await?;
            return Ok(json!({"receipt":receipt,"text":snapshot["text"]}));
        }
        let run = format!("oc-{}", id());
        let inserted=sqlx::query("INSERT INTO channel_work(id,binding,event_key,intent,state,expires) VALUES(?,?,?,?,'queued',unixepoch()+3600)
 ON CONFLICT(event_key) DO NOTHING").bind(run).bind(binding).bind(&key).bind(&event.action).execute(&mut *tx).await?;
        let status = sqlx::query(
            "SELECT id,state FROM channel_work WHERE event_key=? AND binding=? AND intent=?",
        )
        .bind(&key)
        .bind(binding)
        .bind(&event.action)
        .fetch_one(&mut *tx)
        .await?;
        let run: &str = status.get("id");
        if inserted.rows_affected() == 1 {
            ctx.audit(&mut tx, "channel.receive", run).await?;
        }
        tx.commit().await?;
        Ok(json!({"id":run,"state":status.get::<&str,_>("state")}))
    }

    /// Dispatch each queued request once. An interrupted external call is never retried blindly.
    pub async fn dispatch_channel(&self) -> Result<bool> {
        let mut tx = self.0.begin_with("BEGIN IMMEDIATE").await?;
        let work = sqlx::query(
            "UPDATE channel_work SET state='preparing' WHERE id=(
 SELECT w.id FROM channel_work w JOIN channel_bindings b ON w.binding=b.id
 WHERE w.state='queued' AND w.expires>unixepoch() AND b.enabled=1 ORDER BY w.rowid LIMIT 1)
 RETURNING id,binding,intent",
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(w) = work else { return Ok(false) };
        let binding: &str = w.get("binding");
        let run: &str = w.get("id");
        let row = sqlx::query("SELECT * FROM channel_bindings WHERE id=?")
            .bind(binding)
            .fetch_one(&mut *tx)
            .await?;
        tx.commit().await?;
        let ctx = Context {
            db: self.0.clone(),
            scope: row.get("scope"),
            actor: row.get("actor"),
        };
        let route: Route = serde_json::from_str(row.get("route"))?;
        let refs: Vec<String> = serde_json::from_str(row.get("refs"))?;
        let draft = ctx.draft_reply(run, &route, refs, w.get("intent")).await;
        let mut tx = ctx.begin("operator").await?;
        let state = if draft.is_ok() { "review" } else { "blocked" };
        let payload = draft.ok();
        let fp = payload.as_ref().map(|s| fingerprint(run, binding, s));
        sqlx::query("UPDATE channel_work SET state=?,snapshot=?,fingerprint=? WHERE id=? AND state='preparing' AND binding IN (SELECT id FROM channel_bindings WHERE enabled=1)")
 .bind(state).bind(payload).bind(fp).bind(run).execute(&mut *tx).await?;
        ctx.audit(&mut tx, &format!("channel.{state}"), run).await?;
        tx.commit().await?;
        Ok(true)
    }
}
