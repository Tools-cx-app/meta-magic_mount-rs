// Copyright (C) 2026 meta-magic_mount-rs developers
// SPDX-License-Identifier: GPL-v3

mod zip_ext;

use std::{
    fs,
    io::{BufReader, Read},
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use fs_extra::{dir, file};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::{CompressionMethod, write::SimpleFileOptions};

use crate::zip_ext::zip_create_from_directory_with_options;

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
}

#[derive(Deserialize)]
struct CargoConfig {
    package: Package,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateJson {
    version: String,
    version_code: usize,
    zip_url: String,
    changelog: String,
}

#[derive(Parser)]
#[command(version, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, ValueEnum, PartialEq, PartialOrd, Copy, Clone)]
enum Targets {
    Arm64,
    Armv7,
    X86_64,
    Riscv64,
    Universal,
}

#[derive(Subcommand)]
enum Commands {
    /// Check the build of mmrs
    Check {
        /// Print detailed output (default: false)
        #[clap(short, long, default_value = "false")]
        verbose: bool,
    },

    /// Build mmrs
    Build {
        /// Build target (default: arm64)
        #[clap(short, long, default_value = "arm64")]
        target: Targets,
        /// Print detailed output (default: false)
        #[clap(short, long, default_value = "false")]
        verbose: bool,
    },

    /// Clean build artifacts
    Clean,

    /// Format source code
    Format {
        /// Print detailed output (default: false)
        #[clap(short, long, default_value = "false")]
        verbose: bool,
    },

    /// Run the Clippy linter
    Lint {
        /// Automatically fix lint issues (default: false)
        #[clap(short, long, default_value = "false")]
        fix: bool,
    },

    /// Update versionCode/url in update/update.json
    Update,
}

impl Targets {
    fn to_str(self) -> &'static str {
        match self {
            Self::Arm64 => "arm64",
            Self::Armv7 => "armv7",
            Self::X86_64 => "x86_64",
            Self::Riscv64 => "riscv64",
            Self::Universal => "universal",
        }
    }
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Commands::Check { verbose } => check(verbose),
        Commands::Build { verbose, target } => build_package(verbose, target),
        Commands::Clean => clean(),
        Commands::Format { verbose } => format(verbose),
        Commands::Lint { fix } => lint(fix),
        Commands::Update => update(),
    }
}

fn cal_version_code(version: &str) -> Result<usize> {
    let manjor = version
        .split('.')
        .next()
        .ok_or_else(|| anyhow::anyhow!("Invalid version format"))?;
    let manjor: usize = manjor.parse()?;
    let minor = version
        .split('.')
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("Invalid version format"))?;
    let minor: usize = minor.parse()?;
    let patch = version
        .split('.')
        .nth(2)
        .ok_or_else(|| anyhow::anyhow!("Invalid version format"))?;
    let patch: usize = patch.parse()?;

    // Version code rule: Major * 100000 + Minor * 1000 + Patch
    Ok(manjor * 100000 + minor * 1000 + patch)
}

fn cal_git_code() -> Result<i32> {
    Ok(String::from_utf8(
        Command::new("git")
            .args(["rev-list", "--count", "HEAD"])
            .output()?
            .stdout,
    )?
    .trim()
    .parse::<i32>()?)
}

fn update() -> Result<()> {
    let toml = fs::read_to_string("Cargo.toml")?;
    let config: CargoConfig = toml::from_str(&toml)?;
    let version = config.package.version;
    let commit_count = cal_git_code()?;

    let json = UpdateJson {
        version_code: cal_version_code(&version)?,
        zip_url: format!(
            "https://github.com/Tools-cx-app/meta-magic_mount-rs/releases/download/v{version}/magic_mount_rs-{version}-{commit_count}-universal.zip"
        ),
        version,
        changelog: String::from(
            "https://github.com/Tools-cx-app/meta-magic_mount-rs/raw/master/update/changelog.md",
        ),
    };

    let raw_json = serde_json::to_string_pretty(&json)?;

    fs::write("update/update.json", raw_json)?;

    Ok(())
}

fn check(verbose: bool) -> Result<()> {
    let mut cargo = cargo_ndk(Targets::Universal);
    cargo.args(["check", "-Z", "build-std", "-Z", "trim-paths"]);
    cargo.env("RUSTFLAGS", "-C default-linker-libraries");

    if verbose {
        cargo.arg("--verbose");
    }

    cargo.spawn()?.wait()?;

    Ok(())
}

fn clean() -> Result<()> {
    let temp_dir = temp_dir();
    let _ = fs::remove_dir_all(&temp_dir);

    Command::new("cargo").arg("clean").spawn()?.wait()?;

    Ok(())
}

fn lint(fix: bool) -> Result<()> {
    let command_builder = |fix: bool| {
        let mut command = cargo_ndk(Targets::Universal);
        command.arg("clippy");
        if fix {
            command.args(["--fix", "--allow-dirty", "--allow-staged", "--all"]);
        }
        command
    };

    command_builder(fix).spawn()?.wait()?;
    command_builder(fix).arg("--release").spawn()?.wait()?;

    Ok(())
}

fn format(verbose: bool) -> Result<()> {
    let mut command = Command::new("cargo");
    command.args(["fmt", "--all"]);
    if verbose {
        command.arg("--verbose");
    }
    command.spawn()?.wait()?;

    Ok(())
}

fn build_package(verbose: bool, target: Targets) -> Result<()> {
    let temp_dir = temp_dir();
    let bin_path = temp_dir.join("bin");
    let toml = fs::read_to_string("Cargo.toml")?;
    let data: CargoConfig = toml::from_str(&toml)?;

    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&bin_path)?;
    build(verbose, target, data.package.name)?;
    copy_binaries(target, &bin_path)?;
    write_checksums(&temp_dir)?;

    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(9));
    zip_create_from_directory_with_options(
        &Path::new("output").join(format!(
            "magic_mount_rs-{}-{}-{}.zip",
            data.package.version,
            cal_git_code()?,
            target.to_str()
        )),
        &temp_dir,
        |_| options,
    )?;

    Ok(())
}

fn copy_binaries(target: Targets, bin_dir: &Path) -> Result<()> {
    let options = file::CopyOptions::new().overwrite(true);
    for (arch, abi, triple) in [
        (Targets::Arm64, "arm64-v8a", "aarch64-linux-android"),
        (Targets::Armv7, "armeabi-v7a", "armv7-linux-androideabi"),
        (Targets::X86_64, "x86_64", "x86_64-linux-android"),
        (Targets::Riscv64, "riscv64", "riscv64-linux-android"),
    ] {
        if target != Targets::Universal && target != arch {
            continue;
        }
        let source = Path::new("target")
            .join(triple)
            .join("release/magic_mount_rs");
        let destination = bin_dir.join(abi);
        fs::create_dir_all(&destination)?;
        file::copy(source, destination.join("magic_mount_rs"), &options)?;
    }
    Ok(())
}

fn write_checksums(directory: &Path) -> Result<()> {
    let mut pending = vec![directory.to_owned()];
    let mut buffer = [0; 8192];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(current)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }

            let mut hasher = Sha256::new();
            let mut reader = BufReader::new(fs::File::open(&path)?);
            loop {
                let bytes_read = reader.read(&mut buffer)?;
                if bytes_read == 0 {
                    break;
                }
                hasher.update(&buffer[..bytes_read]);
            }
            let checksum: String = hasher
                .finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            fs::write(path.with_added_extension("sha256"), checksum)?;
        }
    }
    Ok(())
}

fn build(verbose: bool, target: Targets, name: String) -> Result<()> {
    let temp_dir = temp_dir();

    unsafe {
        std::env::set_var("MODULE_ID", name);
    }
    build_webui()?;
    unsafe {
        std::env::remove_var("MODULE_ID");
    }

    if target != Targets::Riscv64 {
        let mut cargo = cargo_ndk(target);
        let args = vec![
            "build",
            "-Z",
            "build-std-features=optimize_for_size",
            "-Z",
            "trim-paths",
            "-r",
        ];

        if verbose {
            cargo.arg("--verbose");
        }

        cargo.args(args);

        cargo.spawn()?.wait()?;
    }

    if target == Targets::Riscv64 || target == Targets::Universal {
        let ndk = std::env::var("ANDROID_NDK_HOME")?;
        let target = "riscv64-linux-android";
        let llvm_path = format!("{ndk}/toolchains/llvm/prebuilt/linux-x86_64");
        let llvm_bin = format!("{llvm_path}/bin");
        let clang_path = format!("{llvm_bin}/{target}35-clang");
        let utriple = target.replace('-', "_");
        let uutriple = utriple.to_ascii_uppercase();
        let mut cargo = Command::new("cargo");

        cargo.args([
            "+nightly",
            "build",
            "--release",
            "--target",
            target,
            "-Z",
            "build-std=std,panic_abort",
        ]);
        cargo.envs([
            ("RUSTFLAGS", "-C default-linker-libraries"),
            (&format!("CC_{utriple}"), &clang_path),
            (&format!("CXX_{utriple}"), &format!("{clang_path}++")),
            (&format!("AR_{utriple}"), &format!("{llvm_bin}/llvm-ar")),
            (&format!("CARGO_TARGET_{uutriple}_LINKER"), &clang_path),
            (
                &format!("BINDGEN_EXTRA_CLANG_ARGS_{utriple}"),
                &format!(
                    "--sysroot={llvm_path}/sysroot -I{llvm_path}/sysroot/usr/include/{target}"
                ),
            ),
        ]);

        if verbose {
            cargo.arg("--verbose");
        }

        cargo.spawn()?.wait()?;
    }

    let module_dir = module_dir();
    dir::copy(
        &module_dir,
        &temp_dir,
        &dir::CopyOptions::new().overwrite(true).content_only(true),
    )?;

    let gitignore = temp_dir.join(".gitignore");
    if gitignore.exists() {
        fs::remove_file(gitignore)?;
    }

    Ok(())
}

fn module_dir() -> PathBuf {
    Path::new("module").to_path_buf()
}

fn temp_dir() -> PathBuf {
    Path::new("output").join(".temp")
}

fn cargo_ndk(target: Targets) -> Command {
    let mut command = Command::new("cargo");
    command
        .args([
            "+nightly",
            "ndk",
            "--platform",
            if matches!(target, Targets::Arm64 | Targets::X86_64) {
                "30"
            } else {
                "26"
            },
        ])
        .env("RUSTFLAGS", "-C default-linker-libraries");
    match target {
        Targets::Arm64 => {
            command.args(["-t", "arm64-v8a"]);
        }
        Targets::Armv7 => {
            command.args(["-t", "armeabi-v7a"]);
        }
        Targets::X86_64 => {
            command.args(["-t", "x86_64"]);
        }
        Targets::Riscv64 => unreachable!(),
        Targets::Universal => {
            command.args(["-t", "arm64-v8a", "-t", "x86_64", "-t", "armeabi-v7a"]);
        }
    }
    command
}

fn build_webui() -> Result<()> {
    let pnpm_name = if cfg!(windows) { "pnpm.cmd" } else { "pnpm" };
    let mut command = Command::new(pnpm_name);
    command.current_dir("webui");
    command.args(["run", "build"]);
    command.spawn()?.wait()?;

    Ok(())
}
