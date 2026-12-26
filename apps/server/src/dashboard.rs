use axum::{http::StatusCode, response::IntoResponse};
pub async fn asset(uri: axum::http::Uri) -> Result<impl IntoResponse, StatusCode> {
    let (file, mime) = match uri.path() {
        "/" => ("index.html", "text/html; charset=utf-8"),
        "/app.js" => ("app.js", "text/javascript"),
        "/index.css" => ("index.css", "text/css"),
        _ => return Err(StatusCode::NOT_FOUND),
    };
    let root = std::env::var("ACCOTECH_UI").unwrap_or_else(|_| "apps/dashboard/dist".into());
    let bytes = tokio::fs::read(std::path::Path::new(&root).join(file))
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(([("Content-Type",mime),("Cache-Control","no-store"),("Content-Security-Policy","default-src 'self'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'; form-action 'self'; style-src 'self' 'unsafe-inline'")],bytes))
}
