#[allow(clippy::wildcard_imports)]
use super::*;

fn create_today_appender(directory: impl AsRef<Path>) -> Result<RollingFileAppender> {
    let dir: &Path = directory.as_ref();
    if !dir.exists() {
        std::fs::create_dir_all(dir)?;
    }

    let current_date: DateTime<Local> = chrono::Local::now();
    let naive_date: NaiveDate = current_date.date_naive();

    let filename: String = format!(
        "bot_{}-{}-{}.log",
        naive_date.year(),
        naive_date.month(),
        naive_date.day()
    );

    Ok(never(directory, filename))
}

/// Takes `directory` as argument and set up global logger
///
/// # Errors
///
/// - Returns `std::io::Error` if creating missing directory failed
/// - Returns `tracing::subscriber::SetGlobalDefaultError` if failed to
///   set our custom rules for global logger
pub fn setup_logger(directory: impl AsRef<Path>) -> Result<()> {
    // Set up logging to console
    let (console_writer, cguard) = non_blocking(std::io::stdout());
    std::mem::forget(cguard);

    let console_layer = layer()
        .with_ansi(true)
        .with_file(true)
        .with_level(true)
        .with_line_number(true)
        .pretty()
        .with_writer(console_writer);

    // Set up logging to file
    let today_appender: RollingFileAppender = create_today_appender(directory)?;
    let (file_writer, fguard) = non_blocking(today_appender);
    std::mem::forget(fguard);

    let file_layer = layer()
        .with_ansi(false)
        .with_file(true)
        .with_level(true)
        .with_line_number(true)
        .pretty()
        .with_writer(file_writer);

    let env_filter: EnvFilter =
        EnvFilter::from_default_env().add_directive(LevelFilter::INFO.into());

    let sub = Registry::default()
        .with(file_layer)
        .with(console_layer)
        .with(env_filter);

    Ok(tracing::subscriber::set_global_default(sub)?)
}
