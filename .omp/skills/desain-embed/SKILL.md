---
name: desain-embed
description: Aturan kartu/embed Discord di BotSmith — batas karakter, warna, format error, dan redaksi. Gunakan saat membuat atau mengubah kartu pesan.
---

# Skill: desain-embed

Semua kartu memakai cetakan `mesin-rust/inti/`. Angka wajib sama dengan `mesin-rust/inti/src/kartu.rs`.

## Batas karakter (chars(), sisakan 3 untuk `...`)

| Konstanta | Nilai |
| :---- | :---- |
| `JUDUL_MAKS` | 80 |
| `ISI_MAKS` | 1000 |
| `NAMA_KOLOM_MAKS` | 40 |
| `NILAI_KOLOM_MAKS` | 300 |
| `KOLOM_MAKS` | 10 |
| `KAKI_MAKS` | 80 |
| `TOTAL_MAKS` | 1800 |
| `KODE_ERROR_MAKS` | 8 |

Batas hard Discord: title 256, description 4096, field name 256, field value 1024, footer 2048, 25 field, total 6000.

## Warna

- Tema bot: `#5865F2` — dikunci tetap untuk semua bot di v0.1, bukan konfigurasi per bot
- Berhasil: `#57F287`
- Hati-hati: `#FEE75C`
- Gagal: `#ED4245`

Warna tanda dikunci tetap; bot hanya mengganti warna tema.

## Kartu error

- Tampilkan `Kode: E-0001` + pesan maksimal 80 karakter.
- Detail mentah ke `%LOCALAPPDATA%/BotSmith/logs/<bot>.log` setelah token/password di-redaksi.
- Detail mentah **tidak pernah** masuk embed atau balasan MCP.

## v0.1

- Emoji biasa opsional (boleh dipakai, bukan wajib). Tidak ada ikon/gambar kustom. Tidak ada tombol interaktif.
- Jangan membuat susunan kartu baru per perintah; jangan mengubah angka batas di tempat lain.
