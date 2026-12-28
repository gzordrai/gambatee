use serde::Deserialize;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rarity {
    #[default]
    Iron,
    Bronze,
    Gold,
    Cosmic,
}

impl Rarity {
    pub fn class(&self) -> &'static str {
        match self {
            Self::Iron => "iron",
            Self::Bronze => "bronze",
            Self::Gold => "gold",
            Self::Cosmic => "cosmic",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Iron => "Fer",
            Self::Bronze => "Bronze",
            Self::Gold => "Or",
            Self::Cosmic => "Cosmique",
        }
    }
}
