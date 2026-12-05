# Handwritten digit recognition on an 8-bit AVR Nano with BitTrace Forge

Can a ten-class image classifier built with Forge make the same decisions on an 8-bit microcontroller as it does on a desktop? BitTrace tested a frozen integer image pipeline and native Forge classifier on MNIST grayscale images. The full official test ran on desktop; an AVR128DA48 Nano ran a smaller hardware replay.

## Results

| Test | Result | Scope |
| --- | --- | --- |
| Official MNIST desktop test | 9,553/10,000 correct (95.53%); macro F1 0.9551 | Native Forge V1 classifier with an experimental output stage. |
| Stock desktop comparison | 86.38% accuracy | Same image front end and classifier; standard output stage. |
| Physical 8-bit AVR128DA48 Nano | 128/128 preselected images matched the desktop | Exact agreement in checked intermediate outputs, ten class scores, and final digit. The board did not run all 10,000 images. |
| Board timing | 180 ms median compute | Not end-to-end camera latency or a worst-case bound. |
| Board memory | Not reported in the public discussion | Flash, static SRAM, and peak stack are not established by this result. |

## Lesson for an embedded vision build

For a ten-class port, compare all class scores on the same frozen input vectors, not only the winning label. Choose settings on training-derived validation, freeze before the official test, and measure image handling and inference separately on the target. The 95.53% result is not a stock-release guarantee or evidence from a live camera.

Source: [BitTrace public MNIST build report and repeat checklist](https://github.com/BitTrace-AI/forge-community/discussions/15), posted by Bill Mathers on November 30, 2026. Exact final settings are not reproduced here. [Benchmark index](README.md).
