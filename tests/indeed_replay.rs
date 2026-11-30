// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Offline replay for the credentialed search source.
//!
//! The frozen request, body substitution, credential redaction, and golden
//! records are checked without network access or a real credential.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use scrappy::config::query_intent::JobQuery;
use scrappy::config::secret::credential;
use scrappy::fetching::Response;
use scrappy::sources::adapter::{
    TemplateValues, build_effective_request_with_query, parse_response,
};
use scrappy::sources::manifest::parse;
use serde_json::Value;

const SOURCE_ID: &str = "indeed";
const FIXTURE_FILES: [&str; 6] = [
    "request.json",
    "request.template.json",
    "response.body",
    "headers.json",
    "frozen.json",
    "golden.ndjson",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture_dir() -> PathBuf {
    root().join("tests/fixtures").join(SOURCE_ID)
}

fn read_text(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

fn read_json(path: &Path) -> Value {
    let text = read_text(path);
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("cannot parse {}: {error}", path.display()))
}

fn values(frozen: &Value) -> TemplateValues {
    let mut result = TemplateValues::default();
    let substitutions = frozen
        .get("substitutions")
        .and_then(Value::as_object)
        .expect("frozen substitutions are an object");
    for (name, value) in substitutions {
        let value = value.as_str().expect("substitution is a string").to_owned();
        if let Some(key) = name.strip_prefix("json:") {
            result.query.insert(key.to_owned(), value);
        } else {
            result
                .credentials
                .insert(name.to_ascii_uppercase(), credential(value));
        }
    }
    result
}

fn response(url: &str) -> Response {
    let headers = read_json(&fixture_dir().join("headers.json"));
    let status = u16::try_from(
        headers
            .get("status")
            .and_then(Value::as_u64)
            .expect("response headers have a status"),
    )
    .expect("status fits in u16");
    let table: BTreeMap<String, String> = headers
        .as_object()
        .expect("response headers are an object")
        .iter()
        .filter(|(name, _)| *name != "status")
        .map(|(name, value)| {
            (
                name.clone(),
                value.as_str().expect("header value is a string").to_owned(),
            )
        })
        .collect();
    let body = fs::read(fixture_dir().join("response.body")).expect("response body is readable");
    Response::new(url, status, table, body).expect("bounded response")
}

#[test]
fn indeed_fixture_replays_into_golden_records() {
    let text = read_text(&root().join("src/sources/manifests/keyed/indeed.toml"));
    let manifest = parse(&text).expect("manifest parses");
    assert_eq!(manifest.id, SOURCE_ID);
    assert_eq!(manifest.fixtures, vec![SOURCE_ID.to_owned()]);
    assert_eq!(
        manifest.credentials,
        vec!["SCRAPPY_INDEED_API_KEY".to_owned()]
    );

    let dir = fixture_dir();
    for name in FIXTURE_FILES {
        assert!(dir.join(name).is_file(), "missing fixture file {name}");
    }

    let frozen = read_json(&dir.join("frozen.json"));
    let expected = read_json(&dir.join("request.json"));
    let url = expected["url"].as_str().expect("frozen request has a URL");
    let query = JobQuery {
        terms: vec!["software engineer".to_owned()],
        ..JobQuery::default()
    };
    let built = build_effective_request_with_query(&manifest, None, &values(&frozen), &query)
        .expect("request builds");
    assert_eq!(built.method, "POST");
    assert_eq!(built.url, url);
    for (name, value) in expected["headers"]
        .as_object()
        .expect("frozen headers are an object")
    {
        assert_eq!(
            built.headers.get(name).map(String::as_str),
            Some(value.as_str().expect("header value is a string")),
            "header {name} differs"
        );
    }
    let rendered = format!("{built:?}");
    assert!(!rendered.contains("example-api-key"), "credential leaked");
    let body = String::from_utf8(built.body).expect("request body is UTF-8");
    assert_eq!(body, expected["body"].as_str().expect("frozen body"));
    let document: Value = serde_json::from_str(&body).expect("rendered body is JSON");
    assert_eq!(
        document["variables"]["what"],
        Value::String("software engineer".to_owned())
    );

    let actual: Vec<Value> = parse_response(&manifest, &response(url))
        .expect("response parses")
        .into_iter()
        .map(|record| {
            serde_json::json!({
                "source_id": SOURCE_ID,
                "title": record.title,
                "company": record.company,
                "url": record.url,
                "location": record.location,
                "description": record.description,
            })
        })
        .collect();
    let golden: Vec<Value> = read_text(&dir.join("golden.ndjson"))
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("golden line is JSON"))
        .collect();
    assert_eq!(actual, golden);
}
