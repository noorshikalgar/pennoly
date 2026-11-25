//! A year at a glance, and entries as a spreadsheet (CSV).

use axum::extract::{Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{Datelike, NaiveDate};
use pennoly_core::Month;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::bills::today;
use super::entries::BookFilter;
use crate::auth::CurrentUser;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Deserialize)]
pub struct YearQuery {
    year: Option<i32>,
    book: Option<String>,
}

#[derive(Serialize)]
pub struct MonthFlow {
    month: Month,
    expense: i64,
    income: i64,
}

#[derive(Serialize, FromRow)]
pub struct Total {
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

#[derive(Serialize)]
pub struct YearReport {
    year: i32,
    months: Vec<MonthFlow>,
    by_category: Vec<Total>,
    /// Who paid the family's expenses this year.
    by_person: Vec<PersonTotal>,
    expense: i64,
    income: i64,
    /// Months so far with any entry: the average divides by these.
    active_months: i64,
}

pub async fn year(State(state): State<AppState>, user: CurrentUser, Query(q): Query<YearQuery>) -> AppResult<Json<YearReport>> {
    let year = q.year.unwrap_or_else(|| today().year());
    if !(2000..=2100).contains(&year) {
        return Err(AppError::bad("the year must be between 2000 and 2100"));
    }
    let book = BookFilter::parse(q.book.as_deref())?;
    let (first, last) = (format!("{year}-01-01"), format!("{year}-12-31"));

    let rows: Vec<(String, i64, i64)> = sqlx::query_as(&format!(
        "SELECT substr(e.date, 1, 7) AS m,
                coalesce(sum(CASE WHEN e.kind = 'expense' THEN e.amount END), 0),
                coalesce(sum(CASE WHEN e.kind = 'income' THEN e.amount END), 0)
         FROM entries e WHERE {} AND e.date >= ? AND e.date <= ? GROUP BY m",
        book.sql()
    ))
    .bind(&user.id)
    .bind(&first)
    .bind(&last)
    .fetch_all(&state.db)
    .await?;
    let months: Vec<MonthFlow> = (1..=12)
        .filter_map(|m| Month::new(year, m))
        .map(|m| {
            let key = m.to_string();
            let (expense, income) = rows.iter().find(|r| r.0 == key).map(|r| (r.1, r.2)).unwrap_or((0, 0));
            MonthFlow { month: m, expense, income }
        })
        .collect();

    let by_category: Vec<Total> = sqlx::query_as(&format!(
        "SELECT e.category_id, e.kind, sum(e.amount) AS total, count(*) AS count FROM entries e
         WHERE {} AND e.date >= ? AND e.date <= ? GROUP BY e.category_id, e.kind ORDER BY total DESC",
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
    let expense = months.iter().map(|m| m.expense).sum();
    let income = months.iter().map(|m| m.income).sum();
    let active_months = rows.len() as i64;
    Ok(Json(YearReport { year, months, by_category, by_person, expense, income, active_months }))
}

// ---- CSV ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct ExportQuery {
    from: Option<String>,
    to: Option<String>,
    book: Option<String>,
}

#[derive(FromRow)]
struct ExportRow {
    date: String,
    kind: String,
    owner_id: Option<String>,
    category_key: Option<String>,
    category_name: Option<String>,
    amount: i64,
    paid_by: Option<String>,
    method: Option<String>,
    note: Option<String>,
}

/// One CSV cell. Text that a spreadsheet would run as a formula (=, +, -,
/// @, tab, return) gets a leading apostrophe, so opening an export never
/// runs anything somebody typed into a note.
pub fn csv_cell(raw: &str) -> String {
    let guarded = if raw.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{raw}") } else { raw.to_owned() };
    format!("\"{}\"", guarded.replace('"', "\"\""))
}

/// "groceries" → "Groceries", "personal_care" → "Personal care".
fn label_of_key(key: &str) -> String {
    let words = key.replace('_', " ");
    let mut chars = words.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn parse_day(raw: Option<&str>, default: NaiveDate) -> AppResult<NaiveDate> {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        Some(d) => NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| AppError::bad("dates must look like 2026-11-25")),
        None => Ok(default),
    }
}

/// Entries between two dates as a CSV file (UTF-8 with a BOM, so Excel
/// shows Hindi and Marathi correctly).
pub async fn entries_csv(State(state): State<AppState>, user: CurrentUser, Query(q): Query<ExportQuery>) -> AppResult<Response> {
    let now = today();
    let to = parse_day(q.to.as_deref(), now)?;
    let from = parse_day(q.from.as_deref(), NaiveDate::from_ymd_opt(now.year(), 1, 1).unwrap_or(now))?;
    if from > to {
        return Err(AppError::bad("the start date is after the end date"));
    }
    let book = BookFilter::parse(q.book.as_deref())?;
    let rows: Vec<ExportRow> = sqlx::query_as(&format!(
        "SELECT e.date, e.kind, e.owner_id, c.key AS category_key, c.name AS category_name, e.amount,
                u.display_name AS paid_by, e.method, e.note
         FROM entries e JOIN categories c ON c.id = e.category_id LEFT JOIN users u ON u.id = e.paid_by
         WHERE {} AND e.date >= ? AND e.date <= ? ORDER BY e.date, e.created_at",
        book.sql()
    ))
    .bind(&user.id)
    .bind(from.to_string())
    .bind(to.to_string())
    .fetch_all(&state.db)
    .await?;

    let mut out = String::from("\u{feff}Date,Type,Book,Category,Amount,Paid by,Method,Note\r\n");
    for r in rows {
        let category = r.category_name.clone().or_else(|| r.category_key.as_deref().map(label_of_key)).unwrap_or_default();
        let amount = format!("{}.{:02}", r.amount / 100, r.amount % 100);
        let cells = [
            r.date,
            r.kind,
            if r.owner_id.is_some() { "personal".into() } else { "family".into() },
            category,
            amount,
            r.paid_by.unwrap_or_default(),
            r.method.unwrap_or_default(),
            r.note.unwrap_or_default(),
        ];
        out.push_str(&cells.iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    let name = format!("pennoly-{from}-to-{to}.csv");
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_owned()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{name}\"")),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        out,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_are_quoted_and_formulas_defused() {
        assert_eq!(csv_cell("Milk"), "\"Milk\"");
        assert_eq!(csv_cell("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_cell("=HYPERLINK(\"x\")"), "\"'=HYPERLINK(\"\"x\"\")\"");
        assert_eq!(csv_cell("+91 98"), "\"'+91 98\"");
        assert_eq!(csv_cell("-5"), "\"'-5\"");
        assert_eq!(csv_cell("@SUM(A1)"), "\"'@SUM(A1)\"");
        assert_eq!(csv_cell("a,b\nc"), "\"a,b\nc\"");
    }

    #[test]
    fn built_in_category_keys_read_as_words() {
        assert_eq!(label_of_key("groceries"), "Groceries");
        assert_eq!(label_of_key("personal_care"), "Personal care");
    }
}
