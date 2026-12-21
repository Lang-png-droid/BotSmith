//! Balok yang tidak aktif tidak boleh masuk binary bot contoh.

use std::path::PathBuf;

use botsmith_dasar::BALOK_AKTIF;
use botsmith_uji::GerbangTiruan;

fn akar() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn hanya_balok_dasar_yang_terdaftar() {
    assert_eq!(BALOK_AKTIF, ["dasar"]);
    let gerbang = GerbangTiruan::baru();
    assert!(botsmith_dasar::jalankan(&gerbang, "umum", "jaga-grup").unwrap()
        == botsmith_dasar::Hasil::TidakDikenal);
    assert!(botsmith_dasar::jalankan(&gerbang, "umum", "musik").unwrap()
        == botsmith_dasar::Hasil::TidakDikenal);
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
        "mcp",
        "bot-saya/bot-pertama",
    ] {
        assert!(workspace.contains(anggota), "anggota workspace hilang: {anggota}");
    }
    for terlarang in ["balok-jaga-grup", "balok-musik", "songbird", "rusqlite"] {
        assert!(!workspace.contains(terlarang), "ada balok tidak aktif: {terlarang}");
        assert!(!bot.contains(terlarang), "ada balok tidak aktif: {terlarang}");
    }
    assert!(bot.contains("default = []"));
    assert!(bot.contains("dasar = [\"dep:botsmith-dasar\"]"));
    assert!(bot.contains("optional = true"));
}
