//! One function per graphic, each returning a complete SVG document.

mod about;
mod bars;
mod cards;
mod heading;
mod projects;
mod stats;
mod year;

pub use about::about;
pub use bars::{activity, langs, weekday};
pub use cards::streak;
pub use heading::heading;
pub use projects::projects;
pub use stats::stats;
pub use year::year;
