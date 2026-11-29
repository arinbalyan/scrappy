# Tasks: expand source coverage

Every Rust task MUST load `.codex/skills/ms-rust/SKILL.md` and the applicable guideline files before editing. Keep comments short; put long explanation in `documentation/` with paths relative to the scrappy root.

## 1. Manifest schema and validation

- [ ] 1.1 Add optional `Seed`, `HealthReason`, `health_detail`, and `provenance` types to `src/sources/manifest.rs` with `#[serde(default)]`, `Default` entries, and version one retained; verify `cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked` passes.
- [ ] 1.2 Validate seed fields, closed health reasons against declared health, and provenance evidence paths under `documentation/`; verify new negative cases in `tests/source_registry_contract.rs` fail unsafe host, escape, and incompatible reason inputs.
- [ ] 1.3 Document the schema fields and precedence rule in `documentation/013-source-registry.md`; verify docs parity passes with `cargo test --locked docs_parity`.

## 2. Composite seed rendering and pagination

- [ ] 2.1 Extend `Substitution`, `TemplateValues`, `render`, and `build_request` in `src/sources/adapter.rs` with host and facet support, seed merge precedence, safe value checks, and single policy path; verify `cargo test --locked source_adapters` passes with new precedence cases.
- [ ] 2.2 Apply the effective seed in `src/engine/pipeline.rs` and test the effective template in `src/engine/pagination.rs`; verify a seeded paginated fixture reports pagination through `cargo test --locked`.
- [ ] 2.3 Add frozen request fixtures for composite seeds and seed overrides; verify `cargo test --locked fixture_contract source_registry_contract` passes and no secret appears in fixtures.
- [ ] 2.4 Update `documentation/013-source-registry.md` and affected behavior documents with seed shapes; verify docs parity passes.

## 3. Parser foundations

- [ ] 3.1 Add `ParseError` and `ParseLimits` in `src/parsing/mod.rs` and remove duplicate JSON parsing in `src/sources/adapter.rs`; verify existing JSON replay goldens are unchanged with `cargo test --locked`.
- [ ] 3.2 Add `src/parsing/embedded.rs` and migrate script and assignment locators; verify embedded JSON edge fixtures replay with `cargo test --locked`.
- [ ] 3.3 Wire and extend `src/parsing/jsonld.rs` with JobPosting type variants, nested traversal, field mapping, and skipped malformed blocks; verify JSON-LD fixtures produce expected records.
- [ ] 3.4 Add `src/parsing/html_fragment.rs` and attribute-backed field mapping in `src/parsing/html.rs`; verify markup conversion and attribute fallback fixtures replay.
- [ ] 3.5 Add `src/parsing/bounded.rs` with record, field, byte, and depth limits; verify cap and depth fixtures report partial or skip without panic.
- [ ] 3.6 Update `tests/docs_parity.rs` canonical tree and `documentation/006-architecture.md`; verify `cargo test --locked docs_parity` passes with all new modules listed.
0
## 4. Tier one source repair and seed expansion

- [ ] 4.1 Repair `ats-rippling` seed and envelope and `manatal` route and envelope with fresh fixtures; verify both sources replay into corrected golden records offline.
- [ ] 4.2 Expand vetted seeds for `greenhouse`, `ats-recruitee`, `ats-trakstar`, and `ats-oracle`, removing empty candidates; verify registry validation and golden replay pass.
- [ ] 4.3 Record dated break and fix entries and seed evidence in each affected `documentation/scrapers/<source_id>.md`; verify docs parity and generated `documentation/005-status.md` match manifest health.
0
## 5. Tier two composite sources

- [ ] 5.1 Add composite tuples for `ats-workday` using the existing POST pattern; verify fixture replay renders host, tenant, site, and body correctly.
- [ ] 5.2 Add composite tuples for `ats-ukg` with tenant code, board id, and POST body; verify fixture replay and pagination behavior.
- [ ] 5.3 Add composite tuples and facet slicing for `ats-phenom`; verify fixture replay covers host and faceted body values.
- [ ] 5.4 Update affected behavior documents and regenerate `documentation/005-status.md`; verify docs parity and source listing JSON contract remain unchanged.
0
## 6. Health classification and audit reporting

- [ ] 6.1 Populate `SourceReport.retries` and add report rows for robots skips and breaker-open skips in `src/engine/pipeline.rs`; verify scripted tests show those rows and distinct merged totals.
- [ ] 6.2 Add allowlisted aggregation and rendering in `src/metrics/mod.rs` with scripted offline tests; verify no address, description, body, query string, raw header, or credential appears in a report.
- [ ] 6.3 Add the opt-in audit command in `src/cli/mod.rs`, `src/cli/health.rs`, and `src/main.rs` with stdout report and stderr progress separation; verify CLI contract tests cover unknown source, partial status, report path, and unchanged checkpoint state.
- [ ] 6.4 Migrate `tests/live/harvest.rs` to the shared report type, drop address retention, and sanitize detail; verify ignored live tests compile with the normal gates.
- [ ] 6.5 Document the audit command, taxonomy, privacy boundary, and CI isolation in `documentation/003-cli-reference.md`, `006-architecture.md`, `014-testing.md`, `015-security.md`, and `tests/live/README.md`; verify docs parity passes.
0
## 7. Documentation drift and deferred sources

- [ ] 7.1 Add offline parity that checks the canonical `Health:` line in `documentation/scrapers/` against manifest health; verify drift fails with source and both values.
- [ ] 7.2 Record explicit reasons for challenged, credential-only, environment-only, and unredeemable sources in their behavior documents; verify no new bypass behavior appears and all documents exist.
- [ ] 7.3 Regenerate `documentation/005-status.md` from the registry; verify generated status matches every manifest state.
0
## 8. Integration verification

- [ ] 8.1 Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo doc --no-deps`, and `cargo test --locked`; verify all pass with networking disabled.
- [ ] 8.2 Run `openspec status --change expand-source-coverage` and `openspec validate expand-source-coverage --strict`; verify the change is ready for archive.
- [ ] 8.3 Search the change and repository artifacts for reference project names or downstream product names; verify none appear in scrappy artifacts.
0
## Workflow follow-up

- Archive the change after the project review requirements are satisfied.
- Verify the archived result.

