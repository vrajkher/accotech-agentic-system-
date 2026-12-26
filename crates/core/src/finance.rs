//! Local worksheets. No connector writes. Monetary inputs and outputs are decimal strings.
use super::*;
use rust_decimal::{Decimal as D, RoundingStrategy};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::LazyLock;
use time::Date;

pub const VERSION: &str = "synthetic-2026.1";
pub static FORMS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../workflows/finance.json")).unwrap()
});
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Worksheet {
    pub reference: String,
    pub kind: String,
    pub inputs: BTreeMap<String, String>,
}
#[derive(Serialize)]
pub struct Report {
    pub owner: String,
    pub rule: String,
    pub currency: String,
    pub period: String,
    pub source: String,
    pub amount: String,
    pub findings: Value,
}
fn round(n: D) -> D {
    n.round_dp_with_strategy(2, RoundingStrategy::MidpointNearestEven)
}
fn date(v: &str) -> Result<Date> {
    let format = time::format_description::parse_borrowed::<2>("[year]-[month]-[day]")?;
    Ok(Date::parse(v, &format)?)
}
impl Worksheet {
    pub fn calculate(&self, p: &Profile, amount: &str, source: &str) -> Result<Report> {
        let form = FORMS
            .iter()
            .find(|f| f["kind"] == self.kind)
            .ok_or_else(|| anyhow::anyhow!("unsupported worksheet"))?;
        let fields = form["inputs"].as_object().unwrap();
        ensure!(
            fields.len() == self.inputs.len()
                && fields.keys().all(|k| self
                    .inputs
                    .get(k)
                    .is_some_and(|v| !v.trim().is_empty() && v.len() <= 128 && v.trim() == v)),
            "missing or unknown field"
        );
        let s = |key: &str| self.inputs[key].as_str();
        let number = |key: &str| -> Result<D> {
            let n = D::from_str_exact(s(key))?;
            ensure!(
                n >= D::ZERO && n <= D::from(1_000_000_000) && n.scale() <= 2,
                "invalid quantity or money"
            );
            Ok(n)
        };
        let positive = |key: &str| -> Result<D> {
            let n = number(key)?;
            ensure!(n > D::ZERO, "zero driver");
            Ok(n)
        };
        let hundred = D::from(100);
        let (control, findings) = match self.kind.as_str() {
            "production" => {
                let units = positive("units")?;
                let hours = positive("driver_hours")?;
                let costs = number("materials")? + number("labour")? + number("overhead")?;
                let completed = number("opening_wip")? + costs - number("closing_wip")?;
                ensure!(completed >= D::ZERO, "negative finished cost");
                let unit = round(completed / units);
                (
                    completed,
                    json!({"completed_cost":completed,"unit_cost":unit,"rounding_residual":completed-unit*units,"period_cost":costs,"overhead_per_hour":round(number("overhead")?/hours)}),
                )
            }
            "variance" => {
                let a = number("actual_kg")?;
                let b = number("allowed_kg")?;
                let rate = number("actual_price")?;
                let std = number("standard_price")?;
                let price = a * (rate - std);
                let usage = std * (a - b);
                ensure!(price + usage == a * rate - b * std, "variance bridge");
                (
                    round(a * rate),
                    json!({"price_effect":price,"usage_effect":usage,"total_variance":price+usage,"convention":"Positive is adverse. Analysis only."}),
                )
            }
            "invoice" => {
                date(s("date"))?;
                ensure!(s("date").starts_with(&p.period), "wrong period");
                let net = number("net")?;
                let tax = number("tax")?;
                let total = positive("total")?;
                ensure!(
                    net + tax == total && s("expense_account") != s("payable_account"),
                    "invoice mismatch"
                );
                (
                    total,
                    json!({"debit":s("expense_account"),"expense":net,"tax_pending_review":tax,"credit":s("payable_account"),"total":total,"status":"Draft including unverified tax"}),
                )
            }
            "journal" => {
                let debit = positive("debit")?;
                let credit = positive("credit")?;
                ensure!(
                    debit == credit && s("debit_account") != s("credit_account"),
                    "unbalanced journal"
                );
                (
                    debit,
                    json!({"debit":debit,"credit":credit,"difference":debit-credit}),
                )
            }
            "stock" => {
                let qty = number("opening_units")? + number("received")? - number("issued")?;
                ensure!(qty >= D::ZERO, "negative inventory");
                let value = round(qty * number("unit_cost")?);
                (value, json!({"closing_units":qty,"closing_value":value}))
            }
            "budget" => {
                let rate = number("variable_rate")?;
                let fixed = number("fixed")?;
                let actual = number("actual_cost")?;
                let planned = fixed + rate * number("planned_units")?;
                let flex = fixed + rate * number("actual_units")?;
                (
                    actual,
                    json!({"planned":planned,"flexible":flex,"volume_effect":flex-planned,"spending_effect":actual-flex,"total_difference":actual-planned}),
                )
            }
            "pricing" => {
                let cost = number("cost")?;
                let units = positive("units")?;
                let revenue = units * positive("selling_price")?;
                let margin = number("target_margin_pct")?;
                ensure!(margin < hundred, "margin");
                (
                    cost,
                    json!({"revenue":revenue,"profit":revenue-cost,"margin_pct":round((revenue-cost)*hundred/revenue),"target_price":round(cost/units*hundred/(hundred-margin))}),
                )
            }
            "savings" => {
                let base = number("baseline")?;
                let actual = number("actual")?;
                (
                    actual,
                    json!({"proposed":base-number("target")?,"observed_net":base-actual-number("implementation_cost")?}),
                )
            }
            "decision" => {
                let qty = positive("units")?;
                let make = round(qty * number("variable_make")? + number("avoidable_fixed")?);
                let buy = round(qty * number("buy_price")? + number("freight")?);
                (
                    make,
                    json!({"make":make,"buy":buy,"saving_if_purchased":make-buy}),
                )
            }
            "receivable" | "payable" => {
                let days = (date(s("as_of"))? - date(s("due"))?).whole_days();
                let balance = number("invoice_total")? - number("paid")?;
                ensure!(
                    s("as_of").starts_with(&p.period) && balance >= D::ZERO,
                    "period or overpayment"
                );
                let bucket = match days {
                    ..=0 => "Current",
                    1..=30 => "1–30",
                    31..=60 => "31–60",
                    61..=90 => "61–90",
                    _ => "91+",
                };
                (
                    balance,
                    json!({"outstanding":balance,"days_overdue":days.max(0),"bucket":bucket}),
                )
            }
            "payroll" => {
                let net = number("net")?;
                ensure!(
                    net + number("deductions")? == number("gross")?,
                    "payroll mismatch"
                );
                (net, json!({"checked_net":net,"difference":"0"}))
            }
            "tax" => {
                ensure!(
                    p.client == "synthetic"
                        && p.period.starts_with("2026-")
                        && s("category") == "fixture-18",
                    "no effective rule"
                );
                let tax = round(number("taxable")? * D::from(18) / hundred);
                ensure!(number("declared")? == tax, "tax mismatch");
                (
                    tax,
                    json!({"fixture_tax":tax,"rate_pct":"18","valid_until":"2026-12-31","filing":"Unavailable"}),
                )
            }
            "allocation" => {
                let pool = number("pool")?;
                let hours = positive("total_hours")?;
                let used = number("used_hours")?;
                ensure!(used <= hours, "driver overallocated");
                let allocated = round(pool * used / hours);
                (
                    pool,
                    json!({"allocated":allocated,"residual":pool-allocated}),
                )
            }
            "project" => {
                let cost = number("material")? + number("labour")? + number("other")?;
                let share = number("rd_share_pct")?;
                ensure!(share <= hundred, "share");
                let rd = round(cost * share / hundred);
                (
                    cost,
                    json!({"project_cost":cost,"rd_auxiliary":rd,"other":cost-rd}),
                )
            }
            _ => anyhow::bail!("unsupported"),
        };
        ensure!(
            D::from_str_exact(amount)? == control,
            "source control mismatch"
        );
        Ok(Report {
            owner: form["owner"].as_str().unwrap().into(),
            rule: VERSION.into(),
            currency: p.currency.clone(),
            period: p.period.clone(),
            source: source.into(),
            amount: amount.into(),
            findings,
        })
    }
}
impl Context {
    pub async fn preview(&self, w: &Worksheet) -> Result<Report> {
        let p = self.profile().await?;
        let (value, source): (String, String) =
            sqlx::query_as("SELECT amount,source FROM ledger WHERE scope=? AND reference=?")
                .bind(&self.scope)
                .bind(&w.reference)
                .fetch_one(&self.db)
                .await?;
        w.calculate(&p, &value, &source)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub unit: String,
    pub price: Option<String>,
    pub components: Vec<Component>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Component {
    pub item: String,
    pub quantity: String,
    pub unit: String,
}

/// One dated revision per item, one unit per item. Conversions must be resolved upstream.
pub fn roll_up(items: &BTreeMap<String, Part>, root: &str) -> Result<D> {
    fn cost(
        items: &BTreeMap<String, Part>,
        key: &str,
        stack: &mut Vec<String>,
        cache: &mut BTreeMap<String, D>,
    ) -> Result<D> {
        if let Some(c) = cache.get(key) {
            return Ok(*c);
        }
        ensure!(
            stack.len() < 32 && !stack.iter().any(|s| s == key),
            "cycle or depth"
        );
        let part = items
            .get(key)
            .ok_or_else(|| anyhow::anyhow!("missing part"))?;
        ensure!(
            !key.is_empty()
                && !part.unit.is_empty()
                && part.price.is_some() == part.components.is_empty(),
            "ambiguous part"
        );
        stack.push(key.into());
        let mut total = D::ZERO;
        if let Some(v) = &part.price {
            total = D::from_str_exact(v)?;
            ensure!(total >= D::ZERO, "negative rate");
        }
        let mut seen = std::collections::HashSet::new();
        for line in &part.components {
            let qty = D::from_str_exact(&line.quantity)?;
            ensure!(
                qty > D::ZERO
                    && seen.insert(&line.item)
                    && items.get(&line.item).is_some_and(|p| p.unit == line.unit),
                "component or unit"
            );
            let sub = cost(items, &line.item, stack, cache)?;
            total = qty
                .checked_mul(sub)
                .and_then(|v| v.checked_add(total))
                .ok_or_else(|| anyhow::anyhow!("amount overflow"))?;
        }
        stack.pop();
        cache.insert(key.into(), total);
        Ok(total)
    }
    ensure!(items.len() <= 1000, "size");
    cost(items, root, &mut vec![], &mut BTreeMap::new()).map(round)
}
