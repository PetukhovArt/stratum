use camino::{Utf8Path, Utf8PathBuf};
use serde_json::Value;

use crate::{ConfigError, parse::read_jsonc, presets};

pub fn resolve(path: &Utf8Path, document: Value) -> Result<Value, ConfigError> {
    let mut chain = vec![chain_key(path)];
    resolve_chain(path, document, &mut chain)
}

fn extends_list(document: &Value) -> Vec<String> {
    match document.pointer("/project/extends") {
        Some(Value::String(one)) => vec![one.clone()],
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

fn resolve_chain(
    path: &Utf8Path,
    child: Value,
    chain: &mut Vec<String>,
) -> Result<Value, ConfigError> {
    let parents = extends_list(&child);
    if parents.is_empty() {
        return Ok(child);
    }
    let mut acc: Option<Value> = None;
    for extends in parents {
        let (parent_path, parent) = if extends.starts_with(presets::PREFIX) {
            let parent = presets::preset(&extends).ok_or_else(|| ConfigError::UnknownPreset {
                path: path.to_path_buf(),
                name: extends.clone(),
                presets: presets::NAMES.join(", "),
            })?;
            (Utf8PathBuf::from(&extends), parent)
        } else {
            let parent_path = path.parent().unwrap_or(Utf8Path::new("")).join(&extends);
            let parent = read_jsonc(&parent_path)?;
            (parent_path, parent)
        };
        let key = chain_key(&parent_path);
        let cycle = chain.contains(&key);
        chain.push(key);
        if cycle {
            return Err(ConfigError::ExtendsCycle {
                chain: chain.join(" -> "),
            });
        }
        let resolved = resolve_chain(&parent_path, parent, chain)?;
        chain.pop();
        acc = Some(match acc {
            Some(prev) => merge(prev, resolved),
            None => resolved,
        });
    }
    Ok(match acc {
        Some(base) => merge(base, child),
        None => child,
    })
}

/// The config file at `path` followed by every file it pulls in through `extends`,
/// nearest parent first; built-in presets are not files and are left out.
///
/// # Errors
/// [`ConfigError::Io`] / [`ConfigError::Parse`] for a file in the chain that cannot be read,
/// [`ConfigError::ExtendsCycle`] when the chain loops.
pub fn config_files(path: &Utf8Path) -> Result<Vec<Utf8PathBuf>, ConfigError> {
    let mut files = vec![path.to_path_buf()];
    let mut stack = vec![chain_key(path)];
    collect_files(path, &mut files, &mut stack)?;
    Ok(files)
}

fn collect_files(
    current: &Utf8Path,
    files: &mut Vec<Utf8PathBuf>,
    stack: &mut Vec<String>,
) -> Result<(), ConfigError> {
    let document = read_jsonc(current)?;
    for extends in extends_list(&document) {
        if extends.starts_with(presets::PREFIX) {
            continue;
        }
        let next = current.parent().unwrap_or(Utf8Path::new("")).join(extends);
        let key = chain_key(&next);
        let cycle = stack.contains(&key);
        stack.push(key.clone());
        if cycle {
            return Err(ConfigError::ExtendsCycle {
                chain: stack.join(" -> "),
            });
        }
        if !files.iter().any(|f| chain_key(f) == key) {
            files.push(next.clone());
        }
        collect_files(&next, files, stack)?;
        stack.pop();
    }
    Ok(())
}

fn chain_key(path: &Utf8Path) -> String {
    path.canonicalize_utf8()
        .map_or_else(|_| path.to_string(), |p| p.to_string())
}

fn merge(parent: Value, child: Value) -> Value {
    let (Value::Object(mut base), Value::Object(over)) = (parent, child.clone()) else {
        return child;
    };
    for (key, value) in over {
        let inherited = base.remove(&key);
        let merged = match key.as_str() {
            "layers" => merge_layers(inherited, value),
            "rules" | "messages" => merge_rules(inherited, value),
            "overrides" => append(inherited, value),
            "project" => merge_project(inherited, value),
            "structure" => merge_fields(inherited, value),
            _ => value,
        };
        base.insert(key, merged);
    }
    Value::Object(base)
}

fn merge_fields(parent: Option<Value>, child: Value) -> Value {
    match (parent, child) {
        (Some(Value::Object(mut base)), Value::Object(over)) => {
            base.extend(over);
            Value::Object(base)
        }
        (_, child) => child,
    }
}

fn merge_project(parent: Option<Value>, child: Value) -> Value {
    let ignore = append(
        parent.as_ref().and_then(|p| p.get("ignore")).cloned(),
        child.get("ignore").cloned().unwrap_or(Value::Array(vec![])),
    );
    let mut merged = merge_fields(parent, child);
    if let Some(fields) = merged.as_object_mut() {
        fields.insert("ignore".into(), ignore);
    }
    merged
}

fn merge_rules(parent: Option<Value>, child: Value) -> Value {
    match (parent, child) {
        (Some(Value::Object(mut base)), Value::Object(over)) => {
            for (slug, rule) in over {
                let merged = merge_fields(base.remove(&slug), rule);
                base.insert(slug, merged);
            }
            Value::Object(base)
        }
        (_, child) => child,
    }
}

fn merge_layers(parent: Option<Value>, child: Value) -> Value {
    match (parent, child) {
        (Some(Value::Array(mut base)), Value::Array(over)) => {
            for layer in over {
                let id = layer.get("id").cloned();
                match base
                    .iter_mut()
                    .find(|l| id.is_some() && l.get("id") == id.as_ref())
                {
                    Some(slot) => *slot = merge_fields(Some(slot.take()), layer),
                    None => base.push(layer),
                }
            }
            Value::Array(base)
        }
        (_, child) => child,
    }
}

fn append(parent: Option<Value>, child: Value) -> Value {
    match (parent, child) {
        (Some(Value::Array(mut base)), Value::Array(over)) => {
            base.extend(over);
            Value::Array(base)
        }
        (_, child) => child,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn child_overrides_layer_fields_by_id_and_keeps_the_rest() {
        let parent = json!({ "layers": [
            { "id": "app", "path": "src/app", "depends_on": ["shared"] },
            { "id": "shared", "path": "src/shared" },
        ]});
        let child = json!({ "layers": [
            { "id": "app", "path": "src/web/app" },
            { "id": "core", "path": "src/core" },
        ]});
        assert_eq!(
            merge(parent, child)["layers"],
            json!([
                { "id": "app", "path": "src/web/app", "depends_on": ["shared"] },
                { "id": "shared", "path": "src/shared" },
                { "id": "core", "path": "src/core" },
            ])
        );
    }

    #[test]
    fn config_files_lists_the_file_chain_without_presets() {
        let dir = tempfile::tempdir().unwrap();
        let dir = Utf8Path::from_path(dir.path()).unwrap();
        std::fs::create_dir(dir.join("base")).unwrap();
        let child = dir.join("stratum.config.jsonc");
        std::fs::write(
            &child,
            r#"{ "project": { "extends": "./base/team.jsonc" } }"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("base/team.jsonc"),
            r#"{ "project": { "extends": "stratum:fsd" } }"#,
        )
        .unwrap();
        assert_eq!(
            config_files(&child).unwrap(),
            vec![child.clone(), dir.join("base/team.jsonc")]
        );
    }

    #[test]
    fn array_extends_merges_left_to_right_and_child_wins() {
        let dir = tempfile::tempdir().unwrap();
        let dir = Utf8Path::from_path(dir.path()).unwrap();
        let a = dir.join("a.jsonc");
        let b = dir.join("b.jsonc");
        let child = dir.join("stratum.config.jsonc");
        std::fs::write(
            &a,
            r#"{
                "layers": [{ "id": "core", "path": "src/core" }],
                "rules": { "stratum/purity": { "severity": "error" } },
                "project": { "ignore": ["a/**"] }
            }"#,
        )
        .unwrap();
        std::fs::write(
            &b,
            r#"{
                "layers": [{ "id": "ui", "path": "src/ui", "depends_on": ["core"] }],
                "rules": { "stratum/purity": { "severity": "warning" } },
                "project": { "ignore": ["b/**"] }
            }"#,
        )
        .unwrap();
        let doc = json!({
            "version": 1,
            "project": { "extends": ["stratum:recommended", "./a.jsonc", "./b.jsonc"], "ignore": ["c/**"] },
            "rules": { "stratum/purity": { "severity": "off" } }
        });
        std::fs::write(&child, serde_json::to_string(&doc).unwrap()).unwrap();
        let merged = resolve(&child, doc).unwrap();
        assert_eq!(merged["rules"]["stratum/purity"]["severity"], "off");
        assert!(
            merged["project"]["ignore"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == "a/**")
        );
        assert!(
            merged["project"]["ignore"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == "b/**")
        );
        assert!(
            merged["project"]["ignore"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == "c/**")
        );
        assert_eq!(config_files(&child).unwrap(), vec![child, a, b]);
    }

    #[test]
    fn array_extends_detects_cycles_across_branches() {
        let dir = tempfile::tempdir().unwrap();
        let dir = Utf8Path::from_path(dir.path()).unwrap();
        let a = dir.join("a.jsonc");
        let b = dir.join("b.jsonc");
        std::fs::write(&a, r#"{ "project": { "extends": ["./b.jsonc"] } }"#).unwrap();
        std::fs::write(&b, r#"{ "project": { "extends": ["./a.jsonc"] } }"#).unwrap();
        let doc = json!({ "project": { "extends": ["./a.jsonc"] } });
        assert!(matches!(
            resolve(&dir.join("root.jsonc"), doc),
            Err(ConfigError::ExtendsCycle { .. })
        ));
        std::fs::write(
            dir.join("root.jsonc"),
            r#"{ "project": { "extends": ["./a.jsonc"] } }"#,
        )
        .unwrap();
        assert!(matches!(
            config_files(&dir.join("root.jsonc")),
            Err(ConfigError::ExtendsCycle { .. })
        ));
    }

    #[test]
    fn child_rule_severity_keeps_parent_options_and_overrides_append() {
        let parent = json!({
            "rules": { "r": { "severity": "error", "options": { "n": 1 } } },
            "overrides": [{ "files": ["a/**"] }],
        });
        let child = json!({
            "rules": { "r": { "severity": "off" } },
            "overrides": [{ "files": ["b/**"] }],
        });
        let merged = merge(parent, child);
        assert_eq!(
            merged["rules"]["r"],
            json!({ "severity": "off", "options": { "n": 1 } })
        );
        assert_eq!(
            merged["overrides"],
            json!([{ "files": ["a/**"] }, { "files": ["b/**"] }])
        );
    }

    #[test]
    fn child_ignore_appends_to_parent_ignore() {
        let parent = json!({ "project": { "ignore": ["a/**"] } });
        let child = json!({ "project": { "ignore": ["!a/keep.ts"] } });
        assert_eq!(
            merge(parent, child)["project"],
            json!({ "ignore": ["a/**", "!a/keep.ts"] })
        );
    }
}
