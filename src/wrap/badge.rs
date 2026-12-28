use serde::Deserialize;

use crate::database::Wrap;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Badge {
    pub name: String,
    pub text: String,
    min_record_hours: Option<i64>,
    min_sessions: Option<i64>,
    max_average_minutes: Option<i64>,
    #[serde(default)]
    peak_hours: Vec<i32>,
}

impl Badge {
    pub fn matches(&self, wrap: &Wrap) -> bool {
        let average = wrap.total_seconds / wrap.sessions.max(1);

        self.min_record_hours
            .is_none_or(|hours| wrap.record_seconds >= hours * 3600)
            && self.min_sessions.is_none_or(|min| wrap.sessions >= min)
            && self
                .max_average_minutes
                .is_none_or(|minutes| average < minutes * 60)
            && (self.peak_hours.is_empty() || self.peak_hours.contains(&wrap.peak_hour))
    }
}
