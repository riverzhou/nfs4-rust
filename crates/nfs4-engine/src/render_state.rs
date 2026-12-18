//! Retail 4.50 render-state cache and pending-gamma helpers.
//!
//! * `sub_469170` — cache eight THRASH state keys before calling the driver
//!   setter. `CacheAction` distinguishes a driver call from a cached hit /
//!   dropped update. Pairfinal cache values match baseline states for keys
//!   4,13,14,15,21,104,106; key1 differs (cache 0x10d6 vs baseline 0x1016),
//!   so the cache itself is tracked as partial until that last discrepancy is
//!   understood.
//! * `sub_46CF80`/`sub_538170` — consume the pending gamma dword into
//!   `set_state(46, bits)`; the full functions also call THRASH flush/pageflip
//!   or frame-pacing helpers, so only `take_pending_gamma` is aligned here.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheAction {
    /// Cache hit: original returns 1 without a driver call.
    CachedHit,
    /// Original would call `dword_9E800C(key, bits)` with these values.
    CallDriver(u32, u32),
    /// Key 106 with cache[4] <= 0: original returns 1 without calling.
    Dropped,
}

/// `sub_469170` state-cache fields as found in the pairfinal dump.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetailStateCache {
    pub key1: u32,
    pub key4: u32,
    pub key13: u32,
    pub key14: u32,
    pub key15: u32,
    pub key21: u32,
    pub key104: u32,
    pub key106: u32,
}

impl RetailStateCache {
    /// pairfinal dump values (0x5B2B90..0x5B2BAC).
    pub const PAIRFINAL: Self = Self {
        key1: 0x10D6,
        key4: 1,
        key13: 0,
        key14: 0xFF,
        key15: 0xFF96_96C8,
        key21: 1,
        key104: 0,
        key106: 1,
    };

    fn cached(slot: &mut u32, bits: u32, key: u32) -> CacheAction {
        if *slot != bits {
            *slot = bits;
            CacheAction::CallDriver(key, bits)
        } else {
            CacheAction::CachedHit
        }
    }

    /// `sub_469170(key, bits)`. Keys not in the cached set pass straight to
    /// the driver setter (and the original returns its result).
    pub fn set_state(&mut self, key: u32, bits: u32) -> CacheAction {
        if key < 14 {
            if key >= 4 {
                if key == 4 {
                    return Self::cached(&mut self.key4, bits, 4);
                }
                if key == 13 {
                    return Self::cached(&mut self.key13, bits, 13);
                }
                return CacheAction::CallDriver(key, bits);
            }
            if key != 1 {
                return CacheAction::CallDriver(key, bits);
            }
            // key 1 always calls the driver when bits==0, even if cached.
            if bits != self.key1 || bits == 0 {
                self.key1 = bits;
                return CacheAction::CallDriver(1, bits);
            }
            return CacheAction::CachedHit;
        }
        if key == 14 {
            return Self::cached(&mut self.key14, bits, 14);
        }
        if key < 21 {
            if key == 15 {
                return Self::cached(&mut self.key15, bits, 15);
            }
            return CacheAction::CallDriver(key, bits);
        }
        if key == 21 {
            return Self::cached(&mut self.key21, bits, 21);
        }
        if key < 104 {
            return CacheAction::CallDriver(key, bits);
        }
        if key == 104 {
            return Self::cached(&mut self.key104, bits, 104);
        }
        if key != 106 {
            return CacheAction::CallDriver(key, bits);
        }
        if bits == self.key106 {
            return CacheAction::CachedHit;
        }
        if (self.key4 as i32) <= 0 {
            return CacheAction::Dropped;
        }
        self.key106 = bits;
        CacheAction::CallDriver(106, bits)
    }
}

/// Pending gamma dword (`dword_7274F4`) consumed by `sub_46CF80` and
/// `sub_538170`: only values with `(bits & 0x7fffffff) != 0` produce a
/// `set_state(46, bits)` call; the pending dword is then cleared.
pub fn take_pending_gamma(pending: &mut u32) -> Option<u32> {
    if *pending & 0x7FFF_FFFF != 0 {
        let bits = *pending;
        *pending = 0;
        Some(bits)
    } else {
        None
    }
}

/// Observable call sequence of `sub_46CF80`: unconditionally flush the
/// current window and page-flip, then optionally consume one pending gamma
/// state update. The driver layer maps the two booleans to its THRASH calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameStateActions {
    pub flush_window: bool,
    pub pageflip: bool,
    pub gamma_bits: Option<u32>,
}

pub fn sub_46cf80_actions(pending: &mut u32) -> FrameStateActions {
    FrameStateActions {
        flush_window: true,
        pageflip: true,
        gamma_bits: take_pending_gamma(pending),
    }
}

/// `sub_4CA170`: wrapper `sub_469170(0x15, 0)` (state 21 reset).
pub fn sub_4ca170_action(cache: &mut RetailStateCache) -> CacheAction {
    cache.set_state(21, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairfinal_cache_values_and_baseline_matches_for_seven_keys() {
        let c = RetailStateCache::PAIRFINAL;
        assert_eq!(c.key1, 0x10D6);
        assert_eq!(c.key4, 1);
        assert_eq!(c.key13, 0);
        assert_eq!(c.key14, 0xFF);
        assert_eq!(c.key15, 0xFF96_96C8);
        assert_eq!(c.key21, 1);
        assert_eq!(c.key104, 0);
        assert_eq!(c.key106, 1);
        // pairfinal baseline states for these keys equal the cache values.
        let baseline = [
            (4, 1),
            (13, 0),
            (14, 0xFF),
            (15, 0xFF96_96C8),
            (21, 1),
            (104, 0),
            (106, 1),
        ];
        let mut cache = RetailStateCache::PAIRFINAL;
        for (key, bits) in baseline {
            assert_eq!(cache.set_state(key, bits), CacheAction::CachedHit);
        }
        // The known unresolved key1 cache/baseline difference is real:
        assert_eq!(RetailStateCache::PAIRFINAL.key1, 0x10D6);
        assert_ne!(RetailStateCache::PAIRFINAL.key1, 0x1016);
    }

    #[test]
    fn cached_state_changes_call_driver_and_update_slot() {
        let mut c = RetailStateCache::PAIRFINAL;
        assert_eq!(c.set_state(4, 2), CacheAction::CallDriver(4, 2));
        assert_eq!(c.key4, 2);
        assert_eq!(c.set_state(4, 2), CacheAction::CachedHit);
        assert_eq!(c.set_state(13, 1), CacheAction::CallDriver(13, 1));
        assert_eq!(c.set_state(14, 0), CacheAction::CallDriver(14, 0));
        assert_eq!(c.set_state(15, 0), CacheAction::CallDriver(15, 0));
        assert_eq!(c.set_state(21, 0), CacheAction::CallDriver(21, 0));
        assert_eq!(c.set_state(104, 1), CacheAction::CallDriver(104, 1));
        assert_eq!(c.set_state(106, 0), CacheAction::CallDriver(106, 0));
        assert_eq!(c.set_state(99, 77), CacheAction::CallDriver(99, 77));
    }

    #[test]
    fn key1_zero_always_calls_and_key106_requires_positive_key4() {
        let mut c = RetailStateCache::PAIRFINAL;
        c.key1 = 0;
        assert_eq!(c.set_state(1, 0), CacheAction::CallDriver(1, 0));
        c.key4 = 0;
        assert_eq!(c.set_state(106, 5), CacheAction::Dropped);
        assert_eq!(c.key106, 1); // not updated when dropped
        c.key4 = 1;
        assert_eq!(c.set_state(106, 5), CacheAction::CallDriver(106, 5));
        assert_eq!(c.key106, 5);
    }

    #[test]
    fn pending_gamma_bits_consume_once_and_use_sign_mask() {
        let mut pending = 0x3F7B_9DCF;
        assert_eq!(take_pending_gamma(&mut pending), Some(0x3F7B_9DCF));
        assert_eq!(pending, 0);
        assert_eq!(take_pending_gamma(&mut pending), None);
        let mut negative_zero = 0x8000_0000;
        assert_eq!(take_pending_gamma(&mut negative_zero), None);
        assert!((f32::from_bits(0x3F7B_9DCF) - 0.982_876_7).abs() < 1e-6);
    }

    #[test]
    fn sub_46cf80_actions_match_pairfinal_frame_state_sequence() {
        let mut pending = 0x3F7B_9DCF;
        let actions = sub_46cf80_actions(&mut pending);
        assert_eq!(
            actions,
            FrameStateActions {
                flush_window: true,
                pageflip: true,
                gamma_bits: Some(0x3F7B_9DCF)
            }
        );
        assert_eq!(pending, 0);
        assert_eq!(
            sub_46cf80_actions(&mut pending),
            FrameStateActions {
                flush_window: true,
                pageflip: true,
                gamma_bits: None
            }
        );
    }

    #[test]
    fn sub_4ca170_resets_state21_through_cache() {
        let mut c = RetailStateCache::PAIRFINAL; // key21=1
        assert_eq!(sub_4ca170_action(&mut c), CacheAction::CallDriver(21, 0));
        assert_eq!(c.key21, 0);
        assert_eq!(sub_4ca170_action(&mut c), CacheAction::CachedHit);
    }
}
