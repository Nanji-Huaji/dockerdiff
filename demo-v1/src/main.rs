use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("demo v1 listening on 0.0.0.0:8080");
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Hello from v1"
}

async fn health() -> &'static str {
    "OK"
}
