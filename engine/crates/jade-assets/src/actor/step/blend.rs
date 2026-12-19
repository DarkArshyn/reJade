//! Bounded source-word transitions; independent rigid-pose interpolation.
//! Native elapsed storage is quantized; the viewer uses its existing 125 Hz
//! diagnostic timebase, not the presentation interval or a fitted fade duration.
use super::super::{quaternion, slerp, Actor};
use super::{multiply, normalized, rotate, Matrix, Step};
const DT: f64 = 1. / 125.;
pub(super) struct Blend {
    word: u32,
    ticks: u16,
    alpha: f32,
    pose: Vec<Matrix>,
    outgoing: Option<(usize, f64, f32)>,
}
fn duration(word: u32) -> f64 {
    (((word >> 24) & 63) + 1) as f64 / 60.
}
fn weight(word: u32, ticks: u16, dt: f64) -> f32 {
    let t = ((f64::from(ticks) / 15360. + dt) / duration(word)).min(1.);
    // High-byte curve flags, observed in 006BE0D0. Current source words are linear.
    let t = match word >> 30 {
        1 => t * t,
        2 => 1. - (1. - t) * (1. - t),
        3 => {
            if t < 0.5 {
                2. * t * t
            } else {
                1. - 2. * (1. - t) * (1. - t)
            }
        }
        _ => t,
    };
    t as f32
}
impl Step {
    fn clip_at(&self, phase: usize) -> &Actor {
        if phase == 12 {
            self.rapid_turn.as_ref().unwrap()
        } else if phase >= 9 {
            &self.moving_turns.as_ref().unwrap()[phase - 9]
        } else if phase >= 5 {
            &self.turns.as_ref().unwrap()[match phase {
                5 => 0,
                7 => 2,
                _ => 1,
            }]
        } else if phase == 4 {
            self.release.as_ref().unwrap()
        } else if phase == 0 {
            &self.clip
        } else {
            &self.locomotion.as_ref().unwrap()[phase - 1]
        }
    }
    fn locals(&self, phase: usize, seconds: f64, yaw: f32) -> Vec<Matrix> {
        let clip = self.clip_at(phase);
        let world = clip.base_world_inner(seconds, true);
        let mut local = to_local(&world, clip);
        // Body tracks include the authored actor trajectory. Native palettes remove it
        // before the actor transform is applied; otherwise translation/rotation is doubled.
        let motion_inverse = inverse(local[62]);
        for (i, bone) in clip.bones.iter().enumerate() {
            if bone.parent == 62 {
                local[i] = multiply(local[i], motion_inverse);
            }
        }
        local[62][3] = [0., 0., 0., 1.];
        let (s, c) = yaw.sin_cos();
        local[62] = multiply(
            local[62],
            [
                [c, s, 0., 0.],
                [-s, c, 0., 0.],
                [0., 0., 1., 0.],
                [0., 0., 0., 1.],
            ],
        );
        local
    }
    fn mixed_local(&self, seconds: f64) -> Vec<Matrix> {
        let mut local = self.locals(self.phase.get(), seconds, self.yaw.get());
        if let Some(b) = self.blend.borrow().as_ref() {
            for (p, a) in local.iter_mut().zip(&b.pose) {
                *p = mix(*a, *p, b.alpha);
            }
        }
        // The turning root rotates the object independently of the body-pose blend.
        if matches!(self.phase.get(), 5 | 9 | 12) {
            local[62] = self.locals(self.phase.get(), seconds, self.yaw.get())[62];
        }
        local
    }
    fn change(&self, phase: usize, word: u32, initial: bool) {
        let old_phase = self.phase.get();
        if cfg!(debug_assertions) && std::env::var_os("REJADE_TRACE_TURNS").is_some() {
            let actions = [16, 4, 17, 1, 3, 7, 8, 10, 9, 11, 12, 13, 14];
            eprintln!(
                "Prince transition: {} -> {}; word={word:08x}",
                actions[old_phase], actions[phase]
            );
        }
        let old_time = self.seconds.get().unwrap_or(0.);
        let nested = self.blend.borrow().is_some();
        let pose = if initial {
            if let Some(seed) = self.seed.borrow().as_ref() {
                let mut world = seed.clone();
                world.push(identity());
                to_local(&world, &self.clip)
            } else {
                self.locals(3, 0., 0.)
            }
        } else {
            self.mixed_local(old_time)
        };
        let end =
            f64::from(self.clip_at(old_phase).duration) / f64::from(self.clip_at(old_phase).rate);
        let target_end =
            f64::from(self.clip_at(phase).duration) / f64::from(self.clip_at(phase).rate);
        // Source selector maps normalized clip phase, never a wall-clock timeout.
        // Channel 0 retains mapped phase in native action 3, but has zero weight.
        // Newly enabled channel 1 starts at zero (observed in the root-stage capture).
        let aligned = if phase == 4 {
            0.
        } else if (word >> 16) & 3 != 0 {
            let ratio = (old_time / end).clamp(0., 1.);
            (if (word >> 16) & 1 != 0 {
                ratio
            } else {
                1. - ratio
            }) * target_end
        } else {
            0.
        };
        self.phase.set(phase);
        self.transition_word.set(word);
        if phase == 1 && old_phase != 1 {
            self.run_rate.set(12.);
        }
        self.seconds.set(Some(aligned));
        // The native cached-pose path applies when an active blend is interrupted.
        // Bit 8 suppresses outgoing evaluation; a completed clip retains its end pose.
        let outgoing = if !initial && !nested && (word & 0x00080000) == 0 && old_time < end - 1e-10
        {
            Some((old_phase, old_time, self.yaw.get()))
        } else {
            None
        };
        // Zero duration field disables native interpolation; do not invent a 1/60 s fade.
        *self.blend.borrow_mut() = if (word >> 24) & 63 == 0 {
            None
        } else {
            Some(Blend {
                word,
                ticks: 0,
                alpha: 0.,
                pose,
                outgoing,
            })
        };
    }
    pub(super) fn advance_blended(&self, direction: [f32; 2], dt: f64) {
        if !dt.is_finite() || !(0. ..=1.).contains(&dt) || dt == 0. {
            return;
        }
        let direction = normalized(direction);
        let mut pending = self.accumulator.get() + dt;
        while pending + 1e-12 >= DT {
            pending -= DT;
            if self.turns.is_some() {
                let before = self.offset.get();
                self.turn_clock.set(self.turn_clock.get() + DT);
                self.turn_tick(direction, DT);
                let after = self.offset.get();
                // Diagnostic velocity from applied source root motion, not collision-corrected game velocity.
                let speed = ((after[0] - before[0]).hypot(after[1] - before[1])) / DT as f32;
                let cached = self.turn_speed.get();
                self.turn_speed.set(if speed >= cached {
                    speed
                } else {
                    cached + (speed - cached) * (2. * DT as f32)
                });
                continue;
            }
            if self.release.is_some() {
                self.release_tick(direction, DT);
                continue;
            }
            if self.seconds.get().is_none() {
                if direction.is_none() {
                    continue;
                }
                self.change(0, self.words.unwrap()[0], true);
            } else if direction.is_none() && self.phase.get() < 2 {
                self.change(
                    2,
                    self.words.unwrap()[if self.phase.get() == 0 { 1 } else { 2 }],
                    false,
                );
            } else if direction.is_some() && self.phase.get() >= 2 {
                self.change(
                    0,
                    self.words.unwrap()[if self.phase.get() == 2 { 3 } else { 0 }],
                    false,
                );
            }
            // Heading policy remains unchanged until native turn selection is established.
            if let Some(d) = direction {
                self.yaw.set(d[0].atan2(-d[1]));
            }
            self.update_blended(DT);
        }
        self.accumulator.set(pending.max(0.));
    }
    fn update_control(&self, held: bool, dt: f64) -> usize {
        let mut control = self.control.get();
        let mode = control.update(held, dt);
        self.control.set(control);
        self.turn_mode.set(mode);
        if self.phase.get() == 1 && mode == 2 {
            self.run_rate.set(super::turn::advance_run_rate(
                self.run_rate.get(),
                dt as f32,
            ));
        }
        mode
    }
    fn release_tick(&self, direction: Option<[f32; 2]>, dt: f64) {
        if self.seconds.get().is_none() {
            if direction.is_none() {
                return;
            }
            self.change(0, self.words.unwrap()[0], true);
        }
        if self.turns.is_none() {
            if let Some(d) = direction {
                self.yaw.set(d[0].atan2(-d[1]));
            }
        }
        // Captures update the current animation before the input/controller decision.
        self.update_blended(dt);
        let mode = self.update_control(direction.is_some(), dt);
        self.select_movement(mode);
    }
    fn select_movement(&self, mode: usize) {
        let phase = self.phase.get();
        match (mode, phase) {
            (1, 0 | 1) => self.change(4, if phase == 1 { 0x0a010003 } else { 0x0a100003 }, false),
            (1, 7 | 11) => self.change(4, 0x0a100003, false),
            (0, 1 | 4 | 7 | 11) => self.change(2, 0x0a080011, false),
            (0, 0) => self.change(2, self.words.unwrap()[1], false),
            (2, 4) => self.change(1, 0x0a010004, false),
            (2, 2 | 3) => self.change(
                0,
                self.words.unwrap()[if phase == 2 { 3 } else { 0 }],
                false,
            ),
            _ => {}
        }
    }
    fn turn_tick(&self, direction: Option<[f32; 2]>, dt: f64) {
        let phase = self.phase.get();
        let initial = self.seconds.get().is_none();
        // Flags on 7/11/14 lock their authored root animation until completion.
        // Continuation 13 is interruptible; native rapid turns were captured there.
        if !matches!(phase, 5 | 9 | 12)
            && direction.is_some_and(|d| super::turn::stationary_turn(self.yaw.get(), d))
        {
            let category = if initial || phase == 3 {
                0
            } else {
                self.turn_mode.get() as i32
            };
            let action = super::turn::select(
                category,
                self.turn_speed.get(),
                0,
                self.last_moving_turn
                    .get()
                    .map_or(f64::INFINITY, |t| self.turn_clock.get() - t),
            );
            match action {
                14 if self.rapid_turn.is_some() => {
                    self.last_moving_turn.set(Some(self.turn_clock.get()));
                    self.change(12, 0x0410000e, initial);
                }
                11 if self.moving_turns.is_some() => {
                    self.last_moving_turn.set(Some(self.turn_clock.get()));
                    self.change(9, 0x0358000b, initial);
                }
                7 => self.change(5, 0x06500007, initial),
                _ => {} // Older optional packages cannot evaluate absent clips.
            }
        }
        let phase = self.phase.get();
        if phase >= 5 {
            self.update_blended(dt);
            let mode = self.update_control(direction.is_some(), dt);
            let turn_end = if self.phase.get() == 12 {
                3. / 15.
            } else {
                2. / 15.
            };
            if matches!(self.phase.get(), 5 | 9 | 12)
                && self.seconds.get().unwrap() >= turn_end - 1e-10
            {
                let moving = self.phase.get() == 9;
                let rapid = self.phase.get() == 12;
                let m = self
                    .clip_at(self.phase.get())
                    .base_world_inner(turn_end, true)[62];
                let heading = self.yaw.get() + m[0][1].atan2(m[0][0]);
                if moving
                    && self.rapid_turn.is_some()
                    && mode == 2
                    && direction.is_some_and(|d| super::turn::stationary_turn(heading, d))
                {
                    self.last_moving_turn.set(Some(self.turn_clock.get()));
                    self.change(12, 0x0410000e, false);
                    self.yaw.set(heading);
                    return;
                }
                self.change(
                    match mode {
                        0 | 1 if moving => 10,
                        _ if moving => 11,
                        0 => 6,
                        1 => 8,
                        _ => 7,
                    },
                    match mode {
                        0 if moving => 12,
                        1 if moving => 0x0040000c,
                        _ if moving => 13,
                        0 if rapid => 8,
                        0 => 0x00400008,
                        1 => 9,
                        _ => 10,
                    },
                    false,
                );
                self.yaw.set(heading);
            } else if self.phase.get() == 8 && mode == 0 {
                self.change(6, 0x00510008, false);
            } else if self.phase.get() == 8 && mode == 2 {
                self.change(1, 0x0a010004, false);
            } else {
                self.select_movement(mode);
            }
            return;
        }
        if let Some(d) = direction {
            // Native vector interpolation (5*dt), not an invented yaw fade.
            let a = self.yaw.get();
            if super::turn::stationary_turn(a, d) {
                // Compatibility steering for older bundles without the selected source clip.
                self.yaw.set(d[0].atan2(-d[1]));
                self.release_tick(direction, dt);
                return;
            }
            let t = (5. * dt as f32).min(1.);
            let v = [
                a.sin() * (1. - t) + d[0] * t,
                -a.cos() * (1. - t) + d[1] * t,
            ];
            if let Some(v) = normalized(v) {
                self.yaw.set(v[0].atan2(-v[1]));
            }
        }
        self.release_tick(direction, dt);
    }
    fn speed(&self, phase: usize) -> f64 {
        if phase == 1 && self.turns.is_some() {
            f64::from(self.run_rate.get()) / f64::from(self.clip_at(phase).rate)
        } else if phase == 4 {
            self.control.get().rate() / f64::from(self.clip_at(phase).rate)
        } else {
            1.
        }
    }
    fn update_blended(&self, dt: f64) {
        let old = self.seconds.get().unwrap();
        let end = f64::from(self.active_clip().duration) / f64::from(self.active_clip().rate);
        let speed = self.speed(self.phase.get());
        let used = dt.min((end - old).max(0.) / speed);
        let next = old + used * speed;
        let a = self.root_origin(old);
        let b = self.root_origin(next);
        let incoming = rotate(std::array::from_fn(|i| b[i] - a[i]), self.yaw.get());
        let mut delta = incoming;
        {
            let mut transition = self.blend.borrow_mut();
            if let Some(blend) = transition.as_mut() {
                let mut outgoing = [0.; 3];
                if let Some((phase, time, yaw)) = blend.outgoing {
                    let clip = self.clip_at(phase);
                    let finish = f64::from(clip.duration) / f64::from(clip.rate);
                    let end_time = (time + used * self.speed(phase)).min(finish);
                    let root = |t: f64| {
                        clip.tracks
                            .iter()
                            .find(|t| t.bone == 62 && !t.rotation)
                            .map_or([0.; 4], |track| {
                                track.sample((t * f64::from(clip.rate)) as f32)
                            })
                    };
                    let a = root(time);
                    let b = root(end_time);
                    outgoing = rotate(std::array::from_fn(|i| b[i] - a[i]), yaw);
                    blend.pose = self.locals(phase, end_time, yaw);
                    blend.outgoing = Some((phase, end_time, yaw));
                }
                blend.alpha = weight(blend.word, blend.ticks, used);
                if blend.word & 0x00080000 == 0 {
                    delta = std::array::from_fn(|i| {
                        outgoing[i] + (incoming[i] - outgoing[i]) * blend.alpha
                    });
                }
                blend.ticks = ((f64::from(blend.ticks) / 15360. + used) * 15360.).floor() as u16;
                if blend.alpha >= 1. {
                    *transition = None;
                }
            }
        }
        self.offset
            .set(std::array::from_fn(|i| self.offset.get()[i] + delta[i]));
        self.seconds.set(Some(next));
        if next >= end - 1e-12 {
            match self.phase.get() {
                0 => self.change(1, self.words.unwrap()[5], false),
                2 => self.change(3, self.words.unwrap()[4], false),
                5 | 9 | 12 => return, // controller decision after the authored turn completes
                6 | 10 => self.change(
                    3,
                    if self.transition_word.get() & 0x00400000 != 0 {
                        0x0a180001
                    } else {
                        1
                    },
                    false,
                ),
                7 | 11 => self.change(1, 0x00000004, false),
                _ => self.seconds.set(Some(0.)),
            }
            if dt - used > 1e-12 {
                self.update_blended(dt - used);
            }
        }
    }
    pub(super) fn blended_world(&self, seconds: f64) -> Vec<Matrix> {
        let local = self.mixed_local(seconds);
        let mut world = local.clone();
        for &i in &self.clip.order {
            let parent = self.clip.bones[i].parent;
            world[i] = if parent < 0 {
                local[i]
            } else {
                multiply(local[i], world[parent as usize])
            };
        }
        for m in &mut world {
            for (i, value) in m[3][..3].iter_mut().enumerate() {
                *value += self.offset.get()[i];
            }
        }
        world
    }
}
fn identity() -> Matrix {
    [
        [1., 0., 0., 0.],
        [0., 1., 0., 0.],
        [0., 0., 1., 0.],
        [0., 0., 0., 1.],
    ]
}
fn inverse(m: Matrix) -> Matrix {
    let mut result = identity();
    for i in 0..3 {
        for j in 0..3 {
            result[i][j] = m[j][i];
        }
    }
    let (rotation, translation) = result.split_at_mut(3);
    for (i, value) in translation[0][..3].iter_mut().enumerate() {
        *value = -(0..3).map(|j| m[3][j] * rotation[j][i]).sum::<f32>();
    }
    result
}
fn to_local(world: &[Matrix], clip: &Actor) -> Vec<Matrix> {
    world
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let parent = clip.bones[i].parent;
            if parent < 0 {
                *m
            } else {
                multiply(*m, inverse(world[parent as usize]))
            }
        })
        .collect()
}
// Standard rigid matrix -> unit quaternion conversion, row-vector convention.
fn rotation(m: Matrix) -> [f32; 4] {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let mut q = [0.; 4];
    if trace > 0. {
        let s = (trace + 1.).sqrt() * 2.;
        q[3] = s / 4.;
        q[0] = (m[1][2] - m[2][1]) / s;
        q[1] = (m[2][0] - m[0][2]) / s;
        q[2] = (m[0][1] - m[1][0]) / s;
    } else {
        let i = (0..3)
            .max_by(|a, b| m[*a][*a].total_cmp(&m[*b][*b]))
            .unwrap();
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        let s = (1. + m[i][i] - m[j][j] - m[k][k]).max(0.).sqrt() * 2.;
        q[i] = s / 4.;
        q[j] = (m[i][j] + m[j][i]) / s;
        q[k] = (m[i][k] + m[k][i]) / s;
        q[3] = (m[j][k] - m[k][j]) / s;
    }
    let n = q.iter().map(|x| x * x).sum::<f32>().sqrt();
    q.map(|x| x / n)
}
fn mix(a: Matrix, b: Matrix, t: f32) -> Matrix {
    if t == 0. {
        return a;
    }
    if t == 1. {
        return b;
    }
    let q = slerp(rotation(a), rotation(b), t);
    let mut m = identity();
    for (i, row) in quaternion(q).iter().enumerate() {
        m[i][..3].copy_from_slice(row);
    }
    for i in 0..3 {
        m[3][i] = a[3][i] + (b[3][i] - a[3][i]) * t;
    }
    m
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rigid_blending_and_source_clock() {
        for q in [[0., 0., 0., 1.], [0., 0., 1., 0.], [0.6, 0., 0., 0.8]] {
            let mut m = identity();
            for (i, row) in quaternion(q).iter().enumerate() {
                m[i][..3].copy_from_slice(row);
            }
            let r = quaternion(rotation(m));
            for i in 0..3 {
                for j in 0..3 {
                    assert!((r[i][j] - m[i][j]).abs() < 1e-6);
                }
            }
            let middle = mix(identity(), m, 0.5);
            let product = multiply(middle, inverse(middle));
            for (i, values) in product.iter().enumerate() {
                for (j, &value) in values.iter().enumerate() {
                    assert!((value - identity()[i][j]).abs() < 1e-6);
                }
            }
        }
        assert_eq!(duration(0x0a000010), 11. / 60.);
        assert_eq!(duration(0x0c4a0011), 13. / 60.);
        assert!((weight(0x0a000010, 0, 0.007) - 0.03818182).abs() < 1e-7);
        assert_eq!(weight(0x0a000010, 4000, 0.007), 1.);
    }
    #[test]
    #[ignore = "Requires REJADE_BLEND_SCENE with original movement assets"]
    fn original_pose_continuity_interruption_phase_and_timebase() {
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_BLEND_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        let idle = actor.evaluated_world(15.);
        step.change(0, step.words.unwrap()[0], true);
        let first = step.blended_world(0.);
        for (a, b) in idle.iter().zip(&first) {
            for i in 0..4 {
                for j in 0..4 {
                    assert!((a[i][j] - b[i][j]).abs() < 1e-4);
                }
            }
        }
        step.update_blended(0.08);
        let before = step.blended_world(step.seconds.get().unwrap());
        let position = step.offset.get();
        step.change(2, step.words.unwrap()[1], false);
        assert!((step.seconds.get().unwrap() - (1. - 0.08 / 0.5) * (11. / 15.)).abs() < 1e-9);
        assert_eq!(step.offset.get(), position);
        let after = step.blended_world(step.seconds.get().unwrap());
        for (a, b) in before.iter().zip(&after) {
            for i in 0..4 {
                for j in 0..4 {
                    assert!((a[i][j] - b[i][j]).abs() < 1e-5);
                }
            }
        }
        step.update_blended(0.016);
        let before = step.blended_world(step.seconds.get().unwrap());
        step.change(0, step.words.unwrap()[3], false);
        let after = step.blended_world(0.);
        for (a, b) in before.iter().zip(&after) {
            for i in 0..4 {
                for j in 0..4 {
                    assert!((a[i][j] - b[i][j]).abs() < 1e-5);
                }
            }
        }
        let mut reference = None;
        for hz in [30, 60, 144, 240] {
            actor.advance_step([0.; 2], false, 0.);
            for _ in 0..hz * 2 {
                actor.advance_step([0., -1.], true, 1. / hz as f64);
            }
            for _ in 0..hz {
                actor.advance_step([0.; 2], true, 1. / hz as f64);
            }
            assert_eq!(step.phase.get(), 3);
            let end = step.offset.get();
            if let Some(expected) = reference {
                assert_eq!(end, expected);
            } else {
                reference = Some(end);
            }
            assert!(end[1] < -6.);
            assert!(actor
                .positions(0.)
                .iter()
                .all(|(_, p)| p.iter().all(|x| x.is_finite())));
        }
    }
    #[test]
    #[ignore = "Requires REJADE_ROOT_CAPTURE, existing native 512-byte stage records"]
    fn native_action16_weight_and_displacement() {
        let data = std::fs::read(std::env::var("REJADE_ROOT_CAPTURE").unwrap()).unwrap();
        assert_eq!(data.len() % 512, 0);
        let u = |r: &[u8], at| u32::from_le_bytes(r[at..at + 4].try_into().unwrap());
        let f = |r: &[u8], at| f32::from_bits(u(r, at));
        let mut rows = std::collections::BTreeMap::<u32, [Option<&[u8]>; 4]>::new();
        for row in data.as_chunks::<512>().0 {
            if u(row, 12) == 16 && u(row, 8) < 4 {
                rows.entry(u(row, 0)).or_default()[u(row, 8) as usize] = Some(row);
            }
        }
        let mut count = 0;
        let mut max_error = 0f64;
        for row in rows.values() {
            if let [Some(a), Some(b), Some(c), Some(d)] = row {
                let dt = f(a, 32);
                if dt <= 0. {
                    continue;
                }
                let ticks = u16::from_le_bytes(a[366..368].try_into().unwrap());
                let word = u32::from(a[365]) << 24;
                let alpha = if u(a, 28) & 0x200 != 0 {
                    weight(word, ticks, f64::from(dt))
                } else {
                    1.
                };
                let error = (0..3)
                    .map(|i| {
                        let candidate =
                            f64::from(f(c, 96 + 4 * i) - f(b, 96 + 4 * i)) * f64::from(alpha);
                        (candidate - f64::from(f(d, 36 + 4 * i)) * f64::from(dt)).powi(2)
                    })
                    .sum::<f64>()
                    .sqrt();
                max_error = max_error.max(error);
                count += 1;
            }
        }
        assert_eq!(count, 136);
        assert!(max_error < 0.000006, "{max_error}");
        eprintln!("Native action16: {count} updates, maximum displacement residual {max_error}");
    }
    #[test]
    #[ignore = "Requires REJADE_TURN_SCENE with turn14"]
    fn rapid_transition_retains_pose_and_accumulated_position() {
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_TURN_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        actor.evaluated_world(15.);
        actor.advance_step([0., -1.], true, 1.);
        actor.advance_step([0., -1.], true, 1.);
        actor.advance_step([0., 1.], true, 0.216);
        assert_eq!(step.phase.get(), 11);
        let before = step.blended_world(step.seconds.get().unwrap());
        let position = step.offset.get();
        step.change(12, 0x0410000e, false);
        let after = step.blended_world(0.);
        assert_eq!(position, step.offset.get());
        for (a, b) in before.iter().zip(after.iter()) {
            for i in 0..4 {
                for j in 0..4 {
                    assert!((a[i][j] - b[i][j]).abs() < 0.00001);
                }
            }
        }
        assert!((duration(0x0410000e) - 5. / 60.).abs() < 1e-12);
    }
    #[test]
    #[ignore = "Requires REJADE_TURN_SCENE and REJADE_BODY_REFERENCE"]
    fn original_gpu_pelvis_removes_actor_trajectory() {
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_TURN_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        let bytes = std::fs::read(std::env::var("REJADE_BODY_REFERENCE").unwrap()).unwrap();
        assert_eq!(bytes.len() % 72, 0);
        let mut error = 0f32;
        for row in bytes.as_chunks::<72>().0 {
            let action = u32::from_le_bytes(row[0..4].try_into().unwrap());
            let t = f32::from_le_bytes(row[4..8].try_into().unwrap());
            let phase = match action {
                7 => 5,
                10 => 7,
                11 => 9,
                13 => 11,
                14 => 12,
                _ => panic!("Unexpected reference action"),
            };
            let root = step.locals(phase, f64::from(t) / 15., 0.)[0];
            for (i, values) in root.iter().enumerate() {
                for (j, &value) in values.iter().enumerate() {
                    let offset = 8 + (i * 4 + j) * 4;
                    let expected = f32::from_le_bytes(row[offset..offset + 4].try_into().unwrap());
                    error = error.max((value - expected).abs());
                }
            }
        }
        eprintln!(
            "{} GPU pelvis samples; maximum matrix residual {error}",
            bytes.len() / 72
        );
        assert_eq!(bytes.len() / 72, 237);
        assert!(error < 0.0002);
    }
    #[test]
    #[ignore = "Requires REJADE_TURN_SCENE"]
    fn running_loop_has_no_body_reset_or_double_translation() {
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_TURN_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        step.change(1, 4, false);
        let root_start = step.blended_world(0.)[0][3];
        let end = 10. / 12.;
        step.update_blended(end - 0.000001);
        let before = step.blended_world(step.seconds.get().unwrap())[0][3];
        step.update_blended(0.000002);
        let after = step.blended_world(step.seconds.get().unwrap())[0][3];
        for i in 0..3 {
            assert!((before[i] - after[i]).abs() < 0.0001);
        }
        assert!((after[1] - root_start[1] - step.offset.get()[1]).abs() < 0.0001);
    }
    #[test]
    #[ignore = "Requires REJADE_TURN_SCENE"]
    fn release_inside_continuation_does_not_restart_running() {
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_TURN_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        for hz in [30, 60, 144, 240] {
            actor.advance_step([0.; 2], false, 0.);
            actor.evaluated_world(15.);
            for _ in 0..hz * 2 {
                actor.advance_step([0., -1.], true, 1. / hz as f64);
            }
            actor.advance_step([0., 1.], true, 0.216);
            assert_eq!(step.phase.get(), 11);
            actor.advance_step([0.; 2], true, 0.008);
            assert_eq!(step.phase.get(), 4);
            assert_eq!(step.transition_word.get(), 0x0a100003);
            for _ in 0..hz * 2 {
                actor.advance_step([0.; 2], true, 1. / hz as f64);
            }
            assert_eq!(step.phase.get(), 3);
            let stopped = step.offset.get();
            for _ in 0..hz {
                actor.advance_step([0.; 2], true, 1. / hz as f64);
            }
            assert_eq!(step.offset.get(), stopped);
        }
    }
}
