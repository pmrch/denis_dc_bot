use super::*;

#[allow(dead_code)]
fn id_to_channel(id: u64, guild: &Guild) -> Option<&GuildChannel> {
    let channels = &guild.channels;
    let res: Option<&GuildChannel> = channels.get(&ChannelId::new(id));

    if let Some(gchannel) = res {
        Some(gchannel)
    } else {
        tracing::error!("FUCK, YOU ARE STUPID");
        None
    }
}

#[cmd(slash_command, guild_only)]
pub async fn voice_stats(ctx: Context<'_>, _target: Option<u64>) -> Result<()> {
    let user: &User = ctx.author();
    let data: &Data = ctx.data();

    let target: &User = if let Some(tg) = _target {
        &UserId::new(tg).to_user(ctx.http()).await?
    } else {
        user
    };

    let db: RwLockReadGuard<'_, SQLiteDatabase> = data.db.read().await;
    let stats: Vec<(u64, f32)> = db.get_user_voice_stats(user.id.get()).await?;
    drop(db);

    if stats.is_empty() {
        if let Some(tuid) = _target {
            let target: UserId = UserId::new(tuid);
            snd_msg_eph(
                ctx,
                format!("No voice stats recorded for {} yet", target.mention()),
            )
            .await?;
        } else {
            snd_msg_eph(ctx, "No voice stats  recorded for you yet").await?;
        }
    }

    let guild: Guild = ctx
        .guild()
        .ok_or(anyhow!("Failed to get guild from ctx"))?
        .clone();

    let mut mapping: Vec<(&GuildChannel, f32)> = Vec::new();
    for (k, v) in stats {
        if let Some(gchannel) = id_to_channel(k, &guild) {
            mapping.push((gchannel, v));
        }
    }

    let mut fields: Vec<(String, String, bool)> = Vec::new();
    let mut total_hours: f32 = 0.0f32;
    for (ch, hours) in mapping {
        total_hours += hours;
        let channel_mention: Mention = ch.mention();

        fields.push((
            format!("Voice Channel {}", channel_mention),
            format!("{:.2} hours spent here this month", hours),
            false,
        ));
    }

    let footer: CreateEmbedFooter = CreateEmbedFooter::new(format!(
        "Total time spent in voice channels: {total_hours:.2} hours"
    ));

    let embed: CreateEmbed = CreateEmbed::new()
        .title(format!("🎙️ Voice Stats for {}", target.name))
        .color(0x00ffcc)
        .thumbnail(target.face())
        .fields(fields)
        .footer(footer)
        .timestamp(chrono::Utc::now());

    ctx.send(
        CreateReply::default()
            .embed(embed)
            .content(format!("Here are {}'s voice stats:", target.mention())),
    )
    .await?;

    Ok(())
}
