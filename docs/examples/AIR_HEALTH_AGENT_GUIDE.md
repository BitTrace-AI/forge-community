# Agent build guide: compositional air health

Start with [the build report](AIR_HEALTH_COMPOSITION.md), [AGENTS.md](../../AGENTS.md), and the terms and instructions bundled with the approved [Forge package](../DOWNLOADS.md). This recipe describes a new independent build, not an exact replay of a distributed dataset or a downloadable model.

## 1. Define the job before building

Use one advisory output: abnormal air-system behavior, no warning, or unknown. Do not treat the output as a leak location or use it to override controls. Agree on the false-warning budget, allowable sensitivity loss for each fault type, and detection delay. Measure at the episode level, not only on isolated windows.

## 2. Prepare causal inputs

1. Build repeatable synthetic episodes with legitimate demand, varied idle flow, pressure recovery lag, noise, and brief spikes. Include normal, pressure shortfall, and extra branch airflow in fitting. Reserve mixed faults and missing inputs for testing. Keep branch or episode identities disjoint across fit, selection, alarm calibration, and final assessment; never split overlapping windows at random.
2. Align pressure and airflow by observation time. Give each Head a distinct declared sensor identity, but give corresponding rows the same run and observation identity. Establish an idle window from the observed demand signal. In the example the current tick and previous eight ticks had to be idle. Do not expose injected fault time, class, seed, or any future reading as a feature.
3. Per Head, use current reading, median/min/max of the last five readings, commissioning median, recent median and minimum relative to that commissioning value, and change from four ticks ago. Use only an earlier known-normal commissioning period. For a synthetic reproduction choose and document one deterministic integer quantizer and clipping rule; the original experiment rounded to 0–255 after scaling and used offsets for signed changes.
4. Build two ordered 64-bit integer Heads. Preserve pressure then airflow order through export and playback. If a required reading is stale, missing, or otherwise ineligible, report unknown at the caller; do not fill it with a number and call that number healthy.

## 3. Validate, fit, and export in Forge

- Pin the executable variant, version, and SHA-256. Read its `capabilities`, `agent-workflow`, and `agent-schema` output. Discover the exact commands and request schemas supported by that executable. Do not assume an explicit HDIG node exists in the tested binary graph route.
- Configure one Column and one sensor-local LESO for each Head. Pass both branches' nonterminal evidence in the declared order to one terminal ESO. Do not combine their already-thresholded alarm outputs. Use the build report's search settings as a starting point, not as a substitute for the executable's complete schema and resource budget.
- For any extension to real recordings, follow the [mandatory search gate](../GETTING_STARTED.md#first-real-data-build-checklist): broad randomized hyperparameter sweeps over supported ranges, multiple native search seeds, deep complete native evolution, and declared per-stage population/generation and total run/compute budgets. Log actual runs and stopping reasons; report a blocked or partial search explicitly. The synthetic recipe is not a real-data search default.
- On the tested binary workflow, the route is `workflow-schema` → `workflow-validate` → `workflow-size` → `workflow-run`, with explicit pinned request files. Check admission and sizing before running. Save original run, selected model, ordered inputs, and exporter receipts in the authorized local workspace. Use `export-schema` and `export-model` for the supported native C graph export. Do not silently fall back to another model.
- Compile the generated C and verify parity with exact ordered vectors. Report its direct score/decision separately from the alert wrapper. Test unknown on missing pressure, missing airflow, stale input, and invalid idle history. If you enable confirmation, also test gap/reset, replayed timestamp, threshold ties, and valid re-entry after interruption.

## 4. Compare and report

Compare a pressure rule and an airflow rule under the same **joint** false-warning budget. Tune only on the approved development/calibration partitions. Separately evaluate a frozen immediate cutoff and persistent variants without refitting the graph. When feasible, also search for a small evolved perception policy using the same frozen Forge outputs and disjoint development episodes. Follow the [perception-layer guide](../PERCEPTION_LAYERS.md); do not imply this example already measured an evolved policy or that Forge directly exports one. Hold out whole episodes, report counts per fault type, false warnings per normal episode, and delay. Preserve paired disagreements for later parity tests.

A Windows parity pass is not a hardware deployment. Before claiming the converted build works, compare the exact same frozen score, decision, and unknown status on the target. Include input preprocessing, history buffers, thresholds, and real output code when measuring flash, static RAM, stack and time.

When sharing findings, use the [Model Build Report](../MODEL_BUILD_REPORTS.md) format. Do not post the fitted layer contents, proprietary source, raw data, or private paths in a community report.
