// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Local tech relevance and workplace-mode classification.
//!
//! See documentation/006-architecture.md.

// Rust guideline compliant 2026-10-09

use crate::config::query_intent::JobQuery;
use crate::parsing::{Record, Workplace};

/// Version of the built-in tech taxonomy.
pub const TAXONOMY_VERSION: u32 = 1;

/// Tech families used for upstream fanout and local ranking.
pub const TECH_FAMILIES: &[&str] = &[
    "software engineering",
    "backend engineering",
    "frontend engineering",
    "full stack engineering",
    "platform engineering",
    "devops engineering",
    "site reliability engineering",
    "data engineering",
    "machine learning engineering",
    "ai engineering",
    "mobile engineering",
    "security engineering",
    "qa engineering",
];

/// Role tokens that identify a technical posting.
const ROLE_TOKENS: &[&str] = &[
    "software engineer",
    "software developer",
    "backend engineer",
    "backend developer",
    "back-end engineer",
    "frontend engineer",
    "front-end engineer",
    "fullstack engineer",
    "full-stack engineer",
    "full stack engineer",
    "fullstack developer",
    "full-stack developer",
    "full stack developer",
    "platform engineer",
    "devops engineer",
    "sre",
    "site reliability engineer",
    "data engineer",
    "machine learning engineer",
    "ml engineer",
    "ai engineer",
    "artificial intelligence engineer",
    "mobile engineer",
    "android engineer",
    "ios engineer",
    "security engineer",
    "qa engineer",
    "test engineer",
    "programmer",
    "developer",
    "engineering manager",
    "engineering lead",
    "tech lead",
];

/// Tokens that clearly describe a non-technical posting.
const NON_TECH_TOKENS: &[&str] = &[
    "graphic designer",
    "graphic design",
    "ux designer",
    "ui designer",
    "product designer",
    "interior designer",
    "fashion designer",
    "teacher",
    "nurse",
    "accountant",
    "cashier",
    "sales representative",
    "customer service representative",
    "recruiter",
    "hr manager",
    "driver",
    "warehouse worker",
    "electrician",
    "plumber",
    "chef",
    "waiter",
    "barista",
];

/// Workplace mode derived from local evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkplaceMode {
    /// Evidence supports a remote role.
    Remote,
    /// Evidence supports an onsite role.
    Onsite,
    /// Evidence supports a hybrid role.
    Hybrid,
    /// Evidence conflicts across sources.
    Mixed,
    /// No workplace evidence was found.
    Unknown,
}

impl WorkplaceMode {
    /// Convert the mode into the published tri-state remote flag.
    #[must_use]
    pub const fn remote_flag(self) -> Option<bool> {
        match self {
            Self::Remote => Some(true),
            Self::Onsite => Some(false),
            Self::Hybrid | Self::Mixed | Self::Unknown => None,
        }
    }

    /// Return a stable token for structured diagnostics.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Remote => "remote",
            Self::Onsite => "onsite",
            Self::Hybrid => "hybrid",
            Self::Mixed => "mixed",
            Self::Unknown => "unknown",
        }
    }
}

/// Geographic eligibility derived from local evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eligibility {
    /// Eligibility is limited to one country or region.
    CountrySpecific,
    /// Eligibility spans multiple countries or regions.
    Global,
    /// No eligibility evidence was found.
    Unknown,
}

impl Eligibility {
    /// Return a stable token for structured diagnostics.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CountrySpecific => "country_specific",
            Self::Global => "global",
            Self::Unknown => "unknown",
        }
    }
}

/// Local classification decision for one record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// True when the record matches the user's query terms.
    pub accepted: bool,
    /// Tech family token of the deciding rule when one was found.
    pub family: Option<&'static str>,
    /// Workplace mode from local evidence.
    pub workplace: WorkplaceMode,
    /// Geographic eligibility from local evidence.
    pub eligibility: Eligibility,
}

/// Classify one record against the normalized user query.
#[must_use]
pub fn classify(record: &Record, query: &JobQuery) -> Decision {
    let title = record.title.trim().to_ascii_lowercase();
    let description = record
        .description
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let location = record
        .location
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let text = format!("{title} {description}");
    let (accepted, family) = relevance(&title, &text, query);
    let (workplace, eligibility) = workplace(record, &title, &description, &location);
    Decision {
        accepted,
        family,
        workplace,
        eligibility,
    }
}

fn relevance(title: &str, text: &str, query: &JobQuery) -> (bool, Option<&'static str>) {
    if query.terms.is_empty() {
        return (true, None);
    }
    for term in &query.terms {
        if text.contains(&term.to_ascii_lowercase()) {
            return (true, Some("user_term"));
        }
    }
    if NON_TECH_TOKENS.iter().any(|token| title.contains(token)) {
        return (false, None);
    }
    for token in ROLE_TOKENS {
        if title.contains(token) {
            return (true, Some(token));
        }
    }
    (false, None)
}

fn workplace(
    record: &Record,
    title: &str,
    description: &str,
    location: &str,
) -> (WorkplaceMode, Eligibility) {
    let enum_mode = match record.workplace {
        Workplace::Remote => Some(WorkplaceMode::Remote),
        Workplace::Onsite => Some(WorkplaceMode::Onsite),
        Workplace::Hybrid => Some(WorkplaceMode::Hybrid),
        Workplace::Unknown => None,
    }
    .or_else(|| {
        record.is_remote.map(|remote| {
            if remote {
                WorkplaceMode::Remote
            } else {
                WorkplaceMode::Onsite
            }
        })
    });
    let eligibility = eligibility(description, location, title);
    let evidence = [
        ("remote", WorkplaceMode::Remote),
        ("work from home", WorkplaceMode::Remote),
        ("telecommute", WorkplaceMode::Remote),
        ("wfh", WorkplaceMode::Remote),
        ("hybrid", WorkplaceMode::Hybrid),
        ("onsite", WorkplaceMode::Onsite),
        ("on-site", WorkplaceMode::Onsite),
        ("in office", WorkplaceMode::Onsite),
        ("office days", WorkplaceMode::Onsite),
    ];
    let description_modes: Vec<WorkplaceMode> = evidence
        .iter()
        .filter(|(token, _)| description.contains(token))
        .map(|(_, mode)| *mode)
        .collect();
    let location_modes: Vec<WorkplaceMode> = evidence
        .iter()
        .filter(|(token, _)| location.contains(token))
        .map(|(_, mode)| *mode)
        .collect();
    let title_modes: Vec<WorkplaceMode> = evidence
        .iter()
        .filter(|(token, _)| title.contains(token))
        .map(|(_, mode)| *mode)
        .collect();
    let mut signals = Vec::new();
    if let Some(mode) = enum_mode {
        signals.push(mode);
    }
    signals.extend(description_modes);
    signals.extend(location_modes);
    signals.extend(title_modes);
    let mode = combine(signals);
    (mode, eligibility)
}

fn combine(signals: Vec<WorkplaceMode>) -> WorkplaceMode {
    let mut result = WorkplaceMode::Unknown;
    for signal in signals {
        result = match (result, signal) {
            (WorkplaceMode::Unknown, next) => next,
            (current, WorkplaceMode::Unknown) => current,
            (WorkplaceMode::Mixed, _) | (_, WorkplaceMode::Mixed) => WorkplaceMode::Mixed,
            (WorkplaceMode::Remote, WorkplaceMode::Remote)
            | (WorkplaceMode::Onsite, WorkplaceMode::Onsite)
            | (WorkplaceMode::Hybrid, WorkplaceMode::Hybrid) => result,
            (WorkplaceMode::Remote, WorkplaceMode::Hybrid)
            | (WorkplaceMode::Hybrid, WorkplaceMode::Remote) => WorkplaceMode::Hybrid,
            (WorkplaceMode::Remote | WorkplaceMode::Hybrid, WorkplaceMode::Onsite)
            | (WorkplaceMode::Onsite, WorkplaceMode::Remote | WorkplaceMode::Hybrid) => {
                WorkplaceMode::Mixed
            }
        };
    }
    result
}

fn eligibility(description: &str, location: &str, title: &str) -> Eligibility {
    const GLOBAL_TOKENS: &[&str] = &[
        "international",
        "global",
        "worldwide",
        "anywhere",
        "multiple countries",
        "all countries",
    ];
    const COUNTRY_TOKENS: &[&str] = &[
        "united states",
        "united kingdom",
        "canada",
        "germany",
        "india",
        "australia",
        "us only",
        "uk only",
        "based in",
    ];
    let text = format!("{title} {description} {location}");
    if GLOBAL_TOKENS.iter().any(|token| text.contains(token)) {
        return Eligibility::Global;
    }
    if COUNTRY_TOKENS.iter().any(|token| text.contains(token)) {
        return Eligibility::CountrySpecific;
    }
    Eligibility::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(title: &str, description: Option<&str>, location: Option<&str>) -> Record {
        let mut record = Record::new("https://example.test/1", title, "Example").expect("record");
        record.description = description.map(str::to_owned);
        record.location = location.map(str::to_owned);
        record
    }

    fn query(term: &str) -> JobQuery {
        JobQuery {
            terms: vec![term.to_owned()],
            ..JobQuery::default()
        }
    }

    #[test]
    fn user_term_accepts_and_names_the_rule() {
        let decision = classify(
            &record("Senior Software Engineer", None, None),
            &query("software engineer"),
        );
        assert!(decision.accepted);
        assert_eq!(decision.family, Some("user_term"));
    }

    #[test]
    fn obvious_non_tech_title_is_rejected() {
        let decision = classify(
            &record("Graphic Designer", None, None),
            &query("software engineer"),
        );
        assert!(!decision.accepted);
    }

    #[test]
    fn role_token_accepts_related_title() {
        let decision = classify(
            &record("Senior Backend Engineer", None, None),
            &query("python developer"),
        );
        assert!(decision.accepted);
        assert_eq!(decision.family, Some("backend engineer"));
    }

    #[test]
    fn empty_query_disables_the_gate() {
        let decision = classify(
            &record("Graphic Designer", None, None),
            &JobQuery::default(),
        );
        assert!(decision.accepted);
        assert_eq!(decision.family, None);
    }

    #[test]
    fn hybrid_enum_overrides_location_remote() {
        let mut record = record("Engineer", Some("Work from home"), Some("Remote"));
        record.workplace = Workplace::Hybrid;
        let decision = classify(&record, &JobQuery::default());
        assert_eq!(decision.workplace, WorkplaceMode::Hybrid);
    }

    #[test]
    fn international_phrase_is_not_remote_proof() {
        let decision = classify(
            &record("Engineer", Some("International role"), None),
            &JobQuery::default(),
        );
        assert_eq!(decision.workplace, WorkplaceMode::Unknown);
        assert_eq!(decision.eligibility, Eligibility::Global);
    }

    #[test]
    fn conflicting_evidence_is_mixed() {
        let decision = classify(
            &record("Engineer", Some("Remote role with two office days"), None),
            &JobQuery::default(),
        );
        assert_eq!(decision.workplace, WorkplaceMode::Mixed);
    }

    #[test]
    fn remote_title_keeps_country_eligibility() {
        let decision = classify(
            &record("Remote Engineer - United States", None, None),
            &JobQuery::default(),
        );
        assert_eq!(decision.workplace, WorkplaceMode::Remote);
        assert_eq!(decision.eligibility, Eligibility::CountrySpecific);
        assert_eq!(decision.workplace.remote_flag(), Some(true));
    }

    #[test]
    fn taxonomy_version_is_stable() {
        assert_eq!(TAXONOMY_VERSION, 1);
        assert!(TECH_FAMILIES.contains(&"ai engineering"));
    }
}
