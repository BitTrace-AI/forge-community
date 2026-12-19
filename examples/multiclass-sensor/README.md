# Classify three vibration tones with the Windows CPU release

This example teaches a coding agent to fit three binary Forge graphs, check each exported decision and combine the answers in Rust. A sensor supplies one second of simulated vibration. The application reports 4 Hz, 8 Hz or 16 Hz. If there is no clear single answer, the application distinguishes silence or weak evidence (`NO_MATCH`) from competing detections (`CONFLICT`).

The full exercise requires Windows x64 and the v1.0.1 CPU release, which supports static binary graph export. Rust unit tests alone do not execute Forge or demonstrate support on another platform. Each graph answers one question about one frequency. Rust owns the three-class decision. This is a synthetic integration exercise with no device, personal recordings or private Forge sources.

## Run it

1. Follow [Get Forge](../../docs/DOWNLOADS.md) for the **Windows x64 CPU v1.0.1** package. Read the applicable bundled terms and check the ZIP against its published checksum. Extract it separately. The launcher also checks the executable against the same pin as the [Windows CPU starter](../windows-cpu-starter/README.md).
2. Use a Windows x64 host with Windows PowerShell 5.1 or PowerShell 7, Rust and Cargo (tested with Rust 1.90 MSVC), the MSVC linker and Windows SDK. These build tools are for the example. Keep the full checkout so Rust can read the [public workflow template](../windows-cpu-starter/sample/workflow.json).
3. From the repository root, run the commands below. Adjust the executable path. On a new machine, first populate the dependency cache with `cargo fetch --locked` inside this example, or provide the same locked dependencies offline. The launcher uses Cargo offline.

```powershell
Set-Location .\examples\multiclass-sensor
.\Start-Multiclass.ps1 -ForgeExe 'C:\Forge\forge.exe'
```

Use an existing local, unsynced NTFS folder with `-WorkParent` if the default local application folder is unsuitable. Use a short path. The launcher creates a new private directory and separate owner-only directories for each graph, then runs unit tests and the exercise. It prints the results location. Keep the original directory when investigating failures. Each invocation creates a fresh attempt. Never weaken Windows security or Forge workspace checks.

## Read the result

The launcher requires three verified exports, zero refits and agreement between the fixed rule and all 14 expected masks. It reports Forge predictions separately. A completed run can still contain classification errors. Here is how the launcher reports a fit that misses two windows.

```text
Pipeline complete: 3 native binary graphs, 12 stages, 0 refits.
Exact masks: Forge 12/14, fixed rule 14/14.
CHECK: 2 Forge mismatch(es). Inspect the marked rows in result.json.
```

Look for `MISMATCH` in the console and `"mismatch": true` in `result.json`. To also require every fitted decision to match the expected mask, add `-StrictMasks` to the launch command. This returns an error after saving the evidence if any prediction disagrees. Each launch fits new graphs.

In two fresh workspaces with identical source batches and requests differing only in file paths, Forge matched 14/14 and 12/14 masks. The second fit returned `NO_MATCH` for two 16 Hz windows at level 18. Head and column model hashes matched across these runs. The first differing hashes appeared at the canonical LESO stage. This observation does not establish the cause. An earlier version that hashed the entire fixture, including unit tests, also missed one 8 Hz window. The current plan hashes the extractor alone and pins its line endings to LF.

The fixed rule solved this intentionally easy fixture in both fresh workspaces. The exercise checks integration and exposes errors. These examples have been examined during development. Reserve new groups for independent validation before making any accuracy claim.

## Reproduce the decision

[fixture.rs](src/fixture.rs) synthesizes independent 64-sample windows at 64 Hz with varying phase, amplitude and noise. [features.rs](src/features.rs) projects each waveform onto sine and cosine at three known frequencies. Each graph receives one magnitude in units of 50 signal counts as a little-endian signed 64-bit integer. The extractor only sees samples. The generator keeps the excitation mask for training labels and scoring. No row ID or split name enters an inference vector.

Each graph learns its own tone as `TARGET` and the other two as `REFERENCE`. All three see the same source splits. There are 48 training windows and 24 development windows per graph. The unit tests use training and development sources and small, separate fixtures. The test binary cannot request the held-out split. The main program generates the 14 held-out windows only after all three fits complete, checks for repeated IDs and raw waveforms across all 86 sources, and then requests frozen predictions. Different waveforms can produce the same coarse magnitude. The fixed baseline scores the held-out sources after all three exports.

[main.rs](src/main.rs) builds each request from the starter template, recomputes plan and batch identities, and runs `workflow-validate`, `workflow-size` and `workflow-run`. It requires a completed Head, Foundry Column, canonical LESO and terminal ESO in order. For each stage it checks the completion state, verifies the file is inside the graph workspace and matches the file digest to both reported hashes. It confirms that the export references the verified head and terminal, calls `export-model`, requires `EXPORT_COMPLETE` and checks the native reference decisions with zero refits. This launcher does not compile the generated C. The result is a workstation check.

A positive sets one bit in the order 4, 8, 16 Hz. The Rust rule accepts exactly one bit. For the fixed baseline, a magnitude of 10 or more sets that bit. Both paths receive the same measurements. The comparison checks the **entire bit mask**, including which tones caused a conflict.

| Held-out source | Windows | Expected mask in decimal | Application result |
| --- | ---: | --- | --- |
| Single tone | 12, four per frequency | 1, 2 or 4 | Corresponding tone |
| No excited band | 1 | 0 | NO_MATCH |
| Simultaneous 4 and 16 Hz | 1 | 5 | CONFLICT |

Inspect `result.json` for per-window measurements, masks and results. If a label differs, first check the expected and fixed masks. For example, `TEST-005` is row 5 counting from zero. Read `rows[5].rows[0].terminal.decision` in each graph’s `export/vectors/core-results.json`. Compare the three decisions to the bits of `forge_mask` using `TARGET` for a set bit. If those bits match, inspect the mismatched graph on training and development data. If they differ, check graph ordering and the Rust decision rule. Keep all runs. Avoid selecting the best rerun or tuning on these test rows. If a native command fails, read its local response and any stderr file. Keep generated exports, logs and model artifacts private.

## Adapt the exercise

Change the signal generator and the measurement function separately. For example, generate three different pulse rates, measure the evidence for each rate from the waveform alone and keep an ambiguous case. Update the feature names, quantities, bounds, units, source identities, expected masks and baseline together. Change the launcher’s graph directories if you change the band names. Add a test for every decision boundary. Decide in advance whether concurrent activities should return multiple labels or a conflict.

For field data, split by independent machine or recording before windowing. Freeze feature design, training budgets and acceptance rules on training and development sources. Evaluate the complete decision on unseen groups, including wrong classes, no matches, conflicts and time to confirmation. Compare against a fixed rule with the same inputs. Budget all three inference paths, the feature extractor and the decision logic together. See [Perception layers](../../docs/PERCEPTION_LAYERS.md) and [tracing a difficult decision](../../docs/HYBRID_SIGNAL_BUILD_AND_TRACE.md).
