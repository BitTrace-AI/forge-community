# Gymnasium LunarLander-v3: from a rule teacher to an integer-native policy

**Verification status:** BitTrace verified the frozen benchmark and checked export parity in replay. Independent full-policy reproduction is pending. This is a headless simulator study, not the [playable Lunar Lander arcade demo](../examples/lunar-lander/MODEL_CARD.md) or a physical flight test.

**What you can rerun:** The [public example](../examples/gymnasium-lunarlander-v3/) reruns the stock baseline and lets you recalculate the reported standard-gravity comparisons from the published episode results. It does not include the frozen Forge evaluator or reproduce the high-gravity follow-up. An independent rerun of the Forge policy is still pending.

## What worked

Use the benchmark twice: keep the stock pilot as a reference, then use its decisions as training targets. The teacher was Farama's **hand-written heuristic**. The DQN was trained separately and used only as a comparator. This is supervised imitation into a separate integer-native policy, not quantization and not distillation from an RL teacher.

| Controller | Mean return | Episodes at least 200 | Failures |
| --- | ---: | ---: | ---: |
| Forge (three frozen models) | 264.46 | 997/1,024 | 21/1,024 |
| Stock Farama heuristic | 238.23 | 928/1,024 | 79/1,024 |
| Selected Stable-Baselines3 DQN | 243.70 | 867/1,024 | 148/1,024 |
| Fixed rules with the same tuned guidance | 265.07 | 995/1,024 | 25/1,024 |

Paired mean return differences (Forge minus comparator, 95% bootstrap intervals): stock **+26.23** [+20.16, +32.75]; selected DQN **+20.76** [+15.72, +25.75]; matched rules **−0.61** [−4.53, +3.39]. Intervals are conditional on the frozen controllers, not repeated training runs. The design was not an equal-compute RL comparison.

The stock improvement came largely from avoiding severe losses. Forge still scored lower than stock on 547 of the 1,024 resets. Giving a rules-only pilot the same tuned guidance removed the clear mean-return advantage; this experiment does not establish that the learned decision stage improved on those rules. Forge recorded 5 interior losses, 14 horizontal exits, and 2 timeouts. A return of 200 and a simulator rest are separate measures; neither proves a landing on the pad.

## How the model was built

1. **Start with stock.** On 32 independent development resets, the Windows stock pilot averaged 254.79 and the random baseline −175.20. Use those runs to check the harness, not as final scores.
2. **Teach the decisions, broaden the situations.** Record the teacher's actions on clean and deliberately perturbed training trajectories. Perturb what happens in the simulator to visit recovery states, but keep the unmodified teacher's decision at each state as the label. The work verified 313,090 teacher labels and 18,224 cases where the executed action differed from the label. Matched development coverage with recovery reached 257.43 vs 247.50 with clean coverage across three repeats. These were development scores, not the final gain.
3. **Separate the jobs.** Three binary models decide main thrust, steer versus coast, and turn direction. An ordinary arbiter selects the action. The models use compact integer views of the public observations; reward, episode time, reset seed, hidden state, and teacher outputs are not runtime inputs.
4. **Do the full search.** Windows Forge v1.0.1 CPU ran 18 randomized broad configurations × 2 repeats × 3 tasks; 6 refinement configurations × 3 repeats × 3 tasks; and 3 confirmation configurations × 3 repeats × 3 tasks. All **189 workflows** finished with **809,946 candidate evaluations**. Every workflow completed the native Column, LESO and terminal ESO evolution stages; per-stage populations and generations ranged from 16 × 32 to 40 × 64. Compare controllers on whole closed-loop flights rather than saved-state agreement: 447 candidates entered the 64-reset screen before separate 256-reset selection.
5. **Freeze before judging.** The ordered 1,024-reset test was committed by hash before training and opened by a local guard after policies were frozen. This was an internal holdout, not outside escrow. All four policies reset to the same seeds and then took their own actions. The matched rules used the selected guidance features without the learned decision stage. The DQN comparator selected the best on development from 25 checkpoints spanning five 100,000-step training runs; no DQN decisions trained Forge.

## High-gravity follow-up

We reran the original frozen controllers with gravity increased from −10.0 to −11.9 simulated m/s², without changing their guidance or retraining them. Wind was off. Each pilot started from the same 1,024 reset seeds within a panel; the rerun used a second panel of 1,024 different seeds. Forge and the fixed-rule pilot used the same tuned guidance.

| Panel | Pilot | Simulator rests (of 1,024) | Rests with both legs in the pad span (of 1,024) |
| --- | --- | ---: | ---: |
| First high-gravity test | Frozen Forge | 822 (80.3%) | 532 (52.0%) |
| First high-gravity test | Matched fixed rules | 753 (73.5%) | 509 (49.7%) |
| First high-gravity test | Selected DQN | 866 (84.6%) | 700 (68.4%) |
| Fresh-seed rerun | Frozen Forge | 817 (79.8%) | 518 (50.6%) |
| Fresh-seed rerun | Matched fixed rules | 746 (72.9%) | 487 (47.6%) |
| Fresh-seed rerun | Selected DQN | 858 (83.8%) | 694 (67.8%) |

A simulator rest occurs when Box2D puts the craft to sleep, which can happen outside the pad. The stricter placement measure also requires both legs to touch the ground and all active leg contacts to finish within the pad's horizontal boundaries. It is separate from the official Gymnasium score. We added the placement check after the first test and retained it for the fresh-seed rerun.

The original Forge pilot's advantage over matched rules in coming to rest repeated: 69 extra rests in the first panel and 71 in the rerun. The pad-placement gap was smaller (23 and 31 additional rests within the pad span), and the selected DQN led both measures at this gravity. A separately trained Forge pilot selected after practicing mixed conditions reached rest 807 times on the rerun panel, with 477 in the pad span, versus 746 and 487 for matched rules. Across 16 paired Forge training runs, mixed-condition training did not show a reliable improvement over standard-only training. The repeated result is for the **original frozen pilot**, not a general training or reinforcement-learning advantage.

These are BitTrace-verified simulator results. The public example below covers the standard-gravity benchmark; it does not reproduce the high-gravity follow-up or include the frozen evaluator. No hardware or outside verification was part of these two follow-ups.

## Evidence boundaries and verification

The pinned benchmark used [Gymnasium 1.2.3](https://github.com/Farama-Foundation/Gymnasium/tree/v1.2.3), Box2D 2.3.10, native Windows x64, stock discrete settings (gravity −10, wind off), no rendering, and a 1,000-step cap. Mean return includes the last reward. Failure combines interior loss, boundary exit and timeout. Paired intervals used 10,000 resamples of complete reset pairs.

- **Check the reference and published results:** use the [headless example and rerun checklist](../examples/gymnasium-lunarlander-v3/README.md).
- **Export parity:** an ATmega328P instruction and virtual serial replay matched 243,918 recorded exchanges. No physical board or real USB timing was tested. This evidence is separate from the simulator score and is not required for a rerun.
- **Independent rerun:** reproducing the public statistics is not the same as rerunning Forge. The frozen evaluator remains private. Independent flight reproduction needs a separately approved evaluator. Repeat the published panel first; then have the reviewer choose fresh seeds after model freeze and publish both runs separately.

For agents: [benchmark-first guide](if-you-cant-beat-em-join-em.md) · [build decision graph](../docs/agent/build-decision-graph.json).
