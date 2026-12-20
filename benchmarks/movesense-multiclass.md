# A five-activity classifier on Movesense Flash with offline retrieval

**BitTrace engineering demonstration · December 2026 · Physical sensor and iPhone, one wearer**

A wearer started a one-minute recording, disconnected the phone, walked back to a chair, paused, sat down, stood up and walked again. A Movesense Flash identified the changes on the sensor. The wearer recovered the five entries and the first walk’s waveform on an iPhone with Wi-Fi and cellular data off.

The compiled classifier and its confirmation logic occupied **40,912 bytes** within our **40 KiB** budget. Two changes made the demonstration work. We recovered space by inspecting how the classifier scored movements. Later, we recovered missed Sitting events by tracing what happened *after* classification.

Use the [multiclass sensor guide](../docs/MULTICLASS_SENSOR_GUIDE.md) to plan a build on your own signals. This report explains what we tried, how we decided what to keep and which results still need independent validation.

[Open the standalone Movesense demo](https://github.com/billmathers-bittrace/bittrace-movesense-demo) for the final bench check and runnable replay.

## Run it, change it, reuse the method

1. **Run the public part.** Start with the [Rust confirmation replay](../examples/quiet-persistence/README.md). It runs on a computer without the sensor, iPhone, trained model, or original recordings. The [physical test below](#6-verify-the-actual-delivery-path) describes the separate Flash-to-iPhone demonstration; the replay is not the full device build.
2. **Change one thing.** Adjust a confirmation threshold and replay the same chronological observations. Record any wrong label changes and the delay before a real change shows up. Keep the classifier output fixed so you can tell what the confirmation change did.
3. **Try Forge on your own task.** Follow the [multiclass sensor guide](../docs/MULTICLASS_SENSOR_GUIDE.md) on signals you have permission to use. Compare against your existing rule and test the actual delivery path separately. This pattern fits jobs where a device can select a short clip for later review; the trained Movesense model is not a general-purpose activity or equipment model.

## 1. Define what the user needs to recover

The wearer needs one entry for a walk, even if dozens of overlapping windows identify walking. A brief stand at a chair can matter. A change of posture can help establish what happened without needing a separate entry for the transition itself.

We evaluated three decisions separately.

| Stage | Question | How we checked it |
| --- | --- | --- |
| Immediate classifier | Which of 12 labels best describes the latest sample? | Correct decisions, per-class precision and recall, errors between specific pairs |
| Activity confirmation | Which of five activities can we show now? | Correct, wrong and undecided time, false changes and delay |
| Recorder | Which confirmed changes will the wearer find later? | Order, omissions, duplicates, verification and reopening after disconnection |

The 12 labels were walking, going upstairs, going downstairs, sitting, standing, lying down and the six directed changes between those three postures. The display combined both stair directions into **Stairs**. A posture transition could suggest what to check next. It could never establish a destination on its own.

## 2. Establish the build and signal boundaries

A BitTrace engineer and coding agents worked together. The engineer set the device budget, defined the activities and performed the physical trials. The agents built and compared candidates, traced errors and checked the exported implementation. We used Rust on a Windows workstation, Arm GCC 12.2.1 for the embedded C build with the Movesense SDK, and a SwiftUI demo app called BitTrace Motion.

**What came from Forge.** The compact build used existing Forge core operations to combine binary evidence and score multiple classes. The project supplied signal preparation, the search objective and optimizer, conditional checks, compact storage, confirmation logic and embedded integration. These changes required no new core version. The public executable alone cannot reproduce this custom build. For a runnable alternative, see the [three-class Windows exercise](../examples/multiclass-sensor/README.md).

| Build input | Setting or availability |
| --- | --- |
| Forge release and variant | Custom Forge core integration. Public release equivalent unavailable. A separate exploratory comparison used Forge CPU v1.0.1. |
| K-medoids | Not used in the compact build |
| Layer count and public request fields | Not available for this integration. The stages in this report describe application responsibilities. |
| Input | Three acceleration and three angular velocity channels. The sensor sampled at 52 Hz. We aligned the axes to the waist mount, filtered and resampled to 50 Hz. |
| Window and cadence | 256 real frames (5.12 s), advancing by 64 frames (1.28 s) per regular decision. Clear history on a break in continuity. |
| Physical test platform | Movesense Flash at the waist, label facing out. BitTrace C47 Quiet firmware 1.2.1, Movesense Core 2.3.2, BitTrace Motion 1.2.2 on an iPhone 16. |

### How a sample becomes a saved event

```text
Acceleration XYZ  +  Angular velocity XYZ      52 Hz
                     |
            Align, filter, resample             50 Hz
                     |
            256 frames of real history
                     |
       Measure posture, rotation, load and rhythm
                     |
       Compare 12 distances on shared evidence
                     |
       Check a close pair when eligible
                     |
       Separate activity evidence from transition cues
                     |
       Confirm one of five activities or wait
                     |
             +-------+--------+
             |                |
       Live display     Stored changes
                        + first event clip
```

The phone can leave Bluetooth range after starting a recording. Both paths use the same decision on the sensor. The waveform comes from the original 52 Hz samples, so its sample count differs from the classifier input.

### Build a chronological replay first

We used the raw waist-worn smartphone signals from [Human Activities and Postural Transitions (HAPT)](https://doi.org/10.24432/C54G7M). We selected participants by role before preparing our windows. Sixteen people supplied **6,872 training windows**. Two other people supplied **17 development blocks**. We reused those blocks during design and selection.

1. Align the six channels and establish their units. Keep only real, contiguous history at each decision. Label a window by its newest sample so a motion that has just begun stays in the evaluation.
2. Run every regular decision in order. Of 854 decisions, 806 had eligible reference labels. The other 48 supplied context. Applying the scoring mask after replay preserves the history the sensor would have seen.
3. Keep developer choices out of the runtime inputs. The classifier cannot see the wearer’s identity, annotation boundaries, expected destination, cue schedule or time left in a recording.
4. Check actual hardware recordings before changing a classifier. Verify axis direction, normal resting readings, usable rotation data, clock continuity and sample counts. A wrist recording and a waist recording can represent the same activity with very different signals.

## 3. Find evidence that separates close rivals

We tried several representations on the workstation. The most useful lesson from [BitSpectrum 016](bitspectrum-016.md) was how to follow a difficult distinction from the input through competition between classes to the final action.

In an early motion experiment, we compared aggregate evidence with a more detailed representation inspired by the speech work. The aggregate version got **739 of 806** development windows right. The more detailed version got **737**. We kept the [paired tracing method](../docs/HYBRID_SIGNAL_BUILD_AND_TRACE.md). We found no reason in that comparison to carry the extra representation onto the sensor.

For the compact design, we gave the search multiple views of orientation, rotation, loading and rhythm over short and long spans. Candidate comparisons had to distinguish examples across training participants. The search favored evidence that separated frequent rivals and reduced shortfalls in per-class precision and recall. Each class received a distance score on the same evidence. Smaller distances indicated a closer match.

The compact base and its specialist extension each had one predeclared fit. We fixed the search budget and checked the resulting candidate without choosing among restarts. This limits what we can say about sensitivity to random seeds. For a new project, follow the [agent build procedure](../AGENTS.md) for a randomized search across supported settings and seeds. Reserve untouched groups for the final check.

### Recover space before adding more decisions

Our first compact classifier fit, with only 704 bytes left. We inspected how evidence contributed to class scores. Many contributions repeated. Grouping equivalent contributions reduced one scoring table from **9,216 to 604 bytes**. We checked every original class distance on all 854 decisions before adding anything new. Matching the winners alone could have hidden a change in the margin between two classes.

We used the freed space for two focused checks.

- **Walking and Upstairs.** When one of those labels leads, revisit the choice using recent movement and cadence. Inspect the start of a walk separately from steady walking.
- **Sitting and Standing.** Compare quiet motion with an upright reference established from earlier base predictions. Keep the original answer when the reference is missing. Test a seated start because the wearer may never have provided a reliable upright reference.

The initial winner determined whether a check was eligible. A check could only switch within its pair. We verified that the other eight winning classes were unaffected. For training, we used predictions made with the corresponding training people left out to simulate imperfect history. On the sensor, the reference comes from earlier base predictions. We excluded the refined answers from the calibration step to avoid reinforcing an earlier correction.

| Intermediate build | Correct on the same 806 windows | Linked Cortex-M4 code and data |
| --- | ---: | ---: |
| Compact base | 747 (92.68%) | 40,256 bytes |
| Compact base with focused checks | 763 (94.67%) | 39,536 bytes |

The second build corrected 18 errors and introduced two. It saved 720 bytes overall. Sitting improved by 12 windows, all from one participant. Walking gained five and Upstairs lost one. Only three of the 12 labels met both 95% precision and 95% recall. A single overall percentage would conceal both the useful improvement and its limits.

## 4. Decide when to change the displayed activity

A strong score for a transition can be misleading. Even during the 730 steady windows, choosing only among transition scores would have produced a unique winner **720 times**. A relative lead does not establish that a transition occurred.

We compared immediate predictions, repeated votes and rules that could wait for more evidence. A compatible transition could request another observation. A conflicting cue could delay an unsupported change. A stable destination could still win if the cue was absent. When evidence ran out, the display could become undecided while the last confirmed event remained in history.

### What did the transition cues add?

We compared two early **six-activity** policies on the same development streams. Both had the same persistence settings and could request extra observations. One ignored the direction of a transition. The other used its direction and checked for conflicts with the current posture.

| Policy | Correct time | Wrong time | Undecided time | Entries into a wrong state |
| --- | ---: | ---: | ---: | ---: |
| Ignore direction and conflicts | 76.73% | 6.22% | 17.05% | 59 |
| Use direction and conflicts | 82.77% | 5.80% | 11.43% | 59 |

Most of the gain came from time the display would otherwise have spent undecided. The wrong-entry count stayed the same. The policies requested different numbers of rechecks. With extra observations disabled in both, using cue information still raised correct time from 75.23% to 81.46%. This comparison tests how we used the existing predictions. It cannot isolate the effect of training transition classes.

**BitNerve and BitLearn.** We tested a small deterministic policy with memory. We did not train a BitNerve model or use BitLearn to generate labels for this classifier. For projects with missing labels, [BitLearn commissioning](../docs/BITLEARN_COMMISSIONING.md) explains how to separate provisional patterns from verified classes. A useful future test would give a learned policy and this fixed rule identical input histories and decision opportunities.

### Why we sometimes waited

A level walk with several turns briefly looked like stairs. We tested a rule that examines how far stair evidence leads walking and requests a fresh check if the lead is weak. On one recorded walk the new rule removed 2.58 seconds of false Stairs and brought Walking forward by 1.28 seconds. Across 67 starts on each of six recorded flights, Stairs still appeared in all 402 replays. Ten confirmed up to 1.28 seconds later. A later live walk still produced a false Stairs label.

For the final **five-activity** policy, we replayed each of the 17 development blocks from 64 starting offsets. Across labeled steady activity time, including startup, the display was **90.80% correct, 1.40% wrong and 7.80% undecided**. Transition intervals supplied context. Offset changes test timing sensitivity and reuse the same movements. These figures answer a different question from the 12-class window scores.

## 5. Trace a missed sit all the way to the recorder

In two mixed runs, an earlier recorder saved Walking, Standing and Walking. Sitting was missing. The application had a second confirmation rule after classification. It could accept a seated baseline internally without writing a Sitting event.

We froze the trained model. We changed the recorder to take the same confirmed changes as the live display. A starting posture has its own field. Repeating the current activity adds no event. If the wearer never changes activity, retrieval can return an explicit empty result.

To test that change we joined existing walk and chair model outputs at five pause lengths, two seated durations and 67 timing offsets. These were **670 constructed sequences from two recordings**.

| Recorder outcome | Earlier rule | Shared confirmation |
| --- | ---: | ---: |
| Both walks, the sit and the rise present in their expected intervals | 340 | 662 |
| Exactly four entries and all four movements present | 340 | 130 |
| All four plus Standing before Sitting | 0 | 532 |

Whether the extra Standing is useful depends on the job. A planned pause at a chair should appear in a posture timeline. A team counting completed rises might only want one count. Decide which behavior to reward before selecting a policy.

## 6. Verify the actual delivery path

We compared host and embedded calculations on identical inputs, including the effects of resets and extra observations. Each recheck must consume a new sample only once and preserve the regular decision schedule. We also tested resets, full storage, incomplete writes, damaged summaries and recovery after reconnecting in a host harness. We measured the compiled Arm load image separately from the complete SDK build.

| Final resource | Measured use | Scope |
| --- | ---: | --- |
| Classifier and policy | 40,912 / 40,960 bytes | Starts at the prepared 50 Hz stream. Includes feature calculations, scoring, confirmation, recorder callback and linked helpers. |
| Application flash | 308,468 / 319,488 bytes | Includes the classifier, SDK, signal preparation, storage and Bluetooth. |
| Static RAM allocation | 54,096 / 54,288 bytes | Includes reserved heap and stack. Peak use remains unmeasured. |

The recorder keeps up to 16 changes plus the starting posture. Only the first change captures a six-axis waveform, up to 270 original samples. The sensor writes the summary to nonvolatile storage. The clip stays in RAM until a restart or a new run replaces it.

**Physical check.** One wearer completed two walk-and-chair runs with the phone disconnected during movement. Both returned **Walking → Standing → Sitting → Standing → Walking**. The cue included a pause at the chair. On the second run the iPhone stayed unplugged with internet access off. The wearer reconnected over Bluetooth, retrieved the result, disconnected again, closed the app completely and reopened it. The timeline and first walk’s rotation traces were still available.

In a separate check, the sensor recognized Lying down both live and in a disconnected recording. The recording mislabeled the final rise as Stairs. The saved clip covered only the first event, so the cause of that later error remains open. A future validation run should retain an independent reference for the entire movement sequence.

The demonstration establishes offline operation on this hardware. Accuracy on new wearers, sensitivity to different mounts, worst-case decision latency and battery life in prolonged use remain open.

**Related simulator study.** Our earlier [Mobi-G walking detector](mobig-walking-detection-movesense-simulator.md) used recorded ankle signals and the Movesense PC simulator. Its accuracy and simulator timings apply only to that detector.

## Applying this procedure to another sensor

**Reusable code.** The [Quiet component](../examples/quiet-persistence/README.md) includes a Rust port of the C47 confirmation step and a separate configurable policy for other models. A host comparison against the original C step matched all 16 state bytes, the displayed label and the next recheck offset after each of 807,487 synthetic calls. The sensor trials above used the original firmware. The comparison covers the decision step only. It does not measure recognition accuracy or include the trained model.

Start with the [multiclass sensor guide](../docs/MULTICLASS_SENSOR_GUIDE.md). Give the agent a target decision, examples of its closest rivals, a cost for false changes and a device budget. Have it return a paired error analysis, a comparison of [confirmation policies](../docs/PERCEPTION_LAYERS.md), measured target costs and a replay of what a user actually receives.

This is a procedural example. An exact rebuild would require the original training and export tools, split definitions, frozen model and private field inputs. For a new build, check the [supported release and its schema](../docs/GETTING_STARTED.md) and record any custom steps separately in a [Model Build Report](../docs/MODEL_BUILD_REPORTS.md).

**Dataset credit.** J. Reyes-Ortiz, D. Anguita, L. Oneto and X. Parra (2015), [Smartphone-Based Recognition of Human Activities and Postural Transitions](https://doi.org/10.24432/C54G7M), UCI Machine Learning Repository, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). BitTrace regrouped the raw signals by participant, created causal windows and derived activity timelines for these experiments.
