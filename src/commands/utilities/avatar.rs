use crate::{Context, Error};
use poise::serenity_prelude::{Member, User};

/// Shows the avatar of the specified user or the caller
#[poise::command(
    slash_command,
    prefix_command,
    required_bot_permissions = "SEND_MESSAGES | EMBED_LINKS"
)]
pub async fn avatar(
    ctx: Context<'_>,
    user: Option<User>,
    global: Option<bool>,
) -> Result<(), Error> {
    let user = user.as_ref().unwrap_or(ctx.author());
    let global = global.unwrap_or_default();

    let avatar_url = {
        match ctx.guild_id().unwrap().member(&ctx, user.id).await {
            Ok(member) if !global => guild_avatar_url(&member),
            _ => global_avatar_url(user),
        }
    };

    ctx.reply(avatar_url).await?;
    Ok(())
}

fn global_avatar_url(user: &User) -> String {
    user.avatar_url().unwrap_or(user.default_avatar_url())
}

fn guild_avatar_url(member: &Member) -> String {
    member
        .avatar_url()
        .unwrap_or(global_avatar_url(&member.user))
}
