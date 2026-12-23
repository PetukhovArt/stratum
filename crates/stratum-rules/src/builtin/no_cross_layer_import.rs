use serde::Deserialize;
use stratum_core::text::{Key, Text};
use stratum_core::{
    ids::{LayerId, ModuleId, RuleId},
    severity::Severity,
    types::Layer,
    violation::Violation,
};
use stratum_graph::CompoundGraph;

use crate::builtin::edge::{EdgeJudge, Finding, edge_violations, is_type_only_edge};
use crate::ids::NO_CROSS_LAYER_IMPORT;
use crate::rule::Rule;

#[derive(Debug, Default, Clone, Copy)]
pub struct NoCrossLayerImport;

#[derive(Debug, Default, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoCrossLayerImportOptions {
    #[serde(default)]
    pub ignore_type_only: bool,
}

impl Rule for NoCrossLayerImport {
    type Scope = ModuleId;
    type Options = NoCrossLayerImportOptions;

    fn id(&self) -> RuleId {
        NO_CROSS_LAYER_IMPORT
    }
    fn slug(&self) -> &'static str {
        "stratum/no-cross-layer-import"
    }
    fn default_severity(&self) -> Severity {
        Severity::Error
    }

    fn edge_judge(&self) -> Option<EdgeJudge<NoCrossLayerImportOptions>> {
        Some(EdgeJudge(|graph, from, to, options| {
            judge(graph, from, to, *options)
        }))
    }

    fn check(
        &self,
        graph: &CompoundGraph,
        scope: ModuleId,
        options: &NoCrossLayerImportOptions,
        severity: Severity,
    ) -> Vec<Violation> {
        edge_violations(graph, scope, self.id(), severity, |to| {
            judge(graph, scope, to, *options)
        })
    }
}

pub(crate) fn may_import(from: &Layer, to: LayerId) -> bool {
    from.id == to || from.depends_on.contains(&to)
}

pub(crate) fn judge(
    graph: &CompoundGraph,
    from: ModuleId,
    to: ModuleId,
    options: NoCrossLayerImportOptions,
) -> Option<Finding> {
    if options.ignore_type_only && is_type_only_edge(graph, from, to) {
        return None;
    }
    let from_layer = graph.layers.get(&graph.modules.get(&from)?.layer)?;
    let to_layer = graph.modules.get(&to)?.layer;
    if may_import(from_layer, to_layer) {
        return None;
    }
    let from_layer_name = &from_layer.name;
    let to_layer_name = graph
        .layers
        .get(&to_layer)
        .map_or_else(|| format!("layer#{}", to_layer.raw()), |l| l.name.clone());
    Some(Finding {
        message: Text::new(Key::CrossLayerImport)
            .arg("from", from_layer_name)
            .arg("to", &to_layer_name),
        fix: Some(
            Text::new(Key::CrossLayerImportFix)
                .arg("from", from_layer_name)
                .arg("to", to_layer_name),
        ),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    use stratum_core::{
        edge::EdgeKind,
        ids::{ContainerId, LayerId},
        purity::Purity,
        types::{Bindings, Import, Layer, Module},
        violation::SourceLocation,
        visibility::VisibilityScope,
    };

    fn module(id: u32, layer_raw: u32, path: &str) -> Module {
        Module {
            id: ModuleId::new(id),
            path: PathBuf::from(path),
            container: ContainerId::new(layer_raw),
            layer: LayerId::new(layer_raw),
            purity: Purity::new(2).unwrap(),
            visibility: VisibilityScope::Public,
            exports: stratum_core::types::Exports::default(),
            calls: vec![],
            imports: vec![],
            suppressions: vec![],
            local_refs: vec![],
        }
    }

    fn build_graph(
        layers: &[(u32, &str, Vec<u32>)],
        modules: Vec<Module>,
        edges: &[(u32, u32)],
    ) -> CompoundGraph {
        let mut g = CompoundGraph::empty();
        for (id, name, deps) in layers {
            g.layers.insert(
                LayerId::new(*id),
                Layer {
                    id: LayerId::new(*id),
                    name: (*name).into(),
                    path: PathBuf::from(format!("src/{name}")),
                    depends_on: deps.iter().map(|i| LayerId::new(*i)).collect(),
                    slices: false,
                    enforce_entry: false,
                },
            );
        }
        for m in modules {
            let node = g.deps.add_node(m.id);
            g.node_index.insert(m.id, node);
            g.modules.insert(m.id, m);
        }
        for (a, b) in edges {
            let na = g.node_index[&ModuleId::new(*a)];
            let nb = g.node_index[&ModuleId::new(*b)];
            g.deps.add_edge(na, nb, EdgeKind::Static);
        }
        g
    }

    #[test]
    fn allowed_dep_is_not_flagged() {
        let g = build_graph(
            &[(1, "features", vec![2]), (2, "shared", vec![])],
            vec![
                module(10, 1, "src/features/cart.ts"),
                module(20, 2, "src/shared/http.ts"),
            ],
            &[(10, 20)],
        );
        let viols = NoCrossLayerImport.check(
            &g,
            ModuleId::new(10),
            &NoCrossLayerImportOptions::default(),
            Severity::Error,
        );
        assert!(viols.is_empty());
    }

    #[test]
    fn upward_dep_is_flagged() {
        let g = build_graph(
            &[(1, "features", vec![2]), (2, "shared", vec![])],
            vec![
                module(10, 1, "src/features/cart.ts"),
                module(20, 2, "src/shared/http.ts"),
            ],
            &[(20, 10)],
        );
        let viols = NoCrossLayerImport.check(
            &g,
            ModuleId::new(20),
            &NoCrossLayerImportOptions::default(),
            Severity::Error,
        );
        assert_eq!(viols.len(), 1);
        assert_eq!(viols[0].rule, NO_CROSS_LAYER_IMPORT);
        assert_eq!(viols[0].modules, vec![ModuleId::new(20), ModuleId::new(10)]);
    }

    #[test]
    fn ignore_type_only_skips_pure_type_edges_but_flags_mixed_edges() {
        let mut type_only = module(20, 2, "src/shared/http.ts");
        type_only.imports.push(Import {
            specifier: "../features/cart".into(),
            location: SourceLocation { line: 1, column: 1 },
            kind: EdgeKind::Static,
            type_only: true,
            bindings: Bindings::None,
            target: Some(ModuleId::new(10)),
        });
        let g = build_graph(
            &[(1, "features", vec![2]), (2, "shared", vec![])],
            vec![module(10, 1, "src/features/cart.ts"), type_only],
            &[(20, 10)],
        );
        let opts = NoCrossLayerImportOptions {
            ignore_type_only: true,
        };
        assert!(
            NoCrossLayerImport
                .check(&g, ModuleId::new(20), &opts, Severity::Error)
                .is_empty()
        );

        let mut mixed = module(21, 2, "src/shared/mixed.ts");
        mixed.imports.push(Import {
            specifier: "../features/cart".into(),
            location: SourceLocation { line: 1, column: 1 },
            kind: EdgeKind::Static,
            type_only: true,
            bindings: Bindings::None,
            target: Some(ModuleId::new(10)),
        });
        mixed.imports.push(Import {
            specifier: "../features/cart".into(),
            location: SourceLocation { line: 2, column: 1 },
            kind: EdgeKind::Static,
            type_only: false,
            bindings: Bindings::None,
            target: Some(ModuleId::new(10)),
        });
        let g2 = build_graph(
            &[(1, "features", vec![2]), (2, "shared", vec![])],
            vec![module(10, 1, "src/features/cart.ts"), mixed],
            &[(21, 10)],
        );
        assert_eq!(
            NoCrossLayerImport
                .check(&g2, ModuleId::new(21), &opts, Severity::Error)
                .len(),
            1
        );
    }

    #[test]
    fn self_layer_dep_is_allowed() {
        let g = build_graph(
            &[(1, "features", vec![])],
            vec![
                module(10, 1, "src/features/a.ts"),
                module(11, 1, "src/features/b.ts"),
            ],
            &[(10, 11)],
        );
        let viols = NoCrossLayerImport.check(
            &g,
            ModuleId::new(10),
            &NoCrossLayerImportOptions::default(),
            Severity::Error,
        );
        assert!(viols.is_empty());
    }
}
