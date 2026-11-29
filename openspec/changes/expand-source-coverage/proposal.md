# Proposal

## Why

The clean-room rebuild on `oculus` has a stable core with 107 manifests, but a large share of known public job sources is still missing, stale, or blocked. Four independent reference audits found concrete coverage and behavior gaps. This change expands coverage without disturbing the working engine, keeps new behavior declarative where possible, and records a clean implementation path for the rest.

This is a planning-only proposal for the GPL-3.0-or-later `oculus` branch. The branch keeps inherited history with prior files removed, and the propose workflow writes no implementation and no `.gitignore` change. This proposal distinguishes observed behavior from the earlier implementation from new behavior designed here. The license boundary stays strict. No implementation code, fixture text, documentation, prompt, config file, or branding may be copied from the earlier implementation or from any sibling reference. All artifacts must be written fresh. Only the repository owner may make relicensing decisions, and no third-party code is assumed to be relicensed.

## What Changes

- Add low-risk feed and public JSON sources as manifests with fixtures and behavior documents.
- Add high-value ATS families and a larger seed set for slug-based sources through the existing manifest model.
- Add composite seed support for families whose request varies by host, tenant, site, or facets, using typed seed fields rather than ad hoc source code.
- Add parser upgrades for embedded JSON, JSON-LD, nested HTML inside JSON, attributes, and streaming bounded parsing of oversized responses.
- Repair declared stale sources where the observed route or field mapping has a concrete fix.
- Keep challenged, credential-gated, and genuinely unredeemable sources in explicit health categories with no bypass behavior.
- Add health verification workflows that classify sources by outcome and timing, with opt-in live probing kept outside normal CI.
- Add architecture documentation and ms-rust-aligned implementation guidance for each new behavior, with short source comments and repo-relative documentation links.
- No breaking change to the current CLI, output contract, config precedence, or fetcher separation is planned.

## Capabilities

### New Capabilities
- `source-onboarding`: Declarative onboarding of new feed, public JSON, and ATS sources with seed governance, fixture coverage, and documentation parity.
- `composite-seeds`: Typed seed variants for sources whose endpoint depends on multiple values such as host, tenant, site, and facets.
- `adaptive-parsing`: Parser selection and extraction for embedded JSON, JSON-LD, nested HTML, attributes, and bounded parsing of oversized responses.
- `source-health-auditing`: Opt-in live verification of source outcomes, record counts, timings, and non-identifying statistics.

### Modified Capabilities
- `source-registry`: The registry SHALL also accept composite seeds, explicit unredeemable and challenge classifications, and per-seed request overrides while preserving existing identifiers, health states, and parity checks.
- `test-verification`: Live verification SHALL support per-source timing and counts, oversized-response fixtures, and health classification without adding network calls to normal CI.

## Impact

Affected areas include `src/sources/manifests/` and `src/sources/manifest.rs`, parser modules under `src/parsing/`, engine policy and contract modules under `src/engine/`, fixture and documentation parity checks under `tests/` and CI, and `documentation/scrapers/`. The CLI command tree, global help and version behavior, NDJSON output, secret handling, SSRF protection, and fetcher trait boundaries stay intact. New third-party dependencies are avoided unless a typed parsing need cannot be met with the existing stack. Any future Rust edit follows the ms-rust skill and the project documentation rules.
