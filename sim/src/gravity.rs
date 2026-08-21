/// Standard gravity, in m/s^2.
pub const STANDARD_GRAVITY_MPS2: f64 = 9.80665;

/// Force (newtons) gravity exerts along the track on a graded (inclined) section,
/// positive when it opposes forward motion up a positive grade and negative (i.e.
/// assisting) on a negative/downhill grade. Subtract this from tractive effort alongside
/// [`crate::davis_resistance_n`] to get net force.
///
/// `grade` is dimensionless rise-over-run (e.g. `0.01` for a 1% grade, the usual way
/// track profile data is specified), not an angle. For railway grades -- almost always
/// well under 10% -- `sin(atan(grade))` differs from `grade` by less than 0.1%, so
/// `grade` is used directly rather than requiring the caller to convert to/from an angle.
pub fn grade_resistance_n(mass_kg: f64, grade: f64) -> f64 {
    mass_kg * STANDARD_GRAVITY_MPS2 * grade
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_track_has_no_grade_resistance() {
        assert_eq!(grade_resistance_n(10_000.0, 0.0), 0.0);
    }

    #[test]
    fn uphill_grade_opposes_motion() {
        // 10,000 kg on a 1% grade.
        let r = grade_resistance_n(10_000.0, 0.01);
        assert!((r - 980.665).abs() < 1e-9);
        assert!(r > 0.0);
    }

    #[test]
    fn downhill_grade_assists_motion() {
        let r = grade_resistance_n(10_000.0, -0.01);
        assert!((r + 980.665).abs() < 1e-9);
        assert!(r < 0.0);
    }

    #[test]
    fn scales_linearly_with_mass() {
        let light = grade_resistance_n(1_000.0, 0.02);
        let heavy = grade_resistance_n(2_000.0, 0.02);
        assert_eq!(heavy, light * 2.0);
    }
}
