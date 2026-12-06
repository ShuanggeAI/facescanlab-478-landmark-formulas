# FaceScan Lab — 478-Landmark Anthropometric Formulas

Reference specification for client-side WebAssembly facial anthropometry, coordinate geometry, and ratio formulas used by **[FaceScan Lab](https://facescanlab.com)** (100% browser-local execution — zero server uploads for free scans).

## Core Mathematical Formulas (478-Point Mesh)

1. **Canthal Tilt Angle (Medial-to-Lateral Inclination)**
   - `theta = atan2(y_medial - y_lateral, x_lateral - x_medial) * (180 / PI)`
   - Live calculator: [Canthal Tilt Angle Test](https://facescanlab.com/tools/canthal-tilt)

2. **Classical Golden Ratio (Phi = 1.618)**
   - Facial Height-to-Width Ratio: `H / W` compared against `1.618`
   - Lip-to-Nose & Lower-Third Phi Proportionality: `(Sn - Me) / (Ls - Me)`
   - Live calculator: [Golden Ratio Face Calculator](https://facescanlab.com/tools/golden-ratio)

3. **Facial Width-to-Height Ratio (FWHR) & Proportions**
   - `FWHR = Bizygomatic_Width / Upper_Facial_Height`
   - Interpupillary Distance (IPD) & Facial Thirds/Fifths
   - Live calculator: [Facial Proportions & Ratios](https://facescanlab.com/tools/facial-ratios)

4. **Bilateral Landmark Symmetry**
   - Midline reflection residual across 12 paired craniofacial landmark coordinates
   - Live calculator: [Facial Symmetry Test](https://facescanlab.com/tools/symmetry)

## Interactive On-Device Tools

- **[FaceScan Lab Home](https://facescanlab.com)** — Free 100% On-Device 478-Point AI Face & Harmony Scanner
- [AI Attractiveness Score (0–100)](https://facescanlab.com/tools/attractiveness)
- [PSL Scale Tier Calculator](https://facescanlab.com/tools/psl-score)
- [AI Face Shape Detector](https://facescanlab.com/tools/face-shape)
- [AI Side Profile Analyzer](https://facescanlab.com/tools/side-profile)
- [Age Calculator by Photo](https://facescanlab.com/tools/age-calculator)
- [True Mirror (Non-Reversed Live Camera)](https://facescanlab.com/tools/true-mirror)
- [AI Hairstyle & Haircut Finder](https://facescanlab.com/tools/hairstyle-finder)
