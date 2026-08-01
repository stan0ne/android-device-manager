# PROJE BAĞLAM DOKÜMANI — Android Device Manager Professional

> **Amaç:** Bu doküman, projeyi hiç görmemiş bir yapay zekanın (veya geliştiricinin) tek başına okuyarak **projenin ne olduğunu, nasıl yapılandırıldığını, kodun nerede olduğunu ve nasıl çalıştığını** eksiksiz ve detaylı şekilde anlaması için hazırlanmıştır.
> **Oluşturan:** Cline — tüm kaynak kodu, dokümanları ve test loglarını okuyarak derlenmiştir.
> **Tarih:** 2026-08-01 (Faz 0–6 ve emülatör matrisi tamamlandıktan sonra güncellendi)
> **Güvenli git noktası:** `0dbe440` — *“sorunsuz sürüm, fork öncesi”*

---

## İÇİNDEKİLER
1. [Proje Nedir? (Tek Cümle ve Detay)](#1-proje-nedir)
2. [Kritik Kavram: “Android Sürümü” Burada Ne Demek?](#2-kritik-kavram)
3. [Teknoloji Yığını](#3-teknoloji-yığını)
4. [Yüksek Seviye Mimari ve Veri Akışı](#4-yüksek-seviye-mimari)
5. [Dizin Yapısı (Tam Ağaç + Sorumluluklar)](#5-dizin-yapısı)
6. [Backend Derinlemesine (Rust/Tauri)](#6-backend-derinlemesine)
   - 6.1 Giriş noktaları ve komut kaydı
   - 6.2 Hata modeli
   - 6.3 ADB çekirdeği
   - 6.4 Cihaz modülü (Dashboard + Device Info)
   - 6.5 Uygulama modülü (App Manager)
   - 6.6 Dosya modülü (File Manager)
   - 6.7 Yardımcılar (command runner, retry)
7. [Frontend Derinlemesine (React/TS)](#7-frontend-derinlemesine)
   - 7.1 Giriş, yönlendirme, layout
   - 7.2 Servis katmanı (Tauri IPC)
   - 7.3 Zustand store’ları
   - 7.4 Tip tanımları
   - 7.5 Sayfalar ve bileşenler
8. [Tauri Komut & Olay Sözleşmesi (IPC Arabirimi)](#8-tauri-komut--olay-sözleşmesi)
9. [Derleme, Çalıştırma, Test Komutları](#9-derleme-çalıştırma-test)
10. [Kurallar ve Sürüm Yönetimi](#10-kurallar-ve-sürüm-yönetimi)
11. [Bilinen Sorunlar, Teknik Borç ve Önemli Noktalar](#11-bilinen-sorunlar)
12. [Aktif Çalışma Bağlamı (Android Sürüm Uyumluluğu)](#12-aktif-çalışma-bağlamı)
13. [Hızlı Başlangıç Rehberi (Yapay Zeka için)](#13-hızlı-başlangıç)

---

## 1. Proje Nedir?

**Android Device Manager Professional** — Android cihazları **ADB** üzerinden yöneten açık kaynaklı bir **masaüstü uygulamasıdır**.

- **Ne değildir:** Bir mobil/Android uygulaması değildir. Telefona yüklenmez.
- **Nerede çalışır:** Windows ve macOS masaüstü işletim sistemlerinde.
- **Ne yapar:** USB ile bağlı (veya ileride kablosuz) Android cihazı ADB protokolü üzerinden yönetir — cihaz bilgilerini gösterir, uygulamaları listeler/yönetir, dosya tarayıcı sunar.
- **Sürüm:** 1.0.0 (Cargo.toml, package.json, tauri.conf.json, about-dialog.tsx içinde eşzamanlı tutulur).
- **Kimlik:** `com.androidappwiz.desktop`

**4 ana modül:**
1. **Dashboard** — bağlantı durumu, cihaz kimliği, depolama/RAM/batarya/root/bootloader özetleri.
2. **Device Information** — kategorize edilmiş ayrıntılı cihaz bilgisi (genel, android, cpu, ram, storage, batarya, güvenlik + IMEI).
3. **Application Manager** — yüklü uygulamaları listeleme, arama, filtreleme, sıralama; enable/disable, force-stop, clear-cache, clear-data, uninstall (tek tek + toplu kuyruk).
4. **File Manager** — dizin gezme, yükleme, indirme, silme, klasör oluşturma; root-aware erişim kontrolü.

> Kapsam dışı (v1.0): Fastboot, Recovery, Wireless ADB, APK Analyzer, ekran kaydı/screenshot, shell console, debloat profilleri, eklenti sistemi, çoklu cihaz, OTA, SQLite.

---

## 2. Kritik Kavram: “Android Sürümü” Burada Ne Demek?

Bu projede “Android sürümü” ifadesi **uygulamanın çalıştığı işletim sistemi değil, ADB ile yönetilen hedef cihazın Android sürümüdür.**

- Uygulamanın kendisi **masaüstünde** (Rust binary + WebView) çalışır.
- Tüm cihaz etkileşimi, host’taki `adb` binary’sine **shell komutları** göndererek olur.
- Bu yüzden “Android 7/8/12 uyumluluğu” dediğimizde kastedilen: **cihaza gönderilen ADB komutlarının farklı Android sürümlerindeki davranış farklarıdır.**
- Cihazın sürümü `getprop ro.build.version.sdk` (API seviyesi) ve `ro.build.version.release` ile okunur.
- **Mevcut SPEC minimumu:** Android 8 (API 26). Aktif çalışma hedefi: Android 7+ (API 24+) — Bkz. [Bölüm 12](#12-aktif-çalışma-bağlamı).

---

## 3. Teknoloji Yığını

**Backend (iş mantığı tamamen burada):**
- Rust (edition 2021)
- Tokio (async runtime: `macros`, `process`, `rt-multi-thread`, `time`)
- Tauri v2 (masaüstü uygulama kabuğu + IPC)
- `tauri-plugin-opener` v2
- `serde` + `serde_json` (serileştirme)
- `thiserror` (hata tipleri)
- `zip` (APK içinden manifest/ikon/label okuma)
- `base64` (ikon ve dosya transferi kodlaması)
- `futures`

**Frontend (yalnızca sunum — iş mantığı yok):**
- React 19 + TypeScript (strict)
- Vite 7 (bundler/dev server, port 1420)
- TailwindCSS v4 (`@tailwindcss/vite` eklentisi, `@theme` ile CSS değişkenleri)
- shadcn/ui (new-york stili, `components.json`)
- Zustand 5 (durum yönetimi)
- lucide-react (ikonlar)
- `@tauri-apps/api` (invoke + event listen)
- `clsx` + `tailwind-merge` (`cn()` yardımcısı)

**Yasaklar (SPEC):** Electron, Java, JavaFX veya Java runtime kullanılmaz.

**Paket yöneticisi / kilit:** pnpm (kilit: `pnpm-lock.yaml`, workspace: `pnpm-workspace.yaml`). `package.json` scripts: `dev` (vite), `build` (tsc + vite build), `tauri` (tauri CLI).
- **Çalıştırma komutu (kullanıcının kullandığı):** `npm run tauri dev` → package.json `tauri` script'i `tauri` CLI'yı `dev` argümanıyla çağırır.
- ⚠️ **Önemli nüans:** `tauri.conf.json` `beforeDevCommand: "pnpm dev"` ve `beforeBuildCommand: "pnpm build"` tanımlar. Yani Tauri, dev/build sırasında frontend'i (vite) arka planda **pnpm** ile başlatır. Dolayısıyla `npm run tauri dev` komutu çalışır ama vite pnpm tarafından başlatılır — **pnpm sistemde kurulu olmalıdır.** (Android 12 test loglarında `Running BeforeDevCommand (pnpm dev)` olarak görülür.)

---
## 4. Yüksek Seviye Mimari ve Veri Akışı

```
┌─────────────────────────────────────────────────────────────────────┐
│  Masaüstü Uygulama (tek process, Tauri v2)                          │
│                                                                     │
│  ┌──────────────────────┐    invoke()     ┌───────────────────────┐  │
│  │  FRONTEND (WebView)  │ ──────────────▶ │  BACKEND (Rust)        │  │
│  │  React + TS + Zustand │ ◀────────────── │  Tauri komutları       │  │
│  │                       │    emit(event)  │                        │  │
│  │  sayfalar/bileşenler  │                 │  AdbClient             │  │
│  │  ↓ store’lar          │                 │   ↓ readers/runners    │  │
│  │  ↓ services (invoke)  │                 │   ↓ CommandRunner      │  │
│  └──────────────────────┘                 │   ↓ tokio::process      │  │
│                                            └──────────┬────────────┘  │
│                                                       │ spawn         │
│                                                       ▼              │
│                                            ┌──────────────────────┐  │
│                                            │  host `adb` binary    │  │
│                                            │  (adb shell/push/pull)│  │
│                                            └──────────┬────────────┘  │
└───────────────────────────────────────────────────────┼──────────────┘
                                                        │ USB/ADB
                                                        ▼
                                            ┌──────────────────────┐
                                            │  Android cihaz        │
                                            │  (pm/am/dumpsys/...)  │
                                            └──────────────────────┘
```

**Veri akışı (örnek — Dashboard açılışı):**
1. `App.tsx` → `useAdbStore.load()` → servis `refreshAdbState()` → `invoke("refresh_adb_state")`.
2. Backend `AdbClient::state()` → `adb devices -l` parse → `AdbState` döner (executable, version, devices, selectedDevice, status, message).
3. `DashboardPage` mount → `useDashboardStore.load()` → `invoke("get_dashboard_state")`.
4. Backend `AdbClient::dashboard_state()` → `adb shell getprop`, `df`, `cat /proc/meminfo`, `dumpsys battery`, `su -c id -u` → hepsi parse edilip `DashboardSummary` oluşur.
5. Rust struct’ları serde ile JSON’a → frontend TypeScript tiplerine → Zustand store → React bileşenleri render.

**İki yönlü IPC:**
- **Komutlar (request/response):** frontend `invoke("komut_adi", {args})` → backend `#[tauri::command]` fonksiyonu → `Result<T, AppError>`.
- **Olaylar (push):** backend `app.emit("event", payload)` → frontend `listen("event", cb)` (ilerleme ve bildirimler için).

**Temel tasarım ilkesi:** Tüm iş mantığı Rust’ta. React yalnızca sunum. Uzun işlemler async; UI asla donmaz. Hatalar yapısal (`AppError` enum) ve kullanıcı dostu mesajlara çevrilir; ham ADB hatası kullanıcıya gösterilmez.

---

## 5. Dizin Yapısı

```text
android-app-wiz/
├── package.json              # scripts (dev/build/tauri), frontend bağımlılıkları; çalıştırma: `npm run tauri dev`
├── pnpm-workspace.yaml
├── pnpm-lock.yaml
├── tsconfig.json             # strict TS, paths: @/* -> ./src/*
├── tsconfig.node.json
├── vite.config.ts            # react + tailwindcss eklentileri, port 1420, @ alias
├── components.json           # shadcn/ui (new-york, neutral, lucide)
├── index.html                # vite giriş, <div id="root">
├── SPEC.md                   # tam gereksinim dokümanı
├── PLAN.md                   # uygulama planı (milestone tabanlı)
├── CHANGELOG.md              # sürüm değişiklikleri
├── PROJE_BAGLAM.md           # <-- BU DOKÜMAN
├── ANDROID_VERSION_UYUMLULUK_RAPORU.md  # sürüm uyumluluk analizi+planı
├── scripts/smoke_matrix.sh   # emülatör matrisi duman testi (API 24→35; backend komutlarını birebir yansıtır)
├── andro12-tauri-log*.txt    # Android 12 test logları (hata ayıklama referansı)
├── .gitignore                # node_modules, dist, src-tauri/target, .DS_Store, .codegraph/
├── .claude/CLAUDE.md         # proje kuralları (sürüm/changelog disiplini)
│
├── src/                      # ══ FRONTEND (React + TS) ══
│   ├── main.tsx              # createRoot render, StrictMode, styles.css import
│   ├── App.tsx               # kök bileşen: AppShell + aktif sayfa + AboutDialog; loadAdb()
│   ├── styles.css            # Tailwind v4 @import + @theme (light/dark HSL renk değişkenleri)
│   ├── vite-env.d.ts
│   ├── routes/
│   │   └── app-routes.tsx    # navigationItems[] + resolvePage(pageId) switch
│   ├── types/                # Rust tiplerinin TS aynası (camelCase)
│   │   ├── adb.ts            # AdbState, AdbDevice, AdbConnectionStatus, AdbSettings...
│   │   ├── apps.ts           # InstalledApp, AppFilter, AppSort, AppAction, Queue, Notification
│   │   ├── dashboard.ts      # DashboardSummary, DashboardState, Root/BootloaderStatus
│   │   ├── device-info.ts    # DeviceInfo + alt tipler, DeviceInfoState
│   │   ├── device-capabilities.ts # DeviceCapabilities (compat katmanı — 1.1.0)
│   │   ├── files.ts          # FileEntry, FileManagerState, FileContent, FileProgress/Notify
│   │   ├── errors.ts         # AppError { code, message, details }
│   │   └── navigation.ts     # PageId, NavigationItem
│   ├── services/
│   │   └── tauri-commands.ts # invoke() sarmalayıcıları + event listen fonksiyonları + hata normalizasyonu
│   ├── stores/               # Zustand store’ları (her modül için ayrı)
│   │   ├── adb-store.ts          # ADB bağlantı/ayarı durumu
│   │   ├── ui-store.ts           # aktif sayfa, tema (dark default), about dialog
│   │   ├── dashboard-store.ts    # dashboard durumu
│   │   ├── device-info-store.ts  # device info durumu
│   │   ├── apps-store.ts         # uygulama listesi, filtre/sıralama, seçim, aksiyon, etiket
│   │   ├── action-queue-store.ts # toplu aksiyon kuyruğu (sıralı işleme)
│   │   ├── files-store.ts        # dosya gezgini durumu + navigasyon/transfer
│   │   └── notification-store.ts # bildirim merkezi (okunmamış sayacı)
│   ├── pages/                # her modülün sayfa kabuğu (load + durum/boş/hata dalları)
│   │   ├── dashboard-page.tsx
│   │   ├── device-info-page.tsx
│   │   ├── app-manager-page.tsx
│   │   └── file-manager-page.tsx
│   ├── components/
│   │   ├── layout/           # app-shell, sidebar (renkli ikonlar), top-toolbar (ADB durumu, yol, tema, about, bildirim)
│   │   ├── common/           # about-dialog, confirm-dialog, empty-state, error-view, loading-view, notification-bell
│   │   ├── ui/               # shadcn ilkeleri: badge, button, card
│   │   ├── dashboard/        # device-overview, summary-card
│   │   ├── device/           # device-info-view, info-card, info-row, info-section
│   │   ├── apps/             # app-toolbar, app-table, app-dialog, app-progress-bar, batch-action-bar, queue-indicator
│   │   └── files/            # file-toolbar, file-breadcrumb, file-table, file-progress-bar, file-toaster
│   └── utils/
│       ├── cn.ts            # clsx + tailwind-merge
│       └── formatting.ts     # formatBytes, formatPercentage, prettyPackageName
│
└── src-tauri/                # ══ BACKEND (Rust + Tauri) ══
    ├── Cargo.toml            # crate: android-app-wiz (lib + bin), bağımlılıklar
    ├── Cargo.lock
    ├── tauri.conf.json       # productName, version, identifier, build, bundle, security(csp:null)
    ├── build.rs              # tauri_build::build()
    ├── capabilities/
    │   └── default.json      # core:default + opener:default izinleri
    ├── icons/                # uygulama ikonları
    └── src/
        ├── main.rs           # fn main() { android_app_wiz_lib::run() }
        ├── lib.rs            # modül bildirimleri + run() → Tauri Builder + invoke_handler (tüm komutlar)
        ├── errors/mod.rs     # AppError enum + CommandContext + AppError::io()
        ├── commands/mod.rs   # 20 #[tauri::command] fonksiyonu (frontend ↔ backend köprüsü)
        ├── compat/           # ══ Android sürüm uyumluluk katmanı (1.1.0) ══
        │   ├── mod.rs        #   mod bildirimleri
        │   ├── api_level.rs  #   AndroidApiLevel: ro.build.version.sdk + sürüm kapıları (supports_show_label ≥30, imei_shell_blocked ≥29)
        │   ├── capabilities.rs # DeviceCapabilities::detect (getprop+su+pm probe) + detect_storage_roots + cache-only probe (API 34+ atlanır)
        │   └── strategy.rs   #   LabelStrategy sıralı strateji listesi (ShowLabel / DumpsysApplicationInfo / ApkPull / PrettyPackageName)
        ├── adb/              # ADB çekirdeği
        │   ├── mod.rs        #   mod bildirimleri
        │   ├── types.rs      #   AdbExecutable, AdbDevice, AdbState, AdbConnectionStatus, AdbSettings...
        │   ├── discovery.rs  #   adb yol tespiti (custom/PATH/common), ayar kaydı (app data dir)
        │   ├── parser.rs     #   adb version / devices -l çıktı parser’ı
        │   ├── shell.rs      #   shell_command(serial, cmd) argüman kurucu
        │   └── client.rs     #   AdbClient: tüm komut delegasyonu + state/dashboard/device/apps/files
        ├── device/           # Cihaz bilgisi
        │   ├── mod.rs
        │   ├── types.rs      #   DeviceIdentity (stub)
        │   ├── dashboard.rs  #   DashboardReader: getprop/df/meminfo/battery/root/bootloader → DashboardSummary
        │   ├── info.rs       #   DeviceInfoReader: tüm device info + IMEI (3 fallback) + parser’lar
        │   ├── root.rs       #   RootDetector (stub — mantık info.rs/dashboard.rs içinde)
        │   ├── security.rs   #   SecurityReader (stub)
        │   ├── storage.rs    #   StorageReader (stub)
        │   └── battery.rs    #   BatteryReader (stub)
        ├── apps/             # Uygulama yönetimi
        │   ├── mod.rs
        │   ├── types.rs      #   AppType, AppSortField, AppFilter, AppSort, InstalledApp, AppProgress/Notify/LabelUpdate
        │   ├── parser.rs     #   pm list/dumpsys/show-label parser’ları (+ birim testler)
        │   ├── list.rs       #   AppListReader: listele + filtre/sırala + arka plan etiket çözümleme
        │   ├── actions.rs    #   AppActionRunner: enable/disable/force-stop/clear-cache/clear-data/uninstall
        │   ├── label.rs      #   APK → AndroidManifest.xml + resources.arsc çözümleme (etiket)
        │   └── icon.rs       #   APK → ic_launcher PNG → base64 (ikon)
        ├── files/            # Dosya yönetimi
        │   ├── mod.rs
        │   ├── types.rs      #   FileEntry, FileManagerState, FileContent, FileProgress/Notify
        │   ├── browser.rs    #   FileBrowser: ls -laL + roots()/is_allowed() (root-aware erişim)
        │   ├── parser.rs     #   ls çıktı parser’ı (+ birim testler)
        │   ├── actions.rs    #   FileActionRunner: mkdir/rm + detect_root
        │   └── transfer.rs   #   FileTransfer: push/pull + base64 + mime tahmini
        └── utils/
            ├── mod.rs
            ├── command_runner.rs  # CommandRunner: tokio::process + timeout, run/run_allow_failure
            └── retry.rs            # RetryPolicy: attempts/delay ile generic retry
```

**Not:** `device/root.rs`, `device/security.rs`, `device/storage.rs`, `device/battery.rs` ve `device/types.rs` **stub** dosyalardır (içlerinde yalnızca boş bir struct veya minimal tip var). Gerçek mantık `dashboard.rs` ve `info.rs` içinde uygulanmıştır. Bunlar gelecekteki refactor için ayrılmış yer tutuculardır.

---
## 6. Backend Derinlemesine (Rust/Tauri)

### 6.1 Giriş noktaları ve komut kaydı

- **`main.rs`**: yalnızca `android_app_wiz_lib::run()` çağrısı.
- **`lib.rs`**: modülleri (`adb`, `apps`, `commands`, `device`, `errors`, `files`, `utils`) bildirir ve `run()` fonksiyonu `tauri::Builder` kurar:
  - `.plugin(tauri_plugin_opener::init())`
  - `.invoke_handler(generate_handler![...])` — **22 komut** kayıtlı (Bkz. [Bölüm 8](#8-tauri-komut--olay-sözleşmesi)).
- **`commands/mod.rs`**: her komut, `AdbClient::new()` oluşturup ilgili metoda delege eder. Komutlar `async`, `AppHandle` alır, `Result<T, AppError>` döner. Senkron olan tek komut `get_adb_settings` (await yok). Ek: `app_status` → uygulama adı + `CARGO_PKG_VERSION`.

### 6.2 Hata modeli (`errors/mod.rs`)

`AppError` — `thiserror` ile türetilmiş, serde ile `#[serde(tag = "code", rename_all = "snake_case")]` serileştirilir (frontend’e `{ code, message, ... }` olarak gider):

| Varyant | Alanlar | Anlamı |
|---|---|---|
| `AdbNotFound` | message, searched_paths | adb binary bulunamadı |
| `InvalidAdbPath` | message, path, reason | custom yol geçersiz (not_found/not_a_file/not_executable) |
| `AdbCommandFailed` | message, context, status_code, stdout, stderr | komut exit≠0 |
| `AdbCommandTimedOut` | message, context, timeout_ms | timeout (varsayılan 60s, etiket çözümleme 30s) |
| `Io` | message, operation, path, source_message | yerel dosya hatası |
| `Parse` | message, command_output | çıktı parse/bekeklenmeyen durum |

`CommandContext { program, args }` — hangi komutun çalıştığını taşır. Yardımcı: `AppError::io(operation, path, error)`.

### 6.3 ADB çekirdeği (`adb/`)

- **`types.rs`**: `AdbExecutable { path, source }`, `AdbExecutableSource` (Custom/Environment/Path/CommonLocation), `AdbVersion`, `AdbDevice { serial_number, state, description }`, `AdbDeviceState` (Connected/Unauthorized/Offline/Recovery/Sideload/Bootloader/Unknown), `AdbConnectionStatus` (AdbNotFound/NoDevice/Connected/Unauthorized/Offline/MultipleDevices), `AdbState { executable, version, devices, selected_device, status, message }`, `AdbSettings { custom_adb_path }`.
- **`discovery.rs`**: `AdbDiscovery` — adb yolunu çözer. Öncelik: custom ayar → PATH → yaygın konumlar (macOS: `~/Library/Android/sdk/platform-tools`, `~/Android/Sdk/platform-tools`, `/opt/homebrew/bin`, `/usr/local/bin`; Windows: `%LOCALAPPDATA%/Android/Sdk/platform-tools`). Ayarlar app data dizininde JSON olarak saklanır. `validate_candidate` dosya var mı / dosya mı / çalıştırılabilir mi (unix mod bitleri) kontrol eder.
- **`parser.rs`**: `AdbParser::parse_version` (ilk satır version_line, gerisi details), `parse_devices` (`List of devices attached` başlığı bekler, satırları `serial state description...` olarak parse eder).
- **`shell.rs`**: `device_prefix(serial)` → `["-s", serial]`; `shell_command(serial, cmd)` → `["-s", serial, "shell", cmd]`.
- **`client.rs`**: `AdbClient` — merkezi facade. `CommandRunner` (60s timeout) + `RetryPolicy` (2 deneme, 250ms). Metodlar:
  - `state(app)` / `reconnect(app)` / `settings(app)` / `set_custom_path` / `clear_custom_path` / `command_runner()`.
  - **`select_device`**: önce Connected olanı seçer, yoksa ilk cihazı.
  - **`connection_status`**: connected>1 → MultipleDevices; =1 → Connected; unauthorized/offline varsa onlar; yoksa NoDevice.
  - **`resolve_target(app)`**: state alır, Connected değilse hata; executable + selected_device döner. **Tüm cihaz işlemleri bunu kullanır.**
  - Modül delegasyonları: `dashboard_state`, `device_info_state`, `list_installed_apps`, `get_installed_app`, `set_app_enabled`, `force_stop_app`, `clear_app_cache`, `clear_app_data`, `uninstall_app`, `file_manager_state`, `list_directory`, `create_directory`, `delete_path`, `upload_file`, `download_file`.

### 6.4 Cihaz modülü (`device/`)

**`dashboard.rs`** — `DashboardReader::read` şu ADB komutlarını çalıştırır:
- `getprop` → `parse_getprop` (genel kimlik, android sürüm, api, bootloader).
- `su -c id -u` → root tespiti (exit 0 + stdout “0” ise Available).
- `df -k /data` → `parse_storage_summary` (toplam/boş KB → bayt).
- `cat /proc/meminfo` → `parse_ram_summary` (MemTotal + MemAvailable, fallback MemFree).
- `dumpsys battery` → `parse_battery_summary` (level/status/temp/voltage; status/health kod→isim).
- `detect_device_type`: `ro.build.characteristics` (“tablet” içerirse) veya `ro.sf.lcd_density` (≥600 → tablet, yoksa phone) — `device_type` string olarak döner.
- `parse_bootloader_status`: `ro.boot.flash.locked` (“1”/“0”) öncelikli, yoksa `ro.boot.vbmeta.device_state` (locked/unlocked), yoksa Unknown.
- `format_device_name`: manufacturer + model → “Manufacturer Model”.
- Çıktı: `DashboardSummary { deviceName, manufacturer, model, androidVersion, apiLevel, serialNumber, rootStatus, bootloaderStatus, storage?, ram?, battery, deviceType }`.

**`info.rs`** — `DeviceInfoReader::read` dashboard’dakine benzer + ekstra:
- `getprop` + `uname -r` (kernel) + `cat /proc/meminfo` + `df -k /data` + `dumpsys battery` + `getenforce` (SELinux) + `su -c id -u` (root).
- **`read_imeis`** — 3 katmanlı fallback:
  1. `dumpsys iphonesubinfo` → `parse_dumpsys_imeis`.
  2. `service call iphonesubinfo 1` ve `2` → `parse_service_call_imei` (hex dump’u UTF-16LE decode edip rakam çıkarır).
  3. `getprop ro.ril.miui.imei0/1`, `persist.radio.imei1/2` (MIUI özel; 14+ rakam, “0” değil).
  - ⚠️ **Önemli:** Android 10+ (API 29+) shell kullanıcısında ilk iki yöntem izinle engelli → IMEI okunamaz (Android gizlilik kısıtı, uygulama hatası değil).
- Parser’lar: `parse_getprop` (`[key]: [value]` satırları), `parse_supported_abis` (`ro.product.cpu.abilist` → vektör, fallback `ro.product.cpu.abi`).
- Çıktı: `DeviceInfo { general{...,imeis}, android{...}, cpu{...}, ram?, storage?, battery{...,health}, security{selinux, root, bootloader} }`.
- `AdbClient::device_info_state` — bağlantı yoksa `info: None` döner.

### 6.5 Uygulama modülü (`apps/`)

**`list.rs`** — `AppListReader::read` (ilerleme olayları `apps-progress` ile 0/5 → 5/5):
1. `pm list packages -f` → `parse_package_entries` (`package:<apk_path>=<pkg>`).
2. `pm list packages -s` → sistem paket kümesi.
3. `pm list packages -d` → devre dışı paket kümesi.
4. `dumpsys package packages` → `parse_dumpsys_packages` (versionName/versionCode/firstInstallTime/label metadata).
- Her paket için: `app_type` (sistem kümesinde mi), `enabled` (devre dışı kümesinde değil mi), `app_name` (dumpsys label varsa, yoksa paket adı).
- **`apply_filter`** (appType/enabled/query), **`apply_sort`** (name/package/installTime, ascending/descending).
- **`spawn_label_resolution`** — arka plan async görev (global `LABEL_RESOLUTION_DONE` AtomicBool ile oturumda bir kez):
  - `pm list packages --show-label` (API 30+) → `parse_show_label`. Boş/başarısızsa loglar (eski cihaz beklenen durum).
  - Gerçek etiketi olanları `apps-labels` olayıyla artımlı emit eder (`AppLabelUpdate { packageName, label }`).
  - APK pull + `extract_label` yaklaşımı **devre dışı bırakıldı** (güvenilmez, log gürültüsü, cihaz donması). Geriye kalanlar frontend’te `prettyPackageName`’e düşer.
- **`read_detail`** (tek paket): `pm path <pkg>` → `dumpsys package <pkg>` → metadata + `parse_enabled`.
- **`is_system_path`**: `/system`, `/vendor`, `/product`, `/odm`, `/oem` ile başlıyorsa sistem.

**`actions.rs`** — `AppActionRunner` (her aksiyon başarılıysa `apps-notify` olayı emit eder):
- `set_enabled`: `pm enable --user 0 <pkg>` / `pm disable-user --user 0 <pkg>`.
- `force_stop`: `am force-stop <pkg>`.
- `clear_data`: `pm clear <pkg>`.
- `clear_cache`: `pm clear --cache-only <pkg>` — `supports_cache_only_clear` capability'sine bağlı (Faz 2). API 34+ (Android 14+) bu flag'i desteklemez (komut asılı kalır, INTERNAL_DELETE_CACHE_FILES); capability `false` → root varsa `su -c rm -rf /data/data/<pkg>/cache` fallback'i, yoksa açık hata. API ≤33'te runtime probe ile destek doğrulanır (Bkz. Bölüm 11/12).
- `run_pm_clear`: SecurityException tespiti (MIUI’nin CLEAR_APP_USER_DATA izin bloğu) → kullanıcı dostu hata.
- `uninstall`: `pm uninstall --user 0 <pkg>` (sistem uygulamalarıyla uyumlu; `adb uninstall` yerine bu seçildi).

**`parser.rs`** — `parse_package_entries`, `parse_package_names`, `parse_show_label` (boşluk/tab toleranslı `package:<pkg> label:<label>`), `parse_dumpsys_packages` (versionName/versionCode/firstInstallTime/applicationInfo label), `parse_enabled`, `parse_pm_path`. Bol birim test.

**`label.rs`** — `extract_label(apk)`: APK’yı zip olarak açar, `AndroidManifest.xml` (AXML binary) içinde `<application android:label>` değerini bulur; literal ise direkt, `@string/...` referansı ise `resources.arsc` üzerinden çözer. **Hiçbir harici `aapt` bağımlılığı yok.** (Şu an list.rs’de kullanılmıyor — devre dışı.)

**`icon.rs`** — `extract_icon_base64(apk)`: APK içindeki `ic_launcher` drawable/mipmap PNG’leri bulur, en yüksek density’yi (xxxhdpi>xxhdpi>...) seçer, base64 PNG döner.

### 6.6 Dosya modülü (`files/`)

- **`browser.rs`** — `FileBrowser::list_directory`: `ls -laL <path>` → `parse_ls_output` → her girdiye tam yol eklenir, dizinler önce/sone alfabetik sıralanır.
  - **`roots(root_available)`**: her zaman `/sdcard`, `/storage/emulated/0`; root varsa `+ /, /system, /data, /vendor`.
  - **`is_allowed(path, root_available)`**: root yoksa yalnızca `/sdcard`, `/storage/emulated/0` ve altı. Root varsa her yer.
- **`actions.rs`** — `create_directory`: `mkdir -p`; `delete_path`: `rm -rf`; `detect_root`: `su -c id -u`. Her mutasyon `is_allowed` ile korunur.
- **`transfer.rs`** — `download_file`: `adb pull` → temp → oku → base64 + `guess_mime` → `FileContent`. `upload_file`: base64 decode → temp yaz → `adb push`. İlerleme `files://progress`, bildirim `files://notify`.
- **`parser.rs`** — `parse_ls_output`: `ls -la` satırlarını parse (izin/link/sahip/grup/boyut/tarih/isim). ISO ve ay-adı tarih formatlarını destekler, symlink hedefini (`->`) kırpar, `.`/`..` atlar. Birim testler var.

### 6.7 Yardımcılar (`utils/`)

- **`command_runner.rs`** — `CommandRunner { timeout }`. `run()` exit≠0 ise `AdbCommandFailed` fırlatır; `run_allow_failure()` çıkış kodunu döner (hata fırlatmaz). `tokio::process::Command` + `tokio::time::timeout`. stdout/stderr lossy UTF-8.
- **`retry.rs`** — `RetryPolicy { attempts, delay }`. Generic `run(op)` — başarılı veya deneme sayısına ulaşınca döner. Yalnızca `reconnect` kullanır (2 deneme, 250ms).

---
## 7. Frontend Derinlemesine (React/TS)

### 7.1 Giriş, yönlendirme, layout

- **`main.tsx`**: `createRoot(#root)` + `StrictMode` + `App`. `styles.css` import edilir.
- **`App.tsx`**: `useUiStore.activePageId` → `resolvePage()` → sayfa. `useEffect` ile `useAdbStore.load()` (uygulama açılışında ADB durumu). `AppShell` içinde `Sidebar` + `TopToolbar` + `<main>{page}</main>` + `AboutDialog`.
- **`routes/app-routes.tsx`**: `navigationItems` (dashboard/device/apps/files) + `resolvePage(pageId)` switch. **Not:** react-router kullanılmaz; sayfa geçişi Zustand `ui-store.activePageId` ile.
- **`app-shell.tsx`**: `flex h-screen` → Sidebar (w-64) + sağ kolon (TopToolbar + main `overflow-hidden`).
- **`sidebar.tsx`**: lucide ikonlar (Gauge/Info/PackageSearch/Files), sayfa renkleri (sky/violet/emerald/amber), aktif vurgu.
- **`top-toolbar.tsx`**: ADB durum badge’i (tone: connected=success, adb_not_found/unauthorized/offline=warning), açıklama (executable yolu + version), custom ADB path input + Set/Clear, reconnect/refresh ikon butonları, `NotificationBell`, About (?), tema toggle (Sun/Moon).

### 7.2 Servis katmanı (`services/tauri-commands.ts`)

- **`invokeCommand<T>(name, args)`**: `invoke()` sarmalayıcı; hatayı `normalizeTauriError` ile `AppError { code, message, details }`’a çevirir.
- Tüm backend komutları için tipli async fonksiyonlar (Bkz. Bölüm 8).
- **Olay dinleyicileri** (`listen`): `onAppProgress` (`apps-progress`), `onAppNotify` (`apps://notify`), `onAppLabels` (`apps-labels`), `onFileProgress` (`files://progress`), `onFileNotify` (`files://notify`). Her biri `UnlistenFn` döner (cleanup için).

### 7.3 Zustand store’ları

Her store `idle/loading/ready/error` status + `error: AppError | null` paterni kullanır:

- **`adb-store.ts`**: `status, settings, state, capabilities: DeviceCapabilities | null, error` + `load/refresh/reconnect/setCustomPath/clearCustomPath`. Hatayı `asAppError` ile normalleştirir. Connected cihaz varsa her state güncellemesinde `get_device_capabilities` çağrılıp önbelleğe alınır (hata durumunda null).
- **`ui-store.ts`**: `activePageId` (default “dashboard”), `theme` (default **“dark”** — `document.documentElement.classList.toggle("dark")`), `aboutOpen`. Theme kalıcı değil (reload’da dark).
- **`dashboard-store.ts`**: `state: DashboardState | null` + `load`.
- **`device-info-store.ts`**: `state: DeviceInfoState | null` + `load`.
- **`apps-store.ts`**: `apps, filter, sort, selectedPackage, detail, detailLoading, progress, notifications, error`. `defaultSort = { field: "install_time", ascending: false }`. `runAction(action, pkg)` — switch ile ilgili servisi çağırır, başarılıysa `patchApp` (listeyi + detail’i günceller) + bildirim; uninstall’ta listeden kaldırır. `applyLabel` — etiket güncellemesini listeye yazar. Bildirimler `.slice(-4)` (son 4).
- **`action-queue-store.ts`**: **toplu aksiyon kuyruğu**. `enqueue(action, pkg, appName)` → item ekler → `processQueue()` sıralı işler (pending→processing→completed/failed). Başarı/başarısızlık `notification-store`’a yazar. `patchApps` ile apps-store’u senkronize eder. 10s sonra tamamlananları otomatik temizler. `retry(id)`, `clearCompleted()`.
- **`files-store.ts`**: `roots, rootAvailable, currentPath (default "/sdcard"), entries, selectedPath, progress, notifications, error`. `loadState` (roots[0]’ı listele), `navigate` (hata durumunda önceki yola dön), `refresh`, `createFolder`, `deleteSelected`, `upload` (base64), `download` (base64→Blob→indirme tetikleme). Başarı/bilgi bildirimleri 4s otomatik kapanır; hata kalır.
- **`notification-store.ts`**: `items` (son 20), `unreadCount`, `addNotification/markAllRead/dismiss/clearAll`. Bildirim merkezi (bell).

### 7.4 Tip tanımları (`types/`)

Rust struct’larının **camelCase TS aynaları** (serde `rename_all = "camelCase"` ile uyumlu). Önemlileri:
- `adb.ts`: `AdbState { executable, version, devices, selectedDevice, status, message }`, `AdbConnectionStatus` union, `AdbDeviceState` union.
- `apps.ts`: `InstalledApp { packageName, appName, versionName, versionCode, apkPath, apkSizeBytes, appType, enabled, installedAt, icon }`, `AppAction = "enable"|"disable"|"force_stop"|"clear_cache"|"clear_data"|"uninstall"`, `ActionQueueItem`, `NotificationItem`.
- `dashboard.ts`: `DashboardSummary` (deviceType: "phone"|"tablet"), `RootStatus`, `BootloaderStatus`.
- `device-info.ts`: `DeviceInfo` + alt tipler, `imei: string[]`.
- `files.ts`: `FileEntry`, `FileManagerState`, `FileContent`.
- `errors.ts`: `AppError { code, message, details }`.
- `navigation.ts`: `PageId = "dashboard"|"device"|"apps"|"files"`.

### 7.5 Sayfalar ve bileşenler

**Sayfalar** (hepsi: `useEffect` ile `load` (status≠ready ise), ardından loading/error/empty/content dalları):
- `dashboard-page.tsx`: summary varsa `DeviceOverview`; unauthorized/offline/boş durumlar için `EmptyState`.
- `device-info-page.tsx`: info varsa `DeviceInfoView`; benzer durum dalları.
- `app-manager-page.tsx`: **en kompleks sayfa**. `useEffect` ile event listener’ları kurar (progress/notify/labels) — cleanup ile unsubscribe. `visibleApps` `useMemo` (client-side filtre/sıralama, `prettyPackageName` fallback display). `AppToolbar` + `AppProgressBar` + `QueueIndicator` + `AppTable` (seçim + tıkla→dialog) + `BatchActionBar` (fixed bottom, sidebar genişliği kadar left offset) + `AppDialog`.
- `file-manager-page.tsx`: event listener’lar (progress/notify). `readFileAsBase64` (drag&drop upload için). `FileToolbar` + `FileBreadcrumb` + `FileProgressBar` + `FileTable` (çift tıkla dizin aç, download/delete) + yeni klasör/sil ConfirmDialog + `FileToaster`. Hata durumunda root-error modal (Back butonu).

**Bileşenler:**
- `common/`: `about-dialog` (changelog metni burada gömülü — sürüm güncellendiğinde burası da güncellenmeli), `confirm-dialog`, `empty-state`, `error-view`, `loading-view`, `notification-bell`.
- `dashboard/`: `device-overview` (gradient header, SummaryCard grid), `summary-card`.
- `device/`: `device-info-view` (kategorize InfoCard grid, progress bar’lar), `info-card`/`info-row`/`info-section`.
- `apps/`: `app-toolbar` (search, type/enabled toggle, sort select, ascending, refresh), `app-table` (seçim kutusu, ikon, ad, type/status badge), `app-dialog` (aksiyon butonları + confirm), `app-progress-bar`, `batch-action-bar` (clear cache/disable/uninstall), `queue-indicator`.
- `files/`: `file-toolbar` (address bar, root butonları, up, refresh, new folder, upload), `file-breadcrumb`, `file-table`, `file-progress-bar`, `file-toaster`.
- `ui/`: shadcn `badge` (tone: neutral/success/warning), `button` (variant: default/secondary/outline; size; asChild), `card`.

**Stil:** `styles.css` — Tailwind v4 `@import` + `@theme` bloğu (HSL CSS değişkenleri: background/foreground/card/primary/secondary/muted/accent/destructive/border/input/ring/radius). `.dark` sınıfı koyu tema değişkenleri. Font: Inter. Tüm sayfalar `h-full overflow-auto p-6` (tam sayfa kaydırma).

---

## 8. Tauri Komut & Olay Sözleşmesi (IPC Arabirimi)

Bu, frontend ↔ backend arasındaki **resmi arayüzdür.** Komut eklerken/silerken hem `lib.rs` (`invoke_handler`) hem `commands/mod.rs` hem `services/tauri-commands.ts` güncellenmelidir.

### 8.1 Komutlar (invoke)

| Komut adı (invoke) | Args | Return | Backend fonksiyonu |
|---|---|---|---|
| `app_status` | — | `AppStatus{name,version}` | `app_status` |
| `get_adb_settings` | — | `AdbSettings` | `get_adb_settings` |
| `refresh_adb_state` | — | `AdbState` | `refresh_adb_state` |
| `reconnect_device` | — | `AdbState` | `reconnect_device` |
| `set_custom_adb_path` | `{ path }` | `AdbState` | `set_custom_adb_path` |
| `clear_custom_adb_path` | — | `AdbState` | `clear_custom_adb_path` |
| `get_dashboard_state` | — | `DashboardState` | `get_dashboard_state` |
| `get_device_info_state` | — | `DeviceInfoState` | `get_device_info_state` |
| `get_device_capabilities` | — | `DeviceCapabilities` | `get_device_capabilities` |
| `list_installed_apps` | `{ filter, sort }` | `InstalledApp[]` | `list_installed_apps` |
| `get_installed_app` | `{ package }` | `InstalledApp` | `get_installed_app` |
| `set_app_enabled` | `{ package, enabled }` | `void` | `set_app_enabled` |
| `force_stop_app` | `{ package }` | `void` | `force_stop_app` |
| `clear_app_cache` | `{ package }` | `void` | `clear_app_cache` |
| `clear_app_data` | `{ package }` | `void` | `clear_app_data` |
| `uninstall_app` | `{ package }` | `void` | `uninstall_app` |
| `file_manager_state` | — | `FileManagerState` | `file_manager_state` |
| `list_directory` | `{ path }` | `FileEntry[]` | `list_directory` |
| `create_directory` | `{ path }` | `void` | `create_directory` |
| `delete_path` | `{ path }` | `void` | `delete_path` |
| `upload_file` | `{ deviceDir, filename, dataBase64 }` | `void` | `upload_file` |
| `download_file` | `{ devicePath }` | `FileContent` | `download_file` |

> Tüm komutlar `async`, `Result<T, AppError>` döner (frontend `invokeCommand` ile yakalar).

### 8.2 Olaylar (emit/listen)

| Olay adı | Payload | Yön | Ne zaman |
|---|---|---|---|
| `apps-progress` | `AppProgress{phase,current,total,done}` | backend→frontend | uygulama listeleme/detail ilerlemesi |
| `apps-notify` | `AppNotify{level,message}` | backend→frontend | uygulama aksiyon sonucu (success/error) |
| `apps-labels` | `AppLabelUpdate{packageName,label}` | backend→frontend | arka plan etiket çözümleme (artımlı) |
| `files://progress` | `FileProgress{phase,current,total,done}` | backend→frontend | dosya transfer ilerlemesi |
| `files://notify` | `FileNotify{level,message}` | backend→frontend | dosya işlem bildirimi |

> ⚠️ **Tutarsızlık notu:** Frontend `files.ts` tipinde `FileNotify` bir `id` alanı içeriyor ama Rust `FileNotify` içermez. Frontend store `pushNotification` `Omit<FileNotify,"id">` alıp kendi `id` üretiyor — çalışıyor ama tipçi ufak bir uyumsuzluk.

---
## 9. Derleme, Çalıştırma, Test Komutları

> Proje kök dizininde çalıştırılır. Rust toolchain + pnpm gereklidir (npm ile `npm run tauri dev` çalışır, ancak Tauri `beforeDevCommand`/`beforeBuildCommand` pnpm kullandığı için pnpm kurulu olmalıdır — bkz. Bölüm 3).

| İşlem | Komut | Açıklama |
|---|---|---|
| **Dev (tam uygulama)** | `npm run tauri dev` | Vite (port 1420) + cargo run eşzamanlı; sıcak yeniden yükleme (kullanıcının kullandığı komut) |
| **Sadece frontend dev** | `npm run dev` *(veya `pnpm dev`)* | Vite standalone (backend yok — invoke’lar başarısız olur) |
| **Frontend build** | `npm run build` | `tsc && vite build` → `dist/` |
| **Production paketi** | `npm run tauri build` | `beforeBuildCommand: pnpm build` + cargo release → native bundle |
| **Rust check** | `cd src-tauri && cargo check` | hızlı derleme kontrolü |
| **Rust testleri** | `cd src-tauri && cargo test` | parser birim testleri (apps/parser, files/parser, adb/parser, device/*) |
| **Rust clippy** | `cd src-tauri && cargo clippy` | lint |
| **Rust format** | `cd src-tauri && cargo fmt` | formatting |

**İkon etiket testi (opsiyonel):** `apps/label.rs::extract_label_reads_real_apk` testi `ANDROID_APP_WIZ_TEST_APK` env değişkeni verilmiş gerçek APK yolunda çalışır; yoksa no-op geçer.

**Bağımlılıklar:** `pnpm install` *(önerilen, pnpm-lock.yaml ile uyumlu)* veya `npm install` (frontend), Cargo otomatik (ilk build’de). macOS’ta `adb` genelde `/opt/homebrew/bin/adb` veya Android SDK’dan bulunur.

---

## 10. Kurallar ve Sürüm Yönetimi

Kaynak: `.claude/CLAUDE.md`

- **Sürüm numaralandırma:** SemVer (`major.minor.patch`).
- **Her minor/major değişiklikte (yeni özellik, kırıcı, büyük refactor) 4 yer senkron güncellenir:**
  1. `CHANGELOG.md` (tarih, sürüm, değişiklikler)
  2. `src-tauri/Cargo.toml` (`version`)
  3. `src-tauri/tauri.conf.json` (`version`)
  4. `package.json` (`version`)
  5. `src/components/common/about-dialog.tsx` (gömülü changelog metni + “Version x.y.z” etiketi)
- Sürüm güncellemesi **ayrı bir commit**’te yapılır.
- **Kodlama standartları (SPEC):** production kalite, quick hack yok, gereksiz bağımlılık yok, anlamlı isimler, devasa dosya yok, küçük bileşenler/modüller, önemli fonksiyonlar dokümante, Rust+React best practice.
- **Tüm iş mantığı Rust’ta; React yalnızca sunum.** Uzun işlemler async; UI donmaz; hatalar yapısal + kullanıcı dostu; ham ADB hatası gösterilmez.
- **Performans:** hızlı açılış, düşük bellek, gereksiz re-render yok, bloklamayan thread, pahalı polling yok, uygun önbellekleme.

---

## 11. Bilinen Sorunlar, Teknik Borç ve Önemli Noktalar

### Mimari/Tasarım
- **Stub modüller:** `device/root.rs` (RootDetector), `device/security.rs`, `device/storage.rs`, `device/battery.rs`, `device/types.rs` (DeviceIdentity) — içerikleri boş/placeholder. Gerçek mantık `dashboard.rs` ve `info.rs`’da. Gelecekte refactor için ayrılmış.
- **Merkezi sürüm algılama ✅ (Faz 0):** `compat` modülü cihazın API seviyesini okur, `DeviceCapabilities` yetenek bayraklarını çıkarır ve sürüm uygun komut/strateji seçimini yönlendirir (`compat/api_level.rs`, `compat/capabilities.rs`, `compat/strategy.rs`). Önceden komutlar her sürümde aynı çalıştırılıyordu; yalnızca etiket (show-label) ve IMEI’de ad-hoc fallback vardı.
- **Çoklu cihaz desteklenmez:** `select_device` ilk Connected’ı seçer; `MultipleDevices` durumunda işlem yapılmaz (SPEC v1.0 kapsamı dışı).
- **Theme kalıcı değil:** `ui-store` theme reload’da dark’a sıfırlanır (localStorage yok).
- **Yönlendirme react-router değil:** `ui-store.activePageId` + switch. Basit, sayfa durumu store’larda.

### Sürüm Duyarlı Somut Sorunlar (Android 7+ bağlamı)
> Faz 0–6 ile çözülenler işaretlendi; kalanlar bu bağlamda izlenir.
- **F1 — Etiket çözümleme ✅ (Faz 1):** `pm list packages --show-label` yalnızca API 30+ (Android 11+). API 24–29'da strateji `dumpsys applicationInfo` → APK pull → `prettyPackageName` olarak değişiyor (API 24+ hepsinde çalışır).
- **F2 — IMEI ✅ (Faz 3):** API 29+ root'suzda shell IMEI servisleri (`dumpsys iphonesubinfo` / `service call iphonesubinfo`) izin reddi; gizlilik kısıtı. Çözüm: root gerektirmeyen OEM getprop prop'ları her sürümde okunur; yalnızca shell binder/dumpsys atlanır.
- **F3 — `pm clear --cache-only` ✅ (Faz 2 + emülatör bulgusu):** API ≤33'te probe ile doğrulanır (gerçek pakette çalışır); API 34+ (Android 14+) komut shell'de **asılı kalıyor** (INTERNAL_DELETE_CACHE_FILES) → probe hiç çalıştırılmaz, capability `false`, root varsa `rm -rf /data/data/<pkg>/cache` fallback'i kullanılır. `ANDROID_VERSION_UYUMLULUK_RAPORU.md` §7.2.
- **F5 — `dumpsys package` parser ✅ (Faz 4):** çıktı formatı sürümlere/OEM'lere göre değişiyor; çok-formatlı parser + fixture testleri ile sağlamlaştırıldı.
- **F6 — Depolama kökleri ✅ (Faz 5):** statik `/sdcard`+`/storage/emulated/0` yerine `mount` çıktısından dinamik `/storage/*` ve `/mnt/*` kökleri (adoptable SD/OTG dahil); root'suz erişim `is_allowed` ile genişletildi.
- **Yeni bulgu — File manager boşluklu path'ler ✅:** shell'e gömülen path'ler (`ls -laL`, `rm -rf`, `mkdir -p`) `shell_quote` ile tırnaklanıyor; boşluklu dosya adları artık silinebiliyor (API 24–35 doğrulandı).
- **Yeni bulgu — GSI/Samsung IMEI `service call` imzası ✅:** root'lu cihazlarda imzasız `service call iphonesubinfo 1` → `fffffffc` (hata); doğru imza `s16 <callingPackage> i32 <subId>` (ör. `s16 com.android.phone i32 0`). Phh-Treble GSI'lı Samsung tablette (SM-T517, API 32) IMEI yalnızca bu imzayla okunuyor — getprop/dumpsys boş. `parse_service_call_imei` parcel başlık word'lerini (`00000000`/`0000000f`) atlayacak şekilde güncellendi.
- **Yeni özellik — Device Info canlı CPU/RAM kullanımı ✅:** `get_device_usage` komutu `/proc/stat` delta'sından CPU yüzdesi (0.2s arayla iki örnek, per-core satırları yok sayılır) + `/proc/meminfo`'dan RAM döndürür; Device Info sayfası 5 sn'de bir yeniler. Statik bilgi sayfayı yeniden yüklemeye gerek kalmadan güncellenir.
- **Yeni bulgu — API 29+ root'suz IMEI OEM bağımlı (regression fix) ✅:** AOSP, `service call iphonesubinfo`'yu API 29+ shell kullanıcısına bloklar ama OnePlus/OxygenOS (API 31, root'suz) IMEI'yi döndürüyor. `read_imeis` tüm kaynakları her cihazda dener (`run_allow_failure` kısıtlı cihazlarda sessizce başarısız olur); `imei_readable` capability sabit `true`. Sorunsuz sürüm `0dbe440` davranışı geri getirildi.

### İnce tutarsızlıklar
- `FileNotify` frontend tipinde `id` alanı var, Rust’ta yok (store kendi id üretiyor — çalışıyor).
- `apps-notify` olay adında `://` yok ama `files://notify`/`files://progress`’te var — tutarsız isimlendirme (kasıtlı görünmüyor ama çalışıyor).
- `app-dialog.tsx`’te `onAction` prop tanımlı ama kullanılmıyor (`runAction` doğrudan `enqueue` çağırır).
- `device-info-page.tsx` loading dalı `h-full overflow-auto p-6` sarmalayıcısı kullanmıyor (diğer sayfalar kullanıyor) — küçük görsel tutarsızlık.
- `apk_size_bytes` hep `0` geliyor (backend hiç doldurmuyor) — boyut gösterimi yok.
- `icon` hep `None` (backend ikon çözümlemeyi devre dışı bıraktığı için) — tüm ikonlar fallback emerald Smartphone ikonu.

---

## 12. Aktif Çalışma Bağlamı (Android Sürüm Uyumluluğu)

Kullanıcının talebi: **uygulamanın Android 7+ (API 24+) tüm sürümlerde, her sürüme uygun komutlarla sorunsuz çalışması.**

- Detaylı analiz, plan ve sonuçlar: **`ANDROID_VERSION_UYUMLULUK_RAPORU.md`** (aynı dizinde).
- **Durum: TAMAMLANDI (Faz 0–6).** `compat` modülü (API seviyesi tespit+cache → `DeviceCapabilities` yetenek bayrakları → sürüm uygun strateji) uygulandı ve emülatör matrisi ile doğrulandı:
  - `compat/api_level.rs`, `compat/capabilities.rs`, `compat/strategy.rs`.
  - Emülatör matrisi: API 24/26/29/30/31/33/34/35 (Android 7.0 → 15) — `scripts/smoke_matrix.sh`. 8/8 API'de core işlevler çalışıyor.
  - Bilinen sürüm farkları (kodda ele alındı):
    - Etiket: `--show-label` yalnızca API 30+ → `dumpsys applicationInfo` (API 24+) ve APK pull stratejileri.
    - IMEI: API 29+ root'suzda shell IMEI servisleri izinli değil → getprop OEM prop'ları her sürümde okunur.
    - Cache: API 34+ (Android 14+) `pm clear --cache-only` shell'de asılıyor → probe atlanır, capability false, root fallback.
    - File manager: boşluklu/özel karakterli path'ler `shell_quote` ile tırnaklanır.
- **Güvenli geri dönüş noktası:** `0dbe440` (*“sorunsuz sürüm, fork öncesi”*). `git reset --hard 0dbe440`.
- **Kalan adım:** Gerçek cihaz matrisi (7.3) — MIUI/OneUI/stock OEM çeşitliliği root'lu/root'suz senaryolarla doğrulaması henüz yapılmadı (kullanıcının Redmi Note 9 Pro'su MIUI root'suz olarak temel doğrulamadan geçti).

---

## 13. Hızlı Başlangıç Rehberi (Yapay Zeka için)

Bu projede çalışmaya başlayan bir yapay zeka için önerilen adımlar:

1. **Önce şunu kavrayın:** Bu bir masaüstü uygulaması; Android cihazı ADB ile yönetir. “Android sürümü” = hedef cihazın sürümü, uygulamanın kendi platformu değil.
2. **Mimari özet:** Frontend (React/Zustand) `invoke` ile Rust (Tauri) komutlarını çağırır; Rust `adb` shell komutları çalıştırır, parse eder, sonuçları serde ile JSON’a çevirir. Olaylar (`emit`/`listen`) ilerleme/bildirim için.
3. **Kod nerede:** İş mantığı = `src-tauri/src/` (Rust). Sunum = `src/` (React). IPC köprüsü = `commands/mod.rs` ↔ `services/tauri-commands.ts`.
4. **Bir özellik eklemek için:**
   - Rust: tip tanımla (`types.rs`) → iş mantığı (ilgili modül) → `AdbClient` metodu (`client.rs`) → `#[tauri::command]` (`commands/mod.rs`) → `lib.rs` `invoke_handler`’a kayıt.
   - Frontend: tip (`types/*.ts`) → servis (`tauri-commands.ts`) → store (`stores/*.ts`) → bileşen/sayfa.
   - İki tarafı da güncelle; serde rename_all=camelCase ↔ TS camelCase uyumu.
5. **Çalıştır:** `npm run tauri dev` (pnpm kurulu olmalı — Tauri `beforeDevCommand: pnpm dev` kullanır). Test: `cd src-tauri && cargo test`. Sürüm değişikliğinde 5 dosyayı senkron güncelle (Bkz. Bölüm 10).
6. **Dikkat:** Sürüme duyarlı ADB komutları için `ANDROID_VERSION_UYUMLULUK_RAPORU.md`’yi okuyun. Ham ADB hatasını kullanıcıya göstermeyin; `AppError` ile sarmalayın. UI’yı bloklamayın (async).
7. **Geri dönüş:** sorun çıkarsa `git reset --hard 0dbe440`.

---

*Bu doküman, tüm kaynak kodu, SPEC.md, PLAN.md, CHANGELOG.md, .claude/CLAUDE.md ve Android 12 test logları okunarak hazırlanmıştır. Kodda değişiklik yaptıkça bu dokümanı güncellemek faydalı olacaktır.*
