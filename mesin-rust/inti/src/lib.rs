pub mod gerbang;
pub mod kartu;
pub mod kode_error;

pub use gerbang::{GalatGerbang, GerbangDiscord};
pub fn kolom(nama: impl Into<String>, nilai: impl Into<String>) -> Kolom {
    Kolom::baru(nama, nilai)
}
pub use kartu::{
    potong, GalatKartu, GayaTombol, Kolom, Kartu, Status, Tombol, DISCORD_ISI_MAKS,
    DISCORD_JUDUL_MAKS, DISCORD_KAKI_MAKS, DISCORD_KOLOM_MAKS, DISCORD_NAMA_KOLOM_MAKS,
    DISCORD_NILAI_KOLOM_MAKS, DISCORD_TOTAL_MAKS, ID_TOMBOL_MAKS, ISI_MAKS, JUDUL_MAKS,
    KAKI_MAKS, KODE_ERROR_MAKS, KOLOM_MAKS, LABEL_TOMBOL_MAKS, NAMA_KOLOM_MAKS,
    NILAI_KOLOM_MAKS, TOMBOL_MAKS, TOTAL_MAKS,
};
pub use kode_error::{KodeError, LOG_DETAIL_MAKS, PESAN_MAKS};
