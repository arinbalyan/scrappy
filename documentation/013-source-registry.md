# Source registry

src/sources/mod.rs exposes manifest.rs, registry.rs, sets.rs, custom.rs,
status.rs, and status_doc.rs. registry::load walks
src/sources/manifests/<family>/, with one directory each for feeds_api, ats,
html_static, html_rendered, and keyed.
Commands that load the registry merge manifests from the documented user
config directory $HOME/.config/scrappy/sources, listed by custom::directory.
A custom manifest uses the built-in parser kinds and cannot shadow a built-in
source id. A registered source without a fixture set is reported as blocked
by `list-sources`.

documentation/005-status.md is generated from the registry and fixture sets by
`scrappy list-sources --generate-status`, which must be rerun from the scrappy
root after a manifest changes. It reports declared health and current
availability, not live probe results. Each source has a behavior document
in documentation/scrapers/<source_id>.md. Manifest validation and parity rules
are specified in
openspec/specs/source-registry/spec.md.

Manifests may optionally declare request_template, field_aliases, selectors,
parser_options, seeds, health_detail, and provenance. These fields are unset
in the bundled src/sources/manifests/feeds_api/remoteok.toml and in older
custom manifests, which keep loading. src/sources/adapter.rs uses the
manifest, the selected seed, and runtime slug, host, facet, tenant, site,
credential, and query substitutions to build a validated fetching::Request.
It then uses the selected parser to turn a fetched response into normalized
records. The adapter never calls the network and redacts credential values
and all substitution values from diagnostics.

Request templates support `{{` and `}}` for literal JSON braces in URL,
header, and body templates. A `{host}` placeholder renders the selected seed host,
and `{facet:<name>}` renders the named facet value. Substitution values reject
whitespace, braces, path separators, query delimiters, scheme prefixes,
traversal sequences, and other request delimiters. A manifest cannot inject
a second header or parameter through a placeholder.

Body templates also accept `{json:<name>}` placeholders. They insert a JSON
string value with escaping, so a search term can be passed as a GraphQL
variable without breaking the request document. These placeholders are
rejected in URL and header templates. The first configured search term binds
to the JSON slot named `what`.

## Named source sets

Source selection accepts explicit source ids and built-in sets that start with
`@`. `@tech` is the only built-in set. It expands to registered, health
`working` feeds with documented tech relevance, including hackernews,
remoteok, weworkremotely, and workingnomads. The membership list is central
registry policy in src/sources/sets.rs and never lives in a manifest.
Keyed, blocked, stale, challenge-only, tenant, site, and slug-only sources are
excluded. An explicit id is allowed even when a set would exclude it. Expanded
ids and explicit ids are deduplicated in request order. An unknown `@` set
fails selection before the registry resolves any source or a request is sent.
With no selectors, selection keeps the current behavior of using every
registered source.

## Result ceilings

A manifest may declare `result_ceiling` as a positive integer. Zero and
negative values fail manifest validation with the source id and field name.
The engine resolves the effective cap for each source as the minimum of the
global `max_results` config value, the source `result_ceiling`, and the
absolute ceiling of 1000 records in src/sources/manifest.rs. Unset caps use
the absolute ceiling, so older manifests keep loading. A zero `max_results`
fails before any source is fetched.

When a cap stops emission, the source report records `cap_reached` as its stop
reason and a `capped` outcome. Later sources are skipped with the same stop
reason once the global cap is spent. The terminal `run.completed` progress
event uses status `cap_reached` when a cap stopped emission, and `completed`
otherwise.

`tests/source_registry_contract.rs` checks the built-in registry against its
supporting files. Each manifest must have a behavior document in
`documentation/scrapers/<source_id>.md`, a health state drawn from the declared
`Health` values, and a file under the directory for its declared family. Every
registered fixture set must contain the six canonical files listed in
`tests/fixtures/README.md`. Manifests may name credentials but must never carry
a credential value or secret.

When a behavior document has a canonical `Health:` line, the offline parity
check requires it to match the manifest health. A mismatch fails with the
source id and both values. Deferred sources record a reason in a
`## Deferred source reason` section of their behavior document; the recorded
class is a report outcome and does not change manifest health.

## Optional metadata schema

All fields below are optional and default to empty. Version one remains the
only accepted schema version. Rationale and endpoint tables belong in
`documentation/scrapers/<source_id>.md`.

- `[[seeds]]` holds an ordered list with optional `id`, `slug`, `host`,
  `tenant`, `site`, `facets`, `request`, and `request_options` values. A seed
  must affect the request. `facets` is a map of lowercase names to values.
  `request_options` accepts `method`, `headers`, and `body`, using the same
  shape as top-level `request_options`.
- `[health_detail]` accepts a closed `reason` and an optional `evidence` path.
  Reasons are `verified`, `route_repair`, `parser_repair`, `credential_only`,
  `challenge`, `environment_only`, and `unredeemable`. Each reason is limited
  to compatible `Health` values. `challenge` requires `blocked` health; a
  `working` source cannot declare it.
- `[provenance]` accepts optional `observed`, `method`, and `evidence` fields.
  `observed` is an ISO 8601 date. Both `evidence` paths must start with
  `documentation/`, stay inside it, name an existing file, and avoid `..`.
- Seed values reject whitespace, braces, path separators, query delimiters,
  `scheme:` prefixes, at signs, colons, and traversal sequences. Diagnostics
  name the field without echoing the value.

## Seed precedence

The first declared seed is the default. A seed value overrides a legacy
default for the same field. A legacy default fills a field the seed omits. A
seed `request` replaces the manifest `request` only for that seed, and seed
headers win when a header name appears in both sets. Derived parser `accept`
headers are applied before seed overrides. The adapter applies these rules
in src/sources/adapter.rs through `EffectiveRequest` and
`build_effective_request`. Composite rendering, placeholder checks, header
validation, and policy checks operate on the effective request after merging.
Pagination detection in src/engine/pagination.rs inspects the effective
template, so a seed request that adds a `{query:page}` placeholder enables
page iteration. The frozen sets in tests/fixtures/composite-seed/ and
tests/fixtures/seed-override/ record the effective rendered request.

## Hardening fields

- Pagination, scope, limit, and cursor placeholders receive central technical
  defaults in src/sources/adapter.rs; callers and seeds keep precedence. Manifests
  carry no query defaults, and a legacy `[query_defaults]` table is rejected with
  the source id and every key name.
- `request_budget` caps requests for one source and defaults to 25.
- `result_ceiling` caps emitted records for one source and defaults to the
  absolute engine ceiling.
- `retry_post` allows POST retries for APIs that document idempotent behavior.
- `pagination` accepts page, offset, cursor, URL cursor, and fanout forms. Repeated request URLs stop a source with `repeated_page`. URL cursors stop with `cross_origin_next` when an API returns a host outside the manifest.
