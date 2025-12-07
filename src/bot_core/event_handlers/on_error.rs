use super::error_handler_imports::*;

pub async fn on_error(error: FrameworkError<'_>) {
    match error {
        FrameworkError::Command { error, ctx, .. } => {
            match snd_msg_eph(ctx, format!("{error}")).await {
                Ok(()) => {
                    tracing::info!("Handled error and informed user about it");
                    tracing::error!("Error: {error}");
                }
                Err(e) => {
                    tracing::error!("Yes, unironically the error handler yielded an Error: {e}");
                }
            }
        }
        _ => {}
    }
}
