use config::File;
use rand::{Rng, seq::IndexedRandom};
use serde::Deserialize;
use serenity::all::ChannelId;

use crate::error::Result;
#[cfg(feature = "wrap")]
use crate::wrap::WrapConfig;

type Names = Vec<String>;

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    pub generator: Generator,
    pub stats: Stats,
    pub drop_rates: DropRates,
    pub channels: Channels,
    #[cfg(feature = "wrap")]
    pub wrap: WrapConfig,
}

impl Config {
    pub fn load(path: &str) -> Result<Self> {
        let config = config::Config::builder()
            .add_source(File::with_name(path))
            .build()?
            .try_deserialize()?;

        Ok(config)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Stats {
    pub channel_id: ChannelId,
    pub weekly_schedule: String,
    pub monthly_schedule: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Generator {
    pub channel_id: ChannelId,
    pub parent_id: ChannelId,
    pub afk_channel_id: ChannelId,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DropRates {
    pub common: f32,
    pub rare: f32,
    pub epic: f32,
    pub legendary: f32,
}

impl DropRates {
    pub fn get_random_drop<'a>(&self, channels: &'a Channels) -> Option<&'a String> {
        let mut rng = rand::rng();
        let num: f32 = rng.random_range(0.0..100.0);

        if num < self.common {
            channels.common.choose(&mut rng)
        } else if num < self.common + self.rare {
            channels.rare.choose(&mut rng)
        } else if num < self.common + self.rare + self.epic {
            channels.epic.choose(&mut rng)
        } else if num < self.common + self.rare + self.epic + self.legendary {
            channels.legendary.choose(&mut rng)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Channels {
    pub common: Names,
    pub rare: Names,
    pub epic: Names,
    pub legendary: Names,
}
