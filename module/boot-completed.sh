#!/system/bin/sh
# Copyright (C) 2026 meta-magic_mount-rs developers
# SPDX-License-Identifier: GPL-v3

# A successful boot resets the count, not a latched bootloop protection flag.
rm -f /data/adb/magic_mount/.booting
