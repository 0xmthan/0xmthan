use std::fmt::Write;

use crate::summary::Summary;
use crate::svg::{REVEAL, WIDTH, delay, document, fade, fade_for, fade_group, peak, text, wipe};

/// Hero number, two secondary counts, weekly sparkline.
pub fn stats(s: &Summary) -> String {
    const HEIGHT: i64 = 148;
    const BASE: i64 = HEIGHT - 10;
    const TOP: i64 = HEIGHT - 58;
    const SPAN: i64 = BASE - TOP;

    let mut p = fade_group(
        0.10,
        format!(
            "{}{}",
            text(0, 50, 52, s.total).emph().bold(),
            text(0, 72, 12, "contributions in the last year"),
        ),
    );

    let secondary = [(s.active as i64, "active days"), (s.best_week, "best week")];
    for (i, (value, name)) in secondary.into_iter().enumerate() {
        let y = i as i64 * 40;
        p += &fade_group(
            delay(0.30, 0.12, i),
            format!(
                "{}{}",
                text(WIDTH, 30 + y, 19, value).emph().end().bold(),
                text(WIDTH, 47 + y, 11, name).end(),
            ),
        );
    }

    let base = BASE as f64;
    for y in [TOP as f64, TOP as f64 + SPAN as f64 / 2.0, base] {
        let _ = write!(
            p,
            r#"<line x1="0" y1="{y:.1}" x2="{WIDTH}" y2="{y:.1}" class="u-s" stroke-width="1" stroke-dasharray="2 4" opacity="0">{}</line>"#,
            fade(0.15),
        );
    }

    let weekly: &[i64] = if s.weekly.is_empty() { &[0] } else { &s.weekly };
    let top = peak(weekly.iter().copied()) as f64;
    let step = WIDTH as f64 / (weekly.len() - 1).max(1) as f64;
    let points: Vec<(f64, f64)> = weekly
        .iter()
        .enumerate()
        .map(|(i, &v)| (i as f64 * step, base - v as f64 / top * SPAN as f64))
        .collect();
    let line = points
        .iter()
        .map(|(x, y)| format!("{x:.1} {y:.1}"))
        .collect::<Vec<_>>()
        .join("L");
    let (end_x, end_y) = points[points.len() - 1];

    let (clip, cursor) = wipe(
        "rs",
        (0.into(), TOP - 6),
        (WIDTH.into(), SPAN + 8),
        0.50,
        REVEAL,
    );
    let _ = write!(
        p,
        concat!(
            r#"{clip}<g clip-path="url(#rs)">"#,
            r#"<path d="M0.0 {base:.1}L{line}L{end_x:.1} {base:.1}Z" class="w"/>"#,
            r#"<path d="M{line}" class="d-s" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>"#,
            r#"</g>{cursor}"#,
            r#"<circle cx="{dot_x:.1}" cy="{end_y:.1}" r="4.5" class="e-f r" stroke-width="2" opacity="0">{fade}</circle>"#,
        ),
        clip = clip,
        base = base,
        line = line,
        end_x = end_x,
        end_y = end_y,
        cursor = cursor,
        dot_x = end_x - 2.0,
        fade = fade_for(0.50 + REVEAL, 0.35),
    );

    document(HEIGHT, &p)
}
