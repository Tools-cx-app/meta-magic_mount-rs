// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::{
    ffi::CString,
    fs, io,
    os::{fd::RawFd, unix::ffi::OsStrExt},
    path::{Path, PathBuf},
    sync::LazyLock,
};

use anyhow::Context;
use parking_lot::Mutex;

use crate::framework::Result;

static DRIVER_FD: LazyLock<Option<RawFd>> =
    LazyLock::new(|| scan_driver_fd().or_else(request_driver_fd));
static PENDING_UMOUNTS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

const FLAG_LATE_LOAD: u32 = 1 << 2;
const TRY_UMOUNT_ADD: u8 = 1;

const GET_INFO: u32 = libc::_IOR::<GetInfoCmd>(b'K' as u32, 2) as u32;
// These UAPI requests encode size 0 despite accepting command buffers.
const GET_INFO_LEGACY: u32 = libc::_IOR::<()>(b'K' as u32, 2) as u32;
const MANAGE_TRY_UMOUNT: u32 = libc::_IOW::<()>(b'K' as u32, 18) as u32;
const ENABLE_KPM: u32 = libc::_IOR::<()>(b'K' as u32, 102) as u32;

#[repr(C)]
#[derive(Default)]
struct EnableKpmCmd {
    enabled: u8,
}

#[repr(C)]
#[derive(Default)]
struct GetInfoCmd {
    version: u32,
    flags: u32,
    features: u32,
    uapi_version: u32,
}

// The UAPI uses __aligned_u64, including on 32-bit targets.
#[repr(C, align(8))]
struct TryUmountCmd {
    arg: u64,
    flags: u32,
    mode: u8,
}

fn scan_driver_fd() -> Option<RawFd> {
    let mut driver = None;
    for entry in fs::read_dir("/proc/self/fd").ok()?.flatten() {
        let Ok(fd) = entry.file_name().to_string_lossy().parse::<RawFd>() else {
            continue;
        };
        let Ok(target) = fs::read_link(entry.path()) else {
            continue;
        };
        if target == Path::new("anon_inode:[ksu_driver_su]") {
            return Some(fd);
        }
        if target == Path::new("anon_inode:[ksu_driver]") {
            driver = Some(fd);
        }
    }
    driver
}

fn request_driver_fd() -> Option<RawFd> {
    let mut fd: RawFd = -1;
    // SAFETY: ReSukiSU's reboot hook writes an fd to the valid output pointer.
    unsafe {
        libc::syscall(
            libc::SYS_reboot,
            0xDEADBEEF_u32,
            0xCAFEBABE_u32,
            0,
            &raw mut fd,
        );
    }
    (fd >= 0).then_some(fd)
}

fn ksuctl<T>(request: u32, cmd: &mut T) -> io::Result<()> {
    let fd = DRIVER_FD
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "KernelSU driver fd unavailable"))?;
    // SAFETY: Private callers supply the matching repr(C) UAPI buffer, which
    // remains valid for the entire synchronous ioctl call.
    let ret = unsafe { libc::ioctl(fd, request as _, cmd as *mut T) };
    if ret < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn get_info() -> io::Result<GetInfoCmd> {
    let mut cmd = GetInfoCmd::default();
    if ksuctl(GET_INFO, &mut cmd).is_err() {
        cmd = GetInfoCmd::default();
        ksuctl(GET_INFO_LEGACY, &mut cmd)?;
    }
    Ok(cmd)
}

fn register_umount(target: &Path) -> anyhow::Result<()> {
    let bytes = target.as_os_str().as_bytes();
    anyhow::ensure!(
        (1..=255).contains(&bytes.len()),
        "mount path must be 1–255 bytes"
    );
    let path = CString::new(bytes)?;
    let mut cmd = TryUmountCmd {
        arg: path.as_ptr() as u64,
        flags: libc::MNT_DETACH as u32,
        mode: TRY_UMOUNT_ADD,
    };
    match ksuctl(MANAGE_TRY_UMOUNT, &mut cmd) {
        Ok(()) => Ok(()),
        Err(error) if error.raw_os_error() == Some(libc::EEXIST) => Ok(()),
        Err(error) => Err(error.into()),
    }
}

pub fn check_ksu() -> bool {
    match get_info() {
        Ok(info) => {
            log::info!("KernelSU Version: {}", info.version);
            true
        }
        Err(error) => {
            log::debug!("KernelSU detection failed: {error}");
            false
        }
    }
}

pub fn check_late_load() -> bool {
    get_info().is_ok_and(|info| info.flags & FLAG_LATE_LOAD != 0)
}

/// Some reports an accessible ENABLE_KPM API and its enabled state.
/// None means probing failed, including unsupported or permission denied.
pub fn check_kpm() -> Option<bool> {
    let mut cmd = EnableKpmCmd::default();
    match ksuctl(ENABLE_KPM, &mut cmd) {
        Ok(()) => Some(cmd.enabled != 0),
        Err(error) => {
            log::debug!("KPM detection failed: {error}");
            None
        }
    }
}

pub fn send_unmountable(target: impl Into<PathBuf>) {
    let mut pending = PENDING_UMOUNTS.lock();
    if pending.is_empty() {
        if !check_ksu() {
            return;
        }
        if check_kpm().is_some() {
            log::warn!("KPM interface detected, unmount registration may fail on SukiSU-Ultra");
        }
    }
    pending.push(target.into());
}

pub fn unmount() -> Result<()> {
    let mut pending = PENDING_UMOUNTS.lock();
    if pending.is_empty() || !check_ksu() {
        return Ok(());
    }

    for target in pending.iter() {
        register_umount(target).with_context(|| {
            format!(
                "Failed to register KernelSU unmount path {}",
                target.display()
            )
        })?;
        log::debug!("registered KernelSU unmount path {}", target.display());
    }
    pending.clear();
    Ok(())
}
