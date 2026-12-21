# Tugas: Audit keamanan ekosistem

Anda adalah agen Orca `copilot` yang bekerja di workspace `C:/Project/BotSmith`.

## Kendala umum (wajib)
- Workspace adalah `C:/Project/BotSmith`; baca `Ekosistem Bot Rust.md` (spesifikasi kanonik), `AGENTS.md`, dan `.omp/skills/*/SKILL.md` TERLEBIH DAHULU dan ikuti semuanya. Versi aktif hanya BotSmith v0.1; v0.2/v1.0 adalah roadmap.
- JANGAN PERNAH membaca, menulis, mencetak, mencari, atau menyalin file `.env` atau `.env.*` apa pun — hanya `.env.example` yang diizinkan. Jangan pernah mengatur `status` ke `disetujui`; jangan pernah menjalankan perintah pada Discord nyata.
- JANGAN mengedit file yang sudah ada. Satu-satunya tulisan yang diizinkan untuk worker ini adalah file laporannya sendiri: `kolaborasi/copilot-audit.md`. Buat direktori laporan bila belum ada.
- Laporkan dalam Bahasa Indonesia, ringkas, dengan bukti `file:line`. Perintah yang terblokir adalah hasil yang dilaporkan, bukan kegagalan tugas.

## Deliverable
Gunakan ekosistem BotSmith untuk mengaudit kontrol keamanan: `.gitignore`, `.omp/config.yml`, `.omp/mcp.json`, `AGENTS.md`, `.omp/skills/izin-aman/SKILL.md`, dan kontrak `satpam`/`jaga_env` di `Ekosistem Bot Rust.md`.

Verifikasi:
- aturan `toolInterceptor` tidak memiliki `question`/`threshold` (sehingga memblokir keras),
- aturan tersebut tidak mencocokkan `.env.example`,
- `tools.approval.eval: deny` ada,
- dokumentasi dengan benar menyatakan penjaga adalah kebijakan agen, bukan sandbox OS.

Laporkan celah konkret dengan `file:line` dan perbaikan terkecil untuk masing-masing.

JANGAN membaca `.env` untuk menguji penjaga; alasan hanya dari konfigurasi.

Tulis laporan `kolaborasi/copilot-audit.md`.

Bukti selesai: file `kolaborasi/copilot-audit.md` ada dan memuat celah ber-`file:line` beserta perbaikan terkecil. Jangan mengubah file lain.

Placement: this machine (local), the user named it.
