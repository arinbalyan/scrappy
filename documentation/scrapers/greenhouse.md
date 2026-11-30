# greenhouse

Source id: greenhouse
Family: ats
Health: working
Endpoint: GET https://boards-api.greenhouse.io/v1/boards/{slug}/jobs?content=true
Parser: json
Fetcher: plain
Pagination: one request per seed slug; the jobs envelope holds all offers
Rate: 30 requests per minute
Concurrency: 1
Robots: allow public board endpoints; challenged or access-controlled boards are skipped
Attribution: Greenhouse
Credentials: none
Slugs: gitlab, stripe, figma, airbnb, vercel, databricks, spacex, andurilindustries

## Behavior

- The board slug completes the URL. Live payloads carry `company_name`, which is the first company alias; a missing value falls back to `company` in the record.
- `content=true` requests full job descriptions; the envelope is the jobs array.
- URLs come from absolute_url, with the board job path as the former fallback.
- Location text comes from the nested location name; a missing location stays null.
- Job identifiers, dates, departments, and worker counts from the prior scraper are outside the normalized record contract.

## Quirks

- Boards without a configured seed are skipped; a search phrase is never used as a slug.
- Composite seed values may supply a host, tenant, site, slug, or facets. The first declared seed is selected; its values override legacy defaults and legacy values fill gaps.
- A seed request override replaces the manifest request for that seed only, using the adapter's effective request path and safe-value checks.
- 429, 403, 401, and 404 responses are treated as failures for that seed and do not produce records.
- Description HTML is carried through in the fixture to preserve the prior content=true intent.

## Break and fix log
- 2026-11-30: Expanded the seed list with boards verified by the slug audit. Removed the example-co placeholder from the documentation; `notion` and `linear` remain excluded because they returned 404 on Greenhouse and use Ashby boards. Evidence: `documentation/audits/slug-verification-2026-11-27.md`.
- 2026-11-27: Live validation with the `gitlab` seed returned 243 records after adding `company_name` to the company aliases. The fixture keeps its synthetic `company` field, so offline golden records stay stable.
- 2026-11-27: Live validation returned HTTP 404 with the example slug. The source remains requires_slug and needs an active board slug for a meaningful probe.

- 2026-11-26: Ported the board JSON response with a slug manifest and synthetic fixture. The source stays requires_slug because a board slug must be supplied before a request can be built.

## Live seed verification

- 2026-11-27: direct probes returned `gitlab` 243, `stripe` 765, `figma` 141, `airbnb` 201, `vercel` 86, `databricks` 888, `spacex` 2,889, and `andurilindustries` 2,599 jobs. The 2026-11-29 inventory returned 244 for `gitlab`.
- 2026-11-27: verified live seed `gitlab` through the manifest adapter, returning 243 records.
- The manifest now ships this verified seed and is declared working. Re-probe when the tenant board moves.
