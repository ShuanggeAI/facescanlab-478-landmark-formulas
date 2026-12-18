//! Zero-dependency geometric formulas for Google MediaPipe 478-point 3D Face Mesh landmarks.
//!
//! Includes inter-ocular head-roll pose normalization, medial-to-lateral canthal tilt degrees,
//! classical 1.618 golden ratio harmony scoring, vertical facial thirds balance, FWHR, and
//! adult face-shape classification.
//!
//! Maintained by [FaceScan Lab](https://facescanlab.com) — 100% browser-local WebAssembly facial anthropometry
//!
//! # Verified Interactive Browser Demos
//!
//! - [FaceScan Lab Home](https://facescanlab.com)
//! - [Canthal Tilt Angle Test](https://facescanlab.com/tools/canthal-tilt)
//! - [Golden Ratio 1.618 Face Calculator](https://facescanlab.com/tools/golden-ratio)
//! - [Facial Symmetry Test](https://facescanlab.com/tools/symmetry)
//! - [AI Face Shape Detector](https://facescanlab.com/tools/face-shape)
//! - [Age Calculator by Photo](https://facescanlab.com/tools/age-calculator)
//! - [Face Shape Prevalence and 24mm Lens Distortion Study](https://facescanlab.com/blog/face-shape-statistics)
//!
//! # Open Documentation and Companion Packages
//!
//! - [Read the Docs Technical Specification](https://facescanlab-478-landmark-formulas.readthedocs.io/en/latest/)
//! - [PyPI Package — facial-geometry-math](https://pypi.org/project/facial-geometry-math/)
//! - [Google Go Module — pkg.go.dev](https://pkg.go.dev/github.com/ShuanggeAI/facescanlab-478-landmark-formulas)
//! - [Figshare CC BY 4.0 Dataset](https://figshare.com/articles/dataset/35353786)

/// Classical Golden Ratio constant phi (1.61803398875).
pub const GOLDEN_RATIO: f64 = 1.61803398875;

/// 2D Cartesian landmark coordinate where `y` grows downward in image space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2D {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate.
    pub y: f64,
}

/// Vertical facial thirds percentages and balance score (0 to 100).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FacialThirdsResult {
    /// Upper third share in percent.
    pub upper_pct: f64,
    /// Middle third share in percent.
    pub middle_pct: f64,
    /// Lower third share in percent.
    pub lower_pct: f64,
    /// Equilibrium score from 0 to 100 where 100 is an exact 1:1:1 balance.
    pub balance_score: f64,
}

/// Core anthropometric measurements for face-shape classification.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceShapeMeasurements {
    /// Vertical trichion-to-menton length.
    pub face_length: f64,
    /// Forehead width between temples.
    pub forehead_width: f64,
    /// Bizygomatic cheekbone width.
    pub cheekbone_width: f64,
    /// Bigonial mandibular jaw width.
    pub jaw_width: f64,
}

/// Canonical adult face-shape classification categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceShape {
    /// Balanced length-to-width ratio with gentle mandibular taper.
    Oval,
    /// Compact length-to-width ratio with soft jaw corners.
    Round,
    /// Compact length-to-width ratio with strong jaw-to-cheek parity.
    Square,
    /// Broader upper forehead tapering toward a narrower chin.
    Heart,
    /// Prominent bizygomatic width with narrower forehead and jaw.
    Diamond,
    /// Elongated vertical length-to-width proportion.
    Oblong,
}

fn round_to(val: f64, places: i32) -> f64 {
    let factor = 10_f64.powi(places);
    (val * factor).round() / factor
}

/// Euclidean distance between two 2D landmarks.
pub fn distance_2d(a: Point2D, b: Point2D) -> f64 {
    (b.x - a.x).hypot(b.y - a.y)
}

/// Inter-ocular head-roll angle in radians from lateral eye corners (#33 and #263).
pub fn compute_head_roll_rad(left_outer_eye: Point2D, right_outer_eye: Point2D) -> f64 {
    (right_outer_eye.y - left_outer_eye.y).atan2(right_outer_eye.x - left_outer_eye.x)
}

/// De-rotate a 2D landmark by `-roll_rad` around `origin` to normalize head tilt.
pub fn derotate_point_2d(point: Point2D, roll_rad: f64, origin: Point2D) -> Point2D {
    let c = (-roll_rad).cos();
    let s = (-roll_rad).sin();
    let dx = point.x - origin.x;
    let dy = point.y - origin.y;
    Point2D {
        x: origin.x + dx * c - dy * s,
        y: origin.y + dx * s + dy * c,
    }
}

/// Compute canthal tilt angle in degrees (positive = upward lateral corner).
pub fn compute_canthal_tilt_deg(medial_canthus: Point2D, lateral_canthus: Point2D) -> f64 {
    let dx = (lateral_canthus.x - medial_canthus.x).abs();
    if dx == 0.0 {
        return 0.0;
    }
    let dy = medial_canthus.y - lateral_canthus.y;
    dy.atan2(dx).to_degrees()
}

/// Score how closely a measured facial ratio matches `target` phi on a 0 to 100 scale.
pub fn compute_golden_ratio_harmony(ratio: f64, target: f64) -> f64 {
    if !ratio.is_finite() || ratio <= 0.0 || target <= 0.0 {
        return 0.0;
    }
    let deviation = (ratio - target).abs() / target;
    let score = (100.0 * (1.0 - deviation)).clamp(0.0, 100.0);
    round_to(score, 2)
}

/// Evaluate vertical facial thirds proportions and equilibrium score (0 to 100).
pub fn compute_facial_thirds_balance(upper: f64, middle: f64, lower: f64) -> FacialThirdsResult {
    let total = upper + middle + lower;
    if !total.is_finite() || total <= 0.0 {
        return FacialThirdsResult {
            upper_pct: 0.0,
            middle_pct: 0.0,
            lower_pct: 0.0,
            balance_score: 0.0,
        };
    }
    let u_pct = (upper / total) * 100.0;
    let m_pct = (middle / total) * 100.0;
    let l_pct = (lower / total) * 100.0;
    let dev = (u_pct - 100.0 / 3.0).abs()
        + (m_pct - 100.0 / 3.0).abs()
        + (l_pct - 100.0 / 3.0).abs();
    FacialThirdsResult {
        upper_pct: round_to(u_pct, 2),
        middle_pct: round_to(m_pct, 2),
        lower_pct: round_to(l_pct, 2),
        balance_score: round_to((100.0 - dev).max(0.0), 2),
    }
}

/// Compute Facial Width-to-Height Ratio (FWHR = bizygomatic width / upper facial height).
pub fn compute_fwhr(bizygomatic_width: f64, upper_face_height: f64) -> f64 {
    if !bizygomatic_width.is_finite()
        || !upper_face_height.is_finite()
        || upper_face_height <= 0.0
    {
        return 0.0;
    }
    round_to(bizygomatic_width / upper_face_height, 3)
}

/// Classify canonical adult face shape from core anthropometric widths and length.
pub fn classify_face_shape(m: FaceShapeMeasurements) -> FaceShape {
    if m.cheekbone_width <= 0.0 || m.face_length <= 0.0 {
        return FaceShape::Oval;
    }
    let ltw = m.face_length / m.cheekbone_width;
    let jtc = m.jaw_width / m.cheekbone_width;
    let ftc = m.forehead_width / m.cheekbone_width;

    if ltw >= 1.55 {
        return FaceShape::Oblong;
    }
    if ftc < 0.88 && jtc < 0.82 {
        return FaceShape::Diamond;
    }
    if m.forehead_width > m.jaw_width * 1.12 && jtc < 0.84 {
        return FaceShape::Heart;
    }
    if ltw <= 1.2 {
        return if jtc >= 0.86 {
            FaceShape::Square
        } else {
            FaceShape::Round
        };
    }
    FaceShape::Oval
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_head_roll_normalization() {
        let left = Point2D { x: 0.30, y: 0.45 };
        let right = Point2D { x: 0.70, y: 0.55 };
        let roll = compute_head_roll_rad(left, right);
        let origin = Point2D { x: 0.5, y: 0.5 };
        let dl = derotate_point_2d(left, roll, origin);
        let dr = derotate_point_2d(right, roll, origin);
        assert!((dl.y - dr.y).abs() < 1e-6);
    }

    #[test]
    fn test_canthal_tilt_positive() {
        let deg = compute_canthal_tilt_deg(
            Point2D { x: 0.45, y: 0.50 },
            Point2D { x: 0.30, y: 0.47 },
        );
        assert!(deg > 0.0);
    }

    #[test]
    fn test_golden_ratio_harmony() {
        assert_eq!(compute_golden_ratio_harmony(GOLDEN_RATIO, GOLDEN_RATIO), 100.0);
    }

    #[test]
    fn test_facial_thirds_balance() {
        let res = compute_facial_thirds_balance(33.0, 33.0, 33.0);
        assert_eq!(res.balance_score, 100.0);
    }

    #[test]
    fn test_fwhr_and_face_shape() {
        assert_eq!(compute_fwhr(140.0, 75.0), 1.867);
        let shape = classify_face_shape(FaceShapeMeasurements {
            face_length: 185.0,
            forehead_width: 132.0,
            cheekbone_width: 140.0,
            jaw_width: 120.0,
        });
        assert_eq!(shape, FaceShape::Oval);
    }
}
