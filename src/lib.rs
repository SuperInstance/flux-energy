#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
mod apoptosis;
mod atp;
mod circadian;
mod costs;
mod instinct;

pub use apoptosis::ApoptosisLevel;
pub use atp::{AtpPool, EnergyResult};
pub use circadian::CircadianRhythm;
pub use costs::EnergyCosts;
pub use instinct::{InstinctEngine, InstinctReflex, InstinctThresholds, InstinctType};
