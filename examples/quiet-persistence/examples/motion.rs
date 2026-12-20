//! Synthetic score trace for the C47 clock. No raw recordings or model required.
use forge_quiet::{c47::*, Kind, Motion};

fn main() {
    let mut stream = Motion::new();
    let mut events = Vec::new();
    for (frame, winner) in [
        (255, STAND),
        (319, STAND_TO_SIT),
        (351, SIT),
        (367, SIT),
        (383, SIT),
        (447, SIT_TO_STAND),
        (479, STAND),
        (495, STAND),
    ] {
        let mut costs = [300u16; 12];
        costs[winner as usize] = 100;
        let update = stream.push(frame, winner, &costs, GYRO_COVERED).unwrap();
        println!(
            "frame {frame} raw={winner} live={:?} next={:?}",
            update.live,
            stream.next_frame()
        );
        if let Some(event) = update.event {
            events.push((event.at, event.label, event.kind));
        }
    }
    assert_eq!(
        events,
        [
            (255, STAND, Kind::Initial),
            (367, SIT, Kind::Change),
            (495, STAND, Kind::Change)
        ]
    );
    println!("Recorded {events:?}");
}
