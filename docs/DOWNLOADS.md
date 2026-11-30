# Get Forge

Have your coding agent use this guide to select an approved Forge package and check compatibility. Choose the [synthetic-test prompt](GETTING_STARTED.md#run-the-synthetic-smoke-test) to try Forge without your own data, or the [first-model prompt](GETTING_STARTED.md#prompt-for-your-agent) for a real problem. The same package can also be used directly; a source checkout is not required.

Start at the [Forge v1.0.1 release page](https://github.com/BitTrace-AI/forge-community/releases/tag/v1.0.1). Review and retain its applicable terms before downloading. While the repository is private, sign in with repository access. Do not substitute a source archive or an unapproved build.

## Where to download

Find approved Forge packages on the [Releases page](https://github.com/BitTrace-AI/forge-community/releases). Each release identifies its version, supported system, executable package, checksum, and getting-started instructions.

Only executable packages listed in Releases are approved downloads. If no executable package is listed, none is available there; a source archive or development file is not a substitute.

Choose the packaged Forge asset under **Assets**. GitHub's automatically generated **Source code** ZIP and tar.gz files contain this community repository's documentation, not the Forge executable.

## Choose a compatible package

The [portable quickstart](GETTING_STARTED.md) covers **Linux x86-64**, including a compatible Linux environment under WSL on Windows. It is not a native Windows `.exe` or a macOS build. The Linux package described in that guide requires **GLIBC 2.39 or newer**. Check the release notes for the exact host requirements of the version you choose.

Start with `forge-cpu`. CPU operation does not require a GPU, Python, Node, Rust, or a source checkout. If you choose the optional CUDA package, its use additionally requires compatible NVIDIA hardware, drivers, and the host libraries specified in that release. CUDA is optional; supported operations must be discovered from the chosen executable.

**Optional NVIDIA GPU ZIP.** If the selected release supplies a CUDA package, check its supported GPU, architecture, host and driver requirements. The GPU package does not automatically switch an explicit GPU request to CPU. To verify actual GPU execution when supported, follow the [first GPU run guide](GPU_FIRST_RUN.md).

## After downloading

1. Check the archive's SHA-256 against the value on the approved release page.
2. Extract it with `unzip` to preserve executable permissions, then check its included file checksums.
3. Follow [Get started](GETTING_STARTED.md) from the extracted package directory, then try the [synthetic smoke test](GETTING_STARTED.md#run-the-synthetic-smoke-test) if your package includes it.
4. Keep the version and package checksum with your project so you and others can reproduce the setup.

Keep your datasets, build requests, and model outputs in your own workspace, separate from the extracted package. Your final model, data, and source code do not need to be uploaded to the community board.

## Updates and help

Use an approved stable release for regular project work when one is available. Use a labeled beta for an authorized evaluation, not as a silent substitute for a stable release. Keep an existing project on its recorded version until you intentionally test an upgrade.

Already using Forge? [Continue the existing project](UPDATING.md#continue-an-existing-project) with its recorded version, or [evaluate an update](UPDATING.md#review-a-candidate-release) before replacing it.

If a download or startup step fails, search [Discussions](https://github.com/BitTrace-AI/forge-community/discussions) or ask a question with your release version, operating environment, and a short sanitized error message. Report reproducible defects in [Q&A / Troubleshooting](../SUPPORT.md); maintainers create tracking Issues when needed.

[Get started](GETTING_STARTED.md) · [Start with your agent](../README.md#start-with-your-agent) · [Documentation index](README.md) · [Community help](../SUPPORT.md)
