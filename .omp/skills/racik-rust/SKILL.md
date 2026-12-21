---
name: racik-rust
description: Cara merakit bot Rust di BotSmith lewat MCP rakit dan feature gating. Gunakan saat build, menambah balok, atau mengubah Cargo.toml bot.
---

# Skill: racik-rust

## Rakit

- Selalu build lewat MCP `rakit({ bot, balok })` → `{ status, exe_path, size_bytes, sha256 }`.
- v0.1 hanya `balok = ["dasar"]`. Build memakai `--no-default-features --features dasar`.
- Artefak ke `target-bersama/release/` (dari `.cargo/config.toml`). Jangan buat `target/` di folder bot.
- `rakit` menolak bila `PLAN.md` belum `disetujui` atau `approved_by` kosong.

## Feature gating

Di `bot-saya/<bot>/Cargo.toml`:

```toml
[features]
default = []
dasar = ["dep:botsmith-dasar"]
```

Dependency balok bersifat optional. Balok non-aktif tidak boleh ikut binary.

## Dependensi

- Jangan menambah dependensi baru tanpa persetujuan pemilik.
- v0.1 hanya: `serenity 0.12.5` (default-features = false), `tokio 1`, `rmcp 3.16.0` (server, macros, transport-io), `dotenvy 0.15`.
- Crate `mcp/` juga memakai `serde`, `serde_json`, `sha2` (sudah disetujui untuk v0.1).
- `songbird` dan `rusqlite` hanya roadmap.

## Urutan

`rakit` → `satpam` → `uji(tiruan)` → (bila lulus) `uji(asli)`.
