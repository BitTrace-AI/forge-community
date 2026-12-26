# Build a Forge pilot for a Lunar Lander arcade game

In the first experiment, every one of 64 candidate pilots crashed on all 64 validation flights. They could often predict the teacher’s next button press when shown the teacher’s flight. Once a pilot made its own mistake, it had to recover from a state the teacher had rarely visited. This guide shows how to train three button models, put their decisions back into a simulator, and use those failures to choose the next experiment.

Start with the published Windows game as your test rig. It can generate fresh labeled demonstrations and fly new candidates headlessly. Then use the same procedure with your own arcade physics. Training and the exercises below use the native Windows x64 **CPU** build of Forge. We used no GPU. You can complete the training and desktop flight checks without a board. [Released policy model card](MODEL_CARD.md) · [Physical board build report](https://github.com/BitTrace-AI/forge-community/discussions/18)

## Run it from public downloads

Use a Windows x64 machine, PowerShell and a writable local NTFS folder. Download this community repository and open PowerShell in its root. In a sibling folder called `lander-lab`, extract the complete game ZIP into `game` and the Forge CPU ZIP into `forge`. Keep Forge’s bundled terms and notices with its executable. The paths below assume `game/BitTrace Lunar Lander.exe` and `forge/forge.exe` sit directly in those folders.

| Input | Verified SHA-256 |
| --- | --- |
| [Original December 8 game ZIP (pinned for this worked guide)](https://github.com/BitTrace-AI/forge-community/releases/download/lunar-lander/BitTrace-Lunar-Lander-Windows-x64-original.zip) | `586370152c0ee0f5b549bde2a80473660ed36fa6220d28e9f9e375159dde2d97` |
| [Forge-cpu-Windows-x86_64-v1.0.1-windows.zip](https://github.com/BitTrace-AI/forge-community/releases/download/v1.0.1-windows/Forge-cpu-Windows-x86_64-v1.0.1-windows.zip) | `bc1b31dd757f22aef1fc8dc5325373c0bfa5906b8faf9f155eea41b2d48e03bd` |
| [Pinned public starter workflow](https://github.com/BitTrace-AI/forge-community/blob/a214554af899b3a53aa9777866ade26199712725/examples/windows-cpu-starter/sample/workflow.json) | `32481142bdaf61665d8376e282338c35919e876638b0f1a660712efeac4ccc2d` for the downloaded CRLF file. The script also accepts an LF checkout. |

**Want to play rather than reproduce the original exercise?** The [current December 26 embedded-PC Windows build](https://github.com/BitTrace-AI/forge-community/releases/download/lunar-lander/BitTrace-Lunar-Lander-Windows-x64.zip) has SHA-256 `2781f78786462081886b36e81d9af338bcfc66e8ee491dc33969df0e8acb2c8e`. Its default PC pilot links the same frozen model exports into the executable; the guide below retains the original verified archive for reproducibility.

**Windows security:** The unsigned executable may be blocked by Smart App Control. For error 4551, an unverified-publisher warning, or a Bad Image dialog, see the [Windows 11 troubleshooting and owner options](https://github.com/billmathers-bittrace/bittrace-lunar-lander-demo#windows-11-smart-app-control-blocks-the-game) before continuing. Do not disable protection as a prerequisite to using Forge.

First fly the two released pilots on the same four validation layouts. The shipped Forge package reads its frozen evaluators from the extracted game folder.

```powershell
$community = (Get-Location).Path
$lab = (Resolve-Path '..\lander-lab').Path
$game = Join-Path $lab 'game\BitTrace Lunar Lander.exe'
$forge = Join-Path $lab 'forge\forge.exe'
$workflow = Join-Path $community 'examples\windows-cpu-starter\sample\workflow.json'
$released = Join-Path $lab 'game\models\current\policy.json'
& $game bench --mode rule --course switchback-basin --family validation --rounds 4 --seed 20000
& $game bench --mode forge --model $released --course switchback-basin --family validation --rounds 4 --seed 20000
```

On seeds 20000–20003 the original Rule landed **2/4** and scored **1,281.75** points per attempt. The released Forge pilot landed **4/4** and scored **2,532.25** per attempt. This small check establishes a known starting point before changing a model.

### Train a new candidate

Run the [worked training script](train-example.ps1) from this checkout. Use a fresh output directory per attempt. It uses the game executable, native Forge and the public starter template. The helper programs mentioned in the game ZIP’s developer README are unnecessary for this path.

```powershell
$run = Join-Path $lab 'attempt-01'
& (Join-Path $community 'examples\lunar-lander\train-example.ps1') `
    -GameExe $game -ForgeExe $forge -WorkflowTemplate $workflow -OutDir $run -Seed 23
```

The teaching run uses four development flights and three validation flights per course. For each decision it draws 128 balanced training ticks and 64 balanced ticks for Forge’s DEVELOPMENT input. A third validation seed on each course supplies 32 balanced diagnostic ticks per decision after fitting. This is a small exercise using the four signal meanings already identified in the original experiment. The historical experiment began with 64 candidate signals.

For each binary decision, its Head fixes the ordered inputs and their representation. The Foundry Column feeds that Head’s evidence to a single LESO. The terminal ESO receives the LESO output and returns the button decision. The three terminal decisions come together in the game’s action adapter. [Native stage and export guide](../../docs/BITLEARN_MULTISIGNAL_RUNBOOK.md)

Each fit starts from the public workflow template. The script creates inputs in a fresh workspace, calls `workflow-validate` and `workflow-size`, then runs `workflow-run`. It checks completion of the Head, Foundry Column, canonical LESO and terminal stages. It next calls `export-model` and checks that all diagnostic rows returned decisions with zero additional fitting. A manifest named `candidate.json` tells the game which three export requests to use and in which order to pack the features. The graph inputs use signed 64-bit little-endian values. The USB protocol for the released board sends four signed 32-bit values before on-chip conversion.

**A failure while writing this example.** The native build rejected a batch with `NONCANONICAL_JSON`. The row values were valid, but adding the identity field at the end changed the serialized field order. The script follows the starter’s canonical order, hashes the unsigned representation, and inserts the identity at its canonical position. If the workflow refuses a request, inspect the stage response before changing the data or the model settings.

### Fly the new models on their own decisions

From a writable folder, run the headless reference engine on validation layouts. Each tick it supplies the current simulated state to your newly trained models through Forge. This route favors inspectable results over real-time speed. Keep the installed policy folder intact. The example writes its own `candidate.json` under `$run`.

```powershell
Push-Location $lab
try {
    $candidate = Join-Path $run 'candidate.json'
    $pairs = Join-Path $run 'validation-basin-20000.csv'
    & $game bench --mode forge --engine reference --forge-exe $forge --model $candidate `
        --course switchback-basin --family validation --rounds 4 --seed 20000 --paired-out $pairs
    if ($LASTEXITCODE -ne 0) { throw 'Candidate flight did not complete.' }
} finally {
    Pop-Location
}
```

The CSV has one row per pair with a landing flag, score, both fuel reserves and duration for each pilot. A completion footer gives the total pair count. Preserve the first output and choose a fresh CSV filename for repeats. To try another fit, change the training seed and choose a fresh run directory. Compare both candidates on the **same** validation layouts.

### Compare two search budgets

For the second fit, change the seed and the evolution budget. Then repeat the flight command above with the new `$run`. For a wider sweep, draw a reproducible list of (seed, population, generations) tuples before training, write it to a run ledger and reuse exactly the same validation layouts for every tuple. To measure the effect of one setting, hold the other two fixed.

```powershell
$run = Join-Path $lab 'attempt-02'
& (Join-Path $community 'examples\lunar-lander\train-example.ps1') `
    -GameExe $game -ForgeExe $forge -WorkflowTemplate $workflow -OutDir $run `
    -Seed 71 -Population 12 -Generations 16
```

Here is what two fresh Windows CPU fits produced with the published script. Each button column counts agreement on 32 balanced diagnostic ticks for that model. The last two columns come from flying the four validation layouts above.

| Seed | Population × generations | Main | Rotate | Right | Landings | Points per attempt |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 23 | 8 × 8 | 32/32 | 31/32 | 31/32 | 4/4 | 2,581.50 |
| 71 | 12 × 16 | 32/32 | 29/32 | 32/32 | 4/4 | 2,595.75 |

The second pilot missed two more rotation labels and still scored more points in flight. Four layouts are enough to test the procedure. They cannot establish which fit generalizes better. In a separate fresh fit at 8 × 8 and seed 23 we also observed 3/4 landings. For exact replays, preserve the fitted graphs, export requests, feature contract and simulator version. The summary records each terminal model digest. Two runs can have identical `candidate.json` files because the manifests point to the same relative filenames while the referenced models differ.

The first 12 × 16 fit stopped at `workflow-size`. It needed 77,013,888 history bytes and the template reserved 67,108,864. The script now increases the history reservation to 256 MiB for budgets above 64 candidate evaluations and requires preflight to pass before training. On a failed run, inspect the stage response inside that decision’s output folder.

## Give the pilot one decision per tick

For your own arcade game, implement three operations. Reset a course from a seed, observe the current state, and advance it by one legal action. Use a fixed tick count as the clock. A replay with the same course, seed and actions must reproduce the same landing or crash, tick and score, whether a window is open or not.

The released game runs at 60 ticks per second. Left and right spend rotation fuel. The main engine spends a separate fuel reserve and pushes along the nose. Releasing the keys preserves drift and spin. Each burn uses the ship's pre-burn mass. A lighter ship responds more strongly to the next burn. At contact, both skids must fit on the pad. The limits are 24 arcade units/s sideways, 34 down, 12 degrees from upright and 16 degrees/s of spin. A crash scores zero. Record both fuel reserves on wins and average points over **all** attempts.

### Implement and test a small arcade environment

Use one shared action type with a main-engine bit and a turn choice of left, right or coast. The keyboard, rule and model adapter all produce this type. Run the simulator at a fixed step and let the renderer read the latest state. Keep the random seed in the course generator. Save the initial course, family, seed, tick, requested move and final outcome with every replay. Start with a wide pad and low gravity, then introduce rim terrain, a narrow high-gravity valley and finally an obstructed approach with a raised mesa and a second crest.

The released score gives 500, 750, 1,000 or 1,250 base points depending on course. Add seven points per remaining percentage point of main fuel and three per point of turn fuel. A centered landing adds up to 600. Touchdown quality contributes up to 400 for vertical speed, 200 for lateral speed, 100 for tilt and 100 for spin, declining linearly to zero at each limit. A test just inside and just outside each limit will catch mistakes that a successful flight can hide. Also test running out of one fuel while the other remains, hitting terrain outside the pad, restarting after a crash, and playing the same actions twice at different render rates.

## Record the decision the game actually applied

Reset feature history at each new flight. On every tick, encode the pre-action observation once, ask the teacher for a move, advance the game, and label that row with the buttons that **actually fired**. For example, a request for thrust with an empty main tank supplies a zero thrust label. Keep course, layout family, seed and tick as row identifiers. Exclude the eventual landing result, future positions and teacher button choices from model inputs.

| Output | Applied-action labels | Inputs used in the released model |
| --- | --- | --- |
| Main engine | 1 if main thrust fired, otherwise 0 | `score_pulse`, the requested acceleration projected along the predicted coasting nose and adjusted for the current phase of an eight-tick throttle cycle |
| Rotate | 1 if either turn jet fired, otherwise 0 | `score_rate_abs`, the magnitude of desired angular rate minus measured spin, and `spin_abs`, the magnitude of measured spin |
| Right | 1 for clockwise, 0 for counterclockwise, −1 for a tick with no turn | `score_rate`, the signed desired angular rate minus measured spin. Exclude −1 rows when fitting direction. |

The host computes the four signed integers. Its course-aware guidance uses displacement from the pad, lateral and vertical velocity, ridge clearance, tilt, spin and the thrust available at current mass. It computes a desired lateral acceleration and lift, a desired tilt, and a desired turn rate. The wider 64-column bank also offered changes over eight ticks, with the initial observation repeated until eight real ticks are available. Candidate configurations tried different groups of those signals. Fit a new policy if you change the meaning, order, scaling or units of its inputs.

For the released training corpus we generated 56 development layouts and 24 validation layouts per course with the score-oriented demonstration pilot. All 224 development flights landed, as did 95 of the 96 validation flights. Only successful demonstrations supplied labeled ticks. Keep the failed flights in the episode ledger so this bias stays visible. Each final binary fit used 384 rows per class. The sampler favored low approaches when altitude above the pad or ridge clearance dropped below 50 arcade units. The separate row diagnostic used 96 rows per class without that preference.

## Select combinations by flying them

For each output, run several seeded Forge searches over compatible input groups and evolution budgets. Record the seed, input order, class counts, budget and validation result for every attempt. In the final campaign, four alternatives for each of three outputs yielded 64 possible pilots. Evaluate each combination with its own copy of the simulator. Replaying the teacher's states will miss the states a candidate creates with its own mistakes.

```text
for each combination of main, rotate and right models:
    for each validation course and seed:
        reset the world and feature history
        until landed, crashed or timed out:
            encode the current observation once
            run all three models on their ordered input groups
            fire main if main = 1
            turn left or right only if rotate = 1
            advance the world one tick with that combined move
        record outcome, score, both fuel levels and final tick
    compare with the original rule on the identical layouts
```

Set course-level criteria in advance. We required the learned pilot to match or exceed the original rule in landings and points per attempt on the first three courses, and improve both on Switchback Basin. Inspect an individual failure while tuning on validation layouts. Freeze the three models, feature contract and course guidance before the reserved comparison. A change after inspecting that comparison needs a new untouched test family to support a fresh claim.

## Four attempts and the decisions they changed

| Attempt | What happened in validation | What we changed next |
| --- | --- | --- |
| Mixed demonstration pilots and broad input groups | Every one of 64 combinations crashed on all 64 flights in the first screen. Good per-button agreement hid mistakes that accumulated once the pilot controlled the ship. | Sampled more near-pad and low-clearance ticks and tried narrower signal groups. |
| More landing examples | On 128 confirmation layouts per course the selected combination landed 65 Flats, 125 Rim, 113 Needle, and just 10 Basin flights. | Used a consistent demonstration profile per course and added continuous throttle-phase, terrain and angular-response signals. |
| Consistent demonstrations | On that same panel the counts reached 128, 128, 126 and 125. Rim still trailed the rule by 3.46 points per attempt. | Tuned the demonstration profiles for score as well as landings on development layouts, collected fresh demonstrations, and refit all three decisions. |
| Score-oriented demonstrations | The winner of a 48-layout-per-course screen differed from the ultimately frozen combination. On a larger 512-per-course validation panel both finalists landed every layout on the first three courses. On Basin the frozen combination landed 509, the other 507. | Froze the larger-panel choice and scored it on a separate terrain family, using the same 128 seeds per course for both pilots. |

Changing several things in a campaign prevents attributing the improvement to a single change. Both pilots hit terrain on reserved Switchback Basin seed 125. To see the failure, run these commands in PowerShell from the extracted Windows ZIP. Each prints one round and zero wins.

```powershell
$game = '.\BitTrace Lunar Lander.exe'
$layout = @('--course', 'switchback-basin', '--family', 'holdout', '--seed', '125', '--rounds', '1')
& $game bench --mode rule @layout
& $game bench --mode forge --model models/current/policy.json @layout
```

The frozen package landed 511 of 512 reserved layouts versus 443 for the original hand-written pilot. The stronger hand-written demonstration pilot was a separate part of the development process. For a new run, record what changed, which data and seeds stayed fixed, per-course outcomes, one representative failure, and why the next attempt is worth running. Log on-chip parity separately from landing success. A correct deployment can reproduce a bad pilot exactly. [Published benchmark and hardware replay](https://github.com/BitTrace-AI/forge-community/discussions/18)

## Take the method to your game

Keep the simplest hand-written pilot that can land. Record its failure on a fixed seed before improving it. Give an agent the simulator contract above and ask it to deliver a deterministic replay, a demonstration generator, a script that fits and exports each decision, and a score table from paired complete rounds. Make each artifact runnable from a fresh working directory. Compare with the original rule and, if the teacher was improved, evaluate that stronger teacher separately before attributing a gain to Forge.

For a fast live loop, compile the official C exports for the target and compare their decisions with the native frozen reference before connecting them to the game. Measure input preparation, inference and transport separately. The headless reference command above launches native export processes and is deliberately slow. The shipping cabinet uses compiled evaluators for live play. For an external chip, send only the current game inputs, receive the three button bits, then advance the simulated world. Replay the same inputs on both targets and check all three raw bits, including direction on a non-rotating tick. [Measured scope and remaining limits](MODEL_CARD.md#physical-board-results)
