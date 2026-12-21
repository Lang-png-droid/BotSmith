//! Titik masuk bot contoh. Tanpa fitur, tidak ada balok yang aktif.

#[cfg(feature = "dasar")]
mod bot {
    use std::io::Write;
    use std::sync::Arc;

    use botsmith_inti::{GalatGerbang, GerbangDiscord, Kartu, KodeError};
    use serenity::all::{
        ChannelId, Client, Context, CreateEmbed, CreateEmbedFooter, CreateMessage, EventHandler,
        GatewayIntents, Message,
    };
    use serenity::http::Http;
    use serenity::model::colour::Colour;
    use tokio::runtime::Handle;

    pub const PENANDA_SIAP: &str = "BOTSMITH_SIAP";
    pub const PENANDA_UJI: &str = "BOTSMITH_UJI_OK";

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

    impl GerbangDiscord for GerbangSerenity {
        fn kirim(&self, kanal: &str, kartu: &Kartu) -> Result<String, GalatGerbang> {
            let kanal_id: ChannelId = kanal.parse().map_err(|e| {
                let detail = format!("channel id tidak sah: {e}");
                GalatGerbang(KodeError::dari_detail(
                    "bot-pertama",
                    "E-0001",
                    "Gagal mengirim kartu",
                    detail,
                ))
            })?;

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

            let pesan = CreateMessage::new().embed(embed);
            let http = Arc::clone(&self.http);
            let hasil = tokio::task::block_in_place(|| {
                self.handle
                    .block_on(async move { kanal_id.send_message(&*http, pesan).await })
            });

            match hasil {
                Ok(msg) => Ok(msg.id.to_string()),
                Err(e) => Err(GalatGerbang(KodeError::dari_detail(
                    "bot-pertama",
                    "E-0001",
                    "Gagal mengirim kartu",
                    e.to_string(),
                ))),
            }
        }

        fn hapus_pesan(&self, _kanal: &str, _id_pesan: &str) -> Result<(), GalatGerbang> {
            Ok(())
        }
    }

    pub struct PenanganBot;

    #[serenity::async_trait]
    impl EventHandler for PenanganBot {
        async fn ready(&self, _ctx: Context, _data_about_bot: serenity::model::gateway::Ready) {
            let kartu_ok = botsmith_dasar::kartu_ping().validasi().is_ok()
                && botsmith_dasar::kartu_bantuan().validasi().is_ok();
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
            match botsmith_dasar::jalankan(&gerbang, &kanal, &msg.content) {
                Ok(botsmith_dasar::Hasil::Terkirim { .. })
                | Ok(botsmith_dasar::Hasil::TidakDikenal) => {}
                Err(galat) => eprintln!("{galat}"),
            }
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

        let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
        let mut client = match Client::builder(token, intents)
            .event_handler(PenanganBot)
            .await
        {
            Ok(c) => c,
            Err(e) => {
                let galat = KodeError::dari_detail(
                    "bot-pertama",
                    "E-0003",
                    "Gagal menyiapkan klien Discord",
                    format!("{e}"),
                );
                eprintln!("{galat}");
                std::process::exit(1);
            }
        };

        if let Err(e) = client.start().await {
            let galat = KodeError::dari_detail(
                "bot-pertama",
                "E-0002",
                "Klien Discord berhenti",
                format!("{e}"),
            );
            eprintln!("{galat}");
            std::process::exit(1);
        }
    }
}

#[cfg(feature = "dasar")]
fn main() {
    bot::jalankan();
}

#[cfg(not(feature = "dasar"))]
fn main() {
    println!("BotSmith bot-pertama: tidak ada balok aktif");
}
