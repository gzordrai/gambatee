use std::{collections::HashMap, sync::Arc, time::Instant};

use serenity::all::{User, UserId};
use tokio::sync::Mutex;
use tracing::{info, warn};

use crate::{database::Database, error::Result};

type Sessions = HashMap<UserId, Instant>;

#[derive(Clone)]
pub struct VoiceSessions {
    database: Database,
    sessions: Arc<Mutex<Sessions>>,
}

impl VoiceSessions {
    pub fn new(database: Database) -> Self {
        Self {
            database,
            sessions: Arc::default(),
        }
    }

    pub async fn start(&self, user_id: UserId) {
        info!("New voice session started for user {user_id}");

        self.sessions.lock().await.insert(user_id, Instant::now());
    }

    pub async fn end(&self, user: &User) -> Result<()> {
        let Some(joined_at) = self.sessions.lock().await.remove(&user.id) else {
            warn!(
                "User {} ({}) left without an active session",
                user.name, user.id
            );

            return Ok(());
        };

        let duration = joined_at.elapsed();

        self.database.upsert_user(user.id, &user.name).await?;
        self.database.add_voice_session(user.id, duration).await?;

        info!(
            "Saved {}s voice session for {}",
            duration.as_secs(),
            user.name
        );

        Ok(())
    }
}
