// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::cell::Cell;
use std::fmt::Display;
use std::path::Path;
use std::rc::Rc;

use log::Level;
use mlua::{Function, Lua, MultiValue, Value};

pub(super) struct ScriptLog {
    context: String,
    // Scripts can cache log functions at the top level and reuse them in any callback.
    pub(super) phase: Cell<&'static str>,
}

impl ScriptLog {
    pub(super) fn install(
        lua: &Lua,
        path: &Path,
        api: u8,
        module: Option<&str>,
    ) -> mlua::Result<Rc<Self>> {
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        let module = module.unwrap_or("-");
        let logger = Rc::new(Self {
            context: format!("script={file} api={api} module={module}"),
            phase: Cell::new("loading"),
        });
        let log = lua.create_table()?;
        for (name, level) in [
            ("info", Level::Info),
            ("warn", Level::Warn),
            ("error", Level::Error),
            ("debug", Level::Debug),
        ] {
            let logger = Rc::clone(&logger);
            log.set(
                name,
                lua.create_function(move |_, mut args: MultiValue| {
                    let (Some(Value::String(message)), None) = (args.pop_front(), args.pop_front())
                    else {
                        return Err(mlua::Error::runtime(format!(
                            "log.{name} expects one string"
                        )));
                    };
                    logger.write(level, message.display());
                    Ok(())
                })?,
            )?;
        }
        lua.globals().set("log", log)?;

        let tostring = lua.globals().get::<Function>("tostring")?;
        let printer = Rc::clone(&logger);
        let print = lua.create_function(move |_, args: MultiValue| {
            if args.len() == 1
                && let Some(Value::String(text)) = args.front()
            {
                printer.write(Level::Info, text.display());
                return Ok(());
            }
            let mut message = String::new();
            for (index, value) in args.into_iter().enumerate() {
                if index != 0 {
                    message.push('\t');
                }
                let text = tostring.call::<mlua::LuaString>(value)?;
                message.push_str(&String::from_utf8_lossy(&text.as_bytes()));
            }
            printer.write(Level::Info, message);
            Ok(())
        })?;
        lua.globals().set("print", print)?;
        Ok(logger)
    }

    fn write(&self, level: Level, message: impl Display) {
        log::log!(
            level,
            "[Lua {} phase={}] {message}",
            self.context,
            self.phase.get()
        );
    }
}
