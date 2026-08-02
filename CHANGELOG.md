# Changelog

## [1.2.0] — 2026-08-02

### Added
- **Kablosuz ADB bağlantısı** — uygulama içinden `adb connect`/`adb pair` ile Wi-Fi üzerinden cihaz bağlama. Yeni `connect_dialog`'ta USB tarama + kablosuz `Connect` (IP:port) ve `Pair` (6 haneli kod) akışları.
- **Cihaz seçici** — bağlı birden fazla ADB kaydı (örn. aynı cihazın USB + wireless görünümü) olduğunda toolbar'daki dropdown ile aktif cihaz seçimi. Seçim `adb_settings.json`'a kalıcı olarak kaydedilir; `resolve_target` seçili cihazın state'ine göre çalışır (çoklu cihazda da seçilenle işlem yapılabilir).
- **Toolbar ik� tooltipleri** — tüm ikonlara hover bilgisi (1.5s gecikmeli, temaya uygun balon); ikonlar büyütüldü (h-4→h-5).
- **Hata yakalayıcılar** — `ErrorBoundary` + global uncaught error/rejection yakalayıcı: Runtime hatası beyaz ekran yerine kırmızı ekranda mesaj/stack gösterir.
- **Connect dialogu otomatik açılış** — uygulama açılışında cihaz bağlı değilse dialog kendiliğinden açılır.
- **Pair→Connect akış iyileştirmesi** — dialog açıldığında cihaz bağlı değilse **Pair**, bağlıysa **Connect** sekmesi varsayılan gelir. Pair başarılı ama cihaz bağlı değilse Connect sekmesine geçerken adresin **IP kısmını** otomatik doldurur (sadece bağlantı portu girilir).
- **Otomatik ADB durum izleme** — uygulama her 5 saniyede bir ADB durumunu sessizce kontrol eder; cihaz koptuğunda dashboard/device info dahil tüm sayfalar otomatik olarak güncel boş/hata durumuna geçer.

### Fixed
- **Aynı cihazın çoklu ADB kaydı** — aynı fiziksel cihaz `adb` listesinde hem IP:port hem mDNS (`adb-<serial>._adb-tls-connect._tcp`) görünür ve aynı `model:device` bunları taşır; artık iki ayrı kayıt "Multiple devices" olarak sayılmaz, tek cihaz olarak `Connected` gösterilir.
- **`adb connect` sonrası cihaz görünmezliği** — connect başarılı olduğunda cihaz `adb devices` listesine gecikmeli eklenebilir; 12×300ms poll ile cihaz görünene kadar beklenir.
- **App/File manager kopunca eski veri tutma** — cihaz bağlantısı kopmuşken `status` "ready" kalsa bile `connected=false` olduğu an "No Android device connected" boş ekranı gösterilir.
- **Boş/beyaz ekran** — `DeviceSelector`'daki zustand selector (her çağrıda yeni dizi döndüren `?? []`) React `useSyncExternalStore` sonsuz döngüsüne yol açıyordu; stable reference selector ile düzeltildi.
- **vite dev sunucusu boş ekran** — `server.host: "0.0.0.0"` eklendi; tauri dev'in IPv6-only bind nedeniyle frontend'e bağlanamaması giderildi.
- **Dashboard bağlantı sonrası güncelleme** — ADB bağlantı durumu değişince dashboard yeniden yüklenir; "Multiple devices connected" boş ekranı eklendi.
- **Bağlantı kopunca gerçek bilgi** — App/File manager ADB bağlantısını dinler; disconnect olunca "No Android device connected" gösterir (eski veriyi tutmaz).
- **Tauri command argüman eşleşme** — `host_port`/`pairing_code` → Tauri'nin beklediği `hostPort`/`pairingCode`; Connect dialogu `instanceof Error` yerine `AppError.message`'ı gösterir + pair başarı sonrası otomatik kapanır.
- **Ayarlar koruması** — `set_custom_path`/`clear_custom_path` mevcut `selected_device_serial`'i sıfırlamaz.

## [1.1.0] — 2026-08-01

### Added
- **Android 7 (API 24) desteği** — minimum desteklenen sürüm Android 8'den (API 26) Android 7'ye indirildi.
- **`compat` uyumluluk katmanı** — merkezi Android sürüm algılama ve yetenek tespiti. Mevcut dağınık ad-hoc fallback'lerin yerine tek karar noktası:
  - `AndroidApiLevel` (`ro.build.version.sdk` tespiti + sürüm kapıları: `supports_show_label` API 30+, `imei_shell_blocked` API 29+).
  - `DeviceCapabilities` (api level, android release, root, `supports_show_label`, `supports_cache_only_clear` [runtime `pm help` yoklaması], `imei_readable`, `storage_roots`).
  - `LabelStrategy` iskeleti (Faz 1 etiket çözümleme için sıralı strateji listesi: ShowLabel / DumpsysApplicationInfo / ApkPull / PrettyPackageName).
- **`get_device_capabilities` komutu** — frontend bağlantı kurunca bir kez çağırır; `adb-store` capabilities'ı önbelleğe alır. Connected değilse atlanır, hata durumunda null'a düşer (UI grasiyel degrades).
- **Faz 1 — sürüm bazlı etiket çözümleme stratejisi.** `label_resolution_task` artık capability'ye göre sıralı stratejileri deniyor (önceden her zaman `--show-label` ile başlıyordu):
  - `ShowLabel` — API 30+; çıktı boşsa veya `Unknown option` dönerse sessizce atlanır (Redmi/GApps treble cihazında gözlemlendi).
  - `DumpsysApplicationInfo` — `dumpsys package` içinden `applicationInfo{...label=...}` çözümlemesi `read()`'de zaten uygulanıyor (Android 7–10'un birincil kaynağı).
  - `ApkPull` — launcher paketlerinin APK'sını pull edip `extract_label` ile etiket çıkarır; root gerektirmez, launcher alt kümesiyle sınırlıdır (ucuz alt küme). `cmd package query-activities` ile keşfedilir.
  - `PrettyPackageName` — son çare, frontend'te.
- **Parser fixture kütüphanesi** (`src-tauri/tests/fixtures/`) — her Android sürümü için örnek ADB çıktıları: `dumpsys_package_api24/26/28/30/31.txt`, `pm_list_show_label_api31.txt`. Parser bu fixture'larla test edilir (ayrı satır label, applicationInfo inline label, quoted label, `0x`-resource label atlama, show-label boş/nümerik).
- **Faz 2 — güvenli cache temizleme.** `pm clear --cache-only` desteği `supports_cache_only_clear` capability'sine bağlandı (R2 riski):
  - Destek varsa: `pm clear --cache-only <pkg>`.
  - Destek yoksa + root varsa: güvenli alternatif `su -c rm -rf /data/data/<pkg>/cache` (yalnızca cache, asla tüm veri).
  - Destek yoksa + root yoksa: backend açık hata döndürür; frontend “Clear cache” butonunu gizler (capability tabanlı).
- **Faz 3 — IMEI sürüm + root stratejisi.**
  - API 29+ & root’suz: IMEI okuma komutları hiç çalıştırılmaz (hız + log gürültüsü); UI “Not readable on this Android version” gösterir.
  - API 29+ & root’lu: önce `su -c service call iphonesubinfo`, sonra mevcut fallback’ler.
  - OEM prop listesi genişletildi (`ro.vendor.ril.imei`).
- **Faz 4 — `dumpsys package` parser sağlamlaştırma.** Çok-formatlı desenler (`applicationInfo:`/`versionName:`/`versionCode:`/`firstInstallTime:` colon formları; `versionCode=` içinde `minSdk/targetSdk` gürültüsü) + bozuk/eksik çıktıya dayanıklılık testleri; `dumpsys_package_api31_colon.txt` fixture’ı eklendi.
- **Faz 5 — dosya yöneticisi sürüm dayanıklılığı.**
  - `DeviceCapabilities::detect_storage_roots` — `mount` çıktısından `/storage/*` ve `/mnt/*` kökleri (adoptable SD/OTG dahil); statik `default_storage_roots` fallback. `file_manager_state` capability’yi kullanır, `roots()` listesi artık statik değil.
  - `is_allowed` genişletildi — root’suz dinamik mount köklerine erişim (`is_storage_mount` → `is_user_mount`); browser.rs testleri.
  - `push_error_message`/`pull_error_message` — push/pull hataları root/izin bağlamında kişiselleştirildi (Permission denied → “system-protected partition, root gerekebilir”; read-only / no-space ayrışımı). Upload artık `run_allow_failure` kullanıyor.
  - `df -k /data` format alternatifi — başlıksız (busybox/eski) `df` çıktısı da parse edilir; dashboard + device info `skip(1)` kaldırıldı, headerless test eklendi.
  - `ls_sdcard.txt` fixture’ı — ISO + month-name tarih karışımı, symlink, boşluklu dosya adı parse doğrulaması.
- **Faz 6 — hata mesajları + UI capability entegrasyonu.**
  - `run_pm_clear` (clear data) hatalarına sürüm bağlamı: `android_version_context` tek `getprop` ile “This may be caused by Android <release> (API <level>) behavior.” ekler (başarısızlıkta boş, testli).
  - `app-dialog`: `pm clear --cache-only` desteklenmeyen + root yoksa “Clear cache” gizlenmek yerine **disabled + tooltip** (neden açıklamasıyla). `ActionButton` `disabled`/`hint` desteği.
  - Dashboard: yeni “Compatibility” SummaryCard — Android sürümü/API + app labels/cache-only/IMEI capability durumu.
  - Device Info: yeni “Supported Features” InfoCard — aynı capability özeti + storage roots.
  - **`supports_cache_only_clear` tespit düzeltmesi:** `pm help` metin taraması yerine var olmayan paketle zararsız runtime probe (`pm clear --cache-only com.android.doesnotexist.cacheprobe`) — flag tanınıyorsa “not found”, tanınmıyorsa “Unknown option”. `pm help` bazı sürümlerde bayrağı listelemediği için önceki tarama yanlış `false` dönüp “Clear cache” özelliğini gizliyordu.
- **Faz 3 fix — MIUI getprop IMEI fallback'i:** `read_imeis` API 29+ & root'suzda tüm komutları atlıyordu; root gerektirmeyen OEM prop'ları (`ro.ril.miui.imei0/1`, `persist.radio.imei1/2`, `ro.vendor.ril.imei`) her sürümde çalıştırılır hale getirildi (yalnızca shell binder/dumpsys kısıtı korunuyor). `imei_readable` capability'si de getprop kaynağı varlığını dikkate alıyor.
- **Faz 6 fix — “Clear cache” butonu her zaman aktif:** capability `supports_cache_only_clear` artık butonu devre dışı bırakmıyor; yalnızca tooltip olarak bilgi veriyor (root'suz MIUI gibi cihazlarda `pm clear` engelliyse gerçek SecurityException hatası gösterilir). Sorunsuz sürüm (`0dbe440`) davranışına dönüldü.
- **File manager — boşluklu/özel karakterli dosya yolları fix'i:** shell komutlarına gömülen path'ler (`ls -laL`, `rm -rf`, `mkdir -p`) artık `shell_quote` ile tırnaklanıyor. Önceden boşluklu dosya adları (`install Memz.exe.exe` gibi) komutta iki ayrı argüman sanılıp silinemiyordu; `.apk` gibi boşluksuz adlar çalışıyordu.
- **Android 14+ (API 34+) `pm clear --cache-only` uyumluluğu:** Emülatör matrisi (7.2) API 34/35'te `pm clear --cache-only`'nin `INTERNAL_DELETE_CACHE_FILES` izni yüzünden shell'de **asılı kaldığını** gösterdi. `detect_cache_only_support` API 34+'ta probe'u hiç çalıştırmıyor (capability `false`), böylece uygulama asla takılmıyor; root varsa fallback devreye giriyor. API 33 ve altı (Android 13-) için probe + `Failed` çıktı sınıflandırmasıyla `--cache-only` destekliyor.
- **Emülatör matrisi tamamlandı (`scripts/smoke_matrix.sh`):** API 24/26/29/30/31/33/34/35 (Android 7.0 → 15) üzerinde backend komutlarının birebir duman testi. 8/8 API'de core işlevler (dashboard, device info, app manager, file manager — boşluklu path'ler dahil) PASS; tek istisna API 34+ clear-cache asılması (capability ile ele alındı). Ayrıntı: `ANDROID_VERSION_UYUMLULUK_RAPORU.md` §7.2.
- compat modülü için birim testler (API seviyesi eşlemesi, strateji sıralaması, getprop/storage parser'ları).
- **GSI/Samsung tablet IMEI okuma fix'i:** `service call iphonesubinfo` root'ta **doğru imzayla** (`s16 <callingPackage> i32 <subId>`) çağrılıyor — imzasız çağrı `fffffffc` döndürüp IMEI'yi gizliyordu. Phh-Treble GSI'lı Samsung tablette (SM-T517) IMEI artık okunuyor (`356252100114948`, Luhn geçerli). `parse_service_call_imei` parcel başlık/uzunluk/terminatör word'lerini (`00000000`, `0000000f`) sıfır-sonlandırma sanmak yerine atlıyor; GSI parcel formatı (`0x00000000: ...` satırları) için test eklendi.
- **Device Info — canlı CPU/RAM kullanımı:** yeni `get_device_usage` komutu `/proc/stat`'ı 0.2s arayla iki kez örnekleyip CPU yüzdesi, `/proc/meminfo`'dan RAM kullanımı döndürür. Device Info sayfası hazır olunca 5 sn'de bir yeniler; CPU kartına "Usage" barı eklendi, RAM kartı canlı veriyle güncellenir (statik `info.ram` yerine). `parse_cpu_usage` delta hesabı (per-core `cpuN` satırları yok sayılır) + frontend `DeviceUsage` tipi/testleri.
- **IMEI regression fix (OnePlus/OxygenOS root'suz):** Faz 3 fix'i API 29+ root'suzda `service call iphonesubinfo`'yu **hiç çalıştırmıyordu** — AOSP'da shell kullanıcısı için bloklandığı varsayımıyla. Ancak bazı OEM'ler bu kısıtlamayı uygulamıyor (OnePlus Nord AC2001, API 31: root'suz IMEI dönüyor). `read_imeis` artık tüm kaynakları her cihazda deniyor (`run_allow_failure` sessizce başarısız olanları yutuyor) — sorunsuz sürüm `0dbe440` davranışına dönüldü. `imei_readable` capability `true` sabitlendi (frontend "Not readable on this Android version" göstermiyor). OnePlus gerçek çıktısı için test eklendi.

### Changed
- **SPEC.md minimum Android 8 → Android 7** (API 26 → API 24).
- `adb-store` artık `capabilities: DeviceCapabilities | null` alanı içeriyor; tüm ADB state güncellemelerinde (load/refresh/reconnect/setCustomPath/clearCustomPath) connected cihaz varsa capabilities yenileniyor.

## [1.0.0] — 2026-07-14

### Added
- **IMEI support** — Device Info General section now shows IMEI numbers. Fetches via three fallback methods: `dumpsys iphonesubinfo`, `service call iphonesubinfo` (hex dump UTF-16LE decoder), and MIUI `getprop ro.ril.miui.imei*`. Dual-SIM supported.
- **Clear Cache / Clear Data separation** — App dialog now has distinct "Clear cache" (`pm clear --cache-only`) and "Clear data" (`pm clear`) buttons. Clear cache is immediate; Clear data requires confirmation.
- **SecurityException detection** — `pm clear` commands detect MIUI's permission block (SecurityException) and report it as an actionable error instead of silently succeeding.
- **Device type detection** — Dashboard detects phone vs tablet via `ro.build.characteristics` / `ro.sf.lcd_density`, shows device-type icon.
- **Accent-colored InfoCards** — `InfoCard` component accepts an `accent` prop (`violet`, `emerald`, `amber`, `sky`) for themed icon containers. Device Info page uses per-category accents.
- **File manager root-error modal** — When file manager navigation fails, shows a modal overlay with a Back button instead of replacing the page content.

### Changed
- **UI modernization (17 components)** — Sidebar, Dashboard, Device Info, App Manager, File Manager, TopToolbar, and common components redesigned with:
  - Color-coded icon containers matching sidebar page colors
  - Gradient headers, rounded corners, consistent spacing
  - Progress bars for RAM, Storage, Battery
  - InfoCard/InfoRow components replacing raw markup
- **Scroll fix (all pages)** — Dashboard, Device Info, App Manager, File Manager now use `h-full overflow-auto p-6` pattern for proper full-page scrolling.
- **Sidebar icon colors** — Dashboard (sky), Device (violet), Apps (emerald), Files (amber).
- **App Manager colors** — Toolbar, table fallback icons, and dialog header changed from primary-blue to emerald theme.
- **SummaryCard** — Icons vertically centered within card (`items-start` → `items-center`).
- **Dashboard device info cells** — Android/API/Serial values centered within their columns.

### Fixed
- **ADB uninstall** — Changed from `adb uninstall` to `pm uninstall --user 0` for system app compatibility.
- **File manager navigation race condition** — `loadState()` now triggers only on `idle` status, preventing it from overwriting navigation target.
- **File manager notification auto-dismiss** — Success/info notifications auto-dismiss after 4s.
- **App label resolution** — Uses `dumpsys package` labels with `prettyPackageName()` fallback instead of unreliable APK pull.

### Removed
- **Reinstall button** — Removed from App dialog and all backend code. The feature (pull APK → reinstall) was unreliable, especially for system apps.

## [0.1.0]

- ADB connection management (auto-detect, custom path, reconnection)
- Dashboard with device overview (battery, storage, RAM, bootloader, root)
- App Manager (list, search, filter, sort, uninstall, disable/enable, force stop)
- File Manager (browse, upload, download, delete, create directory)
- Device Info (general, Android, CPU, RAM, storage, battery, security)
- Queue system for batch app actions
- Notification system for action results
