//! Small 2D math helpers shared by the constraint and solver modules.
//!
//! All quantities are planar (mm or radians); no external math dependency
//! is needed at this scale (AGENTS.md §3: the engine stays headless and
//! dependency-light).

/// Smallest geometric feature size the engine accepts (mm). Anything
/// shorter is treated as degenerate and rejected — it would make
/// direction/normal computations ill-conditioned.
pub const MIN_FEATURE: f64 = 1e-9;

/// Euclidean distance between two 2D points.
pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    dx.hypot(dy)
}

/// Squared distance between two 2D points (avoids a sqrt where only
/// comparison is needed).
pub fn dist_sq(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    dx * dx + dy * dy
}

/// 2D cross product `a × b = ax·by − ay·bx` (the z component of the 3D
/// cross product).
pub fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// 2D dot product.
pub fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// Signed distance from point `p` to the infinite line through `p1`→`p2`
/// (mm). Positive when `p` is to the left of the direction `p1→p2`.
///
/// `signed = ((p2−p1) × (p−p1)) / |p2−p1|`. Degenerate lines (length ≤
/// [`MIN_FEATURE`]) yield non-finite values by construction; the solver
/// rejects non-finite residuals/steps rather than papering over them.
pub fn signed_dist_point_line(p: [f64; 2], p1: [f64; 2], p2: [f64; 2]) -> f64 {
    let d = [p2[0] - p1[0], p2[1] - p1[1]];
    let len = d.iter().fold(0.0, |acc, v| acc + v * v).sqrt();
    cross(d, [p[0] - p1[0], p[1] - p1[1]]) / len
}

/// Wraps an angle to `(-π, π]`.
pub fn wrap_pi(mut a: f64) -> f64 {
    while a > std::f64::consts::PI {
        a -= std::f64::consts::TAU;
    }
    while a <= -std::f64::consts::PI {
        a += std::f64::consts::TAU;
    }
    a
}

/// Signed angle from direction `a` to direction `b`, in `(-π, π]`
/// (radians), positive counter-clockwise. Both directions must be
/// non-zero.
pub fn signed_angle(a: [f64; 2], b: [f64; 2]) -> f64 {
    (cross(a, b)).atan2(dot(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dist_and_cross_are_standard() {
        assert!((dist([0.0, 0.0], [3.0, 4.0]) - 5.0).abs() < 1e-12);
        assert!((cross([1.0, 0.0], [0.0, 1.0]) - 1.0).abs() < 1e-12);
        assert!((cross([0.0, 1.0], [1.0, 0.0]) + 1.0).abs() < 1e-12);
        assert!((dot([1.0, 2.0], [3.0, 4.0]) - 11.0).abs() < 1e-12);
    }

    #[test]
    fn signed_distance_sign_convention() {
        // Line along +X; a point above (left of direction) is positive.
        let d = signed_dist_point_line([0.0, 1.0], [0.0, 0.0], [1.0, 0.0]);
        assert!((d - 1.0).abs() < 1e-12);
        let d = signed_dist_point_line([0.0, -1.0], [0.0, 0.0], [1.0, 0.0]);
        assert!((d + 1.0).abs() < 1e-12);
        // Reversed direction flips the sign.
        let d = signed_dist_point_line([0.0, 1.0], [1.0, 0.0], [0.0, 0.0]);
        assert!((d + 1.0).abs() < 1e-12);
    }

    #[test]
    fn wrap_pi_maps_to_half_open_interval() {
        assert!((wrap_pi(0.0)).abs() < 1e-12);
        assert!((wrap_pi(std::f64::consts::PI) - std::f64::consts::PI).abs() < 1e-12);
        assert!((wrap_pi(-std::f64::consts::PI) - std::f64::consts::PI).abs() < 1e-12);
        assert!((wrap_pi(3.0 * std::f64::consts::PI) - std::f64::consts::PI).abs() < 1e-12);
        assert!((wrap_pi(-3.0 * std::f64::consts::PI) - std::f64::consts::PI).abs() < 1e-12);
    }

    #[test]
    fn signed_angle_between_axes() {
        let x = [1.0, 0.0];
        let y = [0.0, 1.0];
        let q = std::f64::consts::FRAC_PI_2;
        // From +X to +Y is +π/2 (counter-clockwise).
        assert!((signed_angle(x, y) - q).abs() < 1e-12);
        assert!((signed_angle(y, x) + q).abs() < 1e-12);
        // Opposite directions give ±π (the wrap boundary maps to +π).
        let opp = signed_angle(x, [-1.0, 0.0]);
        assert!(opp.abs() > q - 1e-12, "got {opp}");
    }
}
