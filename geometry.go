// Package facialgeometry provides zero-dependency anthropometric math formulas
// for Google MediaPipe 478-point 3D Face Mesh landmarks, including head-roll
// pose normalization, canthal tilt angle, classical 1.618 golden ratio harmony,
// vertical facial thirds, FWHR, and face shape classification.
//
// Maintained by FaceScan Lab — https://facescanlab.com
//
// Interactive browser WebAssembly tools:
//   - https://facescanlab.com/tools/canthal-tilt
//   - https://facescanlab.com/tools/golden-ratio
//   - https://facescanlab.com/tools/symmetry
//   - https://facescanlab.com/tools/face-shape
//   - https://facescanlab.com/tools/age-calculator
//   - https://facescanlab.com/blog/face-shape-statistics
package facialgeometry

import "math"

// GoldenRatio is the classical phi constant (1.61803398875).
const GoldenRatio = 1.61803398875

// Point2D represents a 2D landmark coordinate where Y grows downward in image space.
type Point2D struct {
	X float64
	Y float64
}

// FacialThirdsResult holds vertical facial thirds percentages and a 0 to 100 balance score.
type FacialThirdsResult struct {
	UpperPct     float64
	MiddlePct    float64
	LowerPct     float64
	BalanceScore float64
}

// FaceShapeMeasurements holds core anthropometric length and width dimensions.
type FaceShapeMeasurements struct {
	FaceLength     float64
	ForeheadWidth  float64
	CheekboneWidth float64
	JawWidth       float64
}

func roundTo(val float64, places int) float64 {
	p := math.Pow(10, float64(places))
	return math.Round(val*p) / p
}

// Distance2D returns the Euclidean distance between two 2D landmarks.
func Distance2D(a, b Point2D) float64 {
	return math.Hypot(b.X-a.X, b.Y-a.Y)
}

// ComputeHeadRollRad computes inter-ocular head roll in radians from outer eye corners (#33 and #263).
func ComputeHeadRollRad(leftOuterEye, rightOuterEye Point2D) float64 {
	return math.Atan2(rightOuterEye.Y-leftOuterEye.Y, rightOuterEye.X-leftOuterEye.X)
}

// DerotatePoint2D rotates a 2D landmark by -rollRad around origin to remove head tilt.
func DerotatePoint2D(point Point2D, rollRad float64, origin Point2D) Point2D {
	c := math.Cos(-rollRad)
	s := math.Sin(-rollRad)
	dx := point.X - origin.X
	dy := point.Y - origin.Y
	return Point2D{
		X: origin.X + dx*c - dy*s,
		Y: origin.Y + dx*s + dy*c,
	}
}

// ComputeCanthalTiltDeg computes medial-to-lateral eye inclination in degrees.
func ComputeCanthalTiltDeg(medialCanthus, lateralCanthus Point2D) float64 {
	dx := math.Abs(lateralCanthus.X - medialCanthus.X)
	if dx == 0 {
		return 0
	}
	dy := medialCanthus.Y - lateralCanthus.Y
	return math.Atan2(dy, dx) * 180.0 / math.Pi
}

// ComputeGoldenRatioHarmony scores how closely a ratio matches target phi on a 0 to 100 scale.
func ComputeGoldenRatioHarmony(ratio, target float64) float64 {
	if math.IsNaN(ratio) || math.IsInf(ratio, 0) || ratio <= 0 || target <= 0 {
		return 0
	}
	dev := math.Abs(ratio-target) / target
	score := 100.0 * (1.0 - dev)
	if score < 0 {
		return 0
	}
	if score > 100 {
		return 100
	}
	return roundTo(score, 2)
}

// ComputeFacialThirdsBalance evaluates vertical facial thirds equilibrium against a 1:1:1 ideal.
func ComputeFacialThirdsBalance(upper, middle, lower float64) FacialThirdsResult {
	total := upper + middle + lower
	if math.IsNaN(total) || math.IsInf(total, 0) || total <= 0 {
		return FacialThirdsResult{}
	}
	uPct := (upper / total) * 100.0
	mPct := (middle / total) * 100.0
	lPct := (lower / total) * 100.0
	dev := math.Abs(uPct-100.0/3.0) + math.Abs(mPct-100.0/3.0) + math.Abs(lPct-100.0/3.0)
	bal := 100.0 - dev
	if bal < 0 {
		bal = 0
	}
	return FacialThirdsResult{
		UpperPct:     roundTo(uPct, 2),
		MiddlePct:    roundTo(mPct, 2),
		LowerPct:     roundTo(lPct, 2),
		BalanceScore: roundTo(bal, 2),
	}
}

// ComputeFWHR calculates the Facial Width-to-Height Ratio.
func ComputeFWHR(bizygomaticWidth, upperFaceHeight float64) float64 {
	if math.IsNaN(bizygomaticWidth) || math.IsNaN(upperFaceHeight) || upperFaceHeight <= 0 {
		return 0
	}
	return roundTo(bizygomaticWidth/upperFaceHeight, 3)
}

// ClassifyFaceShape maps anthropometric facial widths and length to a canonical adult face shape.
func ClassifyFaceShape(m FaceShapeMeasurements) string {
	if m.CheekboneWidth <= 0 || m.FaceLength <= 0 {
		return "oval"
	}
	ltw := m.FaceLength / m.CheekboneWidth
	jtc := m.JawWidth / m.CheekboneWidth
	ftc := m.ForeheadWidth / m.CheekboneWidth

	if ltw >= 1.55 {
		return "oblong"
	}
	if ftc < 0.88 && jtc < 0.82 {
		return "diamond"
	}
	if m.ForeheadWidth > m.JawWidth*1.12 && jtc < 0.84 {
		return "heart"
	}
	if ltw <= 1.2 {
		if jtc >= 0.86 {
			return "square"
		}
		return "round"
	}
	return "oval"
}
