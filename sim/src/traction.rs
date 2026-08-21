use crate::STANDARD_GRAVITY_MPS2;

/// Maximum tractive (or friction-braking) force (newtons) before wheelslip, from
/// wheel-rail adhesion: `F_max = mu * m * g`. `mass_on_axles_kg` is the mass bearing on
/// the driven/braked axles (not necessarily the whole train), and `adhesion_coefficient`
/// is the wheel-rail friction coefficient (~0.25-0.35 dry rail, considerably lower when
/// wet or contaminated). Applies equally to traction and to friction braking -- both are
/// ultimately limited by how much force the wheel-rail contact patch can transmit before
/// slipping.
pub fn adhesion_limit_n(mass_on_axles_kg: f64, adhesion_coefficient: f64) -> f64 {
    mass_on_axles_kg * STANDARD_GRAVITY_MPS2 * adhesion_coefficient
}

/// Maximum force (newtons) sustainable at `speed_mps` for a source rated at `power_w`:
/// `F = P / v`. Represents the power limit of traction motors (or, for dynamic/
/// regenerative braking, the generator/inverter): once a locomotive reaches its rated
/// power, available force must fall off as speed rises to keep power constant. Near zero
/// speed this isn't a meaningful constraint -- dividing by a small `v` yields a very
/// large (or, at exactly zero, infinite) force, which is correct: it means the power
/// limit isn't what's binding at a standstill, adhesion is.
pub fn power_limited_force_n(power_w: f64, speed_mps: f64) -> f64 {
    power_w / speed_mps.abs()
}

/// Maximum tractive effort (newtons) available at `speed_mps`: the smaller of the
/// adhesion limit and the power limit, which together produce the flat-then-hyperbolic
/// curve real locomotives have -- adhesion-limited at low speed (roughly constant force),
/// power-limited above the speed where the two curves cross (force falls off as `1/v`).
pub fn available_tractive_effort_n(
    mass_on_driven_axles_kg: f64,
    adhesion_coefficient: f64,
    rated_power_w: f64,
    speed_mps: f64,
) -> f64 {
    adhesion_limit_n(mass_on_driven_axles_kg, adhesion_coefficient)
        .min(power_limited_force_n(rated_power_w, speed_mps))
}

/// Maximum dynamic/regenerative braking effort (newtons) available at `speed_mps` -- the
/// same adhesion-and-power-limited curve as [`available_tractive_effort_n`], since the
/// generator/inverter driving it has a power rating just like a traction motor does. For
/// friction braking, which has no power limit (brake pads dissipate heat rather than
/// drawing on the traction system's power rating), use [`adhesion_limit_n`] directly
/// instead.
pub fn available_dynamic_braking_effort_n(
    mass_on_braked_axles_kg: f64,
    adhesion_coefficient: f64,
    rated_power_w: f64,
    speed_mps: f64,
) -> f64 {
    available_tractive_effort_n(
        mass_on_braked_axles_kg,
        adhesion_coefficient,
        rated_power_w,
        speed_mps,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adhesion_limit_matches_mu_m_g() {
        let f = adhesion_limit_n(10_000.0, 0.3);
        assert!((f - 29_419.95).abs() < 1e-6);
    }

    #[test]
    fn zero_adhesion_coefficient_gives_zero_force() {
        assert_eq!(adhesion_limit_n(10_000.0, 0.0), 0.0);
    }

    #[test]
    fn power_limited_force_matches_p_over_v() {
        assert_eq!(power_limited_force_n(1_000_000.0, 10.0), 100_000.0);
    }

    #[test]
    fn power_limited_force_is_infinite_at_standstill() {
        assert!(power_limited_force_n(1_000_000.0, 0.0).is_infinite());
    }

    #[test]
    fn power_limited_force_ignores_direction() {
        let forward = power_limited_force_n(1_000_000.0, 10.0);
        let backward = power_limited_force_n(1_000_000.0, -10.0);
        assert_eq!(forward, backward);
    }

    #[test]
    fn tractive_effort_is_adhesion_limited_at_low_speed() {
        // At 1 m/s, the power limit (1_000_000 N) is far above the adhesion limit
        // (~29_420 N), so adhesion should bind.
        let te = available_tractive_effort_n(10_000.0, 0.3, 1_000_000.0, 1.0);
        assert_eq!(te, adhesion_limit_n(10_000.0, 0.3));
    }

    #[test]
    fn tractive_effort_is_power_limited_at_high_speed() {
        // At 100 m/s, the power limit (10_000 N) is below the adhesion limit
        // (~29_420 N), so power should bind.
        let te = available_tractive_effort_n(10_000.0, 0.3, 1_000_000.0, 100.0);
        assert_eq!(te, power_limited_force_n(1_000_000.0, 100.0));
    }

    #[test]
    fn tractive_effort_never_increases_with_speed() {
        let low = available_tractive_effort_n(10_000.0, 0.3, 1_000_000.0, 10.0);
        let high = available_tractive_effort_n(10_000.0, 0.3, 1_000_000.0, 20.0);
        assert!(high <= low);
    }

    #[test]
    fn dynamic_braking_shares_the_tractive_effort_curve() {
        let te = available_tractive_effort_n(10_000.0, 0.3, 1_000_000.0, 15.0);
        let braking = available_dynamic_braking_effort_n(10_000.0, 0.3, 1_000_000.0, 15.0);
        assert_eq!(te, braking);
    }
}
