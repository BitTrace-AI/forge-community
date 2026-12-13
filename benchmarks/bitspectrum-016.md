# BitSpectrum 016 — Why “stock” still passed for “stop”

BitSpectrum 016 scored “stop” higher than “stock” for **58 of 64 matched speakers**, up from 33 with BitSpectrum 015. Yet it accepted **50 of the 64 “stock” clips as “stop.”** In 45 of those 58 correctly ordered pairs, it called *both* recordings “stop.”

Our push-to-talk recognizer has six commands — **up, down, left, right, go** and **stop**. At runtime it gets one clip at a time. It has to accept the real command and refuse the soundalike. Only **13 of 64 pairs** passed both checks.

To find out where the distinction was getting lost, we traced a similar mistake on a pair of complete words.

## From sound to a word

We built a hybrid with the existing **Forge CPU v1.0.1 API**. The application handles audio preparation, feature learning, table evolution and the final acceptance rule. We used Forge unchanged to fit six word comparisons.

1. **Find the word.** In the Windows demo, a button press starts two seconds of capture. Sound activity alone determines which one-second window to use. The main development scores below use supplied clips, with right padding for short inputs. The host turns 16 kHz mono audio into an activity flag and a 96 × 48 grid of signed spectral bytes.
2. **Compare parts of the word.** A small temporal convolutional encoder exposes features at 12 positions across the word, plus regional and whole-word summaries. We retained the quantized encoder and removed its training classifier.
3. **Turn comparisons into votes.** Our Rust application evolved 256 BitTrace tables. Four yes/no comparisons of features form each table’s four-bit address. That address selects one of 16 rows of votes for the six commands and “other.”
4. **Score each candidate.** Each word has a fresh Forge graph with four 64-bit inputs, called heads. They describe support for the word, competition, votes from groups of tables and selected address patterns. The last head can preserve a difference that disappears when votes are added. Each graph returns a signed margin for its word.

To build a similar system on your own recordings, use the [hybrid signal build and trace guide](../docs/HYBRID_SIGNAL_BUILD_AND_TRACE.md). It gives controls for each stage and a synthetic trace you can reproduce without the private artifacts.

## Following one false accept

The 64 matched pairs came from aligned LibriSpeech excerpts, where word boundaries can be imperfect. For a closer look we used a **separate** set of isolated words from six readers in the Auditory English Lexicon Project. Each reader’s “stop” outranked their “stock.” All six “stock” clips still passed as “stop,” even at the stricter cutoff.

In one pair, **156 of 256 tables** selected different rows. Only **12 of the 256 bits** entering the “stop” graph changed. The two sets of 256 are distinct. A different table row can leave a vote threshold or a yes/no address test unchanged.

| In the “stop” graph | Positions | Changed between clips |
|---|---:|---:|
| Four input heads | 256 | 12 |
| Kept by the mask | 98 | 8 |
| Able to affect the margin | 77 | 7 |

The graph compares the input with a target pattern and a reference pattern. A kept bit matters only where those patterns disagree. Where they agree, a flip changes both distances equally. The 77 positions where a flip can move the margin form the **effective mask**.

Moving from “stock” to “stop,” four of the seven effective changes added two points each. Three subtracted two each. The net was **+2**, taking the raw “stop” margin from 65 to 67. The evidence got through, then mostly cancelled.

The application rescales the six margins so they can be compared, then uses both the winning margin and its lead over the runner-up to decide whether to accept a word. In this pair, both clips led by enough to clear even the stricter cutoff of 884. The detector had enough evidence to order the two clips correctly, but its acceptance rule still let the soundalike through.

### What the trace changes

For each matched pair, log how many changes survive the mask, which way they vote and how much of the score comes from the lead. If no changes survive, inspect the features and mask. If they cancel, inspect which comparisons favor the soundalike.

Back on the 64 excerpt pairs, the head that reads address patterns had 1,379 changed bits across all pairs. Of those, 580 could affect the margin, with at least one for every speaker. The graph had access to a difference every time. It still had to give that difference the right weight.

A second problem showed up in the wider development group. On **98 of 127** unrelated triggers, the winning margin was zero or less. The lead supplied enough points to pass. Requiring a positive margin would also discard **8 of 338** correct outputs and would still let the “stock” example above through.

We’d hold the encoder, tables and six-way ranking fixed and evolve a separate check that can veto the winner. For “stop,” we’d test whether evidence near the ending distinguishes it from “stock.” After calibrating that check on separate speakers, we’d give both versions the same complete words from new speakers. We’d count how often both decisions were right, how many real commands we lost and how often unrelated speech or quiet presses triggered a command.

## How we chose the cutoff

We used separate speaker groups for training, selection and calibration. The encoder and tables learned from 60,052 recordings (4,023 speaker IDs). Forge fitting used another 11,492 recordings (941 IDs). We compared designs on 127 speakers using original and noisy clips, then calibrated on 61 other speakers. Each ID includes the source dataset. We can’t rule out the same person appearing under different IDs across datasets.

For each new system we maximized correct outputs on **726 commands and 1,082 other words**, allowing at most 14 wrong commands and 54 unrelated triggers. A tie favored the higher cutoff. The selected system at 128 gave 702 correct, six wrong, 18 rejected and 42 unrelated triggers on calibration. A predeclared stricter check allowed seven wrong and ten triggers, giving a cutoff of 884. Both settings were frozen before assessment.

## Development results

On development recordings, we correctly accepted **95.1% of intended commands in the balanced group** and **91.4% in the wider group**. We reused the two groups from 015 for paired comparisons. The official test holdout stayed sealed.

“First” counts the intended word leading outright on active input before the cutoff. Correct, wrong and rejected split **all** intended commands after the cutoff. A wrong output is a different command. An inactive signal, a tie or a score below threshold counts as a rejection. The last column uses only other words as its denominator.

| Original clips | First | Correct output | Wrong | Rejected | Other words accepted |
|---|---:|---:|---:|---:|---:|
| Balanced, 185 speakers | 614/636 | 605/636 (95.1%) | 5 | 26 | 3/106 (2.83%) |
| Wider, 286 speakers | 352/370 | 338/370 (91.4%) | 5 | 27 | 127/2,382 (5.33%) |
| Outside the 015 groups, 149 speakers | 553/578 | 543/578 (93.9%) | 7 | 28 | 130/2,682 (4.85%) |

On the wider group, **352/370 (95.1%)** ranked first. Fourteen of those correct choices fell below the cutoff, leaving **338/370 (91.4%)** correct outputs.

We required at least 95% first choices and 90% correct outputs, with fewer than 2% wrong commands and fewer than 5% unrelated triggers, on **each** of the first two groups. **The combined requirement failed.** The wider group allowed 119 unrelated triggers. We saw eight too many. The 149 speakers outside all 015 groups, including training and calibration, passed all four checks as a separate group.

Compared with 015 on the wider clips, we gained 46 correct outputs, or 12.4 percentage points. In 20,000 paired resamples of whole speakers, the 95% interval for that gain was +8.1 to +17.2 points. The rate of false accepts fell by 1.09 points, but the interval for the change ran from −2.29 to +0.14. Reusing these recordings limits what either interval can say about new conditions.

## Where the gains came from

Here are the same 370 commands and 2,382 other words at each system’s own frozen cutoff. The scores use different scales.

| Wider group | Cutoff | First | Correct | Wrong | Rejected | Other words accepted |
|---|---:|---:|---:|---:|---:|---:|
| 015 selected | 97 | 324 | 292 | 12 | 66 | 153 |
| 016 fixed features, evolved tables | 62 | 325 | 287 | 9 | 74 | 118 |
| 016 learned features and direct table votes | −102 | 351 | 345 | 13 | 12 | 252 |
| 016 same encoder and tables with Forge | 128 | 352 | 338 | 5 | 27 | 127 |
| Same Forge scores, stricter cutoff | 884 | 352 | 315 | 0 | 55 | 15 |

The learned encoder and evolved tables already gave 351 correct first choices with direct voting, up from 324 in 015. The fixed-feature control used different tables, and 016 had more negative training examples than 015. These comparisons can’t isolate the encoder.

With the same encoder and tables, the **Forge readout and its acceptance rule together** gave up seven correct commands and turned eight wrong commands into rejections. They blocked 154 previous unrelated triggers and introduced 29 new ones, for 125 fewer overall. On matched pairs, direct votes got both decisions right more often.

| Same 64 speakers | “Stop” scored higher | “Stop” accepted | “Stock” called “stop” | Both decisions right |
|---|---:|---:|---:|---:|
| 015 selected | 33 | 51 | 49 | 9 |
| 016 direct tables | 59 | 61 | 26 | 35 |
| 016 with Forge | 58 | 63 | 50 | 13 |
| Same Forge scores, stricter cutoff | 58 | 62 | 24 | 38 |

For the ranking column we compared each speaker’s two scores for “stop” before thresholding. A clip where “stop” did not lead counted below any clip where it did. Only the last two rows isolate a cutoff change. Raising it cost 23 correct wider commands. We kept 128 as the primary cutoff.

## What worked on Windows and what fits on AVR

On Windows, an independent Rust reader reproduced 13 output fields on all 45,150 saved inputs. Desktop C matched 24 fields per input. This is an implementation check that includes repeated versions of recordings.

The selected model occupies **89,246 bytes** in storage. The optimized AVR128DA48 test image, including the model, linked at **93,738 bytes of flash and 12,467 bytes of static RAM**. This exceeds the original project goal of 64 KiB for the entire firmware, even before adding capture and spectral preprocessing. That leaves 3,917 bytes of RAM for the stack and everything else. A full two-second desktop audio buffer alone would take 64,000 bytes.

The AVR instruction simulator matched 24 fields on 130 inputs. For the 129 active inputs, the median was **16,307,951 cycles**, about **0.68 seconds at 24 MHz**. The bit decisions alone took about 17 ms. Most of the time went to the encoder. Timing started with spectral bytes and an activity flag already prepared. Capture, spectral preprocessing and I/O are outside that number. This initial test was simulation-only and did not measure peak stack. See the physical-board follow-up below.

## Hardware follow-up: physical Nano replay and live headset check

**December 13, 2026.** On a physical AVR128DA48 Curiosity Nano, the frozen 016 model matched Windows on **152/152 prepared inputs** and **3,648/3,648 decision and score fields**, with no mismatches or retries. The board reproduced the model’s errors: it accepted 63/64 “stop” excerpts and falsely accepted 50/64 “stock” excerpts as “stop.” These selected development inputs test implementation agreement, not recognition accuracy on new speech.

Windows supplied an activity flag and prepared spectral features. The Nano ran the encoder, evolved tables, Forge readout and final acceptance rule.

| Physical replay, 151 active inputs | Median |
|---|---:|
| Encoder, Nano hardware timer | 796.355 ms |
| Bit decisions and acceptance, Nano hardware timer | 19.739 ms |
| Combined on Nano | 816.093 ms |
| Windows request through verified reply, including serial transfer | 923.737 ms |

The simulator took 704.012 ms on these same inputs. The physical result was 15.9% slower. The encoder accounted for about 98% of measured on-chip time. The physical replay image used **95,514 bytes of flash** and **12,625 bytes of static SRAM**. It fit this chip, but exceeded the original **64 KiB whole-firmware goal** by 29,978 bytes. Peak stack was not measured.

We also tried the display-only split system with a live push-to-talk headset. Windows captured and prepared the audio; the Nano ran inference and returned the result. That was an informal smoke test, with no saved live accuracy or latency sample. Neither test demonstrates standalone microphone capture or spectral processing on the Nano. The official holdout remained sealed.

## Why the demo only displays a word

In a simulation, we placed each wider-group recording at a variable delay inside a two-second window. Choosing one second by activity gave 339/370 correct outputs versus 168/370 for taking the first second. Even with the better timing, 129/2,382 unrelated words triggered a command.

On a separate vocabulary check, the same six readers each spoke 1,000 other words. The model accepted 1,398/6,000 (23.3%), up from 958/6,000 in 015.

In a prompted Windows session with one speaker, the system returned 17 of 18 intended commands correctly, gave no wrong commands and declined one. It also fired on 8 of 12 similar words and one of three quiet presses.

We can’t estimate population accuracy or false alarms per hour from one prompted session. The demo **displays the result and takes no action**. Before connecting an output to a control, we’d want the winning word to show enough evidence on its own, even when every alternative scores badly.

*Speech sources used in development include [Speech Commands](https://arxiv.org/abs/1804.03209), [MLCommons Multilingual Spoken Words](https://huggingface.co/datasets/MLCommons/ml_spoken_words), [LibriSpeech](https://www.openslr.org/12/) with [word alignments](https://huggingface.co/datasets/gilkeyio/librispeech-alignments) and the [Auditory English Lexicon Project](https://doi.org/10.3758/s13428-020-01352-0).*
