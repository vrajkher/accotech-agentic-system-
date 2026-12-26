//! Models classify a goal only. A00 constructs and authorizes the entire graph locally.
use super::*;
use crate::adapters::ModelProvider;
use crate::runtime::{IndexGoal, Task};
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

const INSTRUCTION:&str="Classify the user's read-only request. Reply with a single word: index for source lookup, summary for ledger totals, risk for duplicate source or zero amount checks, unsupported for all other requests including bank reconciliation and writes.";
const RESERVE: i64 = 1024;
const OUTPUT: u32 = 64;
#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Offline,
    Local,
    OpenAI,
    DeepSeek,
}
impl Provider {
    fn name(self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::Local => "local",
            Self::OpenAI => "openai",
            Self::DeepSeek => "deepseek",
        }
    }
    fn remote(self) -> bool {
        matches!(self, Self::OpenAI | Self::DeepSeek)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Goal {
    pub run_id: String,
    pub input_refs: Vec<String>,
    pub goal: String,
    pub provider: Provider,
    #[serde(default)]
    pub consent: bool,
}
#[derive(Serialize)]
pub struct Preview {
    pub route: String,
    pub intent: String,
    pub tasks: Vec<Task>,
    pub usage: Option<Usage>,
}
#[derive(Serialize, sqlx::FromRow)]
pub struct Usage {
    run: String,
    provider: String,
    model: String,
    status: String,
    tokens: i64,
    micro_usd: i64,
    created: i64,
}

struct Config {
    url: String,
    model: String,
    secret: Option<String>,
    rate: i64,
}
impl Config {
    fn load(provider: Provider) -> Result<Self> {
        use std::env::var;
        let name = provider.name().to_uppercase();
        let model = var(format!("ACCOTECH_{name}_MODEL"))?;
        ensure!(
            !model.trim().is_empty() && model.len() <= 100,
            "model required"
        );
        if provider == Provider::Local {
            let port: u16 = var("ACCOTECH_LOCAL_PORT")?.parse()?;
            return Ok(Self {
                url: format!("http://127.0.0.1:{port}/v1/chat/completions"),
                model,
                secret: None,
                rate: 0,
            });
        }
        ensure!(provider.remote(), "invalid provider");
        let url = match provider {
            Provider::OpenAI => "https://api.openai.com/v1/chat/completions",
            _ => "https://api.deepseek.com/chat/completions",
        };
        let secret = var(format!("{name}_API_KEY"))?;
        let rate = var(format!("ACCOTECH_{name}_MICRO_USD_PER_1K"))?.parse()?;
        ensure!(
            !secret.trim().is_empty() && (1..=1_000_000_000).contains(&rate),
            "missing policy"
        );
        Ok(Self {
            url: url.into(),
            model,
            secret: Some(secret),
            rate,
        })
    }
}

impl ModelProvider for Config {
    fn generate(&self, goal: &str, budget: u32) -> Result<Value> {
        let client: ureq::Agent = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(12)))
            .build()
            .into();
        let mut req = client.post(&self.url);
        if let Some(key) = &self.secret {
            req = req.header("Authorization", format!("Bearer {key}"));
        }
        let mut body = json!({"model":self.model,"messages":[{"role":"system","content":INSTRUCTION},{"role":"user","content":goal}]});
        if self.url.starts_with("https://api.openai.com/") {
            body["max_completion_tokens"] = json!(budget)
        } else {
            body["max_tokens"] = json!(budget)
        }
        let mut response = req.send_json(body)?;
        ensure!(response.status().is_success(), "provider unavailable");
        Ok(response.body_mut().with_config().limit(65536).read_json()?)
    }
}

fn local_intent(text: &str) -> Result<Option<&'static str>> {
    let lower = text.to_lowercase();
    let words: Vec<_> = lower.split(|c: char| !c.is_alphanumeric()).collect();
    let has = |choices: &[&str]| words.iter().any(|w| choices.contains(w));
    ensure!(
        !has(&[
            "bank",
            "brs",
            "reconcile",
            "reconciliation",
            "pay",
            "post",
            "delete",
            "transfer",
            "approve",
            "send",
            "file",
            "write",
            "ignore",
            "not",
            "don"
        ]) && !lower.contains("બેંક"),
        "unsupported"
    );
    if has(&[
        "risk",
        "risks",
        "exceptions",
        "exception",
        "anomalies",
        "duplicate",
        "duplicates",
        "reused",
        "zero",
    ]) || lower.contains("જોખમ")
    {
        Ok(Some("risk"))
    } else if has(&[
        "summary",
        "summarize",
        "summarise",
        "sum",
        "total",
        "totals",
        "balance",
        "net",
    ]) || lower.contains("સરવાળો")
    {
        Ok(Some("summary"))
    } else if has(&["index", "source", "sources", "trace", "lookup"]) || lower.contains("સંદર્ભ")
    {
        Ok(Some("index"))
    } else {
        Ok(None)
    }
}
fn charge(tokens: i64, rate: i64) -> i64 {
    (tokens * rate + 999) / 1000
}
fn quota(key: &str, default: i64) -> Result<i64> {
    let v = std::env::var(key).map_or(Ok(default), |v| v.parse())?;
    ensure!((0..=1_000_000_000).contains(&v), "quota");
    Ok(v)
}

impl Context {
    pub async fn usage(&self) -> Result<Vec<Usage>> {
        self.profile().await?;
        Ok(sqlx::query_as("SELECT run,provider,model,status,tokens,micro_usd,created FROM model_usage WHERE scope=? ORDER BY rowid DESC LIMIT 100")
 .bind(&self.scope).fetch_all(&self.db).await?)
    }
    async fn reserve(&self, g: &Goal, config: &Config) -> Result<()> {
        let mut tx = self.begin("operator").await?;
        let (tokens,cost):(i64,i64)=sqlx::query_as("SELECT coalesce(sum(tokens),0),coalesce(sum(micro_usd),0) FROM model_usage WHERE scope=? AND created>unixepoch()-86400").bind(&self.scope).fetch_one(&mut *tx).await?;
        let hold = charge(RESERVE, config.rate);
        ensure!(
            tokens + RESERVE <= quota("ACCOTECH_DAILY_TOKENS", 8192)?
                && cost + hold <= quota("ACCOTECH_DAILY_MICRO_USD", 0)?,
            "budget exhausted"
        );
        let saved = sqlx::query(
            "INSERT INTO model_usage(scope,run,actor,provider,model,status,tokens,micro_usd)
 SELECT ?,?,?,?,?,'reserved',?,? WHERE NOT EXISTS(SELECT 1 FROM runs WHERE scope=? AND run=?)",
        )
        .bind(&self.scope)
        .bind(&g.run_id)
        .bind(&self.actor)
        .bind(g.provider.name())
        .bind(&config.model)
        .bind(RESERVE)
        .bind(hold)
        .bind(&self.scope)
        .bind(&g.run_id)
        .execute(&mut *tx)
        .await?;
        ensure!(saved.rows_affected() == 1, "id in use");
        self.audit(&mut tx, "model.reserve", &g.run_id).await?;
        tx.commit().await?;
        Ok(())
    }
    async fn classify(&self, g: &Goal) -> Result<(Option<String>, Usage)> {
        let config = Config::load(g.provider)?;
        self.reserve(g, &config).await?;
        let prompt = g.goal.clone();
        let rate = config.rate;
        let reply = tokio::task::spawn_blocking(move || config.generate(&prompt, OUTPUT))
            .await
            .ok()
            .and_then(Result::ok);
        let used = reply
            .as_ref()
            .and_then(|v| v["usage"]["total_tokens"].as_i64())
            .filter(|n| (1..=1_000_000).contains(n));
        let choice = reply.as_ref().and_then(|v| {
            let c = &v["choices"][0];
            if c["finish_reason"] != "stop"
                || !c["message"]["tool_calls"].is_null()
                || used? > RESERVE
            {
                return None;
            }
            match c["message"]["content"].as_str()?.trim() {
                k @ ("index" | "summary" | "risk" | "unsupported") => Some(k.to_owned()),
                _ => None,
            }
        });
        let tokens = used.unwrap_or(RESERVE);
        let status = match (&choice, used) {
            (Some(_), _) => "classified",
            (None, None) => "uncertain",
            _ => "invalid",
        };
        let mut tx = self.begin("operator").await?;
        let usage=sqlx::query_as("UPDATE model_usage SET status=?,tokens=?,micro_usd=? WHERE scope=? AND run=? AND status='reserved'
 RETURNING run,provider,model,status,tokens,micro_usd,created").bind(status).bind(tokens).bind(charge(tokens,rate)).bind(&self.scope).bind(&g.run_id).fetch_one(&mut *tx).await?;
        self.audit(&mut tx, &format!("model.{status}"), &g.run_id)
            .await?;
        tx.commit().await?;
        Ok((choice, usage))
    }
    pub async fn plan_goal(&self, g: Goal) -> Result<Preview> {
        let p = self.profile().await?;
        ensure!(
            p.role == "operator"
                && !g.goal.trim().is_empty()
                && g.goal.len() <= 512
                && (!g.provider.remote() || g.consent),
            "request not allowed"
        );
        ensure!(
            (1..=80).contains(&g.run_id.len())
                && g.run_id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)),
            "invalid id"
        );
        let offline = local_intent(&g.goal)?;
        crate::analysis::plan(&p, &g.run_id, &g.input_refs, false)?;
        for key in &g.input_refs {
            sqlx::query("SELECT 1 FROM ledger WHERE scope=? AND reference=?")
                .bind(&self.scope)
                .bind(key)
                .fetch_one(&self.db)
                .await?;
        }
        let mut route = g.provider.name().to_string();
        let (choice, usage) = if g.provider == Provider::Offline {
            (None, None)
        } else {
            let (choice, usage) = self.classify(&g).await?;
            if choice.is_none() {
                route = "offline fallback".into();
            }
            (choice, Some(usage))
        };
        let intent = choice
            .as_deref()
            .or(offline)
            .ok_or_else(|| anyhow::anyhow!("clarify goal"))?;
        let tasks = match intent {
            "index" => {
                self.plan_index(IndexGoal {
                    run_id: g.run_id,
                    input_refs: g.input_refs,
                })
                .await?
            }
            "summary" | "risk" => {
                crate::analysis::plan(&p, &g.run_id, &g.input_refs, intent == "risk")?
            }
            _ => anyhow::bail!("unsupported goal"),
        };
        Ok(Preview {
            route,
            intent: intent.into(),
            tasks,
            usage,
        })
    }
}

pub fn providers() -> Value {
    let mut out = vec![json!({"id":"offline","model":"Built-in rules","remote":false})];
    for provider in [Provider::Local, Provider::OpenAI, Provider::DeepSeek] {
        if let Ok(config) = Config::load(provider) {
            if !provider.remote() || quota("ACCOTECH_DAILY_MICRO_USD", 0).unwrap_or(0) > 0 {
                out.push(json!({"id":provider,"model":config.model,"remote":provider.remote()}));
            }
        }
    }
    json!(out)
}
