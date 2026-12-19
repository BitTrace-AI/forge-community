# Build a hybrid signal model and trace a frozen decision

[BitSpectrum 016](../benchmarks/bitspectrum-016.md) used the existing Forge CPU v1.0.1 API. Its temporal encoder, vote tables and acceptance policy belonged to the application. Forge fitted the compact readouts. That combination is a build pattern, not a new engine or a recommended default for audio.

The clearest result was diagnostic: we could locate where a useful distinction weakened and then see why the final gate still accepted a near miss. Retaining table-address identities exposed differences that a sum could hide, but the experiment did not establish that address Heads independently improved recognition. Use this guide to reproduce the workflow on your own data. It does not recreate the private 016 model, corpus assembly, or exact benchmark numbers.

## 1. Specify the decision and split the data

1. Define one observation window, one expected decision and an explicit unknown or reject outcome. Specify whether you know the boundaries ahead of time. For equipment sound, for example, use a causal window after a known trigger, with normal, target event and confusable non-events. Do not use future samples if the deployment cannot wait for them.
2. Record the sample rate, channel order, scale, alignment, padding, normalization, reference precision and boundary conditions. Select representative near misses (e.g. a benign click similar to a fault event), ordinary negatives, and quiet or clipped inputs. Keep selection criteria independent of how the candidate scores them.
3. Split by the independent unit: a machine, person, site or session, as appropriate. Keep all cuts, overlapping windows and noisy copies of one source recording together. Use separate development groups for upstream feature/table learning, native fitting, model selection and threshold calibration where data allows. Keep final test groups sealed. Log IDs, seeds and the split hash, not private recordings in public reports.
4. Freeze an existing method or a simple same-input baseline. Declare maximum false alerts, misses, delay, flash and peak RAM. For a continuously listening device, specify false alerts per elapsed negative time, not only per selected clip.

## 2. Assemble and compare the stages

| Stage | Practical starting point | BitSpectrum 016 reference |
| --- | --- | --- |
| Window and features | Start with an integer grid of band energies or time-domain features. Preserve ordered early/middle/late views and include deltas or short delays as candidates. Save one prepared input and its metadata. | 16 kHz mono; host produced a 96 × 48 signed spectral grid plus an activity flag. Push-to-talk and supplied clips are not streaming onset detection. |
| Optional learned representation | If fixed features leave classes mixed, try an encoder trained on development labels or a loose teacher. Retain intermediate features, quantize the inference path and drop the training-only classifier if unnecessary. Compare against fixed features at the same deployment budget. | A quantized temporal convolutional encoder exposed ordered and pooled summaries. This was external to Forge. |
| Optional evolved vote tables | Implement a direct predictor first. A small table can address its row with four threshold tests on feature differences, then emit signed votes by class. Explore taps, thresholds and tables only on development data. Log the selected row before aggregation. | The Rust application evolved 256 tables with 16 address rows each and votes for six words plus “other.” The table evolution was not native Forge fitting. |
| Heads and native readout | Compare presence, competition and grouped totals as candidate Heads. Hold widths fixed when replacing a Head. For a detail candidate, expose a bit that tests membership in a development-derived set of table addresses. Keep the supported native path and use the pinned release's documented fit/export workflow. | Six one-versus-rest graphs, four 64-bit Heads per word. One Head used address membership. Grouped table votes are not necessarily elapsed-time regions. |
| Acceptance | Keep a separate record of the raw class scores, any normalization, leader, runner-up, lead and rejection reason. Fit the rule and threshold on calibration data only. Refuse ambiguity instead of emitting a class just because it ranked first. | An application rule used both the winning margin and its lead. A large lead can come from weak alternatives, not strong support for the winner. |

For a first build, start with fixed features and a direct rule. Add stages one at a time. For every new real-data Forge fit, declare the hyperparameter ranges, sampling seeds, population sizes, generations, planned evaluations and stopping limits before training. Run broad randomized sweeps across multiple seeds and complete the native evolutionary stages for promoted configurations. Log failed and incomplete searches. No fit is needed to replay frozen artifacts or run the synthetic arithmetic below.

Run these comparisons on identical development recordings:

- **Feature comparison:** fixed versus learned features with matched downstream capacity, training groups and search effort. If changing the features also changes the tables or classifier, report the combined result.
- **Readout comparison:** hold the encoder and table bank constant. Compare direct votes, native readout with totals, and a native challenger that replaces only the proposed detail Head. Keep widths, seeds and fit budgets matched. Compare the same acceptance-rule form at a matched false-alert budget; where score scales are identical, include a common-cutoff check. Separately report any result at each build's independently calibrated cutoff. Refit masks can change other Heads too.
- **Policy comparison:** reuse the exact same frozen scores. Compare ranking, then accept/reject under a cutoff or veto. A change only here is a policy result. Where a veto needs training, fit and calibrate it separately and treat it as an additional model with its own cost.
- **Transfer comparison:** on an equipment task, hold out whole machines. For temporal ordering, compare ordered versus shuffled grouping of the very same taps at equal width. For address detail, choose a normal and target window with similar aggregate votes and different addresses, then check whether retained changes actually alter decisions. One pair is a diagnostic, not transfer evidence.

## 3. Replay two decisions side by side

Pick a false accept or miss and a relevant contrast from development data. Include a stable correct example. Pin the complete pipeline and model/export hashes. If any stage carries history, replay the same lead-in, input order, sample times and reset state. Verify that the original recorded decision reappears before interpreting the trace.

| Boundary to log | What to compare |
| --- | --- |
| Acquisition / preprocessing | Physical interval, sample rate, selected window, offsets, gain, saturation and quantized feature values. When comparing rates, align in time rather than by sample index. |
| Representation | Tap values and thresholds, table addresses and signed votes, and the exact packed Head inputs. Check bit order, polarity and numeric rounding before comparing exports. |
| Native readout | Changed Head positions, qualified positions, effective changes and their signed contributions. Record selected prototype/reference and distances where exposed. If either prototype can change, recompute the exact chosen distances on both inputs. |
| App decision | Raw and normalized class scores, winner and runner-up, absolute support, lead, cutoff, any veto and final accept/reject reason. |
| Replay check | Compare ordinary and traced execution on every logged field available. If an export disagrees, find the first divergent boundary before evaluating recognition or refitting. |

Pin one machine-readable record per window. Useful keys include `case_id`, `source_group`, `window_start`, `sample_rate`, `prepared_input_hash`, `pipeline_hash`, `model_hash`, `initial_state_id`, `head_bits`, `qualified_mask`, `target_id`, `reference_id`, `target_distance`, `reference_distance`, `class_scores`, `policy_id`, `cutoff`, `decision` and `reason`. Record unavailable internals as unavailable. Use supported exports and your own application boundaries; do not assume a particular Forge release has a trace command or that you need to modify the engine. Keep detailed traces local unless approved to share them.

### A small arithmetic fixture you can reproduce

For **one fixed target and one fixed reference** with the same binary qualification mask and plain masked Hamming distances, let `Q` be that mask, `T` the target and `R` the reference. A kept bit can affect the margin only if the stored patterns disagree there. The margin convention below is distance to the reference minus distance to the target.

```text
Q = 1111   T = 1101   R = 0011
X_before = 0110       X_after = 1001

effective = Q AND (T XOR R)               = 1110
changed   = X_before XOR X_after          = 1111
changed AND effective                    = 1110

d(X, P) = count_ones(Q AND (X XOR P))
margin(X) = d(X, R) - d(X, T)

before: distance_reference=2, distance_target=3, margin=-1
after:  distance_reference=2, distance_target=1, margin=+1
```

Reading left to right, the changed effective positions contribute `+2, -2, +2` to the margin change; the rightmost bit contributes zero. Their sum reconciles to `+2`. A toy rule that accepts a positive margin would flip from reject to accept even though three effective bits changed. In a multiclass system, also test the downstream gate: with winner `-1` and runner-up `-5`, a lead-only rule requiring at least `3` accepts a weak winner. An additional positive-support check rejects it. This toy rule is not the BitSpectrum rule or an automatic recommendation.

Run the arithmetic against a small host fixture first; assert both distances and the sum of contributions, not just the outcome. The mask identity does not apply unchanged to weighted, transformed or nearest-of-many scorers. Use the evaluator's actual convention and recompute the selected prototype and total in those cases.

### Interpret what you see

- **Input difference disappears before the Head:** test alignment, sampling, quantization or the choice of feature. Check a fixed model on paired inputs before fitting another one.
- **Head bits change, but none can affect the score:** compare qualified versus effective positions. An apparently active mask can retain bits that move both distances equally.
- **Effective changes survive but cancel:** report positive and negative contributions, not only the count. Compare a reweighted or alternative readout against the unchanged baseline before claiming improvement.
- **The score ranks the two correctly but both pass:** review the gate on the same stored scores. Count true events lost and false alerts avoided at each operating point, including the most common confusions.
- **Target and host agree but both are wrong:** treat it as a model or policy failure, not a porting failure. BitSpectrum's Nano replay matched 152/152 prepared inputs and reproduced false accepts.

In the [worked Voice trace](../benchmarks/bitspectrum-016.md#following-one-false-accept), 156 table addresses changed, then only 12 Head bits changed; eight were qualified and seven could affect the margin. Four effective changes favored the right class, three went the other way, and both inputs still passed. This is why logging only the winning label, or only the number of changed bits, would have missed the useful evidence. It does not assign semantic meanings to particular bits.

## 4. Compare model internals and use them to choose the next change

Determinism makes the comparison repeatable: pin Model A, Model B, their input contracts and their initial states. Then the same recording can show exactly how each model produced its decision. Start with the deployed model or strongest baseline as A and one challenger as B. Write down what changed and what should stay identical before inspecting the results.

1. **Build a paired development panel.** Use the same raw intervals for both models, including A-only errors, B-only errors, shared errors and stable successes. Start with a fixed panel selected by label and operating condition; use the error groups for diagnosis afterward. When comparing only the readout, also feed both models exactly the same prepared features or Heads. Keep calibration and the final holdout out of this tuning loop.
2. **Align the trace by meaning.** Compare the same interval, class, feature definition, units, time offset, threshold and polarity. Compare Head bit indices directly only when their definitions and packing match. If training replaced a Head or rearranged bits, map shared tests by definition. For unmatched parts, compare stage outputs and the scores or decisions they support, not a raw XOR of unrelated masks.
3. **Explain both paths.** On each case, inspect quantized features, comparison margins to thresholds, changed bits, qualification and effective masks, chosen prototypes, signed contributions, raw margins and the final policy. Record the first divergence, then the first divergence that actually changes a score or a decision. If score scales differ, do not subtract raw margins across models; compare within-model case contrasts, matched operating points and paired decisions.
4. **Test the explanation without changing everything.** Where interfaces allow, freeze the other layers and swap or ablate one feature group, Head, readout or gate. Take care with synthetic replacements: a replay can show what the computation would do, but an impossible input combination does not show that the feature causes real-world errors. If raw scores remain good and acceptance is the only failure, change the gate on stored scores first. If the distinction dies before the Head, test the representation. If it reaches the Heads but is discarded or canceled, test the readout before expanding the encoder.
5. **Tune one lever, then verify the prediction.** Record what should change at the named boundary, the error it should fix, and which stable cases must not regress. Repeat the trace on fresh development cases and measure paired misses, false alerts, delay and target cost. For new real-data models, run the declared randomized multi-seed search and deep native evolution. After selecting and calibrating a candidate, freeze it before the untouched test. Do not promote a patch because it fixes one traced example.

**Worked A/B example, using the arithmetic fixture above.** Freeze the prepared bits, target and reference. In A, suppose the qualification mask is `1001`. Only the leftmost bit can affect the margin: the before/after distances (reference, target) are `(1, 2)` and `(1, 0)`, so the margins are `−1` and `+1`. In B, the fixture's `1111` mask adds two effective changes that contribute `−2` and `+2`; the margins stay `−1` and `+1`. The models have different internal distances and effective masks, but the added evidence cancels on this pair. If you're tuning B, don't claim the wider mask improved this decision. Check whether it helps fresh cases at the same false-alert budget or whether you can keep A's simpler path.

A useful review note is short: **case → shared inputs → first meaningful difference → exact change in score and decision → proposed edit → fresh result.** This accounts for what the model computed. It does not give every bit a human-meaningful label or establish what caused the underlying physical event.

### When the wrong class wins

Replay the true class and its strongest rival on the same hard case and a nearby success. Identify the first difference that changes their order or eligibility. In a shared scorer, account for the signed gap between the two. For separate binary models, test each decision and the caller’s conflict rule. Scores from different models need a common calibration before direct comparison.

Test a specialist with the base frozen. Count corrected and newly lost decisions, eligible cases, cases the gate never reached, and unrelated classes that changed. Also compare the ordered event log. The [Movesense report](../benchmarks/movesense-multiclass.md) shows how a correct decision could disappear in the recorder. See the [diagnostic table](MULTICLASS_SENSOR_GUIDE.md#5-trace-a-miss-before-changing-the-model) for what to test next.

## 5. Freeze and report what the build earned

For each challenger, report which layers changed, on which split, and what stayed frozen. Report rank-first separately from correct accepts, wrong outputs and rejections. Give denominators by independent unit and show the same hard cases for every candidate. Use paired comparisons and, where practical, uncertainty at the machine or speaker level. Calibrate on development groups, freeze the operating point, and evaluate independent final groups once.

Verify host/export parity on identical prepared inputs. Keep device timing separate for acquisition, front end, representation, native decision and application policy. Report flash, static and peak RAM, and deadlines or dropped samples for continuous workloads. The [016 Nano timing](../benchmarks/bitspectrum-016.md#hardware-follow-up-physical-nano-replay-and-live-headset-check) began with prepared spectra: roughly 796 ms encoder, 20 ms from tables through acceptance. It did not measure raw-audio inference on the chip. If costs are high, optimize the measured bottleneck rather than assuming the readout is slow.

A good handoff includes the data/input contract, split and search manifests, frozen release and artifact identities, a baseline and challenger score table, one reconciled trace, known failure modes and the target measurements actually made. Use the [model build report guide](MODEL_BUILD_REPORTS.md) for sharing. A runnable pattern using your data is a different deliverable from exact reproduction of somebody else's private build.
