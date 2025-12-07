pub use std::sync::Arc;

pub use poise::serenity_prelude::GatewayIntents;

pub use crate::bot_core::create_client::create;
pub use crate::my_types::Data;
pub use crate::utils::logging::setup_logger;
pub use crate::utils::send_msg::snd_msg_eph;

pub mod voice_stats {
    pub use crate::my_types::{Context, Result};
}

pub use crate::bot_core::event_handler;
