//! Fixed-point frequency measurements for a 64-sample, 64 Hz window.
pub(crate) const SIN: [i64; 16] = [
    0, 383, 707, 924, 1000, 924, 707, 383, 0, -383, -707, -924, -1000, -924, -707, -383,
];

// Magnitude of each Fourier projection in coarse units of 50 signal counts.
// Widen the accumulator and recheck bounds before adapting to other data.
pub(crate) fn features(x: &[i64; 64]) -> [i64; 3] {
    std::array::from_fn(|i| {
        let mut s = 0;
        let mut c = 0;
        for (t, &v) in x.iter().enumerate() {
            s += v * SIN[(t << i) % 16];
            c += v * SIN[((t << i) + 4) % 16];
        }
        (s * s + c * c).isqrt() / 1_600_000
    })
}
