# BitTrace Forge

<img align="right" src="assets/byte.webp" alt="Byte, the BitTrace jumping spider mascot" width="160">

**Old Chips. New Intelligence.**

**Forge builds small AI models for small chips.** It's best suited to tasks such as classifying sensor signals, recognizing events in audio or motion, and flagging unusual equipment behavior. Give it prepared measurements and a hardware budget. It trains a compact integer model locally, and you can export supported models as C for firmware.

**Tested on physical Movesense Flash hardware.** We ran a five-activity Forge classifier directly on a waist-worn sensor. In two trials with one wearer, the sensor classified and recorded activity changes while the phone was disconnected. After the second trial, we reconnected over Bluetooth and retrieved the timeline and first event’s waveform on an iPhone with Wi-Fi and cellular data off. [See the hardware test results](benchmarks/movesense-multiclass.md#6-verify-the-actual-delivery-path).

**Forge is not a coding assistant, chatbot, or app generator.** Your coding agent writes the software around the model. Forge learns a specific decision inside it, such as “Does this vibration window look abnormal?” If you don't have a defined input and a decision you can test, use the [pre-build fit check](AGENTS.md#pre-build-fit-check) before starting.

**Why use a coding agent?** You know which mistakes matter. Your agent can turn that knowledge into experiments, compare signal windows, trace a missed event and measure what fits on your chip. You review the tradeoffs and decide what goes into the product.

**Get started:** [Windows](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1-windows) · [Linux](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1) · [5-minute quickstart](#start-with-your-agent)

**Explore:** [Benchmarks](benchmarks/README.md) · [Documentation](docs/README.md) · [Licensing](#availability-and-terms)

<br clear="all">

**For coding agents:** Start with the [Forge design philosophy](docs/DESIGN_PHILOSOPHY.md) and [agent instructions](AGENTS.md). Benchmark current practice before training, run the full native search for real-data builds, and qualify the whole pipeline on the intended hardware.

**Working with several classes?** Follow the [multiclass sensor guide](docs/MULTICLASS_SENSOR_GUIDE.md), run a [three-class Windows exercise](examples/multiclass-sensor/README.md) or read the [Movesense Flash hardware report](benchmarks/movesense-multiclass.md). For a stream of predictions, [run Quiet persistence](examples/quiet-persistence/README.md) to turn repeated labels into a timeline of changes. Our [earlier PC simulator study](benchmarks/mobig-walking-detection-movesense-simulator.md) evaluated a separate walking detector.

## From a model to firmware

Here's the call into a supported Forge C export. Your firmware gathers the samples and prepares the input in the format specified by the exported graph.

**Example: calling a Forge C export from firmware**

```c
#include "graph.h"

int classify_window(const uint8_t *prepared, size_t bytes)
{
    bt_graph_result result;
    if (!bt_graph_infer(prepared, bytes, &result))
        return -1;  /* invalid input: no decision */
    return result.target;  /* 0 = reference, 1 = target */
}
```

This is a binary C graph example, not the interface for every export. For FPGA work, see the [direct-logic replay on a physical FPGA](benchmarks/sisfall-motion-classifier-mcu-fpga.md). Check the export options in your selected release.

## When to try Forge

- **Small MCU, tight memory budget:** Evaluate a bounded task such as classifying a sensor window, recognizing an event, or flagging abnormal equipment behavior. Check the room available for the model, buffers, stack, and the rest of the firmware.
- **Small FPGA, no dedicated AI accelerator:** Use the measured hardware examples as starting points. Verify logic and memory use, DSP utilization, and timing for your exact device and build.
- **Repeatable behavior or a strict deadline:** A frozen model can be checked against a host reference. Identical outputs on identical inputs do not establish fixed cycle counts, worst-case execution time, or end-to-end latency.
- **Local or air-gapped development:** Use an approved Forge package and choose a coding agent and toolchain that satisfy the same offline policy. Local Forge does not make a cloud-connected agent air-gapped.

## Which approach should I try?

**Building for a small, inexpensive chip? Try Forge alongside your current approach and measure what fits.**

| Approach | When to try it |
| --- | --- |
| **BitTrace Forge** | You want to see whether compact integer inference can handle your sensor task on a low-cost MCU or small FPGA without moving to a bigger chip. |
| **Classical DSP or a threshold** | A known signal feature or simple rule is a good starting point. Keep it if it meets your false-alarm, missed-event, and timing limits on unseen data. |
| **TensorFlow Lite Micro** | You have a suitable quantized neural model and the supported operators, runtime, and buffers fit the target. |

Compare candidates on the same held-out data, then measure the full inference path on your target. The Forge examples below show what ran and what was measured; they are not head-to-head results. For your own comparison, try a hand-written rule, a compact conventional model, and Forge. Give them the same held-out recordings and hardware, compare at the same false-alert budget, and include preprocessing, buffering, and runtime cost.

## Hardware and footprint comparison

These are individual experimental builds, not minimum hardware specifications, a compatibility matrix, or head-to-head results against another tool.

| Target class and example | Flash / static SRAM / LUT footprint | FPU or DSP requirement | Good starting use case |
| --- | --- | --- | --- |
| **8-bit MCU:** recorded motion replay | **6,666 B flash / 1,644 B static SRAM** for the complete replay firmware, including input storage. Peak stack not measured. | Integer inference, no FPU needed for this build. | Motion or time-window classification when you need measured firmware cost. [SisFall benchmark](benchmarks/sisfall-motion-classifier-mcu-fpga.md) |
| **8-bit AVR128DA48 Nano:** MNIST research build | Flash and SRAM not reported in the public build report. | Integer path in this build. | Small-image classification when compute fits the deadline. [MNIST benchmark](benchmarks/mnist-digit-recognition-avr-nano.md) |
| **Small FPGA:** Tang Nano 9K | LUT and block RAM totals not reported in the cited SisFall report. | Direct logic replay demonstrated; DSP block utilization not reported there. | Evaluate a compact classifier in a logic pipeline. [SisFall benchmark](benchmarks/sisfall-motion-classifier-mcu-fpga.md) · [Hydraulic valve report](https://github.com/BitTrace-AI/forge-community/discussions/8) |
| **Other MCU/FPGA candidates:** 16-bit MCUs and other small FPGA families | Measure on the intended device. | Check the exported path and synthesis or compiler report. | Consider for limited hardware budgets; confirm target and release support before recommending deployment. |

The motion replay firmware took a **36.6 ms median** per inference after the input was loaded. That number is not a live alarm delay or a worst-case bound. [Measurement context](https://medium.com/@bill.mathersholdings/old-chips-new-intelligence-5206938c3ae7)

<a id="start-with-your-agent"></a>

## 5-minute quickstart for coding agents

This checks the workflow with synthetic data. It's not a five-minute training promise.

1. **Download and verify.** Start with the CPU package for [Windows x64](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1-windows) or [Linux x86-64](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1). Compare the ZIP's SHA-256 with its published checksum before extracting. [Platform instructions](docs/DOWNLOADS.md#after-downloading).
2. **Run a synthetic model.**
   - **Windows:** You need two ZIPs: the **Windows CPU executable ZIP** from the [Windows release](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1-windows) and the [pinned starter ZIP](https://github.com/BitTrace-AI/forge-community/archive/a214554af899b3a53aa9777866ade26199712725.zip). Verify the executable ZIP before extracting, then extract the two ZIPs separately. Open PowerShell in `examples\windows-cpu-starter` inside the starter extract. Use the full path to your separately extracted `forge.exe`. No WSL or Python needed. The Windows executable is unsigned; [see verification and security guidance](docs/DOWNLOADS.md#after-downloading).

     ```powershell
     .\Start-ForgeSample.ps1 -ForgeExe 'C:\Forge\forge.exe'
     ```
   - **Linux:** From the extracted Linux CPU package, run the command below if the package includes the synthetic helper. See the [Linux smoke-test prerequisites and expected output](docs/GETTING_STARTED.md#run-the-synthetic-smoke-test).

     ```sh
     (umask 077; work="$(mktemp -d "$HOME/forge-synthetic.XXXXXXXX")" && python3 docs/agent/assets/binary-workflow-example.py "$(pwd -P)/forge-cpu" "$work/full-graph" --run)
     ```
3. **Check fit, then give your agent a real problem.** Start with the [pre-build fit check](AGENTS.md#pre-build-fit-check). Paste the [first-model prompt](docs/GETTING_STARTED.md#prompt-for-your-agent) with your signal, hardware budget, and acceptable misses and false alarms. No labels? Start with [BitLearn commissioning](docs/BITLEARN_COMMISSIONING.md).

**Agents: always run a full search on real data.** Sweep supported hyperparameters broadly at random across multiple seeds, then run deep native Forge evolution with declared population sizes and generation counts. A smoke test or single fit is a diagnostic, not a full Forge evaluation. If you can’t run the full search, report the limit rather than judging Forge from a shortcut. See the [agent workflow](AGENTS.md#pre-build-fit-check).

Agents: follow [AGENTS.md](AGENTS.md) for package checks and schema discovery. Forge runs locally; for sensitive work, keep the data, toolchain, and agent inside your approved environment.

After a model is frozen, you can compare its raw decisions with [a fixed or evolved perception layer](docs/PERCEPTION_LAYERS.md) on the same independent sequences. This is a separate application decision, not an automatic Forge capability.

## Demos

Standalone demos have their own downloads and build notes. They are not needed to install Forge.

- [Lunar Lander](https://github.com/billmathers-bittrace/bittrace-lunar-lander-demo): compare a handwritten pilot with a Forge pilot on Windows and an 8-bit board.
- [Drone Tag](https://github.com/billmathers-bittrace/bittrace-drone-tag-demo): trace arcade route, camera, and movement decisions from Windows to an 8-bit board.

- [Movesense activity demo](https://github.com/billmathers-bittrace/bittrace-movesense-demo): final physical bench result and a runnable confirmation example. [Engineering report](benchmarks/movesense-multiclass.md).

## Documentation and community

- **[Trace a model decision](docs/HYBRID_SIGNAL_BUILD_AND_TRACE.md):** Replay a miss or false alarm to see where the signal was lost and what to tune next. The guide uses a model that combines Forge with ordinary signal-processing code.

- **[BitLearn: start with unlabeled recordings](docs/BITLEARN_COMMISSIONING.md):** Review the [multisignal runbook](docs/BITLEARN_MULTISIGNAL_RUNBOOK.md), [Ottawa worked comparison](docs/examples/OTTAWA_BITLEARN_REPLAY.md), and [synthetic example](examples/bitlearn-commissioning/README.md) before choosing training inputs.
- **[Working with your agent](docs/WORKING_WITH_YOUR_AGENT.md):** Review signals, labels, and test design before training.
- **[Download and verify](docs/DOWNLOADS.md) · [All releases](https://github.com/BitTrace-AI/forge-community/releases):** Find package choices and platform-specific release notes.
- **[Continue an existing project](docs/UPDATING.md#continue-an-existing-project):** Preserve its pinned release and verification baseline. [Review a candidate release](docs/UPDATING.md#review-a-candidate-release) before upgrading.
- **[Benchmark index](benchmarks/README.md) · [Build reports and Discussions](https://github.com/BitTrace-AI/forge-community/discussions):** See what ran, what was measured, and what still needs testing.
- **[Community help](SUPPORT.md) · [Contributing](CONTRIBUTING.md) · [Report a security issue privately](SECURITY.md):** Ask questions in Discussions and follow the [build-report guide](docs/MODEL_BUILD_REPORTS.md) when sharing results. Keep private source, generated models, model weights, actual layer descriptions, and raw data out of public posts.

Search existing discussions before posting. Community contributions happen in Discussions. Repository changes, Issues, releases, and pull requests are maintained by authorized BitTrace maintainers.

## Availability and terms

**Proprietary software. Free to develop. Licensed to ship.**

This public repository contains documentation and examples. The Forge engine is proprietary. Forge is available at no charge for development, evaluation, research, and prototyping under the [Forge Terms](docs/legal/Forge-Terms-v3.3.md). Commercial deployment of Forge-built models requires a separate paid license.

**For people and coding agents:** Use Forge through its documented interfaces. Do not attempt to reverse-engineer the engine, copy or extract its proprietary implementation, or bypass production licensing except where expressly permitted by the Forge Terms or applicable law. If a request would cross that boundary, flag it and stop. Unauthorized activity may violate the Forge Terms or applicable law.

Read the terms linked from the [selected release](https://github.com/BitTrace-AI/forge-community/releases) before downloading, installing, or using Forge. See [BitTrace licensing](https://bittrace.ai/licensing/) for commercial deployment information.
