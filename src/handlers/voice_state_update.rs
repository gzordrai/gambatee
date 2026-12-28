use serenity::all::{ChannelId, ChannelType, Context, CreateChannel, VoiceState};
use tracing::{error, warn};

use crate::{config::Config, error::Result, handlers::Data};

const DEFAULT_CHANNEL_NAME: &str = "channel";

pub async fn voice_state_update(
    ctx: &Context,
    data: &Data,
    old: Option<&VoiceState>,
    new: &VoiceState,
) -> Result<()> {
    let old_channel = old.and_then(|state| state.channel_id);
    let new_channel = new.channel_id;

    if old_channel == new_channel {
        return Ok(());
    }

    let generator = &data.config.generator;
    let is_tracked =
        |channel: Option<ChannelId>| channel.is_some_and(|id| id != generator.afk_channel_id);

    match (is_tracked(old_channel), is_tracked(new_channel)) {
        (false, true) => data.sessions.start(new.user_id).await,
        (true, false) => {
            if let Some(member) = &new.member
                && let Err(e) = data.sessions.end(&member.user).await
            {
                error!("Could not save voice session: {e}");
            }
        }
        _ => {}
    }

    if let Some(channel_id) = old_channel
        && let Err(e) = delete_if_empty(ctx, &data.config, channel_id).await
    {
        warn!("Could not clean up channel {channel_id}: {e}");
    }

    if new_channel == Some(generator.channel_id) {
        create_channel(ctx, &data.config, new).await?;
    }

    Ok(())
}

async fn delete_if_empty(ctx: &Context, config: &Config, channel_id: ChannelId) -> Result<()> {
    let generator = &config.generator;

    if channel_id == generator.channel_id || channel_id == generator.afk_channel_id {
        return Ok(());
    }

    let Some(channel) = channel_id.to_channel(ctx).await?.guild() else {
        return Ok(());
    };

    if channel.parent_id == Some(generator.parent_id) && channel.members(ctx)?.is_empty() {
        channel_id.delete(ctx).await?;
    }

    Ok(())
}

async fn create_channel(ctx: &Context, config: &Config, state: &VoiceState) -> Result<()> {
    let Some(guild_id) = state.guild_id else {
        return Ok(());
    };

    let name = config
        .drop_rates
        .get_random_drop(&config.channels)
        .map_or(DEFAULT_CHANNEL_NAME, |s| s.as_str());

    let builder = CreateChannel::new(name)
        .category(config.generator.parent_id)
        .kind(ChannelType::Voice);

    let channel = guild_id.create_channel(ctx, builder).await?;

    if let Err(e) = guild_id.move_member(ctx, state.user_id, channel.id).await {
        channel.delete(ctx).await?;

        return Err(e.into());
    }

    Ok(())
}
