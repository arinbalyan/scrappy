// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Budgeted reads of untrusted JSON response data.
//!
//! See documentation/006-architecture.md.

// Rust guideline compliant 2026-10-09

use serde_json::{Map, Value};

use super::{ParseError, ParseLimits, Record};
use crate::fetching::Response;

/// Records and a reason when a budget stopped parsing early.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedRecords {
    /// Records accepted before the budget stopped parsing.
    pub records: Vec<Record>,
    /// Sanitized reason for a partial result, or `None` when complete.
    pub stop_reason: Option<ParseError>,
}

impl BoundedRecords {
    /// Build a complete result from accepted records.
    #[must_use]
    pub fn complete(records: Vec<Record>) -> Self {
        Self {
            records,
            stop_reason: None,
        }
    }

    /// Build a partial result with a fixed stop reason.
    #[must_use]
    pub fn partial(records: Vec<Record>, reason: impl Into<String>) -> Self {
        Self {
            records,
            stop_reason: Some(ParseError::new(reason)),
        }
    }
}

/// Reject a response body that exceeds the configured byte budget.
///
/// # Errors
/// Returns a sanitized diagnostic when the body is too large. The body text
/// is never included in the diagnostic.
pub fn check_body(text: &str, limits: ParseLimits) -> Result<(), ParseError> {
    if text.len() > limits.max_item_bytes {
        return Err(ParseError::new("item byte limit exceeded"));
    }
    Ok(())
}

/// Read a response body as text within the configured byte budget.
///
/// # Errors
/// Returns a sanitized diagnostic for an oversized or non-UTF-8 body.
pub fn response_text(response: &Response, limits: ParseLimits) -> Result<String, ParseError> {
    if response.body.len() > limits.max_item_bytes {
        return Err(ParseError::new("item byte limit exceeded"));
    }
    response
        .text()
        .map(str::to_owned)
        .map_err(|_discarded| ParseError::new("invalid UTF-8 body"))
}

/// Decode one JSON document within the configured byte and depth budgets.
///
/// # Errors
/// Returns a sanitized diagnostic for an oversized body, a malformed
/// document, or a value nested deeper than the configured limit. Underlying
/// serializer messages are discarded so response text cannot leak.
pub fn parse_value(text: &str, limits: ParseLimits) -> Result<Value, ParseError> {
    check_body(text, limits)?;
    let value: Value =
        serde_json::from_str(text).map_err(|_discarded| ParseError::new("invalid JSON payload"))?;
    if depth(&value) > limits.max_depth {
        return Err(ParseError::new("nesting depth limit exceeded"));
    }
    Ok(value)
}

/// Select an object array at a dot-separated path or at common feed roots.
#[must_use]
pub fn select_items<'a>(value: &'a Value, path: &[String]) -> Option<&'a [Value]> {
    let mut current = value;
    for segment in path {
        current = match current {
            Value::Object(map) => map.get(segment)?,
            Value::Array(items) => {
                let index = segment.parse::<usize>().ok()?;
                items.get(index)?
            }
            _ => return None,
        };
    }
    match current {
        Value::Array(items) => Some(items.as_slice()),
        Value::Object(object) => object
            .get("jobs")
            .or_else(|| object.get("items"))
            .and_then(Value::as_array)
            .map(Vec::as_slice),
        _ => None,
    }
}

/// Read one envelope object without exposing response text in diagnostics.
#[must_use]
pub fn as_object(value: &Value) -> Option<&Map<String, Value>> {
    value.as_object()
}

/// Collect items under a record cap and report when the cap was reached.
#[must_use]
pub fn collect<'a>(
    items: impl IntoIterator<Item = &'a Value>,
    limits: ParseLimits,
    mut build: impl FnMut(&'a Value) -> Option<Record>,
) -> BoundedRecords {
    let mut records = Vec::new();
    for item in items {
        if records.len() >= limits.max_records {
            return BoundedRecords::partial(records, "record limit reached");
        }
        if let Some(record) = build(item) {
            records.push(limit_record_fields(record, limits));
        }
    }
    BoundedRecords::complete(records)
}

/// Trim each text field to the configured byte budget without splitting UTF-8.
#[must_use]
pub fn limit_record_fields(mut record: Record, limits: ParseLimits) -> Record {
    record.url = truncate(&record.url, limits.max_field_bytes);
    record.source_job_id = record
        .source_job_id
        .map(|v| truncate(&v, limits.max_field_bytes));
    record.title = truncate(&record.title, limits.max_field_bytes);
    record.company = truncate(&record.company, limits.max_field_bytes);
    record.location = record
        .location
        .map(|v| truncate(&v, limits.max_field_bytes));
    record.description = record
        .description
        .map(|v| truncate(&v, limits.max_field_bytes));
    record.date_posted = record
        .date_posted
        .map(|v| truncate(&v, limits.max_field_bytes));
    record.compensation = record
        .compensation
        .map(|v| truncate(&v, limits.max_field_bytes));
    record.salary_currency = record
        .salary_currency
        .map(|v| truncate(&v, limits.max_field_bytes));
    record.salary_period = record
        .salary_period
        .map(|v| truncate(&v, limits.max_field_bytes));
    record.apply_method = record
        .apply_method
        .map(|v| truncate(&v, limits.max_field_bytes));
    record.job_url_direct = record
        .job_url_direct
        .map(|v| truncate(&v, limits.max_field_bytes));
    record.company_url = record
        .company_url
        .map(|v| truncate(&v, limits.max_field_bytes));
    record.industry = record
        .industry
        .map(|v| truncate(&v, limits.max_field_bytes));
    record
}

/// Longest prefix that fits the byte budget and ends on a UTF-8 boundary.
#[must_use]
pub fn truncate(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

fn depth(value: &Value) -> usize {
    match value {
        Value::Array(items) => items
            .iter()
            .map(depth)
            .max()
            .map_or(1, |nested| nested.saturating_add(1)),
        Value::Object(object) => object
            .values()
            .map(depth)
            .max()
            .map_or(1, |nested| nested.saturating_add(1)),
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> ParseLimits {
        ParseLimits {
            max_records: 2,
            max_field_bytes: 4,
            max_item_bytes: 64,
            max_depth: 3,
        }
    }

    fn item(index: usize) -> Value {
        serde_json::json!({
            "url": format!("https://example.test/{index}"),
            "title": "Engineer",
            "company": "Acme",
        })
    }

    #[test]
    fn record_cap_stops_with_reason() {
        let items = [item(1), item(2), item(3)];
        let result = collect(&items, limits(), super::super::json::record_from_value);
        assert_eq!(result.records.len(), 2);
        assert_eq!(
            result.stop_reason,
            Some(ParseError::new("record limit reached"))
        );
    }

    #[test]
    fn collect_reports_all_items_within_cap() {
        let items = [item(1), item(2)];
        let result = collect(&items, limits(), super::super::json::record_from_value);
        assert_eq!(result.records.len(), 2);
        assert_eq!(result.stop_reason, None);
    }

    #[test]
    fn field_bytes_are_truncated_on_utf8_boundary() {
        let record = Record::new("https://example.test/1", "Engineer", "Acme")
            .expect("bounded record")
            .with_description(Some("aé€xyz".to_owned()));
        let bounded = limit_record_fields(record, limits());
        assert_eq!(bounded.description.as_deref(), Some("aé"));
    }

    #[test]
    fn item_byte_cap_rejects_body() {
        let body = "x".repeat(65);
        assert_eq!(
            check_body(&body, limits()),
            Err(ParseError::new("item byte limit exceeded"))
        );
    }

    #[test]
    fn depth_cap_rejects_nested_value() {
        let body = r#"{"a":{"b":{"c":{"d":1}}}}"#;
        assert_eq!(
            parse_value(body, limits()).unwrap_err(),
            ParseError::new("nesting depth limit exceeded")
        );
    }

    #[test]
    fn malformed_json_has_sanitized_diagnostic() {
        let body = r#"{"title":"secret-value",broken}"#;
        let error = parse_value(body, limits()).unwrap_err();
        assert_eq!(error.message, "invalid JSON payload");
        assert!(!error.message.contains("secret-value"));
    }

    #[test]
    fn valid_document_within_budgets_parses() {
        let body = r#"{"a":{"b":1}}"#;
        parse_value(body, limits()).expect("bounded document");
    }

    #[test]
    fn response_text_rejects_oversized_body() {
        let body = crate::fetching::Response::new(
            "https://example.test/jobs",
            200,
            std::collections::BTreeMap::new(),
            vec![b'x'; 65],
        )
        .expect("bounded response");
        let error = response_text(&body, limits()).unwrap_err();
        assert_eq!(error.message, "item byte limit exceeded");
    }

    #[test]
    fn response_text_rejects_invalid_utf8_without_body() {
        let body = crate::fetching::Response::new(
            "https://example.test/jobs",
            200,
            std::collections::BTreeMap::new(),
            vec![0xff, 0xfe],
        )
        .expect("bounded response");
        let error = response_text(&body, limits()).unwrap_err();
        assert_eq!(error.message, "invalid UTF-8 body");
        assert!(!error.message.contains(&char::from(0xff).to_string()));
    }

    #[test]
    fn select_items_reads_envelope_and_feed_roots() {
        let value: Value =
            serde_json::from_str(r#"{"data":{"jobs":[{"id":1}]}}"#).expect("valid JSON");
        let items = select_items(&value, &["data".to_owned()]).expect("nested items");
        assert_eq!(items.len(), 1);
        let value: Value = serde_json::from_str(r#"{"items":[{"id":1}]}"#).expect("valid JSON");
        assert_eq!(select_items(&value, &[]).expect("feed items").len(), 1);
    }
}
