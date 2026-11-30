// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Opt-in audit command built on the shared pipeline.
//!
//! Reports go to stdout and progress goes to stderr. Checkpoint state is
//! never read or written. See documentation/003-cli-reference.md.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::Path;

use crate::cli::{AuditArgs, diagnostic};
use crate::config::query_intent;
use crate::config::secret::SecretStore;
use crate::config::{self, Config};
use crate::engine::limits::ResultPolicy;
use crate::engine::pipeline::{self, RunInput};
use crate::fetching::plain::PlainFetcher;
use crate::metrics::{self, AuditReport};
use crate::sources::adapter::TemplateValues;
use crate::sources::custom;
use crate::sources::registry::Registry;

/// Execute one audit and return its report and process exit code.
///
/// # Errors
/// Returns a diagnostic for configuration, registry, or runtime failures.
pub fn execute(args: &AuditArgs) -> Result<(AuditReport, i32), String> {
    let registry = audit_registry()?;
    let config = resolve_config(args)?;
    let fetcher = plain_fetcher(&config);
    let secrets = SecretStore::from_config(&config);
    let values = runtime_values(&registry, &secrets);
    execute_with_fetcher(
        args,
        &registry,
        &config,
        values,
        &fetcher,
        Some(io::stderr()),
    )
}

/// Execute one audit with an injected fetcher and resolved configuration.
///
/// The injectable path keeps offline tests on the same execution policy as
/// the command. It never touches checkpoint state.
///
/// # Errors
/// Returns a diagnostic for runtime failures.
pub fn execute_with_fetcher<F>(
    args: &AuditArgs,
    registry: &Registry,
    config: &Config,
    values: BTreeMap<String, TemplateValues>,
    fetcher: &F,
    progress: Option<io::Stderr>,
) -> Result<(AuditReport, i32), String>
where
    F: crate::fetching::Fetcher,
{
    let fetched_at = pipeline::now_utc();
    let input = RunInput {
        sources: args.source.clone(),
        fetched_at: fetched_at.clone(),
        query: query_intent::from_config(config),
        config: config.clone(),
        values,
        policy: ResultPolicy {
            fail_open: true,
            ..ResultPolicy::default()
        },
        progress,
        ..RunInput::default()
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("cannot create async runtime: {error}"))?;
    let (jobs, summary) = runtime.block_on(pipeline::run(registry, &input, fetcher))?;
    for failure in &summary.failures {
        eprintln!("scrappy: {}", diagnostic::safe_text(failure));
    }
    for event in &summary.attention {
        eprintln!(
            "{}",
            diagnostic::safe_text(
                &serde_json::to_string(event)
                    .map_err(|error| { format!("cannot encode attention event: {error}") })?
            )
        );
    }
    let report = metrics::aggregate(registry, &summary, &jobs, &fetched_at);
    Ok((report, pipeline::exit_code(&summary)))
}

/// Write the audit report to stdout and, when requested, to a file.
///
/// # Errors
/// Returns a diagnostic when the report cannot be encoded or the file cannot
/// be written.
pub fn write_report(report: &AuditReport, path: Option<&Path>) -> Result<(), String> {
    let encoded = metrics::render_json(report)?;
    if let Some(path) = path {
        let mut file = fs_write(path)?;
        file.write_all(encoded.as_bytes())
            .and_then(|()| file.write_all(b"\n"))
            .map_err(|error| format!("cannot write report {}: {error}", path.display()))?;
    }
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{encoded}").map_err(|error| format!("cannot write audit report: {error}"))
}

fn fs_write(path: &Path) -> Result<std::fs::File, String> {
    std::fs::File::create(path)
        .map_err(|error| format!("cannot write report {}: {error}", path.display()))
}

fn audit_registry() -> Result<Registry, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/sources/manifests");
    custom::load(&root, &custom::directory()).map_err(|error| error.message)
}

fn resolve_config(args: &AuditArgs) -> Result<Config, String> {
    let sources = config::Sources {
        files: args.global.config.clone(),
        hermetic: args.global.no_default_config,
        ..config::Sources::default()
    };
    config::resolve(&sources).map_err(|error| error.message)
}

fn plain_fetcher(config: &Config) -> PlainFetcher {
    let proxies = config
        .proxies
        .clone()
        .map_or_else(Vec::new, config::OneOrMany::into_vec);
    PlainFetcher::new()
        .with_proxies(proxies)
        .with_cookies(config.cookies.unwrap_or(false))
}

fn runtime_values(registry: &Registry, secrets: &SecretStore) -> BTreeMap<String, TemplateValues> {
    let mut values = BTreeMap::new();
    for manifest in registry.iter() {
        let template = TemplateValues {
            slug: manifest.slugs.first().cloned(),
            tenant: manifest.tenant.clone(),
            site: manifest.site.clone(),
            credentials: secrets.values(&manifest.credentials),
            ..TemplateValues::default()
        };
        values.insert(manifest.id.clone(), template);
    }
    values
}
