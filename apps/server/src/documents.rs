use super::*;
use accotech_core::documents::{Decision, LIMIT};
use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Query},
    response::IntoResponse,
};
pub fn routes() -> Router<Store> {
    Router::new()
        .route("/v1/documents", get(list).post(import_file))
        .route("/v1/documents/{id}", get(detail).post(decide_file))
        .route("/v1/documents/{id}/{asset}", get(download))
        .layer(DefaultBodyLimit::max(LIMIT))
}
#[derive(serde::Deserialize)]
struct Upload {
    name: String,
}
async fn import_file(
    State(db): State<Store>,
    h: HeaderMap,
    Query(q): Query<Upload>,
    bytes: Bytes,
) -> Response {
    let ctx = auth(&db, &h).await?;
    ctx.import_document(&q.name, &bytes)
        .await
        .map(Json)
        .map_err(|e| match e.to_string().as_str() {
            "denied" => StatusCode::FORBIDDEN,
            "busy" => StatusCode::TOO_MANY_REQUESTS,
            "ocr unavailable" | "worker missing" => StatusCode::SERVICE_UNAVAILABLE,
            _ => StatusCode::UNPROCESSABLE_ENTITY,
        })
}
async fn list(State(db): State<Store>, h: HeaderMap) -> Response {
    Ok(Json(json!(auth(&db, &h)
        .await?
        .documents()
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?)))
}
async fn detail(State(db): State<Store>, h: HeaderMap, Path(id): Path<String>) -> Response {
    auth(&db, &h)
        .await?
        .document(&id)
        .await
        .map(Json)
        .map_err(|_| StatusCode::NOT_FOUND)
}
async fn decide_file(
    State(db): State<Store>,
    h: HeaderMap,
    Path(id): Path<String>,
    Json(d): Json<Decision>,
) -> Response {
    auth(&db, &h)
        .await?
        .decide_document(&id, d)
        .await
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(json!({"saved":true})))
}
async fn download(
    State(db): State<Store>,
    h: HeaderMap,
    Path((id, asset)): Path<(String, String)>,
) -> Result<impl IntoResponse, StatusCode> {
    let graph = match asset.as_str() {
        "graph" => true,
        "original" => false,
        _ => return Err(StatusCode::NOT_FOUND),
    };
    let data = auth(&db, &h)
        .await?
        .download(&id, graph)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok((
        [
            ("Cache-Control", "no-store"),
            ("Content-Disposition", "attachment"),
            ("Content-Type", "application/octet-stream"),
            ("X-Content-Type-Options", "nosniff"),
        ],
        data,
    ))
}
