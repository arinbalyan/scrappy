# Spec Delta

## Purpose

Defines how new public job sources are added declaratively with repeatable fixtures, seed governance, and behavior records. It keeps source knowledge in manifests and documentation so coverage grows without ad hoc per-source code.

## ADDED Requirements

### Requirement: Declarative source onboarding
Every new public source SHALL be onboarded with a manifest in one of the five existing family directories, a six-file fixture set, and one behavior document under documentation/scrapers/. A source that needs new Rust logic SHALL be deferred until a capability covers that behavior.

#### Scenario: New source is complete
- **WHEN** a new source manifest is added
- **THEN** its fixture set and behavior document are added in the same change

#### Scenario: Unsupported behavior is deferred
- **WHEN** a source requires session or challenge handling that no capability declares
- **THEN** the source is registered with an explicit deferred health state and no bypass attempt is made

### Requirement: Seed governance
Seed values SHALL live in manifests and SHALL be ordered. Default selection SHALL use the first seed deterministically. Hosts, tenants, sites, and facets SHALL NOT be derived from search results, redirects, or runtime input.

#### Scenario: Deterministic default seed
- **WHEN** a manifest declares several seeds
- **THEN** the first declared seed is used by default and selection is repeatable across runs

#### Scenario: Runtime host injection is rejected
- **WHEN** a substitution value attempts to change a request host
- **THEN** request building fails before any request is sent and names the placeholder without disclosing the value

### Requirement: Seed candidates for high-value families
Slug-based ATS families SHALL gain vetted seed candidates only where a public response and a stable identifier are recorded in documentation. Unreliable or empty candidates SHALL be removed rather than left as defaults.

#### Scenario: Vetted seed is added
- **WHEN** a source behavior document records a working public board seed
- **THEN** the seed is added to that source manifest with the documented identifier

#### Scenario: Empty candidate is removed
- **WHEN** a documented seed repeatedly returns no jobs
- **THEN** the seed is removed from the default set and the behavior document records the change

### Requirement: Stale route repair
A source declared stale SHALL be repaired by changing its request route or field mapping only when a recorded public response proves the new mapping. The behavior document SHALL be updated in the same change.

#### Scenario: Proven route repair
- **WHEN** a recorded response confirms a new public route and envelope
- **THEN** the manifest is updated and its golden fixture reflects the new mapping

#### Scenario: Unproven route stays stale
- **WHEN** no recorded response confirms a replacement route
- **THEN** the source keeps its stale health state and remains excluded from default runs

### Requirement: Explicit deferral for unredeemable sources
Sources that require credentials, private tenants, or challenge bypass SHALL remain registered with an explicit health state and SHALL NOT be treated as working. Public, unauthenticated access is the only onboarding path.

#### Scenario: Credential-only source stays deferred
- **WHEN** a source needs an employer token or private tenant
- **THEN** it stays keyed, blocked, or stale with a documented reason and no unauthenticated request is sent

#### Scenario: No bypass is attempted
- **WHEN** a source responds with a challenge
- **THEN** onboarding records it as challenged and adds no cookie, stealth, or impersonation behavior

### Requirement: Coverage audit trail
Each onboarding change SHALL record which sources were added, repaired, or deferred and SHALL regenerate the status document from the registry. Live counts SHALL remain in a separate opt-in report.

#### Scenario: Status document is regenerated
- **WHEN** onboarding changes a manifest health state
- **THEN** status documentation is regenerated from the registry and matches the new state

#### Scenario: Deferral is recorded
- **WHEN** a source is examined and deliberately not onboarded
- **THEN** the audit record names the source and the reason without describing a bypass
