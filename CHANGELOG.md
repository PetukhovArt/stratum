# Changelog

## Unreleased

- Breaking: removed `stratum-lsp` and the `stratum-lsp` Claude Code plugin; for per-edit checks run `stratum-lint --files <edited files> --format jsonl` from your harness, or `stratum-lint --changed --format agent` before finishing

## 0.10.0 (2026-12-23)

- Added rule `stratum/frozen-zone`: on `lint --changed[=REF]` and `diff --base REF`, reports newly added, untracked, copied or renamed files matching a policy's `paths` and not its `allow` (allowing renames within the same zone only via `allow` or `stratum-ignore stratum/frozen-zone -- <reason>`); modifying existing files in a frozen zone passes
- Added package specifier matching to `stratum/import-policy`: policies can now deny bare or scoped npm packages such as `solid-js`, `solid-js/*` and `pixi.js` (respecting `from`, `except_from` and `allow`)
- Added `enforce_entry` option on layer declarations: when `true`, `stratum/public-api` enforces imports from other layers to go through the layer's entry file instead of reaching internal modules (`skip_serializing_if` keeps `stratum init` output unchanged when `false`)
- Added `ignore_type_only` option to `stratum/no-cross-layer-import` and `stratum/import-policy`: skips pure type-only imports while continuing to report runtime and mixed imports
- Added rule `stratum/interface-breadth` (off by default): reports exported TypeScript interfaces and object/intersection type aliases declaring more than `max_members` members (default 15)
- Added array support for `project.extends`: accepts a list of presets and/or config files merged left to right with cycle detection across branches

## 0.9.0 (2026-11-13)

- Added `actors` and, per system, `external`, `description`, `via` and `uses` to the config's `systems`: the visualizer's Architecture → System level draws the roles above the product, external systems below it with a dashed border and an "external" tag, the declared relations as dotted labelled arrows, and a "via N modules" channel whose modules the details list, each opening its code or Module focus; `stratum-lint c4 --level system` draws the same

## 0.8.0 (2026-11-11)

- Added rule `stratum/unclaimed-folder`: for each layer listed in `layers`, a direct child folder that no declared layer, private zone, segment or `allow` glob claims is reported, so a new folder no longer falls into a wide parent layer and gets its `depends_on` in silence; a layer id no layer declares fails the run with exit 2 (off by default)
- Added a `slice` key to `stratum/co-change` policies: every slice directory that holds a changed `when` file needs a changed `require` file under it, so a DTO changed in `src/domain/connections` is no longer covered by a migration added in `src/domain/scenes`; one finding per directory in `lint --changed` and in the `diff --base` report

## 0.7.0 (2026-11-04)

- Added a Contract section to the visualizer: selecting an import edge or a bundle lists the names that cross it, each resolved through barrels to its declaration, and a name opens the Code panel on the import line and the declaration
- Added `features` to the config and `stratum-lint features`: a feature is its entry modules plus everything they import statically; without the key, each folder or file directly in the first sliced layer is one; the visualizer filters every view to the chosen features, marks modules two of them share and can hide modules most features use (`visualize --feature ID` preselects)
- Added the Architecture view (key `6`) to the visualizer: System, Containers, Components and Code levels with breadcrumbs, `Enter` to go down and `Backspace` to go up
- Added `systems` to the config: the contracts of other systems (`proto` services, `rust-attr` functions such as `tauri::command`) and the calls into them (`invoke("name")`, clients made by a `createClient(Service)` factory); the System level shows each channel's contracts with their callers as `file:line`, and a feature is credited only with the calls inside the declarations it uses
- Added `stratum-lint c4`: a Mermaid C4 diagram of the system, container or component level, narrowed by `--feature`, laid out so arrows miss boxes and labels; GitLab and GitHub render it in a description
- Added `stratum-lint export --out DIR`: the visualizer as a static site for GitLab or GitHub Pages, with source text only under `--with-source`
- Added a guide to the visualizer (`?` or the header button): what each view answers, step-by-step use cases and the controls, in English and Russian; the side panels toggle from status bar buttons and the canvas legend folds, and both remember the choice
- Changed Architecture → Containers to one scene with or without features: blocks in ranked rows, right-angle links with shared trunks and hub stubs, and a click on any link or stub opens its contract; blocks no longer drag (saved positions and Reset layout are gone) and the rule breaks / ≥ N imports / all edge filter gives way to "N weaker links hidden · click a block"
- Changed Merge request → Diff region to fit the canvas at a readable zoom: it shows one box per changed folder in its layer lane (path, `+added −removed`, rule-break count, stage change, deleted files), lanes wrap to the canvas shape, and each rule break is a folder-to-folder arrow labelled with the rule; hovering a folder draws its changes with other folders, one right-angle arrow per folder pair labelled `+a −r`; a click on a folder, a changed file or a change opens that folder's modules, each with its `+a −r`, and the folders they touch, a folder with many changes draws only its rule breaks until a module is hovered or clicked, and Esc returns to all folders
- Removed the visualizer's Container map view (key `4`): Architecture → Containers shows the units, the bundles between them and each bundle's contract, and Matrix shows the imports and rule breaks between layers

## 0.6.0 (2026-11-03)

- Added config block `messages`, a project's own wording for messages and rule titles: `texts` overrides the built-in template of a message or fix by its catalog key and `titles` prints `<title>. ` before every message of a rule, in every reporter; the baseline and GitLab Code Quality fingerprints stay keyed on the built-in text, so adding or changing `messages` keeps every baseline entry and fingerprint. An unknown key or rule slug, or a text with other placeholders than its template, fails the run with exit 2
- Added `stratum-lint messages`: every message key with its built-in template and placeholders, and every built-in rule slug, as text or `--format json`, the starting point for a project's own wording
- Added prebuilt binaries for macOS x64, Linux arm64 and Windows arm64, on npm, Homebrew and Scoop
- Changed the visualizer to open in the browser's language when one of its languages matches and none was chosen before
- Changed the fix of `stratum/no-cross-layer-import` to warn against moving business logic into shared to get around the rule and to suggest an interface in the lower layer with the implementation in the upper one; the message, the baseline and fingerprints are unchanged
- Changed `stratum/container-breadth`, `stratum/miller-limit` and `stratum/module-docs` to `off` by default and in both presets: code is now read mostly by agents, and folder-breadth limits, fan-in-per-file limits and navigation docs no longer pay for their noise; a config that sets a severity still turns them on
- Changed `stratum-lint init` to write the full `structure` (entries, segments, private zones) and each rule's `options`, so the written config is usable as is
- Changed zero-config and `init` to infer `slices: true` for a layer where at least half of the folders, and at least 2, hold an entry file, and `structure.segments` from folder names under at least 3 units and 30% of the units of one layer; with a sliced layer, `public-api` and `sibling-isolation` stay at their `stratum:recommended` severity
- Changed `stratum/no-barrel` to report only an entry file that re-exports and does nothing else: every statement an `export … from`, an `export * from` or an import whose bindings it re-exports; an index with its own functions, constants or dynamic `import()` is no longer a barrel
- Fixed a slice whose name is listed in `structure.segments`, such as `src/services/config`, being read as a segment: a direct folder of a `slices: true` layer is always a slice
- macOS: Fixed `stratum-lsp` treating a file as two documents when the editor and the disk spell its path in different case

## 0.5.0 (2026-10-28)

- Breaking: `stratum-lint baseline` writes `stratum.baseline.json` version 2, which 0.4.0 and older cannot read: upgrade every `stratum-lint` and `stratum-lsp` that reads the baseline, including CI pins, to 0.5.0, then run `stratum-lint baseline --prune` once to convert it
- Changed the baseline file to one line per entry, `<rule> <file> <message digest>[ x<count>]`, with the message replaced by an 8-hex-digit digest: about 3.5× smaller, so an agent that opens it reads a fraction of the tokens; a version 1 file is still read and matches the same violations
- Changed `baseline --check` to print the message digest instead of the message for each grown entry

## 0.4.0 (2026-10-27)

- Added rule `stratum/co-change`: on `lint --changed` and `diff --base`, a changed file matching `when` needs a changed file matching `require`; `stratum-ignore stratum/co-change -- <reason>` in the changed file acknowledges a false alarm
- Added rule `stratum/reachability-policy`: a denied module reachable from a `from` file through any chain of imports is reported with the chain; `ignore_dynamic` and `ignore_type_only` skip lazy and type-only imports
- Added a `forbid` option to `stratum/suppression`: a comment that starts with a listed foreign directive, such as `eslint-disable` or `@ts-ignore`, is an error on its line; with a baseline only new ones fail
- Added rule `stratum/unused-dependencies`: a package.json dependency nothing imports, and an imported package package.json does not declare; `@types/*`, CLI packages run from `scripts` and tool configs such as `vite.config.ts` are counted (off by default)
- Added `count_ignored_importers` and `ignore_type_exports` options to `stratum/unused-exports`: an export only tests import, or a type export, is no longer reported
- Fixed `project.entry_points` rejecting an entry file outside every layer, such as `src/main.tsx`: it is read for its imports, so what it imports is no longer reported by `unreachable-modules` and `unused-exports`

## 0.3.0 (2026-10-26)

- Added `ignore_type_only` and `ignore_dynamic` options to `stratum/no-circular-deps`: a cycle closed only by `import type` or by dynamic `import()` is no longer reported

## 0.2.0 (2026-10-18)

- Breaking: `--format json` is version 2: rules are named by slug (`stratum/no-circular-deps`, `custom/<name>`) and paths are relative to ROOT
- Breaking: config validation is strict: an unknown key, rule slug or option, a wrongly typed option, a `depends_on` naming an undeclared layer or a bad glob fails with exit 2 and names the key
- Breaking: `structure.private` defaults to `[]`; `_shared` comes from the `stratum:recommended` preset, so a config without `extends` that relied on it must set `"structure": { "private": ["_shared"] }`
- Breaking: stage is renamed to purity for the 1–4 rank: `// @stratum-purity N`, rule `stratum/purity`, Rhai `m.purity`; baseline entries keyed by the old slug go stale
- Breaking: `stratum/cross-entity-pattern` is replaced by `stratum/slice-fan-in` (option `max_fan_in`, off by default), and no folder name is hard-coded any more
- Breaking: calibrated defaults: `miller-limit` `max_children` 7 → 20, `deep-module` `max_exports` 12 → 20, `depth-ratio` `min_ratio` 3.0 → 1.0
- Breaking: Graph Snapshot v3 (ROOT-relative paths, private zones, territories); the Visualizer accepts only v3
- Breaking: `project.root` is removed, `overrides` set `severity` only, and the editor extensions for VS Code, Zed and WebStorm are removed (`stratum-lsp` stays)
- Breaking: "suggestion" is renamed to "fix" in Rhai (`fix`; `suggestion` still works with a deprecation warning), `/api/violations` and the terminal output; `--format json` v2 keeps the field name `suggestion`
- Added `--format jsonl`, the finding contract v1 for agents and harnesses: one object per finding, and every finding carries a non-empty `fix` (see `docs/harness.md`)
- Added `--format agent`, `--files`, `--changed[=REF]`, `--max` and `--baseline` / `--no-baseline` for end-of-turn gates
- Added `stratum-lint baseline [--prune]` and `baseline --check[=REF]`, so a legacy codebase reports only new violations
- Added exit code 3: no error in scope, but the baseline holds an entry fixed in scope; both CI templates treat it as a pass
- Added inline suppression `// stratum-ignore <slug> -- <reason>`, checked by the new `stratum/suppression` rule
- Added `stratum-lint diff --base REF`: the architecture drift of a merge request as markdown, with the imports that break a rule and new cycles
- Added `--format gitlab` (Code Quality) and `--format github` (annotations), and CI templates for GitLab and GitHub that run with no outbound internet (see `docs/ci.md`)
- Added `stratum-lint context <file>`: where a file, existing or planned, sits and what it may and may not import
- Added `stratum-lint explain <slug>` and `stratum-lint rules`, with built-in docs for every rule
- Added configurable structure: `layers[].slices` and `structure` (`entries`, `segments`, `private`); containers, their evolution stage and private zones come from the folder tree
- Added config `extends` with the presets `stratum:recommended` and `stratum:fsd`, `project.ignore`, `project.entry_points` and `stratum.schema.json`
- Added rules `public-api`, `sibling-isolation`, `import-policy`, `restricted-calls`, `stage-mixing`, `container-breadth`, `zone-breadth`, `missing-entry`, `no-barrel`, `composer-scope`, `naming` and `module-docs`
- Added rules `unused-exports` and `unreachable-modules`, which follow imports from `project.entry_points`
- Added an optional `fix` text to every `restricted-calls` entry and `import-policy` policy, shown as the finding's fix
- Added `restricted-calls` matching of member calls: `obj.name`, `*.name` and `ns.name()` on a namespace import
- Added `import.meta.glob('<pattern>')` edges, `.mts` / `.cts` sources and export counting, Vue `<script setup>` macros included
- Added Rhai `m.imports` (with `specifier`, `line`, `type_only`), `fn check(m, options)` and an optional `fn doc()`
- Added a graph cache (`--cache-dir`, `STRATUM_CACHE_DIR`): warm runs reparse only changed files, and findings never depend on the cache
- Added Claude Code plugins `stratum` (skill) and `stratum-lsp`, and `docs/agents-snippet.md` for Codex, Cursor and other agents; the npm package ships `stratum-lsp` too
- Added the rewritten Visualizer (SolidJS + SVG): Module focus, Matrix, Merge request, Container map, Module set and Bench views, EN / RU, fonts bundled for offline use
- Added `visualize --base REF`, `--config` and `--no-open`, and the `/api/context` and `/api/drift` endpoints
- Changed `stratum/no-circular-deps` to one finding per cycle with up to three imports to break, each with how many modules it frees
- Changed `stratum-lsp` to answer `initialize` at once, re-parse unsaved buffers in memory, honour the config and baseline, and rebuild when either changes
- Changed `deep-module`, `depth-ratio`, `miller-limit` and `promotion-pressure` to count real exports and importers, each importer once
- Changed `visibility-scope` to report imports into private zones; before, every module was public
- Changed zero-config to apply the `stratum:recommended` severities, with the rules that need declared structure off
- Changed the configured severity to cap a rule's findings: a rule may report lower, never higher
- Changed `miller-limit` to report at `info` by default
- Changed cold lint to run about 6× faster on a 4,000-module project (parallel walk and parse, linear rule passes)
- Fixed import findings pointing at line 1 instead of the import statement
- Fixed Vue `<script>` blocks with quoted attributes such as `generic="T extends X<Y>"` losing their body
- Fixed `diff --base` failing when an entry point does not exist at the base
- Removed the Visualizer's single-graph overview, replaced by the Container map

## 0.1.0 (2026-05-18)

- Added `stratum-lint` with `lint`, `init`, `snapshot`, `visualize` and `diff`
- Added 9 rules: `no-cross-layer-import`, `no-circular-deps`, `stage-purity`, `miller-limit`, `depth-ratio`, `visibility-scope`, `cross-entity-pattern`, `deep-module` and `promotion-pressure`
- Added TS / JS / JSX / TSX parsing via OXC, and Vue SFC `<script>` blocks
- Added `stratum-lsp` with hover, document links and diagnostics
- Added Rhai custom rules, terminal / JSON / SARIF output, `stratum.config.jsonc` with overrides and a JSON schema, and `--watch`
