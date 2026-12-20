#![cfg(feature = "c47")]
use forge_quiet::{c47::*, gyro_flags, Error, Kind, Motion};

fn strong(winner: u8) -> [u16; 12] {
    let mut d = [100; 12];
    d[winner as usize] = 0;
    d
}

#[test]
fn recheck_cannot_add_a_vote_or_move_the_regular_clock() {
    let mut m = Motion::new();
    let mut weak = strong(SIT);
    weak[SIT as usize] = 99;
    assert_eq!(m.next_frame(), None);
    assert_eq!(m.push(255, SIT, &weak, 1).unwrap().live, None);
    assert_eq!(m.next_frame(), Some(271));
    let before = m.state().snapshot();
    assert_eq!(m.push(255, SIT, &weak, 1), Err(Error::TimeOrder));
    assert_eq!(m.push(270, SIT, &weak, 1), Err(Error::ExpectedFrame(271)));
    assert_eq!(m.push(319, SIT, &weak, 1), Err(Error::ExpectedFrame(271)));
    assert_eq!(m.state().snapshot(), before);
    let initial = m.push(271, SIT, &weak, 1).unwrap().event.unwrap();
    assert_eq!((initial.at, initial.kind), (271, Kind::Initial));
    assert_eq!(m.next_frame(), Some(319));
    assert!(m.push(319, SIT, &weak, 1).unwrap().event.is_none());
}

#[test]
fn gait_is_counted_at_start_and_survives_reacquisition() {
    let mut m = Motion::new();
    let saved = m.push(255, WALK, &strong(WALK), 1).unwrap().event.unwrap();
    assert_eq!((saved.at, saved.kind), (255, Kind::Change));
    m.gap();
    assert_eq!(m.next_frame(), None);
    assert_eq!(m.state().live(), None);
    assert_eq!(m.push(100, WALK, &strong(WALK), 1), Err(Error::TimeOrder));
    assert!(m.push(800, WALK, &strong(WALK), 1).unwrap().event.is_none());
    m.reset();
    assert!(m.push(255, WALK, &strong(WALK), 1).unwrap().event.is_some());
}

#[test]
fn stair_directions_share_one_count() {
    let mut m = Motion::new();
    let mut count = 0;
    for i in 0..10 {
        let y = if i % 2 == 0 { DOWNSTAIRS } else { UPSTAIRS };
        if let Some(event) = m.push(255 + 64 * i, y, &strong(y), 1).unwrap().event {
            assert_eq!(
                (event.at, event.label, event.kind),
                (447, STAIRS, Kind::Change)
            );
            count += 1;
        }
    }
    assert_eq!(count, 1);
}

#[test]
fn cue_rechecks_need_new_evidence_and_may_create_a_change() {
    let mut m = Motion::new();
    for (at, id) in [(255, STAND), (319, STAND_TO_SIT), (351, SIT), (367, SIT)] {
        let decision = m.push(at, id, &strong(id), 1).unwrap();
        if at == 367 {
            assert_eq!(decision.event.unwrap().label, SIT);
            assert_eq!(decision.live, Some(SIT));
        } else {
            assert_eq!(decision.live, Some(STAND));
            assert_eq!(decision.event.is_some(), at == 255);
        }
    }
    assert_eq!(m.next_frame(), Some(383));
}

#[test]
fn frame_overflow_fails_without_mutating_state() {
    let mut m = Motion::new();
    assert_eq!(
        m.push(u64::MAX - 63, SIT, &strong(SIT), 1),
        Err(Error::TimeOverflow)
    );
    assert_eq!(m.next_frame(), None);
    assert!(m.push(u64::MAX - 64, SIT, &strong(SIT), 1).is_ok());
    assert_eq!(m.next_frame(), Some(u64::MAX));
    assert_eq!(
        m.push(u64::MAX, SIT, &strong(SIT), 1),
        Err(Error::TimeOverflow)
    );
}

#[test]
fn rotation_requires_two_frames_and_handles_extreme_values() {
    let mut gyro = [[0; 3]; 64];
    gyro[0] = [i16::MIN; 3];
    gyro[63] = [0, 511, 0];
    assert_eq!(gyro_flags(&gyro), GYRO_COVERED);
    gyro[63] = [0, 0, -512];
    assert_eq!(gyro_flags(&gyro), GYRO_COVERED | ROTATION);
}
