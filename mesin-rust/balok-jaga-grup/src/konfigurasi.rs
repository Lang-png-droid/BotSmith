//! Pemuatan konfigurasi staf Jaga Grup dari `config.toml`.

use std::fs;
use std::path::Path;

use botsmith_inti::{GalatGerbang, KodeError};

pub const KODE_KONFIGURASI: &str = "E-0007";
pub const PESAN_KONFIGURASI: &str = "Konfigurasi staff tidak valid";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Konfigurasi {
    pub staf: Vec<u64>,
}

impl Konfigurasi {
    pub fn adalah_staf(&self, peran: &[u64]) -> bool {
        peran.iter().any(|id| self.staf.contains(id))
    }
}

/// Muat konfigurasi dari berkas; galat IO atau parse memakai kode `E-0007`.
pub fn muat(path: &Path, bot: &str) -> Result<Konfigurasi, GalatGerbang> {
    let teks = fs::read_to_string(path).map_err(|e| {
        galat(
            bot,
            format!(
                "Berkas konfigurasi {} tidak dapat dibaca: {e}",
                path.display()
            ),
        )
    })?;
    parse(&teks).map_err(|detail| galat(bot, detail))
}

fn galat(bot: &str, detail: String) -> GalatGerbang {
    GalatGerbang(KodeError::dari_detail(
        bot,
        KODE_KONFIGURASI,
        PESAN_KONFIGURASI,
        detail,
    ))
}

/// Buang komentar `#` di luar tanda kutip.
fn buang_komentar(baris: &str) -> &str {
    let mut dalam_kutip = false;
    for (i, c) in baris.char_indices() {
        match c {
            '"' => dalam_kutip = !dalam_kutip,
            '#' if !dalam_kutip => return &baris[..i],
            _ => {}
        }
    }
    baris
}

fn tutup_blok(
    staf: &mut Vec<u64>,
    id_blok: Option<(u64, usize)>,
    baris_header: usize,
) -> Result<(), String> {
    let (id, baris_id) =
        id_blok.ok_or_else(|| format!("Baris {baris_header}: blok [[staff]] tidak memiliki id"))?;
    if staf.contains(&id) {
        return Err(format!("Baris {baris_id}: ID staff duplikat ({id})"));
    }
    staf.push(id);
    Ok(())
}

pub fn parse(teks: &str) -> Result<Konfigurasi, String> {
    let mut staf: Vec<u64> = Vec::new();
    let mut di_blok = false;
    let mut baris_header = 0usize;
    let mut id_blok: Option<(u64, usize)> = None;

    for (indeks, baris_mentah) in teks.lines().enumerate() {
        let nomor = indeks + 1;
        let baris = buang_komentar(baris_mentah).trim();
        if baris.is_empty() {
            continue;
        }

        if baris == "[[staff]]" {
            if di_blok {
                tutup_blok(&mut staf, id_blok, baris_header)?;
            }
            di_blok = true;
            baris_header = nomor;
            id_blok = None;
            continue;
        }

        if baris.starts_with('[') {
            return Err(format!("Baris {nomor}: header tidak dikenal"));
        }

        if !di_blok {
            return Err(format!("Baris {nomor}: kunci di luar blok [[staff]]"));
        }

        let Some((kunci, nilai)) = baris.split_once('=') else {
            return Err(format!("Baris {nomor}: sintaks tidak dikenal"));
        };
        let kunci = kunci.trim();
        let nilai = nilai.trim();
        if kunci != "id" {
            return Err(format!("Baris {nomor}: kunci tidak dikenal: {kunci}"));
        }
        if id_blok.is_some() {
            return Err(format!("Baris {nomor}: id duplikat dalam satu blok"));
        }
        let isi = nilai
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .ok_or_else(|| format!("Baris {nomor}: id harus berupa string berkutip"))?;
        if isi.is_empty() || !isi.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("Baris {nomor}: ID staff harus angka"));
        }
        let id = isi
            .parse::<u64>()
            .map_err(|_| format!("Baris {nomor}: ID staff tidak valid"))?;
        if id == 0 {
            return Err(format!("Baris {nomor}: ID staff tidak boleh 0"));
        }
        id_blok = Some((id, nomor));
    }

    if di_blok {
        tutup_blok(&mut staf, id_blok, baris_header)?;
    }

    if staf.is_empty() {
        return Err("Baris 1: tidak ada staf yang dikonfigurasi".to_owned());
    }

    Ok(Konfigurasi { staf })
}
