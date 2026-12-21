//! Balok dasar: perintah `ping` dan `bantuan` lewat `GerbangDiscord` saja.

use botsmith_inti::{GalatGerbang, GerbangDiscord, Kartu, Status};

pub const BALOK_AKTIF: &[&str] = &["dasar"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hasil {
    Terkirim { id_pesan: String, kartu: Kartu },
    TidakDikenal,
}

/// Jalankan satu perintah teks. Kanal ditentukan pemanggil.
pub fn jalankan(
    gerbang: &dyn GerbangDiscord,
    kanal: &str,
    masukan: &str,
) -> Result<Hasil, GalatGerbang> {
    let perintah = masukan
        .trim()
        .trim_start_matches(['!', '/'])
        .to_lowercase();
    let kartu = match perintah.as_str() {
        "ping" => kartu_ping(),
        "bantuan" => kartu_bantuan(),
        _ => return Ok(Hasil::TidakDikenal),
    };
    let id_pesan = gerbang.kirim(kanal, &kartu)?;
    Ok(Hasil::Terkirim { id_pesan, kartu })
}

pub fn kartu_ping() -> Kartu {
    Kartu::baru(Status::Berhasil, "Pong", "Bot hidup dan siap menerima perintah.")
        .dengan_kaki("BotSmith v0.1")
        .siap()
        .expect("kartu ping selalu sah")
}

pub fn kartu_bantuan() -> Kartu {
    Kartu::baru(Status::Tema, "Bantuan", "Perintah yang tersedia:")
        .tambah_kolom("ping", "Cek bot hidup.")
        .tambah_kolom("bantuan", "Tampilkan daftar perintah.")
        .dengan_kaki("BotSmith v0.1")
        .siap()
        .expect("kartu bantuan selalu sah")
}
