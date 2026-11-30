# themuse

Source id: themuse
Family: feeds_api
Health: stale
Endpoint: GET https://www.themuse.com/api/public/jobs?page=0&descending=true
Parser: json with `results` envelope
Fetcher: plain
Credentials: none
Rate: 20 requests per minute
Concurrency: 2
Robots: allow
Attribution: The Muse

## Quirks

- Nested company and location objects are flattened through dotted aliases.
- Client-side category filtering from the historical source is outside this adapter.

## Break and fix log
- 2026-11-27: Endpoint research returned no verified replacement for the public jobs API path. The 403 is treated as a challenge, so the manifest URL and health stay as recorded. Re-probe from an unrestricted network before changing the endpoint.
- 2026-11-27: Live validation returned HTTP 403. The run environment may restrict outbound hosts; re-probe from an unrestricted network before changing health.

- 2026-11-26: Ported from historical behavior into the manifest adapter with synthetic fixtures.


## Live validation

- 2026-11-26: GET returned HTTP 403 with a challenge page from the test network; manifest stays `working` from historical evidence and offline replay.

## Live relabel 2026-11-27

- Live probe observed the endpoint as `stale`. The manifest health was corrected to match the observed outcome.

## Deferred source reason 2026-11-30

Audit class: environment-only. The public API path answers HTTP 403 from the
test egress and no verified replacement route is recorded. The manifest stays
`stale`; no challenge bypass is added. Evidence:
`documentation/audits/source-taxonomy-2026-11-27.md`.
