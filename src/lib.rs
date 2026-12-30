//! Parser for Fortnite `.replay` files.
//!
//! There are three levels to work at:
//!
//! - [`Replay::parse`] reads the header and the events (eliminations, match stats). This is fast.
//! - [`Replay::match_data`] decodes the network stream and returns players, positions, kill feed,
//!   damage and storm.
//! - [`Replay::play`] gives access to every replicated property through a [`net::Visitor`].
//!
//! ```no_run
//! use fortnite_replay::Replay;
//!
//! let bytes = std::fs::read("match.replay")?;
//! let replay = Replay::parse(&bytes)?;
//! println!("{} with {} events", replay.header.branch, replay.events.len());
//!
//! for player in replay.match_data().players {
//!     println!("{:?}: {} kills, place {:?}", player.name, player.kills, player.placement);
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Distances are in centimetres, as in the game. The `serde` feature implements `Serialize` for
//! the result types.
//!
//! Damaged files are safe to parse, but the Oodle decompressor reports some kinds of damage by
//! panicking. That is caught and turned into an error, which does not work with `panic = "abort"`.

#![warn(missing_docs)]

mod codec;
mod container;
mod error;
mod event;
mod game;
mod names;
pub mod net;
mod reader;
mod types;
pub mod version;
pub use container::*;
pub use error::{Error, Result};
pub use event::*;
pub use game::*;
pub use reader::BitReader;
pub use types::*;

pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}
