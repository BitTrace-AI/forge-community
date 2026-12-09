# Build a multi-model Drone Tag pilot with Forge

[Windows game and firmware](https://github.com/BitTrace-AI/forge-community/releases/tag/drone-tag) | [Model card](MODEL_CARD.md) | [Detailed training methods](TRAINING_METHODS.md)

Build an arcade race in which a small processor chooses game actions. The useful experiment is to train a separate model for each compact decision, then measure what happens when the decisions run together. Start with one gate and a complete rules-driven round. Expand to more geometry and more models after the reference loop works.

## 1. Try the shipped demo

Download and extract the whole Windows ZIP. Double-click **BitTrace-Drone-Tag.exe**. Choose a manual game or a Watch pilot from **Mode** or **Tab** during a round. Select with the mouse or **1-6**. **Restart** starts the same layout at base. **D** toggles the four-map demo in Watch mode.

For the AVR version, copy the bundled HEX to the AVR128DA48 Curiosity Nano's **CURIOSITY** drive. After programming, double-click **Check-Forge-AVR.cmd**. This reads the firmware identity, tests the lineup decision, and compares short route, camera, and pilot sequences with the Windows reference. It saves the output to **AVR-check.txt**. Use **Watch-Forge-AVR.cmd** to start the AVR demo, or choose **Forge (AVR)** inside the game. The desktop modes work offline without a board or a Forge installation. The Forge executable is needed when building your own models.

## 2. Build an independent arcade reference

This is a specification and synthetic training exercise for an independent implementation. The downloadable executable and firmware run the exact released game. An independently built game can differ in its assets, numerical trajectories, and fitted graph bytes while preserving the experiment.

1. **World and referee.** Make a small 3-D arcade board in dimensionless game units. Add a launch pad, one gate, and then a three-gate sequence. Move each gate on a repeatable figure eight around its anchor. A finish requires crossing the actual opening in the correct order and returning to base. Start with a 300-unit charge budget and record the terminal phase, elapsed ticks, gate count, charge, and landing result. Keep course progression and scoring in the simulator.
2. **Clock and controls.** Step the simulator at 120 Hz and collect the arcade controller's decision at 10 Hz. Apply its last accepted decision for the next 12 simulation ticks. Implement forward/back, slide, climb/descent, and turn as virtual keys. Keep one decision cadence for the programmed and learned pilots.
3. **Board candidates.** Generate four game checkpoint alternatives for the next leg and four discrete travel lanes. Reduce each corridor to three terrain marks such as tree, low roof, and high roof. Provide two distance bands per checkpoint so the navigator has comparable inputs. Build a programmed baseline that scans lanes and picks the best eligible checkpoint.
4. **Course phases.** Build checkpoint, approach, lineup, cross, and land states. An approach mark is on the near side of the aperture and a crossing mark is beyond it. Before scoring a gate, evaluate where the simulated player crossed the moving gate plane and whether that point was inside the shape. Preserve a retry state for crossing without clearing. Use the same gate referee in human, rule, and Forge modes.
5. **Synthetic camera.** Render a forward-facing 96 x 64 four-ink picture. Use a distinct ink for the raised shape rim so the feature extractor can find it. Generate labels from the rendered game geometry and visibility criteria. Sweep positions, view angles, rotations, partial clips, blocked views, and empty frames. Give the shape model pixels or pixel measurements and keep the reference shape ID out of model input.
6. **Record training cases.** Run the baseline and log input, output, layout, gate order, and phase. Group partitions by scenario before tuning. Add independent finite-alphabet and boundary probes separately. Freeze selected artifacts before running the final courses.

For a first toy level, a static halo on a clear board is enough to test the host. Put a screenshot and the six model calls behind a log switch. Then introduce roof marks, moving gates, occlusion, and randomly selected gate orders one change at a time. A geometry bug or missed return condition can otherwise look like a training failure.

## 3. Train the six decisions

Start on the [Forge Windows CPU package](../../docs/DOWNLOADS.md). Point your script at the exact downloaded **forge.exe**, record its checksum, and read its embedded schema. The shipped demonstration used Forge 1.0.1 Windows CPU Native. The following commands identify the supported request and export contracts.

    & $forge capabilities
    & $forge agent-workflow
    & $forge agent-schema
    & $forge workflow-schema
    & $forge export-schema

Begin with the standalone [lineup example](train-lineup-example.py). It generates its own synthetic alignment states and exercises a native Forge fit and C export. The [training methods](TRAINING_METHODS.md) describe how to extend the workflow to navigator, clearance, keyboard controls, and camera. Use a fresh work directory per candidate. Validate schema and request size before long runs. Pin seeds and preserve the model, exact feature order, thresholds, and native output probes.

- **Navigator and clearance.** Train the navigator on pairwise ballots and clearance on a separate Boolean decision. Pair each proposed route with every valid lane and check the joint result before using it in a race. Keep a tie order so equal-cost choices are reproducible.
- **Horizontal and lift.** Learn the decisions from requested and current speed bands. Reflect both values to score the opposite key with the same graph. Use neutral when the two directions tie. Read back the neutral and sign cases on the evaluator that will execute them.
- **Camera.** Start with a fixed template baseline using the same inputs. Train a candidate score for each of four classes and decide with a winner and rejection margin. Report the confusion matrix as well as accuracy. Keep the camera label separate from the geometry-based gate referee.
- **Lineup.** Observe the three absolute offsets from the arcade lineup mark. Bucket in quarter-units and cap at seven. Fit the axis scales on training examples and use a separate development split to select the representation. Use the maximum of the three scaled bands as the compact Forge feature. The working game model uses scales 2, 6, and 3. Classify all 512 input combinations after freezing. The reference label accepts x bands 0-5, y bands 0-1, and z bands 0-3. The smaller acceptance region traded some approach time for rejection of early crossings.

## 4. Wire the same kernel twice

Link the generated C exports into a small native kernel. Compile that kernel once for the Windows test harness and once for the AVR128DA48. Keep authored workflow fields and module output semantics separate from generated artifact files. Each contender needs its own immutable input packing and score expectations.

The game's serial interface exchanges game data, with no vehicle actuator interface. Use application-defined message kinds for identity, board ballot, camera scan, and pilot decision. Include protocol version, request sequence, payload length, and checksum. The released build uses USB serial at 230400 baud and asserts DTR during startup on the Curiosity Nano.

    Windows arcade tick
      measure the candidate board cells and the seven preset stage marks
      render and pack the four-ink picture
      send board ballot if a new route is needed
      send the game picture and receive the class and scenery-hold flag
      send the arcade observations and last accepted course-phase token
      receive the key choices and next course-phase token
      commit the reply and advance the fixed-step simulator

    AVR reply
      validate the frame and the game input fields
      run the relevant Forge graphs
      combine their results with game phase, turn, and hold rules
      return the primitive virtual keys and token

The camera frame is 6,144 two-bit pixels. Pack four pixels per byte for 1,536 bytes. The game may send runs of identical packed bytes when that shortens a frame. Use a bounded decode buffer and preserve exact pixel order. On the Nano, find the rim ink, compute the 5 x 5 measurements and the flags, then evaluate the class candidates. The independent scenery rule checks certain pixels for a blocking ink color. Add identity and protocol tests before loading the larger models.

Apply requests transactionally. Reject wrong identity, malformed lengths, mismatched sequence, and invalid replies. A USB interruption pauses the arcade clock at the pending decision, so reconnection can retry with the same observations. An interrupted request cannot consume charge or silently advance a gate.

## 5. Verify in three stages

1. **Native reference and full rounds.** Compare every finite input where feasible, use independent probes for pictures, and report the frozen result against the programmed baseline. Exercise fresh layouts in every gate order. Test each terminal result, along with failures and missing replies. Freeze before opening this batch.
2. **Instruction simulation and compiled footprint.** Replay representative board, picture, phase, and key requests through the AVR instructions. Compare replies to the native kernel. Use the linker and image tools to record abstract memory use and stack separately. Record clock, request type, and what timing excludes.
3. **Physical board.** First confirm the firmware identity and short parity, exercising both decisions at lineup. Capture the number of actual matching replies and ticks. Run complete rounds on hardware before claiming that result on hardware. The shipped ZIP exposes the full comparison as **BitTrace-Drone-Tag.exe --verify-avr --port COM3**. If your Nano is on a different port, use that port.

The release notes and linked [model card](MODEL_CARD.md) distinguish which checks ran in each environment. A restart from the middle of a race and an unplug during a pending decision are two small regression tests with outsized value.

If adapting the pattern to a small FPGA, start with one exported decision and prove bit-for-bit replay before fitting more. Use the [published FPGA benchmark](../../benchmarks/sisfall-motion-classifier-mcu-fpga.md) for an example of target-specific evidence. This arcade build demonstrates the pipeline on the AVR128DA48.
