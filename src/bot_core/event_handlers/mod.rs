pub mod event_handler;
pub mod on_error;

mod ehandler_imports {
    pub use crate::my_types::{Data, FrameworkContext, Result};

    pub use chrono::*;
    pub use poise::serenity_prelude::{CacheHttp, Context, FullEvent, User};
}

mod error_handler_imports {
    pub use crate::my_types::FrameworkError;
    pub use crate::utils::send_msg::snd_msg_eph;
}
