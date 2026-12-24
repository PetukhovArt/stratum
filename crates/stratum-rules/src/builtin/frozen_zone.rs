use globset::GlobSet;
use serde::Deserialize;
use stratum_core::{ids::RuleId, severity::Severity, violation::Violation};
use stratum_graph::CompoundGraph;

use crate::builtin::import_policy::glob_set;
use crate::ids::FROZEN_ZONE;
use crate::rule::Rule;
use crate::scope::ProjectScope;

pub const FROZEN_ZONE_SLUG: &str = "stratum/frozen-zone";
pub const DEFAULT_MESSAGE: &str = "New file added to a frozen zone";

#[derive(Debug, Default, Clone, Copy)]
pub struct FrozenZone;

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(try_from = "Vec<FrozenZoneSpec>")]
pub struct FrozenZoneOptions {
    policies: Vec<FrozenZonePolicy>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrozenZoneSpec {
    paths: Vec<String>,
    #[serde(default)]
    allow: Vec<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    fix: Option<String>,
}

#[derive(Debug, Clone)]
struct FrozenZonePolicy {
    paths: GlobSet,
    allow: GlobSet,
    message: String,
    fix: Option<String>,
}

impl TryFrom<Vec<FrozenZoneSpec>> for FrozenZoneOptions {
    type Error = String;

    fn try_from(specs: Vec<FrozenZoneSpec>) -> Result<Self, String> {
        let policies = specs
            .into_iter()
            .map(|spec| {
                if spec.paths.is_empty() {
                    return Err("a frozen-zone policy needs at least one `paths` glob".to_owned());
                }
                Ok(FrozenZonePolicy {
                    paths: glob_set(&spec.paths)?,
                    allow: glob_set(&spec.allow)?,
                    message: spec.message.unwrap_or_else(|| DEFAULT_MESSAGE.into()),
                    fix: spec.fix,
                })
            })
            .collect::<Result<_, String>>()?;
        Ok(Self { policies })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct FrozenZoneHit {
    pub file: String,
    pub message: String,
    pub fix: Option<String>,
}

impl FrozenZoneOptions {
    #[must_use]
    pub fn hits(&self, added: &[String]) -> Vec<FrozenZoneHit> {
        let mut added: Vec<&str> = added.iter().map(String::as_str).collect();
        added.sort_unstable();
        added.dedup();
        let mut out = Vec::new();
        for file in added {
            if let Some(policy) = self
                .policies
                .iter()
                .find(|p| p.paths.is_match(file) && !p.allow.is_match(file))
            {
                out.push(FrozenZoneHit {
                    file: file.to_owned(),
                    message: policy.message.clone(),
                    fix: policy.fix.clone(),
                });
            }
        }
        out
    }
}

impl Rule for FrozenZone {
    type Scope = ProjectScope;
    type Options = FrozenZoneOptions;

    fn id(&self) -> RuleId {
        FROZEN_ZONE
    }
    fn slug(&self) -> &'static str {
        FROZEN_ZONE_SLUG
    }
    fn default_severity(&self) -> Severity {
        Severity::Error
    }

    fn check(
        &self,
        _graph: &CompoundGraph,
        _scope: ProjectScope,
        _options: &FrozenZoneOptions,
        _severity: Severity,
    ) -> Vec<Violation> {
        vec![]
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn added_files_in_frozen_paths_are_flagged_unless_allowed() {
        let options: FrozenZoneOptions = serde_json::from_value(serde_json::json!([
            {
                "paths": ["src/legacy/**"],
                "allow": ["src/legacy/**/*.test.ts", "src/legacy/**/_tests_/**"],
                "message": "Legacy folder is frozen"
            }
        ]))
        .unwrap();
        let files = vec![
            "src/legacy/new.ts".to_owned(),
            "src/legacy/new.test.ts".to_owned(),
            "src/legacy/_tests_/helper.ts".to_owned(),
            "src/core/new.ts".to_owned(),
        ];
        let hits = options.hits(&files);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].file, "src/legacy/new.ts");
        assert_eq!(hits[0].message, "Legacy folder is frozen");
        assert!(
            serde_json::from_value::<FrozenZoneOptions>(serde_json::json!([{ "paths": [] }]))
                .is_err()
        );
    }
}
