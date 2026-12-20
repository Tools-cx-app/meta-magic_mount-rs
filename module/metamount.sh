#!/system/bin/sh
# Copyright (C) 2026 meta-magic_mount-rs developers
# SPDX-License-Identifier: GPL-v3

MODDIR="${0%/*}"

BINARY="$MODDIR/meta-mm"
DATA=/data/adb/magic_mount
MARKER="$DATA/.booting"
BOOTLOOP_MAX=3

is_charging_boot() {
  if grep -Eq '(^| )androidboot\.(mode=charger|boot_?reason=[^ ]*charger)' /proc/cmdline 2>/dev/null; then
    return 0
  fi
  for prop in ro.bootmode ro.boot.mode sys.boot.reason; do
    case "$(getprop "$prop" 2>/dev/null)" in
      *charger*) return 0 ;;
    esac
  done
  return 1
}

bootloop_check() {
  [ -f "$DATA/disable" ] && return 0
  is_charging_boot && return 0
  [ "$(getprop sys.boot_completed 2>/dev/null)" = 1 ] && return 0

  current=$(cat /proc/sys/kernel/random/boot_id 2>/dev/null)
  if [ -z "$current" ]; then
    current=$(awk '$1 == "btime" { print $2; exit }' /proc/stat)
    [ -n "$current" ] || return 1
  fi

  # Count only previous boots that did not reach boot-completed.sh.
  count=0
  if [ -s "$MARKER" ]; then
    {
      IFS= read -r previous
      IFS= read -r count
    } < "$MARKER"
    [ "$previous" = "$current" ] && return 0
    case "$count" in
      [0-9]) ;;
      *) count=1 ;;
    esac
    count=$((count + 1))
    if [ "$count" -ge "$BOOTLOOP_MAX" ]; then
      printf 'bootloop\n' > "$DATA/disable" || return 1
      rm -f "$MARKER"
      return 0
    fi
    log -t MagicMount -p w "Incomplete boot ($count/$BOOTLOOP_MAX)"
  fi

  printf '%s\n%s\n' "$current" "$count" > "$MARKER.$$" && mv -f "$MARKER.$$" "$MARKER"
}

if ! bootloop_check; then
  log -t MagicMount -p e "Cannot track boot state; skipping mounts"
  exit 1
fi

if [ -f "$DATA/disable" ]; then
  # Do not report or detach mounts from a previous boot.
  printf '[]\n' > "$DATA/scan.ret"
  rm -f "$DATA/umount.list"
  message="Bootloop protection: mounts disabled. Remove $DATA/disable after fixing the cause and reboot."
  log -t MagicMount -p e "$message"
  daemon=ksud
  [ -n "$APATCH" ] && daemon=apd
  module_id=$(sed -n 's/^id=//p' "$MODDIR/module.prop")
  KSU_MODULE="$module_id" AP_MODULE="$module_id" "$daemon" module config set override.description "$message" --temp
  exit 0
fi

if [ ! -f "$BINARY" ]; then
  log "ERROR: Binary not found: $BINARY"
  exit 1
fi

"$BINARY"

EXIT_CODE=$?

if [ "$EXIT_CODE" = 0 ]; then
  /data/adb/ksud kernel notify-module-mounted
fi

exit $EXIT_CODE
