# Android Sürüm Uyumluluk Raporu ve Planı — Android 7+ (API 24+)

> **Durum:** TASLAK — onay bekliyor. Bu doküman sadece analiz ve plan içerir; uygulama kodu yazılmadı.
> **Geri dönüş noktası (kayıtlı):** `0dbe440` — *“sorunsuz sürüm, fork öncesi”*
> **Geri dönmek için:** `git reset --hard 0dbe440`

---

## 0. Yönetici Özeti

Proje bir **masaüstü uygulamasıdır** (Tauri v2 + Rust backend + React frontend) ve **ADB üzerinden bağlı Android cihazları yönetir**. Bu yüzden rapordaki “Android sürümü”, uygulamanın çalıştığı işletim sistemi değil, **ADB ile yönetilen hedef cihazın Android sürümüdür**. Uygulamanın kendisi Windows/macOS üzerinde çalışır.

**Mevcut durum (SPEC.md):** Minimum destek Android 8 (API 26).
**Hedef:** **Android 7 (API 24) ve üzeri — yani 7, 8, 9, 10, 11, 12, 13, 14, 15 ve bundan sonra yayınlanacak tüm üst Android sürümleri.** Bu plan sabit bir sürüm listesine değil, kalıcı bir uyumluluk katmanına dayanır: her sürümde, o sürüme uygun komutları kullanarak sorunsuz çalışma hedeflenir ve yeni sürümler ek iş olmadan kapsama girer.

**Temel bulgu:** Uygulama, cihazın API seviyesini (`ro.build.version.sdk`) **görüntüleme amacıyla** okuyor ama **davranışı dallandırmak için kullanmıyor**. ADB komutları her sürümde aynı şekilde, düz olarak çalıştırılıyor. Yalnızca iki yerde geçici (ad-hoc) fallback var: etiket (label) çözümleme ve IMEI okuma. **Merkezi bir “Android sürüm algılama + uyumluluk stratejisi” katmanı yok.** Bu, sürümler arası sorunların kök nedenidir.

**Önerilen yaklaşım:** Yeni bir `compat` (uyumluluk) modülü ekle: API seviyesini bir kez tespit et, önbellekle, ve her özellik için **sürüm uygun komut stratejisini** seç. Sürüm bazlı “ayrı fonksiyon” ihtiyacı, **capability (yetenek) bayrakları + strateji seçimi** ile—kod tekrarına düşmeden—karşılanır. Gerçekten ayrışan komutlar (ör. etiket çözümlemenin 3 farklı yöntemi) için sürüme özel fonksiyonlar yazılır.

**Kanıt:** `andro12-tauri-log.txt` / `andro12-tauri-log2.txt` (Android 12, API 31 test logları), etiket çözümlemenin **Android 12’de bile** tam çalışmadığını gösteriyor: 620+ uygulama için `--show-label` boş dönüyor, APK pull çoğunlukla “Permission denied” veya timeout ile başarısız oluyor.

---

## 1. Proje ve Kapsam Tanımı

- **Teknoloji:** Rust + Tokio + Tauri v2 (backend) | React + TS + Vite + Tailwind + Zustand (frontend).
- **Çalışma ortamı:** Windows, macOS (masaüstü).
- **İletişim:** Sadece ADB (`adb shell`, `adb push/pull`, `pm`, `am`, `dumpsys`, `getprop`, `service call`).
- **Kapsamdaki modüller:** Dashboard, Device Info, App Manager, File Manager.
- **Android sürümü bağlamı:** Hedef cihazın `ro.build.version.release` / `ro.build.version.sdk` değerleri. Uyumluluk, cihaza gönderilen ADB komutlarının sürüme göre değişen davranışlarıyla ilgilidir. **Bu plan, Android 7 (API 24) ve üzeri tüm Android sürümlerini kapsar; minimum Android 8 kısıtı kaldırılmıştır.**

### Hedef sürüm/API matrisi

> **Kapsam:** Android 7 (API 24) **ve üzeri tüm Android sürümleri**. Aşağıdaki tablo bilinen sürümleri gösterir; bu plan 15 sonrası sürümler için de geçerlidir (yeni sürüm eklendikçe satırı tabloya işlenir).

| Android | API | Not |
|---|---|---|
| 7.0–7.1 | 24–25 | Yeni minimum hedef (SPEC’teki 26’nın altına indiriliyor) |
| 8.0–8.1 | 26–27 | Mevcut SPEC minimumu |
| 9 | 28 | — |
| 10 | 29 | Scoped storage başlangıç; IMEI erişimi shell kullanıcısına kapatıldı |
| 11 | 30 | `pm list packages --show-label` kullanılabilir; scoped storage katı |
| 12 | 31–32 | `/product` gibi bölümlere shell erişimi kısıtlı (log kanıtı) |
| 13 | 33 | Bildirim izinleri, depolama izin modeli değişti |
| 14 | 34 | — |
| 15 | 35 | — |
| 16+ | 36+ | Yeni sürümler; bu planın kalıcı katmanı kapsamında, ek iş olmadan hedeflenir |

---

## 2. Mevcut Durum Analizi (As-Is)

### 2.1 ADB komutlarının kullanıldığı yerler (dosya:fonksiyon)

| Dosya | Komut(lar) | Amaç |
|---|---|---|
| `adb/client.rs` | `adb version`, `adb devices -l`, `adb reconnect` | Keşif/bağlantı |
| `adb/discovery.rs` | (host) adb yolu tespiti | — |
| `device/dashboard.rs` | `getprop`, `df -k /data`, `cat /proc/meminfo`, `dumpsys battery`, `su -c id -u` | Dashboard özet |
| `device/info.rs` | `getprop`, `uname -r`, `cat /proc/meminfo`, `df -k /data`, `dumpsys battery`, `getenforce`, `su -c id -u`, `dumpsys iphonesubinfo`, `service call iphonesubinfo 1/2`, `getprop ro.ril.miui.imei*` | Device Info + IMEI |
| `apps/list.rs` | `pm list packages -f`, `pm list packages -s`, `pm list packages -d`, `dumpsys package packages`, `pm list packages --show-label` | Uygulama listesi + etiket |
| `apps/actions.rs` | `pm enable --user 0`, `pm disable-user --user 0`, `am force-stop`, `pm clear`, `pm clear --cache-only`, `pm uninstall --user 0` | Uygulama aksiyonları |
| `apps/label.rs` | (host) APK → AndroidManifest.xml + resources.arsc çözümleme | Etiket çıkarma |
| `apps/icon.rs` | (host) APK → ic_launcher PNG → base64 | İkon çıkarma |
| `files/browser.rs` | `ls -laL <path>` | Dizin listeleme |
| `files/actions.rs` | `mkdir -p`, `rm -rf`, `su -c id -u` | Dosya aksiyonları + root tespiti |
| `files/transfer.rs` | `adb push`, `adb pull` | Yükleme/indirme |

### 2.2 Mevcut fallback’ler (ad-hoc)

- **Etiket:** `--show-label` (API 30+) denenir → boşsa APK pull + `extract_label` (devre dışı bırakıldı) → frontend `prettyPackageName` fallback’i. **Android <11’de gerçek etiket hiç alınmaz.**
- **IMEI:** `dumpsys iphonesubinfo` → `service call iphonesubinfo 1/2` → `getprop ro.ril.miui.imei*`. **Android 10+ shell kullanıcısında ilk ikisi engelli.**

### 2.3 Mimari boşluk

- API seviyesi okunuyor (Dashboard/Device Info’daki `ro.build.version.sdk`) ama **komut seçimine etki etmiyor.**
- Sürüm algılama, özellik kapasite tespiti ve strateji seçimi için **merkezi bir modül yok.**

---

## 3. Sürüm Duyarlılık Denetimi (Komut Bazında)

> Risk seviyeleri: ✅ Düşük (7–15 tutarlı) | ⚠️ Orta (bazı sürümlerde fark/çökme) | 🔴 Yüksek (sürümde çalışmıyor/veri yanlış)

| Komut | Android 7–9 (24–28) | Android 10–12 (29–32) | Android 13–15 (33–35) | Risk | Aksiyon |
|---|---|---|---|---|---|
| `getprop` | ✅ | ✅ | ✅ | ✅ | — |
| `dumpsys battery` | ✅ | ✅ | ✅ | ✅ | — |
| `df -k /data` | ✅ (toybox) | ✅ | ✅ | ⚠️ | Çıktı format doğrulaması + alternatif `df` |
| `cat /proc/meminfo` (`MemAvailable`) | ✅ (Linux 3.14+) | ✅ | ✅ | ✅ | `MemFree` fallback zaten var |
| `pm list packages -f/-s/-d` | ✅ | ✅ | ✅ | ✅ | — |
| `pm list packages --show-label` | 🔴 yok (API<30) | ⚠️ 30+ var, 31’de bile boş dönebiliyor (log) | ✅ | 🔴 | Sürüm stratejisi + alternatif etiket yöntemi |
| `dumpsys package packages` (parser) | ⚠️ format farkı | ⚠️ format farkı | ⚠️ format farkı | ⚠️ | Çok-formatlı sağlam parser + fixture test |
| `pm enable --user 0` | ✅ | ✅ | ✅ | ✅ | — |
| `pm disable-user --user 0` | ✅ | ✅ | ✅ | ✅ | — |
| `pm uninstall --user 0` | ✅ | ✅ | ✅ | ✅ | — |
| `am force-stop` | ✅ | ✅ | ✅ | ✅ | — |
| `pm clear` | ✅ | ✅ | ✅ | ✅ | — |
| `pm clear --cache-only` | 🔴 bayrak yok olabilir | ⚠️ sürüme/OEM’e göre | ⚠️ | 🔴 | **Doğrulanmalı**; yoksa `pm clear` + root bazlı cache temizliği |
| `ls -laL` | ✅ | ✅ | ✅ | ⚠️ | `-L` davranışı; güvenli parse |
| `mkdir -p` / `rm -rf` | ✅ | ✅ | ✅ | ✅ | — |
| `adb push/pull` | ✅ | ⚠️ `/product`,`/data/app` erişim kısıtı (log) | ⚠️ | ⚠️ | Hata mesajı + yetki/ root farkındalığı |
| `su -c id -u` (root tespit) | ✅ | ✅ | ✅ | ✅ | — |
| `dumpsys iphonesubinfo` (IMEI) | ✅ | 🔴 shell engelli (API 29+) | 🔴 | 🔴 | Sürüm+root stratejisi; yoksa grasiyel “kullanılamıyor” |
| `service call iphonesubinfo` (IMEI) | ✅ | 🔴 izin reddi | 🔴 | 🔴 | Aynı |
| `getprop ro.ril.miui.imei*` (IMEI) | ⚠️ MIUI özel | ⚠️ MIUI özel | ⚠️ | ⚠️ | OEM prop tespiti genişletilebilir |
| `getenforce` | ✅ | ✅ | ✅ | ✅ | — |
| `ro.boot.flash.locked` / `vbmeta.device_state` | ✅ / 🔴(9+) | ✅ / ✅ | ✅ / ✅ | ✅ | flash.locked öncelikli, zaten öyle |

---
## 4. Tespit Edilen Sorunlar (Kanıtlarla)

### F1 — Etiket (label) çözümleme Android <11’de tamamen yok; 11+’da bile kırılgan 🔴
- **Kod:** `apps/list.rs::label_resolution_task` + `apps/label.rs::extract_label`.
- `pm list packages --show-label` yalnızca **API 30+** (Android 11+). API 24–29’da **gerçek etiket alınamaz**, tüm uygulamalar paket adıyla (`prettyPackageName` fallback) gösterilir.
- **Log kanıtı (Android 12, API 31):** `andro12-tauri-log2.txt` satır 18–21: `--show-label command failed (exit=Some(255))` ve `620 apps need APK pull fallback`. APK pull ise `Permission denied` (`/product/overlay/*.apk`) ve timeout (`/data/app/.../base.apk`) ile başarısız. `extract_label returned None` için 18+ örnek.
- **Sonuç:** Etiket çözümleme, sürüm farkı gözetmeksizin güvenilir değil. Sürüm bazlı, çok katmanlı bir strateji gerek (Bkz. Faz 1).

### F2 — IMEI Android 10+ (API 29+) root’suz erişilemiyor 🔴 (Android kısıtı)
- **Kod:** `device/info.rs::read_imeis` (3 fallback).
- `dumpsys iphonesubinfo` ve `service call iphonesubinfo`, Android 10’dan itibaren shell kullanıcısına `READ_PRIVILEGED_PHONE_STATE` verilmediği için **izin reddi** döner. Bu Android’in tasarım kararı; uygulama hatası değil.
- **Aksiyon:** Sürüm + root durumuna göre strateji; 10+ root’suz cihazda UI’da “Bu Android sürümünde IMEI ADB üzerinden okunamıyor” grasiyel bilgilendirmesi.

### F3 — `pm clear --cache-only` bayrağının sürüm/OEM desteği belirsiz 🔴
- **Kod:** `apps/actions.rs::clear_cache` (satır 132).
- `--cache-only` bayrağı standart AOSP’de her sürümde bulunmayabilir; bazı OEM’lerde farklı davranır. Yanlış sürümde komut ya hata verir ya da **yanlışlıkla tüm veriyi siler.**
- **Aksiyon:** Her hedef sürümde komutun yardım çıktısı (`pm help` / deneme) ile desteklenip desteklenmediği **doğrulanmalı**; destek yoksa güvenli alternatif (ör. root varsa `rm -rf /data/data/<pkg>/cache`, yoksa özellik devre dışı).
- **Gerçek cihaz gözlemi (joyeuse/Redmi Note 9 Pro, Android 12, root'suz):** shell kullanıcısı `pm clear` **ve** `pm clear --cache-only` için `CLEAR_APP_USER_DATA` iznine sahip değil → her ikisi de `SecurityException` döner. Yani bu cihazda cache/data temizleme root'suz **imkânsız**; capability tespiti bunu doğru yakalar (flag tanınıyor ama izin yok → `supports_cache_only_clear=false`, root yoksa UI pasif).

### F4 — Merkezi sürüm algılama / strateji katmanı yok 🔴 (kök neden)
- API seviyesi okunuyor ama davranış dallanmasında kullanılmıyor. Her özellik tek sabit komut kullanıyor.
- **Aksiyon:** `compat` modülü (Bkz. Bölüm 5).

### F5 — `dumpsys package` parser’ı kırılgan ⚠️
- **Kod:** `apps/parser.rs::parse_dumpsys_packages`.
- Çıktı formatı (`versionName=`, `firstInstallTime=`, `applicationInfo{...label=...}`) sürümlere/OEM’lere göre değişiyor. Hata fırlatmıyor (grasiyel) ama **veri eksik kalıyor** (versiyon/etiket/installed_at boş).
- **Aksiyon:** Çok-formatlı sağlam parser + sürüm bazlı fixture testleri.

### F6 — Depolama kökleri sabit; ek depolama/OTG gösterilmiyor ⚠️
- **Kod:** `files/browser.rs::roots` → yalnızca `/sdcard`, `/storage/emulated/0` (+ root ise `/`, `/system`, `/data`, `/vendor`).
- Android 7+ adoptable storage / OTG / çoklu kullanıcı depolaması gösterilmiyor.
- **Aksiyon:** `df` / `mount` / `getprop ro.vold.*` ile kökleri dinamik tespit.

### F7 — Hata mesajları sürüme özgü değil ⚠️
- Bir komut sürüm yüzünden başarısız olduğunda kullanıcı jenerik “ADB returned an error” alıyor; “bu Android sürümünde desteklenmiyor” bilgilendirmesi yok.
- **Aksiyon:** Capability bilgisini hataya ve UI’ya taşı.

---

## 5. Önerilen Mimari (To-Be)

### 5.1 Yeni `compat` modülü (Rust)

```
src-tauri/src/compat/
├── mod.rs            # pub use, modül girişi
├── api_level.rs      # AndroidApiLevel tespiti + cache (getprop ro.build.version.sdk)
├── capabilities.rs   # DeviceCapabilities struct (özellik yetenek bayrakları)
└── strategy.rs       # her özellik için sürüm uygun komut stratejisi seçimi
```

**`AndroidApiLevel`** — bir kez tespit edilip `AdbState`/`DeviceInfoState` ile frontend’e de iletilir:
```rust
pub enum AndroidApiLevel { Api(u32) }   // örn. Api(24) -> Android 7
impl AndroidApiLevel {
    pub async fn detect(runner, exec, device) -> Result<AndroidApiLevel, AppError>;
    pub fn supports_show_label(&self) -> bool { self.0 >= 30 }
    pub fn imei_via_shell_blocked(&self) -> bool { self.0 >= 29 }
    // ...
}
```

**`DeviceCapabilities`** — runtime’da belirlenen yetenekler (sürüm + root + OEM birleşimi):
```rust
pub struct DeviceCapabilities {
    pub api_level: u32,
    pub root_available: bool,
    pub supports_show_label: bool,        // api >= 30
    pub supports_cache_only_clear: bool, // runtime doğrulama
    pub imei_readable: bool,             // api < 29 || root
    pub can_read_app_labels: bool,       // strateji sonucu
    pub storage_roots: Vec<String>,      // dinamik tespit
}
```

### 5.2 Strateji seçimi (her sürüme ayrı fonksiyon — temiz şekilde)

“Her sürüm için ayrı fonksiyon” isteği, **capability bayrağı + strateji enum/trait** ile karşılanır:

```rust
pub enum LabelStrategy {
    ShowLabel,                 // API 30+ ve çıktı dolu ise
    DumpsysApplicationInfo,    // dumpsys package içindeki label (API 24+)
    ApkPullWithRoot,           // root varsa izinli bölümlerden pull
    PrettyPackageName,         // son çare: paket adı güzelleştirme
}
impl LabelStrategy {
    pub fn choose(cap: &DeviceCapabilities) -> Self { /* sürüm+root’a göre */ }
}
```

- **Gerçekten ayrışan** komutlar için sürüme özel fonksiyonlar (ör. `clear_cache_v7`, `clear_cache_modern`) yazılır; ortak kod tekrar edilmez.
- **Ayrışmayan** komutlar tek fonksiyonla kalır (kod tekrarı yok).
- `compat::capabilities` bir kez hesaplanır ve `AdbClient`/komutlara parametre olarak geçirilir.

### 5.3 Frontend entegrasyonu

- `AdbState` / `DeviceInfoState` içerisine `capabilities` alanı eklenir ve `src/types/`’a yansıtılır.
- UI, desteklenmeyen aksiyonları **devre dışı bırakır + araç ipucu** gösterir (ör. Android 10+ root’suzda IMEI satırı: “Bu sürümde okunamıyor”; `--cache-only` desteklenmeyen sürümde “Cache temizleme bu cihazda desteklenmiyor”).
- Hata mesajları capability bilgisine göre kişiselleştirilir.

---
## 6. Sürüm Bazlı Uygulama Planı (Fazlar)

### Faz 0 — Altyapı: `compat` modülü (temel)
- [x] `compat/api_level.rs`: `AndroidApiLevel::detect` (getprop ro.build.version.sdk), oturum bazlı cache.
- [x] `compat/capabilities.rs`: `DeviceCapabilities` tespiti (api + root + runtime komut yoklamaları).
- [x] `compat/strategy.rs`: strateji seçim yardımcıları.
- [x] `AdbState`/`DeviceInfoState`/`DashboardState` içine `api_level` + `capabilities` ekle; frontend tiplerine yansıt.
- [x] Komut kayıt yığını (`commands/mod.rs`) capability’yi kullanır hale getir.

### Faz 1 — Etiket çözümleme (en yüksek öncelik) 🔴
- [x] `LabelStrategy::choose` uygula.
- [x] **Strateji A — ShowLabel:** API 30+ ve çıktı dolu ise (mevcut `parse_show_label`).
- [x] **Strateji B — DumpsysApplicationInfo:** `dumpsys package packages` içinden `applicationInfo{...label=...}` çözümle (API 24+; F5 parser’ı sağlamlaştır). **Android 7–10’un birincil etiket kaynağı budur.**
- [x] **Strateji C — ApkPullWithRoot:** yalnızca root varsa ve izinli bölümlerden pull mümkünse; timeout/permission hatalarını tolere et.
- [x] **Strateji D — PrettyPackageName:** son çare (frontend’te zaten var).
- [x] Label çözümlemeyi async arka plan görevi olarak çalıştır (UI donmasın), artımlı emit et.
- [x] Fixture testleri (7/9/10/11/12 dumpsys çıktıları).

### Faz 2 — `pm` komutları (uygulama aksiyonları)
- [x] **F3 doğrulama:** her sürümde `pm clear --cache-only` destek kontrolü; `supports_cache_only_clear` capability’sini doldur. *(`detect_cache_only_support` artık `pm help` metin taraması yerine var olmayan paketle zararsız runtime probe kullanıyor: flag tanınıyorsa “not found”, tanınmıyorsa “Unknown option”. `pm help` fallback olarak duruyor. `pm help` bazı sürümlerde `--cache-only`’yu listelemediği için önceki metin taraması yanlış `false` veriyordu.)*
- [x] Destek yoksa güvenli alternatif: root varsa `rm -rf /data/data/<pkg>/cache*`; yoksa özelliği capability ile gizle. *(Backend: `clear_cache` capability’ye göre `--cache-only` → root fallback → açık hata. Frontend: buton her zaman aktif; capability yalnızca tooltip (Faz 6 fix, `0dbe440` davranışı).)*
- [x] `pm enable/disable-user/uninstall --user 0` ve `am force-stop` — sürüm 7+ tutarlı; yalnızca hata çıktılarını capability bağlamında iyileştir. *(`--user 0` API 24+ destekli, kod değişikliği gerekmez; hata mesajı iyileştirmesi Faz 6’ya bırakıldı.)*

### Faz 3 — IMEI (sürüm + root stratejisi)
- [x] API < 29: mevcut 3 fallback korunur.
- [x] API >= 29 & root yok: `imei_readable=false`; UI’da grasiyel bilgilendirme; gereksiz komut çalıştırma (hız + log gürültüsü). *(İlk sürüm `read_imeis`’i API 29+ & root’suzda tümden atlıyordu; gerçek cihaz testinde root’suz MIUI'de `ro.ril.miui.imei1` prop'unun dolu geldiği görüldü → **fix:** getprop tabanlı OEM fallback'leri her sürümde çalıştırılır; yalnızca shell binder/dumpsys yolları API 29+ & root’suzda atlanır. `imei_readable` de getprop kaynağı varlığını dikkate alır.)*
- [x] API >= 29 & root var: `su -c service call iphonesubinfo` denenebilir (opsiyonel). *(root’luda önce `su -c` binder çağrısı, sonra dumpsys/getprop fallback.)*
- [x] OEM prop listesini genişlet (Samsung `ro.vendor.*`, vb. — opsiyonel). *(`ro.vendor.ril.imei` eklendi.)*

### Faz 4 — `dumpsys package` parser sağlamlaştırma
- [x] `parse_dumpsys_packages`’ı çok-formatlı yap (versiyon/etiket/installed_at için birden fazla desen). *(`applicationInfo:` colon formu, `versionName:`/`versionCode:`/`firstInstallTime:` colon formları, `versionCode=` içindeki `minSdk/targetSdk` gürültüsü.)*
- [x] Sürüm bazlı fixture kütüphanesi kur (Bkz. Bölüm 7). *(Faz 1’de kuruldu; Faz 4’te `dumpsys_package_api31_colon.txt` eklendi.)*
- [x] Parser birim testlerini genişlet (bozuk/eksik çıktıya dayanıklılık). *(malformed/eksik header, header öncesi alan atlama, kopya alanlarda son değer, boş versionCode, colon/equals karışımı.)*

### Faz 5 — Dosya yöneticisi
- [x] `roots`’u dinamik yap: `mount` / `getprop ro.vold.*` / `df` ile depolama kökleri tespit (adoptable/OTG dahil). *(`DeviceCapabilities::detect_storage_roots` `mount` çıktısından `/storage/*` ve `/mnt/*` köklerini ekler; `file_manager_state` capability üzerinden geçer. `is_allowed` da dinamik mount köklerini kabul eder.)*
- [x] `adb push/pull` hatalarını root/izin bağlamında kişiselleştir (`/product`,`/data/app` kısıtı → açık mesaj). *(`push_error_message`/`pull_error_message`: Permission denied → “system-protected partition, root gerekebilir”; read-only / no space ayrıştırılır.)*
- [x] `ls -laL` çıktı parse güvenliğini sürümler arasında doğrula. *(`ls_sdcard.txt` fixture’ı: ISO + month-name tarih karışımı, symlink, boşluklu dosya adı.)*
- [x] `df -k /data` format alternatifi (eski/busybox `df`). *(header’sız `df` çıktısı da parse edilir; dashboard + device info parser’ları `skip(1)` kaldırıldı.)*

### Faz 6 — Hata mesajları + UI capability entegrasyonu
- [x] Her komut hatasına capability/sürüm bağlamı ekle (“Bu işlem Android <X>’te desteklenmiyor”). *(`run_pm_clear` hatalarına `android_version_context` eklendi: “This may be caused by Android <release> (API <level>) behavior.” — tek `getprop` ile, başarısızlıkta boş string, testli.)*
- [x] Frontend: desteklenmeyen aksiyonları devre dışı bırak + araç ipucu. *(`app-dialog`: `pm clear --cache-only` desteklenmeyen + root yoksa “Clear cache” butonu disabled + tooltip yapıldı. Ancak gerçek cihaz testinde root'suz MIUI'de `pm clear`'ın SecurityException verdiği doğrulandı ve kullanıcı butonun her zaman aktif kalmasını istedi — **final:** buton her zaman aktif, capability yalnızca tooltip olarak bilgi veriyor, tıklayınca gerçek sonuç (başarı veya cihazın gerçek hatası) gösteriliyor.)*
- [x] Dashboard/Device Info’da API seviyesi ve “desteklenen özellikler” özeti göster. *(Dashboard: yeni “Compatibility” SummaryCard — Android <release> (API <level>) + app labels/cache-only/IMEI durumu. Device Info: yeni “Supported Features” InfoCard — aynı capability özeti + storage roots.)*

---

## 7. Test Stratejisi

Gerçek cihazda her sürümü test etmek zor olduğundan, **üç katmanlı** yaklaşım:

### 7.1 Parser fixture kütüphanesi (birim testleri — CI’da çalışır)
- `src-tauri/tests/fixtures/` altında her Android sürümü için örnek ADB çıktıları:
  - `getprop_api24.txt`, `dumpsys_package_api26.txt`, `pm_list_show_label_api31.txt`, `dumpsys_battery.txt`, `df_api28.txt`, `ls_sdcard.txt`, vb.
- Parser’lar (`apps/parser.rs`, `files/parser.rs`, `device/*`) bu fixture’larla test edilir → **sürüm bazlı kırılma erken yakalanır.**
- `cargo test` ile otomatik; CI’ye eklenebilir.

### 7.2 Emülatör matrisi (el ile/yarı otomatik)
- AVD'ler: API 24, 26, 29, 30, 31, 33, 34, 35 (`pixel_5`, arm64-v8a google_apis, headless `-no-window -gpu swiftshader_indirect`).
- Her emülatörde duman testi scripti (`smoke_matrix.sh`): bağlantı, getprop/api-level, root yokluğu, mount, `pm help`, dumpsys-battery, df, meminfo, uname, getenforce, IMEI kaynakları, `pm list` (f/s/d), dumpsys-packages, label, `pm path`, tek paket dumpsys, force-stop, enable/disable/restore + file manager (boşluklu push/pull/rm).

| API | Android | Dashboard | Device Info | App Mgr | File Mgr (boşluklu) | `pm clear --cache-only` |
|-----|---------|-----------|-------------|---------|----------------------|--------------------------|
| 24 | 7.0 | ✅ | ✅ | ✅ | ✅ | ✅ (probe: `Failed`) |
| 26 | 8.0 | ✅ | ✅ | ✅ | ✅ | ✅ (probe: `Failed`) |
| 29 | 10 | ✅ | ✅ | ✅ | ✅ | ✅ |
| 30 | 11 | ✅ | ✅ | ✅ | ✅ | ✅ |
| 31 | 12 | ✅ | ✅ | ✅ | ✅ | ✅ |
| 33 | 13 | ✅ | ✅ | ✅ | ✅ | ✅ |
| 34 | 14 | ✅ | ✅ | ✅ | ✅ | 🔴 **hang** (INTERNAL_DELETE_CACHE_FILES) |
| 35 | 15 | ✅ | ✅ | ✅ | ✅ | 🔴 **hang** (INTERNAL_DELETE_CACHE_FILES) |

- **Bulgular:**
  - API 24/26 (Android 7/8): `pm clear --cache-only <yok paket>` → sadece `Failed` döner; flag destekleniyor (gerçek pakette `Success`). Probe'a `Failed` → `Some(true)` sınıflandırması eklendi.
  - API 34/35 (Android 14+): komut **asılı kalıyor** (logcat: *"Calling uid 2000 does not have android.permission.INTERNAL_DELETE_CACHE_FILES, silently ignoring"*). `pm clear` (flag'siz) ve `--user 0` çalışıyor. Capability detection API 34+'ta probe'u atlıyor → uygulama takılmıyor; root varsa fallback.
  - Root: tüm emülatörlerde `su` yok → root fallback'leri SKIP (gerçek cihazda kullanıcı MIUI root'suz olarak doğruladı).
  - IMEI: emülatörde dumpsys + MIUI prop'ları boş → SKIP; gerçek cihazda getprop fallback fix'i kullanıcı onayıyla çalışıyor.
  - File manager boşluklu path'ler: tüm API'lerde push/pull/mkdir/rm çalışıyor (`shell_quote` fix'i).
- Sonuç: 8/8 API'de core işlevler çalışıyor; tek fark API 34+ clear-cache davranışı (yazılımda ele alındı).

### 7.3 Gerçek cihaz matrisi (mümkün olduğunca)
- **Test cihazı 1:** `be6e3071` — Redmi Note 9 Pro (joyeuse), **MIUI 14, Android 12 (API 31), root'suz**.
  - Duman testi (`scripts/smoke_matrix.sh`): **29 PASS / 0 FAIL / 3 SKIP** (root yok → SKIP; `pm help`'te `--cache-only` listelenmiyor → SKIP; IMEI dumpsys emülatörde boş → SKIP).
  - **IMEI:** dumpsys iphonesubinfo boş/engelli (beklenen, API 29+); **getprop fallback'i çalışıyor** → `ro.ril.miui.imei1 = 861648006459162` okundu (Faz 3 fix'i gerçek cihazda doğrulandı).
  - **`pm clear --cache-only`:** MIUI `CLEAR_APP_USER_DATA` iznini engelliyor → **SecurityException** (probe dahil). `cache_only_probe_accepted` bunu `Some(false)` yapar → capability `false`, root yoksa açık hata; root varsa `rm -rf cache` fallback'i. (UI: buton aktif, tıklanınca gerçek hata — `1c960d7` kararı.)
  - **File manager:** boşluklu path'lerde mkdir/push/pull/rm tam çalışıyor (`shell_quote` fix'i doğrulandı).
  - **Capability tespiti:** API 31 + root yok + IMEI prop var → `imei_readable = true`, `supports_show_label = true`, `supports_cache_only_clear = false`.
- **Test cihazı 2:** `R52M70M6X6A` — Phh-Treble with GApps (GSI), **Android 12L (API 32), root'lu tablet**.
  - Duman testi (`scripts/smoke_matrix.sh`): **29 PASS / 0 FAIL / 3 SKIP** (root **çalışıyor** — `su -c id -u` → 0; `pm help`'te flag listelenmiyor → SKIP; IMEI prop yok → SKIP).
  - **Root kod yolları doğrulandı:** `su -c rm -rf /data/data/<pkg>/cache` → RC=0 (root cache fallback'i); root file manager `/data` erişimi → RC=0, `/system` listeleniyor (root'suz cihazda engelliydi).
  - **`pm clear --cache-only` probe:** varolmayan pakette `Failed` → `cache_only_probe_accepted` `Some(true)` → capability `true` (API 24/26 emülatör davranışıyla aynı; flag destekleniyor).
  - **IMEI:** tablet olduğundan tüm kaynaklar boş (dumpsys Parcel hatası + getprop prop'ları yok) → `imei_readable = false` (doğru — cihazda IMEI yok).
  - **Storage kökleri:** mount'tan `/mnt/phh`, `/mnt/androidwritable`, `/mnt/installer` vb. tespit ediliyor (Faz 5 dinamik kökler root'ta çalışıyor).
  - **Capability tespiti:** API 32 + root var + IMEI prop yok → `root_available=true`, `imei_readable=false`, `supports_cache_only_clear=true`, `supports_show_label=true`.
- Henüz test edilmedi: OneUI (Samsung), stock Pixel, API 24–26 gerçek cihaz (emülatörde doğrulandı).

### 7.4 Uyumluluk doğrulama matrisi (Faz 0 çıktısı)
- `compat::capabilities` her test cihazında doldurulup kaydedilir; beklenen vs. gerçek yetenek tablosu oluşturulur.
- **Kısmi tamamlandı:** Emülatör matrisi (7.2) + 2 gerçek cihaz (7.3). Beklenen vs. gerçek:
  - API 31 MIUI root'suz: `imei_readable=true` (getprop), `supports_cache_only_clear=false` (SecurityException), `root_available=false`, storage root'ları mount'tan bulunuyor.
  - API 32 GSI root'lu: `root_available=true` (root fallback'leri çalışıyor), `imei_readable=false` (tablet, IMEI yok), `supports_cache_only_clear=true` (probe `Failed` → flag destekli), storage kökleri mount'tan bulunuyor.
  - İkisi de kod yollarından doğrulanan gerçek sonuçlarla eşleşiyor.

---

## 8. Riskler ve Varsayımlar

- **R1 — Android’in kendi kısıtları (çözülemez):** IMEI (API 29+ root’suz), bazı bölümlere shell erişimi (API 31+ `/product`). Bunlar “çözüm” değil **grasiyel ele alınma** gerektirir; UI bilgilendirmesi yeterli. *(Gerçek cihazda doğrulandı: MIUI API 31 root'suzda IMEI getprop fallback'iyle okunuyor; dumpsys yolu engelli.)*
- **R2 — `pm clear --cache-only` belirsizliği:** Emülatör matrisinde doğrulandı (7.2): API ≤33'te çalışıyor, API 34+'ta asılıyor. Uygulama API 34+'ta probe'u atlayıp capability'yi `false` yapıyor; root varsa güvenli alternatif (`rm -rf /data/data/<pkg>/cache`) kullanılıyor.
- **R3 — OEM fragmanları:** MIUI/OneUI/EMUI `pm`/`dumpsys` çıktılarını bozabilir; fixture’lar çeşitli OEM’lerden toplanmalı.
- **R4 — ADB host sürümü:** Eski `adb` + yeni cihaz uyumsuzluğu olabilir; mevcut `adb version` okuması zaten var, uyarı eklenebilir.
- **R5 — “Her sürüm için ayrı fonksiyon” maliyeti:** Capability + strateji yaklaşımı, gereksiz kod tekrarını önler; yalnızca gerçekten ayrışan komutlar için sürüme özel fonksiyon yazılır.
- **Varsayım:** Tauri v2 masaüstü uygulamasının kendisi Android 7+ üzerinde çalışmaz; uyumluluk yalnızca hedef cihazın ADB arayüzüyle ilgilidir.
- **Varsayım:** SPEC’in “Fastboot/Wireless ADB vb. out of scope” kuralı korunur; bu plan yalnızca mevcut 4 modülün sürüm uyumluluğunu kapsar.

---

## 9. Görev Listesi (Özet — onay sonrası uygulanacak)

**Faz 0 (altyapı)** — `compat` modülü, API level detect+cache, `DeviceCapabilities`, state tiplerine ekleme, frontend tipleri.
**Faz 1 (etiket)** — 4 stratejili `LabelStrategy`, dumpsys-label parser, fixture testleri. **En yüksek öncelik.**
**Faz 2 (pm aksiyonları)** — `--cache-only` doğrulama + güvenli alternatif, hata mesajları.
**Faz 3 (IMEI)** — sürüm+root stratejisi, gereksiz komutları atlama, UI bilgilendirme.
**Faz 4 (dumpsys parser)** — çok-formatlı parser + fixture’lar.
**Faz 5 (dosya)** — dinamik depolama kökleri, push/pull hata mesajları, df alternatifi.
**Faz 6 (UI/hata)** — capability tabanlı devre dışı bırakma + ipuçları, sürüm bağlamlı hata mesajları.

> Her faz bitiminde: `cargo test` + `cargo check` + CHANGELOG/sürüm güncellemesi (CLAUDE.md kuralı) + ayrı commit.

---

## 10. Geri Dönüş Noktası

- **Kayıtlı güvenli nokta:** `0dbe440` — *“sorunsuz sürüm, fork öncesi”* (`fad59e8` üstünde).
- **Geri dönmek için:**
  ```bash
  git reset --hard 0dbe440
  # veya yalnızca çalışma ağacını geri almak için:
  git checkout 0dbe440 -- .
  ```
- Bu rapor ve plan dokümanı da bu commit’ten **sonra** eklendiği için, raporu koruyup sadece uygulama kodunu geri almak isterseniz ilgili faz commit’lerini revert edebilirsiniz.

---

*Hazırlayan: Cline — mevcut kod tabanı ve Android 12 test logları analizine dayanmaktadır. Sürüm bazlı komut davranışları (özellikle F3) uygulama öncesi gerçek cihaz/emülatör ile doğrulanmalıdır.*
