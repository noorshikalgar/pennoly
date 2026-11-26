//! The HTTP API, mounted under `/api`.

use axum::Router;
use axum::routing::{delete, get, patch, post, put};
use tower_http::compression::CompressionLayer;

use crate::state::AppState;

mod account;
mod admin;
mod bills;
mod budgets;
mod categories;
mod entries;
mod forecast;
mod lists;
mod merchants;
mod planned;
mod reports;

pub fn api() -> Router<AppState> {
    Router::new()
        .route("/health", get(account::health))
        .route("/setup", get(account::setup_status).post(account::setup))
        .route("/auth/login", post(account::login))
        .route("/auth/logout", post(account::logout))
        .route("/me", get(account::me).patch(account::update_me))
        .route("/me/password", post(account::change_password))
        .route("/me/progress", get(account::progress))
        .route("/members", get(account::members))
        .route("/admin/users", get(admin::list).post(admin::create))
        .route("/admin/users/{id}", patch(admin::update).delete(admin::remove))
        .route("/admin/settings", patch(admin::update_settings))
        .route("/admin/backups", get(admin::backups).post(admin::backup_now))
        .route("/admin/backups/{name}", get(admin::backup_download))
        .route("/categories", get(categories::list).post(categories::create))
        .route("/categories/{id}", patch(categories::update).delete(categories::remove))
        .route("/entries", get(entries::list))
        .route("/entries/{id}", get(entries::get_one).put(entries::put).delete(entries::remove))
        .route("/summary", get(entries::summary))
        .route("/bills", get(bills::list).post(bills::create))
        .route("/bills/due", get(bills::due))
        .route("/bills/{id}", get(bills::get_one).put(bills::update).delete(bills::remove))
        .route("/bills/{id}/payments/{month}", put(bills::pay).delete(bills::unpay))
        .route("/bills/{id}/skips/{month}", put(bills::skip).delete(bills::unskip))
        .route("/budgets", get(budgets::list).put(budgets::set))
        .route("/budgets/{id}", delete(budgets::remove))
        .route("/planned", get(planned::list).post(planned::create))
        .route("/planned/{id}", put(planned::update).delete(planned::remove))
        .route("/planned/{id}/record", put(planned::record).delete(planned::unrecord))
        .route("/forecast", get(forecast::forecast))
        .route("/reports/year", get(reports::year))
        .route("/export/entries.csv", get(reports::entries_csv))
        .route("/merchants", get(merchants::list).post(merchants::create))
        .route("/merchants/{id}", put(merchants::update).delete(merchants::remove))
        .route("/lists", get(lists::list).post(lists::create))
        .route("/lists/suggestions", get(lists::suggestions))
        .route("/lists/{id}", get(lists::get_one).put(lists::update).delete(lists::remove))
        .route("/lists/{id}/uncheck", post(lists::uncheck_all))
        .route("/lists/{id}/done", put(lists::done).delete(lists::undone))
        .route("/lists/{id}/items/{item}", put(lists::put_item).delete(lists::remove_item))
        .route("/lists/{id}/items/{item}/check", put(lists::check_item))
        .layer(CompressionLayer::new())
        // Unknown API paths are a JSON 404, never the web app's index.html.
        .fallback(|| async { crate::error::AppError::NotFound })
}
