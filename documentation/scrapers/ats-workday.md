# ats-workday

Source id: ats-workday
Family: ats
Health: requires_slug
Endpoint: POST https://{slug}.wd5.myworkdayjobs.com/wday/cxs/{slug}/External/jobs
Parser: JSON with jobPostings envelope
Fetcher: plain
Rate: 30 requests per minute
Concurrency: 1

## Behavior

- The seed supplies both the tenant subdomain and site path in the URL.
- The request posts a fixed JSON body with limit 20, offset 0, and empty search text.
- The jobPostings envelope holds postings. Fixtures carry explicit URLs and company values because the historical code composed them from externalPath and the tenant.
- Location comes from locationsText; company comes from the slug.

## Quirks

- Multi-token seeds for alternate WD numbers and sites stay outside the manifest; the default is wd5 and External.
- A composite seed supplies tenant and site values for the POST URL, and host placeholders for regional endpoints. Facet values render in a seeded request body with doubled JSON braces.
- Seed request options can override the method and headers. Seed headers win on collision, and derived parser headers are applied first.
- Offset pagination and regex extraction of job IDs stay outside the adapter.

## Break and fix log

- 2026-11-29: Live shared-executor probe returned 20 records in one request from the NVIDIA tuple.
- 2026-11-27: Live validation returned HTTP 422 with no `jobPostings` envelope. The endpoint needs a corrected tenant path and request shape.

- 2026-11-26: Ported the tenant job search POST with a slug manifest and synthetic fixture.
- 2026-11-26: Live POST probe of a public tenant returned HTTP 200 with 342 job postings; health left at requires_slug because the tenant and site are supplied by the caller.


## Adapter assessment 2026-11-27

- A public board needs a full tenant, data-centre, and career-site tuple plus a POST body. The current single-seed GET manifest cannot represent it.

## Composite tenant adapter 2026-11-27

- The manifest now carries `tenant` and `site` fields and builds the Workday CXS URL from them.
- The NVIDIA tuple `nvidia / NVIDIAExternalCareerSite` returned a live POST response with `total: 2000` in the earlier endpoint probe.
- The Salesforce tuple `salesforce.wd12 / External_Career_Site` is recorded from the dated public research in `documentation/audits/slug-verification-2026-11-27.md`. A fresh Salesforce probe was not possible because escalated network approval was unavailable.
- Test replay uses the NVIDIA tuple and a synthetic response.
