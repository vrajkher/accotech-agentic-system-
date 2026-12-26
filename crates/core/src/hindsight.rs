//! Optional blocking transport. Run on a dedicated worker, never an Axum executor.
use super::*;
use serde_json::{json, Value};
use std::time::Duration;
pub struct LocalHindsight {
    agent: ureq::Agent,
    port: u16,
    credential: String,
}
impl LocalHindsight {
    pub fn new(port: u16, token: String) -> Self {
        let agent = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(5)))
            .build()
            .into();
        Self {
            agent,
            port,
            credential: token,
        }
    }
    fn url(&self, bank: &str) -> Result<String> {
        Uuid::parse_str(bank)?;
        Ok(format!(
            "http://127.0.0.1:{}/v1/default/banks/{bank}",
            self.port
        ))
    }
    fn post(&self, bank: &str, path: &str, body: Value) -> Result<Value> {
        let mut response = self
            .agent
            .post(format!("{}/{}", self.url(bank)?, path))
            .header("Authorization", format!("Bearer {}", self.credential))
            .send_json(body)?;
        ensure!(response.status().is_success(), "memory request failed");
        Ok(response.body_mut().read_json()?)
    }
}
impl memory::Hindsight for LocalHindsight {
    fn retain(&self, bank: &str, document: &str, summary: &str) -> Result<()> {
        let reply = self.post(
            bank,
            "memories",
            json!({"items":[{"content":summary,"document_id":document}],"async":false}),
        )?;
        ensure!(
            reply["success"] == true
                && reply["async"] == false
                && reply["bank_id"] == bank
                && reply["items_count"] == 1,
            "unconfirmed write"
        );
        Ok(())
    }
    fn recall(&self, bank: &str, query: &str) -> Result<Vec<String>> {
        ensure!(
            query.len() <= 128 && query.chars().all(|c| c.is_ascii_alphabetic() || c == ' '),
            "local only"
        );
        let reply = self.post(
            bank,
            "memories/recall",
            json!({"query":query,"max_tokens":512}),
        )?;
        Ok(reply["results"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("missing results"))?
            .iter()
            .filter_map(|r| r["document_id"].as_str().map(String::from))
            .collect())
    }
    fn revoke(&self, bank: &str, document: &str) -> Result<()> {
        ensure!(
            document.len() == 64 && document.chars().all(|c| c.is_ascii_hexdigit()),
            "bad document"
        );
        let r = self
            .agent
            .delete(format!("{}/documents/{document}", self.url(bank)?))
            .header("Authorization", format!("Bearer {}", self.credential))
            .call()?;
        ensure!(r.status().is_success(), "unconfirmed deletion");
        Ok(())
    }
}
