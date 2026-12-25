//! SVG building blocks shared by the graphics.

use std::fmt;
use std::ops::Add;

use crate::fonts;

pub const WIDTH: i64 = 620;
/// Default duration of a wipe, in seconds.
pub const REVEAL: f64 = 1.3;

pub const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

const MONO: &str = "JBMono,ui-monospace,SFMono-Regular,Menlo,Consolas,\
                    &apos;Liberation Mono&apos;,monospace";

struct Theme {
    data: &'static str,
    emph: &'static str,
    dim: &'static str,
    rule: &'static str,
    surface: &'static str,
}

const LIGHT: Theme = Theme {
    data: "#6e7681",
    emph: "#424a53",
    dim: "#8c959f",
    rule: "#d8dee4",
    surface: "#ffffff",
};

const DARK: Theme = Theme {
    data: "#c9d1d9",
    emph: "#f0f6fc",
    dim: "#8b949e",
    rule: "#30363d",
    surface: "#0d1117",
};

impl Theme {
    fn css(&self) -> String {
        let Theme {
            data,
            emph,
            dim,
            rule,
            surface,
        } = self;
        format!(
            ".d-f{{fill:{data}}}.d-s{{stroke:{data}}}.e-f{{fill:{emph}}}\
             .m-f{{fill:{dim}}}.u-s{{stroke:{rule}}}.r{{stroke:{surface}}}"
        )
    }
}

/// A coordinate. Integers print as "620" and floats always keep a decimal
/// point, as "620.0".
#[derive(Clone, Copy)]
pub enum Num {
    Int(i64),
    Float(f64),
}

impl Num {
    pub fn value(self) -> f64 {
        match self {
            Num::Int(v) => v as f64,
            Num::Float(v) => v,
        }
    }
}

impl From<i64> for Num {
    fn from(v: i64) -> Self {
        Num::Int(v)
    }
}

impl From<f64> for Num {
    fn from(v: f64) -> Self {
        Num::Float(v)
    }
}

impl Add for Num {
    type Output = Num;

    /// Promotes to float if either side is one.
    fn add(self, other: Num) -> Num {
        match (self, other) {
            (Num::Int(a), Num::Int(b)) => Num::Int(a + b),
            (a, b) => Num::Float(a.value() + b.value()),
        }
    }
}

impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Num::Int(v) => write!(f, "{v}"),
            Num::Float(v) => write!(f, "{v:?}"),
        }
    }
}

/// The animation start for item `i` of a staggered series.
pub fn delay(base: f64, step: f64, i: usize) -> f64 {
    base + step * i as f64
}

/// A rough monospace advance width, for layout maths only.
pub fn advance(text: &str, size: i64) -> f64 {
    (text.chars().count() as i64 * size) as f64 * 0.6
}

/// Both palettes. The dark one is selected by the viewer's OS preference, since
/// an <img>-loaded SVG cannot see GitHub's theme setting.
fn style(font: &str) -> String {
    format!(
        "<style>{font}{}.w{{fill:{};opacity:.13}}\
         @media(prefers-color-scheme:dark){{{}.w{{fill:{};opacity:.16}}}}</style>",
        LIGHT.css(),
        LIGHT.data,
        DARK.css(),
        DARK.data,
    )
}

/// Wraps `body` in a full-width document that embeds `font`.
pub fn document_with(font: &str, height: i64, body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" fill="none" font-family="{MONO}">{}{body}</svg>"#,
        style(font)
    )
}

pub fn document(height: i64, body: &str) -> String {
    document_with(&fonts::TEXT, height, body)
}

pub fn fade_for(delay: f64, dur: f64) -> String {
    format!(
        r#"<animate attributeName="opacity" from="0" to="1" begin="{delay:.2}s" dur="{dur:?}s" fill="freeze"/>"#
    )
}

pub fn fade(delay: f64) -> String {
    fade_for(delay, 0.45)
}

/// A group that fades in after `delay` seconds.
pub fn fade_group(delay: f64, body: impl fmt::Display) -> String {
    format!(r#"<g opacity="0">{}{body}</g>"#, fade(delay))
}

/// A left-to-right clipPath reveal, plus the cursor block riding its edge.
/// Returns (clip, cursor).
pub fn wipe(
    id: &str,
    (x, y): (Num, i64),
    (w, h): (Num, i64),
    delay: f64,
    dur: f64,
) -> (String, String) {
    let clip = format!(
        r#"<clipPath id="{id}"><rect x="{x}" y="{y}" height="{h}" width="0"><animate attributeName="width" from="0" to="{w}" begin="{delay:.2}s" dur="{dur:?}s" fill="freeze"/></rect></clipPath>"#
    );
    let cursor = format!(
        concat!(
            r#"<rect y="{y}" width="2" height="{h}" class="d-f" opacity="0">"#,
            r#"<animate attributeName="x" from="{x}" to="{to}" begin="{delay:.2}s" dur="{dur:?}s" fill="freeze"/>"#,
            r#"<set attributeName="opacity" to="0.55" begin="{delay:.2}s"/>"#,
            r#"<set attributeName="opacity" to="0" begin="{done:.2}s"/></rect>"#,
        ),
        y = y,
        h = h,
        x = x,
        to = x + w,
        delay = delay,
        dur = dur,
        done = delay + dur,
    );
    (clip, cursor)
}

/// One line of text. Dim, regular and start-anchored unless told otherwise.
pub struct Text {
    x: Num,
    y: Num,
    size: i64,
    body: String,
    class: &'static str,
    anchor: &'static str,
    extra: &'static str,
}

pub fn text(x: impl Into<Num>, y: impl Into<Num>, size: i64, body: impl ToString) -> Text {
    Text {
        x: x.into(),
        y: y.into(),
        size,
        body: body.to_string(),
        class: "m-f",
        anchor: "",
        extra: "",
    }
}

/// The small caps line above a chart.
pub fn title(x: impl Into<Num>, y: i64, body: &str) -> Text {
    Text {
        extra: r#" letter-spacing="1.3""#,
        ..text(x, y, 9, body)
    }
}

impl Text {
    pub fn emph(self) -> Self {
        Text {
            class: "e-f",
            ..self
        }
    }

    pub fn bold(self) -> Self {
        Text {
            extra: r#" font-weight="600""#,
            ..self
        }
    }

    pub fn end(self) -> Self {
        Text {
            anchor: r#" text-anchor="end""#,
            ..self
        }
    }
}

impl fmt::Display for Text {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Text {
            x,
            y,
            size,
            body,
            class,
            anchor,
            extra,
        } = self;
        write!(
            f,
            r#"<text x="{x}" y="{y}" class="{class}" font-size="{size}"{anchor}{extra}>{body}</text>"#
        )
    }
}

/// A horizontal bar: rounded data-end, square baseline. Bars too short to round
/// are dropped rather than drawn as a nub.
fn hbar(x: f64, y: f64, w: f64, class: &str) -> String {
    const H: f64 = 7.0;
    if w <= 0.6 {
        return String::new();
    }
    let r = w.min(3.0);
    let (right, bottom) = (x + w, y + H);
    format!(
        r#"<path d="M{x:.1} {y:.1}H{:.1}Q{right:.1} {y:.1} {right:.1} {:.1}V{:.1}Q{right:.1} {bottom:.1} {:.1} {bottom:.1}H{x:.1}Z" class="{class}"/>"#,
        right - r,
        y + r,
        bottom - r,
        right - r,
    )
}

/// A bar filled to `value / top` over its full-width track, revealed by `clip`.
pub fn meter(clip: &str, x: f64, y: i64, max: f64, value: i64, top: i64) -> String {
    let y = y as f64;
    format!(
        r#"<g clip-path="url(#{clip})">{}{}</g>"#,
        hbar(x, y, max, "w"),
        hbar(x, y, max * value as f64 / top as f64, "d-f"),
    )
}

/// The largest value, or 1 when there is nothing to scale against.
pub fn peak(values: impl IntoIterator<Item = i64>) -> i64 {
    values.into_iter().fold(0, i64::max).max(1)
}

/// `s` cut to at most `n` characters, ending in two dots if anything was lost.
pub fn clamp(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.into();
    }
    s.chars().take(n.saturating_sub(2)).collect::<String>() + ".."
}

/// Makes outside text, such as a repo description, safe to put in the XML.
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
