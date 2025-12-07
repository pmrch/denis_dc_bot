use super::ehandler_imports::*;

pub async fn event_handler(
    ctx: &Context,
    event: &FullEvent,
    _framework: FrameworkContext<'_>,
    data: &Data,
) -> Result<()> {
    match event {
        FullEvent::VoiceStateUpdate { old, new } => {
            // Fetch the user object from Discord API
            let user: User = new.user_id.to_user(ctx.http()).await?;

            match old {
                // OLD STATE EXISTS: User was already tracked in Serenity's cache
                // This means they either:
                // 1. Moved to a different voice channel (old channel -> new channel)
                // 2. Left voice entirely (old channel -> None)
                Some(voice_state) => {
                    let name: &str = user.name.as_str();
                    let id: u64 = user.id.get();

                    // Check if user is still in A voice channel
                    if let Some(_new_channel) = new.channel_id {
                        // USER MOVED: They went from one channel to another
                        // Keep their timer running - no DB save needed yet
                        tracing::info!("User {name} has moved to a new voice channel");

                        // Save to DB and start timer for new channel
                        if let Some((_, user_moved)) = data.user_data.remove(&id) {
                            let now: NaiveDateTime = Local::now().naive_local();
                            let diff: i64 = (now - user_moved).num_seconds();
                            let chid: u64 = voice_state.channel_id.unwrap().get();

                            let db = data.db.write().await;
                            db.upsert(id, user.name, chid, diff).await?;
                            drop(db);
                        } else {
                            tracing::error!(
                                "remove() returned None, user wasn't tracked (shouldn't happen with correct logic)"
                            );
                        }

                        let now: NaiveDateTime = Local::now().naive_local();
                        data.user_data.insert(id, now);
                        tracing::info!("Inserted new join {} | {:?}", id, now);
                    } else {
                        // USER LEFT: They disconnected from voice entirely
                        tracing::info!("User {name} has left the voice channel");

                        // Remove their timer from tracking and get the start time
                        if let Some((_, user_joined)) = data.user_data.remove(&id) {
                            // Get the channel they left from (stored in old state)
                            if let Some(chid) = voice_state.channel_id {
                                // Calculate how long they were in voice
                                let diff = Local::now().naive_local() - user_joined;
                                let db = data.db.write().await;

                                // Save or update their total hours in the database
                                db.upsert(id, name.to_string(), chid.get(), diff.num_seconds())
                                    .await?;
                                drop(db);
                            }
                        } else {
                            tracing::error!(
                                "remove() returned None, user wasn't tracked (shouldn't happen with correct logic)"
                            );
                        }
                        // If remove() returned None, user wasn't tracked (shouldn't happen with correct logic)
                    }
                }

                // NO OLD STATE: Serenity's cache had no previous state for this user
                // This happens when:
                // 1. User genuinely just joined voice
                // 2. Bot just started and cache is empty (edge case)
                None => {
                    let name: &str = user.name.as_str();
                    let id: u64 = user.id.get();

                    // Check where the user is NOW in the new state
                    if let Some(channel_id) = new.channel_id {
                        // USER JOINED: They're currently in a voice channel
                        // Start tracking their session by storing the join timestamp
                        tracing::info!("User {name} has joined a voice channel {channel_id}");

                        let now: NaiveDateTime = Local::now().naive_local();
                        data.user_data.insert(id, now);
                    } else {
                        // EDGE CASE: User left but we never saw them join
                        // This happens when the bot starts while user is leaving
                        // No timer to save, so we just log and ignore
                        tracing::warn!("User {name} left voice, but we never tracked their join");
                    }
                }
            }
        }
        _ => {}
    }

    Ok(())
}
