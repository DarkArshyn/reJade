//! Read-only face queries for the PC menu balcony. See the 2026-12-17 observation.
use crate::{invalid, session::Session};
use std::io;

type Vec3 = [f32; 3];
type Triangle = [Vec3; 3];

pub struct Balcony {
    translation: Vec3,
    floor: [Triangle; 3],
    wall: Triangle,
    normal: Vec3,
    property: u16,
}

#[derive(Debug)]
pub struct Sample {
    pub root: Vec3,
    /// XY footprint in faces 10, 11 and 12. This does not select a support.
    pub floor: [bool; 3],
    pub floor_z: f32,
    /// Lower sphere intersections in the same order as the footprints.
    pub floor_hits: [Option<FaceHit>; 3],
    pub face42: Option<FaceHit>,
}

#[derive(Debug)]
pub struct FaceHit {
    /// Obstacle-local intersection of the lower sphere diameter and the sampled face.
    pub point: Vec3,
    normal: Vec3,
    depth: f32,
    property: u16,
}

impl FaceHit {
    /// Evaluate the captured interior branch. A suppressed contact has no
    /// usable correction. A shallow contact has a zero vector. Supply
    /// the previous local center and the actual collision filter state.
    pub fn response(&self, previous: Vec3, collision_byte: u8, mask: u16) -> Option<Vec3> {
        if self.normal[2] == 0. && collision_byte & 4 != 0 && self.property & mask == 0 {
            return None;
        }
        if !previous.iter().all(|v| v.is_finite())
            || dot(sub(previous, self.point), self.normal) <= 0.
        {
            return None;
        }
        Some(self.correction())
    }

    fn correction(&self) -> Vec3 {
        if self.depth < 0.001 {
            return [0.; 3];
        }
        self.normal.map(|n| n * (self.depth + 0.00001))
    }
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: Vec3, b: Vec3) -> f64 {
    let product = |i: usize| f64::from(a[i]) * f64::from(b[i]);
    product(0) + product(2) + product(1)
}
// Test strict interiors only. Shared boundaries do not imply native edge selection.
fn inside(t: Triangle, p: Vec3) -> bool {
    let u = sub(t[1], t[0]);
    let v = sub(t[2], t[0]);
    let w = sub(p, t[0]);
    let uu = dot(u, u);
    let vv = dot(v, v);
    let uv = dot(u, v);
    let a = dot(w, u) * vv - dot(w, v) * uv;
    let b = dot(w, v) * uu - dot(w, u) * uv;
    a > 0. && b > 0. && a + b < uu * vv - uv * uv
}
impl Balcony {
    /// Bound reads to the size of the observed PC bundle.
    pub fn load(path: &std::path::Path) -> io::Result<Self> {
        use io::Read;
        const SIZE: u64 = 4_469_220;
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(SIZE + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 != SIZE {
            return Err(invalid("Expected the decoded PC FF000CB9 bundle"));
        }
        Self::decode(&bytes)
    }

    /// Only the measured decoded FF000CB9 record stream is supported.
    pub fn decode(mut data: &[u8]) -> io::Result<Self> {
        let error = || invalid("Unsupported balcony collision data");
        let mut parts = [None; 4];
        while !data.is_empty() {
            let (header, tail) = data.split_at_checked(12).ok_or_else(error)?;
            let (payload, next) = tail
                .split_at_checked(word(header, 0) as usize)
                .ok_or_else(error)?;
            if word(header, 4) != 0xeeffc099 {
                return Err(error());
            }
            if let Some(i) = [0x30000cd9, 0x30000d18, 0x30000d19, 0xcc000228]
                .iter()
                .position(|&id| id == word(header, 8))
            {
                if parts[i]
                    .replace(payload)
                    .is_some_and(|prior| prior != payload)
                {
                    return Err(error());
                }
            }
            data = next;
        }
        let [Some(owner), Some(link), Some(mesh), Some(table)] = parts else {
            return Err(error());
        };
        if owner.len() != 217215
            || &owner[..4] != b".gao"
            || word(owner, 16) != 29
            || &owner[20..49] != b"Menu3D_FarahRoom_Balcony.gao\0"
            || word(owner, owner.len() - 4) != 0x30000d18
            || link.len() != 8
            || word(link, 0) != 0xff01
            || word(link, 4) != 0x30000d19
            || mesh.len() != 4614
            || word(mesh, 0) != 0xcc000228
            || mesh[4..6] != [5, 9]
            || word(mesh, 6) != 84
            || word(mesh, 1018) != 130
            || word(mesh, 2582) != 1
            || word(mesh, 2586) != 130
            || word(mesh, 2590) != 368
            || table.len() != 1184
            || word(table, 0) != 59
            || word(table, 232) != 368
        {
            return Err(error());
        }
        let vector = |bytes: &[u8], at| -> Vec3 {
            std::array::from_fn(|i| f32::from_bits(word(bytes, at + 4 * i)))
        };
        for i in 0..3 {
            if vector(owner, 59 + 16 * i) != std::array::from_fn(|j| if i == j { 1. } else { 0. }) {
                return Err(error());
            }
        }
        let translation = vector(owner, 107);
        let triangle = |id: usize, ids: [usize; 3]| -> io::Result<Triangle> {
            for (i, index) in ids.iter().enumerate() {
                let at = 2594 + 6 * id + 2 * i;
                if usize::from(u16::from_le_bytes([mesh[at], mesh[at + 1]])) != *index {
                    return Err(error());
                }
            }
            Ok(ids.map(|i| vector(mesh, 10 + 12 * i)))
        };
        let floor = [
            triangle(10, [13, 14, 1])?,
            triangle(11, [13, 1, 2])?,
            triangle(12, [13, 2, 6])?,
        ];
        let wall = triangle(42, [34, 33, 14])?;
        let normal = vector(mesh, 1022 + 42 * 12);
        if !translation
            .iter()
            .chain(normal.iter())
            .chain(floor.iter().flatten().flatten())
            .chain(wall.iter().flatten())
            .all(|n| n.is_finite())
            || (10..=12).any(|i| vector(mesh, 1022 + 12 * i) != [0., 0., 1.])
            || floor.iter().flatten().any(|p| p[2] != floor[0][0][2])
            || normal[2] != 0.
            || dot(normal, normal) == 0.
            || word(table, 1152) as u16 != 0
        {
            return Err(error());
        }
        Ok(Self {
            translation,
            floor,
            wall,
            normal,
            property: word(table, 1152) as u16,
        })
    }

    /// Query a placed root in world coordinates without advancing animation.
    pub fn sample(&self, root: Vec3) -> Sample {
        let local = sub(root, self.translation);
        let floor = self.floor.map(|tri| inside(tri, local));
        let center = self.center(root);
        Sample {
            root,
            floor,
            floor_z: self.translation[2] + self.floor[0][0][2],
            floor_hits: self
                .floor
                .map(|tri| self.intersect(center, tri, [0., 0., 1.])),
            face42: self.intersect(center, self.wall, self.normal),
        }
    }

    /// The captured lower primitive has radius 0.5 in obstacle-local units.
    pub fn lower_face(&self, center: Vec3, face: u32) -> Option<FaceHit> {
        match face {
            10..=12 => self.intersect(center, self.floor[(face - 10) as usize], [0., 0., 1.]),
            42 => self.intersect(center, self.wall, self.normal),
            _ => None,
        }
    }

    fn intersect(&self, center: Vec3, triangle: Triangle, n: Vec3) -> Option<FaceHit> {
        let start = std::array::from_fn(|i| center[i] + 0.5 * n[i]);
        let delta = sub(sub(start, n), start);
        // Keep the observed single-precision stores between wider products.
        let denom = dot(delta, n) as f32;
        if denom.abs() < 0.00001 {
            return None;
        }
        let time = (dot(sub(triangle[0], start), n) as f32) / denom;
        if !(0. ..=1.).contains(&time) {
            return None;
        }
        let point = std::array::from_fn(|i| start[i] + delta[i] * time);
        let separation = sub(center, point);
        if !inside(triangle, point) || dot(separation, n) < 0. {
            return None;
        }
        let distance = (dot(separation, separation) as f32).sqrt();
        let depth = ((0.5 - f64::from(distance)) / dot(n, n)) as f32;
        Some(FaceHit {
            point,
            normal: n,
            depth,
            property: self.property,
        })
    }
}
fn word(data: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(data[i..i + 4].try_into().unwrap())
}

/// One explicit lower-sphere retry, with the original horizontal adjustment.
/// The caller supplies the retry context. This does not schedule retries.
#[derive(Debug)]
pub struct SideRetry {
    pub proposed: Vec3,
    pub correction: Vec3,
    pub direct: Vec3,
    pub adjusted: Vec3,
}

impl Balcony {
    fn center(&self, root: Vec3) -> Vec3 {
        let mut c = sub(root, self.translation);
        c[2] = (root[2] + 0.5) - self.translation[2];
        c
    }

    // Only the observed masked duplicate followed by one ordinary interior.
    /// Replay a captured face 42 pair after preprocessing. Previous center
    /// is obstacle-local and the proposed actor root is in world space.
    pub fn retry_pair(&self, previous: Vec3, proposed: Vec3, flags: [u32; 2]) -> Option<SideRetry> {
        if flags != [0x10a1, 0xa1] {
            return None;
        }
        self.side_retry(previous, proposed)
    }
    fn side_retry(&self, previous: Vec3, proposed: Vec3) -> Option<SideRetry> {
        let hit = self.lower_face(self.center(proposed), 42)?;
        // 006B1C60 clears bit 0x04 before the retry. Property is zero in this bundle.
        let correction = hit.response(previous, 0, 0x2cc4)?;
        if correction == [0.; 3] {
            return None;
        }
        let direct = std::array::from_fn(|i| proposed[i] + correction[i]);
        // The third set of primitive tests emitted no further side contact.
        if self.lower_face(self.center(direct), 42).is_some() {
            return None;
        }
        let mut adjusted = direct;
        for (x, n) in adjusted[..2].iter_mut().zip(self.normal) {
            *x += n * (-0.005);
        }
        Some(SideRetry {
            proposed,
            correction,
            direct,
            adjusted,
        })
    }
}

impl Session {
    /// Structural check for the Full movement profile, not asset identity.
    pub fn supports_balcony_retry(&self) -> bool {
        self.scene()
            .and_then(|s| s.actor.as_ref())
            .is_some_and(|actor| actor.supports_balcony_retry())
    }

    /// Explicit experiment on the prepared balcony. Request the measured retry
    /// context for a moving sample on face 10. No native dispatch is inferred.
    pub fn prince_step_side_retry(
        &self,
        geometry: &Balcony,
        direction: [f32; 2],
        enabled: bool,
        dt: f64,
        camera: [f32; 13],
    ) -> Option<(SideRetry, Vec3)> {
        let previous = self.balcony_contacts(geometry);
        self.prince_step(direction, enabled, dt, camera);
        let previous = previous?;
        let proposed = self.balcony_contacts(geometry)?;
        if !enabled
            || !previous.floor[0]
            || !proposed.floor[0]
            || previous.root[..2] == proposed.root[..2]
            || proposed.root[2] != proposed.floor_z
        {
            return None;
        }
        let retry = geometry.side_retry(geometry.center(previous.root), proposed.root)?;
        let delta = std::array::from_fn(|i| retry.adjusted[i] - proposed.root[i]);
        let written = self.scene()?.actor.as_ref()?.apply_balcony_xy(delta)?;
        Some((retry, written))
    }

    pub fn balcony_contacts(&self, geometry: &Balcony) -> Option<Sample> {
        let root = self.scene()?.actor.as_ref()?.placed_step_origin()?;
        Some(geometry.sample(root))
    }
}

/// Bounded CPU replay for the PC balcony. The search has already run.
/// Inputs are the previous collision transform translation, the proposed
/// world root, the initial collision word and ordered lower-sphere
/// emissions (face, flags) before preprocessing. Unknown cases return None.
#[derive(Debug)]
pub struct ContactReplay {
    pub floor_word: u16,
    pub retry_word: Option<u16>,
    pub floor_position: Vec3,
    pub side: Option<SideRetry>,
    pub restored: bool,
    pub final_position: Vec3,
}

impl Balcony {
    /// Reconstruct the 006B1A8A branch for an eligible moving object
    /// (object flag 4, signed motion flags, otherwise clear collision word).
    /// Use the motion component at integration, before primitive callbacks.
    pub fn replay_entry_word(
        object_flags: u32,
        initial_word: u16,
        flags: u32,
        velocity: [f32; 2],
        scale: f32,
        history: Vec3,
        proposed: Vec3,
    ) -> Option<u16> {
        if object_flags & 4 == 0 || initial_word != 0 || flags & 0x80000000 == 0 {
            return None;
        }
        let restore = flags & 0x400000 != 0
            && (0..2).all(|i| {
                (velocity[i] * scale).abs() < 0.001 && (history[i] - proposed[i]).abs() < 0.001
            });
        Some(if restore { 0x8000 } else { 0 })
    }

    pub fn replay_contacts(
        &self,
        history: Vec3,
        proposed: Vec3,
        entry: u16,
        emitted: &[(u32, u32)],
    ) -> Option<ContactReplay> {
        if !matches!(entry, 0 | 0x8000) {
            return None;
        }
        // For identical floor duplicates the first survives. An emitted
        // suppressed lateral record requests 0x10 even though its vector is stale.
        let &(face, 0x61) = emitted.first()? else {
            return None;
        };
        if !matches!(face, 10 | 12) {
            return None;
        }
        let floor = (face, 0x61);
        let rejected = (42, 0x800010a1);
        let pending = if emitted == [floor] || emitted == [floor, floor] {
            false
        } else if face == 10
            && (emitted == [floor, rejected] || emitted == [floor, rejected, floor, rejected])
        {
            true
        } else {
            return None;
        };
        let previous = self.center(history);
        let center = self.center(proposed);
        let ground = self
            .lower_face(center, face)?
            .response(previous, 0, 0x2cc4)?;
        if ground == [0.; 3] {
            return None;
        }
        let floor_position = std::array::from_fn(|i| proposed[i] + ground[i]);
        let side = if pending {
            let initial = self.lower_face(center, 42)?;
            if initial.response(previous, 4, 0x2cc4).is_some() {
                return None;
            }
            // Revisit after the floor write with bit 0x04 cleared. The
            // ordinary lateral correction requests 0x40. side_retry checks
            // the updated center again and declines unresolved intersections.
            Some(self.side_retry(previous, floor_position)?)
        } else {
            None
        };
        let restored = entry & 0x8000 != 0;
        let final_position = if restored {
            let current = side.as_ref().map_or(floor_position, |s| s.direct);
            std::array::from_fn(|i| current[i] + (history[i] - current[i]))
        } else {
            side.as_ref().map_or(floor_position, |s| s.adjusted)
        };
        // Floor bit plus the suppressed side request (0068FBB0).
        // 006B1C60 clears 0x04 and applies 0xfc0f before the
        // selected side sets 0x4000 and requests 0x40.
        let floor_word = entry | 4 | if pending { 0x10 } else { 0 };
        Some(ContactReplay {
            floor_word,
            retry_word: pending.then_some((floor_word & 0xfc0b) | 0x4040),
            floor_position,
            side,
            restored,
            final_position,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_then_direct_is_one_write_before_adjustment() {
        let g = geometry();
        let root = [2.25, 3.5, 4.];
        let r = g.retry_pair([1.; 3], root, [0x10a1, 0xa1]).unwrap();
        assert_eq!(r.direct, [2.50001, 3.5, 4.]);
        assert_eq!(r.adjusted, [2.50001_f32 - 0.005, 3.5, 4.]);
    }

    #[test]
    fn unsupported_pairs_and_back_side_do_not_write() {
        let g = geometry();
        for flags in [[0xa1, 0x10a1], [0x800010a1; 2], [0xa1; 2], [0x10a1; 2]] {
            assert!(g.retry_pair([1.; 3], [2.25, 3.5, 4.], flags).is_none());
        }
        assert!(g
            .retry_pair([-1.; 3], [2.25, 3.5, 4.], [0x10a1, 0xa1])
            .is_none());
        assert!(Session::default()
            .prince_step_side_retry(&g, [0.; 2], true, 0.01, [0.; 13])
            .is_none());
    }

    #[test]
    #[ignore = "Requires private PC contact streams and decoded balcony"]
    fn native_retry_positions() {
        use std::{collections::BTreeMap, path::Path};
        let load = |name| std::fs::read(std::env::var_os(name).unwrap()).unwrap();
        let g = Balcony::load(Path::new(
            &std::env::var_os("REJADE_BALCONY_CONTACTS").unwrap(),
        ))
        .unwrap();
        let stages = load("REJADE_CONTACT_STAGES");
        let records = load("REJADE_CONTACT_RECORDS");
        let primitives = load("REJADE_CONTACT_PRIMITIVES");
        assert_eq!(stages.len() % 512, 0);
        assert_eq!(primitives.len() % 512, 0);
        let vector = |r: &[u8], at: usize| -> Vec3 {
            std::array::from_fn(|i| f32::from_bits(word(r, at + 4 * i)))
        };
        let mut frames = BTreeMap::<u32, Vec<_>>::new();
        for r in records
            .as_chunks::<128>()
            .0
            .iter()
            .map(|r| &r[..])
            .filter(|r| word(r, 4) == 20)
        {
            frames.entry(word(r, 0)).or_default().push(r);
        }
        let mut tests = BTreeMap::<u32, Vec<_>>::new();
        for r in primitives
            .as_chunks::<512>()
            .0
            .iter()
            .map(|r| &r[..])
            .filter(|r| word(r, 4) == 31 && vector(r, 272) == [0., 0., 0.5])
        {
            tests.entry(word(r, 0)).or_default().push(r);
        }
        let mut count = 0;
        for r in stages
            .as_chunks::<512>()
            .0
            .iter()
            .map(|r| &r[..])
            .filter(|r| word(r, 8) == 11)
        {
            let t = word(r, 0);
            let Some(list) = frames.get(&t) else { continue };
            let [floor, rejected, duplicate, other, masked, selected] = list.as_slice() else {
                continue;
            };
            if word(selected, 84) != 42 {
                continue;
            }
            assert_eq!(
                [floor, rejected, duplicate, other, masked, selected]
                    .map(|x| (word(x, 84), word(x, 80))),
                [
                    (10, 0x61),
                    (42, 0x800010a1),
                    (10, 0x1061),
                    (42, 0x800010a1),
                    (42, 0x10a1),
                    (42, 0xa1)
                ]
            );
            let p = &tests[&t];
            assert_eq!(p.len(), 3);
            let previous = vector(p[0], 88);
            let ground = g
                .lower_face(vector(p[0], 76), 10)
                .unwrap()
                .response(previous, 0, 0x2cc4)
                .unwrap();
            let start = vector(p[0], 404);
            let mid = std::array::from_fn(|i| start[i] + ground[i]);
            assert_eq!(mid.map(f32::to_bits), vector(p[1], 404).map(f32::to_bits));
            let hit = g.lower_face(vector(p[0], 76), 42).unwrap();
            assert!(hit.response(previous, 4, 0x2cc4).is_none());
            let result = g
                .retry_pair(
                    vector(p[1], 88),
                    mid,
                    [word(masked, 80), word(selected, 80)],
                )
                .unwrap();
            assert_eq!(
                result.correction.map(f32::to_bits),
                vector(selected, 52).map(f32::to_bits)
            );
            assert_eq!(
                result.direct.map(f32::to_bits),
                vector(p[2], 404).map(f32::to_bits)
            );
            assert_eq!(
                &result.adjusted.map(f32::to_bits)[..2],
                &vector(r, 96).map(f32::to_bits)[..2]
            );
            count += 1;
        }
        assert_eq!(
            (records.len(), count),
            match records.len() {
                1137024 => (1137024, 166),
                788480 => (788480, 382),
                _ => panic!("Unknown capture"),
            }
        );
    }

    #[test]
    #[ignore = "Requires the prepared Full menu and balcony"]
    fn side_retry_changes_motion_until_reset() {
        use std::path::PathBuf;
        let path = |n| PathBuf::from(std::env::var_os(n).unwrap());
        let load = || crate::Scene::load(&path("REJADE_FULL_SCENE")).unwrap();
        let mut scene = load();
        let mut menu =
            crate::native_ui::NativeMenu::load(&path("REJADE_FULL_UI"), &mut scene).unwrap();
        menu.time = Some(9.);
        let camera = menu.camera();
        let g = Balcony::load(&path("REJADE_BALCONY_CONTACTS")).unwrap();
        let s = Session::new(Some(scene));
        let baseline = Session::new(Some(load()));
        let root = |session: &Session| session.balcony_contacts(&g).unwrap().root;
        let first = root(&s);
        let mut changed = false;
        for _ in 0..28 {
            let axis = [0., -1.];
            baseline.prince_step(axis, true, 1. / 60., camera);
            if let Some((retry, written)) =
                s.prince_step_side_retry(&g, axis, true, 1. / 60., camera)
            {
                assert_eq!(written, root(&s));
                assert_ne!(written, retry.proposed);
                assert_eq!(written[2], retry.proposed[2]);
                changed = true;
            }
            if !changed {
                assert_eq!(root(&s), root(&baseline));
            }
        }
        assert!(changed);
        assert_ne!(root(&s), root(&baseline));
        let stopped = root(&s);
        assert!(s
            .prince_step_side_retry(&g, [0.; 2], true, 0., camera)
            .is_none());
        assert_eq!(stopped, root(&s));
        assert!(s
            .prince_step_side_retry(&g, [0.; 2], false, 0., camera)
            .is_none());
        assert_eq!(first, root(&s));
    }
    #[test]
    fn entry_uses_both_horizontal_components_and_motion_flags() {
        let entry = |flags, y, x| {
            Balcony::replay_entry_word(4, 0, flags, [0., y], 0.5, [0.; 3], [x, 0., 1.])
        };
        for (object, initial) in [(0, 0), (4, 1), (4, 0x8000)] {
            assert_eq!(
                Balcony::replay_entry_word(
                    object, initial, 0x80400000, [0.; 2], 1., [0.; 3], [0.; 3]
                ),
                None
            );
        }
        let below = 0.001_f32.next_down();
        for axis in 0..2 {
            for sign in [-1., 1.] {
                for (value, expected) in [(below, 0x8000), (0.001, 0), (0.001_f32.next_up(), 0)] {
                    let mut motion = [0.; 2];
                    let mut history = [0.; 3];
                    motion[axis] = sign * value * 2.;
                    history[axis] = sign * value;
                    assert_eq!(
                        Balcony::replay_entry_word(4, 0, 0x80400000, motion, 0.5, [0.; 3], [0.; 3]),
                        Some(expected)
                    );
                    assert_eq!(
                        Balcony::replay_entry_word(4, 0, 0x80400000, [0.; 2], 1., history, [0.; 3]),
                        Some(expected)
                    );
                }
            }
        }
        assert_eq!(entry(0, 0., 0.), None);
        assert_eq!(entry(0x80000000, 0., 0.), Some(0));
        assert_eq!(entry(0x80400000, 0., 0.), Some(0x8000));
        assert_eq!(entry(0x80400000, -0.002, 0.), Some(0));
        assert_eq!(entry(0x80400000, 0., 0.001), Some(0));
    }
    #[test]
    fn floor_does_not_request_a_side_retry_by_itself() {
        let g = geometry();
        let p = [2.25, 3.5, 3.9];
        let h = [2.6, 3.5, 4.];
        let r = g.replay_contacts(h, p, 0, &[(10, 0x61)]).unwrap();
        assert!(r.side.is_none());
        assert_eq!(r.final_position, r.floor_position);
        assert!(g.replay_contacts(h, p, 0, &[(10, 0x62)]).is_none());
    }
    #[test]
    fn retry_retains_history_until_the_final_scan() {
        let g = geometry();
        let p = [2.25, 3.5, 3.9];
        let h = [2.6, 3.5, 4.];
        let events = [(10, 0x61), (42, 0x800010a1)];
        for unsupported in [
            &events[..0],
            &events[1..],
            &[(11, 0x61)],
            &[(12, 0x61), events[1]],
            &[events[0], (42, 0xa1)],
            &[events[1], events[0]],
            &[events[0], events[0], events[1]],
        ] {
            assert!(g.replay_contacts(h, p, 0, unsupported).is_none());
        }
        let r = g.replay_contacts(h, p, 0x8000, &events).unwrap();
        assert_eq!((r.floor_word, r.retry_word), (0x8014, Some(0xc040)));
        assert!(r.side.is_some() && r.restored);
        assert_eq!(r.final_position, h);
        let direct = g.replay_contacts(h, p, 0, &events.repeat(2)).unwrap();
        assert_eq!(direct.final_position, direct.side.unwrap().adjusted);
        assert!(g.replay_contacts(h, p, 4, &events).is_none());
    }
    #[test]
    #[ignore = "Requires the qualified PC scheduling capture and decoded balcony"]
    fn captured_schedule() {
        use std::{collections::BTreeMap, path::PathBuf};
        let path = |n| PathBuf::from(std::env::var_os(n).unwrap());
        let load = |suffix: &str, size: usize| {
            let bytes = std::fs::read(
                path("REJADE_RETRY_CAPTURE").join(format!("prince-contact-exit-{suffix}.bin")),
            )
            .unwrap();
            assert_eq!(bytes.len() % size, 0, "partial {suffix} record");
            bytes
        };
        let g = Balcony::load(&path("REJADE_BALCONY_CONTACTS")).unwrap();
        let vec =
            |r: &[u8], i| -> Vec3 { std::array::from_fn(|j| f32::from_bits(word(r, i + 4 * j))) };
        let mut events = BTreeMap::<u32, Vec<_>>::new();
        let mut visits = BTreeMap::<u32, Vec<_>>::new();
        let mut queue = BTreeMap::<u32, Vec<_>>::new();
        for r in load("attribution", 160).as_chunks::<160>().0 {
            if word(r, 144) == 0 {
                events
                    .entry(word(r, 0))
                    .or_default()
                    .push((word(r, 132), word(r, 128)));
            }
        }
        let primitives = load("primitive", 512);
        for r in primitives.as_chunks::<512>().0 {
            if word(r, 4) == 31 && vec(r, 272) == [0., 0., 0.5] {
                visits.entry(word(r, 0)).or_default().push(&r[..]);
            }
        }
        for r in load("records", 128).as_chunks::<128>().0 {
            if word(r, 4) == 20 {
                queue.entry(word(r, 0)).or_default().push((
                    word(r, 108),
                    word(r, 112),
                    word(r, 116),
                ));
            }
        }
        let motion = load("integrator", 256);
        let mut inputs = BTreeMap::new();
        // One before/after pair per frame. Use the post-integration sample.
        assert_eq!(motion.len() % 512, 0);
        for pair in motion.as_chunks::<512>().0 {
            let (before, after) = pair.split_at(256);
            let t = word(before, 0);
            assert_eq!((word(before, 4), word(after, 4), word(after, 0)), (0, 1, t));
            assert!(inputs.insert(t, after).is_none());
        }
        let stages = load("stages", 512);
        let mut roots = BTreeMap::new();
        for r in stages.as_chunks::<512>().0 {
            let key = (word(r, 0), word(r, 8));
            if matches!(key.1, 10 | 11) {
                assert!(roots.insert(key, r).is_none());
            }
        }
        assert_eq!(visits.len(), 1225);
        for (&t, p) in &visits {
            let m = inputs[&t];
            let root = roots[&(t, 10)];
            assert_eq!(word(root, 24), word(m, 28));
            for (pass, visit) in p.iter().enumerate() {
                assert_eq!(word(visit, 28) as usize, pass);
            }
            let [x, y, _] = vec(m, 40);
            let predicted = Balcony::replay_entry_word(
                word(root, 24),
                u16::try_from(word(root, 492)).unwrap(),
                word(m, 16),
                [x, y],
                f32::from_bits(word(m, 36)),
                vec(p[0], 336),
                vec(p[0], 404),
            );
            assert_eq!(predicted.map(u32::from), Some(word(p[0], 424)), "entry {t}");
        }
        let mut counts = [0; 4];
        for r in stages.as_chunks::<512>().0 {
            if word(r, 8) != 11 {
                continue;
            }
            let t = word(r, 0);
            let Some(p) = visits.get(&t) else { continue };
            let Some(input) = events.get(&t) else {
                continue;
            };
            if input.iter().any(|&(_, f)| !matches!(f, 0x61 | 0x800010a1)) {
                continue;
            }
            let entry = word(p[0], 424);
            let result = g
                .replay_contacts(vec(p[0], 336), vec(p[0], 404), entry as u16, input)
                .unwrap_or_else(|| panic!("frame {t}"));
            let side = result.side.is_some();
            counts[2 * usize::from(side) + usize::from(result.restored)] += 1;
            assert_eq!(p.len(), if side { 3 } else { 1 });
            let records = &queue[&t];
            let retries = if side { input.len() / 2 } else { 0 };
            assert_eq!(records.len(), input.len() + retries);
            for (i, &(pass, flags, size)) in records.iter().enumerate() {
                assert_eq!(pass, u32::from(i >= input.len()));
                assert_eq!(size, u32::from(side));
                assert_eq!(
                    flags,
                    u32::from(match pass {
                        0 => result.floor_word,
                        1 => result.retry_word.unwrap(),
                        _ => panic!(),
                    })
                );
            }
            if let Some(s) = result.side {
                assert_eq!(
                    result.floor_position.map(f32::to_bits),
                    vec(p[1], 404).map(f32::to_bits)
                );
                assert_eq!(s.direct.map(f32::to_bits), vec(p[2], 404).map(f32::to_bits));
            }
            assert_eq!(
                result.final_position.map(f32::to_bits),
                vec(r, 96).map(f32::to_bits),
                "frame {t}"
            );
        }
        assert_eq!(counts, [31, 1140, 25, 22]);
    }
    fn geometry() -> Balcony {
        let t = [[0., 0., 0.], [2., 0., 0.], [0., 2., 0.]];
        Balcony {
            translation: [2., 3., 4.],
            floor: [t; 3],
            wall: [[0., 0., 0.], [0., 2., 0.], [0., 0., 2.]],
            normal: [1., 0., 0.],
            property: 0,
        }
    }
    #[test]
    fn diameter_and_rejection_are_separate() {
        let g = geometry();
        let hit = g.lower_face([0.25, 0.5, 0.5], 42).unwrap();
        assert_eq!(hit.point, [0., 0.5, 0.5]);
        assert_eq!(hit.response([1.; 3], 0, 0x2cc4), Some([0.25001, 0., 0.]));
        assert_eq!(hit.response([1.; 3], 4, 0x2cc4), None);
        assert_eq!(hit.response([-1.; 3], 0, 0x2cc4), None);
        for p in [
            [0.6, 0.5, 0.5],
            [-0.1, 0.5, 0.5],
            [0.2, 0., 0.5],
            [0.2, 1.1, 1.1],
        ] {
            assert!(g.lower_face(p, 42).is_none());
        }
    }
    #[test]
    fn shallow_floor_hit_is_distinct_from_rejection() {
        let g = geometry();
        let hit = g.lower_face([0.5, 0.5, 0.4995], 10).unwrap();
        assert_eq!(hit.response([1.; 3], 4, 0x2cc4), Some([0.; 3]));
        assert!(g.lower_face([0.5, 0.5, 0.51], 10).is_none());
        assert!(g.lower_face([0.5, 0.5, 0.4], 43).is_none());
    }
    #[test]
    fn footprint_does_not_snap_the_root() {
        let g = geometry();
        let p = [2.25, 3.5, 4.125];
        let sample = g.sample(p);
        assert_eq!(sample.root, p);
        assert_eq!(sample.floor_z, 4.);
        assert_eq!(sample.floor, [true; 3]);
        assert_eq!(sample.face42.unwrap().point, [0., 0.5, 0.625]);
        assert_eq!(g.sample([4., 5., 4.]).floor, [false; 3]);
        assert!(Session::default().balcony_contacts(&g).is_none());
    }
    #[test]
    fn rejects_missing_or_truncated_records() {
        for len in 0..=12 {
            let mut data = [0xff; 12];
            data[4..8].copy_from_slice(&0xeeffc099u32.to_le_bytes());
            assert!(Balcony::decode(&data[..len]).is_err());
        }
    }
    #[test]
    #[ignore = "Requires decoded menu, Blend scene and private contact captures"]
    fn native_balcony_faces() {
        let load = |name| std::fs::read(std::env::var_os(name).unwrap()).unwrap();
        let bytes = load("REJADE_BALCONY_CONTACTS");
        let g = Balcony::decode(&bytes).unwrap();
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var_os("REJADE_BLEND_SCENE").unwrap(),
        ))
        .unwrap();
        let session = Session::new(Some(scene));
        let initial = session.balcony_contacts(&g).unwrap();
        assert_eq!(initial.floor, [true, false, false]);
        assert_eq!(initial.floor_z, initial.root[2]);
        assert!(initial.face42.is_none());
        let mut broken = bytes;
        broken[4] = 0;
        assert!(Balcony::decode(&broken).is_err());
        let data = load("REJADE_CONTACT_BRANCHES");
        assert_eq!(data.len(), 3397 * 256);
        let mut counts = [0; 4];
        for r in data.as_chunks::<256>().0.iter().filter(|r| {
            word(&r[..], 8) == 42
                || (matches!(word(&r[..], 8), 10..=12) && word(&r[..], 12) == 0x21)
        }) {
            let vec = |at: usize| std::array::from_fn(|i| f32::from_bits(word(r, at + 4 * i)));
            let hit = g.lower_face(vec(100), word(r, 8)).unwrap();
            assert_eq!(hit.point.map(f32::to_bits), vec(64).map(f32::to_bits));
            let response = hit.response(vec(88), word(r, 36) as u8, word(r, 40) as u16);
            match word(r, 16) {
                0xa1 | 0x61 | 0x40061 => {
                    assert_eq!(
                        response.unwrap().map(f32::to_bits),
                        vec(144).map(f32::to_bits)
                    );
                    counts[match word(r, 16) {
                        0xa1 => 0,
                        0x61 => 2,
                        _ => 3,
                    }] += 1;
                }
                0x800010a1 => {
                    assert!(response.is_none());
                    counts[1] += 1;
                }
                _ => panic!("Unexpected face flags"),
            }
        }
        assert_eq!(counts, [766, 766, 1408, 2]);

        // Independent, earlier capture with the emitting primitive and correction.
        let data = load("REJADE_CONTACT_ATTRIBUTION");
        assert_eq!(data.len(), 2730 * 160);
        let mut applied = [0, 0];
        for r in data.as_chunks::<160>().0 {
            if !matches!((word(r, 132), word(r, 128)), (42, 0xa1) | (10..=12, 0x61)) {
                continue;
            }
            let vec = |at: usize| std::array::from_fn(|i| f32::from_bits(word(r, at + 4 * i)));
            let hit = g.lower_face(vec(56), word(r, 132)).unwrap();
            // The earlier trace lacks the collision byte. Compare the
            // correction of the accepted branch without inferring that byte.
            assert_eq!(
                hit.correction().map(f32::to_bits),
                vec(100).map(f32::to_bits)
            );
            applied[usize::from(word(r, 132) == 42)] += 1;
        }
        assert_eq!(applied, [2039, 166]);
        let data = load("REJADE_CONTACT_RECORDS");
        assert_eq!(data.len(), 8650 * 128);
        let mut selected = [0; 3];
        for r in data.as_chunks::<128>().0 {
            let face = word(r, 84);
            if word(r, 4) != 22 || !(10..=12).contains(&face) {
                continue;
            }
            let root = std::array::from_fn(|i| f32::from_bits(word(r, 96 + 4 * i)));
            let sample = g.sample(root);
            let i = (face - 10) as usize;
            assert!(sample.floor[i]);
            selected[i] += 1;
        }
        assert_eq!(selected, [758, 4, 590]);
    }
}
