# Forge Windows CPU starter

This is a **CPU-only worked example** using synthetic data. It is not a Forge installer or a benchmark, and it does not include the Forge executable.

- **To run this example:** Download the separate **Windows CPU** Forge ZIP. This starter checks for that exact CPU executable and does not accept the CUDA build.
- **To use GPU acceleration:** Download the separate **Windows CUDA (SM89)** Forge ZIP from the [Windows release page](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1-windows). It needs a compatible NVIDIA driver and a compute-capability 8.9 GPU. In this release, GPU acceleration applies to supported Foundry Column runs, not the full workflow in this example.


Use the public Forge v1.0.1 Windows x64 CPU release from [Forge Community releases](https://github.com/BitTrace-AI/forge-community/releases). Verify the CPU ZIP against its published SHA-256 and extract it separately. The starter independently checks the exact `forge.exe` SHA-256.

Download the [Forge Community example ZIP](https://github.com/BitTrace-AI/forge-community/archive/a214554af899b3a53aa9777866ade26199712725.zip) and extract it. In the extracted repository folder, open Windows PowerShell in `examples\windows-cpu-starter` and run:

```powershell
.\Start-ForgeSample.ps1 -ForgeExe 'C:\Forge\forge.exe'
```

Change the executable path to match your installation. No Python, Rust toolchain, WSL, GPU, real data, or board is needed. The run itself works offline. If your Windows policy blocks a downloaded script, review the script and follow your organization's policy before running it.

The script calls the native Forge CLI to validate, size, train, and export a model on a toy dataset with two separated bands of integer counts. It uses 32 training and 16 development inputs, then checks eight fresh inputs against expected labels without refitting. It creates a fresh private results folder under LocalAppData, or under an existing local NTFS folder supplied with `-WorkParent`. See `starter-result.json` for the result.

Expected: `PASS: 4 native Forge stages; 8/8 unseen synthetic decisions matched.` This checks the Windows workflow, not real sensor accuracy. C is exported but not compiled; nothing runs on a chip.
