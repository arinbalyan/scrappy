# Architecture

src/main.rs is a thin entry point. src/lib.rs exposes cli, config, sources,
fetching, parsing, engine, output, security, checkpoint, and metrics modules.
Each subsystem is a directory with a mod.rs root. src/config holds schema and
resolution in mod.rs and file editing in file.rs. src/sources holds the
manifest schema in manifest.rs, the loader in registry.rs, and manifests in
src/sources/manifests/<family>/. src/engine/contract.rs owns the runtime
bridge contract for streams, exit codes, and stdin run config. Integration
tests use directory targets under tests/cli_contract and tests/bridge_contract,
declared in Cargo.toml. Fixtures live in tests/fixtures/<source_id>/ and
behavior docs in documentation/scrapers/<source_id>.md. Empty directories keep
a short README. The canonical tree is recorded in
openspec/changes/archive/2026-11-27-oculus-foundation/design.md.

For feeds_api sources, src/sources/adapter.rs joins manifest.rs with fetching
and parsing. A caller supplies runtime substitutions (slug, host, facet,
tenant, site, named credential, or query value), and build_request expands
placeholders in the manifest `request` URL, header values, and body into a
validated fetching::Request. A selected composite seed contributes host,
facet, tenant, site, slug, and request overrides through the same adapter
path. `EffectiveRequest` merges the seed with legacy defaults before
rendering, and build_effective_request applies URL validation, header policy,
and safe-value checks to that merged request. A
literal brace is written twice in a template, so a doubled pair becomes one
brace after substitution. This keeps JSON request bodies declarative.
The adapter defaults `accept` to JSON for JSON sources, RSS media types for
RSS sources, and HTML media types for HTML sources. A manifest header with
the same name overrides the default. The caller fetches that
request, then parse_response turns the bounded fetching::Response into
parsing::Record values. The adapter performs no network I/O and never places
credential values or substitution values in error messages. Manifest fields
request_template, field_aliases, selectors, seeds, and parser_options are
optional; older manifests without them continue to load. The engine passes
the effective template to pagination detection instead of the raw manifest
request. tests/source_adapters.rs and the frozen sets under tests/fixtures/
cover this path offline.

Query intent is built once from the resolved config in
src/config/query_intent.rs and passed through `RunInput`. The adapter binds
terms to declared term slots such as `keywords`, `term`, `search`, and `q`,
and binds location to `where`, `location`, `l`, and `city`. Pagination, scope,
limit, locale, country, and cursor slots stay reserved for technical values.
Callers and seeds keep precedence. Non-semantic placeholders without a caller
value receive a central technical default from src/sources/adapter.rs: page,
pageno, and pn start at 1, offset at 0, limit at 100, pagesize, per_page,
results_per_page, and count at 50, and cursor is empty. Pagination overwrites
the page, offset, and cursor slots on later requests. Source manifests carry no
semantic defaults, so an empty query produces no role or location term and a
legacy `[query_defaults]` table fails validation with the source id and keys.
A source with no declared term slot is left unchanged; fixed feeds are filtered
later by local classification.
See documentation/004-configuration.md and
openspec/changes/central-query-intent/specs/query-intent/spec.md.

Local classification runs in src/engine/classification.rs before deduplication
and emission. It uses the versioned tech taxonomy in `TECH_FAMILIES` for
diagnostics and ranking. Acceptance uses the user's query terms first, then
role tokens such as `software engineer` and `ai engineer` as a recall fallback.
Obvious non-technical titles are rejected. An empty query disables the
accept/reject gate, so golden replays keep their original output. Rejected
records increment `skipped_classification` on the source report.

Workplace mode and candidate eligibility are separate axes. The source
workplace enum from `workplaceType`, `jobLocationType`, and `telecommute`
outweighs the source-level remote flag. Description and location text then
contribute hybrid, onsite, or remote evidence, while `international`, `global`,
`worldwide`, `anywhere`, and country phrases populate eligibility without
proving remote work. Conflicting evidence becomes `mixed`. The emitted remote
flag is `true` only for `remote`, `false` only for `onsite`, and `null` for
hybrid, mixed, and unknown states. Each source emits one sanitized
`job.classified` event on stderr with family, workplace, and eligibility
counters, and no raw description text. tests/local_classification.rs covers
the offline path.

Two parser options cover common feed shapes. default_company_path reads a
company name from the envelope when job objects omit it, as in public Workable
widget JSON. creator reads dc:creator from each RSS item as a company fallback;
a company prefix in the title wins. CDATA values and names ending at an HTML
entity, such as `AT&T`, are supported. Bare JSON arrays use the same
default_company_path aliases through field aliases. Configurable selectors may
match the item node itself, which keeps a linked card and its URL on the same
element.

JSON records do not need a company field to be kept. When no configured
alias or default_company_path value resolves, the parser uses "unknown" as the
company instead of rejecting the record. Embedded JSON records follow the
same rule.

Parser dispatch stays with the adapter. src/parsing/embedded.rs locates JSON in
script elements by identifier or data attribute, and locates assignment blobs
by an identifier followed by an equals sign. Candidates are tried in document
order until one parses. src/parsing/json.rs keeps field mapping and delegates
blob location and bounded reads. src/parsing/jsonld.rs accepts JobPosting types
as strings, arrays, or Schema.org IRIs, traverses nested objects and graphs,
maps hiring organization, location, date, salary, and apply fields, and skips
malformed blocks. src/parsing/html_fragment.rs converts marked JSON fields from
markup to text, decodes entities, removes script and style content, and keeps
line breaks; unmarked fields stay verbatim. src/parsing/html.rs tries selector
text before configured attributes in declared order, and manifest validation
rejects unknown field names. Manifest aliases override inferred field values.
The adapter parses a JSON document once and shares the value with mapping, so
a fixture replays through a single document parse. Embedded JSON and JSON-LD
blobs are separate documents and are each parsed once.

src/parsing/bounded.rs enforces ParseLimits while reading untrusted data. The
defaults cap results at 1000 records, fields at 64 KiB, each response at the
16 MiB fetching ceiling, and JSON nesting at 64 levels. An item over the byte
ceiling, invalid UTF-8, or a deeply nested value yields a sanitized diagnostic
with no response text. A record cap yields a partial result with a stop reason
through parse_response_bounded; parse_response keeps the record-only contract
for existing callers. Truncation stops at a UTF-8 boundary. These budgets keep
ordinary fixtures unchanged while bounding allocation and output. Parser
errors never include raw response text, addresses, or credential values.

tests/docs_parity.rs checks the canonical tree from design.md: crate metadata,
the skill file, all 16 numbered documents, subsystem modules, five manifest
families, directory test targets, and each registered source's fixture set and
behavior document. A fixture set includes request.json, request.template.json,
response.body, headers.json, frozen.json, and golden.ndjson. A missing
manifest family directory fails the parity check.

The engine reserves each request through src/engine/governor.rs. Every source
gets its own governor token bucket and tokio semaphore, so one source never
consumes another source's rate or concurrency budget. Rates come from manifest
limits and config overrides in requests per minute. Registering a source with
a zero rate or zero concurrency is rejected. The global kill switch stops all
sources, including requests already waiting on a rate or concurrency slot.
Kill-switch cancellation is checked before and after each wait, so no request
starts after the switch is activated.

Retries live in src/engine/retry.rs and apply only to idempotent requests.
Each attempt is classified as retryable, permanent, or throttled. Permanent
errors are never retried. Retryable errors wait with capped exponential
backoff plus jitter from a caller-supplied source. Throttled responses use a
parsed Retry-After delay when present, capped at the same maximum. A cancel
token interrupts any wait promptly, including an oversized Retry-After, and
no further attempt is started after cancellation.

Challenge detection is shared by the plain, emulated, and browser fetchers
through src/engine/challenge.rs. It classifies Cloudflare, `DataDome`,
captcha, and JavaScript-required pages, and records only a scrubbed evidence
sample with no query strings or long tokens. src/engine/breaker.rs keeps one
circuit breaker per source. Repeated challenge or failure responses open that
source only, and a successful response clears its failures. A cooldown allows
a stopped source to be tried again later.

Result caps live in src/engine/limits.rs. A source's effective cap is the
smaller of its per-source cap and the global cap, so a larger per-source cap
cannot raise the global cap. When fail-open is enabled, a failed source does
not stop the run; its sanitized diagnostic appears in the terminal summary
along with emitted, skipped, and resolved cap counts. Unknown sources still
fail the run.

## Source health audit

src/cli/health.rs implements the opt-in `audit` command on top of the same
pipeline::run entry point used by `run`. One invocation selects all requested
sources and executes them once through one shared RunInput, so rate limits,
global concurrency, retries, breakers, robots policy, challenge handling, and
caps follow the same executor policy as a normal run. The command never calls
the checkpoint module, so resume state stays untouched.

src/metrics/mod.rs owns the report types and aggregation. Start with the
pipeline's terminal RunSummary and emitted jobs, then derive an AuditReport
from an allowlist of counters, declared registry metadata, and aggregate
company or email domains. Untrusted stop reasons are mapped to a closed token
set, and unregistered source ids are reported as unresolved. Per-source
emitted counts are summed separately from the merged run total.
Email mentions, jobs with emails, and distinct email domains are count-only
fields. Addresses and job text never enter the report.

The command writes one JSON report to stdout and sanitized progress and
diagnostics to stderr. An optional `--report` path receives the same JSON
bytes; it never receives progress text. Audit exits with the run exit-code
taxonomy: unknown sources are usage errors with empty stdout, per-source
failures produce a report and exit partial, and challenges exit with the
attention status. See documentation/003-cli-reference.md for the report
allowlist and documentation/015-security.md for the privacy boundary.

## Hardening changes 2026-11-27

- Pagination executes `page`, `offset`, and repeated-request guards with a default 25-request budget per source. A `request_budget` manifest key overrides the default.
- Governor permits are acquired per request. A global semaphore defaults to four in-flight requests, and each source keeps its own rate and concurrency budget.
- Retries classify 408, 425, 429, and 5xx responses, honor `Retry-After` in seconds or HTTP-date form, and use bounded jitter. GET, HEAD, and OPTIONS retry by default. POST retries only when `retry_post = true`.
- Plain fetches reuse one HTTP client per run and send `scrappy/0.1 (+https://github.com/arinbalyan/scrappy)` unless a manifest sets `user-agent`.
- Challenge detection requires HTML or WAF evidence, so JSON job payloads and ordinary listings are not classified as CAPTCHAs.
- Credentials resolve through one secret store from `SCRAPPY_<NAME>` and an optional `secrets_file`. Missing credentials produce a keyed outcome with zero requests.
- Body-only `{json:<name>}` placeholders encode a query term as a JSON string before request validation. URL and header templates reject that placeholder class.
- Output schema version 2 adds source job ids, salary bounds and currency, typed apply routes, and keeps `fetched_at` separate from `date_posted`.

## Final hardening additions

- Cursor pagination follows a configured JSON path and stops on a missing or repeated token. URL cursor pagination follows absolute URLs from that path, keeps requests on the manifest host, and stops on repeated or cross-origin URLs.
- Relative job, apply, and company URLs are resolved against the final response URL by the adapter before output validation. Absolute URLs and opaque identifiers stay unchanged; see openspec/changes/resolve-relative-job-urls/.
- Bounded fanout reads an id array, requests each item through `fanout_item`, and caps requests by batch and maximum ids.
- The live harvest calls the same pipeline executor as normal runs, so request counts, stop reasons, pagination, retries, and challenge handling match production.
- Optional `proxies` and `cookies` config values are wired into the plain fetcher. Proxy URLs are never logged, and the in-process cookie jar is per run.
- Workday uses composite `tenant` and `site` manifest fields with `{tenant}` and `{site}` request placeholders.
- Doctor reports a `network` check with DNS validation mode and the response body ceiling.
