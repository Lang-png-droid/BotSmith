//! Uji offline Jaga Grup: tombol, batas waktu, sapuan, SQLite.

use botsmith_inti::{
    GalatGerbang, GerbangDiscord, Kartu, Status, ID_TOMBOL_MAKS, LABEL_TOMBOL_MAKS,
};
use botsmith_jaga_grup::{
    kartu_contoh, kartu_panduan, nonaktifkan_kedaluwarsa, nonaktifkan_saat_mulai, tangani_tombol,
    waktu_sekarang, Hasil, HasilTombol, InteraksiTombol, KonteksPesan, PanelBaru, Simpanan,
    BALOK_AKTIF, MASA_TOMBOL_DETIK, STATUS_AKTIF, STATUS_KEDALUWARSA, STATUS_SELESAI,
};
use botsmith_uji::{GerbangTiruan, Panggilan};

fn konteks(balasan: Option<(&str, &str)>) -> KonteksPesan {
    KonteksPesan {
        guild: "guild-1".into(),
        kanal: "kanal-1".into(),
        pengirim: "pelapor-1".into(),
        balasan: balasan.map(|(pesan, pengirim)| botsmith_jaga_grup::Balasan {
            pesan: pesan.into(),
            pengirim: pengirim.into(),
        }),
        pemilik_aksi: true,
    }
}

fn konteks_bukan_pemilik(balasan: Option<(&str, &str)>) -> KonteksPesan {
    KonteksPesan {
        pemilik_aksi: false,
        ..konteks(balasan)
    }
}

fn panel_baru(berlaku_sampai: i64) -> PanelBaru {
    PanelBaru {
        guild: "guild-1".into(),
        kanal: "kanal-1".into(),
        pesan: "pesan-kartu-1".into(),
        target_pesan: "target-pesan-1".into(),
        target: "target-1".into(),
        pelapor: "pelapor-1".into(),
        alasan: "spam".into(),
        dibuat: berlaku_sampai - MASA_TOMBOL_DETIK,
        berlaku_sampai,
    }
}

fn interaksi(
    custom_id: &str,
    pengguna: &str,
    pemilik_aksi: bool,
    sekarang: i64,
) -> InteraksiTombol {
    InteraksiTombol {
        custom_id: custom_id.into(),
        guild: "guild-1".into(),
        kanal: "kanal-1".into(),
        pesan: "pesan-kartu-1".into(),
        pengguna: pengguna.into(),
        pemilik_aksi,
        sekarang,
    }
}

#[test]
fn kartu_tombol_valid() {
    assert_eq!(BALOK_AKTIF, ["jaga-grup"]);
    assert!(kartu_panduan().validasi().is_ok());
    let contoh = kartu_contoh();
    assert!(contoh.validasi().is_ok());
    assert_eq!(contoh.tombol.len(), 5);
    assert!(contoh.tombol.iter().all(|tombol| tombol.nonaktif));
    for tombol in &contoh.tombol {
        assert!(tombol.id.chars().count() <= ID_TOMBOL_MAKS);
        assert!(tombol.label.chars().count() <= LABEL_TOMBOL_MAKS);
    }
    assert!(kartu_panduan().tombol.is_empty());
}

#[test]
fn lapor_membuat_panel_dan_tombol() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    let hasil = botsmith_jaga_grup::jalankan(
        &gerbang,
        &simpanan,
        "!lapor spam",
        &konteks(Some(("target-pesan-1", "target-1"))),
    )
    .unwrap();
    assert!(matches!(hasil, Hasil::Terkirim { .. }));

    let Panggilan::Kirim { kartu, .. } = &gerbang.panggilan()[0] else {
        panic!("harus mengirim kartu");
    };
    let ids: Vec<&str> = kartu.tombol.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "jg:1:peringatkan",
            "jg:1:hapus",
            "jg:1:tendang",
            "jg:1:blokir",
            "jg:1:batalkan"
        ]
    );
    assert!(kartu.tombol.iter().all(|t| !t.nonaktif));
    assert_eq!(
        kartu
            .tombol
            .iter()
            .map(|t| t.label.as_str())
            .collect::<Vec<_>>(),
        [
            "Peringatkan",
            "Hapus pesan",
            "Tendang",
            "Blokir",
            "Batalkan"
        ]
    );

    let aktif = simpanan.semua_panel_aktif().unwrap();
    assert_eq!(aktif.len(), 1);
    assert_eq!(aktif[0].target, "target-1");
    assert_eq!(aktif[0].pelapor, "pelapor-1");
    assert_eq!(aktif[0].alasan, "spam");
    assert_eq!(aktif[0].pesan, "tiruan-1");
}

#[test]
fn lapor_bukan_pemilik_aksi_tidak_direspon() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    let hasil = botsmith_jaga_grup::jalankan(
        &gerbang,
        &simpanan,
        "!lapor spam",
        &konteks_bukan_pemilik(Some(("target-pesan-1", "target-1"))),
    )
    .unwrap();
    assert_eq!(hasil, Hasil::TidakDikenal);
    assert!(simpanan.semua_panel_aktif().unwrap().is_empty());
    assert_eq!(gerbang.jumlah(), 0);
}

#[test]
fn lapor_tanpa_balasan_ditolak() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    let hasil =
        botsmith_jaga_grup::jalankan(&gerbang, &simpanan, "!lapor spam", &konteks(None)).unwrap();
    let Hasil::Terkirim { kartu, .. } = hasil else {
        panic!("harus mengirim kartu galat");
    };
    assert_eq!(kartu.status, Status::Gagal);
    assert_eq!(kartu.judul, "Kode: E-0006");
    assert!(simpanan.semua_panel_aktif().unwrap().is_empty());
    assert_eq!(gerbang.jumlah(), 1);
}

#[test]
fn tombol_hanya_pemilik_aksi() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
    let id_str = format!("jg:{id}:peringatkan");

    // pelapor sendiri tidak lagi dikecualikan
    let pelapor = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&id_str, "pelapor-1", false, 900),
    )
    .unwrap();
    let HasilTombol::Ditolak { kartu } = pelapor else {
        panic!("pelapor harus ditolak");
    };
    assert_eq!(kartu.judul, "Kode: E-0006");
    assert_eq!(simpanan.panel(id).unwrap().unwrap().status, STATUS_AKTIF);
    assert_eq!(gerbang.jumlah(), 0);

    let ditolak = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&id_str, "orang-lain", false, 900),
    )
    .unwrap();
    let HasilTombol::Ditolak { kartu } = ditolak else {
        panic!("harus ditolak");
    };
    assert_eq!(kartu.judul, "Kode: E-0006");
    assert_eq!(simpanan.panel(id).unwrap().unwrap().status, STATUS_AKTIF);
    assert_eq!(gerbang.jumlah(), 0);

    let staf = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&id_str, "staf-1", true, 900),
    )
    .unwrap();
    assert!(matches!(staf, HasilTombol::Selesai { .. }));
    assert_eq!(simpanan.panel(id).unwrap().unwrap().status, STATUS_SELESAI);
}

#[test]
fn pelapor_tidak_dapat_menekan_aksi_moderasi() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    for aksi in ["hapus", "tendang", "blokir"] {
        let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
        let hasil = tangani_tombol(
            &gerbang,
            &simpanan,
            &interaksi(&format!("jg:{id}:{aksi}"), "pelapor-1", false, 900),
        )
        .unwrap();
        let HasilTombol::Ditolak { kartu } = hasil else {
            panic!("{aksi} harus ditolak untuk pelapor");
        };
        assert_eq!(kartu.judul, "Kode: E-0006");
        assert_eq!(simpanan.panel(id).unwrap().unwrap().status, STATUS_AKTIF);
    }
    assert_eq!(gerbang.jumlah(), 0);
}

#[test]
fn tombol_kedaluwarsa_dan_sapuan() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    let id = simpanan.buat_panel(&panel_baru(900)).unwrap();
    let id_str = format!("jg:{id}:peringatkan");
    let hasil = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&id_str, "staf-1", true, 900),
    )
    .unwrap();
    let HasilTombol::Ditolak { kartu } = hasil else {
        panic!("harus ditolak");
    };
    assert_eq!(kartu.judul, "Kode: E-0006");
    assert_eq!(
        simpanan.panel(id).unwrap().unwrap().status,
        STATUS_KEDALUWARSA
    );

    let lain = simpanan.buat_panel(&panel_baru(500)).unwrap();
    assert_eq!(
        nonaktifkan_kedaluwarsa(&gerbang, &simpanan, 600).unwrap(),
        1
    );
    let Panggilan::Ubah { kartu, .. } = &gerbang.panggilan()[0] else {
        panic!("harus mengubah kartu");
    };
    assert_eq!(kartu.tombol.len(), 5);
    assert!(kartu.tombol.iter().all(|t| t.nonaktif));
    assert_eq!(
        simpanan.panel(lain).unwrap().unwrap().status,
        STATUS_KEDALUWARSA
    );
}

#[test]
fn tombol_mati_saat_mulai() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    let id = simpanan
        .buat_panel(&panel_baru(waktu_sekarang() + 10_000))
        .unwrap();

    assert_eq!(nonaktifkan_saat_mulai(&gerbang, &simpanan).unwrap(), 1);
    let panggilan = gerbang.panggilan();
    let ubah: Vec<&Panggilan> = panggilan
        .iter()
        .filter(|p| matches!(p, Panggilan::Ubah { .. }))
        .collect();
    assert_eq!(ubah.len(), 1);
    let Panggilan::Ubah { kartu, .. } = ubah[0] else {
        unreachable!();
    };
    assert_eq!(kartu.tombol.len(), 5);
    assert!(kartu.tombol.iter().all(|t| t.nonaktif));
    assert_eq!(
        simpanan.panel(id).unwrap().unwrap().status,
        STATUS_KEDALUWARSA
    );

    assert_eq!(nonaktifkan_saat_mulai(&gerbang, &simpanan).unwrap(), 0);
    let panggilan = gerbang.panggilan();
    let ubah_ulang = panggilan
        .iter()
        .filter(|p| matches!(p, Panggilan::Ubah { .. }))
        .count();
    assert_eq!(ubah_ulang, 1);
}

struct GerbangUbahGagal {
    dalam: GerbangTiruan,
    gagal_sekali: std::sync::Mutex<bool>,
    ubah: std::sync::atomic::AtomicUsize,
}

impl GerbangDiscord for GerbangUbahGagal {
    fn kirim(&self, kanal: &str, kartu: &Kartu) -> Result<String, GalatGerbang> {
        self.dalam.kirim(kanal, kartu)
    }

    fn hapus_pesan(&self, kanal: &str, id_pesan: &str) -> Result<(), GalatGerbang> {
        self.dalam.hapus_pesan(kanal, id_pesan)
    }

    fn ubah_pesan(
        &self,
        _kanal: &str,
        _id_pesan: &str,
        _kartu: &Kartu,
    ) -> Result<(), GalatGerbang> {
        self.ubah.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut gagal = self.gagal_sekali.lock().unwrap();
        if *gagal {
            *gagal = false;
            return Err(GalatGerbang::baru("E-0001", "Gagal mengubah kartu"));
        }
        Ok(())
    }
}

#[test]
fn sapuan_lanjut_setelah_satu_ubah_gagal() {
    let gerbang = GerbangUbahGagal {
        dalam: GerbangTiruan::baru(),
        gagal_sekali: std::sync::Mutex::new(true),
        ubah: std::sync::atomic::AtomicUsize::new(0),
    };
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    let id1 = simpanan.buat_panel(&panel_baru(100)).unwrap();
    let id2 = simpanan.buat_panel(&panel_baru(100)).unwrap();

    let hasil = nonaktifkan_kedaluwarsa(&gerbang, &simpanan, 200);
    assert!(hasil.is_err());
    assert_eq!(gerbang.ubah.load(std::sync::atomic::Ordering::SeqCst), 2);
    assert_eq!(
        simpanan.panel(id1).unwrap().unwrap().status,
        STATUS_KEDALUWARSA
    );
    assert_eq!(
        simpanan.panel(id2).unwrap().unwrap().status,
        STATUS_KEDALUWARSA
    );
}

struct GerbangHapusSebelumIsi<'a> {
    dalam: GerbangTiruan,
    simpanan: &'a Simpanan,
}

impl GerbangDiscord for GerbangHapusSebelumIsi<'_> {
    fn kirim(&self, kanal: &str, kartu: &Kartu) -> Result<String, GalatGerbang> {
        for panel in self.simpanan.semua_panel_aktif()? {
            self.simpanan.hapus_panel(panel.id)?;
        }
        self.dalam.kirim(kanal, kartu)
    }

    fn hapus_pesan(&self, kanal: &str, id_pesan: &str) -> Result<(), GalatGerbang> {
        self.dalam.hapus_pesan(kanal, id_pesan)
    }
}

#[test]
fn panel_dihapus_bila_isi_pesan_gagal() {
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    let gerbang = GerbangHapusSebelumIsi {
        dalam: GerbangTiruan::baru(),
        simpanan: &simpanan,
    };
    let hasil = botsmith_jaga_grup::jalankan(
        &gerbang,
        &simpanan,
        "!lapor spam",
        &konteks(Some(("target-pesan-1", "target-1"))),
    );
    assert!(hasil.is_err());
    assert!(simpanan.semua_panel_aktif().unwrap().is_empty());
}

#[test]
fn tombol_tidak_dapat_ditekan_dua_kali() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
    let id_str = format!("jg:{id}:peringatkan");

    let pertama = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&id_str, "staf-1", true, 900),
    )
    .unwrap();
    assert!(matches!(pertama, HasilTombol::Selesai { .. }));

    let kedua = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&id_str, "staf-1", true, 900),
    )
    .unwrap();
    let HasilTombol::Ditolak { kartu } = kedua else {
        panic!("tombol kedua harus ditolak");
    };
    assert_eq!(kartu.judul, "Kode: E-0006");
    assert_eq!(
        simpanan.jumlah_peringatan("guild-1", "target-1").unwrap(),
        1
    );
    assert_eq!(gerbang.jumlah(), 0);
}

#[test]
fn aksi_moderation() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();

    // peringatkan
    let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
    let hasil = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&format!("jg:{id}:peringatkan"), "staf-1", true, 900),
    )
    .unwrap();
    let HasilTombol::Selesai { kartu } = hasil else {
        panic!("peringatkan harus selesai");
    };
    assert!(kartu.tombol.iter().all(|t| t.nonaktif));
    assert_eq!(
        simpanan.jumlah_peringatan("guild-1", "target-1").unwrap(),
        1
    );
    assert_eq!(simpanan.panel(id).unwrap().unwrap().status, STATUS_SELESAI);

    // hapus
    let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
    let hasil = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&format!("jg:{id}:hapus"), "staf-1", true, 900),
    )
    .unwrap();
    assert!(matches!(hasil, HasilTombol::Selesai { .. }));
    assert!(matches!(
        gerbang.panggilan().last(),
        Some(Panggilan::Hapus { .. })
    ));
    assert_eq!(simpanan.panel(id).unwrap().unwrap().status, STATUS_SELESAI);

    // tendang
    let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
    let hasil = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&format!("jg:{id}:tendang"), "staf-1", true, 900),
    )
    .unwrap();
    assert!(matches!(hasil, HasilTombol::Selesai { .. }));
    assert!(matches!(
        gerbang.panggilan().last(),
        Some(Panggilan::Tendang { .. })
    ));
    assert_eq!(simpanan.panel(id).unwrap().unwrap().status, STATUS_SELESAI);

    // blokir
    let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
    let hasil = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&format!("jg:{id}:blokir"), "staf-1", true, 900),
    )
    .unwrap();
    assert!(matches!(hasil, HasilTombol::Selesai { .. }));
    assert!(matches!(
        gerbang.panggilan().last(),
        Some(Panggilan::Blokir { .. })
    ));
    assert_eq!(simpanan.panel(id).unwrap().unwrap().status, STATUS_SELESAI);

    // batalkan
    let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
    let hasil = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&format!("jg:{id}:batalkan"), "staf-1", true, 900),
    )
    .unwrap();
    let HasilTombol::Selesai { kartu } = hasil else {
        panic!("batalkan harus selesai");
    };
    assert!(kartu.kolom.iter().any(|k| k.nilai.contains("dibatalkan")));
    assert_eq!(simpanan.panel(id).unwrap().unwrap().status, STATUS_SELESAI);
}

#[test]
fn eksekutor_dan_alasan_tercatat() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();

    // peringatkan mencatat eksekutor di peringatan dan panel
    let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
    let hasil = tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&format!("jg:{id}:peringatkan"), "staf-9", true, 900),
    )
    .unwrap();
    let HasilTombol::Selesai { kartu } = hasil else {
        panic!("peringatkan harus selesai");
    };
    assert_eq!(simpanan.panel(id).unwrap().unwrap().eksekutor, "staf-9");
    assert!(kartu.kolom.iter().any(|k| k.nilai == "staf-9"));
    let daftar = simpanan.daftar_peringatan("guild-1", "target-1").unwrap();
    assert_eq!(daftar.len(), 1);
    assert_eq!(daftar[0].alasan, "spam");
    assert_eq!(daftar[0].eksekutor, "staf-9");

    // tendang/blokir memakai alasan laporan
    let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
    tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&format!("jg:{id}:tendang"), "staf-1", true, 900),
    )
    .unwrap();
    let panggilan = gerbang.panggilan();
    let Some(Panggilan::Tendang { alasan, .. }) = panggilan.last() else {
        panic!("harus memanggil tendang");
    };
    assert_eq!(alasan, "spam");

    let id = simpanan.buat_panel(&panel_baru(1_000)).unwrap();
    tangani_tombol(
        &gerbang,
        &simpanan,
        &interaksi(&format!("jg:{id}:blokir"), "staf-1", true, 900),
    )
    .unwrap();
    let panggilan = gerbang.panggilan();
    let Some(Panggilan::Blokir { alasan, .. }) = panggilan.last() else {
        panic!("harus memanggil blokir");
    };
    assert_eq!(alasan, "spam");
}

#[test]
fn peringatan_hanya_pemilik_aksi() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    let bukan = konteks_bukan_pemilik(None);
    let hasil =
        botsmith_jaga_grup::jalankan(&gerbang, &simpanan, "!peringatan 42", &bukan).unwrap();
    assert_eq!(hasil, Hasil::TidakDikenal);
    assert_eq!(gerbang.jumlah(), 0);

    let kosong =
        botsmith_jaga_grup::jalankan(&gerbang, &simpanan, "!peringatan 42", &konteks(None))
            .unwrap();
    let Hasil::Terkirim { kartu, .. } = kosong else {
        panic!("harus mengirim kartu");
    };
    assert!(kartu.isi.contains("Belum ada peringatan"));

    simpanan
        .tambah_peringatan("guild-1", "42", "spam", 100, "staf-1")
        .unwrap();
    let ada = botsmith_jaga_grup::jalankan(&gerbang, &simpanan, "!peringatan 42", &konteks(None))
        .unwrap();
    let Hasil::Terkirim { kartu, .. } = ada else {
        panic!("harus mengirim kartu");
    };
    assert!(kartu.isi.contains("1 peringatan"));
    assert!(kartu.kolom.iter().any(|k| k.nilai.contains("spam")));
    assert!(kartu.kolom.iter().any(|k| k.nilai.contains("staf-1")));
    assert_eq!(gerbang.jumlah(), 2);
}

#[test]
fn peringatan_input_tidak_sah_ditolak() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    for masukan in ["!peringatan", "!peringatan abc", "!peringatan 12x"] {
        let hasil =
            botsmith_jaga_grup::jalankan(&gerbang, &simpanan, masukan, &konteks(None)).unwrap();
        let Hasil::Terkirim { kartu, .. } = hasil else {
            panic!("{masukan} harus mengirim kartu galat");
        };
        assert_eq!(kartu.judul, "Kode: E-0006");
    }
    let luar = KonteksPesan {
        guild: String::new(),
        ..konteks(None)
    };
    let hasil = botsmith_jaga_grup::jalankan(&gerbang, &simpanan, "!peringatan 42", &luar).unwrap();
    let Hasil::Terkirim { kartu, .. } = hasil else {
        panic!("harus mengirim kartu galat");
    };
    assert_eq!(kartu.judul, "Kode: E-0006");
}

#[test]
fn custom_id_tidak_dikenal() {
    let gerbang = GerbangTiruan::baru();
    let simpanan = Simpanan::dalam_memori("uji-jaga-grup").unwrap();
    for id in ["acak", "jg:0:hapus", "jg:1:tidak-ada", "xx:1:hapus"] {
        let hasil =
            tangani_tombol(&gerbang, &simpanan, &interaksi(id, "pelapor-1", true, 900)).unwrap();
        let HasilTombol::Ditolak { kartu } = hasil else {
            panic!("custom_id {id} harus ditolak");
        };
        assert_eq!(kartu.judul, "Kode: E-0006");
    }
    assert_eq!(gerbang.jumlah(), 0);
}

struct Bersih(std::path::PathBuf);

impl Drop for Bersih {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        let mut journal = self.0.as_os_str().to_owned();
        journal.push("-journal");
        let _ = std::fs::remove_file(std::path::PathBuf::from(journal));
    }
}

#[test]
fn data_bertahan_saat_dibuka_ulang() {
    let unik = format!(
        "botsmith-uji-jaga-{}-{}.sqlite",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let path = std::env::temp_dir().join(unik);
    let _bersih = Bersih(path.clone());

    let id = {
        let simpanan = Simpanan::buka(&path, "uji-jaga-grup").unwrap();
        simpanan.buat_panel(&panel_baru(1_000)).unwrap()
    };
    let simpanan = Simpanan::buka(&path, "uji-jaga-grup").unwrap();
    let panel = simpanan
        .panel(id)
        .unwrap()
        .expect("panel harus terbaca ulang");
    assert_eq!(panel.alasan, "spam");
    assert_eq!(panel.status, STATUS_AKTIF);
}
