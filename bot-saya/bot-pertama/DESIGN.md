# DESIGN: bot-pertama

Angka di sini wajib sama dengan `mesin-rust/inti/src/kartu.rs`.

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

| Makna | Hex |
| :---- | :---- |
| Tema bot | `#5865F2` |
| Berhasil | `#57F287` |
| Hati-hati | `#FEE75C` |
| Gagal | `#ED4245` |

Warna tema `#5865F2` dikunci tetap untuk semua bot di v0.1 (bukan konfigurasi per bot); warna tanda juga dikunci tetap.

## Format error

- Kartu: `Kode: E-0001` + pesan maksimal 80 karakter.
- Detail mentah ke `%LOCALAPPDATA%/BotSmith/logs/bot-pertama.log` setelah token/password di-redaksi.
- Detail mentah tidak pernah masuk embed atau balasan MCP.

## v0.1

- Emoji biasa bersifat opsional (boleh dipakai, bukan wajib); tanpa ikon/gambar kustom; tanpa tombol interaktif.
