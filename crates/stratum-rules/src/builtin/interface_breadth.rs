use serde::Deserialize;
use stratum_core::{
    ids::{ModuleId, RuleId},
    severity::Severity,
    text::{Key, Text},
    violation::Violation,
};
use stratum_graph::CompoundGraph;

use crate::ids::INTERFACE_BREADTH;
use crate::rule::Rule;

#[derive(Debug, Default, Clone, Copy)]
pub struct InterfaceBreadth;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterfaceBreadthOptions {
    #[serde(default = "default_max_members")]
    pub max_members: u32,
}

const fn default_max_members() -> u32 {
    15
}

impl Default for InterfaceBreadthOptions {
    fn default() -> Self {
        Self {
            max_members: default_max_members(),
        }
    }
}

impl Rule for InterfaceBreadth {
    type Scope = ModuleId;
    type Options = InterfaceBreadthOptions;

    fn id(&self) -> RuleId {
        INTERFACE_BREADTH
    }
    fn slug(&self) -> &'static str {
        "stratum/interface-breadth"
    }
    fn default_severity(&self) -> Severity {
        Severity::Off
    }

    fn check(
        &self,
        graph: &CompoundGraph,
        scope: ModuleId,
        options: &InterfaceBreadthOptions,
        severity: Severity,
    ) -> Vec<Violation> {
        let Some(module) = graph.modules.get(&scope) else {
            return vec![];
        };
        module
            .exports
            .decls
            .iter()
            .filter_map(|decl| {
                let count = decl.members?;
                if count <= options.max_members {
                    return None;
                }
                let message = Text::new(Key::InterfaceBreadth)
                    .arg("name", &decl.name)
                    .arg("count", count)
                    .arg("limit", options.max_members);
                let fix = Text::new(Key::InterfaceBreadthFix).arg("name", &decl.name);
                Some(Violation {
                    rule: self.id(),
                    severity,
                    message: message.en(),
                    file: module.path.clone(),
                    location: decl.location,
                    modules: vec![scope],
                    edge: None,
                    fix: Some(fix.en()),
                    message_text: Some(message),
                    fix_text: Some(fix),
                })
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use stratum_core::{
        ids::{ContainerId, LayerId},
        purity::Purity,
        types::{ExportDecl, ExportOrigin, Exports, Module},
        violation::SourceLocation,
        visibility::VisibilityScope,
    };

    #[test]
    fn flags_only_exported_types_above_max_members() {
        let mut g = CompoundGraph::empty();
        let id = ModuleId::new(0);
        let node = g.deps.add_node(id);
        g.node_index.insert(id, node);
        g.modules.insert(
            id,
            Module {
                id,
                path: PathBuf::from("types.ts"),
                container: ContainerId::new(0),
                layer: LayerId::new(0),
                purity: Purity::new(2).unwrap(),
                visibility: VisibilityScope::Public,
                exports: Exports {
                    decls: vec![
                        ExportDecl {
                            name: "Small".into(),
                            type_only: true,
                            location: SourceLocation { line: 1, column: 1 },
                            origin: ExportOrigin::Local,
                            members: Some(4),
                        },
                        ExportDecl {
                            name: "GodModel".into(),
                            type_only: true,
                            location: SourceLocation {
                                line: 10,
                                column: 1,
                            },
                            origin: ExportOrigin::Local,
                            members: Some(20),
                        },
                        ExportDecl {
                            name: "fnValue".into(),
                            type_only: false,
                            location: SourceLocation {
                                line: 40,
                                column: 1,
                            },
                            origin: ExportOrigin::Local,
                            members: None,
                        },
                    ],
                    ..Exports::default()
                },
                calls: vec![],
                imports: vec![],
                suppressions: vec![],
                local_refs: vec![],
            },
        );
        let hits = InterfaceBreadth.check(
            &g,
            id,
            &InterfaceBreadthOptions { max_members: 15 },
            Severity::Warning,
        );
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].location.line, 10);
        assert!(hits[0].message.contains("GodModel"));
        assert!(hits[0].message.contains("20"));
    }
}
