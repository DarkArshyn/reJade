# Actor evaluation and transition history

## Static observations at d4dc0d97

Vertex preparation and reflection UV generation can request poses at the
same time. With an active step clock, `Actor::evaluated_world` returns the
movement pose immediately. Otherwise the sheath controller can save its
last whole 125 Hz step. Fractional integration uses a local copy.

With transition words loaded, this latter evaluation path also saves
the resulting world matrices in `step.seed` before render placement.
An initial Prince transition reads the saved pose without consuming it,
falling back to clip locals when no pose is available. Disabling active
movement clears its clock and sheath checkpoint but retains the saved pose.

## Windows x86_64 experiments

A temporary CPU probe compared independent actors across 23 schedules.
In the full Prince package, omitting a pre-start evaluation or changing
its last timestamp changed early movement matrices. Repeating the same
time produced matching samples. Later samples agreed through a turn,
interruption and release while saved poses still differed. Disabling
and restarting movement exposed the difference again.

## Permanent regression coverage

* `fractional_sheath_queries_preserve_whole_steps` uses synthetic data.
  Queries at 9.003 and 9.005 seconds share index 1125 and all nine state
  components while yielding different matrices. The test repeats a query,
  seeks back from 11 seconds and checks invalidation on reload.
* `initial_blend_uses_last_evaluated_pose` compares six histories, including
  no evaluation, repeated timestamps and both orders of 1 and 2 seconds.
  It also checks the saved matrices before and after the first command
  and active evaluation.
* `converged_movement_retains_pose_history_across_reset` compares starts,
  samples after 120 commands and restarts with and without a fresh evaluation.

The last two tests use independently loaded Blend scenes and direct actor
commands, omitting the full turn sequence. See the [private matrix](../validation-inventory.md#ignored-rust-matrix).
All three compare floating-point bits within the current host.

## Limits

These tests describe selected reJade paths in the current diagnostic
controller. They establish neither general idempotence nor original engine
parity. The Prince transition results do not define a contract for other
Jade games. No pixel or collision comparisons were made. Native Manjaro
and macOS runs for these cases are deferred.
