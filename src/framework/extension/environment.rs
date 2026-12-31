// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::fs::{self, FileType};
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

use mlua::{IntoLua, Lua, LuaSerdeExt, MultiValue, Result, Value};
use rustc_hash::FxHashSet;

use super::path;
use crate::framework::config::Config;
use crate::framework::mount::read_blocklist;
use crate::framework::scanner::{AppModule, ModuleInfo};
use crate::platform::system::System;

#[derive(Clone, Copy)]
enum FileQuery {
    Exists,
    IsFile,
    IsDir,
    IsSymlink,
    Type,
    Size,
    Mode,
}

impl FileQuery {
    fn read(self, lua: &Lua, name: &str, path: &Path) -> Result<Value> {
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(match self {
                    Self::Exists | Self::IsFile | Self::IsDir | Self::IsSymlink => {
                        Value::Boolean(false)
                    }
                    Self::Type | Self::Size | Self::Mode => Value::Nil,
                });
            }
            Err(error) => {
                return Err(mlua::Error::runtime(format!(
                    "{name} cannot inspect {path:?}: {error}"
                )));
            }
        };
        match self {
            Self::Exists => Ok(Value::Boolean(true)),
            Self::IsFile => Ok(Value::Boolean(metadata.is_file())),
            Self::IsDir => Ok(Value::Boolean(metadata.is_dir())),
            Self::IsSymlink => Ok(Value::Boolean(metadata.is_symlink())),
            Self::Type => file_type(&metadata.file_type()).into_lua(lua),
            Self::Size => i64::try_from(metadata.len())
                .map(Value::Integer)
                .map_err(|_| mlua::Error::runtime("file size exceeds Lua integer range")),
            Self::Mode => Ok(Value::Integer(metadata.mode().into())),
        }
    }
}

fn file_type(file_type: &FileType) -> &'static str {
    if file_type.is_file() {
        "file"
    } else if file_type.is_dir() {
        "directory"
    } else if file_type.is_symlink() {
        "symlink"
    } else {
        "other"
    }
}

fn resolve_file_path(module_dir: &Path, base: &Path, input: &str) -> Result<PathBuf> {
    if input.is_empty() || input.chars().any(char::is_control) {
        return Err(mlua::Error::runtime(
            "file path is empty or contains a control character",
        ));
    }
    let path = Path::new(input);
    if path
        .components()
        .any(|component| component == Component::ParentDir)
    {
        return Err(mlua::Error::runtime(
            "file path cannot contain parent components",
        ));
    }
    let resolved = base.join(path);
    let relative = resolved
        .strip_prefix(module_dir)
        .map_err(|_| mlua::Error::runtime("file path is outside the module directory"))?;

    // Only the final entry may be a symlink. Queries inspect the link itself.
    let mut cursor = module_dir.to_owned();
    let mut parents = relative.components();
    parents.next_back();
    for component in parents {
        cursor.push(component);
        let metadata = fs::symlink_metadata(&cursor).map_err(|error| {
            mlua::Error::runtime(format!("cannot inspect path component {cursor:?}: {error}"))
        })?;
        if !metadata.is_dir() {
            return Err(mlua::Error::runtime(
                "file path cannot traverse a symlink or non-directory",
            ));
        }
    }
    Ok(resolved)
}

/// The same boot inputs drive all script VMs and mount collection. Never expose
/// mutable mount results: their values would depend on script execution order.
pub(crate) struct Environment {
    pub(crate) config: Config,
    module_dir: PathBuf,
    pub(crate) partitions: Vec<String>,
    pub(crate) extra_mount: Vec<String>,
    pub(crate) blocklist: FxHashSet<String>,
    modules: Vec<Rc<ModuleInfo>>,
    framework: Option<&'static str>,
    system: System,
}

impl Environment {
    pub(crate) fn new(
        module_dir: &Path,
        modules: &[AppModule],
        config: Config,
        root: &Path,
        framework: Option<&'static str>,
    ) -> Self {
        Self {
            module_dir: module_dir.to_owned(),
            partitions: config.mount_partitions(root),
            extra_mount: config.extra_mount_partitions(root),
            config,
            blocklist: read_blocklist(module_dir),
            modules: modules
                .iter()
                .map(|module| Rc::clone(&module.info))
                .collect(),
            framework,
            system: System::default(),
        }
    }

    fn module(&self, id: &str) -> Option<&Rc<ModuleInfo>> {
        // scan_modules returns identities in ascending module.prop ID order.
        let index = self.modules.partition_point(|info| info.id.as_str() < id);
        self.modules.get(index).filter(|info| info.id == id)
    }

    fn module_info(&self, lua: &Lua, info: Option<&ModuleInfo>) -> Result<Value> {
        let Some(info) = info else {
            return Ok(Value::Nil);
        };
        let value = lua.to_value(info)?;
        let table = value
            .as_table()
            .expect("module metadata serializes to a table");
        let blocked = self.blocklist.contains(&info.id);
        table.set("disabled", info.disabled)?;
        table.set("remove", info.remove)?;
        table.set("skip_mount", info.skip_mount)?;
        table.set("blocklisted", blocked)?;
        table.set("mountable", info.scan_allowed() && !blocked)?;
        Ok(value)
    }

    pub(super) fn install(self: &Rc<Self>, lua: &Lua, module: Option<&str>) -> Result<()> {
        let current = module.and_then(|id| self.module(id));
        path::install(lua)?;
        self.install_file_queries(lua, current)?;
        self.install_system_queries(lua)?;
        self.install_module_queries(lua, current.cloned())?;
        self.install_config_queries(lua)
    }

    fn install_system_queries(self: &Rc<Self>, lua: &Lua) -> Result<()> {
        self.query(lua, "sdk", |lua, env| env.system.sdk().into_lua(lua))?;
        self.query(lua, "arch", |lua, _| std::env::consts::ARCH.into_lua(lua))?;
        self.query(lua, "kernel", |lua, env| env.system.kernel().into_lua(lua))?;
        self.query(lua, "framework", |lua, env| env.framework.into_lua(lua))?;
        self.query(lua, "version", |lua, _| {
            env!("CARGO_PKG_VERSION").into_lua(lua)
        })?;
        self.lookup(lua, "getprop", |lua, env, key| {
            env.system.getprop(key).into_lua(lua)
        })
    }

    fn install_module_queries(
        self: &Rc<Self>,
        lua: &Lua,
        current: Option<Rc<ModuleInfo>>,
    ) -> Result<()> {
        self.query(lua, "modules", |lua, env| {
            lua.create_sequence_from(env.modules.iter().map(|info| info.id.as_str()))
                .map(Value::Table)
        })?;
        self.lookup(lua, "module_info", |lua, env, id| {
            env.module_info(lua, env.module(id).map(Rc::as_ref))
        })?;
        self.lookup(lua, "installed", |_, env, id| {
            Ok(Value::Boolean(env.module(id).is_some()))
        })?;
        self.lookup(lua, "enabled", |_, env, id| {
            Ok(Value::Boolean(
                env.module(id).is_some_and(|info| info.enabled),
            ))
        })?;
        self.lookup(lua, "module_path", |lua, env, id| {
            env.module(id)
                .map(|info| info.source_path.as_str())
                .into_lua(lua)
        })?;
        self.query(lua, "current_module", move |lua, env| {
            env.module_info(lua, current.as_deref())
        })
    }

    fn install_config_queries(self: &Rc<Self>, lua: &Lua) -> Result<()> {
        self.query(lua, "partitions", |lua, env| {
            lua.create_sequence_from(
                std::iter::once("system").chain(env.partitions.iter().map(String::as_str)),
            )
            .map(Value::Table)
        })?;
        self.query(lua, "extra_mounts", |lua, env| {
            lua.create_sequence_from(env.extra_mount.iter().map(String::as_str))
                .map(Value::Table)
        })?;
        self.lookup(lua, "has_partition", |_, env, name| {
            Ok(Value::Boolean(
                name == "system"
                    || env
                        .partitions
                        .iter()
                        .chain(&env.extra_mount)
                        .any(|p| p == name),
            ))
        })?;
        self.query(lua, "mountsource", |lua, env| {
            env.config.mountsource.as_str().into_lua(lua)
        })?;
        self.query(lua, "config", |lua, env| lua.to_value(&env.config))
    }

    fn install_file_queries(
        self: &Rc<Self>,
        lua: &Lua,
        current: Option<&Rc<ModuleInfo>>,
    ) -> Result<()> {
        for (name, query) in [
            ("exists", FileQuery::Exists),
            ("is_file", FileQuery::IsFile),
            ("is_dir", FileQuery::IsDir),
            ("is_symlink", FileQuery::IsSymlink),
            ("file_type", FileQuery::Type),
            ("file_size", FileQuery::Size),
            ("file_mode", FileQuery::Mode),
        ] {
            let current = current.cloned();
            self.lookup(lua, name, move |lua, env, input| {
                let base = current.as_ref().map_or(env.module_dir.as_path(), |info| {
                    Path::new(&info.source_path)
                });
                let path = resolve_file_path(&env.module_dir, base, input)?;
                query.read(lua, name, &path)
            })?;
        }
        Ok(())
    }

    fn query(
        self: &Rc<Self>,
        lua: &Lua,
        name: &'static str,
        query: impl Fn(&Lua, &Self) -> Result<Value> + 'static,
    ) -> Result<()> {
        let env = Rc::clone(self);
        lua.globals().set(
            name,
            lua.create_function(move |lua, args: MultiValue| {
                if !args.is_empty() {
                    return Err(mlua::Error::runtime(format!("{name} expects no arguments")));
                }
                query(lua, &env)
            })?,
        )
    }

    fn lookup(
        self: &Rc<Self>,
        lua: &Lua,
        name: &'static str,
        lookup: impl Fn(&Lua, &Self, &str) -> Result<Value> + 'static,
    ) -> Result<()> {
        let env = Rc::clone(self);
        lua.globals().set(
            name,
            lua.create_function(move |lua, mut args: MultiValue| {
                let (Some(Value::String(key)), None) = (args.pop_front(), args.pop_front()) else {
                    return Err(mlua::Error::runtime(format!("{name} expects one string")));
                };
                lookup(lua, &env, &key.to_str()?)
            })?,
        )
    }
}
