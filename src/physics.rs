//! Schwarzschild units: c = r_s = 1. The renderer uses the same ray equation.
pub const ISCO: f64 = 3.0;
pub const PHOTON_SPHERE: f64 = 1.5;
pub fn radius_km(mass_solar: f64) -> f64 {
    2.0 * 6.674_30e-11 * mass_solar * 1.988_47e30 / 299_792_458.0_f64.powi(2) / 1000.0
}
pub fn time_unit(mass_solar: f64) -> f64 {
    radius_km(mass_solar) * 1000.0 / 299_792_458.0
}
pub fn orbital_frequency(r: f64) -> f64 {
    (0.5 / r.powi(3)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::{DVec3, dvec3};
    fn trace(impact: f64) -> Option<DVec3> {
        let mut p = dvec3(-2000.0, impact, 0.0);
        let mut v = DVec3::X;
        let l2 = p.cross(v).length_squared();
        let a = |p: DVec3| -1.5 * l2 * p / p.length().powi(5);
        for _ in 0..100_000 {
            let r = p.length();
            if r < 1.0 {
                return None;
            }
            if r > 2100.0 && p.dot(v) > 0.0 {
                return Some(v.normalize());
            }
            let h = (0.01 * r).clamp(0.002, 4.0);
            let mid_p = p + v * (0.5 * h);
            let mid_v = v + a(p) * (0.5 * h);
            p += mid_v * h;
            v += a(mid_p) * h;
        }
        panic!("Ray did not converge");
    }
    #[test]
    fn solar_mass_radius_and_time() {
        assert!((radius_km(1.0) - 2.9533).abs() < 0.001);
        assert!((time_unit(1.0) - 9.851e-6).abs() < 1e-8);
    }
    #[test]
    fn critical_capture_impact() {
        // b_critical = 3 sqrt(3) / 2 r_s.
        assert!(trace(2.5).is_none());
        assert!(trace(2.7).is_some());
    }
    #[test]
    fn weak_field_deflection() {
        let v = trace(100.0).unwrap();
        assert!((v.y.abs().atan2(v.x) - 0.02).abs() < 0.001);
    }
    #[test]
    fn orbital_scaling() {
        assert!((orbital_frequency(12.0) / orbital_frequency(3.0) - 0.125).abs() < 1e-12);
    }
}
