# Laporan Audit Keamanan BotSmith v0.1

## Kontrol yang sudah lulus

- `.gitignore:1-6` memblokir `.env`, semua varian `.env.*`, dan mengecualikan `.env.example`; juga mengabaikan artefak build dan log.
- `.omp/config.yml:6-16` mengaktifkan `toolInterceptor`, memakai rule eksplisit tanpa `question` atau `threshold`, dan menolak `eval` melalui `.omp/config.yml:4`.
- Regex env `.omp/config.yml:10` tidak mencocokkan `.env.example` persis. Dokumentasi juga menyatakan aturan OMP adalah kebijakan agen, bukan sandbox OS: `Ekosistem Bot Rust.md:197-202`, dan `.omp/skills/izin-aman/SKILL.md:8`.

## Celah konkret

1. **P1 — Implementasi `satpam` dan `jaga_env` belum ada.** `mcp/src/main.rs:1` hanya berisi `fn main() {}`. Kontrak mengharuskan `satpam({ bot }) -> { status, kode_temuan: string[] }` dan `jaga_env({ bot }) -> { ada_env, ada_example, kunci, ukuran_env }` beserta larangan mengembalikan secret: `Ekosistem Bot Rust.md:311-337`. Perbaikan terkecil: implementasi keempat tool MCP yang diperlukan, khususnya `satpam` dan `jaga_env`, dengan nilai secret tetap tidak dikembalikan.

2. **P1 — `.env.example.txt` dapat lolos dari interceptor env.** `.omp/config.yml:10` memakai negative lookahead `\.env(?!\.example)`. Pola ini mengizinkan `.env.example.txt` karena negatif hanya melihat awalan `.example`. Perbaikan terkecil: ubah regex agar hanya mengizinkan `.env.example` persis dan blokir `.env.*` lainnya, misalnya negative lookahead harus diakhiri pembatas yang tepat.

3. **P1 — Rule status mungkin melewati status berisi kutip.** `.omp/config.yml:14` hanya mencocokkan `status:\s*disetujui`. `status: "disetujui"` atau `status: 'disetujui'` tidak cocok. Perbaikan terkecil: pola menjadi `status\s*:\s*["']?disetujui["']?` atau bentuk ekuivalen YAML.

4. **P1 — `.env.example` yang diwajibkan belum ada.** Spesifikasi mewajibkan contoh aman `DISCORD_TOKEN=` di folder bot: `Ekosistem Bot Rust.md:135,179,186`. Tidak ada `.env.example` yang dapat ditemukan. Perbaikan terkecil: buat satu `.env.example` dengan hanya `DISCORD_TOKEN=`.

5. **P2 — CWD server MCP tidak dipatok ke root proyek.** `.omp/mcp.json:6` memakai `cwd: "."` tetapi hanya konfigurasi OMP dari root yang boleh dianggap aman, sesuai `Ekosistem Bot Rust.md:197-202`. Perbaikan terkecil: paksa/pindai server agar CWD tetap root workspace; tolak startup bila dijalankan dari `bot-saya/<bot>/`.
