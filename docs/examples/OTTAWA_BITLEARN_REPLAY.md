# Ottawa bearing replay: what mapping and masks changed

This offline development example illustrates a repeatable way to build from unlabeled vibration and acoustic recordings. It is not a claim of fault accuracy in service or an installation study. Use the [multisignal agent runbook](../BITLEARN_MULTISIGNAL_RUNBOOK.md) for steps you can apply to your own recordings. The [synthetic example](../../examples/bitlearn-commissioning/README.md) is the runnable starter, not a reproduction package for these Ottawa builds.

**Source recordings:** Mert Sehri and Patrick Dumond, [University of Ottawa rolling-element bearing dataset, version 5](https://data.mendeley.com/datasets/y2px5tg92h/5), constant load and speed. This report contains results only, not their data.

## What went wrong first

A two-signal prototype trained without verified training labels agreed with all 22 provisional labels on its development subset. The labeling mask had abstained on the other 38 of 60 development windows. That agreement was not fault accuracy. On a separate replay of 60 previously scored windows from three bearings, the saved supervised model was 60/60 and the two-signal weak-label prototype was 40/60; they alerted on three and one of the three developing captures, respectively, with no false healthy capture alerts. Those are small replay counts, not a general supervised-versus-unlabeled benchmark.

Tracing two misses suggested two different problems. On one capture the vibration view consistently supported the event while sound did not, so the strict mask would have withheld all provisional labels. On another, both views supported nine of ten windows, but the frozen model still rejected all ten. Loosening the proxy rule may address the first kind of failure; it does not fix the second by itself.

## Same-fold comparison

The next study used **24 development recordings from 12 physical bearings**, one healthy and one developing capture per bearing, and 240 non-overlapping one-second windows. It used three outer folds grouped by bearing, with inner development groups for fitting decisions. Neither preprocessing nor fitting used the outer bearing's labels. The three bearings in the earlier 60-window replay were not used in this comparison. Verified labels were used for scoring the frozen predictions.

| Configuration | Correct windows | Developing captures alerted | Healthy captures falsely alerted |
| --- | ---: | ---: | ---: |
| Direct vibration rule | Not compared here | 10/12 | 2/12 |
| Two-signal Forge with agreement labels | 197/240 | 9/12 | 2/12 |
| Two-signal Forge with vibration-led labels | 214/240 | 10/12 | 0/12 |
| Four-Head setup chosen by provisional-label agreement and lower search cost | 195/240 | 9/12 | 2/12 |
| Best exploratory four-Head setup after reviewing reference outcomes | **222/240** | **11/12** | **0/12** |

The weak-label comparison kept the rule for quiet negatives unchanged. The vibration-led arm no longer needed sound to corroborate a clear vibration positive before assigning a provisional training label. Sound still entered the Forge workflow. A trace found a case where both masked LESO readouts favored the event on all ten windows but terminal ESO stayed negative. The lower-stage and terminal masks act at different boundaries; passing a local score straight to the terminal would test a different system.

The four-Head study compared burst and sustained views for each of the two streams and ran **24 native Windows CPU campaigns**, with up to **64 candidates × 96 generations** and **360,960 Foundry Column candidate evaluations** in total. The best explored setting used **56 × 80**. It made 105 true-positive, 117 true-negative, 3 false-positive and 15 false-negative window decisions. With the same predeclared two-consecutive-window alert rule, ten detections alerted at 2 seconds from recording start, one at 5 seconds, and one did not alert. The three false-positive windows did not produce an alert. Elapsed clip time is not measured delay from fault onset.

Compiled C matched the native frozen path on **240/240 prepared windows** across the three models for the best exploratory setting. That is execution parity, not raw-sensor integration, MCU flash/RAM/timing measurement, or field reliability. The 222/240 setting was chosen after seeing development outcomes. It needs a fresh, once-scored evaluation against the fixed and labeled baselines before promotion. No dataset rows, final model contents, mask bytes, private layer descriptions or generated code are in this write-up.
