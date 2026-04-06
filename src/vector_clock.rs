//! Vector clock implementation for causal ordering and conflict detection.

use crate::types::PeerId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A vector clock mapping peer IDs to monotonically increasing counters.
///
/// Supports standard vector clock operations: increment, merge, happens-before,
/// and concurrency detection.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VectorClock {
    /// Internal map from `PeerId` to counter value.
    clock: BTreeMap<PeerId, u64>,
}

impl Default for VectorClock {
    fn default() -> Self {
        Self::new()
    }
}

impl VectorClock {
    /// Create a new, empty vector clock.
    pub fn new() -> Self {
        Self {
            clock: BTreeMap::new(),
        }
    }

    /// Increment the counter for the given peer.
    pub fn increment(&mut self, peer: PeerId) {
        let entry = self.clock.entry(peer).or_insert(0);
        *entry += 1;
    }

    /// Merge another clock into this one, taking the maximum of each entry.
    pub fn merge(&mut self, other: &VectorClock) {
        for (peer, &count) in &other.clock {
            let entry = self.clock.entry(*peer).or_insert(0);
            if count > *entry {
                *entry = count;
            }
        }
    }

    /// Return the counter value for a given peer (0 if not present).
    pub fn get(&self, peer: &PeerId) -> u64 {
        self.clock.get(peer).copied().unwrap_or(0)
    }

    /// Returns `true` if this clock happened strictly before `other`.
    ///
    /// `self` happens-before `other` iff every entry in `self` is ≤ the
    /// corresponding entry in `other`, AND at least one entry is strictly less.
    pub fn happens_before(&self, other: &VectorClock) -> bool {
        // Collect all peers from both clocks
        let all_peers: std::collections::BTreeSet<PeerId> = self
            .clock
            .keys()
            .chain(other.clock.keys())
            .copied()
            .collect();

        let mut at_least_one_less = false;

        for peer in all_peers {
            let self_val = self.get(&peer);
            let other_val = other.get(&peer);
            if self_val > other_val {
                // self has a strictly greater entry — cannot happen-before
                return false;
            }
            if self_val < other_val {
                at_least_one_less = true;
            }
        }

        at_least_one_less
    }

    /// Returns `true` if neither `self.happens_before(other)` nor
    /// `other.happens_before(self)` — i.e., they are causally concurrent.
    pub fn is_concurrent(&self, other: &VectorClock) -> bool {
        !self.happens_before(other) && !other.happens_before(self) && self != other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_clock(entries: &[(PeerId, u64)]) -> VectorClock {
        let mut vc = VectorClock::new();
        for (peer, count) in entries {
            for _ in 0..*count {
                vc.increment(*peer);
            }
        }
        vc
    }

    #[test]
    fn test_vector_clock_new_is_empty() {
        let vc1 = VectorClock::new();
        let vc2 = VectorClock::new();
        assert_eq!(vc1, vc2);
        // Two empty clocks: neither happens-before the other, and equal so not concurrent
        assert!(!vc1.happens_before(&vc2));
        assert!(!vc2.happens_before(&vc1));
        assert!(!vc1.is_concurrent(&vc2));
    }

    #[test]
    fn test_vector_clock_increment_single_peer() {
        let peer_id: PeerId = [1u8; 32];
        let mut vc = VectorClock::new();
        vc.increment(peer_id);
        vc.increment(peer_id);
        vc.increment(peer_id);

        assert_eq!(vc.get(&peer_id), 3);

        let mut vc2 = VectorClock::new();
        vc2.increment(peer_id);
        vc2.increment(peer_id);

        assert!(vc2.happens_before(&vc));
        assert!(!vc.happens_before(&vc2));
    }

    #[test]
    fn test_vector_clock_increment_multiple_peers() {
        let peer_a: PeerId = [1u8; 32];
        let peer_b: PeerId = [2u8; 32];

        let mut vc = VectorClock::new();
        vc.increment(peer_a); // peer_a=1
        vc.increment(peer_b); // peer_b=1
        vc.increment(peer_b); // peer_b=2

        // vc2 has peer_a=1, peer_b=1 => vc2 happens before vc
        let vc2 = make_clock(&[(peer_a, 1), (peer_b, 1)]);
        assert!(vc2.happens_before(&vc));

        // vc3 has peer_a=2, peer_b=0 => concurrent with vc (vc has peer_a=1, peer_b=2)
        let vc3 = make_clock(&[(peer_a, 2)]);
        assert!(vc.is_concurrent(&vc3));
    }

    #[test]
    fn test_vector_clock_merge_disjoint() {
        let peer_a: PeerId = [1u8; 32];
        let peer_b: PeerId = [2u8; 32];

        let mut vc1 = make_clock(&[(peer_a, 3)]);
        let vc2 = make_clock(&[(peer_b, 5)]);

        vc1.merge(&vc2);

        assert_eq!(vc1.get(&peer_a), 3);
        assert_eq!(vc1.get(&peer_b), 5);
        // vc2 is unchanged
        assert_eq!(vc2.get(&peer_b), 5);
        assert_eq!(vc2.get(&peer_a), 0);
    }

    #[test]
    fn test_vector_clock_merge_overlapping() {
        let peer_a: PeerId = [1u8; 32];
        let peer_b: PeerId = [2u8; 32];

        let mut vc1 = make_clock(&[(peer_a, 3), (peer_b, 1)]);
        let vc2 = make_clock(&[(peer_a, 1), (peer_b, 7)]);

        vc1.merge(&vc2);

        assert_eq!(vc1.get(&peer_a), 3); // max(3, 1)
        assert_eq!(vc1.get(&peer_b), 7); // max(1, 7)
    }

    #[test]
    fn test_vector_clock_happens_before_true() {
        let peer_a: PeerId = [1u8; 32];
        let peer_b: PeerId = [2u8; 32];

        let vc1 = make_clock(&[(peer_a, 1), (peer_b, 2)]);
        let vc2 = make_clock(&[(peer_a, 2), (peer_b, 3)]);

        assert!(vc1.happens_before(&vc2));
    }

    #[test]
    fn test_vector_clock_happens_before_false_when_equal() {
        let peer_a: PeerId = [1u8; 32];
        let peer_b: PeerId = [2u8; 32];

        let vc1 = make_clock(&[(peer_a, 2), (peer_b, 3)]);
        let vc2 = vc1.clone();

        assert!(!vc1.happens_before(&vc2));
    }

    #[test]
    fn test_vector_clock_happens_before_false_when_greater() {
        let peer_a: PeerId = [1u8; 32];

        let vc1 = make_clock(&[(peer_a, 5)]);
        let vc2 = make_clock(&[(peer_a, 3)]);

        assert!(!vc1.happens_before(&vc2));
    }

    #[test]
    fn test_vector_clock_is_concurrent_true() {
        let peer_a: PeerId = [1u8; 32];
        let peer_b: PeerId = [2u8; 32];

        let vc1 = make_clock(&[(peer_a, 2), (peer_b, 1)]);
        let vc2 = make_clock(&[(peer_a, 1), (peer_b, 2)]);

        assert!(vc1.is_concurrent(&vc2));
        assert!(vc2.is_concurrent(&vc1)); // symmetry
    }

    #[test]
    fn test_vector_clock_is_concurrent_false_when_ordered() {
        let peer_a: PeerId = [1u8; 32];

        let vc1 = make_clock(&[(peer_a, 1)]);
        let vc2 = make_clock(&[(peer_a, 2)]);

        assert!(!vc1.is_concurrent(&vc2));
    }

    #[test]
    fn test_vector_clock_is_concurrent_three_peers() {
        let peer_a: PeerId = [1u8; 32];
        let peer_b: PeerId = [2u8; 32];
        let peer_c: PeerId = [3u8; 32];

        let vc1 = make_clock(&[(peer_a, 3), (peer_b, 1), (peer_c, 2)]);
        let vc2 = make_clock(&[(peer_a, 1), (peer_b, 4), (peer_c, 1)]);

        assert!(vc1.is_concurrent(&vc2));
    }

    #[test]
    fn test_vector_clock_happens_before_missing_key_treated_as_zero() {
        let peer_a: PeerId = [1u8; 32];
        let peer_b: PeerId = [2u8; 32];

        let vc1 = make_clock(&[(peer_a, 1)]); // no peer_b entry
        let vc2 = make_clock(&[(peer_a, 1), (peer_b, 1)]);

        assert!(vc1.happens_before(&vc2));
    }

    #[test]
    fn test_vector_clock_serde_roundtrip() {
        let peer_a: PeerId = [1u8; 32];
        let peer_b: PeerId = [2u8; 32];

        let vc = make_clock(&[(peer_a, 42), (peer_b, 99)]);

        let bytes = postcard::to_allocvec(&vc).expect("serialize");
        let vc2: VectorClock = postcard::from_bytes(&bytes).expect("deserialize");
        assert_eq!(vc, vc2);
    }
}