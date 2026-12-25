use std::fmt::Write;

use crate::summary::Summary;
use crate::svg::{MONTHS, WIDTH, delay, document, fade_group, text, title};

/// Intensity as a character, quietest first.
const RAMP: [&str; 5] = [" ", ":", "+", "#", "@"];

fn shade(count: i64) -> &'static str {
    let level = [0, 2, 5, 9].iter().position(|&cut| count <= cut);
    RAMP[level.unwrap_or(4)]
}

/// Seven rows by fifty-three weeks, one shaded cell per day.
pub fn year(s: &Summary) -> String {
    const SIZE: f64 = 9.2;
    /// One character's advance: 0.6em.
    const CHAR_W: f64 = 5.52;
    const LINE_H: f64 = 11.0;
    /// Characters per week.
    const COL_W: usize = 2;
    const TOP: f64 = 44.0;
    const HEIGHT: i64 = 147;
    /// Leaves room for the weekday names.
    const GRID_X: i64 = 34;

    let row_y = |r: usize| TOP + r as f64 * LINE_H;
    let total_days: usize = s.weeks.iter().map(Vec::len).sum();

    let mut p = fade_group(
        0.10,
        format!(
            "{}{}",
            title(0, 16, "THE YEAR"),
            text(
                0,
                32,
                11,
                format!("{} of {total_days} days had a contribution", s.active)
            ),
        ),
    );

    let right = WIDTH;
    p += &fade_group(
        1.30,
        format!(
            r#"{}<text xml:space="preserve" x="{}" y="32" class="d-f" font-size="{SIZE}">{}</text>{}"#,
            text(right - 78, 32, 9, "less").end(),
            right - 72,
            RAMP[1..].join(" "),
            text(right, 32, 9, "more").end(),
        ),
    );

    for r in 0..7 {
        let cells: String = s
            .weeks
            .iter()
            .map(|w| {
                let count = w.iter().find(|d| d.weekday == r).map_or(0, |d| d.count);
                shade(count).repeat(COL_W)
            })
            .collect();
        let line = cells.trim_end();
        if line.is_empty() {
            continue;
        }

        let y = row_y(r);
        let _ = write!(
            p,
            concat!(
                r#"<clipPath id="ry{r}"><rect x="{x}" y="{y:?}" height="{h:?}" width="0">"#,
                r#"<animate attributeName="width" from="0" to="{w:.1}" begin="{begin:.2}s" dur="0.40s" fill="freeze"/>"#,
                r#"</rect></clipPath><g clip-path="url(#ry{r})">"#,
                r#"<text xml:space="preserve" x="{x}" y="{base:.1}" class="d-f" font-size="{size}">{line}</text></g>"#,
            ),
            r = r,
            x = GRID_X,
            y = y,
            h = LINE_H,
            w = line.len() as f64 * CHAR_W,
            begin = delay(0.30, 0.07, r),
            base = y + SIZE - 0.6,
            size = SIZE,
            line = line,
        );
    }

    for (r, name) in [(1, "mon"), (3, "wed"), (5, "fri")] {
        p += &text(GRID_X - 7, row_y(r) + SIZE - 0.6, 9, name)
            .end()
            .to_string();
    }

    // A tick where each month starts. The grid can open on the last days of a
    // month, whose label would collide with the next one, so that one is dropped.
    let mut ticks: Vec<(f64, usize)> = Vec::new();
    for (i, week) in s.weeks.iter().enumerate() {
        let month = week
            .first()
            .and_then(|d| d.date.get(5..7)?.parse::<usize>().ok());
        if let Some(month) = month
            && ticks.last().is_none_or(|&(_, last)| last != month)
            && i + 1 < s.weeks.len()
        {
            ticks.push((GRID_X as f64 + (i * COL_W) as f64 * CHAR_W, month));
        }
    }
    for (i, &(x, month)) in ticks.iter().enumerate() {
        if ticks.get(i + 1).is_none_or(|&(next, _)| next - x >= 34.0) {
            p += &text(x, row_y(7) + 13.0, 9, MONTHS[month - 1]).to_string();
        }
    }

    document(HEIGHT, &p)
}
