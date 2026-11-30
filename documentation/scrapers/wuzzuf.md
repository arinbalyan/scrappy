# wuzzuf

Source id: wuzzuf
Family: html_static
Health: blocked
Endpoint: GET https://wuzzuf.net/search/jobs/?q={query:term}
Parser: html with selectors
Fetcher: plain
Pagination: none
Rate: 10 requests per minute
Concurrency: 2
Robots: allow public search results
Attribution: Wuzzuf
Credentials: none
Slugs: none

## Behavior

- One search request returns static HTML; the old flow defaulted an empty term to software.
- The parser matches job-listing containers and reads the title and href from the job-title anchor, with company from a company-name span.
- The old flow paired global link and title matches by index and defaulted the company to Unknown Employer. The fixture uses aligned cards, so both flows produce the same records.

## Quirks

- /jobs/p/... URLs stay relative in normalized records.
- The old flow prefixing with the site base and its Wuzzuf Job title fallback are not reproduced by the parser.
- No browser or emulation profile is declared for the static search page.

## Break and fix log
- 2026-11-29: Relative card URLs now resolve to wuzzuf.net absolute links in
  emitted records through the shared adapter. The HTTP 403 challenge remains
  unchanged on the 2026-11-29 re-probe, which still returned HTTP 403.
- 2026-11-27: Selector and endpoint research returned no verified replacement for the static search markup. The 403 is treated as a challenge, so the manifest URL, selectors, and health stay as recorded. Re-probe from an unrestricted network before changing the search path.
- 2026-11-27: Live validation returned HTTP 403. The run environment may restrict outbound hosts; re-probe from an unrestricted network before changing health.

- 2026-11-26: Manifest, static search fixture, behavior doc, and offline replay recorded during the Tier 2 port.


## Live relabel 2026-11-27

- Live probe observed the endpoint as `blocked`. The manifest health was corrected to match the observed outcome.

## Deferred source reason 2026-11-30

Audit class: challenge-only. The static search page returns HTTP 403 and no
alternate public markup has been verified. The manifest stays `blocked`; no
challenge bypass is added. Evidence:
`documentation/audits/source-taxonomy-2026-11-27.md`.
