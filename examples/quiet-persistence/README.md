# Quiet persistence for multiclass streams

Use this small Rust library when a classifier gives you a label every window and you want to know **what is happening now** and **what changed**. Feed each observation once. Draw the current state and save the changes from the same result.

| Your input | Start here |
| --- | --- |
| A different model, any sensor, ordered observations, one state at a time | [Quiet](src/policy.rs). Choose your own rules. No motion labels or timing assumptions. |
| The twelve C47-compatible answers, original distances and motion flags | [Motion](src/motion.rs) with the optional [C47 decision step](src/c47.rs). Preserves the motion-specific rules, including extra checks. |
| Multiple activities can be true together | Use a separate stream per independent decision, or specify a joint state space. One exclusive stream cannot preserve a mixture. |

This is caller code. The library uses `no_std`, no heap allocation, no unsafe code and no dependencies. The command-line examples use Rust's standard library. Neither a Forge installation nor a model download is needed to run them. The component contains no training data, classifier weights, radio or storage driver. Adding it to a project does not change the Forge executable or its export format.

## Try it in a minute

From this folder, with a stable Rust toolchain and a host linker, run the following commands. Tested on Windows with Rust 1.90.

```text
cargo test --locked --offline --all-features
cargo test --locked --offline --example replay
cargo run --locked --offline --example motor
cargo run --locked --offline --features c47 --example motion
```

The [motor example](examples/motor.rs) uses three synthetic classes. It confirms Idle at 100 ms, Loaded at 600 ms and Coasting at 1,100 ms. At 800 ms it receives just one Coasting vote. The application still displays Loaded and records nothing. If that brief movement mattered to your customer, you just found a miss.

## Replay your own outputs

Export a single chronological stream from a frozen model. Each line has an increasing nonnegative integer time and one observation separated by whitespace. Use consistent units. Comments start with `#`. Run once per source and session.

| Observation | Meaning |
| --- | --- |
| `2` | Accepted output label 2. Labels start at zero. |
| `?` | No accepted candidate, including a rejected score or tie. |
| `0>1` | Cue from 0 toward 1. It can affect the next streak, never confirm 1 alone. |
| `m=4` | Decimal bit mask with only bit 2 set. Zero or multiple hits abstain. Out-of-range bits fail. |

In PowerShell, compare three policies on the [same file](examples/motor.txt). For a POSIX shell, replace `Get-Content examples/motor.txt` with `cat examples/motor.txt`.

```powershell
Get-Content examples/motor.txt | cargo run --quiet --locked --offline --example replay -- 1 150 1 1 1
Get-Content examples/motor.txt | cargo run --quiet --locked --offline --example replay -- 4 150 2 3 2
Get-Content examples/motor.txt | cargo run --quiet --locked --offline --example replay -- 4 150 2 3/2/4 2
```

The first two arguments are the display expiry in observations and the maximum gap in source time units. The rest are rules in label order. `3/2/4` requires three consecutive destination votes normally, two after a matching cue and four after a conflicting cue. A single number sets all three counts equal. Add `+` to count that label as an event even if it is the first confirmed label.

| Policy | First Loaded | Coasting at 800 ms | Final Coasting |
| --- | ---: | --- | ---: |
| Immediate | 500 ms | Counted | 1,000 ms |
| Fixed | 700 ms | Suppressed | 1,100 ms |
| Cue support | 600 ms | Suppressed | 1,100 ms |

The CSV shows `time,input,live,pending,seen,need,event`. Blank live means undecided. Blank event means no new entry at that instant. A nonzero process exit invalidates the entire output. Never count partial output, a missing read or a timeout as a successful empty run. These fixtures illustrate mechanics, not an accuracy benchmark.

## Add it to an application

Use a path dependency from your own Cargo project. Point the path to this folder. No registry publication is required.

```toml
[dependencies]
forge-quiet = { path = "../forge-community/examples/quiet-persistence" }
```

```rust
use forge_quiet::{Evidence, Kind, Limits, Quiet, Rule};

let rules = [Rule::new(2), Rule::new(3).with_transition(2, 4), Rule::new(2)];
let limits = Limits { uncertain: 3, stale: 5, max_gap: 150 };
let mut q = Quiet::with_limits(&rules, limits).unwrap();

// One source. Replace this array with chronological model output.
for (at, input) in [(0, Evidence::State(0)), (100, Evidence::State(0)),
                    (200, Evidence::Cue { from: 0, to: 1 }),
                    (300, Evidence::State(1)), (400, Evidence::State(1))] {
    let u = q.push(at, input).unwrap();
    println!("display {:?}", u.live);
    if let Some(e) = u.event {
        match e.kind {
            Kind::Initial => println!("baseline {} at {}", e.label, e.at),
            Kind::Change => println!("store {} at {}", e.label, e.at),
        }
    }
}
```

In production, handle `Result` explicitly. Label IDs outside the table, self-directed cues, invalid thresholds and out-of-order times fail without voting. The examples unwrap known fixtures. If an error means a dropped observation, call `gap()` before continuing.

### Connect model outputs

- **Class IDs.** Map the model's stable output IDs to your own contiguous label table. Route transitions separately. Do not use an arbitrary class as unknown.
- **Costs.** `q.costs(&[15, 3, 22], 4)` accepts label 1. Lower wins. Equal best costs or leads below four abstain. Apply an absolute rejection threshold first if all classes can be poor matches. Do not feed probabilities or larger-is-better scores as distances.
- **Independent graphs.** `Evidence::exclusive_mask(mask, 3)` accepts a single hit among three bits. The [multiclass sensor example](../multiclass-sensor/README.md) emits `forge_mask` per fixture. Its test rows are independent windows. Use them to test the adapter only. Obtain a time-ordered stream before evaluating persistence.

### State and recording contract

1. Keep one instance per source and session. Feed only fresh observations. The confirmation time is the time of the deciding observation. It can lag physical onset.
2. A cue must immediately precede the first vote of a streak. It uses one stale tick. If the display expires on that tick, the cue is lost. Otherwise a matching source and destination can shorten the streak, and a conflict can lengthen it. The streak keeps its threshold. A different candidate, abstention or new cue interrupts the streak. Without a cue, ordinary votes still work. Each rule must satisfy `1 <= supported <= normal <= conflicting <= 255`.
3. A refresh of the current label clears the pending streak. Consecutive abstentions can blank the display early. The stale limit also covers alternating competitors. A developing streak can still finish after display expiry. `Quiet::new` uses the same limit for both. With `Quiet::with_limits`, require `1 <= uncertain <= stale <= 255` and a positive `max_gap`.
4. A time difference greater than `max_gap` clears the display, pending votes and cue before the new observation. A watchdog must call `gap()` if the source stops entirely. Preserve the session clock. Temporary uncertainty or a gap followed by the same label creates no duplicate. A different confirmed label records the new observation, without estimating what happened during the gap. Use `reset()` for a new session or clock origin.
5. Save the initial state separately unless a rule calls for `count_first()`. Pass each subsequent event unchanged to storage. Use a session ID and confirmation time for retries. Track gaps, write failures, overflow and successful completion separately. Test retrieval against the original event list including order and timestamps. Never run a second vote in the recorder.

## When to use the C47 profile

Enable `features = ["c47"]` on the path dependency. Start with the [synthetic chair sequence](examples/motion.rs). It exercises the same confirmation step that drove live and recorded decisions in the [Movesense demonstration](../../benchmarks/movesense-multiclass.md). The demonstration ran the original C code on the sensor. This Rust implementation was checked against that decision step on the host.

| Input | C47 contract |
| --- | --- |
| Regular clock | Prepared 50 Hz frames, first complete 256-frame window, then every 64 frames. Supply increasing, unwrapped frame indices. |
| Scores | Refined winner and all 12 original unsigned 16-bit distances in the original units. The refined winner can have a negative raw margin. |
| Raw IDs | 0 Walk, 1 Upstairs, 2 Downstairs, 3 Sit, 4 Stand, 5 Lie. IDs 6–11 are Stand→Sit, Sit→Stand, Sit→Lie, Lie→Sit, Stand→Lie, Lie→Stand. |
| Motion | `gyro_flags` uses the latest 64 synchronized XYZ gyro triples at 1,024 units per radian per second. Two frames at or above 0.5 rad/s mark rotation. |
| Output | 0 Walk, 1 Stairs in either direction, 3 Sit, 4 Stand, 5 Lie or undecided. A first posture is a baseline. A first walk or stairs is a counted event. |

After each `Motion::push`, read `next_frame()`. A recheck can be due 16, 32 or 48 frames after the ordinary decision. Score a **new** window ending on that frame. Keep the regular stride and calibration clock intact. If required input is missing, call `gap()`, clear upstream history and warm up again. Unexpected frame numbers return an error without consuming the observation. The low-level `C47::step` mirrors the original more permissive offset handling for differential replay. Prefer the checked clock.

The [regression test](tests/reference.rs) replays 807,487 synthetic calls and checks a fingerprint of the sequence of 16-byte states against the reference result. The original host comparison checked each call directly against the C implementation. Run `cargo test --locked --offline --features c47 --test reference` to detect behavior changes without needing the sensor, original model or recordings.

The 16-byte figure is the C47 policy state alone. Measure the complete wrapper, rule table, model, buffers, feature extraction, stack and application on your own target. The motion thresholds depend on this score scale, sampling cadence and mount. Do not transfer them to another task by renaming labels.

## Agent handoff

> Freeze my model and class map. Preserve whole sessions and timestamps. Replay immediate output, fixed confirmation and cue support on the same development streams. Include startup, no-cue changes, conflicting cues, ties, gaps, short events and long steady states. Report wrong and undecided time, false changes per hour, missed short events and confirmation delay per class. Show the first trace where the policies disagree. Check that live and saved events match after retrieval. Freeze the chosen rules before testing untouched sessions. Keep recordings and weights local.

For evaluation design see the [multiclass guide](../../docs/MULTICLASS_SENSOR_GUIDE.md#6-confirm-a-state-and-log-an-event) and [perception layer comparisons](../../docs/PERCEPTION_LAYERS.md).
