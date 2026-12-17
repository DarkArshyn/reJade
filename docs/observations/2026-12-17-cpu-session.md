# CPU session and presentation attempts (2026-12-17)

## Scope

At `a184da8` the viewer handed its prepared scene to the Vulkan presenter.
Actor projection and preparation already worked without a device, but
advancing the rest of the scene required entering the presentation path.
This change lets a CPU caller run the same sequence without a window.
It does not implement native archive loading or a complete game loop.

## Ownership and lifetime

| Data or operation | Before | Now |
| --- | --- | --- |
| Package and optional menu setup | Viewer | Viewer, before moving the scene into a session |
| Static CPU data and live actor/effect state | Presenter owned the scene | Viewer owns one [Session](../../engine/crates/jade-assets/src/session.rs) with an optional scene |
| Camera activation, movement and pose requests | Presenter delegated to the actor and scene | Session delegates to the same implementations |
| Effect time history and progression | Presenter | Session, once per admitted attempt |
| Menu, preferences, events and command delta | Viewer | [Viewer](../../engine/apps/jade-viewer/src/main.rs) |
| Swapchain, device resources, material clock and transfers | Presenter | [Presenter](../../engine/crates/jade-render-vulkan/src/window.rs) |

`Session::new` takes ownership. Rebuilding the swapchain borrows the scene
and preserves the simulation. A filter change invalidates presentation
resources only when the setting changes. No hot scene switch was added.
A caller can start fresh with a newly loaded scene and a new session.
`PreparedFrame` owns the `PreparedActor` vectors and borrows the updated
scene for effect reads. This borrow prevents another mutable preparation
while the output is in use. Shared actor methods can still mutate history.

## Order and failure paths

1. Menu camera state can change idle playback. The viewer sends movement
   through `Session::prince_step` before checking drawable size. This keeps
   the existing [camera projection](2026-12-15-camera-relative-movement.md).
2. `Presenter::begin` skips zero size and recreates dirty resources before
   returning a drawable. Neither a skip nor failed recreation prepares a pose.
3. Sample the effect instant and then actor seconds. The viewer supplies
   these, capture settings, light mode and optional unpacked camera in
   `Attempt`. Without a menu view, actor preparation uses the scene camera.
4. `Session::prepare` applies any idle capture override, then calls
   [Scene::prepare_actor](2026-12-16-actor-preparation.md). Position is
   needed only with an actor, reflection axes only with a reflection pass.
   Vertex and reflection requests remain separate because
   [pose evaluation can write history](2026-12-15-actor-evaluation.md).
5. Store the sampled instant after pose work. Live deltas start absent,
   then clamp to 0.001–0.1 seconds. Fixed capture supplies one initial
   step. Advance palms, curtains, rain, splashes, birds, pollen, fog and
   flight in order. The middle four particle groups still receive zero
   when a step is absent. Only live pollen and fog use frame advancement.
   Menu right and negated up supply billboard axes.
6. `Presenter::draw` waits for the fence and acquires an image. An
   out-of-date acquisition leaves CPU mutations intact and returns false.
   Material time is sampled separately during recording. Out-of-date
   presentation marks the swapchain dirty and can return true. A true
   return increments a software counter, without proving physical display.

## Windows evidence and limits

The locked dependency tree for `jade-assets` contained only that crate.
A synthetic session test checked repeated live and fixed samples, palm
motion and lit actor output. A private Blend test compared actor output
and saved poses with a separately loaded actor across commands.
See the [inventory](../validation-inventory.md#ignored-rust-matrix).

Private same-host probes compared the previous CPU block with the session
over 14 sequences of eight commands, including three skipped preparations.
All 109 preparation records matched byte for byte, including 818,307
vertex records, 12,627 reflection UV records, pose history and sampled
effect state. These probes sample particle state rather than every particle.
Four fixed-time 800×600 captures matched across the two builds. Panel,
scene and menu smoke runs exercised resizing. A separate controlled
five-attempt run produced true, false, false, true, true on both builds.
Zero size and acquisition failure were injected. The presentation error
was substituted after a successful driver call, not observed in the driver.

The Windows workspace passed 101 default and 37 individually selected
private tests. Strict Clippy still failed with 17 pre-existing diagnostics.
Native Manjaro and Apple Silicon macOS replays remain pending. The results
do not establish cross-host bit identity, original game fidelity or a
presentation-independent scheduling policy.
