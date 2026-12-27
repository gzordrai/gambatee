use std::str::FromStr;

use serenity::Client;
use serenity::all::GatewayIntents;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

use crate::{
    config::Config, cron::setup_scheduler, database::Database, error::Result, handlers::Handler,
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
    let voice_sessions = VoiceSessions::new(database.clone());

    let mut client = Client::builder(&token, intents)
        .event_handler(Handler::new(voice_sessions.clone()))
        .await?;

    let http = client.http.clone();

    init_voice_session(&client, &config).await;

    let scheduler = setup_scheduler(http, config.stats, database).await?;

    scheduler.start().await?;
    client.start().await?;

    Ok(())
}

async fn init_voice_session(client: &Client, config: &Config) {
    let mut data = client.data.write().await;

    data.insert::<Config>(config.clone());
}
