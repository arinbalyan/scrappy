// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Public API checks for central source sets.

// Rust guideline compliant 2026-10-09

use scrappy::sources::manifest::{Family, Health, Manifest};
use scrappy::sources::registry::Registry;
use scrappy::sources::sets::{BUILTIN_SETS, expand, members};

fn manifest(id: &str, health: Health, family: Family) -> Manifest {
    Manifest {
        id: id.to_owned(),
        health,
        family,
        ..Manifest::default()
    }
}

fn registry() -> Registry {
    let mut registry = Registry::new();
    registry.insert(manifest("hackernews", Health::Working, Family::FeedsApi));
    registry.insert(manifest("remoteok", Health::Working, Family::FeedsApi));
    registry.insert(manifest("keyed-source", Health::Keyed, Family::FeedsApi));
    registry.insert(manifest(
        "blocked-source",
        Health::Blocked,
        Family::FeedsApi,
    ));
    registry.insert(manifest("stale-source", Health::Stale, Family::FeedsApi));
    registry.insert(manifest("slug-source", Health::RequiresSlug, Family::Ats));
    registry.insert(manifest("unknown-tech", Health::Working, Family::FeedsApi));
    registry
}

#[test]
fn tech_set_uses_registered_healthy_public_sources() {
    assert!(BUILTIN_SETS.contains(&"@tech"));
    assert_eq!(members("@tech", &registry()), ["hackernews", "remoteok"]);
    let set = expand(&registry(), &["@tech".to_owned()]).expect("@tech expands");
    assert_eq!(set.ids, ["hackernews", "remoteok"]);
    assert_eq!(set.expanded, ["@tech"]);
    for id in &set.ids {
        assert!(registry().get(id).is_some(), "member {id} is registered");
    }
}

#[test]
fn explicit_ids_and_sets_collapse_duplicates_in_request_order() {
    let set = expand(
        &registry(),
        &[
            "remoteok".to_owned(),
            "@tech".to_owned(),
            "hackernews".to_owned(),
        ],
    )
    .expect("set expands");
    assert_eq!(set.ids, ["remoteok", "hackernews"]);
    assert_eq!(set.expanded, ["@tech"]);
}

#[test]
fn unknown_set_fails_before_members_are_resolved() {
    let error = expand(
        &registry(),
        &["hackernews".to_owned(), "@unknown".to_owned()],
    )
    .expect_err("unknown set fails");
    assert_eq!(error.name, "unknown");
    assert!(error.to_string().contains("unknown source set"));
    assert_eq!(members("@unknown", &registry()), [] as [String; 0]);
}

#[test]
fn tech_set_excludes_keyed_blocked_stale_and_slug_sources() {
    let ids = members("@tech", &registry());
    for excluded in [
        "keyed-source",
        "blocked-source",
        "stale-source",
        "slug-source",
    ] {
        assert!(
            !ids.contains(&excluded.to_owned()),
            "{excluded} is excluded"
        );
    }
    let explicit = expand(&registry(), &["keyed-source".to_owned()]).expect("explicit id kept");
    assert_eq!(explicit.ids, ["keyed-source"]);
    assert_eq!(explicit.expanded, [] as [String; 0]);
}
