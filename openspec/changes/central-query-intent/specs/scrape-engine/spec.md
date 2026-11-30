# Spec Delta: scrape-engine

## ADDED Requirements

### Requirement: Query-aware request construction

The engine SHALL use normalized query intent when rendering source requests and SHALL apply local classification to fetched records for sources whose response does not honor the request term.

#### Scenario: Term-driven request uses user term
- **GIVEN** a source with a declared term slot and a query intent with one term
- **WHEN** the source request is built
- **THEN** the rendered request contains the user term

#### Scenario: Fixed feed is filtered locally
- **GIVEN** a fixed feed that ignores request terms and a query intent with one term
- **WHEN** records are converted
- **THEN** records that do not match the term locally are skipped

### Requirement: Effective source cap

The effective source cap SHALL be the minimum of the global run cap, the source result ceiling, and an absolute engine ceiling. The cap SHALL be visible in a terminal summary.

#### Scenario: Source ceiling limits output
- **GIVEN** a source ceiling lower than the global cap
- **WHEN** the source produces more records than its ceiling
- **THEN** emission stops at the source ceiling with a cap-reached reason

#### Scenario: Global cap limits output
- **GIVEN** a global cap lower than the source ceiling
- **WHEN** the run spans several sources
- **THEN** total emission does not exceed the global cap

#### Scenario: Zero cap is invalid
- **GIVEN** a source ceiling of zero or a global cap of zero
- **WHEN** a run starts
- **THEN** validation fails before any request is sent

### Requirement: Incremental final emission

The engine SHALL emit each fully enriched and deduplicated record as soon as it is final, instead of waiting for all sources to finish.

#### Scenario: First source emits before second finishes
- **GIVEN** two selected sources where one returns immediately and the other is delayed
- **WHEN** the run is streamed to a consumer
- **THEN** final records from the first source are available before the second source completes

#### Scenario: Emitted record remains final
- **GIVEN** a consumer reads one emitted NDJSON line
- **WHEN** later sources are still running
- **THEN** the line contains final dedup, classification, email, and attribution fields

## MODIFIED Requirements

### Requirement: Runtime configuration handoff
The run engine SHALL accept a validated run-config document from the CLI as its single source of runtime settings. Explicit values in that document SHALL take precedence over file and environment layers. Search intent, source selection, result caps, limits, filters, dedup toggles, quality floor, verification settings, and resume state SHALL come from the resolved run-config. Generic search intent SHALL NOT be supplied through run flags.

#### Scenario: Run-config carries search intent
- **WHEN** a stdin run-config sets `search` to a software engineering term
- **THEN** the engine normalizes that term before building requests

#### Scenario: Config file carries search intent
- **WHEN** a layered config file sets `search` to a software engineering term and the stdin document omits it
- **THEN** the engine normalizes the config file term before building requests

#### Scenario: Run-config values drive the engine
- **WHEN** a stdin run-config sets a per-source result cap and dedup to false
- **THEN** the engine applies both values without consulting a lower-precedence layer

#### Scenario: Invalid run-config stops the engine
- **WHEN** run-config validation fails
- **THEN** no fetcher starts and no records are emitted
