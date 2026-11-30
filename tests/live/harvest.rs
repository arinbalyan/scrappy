// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Opt-in live harvest using the shared audit report type.
//! The report contains counts and domains only, never addresses or bodies.

// Rust guideline compliant 2026-10-09

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use scrappy::config::query_intent;
use scrappy::config::secret::credential;
use scrappy::config::{Config, OneOrMany};
use scrappy::engine::limits::ResultPolicy;
use scrappy::engine::pipeline::{self, RunInput, now_utc};
use scrappy::fetching::plain::PlainFetcher;
use scrappy::metrics::{self, AuditReport};
use scrappy::sources::adapter::TemplateValues;
use scrappy::sources::manifest::{Manifest, parse};
use scrappy::sources::registry::Registry;
use serde::Serialize;
use serde_json::Value;

const DEFAULT_REPORT: &str = "/tmp/scrappy-live-report.json";

/// Non-identifying live timing summary over working sources.
#[derive(Debug, Serialize)]
struct TimingSummary {
    working_samples: usize,
    median_ms: u64,
    p95_ms: u64,
    max_ms: u64,
    fastest: Vec<TimedSource>,
    slowest: Vec<TimedSource>,
}

/// One source latency row.
#[derive(Debug, Serialize)]
struct TimedSource {
    source_id: String,
    elapsed_ms: u64,
}

/// Live report wrapper with the shared allowlisted audit rows.
#[derive(Debug, Serialize)]
struct Report {
    generated_at: String,
    version: u32,
    audit: AuditReport,
    timing: TimingSummary,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn manifests() -> Vec<Manifest> {
    let base = root().join("src/sources/manifests");
    let mut files = Vec::new();
    for family in ["feeds_api", "ats", "html_static", "html_rendered", "keyed"] {
        let dir = base.join(family);
        for entry in fs::read_dir(&dir)
            .expect("manifest family directory")
            .flatten()
        {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "toml") {
                files.push(path);
            }
        }
    }
    files.sort();
    let mut registry = Registry::new();
    for path in files {
        let text = fs::read_to_string(&path).expect("manifest readable");
        registry.insert(parse(&text).expect("manifest parses"));
    }
    registry.iter().cloned().collect()
}

fn substitutions(dir: &Path) -> TemplateValues {
    let mut values = TemplateValues::default();
    let Ok(text) = fs::read_to_string(dir.join("frozen.json")) else {
        return values;
    };
    let Ok(frozen) = serde_json::from_str::<Value>(&text) else {
        return values;
    };
    let Some(object) = frozen.get("substitutions").and_then(Value::as_object) else {
        return values;
    };
    for (name, value) in object {
        let Some(value) = value.as_str() else {
            continue;
        };
        if name == "slug" || name == "seed_slug" {
            continue;
        }
        if let Some(key) = name.strip_prefix("key:") {
            values.credentials.insert(key.to_owned(), credential(value));
        } else if let Some(query) = name.strip_prefix("query:") {
            values.query.insert(query.to_owned(), value.to_owned());
        } else {
            values.query.insert(name.clone(), value.to_owned());
        }
    }
    values
}

fn frozen_slug(dir: &Path, manifest: &Manifest) -> Option<String> {
    let text = fs::read_to_string(dir.join("frozen.json")).ok()?;
    let frozen: Value = serde_json::from_str(&text).ok()?;
    let substitutions = frozen.get("substitutions")?;
    let value = substitutions
        .get("seed_slug")
        .or_else(|| substitutions.get("slug"))?
        .as_str()?;
    if value == "example-co" {
        return None;
    }
    if manifest.id == "ats-oracle" && !value.contains('.') {
        let tenant = value.split('-').next().unwrap_or(value);
        let region = value.rsplit('-').next().unwrap_or("us");
        return Some(format!("{tenant}.fa.{region}.oraclecloud.com"));
    }
    Some(value.to_owned())
}

fn live_slug(manifest: &Manifest) -> Option<String> {
    let name = format!(
        "SCRAPPY_LIVE_SEED_{}",
        manifest.id.to_ascii_uppercase().replace('-', "_")
    );
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn selected_manifests() -> Vec<Manifest> {
    let all = manifests();
    let Some(ids) = live_only_sources() else {
        return all;
    };
    let unknown: Vec<String> = ids
        .iter()
        .filter(|id| !all.iter().any(|manifest| &manifest.id == *id))
        .cloned()
        .collect();
    assert!(unknown.is_empty(), "unknown live source ids: {unknown:?}");
    all.into_iter()
        .filter(|manifest| ids.iter().any(|id| id == &manifest.id))
        .collect()
}

fn live_query() -> scrappy::config::query_intent::JobQuery {
    let raw = std::env::var("SCRAPPY_LIVE_SEARCH").unwrap_or_default();
    let terms = raw
        .split(',')
        .map(str::trim)
        .filter(|term| !term.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let config = Config {
        search: (!terms.is_empty()).then_some(OneOrMany::Many(terms)),
        email_discovery: Some(true),
        ..Config::default()
    };
    query_intent::from_config(&config)
}

fn live_only_sources() -> Option<BTreeSet<String>> {
    let value = std::env::var("SCRAPPY_LIVE_ONLY").ok()?;
    let ids = value
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    (!ids.is_empty()).then_some(ids)
}

fn value_map(selected: &[Manifest]) -> BTreeMap<String, TemplateValues> {
    let mut all_values = BTreeMap::new();
    for manifest in selected {
        let dir = root().join("tests/fixtures").join(&manifest.id);
        let mut values = substitutions(&dir);
        if let Some(slug) = frozen_slug(&dir, manifest).or_else(|| live_slug(manifest)) {
            values.slug = Some(slug);
        }
        all_values.insert(manifest.id.clone(), values);
    }
    all_values
}

fn timing_summary(rows: &[scrappy::metrics::AuditSourceRow]) -> TimingSummary {
    let mut timed: Vec<&scrappy::metrics::AuditSourceRow> = rows
        .iter()
        .filter(|row| row.classification == scrappy::metrics::AuditClass::PublicWorking)
        .collect();
    timed.sort_by_key(|row| row.elapsed_ms);
    let percentile = |percent: usize| -> u64 {
        if timed.is_empty() {
            return 0;
        }
        let index = ((timed.len() * percent).div_ceil(100)).saturating_sub(1);
        timed[index.min(timed.len() - 1)].elapsed_ms
    };
    let mut fastest: Vec<TimedSource> = timed
        .iter()
        .take(10)
        .map(|row| TimedSource {
            source_id: row.source_id.clone(),
            elapsed_ms: row.elapsed_ms,
        })
        .collect();
    fastest.sort_by_key(|row| row.elapsed_ms);
    let mut slowest: Vec<TimedSource> = timed
        .iter()
        .rev()
        .take(10)
        .map(|row| TimedSource {
            source_id: row.source_id.clone(),
            elapsed_ms: row.elapsed_ms,
        })
        .collect();
    slowest.sort_by_key(|row| std::cmp::Reverse(row.elapsed_ms));
    TimingSummary {
        working_samples: timed.len(),
        median_ms: percentile(50),
        p95_ms: percentile(95),
        max_ms: timed.last().map_or(0, |row| row.elapsed_ms),
        fastest,
        slowest,
    }
}

/// Run one live harvest and write a counts-only JSON report.
#[tokio::test]
#[ignore = "requires live network access and egress"]
async fn harvest_live_records_and_contacts() {
    let selected = selected_manifests();
    let query = live_query();
    let mut registry = Registry::new();
    for manifest in &selected {
        registry.insert(manifest.clone());
    }
    let ids: Vec<String> = selected
        .iter()
        .map(|manifest| manifest.id.clone())
        .collect();
    let input = RunInput {
        sources: ids,
        fetched_at: now_utc(),
        config: Config {
            email_discovery: Some(true),
            ..Config::default()
        },
        query,
        values: value_map(&selected),
        policy: ResultPolicy {
            fail_open: true,
            ..ResultPolicy::default()
        },
        ..RunInput::default()
    };
    let fetcher = PlainFetcher::new().with_timeout(Duration::from_secs(15));
    let (jobs, summary) = pipeline::run(&registry, &input, &fetcher)
        .await
        .expect("pipeline completes");
    let audit = metrics::aggregate(&registry, &summary, &jobs, &input.fetched_at);
    let timing = timing_summary(&audit.sources);
    let report = Report {
        generated_at: input.fetched_at,
        version: 3,
        audit,
        timing,
    };
    let path = std::env::var("SCRAPPY_LIVE_REPORT").unwrap_or_else(|_| DEFAULT_REPORT.to_owned());
    let encoded = serde_json::to_string_pretty(&report).expect("report serializes");
    fs::write(&path, format!("{encoded}\n")).expect("report written");
    println!("[harvest] report written to {path}");
    println!(
        "[harvest] totals: {} records across {} sources",
        report.audit.totals.merged_emitted, report.audit.totals.sources
    );
}

#[test]
fn timing_summary_ignores_empty_samples() {
    let rows: Vec<scrappy::metrics::AuditSourceRow> = Vec::new();
    let timing = timing_summary(&rows);
    assert_eq!(timing.working_samples, 0);
    assert_eq!(timing.median_ms, 0);
}
