//! Confirm changes in one stream of mutually exclusive classifier outputs.
//!
//! Feed each observation once. Show [`Update::live`] and route [`Update::event`]
//! to all consumers. Use [`Quiet`] for a new model and `Motion` (feature `c47`) only for
//! C47-compatible inputs. All time values are caller supplied.
//!
//! ```
//! use forge_quiet::{Quiet, Rule, Evidence::*, Kind};
//! let rules = [Rule::new(2), Rule::new(3).with_transition(1, 4)];
//! let mut q = Quiet::new(&rules, 4, 150).unwrap();
//! assert_eq!(q.push(0, State(0)).unwrap().live, None);
//! let start = q.push(100, State(0)).unwrap().event.unwrap();
//! assert_eq!(start.kind, Kind::Initial);
//! assert_eq!(q.push(200, Cue { from: 0, to: 1 }).unwrap().live, Some(0));
//! let change = q.push(300, State(1)).unwrap().event.unwrap();
//! assert_eq!((change.label, change.at, change.kind), (1, 300, Kind::Change));
//! assert!(q.push(400, State(1)).unwrap().event.is_none());
//! ```
#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(feature = "c47")]
pub mod c47;
#[cfg(feature = "c47")]
mod motion;
#[cfg(feature = "c47")]
pub use motion::{gyro_flags, Motion};

mod policy;
pub use policy::{Evidence, Limits, Pending, Quiet, Rule};

/// How the recipient should interpret a new confirmed label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Starting state. Store separately from counted changes.
    Initial,
    /// New named activity. Includes a first observation if its rule requests it.
    Change,
}

/// One confirmation. The stream ID and session boundary belong to the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    /// Source time of confirmation, not estimated onset.
    pub at: u64,
    /// Index in the output label table.
    pub label: u8,
    /// Initial state or countable activity.
    pub kind: Kind,
}

/// Result shared by the live display and recorder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "Use the same update for display and recording"]
pub struct Update {
    /// Current label. None means undecided, including during warmup.
    pub live: Option<u8>,
    /// Emitted once per distinct confirmed label. Unknown never creates an event.
    pub event: Option<Event>,
}

/// Input errors leave the stream unchanged. Do not interpret errors as empty runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Require 1..=256 labels, positive timeouts and valid confirmation counts.
    Configuration,
    /// Unknown ID, invalid cue, or input vector of the wrong size.
    Label,
    /// Timestamp does not strictly advance.
    TimeOrder,
    /// Expected this specific C47 frame. A missing frame requires a fresh window.
    ExpectedFrame(u64),
    /// The next C47 frame would overflow u64.
    TimeOverflow,
}

// The event history outlives temporary uncertainty and sensor gaps. Clearing
// the display does not start a new session or count the same activity twice.
#[derive(Default)]
struct Timeline {
    last: Option<u8>,
}

impl Timeline {
    fn update(&mut self, at: u64, live: Option<u8>, first_is_event: bool) -> Update {
        let event = live.filter(|&label| self.last != Some(label)).map(|label| {
            let kind = if self.last.is_none() && !first_is_event {
                Kind::Initial
            } else {
                Kind::Change
            };
            self.last = Some(label);
            Event { at, label, kind }
        });
        Update { live, event }
    }
}
