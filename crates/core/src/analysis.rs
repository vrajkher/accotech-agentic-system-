//! A00 constructs a closed set of read-only plans. The client cannot remove a check.
use super::*;
use crate::runtime::Task;
use rust_decimal::Decimal;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

pub(crate) fn plan(p: &Profile, run: &str, refs: &[String], risk: bool) -> Result<Vec<Task>> {
    ensure!(
        (1..=250).contains(&refs.len()) && refs.iter().collect::<HashSet<_>>().len() == refs.len(),
        "select distinct source rows"
    );
    let mut tasks = vec![];
    let mut add = |task: &str, agent: &str, cap: &str, needs: &[&str]| {
        tasks.push(Task {
            schema_version: 1,
            goal_id: run.into(),
            run_id: run.into(),
            task_id: task.into(),
            parent_task_id: None,
            client_id: p.client.clone(),
            company_id: p.company.clone(),
            period: p.period.clone(),
            from_agent: "A00".into(),
            to_agent: agent.into(),
            capability: cap.into(),
            goal: if risk {
                "Review ledger exceptions"
            } else {
                "Summarize ledger"
            }
            .into(),
            input_refs: refs.to_vec(),
            permissions: vec!["read_scoped_documents".into()],
            rule_version: "1.3".into(),
            max_attempts: 3,
            expected_output: cap.into(),
            depends_on: needs.iter().map(|s| s.to_string()).collect(),
        })
    };
    add("sources", "A01", "inspect_refs", &[]);
    add("totals", "A03", "ledger_totals", &["sources"]);
    if risk {
        add("exceptions", "A08", "ledger_exceptions", &["sources"]);
        add("verify", "A09", "verify_ledger", &["totals", "exceptions"])
    } else {
        add("verify", "A09", "verify_ledger", &["totals"])
    }
    add("report", "A12", "ledger_report", &["verify"]);
    tasks[0].expected_output = "reference_index".into();
    Ok(tasks)
}

pub(crate) fn validate(tasks: &[Task], p: &Profile) -> Result<()> {
    let t = &tasks[0];
    let expected = plan(
        p,
        &t.run_id,
        &t.input_refs,
        tasks.iter().any(|t| t.capability == "ledger_exceptions"),
    )?;
    ensure!(tasks == expected, "unexpected analysis plan");
    Ok(())
}

struct Entry {
    reference: String,
    amount: Decimal,
    source: String,
}
fn totals(rows: &[Entry]) -> Result<Value> {
    let mut positive = Decimal::ZERO;
    let mut negative = Decimal::ZERO;
    for r in rows {
        let acc = if r.amount.is_sign_negative() {
            &mut negative
        } else {
            &mut positive
        };
        *acc = acc
            .checked_add(r.amount)
            .ok_or_else(|| anyhow::anyhow!("overflow"))?;
    }
    Ok(json!({"rows":rows.len(),"positive":positive,"negative":negative,"net":positive+negative}))
}
fn exceptions(rows: &[Entry]) -> Value {
    let mut counts = BTreeMap::new();
    for r in rows {
        *counts.entry(&r.source).or_insert(0) += 1;
    }
    Value::Array(
        rows.iter()
            .filter_map(|r| {
                let mut reasons = vec![];
                if r.amount.is_zero() {
                    reasons.push("zero_amount")
                }
                if counts[&r.source] > 1 {
                    reasons.push("reused_source")
                }
                if reasons.is_empty() {
                    None
                } else {
                    Some(json!({"reference":r.reference,"reasons":reasons}))
                }
            })
            .collect(),
    )
}

async fn prior(tx: &mut Tx, scope: &str, t: &Task, name: &str) -> Result<Value> {
    let raw: String = sqlx::query_scalar(
        "SELECT result FROM jobs WHERE scope=? AND run=? AND task=? AND state='completed'",
    )
    .bind(scope)
    .bind(&t.run_id)
    .bind(name)
    .fetch_one(&mut **tx)
    .await?;
    let v: Value = serde_json::from_str(&raw)?;
    ensure!(
        v["run_id"] == t.run_id && v["task_id"] == name && v["source_refs"] == json!(t.input_refs),
        "handoff mismatch"
    );
    Ok(v)
}

impl Context {
    pub(crate) async fn analysis_step(
        &self,
        tx: &mut Tx,
        t: &Task,
        sources: &[String],
    ) -> Result<Value> {
        let currency: String = sqlx::query_scalar("SELECT currency FROM scope WHERE id=?")
            .bind(&self.scope)
            .fetch_one(&mut **tx)
            .await?;
        let mut rows = vec![];
        for (reference, source) in t.input_refs.iter().zip(sources) {
            let raw: String =
                sqlx::query_scalar("SELECT amount FROM ledger WHERE scope=? AND reference=?")
                    .bind(&self.scope)
                    .bind(reference)
                    .fetch_one(&mut **tx)
                    .await?;
            let amount = Decimal::from_str_exact(&raw)?;
            ensure!(
                amount.scale() <= 6 && amount.abs() <= Decimal::from(1_000_000_000_000_i64),
                "outside analysis precision"
            );
            rows.push(Entry {
                reference: reference.clone(),
                amount,
                source: source.clone(),
            })
        }
        let index = prior(tx, &self.scope, t, "sources").await?;
        ensure!(
            index["verified"] == true && index["output_refs"] == json!(sources),
            "source mismatch"
        );
        match t.capability.as_str() {
            "ledger_totals" => totals(&rows),
            "ledger_exceptions" => Ok(exceptions(&rows)),
            "verify_ledger" => {
                let left = prior(tx, &self.scope, t, "totals").await?;
                // Rebuild the control in source order rather than summing signed subtotals.
                let net: Decimal = rows.iter().map(|r| r.amount).sum();
                let debit: Decimal = rows.iter().map(|r| r.amount.max(Decimal::ZERO)).sum();
                let check = |k: &str, v: Decimal| -> bool {
                    left["analysis"][k]
                        .as_str()
                        .and_then(|n| Decimal::from_str_exact(n).ok())
                        == Some(v)
                };
                ensure!(
                    left["analysis"]["rows"] == rows.len()
                        && check("net", net)
                        && check("positive", debit)
                        && check("negative", net - debit),
                    "independent total failed"
                );
                let mut result =
                    json!({"currency":currency,"totals":left["analysis"],"verified_by":"A09"});
                if t.depends_on.iter().any(|d| d == "exceptions") {
                    let right = prior(tx, &self.scope, t, "exceptions").await?;
                    let mut findings = vec![];
                    for row in &rows {
                        let mut reasons = vec![];
                        if row.amount == Decimal::ZERO {
                            reasons.push("zero_amount")
                        }
                        if rows
                            .iter()
                            .any(|r| r.reference != row.reference && r.source == row.source)
                        {
                            reasons.push("reused_source")
                        }
                        if !reasons.is_empty() {
                            findings.push(json!({"reference":row.reference,"reasons":reasons}));
                        }
                    }
                    ensure!(
                        right["analysis"] == json!(findings),
                        "independent exception check failed"
                    );
                    result["review_candidates"] = json!(findings);
                }
                Ok(result)
            }
            "ledger_report" => {
                let decision = prior(tx, &self.scope, t, "verify").await?;
                ensure!(
                    decision["verified"] == true && decision["analysis"]["verified_by"] == "A09",
                    "verification required"
                );
                Ok(
                    json!({"report":decision["analysis"],"scope":"selected rows only","action":"read only"}),
                )
            }
            _ => anyhow::bail!("unavailable"),
        }
    }
}
