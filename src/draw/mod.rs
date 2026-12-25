//! One function per graphic, each returning a complete SVG document.

mod about;
mod activity;
mod heading;
mod hours;
mod langs;
mod projects;
mod stats;

pub use about::about;
pub use activity::activity;
pub use heading::heading;
pub use hours::hours;
pub use langs::langs;
pub use projects::{projects, recent};
pub use stats::stats;
