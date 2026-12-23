//! Titik masuk bot contoh v0.4. Tanpa fitur, tidak ada balok yang aktif.

#[cfg(any(feature = "dasar", feature = "jaga-grup"))]
mod bot {
    use std::io::Write;
    #[cfg(feature = "jaga-grup")]
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    #[cfg(feature = "jaga-grup")]
    use std::time::Duration;

    use botsmith_inti::{GalatGerbang, GayaTombol, GerbangDiscord, Kartu, KodeError};
    use serenity::all::{
        ButtonStyle, ChannelId, Client, Context, CreateActionRow, CreateButton, CreateEmbed,
        CreateEmbedFooter, CreateMessage, EditMessage, EventHandler, GatewayIntents, GuildId,
        Message, MessageId, UserId,
    };
    #[cfg(feature = "jaga-grup")]
    use serenity::all::{
        ComponentInteractionDataKind, CreateInteractionResponse, CreateInteractionResponseMessage,
        Interaction,
    };
    use serenity::http::Http;
    use serenity::model::colour::Colour;
    use tokio::runtime::Handle;

    pub const PENANDA_SIAP: &str = "BOTSMITH_SIAP";
    pub const PENANDA_UJI: &str = "BOTSMITH_UJI_OK";

    #[cfg(feature = "jaga-grup")]
    fn jalur_data() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data.sqlite")
    }

    #[cfg(feature = "jaga-grup")]
    fn jalur_konfigurasi() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("config.toml")
    }

    #[cfg(feature = "jaga-grup")]
    async fn pemilik_aksi(
        ctx: &Context,
        guild_id: Option<GuildId>,
        pengguna: UserId,
        peran: &[u64],
        konfigurasi: &botsmith_jaga_grup::konfigurasi::Konfigurasi,
    ) -> bool {
        if konfigurasi.adalah_staf(peran) {
            return true;
        }
        let Some(guild_id) = guild_id else {
            return false;
        };
        if let Some(owner_id) = ctx.cache.guild(guild_id).map(|guild| guild.owner_id) {
            return owner_id == pengguna;
        }
        match ctx.http.get_guild(guild_id).await {
            Ok(guild) => guild.owner_id == pengguna,
            Err(e) => {
                eprintln!(
                    "{}",
                    KodeError::dari_detail(
                        "bot-jaga-grup",
                        "E-0001",
                        "Gagal memeriksa pemilik server",
                        e.to_string()
                    )
                );
                false
            }
        }
    }

    fn embed_dari(kartu: &Kartu) -> CreateEmbed {
        let mut embed = CreateEmbed::new()
            .title(&kartu.judul)
            .description(&kartu.isi)
            .color(Colour::new(kartu.warna()));
        for kolom in &kartu.kolom {
            embed = embed.field(&kolom.nama, &kolom.nilai, false);
        }
        if let Some(kaki) = &kartu.kaki {
            embed = embed.footer(CreateEmbedFooter::new(kaki));
        }
        embed
    }

    fn komponen_dari(kartu: &Kartu) -> Vec<CreateActionRow> {
        if kartu.tombol.is_empty() {
            return Vec::new();
        }
        let tombol: Vec<CreateButton> = kartu
            .tombol
            .iter()
            .map(|tombol| {
                let gaya = match tombol.gaya {
                    GayaTombol::Primer => ButtonStyle::Primary,
                    GayaTombol::Sekunder => ButtonStyle::Secondary,
                    GayaTombol::Sukses => ButtonStyle::Success,
                    GayaTombol::Bahaya => ButtonStyle::Danger,
                };
                CreateButton::new(&tombol.id)
                    .label(&tombol.label)
                    .style(gaya)
                    .disabled(tombol.nonaktif)
            })
            .collect();
        vec![CreateActionRow::Buttons(tombol)]
    }

    /// Implementasi `GerbangDiscord` di atas HTTP serenity.
    pub struct GerbangSerenity {
        http: Arc<Http>,
        handle: Handle,
    }

    impl GerbangSerenity {
        pub fn baru(http: Arc<Http>, handle: Handle) -> Self {
            Self { http, handle }
        }
    }

    fn gagal(kode: &str, pesan: &str, detail: impl AsRef<str>) -> GalatGerbang {
        GalatGerbang(KodeError::dari_detail(
            "bot-jaga-grup",
            kode,
            pesan,
            detail.as_ref(),
        ))
    }

    impl GerbangDiscord for GerbangSerenity {
        fn kirim(&self, kanal: &str, kartu: &Kartu) -> Result<String, GalatGerbang> {
            let kanal_id: ChannelId = kanal
                .parse()
                .map_err(|e| gagal("E-0001", "Gagal mengirim kartu", format!("{e}")))?;
            let pesan = CreateMessage::new()
                .embed(embed_dari(kartu))
                .components(komponen_dari(kartu));
            let http = Arc::clone(&self.http);
            let hasil = tokio::task::block_in_place(|| {
                self.handle
                    .block_on(async move { kanal_id.send_message(&*http, pesan).await })
            });
            match hasil {
                Ok(msg) => Ok(msg.id.to_string()),
                Err(e) => Err(gagal("E-0001", "Gagal mengirim kartu", e.to_string())),
            }
        }

        fn hapus_pesan(&self, kanal: &str, id_pesan: &str) -> Result<(), GalatGerbang> {
            let kanal_id: ChannelId = kanal
                .parse()
                .map_err(|e| gagal("E-0001", "Gagal menghapus pesan", format!("{e}")))?;
            let pesan_id: MessageId = id_pesan
                .parse()
                .map_err(|e| gagal("E-0001", "Gagal menghapus pesan", format!("{e}")))?;
            let http = Arc::clone(&self.http);
            let hasil = tokio::task::block_in_place(|| {
                self.handle.block_on(async move {
                    http.delete_message(kanal_id, pesan_id, Some("BotSmith Jaga Grup"))
                        .await
                })
            });
            hasil.map_err(|e| gagal("E-0001", "Gagal menghapus pesan", e.to_string()))
        }

        fn ubah_pesan(
            &self,
            kanal: &str,
            id_pesan: &str,
            kartu: &Kartu,
        ) -> Result<(), GalatGerbang> {
            let kanal_id: ChannelId = kanal
                .parse()
                .map_err(|e| gagal("E-0001", "Gagal mengubah kartu", format!("{e}")))?;
            let pesan_id: MessageId = id_pesan
                .parse()
                .map_err(|e| gagal("E-0001", "Gagal mengubah kartu", format!("{e}")))?;
            let ubah = EditMessage::new()
                .embed(embed_dari(kartu))
                .components(komponen_dari(kartu));
            let http = Arc::clone(&self.http);
            let hasil = tokio::task::block_in_place(|| {
                self.handle
                    .block_on(async move { kanal_id.edit_message(&*http, pesan_id, ubah).await })
            });
            hasil
                .map(|_| ())
                .map_err(|e| gagal("E-0001", "Gagal mengubah kartu", e.to_string()))
        }

        fn tendang(&self, guild: &str, pengguna: &str) -> Result<(), GalatGerbang> {
            let guild_id: GuildId = guild
                .parse()
                .map_err(|e| gagal("E-0001", "Gagal mengeluarkan anggota", format!("{e}")))?;
            let pengguna_id: UserId = pengguna
                .parse()
                .map_err(|e| gagal("E-0001", "Gagal mengeluarkan anggota", format!("{e}")))?;
            let http = Arc::clone(&self.http);
            let hasil = tokio::task::block_in_place(|| {
                self.handle.block_on(async move {
                    http.kick_member(guild_id, pengguna_id, Some("BotSmith Jaga Grup"))
                        .await
                })
            });
            hasil.map_err(|e| gagal("E-0001", "Gagal mengeluarkan anggota", e.to_string()))
        }

        fn blokir(&self, guild: &str, pengguna: &str) -> Result<(), GalatGerbang> {
            let guild_id: GuildId = guild
                .parse()
                .map_err(|e| gagal("E-0001", "Gagal memblokir anggota", format!("{e}")))?;
            let pengguna_id: UserId = pengguna
                .parse()
                .map_err(|e| gagal("E-0001", "Gagal memblokir anggota", format!("{e}")))?;
            let http = Arc::clone(&self.http);
            let hasil = tokio::task::block_in_place(|| {
                self.handle.block_on(async move {
                    http.ban_user(guild_id, pengguna_id, 0, Some("BotSmith Jaga Grup"))
                        .await
                })
            });
            hasil.map_err(|e| gagal("E-0001", "Gagal memblokir anggota", e.to_string()))
        }
    }

    pub struct PenanganBot {
        #[cfg(feature = "jaga-grup")]
        pub simpanan: Arc<botsmith_jaga_grup::Simpanan>,
        #[cfg(feature = "jaga-grup")]
        pub konfigurasi: Arc<botsmith_jaga_grup::konfigurasi::Konfigurasi>,
    }

    #[serenity::async_trait]
    impl EventHandler for PenanganBot {
        async fn ready(&self, _ctx: Context, _data_about_bot: serenity::model::gateway::Ready) {
            let mut kartu_ok = true;
            #[cfg(feature = "dasar")]
            {
                kartu_ok = kartu_ok
                    && botsmith_dasar::kartu_ping().validasi().is_ok()
                    && botsmith_dasar::kartu_bantuan().validasi().is_ok();
            }
            #[cfg(feature = "jaga-grup")]
            {
                kartu_ok = kartu_ok
                    && botsmith_jaga_grup::kartu_panduan().validasi().is_ok()
                    && botsmith_jaga_grup::kartu_contoh().validasi().is_ok();
                let gerbang = GerbangSerenity::baru(Arc::clone(&_ctx.http), Handle::current());
                if let Err(galat) =
                    botsmith_jaga_grup::nonaktifkan_saat_mulai(&gerbang, &self.simpanan)
                {
                    eprintln!("{galat}");
                    kartu_ok = false;
                }
            }
            let mut keluaran = std::io::stdout();
            let _ = writeln!(keluaran, "{PENANDA_SIAP}");
            if kartu_ok {
                let _ = writeln!(keluaran, "{PENANDA_UJI}");
            }
            let _ = keluaran.flush();
        }

        async fn message(&self, ctx: Context, msg: Message) {
            if msg.author.bot {
                return;
            }
            let gerbang = GerbangSerenity::baru(Arc::clone(&ctx.http), Handle::current());
            let kanal = msg.channel_id.to_string();
            #[cfg(feature = "jaga-grup")]
            let guild = msg.guild_id.map(|id| id.to_string()).unwrap_or_default();
            #[cfg(feature = "jaga-grup")]
            let mut dikenali = false;
            #[cfg(feature = "jaga-grup")]
            {
                let balasan =
                    msg.referenced_message
                        .as_ref()
                        .map(|pesan| botsmith_jaga_grup::Balasan {
                            pesan: pesan.id.to_string(),
                            pengirim: pesan.author.id.to_string(),
                        });
                let peran: Vec<u64> = msg
                    .member
                    .as_ref()
                    .map(|member| member.roles.iter().map(|r| r.get()).collect())
                    .unwrap_or_default();
                let pemilik_aksi =
                    pemilik_aksi(&ctx, msg.guild_id, msg.author.id, &peran, &self.konfigurasi)
                        .await;
                let konteks = botsmith_jaga_grup::KonteksPesan {
                    guild,
                    kanal: kanal.clone(),
                    pengirim: msg.author.id.to_string(),
                    balasan,
                    pemilik_aksi,
                };
                match botsmith_jaga_grup::jalankan(&gerbang, &self.simpanan, &msg.content, &konteks)
                {
                    Ok(botsmith_jaga_grup::Hasil::Terkirim { .. }) => dikenali = true,
                    Ok(botsmith_jaga_grup::Hasil::TidakDikenal) => {}
                    Err(galat) => {
                        eprintln!("{galat}");
                        dikenali = true;
                    }
                }
            }
            #[cfg(feature = "dasar")]
            {
                #[cfg(feature = "jaga-grup")]
                if dikenali {
                    return;
                }
                match botsmith_dasar::jalankan(&gerbang, &kanal, &msg.content) {
                    Ok(_) => {}
                    Err(galat) => eprintln!("{galat}"),
                }
            }
            #[cfg(all(not(feature = "dasar"), feature = "jaga-grup"))]
            let _ = dikenali;
        }

        #[cfg(feature = "jaga-grup")]
        async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
            let Interaction::Component(ci) = interaction else {
                return;
            };
            if !matches!(ci.data.kind, ComponentInteractionDataKind::Button) {
                return;
            }
            let kanal = ci.channel_id.to_string();
            let pesan = ci.message.id.to_string();
            let peran: Vec<u64> = ci
                .member
                .as_ref()
                .map(|member| member.roles.iter().map(|r| r.get()).collect())
                .unwrap_or_default();
            let pemilik_aksi =
                pemilik_aksi(&ctx, ci.guild_id, ci.user.id, &peran, &self.konfigurasi).await;
            let interaksi = botsmith_jaga_grup::InteraksiTombol {
                custom_id: ci.data.custom_id.clone(),
                guild: ci.guild_id.map(|id| id.to_string()).unwrap_or_default(),
                kanal: kanal.clone(),
                pesan: pesan.clone(),
                pengguna: ci.user.id.to_string(),
                pemilik_aksi,
                sekarang: botsmith_jaga_grup::waktu_sekarang(),
            };
            let gerbang = GerbangSerenity::baru(Arc::clone(&ctx.http), Handle::current());
            let hasil = botsmith_jaga_grup::tangani_tombol(&gerbang, &self.simpanan, &interaksi);
            match hasil {
                Ok(botsmith_jaga_grup::HasilTombol::Selesai { kartu }) => {
                    if let Err(e) = ci
                        .create_response(&ctx.http, CreateInteractionResponse::Acknowledge)
                        .await
                    {
                        eprintln!(
                            "{}",
                            KodeError::dari_detail(
                                "bot-jaga-grup",
                                "E-0001",
                                "Gagal mengakui interaksi",
                                e.to_string()
                            )
                        );
                    }
                    if let Err(galat) = gerbang.ubah_pesan(&kanal, &pesan, &kartu) {
                        eprintln!("{galat}");
                    }
                }
                Ok(botsmith_jaga_grup::HasilTombol::Ditolak { kartu }) => {
                    kirim_ephemeral(&ci, &ctx, &kartu).await;
                }
                Err(galat) => {
                    kirim_ephemeral(&ci, &ctx, &galat.0.ke_kartu()).await;
                }
            }
        }
    }

    #[cfg(feature = "jaga-grup")]
    async fn kirim_ephemeral(
        ci: &serenity::all::ComponentInteraction,
        ctx: &Context,
        kartu: &Kartu,
    ) {
        let balasan = CreateInteractionResponseMessage::new()
            .embed(embed_dari(kartu))
            .components(Vec::new())
            .ephemeral(true);
        if let Err(e) = ci
            .create_response(&ctx.http, CreateInteractionResponse::Message(balasan))
            .await
        {
            eprintln!(
                "{}",
                KodeError::dari_detail(
                    "bot-jaga-grup",
                    "E-0001",
                    "Gagal mengirim balasan",
                    e.to_string()
                )
            );
        }
    }

    #[tokio::main]
    pub async fn jalankan() {
        let token = match std::env::var("DISCORD_TOKEN") {
            Ok(t) if !t.trim().is_empty() => t,
            _ => {
                eprintln!("DISCORD_TOKEN belum diatur.");
                std::process::exit(1);
            }
        };

        #[cfg(feature = "jaga-grup")]
        let konfigurasi =
            match botsmith_jaga_grup::konfigurasi::muat(&jalur_konfigurasi(), "bot-jaga-grup") {
                Ok(k) => Arc::new(k),
                Err(galat) => {
                    eprintln!("{galat}");
                    std::process::exit(1);
                }
            };

        #[cfg(feature = "jaga-grup")]
        let simpanan = match botsmith_jaga_grup::Simpanan::buka(&jalur_data(), "bot-jaga-grup") {
            Ok(s) => Arc::new(s),
            Err(galat) => {
                eprintln!("{galat}");
                std::process::exit(1);
            }
        };

        #[cfg(feature = "jaga-grup")]
        let penangan = PenanganBot {
            simpanan: Arc::clone(&simpanan),
            konfigurasi,
        };
        #[cfg(not(feature = "jaga-grup"))]
        let penangan = PenanganBot {};

        let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
        let mut client = match Client::builder(token, intents)
            .event_handler(penangan)
            .await
        {
            Ok(c) => c,
            Err(e) => {
                let galat = KodeError::dari_detail(
                    "bot-jaga-grup",
                    "E-0003",
                    "Gagal menyiapkan klien Discord",
                    format!("{e}"),
                );
                eprintln!("{galat}");
                std::process::exit(1);
            }
        };

        #[cfg(feature = "jaga-grup")]
        let http = Arc::clone(&client.http);
        #[cfg(feature = "jaga-grup")]
        let simpanan_sapu = Arc::clone(&simpanan);
        #[cfg(feature = "jaga-grup")]
        tokio::spawn(async move {
            let mut interval =
                tokio::time::interval(Duration::from_secs(botsmith_jaga_grup::SAPUAN_DETIK));
            loop {
                interval.tick().await;
                let gerbang = GerbangSerenity::baru(Arc::clone(&http), Handle::current());
                if let Err(galat) = botsmith_jaga_grup::nonaktifkan_kedaluwarsa(
                    &gerbang,
                    &simpanan_sapu,
                    botsmith_jaga_grup::waktu_sekarang(),
                ) {
                    eprintln!("{galat}");
                }
            }
        });

        if let Err(e) = client.start().await {
            let galat = KodeError::dari_detail(
                "bot-jaga-grup",
                "E-0002",
                "Klien Discord berhenti",
                format!("{e}"),
            );
            eprintln!("{galat}");
            std::process::exit(1);
        }
    }
}

#[cfg(any(feature = "dasar", feature = "jaga-grup"))]
fn main() {
    bot::jalankan();
}

#[cfg(not(any(feature = "dasar", feature = "jaga-grup")))]
fn main() {
    println!("BotSmith bot-jaga-grup: tidak ada balok aktif");
}
