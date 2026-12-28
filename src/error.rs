pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Failed to find environment variable: {0}")]
    EnvVar(#[from] std::env::VarError),

    #[error("Failed to load the config: {0}")]
    Config(#[from] config::ConfigError),

    #[error("Serenity error: {0}")]
    Serenity(#[from] Box<serenity::Error>),

    #[error("Database error: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("Migration failed: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    #[error("Failed to set global default tracing subscriber: {0}")]
    SetGlobalDefault(#[from] tracing::subscriber::SetGlobalDefaultError),

    #[error("Job scheduler error: {0}")]
    JobScheduler(#[from] tokio_cron_scheduler::JobSchedulerError),

    #[cfg(feature = "wrap")]
    #[error(transparent)]
    Template(#[from] askama::Error),

    #[cfg(feature = "wrap")]
    #[error(transparent)]
    Svg(#[from] resvg::usvg::Error),

    #[cfg(feature = "wrap")]
    #[error("could not create the wrap image: {0}")]
    Image(String),

    #[cfg(feature = "wrap")]
    #[error(transparent)]
    Join(#[from] tokio::task::JoinError),
}

impl From<serenity::Error> for Error {
    fn from(err: serenity::Error) -> Self {
        Error::Serenity(Box::new(err))
    }
}
