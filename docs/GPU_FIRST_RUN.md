# First GPU run: synthetic resident CUDA

This optional smoke test builds one tiny Foundry Column from generated synthetic data. The Head runs on CPU; the Column explicitly uses resident `GPU_ONLY`. This is a workflow check, not a speed, accuracy, or production qualification.

## What you need

- After a compatible CUDA release is approved and available, download its ZIP and matching `.sha256` file per [Get Forge](DOWNLOADS.md). Review the terms named in that release. No launch package is available from this staging repository yet.
- Linux x86-64 with glibc 2.39 or newer and a compatible NVIDIA driver, subject to the release’s exact requirements. This workflow is intended for CUDA compute capability 8.9 (`sm_89`). Tested on the GeForce RTX 4090; other compatible GPUs are unverified. The CUDA Toolkit is not required.
- Python 3.9+ for this helper only. Forge itself does not need Python. Use the helper at `docs/forge-gpu-first-run.py` in the extracted package.
- An owner-only workspace on a native Linux filesystem with a new job directory. On WSL, a Windows-mounted drive may not provide owner-only mode or the atomic operations Forge requires. Keep durable files where you choose, but run jobs under an authorized native Linux workspace.

## Run it

From the folder containing the GitHub ZIP and its checksum file:

```sh
ZIP="REPLACE_WITH_APPROVED_CUDA_ARCHIVE.zip"
sha256sum -c "$ZIP.sha256"
```

Stop if the checksum does not match the release. Then extract beside a new test workspace:

```sh
RUN_ROOT="$(mktemp -d "$HOME/forge-gpu-smoke.XXXXXXXX")"
unzip "$ZIP" -d "$RUN_ROOT/package"
(cd "$RUN_ROOT/package" && sha256sum -c SHA256SUMS)
"$RUN_ROOT/package/forge-cuda-sm89" cuda-availability
```

Stop if any package checksum fails. Inspect the availability JSON for `available: true`: the command may exit zero even when no compatible driver or device is available. If GPU is unavailable, use the [CPU smoke test](GETTING_STARTED.md#run-the-synthetic-smoke-test) instead.

```sh
python3 "$RUN_ROOT/package/docs/forge-gpu-first-run.py" "$RUN_ROOT/package" "$RUN_ROOT/gpu-job"
```

The job path must not exist before running. The helper saves request, response, and exit-status evidence there. A successful model run exits zero and records resident GPU launches, GPU-assisted fits, and no fallback. Inspect the receipt; a completed CPU Head or a successful availability check alone does not establish a GPU build. A failed job can consume its claim, so keep that evidence and use a new directory for any retry.

## If context creation fails with code 2

Do not assume GPU memory is full. Reusing the CPU example's 1 GiB **virtual address-space** cap can stop CUDA from creating its worker context even when the availability check passes. The corrected helper gives CUDA space for its virtual mappings while retaining the 1 GiB resident-memory cap and the explicit device-buffer budget. The larger virtual-address allowance does not allocate that amount of RAM or GPU memory.

If your GPU does not have CUDA compute capability 8.9, or the availability check or GPU run fails, use the [CPU download](DOWNLOADS.md) and start a fresh CPU job. There is no automatic fallback from an explicit GPU request.
