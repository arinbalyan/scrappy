# Design

## Context

See proposal.md for motivation. The registry already validates manifests, loads credentials from the environment or an ignored secrets file, builds requests, and replays bounded fixtures through real adapters. The target source exposes a credentialed JSON POST search endpoint whose body carries a free-text query. Existing substitution validation rejects whitespace for every placeholder, which prevents multi-word phrases from reaching that body.

## Goals / Non-Goals

**Goals:**

- Let a manifest body carry a JSON-escaped search phrase without weakening URL or header checks.
- Register the source so a normal run can fetch it when the credential is present.
- Keep offline replay, fixture parity, behavior documentation, and secret handling consistent with existing gates.

**Non-Goals:**

- No cursor pagination, date, compensation, or workplace-attribute mapping in this change.
- No CLI flag or semantic defaults in source manifests.
- No changes to sibling projects or to the credential's original local clone.

## Decisions

- **Body-only placeholder namespace.** Add a JSON string placeholder resolved from query values and rendered with JSON string escaping. Alternative: relax the shared value check globally. Rejected because it would weaken SSRF and request-template safety for URLs and headers.
- **Binding through query intent.** Extend the existing term-slot binder with a JSON body slot so the first configured search term is used. Alternative: a source-specific CLI value. Rejected because config already owns search terms.
- **Manifest-only source.** The endpoint, headers, GraphQL body, parser aliases, rate, and concurrency live in one keyed manifest. Alternative: code-level adapter. Rejected because the registry already supports POST bodies and credential headers.
- **Single response page.** Use no pagination because the first request omits the cursor and a later cursor probe returned a validation error. Alternative: cursor pagination. Deferred until a correct first-request flow is designed.
- **Local secret file.** Write the credential to an ignored .config/secrets file with mode 600; SCRAPPY_INDEED_API_KEY overrides it. Alternative: export in every shell. Rejected because it does not survive restarts.

## Risks / Trade-offs

- Credential rotation or endpoint change requires a manifest or secrets-file update, so the behavior document records the endpoint, header, and failure signature.
- GraphQL response fields may drift, so fixtures freeze the current shape and the parser reads stable aliases.
- Only the first search term reaches a single request, documented as a known boundary; multiple terms still affect local classification.
- Real credentials must never enter fixtures, so replay uses a synthetic value and tests assert redaction.

## Migration Plan

No data migration. Add the manifest, fixtures, replay, and docs, then validate offline. Live validation reads the ignored secrets file. Rollback is a git revert of the change; the local secrets file remains outside the repository.
