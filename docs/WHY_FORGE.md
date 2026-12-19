# What can I build with BitTrace Forge?

**Small chips can make smart decisions.** Whether you're upgrading an existing board or designing a new product around a low-cost microcontroller, Forge helps you build compact models that run on ordinary chips without a dedicated AI accelerator. Spot a change in a pressure signal, recognize a motion event, or flag a casting for a second look. Pick one job and let your coding agent help you build it.

## Try it your way

- **Kick the tires.** Run the [quick demo](GETTING_STARTED.md#run-the-synthetic-smoke-test) with sample inputs. No dataset or board needed.
- **Bring a recording.** Give your agent [one decision to test](GETTING_STARTED.md#prompt-for-your-agent). Start on your computer and see how Forge does alongside your current rule.
- **Bring a board.** Tell your agent what chip you're using. Once you have a model you like, try the exported C and see how much flash, RAM, and time it uses on that chip.

[Get Forge](DOWNLOADS.md) · [Build your first model](GETTING_STARTED.md#prompt-for-your-agent)

## Why start with Forge?

On an existing product, see what the current board can do before redesigning it. On a new product, try the model on a smaller, lower-cost chip before committing to pricier hardware. Your agent can help you turn sensor readings into model inputs, compare the model with a simple rule, and measure what it takes to run on your target. Look at the misses and false alarms side by side. That's a useful result even if the rule turns out to be all you need.

You can also check that the exported model makes the same decisions as the desktop model on the same inputs. That's what deterministic inference buys you: a concrete check you can run before taking the model into the field.

## Why use a coding agent?

An engineer who knows which errors matter can direct a build without choosing every model setting. Your agent can investigate a hard pair, measure the cost of another check, then show which mistakes it fixed and which it introduced. In the [Movesense demonstration](../benchmarks/movesense-multiclass.md), inspecting the scoring tables freed enough space for two extra checks. Try the [multiclass workflow](MULTICLASS_SENSOR_GUIDE.md) on your own measurements.

## Borrow an idea from a build

- [Handwritten digits on an 8-bit Nano](examples/mnist-nano/README.md). The Nano matched the desktop decisions on all 128 images checked on the board. The report shows how we built the image pipeline and checked the export.
- [A compound eye for casting inspection](examples/casting-inspection/README.md). Align the part, use filters to make small features easier to see, and let Forge learn which features matter. Try that same pattern on another part or image problem.
- [Two sensor streams, one health model](examples/AIR_HEALTH_AGENT_GUIDE.md). See how to turn two streams into inputs for a small model and verify that the export behaves as expected.
