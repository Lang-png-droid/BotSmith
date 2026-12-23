//! Balok yang tidak aktif tidak boleh masuk binary bot contoh.

use std::path::PathBuf;

use botsmith_dasar::BALOK_AKTIF;
use botsmith_jaga_grup::BALOK_AKTIF as BALOK_JAGA_GRUP;
use botsmith_uji::GerbangTiruan;

fn akar() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn balok_aktif_terdaftar() {
    assert_eq!(BALOK_AKTIF, ["dasar"]);
    assert_eq!(BALOK_JAGA_GRUP, ["jaga-grup"]);
    let gerbang = GerbangTiruan::baru();
    assert!(
        botsmith_dasar::jalankan(&gerbang, "umum", "jaga-grup").unwrap()
            == botsmith_dasar::Hasil::TidakDikenal
    );
    assert!(
        botsmith_dasar::jalankan(&gerbang, "umum", "musik").unwrap()
            == botsmith_dasar::Hasil::TidakDikenal
    );
    let simpanan = botsmith_jaga_grup::Simpanan::dalam_memori("uji-fitur").unwrap();
    let konteks = botsmith_jaga_grup::KonteksPesan {
        guild: String::new(),
        kanal: "umum".into(),
        pengirim: "p".into(),
        balasan: None,
        pemilik_aksi: true,
    };
    assert!(
        botsmith_jaga_grup::jalankan(&gerbang, &simpanan, "ping", &konteks).unwrap()
            == botsmith_jaga_grup::Hasil::TidakDikenal
    );
    assert_eq!(gerbang.jumlah(), 0);
}

#[test]
fn manifest_tidak_memasukkan_balok_tidak_aktif() {
    let root = akar();
    let workspace = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let bot = std::fs::read_to_string(root.join("bot-saya/bot-pertama/Cargo.toml")).unwrap();

    assert!(workspace.contains("resolver = \"2\""));
    for anggota in [
        "mesin-rust/inti",
        "mesin-rust/balok-dasar",
        "mesin-rust/discord-tiruan",
        "mesin-rust/balok-jaga-grup",
        "mcp",
        "bot-saya/bot-pertama",
        "bot-saya/bot-jaga-grup",
    ] {
        assert!(
            workspace.contains(anggota),
            "anggota workspace hilang: {anggota}"
        );
    }
    for terlarang in ["balok-musik", "songbird"] {
        assert!(
            !workspace.contains(terlarang),
            "ada balok tidak aktif: {terlarang}"
        );
        assert!(
            !bot.contains(terlarang),
            "ada balok tidak aktif: {terlarang}"
        );
    }
    assert!(bot.contains("default = []"));
    assert!(bot.contains("dasar = [\"dep:botsmith-dasar\"]"));
    assert!(bot.contains("optional = true"));

    let bot_baru = std::fs::read_to_string(root.join("bot-saya/bot-jaga-grup/Cargo.toml")).unwrap();
    assert!(workspace.contains("mesin-rust/balok-jaga-grup"));
    assert!(bot_baru.contains("default = []"));
    assert!(bot_baru.contains("dasar = [\"dep:botsmith-dasar\"]"));
    assert!(bot_baru.contains("jaga-grup = [\"dep:botsmith-jaga-grup\"]"));
    assert_eq!(bot_baru.matches("optional = true").count(), 2);
}
