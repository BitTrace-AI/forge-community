# BitTrace Forge benchmarks for constrained embedded inference

These summaries collect public experiments on 8-bit microcontrollers, FPGA logic, and recorded industrial telemetry. Each page identifies where inference ran, what was measured, and what the result does not establish. The original reports are linked for provenance.

**Hardware verification** applies to the named build and inputs. Physical replay means the model ran on a board with saved inputs. It does not mean the full accuracy benchmark or live acquisition ran on that board. A simulator or emulator is a separate check. If hardware is prepared but has not run the test, report it as **hardware ready; replay pending**, not as verified.

| Engineering problem | Evidence | Hardware verification | Main limitation |
| --- | --- | --- | --- |
| [A five-activity classifier on Movesense Flash](movesense-multiclass.md) | Classifier and confirmation logic fit in 40,912 bytes. Retrieved a timeline and first-event clip after a disconnected run. | Physical Movesense Flash and iPhone | One wearer. [Build guide](../docs/MULTICLASS_SENSOR_GUIDE.md) distinguishes the custom implementation from the public example. |
| [Gymnasium LunarLander-v3: benchmark-guided integer policy](gymnasium-lunarlander-v3.md) | Forge averaged 264.46 over 1,024 paired held-out resets; stock Farama 238.23; selected DQN 243.70. | 8-bit emulation; no physical board | No clear gain over matched tuned rules (265.07). Simulator only; independent rerun pending. |
| [Flying Lunar Lander with three Forge models](../examples/lunar-lander/MODEL_CARD.md) | Desktop pilots landed 511/512 (Forge) and 443/512 (original Rule) on paired layouts. A physical AVR matched all three outputs on 828 ticks in one separate flight. | Physical AVR replay | The desktop result includes hand-designed guidance and stronger demonstrations. [Training loop and failed attempts](../examples/lunar-lander/BUILD_GUIDE.md) |
| [Classifying handwritten digits on an 8-bit AVR Nano](mnist-digit-recognition-avr-nano.md) | 95.53% on 10,000 official test images on desktop; 128/128 selected images matched the desktop on the AVR128DA48 Nano. | Physical AVR128DA48 Nano replay | Experimental Forge configuration; not a full on-chip accuracy test. |
| [Classifying recorded fall motion on an 8-bit MCU and FPGA](sisfall-motion-classifier-mcu-fpga.md) | Physical bench replay; MCU replay firmware used 6,666 bytes of flash and 1,644 bytes of static SRAM. | Physical 8-bit MCU and FPGA replay | Prepared windows look ahead; replay parity is not live fall detection. |
| [Using pressure recovery for earlier compressor advisories](metropt-compressor-pressure-recovery.md) | Host replay warned 30 minutes before the recorded switch on one examined incident; the scorer missed a separate downstream leak. | Host replay; no physical run documented | Retrospective development evidence, not independent validation or a chip benchmark. |
| [Detecting walking from ankle accelerometer recordings](mobig-walking-detection-movesense-simulator.md) | 94.34% on 11,029 windows from 16 held-out people; 8/8 Movesense PC simulator parity. | Movesense PC simulator; no physical run documented | No physical-device execution; the threshold had slightly higher balanced accuracy. |
| [Matching a fan-audio benchmark with compact 8-bit inference](fan-audio-compact-inference.md) | 97.49% host proxy balanced accuracy for the flashed candidate; [physical Nano replay](fan-audio-compact-inference.md#physical-board-replay) matched Windows, with 3 × 48,000 paced samples and zero drops. | Physical AVR128DA48 Nano replay | Synthetic proxy, no official evaluation or live microphone; reference not measured on the board. |
| [Screening water-pipe leaks from acoustic recordings](water-pipe-acoustic-leak-screening.md) | Simple energy won two transfer splits; Forge caught 6/6 leak groups with 0/3 false alerts in a small third screen. | Host evaluation; board fit not verified | Logger groups are not verified independent sites; gain sensitivity and board fit remain open. |

| [BitSpectrum 016: six spoken commands](bitspectrum-016.md) | The physical Nano matched Windows on 152/152 prepared inputs, including the same false accepts. | Physical AVR128DA48 Nano replay | Windows prepared the spectra; this was not live microphone processing on the Nano or a speech accuracy test. |
| [Drone Tag: six models in an arcade simulator](../examples/drone-tag/MODEL_CARD.md) | The firmware kernel completed 192/192 held-out rounds on Windows. A separate physical Nano check matched selected route, camera, and pilot replies in the first 36 simulation ticks per map. | Short physical AVR128DA48 check | The complete-round count came from Windows, not from full Nano runs. |
| [Hydraulics: valve cycle monitoring](https://github.com/BitTrace-AI/forge-community/discussions/8) | The frozen build matched the host on 41 prepared synthetic inputs on each board. | Physical AVR128DA48 and Tang Nano 9K FPGA replay | Cycle alignment and live acquisition were not verified. |

## How to use these results

[If you can't beat 'em, join 'em](if-you-cant-beat-em-join-em.md): reuse what the benchmark measures, test a cheaper implementation, then give Forge more evidence and see what earns a place.

- **Dataset accuracy** measures predictions against labels for a stated split. Record which subjects, runs, or installations were held out and what informed model selection.
- **Replay parity** checks whether a frozen model agrees with its reference on the same inputs. Report unique inputs separately from repeats and stage checks.
- **Hardware fit** requires measuring the actual build. List preprocessing, buffers, stack, timing scope, and FPGA resource usage where available. A median is not a worst-case deadline guarantee.

Planning a build? Start with [Get started](../docs/GETTING_STARTED.md) and [instructions for coding agents](../AGENTS.md). See [all public build reports](https://github.com/BitTrace-AI/forge-community/discussions/categories/show-and-tell) for additional examples.

Contribute a result using the [Model Build Report guide](../docs/MODEL_BUILD_REPORTS.md). Share measured outcomes and cleared build-input fields, not model contents, layer descriptions, weights, private source, or raw data.
