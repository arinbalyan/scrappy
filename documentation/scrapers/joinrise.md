# joinrise

Source id: joinrise
Family: feeds_api
Health: stale
Endpoint: GET https://api.joinrise.ai/api/job/search?limit=25
Parser: JSON with field aliases
Fetcher: plain
Credentials: none
Rate: 20 requests per minute
Concurrency: 2
Robots: allow
Attribution: Joinrise

## Quirks

- Historical source read jobs from result.jobs with nested owner and breakdown fields; this port uses dotted aliases. Client-side filtering, compensation, and remote detection are outside this adapter.

## Break and fix log
- 2026-11-27: Endpoint research returned no verified replacement for the public search URL. The probe failure was a host resolution error, so the manifest URL and working health stay unchanged. Re-probe from an unrestricted network before changing the endpoint.
- 2026-11-27: Live validation could not reach the public search endpoint. Re-probe from an unrestricted network before changing health.

- 2026-11-26: Ported from historical behavior into the manifest adapter with synthetic fixtures.
- 2026-11-26: Live probe could not resolve the API host from this network; endpoint needs a retry from an unrestricted network.

## Environment classification 2026-11-27

- Two probes failed DNS resolution from the current environment. The source is marked stale pending a clean-egress re-probe.

## Deferred source reason 2026-11-30

Audit class: environment-only. A live probe failed before a job payload was
available, so the failure describes the test egress rather than a verified
route break. The manifest stays `stale`; no bypass is added. Evidence:
`documentation/audits/oculus-hardening-plan-2026-11-27.md`.
