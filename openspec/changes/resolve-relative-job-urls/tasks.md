# Tasks

## 1. Resolve links at the adapter boundary

- [x] 1.1 Call `Record::resolve_relative_urls` on every record returned by `parse_response`, using `response.url` as the base, and add an adapter unit test proving a relative HTML link becomes absolute
- [x] 1.2 Add a manifest fixture replay check proving a relative JSON link becomes absolute and an absolute link is unchanged

## 2. Refresh fixtures and source documentation

- [x] 2.1 Update golden records that stored relative job URLs and run the offline replay suites to confirm every fixture matches
- [x] 2.2 Record the absolute URL behavior in affected source docs under `documentation/scrapers/` with the 2026-11-29 date

## 3. Verify and review live impact

- [x] 3.1 Run formatting, tests, clippy, OpenSpec validation, and secret and PII checks; confirm all pass
- [ ] 3.2 Re-probe the stale HTML and Reed sources live and record which sources now emit records in the dated live inventory
