# BotSmith v0.5

Bengkel untuk developer lepas yang membangun bot Discord dengan Rust. BotSmith menyediakan aturan AI, satu aplikasi MCP, kerangka Rust, dan rangka awal bot supaya bot tetap ringan, cepat, aman, dan rapi.

Versi aktif: **v0.5** (Windows). v0.5 menambahkan riwayat peringatan `!peringatan`, tombol `Batalkan`, dan pencatatan eksekutor/alasan moderasi di Jaga Grup; v1.0 hanya roadmap. Rincian ada di Ekosistem Bot Rust.md bagian Roadmap.

## Isi bengkel

- **Aturan AI** — `AGENTS.md` + 4 skill omp di `.omp/skills/`: `rencana`, `izin-aman`, `desain-embed`, `racik-rust`.
- **MCP** — `botsmith-mcp` di `mcp/` dengan 4 tool: `rakit`, `satpam`, `uji`, `jaga_env`.
- **Kerangka Rust** — `mesin-rust/inti/` (kartu, tombol, `KodeError`, `GerbangDiscord`), `mesin-rust/balok-dasar/` (`ping`, `bantuan`), `mesin-rust/balok-jaga-grup/` (laporan, tombol, SQLite), `mesin-rust/discord-tiruan/` (uji offline).
- **Rangka awal** — `bot-saya/bot-pertama/` (balok `dasar`) dan `bot-saya/bot-jaga-grup/` (balok `dasar` + `jaga-grup`), adaptor `serenity`.

## Prasyarat

- Windows 10/11, Rust/Cargo **1.97.0**.
- `cargo-audit`: `cargo install cargo-audit --locked`.
- `omp` untuk memakai skill dan MCP.
- Pemeriksaan lokal lengkap: `pwsh -File scripts/check-semua.ps1` (format, test, check fitur bot, audit).
- Jalankan `omp` dari root proyek, **jangan** dari `bot-saya/<bot>/`.
- Server MCP dijalankan dari binary release (`target-bersama/release/botsmith-mcp.exe`), jadi build sekali dulu: `cargo build -p botsmith-mcp --release` sebelum memakai `.omp/mcp.json`.

## Alur membuat bot baru

1. Salin `bot-saya/bot-pertama/` ke `bot-saya/<bot>/`, sesuaikan `name` di `Cargo.toml`, dan tambahkan path-nya ke `members` root `Cargo.toml` bila perlu.
2. Isi `PLAN.md`, `PRD.md`, `DESIGN.md`. Front matter `PLAN.md` dimulai:

```yaml
---
status: draf
approved_by: ""
approved_at: ""
---
```

3. **Pemilik proyek** mengubah `status` menjadi `disetujui` dan mengisi `approved_by` + `approved_at`. Agen dilarang menetapkan nilai persetujuan.
4. Panggil MCP berurutan:

```text
jaga_env({ bot })
rakit({ bot, balok: ["dasar","jaga-grup"] })
satpam({ bot })
uji({ bot, mode: "tiruan" })
uji({ bot, mode: "asli" })
```

`rakit` menolak bila `PLAN.md` belum disetujui atau `approved_by` kosong. `satpam` wajib lulus sebelum `uji`. `uji(asli)` hanya diizinkan setelah `satpam` dan `uji(tiruan)` lulus.

## Token Discord

- Token hanya di `bot-saya/<bot>/.env` dengan isi `DISCORD_TOKEN=<token bot>`.
- File .env.example hanya berisi `DISCORD_TOKEN=` tanpa nilai.
- Jangan pernah commit `.env`; root `.gitignore` sudah mengabaikannya.
- Ambil token di Discord Developer Portal → aplikasi → **Bot** → Reset Token.
- Aktifkan **Message Content Intent** di tab **Bot**.
- Undang bot ke server tes dengan izin Send Messages + Embed Links (untuk uji coba pribadi, izin lain adalah keputusan pemilik server).

## Menjalankan bot manual

Dari PowerShell di root proyek:

```powershell
cd C:\Project\BotSmith
$envPath = Join-Path 'bot-saya\bot-pertama' ('.' + 'env')
Get-Content $envPath | ForEach-Object {
  if ($_ -match '^\s*([^#=]+?)\s*=\s*(.*)\s*$') {
    $k = $matches[1].Trim()
    $v = $matches[2].Trim().Trim('"').Trim("'")
    [Environment]::SetEnvironmentVariable($k, $v, 'Process')
  }
}
.\target-bersama\release\bot-pertama.exe
```

Bot mencetak `BOTSMITH_SIAP` setelah terhubung ke Discord. Hentikan dengan `Ctrl+C`.

Perintah bot contoh (awalan `!`, `/`, atau tanpa awalan):

| Perintah | Balasan |
| :---- | :---- |
| `ping` | Kartu Pong hijau `#57F287` |
| `bantuan` | Kartu bantuan biru `#5865F2` dengan kolom `ping` dan `bantuan` |

### Menjalankan bot-jaga-grup manual

Hanya setelah `rakit` dan jalankan MCP. Dari PowerShell di root proyek:

```powershell
cd C:\Project\BotSmith
$envPath = Join-Path 'bot-saya\bot-jaga-grup' ('.' + 'env')
Get-Content $envPath | ForEach-Object {
  if ($_ -match '^\s*([^#=]+?)\s*=\s*(.*)\s*$') {
    $k = $matches[1].Trim()
    $v = $matches[2].Trim().Trim('"').Trim("'")
    [Environment]::SetEnvironmentVariable($k, $v, 'Process')
  }
}
.\target-bersama\release\bot-jaga-grup.exe
```

## Mencoba bot Jaga Grup (v0.5)

`bot-saya/bot-jaga-grup/` memakai balok `dasar` + `jaga-grup`. `PLAN.md`-nya sudah disetujui pemilik.

1. Token sudah diisi pemilik di berkas rahasia env bot dan `PLAN.md` sudah disetujui pemilik.
2. Siapkan `bot-saya/bot-jaga-grup/config.toml` dari `config.toml.example` (non-rahasia, diabaikan git; jangan taruh token di sini). Isi satu atau lebih tabel peran staf:

```toml
[[staff]]
id = "<role_id>"
```

3. Panggil MCP berurutan: `jaga_env`, `rakit({ bot: "bot-jaga-grup", balok: ["dasar","jaga-grup"] })`, `satpam`, `uji({ mode: "tiruan" })`, `uji({ mode: "asli" })`.
4. Di server Discord, staf atau pemilik server membalas pesan pelanggar dengan `!lapor <alasan>` (atau awalan `!`/`/`/tanpa awalan sesuai bot). Bot membuat kartu panel dengan 5 tombol: `Peringatkan`, `Hapus pesan`, `Tendang`, `Blokir`, `Batalkan`. Pengguna non-staf yang mengetik `!lapor` diabaikan tanpa balasan.
5. Hanya staf (peran dari `config.toml`) atau pemilik server yang boleh membuat laporan dan menekan tombol moderasi. Pelapor tidak boleh menekan tombol pada laporannya sendiri. Tombol aktif 300 detik; setelah itu atau setelah bot nyala ulang, tombol dinonaktifkan. Data panel dan peringatan tersimpan di `data.sqlite` (diabaikan git).
6. Panel laporan punya 5 tombol: `Peringatkan`, `Hapus pesan`, `Tendang`, `Blokir`, `Batalkan`. Kartu hasil menampilkan eksekutor; alasan laporan dipakai sebagai alasan tendang/blokir. Staf/pemilik server bisa mengetik `!peringatan <id>` untuk melihat riwayat peringatan anggota (jumlah, alasan, eksekutor, waktu); pengguna lain diabaikan.
7. Bila `config.toml` hilang atau tidak valid saat fitur `jaga-grup` aktif, bot menolak nyala (exit non-zero) dengan `Kode: E-0007` + pesan `Konfigurasi staff tidak valid`; detail mentah hanya ke log ter-redaksi.

## Batas v0.5

- Balok `dasar` (Perintah Dasar: baca perintah + balas pesan) dan `jaga-grup` (laporan, peringatan, hapus pesan, tendang, blokir, riwayat peringatan, batalkan) dengan kepemilikan aksi: `!lapor`, `!peringatan`, dan tombol moderasi hanya untuk staf dari `config.toml` atau pemilik server; pelapor tidak boleh menekan tombol; non-staf diabaikan tanpa balasan.
- Eksekutor tombol disimpan di `panel.eksekutor` dan ditampilkan di kartu hasil; peringatan menyimpan eksekutor. Migrasi otomatis menambah kolom `eksekutor` pada `data.sqlite` lama.
- `config.toml` bersifat non-rahasia, diabaikan git, dan `config.toml.example` di-commit. Konfigurasi staf hilang/tidak valid saat `jaga-grup` aktif menggagalkan start (`E-0007`).
- Kontrak Musik v1.0 (prinsip saja, belum ada kode): pemohon adalah `pemilik aksi` untuk skip/pause; anggota lain memakai `voting pendengar` lewat reaksi emoji.
- Kombinasi `rakit`: `["dasar"]`, `["jaga-grup"]`, `["dasar","jaga-grup"]`. Daftar kosong, duplikat, atau balok lain ditolak.
- Tetap tidak ada Musik, `balok-musik`, `songbird`, ffmpeg/yt-dlp, ikon/gambar kustom, pasang-lepas balok saat runtime, atau target Linux/HP.
- `data.sqlite` adalah data runtime; jangan di-commit atau dibagikan.
- Semua rakitan ke `target-bersama/`; jangan buat `target/` di folder bot.
- Lihat `## Mencoba bot musik (roadmap v1.0)` untuk rencana mencoba bot musik saat dukungan v1.0 dibuat.

## Mencoba bot musik (roadmap v1.0)

BotSmith **v0.5 belum punya balok musik**. `balok-musik` ada di roadmap **v1.0** dan tidak boleh dibangun di v0.5. Bagian ini menjelaskan langkah persiapan yang boleh dilakukan sekarang dan alur yang berlaku setelah dukungan v1.0 ada.

1. **Siapkan rangka bot.** Salin `bot-saya/bot-pertama/` ke `bot-saya/<nama-bot-musik>/`, sesuaikan `name` di `Cargo.toml` bot, dan tambahkan path-nya ke `members` root `Cargo.toml` bila perlu.
2. **Isi rencana.** Tulis `PLAN.md` (kategori Musik, balok `musik`, usulan dependensi baru seperti `songbird`, dan alat suara luar seperti `ffmpeg`/`yt-dlp` bila diperlukan), `PRD.md`, dan `DESIGN.md`. Front matter `PLAN.md` dimulai dengan:

```yaml
---
status: draf
approved_by: ""
approved_at: ""
---
```

3. **Minta persetujuan pemilik.** Pemilik proyek mengubah `status` menjadi `disetujui`, mengisi `approved_by` + `approved_at`, dan menyetujui setiap dependensi baru (`songbird`, alat suara luar). Agen dilarang menetapkan persetujuan.
4. **Tunggu dukungan v1.0.** `rakit` v0.5 menerima `["dasar"]`, `["jaga-grup"]`, dan `["dasar","jaga-grup"]`; bot musik belum bisa dirakit lewat MCP sampai `mesin-rust/balok-musik/` dan `rakit` yang menerima `musik` dibuat lewat rencana v1.0 yang disetujui. Jangan bypass gate atau memakai `cargo build` langsung untuk artefak bot.
5. **Alur setelah dukungan v1.0 ada.** Panggil MCP berurutan:

```text
jaga_env({ bot })
rakit({ bot, balok: ["musik"] })
satpam({ bot })
uji({ bot, mode: "tiruan" })
uji({ bot, mode: "asli" })
```

6. **Siapkan Discord Developer Portal.** Taruh token di `bot-saya/<bot>/.env`, aktifkan **Message Content Intent** di tab **Bot**, dan undang bot ke server dengan izin **Connect** + **Speak** (izin server lainnya adalah keputusan pemilik server).
7. **Ingat batas izin.** Balok Musik hanya boleh masuk ruang suara dan memutar audio; dilarang mengelola pesan, mengatur anggota, atau mengubah pengaturan server. Kontrak kepemilikan aksi v1.0: pemohon adalah `pemilik aksi` untuk skip/pause; anggota lain memakai `voting pendengar` lewat reaksi emoji (prinsip saja; ambang dan jendela waktu ditetapkan di rencana v1.0). Aturan rahasia env dan aturan keras agen tetap berlaku; lihat `AGENTS.md` bagian `Bot musik (roadmap v1.0)` dan `.omp/skills/rencana/referensi-musik.md`.

## Keamanan

- Aturan approval dan `toolInterceptor` omp adalah **kebijakan agen, bukan sandbox OS**.
- `satpam` memeriksa: pola token bocor, 8 pola wajib `.gitignore` (termasuk `data.sqlite*`), file rahasia kembar, izin balok terlarang di kode (dengan pemisahan izin Jaga Grup), status persetujuan `PLAN.md`, dan `cargo audit --deny warnings`.
- `satpam` tidak memeriksa izin bot di server Discord (mis. Administrator); izin server adalah keputusan pemilik server.
- Detail error mentah hanya ke `%LOCALAPPDATA%/BotSmith/logs/<bot>.log` setelah redaksi; tidak pernah masuk embed atau balasan MCP.

## Struktur folder

```text
botsmith/
├── .cargo/config.toml          # target-dir = "target-bersama"
├── .github/                    # workflow CI
├── .omp/                       # config guard, mcp.json, 4 skills
├── mesin-rust/
│   ├── inti/                   # Kartu, KodeError, GerbangDiscord
│   ├── balok-dasar/            # ping, bantuan
│   ├── balok-jaga-grup/        # laporan, tombol, SQLite
│   └── discord-tiruan/         # GerbangDiscord tiruan + tes
├── mcp/                        # crate botsmith-mcp (4 tool)
├── bot-saya/
│   ├── bot-pertama/            # rangka awal contoh
│   └── bot-jaga-grup/          # contoh Jaga Grup v0.5 (PLAN disetujui)
├── arsip/                      # transkrip grill + sejarah-versi.md + kolaborasi (arsip, bukan aturan)
├── scripts/                    # check-semua.ps1 (guardrail lokal)
├── AGENTS.md
├── Ekosistem Bot Rust.md       # spesifikasi kanonik v0.5
├── SECURITY.md
└── README.md
```

## Status verifikasi

- v0.1 (historis): `bot-pertama` lulus `rakit`, `satpam`, `uji(tiruan)`, `uji(asli)`, dan uji manual `ping`/`bantuan` di server tes.
- v0.2 (historis): MCP (`jaga_env`, `rakit`, `satpam`, `uji`) untuk `bot-jaga-grup`: lolos. `rakit({ bot: "bot-jaga-grup", balok: ["dasar","jaga-grup"] })` → `status: "berhasil"`, `exe_path: C:\Project\BotSmith\target-bersama\release\bot-jaga-grup.exe`, `size_bytes: 5045760`, `sha256: 8c47929c7db672f22564ee7f48baf693ef53c8697873a7438147fe870c53a893`.
- v0.3 MCP (`jaga_env`, `rakit`, `satpam`, `uji`) untuk `bot-jaga-grup`: lolos. `rakit({ bot: "bot-jaga-grup", balok: ["dasar","jaga-grup"] })` → `status: "berhasil"`, `exe_path: C:\Project\BotSmith\target-bersama\release\bot-jaga-grup.exe`, `size_bytes: 5048832`, `sha256: 8be187873fa710a3f31c8de2db6961ebfbaba26dd4171ecf8b91d5cf42c3c9a8`.
- v0.4 MCP (`jaga_env`, `rakit`, `satpam`, `uji`) untuk `bot-jaga-grup`: `jaga_env` → `ada_env: true, ada_example: true, kunci: ["DISCORD_TOKEN"], ukuran_env: 87`. `rakit({ bot: "bot-jaga-grup", balok: ["dasar","jaga-grup"] })` → `status: "berhasil"`, `exe_path: C:\Project\BotSmith\target-bersama\release\bot-jaga-grup.exe`, `size_bytes: 5097984`, `sha256: 8a90888644935cc825a3bec2c44ff8348011a07c982be09cf31d39e1daee1458`.
- v0.4 `satpam`: `bot-jaga-grup` dan `bot-pertama` keduanya `status: "lulus"`, `kode_temuan: []`.
- v0.4 `uji({ bot: "bot-jaga-grup", mode: "tiruan" })`: `lulus`, `test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`.
- v0.4 `uji({ bot: "bot-jaga-grup", mode: "asli" })`: `lulus`, `bot-jaga-grup siap: penanda terlihat` setelah pemilik membuat `config.toml` dari `config.toml.example`. Tanpa `config.toml`, bot menolak nyala (`E-KONFIG`/`E-0007`).
- v0.3 `uji({ bot: "bot-jaga-grup", mode: "asli" })` (historis): `lulus`, `bot-jaga-grup siap: penanda terlihat` (`BOTSMITH_SIAP` dan `BOTSMITH_UJI_OK`).
- v0.4 uji manual Jaga Grup di server Discord nyata: lulus (dilaporkan pemilik) — staf bisa `!lapor` dan menekan tombol, non-staf diabaikan, pelapor ditolak, pemilik server bisa tanpa role staf.
- v0.5 MCP (`jaga_env`, `rakit`, `satpam`, `uji`) untuk `bot-jaga-grup`: `rakit({ bot: "bot-jaga-grup", balok: ["dasar","jaga-grup"] })` → `status: "berhasil"`, `exe_path: C:\Project\BotSmith\target-bersama\release\bot-jaga-grup.exe`, `size_bytes: 5107200`, `sha256: 37da9acd4fc8d7a50569593be946d6dd6d5e7a0aad7a90b0a96d1bf6ffa2e6e1`.
- v0.5 `satpam`: `bot-jaga-grup` `status: "lulus"`, `kode_temuan: []`.
- v0.5 `uji({ bot: "bot-jaga-grup", mode: "tiruan" })`: `lulus`, `test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`.
- v0.5 `uji({ bot: "bot-jaga-grup", mode: "asli" })`: `lulus`, `bot-jaga-grup siap: penanda terlihat`.

## Lisensi

MIT — lihat `LICENSE`.
