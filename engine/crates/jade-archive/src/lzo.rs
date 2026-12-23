//! Classic LZO1X decoder.
//!
//! Written from the stream description at <https://docs.kernel.org/staging/lzo.html>.
//! The later kernel-only RLE extension is not supported.

use crate::{Error, Result};

/// Distance that marks the end of a stream instead of a match.
const END_DISTANCE: usize = 16384;

struct Input<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Input<'a> {
    fn byte(&mut self) -> Result<usize> {
        let b = *self
            .data
            .get(self.pos)
            .ok_or(Error::Lzo("input ends early"))?;
        self.pos += 1;
        Ok(usize::from(b))
    }

    fn le16(&mut self) -> Result<usize> {
        Ok(self.byte()? | self.byte()? << 8)
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let rest = &self.data[self.pos..];
        let taken = rest.get(..len).ok_or(Error::Lzo("input ends early"))?;
        self.pos += len;
        Ok(taken)
    }

    /// A length field of zero continues in the following bytes: every zero byte adds 255.
    fn length(&mut self, field: usize, full: usize, limit: usize) -> Result<usize> {
        if field != 0 {
            return Ok(field);
        }
        let mut len = full;
        loop {
            match self.byte()? {
                0 => len += 255,
                last => return Ok(len + last),
            }
            if len > limit {
                return Err(Error::Lzo("output is longer than declared"));
            }
        }
    }
}

struct Output<'a> {
    out: &'a mut Vec<u8>,
    start: usize,
    end: usize,
}

impl Output<'_> {
    fn reserve(&self, len: usize) -> Result<()> {
        if len > self.end - self.out.len() {
            return Err(Error::Lzo("output is longer than declared"));
        }
        Ok(())
    }

    fn literals(&mut self, bytes: &[u8]) -> Result<()> {
        self.reserve(bytes.len())?;
        self.out.extend_from_slice(bytes);
        Ok(())
    }

    fn copy(&mut self, distance: usize, len: usize) -> Result<()> {
        self.reserve(len)?;
        if distance > self.out.len() - self.start {
            return Err(Error::Lzo("match reaches before the start of the block"));
        }
        let from = self.out.len() - distance;
        // A match may overlap its own output, which repeats the last `distance` bytes.
        let mut left = len;
        while left > 0 {
            let n = left.min(self.out.len() - from);
            self.out.extend_from_within(from..from + n);
            left -= n;
        }
        Ok(())
    }
}

/// Decodes one block and appends exactly `decoded_len` bytes to `out`.
///
/// The whole input must be consumed and end with the canonical `11 00 00` marker.
/// The output of one call is limited to [crate::envelope::MAX_BLOCK].
/// On error, `out` may hold part of the block.
pub fn decompress(input: &[u8], decoded_len: usize, out: &mut Vec<u8>) -> Result<()> {
    let start = out.len();
    let end = start
        .checked_add(decoded_len)
        .ok_or(Error::Limit("LZO output length"))?;
    if decoded_len > crate::envelope::MAX_BLOCK {
        return Err(Error::Limit("decoded LZO block"));
    }
    out.try_reserve_exact(decoded_len)?;
    let mut src = Input {
        data: input,
        pos: 0,
    };
    let mut dst = Output { out, start, end };

    // Literals copied by the previous instruction: 0 to 3, or 4 for "a longer run".
    let mut state = 0;
    if let Some(&first) = input.first().filter(|&&b| b > 17) {
        src.pos = 1;
        let len = usize::from(first) - 17;
        dst.literals(src.take(len)?)?;
        state = len.min(4);
    }

    loop {
        let op = src.byte()?;
        let (len, distance, literals) = match op {
            0..=15 if state == 0 => {
                let len = 3 + src.length(op, 15, decoded_len)?;
                dst.literals(src.take(len)?)?;
                state = 4;
                continue;
            }
            0..=15 => {
                let distance = (src.byte()? << 2) + (op >> 2) + 1;
                if state == 4 {
                    (3, distance + 2048, op & 3)
                } else {
                    (2, distance, op & 3)
                }
            }
            16..=31 => {
                let len = 2 + src.length(op & 7, 7, decoded_len)?;
                let tail = src.le16()?;
                let distance = END_DISTANCE + ((op & 8) << 11) + (tail >> 2);
                if distance == END_DISTANCE {
                    if op != 17 || tail != 0 {
                        return Err(Error::Lzo("malformed end marker"));
                    }
                    break;
                }
                (len, distance, tail & 3)
            }
            32..=63 => {
                let len = 2 + src.length(op & 31, 31, decoded_len)?;
                let tail = src.le16()?;
                (len, (tail >> 2) + 1, tail & 3)
            }
            _ => {
                let len = if op < 128 {
                    3 + (op >> 5 & 1)
                } else {
                    5 + (op >> 5 & 3)
                };
                (len, (src.byte()? << 3) + (op >> 2 & 7) + 1, op & 3)
            }
        };
        dst.copy(distance, len)?;
        dst.literals(src.take(literals)?)?;
        state = literals;
    }

    if src.pos != input.len() {
        return Err(Error::Lzo("data after the end marker"));
    }
    if dst.out.len() != dst.end {
        return Err(Error::Lzo("output is shorter than declared"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const END: [u8; 3] = [0x11, 0, 0];

    fn decode(body: &[u8], len: usize) -> Result<Vec<u8>> {
        let mut out = b"previous block".to_vec();
        let kept = out.len();
        decompress(&[body, &END[..]].concat(), len, &mut out)?;
        assert_eq!(&out[..kept], b"previous block");
        Ok(out.split_off(kept))
    }

    /// Bytes without short repeats, to make wrong distances visible.
    fn noise(len: usize) -> Vec<u8> {
        let mut x = 0x2545_F491u32;
        (0..len)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x >> 24) as u8
            })
            .collect()
    }

    /// First instruction: a literal run of any length of at least 4.
    fn literal_run(bytes: &[u8]) -> Vec<u8> {
        let mut v = Vec::new();
        let n = bytes.len() - 3;
        if n <= 15 {
            v.push(n as u8);
        } else {
            v.push(0);
            let mut rest = n - 15;
            while rest > 255 {
                v.push(0);
                rest -= 255;
            }
            v.push(rest as u8);
        }
        v.extend_from_slice(bytes);
        v
    }

    #[test]
    fn empty_and_first_byte_literals() {
        assert_eq!(decode(&[], 0).unwrap(), b"");
        assert_eq!(decode(b"\x15ABCD", 4).unwrap(), b"ABCD");
    }

    #[test]
    fn literal_run_lengths() {
        for len in [4, 18, 19, 272, 273, 274, 600] {
            let data = noise(len);
            assert_eq!(decode(&literal_run(&data), len).unwrap(), data, "{len}");
        }
    }

    #[test]
    fn overlapping_match_repeats() {
        // 20 | 0 with extension: length 2 + 31 + 7 = 40, distance 1.
        assert_eq!(
            decode(b"\x15ABCD\x20\x07\x00\x00", 44).unwrap(),
            [b"ABC".as_slice(), &[b'D'; 41]].concat()
        );
        // Distance 3, length 5 + 3 = 8.
        assert_eq!(decode(b"\x15ABCD\xE8\x00", 12).unwrap(), b"ABCDBCDBCDBC");
    }

    #[test]
    fn short_match_depends_on_preceding_literals() {
        // After 1 literal, opcode 0 is a 2-byte match at distance 1.
        assert_eq!(decode(b"\x12A\x00\x00", 3).unwrap(), b"AAA");
        // After a long run, the same opcode is a 3-byte match at distance 2049.
        let data = noise(2049);
        let body = [literal_run(&data), vec![0, 0]].concat();
        assert_eq!(
            decode(&body, 2052).unwrap(),
            [&data[..], &data[..3]].concat()
        );
    }

    #[test]
    fn every_distance_family() {
        let data = noise(40_000);
        let cases: [(&[u8], usize, usize); 5] = [
            (&[0x40 | 0x20 | 4 << 2, 10], 4, (10 << 3) + 4 + 1),
            (&[0x80 | 2 << 5, 255], 7, (255 << 3) + 1),
            (&[0x20 | 9, 0xFC, 0xFF], 11, 16384),
            (&[0x10 | 5, 0x04, 0x00], 7, 16385),
            (&[0x10 | 8 | 1, 0x90, 0x01], 3, 32768 + 100),
        ];
        for (op, len, distance) in cases {
            let body = [&literal_run(&data)[..], op].concat();
            let from = data.len() - distance;
            let expected = [&data[..], &data[from..from + len]].concat();
            assert_eq!(
                decode(&body, expected.len()).unwrap(),
                expected,
                "distance {distance}"
            );
        }
    }

    #[test]
    fn literals_after_a_match() {
        // Low bits of the match give 2 literals; the next opcode then is a 2-byte match.
        assert_eq!(
            decode(b"\x15ABCD\x42\x00xy\x04\x00", 11).unwrap(),
            b"ABCDDDDxyxy"
        );
    }

    #[test]
    fn rejects_malformed_streams() {
        let good = [&b"\x15ABCD\x42\x00xy\x04\x00"[..], &END].concat();
        for cut in 0..good.len() {
            assert!(
                decompress(&good[..cut], 11, &mut Vec::new()).is_err(),
                "cut at {cut}"
            );
        }
        let fails = |input: &[u8], len| decompress(input, len, &mut Vec::new()).is_err();
        assert!(fails(&good, 10), "declared too short");
        assert!(fails(&good, 12), "declared too long");
        assert!(fails(&[&good[..], &[0]].concat(), 11), "extra input");
        assert!(fails(b"\x15ABCD\x50\x00\x11\x00\x00", 7), "distance 5 of 4");
        assert!(fails(b"\x15ABCD\x12\x00\x00", 4), "non-canonical end");
        assert!(
            fails(&[&[0u8; 4096][..], &END].concat(), 16),
            "endless length"
        );
        // A match must not reach into the previous block.
        assert!(decode(b"\x15ABCD\x50\x00", 7).is_err());
    }

    #[test]
    fn bounded_append_preserves_existing_bytes() {
        let mut out = vec![99];
        for n in [usize::MAX, crate::envelope::MAX_BLOCK + 1] {
            assert!(matches!(decompress(&[], n, &mut out), Err(Error::Limit(_))));
            assert_eq!(out, [99]);
        }
        decompress(&[18, 42, 17, 0, 0], 1, &mut out).unwrap();
        assert_eq!(out, [99, 42]);
    }
}
