#![forbid(unsafe_code)]

pub mod builtin;
pub mod docs;
pub mod ids;
pub mod options;
mod paths;
pub mod registry;
pub mod rule;
pub mod runner;
pub mod scope;
mod severity;
pub use severity::{EffectiveSeverities, FileSeverities};
pub mod territory;

pub use builtin::co_change::{
    CO_CHANGE_SLUG, CoChange, CoChangeMiss, CoChangeOptions,
    DEFAULT_MESSAGE as CO_CHANGE_DEFAULT_MESSAGE,
};
pub use builtin::composer_scope::ComposerScope;
pub use builtin::container_breadth::ContainerBreadth;
pub use builtin::deep_module::DeepModule;
pub use builtin::depth_ratio::DepthRatio;
pub use builtin::frozen_zone::{
    DEFAULT_MESSAGE as FROZEN_ZONE_DEFAULT_MESSAGE, FROZEN_ZONE_SLUG, FrozenZone, FrozenZoneHit,
    FrozenZoneOptions,
};
pub use builtin::import_policy::{ImportPolicy, ImportPolicyOptions};
pub use builtin::interface_breadth::{InterfaceBreadth, InterfaceBreadthOptions};
pub use builtin::miller_limit::MillerLimit;
pub use builtin::missing_entry::MissingEntry;
pub use builtin::module_docs::ModuleDocs;
pub use builtin::naming::Naming;
pub use builtin::no_barrel::NoBarrel;
pub use builtin::no_circular_deps::NoCircularDeps;
pub use builtin::no_cross_layer_import::NoCrossLayerImport;
pub use builtin::promotion_pressure::PromotionPressure;
pub use builtin::public_api::PublicApi;
pub use builtin::purity::PurityRule;
pub use builtin::reachability_policy::{ReachabilityPolicy, ReachabilityPolicyOptions};
pub use builtin::restricted_calls::{RestrictedCalls, RestrictedCallsOptions, tracked_calls};
pub use builtin::sibling_isolation::SiblingIsolation;
pub use builtin::slice_fan_in::SliceFanIn;
pub use builtin::stage_mixing::StageMixing;
pub use builtin::suppression::Suppression;
pub use builtin::unclaimed_folder::{
    UNCLAIMED_FOLDER_SLUG, UnclaimedFolder, UnclaimedFolderOptions,
};
pub use builtin::unreachable_modules::UnreachableModules;
pub use builtin::unused_dependencies::{
    DEFAULT_ENTRIES, DependencyCheck, ManifestField, UnusedDependencies, UnusedDependenciesOptions,
};
pub use builtin::unused_exports::UnusedExports;
pub use builtin::visibility_scope::VisibilityScope as VisibilityScopeRule;
pub use builtin::zone_breadth::ZoneBreadth;
pub use options::{
    ComposerScopeOptions, ContainerBreadthOptions, DeepModuleOptions, DepthRatioOptions,
    FolderCase, MillerLimitOptions, ModuleDocsOptions, NamingOptions, NoBarrelOptions,
    NoCircularDepsOptions, PromotionPressureOptions, SliceFanInOptions, SuppressionOptions,
    UnusedExportsOptions, ZoneBreadthOptions,
};

pub use docs::RuleDoc;
pub use registry::{DynRule, DynRuleAdapter, RuleRegistry};
pub use runner::{run_all, run_all_with_registry};

pub use ids::{
    CO_CHANGE, COMPOSER_SCOPE, CONTAINER_BREADTH, DEEP_MODULE, DEPTH_RATIO, FROZEN_ZONE,
    IMPORT_POLICY, INTERFACE_BREADTH, MILLER_LIMIT, MISSING_ENTRY, MODULE_DOCS, NAMING, NO_BARREL,
    NO_CIRCULAR_DEPS, NO_CROSS_LAYER_IMPORT, PROMOTION_PRESSURE, PUBLIC_API, PURITY,
    REACHABILITY_POLICY, RESTRICTED_CALLS, SIBLING_ISOLATION, SLICE_FAN_IN, STAGE_MIXING,
    SUPPRESSION, UNCLAIMED_FOLDER, UNREACHABLE_MODULES, UNUSED_DEPENDENCIES, UNUSED_EXPORTS,
    VISIBILITY_SCOPE, ZONE_BREADTH,
};
pub use rule::{EmptyOptions, Rule};
pub use scope::{ProjectScope, RuleScope};
