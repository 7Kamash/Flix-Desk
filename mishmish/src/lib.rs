//! Mishmish (مشمش): a small furry creature that lives on the desktop.
//!
//! `mind` decides, `body` is what it is made of and how it moves, `draw` puts
//! that on the screen, `world` is where it can be. `settings` and `look` are
//! what the person chose, `event` what it is told from outside.
pub mod body;
pub mod clothes;
pub mod color;
pub mod desk;
pub mod draw;
pub mod event;
pub mod geom;
pub mod life;
pub mod look;
pub mod mind;
pub mod sayings;
pub mod see;
pub mod settings;
pub mod sound;
#[cfg(feature = "sources")]
pub mod sources;
pub mod wish;
pub mod world;

pub use desk::{start, Mishmish};
pub use draw::picture::{asleep, portrait, portrait_falling, portraits, portraits_falling, Picture};
pub use event::Event;
pub use life::Status;
pub use look::Look;
pub use settings::Settings;
pub use wish::Food;
