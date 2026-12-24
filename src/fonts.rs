//! The embedded typeface, inlined as data URIs. An external font URL cannot
//! work: these SVGs load through <img>, and browsers refuse subresources for an
//! image document. Inlining also pins the 0.600em advance the year grid assumes.

use std::sync::LazyLock;

use base64::prelude::{BASE64_STANDARD, Engine};

/// Basic latin, regular and semibold, for the stat graphics.
pub static TEXT: LazyLock<String> = LazyLock::new(|| {
    face(include_bytes!("../fonts/jbmono-400.woff2"), 400)
        + &face(include_bytes!("../fonts/jbmono-600.woff2"), 600)
});

/// Only the letters used by the section headings.
pub static HEAD: LazyLock<String> =
    LazyLock::new(|| face(include_bytes!("../fonts/jbmono-head.woff2"), 600));

fn face(blob: &[u8], weight: u32) -> String {
    format!(
        "@font-face{{font-family:JBMono;font-style:normal;\
         font-weight:{weight};font-display:block;\
         src:url(data:font/woff2;base64,{}) format('woff2')}}",
        BASE64_STANDARD.encode(blob)
    )
}
