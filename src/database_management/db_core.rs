use super::*;

pub struct SQLiteDatabase {
    connection: RwLock<Connection>,
}

impl SQLiteDatabase {
    #[must_use]
    pub async fn new(db_path: impl AsRef<std::path::Path>) -> Result<Self> {
        let conn: Connection = Connection::open(db_path.as_ref().join("database.sqlite")).await?;

        Ok(Self {
            connection: RwLock::new(conn),
        })
    }

    pub async fn get_user_voice_stats(&self, uid: u64) -> Result<Vec<(u64, f32)>> {
        let conn: RwLockReadGuard<'_, Connection> = self.connection.read().await;
        let stats: Vec<(u64, f32)> = conn
            .call(move |conn| {
                let mut stmt = conn
                    .prepare("SELECT channel_id, total_hours FROM user_stats WHERE user_id = ?1")?;

                let rows: Vec<(u64, f32)> = stmt
                    .query_map([uid], |row| {
                        Ok((row.get::<_, u64>(0)?, row.get::<_, f32>(1)?))
                    })?
                    .filter_map(|item| item.ok())
                    .collect::<Vec<_>>();

                Ok::<_, rusqlite::Error>(rows)
            })
            .await?;

        Ok(stats)
    }

    pub async fn upsert(
        &self,
        uid: u64,
        uname: String,
        chid: u64,
        thours_in_sec: i64,
    ) -> Result<()> {
        let conn: RwLockWriteGuard<'_, Connection> = self.connection.write().await;
        let thours: f32 = thours_in_sec as f32 / 3600.0f32;

        conn.call(move |conn| {
            conn.execute(
                "INSERT INTO user_stats (user_id, user_name, channel_id, total_hours)
                VALUES (?1, ?2, ?3, ?4)
                ON CONFLICT(user_id, channel_id)
                DO UPDATE SET
                    total_hours = total_hours + excluded.total_hours,
                    user_name = excluded.user_name",
                params![uid, uname, chid, thours],
            )
        })
        .await?;

        tracing::info!(
            "Inserted the following into the DB: {uid} | {} | {chid} | {thours}",
            &uid
        );
        Ok(())
    }

    #[must_use]
    pub async fn init(self) -> Result<Self> {
        self.create_tables().await?;
        Ok(self)
    }

    async fn create_tables(&self) -> Result<()> {
        let conn: RwLockWriteGuard<'_, Connection> = self.connection.write().await;
        conn.call(|conn| {
            conn.execute_batch(
                "
                CREATE TABLE IF NOT EXISTS user_stats (
                    user_id INTEGER NOT NULL,
                    user_name TEXT NOT NULL,
                    channel_id INTEGER NOT NULL,
                    total_hours DECIMAL(2, 1) NOT NULL DEFAULT 0.0,
                    PRIMARY KEY (user_id, channel_id)
                )
                ",
            )
        })
        .await?;

        Ok(())
    }
}
