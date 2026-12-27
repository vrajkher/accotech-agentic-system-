mod dashboard;
mod documents;
mod journals;
use accotech_core::{Context, Store};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::get,
    Json, Router,
};
use serde_json::{json, Value};
type Response = Result<Json<Value>, StatusCode>;
async fn auth(db: &Store, h: &HeaderMap) -> Result<Context, StatusCode> {
    let get = |name: &str| {
        h.get(name)
            .and_then(|v| v.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)
    };
    db.authenticate(
        get("x-scope")?,
        get("authorization")?
            .strip_prefix("Bearer ")
            .ok_or(StatusCode::UNAUTHORIZED)?,
    )
    .await
    .map_err(|_| StatusCode::UNAUTHORIZED)
}
async fn profile(State(db): State<Store>, h: HeaderMap) -> Response {
    let ctx = auth(&db, &h).await?;
    Ok(Json(
        json!({"profile":ctx.profile().await.map_err(|_|StatusCode::FORBIDDEN)?,"ledger":ctx.ledger().await.map_err(|_|StatusCode::FORBIDDEN)?}),
    ))
}
async fn audit(State(db): State<Store>, h: HeaderMap) -> Response {
    Ok(Json(json!(auth(&db, &h)
        .await?
        .history()
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?)))
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    let args: Vec<_> = std::env::args().skip(1).collect();
    let db =
        Store::open(&std::env::var("ACCOTECH_DB").unwrap_or_else(|_| "accotech.db".into())).await?;
    if let [cmd, value] = args.as_slice() {
        let ctx = db
            .authenticate(
                &std::env::var("ACCOTECH_SCOPE")?,
                &std::env::var("ACCOTECH_TOKEN")?,
            )
            .await?;
        match cmd.as_str() {
            "bind-channel" => println!(
                "{}",
                ctx.bind_channel(serde_json::from_slice(&std::fs::read(value)?)?)
                    .await?
            ),
            "unbind-channel" => ctx.unbind_channel(value).await?,
            _ => anyhow::bail!("use bind-channel FILE or unbind-channel ID"),
        }
        return Ok(());
    }
    if args == ["sync-one"] {
        let ctx = db
            .authenticate(
                &std::env::var("ACCOTECH_SCOPE")?,
                &std::env::var("ACCOTECH_TOKEN")?,
            )
            .await?;
        anyhow::ensure!(
            ctx.profile().await?.client == "synthetic",
            "synthetic scope required"
        );
        let remote = accotech_core::hindsight::LocalHindsight::new(
            std::env::var("HINDSIGHT_PORT")?.parse()?,
            std::env::var("HINDSIGHT_TOKEN")?,
        );
        println!("{}", ctx.sync_one(&remote).await?);
        return Ok(());
    }
    if let [cmd, client, company, period, currency] = args.as_slice() {
        anyhow::ensure!(cmd == "provision");
        println!(
            "{}",
            json!(db.provision(client, company, period, currency).await?)
        );
        return Ok(());
    }
    anyhow::ensure!(
        args == ["serve"],
        "use serve or provision CLIENT COMPANY YYYY-MM CURRENCY"
    );
    let recovery = db.clone();
    tokio::spawn(async move {
        loop {
            if recovery.recover_interrupted().await.is_err() {
                tracing::warn!("Recovery scan failed");
            }
            tokio::time::sleep(std::time::Duration::from_secs(15)).await;
        }
    });
    let channel = db.clone();
    tokio::spawn(async move {
        loop {
            if channel.dispatch_channel().await.is_err() {
                tracing::warn!("Channel work blocked");
            }
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }
    });
    let app = Router::new()
        .merge(documents::routes())
        .merge(journals::routes())
        .route("/v1/openclaw", post(inbound))
        .route(
            "/v1/channel-reviews",
            get(channel_list).post(channel_review),
        )
        .route("/health", get(|| async { "ok" }))
        .route("/v1/roles", get(roles))
        .route("/v1/plan/index", post(plan))
        .route("/v1/ledger", post(import))
        .route("/v1/runs", post(submit))
        .route("/v1/runs/{run}", get(status).delete(cancel))
        .route("/v1/runs/{run}/resume", post(resume))
        .route("/v1/profile", get(profile))
        .route("/v1/audit", get(audit))
        .route("/v1/memory", post(memory))
        .route("/v1/forms", get(forms))
        .route("/v1/preview", post(preview))
        .route("/v1/bom", post(bom))
        .route("/v1/reviews", get(reviews).post(request_review))
        .route("/v1/decisions", post(decide))
        .route("/", get(dashboard::asset))
        .route("/app.js", get(dashboard::asset))
        .route("/index.css", get(dashboard::asset))
        .route("/v1/plan/goal", post(goal))
        .route("/v1/model-usage", get(model_usage))
        .route("/v1/providers", get(providers))
        .with_state(db);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:7331").await?;
    tracing::info!("Listening on 127.0.0.1:7331");
    axum::serve(listener, app).await?;
    Ok(())
}
use accotech_core::runtime::{Task, CATALOGUE};
use axum::{extract::Path, routing::post};
async fn roles(State(db): State<Store>, h: HeaderMap) -> Response {
    auth(&db, &h).await?;
    Ok(Json(json!(&*CATALOGUE)))
}
async fn submit(State(db): State<Store>, h: HeaderMap, Json(plan): Json<Vec<Task>>) -> Response {
    Ok(Json(
        json!({"created":auth(&db,&h).await?.submit(&plan).await.map_err(|_|StatusCode::CONFLICT)?}),
    ))
}
async fn status(State(db): State<Store>, h: HeaderMap, Path(run): Path<String>) -> Response {
    Ok(Json(json!(auth(&db, &h)
        .await?
        .status(&run)
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?)))
}
async fn resume(State(db): State<Store>, h: HeaderMap, Path(run): Path<String>) -> Response {
    Ok(Json(json!(auth(&db, &h)
        .await?
        .resume(&run)
        .await
        .map_err(|_| StatusCode::CONFLICT)?)))
}
async fn cancel(State(db): State<Store>, h: HeaderMap, Path(run): Path<String>) -> Response {
    auth(&db, &h)
        .await?
        .cancel(&run)
        .await
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(json!({"cancelled":true})))
}
#[derive(serde::Deserialize)]
struct Input {
    reference: String,
    amount: String,
    currency: String,
    source: String,
}
async fn import(State(db): State<Store>, h: HeaderMap, Json(i): Json<Input>) -> Response {
    auth(&db, &h)
        .await?
        .import_row(&i.reference, &i.amount, &i.currency, &i.source)
        .await
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(json!({"imported":true})))
}
use accotech_core::memory::Draft;
#[derive(serde::Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum MemoryRequest {
    Propose {
        draft: Draft,
    },
    Approve {
        key: String,
        revision: i64,
    },
    Revoke {
        key: String,
        revision: i64,
        erase: bool,
    },
    Revisions {
        key: String,
    },
    Recall {
        query: String,
    },
    Reflect {
        query: String,
    },
    Expire,
}
async fn memory(State(db): State<Store>, h: HeaderMap, Json(req): Json<MemoryRequest>) -> Response {
    let ctx = auth(&db, &h).await?;
    operate(ctx, req)
        .await
        .map(Json)
        .map_err(|_| StatusCode::FORBIDDEN)
}
async fn operate(ctx: Context, req: MemoryRequest) -> anyhow::Result<Value> {
    use MemoryRequest::*;
    Ok(match req {
        Propose { draft } => json!({"revision":ctx.propose(&draft).await?}),
        Approve { key, revision } => json!(ctx.approve(&key, revision).await?),
        Revoke {
            key,
            revision,
            erase,
        } => json!(ctx.revoke(&key, revision, erase).await?),
        Revisions { key } => json!(ctx.revisions(&key).await?),
        Recall { query } => json!(ctx.broker_recall(&query).await?.0),
        Reflect { query } => json!(ctx.reflect(&query).await?),
        Expire => json!(ctx.expire().await?),
    })
}
async fn plan(
    State(db): State<Store>,
    h: HeaderMap,
    Json(goal): Json<accotech_core::runtime::IndexGoal>,
) -> Response {
    Ok(Json(json!(auth(&db, &h)
        .await?
        .plan_index(goal)
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?)))
}

use accotech_core::finance::{Worksheet, FORMS};
async fn forms(State(db): State<Store>, h: HeaderMap) -> Response {
    auth(&db, &h).await?;
    Ok(Json(json!(&*FORMS)))
}
async fn preview(State(db): State<Store>, h: HeaderMap, Json(w): Json<Worksheet>) -> Response {
    let report = auth(&db, &h)
        .await?
        .preview(&w)
        .await
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    Ok(Json(json!(report)))
}
#[derive(serde::Deserialize)]
struct Bom {
    root: String,
    items: std::collections::BTreeMap<String, accotech_core::finance::Part>,
}
async fn bom(State(db): State<Store>, h: HeaderMap, Json(b): Json<Bom>) -> Response {
    auth(&db, &h).await?;
    let cost = accotech_core::finance::roll_up(&b.items, &b.root)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    Ok(Json(json!({"draft_unit_cost":cost.to_string()})))
}
use accotech_core::reviews::{Decision, Submission};
async fn reviews(State(db): State<Store>, h: HeaderMap) -> Response {
    Ok(Json(json!(auth(&db, &h)
        .await?
        .reviews()
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?)))
}
async fn request_review(
    State(db): State<Store>,
    h: HeaderMap,
    Json(req): Json<Submission>,
) -> Response {
    let ticket = auth(&db, &h)
        .await?
        .submit_review(req)
        .await
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(json!({"ticket":ticket})))
}
async fn decide(State(db): State<Store>, h: HeaderMap, Json(req): Json<Decision>) -> Response {
    let receipt = auth(&db, &h)
        .await?
        .decide(&req)
        .await
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(json!({"receipt":receipt})))
}

async fn goal(
    State(db): State<Store>,
    h: HeaderMap,
    Json(g): Json<accotech_core::planner::Goal>,
) -> Response {
    let plan =
        auth(&db, &h)
            .await?
            .plan_goal(g)
            .await
            .map_err(|e| match e.to_string().as_str() {
                "budget exhausted" => StatusCode::TOO_MANY_REQUESTS,
                "id in use" => StatusCode::CONFLICT,
                _ => StatusCode::UNPROCESSABLE_ENTITY,
            })?;
    Ok(Json(json!(plan)))
}
async fn model_usage(State(db): State<Store>, h: HeaderMap) -> Response {
    Ok(Json(json!(auth(&db, &h)
        .await?
        .usage()
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?)))
}
async fn providers(State(db): State<Store>, h: HeaderMap) -> Response {
    auth(&db, &h).await?;
    Ok(Json(accotech_core::planner::providers()))
}

async fn inbound(
    State(db): State<Store>,
    headers: HeaderMap,
    Json(e): Json<accotech_core::channel::Event>,
) -> Response {
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;
    Ok(Json(
        db.channel(token, e)
            .await
            .map_err(|_| StatusCode::FORBIDDEN)?,
    ))
}
async fn channel_list(State(db): State<Store>, headers: HeaderMap) -> Response {
    let ctx = auth(&db, &headers).await?;
    Ok(Json(
        json!({"replies":ctx.inbox().await.map_err(|_|StatusCode::FORBIDDEN)?,"hermes":accotech_core::hermes::enabled(),"hindsight":std::env::var("ACCOTECH_HINDSIGHT").as_deref()==Ok("local")}),
    ))
}
async fn channel_review(
    State(db): State<Store>,
    headers: HeaderMap,
    Json(v): Json<accotech_core::channel::Verdict>,
) -> Response {
    auth(&db, &headers)
        .await?
        .channel_decision(v)
        .await
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(json!({"saved":true})))
}
