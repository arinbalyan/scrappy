# Live validation

Live suites are opt-in and ignored by default. Normal tests and CI do not
open network connections.

```bash
cargo test --test live_validate -- --ignored --nocapture
cargo test --test live_harvest -- --ignored --nocapture
```

`validate` prints working, keyed, blocked, environment, stale, and
unregistered sections from the scripted bucket rules. `harvest` uses the
shared `pipeline::run` executor and writes `scrappy::metrics::AuditReport`
counts with aggregate domains. Both reports contain counts only; they never
store addresses, descriptions, bodies, queries, raw headers, or credentials.

Set `SCRAPPY_LIVE_ONLY` to bound source selection and
`SCRAPPY_LIVE_REPORT` to choose the harvest output path outside version
control. Manifest health stays declared and is never changed by a sweep.
Neither suite reads or writes checkpoint state. See documentation/014-testing.md.
