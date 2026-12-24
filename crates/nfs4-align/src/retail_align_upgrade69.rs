//! Round 69: complete control-flow models of the two remaining complex UI
//! functions in this group.
//!
//! * `sub_4C4F40` (0x004C4F40..0x004C5A0F) is the career/score screen builder.
//!   It loads the selected car through `sub_451060`/`sub_451120`/`sub_451150`,
//!   builds one of three 17-slot item arrays, optionally restores the saved
//!   UI block (6308 bytes at 0x7C3C04 and 3868 bytes at 0x7C3C10), runs the
//!   random speed sweep and finally publishes the tier/fraction fields.
//! * `sub_4C5A30` (0x004C5A30..0x004C61E7) is the career standings bucket
//!   builder.  It switches on `dword_7C4BEC` (0/1/2..4/default) and emits
//!   item slots through `sub_4C3570`, `sub_4C37A0`, `sub_4C3A20` and
//!   `sub_4C4060`.
//!
//! Both routines are register-`__usercall` code: the original call results
//! often sit in EAX/EDX without being consumed.  The models keep every
//! boundary call as an explicit host method (arguments included) and store
//! all globals in a plain struct.  This module only depends on the full
//! disassembly (build/recon/_p2_69_dis.txt) and the decompiled C; it does
//! not reuse the earlier simplified `rating`/`tier`/`fill` helpers.
//!
//! Buffer sizes recovered from the callee tables:
//!   sub_451060 (mode 3) writes 0x22B0 = 8880 bytes to v22; bytes 2572..8880
//!   are the v24 snapshot later copied back to 0x7C3C04.
//!   sub_451120 (mode 5) writes 0x6C = 108 bytes (27 dwords, v37).
//!   sub_451150 (mode 6) writes 0x150 = 336 bytes (84 dwords, v26).
//!   sub_4510F0 (mode 1) writes 0xA8 = 168 bytes (42 dwords, v33).
//!   sub_451090 (mode 4) writes 0xAC = 172 bytes (43 dwords, v31 + v32).

#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

/// One 112-byte UI item (`unk_7C4D64 + 112 * index`), stored as 28 dwords.
pub type Sub4c4f40Item = [u32; 28];

/// Maximum number of slots addressed by either routine (both use 17-slot
/// tables; the extra room keeps the model usable for injected states).
pub const SUB4C4F40_ITEM_COUNT: usize = 32;

/// `sub_451060` output spans `v22`, the unnamed gap and the 6308-byte `v24`.
pub const SUB_4C4F40_BIG_WORDS: usize = 2220;
/// Dword offset of `v24` inside the `sub_451060` output (2572 bytes).
pub const SUB_4C4F40_V24_WORD_OFFSET: usize = 643;
/// The saved UI block at `dword_7C3C04` is 6308 bytes = 1577 dwords.
pub const SUB_4C4F40_UI_BLOCK_WORDS: usize = 1577;
/// Offset of `dword_7C3C10` inside that block (12 bytes).
pub const SUB_4C4F40_3C10_WORD_OFFSET: usize = 3;
/// `dword_7C3C10` block length (3868 bytes = 967 dwords).
pub const SUB_4C4F40_3C10_WORDS: usize = 967;
/// 17-word table beginning at `byte_7C4BF8 + 2`.
pub const SUB_4C4F40_BF8_VALUES: usize = 17;
/// Unified word view starting at `byte_7C4BF8`: word 0 is the standalone
/// `word_7C4BF8`; words 1..=17 are `(byte_7C4BF8+2)[i]`; words 17..=32 are
/// the 32 bytes memset by the `v49 == 1` branch; word 33 is `word_7C4C3A`;
/// words 34..=50 are `(byte_7C4C3A+2)[i]`.
pub const SUB_4C4F40_WORDS: usize = 51;
/// First word of the array passed to `sub_4C40E0` as `&byte_7C4BF8[2]`.
pub const SUB_4C4F40_BF8_TARGET_WORD: usize = 1;
/// First word of the array passed to `sub_4C40E0` as `&byte_7C4C3A[2]`.
pub const SUB_4C4F40_C3A_TARGET_WORD: usize = 34;

/// The three observable `sub_4C40E0(count, ptr)` pointer choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4c4f40ListTarget {
    /// `edx = &byte_7C4BF8[2]` (word index 1 in the unified table).
    Bf8,
    /// `edx = &byte_7C4C3A[2]` (word index 34 in the unified table).
    C3a,
    /// `edx = 0`.
    Null,
}

/// All mutable globals touched by `sub_4C4F40`.
///
/// `items` is the 28-dword item table at 0x7C4D64. The named scalar fields
/// keep the original global names so every store can be traced. Word layout
/// of an item:
///   +0x0C word 3: filter passed to `sub_4510F0` in the sweep loop
///   +0x14 word 5: car id read by `sub_472BE0` in the final loop
///   +0x18 word 6: `dword_7C4D7C` (v35 from the final `sub_4510F0`)
///   +0x1C word 7 low byte: item flags byte written by 4C5A30
///   +0x20 word 8: `dword_7C4D84`; +0x24 word 9: `dword_7C4D88`
///   +0x2C..+0x38 words 11..=14: `dword_7C4D90..D9C`
///   +0x68 word 26: `dword_7C4DCC[28 * i]`
#[derive(Clone, Debug, PartialEq)]
pub struct Sub4c4f40State {
    pub items: [Sub4c4f40Item; SUB4C4F40_ITEM_COUNT],
    /// Unified word table at 0x7C4BF8 (see [`SUB_4C4F40_WORDS`]).
    pub words_7c4bf8: [u16; SUB_4C4F40_WORDS],
    /// `dword_7C3C04` 6308-byte overlap block.
    pub g_7c3c04: [u32; SUB_4C4F40_UI_BLOCK_WORDS],

    pub dword_7c4b40: u32,
    pub dword_7c4b48: u32,
    pub dword_7c4b4c: u32,
    pub dword_7c4b54: u32,
    pub dword_7c4b58: u32,
    pub dword_7c4b5c: u32,
    pub dword_7c4b60: u32,
    pub dword_7c4b80: u32,
    pub dword_7c4ba8: u32,
    pub dword_7c4bac: u32,
    pub dword_7c4bb0: u32,
    pub dword_7c4bb4: u32,
    pub dword_7c4c9c: u32,
    pub dword_7c4cc8: u32,
    pub dword_7c4ccc: u32,
    pub dword_7c4cd0: u32,
    pub dword_7c4cd4: u32,
    pub dword_7c4cd8: u32,
    pub dword_7c4cdc: u32,
    pub dword_7c4ce0: u32,
    pub dword_7c4ce4: u32,
    pub dword_7c4cec: u32,
    pub dword_7c4cf0: u32,
    pub dword_7c4cf4: u32,
    pub dword_7c4cf8: u32,
    pub dword_7c4cfc: u32,
    pub dword_7c4d10: u32,
    pub dword_7c4d14: u32,
    pub dword_7c4d18: u32,
    pub dword_7c4d1c: u32,
    pub dword_7c4d20: u32,
    pub dword_7c4d24: u32,
    pub dword_7c4d28: u32,
    pub dword_7c4d30: u32,
    pub dword_7c4d34: u32,
    pub dword_7c4d44: u32,
    pub dword_7c4d48: u32,
    pub dword_7c4d4c: u32,
    pub dword_7c4d50: u32,
    pub dword_7c4d54: u32,
    pub dword_7c4d58: u32,
    pub dword_7c4d5c: u32,
    pub dword_7c4d60: u32,
    pub dword_825d9c: u32,
}

impl Default for Sub4c4f40State {
    fn default() -> Self {
        Self {
            items: [[0u32; 28]; SUB4C4F40_ITEM_COUNT],
            words_7c4bf8: [0u16; SUB_4C4F40_WORDS],
            g_7c3c04: [0u32; SUB_4C4F40_UI_BLOCK_WORDS],
            dword_7c4b40: 0,
            dword_7c4b48: 0,
            dword_7c4b4c: 0,
            dword_7c4b54: 0,
            dword_7c4b58: 0,
            dword_7c4b5c: 0,
            dword_7c4b60: 0,
            dword_7c4b80: 0,
            dword_7c4ba8: 0,
            dword_7c4bac: 0,
            dword_7c4bb0: 0,
            dword_7c4bb4: 0,
            dword_7c4c9c: 0,
            dword_7c4cc8: 0,
            dword_7c4ccc: 0,
            dword_7c4cd0: 0,
            dword_7c4cd4: 0,
            dword_7c4cd8: 0,
            dword_7c4cdc: 0,
            dword_7c4ce0: 0,
            dword_7c4ce4: 0,
            dword_7c4cec: 0,
            dword_7c4cf0: 0,
            dword_7c4cf4: 0,
            dword_7c4cf8: 0,
            dword_7c4cfc: 0,
            dword_7c4d10: 0,
            dword_7c4d14: 0,
            dword_7c4d18: 0,
            dword_7c4d1c: 0,
            dword_7c4d20: 0,
            dword_7c4d24: 0,
            dword_7c4d28: 0,
            dword_7c4d30: 0,
            dword_7c4d34: 0,
            dword_7c4d44: 0,
            dword_7c4d48: 0,
            dword_7c4d4c: 0,
            dword_7c4d50: 0,
            dword_7c4d54: 0,
            dword_7c4d58: 0,
            dword_7c4d5c: 0,
            dword_7c4d60: 0,
            dword_825d9c: 0,
        }
    }
}

/// One recorded boundary call of `sub_4C4F40`.
#[derive(Clone, Debug, PartialEq)]
pub enum Sub4c4f40Call {
    C451060,
    C451120,
    C451150 {
        selector: u32,
    },
    C4530B0 {
        info: [u32; 3],
    },
    C453090 {
        record1: u32,
    },
    C4510F0 {
        filter: Option<(usize, u32)>,
    },
    C472530 {
        car: u32,
        arg: u32,
    },
    FprintfRating {
        rating: i32,
    },
    C476EF0 {
        rating: i32,
    },
    C451090,
    C4C3440 {
        item: usize,
        a: u32,
        b: u32,
    },
    C4C3B10 {
        item: usize,
        index: u32,
    },
    C4C40E0 {
        count: u32,
        target: Sub4c4f40ListTarget,
    },
    C451B30,
    C451B70,
    C451BB0,
    Rand,
    C450B50 {
        a1: u32,
        a2: u32,
        out62: u32,
        out63: u32,
    },
    C450CB0 {
        v62: u32,
        v63: u32,
        buf: [u32; 42],
    },
    C4C61F0,
    C472BE0 {
        car: u32,
        result: i32,
    },
}

/// Boundary used by [`sub_4c4f40_upgrade`].  Methods receive the whole state
/// so a test host can also reproduce callee side effects on the item table
/// or the 17-word flag table.  Output lengths are fixed by the caller.
pub trait Sub4c4f40Host {
    fn sub_451060(&mut self, g: &mut Sub4c4f40State, out: &mut [u32]);
    fn sub_451120(&mut self, g: &mut Sub4c4f40State, out: &mut [u32]);
    fn sub_451150(&mut self, g: &mut Sub4c4f40State, selector: u32, out: &mut [u32]);
    fn sub_4530b0(&mut self, g: &mut Sub4c4f40State, info: &[u32]) -> i32;
    fn sub_453090(&mut self, g: &mut Sub4c4f40State, record: &[u32]) -> i32;
    fn sub_4510f0(
        &mut self,
        g: &mut Sub4c4f40State,
        filter: Option<(usize, u32)>,
        out: &mut [u32],
    ) -> i32;
    fn sub_472530(&mut self, g: &mut Sub4c4f40State, car: u32, arg: u32) -> f64;
    fn fprintf_rating(&mut self, g: &mut Sub4c4f40State, rating: i32);
    fn sub_476ef0(&mut self, g: &mut Sub4c4f40State, out: &mut [u32], rating: i32) -> i32;
    fn sub_451090(&mut self, g: &mut Sub4c4f40State, out: &mut [u32]) -> i32;
    fn sub_4c3440(&mut self, g: &mut Sub4c4f40State, item: usize, a: u32, b: u32);
    fn sub_4c3b10(&mut self, g: &mut Sub4c4f40State, item: usize, index: u32, record: &mut [u32]);
    fn sub_4c40e0(&mut self, g: &mut Sub4c4f40State, count: u32, target: Sub4c4f40ListTarget);
    fn sub_451b30(&mut self, g: &mut Sub4c4f40State, record: &[u32]) -> f64;
    fn sub_451b70(&mut self, g: &mut Sub4c4f40State, record: &[u32]) -> f64;
    fn sub_451bb0(&mut self, g: &mut Sub4c4f40State, record: &[u32]) -> f64;
    fn rand_(&mut self, g: &mut Sub4c4f40State) -> i32;
    fn sub_450b50(
        &mut self,
        g: &mut Sub4c4f40State,
        a1: u32,
        a2: u32,
        out62: &mut u32,
        buf: &mut [u32],
        out63: &mut u32,
    ) -> i32;
    fn sub_450cb0(&mut self, g: &mut Sub4c4f40State, buf: &mut [u32], v62: u32, v63: u32) -> i32;
    fn sub_4c61f0(&mut self, g: &mut Sub4c4f40State) -> u32;
    fn sub_472be0(&mut self, g: &mut Sub4c4f40State, car: u32) -> i32;
}

/// Configurable test host for `sub_4C4F40`.
#[derive(Clone, Debug)]
pub struct Sub4c4f40RecordingHost {
    pub calls: Vec<Sub4c4f40Call>,
    pub out_451060: Vec<u32>,
    pub out_451120: Vec<u32>,
    pub out_451150: Vec<u32>,
    pub out_4510f0: Vec<u32>,
    pub out_451090: Vec<u32>,
    pub ret_4530b0: i32,
    /// `None` returns `record[1]`, which is the real `sub_453090` body.
    pub ret_453090: Option<i32>,
    pub ret_476ef0: i32,
    pub ret_451090: i32,
    pub rating: f64,
    /// Returns of `sub_451B30`, `sub_451B70`, `sub_451BB0` (before *100).
    pub span: [f64; 3],
    pub rand_values: Vec<i32>,
    pub rand_pos: usize,
    pub out62: u32,
    pub out63: u32,
    pub ret_450b50: i32,
    pub ret_4c61f0: Vec<u32>,
    pub pos_4c61f0: usize,
    pub ret_472be0: Vec<i32>,
    pub pos_472be0: usize,
}

impl Default for Sub4c4f40RecordingHost {
    fn default() -> Self {
        Self {
            calls: Vec::new(),
            out_451060: vec![0u32; SUB_4C4F40_BIG_WORDS],
            out_451120: vec![0u32; 27],
            out_451150: vec![0u32; 84],
            out_4510f0: vec![0u32; 42],
            out_451090: vec![0u32; 43],
            ret_4530b0: 0,
            ret_453090: None,
            ret_476ef0: 0,
            ret_451090: 1,
            rating: 0.0,
            span: [0.0, 0.5, 1.0],
            rand_values: Vec::new(),
            rand_pos: 0,
            out62: 0,
            out63: 0,
            ret_450b50: 0,
            ret_4c61f0: Vec::new(),
            pos_4c61f0: 0,
            ret_472be0: Vec::new(),
            pos_472be0: 0,
        }
    }
}

impl Sub4c4f40RecordingHost {
    fn take_rand(&mut self) -> i32 {
        if self.rand_pos < self.rand_values.len() {
            let v = self.rand_values[self.rand_pos];
            self.rand_pos += 1;
            v
        } else {
            0
        }
    }

    fn take_4c61f0(&mut self) -> u32 {
        if self.pos_4c61f0 < self.ret_4c61f0.len() {
            let v = self.ret_4c61f0[self.pos_4c61f0];
            self.pos_4c61f0 += 1;
            v
        } else {
            0
        }
    }

    fn take_472be0(&mut self) -> i32 {
        if self.pos_472be0 < self.ret_472be0.len() {
            let v = self.ret_472be0[self.pos_472be0];
            self.pos_472be0 += 1;
            v
        } else {
            1
        }
    }
}

impl Sub4c4f40Host for Sub4c4f40RecordingHost {
    fn sub_451060(&mut self, _g: &mut Sub4c4f40State, out: &mut [u32]) {
        self.calls.push(Sub4c4f40Call::C451060);
        out.copy_from_slice(&self.out_451060[..SUB_4C4F40_BIG_WORDS]);
    }

    fn sub_451120(&mut self, _g: &mut Sub4c4f40State, out: &mut [u32]) {
        self.calls.push(Sub4c4f40Call::C451120);
        out.copy_from_slice(&self.out_451120[..27]);
    }

    fn sub_451150(&mut self, _g: &mut Sub4c4f40State, selector: u32, out: &mut [u32]) {
        self.calls.push(Sub4c4f40Call::C451150 { selector });
        out.copy_from_slice(&self.out_451150[..84]);
    }

    fn sub_4530b0(&mut self, _g: &mut Sub4c4f40State, info: &[u32]) -> i32 {
        self.calls.push(Sub4c4f40Call::C4530B0 {
            info: [info[0], info[1], info[2]],
        });
        self.ret_4530b0
    }

    fn sub_453090(&mut self, _g: &mut Sub4c4f40State, record: &[u32]) -> i32 {
        self.calls
            .push(Sub4c4f40Call::C453090 { record1: record[1] });
        self.ret_453090.unwrap_or(record[1] as i32)
    }

    fn sub_4510f0(
        &mut self,
        _g: &mut Sub4c4f40State,
        filter: Option<(usize, u32)>,
        out: &mut [u32],
    ) -> i32 {
        self.calls.push(Sub4c4f40Call::C4510F0 { filter });
        out.copy_from_slice(&self.out_4510f0[..42]);
        1
    }

    fn sub_472530(&mut self, _g: &mut Sub4c4f40State, car: u32, arg: u32) -> f64 {
        self.calls.push(Sub4c4f40Call::C472530 { car, arg });
        self.rating
    }

    fn fprintf_rating(&mut self, _g: &mut Sub4c4f40State, rating: i32) {
        self.calls.push(Sub4c4f40Call::FprintfRating { rating });
    }

    fn sub_476ef0(&mut self, _g: &mut Sub4c4f40State, _out: &mut [u32], rating: i32) -> i32 {
        self.calls.push(Sub4c4f40Call::C476EF0 { rating });
        self.ret_476ef0
    }

    fn sub_451090(&mut self, _g: &mut Sub4c4f40State, out: &mut [u32]) -> i32 {
        self.calls.push(Sub4c4f40Call::C451090);
        out.copy_from_slice(&self.out_451090[..43]);
        self.ret_451090
    }

    fn sub_4c3440(&mut self, _g: &mut Sub4c4f40State, item: usize, a: u32, b: u32) {
        self.calls.push(Sub4c4f40Call::C4C3440 { item, a, b });
    }

    fn sub_4c3b10(
        &mut self,
        _g: &mut Sub4c4f40State,
        item: usize,
        index: u32,
        _record: &mut [u32],
    ) {
        self.calls.push(Sub4c4f40Call::C4C3B10 { item, index });
    }

    fn sub_4c40e0(&mut self, _g: &mut Sub4c4f40State, count: u32, target: Sub4c4f40ListTarget) {
        self.calls.push(Sub4c4f40Call::C4C40E0 { count, target });
    }

    fn sub_451b30(&mut self, _g: &mut Sub4c4f40State, _record: &[u32]) -> f64 {
        self.calls.push(Sub4c4f40Call::C451B30);
        self.span[0]
    }

    fn sub_451b70(&mut self, _g: &mut Sub4c4f40State, _record: &[u32]) -> f64 {
        self.calls.push(Sub4c4f40Call::C451B70);
        self.span[1]
    }

    fn sub_451bb0(&mut self, _g: &mut Sub4c4f40State, _record: &[u32]) -> f64 {
        self.calls.push(Sub4c4f40Call::C451BB0);
        self.span[2]
    }

    fn rand_(&mut self, _g: &mut Sub4c4f40State) -> i32 {
        self.calls.push(Sub4c4f40Call::Rand);
        self.take_rand()
    }

    fn sub_450b50(
        &mut self,
        _g: &mut Sub4c4f40State,
        a1: u32,
        a2: u32,
        out62: &mut u32,
        _buf: &mut [u32],
        out63: &mut u32,
    ) -> i32 {
        *out62 = self.out62;
        *out63 = self.out63;
        self.calls.push(Sub4c4f40Call::C450B50 {
            a1,
            a2,
            out62: *out62,
            out63: *out63,
        });
        self.ret_450b50
    }

    fn sub_450cb0(&mut self, _g: &mut Sub4c4f40State, buf: &mut [u32], v62: u32, v63: u32) -> i32 {
        let mut snapshot = [0u32; 42];
        snapshot.copy_from_slice(&buf[..42]);
        self.calls.push(Sub4c4f40Call::C450CB0 {
            v62,
            v63,
            buf: snapshot,
        });
        1
    }

    fn sub_4c61f0(&mut self, _g: &mut Sub4c4f40State) -> u32 {
        self.calls.push(Sub4c4f40Call::C4C61F0);
        self.take_4c61f0()
    }

    fn sub_472be0(&mut self, _g: &mut Sub4c4f40State, car: u32) -> i32 {
        let result = self.take_472be0();
        self.calls.push(Sub4c4f40Call::C472BE0 { car, result });
        result
    }
}

/// `__CHP` (0x546C28) switches x87 to truncate-toward-zero and executes
/// `frndint`; the following `fistp` stores int32 (indefinite 0x80000000 on
/// NaN/overflow).  Rust's saturating `as` would differ at those edges.
#[inline]
pub fn sub_4c4f40_chp_fistp_i32(v: f64) -> i32 {
    let t = v.trunc();
    if t.is_nan() || t < -2_147_483_648.0 || t > 2_147_483_647.0 {
        i32::MIN
    } else {
        t as i32
    }
}

/// x87 `fld v; fld1; fcompp; ...` tier selection.  Unordered comparisons
/// (NaN) fall through both `jbe`/`jnb` branches and produce 1.
#[inline]
pub fn sub_4c4f40_tier_from_v29(v29: f32) -> u32 {
    if v29.is_nan() {
        1
    } else if v29 < 1.0 {
        0
    } else if v29 < 2.0 {
        1
    } else {
        2
    }
}

/// Complete model of `sub_4C4F40` (`int __thiscall sub_4C4F40(void *this)`).
///
/// Returns `eax`, which is `dword_7C4D44` on every exit path.
pub fn sub_4c4f40_upgrade(g: &mut Sub4c4f40State, host: &mut dyn Sub4c4f40Host) -> u32 {
    // 004C4F54..004C4F96: memset(&dword_7C4D14, 0, 16), explicit stores,
    // then memset(&dword_7C4CC8, 0, 20).
    g.dword_7c4d14 = 0;
    g.dword_7c4d18 = 0;
    g.dword_7c4d1c = 0;
    g.dword_7c4d20 = 0;
    g.dword_7c4d1c = 0;
    g.dword_7c4d20 = 2;
    g.dword_7c4d14 = 1;
    g.dword_7c4d18 = 1;
    g.dword_7c4cc8 = 0;
    g.dword_7c4ccc = 0;
    g.dword_7c4cd0 = 0;
    g.dword_7c4cd4 = 0;
    g.dword_7c4cd8 = 0;

    let mut big = vec![0u32; SUB_4C4F40_BIG_WORDS];
    let mut v37 = vec![0u32; 27];
    let mut v26 = vec![0u32; 84];
    let mut v31 = vec![0u32; 43];
    let mut v33 = vec![0u32; 42];

    host.sub_451060(g, &mut big);
    host.sub_451120(g, &mut v37);
    let v23 = big[2];
    let v47 = v37[v23 as usize + 13];
    host.sub_451150(g, v47, &mut v26);
    let v59 = host.sub_4530b0(g, &big[..3]);
    let v49 = host.sub_453090(g, &v26) as u32;

    // Local stack/heap buffers are held separately; these aliases document
    // which fields of `v26` are named v27/v28/v29/v30 in the decompiled C.
    let mut v61: u32 = 0;

    if v59 == 0 {
        // 004C522A..004C5652: selected car path.
        g.dword_7c4cec = v26[5];
        host.sub_4510f0(g, None, &mut v33);
        let raw = host.sub_472530(g, g.dword_7c4b40, v33[3]);
        let rating = sub_4c4f40_chp_fistp_i32(raw * 20.0);
        host.fprintf_rating(g, rating);
        let raw2 = host.sub_472530(g, g.dword_7c4b40, v33[3]);
        let rating2 = sub_4c4f40_chp_fistp_i32(raw2 * 20.0);
        host.sub_476ef0(g, &mut v33, rating2);

        if v49 == 1 {
            // 004C53DA branch B: 17-entry table, memset flags, filter.
            for i in 0..=16usize {
                g.words_7c4bf8[SUB_4C4F40_BF8_TARGET_WORD + i] = i as u16;
            }
            for w in &mut g.words_7c4bf8[17..33] {
                *w = 0x0101;
            }
            g.dword_7c4d48 = 0;
            g.dword_7c4d4c = 0;
            g.dword_7c4d50 = 0;
            g.dword_7c4d58 = 0;
            g.dword_7c4d5c = 0;
            g.dword_7c4d60 = 0;
            g.dword_7c4d44 = 0;
            g.dword_7c4d54 = 0;
            g.dword_7c4d24 = 0;
            g.dword_7c4d28 = 0;
            let mut v57: u32 = 0;
            let mut v58: u32 = 0;
            host.sub_4c3440(g, 0, 0, 0);
            v57 += 1;
            v58 += 1;
            g.dword_7c4d4c += 1;
            v61 = 0;
            let v52 = v26[4];
            for _ in 0..v52 {
                if g.words_7c4bf8[17 + v58 as usize] != 0 {
                    host.sub_4c3b10(g, v57 as usize, v58, &mut v26);
                    v57 += 1;
                    v58 += 1;
                    g.dword_7c4d54 += 1;
                } else {
                    host.sub_4c3b10(g, v57 as usize, v58, &mut v26);
                    v58 += 1;
                    v61 += 1;
                }
            }
            while g.words_7c4bf8[0] as i16 as i32 > v61 as i32 {
                g.dword_7c4d54 = g.dword_7c4d54.wrapping_sub(1);
            }
            g.dword_7c4d48 = g.dword_7c4d4c;
            g.dword_7c4d44 = g.dword_7c4d54 + g.dword_7c4d4c;
            host.sub_4c40e0(g, g.dword_7c4d44, Sub4c4f40ListTarget::Bf8);
        } else if v49 == 2 {
            // 004C52C9 branch C: fills BF8+2 values but calls C3A+2.
            for i in 0..=16usize {
                g.words_7c4bf8[SUB_4C4F40_BF8_TARGET_WORD + i] = i as u16;
            }
            g.dword_7c4d48 = 0;
            g.dword_7c4d4c = 0;
            g.dword_7c4d50 = 0;
            g.dword_7c4d58 = 0;
            g.dword_7c4d5c = 0;
            g.dword_7c4d60 = 0;
            g.dword_7c4d44 = 0;
            g.dword_7c4d54 = 0;
            g.dword_7c4d24 = 0;
            g.dword_7c4d28 = 0;
            let mut v57: u32 = 0;
            let mut v58: u32 = 0;
            host.sub_4c3440(g, 0, 0, 0);
            v57 += 1;
            v58 += 1;
            g.dword_7c4d4c += 1;
            let v52 = v26[4];
            for _ in 0..v52 {
                host.sub_4c3b10(g, v57 as usize, v58, &mut v26);
                v57 += 1;
                v58 += 1;
                g.dword_7c4d54 += 1;
            }
            g.dword_7c4d48 = g.dword_7c4d4c;
            g.dword_7c4d44 = g.dword_7c4d54 + g.dword_7c4d4c;
            host.sub_4c40e0(g, g.dword_7c4d44, Sub4c4f40ListTarget::C3a);
        } else if v49 == 0 {
            // 004C554E branch F: same construction against C3A+2.
            for i in 0..=16usize {
                g.words_7c4bf8[SUB_4C4F40_C3A_TARGET_WORD + i] = i as u16;
            }
            g.dword_7c4d48 = 0;
            g.dword_7c4d4c = 0;
            g.dword_7c4d50 = 0;
            g.dword_7c4d58 = 0;
            g.dword_7c4d5c = 0;
            g.dword_7c4d60 = 0;
            g.dword_7c4d44 = 0;
            g.dword_7c4d54 = 0;
            g.dword_7c4d24 = 0;
            g.dword_7c4d28 = 0;
            let mut v57: u32 = 0;
            let mut v58: u32 = 0;
            host.sub_4c3440(g, 0, 0, 0);
            v57 += 1;
            v58 += 1;
            g.dword_7c4d4c += 1;
            let v52 = v26[4];
            for _ in 0..v52 {
                host.sub_4c3b10(g, v57 as usize, v58, &mut v26);
                v57 += 1;
                v58 += 1;
                g.dword_7c4d54 += 1;
            }
            g.dword_7c4d48 = g.dword_7c4d4c;
            g.dword_7c4d44 = g.dword_7c4d54 + g.dword_7c4d4c;
            host.sub_4c40e0(g, g.dword_7c4d44, Sub4c4f40ListTarget::C3a);
        }
    } else {
        // 004C500D..004C5225: non-selected car; restore UI snapshot.
        let v50 = g.dword_7c4b4c;
        let v51 = g.dword_7c4b48;
        let v56 = g.dword_7c4c9c;
        let mut v25 = [0u32; SUB_4C4F40_3C10_WORDS];
        v25.copy_from_slice(
            &g.g_7c3c04
                [SUB_4C4F40_3C10_WORD_OFFSET..SUB_4C4F40_3C10_WORD_OFFSET + SUB_4C4F40_3C10_WORDS],
        );
        let v38 = g.dword_7c4b54;
        let v39 = g.dword_7c4b58;
        let v40 = g.dword_7c4b5c;
        let v41 = g.dword_7c4b60;
        let v42 = g.dword_7c4ba8;
        let v43 = g.dword_7c4bac;
        let v44 = g.dword_7c4bb0;
        let v45 = g.dword_7c4bb4;
        // qmemcpy(&dword_7C3C04, v24, 6308): v24 is bytes 2572..8880 of the
        // sub_451060 output (still alive in `big`).
        g.g_7c3c04
            .copy_from_slice(&big[SUB_4C4F40_V24_WORD_OFFSET..SUB_4C4F40_BIG_WORDS]);
        g.g_7c3c04
            [SUB_4C4F40_3C10_WORD_OFFSET..SUB_4C4F40_3C10_WORD_OFFSET + SUB_4C4F40_3C10_WORDS]
            .copy_from_slice(&v25);
        g.dword_7c4b54 = v38;
        g.dword_7c4b58 = v39;
        g.dword_7c4b5c = v40;
        g.dword_7c4b60 = v41;
        g.dword_7c4ba8 = v42;
        g.dword_7c4bac = v43;
        g.dword_7c4bb0 = v44;
        g.dword_7c4bb4 = v45;
        g.items[0][11] = v38;
        g.items[0][12] = v39;
        g.items[0][13] = v40;
        g.items[0][14] = v41;
        g.items[0][9] = v50;
        g.items[0][8] = v51;
        g.dword_7c4b4c = v50;
        g.dword_7c4b48 = v51;
        g.dword_7c4c9c = v56;
        g.dword_7c4d24 = 0;
        g.dword_7c4d28 = 0;

        if v49 == 1 {
            // 004C50E3: find first index >= 1 whose flag word is zero.
            let mut i: u32 = 1;
            while i < g.dword_7c4d44 && g.words_7c4bf8[17 + i as usize] != 0 {
                i += 1;
            }
            if g.dword_7c4d44.wrapping_sub(1) > i {
                let d44 = g.dword_7c4d44 as usize;
                for k in i as usize..d44 - 1 {
                    let next = g.items[k + 1];
                    g.items[k] = next;
                }
                for k in i as usize..d44 - 1 {
                    g.words_7c4bf8[1 + k] = g.words_7c4bf8[1 + k + 1];
                }
            }
            g.dword_7c4d54 = g.dword_7c4d54.wrapping_sub(1);
            g.dword_7c4d44 = g.dword_7c4d44.wrapping_sub(1);
            let d44 = g.dword_7c4d44;
            for k in 1..d44 {
                g.words_7c4bf8[17 + k as usize] = 1;
                g.items[k as usize][26] = k;
            }
            host.sub_4c40e0(g, g.dword_7c4d44, Sub4c4f40ListTarget::Bf8);
        } else if v49 == 0 {
            host.sub_4c40e0(g, g.dword_7c4d44, Sub4c4f40ListTarget::C3a);
        }
    }

    // 004C5652 tail.
    host.sub_4510f0(g, None, &mut v33);
    g.items[0][6] = v33[3];
    g.dword_7c4d20 = 2;
    g.dword_7c4d14 = 1;
    g.dword_7c4d1c = 0;
    let v29 = f32::from_bits(v26[27]);
    g.dword_7c4d10 = sub_4c4f40_tier_from_v29(v29);

    if v49 == 2 {
        let r = host.sub_451090(g, &mut v31);
        if r != 0 {
            let mut v64 = g.dword_7c4d10;
            let v32 = v31[41] as i32;
            if v32 > 0 {
                v64 += 1;
            }
            if v32 > 1 {
                v64 += 1;
            }
            if v64 > 2 {
                v64 = 2;
            }
            g.dword_7c4d10 = v64;
        }
    }

    let v8 = v29 as f64;
    let vi = sub_4c4f40_chp_fistp_i32(v8);
    let v9 = (v8 - vi as f64) * 6.0 + 0.5;
    g.dword_7c4d18 = sub_4c4f40_chp_fistp_i32(v9) as u32;

    let mut i: u32 = 1;
    while i < g.dword_7c4d44 {
        let v48 = sub_4c4f40_chp_fistp_i32(host.sub_451b30(g, &v26) * 100.0);
        let v53 = sub_4c4f40_chp_fistp_i32(host.sub_451b70(g, &v26) * 100.0);
        let v54 = sub_4c4f40_chp_fistp_i32(host.sub_451bb0(g, &v26) * 100.0);
        let mut v55: i32;
        loop {
            let r1 = host.rand_(g);
            let r2 = host.rand_(g);
            v55 = v53 - 50 + (r1 % 51) + (r2 % 51);
            if v55 >= v48 && v55 <= v54 {
                break;
            }
        }
        let filter = Some((i as usize, g.items[i as usize][3]));
        host.sub_4510f0(g, filter, &mut v33);
        let mut v62: u32 = 0;
        let mut v63: u32 = 0;
        let a1 = g.items[i as usize][3];
        let a2 = v33[1];
        host.sub_450b50(g, a1, a2, &mut v62, &mut v33, &mut v63);
        if v62 != 0 {
            v33[34] = 0;
            if v55 > 25 {
                for w in &mut v33[5..25] {
                    *w = 0;
                }
            }
            if v55 > 50 {
                for w in &mut v33[29..33] {
                    *w = 0;
                }
            }
            if v55 > 75 {
                for w in &mut v33[25..29] {
                    *w = 0;
                }
            }
            host.sub_450cb0(g, &mut v33, v62, v63);
        }
        i += 1;
    }

    // 004C58DD..004C596E: zero the 20-byte 7C4CC8 block and read v30[v59].
    g.dword_7c4cc8 = 0;
    g.dword_7c4ccc = 0;
    g.dword_7c4cd0 = 0;
    g.dword_7c4cd4 = 0;
    g.dword_7c4cd8 = 0;
    let entry = 28usize + 7 * v59 as usize;
    g.dword_7c4ce4 = v26[entry];
    g.dword_7c4cfc = v26[entry + 1];
    g.dword_7c4cf8 = v26[entry + 2];
    g.dword_7c4cf4 = v26[entry + 3];
    g.dword_7c4cf0 = v26[entry + 4];

    for i in 1..g.dword_7c4d44 {
        let bit = host.sub_4c61f0(g) & 1;
        g.items[i as usize][9] = bit;
        let car = g.items[i as usize][5];
        if host.sub_472be0(g, car) == 0 || g.dword_7c4cfc != 0 {
            g.items[i as usize][9] = 0;
        }
    }

    g.dword_7c4d34 = 0;
    g.dword_7c4d30 = 0;
    if g.dword_825d9c != 0 {
        g.dword_7c4cec = 1;
    }
    g.dword_7c4d44
}

// ===========================================================================
// sub_4C5A30
// ===========================================================================

/// `sub_4C5A30` item table: 0x7C4D64, 112 bytes (28 dwords) per entry.
pub type Sub4c5a30Item = [u32; 28];
/// Unused entries after the 17-slot tables are still addressed by the model.
pub const SUB4C5A30_ITEM_COUNT: usize = 32;

/// All mutable globals touched by `sub_4C5A30`.
///
/// Item fields used by the visible code:
///   +0x14 word 5: car id passed to `sub_472D10` / `sub_472EA0`;
///   +0x1C word 7: flags (`dword_7C4D80[28*i]`, low byte OR 8);
///   +0x3C..+0x57 words 15..=21: copy of the 28-byte `flt_5BA268`;
///   +0x64 word 25: `dword_7C4DC8[28*i] = sub_472D10(...)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub4c5a30State {
    pub items: [Sub4c5a30Item; SUB4C5A30_ITEM_COUNT],
    /// `word_5B46CA[index]`; first 12 dwords snapshot from the retail image:
    /// 528, 528, 528, 529, 529, 530, 530, 530, 530, 530, 528, 528.
    pub word_5b46ca: [u16; 16],
    /// 28 bytes copied into every `sub_4C3570`/`sub_4C4060` item at +0x3C.
    pub flt_5ba268: [u32; 7],
    /// Three dwords written to item +0x58 at the end of `sub_4C3570`.
    pub flt_5c3a30: u32,
    pub dword_5c3a34: u32,
    pub flt_5c3a38: u32,
    pub dword_7c4b40: u32,
    pub dword_7c4b94: u32,
    pub dword_7c4bec: u32,
    pub dword_7c4ca0: u32,
    pub dword_7c4ca4: u32,
    pub dword_7c4ca8: u32,
    pub dword_7c4cac: u32,
    pub byte_7c4cb0: u8,
    pub byte_7c4cb1: u8,
    pub byte_7c4cb2: u8,
    pub byte_7c4cb3: u8,
    pub dword_7c4cc0: u32,
    pub dword_7c4cc4: u32,
    pub dword_7c4cc8: u32,
    pub dword_7c4ccc: u32,
    pub dword_7c4cd0: u32,
    pub dword_7c4cd4: u32,
    pub dword_7c4cd8: u32,
    pub bytes_7c4bd8: [u8; 8],
    pub dword_7c4ce4: u32,
    pub dword_7c4cec: u32,
    pub dword_7c4d04: u32,
    pub dword_7c4d10: u32,
    pub dword_7c4d14: u32,
    pub dword_7c4d18: u32,
    pub dword_7c4d1c: u32,
    pub dword_7c4d20: u32,
    pub dword_7c4d24: u32,
    pub dword_7c4d28: u32,
    pub dword_7c4d2c: u32,
    pub dword_7c4d30: u32,
    pub dword_7c4d34: u32,
    pub dword_7c4d44: u32,
    pub dword_7c4d48: u32,
    pub dword_7c4d4c: u32,
    pub dword_7c4d50: u32,
    pub dword_7c4d54: u32,
    pub dword_7c4d58: u32,
    pub dword_7c4d5c: u32,
    pub dword_7c4d60: u32,
    pub dword_825d6c: u32,
    /// `dword_826566`; its arithmetic `>> 16` is the item count.
    pub dword_826566: i32,
    /// `*(i32*)(0x826566 + 2)`; its arithmetic `>> 16` is v24/v28.
    pub dword_826568: i32,
}

impl Default for Sub4c5a30State {
    fn default() -> Self {
        Self {
            items: [[0u32; 28]; SUB4C5A30_ITEM_COUNT],
            word_5b46ca: [
                528, 528, 528, 529, 529, 530, 530, 530, 530, 530, 528, 528, 0, 0, 0, 0,
            ],
            flt_5ba268: [
                0x3f80_0000,
                0,
                0x3f80_0000,
                0x3f80_0000,
                0x3f80_0000,
                0x3f80_0000,
                0x3f80_0000,
            ],
            flt_5c3a30: 0,
            dword_5c3a34: 0,
            flt_5c3a38: 0,
            dword_7c4b40: 0,
            dword_7c4b94: 0,
            dword_7c4bec: 0,
            dword_7c4ca0: 0,
            dword_7c4ca4: 0,
            dword_7c4ca8: 0,
            dword_7c4cac: 0,
            byte_7c4cb0: 0,
            byte_7c4cb1: 0,
            byte_7c4cb2: 0,
            byte_7c4cb3: 0,
            dword_7c4cc0: 0,
            dword_7c4cc4: 0,
            dword_7c4cc8: 0,
            dword_7c4ccc: 0,
            dword_7c4cd0: 0,
            dword_7c4cd4: 0,
            dword_7c4cd8: 0,
            bytes_7c4bd8: [0; 8],
            dword_7c4ce4: 0,
            dword_7c4cec: 0,
            dword_7c4d04: 0,
            dword_7c4d10: 0,
            dword_7c4d14: 0,
            dword_7c4d18: 0,
            dword_7c4d1c: 0,
            dword_7c4d20: 0,
            dword_7c4d24: 0,
            dword_7c4d28: 0,
            dword_7c4d2c: 0,
            dword_7c4d30: 0,
            dword_7c4d34: 0,
            dword_7c4d44: 0,
            dword_7c4d48: 0,
            dword_7c4d4c: 0,
            dword_7c4d50: 0,
            dword_7c4d54: 0,
            dword_7c4d58: 0,
            dword_7c4d5c: 0,
            dword_7c4d60: 0,
            dword_825d6c: 0,
            dword_826566: 0,
            dword_826568: 0,
        }
    }
}

/// `word_5B46CA[track]` tier rule from 004C5A8E..004C5AC0: only 0x212
/// (`530`) selects tier 2, every other value (including < 0x211) selects 1.
#[inline]
pub fn sub_4c5a30_tier(word: u16) -> u32 {
    if word == 0x212 {
        2
    } else {
        1
    }
}

#[inline]
fn sub_4c5a30_flags(g: &Sub4c5a30State, i: usize) -> u8 {
    g.items[i][7] as u8
}

#[inline]
fn sub_4c5a30_or_flags8(g: &mut Sub4c5a30State, i: usize) {
    g.items[i][7] |= 8;
}

/// One recorded boundary call of `sub_4C5A30`.
#[derive(Clone, Debug, PartialEq)]
pub enum Sub4c5a30Call {
    C4C3570 {
        item: usize,
        a2: u32,
        a3: u32,
        a4: u32,
        a5_bits: u64,
    },
    C472EA0 {
        car: u32,
        result: i32,
    },
    C472D10 {
        car: u32,
        result: i32,
    },
    C4C3A20 {
        item: usize,
        index: u32,
    },
    C4C37A0 {
        item: usize,
        flag: bool,
    },
    C4C30E0 {
        arg: u32,
        result: i32,
    },
    C4C4060 {
        item: usize,
    },
    C4C40E0 {
        count: u32,
        target: u32,
    },
}

/// Boundary for the eight callees (other than memset) of `sub_4C5A30`.
pub trait Sub4c5a30Host {
    fn sub_4c3570(
        &mut self,
        g: &mut Sub4c5a30State,
        item: usize,
        a2: u32,
        a3: u32,
        a4: u32,
        a5_bits: u64,
    );
    fn sub_472ea0(&mut self, g: &mut Sub4c5a30State, car: u32) -> i32;
    fn sub_472d10(&mut self, g: &mut Sub4c5a30State, car: u32) -> i32;
    fn sub_4c3a20(&mut self, g: &mut Sub4c5a30State, item: usize, index: u32);
    fn sub_4c37a0(&mut self, g: &mut Sub4c5a30State, item: usize, flag: bool);
    fn sub_4c30e0(&mut self, g: &mut Sub4c5a30State, arg: u32) -> i32;
    fn sub_4c4060(&mut self, g: &mut Sub4c5a30State, item: usize);
    fn sub_4c40e0(&mut self, g: &mut Sub4c5a30State, count: u32, target: u32);
}

/// Configurable test host for `sub_4C5A30`.
#[derive(Clone, Debug)]
pub struct Sub4c5a30RecordingHost {
    pub calls: Vec<Sub4c5a30Call>,
    pub ret_472ea0: Vec<i32>,
    pub pos_472ea0: usize,
    pub ret_472d10: Vec<i32>,
    pub pos_472d10: usize,
    pub ret_4c30e0: i32,
}

impl Default for Sub4c5a30RecordingHost {
    fn default() -> Self {
        Self {
            calls: Vec::new(),
            ret_472ea0: Vec::new(),
            pos_472ea0: 0,
            ret_472d10: Vec::new(),
            pos_472d10: 0,
            ret_4c30e0: 1,
        }
    }
}

impl Sub4c5a30RecordingHost {
    fn take_472ea0(&mut self) -> i32 {
        if self.pos_472ea0 < self.ret_472ea0.len() {
            let v = self.ret_472ea0[self.pos_472ea0];
            self.pos_472ea0 += 1;
            v
        } else {
            0
        }
    }

    fn take_472d10(&mut self) -> i32 {
        if self.pos_472d10 < self.ret_472d10.len() {
            let v = self.ret_472d10[self.pos_472d10];
            self.pos_472d10 += 1;
            v
        } else {
            0
        }
    }
}

impl Sub4c5a30Host for Sub4c5a30RecordingHost {
    fn sub_4c3570(
        &mut self,
        _g: &mut Sub4c5a30State,
        item: usize,
        a2: u32,
        a3: u32,
        a4: u32,
        a5_bits: u64,
    ) {
        self.calls.push(Sub4c5a30Call::C4C3570 {
            item,
            a2,
            a3,
            a4,
            a5_bits,
        });
    }

    fn sub_472ea0(&mut self, _g: &mut Sub4c5a30State, car: u32) -> i32 {
        let result = self.take_472ea0();
        self.calls.push(Sub4c5a30Call::C472EA0 { car, result });
        result
    }

    fn sub_472d10(&mut self, _g: &mut Sub4c5a30State, car: u32) -> i32 {
        let result = self.take_472d10();
        self.calls.push(Sub4c5a30Call::C472D10 { car, result });
        result
    }

    fn sub_4c3a20(&mut self, _g: &mut Sub4c5a30State, item: usize, index: u32) {
        self.calls.push(Sub4c5a30Call::C4C3A20 { item, index });
    }

    fn sub_4c37a0(&mut self, _g: &mut Sub4c5a30State, item: usize, flag: bool) {
        self.calls.push(Sub4c5a30Call::C4C37A0 { item, flag });
    }

    fn sub_4c30e0(&mut self, _g: &mut Sub4c5a30State, arg: u32) -> i32 {
        self.calls.push(Sub4c5a30Call::C4C30E0 {
            arg,
            result: self.ret_4c30e0,
        });
        self.ret_4c30e0
    }

    fn sub_4c4060(&mut self, _g: &mut Sub4c5a30State, item: usize) {
        self.calls.push(Sub4c5a30Call::C4C4060 { item });
    }

    fn sub_4c40e0(&mut self, _g: &mut Sub4c5a30State, count: u32, target: u32) {
        self.calls.push(Sub4c5a30Call::C4C40E0 { count, target });
    }
}

/// Complete model of `sub_4C5A30` (`char __usercall sub_4C5A30(double a1)`).
///
/// `a1` arrives in x87 ST0 and is only forwarded to `sub_4C3570`; the low
/// byte of EAX is returned (`result` in the decompiled C).
pub fn sub_4c5a30_upgrade(g: &mut Sub4c5a30State, a1: f64, host: &mut dyn Sub4c5a30Host) -> u8 {
    let a5_bits = a1.to_bits();
    // 004C5A3B..004C5A45: memset(&dword_7C4D14, 0, 16).
    g.dword_7c4d14 = 0;
    g.dword_7c4d18 = 0;
    g.dword_7c4d1c = 0;
    g.dword_7c4d20 = 0;
    g.dword_7c4d60 = 1;
    g.dword_7c4d44 = 0;
    g.dword_7c4d48 = 0;
    g.dword_7c4d4c = 0;
    g.dword_7c4d50 = 0;
    g.dword_7c4d54 = 0;
    g.dword_7c4d58 = 0;
    g.dword_7c4d5c = 0;
    let track = g.dword_7c4ce4 as usize;
    let word = if track < g.word_5b46ca.len() {
        g.word_5b46ca[track]
    } else {
        0
    };
    g.dword_7c4d10 = sub_4c5a30_tier(word);
    g.dword_7c4d1c = 0;
    g.dword_7c4d20 = 2;
    g.dword_7c4d14 = 0;
    g.dword_7c4d18 = 3;
    g.dword_7c4cc8 = 0;
    g.dword_7c4cd4 = g.dword_7c4cc0;
    g.dword_7c4ccc = 0;
    g.dword_7c4cd8 = g.dword_7c4cc4;
    g.dword_7c4cd0 = 0;
    g.bytes_7c4bd8 = [0; 8];

    let mut v14: u32 = 0;
    let mode = g.dword_7c4bec;
    match mode {
        0 => {
            g.dword_7c4d24 = 0;
            g.dword_7c4d28 = 0;
            g.dword_7c4ca0 = g.dword_7c4ca4;
            host.sub_4c3570(g, 0, 0, 0, 0, a5_bits);
            if host.sub_472ea0(g, g.dword_7c4b40) != 0 {
                sub_4c5a30_or_flags8(g, 0);
                g.dword_7c4d58 = 4;
                g.dword_7c4d54 = 2;
                g.dword_7c4d5c = 2;
                g.dword_7c4d50 += 1;
            } else {
                g.dword_7c4d58 = 5;
                g.dword_7c4d5c = 2;
                g.dword_7c4d54 = 1;
                g.dword_7c4d4c += 1;
            }
            if g.dword_7c4ca4 == 1 {
                g.dword_7c4d5c = 3;
                g.dword_7c4d54 = g.dword_7c4d54.wrapping_sub(1);
            }
            v14 = 1;
        }
        1 => {
            g.dword_7c4d24 = 0;
            g.dword_7c4d28 = 0;
            g.dword_7c4d2c = 1;
            host.sub_4c3570(g, 0, 0, 0, 0, a5_bits);
            if host.sub_472ea0(g, g.dword_7c4b40) != 0 {
                sub_4c5a30_or_flags8(g, 0);
                g.dword_7c4d50 += 1;
            } else {
                g.dword_7c4d4c += 1;
            }
            host.sub_4c3570(g, 1, 1, 1, 1, a5_bits);
            if host.sub_472ea0(g, g.dword_7c4b94) != 0 {
                sub_4c5a30_or_flags8(g, 1);
                g.dword_7c4d50 += 1;
            } else {
                g.dword_7c4d4c += 1;
            }
            v14 = 2;
            if g.dword_7c4d4c == 2 {
                g.dword_7c4d58 = 5;
                g.dword_7c4d54 = 0;
                g.dword_7c4d5c = 1;
                g.dword_7c4ca0 = 6;
            } else if g.dword_7c4d50 == 2 {
                g.dword_7c4d54 = 2;
                g.dword_7c4d5c = 2;
                g.dword_7c4d58 = 0;
                g.dword_7c4ca0 = 4;
            } else {
                g.dword_7c4d58 = 0;
                g.dword_7c4d54 = 0;
                g.dword_7c4d5c = 4;
                g.dword_7c4ca0 = 5;
            }
        }
        2..=4 => {
            let count = g.dword_826566 >> 16;
            let limit = g.dword_826568 >> 16;
            g.dword_7c4d24 = limit as u32;
            g.dword_7c4d28 = limit as u32;
            let mut i: i32 = 0;
            while i < count {
                g.items[v14 as usize][7] = 1;
                let copy = g.flt_5ba268;
                g.items[v14 as usize][15..22].copy_from_slice(&copy);
                let car = g.items[v14 as usize][5];
                let r = host.sub_472d10(g, car);
                g.items[v14 as usize][25] = r as u32;
                if host.sub_472ea0(g, car) != 0 {
                    sub_4c5a30_or_flags8(g, v14 as usize);
                    g.dword_7c4d50 += 1;
                } else {
                    g.dword_7c4d4c += 1;
                }
                v14 += 1;
                i += 1;
            }
            if g.dword_7c4d50 == 0 {
                g.dword_7c4ca0 = 9;
                if g.dword_7c4d4c >= 4 {
                    g.dword_7c4d5c = g.dword_7c4d50;
                } else {
                    g.dword_7c4d5c = 1;
                }
                let mut x = 8 - g.dword_7c4d5c as i32 - g.dword_7c4d4c as i32;
                if x > 5 {
                    x = 5;
                }
                if x <= 1 {
                    x = 1;
                }
                g.dword_7c4d58 = x as u32;
            } else if g.dword_7c4d4c != 0 {
                g.dword_7c4ca0 = 8;
                let mut x = 8 - g.dword_7c4d4c as i32 - g.dword_7c4d50 as i32;
                if x > 4 {
                    x = 4;
                }
                if x <= 0 {
                    x = 0;
                }
                g.dword_7c4d5c = x as u32;
            } else {
                g.dword_7c4ca0 = 7;
                if g.dword_7c4d50 >= 5 {
                    g.dword_7c4d5c = g.dword_7c4d4c;
                } else {
                    g.dword_7c4d5c = 1;
                }
                let mut x = 8 - g.dword_7c4d5c as i32 - g.dword_7c4d50 as i32;
                if x > 5 {
                    x = 5;
                }
                if x <= 1 {
                    x = 1;
                }
                g.dword_7c4d54 = x as u32;
            }
        }
        // 004C5B2B default jump-table target at 004C5ECA: only clears
        // var_C; v14 stays 0 and every counter keeps its incoming value.
        _ => {}
    }

    // 004C5F75..004C5FAA: d54 items through sub_4C3A20.
    let mut var_c: u32 = 0;
    while var_c < g.dword_7c4d54 {
        host.sub_4c3a20(g, v14 as usize, v14);
        v14 += 1;
        var_c += 1;
    }

    // 004C5FAA..004C604F: d58 items through sub_4C37A0.
    let v15 = g.dword_7c4d4c != 1 || (g.dword_7c4d04 != 3 && g.dword_7c4d04 != 4);
    let mut j: u32 = 0;
    while j < g.dword_7c4d58 {
        let flag = if g.dword_825d6c != 0 {
            true
        } else {
            v15 && j % 3 == 2
        };
        host.sub_4c37a0(g, v14 as usize, flag);
        v14 += 1;
        j += 1;
    }

    // 004C604F..004C609E: optional d5c items through sub_4C4060.
    let available = host.sub_4c30e0(g, g.dword_7c4ce4);
    if available != 0 {
        let mut k: u32 = 0;
        while k < g.dword_7c4d5c {
            host.sub_4c4060(g, v14 as usize);
            v14 += 1;
            k += 1;
        }
    } else {
        g.dword_7c4d5c = 0;
    }

    g.dword_7c4d48 = g.dword_7c4d50 + g.dword_7c4d4c;
    g.dword_7c4d44 =
        g.dword_7c4d5c + g.dword_7c4d54 + g.dword_7c4d58 + g.dword_7c4d50 + g.dword_7c4d4c;
    host.sub_4c40e0(g, g.dword_7c4d54 + g.dword_7c4d4c, 0);

    let mut result = g.dword_7c4ca0 as u8;
    if g.dword_7c4ca0 != 0 {
        if g.dword_7c4ca0 <= 1 {
            g.byte_7c4cb0 = 0;
            g.dword_7c4cac = 1;
            g.byte_7c4cb1 = 1;
            g.byte_7c4cb3 = 1;
            g.byte_7c4cb2 = 0;
        } else if g.dword_7c4ca0 == 2 {
            result = 1;
            g.byte_7c4cb1 = 0;
            g.byte_7c4cb3 = 1;
            g.byte_7c4cb2 = 1;
            g.dword_7c4cac = 999;
            g.byte_7c4cb0 = 0;
        } else {
            g.byte_7c4cb0 = 0;
            let v = g.dword_7c4cec.wrapping_add(1);
            result = v as u8;
            g.dword_7c4cac = v;
            g.byte_7c4cb1 = 1;
            g.byte_7c4cb3 = 0;
            g.byte_7c4cb2 = 1;
        }
        g.dword_7c4ca8 = 999;
    } else {
        g.byte_7c4cb1 = 1;
        g.byte_7c4cb3 = 0;
        g.byte_7c4cb2 = 1;
        g.byte_7c4cb0 = 1;
        let v = g.dword_7c4cec.wrapping_add(1);
        g.dword_7c4cac = v;
        result = v as u8;
        g.dword_7c4ca8 = v.wrapping_mul(g.dword_7c4d4c.wrapping_add(g.dword_7c4d54));
    }
    if g.dword_7c4bec > 1 {
        g.dword_7c4d34 = 0;
        g.dword_7c4d30 = 0;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_align_upgrade69_x87_conversions_and_tiers() {
        assert_eq!(sub_4c4f40_chp_fistp_i32(1.9), 1);
        assert_eq!(sub_4c4f40_chp_fistp_i32(-1.9), -1);
        assert_eq!(sub_4c4f40_chp_fistp_i32(f64::NAN), i32::MIN);
        assert_eq!(sub_4c4f40_chp_fistp_i32(2_147_483_648.0), i32::MIN);
        assert_eq!(sub_4c4f40_chp_fistp_i32(-2_147_483_649.0), i32::MIN);
        assert_eq!(sub_4c4f40_tier_from_v29(0.99), 0);
        assert_eq!(sub_4c4f40_tier_from_v29(1.0), 1);
        assert_eq!(sub_4c4f40_tier_from_v29(1.99), 1);
        assert_eq!(sub_4c4f40_tier_from_v29(2.0), 2);
        assert_eq!(sub_4c4f40_tier_from_v29(f32::NAN), 1);
        assert_eq!(sub_4c5a30_tier(0x210), 1);
        assert_eq!(sub_4c5a30_tier(0x211), 1);
        assert_eq!(sub_4c5a30_tier(0x212), 2);
        assert_eq!(sub_4c5a30_tier(0x213), 1);
        assert_eq!(sub_4c5a30_tier(0), 1);
    }

    #[test]
    fn retail_align_upgrade69_sub_4c4f40_selected_v49_zero_full_trace() {
        let mut g = Sub4c4f40State::default();
        g.dword_7c4b40 = 0x1234;
        g.dword_7c4cec = 0xFEED;
        g.dword_825d9c = 0;
        g.dword_7c4d30 = 0x30;
        g.dword_7c4d34 = 0x34;
        g.items[1][3] = 0xABCD;
        g.items[1][5] = 0x7777;

        let mut h = Sub4c4f40RecordingHost::default();
        h.out_451060[0] = 0x11;
        h.out_451060[1] = 0x22;
        h.out_451060[2] = 0; // v23 -> v37[13]
        h.out_451120[13] = 77;
        h.ret_4530b0 = 0; // selected car
        h.out_451150[1] = 0;
        h.out_451150[4] = 1;
        h.out_451150[5] = 0xCAFE;
        h.out_451150[27] = 1.5f32.to_bits();
        h.out_451150[28..33].copy_from_slice(&[0xDCE4, 0, 0xCF8, 0xCF4, 0xCF0]);
        h.rating = 4.5;
        h.out_4510f0 = vec![7u32; 42];
        h.out_4510f0[0] = 0xA0;
        h.out_4510f0[1] = 0x31;
        h.out_4510f0[3] = 0x33;
        h.out_4510f0[34] = 0x99;
        h.out62 = 1;
        h.out63 = 0x55;
        h.span = [0.2, 0.5, 0.8];
        h.rand_values = vec![25, 40];
        h.ret_4c61f0 = vec![3];
        h.ret_472be0 = vec![1];

        let ret = sub_4c4f40_upgrade(&mut g, &mut h);
        assert_eq!(ret, 2);
        assert_eq!(g.dword_7c4d44, 2);
        assert_eq!(g.dword_7c4d48, 1);
        assert_eq!(g.dword_7c4d4c, 1);
        assert_eq!(g.dword_7c4d54, 1);
        assert_eq!(g.dword_7c4d50, 0);
        assert_eq!(g.dword_7c4d58, 0);
        assert_eq!(g.dword_7c4d5c, 0);
        assert_eq!(g.dword_7c4d24, 0);
        assert_eq!(g.dword_7c4d28, 0);
        assert_eq!(g.dword_7c4d30, 0);
        assert_eq!(g.dword_7c4d34, 0);
        assert_eq!(g.dword_7c4d14, 1);
        assert_eq!(g.dword_7c4d20, 2);
        assert_eq!(g.dword_7c4d1c, 0);
        assert_eq!(g.dword_7c4d10, 1);
        assert_eq!(g.dword_7c4d18, 3);
        assert_eq!(g.dword_7c4cec, 0xCAFE);
        assert_eq!(g.dword_7c4ce4, 0xDCE4);
        assert_eq!(g.dword_7c4cfc, 0);
        assert_eq!(g.dword_7c4cf8, 0xCF8);
        assert_eq!(g.dword_7c4cf4, 0xCF4);
        assert_eq!(g.dword_7c4cf0, 0xCF0);
        assert_eq!(g.items[0][6], 0x33);
        assert_eq!(g.items[1][9], 1);
        for i in 0..=16 {
            assert_eq!(g.words_7c4bf8[34 + i], i as u16);
        }

        let mut snap = [7u32; 42];
        snap[0] = 0xA0;
        snap[1] = 0x31;
        snap[3] = 0x33;
        snap[34] = 0;
        for w in &mut snap[5..25] {
            *w = 0;
        }
        for w in &mut snap[29..33] {
            *w = 0;
        }
        let expected = vec![
            Sub4c4f40Call::C451060,
            Sub4c4f40Call::C451120,
            Sub4c4f40Call::C451150 { selector: 77 },
            Sub4c4f40Call::C4530B0 {
                info: [0x11, 0x22, 0],
            },
            Sub4c4f40Call::C453090 { record1: 0 },
            Sub4c4f40Call::C4510F0 { filter: None },
            Sub4c4f40Call::C472530 {
                car: 0x1234,
                arg: 0x33,
            },
            Sub4c4f40Call::FprintfRating { rating: 90 },
            Sub4c4f40Call::C472530 {
                car: 0x1234,
                arg: 0x33,
            },
            Sub4c4f40Call::C476EF0 { rating: 90 },
            Sub4c4f40Call::C4C3440 {
                item: 0,
                a: 0,
                b: 0,
            },
            Sub4c4f40Call::C4C3B10 { item: 1, index: 1 },
            Sub4c4f40Call::C4C40E0 {
                count: 2,
                target: Sub4c4f40ListTarget::C3a,
            },
            Sub4c4f40Call::C4510F0 { filter: None },
            Sub4c4f40Call::C451B30,
            Sub4c4f40Call::C451B70,
            Sub4c4f40Call::C451BB0,
            Sub4c4f40Call::Rand,
            Sub4c4f40Call::Rand,
            Sub4c4f40Call::C4510F0 {
                filter: Some((1, 0xABCD)),
            },
            Sub4c4f40Call::C450B50 {
                a1: 0xABCD,
                a2: 0x31,
                out62: 1,
                out63: 0x55,
            },
            Sub4c4f40Call::C450CB0 {
                v62: 1,
                v63: 0x55,
                buf: snap,
            },
            Sub4c4f40Call::C4C61F0,
            Sub4c4f40Call::C472BE0 {
                car: 0x7777,
                result: 1,
            },
        ];
        assert_eq!(h.calls, expected);
    }

    #[test]
    fn retail_align_upgrade69_sub_4c4f40_selected_v49_one_filter_and_clamp() {
        let mut g = Sub4c4f40State::default();
        g.words_7c4bf8[0] = 1;
        g.dword_7c4b40 = 0x1234;
        let mut h = Sub4c4f40RecordingHost::default();
        h.out_451060[2] = 0;
        h.out_451120[13] = 12;
        h.ret_4530b0 = 0;
        h.out_451150[1] = 1;
        h.out_451150[4] = 16;
        h.out_451150[5] = 0x1234;
        h.out_451150[27] = 2.0f32.to_bits();
        h.out_451150[28..33].copy_from_slice(&[0xE4, 0, 0xF8, 0xF4, 0xF0]);
        h.rating = 4.5;
        h.out_4510f0 = vec![7u32; 42];
        h.out_4510f0[3] = 0x44;
        h.span = [0.0, 0.5, 1.0];
        for i in 0..32 {
            g.items[i][3] = 0x1000 + i as u32;
            g.items[i][5] = 0x2000 + i as u32;
        }

        let ret = sub_4c4f40_upgrade(&mut g, &mut h);
        assert_eq!(ret, 16);
        assert_eq!(g.dword_7c4d44, 16);
        assert_eq!(g.dword_7c4d48, 1);
        assert_eq!(g.dword_7c4d4c, 1);
        assert_eq!(g.dword_7c4d54, 15);
        assert_eq!(g.dword_7c4d50, 0);
        assert_eq!(g.dword_7c4d58, 0);
        assert_eq!(g.dword_7c4d5c, 0);
        assert_eq!(g.dword_7c4d10, 2);
        assert_eq!(g.dword_7c4d18, 0);
        assert_eq!(g.dword_7c4ce4, 0xE4);
        assert_eq!(g.words_7c4bf8[0], 1);
        for i in 0..16 {
            assert_eq!(g.words_7c4bf8[1 + i], i as u16);
        }
        for w in &g.words_7c4bf8[17..33] {
            assert_eq!(*w, 0x0101);
        }
        assert_eq!(g.words_7c4bf8[33], 0);
        assert_eq!(g.words_7c4bf8[34], 0);
        let b10: Vec<_> = h
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub4c4f40Call::C4C3B10 { item, index } => Some((*item, *index)),
                _ => None,
            })
            .collect();
        assert_eq!(b10.len(), 16);
        assert_eq!(b10[0], (1, 1));
        assert_eq!(b10[14], (15, 15));
        assert_eq!(b10[15], (16, 16));
        assert_eq!(
            h.calls[27],
            Sub4c4f40Call::C4C40E0 {
                count: 16,
                target: Sub4c4f40ListTarget::Bf8,
            }
        );
        assert_eq!(
            h.calls
                .iter()
                .filter(|c| matches!(c, Sub4c4f40Call::C451B30))
                .count(),
            15
        );
        assert_eq!(
            h.calls
                .iter()
                .filter(|c| matches!(c, Sub4c4f40Call::C4C61F0))
                .count(),
            15
        );
    }

    #[test]
    fn retail_align_upgrade69_sub_4c4f40_selected_v49_two_boost_and_zero_ranges() {
        let mut g = Sub4c4f40State::default();
        g.dword_7c4b40 = 0x50;
        g.dword_825d9c = 7;
        for i in 0..32 {
            g.items[i][3] = 0x3000 + i as u32;
            g.items[i][5] = 0x4000 + i as u32;
        }
        let mut h = Sub4c4f40RecordingHost::default();
        h.out_451060[2] = 0;
        h.out_451120[13] = 5;
        h.ret_4530b0 = 0;
        h.out_451150[1] = 2;
        h.out_451150[4] = 3;
        h.out_451150[5] = 0x22;
        h.out_451150[27] = 1.0f32.to_bits();
        h.out_451150[28..33].copy_from_slice(&[0xDCE4, 0, 0xCF8, 0xCF4, 0xCF0]);
        h.rating = 4.5;
        h.out_4510f0 = vec![7u32; 42];
        h.out_4510f0[0] = 0xA0;
        h.out_4510f0[1] = 0x31;
        h.out_4510f0[3] = 0x33;
        h.out_4510f0[34] = 0x99;
        h.out_451090[41] = 2;
        h.ret_451090 = 1;
        h.span = [0.0, 0.5, 1.0];
        h.rand_values = vec![15, 15, 30, 30, 40, 40];
        h.out62 = 1;
        h.out63 = 0x77;
        h.ret_4c61f0 = vec![1, 3, 5];
        h.ret_472be0 = vec![1, 0, 1];

        let ret = sub_4c4f40_upgrade(&mut g, &mut h);
        assert_eq!(ret, 4);
        assert_eq!(g.dword_7c4d44, 4);
        assert_eq!(g.dword_7c4d48, 1);
        assert_eq!(g.dword_7c4d4c, 1);
        assert_eq!(g.dword_7c4d54, 3);
        assert_eq!(g.dword_7c4d10, 2);
        assert_eq!(g.dword_7c4d18, 0);
        assert_eq!(g.dword_7c4cec, 1);
        assert_eq!(g.dword_7c4cfc, 0);
        assert_eq!(g.items[1][9], 1);
        assert_eq!(g.items[2][9], 0);
        assert_eq!(g.items[3][9], 1);
        for i in 0..17 {
            assert_eq!(g.words_7c4bf8[1 + i], i as u16);
        }
        for i in 34..51 {
            assert_eq!(g.words_7c4bf8[i], 0);
        }
        assert_eq!(
            h.calls[14],
            Sub4c4f40Call::C4C40E0 {
                count: 4,
                target: Sub4c4f40ListTarget::C3a,
            }
        );
        let idx090 = h
            .calls
            .iter()
            .position(|c| matches!(c, Sub4c4f40Call::C451090))
            .unwrap();
        assert_eq!(h.calls[idx090 - 1], Sub4c4f40Call::C4510F0 { filter: None });
        assert_eq!(h.calls[idx090 + 1], Sub4c4f40Call::C451B30);

        let mut base = [7u32; 42];
        base[0] = 0xA0;
        base[1] = 0x31;
        base[3] = 0x33;
        base[34] = 0;
        let mut s1 = base;
        for i in 5..25 {
            s1[i] = 0;
        }
        let mut s2 = s1;
        for i in 29..33 {
            s2[i] = 0;
        }
        let mut s3 = s2;
        for i in 25..29 {
            s3[i] = 0;
        }
        let snaps: Vec<_> = h
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub4c4f40Call::C450CB0 { buf, .. } => Some(*buf),
                _ => None,
            })
            .collect();
        assert_eq!(snaps, vec![s1, s2, s3]);
        let b50: Vec<_> = h
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub4c4f40Call::C450B50 { a1, a2, .. } => Some((*a1, *a2)),
                _ => None,
            })
            .collect();
        assert_eq!(b50, vec![(0x3001, 0x31), (0x3002, 0x31), (0x3003, 0x31)]);
    }

    #[test]
    fn retail_align_upgrade69_sub_4c4f40_branch_a_v49_one_snapshot_and_memmove() {
        let mut g = Sub4c4f40State::default();
        g.dword_7c4b40 = 0x50;
        g.dword_7c4b48 = 0x4848;
        g.dword_7c4b4c = 0x4C4C;
        g.dword_7c4c9c = 0x9C9C;
        g.dword_7c4b54 = 0xB54;
        g.dword_7c4b58 = 0xB58;
        g.dword_7c4b5c = 0xB5C;
        g.dword_7c4b60 = 0xB60;
        g.dword_7c4ba8 = 0xBA8;
        g.dword_7c4bac = 0xBAC;
        g.dword_7c4bb0 = 0xBB0;
        g.dword_7c4bb4 = 0xBB4;
        g.dword_7c4cec = 0xFEED;
        g.dword_7c4d44 = 5;
        g.dword_7c4d54 = 2;
        for i in 0..SUB_4C4F40_UI_BLOCK_WORDS {
            g.g_7c3c04[i] = 0x1000_0000 + i as u32;
        }
        for i in 0..32 {
            g.items[i][0] = 0x100 + i as u32;
        }
        g.words_7c4bf8[18] = 1;
        g.words_7c4bf8[19] = 1;
        g.words_7c4bf8[20] = 0;
        g.words_7c4bf8[4] = 0x4444;
        g.words_7c4bf8[5] = 0x5555;
        let old_3c10: Vec<u32> = g.g_7c3c04[3..3 + SUB_4C4F40_3C10_WORDS].to_vec();

        let mut h = Sub4c4f40RecordingHost::default();
        for i in 0..SUB_4C4F40_BIG_WORDS {
            h.out_451060[i] = 0x2000_0000 + i as u32;
        }
        h.out_451060[0] = 0xAA;
        h.out_451060[1] = 0xBB;
        h.out_451060[2] = 0;
        h.out_451120[13] = 9;
        h.ret_4530b0 = 5;
        h.out_451150[1] = 1;
        h.out_451150[4] = 0;
        h.out_451150[5] = 0x55;
        h.out_451150[27] = 0.5f32.to_bits();
        h.out_451150[28..33].copy_from_slice(&[0xDCE4, 0, 0xCF8, 0xCF4, 0xCF0]);
        h.out_451150[63..68].copy_from_slice(&[0xDCE4, 0, 0xCF8, 0xCF4, 0xCF0]);
        h.rating = 4.5;
        h.out_4510f0 = vec![7u32; 42];
        h.out_4510f0[3] = 0x66;
        h.span = [0.0, 0.5, 1.0];
        h.out62 = 0;

        let ret = sub_4c4f40_upgrade(&mut g, &mut h);
        assert_eq!(ret, 4);
        assert_eq!(g.dword_7c4d44, 4);
        assert_eq!(g.dword_7c4d54, 1);
        assert_eq!(g.dword_7c4d48, 0);
        assert_eq!(g.dword_7c4d10, 0);
        assert_eq!(g.dword_7c4d18, 3);
        assert_eq!(g.dword_7c4cec, 0xFEED);
        assert_eq!(g.dword_7c4ce4, 0xDCE4);
        assert_eq!(g.dword_7c4b54, 0xB54);
        assert_eq!(g.dword_7c4b58, 0xB58);
        assert_eq!(g.dword_7c4b5c, 0xB5C);
        assert_eq!(g.dword_7c4b60, 0xB60);
        assert_eq!(g.dword_7c4ba8, 0xBA8);
        assert_eq!(g.dword_7c4bac, 0xBAC);
        assert_eq!(g.dword_7c4bb0, 0xBB0);
        assert_eq!(g.dword_7c4bb4, 0xBB4);
        assert_eq!(g.items[0][11], 0xB54);
        assert_eq!(g.items[0][12], 0xB58);
        assert_eq!(g.items[0][13], 0xB5C);
        assert_eq!(g.items[0][14], 0xB60);
        assert_eq!(g.items[0][8], 0x4848);
        assert_eq!(g.items[0][9], 0x4C4C);
        assert_eq!(g.items[3][0], 0x104);
        assert_eq!(g.items[4][0], 0x104);
        assert_eq!(g.items[1][26], 1);
        assert_eq!(g.items[2][26], 2);
        assert_eq!(g.items[3][26], 3);
        assert_eq!(g.g_7c3c04[0], h.out_451060[643]);
        assert_eq!(g.g_7c3c04[1], h.out_451060[644]);
        assert_eq!(g.g_7c3c04[2], h.out_451060[645]);
        assert_eq!(&g.g_7c3c04[3..3 + 967], old_3c10.as_slice());
        assert_eq!(
            &g.g_7c3c04[970..1577],
            &h.out_451060[643 + 970..643 + 970 + 607]
        );
        assert_eq!(g.words_7c4bf8[4], 0x5555);
        assert_eq!(g.words_7c4bf8[18], 1);
        assert_eq!(g.words_7c4bf8[19], 1);
        assert_eq!(g.words_7c4bf8[20], 1);
        assert_eq!(
            h.calls
                .iter()
                .filter(|c| matches!(
                    c,
                    Sub4c4f40Call::C4C40E0 {
                        target: Sub4c4f40ListTarget::Bf8,
                        count: 4
                    }
                ))
                .count(),
            1
        );
        assert!(!h.calls.iter().any(|c| matches!(
            c,
            Sub4c4f40Call::C4C3440 { .. } | Sub4c4f40Call::C4C3B10 { .. }
        )));
        assert_eq!(g.items[0][6], 0x66);
    }

    #[test]
    fn retail_align_upgrade69_sub_4c4f40_branch_a_v49_zero_two_and_other() {
        let mut g0 = Sub4c4f40State::default();
        g0.dword_7c4d44 = 2;
        g0.dword_7c4d54 = 1;
        g0.dword_7c4cec = 3;
        let mut h0 = Sub4c4f40RecordingHost::default();
        h0.ret_4530b0 = 5;
        h0.out_451150[1] = 0;
        h0.out_451150[4] = 0;
        h0.out_451150[27] = 0.5f32.to_bits();
        h0.out_4510f0[3] = 0x77;
        h0.span = [0.0, 0.5, 1.0];
        let r0 = sub_4c4f40_upgrade(&mut g0, &mut h0);
        assert_eq!(r0, 2);
        assert_eq!(g0.dword_7c4d44, 2);
        assert_eq!(g0.dword_7c4d54, 1);
        assert_eq!(g0.dword_7c4d10, 0);
        assert_eq!(g0.dword_7c4d18, 3);
        assert_eq!(
            h0.calls
                .iter()
                .filter(|c| matches!(
                    c,
                    Sub4c4f40Call::C4C40E0 {
                        count: 2,
                        target: Sub4c4f40ListTarget::C3a
                    }
                ))
                .count(),
            1
        );
        assert!(!h0.calls.iter().any(|c| matches!(
            c,
            Sub4c4f40Call::C4C3440 { .. } | Sub4c4f40Call::C4C3B10 { .. }
        )));

        let mut g2 = Sub4c4f40State::default();
        g2.dword_7c4d44 = 0;
        g2.dword_7c4cec = 0x22;
        let mut h2 = Sub4c4f40RecordingHost::default();
        h2.ret_4530b0 = 5;
        h2.out_451150[1] = 2;
        h2.out_451150[4] = 0;
        h2.out_451150[27] = 0.9f32.to_bits();
        h2.out_451090[41] = 1;
        h2.ret_451090 = 1;
        let r2 = sub_4c4f40_upgrade(&mut g2, &mut h2);
        assert_eq!(r2, 0);
        assert_eq!(g2.dword_7c4d44, 0);
        assert_eq!(g2.dword_7c4d10, 1);
        assert_eq!(g2.dword_7c4d18, 5);
        assert_eq!(
            h2.calls
                .iter()
                .filter(|c| matches!(c, Sub4c4f40Call::C451090))
                .count(),
            1
        );
        assert!(!h2
            .calls
            .iter()
            .any(|c| matches!(c, Sub4c4f40Call::C4C40E0 { .. })));

        let mut g9 = Sub4c4f40State::default();
        g9.dword_7c4d44 = 0;
        let mut h9 = Sub4c4f40RecordingHost::default();
        h9.ret_4530b0 = 5;
        h9.out_451150[1] = 9;
        h9.out_451150[27] = 1.0f32.to_bits();
        let r9 = sub_4c4f40_upgrade(&mut g9, &mut h9);
        assert_eq!(r9, 0);
        assert_eq!(g9.dword_7c4d10, 1);
        assert_eq!(g9.dword_7c4d18, 0);
        assert!(!h9
            .calls
            .iter()
            .any(|c| matches!(c, Sub4c4f40Call::C4C40E0 { .. } | Sub4c4f40Call::C451090)));
    }

    #[test]
    fn retail_align_upgrade69_sub_4c4f40_tail_filters_and_force_cec() {
        let mut g = Sub4c4f40State::default();
        g.dword_7c4b40 = 0x10;
        g.dword_825d9c = 1;
        g.items[1][5] = 0x111;
        g.items[2][5] = 0x222;
        let mut h = Sub4c4f40RecordingHost::default();
        h.ret_4530b0 = 0;
        h.out_451150[1] = 0;
        h.out_451150[4] = 2;
        h.out_451150[5] = 0xAA;
        h.out_451150[27] = 1.25f32.to_bits();
        h.out_451150[29] = 0xCFC;
        h.out_451150[28] = 0xDCE4;
        h.out_4510f0[3] = 0x77;
        h.span = [0.0, 0.5, 1.0];
        h.ret_4c61f0 = vec![1, 1];
        h.ret_472be0 = vec![1, 1];
        let ret = sub_4c4f40_upgrade(&mut g, &mut h);
        assert_eq!(ret, 3);
        assert_eq!(g.dword_7c4d44, 3);
        assert_eq!(g.dword_7c4cec, 1);
        assert_eq!(g.dword_7c4cfc, 0xCFC);
        assert_eq!(g.items[1][9], 0);
        assert_eq!(g.items[2][9], 0);
        assert_eq!(g.dword_7c4d18, 2);
        let reset: Vec<_> = h
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub4c4f40Call::C472BE0 { car, result } => Some((*car, *result)),
                _ => None,
            })
            .collect();
        assert_eq!(reset, vec![(0x111, 1), (0x222, 1)]);
    }

    #[test]
    fn retail_align_upgrade69_sub_4c5a30_mode_zero_match_and_override() {
        let mut g = Sub4c5a30State::default();
        g.dword_7c4bec = 0;
        g.dword_7c4ce4 = 2;
        g.dword_7c4ca4 = 1;
        g.dword_7c4b40 = 0x4040;
        g.dword_7c4d30 = 0x3030;
        g.dword_7c4d34 = 0x3434;
        g.dword_7c4cc0 = 0xC0;
        g.dword_7c4cc4 = 0xC4;
        g.dword_7c4cc8 = 0x55;
        g.dword_7c4ccc = 0x66;
        g.dword_7c4cd0 = 0x77;
        g.dword_7c4cd4 = 0x88;
        g.dword_7c4cd8 = 0x99;
        g.bytes_7c4bd8 = [0xFF; 8];
        g.dword_7c4cec = 5;
        let mut h = Sub4c5a30RecordingHost::default();
        h.ret_472ea0 = vec![1];
        h.ret_4c30e0 = 1;

        let ret = sub_4c5a30_upgrade(&mut g, 1.25, &mut h);
        assert_eq!(ret, 1);
        assert_eq!(g.dword_7c4d10, 1);
        assert_eq!(g.dword_7c4d60, 1);
        assert_eq!(g.dword_7c4d14, 0);
        assert_eq!(g.dword_7c4d18, 3);
        assert_eq!(g.dword_7c4d1c, 0);
        assert_eq!(g.dword_7c4d20, 2);
        assert_eq!(g.dword_7c4cc8, 0);
        assert_eq!(g.dword_7c4ccc, 0);
        assert_eq!(g.dword_7c4cd0, 0);
        assert_eq!(g.dword_7c4cd4, 0xC0);
        assert_eq!(g.dword_7c4cd8, 0xC4);
        assert_eq!(g.bytes_7c4bd8, [0; 8]);
        assert_eq!(g.dword_7c4ca0, 1);
        assert_eq!(g.dword_7c4d50, 1);
        assert_eq!(g.dword_7c4d4c, 0);
        assert_eq!(g.dword_7c4d54, 1);
        assert_eq!(g.dword_7c4d58, 4);
        assert_eq!(g.dword_7c4d5c, 3);
        assert_eq!(g.dword_7c4d48, 1);
        assert_eq!(g.dword_7c4d44, 9);
        assert_eq!(g.dword_7c4ca8, 999);
        assert_eq!(g.dword_7c4cac, 1);
        assert_eq!(g.byte_7c4cb0, 0);
        assert_eq!(g.byte_7c4cb1, 1);
        assert_eq!(g.byte_7c4cb2, 0);
        assert_eq!(g.byte_7c4cb3, 1);
        assert_eq!(g.items[0][7], 8);
        assert_eq!(g.dword_7c4d30, 0x3030);
        assert_eq!(g.dword_7c4d34, 0x3434);

        let expected = vec![
            Sub4c5a30Call::C4C3570 {
                item: 0,
                a2: 0,
                a3: 0,
                a4: 0,
                a5_bits: 1.25f64.to_bits(),
            },
            Sub4c5a30Call::C472EA0 {
                car: 0x4040,
                result: 1,
            },
            Sub4c5a30Call::C4C3A20 { item: 1, index: 1 },
            Sub4c5a30Call::C4C37A0 {
                item: 2,
                flag: false,
            },
            Sub4c5a30Call::C4C37A0 {
                item: 3,
                flag: false,
            },
            Sub4c5a30Call::C4C37A0 {
                item: 4,
                flag: true,
            },
            Sub4c5a30Call::C4C37A0 {
                item: 5,
                flag: false,
            },
            Sub4c5a30Call::C4C30E0 { arg: 2, result: 1 },
            Sub4c5a30Call::C4C4060 { item: 6 },
            Sub4c5a30Call::C4C4060 { item: 7 },
            Sub4c5a30Call::C4C4060 { item: 8 },
            Sub4c5a30Call::C4C40E0 {
                count: 1,
                target: 0,
            },
        ];
        assert_eq!(h.calls, expected);
    }

    #[test]
    fn retail_align_upgrade69_sub_4c5a30_mode_one_three_outcomes() {
        let cases = [
            ([0i32, 0], 0u32, 2u32, 6u32, 0u32, 1u32, 5u32, 8u32, 2u32),
            ([1, 1], 2, 0, 4, 2, 2, 0, 6, 2),
            ([1, 0], 1, 1, 5, 0, 4, 0, 6, 2),
        ];
        for (ea, d50, d4c, ca0, d54, d5c, d58, d44, d48) in cases {
            let mut g = Sub4c5a30State::default();
            g.dword_7c4bec = 1;
            g.dword_7c4ce4 = 2;
            g.dword_7c4b40 = 0xAA;
            g.dword_7c4b94 = 0xBB;
            g.dword_7c4cec = 7;
            let mut h = Sub4c5a30RecordingHost::default();
            h.ret_472ea0 = vec![ea[0], ea[1]];
            h.ret_4c30e0 = 1;
            let ret = sub_4c5a30_upgrade(&mut g, -0.75, &mut h);
            assert_eq!(ret, 8);
            assert_eq!(g.dword_7c4d50, d50);
            assert_eq!(g.dword_7c4d4c, d4c);
            assert_eq!(g.dword_7c4d54, d54);
            assert_eq!(g.dword_7c4d58, d58);
            assert_eq!(g.dword_7c4d5c, d5c);
            assert_eq!(g.dword_7c4d44, d44);
            assert_eq!(g.dword_7c4d48, d48);
            assert_eq!(g.dword_7c4ca0, ca0);
            assert_eq!(g.dword_7c4d2c, 1);
            assert_eq!(g.dword_7c4d24, 0);
            assert_eq!(g.dword_7c4d28, 0);
            assert_eq!(g.dword_7c4cac, 8);
            assert_eq!(g.dword_7c4ca8, 999);
            assert_eq!(g.byte_7c4cb0, 0);
            assert_eq!(g.byte_7c4cb1, 1);
            assert_eq!(g.byte_7c4cb2, 1);
            assert_eq!(g.byte_7c4cb3, 0);
            assert_eq!(g.items[0][7], if ea[0] != 0 { 8 } else { 0 });
            assert_eq!(g.items[1][7], if ea[1] != 0 { 8 } else { 0 });
            let bits = (-0.75f64).to_bits();
            assert_eq!(
                h.calls[0],
                Sub4c5a30Call::C4C3570 {
                    item: 0,
                    a2: 0,
                    a3: 0,
                    a4: 0,
                    a5_bits: bits
                }
            );
            assert_eq!(
                h.calls[1],
                Sub4c5a30Call::C472EA0 {
                    car: 0xAA,
                    result: ea[0]
                }
            );
            assert_eq!(
                h.calls[2],
                Sub4c5a30Call::C4C3570 {
                    item: 1,
                    a2: 1,
                    a3: 1,
                    a4: 1,
                    a5_bits: bits
                }
            );
            assert_eq!(
                h.calls[3],
                Sub4c5a30Call::C472EA0 {
                    car: 0xBB,
                    result: ea[1]
                }
            );
            assert_eq!(
                h.calls.last().unwrap(),
                &Sub4c5a30Call::C4C40E0 {
                    count: d54 + d4c,
                    target: 0
                }
            );
            assert_eq!(
                h.calls
                    .iter()
                    .filter(|c| matches!(c, Sub4c5a30Call::C4C4060 { .. }))
                    .count() as u32,
                d5c
            );
        }
    }

    #[test]
    fn retail_align_upgrade69_sub_4c5a30_default_and_gates() {
        let mut g = Sub4c5a30State::default();
        g.dword_7c4bec = 9;
        g.dword_7c4ce4 = 2;
        g.dword_7c4cec = 7;
        g.dword_7c4d24 = 0x5555;
        g.dword_7c4d28 = 0x6666;
        g.dword_7c4d2c = 0x7777;
        g.dword_7c4ca0 = 0;
        g.dword_7c4d30 = 0x33;
        g.dword_7c4d34 = 0x44;
        let mut h = Sub4c5a30RecordingHost::default();
        h.ret_4c30e0 = 1;
        let ret = sub_4c5a30_upgrade(&mut g, 0.0, &mut h);
        assert_eq!(ret, 8);
        assert_eq!(g.dword_7c4d24, 0x5555);
        assert_eq!(g.dword_7c4d28, 0x6666);
        assert_eq!(g.dword_7c4d2c, 0x7777);
        assert_eq!(g.dword_7c4d44, 0);
        assert_eq!(g.dword_7c4d48, 0);
        assert_eq!(g.dword_7c4d30, 0);
        assert_eq!(g.dword_7c4d34, 0);
        assert_eq!(g.dword_7c4ca8, 0);
        assert_eq!(g.dword_7c4cac, 8);
        assert_eq!(g.byte_7c4cb0, 1);
        assert_eq!(g.byte_7c4cb1, 1);
        assert_eq!(g.byte_7c4cb2, 1);
        assert_eq!(g.byte_7c4cb3, 0);
        assert_eq!(
            h.calls,
            vec![
                Sub4c5a30Call::C4C30E0 { arg: 2, result: 1 },
                Sub4c5a30Call::C4C40E0 {
                    count: 0,
                    target: 0
                }
            ]
        );

        let mut g2 = Sub4c5a30State::default();
        g2.dword_7c4bec = 0;
        g2.dword_7c4ce4 = 2;
        g2.dword_7c4ca4 = 2;
        g2.dword_7c4d04 = 4;
        g2.dword_7c4b40 = 0x4040;
        g2.dword_7c4cec = 7;
        g2.dword_7c4d30 = 0x33;
        g2.dword_7c4d34 = 0x44;
        let mut h2 = Sub4c5a30RecordingHost::default();
        h2.ret_472ea0 = vec![0];
        h2.ret_4c30e0 = 0;
        let r2 = sub_4c5a30_upgrade(&mut g2, 0.25, &mut h2);
        assert_eq!(r2, 1);
        assert_eq!(g2.dword_7c4d10, 1);
        assert_eq!(g2.dword_7c4ca0, 2);
        assert_eq!(g2.dword_7c4d50, 0);
        assert_eq!(g2.dword_7c4d4c, 1);
        assert_eq!(g2.dword_7c4d54, 1);
        assert_eq!(g2.dword_7c4d58, 5);
        assert_eq!(g2.dword_7c4d5c, 0);
        assert_eq!(g2.dword_7c4d48, 1);
        assert_eq!(g2.dword_7c4d44, 7);
        assert_eq!(g2.dword_7c4ca8, 999);
        assert_eq!(g2.dword_7c4cac, 999);
        assert_eq!(g2.byte_7c4cb0, 0);
        assert_eq!(g2.byte_7c4cb1, 0);
        assert_eq!(g2.byte_7c4cb2, 1);
        assert_eq!(g2.byte_7c4cb3, 1);
        assert_eq!(g2.items[0][7], 0);
        assert_eq!(g2.dword_7c4d30, 0x33);
        assert_eq!(g2.dword_7c4d34, 0x44);
        let flags: Vec<_> = h2
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub4c5a30Call::C4C37A0 { item, flag } => Some((*item, *flag)),
                _ => None,
            })
            .collect();
        assert_eq!(
            flags,
            vec![(2, false), (3, false), (4, false), (5, false), (6, false)]
        );
        assert_eq!(
            h2.calls.last().unwrap(),
            &Sub4c5a30Call::C4C40E0 {
                count: 2,
                target: 0
            }
        );

        let mut g3 = Sub4c5a30State::default();
        g3.dword_7c4bec = 0;
        g3.dword_7c4ce4 = 2;
        g3.dword_7c4ca4 = 2;
        g3.dword_7c4d04 = 4;
        g3.dword_7c4b40 = 0x4040;
        g3.dword_7c4cec = 7;
        g3.dword_825d6c = 1;
        let mut h3 = Sub4c5a30RecordingHost::default();
        h3.ret_472ea0 = vec![0];
        h3.ret_4c30e0 = 1;
        let r3 = sub_4c5a30_upgrade(&mut g3, 0.25, &mut h3);
        assert_eq!(r3, 1);
        assert_eq!(g3.dword_7c4d50, 0);
        assert_eq!(g3.dword_7c4d4c, 1);
        assert_eq!(g3.dword_7c4d54, 1);
        assert_eq!(g3.dword_7c4d58, 5);
        assert_eq!(g3.dword_7c4d5c, 2);
        assert_eq!(g3.dword_7c4d48, 1);
        assert_eq!(g3.dword_7c4d44, 9);
        assert!(h3
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub4c5a30Call::C4C37A0 { flag, .. } => Some(*flag),
                _ => None,
            })
            .all(|f| f));
        let placed: Vec<_> = h3
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub4c5a30Call::C4C4060 { item } => Some(*item),
                _ => None,
            })
            .collect();
        assert_eq!(placed, vec![7, 8]);
    }
    #[test]
    fn retail_align_upgrade69_sub_4c5a30_modes_two_three_four() {
        let cases = [
            (2u32, vec![0i32, 0, 0, 0], 9u32, 0u32, 0u32, 4u32, 0usize),
            (3, vec![1, 1, 1, 1], 7, 1, 3, 0, 1),
            (4, vec![1, 0, 1, 0], 8, 4, 0, 0, 4),
        ];
        for (mode, ea, ca0, d5c, d54, d58, n4060) in cases {
            let mut g = Sub4c5a30State::default();
            g.dword_7c4bec = mode;
            g.dword_7c4ce4 = 2;
            g.dword_7c4cec = 3;
            g.dword_7c4d30 = 0x30;
            g.dword_7c4d34 = 0x34;
            g.dword_826566 = 4 << 16;
            g.dword_826568 = 7 << 16;
            g.flt_5ba268 = [1, 2, 3, 4, 5, 6, 7];
            for i in 0..4 {
                g.items[i][5] = 100 + i as u32;
                g.items[i][7] = 0xABCD_0000;
            }
            let mut h = Sub4c5a30RecordingHost::default();
            h.ret_472ea0 = ea.clone();
            h.ret_472d10 = vec![10, 11, 12, 13];
            h.ret_4c30e0 = 1;
            let ret = sub_4c5a30_upgrade(&mut g, 0.5, &mut h);
            assert_eq!(ret, 4);
            assert_eq!(g.dword_7c4d24, 7);
            assert_eq!(g.dword_7c4d28, 7);
            assert_eq!(g.dword_7c4ca0, ca0);
            assert_eq!(
                g.dword_7c4d50,
                ea.iter().filter(|v| **v != 0).count() as u32
            );
            assert_eq!(
                g.dword_7c4d4c,
                ea.iter().filter(|v| **v == 0).count() as u32
            );
            assert_eq!(g.dword_7c4d5c, d5c);
            assert_eq!(g.dword_7c4d54, d54);
            assert_eq!(g.dword_7c4d58, d58);
            assert_eq!(g.dword_7c4d44, 8);
            assert_eq!(g.dword_7c4d48, 4);
            assert_eq!(g.dword_7c4d30, 0);
            assert_eq!(g.dword_7c4d34, 0);
            assert_eq!(g.dword_7c4ca8, 999);
            assert_eq!(g.dword_7c4cac, 4);
            for i in 0..4 {
                assert_eq!(g.items[i][7], if ea[i] != 0 { 9 } else { 1 });
                assert_eq!(&g.items[i][15..22], &[1u32, 2, 3, 4, 5, 6, 7]);
                assert_eq!(g.items[i][25], 10 + i as u32);
            }
            assert_eq!(
                h.calls
                    .iter()
                    .filter(|c| matches!(c, Sub4c5a30Call::C4C4060 { .. }))
                    .count(),
                n4060
            );
            assert_eq!(
                h.calls
                    .iter()
                    .filter(|c| matches!(c, Sub4c5a30Call::C4C3A20 { .. }))
                    .count() as u32,
                d54
            );
            let expected_calls: Vec<_> = (0..4)
                .flat_map(|i| {
                    [
                        Sub4c5a30Call::C472D10 {
                            car: 100 + i as u32,
                            result: 10 + i as i32,
                        },
                        Sub4c5a30Call::C472EA0 {
                            car: 100 + i as u32,
                            result: ea[i],
                        },
                    ]
                })
                .collect();
            let actual_ea: Vec<_> = h
                .calls
                .iter()
                .filter(|c| {
                    matches!(
                        c,
                        Sub4c5a30Call::C472D10 { .. } | Sub4c5a30Call::C472EA0 { .. }
                    )
                })
                .cloned()
                .collect();
            assert_eq!(actual_ea, expected_calls);
            assert_eq!(
                h.calls.last().unwrap(),
                &Sub4c5a30Call::C4C40E0 {
                    count: d54 + 4 - (ea.iter().filter(|v| **v != 0).count() as u32),
                    target: 0
                }
            );
        }
    }
}
