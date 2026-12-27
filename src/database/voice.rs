use std::time::Duration;

use crate::{
    database::{Database, UserId},
    error::Result,
};

#[derive(Debug)]
pub struct UserStats {
    pub username: String,
    pub total_hours: f64,
    pub total_sessions: i64,
    pub avg_hours_per_session: f64,
}

#[derive(Debug, Clone, Copy)]
pub enum StatsPeriod {
    Weekly,
    Monthly,
}

impl StatsPeriod {
    fn as_str(self) -> &'static str {
        match self {
            Self::Weekly => "week",
            Self::Monthly => "month",
        }
    }
}

impl Database {
    pub async fn add_voice_session<U>(&self, user_id: U, duration: Duration) -> Result<()>
    where
        U: Into<UserId>,
    {
        let user_id = i64::from(user_id.into());
        let duration_secs = duration.as_secs() as i64;

        sqlx::query!(
            r#"
                INSERT INTO voice_sessions (user_id, duration_seconds, timestamp)
                VALUES ($1, $2, NOW())
                "#,
            user_id,
            duration_secs,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_stats(&self, period: StatsPeriod, limit: i64) -> Result<Vec<UserStats>> {
        let stats = sqlx::query_as!(
            UserStats,
            r#"
            SELECT
                u.username,
                (SUM(s.duration_seconds) / 3600.0)::double precision AS "total_hours!",
                COUNT(*) AS "total_sessions!",
                (AVG(s.duration_seconds) / 3600.0)::double precision AS "avg_hours_per_session!"
            FROM voice_sessions s
            JOIN users u ON u.user_id = s.user_id
            WHERE s.timestamp >= date_trunc($1, NOW())
            GROUP BY u.user_id, u.username
            ORDER BY SUM(s.duration_seconds) DESC
            LIMIT $2
            "#,
            period.as_str(),
            limit
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(stats)
    }
}
