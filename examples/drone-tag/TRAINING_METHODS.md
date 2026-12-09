# How six Forge models learned Drone Tag

At a gate, the arcade pilot has two different questions. Which glyph is on the screen? Has the simulated player reached its lineup point? The glyph reader answers from four-color game pixels. A separate model answers the lineup question from three game-state measurements. A correct answer to either question can be checked independently, and the game referee can still record a missed gate or a crash.

The six-model arcade build also learns how to choose a board junction, decide whether a height lane is open, and press the horizontal and vertical game keys. Windows runs the Rust simulation, renders the picture and scores crossings and landings. The optional USB arcade processor evaluates the six frozen graphs and runs programmed rules for phase changes, turning, scenery checks and retries. The card minigame has its own shape and timing graphs, outside this count.

## What each model learns

| Model | Input at inference | Supervision and game output |
| --- | --- | --- |
| Junction preference | Two candidate junctions for the same leg. Each has an outward and an inward deviation band from 0 to 3. | A fixed board rule favors the candidate with the smaller sum. Forge scores both orders of the pair. The higher score wins, and an equal score keeps the incumbent. |
| Obstacle and lane | Three presence bits for tree, low roof and tall roof on the two board segments, plus one of four lane tokens. More than one prop may be present. | A separate fixture-height calculation labels the lane open or blocked. The native TARGET decision accepts the lane. |
| Horizontal keys | Requested and current speed bands, each an integer from -4 to 4 on one game axis. The same graph runs for forward/reverse and left/right. | The fixed keyboard teacher presses the positive key when the requested band is larger, the opposite key when it is smaller, and coasts on equality. Learned signed scores select a key or coast. |
| Vertical keys | The same two signed bands for the game's climb axis, with its own scaling and graph. | The teacher labels climb, descent or coast. The two virtual keys use the same score reduction as horizontal movement. |
| Glyph reader | A 96 x 64 arcade raster yields 25 ink measurements on a normalized 5 x 5 grid and three quality flags. | A fixture labels halo, square, triangle, or blank/unreadable. One binary graph scores four class hypotheses, and tied top scores yield unsure. The result appears in the display and picture scoring. |
| Gate lineup | Three unsigned offset bands from 0 to 7, measured at a scripted lineup point. | The teacher labels a state ready or still lining up. A small native graph returns the ready decision. |

### Junctions and lane clearance

For each of four printed junctions, the board measures the lengths of the two segments of the proposed trip. Each input band is the absolute difference between one segment's length and half the direct trip length, divided by nine game units, rounded down and capped at three. Candidate coordinates, actual costs and the teacher's preferred junction stay outside the graph. Training includes both orders of each pair. The selected four-head representation gives each of the four bands its own numeric head.

The lane tokens correspond to 11, 18, 34 and 45 game units. Separate game bookkeeping records the maximum fixture requirement along the two segments. An empty tile requires zero, a tree requires 17 and a roof requires its authored height plus eight. The input carries only scenery glyphs and the proposed lane token. The selected representation routes the three observed glyph bits into the active lane's input field. The obstacle sweep penalized a false-open rate four times as heavily as a false-blocked rate.

Training layouts 50000-50031 and development layouts 51000-51031 supplied all four maps and six gate orders. Each split produced 36,864 ordered junction comparisons and 49,152 lane examples. Each model used 384 fitting rows and 192 development rows inside the native workflow. Candidate selection subsequently used the complete development split. The sweep compared eight junction candidates and six obstacle candidates. Both winners used native search seed 202.

The navigator got all 32,576 strict development comparisons right. It expressed a preference on 752 of 4,288 equal-cost comparisons. Exhausting the small input alphabet found two errors among the 212 possible unequal-cost comparisons, and directional votes on 24 of 44 equal-cost pairs. The obstacle model identified all 32,400 open and 16,752 blocked development rows correctly. Its 32 possible glyph/lane combinations all matched the fixture rule.

On the associated 52000-52007 holdout, the board pilot finished 192/192 rounds. Choosing the first eligible junction also finished 192/192. The learned navigator changed the chosen junction on 466 of 768 legs and took 1.02 seconds longer per run on average than that simple alternative. Removing the obstacle model preserved all 48 Open Field finishes and caused crashes on all 144 runs across the other three maps. The fixed board rules with the same frozen keyboard models also finished 192/192.

### Game keys

The teacher played the original ring course. The recorder kept the first appearance of each (requested band, current band) pair for each axis in each flight. This prevented long stretches of identical key states from dominating training. A positive example teaches a press in one direction. Sign-reflecting the observation supplies examples for the opposite direction. Neither model receives the teacher's key as an input.

The selected models each have one head for the requested band and one for the current band. Write `s(w,c)` for the native score at requested band `w` and current band `c`. The positive key gets `s(w,c) + s(-c,-w)`. The negative key gets `s(-w,-c) + s(c,w)`. The larger sum chooses its key and a tie releases both. This reduction makes a constant graph coast. The game samples key choices at 10 Hz and ordinarily advances simulation physics at 120 Hz.

The training and development sources used 32 distinct layout seeds each, 10000-10031 and 20000-20031. Six native candidates competed per model. The horizontal model selected search seed 101, using 301 fitting examples and 189 native development examples. The vertical model selected seed 202, using 239 and 159 respectively. On the complete signed development observations there were zero wrong horizontal keys in 15,858 cases and zero wrong vertical keys in 9,212. Each graph's exported score was checked on all 81 input pairs.

The pair finished 192/192 original holdout rounds on layouts 40000-40007, matching the rule teacher's final tick and charge on every paired run. Removing the horizontal graph produced 192 crashes. Removing the lift graph produced 192 battery expirations on the pad. That experiment used the original ring-course trajectories. A later course with moving gate props produces different training rows even when given those same seeds.

### Reading the printed glyph

The renderer reserves a palette color for outline ink. Each of the 25 grid measurements runs from 0 to 4. The three additional flags describe clipping, unsuitable size or aspect, and whether the outline encloses an area. The fixture independently labels an image using its chosen glyph, framing, size, range and visibility of the projected outline. The graph receives no intended symbol, station, gate identity or expected answer.

Five representation families were tried. The selected one derives integer ink moments, radial spread, sorted row and column totals, rotational asymmetry, total ink and the quality flags. It arranges these measurements in channels for four hypotheses, preserving the sign for the queried class and reflecting it for other channels. One graph scores all four. A unique top score must beat the runner-up by at least one score unit. The score has no probability calibration.

Training layouts 60000-60031 and development layouts 61000-61031 each supplied 9,216 labeled images. Training balanced the four labels while preserving common poses within each class. The chosen graph used 1,024 binary class-query fitting rows and 320 native development rows. Sixteen candidates covered representation, sampling and native search seed. Selection maximized mean recall across the four labels. The winner used seed 202 and gave 7,803 correct answers in 9,216 development pictures. Ninety-six development images queried for all four classes supplied 384 native parity checks.

| Fresh picture label, layouts 62000-62007 | Images | Correct with Forge | Correct with fixed templates |
| --- | ---: | ---: | ---: |
| Halo | 382 | 116 | 337 |
| Square | 401 | 352 | 369 |
| Triangle | 362 | 355 | 362 |
| Blank or unreadable | 1,159 | 1,118 | 1,158 |
| **Total** | **2,304** | **1,941 (84.24%)** | **2,226 (96.61%)** |

Halo was the hardest class. On 168 halo pictures Forge answered square. A reader that always said blank would get 1,159 pictures right, which illustrates why overall accuracy alone is a weak selection metric here. On the historical scheduled picture tour, all three readers returned home on every flight. Forge earned all three pictures on 6/192 tours, fixed templates on 34/192 and the reader switched off on 0/192.

### Deciding when a gate is lined up

For each axis the simulator takes the absolute offset from the scripted lineup point and computes `min(7, floor(4 x offset))`. The conservative teacher accepts x <= 5, y <= 1 and z <= 3. The trainer sampled 512 labeled poses using seeds 81000-81031, then 256 separate development poses using 82000-82015. The sampling included poses just beyond each face of the ready box. These are synthetic pose seeds. The complete-round holdout below uses independent game layout seeds.

The raw three-axis model accepted only 31 of 128 positive development poses at its zero-false-positive operating point. A small metric learned on the training split did better. The trainer searched integer weights 1 through 8 for each axis and maximized the separation between the nearest opposite-class distance shells, normalized by the sum of the weights. It chose (2, 6, 3). The single native numeric head takes the maximum of the three weighted offsets and the binary graph learns the decision on that scalar.

Both search seeds on this representation matched all 256 development labels. Seed 101 produced the smaller C export. Exhaustive testing accepted all 48 ready inputs and rejected all 464 others. This accuracy applies to the quantized teacher. Its accepted region occupies 69.93% of the original continuous game tolerance box by volume. A pose near a fractional boundary can therefore keep lining up for longer.

## Complete rounds with the six-model kernel

The Windows build of the arcade processor's decision kernel played eight held-out layouts, 73000-73007, in all six gate orders on each map. The normal simulator referee required the three crossings in order and a landing at base. Starting charge was 300. The earlier ablations above used their original course revisions.

| Map | Completed / attempted | Mean charge left on completion |
| --- | ---: | ---: |
| Open Field | 48/48 | 193.92 |
| Pond Park | 48/48 | 140.86 |
| East Streets | 48/48 | 122.80 |
| Woodland District | 48/48 | 77.66 |

A separate AVR instruction-simulator check agreed with the native kernel on 44/44 recorded replies. That test measures implementation agreement on the same game requests. The 192 complete rounds were run with the native kernel.

## Using the native Windows workflow

Forge 1.0.1 on Windows x64 accepts compact canonical JSON on standard input. The experiment used the CPU_NATIVE backend. A numeric input is an ordered list of signed 64-bit little-endian integers for each head. The head learns rank-based thermometer thresholds from training data and expands one view to a 64-bit evidence word. Foundry Column, LESO and the terminal ESO stages transform and combine those words. The terminal output includes a signed score and a binary decision. Route ranking and glyph prediction need multiple queries of that same frozen graph.

The installed trainer publishes its own workflow and export schemas. From the Windows distribution directory, inspect `.\forge.exe workflow-schema` and `.\forge.exe export-schema`. The former names the nested head, column and terminal contracts. Set the workflow request schema to `bittrace.forge.workflow_request.v1`. Use a new protected workspace on local NTFS, explicit search/resource limits, and separate, hash-pinned training and development files per head. The data-batch schema is `bittrace.forge.head_source_batch.v1`. Each row carries an origin ID, row ID, eligibility, encoded input and its TARGET or REFERENCE role. The model input consists of the encoded values. Source identity and supervision stay outside it.

These are the native calls, using the byte-preserving PowerShell helper included with the Windows distribution. The caller supplies the complete request files, serialized as compact sorted JSON with no byte-order mark. Paths below are illustrative file names.

```powershell
.\tools\Invoke-Forge.ps1 -Command workflow-validate -Request workflow.json -Response validated.json
.\tools\Invoke-Forge.ps1 -Command workflow-size -Request workflow.json -Response sized.json
.\tools\Invoke-Forge.ps1 -Command workflow-run -Request workflow.json -Response trained.json
.\tools\Invoke-Forge.ps1 -Command export-model -Request frozen-export.json -Response exported.json
```

A successful fit returns pinned head models and a terminal model. The export request (`bittrace.forge.graph_export_request.v1`) includes those frozen objects, resources, an output directory and ordered parity queries. Check that export reports zero fits. Retain the trainer version and executable hash, fitting and development data hashes, candidate-selection rule, head and terminal hashes, generated C/header hashes and reference scores. The archived objects are the durable identity of the model.

The generated C parity program compares the compiled result with the original native evaluation, including intermediate evidence, terminal distances, signed score and final decision. The game's wrapper also needs a separate test for feature order, signs, class routing, tie handling and final action. In the lineup experiment a fresh run with the same seed recovered all 512 class decisions but changed 506 signed scores. Restoring the archived graph recovered the original bytes and every original score.

## Run a new lineup experiment

The companion `train-lineup-example.py` is a stand-alone teaching example. Three cardboard tiles sit beside printed outlines on a grid. Each tile has an offset from zero through five squares. The teacher calls a board ready when all three tiles are within two squares of their outline. The model receives the greatest of the three offsets as a ruler reading. Its input retains six possible numeric values, and the readiness threshold is learned from examples.

Start an x64 Visual Studio developer shell with Python 3 and the separately installed Windows CPU version of Forge 1.0.1. Set `FORGE_EXE` to the executable. Choose a new local NTFS directory for the run. From the folder containing the example, run the command below.

```powershell
python .\train-lineup-example.py --forge "$env:FORGE_EXE" --work ".\tile-lineup-run" --check-c
```

For tile offsets (0, 2, 1), the ruler reads 2. The eight little-endian input bytes are `0200000000000000` and the separate training role is TARGET. At (1, 2, 4) the bytes are `0400000000000000` and the role is REFERENCE. During export each probe contains the bytes alone.

The script generates its own data and complete workflow request. It fetches the numeric head, resource and search contracts from the installed executable. It runs validation, budget sizing and fitting, freezes the returned model objects, generates independent evaluation queries, then exports and tests the C graph. The optional `--check-c` step requires the x64 compiler on the shell's path. Python and the native Forge executable suffice for the native fit and export.

| Stage | What the example actually does |
| --- | --- |
| Fit | Generates 128 tile arrangements from layout seeds 100-115. The sampler draws the distance band uniformly first, so the many arrangements on outer bands do not swamp the inner bands. |
| Development | Supplies 64 other arrangements, seeds 200-207, to the declared native workflow. |
| Freeze | Records the original head and terminal object in `frozen-model.json` before the fresh queries are generated. |
| Test | Generates 64 arrangements, seeds 300-307, and exhaustively enumerates all 216 possible offset triples. The six ruler readings recur across splits. |
| Compare | Rechecks the compiled C stages, scores and decisions against the independent native results for all 280 query rows. |

The verified Windows run classified 64/64 fresh arrangements and 216/216 possible triples correctly, with zero false-ready or missed-ready decisions. The export reported zero refits. All 280 generated C checks passed. The source file creates the data and training requests afresh. The generated files under the work directory record that run's hashes and native responses.
