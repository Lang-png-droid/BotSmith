use botsmith_inti::{
    kolom, potong, GalatKartu, GayaTombol, GerbangDiscord, Kartu, KodeError, Status, Tombol,
    DISCORD_ISI_MAKS, DISCORD_JUDUL_MAKS, DISCORD_KAKI_MAKS, DISCORD_KOLOM_MAKS,
    DISCORD_NAMA_KOLOM_MAKS, DISCORD_NILAI_KOLOM_MAKS, DISCORD_TOTAL_MAKS, ID_TOMBOL_MAKS,
    ISI_MAKS, JUDUL_MAKS, KAKI_MAKS, KODE_ERROR_MAKS, KOLOM_MAKS, LABEL_TOMBOL_MAKS,
    LOG_DETAIL_MAKS, NAMA_KOLOM_MAKS, NILAI_KOLOM_MAKS, PESAN_MAKS, TOMBOL_MAKS, TOTAL_MAKS,
};
use botsmith_uji::GerbangTiruan;

fn ulang(c: char, n: usize) -> String {
    std::iter::repeat_n(c, n).collect()
}

fn kartu_valid() -> Kartu {
    Kartu::baru(Status::Tema, "Judul", "Isi")
}

#[test]
fn batas_setiap_bidang_diterapkan_dengan_elipsis() {
    let mut k = Kartu::baru(
        Status::Tema,
        ulang('a', JUDUL_MAKS + 1),
        ulang('b', ISI_MAKS + 1),
    );
    k = k.tambah_kolom(
        ulang('c', NAMA_KOLOM_MAKS + 1),
        ulang('d', NILAI_KOLOM_MAKS + 1),
    );
    k = k.dengan_kaki(ulang('e', KAKI_MAKS + 1));
    let k = k.rapikan();

    assert_eq!(k.judul.chars().count(), JUDUL_MAKS);
    assert!(k.judul.ends_with("..."));
    assert_eq!(k.isi.chars().count(), ISI_MAKS);
    assert!(k.isi.ends_with("..."));
    assert_eq!(k.kolom[0].nama.chars().count(), NAMA_KOLOM_MAKS);
    assert_eq!(k.kolom[0].nilai.chars().count(), NILAI_KOLOM_MAKS);
    assert_eq!(k.kaki.as_deref().unwrap().chars().count(), KAKI_MAKS);
    assert!(k.validasi().is_ok());
    assert_eq!(potong("abcdefgh", 5), "ab...");
    assert_eq!(potong("abc", 8), "abc");
}

#[test]
fn validasi_menolak_kelebihan_setiap_bidang() {
    let kasus: Vec<(Kartu, &'static str)> = vec![
        (
            Kartu::baru(Status::Tema, ulang('a', JUDUL_MAKS + 1), "isi"),
            "judul",
        ),
        (
            Kartu::baru(Status::Tema, "judul", ulang('b', ISI_MAKS + 1)),
            "isi",
        ),
        (kartu_valid().dengan_kaki(ulang('c', KAKI_MAKS + 1)), "kaki"),
        (
            kartu_valid().tambah_kolom(ulang('d', NAMA_KOLOM_MAKS + 1), "n"),
            "nama kolom",
        ),
        (
            kartu_valid().tambah_kolom("n", ulang('e', NILAI_KOLOM_MAKS + 1)),
            "nilai kolom",
        ),
    ];
    for (kartu, bidang) in kasus {
        let galat: GalatKartu = kartu.validasi().unwrap_err();
        assert_eq!(galat.bidang, bidang);
    }

    let banyak = (0..KOLOM_MAKS + 1).fold(kartu_valid(), |k, i| k.tambah_kolom(i.to_string(), "n"));
    assert_eq!(banyak.validasi().unwrap_err().bidang, "jumlah kolom");
    assert_eq!(banyak.clone().rapikan().kolom.len(), KOLOM_MAKS);
}

#[test]
fn total_dibatasi_dan_dapat_dipangkas() {
    let besar = (0..KOLOM_MAKS).fold(kartu_valid(), |k, i| {
        k.tambah_kolom(i.to_string(), ulang('x', NILAI_KOLOM_MAKS))
    });
    assert!(besar.total() > TOTAL_MAKS);
    assert_eq!(besar.validasi().unwrap_err().bidang, "total");
    let rapih = besar.rapikan();
    assert!(rapih.total() <= TOTAL_MAKS);
    assert!(rapih.validasi().is_ok());
}

#[test]
fn batas_keras_discord_juga_ditegakkan() {
    let kasus: Vec<(Kartu, &'static str)> = vec![
        (
            Kartu::baru(Status::Tema, ulang('a', DISCORD_JUDUL_MAKS + 1), "i"),
            "judul Discord",
        ),
        (
            Kartu::baru(Status::Tema, "j", ulang('b', DISCORD_ISI_MAKS + 1)),
            "isi Discord",
        ),
        (
            kartu_valid().dengan_kaki(ulang('c', DISCORD_KAKI_MAKS + 1)),
            "kaki Discord",
        ),
        (
            kartu_valid().tambah_kolom(ulang('d', DISCORD_NAMA_KOLOM_MAKS + 1), "n"),
            "nama kolom Discord",
        ),
        (
            kartu_valid().tambah_kolom("n", ulang('e', DISCORD_NILAI_KOLOM_MAKS + 1)),
            "nilai kolom Discord",
        ),
    ];
    for (kartu, bidang) in kasus {
        assert_eq!(kartu.validasi_discord().unwrap_err().bidang, bidang);
    }

    let banyak =
        (0..DISCORD_KOLOM_MAKS + 1).fold(kartu_valid(), |k, i| k.tambah_kolom(i.to_string(), "n"));
    assert_eq!(
        banyak.validasi_discord().unwrap_err().bidang,
        "jumlah kolom Discord"
    );

    let total = (0..DISCORD_KOLOM_MAKS).fold(Kartu::baru(Status::Tema, "j", ""), |k, i| {
        k.tambah_kolom(i.to_string(), ulang('z', 240))
    });
    assert!(total.total() > DISCORD_TOTAL_MAKS);
    assert_eq!(
        total.validasi_discord().unwrap_err().bidang,
        "total Discord"
    );
}

#[test]
fn unicode_dihitung_per_karakter_bukan_byte() {
    let emoji: String = ulang('🎉', JUDUL_MAKS + 1);
    assert!(emoji.len() > emoji.chars().count());
    let k = Kartu::baru(Status::Tema, emoji, "").rapikan();
    assert_eq!(k.judul.chars().count(), JUDUL_MAKS);
    assert_eq!(
        k.judul.chars().filter(|&c| c == '🎉').count(),
        JUDUL_MAKS - 3
    );
    assert!(k.validasi().is_ok());

    let pas = ulang('🎉', JUDUL_MAKS);
    assert_eq!(
        Kartu::baru(Status::Tema, pas.clone(), "").rapikan().judul,
        pas
    );
    assert_eq!(
        Kartu::baru(Status::Tema, "j", ulang('é', ISI_MAKS + 1))
            .rapikan()
            .isi
            .chars()
            .count(),
        ISI_MAKS
    );
}

#[test]
fn warna_mengikuti_status() {
    assert_eq!(Status::Tema.warna(), 0x5865_F2);
    assert_eq!(Status::Berhasil.warna(), 0x57F287);
    assert_eq!(Status::Peringatan.warna(), 0xFEE75C);
    assert_eq!(Status::Gagal.warna(), 0xED4245);
    assert_eq!(Kartu::baru(Status::Gagal, "j", "i").warna(), 0xED4245);
    let gerbang = GerbangTiruan::baru();
    let hasil = botsmith_dasar::jalankan(&gerbang, "umum", "ping").unwrap();
    match hasil {
        botsmith_dasar::Hasil::Terkirim { kartu, .. } => assert_eq!(kartu.warna(), 0x57F287),
        _ => panic!("ping harus terkirim"),
    }
}

#[test]
fn galat_tidak_membocorkan_rahasia() {
    let token = "MTIzNDU2Nzg5MDEyMzQ1Njc4.OiJklM.abcdefghijklmnopqrstuvwx12";
    let detail = format!("DISCORD_TOKEN={token} password=hunter2 Bearer rahasia123 token: {token}");
    let bersih = botsmith_inti::kode_error::redaksi(&detail);
    assert!(!bersih.contains("MTIzNDU2Nzg5MDEyMzQ1Njc4"));
    assert!(!bersih.contains("hunter2"));
    assert!(!bersih.contains("rahasia123"));
    assert!(bersih.contains("[REDACTED]"));

    let galat = KodeError::dari_detail("uji-redaksi", "E-0001", "Gagal思", &detail);
    assert_eq!(galat.judul(), "Kode: E-0001");
    assert!(galat.pesan().chars().count() <= PESAN_MAKS);
    assert_eq!(
        KodeError::baru("E-1234567890123", "x")
            .kode()
            .chars()
            .count(),
        KODE_ERROR_MAKS
    );
    let kartu = galat.ke_kartu();
    let teks = format!("{:?}", kartu);
    assert!(!teks.contains(token));
    assert!(!teks.contains("hunter2"));
    assert_eq!(kartu.warna(), 0xED4245);
}

#[test]
fn redaksi_menutup_nilai_berkurung_dan_kunci_tambahan() {
    let detail = concat!(
        "DISCORD_TOKEN=\"abcdefghijklmnopqrstuv.MnOpQr.abcd1234efgh5678ijkl9012\" ",
        "api-key: 'rahasia satu dua' client_secret=\"nilai tiga empat\" ",
        "Authorization: Bearer rahasiaBtoken ",
        "teks biasa: aman saja"
    );
    let bersih = botsmith_inti::kode_error::redaksi(detail);
    assert!(!bersih.contains("abcdefghijklmnopqrstuv"));
    assert!(!bersih.contains("rahasia satu dua"));
    assert!(!bersih.contains("nilai tiga empat"));
    assert!(!bersih.contains("rahasiaBtoken"));
    assert!(!bersih.contains("Bearer"));
    assert!(bersih.contains("teks biasa: aman saja"));
    assert!(bersih.matches("[REDACTED]").count() >= 4);

    let berbaris = botsmith_inti::kode_error::redaksi("Authorization: Bearer\nfoo");
    assert!(berbaris.contains("foo"));
    assert!(!berbaris.contains("Bearer"));
    let biasa = botsmith_inti::kode_error::redaksi("Bot's ordinary text");
    assert_eq!(biasa, "Bot's ordinary text");
    let bot_token = botsmith_inti::kode_error::redaksi("Bot abc123");
    assert!(!bot_token.contains("abc123"));
    assert!(bot_token.contains("[REDACTED]"));
    let bearer_token = botsmith_inti::kode_error::redaksi("Bearer rahasia123");
    assert!(!bearer_token.contains("rahasia123"));
    assert!(bearer_token.contains("[REDACTED]"));
    assert!(botsmith_inti::kode_error::redaksi("Bearer \"nilai spasi\"").contains("[REDACTED]"));
    assert!(botsmith_inti::kode_error::redaksi("token='nilai rahasia'").contains("[REDACTED]"));
}

#[test]
fn log_lokal_berisi_detail_yang_sudah_diredaksi() {
    let token = "abcdefghijklmnopqrstuv.MnOpQr.abcd1234efgh5678ijkl9012";
    let detail = format!("DISCORD_TOKEN={token} password=sangatrahasia");
    let path = botsmith_inti::kode_error::catat_detail("uji-log", &detail).unwrap();
    assert!(path.to_string_lossy().contains("BotSmith"));
    assert!(path.to_string_lossy().contains("uji-log.log"));
    let isi = std::fs::read_to_string(path).unwrap();
    assert!(!isi.contains(token));
    assert!(!isi.contains("sangatrahasia"));
    assert!(isi.contains("[REDACTED]"));
}

#[test]
fn log_lokal_meratakan_baris_dan_membatasi_panjang() {
    let detail = format!(
        "password=rahasia-akhir\n{}",
        "kata ".repeat(LOG_DETAIL_MAKS)
    );
    let unik = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let nama = format!("uji-log-v03-{}-{unik}", std::process::id());
    let path = botsmith_inti::kode_error::catat_detail(&nama, &detail).unwrap();
    let isi = std::fs::read_to_string(path).unwrap();
    assert_eq!(isi.lines().count(), 1);
    assert!(isi.chars().count() <= LOG_DETAIL_MAKS);
    assert!(isi.contains("..."));
    assert!(isi.contains("[REDACTED]"));
}

#[test]
fn balok_dasar_memakai_gerbang_tanpa_tipe_serenity() {
    let gerbang = GerbangTiruan::baru();
    let ping = botsmith_dasar::jalankan(&gerbang, "umum", " ping ").unwrap();
    assert!(matches!(ping, botsmith_dasar::Hasil::Terkirim { .. }));
    let bantuan = botsmith_dasar::jalankan(&gerbang, "umum", "!bantuan").unwrap();
    match bantuan {
        botsmith_dasar::Hasil::Terkirim { kartu, .. } => {
            assert_eq!(kartu.kolom.len(), 2);
            assert_eq!(kartu.kolom[0].nama, "ping");
        }
        _ => panic!("bantuan harus terkirim"),
    }
    assert!(matches!(
        botsmith_dasar::jalankan(&gerbang, "umum", "musik").unwrap(),
        botsmith_dasar::Hasil::TidakDikenal
    ));
    assert_eq!(gerbang.jumlah(), 2);
    assert_eq!(
        gerbang.panggilan()[0],
        botsmith_uji::Panggilan::Kirim {
            kanal: "umum".into(),
            kartu: botsmith_dasar::kartu_ping(),
        }
    );

    gerbang.hapus_pesan("umum", "tiruan-1").unwrap();
    assert_eq!(
        gerbang.panggilan()[2],
        botsmith_uji::Panggilan::Hapus {
            kanal: "umum".into(),
            id_pesan: "tiruan-1".into(),
        }
    );

    gerbang.atur_gagal(Some(botsmith_inti::GalatGerbang::baru(
        "E-0002",
        "gagal kirim",
    )));
    assert!(botsmith_dasar::jalankan(&gerbang, "umum", "ping").is_err());
    assert_eq!(gerbang.jumlah(), 3);
}

#[test]
fn batas_tombol_diterapkan() {
    let banyak = (0..TOMBOL_MAKS + 1).fold(kartu_valid(), |k, i| {
        k.tambah_tombol(Tombol::baru(i.to_string(), "Tombol", GayaTombol::Primer))
    });
    assert_eq!(banyak.clone().rapikan().tombol.len(), TOMBOL_MAKS);
    assert_eq!(banyak.validasi().unwrap_err().bidang, "jumlah tombol");

    let panjang = kartu_valid().tambah_tombol(Tombol::baru(
        "id",
        ulang('x', LABEL_TOMBOL_MAKS + 1),
        GayaTombol::Primer,
    ));
    assert_eq!(
        panjang.clone().rapikan().tombol[0].label.chars().count(),
        LABEL_TOMBOL_MAKS
    );
    assert!(panjang.rapikan().tombol[0].label.ends_with("..."));

    let id_panjang = kartu_valid().tambah_tombol(Tombol::baru(
        ulang('i', ID_TOMBOL_MAKS + 1),
        "Tombol",
        GayaTombol::Primer,
    ));
    assert_eq!(
        id_panjang.rapikan().validasi().unwrap_err().bidang,
        "id tombol"
    );
    assert_eq!(
        kartu_valid()
            .tambah_tombol(Tombol::baru("", "Tombol", GayaTombol::Primer))
            .validasi()
            .unwrap_err()
            .bidang,
        "id tombol"
    );
    assert_eq!(
        kartu_valid()
            .tambah_tombol(Tombol::baru("id", "", GayaTombol::Primer))
            .validasi()
            .unwrap_err()
            .bidang,
        "label tombol"
    );

    let nonaktif = kartu_valid()
        .tambah_tombol(Tombol::baru("id", "Tombol", GayaTombol::Bahaya).nonaktifkan())
        .rapikan();
    assert!(nonaktif.tombol[0].nonaktif);
}

#[test]
fn kartu_dengan_kolom_helper() {
    // helper `kolom` dipakai balok tanpa perlu tipe serenity.
    let k = kolom("nama", "nilai");
    assert_eq!((k.nama.as_str(), k.nilai.as_str()), ("nama", "nilai"));
}
