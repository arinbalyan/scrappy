# careeronestop

Source id: careeronestop
Family: feeds_api
Health: stale
Endpoint: GET https://api.careeronestop.org/v1/jobsearch/anonymous/{search}/{location}/50/relevance/asc/0/25/0
Parser: JSON with Jobs envelope
Fetcher: plain
Rate: 30 requests per minute

## Behavior

- The anonymous job search route returns a Jobs envelope with flat Title, Company, URL, Location, and Description fields.
- Fixtures carry explicit URLs because the historical derived URL is outside the adapter.
- Search term and location substitute through query placeholders.

## Quirks

- The historical comment mentioned an API key, but the implemented route uses the anonymous user segment and sends no key.
- City and state are split from a flat location string in the historical scraper; the normalized record keeps the flat value.

## Break and fix log
- 2026-11-27: Endpoint research returned no verified replacement for the anonymous job search route. The probe failure was a host resolution error, so the manifest URL and working health stay unchanged. Re-probe from an unrestricted network before changing the endpoint.
- 2026-11-27: Live validation could not reach the public API endpoint. Re-probe from an unrestricted network before changing health.

- 2026-11-26: Ported from historical behavior with a manifest and synthetic fixture.
- 2026-11-26: Live probe timed out after 20 seconds; health left at working because the endpoint may require regional access.


## Environment classification 2026-11-27

- The public API timed out in repeated probes. The source is marked stale pending a clean-egress re-probe.

## Deferred source reason 2026-11-30

Audit class: environment-only. A live probe failed before a job payload was
available, so the failure describes the test egress rather than a verified
route break. The manifest stays `stale`; no bypass is added. Evidence:
`documentation/audits/oculus-hardening-plan-2026-11-27.md`.
