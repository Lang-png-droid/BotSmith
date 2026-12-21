//! Kesalahan yang aman dipajang: detail mentah hanya masuk log lokal yang diredaksi.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

use crate::kartu::{potong, KODE_ERROR_MAKS};

pub const PESAN_MAKS: usize = 80;
pub const LOG_DETAIL_MAKS: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KodeError {
    kode: String,
    pesan: String,
}

impl KodeError {
    /// Kode dipangkas ke `KODE_ERROR_MAKS` karakter, pesan ke 80 karakter.
    pub fn baru(kode: impl AsRef<str>, pesan: impl AsRef<str>) -> Self {
        Self {
            kode: potong(kode.as_ref(), KODE_ERROR_MAKS),
            pesan: potong(pesan.as_ref(), PESAN_MAKS),
        }
    }

    /// Buat kesalahan, tulis detail yang sudah diredaksi ke log lokal bot.
    /// Detail tidak pernah disimpan di `KodeError` dan dengan demikian tidak masuk embed/balasan MCP.
    pub fn dari_detail(
        bot: &str,
        kode: impl AsRef<str>,
        pesan: impl AsRef<str>,
        detail: impl AsRef<str>,
    ) -> Self {
        let _ = catat_detail(bot, detail.as_ref());
        Self::baru(kode, pesan)
    }

    pub fn kode(&self) -> &str {
        &self.kode
    }

    pub fn pesan(&self) -> &str {
        &self.pesan
    }

    pub fn judul(&self) -> String {
        format!("Kode: {}", self.kode)
    }

    pub fn ke_kartu(self) -> crate::kartu::Kartu {
        crate::kartu::Kartu::baru(crate::kartu::Status::Gagal, self.judul(), self.pesan)
    }
}

impl std::fmt::Display for KodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Kode: {} — {}", self.kode, self.pesan)
    }
}

impl std::error::Error for KodeError {}

/// Path log lokal: `%LOCALAPPDATA%/BotSmith/logs/<bot>.log`.
pub fn lokasi_log(bot: &str) -> PathBuf {
    let mut dasar = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| env::temp_dir().join("BotSmith-tanpa-LOCALAPPDATA"));
    dasar.push("BotSmith");
    dasar.push("logs");
    let aman: String = bot
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(64)
        .collect();
    dasar.push(format!(
        "{}.log",
        if aman.is_empty() { "bot" } else { &aman }
    ));
    dasar
}

/// Tulis detail yang sudah diredaksi ke log bot; mengembalikan path log.
pub fn catat_detail(bot: &str, detail: &str) -> io::Result<PathBuf> {
    let path = lokasi_log(bot);
    if let Some(induk) = path.parent() {
        fs::create_dir_all(induk)?;
    }
    let aman = redaksi(detail).replace('\r', " ").replace('\n', " ");
    // Reserve one character for the line ending in the file.
    let aman = potong(&aman, LOG_DETAIL_MAKS - 1);
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    writeln!(file, "{aman}")?;
    Ok(path)
}

fn tampak_seperti_token(t: &str) -> bool {
    let panjang = t.chars().count();
    let titik = t.chars().filter(|&c| c == '.').count();
    (titik >= 2 && panjang >= 30) || panjang >= 40
}

fn kunci_rahasia(k: &str) -> bool {
    let k = k.to_ascii_lowercase().replace('-', "_");
    [
        "token",
        "password",
        "passwd",
        "pwd",
        "secret",
        "credential",
        "apikey",
        "api_key",
        "authorization",
        "private_key",
    ]
    .iter()
    .any(|kata| k.contains(kata))
}

struct HasilNilai {
    sesudah: usize,
    lanjut_rahasia: bool,
}

fn tulis_nilai_rahasia(
    akhir: &mut String,
    karakter: &[char],
    mut j: usize,
    sembunyi: bool,
) -> HasilNilai {
    if j < karakter.len() && (karakter[j] == '"' || karakter[j] == '\'') {
        let penutup = karakter[j];
        akhir.push(penutup);
        j += 1;
        let awal = j;
        while j < karakter.len() && karakter[j] != penutup {
            j += 1;
        }
        let nilai: String = karakter[awal..j].iter().collect();
        if sembunyi && !nilai.is_empty() && nilai != "[REDACTED]" {
            akhir.push_str("[REDACTED]");
        } else {
            akhir.push_str(&nilai);
        }
        if j < karakter.len() {
            akhir.push(penutup);
            j += 1;
        }
        return HasilNilai {
            sesudah: j,
            lanjut_rahasia: false,
        };
    }
    let awal = j;
    while j < karakter.len() && !karakter[j].is_whitespace() && karakter[j] != ',' {
        j += 1;
    }
    let nilai: String = karakter[awal..j].iter().collect();
    if nilai.eq_ignore_ascii_case("bearer") && sembunyi {
        akhir.push_str("[REDACTED]");
        return HasilNilai {
            sesudah: j,
            lanjut_rahasia: true,
        };
    }
    if sembunyi && !nilai.is_empty() && nilai != "[REDACTED]" {
        akhir.push_str("[REDACTED]");
    } else {
        akhir.push_str(&nilai);
    }
    HasilNilai {
        sesudah: j,
        lanjut_rahasia: false,
    }
}

/// Redaksi dua lapis: token panjang/bentuk Discord, lalu nilai kunci sensitif.
pub fn redaksi(detail: &str) -> String {
    let mentah: Vec<char> = detail.chars().collect();
    let mut pertama = String::with_capacity(detail.len());
    let mut i = 0;
    while i < mentah.len() {
        let c = mentah[i];
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' {
            let awal = i;
            while i < mentah.len()
                && (mentah[i].is_ascii_alphanumeric()
                    || mentah[i] == '_'
                    || mentah[i] == '-'
                    || mentah[i] == '.')
            {
                i += 1;
            }
            let kata: String = mentah[awal..i].iter().collect();
            if tampak_seperti_token(&kata) {
                pertama.push_str("[REDACTED]");
            } else {
                pertama.push_str(&kata);
            }
        } else {
            pertama.push(c);
            i += 1;
        }
    }

    let karakter: Vec<char> = pertama.chars().collect();
    let mut akhir = String::with_capacity(pertama.len());
    let mut i = 0;
    let mut rahasia = false;
    while i < karakter.len() {
        let c = karakter[i];
        if c == '\n' || c == '\r' {
            akhir.push(c);
            i += 1;
            rahasia = false;
            continue;
        }
        if c == '"' || c == '\'' {
            if rahasia {
                let hasil = tulis_nilai_rahasia(&mut akhir, &karakter, i, true);
                i = hasil.sesudah;
                rahasia = hasil.lanjut_rahasia;
            } else {
                akhir.push(c);
                i += 1;
            }
            continue;
        }
        if rahasia && (c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.') {
            let hasil = tulis_nilai_rahasia(&mut akhir, &karakter, i, true);
            i = hasil.sesudah;
            rahasia = hasil.lanjut_rahasia;
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let awal = i;
            while i < karakter.len()
                && (karakter[i].is_ascii_alphanumeric() || karakter[i] == '_' || karakter[i] == '-')
            {
                i += 1;
            }
            let kunci: String = karakter[awal..i].iter().collect();
            akhir.push_str(&kunci);
            let sensitif = kunci_rahasia(&kunci)
                || kunci.eq_ignore_ascii_case("bearer")
                || kunci.eq_ignore_ascii_case("bot");
            let mut j = i;
            while j < karakter.len() && karakter[j] == ' ' {
                j += 1;
            }
            if j < karakter.len() && (karakter[j] == '=' || karakter[j] == ':') {
                for ruang in &karakter[i..j] {
                    akhir.push(*ruang);
                }
                akhir.push(karakter[j]);
                j += 1;
                let awal_ruang = j;
                while j < karakter.len() && karakter[j] == ' ' {
                    j += 1;
                }
                for ruang in &karakter[awal_ruang..j] {
                    akhir.push(*ruang);
                }
                let hasil = tulis_nilai_rahasia(&mut akhir, &karakter, j, sensitif || rahasia);
                i = hasil.sesudah;
                rahasia = hasil.lanjut_rahasia;
                continue;
            }
            for ruang in &karakter[i..j] {
                akhir.push(*ruang);
            }
            if (sensitif && j > i) || rahasia {
                let hasil = tulis_nilai_rahasia(&mut akhir, &karakter, j, true);
                i = hasil.sesudah;
                rahasia = hasil.lanjut_rahasia;
            } else {
                i = j;
                rahasia = false;
            }
            continue;
        }
        akhir.push(c);
        i += 1;
    }
    akhir
}
