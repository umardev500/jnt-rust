use axum::{Json, http::StatusCode, response::IntoResponse};

use crate::models::auth::{LoginRequest, Loginresponse};

pub async fn login(Json(payload): Json<LoginRequest>) -> impl IntoResponse {
    if payload.username.is_empty() || payload.password.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(Loginresponse {
                message: "Username and password are required".to_string(),
            }),
        );
    }
    
    (
        StatusCode::OK,
        Json(Loginresponse {
            message: "Login successful".to_string(),
        }),
    )
}