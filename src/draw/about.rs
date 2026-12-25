use crate::summary::Summary;
use crate::svg::{WIDTH, advance, delay, document, fade_group, text};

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
    "I like taking things apart to see how they work, from firmware to servers.",
    r#"You can stalk me more by running <tspan class="e-f">ssh mthan.dev</tspan> in your terminal :)"#,
];

const FACTS: &[(&str, &str)] = &[
    ("based in", "Istanbul, TR"),
    ("focus", "security &amp; embedded"),
    ("working on", "42 common core"),
    ("reachable at", "me@mthan.dev"),
];

const TAGS: &[&str] = &[
    "c",
    "rust",
    "python",
    "typescript",
    "unix systems",
    "shell",
    "go",
];

const TAG_SIZE: i64 = 11;

/// Name, bio, quick facts, tag cloud, each running the full width of the page.
pub fn about(login: &str, s: &Summary) -> String {
    const NAME_SIZE: i64 = 26;
    const NAME_Y: i64 = 32;
    const BIO_SIZE: i64 = 13;
    const BIO_LINE: i64 = 20;
    const FACT_SIZE: i64 = 12;

    let bio_y = NAME_Y + 30;
    let facts_y = bio_y + BIO.len() as i64 * BIO_LINE + 14;
    let tags_y = facts_y + 46;
    let (tags, bottom) = flow(TAGS, tags_y);

    let bio_at = 0.38;
    let facts_at = bio_at + BIO.len() as f64 * 0.08 + 0.14;
    let tags_at = facts_at + FACTS.len() as f64 * 0.06 + 0.14;

    let mut p = fade_group(0.10, text(0, NAME_Y, NAME_SIZE, login).emph().bold());
    p += &fade_group(
        0.24,
        text(advance(login, NAME_SIZE) + 14.0, NAME_Y, 13, TITLE),
    );

    let social: String = [
        (s.followers, "followers"),
        (s.following, "following"),
        (s.stars, "stars"),
    ]
    .iter()
    .enumerate()
    .map(|(i, (n, name))| {
        let gap = if i == 0 { 0 } else { 14 };
        format!(r#"<tspan class="e-f" dx="{gap}">{n}</tspan> {name}"#)
    })
    .collect();
    p += &fade_group(0.24, text(WIDTH, NAME_Y, 11, social).end());

    for (i, line) in BIO.iter().enumerate() {
        let y = bio_y + i as i64 * BIO_LINE;
        p += &fade_group(delay(bio_at, 0.08, i), text(0, y, BIO_SIZE, line));
    }

    // One column per fact, with equal gaps, so the last ends at the right edge.
    let widths: Vec<f64> = FACTS
        .iter()
        .map(|(key, value)| advance(key, 11).max(advance(&value.replace("&amp;", "&"), FACT_SIZE)))
        .collect();
    let gaps = FACTS.len().saturating_sub(1).max(1) as f64;
    let gap = (WIDTH as f64 - widths.iter().sum::<f64>()) / gaps;
    let mut x = 0.0;
    for (i, ((key, value), w)) in FACTS.iter().zip(widths).enumerate() {
        p += &fade_group(
            delay(facts_at, 0.06, i),
            format!(
                "{}{}",
                text(x, facts_y, 11, key),
                text(x, facts_y + 17, FACT_SIZE, value).emph(),
            ),
        );
        x += w + gap;
    }

    for (i, (name, x, y)) in tags.into_iter().enumerate() {
        let body = format!(r#"[ <tspan class="e-f">{name}</tspan> ]"#);
        p += &fade_group(delay(tags_at, 0.045, i), text(x, y, TAG_SIZE, body));
    }

    document(bottom + 34, &p)
}

/// Spreads bracketed tags across the page, wrapping when a row is full, and
/// returns each one's (name, x, baseline) plus the last baseline. A final row
/// that follows a full one keeps the minimum gap instead of being spread.
fn flow(names: &[&'static str], y0: i64) -> (Vec<(&'static str, f64, i64)>, i64) {
    const MIN_GAP: f64 = 12.0;
    const LINE: i64 = 20;
    const MAX_W: f64 = WIDTH as f64;
    let width = |name: &str| advance(name, TAG_SIZE) + advance("[  ]", TAG_SIZE);

    let mut placed = Vec::new();
    let (mut rest, mut y) = (names, y0);
    loop {
        let (mut n, mut used) = (0, 0.0);
        while n < rest.len() && (n == 0 || used + n as f64 * MIN_GAP + width(rest[n]) <= MAX_W) {
            used += width(rest[n]);
            n += 1;
        }
        let (row, next) = rest.split_at(n);
        let spread = n > 1 && (y == y0 || !next.is_empty());
        let gap = if spread {
            (MAX_W - used) / (n - 1) as f64
        } else {
            MIN_GAP
        };
        let mut x = 0.0;
        for &name in row {
            placed.push((name, x, y));
            x += width(name) + gap;
        }
        if next.is_empty() {
            return (placed, y);
        }
        (rest, y) = (next, y + LINE);
    }
}
