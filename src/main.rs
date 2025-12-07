pub mod bot_core;
pub mod database_management;
pub mod my_types;
pub mod prelude;
pub mod utils;

use std::env;

use crate::prelude::{create, setup_logger};

#[tokio::main]
async fn main() -> my_types::Result<()> {
    if let Ok(_) = dotenv::dotenv() {
        println!("Successfully loaded environment variables");
    } else {
        eprintln!("Failed to load environment variables");
        return Ok(());
    }

    setup_logger("logs")?;

    let (token, guild_id) = (env::var("DISCORD_TOKEN")?, env::var("GUILD_ID")?);
    let intents: poise::serenity_prelude::GatewayIntents = prelude::GatewayIntents::all();
    let db_path = std::path::Path::new("db");

    let mut client: poise::serenity_prelude::Client =
        create(token, guild_id, intents, db_path.to_path_buf()).await?;

    client.start().await?;
    Ok(())
}
