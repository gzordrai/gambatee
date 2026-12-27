use std::str::FromStr;

use poise::{Framework, FrameworkOptions};
use serenity::Client;
use serenity::all::GatewayIntents;
use tracing::{Level, info};
use tracing_subscriber::FmtSubscriber;

use crate::{
    config::Config,
    cron::setup_scheduler,
    database::Database,
    error::Result,
    handlers::{Data, handle_event},
    sessions::VoiceSessions,
};

mod config;
mod cron;
mod database;
mod error;
mod handlers;
mod sessions;

const DEFAULT_CONFIG_PATH: &str = "/etc/gambatee/config.toml";

#[tokio::main]
async fn main() -> Result<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();

    tracing::subscriber::set_global_default(subscriber)?;

    let token = std::env::var("DISCORD_TOKEN")?;
    let url = std::env::var("DATABASE_URL")?;
    let config = Config::from_str(DEFAULT_CONFIG_PATH)?;
    let intents = GatewayIntents::GUILDS | GatewayIntents::GUILD_VOICE_STATES;
    let database = Database::connect(&url).await?;
    let sessions = VoiceSessions::new(database.clone());

    let cron_config = config.stats.clone();
    let cron_database = database.clone();

    let framework = Framework::builder()
        .options(FrameworkOptions {
            commands: vec![],
            event_handler: |ctx, event| Box::pin(handle_event(ctx, event)),
            ..Default::default()
        })
        .setup(move |ctx, ready, framework| {
            let config = config.clone();

            Box::pin(async move {
                info!("Logged in as {}", ready.user.name);

                poise::builtins::register_globally(ctx, &framework.options().commands).await?;

                Ok(Data::new(config, database.clone(), sessions))
            })
        })
        .build();

    let mut client = Client::builder(&token, intents)
        .framework(framework)
        .await?;

    let http = client.http.clone();
    let scheduler = setup_scheduler(http, cron_config, cron_database).await?;

    scheduler.start().await?;
    client.start().await?;

    Ok(())
}
