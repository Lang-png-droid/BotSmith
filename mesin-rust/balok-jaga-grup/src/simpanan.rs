//! Penyimpanan SQLite untuk panel tombol dan peringatan Jaga Grup.

use std::path::Path;
use std::sync::Mutex;

use botsmith_inti::{GalatGerbang, KodeError};
use rusqlite::{params, Connection};

pub const STATUS_AKTIF: &str = "aktif";
pub const STATUS_SELESAI: &str = "selesai";
pub const STATUS_KEDALUWARSA: &str = "kedaluwarsa";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelBaru {
    pub guild: String,
    pub kanal: String,
    pub pesan: String,
    pub target_pesan: String,
    pub target: String,
    pub pelapor: String,
    pub alasan: String,
    pub dibuat: i64,
    pub berlaku_sampai: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    pub id: i64,
    pub guild: String,
    pub kanal: String,
    pub pesan: String,
    pub target_pesan: String,
    pub target: String,
    pub pelapor: String,
    pub alasan: String,
    pub dibuat: i64,
    pub berlaku_sampai: i64,
    pub status: String,
    pub eksekutor: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peringatan {
    pub alasan: String,
    pub waktu: i64,
    pub eksekutor: String,
}

pub struct Simpanan {
    koneksi: Mutex<Connection>,
    bot: String,
}

const SKEMA: &str = "
CREATE TABLE IF NOT EXISTS panel (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    guild TEXT NOT NULL,
    kanal TEXT NOT NULL,
    pesan TEXT NOT NULL,
    target_pesan TEXT NOT NULL,
    target TEXT NOT NULL,
    pelapor TEXT NOT NULL,
    alasan TEXT NOT NULL,
    status TEXT NOT NULL,
    dibuat INTEGER NOT NULL,
    berlaku_sampai INTEGER NOT NULL,
    eksekutor TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS peringatan (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    guild TEXT NOT NULL,
    pengguna TEXT NOT NULL,
    alasan TEXT NOT NULL,
    waktu INTEGER NOT NULL,
    eksekutor TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS panel_berlaku ON panel(status, berlaku_sampai);
";

impl Simpanan {
    pub fn buka(path: &Path, bot: &str) -> Result<Self, GalatGerbang> {
        let koneksi = Connection::open(path).map_err(|e| galat(bot, e))?;
        koneksi.execute_batch(SKEMA).map_err(|e| galat(bot, e))?;
        migrasi(&koneksi).map_err(|e| galat(bot, e))?;
        Ok(Self {
            koneksi: Mutex::new(koneksi),
            bot: bot.to_owned(),
        })
    }

    pub fn dalam_memori(bot: &str) -> Result<Self, GalatGerbang> {
        let koneksi = Connection::open_in_memory().map_err(|e| galat(bot, e))?;
        koneksi.execute_batch(SKEMA).map_err(|e| galat(bot, e))?;
        migrasi(&koneksi).map_err(|e| galat(bot, e))?;
        Ok(Self {
            koneksi: Mutex::new(koneksi),
            bot: bot.to_owned(),
        })
    }

    fn koneksi(&self) -> Result<std::sync::MutexGuard<'_, Connection>, GalatGerbang> {
        self.koneksi
            .lock()
            .map_err(|_| GalatGerbang(KodeError::baru("E-0004", "Gagal mengakses data")))
    }

    pub fn buat_panel(&self, data: &PanelBaru) -> Result<i64, GalatGerbang> {
        let koneksi = self.koneksi()?;
        koneksi
            .execute(
                "INSERT INTO panel \
                 (guild, kanal, pesan, target_pesan, target, pelapor, alasan, status, dibuat, berlaku_sampai) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    data.guild,
                    data.kanal,
                    data.pesan,
                    data.target_pesan,
                    data.target,
                    data.pelapor,
                    data.alasan,
                    STATUS_AKTIF,
                    data.dibuat,
                    data.berlaku_sampai,
                ],
            )
            .map_err(|e| galat(&self.bot, e))?;
        Ok(koneksi.last_insert_rowid())
    }

    fn ambil(
        &self,
        sql: &str,
        parameter: &[&dyn rusqlite::ToSql],
    ) -> Result<Vec<Panel>, GalatGerbang> {
        let koneksi = self.koneksi()?;
        let mut pernyataan = koneksi.prepare(sql).map_err(|e| galat(&self.bot, e))?;
        let baris = pernyataan
            .query_map(parameter, |baris| {
                Ok(Panel {
                    id: baris.get(0)?,
                    guild: baris.get(1)?,
                    kanal: baris.get(2)?,
                    pesan: baris.get(3)?,
                    target_pesan: baris.get(4)?,
                    target: baris.get(5)?,
                    pelapor: baris.get(6)?,
                    alasan: baris.get(7)?,
                    dibuat: baris.get(8)?,
                    berlaku_sampai: baris.get(9)?,
                    status: baris.get(10)?,
                    eksekutor: baris.get(11)?,
                })
            })
            .map_err(|e| galat(&self.bot, e))?;
        let mut hasil = Vec::new();
        for panel in baris {
            hasil.push(panel.map_err(|e| galat(&self.bot, e))?);
        }
        Ok(hasil)
    }

    const KOLOM_PANEL: &str =
        "id, guild, kanal, pesan, target_pesan, target, pelapor, alasan, dibuat, berlaku_sampai, status, eksekutor";

    pub fn panel(&self, id: i64) -> Result<Option<Panel>, GalatGerbang> {
        let sql = format!("SELECT {} FROM panel WHERE id = ?1", Self::KOLOM_PANEL);
        Ok(self.ambil(&sql, params![id])?.into_iter().next())
    }

    pub fn semua_panel_aktif(&self) -> Result<Vec<Panel>, GalatGerbang> {
        let sql = format!(
            "SELECT {} FROM panel WHERE status = ?1 ORDER BY id",
            Self::KOLOM_PANEL
        );
        self.ambil(&sql, params![STATUS_AKTIF])
    }

    pub fn panel_aktif_kedaluwarsa(&self, sekarang: i64) -> Result<Vec<Panel>, GalatGerbang> {
        let sql = format!(
            "SELECT {} FROM panel WHERE status = ?1 AND berlaku_sampai <= ?2 ORDER BY id",
            Self::KOLOM_PANEL
        );
        self.ambil(&sql, params![STATUS_AKTIF, sekarang])
    }

    pub fn isi_pesan_panel(&self, id: i64, pesan: &str) -> Result<(), GalatGerbang> {
        let koneksi = self.koneksi()?;
        let berubah = koneksi
            .execute(
                "UPDATE panel SET pesan = ?2 WHERE id = ?1",
                params![id, pesan],
            )
            .map_err(|e| galat(&self.bot, e))?;
        if berubah != 1 {
            return Err(GalatGerbang(KodeError::baru(
                "E-0004",
                "Panel tidak ditemukan",
            )));
        }
        Ok(())
    }

    pub fn hapus_panel(&self, id: i64) -> Result<(), GalatGerbang> {
        let koneksi = self.koneksi()?;
        koneksi
            .execute("DELETE FROM panel WHERE id = ?1", params![id])
            .map_err(|e| galat(&self.bot, e))?;
        Ok(())
    }

    /// Klaim panel aktif secara atomik. Hanya satu pemanggil yang mendapat `true`.
    pub fn klaim_panel(&self, id: i64) -> Result<bool, GalatGerbang> {
        let koneksi = self.koneksi()?;
        let berubah = koneksi
            .execute(
                "UPDATE panel SET status = ?2 WHERE id = ?1 AND status = ?3",
                params![id, STATUS_SELESAI, STATUS_AKTIF],
            )
            .map_err(|e| galat(&self.bot, e))?;
        Ok(berubah == 1)
    }

    pub fn tandai_eksekutor(&self, id: i64, eksekutor: &str) -> Result<(), GalatGerbang> {
        let koneksi = self.koneksi()?;
        koneksi
            .execute(
                "UPDATE panel SET eksekutor = ?2 WHERE id = ?1",
                params![id, eksekutor],
            )
            .map_err(|e| galat(&self.bot, e))?;
        Ok(())
    }

    pub fn tandai_status(&self, id: i64, status: &str) -> Result<(), GalatGerbang> {
        if !matches!(status, STATUS_AKTIF | STATUS_SELESAI | STATUS_KEDALUWARSA) {
            return Err(GalatGerbang(KodeError::baru(
                "E-0004",
                "Status panel tidak sah",
            )));
        }
        let koneksi = self.koneksi()?;
        koneksi
            .execute(
                "UPDATE panel SET status = ?2 WHERE id = ?1",
                params![id, status],
            )
            .map_err(|e| galat(&self.bot, e))?;
        Ok(())
    }

    pub fn tambah_peringatan(
        &self,
        guild: &str,
        pengguna: &str,
        alasan: &str,
        waktu: i64,
        eksekutor: &str,
    ) -> Result<(), GalatGerbang> {
        let koneksi = self.koneksi()?;
        koneksi
            .execute(
                "INSERT INTO peringatan (guild, pengguna, alasan, waktu, eksekutor) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![guild, pengguna, alasan, waktu, eksekutor],
            )
            .map_err(|e| galat(&self.bot, e))?;
        Ok(())
    }

    pub fn daftar_peringatan(
        &self,
        guild: &str,
        pengguna: &str,
    ) -> Result<Vec<Peringatan>, GalatGerbang> {
        let koneksi = self.koneksi()?;
        let mut pernyataan = koneksi
            .prepare(
                "SELECT alasan, waktu, eksekutor FROM peringatan \
                 WHERE guild = ?1 AND pengguna = ?2 ORDER BY id",
            )
            .map_err(|e| galat(&self.bot, e))?;
        let baris = pernyataan
            .query_map(params![guild, pengguna], |baris| {
                Ok(Peringatan {
                    alasan: baris.get(0)?,
                    waktu: baris.get(1)?,
                    eksekutor: baris.get(2)?,
                })
            })
            .map_err(|e| galat(&self.bot, e))?;
        let mut hasil = Vec::new();
        for item in baris {
            hasil.push(item.map_err(|e| galat(&self.bot, e))?);
        }
        Ok(hasil)
    }

    pub fn jumlah_peringatan(&self, guild: &str, pengguna: &str) -> Result<i64, GalatGerbang> {
        let koneksi = self.koneksi()?;
        koneksi
            .query_row(
                "SELECT COUNT(*) FROM peringatan WHERE guild = ?1 AND pengguna = ?2",
                params![guild, pengguna],
                |baris| baris.get(0),
            )
            .map_err(|e| galat(&self.bot, e))
    }
}

fn migrasi(koneksi: &Connection) -> Result<(), rusqlite::Error> {
    for (tabel, kolom) in [("panel", "eksekutor"), ("peringatan", "eksekutor")] {
        let ada: bool = koneksi.query_row(
            &format!("SELECT COUNT(*) FROM pragma_table_info('{tabel}') WHERE name = ?1"),
            params![kolom],
            |baris| baris.get::<_, i64>(0).map(|n| n > 0),
        )?;
        if !ada {
            koneksi.execute(
                &format!("ALTER TABLE {tabel} ADD COLUMN {kolom} TEXT NOT NULL DEFAULT ''"),
                [],
            )?;
        }
    }
    Ok(())
}

fn galat(bot: &str, kesalahan: rusqlite::Error) -> GalatGerbang {
    GalatGerbang(KodeError::dari_detail(
        bot,
        "E-0004",
        "Gagal mengakses data",
        kesalahan.to_string(),
    ))
}
