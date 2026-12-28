use crate::{
    database::{Database, UserId},
    error::Result,
};

pub struct Wrap {
    pub username: String,
    pub total_seconds: i64,
    pub sessions: i64,
    pub rank: i64,
    pub record_seconds: i64,
    pub record_day: i32,
    pub record_month: i32,
    pub peak_hour: i32,
    pub weekly_wins: i64,
    pub monthly_wins: i64,
}

impl Database {
    pub async fn get_wrap<U>(&self, user_id: U, year: i32) -> Result<Option<Wrap>>
    where
        U: Into<UserId>,
    {
        let user_id = i64::from(user_id.into());

        let wrap = sqlx::query_file_as!(Wrap, "queries/wrap.sql", user_id, year)
            .fetch_optional(&self.pool)
            .await?;

        Ok(wrap)
    }
}
