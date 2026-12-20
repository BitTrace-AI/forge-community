//! C47 Quiet reference profile for the twelve activity scores used on the waist sensor.
//!
//! This is the decision step only. The caller supplies fresh model evaluations, resets
//! history across input gaps, and uses the same confirmed states for display and storage.
//! The timing, score margins, and motion flags below are specific to this profile.
//! Use the generic policy to work with other labels or score scales.

/// Walking.
pub const WALK: u8 = 0;
/// Raw stair ascent.
pub const UPSTAIRS: u8 = 1;
/// Raw stair descent.
pub const DOWNSTAIRS: u8 = 2;
/// Confirmed label for either stair direction.
pub const STAIRS: u8 = UPSTAIRS;
/// Sitting.
pub const SIT: u8 = 3;
/// Standing.
pub const STAND: u8 = 4;
/// Lying down.
pub const LIE: u8 = 5;
/// Standing to sitting cue.
pub const STAND_TO_SIT: u8 = 6;
/// Sitting to standing cue.
pub const SIT_TO_STAND: u8 = 7;
/// Sitting to lying cue.
pub const SIT_TO_LIE: u8 = 8;
/// Lying to sitting cue.
pub const LIE_TO_SIT: u8 = 9;
/// Standing to lying cue.
pub const STAND_TO_LIE: u8 = 10;
/// Lying to standing cue.
pub const LIE_TO_STAND: u8 = 11;
/// No valid model result. A winner at or above this value resets history.
pub const UNKNOWN: u8 = 12;

/// Bit 0 of the motion flags. The recent gyroscope window was available.
pub const GYRO_COVERED: u8 = 1;
/// Bit 2 of the motion flags. The recent gyroscope window showed rotation.
pub const ROTATION: u8 = 4;

// Indexed by raw winner minus STAND_TO_SIT. A cue only proposes a destination.
const TRANSITIONS: [(u8, u8); 6] = [
    (STAND, SIT),
    (SIT, STAND),
    (SIT, LIE),
    (LIE, SIT),
    (STAND, LIE),
    (LIE, STAND),
];

// Distance units, specific to the original binary scorer.
const STRONG_MARGIN: i32 = 64;
const STAIR_PAIR_GAP: i16 = 176;
const WALK_MEMORY: u8 = 7;
const MAX_AGE: u8 = 12;

/// One stream's confirmation state. The anchor can survive a temporarily blank display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct C47 {
    live: u8,
    anchor: u8,
    age: u8,
    last: u8,
    prev: u8,
    run: u8,
    walk: u8,
    noise: u8,
    hint: u8,
    armed: u8,
    target: u8,
    due: u8,
    checked: u8,
    window: u8,
    last_gap: i16,
}

const _: () = assert!(core::mem::size_of::<C47>() == 16);

impl Default for C47 {
    fn default() -> Self {
        Self::new()
    }
}

impl C47 {
    /// Start with no confirmed activity or pending recheck.
    pub const fn new() -> Self {
        Self {
            live: UNKNOWN,
            anchor: UNKNOWN,
            age: 0,
            last: UNKNOWN,
            prev: UNKNOWN,
            run: 0,
            walk: 0,
            noise: 0,
            hint: UNKNOWN,
            armed: 0,
            target: 0,
            due: 0,
            checked: 0,
            window: 0,
            last_gap: 0,
        }
    }

    /// Clear this stream's history, including any outstanding recheck.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Latest confirmed display state, or `None` during startup or uncertainty.
    pub fn live(&self) -> Option<u8> {
        (self.live != UNKNOWN).then_some(self.live)
    }

    /// Requested fresh evaluation, in frames from the most recent ordinary decision.
    /// At 50 Hz, 16, 32, and 48 frames mean 320, 640, and 960 ms respectively.
    pub fn due(&self) -> Option<u8> {
        (self.due != 0).then_some(self.due)
    }

    /// Diagnostic reference layout, with the signed stair gap encoded little-endian.
    /// Compare after each evaluation to locate the first divergence in a replay.
    pub fn snapshot(&self) -> [u8; 16] {
        let [lo, hi] = self.last_gap.to_le_bytes();
        [
            self.live,
            self.anchor,
            self.age,
            self.last,
            self.prev,
            self.run,
            self.walk,
            self.noise,
            self.hint,
            self.armed,
            self.target,
            self.due,
            self.checked,
            self.window,
            lo,
            hi,
        ]
    }

    /// Feed one evaluation. Use offset zero every 64 frames, plus fresh evaluations at
    /// exactly the offsets returned by [Self::due]. Extra evaluations do not increment
    /// ordinary vote counts. A new ordinary evaluation supersedes any missed recheck.
    ///
    /// Supply the final twelve-way winner and the original twelve distances (lower wins).
    /// A focused check may have changed the winner, making its original margin negative.
    /// Pass [GYRO_COVERED] for a covered quiet window and add [ROTATION] for rotation.
    /// Missing coverage leaves the rise check permissive, as in the sensor profile.
    /// Other motion bits are ignored. Read [Self::live] and [Self::due] after each call.
    pub fn step(&mut self, winner: u8, distances: &[u16; 12], offset: u8, motion: u8) {
        if winner >= UNKNOWN {
            self.reset();
            return;
        }
        if offset != 0 && offset != self.due {
            return;
        }

        // Measure the raw winner's lead before combining the two stair directions.
        let mut runner_up = u16::MAX;
        for (i, &distance) in distances.iter().enumerate() {
            if i != winner as usize {
                runner_up = runner_up.min(distance);
            }
        }
        let margin = i32::from(runner_up) - i32::from(distances[winner as usize]);
        let stair = distances[UPSTAIRS as usize].min(distances[DOWNSTAIRS as usize]);
        // Positive values favor stairs. Clamp before adding two ordinary observations.
        let gap =
            (i32::from(distances[WALK as usize]) - i32::from(stair)).clamp(-1024, 1024) as i16;
        let label = if winner == DOWNSTAIRS { STAIRS } else { winner };
        if offset != 0 {
            self.recheck(label, offset, margin, gap);
            return;
        }

        let before = self.prev;
        let previous = self.last;
        let joint = self.last_gap + gap;
        self.advance(label, motion, gap);
        if label >= STAND_TO_SIT {
            self.transition(label);
        } else {
            if label != previous {
                self.armed = u8::from(self.hint == label);
            }
            self.hint = UNKNOWN;
            if label == STAND && self.defer_rise(previous) {
                return;
            }
            if self.live == label {
                self.confirm(label);
                return;
            }
            if label == STAIRS {
                if self.handle_stairs(joint, margin) {
                    return;
                }
            } else {
                let supported = if label == WALK {
                    self.walking(previous, before, margin)
                } else {
                    self.posture(label, previous, before, margin)
                };
                if supported || (self.anchor == UNKNOWN && margin >= STRONG_MARGIN) {
                    self.confirm(label);
                    return;
                }
                if self.anchor == UNKNOWN && margin > 0 {
                    self.due = 16;
                }
            }
        }

        // The display expires before the anchor. Preserve an unanchored startup run.
        if self.age >= 4 {
            self.live = UNKNOWN;
        }
        if self.anchor != UNKNOWN && self.age >= 8 {
            self.reset();
        }
    }

    fn confirm(&mut self, label: u8) {
        self.live = label;
        self.anchor = label;
        self.age = 0;
        self.noise = 0;
        self.armed = 0;
        self.due = 0;
        self.hint = UNKNOWN;
    }

    fn advance(&mut self, label: u8, motion: u8, gap: i16) {
        self.last_gap = if label == STAIRS { gap } else { 0 };
        self.due = 0;
        self.prev = self.last;
        self.last = label;
        self.age = (self.age + 1).min(MAX_AGE);
        self.noise = self.noise.saturating_sub(1);
        self.window = if motion & (GYRO_COVERED | ROTATION) == GYRO_COVERED {
            self.window.saturating_sub(1)
        } else {
            4
        };
        self.run = if self.prev == label {
            (self.run + 1).min(MAX_AGE)
        } else {
            1
        };
        self.walk = if label == WALK {
            WALK_MEMORY
        } else if label >= SIT && self.prev >= SIT {
            0
        } else {
            self.walk.saturating_sub(1)
        };
        self.target = label;
    }

    fn transition(&mut self, label: u8) {
        self.armed = 0;
        self.hint = UNKNOWN;
        let (source, destination) = TRANSITIONS[(label - STAND_TO_SIT) as usize];
        if self.anchor == source {
            self.hint = destination;
            self.target = destination;
            if self.noise == 0 {
                self.due = 32;
            }
        } else if (SIT..=LIE).contains(&self.anchor) {
            // A conflicting sit/stand cue can still suggest the opposite posture.
            // Suppress early rechecks for eight ordinary decisions.
            if label <= SIT_TO_STAND && self.anchor != LIE {
                self.hint = SIT + STAND - self.anchor;
            }
            self.noise = 8;
        }
    }

    // A sustained quiet disagreement with Sitting has a longer expiry than usual.
    // A supported rise cue can authorize a fresh posture check without rotation.
    fn defer_rise(&mut self, previous: u8) -> bool {
        if previous != STAND {
            self.checked = self.window;
        }
        if self.anchor != SIT {
            return false;
        }
        if self.noise != 0 && self.window == 0 {
            self.armed = 0;
        }
        if self.checked != 0 || self.armed != 0 {
            return false;
        }
        if self.window == 0 {
            if self.age >= MAX_AGE {
                self.live = UNKNOWN;
            }
            return true;
        }
        if self.age >= MAX_AGE {
            self.live = UNKNOWN;
            self.anchor = UNKNOWN;
            self.run = 1;
            self.age = 1;
            return true;
        }
        self.checked = 1;
        false
    }

    // True means that this tick either confirmed Stairs or deliberately kept Walking.
    fn handle_stairs(&mut self, joint: i16, margin: i32) -> bool {
        if self.anchor == WALK {
            if self.run >= 6 {
                self.confirm(STAIRS);
                return true;
            }
            // During an uninterrupted weak challenge, keep a still-visible walk.
            return self.run >= 4
                && self.run == self.age
                && self.live == WALK
                && joint < STAIR_PAIR_GAP;
        }
        if self.walk != 0 {
            if self.run >= 6 {
                self.confirm(STAIRS);
                return true;
            }
            if self.run == 4 && margin > 0 && joint >= STAIR_PAIR_GAP {
                self.due = 32;
            }
        } else if self.run >= 4 {
            if self.run >= 7 || joint >= STAIR_PAIR_GAP {
                self.confirm(STAIRS);
                return true;
            }
            // Resolve an ambiguous onset with a fresh observation.
            self.target = UNKNOWN;
            self.due = 16;
        }
        false
    }

    fn walking(&mut self, previous: u8, before: u8, margin: i32) -> bool {
        if self.run >= 2 || (before == WALK && previous < SIT) {
            return true;
        }
        if self.anchor != STAIRS && self.anchor != WALK && previous == STAIRS && before == STAIRS {
            if margin > 0 {
                return true;
            }
            self.due = 16;
        }
        false
    }

    fn posture(&mut self, label: u8, previous: u8, before: u8, margin: i32) -> bool {
        let mut need = 2;
        if self.anchor != UNKNOWN && self.anchor != label && self.armed == 0 {
            if label == LIE || (label == STAND && self.anchor == SIT) {
                need = 8;
            }
            if self.noise != 0 && self.anchor == STAND && label == SIT {
                need = 5;
            }
        }
        if label == LIE && self.noise != 0 && self.anchor != LIE {
            need = 8;
        }
        if self.run >= need
            || (need == 2
                && self.anchor != UNKNOWN
                && before == label
                && previous >= STAND_TO_SIT
                && self.noise == 0)
        {
            return true;
        }
        if self.noise == 0
            && (self.armed != 0
                || (need == 2
                    && margin >= STRONG_MARGIN
                    && self.anchor != UNKNOWN
                    && self.anchor != SIT
                    && label != LIE))
        {
            self.due = 16;
        }
        false
    }

    fn recheck(&mut self, label: u8, offset: u8, margin: i32, gap: i16) {
        self.due = 0;
        if self.target == UNKNOWN {
            if label == STAIRS
                && self.run >= 4
                && gap * 2 >= STAIR_PAIR_GAP
                && (self.walk == 0 || margin > 0)
            {
                self.confirm(label);
            } else if label == WALK && gap < 0 {
                self.due = offset + 16;
                self.target = WALK;
            }
            return;
        }
        if self.target == WALK && self.last == STAIRS {
            if label == WALK && gap < 0 {
                self.confirm(WALK);
                self.run = 0;
                self.walk = WALK_MEMORY;
            }
            return;
        }
        if self.target == label {
            if offset == 32 && label != STAIRS {
                if margin > 0 {
                    self.due = 48;
                }
            } else if label != STAIRS || margin > 0 {
                self.confirm(label);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn vote(state: &mut C47, label: u8, margin: u16, offset: u8) {
        let mut distances = [margin; 12];
        distances[label as usize] = 0;
        state.step(label, &distances, offset, GYRO_COVERED);
    }

    #[test]
    fn transition_requires_a_supported_destination() {
        let mut state = C47::new();
        vote(&mut state, STAND, 64, 0);
        vote(&mut state, STAND_TO_SIT, 100, 0);
        assert_eq!((state.live(), state.due()), (Some(STAND), Some(32)));
        let waiting = state.snapshot();
        vote(&mut state, SIT, 100, 16);
        assert_eq!(state.snapshot(), waiting);
        vote(&mut state, SIT, 1, 32);
        assert_eq!((state.live(), state.due()), (Some(STAND), Some(48)));
        vote(&mut state, SIT, 1, 48);
        assert_eq!((state.live(), state.due()), (Some(SIT), None));
    }

    #[test]
    fn weak_stair_onset_can_resolve_to_walking() {
        let mut state = C47::new();
        for y in [UPSTAIRS, DOWNSTAIRS, UPSTAIRS, DOWNSTAIRS] {
            vote(&mut state, y, 87, 0);
        }
        assert_eq!((state.live(), state.due()), (None, Some(16)));
        vote(&mut state, WALK, 1, 16);
        assert_eq!((state.live(), state.due()), (None, Some(32)));
        vote(&mut state, WALK, 1, 32);
        assert_eq!((state.live(), state.due()), (Some(WALK), None));
    }

    #[test]
    fn weak_stair_challenge_preserves_a_walk_for_five_votes() {
        let mut state = C47::new();
        vote(&mut state, WALK, u16::MAX, 0);
        for _ in 0..5 {
            vote(&mut state, DOWNSTAIRS, 87, 0);
            assert_eq!(state.live(), Some(WALK));
        }
        vote(&mut state, UPSTAIRS, 87, 0);
        assert_eq!(state.live(), Some(STAIRS));
    }

    #[test]
    fn quiet_disagreement_expires_and_new_motion_needs_fresh_votes() {
        let mut state = C47::new();
        vote(&mut state, SIT, 64, 0);
        for _ in 0..11 {
            vote(&mut state, STAND, 100, 0);
            assert_eq!(state.live(), Some(SIT));
        }
        vote(&mut state, STAND, 100, 0);
        assert_eq!(state.live(), None);
        state.step(STAND, &[0; 12], 0, GYRO_COVERED | ROTATION);
        assert_eq!(state.live(), None);
        vote(&mut state, STAND, 0, 0);
        assert_eq!(state.live(), Some(STAND));
    }

    #[test]
    fn refined_override_and_tie_do_not_count_as_strong_leads() {
        let mut state = C47::new();
        let mut distances = [u16::MAX; 12];
        distances[STAND as usize] = 0;
        state.step(SIT, &distances, 0, GYRO_COVERED);
        assert_eq!((state.live(), state.due()), (None, None));
        vote(&mut state, STAND, 0, 0);
        assert_eq!((state.live(), state.due()), (None, None));
        vote(&mut state, STAND, 0, 0);
        assert_eq!(state.live(), Some(STAND));
        state.step(UNKNOWN, &distances, 48, 0);
        assert_eq!(state, C47::new());
    }
}
