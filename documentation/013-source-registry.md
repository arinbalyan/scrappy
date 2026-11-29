# Source registry

src/sources/mod.rs exposes manifest.rs, registry.rs, custom.rs, status.rs, and
status_doc.rs. registry::load walks src/sources/manifests/<family>/, with one
directory each for feeds_api, ats, html_static, html_rendered, and keyed.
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
and parser_options. These fields are unset in the bundled
src/sources/manifests/feeds_api/remoteok.toml and in older custom manifests,
which keep loading. src/sources/adapter.rs uses the manifest plus runtime
slug, credential, and query substitutions to build a validated
fetching::Request, then uses the selected parser to turn a fetched response
into normalized records. The adapter never calls the network and redacts
credentials from all diagnostics.

Request templates support `{{` and `}}` for literal JSON braces in header or
body templates. Substitution values reject whitespace so a manifest cannot
inject a second header or parameter through a placeholder.

`tests/source_registry_contract.rs` checks the built-in registry against its
supporting files. Each manifest must have a behavior document in
`documentation/scrapers/<source_id>.md`, a health state drawn from the declared
`Health` values, and a file under the directory for its declared family. Every
registered fixture set must contain the six canonical files listed in
`tests/fixtures/README.md`. Manifests may name credentials but must never carry
a credential value or secret.

## Hardening fields

- `query_defaults` supplies query substitutions when the caller does not provide them.
- `request_budget` caps requests for one source and defaults to 25.
- `retry_post` allows POST retries for APIs that document idempotent behavior.
- `pagination` accepts page, offset, cursor, URL cursor, and fanout forms. Repeated request URLs stop a source with `repeated_page`. URL cursors stop with `cross_origin_next` when an API returns a host outside the manifest.
