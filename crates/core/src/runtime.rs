//! A00 accepts bounded, explicitly delegated plans. No model interprets permissions.
use super::*;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::LazyLock;

#[derive(Deserialize, Serialize)]
pub struct Role {
    pub id: String,
    pub parent: Option<String>,
    pub goal: String,
    pub excluded: bool,
}
#[derive(Deserialize, Serialize)]
pub struct Catalogue {
    pub version: String,
    pub roles: Vec<Role>,
}
pub static CATALOGUE: LazyLock<Catalogue> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../agents/roles.json")).expect("reviewed catalogue")
});

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Task {
    pub schema_version: u8,
    pub goal_id: String,
    pub task_id: String,
    pub parent_task_id: Option<String>,
    pub run_id: String,
    pub client_id: String,
    pub company_id: String,
    pub period: String,
    pub from_agent: String,
    pub to_agent: String,
    pub capability: String,
    pub goal: String,
    pub input_refs: Vec<String>,
    pub permissions: Vec<String>,
    pub rule_version: String,
    pub max_attempts: u8,
    pub expected_output: String,
    #[serde(default)]
    pub depends_on: Vec<String>,
}
impl Task {
    fn dependencies(&self) -> impl Iterator<Item = &String> {
        self.depends_on.iter().chain(self.parent_task_id.iter())
    }
}
fn validate(tasks: &[Task], p: &Profile) -> Result<()> {
    ensure!((1..=64).contains(&tasks.len()), "plan size");
    let first = &tasks[0];
    ensure!(
        tasks.iter().map(|t| t.input_refs.len()).sum::<usize>() <= 3000,
        "input budget"
    );
    if tasks.iter().any(|t| t.capability != "inspect_refs") {
        return crate::analysis::validate(tasks, p);
    }
    let mut keys = HashSet::new();
    for t in tasks {
        ensure!(
            keys.insert(&t.task_id)
                && !t.task_id.is_empty()
                && !t.run_id.is_empty()
                && t.run_id == first.run_id
                && t.goal_id == first.goal_id,
            "invalid ids"
        );
        ensure!(
            t.client_id == p.client && t.company_id == p.company && t.period == p.period,
            "wrong scope"
        );
        ensure!(
            t.schema_version == 1
                && t.rule_version == CATALOGUE.version
                && (1..=3).contains(&t.max_attempts),
            "invalid policy"
        );
        ensure!(
            t.capability == "inspect_refs"
                && matches!(t.to_agent.as_str(), "A01" | "A01.01" | "A01.07")
                && !t.input_refs.is_empty()
                && t.expected_output == "reference_index"
                && t.permissions == ["read_scoped_documents"],
            "handler unavailable"
        );
        ensure!(
            CATALOGUE.roles.iter().any(|r| r.id == t.to_agent
                && !r.excluded
                && r.parent.as_ref() == Some(&t.from_agent)),
            "invalid delegation"
        );
        if let Some(parent) = &t.parent_task_id {
            ensure!(
                tasks.iter().any(|x| x.task_id == *parent
                    && x.to_agent == t.from_agent
                    && t.input_refs.iter().all(|i| x.input_refs.contains(i))),
                "child scope"
            );
        } else {
            ensure!(t.from_agent == "A00", "missing parent")
        }
    }
    let mut done = HashSet::new();
    while done.len() < tasks.len() {
        let n = done.len();
        for t in tasks {
            if t.dependencies().all(|d| done.contains(d)) {
                done.insert(t.task_id.clone());
            }
        }
        ensure!(done.len() > n, "cycle or unknown dependency");
    }
    Ok(())
}
pub struct Claim {
    task: Task,
    lease: String,
}
pub type Status = (String, String, i64, Option<String>);
impl Context {
    pub async fn submit(&self, tasks: &[Task]) -> Result<bool> {
        validate(tasks, &self.profile().await?)?;
        let mut tx = self.begin("operator").await?;
        let run = &tasks[0].run_id;
        let hash = digest(&serde_json::to_string(tasks)?);
        if let Some(existing) = sqlx::query_scalar::<_, String>(
            "SELECT fingerprint FROM runs WHERE scope=? AND run=? AND actor=?",
        )
        .bind(&self.scope)
        .bind(run)
        .bind(&self.actor)
        .fetch_optional(&mut *tx)
        .await?
        {
            ensure!(existing == hash, "conflicting replay");
            return Ok(false);
        }
        sqlx::query("INSERT INTO runs VALUES(?,?,?,?,unixepoch()+3600)")
            .bind(&self.scope)
            .bind(run)
            .bind(&self.actor)
            .bind(hash)
            .execute(&mut *tx)
            .await?;
        for t in tasks {
            for input in &t.input_refs {
                sqlx::query("SELECT 1 FROM ledger WHERE scope=? AND reference=?")
                    .bind(&self.scope)
                    .bind(input)
                    .fetch_one(&mut *tx)
                    .await?;
            }
            sqlx::query("INSERT INTO jobs(scope,run,task,envelope,max_attempts) VALUES(?,?,?,?,?)")
                .bind(&self.scope)
                .bind(run)
                .bind(&t.task_id)
                .bind(serde_json::to_string(t)?)
                .bind(t.max_attempts)
                .execute(&mut *tx)
                .await?;
        }
        for t in tasks {
            for parent in t.dependencies() {
                sqlx::query("INSERT OR IGNORE INTO dependencies VALUES(?,?,?,?)")
                    .bind(&self.scope)
                    .bind(run)
                    .bind(&t.task_id)
                    .bind(parent)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        self.audit(&mut tx, "submit", run).await?;
        tx.commit().await?;
        Ok(true)
    }
    pub async fn status(&self, run: &str) -> Result<Vec<Status>> {
        self.profile().await?;
        Ok(sqlx::query_as(
            "SELECT task,state,attempts,result FROM jobs WHERE scope=? AND run=? ORDER BY task",
        )
        .bind(&self.scope)
        .bind(run)
        .fetch_all(&self.db)
        .await?)
    }
    pub async fn cancel(&self, run: &str) -> Result<()> {
        let mut tx = self.begin("operator").await?;
        let r = sqlx::query(
            r#"UPDATE jobs
             SET state='cancelled',lease=NULL
             WHERE scope=?
             AND run=?
             AND state IN ('queued','running')"#,
        )
        .bind(&self.scope)
        .bind(run)
        .execute(&mut *tx)
        .await?;
        ensure!(r.rows_affected() > 0, "no active jobs");
        self.audit(&mut tx, "cancel", run).await?;
        tx.commit().await?;
        Ok(())
    }
    pub(crate) async fn claim(&self, run: &str) -> Result<Option<Claim>> {
        let mut tx = self.begin("operator").await?;
        let expired = sqlx::query(
            r#"UPDATE jobs
             SET state='failed',lease=NULL
             WHERE scope=?
             AND run=?
             AND state IN ('queued','running')
             AND ((attempts>=max_attempts
             AND until_time<=unixepoch()) OR EXISTS(SELECT 1
             FROM runs r
             WHERE r.scope=jobs.scope
             AND r.run=jobs.run
             AND expires<=unixepoch()))"#,
        )
        .bind(&self.scope)
        .bind(run)
        .execute(&mut *tx)
        .await?;
        if expired.rows_affected() > 0 {
            sqlx::query(
                r#"UPDATE jobs
             SET state='blocked',lease=NULL
             WHERE scope=?
             AND run=?
             AND state IN ('queued','running')"#,
            )
            .bind(&self.scope)
            .bind(run)
            .execute(&mut *tx)
            .await?;
            self.audit(&mut tx, "budget_exhausted", run).await?;
        }
        let lease = id();
        let result:Option<String>=sqlx::query_scalar(r#"UPDATE jobs SET state='running',lease=?,until_time=unixepoch()+30, attempts=attempts+1
 WHERE rowid=(SELECT j.rowid FROM jobs j JOIN runs r USING(scope,run)
 WHERE j.scope=? AND j.run=? AND r.actor=? AND (j.state='queued' OR (j.state='running' AND j.until_time<=unixepoch()))
 AND (SELECT COUNT(*) FROM jobs WHERE scope=j.scope AND state='running' AND until_time>unixepoch())<4
 AND NOT EXISTS (SELECT 1 FROM dependencies d JOIN jobs p ON p.scope=d.scope AND p.run=d.run AND p.task=d.parent
 WHERE d.scope=j.scope AND d.run=j.run AND d.task=j.task AND p.state!='completed')
 ORDER BY j.rowid LIMIT 1) RETURNING envelope"#).bind(&lease).bind(&self.scope).bind(run).bind(&self.actor).fetch_optional(&mut *tx).await?;
        let claim = if let Some(raw) = result {
            let task: Task = serde_json::from_str(&raw)?;
            self.audit(
                &mut tx,
                "claim",
                &serde_json::to_string(&(run, &task.task_id))?,
            )
            .await?;
            Some(Claim { task, lease })
        } else {
            None
        };
        tx.commit().await?;
        Ok(claim)
    }
    pub(crate) async fn execute(&self, c: Claim) -> Result<()> {
        use crate::adapters::{Evidence, IndependentVerifier};
        let t = c.task;
        let mut tx = self.begin("operator").await?;
        let mut refs = Vec::new();
        for input in &t.input_refs {
            let source: String =
                sqlx::query_scalar("SELECT source FROM ledger WHERE scope=? AND reference=?")
                    .bind(&self.scope)
                    .bind(input)
                    .fetch_one(&mut *tx)
                    .await?;
            refs.push(source)
        }
        let mut result = Evidence {
            run_id: t.run_id.clone(),
            task_id: t.task_id.clone(),
            source_refs: t.input_refs.clone(),
            output_refs: refs,
            status: "completed".into(),
            rule_version: t.rule_version.clone(),
            skill_version: "inspect_refs/1".into(),
            warnings: vec![],
            exceptions: vec![],
            usage: t.input_refs.len() as u64,
            verified: false,
            analysis: None,
        };
        ReferenceVerifier.verify(&t, &result)?;
        result.verified = true;
        if t.capability != "inspect_refs" {
            result.analysis = Some(self.analysis_step(&mut tx, &t, &result.output_refs).await?);
            result.verified = matches!(t.to_agent.as_str(), "A09" | "A12");
            result.skill_version = format!("{}/1", t.capability);
        }
        let done = sqlx::query(
            r#"UPDATE jobs
             SET state='completed',lease=NULL,result=?
             WHERE scope=?
             AND run=?
             AND task=?
             AND lease=?
             AND state='running'
             AND until_time>unixepoch()
             AND EXISTS(SELECT 1
             FROM runs r
             WHERE r.scope=jobs.scope
             AND r.run=jobs.run
             AND expires>unixepoch())"#,
        )
        .bind(serde_json::to_string(&result)?)
        .bind(&self.scope)
        .bind(&t.run_id)
        .bind(&t.task_id)
        .bind(c.lease)
        .execute(&mut *tx)
        .await?;
        ensure!(done.rows_affected() == 1, "stale lease");
        self.audit(
            &mut tx,
            "complete",
            &serde_json::to_string(&(&t.run_id, &t.task_id))?,
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn resume(&self, run: &str) -> Result<Vec<Status>> {
        let mut workers = tokio::task::JoinSet::new();
        for _ in 0..4 {
            let owner = self.clone();
            let run = run.to_string();
            workers.spawn(async move {
                while let Some(c) = owner.claim(&run).await? {
                    let lease=c.lease.clone();
                    if owner.execute(c).await.is_err(){
                        let mut tx=owner.begin("operator").await?;
                        let failed=sqlx::query("UPDATE jobs SET state='failed',lease=NULL WHERE scope=? AND run=? AND lease=? AND state='running'")
                        .bind(&owner.scope).bind(&run).bind(lease).execute(&mut *tx).await?;
                        if failed.rows_affected()>0{
                            sqlx::query("UPDATE jobs SET state='blocked',lease=NULL WHERE scope=? AND run=? AND state IN ('queued','running')")
                            .bind(&owner.scope).bind(&run).execute(&mut *tx).await?;
                            owner.audit(&mut tx,"verification_or_execution_failed",&run).await?;
                        }
                        tx.commit().await?;
                    }
                }
                Ok::<_, anyhow::Error>(())
            });
        }
        while let Some(result) = workers.join_next().await {
            result??;
        }
        self.status(run).await
    }
}
struct ReferenceVerifier;
impl crate::adapters::IndependentVerifier for ReferenceVerifier {
    fn verify(&self, t: &Task, e: &crate::adapters::Evidence) -> Result<()> {
        ensure!(
            t.task_id == e.task_id
                && t.run_id == e.run_id
                && e.source_refs == t.input_refs
                && e.output_refs.len() == t.input_refs.len()
                && e.output_refs.iter().all(|v| !v.trim().is_empty()),
            "invalid reference evidence"
        );
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexGoal {
    pub run_id: String,
    pub input_refs: Vec<String>,
}
impl Context {
    /// A00 produces a deterministic preview. Submission revalidates the full plan.
    pub async fn plan_index(&self, goal: IndexGoal) -> Result<Vec<Task>> {
        let p = self.profile().await?;
        ensure!(
            p.role == "operator" && (1..=992).contains(&goal.input_refs.len()),
            "invalid scope or budget"
        );
        let root = Task {
            schema_version: 1,
            goal_id: goal.run_id.clone(),
            run_id: goal.run_id,
            task_id: "source-index".into(),
            parent_task_id: None,
            client_id: p.client.clone(),
            company_id: p.company.clone(),
            period: p.period.clone(),
            from_agent: "A00".into(),
            to_agent: "A01".into(),
            capability: "inspect_refs".into(),
            goal: "Inspect scoped source references".into(),
            input_refs: goal.input_refs,
            permissions: vec!["read_scoped_documents".into()],
            rule_version: CATALOGUE.version.clone(),
            max_attempts: 3,
            expected_output: "reference_index".into(),
            depends_on: vec![],
        };
        let mut tasks = vec![root.clone()];
        let mut dependencies = vec![];
        for (i, chunk) in root.input_refs.chunks(16).enumerate() {
            let child = Task {
                task_id: format!("collect-{i}"),
                parent_task_id: Some(root.task_id.clone()),
                from_agent: "A01".into(),
                to_agent: "A01.01".into(),
                input_refs: chunk.to_vec(),
                ..root.clone()
            };
            dependencies.push(child.task_id.clone());
            tasks.push(child);
        }
        tasks.push(Task {
            task_id: "validate".into(),
            parent_task_id: Some(root.task_id.clone()),
            from_agent: "A01".into(),
            to_agent: "A01.07".into(),
            depends_on: dependencies,
            ..root
        });
        validate(&tasks, &p)?;
        Ok(tasks)
    }
}

impl Store {
    /// Recover only runs where at least one task was already claimed. Never start a preview.
    pub async fn recover_interrupted(&self) -> Result<usize> {
        let runs:Vec<(String,String,String)>=sqlx::query_as(
 "SELECT r.scope,r.actor,r.run FROM runs r
 JOIN membership m ON m.actor=r.actor AND m.scope=r.scope AND m.role='operator'
 WHERE EXISTS (SELECT 1 FROM jobs j WHERE j.scope=r.scope AND j.run=r.run AND j.attempts>0)
 AND EXISTS (SELECT 1 FROM jobs j WHERE j.scope=r.scope AND j.run=r.run AND j.state IN ('running','queued'))
 AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.scope=r.scope AND j.run=r.run AND j.state='running' AND j.until_time>unixepoch())
 ORDER BY r.expires LIMIT 16").fetch_all(&self.0).await?;
        let count = runs.len();
        for (scope, actor, run) in runs {
            let ctx = Context {
                scope,
                actor,
                db: self.0.clone(),
            };
            if ctx.resume(&run).await.is_err() {
                tracing::warn!("Interrupted run could not be resumed");
            }
        }
        Ok(count)
    }
}
