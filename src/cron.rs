use std::sync::Arc;

use serenity::{
    all::{CreateEmbed, CreateMessage, Http},
    builder::CreateEmbedFooter,
    model::id::ChannelId,
};
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::error;

use crate::{
    config::Stats,
    database::{Database, StatsPeriod, UserStats},
    error::Result,
};

const STAT_LIMIT: i64 = 10;
const STATS_IMAGE: &str = "https://cdn.ronalbathrooms.com/assets_thumbnails/Magazine/2021/19008/image-thumb__19008__magazine-details-hero-img/378_high.avif";

pub async fn start(http: Arc<Http>, config: Stats, database: Database) -> Result<Cron> {
    let weekly = StatsJob::new(http, database, config.channel_id);
    let monthly = weekly.clone();

    Cron::new()
        .await?
        .job(&config.weekly_schedule, move || {
            weekly.clone().send(StatsPeriod::Weekly)
        })
        .await?
        .job(&config.monthly_schedule, move || {
            monthly.clone().send(StatsPeriod::Monthly)
        })
        .await?
        .start()
        .await
}

#[derive(Clone)]
struct StatsJob {
    http: Arc<Http>,
    database: Database,
    channel_id: ChannelId,
}

impl StatsJob {
    pub fn new(http: Arc<Http>, database: Database, channel_id: ChannelId) -> Self {
        Self {
            http,
            database,
            channel_id,
        }
    }

    pub async fn send(self, period: StatsPeriod) -> Result<()> {
        let stats = self.database.get_stats(period, STAT_LIMIT).await?;
        let builder = CreateMessage::new().embed(create_stats_embed(period, &stats));

        self.channel_id.send_message(&self.http, builder).await?;

        Ok(())
    }
}

pub struct Cron(JobScheduler);

impl Cron {
    pub async fn new() -> Result<Self> {
        let scheduler = JobScheduler::new().await?;

        Ok(Self(scheduler))
    }

    pub async fn job<F, Fut>(self, schedule: &str, task: F) -> Result<Self>
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<()>> + Send + 'static,
    {
        let job = Job::new_async(schedule, move |_id, _scheduler| {
            let future = task();

            Box::pin(async move {
                if let Err(e) = future.await {
                    error!("Cron job failed: {e}");
                }
            })
        })?;

        self.0.add(job).await?;

        Ok(self)
    }

    pub async fn start(self) -> Result<Self> {
        self.0.start().await?;

        Ok(self)
    }
}

fn create_stats_embed(period: StatsPeriod, users: &[UserStats]) -> CreateEmbed {
    let title = match period {
        StatsPeriod::Weekly => "Les puants de la semaine",
        StatsPeriod::Monthly => "Les puants du mois",
    };

    let description = if users.is_empty() {
        "Aucune statistique disponible"
    } else {
        "C'est l'heure de prendre la douche :"
    };

    let fields = users.iter().enumerate().map(|(i, stat)| {
        (
            format!("{} - {}", i + 1, stat.username),
            format!(
                "{:.1}h - {} sessions ({:.1}h en moyenne)",
                stat.total_hours, stat.total_sessions, stat.avg_hours_per_session
            ),
            false,
        )
    });

    CreateEmbed::new()
        .title(title)
        .description(description)
        .color(0x5865F2)
        .image(STATS_IMAGE)
        .fields(fields)
        .footer(CreateEmbedFooter::new(
            "GDPR: You can request deletion of your data at any time using /delete.",
        ))
}
