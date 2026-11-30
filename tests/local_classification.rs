// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Offline tests for query-guided local classification.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;

use scrappy::config::query_intent::JobQuery;
use scrappy::engine::classification::{self, WorkplaceMode};
use scrappy::engine::contract::ClassificationEvent;
use scrappy::engine::pipeline::{self, RunInput};
use scrappy::fetching::{Fetcher, Request, Response};
use scrappy::parsing::{Record, Workplace};
use scrappy::sources::manifest::parse;
use scrappy::sources::registry::Registry;

const MANIFEST: &str = r#"
version = 1
id = "classification-sample"
name = "Classification Sample"
family = "feeds_api"
health = "working"
request = "https://example.test/jobs"
parser = "json"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 600
max_concurrency = 2
robots = "allow"
attribution = "Example"
"#;

const BODY: &[u8] = br#"[
  {"title":"Backend Engineer","company":"Acme","url":"https://example.test/1","description":"Remote role located in Germany."},
  {"title":"Graphic Designer","company":"Acme","url":"https://example.test/2","description":"Design posters and banners."}
]"#;

struct ScriptedFetcher;

impl Fetcher for ScriptedFetcher {
    fn fetch(
        &self,
        request: &Request,
    ) -> impl std::future::Future<Output = Result<Response, String>> + Send {
        let response = Response::new(request.url.clone(), 200, BTreeMap::new(), BODY.to_vec());
        std::future::ready(response)
    }
}

fn registry() -> Registry {
    let mut registry = Registry::new();
    registry.insert(parse(MANIFEST).expect("manifest parses"));
    registry
}

fn run(terms: &[&str]) -> (Vec<scrappy::output::record::Job>, pipeline::RunSummary) {
    let query = JobQuery {
        terms: terms.iter().map(|term| (*term).to_owned()).collect(),
        ..JobQuery::default()
    };
    let input = RunInput {
        sources: vec!["classification-sample".to_owned()],
        fetched_at: "2026-11-30T00:00:00Z".to_owned(),
        query,
        ..RunInput::default()
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime builds");
    runtime
        .block_on(pipeline::run(&registry(), &input, &ScriptedFetcher))
        .expect("run completes")
}

fn sample_record() -> Record {
    Record::new("https://example.test/job", "AI Engineer", "Acme").expect("record builds")
}

#[test]
fn query_terms_reject_unrelated_records() {
    let record = Record::new("https://example.test/job", "Graphic Designer", "Studio")
        .expect("record builds");
    let query = JobQuery {
        terms: vec!["backend engineer".to_owned()],
        ..JobQuery::default()
    };
    assert!(!classification::classify(&record, &query).accepted);
}

#[test]
fn role_tokens_keep_related_tech_titles() {
    let record = sample_record();
    let query = JobQuery {
        terms: vec!["backend engineer".to_owned()],
        ..JobQuery::default()
    };
    let decision = classification::classify(&record, &query);
    assert!(decision.accepted);
    assert_eq!(decision.family, Some("ai engineer"));
}

#[test]
fn empty_query_preserves_records() {
    let decision = classification::classify(&sample_record(), &JobQuery::default());
    assert!(decision.accepted);
    assert_eq!(decision.family, None);
}

#[test]
fn remote_schema_field_beats_board_default() {
    let mut record = sample_record();
    record.workplace = Workplace::Hybrid;
    record.is_remote = Some(true);
    let decision = classification::classify(&record, &JobQuery::default());
    assert_eq!(decision.workplace, WorkplaceMode::Hybrid);
    assert_eq!(decision.workplace.remote_flag(), None);
}

#[test]
fn geographic_phrase_does_not_prove_remote() {
    let mut record = sample_record();
    record.description = Some("International role with relocation support.".to_owned());
    let decision = classification::classify(&record, &JobQuery::default());
    assert_eq!(decision.workplace, WorkplaceMode::Unknown);
}

#[test]
fn remote_and_onsite_evidence_conflicts() {
    let mut record = sample_record();
    record.workplace = Workplace::Remote;
    record.location = Some("Onsite in Berlin".to_owned());
    let decision = classification::classify(&record, &JobQuery::default());
    assert_eq!(decision.workplace, WorkplaceMode::Mixed);
}

#[test]
fn classification_event_serializes_stable_fields() {
    let event = ClassificationEvent {
        event: "job.classified",
        source_id: "sample".to_owned(),
        rejected: 1,
        ..ClassificationEvent::default()
    };
    let value = serde_json::to_value(&event).expect("event serializes");
    assert_eq!(value["event"], "job.classified");
    assert_eq!(value["rejected"], 1);
    assert!(value["family_counts"].is_object());
}

#[test]
fn non_empty_query_filters_records_through_the_run_path() {
    let (jobs, summary) = run(&["backend engineer"]);
    assert_eq!(jobs.len(), 1);
    assert_eq!(summary.emitted, 1);
    let report = summary.reports.first().expect("one source report");
    assert_eq!(report.skipped_classification, 1);
    assert_eq!(report.skipped_invalid, 0);
    assert_eq!(report.skipped_duplicate, 0);
}

#[test]
fn empty_query_preserves_all_golden_records() {
    let (jobs, summary) = run(&[]);
    assert_eq!(jobs.len(), 2);
    assert_eq!(summary.emitted, 2);
    let report = summary.reports.first().expect("one source report");
    assert_eq!(report.skipped_classification, 0);
}
