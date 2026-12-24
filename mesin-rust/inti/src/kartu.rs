//! Batas dan bentuk kartu BotSmith v0.5.

pub const JUDUL_MAKS: usize = 80;
pub const ISI_MAKS: usize = 1000;
pub const NAMA_KOLOM_MAKS: usize = 40;
pub const NILAI_KOLOM_MAKS: usize = 300;
pub const KOLOM_MAKS: usize = 10;
pub const KAKI_MAKS: usize = 80;
pub const TOTAL_MAKS: usize = 1800;
pub const KODE_ERROR_MAKS: usize = 8;
pub const TOMBOL_MAKS: usize = 5;
pub const LABEL_TOMBOL_MAKS: usize = 80;
pub const ID_TOMBOL_MAKS: usize = 100;

pub const DISCORD_JUDUL_MAKS: usize = 256;
pub const DISCORD_ISI_MAKS: usize = 4096;
pub const DISCORD_NAMA_KOLOM_MAKS: usize = 256;
pub const DISCORD_NILAI_KOLOM_MAKS: usize = 1024;
pub const DISCORD_KAKI_MAKS: usize = 2048;
pub const DISCORD_KOLOM_MAKS: usize = 25;
pub const DISCORD_TOTAL_MAKS: usize = 6000;

const ELIPSIS: &str = "...";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Tema,
    Berhasil,
    Peringatan,
    Gagal,
}

impl Status {
    /// Warna desimal Discord untuk status ini.
    pub fn warna(self) -> u32 {
        match self {
            Self::Tema => 0x5865_F2,
            Self::Berhasil => 0x57_F2_87,
            Self::Peringatan => 0xFE_E7_5C,
            Self::Gagal => 0xED_42_45,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kolom {
    pub nama: String,
    pub nilai: String,
}

impl Kolom {
    pub fn baru(nama: impl Into<String>, nilai: impl Into<String>) -> Self {
        Self {
            nama: nama.into(),
            nilai: nilai.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GayaTombol {
    Primer,
    Sekunder,
    Sukses,
    Bahaya,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tombol {
    pub id: String,
    pub label: String,
    pub gaya: GayaTombol,
    pub nonaktif: bool,
}

impl Tombol {
    pub fn baru(id: impl Into<String>, label: impl Into<String>, gaya: GayaTombol) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            gaya,
            nonaktif: false,
        }
    }

    pub fn nonaktifkan(mut self) -> Self {
        self.nonaktif = true;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kartu {
    pub judul: String,
    pub isi: String,
    pub kolom: Vec<Kolom>,
    pub kaki: Option<String>,
    pub status: Status,
    pub tombol: Vec<Tombol>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalatKartu {
    pub bidang: &'static str,
    pub batas: usize,
    pub aktual: usize,
}

impl GalatKartu {
    pub fn baru(bidang: &'static str, batas: usize, aktual: usize) -> Self {
        Self {
            bidang,
            batas,
            aktual,
        }
    }
}

impl std::fmt::Display for GalatKartu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} melebihi batas {} karakter ({} karakter)",
            self.bidang, self.batas, self.aktual
        )
    }
}

impl std::error::Error for GalatKartu {}

/// Pangkas menurut jumlah `chars()`, bukan byte, dan sisakan 3 karakter untuk `...`.
pub fn potong(teks: &str, maks: usize) -> String {
    if teks.chars().count() <= maks {
        return teks.to_owned();
    }
    if maks <= 3 {
        return teks.chars().take(maks).collect();
    }
    let mut hasil: String = teks.chars().take(maks - 3).collect();
    hasil.push_str(ELIPSIS);
    hasil
}

impl Kartu {
    pub fn baru(status: Status, judul: impl Into<String>, isi: impl Into<String>) -> Self {
        Self {
            judul: judul.into(),
            isi: isi.into(),
            kolom: Vec::new(),
            kaki: None,
            status,
            tombol: Vec::new(),
        }
    }

    pub fn tambah_kolom(mut self, nama: impl Into<String>, nilai: impl Into<String>) -> Self {
        self.kolom.push(Kolom::baru(nama, nilai));
        self
    }

    pub fn dengan_kaki(mut self, kaki: impl Into<String>) -> Self {
        self.kaki = Some(kaki.into());
        self
    }

    pub fn tambah_tombol(mut self, tombol: Tombol) -> Self {
        self.tombol.push(tombol);
        self
    }

    pub fn dengan_tombol(mut self, tombol: Vec<Tombol>) -> Self {
        self.tombol = tombol;
        self
    }

    pub fn warna(&self) -> u32 {
        self.status.warna()
    }

    /// Jumlah karakter yang dihitung Discord untuk batas total embed.
    pub fn total(&self) -> usize {
        self.judul.chars().count()
            + self.isi.chars().count()
            + self
                .kolom
                .iter()
                .map(|k| k.nama.chars().count() + k.nilai.chars().count())
                .sum::<usize>()
            + self.kaki.as_deref().map_or(0, |k| k.chars().count())
    }

    /// Terapkan batas v0.1 (soft) tanpa mengubah status.
    pub fn rapikan(mut self) -> Self {
        self.judul = potong(&self.judul, JUDUL_MAKS);
        self.isi = potong(&self.isi, ISI_MAKS);
        for kolom in &mut self.kolom {
            kolom.nama = potong(&kolom.nama, NAMA_KOLOM_MAKS);
            kolom.nilai = potong(&kolom.nilai, NILAI_KOLOM_MAKS);
        }
        self.kolom.truncate(KOLOM_MAKS);
        self.kaki = self.kaki.take().map(|k| potong(&k, KAKI_MAKS));
        for tombol in &mut self.tombol {
            tombol.label = potong(&tombol.label, LABEL_TOMBOL_MAKS);
        }
        self.tombol.truncate(TOMBOL_MAKS);

        while self.total() > TOTAL_MAKS {
            let before = self.total();
            let kelebihan = before - TOTAL_MAKS;
            let sisa = self.isi.chars().count().saturating_sub(kelebihan);
            if self.isi.chars().count() > sisa {
                self.isi = potong(&self.isi, sisa);
            }
            if self.total() <= TOTAL_MAKS {
                break;
            }
            if self.kolom.len() > 1 {
                self.kolom.pop();
                continue;
            }
            if let Some(kaki) = self.kaki.take() {
                self.kaki = Some(potong(
                    &kaki,
                    kaki.chars().count().saturating_sub(kelebihan),
                ));
            }
            if self.total() <= TOTAL_MAKS {
                break;
            }
            let sisa = self
                .judul
                .chars()
                .count()
                .saturating_sub(self.total() - TOTAL_MAKS);
            self.judul = potong(&self.judul, sisa);
            break;
        }
        self
    }

    /// Periksa batas v0.1 dan batas keras Discord, dihitung dengan `chars()`.
    pub fn validasi(&self) -> Result<(), GalatKartu> {
        let cek = [
            ("judul", self.judul.chars().count(), JUDUL_MAKS),
            ("isi", self.isi.chars().count(), ISI_MAKS),
            (
                "kaki",
                self.kaki.as_deref().map_or(0, |k| k.chars().count()),
                KAKI_MAKS,
            ),
            ("total", self.total(), TOTAL_MAKS),
            ("jumlah kolom", self.kolom.len(), KOLOM_MAKS),
        ];
        for (bidang, aktual, batas) in cek {
            if aktual > batas {
                return Err(GalatKartu::baru(bidang, batas, aktual));
            }
        }
        for kolom in &self.kolom {
            if kolom.nama.chars().count() > NAMA_KOLOM_MAKS {
                return Err(GalatKartu::baru(
                    "nama kolom",
                    NAMA_KOLOM_MAKS,
                    kolom.nama.chars().count(),
                ));
            }
            if kolom.nilai.chars().count() > NILAI_KOLOM_MAKS {
                return Err(GalatKartu::baru(
                    "nilai kolom",
                    NILAI_KOLOM_MAKS,
                    kolom.nilai.chars().count(),
                ));
            }
        }
        if self.tombol.len() > TOMBOL_MAKS {
            return Err(GalatKartu::baru(
                "jumlah tombol",
                TOMBOL_MAKS,
                self.tombol.len(),
            ));
        }
        for tombol in &self.tombol {
            if tombol.label.is_empty() {
                return Err(GalatKartu::baru("label tombol", 1, 0));
            }
            if tombol.label.chars().count() > LABEL_TOMBOL_MAKS {
                return Err(GalatKartu::baru(
                    "label tombol",
                    LABEL_TOMBOL_MAKS,
                    tombol.label.chars().count(),
                ));
            }
            if tombol.id.is_empty() {
                return Err(GalatKartu::baru("id tombol", 1, 0));
            }
            if tombol.id.chars().count() > ID_TOMBOL_MAKS {
                return Err(GalatKartu::baru(
                    "id tombol",
                    ID_TOMBOL_MAKS,
                    tombol.id.chars().count(),
                ));
            }
        }
        self.validasi_discord()
    }

    /// Batas keras Discord, terpisah agar bisa diuji walau batas v0.1 lebih ketat.
    pub fn validasi_discord(&self) -> Result<(), GalatKartu> {
        let cek = [
            (
                "judul Discord",
                self.judul.chars().count(),
                DISCORD_JUDUL_MAKS,
            ),
            ("isi Discord", self.isi.chars().count(), DISCORD_ISI_MAKS),
            (
                "kaki Discord",
                self.kaki.as_deref().map_or(0, |k| k.chars().count()),
                DISCORD_KAKI_MAKS,
            ),
            ("total Discord", self.total(), DISCORD_TOTAL_MAKS),
            ("jumlah kolom Discord", self.kolom.len(), DISCORD_KOLOM_MAKS),
        ];
        for (bidang, aktual, batas) in cek {
            if aktual > batas {
                return Err(GalatKartu::baru(bidang, batas, aktual));
            }
        }
        for kolom in &self.kolom {
            if kolom.nama.chars().count() > DISCORD_NAMA_KOLOM_MAKS {
                return Err(GalatKartu::baru(
                    "nama kolom Discord",
                    DISCORD_NAMA_KOLOM_MAKS,
                    kolom.nama.chars().count(),
                ));
            }
            if kolom.nilai.chars().count() > DISCORD_NILAI_KOLOM_MAKS {
                return Err(GalatKartu::baru(
                    "nilai kolom Discord",
                    DISCORD_NILAI_KOLOM_MAKS,
                    kolom.nilai.chars().count(),
                ));
            }
        }
        if self.tombol.len() > TOMBOL_MAKS {
            return Err(GalatKartu::baru(
                "jumlah tombol",
                TOMBOL_MAKS,
                self.tombol.len(),
            ));
        }
        for tombol in &self.tombol {
            if tombol.label.is_empty() {
                return Err(GalatKartu::baru("label tombol", 1, 0));
            }
            if tombol.label.chars().count() > LABEL_TOMBOL_MAKS {
                return Err(GalatKartu::baru(
                    "label tombol",
                    LABEL_TOMBOL_MAKS,
                    tombol.label.chars().count(),
                ));
            }
            if tombol.id.is_empty() {
                return Err(GalatKartu::baru("id tombol", 1, 0));
            }
            if tombol.id.chars().count() > ID_TOMBOL_MAKS {
                return Err(GalatKartu::baru(
                    "id tombol",
                    ID_TOMBOL_MAKS,
                    tombol.id.chars().count(),
                ));
            }
        }
        Ok(())
    }

    /// Rapikan lalu pastikan hasilnya sah sebelum dikirim.
    pub fn siap(self) -> Result<Self, GalatKartu> {
        let kartu = self.rapikan();
        kartu.validasi()?;
        Ok(kartu)
    }
}
