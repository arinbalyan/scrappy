# Indeed

Source id: indeed
Family: keyed
Health: keyed
Endpoint: POST https://apis.indeed.com/graphql
Parser: json
Fetcher: plain
Credentials: SCRAPPY_INDEED_API_KEY
Rate: 30 requests per minute
Concurrency: 1
Robots: allow credentialed job search API use within published quotas
Attribution: Indeed

## Request behavior

The manifest sends a GraphQL jobSearch query with what, limit, and sort
variables. The first configured search term is JSON-encoded into the
variables.what slot through the body-only {json:what} placeholder, so
quotes and backslashes stay valid JSON. Header and URL templates reject that
placeholder class. The credential is read from SCRAPPY_INDEED_API_KEY or the
optional local secrets file and sent in the indeed-api-key header.

The response envelope is data.jobSearch.results, and each item wraps the
real job object under job. Field aliases use dotted paths into that object.
The derived URL uses job.key with the public view-job prefix; a direct
recruit URL wins when present.

## Known quirks

- The source stays skipped until the credential is present in the secret store.
- Cursor pagination is deferred; one page of up to 100 results is requested.
- Only the first configured search term is bound to the GraphQL variable.
- Region headers are fixed to US and en-US in the manifest.
- Missing credential values are never rendered, logged, or placed in fixtures.

## Break and fix log

- 2026-11-30: Added the keyed source, GraphQL variable body substitution, synthetic replay fixtures, and offline golden records.
- 2026-11-30: Corrected the envelope to the result array, moved aliases under the job wrapper, and confirmed replay output matches golden records.
