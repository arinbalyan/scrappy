# Tasks

## 1. OpenSpec and baseline

- [x] 1.1 Create the `central-query-intent` change with proposal, capability deltas, design, and this task list; verify `openspec validate central-query-intent --strict`.
- [x] 1.2 Confirm the `query-intent` branch is based on `oculus` and the baseline gates pass; verify `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked -- --skip fetches_from_local_server`, and `cargo test --locked docs_parity`.

## 2. Central query intent

- [x] 2.1 Add a normalized query intent type and config handoff with fixture-free unit tests for scalar, array, and empty `search`; verify `cargo test --locked query_intent`.
- [x] 2.2 Bind normalized terms and location to declared source slots while reserving technical placeholders; verify adapter replay tests and `cargo test --locked source_adapters`.
- [x] 2.3 Document query normalization and slot binding in `documentation/004-configuration.md` and `documentation/006-architecture.md`; verify `cargo test --locked docs_parity`.

## 3. Local classification

- [x] 3.1 Add a versioned built-in tech taxonomy with family tokens and local accept or reject logic using user terms only; verify unit tests cover matching, rejection, and empty query.
- [x] 3.2 Add two-axis remote normalization with source enum, schema.org, description, location, title, and board-default precedence; verify unit tests cover hybrid, geography phrase, conflict, and remote-with-eligibility cases.
- [x] 3.3 Wire classification into record conversion before dedup and emission; verify offline replay goldens remain valid and skipped counts increase for non-tech records.
- [x] 3.4 Document taxonomy and remote policy in `documentation/006-architecture.md`, `007-email-extraction.md`, and affected `documentation/scrapers/` files; verify `cargo test --locked docs_parity`.

## 4. Source sets and caps

- [x] 4.1 Add central named source selection with `@tech`, duplicate collapse, unknown-set failure, and health exclusion; verify source selection tests.
- [x] 4.2 Add a positive source result ceiling and typed limits to manifests and compute effective caps from global and source ceilings; verify registry validation and cap tests.
- [x] 4.3 Update affected manifests and behavior documents without adding personal search defaults; verify `cargo test --locked docs_parity` and `cargo test --locked source_registry_contract`.

## 5. Incremental output

- [x] 5.1 Wire the existing stream writer into the run path so final records emit as sources complete; verify an offline scripted test observes early emission.
- [x] 5.2 Keep progress, stats, failures, and challenges on stderr; verify bridge contract tests confirm stdout remains job-only NDJSON.
- [x] 5.3 Document streaming behavior in `documentation/003-cli-reference.md`, `009-export-formats.md`, and `014-testing.md`; verify `cargo test --locked docs_parity`.

## 6. Query default migration

- [x] 6.1 Move non-semantic placeholder defaults to central technical defaults and strip semantic `query_defaults` from bundled manifests; verify no bundled manifest contains a semantic default.
- [x] 6.2 Remove the manifest `query_defaults` field only after bundled and custom fixture paths are migrated; verify registry and adapter tests pass.
- [x] 6.3 Refresh affected fixtures, generated status documents, and behavior logs; verify all four gates.

## 7. Live validation and review

- [x] 7.1 Run one opt-in live validation with a real software engineering search and record per-source jobs, emails, timings, and failures; verify stdout parses as NDJSON and stderr contains the report. Add count-only email fields to the shared audit report so per-source email stats can be recorded without retaining addresses.
- [x] 7.2 Compare live response counts with the earlier health sweep and record findings in the change report without naming external projects; verify the report contains no secret values and no addresses.
- [x] 7.3 Present results to the user for review before any merge to `oculus`; verify no merge occurs in this change.

## Workflow follow-up

- Archive the change only after the user approves the live results and any merge decision.
