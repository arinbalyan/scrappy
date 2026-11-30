// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Offline early-emission test for two scripted sources.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use scrappy::config::query_intent::JobQuery;
use scrappy::engine::pipeline::{self, RunInput};
use scrappy::fetching::{Fetcher, Request, Response};
use scrappy::output::stream::{SharedSink, Stream};
use scrappy::sources::manifest::parse;
use scrappy::sources::registry::Registry;

const FAST_MANIFEST: &str = r#"
version = 1
id = "fast-source"
name = "Fast Source"
family = "feeds_api"
health = "working"
request = "https://example.test/fast"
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

const SLOW_MANIFEST: &str = r#"
version = 1
id = "slow-source"
name = "Slow Source"
family = "feeds_api"
health = "working"
request = "https://example.test/slow"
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

const FAST_BODY: &[u8] = br#"[
  {"title":"Backend Engineer","company":"Acme","url":"https://example.test/1",
   "description":"Remote role. Contact jobs@example.test",
   "job_url_direct":"https://example.test/apply/1"}
]"#;

const SLOW_BODY: &[u8] = br#"[
  {"title":"Backend Engineer","company":"Acme","url":"https://example.test/1",
   "description":"Duplicate with more detail"},
  {"title":"Backend Engineer","company":"Acme","url":"https://example.test/2"},
  {"title":"Graphic Designer","company":"Studio","url":"https://example.test/3"}
]"#;

fn response(request: &Request, body: &[u8]) -> Response {
    Response::new(request.url.clone(), 200, BTreeMap::new(), body.to_vec()).expect("response built")
}

struct ScriptedFetcher {
    release: Arc<AtomicBool>,
    slow_done: Arc<AtomicBool>,
}

impl Fetcher for ScriptedFetcher {
    fn fetch(
        &self,
        request: &Request,
    ) -> impl std::future::Future<Output = Result<Response, String>> + Send {
        let request = request.clone();
        let release = Arc::clone(&self.release);
        let slow_done = Arc::clone(&self.slow_done);
        async move {
            if request.url.contains("/fast") {
                return Ok(response(&request, FAST_BODY));
            }
            while !release.load(Ordering::SeqCst) {
                tokio::task::yield_now().await;
            }
            let result = response(&request, SLOW_BODY);
            slow_done.store(true, Ordering::SeqCst);
            Ok(result)
        }
    }
}

fn registry() -> Registry {
    let mut registry = Registry::new();
    registry.insert(parse(FAST_MANIFEST).expect("fast manifest parses"));
    registry.insert(parse(SLOW_MANIFEST).expect("slow manifest parses"));
    registry
}

#[tokio::test]
async fn fast_source_line_is_observable_before_slow_source_completes() {
    let release = Arc::new(AtomicBool::new(false));
    let slow_done = Arc::new(AtomicBool::new(false));
    let sink: SharedSink = Arc::new(std::sync::Mutex::new(Stream::new(Vec::new())));
    let query = JobQuery {
        terms: vec!["backend engineer".to_owned()],
        ..JobQuery::default()
    };
    let input = RunInput {
        sources: vec!["fast-source".to_owned(), "slow-source".to_owned()],
        fetched_at: "2026-11-30T00:00:00Z".to_owned(),
        query,
        sink: Some(Arc::clone(&sink)),
        ..RunInput::default()
    };
    let fetcher = ScriptedFetcher {
        release: Arc::clone(&release),
        slow_done: Arc::clone(&slow_done),
    };
    let handle = tokio::spawn(async move { pipeline::run(&registry(), &input, &fetcher).await });

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut early = String::new();
    while Instant::now() < deadline {
        early = {
            let guard = sink.lock().expect("sink lock");
            let bytes = guard.bytes();
            String::from_utf8(bytes).expect("sink writes utf8")
        };
        if early.lines().count() >= 1 {
            break;
        }
        tokio::task::yield_now().await;
    }

    assert!(
        !slow_done.load(Ordering::SeqCst),
        "slow source already finished"
    );
    assert_eq!(early.lines().count(), 1, "one early line: {early}");
    let first: serde_json::Value =
        serde_json::from_str(early.lines().next().expect("early line")).expect("complete json");
    assert_eq!(first["source_id"], "fast-source");
    assert_eq!(first["canonical_url"], "https://example.test/1");
    assert_eq!(first["is_remote"], true);
    assert_eq!(first["source_ids"][0], "fast-source");
    assert_eq!(first["emails"][0]["addr"], "jobs@example.test");
    assert_eq!(first["job_url_direct"], "https://example.test/apply/1");
    assert_eq!(first["schema_version"], 2);

    release.store(true, Ordering::SeqCst);
    let (jobs, summary) = handle.await.expect("task joined").expect("run completes");
    assert_eq!(jobs.len(), 2);
    assert_eq!(summary.emitted, 2);
    assert_eq!(summary.skipped, 2);
    assert!(slow_done.load(Ordering::SeqCst));

    let guard = sink.lock().expect("sink lock");
    let bytes = guard.bytes();
    let text = String::from_utf8(bytes).expect("sink writes utf8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "final NDJSON lines: {text}");
    for line in &lines {
        let _: serde_json::Value = serde_json::from_str(line).expect("complete json line");
    }
    assert_eq!(
        lines[0],
        early.lines().next().expect("early line"),
        "emitted line is final"
    );
    let second: serde_json::Value = serde_json::from_str(lines[1]).expect("second json");
    assert_eq!(second["canonical_url"], "https://example.test/2");
    assert_eq!(second["source_ids"][0], "slow-source");
}
