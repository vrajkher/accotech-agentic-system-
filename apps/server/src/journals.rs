use super::*;
use accotech_core::{documents::Decision, journals::Coding};
use axum::{extract::Path, routing::post};

pub fn routes() -> Router<Store> {
    Router::new()
        .route("/v1/journals", get(list).post(submit))
        .route("/v1/journals/preview", post(preview))
        .route("/v1/journals/{ticket}", post(decide))
}
async fn list(State(db): State<Store>, h: HeaderMap) -> Response {
    auth(&db, &h)
        .await?
        .journals()
        .await
        .map(Json)
        .map_err(|_| StatusCode::FORBIDDEN)
}
async fn preview(State(db): State<Store>, h: HeaderMap, Json(c): Json<Coding>) -> Response {
    let ctx = auth(&db, &h).await?;
    match ctx.prepare_journal(c, false).await {
        Ok(value) => Ok(Json(value)),
        Err(e) => match e.to_string().as_str() {
            "access denied" => Err(StatusCode::FORBIDDEN),
            "GST mismatch"
            | "source rate mismatch"
            | "invalid GST treatment"
            | "unsupported rate" => Err(StatusCode::UNPROCESSABLE_ENTITY),
            _ => Err(StatusCode::CONFLICT),
        },
    }
}
async fn submit(State(db): State<Store>, h: HeaderMap, Json(c): Json<Coding>) -> Response {
    auth(&db, &h)
        .await?
        .prepare_journal(c, true)
        .await
        .map(Json)
        .map_err(|_| StatusCode::CONFLICT)
}
async fn decide(
    State(db): State<Store>,
    h: HeaderMap,
    Path(ticket): Path<String>,
    Json(d): Json<Decision>,
) -> Response {
    auth(&db, &h)
        .await?
        .decide_journal(&ticket, d)
        .await
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(json!({"saved":true})))
}
