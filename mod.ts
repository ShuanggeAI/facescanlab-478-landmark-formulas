/**
 * Zero-dependency TypeScript geometric formulas for Google MediaPipe 478-point
 * 3D Face Mesh landmarks.
 *
 * Maintained by FaceScan Lab — https://facescanlab.com
 *
 * @module
 */

/** Classical Golden Ratio constant phi (1.61803398875). */
export const GOLDEN_RATIO: number = 1.61803398875;

/** 2D Cartesian landmark point. */
export interface Point2D {
  /** Horizontal coordinate. */
  x: number;
  /** Vertical coordinate (image y grows downward). */
  y: number;
}

/** Vertical facial thirds breakdown and balance score (0 to 100). */
export interface FacialThirdsResult {
  /** Upper third share in percent. */
  upperPct: number;
  /** Middle third share in percent. */
  middlePct: number;
  /** Lower third share in percent. */
  lowerPct: number;
  /** Balance score from 0 to 100 (100 = exact 1:1:1 thirds). */
  balanceScore: number;
}

/** Core anthropometric width and length inputs for face-shape classification. */
export interface FaceShapeMeasurements {
  /** Trichion to menton vertical length. */
  faceLength: number;
  /** Forehead temple width. */
  foreheadWidth: number;
  /** Bizygomatic cheekbone width. */
  cheekboneWidth: number;
  /** Bigonial mandibular jaw width. */
  jawWidth: number;
}

/** Canonical adult craniofacial face shape categories. */
export type FaceShape = "oval" | "round" | "square" | "heart" | "diamond" | "oblong";

/** Canonical Google MediaPipe Face Landmarker 478-point landmark indices. */
export const MEDIAPIPE_LANDMARKS: Readonly<Record<string, number>> = Object.freeze({
  FOREHEAD_TOP: 10,
  CHIN_BOTTOM: 152,
  GLABELLA: 9,
  SUBNASALE: 2,
  LEFT_LATERAL_CANTHUS: 33,
  LEFT_MEDIAL_CANTHUS: 133,
  RIGHT_MEDIAL_CANTHUS: 362,
  RIGHT_LATERAL_CANTHUS: 263,
  LEFT_ZYGOMA: 234,
  RIGHT_ZYGOMA: 454,
  LEFT_GONION: 172,
  RIGHT_GONION: 397,
  LEFT_FOREHEAD_TEMPLE: 54,
  RIGHT_FOREHEAD_TEMPLE: 284,
  UPPER_LIP_TOP: 13,
  MOUTH_LEFT: 61,
  MOUTH_RIGHT: 291,
  NOSE_LEFT: 129,
  NOSE_RIGHT: 358,
});

/** Compute Euclidean distance between two 2D landmarks. */
export function distance2D(a: Point2D, b: Point2D): number {
  return Math.hypot(b.x - a.x, b.y - a.y);
}

/** Compute inter-ocular head-roll angle in radians using lateral eye corners (#33 and #263). */
export function computeHeadRollRad(leftOuterEye: Point2D, rightOuterEye: Point2D): number {
  return Math.atan2(rightOuterEye.y - leftOuterEye.y, rightOuterEye.x - leftOuterEye.x);
}

/** De-rotate a 2D landmark around an origin by -rollRad to normalize smartphone head tilt. */
export function derotatePoint2D(
  point: Point2D,
  rollRad: number,
  origin: Point2D = { x: 0.5, y: 0.5 },
): Point2D {
  const cos = Math.cos(-rollRad);
  const sin = Math.sin(-rollRad);
  const dx = point.x - origin.x;
  const dy = point.y - origin.y;
  return {
    x: origin.x + dx * cos - dy * sin,
    y: origin.y + dx * sin + dy * cos,
  };
}

/** Compute canthal tilt angle in degrees (positive = upward lateral corner in image coordinates). */
export function computeCanthalTiltDeg(medialCanthus: Point2D, lateralCanthus: Point2D): number {
  const dx = Math.abs(lateralCanthus.x - medialCanthus.x);
  if (dx === 0) return 0;
  const dy = medialCanthus.y - lateralCanthus.y;
  return (Math.atan2(dy, dx) * 180) / Math.PI;
}

/** Score how closely a measured facial ratio matches the classical 1.618 golden ratio (0 to 100). */
export function computeGoldenRatioHarmony(ratio: number, target: number = GOLDEN_RATIO): number {
  if (!Number.isFinite(ratio) || ratio <= 0 || target <= 0) return 0;
  const deviation = Math.abs(ratio - target) / target;
  return Math.max(0, Math.min(100, Number((100 * (1 - deviation)).toFixed(2))));
}

/** Evaluate neoclassical vertical facial thirds proportions and balance score (0 to 100). */
export function computeFacialThirdsBalance(
  upper: number,
  middle: number,
  lower: number,
): FacialThirdsResult {
  const total = upper + middle + lower;
  if (!Number.isFinite(total) || total <= 0) {
    return { upperPct: 0, middlePct: 0, lowerPct: 0, balanceScore: 0 };
  }
  const upperPct = (upper / total) * 100;
  const middlePct = (middle / total) * 100;
  const lowerPct = (lower / total) * 100;
  const totalDeviation =
    Math.abs(upperPct - 100 / 3) +
    Math.abs(middlePct - 100 / 3) +
    Math.abs(lowerPct - 100 / 3);
  return {
    upperPct: Number(upperPct.toFixed(2)),
    middlePct: Number(middlePct.toFixed(2)),
    lowerPct: Number(lowerPct.toFixed(2)),
    balanceScore: Math.max(0, Number((100 - totalDeviation).toFixed(2))),
  };
}

/** Compute Facial Width-to-Height Ratio (FWHR = bizygomatic width / upper facial height). */
export function computeFWHR(bizygomaticWidth: number, upperFaceHeight: number): number {
  if (!Number.isFinite(bizygomaticWidth) || !Number.isFinite(upperFaceHeight) || upperFaceHeight <= 0) {
    return 0;
  }
  return Number((bizygomaticWidth / upperFaceHeight).toFixed(3));
}

/** Classify canonical adult face shape from core anthropometric widths and length. */
export function classifyFaceShape(m: FaceShapeMeasurements): FaceShape {
  const { faceLength, foreheadWidth, cheekboneWidth, jawWidth } = m;
  if (cheekboneWidth <= 0 || faceLength <= 0) return "oval";
  const lengthToWidth = faceLength / cheekboneWidth;
  const jawToCheek = jawWidth / cheekboneWidth;
  const foreheadToCheek = foreheadWidth / cheekboneWidth;

  if (lengthToWidth >= 1.55) return "oblong";
  if (foreheadToCheek < 0.88 && jawToCheek < 0.82) return "diamond";
  if (foreheadWidth > jawWidth * 1.12 && jawToCheek < 0.84) return "heart";
  if (lengthToWidth <= 1.2) {
    return jawToCheek >= 0.86 ? "square" : "round";
  }
  return "oval";
}
