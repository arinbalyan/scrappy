# Design: resolve relative job URLs

## Context

The parser crate already provides a URL resolver and a record-level helper, but
no caller invokes them. HTML selectors and JSON aliases emit raw relative
paths, and `from_record` rejects URLs without a scheme. See
documentation/006-architecture.md for the adapter boundary.

## Goals / Non-Goals

- Resolve links once at the parser boundary for every manifest-driven source.
- Keep fixture replay and live runs on the same code path.
- Leave network, challenge, and credential handling untouched.

## Decisions

- Resolve in `parse_response` after each parser returns records. All manifest
  parsers share this path, so one change covers HTML, JSON, RSS, and embedded
  JSON. The alternative, patching each parser, would let new parsers bypass the
  rule.
- Use the final response URL as the base. Redirects are already reflected there
  by the fetcher, so resolution matches the page the caller actually received.
- Resolve the job URL, direct apply URL, and company URL. Other URL-bearing
  fields are outside this change because the record contract validates these
  three.
- Update golden fixtures that intentionally stored relative paths, and record
  the behavior change in each affected source document.

## Risks / Trade-offs

- Relative fixture URLs become host-specific. Synthetic fixture hosts are
  already fixed in `request.json`, so expected values stay deterministic.
- A relative URL with a base that has no scheme cannot resolve. The helper
  leaves it untouched and validation rejects it, preserving fail-closed
  behavior.

## Migration Plan

Update the adapter, run offline replay tests, refresh the affected goldens and
docs, then re-probe the stale HTML and Reed sources live. Rollback is a single
commit revert and restores the prior relative-record behavior.

## Open Questions

None.
