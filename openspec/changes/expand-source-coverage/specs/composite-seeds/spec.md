# Spec Delta

## Purpose

Defines typed seed values and per-seed request overrides for sources whose public endpoint depends on several values such as host, tenant, site, and facets. It keeps composite request knowledge declarative and replayable.

## ADDED Requirements

### Requirement: Composite seed declaration
A manifest SHALL be able to declare ordered composite seeds containing optional host, tenant, site, slug, and facet values. A seed SHALL supply at least one value that affects the rendered request. Legacy single-value seeds SHALL keep working unchanged.

#### Scenario: Composite source is declared
- **WHEN** a manifest declares a seed with a host and a tenant
- **THEN** validation accepts the seed and the source can render its request from those values

#### Scenario: Legacy manifest is unchanged
- **WHEN** an existing manifest with only slug, tenant, or site values is validated
- **THEN** validation and request rendering produce the same result as before the change

### Requirement: Seed value precedence
Precedence SHALL be explicit and deterministic. A seed value SHALL override a legacy default for the same field. A legacy default SHALL fill a field that the selected seed omits. A seed request template SHALL replace the manifest request template only for that seed.

#### Scenario: Seed overrides legacy value
- **WHEN** a selected seed and a legacy default declare the same field
- **THEN** the rendered request uses the seed value

#### Scenario: Legacy value fills a gap
- **WHEN** a selected seed omits a field that the legacy default declares
- **THEN** the rendered request uses the legacy value

### Requirement: Per-seed request override
A seed SHALL be able to override request method, headers, and body using the same validation path as a manifest request. Overrides SHALL NOT bypass robots policy, challenge handling, URL validation, rate limits, or fetcher separation.

#### Scenario: Seed body renders safely
- **WHEN** a seed body template contains a JSON object with doubled braces
- **THEN** the rendered body contains the literal JSON object and no secret value appears in diagnostics

#### Scenario: Override cannot skip policy
- **WHEN** a seed override targets a disallowed route
- **THEN** request building fails under the same policy as a manifest request

### Requirement: Composite placeholder validation
Host and facet placeholders SHALL be validated before substitution. Substitution values SHALL reject whitespace, braces, path separators, query delimiters, scheme prefixes, and traversal sequences. Host suffixes SHALL be restricted to documented vendor domains where a source defines them.

#### Scenario: Unsafe host is rejected
- **WHEN** a seed host contains a path separator or traversal sequence
- **THEN** validation fails and names the field without echoing the value

#### Scenario: Unknown facet is rejected
- **WHEN** a request template names a facet that the selected seed does not declare
- **THEN** request building fails with a diagnostic naming the missing placeholder

### Requirement: Composite replay fidelity
Fixture replay SHALL use the effective request after seed and override merging. Pagination detection SHALL inspect the effective request template so a paginated seed is not treated as a single-page source.

#### Scenario: Seed request is replayed
- **WHEN** a source fixture selects a seed with a request override
- **THEN** the frozen request descriptor matches the effective rendered request

#### Scenario: Paginated seed is detected
- **WHEN** a seed override adds a page placeholder that the manifest request lacks
- **THEN** pagination detection reports the source as paginated

