# CPU actor preparation

## Boundary

The Windows comparison used 903a6b6 as its baseline. In jade-assets,
`Scene::prepare_actor` borrows the scene and returns a `PreparedActor`
with two owned vectors. It requests camera position only for an actor,
then requests reflection axes only for an actor with a reflection range.
The renderer supplies both inputs lazily. Scene camera fallback stays
in the presenter. Missing lighting still lets the reflection routine
return before evaluating another pose.

## Ordering

`Presenter::draw` calls the CPU operation after its size check, any
required recreation, actor clock sample and optional capture activation.
It still samples the effect clock before actor preparation and advances
effects afterwards. Fence wait, acquisition, mapped writes and submission
remain downstream. The scene still belongs to the presenter.

Vertex and reflection preparation retain independent pose requests.
[Evaluation history](2026-12-15-actor-evaluation.md) can affect a later
Prince transition. A failed acquisition does not undo that history.

## Windows evidence

A synthetic default test checks lazy view inputs and empty, unlit and lit
outputs without a window or Vulkan. Separate CPU runs compared 14 schedules
of eight attempts each, with two repetitions per implementation. Each run
covered 109 preparations and 162 pose evaluations. The ordered 818,307
vertex records and 12,627 reflection UV records per run matched bit for bit,
including indices and optional colors. Matrices, recorded controller state
and following command results also matched.

Fixed-time, scene-camera Vulkan captures matched at 800 by 600 pixels.
A separate menu smoke exercised moving inputs without claiming pixel
equivalence across different cameras. A controlled comparison skipped
preparation, substituted an out-of-date acquisition and checked recovery.
The substitution does not establish a driver failure.

## Limits

These results concern the current reJade preview on Windows x86_64.
They establish neither a universal Jade update order nor a standalone
simulation session. Native Manjaro and macOS validation is deferred.
