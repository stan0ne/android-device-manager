# Kurallar

## Sürüm ve Changelog

Her **minor** ve **major** değişiklikte (yeni özellik, kırıcı değişiklik, büyük refactor):

1. `CHANGELOG.md`'yi güncelle (tarih, sürüm numarası, değişiklikler)
2. Sürüm numarasını şu dosyalarda güncelle:
   - `src-tauri/Cargo.toml`
   - `src-tauri/tauri.conf.json`
   - `package.json`
3. `src/components/common/about-dialog.tsx` içindeki changelog metnini de güncelle
4. Sürüm güncellemesini ayrı bir commit'te yap

Sürüm numaralandırması: [SemVer](https://semver.org/) — `major.minor.patch`
