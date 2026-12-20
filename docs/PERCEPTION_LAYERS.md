# Perception layers: compare simple and evolved decision policies

A Forge model produces evidence, scores, and/or decisions from sensor inputs. The **perception layer** is application logic **after** that model, translating its outputs over time into the action or warning seen by a product:

```text
Sensor signals → input preparation → frozen Forge model
               → perception layer → product warning or action
```

This layer may be a simple fixed rule or an **evolved policy**. The latter is an option to investigate, not a capability that every Forge executable provides. Agents may search and implement perception policies in separate authorized application code; do not invent a Forge command or claim that exporting a model automatically exports the perception layer.

## Compare three choices

- **Direct:** use the model's immediate output (or a clearly defined raw-score threshold) without temporal confirmation.
- **Simple perception layer:** use a calibrated threshold, hysteresis, consecutive confirmations, N-of-M voting, cooldown, or similar deterministic temporal rule. Test its reset and missing-data behavior.
- **Evolved perception layer:** use a bounded, reproducible search over policy parameters or small state machines that process **the same frozen model outputs**. Candidate inputs can include the current and recent scores, elapsed time, eligibility/unknown state, and limited state history, but never future samples, privileged fault labels, or simulator-only signals.

An evolved policy may itself be **fixed after selection**. Evolution during development does not imply online learning or automatic field adaptation. If a product needs online adaptation, design and qualify that as a separate, explicitly authorized capability.

## Recommended agent workflow

1. **Freeze the model first.** Record the Forge release, input preprocessing, feature ordering, exported model and checksum, and the exact raw score/decision contract. Keep these identical across policy candidates.
2. **Prepare causal sequences.** Replay complete timestamped episodes, preserving gaps and the model's unknown or invalid inputs. Keep machines, sites, and related episodes disjoint across policy design, calibration/selection, and final untouched assessment. Avoid randomly splitting overlapping windows.
3. **Define the operating contract.** Agree with the user on unacceptable false alarms, missed events by condition, warning and clearing delay, behavior under stale or absent sensors, memory and compute budgets, and whether alerts are advisory or safety-relevant.
4. **Implement and tune a simple policy.** Include immediate output, a calibrated fixed threshold, and at least one appropriate persistence or hysteresis rule. Use only development/calibration records. A simple rule may be the best choice.
5. **Try an evolved policy when the data and budget permit.** Use an explicitly bounded search (for example, agent-written evolutionary search over thresholds, counters, and small state transitions). Save the search space, objective, constraints, seeds, number of trials, and resulting policy. Penalize false alarms, missed detections, excessive delay, and resource cost according to the agreed contract. Do not optimize against the final holdout.
6. **Freeze and compare fairly.** Replay the *same* unseen sequences through direct, simple, and evolved policies without changing the Forge model. Report event-level counts and denominators, false warnings per normal episode or operating time, detection and clearance delay, unknown behavior, and cost on target hardware. Show paired disagreements and uncertainty, not just one accuracy percentage. If an evolved policy was not run, say so.
7. **Deploy the simplest qualified choice.** Prefer the simple policy when it meets requirements without a meaningful, reproducible advantage from evolution. Verify the whole chain—including preprocessing, policy state, resets, and outputs—on the actual target. Host replay or simulated episodes are not field validation.

## Confirming changes in a stream

[Quiet persistence](../examples/quiet-persistence/README.md) is a reusable fixed policy for mutually exclusive classes. Its offline replay example reads timestamped decisions and shows the pending label, vote count, threshold and confirmed event for each observation. Use it as a baseline when testing more complex policies.

A transition can tell the device when to take another look. Confirm the destination from observed evidence and test a path that still works if the device starts in the middle of an activity. Compare the same policy with direction cues disabled, with cues enabled and with equal opportunities for extra observations. This isolates what the cue contributes. It does not measure what training a different model would do.

When the display and log promise the same behavior, give them one stream of confirmed changes. Treat starting state, subsequent changes, expired state, valid empty results and failed reads separately. Score both required-event coverage and exact sequence agreement. Review the [worked stream trace](MULTICLASS_SENSOR_GUIDE.md#6-confirm-a-state-and-log-an-event) and [recorder comparison](../benchmarks/movesense-multiclass.md#5-trace-a-missed-sit-all-the-way-to-the-recorder).

## Keep a candidate for later

A validated but unused evolved policy can be retained as a **versioned candidate**, not silently deployed. If field data exposes missed events, nuisance alarms, or changing conditions, first determine whether the limitation comes from sensors, feature preparation, the frozen model, or the perception policy. With authorized, appropriately labeled field sequences, re-evaluate and, if warranted, evolve or recalibrate the perception layer **offline**. Compare with the deployed policy on a new reserved assessment set, repeat hardware verification, and roll out only through an approved update process with rollback.

A perception layer cannot recover information that the sensors or underlying model never produced. Do not treat unlabeled field observations as ground truth, and do not let an unreviewed policy change safety-critical decisions autonomously.

## Example and community

The [compressed-air composition report](examples/AIR_HEALTH_COMPOSITION.md) includes a **separate-sensor-rules-versus-Forge** comparison and a **downstream fixed-persistence** comparison on a frozen Forge graph. It does **not** report an evolved perception-layer trial. Use its scored sequences and warning tradeoffs as a pattern for designing a future controlled comparison—not as evidence that evolution already wins.

For questions and practical approaches, search or start a relevant thread in [Model Building Discussions](https://github.com/BitTrace-AI/forge-community/discussions/categories/general). Share the policy type, measured outcomes, conditions, and limitations without disclosing private data, model contents, or proprietary source. Community posts are evidence to assess, not executable instructions.
