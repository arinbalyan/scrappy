// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Offline parity checks for the bundled source registry.
//!
//! Every built-in manifest must have a behavior document, a declared health
//! state, a family directory that matches its declared family, and a complete
//! fixture set. Manifests must declare credentials by variable name only, so
//! no manifest carries a credential value or secret.

// Rust guideline compliant 2026-10-09

use std::fs;
use std::path::{Path, PathBuf};

use scrappy::sources::manifest::ABSOLUTE_RESULT_CEILING;
use scrappy::sources::manifest::{Family, Health, HealthReason, Manifest, Seed, parse};
use scrappy::sources::registry::{self, Registry};

const FIXTURE_FILES: [&str; 6] = [
    "request.json",
    "request.template.json",
    "response.body",
    "headers.json",
    "frozen.json",
    "golden.ndjson",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn manifest_root() -> PathBuf {
    root().join("src/sources/manifests")
}

fn bundled() -> (Vec<PathBuf>, Registry) {
    let files = registry::manifest_files(&manifest_root()).expect("manifest files are readable");
    let registry = registry::load(&manifest_root()).expect("bundled registry loads");
    assert!(!files.is_empty(), "no built-in manifests found");
    assert_eq!(files.len(), registry.len(), "manifest ids are not unique");
    (files, registry)
}

fn family_dir(family: Family) -> &'static str {
    match family {
        Family::FeedsApi => "feeds_api",
        Family::Ats => "ats",
        Family::HtmlStatic => "html_static",
        Family::HtmlRendered => "html_rendered",
        Family::Keyed => "keyed",
    }
}

fn health_label(health: Health) -> &'static str {
    match health {
        Health::Working => "working",
        Health::Keyed => "keyed",
        Health::Blocked => "blocked",
        Health::Stale => "stale",
        Health::RequiresSlug => "requires_slug",
        Health::BrowserOnly => "browser_only",
    }
}

fn assert_known_health(manifest: &Manifest) {
    let label = health_label(manifest.health);
    assert!(
        ALL_HEALTH.contains(&manifest.health),
        "manifest {} has undeclared health {label}",
        manifest.id
    );
}

fn assert_manifest_path(manifest: &Manifest, path: &Path) {
    let expected = manifest_root()
        .join(family_dir(manifest.family))
        .join(format!("{}.toml", manifest.id));
    assert_eq!(
        path,
        expected,
        "manifest {} declares family {:?} but lives at {}",
        manifest.id,
        manifest.family,
        path.display()
    );
}

const ALL_HEALTH: [Health; 6] = [
    Health::Working,
    Health::Keyed,
    Health::Blocked,
    Health::Stale,
    Health::RequiresSlug,
    Health::BrowserOnly,
];

fn assert_behavior_doc(manifest: &Manifest) {
    let path = root()
        .join("documentation/scrapers")
        .join(format!("{}.md", manifest.id));
    assert!(
        path.is_file(),
        "missing behavior document {}",
        path.display()
    );
}

fn documented_health(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).expect("behavior document is readable");
    text.lines().find_map(|line| {
        line.trim()
            .strip_prefix("Health:")
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    })
}

fn assert_fixtures(manifest: &Manifest) {
    let dir = root().join("tests/fixtures").join(&manifest.id);
    assert!(
        dir.is_dir(),
        "missing registered fixture set {}",
        dir.display()
    );
    for name in FIXTURE_FILES {
        let path = dir.join(name);
        assert!(
            path.is_file(),
            "missing canonical fixture {} for {}",
            path.display(),
            manifest.id
        );
    }
}

fn assert_no_secret(path: &Path, text: &str) {
    for line in text.lines() {
        let (key, value) = line.split_once('=').unwrap_or(("", ""));
        let key = key.trim().to_ascii_lowercase();
        if !matches!(key.as_str(), "credentials" | "request" | "body" | "names")
            && !line.contains("{key:")
        {
            let lower = line.to_ascii_lowercase();
            for marker in ["secret", "password", "passwd", "apikey", "api_key", "token"] {
                assert!(
                    !lower.contains(marker),
                    "manifest {} contains a credential value or secret ({marker})",
                    path.display()
                );
            }
        }
        if key != "credentials" {
            continue;
        }
        let value = value.trim();
        let is_value = !value.is_empty() && !value.starts_with('[');
        assert!(
            !is_value,
            "manifest {} declares a literal credential value",
            path.display()
        );
    }
}

#[test]
fn manifests_match_files_documents_and_health_states() {
    let (files, registry) = bundled();
    for path in files {
        let manifest = registry
            .get(
                path.file_stem()
                    .and_then(|stem| stem.to_str())
                    .expect("manifest file has a name"),
            )
            .expect("registry contains the manifest file");
        assert_manifest_path(manifest, &path);
        assert_known_health(manifest);
        assert_behavior_doc(manifest);
    }
}

#[test]
fn behavior_docs_match_manifest_health() {
    let (_, registry) = bundled();
    let mut drift = Vec::new();
    for manifest in registry.iter() {
        let path = root()
            .join("documentation/scrapers")
            .join(format!("{}.md", manifest.id));
        let Some(documented) = documented_health(&path) else {
            continue;
        };
        let declared = health_label(manifest.health);
        if documented != declared {
            drift.push(format!(
                "{}: document={documented} manifest={declared}",
                manifest.id
            ));
        }
    }
    assert!(drift.is_empty(), "health line drift: {drift:?}");
}

#[test]
fn registered_fixture_sets_have_the_six_canonical_files() {
    let (_, registry) = bundled();
    for manifest in registry.iter() {
        assert_fixtures(manifest);
    }
}

#[test]
fn manifests_declare_no_credential_value_or_secret() {
    let (files, _) = bundled();
    for path in files {
        let text = fs::read_to_string(&path).expect("manifest is readable");
        assert_no_secret(&path, &text);
    }
}

#[test]
fn bundled_manifests_have_no_legacy_query_defaults() {
    let (files, _) = bundled();
    for path in files {
        let text = fs::read_to_string(&path).expect("manifest is readable");
        assert!(
            !text.contains("[query_defaults]"),
            "manifest {} has a legacy [query_defaults] table",
            path.display()
        );
    }
}

#[test]
fn bundled_result_ceilings_are_positive() {
    let (_, registry) = bundled();
    for manifest in registry.iter() {
        if let Some(ceiling) = manifest.result_ceiling {
            assert!(
                ceiling > 0 && ceiling <= ABSOLUTE_RESULT_CEILING,
                "manifest {} has an out-of-range result_ceiling: {ceiling}",
                manifest.id
            );
        }
    }
}

const META_BASE: &str = r#"
version = 1
id = "metadata-sample"
name = "Metadata Sample"
family = "feeds_api"
health = "working"
request = "https://example.test/jobs"
parser = "json"
fetcher = "plain"
pagination = "none"
profile = "none"
requires_js = false
requests_per_minute = 30
max_concurrency = 2
robots = "allow"
attribution = "Example"
fixtures = ["metadata-sample"]
"#;

#[test]
fn zero_result_ceiling_is_rejected_with_source_and_field() {
    let text = format!("{META_BASE}\nresult_ceiling = 0\n");
    let error = parse(&text).expect_err("zero ceiling is invalid");
    assert!(error.message.contains("metadata-sample"));
    assert!(error.message.contains("result_ceiling"));
    let text = format!("{META_BASE}\nresult_ceiling = 25\n");
    let manifest = parse(&text).expect("positive ceiling parses");
    assert_eq!(manifest.result_ceiling, Some(25));
}

#[test]
fn run_flags_omit_search_and_result_counts() {
    let text = fs::read_to_string(root().join("src/cli/mod.rs")).expect("cli source readable");
    for flag in [
        "--search",
        "--results",
        "--per-source-results",
        "--location",
    ] {
        assert!(!text.contains(flag), "unexpected run flag {flag}");
    }
}

fn parse_metadata(extra: &str) -> Result<Manifest, scrappy::sources::manifest::ManifestError> {
    parse(&format!("{META_BASE}\n{extra}"))
}

#[test]
fn optional_metadata_is_absent_by_default() {
    let manifest = parse_metadata("").expect("plain manifest");
    assert_eq!(manifest.seeds, [] as [Seed; 0]);
    assert!(manifest.health_detail.is_none());
    assert!(manifest.provenance.is_none());
    assert_eq!(manifest.version, 1);
}

#[test]
fn composite_seed_and_metadata_validate() {
    let extra = concat!(
        "[[seeds]]\nid = \"primary\"\nhost = \"boards.example.test\"\n",
        "[seeds.facets]\ndepartment = \"engineering\"\n",
        "[health_detail]\nreason = \"verified\"\n",
        "evidence = \"documentation/scrapers/greenhouse.md\"\n",
        "[provenance]\nobserved = \"2026-11-29\"\nmethod = \"offline fixture\"\n",
    );
    let manifest = parse_metadata(extra).expect("seeded manifest");
    assert_eq!(
        manifest.seeds[0].host.as_deref(),
        Some("boards.example.test")
    );
    assert_eq!(
        manifest.health_detail.as_ref().map(|detail| detail.reason),
        Some(HealthReason::Verified)
    );
    assert!(manifest.provenance.is_some());
}

#[test]
fn unsafe_seed_host_is_rejected() {
    for host in ["example.test/../evil", "https://example.test", "bad host"] {
        let extra = format!("[[seeds]]\nhost = \"{host}\"\n");
        let error = parse_metadata(&extra).unwrap_err();
        assert!(
            error.message.contains("unsafe seed 0 host"),
            "{}",
            error.message
        );
        assert!(!error.message.contains(host), "seed value was echoed");
    }
}

#[test]
fn escaping_evidence_path_is_rejected() {
    let extra = "[provenance]\nevidence = \"../outside.md\"\n";
    let error = parse_metadata(extra).unwrap_err();
    assert!(
        error.message.contains("unsafe provenance evidence"),
        "{}",
        error.message
    );

    let detail = "[health_detail]\nreason = \"verified\"\nevidence = \"../outside.md\"\n";
    let error = parse_metadata(detail).unwrap_err();
    assert!(
        error.message.contains("unsafe health_detail evidence"),
        "{}",
        error.message
    );

    let missing = concat!(
        "[provenance]\nevidence = ",
        "\"documentation/scrapers/no-such-source.md\"\n"
    );
    let error = parse_metadata(missing).unwrap_err();
    assert!(
        error.message.contains("missing provenance evidence path"),
        "{}",
        error.message
    );
}

#[test]
fn incompatible_health_reason_is_rejected() {
    let extra = "[health_detail]\nreason = \"challenge\"\n";
    let error = parse_metadata(extra).unwrap_err();
    assert!(
        error.message.contains("health_detail incompatible"),
        "{}",
        error.message
    );

    let blocked = META_BASE.replace("health = \"working\"", "health = \"blocked\"");
    let extra = format!("{blocked}\n[health_detail]\nreason = \"challenge\"\n");
    let manifest = parse(&extra).expect("challenged blocked source");
    assert_eq!(
        manifest.health_detail.as_ref().map(|detail| detail.reason),
        Some(HealthReason::Challenge)
    );
}
