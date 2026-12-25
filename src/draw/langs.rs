use crate::summary::Lang;
use crate::svg::{WIDTH, clamp, delay, document, fade_group, text, title, wipe};

/// How strongly each slice is drawn, largest language first.
const SHADES: [f64; 8] = [1.0, 0.72, 0.55, 0.43, 0.34, 0.27, 0.21, 0.16];
const COLUMNS: usize = 4;

/// Repos as one bar split by main language, with a legend underneath.
pub fn langs(langs: &[Lang]) -> String {
    const GAP: f64 = 3.0;
    const BAR_Y: i64 = 24;
    const BAR_H: i64 = 14;
    const LEGEND_Y: i64 = 62;
    const LEGEND_LINE: i64 = 36;

    let mut slices: Vec<(String, i64)> = langs
        .iter()
        .take(SHADES.len() - 1)
        .map(|l| (clamp(&l.name.to_lowercase(), 15), l.repos))
        .collect();
    let total: i64 = langs.iter().map(|l| l.repos).sum();
    let other = total - slices.iter().map(|(_, repos)| repos).sum::<i64>();
    if other > 0 {
        slices.push(("other".into(), other));
    }

    let total = total.max(1) as f64;
    let room = WIDTH as f64 - GAP * slices.len().saturating_sub(1) as f64;
    let (clip, cursor) = wipe("rl", (0.into(), BAR_Y), (WIDTH.into(), BAR_H), 0.24, 1.05);

    let (mut bar, mut legend, mut x) = (String::new(), String::new(), 0.0);
    for (i, ((name, repos), shade)) in slices.iter().zip(SHADES).enumerate() {
        let share = *repos as f64 / total;
        let w = share * room;
        bar += &format!(
            r#"<rect x="{x:.1}" y="{BAR_Y}" width="{w:.1}" height="{BAR_H}" rx="2" class="d-f" opacity="{shade}"/>"#
        );
        x += w + GAP;

        let lx = (i % COLUMNS) as i64 * (WIDTH / COLUMNS as i64);
        let ly = LEGEND_Y + (i / COLUMNS) as i64 * LEGEND_LINE;
        let share = format!(
            r#"{} <tspan class="m-f">{:.0}%</tspan>"#,
            name,
            share * 100.0
        );
        let note = format!("{repos} repo{}", if *repos == 1 { "" } else { "s" });
        legend += &fade_group(
            delay(0.40, 0.08, i),
            format!(
                r#"<rect x="{lx}" y="{}" width="8" height="8" rx="2" class="d-f" opacity="{shade}"/>{}{}"#,
                ly - 8,
                text(lx + 14, ly, 11, share).emph(),
                text(lx + 14, ly + 14, 9, note),
            ),
        );
    }

    let rows = slices.len().div_ceil(COLUMNS).max(1) as i64;
    document(
        LEGEND_Y + (rows - 1) * LEGEND_LINE + 34,
        &format!(
            r#"{}{clip}<g clip-path="url(#rl)">{bar}</g>{cursor}{legend}"#,
            fade_group(0.10, title(0, 12, "LANGUAGES BY REPO")),
        ),
    )
}
