# Building a multiclass sensor classifier with Forge

A machine changes operating mode. A person gets up from a chair. A microphone picks up a short command. In each case you need to decide **what evidence distinguishes the classes, when to act, and what to do if the evidence is weak**.

Use this guide with [AGENTS.md](../AGENTS.md) and the [build decision graph](agent/build-decision-graph.json). It covers both individual observations and continuous streams. The same procedure transfers to a new sensor. The inputs, class definitions, thresholds and timing have to earn their place on that sensor.

| Start here | What you will learn |
| --- | --- |
| [Run the public Windows example](../examples/multiclass-sensor/README.md) | Fit three binary graphs on synthetic vibration measurements and combine their decisions. Check silence and conflicting evidence. |
| [Replay an ordered stream with Quiet](../examples/quiet-persistence/README.md) | Compare immediate decisions, fixed confirmation and optional transition cues in a small Rust component. |
| [Follow a model from recordings to a working sensor](../benchmarks/movesense-multiclass.md) | See how a custom Forge build used a shared classifier, selective checks and one confirmation rule for live and recorded motion. |
| [Give your agent a brief](#a-brief-to-give-your-agent) | Define the job and decide which evidence your team needs before investing in a full search. |

## 1. Define three outputs before building

Start with a short recording and write down the expected result by hand. Ask the person who will use it which distinctions would change their next action.

| Output | Motor example | Decision to make |
| --- | --- | --- |
| Window prediction | The latest samples favor running under load. | Does the label describe the last sample, the dominant state in the window, or an event anywhere in it? |
| Current state | The motor has settled under load. | How long can we wait to confirm the state? When should an old answer expire? |
| Recorded event | The motor entered the loaded state once. | Should the log contain the onset, confirmation time, duration, or all three? Does an initial state count? |

A classifier can score well on windows and still produce a poor log. A hundred correct windows during one long run can hide a missed two-second stop. Count both.

- **Exclusive states.** A device can be in one valid state at a time. Define what to show for weak, missing or contradictory evidence.
- **Coexisting events.** A leak and a bearing fault may occur together. Keep simultaneous detections if they are meaningful. Do not force this problem into a single winning class.
- **Transitions.** A ramp in current may support a change of load. Give the ramp a user-visible label only if the user needs to act on the ramp itself.
- **Single clips.** If each input is an independent item, reset between items. Skip temporal smoothing unless the application genuinely has ordered history.

Agree on a scorecard before fitting. Give every important class a minimum recall, an acceptable false-alarm rate or precision, a delay limit, and enough independently verified examples to assess it. Record how long the system may report uncertainty. Specify the total device budget and the part available for inference.

## 2. Establish what the sensor can tell you

**Split first.** Assign whole people, machines, sites or recording sessions to training, development and final assessment before creating windows. Choose the unit that matches the claim. A new session from a familiar motor cannot establish transfer to a new motor. Keep related clips, shifts and augmentations with the original. Seal the final set.

Write a signal contract that another agent can implement without seeing your workstation.

| Record | Include |
| --- | --- |
| Acquisition | Channels and units, sample clock, axis order or placement, calibration, saturation, dropouts and allowed jitter |
| Input construction | Filter and resampler, causal lookback, hop, exact label boundary, warm-up and reset behavior |
| Numerical representation | Scalar type, scaling, rounding, clipping, feature order and byte order. Keep a small known input and its prepared bytes. |
| Evidence | Recording group, annotation source, trustworthy intervals, uncertain boundaries and exclusions. Keep group IDs and labels out of model inputs. |
| Device | Available flash and RAM, buffer length, worst permitted processing time per hop and energy target |

Fit scales, cut points and references on training data. For a reference that updates in use, reproduce its startup and updates using only samples available by that instant. Test a device that powers up midway through an activity. Do not initialize a test from a known answer.

**Choose time scales from the signal.** Measure how long the shortest event lasts, how fast a repeating pattern cycles and how far apart confusing changes occur. Try a short view for the onset and a longer one for context. A window of `N` frames sampled at `f` Hz contains `N / f` seconds of samples. A hop of `H` frames gives a regular decision every `H / f` seconds. The first full window, evidence required for confirmation and transport all contribute to response time.

| Signal | Candidate observations | Hard contrast to collect |
| --- | --- | --- |
| Vibration | Band energies, ratios, changes in speed, impulse spacing | A speed change versus a fault at constant speed |
| Pressure and current | Slopes, plateau, lag between channels, recovery time | Normal startup versus a persistent restriction |
| Inertial motion | Gravity direction, rotation, periodicity and loading over several spans | A forward lean versus leaving a chair |
| Audio | Band energy over time, onset shape and quiet intervals | A target sound versus a similar sound from another source |

Forge projects can start with labeled, unlabeled or mixed recordings. Use verified labels where available. For gaps, follow [BitLearn commissioning](BITLEARN_COMMISSIONING.md) and the [multisignal runbook](BITLEARN_MULTISIGNAL_RUNBOOK.md). Keep verified, provisional and unknown examples distinct. A recurring cluster needs independent evidence before it can carry a named fault label. If critical states remain indistinguishable, show the user a matched pair and identify the next measurement to collect.

## 3. Choose a route the release supports

Record the package version, variant, digest and platform. Follow [Get started](GETTING_STARTED.md) to check the executable’s capabilities, workflow instructions and schema. Check training **and** export for the intended target. Use the release schema to translate a model diagram into supported commands.

On Windows, read the extracted package’s `README.md` and inspect `windows_preview` in the output of `.\forge.exe agent-workflow`. This profile takes precedence over the shared descriptions of N-class features. See the [Windows CPU starter](../examples/windows-cpu-starter/README.md) for the package-specific checks. Inspect the supported stages from the extraction folder in PowerShell.

```powershell
.\forge.exe agent-workflow | ConvertFrom-Json | Select-Object -ExpandProperty windows_preview
```

| Route | When it helps | What to verify |
| --- | --- | --- |
| One binary graph per class | The release exports binary decisions and the class count fits the budget. | Cost of running every graph, consistent input timing, false positives on competing classes, no match and conflict. |
| Shared multiclass scores | An available implementation can score all contenders on a common representation. | Score direction, ties, runner-up, rejection, and the actual supported export or separately validated integration. |
| Coarse decision followed by a specialist | A small number of confusions causes most of the harm. | How often a wrong first decision prevents the correct specialist from running. Always compare with the simpler design. |

The [v1.0.1 Windows CPU release](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1-windows) exports static binary graphs. The public exercise uses the first route. For a frozen graph, repeat the same input and compare the full output. To check training stability, repeat the fit in a new workspace and compare scores and labels. These checks answer different questions. The Movesense project used the second and third with custom training and embedded integration. The public exercise does not recreate that private model.

### A public binary workflow for an exclusive decision

1. Choose the same recording groups and decision instants for every class. For each class, mark verified examples of that class as target and verified rivals as reference. Include hard negatives. Exclude unverified examples from supervised truth. If balancing, do it inside training only and record the prevalence used for evaluation.
2. Choose features computable at the decision instant. A class may use its own view. Apply that view to **every** observation, including all rivals. A test label must never decide which graph runs.
3. Use a fresh workspace per workflow. In the Windows example, use the [public starter template](../examples/windows-cpu-starter/sample/workflow.json), update the plan identity and input file references after preparing each split, and validate and size before running. Verify each stage and returned artifact digest. The [executable example](../examples/multiclass-sensor/README.md) implements these steps.
4. Freeze all graphs and the combining rule. Evaluate each graph on every check input in the same order. Align results by sample identity before combining. Reject a missing, stale or duplicate output as invalid input. A completed negative decision has a different meaning.
5. For mutually exclusive classes, start with the following rule. Enumerate all combinations in a unit test. For many classes test boundaries, permutations and representative collisions as the full combination count grows.

| A | B | C | Caller result |
| --- | --- | --- | --- |
| No | No | No | No match |
| Yes | No | No | A |
| No | Yes | No | B |
| No | No | Yes | C |
| Yes | Yes | No | Conflict between A and B |
| Yes | No | Yes | Conflict between A and C |
| No | Yes | Yes | Conflict between B and C |
| Yes | Yes | Yes | Conflict between A, B and C |

Keep the candidates in each conflict for diagnosis. If any required decision is missing, stale or duplicated, skip the table entirely and report **input unavailable**. Follow the reset or expiry rule.

Separately trained scores can have different ranges. Compare scores across graphs only after validating a common calibration on development groups. With only binary outputs, keep a conflict explicit. Never let class order settle a tie. Validate rejection on unfamiliar inputs separately.

### When labels can overlap

Give each label its own **present**, **absent** or **unverified** status. A sample with both a leak and a bearing fault is a positive example for both detectors. If the leak is known and nobody checked the bearing, exclude that row from the bearing detector’s supervised examples. Use only verified absences as references for each detector.

Return the set of positive labels. Preserve unavailable decisions separately. Check each label’s precision and recall on verified cases. On fully annotated cases, check exact sets, including an empty set, and score combinations separately. Verify that a common fault does not hide a concurrent rare fault.

## 4. Build a baseline and earn each addition

Run the current method and a simple rule on the same data. For vibration, try a dominant-band rule with a minimum energy and a tie policy. An easy synthetic example should often be solved by this rule. Its purpose is to exercise the interfaces.

For a real build, follow the [full search procedure](../AGENTS.md#build-decision-path-all-real-data-projects). Create a diverse set of candidate inputs to the model (Heads). Compare channels alone and in combination. Use training groups for fitted transformations, and development groups to choose among candidates. Run broad randomized searches with multiple seeds and full native evolution within recorded budgets. Keep unsuccessful searches in the log.

| Experiment | Hold fixed | Decide from development evidence |
| --- | --- | --- |
| Change a signal view | Groups, label boundary and decision policy | Which previously confused classes separate, and on which devices? |
| Increase capacity | Input views and operating point | Does the gain repeat across seeds and independent groups? |
| Add a specialist | Frozen base, eligible contenders, fallback and test cases | How many errors does it correct, introduce or leave unreachable? |
| Add confirmation | Frozen scores, clocks and input order | Do saved false switches justify the extra delay and missed short events? |
| Shrink the implementation | Input vectors, starting state and expected behavior | Does it preserve scores or change the decision? How much linked memory did it save? |

Log the hypothesis, exact settings and seeds, completed work, paired outcomes, memory, and next decision. Stop when the candidate meets the development criteria, the next attempt cannot distinguish the hypotheses, or evidence or resources run out. Report incomplete searches explicitly.

### Transfer check on a different signal

A second agent used this procedure and the public Windows CPU release to classify simulated tank level. It replaced the vibration features with the two successive eight-second changes in 17 readings sampled at 1 Hz. Each of three graphs checked proximity to a different nominal rate of change, −12, 0 or +12 mm/s. The reference rule accepted either half within 2 mm/s of its nominal rate. A reversal could activate both falling and rising.

The agent used 60 training clips and 30 development clips, then froze the graphs and tested the following cases once.

| Synthetic cases | Graphs plus decision rule | Fixed rule |
| --- | ---: | ---: |
| 24 ordinary clips, one slow drift and one reversal | 26/26 | 26/26 |
| Four additional probes at +2, +10, +9 and −9 mm/s | 2/4 | 4/4 |

At +2 and +10 mm/s the graphs returned no match where the contract included the boundary. The agent traced both misses to a region missing from training. For each half the feature was 32 minus the absolute difference in millimeters between observed and nominal level change, floored at zero. The detector used the larger value. It was 16 at the acceptance boundary. Training positives for these detectors ranged from 24 to 32, and rivals scored 0. All 90 exported C decisions matched the native binary results. For this task, keep the simple rule. If the boundary matters on real equipment, collect independent examples on both sides, including sensor noise. Use new cases to judge any revision.

## 5. Trace a miss before changing the model

Freeze a failure and a near lookalike that worked. Replay both from the same defined reset, preserving the history that preceded each decision. Use the [hybrid signal trace](HYBRID_SIGNAL_BUILD_AND_TRACE.md) for measurements exposed by your build. Mark unavailable fields explicitly.

| First point of disagreement | Check | Next experiment |
| --- | --- | --- |
| Input | Units, axes, clock, filter warm-up or missing data differ. | Replay known bytes through both preparation paths. |
| Evidence | Both situations look alike before scoring. | Compare another channel, time span or physically relevant feature. |
| Ranking | The true class has support but another wins. | Isolate that pair. Compare their score gap on errors and successes. |
| Acceptance | The best class is weak or two experts agree on different classes. | Compare rejection or calibration on the same scores. Measure lost detections too. |
| Confirmation | A good proposal never becomes a state, or a wrong label flickers. | Replay with and without persistence at the same observation times. |
| Recording | Live shows the right state but retrieval misses it. | Compare the confirmed event ID and timestamp with the saved and decoded records. |
| Deployment | Host and device differ on the same bytes. | Locate the first difference in arithmetic, buffering, state, or wire format. |

**Example of a traced disagreement.** Two fresh fits of the [vibration exercise](../examples/multiclass-sensor/README.md) saw the same measured levels `[0, 0, 18]` on `TEST-005` and `TEST-008`. Here is the 16 Hz detector’s response.

| Fit | Target distance | Reference distance | Score | Binary result | Combined decision |
| --- | ---: | ---: | ---: | --- | --- |
| One | 2 | 4 | +2 | TARGET | 16 Hz |
| Two | 1 | 1 | 0 | REFERENCE | No match |

The second graph gave equal distances. Its binary decision was already negative before the caller combined the bits. This particular level was present in training, but the development positives covered only levels 19 and 20. The C replay agreed with each frozen graph. A useful next experiment would measure stability on independent low-amplitude examples across multiple fits. Changing the caller to guess a missing tone would hide the disagreement.

**Use a specialist sparingly.** First count confusion in both directions. Build a second check using evidence that separates that pair on new development groups. Run it only for eligible base decisions. Fall back to the frozen result when evidence is missing or tied. Check that unrelated decisions remain unchanged and score missed routing opportunities. A classifier that relies on an upright reference needs a fallback when the first observation is seated.

**Inspect before expanding.** On a shared score path, some stored entries may contribute identically across every class. If the implementation exposes them, test an equivalent grouped representation. Compare every class score, tie and result on the same vectors. An unchanged winner alone can hide a changed margin that affects confirmation. Account for tables, alignment and helper code. The [worked example](../benchmarks/movesense-multiclass.md) used this approach to make room for specialist checks.

## 6. Confirm a state and log an event

A transition can help even if it is never displayed. In a motor, a rise in current can prompt a fresh check for a loaded state. Require evidence of the destination. A motor that is already running at startup must also have a path to confirmation without a preceding ramp.

The [Quiet component](../examples/quiet-persistence/README.md) implements the following pattern in application code. The [nine-tick regression test](../examples/quiet-persistence/tests/policy.rs) checks the table below. It uses two votes per class, expires after three consecutive abstentions and also limits stale decisions to four observations without support. These are example settings. Estimate them again for your own decision cadence and event costs.

A simple reference policy for a stream of mutually exclusive results follows. Choose its parameters from development evidence. This is an example of caller logic, independent of any Forge command.

~~~text
On a gap beyond the allowed interval, clear pending evidence and expire the old state.
On an invalid observation, clear the pending streak, apply expiry and report unavailable.
On a valid but uncertain observation, clear the pending streak and apply the expiry rule.
On a valid accepted candidate
    if it matches the current state, refresh that state and clear the pending streak
    otherwise, start or extend the streak for this candidate
    when the streak reaches its required length
        accept the candidate and clear the streak
        report an initial state separately if there was no previous state
        otherwise emit one change, carrying its confirmation time
~~~

**Check a trace by hand.** Here two consecutive accepted windows confirm a state. An uncertain window clears the pending streak. A valid current state expires after three consecutive uncertain windows. The example has no gaps.

| Tick | Candidate | Current state after tick | New record |
| --- | --- | --- | --- |
| 1 | A | Unknown | None |
| 2 | A | A | Initial A |
| 3 | B | A | None |
| 4 | Uncertain | A | None |
| 5 | B | A | None |
| 6 | B | B | A to B |
| 7 | B | B | None |
| 8 | C | B | None |
| 9 | B | B | None |

A single short C is suppressed here. If it was the event the user cared about, score it as a miss. Test the application’s response to pending, expired, missing and conflicting inputs. Never infer a negative event from a failed read.

Compare immediate decisions, a fixed policy and, where justified, a bounded [evolved policy](PERCEPTION_LAYERS.md) on the same frozen outputs. To test a transition cue, compare cue on and off, then compare at equal observation budgets. A recheck costs time and energy. Two outputs calculated from the same samples do not provide two independent confirmations. Treat the effect of a policy and the effect of training with transitions as separate experiments.

If live and recorded state mean the same thing, feed both from **one confirmed change stream**. Keep the initial state separate from changes. Define event IDs, timestamps, deduplication, clip ownership, overflow and reset behavior. An application that deliberately logs fewer events needs its own specification and tests.

## 7. Verify what the user gets

| Level | Report | Frequent trap |
| --- | --- | --- |
| Window | Per-class support, confusion matrix with unknowns, precision, recall, macro F1, pooled counts and results per independent group | Overlapping windows from one person make a large denominator look like many people. |
| State | Correct, wrong and unknown fractions of labeled time, including startup. Report stable-state acquisition delay and missed states. | A long initial wait improves accuracy if the wait disappears from the denominator. |
| Event | One-to-one matches with a declared tolerance, extras, misses, false entries per hour, delay distribution and exact sequence agreement | All required events may be present alongside unwanted entries. |
| Device | Linked code and tables, total application flash, buffers, peak RAM, worst observed processing time, dropped samples, energy and reset behavior | A model file size omits supporting code. A reference export alone cannot verify an MCU. |
| Recovery | Stored event IDs, order, timestamps and waveform availability after disconnect, reconnect and application restart | A timeout can look like a successful empty session. |

Use real timestamps for irregular streams. Report uncertain time even when the display retains a stale answer. Report the source of ground truth and the number of independent groups. Include conditions with no events, brief events, long holds, mid-activity starts, gaps and rapid reversals. Treat shifted starts and composite replays as stress tests of the original cases.

Freeze the full pipeline and compare on the untouched groups once. Independently check the export against the frozen reference on identical bytes without refitting. Then measure the complete target under sustained acquisition. If an independent group or physical target is missing, name the limit. Supply a new holdout for any later deployment claim influenced by these results.

## A brief to give your agent

> Use my local recordings to recognize [classes] on [device]. A valid result means [state, simultaneous labels or event]. My current method is [baseline]. The costly mistakes are [pairs, false counts, missed short events]. My limits are [delay, uncertainty, flash, RAM and energy]. Keep [people, machines or sites] together when splitting. Check the available Forge release and show me the signal contract, simple baseline and missing evidence first. Keep data private. Use the approved search budget. Trace one miss and a close success. Compare immediate decisions with confirmation when relevant. Report the frozen result on independent data, export parity and physical checks separately. Leave deployment and publication for review.

A useful handoff includes a class dictionary, input and split contracts, baseline, search log, frozen candidate identities, a failure trace, measured tradeoffs and reproduction steps. Follow the [Model Build Report guide](MODEL_BUILD_REPORTS.md) when preparing a public account. Keep private implementation and data in the authorized project.
