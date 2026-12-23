#!/usr/bin/env bash
set -euo pipefail

if ! command -v adb >/dev/null 2>&1; then
  echo "ADB is not installed or not on PATH." >&2
  exit 1
fi

if ! adb get-state >/dev/null 2>&1; then
  echo "No authorized Android device found. Check USB debugging and the device prompt." >&2
  exit 1
fi

OUT="${1:-phoenix-car-device-info.txt}"
{
  echo "PHOENIX CAR AI — READ-ONLY DEVICE INVENTORY"
  echo "Collected: $(date -Is)"
  echo
  echo "== Manufacturer / model =="
  adb shell getprop ro.product.manufacturer
  adb shell getprop ro.product.model
  echo
  echo "== Android build =="
  adb shell getprop ro.build.version.release
  adb shell getprop ro.build.version.sdk
  adb shell getprop ro.build.display.id
  echo
  echo "== CPU ABI =="
  adb shell getprop ro.product.cpu.abi
  echo
  echo "== Memory =="
  adb shell cat /proc/meminfo
  echo
  echo "== CPU summary =="
  adb shell cat /proc/cpuinfo
  echo
  echo "== Third-party package IDs =="
  adb shell pm list packages -3
  echo
  echo "== Likely voice / map package IDs =="
  adb shell pm list packages | grep -iE 'voice|speech|assistant|navigation|navi|map' || true
} > "$OUT"

echo "Saved read-only inventory to: $OUT"
echo "Review and redact serial numbers, account names, and personal data before sharing."
