package facialgeometry

import (
	"math"
	"testing"
)

func TestHeadRollNormalization(t *testing.T) {
	left := Point2D{X: 0.30, Y: 0.45}
	right := Point2D{X: 0.70, Y: 0.55}
	roll := ComputeHeadRollRad(left, right)
	origin := Point2D{X: 0.5, Y: 0.5}
	dL := DerotatePoint2D(left, roll, origin)
	dR := DerotatePoint2D(right, roll, origin)
	if math.Abs(dL.Y-dR.Y) > 1e-6 {
		t.Fatalf("expected flattened eye line, got dL.Y=%f dR.Y=%f", dL.Y, dR.Y)
	}
}

func TestCanthalTiltPositive(t *testing.T) {
	deg := ComputeCanthalTiltDeg(Point2D{X: 0.45, Y: 0.50}, Point2D{X: 0.30, Y: 0.47})
	if deg <= 0 {
		t.Fatalf("expected positive canthal tilt, got %f", deg)
	}
}

func TestGoldenRatioHarmony(t *testing.T) {
	if got := ComputeGoldenRatioHarmony(GoldenRatio, GoldenRatio); got != 100 {
		t.Fatalf("expected 100 for exact phi, got %f", got)
	}
}

func TestFacialThirdsBalance(t *testing.T) {
	res := ComputeFacialThirdsBalance(33, 33, 33)
	if res.BalanceScore != 100 {
		t.Fatalf("expected 100 for equal thirds, got %f", res.BalanceScore)
	}
}

func TestFWHRAndFaceShape(t *testing.T) {
	if got := ComputeFWHR(140, 75); got != 1.867 {
		t.Fatalf("expected 1.867 FWHR, got %f", got)
	}
	shape := ClassifyFaceShape(FaceShapeMeasurements{
		FaceLength:     185,
		ForeheadWidth:  132,
		CheekboneWidth: 140,
		JawWidth:       120,
	})
	if shape != "oval" {
		t.Fatalf("expected oval, got %s", shape)
	}
}
