//! Extra checks for event words. The default ABI readers discard address
//! padding and decode whole integers even when the Solidity type is narrower.

use substreams_ethereum::{Event, LogLike};

pub(super) enum Word {
    Address,
    Bool,
    Array(&'static Word),
    Text,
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
            Self::Bool => return word[..31] == [0; 31] && word[31] <= 1,
            Self::Array(_) | Self::Text => return false,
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

// ethabi reads offsets and lengths as u32. Reject dirty high bytes and
// validate the entire tail before passing a length to its allocating decoder.
fn size(word: &[u8]) -> Option<usize> {
    if word.len() != 32 || word[..28] != [0; 28] {
        return None;
    }
    Some(u32::from_be_bytes(word[28..].try_into().ok()?) as usize)
}

fn validate_data(layout: &[Word], bytes: &[u8]) -> Option<()> {
    let mut tail = layout.len().checked_mul(32)?;
    let head = bytes.get(..tail)?;
    for (kind, word) in layout.iter().zip(head.chunks_exact(32)) {
        match kind {
            Word::Array(_) | Word::Text => {
                // Dynamic values must follow the head, tightly packed in
                // declaration order. No overlapping offsets or unused gaps.
                if size(word)? != tail {
                    return None;
                }
                let start = tail.checked_add(32)?;
                let count = size(bytes.get(tail..start)?)?;
                if let Word::Array(element) = kind {
                    tail = start.checked_add(count.checked_mul(32)?)?;
                    for item in bytes.get(start..tail)?.chunks_exact(32) {
                        if !element.accepts(item) {
                            return None;
                        }
                    }
                } else {
                    let end = start.checked_add(count)?;
                    tail = end.checked_add(31)? & !31;
                    std::str::from_utf8(bytes.get(start..end)?).ok()?;
                    if bytes.get(end..tail)?.iter().any(|&b| b != 0) {
                        return None;
                    }
                }
            }
            _ if !kind.accepts(word) => return None,
            _ => {}
        }
    }
    (tail == bytes.len()).then_some(())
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
    validate_data(data, log.data())?;
    E::decode(log).ok()
}
