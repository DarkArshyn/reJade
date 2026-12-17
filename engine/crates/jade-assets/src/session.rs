//! CPU state for one prepared scene, independent of presentation.
use crate::Scene;
#[derive(Default)]
pub struct Session {
    scene: Option<Scene>,
    last: Option<std::time::Instant>,
}
impl Session {
    pub fn new(scene: Option<Scene>) -> Self {
        Self { scene, last: None }
    }
    pub fn scene(&self) -> Option<&Scene> {
        self.scene.as_ref()
    }

    pub fn set_filter(&mut self, filter: crate::TextureFilter) -> bool {
        if let Some(s) = &mut self.scene {
            if s.filter != filter {
                s.filter = filter;
                return true;
            }
        }
        false
    }
    pub fn has_prince_step(&self) -> bool {
        self.scene
            .as_ref()
            .and_then(|s| s.actor.as_ref())
            .is_some_and(|a| a.has_step())
    }
    pub fn prince_step(&self, direction: [f32; 2], enabled: bool, dt: f64, camera: [f32; 13]) {
        if let Some(actor) = self.scene.as_ref().and_then(|s| s.actor.as_ref()) {
            actor.advance_step_camera(direction, enabled, dt, camera);
        }
    }
    pub fn prince_camera_state(&self, completed: bool, seconds: f64) {
        if let Some(actor) = self.scene.as_ref().and_then(|s| s.actor.as_ref()) {
            actor.set_idle_active(completed, seconds);
        }
    }

    /// Call once per admitted attempt, even if acquisition subsequently fails.
    /// Pose evaluation writes history. Reuse the returned data for all GPU reads.
    pub fn prepare(&mut self, input: Attempt) -> PreparedFrame<'_> {
        let actor = self.prepare_pose(&input);
        let last = self.last.replace(input.now);
        let step = match input.fixed {
            Some(t) => last.is_none().then_some(t),
            None => last.map(|at| (input.now - at).as_secs_f32().clamp(0.001, 0.1)),
        };
        if let Some(scene) = &mut self.scene {
            advance_effects(scene, step, &input);
        }
        PreparedFrame {
            actor,
            scene: self.scene.as_ref(),
        }
    }
    fn prepare_pose(&self, input: &Attempt) -> crate::PreparedActor {
        let Some(scene) = &self.scene else {
            return Default::default();
        };
        if let (Some(start), Some(actor)) = (input.idle_start, &scene.actor) {
            actor.set_idle_active(input.seconds >= start, start);
        }
        let camera = input.view.as_ref().unwrap_or(&scene.camera);
        scene.prepare_actor(
            input.seconds,
            input.light,
            || camera[..3].try_into().unwrap(),
            || {
                (
                    camera[3..6].try_into().unwrap(),
                    camera[6..9].try_into().unwrap(),
                )
            },
        )
    }
}
/// Samples for one attempt. The view uses the same layout as Scene::camera.
pub struct Attempt {
    pub now: std::time::Instant,
    pub seconds: f64,
    /// Capture time for the first effect step only. None selects live deltas.
    pub fixed: Option<f32>,
    pub idle_start: Option<f64>,
    pub light: crate::actor::GeneratedLight,
    pub view: Option<[f32; 13]>,
}
/// Owned actor output and a read-only borrow of the updated scene.
pub struct PreparedFrame<'a> {
    pub actor: crate::PreparedActor,
    pub scene: Option<&'a Scene>,
}
fn advance_effects(scene: &mut Scene, step: Option<f32>, input: &Attempt) {
    if let Some(dt) = step {
        for vertex in &mut scene.palms {
            vertex.advance(dt);
        }
        for cloth in &mut scene.curtains {
            cloth.advance(dt);
        }
        if let Some(rain) = &mut scene.rain {
            rain.advance(dt);
        }
    }
    for (particles, live_clock) in [
        (scene.splashes.as_mut(), false),
        (scene.birds.as_mut(), false),
        (scene.pollen.as_mut(), input.fixed.is_none()),
        (scene.fog.as_mut(), input.fixed.is_none()),
    ]
    .into_iter()
    .filter_map(|(particles, live)| particles.map(|p| (p, live)))
    {
        if let Some(camera) = input.view {
            particles.billboard = [
                camera[3..6].try_into().unwrap(),
                std::array::from_fn(|i| -camera[6 + i]),
            ];
        }
        if live_clock {
            particles.advance_frame(step.unwrap_or(0.));
        } else {
            particles.advance(step.unwrap_or(0.));
        }
    }
    if let (Some(dt), Some(flight)) = (step, scene.flight.as_mut()) {
        flight.advance(dt);
    }
}
