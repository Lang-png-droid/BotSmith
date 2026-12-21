# Sejarah Versi BotSmith

Arsip kriteria selesai dan verifikasi versi lama. Spesifikasi aktif ada di `Ekosistem Bot Rust.md`.

## Kriteria Selesai v0.1 (historis)

1. Tidak ada referensi aktif ke definisi versi lama, loker rahasia Windows, layanan brankas MCP, cakupan versi lama, SQLite, musik, tombol, atau ikon kustom di spesifikasi v0.1.
2. `cargo build -p bot-pertama --release --no-default-features --features dasar` sukses; artefak ada di `target-bersama/release/bot-pertama.exe`; tidak ada `bot-saya/bot-pertama/target/`. Terukur: `cargo build --workspace` sukses dan artefak ada.
3. Ukuran biner diukur dan dicatat lewat `rakit` MCP: **3877376 byte** (sekitar 3.7 MB), sha256 `ee1c01f5649d05281f1e10953e7eecc3607f99b4ed3c4ebb101431e974973eef`; hipotesis 5–12 MB tidak terpenuhi (biner jauh lebih kecil).
4. `cargo test -p botsmith-uji` lulus untuk batas kartu, unicode, error redaction, dan feature gating. Terukur: 12 passed, 0 failed.
5. `cargo audit --deny warnings` lulus — **TERPENUHI**: exit 0, 1667 advisori dimuat, **213 crate dependensi** dipindai, 0 advisori. Tujuh temuan `rustls`/`rustls-webpki` sebelumnya hilang setelah perbaikan TLS di atas.
6. `jaga_env` tidak pernah mengembalikan nilai token; percobaan agen membaca berkas rahasia env diblokir oleh interceptor.
7. `uji(asli)` menolak sebelum `satpam`; `uji(tiruan)` lulus. `uji(asli)` dijalankan lewat MCP setelah `satpam` dan `uji(tiruan)` lulus: penanda `BOTSMITH_SIAP` terlihat (~2.4 dtk), status `lulus`, tahap `asli_diizinkan`. Percobaan sebelumnya sempat gagal `E-GATEWAY` sebelum token diganti.

Status verifikasi terukur saat itu: `rakit` MCP berhasil (artefak `target-bersama/release/bot-pertama.exe` **3877376 byte** (sekitar 3.7 MB), sha256 `ee1c01f5649d05281f1e10953e7eecc3607f99b4ed3c4ebb101431e974973eef`); `satpam` lulus (`kode_temuan: []`, `cargo audit --deny warnings` exit 0: 1667 advisori dimuat, 213 crate dependensi dipindai, 0 advisori); `uji(tiruan)` lulus dengan 12 passed, 0 failed; `uji(asli)` lulus (`bot-pertama siap: penanda terlihat`), tahap akhir `asli_diizinkan`; `cargo build --workspace` sukses; smoke test stdio MCP mendaftarkan 4 tool. Semua kriteria v0.1 terpenuhi kecuali hipotesis ukuran 5–12 MB yang tetap tidak tercapai.

## v0.2 — Jaga Grup, data, tombol (selesai)

Tujuan: membuktikan bot bisa menyimpan data dan mengatur tombol dengan aman.

Cakupan:
- `mesin-rust/balok-jaga-grup/`: menghapus pesan pelanggar, memberi peringatan, mengeluarkan/memblokir anggota. Dilarang: menghapus saluran utama, mengatur peran pemilik, mengubah pengaturan inti server.
- Penyimpanan `SQLite` (`data.sqlite`); dependensi `rusqlite` wajib disetujui pemilik sebelum ditambahkan.
- Tombol interaktif yang otomatis nonaktif saat waktu habis atau bot nyala ulang.
- MCP: `rakit` diperluas untuk menerima balok `jaga-grup` (detail kombinasi ditetapkan di rencana v0.2); `satpam` memeriksa izin balok Jaga Grup sesuai tabel batas izin; `uji` mencakup uji tiruan jaga-grup dan SQLite.

Prasyarat mulai:
- Rencana v0.2 disetujui pemilik.
- Dependensi `rusqlite` disetujui pemilik.

Kriteria selesai:
- Bot dengan balok Jaga Grup lulus `rakit`, `satpam`, `uji(tiruan)`, dan `uji(asli)`.
- `data.sqlite` terbaca dan tertulis; tombol mati setelah waktu habis atau bot nyala ulang.
- `cargo audit --deny warnings` lulus.

Status: implementasi v0.2 selesai dan diverifikasi offline (`cargo check`, `cargo test`, `cargo audit`, build MCP). Alur MCP untuk `bot-jaga-grup` lolos: `rakit(["dasar","jaga-grup"])` berhasil (`size_bytes: 5045760`, `sha256: 8c47929c7db672f22564ee7f48baf693ef53c8697873a7438147fe870c53a893`), `satpam` untuk `bot-jaga-grup` dan `bot-pertama` lulus (`kode_temuan: []`), `uji(tiruan)` lulus (22 passed; 0 failed), `uji(asli)` lulus dengan penanda `BOTSMITH_SIAP` dan `BOTSMITH_UJI_OK` terlihat. Uji manual di server Discord nyata lulus (dilaporkan pemilik).
