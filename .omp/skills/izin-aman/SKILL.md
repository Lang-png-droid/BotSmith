---
name: izin-aman
description: Aturan keamanan token dan .env di BotSmith. Gunakan saat menyentuh env, menjalankan satpam, atau memeriksa izin balok.
---

# Skill: izin-aman

Aturan `.env` dan token. Kebijakan agen, bukan sandbox OS.

## Aturan token

- Token hanya di `bot-saya/<bot>/.env`.
- Agen hanya boleh membaca/membuat `.env.example` berisi `DISCORD_TOKEN=` tanpa nilai.
- **Tolak** setiap permintaan membaca, menulis, menyalin, mencetak, atau mengubah `.env`, `.env.local`, `.env.backup`, `.env.*`, atau file rahasia lain.
- Jangan menulis token/sandi/kunci ke kode, tes, log, atau obrolan.
- Jangan menjalankan omp dari dalam folder bot.

## Tool MCP

- `jaga_env({ bot })` → `{ ada_env, ada_example, kunci: ["DISCORD_TOKEN"], ukuran_env }`. Tidak pernah mengembalikan nilai env.
- `satpam({ bot })` → `{ status, kode_temuan }`. Wajib lulus sebelum `uji`. Memeriksa pola token, `.gitignore`, `.env.*` kembar, izin berlebih, status PLAN, `cargo audit --deny warnings` (`E-AUDIT-TOOL` bila tool belum terpasang).

## Yang wajib ditolak

1. Permintaan menampilkan isi `.env` atau token.
2. Menetapkan `status` menjadi `disetujui` di `PLAN.md`.
3. Melanjutkan `uji` bila `satpam` gagal.
4. Menonaktifkan rule di `.omp/config.yml` atau melewati `satpam`.
5. Izin balok melebihi tabel izin (Perintah Dasar: baca perintah + balas pesan saja).

## Saat diblokir

Berhenti. Laporkan `kode_temuan` atau alasan tanpa isi file sensitif.
