// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Plain-text extraction from HTML fragments embedded in JSON fields.
//!
//! See documentation/006-architecture.md.

// Rust guideline compliant 2026-10-09

use scraper::{ElementRef, Html};

/// Convert an HTML fragment to plain text.
///
/// Entities are decoded, script and style content is dropped, and block
/// boundaries become line breaks. Plain input is returned unchanged.
#[must_use]
pub fn to_text(fragment: &str) -> String {
    if !fragment.contains('<') && !fragment.contains('&') {
        return fragment.to_owned();
    }
    let document = Html::parse_fragment(fragment);
    let mut output = String::with_capacity(fragment.len());
    for child in document.root_element().children() {
        if let Some(element) = ElementRef::wrap(child) {
            visit(element, &mut output);
        } else if let Some(text) = child.value().as_text() {
            output.push_str(text);
        }
    }
    normalize(&output)
}

fn visit(element: ElementRef<'_>, output: &mut String) {
    if matches!(element.value().name(), "script" | "style") {
        return;
    }
    for child in element.children() {
        if let Some(child) = ElementRef::wrap(child) {
            visit(child, output);
        } else if let Some(text) = child.value().as_text() {
            output.push_str(text);
        }
    }
    if is_block(element.value().name()) {
        output.push('\n');
    }
}

fn is_block(name: &str) -> bool {
    matches!(
        name,
        "p" | "div"
            | "br"
            | "li"
            | "tr"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "section"
            | "article"
    )
}

fn normalize(text: &str) -> String {
    let mut lines = Vec::new();
    for line in text.lines() {
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_markup_and_decodes_entities() {
        let input = "<p>Build &amp; ship</p><p>Remote &#8212; EU</p>";
        assert_eq!(to_text(input), "Build & ship\nRemote \u{2014} EU");
    }

    #[test]
    fn removes_script_and_style_content() {
        let input = "<style>.x{color:red}</style><p>Visible</p><script>bad()</script>";
        assert_eq!(to_text(input), "Visible");
    }

    #[test]
    fn preserves_line_breaks() {
        let input = "First<br>Second\nThird";
        assert_eq!(to_text(input), "First\nSecond\nThird");
    }

    #[test]
    fn leaves_plain_text_unchanged() {
        let input = "Plain text with punctuation.";
        assert_eq!(to_text(input), input);
    }
}
