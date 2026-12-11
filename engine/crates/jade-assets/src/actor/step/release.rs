//! Captured binary-key release branch, independently specified from GOG measurements.
//! See 2026-12-10-prince-action3-release.md. This is not an analog locomotion controller.
#[derive(Clone, Copy, Default)]
pub(super) struct ReleaseControl {
    input: f64,
    coefficient: f64,
}
impl ReleaseControl {
    pub fn update(&mut self, held: bool, dt: f64) -> usize {
        if held {
            self.input = 1.;
            self.coefficient = 1.;
            return 2;
        }
        self.input *= (1. - 20. * dt).max(0.);
        if self.input <= 0.25 {
            return 0;
        }
        let target = ((self.input - 0.25) / 0.75 * 1.2).min(0.5);
        let alpha = (dt * if self.coefficient > 0.5 { 3. } else { 5. }).clamp(0., 1.);
        self.coefficient = target * alpha + (1. - alpha) * self.coefficient;
        1
    }
    pub fn rate(self) -> f64 {
        20. + 55. * self.coefficient
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires OPENJADE_RELEASE_CAPTURE, existing GOG input/controller/stage records"]
    fn original_rates_and_exit_frames() {
        let dir = std::path::PathBuf::from(std::env::var("OPENJADE_RELEASE_CAPTURE").unwrap());
        let u = |b: &[u8], o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let f = |b: &[u8], o: usize| f32::from_bits(u(b, o));
        let mut dt = std::collections::BTreeMap::new();
        for line in std::fs::read_to_string(dir.join("inputs.tsv"))
            .unwrap()
            .lines()
        {
            let fields: Vec<_> = line.split_whitespace().collect();
            dt.insert(
                fields[0].parse::<u32>().unwrap(),
                fields[2].parse::<f64>().unwrap(),
            );
        }
        let stages = std::fs::read(dir.join("prince-compare-stages.bin")).unwrap();
        assert_eq!(stages.len() % 512, 0);
        let mut rates = std::collections::BTreeMap::new();
        for row in stages.chunks_exact(512) {
            if u(row, 8) == 0 && u(row, 12) == 3 {
                rates.insert(u(row, 0), f64::from(f(row, 192)));
                assert_eq!(f(row, 400), 0.);
                assert_eq!(f(row, 428), 1.);
            }
        }
        let controller = std::fs::read(dir.join("controller.bin")).unwrap();
        assert_eq!(controller.len() % 32, 0);
        let mut start = None;
        let mut episodes = Vec::new();
        for row in controller.chunks_exact(32) {
            if u(row, 4) == 3 {
                start.get_or_insert(u(row, 0));
            } else if let Some(first) = start.take() {
                assert_eq!(u(row, 4), 17);
                episodes.push((first, u(row, 0)));
            }
        }
        assert_eq!(episodes.len(), 6);
        let (mut count, mut max_error) = (0, 0f64);
        for (start, end) in episodes {
            let mut c = ReleaseControl::default();
            c.update(true, 0.);
            for frame in start..=end {
                let mode = c.update(false, dt[&frame]);
                assert_eq!(mode, if frame == end { 0 } else { 1 }, "frame {frame}");
                if mode == 1 {
                    let observed = rates[&(frame + 1)];
                    max_error = max_error.max((c.rate() - observed).abs());
                    count += 1;
                }
            }
            assert!(c.coefficient > 0.55); // Native explicit action 17 branch, not map fallback.
        }
        assert_eq!(count, 47);
        assert!(max_error < 0.000007, "{max_error}");
        eprintln!("Action3: {count} rates, six exact exit frames, max error {max_error}");
    }
    #[test]
    #[ignore = "Requires OPENJADE_RELEASE_SCENE with original assets"]
    fn original_release_pose_and_presentation_independence() {
        let path = std::path::PathBuf::from(std::env::var("OPENJADE_RELEASE_SCENE").unwrap());
        let actor = crate::Scene::load(&path).unwrap().actor.unwrap();
        let step = actor.step.as_ref().unwrap();
        assert!(step.release.is_some());
        let mut expected = None;
        for hz in [30, 60, 144, 240] {
            actor.advance_step([0.; 2], false, 0.);
            for _ in 0..hz {
                actor.advance_step([0., -1.], true, 1. / hz as f64);
            }
            // Every individual simulation tick remains finite, including nested transitions.
            let mut seen = false;
            for _ in 0..hz {
                actor.advance_step([0.; 2], true, 1. / hz as f64);
                seen |= step.phase.get() == 4;
                assert!(step
                    .pose(step.seconds.get().unwrap())
                    .iter()
                    .flatten()
                    .flatten()
                    .all(|v| v.is_finite()));
            }
            assert!(seen);
            assert_eq!(step.phase.get(), 3);
            if let Some(p) = expected {
                assert_eq!(step.offset.get(), p);
            } else {
                expected = Some(step.offset.get());
            }
        }
    }
}
