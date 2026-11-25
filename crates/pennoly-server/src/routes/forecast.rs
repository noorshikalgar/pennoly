//! What the coming months will probably cost.
//!
//! Each month adds up three things: the bills due that month, the plans for
//! it, and the usual day-to-day spending (the average of the last three full
//! months, leaving out bill payments and recorded plans, which are counted
//! on their own). The current month also counts what is already spent.

use axum::Json;
use axum::extract::{Query, State};
use pennoly_core::Month;
use serde::{Deserialize, Serialize};

use super::bills::{closed_months, today, visible_bills};
use super::entries::BookFilter;
use crate::auth::CurrentUser;
use crate::error::AppResult;
use crate::state::AppState;

/// How many full months the usual spending is averaged over.
const BASIS_MONTHS: i32 = 3;

#[derive(Deserialize)]
pub struct ForecastQuery {
    months: Option<u32>,
    book: Option<String>,
}

#[derive(Serialize)]
pub struct Expected {
    /// "bill" or "plan".
    kind: &'static str,
    id: String,
    name: String,
    category_id: String,
    amount: i64,
}

#[derive(Serialize)]
pub struct MonthForecast {
    month: Month,
    /// Already spent (the current month only).
    spent: i64,
    /// Day-to-day spending still expected.
    usual: i64,
    bills: i64,
    planned: i64,
    total: i64,
    income: i64,
    items: Vec<Expected>,
}

#[derive(Serialize)]
pub struct Forecast {
    /// Full months of history behind `usual` and `income` (0 to 3).
    basis_months: i32,
    usual: i64,
    income: i64,
    months: Vec<MonthForecast>,
}

/// The rounded average of `totals`, or 0 with no history.
fn average(totals: &[i64]) -> i64 {
    if totals.is_empty() {
        return 0;
    }
    let sum: i128 = totals.iter().map(|&t| t as i128).sum();
    ((sum + totals.len() as i128 / 2) / totals.len() as i128) as i64
}

/// The full months before `current` to learn from: at most three, and none
/// from before the first entry.
fn basis(current: Month, first: Option<Month>) -> Vec<Month> {
    let Some(first) = first else { return Vec::new() };
    (1..=BASIS_MONTHS).map(|n| current.plus_months(-n)).filter(|m| *m >= first).collect()
}

/// (usual spending, income) in a month. Usual leaves out bills and plans.
async fn month_flows(state: &AppState, user: &CurrentUser, book: BookFilter, month: Month) -> AppResult<(i64, i64)> {
    Ok(sqlx::query_as(&format!(
        "SELECT coalesce(sum(CASE WHEN e.kind = 'expense' AND e.bill_id IS NULL AND e.planned_id IS NULL THEN e.amount END), 0),
                coalesce(sum(CASE WHEN e.kind = 'income' THEN e.amount END), 0)
         FROM entries e WHERE {} AND e.date >= ? AND e.date <= ?",
        book.sql()
    ))
    .bind(&user.id)
    .bind(month.first_day().to_string())
    .bind(month.last_day().to_string())
    .fetch_one(&state.db)
    .await?)
}

fn in_book(book: BookFilter, owner: &Option<String>) -> bool {
    match book {
        BookFilter::All => true,
        BookFilter::Family => owner.is_none(),
        BookFilter::Personal => owner.is_some(),
    }
}

pub async fn forecast(State(state): State<AppState>, user: CurrentUser, Query(q): Query<ForecastQuery>) -> AppResult<Json<Forecast>> {
    let book = BookFilter::parse(q.book.as_deref())?;
    let count = q.months.unwrap_or(6).clamp(1, 12) as i32;
    let current = Month::of(today());

    let first: Option<String> = sqlx::query_scalar(&format!("SELECT min(e.date) FROM entries e WHERE {}", book.sql()))
        .bind(&user.id)
        .fetch_one(&state.db)
        .await?;
    let first = first.and_then(|d| d.get(..7).and_then(|m| m.parse().ok()));
    let (mut usual_hist, mut income_hist) = (Vec::new(), Vec::new());
    for m in basis(current, first) {
        let (u, i) = month_flows(&state, &user, book, m).await?;
        usual_hist.push(u);
        income_hist.push(i);
    }
    let usual = average(&usual_hist);
    let income = average(&income_hist);

    let bills: Vec<_> = visible_bills(&state, &user).await?.into_iter().filter(|b| b.active && in_book(book, &b.owner_id)).collect();
    let mut closed = Vec::with_capacity(bills.len());
    for b in &bills {
        closed.push(closed_months(&state, &b.id).await?);
    }
    let last = current.plus_months(count - 1);
    let plans: Vec<(String, String, Option<String>, String, i64, String)> = sqlx::query_as(&format!(
        "SELECT p.id, p.name, p.owner_id, p.category_id, p.amount, p.month FROM planned p
         WHERE {} AND p.month >= ? AND p.month <= ?
           AND NOT EXISTS (SELECT 1 FROM entries e WHERE e.planned_id = p.id)
         ORDER BY p.amount DESC",
        book.sql_on("p")
    ))
    .bind(&user.id)
    .bind(current.to_string())
    .bind(last.to_string())
    .fetch_all(&state.db)
    .await?;

    let mut months = Vec::with_capacity(count as usize);
    for n in 0..count {
        let month = current.plus_months(n);
        let mut items = Vec::new();
        for (b, closed) in bills.iter().zip(&closed) {
            if b.recurrence().is_due_in(month) && !closed.contains(&month.to_string()) {
                items.push(Expected { kind: "bill", id: b.id.clone(), name: b.name.clone(), category_id: b.category_id.clone(), amount: b.amount });
            }
        }
        let bills_total: i64 = items.iter().map(|i| i.amount).sum();
        for (id, name, _, category_id, amount, _) in plans.iter().filter(|p| p.5 == month.to_string()) {
            items.push(Expected { kind: "plan", id: id.clone(), name: name.clone(), category_id: category_id.clone(), amount: *amount });
        }
        let planned_total = items.iter().filter(|i| i.kind == "plan").map(|i| i.amount).sum::<i64>();
        let (spent, month_usual, month_income) = if n == 0 {
            let (usual_so_far, income_so_far) = month_flows(&state, &user, book, month).await?;
            let spent: i64 = sqlx::query_scalar(&format!(
                "SELECT coalesce(sum(e.amount), 0) FROM entries e WHERE {} AND e.kind = 'expense' AND e.date >= ? AND e.date <= ?",
                book.sql()
            ))
            .bind(&user.id)
            .bind(month.first_day().to_string())
            .bind(month.last_day().to_string())
            .fetch_one(&state.db)
            .await?;
            (spent, (usual - usual_so_far).max(0), income_so_far.max(income))
        } else {
            (0, usual, income)
        };
        months.push(MonthForecast {
            month,
            spent,
            usual: month_usual,
            bills: bills_total,
            planned: planned_total,
            total: spent + month_usual + bills_total + planned_total,
            income: month_income,
            items,
        });
    }
    Ok(Json(Forecast { basis_months: usual_hist.len() as i32, usual, income, months }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages_round_to_the_nearest_paisa() {
        assert_eq!(average(&[]), 0);
        assert_eq!(average(&[100, 200]), 150);
        assert_eq!(average(&[1, 2]), 2);
        assert_eq!(average(&[i64::MAX / 2, i64::MAX / 2]), i64::MAX / 2);
    }

    #[test]
    fn basis_skips_months_before_the_first_entry() {
        let nov = Month::new(2026, 11).unwrap();
        assert!(basis(nov, None).is_empty());
        assert!(basis(nov, Some(nov)).is_empty());
        let sep = Month::new(2026, 9).unwrap();
        assert_eq!(basis(nov, Some(sep)), vec![Month::new(2026, 10).unwrap(), sep]);
        let jan = Month::new(2026, 1).unwrap();
        assert_eq!(basis(nov, Some(jan)).len(), 3);
    }
}
