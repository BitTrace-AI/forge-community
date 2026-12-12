# Build report: MNIST with Forge and an 8-bit Nano

**Research result, November 2026.** An integer image front end, a native Forge V1 digit classifier, and an experimental terminal ESO scored **9,553 of 10,000** on the official MNIST test set (**95.53% accuracy; 0.9551 macro F1**). The exact same frozen inference path ran from raw images on the AVR128DA48 Curiosity Nano. On the board, **128/128** preselected images matched the desktop in evidence bits, all ten scores and predicted digit. The board did not run all 10,000 images.

## Build and compare

1. **Freeze the eye.** Normalize a 28×28 grayscale image and extract groups of integer features that describe local shape, strokes and connectivity. The eye provides features, not digit predictions. Version and freeze its preprocessing, feature order and integer ranges. Use the same eye for every comparison.
2. **Fit the Forge model.** Pin the Forge V1 build, inspect its n-class workflow schema, validate the request, and train on the MNIST training partition. This run used ten digit classes and 16 feature groups of 64 integers each. Keep the unmodified stock Forge terminal ESO as a control. Detailed training configuration and fitted model internals are not part of this report.
3. **Compare terminal readouts.** The research version kept the trained Forge graph and replaced only its final scoring. The experimental ESO read 192 selected evidence bits. It compared them with 128 representative patterns per digit, summed the three smallest bit distances within each digit, then chose the lowest-scoring digit. Fit and select using TRAIN-derived data only, and freeze both arms before opening the official test. This terminal readout was implemented in a private research export; it is not a stock V1 setting or BitLearn.
4. **Verify before deploying.** Lock input hashes, compare on the same images, and report counts, macro F1 and the confusion matrix. For an embedded port, compare all intermediate evidence bits and ten scores, not just labels. Check flash, static RAM, stack headroom and table address ranges. Use a dedicated test board or get approval and verify backups before flashing.

## What was measured

| Check | Result |
| --- | --- |
| Stock Forge terminal, same eye and graph | 8,638 / 10,000 (86.38%); macro F1 0.8626 |
| Experimental terminal, desktop full official set | 9,553 / 10,000 (95.53%); macro F1 0.9551 |
| Optimized C port, desktop | Identical to the prior port on all 10,000 evidence, score and digit records |
| AVR128DA48 at 24 MHz, 128 preselected test images | 128 / 128 exact; median 179.6 ms, p95 185.4 ms, compute only |
| Earlier Nano port, same sample | Median 437.1 ms compute; optimized version was 2.4× faster |
| Optimized Nano memory | 47,324 bytes flash; 14,680 bytes static SRAM, leaving 1,704 bytes before stack |

The speedup came from doing less eye work and compiling for speed while preserving the model output. Timing starts after USB transfer and frame CRC. No measured stack watermark or full hardware accuracy run is claimed. The official test was used previously for other architectures in the broader project, but not to fit or choose this frozen ESO.

## Agent handoff

For an independent repeat, record the Forge version and package hash, dataset identities, train/validation/test boundaries, and model/export hashes. Run the fixed-eye, stock-ESO control first. Change one stage at a time when isolating causes. For any new Forge training on real images, run broad randomized hyperparameter sweeps over supported settings with multiple native search seeds and deep complete native evolution at declared population, generation and total run/compute budgets; follow the [mandatory search gate](../../GETTING_STARTED.md#first-real-data-build-checklist). Report blocked or partial searches explicitly. For a new eye or readout, choose on validation and report held-out results separately. For a frozen port, do not retrain; treat any differing evidence bit or score as a failed parity check even when the digit agrees.

A pinned internal reproduction package lets authorized agents rebuild frozen inference and check all 10,000 records plus the 128-board-vector protocol. Ask a maintainer for access. The package replays the frozen artifact; it does not automatically recreate the historical training run. No private model tables, source, firmware binaries or data are attached to this report. Forge V1 and its downloads were not changed.
