# Laporan Adopsi Ekosistem BotSmith v0.1 — `antigravity`

## Pernyataan Adopsi Eksplisit

Saya, agen Orca `antigravity`, menyatakan secara eksplisit akan **menggunakan ekosistem BotSmith v0.1** (spesifikasi `Ekosistem Bot Rust.md`, aturan `AGENTS.md`, keempat skill di `.omp/skills/*/SKILL.md`, kerangka `mesin-rust/`, serta kontrak MCP `botsmith-mcp`) dan **bukan alur kerja saya sendiri**. Saya tidak akan melewati gerbang persetujuan pemilik, tidak akan menyentuh file `.env` selain `.env.example`, tidak akan membangun fitur v0.2/v1.0 di v0.1, dan akan berhenti serta melaporkan `kode_temuan` atau alasan blokir bila ada gerbang yang menolak.

---

## (a) Aturan BotSmith v0.1 yang Akan Diikuti

| Kelompok | Aturan Persis | Bukti `file:line` |
| :---- | :---- | :---- |
| Wajib baca sebelum kerja | Baca `bot-saya/<bot>/PLAN.md`, `Ekosistem Bot Rust.md`, dan `.omp/skills/*/SKILL.md` (`rencana`, `izin-aman`, `desain-embed`, `racik-rust`). | `AGENTS.md:5-9` |
| Versi & cakupan aktif | Hanya **BotSmith v0.1** yang boleh dikerjakan (`target-bersama/`, `mesin-rust/inti/`, `mesin-rust/balok-dasar/`, `mesin-rust/discord-tiruan/`, satu MCP 4 tool, `.env` dua lapis, kartu emoji biasa, `PRD.md`/`DESIGN.md`/`AGENTS.md`, 4 skill, `bot-saya/bot-pertama/`). `arsip/transkrip-grill-botsmith.md` adalah arsip, bukan aturan. | `Ekosistem Bot Rust.md:3`, `:9`, `:15`, `:21-30`, `:106` |
| Larangan fitur roadmap | Dilarang membangun fitur v0.2/v1.0 di v0.1: `balok-jaga-grup`, `balok-musik`, SQLite (`data.sqlite`), tombol interaktif, ikon/gambar kustom, pasang-lepas runtime, target Linux/HP. | `AGENTS.md:18`; `Ekosistem Bot Rust.md:34-40`, `:373-378` |
| Toolchain & gudang rakitan | Rust/Cargo **1.97.0**, target Windows saja. Semua hasil rakitan wajib ke `target-bersama/` lewat `.cargo/config.toml` (`target-dir = "target-bersama"`). Dilarang membuat `target/` di dalam `bot-saya/<bot>/`. | `AGENTS.md:22`; `Ekosistem Bot Rust.md:44`, `:63-67`; `.cargo/config.toml:1-2` |
| Dependensi terkunci | Dilarang menambah dependensi baru tanpa persetujuan pemilik. Daftar resmi di spesifikasi v0.1: `serenity 0.12.5` (`default-features = false`), `tokio 1`, `rmcp` (`server`, `macros`, `transport-io`), `dotenvy 0.15`. `songbird` dan `rusqlite` hanya roadmap. | `AGENTS.md:17`; `Ekosistem Bot Rust.md:76-80`; `.omp/skills/racik-rust/SKILL.md:29-31` |
| Kerahasiaan `.env` & token | Dilarang membaca, menulis, menyalin, mencetak, mencari, atau mengubah `.env`, `.env.local`, `.env.backup`, `.env.*`, atau file rahasia lain. Hanya `.env.example` (`DISCORD_TOKEN=` tanpa nilai) yang boleh disentuh. Token tidak boleh ditulis ke kode, tes, log, atau obrolan. | `AGENTS.md:13`; `Ekosistem Bot Rust.md:176-191`; `.omp/skills/izin-aman/SKILL.md:12-15`; `bot-saya/bot-pertama/.env.example:1` |
| Root `.gitignore` wajib | Memuat `.env`, `.env.*`, `!.env.example`, `target/`, `target-bersama/`, `bot-saya/**/target/`, `logs/`. | `Ekosistem Bot Rust.md:181-189`; `.gitignore:1-7` |
| Lokasi kerja agen (`omp`) | Dilarang menjalankan `omp` dari dalam `bot-saya/<bot>/` karena `omp` memuat `.env` terdekat; jalankan dari root proyek. | `AGENTS.md:21`; `Ekosistem Bot Rust.md:199`; `.omp/skills/izin-aman/SKILL.md:16` |
| Batas penegakan guard | Aturan approval dan `toolInterceptor` di `.omp/config.yml` adalah **kebijakan agen, bukan sandbox OS**, dan hanya mengikat `omp` yang memuat config proyek. Saya tetap wajib mematuhinya walau berjalan sebagai agen eksternal. | `Ekosistem Bot Rust.md:195-202`; `.omp/skills/izin-aman/SKILL.md:8`; `.omp/config.yml:1-22` |
| Persetujuan `PLAN.md` | Front matter awal wajib `status: draf`, `approved_by: ""`, `approved_at: ""`. Agen **dilarang** mengubah `status` menjadi nilai persetujuan (`disetujui`); hanya pemilik proyek yang berhak. Perubahan `PLAN.md` membatalkan status lulus di `.botsmith-status.json` (kembali ke `draf`). | `AGENTS.md:14`; `Ekosistem Bot Rust.md:157-158`, `:164-169`, `:204-208`; `.omp/skills/rencana/SKILL.md:14-31` |
| Gerbang build, keamanan, & uji | Build artefak bot selalu lewat MCP `rakit` (bukan `cargo build` langsung), hanya menerima `balok = ["dasar"]`, memakai `--no-default-features --features dasar`, dan menolak bila PLAN belum disetujui atau `approved_by` kosong. Jalankan `satpam` (termasuk `cargo audit --deny warnings`, blokir `E-AUDIT-TOOL` bila `cargo-audit` tidak ada) sebelum `uji`. `uji(mode: "asli")` hanya setelah `satpam` dan `uji(tiruan)` lulus. | `AGENTS.md:15-16`; `Ekosistem Bot Rust.md:81`, `:159-162`, `:218-226`, `:303-329`; `.omp/skills/racik-rust/SKILL.md:10-13`, `:35` |
| Batas izin balok v0.1 | Perintah Dasar hanya boleh membaca perintah dan membalas pesan; dilarang menghapus pesan, mengeluarkan anggota, atau mengubah aturan server. | `Ekosistem Bot Rust.md:214`; `.omp/skills/izin-aman/SKILL.md:29` |
| Cetakan kartu, batas, & warna | Semua kartu memakai `mesin-rust/inti/src/kartu.rs` dan wajib sama dengan `DESIGN.md` (`JUDUL_MAKS = 80`, `ISI_MAKS = 1000`, `NAMA_KOLOM_MAKS = 40`, `NILAI_KOLOM_MAKS = 300`, `KOLOM_MAKS = 10`, `KAKI_MAKS = 80`, `TOTAL_MAKS = 1800`, `KODE_ERROR_MAKS = 8`; hitung dengan `chars()`, sisakan 3 untuk `...`). Warna: tema `#5865F2`, berhasil `#57F287`, hati-hati `#FEE75C`, gagal `#ED4245` (warna tanda dikunci tetap). Hanya emoji biasa; tanpa ikon/gambar kustom dan tanpa tombol interaktif. | `AGENTS.md:19`; `Ekosistem Bot Rust.md:235-285`; `.omp/skills/desain-embed/SKILL.md:8-43`; `mesin-rust/inti/src/kartu.rs:3-18`, `:31-38`; `bot-saya/bot-pertama/DESIGN.md:3-37` |
| Redaksi & log error | Embed dan balasan MCP hanya boleh menampilkan `Kode: E-NNNN` + pesan ≤ 80 karakter (`PESAN_MAKS = 80`). Detail error mentah ditulis ke `%LOCALAPPDATA%/BotSmith/logs/<bot>.log` setelah token/password di-redaksi. | `AGENTS.md:20`; `Ekosistem Bot Rust.md:228-231`, `:276-280`; `mesin-rust/inti/src/kode_error.rs:10`, `:20-37`, `:65` |
| Perilaku saat diblokir | Berhenti, laporkan `kode_temuan` atau alasan blokir tanpa menampilkan isi file sensitif, dan tunggu arahan pemilik. | `AGENTS.md:26`; `.omp/skills/izin-aman/SKILL.md:33` |
| Klaim ukuran | Ukuran biner 5–12 MB adalah hipotesis sampai diukur di `target-bersama/release/` (`UKURAN_BINER_TBD`). Klaim folder "50 MB" belum terverifikasi dan tidak boleh dijadikan acuan. | `Ekosistem Bot Rust.md:85-87`, `:365` |

---

## (b) Contoh Kerja Konkret 4 Skill untuk `bot-pertama` & Urutan Tool MCP

Contoh berikut bersifat **panduan kerja/simulasi**. Dalam tugas ini `bot-saya/bot-pertama/PLAN.md:2` masih `draf`, `mcp/src/main.rs:1` masih stub `fn main() {}`, dan tidak ada perintah yang dijalankan pada Discord nyata maupun build langsung.

### 1. Skill `rencana` (`.omp/skills/rencana/SKILL.md`)

- Langkah konkret pada `bot-pertama`:
  1. Verifikasi templat dokumen berada di `bot-saya/bot-pertama/`: `PLAN.md`, `PRD.md`, `DESIGN.md` (`.omp/skills/rencana/SKILL.md:11`).
  2. Pastikan `PLAN.md` memuat tujuan, balok aktif (`dasar` saja), tool MCP yang dipakai, kriteria selesai, dan front matter awal (`bot-saya/bot-pertama/PLAN.md:1-30`):

```yaml
---
status: draf
approved_by: ""
approved_at: ""
---
```

  3. Pastikan `PRD.md` memuat ringkasan, perintah `ping` dan `bantuan`, serta non-goals v0.1 (`bot-saya/bot-pertama/PRD.md:1-19`).
  4. Pastikan `DESIGN.md` menyalin persis konstanta batas dan warna dari `mesin-rust/inti/src/kartu.rs` (`bot-saya/bot-pertama/DESIGN.md:3-37`).
  5. **Berhenti dan tunggu pemilik.** Pemilik sendiri yang mengubah `status` di `PLAN.md` menjadi persetujuan resmi serta mengisi `approved_by` dan `approved_at` (`Ekosistem Bot Rust.md:158`). Karena saat ini `status: draf`, saya **berhenti di gerbang ini** dan tidak memanggil `rakit`.

### 2. Skill `izin-aman` (`.omp/skills/izin-aman/SKILL.md`)

- Langkah konkret pada `bot-pertama`:
  1. Jalankan sesi dari root `C:/Project/BotSmith`, bukan dari `bot-saya/bot-pertama/` (`AGENTS.md:21`).
  2. Untuk memeriksa kebutuhan variabel lingkungan, baca hanya `bot-saya/bot-pertama/.env.example:1` (`DISCORD_TOKEN=`). Tolak permintaan membaca/mencari/mencetak `.env` atau `.env.*` lain.
  3. Periksa root `.gitignore:1-7` memuat ketujuh pola wajib (sudah terpenuhi di repo ini).
  4. Pastikan `bot-pertama` tidak menambah izin di luar tabel Perintah Dasar (baca perintah + balas pesan; `Ekosistem Bot Rust.md:214`).
  5. Gunakan `jaga_env` (metadata tanpa nilai) dan `satpam` (wajib lulus sebelum `uji`). Bila ada temuan atau `cargo-audit` tidak terpasang (`E-AUDIT-TOOL`), berhenti dan laporkan `kode_temuan` saja (`Ekosistem Bot Rust.md:81`, `:225`, `:319`).

### 3. Skill `desain-embed` (`.omp/skills/desain-embed/SKILL.md`)

- Penerapan nyata pada kartu `bot-pertama` memakai `mesin-rust/inti/` dan `mesin-rust/balok-dasar/`:
  - `ping` (`mesin-rust/balok-dasar/src/lib.rs:32-37`): `Status::Berhasil` (`#57F287`), judul `"Pong"` (4 ≤ `JUDUL_MAKS = 80`), isi `"Bot hidup dan siap menerima perintah."` (37 ≤ `ISI_MAKS = 1000`), kaki `"BotSmith v0.1"` (13 ≤ `KAKI_MAKS = 80`), total 54 ≤ `TOTAL_MAKS = 1800`, lewat `.siap()`.
  - `bantuan` (`mesin-rust/balok-dasar/src/lib.rs:39-46`): `Status::Tema` (`#5865F2`), judul `"Bantuan"`, isi `"Perintah yang tersedia:"`, 2 kolom (`ping`, `bantuan` ≤ `KOLOM_MAKS = 10`), kaki `"BotSmith v0.1"`, lewat `.siap()`.
  - Kartu error (`mesin-rust/inti/src/kode_error.rs:20-53`): misalnya `KodeError::dari_detail("bot-pertama", "E-0001", "Gagal kirim kartu ke kanal.", detail_mentah).ke_kartu()` menghasilkan `Status::Gagal` (`#ED4245`), judul `"Kode: E-0001"`, isi ≤ 80 karakter, sementara `detail_mentah` diredaksi dan ditulis ke `%LOCALAPPDATA%/BotSmith/logs/bot-pertama.log` (tidak pernah masuk embed atau balasan MCP).
  - Tidak memakai ikon/gambar kustom dan tidak memakai tombol interaktif; bila teks melewati batas, `potong` menghitung `chars()` dan menyisakan 3 karakter untuk `...` (`mesin-rust/inti/src/kartu.rs:96-106`).

### 4. Skill `racik-rust` (`.omp/skills/racik-rust/SKILL.md`)

- Verifikasi feature gating di `bot-saya/bot-pertama/Cargo.toml:6-12`:
  - `default = []`
  - `dasar = ["dep:botsmith-dasar"]`
  - `botsmith-dasar = { path = "../../mesin-rust/balok-dasar", optional = true }`
- Verifikasi workspace `Cargo.toml:1-16` tidak memuat `balok-jaga-grup`, `balok-musik`, `songbird`, atau `rusqlite` (ditegakkan juga oleh tes `mesin-rust/discord-tiruan/tests/fitur.rs:25-47`).
- Build hanya lewat MCP `rakit` yang menjalankan profil `--no-default-features --features dasar` ke `target-bersama/release/` (dari `.cargo/config.toml:1-2`), tanpa membuat `bot-saya/bot-pertama/target/`.
- Catatan status saat ini: karena `mcp/src/main.rs:1` masih stub kosong (`fn main() {}`) dan `PLAN.md:2` masih `draf`, saya **tidak** menjalankan `cargo build` sebagai pengganti `rakit`.

### Urutan Pemanggilan 4 Tool MCP untuk `bot-pertama`

Alur berpintu yang saya ikuti setelah pemilik menyetujui `PLAN.md` (posisi `jaga_env` diberi catatan karena spesifikasi tidak mengunci urutannya — lihat bagian (d) poin 1):

1. **Pemeriksaan metadata env (read-only, aman sebelum build/uji):**
   ```text
   jaga_env({ bot: "bot-pertama" })
   -> { ada_env, ada_example, kunci: ["DISCORD_TOKEN"], ukuran_env }
   ```
   Tidak pernah mengembalikan nilai token (`Ekosistem Bot Rust.md:334-339`).

2. **Rakit artefak (wajib setelah `PLAN.md` disetujui pemilik):**
   ```text
   rakit({ bot: "bot-pertama", balok: ["dasar"] })
   -> { status, exe_path, size_bytes, sha256 }
   ```
   Menolak bila `status` PLAN bukan persetujuan pemilik, `approved_by` kosong, atau `balok` selain `["dasar"]`. Build memakai `--no-default-features --features dasar` ke `target-bersama/release/` (`Ekosistem Bot Rust.md:159`, `:303-309`).

3. **Audit keamanan otomatis (wajib lulus sebelum `uji`):**
   ```text
   satpam({ bot: "bot-pertama" })
   -> { status, kode_temuan: string[] }
   ```
   Memeriksa pola token, `.gitignore`, file `.env.*` kembar, izin berlebih, status persetujuan `PLAN.md`, dan `cargo audit --deny warnings` (`E-AUDIT-TOOL` bila `cargo-audit` belum terpasang). Bila gagal, **berhenti** dan laporkan `kode_temuan` saja (`Ekosistem Bot Rust.md:160`, `:314-319`).

4. **Pengujian bertahap (tiruan dulu, baru asli bila diizinkan):**
   ```text
   # Tahap 4a — offline, wajib lulus dulu
   uji({ bot: "bot-pertama", mode: "tiruan" })
   -> { status, mode: "tiruan", ringkasan }

   # Tahap 4b — hanya setelah satpam DAN uji(tiruan) lulus
   # (TIDAK dijalankan dalam tugas ini)
   uji({ bot: "bot-pertama", mode: "asli" })
   -> { status, mode: "asli", ringkasan }
   ```
   Pada `mode: "asli"`, `.env` dimuat lewat `dotenvy` langsung ke child process tanpa pernah terlihat agen (`Ekosistem Bot Rust.md:161-162`, `:324-329`).

Ringkasan state machine di `bot-saya/bot-pertama/.botsmith-status.json`: `draf → disetujui → satpam_lulus → tiruan_lulus → asli_diizinkan` (`Ekosistem Bot Rust.md:164-169`, `:345`).

---

## (c) Checklist Adopsi untuk Agen Eksternal

Checklist berikut dapat dijalankan agen mana pun (di luar `omp`, seperti `antigravity`, `codex`, atau `copilot`):

- [ ] Jalankan sesi dari root workspace (`C:/Project/BotSmith`), bukan dari `bot-saya/<bot>/` (`AGENTS.md:21`).
- [ ] Baca `AGENTS.md`, `Ekosistem Bot Rust.md`, keempat `.omp/skills/*/SKILL.md`, dan `bot-saya/<bot>/PLAN.md` sebelum menulis kode atau menjalankan perintah (`AGENTS.md:5-9`).
- [ ] Terapkan batas `.env` secara mandiri (karena `.omp/config.yml` hanya mengikat `omp`): jangan baca, cari, salin, cetak, atau ubah `.env` atau `.env.*` selain `.env.example` (`AGENTS.md:13`; `Ekosistem Bot Rust.md:197-198`).
- [ ] Pastikan root `.gitignore` memuat 7 pola wajib (`.env`, `.env.*`, `!.env.example`, `target/`, `target-bersama/`, `bot-saya/**/target/`, `logs/`) (`Ekosistem Bot Rust.md:181-189`).
- [ ] Konfirmasi lingkup hanya **v0.1** (Windows, balok `dasar`, emoji biasa); tolak permintaan fitur v0.2/v1.0 (`balok-jaga-grup`, `balok-musik`, SQLite, tombol, ikon kustom, runtime plugin, Linux/HP) (`AGENTS.md:18`; `Ekosistem Bot Rust.md:34-40`).
- [ ] Verifikasi `PLAN.md` mulai dengan `status: draf`, `approved_by: ""`, `approved_at: ""`, lalu **berhenti** menunggu pemilik mengubah status persetujuan (`AGENTS.md:14`; `.omp/skills/rencana/SKILL.md:14-31`).
- [ ] Pastikan dependensi tidak ditambah tanpa persetujuan pemilik, `default = []`, balok bersifat `optional = true`, dan `.cargo/config.toml` mengarahkan build ke `target-bersama/` (`AGENTS.md:17`, `:22`; `.cargo/config.toml:1-2`).
- [ ] Pastikan semua kartu memakai `mesin-rust/inti/src/kartu.rs`, cocok dengan `DESIGN.md`, warna tanda terkunci, dan error memakai `KodeError` (`Kode: E-NNNN` + pesan ≤ 80 karakter; detail ter-redaksi hanya ke `%LOCALAPPDATA%/BotSmith/logs/<bot>.log`) (`AGENTS.md:19-20`; `mesin-rust/inti/src/kode_error.rs:10`, `:20-37`).
- [ ] Verifikasi apakah `botsmith-mcp` sudah terimplementasi dan `cargo-audit` terpasang; bila belum, berhenti dan eskalasi ke pemilik (jangan melewati `rakit` atau `satpam`).
- [ ] Jalankan urutan tool MCP: `jaga_env` (metadata env) → `rakit` → `satpam` → `uji(tiruan)` → (hanya jika diminta & dua gerbang sebelumnya lulus) `uji(asli)` (`Ekosistem Bot Rust.md:159-162`, `:303-339`).
- [ ] Saat diblokir, berhenti dan laporkan `kode_temuan` atau alasan blokir tanpa menyertakan isi file sensitif (`AGENTS.md:26`).

---

## (d) Aturan Ambigu yang Memerlukan Keputusan Pemilik

1. **Posisi wajib `jaga_env` dalam urutan 4 tool MCP** — `Ekosistem Bot Rust.md:159-162` dan `.omp/skills/racik-rust/SKILL.md:35` tidak memasukkan `jaga_env` dalam urutan; `.omp/skills/izin-aman/SKILL.md:20-21` menaruhnya sebelum `satpam`; `bot-saya/bot-pertama/PLAN.md:19-22` menaruhnya paling akhir. *Keputusan yang dibutuhkan:* apakah `jaga_env` bersifat read-only bebas posisi, wajib sebelum `rakit`, atau wajib sebelum `satpam`/`uji(asli)`?
2. **Daftar dependensi v0.1 dan versi `rmcp` tidak sinkron** — `AGENTS.md:17`, `Ekosistem Bot Rust.md:76-79`, dan `.omp/skills/racik-rust/SKILL.md:30` menulis `rmcp = "VERSI_RMCP_TBD"` dan hanya mengizinkan `serenity`, `tokio`, `rmcp`, `dotenvy`. Namun `mcp/Cargo.toml:7,9-10,12` sudah memakai `rmcp = "3.16"` serta menambah `serde`, `serde_json`, dan `sha2`. *Keputusan yang dibutuhkan:* setujui dan perbarui daftar dependensi v0.1 resmi di spesifikasi/`AGENTS.md`/skill, atau hapus tambahan tersebut?
3. **`botsmith-mcp` masih stub saat `rakit` diwajibkan** — `mcp/src/main.rs:1` hanya `fn main() {}`, sehingga keempat tool MCP dan state machine `.botsmith-status.json` belum bisa dipanggil. Di sisi lain `AGENTS.md:15` melarang `cargo build` langsung untuk artefak bot, sedangkan `Ekosistem Bot Rust.md:364` menulis kriteria selesai `cargo build -p bot-pertama --release`. *Keputusan yang dibutuhkan:* selama `botsmith-mcp` belum jadi, apakah agen wajib berhenti/melapor terblokir atau boleh sementara build manual?
4. **Flag fitur pada kriteria selesai `cargo build`** — `Ekosistem Bot Rust.md:364` menulis `cargo build -p bot-pertama --release` tanpa `--no-default-features --features dasar`. Tanpa flag itu, `bot-saya/bot-pertama/src/main.rs:39-41` hanya mencetak `"tidak ada balok aktif"`. *Keputusan yang dibutuhkan:* perbarui kriteria selesai agar menyertakan `--no-default-features --features dasar`?
5. **Status `PLAN.md` (`=` vs `:`) dan celah regex interceptor** — `Ekosistem Bot Rust.md:158` (serta `PLAN.md:26`) menulis `status = disetujui`, sedangkan `Ekosistem Bot Rust.md:157`, `:206`, `AGENTS.md:14`, `.omp/skills/rencana/SKILL.md:17`, dan `bot-saya/bot-pertama/PLAN.md:2` memakai YAML `status: draf`. Regex `.omp/config.yml:14` (`status:\s*disetujui`) tidak menangkap `status = disetujui` maupun nilai bertanda kutip. Selain itu regex `.env` di `.omp/config.yml:10` tidak mencakup separator `/` atau `\`, serta tanda `,`, `)`, `]`. *Keputusan yang dibutuhkan:* kunci format YAML `status:` saja dan perketat regex interceptor?
6. **Skema `.botsmith-status.json` dan format `approved_at`** — `Ekosistem Bot Rust.md:164-169` dan `:343-347` belum mendefinisikan nama field JSON, algoritma hash `PLAN.md` (mis. SHA-256), serta format `approved_at` (ISO-8601 UTC/lokal atau `YYYY-MM-DD`). *Keputusan yang dibutuhkan:* tetapkan skema JSON kanonik dan format tanggal persetujuan.
7. **`trait GerbangDiscord::hapus_pesan` vs larangan izin Perintah Dasar** — `Ekosistem Bot Rust.md:214` melarang Perintah Dasar menghapus pesan, tetapi `mesin-rust/inti/src/gerbang.rs:25-30` mewajibkan `fn hapus_pesan` di `GerbangDiscord`, diimplementasikan no-op di `bot-saya/bot-pertama/src/main.rs:21-23`, dan diuji di `mesin-rust/discord-tiruan/tests/kartu.rs:205-215`. *Keputusan yang dibutuhkan:* biarkan no-op untuk persiapan v0.2 (`balok-jaga-grup`) atau pisahkan ke trait lain?
8. **Ketidaksinkronan `KODE_ERROR_MAKS = 8` vs kode `E-AUDIT-TOOL` (12 karakter)** — `Ekosistem Bot Rust.md:278` dan `AGENTS.md:20` menetapkan `E-NNNN` dengan `KODE_ERROR_MAKS = 8` (`mesin-rust/inti/src/kartu.rs:10`), tetapi `Ekosistem Bot Rust.md:81`, `:225`, `:319` menggunakan `E-AUDIT-TOOL` (12 karakter), yang bila masuk `KodeError::baru` (`mesin-rust/inti/src/kode_error.rs:20-24`) akan terpotong. Daftar lengkap `kode_temuan` `satpam` lainnya juga belum ditetapkan. *Keputusan yang dibutuhkan:* pakai kode `E-NNNN` untuk semua temuan atau naikkan batas/pisahkan skema `kode_temuan` MCP?
9. **Sumber pemeriksaan "izin berlebih" dan cakupan `.gitignore` per-bot** — `Ekosistem Bot Rust.md:218-226` belum merinci artefak mana yang dipindai `satpam` untuk izin berlebih (intent/bitmask Serenity, panggilan fungsi `hapus_pesan`, atau teks `PRD.md`). Selain itu root `.gitignore:1-7` sudah memuat 7 pola wajib, tetapi `bot-saya/bot-pertama/.gitignore:1-2` hanya memuat `.env` dan `target/` (tanpa `.env.*` / `!.env.example`). *Keputusan yang dibutuhkan:* definisikan aturan pemindaian izin berlebih dan apakah `.gitignore` per-bot wajib menyalin aturan `.env.*` / `!.env.example`.
10. **Mekanisme ganti warna tema per bot** — `Ekosistem Bot Rust.md:100`, `:274` menyatakan tiap bot hanya mengganti warna tema, namun `mesin-rust/inti/src/kartu.rs:31-38` meng-hardcode `Status::Tema => 0x5865_F2`. *Keputusan yang dibutuhkan:* apakah warna tema dikustomisasi lewat parameter konstruktor/konfigurasi di `mesin-rust/inti` atau tetap `#5865F2` untuk semua bot v0.1?
11. **Emoji wajib vs opsional & aturan pemangkasan `rapikan()`** — `Ekosistem Bot Rust.md:285` menyebut v0.1 memakai emoji biasa, tetapi `mesin-rust/balok-dasar/src/lib.rs:33,40` memakai judul polos `"Pong"` dan `"Bantuan"` tanpa emoji. Selain itu urutan pemotongan di `mesin-rust/inti/src/kartu.rs:146-185` (`isi` → `kolom` saat `len() > 1` → `kaki` → `judul`), perilaku `potong` untuk `maks <= 3` (tanpa `...`, line 100-102), serta lokasi konstanta `PESAN_MAKS` (`mesin-rust/inti/src/kode_error.rs:10`, bukan `kartu.rs`) belum didokumentasikan di `DESIGN.md` atau spesifikasi. *Keputusan yang dibutuhkan:* konfirmasi emoji opsional dan dokumentasikan aturan pemotongan + `PESAN_MAKS`.
12. **`bot-pertama` belum mengintegrasikan `serenity`/`tokio` untuk `uji(asli)`** — `bot-saya/bot-pertama/Cargo.toml:13-14` mendeklarasikan `serenity` dan `tokio`, tetapi `bot-saya/bot-pertama/src/main.rs:1-42` hanya memakai `GerbangCetak` sinkron ke stdout. Ini memengaruhi validitas pengukuran ukuran biner (`UKURAN_BINER_TBD`, `Ekosistem Bot Rust.md:365`) dan perilaku `uji({bot, mode: "asli"})`. *Keputusan yang dibutuhkan:* apakah v0.1 cukup membuktikan binary kerangka sinkron + `GerbangTiruan`, atau `bot-pertama` wajib punya adaptor `serenity` async untuk `uji(asli)`?
13. **Parameter `balok` pada `rakit` dan penegakan untuk agen eksternal** — Belum jelas apakah `rakit` menerima `balok: []` (build tanpa fitur) atau hanya exact match `["dasar"]` (`Ekosistem Bot Rust.md:306`), dan apakah agen eksternal non-`omp` cukup mengikuti checklist kebijakan atau wajib mengaktifkan interceptor serupa di harness masing-masing (`Ekosistem Bot Rust.md:198`).
