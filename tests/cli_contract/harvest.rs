// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-29

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Output, Stdio};

use scrappy::config::Config;
use scrappy::engine::contract::{EXIT_CHALLENGE, EXIT_OK, EXIT_PARTIAL, EXIT_USAGE};
use scrappy::engine::pipeline::{self, RunInput, RunSummary};
use scrappy::fetching::{Fetcher, Request, Response};
use scrappy::sources::manifest::parse;
use scrappy::sources::registry::Registry;

const MANIFEST: &str = r#"
version = 1
id = "contract-sample"
name = "Contract Sample"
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
  {"title":"Engineer","company":"Acme","url":"https://example.test/1","description":"Write to jobs@example.test"},
  {"title":"Analyst","company":"Acme","url":"https://example.test/2","description":"Write to team@example.test"},
  {"title":"Engineer","company":"Acme","url":"https://example.test/1","description":"duplicate"}
]"#;

/// Counts collected in the same way as an offline harvest row.
#[derive(Debug, PartialEq, Eq)]
struct HarvestRow {
    records: usize,
    skipped: usize,
    emails: usize,
}

impl HarvestRow {
    fn from_summary(summary: &RunSummary, jobs: &[scrappy::output::record::Job]) -> Self {
        Self {
            records: jobs.len(),
            skipped: summary
                .reports
                .iter()
                .map(|report| report.skipped_invalid + report.skipped_duplicate)
                .sum(),
            emails: jobs.iter().map(|job| job.emails.len()).sum(),
        }
    }
}

enum Mode {
    Jobs,
    Challenge,
}

struct ScriptedFetcher {
    mode: Mode,
}

impl Fetcher for ScriptedFetcher {
    fn fetch(
        &self,
        request: &Request,
    ) -> impl std::future::Future<Output = Result<Response, String>> + Send {
        let response = match self.mode {
            Mode::Jobs => Response::new(request.url.clone(), 200, BTreeMap::new(), BODY.to_vec()),
            Mode::Challenge => Response::new(
                request.url.clone(),
                403,
                BTreeMap::new(),
                b"<title>cf-browser-verification</title>".to_vec(),
            ),
        };
        std::future::ready(response)
    }
}

fn registry() -> Registry {
    let mut registry = Registry::new();
    registry.insert(parse(MANIFEST).expect("manifest parses"));
    registry
}

fn input() -> RunInput {
    RunInput {
        sources: vec!["contract-sample".to_owned()],
        fetched_at: "2026-11-29T00:00:00Z".to_owned(),
        config: Config {
            email_discovery: Some(true),
            ..Config::default()
        },
        ..RunInput::default()
    }
}

#[tokio::test]
async fn clean_run_agrees_on_counts_and_exit_code() {
    let (jobs, summary) =
        pipeline::run(&registry(), &input(), &ScriptedFetcher { mode: Mode::Jobs })
            .await
            .expect("run completes");
    let row = HarvestRow::from_summary(&summary, &jobs);
    assert_eq!(
        row,
        HarvestRow {
            records: 2,
            skipped: 1,
            emails: 2,
        }
    );
    assert_eq!(summary.emitted, row.records);
    assert_eq!(summary.skipped, row.skipped);
    let terminal = summary.events.last().expect("terminal event exists");
    assert_eq!(terminal.event, "run.completed");
    assert_eq!(terminal.status, "completed");
    assert_eq!(terminal.emitted, row.records);
    assert_eq!(terminal.skipped, row.skipped);
    assert_eq!(pipeline::exit_code(&summary), EXIT_OK);
}

#[tokio::test]
async fn challenge_run_preserves_partial_counts_and_changes_exit_code() {
    let (jobs, summary) = pipeline::run(
        &registry(),
        &input(),
        &ScriptedFetcher {
            mode: Mode::Challenge,
        },
    )
    .await
    .expect("run completes");
    let row = HarvestRow::from_summary(&summary, &jobs);
    assert_eq!(
        row,
        HarvestRow {
            records: 0,
            skipped: 0,
            emails: 0,
        }
    );
    assert_eq!(summary.attention.len(), 1);
    assert_eq!(pipeline::exit_code(&summary), EXIT_CHALLENGE);
}

#[test]
fn partial_failure_and_usage_codes_stay_distinct() {
    let summary = RunSummary {
        emitted: 0,
        skipped: 0,
        failures: vec!["contract-sample: fetch failed".to_owned()],
        attention: Vec::new(),
        events: Vec::new(),
        run_id: "run-partial".to_owned(),
        cancelled: false,
        reports: Vec::new(),
    };
    assert_eq!(pipeline::exit_code(&summary), EXIT_PARTIAL);
    assert_ne!(pipeline::exit_code(&summary), EXIT_OK);
}

fn stdin_run(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_scrappy"))
        .args(["run", "--stdin-config"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("binary starts");
    child
        .stdin
        .take()
        .expect("stdin pipe")
        .write_all(input.as_bytes())
        .expect("config written");
    child.wait_with_output().expect("binary finishes")
}

#[test]
fn binary_usage_code_matches_run_contract() {
    let output = stdin_run(r#"{"sources":["contract-sample"]}"#);
    assert_eq!(output.status.code(), Some(EXIT_USAGE));
    assert!(!output.stdout.is_empty() || !output.stderr.is_empty());
}
