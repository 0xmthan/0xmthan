use crate::summary::Summary;
use crate::svg::{
    Num, Text, WIDTH, advance, delay, document, fade_group, meter, peak, text, title, wipe,
};

struct Row {
    label: Text,
    /// What the right-hand column prints; `value` only sizes the bar.
    shown: String,
    value: i64,
}

/// Where a full-width bar chart puts things.
struct Layout {
    clip: &'static str,
    title: &'static str,
    /// Width reserved for the labels and for the values.
    name_w: i64,
    value_w: i64,
    /// Top of the first bar, and the distance between bars.
    first: i64,
    pitch: i64,
    /// Seconds between one row's fade and the next.
    stagger: f64,
}

impl Layout {
    fn y(&self, i: usize) -> i64 {
        self.first + i as i64 * self.pitch
    }

    fn draw(&self, rows: Vec<Row>) -> String {
        let bar_x = self.name_w;
        let bar_max = WIDTH - bar_x - self.value_w - 10;
        let n = rows.len() as i64;
        let height = 20 + n.max(1) * self.pitch + 6;

        let mut p = fade_group(0.10, title(0, 12, self.title));
        if rows.is_empty() {
            return document(height, &p);
        }

        let top = peak(rows.iter().map(|r| r.value));
        let (clip, cursor) = wipe(
            self.clip,
            (bar_x.into(), 20),
            (bar_max.into(), n * self.pitch),
            0.34,
            1.05,
        );
        p += &clip;
        for (i, row) in rows.into_iter().enumerate() {
            let y = self.y(i);
            p += &fade_group(
                delay(0.24, self.stagger, i),
                format!("{}{}", row.label, text(WIDTH, y + 8, 11, row.shown).end()),
            );
            p += &meter(self.clip, bar_x as f64, y, bar_max as f64, row.value, top);
        }
        document(height, &(p + &cursor))
    }
}

/// Commits, pull requests, reviews, issues.
pub fn activity(s: &Summary) -> String {
    let layout = Layout {
        clip: "ra",
        title: "CONTRIBUTION MIX",
        name_w: 130,
        value_w: 44,
        first: 24,
        pitch: 24,
        stagger: 0.06,
    };
    let rows = s.activity.iter().enumerate().map(|(i, r)| Row {
        label: text(0, layout.y(i) + 8, 11, &r.name).emph(),
        shown: r.value.to_string(),
        value: r.value,
    });
    layout.draw(rows.collect())
}

/// Top starred repos, language in dim ink.
pub fn repos(s: &Summary) -> String {
    const NAME_W: i64 = 250;
    let layout = Layout {
        clip: "rr",
        title: "TOP REPOS",
        name_w: NAME_W,
        value_w: 34,
        first: 24,
        pitch: 24,
        stagger: 0.06,
    };
    let rows = s.top_repos.iter().enumerate().map(|(i, r)| {
        let lang_w = r
            .lang
            .as_ref()
            .map_or(0.0, |l| advance(l, 10) + advance("  ", 11));
        let room = (NAME_W - 10) as f64 - lang_w;
        let mut name = clamp(&r.name, (room / advance("0", 11)) as usize);
        if let Some(lang) = &r.lang {
            name += &format!(r#"  <tspan class="m-f" font-size="10">{lang}</tspan>"#);
        }
        Row {
            label: text(0, layout.y(i) + 8, 11, name).emph(),
            shown: format!("&#9733; {}", r.stars),
            value: r.stars,
        }
    });
    layout.draw(rows.collect())
}

/// Contributions by weekday, Monday first, the busiest day emphasised.
pub fn weekday(s: &Summary) -> String {
    let layout = Layout {
        clip: "rw",
        title: "BY WEEKDAY",
        name_w: 40,
        value_w: 34,
        first: 22,
        pitch: 20,
        stagger: 0.05,
    };
    let top = peak(s.by_weekday);
    let names = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    let rows = names
        .iter()
        .zip(s.by_weekday)
        .enumerate()
        .map(|(i, (name, value))| {
            let label = text(0, layout.y(i) + 8, 11, name);
            Row {
                label: if value == top { label.emph() } else { label },
                shown: value.to_string(),
                value,
            }
        });
    layout.draw(rows.collect())
}

/// Share of bytes, and count of repos by main language, side by side.
pub fn langs(s: &Summary) -> String {
    const NAME_W: i64 = 82;
    const PITCH: i64 = 22;
    let rows = s.by_size.len().max(s.by_repo.len()).max(1) as i64;
    let col_w = (WIDTH - 30) as f64 / 2.0;
    let bar_max = col_w - NAME_W as f64 - 44.0;

    let total = s.by_size.iter().map(|c| c.value).sum::<i64>().max(1);
    let groups = [
        (Num::Int(0), "rl0", "BY BYTES", &s.by_size),
        (Num::Float(col_w + 30.0), "rl1", "BY REPOS", &s.by_repo),
    ];

    let mut p = String::new();
    for (gi, (x, id, heading, data)) in groups.into_iter().enumerate() {
        p += &fade_group(delay(0.10, 0.10, gi), title(x, 12, heading));
        if data.is_empty() {
            continue;
        }

        let top = peak(data.iter().map(|c| c.value));
        let bar_x = x + Num::Int(NAME_W);
        let (clip, cursor) = wipe(
            id,
            (bar_x, 20),
            (bar_max.into(), rows * PITCH),
            delay(0.34, 0.12, gi),
            0.95,
        );
        p += &clip;
        for (ri, c) in data.iter().enumerate() {
            let y = 26 + ri as i64 * PITCH;
            let shown = match gi {
                0 => format!("{:.0}%", c.value as f64 / total as f64 * 100.0),
                _ => c.value.to_string(),
            };
            p += &fade_group(
                delay(delay(0.24, 0.10, gi), 0.05, ri),
                format!(
                    "{}{}",
                    text(x, y + 8, 11, clamp(&c.name.to_lowercase(), 11)).emph(),
                    text(x.value() + col_w, y + 8, 11, shown).end(),
                ),
            );
            p += &meter(id, bar_x.value(), y, bar_max, c.value, top);
        }
        p += &cursor;
    }
    document(26 + rows * PITCH + 6, &p)
}

/// `s` cut to at most `n` characters, ending in dots if anything was lost.
fn clamp(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.into();
    }
    s.chars().take(n.saturating_sub(3)).collect::<String>() + "..."
}
