use std::fmt::Write;

use crate::summary::{Streak, Summary};
use crate::svg::{LEFT, MONTHS, Num, WIDTH, delay, document, fade, fade_group, text};

const HEIGHT: i64 = 96;

const FLAME: &str = "M12 2C11.5 3 10.3 5.3 10.3 7C10.3 8.7 11.2 10 12 10C12.8 10 13.7 8.7 13.7 7C13.7 5.3 \
    12.5 3 12 2ZM17 12C15.7 9.8 14 8.6 14 8.6C14 8.6 13 9.6 12.5 10.7C12 11.8 12.8 13.3 \
    11.5 14.6C10.2 13.3 11 11.8 10.5 10.7C10 9.6 9 8.6 9 8.6C9 8.6 7.3 9.8 6 12C4.7 \
    14.4 5.6 17.7 8.2 19.5C9.9 20.6 12 20.6 13.7 19.5C16.3 17.7 17.3 14.4 17 12Z";
const TROPHY: &str = "M19 5h-2V3H7v2H5c-1.1 0-2 .9-2 2v3c0 2.44 1.72 4.44 4 4.9V19h-3v2h16v-2h-3v-4.1\
    c2.28-.46 4-2.46 4-4.9V7c0-1.1-.9-2-2-2zM5 10V7h2v3H5zm14 0h-2V7h2v3z";
const USER: &str = "M12 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4z\
    m0 2c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4z";
const USER_ADD: &str = "M9 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4z\
    m0 2c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4z\
    m11-4V7h-2v3h-3v2h3v3h2v-3h3v-2h-3z";
const STAR: &str =
    "M12 17.27L18.18 21l-1.64-7.03L22 9.24l-7.19-.61L12 2 9.19 8.63 2 9.24l5.46 4.73L5.82 21z";

fn icon(x: Num, path: &str) -> String {
    format!(
        r#"<svg x="{:.0}" y="32" width="24" height="24" viewBox="0 0 24 24" fill="none"><path d="{path}" class="d-f"/></svg>"#,
        x.value()
    )
}

/// The hairline between two columns.
fn divider(x: f64) -> String {
    format!(
        r#"<line x1="{x:.0}" y1="16" x2="{x:.0}" y2="80" class="u-s" stroke-width="1" opacity="0">{}</line>"#,
        fade(0.20)
    )
}

/// An ISO date as the streak card prints it: "may 10".
fn pretty(iso: &str) -> String {
    let mut parts = iso.split('-').skip(1).map(|v| v.parse::<usize>().ok());
    let month = parts
        .next()
        .flatten()
        .and_then(|m| MONTHS.get(m.wrapping_sub(1)));
    match (month, parts.next().flatten()) {
        (Some(month), Some(day)) => format!("{month} {day}"),
        _ => iso.to_string(),
    }
}

fn span(streak: &Streak) -> String {
    if streak.length == 0 {
        return "&#8212;".into();
    }
    format!("{} &#8211; {}", pretty(&streak.start), pretty(&streak.end))
}

/// Current and longest streak, split by a hairline.
pub fn streak(s: &Summary) -> String {
    let mid = WIDTH as f64 / 2.0;
    let cells = [
        (Num::Int(LEFT), FLAME, &s.current, "current streak"),
        (
            Num::Float(mid + LEFT as f64),
            TROPHY,
            &s.longest,
            "longest streak",
        ),
    ];

    let mut p = divider(mid);
    for (i, (x, glyph, streak, name)) in cells.into_iter().enumerate() {
        let tx = x + Num::Int(36);
        p += &fade_group(
            delay(0.12, 0.14, i),
            format!(
                "{}{}{}{}",
                icon(x, glyph),
                text(tx, 44, 34, streak.length).emph().bold(),
                text(tx, 64, 11, name),
                text(tx, 80, 10, span(streak)),
            ),
        );
    }
    document(HEIGHT, &p)
}

/// Followers, following, stars earned.
pub fn social(s: &Summary) -> String {
    let cells = [
        (s.followers, "followers", USER),
        (s.following, "following", USER_ADD),
        (s.stars, "stars earned", STAR),
    ];
    let col_w = WIDTH as f64 / cells.len() as f64;

    let mut p = String::new();
    for i in 1..cells.len() {
        p += &divider(col_w * i as f64);
    }
    for (i, (value, name, glyph)) in cells.into_iter().enumerate() {
        let x = Num::Float(col_w * i as f64 + LEFT as f64);
        let tx = x + Num::Int(36);
        let _ = write!(
            p,
            "{}",
            fade_group(
                delay(0.12, 0.14, i),
                format!(
                    "{}{}{}",
                    icon(x, glyph),
                    text(tx, 44, 30, value).emph().bold(),
                    text(tx, 64, 11, name),
                ),
            )
        );
    }
    document(HEIGHT, &p)
}
