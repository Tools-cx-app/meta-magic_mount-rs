// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::cell::OnceCell;

const SDK: &str = "ro.build.version.sdk";
const ALLOWED: &[&str] = &[
    SDK,
    "ro.build.version.release",
    "ro.build.version.security_patch",
    "ro.product.brand",
    "ro.product.manufacturer",
    "ro.product.model",
    "ro.product.device",
    "ro.product.cpu.abi",
    "ro.product.cpu.abilist",
    "ro.hardware",
];

#[derive(Default)]
pub(crate) struct System {
    properties: [OnceCell<Option<String>>; ALLOWED.len()],
    kernel: OnceCell<Option<String>>,
}

impl System {
    pub(crate) fn getprop(&self, key: &str) -> Option<&str> {
        let index = ALLOWED.iter().position(|&name| name == key)?;
        self.properties[index]
            .get_or_init(|| read_property(key))
            .as_deref()
    }

    pub(crate) fn sdk(&self) -> Option<u32> {
        self.getprop(SDK)?.parse().ok()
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
fn read_property(_: &str) -> Option<String> {
    None
}

#[cfg(target_os = "android")]
fn read_property(key: &str) -> Option<String> {
    use std::sync::LazyLock;

    use prop_rs_android::sys_prop;

    // ksu_props may panic while loading unsupported property contexts, after
    // publishing its Bionic API. Keep that failure local to property queries.
    static READY: LazyLock<bool> =
        LazyLock::new(|| match std::panic::catch_unwind(sys_prop::init) {
            Ok(Ok(())) => true,
            Ok(Err(error)) => {
                log::warn!("Cannot initialize Android property queries: {error}");
                false
            }
            Err(_) => false,
        });
    if !*READY {
        return None;
    }
    sys_prop::get(key)
}
