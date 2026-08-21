//! Physics building blocks for train dynamics: individually testable functions meant to
//! be called from the simulation core, not a simulation loop themselves.
//!
//! Every quantity is SI: kilograms, meters, seconds, newtons, watts. No unit conversion
//! happens inside this crate -- callers convert at the boundary (e.g. km/h to m/s), so
//! there's exactly one unit system to reason about here. See `docs/sim/train-dynamics.md`
//! for the physics behind each function.

mod gravity;
mod mass;
mod motion;
mod resistance;
mod traction;

pub use gravity::{grade_resistance_n, STANDARD_GRAVITY_MPS2};
pub use mass::effective_mass_kg;
pub use motion::acceleration_mps2;
pub use resistance::davis_resistance_n;
pub use traction::{
    adhesion_limit_n, available_dynamic_braking_effort_n, available_tractive_effort_n,
    power_limited_force_n,
};
