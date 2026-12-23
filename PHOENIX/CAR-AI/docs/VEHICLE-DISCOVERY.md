# Vehicle Discovery — Changan X5 Plus

## Goal

Identify the exact Android head unit and its available, documented capabilities before designing an adapter. "Changan X5 Plus" alone is not enough: model year, market, trim, head-unit vendor, Android build, and installed software can differ.

## Information to record

- Vehicle model year and market.
- Trim/version (do not publish VIN or registration details).
- Head-unit manufacturer/model as shown in system settings.
- Android release and SDK level.
- CPU architecture and core information.
- Total/available RAM and storage.
- Installed navigation and voice-assistant app names and package IDs.
- Whether the steering-wheel voice key opens the factory assistant.
- Which features are already supported by the factory interface.

## Read-only ADB inventory

Use only a device and account you are authorized to inspect. Enable debugging only for the inventory session and disable it afterwards. These commands read system information; they do not issue vehicle-control commands.

```sh
adb devices
adb shell getprop ro.product.manufacturer
adb shell getprop ro.product.model
adb shell getprop ro.build.version.release
adb shell getprop ro.build.version.sdk
adb shell getprop ro.product.cpu.abi
adb shell cat /proc/meminfo
adb shell cat /proc/cpuinfo
adb shell pm list packages -3
```

For a focused list of likely assistant/navigation packages:

```sh
adb shell pm list packages | grep -iE 'voice|speech|assistant|navigation|navi|map'
```

Do not publish full device dumps without reviewing them for serial numbers, account names, location traces, or other identifiers.

## APK preservation

Before any authorized software investigation, preserve the original app package and record its package name, version, signer, and source. Do not uninstall, disable, replace, patch, or modify the factory assistant. Keep the steering-wheel voice key and original fallback behavior intact.

## Interface discovery policy

Prefer, in order:
1. Manufacturer documentation and supported developer interfaces.
2. Written confirmation from the vehicle/head-unit supplier.
3. Public Android APIs that do not bypass system protections.
4. Read-only observation of app metadata for compatibility research.

Do not guess broadcast actions or attempt privileged calls. A string found in an APK is not proof that an external app is authorized to invoke it. Do not bypass signature permissions, SELinux, system-app restrictions, or factory safety interlocks.

## Evidence table

| Capability | Evidence source | Status |
|---|---|---|
| Offline speech recognition | On-device test on target head unit | unknown |
| Factory voice key integration | Manufacturer documentation + safe test | unknown |
| Navigation destination handoff | Installed map app documentation + test | unknown |
| Climate read/control | OEM-supported interface | unknown |
| Window/sunroof read/control | OEM-supported interface and interlocks | unknown |
| Media volume/playback | Public Android API or OEM documentation | unknown |
| Camera display | Factory camera app/interface | unknown |
| Vehicle status | Documented read-only vehicle data source | unknown |

No item should be marked verified until its evidence is attached to the project.
