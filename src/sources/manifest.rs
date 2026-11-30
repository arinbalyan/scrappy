// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Versioned source manifest schema.
//!
//! The manifest contract is specified in
//! openspec/specs/source-registry/spec.md.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

/// Current manifest schema version.
pub const MANIFEST_VERSION: u32 = 1;

/// Maximum number of aliases or selector rules accepted in a manifest.
pub const MAX_MAPPING_ENTRIES: usize = 64;

/// Maximum number of seeds accepted in a manifest.
pub const MAX_SEEDS: usize = 64;

/// Maximum length of a seed value or provenance field.
pub const MAX_SEED_VALUE_LENGTH: usize = 256;

/// Absolute ceiling enforced by the engine for one source.
pub const ABSOLUTE_RESULT_CEILING: usize = 1000;

/// Adapter family that controls how a source is loaded and fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Family {
    /// Public JSON or RSS feeds.
    FeedsApi,
    /// Applicant tracking systems with slug-based endpoints.
    Ats,
    /// Static HTML pages parsed without a browser.
    HtmlStatic,
    /// HTML pages that require a browser.
    HtmlRendered,
    /// Sources that require a credential.
    Keyed,
}

/// Health state reported by the source listing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Health {
    /// Source returns records in normal operation.
    Working,
    /// Source needs a credential that may be absent.
    Keyed,
    /// Source is blocked by a challenge or policy.
    Blocked,
    /// Source endpoint is known to be stale.
    Stale,
    /// Source needs a slug seed to run.
    RequiresSlug,
    /// Source needs a browser to render.
    BrowserOnly,
}

/// Reason recorded for a manifest health state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthReason {
    /// Public response confirmed a working route.
    Verified,
    /// Route or field mapping needs repair.
    RouteRepair,
    /// Parser needs an upgrade for this response.
    ParserRepair,
    /// Access needs a credential.
    CredentialOnly,
    /// A challenge blocks unauthenticated access.
    Challenge,
    /// Private tenant or role access is required.
    EnvironmentOnly,
    /// The public endpoint no longer serves jobs.
    Unredeemable,
}

impl HealthReason {
    /// Return the health states compatible with this reason.
    #[must_use]
    pub const fn compatible(self) -> &'static [Health] {
        match self {
            Self::Verified => &[Health::Working, Health::RequiresSlug, Health::BrowserOnly],
            Self::RouteRepair | Self::ParserRepair => &[Health::Stale, Health::RequiresSlug],
            Self::CredentialOnly => &[Health::Keyed, Health::Blocked],
            Self::Challenge => &[Health::Blocked],
            Self::EnvironmentOnly => &[Health::Keyed, Health::Blocked, Health::Stale],
            Self::Unredeemable => &[Health::Blocked, Health::Stale],
        }
    }
}

/// Error produced when a manifest is invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestError {
    /// Human-readable diagnostic.
    pub message: String,
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ManifestError {}

/// Ordered field aliases for one normalized record field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldAliases {
    /// Field names tried in order against a parser payload.
    #[serde(default)]
    pub names: Vec<String>,
}

/// Selector rules used by HTML-style parsers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Selectors {
    /// CSS selector that matches one repeating item.
    #[serde(default)]
    pub item: Option<String>,
    /// CSS selector that matches the title within an item.
    #[serde(default)]
    pub title: Option<String>,
    /// CSS selector that matches the company within an item.
    #[serde(default)]
    pub company: Option<String>,
    /// CSS selector that matches the URL within an item.
    #[serde(default)]
    pub url: Option<String>,
    /// Attribute read from the URL selector.
    #[serde(default)]
    pub url_attribute: Option<String>,
}

/// Attribute-backed mapping for normalized HTML fields.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HtmlFields {
    /// Attributes tried in order per normalized field.
    #[serde(default)]
    pub attributes: BTreeMap<String, Vec<String>>,
    /// Fields whose selected value contains HTML markup.
    #[serde(default)]
    pub markup: Vec<String>,
}

/// Request settings that complete a manifest request template.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestOptions {
    /// HTTP method used for the request.
    #[serde(default)]
    pub method: Option<String>,
    /// Header templates keyed by lower-case header name.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// Request body template with the same placeholders as `request`.
    #[serde(default)]
    pub body: Option<String>,
}

/// One ordered entry in a composite seed set.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seed {
    /// Stable identifier for this seed.
    #[serde(default)]
    pub id: Option<String>,
    /// Slug substituted into the request.
    #[serde(default)]
    pub slug: Option<String>,
    /// Host substituted into the request.
    #[serde(default)]
    pub host: Option<String>,
    /// Tenant substituted into the request.
    #[serde(default)]
    pub tenant: Option<String>,
    /// Career site substituted into the request.
    #[serde(default)]
    pub site: Option<String>,
    /// Facet values substituted into the request.
    #[serde(default)]
    pub facets: BTreeMap<String, String>,
    /// Request template used only for this seed.
    #[serde(default)]
    pub request: Option<String>,
    /// Method, headers, and body used only for this seed.
    #[serde(default)]
    pub request_options: Option<RequestOptions>,
}

/// Reason and evidence for a declared health state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthDetail {
    /// Closed reason compatible with the manifest health.
    pub reason: HealthReason,
    /// Optional evidence path under documentation/.
    #[serde(default)]
    pub evidence: Option<String>,
}

impl Default for HealthDetail {
    fn default() -> Self {
        Self {
            reason: HealthReason::Verified,
            evidence: None,
        }
    }
}

/// Observation metadata for a manifest entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    /// ISO 8601 date of the observation.
    #[serde(default)]
    pub observed: Option<String>,
    /// Method used for the observation.
    #[serde(default)]
    pub method: Option<String>,
    /// Optional evidence path under documentation/.
    #[serde(default)]
    pub evidence: Option<String>,
}

/// Embedded JSON extraction settings for HTML responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddedOptions {
    /// Element id whose script text contains JSON, such as `__NEXT_DATA__`.
    #[serde(default)]
    pub element_id: Option<String>,
    /// Variable name assigned a JSON literal, such as `Stash`.
    #[serde(default)]
    pub variable: Option<String>,
    /// Dot-separated path to the job array inside the JSON blob.
    #[serde(default)]
    pub envelope: Vec<String>,
    /// Apollo typename used to collect normalized job objects.
    #[serde(default)]
    pub item_type: Option<String>,
    /// Resolve Apollo normalized references before field extraction.
    #[serde(default)]
    pub resolve_refs: bool,
    /// JSON field path used to derive canonical job URLs.
    #[serde(default)]
    pub url_from: Option<String>,
    /// URL prefix prepended to a derived job identifier.
    #[serde(default)]
    pub url_prefix: Option<String>,
}

/// Optional parser settings that stay opaque to the manifest schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParserOptions {
    /// Dot-separated path to an array inside a JSON envelope.
    #[serde(default)]
    pub envelope: Vec<String>,
    /// JSON field path used to derive canonical job URLs.
    #[serde(default)]
    pub url_from: Option<String>,
    /// URL prefix prepended to a derived job identifier.
    #[serde(default)]
    pub url_prefix: Option<String>,
    /// Company fallback when an item has no company field.
    #[serde(default)]
    pub default_company_path: Vec<String>,
    /// Separator used to split title text into fields.
    #[serde(default)]
    pub title_separator: Option<String>,
    /// Whether the company precedes the title in a title pattern.
    #[serde(default)]
    pub company_first: bool,
    /// Whether the RSS dc creator field supplies the company.
    #[serde(default)]
    pub creator: bool,
    /// Named parser options such as `atom` or `nested`.
    #[serde(default)]
    pub enabled: Vec<String>,
    /// Embedded JSON extraction settings.
    #[serde(default)]
    pub embedded: Option<EmbeddedOptions>,
    /// Attribute-backed HTML field mapping.
    #[serde(default)]
    pub html_fields: Option<HtmlFields>,
}

/// Declarative description of one source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Schema version for forward compatibility.
    pub version: u32,
    /// Stable lowercase source identifier.
    pub id: String,
    /// Human-readable source name.
    pub name: String,
    /// Adapter family for this source.
    pub family: Family,
    /// Expected health state before live validation.
    pub health: Health,
    /// Request template used by the fetcher.
    pub request: String,
    /// Named request template applied to `request`, if any.
    #[serde(default)]
    pub request_template: Option<String>,
    /// Method, headers, and body template for the request.
    #[serde(default)]
    pub request_options: Option<RequestOptions>,
    /// Parser kind selected for responses.
    pub parser: String,
    /// Ordered aliases for normalized record fields.
    #[serde(default)]
    pub field_aliases: Option<BTreeMap<String, FieldAliases>>,
    /// CSS selectors for HTML-style parsers.
    #[serde(default)]
    pub selectors: Option<Selectors>,
    /// Extra parser settings carried by the manifest.
    #[serde(default)]
    pub parser_options: Option<ParserOptions>,
    /// Fetcher kind selected for requests.
    pub fetcher: String,
    /// Pagination strategy, or `none`.
    pub pagination: String,
    /// Emulation profile name, or `none`.
    pub profile: String,
    /// Whether the source needs a rendered page.
    pub requires_js: bool,
    /// Requests per minute allowed for this source.
    pub requests_per_minute: usize,
    /// Maximum concurrent requests for this source.
    pub max_concurrency: usize,
    /// Robots policy decision.
    pub robots: String,
    /// Attribution text for the source.
    pub attribution: String,
    /// Credential names required by this source, if any.
    #[serde(default)]
    pub credentials: Vec<String>,
    /// Slug seeds for slug-dependent sources.
    #[serde(default)]
    pub slugs: Vec<String>,
    /// Tenant identifier for composite seeds.
    #[serde(default)]
    pub tenant: Option<String>,
    /// Career-site identifier for composite seeds.
    #[serde(default)]
    pub site: Option<String>,
    /// JSON path carrying the next cursor value.
    #[serde(default)]
    pub cursor_path: Option<String>,
    /// Item URL template for bounded fanout.
    #[serde(default)]
    pub fanout_item: Option<String>,
    /// Maximum requests per source run.
    #[serde(default)]
    pub request_budget: Option<usize>,
    /// Maximum emitted records for one source run.
    #[serde(default)]
    pub result_ceiling: Option<usize>,
    /// Whether POST requests may be retried.
    #[serde(default)]
    pub retry_post: bool,
    /// Fixture identifiers used by offline tests.
    #[serde(default)]
    pub fixtures: Vec<String>,
    /// Ordered composite seed entries.
    #[serde(default)]
    pub seeds: Vec<Seed>,
    /// Reason and evidence for the declared health.
    #[serde(default)]
    pub health_detail: Option<HealthDetail>,
    /// Observation metadata for this manifest.
    #[serde(default)]
    pub provenance: Option<Provenance>,
}

impl Default for Manifest {
    fn default() -> Self {
        Self {
            version: MANIFEST_VERSION,
            id: String::new(),
            name: String::new(),
            family: Family::FeedsApi,
            health: Health::Working,
            request: String::new(),
            request_template: None,
            request_options: None,
            parser: String::new(),
            field_aliases: None,
            selectors: None,
            parser_options: None,
            fetcher: String::new(),
            pagination: String::new(),
            profile: String::new(),
            requires_js: false,
            requests_per_minute: 1,
            max_concurrency: 1,
            robots: String::new(),
            attribution: String::new(),
            credentials: Vec::new(),
            slugs: Vec::new(),
            tenant: None,
            site: None,
            cursor_path: None,
            fanout_item: None,
            request_budget: None,
            result_ceiling: None,
            retry_post: false,
            fixtures: Vec::new(),
            seeds: Vec::new(),
            health_detail: None,
            provenance: None,
        }
    }
}

/// Parse and validate one manifest document.
///
/// # Errors
/// Returns `ManifestError` for an unsupported version, a malformed document,
/// an invalid identifier, a missing required field, or a legacy query table.
pub fn parse(text: &str) -> Result<Manifest, ManifestError> {
    if let Some(error) = legacy_query_defaults(text) {
        return Err(error);
    }
    let manifest: Manifest = toml::from_str(text).map_err(|error| ManifestError {
        message: format!("cannot parse manifest: {error}"),
    })?;
    validate(&manifest)?;
    Ok(manifest)
}

fn legacy_query_defaults(text: &str) -> Option<ManifestError> {
    const QUERY_KEYS: &[&str] = &[
        "keywords",
        "term",
        "terms",
        "search",
        "search_term",
        "keyword",
        "job_title",
        "q",
        "where",
        "location",
        "l",
        "city",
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
    ];
    let mut in_query_defaults = false;
    let mut keys = Vec::new();
    let mut id = "";
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_query_defaults = line == "[query_defaults]";
        } else if let Some((name, value)) = line.split_once('=') {
            let name = name.trim();
            if name == "id" && !in_query_defaults {
                id = value.trim().trim_matches('"');
            } else if !keys.contains(&name) && (in_query_defaults || QUERY_KEYS.contains(&name)) {
                keys.push(name);
            }
        }
    }
    (!keys.is_empty()).then(|| ManifestError {
        message: format!(
            "manifest {id} has legacy [query_defaults] keys: {}",
            keys.join(", ")
        ),
    })
}

/// Validate a manifest after deserialization.
///
/// # Errors
/// Returns `ManifestError` for an unsupported version, an invalid identifier,
/// an empty required value, or an invalid limit.
#[expect(
    clippy::too_many_lines,
    reason = "manifest validation reads as one checklist"
)]
pub fn validate(manifest: &Manifest) -> Result<(), ManifestError> {
    if manifest.version != MANIFEST_VERSION {
        return Err(ManifestError {
            message: format!(
                "unsupported manifest version {}; expected {MANIFEST_VERSION}",
                manifest.version
            ),
        });
    }
    if manifest.id.is_empty()
        || !manifest
            .id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(ManifestError {
            message: "manifest id must use lowercase letters, digits, or hyphens".to_owned(),
        });
    }
    for (field, value) in [
        ("name", &manifest.name),
        ("request", &manifest.request),
        ("parser", &manifest.parser),
        ("fetcher", &manifest.fetcher),
        ("pagination", &manifest.pagination),
        ("profile", &manifest.profile),
        ("robots", &manifest.robots),
        ("attribution", &manifest.attribution),
    ] {
        if value.trim().is_empty() {
            return Err(ManifestError {
                message: format!("manifest {field} must not be empty"),
            });
        }
    }
    if manifest.requests_per_minute == 0 || manifest.max_concurrency == 0 {
        return Err(ManifestError {
            message: format!(
                "manifest {} has invalid rate or concurrency limits",
                manifest.id
            ),
        });
    }
    if manifest.request_budget == Some(0) {
        return Err(ManifestError {
            message: format!("manifest {} has a zero request budget", manifest.id),
        });
    }
    if manifest.result_ceiling == Some(0) {
        return Err(ManifestError {
            message: format!(
                "manifest {} has an invalid result_ceiling; it must be positive",
                manifest.id
            ),
        });
    }
    let pagination = manifest.pagination.trim().to_ascii_lowercase();
    if (pagination.starts_with("page:") || pagination.starts_with("offset:"))
        && crate::engine::pagination::parse(&pagination)
            == crate::engine::pagination::Strategy::None
    {
        return Err(ManifestError {
            message: format!("manifest {} has malformed pagination", manifest.id),
        });
    }
    if pagination.starts_with("cursor:url:")
        && crate::engine::pagination::parse(&pagination)
            == crate::engine::pagination::Strategy::None
    {
        return Err(ManifestError {
            message: format!(
                "manifest {} has malformed cursor url pagination",
                manifest.id
            ),
        });
    }
    if manifest.health == Health::Keyed && manifest.credentials.is_empty() {
        return Err(ManifestError {
            message: format!(
                "manifest {} is keyed but declares no credentials",
                manifest.id
            ),
        });
    }
    if let Some(options) = &manifest.request_options {
        if options
            .method
            .as_ref()
            .is_some_and(|method| !matches!(method.to_ascii_uppercase().as_str(), "GET" | "POST"))
        {
            return Err(ManifestError {
                message: format!("manifest {} has an unsupported request method", manifest.id),
            });
        }
        if options
            .headers
            .keys()
            .any(|name| name.is_empty() || name != &name.to_ascii_lowercase())
        {
            return Err(ManifestError {
                message: format!("manifest {} has an invalid header name", manifest.id),
            });
        }
    }
    if manifest.health == Health::RequiresSlug && manifest.slugs.is_empty() {
        return Err(ManifestError {
            message: format!("manifest {} requires slugs but declares none", manifest.id),
        });
    }
    if let Some(name) = &manifest.request_template
        && (name.trim().is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'))
    {
        return Err(ManifestError {
            message: format!(
                "manifest {} has an invalid request template name",
                manifest.id
            ),
        });
    }
    validate_metadata(manifest)?;
    validate_adapter_fields(manifest)
}

fn validate_metadata(manifest: &Manifest) -> Result<(), ManifestError> {
    if manifest.seeds.len() > MAX_SEEDS {
        return Err(ManifestError {
            message: format!("manifest {} has too many seeds", manifest.id),
        });
    }
    for (index, seed) in manifest.seeds.iter().enumerate() {
        validate_seed(manifest, seed, index)?;
    }
    if let Some(detail) = &manifest.health_detail {
        if !detail.reason.compatible().contains(&manifest.health) {
            return Err(ManifestError {
                message: format!(
                    "manifest {} has health_detail incompatible with its health",
                    manifest.id
                ),
            });
        }
        if let Some(evidence) = &detail.evidence {
            validate_evidence(manifest, "health_detail", evidence)?;
        }
    }
    if let Some(provenance) = &manifest.provenance {
        for (field, value) in [
            ("observed", &provenance.observed),
            ("method", &provenance.method),
        ] {
            if let Some(value) = value
                && (value.trim().is_empty() || value.len() > MAX_SEED_VALUE_LENGTH)
            {
                return Err(ManifestError {
                    message: format!("manifest {} has an invalid provenance {field}", manifest.id),
                });
            }
        }
        if let Some(evidence) = &provenance.evidence {
            validate_evidence(manifest, "provenance", evidence)?;
        }
    }
    Ok(())
}

fn validate_seed(manifest: &Manifest, seed: &Seed, index: usize) -> Result<(), ManifestError> {
    let label = format!("seed {index}");
    let fields = [
        ("id", &seed.id),
        ("slug", &seed.slug),
        ("host", &seed.host),
        ("tenant", &seed.tenant),
        ("site", &seed.site),
    ];
    for (name, value) in fields {
        if let Some(value) = value {
            validate_seed_value(manifest, &label, name, value)?;
        }
    }
    for (name, value) in &seed.facets {
        if name.trim().is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        {
            return Err(ManifestError {
                message: format!("manifest {} has an invalid {label} facet name", manifest.id),
            });
        }
        validate_seed_value(manifest, &label, "facet", value)?;
    }
    if seed.id.is_none()
        && seed.slug.is_none()
        && seed.host.is_none()
        && seed.tenant.is_none()
        && seed.site.is_none()
        && seed.facets.is_empty()
        && seed.request.is_none()
        && seed.request_options.is_none()
    {
        return Err(ManifestError {
            message: format!("manifest {} has an empty {label}", manifest.id),
        });
    }
    if let Some(request) = &seed.request
        && (request.trim().is_empty() || request.len() > MAX_SEED_VALUE_LENGTH)
    {
        return Err(ManifestError {
            message: format!("manifest {} has an invalid {label} request", manifest.id),
        });
    }
    if let Some(options) = &seed.request_options {
        for (name, value) in &options.headers {
            if name.is_empty() || name != &name.to_ascii_lowercase() {
                return Err(ManifestError {
                    message: format!(
                        "manifest {} has an invalid {label} header name",
                        manifest.id
                    ),
                });
            }
            if value.trim().is_empty() || value.len() > MAX_SEED_VALUE_LENGTH {
                return Err(ManifestError {
                    message: format!("manifest {} has an invalid {label} header", manifest.id),
                });
            }
        }
        if let Some(body) = &options.body
            && (body.trim().is_empty() || body.len() > MAX_SEED_VALUE_LENGTH)
        {
            return Err(ManifestError {
                message: format!("manifest {} has an invalid {label} body", manifest.id),
            });
        }
        if let Some(method) = &options.method
            && !matches!(method.to_ascii_uppercase().as_str(), "GET" | "POST")
        {
            return Err(ManifestError {
                message: format!("manifest {} has an invalid {label} method", manifest.id),
            });
        }
    }
    Ok(())
}

fn validate_seed_value(
    manifest: &Manifest,
    label: &str,
    field: &str,
    value: &str,
) -> Result<(), ManifestError> {
    if value.trim().is_empty()
        || value.len() > MAX_SEED_VALUE_LENGTH
        || value.bytes().any(|byte| {
            byte.is_ascii_whitespace()
                || matches!(
                    byte,
                    b'{' | b'}' | b'/' | b'\\' | b'?' | b'&' | b'@' | b':' | b'=' | b'#'
                )
        })
        || value.contains("..")
        || value.to_ascii_lowercase().contains("scheme:")
    {
        return Err(ManifestError {
            message: format!("manifest {} has an unsafe {label} {field}", manifest.id),
        });
    }
    Ok(())
}

fn validate_evidence(
    manifest: &Manifest,
    field: &str,
    evidence: &str,
) -> Result<(), ManifestError> {
    let path = std::path::Path::new(evidence);
    let relative = path.strip_prefix("documentation/").ok();
    if relative.is_none_or(|path| path.as_os_str().is_empty())
        || path.components().any(|part| {
            matches!(
                part,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        })
        || evidence.len() > MAX_SEED_VALUE_LENGTH
    {
        return Err(ManifestError {
            message: format!(
                "manifest {} has an unsafe {field} evidence path",
                manifest.id
            ),
        });
    }
    let root = std::env::var_os("CARGO_MANIFEST_DIR").map_or_default(std::path::PathBuf::from);
    if !root.as_os_str().is_empty() && !root.join(evidence).is_file() {
        return Err(ManifestError {
            message: format!(
                "manifest {} names a missing {field} evidence path",
                manifest.id
            ),
        });
    }
    Ok(())
}

fn validate_adapter_fields(manifest: &Manifest) -> Result<(), ManifestError> {
    if let Some(aliases) = &manifest.field_aliases {
        validate_aliases(manifest, aliases)?;
    }
    if let Some(selectors) = &manifest.selectors {
        for (name, value) in [
            ("item", &selectors.item),
            ("title", &selectors.title),
            ("company", &selectors.company),
            ("url", &selectors.url),
            ("url_attribute", &selectors.url_attribute),
        ] {
            if value.as_ref().is_some_and(|value| value.trim().is_empty()) {
                return Err(ManifestError {
                    message: format!("manifest {} has an empty {name} selector", manifest.id),
                });
            }
        }
    }
    if let Some(options) = &manifest.parser_options {
        validate_parser_options(manifest, options)?;
    }
    Ok(())
}

fn validate_aliases(
    manifest: &Manifest,
    aliases: &BTreeMap<String, FieldAliases>,
) -> Result<(), ManifestError> {
    if aliases.len() > MAX_MAPPING_ENTRIES {
        return Err(ManifestError {
            message: format!("manifest {} has too many field alias entries", manifest.id),
        });
    }
    for (field, alias) in aliases {
        let valid_field = field
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_');
        if field.trim().is_empty() || !valid_field {
            return Err(ManifestError {
                message: format!("manifest {} has an invalid alias field", manifest.id),
            });
        }
        if alias.names.is_empty() || alias.names.len() > MAX_MAPPING_ENTRIES {
            return Err(ManifestError {
                message: format!(
                    "manifest {} has an invalid alias count for {field}",
                    manifest.id
                ),
            });
        }
        if alias.names.iter().any(|name| name.trim().is_empty()) {
            return Err(ManifestError {
                message: format!("manifest {} has an empty alias for {field}", manifest.id),
            });
        }
    }
    Ok(())
}

fn validate_parser_options(
    manifest: &Manifest,
    options: &ParserOptions,
) -> Result<(), ManifestError> {
    if options.enabled.len() > MAX_MAPPING_ENTRIES
        || options.enabled.iter().any(|name| name.trim().is_empty())
    {
        return Err(ManifestError {
            message: format!("manifest {} has invalid parser options", manifest.id),
        });
    }
    if options
        .envelope
        .iter()
        .chain(options.default_company_path.iter())
        .any(|segment| segment.trim().is_empty())
    {
        return Err(ManifestError {
            message: format!("manifest {} has an empty path segment", manifest.id),
        });
    }
    if options.creator && options.title_separator.is_none() {
        return Err(ManifestError {
            message: format!(
                "manifest {} uses creator without a title separator",
                manifest.id
            ),
        });
    }
    if options
        .title_separator
        .as_ref()
        .is_some_and(|separator| separator.trim().is_empty())
    {
        return Err(ManifestError {
            message: format!("manifest {} has an empty title separator", manifest.id),
        });
    }
    if let Some(embedded) = &options.embedded
        && (embedded.element_id.is_none() && embedded.variable.is_none()
            || embedded
                .envelope
                .iter()
                .any(|segment| segment.trim().is_empty()))
    {
        return Err(ManifestError {
            message: format!("manifest {} has invalid embedded JSON options", manifest.id),
        });
    }
    if let Some(fields) = &options.html_fields {
        validate_html_fields(manifest, fields)?;
    }
    Ok(())
}

fn validate_html_fields(manifest: &Manifest, fields: &HtmlFields) -> Result<(), ManifestError> {
    const NAMES: [&str; 6] = [
        "title",
        "company",
        "location",
        "description",
        "date_posted",
        "job_url_direct",
    ];
    if fields.attributes.len() > MAX_MAPPING_ENTRIES || fields.markup.len() > MAX_MAPPING_ENTRIES {
        return Err(ManifestError {
            message: format!("manifest {} has too many HTML field rules", manifest.id),
        });
    }
    for (name, names) in &fields.attributes {
        if !NAMES.contains(&name.as_str())
            || names.is_empty()
            || names.len() > MAX_MAPPING_ENTRIES
            || names.iter().any(|value| value.trim().is_empty())
        {
            return Err(ManifestError {
                message: format!("manifest {} has an invalid HTML field {name}", manifest.id),
            });
        }
    }
    if fields
        .markup
        .iter()
        .any(|name| !NAMES.contains(&name.as_str()))
    {
        return Err(ManifestError {
            message: format!("manifest {} has an unknown HTML markup field", manifest.id),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"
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
fixtures = ["sample"]
"#;

    #[test]
    fn parses_valid_manifest() {
        let manifest = parse(VALID).expect("valid manifest");
        assert_eq!(manifest.id, "sample");
    }

    #[test]
    fn rejects_uppercase_id() {
        let text = VALID.replace("sample", "Sample");
        let error = parse(&text).unwrap_err();
        assert_ne!(error.message, "");
    }

    #[test]
    fn rejects_unknown_field() {
        let text = format!("{VALID}\nunexpected = true\n");
        let error = parse(&text).unwrap_err();
        assert_ne!(error.message, "");
    }

    #[test]
    fn rejects_legacy_query_defaults_with_id_and_keys() {
        let text = format!("{VALID}\n[query_defaults]\npage = \"1\"\nterm = \"engineer\"\n");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("sample"), "{}", error.message);
        assert!(error.message.contains("page"), "{}", error.message);
        assert!(error.message.contains("term"), "{}", error.message);
        assert!(!error.message.contains("engineer"), "{}", error.message);
    }

    #[test]
    fn rejects_bare_query_defaults_with_id_and_keys() {
        let text = format!("{VALID}\nterm = \"engineer\"\npage = \"1\"\n");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("sample"), "{}", error.message);
        assert!(error.message.contains("term"), "{}", error.message);
        assert!(error.message.contains("page"), "{}", error.message);
        assert!(!error.message.contains("engineer"), "{}", error.message);
    }

    #[test]
    fn keyed_source_requires_credential_name() {
        let text = VALID.replace("health = \"working\"", "health = \"keyed\"");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("credentials"));
    }

    #[test]
    fn parses_optional_adapter_fields() {
        let text = format!(
            "{VALID}\nrequest_template = \"json-api\"\n\
             [field_aliases.title]\nnames = [\"position\", \"job_title\"]\n\
             [selectors]\nitem = \".job\"\ntitle = \"a\"\n\
             [parser_options]\nenabled = [\"strict\"]\n"
        );
        let manifest = parse(&text).expect("manifest with adapter fields");
        assert_eq!(manifest.request_template.as_deref(), Some("json-api"));
        assert_eq!(
            manifest
                .field_aliases
                .as_ref()
                .and_then(|aliases| aliases.get("title"))
                .map(|alias| alias.names.as_slice()),
            Some(["position".to_owned(), "job_title".to_owned()].as_slice())
        );
        assert_eq!(
            manifest.selectors.as_ref().and_then(|s| s.item.as_deref()),
            Some(".job")
        );
        assert_eq!(
            manifest
                .parser_options
                .as_ref()
                .map(|options| options.enabled.as_slice()),
            Some(["strict".to_owned()].as_slice())
        );
    }

    #[test]
    fn leaves_adapter_fields_unset_by_default() {
        let manifest = parse(VALID).expect("manifest without adapter fields");
        assert!(manifest.request_template.is_none());
        assert!(manifest.field_aliases.is_none());
        assert!(manifest.selectors.is_none());
        assert!(manifest.parser_options.is_none());
    }

    #[test]
    fn rejects_invalid_request_template_name() {
        let text = format!("{VALID}\nrequest_template = \"Bad Template\"\n");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("request template"));
    }

    #[test]
    fn rejects_empty_field_alias() {
        let text = format!("{VALID}\n[field_aliases.title]\nnames = []\n");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("alias count"));
    }

    #[test]
    fn rejects_empty_selector() {
        let text = format!("{VALID}\n[selectors]\nitem = \"\"\n");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("selector"));
    }

    #[test]
    fn rejects_zero_request_budget() {
        let text = format!("{VALID}\nrequest_budget = 0\n");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("request budget"));
    }

    #[test]
    fn rejects_malformed_page_strategy() {
        let text = VALID.replace("pagination = \"none\"", "pagination = \"page:oops\"");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("pagination"));
    }

    #[test]
    fn rejects_malformed_url_cursor_strategy() {
        let text = VALID.replace("pagination = \"none\"", "pagination = \"cursor:url:a..b\"");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("cursor url pagination"));
    }

    #[test]
    fn parses_optional_metadata_fields() {
        let seed = "[[seeds]]\nid = \"primary\"\nhost = \"boards.example.test\"\n";
        let facet = "[seeds.facets]\ndepartment = \"engineering\"\n";
        let detail = "[health_detail]\nreason = \"verified\"\n";
        let provenance = "[provenance]\nobserved = \"2026-11-29\"\n";
        let text = format!("{VALID}\n{seed}\n{facet}\n{detail}\n{provenance}");
        let manifest = parse(&text).expect("manifest with metadata");
        assert_eq!(manifest.seeds.len(), 1);
        assert_eq!(
            manifest.seeds[0].host.as_deref(),
            Some("boards.example.test")
        );
        assert_eq!(
            manifest.seeds[0]
                .facets
                .get("department")
                .map(String::as_str),
            Some("engineering")
        );
        assert_eq!(
            manifest.health_detail.as_ref().map(|detail| detail.reason),
            Some(HealthReason::Verified)
        );
        assert_eq!(
            manifest
                .provenance
                .as_ref()
                .and_then(|p| p.observed.as_deref()),
            Some("2026-11-29")
        );
        assert_eq!(Manifest::default().version, MANIFEST_VERSION);
        assert_eq!(Manifest::default().seeds, [] as [Seed; 0]);
    }

    #[test]
    fn rejects_unsafe_seed_host() {
        let text = format!("{VALID}\n[[seeds]]\nhost = \"../evil\"\n");
        let error = parse(&text).unwrap_err();
        assert!(
            error.message.contains("unsafe seed 0 host"),
            "{}",
            error.message
        );
        assert!(!error.message.contains("../evil"));
    }

    #[test]
    fn rejects_unknown_health_reason() {
        let text = format!("{VALID}\n[health_detail]\nreason = \"invented\"\n");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("cannot parse manifest"));
    }

    #[test]
    fn rejects_incompatible_health_reason() {
        let text = format!("{VALID}\n[health_detail]\nreason = \"challenge\"\n");
        let error = parse(&text).unwrap_err();
        assert!(error.message.contains("incompatible"), "{}", error.message);
    }

    #[test]
    fn rejects_escaping_evidence_path() {
        let text = format!("{VALID}\n[provenance]\nevidence = \"../outside.md\"\n");
        let error = parse(&text).unwrap_err();
        assert!(
            error.message.contains("unsafe provenance evidence"),
            "{}",
            error.message
        );
    }

    #[test]
    fn parses_html_field_mapping_options() {
        let text = format!(
            "{VALID}\n[parser_options.html_fields.attributes]\ntitle = [\"data-title\", \"aria-label\"]\n\
             description = [\"data-description\"]\n\n[parser_options.html_fields]\nmarkup = [\"description\"]\n"
        );
        let manifest = parse(&text).expect("manifest parsed");
        let fields = manifest
            .parser_options
            .and_then(|options| options.html_fields)
            .expect("HTML fields present");
        assert_eq!(
            fields.attributes.get("title").map(Vec::as_slice),
            Some(["data-title".to_owned(), "aria-label".to_owned()].as_slice())
        );
        assert_eq!(fields.markup, vec!["description".to_owned()]);
    }

    #[test]
    fn rejects_unknown_html_field_name() {
        let text = format!(
            "{VALID}\n[parser_options.html_fields.attributes]\nunknown = [\"data-title\"]\n"
        );
        let error = parse(&text).unwrap_err();
        assert!(
            error.message.contains("invalid HTML field"),
            "{}",
            error.message
        );
    }

    #[test]
    fn rejects_unknown_html_markup_field() {
        let text = format!("{VALID}\n[parser_options.html_fields]\nmarkup = [\"unknown\"]\n");
        let error = parse(&text).unwrap_err();
        assert!(
            error.message.contains("unknown HTML markup field"),
            "{}",
            error.message
        );
    }
}
