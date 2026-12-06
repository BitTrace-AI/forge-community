# Fan audio: benchmark-informed classification on an 8-bit MCU

This BitTrace experiment asked whether we could keep the useful measurements from an acoustic baseline while making the signal path small enough to try on an 8-bit AVR128DA48 Curiosity Nano. It used a **synthetic proxy task**, developed with fan audio from the [DCASE 2026 Task 2 development dataset](https://zenodo.org/records/19336329). The organizers' evaluation cases were not scored. These are not DCASE challenge results or measured fault-detection rates.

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

The replay firmware used **28,690 bytes of flash** and **13,197 bytes of static SRAM** including a **10,240-byte capture ring**; stack was not measured. After capture, final feature preparation took about **2.58 ms** and Forge inference **1.09 ms**. Those figures do not include acquisition and do not establish sustained back-to-back capture. The original fixed rule was not measured on the same board, so relative chip fit is unproven.

**What to reuse:** Measure the cost of getting samples into the model, not just the inference call. Compare compact inputs with both a simple rule and Forge. Try a second look only if it brings genuinely different evidence, and measure its cost and error trade-off before shipping.

[Benchmark-first workflow](if-you-cant-beat-em-join-em.md) · [Benchmark index](README.md)
