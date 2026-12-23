# Configuration and custom rules

`stratum.config.jsonc` at the project root (ROOT) configures everything; `--config PATH` points the CLI elsewhere, while `stratum-lsp` always reads `ROOT/stratum.config.jsonc`. Without a config (zero-config), every folder under `src/` becomes a layer, with no `depends_on`, slices and segments are inferred from the folders (see [configuration.md](configuration.md)), and the `stratum:recommended` severities apply, except that `stratum/zone-breadth` and `stratum/missing-entry` are off, and so are `stratum/public-api` and `stratum/sibling-isolation` unless some layer is inferred sliced: without declared layers and structure they flood the first run. `stratum/visibility-scope` stays on, since private zones are found by folder name. `stratum-lint init` writes the inferred config.
Editors and agents validate the file against [`stratum.schema.json`](../stratum.schema.json): add `"$schema": "<path or URL>/stratum.schema.json"`.

Customization goes from cheapest to most flexible: a preset via `extends`, `layers` and `structure`, rule `severity` / `options` and `overrides`, the declarative `stratum/import-policy` and `stratum/restricted-calls` rules, and Rhai scripts.

## Top-level keys

| Key | Meaning |
|---|---|
| `version` | required, `1` |
| `project.extends` | a config file relative to this one, a preset (`stratum:recommended`, `stratum:fsd`), or an array of them merged left to right |
| `project.ignore` | globs of files kept out of the graph |
| `project.entry_points` | globs of the files the program starts from; required by `stratum/unused-exports` and `stratum/unreachable-modules` |
| `structure` | folder and file names that shape containers |
| `layers` | `[{ id, path, depends_on?, slices?, enforce_entry? }]` |
| `rules` | by slug: `{ severity, options?, script? }` |
| `overrides` | `[{ files, rules: { <slug>: { severity } } }]` |

Errors fail every command that loads the config with exit code 2 and are reported by `stratum-lsp` via `window/showMessage`: an unknown key at any level (`project.root` included), an unknown rule slug in `rules` or `overrides`, an option the rule does not take or a wrongly typed one (the message names the slug and the key), `options` or `script` in an override, a `depends_on` naming an undeclared layer, an invalid `project.ignore` or `overrides[].files` glob, an unknown preset, an `extends` cycle.

## Layers and slices

```jsonc
"layers": [
  { "id": "app",      "path": "src/app",      "depends_on": ["features", "shared"] },
  { "id": "features", "path": "src/features", "depends_on": ["shared"], "slices": true },
  { "id": "shared",   "path": "src/shared" }
]
```

- `path` is relative to ROOT. A file belongs to the layer with the longest matching path; a file outside every layer is not in the graph and nothing reports it.
- `depends_on` lists the layers this layer may import (`stratum/no-cross-layer-import`). A layer may always import itself.
- `slices: true` makes each direct child of the layer folder a slice, folder or source file. Slices of one layer may not import each other (`stratum/sibling-isolation`) and are reached from outside only through their entry (`stratum/public-api`).

## `structure`: containers from the folder tree

```jsonc
"structure": {
  "entries":  ["index.ts", "index.tsx", "index.js", "index.jsx", "index.vue"],  // default
  "segments": [],                                                              // default; stratum:fsd sets model, ui, api, lib, config
  "private":  []                                                               // default; stratum:recommended sets _shared
}
```

Names match whole path components, never substrings. Containers are derived from these names and the file set, never declared one by one:

- Each layer is a container. An entry file directly in the layer folder is the layer's entry, never a slice.
- In a `slices: true` layer, each direct child is a slice. A file slice is its own entry.
- Below a slice, sub-unit or nested container, a direct child folder that holds an entry file is a **sub-unit**: isolated from its sibling sub-units, reached from outside only through its entry.
- An entry-bearing folder deeper down (under a segment or collection folder, or directly under a layer without `slices`) is a **nested** container: reached through its entry, not isolated from its siblings.
- A **segment** folder (`segments`) groups a container's files by purpose and is never a container. A folder without an entry file is a **collection** folder: its files belong to the enclosing container.
- A **private zone** (`private`) is never a container. A module under `D/<zone>/...` may be imported only from under `D` (`stratum/visibility-scope`); when zones nest, the innermost wins.
- Each container has a stage: 1 for a file slice, 4 when it has a sub-unit child, 3 when it has a segment folder child, 2 otherwise. Private zones count toward neither.

Placement depends only on the set of file paths: adding an `index.ts` turns a collection folder into a container. `stratum-lint context <file>` prints the container, stage and entry a file gets.

## `extends`: presets and shared configs

```jsonc
{ "version": 1, "project": { "extends": "stratum:fsd" } }
```

- `stratum:recommended`: sets `structure.private` to `_shared` and the severities in the table below. `deep-module`, `promotion-pressure` and `import-policy` are not listed and run at their default severity unless set to `"off"`.
- `stratum:fsd`: extends `stratum:recommended`; adds the Feature-Sliced Design layers `app → pages → widgets → features → entities → shared` under `src/<layer>`, each depending on every layer below it, with `slices: true` on pages, widgets, features and entities; sets `structure.segments` to `model, ui, api, lib, config`; tightens the severities in the fsd column.

A parent may extend further; a cycle is an error. Merge, child over parent:

| Key | Merge |
|---|---|
| `layers` | by `id`; a child entry overrides only the fields it sets (`path`, `depends_on`, `slices`), new ids are appended |
| `rules` | by slug; a child entry overrides only the fields it sets (`{ "severity": "off" }` keeps the parent's `options`) |
| `overrides` | parent blocks first, then the child's |
| `project` | field by field; `ignore` appends: parent globs first, then the child's |
| `structure` | field by field; a child list replaces the parent's list |
| anything else | the child's value |

## Rules, severities and options

`rules` is keyed by slug. `severity` is `error`, `warning`, `info` or `off`; a built-in absent from the merged config runs at its default severity. Only `error` makes `lint` exit 1.

| Slug | Default | recommended | fsd | Options (default) |
|---|---|---|---|---|
| `stratum/no-cross-layer-import` | error | warning | warning | `ignore_type_only` (false) |
| `stratum/no-circular-deps` | error | error | error | `ignore_type_only` (false), `ignore_dynamic` (false) |
| `stratum/purity` | error | warning | warning | none |
| `stratum/visibility-scope` | error | error | error | none |
| `stratum/public-api` | warning | warning | error | none |
| `stratum/sibling-isolation` | warning | warning | error | none |
| `stratum/import-policy` | error | | | list of policies, below |
| `stratum/reachability-policy` | error | | | list of policies, below |
| `stratum/co-change` | error | | | list of policies, below |
| `stratum/frozen-zone` | error | | | list of policies, below |
| `stratum/restricted-calls` | off | off | off | list of policies, below |
| `stratum/stage-mixing` | off | off | error | none |
| `stratum/container-breadth` | off | off | off | `max_kinds` (6), `max_items` (20), `max_root_files` (4) |
| `stratum/zone-breadth` | warning | warning | error | `max_kinds` (6) |
| `stratum/missing-entry` | warning | warning | error | none |
| `stratum/unclaimed-folder` | off | off | off | `layers` ([]), `allow` ([]) |
| `stratum/no-barrel` | warning | warning | error | `layers` ([]) |
| `stratum/composer-scope` | warning | warning | warning | `scope_file` (unset) |
| `stratum/naming` | warning | off | warning | `folder_case` (unset), `reserved` ([]), `duplicate_slices` (false) |
| `stratum/module-docs` | off | off | off | `nav_file` (unset), `requires_key` ("requires") |
| `stratum/unused-exports` | off | off | off | `count_ignored_importers` (false), `ignore_type_exports` (false) |
| `stratum/unreachable-modules` | off | off | off | none |
| `stratum/unused-dependencies` | off | | | `check` (unused, unlisted), `fields` (dependencies, devDependencies), `ignore` ([]), `entries` (*.config.{js,cjs,mjs,ts,cts,mts}), `scripts` (true) |
| `stratum/suppression` | error | error | error | `forbid` ([]) |
| `stratum/slice-fan-in` | off | off | warning | `max_fan_in` (5) |
| `stratum/miller-limit` | off | off | off | `max_children` (20) |
| `stratum/promotion-pressure` | info | | | `threshold` (5) |
| `stratum/deep-module` | info | | | `max_exports` (20) |
| `stratum/depth-ratio` | info | info | info | `min_ratio` (1.0) |
| `stratum/interface-breadth` | off | | | `max_members` (15) |

The metric rules' limits are calibrated on a real project, see [calibration.md](calibration.md); none of them is ever `error`. The fsd preset also sets `no-barrel` `layers: ["shared"]`, `composer-scope` `scope_file: "*-scope.*"`, and `naming` `folder_case: "kebab"`, `reserved: ["hooks", "helpers", "types", "utils", "components"]`, `duplicate_slices: true`. `unused-exports` and `unreachable-modules` are off in both presets; set `project.entry_points` and turn them on at `warning`. Turning either on without entry points is a config error.

`stratum-lint explain <slug>` prints what a rule checks, why, how to fix a hit, and its options; `stratum-lint rules` lists the effective severity of every rule.
`// @stratum-purity N` (1 pure to 4 side effects, default 2) in a file's leading comments sets its purity for `stratum/purity`.

The configured severity is a cap: a rule may report a finding at a lower severity, never a higher one. `container-breadth` reports a single-file folder at `info` at most.

## `overrides`: severity by glob

```jsonc
"overrides": [
  { "files": ["src/legacy/**", "**/*.stories.ts"], "rules": { "stratum/no-cross-layer-import": { "severity": "off" } } }
]
```

- `files` are globs matched against forward-slash paths relative to ROOT.
- An override sets `severity` only; `options` and `script` come from the `rules` entry. Every slug must exist.
- Blocks apply in order; for each rule the last matching block wins. The file is the violation's file; `stratum/no-circular-deps` reports whole cycles, so only its project-wide severity applies.
- Overridden files stay in the graph and still make cycles and importers. Use `project.ignore` for code that is not part of the architecture.

## `project.ignore`: files outside the graph

```jsonc
"project": { "ignore": ["src/public/**", "**/__tests__/**", "**/*.test.ts", "!**/build"] }
```

Globs relative to ROOT. An ignored file is not walked, parsed or put in the graph, and an import of it makes no edge, like an import of a package. A matching directory is skipped whole, so nothing under it can be un-ignored.
Built-in defaults come first in every config, zero-config included: `**/node_modules`, `**/dist`, `**/out`, `**/build`, `**/coverage`, `**/.git`, `**/*.d.ts`. The last matching glob wins; `!glob` un-ignores.

## `project.entry_points`: `unused-exports` and `unreachable-modules`

```jsonc
"project": { "entry_points": ["src/main.ts", "src/**/*.stories.ts", "src/workers/*.worker.ts"] }
```

Globs relative to ROOT naming the files the program starts from: the scripts of your HTML pages, workers, Storybook stories, whatever a bundler or runtime loads by path. Each glob must match at least one source file that `project.ignore` does not ignore; one that matches none stops the run with exit code 2 and names the glob.

An entry point may lie outside every layer, such as `src/main.tsx` next to `src/app` and `src/shared`. Such a file is read for its imports only: what it imports is reachable and the names it imports are used, but it is no module, so no rule checks it. To find these files Stratum walks each glob's leading literal folder (`src` for `src/**/*.stories.ts`, ROOT for `**/*.ts`) outside the layers, skipping ignored folders; prefer globs that start with a folder.

- `unreachable-modules` follows every import from the entry points, static, dynamic, type-only or side-effect, and reports each module it never reaches.
- `unused-exports` reports an export of a reachable module that no reachable module imports. A name imported from a barrel is followed through `export { x } from` and `export * from` to the module that declares it; a re-export alone uses nothing. A namespace import, `require()`, `import()` or `import.meta.glob()` uses every export of its target. Entry points' exports count as used, and so does the default export of an imported `.vue` file. Exports of unreachable modules are left to `unreachable-modules`.

`unused-exports` options, both `false` by default:

```jsonc
"stratum/unused-exports": { "severity": "warning", "options": { "count_ignored_importers": true, "ignore_type_exports": true } }
```

- `count_ignored_importers`: the source files inside the layers that `project.ignore` ignores (tests, stories) are read for their imports only. A name one of them imports counts as used; the file itself is not linted, and it makes no module reachable for `unreachable-modules`. The built-in ignores (`node_modules`, `dist`, `*.d.ts`, ...) are never read.
- `ignore_type_exports`: `export type`, `export interface` and type-only re-exports are not reported.

Blind spots: the graph only holds modules, so it cannot see importers outside it:

- Files outside the layers or ignored by `project.ignore` (tests, an Electron main process outside `src`) do not count as importers unless they are entry points, or, with `count_ignored_importers`, ignored files inside a layer. What only they use looks dead. List those files or their targets in `entry_points`, or accept the findings.
- Non-literal dynamic imports (`` import(`./pages/${name}.vue`) ``) are not followed. Neither is a worker started with `new Worker(new URL("./x.worker.ts", import.meta.url))`; list worker files in `entry_points`.

## `stratum/import-policy`: import boundaries without scripting

`options` is a list of policies. An import is reported once, with the message of the first policy that denies it.
Globs are matched against paths relative to ROOT; `*` stays within one path segment, `**` crosses segments.

| Key | Meaning |
|---|---|
| `from` | importing files (required) |
| `except_from` | importing files the policy skips |
| `deny` | imported files (required) |
| `allow` | imported files exempt from `deny`, e.g. a slice's `index.ts` |
| `slice` | glob of directories; an import between two files under the same matching directory is allowed |
| `message` | violation text; the imported path is appended |
| `fix` | what to use instead, module and export; it becomes the finding's `fix`. Without it the rule's generic fix applies |

```jsonc
"stratum/import-policy": {
  "severity": "error",
  "options": [
    { "from": ["src/shared/**"], "deny": ["src/shared/legacy/**"], "message": "legacy is frozen" }
  ]
}
```

"X only via Y": say what to use instead in `fix`, so the finding tells the author (or an agent) the replacement:

```jsonc
{
  "from": ["src/features/**"], "deny": ["src/shared/api/http.ts"],
  "message": "http client is not imported directly",
  "fix": "Import `fetchJson` from `src/shared/api/index.ts`"
}
```

Only imports that resolve to files inside a layer are in the graph: bare package imports (`vue`) cannot be denied, and type-only imports count as imports.
Slice isolation and entry-only access need no policy: declare `slices: true` and use `stratum/sibling-isolation` and `stratum/public-api`. A config translated from an eslint-plugin-boundaries setup (billing, catalog and invoices are slices under `src/features`; the rest maps to `entry_points`, `import-policy`, `overrides` and `restricted-calls`):

```jsonc
{
  "version": 1,
  "layers": [
    { "id": "app",      "path": "src/app",      "depends_on": ["features", "shared"] },
    { "id": "features", "path": "src/features", "depends_on": ["shared"], "slices": true },
    { "id": "shared",   "path": "src/shared",   "depends_on": [] },
    { "id": "legacy",   "path": "src/legacy",   "depends_on": ["features", "shared"] }
  ],
  "project": { "entry_points": ["src/app/main.ts", "src/**/*.stories.ts", "src/app/workers/*.worker.ts"] },
  "overrides": [
    { "files": ["src/legacy/**"], "rules": { "stratum/no-cross-layer-import": { "severity": "off" } } }
  ],
  "rules": {
    "stratum/sibling-isolation": { "severity": "error" },
    "stratum/public-api": { "severity": "error" },
    "stratum/import-policy": {
      "severity": "error",
      "options": [{
        "from": ["src/features/**"],
        "except_from": ["**/*.stories.ts"],
        "slice": "src/features/*",
        "deny": ["src/features/*/**"],
        "allow": ["src/features/*/index.ts"],
        "message": "Import a slice through its index",
        "fix": "Import from `src/features/<slice>/index.ts`"
      }]
    },
    "stratum/restricted-calls": {
      "severity": "warning",
      "options": [{ "calls": ["fetch"], "allow": ["src/shared/api/**"], "message": "Use the api client" }]
    }
  }
}
```

## `stratum/reachability-policy`: what an entry may pull in

`import-policy` judges one import; `reachability-policy` judges the whole chain. `options` is a list of policies, each checked on its own:

```jsonc
"stratum/reachability-policy": { "severity": "error", "options": [
  {
    "from": ["src/workers/*.ts"],
    "deny": ["src/**/dom/**", "src/**/*.test-utils.ts"],
    "allow": ["src/shared/dom/types.ts"],
    "ignore_type_only": true,
    "ignore_dynamic": true,
    "message": "Workers have no DOM",
    "fix": "Pass the data in a message instead of importing the DOM helper"
  }
] }
```

| Key | Meaning |
|---|---|
| `from` | globs of the files whose imports are followed: modules, or entry points outside every layer (required) |
| `deny` | globs of the modules none of them may reach, at any depth (required) |
| `allow` | globs of denied modules that are fine after all |
| `ignore_dynamic` | do not follow `import()` and `import.meta.glob()`: a lazy chunk is not part of the bundle (default `false`) |
| `ignore_type_only` | do not follow `import type` and imports of types only (default `false`) |
| `message` | text of the violation; the chain is appended |
| `fix` | what to do instead; replaces the rule's generic fix in the finding |

One finding per `from` file and policy, on the line of that file's first import on the chain. The message names the nearest denied module, the shortest import chain to it and how many more denied modules the file reaches:

```text
Workers have no DOM: `src/workers/sync.ts` reaches `src/shared/dom/render.ts` through src/workers/sync.ts -> src/shared/helper.ts -> src/shared/dom/render.ts (and 2 more denied modules)
```

The finding's modules are the chain, so `--changed` reports it when any file on the chain changed. A chain ends at an import of a package or of an ignored file; non-literal dynamic imports are not followed. A broad `from` (`src/**`) runs one search per matching file: keep `from` to the real entries.

## `stratum/co-change`: files that change together

A diff-mode rule. `options` is a list of policies: when the change touches a file matching `when`, at least one file matching `require` must change too.

```jsonc
"stratum/co-change": { "severity": "error", "options": [
  {
    "when": ["src/api/schema/**"],
    "require": ["docs/api/**", "CHANGELOG.md"],
    "message": "API schema changed without docs",
    "fix": "Update docs/api or add a CHANGELOG line"
  },
  { "when": ["src/domain/dto/**"], "require": ["src/domain/migrations/**"], "message": "DTO changed without a migration step" }
] }
```

| Key | Meaning |
|---|---|
| `when` | globs of the changed files that trigger the policy (required) |
| `require` | globs of which at least one file must change too (required, not empty) |
| `slice` | glob of directories, as in `import-policy`; the policy is checked per directory, below |
| `message` | text of the violation; the files and globs are appended |
| `fix` | what to change; replaces the rule's generic fix in the finding |

Globs match every changed path relative to ROOT, source or not, untracked files included.

With `slice`, the policy holds per slice directory: every directory matching the glob that holds a changed `when` file needs a changed `require` file under that directory. A file's slice directory is its shallowest parent directory that matches, as in `import-policy`. A `when` file under no slice directory is checked as without `slice`: a changed `require` file anywhere satisfies it.

```jsonc
{ "slice": "src/domain/*", "when": ["src/domain/*/yaml-dto.ts"], "require": ["src/domain/*/migrations/**"],
  "message": "DTO changed without a migration step" }
```

Changing `src/domain/connections/yaml-dto.ts` and `src/domain/scenes/migrations/x.ts` breaks the policy for `src/domain/connections`:

```text
DTO changed without a migration step: `src/domain/connections/yaml-dto.ts` changed in `src/domain/connections`, but no file under `src/domain/connections` matching `src/domain/*/migrations/**` did
```

It runs only where there is a diff:

- `stratum-lint --changed[=REF]`: one finding per broken policy, or per broken slice directory, at line 1 of the first changed `when` file, so the gate fails. Without REF the diff is the uncommitted work against `HEAD`; in CI use `--changed=origin/main`.
- `stratum-lint diff --base REF`: a section "Files that must change together" in the drift report, and exit 1.

Plain `lint`, `baseline` and the LSP never run it.

A false alarm (a typo fix in the schema) is acknowledged in the changed file: `stratum-ignore stratum/co-change -- <reason>` on any line, in any comment syntax (`//`, `#`, `--`, `<!-- -->`), so `.sql`, `.yaml` and `.md` files can hold it too. While a changed `when` file holds it, the policy is not reported for the change; with `slice`, for that file's slice directory. The directive is never reported as hiding nothing, since only a diff reads it; it does stay after the merge and acknowledges every later change of that file, so delete it once the change has landed.

## `stratum/restricted-calls`: calls allowed only in chosen files

`options` is a list of policies. A call is reported, at its line, by the first policy that lists its name and does not allow the calling file.

| Key | Meaning |
|---|---|
| `calls` | function names (required) |
| `allow` | globs of files where these calls are allowed, relative to ROOT |
| `message` | violation text; the called name is appended |
| `fix` | what to use instead, module and export; it becomes the finding's `fix`. Without it the rule's generic fix applies |

```jsonc
"stratum/restricted-calls": {
  "severity": "error",
  "options": [
    {
      "calls": ["inject", "provide"], "allow": ["**/_shared/*-scope.ts"],
      "message": "inject/provide only in a scope file",
      "fix": "Use useXxxScope()/provideXxxScope() from the module's _shared/*-scope.ts"
    }
  ]
}
```

A plain identifier callee matches, and so does a local alias of an imported listed name (`import { inject as i }`, then `i()`) or `ns.inject()` on a namespace import. `obj.name` in `calls` matches a member call on the identifier `obj`, `*.name` any member call. The parser collects calls only when the `rules` entry has options and the rule is on there or in some override.

## `stratum/unclaimed-folder`: no folder inherits a wide layer by accident

A module belongs to the layer with the longest matching `path`. A layer such as `editor` (`src/features/editor`) may import everything while its parts are nested layers (`src/features/editor/core`, `src/features/editor/ui`) with narrow `depends_on`. A new folder `src/features/editor/image-picker/` that no layer declares falls into `editor` and gets its rights with no error. This rule makes every such folder a decision:

```jsonc
"stratum/unclaimed-folder": { "severity": "error", "options": {
  "layers": ["editor"],
  "allow": ["src/features/editor/legacy-*"]
} }
```

| Key | Meaning (default) |
|---|---|
| `layers` | ids of the layers whose direct child folders must be claimed; an id no layer declares fails the run with exit 2 (`[]`) |
| `allow` | globs of folders, relative to ROOT, that may stay in the parent layer; `*` stays within one folder (`[]`) |

For each listed layer, every direct child folder of its `path` that holds a module (after `project.ignore`) must be claimed:

- it is the `path` of a declared layer, or an ancestor of one (`src/features/editor/panels` when `src/features/editor/panels/props` is a layer);
- it is a private zone (its name in `structure.private`) or a segment folder (its name in `structure.segments`; in a `slices: true` layer every direct child is a slice, never a segment);
- or it matches an `allow` glob.

Files directly in the layer folder are fine. One finding per unclaimed folder, at line 1 of its first module by path:

```text
`src/features/editor/image-picker` belongs to no layer of its own and falls into `editor`, which may import 6 layers
```

The finding holds every module of the folder, so `--changed` and `--files` report it when any of them is in scope. Off by default and in both presets, zero-config included: it needs declared layers.

## `stratum/module-docs`: navigation docs that follow the folders

```jsonc
"stratum/module-docs": { "severity": "warning", "options": { "nav_file": "_index.md" } }
```

Off by default and in both presets: code is now read mostly by agents, and navigation docs no longer pay for their upkeep. Once turned on, it is inert until `nav_file` names the navigation doc each unit holds (`requires_key` is the frontmatter key, default `requires`). The engine reads the file from every folder inside a layer, so docs outside the layers (a root architecture doc) are never required to exist.

- A layer root, a container (slice, sub-unit, nested container) and a private zone must hold the `nav_file`. A segment or collection folder must not: it is a bucket, not a unit, and its content belongs to the doc of the folder that owns it.
- `requires` lists what the doc presupposes, as paths relative to ROOT of folders or of their docs, in any of the YAML forms `requires: a`, `requires: [a, b]` or a `- a` block list. A path outside the layers is fine, and so is a folder inside the requiring one (or the reverse). Reported: a required folder whose code imports the requiring folder, and a required sibling container. Documents follow imports.

## `stratum/unused-dependencies`: package.json against the imports

```jsonc
"stratum/unused-dependencies": { "severity": "warning", "options": {
  "check": ["unused", "unlisted"],
  "fields": ["dependencies", "devDependencies"],
  "ignore": ["@types/jest", "prettier-plugin-*"],
  "entries": ["*.config.{js,cjs,mjs,ts,cts,mts}", "scripts/**/*.mjs"],
  "scripts": true
} }
```

Off by default. It compares the bare package specifiers imported anywhere with ROOT's `package.json`:

- **unused**: a package declared in one of `fields` that nothing imports, reported at its line in `package.json`;
- **unlisted**: a package imported by a module, an entry point or an `entries` file that no field in `fields` declares, once per file at the first import.

Every import counts, static, dynamic, `require()`, type-only and side-effect. The importers are the modules, entry points outside the layers, the files inside the layers that `project.ignore` ignores (tests: their packages count as used but are never reported as unlisted), and the `entries` files: globs relative to ROOT of files outside the layers, where `*` stays within one folder. The default `entries` reads the tool configs at ROOT (`vite.config.ts`, `vitest.config.ts`, `eslint.config.mjs`).

| Key | Meaning (default) |
|---|---|
| `check` | which findings to report: `unused`, `unlisted` (both) |
| `fields` | the `package.json` fields that declare a package and are checked for unused ones; also `peerDependencies`, `optionalDependencies` (`dependencies`, `devDependencies`) |
| `ignore` | globs of package names never reported, e.g. `@types/*` (none) |
| `entries` | files outside the layers whose imports count (`*.config.{js,cjs,mjs,ts,cts,mts}`) |
| `scripts` | a package whose binary a `package.json` script runs is used (`true`) |

How the usual false alarms are handled:

- `@types/foo` is used when `foo` is imported, `@types/scope__name` when `@scope/name` is, and `@types/node` when a Node builtin is. A type-only import of `foo` is listed when only `@types/foo` is declared. Global type packages such as `@types/jest` are imported by nothing; put them in `ignore`.
- A CLI-only package is used when a script runs one of its binaries: `tsc` uses `typescript`. Binaries come from `node_modules/<package>/package.json` `bin`, or, for a package not installed, its own name. `npx foo` and `cross-env A=1 foo` count, since every word of a script is a candidate.
- A bare builtin name (`buffer`, `events`) uses a declared package of that name, a browser polyfill; it is never unlisted. `node:` builtins, `#imports`, URL and `virtual:` specifiers, imports that resolve to a module (a path alias) and the package's own `name` are never packages. An alias that does not resolve looks like a package: fix `tsconfig.json` `paths` or put it in `ignore`.

Only ROOT's `package.json` is read: in a workspace, run Stratum per package.

## Rhai rules

A Rhai rule is a `.rhai` script, in the small embedded [Rhai](https://rhai.rs/) language, that runs once per module and returns a list of violations. No Rust and no rebuild of the linter.

1. Write the script, conventionally next to `stratum.config.jsonc`:

   ```rhai
   // no_legacy_imports.rhai
   fn check(m) {
       let out = [];
       for i in m.imports {
           if i.path.contains("/legacy/") {
               out.push(#{ message: "imports legacy module " + i.path, fix: "Use the replacement in shared/." });
           }
       }
       out
   }
   ```

2. Register it under a slug, conventionally `custom/<name>`:

   ```jsonc
   "rules": {
     "custom/no-legacy-imports": { "severity": "error", "script": "./no_legacy_imports.rhai" }
   }
   ```

   The `script` path is relative to ROOT, also when it comes from an extended config.

3. Run `stratum-lint`: the violation appears next to the built-in ones, named by the slug.

### `check` and the `ModuleView`

The script defines `fn check(m)` or `fn check(m, options)`; a script with neither fails to load (exit 2).
`options` is the rule's `options` value from the config as a Rhai value (`()` when unset). Stratum does not validate it: check the keys you read.

`m` is a read-only `ModuleView`:

| Field | Type | Description |
|-------|------|-------------|
| `m.id` | `int` | Module id. |
| `m.path` | `string` | Absolute module path with forward slashes. |
| `m.layer` | `string` | The layer `id` from the config. |
| `m.container` | `int` | Id of the innermost container. Deterministic for a given file set, not stable when files are added or removed. |
| `m.purity` | `int` | Purity rank, 1–4. |
| `m.dependents` | `array` of `int` | Ids of the modules that import this one. |
| `m.imports` | `array` of `map` | Imports that resolve to a module in a layer: `#{ path, layer, kind, specifier, line, type_only }`, with `path` absolute, `kind` one of `"static"`, `"di"`, `"runtime"`, `specifier` as written in source and `line` the 1-based line of the import statement. Package imports are absent. |
| `m.metadata` | `map` | Reserved; empty. |

```rhai
fn check(m, options) {
    let out = [];
    for i in m.imports {
        if options.banned_layers.contains(i.layer) {
            out.push(#{ message: "imports " + i.path + " from layer " + i.layer });
        }
    }
    out
}
```

### The return shape

Return an `Array` of `Map` entries, one per violation; `[]` means none. Entries that are not maps are skipped.

| Key | Type | Required | Description |
|-----|------|----------|-------------|
| `message` | `string` | yes | The diagnostic message. |
| `line` | `int` | no (defaults to 1) | 1-based line of the source location. |
| `fix` | `string` | no | Advice text, never an auto-applied edit. The old key `suggestion` is still read, with a deprecation warning on stderr once per rule. |

The severity comes from the config; the script never sets it. A `check` call that fails at runtime logs `[rhai-rule <slug>] call_fn failed: ...` to stderr and reports nothing for that module.

### `doc()`

An optional `fn doc()` returning a map makes `stratum-lint rules` and `explain` show the rule like a built-in. It runs once at load; a wrong shape fails the load.

```rhai
fn doc() {
    #{
        summary: "No imports from banned layers",        // required
        why: "Those layers are being phased out.",
        fix: "Import the replacement from shared/.",
        options: ["banned_layers: layer names to deny ([])"],
    }
}
```

### Sandbox, loading, ids

- The engine is Rhai's standard package with `eval` disabled, `max_expr_depths(64, 32)`, `max_call_levels(32)`, `max_operations(100_000)` per call, `max_string_size(8_192)` and `max_array_size(4_096)`. Filesystem, network and process access are not available. `print` and `debug` go to stderr.
- The CLI loads each script at startup; `--watch` reloads it on the next file event. `stratum-lsp` watches every script referenced from the config and rebuilds when one changes.
- Scripts run once per module. No benchmark gates their overhead yet.
- Plugin rules get internal ids from `1000` up, in alphabetical slug order; outputs only ever show slugs.
