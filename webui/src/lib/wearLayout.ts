/*
 * Copyright (C) 2027 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

// Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license.

// BakaSU reports where the WebView runs, including remote sessions from a phone.
export function isRunningInWearOS(): boolean {
  try {
    return window.ksu?.isRunningInWearOS?.() === true;
  } catch {
    return false;
  }
}
