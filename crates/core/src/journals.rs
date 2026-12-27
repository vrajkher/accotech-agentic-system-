//! Local credit invoices only. Derive every amount from reviewed evidence.
use super::*;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Coding {
    pub document: String,
    pub item: usize,
    pub category: String,
    pub treatment: String,
    pub rate: u32,
}
fn calculate(c: &Coding, record: &Value, company: &str, period: &str) -> Result<Value> {
    ensure!(
        record["kind"] == "invoice" && record["issues"] == json!([]),
        "invalid invoice"
    );
    let v = &record["values"];
    let field = |key: &str| {
        v[key]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| anyhow::anyhow!("missing field"))
    };
    let issuer = field("issuer")?;
    let sale = issuer.eq_ignore_ascii_case(company);
    let party = if sale {
        let buyer = field("buyer")?;
        ensure!(!buyer.eq_ignore_ascii_case(company), "self invoice");
        buyer
    } else {
        if !v["buyer"].is_null() {
            ensure!(field("buyer")?.eq_ignore_ascii_case(company), "wrong buyer");
        }
        issuer
    };
    let account = match (sale, c.category.as_str()) {
        (true, "goods") => "Sales",
        (true, "services") => "Service revenue",
        (false, "goods") => "Inventory",
        (false, "services") => "Service expense",
        (false, "equipment") => "Equipment",
        _ => anyhow::bail!("invalid classification"),
    };
    let date = field("date")?;
    ensure!(
        date.get(..7) == Some(period) && field("currency")? == "INR",
        "wrong period or currency"
    );
    let number = field("invoice")?;
    let amount = |k: &str| -> Result<Decimal> {
        let n = Decimal::from_str_exact(field(k)?)?;
        ensure!(
            n.scale() <= 2 && n >= Decimal::ZERO && n < Decimal::from(1_000_000_000_000_000u64),
            "invalid amount"
        );
        Ok(n)
    };
    let net = amount("net")?;
    let tax = amount("tax")?;
    let total = amount("total")?;
    ensure!(net > Decimal::ZERO && net + tax == total, "invalid totals");
    ensure!(
        matches!(c.rate, 0 | 3 | 5 | 12 | 18 | 28 | 40),
        "unsupported rate"
    );
    if let Some(rate) = v["rate"].as_str() {
        ensure!(
            Decimal::from_str_exact(rate.trim_end_matches('%').trim())? == Decimal::from(c.rate),
            "source rate mismatch"
        );
    }
    let gst = if sale { "Output" } else { "Input" };
    let component = |divisor: u32| {
        (net * Decimal::from(c.rate) / Decimal::from(divisor))
            .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
    };
    let taxes = match (c.treatment.as_str(), c.rate) {
        ("none", 0) => vec![],
        ("intra", 1..) => vec![("CGST", component(200)), ("SGST", component(200))],
        ("inter", 1..) => vec![("IGST", component(100))],
        _ => anyhow::bail!("invalid GST treatment"),
    };
    ensure!(
        taxes.iter().map(|x| x.1).sum::<Decimal>() == tax,
        "GST mismatch"
    );
    let mut lines = Vec::new();
    let mut dr = Decimal::ZERO;
    let mut cr = Decimal::ZERO;
    let mut add = |ledger: &str, debit: bool, value: Decimal| {
        if debit {
            dr += value
        } else {
            cr += value
        }
        lines.push(json!({"ledger":ledger,"side":if debit{"debit"}else{"credit"},"amount":format!("{value:.2}")}));
    };
    add(account, !sale, net);
    for (kind, value) in taxes {
        if value > Decimal::ZERO {
            add(&format!("{gst} {kind}"), !sale, value);
        }
    }
    add(
        if sale {
            "Accounts receivable"
        } else {
            "Accounts payable"
        },
        sale,
        total,
    );
    ensure!(dr == cr && dr == total, "unbalanced");
    Ok(
        json!({"rule":"IN-credit-v1","coding":c,"direction":if sale{"sale"}else{"purchase"},
 "company":company,"period":period,"party":party,"issuer":issuer,"number":number,"date":date,
 "net":format!("{net:.2}"),"tax":format!("{tax:.2}"),"total":format!("{total:.2}"),
 "currency":"INR","source":record["id"],"evidence":record["evidence"],"lines":lines}),
    )
}

impl Context {
    async fn journal_payload(&self, tx: &mut Tx, c: &Coding) -> Result<Value> {
        let row=sqlx::query("SELECT d.original,d.extraction,d.graph,d.fingerprint,s.company,s.period FROM documents d JOIN scope s ON s.id=d.scope WHERE d.scope=? AND d.id=? AND d.state='approved' AND s.client='synthetic' AND s.currency='INR'")
 .bind(&self.scope).bind(&c.document).fetch_one(&mut **tx).await?;
        let extraction: &str = row.get("extraction");
        let hash: &str = row.get("fingerprint");
        ensure!(
            documents::checksum(row.get("original")) == c.document
                && documents::fingerprint(&self.scope, &c.document, extraction, row.get("graph"))
                    == hash,
            "changed evidence"
        );
        let data: Value = serde_json::from_str(extraction)?;
        let mut result = calculate(
            c,
            &data["records"][c.item],
            row.get("company"),
            row.get("period"),
        )?;
        result["document_fingerprint"] = json!(hash);
        Ok(result)
    }
    pub async fn journals(&self) -> Result<Value> {
        let mut tx = self.begin("").await?;
        let rows=sqlx::query("SELECT id,author,created,payload,fingerprint,state,reviewer,decided,note FROM journals WHERE scope=? ORDER BY rowid DESC")
 .bind(&self.scope).fetch_all(&mut *tx).await?;
        let mut entries = vec![];
        for row in rows {
            let payload: Value = serde_json::from_str(row.get("payload"))?;
            entries.push(json!({"id":row.get::<String,_>("id"),"payload":payload,"state":row.get::<String,_>("state"),
 "fingerprint":row.get::<String,_>("fingerprint"),"created":row.get::<i64,_>("created"),"author":row.get::<String,_>("author"),
 "reviewer":row.get::<Option<String>,_>("reviewer"),"decided":row.get::<Option<i64>,_>("decided"),"note":row.get::<Option<String>,_>("note")}));
        }
        let available:Vec<String>=sqlx::query_scalar("SELECT json_object('document',d.id,'filename',d.filename,'item',r.key,'values',json_extract(r.value,'$.values')) FROM documents d,json_each(d.extraction,'$.records') r JOIN scope s ON s.id=d.scope WHERE d.scope=? AND s.client='synthetic' AND s.currency='INR' AND d.state='approved' AND json_extract(r.value,'$.kind')='invoice' AND NOT EXISTS(SELECT 1 FROM journals j WHERE j.scope=d.scope AND j.document=d.id AND j.item=r.key AND j.state!='rejected') ORDER BY d.rowid DESC,r.key")
 .bind(&self.scope).fetch_all(&mut *tx).await?;
        let invoices = available
            .iter()
            .map(|s| serde_json::from_str::<Value>(s))
            .collect::<serde_json::Result<Vec<_>>>()?;
        tx.commit().await?;
        Ok(json!({"entries":entries,"invoices":invoices}))
    }
    pub async fn prepare_journal(&self, c: Coding, submit: bool) -> Result<Value> {
        let mut tx = self.begin("operator").await?;
        let payload = self.journal_payload(&mut tx, &c).await?;
        if !submit {
            return Ok(payload);
        }
        let ticket = id();
        let hash = digest(&format!("{}/{ticket}/{payload}", self.scope));
        sqlx::query("INSERT INTO journals(scope,id,document,item,author,payload,fingerprint) VALUES(?,?,?,?,?,?,?)")
 .bind(&self.scope).bind(&ticket).bind(&c.document).bind(c.item as i64).bind(&self.actor).bind(payload.to_string()).bind(&hash).execute(&mut *tx).await?;
        self.audit(&mut tx, "journal.request", &ticket).await?;
        tx.commit().await?;
        Ok(json!({"id":ticket}))
    }
    pub async fn decide_journal(&self, ticket: &str, d: documents::Decision) -> Result<()> {
        ensure!(
            d.note.len() <= 512 && (d.approve || !d.note.trim().is_empty()),
            "invalid note"
        );
        let mut tx = self.begin("reviewer").await?;
        let payload:String=sqlx::query_scalar("SELECT payload FROM journals WHERE scope=? AND id=? AND author!=? AND fingerprint=? AND state='pending'")
 .bind(&self.scope).bind(ticket).bind(&self.actor).bind(&d.fingerprint).fetch_one(&mut *tx).await?;
        ensure!(
            d.fingerprint == digest(&format!("{}/{ticket}/{payload}", self.scope)),
            "changed draft"
        );
        if d.approve {
            let value: Value = serde_json::from_str(&payload)?;
            let coding: Coding = serde_json::from_value(value["coding"].clone())?;
            ensure!(
                self.journal_payload(&mut tx, &coding).await? == value,
                "changed calculation"
            );
        }
        let state = if d.approve { "approved" } else { "rejected" };
        sqlx::query("UPDATE journals SET state=?,reviewer=?,decided=unixepoch(),note=? WHERE scope=? AND id=?")
 .bind(state).bind(&self.actor).bind(d.note).bind(&self.scope).bind(ticket).execute(&mut *tx).await?;
        self.audit(&mut tx, &format!("journal.{state}"), ticket)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> (Coding, Value) {
        let coding = Coding {
            document: "fixture".into(),
            item: 0,
            category: "goods".into(),
            treatment: "intra".into(),
            rate: 18,
        };
        let record = json!({"kind":"invoice","issues":[],"values":{
            "invoice":"P1","issuer":"Example","buyer":"one","date":"2026-03-07","currency":"INR",
            "net":"0.50","tax":"0.10","total":"0.60","rate":"18%"
        }});
        (coding, record)
    }
    #[test]
    fn round_each_gst_component() {
        let (mut coding, mut record) = sample();
        let intra = calculate(&coding, &record, "one", "2026-03").unwrap();
        assert_eq!(intra["lines"][1]["amount"], "0.05");
        coding.treatment = "inter".into();
        assert!(calculate(&coding, &record, "one", "2026-03").is_err());
        record["values"]["tax"] = json!("0.09");
        record["values"]["total"] = json!("0.59");
        let inter = calculate(&coding, &record, "one", "2026-03").unwrap();
        assert_eq!(inter["lines"][1]["amount"], "0.09");
    }
    #[test]
    fn refuse_inconsistent_invoice() {
        let (coding, record) = sample();
        for (key, value) in [
            ("rate", "5%"),
            ("buyer", "unrelated"),
            ("issuer", "one"),
            ("date", "2026-04-01"),
            ("currency", "USD"),
            ("net", ""),
            ("tax", "-0.10"),
            ("total", "0.61"),
        ] {
            let mut bad = record.clone();
            bad["values"][key] = json!(value);
            assert!(calculate(&coding, &bad, "one", "2026-03").is_err(), "{key}");
        }
    }
}
