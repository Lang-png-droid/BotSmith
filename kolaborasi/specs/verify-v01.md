# Tugas: Verifikasi independen v0.1

Anda adalah agen Orca `copilot` yang bekerja di workspace `C:/Project/BotSmith`.

## Kendala umum (wajib)
- Workspace `C:/Project/BotSmith`; Windows; cargo/rustc 1.97.0. `cargo-audit 0.23.0` IS installed now (`cargo audit --version` works).
- Baca `Ekosistem Bot Rust.md` (spesifikasi kanonik), `AGENTS.md`, dan `.omp/skills/*/SKILL.md` TERLEBIH DAHULU. Versi aktif hanya BotSmith v0.1.
- JANGAN PERNAH membaca, menulis, mencetak, mencari, atau menyalin file `.env` atau `.env.*` apa pun — hanya `.env.example` yang diizinkan. Jangan pernah menulis nilai persetujuan pada `status:` di PLAN.md mana pun. Jangan pernah menonaktifkan, menekan, atau mengabaikan pemeriksaan keamanan (`--ignore`, allowlist audit, `AuditConfig` dilarang). Jangan menjalankan perintah terhadap Discord nyata.
- JANGAN `cargo install`. Build release lambat (5–6 menit); beri timeout besar, jangan hentikan lebih awal.
- Laporkan dalam Bahasa Indonesia, ringkas, dengan output perintah persis dan bukti `file:line`.

## Mode
READ-ONLY. JANGAN mengedit file apa pun. Hasilkan laporan verifikasi HANYA di respons Anda (tanpa penulisan file). Jalankan dari root repo dan laporkan output persis:

1. `rg -n "Versi 1|brankas rahasia Windows|mcp/brankas|cakupan versi 1" "Ekosistem Bot Rust.md"` (harapannya tidak ada output).
2. `omp config get toolInterceptor.enabled` dan `omp config get tools.approval` (harapannya `true`, `{"eval":"deny"}`).
3. `omp config list --scope project` — konfirmasi kedua aturan tidak memiliki `question`/`threshold`.
4. `cargo build -p bot-pertama --release --no-default-features --features dasar` dan laporkan ukuran byte + sha256 `target-bersama/release/bot-pertama.exe`, serta `test ! -d bot-saya/bot-pertama/target`.
5. `cargo test -p botsmith-uji` — baris hasil test.
6. `cargo build --workspace`.
7. `cargo audit --deny warnings` — ringkasan persis (jangan instal apa pun, jangan abaikan apa pun).
8. Konfirmasi `target-bersama/release/botsmith-mcp.exe` ada dan laporkan 4 nama tool dari `.omp/mcp.json` + permintaan JSON-RPC `tools/list` melalui stdio (HANYA nama tool; jangan memanggil tool apa pun).
9. Konfirmasi file berikut ada beserta ukurannya: `arsip/transkrip-grill-botsmith.md`, `Ekosistem Bot Rust.md`, `AGENTS.md`, `Cargo.toml`, `.cargo/config.toml`, `.gitignore`, `.omp/config.yml`, `.omp/mcp.json`, `mcp/src/main.rs`, `kolaborasi/antigravity-adopsi.md`, `kolaborasi/codex-tinjauan.md`, `kolaborasi/copilot-audit.md`.
10. Periksa isi `bot-saya/bot-pertama/.env.example` hanya `DISCORD_TOKEN=` (nama kunci saja, tanpa nilai) — jangan pernah membaca `.env`.

Tandai setiap penyimpangan dari harapan dengan jelas. Placement: this machine (local), the user named it.
