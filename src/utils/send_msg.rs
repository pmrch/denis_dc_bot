use poise::CreateReply;

use super::{Context, Result};

pub async fn snd_msg_eph(ctx: Context<'_>, msg: impl Into<String>) -> Result<()> {
    let reply: CreateReply = CreateReply {
        content: Some(msg.into()),
        ephemeral: Some(true),
        ..Default::default()
    };

    let _ = ctx.send(reply).await?;
    Ok(())
}
