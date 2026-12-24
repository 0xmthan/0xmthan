use crate::fonts;
use crate::svg::{WIDTH, advance, document_with, text};

/// A section heading in the mono face with a hairline running right. GitHub
/// strips <style> from markdown, so rendering the label as SVG is the only way
/// to put the page's own typeface on it. The rule starts past the widest
/// plausible advance so a narrower font widens the gap rather than colliding.
///
/// The font is subset, so a new word may need letters added to it.
pub fn heading(word: &str) -> String {
    const SIZE: i64 = 16;
    let rule_start = advance(word, SIZE) + 18.0;

    let body = format!(
        r#"{}<line x1="{rule_start:.0}" y1="12.5" x2="{WIDTH}" y2="12.5" class="u-s" stroke-width="1"/>"#,
        text(0, 18, SIZE, word).emph().bold(),
    );
    document_with(&fonts::HEAD, 26, &body)
}
