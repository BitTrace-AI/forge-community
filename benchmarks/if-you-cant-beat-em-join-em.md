# If you can't beat 'em, join 'em

Use the benchmark twice: first as the baseline you have to match, then as a source of proven signals for a Forge model. The point is not to beat a desktop score at any cost. It is to deliver the required decisions on the hardware you can ship.

## Build three comparable paths

1. **Keep the reference intact.** Reproduce current practice and a simple rule where appropriate. Write down what each actually measures, including units, causal windows, transformations, thresholds and any alert persistence. Set acceptable misses, false alerts and delay, along with flash, SRAM, stack, timing and power limits. If the original method already meets them, keep it. If exact agreement is mandatory, try a direct fixed-point implementation before assuming a learned approximation is acceptable.
2. **Start Forge with what the reference measures.** Break a working rule into its underlying observations, not just its final score. For an acoustic rule this might mean separate candidate Heads for energy, selected band ratios, and brief versus sustained changes. Include hardware-feasible integer approximations and neighboring time or frequency ranges. Test the reference rule on the same compact measurements as well: this separates the value of a cheaper front end from the value of the learned decision. If the original rule is the only source of labels, report agreement with that rule, not accuracy against independent ground truth.
3. **Then try to improve it.** Use EDA to generate a broader bank across available channels, bands, window lengths and waveform shapes. Add genuinely different evidence, not dozens of near-duplicates, and let Forge select among plausible inputs on development data rather than assuming the usual bands will win. Compare a benchmark-informed Forge build with a broadened Forge build and remove feature families to check what earned its cost. Run broad randomized hyperparameter sweeps over supported settings and multiple seeds, with full native evolution at declared populations and generations. Iterate where development errors point to a real change. Use the pinned release's [agent workflow and setup guidance](../AGENTS.md#build-decision-path-all-real-data-projects), not settings lifted from another dataset.

## Decide what actually wins

Group data by the independent unit you expect to generalize to, such as a machine, installation, or recording session. Keep related windows, duplicates, and augmented copies together. Freeze inputs, configuration, thresholds, and persistence before scoring the same untouched groups for all candidates. Compare misses, false alerts, and delay at a comparable operating point; a tied aggregate score can hide very different errors. Treat site, background, gain, sensor placement and sample rate as possible confounders. If you tune after a failed holdout, mark it as reused and reserve a fresh test.

Report three things separately: **decision quality**, **frozen export parity**, and **complete target cost**. Measure acquisition, buffering, preprocessing, inference, and the alert policy together under realistic load. A tie or small accuracy loss can be a win if it is within the agreed error limits and the complete pipeline demonstrably fits where the original does not. A smaller model alone does not establish that. If neither option qualifies, report what is missing rather than calling the model deployable.

## Worked audio examples

- [Fan monitoring on an 8-bit MCU](fan-audio-compact-inference.md): a compact Forge path matched a fixed rule's proxy balanced accuracy, but a more selective fixed-rule variant scored higher. The physical board replay revealed a larger cost in capture buffering than in inference.
- [Water-pipe leak screening with acoustic recordings](water-pipe-acoustic-leak-screening.md): simple energy beat Forge on two transfer splits. A later Forge candidate beat two simple references on a small field-recording screen, but a gain change exposed its fragility.

If the recordings do not have reliable labels, use [BitLearn commissioning](../docs/BITLEARN_COMMISSIONING.md) and keep provisional labels separate from verified outcomes. Use the [report guide](../docs/MODEL_BUILD_REPORTS.md) before sharing any result.
