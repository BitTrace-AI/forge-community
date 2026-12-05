# Earlier compressor maintenance advisories from pressure recovery: MetroPT replay

Can pressure recovery signal a compressor problem earlier than a low-pressure switch? BitTrace used native Windows Forge v1.0.1 CPU and generated C replay on recorded train air-production telemetry. This was a desktop experiment on previously examined data, not a deployed control system.

## What happened in the June 4 development replay

| Method | First flag relative to start of reported interval | Report minutes flagged / 243 | Report-free minutes flagged / 4,127 |
| --- | ---: | ---: | ---: |
| Recorded low-pressure switch, on the same minute grid | 67 min 36 s | 176 | 0 |
| Tuned low-pressure rule | 66 min 36 s | 177 | 0 |
| Forge pressure-recovery scorer | 37 min 36 s | 138 | 0 |

The Forge scorer flagged the event 30 minutes before the recorded switch on that replay, but flagged fewer incident minutes. Both the rules and Forge approaches missed a separate downstream pipe leak. Report timestamps were not measurements of physical fault onset; adjacent minutes were not independent incidents, and report-free minutes were not verified healthy.

## Sensor and timing scope

The recovery scorer used panel pressure, scored completed minutes, and used eight minutes of preceding context. That cadence is not instruction timing. The public report gives no measured on-chip Flash/SRAM, FPGA utilization, or execution latency.

## Lesson for industrial sensing

Compare dynamic pressure response against a tuned threshold and the existing switch before adding alert persistence. A downstream fault may be invisible to an upstream sensor. For the next test, consider synchronized pressure and airflow nearer the branch and freeze the detector before evaluating an unseen incident. Report lead time, incident coverage, and background alarm burden separately.

Source: [BitTrace public MetroPT compressor-health build report](https://github.com/BitTrace-AI/forge-community/discussions/14), posted by Bill Mathers on November 30, 2026. It links to MetroPT-3 and MetroPT2 v2. [Benchmark index](README.md).
