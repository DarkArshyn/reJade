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
        let mut center = local;
        center[2] = (root[2] + 0.5) - self.translation[2];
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

impl Session {
    pub fn balcony_contacts(&self, geometry: &Balcony) -> Option<Sample> {
        let root = self.scene()?.actor.as_ref()?.placed_step_origin()?;
        Some(geometry.sample(root))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
