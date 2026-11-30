// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Normalized job search intent.
//! See documentation/004-configuration.md.

// Rust guideline compliant 2026-10-09

use crate::config::{Config, OneOrMany};

/// Search intent shared by request building and local classification.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobQuery {
    /// Ordered, deduplicated search terms.
    pub terms: Vec<String>,
    /// Optional normalized location text.
    pub location: Option<String>,
    /// Remote preference declared by the user.
    pub remote: Option<bool>,
    /// Job type declared by the user.
    pub job_type: Option<String>,
}

/// Build one query intent from a resolved configuration.
#[must_use]
pub fn from_config(config: &Config) -> JobQuery {
    let terms = config
        .search
        .clone()
        .map_or_else(Vec::new, OneOrMany::into_vec)
        .into_iter()
        .map(|term| term.trim().to_owned())
        .filter(|term| !term.is_empty())
        .fold(Vec::new(), |mut terms, term| {
            if !terms.contains(&term) {
                terms.push(term);
            }
            terms
        });
    JobQuery {
        terms,
        location: None,
        remote: config.is_remote,
        job_type: config.job_type.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_search_produces_one_term() {
        let config = Config {
            search: Some(OneOrMany::One(" software engineer ".to_owned())),
            ..Config::default()
        };
        assert_eq!(from_config(&config).terms, ["software engineer"]);
    }

    #[test]
    fn array_search_preserves_order_and_deduplicates() {
        let config = Config {
            search: Some(OneOrMany::Many(vec![
                "ai engineer".to_owned(),
                "backend developer".to_owned(),
                "ai engineer".to_owned(),
            ])),
            ..Config::default()
        };
        assert_eq!(
            from_config(&config).terms,
            ["ai engineer", "backend developer"]
        );
    }

    #[test]
    fn empty_search_is_explicit() {
        let config = Config {
            search: Some(OneOrMany::Many(Vec::new())),
            ..Config::default()
        };
        let query = from_config(&config);
        assert_eq!(query.terms, [] as [String; 0]);
        assert_eq!(query.location, None);
        assert_eq!(query.remote, None);
        assert_eq!(query.job_type, None);
    }

    #[test]
    fn query_carries_user_filters() {
        let config = Config {
            is_remote: Some(true),
            job_type: Some("fulltime".to_owned()),
            ..Config::default()
        };
        let query = from_config(&config);
        assert_eq!(query.remote, Some(true));
        assert_eq!(query.job_type.as_deref(), Some("fulltime"));
    }
}
