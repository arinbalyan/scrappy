# findwork

Source id: findwork
Family: keyed
Health: keyed
Endpoint: GET https://findwork.dev/api/jobs/?search=...&location=...&sort_by=relevance with an authorization header
Parser: json
Fetcher: plain
Pagination: declared cursor:next, but the current executor reads a token from next and renders it as a query cursor. FindWork returns an absolute URL in next, so only the first page is fetched. A cursor:url:next executor is needed for multi-page collection.
Rate: 170 requests per minute
Concurrency: 1
Robots: allow credentialed API use within published quotas
Attribution: FindWork
Credentials: findwork_auth (name only)
Slugs: none

## Quirks

- The credential is sent as an authorization header with a named placeholder. No value is stored in the manifest, and no committed example contains credential material.
- Jobs live under results; titles come from role, companies from company_name, and descriptions from text.
- A null location or description normalizes to null, as shown in the second golden record.
- The old scraper followed absolute or relative next links and deduplicated by job id; cursor iteration stays in the fetcher layer.
- The frozen response has next as null, so the fixture covers a single page. A non-null next fixture is needed once URL-following pagination exists.

## Break and fix log

- 2026-11-26: Ported the credentialed API request with a synthetic response and golden records. The fixture value is a placeholder and carries no credential material.
- 2026-11-26: Corrected the request from an invented query parameter to the observed authorization header and added header rendering to the replay harness.
- 2026-11-29: Confirmed the next URL shape against the old implementation. Recorded the missing URL-following cursor executor instead of adding a token placeholder that cannot advance the API.
