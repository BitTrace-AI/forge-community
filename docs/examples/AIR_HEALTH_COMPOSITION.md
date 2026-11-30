# Two Sensor Streams, One Compact Forge Health Model

This build report shows how to give an agent two kinds of sensor evidence and get one health output. The example is a simulated compressed-air branch. It is not a leak locator, an equipment controller, or a field-validated installation.

The point is not that the result is a graph. All BitTrace models are graphs. The point is **what is composed**: pressure and airflow keep their own evidence paths, then one terminal model decides whether the system warrants a warning. No branch casts a yes/no vote.

## The problem

A pressure dip during normal demand is not a fault. A leak can also raise idle airflow without producing a large pressure change. Treating pressure and airflow as separate, independently thresholded alarms is a good baseline. It is not the only way to use those signals.

We simulated normal demand cycles, noisy readings, recovery lag, and brief airflow spikes. We trained on normal cycles, pressure shortfall, and excess branch airflow. We saved mixed faults as a separate test condition. No real plant data, leak labels from a real asset, or simulator-only state entered the model. This example deliberately does not claim to diagnose the source of a real leak.

## What went into Forge

```text
Pressure window -> integer Head -> Column -> LESO --+
                                                     +-> one terminal ESO -> health evidence and decision
Idle flow window -> integer Head -> Column -> LESO --+
```

Each Head receives eight integer features, packed as one 64-bit input. The two Heads total 128 packed input bits. This is not a flash or RAM measurement. The pressure path describes the difference between a reference supply reading and downstream pressure. The flow path describes measured branch airflow. Both include current and recent summaries and a comparison with a commissioning reference measured earlier on the same simulated branch.

The tested binary Windows workflow passes two independent LESO evidence streams directly to the ESO. This is a hierarchical composition. **The exported artifact does not have a separately typed HDIG node.** If you use a different Forge workflow with an explicit HDIG stage, inspect its export and report that topology separately.

There are two layers at runtime, with different jobs:

- **Model:** Combine the evidence into one score and one binary decision. The graph does not store history itself. The caller builds each causal input window.
- **Warning policy:** Optionally wait for two consecutive above-cutoff scores. When a required input is absent or stale, or the idle window is not valid, return **unknown** and clear pending confirmation. **No warning** does not certify that the system is healthy.

## Build settings

The example used native Windows Forge v1.0.1 Windows preview.1, CPU execution on Windows. The host C export was compiled and checked against Forge. These are supplied search settings, not a dump of the fitted layer states or the winning medoids.

| Stage | Settings supplied for the selected run |
| --- | --- |
| Heads | 2 × 64 packed bits; 8 integer features per Head; pressure first, then airflow |
| Columns | One search per Head; population 32; generation limit 512; seeds 91 and 92; `allowed_k=[1,2,3,5]`; depths 1–8; mutation probability 1/2, crossover probability 2/3 |
| LESO | Two independent sensor-local paths; one Column per LESO; population 12; generation limit 32; seed 91; `authorized_k_values=[1,2,3]`; depths 1–3 |
| ESO | One binary terminal search; population 12; generation limit 32; `k_values=[1,2,3]`; depths 1–2 |
| Warning policy | For this frozen score only, strict `score > 2` on two consecutive eligible ticks; do not reuse this cutoff on another model without calibration |

Six native fits covered three evolutionary profiles and two seed choices. Model selection, warning calibration, and final episode scoring used disjoint simulated branches. The health wrapper returned unknown when either required sensor was missing or too old. Export parity is a check of the implementation, not proof of model accuracy on another machine or another asset.

## Does composition preserve useful performance?

**Comparison A — sensor/model architecture.** This table compares independent pressure/airflow rules against one composed Forge output with its stated warning policy. It is **not** a comparison of downstream fixed versus evolved perception layers on the same frozen model.

Each condition used 512 fresh simulated episodes. A fault episode counted as detected if it produced a warning in the scored interval. A normal episode counted as a false warning if it produced any warning.

| Approach | Airflow faults detected | Pressure faults detected | Mixed faults detected | False warnings on normal episodes |
| --- | ---: | ---: | ---: | ---: |
| Basic separate rules | 84/512 | 512/512 | 512/512 | 3/512 |
| Stronger tuned separate rules, exploratory comparison | 512/512 | 512/512 | 512/512 | 3/512 |
| One composed Forge output | 506/512 | 512/512 | 512/512 | 2/512 |

Overall episode accuracy was **99.85%** for the stronger separate rules and **99.61%** for the composed model, a difference of **0.24 percentage points**. The more important tradeoff is specific: the model missed six airflow faults and produced one fewer normal false warning. Agreement on pressure and mixed faults was complete on this panel. These numbers use the stated episode warning policies, not the direct raw ESO output.

We also checked that both evidence paths mattered. Replacing the affected branch with readings from a matched normal episode removed all warnings in 128 air-only and 128 pressure-only test cases. Replacing the other branch retained 126 of 128 air warnings and 128 of 128 pressure warnings. This is a check of model dependence in simulation, not an explanation of a physical failure.

## What persistence adds

**Comparison B — downstream perception.** Here the Forge graph and score cutoff stay frozen; only the confirmation policy after the model changes. These are **simple fixed perception policies**, not an evolved or field-adaptive perception layer. For a fair evolved-policy test, compare it with these fixed policies using the same frozen score sequences and independent held-out episodes. See [Perception layers](../PERCEPTION_LAYERS.md).

A second test froze the same graph and score cutoff. It used 2,048 fresh episodes per condition and counted fault detection only at or after the simulated onset. No model was retrained.

| Confirmation policy | False warnings on normal episodes | Airflow faults detected | Pressure faults detected | Mixed faults detected | Median airflow warning delay |
| --- | ---: | ---: | ---: | ---: | ---: |
| Immediate threshold | 41 | 2,048 | 2,048 | 2,048 | 31 ticks |
| Two consecutive eligible ticks | 7 | 2,040 | 2,048 | 2,048 | 35 ticks |
| Three of five eligible ticks, with gaps resetting state | 2 | 2,022 | 2,047 | 2,048 | 37 ticks |

We kept two consecutive readings as the demo default. It removed 34 of 41 false warnings with eight additional airflow misses versus immediate warning. The stricter policy removed five more false warnings but cost 18 additional airflow detections and one pressure detection. These are simulation ticks, not a promise about field latency.

## Notes for an agent reproducing the example

Use the [companion build guide](AIR_HEALTH_AGENT_GUIDE.md) and [perception-layer evaluation guide](../PERCEPTION_LAYERS.md). Keep the input contract, model, and warning policy separate. Lock the evaluation split and the tolerable loss for **each** fault type before selecting the model. Build the strongest simple baseline you can. If it wins, say so. One deployable graph can still be worthwhile if its losses are acceptable and its linked resource costs are measured.

This report shares the build recipe and measured results, not the generated model, source code, or underlying records. The next milestone is bit-for-bit decision and score parity against the Windows export on a specific MCU or FPGA, followed by measurement of flash, RAM, stack, and timing with the actual preprocessing and buffers included.
