//! Monthly budgets: a limit per category, or for all spending, in a book.
//!
//! A budget stands every month until it is changed or removed. The family
//! book's budgets are shared; a personal budget is seen only by its owner.

use axum::Json;
use axum::extract::{Path, Query, State};
use pennoly_core::Month;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use uuid::Uuid;

use super::entries::{BookFilter, category_kind, parse_month};
use crate::auth::CurrentUser;
use crate::db::{new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(FromRow)]
struct BudgetRow {
    id: String,
    owner_id: Option<String>,
    category_id: Option<String>,
    amount: i64,
}

#[derive(Serialize)]
pub struct BudgetDto {
    id: String,
    book: &'static str,
    /// None: all spending in the book.
    category_id: Option<String>,
    amount: i64,
    /// Spent in the month asked for, in this budget's book and category.
    spent: i64,
}

#[derive(Serialize)]
pub struct BudgetList {
    month: Month,
    items: Vec<BudgetDto>,
}

#[derive(Deserialize)]
pub struct BudgetQuery {
    month: Option<String>,
    book: Option<String>,
}

async fn spent(state: &AppState, b: &BudgetRow, month: Month) -> AppResult<i64> {
    Ok(sqlx::query_scalar(
        "SELECT coalesce(sum(amount), 0) FROM entries
         WHERE kind = 'expense' AND owner_id IS ?1 AND (?2 IS NULL OR category_id = ?2) AND date >= ?3 AND date <= ?4",
    )
    .bind(&b.owner_id)
    .bind(&b.category_id)
    .bind(month.first_day().to_string())
    .bind(month.last_day().to_string())
    .fetch_one(&state.db)
    .await?)
}

async fn to_dto(state: &AppState, b: BudgetRow, month: Month) -> AppResult<BudgetDto> {
    let spent = spent(state, &b, month).await?;
    Ok(BudgetDto {
        book: if b.owner_id.is_some() { "personal" } else { "family" },
        id: b.id,
        category_id: b.category_id,
        amount: b.amount,
        spent,
    })
}

pub async fn list(State(state): State<AppState>, user: CurrentUser, Query(q): Query<BudgetQuery>) -> AppResult<Json<BudgetList>> {
    let month = parse_month(q.month.as_deref())?;
    let book = BookFilter::parse(q.book.as_deref())?;
    let rows: Vec<BudgetRow> = sqlx::query_as(&format!(
        "SELECT b.id, b.owner_id, b.category_id, b.amount FROM budgets b WHERE {}
         ORDER BY b.owner_id IS NOT NULL, b.category_id IS NOT NULL, b.amount DESC",
        book.sql_on("b")
    ))
    .bind(&user.id)
    .fetch_all(&state.db)
    .await?;
    let mut items = Vec::with_capacity(rows.len());
    for b in rows {
        items.push(to_dto(&state, b, month).await?);
    }
    Ok(Json(BudgetList { month, items }))
}

#[derive(Deserialize)]
pub struct BudgetInput {
    book: String,
    category_id: Option<Uuid>,
    amount: i64,
    month: Option<String>,
}

/// Sets the budget for a book and category, replacing any there was.
pub async fn set(State(state): State<AppState>, user: CurrentUser, Json(req): Json<BudgetInput>) -> AppResult<Json<BudgetDto>> {
    let owner = match req.book.as_str() {
        "family" => None,
        "personal" => Some(user.id.clone()),
        _ => return Err(AppError::bad("book must be family or personal")),
    };
    let category = req.category_id.map(|c| c.to_string());
    if let Some(c) = &category {
        if category_kind(&state, c).await? != "expense" {
            return Err(AppError::bad("a budget needs an expense category"));
        }
    }
    let amount = pennoly_core::check_amount(req.amount).map_err(AppError::bad)?;
    let month = parse_month(req.month.as_deref())?;
    let now = now_ms();
    let mut tx = state.db.begin().await?;
    let existing: Option<String> = sqlx::query_scalar("SELECT id FROM budgets WHERE owner_id IS ? AND category_id IS ?")
        .bind(&owner)
        .bind(&category)
        .fetch_optional(&mut *tx)
        .await?;
    let id = match existing {
        Some(id) => {
            sqlx::query("UPDATE budgets SET amount = ?, updated_at = ? WHERE id = ?").bind(amount).bind(now).bind(&id).execute(&mut *tx).await?;
            id
        }
        None => {
            let count: i64 = sqlx::query_scalar("SELECT count(*) FROM budgets").fetch_one(&mut *tx).await?;
            if count >= 300 {
                return Err(AppError::bad("that is a lot of budgets; remove some first"));
            }
            let id = new_id();
            sqlx::query(
                "INSERT INTO budgets (id, owner_id, category_id, amount, created_by, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(&owner)
            .bind(&category)
            .bind(amount)
            .bind(&user.id)
            .bind(now)
            .bind(now)
            .execute(&mut *tx)
            .await?;
            id
        }
    };
    tx.commit().await?;
    let row = BudgetRow { id, owner_id: owner, category_id: category, amount };
    Ok(Json(to_dto(&state, row, month).await?))
}

pub async fn remove(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let n = sqlx::query("DELETE FROM budgets WHERE id = ? AND (owner_id IS NULL OR owner_id = ?)")
        .bind(id.to_string())
        .bind(&user.id)
        .execute(&state.db)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(json!({ "ok": true })))
}
