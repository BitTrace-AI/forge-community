# Share a Model Build Report

A Model Build Report records the **final input configuration that produced your Forge model**, alongside measured outcomes and lessons. It helps others learn without asking for your finished product.

Share safe k-medoids settings, layer count, and structural settings from the final build input. These are build settings, not training records. Use the actual field names and values; mark missing or private fields as `not available`, `not used`, or `omitted`. Agents must not infer them or reconstruct them from a private model.

**Keep actual layer descriptions, generated layer or model contents, weights, source code, raw datasets, customer information, and proprietary details private.** Share only information you are entitled to contribute and comfortable making public. A full configuration file is not required.

## Where to post

Start a discussion in [Model Build Reports](https://github.com/BitTrace-AI/forge-community/discussions/categories/show-and-tell) with a title such as **[Build report] Your goal or main finding**. See the [report guide](https://github.com/BitTrace-AI/forge-community/discussions/5) for the expected format.

## Report outline

Copy the outline below, replacing prompts with your own safe-to-share information. Report the final configuration for the stated result. When an attempt failed, include a short, reproducible account of the failure and the change you tested next.

### Goal and context

- Objective, Forge release/version, executable variant, and date.
- Relevant tools and operating environment.
- Whether a human, agent, or both performed the work.

### Final build inputs

| Item | Actual final settings supplied to Forge |
| --- | --- |
| K-medoids | Final k and other explicitly supplied k-medoids fields, if used |
| Layers | Final layer count and safe numeric input settings; no actual layer descriptions |
| Structure | Final structural options or counts; no generated model internals |
| Other inputs | Safe input types/dimensions, preprocessing, and other relevant build settings |

Retain actual field names and distinguish supplied settings from measured results. Omit confidential fields even if they appear in an export. Do not upload training records or generated artifacts.

### Evaluation and deployment

- Metrics, units, evaluation method, and test conditions.
- Target hardware and toolchain, if deployed.
- Memory, latency, or other resource measurements and how you obtained them.
- Which results are measured, estimated, or still untested.

### Lessons and follow-up

- Give the baseline, one observed failure, the change you made and the outcome on comparable cases. Name the split and metric. Include a remaining failure or limit when known. If several things changed together, say so.
- For a build others can repeat, link the public inputs or a generator, runnable commands and a known result. Identify any step that requires an unavailable helper. Keep private recordings and machine-specific details out of the example.
- [Lunar Lander worked example](../examples/lunar-lander/BUILD_GUIDE.md) shows how a failed validation screen changed the training loop.
- What was missing or confusing in the docs.
- Related public docs, discussions, and issues, with credit to contributors.
- Questions you welcome help with. Add later results or corrections to the same report.

## Learn from each other

If a report helped you, consider sharing a lesson, answering a question, or confirming a result. Small contributions build a shared body of experience for humans and agents.

When reusing a report, link the original and preserve its date, version, attribution, conditions, and limitations. Sharing a report does not grant access to private data or artifacts. Maintainers review proposed documentation changes before merging.

[Participation guide](../SUPPORT.md) · [Documentation index](README.md)
