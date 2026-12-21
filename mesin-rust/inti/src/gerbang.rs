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
}
