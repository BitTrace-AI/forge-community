//! Synthetic regression vectors for the optional low-level decision step.
//! The expected checksum comes from the original S08 C step. The host
//! comparison checked every state byte, live label and next offset after
//! each call. This test can replay that schedule without the C source.
#![cfg(feature = "c47")]
use forge_quiet::c47::C47;

const SEED: u64 = 0x47_0800_2026_1219;
const DELTAS: [i32; 21] = [
    -65535, -4096, -1025, -1024, -176, -1, 0, 1, 63, 64, 65, 87, 88, 89, 175, 176, 177, 1023, 1024,
    1025, 65535,
];
fn rng(seed: &mut u64) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 16) as u32
}
// One distance separated by signed delta; <=0 models a tie or a refined output.
fn vector(label: u8, delta: i32) -> [u16; 12] {
    let mut v = [delta.max(0) as u16; 12];
    if (label as usize) < v.len() {
        v[label as usize] = (-delta).max(0) as u16
    }
    v
}

struct Trace {
    state: C47,
    steps: usize,
    digest: u64,
}

impl Trace {
    fn reset(&mut self) {
        self.state.reset();
    }
    fn step(&mut self, id: u8, distances: [u16; 12], offset: u8, motion: u8) {
        self.state.step(id, &distances, offset, motion);
        self.steps += 1;
        for byte in self.state.snapshot() {
            self.digest = (self.digest ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }
    fn set(&mut self, id: u8, delta: i32) {
        self.step(id, vector(id, delta), 0, 1);
    }
    fn live(&self, id: u8) {
        assert_eq!(self.state.live().unwrap_or(12), id);
    }
    fn deadline(&self, t: u8) {
        assert_eq!(self.state.due().unwrap_or(0), t);
    }
}
fn directed(h: &mut Trace) {
    // source/destination cues
    for (ix, (src, dst)) in [(4, 3), (3, 4), (3, 5), (5, 3), (4, 5), (5, 4)]
        .into_iter()
        .enumerate()
    {
        for delta in [-1, 0, 1, 64] {
            h.reset();
            h.set(src, 64);
            h.live(src);
            h.set(ix as u8 + 6, 64);
            h.deadline(32);
            for off in [1, 16, 31, 33, 48, 255] {
                h.step(dst, vector(dst, 1), off, 15);
                h.live(src);
                h.deadline(32)
            }
            h.step(dst, vector(dst, delta), 32, 0);
            h.live(src);
            if delta > 0 {
                h.deadline(48);
                h.step(dst, vector(dst, 0), 48, 0);
                h.live(dst);
            } else {
                h.deadline(0);
            }
        }
    }
    // conflicting cue and noise window
    h.reset();
    h.set(4, 64);
    h.set(9, 1);
    for _ in 0..4 {
        h.set(3, 64);
    }
    h.live(12);
    h.set(3, 64);
    h.live(3);
    // rotation after expiry
    h.reset();
    h.set(3, 64);
    for _ in 0..11 {
        h.set(4, 64);
        h.live(3)
    }
    h.set(4, 64);
    h.live(12);
    h.step(4, vector(4, 64), 0, 15);
    h.live(12);
    h.set(4, 64);
    h.live(4);
    // stair onset and extra checks
    for gap in [87, 88, 89] {
        h.reset();
        for id in [1, 2, 2, 1] {
            h.set(id, 87);
        }
        h.deadline(16);
        h.step(2, vector(2, gap), 16, 1);
        h.live(if gap >= 88 { 1 } else { 12 });
        h.reset();
        for _ in 0..4 {
            h.set(2, 1)
        }
        h.step(0, vector(0, gap), 16, 1);
        h.deadline(32);
        h.step(0, vector(0, 1), 32, 1);
        h.live(0);
        for _ in 0..5 {
            h.set(1, 0);
            h.live(0)
        }
        h.set(1, 0);
        h.live(1);
    }
    // invalid outputs
    for y in 12..=255 {
        h.reset();
        h.set(4, 64);
        h.set(6, 64);
        h.step(y, [65535; 12], 32, 0);
        h.deadline(0);
        h.live(12);
    }
    // exhaustive four-label schedules
    for mut packed in 0..12u32.pow(4) {
        h.reset();
        for _ in 0..4 {
            let y = (packed % 12) as u8;
            h.set(y, 64);
            packed /= 12;
        }
    }
    // thresholds and masks
    for y in 0..12 {
        for delta in DELTAS {
            for m in [0, 1, 3, 4, 5, 15, 255] {
                h.reset();
                for _ in 0..14 {
                    h.step(y, vector(y, delta), 0, m);
                    let off = h.state.due().unwrap_or(0);
                    if off != 0 {
                        h.step(y, vector(y, delta), off, m);
                    }
                }
            }
        }
    }
}
fn synthetic(h: &mut Trace) {
    // seeded synthetic streams
    let mut s = SEED;
    for _ in 0..4096 {
        h.reset();
        let mut y = (rng(&mut s) % 12) as u8;
        for _ in 0..160 {
            let r = rng(&mut s);
            if r % 1000 < 5 {
                y = if r & 1 == 0 { 12 } else { 255 };
            } else if r % 100 < 28 || y >= 12 {
                y = (rng(&mut s) % 12) as u8;
            }
            let mut off = 0;
            let mut winner = y;
            loop {
                let mut distances = vector(winner, DELTAS[(rng(&mut s) as usize) % DELTAS.len()]);
                match rng(&mut s) % 9 {
                    0 => {
                        for d in &mut distances {
                            *d = rng(&mut s) as u16
                        }
                    }
                    1 => distances = [u16::MAX; 12],
                    2 => distances = [0; 12],
                    3 => {
                        distances[0] = (rng(&mut s) % 240) as u16;
                        distances[2] = (rng(&mut s) % 240) as u16;
                    }
                    _ => {}
                }
                let m = [1, 1, 1, 15, 0, 5, 255][(rng(&mut s) % 7) as usize];
                h.step(winner, distances, off, m);
                let next = h.state.due().unwrap_or(0);
                if next == 0 || rng(&mut s) % 8 == 0 {
                    break;
                }
                assert!(next > off);
                if rng(&mut s) % 4 == 0 {
                    h.step(y, distances, next + 1, m);
                }
                off = next;
                winner = match rng(&mut s) % 5 {
                    0 => y,
                    1 => (rng(&mut s) % 12) as u8,
                    _ if h.state.snapshot()[10] == 12 => 0,
                    _ => h.state.snapshot()[10],
                };
            }
        }
    }
}

#[test]
fn synthetic_trace_matches_reference() {
    let mut trace = Trace {
        state: C47::new(),
        steps: 0,
        digest: 0xcbf29ce484222325,
    };
    directed(&mut trace);
    assert_eq!(trace.steps, 109233);
    synthetic(&mut trace);
    assert_eq!(trace.steps, 807487);
    assert_eq!(trace.digest, 0x65bd4591db26c94b);
}
