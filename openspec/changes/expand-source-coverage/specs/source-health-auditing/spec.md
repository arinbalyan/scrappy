# Spec Delta

## Purpose

Defines an opt-in health auditing workflow that classifies source outcomes, timings, and counts through the same execution policy as a normal run. It gives operators a privacy-safe view of which public sources still work without making live network access part of normal tests.

## ADDED Requirements

### Requirement: Audit classification taxonomy
Live source outcomes SHALL be classified as public-working, credential-only, route-repair, parser-or-adapter, challenge-only, environment, dead, unredeemable, or unresolved. Manifest health states SHALL remain the six declared states, and a separate detail classification SHALL record the audit outcome without changing those states.

#### Scenario: Challenged source is classified
- **WHEN** a live probe returns a challenge page
- **THEN** the audit classifies the outcome as challenge-only and the manifest health stays blocked

#### Scenario: Environment failure is distinguished
- **WHEN** a probe fails because of local network conditions
- **THEN** the audit classifies the outcome as environment and does not relabel the source health

### Requirement: Audit uses production policy
An audit SHALL run selected sources through the same executor policy as a normal run, including rate limits, global concurrency, retries, circuit breaking, robots enforcement, challenge handling, and caps. A fresh limiter per source SHALL NOT be used.

#### Scenario: Global concurrency is shared
- **WHEN** an audit selects several sources
- **THEN** all selected sources share one global concurrency budget

#### Scenario: Retry policy matches a run
- **WHEN** a source returns a retryable status
- **THEN** the audit applies the same bounded retry and backoff policy as a normal run

### Requirement: Audit report contents
An audit report SHALL contain allowlisted fields only: source id, manifest family, declared health, audit classification, outcome, HTTP status, request and page counts, raw and emitted counts, skipped counts, bytes, elapsed time, retry count, stop reason, and aggregate domain counts. It SHALL NOT contain addresses, descriptions, response bodies, request URLs with queries, raw headers, credential values, or unrestricted failure text.

#### Scenario: Sensitive values are withheld
- **WHEN** a live record contains an email address and a description
- **THEN** the report contains only aggregate counts and domain frequency for that source

#### Scenario: Diagnostic text is sanitized
- **WHEN** a failure message contains a query string or token
- **THEN** the report redacts the value and limits the message length

### Requirement: Retry and skip accounting
The audit SHALL report retry attempts for each source. Robots policy skips and circuit-breaker-open skips SHALL appear as report rows so a sweep does not silently omit them. Per-source emitted counts SHALL be distinct from the merged run total.

#### Scenario: Skipped source appears in report
- **WHEN** a source is skipped because its robots policy disallows the request
- **THEN** the audit report includes a row with that outcome

#### Scenario: Merged total is separate
- **WHEN** several sources produce overlapping records
- **THEN** the report shows both the sum of per-source emitted counts and the merged total

### Requirement: Audit output and streams
An audit invocation SHALL keep machine-readable report output on stdout and human diagnostics on stderr. A report file path SHALL write the same report to a separate opt-in file. Audit SHALL NOT mutate checkpoint or resume state.

#### Scenario: Report file is written
- **WHEN** a caller supplies a report path
- **THEN** the report is written there and stdout contains no progress text

#### Scenario: Resume state is untouched
- **WHEN** an audit completes or fails
- **THEN** checkpoint state is unchanged and a subsequent run starts from its prior position

### Requirement: Audit exit behavior
Audit SHALL reuse the run exit-code taxonomy. Usage or configuration errors SHALL exit nonzero with empty stdout. Per-source failures SHALL produce a report and exit partial. Unknown sources SHALL exit nonzero.

#### Scenario: Unknown source is rejected
- **WHEN** an audit targets an unregistered source id
- **THEN** the command exits nonzero and names the source

#### Scenario: Partial sweep is reported
- **WHEN** one selected source fails while others succeed
- **THEN** the audit writes a report for all selected sources and exits with the partial status

### Requirement: Live validation isolation
Normal CI and normal tests SHALL NOT perform live audit requests. A live validation workflow SHALL be manually triggered only and SHALL use its own bounded source selection and rate limits.

#### Scenario: Normal test run stays offline
- **WHEN** the default test suite runs
- **THEN** no audit network request is made

#### Scenario: Manual validation runs
- **WHEN** an operator explicitly triggers the live validation workflow
- **THEN** the audit runs with bounded selection and produces a counts-only report

