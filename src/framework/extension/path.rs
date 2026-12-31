// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::path::{Component, Path, PathBuf};

use mlua::{Lua, MultiValue, Result, Table, Value};

fn string_args(args: MultiValue, expected: &'static str) -> mlua::Result<Vec<String>> {
    args.into_iter()
        .map(|value| match value {
            Value::String(value) => value.to_str().map(|value| value.to_owned()),
            _ => Err(mlua::Error::runtime(expected)),
        })
        .collect()
}

fn normalize(input: &str) -> String {
    let path = Path::new(input);
    let absolute = path.is_absolute();
    let mut components = Vec::<String>::new();
    for component in path.components() {
        match component {
            Component::RootDir => {}
            Component::CurDir => {}
            Component::ParentDir => {
                if components.last().is_some_and(|part| part != "..") {
                    components.pop();
                } else if !absolute {
                    components.push("..".into());
                }
            }
            Component::Normal(part) => components.push(part.to_string_lossy().into_owned()),
            Component::Prefix(prefix) => components.push(prefix.as_os_str().to_string_lossy().into()),
        }
    }
    let joined = components.join("/");
    if absolute {
        if joined.is_empty() {
            "/".into()
        } else {
            format!("/{joined}")
        }
    } else if joined.is_empty() {
        ".".into()
    } else {
        joined
    }
}

fn normalized_components(path: &str) -> (bool, Vec<String>) {
    let normalized = normalize(path);
    (
        normalized.starts_with('/'),
        normalized
            .trim_start_matches('/')
            .split('/')
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

fn install_function(
    lua: &Lua,
    table: &Table,
    name: &'static str,
    function: impl Fn(&Lua, MultiValue) -> mlua::Result<Value> + 'static,
) -> mlua::Result<()> {
    table.set(name, lua.create_function(function)?)
}

pub(super) fn install(lua: &Lua) -> Result<()> {
    let path = lua.create_table()?;
    install_function(lua, &path, "join", |lua, args| {
        let args = string_args(args, "path.join expects string arguments")?;
        if args.is_empty() {
            return Err(mlua::Error::runtime("path.join expects at least one argument"));
        }
        let mut joined = PathBuf::new();
        for arg in args {
            joined.push(arg);
        }
        Ok(Value::String(lua.create_string(normalize(&joined.to_string_lossy()))?))
    })?;
    install_function(lua, &path, "normalize", |lua, args| {
        let args = string_args(args, "path.normalize expects one string")?;
        if args.len() != 1 {
            return Err(mlua::Error::runtime("path.normalize expects one string"));
        }
        Ok(Value::String(lua.create_string(normalize(&args[0]))?))
    })?;
    install_function(lua, &path, "basename", |lua, args| {
        let args = string_args(args, "path.basename expects one string")?;
        if args.len() != 1 {
            return Err(mlua::Error::runtime("path.basename expects one string"));
        }
        let normalized = normalize(&args[0]);
        let basename = Path::new(&normalized)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| normalized.clone());
        Ok(Value::String(lua.create_string(basename)?))
    })?;
    install_function(lua, &path, "dirname", |lua, args| {
        let args = string_args(args, "path.dirname expects one string")?;
        if args.len() != 1 {
            return Err(mlua::Error::runtime("path.dirname expects one string"));
        }
        let normalized = normalize(&args[0]);
        let dirname = Path::new(&normalized)
            .parent()
            .map(|parent| parent.to_string_lossy().into_owned())
            .filter(|parent| !parent.is_empty())
            .unwrap_or_else(|| ".".into());
        Ok(Value::String(lua.create_string(dirname)?))
    })?;
    install_function(lua, &path, "relative", |lua, args| {
        let args = string_args(args, "path.relative expects two strings")?;
        if args.len() != 2 {
            return Err(mlua::Error::runtime("path.relative expects two strings"));
        }
        let (path_absolute, path_parts) = normalized_components(&args[0]);
        let (base_absolute, base_parts) = normalized_components(&args[1]);
        if path_absolute != base_absolute {
            return Err(mlua::Error::runtime("path.relative requires matching path roots"));
        }
        let common = path_parts
            .iter()
            .zip(&base_parts)
            .take_while(|(left, right)| left == right)
            .count();
        let mut result = vec!["..".to_owned(); base_parts.len() - common];
        result.extend(path_parts[common..].iter().cloned());
        let result = if result.is_empty() {
            ".".to_owned()
        } else {
            result.join("/")
        };
        Ok(Value::String(lua.create_string(result)?))
    })?;
    lua.globals().set("path", path)
}
