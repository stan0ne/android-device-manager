# Android Device Manager Professional — Implementation Plan

> ⚠️ **ARŞİVLENDİ (eski plan).** Bu doküman, projenin başlangıçtaki *uygulama planıydı*; **tüm milestone'lar (1–6) çoktan uygulandı ve test edildi** (bkz. `CHANGELOG.md`). Aktif geliştirme bağlamı için `PROJE_BAGLAM.md` ve `ANDROID_VERSION_UYUMLULUK_RAPORU.md`'yi kullanın. Aşağıdaki checklist'ler (Bölüm 5) uygulama öncesi taslaktır — kod güncel durumu yansıtmaz.

> Status: **DRAFT — awaiting approval.** No application code has been written yet.
> This plan covers the full project, but per instructions only **Milestone 5 (Application Manager)** will be implemented in the first approved pass.

---

## 1. Milestone Overview

The SPEC defines four feature modules (Dashboard, Device Information, Application Manager, File Manager). The project also requires foundational scaffolding (Tauri shell, ADB core) before any module can function. Milestones are sequenced so each builds on the previous:

| # | Milestone | Scope | Depends on |
|---|-----------|-------|------------|
| 1 | **Project Scaffolding** | Tauri v2 + React + TS + Vite + Tailwind + shadcn/ui + Zustand; app shell, sidebar nav, theme (dark/light), empty states | — |
| 2 | **ADB Core Backend** | ADB auto-detect + custom path, device connect/reconnect, connection state, unauthorized/offline handling | 1 |
| 3 | **Dashboard** | Connection status, device identity, storage/RAM/battery summaries, empty state | 2 |
| 4 | **Device Information** | Categorized device info (general/android/cpu/battery/security) | 2 |
| 5 | **Application Manager** | Package listing, filtering, search, sort, detail panel, enable/disable/force-stop/clear-cache/uninstall/reinstall, progress & notifications | 2 |
| 6 | **File Manager** | Browse/upload/download/delete/create, breadcrumb, root-aware access | 2 |

Milestone 5 = **Application Manager** is the target of the first implementation pass.

---

## 2. Proposed Folder Structure

```
android-app-wiz/
├── package.json
├── vite.config.ts
├── tailwind.config.js
├── tsconfig.json
├── index.html
├── src/                         # Frontend (React + TS)
│   ├── components/
│   │   ├── layout/              # Sidebar, Topbar, AppShell
│   │   ├── ui/                  # shadcn/ui primitives (button, input, table, dialog, toast…)
│   │   └── apps/                # AppManager-specific components (see §5)
│   ├── pages/
│   │   ├── Dashboard.tsx
│   │   ├── DeviceInfo.tsx
│   │   └── AppManager.tsx
│   ├── services/                # Tauri invoke wrappers (typed)
│   │   ├── adb.ts
│   │   ├── device.ts
│   │   └── apps.ts
│   ├── store/                   # Zustand stores
│   │   ├── themeStore.ts
│   │   ├── deviceStore.ts
│   │   └── appsStore.ts
│   ├── hooks/                   # useTauriEvent, useAsync, etc.
│   ├── types/                   # shared TS types mirrored from Rust
│   │   ├── device.ts
│   │   └── apps.ts
│   ├── utils/                   # formatting (bytes, dates), error mapping
│   ├── lib/                     # shadcn cn(), tailwind setup
│   └── main.tsx
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── build.rs
│   └── src/
│       ├── main.rs              # registers modules + commands
│       ├── error.rs             # structured AppError, user-friendly messages
│       ├── adb/                 # ADB core
│       │   ├── mod.rs
│       │   ├── discovery.rs     # locate adb binary
│       │   ├── runner.rs        # spawn adb, parse output, timeouts
│       │   └── device.rs        # connection state, reconnect
│       ├── apps/                # Milestone 5 backend
│       │   ├── mod.rs
│       │   ├── types.rs         # AppInfo, AppType, AppState, filters, sort
│       │   ├── parser.rs        # parse `pm` / `dumpsys` output safely
│       │   ├── icon.rs          # APK icon extraction (base64)
│       │   └── commands.rs      # Tauri command handlers
│       ├── device/              # Dashboard + Device Info (M3/M4) — stubbed for now
│       └── files/               # M6 — stubbed for now
```

---

## 3. Architecture Decisions

1. **All business logic in Rust.** React only renders. Tauri `invoke` calls cross the boundary; stores hold UI state.
2. **Typed contract between Rust and TS.** Rust `#[derive(Serialize/Deserialize)]` structs are mirrored as TS interfaces in `src/types`. Single source of truth for the wire format.
3. **Async everywhere.** Every ADB command runs via `tokio::process::Command` with a timeout. Long ops (list all packages, icon extraction) stream progress via Tauri events (`emit`) rather than blocking the command future, so the UI never freezes.
4. **Structured errors.** A single `AppError` enum maps internal failures → localized, user-friendly strings. Raw ADB text is never surfaced to the UI (SPEC §General Rules).
5. **Resilient parsing.** ADB/dumpsys output is treated as untrusted text; every parser returns `Option`/`Result` and never panics on malformed lines (SPEC §Error Handling).
6. **Progress & notifications via events.** Backend emits `apps://progress` and `apps://notify` events; frontend shows an overlay + toast system. Commands return the final result when done.
7. **Caching.** Package list cached in the Rust module after first load; actions (disable/uninstall/etc.) patch the cache optimistically and reconcile on success.
8. **No extra runtime deps.** shadcn/ui is copied-in components (no heavy UI lib). Icon extraction uses existing Rust crates (`zip`, `base64`) rather than shelling out to `aapt` (cross-platform, no extra binary).

---

## 4. Milestone 5 — Application Manager (Detailed)

### Backend (Rust)

- `apps/types.rs`
  - `AppInfo { package_name, app_name, version_name, version_code, apk_path, apk_size_bytes, app_type: AppType, enabled: bool, installed_at: Option<u64>, icon: Option<String /*base64*/> }`
  - `AppType { System, User }`
  - `AppFilter { app_type: Option<AppType>, enabled: Option<bool>, query: String }`
  - `AppSort { field: Name|Package|InstallTime, dir: Asc|Desc }`
- `apps/commands.rs` (Tauri commands, all `async`)
  - `list_packages(filter, sort) -> Vec<AppInfo>` — uses `pm list packages -f` (+ `-s`/`-3`, `-e`/`-d`), then batches `dumpsys package` for metadata; emits progress.
  - `get_package_detail(package) -> AppInfo` — full detail for side panel incl. icon.
  - `set_app_enabled(package, enabled)` — `pm enable`/`pm disable-user`.
  - `force_stop_app(package)` — `am force-stop`.
  - `clear_app_cache(package)` — `pm clear` (cache portion) / `cmd package` cache clear.
  - `uninstall_app(package)` — `pm uninstall`.
  - `reinstall_app(package)` — `pm install -r` after pulling current APK (`pull` from `apk_path` to temp, then install). Emits progress.
- `apps/parser.rs` — safe parsing of `pm`/`dumpsys` output.
- `apps/icon.rs` — read APK from device (`adb pull`) to temp, open with `zip`, locate launcher icon via `AndroidManifest` activity icon or default `mipmap`, decode entry → base64 PNG.

### Frontend (React)

- `src/types/apps.ts` — mirror of `AppInfo`, `AppFilter`, `AppSort`.
- `src/services/apps.ts` — typed `invoke()` wrappers + event subscriptions.
- `src/store/appsStore.ts` (Zustand) — `apps`, `filter`, `sort`, `search`, `selected`, `loading`, `progress`, `notifications`; derived `filteredApps`.
- `src/pages/AppManager.tsx` — layout: toolbar + table + detail panel.
- `src/components/apps/`
  - `AppToolbar.tsx` — search input, type filter (system/user), state filter (enabled/disabled), sort dropdown, refresh.
  - `AppTable.tsx` + `AppRow.tsx` — columns: icon, name, package, version, size, type, enabled badge.
  - `AppDetailPanel.tsx` — side panel: full metadata, action buttons.
  - `AppActions.tsx` — enable/disable/force-stop/clear-cache/uninstall/reinstall with confirm dialogs.
  - `ProgressOverlay.tsx` — operation progress.
  - `NotificationToast.tsx` — success/error results.

### UX flow
1. Page loads → `list_packages` with current filter/sort → progress bar → table fills.
2. Search/filter/sort → debounced re-query (or client-side filter of cached list).
3. Click row → detail panel slides in.
4. Action click → confirm → backend op + progress → toast result → list refresh.

---

## 5. Task Checklist — Milestone 5

**Backend**
- [ ] Define `AppInfo`/`AppType`/`AppFilter`/`AppSort` types
- [ ] Implement `pm list packages` parsing (path + name, type, enabled)
- [ ] Implement `dumpsys package` metadata parsing (version, install time, flags)
- [ ] Implement `list_packages` command with filter+sort + progress events
- [ ] Implement `get_package_detail` command
- [ ] Implement enable / disable commands
- [ ] Implement force-stop command
- [ ] Implement clear-cache command
- [ ] Implement uninstall command
- [ ] Implement reinstall (pull APK → `pm install -r`) with progress
- [ ] Implement icon extraction (`icon.rs`); graceful fallback when unavailable
- [ ] Register commands in `main.rs`; structured error mapping
- [ ] Unit tests for parsers (malformed input safety)

**Frontend**
- [ ] Mirror TS types
- [ ] `apps.ts` service layer + event hooks
- [ ] `appsStore.ts` Zustand store (state, derived filtering, notifications)
- [ ] `AppManager.tsx` page shell
- [ ] `AppToolbar` (search / type / state / sort / refresh)
- [ ] `AppTable` + `AppRow` with column data
- [ ] `AppDetailPanel` side panel
- [ ] `AppActions` with confirm dialogs
- [ ] `ProgressOverlay` + `NotificationToast`
- [ ] Dark/light theme compliance; keyboard nav; high-DPI

**Verification**
- [ ] Build (`tauri build` / `tauri dev`) on macOS
- [ ] Manual test against a connected device (system+user, enabled+disabled)
- [ ] Each action verified end-to-end with success + error toasts
- [ ] No UI freeze during long ops; malformed ADB output handled

---

## 6. Next Steps

On approval, I will scaffold only what Milestone 5 needs (reusing the project shell from Milestone 1 minimally so the module is runnable) and implement the Milestone 5 checklist above. I will **not** begin Milestones 1–4 or 6 until Milestone 5 is complete, tested, and reviewed.
