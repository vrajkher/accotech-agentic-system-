//! Trusted local service boundary. No caller-supplied scope in business operations.
use anyhow::{ensure, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::{sqlite::SqliteConnectOptions, Row, Sqlite, SqlitePool, Transaction};
use uuid::Uuid;
pub mod accounting;
pub mod gateway;
pub mod journals;
pub fn digest(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}
fn id() -> String {
    Uuid::new_v4().to_string()
}
#[derive(Clone)]
pub struct Store(SqlitePool);
#[derive(Clone)]
pub struct Context {
    db: SqlitePool,
    scope: String,
    actor: String,
}
type Tx = Transaction<'static, Sqlite>;
#[derive(Serialize, Debug)]
pub struct Profile {
    pub client: String,
    pub company: String,
    pub period: String,
    pub currency: String,
    pub role: String,
}

impl Store {
    pub async fn open(path: &str) -> Result<Self> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .foreign_keys(true);
        let db = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(if path == ":memory:" { 1 } else { 5 })
            .connect_with(options)
            .await?;
        sqlx::migrate!("../../migrations").run(&db).await?;
        Ok(Self(db))
    }
    /// Explicit local setup, never exposed over HTTP. Returns credentials once.
    pub async fn provision(
        &self,
        client: &str,
        company: &str,
        period: &str,
        currency: &str,
    ) -> Result<Vec<(String, String, String)>> {
        let valid = |v: &str| {
            !v.is_empty()
                && v.len() <= 64
                && v.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        };
        ensure!(
            valid(client)
                && valid(company)
                && currency.len() == 3
                && currency.bytes().all(|c| c.is_ascii_uppercase()),
            "invalid profile"
        );
        ensure!(
            period.len() == 7
                && period.as_bytes()[0..4].iter().all(u8::is_ascii_digit)
                && period.as_bytes()[4] == b'-'
                && matches!(
                    period.get(5..).and_then(|m| m.parse::<u8>().ok()),
                    Some(1..=12)
                ),
            "invalid period"
        );
        let mut tx = self.0.begin().await?;
        let scope = id();
        sqlx::query("INSERT INTO scope VALUES(?,?,?,?,?)")
            .bind(&scope)
            .bind(client)
            .bind(company)
            .bind(period)
            .bind(currency)
            .execute(&mut *tx)
            .await?;
        let mut issued = Vec::new();
        for role in ["operator", "reviewer", "reader"] {
            let actor = id();
            let token = format!("{}{}", id(), id());
            sqlx::query("INSERT INTO identity VALUES(?,?)")
                .bind(&actor)
                .bind(digest(&token))
                .execute(&mut *tx)
                .await?;
            sqlx::query("INSERT INTO membership VALUES(?,?,?)")
                .bind(&scope)
                .bind(&actor)
                .bind(role)
                .execute(&mut *tx)
                .await?;
            sqlx::query("INSERT INTO audit(scope,actor,action,evidence) VALUES(?,?,'provision',?)")
                .bind(&scope)
                .bind(actor)
                .bind(role)
                .execute(&mut *tx)
                .await?;
            issued.push((scope.clone(), role.into(), token));
        }
        tx.commit().await?;
        Ok(issued)
    }
    pub async fn authenticate(&self, scope: &str, token: &str) -> Result<Context> {
        let actor = sqlx::query_scalar(
            "SELECT id FROM identity JOIN membership ON actor=id WHERE scope=? AND token_hash=?",
        )
        .bind(scope)
        .bind(digest(token))
        .fetch_one(&self.0)
        .await?;
        Ok(Context {
            scope: scope.to_owned(),
            actor,
            db: self.0.clone(),
        })
    }
}
impl Context {
    pub async fn profile(&self) -> Result<Profile> {
        let r = sqlx::query(
            r#"SELECT client,company,period,currency,role
             FROM scope
             JOIN membership ON scope=id
             WHERE id=?
             AND actor=?"#,
        )
        .bind(&self.scope)
        .bind(&self.actor)
        .fetch_one(&self.db)
        .await?;
        Ok(Profile {
            client: r.get(0),
            company: r.get(1),
            period: r.get(2),
            currency: r.get(3),
            role: r.get(4),
        })
    }
    async fn begin(&self, role: &str) -> Result<Tx> {
        let mut tx = self.db.begin_with("BEGIN IMMEDIATE").await?;
        let current: String =
            sqlx::query_scalar("SELECT role FROM membership WHERE scope=? AND actor=?")
                .bind(&self.scope)
                .bind(&self.actor)
                .fetch_one(&mut *tx)
                .await?;
        ensure!(role.is_empty() || current == role, "access denied");
        Ok(tx)
    }
    async fn audit(&self, tx: &mut Tx, action: &str, evidence: &str) -> Result<()> {
        sqlx::query("INSERT INTO audit(scope,actor,action,evidence) VALUES(?,?,?,?)")
            .bind(&self.scope)
            .bind(&self.actor)
            .bind(action)
            .bind(evidence)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
    pub async fn history(&self) -> Result<Vec<(i64, String, String, String, i64)>> {
        self.profile().await?;
        Ok(sqlx::query_as(
            "SELECT seq,actor,action,evidence,recorded FROM audit WHERE scope=? ORDER BY seq",
        )
        .bind(&self.scope)
        .fetch_all(&self.db)
        .await?)
    }
}
pub mod adapters;
mod analysis;
pub mod channel;
pub mod documents;
pub mod finance;
pub mod hermes;
pub mod hindsight;
pub mod memory;
pub mod planner;
pub mod reviews;
pub mod runtime;
#[cfg(test)]
mod tests;
