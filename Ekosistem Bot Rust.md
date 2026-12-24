# Ekosistem Bot Rust — Spesifikasi Kanonik BotSmith v0.5

Dokumen ini adalah spesifikasi kanonik **BotSmith v0.5**. Sumber keputusan: transkrip grill di `arsip/transkrip-grill-botsmith.md` (arsip, bukan aturan), rencana audit yang disetujui, keputusan stabilisasi v0.3, keputusan kepemilikan aksi v0.4, dan keputusan riwayat peringatan/eksekutor v0.5. Bila ada perbedaan, dokumen ini yang berlaku.

---

## Visi & Pengguna Sasaran

**BotSmith adalah bengkel untuk developer lepas yang membangun bot Discord dengan Rust.**

### Alasan Rust

Kontrol memori dan CPU, cepat, dan biner ringan. Rust dipilih karena hasilnya terasa saat bot berjalan.

### Masalah yang diatasi

1. Rust sulit dipelajari; kurva belajarnya tajam.
2. Ekosistem dependensi, tool, MCP, dan skill untuk bot Discord Rust belum tersebar luas.

### Isi bengkel

1. Aturan AI (`AGENTS.md`, `.omp/skills/`).
2. Satu aplikasi MCP dengan 4 tool (`rakit`, `satpam`, `uji`, `jaga_env`).
3. Skills omp sebagai buku aturan AI.
4. Kerangka Rust (`mesin-rust/inti/`, `balok-*`, `discord-tiruan/`).
5. Rangka awal per kategori bot di `bot-saya/`.

### Batas aktif

- v0.5 menyediakan **Perintah Dasar** (`bot-saya/bot-pertama/`) dan **Jaga Grup** (`bot-saya/bot-jaga-grup/`) dengan balok `dasar` dan `jaga-grup`, tanpa balok baru. v0.5 menambahkan riwayat peringatan (`!peringatan`), tombol `Batalkan`, dan pencatatan eksekutor/alasan moderasi.
- **Musik** (v1.0) ada di Roadmap, bukan target aktif; v0.5 hanya mempertahankan kontrak kepemilikan aksinya.
- Kategori bot lain tidak dibangun sebelum ditetapkan sebagai versi aktif baru.

---

## Status & Versi Aktif

**Versi aktif: BotSmith v0.5.** v0.5 menambah riwayat peringatan (`!peringatan <id>`), tombol `Batalkan` pada panel laporan, dan pencatatan eksekutor + alasan laporan untuk tendang/blokir; perilaku v0.4 (kepemilikan aksi) dipertahankan. v1.0 ada di bagian Roadmap dan bukan target aktif.

### Tabel versi (satu-satunya definisi versi)

| Versi | Yang Dibikin | Target Utama |
| :---- | :---- | :---- |
| **v0.1** | Gudang `target-bersama/`, `mesin-rust/inti/`, `mesin-rust/balok-dasar/`, `mesin-rust/discord-tiruan/`, satu MCP dengan 4 tool, `.env` dua lapis, kartu emoji biasa, dokumen `PRD.md`/`DESIGN.md`/`AGENTS.md`, skills, cetakan dokumen, satu `bot-saya/bot-pertama/` | Membuktikan alur rencana → rakit → satpam → uji tiruan berjalan dan folder bot tetap kecil |
| **v0.2** | Tambah `mesin-rust/balok-jaga-grup/`, data `SQLite` (`data.sqlite`), tombol interaktif yang mati saat bot nyala ulang, `bot-saya/bot-jaga-grup/` | Membuktikan bot bisa menyimpan data dan mengatur tombol dengan aman |
| **v0.3** (selesai) | Stabilisasi v0.2: redaksi log lebih luas, klaim panel atomik, sapuan kedaluwarsa lanjut setelah galat, pembersihan panel gagal, dan konsistensi versi | Membuktikan perilaku v0.2 tetap aman saat log dan panel menghadapi kondisi gagal |
| **v0.4** (selesai) | Kepemilikan aksi Jaga Grup: staf dari `config.toml` atau pemilik server saja yang boleh menekan tombol moderasi; kontrak tertulis voting pendengar untuk Musik v1.0 | Membuktikan tombol moderasi tidak bisa dipicu sembarang anggota, termasuk pelapor |
| **v0.5** (aktif) | Riwayat peringatan `!peringatan <id>`, tombol `Batalkan` (tombol ke-5), pencatatan eksekutor di panel/peringatan, dan alasan laporan sebagai alasan tendang/blokir | Membuktikan data moderasi dapat ditelusuri (siapa, kapan, alasan) tanpa dependensi atau balok baru |
| **v1.0** | Tambah `mesin-rust/balok-musik/`, cek alat suara luar saat nyala, tes file lagu mini (< 50 KB), ikon dan gambar buatan sendiri berukuran kecil | Ekosistem lengkap untuk 3 kategori utama |

### Cakupan v0.5 — yang MASUK

1. `!peringatan <id>` (hanya staf/pemilik server; pengguna lain diabaikan tanpa balasan) menampilkan kartu riwayat peringatan dari tabel `peringatan`: jumlah, daftar alasan, eksekutor, dan waktu. Input bukan ID angka atau di luar server → `E-0006`.
2. Tombol `Batalkan` sebagai tombol ke-5 panel laporan (masih dalam `TOMBOL_MAKS` = 5), hanya untuk `pemilik aksi`; menandai panel selesai dengan hasil "Laporan dibatalkan" tanpa aksi moderasi.
3. Eksekutor tombol disimpan di kolom `panel.eksekutor` dan ditampilkan di kartu hasil; peringatan menyimpan `eksekutor` di tabel `peringatan`.
4. Alasan laporan dipakai sebagai alasan `tendang`/`blokir` ke Discord (parameter `alasan` pada `GerbangDiscord::tendang`/`blokir`).
5. Migrasi otomatis SQLite untuk kolom `eksekutor` pada database lama (`ALTER TABLE ... ADD COLUMN` bila belum ada).
6. Pelabelan versi v0.5 di dokumentasi, skill, dan kaki kartu; tidak ada dependensi atau balok baru.

### Cakupan v0.4 — yang MASUK

1. `config.toml` per bot di `bot-saya/<bot>/`: tabel `[[staff]]` dengan `id = "<role_id>"`, boleh lebih dari satu tabel; non-rahasia dan diabaikan git. Contoh yang di-commit: `config.toml.example`.
2. Hanya staf (peran dari `config.toml`) atau pemilik server yang boleh membuat laporan (`!lapor`) dan menekan tombol moderasi Jaga Grup; pengguna non-staf yang mengetik `!lapor` diabaikan tanpa balasan; pelapor tidak boleh menekan tombol pada laporannya sendiri.
3. Bila `config.toml` hilang atau tidak valid saat fitur `jaga-grup` aktif: bot menolak nyala dengan exit non-zero, menampilkan `Kode: E-0007` + pesan maksimal 80 karakter (`Konfigurasi staff tidak valid`), dan detail mentah hanya ke log ter-redaksi.
4. Terminologi resmi kepemilikan aksi: `pemilik aksi` dan `voting pendengar`.
5. Kontrak tertulis Musik v1.0 (prinsip saja; ambang dan jendela waktu ditetapkan di rencana v1.0): pemohon adalah `pemilik aksi` untuk skip/pause; anggota lain memakai `voting pendengar` lewat reaksi emoji.
6. Pelabelan versi v0.4 di dokumentasi, skill, dan kaki kartu; tidak ada dependensi atau balok baru.

### Cakupan v0.3 — yang MASUK

1. `mesin-rust/inti/src/kode_error.rs`: redaksi nilai berkutip, variasi kunci rahasia, satu baris log per detail, panjang total detail dibatasi `LOG_DETAIL_MAKS`, dan tanpa awalan timestamp.
2. `mesin-rust/balok-jaga-grup/src/simpanan.rs`: klaim panel atomik; `isi_pesan_panel` menolak bila baris panel tidak ada, bukan karena hasil string kosong.
3. `mesin-rust/balok-jaga-grup/src/lib.rs`: klaim sebelum efek samping tombol, sapuan lanjut setelah galat `ubah_pesan`, dan penghapusan panel bila `isi_pesan_panel` gagal setelah `kirim`; bila penghapusan gagal, tandai panel `kedaluwarsa` sebelum mengembalikan error.
4. Tes `botsmith-uji` untuk redaksi, klaim ganda, sapuan gagal, dan panel gagal.
5. Pelabelan versi v0.3 di dokumentasi, skill, dan kaki kartu; tidak ada dependensi atau balok baru.

### Cakupan v0.2 — yang MASUK

1. `mesin-rust/balok-jaga-grup/` — laporan `!lapor <alasan>`, empat tombol (`peringatkan`, `hapus`, `tendang`, `blokir`), sapuan kedaluwarsa, nonaktif saat mulai.
2. `SQLite` lewat `rusqlite = { version = "0.44.0", default-features = false, features = ["bundled"] }`; data di `bot-saya/<bot>/data.sqlite`.
3. Tombol interaktif di `Kartu` (`GayaTombol`, `Tombol`, `TOMBOL_MAKS`, `LABEL_TOMBOL_MAKS`, `ID_TOMBOL_MAKS`); mati setelah 300 detik atau saat bot nyala ulang.
4. `GerbangDiscord` menambah `ubah_pesan`, `tendang`, `blokir` dengan default `E-0005`; `bot-pertama` tidak berubah perilakunya.
5. `bot-saya/bot-jaga-grup/` sebagai bot contoh v0.2.
6. MCP `rakit` menerima tiga kombinasi balok; `satpam` memisahkan izin selalu terlarang dan izin khusus Jaga Grup; root `.gitignore` memuat pola `bot-saya/**/data.sqlite*`.
7. Dokumentasi, skills, dan CI mengikuti cakupan v0.2.

### Cakupan v0.1 — yang MASUK (historis)

1. `target-bersama/` sebagai satu-satunya gudang rakitan, diarahkan lewat `.cargo/config.toml`.
2. `mesin-rust/inti/` — kerangka bot, `Kartu`, `KodeError`, validator kartu, `trait GerbangDiscord`.
3. `mesin-rust/balok-dasar/` — balok pertama: perintah `ping` dan `bantuan`.
4. `mesin-rust/discord-tiruan/` — implementasi tiruan `GerbangDiscord` untuk uji tanpa internet.
5. `mcp/` — satu aplikasi MCP (`botsmith-mcp`) dengan 4 tool: `rakit`, `satpam`, `uji`, `jaga_env`.
6. Kebijakan `.env` dua lapis: `.gitignore` + guard omp + `satpam`.
7. Kartu emoji biasa (tanpa ikon/gambar buatan sendiri).
8. Dokumen `PRD.md`, `DESIGN.md`, `AGENTS.md` dan cetakan dokumen.
9. Skills omp di `.omp/skills/`: `rencana`, `izin-aman`, `desain-embed`, `racik-rust`.
10. Satu bot contoh: `bot-saya/bot-pertama/`.

### Terminologi kepemilikan aksi

- **`pemilik aksi`** — pihak yang berhak menjalankan aksi. Untuk moderasi Jaga Grup: staf (peran dari `config.toml`) atau pemilik server. Untuk Musik v1.0: pemohon yang meminta lagu (skip/pause).
- **`voting pendengar`** — permintaan anggota lain terhadap lagu yang sedang diputar di Musik v1.0, disampaikan lewat reaksi emoji; ambang dan jendela waktu ditetapkan di rencana v1.0.

### Cakupan v0.2–v0.5 — yang TIDAK MASUK

- `mesin-rust/balok-musik/`
- Ikon dan gambar buatan sendiri
- Pasang-lepas balok saat runtime (balok dipilih lewat feature saat dirakit)
- Target Linux atau ponsel
- `songbird`, `ffmpeg`, `yt-dlp`

### Toolchain

- Rust/Cargo **1.97.0**, target Windows saja untuk v0.5. Jangan klaim dukungan Linux/HP.
- Workspace root `Cargo.toml`:

```toml
[workspace]
members = [
  "mesin-rust/inti",
  "mesin-rust/balok-dasar",
  "mesin-rust/discord-tiruan",
  "mesin-rust/balok-jaga-grup",
  "mcp",
  "bot-saya/bot-pertama",
  "bot-saya/bot-jaga-grup",
]
resolver = "2"

[profile.release]
opt-level = "z"
lto = "thin"
codegen-units = 1
panic = "abort"
strip = true
```

- `.cargo/config.toml` (root):

```toml
[build]
target-dir = "target-bersama"
```

Cargo membaca config dari cwd dan parent; path relatif dihitung dari parent direktori `.cargo`, yaitu root proyek. Berlaku walau `cargo` dipanggil dari `bot-saya/bot-pertama/`.

- Dependensi v0.1 (tetap):
  - `serenity = { version = "0.12.5", default-features = false, features = ["builder", "cache", "client", "gateway", "http", "model", "native_tls_backend", "utils"] }` — **penyimpangan dari daftar fitur rencana yang disetujui, atas dasar kebutuhan (approved-by-necessity)**: `rustls_backend` diganti `native_tls_backend` karena tidak ada patch semver-kompatibel untuk `rustls`/`rustls-webpki` dan gerbang keamanan pemilik mensyaratkan `cargo audit` lulus. Versi `0.12.5` dan `default-features = false` tidak berubah; fitur lain tidak berubah.
  - `tokio = { version = "1", features = ["macros", "rt-multi-thread", "signal"] }`
  - `rmcp = { version = "3.16.0", default-features = false, features = ["server", "macros", "transport-io"] }`
  - `dotenvy = "0.15"` — hanya untuk memuat `.env` ke child process di `uji(asli)` melalui `dotenvy::from_path_iter`.
  - Crate `mcp/` (`botsmith-mcp`) juga mendeklarasikan `serde`, `serde_json`, dan `sha2` untuk skema JSON tool MCP dan keluaran `sha256`; ketiganya disetujui untuk v0.1.
- `cargo update` setelah perbaikan TLS menghapus `tokio-rustls`, `rustls` 0.22.4, `rustls-webpki` 0.102.8, dan `webpki-roots`; menambahkan `native-tls`, `tokio-native-tls` 0.3.1, dan `vcpkg`.
- Dependensi v0.2: `rusqlite = { version = "0.44.0", default-features = false, features = ["bundled"] }` (disetujui pemilik lewat rencana v0.2; `bundled` menyertakan SQLite modern, `libsqlite3-sys 0.41.0`). `tokio` bot v0.2 memakai fitur tambahan `time` untuk penyapu tombol.
- `songbird = "0.6.1"` hanya untuk roadmap v1.0, bukan dependensi v0.2.
- Prasyarat `satpam`: `cargo install cargo-audit --locked`. `satpam` menjalankan `cargo audit --deny warnings` dan memblokir bila gagal atau tool belum ada (kode `E-AUDIT-TOOL`).

### Ukuran biner (terukur)

- Hasil ukur rilis v0.1 lewat MCP `rakit` (`--no-default-features --features dasar`, setelah `PLAN.md` disetujui): `target-bersama/release/bot-pertama.exe` = **3877376 byte** (sekitar 3.7 MB), sha256 `ee1c01f5649d05281f1e10953e7eecc3607f99b4ed3c4ebb101431e974973eef`.
- Hipotesis **5–12 MB TIDAK terpenuhi**: biner terukur jauh lebih kecil. Angka 5–12 MB tetap dicatat hanya sebagai target/hipotesis yang tidak tercapai, bukan fakta.
- Klaim ukuran folder proyek **"50 MB"** belum terverifikasi. Jangan jadikan angka acuan.
- Satu-satunya angka ukuran yang sah adalah hasil ukur artefak di `target-bersama/release/`.

---

## Keputusan Terkunci

1. **Bentuk ekosistem:** kotak perkakas AI (skills + MCP) + kerangka mesin Rust (cetakan inti + balok fitur).
2. **Cara pasang balok:** saklar saat dirakit (Cargo feature). Balok yang tidak dipilih tidak ikut masuk binary. Tidak ada pasang-lepas saat runtime.
3. **Gudang rakitan:** semua hasil rakitan ke `target-bersama/`; folder bot tetap kecil.
4. **Tahap rencana:** AI wajib menulis `PRD.md`, `PLAN.md`, `DESIGN.md` lalu berhenti menunggu persetujuan pemilik. Status persetujuan ada di front matter `PLAN.md`.
5. **Tahap uji:** `discord-tiruan` dulu (offline), baru server Discord asli.
6. **Satpam galak:** blokir otomatis. AI tidak pernah melihat token. Rakitan berhenti bila ada token bocor, izin berlebih, atau audit paket gagal.
7. **Kunci `.env` dua lapis:** `.env` + `.gitignore` + guard omp + `satpam`. Lihat bagian Keamanan.
8. **Desain kartu:** satu cetakan baku dari `mesin-rust/inti/`; tiap bot hanya ganti warna tema. Warna tanda (berhasil/hati-hati/gagal) dikunci tetap.
9. **Teks panjang:** dipotong rapi dengan `...`; detail error diumpetkan, kartu hanya menampilkan kode pendek.
10. **Ikon/gambar:** v0.2–v0.5 hanya emoji biasa. Ikon/gambar sendiri masuk v1.0.
11. **Bentuk MCP:** satu aplikasi MCP dengan 4 tool.
12. **Lingkungan kerja:** Windows dulu untuk v0.2–v0.5.
13. **Nama:** **BotSmith**.
14. **Versi aktif:** v0.5. v1.0 adalah roadmap.
15. **Pemisahan tugas:** Skills = buku aturan untuk AI. MCP = tangan pelaksana (rakit, uji, satpam, jaga `.env`).

---

## Peta Folder

```text
botsmith/
├── .cargo/
│   └── config.toml              # target-dir = "target-bersama"
├── .omp/
│   ├── config.yml               # guard agen: approval + toolInterceptor
│   ├── mcp.json                 # pendaftaran server MCP botsmith
│   └── skills/
│       ├── rencana/SKILL.md
│       ├── izin-aman/SKILL.md
│       ├── desain-embed/SKILL.md
│       └── racik-rust/SKILL.md
├── target-bersama/              # gudang rakitan bersama (di-ignore git)
├── mesin-rust/
│   ├── inti/                    # Kartu, KodeError, validator, trait GerbangDiscord
│   ├── balok-dasar/             # perintah ping, bantuan
│   ├── balok-jaga-grup/         # laporan, tombol, SQLite
│   └── discord-tiruan/          # GerbangDiscord tiruan + tes
├── mcp/                         # crate botsmith-mcp (4 tool)
├── bot-saya/
│   └── bot-pertama/
│       ├── Cargo.toml           # [features] default = [] ; dasar = ["dep:botsmith-dasar"]
│       ├── .env                 # token asli (diblokir dari agen)
│       ├── .env.example         # DISCORD_TOKEN= (boleh dibaca agen)
│       ├── .gitignore
│       ├── PLAN.md
│       ├── PRD.md
│       └── DESIGN.md
│   └── bot-jaga-grup/
│       ├── Cargo.toml           # [features] default = [] ; dasar ; jaga-grup
│       ├── .gitignore
│       ├── data.sqlite          # data runtime (di-ignore git)
│       ├── PLAN.md
│       ├── PRD.md
│       └── DESIGN.md
├── AGENTS.md                    # aturan agen untuk repo ini
├── .gitignore                   # root ignore
└── Ekosistem Bot Rust.md        # spesifikasi kanonik (dokumen ini)
```

Catatan:
- Tidak ada `cetakan-dokumen/` terpisah; templat ada di `bot-saya/<bot>/` (`PLAN.md`, `PRD.md`, `DESIGN.md`). `AGENTS.md` hanya satu di root, bukan per bot.
- Tidak ada folder terpisah untuk tool rakit, penguji, satpam, atau penjaga env; keempatnya adalah tool di dalam satu crate `botsmith-mcp`.
- `arsip/transkrip-grill-botsmith.md` adalah arsip transkrip asli; bukan aturan.
- Tidak ada `skills/` di root; skill omp ada di `.omp/skills/<nama>/SKILL.md`.
- `GerbangDiscord::hapus_pesan` di `bot-pertama` tetap no-op; `ubah_pesan`, `tendang`, dan `blokir` punya default `E-0005` sehingga Perintah Dasar tidak punya izin menghapus/mengubah pesan, mengeluarkan, atau memblokir anggota.

---

## Alur Work

Alur berpintu. Jangan melompati pintu.

1. **Rencana.** Salin templat ke `bot-saya/<bot>/`. Isi `PRD.md`, `PLAN.md`, `DESIGN.md`. `PLAN.md` mulai dengan `status: draf`, `approved_by: ""`, `approved_at: ""`. **Berhenti dan tunggu pemilik.**
2. **Persetujuan (pemilik saja).** Pemilik mengubah nilai `status` di front matter `PLAN.md` menjadi `disetujui`, mengisi `approved_by` dan `approved_at`. Agen dilarang menetapkan nilai `status` menjadi `disetujui`.
3. **Rakit.** Agen memanggil MCP `rakit({bot, balok})`. `rakit` menolak bila `status` PLAN bukan `disetujui` atau `approved_by` kosong. `balok` menerima tepat `["dasar"]`, `["jaga-grup"]`, atau `["dasar","jaga-grup"]`; daftar kosong, duplikat, atau balok lain ditolak. Build memakai `--no-default-features --features <fitur>`. Artefak ke `target-bersama/release/`.
4. **Satpam.** Agen memanggil `satpam({bot})`. Wajib lulus sebelum `uji`. Bila gagal, berhenti dan laporkan `kode_temuan` saja.
5. **Uji tiruan.** Agen memanggil `uji({bot, mode: "tiruan"})`. Wajib lulus.
6. **Uji asli.** Hanya setelah `satpam` dan `uji(tiruan)` lulus: `uji({bot, mode: "asli"})`. `.env` dimuat via `dotenvy::from_path_iter` langsung ke child process saja.

State machine persetujuan disimpan di `bot-saya/<bot>/.botsmith-status.json`:

```text
draf → disetujui → satpam_lulus → tiruan_lulus → asli_diizinkan
```

File menyimpan hash `PLAN.md`. Perubahan `PLAN.md` membatalkan semua status lulus (kembali ke `draf`).

---

## Keamanan

### Kebijakan token

1. Token hanya disimpan di `bot-saya/<bot>/.env`. Tidak ada lokasi lain.
2. Agen hanya boleh membaca dan membuat `.env.example` berisi `DISCORD_TOKEN=` tanpa nilai.
3. Agen dilarang membuka, membaca, menyalin, mencetak, atau mengubah `.env`, `.env.local`, `.env.backup`, `.env.*`, atau file rahasia lain.
4. Root `.gitignore` wajib memuat:

```gitignore
.env
.env.*
!.env.example
target/
target-bersama/
bot-saya/**/target/
logs/
bot-saya/**/data.sqlite*
```

   Root `.gitignore` adalah otoritatif dan memuat 8 pola di atas. `bot-saya/bot-pertama/.gitignore` hanya berisi `.env` dan `target/`.
   Data runtime `bot-saya/bot-jaga-grup/data.sqlite` juga diabaikan dan tidak boleh dibagikan.

5. Token, sandi, dan kunci rahasia dilarang ditulis ke kode, tes, log, atau balasan obrolan.

### Batas penegakan (wajib dipahami)

1. Aturan approval dan `toolInterceptor` omp adalah **kebijakan agen, BUKAN sandbox OS**. Jangan menjanjikan jaminan tingkat OS.
2. Aturan itu hanya mengikat agen omp yang memuat config proyek (`.omp/config.yml`), bukan manusia yang menjalankan perintah manual, bukan terminal biasa, bukan agen lain di luar omp.
3. Jaminan tingkat OS butuh ACL/akun terpisah; itu di luar cakupan v0.2–v0.5.
4. **Jangan menjalankan omp dari dalam folder bot** (`bot-saya/<bot>/`) karena omp memuat `.env` terdekat untuk kredensial provider. Jalankan omp dari root proyek.
5. `tools.restrictedFolders` hanya memaksa prompt, bukan hard block; `bash.patterns` tidak mengubah `eval`, sehingga `tools.approval.eval: deny` wajib.
6. Config enforcement omp di `.omp/config.yml`: `toolInterceptor.enabled: true` dengan dua rule — (a) blokir akses pola `.env` (kecuali `.env.example`) di semua tool; (b) blokir penulisan status persetujuan `disetujui` oleh tool tulis/edit/bash/eval. Ditambah `tools.approval.eval: deny`.
7. Pemeriksaan izin berlebih oleh `satpam`: di Unix memeriksa mode bits; di Windows std tidak dapat membaca ACL sehingga pemeriksaan izin adalah no-op. Jangan klaim penegakan ACL Windows.

### Persetujuan `PLAN.md`

- Front matter awal: `status: draf`, `approved_by: ""`, `approved_at: ""`.
- Hanya pemilik proyek yang mengubah nilai `status` menjadi `disetujui`.
- `approved_at` adalah metadata yang ditulis pemilik; v0.2–v0.5 tidak mensyaratkan format tertentu.
- `satpam` dan `rakit` menolak bila `status != disetujui` atau `approved_by` kosong.

### Batas izin per balok

| Balok | Izin maksimal | Izin dilarang |
| :---- | :---- | :---- |
| **Perintah Dasar** (v0.1) | Membaca perintah dan membalas pesan | Menghapus pesan, mengeluarkan anggota, mengubah aturan server |
| **Jaga Grup** (v0.2, aktif di v0.3–v0.5) | Menghapus pesan pelanggar, memberi peringatan, mengeluarkan/memblokir anggota, melihat riwayat peringatan, membatalkan laporan; **hanya staf (peran dari `config.toml`) atau pemilik server yang boleh melapor dan menekan tombol moderasi** | Menghapus saluran utama, mengatur peran pemilik, mengubah pengaturan inti server |
| **Musik** (v1.0, roadmap) | Masuk ruang suara dan memutar audio | Mengelola pesan, mengatur anggota, mengubah pengaturan server |

Di Jaga Grup, laporan (`!lapor`) dan tombol moderasi hanya untuk staf (peran dari `config.toml`) atau pemilik server; pengguna non-staf yang mengetik `!lapor` diabaikan tanpa balasan. Pelapor tidak boleh menekan tombol pada laporannya sendiri. Bila `config.toml` hilang atau tidak valid saat fitur `jaga-grup` aktif, bot menolak nyala (`E-0007`).

`GerbangDiscord::hapus_pesan` ada sebagai no-op di `bot-pertama` v0.1 untuk persiapan v0.2; Perintah Dasar tetap tidak punya izin menghapus pesan. `ubah_pesan`, `tendang`, dan `blokir` default `E-0005` di `GerbangDiscord`.

### Daftar blokir otomatis `satpam`

- Token bocor: pola token/sandi/kunci rahasia di kode, teks, atau catatan.
- `.gitignore`: root `.gitignore` wajib ada dan memuat 8 pola wajib (`.env`, `.env.*`, `!.env.example`, `target/`, `target-bersama/`, `bot-saya/**/target/`, `logs/`, `bot-saya/**/data.sqlite*`). Tiap pola yang hilang dilaporkan sebagai `E-GITIGNORE:<pola>`. Catatan: root `.gitignore` juga mengabaikan `bot-saya/**/config.toml`, dan `.gitignore` lokal bot mengabaikan `config.toml`; keduanya bukan bagian dari 8 pola wajib dan tidak diperiksa `E-GITIGNORE`.
- File `.env.*` selain `.env.example` (mis. `.env.backup`) di folder bot: diblokir dengan `E-ENV-GANDA`; isi file tidak pernah dibaca.
- Izin berlebih melebihi batas tabel: `satpam` memindai file `.rs` di `bot-saya/<bot>/src/` dan `Cargo.toml` bot. Identifier selalu terlarang: `ADMINISTRATOR`, `MANAGE_GUILD`, `MANAGE_ROLES`, `MENTION_EVERYONE` dan bentuk PascalCase-nya (`Administrator`, `ManageGuild`, `ManageRoles`, `MentionEveryone`). Identifier khusus Jaga Grup: `KICK_MEMBERS`, `BAN_MEMBERS`, `MANAGE_MESSAGES` dan bentuk PascalCase-nya (`KickMembers`, `BanMembers`, `ManageMessages`); diizinkan hanya bila `Cargo.toml` bot memuat token `jaga-grup`. Bila ditemukan dilaporkan `E-IZIN-BALOK`. No-op `hapus_pesan` tidak memicu.
- Status persetujuan `PLAN.md` bukan `disetujui` / `approved_by` kosong.
- `cargo audit --deny warnings` gagal (`E-AUDIT-GAGAL`), gagal mengambil advisory DB setelah retry (`E-AUDIT-NETWORK`), atau `cargo-audit` tidak terpasang (`E-AUDIT-TOOL`).
- `satpam` tidak pernah mengembalikan isi file sensitif.
- `kode_temuan` (mis. `E-AUDIT-TOOL`) adalah kode temuan MCP, namespace terpisah dari kode error kartu `KodeError` (`E-NNNN`, `KODE_ERROR_MAKS` = 8). Panjang kode temuan MCP tidak dibatasi `KODE_ERROR_MAKS`.

### Log error

- Detail mentah error ditulis ke `%LOCALAPPDATA%/BotSmith/logs/<bot>.log` setelah token/password di-redaksi, satu baris per detail, maksimal `LOG_DETAIL_MAKS` karakter.
- Detail mentah tidak pernah masuk embed atau balasan MCP.

---

## Desain Kartu

Semua balok memakai satu cetakan kartu dari `mesin-rust/inti/`. Angka di bawah wajib sama dengan konstanta di `mesin-rust/inti/src/kartu.rs`.

### Konstanta batas (karakter)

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

- Perhitungan memakai `chars()`, bukan byte.
- Pemotongan menyisakan 3 karakter untuk `...`.

### Batas hard Discord (validator juga menegakkan)

- title 256
- description 4096
- field name 256
- field value 1024
- footer 2048
- 25 field
- total 6000

### Warna

| Makna | Hex |
| :---- | :---- |
| Tema bot | `#5865F2` |
| Berhasil (sukses) | `#57F287` |
| Hati-hati (peringatan) | `#FEE75C` |
| Gagal (error) | `#ED4245` |

Warna tema `#5865F2` dikunci tetap untuk semua bot di v0.2–v0.5 (bukan konfigurasi per bot); warna tanda juga dikunci tetap di semua bot.

### Format kartu error

- Baris kode: `Kode: E-0001`, `E-0002`, `E-0003`, `E-0004` (SQLite), `E-0005` (gerbang tidak didukung), `E-0006` (laporan/tombol ditolak), atau `E-0007` (konfigurasi staff tidak valid); kode maksimal `KODE_ERROR_MAKS` = 8 karakter, format `E-NNNN`.
- Pesan: maksimal 80 karakter.
- Detail mentah ditulis ke `%LOCALAPPDATA%/BotSmith/logs/<bot>.log` setelah token/password di-redaksi; tidak pernah masuk embed atau balasan MCP.
- Kode error kartu (`KodeError`, format `E-NNNN`, panjang maksimal `KODE_ERROR_MAKS` = 8) adalah namespace terpisah dari kode temuan MCP `satpam` (mis. `E-AUDIT-TOOL`); panjang kode temuan MCP tidak dibatasi `KODE_ERROR_MAKS`.

### Bentuk kartu

1. Satu susunan baku: garis warna, judul, isi, kolom baris, catatan bawah (footer).
2. v0.2–v0.5 memakai emoji biasa sebagai opsional (boleh dipakai, bukan wajib); tanpa ikon/gambar buatan sendiri.
3. v0.2–v0.5 boleh memakai tombol interaktif (maksimal 5 per kartu, label maksimal 80, `custom_id` maksimal 100); tombol nonaktif setelah 300 detik atau saat bot nyala ulang.

### Pemeriksaan wajib di `discord-tiruan`

- Tidak ada teks kartu melewati batas.
- Tidak ada potongan error mentah atau rahasia di kartu.
- Warna tanda sesuai status (berhasil/hati-hati/gagal).

---

## Kontrak MCP

Satu aplikasi MCP Rust stdio, crate `botsmith-mcp` di `mcp/`. Empat tool dengan kontrak tetap:

### 1. `rakit`

```text
rakit({ bot, balok }) -> { status, exe_path, size_bytes, sha256, alasan }
```

- Menerima tepat `["dasar"]`, `["jaga-grup"]`, atau `["dasar","jaga-grup"]`. Daftar kosong, duplikat, atau balok lain (termasuk `musik`) ditolak.
- Menolak bila `status` PLAN bukan `disetujui` atau `approved_by` kosong.
- Build: `--no-default-features --features <fitur>` (`dasar`, `jaga-grup`, atau `dasar,jaga-grup`).
- Artefak ke `target-bersama/release/`.
- Saat ditolak, `alasan` berisi kode pendek: `E-EXE-TERKUNCI` (exe bot masih berjalan), `E-BUILD-GAGAL`/`E-CARGO`, `E-PLAN`, `E-BALOK`, `E-ARTEFAK`, atau kode nama bot.

### 2. `satpam`

```text
satpam({ bot }) -> { status, kode_temuan: string[] }
```

- Memeriksa: pola token di kode/teks, 8 pola wajib root `.gitignore` (`E-GITIGNORE:<pola>`), file `.env.*` selain `.env.example` di folder bot (`E-ENV-GANDA`), izin balok terlarang di `.rs` `bot-saya/<bot>/src/` dan `Cargo.toml` bot (`E-IZIN-BALOK`, dengan pemisahan izin selalu terlarang vs izin khusus Jaga Grup), izin file `.env` (Unix mode bits; Windows no-op), status persetujuan PLAN, `cargo audit --deny warnings`.
- `satpam` tidak memeriksa izin bot di server Discord (mis. Administrator); itu keputusan pemilik server dan di luar jangkauan MCP.
- Tidak pernah mengembalikan isi file sensitif.
- Blokir bila `cargo-audit` tidak terpasang (`E-AUDIT-TOOL`), bila audit gagal karena jaringan setelah retry (`E-AUDIT-NETWORK`), atau karena temuan (`E-AUDIT-GAGAL`).
- `kode_temuan` (mis. `E-AUDIT-TOOL`) adalah kode temuan MCP, namespace terpisah dari `KodeError` kartu (`E-NNNN`, `KODE_ERROR_MAKS` = 8).

### 3. `uji`

```text
uji({ bot, mode }) -> { status, mode, ringkasan }
```

- `mode` = `tiruan` | `asli`.
- `asli` hanya diizinkan setelah `satpam` lulus dan `uji(tiruan)` lulus.
- `uji(asli)` memuat `.env` via `dotenvy::from_path_iter` langsung ke child process saja (nilai tidak pernah dicetak atau dikembalikan).
- `uji(asli)` menjalankan exe dengan stdout dan stderr piped, lalu menunggu dua baris stdout: `BOTSMITH_SIAP` (bot mencapai Discord Ready) dan `BOTSMITH_UJI_OK` (kartu balok aktif lolos `validasi()`, dan untuk Jaga Grup panel lama berhasil dinonaktifkan), dengan timeout 60 detik. Bila kedua penanda terlihat: child di-kill + wait, hasil `status: "lulus"`. Bila child keluar sebelum kedua penanda atau timeout: child di-kill + wait, stderr dipetakan ke kode pendek yang aman (`E-TOKEN-KOSONG`, `E-KLIEN`, `E-GATEWAY`, `E-KONFIG` dari `"Konfigurasi staff tidak valid"`, atau `E-PENANDA`; `E-PROSES` bila spawn gagal) dan teks mentah stderr tidak pernah dikembalikan. Lulus hanya bila kedua penanda terlihat.

### 4. `jaga_env`

```text
jaga_env({ bot }) -> { ada_env, ada_example, kunci: ["DISCORD_TOKEN"], ukuran_env }
```

- Tidak pernah mengembalikan nilai env.
- `kunci` berisi nama kunci saja.
- Read-only dan boleh dipanggil kapan saja tanpa menunggu tahap lain.

### State machine

Disimpan di `bot-saya/<bot>/.botsmith-status.json` dengan skema kanonik:

```json
{ "tahap": "<string>", "hash_plan": "<sha256 hex>" }
```

Urutan `tahap`: `draf → disetujui → satpam_lulus → tiruan_lulus → asli_diizinkan`.

Perubahan `hash_plan` (hash `PLAN.md`) membatalkan semua tahap lulus (kembali ke `draf`).

---

## Rencana Uji

1. **Unit test (`botsmith-uji`):** batas kartu (setiap konstanta termasuk tombol), perhitungan `chars()` + cadangan 3 untuk `...`, unicode (emoji/aksara multi-byte), redaksi error (token/password hilang dari log), feature gating (balok non-aktif tidak ada di binary), Jaga Grup (tombol, kedaluwarsa, restart, SQLite).
2. **Uji tiruan (`discord-tiruan`):** implementasi `GerbangDiscord` tiruan menyimpan pemanggilan untuk assertion; fokus pada embed dan error; warna sesuai status; tidak ada detail error mentah.
3. **Uji asli:** hanya setelah `satpam` dan `uji(tiruan)` lulus; `.env` dimuat `dotenvy` ke child process.
4. **Audit dependensi:** `cargo audit --deny warnings` (via `satpam`).

---

## Kriteria Selesai Versi Lama (historis)

Kriteria selesai v0.1 dan v0.2 dipindahkan ke `arsip/sejarah-versi.md`.

---

## Roadmap

Roadmap bukan izin untuk membangun fitur yang belum aktif. Versi aktif tetap v0.5; v1.0 belum aktif sampai rencana v1.0 disetujui pemilik. Urutan versi setelah v0.1 adalah v0.2, v0.3, v0.4, v0.5, lalu v1.0.

### v0.5 — Riwayat Peringatan & Eksekutor (aktif)

Tujuan: data moderasi dapat ditelusuri — siapa yang menekan aksi, kapan, dan dengan alasan apa — plus riwayat peringatan dan tombol batal, tanpa dependensi atau balok baru.

Cakupan:
- `!peringatan <id>` hanya untuk staf/pemilik server; menampilkan kartu riwayat peringatan (jumlah, alasan, eksekutor, waktu).
- Tombol ke-5 `Batalkan` pada panel laporan; hanya `pemilik aksi`; hasil "Laporan dibatalkan".
- Kolom `eksekutor` di `panel` dan `peringatan` (dengan migrasi SQLite otomatis); kartu hasil menampilkan eksekutor.
- `GerbangDiscord::tendang`/`blokir` menerima `alasan` dan meneruskannya ke Discord.
- Pelabelan versi v0.5 di dokumentasi, skill, dan kaki kartu; tidak ada dependensi atau balok baru.

Prasyarat mulai:
- v0.4 selesai.

Kriteria selesai:
- `!peringatan`, `Batalkan`, eksekutor, dan alasan tendang/blokir berfungsi dan lolos uji tiruan.
- Perilaku v0.4 (kepemilikan aksi, `E-0007`) tetap lolos uji tiruan dan uji asli; `cargo audit --deny warnings` lulus.
- Tidak ada dependensi atau balok baru.

Status: implementasi v0.5 selesai; hasil verifikasi dicatat di `README.md`.

### v0.4 — Kepemilikan Aksi (selesai)

Tujuan: memastikan tombol moderasi Jaga Grup hanya bisa ditekan oleh `pemilik aksi` yang sah (staf atau pemilik server), dan mencatat kontrak kepemilikan aksi Musik untuk v1.0.

Cakupan:
- `config.toml` per bot berisi tabel `[[staff]]` dengan `id = "<role_id>"` (boleh lebih dari satu); non-rahasia dan diabaikan git; contoh `config.toml.example` di-commit.
- Laporan (`!lapor`) dan tombol moderasi Jaga Grup hanya untuk staf (peran dari `config.toml`) atau pemilik server; pengguna non-staf yang mengetik `!lapor` diabaikan tanpa balasan; pelapor tidak boleh menekan tombol pada laporannya sendiri.
- `config.toml` hilang/tidak valid saat fitur `jaga-grup` aktif: bot menolak nyala, exit non-zero, `Kode: E-0007` + pesan `Konfigurasi staff tidak valid` (≤ 80 karakter); detail mentah ke log ter-redaksi.
- Kontrak Musik v1.0 (prinsip saja): pemohon adalah `pemilik aksi` untuk skip/pause; anggota lain memakai `voting pendengar` lewat reaksi emoji. Tanpa `balok-musik`, `songbird`, ffmpeg/yt-dlp, atau kode musik di v0.4.
- Pelabelan versi v0.4 di dokumentasi, skill, dan kaki kartu; tidak ada dependensi atau balok baru.

Prasyarat mulai:
- v0.3 selesai.

Kriteria selesai:
- Laporan (`!lapor`) dan tombol moderasi hanya untuk staf/pemilik server; pengguna non-staf diabaikan tanpa balasan; pelapor ditolak saat menekan tombol.
- `config.toml` hilang/tidak valid menggagalkan start `jaga-grup` dengan `E-0007`.
- Perilaku v0.3 tetap lolos uji tiruan dan uji asli; `cargo audit --deny warnings` lulus.
- Tidak ada dependensi, balok, atau kode musik baru.

Status: implementasi v0.4 selesai; hasil verifikasi dicatat di `README.md`.

### v0.3 — Stabilisasi v0.2 (selesai)

Tujuan: menjaga perilaku v0.2 tetap aman tanpa menambah dependensi, balok, atau fitur v1.0.

Cakupan:
- `mesin-rust/inti/`: redaksi log mencakup nilai berkutip dan variasi kunci rahasia; detail log satu baris dan dibatasi.
- `mesin-rust/balok-jaga-grup/`: klaim panel atomik sebelum efek samping, sapuan lanjut setelah galat `ubah_pesan`, panel dihapus bila ID pesan gagal disimpan.
- Tes offline untuk redaksi, klaim ganda, sapuan gagal, dan panel gagal.

Prasyarat mulai:
- v0.2 selesai.

Kriteria selesai:
- Perilaku v0.2 tetap lolos uji tiruan dan uji asli.
- `cargo audit --deny warnings` lulus.
- Tidak ada dependensi atau balok baru.

Status: implementasi v0.3 selesai; hasil verifikasi dicatat di `README.md`.

### v1.0 — Musik, suara, ikon (belum aktif)

Tujuan: ekosistem lengkap untuk 3 kategori utama (Perintah Dasar, Jaga Grup, Musik).

Cakupan:
- `mesin-rust/balok-musik/`: masuk ruang suara dan memutar audio. Dilarang: mengelola pesan, mengatur anggota, mengubah pengaturan server.
- Cek alat suara luar saat nyala; dependensi `songbird` dan alat suara luar (`ffmpeg`/`yt-dlp` bila perlu) wajib disetujui pemilik sebelum ditambahkan.
- Tes file lagu mini (< 50 KB).
- Ikon dan gambar buatan sendiri berukuran kecil dengan cadangan emoji.
- Kontrak kepemilikan aksi Musik (prinsip; ambang dan jendela waktu ditetapkan di rencana v1.0): pemohon adalah `pemilik aksi` untuk skip/pause; anggota lain memakai `voting pendengar` lewat reaksi emoji.
- MCP: `rakit` diperluas untuk menerima balok `musik` (detail kombinasi ditetapkan di rencana v1.0); `satpam` memeriksa izin balok Musik sesuai tabel batas izin; `uji` mencakup uji tiruan musik dan uji asli.

Prasyarat mulai:
- v0.5 selesai (kriteria selesai terpenuhi).
- Rencana v1.0 disetujui pemilik.
- Dependensi `songbird` dan alat suara luar disetujui pemilik.

Kriteria selesai:
- Bot musik lulus `rakit`, `satpam`, `uji(tiruan)`, dan `uji(asli)`; masuk ruang suara dan memutar audio di server tes.
- Alat suara luar yang hilang saat nyala menghasilkan kode error yang jelas, bukan crash.
- Tes file lagu mini (< 50 KB) lulus; ikon/gambar kecil dan cadangan emoji berfungsi.
- `cargo audit --deny warnings` lulus.

### Riwayat versi selesai

Kriteria selesai v0.1 dan v0.2 ada di `arsip/sejarah-versi.md`.

### Urutan pengerjaan

1. v0.1 selesai (historis).
2. v0.2: rencana disetujui → `rusqlite` disetujui → implementasi `balok-jaga-grup`, SQLite, tombol → MCP `rakit`/`satpam`/`uji` diperbarui → verifikasi → v0.2 aktif.
3. v0.3 selesai: stabilisasi redaksi dan lifecycle panel → verifikasi → v0.3 selesai.
4. v0.4 selesai: kepemilikan aksi Jaga Grup (`config.toml`, staf/pemilik server, `E-0007`) + kontrak voting pendengar Musik → verifikasi → v0.4 selesai.
5. v0.5 aktif: riwayat peringatan, tombol `Batalkan`, eksekutor, alasan tendang/blokir → verifikasi → v0.5 aktif.
6. v1.0: rencana disetujui → `songbird` + alat suara luar disetujui → implementasi `balok-musik`, cek alat suara, tes file lagu mini, ikon/gambar → MCP diperbarui → verifikasi → v1.0 aktif.

Gate tetap berlaku untuk setiap versi: pemilik menyetujui rencana dan dependensi baru; semua build lewat `rakit`; `satpam` sebelum `uji`; `uji(asli)` hanya setelah `satpam` dan `uji(tiruan)` lulus; agen dilarang menetapkan `status` menjadi `disetujui`.
