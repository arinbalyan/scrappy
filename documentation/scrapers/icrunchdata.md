# icrunchdata

Source id: icrunchdata
Family: feeds_api
Health: blocked
Endpoint: GET https://icrunchdata.com/rss/
Parser: RSS with title pattern splitting
Fetcher: plain
Credentials: none
Rate: 20 requests per minute
Concurrency: 2
Robots: allow
Attribution: iCrunchData

## Quirks

- Historical source parsed RSS items with custom namespaced fields; this port splits the title into title and company.
- Client-side search filtering, date parsing, salary, and category are outside this adapter.
- The plain fetcher received a Cloudflare challenge page during live validation, so automated access is blocked.

## Break and fix log
- 2026-11-27: The latest live sweep kept icrunchdata in the blocked section
  with HTTP 403. The recorded Cloudflare challenge still applies; browser
  emulation has not been added, so health stays blocked.
- 2026-11-27: Live validation returned HTTP 403, consistent with the blocked health. The run environment may restrict outbound hosts.

- 2026-11-26: Ported from historical behavior into the manifest adapter with synthetic fixtures.
- 2026-11-26: Live probe returned a Cloudflare challenge; health changed to blocked.

## Deferred source reason 2026-11-30

Audit class: challenge-only. The RSS path returns a Cloudflare challenge to a
plain GET, so the feed cannot be read from public data. The manifest stays
`blocked`; browser emulation is not used as a challenge bypass. Evidence:
`documentation/audits/source-taxonomy-2026-11-27.md`.
