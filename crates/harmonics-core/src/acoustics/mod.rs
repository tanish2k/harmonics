//! Air columns: pipes and horns (F&R chapter 8), later the bores of wind instruments.

pub mod air;
pub mod airway;
pub mod bore;
pub mod losses;
pub mod modal;
pub mod radiation;

pub use air::Air;
pub use bore::{Bore, Segment, Tm};
pub use losses::Losses;
pub use modal::{BoreMode, BoreResponse, ModalBore, TunableBore};
pub use radiation::{Load, Radiation};
