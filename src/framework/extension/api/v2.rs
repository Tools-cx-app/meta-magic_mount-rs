// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use mlua::{Function, Lua, MultiValue, Value};
use rustc_hash::FxHashSet;

use super::{Api, string_pair, validate_path};
use crate::framework::error::{Error, Result};
use crate::framework::extension::core::Script;
use crate::framework::mount::{ModuleMountPoint, collect_module_mountpoints};

#[derive(Debug, Default)]
pub struct ModulePlan {
    pub skip: bool,
    pub blocked: FxHashSet<PathBuf>,
    pub removed: FxHashSet<PathBuf>,
    pub replacements: BTreeMap<PathBuf, PathBuf>,
}

impl ModulePlan {
    pub fn blocks(&self, path: &Path) -> bool {
        self.blocked.iter().any(|parent| path.starts_with(parent))
    }

    pub fn removes(&self, path: &Path) -> bool {
        self.removed.iter().any(|parent| path.starts_with(parent))
    }
}

fn relative_path(path: &str, extra_mount: &[String]) -> Result<PathBuf> {
    validate_path(path)?;
    let normalized: PathBuf = Path::new(path)
        .components()
        .filter(|part| *part != Component::CurDir)
        .collect();
    let Some(Component::Normal(partition)) = normalized.components().next() else {
        return Err(Error::RulePath {
            path: path.into(),
            reason: "expected a module-relative partition path",
        });
    };
    if partition != "system" && !extra_mount.iter().any(|name| partition == name.as_str()) {
        return Err(Error::RulePath {
            path: path.into(),
            reason: "partition is not configured for mounting",
        });
    }
    Ok(normalized)
}

fn string_arg(mut args: MultiValue) -> mlua::Result<String> {
    if args.len() != 1 {
        return Err(mlua::Error::runtime("expected one path string"));
    }
    match args.pop_front() {
        Some(Value::String(path)) => Ok(path.to_str()?.to_owned()),
        _ => Err(mlua::Error::runtime("expected a path string")),
    }
}

#[derive(Default)]
struct MountPointFilter {
    prefix: Option<String>,
    partition: Option<String>,
    file_type: Option<String>,
}

impl MountPointFilter {
    fn matches(&self, point: &ModuleMountPoint) -> bool {
        let prefix_matches = self.prefix.as_ref().is_none_or(|prefix| {
            point.path == *prefix
                || point
                    .path
                    .strip_prefix(prefix)
                    .is_some_and(|suffix| suffix.starts_with('/'))
        });
        let partition_matches = self
            .partition
            .as_ref()
            .is_none_or(|partition| point.partition == *partition);
        let type_matches = self
            .file_type
            .as_ref()
            .is_none_or(|file_type| file_type == file_type_name(&point.file_type));
        prefix_matches && partition_matches && type_matches
    }
}

fn file_type_name(file_type: &crate::framework::mount::NodeFileType) -> &'static str {
    match file_type {
        crate::framework::mount::NodeFileType::RegularFile => "file",
        crate::framework::mount::NodeFileType::Directory => "directory",
        crate::framework::mount::NodeFileType::Symlink => "symlink",
        crate::framework::mount::NodeFileType::Whiteout => "whiteout",
    }
}

fn mountpoint_filter(value: Value) -> mlua::Result<MountPointFilter> {
    let mut filter = MountPointFilter::default();
    match value {
        Value::String(prefix) => {
            let prefix = prefix.to_str()?.to_owned();
            validate_path(&prefix).map_err(mlua::Error::external)?;
            filter.prefix = Some(normalize_filter_path(&prefix));
        }
        Value::Table(table) => {
            filter.prefix = table.get::<Option<String>>("prefix")?;
            filter.partition = table.get::<Option<String>>("partition")?;
            filter.file_type = table.get::<Option<String>>("type")?;
            if let Some(prefix) = &filter.prefix {
                validate_path(prefix).map_err(mlua::Error::external)?;
                filter.prefix = Some(normalize_filter_path(prefix));
            }
            if let Some(partition) = &filter.partition {
                validate_path(partition).map_err(mlua::Error::external)?;
                if Path::new(partition).components().count() != 1 {
                    return Err(mlua::Error::runtime(
                        "mountpoints partition must be one path component",
                    ));
                }
            }
            if let Some(file_type) = &filter.file_type {
                if !matches!(file_type.as_str(), "file" | "directory" | "symlink" | "whiteout") {
                    return Err(mlua::Error::runtime(
                        "mountpoints type must be file, directory, symlink, or whiteout",
                    ));
                }
            }
        }
        _ => return Err(mlua::Error::runtime("mountpoints expects a string or filter table")),
    }
    Ok(filter)
}

fn normalize_filter_path(path: &str) -> String {
    Path::new(path)
        .components()
        .filter(|component| *component != Component::CurDir)
        .collect::<PathBuf>()
        .to_string_lossy()
        .into_owned()
}

fn mountpoint_table(lua: &Lua, point: &ModuleMountPoint) -> mlua::Result<mlua::Table> {
    let table = lua.create_table()?;
    table.set("path", point.path.as_str())?;
    table.set("partition", point.partition.as_str())?;
    table.set("type", file_type_name(&point.file_type))?;
    table.set("source", point.source.to_string_lossy().as_ref())?;
    table.set("replace", point.replace)?;
    table.set("remove", point.remove)?;
    table.set("opaque", point.opaque)?;
    Ok(table)
}

pub(in crate::framework::extension) struct ApiV2 {
    load: Function,
}

impl Api for ApiV2 {
    const VERSION: u8 = 2;
    const UNAVAILABLE: &'static [&'static str] = &["before", "after", "bind_mount"];

    fn callbacks(lua: &Lua) -> Result<Self> {
        let load = Self::callback(lua, "load")?.ok_or_else(|| Error::LuaContract {
            api: Self::VERSION,
            function: "load".into(),
            reason: "required callback missing",
        })?;
        let info = load.info();
        if info.what != "Lua" || info.num_params != 0 || info.is_vararg {
            return Err(Error::LuaContract {
                api: Self::VERSION,
                function: "load".into(),
                reason: "expected a Lua function with no parameters",
            });
        }
        Ok(Self { load })
    }
}

impl Script<ApiV2> {
    pub(in crate::framework::extension) fn load_module(
        &self,
        module: &str,
        module_dir: &Path,
        plan: &mut ModulePlan,
        extra_mount: &[String],
        mountpoints: &mut Option<Vec<ModuleMountPoint>>,
    ) -> Result<()> {
        let plan = RefCell::new(plan);
        self.lua
            .scope(|scope| {
                self.lua.globals().raw_set(
                    "mountpoints",
                    scope.create_function_mut(|lua, mut args: MultiValue| {
                        let filter = match args.pop_front() {
                            None => MountPointFilter::default(),
                            Some(value) if args.is_empty() => mountpoint_filter(value)?,
                            Some(_) => {
                                return Err(mlua::Error::runtime(
                                    "mountpoints expects at most one argument",
                                ));
                            }
                        };
                        let points = match mountpoints {
                            Some(points) => points,
                            None => mountpoints.insert(
                                collect_module_mountpoints(module_dir, extra_mount)
                                    .map_err(mlua::Error::external)?,
                            ),
                        };
                        lua.create_sequence_from(
                            points
                                .iter()
                                .filter(|point| filter.matches(point))
                                .map(|point| point.path.as_str()),
                        )
                    })?,
                )?;
                self.lua.globals().raw_set(
                    "mountinfo",
                    scope.create_function_mut(|lua, args: MultiValue| {
                        let path = string_arg(args)?;
                        let normalized = relative_path(&path, extra_mount)
                            .map_err(mlua::Error::external)?
                            .to_string_lossy()
                            .into_owned();
                        let points = match mountpoints {
                            Some(points) => points,
                            None => mountpoints.insert(
                                collect_module_mountpoints(module_dir, extra_mount)
                                    .map_err(mlua::Error::external)?,
                            ),
                        };
                        points
                            .iter()
                            .find(|point| point.path == normalized)
                            .map(|point| mountpoint_table(lua, point))
                            .transpose()
                    })?,
                )?;
                self.lua.globals().raw_set(
                    "skip",
                    scope.create_function_mut(|_, args: MultiValue| {
                        if !args.is_empty() {
                            return Err(mlua::Error::runtime("skip expects no arguments"));
                        }
                        **plan.borrow_mut() = ModulePlan {
                            skip: true,
                            ..ModulePlan::default()
                        };
                        Ok(())
                    })?,
                )?;
                for (name, remove) in [("block", false), ("remove", true)] {
                    let plan = &plan;
                    self.lua.globals().raw_set(
                        name,
                        scope.create_function_mut(move |_, args: MultiValue| {
                            if plan.borrow().skip {
                                return Ok(());
                            }
                            let path = string_arg(args)?;
                            let path =
                                relative_path(&path, extra_mount).map_err(mlua::Error::external)?;
                            if remove {
                                plan.borrow_mut().removed.insert(path);
                            } else {
                                plan.borrow_mut().blocked.insert(path);
                            }
                            Ok(())
                        })?,
                    )?;
                }
                self.lua.globals().raw_set(
                    "replace",
                    scope.create_function_mut(|_, args: MultiValue| {
                        if plan.borrow().skip {
                            return Ok(());
                        }
                        let (source, target) = string_pair(args)?;
                        validate_path(&source).map_err(mlua::Error::external)?;
                        if !Path::new(&source).is_absolute() {
                            return Err(mlua::Error::external(Error::RulePath {
                                path: source,
                                reason: "replace source must be absolute",
                            }));
                        }
                        let target =
                            relative_path(&target, extra_mount).map_err(mlua::Error::external)?;
                        plan.borrow_mut().replacements.insert(target, source.into());
                        Ok(())
                    })?,
                )?;
                self.log.phase.set("load");
                let result = self.callbacks.load.call::<()>(());
                for name in [
                    "mountpoints",
                    "mountinfo",
                    "skip",
                    "block",
                    "remove",
                    "replace",
                ] {
                    self.lua.globals().raw_set(name, Value::Nil)?;
                }
                result
            })
            .map_err(|error| self.error("API 2 load", Some(module), error.into()))
    }
}
