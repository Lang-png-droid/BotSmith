---
name: rencana
description: Menyusun dan menyetujui PLAN.md, PRD.md, dan DESIGN.md untuk bot di BotSmith. Gunakan sebelum merakit bot baru atau mengubah rencana.
---

# Skill: rencana

Cara menulis dan menyetujui dokumen rencana bot.

## Langkah

1. Salin templat dari `bot-saya/bot-pertama/` ke `bot-saya/<bot>/`: `PLAN.md`, `PRD.md`, `DESIGN.md`.
2. Isi `PLAN.md` dengan bagian: tujuan, balok aktif, tool yang dipakai, kriteria selesai.
3. Front matter `PLAN.md` wajib mulai:

```yaml
---
status: draf
approved_by: ""
approved_at: ""
---
```

4. Isi `PRD.md` (apa yang dilakukan bot, perintah, non-goals) dan `DESIGN.md` (kartu, warna, error, log).
5. **Berhenti dan tunggu pemilik.** Jangan lanjut ke `rakit` sebelum disetujui.

## Persetujuan

- Hanya pemilik proyek yang mengubah `status` menjadi `disetujui` dan mengisi `approved_by` + `approved_at`.
- Agen **dilarang** menetapkan `status` menjadi `disetujui`.
- Perubahan `PLAN.md` apa pun membatalkan status lulus di `.botsmith-status.json` (kembali ke `draf`).

## Balok aktif v0.4

`dasar` dan `jaga-grup`. Kombinasi rakit yang diterima: `["dasar"]`, `["jaga-grup"]`, dan `["dasar","jaga-grup"]`. `musik` tetap roadmap dan ditolak `rakit`. Untuk menyiapkan rencana bot musik v1.0, baca `referensi-musik.md` di folder skill ini.
