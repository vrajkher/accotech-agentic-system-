use super::*;
use rust_decimal::Decimal;
impl Context {
    /// Import an immutable ledger reference with a source row, never post externally.
    pub async fn import_row(
        &self,
        reference: &str,
        amount: &str,
        currency: &str,
        source: &str,
    ) -> Result<()> {
        let value = Decimal::from_str_exact(amount)?;
        ensure!(
            !reference.trim().is_empty()
                && !source.trim().is_empty()
                && self.profile().await?.currency == currency,
            "invalid row"
        );
        let mut tx = self.begin("operator").await?;
        sqlx::query("INSERT INTO ledger VALUES(?,?,?,?)")
            .bind(&self.scope)
            .bind(reference)
            .bind(value.to_string())
            .bind(source)
            .execute(&mut *tx)
            .await?;
        self.audit(&mut tx, "import", reference).await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn ledger(&self) -> Result<Vec<(String, String, String)>> {
        self.profile().await?;
        Ok(sqlx::query_as(
            "SELECT reference,amount,source FROM ledger WHERE scope=? ORDER BY reference",
        )
        .bind(&self.scope)
        .fetch_all(&self.db)
        .await?)
    }
}
