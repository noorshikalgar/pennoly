//! Shopping lists: the family fills a list together, sends it to the shop,
//! ticks things off and, when done, records what the shopping cost.
//!
//! Lists belong to the whole family. Items carry ids made by the app, so
//! adding and ticking work offline and are safe to retry.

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

pub const SECTIONS: &[&str] = &[
    "vegetables",
    "fruits",
    "dairy",
    "grains",
    "pulses",
    "spices",
    "snacks",
    "beverages",
    "bakery",
    "frozen",
    "cleaning",
    "personal_care",
    "baby",
    "pooja",
    "other",
];
const UNITS: &[&str] = &["kg", "g", "l", "ml", "pc", "pack", "dozen", "box", "bottle"];
const MAX_ITEMS: i64 = 500;
const MAX_LISTS: i64 = 2000;

// ---- rows and answers -----------------------------------------------------------

#[derive(FromRow)]
struct ListRow {
    id: String,
    name: String,
    month: Option<String>,
    merchant_id: Option<String>,
    created_by: Option<String>,
    created_at: i64,
    updated_at: i64,
    item_count: i64,
    checked_count: i64,
    estimate: i64,
    entry_id: Option<String>,
    spent: Option<i64>,
    spent_on: Option<String>,
}

const LIST_SELECT: &str = "SELECT l.id, l.name, l.month, l.merchant_id, l.created_by, l.created_at, l.updated_at,
        (SELECT count(*) FROM list_items i WHERE i.list_id = l.id) AS item_count,
        (SELECT count(*) FROM list_items i WHERE i.list_id = l.id AND i.checked = 1) AS checked_count,
        (SELECT coalesce(sum(i.price), 0) FROM list_items i WHERE i.list_id = l.id) AS estimate,
        e.id AS entry_id, e.amount AS spent, e.date AS spent_on
     FROM lists l LEFT JOIN entries e ON e.list_id = l.id";

#[derive(Serialize)]
pub struct ListDto {
    id: String,
    name: String,
    month: Option<String>,
    merchant_id: Option<String>,
    created_by: Option<String>,
    item_count: i64,
    checked_count: i64,
    /// The sum of the items' price estimates.
    estimate: i64,
    /// The expense "done shopping" recorded.
    entry_id: Option<String>,
    spent: Option<i64>,
    spent_on: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ListRow> for ListDto {
    fn from(l: ListRow) -> Self {
        ListDto {
            id: l.id,
            name: l.name,
            month: l.month,
            merchant_id: l.merchant_id,
            created_by: l.created_by,
            item_count: l.item_count,
            checked_count: l.checked_count,
            estimate: l.estimate,
            entry_id: l.entry_id,
            spent: l.spent,
            spent_on: l.spent_on,
            created_at: iso(l.created_at),
            updated_at: iso(l.updated_at),
        }
    }
}

#[derive(FromRow, Serialize)]
pub struct ItemDto {
    id: String,
    name: String,
    qty: Option<f64>,
    unit: Option<String>,
    section: String,
    price: Option<i64>,
    note: Option<String>,
    checked: bool,
    sort: i64,
    created_by: Option<String>,
    updated_at: i64,
}

const ITEM_COLS: &str = "id, name, qty, unit, section, price, note, checked, sort, created_by, updated_at";

#[derive(Serialize)]
pub struct ListWithItems {
    #[serde(flatten)]
    list: ListDto,
    items: Vec<ItemDto>,
}

async fn one(state: &AppState, id: &str) -> AppResult<ListRow> {
    sqlx::query_as(&format!("{LIST_SELECT} WHERE l.id = ?")).bind(id).fetch_optional(&state.db).await?.ok_or(AppError::NotFound)
}

async fn items(state: &AppState, list_id: &str) -> AppResult<Vec<ItemDto>> {
    Ok(sqlx::query_as(&format!("SELECT {ITEM_COLS} FROM list_items WHERE list_id = ? ORDER BY sort, created_at"))
        .bind(list_id)
        .fetch_all(&state.db)
        .await?)
}

async fn with_items(state: &AppState, id: &str) -> AppResult<ListWithItems> {
    let list = one(state, id).await?;
    let items = items(state, id).await?;
    Ok(ListWithItems { list: list.into(), items })
}

async fn touch(state: &AppState, list_id: &str) -> AppResult<()> {
    sqlx::query("UPDATE lists SET updated_at = ? WHERE id = ?").bind(now_ms()).bind(list_id).execute(&state.db).await?;
    Ok(())
}

// ---- lists ----------------------------------------------------------------------

/// Open lists first (latest change first), then the ones already shopped.
pub async fn list(State(state): State<AppState>, _user: CurrentUser) -> AppResult<Json<Vec<ListDto>>> {
    let rows: Vec<ListRow> = sqlx::query_as(&format!(
        "{LIST_SELECT} ORDER BY e.id IS NOT NULL, CASE WHEN e.id IS NULL THEN l.updated_at END DESC, e.date DESC, l.updated_at DESC LIMIT 200"
    ))
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows.into_iter().map(ListDto::from).collect()))
}

pub async fn get_one(State(state): State<AppState>, _user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<ListWithItems>> {
    Ok(Json(with_items(&state, &id.to_string()).await?))
}

#[derive(Deserialize)]
pub struct ListInput {
    name: String,
    month: Option<String>,
    merchant_id: Option<Uuid>,
    /// Start with the items of this earlier list (all unticked).
    copy_from: Option<Uuid>,
}

async fn clean_list(state: &AppState, req: &ListInput) -> AppResult<(String, Option<String>, Option<String>)> {
    let name = pennoly_core::clean_label(&req.name, 60)?;
    let month = match req.month.as_deref().map(str::trim).filter(|m| !m.is_empty()) {
        Some(m) => Some(m.parse::<Month>().map_err(AppError::bad)?.to_string()),
        None => None,
    };
    let merchant = match req.merchant_id {
        Some(m) => {
            let m = m.to_string();
            let known: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM merchants WHERE id = ?)").bind(&m).fetch_one(&state.db).await?;
            if !known {
                return Err(AppError::bad("unknown shop"));
            }
            Some(m)
        }
        None => None,
    };
    Ok((name, month, merchant))
}

pub async fn create(State(state): State<AppState>, user: CurrentUser, Json(req): Json<ListInput>) -> AppResult<Json<ListWithItems>> {
    let (name, month, merchant) = clean_list(&state, &req).await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM lists").fetch_one(&state.db).await?;
    if count >= MAX_LISTS {
        return Err(AppError::bad("that is a lot of lists; remove some old ones first"));
    }
    let copied = match req.copy_from {
        Some(s) => items(&state, &one(&state, &s.to_string()).await?.id).await?,
        None => Vec::new(),
    };
    let id = new_id();
    let now = now_ms();
    let mut tx = state.db.begin().await?;
    sqlx::query("INSERT INTO lists (id, name, month, merchant_id, created_by, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(&name)
        .bind(&month)
        .bind(&merchant)
        .bind(&user.id)
        .bind(now)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    for item in copied {
        sqlx::query(
            "INSERT INTO list_items (id, list_id, name, qty, unit, section, price, note, checked, sort, created_by, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0, ?, ?, ?, ?)",
        )
        .bind(new_id())
        .bind(&id)
        .bind(item.name)
        .bind(item.qty)
        .bind(item.unit)
        .bind(item.section)
        .bind(item.price)
        .bind(item.note)
        .bind(item.sort)
        .bind(&user.id)
        .bind(now)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(Json(with_items(&state, &id).await?))
}

pub async fn update(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ListInput>,
) -> AppResult<Json<ListWithItems>> {
    let id = id.to_string();
    one(&state, &id).await?;
    let (name, month, merchant) = clean_list(&state, &req).await?;
    sqlx::query("UPDATE lists SET name = ?, month = ?, merchant_id = ?, updated_at = ? WHERE id = ?")
        .bind(&name)
        .bind(&month)
        .bind(&merchant)
        .bind(now_ms())
        .bind(&id)
        .execute(&state.db)
        .await?;
    Ok(Json(with_items(&state, &id).await?))
}

/// Removes a list. What its shopping cost stays as an ordinary expense.
pub async fn remove(State(state): State<AppState>, _user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let id = id.to_string();
    one(&state, &id).await?;
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE entries SET list_id = NULL WHERE list_id = ?").bind(&id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM lists WHERE id = ?").bind(&id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

// ---- items ----------------------------------------------------------------------

#[derive(Deserialize)]
pub struct ItemInput {
    name: String,
    qty: Option<f64>,
    unit: Option<String>,
    section: Option<String>,
    price: Option<i64>,
    note: Option<String>,
    #[serde(default)]
    checked: bool,
    sort: Option<i64>,
}

fn clean_section(raw: Option<&str>) -> AppResult<&'static str> {
    let s = raw.map(str::trim).filter(|s| !s.is_empty()).unwrap_or("other");
    SECTIONS.iter().copied().find(|x| *x == s).ok_or_else(|| AppError::bad("unknown section"))
}

fn clean_unit(raw: Option<&str>) -> AppResult<Option<&'static str>> {
    match raw.map(str::trim).filter(|u| !u.is_empty()) {
        None => Ok(None),
        Some(u) => UNITS.iter().copied().find(|x| *x == u).map(Some).ok_or_else(|| AppError::bad("unknown unit")),
    }
}

fn clean_qty(qty: Option<f64>) -> AppResult<Option<f64>> {
    match qty {
        None => Ok(None),
        Some(q) if q.is_finite() && q > 0.0 && q <= 100_000.0 => Ok(Some((q * 1000.0).round() / 1000.0)),
        Some(_) => Err(AppError::bad("quantity must be more than 0")),
    }
}

/// Adds an item, or replaces it when the id is already on this list.
pub async fn put_item(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((list_id, item_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<ItemInput>,
) -> AppResult<Json<ItemDto>> {
    let (list_id, item_id) = (list_id.to_string(), item_id.to_string());
    one(&state, &list_id).await?;
    let name = pennoly_core::clean_label(&req.name, 80)?;
    let qty = clean_qty(req.qty)?;
    let unit = clean_unit(req.unit.as_deref())?;
    let section = clean_section(req.section.as_deref())?;
    let price = match req.price {
        Some(p) => Some(pennoly_core::check_amount(p).map_err(AppError::bad)?),
        None => None,
    };
    let note = pennoly_core::clean_note(req.note.as_deref(), 200)?;
    let now = now_ms();
    let owner: Option<String> = sqlx::query_scalar("SELECT list_id FROM list_items WHERE id = ?").bind(&item_id).fetch_optional(&state.db).await?;
    match owner {
        // An id on another list is never moved or overwritten.
        Some(other) if other != list_id => return Err(AppError::Conflict("that item id is taken".into())),
        Some(_) => {
            sqlx::query(
                "UPDATE list_items SET name = ?, qty = ?, unit = ?, section = ?, price = ?, note = ?, checked = ?,
                     sort = coalesce(?, sort), updated_at = ? WHERE id = ?",
            )
            .bind(&name)
            .bind(qty)
            .bind(unit)
            .bind(section)
            .bind(price)
            .bind(&note)
            .bind(req.checked)
            .bind(req.sort)
            .bind(now)
            .bind(&item_id)
            .execute(&state.db)
            .await?;
        }
        None => {
            let count: i64 = sqlx::query_scalar("SELECT count(*) FROM list_items WHERE list_id = ?").bind(&list_id).fetch_one(&state.db).await?;
            if count >= MAX_ITEMS {
                return Err(AppError::bad("a list holds up to 500 items"));
            }
            let sort = match req.sort {
                Some(s) => s,
                None => sqlx::query_scalar("SELECT coalesce(max(sort), 0) + 1 FROM list_items WHERE list_id = ?")
                    .bind(&list_id)
                    .fetch_one(&state.db)
                    .await?,
            };
            sqlx::query(
                "INSERT INTO list_items (id, list_id, name, qty, unit, section, price, note, checked, sort, created_by, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&item_id)
            .bind(&list_id)
            .bind(&name)
            .bind(qty)
            .bind(unit)
            .bind(section)
            .bind(price)
            .bind(&note)
            .bind(req.checked)
            .bind(sort)
            .bind(&user.id)
            .bind(now)
            .bind(now)
            .execute(&state.db)
            .await?;
        }
    }
    touch(&state, &list_id).await?;
    let item = sqlx::query_as(&format!("SELECT {ITEM_COLS} FROM list_items WHERE id = ?")).bind(&item_id).fetch_one(&state.db).await?;
    Ok(Json(item))
}

#[derive(Deserialize)]
pub struct CheckInput {
    checked: bool,
}

/// Ticks or unticks an item (without touching anything else on it, so two
/// people can tick and edit at the same time).
pub async fn check_item(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path((list_id, item_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CheckInput>,
) -> AppResult<Json<Value>> {
    let list_id = list_id.to_string();
    let n = sqlx::query("UPDATE list_items SET checked = ?, updated_at = ? WHERE id = ? AND list_id = ?")
        .bind(req.checked)
        .bind(now_ms())
        .bind(item_id.to_string())
        .bind(&list_id)
        .execute(&state.db)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound);
    }
    touch(&state, &list_id).await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn remove_item(State(state): State<AppState>, _user: CurrentUser, Path((list_id, item_id)): Path<(Uuid, Uuid)>) -> AppResult<Json<Value>> {
    let list_id = list_id.to_string();
    let n = sqlx::query("DELETE FROM list_items WHERE id = ? AND list_id = ?")
        .bind(item_id.to_string())
        .bind(&list_id)
        .execute(&state.db)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound);
    }
    touch(&state, &list_id).await?;
    Ok(Json(json!({ "ok": true })))
}

/// Unticks everything, to use the same list again.
pub async fn uncheck_all(State(state): State<AppState>, _user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<ListWithItems>> {
    let id = id.to_string();
    one(&state, &id).await?;
    sqlx::query("UPDATE list_items SET checked = 0, updated_at = ? WHERE list_id = ? AND checked = 1").bind(now_ms()).bind(&id).execute(&state.db).await?;
    touch(&state, &id).await?;
    Ok(Json(with_items(&state, &id).await?))
}

#[derive(Serialize, FromRow)]
pub struct Suggestion {
    name: String,
    qty: Option<f64>,
    unit: Option<String>,
    section: String,
    price: Option<i64>,
    times: i64,
}

/// Items the family buys most, with how they were last bought.
pub async fn suggestions(State(state): State<AppState>, _user: CurrentUser) -> AppResult<Json<Vec<Suggestion>>> {
    let since = now_ms() - 400 * 24 * 3600 * 1000;
    Ok(Json(
        sqlx::query_as(
            "SELECT i.name, i.qty, i.unit, i.section, i.price, g.times FROM list_items i
             JOIN (SELECT lower(name) AS k, count(*) AS times, max(updated_at) AS last FROM list_items
                   WHERE created_at >= ? GROUP BY lower(name)) g
               ON lower(i.name) = g.k AND i.updated_at = g.last
             GROUP BY g.k ORDER BY g.times DESC, i.name COLLATE NOCASE LIMIT 60",
        )
        .bind(since)
        .fetch_all(&state.db)
        .await?,
    ))
}

// ---- done shopping ----------------------------------------------------------------

#[derive(Deserialize)]
pub struct DoneInput {
    amount: i64,
    date: Option<String>,
    method: Option<String>,
    paid_by: Option<Uuid>,
    note: Option<String>,
    /// Defaults to Groceries.
    category_id: Option<Uuid>,
    entry_id: Option<Uuid>,
}

/// Records what the shopping cost as a family expense (or corrects it).
pub async fn done(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>, Json(req): Json<DoneInput>) -> AppResult<Json<ListWithItems>> {
    let id = id.to_string();
    let list = one(&state, &id).await?;
    let amount = pennoly_core::check_amount(req.amount).map_err(AppError::bad)?;
    let date = match req.date.as_deref() {
        Some(d) => NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").map_err(|_| AppError::bad("the date must look like 2026-11-25"))?,
        None => today(),
    }
    .to_string();
    let category_id = match req.category_id {
        Some(c) => {
            let c = c.to_string();
            if category_kind(&state, &c).await? != "expense" {
                return Err(AppError::bad("shopping needs an expense category"));
            }
            c
        }
        None => sqlx::query_scalar("SELECT id FROM categories WHERE key = 'groceries'").fetch_one(&state.db).await?,
    };
    let method = clean_method(req.method.as_deref())?;
    let paid_by = match req.paid_by {
        Some(p) => {
            active_member(&state, &p.to_string()).await?;
            p.to_string()
        }
        None => user.id.clone(),
    };
    let note = pennoly_core::clean_note(req.note.as_deref(), 500)?.or_else(|| Some(list.name.clone()));
    let now = now_ms();
    match &list.entry_id {
        Some(entry_id) => {
            sqlx::query("UPDATE entries SET amount = ?, date = ?, category_id = ?, method = ?, paid_by = ?, note = ?, updated_at = ? WHERE id = ?")
                .bind(amount)
                .bind(&date)
                .bind(&category_id)
                .bind(method)
                .bind(&paid_by)
                .bind(&note)
                .bind(now)
                .bind(entry_id)
                .execute(&state.db)
                .await?;
        }
        None => {
            sqlx::query(
                "INSERT INTO entries (id, kind, owner_id, amount, category_id, date, note, paid_by, method, created_by, created_at, updated_at, list_id)
                 VALUES (?, 'expense', NULL, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(req.entry_id.map(|e| e.to_string()).unwrap_or_else(new_id))
            .bind(amount)
            .bind(&category_id)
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
    touch(&state, &id).await?;
    Ok(Json(with_items(&state, &id).await?))
}

/// Takes back "done shopping": its expense is deleted and the list is open again.
pub async fn undone(State(state): State<AppState>, _user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let id = id.to_string();
    one(&state, &id).await?;
    let n = sqlx::query("DELETE FROM entries WHERE list_id = ?").bind(&id).execute(&state.db).await?.rows_affected();
    if n == 0 {
        return Err(AppError::NotFound);
    }
    touch(&state, &id).await?;
    Ok(Json(json!({ "ok": true })))
}
