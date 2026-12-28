use poise::CreateReply;
use serenity::all::CreateEmbed;

use crate::{commands::Context, error::Result};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[poise::command(slash_command, ephemeral)]
pub async fn info(ctx: Context<'_>) -> Result<()> {
    let embed = CreateEmbed::new()
        .title("Gambatee")
        .description(
            "Compte le temps passé en vocal, pour savoir qui a le plus besoin d'une douche.",
        )
        .color(0x5865F2)
        .field("Version", VERSION, true)
        .field(
            "Données enregistrées",
            "- Ton identifiant et ton pseudo Discord\n\
         - La durée et la date de tes sessions vocales\n\n\
         Ni tes messages ni ta voix ne sont enregistrés.\n\
         Utilise `/delete` pour tout supprimer.",
            false,
        );

    ctx.send(CreateReply::default().embed(embed)).await?;

    Ok(())
}
