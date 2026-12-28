use serenity::model::id::UserId as DiscordUserId;

use crate::{database::Database, error::Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, sqlx::Type)]
#[sqlx(transparent)]
pub struct UserId(i64);

impl From<DiscordUserId> for UserId {
    fn from(id: DiscordUserId) -> Self {
        Self(id.into())
    }
}

impl From<UserId> for i64 {
    fn from(id: UserId) -> Self {
        id.0
    }
}

impl From<UserId> for DiscordUserId {
    fn from(id: UserId) -> Self {
        DiscordUserId::new(id.0 as u64)
    }
}

impl Database {
    pub async fn upsert_user<U>(&self, user_id: U, username: &str) -> Result<()>
    where
        U: Into<UserId>,
    {
        let user_id = i64::from(user_id.into());

        sqlx::query!(
            r#"
            INSERT INTO users (user_id, username)
            VALUES ($1, $2)
            ON CONFLICT (user_id) DO UPDATE
               SET username = EXCLUDED.username,
                    updated_at = NOW()
            "#,
            user_id,
            username
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn delete_user<U>(&self, user_id: U) -> Result<bool>
    where
        U: Into<UserId>,
    {
        let user_id = i64::from(user_id.into());

        let result = sqlx::query!("DELETE FROM users WHERE user_id = $1", user_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}
