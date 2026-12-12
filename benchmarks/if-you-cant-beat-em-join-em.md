# If you can't beat 'em, join 'em

Use the benchmark twice: first as the baseline you have to match, then as a source of proven signals for a Forge model. The point is not to beat a desktop score at any cost. It is to deliver the required decisions on the hardware you can ship.

## Build three comparable paths

1. **Keep the reference intact.** Reproduce current practice and a simple rule where appropriate. Write down what each actually measures, including units, causal windows, transformations, thresholds and any alert persistence. Set acceptable misses, false alerts and delay, along with flash, SRAM, stack, timing and power limits. If the original method already meets them, keep it. If exact agreement is mandatory, try a direct fixed-point implementation before assuming a learned approximation is acceptable.
2. **Start Forge with what the reference measures.** Break a working rule into its underlying observations, not just its final score. For an acoustic rule this might mean separate candidate Heads for energy, selected band ratios, and brief versus sustained changes. Include hardware-feasible integer approximations and neighboring time or frequency ranges. Test the reference rule on the same compact measurements as well: this separates the value of a cheaper front end from the value of the learned decision. If the original rule is the only source of labels, report agreement with that rule, not accuracy against independent ground truth.
3. **Then try to improve it.** Use EDA to generate a broader bank across available channels, bands, window lengths and waveform shapes. Add genuinely different evidence, not dozens of near-duplicates, and let Forge select among plausible inputs on development data rather than assuming the usual bands will win. Compare a benchmark-informed Forge build with a broadened Forge build and remove feature families to check what earned its cost. Run broad randomized hyperparameter sweeps over supported settings and multiple seeds, with full native evolution at declared populations and generations. Iterate where development errors point to a real change. Use the pinned release's [agent workflow and setup guidance](../AGENTS.md#build-decision-path-all-real-data-projects), not settings lifted from another dataset.


## Use a reference as a loose teacher

**Distillation into an integer-native model** is one way to use a learned teacher. Quantization lowers numeric precision in a model. In this workflow, Forge instead evolves a separate integer model from examples of the teacher's behavior; it does not round or copy the teacher's weights. Use teacher decisions, or richer outputs where supported, as supervision on development data. If you only borrow measurements or train directly on verified labels, describe that workflow as such rather than calling it distillation.

Use this option when the reference is useful but too expensive to deploy, or when it can cheaply generate informative development examples. Choose the lightest useful handoff:

- **Borrow measurements.** Turn the reference's signals into candidate Heads. Supply additional hardware-feasible clues and let Forge choose on development data.
- **Learn from decisions.** Run the teacher on development inputs or complete episodes and record the decisions as training labels. Keep their source and known errors visible. The student may disagree if independent development evidence supports a better decision. For a controller, a model that agrees on saved states can still fail when its own actions change the next state. Select it on closed-loop development outcomes and test on separate, frozen episodes.
- **Use richer clues if they earn their cost.** Teacher scores, margins, or intermediate features can guide training when supported by the release. Keep training-only clues out of the shipped input contract. If an intermediate feature is an input at inference, the target must reproduce it; include that implementation's measured cost.

Keep the unchanged teacher and a credible simple baseline in the comparison. When only teacher outputs are available for evaluation, report imitation agreement, not independent task accuracy. Prefer the smallest verified solution that meets the job, including an ordinary fixed-point rule if it wins. Do not skip randomized multi-seed search or full native evolution for a new real-data Forge model.

## Decide what actually wins

Group data by the independent unit you expect to generalize to, such as a machine, installation, or recording session. Keep related windows, duplicates, and augmented copies together. Freeze inputs, configuration, thresholds, and persistence before scoring the same untouched groups for all candidates. Compare misses, false alerts, and delay at a comparable operating point; a tied aggregate score can hide very different errors. Treat site, background, gain, sensor placement and sample rate as possible confounders. If you tune after a failed holdout, mark it as reused and reserve a fresh test.

Report three things separately: **decision quality**, **frozen export parity**, and **complete target cost**. Measure acquisition, buffering, preprocessing, inference, and the alert policy together under realistic load. A tie or small accuracy loss can be a win if it is within the agreed error limits and the complete pipeline demonstrably fits where the original does not. A smaller model alone does not establish that. If neither option qualifies, report what is missing rather than calling the model deployable.

## Worked audio examples

- [Fan monitoring on an 8-bit MCU](fan-audio-compact-inference.md): from 94.13% on an early proxy audit to 97.49–97.75% with compact inputs on the final proxy replay. Follow the baseline-driven feature experiments, the stronger fixed second-look rule, and the work to stop dropped samples on the Nano.
- [Water-pipe leak screening with acoustic recordings](water-pipe-acoustic-leak-screening.md): follow two failed transfer tests, the diagnostics that changed the experiment, and the frozen candidate that cleared 95% on a small logger-group screen but not under higher gain.

If the recordings do not have reliable labels, use [BitLearn commissioning](../docs/BITLEARN_COMMISSIONING.md) and keep provisional labels separate from verified outcomes. Use the [report guide](../docs/MODEL_BUILD_REPORTS.md) before sharing any result.

## Worked control example

[Gymnasium LunarLander-v3](gymnasium-lunarlander-v3.md) shows supervised imitation of a hand-written teacher, recovery-state coverage, and a whole-episode evaluation. A fixed controller given the same tuned guidance found no clear extra return from the learned decision stage.
