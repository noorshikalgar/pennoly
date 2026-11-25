//! The HTTP API, mounted under `/api`.

use axum::Router;
use axum::routing::{get, patch, post};
use tower_http::compression::CompressionLayer;

use crate::state::AppState;

mod account;
mod admin;
mod categories;
mod entries;

pub fn api() -> Router<AppState> {
    Router::new()
        .route("/health", get(account::health))
        .route("/setup", get(account::setup_status).post(account::setup))
        .route("/auth/login", post(account::login))
        .route("/auth/logout", post(account::logout))
        .route("/me", get(account::me).patch(account::update_me))
        .route("/me/password", post(account::change_password))
        .route("/members", get(account::members))
        .route("/admin/users", get(admin::list).post(admin::create))
        .route("/admin/users/{id}", patch(admin::update).delete(admin::remove))
        .route("/admin/settings", patch(admin::update_settings))
        .route("/categories", get(categories::list).post(categories::create))
        .route("/categories/{id}", patch(categories::update).delete(categories::remove))
        .route("/entries", get(entries::list))
        .route("/entries/{id}", get(entries::get_one).put(entries::put).delete(entries::remove))
        .route("/summary", get(entries::summary))
        .layer(CompressionLayer::new())
        // Unknown API paths are a JSON 404, never the web app's index.html.
        .fallback(|| async { crate::error::AppError::NotFound })
}
