//! Block framing around compressed payloads.
//!
//! A compressed payload is a chain of blocks, each `decoded length`, `stored length` (little-endian
//! u32) and the stored bytes. Equal lengths mean the block is stored as is, otherwise it is LZO1X.
//! A pair of zeros ends the chain. Trailing bytes are ignored, even when nonzero.
//! Only zeros were observed after the terminators in the tested GOG archive.

use crate::{lzo, Error, Limits, Result};

/// Largest decoded size of one block.
pub const MAX_BLOCK: usize = 0x20000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// Position of the stored bytes in the payload.
    pub offset: usize,
    pub stored_len: usize,
    pub decoded_len: usize,
}

impl Block {
    pub fn is_compressed(&self) -> bool {
        self.stored_len != self.decoded_len
    }
}

fn pair(payload: &[u8], at: usize) -> Option<(usize, usize)> {
    let b = payload.get(at..at.checked_add(8)?)?;
    let word = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
    Some((word(0), word(4)))
}

/// Convenience probe. Returns None for unrecognized framing or a default policy failure.
/// Use [try_blocks] to distinguish limits from unrecognized input.
///
/// The payload itself has no flag for this, so the whole chain has to be consistent: every block
/// in range, only the last one shorter than [`MAX_BLOCK`], then the pair of zeros.
pub fn blocks(payload: &[u8]) -> Option<Vec<Block>> {
    try_blocks(payload, Limits::default()).ok().flatten()
}

/// Recognize framing without treating a resource limit as raw data.
pub fn try_blocks(payload: &[u8], limits: Limits) -> Result<Option<Vec<Block>>> {
    if payload.len() > limits.stored_bytes {
        return Err(Error::Limit("stored bytes"));
    }
    let mut blocks: Vec<Block> = Vec::new();
    let mut at = 0;
    loop {
        let Some((decoded_len, stored_len)) = pair(payload, at) else {
            return Ok(None);
        };
        if (decoded_len, stored_len) == (0, 0) {
            return Ok((!blocks.is_empty()).then_some(blocks));
        }
        let after_last = blocks.last().is_some_and(|b| b.decoded_len != MAX_BLOCK);
        let offset = at + 8;
        if after_last
            || decoded_len == 0
            || decoded_len > MAX_BLOCK
            || stored_len == 0
            || stored_len > payload.len() - offset
        {
            return Ok(None);
        }
        if blocks.len() >= limits.blocks {
            return Err(Error::Limit("envelope blocks"));
        }
        blocks.try_reserve(1)?;
        blocks.push(Block {
            offset,
            stored_len,
            decoded_len,
        });
        at = offset + stored_len;
    }
}

/// Decodes a chain found by [`blocks`].
pub fn decode(payload: &[u8], blocks: &[Block]) -> Result<Vec<u8>> {
    let limits = Limits::default();
    if try_blocks(payload, limits)?.as_deref() != Some(blocks) {
        return Err(Error::Invalid("descriptors do not match the envelope"));
    }
    decode_chain(payload, blocks, limits)
}

/// Decode only a complete envelope, with caller-selected resource limits.
pub fn decode_framed(payload: &[u8], limits: Limits) -> Result<Vec<u8>> {
    let chain =
        try_blocks(payload, limits)?.ok_or(Error::Invalid("expected a complete envelope"))?;
    decode_chain(payload, &chain, limits)
}

// Only called with the exact chain validated against this payload.
pub(crate) fn decode_chain(payload: &[u8], blocks: &[Block], limits: Limits) -> Result<Vec<u8>> {
    let total = blocks.iter().try_fold(0usize, |n, b| {
        n.checked_add(b.decoded_len)
            .filter(|&v| v <= limits.decoded_bytes)
            .ok_or(Error::Limit("decoded bytes"))
    })?;
    let mut out = Vec::new();
    out.try_reserve_exact(total)?;
    for block in blocks {
        let stored = payload
            .get(block.offset..)
            .and_then(|tail| tail.get(..block.stored_len))
            .ok_or(Error::Invalid("block lies outside its payload"))?;
        if block.is_compressed() {
            lzo::decompress(stored, block.decoded_len, &mut out)?;
        } else {
            out.extend_from_slice(stored);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(blocks: &[(u32, &[u8])]) -> Vec<u8> {
        let mut v = Vec::new();
        for (decoded, stored) in blocks {
            v.extend(decoded.to_le_bytes());
            v.extend((stored.len() as u32).to_le_bytes());
            v.extend_from_slice(stored);
        }
        v
    }

    const LZO_44: &[u8] = b"\x15ABCD\x20\x07\x00\x00\x11\x00\x00";

    #[test]
    fn decodes_stored_and_compressed_blocks() {
        let full = vec![7u8; MAX_BLOCK];
        let mut payload = frame(&[(MAX_BLOCK as u32, &full), (44, LZO_44), (0, b"")]);
        payload.extend([0xEE; 100]);
        let chain = blocks(&payload).unwrap();
        assert_eq!(
            chain.iter().map(Block::is_compressed).collect::<Vec<_>>(),
            [false, true]
        );
        let out = decode(&payload, &chain).unwrap();
        assert_eq!(out.len(), MAX_BLOCK + 44);
        assert_eq!(&out[MAX_BLOCK..MAX_BLOCK + 6], b"ABCDDD");
    }

    #[test]
    fn each_block_has_its_own_dictionary() {
        let full = vec![7u8; MAX_BLOCK];
        // Distance 5 with only 4 bytes decoded in this block.
        let payload = frame(&[
            (MAX_BLOCK as u32, &full),
            (7, b"\x15ABCD\x50\x00\x11\x00\x00"),
            (0, b""),
        ]);
        assert!(decode(&payload, &blocks(&payload).unwrap()).is_err());
    }

    #[test]
    fn leaves_other_payloads_alone() {
        assert_eq!(blocks(b""), None);
        assert_eq!(blocks(&[0; 64]), None, "zeros only");
        assert_eq!(blocks(&frame(&[(4, b"ABCD")])), None, "no terminator");
        assert_eq!(
            blocks(&frame(&[(4, b"ABCD"), (4, b"ABCD"), (0, b"")])),
            None,
            "block after a short one"
        );
        assert_eq!(
            blocks(&frame(&[(MAX_BLOCK as u32 + 1, b"ABCD"), (0, b"")])),
            None,
            "block too large"
        );
        // Start of a Windows icon: reads as a plausible first pair, but no chain follows.
        assert_eq!(
            blocks(&[0, 0, 1, 0, 1, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0x68, 1, 0, 0]),
            None
        );
        let mut cut = frame(&[(44, LZO_44)]);
        cut.truncate(cut.len() - 1);
        assert_eq!(blocks(&cut), None);
    }

    #[test]
    fn rejects_forged_descriptors() {
        let bytes = frame(&[(4, b"test"), (0, b"")]);
        for (offset, stored_len, decoded_len) in [
            (usize::MAX, 1, 1),
            (8, usize::MAX, 4),
            (8, 4, usize::MAX),
            (8, 4, 0),
            (7, 4, 4),
            (8, 0, 4),
        ] {
            assert!(decode(
                &bytes,
                &[Block {
                    offset,
                    stored_len,
                    decoded_len
                }]
            )
            .is_err());
        }
        assert!(decode(&bytes, &[]).is_err());
        let n = MAX_BLOCK + 1;
        assert!(decode(
            &vec![0; n],
            &[Block {
                offset: 0,
                stored_len: n,
                decoded_len: n
            }]
        )
        .is_err());
    }

    #[test]
    fn cumulative_limits_are_inclusive() {
        let full = vec![42; MAX_BLOCK];
        let bytes = frame(&[(MAX_BLOCK as u32, &full), (1, b"x"), (0, b"")]);
        let ok = Limits {
            blocks: 2,
            decoded_bytes: MAX_BLOCK + 1,
            stored_bytes: bytes.len(),
            ..Limits::default()
        };
        assert_eq!(decode_framed(&bytes, ok).unwrap().len(), MAX_BLOCK + 1);
        for limits in [
            Limits { blocks: 1, ..ok },
            Limits {
                decoded_bytes: MAX_BLOCK,
                ..ok
            },
            Limits {
                stored_bytes: bytes.len() - 1,
                ..ok
            },
        ] {
            assert!(matches!(
                decode_framed(&bytes, limits),
                Err(Error::Limit(_))
            ));
        }
    }

    #[test]
    fn strict_reads_reject_truncation_and_invalid_lzo() {
        let bytes = frame(&[(44, LZO_44), (0, b"")]);
        for end in 0..bytes.len() {
            assert!(decode_framed(&bytes[..end], Limits::default()).is_err());
        }
        assert!(matches!(
            decode_framed(&frame(&[(4, b"x"), (0, b"")]), Limits::default()),
            Err(Error::Lzo(_))
        ));
    }
}
