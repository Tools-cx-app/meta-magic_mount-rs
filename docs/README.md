<div align="center">

<img src="./mmrs.svg" width="160" height="210" alt="Magic Mount Metamodule">

# **Magic Mount Metamodule**

### 为 KernelSU / APatch 提供 Systemless 挂载

[![English][readme-en-badge]](README_en.md)
[![Русский][readme-ru-badge]](README_ru.md)
[![Stars][stars-badge]][repo-url]
[![CI Build][ci-badge]][ci-url]
[![Release][release-badge]][release-url]
[![Downloads][download-badge]][release-url]
[![Telegram][telegram-badge]][telegram-url]

</div>

[readme-en-badge]: https://img.shields.io/badge/README-English-blue?style=for-the-badge&logo=readme
[readme-ru-badge]: https://img.shields.io/badge/README-Русский-blue?style=for-the-badge&logo=readme
[stars-badge]: https://img.shields.io/github/stars/Tools-cx-app/meta-magic_mount-rs?style=for-the-badge&logo=github
[repo-url]: https://github.com/Tools-cx-app/meta-magic_mount-rs
[ci-badge]: https://img.shields.io/github/actions/workflow/status/Tools-cx-app/meta-magic_mount-rs/ci.yml?style=for-the-badge&label=CI%20Build&logo=githubactions
[ci-url]: https://github.com/Tools-cx-app/meta-magic_mount-rs/actions/workflows/ci.yml
[release-badge]: https://img.shields.io/github/v/release/Tools-cx-app/meta-magic_mount-rs?style=for-the-badge&logo=rust
[release-url]: https://github.com/Tools-cx-app/meta-magic_mount-rs/releases/latest
[download-badge]: https://img.shields.io/github/downloads/Tools-cx-app/meta-magic_mount-rs/total?style=for-the-badge
[telegram-badge]: https://img.shields.io/badge/Telegram-Group-blue?style=for-the-badge&logo=telegram
[telegram-url]: https://t.me/mmrs_ci

## **简介**

Magic Mount Metamodule（mmrs）是使用 Rust 实现的 Magic Mount 元模块。它将已启用模块中的文件合并到系统挂载视图，通过 tmpfs 和 bind mount 提供 Systemless 修改，不直接改写系统分区。

- **模块挂载**：合并模块的 `system/` 内容，并根据设备布局处理 `vendor`、`system_ext`、`product` 和 `odm`。
- **自定义分区**：使用 `partitions` 扩展传统目录布局，使用 `extra_mount` 挂载模块顶层的分区目录。
- **目录规则**：通过 `.replace` 替换目录，通过 `.remove` 隐藏目录。
- **Lua 扩展**：在 Magic Mount 前后排队执行 bind mount，或为指定模块设置跳过、排除、替换和隐藏规则。
- **WebUI**：手机上提供 MiuiX 与 MD3 两种主题。BakaSU 在手表本机打开 WebUI 时会自动进入 Wear 界面，左右滑动切换状态、配置、模块和关于。手机远程管理手表或管理器不支持检测时，仍显示手机界面。两种界面共用一个安装包。

## **安装与使用**

1. 在支持元模块的 KernelSU / APatch 环境中，从 [Releases][release-url] 下载对应架构的 ZIP，或选择 `universal` 包。
2. 在 Root 管理器中安装 ZIP，重启设备。
3. 打开模块 WebUI，在配置页调整选项，保存后重启生效。

安装器支持 `arm64`、`arm`、`x64` 和 `riscv64` 架构标识，不支持 Magisk。实际挂载需要 Android Root 环境。

配置保存在 `/data/adb/magic_mount/config.toml`。更新安装会保留已有配置；卸载元模块会删除整个 `/data/adb/magic_mount/`，包括配置和 Lua 脚本。

### **启动循环保护**

如果连续 3 次启动都进入了挂载阶段，但未执行 `boot-completed.sh`，mmrs 会从第 4 次启动起暂停挂载。充电模式和同一次启动中的重复调用不计数，正常启动完成后计数清零。

保护触发后，mmrs 会跳过所有自动挂载（包括 Lua 绑定挂载），不会禁用其他模块。排查并处理有问题的模块或脚本后，以 Root 权限删除 `/data/adb/magic_mount/disable` 并重启，即可恢复挂载。

## **自定义配置**

推荐通过 WebUI 配置页修改，也可以直接编辑 TOML 文件。MiuiX、MD3 和 Wear 均支持添加和删除 `partitions`、`extra_mount` 条目；分区是否满足文件系统条件由后端检查。

### **配置示例**

```toml
mountsource = "KSU"
umount = false
partitions = []
extra_mount = []
```

这是 KernelSU 的默认安装配置。APatch 首次安装时使用 `mountsource = "APatch"`，其余字段相同。

### **参数说明**

| 参数          | 类型       | 默认值               | 说明                                                                       |
| ------------- | ---------- | -------------------- | -------------------------------------------------------------------------- |
| `mountsource` | 字符串     | `"KSU"` / `"APatch"` | 挂载来源标识；首次安装时按 Root 平台选择。                                 |
| `umount`      | 布尔值     | `false`              | 向 KernelSU 注册需要尝试卸载的挂载路径，依赖对应内核接口；不代表立即卸载。 |
| `partitions`  | 字符串数组 | `[]`                 | 额外处理 `<模块>/system/<分区>/`，将内容挂载到已存在的 `/<分区>/`。        |
| `extra_mount` | 字符串数组 | `[]`                 | 读取 `<模块>/<分区>/`，将内容合并挂载到已存在的 `/<分区>/`。               |

`vendor`、`system_ext`、`product`、`odm` 已有内置处理逻辑，不需要重复填写到 `partitions`。其中前三者要求对应 `/system/<分区>` 为符号链接，`odm` 不要求。

`tmpfsdir` 已不是配置项，当前实现使用 `/debug_ramdisk` 作为临时 tmpfs 挂载点。`moduledir` 与 `disable_umount` 是命令行 JSON 接口中的字段，不是 TOML 配置项。

### **`partitions` 与 `extra_mount`**

例如，传统布局的模块将文件放在 `system/mi_ext/`，而额外挂载目录放在顶层 `my_product/`：

```text
example_module/
├── module.prop
├── system/
│   ├── etc/example.conf          → /system/etc/example.conf
│   └── mi_ext/etc/example.xml    → /mi_ext/etc/example.xml
└── my_product/
    └── etc/example.xml           → /my_product/etc/example.xml
```

对应配置为：

```toml
mountsource = "KSU"
umount = false
partitions = ["mi_ext"]
extra_mount = ["my_product"]
```

`extra_mount` 条目需要满足以下条件：

- 仅填写单级名称，不是路径；不能为空、`.`、`..` 或 `system`，不能包含 `/` 或 NUL。
- 根目录下的目标（如 `/my_product`）必须是已存在的目录。
- `/system/<名称>` 必须完全没有目录项，包括悬空符号链接。

重复名称只处理一次；无效或不满足条件的条目会记录日志并跳过。仅包含顶层 `extra_mount` 内容、没有 `system/` 的模块也可以挂载。

## **模块与目录规则**

### **模块标记**

模块根目录中的 `disable`、`remove`、`skip_mount` 会阻止该模块的挂载内容扫描，也不会为它执行 Lua API 2 的 `load()`。安装脚本 `metainstall.sh` 中 `BLOCKLIST` 列出的模块也会跳过挂载。

普通挂载冲突按 `module.prop` 中的模块 ID 升序处理，同一路径优先保留先合并的贡献；匹配规则不依赖模块目录名。

### **目录标记**

在模块对应目录中创建空标记文件，重启生效：

| 标记       | 效果                                                     | 示例                      |
| ---------- | -------------------------------------------------------- | ------------------------- |
| `.replace` | 用模块目录内容替换目标目录，不保留系统原目录内容。       | `system/app/Foo/.replace` |
| `.remove`  | 在挂载视图中隐藏整个目标目录及其内容，不删除磁盘原文件。 | `system/app/Foo/.remove`  |

同目录下 `.remove` 优先于 `.replace`，该目录中的模块内容不会挂载。标记文件本身不会挂载，`extra_mount` 下的目录也支持这些标记。目录上的 `trusted.overlay.opaque=y` 扩展属性也表示替换。

`.remove` 仅适用于目录节点；隐藏普通文件或符号链接请使用 Lua `remove()`。模块根目录的 `remove`（无点号）表示移除模块，与目录中的 `.remove` 含义不同。

## **Lua 扩展**

### **脚本位置与声明**

将 Lua 5.5 脚本放入 `/data/adb/magic_mount/lua/`，重启生效。只加载该目录直接子级的普通 `.lua` 文件，按文件名升序执行，不加载符号链接或子目录。目录不存在时不加载脚本，每个脚本使用独立的 Lua VM。

文件头必须声明 `API = 1` 或 `API = 2`；API 2 随后声明 `MODULE = "模块 ID"`。每个字面量声明独占一行，允许前导空白、Lua 注释，以及字符串的单双引号。运行时 `API`、`MODULE` 只读。

### **API 1：挂载前后钩子**

可选的无参数 `before()`、`after()` 回调内提供 `bind_mount(source, target)`：

```lua
API = 1

function before()
    bind_mount("/data/local/tmp/before.conf", "/system/etc/before.conf")
end

function after()
    bind_mount("/data/local/tmp/hosts", "/system/etc/hosts")
end
```

请先准备好示例中的源文件。源不存在时会记录日志并跳过对应 bind。目标必须是绝对路径；路径不能为空、包含控制字符或 `..` 分量。bind 挂载为只读；目标不存在时，从最近存在的非根祖先创建临时镜像，不允许为此镜像整个根目录。

执行顺序为：

1. 按文件名调用全部 `before()`，收集 bind 队列。
2. 执行模块规则，准备挂载树并写入启动快照。
3. 准备 tmpfs，执行 before bind，再执行 Magic Mount。
4. Magic Mount 成功后，按文件名调用全部 `after()`；所有回调成功后才执行 after bind。

模块文件绑定或只读重挂载失败时，Magic Mount 返回错误，不执行 `after()`。已完成的其他挂载不会自动回滚。

before bind 的目标可能被后续 Magic Mount 覆盖。脚本加载、before、模块规则或挂载树准备错误会在挂载前终止。after 回调错误会取消该阶段的 bind 队列，不回滚已经完成的 Magic Mount；实际 bind 执行中途失败也不保证回滚整批操作。

### **API 2：指定模块的规则**

`MODULE` 匹配 `module.prop` 中的 ID。扫描该模块挂载内容前，调用必需的无参数 Lua 函数 `load()`；同一模块的脚本按文件名执行。未安装或被模块标记、`BLOCKLIST` 排除的模块不执行 `load()`。

```lua
API = 2
MODULE = "example_module"

function load()
    block("system/etc/unwanted.conf")
    replace("/data/local/tmp/hosts", "system/etc/hosts")
    remove("system/app/Example")
end
```

以下函数仅在 `load()` 回调内可用：

| 函数                      | 行为                                                                                                                             |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `mountpoints([filter])`   | 返回当前模块应用 Lua 规则前的挂载候选相对路径数组，按路径排序并去重。可用字符串前缀或过滤表筛选，可直接遍历后传给 `block` 等函数。 |
| `skip()`                  | 跳过整个模块的挂载扫描与挂载，清空其全部规则，忽略后续规则，并停止同模块后续脚本。无参数、可重复调用，不创建 `skip_mount` 文件。 |
| `block(path)`             | 仅排除当前模块在该文件或目录路径的贡献，保留系统原内容和其他模块贡献。                                                           |
| `replace(source, target)` | 用绝对路径的普通文件或目录替换模块相对目标；目录整体替换。同一目标最后一次声明生效，源不能是符号链接或特殊设备。                 |
| `remove(path)`            | 在最终挂载视图中隐藏文件、符号链接或目录，包括其他模块的同路径贡献，不删除磁盘原内容；不能移除分区根目录。                       |

路径以模块根目录为基准，必须从 `system` 或有效的 `extra_mount` 分区开始。例如 `my_product/etc/example.xml`；传统分区仍写作 `system/mi_ext/etc/example.xml`。拒绝绝对目标、空路径、控制字符及 `..` 分量。没有 `system/` 的模块也可以通过规则贡献挂载。

`mountpoints()` 递归列出当前模块 `system/` 和有效 `extra_mount` 下的候选内容，包括分区根目录、子目录、普通文件和符号链接；不遍历符号链接指向的内容。不包含模块元数据、未配置的顶层目录或 `.replace`、`.remove` 标记文件。被 `.remove` 标记的目录保留目录自身路径，但不列出其子内容；`.replace` 和 `trusted.overlay.opaque=y` 目录仍列出子内容。

首次调用时才扫描并缓存快照，同一模块的后续调用和其他脚本共用该快照，但每次返回独立的 Lua table。`block`、`remove`、`replace`、`skip` 不改变快照，规则新增的目标也不会加入其中。没有候选内容时返回空数组；扫描失败会终止回调并报告脚本、模块及错误原因。不调用 `mountpoints()` 就直接 `skip()`，仍可在扫描挂载内容前跳过模块。候选路径尚未经过 Lua 规则处理或模块间合并，因此不保证最终挂载。

`mountpoints(filter)` 支持字符串前缀或过滤表。字符串等价于 `{ prefix = filter }`；过滤表可使用 `prefix`、`partition` 和 `type`，其中 `type` 为 `file`、`directory`、`symlink` 或 `whiteout`。例如 `mountpoints({ prefix = "system/etc", type = "file" })`。

`mountinfo(path)` 返回候选节点信息表，包含 `path`、`partition`、`type`、`source`、`replace`、`remove` 和 `opaque`；路径不存在时返回 `nil`。它只查询当前模块的原始候选快照，不包含规则新增目标。

首次调用时才扫描并缓存快照，同一模块的后续调用和其他脚本共用该快照，但每次返回独立的 Lua table。

例如，根据候选路径排除内容或跳过整个模块：

```lua
API = 2
MODULE = "example_module"

function load()
    for _, path in ipairs(mountpoints()) do
        if path == "system/app/Unwanted" then
            block(path)
        elseif path == "system/etc/conflict.conf" then
            skip()
            return
        end
    end
end
```

`skip()` 优先于全部规则；其他规则优先级为 `remove > block > replace`，父级 `block` / `remove` 覆盖后代。`block`、`replace` 在当前模块合并前应用，`remove` 在最终树应用。`replace` 不改变不同模块之间普通冲突的先到优先策略。

如果需要跳过整个模块，可将 `load()` 改为：

```lua
function load()
    skip()
    return
end
```

`skip()` 不会主动结束当前 Lua 回调，用 `return` 提前退出。它仅影响本次启动，模块仍保留在查询列表中，状态为未挂载。

### **环境查询（API 1 和 API 2）**

脚本顶层和回调均可查询本次启动的环境。各脚本共用挂载前的扫描结果，每次查询返回独立的表，修改它不会改变配置、挂载计划或其他脚本。查询不提供文件、进程或属性写入权限。

| 函数 | 返回值 |
| --- | --- |
| `sdk()`、`arch()`、`kernel()` | Android SDK 整数、当前程序架构（如 `aarch64`）、内核发行版本。SDK 或内核版本不可用时返回 `nil`。 |
| `framework()`、`version()` | Root 框架（`KernelSU`、`APatch` 或未知时 `nil`）和 Magic Mount 版本字符串。框架不由 `mountsource` 推断。 |
| `getprop(key)` | 允许读取的 Android 属性字符串，缺失或不在允许列表时为 `nil`。首次读取后缓存，包括缺失结果。 |
| `modules()`、`installed(id)`、`enabled(id)` | 按 ID 升序排列的已安装模块 ID 数组、是否已安装、是否已启用。未安装时两个判断均为 `false`。 |
| `module_info(id)`、`module_path(id)` | 按 `module.prop` ID 查询模块信息表和实际目录，未安装时返回 `nil`。 |
| `current_module()` | API 2 的 `module_info(MODULE)`；API 1 返回 `nil`。 |
| `partitions()`、`extra_mounts()`、`has_partition(name)` | `system` 和可从 `system/` 重定位的传统分区数组、有效的顶层额外分区数组、名称是否属于任一数组。传统分区的规则路径仍从 `system/` 开始。 |
| `mountsource()`、`config()` | 挂载来源字符串和原始配置表（`mountsource`、`partitions`、`extra_mount`、`umount`），包含未通过分区检查的配置项。 |

`getprop` 仅允许 `ro.build.version.sdk`、`ro.build.version.release`、`ro.build.version.security_patch`、`ro.product.brand`、`ro.product.manufacturer`、`ro.product.model`、`ro.product.device`、`ro.product.cpu.abi`、`ro.product.cpu.abilist` 和 `ro.hardware`。

模块信息包含 `id`、`name`、`version`、`author`、`description`、`source_path` 及布尔字段 `disabled`、`remove`、`skip_mount`、`blocklisted`、`enabled`、`mountable`。`enabled` 表示未禁用且未标记删除；`mountable` 还要求没有 `skip_mount` 且不在黑名单中。它表示允许扫描，不保证最终挂载，也不会随 Lua `skip()` 改变。

```lua
API = 2
MODULE = "example"

function load()
    local other = module_info("other_module")
    if other and other.mountable then
        block("system/etc/shared.conf")
    end
end
```

### **文件元数据与路径工具**

API 1 和 API 2 均提供只读文件查询：`exists(path)`、`is_file(path)`、`is_dir(path)`、`is_symlink(path)`、`file_type(path)`、`file_size(path)` 和 `file_mode(path)`。API 2 的相对路径以当前模块目录为基准，API 1 的相对路径以 `moduledir` 为基准；绝对路径必须位于 `moduledir` 下。文件查询使用符号链接元数据，不跟随最终符号链接；中间路径不能穿越符号链接。不存在的文件返回 `false` 或 `nil`，越界及非法路径会报错。

全局 `path` 表提供纯字符串操作：`path.join(...)`、`path.normalize(path)`、`path.basename(path)`、`path.dirname(path)` 和 `path.relative(path, base)`。这些函数不访问文件系统；`normalize()` 会处理 `.` 和 `..`，规则函数仍继续拒绝 `..` 路径。

### **脚本日志**

API 1 和 API 2 均可在脚本顶层及回调内调用 `log.debug(message)`、`log.info(message)`、`log.warn(message)` 和 `log.error(message)`。每次传入一个字符串；`log.error()` 只记录错误，不中断脚本。`print(...)` 将参数转换为字符串，以制表符分隔，按 Info 级别记录，不再写入标准输出。

使用 `adb logcat -s MagicMount:D` 查看日志。每条 Lua 日志包含脚本文件名、API 版本、模块 ID（API 1 为 `-`）和执行阶段（`loading` 表示脚本顶层，回调为 `before`、`load` 或 `after`）。例如，`log.info("ready")` 可输出 `[Lua script=rules.lua api=2 module=example phase=load] ready`。
### **运行环境与迁移**

全局变量 `moduledir` 指向模块根目录 `/data/adb/modules`，不是当前脚本对应模块的目录。Lua 提供基础库以及 `table`、`string`、`math`、`utf8`，不提供 `os`、`io`、`package`、`debug`、文件加载器、`rawset` 和 `setmetatable`。本地脚本没有执行时间或内存配额。

旧版脚本请将 `bind` 改为 API 1 的 `bind_mount`，将 `modules[id].skip` 改为 API 2 的 `skip()`。旧 `custom/custom.lua` 不再读取。WebUI 不提供 Lua 脚本编辑器。

## **命令行接口**

安装后的入口为 `/data/adb/modules/magic_mount_rs/meta-mm`。在 Android Root Shell 中调用，例如：

```sh
/data/adb/modules/magic_mount_rs/meta-mm show-config
/data/adb/modules/magic_mount_rs/meta-mm modules
/data/adb/modules/magic_mount_rs/meta-mm version
```

| 命令                        | 说明                                                                             |
| --------------------------- | -------------------------------------------------------------------------------- |
| `show-config`               | 以 JSON 输出配置，以及兼容字段。                                                 |
| `save-config --payload HEX` | 保存以 UTF-8 JSON 编码后再转十六进制的配置，支持部分字段更新。                   |
| `gen-config`                | 用程序默认值覆盖配置：`KSU`、`false`、两个空数组；不会按平台选择 APatch 默认值。 |
| `modules`                   | 扫描当前模块身份，按 ID 合并启动快照中的挂载状态、模式和规则，输出 JSON。        |
| `version`                   | 以 JSON 输出版本。                                                               |
| `emulated-soft-reboot`      | 模拟软重启时逐层卸载同一路径的挂载，保留卸载失败的记录以便重试。                 |
| 无子命令                    | 执行完整挂载流程，由元模块启动脚本调用。                                         |

`show-config` 的 `moduledir` 固定为 `/data/adb/modules`，`disable_umount` 是 `umount` 的反值；保存时同时提供两者则以 `umount` 为准。这些命令会先初始化运行环境并读取配置，`modules` 还需要有效的 `/data/adb/magic_mount/scan.ret`。

## **编译与开发**

### **环境准备**

- Rust nightly，以及 `rust-src`、`rustc-codegen-cranelift-preview`、`rustfmt` 和 `clippy` 组件。
- Android NDK r29 与 `cargo-ndk`。
- Node.js >= 24，pnpm 版本使用 [webui/package.json](../webui/package.json) 中的 `packageManager` 固定值。

以下示例使用 Linux；RISC-V 构建路径目前固定使用 NDK 的 `linux-x86_64` 工具链目录。

```sh
git clone https://github.com/Tools-cx-app/meta-magic_mount-rs.git
cd meta-magic_mount-rs

rustup toolchain install nightly --component rust-src --component rustc-codegen-cranelift-preview --component rustfmt --component clippy
rustup target add --toolchain nightly aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk

export ANDROID_NDK_HOME=/path/to/android-ndk-r29
export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"

cd webui
pnpm install --frozen-lockfile
cd ..

cargo xtask build -t arm64
```

### **构建目标与产物**

| `-t` 参数       | 包含架构      | 当前构建 API                      |
| --------------- | ------------- | --------------------------------- |
| `arm64`（默认） | `arm64-v8a`   | 30                                |
| `armv7`         | `armeabi-v7a` | 26                                |
| `x86-64`        | `x86_64`      | 30                                |
| `riscv64`       | `riscv64`     | 35                                |
| `universal`     | 上述全部架构  | ARM / x86 使用 26，RISC-V 使用 35 |

构建命令会先编译 WebUI，再编译二进制并打包。产物位于 `output/magic_mount_rs-<版本>-<Git 提交数>-<架构>.zip`，其中 x86 包名使用 `x86_64`。查看任务帮助使用 `cargo xtask -- --help`。

### **检查命令**

在仓库根目录运行：

```sh
cargo test
cargo fmt --all -- --check
cargo ndk --platform 26 -t arm64-v8a -t armeabi-v7a clippy -- -D warnings
```

在 `webui/` 中运行：

```sh
pnpm run lint
pnpm run typecheck
pnpm run build
```

使用 Chromium 测试手表界面时，可先运行 `pnpm exec playwright install chromium`，或将 `CHROME_PATH` 设为本机 Chrome 的可执行文件路径，再运行 `pnpm run test:wear`。测试使用模拟数据。

仅调试前端可用 `pnpm run dev`，开发模式使用模拟 API。独立前端构建默认将模块 ID 设为 `test`，安装包应通过 `cargo xtask build` 构建，以注入正确 ID。

Cargo 构建会生成 `module/module.prop`，前端构建直接写入 `module/webroot/`；这些文件及 `module/bin/`、`output/`、`target/` 都是生成产物，不应手工编辑或提交。主机测试不能验证实际 tmpfs、bind 或 move mount，挂载行为需要在 Android Root 设备上验证。

## **常见问题**

### **保存配置后为什么没有立即生效？**

挂载在启动阶段执行。修改配置、目录标记或 Lua 脚本后，需要重启设备。

### **`extra_mount` 保存成功却没有挂载？**

确认内容位于模块顶层，目标目录已存在，且 `/system/<名称>` 不存在任何目录项；再检查模块的排除标记。无效或不满足条件的条目会跳过，可在 Android 日志中查看原因：

```sh
logcat -d -s MagicMount
```

### **WebUI 的模块状态能证明每个文件都挂载成功吗？**

不能。`modules` 和 WebUI 查询不会执行 Lua，而是将当前模块身份与 `/data/adb/magic_mount/scan.ret` 按 ID 合并。快照在实际挂载前写入，描述启动计划；刚安装的模块在新快照中出现前显示为未挂载。快照缺失或损坏时，查询会失败。

提交问题时，请附上设备与 Root 平台信息、版本、相关配置、模块布局、Lua 脚本及 `MagicMount` 日志。

## **致谢**

- [5ec1cff/KernelSU](https://github.com/5ec1cff/KernelSU/blob/52f1f575ce2bd0ca46ebf644fd00a838af9f344e/userspace/ksud/src/magic_mount.rs)：Magic Mount 原始实现。
- [YuzakiKokuban](https://github.com/YuzakiKokuban)：WebUI 改进。
- [maxsteeel/NoMount](https://github.com/maxsteeel/nomount/blob/master/module/common.sh)：启动循环检测与保护机制参考。
- [KernelSU2/ksu_props](https://github.com/KernelSU2/ksu_props)：为 Lua 的 `getprop()` 和 `sdk()` 提供 Android 系统属性读取支持。
- [shadow3aaa/fas-rs](https://github.com/shadow3aaa/fas-rs)：配置与 Lua 扩展的模块结构参考，以及本文档的排版参考。

## **许可证**

本项目使用 [GNU GPL v3](../LICENSE) 许可证。

## **Star History**

<a href="https://star-history.dera.page/#Tools-cx-app/meta-magic_mount-rs">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://star-history.dera.page/svg?repos=Tools-cx-app/meta-magic_mount-rs&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://star-history.dera.page/svg?repos=Tools-cx-app/meta-magic_mount-rs" />
    <img alt="Star History Chart" src="https://star-history.dera.page/svg?repos=Tools-cx-app/meta-magic_mount-rs" />
  </picture>
</a>
