# Spec Delta

## MODIFIED Requirements

### Requirement: Request template rendering
A manifest request, header value, and body template SHALL substitute named values from slug, credential, and query inputs. A doubled brace SHALL render as one literal brace so a body template can contain a JSON object. URL and header substitution values containing whitespace or a brace SHALL be rejected without disclosing the value. A body-only JSON string placeholder SHALL accept multi-word values and SHALL JSON-escape them, including quotes, backslashes, and control characters. The JSON string placeholder SHALL be rejected in URL and header templates.

#### Scenario: GraphQL body renders with literal braces
- **WHEN** a manifest body template contains doubled braces around a GraphQL JSON object
- **THEN** the built request body contains the exact JSON object and no doubled braces

#### Scenario: Unsafe substitution is rejected
- **WHEN** a substitution value in a URL or header contains whitespace or a brace
- **THEN** request building fails, names the placeholder, and omits the value

#### Scenario: Search phrase is JSON-escaped in a body
- **WHEN** a body template contains a JSON string placeholder and the query term contains quotes
- **THEN** the rendered body contains the escaped JSON string value and remains valid JSON

#### Scenario: JSON placeholder is rejected outside a body
- **WHEN** a manifest URL or header template contains a JSON string placeholder
- **THEN** validation fails and names the placeholder
