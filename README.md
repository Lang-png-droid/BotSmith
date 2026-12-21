# BotSmith v0.1

Bengkel untuk developer lepas yang membangun bot Discord dengan Rust. BotSmith menyediakan aturan AI, satu aplikasi MCP, kerangka Rust, dan rangka awal bot supaya bot tetap ringan, cepat, aman, dan rapi.

Versi aktif: **v0.1** (Windows). v0.2 dan v1.0 hanya roadmap; rincian ada di Ekosistem Bot Rust.md bagian Roadmap.

## Isi bengkel

- **Aturan AI** — `AGENTS.md` + 4 skill omp di `.omp/skills/`: `rencana`, `izin-aman`, `desain-embed`, `racik-rust`.
- **MCP** — `botsmith-mcp` di `mcp/` dengan 4 tool: `rakit`, `satpam`, `uji`, `jaga_env`.
- **Kerangka Rust** — `mesin-rust/inti/` (kartu, `KodeError`, `GerbangDiscord`), `mesin-rust/balok-dasar/` (perintah `ping`, `bantuan`), `mesin-rust/discord-tiruan/` (uji offline).
- **Rangka awal** — `bot-saya/bot-pertama/` dengan balok `dasar` dan adaptor `serenity`.

## Prasyarat

- Windows 10/11, Rust/Cargo **1.97.0**.
- `cargo-audit`: `cargo install cargo-audit --locked`.
- `omp` untuk memakai skill dan MCP.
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
rakit({ bot, balok: ["dasar"] })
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

## Batas v0.1

- Hanya balok `dasar` (Perintah Dasar: baca perintah + balas pesan).
- Tidak ada Jaga Grup, Musik, SQLite, tombol interaktif, ikon/gambar kustom, pasang-lepas balok saat runtime, atau target Linux/HP.
- Semua rakitan ke `target-bersama/`; jangan buat `target/` di folder bot.
- Lihat `## Mencoba bot musik (roadmap v1.0)` untuk rencana mencoba bot musik saat dukungan v1.0 dibuat.

## Mencoba bot musik (roadmap v1.0)

BotSmith **v0.1 belum punya balok musik**. `balok-musik` ada di roadmap **v1.0** dan tidak boleh dibangun di v0.1. Bagian ini menjelaskan langkah persiapan yang boleh dilakukan sekarang dan alur yang berlaku setelah dukungan v1.0 ada.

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
4. **Tunggu dukungan v1.0.** `rakit` v0.1 hanya menerima `balok = ["dasar"]`; bot musik belum bisa dirakit lewat MCP sampai `mesin-rust/balok-musik/` dan `rakit` yang menerima `musik` dibuat lewat rencana v1.0 yang disetujui. Jangan bypass gate atau memakai `cargo build` langsung untuk artefak bot.
5. **Alur setelah dukungan v1.0 ada.** Panggil MCP berurutan:

```text
jaga_env({ bot })
rakit({ bot, balok: ["musik"] })
satpam({ bot })
uji({ bot, mode: "tiruan" })
uji({ bot, mode: "asli" })
```

6. **Siapkan Discord Developer Portal.** Taruh token di `bot-saya/<bot>/.env`, aktifkan **Message Content Intent** di tab **Bot**, dan undang bot ke server dengan izin **Connect** + **Speak** (izin server lainnya adalah keputusan pemilik server).
7. **Ingat batas izin.** Balok Musik hanya boleh masuk ruang suara dan memutar audio; dilarang mengelola pesan, mengatur anggota, atau mengubah pengaturan server. Aturan `.env` dan aturan keras agen tetap berlaku; lihat `AGENTS.md` bagian `Bot musik (roadmap v1.0)`.

## Keamanan

- Aturan approval dan `toolInterceptor` omp adalah **kebijakan agen, bukan sandbox OS**.
- `satpam` memeriksa: pola token bocor, 7 pola wajib `.gitignore`, file rahasia kembar, izin balok terlarang di kode, status persetujuan `PLAN.md`, dan `cargo audit --deny warnings`.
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
│   └── discord-tiruan/         # GerbangDiscord tiruan + tes
├── mcp/                        # crate botsmith-mcp (4 tool)
├── bot-saya/bot-pertama/       # rangka awal contoh
├── arsip/                      # transkrip grill + arsip/kolaborasi (arsip, bukan aturan)
├── AGENTS.md
├── Ekosistem Bot Rust.md       # spesifikasi kanonik v0.1
├── SECURITY.md
└── README.md
```

## Status verifikasi v0.1

- `rakit` MCP: berhasil — `target-bersama/release/bot-pertama.exe` **3877376 byte**, sha256 `ee1c01f5649d05281f1e10953e7eecc3607f99b4ed3c4ebb101431e974973eef`.
- `satpam`: lulus (`kode_temuan: []`, `cargo audit --deny warnings` exit 0).
- `uji(tiruan)`: lulus — 12 passed, 0 failed.
- `uji(asli)`: lulus — penanda `BOTSMITH_SIAP` dan `BOTSMITH_UJI_OK` terlihat; tahap akhir `asli_diizinkan`.
- Uji manual: `ping` → Pong, `bantuan` → embed biru, terverifikasi di server tes.

## Lisensi

MIT — lihat `LICENSE`.
