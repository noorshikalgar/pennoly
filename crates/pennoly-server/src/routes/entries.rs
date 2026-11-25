//! Entries (expenses and income) and the month summary.
//!
//! Everyone sees the Family book; a Personal book is seen by its owner only.
//! `PUT /entries/{id}` creates or updates: the app picks the id, so an entry
//! made offline can be sent again and again without ever duplicating.

use axum::Json;
use axum::extract::{Path, Query, State};
use chrono::{DateTime, NaiveDate, Utc};
use pennoly_core::Month;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use uuid::Uuid;

use crate::auth::CurrentUser;
use crate::db::{iso, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(FromRow)]
pub struct EntryRow {
    id: String,
    kind: String,
    owner_id: Option<String>,
    amount: i64,
    category_id: String,
    date: String,
    note: Option<String>,
    paid_by: Option<String>,
    method: Option<String>,
    created_by: Option<String>,
    created_at: i64,
    updated_at: i64,
    bill_id: Option<String>,
    bill_month: Option<String>,
    planned_id: Option<String>,
    list_id: Option<String>,
}

pub const ENTRY_COLS: &str =
    "e.id, e.kind, e.owner_id, e.amount, e.category_id, e.date, e.note, e.paid_by, e.method, e.created_by, e.created_at, e.updated_at, e.bill_id, e.bill_month, e.planned_id, e.list_id";

#[derive(Serialize)]
pub struct EntryDto {
    id: String,
    kind: String,
    book: &'static str,
    amount: i64,
    category_id: String,
    date: String,
    note: Option<String>,
    paid_by: Option<String>,
    method: Option<String>,
    created_by: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    /// Set when the entry is the payment of a bill.
    bill_id: Option<String>,
    bill_month: Option<String>,
    planned_id: Option<String>,
    list_id: Option<String>,
}

impl From<EntryRow> for EntryDto {
    fn from(r: EntryRow) -> Self {
        EntryDto {
            id: r.id,
            kind: r.kind,
            book: if r.owner_id.is_some() { "personal" } else { "family" },
            amount: r.amount,
            category_id: r.category_id,
            date: r.date,
            note: r.note,
            paid_by: r.paid_by,
            method: r.method,
            created_by: r.created_by,
            created_at: iso(r.created_at),
            updated_at: iso(r.updated_at),
            bill_id: r.bill_id,
            bill_month: r.bill_month,
            planned_id: r.planned_id,
            list_id: r.list_id,
        }
    }
}

/// Which books a request looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookFilter {
    All,
    Family,
    Personal,
}

impl BookFilter {
    pub fn parse(raw: Option<&str>) -> AppResult<Self> {
        match raw.unwrap_or("all") {
            "all" => Ok(BookFilter::All),
            "family" => Ok(BookFilter::Family),
            "personal" => Ok(BookFilter::Personal),
            _ => Err(AppError::bad("book must be all, family or personal")),
        }
    }

    /// The same condition on another table's `owner_id` (`alias` is its alias).
    pub fn sql_on(self, alias: &str) -> String {
        self.sql().replace("e.owner_id", &format!("{alias}.owner_id"))
    }

    /// SQL condition on `e.owner_id`; the single `?` is the user's id.
    pub fn sql(self) -> &'static str {
        match self {
            BookFilter::All => "(e.owner_id IS NULL OR e.owner_id = ?)",
            BookFilter::Family => "(e.owner_id IS NULL AND ? IS NOT NULL)",
            BookFilter::Personal => "e.owner_id = ?",
        }
    }
}

pub fn parse_month(raw: Option<&str>) -> AppResult<Month> {
    match raw {
        Some(m) => m.parse().map_err(AppError::bad),
        None => Ok(Month::of(chrono::Local::now().date_naive())),
    }
}

#[derive(Deserialize)]
pub struct ListQuery {
    month: Option<String>,
    book: Option<String>,
    kind: Option<String>,
    category: Option<Uuid>,
    paid_by: Option<Uuid>,
    q: Option<String>,
    limit: Option<i64>,
}

pub async fn list(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<ListQuery>,
) -> AppResult<Json<Vec<EntryDto>>> {
    let month = parse_month(q.month.as_deref())?;
    let book = BookFilter::parse(q.book.as_deref())?;
    let kind = q.kind.as_deref().map(super::categories::clean_kind).transpose()?;
    let search = q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(|s| {
        let escaped = s.to_lowercase().replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        format!("%{escaped}%")
    });
    let rows: Vec<EntryRow> = sqlx::query_as(&format!(
        "SELECT {ENTRY_COLS} FROM entries e
         WHERE {} AND e.date >= ? AND e.date <= ?
           AND (? IS NULL OR e.kind = ?)
           AND (? IS NULL OR e.category_id = ?)
           AND (? IS NULL OR e.paid_by = ?)
           AND (? IS NULL OR lower(e.note) LIKE ? ESCAPE '\\')
         ORDER BY e.date DESC, e.created_at DESC
         LIMIT ?",
        book.sql()
    ))
    .bind(&user.id)
    .bind(month.first_day().to_string())
    .bind(month.last_day().to_string())
    .bind(kind)
    .bind(kind)
    .bind(q.category.map(|c| c.to_string()))
    .bind(q.category.map(|c| c.to_string()))
    .bind(q.paid_by.map(|p| p.to_string()))
    .bind(q.paid_by.map(|p| p.to_string()))
    .bind(&search)
    .bind(&search)
    .bind(q.limit.unwrap_or(2000).clamp(1, 5000))
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

#[derive(Deserialize)]
pub struct EntryInput {
    kind: String,
    book: String,
    amount: i64,
    category_id: Uuid,
    date: String,
    note: Option<String>,
    paid_by: Option<Uuid>,
    method: Option<String>,
}

fn clean_date(raw: &str) -> AppResult<String> {
    let date = NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d").map_err(|_| AppError::bad("the date must look like 2026-11-25"))?;
    if !(2000..=2100).contains(&chrono::Datelike::year(&date)) {
        return Err(AppError::bad("the date is out of range"));
    }
    Ok(date.to_string())
}

fn clean_method(raw: Option<&str>) -> AppResult<Option<&'static str>> {
    match raw.map(str::trim).filter(|m| !m.is_empty()) {
        None => Ok(None),
        Some("cash") => Ok(Some("cash")),
        Some("upi") => Ok(Some("upi")),
        Some("card") => Ok(Some("card")),
        Some("bank") => Ok(Some("bank")),
        Some(_) => Err(AppError::bad("payment method must be cash, upi, card or bank")),
    }
}

/// Checks that a member exists and is active (for "paid by").
pub async fn active_member(state: &AppState, id: &str) -> AppResult<()> {
    let ok: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE id = ? AND disabled_at IS NULL)")
        .bind(id)
        .fetch_one(&state.db)
        .await?;
    if ok { Ok(()) } else { Err(AppError::bad("unknown family member")) }
}

pub async fn category_kind(state: &AppState, id: &str) -> AppResult<String> {
    sqlx::query_scalar("SELECT kind FROM categories WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::bad("unknown category"))
}

async fn visible_entry(state: &AppState, user: &CurrentUser, id: &str) -> AppResult<Option<EntryRow>> {
    Ok(sqlx::query_as(&format!("SELECT {ENTRY_COLS} FROM entries e WHERE e.id = ? AND (e.owner_id IS NULL OR e.owner_id = ?)"))
        .bind(id)
        .bind(&user.id)
        .fetch_optional(&state.db)
        .await?)
}

pub async fn get_one(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<EntryDto>> {
    Ok(Json(visible_entry(&state, &user, &id.to_string()).await?.ok_or(AppError::NotFound)?.into()))
}

/// Creates the entry with this id, or updates it if it exists.
pub async fn put(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<EntryInput>,
) -> AppResult<Json<EntryDto>> {
    let id = id.to_string();
    let kind = super::categories::clean_kind(&req.kind)?;
    let personal = match req.book.as_str() {
        "family" => false,
        "personal" => true,
        _ => return Err(AppError::bad("book must be family or personal")),
    };
    let amount = pennoly_core::check_amount(req.amount).map_err(AppError::bad)?;
    let category_id = req.category_id.to_string();
    if category_kind(&state, &category_id).await? != kind {
        return Err(AppError::bad("this category is for a different kind of entry"));
    }
    let date = clean_date(&req.date)?;
    let note = pennoly_core::clean_note(req.note.as_deref(), 500)?;
    let method = clean_method(req.method.as_deref())?;
    let owner = personal.then(|| user.id.clone());

    // An id that exists but is not visible (someone else's personal entry)
    // looks the same as "not found", and is never overwritten.
    let taken: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM entries WHERE id = ?)")
        .bind(&id)
        .fetch_one(&state.db)
        .await?;
    let existing = visible_entry(&state, &user, &id).await?;
    if taken && existing.is_none() {
        return Err(AppError::NotFound);
    }

    // Who paid: a personal entry is always its owner's. For a family entry,
    // the payer given; when none is given, an edit keeps the original payer
    // (correcting the amount must not move the expense to whoever fixed it).
    let paid_by: Option<String> = if personal {
        Some(user.id.clone())
    } else if let Some(who) = req.paid_by.map(|p| p.to_string()) {
        active_member(&state, &who).await?;
        Some(who)
    } else {
        match &existing {
            Some(old) if old.owner_id.is_none() => old.paid_by.clone(),
            _ => Some(user.id.clone()),
        }
    };
    let now = now_ms();
    match existing {
        Some(old) => {
            // Moving a shared entry into a personal book hides it from the
            // family; only the person who added it may do that.
            if old.owner_id.is_none() && personal && old.created_by.as_deref() != Some(user.id.as_str()) {
                return Err(AppError::Forbidden);
            }
            // A bill payment, a recorded plan or a shopping trip belongs to
            // its bill's, plan's or list's book.
            let linked = old.bill_id.is_some() || old.planned_id.is_some() || old.list_id.is_some();
            if linked && (old.owner_id.is_some() != personal || kind != "expense") {
                return Err(AppError::Conflict("this entry pays a bill, a plan or a shopping list; it stays an expense in the same book".into()));
            }
            sqlx::query(
                "UPDATE entries SET kind = ?, owner_id = ?, amount = ?, category_id = ?, date = ?, note = ?,
                     paid_by = ?, method = ?, updated_at = ? WHERE id = ?",
            )
            .bind(kind)
            .bind(&owner)
            .bind(amount)
            .bind(&category_id)
            .bind(&date)
            .bind(&note)
            .bind(&paid_by)
            .bind(method)
            .bind(now)
            .bind(&id)
            .execute(&state.db)
            .await?;
        }
        None => {
            sqlx::query(
                "INSERT INTO entries (id, kind, owner_id, amount, category_id, date, note, paid_by, method,
                     created_by, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(kind)
            .bind(&owner)
            .bind(amount)
            .bind(&category_id)
            .bind(&date)
            .bind(&note)
            .bind(&paid_by)
            .bind(method)
            .bind(&user.id)
            .bind(now)
            .bind(now)
            .execute(&state.db)
            .await?;
        }
    }
    Ok(Json(visible_entry(&state, &user, &id).await?.ok_or(AppError::NotFound)?.into()))
}

pub async fn remove(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let n = sqlx::query("DELETE FROM entries WHERE id = ? AND (owner_id IS NULL OR owner_id = ?)")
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

// ---- month summary ------------------------------------------------------------

#[derive(Deserialize)]
pub struct SummaryQuery {
    month: Option<String>,
    book: Option<String>,
}

#[derive(Serialize, FromRow)]
pub struct CategoryTotal {
    category_id: String,
    kind: String,
    total: i64,
    count: i64,
}

#[derive(Serialize, FromRow)]
pub struct PersonTotal {
    user_id: Option<String>,
    total: i64,
}

#[derive(Serialize, FromRow)]
pub struct DayTotal {
    date: String,
    total: i64,
}

#[derive(Serialize)]
pub struct Summary {
    month: Month,
    expense: i64,
    income: i64,
    /// Spent in the previous month, for "more / less than last month".
    prev_expense: i64,
    by_category: Vec<CategoryTotal>,
    /// Who paid the family's expenses.
    by_person: Vec<PersonTotal>,
    by_day: Vec<DayTotal>,
}

pub async fn month_totals(state: &AppState, user: &CurrentUser, book: BookFilter, month: Month) -> AppResult<(i64, i64)> {
    let (expense, income): (i64, i64) = sqlx::query_as(&format!(
        "SELECT coalesce(sum(CASE WHEN e.kind = 'expense' THEN e.amount END), 0),
                coalesce(sum(CASE WHEN e.kind = 'income' THEN e.amount END), 0)
         FROM entries e WHERE {} AND e.date >= ? AND e.date <= ?",
        book.sql()
    ))
    .bind(&user.id)
    .bind(month.first_day().to_string())
    .bind(month.last_day().to_string())
    .fetch_one(&state.db)
    .await?;
    Ok((expense, income))
}

pub async fn summary(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<SummaryQuery>,
) -> AppResult<Json<Summary>> {
    let month = parse_month(q.month.as_deref())?;
    let book = BookFilter::parse(q.book.as_deref())?;
    let (first, last) = (month.first_day().to_string(), month.last_day().to_string());
    let (expense, income) = month_totals(&state, &user, book, month).await?;
    let (prev_expense, _) = month_totals(&state, &user, book, month.prev()).await?;
    let by_category: Vec<CategoryTotal> = sqlx::query_as(&format!(
        "SELECT e.category_id, e.kind, sum(e.amount) AS total, count(*) AS count
         FROM entries e WHERE {} AND e.date >= ? AND e.date <= ?
         GROUP BY e.category_id, e.kind ORDER BY total DESC",
        book.sql()
    ))
    .bind(&user.id)
    .bind(&first)
    .bind(&last)
    .fetch_all(&state.db)
    .await?;
    let by_person: Vec<PersonTotal> = if book == BookFilter::Personal {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT e.paid_by AS user_id, sum(e.amount) AS total FROM entries e
             WHERE e.owner_id IS NULL AND e.kind = 'expense' AND e.date >= ? AND e.date <= ?
             GROUP BY e.paid_by ORDER BY total DESC",
        )
        .bind(&first)
        .bind(&last)
        .fetch_all(&state.db)
        .await?
    };
    let by_day: Vec<DayTotal> = sqlx::query_as(&format!(
        "SELECT e.date, sum(e.amount) AS total FROM entries e
         WHERE {} AND e.kind = 'expense' AND e.date >= ? AND e.date <= ?
         GROUP BY e.date ORDER BY e.date",
        book.sql()
    ))
    .bind(&user.id)
    .bind(&first)
    .bind(&last)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(Summary { month, expense, income, prev_expense, by_category, by_person, by_day }))
}
