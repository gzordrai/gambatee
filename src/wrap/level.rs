use serde::Deserialize;

use crate::wrap::rarity::Rarity;

const PROGRESS_WIDTH: i64 = 720;

#[derive(Clone, Debug, Deserialize)]
pub struct Title {
    pub hours: i64,
    pub rarity: Rarity,
    pub line1: String,
    pub line2: String,
}

#[derive(Debug)]
pub struct Level<'a> {
    pub title: &'a Title,
    pub next: Option<&'a Title>,
    hours: i64,
}

impl<'a> Level<'a> {
    pub fn find(titles: &'a [Title], hours: i64) -> Option<Self> {
        let title = titles
            .iter()
            .filter(|title| title.hours <= hours)
            .max_by_key(|title| title.hours)?;

        let next = titles
            .iter()
            .filter(|title| title.hours > hours)
            .min_by_key(|title| title.hours);

        Some(Self { title, next, hours })
    }

    pub fn progress_width(&self) -> i64 {
        self.next.map_or(PROGRESS_WIDTH, |next| {
            let done = self.hours - self.title.hours;
            let total = next.hours - self.title.hours;

            PROGRESS_WIDTH * done / total
        })
    }

    pub fn hours_until(&self, title: &Title) -> i64 {
        title.hours - self.hours
    }
}
