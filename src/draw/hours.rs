use std::f64::consts::TAU;

use crate::summary::Hours;
use crate::svg::{WIDTH, delay, document, fade_group, peak, text, title};

/// Radius of the hole in the middle, and of the busiest hour's bar.
const INNER: f64 = 32.0;
const OUTER: f64 = 76.0;
/// From a clock's centre to the outside of its hour labels.
const REACH: f64 = OUTER + 16.0;
const CY: f64 = 124.0;

/// Commits by hour of the day, as one 24-hour clock per period.
pub fn hours(periods: &[Hours]) -> String {
    let mut p = fade_group(0.10, title(0, 12, "COMMITS BY HOUR"));
    let step = (WIDTH as f64 - 2.0 * REACH) / (periods.len() - 1).max(1) as f64;
    for (i, period) in periods.iter().enumerate() {
        p += &clock(REACH + i as f64 * step, period, delay(0.20, 0.15, i));
    }
    document(270, &p)
}

fn clock(cx: f64, Hours { name, counts }: &Hours, start: f64) -> String {
    let total: i64 = counts.iter().sum();
    let top = peak(counts.iter().copied());

    let mut p = String::new();
    for (hour, &count) in counts.iter().enumerate() {
        let mut bars = sector(cx, hour, OUTER, "w");
        if count > 0 {
            // At least a sliver, so a quiet hour differs from an empty one.
            let length = ((OUTER - INNER) * count as f64 / top as f64).max(2.0);
            let class = if count == top { "e-f" } else { "d-f" };
            bars += &sector(cx, hour, INNER + length, class);
        }
        p += &fade_group(delay(start, 0.035, hour), bars);
    }

    let label = |x: f64, y: f64, body: &str| text(x, y, 9, body).middle().to_string();
    let across = OUTER + 9.0;
    let busiest = match counts.iter().position(|&c| c == top) {
        Some(hour) => format!("busiest at {hour:02}:00"),
        None => "no commits".into(),
    };
    p + &fade_group(
        start,
        [
            label(cx, CY - OUTER - 6.0, "00"),
            label(cx + across, CY + 3.0, "06"),
            label(cx, CY + OUTER + 13.0, "12"),
            label(cx - across, CY + 3.0, "18"),
            text(cx, CY + 3.0, 17, total)
                .middle()
                .emph()
                .bold()
                .to_string(),
            label(cx, CY + 15.0, "commits"),
            text(cx, CY + 110.0, 12, name).middle().emph().to_string(),
            text(cx, CY + 126.0, 10, busiest).middle().to_string(),
        ]
        .concat(),
    )
}

/// One hour's slice of the ring, from the inner edge out to `r`. Midnight is at
/// the top and the day runs clockwise.
fn sector(cx: f64, hour: usize, r: f64, class: &str) -> String {
    const GAP: f64 = 0.03;
    let from = hour as f64 / 24.0 * TAU + GAP / 2.0;
    let to = (hour + 1) as f64 / 24.0 * TAU - GAP / 2.0;
    let at = |r: f64, angle: f64| {
        let (sin, cos) = angle.sin_cos();
        format!("{:.1} {:.1}", cx + r * sin, CY - r * cos)
    };
    format!(
        r#"<path d="M{}L{}A{r:.1} {r:.1} 0 0 1 {}L{}A{INNER} {INNER} 0 0 0 {}Z" class="{class}"/>"#,
        at(INNER, from),
        at(r, from),
        at(r, to),
        at(INNER, to),
        at(INNER, from),
    )
}
