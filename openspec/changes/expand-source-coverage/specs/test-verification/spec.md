# Spec Delta

## ADDED Requirements

### Requirement: Adaptive parser replay coverage
Normal offline tests SHALL replay fixtures for every new parser behavior through the real parser and adapter path. Parser-only edge cases SHALL have unit coverage, and end-to-end cases SHALL assert normalized golden records.

#### Scenario: Embedded JSON replay passes
- **WHEN** embedded JSON fixtures are replayed
- **THEN** each fixture produces its golden normalized record

#### Scenario: Default behavior is preserved
- **WHEN** an existing JSON fixture without new parser options is replayed
- **THEN** the golden record is unchanged from the prior contract

### Requirement: Composite seed replay coverage
Fixture replay SHALL cover composite seed rendering, seed request overrides, seed header overrides, and pagination detection on the effective template. Frozen descriptors SHALL match the effective rendered request.

#### Scenario: Seeded fixture replays
- **WHEN** a seeded source fixture is replayed
- **THEN** the request descriptor matches the merged request and the golden record matches the response

#### Scenario: Unsafe seed value fails offline
- **WHEN** a fixture declares a seed with an unsafe host value
- **THEN** validation fails in an offline test with no network request

### Requirement: Health classification coverage
Offline tests SHALL verify that each audit classification is assigned from a scripted outcome and that sensitive values are withheld from the report. Live network outcomes SHALL NOT be required for these tests.

#### Scenario: Scripted challenge is classified
- **WHEN** a scripted fetcher returns a challenge outcome
- **THEN** the audit report classifies it as challenge-only and omits response text

#### Scenario: Scripted email is counted only
- **WHEN** a scripted record contains an email address
- **THEN** the report contains a count and domain frequency without the address

### Requirement: Live validation stays opt-in
A live validation workflow SHALL be triggered manually and SHALL NOT be a dependency of normal CI. Normal tests and CI SHALL NOT pass the flag that runs ignored live suites.

#### Scenario: CI skips live tests
- **WHEN** normal CI runs
- **THEN** ignored live suites are not executed and no network request is made

#### Scenario: Manual workflow validates
- **WHEN** an operator triggers the live validation workflow
- **THEN** it bounds source selection and writes a counts-only report

### Requirement: Behavioral parity checks
Registry parity SHALL remain the source of truth for generated status documentation. Documentation parity SHALL verify the canonical tree, the five manifest families, six fixture files per source, and one behavior document per source. A canonical health line in a behavior document SHALL match the manifest health when present.

#### Scenario: Health line drifts
- **WHEN** a behavior document declares a health value that differs from its manifest
- **THEN** parity fails and names the source and both values

#### Scenario: New parsing module is added
- **WHEN** a new module file is added under the parsing tree
- **THEN** the canonical tree check includes it or fails with the missing path

### Requirement: Style and documentation gates
Normal CI SHALL run formatting, clippy with warnings denied, documentation generation, locked builds, and documentation parity checks before any change is merged. Rust edits SHALL follow the project ms-rust skill and keep the compliance marker current for fully compliant files.

#### Scenario: Style gate fails on warning
- **WHEN** clippy reports a warning in any target
- **THEN** CI fails with the warning and no merge is allowed

#### Scenario: Marker drift is detected
- **WHEN** a fully compliant Rust file omits the required compliance marker
- **THEN** the documentation or style gate fails and names the file


