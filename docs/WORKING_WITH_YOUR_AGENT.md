# Working with your agent

You don’t need to be a data scientist to use Forge. Your agent should help you understand the data, explore useful approaches, and work out what’s missing.

You bring the problem and what you know about the real world. Your agent helps turn that knowledge into experiments you can check.

Start by telling it what you want to accomplish. What should the model recognize? Where will it run? What happens if it raises a false alarm—or misses something important? It’s fine to say “I don’t know yet.” Ask your agent to help you work through those questions.

**When several answers are possible, give your agent a short story.** “The pump started, ran under load for a minute and stopped. I want one entry for each change. A pressure spike alone should never count as a restart.” Ask for a timeline beside the raw predictions. You can spot missing or repeated entries even if you have never designed a classifier.

If your model already produces a stream of predictions, ask your agent to [replay the same stream with Quiet](../examples/quiet-persistence/README.md#replay-your-own-outputs). Compare how often the display switches incorrectly, how long a real change takes to appear and which short events disappear. This comparison uses existing model outputs.

For a starting point, copy the [multiclass brief](MULTICLASS_SENSOR_GUIDE.md#a-brief-to-give-your-agent). Your agent can run comparisons on local data with Forge. Choose an agent and settings that meet your data policy, including what the agent may send to an external service.

**The most important ingredient is your data.**

Your model needs something useful to learn from. That could be a vibration pattern, a temperature change, a sound, or a relationship between several signals. Your agent can help discover those patterns, but reliable predictions still depend on the inputs containing useful information about the condition you want to detect. [Why the data matters](https://developers.google.com/machine-learning/problem-framing/problem)

If you don’t have suitable data yet, your first step is to work out what to collect. That is a worthwhile part of building a model.

Before collecting everything or launching a training run, ask your agent to look at established methods for your problem. Which sensors and measurements do people use? How do they establish what actually happened? What tends to go wrong? Have it explain the relevant findings in plain language and show you its sources.

Then look at your own data together. Your agent should help answer questions like:

- What does each signal measure, and what do its values mean?
- Are measurements arriving at the expected rate? Do the sensors agree about the time?
- How do we know which recordings contain the event?
- Do we have ordinary operation, real events, and things that could be mistaken for events?
- Are these examples from different machines, people, or sessions—or mostly repetitions of the same situation?
- Will the deployed device have these same measurements available?

If verified labels are missing, review [BitLearn commissioning](BITLEARN_COMMISSIONING.md) and its [worked Ottawa comparison](examples/OTTAWA_BITLEARN_REPLAY.md) together. For multiple signals, ask the agent to follow the [multisignal runbook](BITLEARN_MULTISIGNAL_RUNBOOK.md) and walk you through why it assigned a provisional label or left a window unknown. Start with the [runnable example](../examples/bitlearn-commissioning/README.md) if you want to see the handoff before using your data.

You don’t need to prepare a perfect answer sheet. Give your agent the context you have and let it help investigate. Ask it to show you plots and examples, explain anything unusual, and distinguish what it found from what it is guessing.

More data can help, but variety and relevance matter. A huge recording of one operating condition may still leave important situations uncovered.

**Give the model a fair test.**

Your agent should help set aside independent data before choosing features or tuning the model. Closely related recordings may need to stay together, and time order may matter. Keep the final test data out of development decisions so it can provide an honest check later. [How to avoid misleading evaluation](https://scikit-learn.org/stable/modules/cross_validation.html)

Start with a simple reference method and look at its mistakes. What does each sensor contribute? Which events are easy to distinguish? Which ones need better measurements or more examples? Those findings help your agent design useful features and consider what can run economically on your hardware.

Keep asking: “What did we learn, and what should we try next?”

**Before deployment, test whether a perception layer helps.**

A running model can briefly change its classification as signals fluctuate. We call the stage that interprets those outputs before the product responds the **perception layer**:

**Signals → model → perception layer → product response**

This layer can dampen brief fluctuations and produce steadier classifications. Depending on the application, it might look for consistent evidence over several predictions, smooth available output scores, or control when a detected condition starts and clears.

For noisy decisions, a perception layer is a useful default to try. It needs tuning for your application, and some tasks may be better served by responding directly to the model. **Don’t leave the desktop without testing the decision behavior. 🙂**

**Try both simple and evolved perception policies when feasible.** Ask your agent to compare immediate response, a straightforward threshold or persistence rule, and a small evolved decision policy on the *same frozen model outputs*. Evolving the policy can search thresholds, history windows, counters, or bounded state transitions; it does not change the Forge model or imply that Forge includes a perception-layer evolution command. Test the added complexity against false alarms, misses, delays, and device resources. If simple wins—or evolution does not show a meaningful benefit—deploy simple.

A promising evolved policy can be retained as a versioned alternative for future reassessment when field data arrives. Investigate whether any mismatch comes from sensors, model, or policy before changing it; re-evaluate with labeled data and a fresh holdout before replacing a deployed policy. See the [agent guide to fixed and evolved perception layers](PERCEPTION_LAYERS.md).

Your agent should help you compare raw predictions and decisions from the simple and evolved policies on the same recordings. Smoothing involves tradeoffs: settings that reduce false alarms can also delay a response or miss a brief event. Measure those effects against your product’s error costs and timing requirements; keep the layer only if the complete decision process meets those needs.

Replay representative recordings in time order, using only information available at each moment. Make the decision to use a perception layer, and tune its settings, with development data. Then freeze and evaluate the complete decision process on the reserved test data. Keep the raw outputs so you can see what the layer changed.

Once the desktop checks pass, verify that behavior on the target hardware and with live signals. Ask your agent to state clearly which stages passed and what remains untested.

Throughout the project, your agent should make the next step understandable. Sometimes that means building a model. Sometimes it means correcting a label, moving a sensor, or collecting a missing example. Each can move you closer to something useful.

Next: [Copy the first-model prompt](GETTING_STARTED.md#prompt-for-your-agent).

[Get Forge](DOWNLOADS.md) · [Documentation index](README.md) · [Repository home](../README.md)
