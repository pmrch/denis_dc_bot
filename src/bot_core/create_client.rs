use tokio::sync::RwLock;

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::{
    bot_core::commands::voice_stats::voice_stats,
    database_management::db_core::SQLiteDatabase,
    prelude::{Arc, Data},
};

/// Creates Discord client using the Poise framework
///
/// # Errors
///
/// - Returns `ParseError` if can't convert string to
///   u64
/// - Returns `serenity::Error` if serenity fails to create
///   client
pub async fn create(
    token: impl Into<String>,
    gid: String,
    intents: serenity::GatewayIntents,
    db_path: std::path::PathBuf,
) -> Result<serenity::Client> {
    let framework = Framework::builder()
        .options(FrameworkOptions {
            commands: vec![voice_stats()],
            event_handler: |ctx, event, framework, data| {
                Box::pin(event_handler(ctx, event, framework, data))
            },
            on_error: |err| Box::pin(on_error(err)),
            ..Default::default()
        })
        .setup(|ctx, ready, framework| {
            Box::pin(async move {
                let commands: &Vec<poise::Command<Data, anyhow::Error>> =
                    &framework.options().commands;

                poise::builtins::register_in_guild(
                    Arc::clone(&ctx.http),
                    commands,
                    serenity::GuildId::new(gid.parse()?),
                )
                .await?;

                let user: serenity::CurrentUser = ready.user.clone();
                let final_string: String = if let Some(disc) = user.discriminator {
                    format!("{}#{disc}", user.name)
                } else {
                    user.name.clone()
                };

                tracing::info!("Successfully logged in as {}", final_string);
                tracing::info!(
                    "Successfully synced {} commands to the guild",
                    commands.len()
                );

                if !db_path.exists() {
                    tokio::fs::create_dir_all(&db_path).await?;
                }

                Ok(Data {
                    user_data: dashmap::DashMap::new(),
                    db: Arc::new(RwLock::new(
                        SQLiteDatabase::new(db_path).await?.init().await?,
                    )),
                })
            })
        })
        .build();

    Ok(serenity::Client::builder(token.into(), intents)
        .framework(framework)
        .await?)
}
