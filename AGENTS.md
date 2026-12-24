# AGENTS: Aturan Kerja Agen di BotSmith

Repo ini adalah **BotSmith v0.5** — ekosistem pembuat bot Discord Rust di Windows. Spesifikasi kanonik: `Ekosistem Bot Rust.md`.

## Wajib dibaca dulu

1. `bot-saya/<bot>/PLAN.md` — status persetujuan dan langkah aktif.
2. `Ekosistem Bot Rust.md` — spesifikasi kanonik v0.5.
3. `.omp/skills/*/SKILL.md` — `rencana`, `izin-aman`, `desain-embed`, `racik-rust`.

## Aturan keras

1. **Jangan pernah membaca, menulis, menyalin, atau mencetak `.env`** atau `.env.*` apa pun. Satu-satunya file env yang boleh disentuh adalah `.env.example` berisi `DISCORD_TOKEN=` tanpa nilai.
2. **Jangan pernah menetapkan `status` menjadi `disetujui`** di `PLAN.md`. Persetujuan hanya oleh pemilik proyek. Front matter awal: `status: draf`, `approved_by: ""`, `approved_at: ""`.
3. **Selalu build lewat MCP `rakit`**, bukan `cargo build` langsung untuk artefak bot. `rakit` menolak bila PLAN belum disetujui.
4. **Jalankan `satpam` sebelum `uji`.** `uji(mode: "asli")` hanya setelah `satpam` dan `uji(tiruan)` lulus.
5. **Jangan menambah dependensi baru tanpa persetujuan pemilik.** Dependensi yang sudah disetujui: v0.1 — `serenity`, `tokio`, `rmcp`, `dotenvy`, serta `serde`, `serde_json`, `sha2` khusus crate `mcp/`; v0.2 — `rusqlite` dengan `default-features = false`, `features = ["bundled"]`.
6. **Jangan membangun fitur v1.0 di v0.5**: v0.5 mewarisi izin v0.4 (`balok-jaga-grup`, SQLite, tombol interaktif, `config.toml` staf non-rahasia, kepemilikan aksi, riwayat peringatan, tombol `Batalkan`, eksekutor); tetap dilarang `balok-musik`, `songbird`, ffmpeg/yt-dlp, ikon/gambar kustom, pasang-lepas runtime, target Linux/HP. Kontrak Musik v1.0 hanya ditulis, bukan dibangun.
7. **Batas kartu berasal dari `mesin-rust/inti/src/kartu.rs`** dan wajib sama dengan `DESIGN.md`, termasuk `TOMBOL_MAKS`, `LABEL_TOMBOL_MAKS`, dan `ID_TOMBOL_MAKS`. Jangan membuat angka batas baru di tempat lain.
8. **Jangan menampilkan detail error mentah** di embed atau balasan MCP; hanya `Kode: E-NNNN` + pesan ≤ 80 karakter. Detail ke `%LOCALAPPDATA%/BotSmith/logs/<bot>.log` setelah redaksi.
9. **Jangan menjalankan omp dari dalam folder bot** (`bot-saya/<bot>/`) karena omp memuat `.env` terdekat.
10. **Jangan membuat folder `target/`** di dalam `bot-saya/<bot>/`; semua rakitan ke `target-bersama/`.

## Bot musik (roadmap v1.0)

BotSmith v0.5 belum punya balok musik; aturan keras 6 tetap berlaku. Kontrak kepemilikan aksi Musik (prinsip saja; ambang dan jendela waktu ditetapkan di rencana v1.0): pemohon adalah `pemilik aksi` untuk skip/pause, sedangkan anggota lain memakai `voting pendengar` lewat reaksi emoji. Panduan menyiapkan bot musik ada di `Ekosistem Bot Rust.md` bagian Roadmap v1.0 dan `.omp/skills/rencana/referensi-musik.md`.

## Saat diblokir

Berhenti. Laporkan `kode_temuan` atau alasan blokir tanpa menampilkan isi file sensitif. Tunggu arahan pemilik.
