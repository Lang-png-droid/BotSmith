---
status: disetujui
approved_by: "Galang Arya Firmansyah"
approved_at: "2026-12-21"
---

# PLAN: bot-jaga-grup

## Tujuan

Membuktikan alur BotSmith v0.2: Jaga Grup, penyimpanan SQLite, dan tombol yang mati saat waktu habis atau bot nyala ulang.

## Balok aktif

- `dasar` dan `jaga-grup` (kombinasi rakit yang disarankan: `["dasar","jaga-grup"]`)

## Tool yang dipakai

- `rakit({ bot: "bot-jaga-grup", balok: ["dasar","jaga-grup"] })`
- `satpam({ bot: "bot-jaga-grup" })`
- `uji({ bot: "bot-jaga-grup", mode: "tiruan" })`
- `uji({ bot: "bot-jaga-grup", mode: "asli" })`
- `jaga_env({ bot: "bot-jaga-grup" })`

## Kriteria selesai

- [ ] Rencana ini disetujui pemilik sebelum `rakit`/`satpam`/`uji`.
- [ ] `rakit` sukses; artefak di `target-bersama/release/`.
- [ ] `satpam` lulus; `uji(tiruan)` lulus; `uji(asli)` lulus.
- [ ] Reply pesan dengan `!lapor <alasan>`, lalu empat tombol muncul.
- [ ] Tombol mati setelah 300 detik dan saat bot nyala ulang.
- [ ] `data.sqlite` terbaca ulang dan tidak masuk git.

## Catatan

Agen tidak menulis nilai status persetujuan; hanya pemilik yang mengubahnya.
