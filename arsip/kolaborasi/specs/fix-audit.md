# Tugas: Perbaiki audit dependensi v0.1

Anda adalah agen Orca `codex` yang bekerja di workspace `C:/Project/BotSmith`.

## Kendala umum (wajib)
- Workspace `C:/Project/BotSmith`; Windows; cargo/rustc 1.97.0. `cargo-audit 0.23.0` IS installed now (`cargo audit --version` works).
- Baca `Ekosistem Bot Rust.md` (spesifikasi kanonik), `AGENTS.md`, dan `.omp/skills/*/SKILL.md` TERLEBIH DAHULU. Versi aktif hanya BotSmith v0.1.
- JANGAN PERNAH membaca, menulis, mencetak, mencari, atau menyalin file `.env` atau `.env.*` apa pun — hanya `.env.example` yang diizinkan. Jangan pernah menulis nilai persetujuan pada `status:` di PLAN.md mana pun. Jangan pernah menonaktifkan, menekan, atau mengabaikan pemeriksaan keamanan (`--ignore`, allowlist audit, `AuditConfig` dilarang). Jangan menjalankan perintah terhadap Discord nyata.
- JANGAN `cargo install`. Build release lambat (5–6 menit); beri timeout besar, jangan hentikan lebih awal.
- Laporkan dalam Bahasa Indonesia, ringkas, dengan output perintah persis dan bukti `file:line`.

## Konteks
`cargo audit --deny warnings` gagal dengan 7 kerentanan di `Cargo.lock` (228 dependensi): rustls 0.22.4 (RUSTSEC-2026-0346 medium fix>=0.23.46, RUSTSEC-2026-0349 low) dan rustls-webpki 0.102.8 (RUSTSEC-2026-0049 fix>=0.103.10, RUSTSEC-2026-0098 >=0.103.12, RUSTSEC-2026-0099 >=0.103.12, RUSTSEC-2026-0104 >=0.103.13, RUSTSEC-2026-0382 >=0.103.16). Spesifikasi menetapkan `serenity = { version = "0.12.5", default-features = false, features = ["builder","cache","client","gateway","http","model","rustls_backend","utils"] }`.

## Ownership
`Cargo.toml` (root), setiap `Cargo.toml` crate, `Cargo.lock`. JANGAN mengedit `.md`, `.omp/*`, `.gitignore`, atau sumber `.rs` kecuali benar-benar diperlukan untuk kompilasi.

## Tugas
1. Jalankan `cargo tree -i rustls` dan `cargo tree -i rustls-webpki`; laporkan rantai ketergantungan persis.
2. Coba perbaikan minimal yang sah secara berurutan: `cargo update -p rustls --precise <patched>` / `cargo update -p rustls-webpki --precise <patched>` jika ada rilis patch yang kompatibel semver; jika tidak, tentukan persis perubahan versi/fitur serenity yang diperlukan (mis. rustls 0.23) dan apakah itu melanggar pin 0.12.5; periksa juga alternatif `native_tls_backend`.
3. Jika ada perbaikan minimal yang sah dalam ownership Anda, terapkan, lalu jalankan dan laporkan persis: `cargo build -p bot-pertama --release --no-default-features --features dasar` (laporkan ukuran byte baru + sha256 `target-bersama/release/bot-pertama.exe`), `cargo test -p botsmith-uji`, `cargo build --workspace`, `cargo audit --deny warnings`.
4. Jika semua opsi mengharuskan mengubah versi serenity yang ditetapkan, dependensi baru yang belum disetujui, atau keputusan level spesifikasi, JANGAN terapkan — laporkan opsi dan keputusan tepat yang dibutuhkan.

Laporkan perubahan versi persis yang dilakukan. Placement: this machine (local), the user named it.
