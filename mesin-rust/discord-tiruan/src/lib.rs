//! Gerbang Discord tiruan untuk pengujian: merekam setiap pemanggilan.

use std::sync::Mutex;

use botsmith_inti::{GalatGerbang, GerbangDiscord, Kartu};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Panggilan {
    Kirim { kanal: String, kartu: Kartu },
    Hapus { kanal: String, id_pesan: String },
}

#[derive(Default)]
pub struct GerbangTiruan {
    panggilan: Mutex<Vec<Panggilan>>,
    gagal: Mutex<Option<GalatGerbang>>,
    urutan: Mutex<u32>,
}

impl GerbangTiruan {
    pub fn baru() -> Self {
        Self::default()
    }

    /// Bila diatur, setiap `kirim`/`hapus_pesan` gagal dengan galat ini.
    pub fn atur_gagal(&self, galat: Option<GalatGerbang>) {
        *self.gagal.lock().unwrap() = galat;
    }

    pub fn panggilan(&self) -> Vec<Panggilan> {
        self.panggilan.lock().unwrap().clone()
    }

    pub fn jumlah(&self) -> usize {
        self.panggilan.lock().unwrap().len()
    }

    fn rekam(&self, panggilan: Panggilan) {
        self.panggilan.lock().unwrap().push(panggilan);
    }
}

impl GerbangDiscord for GerbangTiruan {
    fn kirim(&self, kanal: &str, kartu: &Kartu) -> Result<String, GalatGerbang> {
        if let Some(galat) = self.gagal.lock().unwrap().clone() {
            return Err(galat);
        }
        self.rekam(Panggilan::Kirim {
            kanal: kanal.to_owned(),
            kartu: kartu.clone(),
        });
        let mut urutan = self.urutan.lock().unwrap();
        *urutan += 1;
        Ok(format!("tiruan-{}", *urutan))
    }

    fn hapus_pesan(&self, kanal: &str, id_pesan: &str) -> Result<(), GalatGerbang> {
        if let Some(galat) = self.gagal.lock().unwrap().clone() {
            return Err(galat);
        }
        self.rekam(Panggilan::Hapus {
            kanal: kanal.to_owned(),
            id_pesan: id_pesan.to_owned(),
        });
        Ok(())
    }
}
