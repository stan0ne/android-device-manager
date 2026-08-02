<div align="center">

# Android Device Manager Professional

**Manage your Android device right from your desktop.**

Connect over USB or Wi-Fi, browse installed apps, transfer files, inspect device info and usage, and debloat — all in a clean desktop interface.

Built with **[Tauri](https://tauri.app/) + [React](https://react.dev/)**.

</div>

---

## ✨ Features

- **Wireless & USB connection** — activate ADB over Wi-Fi (`adb connect` / `adb pair`) or plug in over USB. The connect dialog auto-opens when no device is attached, and connection state is watched automatically (a device dropping reflects across every screen within seconds).
- **Device dashboard** — connection status, storage, memory, battery, root status, and bootloader details at a glance.
- **App manager** — list, search, sort, enable/disable, force-stop, clear cache / data, and uninstall apps (with batch actions and a live progress queue).
- **File manager** — browse the device file system, upload, download, create folders, and delete items (with root-aware storage roots).
- **Device info (real-time)** — detailed model, Android version (API level), IMEI, usage (live CPU/RAM every 5s), and per-device capabilities.
- **Debloat-oriented resolution** — label resolution, safe cache clearing, and IMEI reading adapt to the Android version and root status of the device.
- **Multiple devices** — when several ADB entries (e.g. the same phone over USB + Wi-Fi) are present, the selector picks the active device; duplicate same-physical-device entries are counted as one.
- **Light & dark themes** — polished, modern UI with tooltips and notification support.

## 🖥️ Tech Stack

| Layer | Technology |
|-------|-----------|
| Frontend | React 19, TypeScript, Zustand, Tailwind CSS, lucide-react |
| Shell | Tauri 2 (Rust) + Vite |
| Backend | Rust — ADB command runner, device capability detection, batch queues |
| Mobile target support | Android 7 (API 24) and up |

## 📁 Project structure

```
src/                  React + TypeScript frontend
  components/         UI and feature components
  pages/              Dashboard, App Manager, File Manager, Device Info
  stores/             Zustand state stores (adb, apps, files, device-info, ...)
src-tauri/            Rust backend (Tauri)
  src/adb/            ADB client, parsers, capabilities
  src/files/          File transfer & listing
  tests/fixtures/     Parser test fixtures
```

## 🚀 Getting started

### Prerequisites

- [Node.js](https://nodejs.org/) + [pnpm](https://pnpm.io/)
- [Rust](https://rustup.rs/) toolchain
- [Tauri 2 CLI dependencies](https://v2.tauri.app/start/prerequisites/)
- [`adb`](https://developer.android.com/tools/adb) available on your system (or set a custom path in **Settings**)

### Development

```bash
# install frontend dependencies
pnpm install

# run the desktop app in dev mode
pnpm tauri dev
```

> **Note:** If `adb` is not on your `PATH`, open **Settings → Custom ADB path** and point to an `adb` executable manually (e.g. `C:\platform-tools\adb.exe` or `/usr/local/android-platform-tools/adb`).

### Build

```bash
pnpm build          # typescript + vite
pnpm tauri build    # produce installable bundles
```

### Tests

```bash
# rust unit tests (parsers, dedup, connection logic)
cd src-tauri && cargo test
```

## 🎨 Screenshots

![Dashboard](assets/screenshot.png)

## 📄 License

MIT