# BitLearn: Commissioning a Forge project from unlabeled sensor data

BitLearn helps an agent decide **what to feed Forge** when sensor recordings arrive without labels. Start with the recordings, not a model architecture. **If you already have trustworthy labels, use them.** They let you rank inputs by the job you want to solve. Without labels, start by finding repeatable patterns, narrowing the input choices and deciding what to verify. A promising raw-data pattern can still be a nuisance, and a rare event you care about may not be prominent. Expect surprises when you check against verified outcomes. Look for what repeats, what changes, and what a device could realistically measure in time to act. Search broadly on the workstation; put only what earns its keep on the device.

BitLearn is a workflow for engineers and coding agents, not a Forge command or an automatic labeling system. A frozen rule or Forge model is usually cheaper and easier to verify than a system that remembers or adapts. Give the frozen candidate first shot at deployment. When you don't know what distinguishes two behaviors, use temporal context, memory and a second look to **discover** the distinction. Often the discovery can be turned into a fixed filter, boundary or state machine. Keep adaptive memory only when the simpler versions cannot deliver the same result.

**Building with more than one sensor or temporal view?** Follow the [multisignal masks and execution runbook](BITLEARN_MULTISIGNAL_RUNBOOK.md) from aligned recordings through native training and zero-fit replay. A BitLearn map describes recognizable shapes; its provisional-label mask says which observations can receive a proxy role. Neither is a Forge qualification mask. The runbook explains where LESO and terminal ESO apply their separate masks, why full-width evidence must survive the handoff, and what to verify before calling a model complete. See the [Ottawa worked comparison](examples/OTTAWA_BITLEARN_REPLAY.md) for a case where perfect agreement with proxy labels still missed real faults.

## 1. Establish what the recordings can tell you

| Available evidence | Useful output | Claim you cannot make yet |
| --- | --- | --- |
| Raw unlabeled recordings | Signal audit, recurring regimes, transitions, unusual shapes, ranked review queue, or a model that reproduces provisional groups | Healthy, faulty, safe, or a classification accuracy number |
| Independently verified healthy runs | Reference ranges within observed operating conditions, alert burden on separate known-good runs, uncovered conditions | Fault sensitivity or proof that quieter alerts are better |
| Independently verified examples of the event and normal exposure | Compare operating points on whole held-out groups: events caught, misses, delays, false alerts, unknowns and cost | Performance outside the conditions and hardware actually tested |

Write down what the eventual output will change, what one false alert or missed event costs, and the available flash, RAM, time, power and sensors. Ask what will be known at decision time. A controller command, speed pickup or inspection record can be better evidence than another layer. Do not use file paths, label-derived clip boundaries, operator annotations, or future measurements as hidden inputs.

Inventory channels, units, time bases, placement, calibration, sampling modes and resets. Plot raw traces from several runs, including quiet periods and transitions. Check gaps, clock shifts, repeated messages, clipping, dropout, channel skew and near-duplicates. Split into development, calibration and final evaluation **before** choosing features. Group by the source of dependence (machine, site, person, run, or contiguous time block); keep overlapping windows and neighboring copies together. For a new installation, hold out installations where available. A recording replayed with ten perturbations is still one source recording.

## 2. Cast a broad net across time, frequency and shape

Run separate passes for obvious physics and unexpected structure. Spend more discovery time than you would with good labels: without labels, one fast sweep can tell you what varies most, not what matters. Set a finite search budget and record what you covered. These are workstation investigations; they are not instructions to put an FFT or a large feature bank on a small chip.

| Pass | Candidate views | What to inspect |
| --- | --- | --- |
| Raw and time-domain | Per channel and useful combinations: level, span, median, spread, RMS, slope, peak/trough, lag, envelope, sign or threshold-crossing patterns | Does the difference survive changes in mounting, gain, offset or operating point? |
| Short-to-long | Use a log-spaced ladder around the machine's timescales. For example, 0.125, 0.25, 0.5, 1, 2, 4 and 8 s where supported; then minutes or complete cycles for slow drift. Try multiple strides or phases and cycle-relative windows if synchronizing information is available at runtime. | Which scales expose onset, shape, sustained behavior or recovery? How much delay and buffer does each add? |
| Frequency | Start with spectra or averaged spectral power on reasonably uniform segments. Compare bands, dominant peaks, harmonic relationships, ratios and broad-band changes. Use a time-frequency view for signals whose dominant band changes during a burst or cycle. Compare short, intermediate and long spectral windows. | Verify sample rate; stay below Nyquist, the half-sample-rate limit. Longer windows separate nearby frequencies; shorter ones localize events. Log the window/taper and rate. Filter before downsampling, don't transform across gaps, and avoid interpreting leakage or interpolated bins as new signal. |
| Shape and timing | Burst height, duration, spacing, rise/fall asymmetry, energy before and after a change, recurring sequences, similarity to a reference waveform, and agreement across channels | Are there different shapes at the same RMS or peak? Do you need phase, order or a second sensor to distinguish them? |
| Context | Separate startup, steady running, shutdown and major speed/load regimes where supported. Compare absolute features with normalization against a known-good reference. | Does a feature distinguish a useful condition, or merely recognize a person, machine, sensor mounting or recording session? |

Cross channels, scales and feature families in an initial broad sweep, then narrow around repeatable findings. Compare raw or cheap summaries against spectral views and try a few alternate channel combinations. Record windows, stride, feature family, frequency bands, thresholds, seeds and evaluated conditions. To discover unexpected structure, inspect a spread of ordinary, unusual and boundary cases from separate recordings. Reserve some sweep budget for weak but complementary cues instead of ranking everything by variance. Check stability across groups and operating regimes, sensitivity to timing shifts and noise, and whether two features add genuinely different information. Repeat near promising sets, then remove redundant views one at a time. If a narrow band wins offline, test whether a simpler band-energy estimate, filter or cycle feature preserves it at the target's budget.

## 3. Find candidate boundaries without inventing labels

1. **Map the behavior.** Start with trace overlays, feature distributions and a run-by-run timeline. Compact groups can name recurring patterns provisionally (for example, "steady low-band"); they cannot name the underlying activity or fault. Check that a group appears across independent runs and survives reasonable changes in scale or preprocessing.
2. **Separate novelty from uncertainty.** A supported observation near a boundary may deserve a second look. An observation outside covered conditions, with missing channels, or during a reset needs an explicit unknown or fallback path. If independently verified healthy data exists, fit the normal envelope on designated runs, choose cutoffs on separate calibration runs, and test on untouched runs. With raw data only, borders are **review boundaries**, not fault thresholds.
3. **Buy a small amount of evidence.** Sample representative interiors, surprising cases and transitions across independent runs. To compare two shortlists, mask selection and sample from A only, B only, both and neither; keep causal input separate from any extra context given to a human reviewer. Permit "unclear." Compare equal review budgets against random or periodic selection; document how clips were sampled. Prefer external evidence such as a work order, controller state or observed event when assigning a class. A small review isn't a recall estimate.
4. **Freeze before scoring.** With enough verified data, define labels and event matching, choose rules or train a Forge candidate on development groups, and choose the operating point on calibration groups. Compare on untouched groups at the same false-alert or compute allowance. Don't promote results after repeated tuning on the final test: report them as exploratory and get fresh evidence.

## 4. Try permutations that answer a question

Use the same causal replay, input access and evaluation groups. Change one ingredient first to learn why it helps. Explore combinations only after their ingredients earn a place.

| Candidate | Try it when | Example and comparison |
| --- | --- | --- |
| Fixed cue or frozen Forge model | One observation carries enough information | Compare a robust level or band-energy rule with frozen Forge on the same verified events. A fixed model can use several windows; "fixed" means its rules and parameters do not change during operation. |
| Fixed persistence, hysteresis and event state | Short blips chatter or the first strong signal matters | Replay immediate alerts, short voting, consecutive hits, separate enter/exit levels and onset-preserving persistence. If useful, compare latch, rearm, cooldown and bounded reminders. Count fresh events or early catches lost to delay, not just notifications removed. |
| Burst and sequence view | The change is in shape or order, not steady level | Try a short burst detector alone, then add a slower context window. Compare single-window vs multiscale, duration vs spacing, and fixed sequence vs the reversed order. Don't build the review queue only from bursts; steady events may be the point. |
| Second look ("reflection") | A meaningful borderline call can be resolved with different evidence | On a near-threshold vibration score, consult a different band, longer causal window or independent sensor. Compare alternate alone, always check, uncertainty gate and equal-cost periodic checks. Charge extra latency and acquisition; cap checks and define what happens when the cap is reached. Don't count repeated inference on unchanged input as evidence. |
| Memory and recall | A similar present reading has a different meaning because of what happened before | Try no memory, a fixed state bit or counter, fixed decay, then bounded keyed recall or an event-driven update. Compare short/medium/long retention, remember vs expire vs replace, and update on every read vs verified outcomes only. Test reset, stale recall, changed conditions, bad feedback and unknown context. If recall helps discover a stable relationship, try freezing it into a rule. |
| Retry or controlled reference | A reading failed and an independent way to observe it exists | On poor signal quality, try one bounded alternate read or request a known operating point under an approved procedure. Compare unconditional retry, quality-gated retry and abstention. Log failed and unknown attempts; don't accept a retry simply because it looks more like "normal." |
| Local commissioning reference | The same machine type has meaningful installation differences | Compare the unchanged factory model, simple offset/gain or mode-specific healthy ranges, and any richer local method. Use independently verified healthy runs to fit and separate runs to check. Spend collection time on missing conditions and repeats, not just more samples at one speed. Keep unverified sites and conditions on the approved fallback. |

**Where to stop:** if a fixed candidate ties within the tolerances that matter, choose it. If memory or reflection helps only one run, find out what that run supplies before adding a layer. When two conditions have indistinguishable histories and available inputs, more memory won't separate them. Ask for a better measurement, a verified example, or a narrower job.

## 5. Make it runnable

Start with the accompanying [synthetic commissioning demo](../examples/bitlearn-commissioning/demo.ps1). It creates a small timestamped accelerometer-like CSV, runs a time-and-frequency sweep on unlabeled development clips, then replays separate samples through predefined policies. A second trace compares frozen lookup with bounded recall before and after a verified change. In the fixture the two tones have the same RMS, a brief burst can fool an immediate decision, and the alternating or missing cases illustrate why a second look sometimes has to return "unknown." The demo compares the simple and more costly alternatives rather than giving memory a free win. See [the demo instructions](../examples/bitlearn-commissioning/README.md). This is an offline teaching harness, not a Forge command or an embedded implementation.

## Worked example: motion recordings with the labels withheld

An offline intake used only timestamps and acceleration from the public [Mobi-G motion archive (Lanoie et al., CC BY 4.0)](https://doi.org/10.5683/SP4/BL2YTA). Original activity labels and filename meanings were not used, and windows were segmented by timing rather than annotation boundaries. The intake grouped recurring orientation and motion patterns on 40 people, set both approaches to roughly 5% review workload on 14 other people, and froze the thresholds before replaying 16 more. The archive was used in earlier research; the 16 people were held out of this intake, not a newly collected cohort.

| Offline readout | Windows flagged for review on the 16 held-out people |
| --- | ---: |
| Energy-only reference | 580 / 5,648 (10.3%) |
| Four recurring motion groups | 300 / 5,648 (5.3%) |

**What it delivered:** four recurring patterns, a smaller queue at the transferred thresholds, and eight example windows from eight people for review. **What it did not deliver:** verified activity or fault detection, proof the shorter queue contained better examples, or a model to deploy. No labels were revealed, and Forge was not run in this intake. At the next stage, compare equal-size queues with an independent review criterion, and sample outside both queues to expose common misses.

## 6. Take the discovered inputs into Forge

For multiple signals, use the [multisignal masks and execution runbook](BITLEARN_MULTISIGNAL_RUNBOOK.md). Declare separate Heads for distinct signals and temporal views as needed. Keep the complete native workflow, original ordered evidence and applicable LESO and ESO masks. Do not count a manual fusion rule, unmasked replay, or partially completed run as a complete Forge model.

For every real-data Forge fit, including provisional-target experiments, follow the [mandatory search gate](GETTING_STARTED.md#first-real-data-build-checklist): broad randomized hyperparameter sweeps across multiple native search seeds, deep complete native evolution, and declared population, generation, run and compute budgets. The synthetic fixture grid below is a handoff demonstration, not a real-data search budget. Input-only commissioning does not require a fit.

Run [the end-to-end Windows CPU example](../examples/bitlearn-commissioning/README.md#end-to-end-raw-waveform-to-trained-forge-model). You can stop after input preparation, with no labels and no Forge executable, or continue through training and a frozen holdout replay.

1. **Start with raw samples.** The generator writes neutral recording IDs, split, sample index, timestamp and acceleration. The fit procedure does not use recording IDs or split as features. Twelve whole discovery recordings supply the waveform evidence; they are not used to train the classifier.
2. **Freeze the input recipe without labels.** The demo scans seven frequency bins and four window lengths. It selects two recurring peaks and the shortest window meeting a predeclared separation criterion. On this fixture it chose 8 and 20 Hz over 32 samples (0.5 seconds at 64 Hz). Read `input-plan.json` for the exact recipe. Each window becomes one integer input: 1000 times the fraction of combined power in the higher band, rounded to the nearest integer. The output CSV shows the readable value and its signed 64-bit little-endian hex encoding. Save that encoding and feature order, not just a plot of the spectrum.
3. **Add labels when the task calls for them.** In the training mode, after the input plan and unlabeled rows are hashed, join the fixture's known `REFERENCE` and `TARGET` labels to training and development by recording ID. Real projects need their own verification. Serialize one row per window into the Forge Head source-batch JSON format, with origin ID, row ID, eligibility, role and input bytes. `workflow-request.json` binds the Head plan and identifies the source batches by file checksum. Don't infer roles from the unlabeled peaks.
4. **Train, select and test.** Validate and size the requests, then run native Forge evolution for every setting in the declared grid. Choose on development balanced accuracy; save the winner identity before replaying TEST inputs. The TEST recordings never enter a training or selection request. Compare the frozen predictions with independently generated fixture truth afterward, and compare with a fixed band-fraction threshold on the same recordings. The [demo README](../examples/bitlearn-commissioning/README.md) has the commands, grid and files to inspect.

**Demonstration result:** the frozen Forge model and the fixed threshold both scored 40/40 on synthetic holdout recordings after 24 native search campaigns. The value here is the repeatable route from raw waveforms to valid Forge inputs and a trained model, not a model advantage or field accuracy claim.

For real recordings the handoff is the same: define windowing and rejection rules, freeze reproducible feature generation, preserve origin IDs outside the feature bytes, join only verified labels, and keep a clean holdout. The demo generates a trained Forge model and exports C on the workstation; it does not compile or run that C on a device.

## Worked example: from label-blind SisFall inputs to a trained model

[SisFall](https://www.mdpi.com/1424-8220/17/1/198) contains recordings of staged falls and activities of daily living. To test the workflow on real waveforms, BitTrace hid the activity labels during input discovery. We screened 132 signal features at five time scales on 2,761 training recordings from 23 people. Once the input candidates were frozen, we joined verified dataset labels, trained 48 native Forge configurations and picked one on 792 separate development recordings. Waveform shape won; the frequency-only candidates did substantially worse on development. The sweep helped us find out which view mattered instead of assuming it would be the spectrum.

| Same 947 prepared windows, eight held-out people | Accuracy | Staged falls identified | Other activity flagged as a fall |
| --- | ---: | ---: | ---: |
| Forge with BitLearn-discovered inputs | 94.09% | 335 / 375 | 16 / 572 |
| Saved Forge reference | 96.52% | 346 / 375 | 4 / 572 |
| Fixed peak threshold, fitted on training recordings | 83.42% | 335 / 375 | 117 / 572 |

**What surprised us:** The waveform-shape model matched the simple threshold's fall recall while cutting its false flags from 117 to 16. But it still missed 11 more staged falls and made 12 more false flags than the saved Forge model. Keep the stronger reference. For an agent starting with no labels, the gain is a useful input recipe and a short list of examples to verify. The 94.09% result is a classifier trained **after labels were restored**, not label-free classification.

**Where the result stops:** Both models saw the same 256-sample windows centered on a peak found using each entire recording. This is a historical, offline comparison on prepared windows, not live fall detection. It does not evaluate or tune a persistence layer, or establish how quickly or reliably an alert would arrive in the field.

### What if no verified labels ever enter training?

We reran the same SisFall comparison with no verified class labels during discovery, training or selection. BitLearn fit two motion groups on the 2,761 training recordings and assigned the 792 development recordings using the frozen grouping. Before scoring, we declared the group with the higher typical peak acceleration to be a fall proxy. That was a physical hypothesis about the task, not a verified label. We ran 24 native Forge configurations using only the group assignments as training targets, chose the model on development agreement with those assignments, and saved predictions before using the original SisFall labels to score.

| Same 947 prepared windows | True-label accuracy | Balanced accuracy | Staged falls identified | Other activity flagged as a fall |
| --- | ---: | ---: | ---: | ---: |
| Unlabeled grouping used directly | 49.52% | 52.66% | 254 / 375 | 357 / 572 |
| Forge trained only on group assignments | 50.48% | 53.63% | 258 / 375 | 352 / 572 |
| Always assign everyday activity, for context | 60.40% | 50.00% | 0 / 375 | 0 / 572 |
| Forge with label-blind inputs, trained on verified labels | 94.09% | 93.27% | 335 / 375 | 16 / 572 |
| Saved Forge reference, trained on verified labels | 96.52% | 95.78% | 346 / 375 | 4 / 572 |

Forge reproduced the grouping on 98.0% of the test windows. The problem was what the groups meant: high-impact movement alone was a poor proxy for a fall on this replay. **Agreement with a proxy is not accuracy on the job.** This result does not rule out other unlabeled discovery methods. It does show why agents should give discovered groups descriptive names, review representative examples and boundary cases, and verify the meaning before using a group as a real class. Without independent verification, leave the result as a motion-pattern model or a review queue, not a fall detector. The demo script's supervised path remains unchanged.

### Shape masks: assign provisional labels only where the evidence agrees

A mask is a rule for **which examples are eligible to receive a provisional label**. It is not a Forge model mask or a ground-truth annotation. Build it around several observations that make sense together. For a motion event, that might be a short impact, a change in orientation and a quieter interval afterward. Give the opposite label only when a separate set of conditions supports it. If the cues disagree or the window ends before the last cue is observable, leave the example unassigned. Offline post-event evidence can propose a training label, but a live decision cannot use it before it arrives.

1. Choose the expected shape and any negative or confusable examples before checking reference labels. Fit scale and cutoffs on development-side recordings only. Freeze the rule and report the fraction assigned, by recording group and provisional class.
2. Train on both clear groups and leave the rest unassigned, not assumed normal. Choose using development data from different people or machines. With no verified labels this measures agreement with the rule, not event accuracy.
3. Compare the mask directly with the frozen model on an independent labeled replay where possible. Report performance **where the mask answered** and its coverage alongside the model's performance **on all inputs**. These denominators are different. Do not silently convert a runtime abstention into a negative.
4. If the rule is already good enough, deploy nothing more complicated. If a Forge model extends the rule to atypical shapes, measure the added catches, mistakes and delay before using it. Confirm uncertain examples with independent evidence, especially when misses matter.

**SisFall follow-up.** A rule asked for a sharp impact, orientation change and settling; clear low-impact, low-change examples supplied the other provisional class. It assigned training roles to 1,250 of 2,761 recordings and development roles to 382 of 792. Original labels did not enter threshold setting, training or selection. Twelve native Windows CPU Forge campaigns completed; one was frozen based on development agreement with the mask before scoring. This is a follow-up on a previously explored historical benchmark, not a new blind cohort.

| Same 947 historically prepared SisFall windows | Coverage | Accuracy on that coverage | Staged falls identified | Other activity flagged as a fall |
| --- | ---: | ---: | ---: | ---: |
| Shape mask directly | 387 / 947 | 99.48% (385 / 387) | 144 / 375 | 0 / 572 |
| Forge trained on shape-mask labels only | 947 / 947 | 92.08% | 330 / 375 | 30 / 572 |
| Forge trained on two unlabeled groups, no gray zone | 947 / 947 | 50.48% | 258 / 375 | 352 / 572 |
| Forge with label-blind inputs, trained on verified labels | 947 / 947 | 94.09% | 335 / 375 | 16 / 572 |
| Saved Forge reference, trained on verified labels | 947 / 947 | 96.52% | 346 / 375 | 4 / 572 |

The mask left 560 windows unanswered, including 229 staged falls. Its high conditional accuracy is not overall fall detection accuracy. The model extended the mask's coverage at the cost of more mistakes; it was still behind the labeled models. Use trustworthy labels when available. Neither prepared-window replay qualifies live alerts or persistence.

## 7. Tune persistence before deployment

A Forge score describes a window. The persistence layer decides what the device should do over time: record an observation, send an alert, wait for confirmation, clear it, rearm, or return unknown. Treat this separately from input discovery and classifier training. **Specify, tune and test that policy for the deployment; don't ship a window-level score as the alerting contract.**

1. **Set the event contract.** Define what counts as a true event, how quickly it must be surfaced, when it ends, and when another alert is warranted. Set acceptable missed events, false alerts per operating hour, and latency. If immediate action is required, preserve a verified fast path instead of imposing a blanket delay.
2. **Start with simple policies.** Compare direct response with short confirmation, an immediate strong onset plus a slower clear, or separate enter and exit thresholds. Tune the confirmation window, minimum duration and rearm on separate, continuous development runs. Set a clear rule for gaps, reset, stale evidence and ambiguous readings. Don't count overlapping votes as independent observations or suppress existing alerts in an unvalidated shadow trial.
3. **Test the whole sequence.** Freeze the classifier and policy, then replay unseen continuous streams. Count new events caught and missed, duplicate and false alerts, time to first alert, and what happens after gaps or restarts. Test brief real events and repeated events close together; a reduction in alert count is not a win if it hides them. Confirm the full sampling, buffering, inference and policy path fits and behaves on the target. For safety-related use, retain independent protections and require verification under the intended operating conditions.

A single prepared window per recording, as in the SisFall comparison above, can't qualify persistence. It supplies no stream on which to measure first-alert delay or distinguish a short event from repeated windows of the same event.

## 8. Leave a commissioning receipt

- **Coverage card:** input and reference provenance; split and grouping rule; observed conditions, number of independent runs, unknowns, and exclusions.
- **Search record:** timescale and frequency ranges, channel combinations, selections and rejected candidates; one picture or trace example for each important decision.
- **Comparison:** baseline, frozen candidate and any stateful variant; count exposure, reviews, independently verified catches/misses, false alerts, onset delay and unknowns. List extra looks, state bytes and acquisition plus buffer plus inference costs separately. Keep analysis, held-out replay, target parity and live operation distinct.
- **Disposition:** keep the current detector, collect specific evidence, or run a frozen candidate in shadow without changing live decisions. Before deployment, agree on limits, verify timing and memory including buffer and stack on target, check reset/fallback, and preserve a known version for rollback. Don't let an unverified local update clear a live alert.

## Copy this into your coding agent

```text
Commission a sensor model for [job] from [local recordings].
The eventual device is [target and limits]. False alerts, misses and
delay cost [consequences or unknown]. Use only approved data and tools.

Audit traces and set aside whole independent groups before discovery.
Run separate physical and exploratory sweeps across channels, causal
time windows, frequency bands, bursts, shapes and operating modes.
Show the strongest simple baseline, repeated patterns and proposed
boundaries. Separate verified labels from review priorities; do not
infer health from frequency of occurrence.

Choose which experiments answer a real uncertainty: immediate vs
persistence, alternate cue alone vs a bounded second look, no/fixed
state vs recall, unchanged factory vs verified local reference. Report
why you skipped any. Equalize budgets, freeze choices, and score on
untouched groups. Leave unknowns explicit and explain what additional
measurement or independent review would resolve them.

If building Forge on real recordings, whether targets are verified or
provisional, follow the repository's AGENTS.md and the selected release's
schema. Run a broad randomized hyperparameter sweep over supported ranges
with multiple distinct native search seeds, followed by deep, complete
native evolution and refinement on repeatable development gains. Declare
parameter ranges, sampling and run seeds, planned configuration count,
per-stage population and generation budgets, total run/compute limits,
and stopping criteria before fitting. Record actual runs, evaluations,
failures and stops. Feature discovery alone is not model search. Never
substitute a token fit or manual vote; if the full search is blocked,
report why and mark the results partial rather than judging Forge.

Hand back a coverage card, search record, frozen input recipe, comparison,
and recommendation. If verified labels exist, prepare a release-compatible
Forge workflow and report whether its frozen holdout meets the job. With
provisional targets, report proxy agreement separately from verified job
accuracy; do not claim a validated classifier without independent evidence.
Before deployment, tune and separately qualify a causal persistence policy
on continuous recordings; report event misses, false alerts and delay.
Work locally. Do not modify a deployed detector or share data, models
or private artifacts. Use only documented commands if building Forge.
```

For an actual Forge build, follow the [agent instructions](../AGENTS.md) and [Getting Started](GETTING_STARTED.md). See [Perception Layers](PERCEPTION_LAYERS.md) for separating inputs from decision logic. Share only cleared methods and aggregate outcomes under the [community reporting guidance](MODEL_BUILD_REPORTS.md).
