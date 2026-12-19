# Detecting walking from ankle accelerometer recordings with Forge

BitTrace build report, December 2026. Built with native Windows Forge v1.0.1 CPU; evaluated on held-out people and replayed in the [Movesense Avocado PC simulator](https://www.movesense.com/docs/esw/sensor_simulator/). BitTrace used a coding agent to assist with the build and verification.

**Looking for physical hardware tests?** We ran a separate [five-activity classifier on a physical Movesense Flash](movesense-multiclass.md#6-verify-the-actual-delivery-path) using live signals at the waist. The study below covers a binary walking detector replayed in the PC simulator using ankle recordings.

## Data and split

[Mobi-G v1.0, Lanoie et al.](https://doi.org/10.5683/SP4/BL2YTA), CC BY 4.0, motion archive only. The recordings were captured with ankle-worn Movesense sensors. The task was walking versus other annotated activity, not fall detection or clinical diagnosis. Use three-axis accelerometer samples at 52 Hz and consecutive, non-overlapping windows of 104 samples (two seconds). Label walking by a majority of annotated samples; reset at gaps or unannotated rows and exclude incomplete tails. No clinical data were used.

| Split | People | Eligible windows |
| --- | ---: | ---: |
| Train | 40 | 26,659 |
| Development | 14 | 10,191 |
| Final test | 16 | 11,029 |

Split by person before windowing. All 856 recordings belonged to exactly one partition. Select using development balanced accuracy before opening the final test.

## Final build inputs

| Item | Safe settings from the final request |
| --- | --- |
| Structure | One Head with one Column, one LESO and one terminal ESO; no downstream persistence in the simulator-verified build. |
| Terminal search | `k_values: [1]`, `depths: [1, 2]`, `population_size: 8`, `generation_count: 8`, `retry_limit: 128`. These are requested search settings, not the contents of the fitted model. |
| LESO search | `seed: 43`, `population_size: 8`, `generation_limit: 8`, `unique_candidate_limit: 64`, `candidate_retry_limit: 128`. |
| Layers and other inputs | Exact feature mapping, layer descriptions, fitted contents and full request omitted. No generated model, weights, code or raw data distributed. |

## Held-out results

| Metric | Forge | Train-only motion threshold |
| --- | ---: | ---: |
| Window accuracy | 94.34% (10,405/11,029) | 93.46% |
| Balanced accuracy | 93.12% | 93.46% |
| Walking precision | 85.08% | 80.66% |
| Walking recall | 90.88% | 93.45% |
| Walking F1 | 0.879 | 0.866 |
| False walking windows | 397 | 558 |
| Missed walking windows | 227 | 163 |

Forge cut false walking windows but missed more walking windows. The simple rule retained slightly higher balanced accuracy. A separate offline persistence experiment reached 95.38% on the same, now reused test set and detected one fewer walking bout. It was not part of the simulator build or an independent confirmation.

## Replay and what it establishes

- The frozen exported C model scored all 11,029 test windows; on 256 distinct packed test inputs, native Forge and generated C matched exactly.
- The C export ran inside a Windows build of the Movesense Avocado simulator (SDK 2.3.1), fed by the accelerometer service. All eight captured windows matched standalone C. This checks simulator integration, not test-set accuracy on the simulator.
- Median PC simulator compute after buffering was 10.25 µs for standing and 11.40 µs for walking in that replay. This includes preprocessing and inference, not the two-second input window or logging. We did not run this ankle-based walking detector on a physical sensor or measure its on-device flash, SRAM, latency, stack use or power consumption.

## Repeat the method with a coding agent

1. Use [AGENTS.md](../AGENTS.md) and [the getting-started guide](../docs/GETTING_STARTED.md). Pin the native Windows CPU release, verify its checksum, and read the bundled agent workflow and supported request schema.
2. Obtain the motion archive from its publisher. Freeze person-disjoint partitions; log person, recording and window counts. Keep gap handling, input quantization and thresholds fitted or chosen without using the final split. Train a simple motion threshold on training data as a baseline.
3. Build candidates on training data using broad randomized hyperparameter sweeps across supported settings and multiple native search seeds, with deep complete native evolution at declared per-stage population/generation and total run/compute budgets. Follow the [mandatory search gate](../docs/GETTING_STARTED.md#first-real-data-build-checklist), record actual runs and stops, and flag incomplete searches. Rank on development balanced accuracy and record the winning configuration, preprocessing and export identity before test scoring. The published settings are enough to repeat the evaluation pattern, not to recreate an identical frozen artifact.
4. Score every eligible held-out window once. Log the confusion matrix and per-person performance, and add bout detection/delay if the decision is meant to run over time.
5. Compare the frozen native model and C export on identical packed inputs. Integrate the export in the simulator and replay known windows through the accelerometer service. Compare outputs and log timing scope. Then measure footprint and latency on the physical device before recommending deployment.

[Benchmark index](README.md) · [Model Build Reports](https://github.com/BitTrace-AI/forge-community/discussions/categories/show-and-tell)
