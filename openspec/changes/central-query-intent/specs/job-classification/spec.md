# Spec Delta: job-classification

## Purpose

Classify fetched records locally for tech relevance and workplace mode so static catalogs become useful search results and remote labels reflect evidence.

## ADDED Requirements

### Requirement: Local tech relevance gate

The system SHALL apply a local accept or reject decision to every record before deduplication and emission when the query intent contains terms.

#### Scenario: Matching title is accepted
- **GIVEN** a query intent with a software engineering term and a record whose title contains that term
- **WHEN** records are converted to jobs
- **THEN** the record is accepted

#### Scenario: Obvious non-tech title is rejected
- **GIVEN** a query intent with a software engineering term and a record with an obvious non-tech title
- **WHEN** records are converted to jobs
- **THEN** the record is rejected and counted as skipped

#### Scenario: No query terms disables the gate
- **GIVEN** a query intent with no terms
- **WHEN** records are converted to jobs
- **THEN** tech relevance is not used to reject records

### Requirement: Tech family logging

The system SHALL assign an accepted record a tech family and SHALL expose the deciding rule through sanitized structured telemetry.

#### Scenario: Accepted record names its family
- **GIVEN** an engineering record accepted by local classification
- **WHEN** the record is emitted
- **THEN** structured telemetry names the matched family without raw description text

### Requirement: Two-axis remote classification

The system SHALL classify workplace mode and candidate eligibility as separate axes and SHALL decide the final remote value from local evidence.

#### Scenario: Explicit workplace enum wins
- **GIVEN** a source workplace enum that says hybrid and location text that says remote
- **WHEN** remote classification runs
- **THEN** workplace mode is hybrid

#### Scenario: Geography phrase is not remote proof
- **GIVEN** a record whose only remote-like evidence is an international or global phrase
- **WHEN** remote classification runs
- **THEN** workplace mode is unknown and candidate eligibility records the geography phrase

#### Scenario: Conflicting evidence is mixed
- **GIVEN** a record whose location says remote but description requires office days
- **WHEN** remote classification runs
- **THEN** workplace mode is mixed

#### Scenario: Remote US role keeps eligibility
- **GIVEN** a record titled remote anywhere in the US
- **WHEN** remote classification runs
- **THEN** workplace mode is remote and candidate eligibility is country-specific

### Requirement: Upstream remote hints

The system SHALL treat an upstream remote filter as a recall hint and SHALL NOT let it override job-level local evidence.

#### Scenario: Upstream hint conflicts with job evidence
- **GIVEN** an upstream request filtered to remote and a record with explicit onsite evidence
- **WHEN** remote classification runs
- **THEN** the emitted workplace mode is onsite
