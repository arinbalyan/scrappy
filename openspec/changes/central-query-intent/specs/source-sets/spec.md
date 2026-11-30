# Spec Delta: source-sets

## Purpose

Define centrally named source groups that expand to registered identifiers so broad runs select a coherent, healthy set without repeating long lists.

## ADDED Requirements

### Requirement: Named source sets

The system SHALL support at least one built-in source set named `@tech` that expands only to registered source identifiers.

#### Scenario: Tech set is registered
- **WHEN** source selection expands `@tech`
- **THEN** every expanded identifier exists in the registry

#### Scenario: Unknown set fails
- **GIVEN** a selection that names `@unknown`
- **WHEN** source selection runs
- **THEN** selection fails and no request is sent

#### Scenario: Set and id can be combined
- **GIVEN** a selection containing `@tech` and one explicit source id
- **WHEN** source selection runs
- **THEN** the explicit id is included once even if the set also contains it

### Requirement: Tech set health boundary

The built-in `@tech` set SHALL exclude keyed, blocked, stale, challenge-only, and slug-only sources.

#### Scenario: Keyed source is excluded
- **WHEN** `@tech` is expanded
- **THEN** no credential-gated source appears in the expanded list

#### Scenario: Healthy public source is included
- **WHEN** `@tech` expands a healthy public feed with documented tech relevance
- **THEN** that feed appears in the expanded list
