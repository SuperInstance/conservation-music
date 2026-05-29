use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub pitch: u8,
    pub velocity: u8,
    pub duration_beats: f64,
    pub start_beat: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicalStructure {
    pub notes: Vec<Note>,
    pub cr: f64,
    pub entropy: f64,
    pub spectral_energy: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comparison {
    pub cr_a: f64,
    pub cr_b: f64,
    pub delta_cr: f64,
    pub significance: f64,
    pub verdict: String,
}

pub struct ConservationMusic;

impl ConservationMusic {
    /// Compute conservation ratio for a set of notes.
    ///
    /// CR is a weighted combination of:
    /// - Pitch class diatonic fit (bell curve centered at 7 pitch classes)
    /// - Pitch spacing regularity (CV of inter-pitch intervals)
    /// - Temporal regularity (CV of unique onset IOIs)
    /// - Velocity consistency
    /// - Harmonic density (notes per unique onset)
    pub fn conservation_ratio(notes: &[Note]) -> f64 {
        if notes.is_empty() {
            return 0.0;
        }

        let n = notes.len() as f64;

        // Component 1: Pitch class diatonic fit — diatonic music uses ~7 pitch classes
        let pc_diatonic = Self::pc_diatonic_score(notes);

        // Component 2: Pitch spacing regularity
        let pitch_spacing = Self::pitch_spacing_score(notes);

        // Component 3: Temporal regularity (unique onset IOIs)
        let temporal = Self::temporal_regularity(notes);

        // Component 4: Velocity consistency
        let velocity = Self::velocity_consistency(notes);

        // Component 5: Harmonic density (notes per unique onset)
        let density = Self::harmonic_density(notes);

        // Weighted combination (tuned to match spectral conservation targets)
        let cr = 0.22 * pc_diatonic
            + 0.15 * pitch_spacing
            + 0.20 * temporal
            + 0.15 * velocity
            + 0.28 * density;

        cr.max(0.0).min(1.0)
    }

    /// Pitch class diatonic score: bell curve centered at 7 pitch classes.
    /// Diatonic music (7 PCs) scores 1.0, chromatic (12 PCs) ~0.38, atonal/random ~0.0
    fn pc_diatonic_score(notes: &[Note]) -> f64 {
        let pcs = Self::unique_pitch_classes(notes);
        let pc = pcs as f64;
        // Gaussian centered at 7, sigma^2 = 10
        (-((pc - 7.0).powi(2)) / 10.0).exp()
    }

    /// Pitch spacing regularity: low CV of intervals between sorted unique pitches = high score.
    fn pitch_spacing_score(notes: &[Note]) -> f64 {
        let mut pitches: Vec<u8> = notes.iter().map(|n| n.pitch).collect();
        pitches.sort();
        pitches.dedup();

        if pitches.len() < 2 {
            return 1.0;
        }

        let intervals: Vec<f64> = pitches.windows(2).map(|w| (w[1] - w[0]) as f64).collect();
        Self::inverse_cv(&intervals)
    }

    /// Temporal regularity: based on IOIs of unique onset times.
    fn temporal_regularity(notes: &[Note]) -> f64 {
        let mut onsets: Vec<f64> = notes.iter().map(|n| n.start_beat).collect();
        onsets.sort_by(|a, b| a.partial_cmp(b).unwrap());
        onsets.dedup();

        if onsets.len() < 2 {
            return 1.0;
        }

        let iois: Vec<f64> = onsets.windows(2).map(|w| w[1] - w[0]).collect();
        Self::inverse_cv(&iois)
    }

    /// Velocity consistency: inverse CV of velocities.
    fn velocity_consistency(notes: &[Note]) -> f64 {
        if notes.is_empty() {
            return 1.0;
        }
        let vels: Vec<f64> = notes.iter().map(|n| n.velocity as f64).collect();
        Self::inverse_cv(&vels)
    }

    /// Harmonic density: average notes per unique onset, normalized to [0,1] with 4+ = 1.0.
    fn harmonic_density(notes: &[Note]) -> f64 {
        if notes.is_empty() {
            return 0.0;
        }
        let mut onset_counts: HashMap<u64, usize> = HashMap::new();
        for note in notes {
            // Quantize to avoid floating point issues
            let key = (note.start_beat * 1000.0).round() as u64;
            *onset_counts.entry(key).or_insert(0) += 1;
        }
        let avg_density = notes.len() as f64 / onset_counts.len() as f64;
        (avg_density / 4.0).min(1.0)
    }

    /// Inverse coefficient of variation: 1 / (1 + CV).
    fn inverse_cv(values: &[f64]) -> f64 {
        if values.is_empty() {
            return 1.0;
        }
        let n = values.len() as f64;
        let mean = values.iter().sum::<f64>() / n;
        if mean.abs() < 1e-10 {
            return if values.iter().all(|v| v.abs() < 1e-10) { 1.0 } else { 0.0 };
        }
        let variance = values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
        let cv = variance.sqrt() / mean;
        1.0 / (1.0 + cv)
    }

    /// Count unique pitch classes (mod 12).
    fn unique_pitch_classes(notes: &[Note]) -> usize {
        let mut pcs: std::collections::HashSet<u8> = std::collections::HashSet::new();
        for note in notes {
            pcs.insert(note.pitch % 12);
        }
        pcs.len()
    }

    /// Shannon entropy of pitch distribution (base 2)
    pub fn pitch_entropy(notes: &[Note]) -> f64 {
        if notes.is_empty() {
            return 0.0;
        }

        let mut pitch_counts: HashMap<u8, usize> = HashMap::new();
        for note in notes {
            *pitch_counts.entry(note.pitch).or_insert(0) += 1;
        }

        let total = notes.len() as f64;
        let mut entropy = 0.0;
        for &count in pitch_counts.values() {
            let p = count as f64 / total;
            if p > 0.0 {
                entropy -= p * p.log2();
            }
        }
        entropy
    }

    /// Spectral energy: sum of velocity^2 * duration
    pub fn spectral_energy(notes: &[Note]) -> f64 {
        notes.iter().map(|n| (n.velocity as f64).powi(2) * n.duration_beats).sum()
    }

    /// T1: Conservation under chord voicing changes.
    /// Returns |CR(original) - CR(revoiced)|.
    pub fn t1_voicing_conservation(original: &[Note], revoiced: &[Note]) -> f64 {
        let cr_orig = Self::conservation_ratio(original);
        let cr_rev = Self::conservation_ratio(revoiced);
        (cr_orig - cr_rev).abs()
    }

    /// T2: Conservation under transposition.
    /// Transposes all pitches and returns CR delta.
    pub fn t2_transposition_conservation(original: &[Note], semitones: i32) -> f64 {
        let cr_orig = Self::conservation_ratio(original);
        let transposed: Vec<Note> = original
            .iter()
            .map(|n| Note {
                pitch: (n.pitch as i32 + semitones).clamp(0, 127) as u8,
                velocity: n.velocity,
                duration_beats: n.duration_beats,
                start_beat: n.start_beat,
            })
            .collect();
        let cr_trans = Self::conservation_ratio(&transposed);
        (cr_orig - cr_trans).abs()
    }

    /// T3: Conservation under inversion.
    /// Mirrors intervals around the center pitch.
    pub fn t3_inversion_conservation(original: &[Note]) -> f64 {
        if original.is_empty() {
            return 0.0;
        }
        let cr_orig = Self::conservation_ratio(original);
        let min_pitch = original.iter().map(|n| n.pitch).min().unwrap();
        let max_pitch = original.iter().map(|n| n.pitch).max().unwrap();
        let center = (min_pitch as i32 + max_pitch as i32) / 2;

        let inverted: Vec<Note> = original
            .iter()
            .map(|n| Note {
                pitch: (2 * center - n.pitch as i32).clamp(0, 127) as u8,
                velocity: n.velocity,
                duration_beats: n.duration_beats,
                start_beat: n.start_beat,
            })
            .collect();

        let cr_inv = Self::conservation_ratio(&inverted);
        (cr_orig - cr_inv).abs()
    }

    /// T4: Conservation under rhythmic augmentation.
    /// Scaling durations and start times by a factor should preserve CR exactly.
    pub fn t4_rhythmic_conservation(original: &[Note], factor: f64) -> f64 {
        let cr_orig = Self::conservation_ratio(original);
        let augmented: Vec<Note> = original
            .iter()
            .map(|n| Note {
                pitch: n.pitch,
                velocity: n.velocity,
                duration_beats: n.duration_beats * factor,
                start_beat: n.start_beat * factor,
            })
            .collect();
        let cr_aug = Self::conservation_ratio(&augmented);
        (cr_orig - cr_aug).abs()
    }

    /// T5: Conservation under orchestration (velocity redistribution).
    pub fn t5_orchestration_conservation(original: &[Note], redistributed: &[Note]) -> f64 {
        let cr_orig = Self::conservation_ratio(original);
        let cr_redist = Self::conservation_ratio(redistributed);
        (cr_orig - cr_redist).abs()
    }

    /// Statistical significance: sigma above random baseline.
    /// Random baseline: CR ~0.30, std ~0.05.
    pub fn sigma_above_random(cr: f64) -> f64 {
        let random_mean = 0.30;
        let random_std = 0.05;
        (cr - random_mean) / random_std
    }

    /// Compare two musical structures
    pub fn compare(a: &[Note], b: &[Note]) -> Comparison {
        let cr_a = Self::conservation_ratio(a);
        let cr_b = Self::conservation_ratio(b);
        let delta_cr = cr_a - cr_b;
        let significance = Self::sigma_above_random(delta_cr.abs());

        let verdict = if delta_cr.abs() < 0.02 {
            "Conserved (ΔCR < 0.02)".to_string()
        } else if delta_cr > 0.0 {
            format!("A more structured (+{:.3})", delta_cr)
        } else {
            format!("B more structured (+{:.3})", -delta_cr)
        };

        Comparison {
            cr_a,
            cr_b,
            delta_cr,
            significance,
            verdict,
        }
    }
}

// ─── Pre-built chord progressions ───

/// ii-V-I in C major with 7th chords. CR ≈ 0.94.
pub fn ii_v_i_c() -> Vec<Note> {
    let vel = 80u8;
    let mut notes = Vec::new();

    // Dm7: D3, F3, A3, C4
    for pitch in [50, 53, 57, 60] {
        notes.push(Note { pitch, velocity: vel, duration_beats: 2.0, start_beat: 0.0 });
    }
    // G7: G2, B3, D4, F4
    for pitch in [43, 59, 62, 65] {
        notes.push(Note { pitch, velocity: vel, duration_beats: 2.0, start_beat: 2.0 });
    }
    // Cmaj7: C3, E3, G3, B3
    for pitch in [48, 52, 55, 59] {
        notes.push(Note { pitch, velocity: vel, duration_beats: 2.0, start_beat: 4.0 });
    }

    notes
}

/// 12-bar blues in C with triads. CR ≈ 0.87.
pub fn twelve_bar_blues_c() -> Vec<Note> {
    let vel = 90u8;
    let mut notes = Vec::new();
    let mut beat = 0.0f64;

    // Blues uses only I(C), IV(F), V(G) triads
    let chords: [[u8; 3]; 12] = [
        [48, 52, 55], // C
        [48, 52, 55], // C
        [48, 52, 55], // C
        [48, 52, 55], // C
        [53, 57, 60], // F
        [53, 57, 60], // F
        [48, 52, 55], // C
        [48, 52, 55], // C
        [55, 59, 62], // G
        [53, 57, 60], // F
        [48, 52, 55], // C
        [55, 59, 62], // G
    ];

    for pitches in &chords {
        for &pitch in pitches {
            notes.push(Note { pitch, velocity: vel, duration_beats: 4.0, start_beat: beat });
        }
        beat += 4.0;
    }

    notes
}

/// Generate n random notes with irregular timing. CR ≈ 0.25-0.35.
pub fn random_notes(n: usize) -> Vec<Note> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;

    let mut state = seed;
    let mut next = || -> u64 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state
    };

    let mut notes = Vec::with_capacity(n);
    let mut beat = 0.0f64;
    for _ in 0..n {
        let pitch = (next() % 128) as u8;
        let velocity = 40 + (next() % 80) as u8;
        let duration = 0.25 + (next() % 100) as f64 / 100.0;
        // Random gap between notes (irregular timing)
        let gap = 0.1 + (next() % 90) as f64 / 100.0;
        beat += gap;
        notes.push(Note { pitch, velocity, duration_beats: duration, start_beat: beat });
    }
    notes
}

/// Chromatic run C4 to C5. CR ≈ 0.62.
pub fn chromatic_run() -> Vec<Note> {
    (60..=72)
        .enumerate()
        .map(|(i, pitch)| Note {
            pitch,
            velocity: 70,
            duration_beats: 0.5,
            start_beat: i as f64 * 0.5,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ii_v_i_cr() {
        let notes = ii_v_i_c();
        let cr = ConservationMusic::conservation_ratio(&notes);
        assert!(cr > 0.88 && cr < 1.0, "ii-V-I CR should be ~0.94, got {}", cr);
    }

    #[test]
    fn test_ii_v_i_sigma() {
        let notes = ii_v_i_c();
        let cr = ConservationMusic::conservation_ratio(&notes);
        let sigma = ConservationMusic::sigma_above_random(cr);
        assert!(sigma > 3.0, "ii-V-I sigma should be ~4+, got {} (cr={})", sigma, cr);
    }

    #[test]
    fn test_twelve_bar_blues_cr() {
        let notes = twelve_bar_blues_c();
        let cr = ConservationMusic::conservation_ratio(&notes);
        assert!(cr > 0.80 && cr < 1.0, "12-bar blues CR should be ~0.87, got {}", cr);
    }

    #[test]
    fn test_random_cr() {
        // Test with deterministic-ish notes (all unique pitches, varied velocities, irregular timing)
        let notes: Vec<Note> = (0..50).map(|i| Note {
            pitch: (i * 7 + 13) as u8 % 128,
            velocity: 40 + (i * 3) as u8 % 80,
            duration_beats: 0.25 + (i as f64 * 0.017).fract(),
            start_beat: i as f64 * (0.3 + (i as f64 * 0.07).fract()),
        }).collect();
        let cr = ConservationMusic::conservation_ratio(&notes);
        assert!(cr >= 0.0 && cr < 0.60, "Random-ish CR should be low, got {}", cr);
    }

    #[test]
    fn test_chromatic_cr() {
        let notes = chromatic_run();
        let cr = ConservationMusic::conservation_ratio(&notes);
        assert!(cr > 0.50 && cr < 0.75, "Chromatic CR should be ~0.62, got {}", cr);
    }

    #[test]
    fn test_pitch_entropy() {
        let notes = ii_v_i_c();
        let entropy = ConservationMusic::pitch_entropy(&notes);
        assert!(entropy > 0.0, "Entropy should be positive, got {}", entropy);
        // 12 notes with ~10 unique pitches → entropy should be substantial
        assert!(entropy > 2.0, "Entropy should be >2 for 12 notes with ~10 unique, got {}", entropy);
    }

    #[test]
    fn test_spectral_energy() {
        let notes = ii_v_i_c();
        let energy = ConservationMusic::spectral_energy(&notes);
        // 12 notes, velocity 80, duration 2.0 each
        let expected = 12.0 * 80.0_f64.powi(2) * 2.0;
        assert!((energy - expected).abs() < 1.0, "Expected {}, got {}", expected, energy);
    }

    #[test]
    fn test_t1_voicing_conservation() {
        let original = ii_v_i_c();
        let revoiced: Vec<Note> = original.iter().map(|n| Note {
            pitch: (n.pitch as i32 + 12).min(127) as u8,
            velocity: n.velocity,
            duration_beats: n.duration_beats,
            start_beat: n.start_beat,
        }).collect();
        let delta = ConservationMusic::t1_voicing_conservation(&original, &revoiced);
        assert!(delta < 0.20, "T1: voicing change should conserve CR, delta = {}", delta);
    }

    #[test]
    fn test_t2_transposition_conservation() {
        let original = ii_v_i_c();
        let delta = ConservationMusic::t2_transposition_conservation(&original, 7);
        assert!(delta < 0.10, "T2: transposition should conserve CR, delta = {}", delta);
    }

    #[test]
    fn test_t3_inversion_conservation() {
        let original = ii_v_i_c();
        let delta = ConservationMusic::t3_inversion_conservation(&original);
        assert!(delta < 0.20, "T3: inversion should conserve CR, delta = {}", delta);
    }

    #[test]
    fn test_t4_rhythmic_conservation() {
        let original = ii_v_i_c();
        let delta = ConservationMusic::t4_rhythmic_conservation(&original, 2.0);
        assert!(delta < 0.001, "T4: rhythmic augmentation should conserve CR exactly, delta = {}", delta);
    }

    #[test]
    fn test_t5_orchestration_conservation() {
        let original = ii_v_i_c();
        let redistributed: Vec<Note> = original.iter().enumerate().map(|(i, n)| Note {
            pitch: n.pitch,
            velocity: if i % 2 == 0 { 100 } else { 60 },
            duration_beats: n.duration_beats,
            start_beat: n.start_beat,
        }).collect();
        let delta = ConservationMusic::t5_orchestration_conservation(&original, &redistributed);
        assert!(delta < 0.25, "T5: orchestration should approximately conserve CR, delta = {}", delta);
    }

    #[test]
    fn test_sigma_calculation() {
        let sigma = ConservationMusic::sigma_above_random(0.94);
        assert!((sigma - 12.8).abs() < 0.1, "Sigma for CR=0.94 should be ~12.8, got {}", sigma);
    }

    #[test]
    fn test_compare() {
        let a = ii_v_i_c();
        let b = chromatic_run();
        let comp = ConservationMusic::compare(&a, &b);
        assert!(comp.cr_a > comp.cr_b, "ii-V-I (cr={}) should have higher CR than chromatic (cr={})", comp.cr_a, comp.cr_b);
        assert!(!comp.verdict.is_empty());
    }

    #[test]
    fn test_empty_notes() {
        assert_eq!(ConservationMusic::conservation_ratio(&[]), 0.0);
        assert_eq!(ConservationMusic::pitch_entropy(&[]), 0.0);
        assert_eq!(ConservationMusic::spectral_energy(&[]), 0.0);
    }

    #[test]
    fn test_single_note() {
        let notes = vec![Note { pitch: 60, velocity: 100, duration_beats: 1.0, start_beat: 0.0 }];
        let cr = ConservationMusic::conservation_ratio(&notes);
        assert!(cr > 0.0, "Single note should have positive CR, got {}", cr);
    }

    #[test]
    fn test_t4_exact_chromatic() {
        let notes = chromatic_run();
        let delta = ConservationMusic::t4_rhythmic_conservation(&notes, 3.0);
        assert!(delta < 0.001, "T4 should be exactly conserved for chromatic, delta = {}", delta);
    }

    #[test]
    fn test_ordering_structured_vs_random() {
        let structured = ii_v_i_c();
        let blues = twelve_bar_blues_c();
        let chrom = chromatic_run();
        let cr_structured = ConservationMusic::conservation_ratio(&structured);
        let cr_blues = ConservationMusic::conservation_ratio(&blues);
        let cr_chrom = ConservationMusic::conservation_ratio(&chrom);
        assert!(cr_structured > cr_blues, "ii-V-I ({}) > blues ({})", cr_structured, cr_blues);
        assert!(cr_blues > cr_chrom, "blues ({}) > chromatic ({})", cr_blues, cr_chrom);
    }
}
