# BitTrace Lunar Lander model card

BitTrace trained three binary classifiers to press the virtual buttons in a 60 Hz arcade game. The Windows PC simulates the ship, computes the guidance signals and scores each landing. The same frozen classifiers run on the PC or on a Microchip AVR128DA48 Curiosity Nano connected by USB. Their tested scope is the four courses in this game. [Windows release](https://github.com/BitTrace-AI/forge-community/releases/tag/lunar-lander) · [Build guide](BUILD_GUIDE.md)

| Identity | Value |
| --- | --- |
| Release | `lunar-lander`, December 2026 |
| Training engine | BitTrace Forge v1.0.1, Windows x64 CPU |
| Frozen policy | `models/current/policy.json` in the ZIP, SHA-256 `a90544dd811cf2ef65821bbf6681f2552b55d401d7b991c2a2d038aa65a83b48` |

## What crosses the USB cable

The host sends four signed 32-bit integers per tick. Hand-written, course-aware guidance produces these signals from the current game state and its recent history. The board runs the three exported models and returns three bits.

| Model | Inputs | Decision |
| --- | --- | --- |
| MAIN | `score_pulse` (phase-adjusted thrust demand) | 1 fires the main engine. |
| ROTATE | `score_rate_abs` (absolute spin tracking error), `spin_abs` (current spin magnitude) | 1 fires a turn jet. |
| RIGHT | `score_rate` (signed difference between desired and current spin) | With ROTATE active, 1 turns right and 0 turns left. |

The six legal moves combine thrust on/off with left/right/no rotation. These are fictional game inputs. Changes to the course guidance, signal scales, physics or tick rate require fresh flight tests.

## Training and selection

We recorded button labels from hand-written demonstration pilots. The final dataset used 56 development flights and 24 separate validation flights per course. Each classifier fit used 768 class-balanced training rows. The search considered 64 causal signals. The winning MAIN run used a population of 16 for 16 generations. ROTATE and RIGHT each used 12 for 16 generations.

The first 64 model combinations each crashed on all 64 validation flights despite strong agreement on individual buttons. Later runs added examples near the pad, refined the signal groups and used more consistent demonstrations. We ranked combinations on whole flights and froze the winner before evaluating the reserved layouts. [Experiment history](https://github.com/BitTrace-AI/forge-community/discussions/18)

Each winning workflow specified one Head, its Column, one LESO and a terminal ESO. In all three workflows, the recorded build inputs `heads[0].column.search.allowed_k`, `lesos[0].envelope.authorized_k_values` and `eso.search.k_values` each allowed `[1, 2, 3]`. These are the values the search could try. The Head plans allocated 64 bits to MAIN’s one feature, 32 bits apiece to ROTATE’s two features and 64 bits to RIGHT’s one feature.

## Held-out desktop results

Both pilots flew the same 128 reserved layouts per course, seeds 0 through 127. A crash earned zero points and counted in mean score per attempt.

| Course | Original Rule landings | Forge landings | Rule score/attempt | Forge score/attempt |
| --- | ---: | ---: | ---: | ---: |
| Training Flats | 128/128 | 128/128 | 2,179.27 | 2,310.27 |
| Crater Rim | 128/128 | 128/128 | 2,248.42 | 2,389.80 |
| Needle Valley | 101/128 | 128/128 | 1,673.13 | 2,268.07 |
| Switchback Basin | 86/128 | 127/128 | 1,718.73 | 2,549.10 |
| **All courses** | **443/512** | **511/512** | | |

The following averages show main / turn fuel remaining on successful landings.

| Course | Original Rule | Forge |
| --- | ---: | ---: |
| Training Flats | 40.45% / 33.46% | 54.84% / 26.31% |
| Crater Rim | 24.54% / 20.78% | 34.95% / 23.46% |
| Needle Valley | 2.14% / 3.64% | 7.68% / 22.75% |
| Switchback Basin | 13.99% / 10.90% | 11.62% / 27.81% |

To reproduce the paired table, extract the Windows ZIP, open PowerShell in the extracted game folder and run the command below. Use a fresh output filename. The compiled evaluators ship with the game.

```powershell
& '.\BitTrace Lunar Lander.exe' bench --mode forge --model models/current/policy.json `
    --family holdout --seed 0 --rounds 128 --paired-out lander-holdout-pairs.csv
```

Both pilots missed the pad on reserved Switchback Basin seed 125. On the 86 Basin layouts both landed, Rule averaged about 2,558 points and Forge about 2,552. The overall gain on Basin came from landing 41 more layouts. The benchmark compares the original Rule with the complete Forge player, including tuned host guidance and stronger demonstration pilots. The separate contributions of feature engineering and learning were not measured. No reinforcement-learning baseline was evaluated.

## Physical board results

On one Switchback Basin development flight (seed 3), all **2,484 model outputs** matched the PC across **828 ticks**, including the direction bit when rotation was off. The board's moves produced a 2,730-point landing. A separate interactive round scored 2,597. A fresh install on a second Windows laptop verified that the released ZIP ran and its HEX programmed a previously erased Nano.

| Measured over the 828-tick replay | Median | p95 | Maximum | Ticks taking at least 16.67 ms |
| --- | ---: | ---: | ---: | ---: |
| Input conversion and all three decisions on the 24 MHz AVR | 1.221 ms | 1.323 ms | 1.413 ms | 0 |
| USB round trip including board compute | 11.998 ms | 12.068 ms | 25.211 ms | 2 |

The firmware programmed and verified 6,913 flash bytes. The linker reported 2 bytes of static SRAM. Peak RAM including the stack was not measured. The 512-layout benchmark ran on the desktop. The physical replay establishes agreement for the one flight tested.
