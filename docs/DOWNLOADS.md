# Get Forge

Have your coding agent use this guide to select an approved Forge package and check compatibility. Choose your host below, then try its synthetic example before starting a project with real data. The same package can also be used directly; a source checkout is not required.

Review and retain the applicable terms on the release page before downloading. The release assets are public; no GitHub sign-in or token is required.

## Where to download

Find approved Forge packages on the [Releases page](https://github.com/BitTrace-AI/forge-community/releases). Each release identifies its version, supported system, executable package, checksum, and getting-started instructions.

Only executable packages listed in Releases are approved downloads. If no executable package is listed, none is available there; a source archive or development file is not a substitute.

Choose the packaged Forge asset under **Assets**. GitHub's automatically generated **Source code** ZIP and tar.gz files contain this community repository's documentation, not the Forge executable.

## Choose a compatible package

| Development host | Release | Start with |
| --- | --- | --- |
| Linux x86-64 | [v1.0.1](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1) | Linux CPU ZIP; glibc 2.39 or newer. This is also the package for a compatible Linux environment under WSL. |
| Windows 11 x64 | [v1.0.1-windows](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1-windows) | Native Windows CPU ZIP; no WSL or NVIDIA driver required. |

There is no native macOS package in these releases. For an existing project, use its recorded version instead of switching packages automatically. The CPU packages do not require Python, Node, Rust, a GPU, or a source checkout.

**Optional NVIDIA GPU acceleration.** Download the separate CUDA ZIP for your host only if you have a compatible NVIDIA driver and a GPU with compute capability 8.9 (SM89). Linux also requires glibc 2.39 or newer. On Windows, GPU acceleration is limited to explicit serial compact Foundry Column runs, not LESO, ESO, or the full workflow. Explicit GPU requests do not automatically fall back to CPU. Check the release notes and the executable's `capabilities` before selecting a workflow.

## After downloading

1. Verify the executable ZIP against its matching `.zip.sha256` file from the official release before extracting. Stop if the hashes differ.
2. **Windows:** Use PowerShell's `Get-FileHash -Algorithm SHA256` on the ZIP to compare the hash. Extract it, open PowerShell in the folder containing the executable, and run `.\forge.exe --help`. The executables are not Authenticode-signed. Leave Windows security protections enabled. If Windows or your organization's security policy blocks the executable, stop and consult your administrator or [Forge Community support](../SUPPORT.md). A matching checksum confirms the ZIP matches the published hash; it is not a publisher signature. For a first CPU run, follow the [Windows CPU starter](../examples/windows-cpu-starter/README.md). The starter is a separate worked example, not the Forge download or a CUDA test.
3. **Linux:** Extract with `unzip` to preserve executable permissions, then run `sha256sum -c SHA256SUMS` in the extracted directory. Follow the [Linux quickstart](GETTING_STARTED.md) or, for the optional CUDA package, the [first GPU run guide](GPU_FIRST_RUN.md).
4. Keep the release tag and package checksum with your project.

Keep your datasets, build requests, and model outputs in your own workspace, separate from the extracted package. Your final model, data, and source code do not need to be uploaded to the community board.

## Updates and help

Use an approved stable release for regular project work when one is available. Use a labeled beta for an authorized evaluation, not as a silent substitute for a stable release. Keep an existing project on its recorded version until you intentionally test an upgrade.

Already using Forge? [Continue the existing project](UPDATING.md#continue-an-existing-project) with its recorded version, or [evaluate an update](UPDATING.md#review-a-candidate-release) before replacing it.

If a download or startup step fails, search [Discussions](https://github.com/BitTrace-AI/forge-community/discussions) or ask a question with your release version, operating environment, and a short sanitized error message. Report reproducible defects in [Q&A / Troubleshooting](../SUPPORT.md); maintainers create tracking Issues when needed.

[Get started](GETTING_STARTED.md) · [Start with your agent](../README.md#start-with-your-agent) · [Documentation index](README.md) · [Community help](../SUPPORT.md)
