# ats-workday

Source id: ats-workday
Family: ats
Health: working
Endpoint: POST https://{host}/wday/cxs/{tenant}/{site}/jobs
Parser: JSON with jobPostings envelope
Fetcher: plain
Rate: 30 requests per minute
Concurrency: 1
Pagination: offset:20:10

## Behavior

- The selected seed supplies the host, tenant code, and career-site path in the URL.
- The request posts a JSON body with limit 20, an offset placeholder, and empty search text.
- The first declared seed is used by default. The legacy slug, tenant, and site remain in the manifest for callers that supply them.
- The jobPostings envelope holds postings. Fixtures carry explicit URLs and company values because the historical code composed them from externalPath and the tenant.
- Location comes from locationsText; company comes from the slug.

## Quirks

- A seed supplies a complete host, tenant, and site tuple because the data-centre number and site path differ by tenant.
- The offset placeholder in the seeded body enables pagination detection through the effective request.
- Seed request options can override the method and headers. Seed headers win on collision, and derived parser headers are applied first.
- Regex extraction of job IDs stays outside the adapter.

## Composite tuples 2026-11-30

| Seed | Host | Tenant | Site |
| --- | --- | --- | --- |
| `nvidia-wd5` (default) | `nvidia.wd5.myworkdayjobs.com` | `nvidia` | `NVIDIAExternalCareerSite` |
| `salesforce-wd12` | `salesforce.wd12.myworkdayjobs.com` | `salesforce` | `External_Career_Site` |
| `target-wd5` | `target.wd5.myworkdayjobs.com` | `target` | `TargetCareers` |

The rendered default request is POST https://nvidia.wd5.myworkdayjobs.com/wday/cxs/nvidia/NVIDIAExternalCareerSite/jobs with body `{"appliedFacets":{},"limit":20,"offset":0,"searchText":""}`. Successive pages substitute offsets of 20, 40, and so on. The frozen fixture in `tests/fixtures/ats-workday/frozen.json` records the first tuple and zero offset. Evidence for all three tuples is in `documentation/audits/slug-verification-2026-11-27.md`.

## Break and fix log

- 2026-11-30: Added three ordered composite tuples and a paginated POST body. Fixture replay renders the frozen host, tenant, site, and offset offline.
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
