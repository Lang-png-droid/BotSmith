pub mod gerbang;
pub mod kartu;
pub mod kode_error;

pub use gerbang::{GalatGerbang, GerbangDiscord};
pub fn kolom(nama: impl Into<String>, nilai: impl Into<String>) -> Kolom {
    Kolom::baru(nama, nilai)
}
pub use kartu::{
    potong, GalatKartu, Kolom, Kartu, Status, DISCORD_ISI_MAKS, DISCORD_JUDUL_MAKS,
    DISCORD_KAKI_MAKS, DISCORD_KOLOM_MAKS, DISCORD_NAMA_KOLOM_MAKS,
    DISCORD_NILAI_KOLOM_MAKS, DISCORD_TOTAL_MAKS, ISI_MAKS, JUDUL_MAKS, KAKI_MAKS,
    KODE_ERROR_MAKS, KOLOM_MAKS, NAMA_KOLOM_MAKS, NILAI_KOLOM_MAKS, TOTAL_MAKS,
};
pub use kode_error::{KodeError, PESAN_MAKS};
