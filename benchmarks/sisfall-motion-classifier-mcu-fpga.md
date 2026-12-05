# Fall-motion classification on an 8-bit MCU and FPGA: SisFall replay

Can a compact Forge model reproduce reference decisions from recorded wearable motion on small hardware? BitTrace replayed prepared SisFall windows on a physical 8-bit microcontroller and tested direct digital logic on a Tang Nano 9K FPGA. SisFall contains 200 Hz accelerometer and gyroscope recordings of staged falls and daily activities; this experiment did not use a live wearable.

## Results

| Test | Result | Scope |
| --- | --- | --- |
| Saved-model recorded benchmark | 92.27% fall recall; 0.70% of non-fall recordings flagged across a benchmark of 947 recordings | The recordings had been used during development. The false-positive rate is per recording, not per hour. |
| Physical 8-bit MCU | 1,894 classifications matched the host | Two passes through the same 947 prepared inputs, not 1,894 independent examples. |
| Complete MCU replay firmware | 6,666 bytes flash; 1,644 bytes static SRAM | Flash includes input processing and replay support. Static SRAM includes input storage but does not report peak stack. |
| MCU compute | 36.6 ms median once an input window was loaded | Excludes acquisition and input transfer. |
| Tang Nano 9K FPGA | 1,410/1,410 matching requests | Includes stage checks and 16 known windows replayed three times. This is not 1,410 independent classifications. LUT/BRAM/DSP counts and implemented timing are not given in the linked report. |

## Lesson for a wearable build

The replay picked windows around a peak found using the entire recording. A streaming device cannot look ahead that way. To evaluate a live-style pipeline, freeze a windowing rule that uses only past samples, replay continuous recordings from people excluded from development, and measure missed falls, false alarms per hour, and time to alarm. If a persistence rule is added, compare the same streams before and after to test the cost in delay and short-event misses.

Sources: [BitTrace public SisFall build report](https://github.com/BitTrace-AI/forge-community/discussions/7), posted by Bill Mathers on November 30, 2026, and [Old Chips, New Intelligence](https://medium.com/@bill.mathersholdings/old-chips-new-intelligence-5206938c3ae7) for MCU compute timing. These are historical build measurements, not live fall-detector validation. [Benchmark index](README.md).
