//! Optional adapter contracts. Implementations require explicit configuration.
use super::*;
use crate::runtime::Task;
#[derive(Serialize)]
pub struct Evidence {
    pub run_id: String,
    pub task_id: String,
    pub source_refs: Vec<String>,
    pub output_refs: Vec<String>,
    pub status: String,
    pub rule_version: String,
    pub skill_version: String,
    pub warnings: Vec<String>,
    pub exceptions: Vec<String>,
    pub usage: u64,
    pub verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analysis: Option<serde_json::Value>,
}
pub trait ModelProvider: Send + Sync {
    fn generate(&self, approved_context: &str, budget: u32) -> Result<serde_json::Value>;
}
pub trait Bridge: Send + Sync {
    fn version(&self) -> &str;
    fn healthy(&self) -> bool;
    fn cancel(&self, run: &str) -> Result<()>;
    fn status(&self, run: &str) -> Result<String>;
    fn evidence(&self, run: &str) -> Result<Vec<Evidence>>;
}
pub trait OpenClaw: Bridge {
    fn resolve(
        &self,
        channel: &str,
        account: &str,
        sender: &str,
        conversation: &str,
        event: &str,
    ) -> Result<String>;
}
pub trait Hermes: Bridge {
    fn execute(&self, assignment: &Task) -> Result<Evidence>;
}
pub trait IndependentVerifier {
    fn verify(&self, task: &Task, output: &Evidence) -> Result<()>;
}
