# Proposal

## Why

A live health sweep emitted 6,308 jobs from 7,235 raw records, but it had no search input. Most sources fell back to per-manifest role and remote defaults, and fixed feeds ignored those values. Generic search intent, tech-role classification, remote semantics, and source caps are currently spread across manifests and are not applied consistently at run time.

This change is written on `query-intent`, a clean-room branch derived from `oculus` in this GPL-3.0-or-later repository. The propose workflow writes planning artifacts only. No implementation or `.gitignore` edit happens here. Old behavior observed from the earlier implementation includes inconsistent `remote`, `location`, `hours_old`, and `job_type` handling. New behavior designed here includes central query binding, local classification, two-axis remote normalization, and manifest-owned caps. No source code, fixture, prompt, config, documentation, or branding is copied from earlier or sibling projects. Only the repository owner may make relicensing decisions.

## What Changes

- Add a central, normalized query intent derived from validated `Config.search` and supplied through the existing config and stdin run-config channels.
- Bind query terms and location to declared source slots while reserving pagination, scope, and limit slots.
- Add a built-in, versioned tech taxonomy and local accept or reject classification for fixed feeds and catalogs.
- Classify remote evidence locally on two axes: workplace mode and candidate eligibility. Upstream remote values become hints only.
- Add a central named source set, `@tech`, for healthy public feeds with strong tech coverage.
- Move result ceilings into source manifests and derive effective caps from global and source limits.
- Remove semantic `query_defaults` after a migration slice; keep only central technical defaults for non-semantic placeholders during migration.
- Stream final NDJSON records during a run so a bridge consumer receives completed jobs as sources finish.
- Keep the CLI surface minimal and keep stdout limited to final NDJSON job lines.

## Capabilities

### New Capabilities
- `query-intent`: Normalize user search intent and bind it to source-specific request slots without storing personal defaults in source manifests.
- `job-classification`: Apply local tech-role and workplace-mode classification to records before deduplication and emission.
- `source-sets`: Name reusable sets of source identifiers in one central registry and expand them during source selection.

### Modified Capabilities
- `cli-config`: Add explicit rules that generic run intent belongs in layered config or stdin run-config, that the run command keeps a minimal flag surface, and that invalid source sets fail without emitting records.
- `source-registry`: Add manifest-owned source result ceilings and typed limits, and retire semantic query defaults.
- `scrape-engine`: Apply the normalized query at request construction and local classification, enforce effective caps, and emit final records incrementally.
- `output-contract`: Require incrementally emitted final NDJSON records while preserving stdout and stderr separation.

## Impact

Affected implementation areas include `src/config/`, `src/main.rs`, `src/sources/adapter.rs`, `src/sources/manifest.rs`, `src/engine/`, `src/cli/`, `src/output/`, source manifests, fixtures, and `documentation/`. The CLI command tree, output schema, config precedence, secret handling, SSRF protection, and fetcher separation stay intact. No new third-party dependency is planned. All Rust edits will follow the ms-rust skill and the project documentation rules.
