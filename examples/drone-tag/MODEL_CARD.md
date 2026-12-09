# Drone Tag model card

[Play on Windows](https://github.com/BitTrace-AI/forge-community/releases/tag/drone-tag) | [Rebuild guide](BUILD_GUIDE.md) | [Training methods](TRAINING_METHODS.md)

Drone Tag is a gate-racing simulator with six frozen Forge models running live on one AVR128DA48 Curiosity Nano. The Nano chooses routes and altitude lanes, reads pictures, chooses when to cross a gate, and supplies the arcade keys. The Windows game renders the world, supplies simulator observations, applies the keys, and judges the run.

## Six models and their contracts

| Model | What it receives | What its result controls |
| --- | --- | --- |
| Board navigator | Two distance bands for each of two proposed checkpoints | A preference between candidates at an eligible lane |
| Obstacle clearance | Three scenery flags and a one-hot choice of four arcade height lanes | Whether the proposed corridor is open |
| Horizontal keys | Requested and current signed speed bands, run for forward/back and slide | Opposing keyboard actions or neutral |
| Vertical keys | Requested and current signed lift bands | Climb, descend, or neutral |
| Shape reader | 25 cells and three flags derived from a rendered 96 x 64 four-ink image | Halo, square, triangle, or unsure for the camera panel and picture tour |
| Gate lineup | Three quantized offsets from the game's lineup mark, reduced to a learned scaled-distance feature | Whether the gate phase may advance from lineup to crossing |

The host knows where the game's moving gates are. It uses those coordinates to report observations for the arcade alternatives. The camera provides a shape label and a separate fixed pixel check for scenery ahead. The Nano's programmed phase logic uses the lineup model alongside route and key decisions. It selects the next waypoint, computes turn inputs, retries a missed crossing, and brings the player back to the pad. The game integrates simulated motion and scores the aperture crossing and return.

## How the models were built

Forge 1.0.1 Windows x64 CPU Native performed training and graph export on a CPU, with no GPU needed. The data came from synthetic game layouts, game traces, rendered images, and independently generated alignment cases. Scripted teachers and fixed comparators provided measurable starting points. The six tasks were fitted and evaluated separately before the selected exports were frozen and combined. The public training guide gives the actual input encodings, label rules, selection tests, failed representations, and a runnable synthetic Forge example.

The handoffs between models are deliberately small. A learned score can propose an action or compare two candidates. The surrounding program handles ties, neutral actions, abstentions, invalid observations, course phases, and retries. Keep that program in the reference tests alongside the graphs.

## What the evidence shows

| Check | Result | Execution |
| --- | --- | --- |
| Complete Gate Run | 192/192 after three gates in order and a landing at base | Production firmware kernel compiled on Windows |
| Instruction-level comparison | 44/44 sampled replies matched | AVR instruction simulator compared with the Windows kernel |
| Physical Nano comparison | 36 simulation ticks per map. On each map, one route reply, two camera replies, and three pilot replies matched | USB-connected AVR128DA48, short check |
| Firmware footprint | 68,734 flash bytes and 3,841 static SRAM bytes, plus runtime stack | AVR GCC 16.1.0 linked image |

The complete-round set used eight untouched layouts on each of four maps, with all six gate orders. Layout seeds were 73000-73007. Charge starts at 300.

| Map | Complete rounds | Mean charge left |
| --- | ---: | ---: |
| Open Field | 48/48 | 193.92 |
| Pond Park | 48/48 | 140.86 |
| East Streets | 48/48 | 122.80 |
| Woodland District | 48/48 | 77.66 |

The physical check also exercises ready and unready lineup inputs before the map runs. Its logged map sequences end during the search phase. The instruction simulation samples were five board ballots, 15 camera scans, and 24 complete pilot decisions. At 24 MHz the sampled camera scans took 46.36-69.11 ms and the pilot decisions took 14.92-16.19 ms in the instruction simulator. Serial transport time is outside those figures.

## What failed and what changed

| Trial or observation | Change and result |
| --- | --- |
| A fixed board and key baseline also finished all 192 rounds on the final batch | Kept it as a reference. The demo shows that several learned decisions can compose on a small target. |
| The desktop pilot without obstacle screening finished 53/192 of the same layouts | Kept clearance evaluation separate from checkpoint preference. The comparison is a desktop ablation. |
| The glyph model confused halo with square on 168 of 382 halo fixtures in an earlier image benchmark | Preserved an unsure class and a fixed template comparison. Forge scored 1,941/2,304; templates scored 2,226/2,304. Gate Run uses the simulator's gate geometry for its approach. |
| Three early lineup representations accepted 31, 28, and zero of 128 ready cases on development data, with zero false accepts | Fitted the scales for a maximum-of-axis distance feature, then had Forge learn the boundary. The selected graph matched 256/256 development labels and all 512 legal band triples. |
| A fresh lineup refit preserved all 512 class decisions while changing 506 signed scores | Stored the exact frozen training state, graph, preprocessing, and probes. Re-exporting from the archive reproduced the C and signed results. Classification agreement and binary reproducibility are two different checks. |
| Windows opened the Nano's COM port but the first build could not exchange frames | Asserted DTR and retried the startup handshake. The short physical check then passed. |

The eight layouts per map vary the simulated course. Exhaustive tests over the small input alphabets show how each export behaves on its defined inputs. They answer a different question from held-out course performance. See the [training methods](TRAINING_METHODS.md) for the per-model split and parity details.

Drone Tag is an arcade demonstration of what fits on an 8-bit chip. It makes no claim about real-vehicle flight, energy savings, or which hardware a real project should use.
