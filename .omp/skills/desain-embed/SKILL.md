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
| `TOMBOL_MAKS` | 5 |
| `LABEL_TOMBOL_MAKS` | 80 |
| `ID_TOMBOL_MAKS` | 100 |

Batas hard Discord: title 256, description 4096, field name 256, field value 1024, footer 2048, 25 field, total 6000.

## Warna

- Tema bot: `#5865F2` — dikunci tetap untuk semua bot di v0.2–v0.5, bukan konfigurasi per bot
- Berhasil: `#57F287`
- Hati-hati: `#FEE75C`
- Gagal: `#ED4245`

Warna tanda dikunci tetap; bot hanya mengganti warna tema.

## Kartu error

- Tampilkan `Kode: E-NNNN` + pesan maksimal 80 karakter: `E-0001` kirim/ubah pesan, `E-0004` SQLite, `E-0005` gerbang tidak didukung, `E-0006` laporan/tombol ditolak, `E-0007` konfigurasi staff tidak valid (`Konfigurasi staff tidak valid`).
- Detail mentah ke `%LOCALAPPDATA%/BotSmith/logs/<bot>.log` setelah token/password di-redaksi.
- Detail mentah **tidak pernah** masuk embed atau balasan MCP.

## v0.5

- Emoji biasa opsional (boleh dipakai, bukan wajib). Tidak ada ikon/gambar kustom.
- Tombol interaktif diizinkan: maksimal 5 per kartu, label maksimal 80, `custom_id` maksimal 100. Tombol mati setelah 300 detik atau saat bot nyala ulang.
- Laporan (`!lapor`), riwayat peringatan (`!peringatan <id>`), dan tombol moderasi Jaga Grup hanya untuk staf (peran dari `config.toml`) atau pemilik server; pengguna non-staf diabaikan tanpa balasan; pelapor tidak boleh menekan tombol pada laporannya sendiri.
- Panel laporan memakai 5 tombol (`Peringatkan`, `Hapus pesan`, `Tendang`, `Blokir`, `Batalkan`); kartu hasil menampilkan eksekutor dan alasan laporan dipakai untuk tendang/blokir.
- Jangan membuat susunan kartu baru per perintah; jangan mengubah angka batas di tempat lain.
