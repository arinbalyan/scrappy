// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-30

//! Central named source sets.
//!
//! Rationale and membership policy are in documentation/013-source-registry.md.

// Rust guideline compliant 2026-10-09

use std::fmt;

use crate::sources::manifest::{Family, Health, Manifest};
use crate::sources::registry::Registry;

/// Stable set selection for one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSet {
    /// Explicit identifiers and set members in stable order, without repeats.
    pub ids: Vec<String>,
    /// Sets expanded for this selection, in request order.
    pub expanded: Vec<String>,
}

/// Diagnostic for an unknown named source set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetError {
    /// Name of the unknown set.
    pub name: String,
}

impl fmt::Display for SetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown source set: {}", self.name)
    }
}

impl std::error::Error for SetError {}

/// Built-in set names accepted by source selection.
pub const BUILTIN_SETS: &[&str] = &["@tech"];

/// Expand explicit source ids and named sets against a registry.
///
/// The result contains each identifier once and preserves request order.
/// An unknown set fails before its members or any other source is resolved.
///
/// # Errors
/// Returns `SetError` when a selector starts with @ and names no built-in set.
pub fn expand(registry: &Registry, selectors: &[String]) -> Result<SourceSet, SetError> {
    let mut ids = Vec::new();
    let mut expanded = Vec::new();
    for selector in selectors {
        if let Some(name) = selector.strip_prefix('@') {
            if !BUILTIN_SETS.contains(&selector.as_str()) {
                return Err(SetError {
                    name: name.to_owned(),
                });
            }
            expanded.push(selector.clone());
            for id in members(selector, registry) {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        } else if !ids.contains(selector) {
            ids.push(selector.clone());
        }
    }
    Ok(SourceSet { ids, expanded })
}

/// Return the registered members of one built-in set in identifier order.
#[must_use]
pub fn members(name: &str, registry: &Registry) -> Vec<String> {
    if name != "@tech" {
        return Vec::new();
    }
    registry
        .iter()
        .filter(|manifest| tech_member(manifest))
        .map(|manifest| manifest.id.clone())
        .collect()
}

fn tech_member(manifest: &Manifest) -> bool {
    if manifest.health != Health::Working
        || !matches!(
            manifest.family,
            Family::FeedsApi | Family::HtmlStatic | Family::HtmlRendered
        )
        || !manifest.credentials.is_empty()
        || !manifest.slugs.is_empty()
        || !manifest.seeds.is_empty()
        || manifest.tenant.is_some()
        || manifest.site.is_some()
    {
        return false;
    }
    tech_relevant(&manifest.id)
}

fn tech_relevant(id: &str) -> bool {
    const IDS: &[&str] = &[
        "4dayweek",
        "arbeitnow",
        "berlinstartupjobs",
        "devopsjobs",
        "ecojobs",
        "fossjobs",
        "golangjobs",
        "gunio",
        "hackernews",
        "hasjob",
        "hnalgolia",
        "huggingfacejobs",
        "jobdataapi",
        "jobspresso",
        "jobylon",
        "landingjobs",
        "pythonjobs",
        "railsjobs",
        "remoteok",
        "remotive",
        "weworkremotely",
        "workingnomads",
    ];
    IDS.contains(&id)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        registry.insert(manifest("keyed-feed", Health::Keyed, Family::FeedsApi));
        registry.insert(manifest("blocked-feed", Health::Blocked, Family::FeedsApi));
        registry.insert(manifest("stale-feed", Health::Stale, Family::FeedsApi));
        registry.insert(manifest("slow-feed", Health::Working, Family::HtmlRendered));
        registry
    }

    #[test]
    fn unknown_set_fails_before_expansion() {
        let error = expand(&registry(), &["remoteok".to_owned(), "@unknown".to_owned()])
            .expect_err("unknown set fails");
        assert_eq!(error.name, "unknown");
    }

    #[test]
    fn explicit_id_and_set_collapse_duplicates() {
        let set = expand(
            &registry(),
            &[
                "@tech".to_owned(),
                "hackernews".to_owned(),
                "@tech".to_owned(),
            ],
        )
        .expect("set expands");
        assert_eq!(set.ids, ["hackernews", "remoteok"]);
        assert_eq!(set.expanded, ["@tech", "@tech"]);
    }

    #[test]
    fn health_boundary_excludes_unhealthy_sources() {
        let ids = members("@tech", &registry());
        assert_eq!(ids, ["hackernews", "remoteok"]);
    }

    #[test]
    fn explicit_ids_may_name_unhealthy_sources() {
        let set =
            expand(&registry(), &["keyed-feed".to_owned()]).expect("explicit id keeps source");
        assert_eq!(set.ids, ["keyed-feed"]);
        assert_eq!(set.expanded, [] as [String; 0]);
    }
}
