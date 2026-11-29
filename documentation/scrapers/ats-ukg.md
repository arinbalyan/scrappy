# ats-ukg

Source id: ats-ukg
Family: ats
Health: requires_slug
Endpoint: GET https://recruiting.ultipro.com/{slug}/OpportunitySearch
Parser: JSON with opportunities envelope
Fetcher: plain
Rate: 30 requests per minute
Concurrency: 1

## Behavior

- The tenant slug completes the URL. The opportunities envelope holds postings.
- URLs prefer applyUrl; fixtures carry explicit URLs where the historical code synthesized a detail URL from ID.
- Company prefers companyName and falls back to the slug. Description prefers description, then shortDescription.
- Location comes from the first entry of locations, falling back to the singular location object.

## Quirks

- Remote inference from formatted addresses and requisition numbers stays outside the adapter.
- Boards without a configured seed cannot build a URL and are skipped.
- A composite seed can provide a tenant code, board id, host, and facets for a POST search request. Pagination detection reads the effective template, so a seeded page placeholder enables iteration.
- Seed request overrides use the same URL, header, and safe-value checks as the manifest request; seed values override legacy defaults and legacy values fill gaps.

## Break and fix log
- 2026-11-27: Live validation returned HTTP 404 with the example slug. The source remains requires_slug and needs an active board slug for a meaningful probe.

- 2026-11-26: Ported the tenant opportunity search with a slug manifest and synthetic fixture.
- 2026-11-26: Live probe of a historical tenant slug returned 404 HTML; health left at requires_slug because no active public tenant was confirmed.


## Adapter assessment 2026-11-27

- A public board needs a tenant code plus a board UUID and a POST search call, which the current single-seed GET manifest cannot represent.
