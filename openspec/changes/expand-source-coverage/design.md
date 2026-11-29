# Design: expand source coverage

## Context

See `openspec/changes/expand-source-coverage/proposal.md` for motivation. The `oculus` branch already has a working Rust binary, 107 manifests in five family directories, six-file fixture sets, behavior documents, and offline parity tests. The engine separates fetching from parsing, enforces rate limits and robots policy, and produces `SourceReport` counters. Current gaps are in composite request seeds, richer parser behaviors, stale or blocked sources, and audit visibility. This change extends those paths without moving files or adding a sixth family.

All work is clean-room under GPL-3.0-or-later. No implementation, fixture, prompt, config, documentation, or branding is copied from earlier or sibling projects. References are treated as behavioral observations only. No downstream product name appears in scrappy artifacts.

## Goals / Non-Goals

Goals:

- Grow source coverage through declarative manifests, vetted seeds, and honest health classification.
- Keep the current CLI, NDJSON output contract, config precedence, and fetcher trait boundaries intact.
- Add parser behaviors that map real public payloads into the existing normalized record.
- Make live health outcomes visible in an opt-in, privacy-safe audit outside normal CI.
- Keep every Rust edit aligned with the local ms-rust skill and the short-comment documentation rule.

Non-goals:

- No CAPTCHA solving, WAF bypass, stealth browser plugins, TLS impersonation, cookie replay, or proxy rotation for evasion.
- No credential values in manifests, fixtures, reports, diagnostics, or committed examples.
- No new top-level source directory and no new third-party dependency unless a typed parsing need cannot be met with the existing stack.
- No new health variants in the manifest enum and no changes to the published source listing JSON fields.
- No implementation in the propose workflow and no .gitignore edits in this change.

## Decisions

### 1. Additive manifest schema, version stays at one

`src/sources/manifest.rs` uses `deny_unknown_fields`. Every new field MUST be optional, carry `#[serde(default)]`, and be added to `impl Default for Manifest`. Keep `MANIFEST_VERSION` at one. Add `[[seeds]]` with optional `id`, `slug`, `host`, `tenant`, `site`, `facets`, `request`, and `request_options`. Add optional `[health_detail]` with a closed reason enum and optional `[provenance]` with an observed date, method, and evidence path under `documentation/`. Keep the six `Health` variants so exhaustive matches in status, docs, contract tests, and replay tests stay valid.

Alternative considered: add health variants such as `Unredeemable` or `Challenged`. Rejected because it churns every exhaustive match and the generated status contract. Detail metadata gives the same honesty without a breaking change.

### 2. Centralize effective request construction

`src/sources/adapter.rs` already owns substitution and request building. Extend `TemplateValues` with host and facet values and extend `Substitution` with `Host` and `Facet`. Merge the selected seed into legacy defaults with explicit precedence: seed value wins, legacy value fills a gap, seed request replaces the manifest request only for that seed, and seed headers win on key collision. Derived parser `accept` headers MUST be applied before seed overrides so an explicit override can win. `src/engine/pagination.rs` MUST test the effective template, not the raw manifest string.

Alternative considered: per-source Rust adapters for composite families. Rejected because it breaks the declarative model and multiplies fixture and review surface.

### 3. Harden substitution values at the manifest boundary

Host and facet values MUST reject whitespace, braces, path separators, query delimiters, scheme prefixes, backslashes, at signs, colons, and traversal sequences. Where a vendor has documented regional hosts, the host suffix MUST be checked against an explicit allowlist kept with that source documentation. `src/security/mod.rs` still resolves hosts and blocks private targets; manifest validation is an earlier, separate guard. No value is echoed in a diagnostic.

Alternative considered: rely only on `validate_target`. Rejected because a public but unintended host would pass DNS policy.

### 4. Parsing grows inside the existing parsing tree

Keep `Record` and the `Parser` trait in `src/parsing/mod.rs`. Add `ParseError` and `ParseLimits` there. Add `embedded.rs` for script and assignment locators, `html_fragment.rs` for markup-to-text conversion, and `bounded.rs` for budgeted deserialization. `src/parsing/json.rs` keeps record mapping and delegates blob location and bounded reads. `src/parsing/jsonld.rs` owns Schema.org semantics and is wired into `src/sources/adapter.rs`. `src/parsing/html.rs` gains ordered attribute-backed fields. The adapter parses a JSON document once and shares the value with mapping. Malformed data returns errors or skips items; it never panics or leaks raw text.

Fetching stays separate. The current 16 MiB body ceiling in `src/fetching/mod.rs` remains the default. A bounded-prefix mode for oversized public responses is a later stage with its own flag, `Response` accessor, and `partial` reporting; it is not part of the first parser slice.

Alternative considered: a generic regex-based JSON locator. Rejected because quote style, repeated scripts, and nested markup make it brittle. The DOM locator uses a dependency already present in `Cargo.toml`.

### 5. Source onboarding is tiered and evidence-led

Repair before expand. Tier one covers route and seed repairs such as `ats-rippling`, `manatal`, `ats-trakstar`, `ats-recruitee`, and `ats-oracle` where public responses already exist. Tier two covers composite POST families such as `ats-workday`, `ats-ukg`, and `ats-phenom` after the seed capability lands. Tier three stays deferred with explicit health and documented reasons: credential-only, private tenant, role-gated, challenge-only, and genuinely unredeemable sources. Every added or repaired source gets fresh fixtures, a golden record, and a dated entry in `documentation/scrapers/<source_id>.md`.

Alternative considered: add every candidate from the audit corpus at once. Rejected because it would create stale manifests with unverified routes and break parity.

### 6. Health auditing reuses production policy

Add pure aggregation and allowlisted rendering in `src/metrics/mod.rs`. Wire an opt-in audit command in `src/cli/mod.rs` and `src/cli/health.rs`, dispatched from `src/main.rs`. The command calls `pipeline::run` once for all selected sources so rate limits, global concurrency, retries, breaker state, robots policy, and caps match a normal run. Drop records after counts are collected. Fix `SourceReport.retries`, add rows for robots skips and breaker-open skips, and keep per-source emitted counts separate from merged totals. Keep stdout machine-readable, send progress to stderr, and never touch checkpoint state.

Alternative considered: keep audits only in `tests/live/`. Rejected because the existing harvest loop creates a fresh governor per source and therefore misstates the global budget. The ignored live suites stay as CI-safe entry points and are migrated to the shared report types.

### 7. Health taxonomy stays separate from manifest health

Audit classes are `public-working`, `credential-only`, `route-repair`, `parser-or-adapter`, `challenge-only`, `environment`, `dead`, `unredeemable`, and `unresolved`. These are outcomes in a report, not manifest health states. A challenge does not silently relabel a source as working, and an environment failure does not relabel it as stale. Documentation drift is corrected by checking the canonical `Health:` line in each behavior document against the manifest.

Alternative considered: derive health automatically from a single probe. Rejected because transient network conditions and challenge pages would corrupt the registry.

### 8. Documentation and ms-rust gates are part of each slice

Load `.codex/skills/ms-rust/SKILL.md` and only applicable guideline files before any Rust edit. Use short factual comments in American English. Put rationale, endpoint shapes, seed tables, and runbooks in `documentation/` with paths relative to the scrappy root. Keep the header order SPDX, copyright, `Last modified`, optional module doc, blank line, `// Rust guideline compliant 2026-10-09`, blank line, then items. Add the marker only to new or fully compliant files and keep the date exact. Update `documentation/003-cli-reference.md`, `006-architecture.md`, `013-source-registry.md`, `014-testing.md`, `015-security.md`, generated `005-status.md`, and affected behavior documents in the slice that changes behavior.

Alternative considered: a final documentation sweep. Rejected because it causes cascading parity failures across earlier slices.

### 9. Fetch transport and build tradeoffs

Keep the existing default transport and musl release path. `wreq` with BoringSSL favors broader TLS compatibility on varied sites but increases native build friction and binary size. A `rustls` path is easier to build and audit but can fail on sites with unusual TLS stacks. Default builds stay small; browser automation stays behind the existing opt-in feature and is never required for plain or JSON sources. Any dependency version change MUST be reported before pinning. Locked builds and dependency audits stay in CI.

Alternative considered: switch the default transport during this change. Rejected because it would mix transport risk with source coverage work.

## Old security gaps addressed

- Secrets remain `{key:<name>}` placeholders. No literal credential in a manifest, seed, fixture, report, or diagnostic.
- Substitution values are validated before rendering, including new host and facet placeholders.
- SSRF protection still resolves DNS and blocks private targets; seed host allowlists add an earlier guard.
- Rate limits, global concurrency, bounded retries with jitter, breaker thresholds, robots policy, memory checks, and page caps remain in force and are reused by audits.
- Challenge detection keeps its no-bypass boundary; challenged sources remain blocked with an evidence path.
- Fixtures stay synthetic and PII-free. Live reports expose counts and domain frequencies only.
- Checkpoint state is not touched by health probes, so audit cannot alter resume behavior.
- Output record provenance stays versioned and unchanged; manifest provenance is metadata only.

## Risks / Trade-offs

- [Composite seeds enlarge rendered request states] → Freeze precedence in specs, cover it with fixture replay, and keep seed data manifest-owned.
- [New parser modules expand the canonical tree] → Add each new path to `tests/docs_parity.rs` in the same slice.
- [Health detail could leak through listing] → Keep the six health states and JSON fields unchanged; validate closed reasons.
- [Audit output could leak identifying data] → Allowlist report fields, cap and sanitize diagnostics, and test with scripted records.
- [Seeds can rot] → Require dated evidence in behavior documents and remove empty candidates from defaults.
- [Parser budgets can truncate valid records] → Surface `partial` and `stop_reason`, and keep defaults unchanged for existing sources.
- [ms-rust marker drift causes CI failures] → Run fmt, clippy with warnings denied, doc, and parity gates per slice.
0
## Migration Plan

1. Land schema and validation with no manifest changes; existing sources must replay unchanged.
2. Land adapter and engine wiring; freeze precedence and effective-request fixtures.
3. Land parser modules behind new manifest options; existing manifests keep current behavior.
4. Repair tier-one sources with fresh fixtures and dated documentation entries.
5. Add composite seeds to tier-two sources only after their fixtures pass offline.
6. Land audit reporting with scripted offline tests, then migrate the ignored live suites.
7. Regenerate `documentation/005-status.md` after each health or seed change.
8. Rollback is a revert of the slice; additive fields leave prior manifests valid.

## Open Questions

None. Vendor host allowlists and seed candidates are resolved from recorded public evidence during implementation and do not change the specs or task breakdown.
