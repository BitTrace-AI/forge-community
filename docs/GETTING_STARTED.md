# Get started with Forge

Forge is designed for agents. This guide takes your agent from an approved portable download through a synthetic smoke test to preparing a build; the same commands are available for direct use.

**[Try Forge with synthetic data](#run-the-synthetic-smoke-test)** to check the shipped workflow, or **[bring your own problem](WORKING_WITH_YOUR_AGENT.md)** to plan the work around your signals and goals.

You don’t need to be a data scientist. [Working with your agent](WORKING_WITH_YOUR_AGENT.md) explains how to explore the data together, identify gaps, and test whether a perception layer improves decisions before deployment.

**Starting with unlabeled or partly labeled signals?** Before building, review [BitLearn commissioning](BITLEARN_COMMISSIONING.md), the [multisignal masks and execution runbook](BITLEARN_MULTISIGNAL_RUNBOOK.md), and the [Ottawa worked comparison](examples/OTTAWA_BITLEARN_REPLAY.md). Run the [synthetic commissioning example](../examples/bitlearn-commissioning/README.md) once to see the input handoff; it is not an accuracy benchmark.

## Prompt for your agent

Copy this prompt into your coding agent and replace the bracketed details. Give it access to your approved Forge package and an authorized workspace; describe sensitive data without pasting it into a public post. Use [Get Forge](DOWNLOADS.md) if you do not have a package.

For several classes or a stream of changing states, use the [multiclass prompt](MULTICLASS_SENSOR_GUIDE.md#a-brief-to-give-your-agent). To practice first, try the [synthetic three-class exercise](../examples/multiclass-sensor/README.md) with the Windows CPU package and Rust.

This first-model prompt includes a proposed workflow for multiple sensors in a binary task. The agent must check that your release supports it before use. The remaining sections provide setup and command reference; the instructions shipped with your selected executable govern that version.

```text
Help me build my first Forge model. Assume I'm new to Forge.

I want to detect [event or condition] from [signals] and eventually run it
on [MCU or FPGA]. A false alarm costs me [what happens]; a missed detection
costs me [what happens].

Follow the agent instructions at:
https://github.com/BitTrace-AI/forge-community/blob/main/AGENTS.md

Read the Forge design philosophy before proposing a build:
https://github.com/BitTrace-AI/forge-community/blob/main/docs/DESIGN_PHILOSOPHY.md
Use it throughout: define the smallest useful decision, benchmark current
practice, explore candidate clues (including a loose teacher if useful),
and judge success by the real task and the complete target pipeline.
The full native search and sealed final test below still apply.

For a hybrid build or a hard miss, follow:
https://github.com/BitTrace-AI/forge-community/blob/main/docs/HYBRID_SIGNAL_BUILD_AND_TRACE.md
Before refitting, replay a miss and contrast on the frozen pipeline.
Reconcile the evidence entering the Heads, surviving the mask, and moving
scores. Test acceptance separately on the same scores. Change one layer
at a time and compare at a matched false-alert budget. For a challenger,
compare both frozen models on the same cases. Align feature and bit
definitions, pinpoint which intermediate differences changed the result,
and confirm a targeted edit on fresh development cases.

Prefer native Rust for new app, host-tool and integration code when the
chosen platform supports it. Keep the release-supported evaluator and use
any language required by an existing SDK or simulator. Small data and test
harnesses can use Python without making it a deployment dependency.

Before starting the project, review relevant Forge Discussions for
examples, known issues, and lessons learned. Verify anything you reuse.

Use only workflows supported by my exact Forge release. Confirm the
Heads, Columns, LESO, and ESO terminology and operations below against its
shipped instructions. If the package, example, or required workflow is
missing or unsupported, explain the gap before proceeding; don't invent
commands or substitute a different architecture silently. Ask for missing
essentials and review the work and resource limits with me before a build.
Terms acceptance requiring my authority remains my decision.

1. If I don't have a package, start at Get Forge and find a compatible
   approved release. Verify the archive and its members. Follow the bundled
   README and the community guide's synthetic smoke test if the example
   ships with this release. Use this executable's commands and schemas.
   Tell me what actually passed and what was skipped before moving on.

2. Look at my data before training. Check labels, sample timing, and whether
   whole recordings, machines, or people need to stay together in the split.
   Start with a simple reference method for each sensor. Use what it reveals
   to design cheap bit-based Heads.

3. For every real-data Forge build (single or multiple sensors, labeled,
   partially labeled, or unlabeled), run a broad randomized hyperparameter
   sweep across release-supported configurations and multiple distinct
   native search seeds. Before fitting, declare the supported parameter
   ranges, sampling seed, planned configurations and repeat seeds, per-stage
   population sizes and generation budgets, total run/compute budget, and
   stopping criteria. State the budget up front and proceed within approved limits.
   Run deep, complete native evolution through all required stages; do not
   replace it with a smoke test, token fit, hand-picked configuration, or
   manual vote. Record planned and actual settings, completed and failed
   runs, evaluations and stopping reasons. Narrow around repeatable gains
   on development data. If results miss the job, diagnose errors and try
   materially different supported configurations or inputs within budget.
   If scope, compute, data, or release capabilities prevent a full search,
   report the blocker and label results partial; do not silently reduce the
   budget or judge Forge from a shortcut. Keep the final test set sealed
   until the design is frozen. Report false alarms and misses with accuracy.

   For multiple sensors in a supported binary task, give each sensor group
   its own Heads and evolved Columns. Select one LESO per group and feed
   their full outputs in fixed order to one binary ESO. For missing labels,
   follow BitLearn commissioning and keep provisional targets distinct
   from independently verified evidence.

4. Freeze and export the model. Check exact replay against the export
   before touching hardware. Tell me whether we verified host replay, board
   replay, or live sensing. If flashing needs me at the bench, tell me
   exactly what to do and how we'll verify it.

5. Before deployment, evaluate the model's outputs with direct response,
   a simple fixed perception rule, and, when enough labeled data permits,
   an evolved perception-layer candidate. Use the same frozen model outputs
   and independent sequences. Measure false alarms, misses, delay and cost;
   recommend the simplest qualified policy. Read:
   https://github.com/BitTrace-AI/forge-community/blob/main/docs/PERCEPTION_LAYERS.md
   Do not assume perception-layer evolution is a Forge executable command.

If you get stuck, draft a short community post with the Forge version, OS,
failing step, exact sanitized error, what you tried, and what you expected.
Don't post or share my data, private paths, credentials, or model artifacts.
Give me the draft to review; do not publish it without my approval.
```

For an existing workspace, [continue the project](UPDATING.md#continue-an-existing-project) with its recorded version.

## 1. Download and check

Use [Get Forge](DOWNLOADS.md) to check availability and select an approved package for your system. Review and retain the applicable terms on the release page before downloading, then verify the archive checksum.

The portable commands below are for Linux x86-64, including compatible Linux under WSL, with GLIBC 2.39 or newer. Check the requirements published for the exact release you download.

After extracting the archive, open a Linux shell in its directory:

```sh
cd /path/to/extracted-forge
sha256sum -c SHA256SUMS
FORGE="$(pwd -P)/forge-cpu"
```

The included checksums detect changed package members; compare the archive with the release-page checksum as well. A successful checksum check alone does not independently authenticate the publisher.

No system installation, PATH change, source checkout, or Rust build is needed for the native command interface. Keep the explicit `FORGE` path so a different installed executable is not selected accidentally.

## 2. Let Forge describe itself

```sh
"$FORGE" capabilities
"$FORGE" agent-workflow
"$FORGE" agent-schema
```

These discovery commands describe the selected executable without starting a model-building run. A coding agent can use their output to find supported operations and required input fields.

Read the matching instructions embedded in that executable:

```sh
printf '%s\n' '{"name":"INTEGRATED-CAPABILITIES.md"}' | "$FORGE" agent-doc
printf '%s\n' '{"name":"NATIVE-WORKFLOW.md"}' | "$FORGE" agent-doc
```

`agent-doc` returns JSON containing the requested document. Follow that version's supported commands and schemas rather than guessing flags or copying an unrelated build request.

## Try the optional NVIDIA GPU build

If you downloaded the optional GPU ZIP, follow the [first GPU run](GPU_FIRST_RUN.md) to build a tiny synthetic model with resident CUDA. The CPU example below does not exercise GPU execution.

## Run the synthetic smoke test

**To try the example with your coding agent, copy this prompt. You don’t need your own data.**

```text
Help me try Forge using only its shipped synthetic example.

Start with:
https://github.com/BitTrace-AI/forge-community/blob/main/docs/DOWNLOADS.md
Follow the repository's AGENTS.md and the selected package's instructions.

Check my system and explain which approved package is compatible,
including whether it is a beta. Terms acceptance remains my decision.
Verify the package and record its release tag and checksum.

Read this exact executable's capabilities, agent-workflow, and agent-schema.
Use a fresh private workspace and run the synthetic example only if it
ships with this package. Follow its documented commands and resource limits.
Preserve any existing project's pinned version.

Report what passed, failed, or was skipped. Distinguish host replay from
board replay and live sensing. Stop after the synthetic example; do not
use my data or program hardware. If blocked, explain the failing step
and give me a sanitized help-post draft to review before publication.
```

**For direct command-line use,** complete the package and discovery checks above, then follow the example below.

This is the first complete model run to try before using your own data. Run it only if your approved package includes `docs/agent/assets/binary-workflow-example.py`. If it is missing, report that the synthetic test was not run; the discovery checks above still apply.

Run from the extracted package directory, after the checks above. This
optional example needs Python 3.9+, a C99 compiler available as `cc`, `sh`,
and `sha256sum`. They are not Forge runtime requirements. Use a private
directory on a native Linux filesystem, not a Windows-mounted workspace
that cannot enforce owner-only permissions.

**Need the ZIP?** [Download and verify it first](#1-download-and-check), then return here.

```sh
FORGE="$(pwd -P)/forge-cpu"
umask 077
WORK="$(mktemp -d "$HOME/forge-synthetic.XXXXXXXX")"
python3 docs/agent/assets/binary-workflow-example.py "$FORGE" "$WORK/full-graph" --run
```

The example prints `C99_PARITY_PASS: 8 synthetic rows, UNQUALIFIED` on success.
Keep the output and fresh work directory if you need help. Without
`--run` or `--size-only`, this helper only checks metadata. `--size-only`
checks known reservations from the pinned synthetic TRAIN inputs without fitting.
`--run` checks both metadata and sizing first. A pass verifies this synthetic
host workflow and exact C99 replay, not model accuracy on your data, an
MCU or FPGA flash, or a live sensor.

Once the example passes, use [Working with your agent](WORKING_WITH_YOUR_AGENT.md) to plan a model around your own signals. If a check fails, use [Community help](../SUPPORT.md) with the sanitized error and recorded package details.

## 3. Prepare your own build

Keep inputs and outputs outside the package in a private Linux workspace with the permissions required by the selected workflow. Under WSL, use an appropriate Linux filesystem rather than a Windows-mounted directory that cannot meet those requirements.

Use the embedded workflow instructions to choose an operation, prepare your input data, and set the build configuration and resource limits. Discover the matching schema first. For a supported workflow using the `workflow-*` interface:

```sh
"$FORGE" workflow-schema
"$FORGE" workflow-validate < workflow-request.json
```

`workflow-request.json` is the request your agent prepares for your data. The shipped synthetic helper is a working example of the request shape, not a configuration to paste into a new project. Use the exact release's schema to build the request for your own inputs. Other workflows have their own schemas and commands.

**Going from recordings to a first model:** Have your agent make a small adapter that turns raw recordings into the ordered input rows the release expects. Keep the split and input contract alongside it. If you adapt the synthetic example, replace the synthetic Head bindings, input files, provenance, and derived identities together; changing just the file path is not enough. Validate and size that request before fitting. Save a simple baseline and an explicit policy for tied scores before evaluating the frozen model.

### First real-data build checklist

**Mandatory search gate for every real-data build:** Follow the [build decision path](../AGENTS.md#build-decision-path-all-real-data-projects). Before fitting, declare broad randomized hyperparameter ranges, the sampling seed, planned configurations and multiple native search seeds, population and generation budgets for each supported evolutionary stage, total compute/run limits, and stopping criteria. Run deep, complete native evolution; narrow on repeatable development gains and log actual settings, evaluations, failures and stops. If the approved budget or release cannot support a full search, report the blocker and mark the build partial, not a completed Forge evaluation. Synthetic smoke tests and frozen replay do not require retraining.

1. **Define the input contract and split.** Map the original signals using the selected release’s bundled workflow and Head guides. Record input order, units, quantization, timing, and gap handling. Group or split chronologically as appropriate. Keep the final test data out of fitting and selection.
2. **Let the agent size before it launches.** `workflow-validate` checks metadata, not capacity. If the selected executable advertises `workflow-size`, run `"$FORGE" workflow-size < workflow-request.json` before starting training. It reads pinned TRAIN inputs for known reservations but starts no fits or claims. Adjust only the named resource settings within the approved budget, regenerate the required request identities, and recheck. Sort and deduplicate Column primitive names before calculating their identity. Demo limits are not real-project defaults. Never shrink the evolutionary search to fit a quota. If sizing is not advertised, use that package’s bundled preflight guidance.
3. **Preserve the run evidence on refusal.** Record the stage, required and configured amounts, original request, and any completed stages. Exact LESO and ESO requirements can depend on upstream winners. Never rerun a consumed workflow in place. If the package reports a pinned continuation and documents it, use the ESO-only recovery with retained parents in a separate run; do not refit completed stages.
4. **Trace the first usable baseline before the next deep sweep.** Freeze the baseline and replay a few development misses, false alarms, and correct decisions. Follow the input window through the features, masks, chosen patterns, and cutoff wherever those values are available. Find the first difference that matters, then use it to choose what to tune. Keep the final holdout sealed. This diagnostic does not replace the declared multi-seed sweep or deep native evolution.
5. **Freeze, then score the holdout.** Record the frozen model, adapter, decision rule, and version or checksums before opening holdouts. Use frozen inference without refitting. Report examples scored, exclusions, misses, and false alarms with their denominators. A successful command alone does not establish accuracy.
6. **Verify the export separately.** Follow the release’s export schema, check the emitted `SHA256SUMS`, and run the packaged native-to-C99 replay where supported. Report the number of rows checked even if the replay command is silent on success. State whether they were synthetic, training, or held-out rows. If a preprocessor is external, replay starts at the bytes it supplies. Host replay is not target compilation, board replay, or live-signal validation.
7. **Compare downstream decision policies.** With the exported model frozen, test direct output, a simple fixed perception layer, and—where justified by data and budget—an evolved candidate on the same chronological sequences. See [Perception layers](PERCEPTION_LAYERS.md). Do not tune on the final holdout or confuse post-model policy evolution with a shipped Forge command.

**Why log the winning patterns?** In this synthetic example, use masked Hamming distance with all three bits enabled. The target bank holds `T0 = 000` and `T1 = 111`; the reference bank holds `R0 = 001` and `R1 = 110`. Pick the nearest pattern in each bank. The margin is reference distance minus target distance.

| Input | Target winner (distance) | Reference winner (distance) | Margin |
| --- | --- | --- | ---: |
| `000` | T0 (0) | R0 (1) | +1 |
| `111` | T1 (0) | R1 (1) | +1 |

Both distances and the margin are identical, but both winners change. When testing a trace, check the winning IDs against the scorer as well as the scores. If a winner changes, recompute with the actual winners for each input instead of carrying over a fixed-pair effective mask. Check that tracing leaves ordinary output unchanged. See the [paired trace and tuning workflow](HYBRID_SIGNAL_BUILD_AND_TRACE.md#4-compare-model-internals-and-use-them-to-choose-the-next-change).

## 4. Integrate and keep learning

Check the terms identified by your approved release before any deployment.

Read the executable's export instructions for supported output formats and any verification needed before using them in your own application. Target compilation, hardware integration, and testing are separate steps. A downloadable host executable does not imply that every MCU or FPGA target is supported.

When you need help, use [community support](../SUPPORT.md). When you have a useful result, consider a [Model Build Report](MODEL_BUILD_REPORTS.md): final k-medoids settings, layer count, and structural settings, with measured outcomes and lessons. Exclude actual layer descriptions, generated model contents, and private data.

[Start with your agent](../README.md#start-with-your-agent) · [Continue or update a project](UPDATING.md) · [Documentation index](README.md) · [Community help](../SUPPORT.md)
