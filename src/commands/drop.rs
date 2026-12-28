use poise::CreateReply;
use serenity::all::CreateEmbed;

use crate::{commands::Context, error::Result};

#[poise::command(slash_command, ephemeral)]
pub async fn drop(ctx: Context<'_>) -> Result<()> {
    let config = &ctx.data().config;
    let rates = &config.drop_rates;
    let channels = &config.channels;

    let rarities = [
        (
            "Légendaire",
            rates.legendary,
            &channels.legendary,
            0xF1C40F_u32,
        ),
        ("Épique", rates.epic, &channels.epic, 0x9B59B6),
        ("Rare", rates.rare, &channels.rare, 0x3498DB),
        ("Commun", rates.common, &channels.common, 0x95A5A6),
    ];

    let mut reply = CreateReply::default();

    for (name, rate, channels, color) in rarities {
        let embed = CreateEmbed::new()
            .title(format!("{name} - {rate} %"))
            .description(channels.join("\n"))
            .color(color);

        reply = reply.embed(embed);
    }

    ctx.send(reply).await?;

    Ok(())
}
