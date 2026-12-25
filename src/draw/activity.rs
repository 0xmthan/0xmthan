use crate::summary::{Activity, Summary};
use crate::svg::{WIDTH, delay, document, fade_group, text, title};

/// Commits, issues, pull requests, reviews and the current streak: the last year
/// in big numbers, with all time or the longest streak underneath.
pub fn activity(s: &Summary, kinds: &[Activity]) -> String {
    let all_time = format!(
        r#"<tspan class="e-f">{}</tspan> contributions all time"#,
        s.total_all_time
    );
    let mut p = fade_group(
        0.10,
        format!(
            "{}{}",
            title(0, 12, "LAST YEAR"),
            text(WIDTH, 12, 11, all_time).end(),
        ),
    );

    let mut cells: Vec<(i64, &str, String)> = kinds
        .iter()
        .map(|a| (a.year, a.name, format!("{} all time", a.all_time)))
        .collect();
    cells.push((
        s.streak as i64,
        "day streak",
        format!("{} longest", s.longest_streak),
    ));

    let col_w = WIDTH / cells.len() as i64;
    for (i, (value, name, note)) in cells.into_iter().enumerate() {
        let x = i as i64 * col_w;
        p += &fade_group(
            delay(0.24, 0.10, i),
            format!(
                "{}{}{}",
                text(x, 46, 26, value).emph().bold(),
                text(x, 65, 11, name),
                text(x, 82, 10, note),
            ),
        );
    }
    document(112, &p)
}
