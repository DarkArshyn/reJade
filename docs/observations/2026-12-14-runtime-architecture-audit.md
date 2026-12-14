# Runtime boundaries and cross-title evidence — 2026-12-14

Status: static audit and proposal for review. [Decision 0002](../decisions/0002-runtime-direction.md)
remains the planning authority. No implementation or new interface is approved here.

## Baseline and scope

Local main and the remote HEAD queried on December 14 both pointed to
`05bb02f0190d67550ef4d5505fd15044bed1ea41`. This audit describes the
working tree, including the uncommitted 3E changes. Of the 544 paths in
the private candidate manifest, 542 matched by SHA-256, including all
code. `README.md` omits a summary paragraph and `README-dev.md` has a later
snapshot date. The new [campaign report](2026-12-13-cross-platform-consolidation.md)
is present locally. No later 3F closeout or native Linux/Mac reruns of
the fixes were established. Do not assign the corrected results to HEAD.

Decision 0002 already separates definitions, instances, render data and
GPU realization, preserves research interchange and prioritizes Prince
collision evidence. Its older code baseline and planning gates are
historical context. This review adds call order, actual mutation sites,
clock domains, a candidate resource slice and an independently reviewable
first change. The order below is local to architecture work. It does not
move the first playable area ahead of native menu loading or delay contact
research until a framework exists.

## Current implementation

### Compile dependencies

Arrows mean direct Cargo dependencies. Source locations below use:
- [A](../../engine/crates/jade-assets/src/lib.rs) for `jade-assets/src`
- [V](../../engine/crates/jade-render-vulkan/src/window.rs) for `jade-render-vulkan/src`
- [App](../../engine/apps/jade-viewer/src/main.rs) for the viewer source directory

~~~mermaid
flowchart LR
  App[jade-viewer] --> A[jade-assets]
  App --> V[jade-render-vulkan]
  App --> W[winit]
  V --> A
  V --> D[jade-render]
  V --> W
  V --> H[ash + ash-window + raw-window-handle]
~~~

[Workspace](../../engine/Cargo.toml), member manifests and
[lockfile](../../engine/Cargo.lock) entries for the four members agree.
No crate cycle, engine-to-application edge or Vulkan import is needed in A.
A and jade-render have no declared dependencies. V uses ash 0.38, ash-window
0.13, raw-window-handle 0.6.2 and winit 0.30.12. Its [build script](../../engine/crates/jade-render-vulkan/build.rs)
invokes glslc. Keep CPU validation in A independent even of that shader build.
Moving math out of A can lose its development opt-level 2.

### Responsibility and ownership register

Tests in this table are examples of coverage, not guarantees about all inputs.
The [test inventory](../validation-inventory.md) gives per-file counts and the
34 named private cases. A has 74 default and 34 ignored tests, V has 11
default tests, the viewer 10 on the Windows candidate. jade-render has no
standalone test suite in those totals.

| Location and entry | Actual owner, readers and writes | Pressure and useful boundary |
|---|---|---|
| App main, App::resumed/window_event/exiting, direction_input.rs | main builds App. App retains menus, held keys, persistence paths, clocks, flags and optional Presenter. DirectionInput maps logical keys and normalizes axes. App reads and updates menus, applies display requests and saves profiles. | Keep window events, file policy, smoke and CLI here. The nine Windows state tests and axis test protect different responsibilities. A second host should not need winit to request a movement. |
| A lib.rs Scene::load/decode, Draw | Scene owns packed nine-float vertices, layer slots, camera, passes, UV rates, settings, actor and effect instances. Menu loaders append to CPU data before presentation. Presenter later owns this Scene. | One owner simplifies bounded previews. A second instance or scene switch would duplicate textures or share mutable state. Separate immutable definitions from activation first where duplication is measured. Decoder tests include malformed packages. |
| [Actor](../../engine/crates/jade-assets/src/actor.rs), actor/lighting.rs, sheath.rs, tsot_idle.rs | Actor owns bones, source tracks, skinning, optional placement, light inputs, idle and sheath history. Evaluation builds world matrices, RenderVertex data and reflection UVs. GeneratedLight selects camera response. | Hierarchy order and matrix convention belong with sampling. Keep camera lighting in CPU render preparation. Sheath replay, pose, origin and lighting checks include independent private references. |
| [actor/step.rs](../../engine/crates/jade-assets/src/actor/step.rs), step/blend.rs, release.rs, turn.rs | Actor owns optional Step. Boxed clips coexist with Cell phase, yaw, offset, accumulator, control and RefCell blend and seed. advance_step_world applies placement then advance_step selects finite, continuous or blended behavior. | CPU-only today. Keep observed action words and rates scoped to the Prince. Public math tests and exact private Step, Walk, Blend, Release and turn runs protect different branches. |
| A palms.rs, fixtures.rs, rido2.rs, curtain_field.rs | Scene owns PalmVertex entries including decoded fixture modifiers and Curtain instances. advance changes phases or solver state. position and corners supply geometry. | Fixture adapters reuse palm upload. Preserve phase semantics and cloth history independently of GPU lifetime. Native chain and clock are separate checks. |
| A rain.rs and flight.rs | Rain::attach/attach_effect and Flight::attach extend a Scene. Instances retain particles, seed, emitters, paths and geometry. Presenter advances them. | A common particle container does not imply common update clocks. Native draw, motion and flight evidence complements synthetic bounds tests. |
| A native_mips.rs, reflection.rs, settings.rs | TrunkMips, SwordMips and Reflection decode bounded data used by Scene and V. GraphicsSettings parses the external preview. gamma_ramp supplies display math. | Keep range and mip checks CPU-only. The blade range and menu bridge are specific, unlike generic upload. |
| A ui.rs, native_ui.rs | Menu and NativeMenu load against mutable Scene, retain camera tracks and interaction state. NativeMenu also owns Settings, saved values, cursor, pages and generated UI geometry. App calls tick, actions, render and restore. | Keep the two readers and profile errors. Separate behavior from vertex assembly if another client needs menu state. UI and settings have CPU tests. |
| [jade-render](../../engine/crates/jade-render/src/lib.rs), V lib.rs::probe | AdapterInfo and ProbeReport hold plain diagnostic data returned by probe to main. | No general frame API or backend dispatch. The small dependency buys an independent report type. No reason to expand it for symmetry. |
| V window.rs Presenter, frame_timing.rs | Presenter retains Arc of Window, loader, device, swapchain, per-image semaphores, one fence, Scene, clocks, UI copies and Panel. Timing tracks CPU stages and GPU timestamps. | Surface selection and timestamp wrap have tests. Device lifetime is a strength. Actor control and effect clocks make this a simulation owner too. |
| V panel.rs, texture.rs, draw_order.rs, uv_motion.rs, gamma.rs, menu_blur.rs | Panel owns GPU allocations, descriptors, pipelines, copied draws and rates. It consumes borrowed AnimationFrame data. Texture upload, gamma, blur and additive passes stay device-local concerns. Draw sorting and UV parameters have CPU tests. | Preserve stable transparent order and sampler behavior. Camera-facing geometry and color are presentation data. Action selection does not belong here. |

A/examples/actor_continuity.rs, actor_timing.rs and generated_light_parity.rs
are diagnostic clients, not runtime startup paths. The executable still
requires prepared data for the menu. A bare launch offers a diagnostic panel.

### Actual call order

The diagram shows calls and control, not imports or ownership transfers.

~~~mermaid
flowchart TD
  Main[main parses launch options] --> Probe[Optional probe and exit]
  Main --> Load[Optional Scene load and UI binding]
  Load --> Event[EventLoop run_app]
  Event --> Resume[resumed creates Window then Presenter]
  Resume --> Input[window_event]
  Input --> Redraw[RedrawRequested ticks menu and submits commands]
  Redraw --> Draw[Presenter draw]
  Draw --> Size{Nonzero size}
  Size -->|no| Skip[Return false]
  Size -->|yes| CPU[Recreate if dirty then sample actor and advance effects]
  CPU --> Wait[Wait fence and acquire]
  Wait -->|out of date| Skip
  Wait -->|image| Record[Panel draw and command recording]
  Record --> Submit[Submit then queue_present]
  Submit --> Input
  Skip --> Input
  Input --> Exit[Exit and drop Presenter]
~~~

1. App main (526–869) consumes arguments, loads optional Scene, selects
   filter, color pipeline and diagnostic switches, validates gamma/settings,
   peeks at UI magic and restores native state. Probe is a separate early
   return before run_app. Native UI revisions 2–4 control gamma directly.
   UI0001 retains the external bridge. Missing current profile alone permits
   legacy fallback (restore_native_state, 887). Do not turn malformed current
   state into a successful legacy read.
2. Scene::load (A lib.rs 82–399) caps the main read at 256 MiB plus a
   sentinel, calls decode and opens siblings by extension. Actor placement
   affects vertex validation. Idle, sheath, lighting, movement and successive
   turn clips have prerequisites. Reflection and mip ranges refer back to
   the scene. Fixtures extend palms. Rain, splash, birds, flight, pollen and
   fog bind geometry. Missing optional data and invalid supplied data are
   different outcomes. UI loading uses the same scene layer budget.
3. App::resumed creates an 800×600 window, passes scene.take() and the window
   to Presenter::new. Entry, instance, debug facilities, surface, device,
   queue and command/sync resources precede swapchain creation. dirty starts
   true. The first nonzero draw calls recreate and builds Panel from the
   retained scene. Initialization errors exit the event loop.
4. App lines 70–267 route pointer, keyboard, editing, modifiers and resize.
   Arrow interception requires a step clip and completed Camera02. Opposite
   keys cancel. Cursor exit and focus loss clear held state. Redraw polls
   settings, advances one menu path, applies pending display/profile changes
   and supplies camera constants and optional UI buffers. Disabled movement
   clears input. Smoke can override time, direction and delta.
5. App 316–478 calls Presenter::prince_camera_state, menu_frame and then
   prince_step. V 331–377 maps right XY (3,4) and forward XY (9,10) from a
   13-float camera, independently normalizes each above 1e-6 and combines
   axes. Actor::advance_step_world converts to placement-local XY. Disabling
   calls the reset path even with zero direction. Enabled neutral input may
   instead drive release. No continuous collision response is performed.
6. V draw 495–611 samples the actor before the previous fence wait. Optional
   idle capture activation can override live activation. It computes lit
   vertices and reflection UVs, advances palms, curtains and particles,
   updates billboard axes from the menu camera and advances flight.
   Actor computations can mutate history through shared references.
7. V 612–738 waits for the fence, collects pending timestamps, acquires an
   image and records commands. Panel::draw (847 onward) checks UI bounds,
   maps vertex memory only after that wait, writes dynamic ranges and
   records render passes. Submit uses the acquired semaphore and signals
   the image-specific completion semaphore. Presentation waits on it.
   Profiling changes the wait stage. Do not move mapped writes into the
   overlapping CPU phase.
8. Resized marks dirty. Filter changes and supported VSync changes can also
   request rebuilding. recreate waits for device idle and replaces swapchain
   resources and panel without reloading the actor. On close or failure
   App::exiting takes the presenter. Drop waits for the device, reports
   timing, disposes of query and panel resources, synchronization, command
   pool, swapchain, device, surface, messenger and instance. The window and
   loader remain alive for their children. CPU fields drop with their owner.

**Review finding, no fix applied.** The App frame counter is a successful
draw-return count. At zero extent the menu and step may already have
advanced. Acquire OUT_OF_DATE returns false after CPU work. Present
OUT_OF_DATE marks dirty but reaches Ok(true). A retry can repeat smoke
input at one frame number or count a submission without confirmed display.
These paths are visible in V::draw and App 478–490. No lost frame or
behavioral failure was reproduced. Characterize before changing scheduling
or treating the counter as a physical display measurement.

### Clocks and observable dependencies

| Owner and code | Unit and trigger | Consumer, evidence and risk |
|---|---|---|
| App redraw 269–300 | Monotonic delta f32 seconds, first zero. Settings poll at least 100 ms apart on redraw. | UI and f64-converted movement delta follow attempts, not successful presents. Host policy. |
| Menu::tick/camera and NativeMenu::tick/camera | Nonnegative elapsed, capped at 9 s. Camera sample floor(t × 60). Native cursor advances by dt × track rate. | TSoT Camera02 and activation gate. Menu tick is separate from the capture clock. |
| App smoke 301–520 | Scripted frame numbers, including a 0.25 s legacy tick and step deltas 1, 1, 0.216, 0.008, 0.4 at 60–64, otherwise 0.5. | Diagnostic only. Frame 62 reverses direction. Keep the 80-frame exit and resize checks. |
| V material_clock and fixed_seconds | Elapsed seconds or REJADE_CAPTURE_SECONDS parsed as f32 in [0,86400]. Actor and panel read at distinct points. REJADE_PRINCE_IDLE_START supplies a separate epoch. | Idle activation, skinning, reflection and UV cycles per second modulo one. Fixed sampling does not freeze all App state. |
| A actor.rs, step.rs | Clip duration/rate and local sample times. Enabled movement rejects nonfinite, zero or >1 s deltas. Continuous movement splits at clip boundaries. | Source descriptors, rotated root deltas and accumulated offset. Retain fallback pause vs continuous stop/rest. |
| A step/blend.rs, release.rs, turn.rs, tsot_idle.rs, actor.rs | 125 Hz diagnostic accumulator. Transition duration from word in 1/60 s, elapsed quantized at 15360 units/s. Idle uses 122/15360 per full 8 ms step plus residual. Sheath cache/replay uses 125 Hz plus remainder. | Release control, turns and pose blending. Action 4 rate adds 2 × dt within 12–16. These observations do not establish a global original tick. See [movement](2026-12-11-prince-motion-fidelity.md), [turns](2026-12-11-prince-native-turns.md) and [rapid reversal](2026-12-11-prince-rapid-turn.md). |
| V palm_frame, A palms.rs, fixtures.rs, rido2.rs | Live first step absent then wall delta clamped to 1–100 ms. Fixed time supplied once. Palm/fixture phase scales by rate × 30 × dt. Cloth accumulates 60 steps/s. | Attempt-driven diagnostic scheduling. Phase scaling is not a 30 Hz scheduler. Preserve histories across resize. |
| A rain.rs 468 onward, V 580–608 | advance accumulates 1/60 s ticks. Emitter substeps use residual and H. Bird tile clock truncates a 120 × dt increment. Live pollen/fog use advance_frame with positive dt ≤0.1. Fixed path uses advance. | Private RNG and repeatable research time. Pollen rotation depends on update count. Billboard rebuild can run on a zero delta. No claim of original RNG synchronization. |
| A flight.rs 52–122 | Heading and displacement integrate dt. Wing phase uses rate × 30 × dt. Above 0.1 s split into ceil(60 × dt) pieces. Flight and Rain::advance reject dt >120 s. | Capture range is narrower here than the presenter accepts. Test the boundary before promising arbitrary fixed times. |
| V frame_timing.rs, window.rs | Fence, acquire, CPU stage Instants and GPU ticks converted with timestamp period and valid bits. Profile limit 60–6000 frames, FIFO or immediate override. | Diagnostics and termination only. VSync and stalls affect next live delta indirectly. No simulation based on GPU timestamps. |

A variable outer delta preserves interaction but propagates stalls. One
fixed step would change release boundaries, cursor sampling and frame-based
particles. Prefer explicit subsystem clocks and recorded input times. Do
not interpolate across a reset, turn selection or capture sample. Consider
display interpolation only after measuring discontinuities against the
same traces at 30/60/120 redraws per second.

### Hidden writes and costs

* **High priority, direct code evidence.** [Actor::evaluated_world](../../engine/crates/jade-assets/src/actor.rs)
  (383–437) can update sheath_cursor and, outside an active step with
  blend words, clone world into step.seed. [Step::change](../../engine/crates/jade-assets/src/actor/step/blend.rs)
  (92–113) consumes that seed for the initial blend or falls back to rest.
  Both lit geometry and reflection can evaluate the world. Skipping a draw
  may therefore change subsequent starting pose. This is a risk inferred
  from data flow, not a measured divergence. Record no-sample, one-sample
  and repeated-sample traces before making evaluation pure. Actor::positions (679–680) also calls evaluated_world and is not a passive observer.
* **High priority before collision work.** Presenter holds the sole Scene
  and mediates camera-relative motion. This keeps preview wiring short but
  puts command semantics behind a GPU object. The first proposal below
  removes that calculation from V without moving any clock.
* **Medium, before multiple instances.** Clip data and cursors share a type.
  Cloning an actor per frame or wrapping Scene in a shared mutex would obscure
  mutation and duplicate data. Measure retained clip bytes and split a
  controller only when independent state is needed.
* **Medium, measure first.** Presenter::native_ui copies slices into reused
  vectors. Panel::new clones draws and UV rates and rebuilds GPU resources.
  Draw ordering and actor output allocate temporary vectors. These copies
  simplify lifetimes. No timing evidence assigns them a bottleneck. Track
  allocations, bytes mapped and idle waits under resize before introducing
  borrowed batches, shared poses or reusable scratch storage.
* **Low now, high on second title.** Draw blend codes, fog flags, menu blur,
  sword ranges and diagnostic switches reach V. They let a small renderer
  reproduce selected passes. Translate verified pass semantics once at
  preparation if a new layout conflicts. Do not branch by title in shaders.
## Current data flow and cross-title evidence

These arrows mean produced data, not Cargo edges. See the [recipe](../resource-preparation.md),
[actor sidecars](../formats/actor-diagnostic-sidecars.md), [environment](../formats/environment-diagnostic-sidecars.md),
[scene](../formats/engine-scene-interchange.md) and [UI](../formats/engine-native-ui-interchange.md).

~~~mermaid
flowchart LR
  BIG[prince.bf BIG v37] --> X[Extract-BIG and Expand-POPLzo]
  BF[POPData.BF] --> Y[Extract-BF and Read-MFT]
  X --> G[FF000CB9 geometry and Camera02]
  X --> A[Actor export and source clips]
  H[94 historical actor inputs] --> A
  Y --> P[Pages and fonts]
  P --> U[Initial UI then UI4]
  G --> U
  G --> M[Balcony assembly]
  A --> M
  M --> F[Scene and selected siblings]
  A --> F
  F --> S[Scene load]
  U --> B[Menu binding]
  S --> B
~~~

[prepare_tsot.py](../../src/prepare_tsot.py) and tsot_menu.json coordinate
downstream generation and cumulative profile copies. Extraction and font
preparation precede that graph. Initial UI uses camera data, not the actor.
Full projects 36 menu binaries plus UI4. The merged scene is not a native
GAO object graph. The viewer receives flattened draw ranges and selected
skeleton and collision-derived placement data. Supplied actor poses and
native observations are validation inputs, not interchangeable with each
other or automatically runtime dependencies.

### Classification by concern

- G = generic mechanism
- J = demonstrated Jade commonality
- V = technical variant
- T = title/edition-specific integration
- R = research
- ? = unresolved scope

A mark for T scopes a known use, not proof that no other title uses it.
No cross-title runtime semantics were established by the available tests.

| Concern and source | G | J | V | T | R | ? | Evidence, boundary and limits |
|---|---|---|---|---|---|---|---|
| Arc window lifetime, queue, fences, format choice (V) | x | | | | | | Host/backend facts. Keep out of actors. |
| Bounded reads, checked ranges, DDS block math, LZO1X (ReJade.Dds.cs, ReJade.Lzo1x.cs) | x | | | | | | Reuse primitives with explicit size limits. A codec does not identify a game. |
| BIG family and version labels (0002) | | reported | x | | | x | Only family/version commonality reported. Shared index layouts beyond tested data are unproved. |
| ReJade.BIG.psm1:25–35, Extract-BIG.ps1 | x | | x | x | | | Numeric index, little-endian v37 and PC GOG prince.bf selection are distinct. Keep record size and offsets in v37. |
| BF, POP-LZO, MFT, MGM menu tree | | | x | x | | x | Different archive/framing rules. ReJade.MFT.psm1 scopes fixed records. Compare-MFTMenu.ps1 and build_menu_pages.py use pop4mainmenu.mgm and pop4common.mgm. Names belong to a content recipe. |
| prince_ground.py::inspect and grounded_placement | x | | | x | x | x | Barycentric containment is reusable. Checkpoint 0F0053D9, owner 30000CD9, reference 30000D18, geometry 30000D19, Menu3D_FarahRoom_Balcony.gao and exact counts are bounded TSoT evidence. No general contact solver. |
| A Scene, Draw, native_mips, reflection | x | | | x | x | x | Arrays and index validation can generalize. RJ/OJ signatures are project interchange revisions, not Jade versions. Blade normals, trunk texture, leaf and glow routing require content evidence. |
| Actor local/world matrices and skinning | x | | | | x | x | Parent ordering and weighted math are candidates for reuse. Source basis, attachment selection and track semantics have only one-title coverage. |
| Step, tsot_idle, sheath, turn, release | | | | x | x | x | Action 3, 7/8/10, 11–14, 125 Hz replay and observed speed filters are scoped. Keep decoded descriptors apart from selection policy. |
| Camera02, NativeMenu, Menu, direction_input | x | | | x | x | | Keyboard state is host-specific. Page flow, 800×600/4:3 viewport, 9 s endpoint, arrow preview and profile conventions are integration choices. No global forward axis inferred. |
| Rain, Flight, Curtain, fixtures | | | | x | x | x | Use measured emitter and phase rules for these resources. Clock choice, selected seeds and family coverage require independent qualification. |
| lighting.rs, menu_frame, panel, gamma, menu_blur | x | | | x | x | x | Generic command execution, but generated light modes, 4:3 projection, near/far 0.1/1000, legacy UNORM and menu passes are specific policies. Keep sRGB bridge separate. |
| Trace switches, examples, capture and smoke | | | | | x | | Diagnostic clients should supply explicit inputs rather than defaults for every game. |
| GAO variants, shader/material meaning, contact categories, audio and scripting | | | | | | x | No multi-title contract follows from the selected owner, material passes or menu controls. Preserve raw evidence. |

[Original BIG observation](2026-10-09-big.md) and [format notes](../formats/BIG.md)
support TSoT v37. [0002](../decisions/0002-runtime-direction.md) records
Beyond Good & Evil v34, Warrior Within v38 and The Two Thrones v38 as
owner-supplied research. No independent v34 or v38 layout validation was
located. Reject unsupported versions as the current reader does. Share
bounded byte access, range checks and diagnostics first. Select a verified
layout once using header and edition evidence. Qualify payload framing,
key interpretation, endianness and record links independently. A future
v38 adapter could serve both titles only for demonstrated common fields.
Do not infer identical descriptors, materials or gameplay.

**Separate loader observation.** A lib.rs::load checks walk existence before
opening walk/stop/rest. Unlike explicit open and NotFound handling for step,
a metadata failure can look like absence. No failing package was observed.
Characterize inaccessible markers and orphan siblings separately before
changing compatibility or the optional-profile policy.

## Proposed direction, subject to owner review

### Boundaries

Logical dependency arrows below mean “may use”. These are not new crates.
The host composes the chosen title, CPU update and Vulkan consumer. A title
supplies commands and policies through data at that boundary. Common code
does not import a title, a title never imports another title, and the backend
has no reason to interpret Prince input.

~~~mermaid
flowchart TD
  Host[Viewer and platform] --> Title[Selected TSoT integration]
  Host --> Runtime[CPU orchestration]
  Host --> Vulkan[Vulkan consumer]
  Title --> Variants[Verified layout adapters]
  Title --> Runtime
  Variants --> Shared[Only evidenced common records and bounded primitives]
  Runtime --> Sim[Instance updates]
  Runtime --> Prep[CPU frame preparation]
  Sim --> Def[Definitions and instance data]
  Prep --> Def
  Vulkan --> Packet[Borrowed frame contract]
  Prep --> Packet
  Def --> Shared
~~~

Runtime means activation, ordering and ownership, not a second implementation
of animation. Keep concrete types and narrow functions. Introduce a new
shared primitive only with a real second user and consistent units. Keep
domain errors close to parsers. No global mutable registry, catch-all core,
universal trait hierarchy, plugins or new API backend.

Proposed time and data flow:

~~~mermaid
flowchart LR
  Input[Device events] --> Cmd[Commands and timestamps]
  Cmd --> Tick[Runtime selects clock inputs]
  Tick --> Sim[Controller and effect updates]
  Sim --> State[Committed instance state]
  State --> Sample[Pose and camera sample]
  Sample --> Prepare[Light, billboards, UV and draw preparation]
  Prepare --> GPU[Upload after fence and submit]
  GPU --> Present[Present or recreate]
~~~

That last chain is a goal. Current evaluation can still mutate the seed.
First characterize update attempts, sample frequency and ordering. Later
accept a simulation update once, then allow multiple render reads or none.
If acquisition fails, only reissue presentation for that state unless an
explicit new update was accepted. This would change some current behavior
and requires a separate decision and trace comparison. Distinguish frame
attempt, accepted simulation time and present outcome in diagnostics.

### Eight contracts to test before generalization

| Producer → consumer and need | Inputs → outputs and error policy | Ownership, time, allowed access and forbidden dependencies |
|---|---|---|
| App → runtime, start/reset/stop | Validated launch options and scene request → active session or load/activation error. Preserve failure context. | Host owns event loop and persistence. Runtime stages CPU state then commits once. No winit or device handles in simulation. |
| Resources → runtime, binding | Scoped keys, edition, family, optional dependencies → checked definitions or missing, cycle, incompatible revision or bad range. | Loader owns source bytes until decode completes. Session retains definitions while instances borrow. Resolve before activation, without GPU calls. |
| Runtime → simulation, deterministic progression | Enabled flag, command, ordered delta, chosen clocks → one update or documented reset/no-op. Preserve invalid-delta behavior. | Session is sole writer by phase. Borrow definitions, never sample the OS clock, queue or device inside the controller. |
| Simulation → world, commit | Root delta, yaw, pose history, emitter state → consistent instance transform and cursors. Reject unbound indices at activation. | One instance per mutable history. Publish only after update. No side effects on shared clips or writes through render callbacks. No collision corrections until measured. |
| World → preparation, repeated views | Frozen pose and camera, draw ranges, visual time → lit vertices, blade UVs, billboard corners, UI slices or explicit invalid range. | Read instances, reuse per-frame scratch. Keep camera dependence here. No command selection. End borrows before the next mutation. |
| Preparation → Vulkan, safe upload | Bounded CPU ranges plus display options → submitted, skipped, rebuild required or fatal error. | Backend owns mapped buffers and completion tracking. Wait before reuse. No borrowed CPU pointer retained by asynchronous GPU work. No content scripts or movement decisions. |
| Platform → simulation command, independent replay | Key events → held axis → title-relative movement with separate enable and release. Clear on focus loss. Unknown keys stay with UI. | Host owns key state. Integration samples camera and gate at the existing boundary. Pass plain values once, never a WindowEvent or physical key into Actor. |
| Jade adapter → common data, variant isolation | Verified header, section and provenance → typed supported fields plus unknown raw values. Fail explicitly on unsupported or ambiguous layout. | Adapter owns interpretation during decode. Common operations depend only on proven invariants. No fallback by neighboring title, implicit lifetime or renderer dependency. |

### Ownership, lifetime and costs

* Start with the existing scene loader. Stage parsing, dependency checks
  and menu layer binding before activation. Bind immutable mesh, texture,
  clip and skeleton data to independent live transforms, controllers,
  cameras and emitters. A resource hierarchy, bone chain and flattened
  draw list serve different purposes. Do not equate any of them to a
  general world graph. Test two independent histories before adding sharing.
* Begin with serial exclusive updates and scoped borrows. Isolate the
  existing interior mutation rather than assuming an immutable Actor.
  Retain definitions at least through sampling and GPU reconstruction.
  Moving state out of Presenter later requires replacing scene.take()
  with an explicit CPU owner and a short-lived initialization view.
  Avoid duplicating Scene to satisfy borrowing. Count bytes and allocations
  before choosing owned snapshots or shared storage.
* Keep frame preparation before fence wait only for independent CPU work.
  Reuse scratch capacity and copy to mapped ranges after completion. One
  pose for skinning and reflection could avoid duplicate matrix work, but
  prove cache/seed equivalence first. No additional frame queue, lock or
  device idle per update. Preserve a single in-flight frame until measured.
* Resize should invalidate presentation resources only. Test minification,
  zero extent, filter and VSync changes, out-of-date acquire and present,
  then reset and close. A failed replacement must not leave a half-bound
  scene. Stop producing frames, drain GPU work and destroy dependent
  resources before releasing the device and window. Do not serialize GPU
  handles or confuse menu profiles with future gameplay saves.
* Future event consumers (audio, scripts, interactions) could read ordered
  simulation events. Saves would capture committed state. Asynchronous
  decoders could stage immutable data for an activation boundary. No
  scheduling, middleware or serialized contracts are justified yet.

### Resource path and independent evidence

Proposed data flow. The prepared route stays usable as a control.

~~~mermaid
flowchart LR
  Raw[Original bytes and edition] --> Decode[Bounded variant decoding]
  Decode --> Records[Records with raw unknowns and links]
  Records --> Def[Validated resource definition]
  RJ[Prepared RJ or OJ reader] --> Def
  Def --> Instance[Live instance]
  Instance --> View[CPU render data]
  View --> GPU[GPU realization]
  Raw --> Tools[Independent PowerShell, C# and Python]
  Tools --> Compare[Compare like representations]
  Decode --> Compare
  Def --> Compare
~~~

A plausible first **later** slice is one PC GOG menu DDS from an already
extracted BF tree. Compare [DDS](../formats/DDS.md) header, DXT1/DXT5
blocks, dimensions, alpha and decoded RGBA against ReJade.Dds.cs and
the optional Pillow comparison before filtering. Require bounded failures
on truncated blocks and unsupported layouts. Own one decoded pixel array
and borrow it for upload. Compare against Scene::texture_pixels only
after identifying the same crop, orientation, channels and producer
transform. This isolates an existing dependency without claiming native
archive loading. Add BF lookup separately. For BIG use archive identity,
edition, key and verified ranges, compare stored hashes then expanded
bytes and only then linked records. Keep collisions between numeric keys
from two archives observable.

Use original tools for inspection and independent extraction. Compare
mesh indices and coordinates in named spaces, skeleton ordering, local
and world transforms, descriptor times and action traces at equal inputs.
For equivalent serialized reference packages retain exact byte and SHA
checks. For unlike internal layouts compare fields and behavior using
existing tolerances. An export round trip cannot validate original behavior.
Keep package, mixed, native and isolated Python references independent.
Mark hybrid paths, absent captures and unknown bits explicitly.

### Alternatives and migration gates

| Option | Benefit and cost | Decision and observable gate |
|---|---|---|
| A. Four crates, internal CPU boundary | Lowest churn, unchanged Cargo graph and optimization. A remains broad. A viewer-only runtime module would still build the window backend. | Start with an A-local command operation invoked by V. Test with only jade-assets and no display or shader compiler. |
| B. Limited extraction | A headless runtime library could depend on definitions and simulation, used by host and replay. Extract only after removing presentation ownership from the selected path. Another API, build profile and lifetimes must then be maintained. | When a second client needs the same orchestration, build and run it without V or winit. Never make A depend on a runtime that already depends on A. |
| C. Several libraries | Possible core primitives, scene definitions, simulation, runtime, frame data, title and layout adapters. Each boundary can enforce directional dependencies but adds conversion, compilation and versioning work. | Defer until separate users or conflicting formats justify individual extractions. Validate each by dependency removal, independent execution or cross-title fixtures. Keep Vulkan and the diagnostic client. |

Plain structures and modules match one active menu and actor. Encapsulated
methods help protect transitions. A deep object hierarchy would tie optional
effects to inheritance. Composable data and explicit update functions can
coexist with current types. An ECS would require stable identity, storage
migration and scheduling evidence absent here. Do not infer native Jade
organization from this choice.

| Priority and evidence | Change, dependency and failure risk | Acceptance or reason to stop |
|---|---|---|
| P0, demonstrated command coupling | Extract camera-relative step application only. Preserve coordinate lanes, arithmetic and disabled state. | Headless tests reach real controller with no GPU setup. Same traces and viewer behavior. See 4B below. |
| P0, observed writes, impact unmeasured | Characterize seed and sheath history before separating pose evaluation. Keep contact properties distinct from masks and reported contact flags. | Compare zero/one/two samples, idle to movement and interruption at the same commands. Stop on divergence. A nonzero source-backed property and matching filter branch remain research questions under 0002. |
| P1, redraw and ownership | After traces, separate session commands and activation, then instance state from definitions. Test without a window. | A skipped render cannot change committed motion under the agreed schedule. Two instances do not share cursors. Retain the old route until matched. |
| P1, measured demand only | Prepare borrowed frames and split GPU rebuild lifetime. Extra allocations or waits would regress overlap. | Repeated render reads leave state unchanged, resize preserves motion, validation remains clean. Compare CPU, GPU and allocation traces on the same host. |
| P2, future loading and variants | One decoder and one source family at a time, then native menu dependency closure. Keep prepared input as fallback selected explicitly. | Match independent bytes/fields, fail on unsupported input. No empty game integrations. General gameplay and audio wait for real events. |

A shared fix requires generic primitive tests, positive and negative fixtures
per verified layout, then integrations for every affected title and edition.
Keep private fixtures indexed separately by title, edition, platform and
source hash. For a future WW change rerun TSoT controls unchanged and T2T
v38 evidence if available. Include same-key/different-archive and mismatched
layout rejection. Where another title has no fixture, report missing coverage.
No cross-game compatibility is certified here.

## Proposed 4B only — camera-relative Prince input

**Review required.** Keep the viewer and all four crates. Extract the
camera-to-world command and application from V::Presenter::prince_step
(window.rs 337–357) into a narrow TSoT preview operation next to
Actor::advance_step_world in A actor/step.rs. A concrete Actor method
and a private projection function suffice. Preserve the existing
Presenter method as a lookup and delegation shim. No new module needed.
The viewer call at App 448 stays in place. No claim that this moves
the owner or removes a Cargo dependency.

* Contract: current 13 floats, held [x,y], enabled and f64 dt. Read right
  XY and forward XY independently. Preserve f32 hypot, strict >1e-6,
  zero fallback and multiplication/addition order. No extra normalization.
  Call advance_step_world once, including when disabled. It alone handles
  placement, then advance_step handles reset, optional clips and invalid dt.
  No new clock, allocation, GPU upload, state copy, error or logging policy.
* The actor already runs headlessly. The new capability is exercising
  exactly the viewer's camera projection **and** existing controller in
  the CPU suite. Before, the projection belonged only to V. Afterwards V
  holds no axis convention for this operation. A still has zero dependencies.
  Do not fold the camera gate, idle epoch, evaluation or smoke script into it.
* Test right/forward and opposing signs, rotated and non-orthogonal axes,
  diagonals, missing/vertical basis, below/equal/above threshold and zero
  input with analytic expectations. Use a rotated placement to expose
  double conversion. Compare two independent actors with the same initial
  sampling, one fed known world commands, one the new camera command.
  Compare offset, yaw, phase, seconds and reset, neutral release, invalid
  and zero dt, missing step and interrupted turn. Sample both in the same
  order. Do not regenerate expectations from the extracted projection.
* Run targeted CPU tests, existing eight directions, pause/reset and
  continuous walk tests with their actual Step and Walk profiles, then
  the exact 34-case matrix including all turn, blend, release and fixture
  cases. Preserve CLI, supported RJ/OJ packages, all prior assertions and
  private thresholds. Roll back only the isolated delegation,
  CPU operation and associated new tests if any trace differs.

### Regression protocol for implementation

Establish the approved base and its native results first. Keep 05bb02f
(246 Python, 94 public Rust, Mac serial and 36/37) distinct from Windows
3E (249, 95, 37/37). Retain syntax checks of 193 Python and 39 PowerShell
files, 399 synthetic including Pillow, 652 inclusive, 34 separately
selected Rust cases and the ten nine-thread stress runs. New tests are
additional. Preserve the 1,741 verified inputs, three UI and 22 Full
steps, eight cumulative profiles, 82 copies and exact scene SHA
371c75195fb9ee6485a5875fd37f0504a81e7f90d779f0fab33aca4f15daf589.
Check all 37 files. Do not sum synthetic and inclusive checks.

For changed runtime behavior compare fixed and live runs, transitions,
camera activation/reset, equipment, light, gamma, resizing and UI state.
Keep ten scripts, eleven script invocations plus smoke. Compare same-host
results before and after on Windows x86_64, Manjaro x86_64 RADV and
native Apple Silicon KosmicKrisp only. Verify loader, device, layers,
presentation and diagnostics separately. Preserve prior driver-specific
image assertions and the open disabled-light difference at nine seconds.
Do not demand cross-driver pixel identity. Raspberry Pi remains Linux ARM
architecture evidence only. No tests or implementation work are authorized
by this proposal itself.