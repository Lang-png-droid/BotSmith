# Tinjauan BotSmith v0.1

Ditinjau read-only; `cargo metadata --no-deps --format-version 1` berhasil. Tidak menjalankan build atau menghubungi Discord.

## Temuan

- **Kritis — Kontrak MCP dan state machine belum ada.** Satu-satunya entry point MCP adalah `fn main() {}`; tidak ada implementasi empat tool (`rakit`, `satpam`, `uji`, `jaga_env`), validasi input, maupun transisi/hash PLAN. Pendaftaran server tetap diarahkan ke crate ini. Bukti: `mcp/src/main.rs:1`, `.omp/mcp.json:2-6`. Efek: alur v0.1 dan gate `uji(asli)` tidak dapat dijalankan.
- **Tinggi — Dependensi MCP melampaui daftar v0.1 kanonik.** `serde`, `serde_json`, dan `sha2` ditambahkan selain `rmcp`, `tokio`, dan `dotenvy`; spesifikasi menyebut dependensi v0.1 hanya empat paket tersebut. Bukti: `mcp/Cargo.toml:9-12`. Perlu dipastikan apakah ketiganya memang disetujui/diizinkan sebagai dependensi transitif langsung.

## Pemeriksaan yang cocok

- **Lingkup v0.1:** tidak terlihat crate atau dependensi `balok-jaga-grup`, `balok-musik`, SQLite, `songbird`, `rusqlite`, tombol, atau aset ikon/gambar kustom pada manifest yang ditinjau. Feature hanya `default = []` dan `dasar = ["dep:botsmith-dasar"]`; dependency balok optional. Bukti: `bot-saya/bot-pertama/Cargo.toml:6-14`, cakupan workspace `Cargo.toml:3-9`.
- **Serenity:** `default-features = false` dan daftar fitur cocok dengan spesifikasi. Bukti: `bot-saya/bot-pertama/Cargo.toml:13`.
- **rmcp:** `default-features = false` dan fitur `server`, `macros`, `transport-io` cocok; versi `3.16` aktual sementara spesifikasi masih `VERSI_RMCP_TBD`, jadi kesesuaian versinya belum dapat dinilai. Bukti: `mcp/Cargo.toml:7`.
- **Konstanta kartu:** delapan batas v0.1 sama dengan DESIGN.md (80, 1000, 40, 300, 10, 80, 1800, 8). Bukti: `mesin-rust/inti/src/kartu.rs:3-10`, `bot-saya/bot-pertama/DESIGN.md:7-16`.
- **Status rencana:** PLAN masih `draf` dengan kolom persetujuan kosong sebagaimana nilai awal yang diwajibkan. Bukti: `bot-saya/bot-pertama/PLAN.md:1-5`.

## Batas tinjauan

Pemeriksaan ini hanya membaca file yang aman dan disebut dalam cakupan; file `.env` tidak dibaca atau dicari. `cargo metadata --no-deps` memverifikasi resolusi manifest tanpa build.
