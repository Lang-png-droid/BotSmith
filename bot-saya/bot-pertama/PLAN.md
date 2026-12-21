---
status: disetujui
approved_by: "Galang Arya Firmansyah"
approved_at: "2026-12-21"
---

# PLAN: bot-pertama

## Tujuan

Membuktikan alur BotSmith v0.1: rencana → rakit → satpam → uji tiruan untuk satu bot dengan balok Perintah Dasar.

## Balok aktif

- `dasar` (satu-satunya balok v0.1)

## Tool yang dipakai

- `rakit({ bot: "bot-pertama", balok: ["dasar"] })`
- `satpam({ bot: "bot-pertama" })`
- `uji({ bot: "bot-pertama", mode: "tiruan" })`
- `jaga_env({ bot: "bot-pertama" })`

## Kriteria selesai

- [ ] `PLAN.md` disetujui pemilik (nilai `status` menjadi `disetujui`, `approved_by` terisi)
- [ ] `rakit` sukses; artefak di `target-bersama/release/` (terukur: `bot-pertama.exe`, 139776 byte)
- [ ] `satpam` lulus (`cargo audit --deny warnings` exit 0: 1667 advisori dimuat, 213 crate dependensi dipindai, 0 advisori)
- [ ] `uji(mode: "tiruan")` lulus
- [ ] kartu mengikuti `DESIGN.md`
