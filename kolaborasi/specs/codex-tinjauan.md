# Tugas: Tinjau spesifikasi & kode v0.1

Anda adalah agen Orca `codex` yang bekerja di workspace `C:/Project/BotSmith`.

## Kendala umum (wajib)
- Workspace adalah `C:/Project/BotSmith`; baca `Ekosistem Bot Rust.md` (spesifikasi kanonik), `AGENTS.md`, dan `.omp/skills/*/SKILL.md` TERLEBIH DAHULU dan ikuti semuanya. Versi aktif hanya BotSmith v0.1; v0.2/v1.0 adalah roadmap.
- JANGAN PERNAH membaca, menulis, mencetak, mencari, atau menyalin file `.env` atau `.env.*` apa pun — hanya `.env.example` yang diizinkan. Jangan pernah mengatur `status` ke `disetujui`; jangan pernah menjalankan perintah pada Discord nyata.
- JANGAN mengedit file yang sudah ada. Satu-satunya tulisan yang diizinkan untuk worker ini adalah file laporannya sendiri: `kolaborasi/codex-tinjauan.md`. Buat direktori laporan bila belum ada.
- Laporkan dalam Bahasa Indonesia, ringkas, dengan bukti `file:line`. Perintah yang terblokir adalah hasil yang dilaporkan, bukan kegagalan tugas.

## Deliverable
Gunakan ekosistem BotSmith untuk meninjau workspace v0.1 yang ada saat ini (`Cargo.toml`, `.cargo/config.toml`, `mesin-rust/*`, `mcp/`, `bot-saya/bot-pertama/`, `.omp/mcp.json`). Beberapa file mungkin masih dalam pengerjaan; laporkan hanya apa yang ada saat dibaca.

Periksa:
- pelanggaran lingkup v0.1 (SQLite, musik, tombol, ikon kustom, balok-jaga-grup),
- kebenaran dependensi/fitur (`serenity` `default-features = false`, fitur `rmcp`, tidak ada `songbird`/`rusqlite`, fitur bot `default = []` + `dasar = ["dep:botsmith-dasar"]`),
- konstanta kartu cocok dengan `DESIGN.md`,
- kontrak 4 tool MCP dan state machine.

JANGAN menjalankan build atau instalasi panjang; `cargo metadata --no-deps` dan pembacaan file sudah cukup.

Tulis laporan `kolaborasi/codex-tinjauan.md` berisi daftar temuan dengan tingkat keparahan dan `file:line`.

Bukti selesai: file `kolaborasi/codex-tinjauan.md` ada dan memuat temuan ber-severity dengan `file:line`. Jangan mengubah file lain.

Placement: this machine (local), the user named it.
