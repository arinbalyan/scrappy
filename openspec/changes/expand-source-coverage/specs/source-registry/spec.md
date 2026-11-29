# Spec Delta

## ADDED Requirements

### Requirement: Composite seed metadata
A manifest SHALL accept ordered composite seed records with optional host, tenant, site, slug, facet, request, and request override values. Existing manifests without composite seeds SHALL validate and behave exactly as before. Composite seeds SHALL be available to custom sources through the same validation path.

#### Scenario: Composite seed validates
- **WHEN** a manifest declares a seed with a host and a facet
- **THEN** registry validation accepts the manifest and the source appears in listings

#### Scenario: Old manifest is unaffected
- **WHEN** a version one manifest without seeds is loaded
- **THEN** validation succeeds and its rendered request matches the prior contract

### Requirement: Health detail classification
A manifest SHALL accept optional health detail metadata with a closed reason and an evidence path under documentation/. The reason SHALL be compatible with the declared health state. The six health states and the JSON listing contract SHALL remain unchanged.

#### Scenario: Challenge detail is declared
- **WHEN** a blocked source declares a challenge reason with an evidence path
- **THEN** validation accepts the metadata and the listing still reports the blocked health state

#### Scenario: Incompatible reason is rejected
- **WHEN** a working source declares a challenge reason
- **THEN** validation fails and names the incompatible field

### Requirement: Manifest provenance metadata
A manifest SHALL accept optional provenance metadata containing an observed date, a method, and an evidence path under documentation/. Long rationale SHALL live in documentation/scrapers/ rather than in source comments or manifest text.

#### Scenario: Provenance is recorded
- **WHEN** a manifest declares provenance with a documentation evidence path
- **THEN** validation accepts the metadata and the path is checked for existence

#### Scenario: Path escapes documentation
- **WHEN** provenance evidence points outside documentation/
- **THEN** validation fails and names the field

### Requirement: Seed-bound health governance
A source whose health depends on a seed SHALL declare that dependency in its manifest or behavior document. A source with no usable seeds SHALL keep the deterministic missing-slug skip and SHALL NOT issue a request.

#### Scenario: Seed dependency is documented
- **WHEN** a slug-dependent source declares composite seeds
- **THEN** its behavior document describes the seed shape and the empty-seed skip

#### Scenario: Empty seed set skips
- **WHEN** a seed-dependent source has no usable seed
- **THEN** the source is skipped with a missing-slug status and no request is sent

### Requirement: Effective request parity
Request rendering, header validation, placeholder rejection, and pagination detection SHALL operate on the effective request after seed override merging. Registry parity checks SHALL include the effective request when validating fixture descriptors.

#### Scenario: Seed header override is validated
- **WHEN** a seed override declares a header with an unsafe placeholder value
- **THEN** validation fails with the same diagnostic as a manifest header

#### Scenario: Fixture uses effective request
- **WHEN** a source fixture for a seeded source is replayed
- **THEN** the frozen request descriptor matches the merged request

