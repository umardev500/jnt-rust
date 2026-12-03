use axum::{Router, routing::post};

use crate::handlers::auth;


pub fn create_router() -> Router {
    Router::new()
        .route("/auth/login", post(auth::login))
}