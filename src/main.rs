
use axum::{routing::get, Router, response::IntoResponse, extract::Path};
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/healthz", get(health))
        .route("/", get(root))
        .route("/agents", get(list_agents))
        .route("/agents/:id", get(get_agent))
        .route("/supernet/devices", get(supernet_devices));

    let addr = SocketAddr::from(([0,0,0,0], 8080));
    println!("listening on {}", addr);
    axum::Server::bind(&addr).serve(app.into_make_service()).await.unwrap();
}

async fn health() -> impl IntoResponse { axum::Json(serde_json::json!({"status":"ok"})) }
async fn root() -> impl IntoResponse { axum::Json(serde_json::json!({"service":"runtime-gateway"})) }
async fn list_agents() -> impl IntoResponse {
    axum::Json(vec![serde_json::json!({"id":"agent-1","name":"FabricGovernor","status":"Running"})])
}
async fn get_agent(Path(id): Path<String>) -> impl IntoResponse {
    axum::Json(serde_json::json!({"id":id,"name":"Agent","status":"Running"}))
}
async fn supernet_devices() -> impl IntoResponse {
    axum::Json(vec![serde_json::json!({"id":"dev-1","kind":"smartphone","status":"online","capabilities":["camera","compute"]})])
}
