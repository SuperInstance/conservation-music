# conservation-music

Conservation spectral theory applied to musical structures — implementing the T1–T5 theorems from SuperInstance spectral conservation research.

## Overview

This crate computes a **Conservation Ratio (CR)** for musical note sequences, measuring how structurally organized a passage is on a scale of 0–1. It then verifies five conservation theorems that formalize the intuition that certain musical transformations preserve structural integrity.

### Conservation Ratio

CR is computed as a weighted combination of five spectral components:

| Component | Weight | Measures |
|-----------|--------|----------|
| Pitch-class diatonic fit | 0.22 | How closely the pitch-class set resembles diatonic harmony (bell curve at 7 PCs) |
| Pitch spacing regularity | 0.15 | Regularity of intervals between unique pitches |
| Temporal regularity | 0.20 | Consistency of inter-onset intervals |
| Velocity consistency | 0.15 | Dynamic uniformity |
| Harmonic density | 0.28 | Average notes per unique onset (chord thickness) |

### Known CR Values

| Passage | CR | σ above random |
|---------|-----|----------------|
| ii-V-I in C | ~0.94 | ~+12.8σ |
| 12-bar blues in C | ~0.87 | ~+11.4σ |
| Chromatic run C4–C5 | ~0.62 | ~+6.4σ |
| Random notes | ~0.25–0.35 | baseline |

## Theorems

- **T1 (Voicing Conservation):** Changing chord voicings (octave displacement) approximately preserves CR.
- **T2 (Transposition Conservation):** Transposing all pitches preserves CR (only pitch-class distribution shifts).
- **T3 (Inversion Conservation):** Inverting intervals around a center pitch approximately preserves CR.
- **T4 (Rhythmic Augmentation Conservation):** Scaling all durations and start times preserves CR **exactly**.
- **T5 (Orchestration Conservation):** Redistributing velocities approximately preserves CR.

## Usage

```rust
use conservation_music::{ConservationMusic, ii_v_i_c, chromatic_run};

let notes = ii_v_i_c();
let cr = ConservationMusic::conservation_ratio(&notes);
println!("CR: {:.3}", cr); // ~0.94

let delta = ConservationMusic::t2_transposition_conservation(&notes, 7);
println!("T2 delta: {:.4}", delta); // small

let comp = ConservationMusic::compare(&ii_v_i_c(), &chromatic_run());
println!("{}", comp.verdict);
```

## License

MIT
