# AGENTS: Aturan Kerja Agen di BotSmith

Repo ini adalah **BotSmith v0.3** — ekosistem pembuat bot Discord Rust di Windows. Spesifikasi kanonik: `Ekosistem Bot Rust.md`.

## Wajib dibaca dulu

1. `bot-saya/<bot>/PLAN.md` — status persetujuan dan langkah aktif.
2. `Ekosistem Bot Rust.md` — spesifikasi kanonik v0.3.
3. `.omp/skills/*/SKILL.md` — `rencana`, `izin-aman`, `desain-embed`, `racik-rust`.

## Aturan keras

1. **Jangan pernah membaca, menulis, menyalin, atau mencetak `.env`** atau `.env.*` apa pun. Satu-satunya file env yang boleh disentuh adalah `.env.example` berisi `DISCORD_TOKEN=` tanpa nilai.
2. **Jangan pernah menetapkan `status` menjadi `disetujui`** di `PLAN.md`. Persetujuan hanya oleh pemilik proyek. Front matter awal: `status: draf`, `approved_by: ""`, `approved_at: ""`.
3. **Selalu build lewat MCP `rakit`**, bukan `cargo build` langsung untuk artefak bot. `rakit` menolak bila PLAN belum disetujui.
4. **Jalankan `satpam` sebelum `uji`.** `uji(mode: "asli")` hanya setelah `satpam` dan `uji(tiruan)` lulus.
5. **Jangan menambah dependensi baru tanpa persetujuan pemilik.** Dependensi yang sudah disetujui: v0.1 — `serenity`, `tokio`, `rmcp`, `dotenvy`, serta `serde`, `serde_json`, `sha2` khusus crate `mcp/`; v0.2 — `rusqlite` dengan `default-features = false`, `features = ["bundled"]`.
6. **Jangan membangun fitur v1.0 di v0.3**: v0.3 mewarisi izin v0.2 (`balok-jaga-grup`, SQLite, tombol interaktif); tetap dilarang `balok-musik`, `songbird`, ffmpeg/yt-dlp, ikon/gambar kustom, pasang-lepas runtime, target Linux/HP.
7. **Batas kartu berasal dari `mesin-rust/inti/src/kartu.rs`** dan wajib sama dengan `DESIGN.md`, termasuk `TOMBOL_MAKS`, `LABEL_TOMBOL_MAKS`, dan `ID_TOMBOL_MAKS`. Jangan membuat angka batas baru di tempat lain.
8. **Jangan menampilkan detail error mentah** di embed atau balasan MCP; hanya `Kode: E-NNNN` + pesan ≤ 80 karakter. Detail ke `%LOCALAPPDATA%/BotSmith/logs/<bot>.log` setelah redaksi.
9. **Jangan menjalankan omp dari dalam folder bot** (`bot-saya/<bot>/`) karena omp memuat `.env` terdekat.
10. **Jangan membuat folder `target/`** di dalam `bot-saya/<bot>/`; semua rakitan ke `target-bersama/`.

## Bot musik (roadmap v1.0)

BotSmith v0.3 **belum punya balok musik**. `balok-musik` ada di roadmap v1.0 dan tidak boleh dibangun di v0.3; aturan keras 6 tetap berlaku. Bagian ini hanya panduan untuk teman/pengguna yang ingin mencoba membuat bot musik lewat rencana yang disetujui pemilik.

### Langkah rencana (di v0.3)

1. Buat rencana terpisah di `bot-saya/<bot>/` dengan `PLAN.md`, `PRD.md`, dan `DESIGN.md`.
2. Front matter `PLAN.md` mulai `status: draf`, `approved_by: ""`, `approved_at: ""`.
3. `PLAN.md` menyebut kategori Musik dan balok yang dibutuhkan (`balok-musik`), serta dependensi dan alat suara luar yang diperlukan.
4. `PRD.md` dan `DESIGN.md` menyebut kategori Musik dan balok yang dibutuhkan.
5. Berhenti dan tunggu pemilik sebelum lanjut ke `rakit`.
6. Untuk Jaga Grup, gunakan `bot-saya/bot-jaga-grup/`; `PLAN.md`-nya sudah disetujui pemilik dan tidak diubah.

### Persetujuan pemilik

- Persetujuan `PLAN.md` hanya oleh pemilik proyek. Agen **dilarang** menetapkan `status` menjadi `disetujui` atau mengisi `approved_by`/`approved_at`.
- Dependensi musik (mis. `songbird`) dan alat suara luar (mis. `ffmpeg`/`yt-dlp` bila perlu) wajib disetujui pemilik sebelum ditambahkan. Aturan keras 5 tetap berlaku.

### Batas izin Musik (v1.0)

- Boleh: masuk ruang suara dan memutar audio.
- Dilarang: mengelola pesan, mengatur anggota, mengubah pengaturan server.
- Tabel "Batas izin per balok" tetap acuan; `satpam` menolak identifier izin terlarang (`E-IZIN-BALOK`).

### Batasan `rakit` v0.3

- `rakit` v0.3 menerima `["dasar"]`, `["jaga-grup"]`, dan `["dasar","jaga-grup"]`; kosong, duplikat, atau balok lain ditolak.
- Sampai dukungan v1.0 dibuat lewat rencana yang disetujui, bot musik belum bisa dirakit lewat MCP.
- Jangan mengakali gate atau memakai `cargo build` langsung untuk artefak bot. Aturan keras 3 tetap berlaku.

### Keamanan tetap berlaku

- `.env` hanya di `bot-saya/<bot>/.env`; agen hanya menyentuh `.env.example` berisi `DISCORD_TOKEN=` tanpa nilai.
- Jangan menjalankan omp dari dalam folder bot; jalankan dari root proyek.
- Detail error mentah hanya ke log `%LOCALAPPDATA%/BotSmith/logs/<bot>.log` setelah redaksi; tidak ke embed atau balasan MCP.
- Semua rakitan ke `target-bersama/`; jangan membuat `target/` di `bot-saya/<bot>/`.

## Saat diblokir

Berhenti. Laporkan `kode_temuan` atau alasan blokir tanpa menampilkan isi file sensitif. Tunggu arahan pemilik.
