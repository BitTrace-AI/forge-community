# Acoustic screening for water-pipe leaks

This BitTrace study used native Windows CPU Forge 1.0.1 and compared integer model candidates against simple acoustic rules. We tested on recordings separated by physical setup or logger group rather than randomly distributing adjacent windows. These are **offline recording comparisons**, not an operational leak detector or a microcontroller benchmark.

| Dataset and holdout | Simple reference | Forge result on the same holdout |
| --- | --- | --- |
| [Dongguan outdoor training facility](https://zenodo.org/records/18631450), held-out zone, 38 leak and 28 no-leak clips | RMS: 37/38 caught, 5/28 false alerts; 89.76% balanced accuracy | Best of the two tested Forge paths on this split: 21/38 caught, 6/28 false alerts; 66.92%. This initial experiment did not give Forge absolute RMS. |
| [Texas laboratory testbed](https://data.mendeley.com/datasets/xw44wv2g88/2), looped layout for development, branched for holdout, 24 leak and 6 no-leak conditions | RMS: 24/24 caught, 4/6 false alerts; 66.67% balanced accuracy | Best of the two tested Forge paths on this split: 1/24 caught, 1/6 false alerts; 43.75%, even after offering level and shape inputs. |
| [Hong Kong buried distribution network recordings](https://data.mendeley.com/datasets/hkn8mxcjyz/1), nine held-out logger groups | RMS: 4/6 leak groups caught, 1/3 no-leak groups flagged; simple spectral proxy: 6/6 caught, 2/3 flagged. Both 66.67% balanced accuracy. | Frozen two-Head path: 6/6 caught, 0/3 flagged at recorded gain. At +6 dB digital gain: 6/6 caught, 1/3 flagged. |

## What changed and what to test next

- **Carry the strong cue into the next experiment.** The first test showed why absolute level belonged in the candidate input set. Adding it did not fix the Texas layout change: very high development scores there did not transfer. More evolution cannot recover information the sensor or measurement setup fails to capture.
- **Separate the equipment from the label.** The Hong Kong experiment compared 58 selected noise-logger recordings grouped into 30 logger IDs after removing duplicate audio that crossed IDs. Model selection used development groups only. Two held-out positive groups came from files at a different sample rate and were resampled offline. Restricting the frozen replay to the common native rate left only four leak and three no-leak groups, and all seven still matched the publisher labels. That is a check for one confound, not a larger test.
- **Test ordinary installation changes before declaring victory.** Digitally changing gain on the same held groups challenged one kind of sensitivity but did not add independent evidence. Logger IDs are not verified independent physical sites or matched pre/post-repair pairs. With only three no-leak groups, we cannot estimate a field false-alert rate or warrant 95% performance at a new installation. Reserve new verified sites, with healthy controls and documented repairs where possible. Keep all derivatives of each recording in the same split.
- **Prove target fit separately.** The screening used desktop signal preparation and was not flashed to a board. Measure the complete acquisition, spectral processing, buffering and alert path before claiming it fits a constrained device.

[Benchmark-first workflow](if-you-cant-beat-em-join-em.md) · [Benchmark index](README.md)
