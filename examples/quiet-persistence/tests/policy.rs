use forge_quiet::{
    Error,
    Evidence::{self, *},
    Kind, Limits, Quiet, Rule,
};

#[test]
fn nine_ticks_from_the_community_guide() {
    let rules = [Rule::new(2); 3];
    let mut q = Quiet::with_limits(
        &rules,
        Limits {
            uncertain: 3,
            stale: 4,
            max_gap: 1,
        },
    )
    .unwrap();
    let input = [
        State(0),
        State(0),
        State(1),
        Uncertain,
        State(1),
        State(1),
        State(1),
        State(2),
        State(1),
    ];
    let mut saved = Vec::new();
    let mut displayed = Vec::new();
    for (i, ev) in input.into_iter().enumerate() {
        let output = q.push(i as u64 + 1, ev).unwrap();
        displayed.push(output.live);
        if let Some(e) = output.event {
            assert_eq!(output.live, Some(e.label));
            saved.push((e.at, e.label, e.kind));
        }
    }
    assert_eq!(
        displayed,
        [
            None,
            Some(0),
            Some(0),
            Some(0),
            Some(0),
            Some(1),
            Some(1),
            Some(1),
            Some(1)
        ]
    );
    assert_eq!(saved, [(2, 0, Kind::Initial), (6, 1, Kind::Change)]);
}

#[test]
fn transition_is_optional_and_cannot_become_an_event() {
    let rules = [
        Rule::new(1),
        Rule::new(3).with_transition(2, 4),
        Rule::new(1),
    ];
    for (cue, needed) in [
        (Uncertain, 3),
        (Cue { from: 0, to: 1 }, 2),
        (Cue { from: 2, to: 1 }, 4),
        (Cue { from: 0, to: 2 }, 4),
    ] {
        let mut q = Quiet::new(&rules, 6, 1).unwrap();
        assert!(q.push(0, State(0)).unwrap().event.is_some());
        assert!(q.push(1, cue).unwrap().event.is_none());
        for n in 1..needed {
            assert!(q.push(1 + n, State(1)).unwrap().event.is_none());
            assert_eq!(q.pending().unwrap().needed, needed as u8);
        }
        assert_eq!(
            q.push(1 + needed, State(1)).unwrap().event.unwrap().kind,
            Kind::Change
        );
        assert!(q.pending().is_none());
    }
}

#[test]
fn no_stale_support_and_no_cue_shortcut_at_startup() {
    let rules = [Rule::new(1), Rule::new(2).with_transition(1, 3)];
    let mut q = Quiet::new(&rules, 4, 1).unwrap();
    let cue = Cue { from: 0, to: 1 };
    for (i, e) in [cue, State(1), State(0), cue, Uncertain, State(1), State(1)]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            q.push(i as u64, e).unwrap().event.is_some(),
            matches!(i, 2 | 6)
        );
    }
    q.reset();
    let _ = q.push(0, State(0)).unwrap();
    let _ = q.push(1, cue).unwrap();
    assert!(q.push(3, State(1)).unwrap().event.is_none());
    assert_eq!(q.pending().unwrap().needed, 2);
}

#[test]
fn gap_cancels_votes_and_unknown_never_duplicates_a_count() {
    let rules = [Rule::new(2).count_first(), Rule::new(2)];
    let mut q = Quiet::new(&rules, 2, 10).unwrap();
    assert!(q.push(0, State(0)).unwrap().event.is_none());
    assert!(q.push(11, State(0)).unwrap().event.is_none());
    assert_eq!(
        q.push(21, State(0)).unwrap().event.unwrap().kind,
        Kind::Change
    );
    assert_eq!(q.push(31, Uncertain).unwrap().live, Some(0));
    assert_eq!(q.push(32, Uncertain).unwrap().live, None);
    let _ = q.push(33, State(0)).unwrap();
    let back = q.push(34, State(0)).unwrap();
    assert_eq!(back.live, Some(0));
    assert!(back.event.is_none());
    q.gap();
    assert_eq!(q.live(), None);
    assert_eq!(q.push(34, State(1)), Err(Error::TimeOrder));
    let _ = q.push(35, State(0)).unwrap();
    assert!(q.push(36, State(0)).unwrap().event.is_none());
    q.reset();
    assert_eq!(q.push(0, State(1)).unwrap().live, None);
    assert_eq!(
        q.push(1, State(1)).unwrap().event.unwrap().kind,
        Kind::Initial
    );
}

#[test]
fn bad_rows_are_rejected_without_advancing_or_double_voting() {
    let rules = [Rule::new(2); 2];
    let mut q = Quiet::new(&rules, 3, 10).unwrap();
    let _ = q.push(13, State(1)).unwrap();
    let before = q.pending();
    for (at, e, err) in [
        (20, State(2), Error::Label),
        (20, Cue { from: 2, to: 1 }, Error::Label),
        (20, Cue { from: 1, to: 1 }, Error::Label),
        (13, State(1), Error::TimeOrder),
        (12, State(0), Error::TimeOrder),
    ] {
        assert_eq!(q.push(at, e), Err(err));
        assert_eq!(q.pending(), before);
    }
    assert_eq!(q.push(14, State(1)).unwrap().event.unwrap().at, 14);
}

#[test]
fn rejects_out_of_range_policies() {
    for rule in [
        Rule::new(0),
        Rule::new(2).with_transition(0, 3),
        Rule::new(2).with_transition(3, 3),
        Rule::new(2).with_transition(1, 1),
    ] {
        assert!(Quiet::new(&[rule], 2, 1).is_err());
    }
    assert!(Quiet::new(&[], 2, 1).is_err());
    assert!(Quiet::new(&[Rule::new(1); 257], 2, 1).is_err());
    assert!(Quiet::new(&[Rule::new(1)], 0, 1).is_err());
    assert!(Quiet::new(&[Rule::new(1)], 2, 0).is_err());
}

#[test]
fn max_vote_and_label_are_reachable_without_wrapping() {
    let rules = [Rule::new(255); 256];
    let mut q = Quiet::new(&rules, 2, 1).unwrap();
    for i in 1..255 {
        assert_eq!(q.push(i, State(255)).unwrap().live, None);
    }
    assert_eq!(q.push(255, State(255)).unwrap().live, Some(255));
    assert!(q.push(u64::MAX, State(255)).unwrap().event.is_none());
    assert_eq!(q.push(0, State(255)), Err(Error::TimeOrder));
}

#[test]
fn score_adapter_abstains_on_ties_and_handles_limits() {
    let rules = [Rule::new(1); 3];
    let q = Quiet::new(&rules, 4, 1).unwrap();
    assert_eq!(q.costs(&[0, 0, 9], 0), Ok(Uncertain));
    assert_eq!(q.costs(&[65535; 3], 1), Ok(Uncertain));
    assert_eq!(q.costs(&[7, 5, 8], 3), Ok(Uncertain));
    assert_eq!(q.costs(&[7, 5, 8], 2), Ok(State(1)));
    assert_eq!(q.costs(&[65535, 65535, 0], 65535), Ok(State(2)));
    assert_eq!(q.costs(&[0, 1], 0), Err(Error::Label));
}
#[test]
fn exclusive_adapter_checks_bit_range_and_abstains_on_ambiguous_masks() {
    for (mask, expected) in [
        (0, Uncertain),
        (1, State(0)),
        (2, State(1)),
        (4, State(2)),
        (5, Uncertain),
    ] {
        assert_eq!(Evidence::exclusive_mask(mask, 3), Ok(expected));
    }
    assert_eq!(Evidence::exclusive_mask(8, 3), Err(Error::Label));
    assert_eq!(Evidence::exclusive_mask(1 << 63, 64), Ok(State(63)));
    assert_eq!(Evidence::exclusive_mask(7, 0), Err(Error::Label));
    assert_eq!(Evidence::exclusive_mask(1, 65), Err(Error::Label));
}

#[test]
fn abstentions_and_competing_candidates_have_distinct_deadlines() {
    let rules = [Rule::new(1), Rule::new(3), Rule::new(3)];
    let limits = Limits {
        uncertain: 3,
        stale: 4,
        max_gap: 1,
    };
    assert!(Quiet::with_limits(
        &rules,
        Limits {
            uncertain: 5,
            ..limits
        }
    )
    .is_err());
    let mut q = Quiet::with_limits(&rules, limits).unwrap();
    for (t, e) in [
        State(0),
        Uncertain,
        Uncertain,
        Uncertain,
        State(0),
        State(1),
        State(2),
        State(1),
        State(2),
    ]
    .into_iter()
    .enumerate()
    {
        let u = q.push(t as u64, e).unwrap();
        assert_eq!(u.live.is_none(), matches!(t, 3 | 8));
        assert_eq!(u.event.is_some(), t == 0);
    }
}
