//! Pennoly domain logic that does not need a database: money amounts,
//! calendar months, recurring bill schedules and safe labels.

pub mod money;
pub mod month;
pub mod phone;
pub mod schedule;
pub mod text;

pub use money::{Paise, check_amount};
pub use month::Month;
pub use phone::normalize_phone;
pub use schedule::Recurrence;
pub use text::{TextError, clean_label, clean_note};
