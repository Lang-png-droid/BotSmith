//! Uji pemuatan konfigurasi staf Jaga Grup.

use std::path::PathBuf;

use botsmith_jaga_grup::konfigurasi::{muat, parse, KODE_KONFIGURASI, PESAN_KONFIGURASI};

struct Berkas(PathBuf);

impl Drop for Berkas {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn tulis(isi: &str) -> Berkas {
    let unik = format!(
        "botsmith-uji-konfigurasi-{}-{}.toml",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let path = std::env::temp_dir().join(unik);
    std::fs::write(&path, isi).unwrap();
    Berkas(path)
}

fn path_tidak_ada() -> PathBuf {
    let unik = format!(
        "botsmith-uji-konfigurasi-hilang-{}-{}.toml",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    std::env::temp_dir().join(unik)
}

#[test]
fn satu_staf() {
    let k = parse("[[staff]]\nid = \"123456789012345678\"\n").unwrap();
    assert_eq!(k.staf, vec![123456789012345678]);
    assert!(k.adalah_staf(&[123456789012345678]));
    assert!(!k.adalah_staf(&[1, 2]));
    assert!(!k.adalah_staf(&[]));
}

#[test]
fn banyak_staf_dengan_komentar_dan_baris_kosong() {
    let teks = r#"
# konfigurasi staf
[[staff]]
id = "111" # staf pertama

[[staff]]
# komentar di dalam blok
id = "222"

[[staff]]
id = "333"
"#;
    let k = parse(teks).unwrap();
    assert_eq!(k.staf, vec![111, 222, 333]);
    assert!(k.adalah_staf(&[999, 222]));
    assert!(!k.adalah_staf(&[444]));
}

#[test]
fn berkas_hilang_gagal_e0007() {
    let galat = muat(&path_tidak_ada(), "uji-konfigurasi").unwrap_err();
    assert_eq!(galat.0.kode(), KODE_KONFIGURASI);
    assert!(galat.0.pesan().chars().count() <= 80);
    assert!(galat.0.pesan().contains(PESAN_KONFIGURASI));
}

#[test]
fn semua_galat_parse_lewat_muat_membawa_e0007() {
    let kasus = [
        ("", "berkas kosong"),
        ("# hanya komentar\n\n", "hanya komentar"),
        ("[[staff]]\n", "blok tanpa id"),
        ("[[staff]]\nid = \"abc\"\n", "id non-numerik"),
        ("[[staff]]\nid = \"0\"\n", "id nol"),
        (
            "[[staff]]\nid = \"111\"\n[[staff]]\nid = \"111\"\n",
            "id duplikat",
        ),
        ("[[staff]]\nid = \"111\"\nid = \"222\"\n", "id ganda"),
        (
            "[[staff]]\nid = \"111\"\nwarna = \"merah\"\n",
            "kunci asing",
        ),
        ("[staff]\nid = \"111\"\n", "header salah"),
        ("id = \"111\"\n", "kunci di luar blok"),
        ("[[staff]]\nid = 111\n", "nilai tanpa kutip"),
    ];
    for (teks, nama) in kasus {
        assert!(parse(teks).is_err(), "parse harus menolak: {nama}");
        let berkas = tulis(teks);
        let galat = muat(&berkas.0, "uji-konfigurasi").unwrap_err();
        assert_eq!(galat.0.kode(), KODE_KONFIGURASI, "kode untuk {nama}");
        assert!(
            galat.0.pesan().chars().count() <= 80,
            "pesan terlalu panjang untuk {nama}"
        );
        assert_eq!(galat.0.pesan(), PESAN_KONFIGURASI, "pesan untuk {nama}");
    }
}

#[test]
fn galat_parse_menyebut_nomor_baris() {
    let detail = parse("[[staff]]\nid = \"111\"\nid = \"222\"\n").unwrap_err();
    assert!(detail.contains("Baris 3"), "detail: {detail}");
    let detail = parse("[[staff]]\nid = \"abc\"\n").unwrap_err();
    assert!(detail.contains("Baris 2"), "detail: {detail}");
    let detail = parse("[[staff]]\nfoo = \"x\"\n").unwrap_err();
    assert!(detail.contains("Baris 2"), "detail: {detail}");
    let detail = parse("[[staff]]\nid = \"111\"\n[[staff]]\nid = \"111\"\n").unwrap_err();
    assert!(detail.contains("Baris 4"), "detail: {detail}");
    let detail = parse("[salah]\n").unwrap_err();
    assert!(detail.contains("Baris 1"), "detail: {detail}");
}

#[test]
fn muat_berhasil() {
    let berkas = tulis("[[staff]]\nid = \"42\"\n");
    let k = muat(&berkas.0, "uji-konfigurasi").unwrap();
    assert_eq!(k.staf, vec![42]);
}
