# output-contract Specification Delta

## ADDED Requirements

### Requirement: Relative links resolve before emission
Every parsed record SHALL have its job URL, direct apply URL, and company URL
resolved against the URL of the response that supplied it before output
validation. Absolute URLs SHALL remain unchanged. A reference that cannot be
resolved SHALL remain unchanged so the existing required-field validation
rejects it.

#### Scenario: Relative job link from an HTML board
- **WHEN** a response from `https://example.test/jobs` supplies a job link of `/jobs/1`
- **THEN** the emitted record carries `https://example.test/jobs/1`

#### Scenario: Relative embedded JSON link
- **WHEN** an embedded JSON response supplies a relative job URL and the response URL is absolute
- **THEN** the emitted record carries the URL resolved against the response URL

#### Scenario: Absolute link is preserved
- **WHEN** a response supplies a job URL that already has a scheme
- **THEN** the emitted record carries that URL unchanged

#### Scenario: Unresolvable reference is rejected
- **WHEN** a record URL cannot be resolved against the response URL
- **THEN** the record is not emitted and the skipped count increases
