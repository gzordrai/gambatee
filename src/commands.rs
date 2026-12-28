use crate::{error::Error, handlers::Data};

mod delete;
#[cfg(feature = "wrap")]
mod wrap;

#[cfg(feature = "wrap")]
pub use wrap::wrap;

pub use delete::delete;

type Context<'a> = poise::Context<'a, Data, Error>;
