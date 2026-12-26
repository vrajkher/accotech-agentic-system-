use super::*;
use std::path::Path;
impl Context {
    /// Root is trusted server configuration, never a request parameter.
    pub async fn read_file(&self, root: &Path, name: &str) -> Result<Vec<u8>> {
        ensure!(
            Path::new(name).file_name() == Some(name.as_ref()),
            "invalid file name"
        );
        let dir = root.join(&self.scope);
        let path = dir.join(name);
        ensure!(
            !dir.is_symlink() && path.symlink_metadata()?.is_file(),
            "invalid file"
        );
        let mut tx = self.begin("operator").await?;
        let bytes = tokio::fs::read(path).await?;
        self.audit(&mut tx, "read_file", &digest(name)).await?;
        tx.commit().await?;
        Ok(bytes)
    }
}
