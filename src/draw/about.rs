use std::fmt::Write;

use crate::svg::{LEFT, Num, WIDTH, advance, delay, document, fade, fade_group, text};

// The profile card's copy. Nothing here comes from the API. Every block sizes to
// its contents, so adding a fact or a tag just grows the card.
//
// Two rules when editing: write ampersands as &amp;, since the text is emitted
// into XML as-is, and keep to ASCII, since the embedded font is subset to basic
// latin and anything outside it falls back to the viewer's own monospace.

const TITLE: &str = "Muhammed T.";

/// The e-f class marks emphasised ink: near-white in dark mode, near-black in
/// light. A literal white would disappear on light backgrounds.
const BIO: &[&str] = &[
    "Computer engineering student and 42 cadet.",
    "I like gathering data and self-hosting stuff.",
    r#"You can stalk me more by running <tspan class="e-f">ssh mthan.dev</tspan> in your terminal :)"#,
];

const FACTS: &[(&str, &str)] = &[
    ("based in", "Istanbul, TR"),
    ("focus", "data &amp; self-hosting"),
    ("working on", "42 common core"),
    ("reachable at", "me@mthan.dev"),
];

const TAGS: &[&str] = &[
    "c",
    "go",
    "python",
    "typescript",
    "kotlin",
    "dart",
    "shell",
    "linux",
];

const PAD: i64 = 14;
const TAG_H: f64 = 20.0;
const TAG_SIZE: i64 = 10;

/// Name, bio, quick facts, tag cloud.
pub fn about(login: &str) -> String {
    const NAME_SIZE: i64 = 26;
    const NAME_Y: i64 = 32;
    const BIO_LINE: i64 = 18;
    const FACT_LINE: i64 = 20;

    let fact_rows = FACTS.len().div_ceil(2);
    let bio_y = NAME_Y + 26;
    let facts_y = bio_y + BIO.len() as i64 * BIO_LINE + PAD;
    let tags_y = facts_y + fact_rows as i64 * FACT_LINE + PAD;
    let (tags, bottom) = flow(TAGS, LEFT as f64, tags_y as f64, (WIDTH - LEFT - 6) as f64);

    let title_at = 0.24;
    let bio_at = title_at + 0.14;
    let facts_at = bio_at + (BIO.len() as f64 * 0.08 + 0.14);
    let tags_at = facts_at + (fact_rows as f64 * 0.06 + 0.14);

    let mut p = fade_group(0.10, text(0, NAME_Y, NAME_SIZE, login).emph().bold());
    p += &fade_group(
        title_at,
        text(advance(login, NAME_SIZE) + 14.0, NAME_Y, 13, TITLE),
    );

    for (i, line) in BIO.iter().enumerate() {
        let y = bio_y + i as i64 * BIO_LINE;
        p += &fade_group(delay(bio_at, 0.08, i), text(0, y, 12, line));
    }

    for (i, (key, value)) in FACTS.iter().enumerate() {
        let row = i / 2;
        let x = if i % 2 == 0 {
            Num::Int(LEFT)
        } else {
            Num::Float(LEFT as f64 + (WIDTH - LEFT) as f64 / 2.0)
        };
        let y = facts_y + row as i64 * FACT_LINE;
        // One text node, so the two can never drift out of baseline alignment.
        p += &fade_group(
            delay(facts_at, 0.06, row),
            format_args!(
                r#"<text x="{x}" y="{y}" font-size="11"><tspan class="m-f">{key}</tspan><tspan class="e-f" dx="6">{value}</tspan></text>"#
            ),
        );
    }

    for (i, Tag { name, x, y, w }) in tags.into_iter().enumerate() {
        let _ = write!(
            p,
            concat!(
                r#"<g opacity="0">{fade}"#,
                r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.0}" rx="{r:.0}" class="w u-s" stroke-width="1"/>"#,
                r#"<text x="{cx:.1}" y="{ty:.1}" font-size="{size}" class="d-f" text-anchor="middle">{name}</text></g>"#,
            ),
            fade = fade(delay(tags_at, 0.045, i)),
            x = x,
            y = y,
            w = w,
            h = TAG_H,
            r = TAG_H / 2.0,
            cx = x + w / 2.0,
            ty = y + 13.4,
            size = TAG_SIZE,
            name = name,
        );
    }

    document(bottom as i64 + PAD, &p)
}

struct Tag {
    name: &'static str,
    x: f64,
    y: f64,
    w: f64,
}

/// Lays tags left to right, wrapping past `max_w`, and reports where the last
/// row ends so the caller can size its canvas to it.
fn flow(names: &[&'static str], x0: f64, y0: f64, max_w: f64) -> (Vec<Tag>, f64) {
    const GAP: f64 = 8.0;
    const ROW_GAP: f64 = 10.0;
    const PAD_X: f64 = 10.0;

    let (mut x, mut y) = (x0, y0);
    let mut placed = Vec::new();
    for &name in names {
        let w = advance(name, TAG_SIZE) + PAD_X * 2.0;
        if !placed.is_empty() && x + w > x0 + max_w {
            (x, y) = (x0, y + TAG_H + ROW_GAP);
        }
        placed.push(Tag { name, x, y, w });
        x += w + GAP;
    }
    (placed, y + TAG_H)
}
