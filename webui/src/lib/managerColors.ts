/*
 * Copyright (C) 2027 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

// Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license.

export function loadOptionalManagerColors(): void {
  if (document.head.querySelector('link[data-manager-colors="true"]')) return;

  const link = document.createElement("link");
  link.rel = "stylesheet";
  link.href = "https://mui.kernelsu.org/internal/colors.css";
  link.dataset.managerColors = "true";
  link.addEventListener("error", () => link.remove(), { once: true });
  document.head.append(link);
}
