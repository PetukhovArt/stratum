use std::collections::BTreeMap;

use camino::Utf8PathBuf;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use stratum_core::{severity::Severity, structure::Structure, text::Messages};

use crate::{ActorConfig, FeatureConfig, SystemConfig};

/// The whole `stratum.config.jsonc` document.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub version: u32,
    #[serde(default)]
    pub project: ProjectConfig,
    /// Merged with the `extends` parent field by field; a child list replaces the parent's list.
    #[serde(default)]
    pub structure: Structure,
    /// Merged with the `extends` parent by `id`: a child entry overrides the parent entry field by field.
    #[serde(default)]
    pub layers: Vec<LayerConfig>,
    /// Keyed by rule slug. Merged with the `extends` parent by slug, field by field.
    #[serde(default)]
    pub rules: BTreeMap<String, RuleConfig>,
    /// Appended after the `extends` parent's overrides; the last matching block wins per rule.
    #[serde(default)]
    pub overrides: Vec<OverrideBlock>,
    /// Keyed by feature id (`^[\w.-]+$`). A feature is its `entry` modules plus every module they
    /// reach by static imports, type-only imports included. Without it, every folder or file
    /// directly in the first layer with `slices: true` is a feature, a folder a nested layer
    /// claims included. A child map replaces the `extends` parent's map.
    #[serde(default)]
    #[schemars(schema_with = "crate::features::schema")]
    pub features: BTreeMap<String, FeatureConfig>,
    /// The systems this project talks to, and this project itself as the one with `self`. A
    /// child list replaces the `extends` parent's list.
    #[serde(default)]
    pub systems: Vec<SystemConfig>,
    /// A project's own wording for `lint` output, overriding the built-in text: `titles` by rule
    /// slug, `texts` by catalog key (`stratum-lint messages` lists both). Display only: the
    /// baseline and Code Quality fingerprints stay keyed on the built-in text. Merged with the
    /// `extends` parent key by key.
    #[serde(default)]
    pub messages: Messages,
    /// The roles of the people who use the systems, drawn above them on the System level.
    /// Needs `systems`. A child list replaces the `extends` parent's list.
    #[serde(default)]
    pub actors: Vec<ActorConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(untagged)]
pub enum Extends {
    One(String),
    Many(Vec<String>),
}

impl Extends {
    #[must_use]
    pub fn as_slice(&self) -> &[String] {
        match self {
            Self::One(one) => std::slice::from_ref(one),
            Self::Many(many) => many.as_slice(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    /// A config file path relative to this file, or a built-in preset: `stratum:recommended`, `stratum:fsd`.
    #[serde(default)]
    pub extends: Option<Extends>,
    /// Globs relative to the project root, on top of the built-in defaults (`node_modules`,
    /// `dist`, `out`, `build`, `coverage`, `.git`, `*.d.ts`). Matching files and directories are
    /// never walked or parsed; imports of them make no edge. `!glob` un-ignores; the last matching
    /// glob wins. Appended after the `extends` parent's list.
    #[serde(default)]
    pub ignore: Vec<String>,
    /// Globs relative to the project root of the files the program starts from: the roots of
    /// reachability for `stratum/unused-exports` and `stratum/unreachable-modules`. Required when
    /// either rule is on; each glob must match a source file that `ignore` does not ignore, a
    /// module or a file outside every layer (read for its imports only). A child list replaces
    /// the `extends` parent's list.
    #[serde(default)]
    pub entry_points: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LayerConfig {
    pub id: String,
    /// Directory relative to the project root; a module belongs to the layer with the longest matching path.
    #[schemars(with = "String")]
    pub path: Utf8PathBuf,
    /// Ids of the layers this layer may import from.
    #[serde(default)]
    pub depends_on: Vec<String>,
    /// Each direct child of `path`, folder or source file, is a slice: a container isolated from its siblings.
    #[serde(default)]
    pub slices: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enforce_entry: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RuleConfig {
    pub severity: Severity,
    /// Rule-specific, validated against the rule when the config loads: unknown keys are errors.
    #[serde(default)]
    pub options: serde_json::Value,
    /// A `.rhai` script relative to the project root that implements this slug as a plugin rule.
    #[serde(default)]
    #[schemars(with = "Option<String>")]
    pub script: Option<Utf8PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct OverrideBlock {
    /// Globs matched against forward-slash paths relative to the project root.
    pub files: Vec<String>,
    #[serde(default)]
    pub rules: BTreeMap<String, OverrideRule>,
}

/// Severity only: options and scripts come from the base `rules` entry.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct OverrideRule {
    pub severity: Severity,
}
