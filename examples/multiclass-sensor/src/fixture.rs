//! Integer fixture. Each independent source supplies 64 samples at 64 Hz.
use crate::features::{features, SIN};
pub const BANDS: [&str; 3] = ["tone-4hz", "tone-8hz", "tone-16hz"];
pub const QUIET: u8 = 0;
pub const MIXED: u8 = 5; // simultaneous 4 and 16 Hz
pub struct Example {
    pub id: String,
    pub levels: [i64; 3],
    pub truth: u8,
    samples: [i64; 64],
}

// A small deterministic generator varies phases, amplitudes and noise.
// The mask tells the synthesizer which tones to excite. It never reaches the features.
fn signal(mask: u8, mut seed: u32) -> [i64; 64] {
    let mut draw = |limit: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % limit
    };
    let phases: [usize; 3] = std::array::from_fn(|_| draw(16) as usize);
    let amplitudes: [i64; 3] = std::array::from_fn(|i| {
        if mask & (1 << i) != 0 {
            900 + i64::from(draw(201))
        } else {
            i64::from(draw(40))
        }
    });
    std::array::from_fn(|t| {
        let mut x = i64::from(draw(31)) - 15;
        for i in 0..3 {
            x += amplitudes[i] * SIN[((t << i) + phases[i]) % 16] / 1000;
        }
        x
    })
}

pub fn examples(split: &str) -> Vec<Example> {
    let (seed, count) = match split {
        "TRAIN" => (1, 48),
        "DEVELOPMENT" => (101, 24),
        // The preflight unit-test binary cannot request held-out sources.
        #[cfg(not(test))]
        "TEST" => (201, 14),
        _ => panic!("unknown split"),
    };
    (0..count)
        .map(|n| {
            let truth = if split == "TEST" && n == 12 {
                QUIET
            } else if split == "TEST" && n == 13 {
                MIXED
            } else {
                1 << (n % 3)
            };
            let samples = signal(truth, seed + n);
            Example {
                id: format!("{}-{:03}", split, n),
                truth,
                levels: features(&samples),
                samples,
            }
        })
        .collect()
}

// Distinct waveforms may legitimately map to identical coarse feature values.
pub fn distinct_sources<'a>(rows: impl IntoIterator<Item = &'a Example>) -> bool {
    let mut ids = std::collections::HashSet::new();
    let mut signals = std::collections::HashSet::new();
    rows.into_iter()
        .all(|row| ids.insert(&row.id) && signals.insert(&row.samples))
}

pub fn outcome(mask: u8) -> &'static str {
    match mask {
        0 => "NO_MATCH",
        1 => BANDS[0],
        2 => BANDS[1],
        4 => BANDS[2],
        _ => "CONFLICT",
    }
}
pub fn fixed(levels: [i64; 3]) -> u8 {
    let mut mask = 0;
    for (i, v) in levels.into_iter().enumerate() {
        if v >= 10 {
            mask |= 1 << i;
        }
    }
    mask
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_subset() {
        for mask in 0..8 {
            assert_eq!(fixed(features(&signal(mask, 1234))), mask);
            match mask.count_ones() {
                0 => assert_eq!(outcome(mask), "NO_MATCH"),
                1 => assert_eq!(outcome(mask), BANDS[mask.trailing_zeros() as usize]),
                _ => assert_eq!(outcome(mask), "CONFLICT"),
            }
        }
    }
    #[test]
    fn training_and_development_sources() {
        let train = examples("TRAIN");
        let dev = examples("DEVELOPMENT");
        assert_eq!((train.len(), dev.len()), (48, 24));
        assert!(distinct_sources(train.iter().chain(&dev)));
        for row in train.iter().chain(&dev) {
            assert_eq!(fixed(row.levels), row.truth);
        }
    }
    #[test]
    fn repeated_id_or_waveform_is_rejected() {
        let mut rows = examples("DEVELOPMENT");
        rows[1].id = rows[0].id.clone();
        assert!(!distinct_sources(&rows));
        rows[1].id = "different-id".into();
        rows[1].samples = rows[0].samples;
        assert!(!distinct_sources(&rows));
    }
}
