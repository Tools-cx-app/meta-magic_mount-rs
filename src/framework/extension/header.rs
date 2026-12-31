// Copyright (C) 2027 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use crate::framework::error::{Error, Result};
use crate::framework::scanner::validate_module_id;

pub(super) enum Header<'a> {
    V1,
    V2 { module: &'a str },
}

/// Skips Lua whitespace and comments without interpreting strings as comments.
fn skip_comments(mut text: &str) -> Result<&str> {
    loop {
        text = text.trim_start();
        let Some(comment) = text.strip_prefix("--") else {
            return Ok(text);
        };
        if let Some(long) = comment.strip_prefix('[') {
            let equals = long.bytes().take_while(|&byte| byte == b'=').count();
            if long.as_bytes().get(equals) == Some(&b'[') {
                let end = format!("]{}]", "=".repeat(equals));
                let content = &long[equals + 1..];
                let offset = content.find(&end).ok_or(Error::LuaHeader {
                    field: "comment",
                    reason: "unclosed long comment",
                })?;
                text = &content[offset + end.len()..];
                continue;
            }
        }
        text = comment.split_once('\n').map_or("", |(_, rest)| rest);
    }
}

/// Reads one literal declaration and returns the remaining lines.
fn declaration<'a>(text: &'a str, name: &'static str) -> Result<(&'a str, &'a str)> {
    let text = skip_comments(text)?;
    let (line, rest) = text.split_once('\n').unwrap_or((text, ""));
    let (key, value) = line.split_once('=').ok_or(Error::LuaHeader {
        field: name,
        reason: "expected a literal declaration at file header",
    })?;
    if key.trim() != name {
        return Err(Error::LuaHeader {
            field: name,
            reason: "expected declaration at file header",
        });
    }
    Ok((value.trim(), rest))
}

fn module_id(literal: &str) -> Result<&str> {
    let id = literal
        .strip_prefix('\'')
        .and_then(|text| text.strip_suffix('\''))
        .or_else(|| literal.strip_prefix('"')?.strip_suffix('"'))
        .ok_or(Error::LuaHeader {
            field: "MODULE",
            reason: "expected a quoted literal module ID",
        })?;
    validate_module_id(id)?;
    Ok(id)
}

/// Replaces consumed header bytes with whitespace to preserve Lua line numbers.
pub(super) fn header(content: &str) -> Result<(Header<'_>, String)> {
    let (api, rest) = declaration(content, "API")?;
    let (header, rest) = match api {
        "1" => (Header::V1, rest),
        "2" => {
            let (literal, body) = declaration(rest, "MODULE")?;
            let module = module_id(literal)?;
            (Header::V2 { module }, body)
        }
        _ => return Err(Error::LuaApi { value: api.into() }),
    };
    let prefix = &content[..content.len() - rest.len()];
    let mut body: String = prefix
        .chars()
        .map(|c| if c == '\n' { '\n' } else { ' ' })
        .collect();
    body.push_str(rest);
    Ok((header, body))
}
