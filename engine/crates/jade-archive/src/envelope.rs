//! Block framing around compressed payloads.
//!
//! A compressed payload is a chain of blocks, each `decoded length`, `stored length` (little-endian
//! u32) and the stored bytes. Equal lengths mean the block is stored as is, otherwise it is LZO1X.
//! A pair of zeros ends the chain. What follows is filler up to the next 2 KiB boundary of the
//! archive, all zeros in `prince.bf`.

use crate::{lzo, Error, Result};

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
    let b = payload.get(at..at + 8)?;
    let word = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
    Some((word(0), word(4)))
}

/// Returns the block chain, or `None` if the payload is not framed this way.
///
/// The payload itself has no flag for this, so the whole chain has to be consistent: every block
/// in range, only the last one shorter than [`MAX_BLOCK`], then the pair of zeros.
pub fn blocks(payload: &[u8]) -> Option<Vec<Block>> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut at = 0;
    loop {
        let (decoded_len, stored_len) = pair(payload, at)?;
        if (decoded_len, stored_len) == (0, 0) {
            return (!blocks.is_empty()).then_some(blocks);
        }
        let after_last = blocks.last().is_some_and(|b| b.decoded_len != MAX_BLOCK);
        let offset = at + 8;
        if after_last
            || decoded_len == 0
            || decoded_len > MAX_BLOCK
            || stored_len == 0
            || stored_len > payload.len() - offset
        {
            return None;
        }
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
    let mut out = Vec::new();
    for block in blocks {
        let stored = payload
            .get(block.offset..block.offset + block.stored_len)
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
}
