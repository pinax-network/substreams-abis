//! Extra checks for static event words. The default ABI readers discard address
//! padding and decode whole integers even when the Solidity type is narrower.

use substreams_ethereum::{Event, LogLike};

pub(super) enum Word {
    Address,
    Bytes32,
    Uint(usize),
    Int(usize),
}

impl Word {
    fn accepts(&self, word: &[u8]) -> bool {
        if word.len() != 32 {
            return false;
        }
        let (padding, byte) = match self {
            Self::Address => (12, 0),
            Self::Bytes32 => return true,
            Self::Uint(bits) => (32 - bits / 8, 0),
            Self::Int(bits) => {
                let start = 32 - bits / 8;
                let sign = if word[start] & 0x80 == 0 { 0 } else { 0xff };
                (start, sign)
            }
        };
        word[..padding].iter().all(|&b| b == byte)
    }
}

pub(super) fn decode<E: Event>(log: &impl LogLike, indexed: &[Word], data: &[Word]) -> Option<E> {
    // The generated matcher checks the signature and exact lengths for static
    // events. Validate every topic before the generated reader accesses it.
    log.topic(0)?;
    if !E::match_log(log) {
        return None;
    }
    for (i, kind) in indexed.iter().enumerate() {
        if !kind.accepts(log.topic(i + 1)?) {
            return None;
        }
    }
    for (kind, word) in data.iter().zip(log.data().chunks_exact(32)) {
        if !kind.accepts(word) {
            return None;
        }
    }
    E::decode(log).ok()
}
