# manatal

Source id: manatal
Family: ats
Health: stale
Endpoint: GET https://api.careers-page.com/open/v1/career-pages/{slug}/job-posts
Parser: JSON with items envelope
Fetcher: plain
Credentials: none
Slugs: manatal

## Behavior

- The open career page API requires a company slug before a request can be built.
- Title comes from position_name and URL prefers apply_url, then career_page_url, then url.
- Location prefers city, state, and country fields in order.
- Fixtures carry explicit URLs because the historical endpoint-derived URL is outside the adapter.

## Quirks

- The historical scraper read a next-page cursor. The manifest adapter has no cursor executor, so pagination remains none.
- Compensation, dates, departments, and job types are outside the normalized record contract.

## Break and fix log
- 2026-11-30: The former `api.manatal.com/open/v1/career-page/{slug}/jobs/` route returned 404. Replaced it with the audited `api.careers-page.com/open/v1/career-pages/{slug}/job-posts` route, changed the envelope from `results` to `items`, and refreshed the synthetic fixture. The route returned HTTP 200 with 40 total jobs and 20 items on page one. Evidence: `documentation/audits/slug-verification-2026-11-27.md`.
- 2026-11-27: Live validation returned HTTP 404 with the example slug. The source remains requires_slug and needs an active board slug for a meaningful probe.

- 2026-11-26: Ported from historical behavior with a slug manifest and synthetic fixture.
- 2026-11-26: Live probe returned HTTP 404 for the placeholder slug; health stays requires_slug.


## Viability classification 2026-11-27

- Class: stale. The corrected public API returns items, but current live records lack a canonical job URL. The synthetic fixture exercises the supported URL aliases offline.
