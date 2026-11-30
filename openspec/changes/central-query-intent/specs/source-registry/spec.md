# Spec Delta: source-registry

## MODIFIED Requirements

### Requirement: Declarative source manifests
Each source SHALL be described by a versioned manifest containing its identifier, request template, parser kind, pagination strategy, emulation profile, whether JavaScript is required, requests per minute, maximum concurrency, robots policy, attribution, credential requirements, fixture set, and source result ceiling. Unknown fields SHALL be rejected and required fields SHALL be typed correctly.

#### Scenario: Required manifest fields are present
- **WHEN** a source manifest is validated
- **THEN** every required field is present and typed correctly

#### Scenario: Unknown manifest fields are rejected
- **WHEN** a manifest contains an undeclared field
- **THEN** validation fails and names the field

#### Scenario: Result ceiling is positive
- **WHEN** a manifest declares a source result ceiling of zero
- **THEN** validation fails and names the source and field

### Requirement: Request template rendering
A manifest request, header value, and body template SHALL substitute named values from slug, credential, query, and central technical inputs. A doubled brace SHALL render as one literal brace. An unsafe substitution value SHALL be rejected without disclosing the value. Semantic role, location, and remote defaults SHALL NOT be supplied by manifests.

#### Scenario: GraphQL body renders with literal braces
- **WHEN** a manifest body template contains doubled braces around a GraphQL JSON object
- **THEN** the built request body contains the exact JSON object and no doubled braces

#### Scenario: Unsafe substitution is rejected
- **WHEN** a substitution value contains whitespace or a brace
- **THEN** request building fails, names the placeholder, and omits the value

#### Scenario: Semantic manifest default is absent
- **WHEN** any bundled manifest is validated
- **THEN** it contains no semantic term, location, or remote default

### Requirement: Slug and credential governance
Slug data and credential declarations SHALL live in source manifests. Explicit override paths SHALL be documented and validated. Empty slug sets SHALL have a deterministic skip policy. A source SHALL NOT read an undeclared credential from the environment, and email-style identifiers SHALL NOT be used as user agents. A slug that encodes a role or location SHALL be treated as source-specific request shape and SHALL NOT become a global query default.

#### Scenario: Undeclared credential is rejected
- **WHEN** a source attempts to read an environment credential absent from its manifest
- **THEN** validation fails and names the source and variable

#### Scenario: Empty slug set is deterministic
- **WHEN** a slug-dependent source has no valid seeds
- **THEN** the source is skipped with a missing-slug status and no request is sent

#### Scenario: Slug role is not globalized
- **WHEN** a source slug encodes a role and location
- **THEN** no other source receives that role or location from the slug
