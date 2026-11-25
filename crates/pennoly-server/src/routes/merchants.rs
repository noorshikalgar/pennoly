//! Shops the family buys from, with a WhatsApp number to send lists to.

use axum::Json;
use axum::extract::{Path, State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use uuid::Uuid;

use crate::auth::CurrentUser;
use crate::db::{iso, new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(FromRow)]
struct MerchantRow {
    id: String,
    name: String,
    phone: Option<String>,
    note: Option<String>,
    created_at: i64,
    updated_at: i64,
}

#[derive(Serialize)]
pub struct MerchantDto {
    id: String,
    name: String,
    phone: Option<String>,
    note: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<MerchantRow> for MerchantDto {
    fn from(m: MerchantRow) -> Self {
        MerchantDto { id: m.id, name: m.name, phone: m.phone, note: m.note, created_at: iso(m.created_at), updated_at: iso(m.updated_at) }
    }
}

const COLS: &str = "id, name, phone, note, created_at, updated_at";

async fn one(state: &AppState, id: &str) -> AppResult<MerchantRow> {
    sqlx::query_as(&format!("SELECT {COLS} FROM merchants WHERE id = ?")).bind(id).fetch_optional(&state.db).await?.ok_or(AppError::NotFound)
}

pub async fn list(State(state): State<AppState>, _user: CurrentUser) -> AppResult<Json<Vec<MerchantDto>>> {
    let rows: Vec<MerchantRow> =
        sqlx::query_as(&format!("SELECT {COLS} FROM merchants ORDER BY name COLLATE NOCASE")).fetch_all(&state.db).await?;
    Ok(Json(rows.into_iter().map(MerchantDto::from).collect()))
}

#[derive(Deserialize)]
pub struct MerchantInput {
    name: String,
    phone: Option<String>,
    note: Option<String>,
}

fn clean(req: &MerchantInput) -> AppResult<(String, Option<String>, Option<String>)> {
    let name = pennoly_core::clean_label(&req.name, 60)?;
    let phone = pennoly_core::normalize_phone(req.phone.as_deref().unwrap_or("")).map_err(AppError::bad)?;
    let note = pennoly_core::clean_note(req.note.as_deref(), 300)?;
    Ok((name, phone, note))
}

pub async fn create(State(state): State<AppState>, user: CurrentUser, Json(req): Json<MerchantInput>) -> AppResult<Json<MerchantDto>> {
    let (name, phone, note) = clean(&req)?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM merchants").fetch_one(&state.db).await?;
    if count >= 200 {
        return Err(AppError::bad("that is a lot of shops; remove some first"));
    }
    let id = new_id();
    let now = now_ms();
    sqlx::query("INSERT INTO merchants (id, name, phone, note, created_by, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(&name)
        .bind(&phone)
        .bind(&note)
        .bind(&user.id)
        .bind(now)
        .bind(now)
        .execute(&state.db)
        .await?;
    Ok(Json(one(&state, &id).await?.into()))
}

pub async fn update(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<MerchantInput>,
) -> AppResult<Json<MerchantDto>> {
    let id = id.to_string();
    one(&state, &id).await?;
    let (name, phone, note) = clean(&req)?;
    sqlx::query("UPDATE merchants SET name = ?, phone = ?, note = ?, updated_at = ? WHERE id = ?")
        .bind(&name)
        .bind(&phone)
        .bind(&note)
        .bind(now_ms())
        .bind(&id)
        .execute(&state.db)
        .await?;
    Ok(Json(one(&state, &id).await?.into()))
}

/// Removes a shop; lists that used it simply have no shop.
pub async fn remove(State(state): State<AppState>, _user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let n = sqlx::query("DELETE FROM merchants WHERE id = ?").bind(id.to_string()).execute(&state.db).await?.rows_affected();
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(json!({ "ok": true })))
}
