//! Categories: the built-in set plus the family's own. Shared by everyone.

use axum::Json;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use uuid::Uuid;

use crate::auth::CurrentUser;
use crate::db::{new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Serialize, FromRow)]
pub struct Category {
    pub id: String,
    pub kind: String,
    /// Built-in categories: a key the app translates. `None` for custom ones.
    pub key: Option<String>,
    /// Set for custom categories and for built-ins someone renamed.
    pub name: Option<String>,
    pub icon: String,
    pub color: String,
    pub sort: i64,
    pub hidden: bool,
}

const COLS: &str = "id, kind, key, name, icon, color, sort, hidden";

pub async fn list(State(state): State<AppState>, _user: CurrentUser) -> AppResult<Json<Vec<Category>>> {
    Ok(Json(
        sqlx::query_as(&format!("SELECT {COLS} FROM categories ORDER BY kind, sort, coalesce(name, key)"))
            .fetch_all(&state.db)
            .await?,
    ))
}

pub fn clean_kind(kind: &str) -> AppResult<&'static str> {
    match kind {
        "expense" => Ok("expense"),
        "income" => Ok("income"),
        _ => Err(AppError::bad("kind must be expense or income")),
    }
}

fn clean_color(color: &str) -> AppResult<String> {
    let c = color.trim().to_ascii_lowercase();
    let ok = c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|ch| ch.is_ascii_hexdigit());
    if ok { Ok(c) } else { Err(AppError::bad("colour must look like #4338ca")) }
}

fn clean_icon(icon: &str) -> AppResult<String> {
    let ok = (1..=30).contains(&icon.len()) && icon.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok { Ok(icon.to_string()) } else { Err(AppError::bad("unknown icon")) }
}

async fn one(state: &AppState, id: &str) -> AppResult<Category> {
    sqlx::query_as(&format!("SELECT {COLS} FROM categories WHERE id = ?"))
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)
}

#[derive(Deserialize)]
pub struct CreateCategory {
    kind: String,
    name: String,
    icon: String,
    color: String,
}

pub async fn create(
    State(state): State<AppState>,
    _user: CurrentUser,
    Json(req): Json<CreateCategory>,
) -> AppResult<Json<Category>> {
    let kind = clean_kind(&req.kind)?;
    let name = pennoly_core::clean_label(&req.name, 40)?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM categories").fetch_one(&state.db).await?;
    if count >= 200 {
        return Err(AppError::bad("that is a lot of categories; hide or remove some first"));
    }
    let id = new_id();
    // Custom categories go before "Other".
    sqlx::query(
        "INSERT INTO categories (id, kind, name, icon, color, sort, created_at)
         VALUES (?, ?, ?, ?, ?, (SELECT coalesce(max(sort), 0) + 1 FROM categories WHERE kind = ? AND sort < 990), ?)",
    )
    .bind(&id)
    .bind(kind)
    .bind(name)
    .bind(clean_icon(&req.icon)?)
    .bind(clean_color(&req.color)?)
    .bind(kind)
    .bind(now_ms())
    .execute(&state.db)
    .await?;
    Ok(Json(one(&state, &id).await?))
}

#[derive(Deserialize)]
pub struct UpdateCategory {
    /// An empty name gives a built-in its translated name back.
    name: Option<String>,
    icon: Option<String>,
    color: Option<String>,
    hidden: Option<bool>,
}

pub async fn update(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCategory>,
) -> AppResult<Json<Category>> {
    let id = id.to_string();
    let current = one(&state, &id).await?;
    let name = match req.name.as_deref().map(str::trim) {
        None => current.name.clone(),
        Some("") if current.key.is_some() => None,
        Some("") => return Err(AppError::bad("the name cannot be empty")),
        Some(n) => Some(pennoly_core::clean_label(n, 40)?),
    };
    let icon = req.icon.as_deref().map(clean_icon).transpose()?.unwrap_or(current.icon);
    let color = req.color.as_deref().map(clean_color).transpose()?.unwrap_or(current.color);
    let hidden = req.hidden.unwrap_or(current.hidden);
    sqlx::query("UPDATE categories SET name = ?, icon = ?, color = ?, hidden = ? WHERE id = ?")
        .bind(name)
        .bind(icon)
        .bind(color)
        .bind(hidden)
        .bind(&id)
        .execute(&state.db)
        .await?;
    Ok(Json(one(&state, &id).await?))
}

/// Removes an unused category. One that has entries can only be hidden, so
/// past months keep their meaning.
pub async fn remove(State(state): State<AppState>, _user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let id = id.to_string();
    let cat = one(&state, &id).await?;
    if cat.key.is_some() {
        return Err(AppError::bad("built-in categories can be hidden, not removed"));
    }
    let used: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM entries WHERE category_id = ?1)
             OR EXISTS (SELECT 1 FROM bills WHERE category_id = ?1)
             OR EXISTS (SELECT 1 FROM planned WHERE category_id = ?1)",
    )
        .bind(&id)
        .fetch_one(&state.db)
        .await?;
    if used {
        return Err(AppError::Conflict("this category is used by entries, bills or plans; hide it instead".into()));
    }
    sqlx::query("DELETE FROM categories WHERE id = ?").bind(&id).execute(&state.db).await?;
    Ok(Json(json!({ "ok": true })))
}
