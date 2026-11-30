# ats-trakstar

Source id: ats-trakstar
Family: ats
Health: working
Endpoint: GET https://{slug}.hire.trakstar.com/jobfeeds/{slug}
Parser: RSS
Fetcher: plain
Credentials: none
Slugs: whatfix101

## Behavior

- The public RSS feed requires a tenant slug before a request can be built.
- Titles come from item titles and URLs from item links. The feed host supplies the company in normalized records.
- Location and other optional fields remain outside the normalized RSS record contract.

## Quirks

- Compensation, remote flags, dates, departments, and job types are outside the normalized record contract.
- Boards without a configured seed are skipped; a search phrase is never used as a slug.

## Break and fix log
- 2026-11-30: Promoted `whatfix101`, whose audited RSS feed contained 27 jobs, and refreshed its offline fixture metadata. Removed the empty `ca852383` candidate and excluded the effectively stale `chargebee` board, whose last item was dated 2014. Evidence: `documentation/audits/slug-verification-2026-11-27.md`.
- 2026-11-27: Live validation returned HTTP 401 with the example slug. The source remains requires_slug and needs an active board slug for a meaningful probe.

- 2026-11-26: Ported from historical behavior with a slug manifest and synthetic fixture.
- 2026-11-26: Live probe returned HTTP 301 for the placeholder tenant; health stays requires_slug.


## Live seed verification

- 2026-11-27: `whatfix101` returned HTTP 200 with 27 RSS items; `chargebee` returned one item last dated 2014, and `ca852383` returned zero jobs.
- The route was corrected to the vendor's current public feed and the manifest is declared working.
