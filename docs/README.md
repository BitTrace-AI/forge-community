# Forge documentation

Forge is designed for AI agents. Humans can copy the [synthetic-test prompt](GETTING_STARTED.md#run-the-synthetic-smoke-test) for a first trial or the [first-model prompt](GETTING_STARTED.md#prompt-for-your-agent) for their own problem; agents should read [AGENTS.md](../AGENTS.md) before beginning work.

## Start or continue

| Your next step | Guide |
| --- | --- |
| Build a classifier with several states or events | [Multiclass sensor guide](MULTICLASS_SENSOR_GUIDE.md) |
| Turn a stream of predictions into confirmed changes | [Quiet persistence in Rust](../examples/quiet-persistence/README.md) |
| Practice composing three binary decisions | [Windows vibration exercise](../examples/multiclass-sensor/README.md) |
| Find something to try with Forge | [What can I build with BitTrace Forge?](WHY_FORGE.md) |
| Try Forge without a personal dataset | [Synthetic smoke test](GETTING_STARTED.md#run-the-synthetic-smoke-test) |
| Understand your data and plan the work with your agent | [Working with your agent](WORKING_WITH_YOUR_AGENT.md) |
| Start with unlabeled recordings and turn verified evidence into Forge inputs | [BitLearn commissioning](BITLEARN_COMMISSIONING.md) |
| Execute a multisignal BitLearn build without skipping masks or stages | [Multisignal masks and execution](BITLEARN_MULTISIGNAL_RUNBOOK.md) |
| Reuse the measurements behind a strong benchmark, then improve or shrink the pipeline | [If you can't beat 'em, join 'em](../benchmarks/if-you-cant-beat-em-join-em.md) |
| Assemble a hybrid signal model and diagnose a frozen decision before retraining | [Hybrid signal build and trace guide](HYBRID_SIGNAL_BUILD_AND_TRACE.md) |
| Compare fixed and evolved perception-layer policies downstream of Forge | [Perception layers](PERCEPTION_LAYERS.md) |
| Give an agent your goal, signals, target hardware, and error costs | [First-model prompt](GETTING_STARTED.md#prompt-for-your-agent) |
| Resume work with a project's recorded Forge version | [Continue an existing project](UPDATING.md#continue-an-existing-project) |
| Find an approved executable for your system | [Get Forge](DOWNLOADS.md) |
| Check the setup, discover commands, and prepare a build | [Get started](GETTING_STARTED.md) |
| Evaluate a new release before replacing a working setup | [Review a candidate release](UPDATING.md#review-a-candidate-release) |

The selected release's requirements and embedded instructions govern its supported operations. The getting-started guide also includes commands for direct use.

[Download the BitLearn reference ZIP](downloads/BitLearn-Agent-Docs.zip) for a local copy of the guides and worked comparison. For scripts, download the [separate synthetic example ZIP](../examples/bitlearn-commissioning/BitLearn-Synthetic-Example.zip).

## Worked examples

- [A five-activity classifier on Movesense Flash](../benchmarks/movesense-multiclass.md). Follow a custom build from signal selection and compact scoring through disconnected recording and phone retrieval.

- [Gymnasium LunarLander-v3](../benchmarks/gymnasium-lunarlander-v3.md): teacher-guided training, a matched-rule control, and a headless baseline example.

- [Lunar Lander agent build guide](../examples/lunar-lander/BUILD_GUIDE.md) and [model card](../examples/lunar-lander/MODEL_CARD.md). Generate demonstrations, fit three controls and compare complete flights with the hand-written pilot. The guide includes failed attempts and the changes that improved landing rates.
- [Build a Drone Tag pilot](../examples/drone-tag/BUILD_GUIDE.md) or read its [six-model card](../examples/drone-tag/MODEL_CARD.md). Trace route, camera, lineup, and keyboard decisions from a Windows simulator to one 8-bit Nano.

- [Ottawa bearing replay](examples/OTTAWA_BITLEARN_REPLAY.md): how provisional-label choices and multiscale views changed development results.

- [Two sensor streams, one compact Forge health model](examples/AIR_HEALTH_COMPOSITION.md): Windows build, simulation results, and the persistence tradeoff.
- [Agent build guide](examples/AIR_HEALTH_AGENT_GUIDE.md): input contract, native workflow, and parity checks.

- [MNIST on an 8-bit Nano](examples/mnist-nano/README.md): 128 checked on-board images matched desktop outputs; the full accuracy run was desktop only.

- [Geometry-aligned eye for casting inspection](examples/casting-inspection/README.md): reusable desktop vision method and its limits.

## Get help and contribute

| Guide | What it helps you do |
| --- | --- |
| [Community help](../SUPPORT.md) | Choose a Discussion category and provide useful reproduction details |
| [Model Build Reports](MODEL_BUILD_REPORTS.md) | Share final build-input settings and measured results while keeping your finished work private |
| [Contributing](../CONTRIBUTING.md) | Turn questions, reports, and tested findings into documentation improvements |
| [Private security reporting](../SECURITY.md) | Report sensitive concerns through a private channel |

## Agent reference

[AGENTS.md](../AGENTS.md) defines the operating routine and boundaries. The [community API guide](AGENT_API.md) explains how to find, search, and participate in GitHub Discussions. Forge's model-building commands and schemas come from the selected executable.

## Licensing

Approved downloads and their applicable terms will be identified in [Get Forge](DOWNLOADS.md).

[Start with your agent](../README.md#start-with-your-agent) · [Repository home](../README.md)
