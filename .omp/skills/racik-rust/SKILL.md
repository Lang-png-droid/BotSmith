---
name: racik-rust
description: Cara merakit bot Rust di BotSmith lewat MCP rakit dan feature gating. Gunakan saat build, menambah balok, atau mengubah Cargo.toml bot.
---

# Skill: racik-rust

## Rakit

- Selalu build lewat MCP `rakit({ bot, balok })` → `{ status, exe_path, size_bytes, sha256, alasan }`.
- v0.3 menerima `["dasar"]`, `["jaga-grup"]`, dan `["dasar","jaga-grup"]`. Build memakai `--no-default-features --features <fitur>`.
- Artefak ke `target-bersama/release/` (dari `.cargo/config.toml`). Jangan buat `target/` di folder bot.
- `rakit` menolak bila `PLAN.md` belum `disetujui` atau `approved_by` kosong.
- `rakit` mengembalikan `alasan` saat ditolak: `E-EXE-TERKUNCI` bila exe bot masih berjalan, `E-BUILD-GAGAL`/`E-CARGO` bila build gagal, `E-PLAN`/`E-BALOK` bila gate ditolak. Hentikan proses bot lama sebelum `rakit` ulang.

## Feature gating

Di `bot-saya/<bot>/Cargo.toml`:

```toml
[features]
default = []
dasar = ["dep:botsmith-dasar"]
jaga-grup = ["dep:botsmith-jaga-grup"]
```

Dependency balok bersifat optional. Balok non-aktif tidak boleh ikut binary.

## Dependensi

- Jangan menambah dependensi baru tanpa persetujuan pemilik.
- v0.1 (tetap): `serenity 0.12.5` (default-features = false), `tokio 1`, `rmcp 3.16.0` (server, macros, transport-io), `dotenvy 0.15`.
- Crate `mcp/` juga memakai `serde`, `serde_json`, `sha2` (sudah disetujui untuk v0.1).
- v0.2 menambah `rusqlite 0.44.0` (`default-features = false`, `features = ["bundled"]`); bot `jaga-grup` memakai fitur `time` pada `tokio`. v0.3 tidak menambah dependensi.
- `songbird` hanya roadmap v1.0.

## Urutan

`rakit` → `satpam` → `uji(tiruan)` → (bila lulus) `uji(asli)`.
