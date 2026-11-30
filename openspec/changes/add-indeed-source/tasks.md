# Tasks

## 1. Body JSON substitution

- [x] 1.1 Add JSON string query substitution with escaping in request bodies and reject it in URLs and headers.
- [x] 1.2 Bind the first normalized search term to the JSON body slot.
- [x] 1.3 Add unit tests for escaped values, valid JSON bodies, safe URL/header rejection, and no credential disclosure.

## 2. Source registration

- [x] 2.1 Add the keyed manifest with POST GraphQL body, credential header, parser aliases, rate, and concurrency.
- [x] 2.2 Add six synthetic fixture files and offline replay coverage.
- [x] 2.3 Add the per-source behavior document with health, quirks, and dated break/fix log.

## 3. Secrets and documentation

- [x] 3.1 Write the local ignored secrets file from the observed credential without printing it; set mode 600.
- [x] 3.2 Update architecture, registry, and security documentation for the placeholder and local secret file.
- [x] 3.3 Run all four gates plus strict OpenSpec validation.

## 4. Validation and merge

- [x] 4.1 Run a live scrape with the local credential and report jobs, addresses, and failures without exposing values.
- [ ] 4.2 Commit and push the working branch.
- [ ] 4.3 Merge into oculus, rerun gates, and push.
