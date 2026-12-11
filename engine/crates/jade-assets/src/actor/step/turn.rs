//! Bounded stationary turn; moving-turn branches need their own dynamic validation.
#[cfg(test)]
use std::f32::consts::PI;
pub(super) fn stationary_turn(yaw: f32, direction: [f32; 2]) -> bool {
    let forward = [yaw.sin(), -yaw.cos()];
    let angle = (forward[0] * direction[1] - forward[1] * direction[0])
        .atan2(forward[0] * direction[0] + forward[1] * direction[1]);
    angle.abs() > 2.181662082672119_f32
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_native_stationary_boundary() {
        let a = 2.181662082672119_f32;
        assert!(!stationary_turn(0., [0., -1.]));
        assert!(!stationary_turn(0., [1., 0.]));
        assert!(stationary_turn(0., [0., 1.]));
        assert!(!stationary_turn(
            0.,
            [(a - 0.001).sin(), -(a - 0.001).cos()]
        ));
        assert!(stationary_turn(0., [(a + 0.001).sin(), -(a + 0.001).cos()]));
    }
    #[test]
    #[ignore = "Requires OPENJADE_TURN_CAPTURE and OPENJADE_TURN_SCENE"]
    fn native_stationary_decisions_and_root_rotation() {
        let dir = std::path::PathBuf::from(std::env::var("OPENJADE_TURN_CAPTURE").unwrap());
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("OPENJADE_TURN_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        let rows = std::fs::read_to_string(dir.join("turn-decisions.tsv")).unwrap();
        let mut selected = Vec::new();
        let mut angles = 0.;
        for line in rows.lines() {
            let v: Vec<f64> = line
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();
            let angle = (v[3] * v[7] - v[4] * v[6]).atan2(v[3] * v[6] + v[4] * v[7]);
            angles = f64::max(angles, (angle - v[2]).abs());
            if angle.abs() > 2.181662082672119 {
                assert_eq!(v[9], 0.);
                assert!(v[10] < 3.3);
                selected.push(v[0] as u32);
            }
        }
        assert_eq!(selected, [1895, 3039, 4187, 4584]);
        // Native signed-angle approximation differs from atan2; all branch decisions must still agree.
        assert!(angles < 0.0001, "{angles}");
        eprintln!("Maximum atan2/native angle residual {angles} rad");
        let data = std::fs::read(dir.join("prince-compare-stages.bin")).unwrap();
        let u = |b: &[u8], o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let f = |b: &[u8], o: usize| f32::from_bits(u(b, o));
        let clip = &step.turns.as_ref().unwrap()[0];
        let mut start = None;
        let mut elapsed = 0.;
        let mut max_error = 0f32;
        let mut count = 0;
        for row in data.chunks_exact(512) {
            if u(row, 12) != 7 {
                continue;
            }
            let yaw = f(row, 52).atan2(f(row, 48));
            if u(row, 8) == 0 && f(row, 32) == 0. {
                start = Some(yaw);
                elapsed = 0.;
            }
            if u(row, 8) == 3 && f(row, 32) > 0. {
                elapsed = (elapsed + f64::from(f(row, 32))).min(2. / 15.);
                let root = clip.base_world_inner(elapsed, true)[62];
                let predicted = start.unwrap() + root[0][1].atan2(root[0][0]);
                let error = (yaw - predicted).sin().atan2((yaw - predicted).cos()).abs();
                max_error = max_error.max(error);
                count += 1;
            }
        }
        assert!(count > 50);
        assert!(max_error < 0.0002, "{max_error}");
        eprintln!("Four stationary decisions; {count} root rotations, max error {max_error} rad");
    }
    #[test]
    #[ignore = "Requires OPENJADE_TURN_SCENE"]
    fn original_turn_stop_and_continue_without_position_reset() {
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("OPENJADE_TURN_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        for held in [false, true] {
            actor.advance_step([0.; 2], false, 0.);
            actor.evaluated_world(15.);
            actor.advance_step([0., 1.], true, 0.008);
            assert_eq!(step.phase.get(), 5);
            assert!(step.yaw.get().abs() < 1e-6);
            assert_eq!(step.offset.get(), [0.; 3]);
            for _ in 0..15 {
                actor.advance_step(if held { [0., 1.] } else { [0.; 2] }, true, 0.008);
            }
            assert_eq!(step.offset.get(), [0.; 3]);
            actor.advance_step(if held { [0., 1.] } else { [0.; 2] }, true, 0.008);
            assert_eq!(step.phase.get(), if held { 7 } else { 6 });
            assert!((step.yaw.get().abs() - PI).abs() < 0.0001);
            for _ in 0..150 {
                actor.advance_step(if held { [0., 1.] } else { [0.; 2] }, true, 0.008);
            }
            assert_eq!(step.phase.get(), if held { 1 } else { 3 });
            assert!(step
                .pose(step.seconds.get().unwrap())
                .iter()
                .flatten()
                .flatten()
                .all(|x| x.is_finite()));
            if held {
                assert!(step.offset.get()[1] > 1.);
            } else {
                assert_eq!(step.offset.get(), [0.; 3]);
            }
        }
    }
    #[test]
    #[ignore = "Requires OPENJADE_MOVING_TURN_CAPTURE and OPENJADE_TURN_SCENE"]
    fn original_moving_selection_and_root() {
        let dir = std::path::PathBuf::from(std::env::var("OPENJADE_MOVING_TURN_CAPTURE").unwrap());
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("OPENJADE_TURN_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        let selected = std::fs::read_to_string(dir.join("prince-compare-select.txt")).unwrap();
        let rows = std::fs::read_to_string(dir.join("turn-decisions.tsv")).unwrap();
        let mut count = 0;
        let mut moving = 0;
        for line in rows.lines() {
            let v: Vec<f64> = line
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();
            if v[2].abs() <= 2.181662082672119 {
                continue;
            }
            let action = if v[10] > 3.299999952316284 { 11 } else { 7 };
            if action == 11 {
                assert!(v[15] - v[11] > 0.7);
                moving += 1;
            }
            assert!(selected.contains(&format!(
                "{} 0047f18f core-after action {} current {} ",
                v[0] as u32, action, action
            )));
            count += 1;
        }
        assert_eq!((count, moving), (13, 10));
        assert_eq!(
            selected
                .lines()
                .filter(|l| l.contains("core-after action 4 current 13 "))
                .count(),
            10
        );
        let data = std::fs::read(dir.join("prince-compare-stages.bin")).unwrap();
        let u = |b: &[u8], o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let f = |b: &[u8], o: usize| f32::from_bits(u(b, o));
        let clip = &step.moving_turns.as_ref().unwrap()[0];
        let mut start = None;
        let mut elapsed = 0.;
        let mut error = 0f32;
        let mut samples = 0;
        for row in data.chunks_exact(512) {
            if u(row, 12) != 11 {
                continue;
            }
            let yaw = f(row, 52).atan2(f(row, 48));
            if u(row, 8) == 0 && f(row, 32) == 0. {
                start = Some(yaw);
                elapsed = 0.;
            }
            if u(row, 8) == 3 && f(row, 32) > 0. {
                elapsed = (elapsed + f64::from(f(row, 32))).min(2. / 15.);
                let m = clip.base_world_inner(elapsed, true)[62];
                let predicted = start.unwrap() + m[0][1].atan2(m[0][0]);
                error = error.max((yaw - predicted).sin().atan2((yaw - predicted).cos()).abs());
                samples += 1;
            }
        }
        eprintln!(
            "13 decisions, 10 moving turns; {samples} native root samples, error {error} rad"
        );
        assert!(samples > 100);
        assert!(error < 0.0002);
    }
    #[test]
    #[ignore = "Requires OPENJADE_TURN_SCENE with moving clips"]
    fn moving_turn_continuity_and_presentation_clock() {
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("OPENJADE_TURN_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        let mut expected = None;
        for hz in [30, 60, 144, 240] {
            actor.advance_step([0.; 2], false, 0.);
            actor.evaluated_world(15.);
            for _ in 0..hz * 2 {
                actor.advance_step([0., -1.], true, 1. / hz as f64);
            }
            let position = step.offset.get();
            actor.advance_step([0., 1.], true, 0.008);
            assert_eq!(step.phase.get(), 9);
            assert!((step.offset.get()[1] - position[1]).abs() < 0.1);
            for _ in 0..15 {
                actor.advance_step([0., 1.], true, 0.008);
            }
            actor.advance_step([0., 1.], true, 0.008);
            assert_eq!(step.phase.get(), 11);
            for _ in 0..hz * 2 {
                actor.advance_step([0., 1.], true, 1. / hz as f64);
            }
            assert_eq!(step.phase.get(), 1);
            let end = step.offset.get();
            assert!(end[1] > position[1]);
            assert!(step
                .pose(step.seconds.get().unwrap())
                .iter()
                .flatten()
                .flatten()
                .all(|v| v.is_finite()));
            if let Some(e) = expected {
                assert_eq!(end, e);
            } else {
                expected = Some(end);
            }
        }
    }
}
