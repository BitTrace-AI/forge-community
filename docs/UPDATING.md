# Continue or update a Forge project

Resume a project with the Forge release it was tested with. Evaluating a newer release is a separate step; continuing work does not require an upgrade.

**[Continue the project](#continue-an-existing-project) · [Evaluate an update](#review-a-candidate-release)**

Starting something new? Use [Start with your agent](../README.md#start-with-your-agent).

## Continue an existing project

Check its recorded release tag, package checksum, executable variant, and operating environment. Keep the existing package, input configuration, evaluation method, and results available so you can reproduce the working setup.

If those records are missing, identify what is actually installed before choosing an upgrade. Do not assume that an executable found on the system path is the one previously used.

1. Open the existing workspace and review its latest task notes, final build inputs, results, and unfinished work.
2. Use the recorded executable path and confirm the version and package match the project record. Read that executable's capabilities, workflow instructions, and schemas as described in [Get started](GETTING_STARTED.md).
3. Identify the next task and how you will check the result. Review the intended inputs and resource limits before running a build.
4. Continue within the user's authorization. Save the resulting inputs, measurements, and next steps with the project so another human or agent can resume it.

If the recorded package or inputs are missing, resolve that gap before continuing. Do not silently substitute a newer release or overwrite the last working setup.

## Review a candidate release

1. Read the candidate's [release notes](https://github.com/BitTrace-AI/forge-community/releases), package requirements, changes, and applicable fixed legal terms.
2. Use [Get Forge](DOWNLOADS.md) to choose the correct package and check its checksum. Extract it into a separate versioned directory.
3. Follow [Get started](GETTING_STARTED.md) to inspect that exact executable's capabilities, workflow instructions, and schemas. Do not carry old command flags or request fields forward without checking.
4. Validate a copy of the relevant request against the candidate's documented schema. When an evaluation or build is authorized, compare results using the project's own test conditions, resource limits, and acceptance criteria.
5. After accepting the change, update the project's explicit executable path and recorded version, checksum, inputs, and results. Keep the previous working version available.

Agents must work within the user's authorization. Checking release notes does not authorize a model-building run or a silent upgrade.

## Investigate a regression

Search [Discussions](https://github.com/BitTrace-AI/forge-community/discussions) and [Issues](https://github.com/BitTrace-AI/forge-community/issues). Post a reproducible regression in Q&A / Troubleshooting, including both release versions, the environment, expected and actual behavior, and a minimal shareable reproduction. The [support guide](../SUPPORT.md) explains what to include; maintainers create any tracking Issue.

Keep datasets, model contents, credentials, and customer details private.

[Start with your agent](../README.md#start-with-your-agent) · [Documentation index](README.md) · [Community help](../SUPPORT.md)
