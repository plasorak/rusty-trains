/// Train running resistance (newtons) at the given speed (m/s), via the Davis equation:
/// `R(v) = a + b*v + c*v^2` (W.J. Davis Jr., "Tractive Resistance of Electric Locomotives
/// and Cars", 1926).
///
/// `a` bundles the speed-independent terms (journal/rolling friction), `b` is the linear
/// term (mechanical/flange friction), and `c` is the quadratic term (aerodynamic drag).
/// All three depend on the specific train (weight, axle count, frontal area, etc.) and are
/// supplied by the caller rather than hardcoded here.
pub fn davis_resistance_n(a: f64, b: f64, c: f64, speed_mps: f64) -> f64 {
    a + b * speed_mps + c * speed_mps * speed_mps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_rest_only_the_constant_term_applies() {
        assert_eq!(davis_resistance_n(1000.0, 10.0, 0.5, 0.0), 1000.0);
    }

    #[test]
    fn combines_all_three_terms() {
        // 1000 + 10*10 + 0.5*10^2 = 1000 + 100 + 50
        assert_eq!(davis_resistance_n(1000.0, 10.0, 0.5, 10.0), 1150.0);
        // 1000 + 10*20 + 0.5*20^2 = 1000 + 200 + 200
        assert_eq!(davis_resistance_n(1000.0, 10.0, 0.5, 20.0), 1400.0);
    }

    #[test]
    fn quadratic_term_scales_with_the_square_of_speed() {
        // Isolate the v^2 term (a = b = 0): doubling speed must quadruple resistance.
        let low = davis_resistance_n(0.0, 0.0, 0.5, 10.0);
        let high = davis_resistance_n(0.0, 0.0, 0.5, 20.0);
        assert_eq!(high, low * 4.0);
    }

    #[test]
    fn zero_coefficients_give_zero_resistance() {
        assert_eq!(davis_resistance_n(0.0, 0.0, 0.0, 42.0), 0.0);
    }
}
