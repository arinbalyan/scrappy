# Spec Delta: output-contract

## ADDED Requirements

### Requirement: Incremental NDJSON records

Run output SHALL emit one final NDJSON job line per accepted record as soon as that record is ready. Progress, statistics, failures, and challenges SHALL go to stderr.

#### Scenario: Consumer reads a line early
- **WHEN** a slow source is still running while a fast source has emitted jobs
- **THEN** stdout contains complete NDJSON lines for the fast source jobs

#### Scenario: Stdout stays parseable
- **WHEN** a warning or challenge occurs during a streamed run
- **THEN** stdout remains a sequence of valid NDJSON job lines and stderr contains the diagnostic

#### Scenario: Empty result is valid
- **WHEN** no records are accepted during a streamed run
- **THEN** stdout contains no job lines and stderr contains the terminal summary
