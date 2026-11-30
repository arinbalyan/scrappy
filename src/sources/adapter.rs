// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Manifest-driven request building and response parsing.
//!
//! Adapters turn a validated manifest plus runtime substitutions into a
//! `Request`, then turn a bounded `Response` into normalized records. They
//! never perform network I/O; callers supply the response. Placeholder names
//! and credential names appear in diagnostics, while credential values never
//! do. See documentation/006-architecture.md.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;

use crate::config::query_intent::JobQuery;
use crate::config::secret::Credential;
use crate::fetching::{DEFAULT_TIMEOUT, Request, Response};
use crate::parsing::bounded::{
    BoundedRecords, limit_record_fields, parse_value, response_text, select_items,
};
use crate::parsing::html::HtmlParser;
use crate::parsing::jobvite::JobviteParser;
use crate::parsing::json::{
    ConfigurableJsonParser, EmbeddedJsonParser, JsonParser, record_from_aliases_with_default,
};
use crate::parsing::jsonld::JsonLdParser;
use crate::parsing::rss::{PatternRssParser, RssParser};
use crate::parsing::{ParseError, ParseLimits, Parser};
use crate::sources::manifest::{MAX_SEED_VALUE_LENGTH, Manifest, RequestOptions, Seed};

/// Prefix that marks a body placeholder requiring a JSON string value.
const JSON_STRING_PREFIX: &str = "json:";

/// Runtime value used while expanding a manifest request template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Substitution {
    /// Company slug for a `{slug}` placeholder.
    Slug(String),
    /// Host for a `{host}` placeholder.
    Host(String),
    /// Facet name and value for a `{facet:<name>}` placeholder.
    Facet { name: String, value: String },
    /// Credential name and value for a `{key:<name>}` placeholder.
    Key { name: String, value: Credential },
    /// Query name and value for a `{query:<name>}` placeholder.
    Query { name: String, value: String },
}

/// Runtime inputs that complete a request template.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TemplateValues {
    /// Slug substituted into `{slug}` placeholders.
    pub slug: Option<String>,
    /// Tenant substituted into `{tenant}` placeholders.
    pub tenant: Option<String>,
    /// Career site substituted into `{site}` placeholders.
    pub site: Option<String>,
    /// Host substituted into `{host}` placeholders.
    pub host: Option<String>,
    /// Facet values keyed by placeholder name.
    pub facets: BTreeMap<String, String>,
    /// Credential values keyed by declared credential name.
    pub credentials: BTreeMap<String, Credential>,
    /// Query values keyed by placeholder name.
    pub query: BTreeMap<String, String>,
}

/// Placeholder names that receive normalized query terms.
const TERM_KEYS: &[&str] = &[
    "what",
    "keywords",
    "term",
    "terms",
    "search",
    "search_term",
    "keyword",
    "job_title",
    "q",
];

/// Placeholder names that receive the normalized location.
const LOCATION_KEYS: &[&str] = &["where", "location", "l", "city"];

/// Placeholder names owned by pagination, scope, and limits.
const RESERVED_KEYS: &[&str] = &[
    "page",
    "pageno",
    "pn",
    "offset",
    "limit",
    "pagesize",
    "per_page",
    "results_per_page",
    "count",
    "country",
    "locale_code",
    "cursor",
    "slug",
];

/// Non-semantic placeholder values shared by all sources.
///
/// Caller values win over these defaults; pagination overwrites them later.
/// See documentation/006-architecture.md.
const TECHNICAL_DEFAULTS: &[(&str, &str)] = &[
    ("page", "1"),
    ("pageno", "1"),
    ("pn", "1"),
    ("offset", "0"),
    ("limit", "100"),
    ("pagesize", "50"),
    ("per_page", "50"),
    ("results_per_page", "50"),
    ("count", "50"),
    ("cursor", ""),
];

/// Bind normalized query values into declared request slots.
///
/// Technical slots stay reserved. Caller values and manifest defaults keep
/// precedence. Terms and location use the first matching declared slot.
#[must_use]
pub fn template_values(
    template: &str,
    mut values: TemplateValues,
    query: &JobQuery,
) -> TemplateValues {
    let mut binding_template = String::new();
    for name in json_names(template) {
        binding_template.push_str("{query:");
        binding_template.push_str(name);
        binding_template.push_str("} ");
    }
    binding_template.push_str(template);
    if let Some(name) = first_slot(&binding_template, TERM_KEYS)
        && !values.query.contains_key(name)
        && let Some(term) = query.terms.first()
    {
        values.query.insert(name.to_owned(), term.clone());
    }
    if let Some(name) = first_slot(&binding_template, LOCATION_KEYS)
        && !values.query.contains_key(name)
        && let Some(location) = &query.location
    {
        values.query.insert(name.to_owned(), location.clone());
    }
    values
}

fn first_slot<'a>(template: &str, names: &'a [&'a str]) -> Option<&'a str> {
    names
        .iter()
        .copied()
        .find(|name| template.contains(&format!("{{query:{name}}}")))
}

fn json_names(template: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut offset = 0;
    while let Some(found) = template[offset..].find("{json:") {
        let start = offset + found + "{json:".len();
        let Some(end) = template[start..].find('}') else {
            break;
        };
        names.push(&template[start..start + end]);
        offset = start + end + 1;
    }
    names
}

/// Remove query placeholders owned by technical defaults.
pub fn without_reserved_query(values: &mut TemplateValues) {
    values
        .query
        .retain(|name, _| !RESERVED_KEYS.contains(&name.as_str()));
}

/// Error produced while building a request or parsing a response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterError {
    /// Human-readable diagnostic with no credential values.
    pub message: String,
}

/// Effective request settings for one selected seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveRequest {
    /// Request template after seed override merging.
    pub template: String,
    /// Method, headers, and body after seed override merging.
    pub options: RequestOptions,
}

impl EffectiveRequest {
    /// Build the effective settings for one manifest and seed.
    ///
    /// Seed fields win over legacy defaults and legacy fields fill seed gaps.
    /// A seed request template and seed request options replace their manifest
    /// counterparts for that seed only.
    #[must_use]
    pub fn new(manifest: &Manifest, seed: Option<&Seed>) -> Self {
        let template = seed
            .and_then(|seed| seed.request.as_deref())
            .unwrap_or(&manifest.request);
        let manifest_options = manifest.request_options.clone().unwrap_or_default();
        let seed_options = seed.and_then(|seed| seed.request_options.as_ref());
        let method = seed_options
            .and_then(|options| options.method.as_deref())
            .or(manifest_options.method.as_deref())
            .map(str::to_owned);
        let mut headers = manifest_options.headers;
        if let Some(options) = seed_options {
            for (name, value) in &options.headers {
                headers.insert(name.clone(), value.clone());
            }
        }
        let body = seed_options
            .and_then(|options| options.body.as_deref())
            .or(manifest_options.body.as_deref())
            .map(str::to_owned);
        Self {
            template: template.to_owned(),
            options: RequestOptions {
                method,
                headers,
                body,
            },
        }
    }
}

/// Fill values from a selected seed, then from technical defaults.
///
/// Caller values win so an explicit runtime input keeps its precedence.
#[must_use]
pub fn effective_values(
    manifest: &Manifest,
    seed: Option<&Seed>,
    values: &TemplateValues,
) -> TemplateValues {
    let mut merged = values.clone();
    if merged.slug.is_none() {
        merged.slug = seed
            .and_then(|seed| seed.slug.clone())
            .or_else(|| manifest.slugs.first().cloned());
    }
    if merged.tenant.is_none() {
        merged.tenant = seed
            .and_then(|seed| seed.tenant.clone())
            .or_else(|| manifest.tenant.clone());
    }
    if merged.site.is_none() {
        merged.site = seed
            .and_then(|seed| seed.site.clone())
            .or_else(|| manifest.site.clone());
    }
    if merged.host.is_none() {
        merged.host = seed.and_then(|seed| seed.host.clone());
    }
    for (name, value) in seed.map(|seed| &seed.facets).into_iter().flatten() {
        merged
            .facets
            .entry(name.clone())
            .or_insert_with(|| value.clone());
    }
    for &(name, value) in TECHNICAL_DEFAULTS {
        merged
            .query
            .entry(name.to_owned())
            .or_insert_with(|| value.to_owned());
    }
    merged
}

impl std::fmt::Display for AdapterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AdapterError {}

/// Build a validated request from a manifest and runtime substitutions.
///
/// The manifest `request` field supplies the base URL. When
/// `request_template` is set, placeholders in the base URL are expanded.
/// Placeholders cover slug, tenant, site, host, facets, credentials, and
/// query values. Derived parser headers are applied before manifest and seed
/// header overrides. A missing substitution is an error, and substitution
/// values are never included in diagnostics.
///
/// # Errors
/// Returns `AdapterError` for an unsupported family, a missing substitution,
/// a placeholder with no value, or a request rejected by `Request::get`.
pub fn build_request(
    manifest: &Manifest,
    values: &TemplateValues,
) -> Result<Request, AdapterError> {
    build_effective_request_with_query(manifest, None, values, &JobQuery::default())
}

/// Build a validated request from an effective seed selection.
///
/// Seed values replace legacy defaults and legacy values fill seed gaps. A
/// seed request template or request options replace the manifest settings for
/// that seed only. All other policy checks match `build_request`.
///
/// # Errors
/// Returns `AdapterError` for a missing substitution, an unsafe value, or a
/// request rejected by `Request::with_method`.
pub fn build_effective_request(
    manifest: &Manifest,
    seed: Option<&Seed>,
    values: &TemplateValues,
) -> Result<Request, AdapterError> {
    build_effective_request_with_query(manifest, seed, values, &JobQuery::default())
}

/// Build a validated request using normalized query intent.
///
/// Semantic slots receive terms and location from the query intent. Technical
/// slots and explicit values keep precedence. Other policy checks match
/// `build_effective_request`.
///
/// # Errors
/// Returns `AdapterError` for a missing substitution, an unsafe value, or a
/// request rejected by `Request::with_method`.
pub fn build_effective_request_with_query(
    manifest: &Manifest,
    seed: Option<&Seed>,
    values: &TemplateValues,
    query: &JobQuery,
) -> Result<Request, AdapterError> {
    let effective = EffectiveRequest::new(manifest, seed);
    let mut binding_source = effective.template.clone();
    if let Some(body) = &effective.options.body {
        binding_source.push('\n');
        binding_source.push_str(body);
    }
    let bound = template_values(&binding_source, values.clone(), query);
    let merged = effective_values(manifest, seed, &bound);
    reject_json_placeholder("request URL", &effective.template)?;
    let url = render(&effective.template, &merged)?;
    let method = effective.options.method.as_deref().unwrap_or("GET");
    let mut request = Request::with_method(url, method).map_err(|reason| {
        error(format!(
            "source {} has invalid request URL: {reason}",
            manifest.id
        ))
    })?;
    apply_effective_headers(manifest, &effective, &merged, &mut request)?;
    if let Some(body) = &effective.options.body {
        let rendered = render_body(body, &merged)?;
        request = request
            .with_body(rendered.into_bytes())
            .map_err(|reason| error(format!("cannot add request body: {reason}")))?;
    }
    if !request.headers.contains_key("content-type") && !request.body.is_empty() {
        request = request
            .with_header("content-type", "application/json")
            .map_err(|reason| error(format!("cannot add content-type header: {reason}")))?;
    }
    Ok(request)
}

/// Build a request for an already resolved absolute URL.
///
/// The adapter applies derived parser headers before manifest or seed header
/// overrides so explicit overrides win. The URL itself is supplied by the
/// caller and stays outside substitution.
///
/// # Errors
/// Returns `AdapterError` for an unsafe header value or an invalid header.
pub fn build_request_url(
    manifest: &Manifest,
    seed: Option<&Seed>,
    values: &TemplateValues,
    url: &str,
) -> Result<Request, AdapterError> {
    let mut request = Request::with_method(url, "GET").map_err(|reason| {
        error(format!(
            "source {} has invalid request URL: {reason}",
            manifest.id
        ))
    })?;
    let effective = EffectiveRequest::new(manifest, seed);
    let merged = effective_values(manifest, seed, values);
    apply_effective_headers(manifest, &effective, &merged, &mut request)?;
    request.timeout = DEFAULT_TIMEOUT;
    Ok(request)
}

fn apply_effective_headers(
    manifest: &Manifest,
    effective: &EffectiveRequest,
    values: &TemplateValues,
    request: &mut Request,
) -> Result<(), AdapterError> {
    let accept = match manifest.parser.as_str() {
        "rss" => "application/rss+xml, application/xml",
        "html" => "text/html,application/xhtml+xml",
        _ => "application/json",
    };
    if !request.headers.contains_key("accept") {
        request
            .headers
            .insert("accept".to_owned(), accept.to_owned());
    }
    for (name, template) in &effective.options.headers {
        reject_json_placeholder(name, template)?;
        let value = render(template, values)?;
        *request = request
            .clone()
            .with_header(name, &value)
            .map_err(|reason| error(format!("cannot add {name} header: {reason}")))?;
    }
    Ok(())
}

/// Build a request using explicit substitutions.
///
/// Each substitution is converted into the matching field of
/// `TemplateValues`; values are never copied into diagnostics.
///
/// # Errors
/// Returns `AdapterError` when `build_request` rejects the manifest or URL.
pub fn request_with(
    manifest: &Manifest,
    substitutions: &[Substitution],
) -> Result<Request, AdapterError> {
    let mut values = TemplateValues::default();
    for item in substitutions {
        match item {
            Substitution::Slug(slug) => values.slug = Some(slug.clone()),
            Substitution::Host(host) => values.host = Some(host.clone()),
            Substitution::Facet { name, value } => {
                values.facets.insert(name.clone(), value.clone());
            }
            Substitution::Key { name, value } => {
                values.credentials.insert(name.clone(), value.clone());
            }
            Substitution::Query { name, value } => {
                values.query.insert(name.clone(), value.clone());
            }
        }
    }
    build_request(manifest, &values)
}

/// Parse a bounded response into normalized records using the manifest.
///
/// The manifest selects a `json` or `rss` parser. Parser options are
/// reserved for future parser settings and are not interpreted here. The
/// adapter does not inspect the response URL or status; callers enforce
/// transport policy before passing a response.
///
/// # Errors
/// Returns `AdapterError` for an unsupported parser kind or a parser failure.
pub fn parse_response(
    manifest: &Manifest,
    response: &Response,
) -> Result<Vec<crate::parsing::Record>, AdapterError> {
    Ok(parse_response_bounded(manifest, response)?.records)
}

/// Parse a bounded response and report when a parsing budget stopped early.
///
/// # Errors
/// Returns `AdapterError` for an unsupported parser kind or a parser failure.
#[expect(
    clippy::too_many_lines,
    reason = "parser dispatch mirrors the manifest parser list"
)]
pub fn parse_response_bounded(
    manifest: &Manifest,
    response: &Response,
) -> Result<BoundedRecords, AdapterError> {
    let limits = ParseLimits::default();
    let text = response_text(response, limits).map_err(|reason| adapter_error(&reason.message))?;
    let options = manifest.parser_options.as_ref();
    let result = match manifest.parser.as_str() {
        "json" if options.is_some_and(|o| o.embedded.is_some()) => {
            let opts = options.ok_or_else(|| error("missing parser options".to_owned()))?;
            let embedded = opts
                .embedded
                .as_ref()
                .ok_or_else(|| error("missing embedded options".to_owned()))?;
            let aliases = manifest.field_aliases.as_ref().map(|map| {
                map.iter()
                    .map(|(field, alias)| (field.clone(), alias.names.clone()))
                    .collect()
            });
            EmbeddedJsonParser::with_options(
                embedded.element_id.clone(),
                embedded.variable.clone(),
                embedded.envelope.clone(),
                aliases,
                embedded.resolve_refs,
                embedded.item_type.clone(),
                embedded.url_from.clone(),
                embedded.url_prefix.clone(),
            )
            .map_err(error)?
            .parse(response)
        }
        "json" if options.is_some_and(|o| !o.envelope.is_empty()) => {
            let envelope = &options
                .ok_or_else(|| error("missing parser options".to_owned()))?
                .envelope;
            let value = parse_value(&text, limits).map_err(|reason| error(reason.message))?;
            parse_envelope(manifest, options, &value, envelope, response)
        }
        "json" if manifest.field_aliases.is_some() => {
            let value = parse_value(&text, limits).map_err(|reason| error(reason.message))?;
            let company =
                options.and_then(|options| default_company(&value, &options.default_company_path));
            let items = select_items(&value, &[])
                .ok_or_else(|| error("JSON payload is not an array".to_owned()))?;
            let names: std::collections::BTreeMap<String, Vec<String>> = manifest
                .field_aliases
                .as_ref()
                .ok_or_else(|| error("missing field aliases".to_owned()))?
                .iter()
                .map(|(field, alias)| (field.clone(), alias.names.clone()))
                .collect();
            Ok(items
                .iter()
                .filter_map(|item| {
                    record_from_aliases_with_default(item, Some(&names), company.as_deref())
                })
                .take(limits.max_records)
                .map(|record| limit_record_fields(record, limits))
                .collect())
        }
        "json" => JsonParser.parse(response),
        "jsonld" => {
            let aliases = manifest.field_aliases.as_ref().map(|map| {
                map.iter()
                    .map(|(field, alias)| (field.clone(), alias.names.clone()))
                    .collect()
            });
            JsonLdParser::with_aliases(aliases).parse(response)
        }
        "jobvite" => JobviteParser.parse(response),
        "rss" if options.is_some_and(|o| o.title_separator.is_some()) => {
            let opts = options.ok_or_else(|| error("missing parser options".to_owned()))?;
            let separator = opts.title_separator.as_deref().unwrap_or_default();
            PatternRssParser::with_creator(separator, opts.company_first, opts.creator)
                .map_err(error)?
                .parse(response)
        }
        "rss" => RssParser.parse(response),
        "html" if manifest.selectors.is_some() => {
            let selectors = manifest
                .selectors
                .as_ref()
                .ok_or_else(|| error("missing selectors".to_owned()))?;
            parse_html(selectors, options)?.parse(response)
        }
        other => {
            return Err(error(format!(
                "source {} has unsupported parser kind: {other}",
                manifest.id
            )));
        }
    };
    let mut records = result.map_err(|reason| adapter_error(&reason))?;
    let mut stop_reason = None;
    if records.len() > limits.max_records {
        records.truncate(limits.max_records);
        stop_reason = Some(ParseError::new("record limit reached"));
    }
    for record in &mut records {
        record.resolve_relative_urls(&response.url);
    }
    Ok(BoundedRecords {
        records,
        stop_reason,
    })
}

fn adapter_error(reason: &str) -> AdapterError {
    error(format!("response parse failed: {reason}"))
}

fn parse_html(
    selectors: &crate::sources::manifest::Selectors,
    options: Option<&crate::sources::manifest::ParserOptions>,
) -> Result<HtmlParser, AdapterError> {
    let parser = HtmlParser::new(
        selectors.item.clone().unwrap_or_default(),
        selectors.title.clone().unwrap_or_default(),
        selectors.company.clone().unwrap_or_default(),
        selectors.url.clone().unwrap_or_default(),
        selectors.url_attribute.clone().unwrap_or_default(),
    )
    .map_err(error)?;
    Ok(
        match options.and_then(|options| options.html_fields.as_ref()) {
            Some(fields) => parser.with_fields(
                fields.attributes.clone(),
                fields.markup.iter().cloned().collect(),
            ),
            None => parser,
        },
    )
}

/// Decode a response body as JSON once, with a sanitized diagnostic.
///
/// # Errors
/// Returns `AdapterError` when the body is not valid UTF-8 or JSON.
pub fn parse_json_body(
    response: &crate::fetching::Response,
) -> Result<serde_json::Value, AdapterError> {
    let limits = ParseLimits::default();
    let text = response_text(response, limits).map_err(|reason| adapter_error(&reason.message))?;
    parse_value(&text, limits).map_err(|reason| adapter_error(&reason.message))
}

fn error(message: String) -> AdapterError {
    AdapterError { message }
}

/// Parse a JSON envelope with derived URL and company options.
///
/// # Errors
/// Returns a diagnostic when the parser options or payload are invalid.
fn parse_envelope(
    manifest: &Manifest,
    options: Option<&crate::sources::manifest::ParserOptions>,
    value: &serde_json::Value,
    envelope: &[String],
    response: &Response,
) -> Result<Vec<crate::parsing::Record>, String> {
    let aliases = manifest.field_aliases.as_ref().map(|map| {
        map.iter()
            .map(|(field, alias)| (field.clone(), alias.names.clone()))
            .collect()
    });
    let company = options.and_then(|options| default_company(value, &options.default_company_path));
    ConfigurableJsonParser::with_options(
        envelope,
        aliases,
        company,
        options.and_then(|options| options.url_from.clone()),
        options.and_then(|options| options.url_prefix.clone()),
    )?
    .parse(response)
}

/// Read a lowercase envelope key as a fallback company name.
fn default_company(value: &serde_json::Value, path: &[String]) -> Option<String> {
    let mut current = value;
    for segment in path {
        current = current.get(segment)?;
    }
    current
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Expand placeholders in a body template.
///
/// JSON string placeholders resolve from query values and receive JSON
/// escaping. All other placeholders keep the URL and header safety checks so
/// a body cannot weaken transport validation.
///
/// # Errors
/// Returns `AdapterError` for a malformed or unresolved placeholder or an
/// unsafe substitution value.
///
/// # Panics
/// Panics only if the template contains invalid UTF-8 at a brace boundary.
pub fn render_body(template: &str, values: &TemplateValues) -> Result<String, AdapterError> {
    render_with(template, values, true)
}

/// Expand placeholders in a request template.
///
/// # Errors
/// Returns `AdapterError` for a malformed or unresolved placeholder or an
/// unsafe substitution value.
///
/// # Panics
/// Panics only if the template contains invalid UTF-8 at a brace boundary.
pub fn render(template: &str, values: &TemplateValues) -> Result<String, AdapterError> {
    render_with(template, values, false)
}

fn render_with(
    template: &str,
    values: &TemplateValues,
    allow_json_string: bool,
) -> Result<String, AdapterError> {
    let mut output = String::with_capacity(template.len());
    let bytes = template.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'{' && bytes.get(index + 1) == Some(&b'{') {
            output.push('{');
            index += 2;
            continue;
        }
        if bytes[index] == b'}' && bytes.get(index + 1) == Some(&b'}') {
            output.push('}');
            index += 2;
            continue;
        }
        if bytes[index] != b'{' && bytes[index] != b'}' {
            let ch = template[index..]
                .chars()
                .next()
                .expect("character at byte index");
            output.push(ch);
            index += ch.len_utf8();
            continue;
        }
        if bytes[index] == b'}' {
            return Err(error(
                "unmatched closing brace in request template".to_owned(),
            ));
        }
        let end = template[index + 1..]
            .find('}')
            .ok_or_else(|| error("unterminated request placeholder".to_owned()))?
            + index
            + 1;
        let name = &template[index + 1..end];
        if let Some(key) = name.strip_prefix(JSON_STRING_PREFIX) {
            if !allow_json_string {
                return Err(error(format!(
                    "JSON string placeholder is not allowed here: {key}"
                )));
            }
            let value = values
                .query
                .get(key)
                .ok_or_else(|| error(format!("missing query substitution for {key}")))?;
            let encoded = serde_json::to_string(value).map_err(|reason| {
                error(format!(
                    "cannot encode query substitution for {key}: {reason}"
                ))
            })?;
            output.push_str(&encoded);
            index = end + 1;
            continue;
        }
        let value = if name == "slug" {
            values
                .slug
                .as_deref()
                .ok_or_else(|| error("missing slug substitution".to_owned()))?
        } else if name == "tenant" {
            values
                .tenant
                .as_deref()
                .ok_or_else(|| error("missing tenant substitution".to_owned()))?
        } else if name == "site" {
            values
                .site
                .as_deref()
                .ok_or_else(|| error("missing site substitution".to_owned()))?
        } else if name == "host" {
            values
                .host
                .as_deref()
                .ok_or_else(|| error("missing host substitution".to_owned()))?
        } else if let Some(key) = name.strip_prefix("key:") {
            values
                .credentials
                .get(key)
                .map(Credential::as_str)
                .ok_or_else(|| error(format!("missing credential substitution for {key}")))?
        } else if let Some(query) = name.strip_prefix("query:") {
            values
                .query
                .get(query)
                .map(String::as_str)
                .ok_or_else(|| error(format!("missing query substitution for {query}")))?
        } else if let Some(facet) = name.strip_prefix("facet:") {
            values
                .facets
                .get(facet)
                .map(String::as_str)
                .ok_or_else(|| error(format!("missing facet substitution for {facet}")))?
        } else {
            return Err(error(format!("unknown request placeholder: {name}")));
        };
        check_value(name, value)?;
        output.push_str(value);
        index = end + 1;
    }
    Ok(output)
}

fn check_value(name: &str, value: &str) -> Result<(), AdapterError> {
    let lower = value.to_ascii_lowercase();
    if name == "query:cursor" && value.is_empty() {
        return Ok(());
    }
    let unsafe_value = value.trim() != value
        || value.is_empty()
        || value.len() > MAX_SEED_VALUE_LENGTH
        || value.chars().any(|ch| {
            ch.is_whitespace()
                || matches!(
                    ch,
                    '{' | '}' | '/' | '\\' | '?' | '&' | '@' | ':' | '=' | '#'
                )
        })
        || value.contains("..")
        || lower.contains("scheme:");
    if unsafe_value {
        return Err(error(format!(
            "unsafe value for request placeholder: {name}"
        )));
    }
    Ok(())
}

fn reject_json_placeholder(name: &str, template: &str) -> Result<(), AdapterError> {
    if json_names(template).is_empty() {
        Ok(())
    } else {
        Err(error(format!(
            "JSON string placeholder is not allowed in {name}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::manifest::Family;

    fn html_manifest() -> crate::sources::manifest::Manifest {
        crate::sources::manifest::parse(
            r#"
version = 1
id = "sample"
name = "Sample"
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
title = "span"
company = "b"
url = "a.job"
url_attribute = "href"
"#,
        )
        .expect("manifest parsed")
    }

    fn json_manifest() -> crate::sources::manifest::Manifest {
        crate::sources::manifest::parse(
            r#"
version = 1
id = "sample"
name = "Sample"
family = "feeds_api"
health = "working"
request = "https://example.test/api"
parser = "json"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"

[parser_options]
envelope = ["jobs"]
"#,
        )
        .expect("manifest parsed")
    }

    #[test]
    fn resolves_relative_html_job_url() {
        let body = "<a class='job' href='/jobs/1'><span>Engineer</span><b>Acme</b></a>";
        let response = Response::new(
            "https://example.test/jobs",
            200,
            BTreeMap::new(),
            body.as_bytes().to_vec(),
        )
        .expect("bounded response");
        let records = parse_response(&html_manifest(), &response).expect("records parsed");
        assert_eq!(records[0].url, "https://example.test/jobs/1");
    }

    #[test]
    fn declares_term_slots() {
        assert_eq!(TERM_KEYS.iter().position(|name| *name == "what"), Some(0));
    }

    #[test]
    fn manifest_body_receives_first_query_term() {
        let manifest = crate::sources::manifest::parse(
            r#"
version = 1
id = "sample"
name = "Sample"
family = "feeds_api"
health = "working"
request = "https://example.test/graphql"
parser = "json"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"

[request_options]
method = "POST"
body = "{{\"query\":\"query{{jobSearch(what: $what, limit: 50){{results{{job{{key title}}}}}}}}\",\"variables\":{{\"what\":{json:what}}}}}"
"#,
        )
        .expect("manifest parsed");
        let query = JobQuery {
            terms: vec!["software engineer".to_owned()],
            ..JobQuery::default()
        };
        let request =
            build_effective_request_with_query(&manifest, None, &TemplateValues::default(), &query)
                .expect("request built");
        let body = String::from_utf8(request.body).expect("body is UTF-8");
        let document: serde_json::Value =
            serde_json::from_str(&body).unwrap_or_else(|error| panic!("body is not JSON: {error}"));
        assert_eq!(
            document["variables"]["what"],
            serde_json::Value::String("software engineer".to_owned())
        );
    }

    #[test]
    fn resolves_relative_json_job_url_and_keeps_absolute_url() {
        let body = r#"{"jobs":[{"title":"Engineer","company":"Acme","url":"/jobs/1"},{"title":"Manager","company":"Labs","url":"https://other.test/jobs/2"}]}"#;
        let response = Response::new(
            "https://example.test/api",
            200,
            BTreeMap::new(),
            body.as_bytes().to_vec(),
        )
        .expect("bounded response");
        let records = parse_response(&json_manifest(), &response).expect("records parsed");
        assert_eq!(records[0].url, "https://example.test/jobs/1");
        assert_eq!(records[1].url, "https://other.test/jobs/2");
    }

    #[test]
    fn binds_query_term_to_declared_slot() {
        let template = "https://example.test/search?keywords={query:keywords}";
        let query = JobQuery {
            terms: vec!["software engineer".to_owned()],
            location: Some("Berlin".to_owned()),
            ..JobQuery::default()
        };
        let values = template_values(template, TemplateValues::default(), &query);
        assert_eq!(
            values.query.get("keywords").map(String::as_str),
            Some("software engineer")
        );
        assert!(!values.query.contains_key("location"));
    }

    #[test]
    fn binds_location_to_declared_slot() {
        let template = "https://example.test/search?where={query:where}&term={query:term}";
        let query = JobQuery {
            terms: vec!["ai engineer".to_owned()],
            location: Some("Remote".to_owned()),
            ..JobQuery::default()
        };
        let values = template_values(template, TemplateValues::default(), &query);
        assert_eq!(
            values.query.get("where").map(String::as_str),
            Some("Remote")
        );
        assert_eq!(
            values.query.get("term").map(String::as_str),
            Some("ai engineer")
        );
    }

    #[test]
    fn reserved_slots_are_not_bound() {
        let template = "https://example.test/search?q={query:q}&page={query:page}";
        let query = JobQuery {
            terms: vec!["developer".to_owned()],
            ..JobQuery::default()
        };
        let mut values = template_values(template, TemplateValues::default(), &query);
        values.query.insert("page".to_owned(), "1".to_owned());
        assert_eq!(values.query.get("q").map(String::as_str), Some("developer"));
        assert_eq!(values.query.get("page").map(String::as_str), Some("1"));
    }

    #[test]
    fn source_without_term_slot_is_unchanged() {
        let template = "https://example.test/jobs?page={query:page}";
        let query = JobQuery {
            terms: vec!["engineer".to_owned()],
            ..JobQuery::default()
        };
        let values = template_values(template, TemplateValues::default(), &query);
        assert!(values.query.is_empty());
    }

    #[test]
    fn legacy_resolves_relative_json_job_url_after_binding() {
        let body = r#"{"jobs":[{"title":"Engineer","company":"Acme","url":"/jobs/1"},{"title":"Manager","company":"Labs","url":"https://other.test/jobs/2"}]}"#;
        let response = Response::new(
            "https://example.test/api",
            200,
            BTreeMap::new(),
            body.as_bytes().to_vec(),
        )
        .expect("bounded response");
        let records = parse_response(&json_manifest(), &response).expect("records parsed");
        assert_eq!(records[0].url, "https://example.test/jobs/1");
        assert_eq!(records[1].url, "https://other.test/jobs/2");
    }

    #[test]
    fn substitutes_slug_and_key_without_leaking_value() {
        let manifest = crate::sources::manifest::parse(
            r#"
version = 1
id = "sample"
name = "Sample"
family = "feeds_api"
health = "working"
request = "https://example.test/{slug}/jobs?key={key:api_key}"
parser = "json"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"
"#,
        )
        .expect("manifest parsed");
        let values = TemplateValues {
            slug: Some("acme".to_owned()),
            credentials: BTreeMap::from([(
                "api_key".to_owned(),
                crate::config::secret::credential("secret-value"),
            )]),
            query: BTreeMap::new(),
            ..TemplateValues::default()
        };
        let request = build_request(&manifest, &values).expect("request built");
        assert_eq!(
            request.url,
            "https://example.test/acme/jobs?key=secret-value"
        );
    }

    #[test]
    fn builds_post_request_with_rendered_headers_and_body() {
        let text = [
            "version = 1",
            "id = \"sample\"",
            "name = \"Sample\"",
            "family = \"feeds_api\"",
            "health = \"working\"",
            "request = \"https://example.test/{slug}/jobs\"",
            "parser = \"json\"",
            "fetcher = \"plain\"",
            "pagination = \"none\"",
            "profile = \"none\"",
            "requires_js = false",
            "requests_per_minute = 30",
            "max_concurrency = 2",
            "robots = \"allow\"",
            "attribution = \"Example\"",
            "",
            "[request_options]",
            "method = \"post\"",
            "body = \"query={slug}\"",
            "",
            "[request_options.headers]",
            "x-source = \"{slug}\"",
            "x-key = \"{key:api_key}\"",
        ]
        .join("\n");
        let manifest = crate::sources::manifest::parse(&text).expect("manifest parsed");
        assert_eq!(manifest.family, Family::FeedsApi);
        let values = TemplateValues {
            slug: Some("acme".to_owned()),
            credentials: BTreeMap::from([(
                "api_key".to_owned(),
                crate::config::secret::credential("secret-value"),
            )]),
            query: BTreeMap::new(),
            ..TemplateValues::default()
        };
        let request = build_request(&manifest, &values).expect("request built");
        assert_eq!(request.method, "POST");
        assert_eq!(request.body, b"query=acme");
        assert_eq!(
            request.headers.get("x-source").map(String::as_str),
            Some("acme")
        );
        assert_eq!(
            request.headers.get("content-type").map(String::as_str),
            Some("application/json")
        );
        let missing = TemplateValues {
            slug: Some("acme".to_owned()),
            ..TemplateValues::default()
        };
        let error = build_request(&manifest, &missing).unwrap_err();
        assert!(!error.message.contains("secret-value"));
    }

    #[test]
    fn keeps_escaped_json_braces_in_request_bodies() {
        let manifest = crate::sources::manifest::parse(
            r#"
version = 1
id = "sample"
name = "Sample"
family = "feeds_api"
health = "working"
request = "https://example.test/graphql"
parser = "json"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"

[request_options]
method = "POST"
body = "{{\"query\":\"jobs(page:1)\"}},{slug}"
"#,
        )
        .expect("manifest parsed");
        let request = build_request(
            &manifest,
            &TemplateValues {
                slug: Some("rust".to_owned()),
                ..TemplateValues::default()
            },
        )
        .expect("request built");
        assert_eq!(request.body, br#"{"query":"jobs(page:1)"},rust"#);
    }

    #[test]
    fn rejects_unmatched_closing_brace_in_request_template() {
        let manifest = crate::sources::manifest::parse(
            r#"
version = 1
id = "sample"
name = "Sample"
family = "feeds_api"
health = "working"
request = "https://example.test/graphql"
parser = "json"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"

[request_options]
method = "POST"
body = "bad}body"
"#,
        )
        .expect("manifest parsed");
        let error = build_request(&manifest, &TemplateValues::default()).unwrap_err();
        assert!(error.message.contains("unmatched closing brace"));
    }

    #[test]
    fn body_json_placeholder_escapes_search_phrases() {
        let mut values = TemplateValues::default();
        values
            .query
            .insert("what".to_owned(), "senior \"AI\" engineer\nrust".to_owned());
        let rendered = render_body(r#"{{"what":{json:what}}}"#, &values).expect("body rendered");
        let doc: serde_json::Value = serde_json::from_str(&rendered).expect("body is JSON");
        assert_eq!(doc["what"], "senior \"AI\" engineer\nrust");
    }

    #[test]
    fn json_placeholder_is_rejected_outside_bodies() {
        let values = TemplateValues {
            query: BTreeMap::from([("what".to_owned(), "software engineer".to_owned())]),
            ..TemplateValues::default()
        };
        let error = render("https://example.test/{json:what}", &values).unwrap_err();
        assert!(error.message.contains("not allowed"));
        assert!(!error.message.contains("software engineer"));
        let error = reject_json_placeholder("x-header", "{json:what}").unwrap_err();
        assert!(error.message.contains("x-header"));
        assert!(!error.message.contains("software engineer"));
    }

    #[test]
    fn binds_first_term_to_json_body_slot() {
        let query = JobQuery {
            terms: vec!["software engineer".to_owned(), "ai engineer".to_owned()],
            ..JobQuery::default()
        };
        let values = template_values("{json:what}", TemplateValues::default(), &query);
        assert_eq!(
            values.query.get("what").map(String::as_str),
            Some("software engineer")
        );
    }

    #[test]
    fn url_and_header_values_with_whitespace_are_rejected() {
        let values = TemplateValues {
            query: BTreeMap::from([("term".to_owned(), "software engineer".to_owned())]),
            ..TemplateValues::default()
        };
        let error = render("https://example.test/{query:term}", &values).unwrap_err();
        assert!(error.message.contains("query:term"));
        assert!(!error.message.contains("software engineer"));
    }
}
