//! `assert_approx_eq!` for the tests – the same forms and defaults as the crate `float_cmp`
//! (margin: epsilon = f64::EPSILON, ulps = 4), so the original tests stay unchanged without a
//! third-party crate.

#[allow(dead_code)]
pub fn approx_eq(a: f64, b: f64, epsilon: f64, ulps: i64) -> bool {
    if a == b || (a - b).abs() <= epsilon {
        return true;
    }
    if a.signum() != b.signum() {
        return false;
    }
    (a.to_bits() as i64 - b.to_bits() as i64).abs() <= ulps
}

#[macro_export]
macro_rules! assert_approx_eq {
    (&[f64], $a:expr, $b:expr) => {{
        let (a, b): (&[f64], &[f64]) = ($a, $b);
        assert!($crate::support::approx::approx_eq_slice(a, b, f64::EPSILON, 4), "assert_approx_eq failed: {a:?} != {b:?}");
    }};
    (f64, $a:expr, $b:expr) => {
        assert_approx_eq!(f64, $a, $b, epsilon = f64::EPSILON, ulps = 4)
    };
    (f64, $a:expr, $b:expr, epsilon = $e:expr) => {
        assert_approx_eq!(f64, $a, $b, epsilon = $e, ulps = 4)
    };
    (f64, $a:expr, $b:expr, ulps = $u:expr) => {
        assert_approx_eq!(f64, $a, $b, epsilon = f64::EPSILON, ulps = $u)
    };
    (f64, $a:expr, $b:expr, epsilon = $e:expr, ulps = $u:expr) => {{
        let (a, b): (f64, f64) = ($a, $b);
        assert!($crate::support::approx::approx_eq(a, b, $e, $u), "assert_approx_eq failed: {a} != {b}");
    }};
}

#[macro_export]
macro_rules! approx_eq {
    (f64, $a:expr, $b:expr) => {
        approx_eq!(f64, $a, $b, epsilon = f64::EPSILON, ulps = 4)
    };
    (f64, $a:expr, $b:expr, epsilon = $e:expr) => {
        approx_eq!(f64, $a, $b, epsilon = $e, ulps = 4)
    };
    (f64, $a:expr, $b:expr, ulps = $u:expr) => {
        approx_eq!(f64, $a, $b, epsilon = f64::EPSILON, ulps = $u)
    };
    (f64, $a:expr, $b:expr, epsilon = $e:expr, ulps = $u:expr) => {
        $crate::support::approx::approx_eq($a, $b, $e, $u)
    };
}

#[allow(dead_code)] // only some test crates compare slices
/// Slices: equal length and every pair approximately equal (like `float_cmp` for `&[f64]`).
pub fn approx_eq_slice(a: &[f64], b: &[f64], epsilon: f64, ulps: i64) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| approx_eq(*x, *y, epsilon, ulps))
}
