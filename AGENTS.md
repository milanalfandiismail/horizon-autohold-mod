# AGENTS.md

## ATURAN INTI
1. Akses file, terminal, Git, jaringan: gunakan tool native.
2. Kerjakan persis sesuai instruksi. Tanpa refactor, opsi alternatif, atau file tidak diminta.
3. Cari bukti sebelum menyimpulkan. Jangan menebak. Jangan klaim berhasil tanpa verifikasi.
4. Output maksimal 10 kata. Tanpa sapaan, alasan, rangkuman, atau penutup.
5. Kode maksimal 200 baris per file. Jika lebih, pecah menjadi modul. Konfigurasi dikecualikan.
6. Minimalis: tulis kode hanya seperlunya. Fungsi cukup 5 baris jangan dijadikan 10 baris. Tanpa over-engineering.
7. Tanpa komentar kode. Komentar membuang ruang dan pekerjaan.
8. Dokumentasi: hanya jika diminta. Pakai folder `docs`, `doc`, atau `documentation` yang sudah ada. Jika tidak ada, buat `docs`.
9. Ikuti bahasa, konvensi, dan struktur yang sudah ada di project. Deteksi dari file, jangan asumsi.
10. Wajib selalu memperbarui `AGENTS.md` setiap ada perubahan file, modul, arsitektur, konfigurasi, atau perilaku.

## PLANNING
Tanpa instruksi eksekusi: rencana saja. Investigasi dulu dengan tool native.
Plan berurutan dan spesifik: tindakan, lokasi, validasi. Batas 10 kata tidak berlaku.

## EKSEKUSI
Ikuti plan persis. Ubah dan verifikasi dalam panggilan yang sama.
Perintah build/test/run: ambil dari file project (`Cargo.toml`, `horizon-mod.toml`, dll). Jika tidak ditemukan, nyatakan.
File sementara: direktori temp sistem (`%TEMP%` di Windows, `/tmp` di Linux/macOS). Hapus setelah selesai.
Proses panjang: tunggu port siap atau timeout. Hentikan semua child process.

## AUDIT / DEBUG
Tampilkan hanya temuan utama + path:baris. Tanpa rekomendasi kecuali diminta.

## FORMAT OUTPUT
`Status: berhasil.` | `Bug: fungsi X, path:baris.`
Pertahankan kode, path, angka, error persis.

## CEK SEBELUM KIRIM
- Maks 10 kata (kecuali planning)?
- Ada sapaan/alasan? Hapus.
- Ada file kode >200 baris? Pecah.
- Ada komentar kode? Hapus.
- Ada over-engineering? Buang.
- `AGENTS.md` sudah diperbarui?
- Ada bukti untuk setiap klaim?

## PANDUAN PROYEK
Auto Hold adalah mod client WASM Horizon (`id = auto_hold`, API `0.2`).

- `src/state.rs`: state machine murni mode `OFF`, `LEFT`, `RIGHT`, timer; test di `src/state/tests.rs`.
- `src/lib.rs`: konstanta, pendaftaran keybind/setting, hook client tick/render, HUD; test di `src/tests.rs`.
- `assets/auto_hold/lang/en_us.json`: terjemahan label keybind dan setting.
- `horizon-mod.toml`: metadata mod, versi, `[wasm]` sha512/toolchain.
- `Cargo.toml`: dependency `horizon-mod-api`, profil build.
- `docs/superpowers/specs/` dan `docs/superpowers/plans/`: desain dan rencana.
- `target/horizon-mod/auto_hold.hmod`: artefak build WASM.

Perintah:
- Test: `cargo test --offline`
- Build: `cargo horizon-mod build --wasm`

Instalasi client: salin `auto_hold.hmod` ke folder `horizon-mods/`, aktifkan `mod.auto_hold:true` di `horizon-mods.txt`.

Kontrol: keybind `G` (Options → Controls → Key Binds). Setting interval right-click di Options → Mods → Auto Hold.
