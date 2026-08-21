/// Effective inertial mass (kg), including a train's rotating mass allowance -- the extra
/// apparent mass created by wheels, axles, gearing, and motor armatures that must also be
/// spun up when the train accelerates translationally. Used in place of `mass_kg` when
/// computing acceleration from net tractive force (`a = F / effective_mass_kg(...)`).
///
/// `rotating_mass_factor` is dimensionless, typically ~0.05-0.15 for rail vehicles
/// (locomotives run higher than trailing cars, due to traction motors and gearing).
pub fn effective_mass_kg(mass_kg: f64, rotating_mass_factor: f64) -> f64 {
    mass_kg * (1.0 + rotating_mass_factor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_factor_leaves_mass_unchanged() {
        assert_eq!(effective_mass_kg(1000.0, 0.0), 1000.0);
    }

    #[test]
    fn factor_adds_a_proportional_allowance() {
        assert_eq!(effective_mass_kg(1000.0, 0.1), 1100.0);
        assert_eq!(effective_mass_kg(2000.0, 0.25), 2500.0);
    }
}
