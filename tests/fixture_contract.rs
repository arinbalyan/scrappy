// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-29

//! Offline checks for the six-file fixture contract.
//!
//! Each source directory under `tests/fixtures` stores a frozen request,
//! its template, the response body and headers, substitution values, and the
//! expected normalized output. The remoteok check renders the template with
//! frozen substitutions and compares it to the frozen request.

// Rust guideline compliant 2026-10-09

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

const REQUIRED_FILES: [&str; 6] = [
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

fn fixture_sets() -> Vec<PathBuf> {
    let fixture_root = root().join("tests/fixtures");
    let mut sets: Vec<PathBuf> = fs::read_dir(fixture_root)
        .expect("fixtures directory exists")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    sets.sort();
    sets
}

fn read_json(path: &Path) -> Value {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("cannot parse {}: {error}", path.display()))
}

fn substitutions(frozen: &Value) -> &Map<String, Value> {
    frozen
        .get("substitutions")
        .and_then(Value::as_object)
        .expect("frozen substitutions are an object")
}

fn render(template: &str, values: &Map<String, Value>) -> String {
    let mut rendered = String::with_capacity(template.len());
    let bytes = template.as_bytes();
    let mut index = 0;
    let mut used = std::collections::BTreeSet::new();
    while index < bytes.len() {
        if bytes[index] == b'{' && bytes.get(index + 1) == Some(&b'{') {
            rendered.push('{');
            index += 2;
            continue;
        }
        if bytes[index] == b'}' && bytes.get(index + 1) == Some(&b'}') {
            rendered.push('}');
            index += 2;
            continue;
        }
        if bytes[index] != b'{' {
            let ch = template[index..]
                .chars()
                .next()
                .expect("character at byte index");
            rendered.push(ch);
            index += ch.len_utf8();
            continue;
        }
        let end = template[index + 1..]
            .find('}')
            .unwrap_or_else(|| panic!("unterminated placeholder in {template}"))
            + index
            + 1;
        let name = &template[index + 1..end];
        let value = values
            .get(name)
            .unwrap_or_else(|| panic!("missing substitution {name}"))
            .as_str()
            .expect("substitution is a string");
        used.insert(name.to_owned());
        rendered.push_str(value);
        index = end + 1;
    }
    for name in values.keys() {
        assert!(used.contains(name), "unused substitution {name}");
    }
    rendered
}

fn assert_effective_request(name: &str) {
    let dir = root().join("tests/fixtures").join(name);
    let template = read_json(&dir.join("request.template.json"));
    let frozen = read_json(&dir.join("frozen.json"));
    let request = read_json(&dir.join("request.json"));
    let substitutions = substitutions(&frozen);

    assert!(
        frozen
            .get("fetched_at")
            .and_then(Value::as_str)
            .is_some_and(|timestamp| !timestamp.is_empty()),
        "{name} frozen set has no fetched_at"
    );
    for field in ["method", "url", "headers"] {
        assert!(
            template.get(field).is_some(),
            "{name} template has no {field}"
        );
    }

    let mut expected = template.clone();
    let url = template
        .get("url")
        .and_then(Value::as_str)
        .expect("template has a url");
    expected["url"] = Value::String(render(url, substitutions));
    if let Some(body) = template.get("body").and_then(Value::as_str) {
        let body_values: Map<String, Value> = substitutions
            .iter()
            .filter(|(name, _)| name.starts_with("facet:"))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        expected["body"] = Value::String(render(body, &body_values));
    }
    assert_eq!(
        request, expected,
        "{name} frozen request differs from template"
    );

    let url = request
        .get("url")
        .and_then(Value::as_str)
        .expect("frozen request has a url");
    for value in substitutions.values() {
        let value = value.as_str().expect("substitution is a string");
        assert!(
            !value
                .contains(|ch: char| ch.is_whitespace()
                    || matches!(ch, '{' | '}' | '/' | '?' | '&' | ':')),
            "{name} substitution contains an unsafe value"
        );
        assert!(
            !url.contains(&format!("{{{value}}}")),
            "{name} frozen request has an unresolved placeholder"
        );
    }
}

#[test]
fn every_fixture_set_has_the_six_contract_files() {
    let sets = fixture_sets();
    assert!(!sets.is_empty(), "no fixture sets found");
    for set in sets {
        for name in REQUIRED_FILES {
            let path = set.join(name);
            assert!(path.is_file(), "missing {}", path.display());
        }
    }
}

#[test]
fn remoteok_request_matches_template_and_frozen_substitutions() {
    let dir = root().join("tests/fixtures/remoteok");
    let template = read_json(&dir.join("request.template.json"));
    let frozen = read_json(&dir.join("frozen.json"));
    let request = read_json(&dir.join("request.json"));

    assert!(
        template
            .get("method")
            .and_then(Value::as_str)
            .is_some_and(|method| !method.is_empty()),
        "template has no method"
    );
    assert!(
        template
            .get("headers")
            .and_then(Value::as_object)
            .is_some_and(|headers| !headers.is_empty()),
        "template has no headers"
    );
    let template_url = template
        .get("url")
        .and_then(Value::as_str)
        .expect("template has a url");
    assert!(
        template_url.contains('{'),
        "template url has no placeholder"
    );
    assert!(
        frozen
            .get("fetched_at")
            .and_then(Value::as_str)
            .is_some_and(|timestamp| !timestamp.is_empty()),
        "frozen set has no fetched_at"
    );

    let mut expected = template.clone();
    expected["url"] = Value::String(render(template_url, substitutions(&frozen)));
    assert_eq!(
        request, expected,
        "frozen request differs from rendered template"
    );
}

#[test]
fn composite_seed_request_matches_template_and_frozen_substitutions() {
    assert_effective_request("composite-seed");
}

#[test]
fn seed_override_request_matches_template_and_frozen_substitutions() {
    assert_effective_request("seed-override");
}
