//! Recurring bills and their payments.
//!
//! A bill is a schedule. Each month it is due, it is paid (an ordinary
//! entry that remembers the bill and month), skipped, or still open. Paying
//! is `PUT /bills/{id}/payments/{month}`: doing it twice updates the same
//! payment, so it is safe to retry.

use axum::Json;
use axum::extract::{Path, Query, State};
use chrono::{DateTime, NaiveDate, Utc};
use pennoly_core::{Month, Recurrence};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use uuid::Uuid;

use super::entries::{active_member, category_kind, parse_month};
use crate::auth::CurrentUser;
use crate::db::{iso, new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Debug, Clone, FromRow)]
pub struct BillRow {
    pub id: String,
    pub name: String,
    pub owner_id: Option<String>,
    pub category_id: String,
    pub amount: i64,
    pub variable: bool,
    pub every_months: i64,
    pub due_day: i64,
    pub start_month: String,
    pub end_month: Option<String>,
    pub paid_by: Option<String>,
    pub method: Option<String>,
    pub note: Option<String>,
    pub remind_days: i64,
    pub active: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

const COLS: &str = "b.id, b.name, b.owner_id, b.category_id, b.amount, b.variable, b.every_months, b.due_day, \
     b.start_month, b.end_month, b.paid_by, b.method, b.note, b.remind_days, b.active, b.created_at, b.updated_at";

impl BillRow {
    pub fn recurrence(&self) -> Recurrence {
        Recurrence {
            every_months: self.every_months as u32,
            due_day: self.due_day as u32,
            start: self.start_month.parse().unwrap_or_else(|_| Month::of(Utc::now().date_naive())),
            end: self.end_month.as_deref().and_then(|m| m.parse().ok()),
        }
    }
}

#[derive(Serialize)]
pub struct BillDto {
    id: String,
    name: String,
    book: &'static str,
    category_id: String,
    amount: i64,
    variable: bool,
    every_months: i64,
    due_day: i64,
    start_month: String,
    end_month: Option<String>,
    paid_by: Option<String>,
    method: Option<String>,
    note: Option<String>,
    remind_days: i64,
    active: bool,
    /// The next due date from today that is not yet paid or skipped.
    next_due: Option<NaiveDate>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

pub(super) fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

pub(super) async fn closed_months(state: &AppState, bill_id: &str) -> AppResult<Vec<String>> {
    Ok(sqlx::query_scalar(
        "SELECT bill_month FROM entries WHERE bill_id = ? UNION SELECT month FROM bill_skips WHERE bill_id = ?",
    )
    .bind(bill_id)
    .bind(bill_id)
    .fetch_all(&state.db)
    .await?)
}

async fn to_dto(state: &AppState, b: BillRow) -> AppResult<BillDto> {
    let closed = closed_months(state, &b.id).await?;
    let next_due = if b.active {
        b.recurrence()
            .next_months(Month::of(today()), 24)
            .into_iter()
            .find(|m| !closed.contains(&m.to_string()))
            .map(|m| m.day_clamped(b.due_day as u32))
    } else {
        None
    };
    Ok(BillDto {
        id: b.id,
        name: b.name,
        book: if b.owner_id.is_some() { "personal" } else { "family" },
        category_id: b.category_id,
        amount: b.amount,
        variable: b.variable,
        every_months: b.every_months,
        due_day: b.due_day,
        start_month: b.start_month,
        end_month: b.end_month,
        paid_by: b.paid_by,
        method: b.method,
        note: b.note,
        remind_days: b.remind_days,
        active: b.active,
        next_due,
        created_at: iso(b.created_at),
        updated_at: iso(b.updated_at),
    })
}

pub(super) async fn visible_bills(state: &AppState, user: &CurrentUser) -> AppResult<Vec<BillRow>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {COLS} FROM bills b WHERE b.owner_id IS NULL OR b.owner_id = ? ORDER BY b.due_day, b.name COLLATE NOCASE"
    ))
    .bind(&user.id)
    .fetch_all(&state.db)
    .await?)
}

async fn visible_bill(state: &AppState, user: &CurrentUser, id: &str) -> AppResult<BillRow> {
    sqlx::query_as(&format!("SELECT {COLS} FROM bills b WHERE b.id = ? AND (b.owner_id IS NULL OR b.owner_id = ?)"))
        .bind(id)
        .bind(&user.id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn list(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<Vec<BillDto>>> {
    let mut out = Vec::new();
    for b in visible_bills(&state, &user).await? {
        out.push(to_dto(&state, b).await?);
    }
    Ok(Json(out))
}

pub async fn get_one(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<BillDto>> {
    let b = visible_bill(&state, &user, &id.to_string()).await?;
    Ok(Json(to_dto(&state, b).await?))
}

// ---- create / update / delete ----------------------------------------------------

#[derive(Deserialize)]
pub struct BillInput {
    name: String,
    book: String,
    category_id: Uuid,
    amount: i64,
    #[serde(default)]
    variable: bool,
    every_months: i64,
    due_day: i64,
    start_month: String,
    end_month: Option<String>,
    paid_by: Option<Uuid>,
    method: Option<String>,
    note: Option<String>,
    #[serde(default = "three")]
    remind_days: i64,
    #[serde(default = "yes")]
    active: bool,
}

fn three() -> i64 {
    3
}
fn yes() -> bool {
    true
}

struct CleanBill {
    name: String,
    personal: bool,
    category_id: String,
    amount: i64,
    variable: bool,
    every_months: i64,
    due_day: i64,
    start: Month,
    end: Option<Month>,
    paid_by: Option<String>,
    method: Option<&'static str>,
    note: Option<String>,
    remind_days: i64,
    active: bool,
}

pub fn clean_method(raw: Option<&str>) -> AppResult<Option<&'static str>> {
    match raw.map(str::trim).filter(|m| !m.is_empty()) {
        None => Ok(None),
        Some("cash") => Ok(Some("cash")),
        Some("upi") => Ok(Some("upi")),
        Some("card") => Ok(Some("card")),
        Some("bank") => Ok(Some("bank")),
        Some(_) => Err(AppError::bad("payment method must be cash, upi, card or bank")),
    }
}

async fn clean(state: &AppState, user: &CurrentUser, req: BillInput) -> AppResult<CleanBill> {
    let name = pennoly_core::clean_label(&req.name, 60)?;
    let personal = match req.book.as_str() {
        "family" => false,
        "personal" => true,
        _ => return Err(AppError::bad("book must be family or personal")),
    };
    let category_id = req.category_id.to_string();
    if category_kind(state, &category_id).await? != "expense" {
        return Err(AppError::bad("a bill needs an expense category"));
    }
    let amount = pennoly_core::check_amount(req.amount).map_err(AppError::bad)?;
    let start: Month = req.start_month.parse().map_err(AppError::bad)?;
    let end: Option<Month> = req.end_month.as_deref().filter(|m| !m.trim().is_empty()).map(str::parse).transpose().map_err(AppError::bad)?;
    let rec = Recurrence {
        every_months: u32::try_from(req.every_months).unwrap_or(0),
        due_day: u32::try_from(req.due_day).unwrap_or(0),
        start,
        end,
    };
    rec.check().map_err(AppError::bad)?;
    if !(0..=30).contains(&req.remind_days) {
        return Err(AppError::bad("reminders can be 0 to 30 days before"));
    }
    let paid_by = if personal {
        Some(user.id.clone())
    } else {
        match req.paid_by {
            Some(p) => {
                active_member(state, &p.to_string()).await?;
                Some(p.to_string())
            }
            None => None,
        }
    };
    Ok(CleanBill {
        name,
        personal,
        category_id,
        amount,
        variable: req.variable,
        every_months: req.every_months,
        due_day: req.due_day,
        start,
        end,
        paid_by,
        method: clean_method(req.method.as_deref())?,
        note: pennoly_core::clean_note(req.note.as_deref(), 300)?,
        remind_days: req.remind_days,
        active: req.active,
    })
}

pub async fn create(State(state): State<AppState>, user: CurrentUser, Json(req): Json<BillInput>) -> AppResult<Json<BillDto>> {
    let b = clean(&state, &user, req).await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM bills").fetch_one(&state.db).await?;
    if count >= 500 {
        return Err(AppError::bad("that is a lot of bills; remove some first"));
    }
    let id = new_id();
    let now = now_ms();
    sqlx::query(
        "INSERT INTO bills (id, name, owner_id, category_id, amount, variable, every_months, due_day, start_month,
             end_month, paid_by, method, note, remind_days, active, created_by, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&b.name)
    .bind(b.personal.then(|| user.id.clone()))
    .bind(&b.category_id)
    .bind(b.amount)
    .bind(b.variable)
    .bind(b.every_months)
    .bind(b.due_day)
    .bind(b.start.to_string())
    .bind(b.end.map(|m| m.to_string()))
    .bind(&b.paid_by)
    .bind(b.method)
    .bind(&b.note)
    .bind(b.remind_days)
    .bind(b.active)
    .bind(&user.id)
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await?;
    let row = visible_bill(&state, &user, &id).await?;
    Ok(Json(to_dto(&state, row).await?))
}

pub async fn update(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<BillInput>,
) -> AppResult<Json<BillDto>> {
    let id = id.to_string();
    let old = visible_bill(&state, &user, &id).await?;
    let b = clean(&state, &user, req).await?;
    // Making a family bill private hides it from everyone else: only the
    // person who added it may do that.
    let created_by: Option<String> = sqlx::query_scalar("SELECT created_by FROM bills WHERE id = ?").bind(&id).fetch_one(&state.db).await?;
    if old.owner_id.is_none() && b.personal && created_by.as_deref() != Some(user.id.as_str()) {
        return Err(AppError::Forbidden);
    }
    sqlx::query(
        "UPDATE bills SET name = ?, owner_id = ?, category_id = ?, amount = ?, variable = ?, every_months = ?,
             due_day = ?, start_month = ?, end_month = ?, paid_by = ?, method = ?, note = ?, remind_days = ?,
             active = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&b.name)
    .bind(b.personal.then(|| user.id.clone()))
    .bind(&b.category_id)
    .bind(b.amount)
    .bind(b.variable)
    .bind(b.every_months)
    .bind(b.due_day)
    .bind(b.start.to_string())
    .bind(b.end.map(|m| m.to_string()))
    .bind(&b.paid_by)
    .bind(b.method)
    .bind(&b.note)
    .bind(b.remind_days)
    .bind(b.active)
    .bind(now_ms())
    .bind(&id)
    .execute(&state.db)
    .await?;
    let row = visible_bill(&state, &user, &id).await?;
    Ok(Json(to_dto(&state, row).await?))
}

/// Removes a bill. Payments already made stay as ordinary expenses.
pub async fn remove(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let id = id.to_string();
    visible_bill(&state, &user, &id).await?;
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE entries SET bill_id = NULL, bill_month = NULL WHERE bill_id = ?").bind(&id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM bills WHERE id = ?").bind(&id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

// ---- what is due ---------------------------------------------------------------

#[derive(Deserialize)]
pub struct DueQuery {
    month: Option<String>,
}

#[derive(Serialize)]
pub struct Occurrence {
    bill: BillDto,
    month: Month,
    due_date: NaiveDate,
    /// paid, skipped, overdue, today, soon or upcoming.
    status: &'static str,
    /// The payment, when paid.
    entry_id: Option<String>,
    paid_amount: Option<i64>,
    paid_on: Option<String>,
}

#[derive(Serialize)]
pub struct DueList {
    month: Month,
    items: Vec<Occurrence>,
    /// Still to pay (open and overdue), at the expected amounts.
    due_total: i64,
    paid_total: i64,
}

/// Overdue bills from this many earlier months are shown too.
const LOOK_BACK_MONTHS: i32 = 3;

pub async fn due(State(state): State<AppState>, user: CurrentUser, Query(q): Query<DueQuery>) -> AppResult<Json<DueList>> {
    let month = parse_month(q.month.as_deref())?;
    Ok(Json(due_list(&state, &user, month).await?))
}

pub async fn due_list(state: &AppState, user: &CurrentUser, month: Month) -> AppResult<DueList> {
    let today = today();
    let current = Month::of(today);
    let bills = visible_bills(state, user).await?;
    let mut items = Vec::new();
    let (mut due_total, mut paid_total) = (0, 0);
    for bill in bills.into_iter().filter(|b| b.active) {
        let rec = bill.recurrence();
        // The month asked for, and (when looking at this month) unpaid bills of the last few months.
        let mut months = vec![month];
        if month == current {
            months.extend((1..=LOOK_BACK_MONTHS).map(|n| month.plus_months(-n)));
        }
        for m in months {
            let Some(due_date) = rec.due_date(m) else { continue };
            let payment: Option<(String, i64, String)> =
                sqlx::query_as("SELECT id, amount, date FROM entries WHERE bill_id = ? AND bill_month = ?")
                    .bind(&bill.id)
                    .bind(m.to_string())
                    .fetch_optional(&state.db)
                    .await?;
            let skipped: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM bill_skips WHERE bill_id = ? AND month = ?)")
                .bind(&bill.id)
                .bind(m.to_string())
                .fetch_one(&state.db)
                .await?;
            let status = match (&payment, skipped) {
                (Some(_), _) => "paid",
                (None, true) => "skipped",
                _ if due_date < today => "overdue",
                _ if due_date == today => "today",
                _ if (due_date - today).num_days() <= bill.remind_days => "soon",
                _ => "upcoming",
            };
            // Earlier months only matter while they are still unpaid.
            if m != month && status != "overdue" {
                continue;
            }
            match status {
                "paid" => paid_total += payment.as_ref().map(|p| p.1).unwrap_or(0),
                "skipped" => {}
                _ => due_total += bill.amount,
            }
            items.push(Occurrence {
                bill: to_dto(state, bill.clone()).await?,
                month: m,
                due_date,
                status,
                entry_id: payment.as_ref().map(|p| p.0.clone()),
                paid_amount: payment.as_ref().map(|p| p.1),
                paid_on: payment.map(|p| p.2),
            });
        }
    }
    // Overdue first, then by due date.
    items.sort_by_key(|o| (o.status != "overdue", o.status == "paid" || o.status == "skipped", o.due_date));
    Ok(DueList { month, items, due_total, paid_total })
}

// ---- paying and skipping --------------------------------------------------------

#[derive(Deserialize)]
pub struct PayInput {
    amount: i64,
    date: Option<String>,
    method: Option<String>,
    paid_by: Option<Uuid>,
    note: Option<String>,
    /// The id for a new payment entry (lets the app pay offline and retry).
    entry_id: Option<Uuid>,
}

fn bill_month(raw: &str, bill: &BillRow) -> AppResult<Month> {
    let month: Month = raw.parse().map_err(AppError::bad)?;
    if !bill.recurrence().is_due_in(month) {
        return Err(AppError::bad("this bill is not due in that month"));
    }
    Ok(month)
}

/// Records (or corrects) the payment of a bill for a month.
pub async fn pay(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, month)): Path<(Uuid, String)>,
    Json(req): Json<PayInput>,
) -> AppResult<Json<Value>> {
    let bill = visible_bill(&state, &user, &id.to_string()).await?;
    let month = bill_month(&month, &bill)?;
    let amount = pennoly_core::check_amount(req.amount).map_err(AppError::bad)?;
    let date = match req.date.as_deref() {
        Some(d) => NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").map_err(|_| AppError::bad("the date must look like 2026-11-25"))?,
        None => today(),
    }
    .to_string();
    let method = clean_method(req.method.as_deref())?.or(bill.method.as_deref().and_then(|m| clean_method(Some(m)).ok().flatten()));
    let paid_by = if bill.owner_id.is_some() {
        Some(user.id.clone())
    } else if let Some(p) = req.paid_by {
        active_member(&state, &p.to_string()).await?;
        Some(p.to_string())
    } else {
        Some(bill.paid_by.clone().unwrap_or_else(|| user.id.clone()))
    };
    let note = pennoly_core::clean_note(req.note.as_deref(), 500)?.or_else(|| Some(bill.name.clone()));
    let now = now_ms();
    let mut tx = state.db.begin().await?;
    let existing: Option<String> = sqlx::query_scalar("SELECT id FROM entries WHERE bill_id = ? AND bill_month = ?")
        .bind(&bill.id)
        .bind(month.to_string())
        .fetch_optional(&mut *tx)
        .await?;
    let entry_id = match existing {
        Some(entry_id) => {
            sqlx::query("UPDATE entries SET amount = ?, date = ?, method = ?, paid_by = ?, note = ?, updated_at = ? WHERE id = ?")
                .bind(amount)
                .bind(&date)
                .bind(method)
                .bind(&paid_by)
                .bind(&note)
                .bind(now)
                .bind(&entry_id)
                .execute(&mut *tx)
                .await?;
            entry_id
        }
        None => {
            let entry_id = req.entry_id.map(|e| e.to_string()).unwrap_or_else(new_id);
            sqlx::query(
                "INSERT INTO entries (id, kind, owner_id, amount, category_id, date, note, paid_by, method, created_by,
                     created_at, updated_at, bill_id, bill_month)
                 VALUES (?, 'expense', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&entry_id)
            .bind(&bill.owner_id)
            .bind(amount)
            .bind(&bill.category_id)
            .bind(&date)
            .bind(&note)
            .bind(&paid_by)
            .bind(method)
            .bind(&user.id)
            .bind(now)
            .bind(now)
            .bind(&bill.id)
            .bind(month.to_string())
            .execute(&mut *tx)
            .await?;
            entry_id
        }
    };
    sqlx::query("DELETE FROM bill_skips WHERE bill_id = ? AND month = ?").bind(&bill.id).bind(month.to_string()).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true, "entry_id": entry_id })))
}

/// Takes back a payment (deletes its entry).
pub async fn unpay(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, month)): Path<(Uuid, String)>,
) -> AppResult<Json<Value>> {
    let bill = visible_bill(&state, &user, &id.to_string()).await?;
    let month: Month = month.parse().map_err(AppError::bad)?;
    let n = sqlx::query("DELETE FROM entries WHERE bill_id = ? AND bill_month = ?")
        .bind(&bill.id)
        .bind(month.to_string())
        .execute(&state.db)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn skip(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, month)): Path<(Uuid, String)>,
) -> AppResult<Json<Value>> {
    let bill = visible_bill(&state, &user, &id.to_string()).await?;
    let month = bill_month(&month, &bill)?;
    let paid: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM entries WHERE bill_id = ? AND bill_month = ?)")
        .bind(&bill.id)
        .bind(month.to_string())
        .fetch_one(&state.db)
        .await?;
    if paid {
        return Err(AppError::Conflict("this month is already paid".into()));
    }
    sqlx::query("INSERT INTO bill_skips (bill_id, month, created_by, created_at) VALUES (?, ?, ?, ?) ON CONFLICT DO NOTHING")
        .bind(&bill.id)
        .bind(month.to_string())
        .bind(&user.id)
        .bind(now_ms())
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn unskip(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, month)): Path<(Uuid, String)>,
) -> AppResult<Json<Value>> {
    let bill = visible_bill(&state, &user, &id.to_string()).await?;
    sqlx::query("DELETE FROM bill_skips WHERE bill_id = ? AND month = ?").bind(&bill.id).bind(month).execute(&state.db).await?;
    Ok(Json(json!({ "ok": true })))
}
