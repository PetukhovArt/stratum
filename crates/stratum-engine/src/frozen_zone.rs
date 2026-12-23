use camino::Utf8Path;
use stratum_config::{Config, ConfigError};
use stratum_core::{
    severity::Severity,
    text::{Arg, Key, Text},
    violation::{SourceLocation, Violation},
};
use stratum_rules::{
    EffectiveSeverities, FROZEN_ZONE, FROZEN_ZONE_DEFAULT_MESSAGE, FROZEN_ZONE_SLUG, FrozenZoneHit,
    FrozenZoneOptions,
};

use crate::co_change::acknowledges_slug;
use crate::finding::Finding;
use crate::pipeline::EngineInput;

#[must_use]
pub fn hits(root: &Utf8Path, config: &Config, added: &[String]) -> Vec<FrozenZoneHit> {
    let Some(options) = config
        .rules
        .get(FROZEN_ZONE_SLUG)
        .filter(|rule| crate::side::enabled(config, FROZEN_ZONE_SLUG) && !rule.options.is_null())
        .and_then(|rule| serde_json::from_value::<FrozenZoneOptions>(rule.options.clone()).ok())
    else {
        return Vec::new();
    };
    options
        .hits(added)
        .into_iter()
        .filter(|hit| !acknowledges_slug(root, &hit.file, FROZEN_ZONE_SLUG))
        .collect()
}

pub(crate) fn findings(input: &EngineInput, added: &[String]) -> Result<Vec<Finding>, ConfigError> {
    let Some(rule) = input.registry.by_slug(FROZEN_ZONE_SLUG) else {
        return Ok(Vec::new());
    };
    let severities = EffectiveSeverities::new(&input.config, &input.project_root)?;
    let mut out = Vec::new();
    for hit in hits(&input.project_root, &input.config, added) {
        let cap = severities.for_slashed(&hit.file).of(rule);
        if cap == Severity::Off {
            continue;
        }
        let path = hit
            .file
            .split('/')
            .fold(input.project_root.clone(), |p, segment| p.join(segment));
        let modules = input
            .graph
            .modules
            .values()
            .filter(|m| m.path == path.as_std_path())
            .map(|m| m.id)
            .collect();
        let message = message_text(&hit);
        let fix = hit.fix.clone().map_or_else(
            || Text::new(Key::FrozenZoneFix).arg("file", &hit.file),
            Text::verbatim,
        );
        out.push(input.finding(Violation {
            rule: FROZEN_ZONE,
            severity: Severity::Error.clamp(Severity::Info, cap),
            message: message.en(),
            file: path.into_std_path_buf(),
            location: SourceLocation { line: 1, column: 1 },
            modules,
            edge: None,
            fix: Some(fix.en()),
            message_text: Some(message),
            fix_text: Some(fix),
        }));
    }
    Ok(out)
}

#[must_use]
pub fn message(hit: &FrozenZoneHit) -> String {
    message_text(hit).en()
}

fn message_text(hit: &FrozenZoneHit) -> Text {
    let own: Arg = if hit.message == FROZEN_ZONE_DEFAULT_MESSAGE {
        Key::FrozenZoneDefault.into()
    } else {
        (&hit.message).into()
    };
    Text::new(Key::FrozenZone)
        .arg("message", own)
        .arg("file", &hit.file)
}
