// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::path::Path;
use std::rc::Rc;

use mlua::{IntoLua, Lua, LuaSerdeExt, MultiValue, Result, Value};
use rustc_hash::FxHashSet;

use crate::framework::config::Config;
use crate::framework::mount::read_blocklist;
use crate::framework::scanner::{AppModule, ModuleInfo};
use crate::platform::system::System;

/// The same boot inputs drive all script VMs and mount collection. Never expose
/// mutable mount results: their values would depend on script execution order.
pub(in crate::framework) struct Environment {
    pub(in crate::framework) config: Config,
    pub(in crate::framework) partitions: Vec<String>,
    pub(in crate::framework) extra_mount: Vec<String>,
    pub(in crate::framework) blocklist: FxHashSet<String>,
    modules: Vec<Rc<ModuleInfo>>,
    framework: Option<&'static str>,
    system: System,
}

impl Environment {
    pub(in crate::framework) fn new(
        module_dir: &Path,
        modules: &[AppModule],
        config: Config,
        root: &Path,
        framework: Option<&'static str>,
    ) -> Self {
        Self {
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
        self.query(lua, "sdk", |lua, env| env.system.sdk().into_lua(lua))?;
        self.query(lua, "arch", |lua, _| std::env::consts::ARCH.into_lua(lua))?;
        self.query(lua, "kernel", |lua, env| env.system.kernel().into_lua(lua))?;
        self.query(lua, "framework", |lua, env| env.framework.into_lua(lua))?;
        self.query(lua, "version", |lua, _| {
            env!("CARGO_PKG_VERSION").into_lua(lua)
        })?;
        self.lookup(lua, "getprop", |lua, env, key| {
            env.system.getprop(key).into_lua(lua)
        })?;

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
        let current = module.and_then(|id| self.module(id)).cloned();
        self.query(lua, "current_module", move |lua, env| {
            env.module_info(lua, current.as_deref())
        })?;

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
