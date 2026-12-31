// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

use std::fs;

use super::*;
use crate::framework::{mount::collect_module_files, scanner::scan_modules};

impl Extensions {
    pub(in crate::framework) fn fixture(
        directory: &std::path::Path,
        module_dir: &std::path::Path,
        modules: &[AppModule],
        partitions: &[String],
        extra_mount: &[String],
    ) -> Result<Self> {
        let root = tempfile::tempdir()?;
        for name in partitions.iter().chain(extra_mount) {
            fs::create_dir_all(root.path().join(name))?;
        }
        let config = crate::framework::config::Config {
            partitions: partitions.to_vec(),
            extra_mount: extra_mount.to_vec(),
            ..Default::default()
        };
        let environment = Environment::new(module_dir, modules, config, root.path(), None);
        Self::load(directory, module_dir, environment)
    }
}

fn mountpoints_fixture() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let module = root.path().join("different-directory");
    fs::create_dir(&module).unwrap();
    fs::write(
        module.join("module.prop"),
        "id=example\nname=Example\nversion=1\nauthor=test\ndescription=test\n",
    )
    .unwrap();
    let scripts = root.path().join("lua");
    fs::create_dir(&scripts).unwrap();
    (root, module, scripts)
}

#[test]
fn environment_queries_share_boot_inputs_without_sharing_lua_tables() {
    use crate::framework::config::Config;
    use std::os::unix::fs::symlink;

    let (root, module, scripts) = mountpoints_fixture();
    for (id, marker) in [
        ("blocked", None),
        ("disabled", Some("disable")),
        ("pending", Some("remove")),
        ("skipped", Some("skip_mount")),
    ] {
        let dir = root.path().join(id);
        fs::create_dir(&dir).unwrap();
        fs::write(
            dir.join("module.prop"),
            format!("id={id}\nname={id}\nversion=2\nauthor=test\ndescription=test\n"),
        )
        .unwrap();
        if let Some(marker) = marker {
            fs::write(dir.join(marker), "").unwrap();
        }
    }
    let installer = root.path().join(env!("MODULE_ID"));
    fs::create_dir(&installer).unwrap();
    let blocklist = installer.join("metainstall.sh");
    fs::write(&blocklist, "BLOCKLIST='blocked'").unwrap();
    let device = tempfile::tempdir().unwrap();
    for path in [
        "system",
        "vendor",
        "product",
        "odm",
        "custom",
        "extra",
        "ineligible",
    ] {
        fs::create_dir(device.path().join(path)).unwrap();
    }
    symlink("../vendor", device.path().join("system/vendor")).unwrap();
    symlink("missing", device.path().join("system/ineligible")).unwrap();
    let config = Config {
        mountsource: "custom_source".into(),
        partitions: ["custom", "custom", "product", "absent", ".."]
            .map(String::from)
            .into(),
        extra_mount: ["extra", "extra", "ineligible"].map(String::from).into(),
        umount: true,
    };
    let mut modules = scan_modules(root.path());
    let env = Environment::new(root.path(), &modules, config, device.path(), Some("APatch"));
    fs::write(scripts.join("10-hooks.lua"), r#"API = 1
assert(framework() == 'APatch' and mountsource() == 'custom_source')
assert(current_module() == nil)
local ids = modules()
assert(table.concat(ids, ',') == 'blocked,disabled,example,pending,skipped')
ids[1] = 'changed'
assert(modules()[1] == 'blocked')
assert(installed('disabled') and not enabled('disabled') and module_info('disabled').disabled)
assert(installed('pending') and not enabled('pending') and module_info('pending').remove)
assert(enabled('skipped') and module_info('skipped').skip_mount and not module_info('skipped').mountable)
assert(enabled('blocked') and module_info('blocked').blocklisted and not module_info('blocked').mountable)
assert(not installed('absent') and not enabled('absent'))
assert(module_info('absent') == nil and module_path('../example') == nil)
assert(module_path('example') == moduledir .. '/different-directory')
assert(not installed('different-directory'))
local info = module_info('example')
info.name = 'changed'
assert(module_info('example').name == 'Example')
local cfg = config()
assert(cfg.umount and cfg.mountsource == mountsource() and #cfg.extra_mount == 3)
cfg.partitions[1] = 'changed'
cfg.extra_mount[1] = 'changed'
assert(config().partitions[1] == 'custom' and config().extra_mount[1] == 'extra')
function before()
    assert(table.concat(partitions(), ',') == 'system,vendor,odm,custom')
    assert(table.concat(extra_mounts(), ',') == 'extra')
    assert(has_partition('system') and has_partition('custom') and has_partition('extra'))
    assert(not has_partition('product') and not has_partition('absent') and not has_partition('ineligible'))
end
function after()
    assert(module_info('example').mountable and module_info('blocked').blocklisted)
end
"#).unwrap();
    fs::write(
        scripts.join("20-rules.lua"),
        r#"API = 2
MODULE = 'example'
local saved = current_module
assert(saved().id == MODULE and saved().version == '1')
function load()
    local info = saved()
    assert(info.author == 'test' and info.description == 'test' and info.name == 'Example')
    assert(info.source_path == module_path(MODULE) and info.enabled and info.mountable)
    info.enabled = false
    assert(current_module().enabled and config().umount and framework() == 'APatch')
    if enabled('skipped') and has_partition('extra') then block('extra/hidden') end
end
"#,
    )
    .unwrap();
    fs::write(
        scripts.join("30-blocked.lua"),
        "API = 2\nMODULE = 'blocked'\nfunction load() error('unexpected load') end",
    )
    .unwrap();
    fs::write(scripts.join("40-absent.lua"), "API = 2\nMODULE = 'absent'\nassert(current_module() == nil)\nfunction load() error('unexpected load') end").unwrap();
    fs::create_dir_all(module.join("extra")).unwrap();
    fs::write(module.join("extra/hidden"), "x").unwrap();
    fs::write(module.join("extra/kept"), "y").unwrap();
    fs::create_dir_all(module.join("system/custom")).unwrap();
    fs::write(module.join("system/custom/file"), "z").unwrap();
    // Collection must use the same eligibility snapshot even after inputs change.
    fs::write(blocklist, "BLOCKLIST='example'").unwrap();
    fs::write(module.join("disable"), "").unwrap();
    fs::remove_dir(device.path().join("custom")).unwrap();
    let hooks = Extensions::load(&scripts, root.path(), env).unwrap();
    hooks.bind_mounts(BindPhase::Before).unwrap();
    let tree = collect_module_files(&mut modules, &hooks).unwrap().unwrap();
    assert!(tree.children["custom"].children.contains_key("file"));
    assert!(tree.children["extra"].children.contains_key("kept"));
    assert!(!tree.children["extra"].children.contains_key("hidden"));
    hooks.bind_mounts(BindPhase::After).unwrap();
}

#[test]
fn system_queries_are_read_only_and_validate_arguments() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("system.lua"), format!(r#"API = 1
assert(version() == '{}' and arch() == '{}')
assert(framework() == nil and #modules() == 0)
assert(getprop('ro.serialno') == nil and getprop('ro.build.version.sdk\000x') == nil)
assert(sdk() == tonumber(getprop('ro.build.version.sdk')))
local release = kernel()
assert(release == nil or (type(release) == 'string' and not release:find('\n')))
assert(os == nil and io == nil and setprop == nil)
for _, query in ipairs({{sdk, arch, kernel, framework, version, modules, current_module, partitions, extra_mounts, config, mountsource}}) do
    assert(not pcall(query, nil))
end
for _, lookup in ipairs({{getprop, module_info, module_path, enabled, installed, has_partition}}) do
    assert(not pcall(lookup) and not pcall(lookup, 42) and not pcall(lookup, 'x', 'y'))
end
function before() assert(kernel() == release and sdk() == tonumber(getprop('ro.build.version.sdk'))) end
"#, env!("CARGO_PKG_VERSION"), std::env::consts::ARCH)).unwrap();
    let hooks = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[]).unwrap();
    hooks.bind_mounts(BindPhase::Before).unwrap();
}

#[test]
fn api2_mountpoints_support_filters_and_metadata() {
    let (root, module, scripts) = mountpoints_fixture();
    fs::create_dir_all(module.join("system/etc/subdir")).unwrap();
    fs::write(module.join("system/etc/file"), "hello").unwrap();
    fs::write(module.join("system/etc/subdir/nested"), "nested").unwrap();
    std::os::unix::fs::symlink("file", module.join("system/etc/link")).unwrap();
    fs::write(
        scripts.join("rules.lua"),
        r#"API = 2
MODULE = 'example'
function load()
    local scoped = mountpoints('system/etc')
    assert(#scoped == 5 and scoped[1] == 'system/etc' and scoped[2] == 'system/etc/file')
    local files = mountpoints({ prefix = 'system/etc', type = 'file' })
    assert(#files == 2 and files[1] == 'system/etc/file')
    local info = mountinfo('system/./etc/file')
    assert(info.path == 'system/etc/file')
    assert(info.partition == 'system' and info.type == 'file')
    assert(info.source == module_path(MODULE) .. '/system/etc/file')
    assert(not info.replace and not info.remove and not info.opaque)
    assert(mountinfo('system/etc/missing') == nil)
end
"#,
    )
    .unwrap();
    let mut modules = scan_modules(root.path());
    let hooks = Extensions::fixture(&scripts, root.path(), &modules, &[], &[]).unwrap();
    collect_module_files(&mut modules, &hooks).unwrap();
}

#[test]
fn file_metadata_and_path_tools_are_read_only_and_scoped() {
    let (root, module, scripts) = mountpoints_fixture();
    fs::create_dir_all(module.join("system/etc/dir")).unwrap();
    fs::write(module.join("system/etc/file"), "hello").unwrap();
    std::os::unix::fs::symlink("file", module.join("system/etc/link")).unwrap();
    fs::write(
        scripts.join("rules.lua"),
        r#"API = 2
MODULE = 'example'
assert(exists('system/etc/file'))
assert(is_file('system/etc/file') and not is_dir('system/etc/file'))
assert(is_dir('system/etc/dir'))
assert(is_symlink('system/etc/link') and file_type('system/etc/link') == 'symlink')
assert(file_type('system/etc/file') == 'file' and file_size('system/etc/file') == 5)
assert(file_type('system/etc/dir') == 'directory')
assert(not exists('system/etc/missing') and file_type('system/etc/missing') == nil)
assert(not pcall(exists, '../outside'))
assert(not pcall(exists, '/tmp'))
assert(path.normalize('a//./b/../c') == 'a/c')
assert(path.join('a', 'b', '..', 'c') == 'a/c')
assert(path.basename('/a/b/') == 'b' and path.dirname('a/b') == 'a')
assert(path.relative('a/b/c', 'a/d') == '../b/c')
function load() end
"#,
    )
    .unwrap();
    let mut modules = scan_modules(root.path());
    let hooks = Extensions::fixture(&scripts, root.path(), &modules, &[], &[]).unwrap();
    collect_module_files(&mut modules, &hooks).unwrap();
}

#[test]
fn lua_logging_tracks_the_calling_phase_and_preserves_print_arguments() {
    use log::{Level, LevelFilter, Log, Metadata, Record};

    thread_local! {
        static RECORDS: RefCell<Vec<(Level, String)>> = const { RefCell::new(Vec::new()) };
    }
    struct Capture;
    impl Log for Capture {
        fn enabled(&self, metadata: &Metadata) -> bool {
            metadata.target().ends_with("::extension::logging")
        }

        fn log(&self, record: &Record) {
            if self.enabled(record.metadata()) {
                RECORDS
                    .with_borrow_mut(|logs| logs.push((record.level(), record.args().to_string())));
            }
        }

        fn flush(&self) {}
    }
    log::set_logger(&Capture).unwrap();
    log::set_max_level(LevelFilter::Debug);
    let (root, _, scripts) = mountpoints_fixture();
    fs::write(
        scripts.join("hooks.lua"),
        r#"API = 1
local info, output = log.info, print
log.debug('init')
function before() info('start'); output() end
function after() info('done'); output('finished') end
"#,
    )
    .unwrap();
    fs::write(
        scripts.join("rules.lua"),
        r#"API = 2
MODULE = 'example'
log.warn('checking')
function load()
    log.error('diagnostic')
    print('模块', MODULE, 42, true, nil)
    block('system/etc/test')
end
"#,
    )
    .unwrap();
    let mut modules = scan_modules(root.path());
    let hooks = Extensions::fixture(&scripts, root.path(), &modules, &[], &[]).unwrap();
    hooks.bind_mounts(BindPhase::Before).unwrap();
    let plan = hooks.scan(&mut modules[0]).unwrap();
    assert!(plan.blocks(std::path::Path::new("system/etc/test")));
    hooks.bind_mounts(BindPhase::After).unwrap();

    let hooks = "[Lua script=hooks.lua api=1 module=-";
    let rules = "[Lua script=rules.lua api=2 module=example";
    assert_eq!(
        RECORDS.take(),
        [
            (Level::Debug, format!("{hooks} phase=loading] init")),
            (Level::Warn, format!("{rules} phase=loading] checking")),
            (Level::Info, format!("{hooks} phase=before] start")),
            (Level::Info, format!("{hooks} phase=before] ")),
            (Level::Error, format!("{rules} phase=load] diagnostic")),
            (
                Level::Info,
                format!("{rules} phase=load] 模块\texample\t42\ttrue\tnil")
            ),
            (Level::Info, format!("{hooks} phase=after] done")),
            (Level::Info, format!("{hooks} phase=after] finished")),
        ]
    );
}
#[test]
fn api2_mountpoints_lists_module_candidates_and_can_block_them() {
    let (root, module, scripts) = mountpoints_fixture();
    for path in [
        "system/etc/hidden",
        "system/etc/replaced",
        "system/vendor/etc",
        "my_product/etc",
        "unconfigured/etc",
    ] {
        fs::create_dir_all(module.join(path)).unwrap();
    }
    for path in [
        "system/etc/hosts",
        "system/etc/hidden/.remove",
        "system/etc/hidden/.replace",
        "system/etc/hidden/not-listed",
        "system/etc/replaced/.replace",
        "system/etc/replaced/content",
        "system/vendor/etc/vendor.conf",
        "my_product/etc/extra.conf",
        "unconfigured/etc/not-listed",
    ] {
        fs::write(module.join(path), "content").unwrap();
    }
    std::os::unix::fs::symlink("../etc", module.join("system/etc/link")).unwrap();
    std::os::unix::fs::symlink("missing", module.join("system/etc/dangling")).unwrap();
    fs::write(
        scripts.join("rules.lua"),
        r#"
API = 2
MODULE = 'example'
function load()
    local expected = {
        'my_product', 'my_product/etc', 'my_product/etc/extra.conf',
        'system', 'system/etc', 'system/etc/dangling', 'system/etc/hidden',
        'system/etc/hosts', 'system/etc/link', 'system/etc/replaced',
        'system/etc/replaced/content', 'system/vendor', 'system/vendor/etc',
        'system/vendor/etc/vendor.conf',
    }
    local points = mountpoints()
    assert(#points == #expected)
    for i, path in ipairs(points) do
        assert(path == expected[i], path)
        if path == 'system/etc/hosts' or path == 'my_product/etc/extra.conf' then
            block(path)
        end
    end
end
"#,
    )
    .unwrap();
    let mut modules = scan_modules(root.path());
    let hooks = Extensions::fixture(
        &scripts,
        root.path(),
        &modules,
        &[],
        &["my_product".into(), "my_product".into()],
    )
    .unwrap();
    let tree = collect_module_files(&mut modules, &hooks).unwrap().unwrap();
    assert!(
        !tree.children["system"].children["etc"]
            .children
            .contains_key("hosts")
    );
    assert!(
        !tree.children["my_product"].children["etc"]
            .children
            .contains_key("extra.conf")
    );
    let snapshot = serde_json::to_value(&modules).unwrap();
    assert_eq!(snapshot[0]["rules"]["paths"]["system/etc/hosts"], "block");
    assert_eq!(
        snapshot[0]["rules"]["paths"]["my_product/etc/extra.conf"],
        "block"
    );
}

#[test]
fn api2_mountpoints_snapshot_is_shared_and_tables_are_independent() {
    let (root, module, scripts) = mountpoints_fixture();
    fs::create_dir_all(module.join("system/etc")).unwrap();
    let source = module.join("system/etc/original");
    fs::write(&source, "content").unwrap();
    fs::write(
        scripts.join("10-first.lua"),
        r#"
API = 2
MODULE = 'example'
function load()
    local points = mountpoints()
    assert(#points == 3 and points[3] == 'system/etc/original')
    points[3] = 'changed'
    points[4] = 'added'
    block('system/etc/original')
    remove('system/etc/removed')
    replace('/missing', 'system/etc/new')
    change_source()
    local again = mountpoints()
    assert(#again == 3 and again[3] == 'system/etc/original')
end
"#,
    )
    .unwrap();
    fs::write(
        scripts.join("20-second.lua"),
        r#"
API = 2
MODULE = 'example'
function load()
    local points = mountpoints()
    assert(#points == 3 and points[3] == 'system/etc/original')
    saved_mountpoints = mountpoints
    skip()
    assert(mountpoints()[3] == 'system/etc/original')
end
"#,
    )
    .unwrap();
    let mut modules = scan_modules(root.path());
    let hooks = Extensions::fixture(&scripts, root.path(), &modules, &[], &[]).unwrap();
    let first = &hooks.module_scripts["example"][0];
    first
        .lua
        .globals()
        .set(
            "change_source",
            first
                .lua
                .create_function(move |_, ()| {
                    fs::remove_file(&source).map_err(mlua::Error::external)
                })
                .unwrap(),
        )
        .unwrap();
    assert!(
        collect_module_files(&mut modules, &hooks)
            .unwrap()
            .is_none()
    );
    for script in &hooks.module_scripts["example"] {
        assert!(
            script
                .lua
                .globals()
                .get::<mlua::Value>("mountpoints")
                .unwrap()
                .is_nil()
        );
    }
    let second = &hooks.module_scripts["example"][1];
    assert!(second.lua.load("saved_mountpoints()").exec().is_err());
    assert!(!modules[0].is_mountable());
    assert!(!module.join("skip_mount").exists());
}

#[test]
fn api2_mountpoints_handles_empty_and_extra_mount_only_modules() {
    let (root, module, scripts) = mountpoints_fixture();
    fs::create_dir_all(module.join("my_product/etc")).unwrap();
    fs::write(module.join("my_product/etc/content"), "content").unwrap();
    fs::write(
        scripts.join("rules.lua"),
        r#"
API = 2
MODULE = 'example'
function load()
    local points = mountpoints()
    if #points > 0 then
        assert(#points == 3)
        assert(points[1] == 'my_product')
        assert(points[2] == 'my_product/etc')
        assert(points[3] == 'my_product/etc/content')
        skip()
        return
    end
    replace('/missing', 'system/etc/added')
    assert(#mountpoints() == 0)
    skip()
end
"#,
    )
    .unwrap();
    for extra_mount in [vec![], vec!["my_product".into()]] {
        let mut modules = scan_modules(root.path());
        let hooks =
            Extensions::fixture(&scripts, root.path(), &modules, &[], &extra_mount).unwrap();
        assert!(
            collect_module_files(&mut modules, &hooks)
                .unwrap()
                .is_none()
        );
        assert!(!modules[0].is_mountable());
    }
}

#[test]
fn api2_mountpoints_errors_include_context_and_clean_up_scoped_functions() {
    let (root, _, scripts) = mountpoints_fixture();
    let path = scripts.join("rules.lua");
    fs::write(&path, "API = 2\nMODULE = 'example'\nfunction load() saved_mountpoints = mountpoints; mountpoints(nil) end").unwrap();
    let mut modules = scan_modules(root.path());
    let hooks = Extensions::fixture(&scripts, root.path(), &modules, &[], &[]).unwrap();
    let error = collect_module_files(&mut modules, &hooks).unwrap_err();
    let message = format!("{error:#}");
    assert!(message.contains(&path.display().to_string()), "{message}");
    assert!(message.contains("example"), "{message}");
    assert!(
        message.contains("mountpoints expects no arguments"),
        "{message}"
    );
    let script = &hooks.module_scripts["example"][0];
    assert!(
        script
            .lua
            .globals()
            .get::<mlua::Value>("mountpoints")
            .unwrap()
            .is_nil()
    );
    assert!(script.lua.load("saved_mountpoints()").exec().is_err());
}

#[test]
fn lua55_global_function_runs_as_a_mount_hook() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("global.lua"),
        "API = 1
global bind_mount
global function before() bind_mount('/source', '/target') end",
    )
    .unwrap();
    let extensions = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[]).unwrap();
    assert_eq!(
        extensions.bind_mounts(BindPhase::Before).unwrap(),
        [BindMount {
            source: "/source".into(),
            target: "/target".into(),
        }]
    );
}

#[test]
fn api2_skip_runs_before_module_content_scan() {
    let root = tempfile::tempdir().unwrap();
    let module = root.path().join("different-directory");
    fs::create_dir(&module).unwrap();
    fs::write(
        module.join("module.prop"),
        "id=example\nname=Example\nversion=1\nauthor=test\ndescription=test\n",
    )
    .unwrap();
    std::os::unix::fs::symlink("system", module.join("system")).unwrap();
    let scripts = root.path().join("lua");
    fs::create_dir(&scripts).unwrap();
    fs::write(scripts.join("10-skip.lua"), "API = 2\nMODULE = 'example'\nfunction load() remove('system/app/Gone'); skip(); skip() end").unwrap();
    fs::write(
        scripts.join("20-unreachable.lua"),
        "API = 2\nMODULE = 'example'\nfunction load() error('must not run') end",
    )
    .unwrap();
    let mut modules = scan_modules(root.path());
    let hooks = Extensions::fixture(&scripts, root.path(), &modules, &[], &[]).unwrap();
    assert!(
        collect_module_files(&mut modules, &hooks)
            .unwrap()
            .is_none()
    );
    assert!(!modules[0].is_mountable());
    assert!(!module.join("skip_mount").exists());
}

#[test]
fn directory_loads_all_scripts_in_order_with_independent_hooks() {
    let dir = tempfile::tempdir().unwrap();
    // Create in reverse order to distinguish filename order from discovery order.
    fs::write(
        dir.path().join("20-second.lua"),
        r#"
API = 1
        assert(private == nil)
        local ran = false
        function before() ran = true end
        function after()
            assert(ran)
            bind_mount('/second', '/system/second')
        end
    "#,
    )
    .unwrap();
    fs::write(
        dir.path().join("10-first.lua"),
        r#"
API = 1
        private = 'first only'
        local ran = false
        function before() ran = true end
        function after()
            assert(ran and private == 'first only')
            bind_mount('/first', '/system/first')
        end
    "#,
    )
    .unwrap();
    let extensions = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[]).unwrap();
    extensions.bind_mounts(BindPhase::Before).unwrap();
    assert_eq!(
        extensions.bind_mounts(BindPhase::After).unwrap(),
        vec![
            BindMount {
                source: "/first".into(),
                target: "/system/first".into()
            },
            BindMount {
                source: "/second".into(),
                target: "/system/second".into()
            },
        ]
    );
}

#[test]
fn directory_ignores_non_lua_nested_symlink_and_legacy_files() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("lua");
    fs::create_dir(&dir).unwrap();
    for path in [
        root.path().join("custom"),
        root.path().join("custom.lua"),
        dir.join("rules.txt"),
    ] {
        fs::write(path, "error('must not load')").unwrap();
    }
    fs::create_dir(dir.join("nested.lua")).unwrap();
    fs::write(
        dir.join("nested.lua/child.lua"),
        "error('must not recurse')",
    )
    .unwrap();
    std::os::unix::fs::symlink(root.path().join("custom.lua"), dir.join("alias.lua")).unwrap();
    fs::write(
        dir.join("hooks.lua"),
        "API = 1\nfunction after() bind_mount('/valid', '/target') end",
    )
    .unwrap();
    let extensions = Extensions::fixture(&dir, root.path(), &[], &[], &[]).unwrap();
    assert_eq!(
        extensions.bind_mounts(BindPhase::After).unwrap(),
        vec![BindMount {
            source: "/valid".into(),
            target: "/target".into()
        }]
    );
    assert!(
        Extensions::fixture(&root.path().join("custom.lua"), root.path(), &[], &[], &[]).is_err()
    );
}

#[test]
fn missing_directory_is_optional_but_invalid_scripts_report_path() {
    let dir = tempfile::tempdir().unwrap();
    let extensions =
        Extensions::fixture(&dir.path().join("missing"), dir.path(), &[], &[], &[]).unwrap();
    assert!(
        extensions
            .bind_mounts(BindPhase::Before)
            .unwrap()
            .is_empty()
    );
    assert!(extensions.bind_mounts(BindPhase::After).unwrap().is_empty());
    let path = dir.path().join("broken.lua");
    fs::write(&path, "API = 1\nfunction before(").unwrap();
    let error = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[])
        .err()
        .unwrap();
    assert!(format!("{error:#}").contains(&path.display().to_string()));
    fs::write(&path, "API = 1\nbefore = false").unwrap();
    assert!(Extensions::fixture(dir.path(), dir.path(), &[], &[], &[]).is_err());
}

#[test]
fn hook_errors_cancel_stage_and_identify_script() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("10-valid.lua"),
        "API = 1\nfunction after() bind_mount('/source', '/target') end",
    )
    .unwrap();
    let path = dir.path().join("20-failure.lua");
    for body in [
        "API = 1\nfunction after() bind_mount('/s', '/ok'); error('abort') end",
        "API = 1\nfunction after() bind_mount('/s', '/system/../bad') end",
        "API = 1\nfunction after() bind_mount('/s', 'relative') end",
        "API = 1\nfunction after() bind_mount('', '/target') end",
        "API = 1\nfunction after() bind_mount('/bad\\000path', '/target') end",
        "API = 1\nfunction after() bind_mount('', '') end",
        "API = 1\nfunction after() bind_mount('/bad\\000path', 'relative') end",
        "API = 1\nfunction after() bind_mount('/s', '/bad\\npath') end",
        "API = 1\nfunction after() bind_mount('/s', '/bad\\000path') end",
        "API = 1\nfunction after() ignore('/source') end",
    ] {
        fs::write(&path, body).unwrap();
        let extensions = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[]).unwrap();
        let error = extensions.bind_mounts(BindPhase::After).unwrap_err();
        assert!(
            format!("{error:#}").contains(&path.display().to_string()),
            "wrong failing script for {body:?}: {error:#}"
        );
    }
    fs::write(
        &path,
        "API = 1\nfunction before() block('system/etc/a') end",
    )
    .unwrap();
    let extensions = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[]).unwrap();
    let error = extensions.bind_mounts(BindPhase::Before).unwrap_err();
    assert!(format!("{error:#}").contains(&path.display().to_string()));
}

#[test]
fn hooks_cannot_access_process_or_file_apis() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("sandbox.lua"),
        r#"
API = 1
        function before()
            assert(os == nil and io == nil and package == nil and debug == nil)
            assert(dofile == nil and loadfile == nil and type(bind_mount) == "function")
        end
        function after() bind_mount('/safe', '/target') end
    "#,
    )
    .unwrap();
    let extensions = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[]).unwrap();
    extensions.bind_mounts(BindPhase::Before).unwrap();
    assert_eq!(
        extensions.bind_mounts(BindPhase::After).unwrap(),
        vec![BindMount {
            source: "/safe".into(),
            target: "/target".into()
        }]
    );
}

#[test]
fn headers_versions_constants_and_callbacks_are_checked() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("script.lua");
    for content in [
        "function after() end",
        "API = 3",
        "API = '1'",
        "API = 1 + 0",
        "-- API = 1\nfunction after() end",
        "API = 2\nfunction load() end",
        "API = 2\nMODULE = '../bad'\nfunction load() end",
        "API = 2\nMODULE = 'example'",
        "API = 2\nMODULE = 'example'\nload = false",
        "API = 2\nMODULE = 'example'\nfunction load(arg) end",
        "API = 2\nMODULE = 'example'\nfunction before() end\nfunction load() end",
        "API = 1\nfunction load() end",
        "API = 1\nfunction mountpoints() end",
        "API = 1\nlog.info()",
        "API = 1\nlog.warn(42)",
        "API = 1\nlog.error('a', 'b')",
        "API = 1\nAPI = 2",
        "API = 1\nMODULE = 'example'",
        "API = 1\nrawset(_G, 'API', 2)",
        "API = 1\nbind_mount('/a', '/b')",
        "API = 2\nMODULE = 'example'\nskip()\nfunction load() end",
        "API = 2\nMODULE = 'example'\nmountpoints()\nfunction load() end",
    ] {
        fs::write(&path, content).unwrap();
        let error = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[])
            .err()
            .unwrap_or_else(|| panic!("accepted invalid script: {content}"));
        assert!(format!("{error:#}").contains(&path.display().to_string()));
    }
    fs::write(
        &path,
        "--[=[\nAPI = 999\n]=]\nAPI = 1\n-- comment\nfunction before() assert(API == 1) end",
    )
    .unwrap();
    Extensions::fixture(dir.path(), dir.path(), &[], &[], &[])
        .unwrap()
        .bind_mounts(BindPhase::Before)
        .unwrap();
}

#[test]
fn api1_collects_separate_before_and_after_queues() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("hooks.lua"), "API = 1\nfunction before() bind_mount('/before', '/target') end\nfunction after() assert(bind == nil and skip == nil and type(modules) == 'function'); bind_mount('/after', '/target') end").unwrap();
    let extensions = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[]).unwrap();
    assert_eq!(
        extensions.bind_mounts(BindPhase::Before).unwrap()[0].source,
        "/before"
    );
    assert_eq!(
        extensions.bind_mounts(BindPhase::After).unwrap()[0].source,
        "/after"
    );
}

#[test]
fn api2_validates_path_arguments_and_only_runs_for_eligible_modules() {
    let root = tempfile::tempdir().unwrap();
    let module = root.path().join("example");
    fs::create_dir(&module).unwrap();
    fs::write(
        module.join("module.prop"),
        "id=example\nname=Example\nversion=1\nauthor=test\ndescription=test\n",
    )
    .unwrap();
    let scripts = root.path().join("lua");
    fs::create_dir(&scripts).unwrap();
    let path = scripts.join("rules.lua");
    for body in [
        "block('/system/a')",
        "remove('../system/a')",
        "block('')",
        "block('.')",
        "block('system/a/../../b')",
        "remove('other/a')",
        "remove('system/a\\000b')",
        "block(1)",
        "block('system/a', 'system/b')",
        "replace('relative', 'system/a')",
        "replace('/source', '/system/a')",
        "replace('/source', 'system/a', 'extra')",
        "skip(true)",
        "mountpoints(true)",
        "mountpoints(nil)",
        "mountpoints('system', 'etc')",
        "mountpoints('system', 'etc')",
        "mountpoints({ type = 'invalid' })",
        "mountpoints({ partition = 'system/etc' })",
        "mountpoints({ prefix = '../system' })",
        "mountinfo('other/a')",
        "mountinfo('../system/a')",
        "mountinfo(1)",
        "bind_mount('/source', '/system/a')",
        "API = 1",
        "MODULE = 'other'",
    ] {
        fs::write(
            &path,
            format!("API = 2\nMODULE = 'example'\nfunction load() {body} end"),
        )
        .unwrap();
        let mut modules = scan_modules(root.path());
        let extensions = Extensions::fixture(&scripts, root.path(), &modules, &[], &[]).unwrap();
        let error = collect_module_files(&mut modules, &extensions).unwrap_err();
        assert!(
            format!("{error:#}").contains(&path.display().to_string()),
            "{body}: {error:#}"
        );
    }
    fs::write(
        &path,
        "API = 2\nMODULE = 'example'\nfunction load() error('must not run') end",
    )
    .unwrap();
    for marker in ["disable", "remove", "skip_mount"] {
        fs::write(module.join(marker), "").unwrap();
        let mut modules = scan_modules(root.path());
        let extensions = Extensions::fixture(&scripts, root.path(), &modules, &[], &[]).unwrap();
        assert!(
            collect_module_files(&mut modules, &extensions)
                .unwrap()
                .is_none()
        );
        fs::remove_file(module.join(marker)).unwrap();
    }
    fs::write(
        &path,
        "API = 2\nMODULE = 'not_installed'\nfunction load() error('must not run') end",
    )
    .unwrap();
    let mut modules = scan_modules(root.path());
    let extensions = Extensions::fixture(&scripts, root.path(), &modules, &[], &[]).unwrap();
    assert!(
        collect_module_files(&mut modules, &extensions)
            .unwrap()
            .is_none()
    );
}

#[test]
fn domain_errors_remain_typed_with_script_context() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("bad.lua"), "API = 3").unwrap();
    let error = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[])
        .err()
        .unwrap();
    match error {
        Error::LuaScript { source, .. } => assert!(matches!(*source, Error::LuaApi { .. })),
        error => panic!("missing typed script context: {error}"),
    }
    fs::write(
        dir.path().join("bad.lua"),
        "API = 1\nfunction before() bind_mount('../escape', '/target') end",
    )
    .unwrap();
    let extensions = Extensions::fixture(dir.path(), dir.path(), &[], &[], &[]).unwrap();
    let error = extensions.bind_mounts(BindPhase::Before).unwrap_err();
    let Error::LuaScript { source, .. } = error else {
        panic!("missing script context: {error}");
    };
    let Error::Mlua(error) = *source else {
        panic!("missing callback error: {source}");
    };
    assert!(
        matches!(error.downcast_ref::<Error>(), Some(Error::RulePath { path, .. }) if path == "../escape")
    );
}

#[test]
fn skip_cancels_all_module_rules_and_does_not_persist_between_boots() {
    let root = tempfile::tempdir().unwrap();
    for id in ["example", "other"] {
        let module = root.path().join(id);
        fs::create_dir_all(module.join("my_product/etc")).unwrap();
        fs::write(module.join("my_product/etc/content"), id).unwrap();
        fs::write(
            module.join("module.prop"),
            format!("id={id}\nname={id}\nversion=1\nauthor=test\ndescription=test\n"),
        )
        .unwrap();
    }
    let scripts = root.path().join("lua");
    fs::create_dir(&scripts).unwrap();
    fs::write(scripts.join("10-rules.lua"), "API = 2\nMODULE = 'example'\nfunction load() replace('/missing-source', 'my_product/etc/content'); remove('my_product/etc/content'); block('my_product/etc/blocked') end").unwrap();
    fs::write(scripts.join("20-skip.lua"), "API = 2\nMODULE = 'example'\nfunction load() skip(); replace('/another-missing', 'my_product/ignored'); remove('my_product/etc/content') end").unwrap();
    let mut modules = scan_modules(root.path());
    let extra = vec!["my_product".into()];
    let hooks = Extensions::fixture(&scripts, root.path(), &modules, &[], &extra).unwrap();
    let tree = collect_module_files(&mut modules, &hooks).unwrap().unwrap();
    assert!(!modules[0].is_mountable());
    assert!(modules[1].is_mountable());
    let content = &tree.children["my_product"].children["etc"].children["content"];
    assert_eq!(
        content.module_path,
        Some(root.path().join("other/my_product/etc/content"))
    );
    let snapshot = serde_json::to_value(&modules).unwrap();
    assert_eq!(snapshot[0]["rules"]["paths"], serde_json::json!({}));
    assert_eq!(snapshot[0]["mode"], "ignore");
    assert!(!root.path().join("example/skip_mount").exists());
    fs::write(
        scripts.join("10-rules.lua"),
        "API = 2\nMODULE = 'example'\nfunction load() end",
    )
    .unwrap();
    fs::write(
        scripts.join("20-skip.lua"),
        "API = 2\nMODULE = 'example'\nfunction load() end",
    )
    .unwrap();
    let mut modules = scan_modules(root.path());
    let hooks = Extensions::fixture(&scripts, root.path(), &modules, &[], &extra).unwrap();
    collect_module_files(&mut modules, &hooks).unwrap();
    assert!(modules[0].is_mountable());
}
