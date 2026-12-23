#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct RuleDoc {
    pub summary: String,
    pub why: String,
    pub fix: String,
    /// One `name: meaning (default)` line per option; empty when the rule takes none.
    pub options: Vec<String>,
}

#[must_use]
pub fn builtin(slug: &str) -> Option<RuleDoc> {
    let (summary, why, fix, options): (&str, &str, &str, &[&str]) = match slug {
        "stratum/no-cross-layer-import" => (
            "A module may import only from its own layer and from the layers listed in its layer's `depends_on`.",
            "Layers fix the direction of dependencies; one import outside `depends_on` couples a layer to code it must not know, and the layering stops holding.",
            "Move the imported code into a layer the importer may reach (usually a lower one such as shared), pass it in from above instead of importing it, or add the target layer to `depends_on` if the dependency is intended.",
            &[
                "ignore_type_only: ignore type-only imports: `import type`, `export type ... from`, or every imported name marked `type` (false)",
            ],
        ),
        "stratum/no-circular-deps" => (
            "Reports every import cycle: two or more modules that reach each other through imports, or a module importing itself. One finding per cycle, at its anchor (the member with the smallest project-relative path), on the line of the anchor's first import into the cycle. The message gives the number of modules and about how many imports close the cycle; the fix names up to three imports to break, best first, each with how many modules breaking it frees from the cycle. The finding's modules start with the endpoints of those imports. With an `ignore_*` option, a module's imports of another all of which the option ignores do not count toward any cycle.",
            "Modules in a cycle cannot be loaded, tested or changed in isolation, and cycles break initialisation order at runtime.",
            "Break the cycle at one of the imports the fix names: extract the piece both sides need into a lower module, or invert the dependency (callback, interface, event). Per-file overrides do not apply; only the project-wide severity does.",
            &[
                "ignore_type_only: ignore type-only imports: `import type`, `export type ... from`, or every imported name marked `type` (false)",
                "ignore_dynamic: ignore dynamic `import()` and `import.meta.glob()` (false)",
            ],
        ),
        "stratum/purity" => (
            "Every module has a purity rank from 1 (pure) to 4 (side effects), default 2, set by a `// @stratum-purity N` line in the file's leading comments. A module may import only modules whose purity is <= its own.",
            "Purer code that imports impurer code inherits its side effects and stops being testable and reusable on its own.",
            "Move the shared logic into a module at or below the importer's purity, raise the importer's `@stratum-purity` if it really is impure, or inject the impure dependency from the composition root.",
            &[],
        ),
        "stratum/miller-limit" => (
            "Reports a module with fan-in above `max_children`: distinct modules outside its outer container (its slice in a `slices: true` layer, else its layer) whose layer may import it, i.e. is its own layer or lists it in `depends_on`. Importers whose layer does not declare it count toward stratum/promotion-pressure instead, so the two rules never count the same importer. Without any `depends_on` (zero-config) every importer is undeclared and this rule reports nothing.",
            "A module that many legitimate consumers reach is a change hotspot: every edit ripples into all of them.",
            "Split it so each consumer imports only the part it needs, or hide it behind a smaller facade.",
            &["max_children: max distinct declared importers from other containers (20)"],
        ),
        "stratum/depth-ratio" => (
            "Reports a module whose ratio (modules in its outer container, nested containers included: its slice in a `slices: true` layer, else its layer) / (its exports) is below `min_ratio`. Exports are counted as in stratum/deep-module; modules that export nothing are skipped.",
            "A shallow module exposes many names relative to the code around it, so its callers must know more than the container hides.",
            "Hide exports that only the container uses, merge related ones behind one entry point, or split the module.",
            &["min_ratio: minimum container_size / exports ratio (1.0)"],
        ),
        "stratum/visibility-scope" => (
            "A module inside a private-zone folder (named in `structure.private`; `stratum:recommended` sets `_shared`) may be imported only by modules under that folder's parent. When zones nest, the innermost one decides. Every other module is public.",
            "A private zone holds what a folder's own children share; by convention it is visible to its direct siblings only, so outside code cannot grow a dependency on those internals.",
            "Import through the entry of the container that owns the zone, move the importer under the zone's parent, or move the code out of the zone if it is meant to be shared.",
            &[],
        ),
        "stratum/slice-fan-in" => (
            "Reports a slice imported by more than `max_fan_in` distinct other slices, from any layer; several modules of one importing slice count once. Slices are the direct children of a layer declared `slices: true`. The message lists the importers as `<layer>/<slice>`.",
            "A slice that many slices reach turns into a god object; any change to it ripples through all of them.",
            "Narrow the slice's entry or split it so each importer reaches only the part it needs; code every slice needs may belong in a lower layer.",
            &["max_fan_in: max distinct importing slices per slice (5)"],
        ),
        "stratum/public-api" => (
            "An import from outside a container (a slice, sub-unit or nested container; layers are exempt unless `enforce_entry: true`) must target that container's entry file (`structure.entries`, e.g. `index.ts`). The outermost container that holds the target but not the importer is checked. When that container has no entry file, the message says so.",
            "By convention the outside reaches a unit only through its entry (`index.ts`); a deep import binds the importer to internals, so every internal move becomes a breaking change.",
            "Import from the container's entry, export the needed name from the entry, or add an entry file if the container has none.",
            &[],
        ),
        "stratum/sibling-isolation" => (
            "Reports an import between two different slices or sub-units that share a parent container, at any depth. Nested containers, and the entry-bearing children of a layer without `slices`, are not isolated.",
            "Siblings that import each other stop being independent units: neither can change, move or be deleted alone, and their parent no longer is the one place that composes them.",
            "Move the shared code down (to a lower layer or the parent's private zone), or compose the two siblings in their parent. To allow chosen cross-imports, set this rule to off in an `overrides` block matching those importers.",
            &[],
        ),
        "stratum/restricted-calls" => (
            "Reports a call to a listed function name outside the files matched by `allow`, at the call's line. A plain identifier callee matches, and so does a local alias of an imported listed name (`import { inject as i }`, then `i()`), and so does `ns.inject()` on a namespace import. An entry `obj.name` matches a member call on `obj`, `*.name` any member call.",
            "Some functions (DI `inject`/`provide`, global state setters) must be called from one designated place so that the wiring stays in one spot.",
            "Call the wrapper the policy's message names, or move the call into a file matched by `allow`.",
            &[
                "options: a list of policies; a call is reported by the first policy that lists its name and does not allow its file, e.g. [{ \"calls\": [\"inject\", \"provide\"], \"allow\": [\"**/_shared/*-scope.ts\"], \"message\": \"Use useXxxScope()\" }]",
                "calls: function names; a local alias of an imported name matches too (required)",
                "allow: globs of files where the calls are allowed, forward slashes relative to the project root ([])",
                "message: text of the violation; the called name is appended (\"Call restricted by restricted-calls\")",
                "fix: what to use instead, module and export; replaces the rule's generic fix in the finding (none)",
            ],
        ),
        "stratum/stage-mixing" => (
            "Reports a container (layers are exempt) with both segment folders (`structure.segments`) and, directly inside it, sub-unit folders or other plain folders (no entry file, not a segment: a domain folder next to the segments).",
            "Segments (stage 3) and sub-units (stage 4) are two different ways to split a container; mixing them leaves code that belongs to no sub-unit next to code that does. A domain folder beside the segments splits the same code a second way.",
            "Pick one: move the segment folders' code into sub-units, or fold the sub-units and domain folders back into segments.",
            &[],
        ),
        "stratum/container-breadth" => (
            "Reports a folder that holds too much directly inside it, at any depth, by three limits. Heterogeneous: a container (layers are exempt) with more than `max_kinds` kinds; a kind is a child folder, or the child files sharing a stem before the first dot (`foo.ts`, `foo.test.ts` and `foo.vue` are one kind), and the entry file and private zones do not count. Homogeneous: a segment or collection folder, or a sliced layer root counting its slices, with more than `max_items` items. Composer: a stage-4 container (it has sub-units) with more than `max_root_files` files directly at its root (counted by stem, its entry file excluded), since a composer wires its sub-units together and holds no logic of its own. A folder with a single file is reported at info at most. The message names the stage to evolve to. Private zones are checked by stratum/zone-breadth.",
            "Past about seven kinds a reader can no longer hold a folder in mind (Miller's limit), so the container is due to move to its next stage; a long flat list of like things hides which of them matter, and logic in a composer's root hides the composition.",
            "Group the files into segment folders (stage 3), or split them into sub-units with their own entry file (stage 4); split a long homogeneous folder by theme; move a composer's logic into a sub-unit; inline a folder that holds one file.",
            &[
                "max_kinds: max kinds directly in one container (6)",
                "max_items: max items in one segment, collection or sliced layer root (20)",
                "max_root_files: max files directly at the root of a stage-4 container (4)",
            ],
        ),
        "stratum/deep-module" => (
            "Reports a module that exports more than `max_exports` names. Counted: distinct top-level export names (declarations, `export { }`, `export { } from`, `export * as ns from`, types included, overloads and merged declarations once), `export default` and `export =` as 1, and every `export * from` as 1 (the message flags these: the real surface may be larger). CommonJS `module.exports` is not counted. Vue SFC: the exports of a plain `<script>` (its default export counts 1) plus, in `<script setup>`, each `defineProps` / `defineEmits` member, each `defineExpose` property and each `defineModel` call; a props or emits type that is not a type literal or a local interface / object type alias counts 1.",
            "A module with a wide interface is shallow: callers must learn many names instead of one small interface hiding the work.",
            "Hide names only the module's own container needs, group related exports behind one facade, or split the module along its responsibilities.",
            &["max_exports: max exported names (20)"],
        ),
        "stratum/promotion-pressure" => (
            "Reports a module imported by at least `threshold` distinct modules outside its outer container (its slice in a `slices: true` layer, else its layer) whose layer does not list the module's layer in `depends_on`. Declared importers count toward stratum/miller-limit instead.",
            "Code reached from layers that do not declare it sits too high; moving it lower makes those imports legal instead of leaving each one a cross-layer violation.",
            "Move it into the lowest layer that all its dependents already depend on (often shared), or add the dependency to `depends_on` if it is intended.",
            &["threshold: min distinct undeclared importers from other containers (5)"],
        ),
        "stratum/zone-breadth" => (
            "Reports a private-zone folder (`structure.private`) with more than `max_kinds` kinds directly inside it, at any depth. Kinds are counted as in stratum/container-breadth.",
            "A private zone holds what its siblings share; once it grows past what a reader can hold in mind (Miller's limit) it is a second, unstructured container.",
            "Group the zone's files into folders by purpose, or promote a cohesive group into a sub-unit with its own entry file.",
            &["max_kinds: max kinds directly in one private zone (6)"],
        ),
        "stratum/missing-entry" => (
            "Reports a folder with internal structure (a segment folder or a private zone directly inside it) but no entry file (`structure.entries`).",
            "A folder with parts is a unit, and a unit needs one file to be reached through; without it importers reach into its segments and its public surface is undefined.",
            "Add an entry file that exports the unit's public surface, or flatten the folder if it is not a unit.",
            &[],
        ),
        "stratum/unclaimed-folder" => (
            "For each layer listed in `layers`, reports a direct child folder of the layer folder that holds a module and that nothing claims: it is not the path of a declared layer or an ancestor of one, not a private zone or a segment folder (its name in `structure.private`, or in `structure.segments` outside a `slices: true` layer), and matches no `allow` glob. Files directly in the layer folder are fine. One finding per folder, at line 1 of its first module by path; the finding holds every module of the folder, so `--changed` and `--files` report it when any of them is in scope. A layer id in `layers` that no layer declares is a config error.",
            "A module belongs to the layer with the longest matching path. A wide layer whose parts are nested layers with narrow `depends_on` gives a new folder nobody declared the widest rights in silence, and the layer map stops describing the code.",
            "Declare a layer for the folder with its own `depends_on`, move the folder into a declared layer, or add it to `allow` when the parent layer's rights are what it needs.",
            &[
                "layers: ids of the layers whose direct child folders must be claimed ([])",
                "allow: globs of folders, relative to the project root, that may stay in the parent layer ([])",
            ],
        ),
        "stratum/no-barrel" => (
            "Reports an entry file (`structure.entries`) that only re-exports, every statement an `export … from`, an `export * from` or an import whose bindings it re-exports, used as a barrel where it hurts: directly inside a segment folder, and, in the layers named in `layers`, at the layer root.",
            "A segment is a group of files, not a unit. A barrel over it, or over a layer every other layer imports, makes each importer load all of it, hides which file provides a name and invites import cycles.",
            "Delete the barrel and import the files directly; in a global layer, import from the file or from a sub-unit's entry.",
            &[
                "layers: ids of layers whose root may not hold a barrel; stratum:fsd sets [\"shared\"] ([])",
            ],
        ),
        "stratum/composer-scope" => (
            "Reports a stage-4 container (it has sub-units) whose private zone holds no file matching `scope_file`. It reports nothing while `scope_file` is unset.",
            "A composer wires its sub-units together; the scope file in its private zone is the one place that wiring lives, so sub-units never reach for each other.",
            "Add a file matching `scope_file` to the composer's private zone and move the wiring into it.",
            &[
                "scope_file: glob of the file name each composer must have in its private zone; stratum:fsd sets \"*-scope.*\" (unset)",
            ],
        ),
        "stratum/naming" => (
            "Reports folder names that break the naming convention: a name not in the `folder_case`, a name listed in `reserved`, and with `duplicate_slices` a slice whose name another slice of any layer already has, or differs from one only by a plural `s`. Each check is off until its option is set.",
            "Names are how a reader finds code; catch-all names say nothing about content, and two slices with near-identical names split one concept in two.",
            "Rename the folder to the convention, name it after what it holds instead of its kind, or merge the duplicate slices.",
            &[
                "folder_case: required case of folder names, `kebab`; stratum:fsd sets kebab (unset)",
                "reserved: folder names not allowed; stratum:fsd sets hooks, helpers, types, utils, components ([])",
                "duplicate_slices: report duplicate and plural slice names; stratum:fsd sets true (false)",
            ],
        ),
        "stratum/module-docs" => (
            "Checks navigation docs against the folder tree. It reports nothing while `nav_file` is unset. Reported: a layer root, a container (slice, sub-unit, nested container) or a private zone without a `nav_file`; a `nav_file` inside a segment or collection folder, which are no units; and a `requires_key` entry in a folder's `nav_file` frontmatter that goes against the imports: the required folder imports the requiring one, or both are sibling containers. A required folder inside the requiring one (or the reverse), or outside the layers (a root architecture doc), is fine.",
            "Navigation docs let an agent or a newcomer find code without reading it. Documents should depend in the direction code may import, or the docs describe links the code must not have.",
            "Add the nav file to the folder, merge a segment's or collection's nav file into the one of the folder that owns it, or drop the `requires` entry and move the shared part down into a folder both may depend on.",
            &[
                "nav_file: file name of a folder's navigation doc; the rule is inert without it (unset)",
                "requires_key: frontmatter key listing what the doc presupposes, as paths relative to the project root of folders or of their docs; inline `[a, b]`, scalar and `- a` block forms are read (\"requires\")",
            ],
        ),
        "stratum/unused-exports" => (
            "Reports an export that no module reachable from `project.entry_points` imports. Names are followed through `export { x } from` and `export * from`; an entry point's own exports count as used, and so does a `.vue` default export that is imported. Exports of unreachable modules are left to `stratum/unreachable-modules`. Needs `project.entry_points`: enabling the rule without them is a config error. An entry point outside every layer counts as an importer. With `count_ignored_importers`, the source files inside the layers that `project.ignore` ignores (tests) are read for their imports only: the names they import count as used, they are not linted and they make no module reachable. Blind spots: other importers in files outside the layers (or, without the option, ignored ones) are invisible, and so are non-literal dynamic imports.",
            "An export nobody takes widens a module's interface for no caller and keeps code alive that nothing runs.",
            "Delete the export, and the code when nothing else uses it, or make it module-private. If it is reached in a way Stratum cannot see, add the importing file to `project.entry_points`; if only tests use it, set `count_ignored_importers`.",
            &[
                "count_ignored_importers: imports from files ignored by `project.ignore` inside the layers, such as tests, count as use; the built-in ignores (`node_modules`, `dist`, ...) are never read (false)",
                "ignore_type_exports: do not report `export type`, `export interface` and type-only re-exports (false)",
            ],
        ),
        "stratum/unreachable-modules" => (
            "Reports a module that no file in `project.entry_points` reaches through imports of any kind (static, dynamic, type-only, side-effect). Needs `project.entry_points`: enabling the rule without them is a config error. An entry point may lie outside every layer; it is read for its imports only. Blind spots: other importers in files outside the layers or ignored by `project.ignore` (such as tests) are invisible, and so are non-literal dynamic imports.",
            "A module nothing reaches is dead weight: it is maintained, linted and read for no effect.",
            "Delete the module, or import it from where it is used. If it is started some other way (a script, a worker), add it to `project.entry_points`.",
            &[],
        ),
        "stratum/suppression" => (
            "Checks `// stratum-ignore <slug>[, <slug>] -- <reason>` directives (also `/* */`). A directive covers the next line only; there is no file scope, and findings on a folder or the whole project cannot be suppressed. Reported as an error, with the directive suppressing nothing: a missing reason or an unknown slug. Reported as a warning: a valid directive that suppresses nothing. With `forbid`, also reported as an error: every comment in a module that starts with a listed foreign directive, one finding per line; an entry matches its longer forms (`eslint-disable` matches `eslint-disable-next-line`, not `eslint-disabled`). Comments are found per line of the file on disk: `//`, `/*`, `<!--` and the `*` lines of a block comment, so a string that looks like a comment counts too. The message names the directive and no line number, so a baseline accepts today's directives and only a new one fails.",
            "A suppression without a reason, or one that no longer hides anything, is noise that rots into a permanent exception and hides real problems. Foreign directives hide what another tool found, outside any review.",
            "Write the reason after `--`, correct the slug, or delete the directive once the line no longer breaks the rule. For a forbidden directive, fix what it hides and delete it; to keep the existing ones, accept them into the baseline.",
            &[
                "forbid: foreign directives no comment may start with, e.g. [\"eslint-disable\", \"@ts-ignore\", \"@ts-expect-error\", \"@ts-nocheck\"] ([])",
            ],
        ),
        "stratum/unused-dependencies" => (
            "Compares the packages the code imports with ROOT's package.json. Unused: a package declared in one of `fields` that nothing imports, reported at its line in package.json. Unlisted: a bare specifier imported by a module, an entry point or an `entries` file whose package no field in `fields` declares, reported once per file at the first import. Every import counts, static, dynamic, `require()`, type-only and side-effect, from modules, entry points outside the layers, files ignored by `project.ignore` inside the layers (tests), and `entries` files. `@types/foo` is used when `foo` is imported (`@types/scope__name` for `@scope/name`, `@types/node` for a Node builtin), a type-only import is listed by its `@types` package, and a bare builtin name (`buffer`) also uses a declared package of that name, a browser polyfill. With `scripts`, a package whose binary a package.json script runs is used; binaries come from `node_modules/<package>/package.json` `bin`, else the package's own name. Skipped: Node builtins, `#imports`, URL and `virtual:` specifiers, imports resolved to a module (aliases), and the package's own name. Blind spots: only ROOT's package.json (no workspaces), an unresolved path alias looks like a package, and a package loaded by name (a plugin in a config string, global types such as `@types/jest`) looks unused; list those in `ignore`.",
            "A dependency nothing uses slows every install and widens the supply chain for no effect; an import of an undeclared package works only by hoisting or a transitive dependency and breaks on the next lockfile change.",
            "Remove the unused package from package.json, or add the imported one to it. For a package used in a way Stratum cannot see, add a glob to `ignore`; for a config file outside the layers, add it to `entries`.",
            &[
                "check: which findings to report, `unused` and `unlisted` (unused, unlisted)",
                "fields: the package.json fields that declare a package and are checked for unused ones; also `peerDependencies`, `optionalDependencies` (dependencies, devDependencies)",
                "ignore: globs of package names never reported, e.g. `@types/*` ([])",
                "entries: globs relative to ROOT of files outside the layers whose imports count, such as vite or vitest configs; `*` stays within one folder (*.config.{js,cjs,mjs,ts,cts,mts})",
                "scripts: a package whose binary a package.json script runs is used (true)",
            ],
        ),
        "stratum/reachability-policy" => (
            "Reports a module matching `deny` (and not `allow`) that a module matching `from` reaches through imports, at any depth: `import-policy` judges one import, this rule the whole chain. `from` may also match an entry point outside every layer. One finding per `from` file and policy, at that file's first import on the chain, naming the shortest import chain to the nearest denied module and how many more denied modules it reaches. The chain's modules are the finding's modules, so `--changed` reports it when any file on the chain changed. Imports of packages and of ignored files end a chain; non-literal dynamic imports are not followed.",
            "Bundle and runtime boundaries (a worker and the DOM, client and server code, production and test helpers) break through indirect imports that no single-import policy sees.",
            "Cut the chain at one of its imports: inject the dependency from above, split the module that pulls the denied code, or move the denied code behind a dynamic import and set `ignore_dynamic`.",
            &[
                "options: a list of policies, each checked on its own, e.g. [{ \"from\": [\"src/workers/*.ts\"], \"deny\": [\"src/**/dom/**\"], \"message\": \"Workers have no DOM\" }]",
                "from: globs of the files whose imports are followed, forward slashes relative to the project root (required)",
                "deny: globs of the modules none of them may reach (required)",
                "allow: globs of denied modules that are fine after all ([])",
                "ignore_dynamic: do not follow dynamic `import()` and `import.meta.glob()` (false)",
                "ignore_type_only: do not follow type-only imports (false)",
                "message: text of the violation; the chain is appended (\"Denied module reachable by reachability-policy\")",
                "fix: what to do instead; replaces the rule's generic fix in the finding (none)",
            ],
        ),
        "stratum/co-change" => (
            "A diff-mode rule: when the change touches a file matching a policy's `when`, at least one file matching its `require` must change too. With `slice`, the check runs per slice directory, as in `import-policy`: every directory matching the glob that holds a changed `when` file needs a changed `require` file under it. It runs in `lint --changed[=REF]`, one finding per policy, or per slice directory, at line 1 of the first changed `when` file, and in `diff --base REF`, as a section of the report; plain `lint`, `baseline` and the LSP never run it. Globs match every changed path relative to the project root, source or not, untracked files included. A changed `when` file that holds `stratum-ignore stratum/co-change -- <reason>` on any line, in any comment syntax, acknowledges the policy for that change; outside a diff the directive is never reported as hiding nothing. Blind spots: the directive stays after the merge and acknowledges every later change of that file until deleted, and `--changed` without REF sees only uncommitted changes.",
            "Some changes are only correct in pairs: a schema with its migration, a public API with its docs, a config type with its version bump. A reviewer catches the missing half late; the gate catches it on the change.",
            "Change a file matching `require` in the same change, or, when the pair truly does not apply, add `stratum-ignore stratum/co-change -- <reason>` to the changed file and delete it after the merge.",
            &[
                "options: a list of policies, each checked on its own, e.g. [{ \"when\": [\"src/api/schema/**\"], \"require\": [\"docs/api/**\", \"CHANGELOG.md\"], \"message\": \"API schema changed without docs\" }]",
                "when: globs of the changed files that trigger the policy, forward slashes relative to the project root (required)",
                "require: globs of which at least one file must change too (required, not empty)",
                "slice: glob of slice directories, e.g. src/domain/*, as in import-policy; each slice directory holding a changed when file needs a changed require file under it, one finding per directory, and a when file under none is checked as without slice (none)",
                "message: text of the violation; the files and globs are appended (\"Files that change together changed alone\")",
                "fix: what to change; replaces the rule's generic fix in the finding (none)",
            ],
        ),
        _ => return extra_builtin(slug),
    };
    Some(RuleDoc {
        summary: summary.into(),
        why: why.into(),
        fix: fix.into(),
        options: options.iter().map(|o| (*o).to_string()).collect(),
    })
}

fn extra_builtin(slug: &str) -> Option<RuleDoc> {
    let (summary, why, fix, options): (&str, &str, &str, &[&str]) = match slug {
        "stratum/frozen-zone" => (
            "A diff-mode rule: reports every newly added or untracked file matching a policy's `paths` and not its `allow`. Runs in `lint --changed[=REF]` and `diff --base REF`; plain `lint`, `baseline` and the LSP never run it.",
            "Legacy folders being phased out should shrink, never grow with new production files.",
            "Move the new file into a target layer outside the frozen zone, or add `stratum-ignore stratum/frozen-zone -- <reason>` to the file.",
            &[
                "options: a list of policies, e.g. [{ \"paths\": [\"src/legacy/**\"], \"allow\": [\"**/*.test.ts\"] }]",
                "paths: globs of frozen directories/files (required)",
                "allow: globs exempt from the freeze ([])",
                "message: text of the violation (\"New file added to a frozen zone\")",
                "fix: what to do instead (none)",
            ],
        ),
        "stratum/interface-breadth" => (
            "Reports exported TypeScript interfaces and object/intersection type aliases declaring more than `max_members` members.",
            "A single god-interface or wide model type forces every consumer and test to depend on fields it does not need.",
            "Split the type into focused smaller contracts or narrow the exported surface.",
            &["max_members: max members in an exported interface or object type alias (15)"],
        ),
        _ => return None,
    };
    Some(RuleDoc {
        summary: summary.into(),
        why: why.into(),
        fix: fix.into(),
        options: options.iter().map(|o| (*o).to_string()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use crate::registry::RuleRegistry;

    #[test]
    fn every_builtin_rule_is_documented() {
        let registry = RuleRegistry::with_builtins();
        let undocumented: Vec<&str> = registry
            .rules()
            .iter()
            .filter(|r| r.doc().is_none())
            .map(|r| r.slug())
            .collect();
        assert!(undocumented.is_empty(), "{undocumented:?}");
    }
}
