# ats-ukg

Source id: ats-ukg
Family: ats
Health: requires_slug
Endpoint: POST https://{host}/{tenant}/JobBoard/{site}/JobBoardView/LoadSearchResults
Parser: JSON with opportunities envelope
Fetcher: plain
Rate: 30 requests per minute
Concurrency: 1
Pagination: page:2

## Behavior

- The selected seed supplies the public host, tenant code, and board id. The opportunities envelope holds postings.
- The seed posts JSON with an empty search text, a page placeholder, and a category facet. Page two follows the first request.
- URLs prefer applyUrl; fixtures carry explicit URLs where the historical code synthesized a detail URL from ID.
- Company prefers companyName and falls back to the slug. Description prefers description, then shortDescription.
- Location comes from the first entry of locations, falling back to the singular location object.

## Quirks

- Remote inference from formatted addresses and requisition numbers stays outside the adapter.
- The legacy slug route remains in the manifest for callers that supply a slug. The seeded board route is used by default.
- A composite seed can provide a tenant code, board id, host, and facets for a POST search request. Pagination detection reads the effective template, so a seeded page placeholder enables iteration.
- Seed request overrides use the same URL, header, and safe-value checks as the manifest request; seed values override legacy defaults and legacy values fill gaps.

## Break and fix log
- 2026-11-30: Added a composite tenant and board tuple with a faceted POST body and page pagination. Fixture replay renders the frozen host, tenant, board, facet, and page offline.
- 2026-11-27: Live validation returned HTTP 404 with the example slug. The source remains requires_slug and needs an active board slug for a meaningful probe.

- 2026-11-26: Ported the tenant opportunity search with a slug manifest and synthetic fixture.
- 2026-11-26: Live probe of a historical tenant slug returned 404 HTML; health left at requires_slug because no active public tenant was confirmed.


## Adapter assessment 2026-11-27

- A public board needs a tenant code plus a board UUID and a POST search call, which the current single-seed GET manifest cannot represent.

## Composite tuple 2026-11-30

| Seed | Host | Tenant | Board id | Facet |
| --- | --- | --- | --- | --- |
| `ultipro-public-board` (default) | `recruiting.ultipro.com` | `QUE1003QSTX` | `5dcfdc99-74ef-40c7-803a-1e5bd5fefa87` | `category=engineering` |

The rendered request is POST https://recruiting.ultipro.com/QUE1003QSTX/JobBoard/5dcfdc99-74ef-40c7-803a-1e5bd5fefa87/JobBoardView/LoadSearchResults with body `{"searchText":"","page":1,"category":"engineering"}`. The frozen fixture in `tests/fixtures/ats-ukg/frozen.json` records these values. The tenant and board evidence is in `documentation/audits/slug-verification-2026-11-27.md`.
