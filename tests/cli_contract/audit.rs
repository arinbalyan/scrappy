// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use scrappy::checkpoint::{self, Checkpoint};
use scrappy::cli::{AuditArgs, GlobalArgs};
use scrappy::config::Config;
use scrappy::engine::contract::EXIT_PARTIAL;
use scrappy::fetching::{Fetcher, Request, Response};
use scrappy::sources::adapter::TemplateValues;
use scrappy::sources::manifest::parse;
use scrappy::sources::registry::Registry;

const MANIFEST: &str = r#"
version = 1
id = "audit-sample"
name = "Audit Sample"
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

const LOCAL_MANIFEST: &str = r#"
version = 1
id = "audit-no-network"
name = "Audit No Network"
family = "feeds_api"
health = "working"
request = "http://127.0.0.1/jobs"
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

const TOKEN: &str = "abcdefghijklmnopqrstuvwxyz1234";

struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("scrappy-audit-{label}-{nanos}"));
        fs::create_dir_all(&root).expect("temp dir created");
        Self { root }
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_scrappy"));
        command
            .env("HOME", self.root.join("home"))
            .current_dir(&self.root);
        command
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn stdout(output: &std::process::Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

fn write_custom_source(sandbox: &Sandbox) {
    let dir = sandbox
        .root
        .join("home")
        .join(".config")
        .join("scrappy")
        .join("sources");
    fs::create_dir_all(&dir).expect("custom source dir created");
    fs::write(dir.join("audit-no-network.toml"), LOCAL_MANIFEST).expect("custom manifest written");
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8")
}

/// Fetcher that never opens a socket and reports one bounded failure.
struct FailingFetcher;

impl Fetcher for FailingFetcher {
    fn fetch(
        &self,
        _request: &Request,
    ) -> impl std::future::Future<Output = Result<Response, String>> + Send {
        std::future::ready(Err::<Response, String>(format!(
            "request failed: https://example.test/jobs?token={TOKEN}"
        )))
    }
}

fn registry() -> Registry {
    let mut registry = Registry::new();
    registry.insert(parse(MANIFEST).expect("manifest parses"));
    registry
}

fn scripted_values() -> BTreeMap<String, TemplateValues> {
    let mut values = BTreeMap::new();
    values.insert("audit-sample".to_owned(), TemplateValues::default());
    values
}

fn args() -> AuditArgs {
    AuditArgs {
        global: GlobalArgs {
            no_default_config: true,
            ..GlobalArgs::default()
        },
        source: vec!["audit-sample".to_owned()],
        report: None,
    }
}

#[test]
fn audit_is_documented_in_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_scrappy"))
        .args(["audit", "--help"])
        .output()
        .expect("audit help runs");
    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains("--source"));
    assert!(text.contains("--report"));
    assert!(text.contains("--config"));
    assert!(text.contains("Example:"));
}

#[test]
fn unknown_source_exits_two_with_empty_stdout() {
    let output = Command::new(env!("CARGO_BIN_EXE_scrappy"))
        .args(["audit", "--source", "nope"])
        .output()
        .expect("audit runs");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("unknown source: nope"));
}

#[test]
fn partial_report_is_written_once_to_stdout_and_the_path() {
    let sandbox = Sandbox::new("report");
    let path = sandbox.root.join("report.json");
    let (report, code) = scrappy::cli::health::execute_with_fetcher(
        &args(),
        &registry(),
        &Config {
            ..Config::default()
        },
        scripted_values(),
        &FailingFetcher,
        None,
    )
    .expect("audit completes");
    assert_eq!(code, EXIT_PARTIAL);
    scrappy::cli::health::write_report(&report, Some(&path)).expect("report written");
    let written = fs::read_to_string(&path).expect("report readable");
    let value: serde_json::Value = serde_json::from_str(&written).expect("report is valid JSON");
    assert!(value["sources"].is_array());
    assert!(value["totals"].is_object());
    assert!(value["top_domains"].is_array());
    assert!(!written.contains(TOKEN));
    assert!(!written.contains("progress"));
}

#[test]
fn binary_report_path_is_honored_without_network() {
    let sandbox = Sandbox::new("binary-report");
    write_custom_source(&sandbox);
    let path = sandbox.root.join("report.json");
    let output = sandbox
        .command()
        .args(["audit", "--source", "audit-no-network"])
        .arg("--report")
        .arg(&path)
        .output()
        .expect("audit runs");
    assert_eq!(output.status.code(), Some(3), "stderr: {}", stderr(&output));
    assert_eq!(
        stdout(&output),
        fs::read_to_string(&path).expect("report written")
    );
    assert!(stderr(&output).contains("run.completed"));
    assert!(stdout(&output).find('{').is_some());
}

#[test]
fn binary_audit_leaves_checkpoint_state_unchanged() {
    let sandbox = Sandbox::new("checkpoint");
    write_custom_source(&sandbox);
    let config = Config {
        ..Config::default()
    };
    let path = sandbox.root.join("checkpoint.json");
    let mut saved = Checkpoint::new(checkpoint::fingerprint(&config));
    saved.complete("audit-no-network", 7);
    checkpoint::save(&path, &saved).expect("checkpoint seeded");
    let before = fs::read(&path).expect("checkpoint readable");

    let output = sandbox
        .command()
        .args(["audit", "--source", "audit-no-network"])
        .output()
        .expect("audit runs");
    assert_eq!(output.status.code(), Some(3), "stderr: {}", stderr(&output));
    assert_eq!(fs::read(&path).expect("checkpoint readable"), before);
}

#[test]
fn partial_audit_keeps_a_sanitized_report() {
    let (report, code) = scrappy::cli::health::execute_with_fetcher(
        &args(),
        &registry(),
        &Config::default(),
        scripted_values(),
        &FailingFetcher,
        None,
    )
    .expect("audit completes");
    assert_eq!(code, EXIT_PARTIAL);
    assert_eq!(report.sources.len(), 1);
    assert_eq!(report.sources[0].source_id, "audit-sample");
    let json = scrappy::metrics::render_json(&report).expect("report encodes");
    assert!(!json.contains(TOKEN));
    assert!(!json.contains("Authorization"));
    assert!(!json.contains("Bearer"));
}
