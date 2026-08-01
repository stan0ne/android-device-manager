import type { ReactElement } from "react";
import { Smartphone, X } from "lucide-react";
import { useUiStore } from "@/stores/ui-store";

const changelog = `## [1.1.0] — 2026-08-01

### Added
- Android 7 (API 24) ve üzeri tüm Android sürümleri desteği — minimum sürüm Android 8'den 7'ye indirildi
- compat uyumluluk katmanı: merkezi Android sürüm algılama + DeviceCapabilities
  (api level, root, supports_show_label, supports_cache_only_clear, imei_readable, storage_roots)
- get_device_capabilities komutu + frontend adb-store entegrasyonu
- Faz 1 — sürüm bazlı etiket çözümleme stratejisi:
  ShowLabel (API 30+) → DumpsysApplicationInfo → ApkPull (launcher alt kümesi, root'suz) → PrettyPackageName
- Parser fixture kütüphanesi (tests/fixtures) + sürüm bazlı parser testleri
- Faz 2 — güvenli cache temizleme: supports_cache_only_clear capability'sine bağlı
  (destek yok + root var → su -c rm -rf cache; destek yok + root yok → buton gizli)
- Faz 3 — IMEI sürüm+root stratejisi: API 29+ root'suzda okunmaz (UI bilgisi),
  root'lu cihazda su -c binder çağrısı, OEM prop listesi genişletildi
- Faz 4 — dumpsys package parser çok-formatlı (colon formlar, versionCode gürültüsü)
  + bozuk/eksik çıktı dayanıklılık testleri
- Faz 5 — dosya yöneticisi sürüm dayanıklılığı: mount'tan dinamik storage kökleri
  (adoptable SD/OTG), push/pull hataları root/izin bağlamında kişiselleştirme,
  başlıksız (busybox) df parse, ls_parse fixture + testler
- Faz 6 — hata mesajları + UI capability entegrasyonu: clear data hatalarına
  Android sürüm bağlamı, desteklenmeyen "Clear cache" disabled + tooltip,
  Dashboard "Compatibility" + Device Info "Supported Features" özet kartları
- Faz 3 fix — MIUI getprop IMEI fallback'i API 29+ root'suzda da çalışıyor
- Faz 6 fix — "Clear cache" butonu her zaman aktif (capability yalnızca tooltip)
- File manager — boşluklu/özel karakterli dosya yolları fix'i (shell_quote)
- Android 14+ (API 34+) uyumluluğu: pm clear --cache-only asılması ele alındı,
  probe atlanır; emülatör matrisi (API 24→35) tamamlandı — scripts/smoke_matrix.sh

### Changed
- SPEC minimum Android 8 → Android 7
- adb-store capabilities alanı ekledi; tüm state güncellemelerinde yenilenir

## [1.0.0] — 2026-07-14

### Added
- IMEI support — Device Info now shows IMEI numbers (dumpsys/service call/MIUI getprop fallback)
- Clear Cache / Clear Data separation with distinct buttons and confirmation
- SecurityException detection for MIUI's blocked pm clear commands
- Device type detection (phone/tablet) with device-type icon on dashboard
- Accent-colored InfoCards with per-category themes (violet/emerald/amber/sky)
- File manager root-error modal with Back button
- About dialog and changelog viewer

### Changed
- Full UI modernization: sidebar, dashboard, device info, app manager, file manager redesigned
  with color-coded icon containers, gradient headers, rounded corners, progress bars
- Scroll fix on all pages (h-full overflow-auto p-6 pattern)
- Sidebar icon colors per page: Dashboard (sky), Device (violet), Apps (emerald), Files (amber)
- App Manager color scheme changed from primary-blue to emerald theme
- SummaryCard icons vertically centered
- Dashboard device info cells (Android/API/Serial) centered

### Fixed
- ADB uninstall changed to pm uninstall --user 0 for system app compatibility
- File manager navigation race condition
- File manager notification auto-dismiss (4s for success/info)
- App label resolution via dumpsys labels instead of unreliable APK pull

### Removed
- Reinstall button (unreliable, especially for system apps)

## [0.1.0]
- ADB connection management, Dashboard, App Manager, File Manager, Device Info
- Queue system for batch actions, Notification system`;

export function AboutDialog(): ReactElement | null {
  const open = useUiStore((state) => state.aboutOpen);
  const setOpen = useUiStore((state) => state.setAboutOpen);

  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4" role="dialog" aria-modal="true">
      <div className="flex w-full max-w-lg flex-col overflow-hidden rounded-xl border border-border bg-card shadow-2xl">
        <header className="flex items-start gap-4 border-b border-border bg-gradient-to-r from-primary/5 to-transparent p-5">
          <div className="flex h-12 w-12 shrink-0 items-center justify-center rounded-xl bg-primary/10 text-primary dark:bg-primary/20">
            <Smartphone className="h-6 w-6" aria-hidden="true" />
          </div>
          <div className="min-w-0 flex-1">
            <h2 className="text-base font-semibold">Android Device Manager Professional</h2>
            <p className="mt-0.5 text-xs text-muted-foreground">Version 1.1.0</p>
          </div>
          <button
            aria-label="Close"
            className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground"
            onClick={() => setOpen(false)}
            type="button"
          >
            <X className="h-4 w-4" aria-hidden="true" />
          </button>
        </header>
        <div className="space-y-4 p-5">
          <p className="text-sm text-muted-foreground">
            A desktop ADB tool for managing Android devices — browse apps, explore files,
            view device info, and perform debloating operations.
          </p>
          <div>
            <h3 className="text-sm font-semibold">Changelog</h3>
            <pre className="mt-2 max-h-80 overflow-auto whitespace-pre-wrap rounded-lg bg-muted p-4 font-mono text-xs leading-relaxed text-muted-foreground">
              {changelog}
            </pre>
          </div>
        </div>
      </div>
    </div>
  );
}
