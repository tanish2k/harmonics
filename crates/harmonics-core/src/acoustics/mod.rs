//! Air columns: pipes and horns (F&R chapter 8), later the bores of wind instruments.

pub mod air;
pub mod bore;
pub mod losses;
pub mod radiation;

pub use air::Air;
pub use bore::{Bore, Segment, Tm};
pub use losses::Losses;
pub use radiation::{Load, Radiation};
