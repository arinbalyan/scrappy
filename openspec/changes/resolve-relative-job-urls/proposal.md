# Relative job URL resolution

## Why

Live HTML boards and embedded JSON feeds emit relative job links, which the
output validator rejects because a canonical URL needs a scheme. Several
sources return HTTP 200 with job cards but emit zero records for this reason.

## What Changes

- Resolve relative job, apply, and company URLs against the response URL after
  parsing and before validation.
- Keep absolute URLs unchanged and leave unresolvable references unchanged for
  validation to reject.
- Update affected fixtures and per-source behavior docs with the new absolute
  URL contract.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `output-contract`: canonical URLs must be absolute by the time a record is
  validated and emitted.

## Impact

The change touches the manifest adapter, fixture goldens for HTML and embedded
JSON sources, and behavior notes for affected sources. Output consumers receive
absolute URLs, so downstream rankers and deduplicators no longer discard
records from relative-link boards.
