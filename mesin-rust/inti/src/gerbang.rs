//! Antarmuka pengirim pesan tanpa tipe serenity, agar balok bisa diuji tiruan.

use crate::kartu::Kartu;
use crate::kode_error::KodeError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalatGerbang(pub KodeError);

impl GalatGerbang {
    pub fn baru(kode: &str, pesan: &str) -> Self {
        Self(KodeError::baru(kode, pesan))
    }
}

impl std::fmt::Display for GalatGerbang {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for GalatGerbang {}

/// Gerbang sinkron; implementasi nyata boleh memakai serenity di dalam, tetapi
/// balok dan penguji hanya melihat tipe-tipe dari crates inti.
pub trait GerbangDiscord: Send + Sync {
    /// Kirim kartu ke kanal, kembalikan ID pesan.
    fn kirim(&self, kanal: &str, kartu: &Kartu) -> Result<String, GalatGerbang>;

    /// Hapus pesan berdasarkan ID.
    fn hapus_pesan(&self, kanal: &str, id_pesan: &str) -> Result<(), GalatGerbang>;

    /// Ubah kartu pesan yang sudah terkirim.
    fn ubah_pesan(
        &self,
        _kanal: &str,
        _id_pesan: &str,
        _kartu: &Kartu,
    ) -> Result<(), GalatGerbang> {
        Err(GalatGerbang::baru(
            "E-0005",
            "Aksi tidak didukung balok ini",
        ))
    }

    /// Keluarkan anggota dari server dengan alasan laporan.
    fn tendang(&self, _guild: &str, _pengguna: &str, _alasan: &str) -> Result<(), GalatGerbang> {
        Err(GalatGerbang::baru(
            "E-0005",
            "Aksi tidak didukung balok ini",
        ))
    }

    /// Blokir anggota dari server dengan alasan laporan.
    fn blokir(&self, _guild: &str, _pengguna: &str, _alasan: &str) -> Result<(), GalatGerbang> {
        Err(GalatGerbang::baru(
            "E-0005",
            "Aksi tidak didukung balok ini",
        ))
    }
}
