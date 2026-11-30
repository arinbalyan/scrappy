# ats-oracle

Source id: ats-oracle
Family: ats
Health: working
Endpoint: GET https://{slug}/hcmRestApi/resources/latest/recruitingCEJobRequisitions
Parser: JSON with items.0.requisitionList envelope
Fetcher: plain
Rate: 30 requests per minute
Concurrency: 1
Credentials: none
Slugs: ejwl.fa.us2.oraclecloud.com

## Behavior

- The seed supplies the full tenant host. The default site number, facets list, finder parameters, and requisition-list expansion are fixed in the manifest.
- The first items entry holds requisitionList. URLs prefer ExternalUrl and url; when both are absent, the parser appends Id to the fixed URL prefix for the configured seed.
- Company prefers EmployerName and falls back to the slug. Description is absent from the historical feed.

## Quirks

- A historical slug such as tenant-us was split into tenant.fa.us.oraclecloud.com; the manifest expects the complete host, including its region.
- Offset pagination, remote inference, and posting dates stay outside the adapter.

## Break and fix log
- 2026-11-30: Retained `ejwl.fa.us2.oraclecloud.com` as the only configured seed. The audited `jpmc.fa.oraclecloud.com` board returned 6,760 total jobs with five records on the audited page, but its requisition items omit ExternalUrl and url. The fixed `ejwl` URL prefix would therefore send `jpmc` records to the wrong tenant host, so `jpmc` remains deferred until a tenant-correct URL derivation is implemented. Evidence: `documentation/audits/slug-verification-2026-11-27.md`.
- 2026-11-27: Endpoint research found no verified replacement for the HCM recruiting requisitions route. The failure came from the example-co placeholder subdomain, so the slug placeholder and requires_slug stay unchanged. Re-probe with an active tenant subdomain before changing the URL.
- 2026-11-27: Live validation could not reach the example tenant host; the source stays requires_slug.

- 2026-11-26: Ported the recruiting requisitions feed with a slug manifest and synthetic fixture.
- 2026-11-26: Live probe of a historical tenant subdomain timed out; health left at requires_slug because no active public tenant was confirmed.


## Live seed verification

- 2026-11-27: direct probes returned 13,172 total jobs with five records on the page for `ejwl.fa.us2.oraclecloud.com` and 6,760 total jobs with five records on the page for `jpmc.fa.oraclecloud.com` when `expand=requisitionList` was present.
- 2026-11-27: verified live seed `ejwl.fa.us2.oraclecloud.com` through the manifest adapter, returning 100 records.
- The manifest now ships this verified seed and is declared working. Re-probe when the tenant board moves.
