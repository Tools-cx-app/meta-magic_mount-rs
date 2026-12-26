// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::cell::OnceCell;
use std::ffi::CStr;

const SDK: &CStr = c"ro.build.version.sdk";
const ALLOWED: &[&CStr] = &[
    SDK,
    c"ro.build.version.release",
    c"ro.build.version.security_patch",
    c"ro.product.brand",
    c"ro.product.manufacturer",
    c"ro.product.model",
    c"ro.product.device",
    c"ro.product.cpu.abi",
    c"ro.product.cpu.abilist",
    c"ro.hardware",
];

#[derive(Default)]
pub(crate) struct System {
    properties: [OnceCell<Option<String>>; ALLOWED.len()],
    kernel: OnceCell<Option<String>>,
}

impl System {
    pub(crate) fn getprop(&self, key: &str) -> Option<&str> {
        let index = ALLOWED
            .iter()
            .position(|name| name.to_bytes() == key.as_bytes())?;
        self.properties[index]
            .get_or_init(|| read_property(ALLOWED[index]))
            .as_deref()
    }

    pub(crate) fn sdk(&self) -> Option<u32> {
        self.getprop(SDK.to_str().unwrap())?.parse().ok()
    }

    pub(crate) fn kernel(&self) -> Option<&str> {
        self.kernel
            .get_or_init(|| {
                let mut release = std::fs::read_to_string("/proc/sys/kernel/osrelease").ok()?;
                release.truncate(release.trim_end().len());
                Some(release)
            })
            .as_deref()
    }
}

#[cfg(not(target_os = "android"))]
fn read_property(_: &CStr) -> Option<String> {
    None
}

#[cfg(target_os = "android")]
fn read_property(key: &CStr) -> Option<String> {
    use libc::{c_char, c_void, prop_info};

    // NDK sys/system_properties.h, API 26. Unlike __system_property_get,
    // this interface also supports long read-only properties.
    unsafe extern "C" {
        fn __system_property_read_callback(
            property: *const prop_info,
            callback: unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char, u32),
            cookie: *mut c_void,
        );
    }
    unsafe extern "C" fn read(cookie: *mut c_void, _: *const c_char, value: *const c_char, _: u32) {
        // SAFETY: Bionic supplies a NUL-terminated value during the synchronous
        // call below. The cookie points to its exclusively borrowed result.
        unsafe {
            *cookie.cast::<Option<String>>() =
                CStr::from_ptr(value).to_str().ok().map(str::to_owned);
        }
    }

    // SAFETY: key is NUL-terminated. A successful lookup returns a stable
    // property handle, and Bionic finishes the callback before returning.
    unsafe {
        let property = libc::__system_property_find(key.as_ptr());
        if property.is_null() {
            return None;
        }
        let mut result: Option<String> = None;
        __system_property_read_callback(property, read, (&raw mut result).cast());
        result
    }
}
