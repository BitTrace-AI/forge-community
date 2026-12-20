use crate::c47::{C47, GYRO_COVERED, ROTATION, STAIRS, WALK};
use crate::{Error, Timeline, Update};

/// C47 motion flags from the last 64 synchronized gyro triples at 50 Hz.
/// Each unit is 1/1024 rad/s. Two frames at or above 0.5 rad/s count as
/// rotation. Never substitute zeros for missing data. See [Motion::gap].
pub fn gyro_flags(gyro: &[[i16; 3]; 64]) -> u8 {
    let mut hits = 0;
    for v in gyro {
        let square: u32 = v
            .iter()
            .map(|&x| {
                let y = i32::from(x);
                (y * y) as u32
            })
            .sum();
        if square >= 512 * 512 {
            hits += 1;
            if hits == 2 {
                return GYRO_COVERED | ROTATION;
            }
        }
    }
    GYRO_COVERED
}

/// Clock and S08 event semantics around the exact C47 decision step.
/// Supply your own compatible window scorer and monotonically increasing
/// 50 Hz frame indices. Use one instance for the entire stream.
#[derive(Default)]
pub struct Motion {
    state: C47,
    timeline: Timeline,
    last: Option<u64>,
    ordinary: Option<u64>,
}

impl Motion {
    /// First input is the first complete ordinary window, after warmup.
    pub fn new() -> Self {
        Self::default()
    }

    /// Begin another source or session. The first posture is a baseline again.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Call on any sample discontinuity. Refill the upstream window and restart
    /// on an ordinary decision. Preserve session identity and the monotonic clock.
    pub fn gap(&mut self) {
        self.state.reset();
        self.ordinary = None;
    }

    /// Inspect live label, pending recheck and compact policy state.
    pub fn state(&self) -> &C47 {
        &self.state
    }

    /// The next requested end frame, or None before a complete window.
    pub fn next_frame(&self) -> Option<u64> {
        self.ordinary
            .map(|t| t + u64::from(self.state.due().unwrap_or(64)))
    }

    /// Consume exactly one fresh evaluation at the expected frame. A recheck
    /// uses new samples and must not advance the model's ordinary decision clock.
    /// `winner` is the refined label. `distances` are the original twelve costs.
    /// Pass [gyro_flags] on ordinary ticks. Flags are ignored on rechecks.
    pub fn push(
        &mut self,
        frame: u64,
        winner: u8,
        distances: &[u16; 12],
        flags: u8,
    ) -> Result<Update, Error> {
        if self.last.is_some_and(|t| frame <= t) {
            return Err(Error::TimeOrder);
        }
        if let Some(expected) = self.next_frame() {
            if frame != expected {
                return Err(Error::ExpectedFrame(expected));
            }
        }
        let offset = self.state.due().unwrap_or(0);
        if offset == 0 {
            frame.checked_add(64).ok_or(Error::TimeOverflow)?;
            self.ordinary = Some(frame);
        }
        self.state.step(winner, distances, offset, flags);
        self.last = Some(frame);
        let live = self.state.live();
        Ok(self
            .timeline
            .update(frame, live, matches!(live, Some(WALK | STAIRS))))
    }
}
