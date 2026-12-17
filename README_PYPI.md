# facial-geometry-math

Zero-dependency Python geometric formulas for **Google MediaPipe 478-point 3D Face Mesh** landmarks—built for privacy-first facial anthropometry and computer-vision proportion benchmarks.

Maintained by [FaceScan Lab](https://facescanlab.com) — 100% browser-local facial anthropometry

## Installation

```bash
pip install facial-geometry-math
```

## Quick Start

```python
from facial_geometry_math import (
    compute_head_roll_rad,
    derotate_point_2d,
    compute_canthal_tilt_deg,
    compute_golden_ratio_harmony,
    compute_facial_thirds_balance,
    classify_face_shape,
)

roll = compute_head_roll_rad((0.30, 0.45), (0.70, 0.55))
medial = derotate_point_2d((0.44, 0.442), roll)
lateral = derotate_point_2d((0.295, 0.425), roll)
tilt_deg = compute_canthal_tilt_deg(medial, lateral)
phi_score = compute_golden_ratio_harmony(1.56)
thirds = compute_facial_thirds_balance(33, 34, 33)
shape = classify_face_shape(185, 132, 140, 112)
```

## Live On-Device Browser Tools (Zero Photo Uploads)

Run these exact 478-landmark formulas 100% locally inside browser WebAssembly on [FaceScan Lab](https://facescanlab.com) — try the interactive tools below

- [Canthal Tilt Test](https://facescanlab.com/tools/canthal-tilt)
- [Golden Ratio (1.618) Face Calculator](https://facescanlab.com/tools/golden-ratio)
- [AI Face Shape Detector](https://facescanlab.com/tools/face-shape)
- [Facial Symmetry Test](https://facescanlab.com/tools/symmetry)
- [Age Calculator by Photo](https://facescanlab.com/tools/age-calculator)

## Documentation & Source

- [Read the Docs Technical Specification](https://facescanlab-478-landmark-formulas.readthedocs.io/en/latest/)
- [Open Formulas Repository (GitHub)](https://github.com/ShuanggeAI/facescanlab-478-landmark-formulas)

## License

MIT © Ge Shuang / FaceScan Lab
