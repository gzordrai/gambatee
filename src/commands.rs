use crate::{error::Error, handlers::Data};

mod delete;
mod drop;
mod info;
#[cfg(feature = "wrap")]
mod wrap;

#[cfg(feature = "wrap")]
pub use wrap::wrap;

pub use delete::delete;
pub use drop::drop;
pub use info::info;

type Context<'a> = poise::Context<'a, Data, Error>;
