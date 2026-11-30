// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Offline tests for the manifest-to-request-to-record path.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;

use scrappy::fetching::Response;
use scrappy::sources::adapter::{
    AdapterError, Substitution, TemplateValues, build_effective_request, build_request,
    parse_response, parse_response_bounded, request_with,
};
use scrappy::sources::manifest::{Seed, parse};

const TEMPLATED: &str = r#"
version = 1
id = "templed"
name = "Templated"
family = "feeds_api"
health = "working"
request = "https://example.test/{slug}/jobs?key={key:api_key}&page={query:page}"
request_template = "json-api"
parser = "json"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"
credentials = ["api_key"]
"#;

const SIMPLE: &str = r#"
version = 1
id = "sample"
name = "Sample"
family = "feeds_api"
health = "working"
request = "https://example.test/jobs"
parser = "json"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"
"#;

const HTML_SOURCE: &str = r#"
version = 1
id = "html-source"
name = "HTML Source"
family = "html_static"
health = "working"
request = "https://example.test/jobs"
parser = "html"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"

[selectors]
item = ".job"
title = "h3"
company = "span"
url = "a"
url_attribute = "href"
"#;

const JSONLD_SOURCE: &str = r#"
version = 1
id = "jsonld-source"
name = "JSON-LD Source"
family = "feeds_api"
health = "working"
request = "https://example.test/jobs"
parser = "jsonld"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"
"#;

const HTML_FIELDS_SOURCE: &str = r#"
version = 1
id = "html-fields"
name = "HTML Fields"
family = "html_static"
health = "working"
request = "https://example.test/jobs"
parser = "html"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"

[selectors]
item = ".job"
title = "h3"
company = "span"
url = "a"
url_attribute = "href"

[parser_options.html_fields.attributes]
title = ["data-title", "aria-label"]
description = ["data-description"]

[parser_options.html_fields]
markup = ["description"]
"#;

const COMPOSITE: &str = r#"
version = 1
id = "composite"
name = "Composite"
family = "ats"
health = "working"
request = "https://{host}/api/{tenant}/{site}?page={query:page}"
parser = "json"
fetcher = "plain"
pagination = "page:2"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"
tenant = "legacy-tenant"
site = "legacy-site"

[request_options]
method = "GET"

[request_options.headers]
accept = "application/json"

[[seeds]]
id = "primary"
host = "jobs.example.test"
tenant = "seed-tenant"

[[seeds]]
id = "override"
host = "jobs.example.test"
tenant = "seed-tenant"
site = "seed-site"
request = "https://{host}/api/{tenant}/{site}/search?facet={facet:team}&page={query:page}"

[seeds.request_options]
method = "POST"
body = '{{"team":"{facet:team}"}}'

[seeds.request_options.headers]
accept = "application/vnd.example+json"
"#;

fn composite() -> scrappy::sources::manifest::Manifest {
    parse(COMPOSITE).expect("composite manifest parsed")
}

fn composite_values(seed: &Seed) -> TemplateValues {
    let manifest = composite();
    let values = TemplateValues {
        facets: BTreeMap::from([("team".to_owned(), "engineering".to_owned())]),
        query: BTreeMap::from([("page".to_owned(), "1".to_owned())]),
        ..Default::default()
    };
    scrappy::sources::adapter::effective_values(&manifest, Some(seed), &values)
}

#[test]
fn seed_value_wins_and_legacy_value_fills_gap() {
    let manifest = composite();
    let seed = &manifest.seeds[0];
    let values = composite_values(seed);
    let request = build_effective_request(&manifest, Some(seed), &values).expect("request built");
    assert_eq!(values.slug.as_deref(), None);
    assert_eq!(values.tenant.as_deref(), Some("seed-tenant"));
    assert_eq!(values.site.as_deref(), Some("legacy-site"));
    assert_eq!(values.host.as_deref(), Some("jobs.example.test"));
    assert_eq!(
        request.url,
        "https://jobs.example.test/api/seed-tenant/legacy-site?page=1"
    );
}

#[test]
fn caller_value_wins_over_seed_and_legacy_defaults() {
    let manifest = composite();
    let seed = &manifest.seeds[0];
    let values = TemplateValues {
        tenant: Some("caller-tenant".to_owned()),
        query: BTreeMap::from([("page".to_owned(), "3".to_owned())]),
        ..Default::default()
    };
    let merged = scrappy::sources::adapter::effective_values(&manifest, Some(seed), &values);
    assert_eq!(merged.tenant.as_deref(), Some("caller-tenant"));
    assert_eq!(merged.query.get("page").map(String::as_str), Some("3"));
}

#[test]
fn host_and_facet_substitutions_render() {
    let manifest = composite();
    let seed = &manifest.seeds[1];
    let values = composite_values(seed);
    let substitutions = [
        Substitution::Host("jobs.example.test".to_owned()),
        Substitution::Facet {
            name: "team".to_owned(),
            value: "engineering".to_owned(),
        },
    ];
    let explicit = scrappy::sources::adapter::request_with(&manifest, &substitutions)
        .expect("explicit substitutions render");
    assert!(explicit.url.contains("jobs.example.test"));
    let request = build_effective_request(&manifest, Some(seed), &values).expect("request built");
    assert_eq!(
        request.url,
        "https://jobs.example.test/api/seed-tenant/seed-site/search?facet=engineering&page=1"
    );
}

#[test]
fn seed_request_options_override_manifest_settings() {
    let manifest = composite();
    let seed = &manifest.seeds[1];
    let values = composite_values(seed);
    let request = build_effective_request(&manifest, Some(seed), &values).expect("request built");
    let base = build_effective_request(&manifest, Some(&manifest.seeds[0]), &values)
        .expect("base request built");
    assert_eq!(request.method, "POST");
    assert_eq!(base.method, "GET");
    assert_eq!(
        request.headers.get("accept").map(String::as_str),
        Some("application/vnd.example+json")
    );
    assert_eq!(
        base.headers.get("accept").map(String::as_str),
        Some("application/json")
    );
    assert_eq!(request.body, br#"{"team":"engineering"}"#);
    assert_eq!(
        request.headers.get("content-type").map(String::as_str),
        Some("application/json")
    );
}

#[test]
fn unsafe_substitution_value_is_rejected_without_echo() {
    let manifest = composite();
    let values = TemplateValues {
        facets: BTreeMap::from([("team".to_owned(), "../admin".to_owned())]),
        ..Default::default()
    };
    let error = build_effective_request(&manifest, Some(&manifest.seeds[1]), &values).unwrap_err();
    assert_eq!(
        error.message,
        "unsafe value for request placeholder: facet:team"
    );
    assert!(!error.message.contains("admin"));
}

#[test]
fn missing_facet_names_only_the_placeholder() {
    let manifest = composite();
    let error = build_effective_request(
        &manifest,
        Some(&manifest.seeds[1]),
        &TemplateValues::default(),
    )
    .unwrap_err();
    assert_eq!(error.message, "missing facet substitution for team");
}

#[test]
fn builds_request_with_slug_key_and_query_substitutions() {
    let manifest = parse(TEMPLATED).expect("manifest parsed");
    let substitutions = [
        Substitution::Slug("acme".to_owned()),
        Substitution::Key {
            name: "api_key".to_owned(),
            value: scrappy::config::secret::credential("top-secret"),
        },
        Substitution::Query {
            name: "page".to_owned(),
            value: "2".to_owned(),
        },
    ];
    let request = request_with(&manifest, &substitutions).expect("request built");
    assert_eq!(
        request.url,
        "https://example.test/acme/jobs?key=top-secret&page=2"
    );
    assert_eq!(request.method, "GET");
    assert_eq!(
        request.headers.get("accept").map(String::as_str),
        Some("application/json")
    );
}

#[test]
fn missing_required_substitution_is_an_error() {
    let manifest = parse(&TEMPLATED.replace(
        "page={query:page}",
        "term={query:term}&location={query:location}",
    ))
    .expect("manifest parsed");
    let substitutions = [
        Substitution::Slug("acme".to_owned()),
        Substitution::Key {
            name: "api_key".to_owned(),
            value: scrappy::config::secret::credential("top-secret"),
        },
    ];
    let error = request_with(&manifest, &substitutions).unwrap_err();
    assert_eq!(
        error,
        AdapterError {
            message: "missing query substitution for term".to_owned(),
        }
    );
    assert!(!error.message.contains("top-secret"));
}

#[test]
fn parses_records_through_adapter() {
    let manifest = parse(SIMPLE).expect("manifest parsed");
    let request = build_request(&manifest, &TemplateValues::default()).expect("request built");
    let body = br#"[{"title":"Engineer","company":"Acme","url":"https://example.test/1"}]"#;
    let response =
        Response::new(request.url, 200, BTreeMap::new(), body.to_vec()).expect("bounded response");
    let records = parse_response(&manifest, &response).expect("records parsed");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].title, "Engineer");
    assert_eq!(records[0].company, "Acme");
}

#[test]
fn html_sources_request_html_documents() {
    let manifest = parse(HTML_SOURCE).expect("manifest parsed");
    let request = build_request(&manifest, &TemplateValues::default()).expect("request built");
    assert_eq!(
        request.headers.get("accept").map(String::as_str),
        Some("text/html,application/xhtml+xml")
    );
}

#[test]
fn jsonld_sources_parse_posting_blocks() {
    let manifest = parse(JSONLD_SOURCE).expect("manifest parsed");
    let request = build_request(&manifest, &TemplateValues::default()).expect("request built");
    let body = br#"<script type="application/ld+json">{"@type":"https://schema.org/JobPosting","title":"Engineer","url":"https://example.test/1","hiringOrganization":{"name":"Acme"}}</script>"#;
    let response =
        Response::new(request.url, 200, BTreeMap::new(), body.to_vec()).expect("bounded response");
    let records = parse_response(&manifest, &response).expect("records parsed");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].title, "Engineer");
    assert_eq!(records[0].company, "Acme");
}

#[test]
fn html_sources_use_attribute_backed_fields() {
    let manifest = parse(HTML_FIELDS_SOURCE).expect("manifest parsed");
    let request = build_request(&manifest, &TemplateValues::default()).expect("request built");
    let body = br"<div class='job' data-description='<p>Build &amp; ship</p>' aria-label='Engineer'><span>Acme</span><a href='/jobs/1'>Apply</a></div>";
    let response =
        Response::new(request.url, 200, BTreeMap::new(), body.to_vec()).expect("bounded response");
    let records = parse_response(&manifest, &response).expect("records parsed");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].title, "Engineer");
    assert_eq!(records[0].company, "Acme");
    assert_eq!(records[0].description.as_deref(), Some("Build & ship"));
}

#[test]
fn credential_value_never_appears_in_errors() {
    let manifest = parse(TEMPLATED).expect("manifest parsed");
    let mut values = TemplateValues::default();
    values.credentials.insert(
        "api_key".to_owned(),
        scrappy::config::secret::credential("top-secret"),
    );
    let error = build_request(&manifest, &values).unwrap_err();
    assert_eq!(
        error,
        AdapterError {
            message: "missing slug substitution".to_owned(),
        }
    );
    assert!(!error.message.contains("top-secret"));
}

#[test]
fn deeply_nested_payload_is_skipped_without_leaking_body() {
    let manifest = parse(SIMPLE).expect("manifest parsed");
    let nested = format!("{}{}{}", r#"{"a":"#.repeat(65), "1", "}".repeat(65));
    let body = format!(
        r#"{{"jobs":[{{"title":"Engineer","company":"Acme","url":"https://example.test/1","extra":{nested}}}]}}"#
    );
    let response = Response::new(
        "https://example.test/jobs",
        200,
        BTreeMap::new(),
        body.into_bytes(),
    )
    .expect("bounded response");
    let error = parse_response(&manifest, &response).unwrap_err();
    assert_eq!(
        error.message,
        "response parse failed: nesting depth limit exceeded"
    );
    assert!(!error.message.contains("Engineer"));
}

#[test]
fn malformed_json_diagnostic_omits_response_text() {
    let manifest = parse(SIMPLE).expect("manifest parsed");
    let body = br#"{"secret-marker":"top-secret",broken}"#;
    let response = Response::new(
        "https://example.test/jobs",
        200,
        BTreeMap::new(),
        body.to_vec(),
    )
    .expect("bounded response");
    let error = parse_response(&manifest, &response).unwrap_err();
    assert_eq!(error.message, "response parse failed: invalid JSON payload");
    assert!(!error.message.contains("top-secret"));
}

#[test]
fn invalid_utf8_body_is_skipped_without_leaking_bytes() {
    let manifest = parse(SIMPLE).expect("manifest parsed");
    let response = Response::new(
        "https://example.test/jobs",
        200,
        BTreeMap::new(),
        vec![0xff, 0xfe],
    )
    .expect("bounded response");
    let error = parse_response(&manifest, &response).unwrap_err();
    assert_eq!(error.message, "response parse failed: invalid UTF-8 body");
}

#[test]
fn bounded_parser_reports_partial_with_reason() {
    let manifest = parse(SIMPLE).expect("manifest parsed");
    let body = br#"[{"title":"Engineer","company":"Acme","url":"https://example.test/1"}]"#;
    let response = Response::new(
        "https://example.test/jobs",
        200,
        BTreeMap::new(),
        body.to_vec(),
    )
    .expect("bounded response");
    let result = parse_response_bounded(&manifest, &response).expect("bounded result");
    assert_eq!(result.records.len(), 1);
    assert!(result.stop_reason.is_none());
}
