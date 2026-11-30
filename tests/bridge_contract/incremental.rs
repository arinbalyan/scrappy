// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

// Rust guideline compliant 2026-10-09

use scrappy::engine::contract::{ProgressEvent, write_event};
use scrappy::output::stream::{JobSink, Stream};

use super::job;

#[test]
fn streamed_jobs_and_events_stay_on_separate_streams() {
    let record = job("jobs@example.test", "https://example.test");
    let mut job_stream = Stream::new(Vec::new());
    job_stream.emit(&record).expect("job line written");
    let job_bytes = job_stream.bytes();
    job_stream.skip(2);

    let mut stderr = Vec::new();
    let progress = ProgressEvent {
        event: "source.progress".to_owned(),
        run_id: "run-1".to_owned(),
        source_id: Some("fixture".to_owned()),
        emitted: 1,
        skipped: 2,
        status: "success".to_owned(),
    };
    write_event(&mut stderr, &progress).expect("progress line written");
    let challenge = b"{\"event\":\"source.attention\",\"source_id\":\"fixture\"}\n";
    stderr.extend_from_slice(challenge);

    let stdout = String::from_utf8(job_bytes).expect("stdout is utf8");
    let stdout_lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(stdout_lines.len(), 1);
    let parsed: serde_json::Value =
        serde_json::from_str(stdout_lines[0]).expect("stdout is a job NDJSON line");
    assert_eq!(parsed["canonical_url"], "https://jobs.test/1");
    assert!(
        parsed.get("event").is_none(),
        "stdout has no progress events"
    );

    let stderr = String::from_utf8(stderr).expect("stderr is utf8");
    for line in stderr.lines() {
        let value: serde_json::Value =
            serde_json::from_str(line).expect("stderr line is a structured event");
        assert!(value.get("event").is_some());
        assert!(value.get("canonical_url").is_none());
    }
}

#[test]
fn run_help_has_no_search_or_per_source_result_flags() {
    let output = super::binary()
        .args(["run", "--help"])
        .output()
        .expect("binary runs");
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("utf8");
    for flag in [
        "--search",
        "--location",
        "--results-wanted",
        "--per-source",
        "--source-results",
        "--log-level",
        "--timeout",
        "--concurrency",
        "--memory",
    ] {
        assert!(!text.contains(flag), "run help exposes {flag}");
    }
}

#[test]
fn empty_stream_emits_no_job_lines() {
    let stream = Stream::new(Vec::new());
    assert_eq!(stream.emitted(), 0);
    let bytes = stream.bytes();
    assert!(bytes.is_empty(), "empty run has no job lines");
}
