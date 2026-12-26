/*
 * Copyright (C) 2026 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

interface Window {
  ksu?: { isRunningInWearOS?: () => boolean };
  wearWebUi?: {
    getWearOSEnvironmentInfo?: () => string | null;
    setScaleForWebViewEnable?: (enabled: boolean) => void;
    resetRotaryTarget?: () => void;
  };
}
