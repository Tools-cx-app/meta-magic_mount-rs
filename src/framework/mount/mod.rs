// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

mod bind;
mod collect;
mod magic;
mod mirror;
mod mount_list;
mod tree;

use super::Result;
pub(super) use bind::bind_mount;
pub(in crate::framework) use collect::{collect_module_files, collect_module_mountpoints, read_blocklist};
pub(super) use magic::magic_mount;
pub(super) use mount_list::MountList;
pub(in crate::framework) use tree::NodeFileType;

pub(crate) fn emulated_soft_reboot() -> Result<()> {
    MountList::unmount_persisted()
}
