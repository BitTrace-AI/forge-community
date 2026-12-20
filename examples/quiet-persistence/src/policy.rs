use crate::{Error, Timeline, Update};

/// Consecutive destination observations needed to accept a label.
/// Thresholds are per class. No cue is ever required for a decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    /// Votes on a normal path, including startup.
    pub votes: u8,
    /// Votes after a compatible direction cue.
    pub supported: u8,
    /// Votes after an incompatible direction cue.
    pub conflicting: u8,
    /// If this is the first label in a session, count it as an activity.
    pub first_is_event: bool,
}

impl Rule {
    /// Use the same count on all paths. Separate the initial state by default.
    pub const fn new(votes: u8) -> Self {
        Self {
            votes,
            supported: votes,
            conflicting: votes,
            first_is_event: false,
        }
    }

    /// Require 1 <= supported <= votes <= conflicting.
    pub const fn with_transition(mut self, supported: u8, conflicting: u8) -> Self {
        self.supported = supported;
        self.conflicting = conflicting;
        self
    }

    /// Count this label even when it is the first confirmed activity.
    pub const fn count_first(mut self) -> Self {
        self.first_is_event = true;
        self
    }
}

/// One chronological model output. A cue is its own observation, never a vote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// A candidate class that passed the model-specific acceptance checks.
    State(u8),
    /// Directional evidence may affect the next streak if a current state exists.
    Cue {
        /// Expected source label.
        from: u8,
        /// Suggested destination label.
        to: u8,
    },
    /// No accepted candidate. Interrupted streaks must start over.
    Uncertain,
}

impl Evidence {
    /// Map the independent binary graph outputs in the community exercise to
    /// one exclusive label. Zero or multiple hits abstain. Bit zero is label zero.
    /// Use separate streams when simultaneous labels actually are valid.
    pub fn exclusive_mask(mask: u64, labels: usize) -> Result<Self, Error> {
        if !(1..=64).contains(&labels) || (labels < 64 && mask >> labels != 0) {
            return Err(Error::Label);
        }
        Ok(if mask.is_power_of_two() {
            Self::State(mask.trailing_zeros() as u8)
        } else {
            Self::Uncertain
        })
    }
}

/// Why a change is still pending. The threshold is fixed for this streak.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pending {
    /// Candidate label.
    pub label: u8,
    /// Consecutive accepted observations so far.
    pub seen: u8,
    /// Observations required on this path.
    pub needed: u8,
}

/// Expiry thresholds for one stream. All three limits must be positive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Clear the display at this many consecutive abstentions.
    pub uncertain: u8,
    /// Clear it at this many ticks without confirming or refreshing a state,
    /// including conflicting candidates. Must be at least `uncertain`.
    pub stale: u8,
    /// Greatest allowed time difference between successive observations.
    pub max_gap: u64,
}

/// Configurable confirmation for one source. Holds a borrowed table, no samples.
pub struct Quiet<'a> {
    rules: &'a [Rule],
    limits: Limits,
    uncertain: u8,
    last_at: Option<u64>,
    live: Option<u8>,
    stale: u8,
    cue: Option<(u8, u8)>,
    pending: Option<Pending>,
    timeline: Timeline,
}

impl<'a> Quiet<'a> {
    /// Expire the displayed label after `expiry` consecutive observations without
    /// confirmation or refresh. A time delta greater than `max_gap` also clears
    /// pending evidence before processing the new observation.
    pub fn new(rules: &'a [Rule], expiry: u8, max_gap: u64) -> Result<Self, Error> {
        Self::with_limits(
            rules,
            Limits {
                uncertain: expiry,
                stale: expiry,
                max_gap,
            },
        )
    }

    /// Configure an earlier expiry for consecutive abstentions.
    pub fn with_limits(rules: &'a [Rule], limits: Limits) -> Result<Self, Error> {
        if !(1..=256).contains(&rules.len())
            || limits.uncertain == 0
            || limits.stale < limits.uncertain
            || limits.max_gap == 0
            || rules
                .iter()
                .any(|r| r.supported == 0 || r.supported > r.votes || r.votes > r.conflicting)
        {
            return Err(Error::Configuration);
        }
        Ok(Self {
            rules,
            limits,
            uncertain: 0,
            last_at: None,
            live: None,
            stale: 0,
            cue: None,
            pending: None,
            timeline: Timeline::default(),
        })
    }

    /// Start a new recording or source, including a new time origin.
    pub fn reset(&mut self) {
        self.gap();
        self.last_at = None;
        self.timeline = Timeline::default();
    }

    /// Invalidate stale evidence on missing input, even if no new row arrives.
    /// Preserve event identity and timestamp ordering within this session.
    pub fn gap(&mut self) {
        self.live = None;
        self.stale = 0;
        self.uncertain = 0;
        self.pending = None;
        self.cue = None;
    }

    /// Latest displayed label. Call [Self::gap] when an independent watchdog expires.
    pub fn live(&self) -> Option<u8> {
        self.live
    }

    /// Expose the pending vote count to make replays inspectable.
    pub fn pending(&self) -> Option<Pending> {
        self.pending
    }

    /// Reduce an ordered vector of lower-is-better costs. The best cost must
    /// beat the next by at least `min_lead`. Ties always abstain. If your model
    /// has an absolute rejection threshold, apply that separately.
    pub fn costs(&self, values: &[u16], min_lead: u16) -> Result<Evidence, Error> {
        if values.len() != self.rules.len() || values.len() < 2 {
            return Err(Error::Label);
        }
        let (mut best, mut second, mut id) = (u16::MAX, u16::MAX, 0);
        for (i, &x) in values.iter().enumerate() {
            if x < best {
                second = best;
                best = x;
                id = i as u8;
            } else if x < second {
                second = x;
            }
        }
        Ok(if best == second || second - best < min_lead {
            Evidence::Uncertain
        } else {
            Evidence::State(id)
        })
    }

    /// Consume one fresh observation. Validate first so a retry cannot double-vote.
    /// Use one monotonically increasing clock (sample index or elapsed time).
    pub fn push(&mut self, at: u64, evidence: Evidence) -> Result<Update, Error> {
        let outside = |id: u8| id as usize >= self.rules.len();
        match evidence {
            Evidence::State(id) if outside(id) => return Err(Error::Label),
            Evidence::Cue { from, to } if from == to || outside(from) || outside(to) => {
                return Err(Error::Label)
            }
            _ => {}
        }
        if let Some(last) = self.last_at {
            if at <= last {
                return Err(Error::TimeOrder);
            }
            if at - last > self.limits.max_gap {
                self.gap();
            }
        }
        self.last_at = Some(at);

        self.uncertain = match evidence {
            Evidence::Uncertain => self.uncertain.saturating_add(1),
            _ => 0,
        };
        let cue = self.cue.take();
        let pending = self.pending.take();
        self.stale = self.stale.saturating_add(1);
        match evidence {
            Evidence::State(label) if self.live == Some(label) => self.stale = 0,
            Evidence::State(label) => {
                let rule = self.rules[label as usize];
                let mut streak = match pending {
                    Some(old) if old.label == label => old,
                    _ => {
                        let needed = match (self.live, cue) {
                            (Some(current), Some((from, to))) if from == current && label == to => {
                                rule.supported
                            }
                            (Some(_), Some(_)) => rule.conflicting,
                            _ => rule.votes,
                        };
                        Pending {
                            label,
                            seen: 0,
                            needed,
                        }
                    }
                };
                streak.seen += 1; // A stored streak is always shorter than its u8 threshold.
                if streak.seen >= streak.needed {
                    self.live = Some(label);
                    self.stale = 0;
                } else {
                    self.pending = Some(streak);
                }
            }
            Evidence::Cue { from, to } if self.live.is_some() => self.cue = Some((from, to)),
            _ => {}
        }
        if self.stale >= self.limits.stale || self.uncertain >= self.limits.uncertain {
            self.live = None;
            self.cue = None;
        }
        let count_first = self
            .live
            .is_some_and(|id| self.rules[id as usize].first_is_event);
        Ok(self.timeline.update(at, self.live, count_first))
    }
}
