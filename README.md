# BitTrace Forge

<img align="right" src="assets/byte.webp" alt="Byte, the BitTrace jumping spider mascot" width="160">

**Old Chips. New Intelligence.**

Build compact, deterministic machine-learning models for low-cost microcontrollers and small FPGAs. Forge is a local development tool for engineers working with coding agents. You supply the sensing problem, recordings, error limits, and hardware budget. Your agent helps prepare the data, compare baselines, build and evaluate models, and check the export options in your release.

See whether a useful model fits the chip you want to use before you redesign the board or specify a bigger part. Forge develops integer models on a workstation, not on the target chip. Forge does not require cloud processing. For sensitive work, keep both Forge and the agent workflow inside your approved environment.

**[Windows download](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1-windows) · [Linux download](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1) · [5-minute quickstart](#5-minute-quickstart-for-coding-agents) · [Benchmarks](benchmarks/README.md) · [Documentation](docs/README.md) · [Licensing](#availability-and-terms)**

<br clear="all">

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

Compare candidates on the same held-out data, then measure the full inference path on your target. The Forge examples below show what ran and what was measured; they are not head-to-head results.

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

This is an initial package and workflow check, not a five-minute training promise. Start with an approved executable ready to extract.

1. Read [AGENTS.md](AGENTS.md), check the applicable release terms with the project owner, and select the CPU package unless you need and have confirmed GPU support. Follow the release instructions, verify the ZIP against its published SHA-256, and record the release tag and checksum. A source checkout is not required.
2. Check that the binary starts and read the executable's own usage guidance. On [native Windows 11 x64](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1-windows), no WSL is needed: run `.\forge.exe --help` from the extracted package in PowerShell. On [Linux x86-64](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1), follow [Get started](docs/GETTING_STARTED.md) and use the explicit path to the extracted `forge` binary.
3. Read the selected executable's `capabilities`, `agent-workflow`, and `agent-schema` as directed by [AGENTS.md](AGENTS.md). Use the executable's responses for available commands, request fields, and export support. The getting-started command examples are for Linux, including compatible WSL. The native Windows CPU v1.0.1 help lists `agent-workflow`; use its embedded Windows guide (`'{"name":"WINDOWS.md"}' | .\forge.exe agent-doc` in PowerShell) for supported discovery and workflow commands. Do not assume the Linux commands are available on Windows. If a discovery command is absent, note the difference and use the embedded guide rather than guessing the schema. Run the [shipped synthetic smoke test](docs/GETTING_STARTED.md#run-the-synthetic-smoke-test) if your package documents the workflow.

   **On Windows?** Try the [CPU-only synthetic starter](examples/windows-cpu-starter/README.md) with the separate Windows CPU executable. For supported GPU runs, choose the Windows CUDA (SM89) ZIP on the [Windows release page](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1-windows) instead. The starter does not run on the GPU.

4. For real work, use the [first-model prompt](docs/GETTING_STARTED.md#prompt-for-your-agent). Tell the agent which event or condition matters, what data it can read, which target it must fit, and what a false alarm or missed event costs. Compare against a simple baseline, freeze before testing the holdout, and check on-target output, footprint, and timing separately. Don't upload protected data or model files.

After a model is frozen, you can compare its raw decisions with [a fixed or evolved perception layer](docs/PERCEPTION_LAYERS.md) on the same independent sequences. This is a separate application decision, not an automatic Forge capability.

## Documentation and community

- **[BitLearn: start with unlabeled recordings](docs/BITLEARN_COMMISSIONING.md):** Review the [multisignal runbook](docs/BITLEARN_MULTISIGNAL_RUNBOOK.md), [Ottawa worked comparison](docs/examples/OTTAWA_BITLEARN_REPLAY.md), and [synthetic example](examples/bitlearn-commissioning/README.md) before choosing training inputs.
- **[Working with your agent](docs/WORKING_WITH_YOUR_AGENT.md):** Review signals, labels, and test design before training.
- **[Download and verify](docs/DOWNLOADS.md) · [All releases](https://github.com/BitTrace-AI/forge-community/releases):** Find package choices and platform-specific release notes.
- **[Continue an existing project](docs/UPDATING.md#continue-an-existing-project):** Preserve its pinned release and verification baseline. [Review a candidate release](docs/UPDATING.md#review-a-candidate-release) before upgrading.
- **[Benchmark index](benchmarks/README.md) · [Build reports and Discussions](https://github.com/BitTrace-AI/forge-community/discussions):** See what ran, what was measured, and what still needs testing.
- **[Community help](SUPPORT.md) · [Contributing](CONTRIBUTING.md) · [Report a security issue privately](SECURITY.md):** Ask questions in Discussions and follow the [build-report guide](docs/MODEL_BUILD_REPORTS.md) when sharing results. Keep private source, generated models, model weights, actual layer descriptions, and raw data out of public posts.

Search existing discussions before posting. Community contributions happen in Discussions. Repository changes, Issues, releases, and pull requests are maintained by authorized BitTrace maintainers.

## Availability and terms

**Free to develop. Licensed to ship.** Forge is available without a software fee for development, evaluation, research, and prototyping under the applicable terms. Commercial model deployment requires a separate paid license. Read the terms linked from the [selected release](https://github.com/BitTrace-AI/forge-community/releases) before downloading, installing, or using Forge. See [BitTrace licensing](https://bittrace.ai/licensing/) for commercial deployment information.
