// Copyright (C) 2027 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use mlua::{Function, Lua, MultiValue, Value};
use rustc_hash::FxHashSet;

use super::{Api, string_pair, validate_path};
use crate::framework::error::{Error, Result};
use crate::framework::extension::core::Script;
use crate::framework::mount::{ModuleMountPoint, NodeFileType, collect_module_mountpoints};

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

    fn replace(&mut self, source: String, target: &str, extra_mount: &[String]) -> Result<()> {
        validate_path(&source)?;
        if !Path::new(&source).is_absolute() {
            return Err(Error::RulePath {
                path: source,
                reason: "replace source must be absolute",
            });
        }
        let target = relative_path(target, extra_mount)?;
        self.replacements.insert(target, source.into());
        Ok(())
    }
}

fn normalized_path(path: &str) -> Result<PathBuf> {
    validate_path(path)?;
    Ok(Path::new(path)
        .components()
        .filter(|part| *part != Component::CurDir)
        .collect())
}

fn relative_path(path: &str, extra_mount: &[String]) -> Result<PathBuf> {
    let normalized = normalized_path(path)?;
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
    fn from_args(mut args: MultiValue) -> mlua::Result<Self> {
        if args.len() > 1 {
            return Err(mlua::Error::runtime(
                "mountpoints expects at most one argument",
            ));
        }
        let mut filter = match args.pop_front() {
            None => return Ok(Self::default()),
            Some(Value::String(prefix)) => Self {
                prefix: Some(prefix.to_str()?.to_owned()),
                ..Self::default()
            },
            Some(Value::Table(table)) => Self {
                prefix: table.get("prefix")?,
                partition: table.get("partition")?,
                file_type: table.get("type")?,
            },
            _ => {
                return Err(mlua::Error::runtime(
                    "mountpoints expects a string or filter table",
                ));
            }
        };
        if let Some(prefix) = &mut filter.prefix {
            let normalized = normalized_path(prefix).map_err(mlua::Error::external)?;
            *prefix = normalized.to_string_lossy().into_owned();
        }
        if let Some(partition) = &filter.partition {
            validate_path(partition).map_err(mlua::Error::external)?;
            if Path::new(partition).components().count() != 1 {
                return Err(mlua::Error::runtime(
                    "mountpoints partition must be one path component",
                ));
            }
        }
        if let Some(file_type) = filter.file_type.as_deref()
            && !matches!(file_type, "file" | "directory" | "symlink" | "whiteout")
        {
            return Err(mlua::Error::runtime(
                "mountpoints type must be file, directory, symlink, or whiteout",
            ));
        }
        Ok(filter)
    }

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

fn file_type_name(file_type: &NodeFileType) -> &'static str {
    match file_type {
        NodeFileType::RegularFile => "file",
        NodeFileType::Directory => "directory",
        NodeFileType::Symlink => "symlink",
        NodeFileType::Whiteout => "whiteout",
    }
}

/// Both queries and all scripts for a module see the same pre-rule snapshot.
fn cached_mountpoints<'a>(
    cache: &'a mut Option<Vec<ModuleMountPoint>>,
    module_dir: &Path,
    extra_mount: &[String],
) -> mlua::Result<&'a [ModuleMountPoint]> {
    match cache {
        Some(points) => Ok(points),
        None => {
            let points = collect_module_mountpoints(module_dir, extra_mount)
                .map_err(mlua::Error::external)?;
            Ok(cache.insert(points))
        }
    }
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

pub(crate) struct ApiV2 {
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
    pub(crate) fn load_module(
        &self,
        module: &str,
        module_dir: &Path,
        plan: &mut ModulePlan,
        extra_mount: &[String],
        mountpoints: &mut Option<Vec<ModuleMountPoint>>,
    ) -> Result<()> {
        let plan = RefCell::new(plan);
        let mountpoints = RefCell::new(mountpoints);
        let globals = self.lua.globals();
        self.lua
            .scope(|scope| {
                let list = scope.create_function(|lua, args: MultiValue| {
                    let filter = MountPointFilter::from_args(args)?;
                    let mut cache = mountpoints.borrow_mut();
                    let points = cached_mountpoints(&mut cache, module_dir, extra_mount)?;
                    lua.create_sequence_from(
                        points
                            .iter()
                            .filter(|point| filter.matches(point))
                            .map(|point| point.path.as_str()),
                    )
                })?;
                globals.raw_set("mountpoints", list)?;

                let info = scope.create_function(|lua, args: MultiValue| {
                    let path = relative_path(&string_arg(args)?, extra_mount)
                        .map_err(mlua::Error::external)?;
                    let path = path.to_string_lossy();
                    let mut cache = mountpoints.borrow_mut();
                    let points = cached_mountpoints(&mut cache, module_dir, extra_mount)?;
                    points
                        .iter()
                        .find(|point| point.path == path)
                        .map(|point| mountpoint_table(lua, point))
                        .transpose()
                })?;
                globals.raw_set("mountinfo", info)?;

                let skip = scope.create_function(|_, args: MultiValue| {
                    if !args.is_empty() {
                        return Err(mlua::Error::runtime("skip expects no arguments"));
                    }
                    **plan.borrow_mut() = ModulePlan {
                        skip: true,
                        ..ModulePlan::default()
                    };
                    Ok(())
                })?;
                globals.raw_set("skip", skip)?;

                for (name, remove) in [("block", false), ("remove", true)] {
                    let plan = &plan;
                    let rule = scope.create_function(move |_, args: MultiValue| {
                        let mut plan = plan.borrow_mut();
                        if plan.skip {
                            return Ok(());
                        }
                        let path = relative_path(&string_arg(args)?, extra_mount)
                            .map_err(mlua::Error::external)?;
                        if remove {
                            plan.removed.insert(path);
                        } else {
                            plan.blocked.insert(path);
                        }
                        Ok(())
                    })?;
                    globals.raw_set(name, rule)?;
                }

                let replace = scope.create_function(|_, args: MultiValue| {
                    let mut plan = plan.borrow_mut();
                    if plan.skip {
                        return Ok(());
                    }
                    let (source, target) = string_pair(args)?;
                    plan.replace(source, &target, extra_mount)
                        .map_err(mlua::Error::external)
                })?;
                globals.raw_set("replace", replace)?;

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
                    globals.raw_set(name, Value::Nil)?;
                }
                result
            })
            .map_err(|error| self.error("API 2 load", Some(module), error.into()))
    }
}
