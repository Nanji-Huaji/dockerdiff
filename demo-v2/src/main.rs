mod version;

use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/version", get(version::handler));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("demo v2 listening on 0.0.0.0:8080");
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Hello from v2"
}
