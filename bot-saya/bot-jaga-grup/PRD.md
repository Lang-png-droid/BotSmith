# PRD: bot-jaga-grup

## Ringkasan

Bot contoh BotSmith v0.5. Memakai balok Perintah Dasar dan Jaga Grup. Data panel dan peringatan disimpan di `bot-saya/bot-jaga-grup/data.sqlite`. Kepemilikan aksi: laporan dan tombol moderasi hanya untuk staf (peran dari `config.toml`) atau pemilik server.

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
| `lapor <alasan>` | Balas pesan anggota, lalu kirim kartu lima tombol. Hanya staf atau pemilik server; pengguna lain diabaikan tanpa balasan. |
| `peringatan <id>` | Tampilkan kartu riwayat peringatan anggota (jumlah, alasan, eksekutor, waktu). Hanya staf atau pemilik server; pengguna lain diabaikan tanpa balasan. |

Tombol: `Peringatkan`, `Hapus pesan`, `Tendang`, `Blokir`, `Batalkan`. Hanya staf (peran dari `config.toml`) atau pemilik server yang boleh membuat laporan (`!lapor`), melihat riwayat peringatan (`!peringatan`), dan menekan tombol moderasi; pelapor tidak boleh menekan tombol pada laporannya sendiri, dan pengguna non-staf diabaikan tanpa balasan. Tombol aktif 300 detik dan dinonaktifkan saat bot restart. Kartu hasil menampilkan eksekutor; alasan laporan dipakai sebagai alasan tendang/blokir. `Batalkan` menutup panel dengan hasil "Laporan dibatalkan" tanpa aksi moderasi.

## Konfigurasi staff (`config.toml`)

- `bot-saya/bot-jaga-grup/config.toml` berisi tabel `[[staff]]` dengan `id = "<role_id>"`; boleh lebih dari satu tabel. Non-rahasia, diabaikan git; contoh di `config.toml.example`.
- Jangan menaruh token atau rahasia lain di `config.toml`.
- Bila fitur `jaga-grup` aktif dan `config.toml` hilang atau tidak valid, bot menolak nyala (exit non-zero) dengan `Kode: E-0007` + pesan `Konfigurasi staff tidak valid` (≤ 80 karakter); detail mentah hanya ke log ter-redaksi.

## Izin Discord

Diperlukan: kirim pesan/embed, hapus pesan, tendang anggota, blokir anggota. Dilarang: Administrator, Manage Guild, Manage Roles, Mention Everyone.

## Format error

- Kartu/balasan: `Kode: E-NNNN` + pesan maksimal 80 karakter.
- `E-0004` data SQLite, `E-0005` aksi gerbang tidak didukung, `E-0006` laporan/tombol ditolak, `E-0007` konfigurasi staff tidak valid.
- Detail mentah hanya ke `%LOCALAPPDATA%/BotSmith/logs/bot-jaga-grup.log` setelah redaksi.

## Non-goals

- Tidak ada balok musik, `songbird`, `ffmpeg`, `yt-dlp`.
- Tidak ada ikon/gambar kustom, pasang-lepas balok saat runtime, target Linux/HP.
- Tidak ada perubahan aturan server selain empat aksi di atas.
