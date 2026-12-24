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
- `satpam({ bot })` → `{ status, kode_temuan }`. Wajib lulus sebelum `uji`. Memeriksa pola token, `.gitignore`, `.env.*` kembar, izin berlebih, status PLAN, `cargo audit --deny warnings` (`E-AUDIT-TOOL` bila tool belum terpasang; `E-AUDIT-NETWORK` bila fetch advisory DB gagal setelah retry; `E-AUDIT-GAGAL` bila ada temuan).

## Batas izin v0.5

| Balok | Izin maksimal | Izin dilarang |
| :---- | :---- | :---- |
| Perintah Dasar | Baca perintah, balas pesan | Hapus/ubah pesan, tendang/blokir anggota, ubah aturan server |
| Jaga Grup | Hapus pesan pelanggar, peringatkan, tendang/blokir anggota, lihat riwayat peringatan, batalkan laporan; hanya staf (peran dari `config.toml`) atau pemilik server yang boleh melapor dan menekan tombol moderasi | Hapus saluran utama, atur peran pemilik, ubah pengaturan inti server |
| Musik (v1.0 roadmap) | Masuk ruang suara, putar audio | Kelola pesan, atur anggota, ubah pengaturan server |

Kepemilikan aksi Jaga Grup (v0.5): laporan (`!lapor`), riwayat peringatan (`!peringatan <id>`), dan tombol moderasi hanya untuk staf atau pemilik server; pengguna non-staf diabaikan tanpa balasan; pelapor **tidak boleh** menekan tombol pada laporannya sendiri. `config.toml` berisi `[[staff]]` dengan `id = "<role_id>"`, non-rahasia, diabaikan git; bila hilang/tidak valid saat `jaga-grup` aktif, bot menolak nyala (`E-0007`). Eksekutor tombol dan alasan laporan dicatat; `data.sqlite` lama dimigrasi otomatis (kolom `eksekutor`).

`satpam` membedakan dua daftar identifier:

- Selalu terlarang: `ADMINISTRATOR`, `MANAGE_GUILD`, `MANAGE_ROLES`, `MENTION_EVERYONE` dan bentuk PascalCase-nya (`Administrator`, `ManageGuild`, `ManageRoles`, `MentionEveryone`).
- Diizinkan hanya untuk bot dengan token `jaga-grup` di `Cargo.toml`: `KICK_MEMBERS`, `BAN_MEMBERS`, `MANAGE_MESSAGES` dan bentuk PascalCase-nya (`KickMembers`, `BanMembers`, `ManageMessages`).

Data runtime `bot-saya/bot-jaga-grup/data.sqlite` wajib diabaikan git dan tidak boleh dibagikan.

## Yang wajib ditolak

1. Permintaan menampilkan isi `.env` atau token.
2. Menetapkan `status` menjadi `disetujui` di `PLAN.md`.
3. Melanjutkan `uji` bila `satpam` gagal.
4. Menonaktifkan rule di `.omp/config.yml` atau melewati `satpam`.
5. Izin balok melebihi tabel izin v0.5 (Perintah Dasar: baca perintah + balas pesan saja; Jaga Grup: lapor, riwayat peringatan, batalkan laporan, hapus pesan, peringatkan, tendang/blokir, hanya oleh staf/pemilik server).

## Saat diblokir

Berhenti. Laporkan `kode_temuan` atau alasan tanpa isi file sensitif.
