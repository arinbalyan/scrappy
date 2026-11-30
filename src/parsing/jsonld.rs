// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! JSON-LD job posting parsers.
//!
//! See documentation/006-architecture.md.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;

use serde_json::Value;

use super::bounded::{BoundedRecords, limit_record_fields, parse_value, response_text};
use super::json::{alias_field, nested, record_from_aliases_with_default};
use super::{ParseLimits, Parser, Record, Workplace, classify_apply_route, normalize_posted_time};
use crate::fetching::Response;

/// Parser for JSON-LD posting blocks embedded in HTML or JSON.
#[derive(Debug, Clone, Default)]
pub struct JsonLdParser {
    aliases: Option<BTreeMap<String, Vec<String>>>,
}

impl JsonLdParser {
    /// Create a JSON-LD parser with no manifest aliases.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a JSON-LD parser with ordered manifest field aliases.
    #[must_use]
    pub fn with_aliases(aliases: Option<BTreeMap<String, Vec<String>>>) -> Self {
        Self { aliases }
    }
}

impl Parser for JsonLdParser {
    fn parse(&self, response: &Response) -> Result<Vec<Record>, String> {
        let limits = ParseLimits::default();
        let text = response_text(response, limits)?;
        let mut records = Vec::new();
        for block in blocks(&text) {
            let Ok(value) = parse_value(&block, ParseLimits::default()) else {
                continue;
            };
            let bounded = collect_bounded(&value, self.aliases.as_ref(), limits);
            records.extend(bounded.records);
            if bounded.stop_reason.is_some() {
                break;
            }
        }
        if records.is_empty() {
            return Err("no JobPosting blocks found".to_owned());
        }
        Ok(records)
    }
}

fn collect_bounded(
    value: &Value,
    aliases: Option<&BTreeMap<String, Vec<String>>>,
    limits: ParseLimits,
) -> BoundedRecords {
    let mut records = Vec::new();
    collect_postings(value, aliases, &mut records, limits);
    if records.len() >= limits.max_records {
        BoundedRecords::partial(records, "record limit reached")
    } else {
        BoundedRecords::complete(records)
    }
}

fn blocks(text: &str) -> Vec<String> {
    let marker = "application/ld+json";
    let mut remaining = text;
    let mut blocks = Vec::new();
    while let Some(index) = remaining.find(marker) {
        let tail = &remaining[index + marker.len()..];
        let Some(start) = tail.find('>') else { break };
        let content = &tail[start + 1..];
        let Some(end) = content.find("</script>") else {
            break;
        };
        let chunk = content[..end].trim();
        if chunk.starts_with('{') || chunk.starts_with('[') {
            blocks.push(chunk.to_owned());
        }
        remaining = &content[end + "</script>".len()..];
    }
    if blocks.is_empty()
        && (text.trim_start().starts_with('{') || text.trim_start().starts_with('['))
    {
        blocks.push(text.trim().to_owned());
    }
    blocks
}

fn collect_postings(
    value: &Value,
    aliases: Option<&BTreeMap<String, Vec<String>>>,
    records: &mut Vec<Record>,
    limits: ParseLimits,
) {
    match value {
        Value::Array(items) => {
            for item in items {
                collect_postings(item, aliases, records, limits);
            }
        }
        Value::Object(object) => {
            let is_job = object.get("@type").is_some_and(is_job_posting);
            if is_job && let Some(record) = posting_record(object, aliases) {
                if records.len() >= limits.max_records {
                    return;
                }
                records.push(limit_record_fields(record, limits));
            }
            for item in object.values() {
                collect_postings(item, aliases, records, limits);
            }
        }
        _ => {}
    }
}

fn is_job_posting(kind: &Value) -> bool {
    match kind {
        Value::String(value) => is_job_posting_name(value),
        Value::Array(items) => items.iter().any(is_job_posting),
        _ => false,
    }
}

fn is_job_posting_name(value: &str) -> bool {
    let name = value.trim();
    name.rsplit('/').next() == Some("JobPosting") || name.rsplit(':').next() == Some("JobPosting")
}

fn posting_record(
    object: &serde_json::Map<String, Value>,
    aliases: Option<&BTreeMap<String, Vec<String>>>,
) -> Option<Record> {
    let source = Value::Object(object.clone());
    let company = text_field(&source, aliases, "company", &["hiringOrganization.name"]);
    let mut value = object.clone();
    value.insert(
        "company".to_owned(),
        Value::String(company.clone().unwrap_or_else(|| "unknown".to_owned())),
    );
    if let Some(location) = text_field(
        &source,
        aliases,
        "location",
        &[
            "jobLocation.address.addressLocality",
            "jobLocation.addressLocality",
            "jobLocation.address",
            "jobLocation.name",
        ],
    ) {
        value.insert("location".to_owned(), Value::String(location));
    }
    if let Some(date) = text_field(&source, aliases, "date_posted", &["datePosted"]) {
        value.insert("date_posted".to_owned(), Value::String(date));
    }
    let direct = text_field(
        &source,
        aliases,
        "job_url_direct",
        &["directApply", "applicationContact.url", "applyUrl"],
    );
    if let Some(direct) = &direct {
        value.insert("job_url_direct".to_owned(), Value::String(direct.clone()));
    }
    let url = text_field(&source, aliases, "url", &["url"]).or_else(|| direct.clone());
    let mut record = record_from_aliases_with_default(&Value::Object(value), aliases, None)?;
    if let Some(url) = url {
        record.url = url;
    }
    let date = text_field(&source, aliases, "date_posted", &["datePosted"])
        .and_then(|raw| normalize_posted_time(&raw).or(Some(raw)));
    let location = record.location.clone();
    let apply_url = direct;
    let company_url = text_field(&source, aliases, "company_url", &["hiringOrganization.url"]);
    let mut salary = salary_fields(&source, aliases);
    let number = |field: &str| -> Option<f64> {
        number_value(
            aliases
                .and_then(|map| map.get(field))
                .and_then(|names| names.iter().find_map(|path| nested(object, path))),
        )
    };
    if let Some(min) = number("salary_min") {
        salary.min = Some(min);
    }
    if let Some(max) = number("salary_max") {
        salary.max = Some(max);
    }
    record.date_posted = date;
    record.location = location;
    record.job_url_direct.clone_from(&apply_url);
    record.company_url = company_url;
    record.compensation = salary.compensation;
    record.salary_min = salary.min;
    record.salary_max = salary.max;
    record.salary_currency = salary.currency;
    record.salary_period = salary.period;
    record.apply_route = Some(classify_apply_route(
        record.apply_method.as_deref(),
        apply_url.as_deref(),
    ));
    if object
        .get("jobLocationType")
        .and_then(Value::as_str)
        .is_some_and(|value| value.eq_ignore_ascii_case("TELECOMMUTE"))
    {
        record.is_remote = Some(true);
        record.workplace = Workplace::Remote;
    }
    Some(record)
}

fn text_field(
    value: &Value,
    aliases: Option<&BTreeMap<String, Vec<String>>>,
    field: &str,
    defaults: &[&str],
) -> Option<String> {
    let object = value.as_object()?;
    aliases
        .and_then(|map| map.get(field))
        .and_then(|names| alias_field(object, names))
        .or_else(|| {
            defaults.iter().find_map(|path| {
                nested(object, path)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned)
            })
        })
}

fn number_value(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

struct Salary {
    compensation: Option<String>,
    min: Option<f64>,
    max: Option<f64>,
    currency: Option<String>,
    period: Option<String>,
}

fn salary_fields(value: &Value, aliases: Option<&BTreeMap<String, Vec<String>>>) -> Salary {
    let object = value.as_object();
    let base = object.and_then(|object| object.get("baseSalary"));
    let text = base.and_then(Value::as_str).map(str::to_owned).or_else(|| {
        aliases
            .and_then(|map| map.get("compensation"))
            .and_then(|names| object.and_then(|object| alias_field(object, names)))
    });
    let amount = |name: &str| -> Option<f64> {
        let found = aliases
            .and_then(|map| map.get(name))
            .and_then(|names| {
                object.and_then(|object| names.iter().find_map(|path| nested(object, path)))
            })
            .or_else(|| base.and_then(|value| value.get(name)))
            .or_else(|| {
                base.and_then(|value| value.get("value"))
                    .and_then(|value| value.get(name))
            });
        number_value(found)
    };
    let currency = aliases
        .and_then(|map| map.get("salary_currency"))
        .and_then(|names| object.and_then(|object| alias_field(object, names)))
        .or_else(|| {
            base.and_then(|value| value.get("currency"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        });
    let period = aliases
        .and_then(|map| map.get("salary_period"))
        .and_then(|names| object.and_then(|object| alias_field(object, names)))
        .or_else(|| {
            base.and_then(|value| value.get("unitText"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .or_else(|| {
            base.and_then(|value| value.get("value"))
                .and_then(|value| value.get("unitText"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        });
    let scalar = number_value(base.and_then(|value| value.get("value")));
    let min = amount("minValue").or(scalar);
    let max = amount("maxValue").or(min);
    Salary {
        compensation: text,
        min,
        max,
        currency,
        period,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(body: &str) -> Response {
        Response::new(
            "https://example.test/jobs",
            200,
            BTreeMap::new(),
            body.as_bytes().to_vec(),
        )
        .expect("bounded response")
    }

    const FULL: &str = r#"{
        "@context": "https://schema.org",
        "@type": "JobPosting",
        "title": "Engineer",
        "url": "https://example.test/1",
        "identifier": "req-1",
        "datePosted": "2026-11-20",
        "description": "Build things",
        "hiringOrganization": {
            "name": "Acme",
            "url": "https://acme.test"
        },
        "jobLocation": {
            "@type": "Place",
            "address": {
                "@type": "PostalAddress",
                "addressLocality": "Berlin"
            }
        },
        "baseSalary": {
            "@type": "MonetaryAmount",
            "currency": "EUR",
            "value": {
                "@type": "QuantitativeValue",
                "minValue": 70000,
                "maxValue": 90000,
                "unitText": "YEAR"
            }
        },
        "directApply": "https://example.test/apply"
    }"#;

    #[test]
    fn maps_full_posting_fields() {
        let body = format!(r#"<script type="application/ld+json">{FULL}</script>"#);
        let records = JsonLdParser::new()
            .parse(&response(&body))
            .expect("records parsed");
        assert_eq!(records.len(), 1);
        let record = &records[0];
        assert_eq!(record.company, "Acme");
        assert_eq!(record.location.as_deref(), Some("Berlin"));
        assert_eq!(record.date_posted.as_deref(), Some("2026-11-20"));
        assert_eq!(record.company_url.as_deref(), Some("https://acme.test"));
        assert_eq!(
            record.job_url_direct.as_deref(),
            Some("https://example.test/apply")
        );
        assert_eq!(record.salary_min, Some(70_000.0));
        assert_eq!(record.salary_max, Some(90_000.0));
        assert_eq!(record.salary_currency.as_deref(), Some("EUR"));
        assert_eq!(record.salary_period.as_deref(), Some("YEAR"));
    }

    #[test]
    fn accepts_type_variants_and_traverses_nested_blocks() {
        let body = r#"<script type="application/ld+json">{"@graph":[
            {"@type":["Thing","https://schema.org/JobPosting"],
             "title":"Engineer","url":"https://example.test/1",
             "hiringOrganization":{"name":"Acme"}},
            {"@type":"ItemList","itemListElement":[
             {"@type":"ListItem","item":{"@type":"JobPosting","title":"Data",
              "url":"https://example.test/2",
              "hiringOrganization":{"name":"Labs"}}}
            ]}
          ]}</script>"#;
        let records = JsonLdParser::new()
            .parse(&response(body))
            .expect("records parsed");
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].title, "Engineer");
        assert_eq!(records[1].company, "Labs");
    }

    #[test]
    fn skips_malformed_block_and_emits_valid_posting() {
        let malformed =
            r#"<script type="application/ld+json">{"@type":"JobPosting",broken}</script>"#;
        let valid = format!(r#"<script type="application/ld+json">{FULL}</script>"#);
        let body = format!("{malformed}{valid}");
        let records = JsonLdParser::new()
            .parse(&response(&body))
            .expect("records parsed");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].title, "Engineer");
    }

    #[test]
    fn aliases_override_inferred_values() {
        let body = FULL.replace("org_needs_replacement", "org_name");
        let body = body.replace(
            "\"hiringOrganization\": {",
            "\"org_name\": \"Override\", \"posted\": \"2026-12-01\", \"hiringOrganization\": {",
        );
        let mut aliases = BTreeMap::new();
        aliases.insert("company".to_owned(), vec!["org_name".to_owned()]);
        aliases.insert("date_posted".to_owned(), vec!["posted".to_owned()]);
        let records = JsonLdParser::with_aliases(Some(aliases))
            .parse(&response(&body))
            .expect("records parsed");
        assert_eq!(records[0].company, "Override");
        assert_eq!(records[0].date_posted.as_deref(), Some("2026-12-01"));
    }

    #[test]
    fn parses_embedded_job_posting() {
        let body = r#"<html><script type="application/ld+json">{"@type":"JobPosting","title":"Engineer","url":"https://example.test/1","hiringOrganization":{"name":"Acme"}}</script></html>"#;
        let records = JsonLdParser::new()
            .parse(&response(body))
            .expect("records parsed");
        assert_eq!(records[0].company, "Acme");
    }
}
