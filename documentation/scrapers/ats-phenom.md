# ats-phenom

Source id: ats-phenom
Family: ats
Health: stale
Endpoint: POST https://{host}/widgets (seeded), GET https://jobs.{slug}.com/api/jobs?offset=0&limit=25 (legacy fallback)
Parser: JSON with jobs envelope
Fetcher: plain
Credentials: none
Slugs: example-co (seed placeholder)

## Behavior

- The selected seed supplies an employer jobs host and a department facet. The legacy slug template remains in the manifest for callers that supply a slug.
- The seeded widget request posts a limit, offset, and department filter in JSON.
- The jobs envelope holds postings. Titles come from title and URLs from url, with applyUrl as the second choice.
- Company prefers companyName and falls back to the slug. Description prefers description, then shortDescription.
- Location aliases cover the city, state, and country of the location object, then the flat locationText value.
- Fixtures carry explicit URLs because the historical job detail URL was synthesized from the tenant and numeric id.
- Health is stale because the historical status report marks the seeded slugs as stale.

## Quirks

- Job ids and requisition ids, departments, categories, employment and workplace types, remote inference, posted dates, and meaningful-job checks are outside the normalized record contract.
- Multi-tenant fanout and the 100-job default are outside the adapter; the seeded widget request issues one call with offset 0.
- Boards without a configured tenant host cannot use the seeded route and need a caller-supplied slug for the legacy route.
- A composite seed supplies the tenant host and facet slices. Host and facet values are validated before substitution, and diagnostics name the placeholder without echoing the value.
- The first declared seed is selected. Its values override legacy defaults, legacy values fill gaps, and a seed request override applies only to that seed.

## Break and fix log
- 2026-11-30: Added a composite host tuple with facet slicing and a widget POST body. Fixture replay renders the frozen host and facet offline; health stays stale pending fresh proof for an active employer host.
- 2026-11-27: The latest live sweep kept ats-phenom in the stale section. The
  example tenant host is a placeholder, so the host failure does not confirm a
  source-side change.
- 2026-11-27: Endpoint research found no verified replacement for the jobs tenant API route. The failure came from the placeholder tenant host, so the slug template and stale health stay unchanged. Confirm the route with an active tenant before changing the URL.
- 2026-11-27: Live validation could not reach the example tenant host. The source remains stale and needs an active tenant seed for a meaningful probe.

- 2026-11-26: Ported the first page of the tenant job API with a slug manifest and synthetic fixture.
- 2026-11-26: Historical stale-slug report mapped to stale; no live probe was added.

## Viability classification 2026-11-27

- Class: stale. The vendor route uses employer domains and a POST widget API outside the manifest shape.

## Composite tuple 2026-11-30

| Seed | Host | Facet |
| --- | --- | --- |
| `employer-widget` (default) | `jobs.example-co.com` | `department=engineering` |

The rendered request is POST https://jobs.example-co.com/widgets with body `{"limit":25,"offset":0,"filters":{"department":"engineering"}}`. The frozen fixture in `tests/fixtures/ats-phenom/frozen.json` records the host and facet. The widget route and facet slicing evidence is in `documentation/audits/ats-slug-candidates.md`.
