# Proposal

## Why

The scraper has no manifest for a large public job board that previously returned high job and address counts. Live probes confirmed its credentialed search endpoint is reachable, while its plain HTML search rejects requests. The remaining gap is request building: multi-word search phrases are rejected by the shared substitution validator, which was designed for URLs and headers.

## What Changes

- Add a body-only JSON string placeholder namespace that JSON-escapes multi-word values without relaxing URL or header validation.
- Bind normalized search terms to that placeholder so GraphQL-style bodies receive the configured phrase.
- Register the credentialed search source with a keyed manifest, synthetic six-file fixture set, offline replay, and per-source behavior document.
- Store the credential in a local, ignored secrets file and document the environment-variable override. No credential value enters the repository.

## Capabilities

### New Capabilities

None. The source is an instance of existing registry behavior.

### Modified Capabilities

- source-registry: request template rendering gains a body-only JSON string placeholder with escaping, while URL and header substitution safety stays unchanged.

## Impact

- src/sources/adapter.rs and its unit tests.
- documentation/006-architecture.md and documentation/013-source-registry.md.
- One new manifest under src/sources/manifests/keyed/.
- One fixture set under tests/fixtures/, one replay test, and one behavior document under documentation/scrapers/.
- Local ignored .config/secrets plus .gitignore and security documentation. No dependency or CLI surface changes.
