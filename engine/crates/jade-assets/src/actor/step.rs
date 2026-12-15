//! Opt-in source clips with optional continuous walking. Not the complete native controller.
use super::{multiply, Actor, Matrix};
use crate::invalid;
use std::{
    cell::{Cell, RefCell},
    io,
};
mod blend;
mod release;
mod turn;
use blend::Blend;
use release::ReleaseControl;
pub(super) struct Step {
    pub clip: Box<Actor>,
    pub words: Option<[u32; 6]>,
    pub release: Option<Box<Actor>>,
    pub turns: Option<[Box<Actor>; 3]>,
    turn_mode: Cell<usize>,
    turn_speed: Cell<f32>,
    run_rate: Cell<f32>,
    transition_word: Cell<u32>,
    turn_clock: Cell<f64>,
    last_moving_turn: Cell<Option<f64>>,
    pub rapid_turn: Option<Box<Actor>>,
    pub moving_turns: Option<[Box<Actor>; 3]>,
    control: Cell<ReleaseControl>,
    blend: RefCell<Option<Blend>>,
    pub seed: RefCell<Option<Vec<Matrix>>>,
    pub accumulator: Cell<f64>,
    pub locomotion: Option<[Box<Actor>; 3]>,
    pub phase: Cell<usize>,
    pub seconds: Cell<Option<f64>>,
    pub yaw: Cell<f32>,
    pub offset: Cell<[f32; 3]>,
}

fn camera_direction(direction: [f32; 2], camera: [f32; 13]) -> [f32; 2] {
    let right = [camera[3], camera[4]];
    let forward = [camera[9], camera[10]];
    let norm = |v: [f32; 2]| {
        let n = v[0].hypot(v[1]);
        if n > 1e-6 {
            v.map(|x| x / n)
        } else {
            [0.; 2]
        }
    };
    let right = norm(right);
    let forward = norm(forward);
    std::array::from_fn(|i| right[i] * direction[0] + forward[i] * direction[1])
}

impl Actor {
    pub fn load_step(&mut self, data: &[u8]) -> io::Result<()> {
        let clip = Actor::decode(data, self.vertices.len())?;
        let n = self.bones.len();
        if n != 62
            || clip.bones.len() != n + 1
            || clip.rate != 12.
            || clip.duration != 6.
            || clip.bones[n].parent != -1
            || self.bones.iter().zip(&clip.bones).any(|(a, b)| {
                a.local != b.local || b.parent != if a.parent < 0 { n as i32 } else { a.parent }
            })
        {
            return Err(invalid("Incompatible source step clip"));
        }
        self.step = Some(Step {
            clip: Box::new(clip),
            words: None,
            release: None,
            turns: None,
            turn_mode: Cell::new(0),
            turn_speed: Cell::new(0.),
            run_rate: Cell::new(12.),
            transition_word: Cell::new(0),
            turn_clock: Cell::new(0.),
            last_moving_turn: Cell::new(None),
            rapid_turn: None,
            moving_turns: None,
            control: Cell::new(ReleaseControl::default()),
            blend: RefCell::new(None),
            seed: RefCell::new(None),
            accumulator: Cell::new(0.),
            locomotion: None,
            phase: Cell::new(0),
            seconds: Cell::new(None),
            yaw: Cell::new(0.),
            offset: Cell::new([0.; 3]),
        });
        Ok(())
    }
    /// Optional walk, stop and rest clips; source descriptor timings, no native event VM.
    pub fn load_locomotion(&mut self, data: [&[u8]; 3]) -> io::Result<()> {
        let step = self
            .step
            .as_mut()
            .ok_or_else(|| invalid("Locomotion requires start clip"))?;
        let mut clips = Vec::new();
        for (bytes, timing) in data.into_iter().zip([(15., 10.), (15., 11.), (5., 20.)]) {
            let clip = Actor::decode(bytes, self.vertices.len())?;
            if (clip.rate, clip.duration) != timing
                || clip.bones.len() != 63
                || clip
                    .bones
                    .iter()
                    .zip(&step.clip.bones)
                    .any(|(a, b)| a.parent != b.parent || a.local != b.local)
            {
                return Err(invalid("Incompatible locomotion clip"));
            }
            clips.push(Box::new(clip));
        }
        step.locomotion = Some(clips.try_into().ok().unwrap());
        Ok(())
    }
    pub fn load_movement_blend(&mut self, data: &[u8]) -> io::Result<()> {
        let step = self
            .step
            .as_mut()
            .ok_or_else(|| invalid("Blend requires movement clips"))?;
        if data.len() != 32
            || !matches!(&data[..8], b"OJBLD001" | b"RJBLD001")
            || step.locomotion.is_none()
        {
            return Err(invalid("Invalid bounded movement blend"));
        }
        let words: [u32; 6] = std::array::from_fn(|i| {
            u32::from_le_bytes(data[8 + i * 4..12 + i * 4].try_into().unwrap())
        });
        if words
            != [
                0x0a000010, 0x0c4a0011, 0x0a080011, 0x06000010, 0x0a400001, 0x0a100004,
            ]
        {
            return Err(invalid("Unverified movement transition map"));
        }
        step.words = Some(words);
        Ok(())
    }
    /// Bounded action-3 channel 1, for the captured binary-key release branch only.
    pub fn load_release(&mut self, data: &[u8]) -> io::Result<()> {
        let step = self
            .step
            .as_mut()
            .ok_or_else(|| invalid("Release requires movement clips"))?;
        let clip = Actor::decode(data, self.vertices.len())?;
        if step.words.is_none()
            || (clip.rate, clip.duration) != (15., 38.)
            || clip.bones.len() != 63
            || clip
                .bones
                .iter()
                .zip(&step.clip.bones)
                .any(|(a, b)| a.parent != b.parent || a.local != b.local)
        {
            return Err(invalid("Incompatible action-3 release clip"));
        }
        step.release = Some(Box::new(clip));
        Ok(())
    }
    pub fn load_turns(&mut self, data: [&[u8]; 3]) -> io::Result<()> {
        let step = self
            .step
            .as_mut()
            .ok_or_else(|| invalid("Turns require movement clips"))?;
        if step.release.is_none() {
            return Err(invalid("Turns require release controller"));
        }
        let mut clips = Vec::new();
        for (bytes, duration) in data.into_iter().zip([2., 5., 5.]) {
            let clip = Actor::decode(bytes, self.vertices.len())?;
            if clip.rate != 15.
                || clip.duration != duration
                || clip.bones.len() != 63
                || clip
                    .bones
                    .iter()
                    .zip(&step.clip.bones)
                    .any(|(a, b)| a.parent != b.parent || a.local != b.local)
            {
                return Err(invalid("Incompatible bounded turn clip"));
            }
            clips.push(Box::new(clip));
        }
        step.turns = Some(clips.try_into().ok().unwrap());
        Ok(())
    }
    /// Optional source turn 11 and its stop/continue bridges (12, 13).
    pub fn load_moving_turns(&mut self, data: [&[u8]; 3]) -> io::Result<()> {
        let step = self
            .step
            .as_mut()
            .ok_or_else(|| invalid("Moving turns require movement"))?;
        if step.turns.is_none() {
            return Err(invalid("Moving turns require stationary turns"));
        }
        let mut clips = Vec::new();
        for (bytes, duration) in data.into_iter().zip([2., 6., 9.]) {
            let clip = Actor::decode(bytes, self.vertices.len())?;
            if clip.rate != 15.
                || clip.duration != duration
                || clip.bones.len() != 63
                || clip
                    .bones
                    .iter()
                    .zip(&step.clip.bones)
                    .any(|(a, b)| a.parent != b.parent || a.local != b.local)
            {
                return Err(invalid("Incompatible moving turn clip"));
            }
            clips.push(Box::new(clip));
        }
        step.moving_turns = Some(clips.try_into().ok().unwrap());
        Ok(())
    }
    pub fn load_rapid_turn(&mut self, data: &[u8]) -> io::Result<()> {
        let step = self
            .step
            .as_mut()
            .ok_or_else(|| invalid("Rapid turn requires movement"))?;
        let clip = Actor::decode(data, self.vertices.len())?;
        if step.moving_turns.is_none()
            || clip.rate != 15.
            || clip.duration != 3.
            || clip.bones.len() != 63
            || clip
                .bones
                .iter()
                .zip(&step.clip.bones)
                .any(|(a, b)| a.parent != b.parent || a.local != b.local)
        {
            return Err(invalid("Incompatible rapid turn clip"));
        }
        step.rapid_turn = Some(Box::new(clip));
        Ok(())
    }
    pub fn has_step(&self) -> bool {
        self.step.is_some()
    }
    /// Finite fallback, or start/walk/stop/rest when the source bundle is loaded.
    pub fn advance_step(&self, direction: [f32; 2], enabled: bool, dt: f64) {
        let Some(step) = &self.step else { return };
        if !enabled {
            if step.seconds.replace(None).is_some() {
                *self.sheath_cursor.borrow_mut() = None;
            }
            step.blend.borrow_mut().take();
            step.accumulator.set(0.);
            step.control.set(ReleaseControl::default());
            step.turn_mode.set(0);
            step.turn_speed.set(0.);
            step.run_rate.set(12.);
            step.transition_word.set(0);
            step.turn_clock.set(0.);
            step.last_moving_turn.set(None);

            step.phase.set(0);
            step.yaw.set(0.);
            step.offset.set([0.; 3]);
            return;
        }
        if step.locomotion.is_some() {
            if step.words.is_some() {
                step.advance_blended(direction, dt);
            } else {
                step.advance_locomotion(direction, dt);
            }
            return;
        }
        let Some(direction) = normalized(direction) else {
            return;
        };
        if !dt.is_finite() || !(0. ..=1.).contains(&dt) || dt == 0. {
            return;
        }
        let old = step.seconds.get().unwrap_or(0.);
        let next = advance(old, dt, f64::from(step.clip.duration / step.clip.rate));
        if next == old {
            return;
        }
        let yaw = direction[0].atan2(-direction[1]);
        let a = step.root_origin(old);
        let b = step.root_origin(next);
        let delta = rotate([b[0] - a[0], b[1] - a[1], b[2] - a[2]], yaw);
        step.offset
            .set(std::array::from_fn(|i| step.offset.get()[i] + delta[i]));
        step.yaw.set(yaw);
        step.seconds.set(Some(next));
    }
    /// Project the Prince preview input onto the camera's horizontal axes.
    pub fn advance_step_camera(
        &self,
        direction: [f32; 2],
        enabled: bool,
        dt: f64,
        camera: [f32; 13],
    ) {
        self.advance_step_world(camera_direction(direction, camera), enabled, dt);
    }

    /// Horizontal world command transformed into the actor's placement basis.
    pub fn advance_step_world(&self, direction: [f32; 2], enabled: bool, dt: f64) {
        let local = self.placement.map_or(direction, |(_, m)| {
            std::array::from_fn(|i| direction[0] * m[i][0] + direction[1] * m[i][1])
        });
        self.advance_step(local, enabled, dt);
    }
}
impl Step {
    fn active_clip(&self) -> &Actor {
        if self.phase.get() == 12 {
            self.rapid_turn.as_ref().unwrap()
        } else if self.phase.get() >= 9 {
            &self.moving_turns.as_ref().unwrap()[self.phase.get() - 9]
        } else if self.phase.get() >= 5 {
            &self.turns.as_ref().unwrap()[match self.phase.get() {
                5 => 0,
                7 => 2,
                _ => 1,
            }]
        } else if self.phase.get() == 4 {
            self.release.as_ref().unwrap()
        } else if self.phase.get() == 0 {
            &self.clip
        } else {
            &self.locomotion.as_ref().unwrap()[self.phase.get() - 1]
        }
    }
    fn advance_locomotion(&self, direction: [f32; 2], dt: f64) {
        if !dt.is_finite() || !(0. ..=1.).contains(&dt) || dt == 0. {
            return;
        }
        let direction = normalized(direction);
        if self.seconds.get().is_none() {
            if direction.is_none() {
                return;
            }
            self.seconds.set(Some(0.));
        }
        if let Some(d) = direction {
            self.yaw.set(d[0].atan2(-d[1]));
            if self.phase.get() >= 2 {
                self.phase.set(0);
                self.seconds.set(Some(0.));
            }
        } else if self.phase.get() < 2 {
            self.phase.set(2);
            self.seconds.set(Some(0.));
        }
        let mut remaining = dt;
        // Split at clip boundaries: never lose displacement or elapsed time on wrap.
        while remaining > 1e-12 {
            let clip = self.active_clip();
            let end = f64::from(clip.duration) / f64::from(clip.rate);
            let old = self.seconds.get().unwrap();
            let used = remaining.min((end - old).max(0.));
            let next = old + used;
            if self.phase.get() < 2 {
                let a = self.root_origin(old);
                let b = self.root_origin(next);
                let delta = rotate(std::array::from_fn(|i| b[i] - a[i]), self.yaw.get());
                self.offset
                    .set(std::array::from_fn(|i| self.offset.get()[i] + delta[i]));
            }
            remaining -= used;
            if next >= end - 1e-12 {
                self.phase.set(if self.phase.get() < 2 { 1 } else { 3 });
                self.seconds.set(Some(0.));
            } else {
                self.seconds.set(Some(next));
            }
        }
    }

    fn root_origin(&self, seconds: f64) -> [f32; 3] {
        let clip = self.active_clip();
        let tick = (seconds * f64::from(clip.rate)).min(f64::from(clip.duration)) as f32;
        clip.tracks
            .iter()
            .find(|t| t.bone == 62 && !t.rotation)
            .map_or([0.; 3], |t| t.sample(tick)[..3].try_into().unwrap())
    }
    pub fn pose(&self, seconds: f64) -> Vec<Matrix> {
        if self.words.is_some() {
            return self.blended_world(seconds);
        }
        let world = self.active_clip().base_world_inner(seconds, true);
        let root = world[62][3];
        let yaw = self.yaw.get();
        let shifted = rotate([root[0], root[1], root[2]], yaw);
        let (sin, cos) = yaw.sin_cos();
        let transform = [
            [cos, sin, 0., 0.],
            [-sin, cos, 0., 0.],
            [0., 0., 1., 0.],
            [
                self.offset.get()[0] - shifted[0],
                self.offset.get()[1] - shifted[1],
                self.offset.get()[2] - shifted[2],
                1.,
            ],
        ];
        world.into_iter().map(|m| multiply(m, transform)).collect()
    }
}
fn rotate(p: [f32; 3], yaw: f32) -> [f32; 3] {
    let (sin, cos) = yaw.sin_cos();
    [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1], p[2]]
}
fn normalized(v: [f32; 2]) -> Option<[f32; 2]> {
    let length = v[0].hypot(v[1]);
    (length.is_finite() && length > 1e-6).then(|| v.map(|x| x / length))
}

fn advance(time: f64, dt: f64, end: f64) -> f64 {
    (time + dt).min(end)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn camera(right: [f32; 2], forward: [f32; 2]) -> [f32; 13] {
        let mut view = [0.; 13];
        view[3..5].copy_from_slice(&right);
        view[9..11].copy_from_slice(&forward);
        view[5] = 7.;
        view[11] = -9.;
        view
    }

    #[test]
    fn camera_axes_and_diagonals() {
        let view = camera([0., 2.], [-3., 0.]);
        for (input, world) in [
            ([1., 0.], [0., 1.]),
            ([-1., 0.], [0., -1.]),
            ([0., 1.], [-1., 0.]),
            ([0., -1.], [1., 0.]),
            ([1., 1.], [-1., 1.]),
            ([0., 0.], [0., 0.]),
        ] {
            assert_eq!(camera_direction(input, view), world);
        }
        // A 3-4-5 axis and a parallel X contribution. Keep the combined length.
        let skew = camera([3., 4.], [2., 0.]);
        assert_eq!(camera_direction([1., 1.], skew), [1.6, 0.8]);
    }

    #[test]
    fn camera_horizontal_threshold_is_strict_per_axis() {
        let limit = 1e-6_f32;
        for length in [0., limit.next_down(), limit] {
            let view = camera([length, 0.], [0., -2.]);
            assert_eq!(camera_direction([1., 1.], view), [0., -1.]);
        }
        let view = camera([limit.next_up(), 0.], [0., limit]);
        assert_eq!(camera_direction([1., 1.], view), [1., 0.]);
        assert_eq!(
            camera_direction([1., 1.], camera([0.; 2], [0.; 2])),
            [0.; 2]
        );
    }

    // A vertex-free skeleton, with a translating extra root for movement clips.
    fn skeleton(count: u32, rate: f32, duration: f32) -> Vec<u8> {
        let mut data = b"RJACT001".to_vec();
        let moving = count == 63;
        for word in [
            count,
            u32::from(moving),
            0,
            rate.to_bits(),
            duration.to_bits(),
        ] {
            data.extend(word.to_le_bytes());
        }
        for bone in 0..count {
            let parent = if moving && bone < 62 { 62_i32 } else { -1 };
            data.extend(parent.to_le_bytes());
            for i in 0..16 {
                data.extend(f32::from(i % 5 == 0).to_le_bytes());
            }
        }
        if moving {
            for word in [62_u32, 1, 2] {
                data.extend(word.to_le_bytes());
            }
            for value in [0., 0., 0., 0., 0., duration, 0., -1., 0., 0.] {
                data.extend(value.to_le_bytes());
            }
        }
        data
    }

    #[test]
    fn camera_matches_world_through_rotated_placement() {
        let view = camera([0., 2.], [-3., 0.]);
        let make_actor = || {
            let mut actor = Actor::decode(&skeleton(62, 12., 6.), 0).unwrap();
            actor.placement = Some((
                0,
                [
                    [0., 1., 0., 0.],
                    [-1., 0., 0., 0.],
                    [0., 0., 1., 0.],
                    [0., 0., 0., 1.],
                ],
            ));
            actor
        };
        let (mut world, mut relative) = (make_actor(), make_actor());
        world.advance_step_world([1., 0.], true, 0.25);
        relative.advance_step_camera([0., -1.], true, 0.25, view);
        assert!(!world.has_step() && !relative.has_step());
        for actor in [&mut world, &mut relative] {
            actor.load_step(&skeleton(63, 12., 6.)).unwrap();
            actor
                .load_locomotion([
                    &skeleton(63, 15., 10.),
                    &skeleton(63, 15., 11.),
                    &skeleton(63, 5., 20.),
                ])
                .unwrap();
        }
        let state = |actor: &Actor| {
            let step = actor.step.as_ref().unwrap();
            (
                step.offset.get(),
                step.yaw.get(),
                step.phase.get(),
                step.seconds.get(),
            )
        };
        let check = |input, expected, enabled, dt| {
            world.advance_step_world(expected, enabled, dt);
            relative.advance_step_camera(input, enabled, dt, view);
            assert_eq!(state(&world), state(&relative));
            assert_eq!(world.evaluated_world(0.), relative.evaluated_world(0.));
        };
        check([0., -1.], [1., 0.], true, 0.25);
        assert_eq!(state(&relative), ([0., -0.5, 0.], 0., 0, Some(0.25)));
        let before = state(&relative);
        for dt in [0., -0.1, 1.1, f64::NAN, f64::INFINITY] {
            check([1., 0.], [0., 1.], true, dt);
            assert_eq!(state(&relative), before);
        }
        check([1., 1.], [-1., 1.], true, 0.5);
        assert_eq!(state(&relative).2, 1);
        check([0.; 2], [0.; 2], true, 0.1);
        assert_eq!(state(&relative).2, 2);
        check([0.; 2], [0.; 2], true, 0.8);
        assert_eq!(state(&relative).2, 3);
        check([-1., 0.], [0., -1.], true, 0.1);
        check([1., 0.], [0., 1.], false, f64::NAN);
        assert_eq!(state(&relative), ([0.; 3], 0., 0, None));
    }

    #[test]
    #[ignore = "Requires REJADE_WALK_SCENE prepared from original resources"]
    fn original_continuous_walk_stop_restart_and_frame_rates() {
        let path = std::path::PathBuf::from(std::env::var("REJADE_WALK_SCENE").unwrap());
        let actor = crate::Scene::load(&path).unwrap().actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        for hz in [30, 60, 144, 240] {
            for direction in [
                [0., -1.],
                [0., 1.],
                [-1., 0.],
                [1., 0.],
                [-1., -1.],
                [1., -1.],
                [-1., 1.],
                [1., 1.],
            ] {
                actor.advance_step([0.; 2], false, 0.);
                for _ in 0..(hz * 5) {
                    actor.advance_step(direction, true, 1. / hz as f64);
                }
                assert_eq!(step.phase.get(), 1);
                // 0.5 s start + 6 complete walking cycles + 0.5 s of the next cycle.
                let a = step
                    .clip
                    .tracks
                    .iter()
                    .find(|t| t.bone == 62 && !t.rotation)
                    .unwrap()
                    .sample(6.);
                let walk = &step.locomotion.as_ref().unwrap()[0];
                let track = walk
                    .tracks
                    .iter()
                    .find(|t| t.bone == 62 && !t.rotation)
                    .unwrap();
                let end = track.sample(10.);
                let partial = track.sample(7.5);
                let expected =
                    (a[0] + 6. * end[0] + partial[0]).hypot(a[1] + 6. * end[1] + partial[1]);
                let position = step.offset.get();
                assert!((position[0].hypot(position[1]) - expected).abs() < 0.001);
                let heading = normalized(direction).unwrap();
                assert!(position[0] * heading[0] + position[1] * heading[1] > expected - 0.001);
                let moving = actor.positions(0.);
                actor.advance_step([0.; 2], true, 0.25);
                assert_eq!(step.phase.get(), 2);
                assert_ne!(moving, actor.positions(0.));
                for _ in 0..hz {
                    actor.advance_step([0.; 2], true, 1. / hz as f64);
                }
                assert_eq!(step.phase.get(), 3);
                assert_eq!(step.offset.get(), position);
                actor.advance_step(direction, true, 0.01);
                assert_eq!(step.phase.get(), 0);
                let after = step.offset.get();
                assert!((after[0] - position[0]).hypot(after[1] - position[1]) < 0.1);
                actor.advance_step([0.; 2], false, 0.);
                assert!(step.seconds.get().is_none());
                assert_eq!(step.offset.get(), [0.; 3]);
            }
        }
        // One large update crossing several boundaries agrees with small updates.
        for _ in 0..5 {
            actor.advance_step([0., -1.], true, 1.);
        }
        let large = step.offset.get();
        actor.advance_step([0.; 2], false, 0.);
        for _ in 0..1200 {
            actor.advance_step([0., -1.], true, 1. / 240.);
        }
        assert!((large[1] - step.offset.get()[1]).abs() < 0.001);
    }
    #[test]
    fn frame_rate_independent_and_bounded() {
        for hz in [30, 60, 144, 240] {
            let mut t = 0.;
            for _ in 0..hz {
                t = advance(t, 1. / f64::from(hz), 0.5);
            }
            assert_eq!(t, 0.5);
        }
    }
    #[test]
    fn terminal_pose_does_not_wrap() {
        assert_eq!(advance(0.5, 0.1, 0.5), 0.5);
    }
    #[test]
    #[ignore = "Requires REJADE_STEP_SCENE prepared from original resources"]
    fn original_step_pause_terminal_and_reset() {
        let path = std::path::PathBuf::from(std::env::var("REJADE_STEP_SCENE").unwrap());
        let scene = crate::Scene::load(&path).unwrap();
        let actor = scene.actor.unwrap();
        let initial = actor.positions(0.);
        actor.advance_step([0., -1.], false, 0.1);
        assert_eq!(actor.positions(0.), initial);
        actor.advance_step([0., -1.], true, 0.25);
        let middle = actor.positions(0.);
        assert_ne!(middle, initial);
        actor.advance_step([0., 0.], true, 0.25);
        assert_eq!(actor.positions(0.), middle);
        actor.advance_step([0., -1.], true, 0.25);
        let end = actor.positions(0.);
        assert_ne!(middle, end);
        actor.advance_step([0., -1.], true, 0.25);
        assert_eq!(actor.positions(0.), end);
        let root = actor
            .step
            .as_ref()
            .unwrap()
            .clip
            .base_world_inner(0.5, true)[62][3];
        assert!((root[1] + 1.744988).abs() < 0.00001);
        actor.advance_step([0., 0.], false, 0.);
        assert_eq!(actor.positions(0.), initial);
    }
    #[test]
    #[ignore = "Requires REJADE_STEP_SCENE prepared from original resources"]
    fn original_eight_directions_equal_distance_and_no_turn_jump() {
        let path = std::path::PathBuf::from(std::env::var("REJADE_STEP_SCENE").unwrap());
        let actor = crate::Scene::load(&path).unwrap().actor.unwrap();
        let mut distances = Vec::new();
        for hz in [30, 60, 144, 240] {
            for d in [
                [0., -1.],
                [0., 1.],
                [-1., 0.],
                [1., 0.],
                [-1., -1.],
                [1., -1.],
                [-1., 1.],
                [1., 1.],
            ] {
                actor.advance_step([0.; 2], false, 0.);
                for _ in 0..hz {
                    actor.advance_step(d, true, 1. / f64::from(hz));
                }
                let step = actor.step.as_ref().unwrap();
                let offset = step.offset.get();
                distances.push(offset[0].hypot(offset[1]));
                let n = normalized(d).unwrap();
                assert!(offset[0] * n[0] + offset[1] * n[1] > 1.74);
                let root = step.pose(0.5)[62][3];
                for i in 0..3 {
                    assert!((root[i] - offset[i]).abs() < 1e-5);
                }
            }
        }
        for d in distances {
            assert!((d - 1.744988).abs() < 2e-5);
        }
        actor.advance_step([0.; 2], false, 0.);
        actor.advance_step([0., -1.], true, 0.25);
        let step = actor.step.as_ref().unwrap();
        let before = step.offset.get();
        actor.advance_step([1., 0.], true, 0.001);
        let after = step.offset.get();
        assert!((after[0] - before[0]).hypot(after[1] - before[1]) < 0.02);
        let saved = actor.positions(0.);
        actor.advance_step([0., 0.], true, 0.1);
        assert_eq!(actor.positions(0.), saved);
    }
}
