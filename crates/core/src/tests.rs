use super::*;
async fn setup() -> Result<(Store, Context, Context, Context)> {
    let db = Store::open(":memory:").await?;
    let a = db.provision("synthetic", "one", "2026-03", "INR").await?;
    let b = db.provision("synthetic", "two", "2026-03", "INR").await?;
    assert!(db.authenticate(&b[0].0, &a[0].2).await.is_err());
    let op = db.authenticate(&a[0].0, &a[0].2).await?;
    let reviewer = db.authenticate(&a[1].0, &a[1].2).await?;
    let other = db.authenticate(&b[0].0, &b[0].2).await?;
    Ok((db, op, reviewer, other))
}
#[tokio::test]
async fn isolation() -> Result<()> {
    let (db, a, r, b) = setup().await?;
    a.import_row("X", "10.00", "INR", "sheet/1").await?;
    b.import_row("X", "42", "INR", "sheet/1").await?;
    assert_eq!(r.ledger().await?[0].1, "10.00");
    assert_eq!(b.ledger().await?[0].1, "42");
    assert!(r.import_row("Y", "20", "INR", "s").await.is_err());
    assert!(a.import_row("Y", "20", "USD", "s").await.is_err());
    assert!(a.import_row("X", "10", "INR", "s").await.is_err());
    assert!(a
        .read_file(std::path::Path::new("."), "../secret")
        .await
        .is_err());
    assert_eq!(a.history().await?.len(), 4);
    assert!(sqlx::query("DELETE FROM audit")
        .execute(&db.0)
        .await
        .is_err());
    Ok(())
}
#[tokio::test]
async fn durable_runtime() -> Result<()> {
    use crate::runtime::*;
    let (_, a, r, b) = setup().await?;
    assert_eq!(
        CATALOGUE
            .roles
            .iter()
            .map(|r| &r.id)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        301
    );
    let mut plan: Vec<Task> = serde_json::from_str(include_str!("../../../examples/tasks.json"))?;
    let run = "synthetic-run";
    a.import_row("X", "1", "INR", "source/1").await?;
    let mut child = plan[0].clone();
    child.parent_task_id = Some("inspect".into());
    child.task_id = "child".into();
    child.from_agent = "A01".into();
    child.to_agent = "A01.01".into();
    plan.push(child);
    plan[0].depends_on.push("child".into());
    assert!(a.submit(&plan).await.is_err());
    plan[0].depends_on.clear();
    plan[1].to_agent = "A02".into();
    assert!(a.submit(&plan).await.is_err());
    plan[1].to_agent = "A01.01".into();
    assert!(r.submit(&plan).await.is_err());
    assert!(b.submit(&plan).await.is_err());
    assert!(a.submit(&plan).await?);
    assert!(!a.submit(&plan).await?);
    let stale = a.claim(run).await?.unwrap();
    assert!(a.claim(run).await?.is_none());
    sqlx::query("UPDATE jobs SET until_time=0")
        .execute(&a.db)
        .await?;
    let status = a.resume(run).await?;
    assert_eq!(status.len(), 2);
    assert!(status.iter().all(|t| t.1 == "completed"));
    assert!(a.execute(stale).await.is_err());
    assert_eq!(
        a.history()
            .await?
            .iter()
            .filter(|e| e.2 == "complete")
            .count(),
        2
    );
    assert!(b.status(run).await?.is_empty());
    plan[0].run_id = "cancel".into();
    a.submit(&plan[..1]).await?;
    let claim = a.claim("cancel").await?.unwrap();
    a.cancel("cancel").await?;
    assert!(a.execute(claim).await.is_err());
    Ok(())
}
#[tokio::test]
async fn memory_policy() -> Result<()> {
    use crate::memory::*;
    use std::sync::Mutex;
    #[derive(Default)]
    struct Mock(Mutex<Vec<String>>);
    impl Hindsight for Mock {
        fn retain(&self, _: &str, id: &str, _: &str) -> Result<()> {
            self.0.lock().unwrap().push(id.into());
            Ok(())
        }
        fn recall(&self, _: &str, _: &str) -> Result<Vec<String>> {
            Ok(self.0.lock().unwrap().clone())
        }
        fn revoke(&self, _: &str, id: &str) -> Result<()> {
            self.0.lock().unwrap().retain(|x| x != id);
            Ok(())
        }
    }
    let (_, a, r, b) = setup().await?;
    a.remember(Kind::M02, "s", "session", 60).await?;
    assert!(b.temporary(Kind::M02, "s").await?.is_none());
    let mut d = Draft {
        key: "sup".into(),
        kind: Kind::M08,
        summary: "SYNTHETIC Packaging".into(),
        source: "source/1".into(),
        ttl_seconds: 60,
    };
    let rev = a.propose(&d).await?;
    assert!(a.approve("sup", rev).await.is_err());
    assert!(a.recall("sup", None).await?.is_empty());
    r.approve("sup", rev).await?;
    let mock = Mock::default();
    assert!(r.sync_one(&mock).await?);
    assert!(!r.sync_one(&mock).await?);
    assert_eq!(a.recall("other", Some(&mock)).await?.len(), 1);
    assert!(b.recall("sup", Some(&mock)).await?.is_empty());
    d.summary = "SYNTHETIC Equipment".into();
    let next = a.propose(&d).await?;
    r.approve("sup", next).await?;
    assert!(a.recall("Packaging", Some(&mock)).await?.is_empty());
    assert_eq!(a.recall("sup", None).await?[0].summary, d.summary);
    assert!(a.reflect("sup").await?.contains("source/1"));
    r.revoke("sup", next, true).await?;
    assert!(a.recall("sup", Some(&mock)).await?.is_empty());
    assert!(r.revisions("sup").await?[0].2.is_none());
    while r.sync_one(&mock).await? {}
    assert!(mock.0.lock().unwrap().is_empty());
    let n = a.propose(&d).await?;
    r.approve("sup", n).await?;
    sqlx::query("UPDATE facts SET expires=0")
        .execute(&a.db)
        .await?;
    assert!(a.recall("sup", None).await?.is_empty());
    r.expire().await?;
    assert_eq!(r.revisions("sup").await?[0].4, "expired");
    Ok(())
}
#[tokio::test]
async fn a00_budget_and_working_memory() -> Result<()> {
    use memory::Kind;
    let (_, a, r, _) = setup().await?;
    let mut inputs = vec![];
    for i in 0..17 {
        let key = format!("source-{i}");
        a.import_row(&key, "2", "INR", &key).await?;
        inputs.push(key);
    }
    let goal = || runtime::IndexGoal {
        run_id: "fan".into(),
        input_refs: inputs.clone(),
    };
    assert!(r.plan_index(goal()).await.is_err());
    let mut plan = a.plan_index(goal()).await?;
    assert_eq!(plan.len(), 4);
    a.submit(&plan).await?;
    a.remember(Kind::M01, "fan", "temporary", 60).await?;
    let (left, right) = tokio::join!(a.resume("fan"), a.resume("fan"));
    left?;
    right?;
    assert!(a
        .status("fan")
        .await?
        .iter()
        .all(|s| s.1 == "completed" && s.2 == 1));
    assert!(a.temporary(Kind::M01, "fan").await?.is_none());
    for t in &mut plan {
        t.run_id = "limited".into();
        t.max_attempts = 1;
    }
    a.submit(&plan).await?;
    a.claim("limited").await?;
    sqlx::query("UPDATE jobs SET until_time=0 WHERE run='limited'")
        .execute(&a.db)
        .await?;
    let rows = a.resume("limited").await?;
    assert_eq!(rows.iter().filter(|s| s.1 == "blocked").count(), 3);
    Ok(())
}

#[tokio::test]
async fn retrieval_benchmark_v1() -> Result<()> {
    use memory::*;
    let (db, op, reviewer, unrelated) = setup().await?;
    let mut keys = Vec::new();
    for i in 0..50 {
        let key = format!("item-{i:03}");
        for version in ["prior", "current"] {
            let draft = Draft {
                key: key.clone(),
                kind: Kind::M08,
                summary: format!("{version} label {i}"),
                source: format!("fixture-v1/{i}"),
                ttl_seconds: 60,
            };
            let revision = op.propose(&draft).await?;
            reviewer.approve(&key, revision).await?;
        }
        keys.push(key);
    }
    let start = std::time::Instant::now();
    let mut hits = 0;
    for key in &keys {
        let facts = op.recall(key, None).await?;
        assert!(facts.iter().all(|f| f.revision == 2));
        hits += usize::from(facts.iter().any(|f| f.key == *key));
        assert!(unrelated.recall(key, None).await?.is_empty());
    }
    let elapsed = start.elapsed().as_micros();
    let size: i64 = sqlx::query_scalar(
        "SELECT page_count*page_size FROM pragma_page_count(),pragma_page_size()",
    )
    .fetch_one(&db.0)
    .await?;
    println!("SQLite v1: recall@5 {hits}/50, stale 0, leaks 0, {elapsed} us for 100 lookups, DB {size} bytes, zero model calls");
    assert_eq!(hits, keys.len());
    Ok(())
}

fn sample(i: usize) -> finance::Worksheet {
    let f = &finance::FORMS[i];
    finance::Worksheet {
        kind: f["kind"].as_str().unwrap().into(),
        reference: format!("src-{i}"),
        inputs: serde_json::from_value(f["inputs"].clone()).unwrap(),
    }
}
#[tokio::test]
async fn finance_controls() -> Result<()> {
    let (_, a, _, b) = setup().await?;
    let checks = [
        ("unit_cost", "20"),
        ("total_variance", "210"),
        ("total", "1180"),
        ("difference", "0"),
        ("closing_value", "440"),
        ("flexible", "11600"),
        ("profit", "500"),
        ("observed_net", "1100"),
        ("saving_if_purchased", "50"),
        ("outstanding", "600"),
        ("outstanding", "600"),
        ("checked_net", "8000"),
        ("fixture_tax", "180"),
        ("allocated", "500"),
        ("rd_auxiliary", "1000"),
    ];
    assert_eq!(finance::FORMS.len(), checks.len());
    for (i, (field, expected)) in checks.iter().enumerate() {
        let mut w = sample(i);
        let amount = finance::FORMS[i]["amount"].as_str().unwrap();
        a.import_row(&w.reference, amount, "INR", "test/1").await?;
        let result = a.preview(&w).await?;
        assert_eq!(result.findings[*field], *expected, "{}", w.kind);
        if i == 1 {
            assert_eq!(result.findings["price_effect"], "120");
            assert_eq!(result.findings["usage_effect"], "90");
        }
        assert!(b.preview(&w).await.is_err());
        assert!(w.calculate(&a.profile().await?, "0", "test").is_err());
        w.inputs.pop_first();
        assert!(a.preview(&w).await.is_err());
    }
    for (i, key, v) in [
        (0, "units", "0"),
        (0, "driver_hours", "0"),
        (2, "date", "2026-03-32"),
        (3, "credit", "10"),
        (12, "category", "unknown"),
        (13, "used_hours", "610"),
    ] {
        let mut w = sample(i);
        w.inputs.insert(key.into(), v.into());
        assert!(a.preview(&w).await.is_err());
    }
    Ok(())
}
#[test]
fn bom_controls() -> Result<()> {
    use finance::*;
    let mut items = serde_json::from_str::<std::collections::BTreeMap<String, Part>>(
        r#"{"a":{"unit":"pc","components":[{"item":"b","quantity":"2","unit":"pc"}]},"b":{"unit":"pc","components":[{"item":"c","quantity":"3","unit":"kg"}]},"c":{"unit":"kg","price":"4","components":[]}}"#,
    )?;
    assert_eq!(roll_up(&items, "a")?.to_string(), "24");
    items.get_mut("b").unwrap().unit = "kg".into();
    assert!(roll_up(&items, "a").is_err());
    items.get_mut("b").unwrap().unit = "pc".into();
    let c = items.get_mut("c").unwrap();
    c.price = None;
    c.components.push(Component {
        item: "a".into(),
        quantity: "1".into(),
        unit: "pc".into(),
    });
    assert!(roll_up(&items, "a").is_err());
    Ok(())
}
#[tokio::test]
async fn review_cycle() -> Result<()> {
    use crate::reviews::*;
    let (_, a, r, b) = setup().await?;
    a.import_row("src-0", "2000", "INR", "test").await?;
    let request = |prior| Submission {
        sheet: sample(0),
        prior,
    };
    let ticket = a.submit_review(request(None)).await?;
    assert!(a.submit_review(request(None)).await.is_err());
    assert!(b.reviews().await?.is_empty());
    let mut d = Decision {
        ticket: ticket.clone(),
        fingerprint: "bad".into(),
        approve: true,
        note: "".into(),
    };
    assert!(r.decide(&d).await.is_err());
    d.fingerprint = r.reviews().await?[0]["fingerprint"]
        .as_str()
        .unwrap()
        .into();
    assert!(a.decide(&d).await.is_err());
    d.approve = false;
    assert!(r.decide(&d).await.is_err());
    d.note = "Recheck".into();
    r.decide(&d).await?;
    d.ticket = a.submit_review(request(Some(ticket))).await?;
    d.approve = true;
    d.note.clear();
    assert!(r.decide(&d).await.is_err());
    d.fingerprint = r.reviews().await?[0]["fingerprint"]
        .as_str()
        .unwrap()
        .into();
    let receipt = r.decide(&d).await?;
    assert!(receipt.is_some());
    assert_eq!(receipt, r.decide(&d).await?);
    assert_eq!(
        a.history()
            .await?
            .iter()
            .filter(|e| e.2 == "review.approved")
            .count(),
        1
    );
    a.import_row("src-1", "1200", "INR", "variance").await?;
    d.ticket = a
        .submit_review(Submission {
            sheet: sample(1),
            prior: None,
        })
        .await?;
    d.fingerprint = a.reviews().await?[0]["fingerprint"]
        .as_str()
        .unwrap()
        .into();
    sqlx::query("UPDATE reviews SET expires=0 WHERE state='pending'")
        .execute(&a.db)
        .await?;
    assert!(r.decide(&d).await.is_err());
    assert_eq!(a.reviews().await?[0]["state"], "expired");
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scale_250_scopes() -> Result<()> {
    use std::time::Instant;
    let db = Store::open(":memory:").await?;
    let mut queue = tokio::task::JoinSet::new();
    let mut times = Vec::new();
    let start = Instant::now();
    for n in 0..250 {
        let db = db.clone();
        let queued = Instant::now();
        if queue.len() >= 8 {
            times.push(queue.join_next().await.unwrap()??);
        }
        queue.spawn(async move {
            let delay = queued.elapsed().as_micros();
            let name = format!("tenant-{n}");
            let creds = db.provision(&name, "shared", "2026-03", "INR").await?;
            let op = db.authenticate(&creds[0].0, &creds[0].2).await?;
            op.import_row("same", "1", "INR", &name).await?;
            let plan = op
                .plan_index(runtime::IndexGoal {
                    run_id: "same".into(),
                    input_refs: vec!["same".into()],
                })
                .await?;
            assert!(op.submit(&plan).await?);
            assert!(!op.submit(&plan).await?);
            let results = op.resume("same").await?;
            assert_eq!(results.len(), 3);
            for (_, state, count, evidence) in results {
                assert_eq!(state, "completed");
                assert_eq!(count, 1);
                let output: serde_json::Value = serde_json::from_str(&evidence.unwrap())?;
                assert_eq!(output["output_refs"], serde_json::json!([name]));
            }
            assert_eq!(
                op.history()
                    .await?
                    .iter()
                    .filter(|e| e.2 == "complete")
                    .count(),
                3
            );
            Ok::<_, anyhow::Error>(delay)
        });
    }
    while let Some(r) = queue.join_next().await {
        times.push(r??);
    }
    times.sort_unstable();
    assert_eq!(times.len(), 250);
    println!("250 synthetic clients, 750 tasks, 8 concurrent runs, {:?} elapsed, p95 dispatch delay {} us, 0 model calls",start.elapsed(),times[237]);
    Ok(())
}

#[tokio::test]
async fn agent_handoffs() -> Result<()> {
    use planner::{Goal, Provider};
    let (_, op, reviewer, b) = setup().await?;
    for (key, amount, source) in [
        ("a", "12.25", "doc1"),
        ("b", "-2.25", "doc2"),
        ("c", "0", "doc1"),
    ] {
        op.import_row(key, amount, "INR", source).await?;
    }
    let goal = |goal: &str, run: &str| Goal {
        goal: goal.into(),
        run_id: run.into(),
        input_refs: vec!["a".into(), "b".into(), "c".into()],
        provider: Provider::Offline,
        consent: false,
    };
    assert!(reviewer.plan_goal(goal("summary", "r")).await.is_err());
    assert!(b.plan_goal(goal("summary", "r")).await.is_err());
    for text in [
        "post the total",
        "bank reconciliation summary",
        "anything else",
    ] {
        assert!(op.plan_goal(goal(text, "r")).await.is_err());
    }
    let plan = op.plan_goal(goal("Find exceptions", "checked")).await?;
    assert_eq!(plan.intent, "risk");
    let mut unsafe_plan = plan.tasks.clone();
    unsafe_plan.remove(3);
    assert!(op.submit(&unsafe_plan).await.is_err());
    unsafe_plan = plan.tasks.clone();
    unsafe_plan[1].permissions.push("write".into());
    assert!(op.submit(&unsafe_plan).await.is_err());
    op.submit(&plan.tasks).await?;
    let results = op.resume("checked").await?;
    assert!(results.iter().all(|r| r.1 == "completed"));
    let report = results.iter().find(|r| r.0 == "report").unwrap();
    let evidence: serde_json::Value = serde_json::from_str(report.3.as_ref().unwrap())?;
    let out = &evidence["analysis"]["report"];
    assert_eq!(out["totals"]["net"], "10.00");
    assert_eq!(out["review_candidates"].as_array().unwrap().len(), 2);
    assert_eq!(out["verified_by"], "A09");
    let plan = op.plan_goal(goal("સરવાળો", "altered")).await?;
    op.submit(&plan.tasks).await?;
    for _ in 0..2 {
        op.execute(op.claim("altered").await?.unwrap()).await?;
    }
    sqlx::query("UPDATE jobs SET result=json_set(result,'$.analysis.net','999') WHERE task='totals' AND run='altered'").execute(&op.db).await?;
    let blocked = op.resume("altered").await?;
    assert!(blocked.iter().any(|r| r.0 == "verify" && r.1 == "failed"));
    assert!(blocked
        .iter()
        .any(|r| r.0 == "report" && r.1 == "blocked" && r.3.is_none()));
    Ok(())
}

#[tokio::test]
async fn recover_started_only() -> Result<()> {
    let (db, op, _, _) = setup().await?;
    op.import_row("X", "1", "INR", "fixture").await?;
    for name in ["unstarted", "crashed"] {
        let tasks = op
            .plan_index(runtime::IndexGoal {
                run_id: name.into(),
                input_refs: vec!["X".into()],
            })
            .await?;
        op.submit(&tasks).await?;
    }
    let old = op.claim("crashed").await?.unwrap();
    assert_eq!(db.recover_interrupted().await?, 0);
    sqlx::query("UPDATE jobs SET until_time=0 WHERE run='crashed'")
        .execute(&db.0)
        .await?;
    assert_eq!(db.recover_interrupted().await?, 1);
    assert!(op.execute(old).await.is_err());
    assert!(op
        .status("crashed")
        .await?
        .iter()
        .all(|r| r.1 == "completed"));
    assert!(op
        .status("unstarted")
        .await?
        .iter()
        .all(|r| r.1 == "queued"));
    assert_eq!(db.recover_interrupted().await?, 0);
    Ok(())
}
