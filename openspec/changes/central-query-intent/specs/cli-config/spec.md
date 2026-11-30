# Spec Delta: cli-config

## MODIFIED Requirements

### Requirement: Explicit subcommands
The binary SHALL expose `run`, `validate`, `config`, `list-sources`, `doctor`, `audit`, `completion`, and `version` subcommands. The `config` subcommand SHALL provide `init`, `show`, `set`, `unset`, `edit`, `explain`, and `schema` actions. The `doctor` subcommand SHALL provide a `fix` action. The `run` command SHALL accept only `--source`, `--config`, `--no-default-config`, `--stdin-config`, and `--format`.

#### Scenario: Help lists the full surface
- **WHEN** a user runs the binary with --help
- **THEN** every supported subcommand and global flag is shown with a short description and an example

#### Scenario: Version is available everywhere
- **WHEN** a user runs `scrappy --version` or `scrappy run --version`
- **THEN** the binary prints the version and exits zero without loading config

#### Scenario: Subcommand help is independent of config
- **WHEN** a user runs `scrappy <subcommand> --help` with a broken config file present
- **THEN** help is printed and no config is loaded

#### Scenario: Unknown subcommand fails
- **WHEN** a user supplies an unrecognized subcommand
- **THEN** the binary exits 2 and prints valid subcommands to stderr

#### Scenario: Shell completion is generated
- **WHEN** a user requests completion for a supported shell
- **THEN** the binary prints a completion script for that shell and an unsupported shell exits 2

#### Scenario: Run help has no personal search flags
- **WHEN** a user runs `scrappy run --help`
- **THEN** no search, location, recency, job-type, remote-only, results-wanted, profile, min-score, out, proxy, log-level, timeout, concurrency, or memory-cap flag is listed

### Requirement: Machine-separated output streams
stdout SHALL contain only the serialized result in the requested format. Logs, warnings, progress, and diagnostics SHALL go to stderr. A warning SHALL NOT corrupt stdout output. During a run, stdout SHALL contain only final NDJSON job lines and stderr SHALL carry progress, statistics, failures, and challenges.

#### Scenario: Warning does not corrupt stdout
- **WHEN** a constraint produces a warning during a run
- **THEN** stdout still parses as the requested format and the warning appears on stderr

#### Scenario: Empty result is valid output
- **WHEN** a run finds no jobs
- **THEN** stdout contains a valid empty result in the requested format

#### Scenario: Run progress stays on stderr
- **WHEN** a run emits jobs from several sources
- **THEN** stdout contains only job lines and progress appears on stderr
