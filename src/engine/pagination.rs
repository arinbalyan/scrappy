// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Manifest pagination strategies.
//!
//! Supported forms are `page:N`, `page:start:end`, `offset:step`,
//! `offset:step:pages`, `cursor:token`, `cursor:url:<path>`, and bounded
//! fanout. See documentation/006-architecture.md.

// Rust guideline compliant 2026-10-09

use crate::sources::adapter::EffectiveRequest;

/// Largest page count or offset page count accepted from a manifest.
pub const MAX_PAGES: u32 = 1000;

/// Parsed pagination strategy for one manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Strategy {
    /// One request only.
    None,
    /// Page numbers from `start` through `end`.
    Page {
        /// First page number.
        start: u32,
        /// Last page number.
        end: u32,
    },
    /// Offsets starting at zero with a fixed step.
    Offset {
        /// Offset increment between requests.
        step: u32,
        /// Number of offset requests.
        pages: u32,
    },
    /// Cursor token supplied by the response.
    Cursor,
    /// Absolute URL supplied by a JSON path in the response.
    CursorUrl {
        /// Dot-separated JSON path carrying the next request URL.
        path: String,
    },
    /// Bounded fanout over an id array.
    Fanout {
        /// Size of each fanout batch.
        batch: u32,
        /// Maximum ids requested.
        max_ids: u32,
    },
}

impl Strategy {
    /// Query placeholder that selects the next page or offset.
    #[must_use]
    pub fn query_key(&self) -> Option<&'static str> {
        match self {
            Self::None | Self::Fanout { .. } | Self::CursorUrl { .. } => None,
            Self::Page { .. } => Some("page"),
            Self::Offset { .. } => Some("offset"),
            Self::Cursor => Some("cursor"),
        }
    }

    /// Values assigned to the query placeholder in request order.
    #[must_use]
    pub fn values(&self) -> Vec<u32> {
        match self {
            Self::Page { start, end } => (*start..=*end).collect(),
            Self::Offset { step, pages } => (0..*pages).map(|index| index * *step).collect(),
            Self::None | Self::Cursor | Self::CursorUrl { .. } | Self::Fanout { .. } => vec![0],
        }
    }
}

/// Parse a manifest pagination string.
#[must_use]
pub fn parse(text: &str) -> Strategy {
    let text = text.trim().to_ascii_lowercase();
    if text == "none" || text.is_empty() {
        return Strategy::None;
    }
    if let Some(rest) = text.strip_prefix("page:") {
        let parts: Vec<u32> = rest
            .split(':')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        return match parts.as_slice() {
            [end] if *end > 0 => Strategy::Page {
                start: 1,
                end: (*end).min(MAX_PAGES),
            },
            [start, end] if start <= end => Strategy::Page {
                start: *start,
                end: (*end).min(MAX_PAGES),
            },
            _ => Strategy::None,
        };
    }
    if let Some(path) = text.strip_prefix("cursor:url:") {
        let path = path.trim();
        if !path.is_empty() && path.split('.').all(|part| !part.is_empty()) {
            return Strategy::CursorUrl {
                path: path.to_owned(),
            };
        }
        return Strategy::None;
    }
    if text == "cursor:next" || text.starts_with("cursor:") {
        return Strategy::Cursor;
    }
    if let Some(rest) = text.strip_prefix("fanout:") {
        let parts: Vec<u32> = rest
            .split(':')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        return match parts.as_slice() {
            [batch, max_ids] if *batch > 0 && *max_ids > 0 => Strategy::Fanout {
                batch: *batch,
                max_ids: (*max_ids).min(MAX_PAGES),
            },
            _ => Strategy::None,
        };
    }
    if let Some(rest) = text.strip_prefix("offset:") {
        let parts: Vec<u32> = rest
            .split(':')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        return match parts.as_slice() {
            [step] if *step > 0 => Strategy::Offset {
                step: *step,
                pages: 1,
            },
            [step, pages] if *step > 0 && *pages > 0 => Strategy::Offset {
                step: *step,
                pages: (*pages).min(MAX_PAGES),
            },
            _ => Strategy::None,
        };
    }
    Strategy::None
}

/// Return true when the effective request can consume the strategy value.
///
/// Pagination placeholders may live in the URL or in a seeded POST body, so
/// both parts of the request are inspected.
#[must_use]
pub fn effective_template_supports(request: &EffectiveRequest, strategy: &Strategy) -> bool {
    let Some(name) = strategy.query_key() else {
        return false;
    };
    let key = format!("{{query:{name}}}");
    request.template.contains(&key)
        || request
            .options
            .body
            .as_deref()
            .is_some_and(|body| body.contains(&key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::manifest::RequestOptions;

    #[test]
    fn parses_page_ranges() {
        assert_eq!(parse("page:3"), Strategy::Page { start: 1, end: 3 });
        assert_eq!(parse("page:0:6"), Strategy::Page { start: 0, end: 6 });
        assert_eq!(parse("page:1:8"), Strategy::Page { start: 1, end: 8 });
    }

    #[test]
    fn parses_offset_pages() {
        assert_eq!(
            parse("offset:20:10"),
            Strategy::Offset {
                step: 20,
                pages: 10
            }
        );
        assert_eq!(
            Strategy::Offset { step: 20, pages: 3 }.values(),
            vec![0, 20, 40]
        );
    }

    #[test]
    fn unsupported_strategies_stay_single_request() {
        assert_eq!(parse("cursor:next"), Strategy::Cursor);
        assert_eq!(
            parse("cursor:url:next"),
            Strategy::CursorUrl {
                path: "next".to_owned()
            }
        );
        assert_eq!(parse("cursor:url:"), Strategy::None);
        assert_eq!(parse("cursor:url:a..b"), Strategy::None);
        assert_eq!(
            parse("fanout:10:45"),
            Strategy::Fanout {
                batch: 10,
                max_ids: 45
            }
        );
        assert_eq!(parse("numbered pages"), Strategy::None);
    }

    #[test]
    fn template_must_use_the_placeholder() {
        let request = |template: &str| EffectiveRequest {
            template: template.to_owned(),
            options: RequestOptions::default(),
        };
        assert!(effective_template_supports(
            &request("https://x/?page={query:page}"),
            &parse("page:2")
        ));
        assert!(!effective_template_supports(
            &request("https://x/?page=1"),
            &parse("page:2")
        ));
    }

    #[test]
    fn seeded_body_placeholder_enables_pagination() {
        let request = EffectiveRequest {
            template: "https://x/widgets".to_owned(),
            options: RequestOptions {
                body: Some(r#"{"page":{query:page}}"#.to_owned()),
                ..RequestOptions::default()
            },
        };
        assert!(effective_template_supports(&request, &parse("page:2")));
        assert!(!effective_template_supports(
            &request,
            &parse("offset:20:10")
        ));
    }

    #[test]
    fn seed_override_template_enables_pagination() {
        let plain = EffectiveRequest {
            template: "https://x/?page=1".to_owned(),
            options: RequestOptions::default(),
        };
        let seeded = EffectiveRequest {
            template: "https://x/?page={query:page}".to_owned(),
            options: RequestOptions::default(),
        };
        assert!(!effective_template_supports(&plain, &parse("page:2")));
        assert!(effective_template_supports(&seeded, &parse("page:2")));
    }
}
