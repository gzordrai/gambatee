use std::time::Duration;

use poise::CreateReply;
use serenity::all::{
    ButtonStyle, ComponentInteractionCollector, CreateActionRow, CreateButton,
    CreateInteractionResponse, CreateInteractionResponseMessage,
};

use crate::{commands::Context, error::Result};

#[poise::command(slash_command, ephemeral)]
pub async fn delete(ctx: Context<'_>) -> Result<()> {
    let id = ctx.id().to_string();
    let confirm_id = format!("{id}-confirm");
    let cancel_id = format!("{id}-cancel");

    let buttons = CreateActionRow::Buttons(vec![
        CreateButton::new(&confirm_id)
            .label("Supprimer")
            .style(ButtonStyle::Danger),
        CreateButton::new(&cancel_id)
            .label("Annuler")
            .style(ButtonStyle::Secondary),
    ]);

    let reply = ctx
        .send(
            CreateReply::default()
                .content("Supprimer toutes tes données ? C'est définitif.")
                .components(vec![buttons]),
        )
        .await?;

    let Some(press) = ComponentInteractionCollector::new(ctx)
        .filter(move |press| press.data.custom_id.starts_with(&id))
        .timeout(Duration::from_secs(60))
        .await
    else {
        let expired = CreateReply::default()
            .content("Temps écoulé, rien n'a été supprimé.")
            .components(vec![]);
        reply.edit(ctx, expired).await?;

        return Ok(());
    };

    let content = if press.data.custom_id == confirm_id {
        let user = ctx.author();
        let data = ctx.data();

        data.sessions.end(user).await?;
        data.database.delete_user(user.id).await?;

        "Tes données ont été supprimées."
    } else {
        "Suppression annulée."
    };

    let message = CreateInteractionResponseMessage::new()
        .content(content)
        .components(vec![]);

    press
        .create_response(
            ctx.http(),
            CreateInteractionResponse::UpdateMessage(message),
        )
        .await?;

    Ok(())
}
