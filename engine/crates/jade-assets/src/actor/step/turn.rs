// Flat-ground action 4: native controller increases its cadence by 2*dt, clamped to 12..16.
pub(super) fn advance_run_rate(rate: f32, dt: f32) -> f32 {
    (rate + 2. * dt).clamp(12., 16.)
}
// Bounded source turns, independently checked against GOG controller captures.
#[cfg(test)]
use std::f32::consts::PI;
// Exact native f32 thresholds (2.181662082672119 radians and 3.299999952316284).
const TURN_ANGLE: f32 = 2.181_662;
const RUN_SPEED: f32 = 3.3;

pub(super) fn stationary_turn(yaw: f32, direction: [f32; 2]) -> bool {
    let forward = [yaw.sin(), -yaw.cos()];
    let angle = (forward[0] * direction[1] - forward[1] * direction[0])
        .atan2(forward[0] * direction[0] + forward[1] * direction[1]);
    angle.abs() > TURN_ANGLE
}
/// Native category overrides and rapid-turn predicate. The 0.7 value is an f32 constant.
pub(super) fn select(category: i32, speed: f32, current: u32, elapsed: f64) -> u32 {
    let category = if speed > RUN_SPEED {
        2
    } else if category == -2 {
        0
    } else {
        category
    };
    if category == 2 {
        if current == 11 || elapsed < f64::from(0.7_f32) {
            14
        } else {
            11
        }
    } else {
        7
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_native_stationary_boundary() {
        assert_eq!(TURN_ANGLE.to_bits(), 0x400b_a05a);
        assert_eq!(RUN_SPEED.to_bits(), 0x4053_3333);
        assert_eq!(select(0, RUN_SPEED, 0, 1.), 7);
        assert_eq!(select(0, RUN_SPEED.next_up(), 0, 1.), 11);
        let a = TURN_ANGLE;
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
    #[ignore = "Requires REJADE_TURN_CAPTURE and REJADE_TURN_SCENE"]
    fn native_stationary_decisions_and_root_rotation() {
        let dir = std::path::PathBuf::from(std::env::var("REJADE_TURN_CAPTURE").unwrap());
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_TURN_SCENE").unwrap(),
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
        for row in data.as_chunks::<512>().0 {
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
    #[ignore = "Requires REJADE_TURN_SCENE"]
    fn original_turn_stop_and_continue_without_position_reset() {
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_TURN_SCENE").unwrap(),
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
    #[ignore = "Requires REJADE_MOVING_TURN_CAPTURE and REJADE_TURN_SCENE"]
    fn original_moving_selection_and_root() {
        let dir = std::path::PathBuf::from(std::env::var("REJADE_MOVING_TURN_CAPTURE").unwrap());
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_TURN_SCENE").unwrap(),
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
        for row in data.as_chunks::<512>().0 {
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
    #[ignore = "Requires REJADE_TURN_SCENE with moving clips"]
    fn moving_turn_continuity_and_presentation_clock() {
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_TURN_SCENE").unwrap(),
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
    #[test]
    fn rapid_predicate_retains_category_and_exact_boundary() {
        let threshold = f64::from(0.7_f32);
        assert_eq!(select(2, 2.5, 13, 0.22), 14);
        assert_eq!(select(2, 2.5, 13, threshold), 11);
        assert_eq!(select(2, 2.5, 11, 1.), 14);
        assert_eq!(select(0, 2.5, 13, 0.22), 7);
        assert_eq!(select(0, 3.4, 13, 0.22), 14);
        assert_eq!(select(-2, 0., 1, 1.), 7);
    }
    #[test]
    #[ignore = "Requires REJADE_RAPID_CAPTURE and REJADE_TURN_SCENE"]
    fn captured_rapid_selection_and_rotation() {
        let dir = std::path::PathBuf::from(std::env::var("REJADE_RAPID_CAPTURE").unwrap());
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_TURN_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        let decisions = std::fs::read_to_string(dir.join("turn-decisions.tsv")).unwrap();
        let selected = std::fs::read_to_string(dir.join("prince-compare-select.txt")).unwrap();
        let mut rapid = 0;
        for row in decisions.lines() {
            let v: Vec<f64> = row.split_whitespace().map(|x| x.parse().unwrap()).collect();
            if v[2].abs() <= 2.181662082672119 {
                continue;
            }
            let action = select(v[9] as i32, v[10] as f32, v[13] as u32, v[15] - v[11]);
            assert!(selected.contains(&format!(
                "{} 0047f18f core-after action {} current {} ",
                v[0] as u32, action, action
            )));
            if action == 14 {
                rapid += 1;
                assert!(v[10] < 3.3);
                assert_eq!(v[9], 2.);
            }
        }
        assert_eq!(rapid, 2);
        assert_eq!(
            selected
                .lines()
                .filter(|l| l.contains("core-before action 4 current 14 "))
                .count(),
            2
        );
        assert_eq!(
            selected
                .lines()
                .filter(|l| l.contains("transition 0410ffff") && l.contains("core-after action 14"))
                .count(),
            2
        );
        let data = std::fs::read(dir.join("prince-compare-stages.bin")).unwrap();
        let u = |b: &[u8], o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let f = |b: &[u8], o: usize| f32::from_bits(u(b, o));
        let clip = step.rapid_turn.as_ref().unwrap();
        let (mut start, mut elapsed, mut error, mut samples) = (None, 0., 0f32, 0);
        for row in data.as_chunks::<512>().0 {
            if u(row, 12) != 14 {
                continue;
            }
            let yaw = f(row, 52).atan2(f(row, 48));
            if u(row, 8) == 0 && f(row, 32) == 0. {
                start = Some(yaw);
                elapsed = 0.;
            }
            if u(row, 8) == 3 && f(row, 32) > 0. {
                elapsed = (elapsed + f64::from(f(row, 32))).min(3. / 15.);
                let m = clip.base_world_inner(elapsed, true)[62];
                let predicted = start.unwrap() + m[0][1].atan2(m[0][0]);
                error = error.max((yaw - predicted).sin().atan2((yaw - predicted).cos()).abs());
                samples += 1;
            }
        }
        eprintln!("Action14: {samples} native rotations, maximum residual {error} rad");
        assert!(samples >= 50);
        assert!(error < 0.0002);
    }
    #[test]
    #[ignore = "Requires REJADE_TURN_SCENE with turn14"]
    fn rapid_interrupts_bridge_and_resumes_without_release() {
        let scene = crate::Scene::load(std::path::Path::new(
            &std::env::var("REJADE_TURN_SCENE").unwrap(),
        ))
        .unwrap();
        let actor = scene.actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        for hold in [false, true] {
            let mut reference = None;
            for hz in [30, 60, 144, 240] {
                actor.advance_step([0.; 2], false, 0.);
                actor.evaluated_world(15.);
                for _ in 0..hz * 2 {
                    actor.advance_step([0., -1.], true, 1. / hz as f64);
                }
                actor.advance_step([0., 1.], true, 0.216);
                assert_eq!(step.phase.get(), 11); // source action 13
                let before = step.offset.get();
                actor.advance_step([0., -1.], true, 0.008);
                assert_eq!(step.phase.get(), 12); // source action 14
                assert!((step.offset.get()[1] - before[1]).abs() < 0.1);
                for _ in 0..24 {
                    actor.advance_step(if hold { [0., -1.] } else { [0.; 2] }, true, 0.008);
                }
                assert_eq!(step.phase.get(), if hold { 7 } else { 6 });
                for _ in 0..hz {
                    actor.advance_step(
                        if hold { [0., -1.] } else { [0.; 2] },
                        true,
                        1. / hz as f64,
                    );
                }
                assert_eq!(step.phase.get(), if hold { 1 } else { 3 });
                let end = step.offset.get();
                if hold {
                    assert!(end[1] < before[1]);
                }
                if let Some(expected) = reference {
                    assert_eq!(end, expected);
                } else {
                    reference = Some(end);
                }
                assert!(step
                    .pose(step.seconds.get().unwrap())
                    .iter()
                    .flatten()
                    .flatten()
                    .all(|v| v.is_finite()));
            }
        }
    }
    #[test]
    #[ignore = "Requires REJADE_RAPID_CAPTURE"]
    fn original_flat_run_cadence() {
        let data = std::fs::read(
            std::path::Path::new(&std::env::var("REJADE_RAPID_CAPTURE").unwrap())
                .join("prince-compare-stages.bin"),
        )
        .unwrap();
        let u = |b: &[u8], o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let f = |b: &[u8], o: usize| f32::from_bits(u(b, o));
        let mut previous: Option<&[u8]> = None;
        let mut error = 0f32;
        let mut count = 0;
        for row in data.as_chunks::<512>().0 {
            if u(row, 8) != 0 || f(row, 32) <= 0. {
                continue;
            }
            if u(row, 12) == 4 {
                if let Some(p) = previous.filter(|p| u(p, 12) == 4) {
                    error = error.max((advance_run_rate(f(p, 192), f(p, 32)) - f(row, 192)).abs());
                    count += 1;
                }
            }
            previous = Some(row);
        }
        eprintln!("{count} native run cadences; maximum residual {error}");
        assert_eq!(count, 490);
        assert!(error < 0.000002);
        assert_eq!(advance_run_rate(16., 0.008), 16.);
    }
}
