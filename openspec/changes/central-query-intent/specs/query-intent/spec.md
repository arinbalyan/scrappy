# Spec Delta: query-intent

## Purpose

Normalize generic job search intent once and bind it to source request slots so sources receive useful terms without storing user defaults in manifests.

## ADDED Requirements

### Requirement: Central query normalization

The system SHALL normalize the resolved `search` value into one query intent containing terms, optional location, optional remote intent, and optional job type before any source request is built.

#### Scenario: Scalar search produces one term
- **GIVEN** a resolved config with `search` set to a single string
- **WHEN** the run builds its query intent
- **THEN** the intent contains that string as one term

#### Scenario: Array search preserves every term
- **GIVEN** a resolved config with `search` set to several strings
- **WHEN** the run builds its query intent
- **THEN** the intent contains every string in order

#### Scenario: Empty search is explicit
- **GIVEN** a resolved config with an empty search array and no semantic source defaults
- **WHEN** the run builds its query intent
- **THEN** the intent has no terms and no source receives a semantic term by default

### Requirement: Source slot binding

The system SHALL bind query terms and location only to slots that a source declares for those purposes and SHALL reserve pagination, scope, and limit slots from semantic binding.

#### Scenario: Term slot receives user term
- **GIVEN** a source declares `keywords` as a term slot and the query intent has one term
- **WHEN** the request is rendered
- **THEN** the `keywords` slot contains the user term

#### Scenario: Reserved slot is not overwritten
- **GIVEN** a template contains a `page` slot and the query intent has terms
- **WHEN** semantic binding runs
- **THEN** the `page` value remains its technical value

#### Scenario: Source without a term slot is unchanged
- **GIVEN** a fixed-feed source with no term slot and a query intent with terms
- **WHEN** the request is rendered
- **THEN** no semantic term is injected into the request

### Requirement: Central tech taxonomy

The system SHALL keep a versioned built-in tech taxonomy separate from source manifests and SHALL use it for upstream fanout and ranking expansion only.

#### Scenario: Built-in taxonomy exists without manifest defaults
- **WHEN** registry validation runs
- **THEN** no source manifest is required to declare a tech term

#### Scenario: Expansion is not used as local acceptance
- **GIVEN** a user searched for one narrow technology
- **WHEN** local classification runs on a fixed feed
- **THEN** acceptance uses the user term, not the taxonomy expansion

### Requirement: Query default migration

The system SHALL stop applying semantic `query_defaults` from source manifests after migration and SHALL reject a manifest that contains a semantic query default.

#### Scenario: Semantic default is rejected
- **GIVEN** a manifest with a semantic query default
- **WHEN** the registry validates manifests
- **THEN** validation fails and names the source and default key

#### Scenario: Central technical default survives
- **GIVEN** a template with a `page` placeholder and no user-supplied page value
- **WHEN** the request is built
- **THEN** the central technical default supplies the page value
