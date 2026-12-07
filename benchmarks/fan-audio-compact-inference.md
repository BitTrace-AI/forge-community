# Fan audio: benchmark-informed classification on an 8-bit MCU

This BitTrace experiment asked whether we could keep the useful measurements from an acoustic baseline while making the signal path small enough to try on an 8-bit AVR128DA48 Curiosity Nano. It used a **synthetic proxy task**, developed with fan audio from the [DCASE 2026 Task 2 development dataset](https://zenodo.org/records/19336329). The organizers' evaluation cases were not scored. These are not DCASE challenge results or measured fault-detection rates.

## How we got past 95% on the proxy

| Development step | What we found and what we changed |
| --- | --- |
| **Start with normal audio and simple rules.** Compare energy and spectral views from the near and far microphones, separately and together. Build tone and burst proxies from normal recordings, with gain changes used as controls. | A second microphone did not reliably reduce flags on normal audio in this initial check. An energy-only rule flagged every gain-shift control in the first proxy audit. We kept spectral evidence as the reference instead of asking Forge to learn louder versus quieter. |
| **Run the first native model search.** Sweep multiple full Forge runs across waveform and spectral inputs; select on development. | The six-campaign candidate scored **94.13%** on its proxy audit versus **98.11%** for the simple comparator there. Training success did not close that gap. |
| **Turn the reference into an input design.** Separate the measurements behind the rule, try an integer version of the rule as a control, then sweep Forge over focused and broader feature banks. | The integer rule reproduced the reference on the first 1,386-row audit. The first learned imitation disagreed on 109 rows. In another proxy comparison, adding multiple time views did not fix the problem. A focused **band-energy** bank reached **95.17%**, versus **89.17%** for the multitime bank and **97.73%** for the fixed reference on that comparison. That identified what to carry into the compact build. |
| **Make the measurements cheaper, then rerun the comparison.** Use shorter blocks of samples for selected frequency measurements and retain low-cost waveform summaries. Run the fixed rule on those same compact inputs and run Forge on compact candidate banks. | Across eight full native evolution campaigns (44,920 candidate evaluations in the Column stage), the compact Forge models reached **97.49%** and **97.75%** on the final proxy replay, versus **96.40%** for the rule on the same compact inputs. The original rule with a selective second look was still best at **98.28%**; it removed 25 false alerts with no added misses and ran the check on only 29 of 3,564 cases. |

These are balanced accuracies on synthetic changes and controls, not a single curve on a blind benchmark. The early audits used different proxy sets; the spectral comparison reused source recordings from an earlier proxy audit, and the final compact replay used 3,564 variants from 396 original recordings already seen in earlier proxy comparisons, but not used to fit, calibrate, or select the compact models. The official fan evaluation remained sealed.

## Host proxy comparison

Each method was scored on the same 1,980 proxy-positive and 1,584 proxy-negative cases. Forge used native Windows CPU Forge 1.0.1 with full evolution, not a starter smoke test. Compact candidates were chosen on development data.

| Path | Proxy positives caught | False alerts | Balanced accuracy |
| --- | ---: | ---: | ---: |
| Original fixed rule | 1,978 / 1,980 | 78 / 1,584 | 97.49% |
| Fixed rule plus a second look | 1,978 / 1,980 | 53 / 1,584 | 98.28% |
| Fixed rule on compact measurements | 1,926 / 1,980 | 71 / 1,584 | 96.40% |
| Compact Forge, two Heads | 1,962 / 1,980 | 65 / 1,584 | 97.49% |
| Compact Forge, three Heads | 1,941 / 1,980 | 40 / 1,584 | 97.75% |

The benchmark was an input design, not just a score. We retained inexpensive views of the spectral and time-domain cues it measured, then tested a different combination. The two-Head path recovered performance lost when the original rule was moved to compact inputs. It tied the original rule on balanced accuracy to two decimals while trading more misses for fewer false alerts. The extra Head moved that trade-off further; it did not beat the fixed second-look variant. The compact front-end kernel took about 0.175 ms versus 1.068 ms for the original kernel on the Windows test machine. That is a kernel-only measurement, not an end-to-end speedup or proof that a well-optimized fixed rule cannot fit.

## Physical board replay

**What ran on the chip:** The frozen **two-Head Forge model** from the 97.49% host proxy comparison and its compact integer audio front end, on a physical **AVR128DA48 Curiosity Nano at 24 MHz**. The firmware was flashed and read-verified. It accepted both prepared inputs for a direct inference check and raw PCM fixtures for a check of the preprocessing-plus-inference path. In the paced test, an on-board timer released USB-fed samples to the pipeline at a nominal **16 kHz**. No microphone was connected.

| Board check | Measured result |
| --- | --- |
| Prepared-input parity | **7/7** fixtures matched the reference. |
| Raw-waveform parity | **5/5** synthetic PCM fixtures matched Windows. |
| Timer-paced raw PCM | **Three 3-second trials**, each **48,000/48,000 samples**, **zero drops** with the final buffer. The corresponding decisions matched Windows. |
| End-to-end turnaround | About **3.19–3.20 s per trial**, including the 3 s paced input, queue drain, processing and host/serial overhead. |
| After-capture work | About **2.58 ms** to finish feature preparation and **1.09 ms** for Forge inference in the final paced test. These do not include sample intake or incremental processing during capture. |
| Linked firmware footprint | **28,690 B flash** and **13,197 B static SRAM**, including the **10,240 B** receive ring and test support. **3,187 B** of SRAM remained before stack and any other application code. Peak stack was not measured. |

**What we had to fix:** The first implementation took about **4.0 s** of measured processing for three seconds of samples. Equivalent integer operations reduced the measured feed compute to **1.76–2.12 s** across five synthetic fixtures without changing their outputs. Average compute still was not enough to size the buffer: the **2,048-sample** ring overflowed, and the **4,096-sample** ring still dropped **16 samples per trial**. At **5,120 samples** there were no drops in the three paced trials; peak occupancy was **4,629 samples**. We rechecked the flashed image and repeated the replay rather than assuming the faster code kept the same decisions.

**What this proves:** The compact front end and frozen Forge inference ran together on real 8-bit hardware. The **97.49%** score came from host proxy evaluation; the board checks establish replay parity and the measured resources above, not on-chip fault-detection accuracy. We did not measure live microphone acquisition, gapless multi-window capture, peak stack, or the original fixed rule on the same Nano. The separate [water-pipe screening](water-pipe-acoustic-leak-screening.md) was desktop-only.

**What to reuse:** Measure the cost of getting samples into the model, not just the inference call. Compare compact inputs with both a simple rule and Forge. Try a second look only if it brings genuinely different evidence, and measure its cost and error trade-off before shipping.

[Benchmark-first workflow](if-you-cant-beat-em-join-em.md) · [Benchmark index](README.md)
