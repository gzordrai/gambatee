#[cfg(feature = "wrap")]
use poise::CreateReply;
#[cfg(feature = "wrap")]
use serenity::builder::CreateAttachment;

use crate::{error::Error, handlers::Data};
#[cfg(feature = "wrap")]
use crate::{error::Result, wrap::Card};

type Context<'a> = poise::Context<'a, Data, Error>;

#[cfg(feature = "wrap")]
#[poise::command(slash_command)]
pub async fn wrap(ctx: Context<'_>) -> Result<()> {
    ctx.defer().await?;

    let data = ctx.data();
    let user = ctx.author();
    let settings = &data.config.wrap;

    let Some(wrap) = data.database.get_wrap(user.id, settings.year).await? else {
        ctx.say("Aucune session vocale cette année.").await?;
        return Ok(());
    };

    let url = user.static_face().replace(".webp", ".png");
    let avatar = CreateAttachment::url(ctx.http(), &url).await?.data;
    let png = Card::new(&data.config.wrap, &wrap, &avatar)
        .to_png()
        .await?;

    ctx.send(CreateReply::default().attachment(CreateAttachment::bytes(png, "wrap.png")))
        .await?;

    Ok(())
}
