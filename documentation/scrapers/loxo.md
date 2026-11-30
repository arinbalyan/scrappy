# loxo

Source id: loxo
Family: ats
Health: blocked
Endpoint: GET https://app.loxo.co/api/{slug}/jobs
Parser: JSON array or jobs envelope
Fetcher: plain
Rate: 30 requests per minute

## Behavior

- The tenant job API accepts a company slug in the path and returns an array or a jobs envelope.
- Fixtures carry explicit URLs because the historical derived URL is outside the adapter.

## Quirks

- The historical scraper used the search term directly as the tenant slug. The manifest uses the slug substitution.
- Structured location objects, compensation, and remote flags are outside the normalized record contract.

## Break and fix log
- 2026-11-27: The latest live sweep kept loxo in the blocked section. The
  tenant slug placeholder cannot produce a keyed probe; an active board slug
  is required before the path can be rechecked.
- 2026-11-27: Live validation returned HTTP 403, consistent with the blocked health. The run environment may restrict outbound hosts.

- 2026-11-26: Ported from historical behavior with a manifest and synthetic fixture.
- 2026-11-26: Live probe of a placeholder tenant returned HTTP 403; health changed to blocked.


## Viability classification 2026-11-27

- Class: blocked. No public tenant API or seed was found.

## Deferred source reason 2026-11-30

Audit class: unredeemable. HTTP 403 and the absence of a documented public
tenant API leave no verified route. The manifest stays `blocked`; no tenant
discovery or bypass is added. Evidence:
`documentation/audits/source-taxonomy-2026-11-27.md`.
