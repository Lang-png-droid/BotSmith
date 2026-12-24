# DESIGN: bot-jaga-grup

Angka batas kartu dan tombol wajib sama dengan `mesin-rust/inti/src/kartu.rs`.

## Batas karakter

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

## Tombol

| Aksi | Label | Gaya | `custom_id` |
| :---- | :---- | :---- | :---- |
| `peringatkan` | Peringatkan | Sekunder | `jg:<id>:peringatkan` |
| `hapus` | Hapus pesan | Bahaya | `jg:<id>:hapus` |
| `tendang` | Tendang | Bahaya | `jg:<id>:tendang` |
| `blokir` | Blokir | Bahaya | `jg:<id>:blokir` |

Masa aktif 300 detik; sapuan tiap 30 detik. Saat habis atau restart, kartu diubah dengan tombol nonaktif. Tidak ada ID Discord mentah di `custom_id`.

Aturan kepemilikan aksi: hanya staf (peran dari `config.toml`) atau pemilik server yang boleh membuat laporan (`!lapor`), melihat riwayat peringatan (`!peringatan <id>`), dan menekan tombol moderasi. Pengguna non-staf diabaikan tanpa balasan. Pelapor tidak boleh menekan tombol pada laporannya sendiri; tombol yang ditekan pihak lain ditolak dengan `E-0006`.

Tombol ke-5 `Batalkan` menandai panel selesai dengan hasil "Laporan dibatalkan". Kartu hasil menampilkan kolom `Eksekutor` berisi ID pengguna yang menekan tombol; peringatan menyimpan eksekutor di tabel `peringatan`. Alasan laporan dipakai sebagai alasan `tendang`/`blokir` ke Discord.

## Warna

| Makna | Hex |
| :---- | :---- |
| Tema | `#5865F2` |
| Berhasil | `#57F287` |
| Hati-hati | `#FEE75C` |
| Gagal | `#ED4245` |

## Data

`bot-saya/bot-jaga-grup/data.sqlite` berisi tabel `panel` dan `peringatan` (keduanya punya kolom `eksekutor`; database lama dimigrasi otomatis dengan `ALTER TABLE ... ADD COLUMN`), diabaikan git.

`bot-saya/bot-jaga-grup/config.toml` adalah data konfigurasi non-rahasia (diabaikan git), berisi satu atau lebih tabel `[[staff]]` dengan `id = "<role_id>"`. Contoh yang di-commit: `config.toml.example`. Tidak ada token atau rahasia di file ini.

## Format error

`E-0004` SQLite, `E-0005` gerbang tidak didukung, `E-0006` laporan/tombol ditolak, `E-0007` konfigurasi staff tidak valid (bot menolak nyala bila `config.toml` hilang/tidak valid saat fitur `jaga-grup` aktif; pesan `Konfigurasi staff tidak valid`). Detail mentah hanya di log lokal ter-redaksi.
