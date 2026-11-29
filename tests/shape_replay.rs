// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-29

//! Synthetic replay of selector shapes observed on live job pages.
//!
//! Live bodies stay out of the repository. See documentation/scrapers/ for
//! the dated observations these shapes represent.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;

use scrappy::fetching::Response;
use scrappy::parsing::html::HtmlParser;
use scrappy::parsing::{Parser, Record};

fn response(body: &str) -> Response {
    Response::new(
        "https://example.test/jobs",
        200,
        BTreeMap::new(),
        body.as_bytes().to_vec(),
    )
    .expect("bounded response")
}

fn assert_records(records: &[Record], expected: &[(&str, &str, &str)]) {
    assert_eq!(records.len(), expected.len(), "record count differs");
    for (record, (url, title, company)) in records.iter().zip(expected) {
        assert_eq!(&record.url, url, "url differs");
        assert_eq!(&record.title, title, "title differs");
        assert_eq!(&record.company, company, "company differs");
    }
}

#[test]
fn builtin_job_cards_parse_with_manifest_selectors() {
    let body = r#"
        <div id="job-card-1" data-id="job-card">
          <a href="/company/acme" data-id="company-title"><span>Acme</span></a>
          <h2><a href="/job/engineer-1" data-id="job-card-title">Engineer</a></h2>
        </div>
        <div id="job-card-2" data-id="job-card">
          <a href="/company/labs" data-id="company-title"><span>Labs</span></a>
          <h2><a href="/job/data-2" data-id="job-card-title">Data</a></h2>
        </div>
    "#;
    let parser = HtmlParser::new(
        "[data-id=job-card]",
        "[data-id=job-card-title]",
        "[data-id=company-title]",
        "[data-id=job-card-title]",
        "href",
    )
    .expect("valid selectors");
    let records = parser.parse(&response(body)).expect("records parsed");
    assert_records(
        &records,
        &[
            ("/job/engineer-1", "Engineer", "Acme"),
            ("/job/data-2", "Data", "Labs"),
        ],
    );
}

#[test]
fn functionalworks_job_cards_parse_with_manifest_selectors() {
    let body = r#"
        <a class="card" href="/jobs/engineer-1">
          <span class="mono-label text-coral">Acme</span>
          <h3>Engineer</h3>
        </a>
        <a class="card" href="/jobs/data-2">
          <span class="mono-label text-coral">Labs</span>
          <h3>Data</h3>
        </a>
    "#;
    let parser = HtmlParser::new(
        r#"a[href^="/jobs/"]"#,
        "h3",
        ".text-coral",
        r#"a[href^="/jobs/"]"#,
        "href",
    )
    .expect("valid selectors");
    let records = parser.parse(&response(body)).expect("records parsed");
    assert_records(
        &records,
        &[
            ("/jobs/engineer-1", "Engineer", "Acme"),
            ("/jobs/data-2", "Data", "Labs"),
        ],
    );
}

#[test]
fn simplyhired_job_cards_parse_with_link_title_selector() {
    let body = r#"
        <div data-testid="searchSerpJob">
          <h2 data-testid="searchSerpJobTitle"><a href="/job/401">Engineer</a></h2>
          <span data-testid="companyName">Acme</span>
        </div>
        <div data-testid="searchSerpJob">
          <h2 data-testid="searchSerpJobTitle"><a href="/job/402">Data</a></h2>
          <span data-testid="companyName">Labs</span>
        </div>
    "#;
    let parser = HtmlParser::new(
        "[data-testid=searchSerpJob]",
        "[data-testid=searchSerpJobTitle] a",
        "[data-testid=companyName]",
        "a[href]",
        "href",
    )
    .expect("valid selectors");
    let records = parser.parse(&response(body)).expect("records parsed");
    assert_records(
        &records,
        &[
            ("/job/401", "Engineer", "Acme"),
            ("/job/402", "Data", "Labs"),
        ],
    );
}
