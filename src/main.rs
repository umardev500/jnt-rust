mod handlers;
mod models;
mod routes;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let app = routes::create_router();

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://0.0.0.0:3000");

    axum::serve(listener, app).await.unwrap();
}
