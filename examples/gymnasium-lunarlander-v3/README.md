# Gymnasium LunarLander-v3: headless verification example

This example reruns the **stock Farama and random baselines** on 32 development resets, with no board, Forge installer, or rendering. It is not a rerun of the Forge finalist or its hidden-at-training final panel. See the [model build report](../../benchmarks/gymnasium-lunarlander-v3.md) for the full comparison and limitations.

## Run the baseline

From this directory, in a Python 3.12 virtual environment:

```text
python -m pip install -r requirements.txt
python stock_smoke.py
```

The reference Windows run produced stock 254.79 (30/32 ≥200) and random −175.20 (0/32 ≥200). Numerical returns may differ by platform or Box2D build. Record the platform and dependency versions rather than comparing unlike environments as exact matches.

## Audit the reported results

[Paired episode results](paired-results.csv) include the ordered reset IDs, returns and outcomes of all four headline controllers. Returns are rounded to six decimals; they are sufficient to reproduce the displayed precision. There is one row per reset. Compute per-controller means and failures (any outcome other than rest), then bootstrap differences by resampling entire rows together. This audits the published arithmetic, not the execution that generated it.

## Independent policy reproduction checklist

1. Use the pinned environment and stock discrete, wind-off settings. Check the smoke baseline.
2. Record approved frozen evaluator and comparator identities and verify their checksums. The Forge evaluator and private build inputs are **not** part of this example.
3. Run every frozen policy on the same ordered 1,024 resets with no retuning. Record every return, outcome, and step count, including timeouts.
4. Report any differences and exact dependency/platform versions. For a separate generalization check, choose new resets after receiving the locked policies and publish that panel independently. A posted rerun is not Farama endorsement.
