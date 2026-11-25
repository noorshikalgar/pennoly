//! When recurring bills are due: "every month on the 5th", "every 2 months
//! on the 10th" (some electricity boards), "every 3 months", "every year in
//! April on the 1st" (insurance).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::month::Month;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recurrence {
    /// 1 = monthly, 2 = every other month, 3 = quarterly, 6, 12 = yearly.
    pub every_months: u32,
    /// Day of the month it is due (1–31; clamped in shorter months).
    pub due_day: u32,
    /// The first month it is due.
    pub start: Month,
    /// The last month it is due, if it ends.
    pub end: Option<Month>,
}

impl Recurrence {
    pub fn check(&self) -> Result<(), &'static str> {
        if !(1..=12).contains(&self.every_months) {
            return Err("a bill repeats every 1 to 12 months");
        }
        if !(1..=31).contains(&self.due_day) {
            return Err("the due day must be between 1 and 31");
        }
        if self.end.is_some_and(|end| end < self.start) {
            return Err("the bill cannot end before it starts");
        }
        Ok(())
    }

    /// Is the bill due in `month`?
    pub fn is_due_in(&self, month: Month) -> bool {
        let since = self.start.months_until(month);
        since >= 0 && since % self.every_months as i32 == 0 && self.end.is_none_or(|end| month <= end)
    }

    /// The due date in `month`, if the bill is due that month.
    pub fn due_date(&self, month: Month) -> Option<NaiveDate> {
        self.is_due_in(month).then(|| month.day_clamped(self.due_day))
    }

    /// The next `n` months (from `from`, inclusive) in which the bill is due.
    pub fn next_months(&self, from: Month, n: usize) -> Vec<Month> {
        let mut out = Vec::with_capacity(n);
        let mut month = if from < self.start { self.start } else { from };
        // At most 12 steps between occurrences; bound the walk.
        for _ in 0..(n * 12 + 12) {
            if out.len() == n || self.end.is_some_and(|end| month > end) {
                break;
            }
            if self.is_due_in(month) {
                out.push(month);
            }
            month = month.next();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(s: &str) -> Month {
        s.parse().unwrap()
    }

    fn every(months: u32, day: u32, start: &str) -> Recurrence {
        Recurrence { every_months: months, due_day: day, start: m(start), end: None }
    }

    #[test]
    fn monthly_bill() {
        let r = every(1, 5, "2026-01");
        assert!(r.is_due_in(m("2026-01")));
        assert!(r.is_due_in(m("2027-06")));
        assert!(!r.is_due_in(m("2025-12")), "not before it starts");
        assert_eq!(r.due_date(m("2026-11")).unwrap().to_string(), "2026-11-05");
    }

    #[test]
    fn every_two_months_and_quarterly() {
        let r = every(2, 10, "2026-01");
        let due: Vec<String> = r.next_months(m("2026-01"), 4).iter().map(|x| x.to_string()).collect();
        assert_eq!(due, ["2026-01", "2026-03", "2026-05", "2026-07"]);
        let q = every(3, 1, "2026-02");
        assert!(q.is_due_in(m("2026-11")));
        assert!(!q.is_due_in(m("2026-12")));
    }

    #[test]
    fn yearly_and_month_end() {
        let r = every(12, 31, "2026-02");
        assert_eq!(r.due_date(m("2027-02")).unwrap().to_string(), "2027-02-28");
        assert_eq!(r.due_date(m("2028-02")).unwrap().to_string(), "2028-02-29");
        assert!(r.due_date(m("2027-03")).is_none());
    }

    #[test]
    fn ends() {
        let mut r = every(1, 1, "2026-01");
        r.end = Some(m("2026-03"));
        assert!(r.is_due_in(m("2026-03")));
        assert!(!r.is_due_in(m("2026-04")));
        assert_eq!(r.next_months(m("2025-06"), 10).len(), 3);
    }

    #[test]
    fn validation() {
        assert!(every(1, 5, "2026-01").check().is_ok());
        assert!(every(0, 5, "2026-01").check().is_err());
        assert!(every(13, 5, "2026-01").check().is_err());
        assert!(every(1, 0, "2026-01").check().is_err());
        assert!(every(1, 32, "2026-01").check().is_err());
        let mut r = every(1, 1, "2026-05");
        r.end = Some(m("2026-04"));
        assert!(r.check().is_err());
    }
}
