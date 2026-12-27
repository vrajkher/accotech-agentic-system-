//! Optional, dedicated loopback Hermes profile. Only synthetic aggregate evidence crosses this boundary.
use super::*;
use serde_json::{json, Value};
use std::time::Duration;
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    run: String,
    source_digest: String,
    focus: String,
}
pub fn enabled() -> bool {
    std::env::var("ACCOTECH_HERMES").as_deref() == Ok("isolated")
}

pub async fn advise(run: &str, report: &Value, hints: usize) -> Result<String> {
    let port: u16 = std::env::var("HERMES_PORT")?.parse()?;
    let key = std::env::var("HERMES_API_KEY")?;
    ensure!(!key.trim().is_empty(), "missing key");
    let count = report["review_candidates"].as_array().map(Vec::len);
    let run = run.to_string();
    let evidence = json!({"totals":report["totals"],"currency":report["currency"],"flagged_rows":count,"approved_hint_count":hints});
    let hash = digest(&evidence.to_string());
    let expected = if count.is_some_and(|n| n > 0) {
        "review_sources"
    } else {
        "review_totals"
    };
    let endpoint = format!("http://127.0.0.1:{port}/v1");
    tokio::task::spawn_blocking(move || request(&endpoint, &key, run, evidence, hash, expected))
        .await?
}
fn request(
    endpoint: &str,
    key: &str,
    run: String,
    evidence: Value,
    hash: String,
    expected: &str,
) -> Result<String> {
    let client: ureq::Agent = ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let bearer = format!("Bearer {key}");
    let list: Value = client
        .get(format!("{endpoint}/toolsets"))
        .header("Authorization", &bearer)
        .call()?
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_json()?;
    ensure!(
        list["platform"] == "api_server"
            && list["data"]
                .as_array()
                .is_some_and(|arr| !arr.is_empty() && arr.iter().all(|v| v["enabled"] == false)),
        "unsafe Hermes toolsets"
    );
    let task = json!({"schema_version":1,"run":run,"task_id":"advice","from_agent":"A00","to_agent":"A10","permissions":[],"tools":[],"max_attempts":1,"source_digest":hash,"evidence":evidence});
    let body = json!({"model":"hermes-agent","stream":false,"max_tokens":160,"messages":[
 {"role":"system","content":"Return only a JSON object with run and source_digest copied exactly and focus set to review_sources if flagged_rows is positive, otherwise review_totals. No tools, actions, commentary or extra fields."},
 {"role":"user","content":task.to_string()}]});
    let response: Value = client
        .post(format!("{endpoint}/chat/completions"))
        .header("Authorization", bearer)
        .header("X-Hermes-Session-Id", format!("accotech-{run}"))
        .send_json(body)?
        .body_mut()
        .with_config()
        .limit(65536)
        .read_json()?;
    let choice = &response["choices"][0];
    ensure!(
        choice["finish_reason"] == "stop" && choice["message"]["tool_calls"].is_null(),
        "invalid response"
    );
    let draft: Draft = serde_json::from_str(choice["message"]["content"].as_str().unwrap_or(""))?;
    ensure!(
        draft.run == run && draft.source_digest == hash && draft.focus == expected,
        "unverified advice"
    );
    Ok(draft.focus)
}
