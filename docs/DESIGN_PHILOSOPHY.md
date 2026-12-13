# The BitTrace Forge Design Philosophy

Start with the job the device has to do. What can it observe? What decision should it make? What happens if it gets that decision wrong or makes it too late? Answer those questions before choosing a model or a chip.

**Keep the model’s job small.** Let ordinary code handle what it can: timing, bookkeeping, hard limits and straightforward rules. Use learning where the relationship between the measurements and the decision is hard to write down. Sometimes several small models with distinct jobs work better than one model trying to do everything. Test the combination before deciding whether the extra parts earn their keep.

**Use what already works.** Start with the current practice or a credible simple rule. If it solves the job within budget, keep it. If it works but doesn’t fit, find out what makes it useful. Borrow its measurements, learn from its decisions, or use it as a loose teacher. Give Forge other plausible clues too. A student can disagree with its teacher; independent evidence tells us whether that disagreement helped.

**Bring more clues than you expect to use.** Look across signals, time segments and ways of representing the same event. Treat your favorite explanation as a candidate, not the answer. If labels are incomplete, keep what you know, what you suspect and what you don’t know separate. A model finding a pattern doesn’t tell you what the pattern means.

**Give evolution a real chance.** A smoke test tells you the tools work. To judge a model, run broad randomized searches across multiple seeds and give promising candidates enough population and generations to evolve. If the result falls short, look at the misses and try something meaningfully different. Stop when improvements stop mattering, the budget runs out, or the evidence can’t answer the question. Keep the final test out of those decisions.

**Make decisions you can replay and inspect.** With a frozen model, the same prepared inputs and initial state let you reproduce a decision rather than chase a moving result. Use the stages your build exposes to see what evidence enters the model, what survives selection, and what reaches the final score. For example, if two vibration windows look different at the inputs but produce the same retained bits, investigate what was discarded before widening the search. If the desktop and exported C disagree on the same prepared input, find the first mismatch before changing the model. A repeatable answer can still be wrong; the benefit is knowing where to investigate and being able to check the fix.

**Separate what the model sees from what it accepts.** A class can rank first without having enough evidence to act on. Keep useful signal views separate long enough to test them, but do not assume an extra Head helps merely because it changes some bits. Compare one layer at a time, and trace a frozen error from input to signed score and then through the acceptance rule. The [hybrid signal build and trace guide](HYBRID_SIGNAL_BUILD_AND_TRACE.md) shows how to do both.

**Judge the whole job on the hardware that has to do it.** Copying recorded actions is useful for debugging; scoring complete runs tests whether a controller can do the job. Matching the desktop proves the export behaves the same on the tested inputs; it doesn’t prove the device can keep up. Measure acquisition, preprocessing, memory, timing and inference together. A slightly lower score can be the better choice if it meets the requirements on the hardware you can ship. If nothing qualifies, say so.

**Use Rust by default for new project code.** We prefer native Rust for demo apps, host tools and integrations we own. The target still makes the rules: keep the supported Forge export, use the SDK's required language, and keep scripts or simulator dependencies off the device unless the deployment calls for them. A working C interface is a good boundary, not a reason to rewrite it.

The [agent instructions](../AGENTS.md) and [decision graph](agent/build-decision-graph.json) make the repeatable parts explicit. The [build reports](../benchmarks/README.md) show the experiments that taught us where judgment still matters.
