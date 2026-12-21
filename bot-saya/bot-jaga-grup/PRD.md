# PRD: bot-jaga-grup

## Ringkasan

Bot contoh BotSmith v0.3. Memakai balok Perintah Dasar dan Jaga Grup. Data panel disimpan di `bot-saya/bot-jaga-grup/data.sqlite`.

## Koneksi Discord

- `DISCORD_TOKEN` dibaca dari environment; bila kosong/tidak ada, bot keluar non-zero tanpa mencetak nilai token.
- Intents minimal: `GUILD_MESSAGES | MESSAGE_CONTENT`. Aktifkan **Message Content Intent** di portal Discord Developer.
- Setelah `Ready`, bot mencetak `BOTSMITH_SIAP` dan `BOTSMITH_UJI_OK` bila kartu balok aktif valid dan panel lama berhasil dinonaktifkan.
- Pesan dari bot lain diabaikan.

## Perintah

| Perintah | Perilaku |
| :---- | :---- |
| `ping`, `bantuan` | Perintah dasar v0.1. |
| `jaga-grup` | Kartu panduan Jaga Grup. |
| `lapor <alasan>` | Balas pesan anggota, lalu kirim kartu empat tombol. |

Tombol: `Peringatkan`, `Hapus pesan`, `Tendang`, `Blokir`. Hanya pelapor atau moderator yang boleh menekan. Tombol aktif 300 detik dan dinonaktifkan saat bot restart.

## Izin Discord

Diperlukan: kirim pesan/embed, hapus pesan, tendang anggota, blokir anggota. Dilarang: Administrator, Manage Guild, Manage Roles, Mention Everyone.

## Format error

- Kartu/balasan: `Kode: E-NNNN` + pesan maksimal 80 karakter.
- `E-0004` data SQLite, `E-0005` aksi gerbang tidak didukung, `E-0006` laporan/tombol ditolak.
- Detail mentah hanya ke `%LOCALAPPDATA%/BotSmith/logs/bot-jaga-grup.log` setelah redaksi.

## Non-goals

- Tidak ada balok musik, `songbird`, `ffmpeg`, `yt-dlp`.
- Tidak ada ikon/gambar kustom, pasang-lepas balok saat runtime, target Linux/HP.
- Tidak ada perubahan aturan server selain empat aksi di atas.
