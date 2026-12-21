# PRD: bot-pertama

## Ringkasan

Bot contoh BotSmith v0.1. Memakai balok Perintah Dasar saja dan terhubung ke Discord memakai `DISCORD_TOKEN` dari environment.

## Koneksi Discord

- `DISCORD_TOKEN` dibaca dari environment; bila kosong/tidak ada, bot mencetak pesan singkat dan keluar non-zero tanpa mencetak nilai token.
- Intents minimal: `GUILD_MESSAGES | MESSAGE_CONTENT`. Di portal Discord Developer, aktifkan **Message Content Intent** (privileged intent) agar isi pesan perintah terbaca.
- Setelah gateway mengirim `Ready`, bot mencetak `BOTSMITH_SIAP` ke stdout dan flush, lalu `BOTSMITH_UJI_OK` bila kartu `ping` dan `bantuan` lolos `validasi()` — kedua penanda ditunggu `uji(mode: "asli")`.
- Pesan dari bot lain/`author.bot` diabaikan.

## Perintah (v0.1)

Awalan `!`, `/`, atau tanpa awalan diterima (sesuai `balok-dasar`).

| Perintah | Perilaku |
| :---- | :---- |
| `ping` | Membalas kartu singkat berisi status hidup bot (warna berhasil `#57F287`). |
| `bantuan` | Membalas kartu daftar perintah yang tersedia (warna tema `#5865F2`). |

Pesan tak dikenal diabaikan. Kartu dikirim sebagai embed Discord (`title`, `description`, `color`, `fields`, `footer`). Error kirim hanya menampilkan `Kode: E-0001` + pesan ≤ 80 karakter; detail mentah ke log lokal setelah redaksi.

## Non-goals (v0.1)

- Tidak ada `balok-jaga-grup`, `balok-musik`, SQLite, tombol interaktif, ikon/gambar kustom.
- Tidak ada pasang-lepas balok saat runtime.
- Tidak ada target Linux/HP.
- Tidak ada penghapusan pesan, tendang/blokir anggota, atau perubahan aturan server.
