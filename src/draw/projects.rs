use crate::summary::Summary;
use crate::svg::{WIDTH, advance, clamp, delay, document, escape, fade_group, text, wipe};

const SIZE: i64 = 11;
const LINE: i64 = 20;
const FIRST: i64 = 38;
/// Longest name shown, dots included.
const NAME_MAX: usize = 18;

/// The top starred repos as the output of the command that finds them: stars, name with its main
/// language as the file extension, description. Columns fit their contents and
/// the description gets the rest.
pub fn projects(login: &str, s: &Summary) -> String {
    let char_w = advance("0", SIZE);
    let gap = 2.0 * char_w;
    let column = |longest: Option<usize>| longest.unwrap_or(0) as f64 * char_w;

    let files: Vec<(String, &str)> = s
        .top_repos
        .iter()
        .map(|r| {
            let ext = r.lang.as_deref().map_or("", extension);
            (clamp(&r.name, NAME_MAX), ext)
        })
        .collect();

    let stars = s.top_repos.iter().map(|r| r.stars.to_string().len());
    let stars_end = column(stars.max());
    let name_x = stars_end + gap;
    let lengths = files
        .iter()
        .map(|(name, ext)| name.chars().count() + ext.len());
    let about_x = name_x + column(lengths.max()) + gap;
    let room = ((WIDTH as f64 - about_x) / char_w) as usize;

    let command = format!("gh search repos --owner {login} --sort stars");
    let command_w = advance(&command, SIZE) + gap;
    let (clip, cursor) = wipe("rp", (0.into(), 2), (command_w.into(), 14), 0.10, 0.7);
    let mut p = format!(
        r#"{clip}<g clip-path="url(#rp)">{}</g>{cursor}"#,
        text(
            0,
            13,
            SIZE,
            format!(r#"<tspan class="e-f">$</tspan> {command}"#)
        ),
    );

    for (i, (repo, (name, ext))) in s.top_repos.iter().zip(&files).enumerate() {
        let y = FIRST + i as i64 * LINE;
        let file = format!(r#"{name}<tspan class="m-f">{ext}</tspan>"#);
        let about = shorten(repo.about.as_deref().unwrap_or("-"), room);
        p += &fade_group(
            delay(0.85, 0.06, i),
            format!(
                "{}{}{}",
                text(stars_end, y, SIZE, repo.stars).end(),
                text(name_x, y, SIZE, file).emph(),
                text(about_x, y, SIZE, escape(&about)),
            ),
        );
    }
    document(FIRST + s.top_repos.len() as i64 * LINE + 4, &p)
}

/// `s` cut to at most `n` characters between words, ending in two dots.
fn shorten(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.into();
    }
    // One extra character, so a word that ends exactly at the limit survives.
    let head: String = s.chars().take(n.saturating_sub(1)).collect();
    let end = head.rfind(' ').unwrap_or(0);
    head[..end]
        .trim_end_matches([' ', ',', '.', ':'])
        .to_string()
        + ".."
}

/// The file extension for a lowercase language name, or nothing if it has no
/// obvious one.
fn extension(lang: &str) -> &'static str {
    match lang {
        "c" => ".c",
        "c++" => ".cpp",
        "c#" => ".cs",
        "css" => ".css",
        "dart" => ".dart",
        "go" => ".go",
        "html" => ".html",
        "java" => ".java",
        "javascript" => ".js",
        "jupyter notebook" => ".ipynb",
        "kotlin" => ".kt",
        "lua" => ".lua",
        "python" => ".py",
        "rust" => ".rs",
        "shell" => ".sh",
        "swift" => ".swift",
        "typescript" => ".ts",
        _ => "",
    }
}
