/*
 * Copyright (C) 2027 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

import type { AppAPI, AppConfig, Module } from "./types";
import { MockAPI } from "./api.mock";
import { DEFAULT_CONFIG, PATHS } from "./constants";

interface KsuExecResult {
  errno: number;
  stdout: string;
  stderr: string;
}

type KsuExec = (cmd: string) => Promise<KsuExecResult>;

let ksuExec: KsuExec | null = null;

try {
  const ksu = await import("kernelsu").catch(() => null);
  ksuExec = ksu ? ksu.exec : null;
} catch {}

const shouldUseMock = import.meta.env.DEV || !ksuExec;

const shellEscapeDoubleQuoted = (value: string): string =>
  value.replace(/(["\\$`])/g, "\\$1");

function stringToHex(str: string): string {
  const bytes = new TextEncoder().encode(str);
  let hex = "";

  for (const byte of bytes) {
    hex += byte.toString(16).padStart(2, "0");
  }

  return hex;
}

function normalizeConfigPayload(payload: Record<string, unknown>): AppConfig {
  const disableUmount =
    typeof payload.disable_umount === "boolean"
      ? payload.disable_umount
      : undefined;

  return {
    ...DEFAULT_CONFIG,
    mountsource:
      typeof payload.mountsource === "string"
        ? payload.mountsource
        : DEFAULT_CONFIG.mountsource,
    partitions: Array.isArray(payload.partitions)
      ? payload.partitions.filter((value): value is string => !!value)
      : [],
    extra_mount: Array.isArray(payload.extra_mount)
      ? payload.extra_mount.filter(
          (value): value is string =>
            typeof value === "string" && value.length > 0,
        )
      : [],
    umount:
      typeof payload.umount === "boolean"
        ? payload.umount
        : disableUmount === undefined
          ? DEFAULT_CONFIG.umount
          : !disableUmount,
  };
}

const createStandardConfigPayload = (config: AppConfig) => ({
  mountsource: config.mountsource,
  partitions: config.partitions,
  extra_mount: config.extra_mount,
  disable_umount: !config.umount,
});

function normalizeModule(module: Record<string, unknown>): Module {
  const rules = module.rules;
  const paths =
    rules && typeof rules === "object" && "paths" in rules
      ? rules.paths
      : undefined;
  const skipMount =
    typeof module.skipMount === "boolean"
      ? module.skipMount
      : typeof module.skip === "boolean"
        ? module.skip
        : false;

  return {
    id: String(module.id ?? ""),
    name: String(module.name ?? module.id ?? "Unknown"),
    version: String(module.version ?? ""),
    author: String(module.author ?? "Unknown"),
    description: String(module.description ?? ""),
    paths:
      paths && typeof paths === "object" && !Array.isArray(paths)
        ? Object.fromEntries(
            Object.entries(paths).filter(
              ([, mode]) => typeof mode === "string",
            ),
          )
        : {},
    is_mounted:
      typeof module.is_mounted === "boolean" ? module.is_mounted : !skipMount,
  };
}

const RealAPI: AppAPI = {
  loadConfig: async () => {
    const { errno, stdout, stderr } = await ksuExec!(
      `${PATHS.BINARY} show-config`,
    );

    if (errno === 0 && stdout.trim()) {
      return normalizeConfigPayload(JSON.parse(stdout));
    }

    throw new Error(stderr || "show-config failed");
  },

  saveConfig: async (config: AppConfig) => {
    const payload = stringToHex(
      JSON.stringify(createStandardConfigPayload(config)),
    );
    const { errno, stderr } = await ksuExec!(
      `${PATHS.BINARY} save-config --payload ${payload}`,
    );

    if (errno !== 0) {
      throw new Error(stderr || "save-config failed");
    }
  },

  scanModules: async () => {
    const { errno, stdout, stderr } = await ksuExec!(`${PATHS.BINARY} modules`);

    if (errno === 0 && stdout) {
      return JSON.parse(stdout).map((module: Record<string, unknown>) =>
        normalizeModule(module),
      );
    }

    throw new Error(stderr || "modules failed");
  },

  getSystemInfo: async () => {
    try {
      const cmd = `
        echo "KERNEL:$(uname -r)"
        echo "SELINUX:$(getenforce)"
      `;
      const { errno, stdout } = await ksuExec!(cmd);
      const info = {
        kernel: "-",
        selinux: "-",
      };

      if (errno === 0 && stdout) {
        for (const line of stdout.split("\n")) {
          if (line.startsWith("KERNEL:")) {
            info.kernel = line.slice(7).trim();
          } else if (line.startsWith("SELINUX:")) {
            info.selinux = line.slice(8).trim();
          }
        }
      }

      return info;
    } catch {
      return { kernel: "-", selinux: "-" };
    }
  },

  getDeviceStatus: async () => {
    const cmd = `
      getprop ro.product.model
      getprop ro.build.version.release
      getprop ro.build.version.sdk
    `;
    const { stdout } = await ksuExec!(cmd);
    const lines = stdout ? stdout.split("\n") : [];

    return {
      model: lines[0]?.trim() || "Unknown",
      android: lines[1]?.trim(),
    };
  },

  getVersion: async () => {
    const cmd = `${PATHS.BINARY} version`;

    try {
      const { errno, stdout } = await ksuExec!(cmd);

      if (errno === 0 && stdout) {
        try {
          const res = JSON.parse(stdout);
          return res.version ?? "0.0.0";
        } catch {
          return stdout.trim() || "0.0.0";
        }
      }
    } catch {}

    return "Unknown";
  },

  openLink: async (url: string) => {
    const safeUrl = shellEscapeDoubleQuoted(url);
    const cmd = `am start -a android.intent.action.VIEW -d "${safeUrl}"`;

    await ksuExec!(cmd);
  },

  reboot: async () => {
    const cmd_normal = "svc power reboot || reboot"; // late_load: false
    const cmd_jailbreak = "ksud soft-reboot"; // late_load: true

    const { stdout } = await ksuExec!('ksud debug info | grep "late_load: "');
    if (stdout.slice(11).trim() === "true") {
      ksuExec!(cmd_jailbreak);
    } else {
      ksuExec!(cmd_normal);
    }
  },
};

export const API: AppAPI = shouldUseMock ? MockAPI : RealAPI;
