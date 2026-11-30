// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Run metrics and counters.
//!
//! Audit reports aggregate only allowlisted counters and derived domains.
//! See documentation/006-architecture.md.

// Rust guideline compliant 2026-10-09

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as FmtWrite;

use serde::Serialize;

use crate::cli::diagnostic::safe_text;
use crate::engine::contract::SourceReport;
use crate::engine::pipeline::RunSummary;
use crate::output::record::Job;
use crate::sources::manifest::Health;
use crate::sources::registry::Registry;

/// Maximum number of domain frequencies kept in a report.
pub const MAX_DOMAINS: usize = 20;

/// Audit classification derived from one scripted or live outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditClass {
    /// Records were emitted over a public route.
    PublicWorking,
    /// A credential was required.
    CredentialOnly,
    /// A route or field mapping needs repair.
    RouteRepair,
    /// A parser or adapter needs repair.
    ParserOrAdapter,
    /// A challenge blocked access.
    ChallengeOnly,
    /// Local network or host conditions blocked the probe.
    Environment,
    /// The public endpoint no longer serves jobs.
    Dead,
    /// The source cannot be redeemed.
    Unredeemable,
    /// No class could be established from the evidence.
    Unresolved,
}

/// Allowed reason tokens in an audit report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    /// The request was skipped by robots policy.
    RobotsDisallow,
    /// The circuit breaker was open for this source.
    BreakerOpen,
    /// A credential was absent.
    MissingCredentials,
    /// A challenge was detected.
    Challenge,
    /// Requests failed because of throttling.
    Throttled,
    /// Requests failed for host or network reasons.
    Environment,
    /// The response no longer had an expected route or shape.
    RouteRepair,
    /// Parsing or adaptation failed.
    ParserOrAdapter,
    /// The run cap or request budget stopped collection.
    CapReached,
    /// Pagination completed normally.
    Complete,
    /// No reason was reported.
    #[serde(rename = "other")]
    Other,
}

impl StopReason {
    /// Map an untrusted engine stop reason to an allowlisted token.
    #[must_use]
    pub fn parse(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "robots_disallow" => Self::RobotsDisallow,
            "breaker_open" => Self::BreakerOpen,
            "missing_credentials" => Self::MissingCredentials,
            "challenge" | "captcha" => Self::Challenge,
            "throttled" | "throttled_response" => Self::Throttled,
            "environment" | "error" | "request_failed" | "resolution" | "timeout" => {
                Self::Environment
            }
            "route_repair" | "not_found" => Self::RouteRepair,
            "parser_or_adapter" | "parse_error" => Self::ParserOrAdapter,
            "cap_reached" | "budget_exhausted" => Self::CapReached,
            "complete" | "done" => Self::Complete,
            _ => Self::Other,
        }
    }
}

/// One source row in an allowlisted audit report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuditSourceRow {
    /// Registered source identifier.
    pub source_id: String,
    /// Manifest family name from the registry.
    pub family: String,
    /// Manifest-declared health state.
    pub declared_health: Health,
    /// Audit classification for this outcome.
    pub classification: AuditClass,
    /// Outcome reported by the engine.
    pub outcome: String,
    /// Last HTTP status observed.
    pub http_status: Option<u16>,
    /// Requests issued for this source.
    pub requests: usize,
    /// Pages requested successfully.
    pub pages: usize,
    /// Retry attempts beyond the first request.
    pub retries: usize,
    /// Records returned by the parser.
    pub raw_records: usize,
    /// Records emitted for this source before merging.
    pub emitted: usize,
    /// Records skipped as invalid or duplicate.
    pub skipped: usize,
    /// Response bytes read.
    pub bytes: usize,
    /// Wall time spent on this source.
    pub elapsed_ms: u64,
    /// Allowlisted stop token.
    pub stop_reason: StopReason,
    /// Observed email mentions in jobs emitted from this source.
    pub email_mentions: usize,
    /// Jobs emitted from this source with at least one observed email.
    pub jobs_with_emails: usize,
    /// Distinct email domains among jobs emitted from this source.
    pub email_domains: usize,
    /// Aggregate domain frequencies.
    pub domains: BTreeMap<String, usize>,
}

/// Allowlisted aggregate counts for one audit report.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct AuditTotals {
    /// Sources included in the report.
    pub sources: usize,
    /// Records emitted per source, summed before merging.
    pub emitted_per_source: usize,
    /// Records in the merged run output.
    pub merged_emitted: usize,
    /// Parser-level records before validation.
    pub raw_records: usize,
    /// Requests issued across the run.
    pub requests: usize,
    /// Retry attempts across the run.
    pub retries: usize,
    /// Skipped records across the run.
    pub skipped: usize,
    /// Response bytes read across the run.
    pub bytes: usize,
    /// Wall time spent on the run.
    pub elapsed_ms: u64,
    /// Observed email mentions across all jobs.
    pub email_mentions: usize,
    /// Merged jobs with at least one observed email.
    pub jobs_with_emails: usize,
    /// Distinct email domains across all jobs.
    pub email_domains: usize,
}

/// Privacy-safe audit report derived from a run and its jobs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuditReport {
    /// Timestamp supplied by the caller.
    pub generated_at: String,
    /// One row per selected source.
    pub sources: Vec<AuditSourceRow>,
    /// Counts separate from merged output.
    pub totals: AuditTotals,
    /// Most frequent aggregate domains.
    pub top_domains: Vec<DomainCount>,
}

/// One aggregate domain frequency.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DomainCount {
    /// Domain derived from a company domain or an email domain.
    pub domain: String,
    /// Number of records that mentioned the domain.
    pub count: usize,
}

/// Build an audit report without retaining record content.
///
/// The caller supplies registry metadata, the terminal run summary, emitted
/// jobs, and the timestamp used for the run. Every field comes from an
/// allowlist, and untrusted stop reasons are mapped to a closed token set.
#[must_use]
pub fn aggregate(
    registry: &Registry,
    summary: &RunSummary,
    jobs: &[Job],
    generated_at: &str,
) -> AuditReport {
    let generated_at = safe_text(generated_at);
    let mut domains: BTreeMap<String, usize> = BTreeMap::new();
    let mut all_email_domains: BTreeSet<String> = BTreeSet::new();
    let mut total_email_mentions = 0;
    let mut total_jobs_with_emails = 0;
    for job in jobs {
        let mut seen = BTreeSet::new();
        let mut job_email_domains = BTreeSet::new();
        let mut job_email_mentions = 0;
        if let Some(domain) = job.company_domain.as_deref() {
            seen.insert(normalize_domain(domain));
        }
        for email in &job.emails {
            job_email_mentions += 1;
            if let Some((_, domain)) = email.addr.rsplit_once('@') {
                let domain = normalize_domain(domain);
                seen.insert(domain.clone());
                job_email_domains.insert(domain);
            }
        }
        total_email_mentions += job_email_mentions;
        if job_email_mentions > 0 {
            total_jobs_with_emails += 1;
            all_email_domains.extend(job_email_domains);
        }
        for domain in seen {
            *domains.entry(domain).or_insert(0) += 1;
        }
    }
    let mut sources = Vec::new();
    let mut totals = AuditTotals {
        merged_emitted: summary.emitted,
        ..AuditTotals::default()
    };
    for report in &summary.reports {
        let manifest = registry.get(&report.source_id);
        let declared_health = manifest.map_or(Health::Blocked, |manifest| manifest.health);
        let family = manifest.map_or_else(
            || report.family.clone(),
            |manifest| format!("{:?}", manifest.family),
        );
        let stop_reason = StopReason::parse(&report.stop_reason);
        let classification = classify(report, stop_reason, declared_health, manifest.is_some());
        totals.sources += 1;
        totals.emitted_per_source += report.emitted;
        totals.raw_records += report.raw_records;
        totals.requests += report.requests;
        totals.retries += report.retries;
        totals.skipped += report.skipped_invalid + report.skipped_duplicate;
        totals.bytes += report.bytes;
        totals.elapsed_ms = totals.elapsed_ms.saturating_add(report.elapsed_ms);
        totals.email_mentions = total_email_mentions;
        totals.jobs_with_emails = total_jobs_with_emails;
        totals.email_domains = all_email_domains.len();
        sources.push(AuditSourceRow {
            source_id: report.source_id.clone(),
            family,
            declared_health,
            classification,
            outcome: allowed_outcome(&report.outcome),
            http_status: report.http_status,
            requests: report.requests,
            pages: report.pages,
            retries: report.retries,
            raw_records: report.raw_records,
            emitted: report.emitted,
            skipped: report.skipped_invalid + report.skipped_duplicate,
            bytes: report.bytes,
            elapsed_ms: report.elapsed_ms,
            stop_reason,
            email_mentions: email_mentions_for(&report.source_id, jobs),
            jobs_with_emails: jobs_with_emails_for(&report.source_id, jobs),
            email_domains: email_domains_for(&report.source_id, jobs).len(),
            domains: domains_for(&report.source_id, jobs),
        });
    }
    let mut top_domains: Vec<DomainCount> = domains
        .into_iter()
        .map(|(domain, count)| DomainCount { domain, count })
        .collect();
    top_domains.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.domain.cmp(&right.domain))
    });
    top_domains.truncate(MAX_DOMAINS);
    AuditReport {
        generated_at: generated_at.clone(),
        sources,
        totals,
        top_domains,
    }
}

fn domains_for(source_id: &str, jobs: &[Job]) -> BTreeMap<String, usize> {
    let mut result = BTreeMap::new();
    for job in jobs {
        if !job.source_ids.iter().any(|id| id == source_id) {
            continue;
        }
        let mut seen = BTreeSet::new();
        if let Some(domain) = job.company_domain.as_deref() {
            seen.insert(normalize_domain(domain));
        }
        for email in &job.emails {
            if let Some((_, domain)) = email.addr.rsplit_once('@') {
                seen.insert(normalize_domain(domain));
            }
        }
        for domain in seen {
            *result.entry(domain).or_insert(0) += 1;
        }
    }
    result
}

fn source_jobs<'a>(source_id: &str, jobs: &'a [Job]) -> Vec<&'a Job> {
    jobs.iter()
        .filter(|job| job.source_ids.iter().any(|id| id == source_id))
        .collect()
}

fn email_mentions_for(source_id: &str, jobs: &[Job]) -> usize {
    source_jobs(source_id, jobs)
        .iter()
        .map(|job| job.emails.len())
        .sum()
}

fn jobs_with_emails_for(source_id: &str, jobs: &[Job]) -> usize {
    source_jobs(source_id, jobs)
        .iter()
        .filter(|job| !job.emails.is_empty())
        .count()
}

fn email_domains_for(source_id: &str, jobs: &[Job]) -> BTreeSet<String> {
    let mut domains = BTreeSet::new();
    for job in source_jobs(source_id, jobs) {
        for email in &job.emails {
            if let Some((_, domain)) = email.addr.rsplit_once('@') {
                domains.insert(normalize_domain(domain));
            }
        }
    }
    domains
}

fn normalize_domain(domain: &str) -> String {
    let cleaned = domain.split(['/', '?', '#']).next().unwrap_or_default();
    cleaned.trim().trim_end_matches('.').to_ascii_lowercase()
}

fn allowed_outcome(value: &str) -> String {
    match value {
        "working" | "keyed" | "skipped" | "failure" | "challenge" => value.to_owned(),
        _ => "unresolved".to_owned(),
    }
}

fn classify(
    report: &SourceReport,
    stop_reason: StopReason,
    declared_health: Health,
    registered: bool,
) -> AuditClass {
    if !registered {
        return AuditClass::Unresolved;
    }
    if stop_reason == StopReason::MissingCredentials {
        return AuditClass::CredentialOnly;
    }
    if stop_reason == StopReason::Challenge || report.outcome == "challenge" {
        return AuditClass::ChallengeOnly;
    }
    if stop_reason == StopReason::BreakerOpen {
        return AuditClass::ChallengeOnly;
    }
    if stop_reason == StopReason::RobotsDisallow {
        return AuditClass::Environment;
    }
    if stop_reason == StopReason::Environment {
        return AuditClass::Environment;
    }
    if report.emitted > 0 {
        return AuditClass::PublicWorking;
    }
    if stop_reason == StopReason::RouteRepair {
        return AuditClass::RouteRepair;
    }
    if stop_reason == StopReason::ParserOrAdapter {
        return AuditClass::ParserOrAdapter;
    }
    match declared_health {
        Health::Blocked => AuditClass::Unredeemable,
        Health::Stale => AuditClass::Dead,
        Health::Working | Health::RequiresSlug | Health::BrowserOnly => AuditClass::Unresolved,
        Health::Keyed => AuditClass::CredentialOnly,
    }
}

/// Render an audit report as JSON.
///
/// # Errors
/// Returns an encoding error when the allowlisted report cannot be serialized.
pub fn render_json(report: &AuditReport) -> Result<String, String> {
    serde_json::to_string(report).map_err(|error| format!("cannot encode audit report: {error}"))
}

/// Render an audit report as plain text with the same allowlisted fields.
#[must_use]
pub fn render_text(report: &AuditReport) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "audit {} sources={} emitted={} merged={} retries={}",
        safe_text(&report.generated_at),
        report.totals.sources,
        report.totals.emitted_per_source,
        report.totals.merged_emitted,
        report.totals.retries
    );
    for row in &report.sources {
        let _ = writeln!(
            out,
            "{} {:?} {:?} {:?} requests={} retries={} emitted={} reason={:?}",
            safe_text(&row.source_id),
            row.declared_health,
            row.classification,
            row.outcome,
            row.requests,
            row.retries,
            row.emitted,
            row.stop_reason,
        );
    }
    for domain in &report.top_domains {
        let _ = writeln!(out, "domain {} {}", safe_text(&domain.domain), domain.count);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::attention::AttentionEvent;
    use crate::engine::challenge::ChallengeKind;
    use crate::output::record::{
        Email, EmailSource, JobInput, Provenance, SCHEMA_VERSION, from_record,
    };
    use crate::parsing::Record;
    use crate::sources::manifest::parse;

    const TOKEN: &str = "abcdefghijklmnopqrstuvwxyz1234";

    fn manifest(id: &str, health: &str) -> crate::sources::manifest::Manifest {
        parse(&format!(
            r#"version = 1
id = "{id}"
name = "Sample"
family = "feeds_api"
health = "{health}"
request = "https://example.test/jobs"
parser = "json"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 600
max_concurrency = 2
robots = "allow"
attribution = "Example"
"#
        ))
        .expect("manifest parsed")
    }

    fn report(source_id: &str, outcome: &str, reason: &str, emitted: usize) -> SourceReport {
        SourceReport {
            source_id: source_id.to_owned(),
            family: "FeedsApi".to_owned(),
            outcome: outcome.to_owned(),
            http_status: Some(403),
            requests: 2,
            pages: 1,
            retries: 1,
            raw_records: 3,
            emitted,
            skipped_invalid: 1,
            skipped_duplicate: 0,
            skipped_classification: 0,
            bytes: 512,
            elapsed_ms: 24,
            stop_reason: reason.to_owned(),
            partial: false,
        }
    }

    fn job(source_id: &str, domain: &str, address: &str) -> Job {
        let record = Record::new("https://example.test/jobs/1", "Engineer", "Example Company")
            .expect("valid record");
        let mut input = JobInput {
            source_id: source_id.to_owned(),
            fetched_at: "2026-11-30T00:00:00Z".to_owned(),
            company_url: Some(format!("https://{domain}/about?token={TOKEN}")),
            ..JobInput::default()
        };
        input.emails.push(Email {
            addr: address.to_owned(),
            verified: false,
            source: EmailSource::Description,
            role: None,
            provenance: Provenance::Observed,
        });
        from_record(&record, &input, SCHEMA_VERSION).expect("job built")
    }

    fn sensitive_payload() -> String {
        format!(
            "Write to jobs@example.test about {TOKEN}?key={TOKEN}; Authorization: Bearer {TOKEN}"
        )
    }

    fn summary(reports: Vec<SourceReport>, attention: Vec<AttentionEvent>) -> RunSummary {
        RunSummary {
            emitted: 1,
            skipped: 0,
            failures: Vec::new(),
            reports,
            attention,
            events: Vec::new(),
            run_id: "run-metrics".to_owned(),
            cancelled: false,
        }
    }

    #[test]
    fn scripted_outcomes_cover_every_audit_class() {
        let mut registry = Registry::new();
        for (id, health) in [
            ("working", "working"),
            ("keyed", "blocked"),
            ("route", "stale"),
            ("parser", "working"),
            ("challenge", "blocked"),
            ("environment", "working"),
            ("dead", "stale"),
            ("unredeemable", "blocked"),
            ("unresolved", "working"),
        ] {
            registry.insert(manifest(id, health));
        }
        let reports = vec![
            report("working", "working", "complete", 2),
            report("keyed", "keyed", "missing_credentials", 0),
            report("route", "failure", "route_repair", 0),
            report("parser", "failure", "parse_error", 0),
            report("challenge", "challenge", "challenge", 0),
            report("environment", "failure", "request_failed", 0),
            report("dead", "failure", "empty_response", 0),
            report("unredeemable", "failure", "other", 0),
            report("unresolved", "failure", "other", 0),
        ];
        let result = aggregate(
            &registry,
            &summary(reports, Vec::new()),
            &[],
            "2026-11-30T00:00:00Z",
        );
        let classes: Vec<AuditClass> = result
            .sources
            .iter()
            .map(|row| row.classification)
            .collect();
        assert_eq!(
            classes,
            vec![
                AuditClass::PublicWorking,
                AuditClass::CredentialOnly,
                AuditClass::RouteRepair,
                AuditClass::ParserOrAdapter,
                AuditClass::ChallengeOnly,
                AuditClass::Environment,
                AuditClass::Dead,
                AuditClass::Unredeemable,
                AuditClass::Unresolved,
            ]
        );
        assert_eq!(result.totals.emitted_per_source, 2);
        assert_eq!(result.totals.merged_emitted, 1);
    }

    #[test]
    fn reports_withhold_sensitive_values() {
        let mut registry = Registry::new();
        registry.insert(manifest("source", "working"));
        let sensitive = sensitive_payload();
        let mut source_report = report("source", "failure", &sensitive, 1);
        source_report.stop_reason = format!("{sensitive}?token={TOKEN}");
        let jobs = vec![job(
            "source",
            "example.test",
            &format!("jobs@example.test?key={TOKEN}"),
        )];
        let result = aggregate(
            &registry,
            &summary(vec![source_report], Vec::new()),
            &jobs,
            "2026-11-30T00:00:00Z",
        );
        let json = render_json(&result).expect("json rendered");
        let text = render_text(&result);
        for rendered in [&json, &text] {
            assert!(!rendered.contains(TOKEN), "{rendered}");
            assert!(!rendered.contains("jobs@example.test"), "{rendered}");
            assert!(!rendered.contains("Bearer"), "{rendered}");
            assert!(!rendered.contains("Authorization"), "{rendered}");
            assert!(!rendered.contains("?key="), "{rendered}");
            assert!(!rendered.contains("description"), "{rendered}");
        }
        assert_eq!(result.sources[0].stop_reason, StopReason::Other);
        assert_eq!(result.sources[0].domains["example.test"], 1);
        assert_eq!(result.top_domains[0].domain, "example.test");
        assert_eq!(result.sources[0].email_mentions, 1);
        assert_eq!(result.sources[0].jobs_with_emails, 1);
        assert_eq!(result.sources[0].email_domains, 1);
        assert_eq!(result.totals.email_mentions, 1);
        assert_eq!(result.totals.jobs_with_emails, 1);
        assert_eq!(result.totals.email_domains, 1);
    }

    #[test]
    fn unregistered_sources_are_unresolved() {
        let registry = Registry::new();
        let result = aggregate(
            &registry,
            &summary(
                vec![report("missing", "working", "complete", 1)],
                Vec::new(),
            ),
            &[],
            "2026-11-30T00:00:00Z",
        );
        assert_eq!(result.sources[0].classification, AuditClass::Unresolved);
        assert_eq!(result.sources[0].declared_health, Health::Blocked);
    }

    #[test]
    fn challenge_attention_does_not_change_classification() {
        let mut registry = Registry::new();
        registry.insert(manifest("challenged", "blocked"));
        let event = AttentionEvent {
            event: "source.attention_required",
            source_id: "challenged".to_owned(),
            kind: ChallengeKind::Captcha,
            status: 403,
            evidence: sensitive_payload(),
            resume_state: TOKEN.to_owned(),
        };
        let result = aggregate(
            &registry,
            &summary(
                vec![report("challenged", "challenge", "complete", 0)],
                vec![event],
            ),
            &[],
            "2026-11-30T00:00:00Z",
        );
        assert_eq!(result.sources[0].classification, AuditClass::ChallengeOnly);
        assert_eq!(result.sources[0].declared_health, Health::Blocked);
        assert!(!render_json(&result).expect("json").contains(TOKEN));
    }

    #[test]
    fn observed_outcome_beats_declared_health() {
        let mut registry = Registry::new();
        let mut declared = manifest("challenged", "working");
        declared.health = Health::Keyed;
        declared.credentials = vec!["api_key".to_owned()];
        registry.insert(declared);
        let result = aggregate(
            &registry,
            &summary(
                vec![report("challenged", "challenge", "captcha", 0)],
                Vec::new(),
            ),
            &[],
            "2026-11-30T00:00:00Z",
        );
        assert_eq!(result.sources[0].classification, AuditClass::ChallengeOnly);
        assert_eq!(result.sources[0].declared_health, Health::Keyed);
    }
}
