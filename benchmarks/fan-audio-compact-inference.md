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

We flashed and verified the frozen two-Head export and compact integer front end on a physical Nano. It matched the Windows reference on all seven prepared-input checks and all five raw synthetic PCM vectors. Three paced, three-second replays at 16 kHz processed all 48,000 samples per run with no drops, using a USB-fed fixture rather than a live microphone. Smaller capture buffers dropped samples before the final configuration passed.

Getting parity was not the same as keeping up with input. The initial firmware took about four seconds of processing for three seconds of samples. Equivalent integer operations reduced measured feed compute to at most about 2.12 seconds on the five waveform fixtures. Under paced input, the 2,048-sample ring overflowed and the 4,096-sample ring still dropped 16 samples per run. A 5,120-sample ring eliminated those drops in the isolated trials; peak occupancy was 4,629 samples. We verified the flash and checked outputs again rather than assuming the faster code preserved decisions.

The replay firmware used **28,690 bytes of flash** and **13,197 bytes of static SRAM** including a **10,240-byte capture ring**; stack was not measured. After capture, final feature preparation took about **2.58 ms** and Forge inference **1.09 ms**. Those figures do not include acquisition and do not establish sustained back-to-back capture. The original fixed rule was not measured on the same board, so relative chip fit is unproven.

**What to reuse:** Measure the cost of getting samples into the model, not just the inference call. Compare compact inputs with both a simple rule and Forge. Try a second look only if it brings genuinely different evidence, and measure its cost and error trade-off before shipping.

[Benchmark-first workflow](if-you-cant-beat-em-join-em.md) · [Benchmark index](README.md)
