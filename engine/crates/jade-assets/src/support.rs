//! Offline replay of the downward support pass on the PC GOG balcony.
//! Inputs are already generated contacts in native order. No scene queries,
//! retry scheduling or actor state changes take place here.

/// Two words of a 64-byte contact, at byte offsets 48 and 60.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    pub flags: u32,
    pub fraction: f32,
}

/// Index of the first minimum for the observed 0x40 selector.
/// The positivity check follows the scan. A nonpositive minimum therefore
/// blocks the entire result. Reject nonfinite eligible inputs by policy.
pub fn downward_index(contacts: &[Candidate]) -> Option<usize> {
    let mut best = None;
    let mut minimum = f32::INFINITY;
    for (index, contact) in contacts.iter().enumerate() {
        if contact.flags & 0x40 == 0 || contact.flags & 0x2000 != 0 {
            continue;
        }
        if !contact.fraction.is_finite() {
            return None;
        }
        if contact.fraction < minimum {
            minimum = contact.fraction;
            best = Some(index);
        }
    }
    best.filter(|_| minimum > 0.0)
}

/// Replay the translation write for a selected contact. Supply the pre-pass
/// world position, motion vector at +0x50, scalar at +0x4c and selected
/// fraction. Only the downward vector and reach observed in the recordings
/// have been compared to native output. No clamping or normalization.
pub fn support_position(
    position: [f32; 3],
    direction: [f32; 3],
    reach: f32,
    fraction: f32,
) -> Option<[f32; 3]> {
    if !fraction.is_finite() || fraction <= 0.0 || !reach.is_finite() {
        return None;
    }
    let mut result = [0.0; 3];
    for i in 0..3 {
        let start = position[i] - direction[i] * 0.075_f32;
        let end = position[i] + direction[i] * reach;
        // Preserve the two rounded products before the final addition.
        result[i] = (1.0 - fraction) * start + fraction * end;
        if !result[i].is_finite() {
            return None;
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(flags: u32, fraction: f32) -> Candidate {
        Candidate { flags, fraction }
    }

    #[test]
    fn filters_before_ranking_and_keeps_first_tie() {
        let rows = [
            row(0x80, 0.1),
            row(0x2040, 0.1),
            row(0x40, 0.5),
            row(0x40, 0.25),
            row(0x40, 0.25),
        ];
        assert_eq!(downward_index(&rows), Some(3));
        assert_eq!(downward_index(&rows[..2]), None);
        assert_eq!(downward_index(&[]), None);
    }

    #[test]
    fn checks_minimum_after_selection() {
        for fraction in [0.0, -0.5, f32::NAN, f32::INFINITY] {
            assert_eq!(downward_index(&[row(0x40, 0.5), row(0x40, fraction)]), None);
        }
    }

    #[test]
    fn rounds_both_endpoints_and_products() {
        let position = support_position(
            [0., 0., f32::from_bits(0x3fabc8ce)],
            [0., 0., -1.],
            0.3,
            f32::from_bits(0x3e4cd400),
        )
        .unwrap();
        assert_eq!(position[2].to_bits(), 0x3fabc878);
        assert!(support_position([0.; 3], [0.; 3], 0.3, f32::NAN).is_none());
    }
}
