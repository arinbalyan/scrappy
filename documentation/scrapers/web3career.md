# web3career

Source id: web3career
Family: feeds_api
Health: keyed
Endpoint: GET https://web3.career/api/v1/jobs?limit=25
Parser: JSON with field aliases
Fetcher: plain
Credentials: WEB3CAREER_API_TOKEN
Rate: 20 requests per minute
Concurrency: 2
Robots: allow
Attribution: Web3 Career

## Quirks

- Historical source required WEB3CAREER_API_TOKEN and accepted data or jobs envelopes; this port declares the credential name and reads the data envelope. Salary and remote fields are outside this adapter.

## Break and fix log

- 2026-11-27: Endpoint research returned no verified replacement for the assumed v1 jobs path. Health stays keyed because WEB3CAREER_API_TOKEN is mandatory; verify the path with a real token before changing the URL.
- 2026-11-26: Ported from historical behavior into the manifest adapter with synthetic fixtures.
- 2026-11-26: Live probe returned HTTP 404 for the assumed jobs path; endpoint needs correction before use.
- 2026-11-27: Live validation returned HTTP 404 for the assumed jobs path. Health is keyed because WEB3CAREER_API_TOKEN is required; the endpoint path still needs correction before a keyed probe can verify records.

## Deferred source reason 2026-11-30

Audit class: credential-only. WEB3CAREER_API_TOKEN is mandatory, and the
assumed v1 path still needs verification with a real token. The manifest stays
`keyed`; no credential value or bypass is added. Evidence:
`documentation/audits/source-taxonomy-2026-11-27.md`.
