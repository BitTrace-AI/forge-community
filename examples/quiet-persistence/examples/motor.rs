//! Synthetic example. Each row represents a new 100 ms observation.
//! A class with a lower cost is a closer match. Keep ties undecided.
use forge_quiet::{Evidence, Kind, Quiet, Rule};

fn main() {
    let labels = ["idle", "loaded", "coasting"];
    let rules = [
        Rule::new(2),
        Rule::new(3).with_transition(2, 4),
        Rule::new(2),
    ];
    let mut filter = Quiet::new(&rules, 4, 150).unwrap();
    let estimate = |costs: [u16; 3]| filter.costs(&costs, 4).unwrap();
    let rows = [
        estimate([1, 30, 44]),
        estimate([1, 31, 42]), // initial idle state
        estimate([24, 11, 10]),
        estimate([2, 39, 42]),            // ambiguous, then refresh
        Evidence::Cue { from: 0, to: 1 }, // separate ramp cue at 400 ms
        estimate([20, 1, 30]),
        estimate([18, 2, 34]), // corroborate loaded
        estimate([20, 2, 32]),
        estimate([12, 23, 1]), // one brief coasting prediction
        estimate([28, 2, 36]),
        estimate([20, 29, 2]),
        estimate([19, 27, 2]),
    ];
    let mut saved = Vec::new();
    for (i, evidence) in rows.into_iter().enumerate() {
        let update = filter.push(i as u64 * 100, evidence).unwrap();
        let display = update.live.map_or("?", |id| labels[id as usize]);
        println!(
            "{:4} ms  {:?}  live={display}  pending={:?}",
            i * 100,
            evidence,
            filter.pending()
        );
        if let Some(event) = update.event {
            println!(
                "         {:?} {} at {} ms",
                event.kind, labels[event.label as usize], event.at
            );
            // Persist the same confirmation. Do not vote again in the recorder.
            saved.push((event.at, event.label, event.kind));
        }
    }
    assert_eq!(
        saved,
        [
            (100, 0, Kind::Initial),
            (600, 1, Kind::Change),
            (1100, 2, Kind::Change)
        ]
    );
}
