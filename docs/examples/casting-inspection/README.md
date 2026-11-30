# Forge methods: visual inspection with a geometry-aligned eye

**November 2026 | BitTrace R&D, with agent-assisted builds and human review of failure examples.** This is a method for building an inspection model in BitTrace Forge, illustrated with top-view impeller photos. It is not a stock Forge smoke test, an out-of-the-box image classifier, or a production acceptance result.

The learned rim classifier was trained by **native Forge V1 on Windows CPU** and replayed using Forge's exported C graph. The image front end and the final PASS / REJECT / REVIEW policy ran outside that graph. The measurements below describe the complete composed system, not the Forge rim classifier alone. The casting pipeline was tested on desktop only.

## The reusable method: align, filter, then classify

**The eye finds features; Forge decides what they mean.** Align the signal to the part, divide it into regions, and compare each location against what normally surrounds it **within the same region**. For the impeller, that meant comparing neighboring points at the same depth around a ring. A smooth change around the ring is mostly background; a local bright/dark pair, rough patch, or break is evidence worth passing on. Keeping separate region scores tells Forge where a cue came from. Keep visibility separate so that missing evidence never looks like a clean part.

The portable part is the recipe, not the impeller geometry or thresholds:

| Another inspection problem | Align and compare against | Send to the model |
| --- | --- | --- |
| A straight seam or machined edge | Nearby points at the same distance from the seam | Local edge breaks, raised spots or width changes |
| A repeated pattern, such as connector pins | Other instances in the same relative position | Shape or contrast differences for each position |
| A flat surface with uneven illumination | A local background within the surface, excluding its boundary | Local contrast, texture changes and an indicator for glare or missing coverage |

These are candidate uses, not results demonstrated by this study. On a new application, compare the eye against an unaligned front end and a simple rule at the same false-reject budget. Keep the filter only if it improves the held-out decisions or reduces the work required of the model. Refit thresholds using that application's own parts and lighting; do not transfer the casting cutoffs.

## Build the model

1. **Define the inspection and error costs.** Decide what can pass automatically, what must be rejected, and what needs a second view or human inspection. Record false rejects, defect escapes and review workload separately. Agree on their limits before opening the test set.
2. **Split by physical part, then by lot or capture session where possible.** Keep originals, crops, augmentations and repeat views of a part together. The impeller collection didn't provide physical part IDs. We screened for near-duplicate groups before splitting; that is a fallback, not proof that every image shows a different part. Use original acquisition-resolution images if small pits or nicks matter.
3. **Build an eye that measures, rather than labels.** Locate the part, register its outline, and define regions in part coordinates. Separate the outer rim, flat face and inner shoulder. In the worked run the learned input described short roughness bursts along the fitted rim after removing the smooth local background at the same radial depth. Keep a visibility/registration flag separate. If alignment is unreliable, return REVIEW rather than pass the part.
4. **Make the Forge input contract explicit.** Freeze feature names, units, ordering, quantization and missing-input behavior. The worked run used eight rim statistics, two thresholds per statistic calibrated on good fit photos, and a trace-valid indicator; the external eye packed them into one integer word for a 64-bit numeric Forge head. Train with the pinned executable's documented workflow: inspect its capabilities and schemas, validate and size the request, then fit and export. Start with one region-specific head and compare to a fixed-rule baseline before combining heads.
5. **Choose the operating point on calibration only.** Score the same calibration images for each candidate, impose the same false-reject budget, and avoid breaking ties by test performance. A new fit can shift the score scale even when the final decisions are identical; do not copy raw thresholds across fits without checking. Freeze the scorer and routing rules before replay.
6. **Compose and verify.** Let the native rim model supply learned rim evidence. Use separate, interpretable face/spot evidence and a review route for weak or unobservable cases. The simple second look compared adjacent bright and dark structure against its local ring background. It is not a direct measurement of pit depth. Keep this routing outside the model and test it as its own stage. Compare signed scores and decisions between the native model and the C export, and replay the entire photo-to-decision path.

### Recorded inputs for the retained Forge build

| Item | Setting |
| --- | --- |
| Runtime | Pinned native Forge V1 Windows CPU research build; packaged release tag not verified |
| Graph structure | One numeric head, one Column, one canonical LESO, one terminal stage. Layer descriptions and fitted internals omitted. |
| Head | `heads[0].plan.encoding.width_bits = 64` |
| Column | `heads[0].column.search.population_size = 16`, `generation_count = 32`, `output_semantic_width_bits = 64`; chosen seed 17 |
| LESO | `lesos[0].search.population_size = 8`, `generation_limit = 8`; seed 17 |
| Terminal | `eso.search.population_size = 8`, `generation_count = 8`, `depths = [1, 2]`, `k_values = [1]`; these are search inputs, not the selected layer count or a separate k-medoids claim |
| Fitting and calibration | 512 fit originals (353 defective, 159 good), 192 calibration originals; matched additional run fitted 583 originals |

## What we measured

The [source impeller photos](https://www.kaggle.com/datasets/ravirajsinh45/real-life-industrial-dataset-of-casting-product) carry good/defective labels for the whole part, not verified pit locations or defect types. These two comparison cohorts had no photo groups in the reported fit or calibration, but were used previously in the wider research, so they are retrospective.

| Cohort | Correct automatic | Wrong automatic | Sent to review |
| --- | ---: | ---: | ---: |
| Reused exploration | 245 / 260 | 8 | 7 |
| Historical benchmark replay | 240 / 265 | 6 | 19 |
| Combined | **485 / 525 (92.4%)** | **14** | **26** |

Of the automatic decisions, **485 / 499 were correct (97.2%)**. Six of 213 good photos were falsely rejected; eight of 312 defective photos passed. Reviews are unresolved, not counted correct. The 95% whole-batch goal was not demonstrated. Exported C matched native scores and decisions on the retained model's 192 calibration vectors; the final photo-to-decision replay also reproduced all 452 previously recorded calibration and exploration decisions.

### Findings agents can reuse

- **Try a specialist before adding a bigger graph.** The rim-texture head was the more useful low-false-reject starting point in this study. The packed multi-view fit did not beat it, and the later learned second-look heads added no defect catches at the strict comparison cutoff.
- **Use complementary evidence, not a looser gate.** The bright/dark flat-ring cue recovered two earlier misses without an added false reject on the reused 260. Lowering it enough for another pit-like miss also flagged five good calibration photos that previously passed.
- **More data helps only if it adds the distinctions you need.** An extra 71 good originals changed the fitted score scale but produced exactly the same 525 decisions after recalibration. It did not add defect examples.
- **Test visibility separately.** A second alignment pass resolved two defective reviews but falsely rejected one good part and left twelve alignment failures unresolved. It was not adopted. When a weak photo has no reliable signal, improve acquisition or request a second view rather than forcing a class.
- **Keep failure inspection out of the acceptance set.** Use ring-relative candidate locations to find matching good controls and to request precise annotations. Do not upgrade an inferred pit or a glare spot to ground truth. Demonstrate improvement on a new labeled lot before declaring success.

## Agent handoff

Start with the [Forge build checklist](../../GETTING_STARTED.md#first-real-data-build-checklist) and the [downstream perception guide](../../PERCEPTION_LAYERS.md). Deliver a split manifest, a versioned eye and input contract, a native build/export receipt, a parity report, a per-part PASS / REJECT / REVIEW comparison, and a short failure audit. Record the exact version and hashes in your own project. Exact fitted tables, proprietary implementation, executable assets and dataset photos are not published here. This guide is enough to repeat the workflow on your own parts, not to claim a bit-for-bit reconstruction of this research build.
