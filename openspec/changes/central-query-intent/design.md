# Design: central query intent

## Context

See `openspec/changes/central-query-intent/proposal.md` for motivation. `oculus` has 107 manifests, a typed config schema, a declarative adapter, an engine with limits and policy, and an unused streaming writer. `Config.search` is parsed but runtime values only receive semantic defaults from manifests. `RunInput` carries no normalized query intent. `select()` returns the whole registry when no ids are given, which includes keyed, blocked, stale, and slug-only sources.

All work is clean-room under GPL-3.0-or-later. No code, fixture, prompt, config, documentation, or branding is copied from earlier or sibling projects. No downstream product name appears in scrappy artifacts.

## Goals / Non-Goals

Goals:

- Make user search intent drive both upstream requests and local acceptance.
- Keep tech taxonomy, remote semantics, and named source sets out of source manifests.
- Preserve the current fetcher trait, parser boundaries, config precedence, and output schema.
- Enforce source-owned ceilings with a typed manifest model.
- Emit final records incrementally for a bridge consumer.

Non-goals:

- No CLI flags for personal search filters.
- No stealth evasion, WAF bypass, TLS impersonation, cookie replay, credential smuggling, or embedded secrets.
- No live validation in normal CI.
- No changes to the output record schema or license.

## Decisions

### 1. Normalize once, bind locally

The resolved `Config.search` becomes a central query intent with terms, optional location, remote intent, and job type. `src/main.rs` passes it in `RunInput`. `src/sources/adapter.rs` binds it to declared term and location slots. Parsing and fetching remain separate; the fetcher never interprets query semantics. Pagination, scope, and limit slots are reserved from semantic binding.

Alternative considered: bind terms directly from raw config strings at each source. Rejected because it duplicates normalization and makes fixed-feed classification inconsistent.

### 2. Two-stage taxonomy use

A versioned built-in taxonomy supplies high-recall expansion for upstream fanout and ranking. Local accept or reject uses the user's actual terms. A search for one narrow technology must not accept every software job because the taxonomy contains that family.

Alternative considered: reuse expansion for local acceptance. Rejected because it destroys precision.

### 3. Local remote evidence wins

Remote classification uses two axes: workplace mode and candidate eligibility. Source enums, schema.org telecommute fields, explicit description statements, location text, title text, and board defaults have descending precedence. Words such as international, global, worldwide, and anywhere are geography or footprint evidence for eligibility, not workplace mode proof. Conflicting signals become mixed or unknown. Upstream remote filters are recall hints only.

Alternative considered: expose a remote-only flag and trust upstream filters. Rejected because the old implementation proved that remote semantics vary by source.

### 4. Source sets are central registry data

`@tech` expands to healthy public feeds with high tech density plus broad remote feeds. It excludes keyed, blocked, stale, challenge-only, and slug-only sources. Explicit ids and sets can be combined; duplicates collapse. Unknown sets fail before any fetch.

Alternative considered: store source lists in user config. Rejected because this branch must stay useful without personal defaults and because health-based membership belongs with the registry.

### 5. Typed limits replace ad hoc result knobs

Manifests gain a positive source result ceiling and typed pagination metadata. The effective cap is the minimum of the global cap, source ceiling, and an absolute ceiling. Optional caps use a nonzero type with no zero sentinel. Stop reasons include cap reached, budget exhausted, empty page, and repeated page. Hidden parser caps are removed or derived from the effective cap.

Alternative considered: a per-source results CLI flag. Rejected because it mixes source policy with user intent.

### 6. Migrate query defaults away

Bind `Config.search` first, move non-semantic placeholders such as page and limit to central technical defaults, then strip semantic manifest defaults. A migration slice validates that no bundled manifest carries a semantic default. `reed` keeps its role-bearing slug as source-specific request shape because the role is encoded in its URL path.

Alternative considered: keep defaults in manifests and override them. Rejected because it leaves hidden personal behavior in source definitions.

### 7. Stream final records

Wire `src/output/stream.rs` into the run path. A source contributes records to a stream only after classification, dedup, scoring, and enrichment are complete. Stdout carries NDJSON job lines; stderr carries progress, stats, failures, and challenges.

Alternative considered: keep collecting all jobs then encode at the end. Rejected because a bridge consumer waits for the slowest source and cannot show early results.

### 8. Documentation and ms-rust gates are part of each slice

Load `.codex/skills/ms-rust/SKILL.md` and the applicable guidelines before each Rust edit. Keep source comments short. Put rationale, endpoint shapes, taxonomy policy, command notes, and runbooks in `documentation/` with repo-relative paths. Update `documentation/003-cli-reference.md`, `004-configuration.md`, `006-architecture.md`, `013-source-registry.md`, `014-testing.md`, generated `005-status.md`, and affected `documentation/scrapers/` documents in the slice that changes behavior.

Alternative considered: a final documentation sweep. Rejected because documentation parity failures cascade across slices.

### 9. Transport and build boundaries

Keep the existing default transport and musl release path. Browser rendering stays behind an opt-in feature. No new dependency is introduced by this change. Security boundaries from earlier work remain: structured secret redaction, no secret values in artifacts, DNS-resolved SSRF protection, per-source rate limits, challenge detection with backoff, and no credential-based access.

## Risks / Trade-offs

- Local classification can reject a valid niche role with unusual wording → keep family tokens broad, log the deciding rule, and allow an empty or no-term search to disable the gate.
- Two-axis remote classification can produce unknown for ambiguous records → prefer honest unknown and sanitized telemetry over false remote claims.
- Removing query defaults changes fixed-term runs → central query binding and the tech source set provide documented discovery behavior.
- Incremental emission changes run ordering → record order becomes source completion order, and each line remains final.
- Live validation depends on network conditions → keep it opt-in and report outcomes without relabeling manifest health.

## Migration Plan

1. Add central query intent and configuration handoff with tests.
2. Add local classification and remote normalization with offline fixtures.
3. Add source-set selection and source ceilings.
4. Wire incremental emission and verify stdout and stderr separation.
5. Remove semantic query defaults, refresh fixtures and docs, and run the four gates.
6. Run one opt-in live validation, compare response counts, and report results before any merge to `oculus`.

Rollback is a branch checkout or revert of each slice; no data migration or external state change is required.

## Open Questions

None. The user approved the design with the assumptions stated in the proposal and chat.
