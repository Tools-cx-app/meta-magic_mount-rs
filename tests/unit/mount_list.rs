// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::{fs, io, path::PathBuf};

use super::*;

#[test]
fn drop_persists_recorded_targets() {
    let temp = tempfile::tempdir().unwrap();
    let list = temp.path().join("umount.list");

    {
        let mounts = MountList::new(&list).unwrap();
        mounts.record("/system");
        mounts.record("/vendor");
    }

    assert_eq!(fs::read_to_string(list).unwrap(), "/system\n/vendor\n");
}

#[test]
fn records_only_mounts_already_at_their_final_path() {
    let temp = tempfile::tempdir().unwrap();
    let list = temp.path().join("umount.list");

    {
        let mounts = MountList::new(&list).unwrap();
        mounts.record_if_final("/system", false);
        mounts.record_if_final("/vendor/lib/module.so", true);
    }

    assert_eq!(fs::read_to_string(list).unwrap(), "/system\n");
}

#[test]
fn commits_staged_mounts_after_parent_move() {
    let temp = tempfile::tempdir().unwrap();
    let list = temp.path().join("umount.list");

    {
        let mounts = MountList::new(&list).unwrap();
        mounts.record_if_final("/vendor/lib/module.so", true);
        mounts.commit_staged_under("/vendor");
    }

    assert_eq!(fs::read_to_string(list).unwrap(), "/vendor/lib/module.so\n");
}

#[test]
fn detaches_each_layer_at_the_same_target() {
    let temp = tempfile::tempdir().unwrap();
    let list = temp.path().join("umount.list");
    let hosts = Path::new("/system/etc/hosts");
    {
        let mounts = MountList::new(&list).unwrap();
        mounts.record(hosts);
        mounts.record_if_final(hosts, false);
        mounts.record(hosts);
    }

    let mut layers = vec!["original", "before", "magic", "after"];
    unmount_from(&list, |target| {
        assert_eq!(target, hosts);
        layers.pop().unwrap();
        Ok(())
    })
    .unwrap();
    assert_eq!(layers, ["original"]);
    assert!(!list.exists());
}

#[test]
fn retries_only_the_remaining_layers_at_the_same_target() {
    let temp = tempfile::tempdir().unwrap();
    let list = temp.path().join("umount.list");
    let target = Path::new("/vendor/lib/module.so");
    {
        let mounts = MountList::new(&list).unwrap();
        mounts.record_if_final(target, true);
        mounts.record_if_final("/system/etc/pending", true);
        mounts.commit_staged_under("/vendor");
        mounts.record(target);
        mounts.record(target);
    }

    let mut attempts = 0;
    unmount_from(&list, |path| {
        assert_eq!(path, target);
        attempts += 1;
        if attempts == 1 {
            Ok(())
        } else {
            Err(Error::Io(io::Error::other("busy")))
        }
    })
    .unwrap();
    assert_eq!(attempts, 3);
    assert_eq!(
        fs::read_to_string(&list).unwrap(),
        "/vendor/lib/module.so\n/vendor/lib/module.so\n"
    );

    let mut retries = 0;
    unmount_from(&list, |path| {
        assert_eq!(path, target);
        retries += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(retries, 2);
    assert!(!list.exists());
}

#[test]
fn unmounts_deepest_paths_first_and_retains_failures() {
    let temp = tempfile::tempdir().unwrap();
    let list = temp.path().join("umount.list");
    fs::write(&list, "/system\n/system/lib/modules\n/vendor\n").unwrap();
    let mut attempted = Vec::new();

    unmount_from(&list, |target| {
        attempted.push(target.to_path_buf());
        if target == std::path::Path::new("/system") {
            Err(crate::framework::error::Error::Io(io::Error::other("busy")))
        } else {
            Ok(())
        }
    })
    .unwrap();

    assert_eq!(
        attempted,
        ["/system/lib/modules", "/system", "/vendor"]
            .map(PathBuf::from)
            .to_vec()
    );
    assert_eq!(fs::read_to_string(list).unwrap(), "/system\n");
}

#[test]
fn removes_list_after_all_targets_unmount() {
    let temp = tempfile::tempdir().unwrap();
    let list = temp.path().join("umount.list");
    fs::write(&list, "/system\n/vendor\n").unwrap();

    unmount_from(&list, |_| Ok::<_, crate::framework::error::Error>(())).unwrap();

    assert!(!list.exists());
}
