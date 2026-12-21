use std::fmt::Debug;

use substreams_ethereum::{pb::eth::v2::Log, Event};

/// Require identical fields for canonical receipts and reject malformed copies.
/// Topic indices include the signature at index 0. Data offsets count 32-byte words.
pub fn check<T: Event + Debug + PartialEq>(
    log: &Log,
    strict: impl Fn(&Log) -> Option<T>,
    padded_topics: &[usize],
    padded_data_words: &[usize],
) -> T {
    let event = strict(log).expect("original receipt");
    assert_eq!(event, T::match_and_decode(log).unwrap());

    let mut wrong = log.clone();
    wrong.topics[0][0] ^= 1;
    assert!(T::match_and_decode(&wrong).is_none());
    assert!(strict(&wrong).is_none());

    let mut wrong_count = log.clone();
    wrong_count.topics.push(vec![0; 32]);
    assert!(strict(&wrong_count).is_none());
    wrong_count.topics.truncate(log.topics.len() - 1);
    assert!(strict(&wrong_count).is_none());
    wrong_count.topics.clear();
    assert!(strict(&wrong_count).is_none());

    let mut wrong_size = log.clone();
    wrong_size.data.push(0);
    assert!(strict(&wrong_size).is_none());
    if !log.data.is_empty() {
        wrong_size.data.truncate(log.data.len() - 1);
        assert!(strict(&wrong_size).is_none());
    }
    for i in 0..log.topics.len() {
        let mut malformed = log.clone();
        malformed.topics[i].push(0);
        assert!(strict(&malformed).is_none(), "extended topic {i}");
        malformed.topics[i].truncate(31);
        assert!(strict(&malformed).is_none(), "short topic {i}");
    }
    for &i in padded_topics {
        let mut malformed = log.clone();
        malformed.topics[i][0] ^= 1;
        assert!(strict(&malformed).is_none(), "topic {i} padding");
    }
    for &i in padded_data_words {
        let mut malformed = log.clone();
        malformed.data[32 * i] ^= 1;
        assert!(strict(&malformed).is_none(), "word {i} padding");
    }
    event
}
