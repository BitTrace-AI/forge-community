# BitLearn agent runbook: multisignal mapping and masked Forge builds

Use this with [BitLearn commissioning](BITLEARN_COMMISSIONING.md) when a project starts with unlabeled or partially labeled sensor recordings. This is an agent procedure, not a Forge command. The pinned executable’s embedded workflow and schema govern the exact API. Start with the [worked Ottawa comparison](examples/OTTAWA_BITLEARN_REPLAY.md) for why the checks matter.

## 1. Define the job before touching the data

Record the event or operating decision, independent unit (machine, bearing, person, or session), sources and rights, target hardware, and acceptable misses, false alerts, delay, and CPU/RAM use. Identify independently verified labels. Prefer real labels whenever available. Derive proxies only for the parts that lack real labels, and record provenance separately. Use read-only, local source data and an authorized new working directory for outputs.

Create a recording manifest with neutral recording and group IDs, sample rates, clocks, units, channel names, start/end times, integrity checks, and partition membership. Split by independent unit before normalization, feature selection or mask fitting. Keep matched healthy/developing captures of one unit together. Never randomly split overlapping windows. Reserve separate TRAIN, DEVELOPMENT and final test groups; with few groups, preassign outer group folds and use inner groups for all tuning. A convenient slice of a previously scored set is not a new holdout.

## 2. Build a signal map, then a Head plan

Inspect gaps, saturation, aliasing, clock skew, repeatable regimes and confounding operating conditions. Plot representative traces, per-channel distributions and paired timelines without reading hidden evaluation labels. Start from obvious physics, then cast a wide net for less obvious signatures: amplitude and robust level, onset and settling, burst length/repetition, spectral bands/ratios and periodicity. Sweep actual durations and offsets, not just one large window. Long and short views must end at or before the current decision time; mark a missing, clipped or incomplete view unavailable rather than replacing it with a low measurement.

Keep a small **Head inventory**. For each proposed Head record physical sensor/segment identity, role, feature order, units, numeric representation and scale, time span, sampling rate, window hop, and expected observation latency. Give each distinct signal its own Head or Heads. Use different Heads when temporal views answer different questions, such as vibration bursts versus sustained vibration, not just to increase Head count. Preserve alignment across channels by shared observation origin and timestamp. Never join by the incidental position of a row in a file. If a channel is missing or out of sync, report it and follow the declared reject or fallback policy. A smaller single-signal build may be the right comparator or product.

| Illustrative Head plan | View | Question |
| --- | --- | --- |
| Vibration / short | Several causal subsecond segments | Did a transient occur, repeat, or settle? |
| Vibration / long | Several longer windows of the same stream | Does its level or periodic shape persist? |
| Acoustic / short | Brief energy or band-shape views | Is there a corroborating sound, or only a nuisance burst? |
| Acoustic / long | Sustained acoustic envelope or spectrum | Is support consistent over time? |

Record candidate preparation cost on the target. An offline spectral view can be valuable without being cheap enough to ship. If one enters the frozen graph, the deployed implementation must reproduce its output and satisfy buffering, numeric and latency limits.

## 3. Keep three different kinds of masks straight

| Mask | Where it acts | What the agent must preserve |
| --- | --- | --- |
| **BitLearn provisional-label mask** | Before training, on an observation or recording | Which clear positives and independently supported negatives may be labeled, which remain unknown, sources of the cues, reason, and coverage by group. |
| **LESO qualification mask** | At the LESO’s configured stage-local qualification/readout | Confirm what the pinned workflow fits and scores under this mask. Preserve the selected state, membership, ordering and widths. In the tested binary path, the full nonterminal output continues to ESO; do **not** cut it down using the LESO’s local diagnostic mask or substitute its diagnostic label. |
| **Terminal ESO mask** | At the deployed terminal readout | Verify the selected terminal mask is applied after the expected graph stages, with the original ordered inputs, width, score, margin and tie behavior. A nonzero region alone does not prove that channel improves detections. |

A **shape map** describes recurring evidence (a narrow impulse, a settling interval, an elevated band). A **labeling mask** turns chosen shapes into trusted-enough proxy roles. Fit normalization and boundaries on TRAIN only, use development-side coverage to decide if a rule yields enough independent examples, and freeze it before final evaluation. Use three outcomes: positive, negative, unknown. Unknown is not negative. Don’t assign a class name just because a cluster exists. If you cannot justify both roles across enough groups, report discovery and collect targeted verification rather than manufacturing labels.

### Worked labeling decision table

Suppose vibration is the primary proposed cue, and audio has independent evidence but may go quiet on real events. Compare both policies with the **same negative rule**. Here, plus means strong shape support, minus means strong evidence of the opposite, and question mark means ambiguous. This is an example for aligned, valid observations, not a rule to copy onto a production machine. Sensor dropout follows the separate validity/fallback policy.

| Vibration | Acoustic | Strict agreement | Vibration-led |
| --- | --- | --- | --- |
| + | + | positive | positive |
| + | − or ? | unknown | positive |
| − | − | negative | negative |
| − or ? | Any other combination | unknown | unknown |

Check which recordings contribute the added positives. Keep **both** channels in the model in both arms; the changed rule is for the training targets, not a change to the sensor graph. Compare the direct rules too before crediting the trained model. If audio is the better-supported primary cue in a different task, test audio-led rather than assuming vibration leads. Use memory, order, or a second look only when the extra history or new observation provides evidence; otherwise the simple policy stays.

## 4. Hand off aligned rows to the complete native path

**For this class of binary multisignal build: Head → Foundry Column → canonical LESO → terminal ESO. Do not substitute a pooled Head, spreadsheet vote, scalar score, or alternate classifier for a missing stage.** Distinct physical streams use separate LESO groups. In a supported same-sensor group, configure the distinct temporal Heads and their Columns, and require any membership that the experiment claims to compare. Preserve each selected LESO's full-width evidence in the order declared by terminal ESO. Native search can change the internal order of selected Columns within a group: derive each export input port from the **frozen graph’s selected order and pinned Head identity**, not from the initial list or by sorting names.

1. Read [AGENTS.md](../AGENTS.md), [Get Forge](DOWNLOADS.md), and [Get started](GETTING_STARTED.md). Pin the approved release and executable checksum. Query that executable’s capabilities, workflow, schema and embedded native-workflow guide. Confirm support for the required memberships, widths, masks, budgeting, frozen replay and export. If unsupported, state the blocker; do not silently run a smaller model.
2. Prepare complete TRAIN and DEVELOPMENT row sets per Head. Preserve the feature order and exact numeric format specified by the release, row/observation alignment, declared roles, and signed file references. Write an auditable local input ledger before fitting. No scoring truth travels in the feature payload for a weak-label arm. Do not label incomplete or future-dependent observations as if they were valid online inputs.
3. Use the workflow schema, validate the request, then size it. Validation checks structure, not execution capacity. Honor approved CPU, time, memory and retention budgets. Revalidate changed resource records with the release’s documented identity rules. If a run is refused, retain its stage receipts, and only use a documented continuation or make a separately identified attempt. Do not report a partial run as complete.
4. Run the actual native evolutionary workflow. Verify completed HEAD, Column, canonical LESO and terminal ESO stages, actual populations/generations/evaluations and stopping reasons. Freeze the selected model, Head plans, graphs, masks, preprocessing and decision policy before scoring final recordings.
5. Export or replay only the frozen graph, with zero fits. Preserve generated parity tests locally and compile/run them. If a required stage, input order, width, or mask cannot be proved, mark the run incomplete even if overall accuracy looks good.

### Runnable Windows command sequence

For native Windows, start with the pinned release’s embedded Windows guide (`'{"name":"WINDOWS.md"}' | & $Forge agent-doc`). The command sequence below is for releases that advertise this workflow and export family.

Use the released CPU executable by default. This is the verified command family for the workflow used in the examples, not a substitute for the release’s request schemas. JSON file names below are the agent’s schema-valid, pinned, project-local requests. Stop on nonzero exit and inspect the response before continuing.

~~~powershell
$Forge = 'C:\path\to\forge.exe'
& $Forge capabilities
& $Forge agent-workflow
& $Forge agent-schema
'{"name":"NATIVE-WORKFLOW.md"}' | & $Forge agent-doc
& $Forge workflow-schema
Get-Content -Raw .\workflow-request.json | & $Forge workflow-validate
Get-Content -Raw .\workflow-request.json | & $Forge workflow-size
Get-Content -Raw .\workflow-request.json | & $Forge workflow-run
& $Forge export-schema
Get-Content -Raw .\export-request.json | & $Forge export-model
~~~

See the supported [synthetic Windows demo](../examples/bitlearn-commissioning/README.md) for runnable prep-only and trained-model examples and the [two-sensor build guide](examples/AIR_HEALTH_AGENT_GUIDE.md) for graph composition. The shipping synthetic script is a smaller handoff example, not a four-Head Ottawa fixture. Its fitted artifacts are not inputs to your real build.

## 5. Run a sweep, not a token fit

Cross candidate **temporal layouts** with broad randomized native hyperparameter sweeps over supported settings and multiple distinct search seeds. Test the obvious feature banks and a broad set of waveform and spectral alternatives; vary population, generations, allowed mask scopes, depth, and documented search settings as applicable. Declare parameter ranges, sampling and native seeds, planned configurations, per-stage population and generation budgets, total run/compute limits and stopping criteria before fitting. Run deep, complete native evolution; use several seeds at comparable budgets and vary one factor in follow-ups if you want to know which caused a gain. Log actual runs, evaluations, stops and configurations that tie or fail, not just the winner. A smoke test checks wiring; it is not a substitute for complete evolutionary search. If the full search is blocked, report why and mark it partial rather than silently shrinking the budget. Increasing generations is not a cure for a bad proxy label or an unobservable fault.

Before tuning, state what a meaningful change looks like in job units: a recovered event, fewer false alerts at the same miss budget, equivalent performance on less hardware, or shorter delay without another regression. Keep looking while a distinct, affordable hypothesis gives repeatable gains on independent development groups. Narrow around winners, compare simple alternatives, then stop when gains stop repeating or the next step needs new evidence. Do not keep reopening or tuning against the final test.

## 6. Verify the handoff and report the right numbers

- **Check alignment and identity:** every paired window has the same source observation and causal cutoff; every frozen port maps to the actual selected Head. Compare the ordered intermediate evidence available in the native/export report, terminal score and decision on identical, including boundary, inputs.
- **Check masks without conflating them:** verify LESO qualification against the recorded qualification settings. Verify that the next stage receives full nonterminal evidence, not a mask-trimmed substitute. Check that variations limited to excluded bits at the relevant readout do not change that readout; include a retained-bit positive control. Run this at the correct representation boundary, not by toggling a raw sensor sample and guessing which bits changed.
- **Investigate misses by stage:** compare what the labeling mask would assign, what each LESO’s local masked readout favors, and what ESO decides. If both local readouts favor a fault but ESO does not, inspect ordered evidence and terminal contribution before changing the label rule. The local LESO vote and the terminal contribution are different diagnostics. Use paired ablations or a new held-out comparison before claiming a cause.
- **Qualify the final alert policy:** compare raw windows, a simple causal persistence baseline and any bounded second look on identical sequences. Tune policy only on development, then freeze it. Test gaps, reset, unreliable sensors, short events and stale state. Report event misses, false alerts and alert delay, not only window accuracy.
- **Keep evidence levels separate:** report provisional-label coverage and model agreement, independently labeled class metrics, capture-level behavior, frozen native/C parity, on-target performance and field outcomes separately. A candidate chosen after reading outcomes on development folds is exploratory even if each fold train/test split was honest. Parity on prepared feature rows is not raw-sensor integration or an MCU footprint measurement.

### Required local build receipt

Retain split and source checksums; verified/provisional/unknown counts; input plan, timebase and column order; exact supported package, request and completion receipts; stage IDs and selected ordering; masks at their documented boundaries; full sweep budgets and actual stops; frozen model and export identities; zero-fit replay and compiled parity receipts; matched baseline scores; event-level alert policy; and unmeasured deployment costs. Exact identities, masks, vectors and generated artifacts belong in the authorized local project. For public reports, follow [Model Build Reports](MODEL_BUILD_REPORTS.md): no actual layer descriptions, raw data, generated models, weights, customer identifiers or proprietary code.
