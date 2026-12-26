// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::{collections::BTreeMap, fs, io::Cursor, path::Path, rc::Rc};

use java_properties::PropertiesIter;
use regex_lite::Regex;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

use super::error::{Error, Result};
use super::paths;

/// Requires an ASCII letter followed by one or more ASCII letters, digits, dots,
/// underscores or hyphens.
pub fn validate_module_id(module_id: &str) -> Result<()> {
    let re = Regex::new(r"^[a-zA-Z][a-zA-Z0-9._-]+$")?;
    if re.is_match(module_id) {
        Ok(())
    } else {
        Err(Error::InvalidModuleID {
            module_id: module_id.to_string(),
        })
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ModuleRules {
    default_mode: String,
    paths: BTreeMap<String, String>,
}

/// Immutable scan data shared with Lua while mount results are being collected.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ModuleInfo {
    pub id: String,
    name: String,
    version: String,
    author: String,
    description: String,
    pub enabled: bool,
    pub source_path: String,
    #[serde(skip)]
    pub disabled: bool,
    #[serde(skip)]
    pub remove: bool,
    #[serde(skip)]
    pub skip_mount: bool,
}

impl ModuleInfo {
    pub const fn scan_allowed(&self) -> bool {
        self.enabled && !self.skip_mount
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AppModule {
    #[serde(flatten)]
    pub info: Rc<ModuleInfo>,
    mode: String,
    is_mounted: bool,
    rules: ModuleRules,
}

impl AppModule {
    pub fn mount_path(&self) -> &Path {
        Path::new(&self.info.source_path)
    }

    #[cfg(test)]
    pub const fn is_mountable(&self) -> bool {
        self.is_mounted
    }

    pub fn skip_mount(&mut self) {
        self.set_mount_state(false);
        self.rules.paths.clear();
    }

    pub fn set_mount_state(&mut self, mounted: bool) {
        self.is_mounted = mounted;
        self.mode = if mounted { "magic" } else { "ignore" }.into();
        self.rules.default_mode = self.mode.clone();
    }

    pub fn record_rule(&mut self, path: &Path, mode: &str) {
        self.rules
            .paths
            .insert(path.to_string_lossy().into_owned(), mode.into());
    }
}

fn read_prop<P>(path: P) -> Result<FxHashMap<String, String>>
where
    P: AsRef<Path>,
{
    let buffer = fs::read_to_string(path)?;
    let mut map = FxHashMap::default();
    PropertiesIter::new_with_encoding(Cursor::new(buffer), encoding_rs::UTF_8).read_into(
        |key, value| {
            map.insert(key, value);
        },
    )?;

    Ok(map)
}

fn scan_module(path: &Path) -> Option<AppModule> {
    if !path.is_dir() {
        return None;
    }

    let mut properties = read_prop(path.join("module.prop")).ok()?;
    let mut required = |key: &str| {
        properties.remove(key).or_else(|| {
            log::warn!("{} missing module {key}", path.display());
            None
        })
    };
    let id = required("id")?;
    let name = required("name")?;
    let version = required("version")?;
    let author = required("author")?;
    let description = required("description")?;
    validate_module_id(&id).ok()?;

    let disabled = path.join(paths::DISABLE_FILE_NAME).exists();
    let remove = path.join(paths::REMOVE_FILE_NAME).exists();
    Some(AppModule {
        info: Rc::new(ModuleInfo {
            id,
            name,
            version,
            author,
            description,
            enabled: !disabled && !remove,
            source_path: path.to_str().unwrap_or_default().to_owned(),
            disabled,
            remove,
            skip_mount: path.join(paths::SKIP_MOUNT_FILE_NAME).exists(),
        }),
        mode: "ignore".into(),
        is_mounted: false,
        rules: ModuleRules {
            default_mode: "ignore".into(),
            paths: BTreeMap::new(),
        },
    })
}

pub fn show_modules(mut modules: Vec<AppModule>, snapshot_path: &Path) -> Result<Vec<AppModule>> {
    let snapshot = fs::read_to_string(snapshot_path)?;
    let saved_modules: Vec<AppModule> = serde_json::from_str(&snapshot)?;

    let mut mounted_modules: FxHashMap<_, _> = saved_modules
        .into_iter()
        .map(|module| {
            (
                Rc::unwrap_or_clone(module.info).id,
                (module.is_mounted, module.mode, module.rules),
            )
        })
        .collect();

    for module in &mut modules {
        if let Some((is_mounted, mode, rules)) = mounted_modules.remove(&module.info.id) {
            module.is_mounted = is_mounted;
            module.mode = mode;
            module.rules = rules;
        } else {
            module.skip_mount();
        }
    }

    Ok(modules)
}

/// Reads identities and exclusion markers without inspecting mount content.
pub fn scan_modules<P>(module_dir: P) -> Vec<AppModule>
where
    P: AsRef<Path>,
{
    let Ok(entries) = module_dir.as_ref().read_dir() else {
        return Vec::new();
    };
    let mut modules: Vec<_> = entries
        .flatten()
        .filter_map(|entry| scan_module(&entry.path()))
        .collect();
    modules.sort_by(|left, right| left.info.id.cmp(&right.info.id));
    modules
}

#[cfg(test)]
#[path = "../../tests/unit/scanner.rs"]
mod tests;
