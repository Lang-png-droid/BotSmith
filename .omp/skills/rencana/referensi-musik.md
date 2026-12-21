# Referensi: rencana bot musik v1.0 (belum aktif)

BotSmith v0.3 belum punya balok musik. `balok-musik` ada di roadmap v1.0 dan tidak boleh dibangun di v0.3; aturan keras 6 tetap berlaku. Dokumen ini hanya panduan untuk menyiapkan rencana bot musik yang disetujui pemilik.

## Langkah rencana (di v0.3)

1. Buat rencana terpisah di `bot-saya/<bot>/` dengan `PLAN.md`, `PRD.md`, dan `DESIGN.md`.
2. Front matter `PLAN.md` mulai `status: draf`, `approved_by: ""`, `approved_at: ""`.
3. `PLAN.md` menyebut kategori Musik dan balok yang dibutuhkan (`balok-musik`), serta dependensi dan alat suara luar yang diperlukan.
4. `PRD.md` dan `DESIGN.md` menyebut kategori Musik dan balok yang dibutuhkan.
5. Berhenti dan tunggu pemilik sebelum lanjut ke `rakit`.

## Persetujuan pemilik

- Persetujuan `PLAN.md` hanya oleh pemilik proyek. Agen **dilarang** menetapkan `status` menjadi `disetujui` atau mengisi `approved_by`/`approved_at`.
- Dependensi musik (mis. `songbird`) dan alat suara luar (mis. `ffmpeg`/`yt-dlp` bila perlu) wajib disetujui pemilik sebelum ditambahkan. Aturan keras 5 tetap berlaku.

## Batas izin Musik (v1.0)

- Boleh: masuk ruang suara dan memutar audio.
- Dilarang: mengelola pesan, mengatur anggota, mengubah pengaturan server.
- Tabel "Batas izin per balok" tetap acuan; `satpam` menolak identifier izin terlarang (`E-IZIN-BALOK`).

## Batasan `rakit` v0.3

- `rakit` v0.3 menerima `["dasar"]`, `["jaga-grup"]`, dan `["dasar","jaga-grup"]`; kosong, duplikat, atau balok lain ditolak.
- Sampai dukungan v1.0 dibuat lewat rencana yang disetujui, bot musik belum bisa dirakit lewat MCP.
- Jangan mengakali gate atau memakai `cargo build` langsung untuk artefak bot. Aturan keras 3 tetap berlaku.

## Keamanan tetap berlaku

- Berkas rahasia env hanya di folder bot; agen hanya menyentuh contoh env tanpa nilai.
- Jangan menjalankan omp dari dalam folder bot; jalankan dari root proyek.
- Detail error mentah hanya ke log `%LOCALAPPDATA%/BotSmith/logs/<bot>.log` setelah redaksi; tidak ke embed atau balasan MCP.
- Semua rakitan ke `target-bersama/`; jangan membuat `target/` di `bot-saya/<bot>/`.
