# Spec Delta

## Purpose

Defines parser behavior for embedded JSON, JSON-LD, nested markup inside JSON fields, attribute-backed HTML fields, and bounded parsing of large responses. It maps richer public payloads into the existing normalized record contract.

## ADDED Requirements

### Requirement: Embedded JSON locator
The system SHALL locate embedded JSON in script elements by configured identifier or data attribute, independent of quote style and attribute order. Assignment-based JSON SHALL be located by an identifier followed by an equals sign. Multiple candidates SHALL be tried in document order until one parses.

#### Scenario: Single-quoted script identifier
- **WHEN** an embedded JSON script uses single quotes around its identifier
- **THEN** the locator finds the script and the parser emits normalized records

#### Scenario: First candidate is malformed
- **WHEN** the first matching script contains invalid JSON and a later script is valid
- **THEN** the parser skips the invalid script and parses the later script

### Requirement: JSON-LD dispatch
A source SHALL be able to select the JSON-LD parser. The parser SHALL accept JobPosting types expressed as a string, an array, or a Schema.org IRI, and SHALL traverse nested objects, graphs, and item lists.

#### Scenario: JSON-LD source is selected
- **WHEN** a manifest selects the JSON-LD parser
- **THEN** the adapter dispatches to that parser and emits normalized records

#### Scenario: One malformed block among valid blocks
- **WHEN** a response contains a malformed JSON-LD block and a valid JobPosting block
- **THEN** the malformed block is skipped and the valid posting is emitted

### Requirement: JSON-LD field mapping
JSON-LD mapping SHALL read hiring organization name, posted date, job location, base salary, and direct apply URLs into the normalized record fields where present. Manifest aliases SHALL override inferred mappings.

#### Scenario: Full posting maps to a record
- **WHEN** a JSON-LD posting provides organization, date, location, salary, and apply URL
- **THEN** the emitted record carries those values in the corresponding normalized fields

#### Scenario: Alias overrides inferred value
- **WHEN** a manifest declares an alias for a JSON-LD field
- **THEN** the emitted record uses the aliased value

### Requirement: Nested HTML in JSON fields
A source SHALL mark JSON fields whose values contain HTML. Marked fields SHALL be converted to plain text with entities decoded, script and style content removed, and line breaks preserved. Unmarked fields SHALL remain verbatim.

#### Scenario: Description contains markup
- **WHEN** a marked description field contains paragraph tags, line breaks, and entities
- **THEN** the emitted description is plain text with decoded entities and preserved line breaks

#### Scenario: Default field stays verbatim
- **WHEN** a JSON field is not marked as HTML
- **THEN** its value is emitted without markup conversion

### Requirement: Attribute-backed HTML fields
A source SHALL map title, company, location, description, posted date, and apply URL from configured HTML attributes. Selector text SHALL be tried first, then configured attributes in declared order. Unknown field names SHALL fail validation.

#### Scenario: Title comes from an attribute
- **WHEN** a card has no title text but declares a data-title attribute
- **THEN** the emitted record uses the attribute value as its title

#### Scenario: Attribute fallback order
- **WHEN** the first configured attribute is absent and the second is present
- **THEN** the emitted record uses the second attribute value

### Requirement: Bounded parsing
Parsing SHALL enforce configurable limits on records, field length, item bytes, and nesting depth. An oversized or deeply nested payload SHALL produce a partial result with a stop reason instead of an unbounded allocation or a panic.

#### Scenario: Record cap is reached
- **WHEN** a response contains more records than the configured cap
- **THEN** parsing stops at the cap and reports a partial result with a stop reason

#### Scenario: Deeply nested value is rejected
- **WHEN** a payload exceeds the configured nesting depth
- **THEN** parsing fails with a sanitized diagnostic and no record is emitted from that item

### Requirement: Single JSON parse per response
A response SHALL be parsed once for JSON mapping. Parser selection and record conversion SHALL share the parsed value instead of reparsing the same document.

#### Scenario: JSON source replays once
- **WHEN** a JSON fixture is replayed
- **THEN** the adapter performs one document parse for that response

### Requirement: Parser errors are non-panicking
Malformed response data SHALL return an error or a skipped item. It SHALL NOT panic, index beyond bounds, or expose raw response text in diagnostics.

#### Scenario: Invalid UTF-8 response is skipped
- **WHEN** a JSON response body is not valid UTF-8
- **THEN** the source reports a parse failure without emitting a record and the diagnostic omits the raw body
