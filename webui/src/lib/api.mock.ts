/*
 * Copyright (C) 2026 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

import type { AppAPI, AppConfig } from "./types";
import { DEFAULT_CONFIG } from "./constants";

const MOCK_DELAY = 600;

const delay = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

let savedConfig: AppConfig = {
  ...DEFAULT_CONFIG,
  partitions: ["product", "system_ext", "vendor"],
};

export const MockAPI: AppAPI = {
  loadConfig: async () => {
    await delay(MOCK_DELAY);
    console.log("[MockAPI] loadConfig");

    return structuredClone(savedConfig);
  },

  saveConfig: async (config: AppConfig) => {
    await delay(MOCK_DELAY);
    savedConfig = JSON.parse(JSON.stringify(config));
    console.log("[MockAPI] saveConfig:", config);
  },

  scanModules: async () => {
    await delay(MOCK_DELAY);
    console.log("[MockAPI] scanModules");

    return [
      {
        id: "youtube-revanced",
        name: "YouTube ReVanced",
        version: "18.20.39",
        author: "ReVanced Team",
        description: "YouTube ReVanced Module",
        is_mounted: true,
        paths: { "system/app/YouTube": "replace" },
      },
      {
        id: "pixelfy-gphotos",
        name: "Pixelfy GPhotos",
        version: "2.1",
        author: "PixelProps",
        description: "Unlimited Google Photos backup for Pixel devices.",
        is_mounted: true,
      },
      {
        id: "sound-enhancer",
        name: "Sound Enhancer",
        version: "1.0",
        author: "AudioMod",
        description: "Improves system audio quality. Currently disabled.",
        is_mounted: false,
      },
    ];
  },

  getSystemInfo: async () => {
    await delay(MOCK_DELAY);

    return {
      kernel: "5.10.101-android12-9-00001-g532145",
      selinux: "Enforcing",
    };
  },

  getDeviceStatus: async () => {
    await delay(MOCK_DELAY);

    return {
      model: "Pixel 8 Pro (Mock)",
      android: "15",
    };
  },

  getVersion: async () => {
    await delay(MOCK_DELAY);

    return "1.2.0-mock";
  },

  reboot: async () => {
    console.log("[MockAPI] Reboot requested");

    alert("Reboot requested (Mock)");
  },

  openLink: async (url: string) => {
    console.log("[MockAPI] Open link:", url);
    window.open(url, "_blank");
  },
};
