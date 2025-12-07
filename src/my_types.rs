use std::sync::Arc;

use chrono::NaiveDateTime;
use dashmap::DashMap;
use tokio::sync::RwLock;

use crate::database_management::db_core::SQLiteDatabase;

pub type Result<T> = std::result::Result<T, anyhow::Error>;
pub type Context<'a> = poise::Context<'a, Data, anyhow::Error>;

pub type FrameworkContext<'a> = poise::FrameworkContext<'a, Data, anyhow::Error>;
pub type Framework = poise::Framework<Data, anyhow::Error>;
pub type FrameworkError<'a> = poise::FrameworkError<'a, Data, anyhow::Error>;
pub type FrameworkOptions = poise::FrameworkOptions<Data, anyhow::Error>;

#[derive(Clone)]
pub struct Data {
    pub user_data: DashMap<u64, NaiveDateTime>,
    pub db: Arc<RwLock<SQLiteDatabase>>,
}
