// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::path::{Path, PathBuf};

use mlua::{Lua, MultiValue, Result, Value};

/// Normalize lexically. A relative path can retain leading `..` components.
fn normalized_components(input: &str) -> Vec<&str> {
    let absolute = input.starts_with('/');
    let mut parts = Vec::new();
    for part in input.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|&last| last != "..") => {
                parts.pop();
            }
            ".." if absolute => {}
            _ => parts.push(part),
        }
    }
    if !absolute && parts.is_empty() {
        parts.push(".");
    }
    parts
}

fn normalize(input: &str) -> String {
    let joined = normalized_components(input).join("/");
    if input.starts_with('/') {
        format!("/{joined}")
    } else {
        joined
    }
}

fn relative(path: &str, base: &str) -> Result<String> {
    if path.starts_with('/') != base.starts_with('/') {
        return Err(mlua::Error::runtime(
            "path.relative requires matching path roots",
        ));
    }
    let path = normalized_components(path);
    let base = normalized_components(base);
    let common = path
        .iter()
        .zip(&base)
        .take_while(|(left, right)| left == right)
        .count();
    let mut result = vec![".."; base.len() - common];
    result.extend_from_slice(&path[common..]);
    if result.is_empty() {
        Ok(".".into())
    } else {
        Ok(result.join("/"))
    }
}

fn normalized_arg(mut args: MultiValue, name: &str) -> Result<String> {
    let (Some(Value::String(input)), None) = (args.pop_front(), args.pop_front()) else {
        return Err(mlua::Error::runtime(format!(
            "path.{name} expects one string"
        )));
    };
    Ok(normalize(&input.to_str()?))
}

fn join(_: &Lua, args: MultiValue) -> Result<String> {
    if args.is_empty() {
        return Err(mlua::Error::runtime(
            "path.join expects at least one argument",
        ));
    }
    let mut joined = PathBuf::new();
    for arg in args {
        let Value::String(part) = arg else {
            return Err(mlua::Error::runtime("path.join expects string arguments"));
        };
        joined.push(part.to_str()?.as_ref());
    }
    Ok(normalize(&joined.to_string_lossy()))
}

fn basename(_: &Lua, args: MultiValue) -> Result<String> {
    let path = normalized_arg(args, "basename")?;
    Ok(Path::new(&path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or(path))
}

fn dirname(_: &Lua, args: MultiValue) -> Result<String> {
    let path = normalized_arg(args, "dirname")?;
    let parent = Path::new(&path)
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    Ok(parent.to_string_lossy().into_owned())
}

fn relative_path(_: &Lua, mut args: MultiValue) -> Result<String> {
    let (Some(Value::String(path)), Some(Value::String(base)), None) =
        (args.pop_front(), args.pop_front(), args.pop_front())
    else {
        return Err(mlua::Error::runtime("path.relative expects two strings"));
    };
    relative(&path.to_str()?, &base.to_str()?)
}

pub(super) fn install(lua: &Lua) -> Result<()> {
    let path = lua.create_table()?;
    path.set("join", lua.create_function(join)?)?;
    path.set(
        "normalize",
        lua.create_function(|_, args| normalized_arg(args, "normalize"))?,
    )?;
    path.set("basename", lua.create_function(basename)?)?;
    path.set("dirname", lua.create_function(dirname)?)?;
    path.set("relative", lua.create_function(relative_path)?)?;
    lua.globals().set("path", path)
}
