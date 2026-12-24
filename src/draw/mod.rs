//! One function per graphic, each returning a complete SVG document.

mod about;
mod bars;
mod cards;
mod heading;
mod stats;
mod year;

pub use about::about;
pub use bars::{activity, langs, repos, weekday};
pub use cards::{social, streak};
pub use heading::heading;
pub use stats::stats;
pub use year::year;
