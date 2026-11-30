# CLI reference

The command tree lives in src/cli/mod.rs. Every subcommand supports `--help` and
`--version`, and help output includes a copyable example. The current commands
are `run`, `validate`, `config` with its seven actions, `list-sources`,
`doctor` with `--fix`, the opt-in `audit`, `completion`, and `version`.

| Command | Options and behavior |
| --- | --- |
| `run` | `--source <id>` (repeatable), `--format ndjson\|json\|csv\|table`, `--stdin-config`, plus the shared flags. `table` is accepted by the parser but rejected by `run`; the default is `ndjson`. |
| `validate` | Resolve and validate config without fetching; prints `ok`. |
| `config` | Seven actions: `init --path <path> [--force]`, `show --path <path>`, `set --path <path> --key <key> --value <json>`, `unset --path <path> --key <key>`, `edit --path <path>`, `explain --key <key>`, and `schema [--enum <field>]`. |
| `list-sources` | `--format table\|json` and `--generate-status`, which rewrites documentation/005-status.md. |
| `doctor` | `--format text\|json` and `--fix`. |
| `audit` | `--source <id>` (repeatable), `--report <path>`. Runs selected sources once through the shared executor and writes a counts-only JSON report. |
| `completion` | Generates scripts for bash, zsh, fish, powershell, and elvish. |
| `version` | Prints the package version without loading config. |

Shared flags are `--config <path>` (repeatable; later files win) and
`--no-default-config`, which disables discovered files and environment values.
They apply to `run`, `validate`, `config explain`, `list-sources`, `audit`, and
`doctor`, but `config explain` reports the default layer because it takes no
config file. With `run --stdin-config`, the stdin JSON is the run-config layer
and explicit `--config` files are ignored.

Config resolution order is user $HOME/.config/scrappy/config.toml, project
`config.toml`, `SCRAPPY_*` environment values, repeated `--config` files in
order, then CLI values. See documentation/004-configuration.md. The command
contract is in
openspec/specs/cli-config/spec.md.

## Run progress and exit codes

`run` writes machine-readable progress events as NDJSON lines on stderr. Each
event has an `event` discriminator, a `run_id`, an optional `source_id`, and
`emitted` and `skipped` counters. A terminal event reports the final counts.
Human-readable diagnostics are separate non-JSON stderr lines, so a consumer
can distinguish them by attempting JSON parsing. stdout holds only the result
in the requested format. `run --stdin-config` always emits NDJSON on stdout.

In a streamed run, final job lines reach stdout as sources complete, so a
consumer sees early results while slower sources are still running. Each line
is written and flushed as one complete normalized job record after local
classification, deduplication, email extraction, scoring, and source
attribution. A duplicate URL contributed by a later source does not revise a
line that was already emitted. Progress, statistics, challenges, and failures
stay on stderr. An empty result produces no job lines and a terminal summary
event. The run command has no search, location, or per-source-result flags;
search intent and caps come from layered configuration or the stdin run-config
document.

Published exit codes are 0 for clean success, 1 for internal failure, 2 for
invalid usage or configuration, 3 for partial success with per-source
failures, 4 when challenges need attention, and 5 for cancellation. stdout
stays valid NDJSON for codes 0, 3, 4, and 5. The engine applies rate limits,
concurrency caps, result caps, robots policy, challenge backoff, and bounded
async retries before emitting each source.

## Source health audit

`audit` is opt-in and leaves resume state untouched. It calls the same
pipeline executor as `run` once for all selected sources, so global
concurrency, rate limits, retries, circuit breaking, robots policy, challenge
handling, and caps match a normal run. With no `--source`, it audits the whole
declared registry. The command does not read or write checkpoints.

stdout holds one JSON report with allowlisted source rows, totals, and domain
frequencies. stderr holds progress events and sanitized diagnostics. `--report
<path>` writes the same JSON to an operator-chosen file outside version
control. Unknown source ids exit 2 with empty stdout and a named diagnostic.
Per-source failures still produce a full report and exit 3. Challenges exit 4.

The report classifies each outcome as `public-working`, `credential-only`,
`route-repair`, `parser-or-adapter`, `challenge-only`, `environment`, `dead`,
`unredeemable`, or `unresolved`. These are report outcomes and leave the six
declared manifest health states unchanged. Rejected or unregistered source ids
fall back to `unresolved`. Retry counts, robots skips, and breaker-open skips
appear as their own rows. Per-source emitted counts are summed separately from
the merged run total.

Report fields are an allowlist: source id, registry family, declared health,
classification, outcome, HTTP status, request and page counts, retries, raw
and emitted counts, skipped counts, bytes, elapsed time, an allowlisted stop
token, and aggregate company or email domains. Addresses, descriptions, bodies,
URL queries, raw headers, credential values, and free-form failure text never
reach the report.
