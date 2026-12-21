//! Satu server MCP stdio untuk BotSmith v0.4: rakit, satpam, uji, jaga_env.

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router, ServerHandler};
use rmcp::{tool_handler, ServiceExt};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const POLA_GITIGNORE: [&str; 8] = [
    concat!(".", "env"),
    concat!(".", "env", ".*"),
    concat!("!", ".", "env", ".example"),
    "target/",
    "target-bersama/",
    "bot-saya/**/target/",
    "logs/",
    "bot-saya/**/data.sqlite*",
];

const PENANDA_SIAP: &str = concat!("BOTSMITH", "_SIAP");
const PENANDA_UJI: &str = concat!("BOTSMITH", "_UJI_OK");
const BATAS_TUNGGU_ASLI: Duration = Duration::from_secs(60);

const IZIN_SELALU_TERLARANG: [&str; 8] = [
    "ADMINISTRATOR",
    "MANAGE_GUILD",
    "MANAGE_ROLES",
    "MENTION_EVERYONE",
    "Administrator",
    "ManageGuild",
    "ManageRoles",
    "MentionEveryone",
];

const IZIN_JAGA_GRUP: [&str; 6] = [
    "KICK_MEMBERS",
    "BAN_MEMBERS",
    "MANAGE_MESSAGES",
    "KickMembers",
    "BanMembers",
    "ManageMessages",
];

const TAHAP: [&str; 5] = [
    "draf",
    "disetujui",
    "satpam_lulus",
    "tiruan_lulus",
    "asli_diizinkan",
];

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ArgBot {
    bot: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ArgRakit {
    bot: String,
    balok: Vec<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ArgUji {
    bot: String,
    mode: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct HasilRakit {
    status: String,
    exe_path: String,
    size_bytes: u64,
    sha256: String,
    alasan: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct HasilSatpam {
    status: String,
    kode_temuan: Vec<String>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct HasilUji {
    status: String,
    mode: String,
    ringkasan: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct HasilJagaEnv {
    ada_env: bool,
    ada_example: bool,
    kunci: Vec<String>,
    ukuran_env: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StatusBot {
    tahap: String,
    hash_plan: String,
}

#[derive(Debug, Clone)]
struct ServerBotSmith;

fn akar() -> PathBuf {
    let mut here = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    loop {
        if here.join("Cargo.toml").is_file() && here.join("bot-saya").is_dir() {
            return here;
        }
        if !here.pop() {
            return std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        }
    }
}

fn nama_bot_valid(nama: &str) -> bool {
    !nama.is_empty()
        && nama.len() <= 64
        && nama
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

fn folder_bot(bot: &str) -> Result<PathBuf, String> {
    if !nama_bot_valid(bot) {
        return Err("E-NAMA-BOT".into());
    }
    Ok(akar().join("bot-saya").join(bot))
}

fn sha256(isi: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(isi);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn baca_plan(folder: &Path) -> Option<String> {
    fs::read_to_string(folder.join("PLAN.md")).ok()
}

fn nilai_front_matter(plan: &str, kunci: &str) -> Option<String> {
    let mut dalam = false;
    for baris in plan.lines() {
        let baris = baris.trim();
        if baris == "---" {
            if dalam {
                break;
            }
            dalam = true;
            continue;
        }
        if dalam {
            if let Some((k, v)) = baris.split_once(':') {
                if k.trim() == kunci {
                    return Some(v.trim().trim_matches(['"', '\'']).trim().to_owned());
                }
            }
        }
    }
    None
}

fn plan_disetujui(plan: &str) -> bool {
    nilai_front_matter(plan, "status").as_deref() == Some("disetujui")
        && nilai_front_matter(plan, "approved_by").is_some_and(|v| !v.is_empty())
}

fn hash_plan(folder: &Path) -> String {
    baca_plan(folder).map_or_else(String::new, |p| sha256(p.as_bytes()))
}

fn path_status(folder: &Path) -> PathBuf {
    folder.join(".botsmith-status.json")
}

/// Status lama dibatalkan bila PLAN.md berubah.
fn muat_status(folder: &Path) -> StatusBot {
    let hash = hash_plan(folder);
    let disetujui = baca_plan(folder).is_some_and(|p| plan_disetujui(&p));
    let tersimpan: Option<StatusBot> = fs::read_to_string(path_status(folder))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let mut status = match tersimpan {
        Some(s) if s.hash_plan == hash && !hash.is_empty() && TAHAP.contains(&s.tahap.as_str()) => {
            s
        }
        _ => StatusBot {
            tahap: if disetujui { "disetujui" } else { "draf" }.into(),
            hash_plan: hash,
        },
    };
    if !disetujui && status.tahap != "draf" {
        status.tahap = "draf".into();
    }
    simpan_status(folder, &status);
    status
}

fn simpan_status(folder: &Path, status: &StatusBot) {
    if let Ok(json) = serde_json::to_string_pretty(status) {
        let _ = fs::write(path_status(folder), json);
    }
}

fn indeks(tahap: &str) -> usize {
    TAHAP.iter().position(|t| *t == tahap).unwrap_or(0)
}

fn naikkan(folder: &Path, status: &mut StatusBot, tahap: &str) {
    if indeks(tahap) > indeks(&status.tahap) {
        status.tahap = tahap.into();
        simpan_status(folder, status);
    }
}

fn nama_paket(folder: &Path, bot: &str) -> String {
    fs::read_to_string(folder.join("Cargo.toml"))
        .ok()
        .and_then(|toml| {
            let mut bagian = false;
            for baris in toml.lines() {
                let baris = baris.trim();
                if baris == "[package]" {
                    bagian = true;
                } else if baris.starts_with('[') {
                    bagian = false;
                } else if bagian {
                    if let Some((k, v)) = baris.split_once('=') {
                        if k.trim() == "name" {
                            return Some(v.trim().trim_matches('"').to_owned());
                        }
                    }
                }
            }
            None
        })
        .unwrap_or_else(|| bot.to_owned())
}

fn jalankan_cargo(args: &[&str]) -> std::io::Result<std::process::Output> {
    Command::new("cargo")
        .args(args)
        .current_dir(akar())
        .output()
}

fn proses_berjalan(paket: &str) -> bool {
    if !cfg!(windows) {
        return false;
    }
    let gambar = format!("{paket}.exe");
    let filter = format!("IMAGENAME eq {gambar}");
    Command::new("tasklist")
        .args(["/FI", &filter, "/NH"])
        .output()
        .is_ok_and(|output| {
            String::from_utf8_lossy(&output.stdout)
                .to_ascii_lowercase()
                .contains(&gambar.to_ascii_lowercase())
        })
}

fn kode_gagal_build(stderr: &str) -> &'static str {
    let teks = stderr.to_ascii_lowercase();
    if teks.contains("failed to remove file")
        || teks.contains("access is denied")
        || teks.contains("os error 5")
    {
        "E-EXE-TERKUNCI"
    } else {
        "E-BUILD-GAGAL"
    }
}

fn kode_audit_gagal(teks: &str) -> &'static str {
    let teks = teks.to_ascii_lowercase();
    if teks.contains("no such command") {
        "E-AUDIT-TOOL"
    } else if teks.contains("failed to fetch")
        || teks.contains("failed to update")
        || teks.contains("could not resolve")
        || teks.contains("timed out")
        || teks.contains("network failure")
    {
        "E-AUDIT-NETWORK"
    } else {
        "E-AUDIT-GAGAL"
    }
}

fn jalankan_audit() -> Result<(), &'static str> {
    for percobaan in 0..2 {
        match jalankan_cargo(&["audit", "--deny", "warnings"]) {
            Ok(output) if output.status.success() => return Ok(()),
            Ok(output) => {
                let teks = format!(
                    "{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                let kode = kode_audit_gagal(&teks);
                if kode == "E-AUDIT-NETWORK" && percobaan == 0 {
                    continue;
                }
                return Err(kode);
            }
            Err(_) => return Err("E-AUDIT-TOOL"),
        }
    }
    Err("E-AUDIT-NETWORK")
}

fn hitung(baris: &str, label: &str) -> usize {
    let kata: Vec<&str> = baris.split_whitespace().collect();
    fn bersih(w: &str) -> &str {
        w.trim_matches(|c: char| !c.is_ascii_alphanumeric())
    }
    kata.iter()
        .position(|w| bersih(w) == label)
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| kata[i].parse().ok())
        .unwrap_or(0)
}

/// Jumlahkan semua suite `test result:` (termasuk doc-tests kosong, aman dijumlah).
fn ringkasan_test(output: &std::process::Output) -> String {
    ringkasan_dari_stdout(&String::from_utf8_lossy(&output.stdout))
}

fn ringkasan_dari_stdout(teks: &str) -> String {
    let (mut passed, mut failed, mut ignored, mut measured, mut ada) = (0, 0, 0, 0, false);
    for baris in teks.lines().map(str::trim) {
        if !baris.starts_with("test result:") {
            continue;
        }
        ada = true;
        passed += hitung(baris, "passed");
        failed += hitung(baris, "failed");
        ignored += hitung(baris, "ignored");
        measured += hitung(baris, "measured");
    }
    if !ada {
        return "cargo test selesai tanpa ringkasan".into();
    }
    format!(
        "test result: {}. {passed} passed; {failed} failed; {ignored} ignored; {measured} measured; 0 filtered out",
        if failed == 0 { "ok" } else { "FAILED" }
    )
}

fn kunci_env(folder: &Path) -> (Vec<String>, u64) {
    let path = folder.join(".env");
    let Some(isi) = fs::read_to_string(&path).ok() else {
        return (Vec::new(), 0);
    };
    let kunci: BTreeSet<String> = isi
        .lines()
        .filter_map(|l| l.trim().split_once('='))
        .map(|(k, _)| k.trim().trim_start_matches("export ").to_owned())
        .filter(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    (
        kunci.into_iter().collect(),
        fs::metadata(&path).map_or(0, |m| m.len()),
    )
}

fn terlalu_terbuka(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path)
            .map(|m| m.permissions().mode() & 0o077 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        // Windows: ACL tidak tersedia di std; atribut hanya menyimpan baca-saja.
        let _ = path;
        false
    }
}

fn pola_gitignore_hilang(isi: &str) -> Vec<String> {
    POLA_GITIGNORE
        .iter()
        .filter(|pola| !isi.lines().any(|l| l.trim() == **pola))
        .map(|pola| (*pola).to_owned())
        .collect()
}

fn env_ganda(folder: &Path) -> bool {
    let awalan = concat!(".", "env", ".");
    let contoh = concat!(".", "env", ".example");
    fs::read_dir(folder).is_ok_and(|it| {
        it.flatten().any(|e| {
            let nama = e.file_name();
            let nama = nama.to_string_lossy();
            nama.starts_with(awalan) && nama != contoh
        })
    })
}

/// Buang komentar baris/blok di luar string literal; `pagar_hash` untuk komentar TOML.
fn tanpa_komentar(teks: &str, pagar_hash: bool) -> String {
    let c: Vec<char> = teks.chars().collect();
    let mut out = String::with_capacity(teks.len());
    let mut i = 0;
    let mut dalam_teks = false;
    while i < c.len() {
        if dalam_teks {
            out.push(c[i]);
            if c[i] == '\\' && i + 1 < c.len() {
                out.push(c[i + 1]);
                i += 2;
                continue;
            }
            if c[i] == '"' {
                dalam_teks = false;
            }
            i += 1;
            continue;
        }
        match c[i] {
            '"' => {
                dalam_teks = true;
                out.push(c[i]);
                i += 1;
            }
            '/' if i + 1 < c.len() && c[i + 1] == '/' => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            '/' if i + 1 < c.len() && c[i + 1] == '*' => {
                i += 2;
                while i + 1 < c.len() && !(c[i] == '*' && c[i + 1] == '/') {
                    i += 1;
                }
                i = (i + 2).min(c.len());
            }
            '#' if pagar_hash => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            _ => {
                out.push(c[i]);
                i += 1;
            }
        }
    }
    out
}

/// Cocokkan identifier utuh (batas bukan alfanumerik/underscore), case-sensitive.
fn ada_token(teks: &str, token: &str) -> bool {
    let b = teks.as_bytes();
    let t = token.as_bytes();
    let batas = |x: u8| !(x.is_ascii_alphanumeric() || x == b'_');
    b.windows(t.len()).enumerate().any(|(i, w)| {
        w == t && (i == 0 || batas(b[i - 1])) && (i + t.len() == b.len() || batas(b[i + t.len()]))
    })
}

fn izin_terlarang_di_kode(teks: &str, pagar_hash: bool, jaga_grup: bool) -> bool {
    let bersih = tanpa_komentar(teks, pagar_hash);
    IZIN_SELALU_TERLARANG
        .iter()
        .any(|izin| ada_token(&bersih, izin))
        || (!jaga_grup && IZIN_JAGA_GRUP.iter().any(|izin| ada_token(&bersih, izin)))
}

fn izin_terlarang_di_teks(teks: &str, jaga_grup: bool) -> bool {
    izin_terlarang_di_kode(teks, false, jaga_grup)
}

fn izin_terlarang_di_folder(folder: &Path) -> bool {
    fn pindai_rs(dir: &Path, jaga_grup: bool) -> bool {
        let Ok(entri) = fs::read_dir(dir) else {
            return false;
        };
        for entri in entri.flatten() {
            let path = entri.path();
            if path.is_dir() {
                if pindai_rs(&path, jaga_grup) {
                    return true;
                }
            } else if path.extension().is_some_and(|e| e == "rs")
                && fs::read_to_string(&path).is_ok_and(|s| izin_terlarang_di_teks(&s, jaga_grup))
            {
                return true;
            }
        }
        false
    }

    let src = folder.join("src");
    let cargo = folder.join("Cargo.toml");
    let jaga_grup = cargo.is_file()
        && fs::read_to_string(&cargo).is_ok_and(|s| {
            let bersih = tanpa_komentar(&s, true);
            ada_token(&bersih, "jaga-grup")
        });
    pindai_rs(&src, jaga_grup)
        || (cargo.is_file()
            && fs::read_to_string(&cargo)
                .is_ok_and(|s| izin_terlarang_di_kode(&s, true, jaga_grup)))
}

fn fitur_rakit(balok: &[String]) -> Option<String> {
    let mut daftar: Vec<&str> = balok.iter().map(String::as_str).collect();
    daftar.sort_unstable();
    daftar.dedup();
    if daftar.is_empty()
        || daftar.len() != balok.len()
        || daftar
            .iter()
            .any(|nama| !matches!(*nama, "dasar" | "jaga-grup"))
    {
        return None;
    }
    Some(daftar.join(","))
}

/// Baca baris sampai kedua penanda (siap + uji kartu) muncul; gagal bila stream habis.
fn tunggu_penanda<R: BufRead>(reader: R) -> Result<(), String> {
    let (mut siap, mut uji) = (false, false);
    for baris in reader.lines().map_while(Result::ok) {
        let baris = baris.trim();
        if baris == PENANDA_SIAP {
            siap = true;
        } else if baris == PENANDA_UJI {
            uji = true;
        }
        if siap && uji {
            return Ok(());
        }
    }
    Err("E-PENANDA".into())
}

/// Petakan stderr bot ke kode pendek yang aman; teks mentah tidak pernah keluar.
fn kode_dari_stderr(teks: &str) -> &'static str {
    for (pola, kode) in [
        ("DISCORD_TOKEN belum diatur", "E-TOKEN-KOSONG"),
        ("Gagal menyiapkan klien Discord", "E-KLIEN"),
        ("Klien Discord berhenti", "E-GATEWAY"),
        ("Konfigurasi staff tidak valid", "E-KONFIG"),
    ] {
        if teks.contains(pola) {
            return kode;
        }
    }
    "E-PENANDA"
}

fn jalankan_uji_asli(exe: &Path, folder: &Path) -> Result<(), String> {
    let mut perintah = Command::new(exe);
    perintah
        .current_dir(folder)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // dotenvy memuat berkas rahasia langsung ke child, tanpa menyentuh environ server.
    let path_env = folder.join(concat!(".", "env"));
    for entri in dotenvy::from_path_iter(path_env).into_iter().flatten() {
        if let Ok((k, v)) = entri {
            perintah.env(k, v);
        }
    }
    let mut child = perintah.spawn().map_err(|_| "E-PROSES".to_owned())?;
    let stdout = child.stdout.take().ok_or_else(|| "E-PROSES".to_owned())?;
    let stderr = child.stderr.take().ok_or_else(|| "E-PROSES".to_owned())?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(tunggu_penanda(BufReader::new(stdout)));
    });
    let (tx_err, rx_err) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let mut reader = BufReader::new(stderr);
        let _ = reader.read_to_end(&mut buf);
        let _ = tx_err.send(String::from_utf8_lossy(&buf).into_owned());
    });
    let hasil = match rx.recv_timeout(BATAS_TUNGGU_ASLI) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(_)) | Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            let stderr_teks = rx_err
                .recv_timeout(Duration::from_secs(5))
                .unwrap_or_default();
            Err(kode_dari_stderr(&stderr_teks).into())
        }
    };
    let _ = child.kill();
    let _ = child.wait();
    hasil
}

fn memuat_token(baris: &str) -> bool {
    let b = baris.as_bytes();
    for i in 0..b.len() {
        if !b[i].is_ascii_alphanumeric() && b[i] != b'_' && b[i] != b'-' {
            continue;
        }
        let mut j = i;
        while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_' || b[j] == b'-') {
            j += 1;
        }
        if j - i >= 20 && j < b.len() && b[j] == b'.' {
            let mut k = j + 1;
            while k < b.len() && (b[k].is_ascii_alphanumeric() || b[k] == b'_' || b[k] == b'-') {
                k += 1;
            }
            if (k - j - 1) >= 6 && k < b.len() && b[k] == b'.' {
                let mut l = k + 1;
                while l < b.len() && (b[l].is_ascii_alphanumeric() || b[l] == b'_' || b[l] == b'-')
                {
                    l += 1;
                }
                if l - k - 1 >= 20 {
                    return true;
                }
            }
        }
    }
    let lower = baris.to_ascii_lowercase();
    for kunci in ["discord_token=", "password=", "passwd="] {
        if let Some((_, nilai)) = lower.split_once(kunci) {
            let nilai = nilai.trim().trim_matches(['"', '\'']);
            if !nilai.is_empty() && !nilai.starts_with('$') {
                return true;
            }
        }
    }
    false
}

fn ada_token_di_teks(folder: &Path) -> bool {
    fn pindai(dir: &Path) -> bool {
        let Ok(entri) = fs::read_dir(dir) else {
            return false;
        };
        for entri in entri.flatten() {
            let path = entri.path();
            let nama = entri.file_name();
            let nama = nama.to_string_lossy();
            if path.is_dir() {
                if nama != "target"
                    && nama != "target-bersama"
                    && !nama.starts_with(".git")
                    && pindai(&path)
                {
                    return true;
                }
            } else if nama.starts_with(".env") || path.extension().is_some_and(|e| e == "lock") {
                // Isi berkas rahasia tidak pernah dibaca; teks biasa saja.
                continue;
            } else if fs::read_to_string(&path).is_ok_and(|s| s.lines().any(memuat_token)) {
                return true;
            }
        }
        false
    }

    pindai(folder)
}

#[tool_router]
impl ServerBotSmith {
    fn baru() -> Self {
        Self
    }

    #[tool(
        name = "rakit",
        description = "Rakit bot dengan balok dasar dan/atau jaga-grup setelah PLAN disetujui"
    )]
    fn rakit(&self, Parameters(arg): Parameters<ArgRakit>) -> Json<HasilRakit> {
        let gagal = |alasan: &str| {
            Json(HasilRakit {
                status: "ditolak".into(),
                exe_path: String::new(),
                size_bytes: 0,
                sha256: String::new(),
                alasan: alasan.into(),
            })
        };
        let folder = match folder_bot(&arg.bot) {
            Ok(folder) => folder,
            Err(kode) => return gagal(&kode),
        };
        let Some(fitur) = fitur_rakit(&arg.balok) else {
            return gagal("E-BALOK");
        };
        let Some(plan) = baca_plan(&folder) else {
            return gagal("E-PLAN");
        };
        if !plan_disetujui(&plan) {
            return gagal("E-PLAN");
        }
        let mut status = muat_status(&folder);
        naikkan(&folder, &mut status, "disetujui");
        let paket = nama_paket(&folder, &arg.bot);
        let mut exe = akar().join("target-bersama").join("release").join(&paket);
        if cfg!(windows) {
            exe.set_extension("exe");
        }
        if proses_berjalan(&paket) {
            return gagal("E-EXE-TERKUNCI");
        }
        let output = match jalankan_cargo(&[
            "build",
            "-p",
            &paket,
            "--release",
            "--no-default-features",
            "--features",
            &fitur,
        ]) {
            Ok(output) => output,
            Err(_) => return gagal("E-CARGO"),
        };
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return gagal(kode_gagal_build(&stderr));
        }
        let Ok(meta) = fs::metadata(&exe) else {
            return gagal("E-ARTEFAK");
        };
        let isi = fs::read(&exe).unwrap_or_default();
        Json(HasilRakit {
            status: "berhasil".into(),
            exe_path: exe.to_string_lossy().into_owned(),
            size_bytes: meta.len(),
            sha256: sha256(&isi),
            alasan: String::new(),
        })
    }

    #[tool(
        name = "satpam",
        description = "Periksa token, izin, PLAN, dan cargo audit"
    )]
    fn satpam(&self, Parameters(arg): Parameters<ArgBot>) -> Json<HasilSatpam> {
        let mut temuan: Vec<String> = Vec::new();
        let folder = match folder_bot(&arg.bot) {
            Ok(f) => f,
            Err(kode) => {
                return Json(HasilSatpam {
                    status: "diblokir".into(),
                    kode_temuan: vec![kode],
                })
            }
        };
        let mut status = muat_status(&folder);
        if ada_token_di_teks(&folder) {
            temuan.push("E-TOKEN".into());
        }
        let isi_gitignore = fs::read_to_string(akar().join(".gitignore")).unwrap_or_default();
        for pola in pola_gitignore_hilang(&isi_gitignore) {
            temuan.push(format!("E-GITIGNORE:{pola}"));
        }
        if !folder.join(".env.example").is_file() {
            temuan.push("E-CONTOH-ENV".into());
        }
        let env = folder.join(".env");
        if env.is_file() && terlalu_terbuka(&env) {
            temuan.push("E-IZIN".into());
        }
        if env_ganda(&folder) {
            temuan.push("E-ENV-GANDA".into());
        }
        if izin_terlarang_di_folder(&folder) {
            temuan.push("E-IZIN-BALOK".into());
        }
        match baca_plan(&folder) {
            Some(plan) if plan_disetujui(&plan) => {}
            _ => temuan.push("E-PLAN".into()),
        }
        if let Err(kode) = jalankan_audit() {
            temuan.push(kode.into());
        }
        temuan.sort();
        temuan.dedup();
        if temuan.is_empty() {
            naikkan(&folder, &mut status, "satpam_lulus");
            Json(HasilSatpam {
                status: "lulus".into(),
                kode_temuan: temuan,
            })
        } else {
            Json(HasilSatpam {
                status: "diblokir".into(),
                kode_temuan: temuan,
            })
        }
    }

    #[tool(
        name = "uji",
        description = "Uji tiruan atau uji asli setelah satpam lulus"
    )]
    fn uji(&self, Parameters(arg): Parameters<ArgUji>) -> Json<HasilUji> {
        let hasil = |status: &str, ringkasan: String| {
            Json(HasilUji {
                status: status.into(),
                mode: arg.mode.clone(),
                ringkasan,
            })
        };
        let Ok(folder) = folder_bot(&arg.bot) else {
            return hasil("ditolak", "E-NAMA-BOT".into());
        };
        let mut status = muat_status(&folder);
        match arg.mode.as_str() {
            "tiruan" => {
                if indeks(&status.tahap) < indeks("satpam_lulus") {
                    return hasil("ditolak", "E-URUTAN: satpam belum lulus".into());
                }
                match jalankan_cargo(&["test", "-p", "botsmith-uji"]) {
                    Ok(output) if output.status.success() => {
                        let ringkasan = ringkasan_test(&output);
                        naikkan(&folder, &mut status, "tiruan_lulus");
                        hasil("lulus", ringkasan)
                    }
                    Ok(output) => hasil("gagal", ringkasan_test(&output)),
                    Err(_) => hasil("gagal", "E-CARGO".into()),
                }
            }
            "asli" => {
                if indeks(&status.tahap) < indeks("tiruan_lulus") {
                    return hasil("ditolak", "E-URUTAN: uji tiruan belum lulus".into());
                }
                let paket = nama_paket(&folder, &arg.bot);
                let mut exe = akar().join("target-bersama").join("release").join(&paket);
                if cfg!(windows) {
                    exe.set_extension("exe");
                }
                if !exe.is_file() {
                    return hasil("ditolak", "E-BELUM-DIRAKIT".into());
                }
                let kunci = kunci_env(&folder).0;
                if !kunci.contains(&"DISCORD_TOKEN".to_owned()) {
                    return hasil("ditolak", "E-TOKEN-KOSONG".into());
                }
                match jalankan_uji_asli(&exe, &folder) {
                    Ok(()) => {
                        naikkan(&folder, &mut status, "asli_diizinkan");
                        hasil("lulus", format!("{paket} siap: penanda terlihat"))
                    }
                    Err(kode) => hasil("gagal", kode),
                }
            }
            _ => hasil("ditolak", "E-MODE".into()),
        }
    }

    #[tool(
        name = "jaga_env",
        description = "Laporkan keberadaan berkas rahasia tanpa mengembalikan nilainya"
    )]
    fn jaga_env(&self, Parameters(arg): Parameters<ArgBot>) -> Json<HasilJagaEnv> {
        let folder =
            folder_bot(&arg.bot).unwrap_or_else(|_| akar().join("bot-saya").join("tidak-ada"));
        let (kunci, ukuran_env) = kunci_env(&folder);
        Json(HasilJagaEnv {
            ada_env: folder.join(".env").is_file(),
            ada_example: folder.join(".env.example").is_file(),
            kunci,
            ukuran_env,
        })
    }
}

#[tool_handler]
impl ServerHandler for ServerBotSmith {}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = ServerBotSmith::baru()
        .serve(rmcp::transport::stdio())
        .await?;
    server.waiting().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_dan_nama_bot() {
        let kunci_status = "status";
        let plan =
            format!("---\n{kunci_status}: disetujui\napproved_by: pemilik\n---\n# Rencana\n");
        assert!(plan_disetujui(&plan));
        let draf = format!("---\n{kunci_status}: draf\napproved_by: pemilik\n---");
        assert!(!plan_disetujui(&draf));
        let kosong = format!("---\n{kunci_status}: disetujui\napproved_by: \"\"\n---");
        assert!(!plan_disetujui(&kosong));
        assert!(nama_bot_valid("bot-pertama"));
        assert!(!nama_bot_valid("../rahasia"));
        assert!(memuat_token(
            "MTIzNDU2Nzg5MDEyMzQ1Njc4.AbcDef.abcdefghijklmnopqrstuvwx"
        ));
        assert!(!memuat_token("DISCORD_TOKEN="));
    }

    #[test]
    fn tahap_berurutan() {
        assert!(indeks("disetujui") > indeks("draf"));
        assert!(indeks("tiruan_lulus") > indeks("satpam_lulus"));
        assert_eq!(TAHAP.len(), 5);
    }

    #[test]
    fn pola_gitignore_wajib_terdeteksi() {
        let lengkap = POLA_GITIGNORE.join("\n");
        assert!(pola_gitignore_hilang(&lengkap).is_empty());
        let kurang = format!(
            "{}\n{}\ntarget/\ntarget-bersama/\nlogs/\n",
            concat!(".", "env"),
            concat!(".", "env", ".*")
        );
        let hilang = pola_gitignore_hilang(&kurang);
        assert_eq!(
            hilang,
            vec![
                concat!("!", ".", "env", ".example"),
                "bot-saya/**/target/",
                "bot-saya/**/data.sqlite*",
            ]
        );
    }

    #[test]
    fn penanda_siap_dan_izin_terlarang() {
        let siap = format!("halo\n{}\n{}\n", PENANDA_SIAP, PENANDA_UJI);
        assert!(tunggu_penanda(std::io::Cursor::new(siap)).is_ok());
        let hanya_siap = format!("halo\n{}\n", PENANDA_SIAP);
        assert_eq!(
            tunggu_penanda(std::io::Cursor::new(hanya_siap)),
            Err("E-PENANDA".into())
        );
        let tanpa_penanda = "halo\nbelum siap\n";
        assert_eq!(
            tunggu_penanda(std::io::Cursor::new(tanpa_penanda)),
            Err("E-PENANDA".into())
        );
        assert!(izin_terlarang_di_teks("Permissions::ADMINISTRATOR", false));
        assert!(izin_terlarang_di_teks("Permissions::ADMINISTRATOR", true));
        assert!(izin_terlarang_di_teks("Permissions::ManageGuild", true));
        assert!(izin_terlarang_di_teks("Permissions::ManageMessages", false));
        assert!(!izin_terlarang_di_teks("Permissions::ManageMessages", true));
        assert!(izin_terlarang_di_teks("Permissions::KickMembers", false));
        assert!(!izin_terlarang_di_teks("Permissions::KickMembers", true));
        assert!(izin_terlarang_di_teks("Permissions::BanMembers", false));
        assert!(!izin_terlarang_di_teks("Permissions::BanMembers", true));
        assert!(!izin_terlarang_di_teks(
            "fn hapus_pesan(&self) { Ok(()) }",
            false
        ));
        // Komentar tidak memicu.
        assert!(!izin_terlarang_di_teks(
            "// Implementasi GerbangDiscord di atas HTTP serenity. Administrator\nfn x() {}",
            false
        ));
        assert!(!izin_terlarang_di_teks(
            "/* ManageMessages KICK_MEMBERS */\nfn hapus_pesan() {}",
            true
        ));
        // Identifier utuh, bukan substring kata lain.
        assert!(!izin_terlarang_di_teks(
            "const MY_ADMINISTRATOR_X: u8 = 1;",
            false
        ));
        assert!(izin_terlarang_di_teks("Permissions::KICK_MEMBERS", false));
        assert_eq!(
            kode_dari_stderr("Error: DISCORD_TOKEN belum diatur"),
            "E-TOKEN-KOSONG"
        );
        assert_eq!(
            kode_dari_stderr("Gagal menyiapkan klien Discord: boom"),
            "E-KLIEN"
        );
        assert_eq!(kode_dari_stderr("Klien Discord berhenti"), "E-GATEWAY");
        assert_eq!(
            kode_dari_stderr("Kode: E-0007 — Konfigurasi staff tidak valid"),
            "E-KONFIG"
        );
        assert_eq!(kode_dari_stderr("panik lain"), "E-PENANDA");
        assert_eq!(kode_dari_stderr(""), "E-PENANDA");
        assert_eq!(
            kode_gagal_build("error: failed to remove file `x.exe`\n\nCaused by:\n  Access is denied. (os error 5)"),
            "E-EXE-TERKUNCI"
        );
        assert_eq!(
            kode_gagal_build("error[E0425]: cannot find value"),
            "E-BUILD-GAGAL"
        );
        assert_eq!(
            kode_audit_gagal("error: no such command: `audit`"),
            "E-AUDIT-TOOL"
        );
        assert_eq!(
            kode_audit_gagal("error: failed to fetch advisory database"),
            "E-AUDIT-NETWORK"
        );
        assert_eq!(
            kode_audit_gagal("error: vulnerability found"),
            "E-AUDIT-GAGAL"
        );
        assert!(!izin_terlarang_di_kode(
            "# ManageGuild\nname = \"x\"",
            true,
            false
        ));
        assert!(izin_terlarang_di_kode(
            "serenity::all::Permissions::ADMINISTRATOR",
            false,
            true
        ));
    }

    #[test]
    fn fitur_rakit_menerima_kombinasi_v02() {
        let balok = |nama: &[&str]| nama.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        assert_eq!(fitur_rakit(&balok(&["dasar"])).as_deref(), Some("dasar"));
        assert_eq!(
            fitur_rakit(&balok(&["jaga-grup"])).as_deref(),
            Some("jaga-grup")
        );
        assert_eq!(
            fitur_rakit(&balok(&["dasar", "jaga-grup"])).as_deref(),
            Some("dasar,jaga-grup")
        );
        assert_eq!(fitur_rakit(&balok(&[])), None);
        assert_eq!(fitur_rakit(&balok(&["musik"])), None);
        assert_eq!(fitur_rakit(&balok(&["dasar", "dasar"])), None);
        assert_eq!(fitur_rakit(&balok(&["balok-jaga-grup"])), None);
    }

    #[test]
    fn ringkasan_test_memilih_suite_terbanyak() {
        let keluaran = "\
     Running tests/fitur.rs

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/kartu.rs

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

   Doc-tests botsmith_uji

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
        assert_eq!(
            ringkasan_dari_stdout(keluaran),
            "test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"
        );
        assert_eq!(
            ringkasan_dari_stdout("tanpa hasil"),
            "cargo test selesai tanpa ringkasan"
        );
    }
}
