// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Locators for JSON blobs embedded in script elements or assignments.
//!
//! See documentation/006-architecture.md.

// Rust guideline compliant 2026-10-09

use scraper::{Html, Selector};

/// Locate JSON in a script element by identifier or data attribute.
///
/// Quotes around the identifier and attribute order do not affect the match.
/// Candidates follow document order, so a malformed script cannot hide a
/// later valid one. The whole bounded response is scanned.
#[must_use]
pub fn element_candidates(text: &str, identifier: &str) -> Vec<String> {
    if identifier.is_empty() {
        return Vec::new();
    }
    let Ok(selector) = Selector::parse("script") else {
        return Vec::new();
    };
    Html::parse_document(text)
        .select(&selector)
        .filter_map(|script| {
            let attributes = script.value();
            let matched = ["id", "data-id", "data-json-id", "name"]
                .iter()
                .any(|name| attributes.attr(name) == Some(identifier));
            if !matched {
                return None;
            }
            let chunk = script.text().collect::<String>();
            let chunk = chunk.trim();
            (chunk.starts_with('{') || chunk.starts_with('[')).then(|| chunk.to_owned())
        })
        .collect()
}

/// Locate JSON assigned to a variable name in an assignment statement.
///
/// Assignments prefixed by `var`, `let`, `const`, `window.`, or `this.` are
/// recognized. A balanced scanner tracks strings and escapes so braces inside
/// text do not end the blob. Candidates follow document order.
#[must_use]
pub fn assignment_candidates(text: &str, name: &str) -> Vec<String> {
    if name.is_empty() {
        return Vec::new();
    }
    let mut candidates = Vec::new();
    for (index, _) in text.match_indices(name) {
        if !has_assignment_keyword(text[..index].trim_end()) {
            continue;
        }
        let Some(tail) = text[index + name.len()..].trim_start().strip_prefix('=') else {
            continue;
        };
        if tail.starts_with(['=', '>', '!']) {
            continue;
        }
        if let Some(blob) = balanced_json(tail) {
            candidates.push(blob);
        }
    }
    candidates
}

fn has_assignment_keyword(before: &str) -> bool {
    for keyword in ["var", "let", "const"] {
        if let Some(head) = before.strip_suffix(keyword)
            && head.chars().next_back().is_none_or(|ch| !is_ident(ch))
        {
            return true;
        }
    }
    before.ends_with("window.") || before.ends_with("this.")
}

fn is_ident(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ch == '$'
}

fn balanced_json(text: &str) -> Option<String> {
    let tail = text.trim_start();
    if !tail.starts_with(['{', '[']) {
        return None;
    }
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    for (index, byte) in tail.bytes().enumerate() {
        if let Some(marker) = quote {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == marker {
                quote = None;
            }
            continue;
        }
        match byte {
            b'"' | b'\'' => quote = Some(byte),
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(tail[..=index].to_owned());
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_single_quoted_identifier() {
        let body = r#"<script data-id='payload' type='application/json'>{"jobs":[]}</script>"#;
        assert_eq!(element_candidates(body, "payload").len(), 1);
    }

    #[test]
    fn skips_malformed_first_candidate() {
        let body = concat!(
            "<script id='payload'>{bad}</script>",
            r#"<script id='payload'>{"jobs":[1]}</script>"#,
        );
        let candidates = element_candidates(body, "payload");
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[1], r#"{"jobs":[1]}"#);
    }

    #[test]
    fn finds_assignment_with_spaced_equals() {
        let body = r#"const Payload = {"jobs": [1]}; var Other = [2];"#;
        assert_eq!(
            assignment_candidates(body, "Payload"),
            vec![r#"{"jobs": [1]}"#]
        );
    }

    #[test]
    fn ignores_braces_inside_strings() {
        let body = r#"var Payload = {"text": "}"};"#;
        assert_eq!(
            assignment_candidates(body, "Payload"),
            vec![r#"{"text": "}"}"#]
        );
    }

    #[test]
    fn finds_later_assignment_after_malformed_one() {
        let body = r#"const Payload = {bad}; var Payload = {"ok":1};"#;
        assert_eq!(
            assignment_candidates(body, "Payload"),
            vec!["{bad}", r#"{"ok":1}"#]
        );
    }

    #[test]
    fn finds_script_after_large_prefix() {
        let prefix = "x".repeat(9 * 1024 * 1024);
        let body = format!(
            r#"{prefix}<script id='payload' type='application/json'>{{"jobs":[]}}</script>"#
        );
        assert_eq!(element_candidates(&body, "payload").len(), 1);
    }

    #[test]
    fn ignores_empty_locator_names() {
        assert_eq!(
            element_candidates("<script id='x'>{}</script>", ""),
            Vec::<String>::new()
        );
        assert_eq!(
            assignment_candidates("var X = {};", ""),
            Vec::<String>::new()
        );
    }
}
