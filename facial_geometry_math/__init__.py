"""Zero-dependency geometric formulas for MediaPipe 478-point 3D Face Mesh landmarks.

MIT License — maintained by FaceScan Lab (https://facescanlab.com/).
"""

from __future__ import annotations

import math
from typing import Dict, Literal, Tuple

GOLDEN_RATIO: float = 1.61803398875

MEDIAPIPE_LANDMARKS: Dict[str, int] = {
    "FOREHEAD_TOP": 10,
    "CHIN_BOTTOM": 152,
    "GLABELLA": 9,
    "SUBNASALE": 2,
    "LEFT_LATERAL_CANTHUS": 33,
    "LEFT_MEDIAL_CANTHUS": 133,
    "RIGHT_MEDIAL_CANTHUS": 362,
    "RIGHT_LATERAL_CANTHUS": 263,
    "LEFT_ZYGOMA": 234,
    "RIGHT_ZYGOMA": 454,
    "LEFT_GONION": 172,
    "RIGHT_GONION": 397,
    "LEFT_FOREHEAD_TEMPLE": 54,
    "RIGHT_FOREHEAD_TEMPLE": 284,
    "UPPER_LIP_TOP": 13,
    "MOUTH_LEFT": 61,
    "MOUTH_RIGHT": 291,
    "NOSE_LEFT": 129,
    "NOSE_RIGHT": 358,
}

Point2D = Tuple[float, float]
FaceShape = Literal["oval", "round", "square", "heart", "diamond", "oblong"]


def distance_2d(a: Point2D, b: Point2D) -> float:
    return math.hypot(b[0] - a[0], b[1] - a[1])


def compute_head_roll_rad(left_outer_eye: Point2D, right_outer_eye: Point2D) -> float:
    return math.atan2(right_outer_eye[1] - left_outer_eye[1], right_outer_eye[0] - left_outer_eye[0])


def derotate_point_2d(point: Point2D, roll_rad: float, origin: Point2D = (0.5, 0.5)) -> Point2D:
    cos_a = math.cos(-roll_rad)
    sin_a = math.sin(-roll_rad)
    dx = point[0] - origin[0]
    dy = point[1] - origin[1]
    return (origin[0] + dx * cos_a - dy * sin_a, origin[1] + dx * sin_a + dy * cos_a)


def compute_canthal_tilt_deg(medial_canthus: Point2D, lateral_canthus: Point2D) -> float:
    dx = abs(lateral_canthus[0] - medial_canthus[0])
    if dx == 0:
        return 0.0
    return math.degrees(math.atan2(medial_canthus[1] - lateral_canthus[1], dx))


def compute_golden_ratio_harmony(ratio: float, target: float = GOLDEN_RATIO) -> float:
    if not math.isfinite(ratio) or ratio <= 0 or target <= 0:
        return 0.0
    return max(0.0, min(100.0, round(100.0 * (1.0 - abs(ratio - target) / target), 2)))


def compute_facial_thirds_balance(upper: float, middle: float, lower: float) -> Dict[str, float]:
    total = upper + middle + lower
    if not math.isfinite(total) or total <= 0:
        return {"upper_pct": 0.0, "middle_pct": 0.0, "lower_pct": 0.0, "balance_score": 0.0}
    u, m, l = (upper / total) * 100.0, (middle / total) * 100.0, (lower / total) * 100.0
    dev = abs(u - 100.0 / 3.0) + abs(m - 100.0 / 3.0) + abs(l - 100.0 / 3.0)
    return {"upper_pct": round(u, 2), "middle_pct": round(m, 2), "lower_pct": round(l, 2), "balance_score": max(0.0, round(100.0 - dev, 2))}


def compute_fwhr(bizygomatic_width: float, upper_face_height: float) -> float:
    if upper_face_height <= 0 or not math.isfinite(bizygomatic_width):
        return 0.0
    return round(bizygomatic_width / upper_face_height, 3)


def classify_face_shape(face_length: float, forehead_width: float, cheekbone_width: float, jaw_width: float) -> FaceShape:
    if cheekbone_width <= 0 or face_length <= 0:
        return "oval"
    l2w = face_length / cheekbone_width
    j2c = jaw_width / cheekbone_width
    f2c = forehead_width / cheekbone_width
    if l2w >= 1.55:
        return "oblong"
    if f2c < 0.88 and j2c < 0.82:
        return "diamond"
    if forehead_width > jaw_width * 1.12 and j2c < 0.84:
        return "heart"
    if l2w <= 1.2:
        return "square" if j2c >= 0.86 else "round"
    return "oval"


__all__ = [
    "GOLDEN_RATIO",
    "MEDIAPIPE_LANDMARKS",
    "distance_2d",
    "compute_head_roll_rad",
    "derotate_point_2d",
    "compute_canthal_tilt_deg",
    "compute_golden_ratio_harmony",
    "compute_facial_thirds_balance",
    "compute_fwhr",
    "classify_face_shape",
]
