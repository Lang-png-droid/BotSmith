# Keamanan

## Melaporkan kerentanan

Jangan buka issue publik berisi detail eksploit atau token. Laporkan secara privat lewat GitHub Security Advisory di repo ini atau kontak di profil pemilik.

## Rahasia

- Token Discord hanya disimpan di `bot-saya/<bot>/.env` dan tidak pernah di-commit.
- Hanya `.env.example` berisi nama kunci `DISCORD_TOKEN=` tanpa nilai yang boleh dibaca atau dibagikan.
- Jangan pernah menempelkan token, isi berkas rahasia, atau log mentah ke issue, PR, atau obrolan.

## Data runtime

- `bot-saya/bot-jaga-grup/data.sqlite` berisi panel dan peringatan; diabaikan git dan tidak boleh dibagikan.
- Jangan menaruh token, sandi, atau data pengguna lain di file itu.

## Batas penegakan

Aturan approval dan `toolInterceptor` omp adalah kebijakan agen, bukan sandbox OS. `satpam` memeriksa token bocor, `.gitignore`, berkas rahasia kembar, izin balok di kode, status persetujuan PLAN, dan `cargo audit --deny warnings`. Izin bot di server Discord (mis. Administrator) di luar jangkauan MCP.
