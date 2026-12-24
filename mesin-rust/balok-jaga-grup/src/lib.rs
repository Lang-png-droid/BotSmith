//! Balok Jaga Grup: laporan bermarkas tombol yang mati saat timeout atau restart.

pub mod konfigurasi;
pub mod simpanan;

use std::time::{SystemTime, UNIX_EPOCH};

use botsmith_inti::{
    GalatGerbang, GayaTombol, GerbangDiscord, Kartu, KodeError, Status, Tombol, NILAI_KOLOM_MAKS,
};

pub use simpanan::{
    Panel, PanelBaru, Peringatan, Simpanan, STATUS_AKTIF, STATUS_KEDALUWARSA, STATUS_SELESAI,
};

pub const BALOK_AKTIF: &[&str] = &["jaga-grup"];
pub const AWAL_ID: &str = "jg:";
pub const TOMBOL_AKSI: [&str; 5] = ["peringatkan", "hapus", "tendang", "blokir", "batalkan"];
pub const MASA_TOMBOL_DETIK: i64 = 300;
pub const SAPUAN_DETIK: u64 = 30;

const KAKI: &str = "BotSmith v0.5";
const TANPA_ALASAN: &str = "Tanpa alasan";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Balasan {
    pub pesan: String,
    pub pengirim: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KonteksPesan {
    pub guild: String,
    pub kanal: String,
    pub pengirim: String,
    pub balasan: Option<Balasan>,
    pub pemilik_aksi: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteraksiTombol {
    pub custom_id: String,
    pub guild: String,
    pub kanal: String,
    pub pesan: String,
    pub pengguna: String,
    pub pemilik_aksi: bool,
    pub sekarang: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hasil {
    Terkirim { id_pesan: String, kartu: Kartu },
    TidakDikenal,
}

pub fn kartu_peringatan(target: &str, peringatan: &[Peringatan]) -> Kartu {
    let jumlah = peringatan.len();
    if jumlah == 0 {
        return Kartu::baru(
            Status::Tema,
            "Riwayat Peringatan",
            format!("Belum ada peringatan untuk {target} di server ini."),
        )
        .dengan_kaki(KAKI)
        .siap()
        .expect("kartu peringatan selalu sah");
    }
    let daftar: Vec<String> = peringatan
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let alasan = botsmith_inti::potong(&p.alasan, 60);
            let eksekutor = if p.eksekutor.is_empty() {
                "tidak diketahui".to_owned()
            } else {
                p.eksekutor.clone()
            };
            format!("{}. {} (oleh {}, {})", i + 1, alasan, eksekutor, p.waktu)
        })
        .collect();
    let ringkas = botsmith_inti::potong(&daftar.join("\n"), 900);
    Kartu::baru(
        Status::Peringatan,
        "Riwayat Peringatan",
        format!("{target} memiliki {jumlah} peringatan."),
    )
    .tambah_kolom("Daftar", ringkas)
    .dengan_kaki(KAKI)
    .siap()
    .expect("kartu peringatan selalu sah")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HasilTombol {
    Selesai { kartu: Kartu },
    Ditolak { kartu: Kartu },
}

pub fn waktu_sekarang() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

/// Kirim kartu panduan tanpa tombol.
pub fn kartu_panduan() -> Kartu {
    Kartu::baru(
        Status::Tema,
        "Bantuan Jaga Grup",
        "Moderasi ringan dengan tombol yang berhenti otomatis.",
    )
    .tambah_kolom("lapor", "Balas pesan lalu ketik !lapor <alasan>.")
    .tambah_kolom(
        "tombol",
        "Hanya staf atau pemilik server yang boleh melapor dan menekan; aktif 300 detik.",
    )
    .tambah_kolom(
        "peringatan",
        "Ketik !peringatan <id> untuk melihat riwayat peringatan.",
    )
    .dengan_kaki(KAKI)
    .siap()
    .expect("kartu panduan selalu sah")
}

/// Kartu contoh dengan tombol nonaktif untuk validasi saat bot siap.
pub fn kartu_contoh() -> Kartu {
    kartu_hasil(&panel_contoh(), "Contoh kartu")
}

pub fn jalankan(
    gerbang: &dyn GerbangDiscord,
    simpanan: &Simpanan,
    masukan: &str,
    konteks: &KonteksPesan,
) -> Result<Hasil, GalatGerbang> {
    let perintah = masukan.trim().trim_start_matches(['!', '/']).to_lowercase();
    let (kata, alasan) = perintah
        .split_once(char::is_whitespace)
        .unwrap_or((&perintah, ""));
    let alasan = botsmith_inti::potong(alasan.trim(), NILAI_KOLOM_MAKS);
    let alasan = if alasan.is_empty() {
        TANPA_ALASAN
    } else {
        &alasan
    };

    let kartu = match kata {
        "jaga-grup" => kartu_panduan(),
        "peringatan" => {
            if !konteks.pemilik_aksi {
                return Ok(Hasil::TidakDikenal);
            }
            if konteks.guild.is_empty() {
                kartu_gagal("Perintah hanya di server")
            } else {
                let target = perintah
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                if target.is_empty() || !target.bytes().all(|b| b.is_ascii_digit()) {
                    kartu_gagal("Sebutkan ID anggota")
                } else {
                    let daftar = simpanan.daftar_peringatan(&konteks.guild, &target)?;
                    kartu_peringatan(&target, &daftar)
                }
            }
        }
        "lapor" => {
            if !konteks.pemilik_aksi {
                return Ok(Hasil::TidakDikenal);
            }
            if konteks.guild.is_empty() {
                kartu_gagal("Perintah hanya di server")
            } else {
                match &konteks.balasan {
                    Some(balasan) if !balasan.pengirim.is_empty() => {
                        let dibuat = waktu_sekarang();
                        let data = PanelBaru {
                            guild: konteks.guild.clone(),
                            kanal: konteks.kanal.clone(),
                            pesan: String::new(),
                            target_pesan: balasan.pesan.clone(),
                            target: balasan.pengirim.clone(),
                            pelapor: konteks.pengirim.clone(),
                            alasan: alasan.to_owned(),
                            dibuat,
                            berlaku_sampai: dibuat + MASA_TOMBOL_DETIK,
                        };
                        let id = simpanan.buat_panel(&data)?;
                        let kartu = kartu_tombol(id, &data);
                        match gerbang.kirim(&konteks.kanal, &kartu) {
                            Ok(id_pesan) => {
                                if let Err(galat) = simpanan.isi_pesan_panel(id, &id_pesan) {
                                    if let Err(galat_hapus) = simpanan.hapus_panel(id) {
                                        simpanan.tandai_status(id, STATUS_KEDALUWARSA)?;
                                        return Err(galat_hapus);
                                    }
                                    return Err(galat);
                                }
                                return Ok(Hasil::Terkirim { id_pesan, kartu });
                            }
                            Err(galat) => {
                                simpanan.hapus_panel(id)?;
                                return Err(galat);
                            }
                        }
                    }
                    _ => kartu_gagal("Laporan harus membalas pesan"),
                }
            }
        }
        _ => return Ok(Hasil::TidakDikenal),
    };
    let id_pesan = gerbang.kirim(&konteks.kanal, &kartu)?;
    Ok(Hasil::Terkirim { id_pesan, kartu })
}

pub fn tangani_tombol(
    gerbang: &dyn GerbangDiscord,
    simpanan: &Simpanan,
    interaksi: &InteraksiTombol,
) -> Result<HasilTombol, GalatGerbang> {
    let Some((id, aksi)) = parse_custom_id(&interaksi.custom_id) else {
        return Ok(HasilTombol::Ditolak {
            kartu: kartu_gagal("Tombol tidak dikenal"),
        });
    };

    let tidak_aktif = || {
        Ok(HasilTombol::Ditolak {
            kartu: kartu_gagal("Tombol sudah tidak aktif"),
        })
    };

    let Some(panel) = simpanan.panel(id)? else {
        return tidak_aktif();
    };
    let tidak_cocok = panel.guild != interaksi.guild
        || panel.kanal != interaksi.kanal
        || panel.pesan != interaksi.pesan;
    let kedaluwarsa = interaksi.sekarang >= panel.berlaku_sampai;
    if panel.status != STATUS_AKTIF || tidak_cocok || kedaluwarsa {
        if panel.status != STATUS_SELESAI {
            simpanan.tandai_status(id, STATUS_KEDALUWARSA)?;
        }
        return tidak_aktif();
    }

    if !interaksi.pemilik_aksi {
        return Ok(HasilTombol::Ditolak {
            kartu: kartu_gagal("Hanya staf atau pemilik server"),
        });
    }

    if !simpanan.klaim_panel(id)? {
        return tidak_aktif();
    }
    simpanan.tandai_eksekutor(id, &interaksi.pengguna)?;

    match aksi {
        "peringatkan" => {
            simpanan.tambah_peringatan(
                &panel.guild,
                &panel.target,
                &panel.alasan,
                interaksi.sekarang,
                &interaksi.pengguna,
            )?;
            let jumlah = simpanan.jumlah_peringatan(&panel.guild, &panel.target)?;
            selesaikan(
                simpanan,
                &panel,
                &format!("Peringatan ke-{jumlah} tercatat"),
                &interaksi.pengguna,
            )
        }
        "hapus" => {
            gerbang.hapus_pesan(&panel.kanal, &panel.target_pesan)?;
            selesaikan(
                simpanan,
                &panel,
                "Pesan pelanggar dihapus",
                &interaksi.pengguna,
            )
        }
        "tendang" => {
            gerbang.tendang(&panel.guild, &panel.target, &panel.alasan)?;
            selesaikan(simpanan, &panel, "Anggota dikeluarkan", &interaksi.pengguna)
        }
        "blokir" => {
            gerbang.blokir(&panel.guild, &panel.target, &panel.alasan)?;
            selesaikan(simpanan, &panel, "Anggota diblokir", &interaksi.pengguna)
        }
        "batalkan" => selesaikan(simpanan, &panel, "Laporan dibatalkan", &interaksi.pengguna),
        _ => Ok(HasilTombol::Ditolak {
            kartu: kartu_gagal("Tombol tidak dikenal"),
        }),
    }
}

fn selesaikan(
    simpanan: &Simpanan,
    panel: &Panel,
    pesan: &str,
    eksekutor: &str,
) -> Result<HasilTombol, GalatGerbang> {
    simpanan.tandai_status(panel.id, STATUS_SELESAI)?;
    Ok(HasilTombol::Selesai {
        kartu: kartu_hasil_eksekutor(panel, pesan, eksekutor),
    })
}

pub fn nonaktifkan_kedaluwarsa(
    gerbang: &dyn GerbangDiscord,
    simpanan: &Simpanan,
    sekarang: i64,
) -> Result<usize, GalatGerbang> {
    nonaktifkan(
        simpanan.panel_aktif_kedaluwarsa(sekarang)?,
        gerbang,
        simpanan,
    )
}

pub fn nonaktifkan_saat_mulai(
    gerbang: &dyn GerbangDiscord,
    simpanan: &Simpanan,
) -> Result<usize, GalatGerbang> {
    nonaktifkan(simpanan.semua_panel_aktif()?, gerbang, simpanan)
}

fn nonaktifkan(
    panel: Vec<Panel>,
    gerbang: &dyn GerbangDiscord,
    simpanan: &Simpanan,
) -> Result<usize, GalatGerbang> {
    let mut jumlah = 0;
    let mut galat_pertama = None;
    for panel in panel {
        simpanan.tandai_status(panel.id, STATUS_KEDALUWARSA)?;
        let kartu = kartu_hasil(&panel, "Tombol sudah tidak aktif");
        if let Err(galat) = gerbang.ubah_pesan(&panel.kanal, &panel.pesan, &kartu) {
            if galat_pertama.is_none() {
                galat_pertama = Some(galat);
            }
            continue;
        }
        jumlah += 1;
    }
    match galat_pertama {
        Some(galat) => Err(galat),
        None => Ok(jumlah),
    }
}

fn parse_custom_id(custom_id: &str) -> Option<(i64, &str)> {
    let sisa = custom_id.strip_prefix(AWAL_ID)?;
    let (id, aksi) = sisa.split_once(':')?;
    let id = id.parse::<i64>().ok()?;
    if id <= 0 || !TOMBOL_AKSI.contains(&aksi) {
        return None;
    }
    Some((id, aksi))
}

fn kartu_gagal(pesan: &str) -> Kartu {
    KodeError::baru("E-0006", pesan)
        .ke_kartu()
        .dengan_kaki(KAKI)
        .siap()
        .expect("kartu galat selalu sah")
}

fn kartu_tombol(id: i64, data: &PanelBaru) -> Kartu {
    kartu_panel(id, &data.target, &data.pelapor, &data.alasan, None)
}

fn kartu_hasil(panel: &Panel, hasil: &str) -> Kartu {
    kartu_panel(
        panel.id,
        &panel.target,
        &panel.pelapor,
        &panel.alasan,
        Some(hasil),
    )
}

fn kartu_hasil_eksekutor(panel: &Panel, hasil: &str, eksekutor: &str) -> Kartu {
    let mut kartu = kartu_panel(
        panel.id,
        &panel.target,
        &panel.pelapor,
        &panel.alasan,
        Some(hasil),
    );
    if !eksekutor.is_empty() {
        kartu = kartu.tambah_kolom("Eksekutor", eksekutor);
    }
    kartu
}

fn kartu_panel(id: i64, target: &str, pelapor: &str, alasan: &str, hasil: Option<&str>) -> Kartu {
    let mut kartu = Kartu::baru(
        Status::Peringatan,
        "Laporan Jaga Grup",
        "Pilih tindakan moderasi untuk pesan yang dilaporkan.",
    )
    .tambah_kolom("Target", target)
    .tambah_kolom("Pelapor", pelapor)
    .tambah_kolom("Alasan", alasan)
    .tambah_kolom("Berlaku", "300 detik");
    if let Some(hasil) = hasil {
        kartu = kartu.tambah_kolom("Hasil", hasil);
    }
    let gaya = [
        GayaTombol::Sekunder,
        GayaTombol::Bahaya,
        GayaTombol::Bahaya,
        GayaTombol::Bahaya,
        GayaTombol::Sekunder,
    ];
    let label = [
        "Peringatkan",
        "Hapus pesan",
        "Tendang",
        "Blokir",
        "Batalkan",
    ];
    let tombol: Vec<Tombol> = TOMBOL_AKSI
        .iter()
        .zip(label.into_iter())
        .zip(gaya.into_iter())
        .map(|((aksi, label), gaya)| {
            let tombol = Tombol::baru(format!("{AWAL_ID}{id}:{aksi}"), label, gaya);
            if hasil.is_some() {
                tombol.nonaktifkan()
            } else {
                tombol
            }
        })
        .collect();
    kartu
        .dengan_tombol(tombol)
        .dengan_kaki(KAKI)
        .siap()
        .expect("kartu panel selalu sah")
}

fn panel_contoh() -> Panel {
    Panel {
        id: 0,
        guild: String::new(),
        kanal: String::new(),
        pesan: String::new(),
        target_pesan: String::new(),
        target: "contoh".to_owned(),
        pelapor: "contoh".to_owned(),
        alasan: "Contoh".to_owned(),
        dibuat: 0,
        berlaku_sampai: MASA_TOMBOL_DETIK,
        status: STATUS_AKTIF.to_owned(),
        eksekutor: String::new(),
    }
}
