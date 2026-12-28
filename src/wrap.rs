use std::sync::LazyLock;

use askama::Template;
use base64::{Engine, engine::general_purpose::STANDARD};
use resvg::{
    tiny_skia,
    usvg::{self, FontdbResolver, fontdb},
};
use serde::Deserialize;

use crate::{
    database::Wrap,
    error::{Error, Result},
    wrap::format::{date, duration, sessions, thousands, username_size},
};

use self::{
    badge::Badge,
    level::{Level, Title},
    rarity::Rarity,
};

mod badge;
mod format;
mod level;
mod rarity;

const SCALE: f32 = 1.0;

static LOGO: LazyLock<String> = LazyLock::new(|| data_uri(include_bytes!("../assets/logo.png")));
static FONTS: LazyLock<FontdbResolver> = LazyLock::new(|| {
    FontdbResolver::new(|| {
        let mut fonts = fontdb::Database::new();

        fonts.load_font_data(include_bytes!("../assets/fonts/GrenzeGotisch-Bold.ttf").into());
        fonts.load_font_data(include_bytes!("../assets/fonts/AlegreyaSans-ExtraBold.ttf").into());
        fonts.load_font_data(include_bytes!("../assets/fonts/AlegreyaSans-Medium.ttf").into());
        fonts
            .load_font_data(include_bytes!("../assets/fonts/AlegreyaSans-MediumItalic.ttf").into());

        fonts
    })
});

#[derive(Clone, Debug, Deserialize)]
pub struct WrapConfig {
    pub year: i32,
    titles: Vec<Title>,
    badges: Vec<Badge>,
}

impl Wrap {
    pub fn hours(&self) -> i64 {
        self.total_seconds / 3600
    }

    pub fn hours_text(&self) -> String {
        thousands(self.hours())
    }

    pub fn sessions_text(&self) -> String {
        sessions(self.sessions)
    }

    pub fn record_text(&self) -> String {
        duration(self.record_seconds)
    }

    pub fn record_date_text(&self) -> String {
        date(self.record_day, self.record_month)
    }

    pub fn rank_suffix(&self) -> &'static str {
        if self.rank == 1 { "er" } else { "e" }
    }

    pub fn username_size(&self) -> usize {
        username_size(&self.username)
    }
}

#[derive(Template)]
#[template(path = "wrap.svg", escape = "html")]
pub struct Card<'a> {
    wrap: &'a Wrap,
    level: Option<Level<'a>>,
    badge: Option<&'a Badge>,
    avatar: String,
}

impl<'a> Card<'a> {
    pub fn new(config: &'a WrapConfig, wrap: &'a Wrap, avatar: &[u8]) -> Self {
        Self {
            wrap,
            level: Level::find(&config.titles, wrap.hours()),
            badge: config.badges.iter().find(|badge| badge.matches(wrap)),
            avatar: data_uri(avatar),
        }
    }

    fn logo(&self) -> &'static str {
        &LOGO
    }

    fn rarity(&self) -> Rarity {
        self.level
            .as_ref()
            .map(|level| level.title.rarity)
            .unwrap_or_default()
    }

    pub async fn to_png(&self) -> Result<Vec<u8>> {
        let svg = self.render()?;

        tokio::task::spawn_blocking(move || rasterize(&svg)).await?
    }
}

fn rasterize(svg: &str) -> Result<Vec<u8>> {
    for line in svg.lines().filter(|l| l.contains("progress")) {
        eprintln!("{line}");
    }

    let options = usvg::Options {
        font_family: "Alegreya Sans".into(),
        ..Default::default()
    };
    let resolvers = usvg::Resolvers {
        font: &*FONTS,
        ..Default::default()
    };

    let tree = usvg::Tree::from_str(svg, &options, &resolvers)?;
    let size = tree.size();

    let mut pixmap = tiny_skia::Pixmap::new(
        (size.width() * SCALE) as u32,
        (size.height() * SCALE) as u32,
    )
    .ok_or_else(|| Error::Image("invalid card size".into()))?;

    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(SCALE, SCALE),
        &mut pixmap.as_mut(),
    );

    pixmap.encode_png().map_err(|e| Error::Image(e.to_string()))
}

fn data_uri(image: &[u8]) -> String {
    let kind = if image.starts_with(&[0xFF, 0xD8]) {
        "jpeg"
    } else {
        "png"
    };

    format!("data:image/{kind};base64,{}", STANDARD.encode(image))
}
