//! Planned expenses: costs the family expects in a coming month.
//!
//! A plan is a name, an amount and a month ("Diwali shopping, ₹15,000,
//! October"). When the money is spent, recording the plan creates an
//! ordinary entry that remembers it; deleting that entry opens the plan
//! again. `PUT /planned/{id}/record` twice updates the same entry.

use axum::Json;
use axum::extract::{Path, State};
use chrono::{DateTime, NaiveDate, Utc};
use pennoly_core::Month;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use uuid::Uuid;

use super::bills::{clean_method, today};
use super::entries::{active_member, category_kind};
use crate::auth::CurrentUser;
use crate::db::{iso, new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(FromRow)]
struct PlanRow {
    id: String,
    name: String,
    owner_id: Option<String>,
    category_id: String,
    amount: i64,
    month: String,
    note: Option<String>,
    created_by: Option<String>,
    created_at: i64,
    updated_at: i64,
    entry_id: Option<String>,
    spent: Option<i64>,
    spent_on: Option<String>,
}

const SELECT: &str = "SELECT p.id, p.name, p.owner_id, p.category_id, p.amount, p.month, p.note, p.created_by,
        p.created_at, p.updated_at, e.id AS entry_id, e.amount AS spent, e.date AS spent_on
     FROM planned p LEFT JOIN entries e ON e.planned_id = p.id";

#[derive(Serialize)]
pub struct PlanDto {
    id: String,
    name: String,
    book: &'static str,
    category_id: String,
    amount: i64,
    month: String,
    note: Option<String>,
    /// The entry that recorded it, once spent.
    entry_id: Option<String>,
    spent: Option<i64>,
    spent_on: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<PlanRow> for PlanDto {
    fn from(p: PlanRow) -> Self {
        PlanDto {
            id: p.id,
            name: p.name,
            book: if p.owner_id.is_some() { "personal" } else { "family" },
            category_id: p.category_id,
            amount: p.amount,
            month: p.month,
            note: p.note,
            entry_id: p.entry_id,
            spent: p.spent,
            spent_on: p.spent_on,
            created_at: iso(p.created_at),
            updated_at: iso(p.updated_at),
        }
    }
}

async fn visible(state: &AppState, user: &CurrentUser, id: &str) -> AppResult<PlanRow> {
    sqlx::query_as(&format!("{SELECT} WHERE p.id = ? AND (p.owner_id IS NULL OR p.owner_id = ?)"))
        .bind(id)
        .bind(&user.id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn list(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<Vec<PlanDto>>> {
    let rows: Vec<PlanRow> = sqlx::query_as(&format!(
        "{SELECT} WHERE p.owner_id IS NULL OR p.owner_id = ? ORDER BY p.month, p.name COLLATE NOCASE"
    ))
    .bind(&user.id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows.into_iter().map(PlanDto::from).collect()))
}

#[derive(Deserialize)]
pub struct PlanInput {
    name: String,
    book: String,
    category_id: Uuid,
    amount: i64,
    month: String,
    note: Option<String>,
}

struct CleanPlan {
    name: String,
    personal: bool,
    category_id: String,
    amount: i64,
    month: Month,
    note: Option<String>,
}

async fn clean(state: &AppState, req: PlanInput) -> AppResult<CleanPlan> {
    let name = pennoly_core::clean_label(&req.name, 60)?;
    let personal = match req.book.as_str() {
        "family" => false,
        "personal" => true,
        _ => return Err(AppError::bad("book must be family or personal")),
    };
    let category_id = req.category_id.to_string();
    if category_kind(state, &category_id).await? != "expense" {
        return Err(AppError::bad("a plan needs an expense category"));
    }
    let amount = pennoly_core::check_amount(req.amount).map_err(AppError::bad)?;
    let month: Month = req.month.parse().map_err(AppError::bad)?;
    let now = Month::of(today());
    if month < now.plus_months(-24) || month > now.plus_months(120) {
        return Err(AppError::bad("plan within the next ten years"));
    }
    Ok(CleanPlan { name, personal, category_id, amount, month, note: pennoly_core::clean_note(req.note.as_deref(), 300)? })
}

pub async fn create(State(state): State<AppState>, user: CurrentUser, Json(req): Json<PlanInput>) -> AppResult<Json<PlanDto>> {
    let p = clean(&state, req).await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM planned").fetch_one(&state.db).await?;
    if count >= 2000 {
        return Err(AppError::bad("that is a lot of plans; remove some first"));
    }
    let id = new_id();
    let now = now_ms();
    sqlx::query(
        "INSERT INTO planned (id, name, owner_id, category_id, amount, month, note, created_by, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&p.name)
    .bind(p.personal.then(|| user.id.clone()))
    .bind(&p.category_id)
    .bind(p.amount)
    .bind(p.month.to_string())
    .bind(&p.note)
    .bind(&user.id)
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await?;
    Ok(Json(visible(&state, &user, &id).await?.into()))
}

pub async fn update(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<PlanInput>,
) -> AppResult<Json<PlanDto>> {
    let id = id.to_string();
    let old = visible(&state, &user, &id).await?;
    let p = clean(&state, req).await?;
    // Only the person who added a family plan may make it private.
    if old.owner_id.is_none() && p.personal && old.created_by.as_deref() != Some(user.id.as_str()) {
        return Err(AppError::Forbidden);
    }
    if old.entry_id.is_some() && p.personal != old.owner_id.is_some() {
        return Err(AppError::Conflict("this plan is already recorded; undo that before moving it to another book".into()));
    }
    sqlx::query(
        "UPDATE planned SET name = ?, owner_id = ?, category_id = ?, amount = ?, month = ?, note = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&p.name)
    .bind(p.personal.then(|| user.id.clone()))
    .bind(&p.category_id)
    .bind(p.amount)
    .bind(p.month.to_string())
    .bind(&p.note)
    .bind(now_ms())
    .bind(&id)
    .execute(&state.db)
    .await?;
    Ok(Json(visible(&state, &user, &id).await?.into()))
}

/// Removes a plan. An entry that recorded it stays as an ordinary expense.
pub async fn remove(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let id = id.to_string();
    visible(&state, &user, &id).await?;
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE entries SET planned_id = NULL WHERE planned_id = ?").bind(&id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM planned WHERE id = ?").bind(&id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct RecordInput {
    amount: i64,
    date: Option<String>,
    method: Option<String>,
    paid_by: Option<Uuid>,
    note: Option<String>,
    /// The id for a new entry (lets the app record offline and retry).
    entry_id: Option<Uuid>,
}

/// Records what was actually spent on a plan (or corrects it).
pub async fn record(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<RecordInput>,
) -> AppResult<Json<PlanDto>> {
    let id = id.to_string();
    let plan = visible(&state, &user, &id).await?;
    let amount = pennoly_core::check_amount(req.amount).map_err(AppError::bad)?;
    let date = match req.date.as_deref() {
        Some(d) => NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").map_err(|_| AppError::bad("the date must look like 2026-11-25"))?,
        None => today(),
    }
    .to_string();
    let method = clean_method(req.method.as_deref())?;
    let paid_by = if plan.owner_id.is_some() {
        user.id.clone()
    } else if let Some(p) = req.paid_by {
        active_member(&state, &p.to_string()).await?;
        p.to_string()
    } else {
        user.id.clone()
    };
    let note = pennoly_core::clean_note(req.note.as_deref(), 500)?.or_else(|| Some(plan.name.clone()));
    let now = now_ms();
    match &plan.entry_id {
        Some(entry_id) => {
            sqlx::query("UPDATE entries SET amount = ?, date = ?, method = ?, paid_by = ?, note = ?, updated_at = ? WHERE id = ?")
                .bind(amount)
                .bind(&date)
                .bind(method)
                .bind(&paid_by)
                .bind(&note)
                .bind(now)
                .bind(entry_id)
                .execute(&state.db)
                .await?;
        }
        None => {
            let entry_id = req.entry_id.map(|e| e.to_string()).unwrap_or_else(new_id);
            sqlx::query(
                "INSERT INTO entries (id, kind, owner_id, amount, category_id, date, note, paid_by, method, created_by,
                     created_at, updated_at, planned_id)
                 VALUES (?, 'expense', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&entry_id)
            .bind(&plan.owner_id)
            .bind(amount)
            .bind(&plan.category_id)
            .bind(&date)
            .bind(&note)
            .bind(&paid_by)
            .bind(method)
            .bind(&user.id)
            .bind(now)
            .bind(now)
            .bind(&id)
            .execute(&state.db)
            .await?;
        }
    }
    Ok(Json(visible(&state, &user, &id).await?.into()))
}

/// Takes back a recording (deletes its entry); the plan is open again.
pub async fn unrecord(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let id = id.to_string();
    visible(&state, &user, &id).await?;
    let n = sqlx::query("DELETE FROM entries WHERE planned_id = ?").bind(&id).execute(&state.db).await?.rows_affected();
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(json!({ "ok": true })))
}
