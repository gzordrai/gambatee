use poise::{Framework, FrameworkOptions};
use serenity::{Client, all::GatewayIntents};
use tracing::{Level, info};

use crate::{
    config::Config,
    database::Database,
    error::Result,
    handlers::{Data, handle_event},
    sessions::VoiceSessions,
};

mod commands;
mod config;
mod cron;
mod database;
mod error;
mod handlers;
mod sessions;
#[cfg(feature = "wrap")]
mod wrap;

const DEFAULT_CONFIG_PATH: &str = "/etc/gambatee/config.toml";

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    let token = std::env::var("DISCORD_TOKEN")?;
    let url = std::env::var("DATABASE_URL")?;
    let config = Config::load(DEFAULT_CONFIG_PATH)?;
    let database = Database::connect(&url).await?;
    let sessions = VoiceSessions::new(database.clone());

    let cron_config = config.stats.clone();
    let cron_database = database.clone();

    let framework = Framework::builder()
        .options(FrameworkOptions {
            commands: vec![
                commands::info(),
                commands::drop(),
                commands::delete(),
                #[cfg(feature = "wrap")]
                commands::wrap(),
            ],
            event_handler: |framework, event| Box::pin(handle_event(framework, event)),
            ..Default::default()
        })
        .setup(move |ctx, ready, framework| {
            Box::pin(async move {
                info!("Logged in as {}", ready.user.name);

                poise::builtins::register_globally(ctx, &framework.options().commands).await?;

                Ok(Data::new(config, database, sessions))
            })
        })
        .build();

    let intents = GatewayIntents::GUILDS | GatewayIntents::GUILD_VOICE_STATES;
    let mut client = Client::builder(&token, intents)
        .framework(framework)
        .await?;

    let _cron = cron::start(client.http.clone(), cron_config, cron_database).await?;

    client.start().await?;

    Ok(())
}
