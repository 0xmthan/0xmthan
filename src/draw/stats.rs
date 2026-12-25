use std::cmp::Reverse;
use std::fmt::Write;

use crate::summary::{MonthTotal, Summary};
use crate::svg::{REVEAL, WIDTH, delay, document, escape, fade_group, peak, text, wipe};

/// The scene is a grid of characters: 103 of them, 6px wide, fill the width.
const COLS: i64 = 103;
const COL: i64 = 6;
const ROW: i64 = 11;
/// How tall the busiest month is, in rows.
const TALLEST: i64 = 11;
/// Rows above the ground. Leaves some sky over the highest peak.
const GROUND: i64 = TALLEST + 2;

/// How brightly a character is drawn.
#[derive(Clone, Copy, PartialEq)]
enum Ink {
    Star,
    Twinkle,
    Rock,
    Slope,
    Bright,
}

type Grid = [[(char, Ink); COLS as usize]; GROUND as usize];

/// Hero number, two secondary counts, and the year as a mountain range.
pub fn stats(s: &Summary) -> String {
    const TOP: i64 = 72;
    const LABELS: i64 = TOP + GROUND * ROW + 12;
    const HEIGHT: i64 = LABELS + 12;

    let mut p = fade_group(
        0.10,
        format!(
            "{}{}",
            text(0, 36, 40, s.total).emph().bold(),
            text(0, 56, 12, "contributions in the last year"),
        ),
    );

    let secondary = [(s.active as i64, "active days"), (s.best_week, "best week")];
    for (i, (value, name)) in secondary.into_iter().enumerate() {
        let x = WIDTH - (1 - i as i64) * 110;
        p += &fade_group(
            delay(0.30, 0.12, i),
            format!(
                "{}{}",
                text(x, 36, 19, value).emph().end().bold(),
                text(x, 56, 11, name).end(),
            ),
        );
    }

    let peaks = peaks(&s.monthly);
    let grid = scene(&peaks);

    let twinkle = concat!(
        r#"<animate attributeName="opacity" values="1;.2;1" dur="4s" "#,
        r#"begin="2s" repeatCount="indefinite"/>"#,
    );
    p += &fade_group(
        0.30,
        format!(
            r#"{}<g>{twinkle}{}</g>"#,
            layer(&grid, TOP, Ink::Star),
            layer(&grid, TOP, Ink::Twinkle),
        ),
    );

    let (clip, cursor) = wipe(
        "rs",
        (0.into(), TOP),
        (WIDTH.into(), GROUND * ROW + 2),
        0.50,
        REVEAL,
    );
    let _ = write!(p, r#"{clip}<g clip-path="url(#rs)">"#);
    for ink in [Ink::Rock, Ink::Slope, Ink::Bright] {
        p += &layer(&grid, TOP, ink);
    }
    let _ = write!(p, "</g>{cursor}");
    if s.winter {
        p += &fade_group(0.50 + REVEAL, snowfall(TOP));
    }

    for (i, peak) in peaks.iter().enumerate() {
        // A peak is two characters wide, so its middle is where they meet.
        let label = text((peak.col + 1) * COL, LABELS, 9, &peak.month).middle();
        p += &fade_group(delay(0.50, REVEAL / 12.0, i), label);
    }

    document(HEIGHT, &p)
}

struct Peak {
    month: String,
    height: i64,
    /// Column of the left half of the summit.
    col: i64,
    best: bool,
}

/// One mountain per month, spread as wide as they all fit.
fn peaks(months: &[MonthTotal]) -> Vec<Peak> {
    let top = peak(months.iter().map(|m| m.total));
    let height = |m: &MonthTotal| {
        let rows = m.total as f64 / top as f64 * TALLEST as f64;
        (rows.round() as i64).max(1)
    };
    let gaps = months.len().saturating_sub(1).max(1) as f64;
    let (mut first, mut last) = (1, COLS - 2);
    let col = |i: usize, first: i64, last: i64| {
        first + ((last - first) as f64 * i as f64 / gaps).round() as i64
    };
    // Not only the outer two matter: a tall one next to them can reach further.
    for _ in 0..TALLEST {
        let feet = |(i, m)| {
            (
                col(i, first, last) - height(m),
                col(i, first, last) + height(m),
            )
        };
        let left = months.iter().enumerate().any(|m| feet(m).0 < 0);
        let right = months.iter().enumerate().any(|m| feet(m).1 >= COLS);
        first += i64::from(left);
        last -= i64::from(right);
    }
    months
        .iter()
        .enumerate()
        .map(|(i, m)| Peak {
            month: m.name.clone(),
            height: height(m),
            col: col(i, first, last),
            best: m.total == top,
        })
        .collect()
}

fn scene(peaks: &[Peak]) -> Grid {
    let mut grid = [[(' ', Ink::Star); COLS as usize]; GROUND as usize];
    for (y, row) in grid.iter_mut().enumerate().take(8) {
        for (x, cell) in row.iter_mut().enumerate() {
            let n = noise(x as i64, y as i64, 7);
            if n.is_multiple_of(26) {
                let ink = [Ink::Star, Ink::Star, Ink::Twinkle][(n / 26 % 3) as usize];
                *cell = (pick(".`'.*+", n / 78), ink);
            }
        }
    }

    // Highest first, so the lower ones stand in front.
    let mut order: Vec<&Peak> = peaks.iter().collect();
    order.sort_by_key(|p| Reverse(p.height));
    for p in order {
        let slope = if p.best { Ink::Bright } else { Ink::Slope };
        // The texture belongs to the month, so it stays put as the year moves on.
        let seed = p.month.bytes().fold(0, |a, b| a * 31 + i64::from(b));
        for down in 0..p.height {
            let y = GROUND - p.height + down;
            for x in p.col - down..=p.col + down + 1 {
                let across = x - p.col;
                let n = noise(across, p.height - down, seed);
                let cell = if across == -down {
                    ('/', slope)
                } else if across == down + 1 {
                    ('\\', slope)
                } else if p.height >= 6 && down <= 2 {
                    // Snow.
                    let c = if (across + down) % 2 == 0 { ' ' } else { '*' };
                    (c, Ink::Bright)
                } else if across * 4 > down && n % 100 < 55 {
                    // The shaded side.
                    (pick(":.:", n / 100), Ink::Rock)
                } else {
                    (' ', Ink::Rock)
                };
                if (0..COLS).contains(&x) {
                    grid[y as usize][x as usize] = cell;
                }
            }
        }
    }
    grid
}

/// Flakes drifting from the sky to the ground, over and over.
fn snowfall(top: i64) -> String {
    const FLAKES: i64 = 26;
    const FALL: i64 = GROUND * ROW - 4;

    let mut out = String::from(r#"<g class="d-f" font-size="9">"#);
    for i in 0..FLAKES {
        let random = |what, below: u64| (noise(i, what, 11) % below) as i64;
        // Spread evenly, then nudged, so that they never bunch up.
        let x = 8 + i * (WIDTH - 24) / FLAKES + random(0, 16);
        let flake = pick("*..", i as u64);
        let dur = 9 + random(1, 8);
        // Already partway down when the snow fades in.
        let ahead = random(2, dur as u64 * 10) as f64 / 10.0;
        let sway = [6, -6][random(3, 2) as usize];
        let timing = format!(r#"begin="-{ahead:.1}s" dur="{dur}s" repeatCount="indefinite""#);
        let _ = write!(
            out,
            concat!(
                r#"<text x="{x}" y="{top}" opacity="0">{flake}"#,
                r#"<animateTransform attributeName="transform" type="translate" "#,
                r#"values="0 0;{sway} {a};0 {b};{sway} {c};0 {FALL}" {timing}/>"#,
                r#"<animate attributeName="opacity" values="0;.7;.7;.7;0" {timing}/></text>"#,
            ),
            a = FALL / 4,
            b = FALL / 2,
            c = FALL * 3 / 4,
            x = x,
            top = top,
            flake = flake,
            sway = sway,
            timing = timing,
            FALL = FALL,
        );
    }
    out + "</g>"
}

/// Every character drawn in `ink`, one line of text per row.
fn layer(grid: &Grid, top: i64, ink: Ink) -> String {
    let (class, opacity) = match ink {
        Ink::Star | Ink::Twinkle | Ink::Rock => ("m-f", ".65"),
        Ink::Slope => ("d-f", ".9"),
        Ink::Bright => ("e-f", "1"),
    };
    let shown = |&(c, i): &(char, Ink)| c != ' ' && i == ink;
    let mut out = format!(r#"<g class="{class}" fill-opacity="{opacity}" font-size="10">"#);
    for (y, row) in grid.iter().enumerate() {
        let mut spans = String::new();
        let mut x = 0;
        // Each run gets its own position, as browsers disagree on whether to
        // keep the spaces in between.
        for run in row.chunk_by(|a, b| shown(a) == shown(b)) {
            if shown(&run[0]) {
                let chars: String = run.iter().map(|cell| cell.0).collect();
                let _ = write!(
                    spans,
                    r#"<tspan x="{}">{}</tspan>"#,
                    x * COL,
                    escape(&chars)
                );
            }
            x += run.len() as i64;
        }
        if !spans.is_empty() {
            let y = top + (y as i64 + 1) * ROW - 1;
            let _ = write!(out, r#"<text y="{y}">{spans}</text>"#);
        }
    }
    out + "</g>"
}

fn pick(chars: &str, n: u64) -> char {
    chars.as_bytes()[n as usize % chars.len()].into()
}

/// A number that looks random but is always the same for the same spot, so
/// redrawing the scene doesn't reshuffle it.
fn noise(x: i64, y: i64, seed: i64) -> u64 {
    let mut n = (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (y as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        ^ (seed as u64).wrapping_mul(0x1656_67b1_9e37_79f9);
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ (n >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mountains_fit_whichever_month_is_best() {
        for best in 0..12 {
            for quiet in [1, 50] {
                let months: Vec<MonthTotal> = (0..12)
                    .map(|i| MonthTotal {
                        name: "jan".into(),
                        total: if i == best { 100 } else { quiet },
                    })
                    .collect();
                for p in peaks(&months) {
                    assert!(p.col - p.height + 1 >= 0, "month {best} is cut off");
                    assert!(p.col + p.height < COLS, "month {best} is cut off");
                }
            }
        }
    }
}
