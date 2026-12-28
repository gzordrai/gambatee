use poise::FrameworkContext;
use serenity::client::FullEvent;

use crate::{
    config::Config,
    database::Database,
    error::{Error, Result},
    handlers::voice_state_update::voice_state_update,
    sessions::VoiceSessions,
};

pub mod voice_state_update;

pub struct Data {
    pub config: Config,
    pub database: Database,
    pub sessions: VoiceSessions,
}

impl Data {
    pub fn new(config: Config, database: Database, sessions: VoiceSessions) -> Self {
        Self {
            config,
            database,
            sessions,
        }
    }
}

pub async fn handle_event(
    framework: FrameworkContext<'_, Data, Error>,
    event: &FullEvent,
) -> Result<()> {
    let ctx = framework.serenity_context;
    let data = framework.user_data;

    if let FullEvent::VoiceStateUpdate { old, new } = event {
        voice_state_update(ctx, data, old.as_ref(), new).await?;
    }

    Ok(())
}
