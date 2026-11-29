# findwork

Source id: findwork
Family: keyed
Health: keyed
Endpoint: GET https://findwork.dev/api/jobs/?search=...&location=...&sort_by=relevance with an authorization header
Parser: json
Fetcher: plain
Pagination: cursor:url:next follows the absolute URL in next. Requests stay on the manifest host, and repeated or cross-origin URLs stop the source.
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
- The old scraper followed absolute or relative next links and deduplicated by job id; the URL cursor executor now follows absolute URLs with a request budget.
- The frozen response has next as null, so the fixture covers a single page. A non-null next fixture was not added because the live API needs a credentialed request.

## Break and fix log

- 2026-11-26: Ported the credentialed API request with a synthetic response and golden records. The fixture value is a placeholder and carries no credential material.
- 2026-11-26: Corrected the request from an invented query parameter to the observed authorization header and added header rendering to the replay harness.
- 2026-11-29: Confirmed the next URL shape against the old implementation and added cursor:url:next so FindWork can follow absolute next URLs within the same host and request budget.
