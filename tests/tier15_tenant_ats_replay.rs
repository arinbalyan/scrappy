// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Offline golden replays for the remaining public and seed-based sources.
//!
//! Frozen responses are parsed through the real manifest adapters. The slug
//! and credential substitutions are checked before parsing. No network or real
//! secret is involved.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use scrappy::config::secret::credential;
use scrappy::fetching::Response;
use scrappy::sources::adapter::{TemplateValues, build_effective_request, parse_response};
use scrappy::sources::manifest::{Family, Health, parse};
use serde_json::Value;

const SOURCES: [(&str, Family, Health, &str); 3] = [
    ("adp", Family::Ats, Health::Blocked, "ats"),
    ("ats-phenom", Family::Ats, Health::Stale, "ats"),
    ("ats-successfactors", Family::Ats, Health::Stale, "ats"),
];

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

fn read_text(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

fn read_json(path: &Path) -> Value {
    let text = read_text(path);
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("cannot parse {}: {error}", path.display()))
}

fn manifest(id: &str, family_dir: &str) -> scrappy::sources::manifest::Manifest {
    let path = root()
        .join("src/sources/manifests")
        .join(family_dir)
        .join(format!("{id}.toml"));
    parse(&read_text(&path)).unwrap_or_else(|error| panic!("{id}: {error}"))
}

fn values(dir: &Path) -> TemplateValues {
    let frozen = read_json(&dir.join("frozen.json"));
    let mut result = TemplateValues::default();
    if let Some(object) = frozen.get("substitutions").and_then(Value::as_object) {
        for (name, value) in object {
            let value = value.as_str().expect("substitution is a string").to_owned();
            if name == "slug" {
                result.slug = Some(value);
            } else if name == "host" {
                result.host = Some(value);
            } else if let Some(facet) = name.strip_prefix("facet:") {
                result.facets.insert(facet.to_owned(), value);
            } else {
                result
                    .credentials
                    .insert(name.to_ascii_uppercase(), credential(value));
            }
        }
    }
    result
}

fn response(url: &str, dir: &Path) -> Response {
    let headers = read_json(&dir.join("headers.json"));
    let status = u16::try_from(
        headers
            .get("status")
            .and_then(Value::as_u64)
            .expect("headers have a status"),
    )
    .expect("status fits in u16");
    let table: BTreeMap<String, String> = headers
        .as_object()
        .expect("headers are an object")
        .iter()
        .filter(|(name, _)| *name != "status")
        .map(|(name, value)| {
            (
                name.clone(),
                value.as_str().expect("header value is a string").to_owned(),
            )
        })
        .collect();
    let body = fs::read(dir.join("response.body")).expect("response body is readable");
    Response::new(url, status, table, body).expect("bounded response")
}

fn canonical(value: &Value) -> Value {
    let mut object = value.as_object().expect("record is an object").clone();
    for key in ["location", "description"] {
        if object.get(key).is_some_and(Value::is_null) {
            object.remove(key);
        }
    }
    Value::Object(object)
}

#[test]
fn remaining_sources_replay_into_golden_records() {
    for (id, family, health, family_dir) in SOURCES {
        let manifest = manifest(id, family_dir);
        assert_eq!(manifest.id, id);
        assert_eq!(manifest.family, family);
        assert_eq!(manifest.health, health);
        assert_eq!(manifest.fixtures, vec![id.to_owned()]);

        let dir = root().join("tests/fixtures").join(id);
        for name in FIXTURE_FILES {
            assert!(dir.join(name).is_file(), "{id} is missing {name}");
        }
        let request = read_json(&dir.join("request.json"));
        let url = request["url"].as_str().expect("request has a url");
        let built = build_effective_request(&manifest, manifest.seeds.first(), &values(&dir))
            .unwrap_or_else(|error| panic!("{id} build failed: {error}"));
        assert_eq!(built.url, url, "{id} adapter URL differs");
        if id == "ats-phenom" {
            let frozen = read_json(&dir.join("frozen.json"));
            let substitutions = frozen
                .get("substitutions")
                .and_then(Value::as_object)
                .expect("frozen substitutions are an object");
            for (name, value) in substitutions {
                let value = value.as_str().expect("substitution is a string");
                let rendered = if name == "host" {
                    built.url.clone()
                } else if name.starts_with("facet:") {
                    String::from_utf8(built.body.clone()).expect("utf8 body")
                } else {
                    continue;
                };
                assert!(
                    rendered.contains(value),
                    "{id} rendered request is missing {name}"
                );
            }
        }
        for (name, value) in request["headers"]
            .as_object()
            .expect("request headers are an object")
        {
            assert_eq!(
                built.headers.get(name).map(String::as_str),
                Some(value.as_str().expect("header value is a string")),
                "{id} header {name} differs"
            );
        }

        let response = response(url, &dir);
        let actual: Vec<Value> = parse_response(&manifest, &response)
            .unwrap_or_else(|error| panic!("{id} replay failed: {error}"))
            .into_iter()
            .map(|record| {
                serde_json::json!({
                    "source_id": manifest.id,
                    "title": record.title,
                    "company": record.company,
                    "url": record.url,
                    "location": record.location,
                    "description": record.description,
                })
            })
            .map(|value| canonical(&value))
            .collect();
        let expected: Vec<Value> = read_text(&dir.join("golden.ndjson"))
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect("golden line is JSON"))
            .map(|value| canonical(&value))
            .collect();
        assert_eq!(actual, expected, "{id} golden mismatch");
    }
}
