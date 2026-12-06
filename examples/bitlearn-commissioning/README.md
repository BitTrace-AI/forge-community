# BitLearn commissioning demo

[Download the synthetic example ZIP](BitLearn-Synthetic-Example.zip). It contains both PowerShell scripts, the workflow template, and this guide. To see how the workflow transfers to real multisignal recordings, read the [agent runbook](../../docs/BITLEARN_MULTISIGNAL_RUNBOOK.md) and [Ottawa comparison](../../docs/examples/OTTAWA_BITLEARN_REPLAY.md) in the repository. The [online example page](https://github.com/BitTrace-AI/forge-community/tree/main/examples/bitlearn-commissioning) has those links if you are reading an extracted copy.

Run the example from PowerShell (no Forge installation, Python, network or hardware needed):

```powershell
.\demo.ps1 -OutputDirectory .\demo-output
```

It writes `synthetic-acceleration.csv` (neutral clip IDs), `discovery-sweep.csv` (216 combinations of clip, time range and frequency), `replay-results.csv` (comparison policies), and `memory-replay.csv` (six decisions comparing no memory, fixed lookup and bounded recall). The replay reveals the scenario names only after making the decisions. The fixture deliberately supplies two known frequency bands and margins. It does not train a classifier, discover winning bands automatically, estimate accuracy, or benchmark a device. Run it in a fresh directory if you want to preserve prior CSV outputs.

| Look for | What the fixture shows |
| --- | --- |
| Same RMS, different frequency shape | The 8 Hz and 20 Hz steady tones have the same level. The simple RMS cutoff calls neither novel. A one-second two-band view distinguishes them. |
| A change that memory can and can't catch | Bounded recall remembers mode A after mode B. It also makes a stale call when A changes without warning. Only independently verified feedback fixes that call for subsequent readings. The fixed lookup is better at cold start; recall can adapt but can also go stale or expire. |
| A second look that changes the decision | A borderline first second becomes high after three **new** seconds. Always checking spends six extra looks; gating spends three. The gated decision takes four seconds on those three clips. |
| What gating misses | The brief high-band burst is confidently high at first, so the uncertainty gate never checks it. If the job is to report **sustained** high behavior, one additional confirmation second rejects it; if the job is to catch short bursts, that same rule would suppress a real event. |
| When to abstain | The mixed-throughout clip and the incomplete tail remain unknown after the gated check. They aren't silently converted to low. |

## Reproduce and extend

1. **Multiscale sweep:** Try 0.25, 0.5, 1 and 2 seconds with multiple causal starting offsets on a longer fixture. Extend the signal generator to sweep several frequencies and burst lengths; choose on development clips, freeze the candidate, then replay different offsets, amplitudes and nuisance tones. Log the window length, rate, band and time-to-decision. The integer-Hz tones in the supplied fixture are intentionally clean; real data can leak energy across neighboring bins.
2. **Memory:** Treat `confirm_high_next_1s` as one bit of fixed history (a high result pending confirmation). Compare immediate, two-consecutive, and an onset-preserving policy that can log a first hit without sending a sustained-action command. Add a gap between votes and reset the pending bit on gaps. Then try bounded recall for a verified recurring operating mode: clear it on reset, age it out, and test a changed installation to see when stale recall hurts. Compare against a fixed mode rule using the same input and state budget.
3. **Cost and fairness:** Compare the alternate cue alone, always checking, and a periodic policy using exactly three checks chosen before replay. Run across several clip orders. Measure extra samples and decision delay separately from whether the policy answers the job; include unknowns. The fixture tests mechanics only. For a real-data unlabeled intake and its limits, see [the commissioning guide](../../docs/BITLEARN_COMMISSIONING.md).

The spectral math here uses workstation floating point to explain the method. If a view earns a place on target, choose and measure the simplest suitable implementation with the intended numeric precision and full buffering cost.

## End-to-end: raw waveform to trained Forge model

The earlier `demo.ps1` isolates the effects of different observations, persistence and memory. The separate [`forge-handoff.ps1`](forge-handoff.ps1) shows how to turn an unlabeled waveform survey into a trained Forge model. It generates all input locally, needs no Python or GPU, and never contacts a service.

From the example folder, prepare input rows without Forge or labels:

```powershell
.\forge-handoff.ps1
```

To prepare, train and score, use the public [Forge v1.0.1 Windows CPU release](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1-windows):

```powershell
.\forge-handoff.ps1 -ForgeExe 'C:\path\to\forge.exe'
```

Both modes print their fresh local output folder. Use `-WorkParent` to choose an existing local NTFS directory. The script checks the release executable's SHA-256 and keeps training and export in owner-only directories. The workflow recipe is adapted from the [Windows CPU starter](../windows-cpu-starter/README.md); the ZIP ships settings and synthetic generators, not fitted models, generated C, data dumps, or a Forge executable.

| File | What you can check |
| --- | --- |
| `raw-unlabeled.csv` | Timestamped waveform samples and recording/split IDs. No class column. |
| `input-plan.json`, `discovery-lock.json` | Seven scanned frequency bins, four candidate durations, selected two bins and duration, and hashes of the frozen input plan and unlabeled rows. |
| `forge-inputs-unlabeled.csv` | One row per recording/window. Feature value and hex bytes before labels are joined. The prep-only mode stops here. |
| `train.json`, `development.json`, candidate `workflow-request.json` | Verified fixture labels joined by recording ID, packed inputs and batch file checksums. Inspect one request rather than guessing the schema. |
| `sweep-plan.json`, `development-sweep.csv`, `winner-lock.json` | Complete declared grid, native development scores, and the frozen winner. |
| `handoff-result.json`, winner's `workflow-run-response.json` and `sample-export/` | Exact held-out decisions, accuracy and the fixed-rule comparison; local references to the trained model and generated C. The C is not compiled in this demo. |

**Search and test.** The 24-run grid crosses three seeds, two population/generation pairs (8 x 8 and 16 x 16), two Column mutation rates (25% and 50%), and two terminal depth sets ([1] and [1, 2]). Every run completes the four native Forge stages; there is no stand-in classifier or early exit for achieving a good score. The grid covers these settings, not every Forge parameter. Train on 32 labeled fixture recordings; select on 16 separate labeled development recordings by balanced accuracy, breaking ties by lower budget then candidate ID. Replay only the frozen winner on 40 independently generated test recordings (20 per class), without fitting. The fixture tests a 95% minimum. The preset comparison is a fixed threshold of 500 on the same band fraction. When it ties, the fixed rule is the simpler solution for this toy task.

**Verified Windows run:** Native Forge completed all 24 campaigns, with 3,840 reported Column logical evaluations. Development balanced accuracy was 93.75-100%. The frozen winner scored 40/40 on the held-out synthetic recordings, clearing the 95% target; the fixed threshold also scored 40/40. That tie is why this example demonstrates the input handoff and training mechanics rather than a reason to deploy the more complex model.

The fixture generator records the answer internally. Discovery receives only signal and split; the supervised workflow first reads train/development truth after freezing the input recipe. Test truth is read only after predictions. This is procedural separation inside a local script, not an independent evaluator or a field validation.

For the separate real-data comparison of provisional shape masks and verified labels, see [Shape masks in the commissioning guide](../../docs/BITLEARN_COMMISSIONING.md#shape-masks-assign-provisional-labels-only-where-the-evidence-agrees). This synthetic example does not reproduce the SisFall benchmark.
