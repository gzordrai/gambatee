use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::error::Result;

mod user;
mod voice;
#[cfg(feature = "wrap")]
mod wrap;

pub use user::UserId;
pub use voice::{StatsPeriod, UserStats};
#[cfg(feature = "wrap")]
pub use wrap::Wrap;

#[derive(Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn connect(url: &str) -> Result<Self> {
        let pool = PgPoolOptions::new().connect(url).await?;

        sqlx::migrate!("./migrations").run(&pool).await?;

        Ok(Self { pool })
    }
}
