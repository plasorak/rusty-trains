/// Acceleration (m/s^2) from Newton's second law: `a = F / m`. `net_force_n` is the sum
/// of tractive effort minus running resistance ([`crate::davis_resistance_n`]) minus grade
/// resistance ([`crate::grade_resistance_n`]); `effective_mass_kg` should come from
/// [`crate::effective_mass_kg`] rather than bare train mass, so the rotating mass
/// allowance is accounted for.
pub fn acceleration_mps2(net_force_n: f64, effective_mass_kg: f64) -> f64 {
    net_force_n / effective_mass_kg
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effective_mass_kg;

    #[test]
    fn one_newton_per_kg_gives_unit_acceleration() {
        assert_eq!(acceleration_mps2(1000.0, 1000.0), 1.0);
    }

    #[test]
    fn zero_net_force_gives_zero_acceleration() {
        assert_eq!(acceleration_mps2(0.0, 1000.0), 0.0);
    }

    #[test]
    fn negative_net_force_decelerates() {
        assert_eq!(acceleration_mps2(-500.0, 1000.0), -0.5);
    }

    #[test]
    fn uses_effective_mass_not_bare_mass() {
        let m_eff = effective_mass_kg(1000.0, 0.1); // 1100 kg
        assert_eq!(acceleration_mps2(1100.0, m_eff), 1.0);
    }
}
