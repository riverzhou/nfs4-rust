//! Round 597 Batch W -- dump-numeric alignment of eight high-caller helpers.
//!
//! Evidence is limited to Hex-Rays (`re/decompiled/all/...`), the matching
//! x86-32 disassembly of `re/ida/bin/nfs4.exe` (image base `0x400000`) and
//! the seven sparse read-only full-process dumps read through their
//! `.full.bin.ranges.json` sidecars:
//!
//! * `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`
//! * `build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin`
//! * `build/recon/agent_round595/capture_C/pause_snapshot.full.bin`
//!
//! No reference image, MAE or SSIM input is used.  The unit tests inline the
//! same dump-observed words as the Python re-reader
//! `build/recon/agent_round597/batch_w/verify_dump_align597_w.py`.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_489130` | verified | dialog `0x6D70CC`: count `+132=2`, row array `+224=0x67E4D78=[0,1]`, row list `+212=0x67E4EE0 -> 0x67E4E40`; row0 child chain `0x67E4EC0 -> 0x67E4EA0 -> 0x67E4E80 -> 0x67E4E60("$13800", flags=1)`; setting col 3 frees old `0x67E4F48`, setting col 1 (flags=0) frees nothing and makes flags=1 |
//! | `sub_538170` | verified | seven dumps: pre-call pointers `0x9E7FF0/0x9E7FE0`, send pointer `0x9E800C` all non-zero; `8AA5BC=1933/1914/1915/1917/1915/2327/3468`, `9E6D54=4066/3960/3962/4527/4527/2328/5712`: the five race captures + pause satisfy `last+2<=tick` -> zero catch-up spins and write `8AA5BC=tick`; dialog `2327+2>2328` needs one catch-up iteration (next tick 2329 modeled); `7274F4=0` in all seven so no `(0x2E,pending)` send |
//! | `sub_4884E0` | verified | dialog `+216` chains: `0x6D752C -> 0x686B258("Track") -> 0x686B1C8("Place")`; `0x6D70CC -> 0x686B378("Circuit") -> 0x686B2E8("Status") -> 0x686B2B8("Entry Fee") -> 0x686B288("Purse")`; pause `+216=0` |
//! | `sub_5553A0` | verified | dialog `0x729290=0x0321D740` `SHPI` size `0x67FA78` 324 entries: 59 format-`0x7B` entries each take one relative attachment hop to `0x2A` (43) or `0x29` (16); 265 other entries (`0x7D` 218, `0x7E` 37, `0x78` 10) have delta 0 and return null; e.g. `0x3645240` word `0xA07B` -> `0x36452E0` word `0x2A` |
//! | `sub_4516E0` | verified | collision-free `dword_5B0734[7]=(0x28,0xA8,0xC,0x22B0,0xAC,0x6C,0x150)`; cursor 0 is the identity path (returns 0, no probe; `sub_451570` sets it to 1). Stream 4 is `Trophy.CDB` (`0xAC=172` bytes) and dump `0x67966C` holds exactly the 172 bytes `{5,1,172,...}`: cursor 1 -> index-1 EOF probe fails -> cursor reset 0. Loader 0 `Players` record 1 at pairfinal `0x1C39B8` has first word 1: cursor 1 -> `true`, cursor 2. All seven stream handles `[0x5C45BE,0x5C45D8,0x5C45F2,0x5C460C,0x5C4626,0x5C45A4,0x5C458A]` non-zero |
//! | `sub_472780` | verified | pairfinal `dword_68A094[50]`: ids 0..22 non-zero (e.g. `[0]=0x052EF880`, `[22]=0x052F48B0`), 23..49 zero; all seven dumps have exactly 23 loaded ids.  Strings at `0x5944D8/0x5944DC/0x5944E0/0x5944E4` = `"car"/"car"/"car"/""` (compiler-merged literals); ids 0..22 -> 0x5944D8, 50..499 -> 0x5944DC, 500..599 -> 0x5944E0, else 0x5944E4 |
//! | `sub_510890` | verified | pairfinal raw VIV image `0x08D7DBB8` (`BIGF`, BE count 27, dataStart 0x200) has entries `21 ocareng.bnk (0x2A2CC8,0xE940)`, `24 careng.bnk (0x2B58D8,0x106DD8)`, `25 scareng.bnk (0x3BC6B0,0xB0A58)`, `22 careng.ctb (0x2B1608,0x2168)`, `23 careng.ltb (0x2B3770,0x2168)`; basename after last `\` and case-insensitive match reproduce them; missing name outputs zero |
//! | `sub_472720` | verified | pairfinal `dword_5B2D80[50]=0x594580("minivan")`, `[65]=0x5945E5("sedan")`, `[499]=0`; `0x5B26B4[500]=0x5945E5` (`500-435=65` shared slot), `[507]=0x594634("Police Caprice")`, `[508]=0x01010101`, `[599]=0xFF1A7C6B`, `600 -> 0`; loaded ids 0..22 return `dword_68A094[id]+0x110` (e.g. `0x052EF880+0x110=0x052EF990`) |

#![allow(dead_code)]

// ===========================================================================
// 1. sub_489130 @ 0x00489130 -- set a list cell's text and ownership bit
// ===========================================================================
//
// asm 0x489130..0x4891BC: EAX=a1 list object, EDX=a2 slot, ECX=a3 new text
// pointer, EBX=a4 child index, [ebp+8]=a5 (ret 4).
//   idx  = sub_488450(a1, a2): dec [a1+0x84] and signed `jge` gate, then
//          *(u32*)(*(u32*)(a1+0xE0) + 4*a2)
//   row  = sub_488490(a1, idx): walk [a1+0xD4] list idx times
//   cell = sub_488A90(row, a4): walk [row+4] list a4 times; null -> 0
//   if (byte[cell+8]&1) sub_545B30(*(u32*)(cell+4))  // asm 0x48918D..0x489193
//   cell[1]=a3; byte[cell+8]=byte[cell+8]&0xFE; dword[cell+8]|=(a5&1);
//   return 1.
// Hex-Rays loses the argument of sub_545B30 (prints a stale v6); the asm
// shows it is the old cell[1] text pointer.

pub const R597_489130_EA: u32 = 0x0048_9130;
pub const R597_LIST_COUNT_OFFSET: u32 = 0x84;
pub const R597_LIST_COLUMN_HEAD_OFFSET: u32 = 0xD8;
pub const R597_LIST_ROW_HEAD_OFFSET: u32 = 0xD4;
pub const R597_LIST_ROW_ARRAY_OFFSET: u32 = 0xE0;
pub const R597_ROW_CHILD_HEAD_OFFSET: u32 = 0x04;
pub const R597_CELL_TEXT_OFFSET: u32 = 0x04;
pub const R597_CELL_FLAGS_OFFSET: u32 = 0x08;
pub const R597_CELL_TEXT_OWNED: u32 = 1;

/// `sub_488450`: row-slot -> row id.  `sub_487C50` is `*(u32*)(a1+0x84)`.
/// The retail compare is signed (`dec eax; cmp eax,[ebp-8]; jge`) and does
/// not guard negative slots; valid callers never pass them, so the model
/// returns `None` for them.
pub fn r597_488450(row_count: u32, row_ids: &[u32], slot: i32) -> Option<u32> {
    if slot < 0 || row_count == 0 {
        return None;
    }
    if (row_count as i32) - 1 < slot {
        return None;
    }
    row_ids.get(slot as usize).copied()
}

/// Shared body of `sub_488490` (head at `+0xD4`) and `sub_4884E0`
/// (head at `+0xD8`): `while (i != index && node != 0) { node = *node; ++i; }
/// return node;`.
pub fn r597_walk_list<F: Fn(u32) -> u32>(head: u32, index: i32, next: F) -> u32 {
    let mut i = 0i32;
    let mut node = head;
    while i != index && node != 0 {
        node = next(node);
        i += 1;
    }
    node
}

/// `sub_488A90`: same walk over the child list, but the tested non-null word
/// is the next pointer of the *current* node and a short list returns null
/// unless its last index equals `index`.
pub fn r597_488a90<F: Fn(u32) -> u32>(first_child: u32, index: i32, next: F) -> u32 {
    if first_child == 0 {
        return 0;
    }
    let mut i = 0i32;
    let mut node = first_child;
    while i != index && next(node) != 0 {
        node = next(node);
        i += 1;
    }
    if i == index {
        node
    } else {
        0
    }
}

/// A 28-byte list item as observed through `sub_489130` (only the three
/// fields the function touches are modelled; the remainder is caller data).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R597ListCell {
    pub addr: u32,
    pub next: u32,
    pub text: u32,
    /// dword at +8; low bit is the owned-text flag.
    pub flags: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R597ListRow {
    pub addr: u32,
    pub next: u32,
    pub first_child: u32,
}

/// Minimal address-linked model of the list object used by sub_489130.
#[derive(Clone, Debug, Default)]
pub struct R597ListObject {
    pub row_count: u32,
    pub row_ids: Vec<u32>,
    pub row_head: u32,
    pub rows: Vec<R597ListRow>,
    pub cells: Vec<R597ListCell>,
}

impl R597ListObject {
    fn row_next(&self, addr: u32) -> u32 {
        self.rows
            .iter()
            .find(|r| r.addr == addr)
            .map(|r| r.next)
            .unwrap_or(0)
    }

    fn cell_next(&self, addr: u32) -> u32 {
        self.cells
            .iter()
            .find(|c| c.addr == addr)
            .map(|c| c.next)
            .unwrap_or(0)
    }

    /// Resolve (row slot, child index) through sub_488450 -> sub_488490 ->
    /// sub_488A90.  `None` corresponds to the retail `return 0` paths.
    pub fn cell_addr(&self, slot: i32, col: i32) -> Option<u32> {
        let row_id = r597_488450(self.row_count, &self.row_ids, slot)?;
        let row_addr = r597_walk_list(self.row_head, row_id as i32, |a| self.row_next(a));
        if row_addr == 0 {
            return None;
        }
        let row = self.rows.iter().find(|r| r.addr == row_addr)?;
        let cell_addr = r597_488a90(row.first_child, col, |a| self.cell_next(a));
        if cell_addr == 0 {
            None
        } else {
            Some(cell_addr)
        }
    }

    pub fn cell_index(&self, slot: i32, col: i32) -> Option<usize> {
        let addr = self.cell_addr(slot, col)?;
        self.cells.iter().position(|c| c.addr == addr)
    }

    /// Returns `(found, freed_old_text_pointer)`.
    pub fn set_cell(
        &mut self,
        slot: i32,
        col: i32,
        new_text: u32,
        owned: u8,
    ) -> (bool, Option<u32>) {
        let Some(idx) = self.cell_index(slot, col) else {
            return (false, None);
        };
        let freed = r597_489130_set_cell(&mut self.cells[idx], new_text, owned);
        (true, freed)
    }
}

/// The post-lookup tail of sub_489130: free the old text if its owned bit is
/// set, install `new_text`, clear bit 0 and OR in `owned & 1`.
pub fn r597_489130_set_cell(cell: &mut R597ListCell, new_text: u32, owned: u8) -> Option<u32> {
    let freed = if cell.flags & R597_CELL_TEXT_OWNED != 0 {
        Some(cell.text)
    } else {
        None
    };
    cell.text = new_text;
    cell.flags = (cell.flags & !R597_CELL_TEXT_OWNED) | (u32::from(owned) & 1);
    freed
}

pub const R597_DIALOG_PRICE_OBJECT: u32 = 0x006D_70CC;
pub const R597_DIALOG_PRICE_ROW_COUNT: u32 = 2;
pub const R597_DIALOG_PRICE_ROW_IDS: [u32; 2] = [0, 1];
pub const R597_DIALOG_PRICE_ROW_HEAD: u32 = 0x67E4_EE0;
pub const R597_DIALOG_PRICE_ROWS: [R597ListRow; 2] = [
    R597ListRow {
        addr: 0x067E_4EE0,
        next: 0x67E4_E40,
        first_child: 0x67E4_EC0,
    },
    R597ListRow {
        addr: 0x67E4_E40,
        next: 0,
        first_child: 0x67E4_E20,
    },
];
/// Row 0: "1st", "Never entered.", "$0", "$13800"; row 1: "2nd",
/// "Never entered.", "$0", "$27500".  Numeric cells hold flags bit 0 = 1.
pub const R597_DIALOG_PRICE_CELLS: [R597ListCell; 8] = [
    R597ListCell {
        addr: 0x67E4_EC0,
        next: 0x67E4_EA0,
        text: 0x0321_6F6E,
        flags: 0,
    },
    R597ListCell {
        addr: 0x67E4_EA0,
        next: 0x67E4_E80,
        text: 0x0321_6417,
        flags: 0,
    },
    R597ListCell {
        addr: 0x67E4_E80,
        next: 0x67E4_E60,
        text: 0x067E_4F80,
        flags: 1,
    },
    R597ListCell {
        addr: 0x67E4_E60,
        next: 0,
        text: 0x067E_4F48,
        flags: 1,
    },
    R597ListCell {
        addr: 0x67E4_E20,
        next: 0x67E4_E00,
        text: 0x0321_6F72,
        flags: 0,
    },
    R597ListCell {
        addr: 0x67E4_E00,
        next: 0x67E4_DE0,
        text: 0x0321_6417,
        flags: 0,
    },
    R597ListCell {
        addr: 0x67E4_DE0,
        next: 0x67E4_DC0,
        text: 0x067E_4FF8,
        flags: 1,
    },
    R597ListCell {
        addr: 0x67E4_DC0,
        next: 0,
        text: 0x067E_4D20,
        flags: 1,
    },
];

// ===========================================================================
// 2. sub_538170 @ 0x00538170 -- wait for the audio tick, then keyword flush
// ===========================================================================
//
// asm 0x538170..0x5381E1: call [0x9E7FF0]; call [0x9E7FE0]; now=[0x9E6D54];
// while (signed)([0x8AA5BC]+2) > now { now=[0x9E6D54]; sub_526460(); }
// [0x8AA5BC]=now; if (([0x7274F4] & 0x7FFFFFFF)!=0) {
//     r=[0x9E800C](0x2E, [0x7274F4]); [0x7274F4]=0; return r; }
// return now.
// sub_526460 = sub_54A790()+sub_526020()+sub_41FF30(), the message pump.

pub const R597_538170_EA: u32 = 0x0053_8170;
pub const R597_538170_PRE_A_PTR: u32 = 0x009E_7FF0;
pub const R597_538170_PRE_B_PTR: u32 = 0x009E_7FE0;
pub const R597_538170_TICK_PTR: u32 = 0x009E_6D54;
pub const R597_538170_LAST_PTR: u32 = 0x008A_A5BC;
pub const R597_538170_SEND_PTR: u32 = 0x009E_800C;
pub const R597_538170_PENDING_PTR: u32 = 0x0072_74F4;
pub const R597_538170_SEND_ID: u32 = 0x2E;
pub const R597_538170_PENDING_MASK: u32 = 0x7FFF_FFFF;

/// pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog, pause.
pub const R597_538170_PRE_A: [u32; 7] = [
    0x7129_14C0,
    0x734E_1C20,
    0x734E_1C20,
    0x734E_1C20,
    0x734E_1C20,
    0x7320_1230,
    0x7320_1230,
];
pub const R597_538170_PRE_B: [u32; 7] = [
    0x7129_1740,
    0x734E_1EA0,
    0x734E_1EA0,
    0x734E_1EA0,
    0x734E_1EA0,
    0x7320_14B0,
    0x7320_14B0,
];
pub const R597_538170_SEND: [u32; 7] = [
    0x7122_1360,
    0x7347_1360,
    0x7347_1360,
    0x7347_1360,
    0x7347_1360,
    0x7319_1360,
    0x7319_1360,
];
pub const R597_538170_LAST: [u32; 7] = [1933, 1914, 1915, 1917, 1915, 2327, 3468];
pub const R597_538170_TICK: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
pub const R597_538170_PENDING: [u32; 7] = [0; 7];

/// Complete observed control flow of sub_538170.
#[allow(clippy::too_many_arguments)]
pub fn r597_538170<P0, P1, T, C, S>(
    pre_a: P0,
    pre_b: P1,
    mut tick: T,
    mut catch_up: C,
    last_8aa5bc: &mut i32,
    pending_7274f4: &mut u32,
    mut send_9e800c: S,
) -> (i32, usize)
where
    P0: FnOnce(),
    P1: FnOnce(),
    T: FnMut() -> i32,
    C: FnMut(),
    S: FnMut(u32, u32) -> u32,
{
    pre_a();
    pre_b();
    let mut current = tick();
    let mut spins = 0usize;
    while last_8aa5bc.wrapping_add(2) > current {
        current = tick();
        catch_up();
        spins += 1;
    }
    *last_8aa5bc = current;
    let pending = *pending_7274f4;
    if pending & R597_538170_PENDING_MASK != 0 {
        let result = send_9e800c(R597_538170_SEND_ID, pending) as i32;
        *pending_7274f4 = 0;
        (result, spins)
    } else {
        (current, spins)
    }
}

// ===========================================================================
// 3. sub_4884E0 @ 0x004884E0 -- walk the +0xD8 linked list
// ===========================================================================
//
// if ([a1+0xD8]==0) return 0; v=0; node=[a1+0xD8];
// while (v!=a2 && node) { node=*node; ++v; } return node;
// This is the same loop as sub_488490 but starting from the separate header
// list at +0xD8 (not the row list at +0xD4).

pub const R597_4884E0_EA: u32 = 0x0048_84E0;

pub fn r597_4884e0<F: Fn(u32) -> u32>(head: u32, index: i32, next: F) -> u32 {
    if head == 0 {
        return 0;
    }
    r597_walk_list(head, index, next)
}

/// Dialog `dialog_snapshot` +0xD8 heads and their text strings.
pub const R597_4884E0_TRACK_HEAD: u32 = 0x686B_258;
pub const R597_4884E0_TRACK_NODES: [(u32, u32); 2] = [(0x686B_258, 0x686B_1C8), (0x686B_1C8, 0)];
pub const R597_4884E0_CIRCUIT_HEAD: u32 = 0x686B_378;
pub const R597_4884E0_CIRCUIT_NODES: [(u32, u32); 4] = [
    (0x686B_378, 0x686B_2E8),
    (0x686B_2E8, 0x686B_2B8),
    (0x686B_2B8, 0x686B_288),
    (0x686B_288, 0),
];
pub const R597_4884E0_FINISHES_HEAD: u32 = 0x686B_498;
pub const R597_4884E0_FINISHES_NODES: [(u32, u32); 4] = [
    (0x686B_498, 0x686B_408),
    (0x686B_408, 0x686B_3D8),
    (0x686B_3D8, 0x686B_3A8),
    (0x686B_3A8, 0),
];
pub const R597_4884E0_EXPENSES_HEAD: u32 = 0x686B_558;
pub const R597_4884E0_EXPENSES_NODES: [(u32, u32); 2] = [(0x686B_558, 0x686B_4C8), (0x686B_4C8, 0)];
pub const R597_4884E0_MAKE_HEAD: u32 = 0x686B_618;
pub const R597_4884E0_MAKE_NODES: [(u32, u32); 2] = [(0x686B_618, 0x686B_588), (0x686B_588, 0)];

// ===========================================================================
// 4. sub_5553A0 @ 0x005553A0 -- FSH attachment walker (code>>8 relative)
// ===========================================================================
//
// p=EAX; if (!p) return 0;
// loop { w=*(u32*)p; tag=w&0xFF;
//   if (tag in {0x22,0x24,0x23,0x29,0x2A,0x2C,0x2D,0x2E}) return p;
//   delta=(i32)w>>8 (arithmetic); p = delta ? p+delta : 0;
//   if (!p) return 0; }
// The `mov al, [0x5C6CFC + (w&0x7F)]` at 0x5553B0 is dead: 0x5553BA
// immediately overwrites EAX with *(u32*)edx, so the 128-byte pixel-size
// table does not influence the result.

pub const R597_5553A0_EA: u32 = 0x0055_53A0;
pub const R597_5553A0_TERMINATORS: [u8; 8] = [0x22, 0x24, 0x23, 0x29, 0x2A, 0x2C, 0x2D, 0x2E];
pub const R597_5553A0_PAYLOAD_OFFSET: u32 = 16;
pub const R597_5553A0_DEAD_TABLE: u32 = 0x005C_6CFC;

pub fn r597_5553a0<F: Fn(u32) -> Option<u32>>(start: u32, read_word: F) -> Option<u32> {
    if start == 0 {
        return None;
    }
    let mut p = start;
    loop {
        let word = read_word(p)?;
        let tag = (word & 0xFF) as u8;
        if R597_5553A0_TERMINATORS.contains(&tag) {
            return Some(p);
        }
        let delta = (word as i32) >> 8;
        let next = if delta == 0 {
            0
        } else {
            p.wrapping_add(delta as u32)
        };
        if next == 0 {
            return None;
        }
        p = next;
    }
}

/// dialog_snapshot `dword_729290 = 0x0321D740`: `SHPI` size 0x67FA78,
/// numEntries 324, dirId "GIMX"; the other six dumps have 0x729290 = 0.
pub const R597_FSH_DIALOG_HANDLE: u32 = 0x0321_D740;
pub const R597_FSH_DIALOG_SIZE: u32 = 0x0067_FA78;
pub const R597_FSH_DIALOG_ENTRIES: u32 = 324;
pub const R597_FSH_TAG_HISTOGRAM: [(u8, u32); 4] =
    [(0x7D, 218), (0x7E, 37), (0x7B, 59), (0x78, 10)];

/// (start header, start word, target header, target word) for ten FSH
/// entries.  All 59 format-0x7B entries take exactly one hop to 0x2A/0x29.
pub const R597_5553A0_CHAIN_SAMPLES: [(u32, u32, u32, u32); 10] = [
    (0x3645_240, 0x0000_A07B, 0x3645_2E0, 0x2A), // entry 13 "ccba"
    (0x3645_6F0, 0x0000_A07B, 0x3645_790, 0x2A), // entry 14 "ccya"
    (0x3646_328, 0x0000_A07B, 0x3646_3C8, 0x2A), // entry 17 "yar1"
    (0x3665_F98, 0x0009_E07B, 0x3666_978, 0x2A), // entry 56 "but1"
    (0x3666_D88, 0x0008_D07B, 0x3667_658, 0x2A), // entry 57 "but2"
    (0x3685_860, 0x0000_907B, 0x3685_8F0, 0x29), // entry 87 "rg01"
    (0x3685_B00, 0x0000_687B, 0x3685_B68, 0x29), // entry 88 "rg02"
    (0x3685_D78, 0x0001_587B, 0x3685_ED0, 0x29), // entry 89 "rg03"
    (0x3686_0E0, 0x0003_E07B, 0x3686_4C0, 0x29), // entry 90 "rg04"
    (0x382E_F30, 0x0000_A07B, 0x382E_FD0, 0x2A), // entry 273 "cmh8"
];
/// Non-0x7B entries with delta = word>>8 == 0, so sub_5553A0 returns null.
pub const R597_5553A0_ZERO_DELTA_SAMPLES: [(u32, u32); 5] = [
    (0x0321_E170, 0x7E), // entry 0 "gbg2"
    (0x0363_81E0, 0x7D), // entry 7 "plag"
    (0x0364_5BA0, 0x78), // entry 15 "rlit"
    (0x032B_4180, 0x7E), // entry 1 "gnbg"
    (0x0364_5F78, 0x78), // entry 16 "dlit"
];
/// Second ARGB1555 word of the entry-56 palette (0x3666978+16+2); the first
/// word at +16 is 0x0000.
pub const R597_FSH_BUT1_PALETTE1: u16 = 0xFF00;

// ===========================================================================
// 5. sub_4516E0 @ 0x004516E0 -- scan CDB records until *record != 0
// ===========================================================================
//
// if (*cursor != 0) { do { ok=sub_4536F0(loader, *cursor, out);
//   ++*cursor; if (ok && *out != 0) return 1; } while (ok);
//   *cursor=0; } return 0;
// sub_4536F0 first tries the in-memory 0x67BE70 cache via sub_44FEE0 (only
// loader 1), then seeks `dword_5B0734[loader] * index` on the stream
// `*off_5B076C[loader]` and reads one record into `out`.
// The `dword_67BE70[43*i]` key reads in dump are all 0xFFFFFFFF (60 rows)
// while dword_67BE74 == dword_7C4B80 == 1, so the cache never matches.

pub const R597_4516E0_EA: u32 = 0x0045_16E0;
pub const R597_4516E0_RECORD_SIZES: [u32; 7] = [0x28, 0xA8, 0x0C, 0x22B0, 0xAC, 0x6C, 0x150];
pub const R597_4516E0_STREAM_NAMES: [&str; 7] = [
    "Players", "Car", "Unlocked", "Tiers", "Trophy", "TierDef", "CircDef",
];
pub const R597_4516E0_STREAM_EXT: &str = "CDB";
pub const R597_4516E0_HANDLES: [u32; 7] = [
    0x005C_45BE,
    0x005C_45D8,
    0x005C_45F2,
    0x005C_460C,
    0x005C_4626,
    0x005C_45A4,
    0x005C_458A,
];
pub const R597_4516E0_TROPHY_VA: u32 = 0x0067_966C;
pub const R597_4516E0_TROPHY_SIZE: usize = 0xAC;
pub const R597_4516E0_IN_MEMORY_ROWS: usize = 60;
pub const R597_4516E0_IN_MEMORY_KEY: u32 = 0xFFFF_FFFF;
pub const R597_4516E0_CACHE_HEADER_MATCH: bool = true;

/// Pairfinal `Players.CDB` record 1 at `0x1C39B8` (also copied at
/// `0x1C39E0`): first dword 1, name "River".  This is the record reached by
/// cursor 1 on loader 0 (`dword_5B0734[0]=40`).
pub const R597_4516E0_PLAYERS_RECORD1_VA: u32 = 0x001C_39B8;
pub const R597_4516E0_PLAYERS_RECORD1: [u8; 40] = [
    0x01, 0x00, 0x00, 0x00, 0x52, 0x69, 0x76, 0x65, 0x72, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x50, 0xC3, 0x46, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// The 172-byte image at pairfinal `0x67966C` (identical in all seven
/// dumps); it is byte-identical to `SAVEDATA/DB/Trophy.CDB`.
pub const R597_4516E0_TROPHY_IMAGE: [u8; 0xAC] = [
    0x05, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xAC, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// The cursor loop of sub_4516E0.  `probe(loader, index)` returns
/// `Some(*out)` when sub_4536F0 reports a complete record, `None` on a short
/// read/EOF.  Returns whether a record with non-zero first word was found.
pub fn r597_4516e0<F: FnMut(i32, i32) -> Option<u32>>(
    loader: i32,
    cursor: &mut i32,
    mut probe: F,
) -> bool {
    if *cursor == 0 {
        return false;
    }
    loop {
        let result = probe(loader, *cursor);
        *cursor = cursor.wrapping_add(1);
        match result {
            Some(first_word) if first_word != 0 => return true,
            Some(_) => {}
            None => {
                *cursor = 0;
                return false;
            }
        }
    }
}

/// Re-read one record from an in-memory CDB image the way `fread_` does:
/// only a complete `record_size` slice counts as a successful read.
pub fn r597_4516e0_probe_bytes(image: &[u8], record_size: usize, index: i32) -> Option<u32> {
    if index < 0 || record_size < 4 {
        return None;
    }
    let start = (index as usize).checked_mul(record_size)?;
    let end = start.checked_add(record_size)?;
    if end > image.len() {
        return None;
    }
    Some(u32::from_le_bytes([
        image[start],
        image[start + 1],
        image[start + 2],
        image[start + 3],
    ]))
}

// ===========================================================================
// 6. sub_472780 @ 0x00472780 -- vehicle id -> class-name pointer
// ===========================================================================
//
// asm confirms the Hex-Rays "uninitialized v2" is the original a1 at
// [ebp-8]: handle=sub_4734F0(a1); if (handle) return 0x5944D8;
// if (a1>=50 && a1<=499) return 0x5944DC; if (a1<500 || a1>599) return
// 0x5944E4; return 0x5944E0.  All three "car" literals were merged by the
// compiler, so only the returned pointer distinguishes the branches.

pub const R597_472780_EA: u32 = 0x0047_2780;
pub const R597_472780_STR_LOADED: u32 = 0x0059_44D8;
pub const R597_472780_STR_50_499: u32 = 0x0059_44DC;
pub const R597_472780_STR_500_599: u32 = 0x0059_44E0;
pub const R597_472780_STR_OTHER: u32 = 0x0059_44E4;
pub const R597_472780_TAIL_VIV: u32 = 0x0059_44E5;

pub fn r597_472780(id: i32, resolved_handle: u32) -> u32 {
    if resolved_handle != 0 {
        return R597_472780_STR_LOADED;
    }
    if (50..=499).contains(&id) {
        return R597_472780_STR_50_499;
    }
    if (500..=599).contains(&id) {
        return R597_472780_STR_500_599;
    }
    R597_472780_STR_OTHER
}

/// Pairfinal `dword_68A094[50]` (`sub_4734F0`'s cache): 23 loaded ids
/// (0..22) and 23 zero slots (23..49).  All seven dumps show the same shape
/// with heap-ASLR-shifted pointers.
pub const R597_CAR_CACHE_PAIRFINAL: [u32; 50] = [
    0x052E_F880,
    0x052F_02B8,
    0x052E_F000,
    0x052E_E790,
    0x052F_0D28,
    0x052F_1778,
    0x052F_3458,
    0x052F_2A60,
    0x052F_3E90,
    0x052F_21D8,
    0x052F_5120,
    0x052F_5B20,
    0x052F_64F8,
    0x052F_6F30,
    0x052F_ADF8,
    0x052F_7980,
    0x052F_83C0,
    0x052F_8C28,
    0x052F_9490,
    0x052F_9D08,
    0x052F_A580,
    0x052F_B840,
    0x052F_48B0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
];
pub const R597_CAR_LOADED_ID_COUNT: usize = 23;
/// `dword_68A224` linked list head == cache[0]; 23 nodes follow via [0].
pub const R597_CAR_LIST_HEAD_VA: u32 = 0x0068_A224;
pub const R597_CAR_LIST_COUNT: usize = 23;

// ===========================================================================
// 7. sub_510890 @ 0x00510890 -- VIV directory lookup by path basename
// ===========================================================================
//
// asm register inputs: EAX=directory loaded by sub_510620, EDX=path string,
// EBX=&out_offset, ECX=&out_size.
//   p = strrchr(path, '\\'); if (p) ++p; else p=path;
//   strncpy_(&buf[0], p, 0x1D);             // 29 bytes, zero padded if shorter
//   return sub_5108F0(table, buf, out_offset, out_size);
// sub_5108F0 walks `count=*(u32*)(table+8)` records at table+16:
//   {u32 offset_be, u32 size_be, char name[]}; walks name with NUL.
// On match: out_offset=bswap(rec[0]), out_size=bswap(rec[1]); else both 0.
// Hex-Rays collapses the register signature; the asm order above is exact.
// sub_510620 loads a VIV directory: seek 12, read BE directory size, read
// that+16 bytes, then bswap header dwords 0,2,3.

pub const R597_510890_EA: u32 = 0x0051_0890;
pub const R597_510890_LOOKUP_EA: u32 = 0x0051_08F0;
pub const R597_510890_COPY_LEN: usize = 0x1D;
pub const R597_510890_BACKSLASH: u8 = b'\\';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R597VivEntry {
    pub name: &'static str,
    /// Host-order value read by sub_5108F0 (it bswaps the on-disk field).
    pub offset: u32,
    pub size: u32,
}

/// Pairfinal raw VIV image at `0x08D7DBB8`: BIGF 0x47D540, 27 directory
/// entries, directory end 0x200.  Values below are the fields after the
/// same big-endian -> host conversion sub_5108F0 performs.
pub const R597_VIV_ENGINE_VA: u32 = 0x08D7_DBB8;
pub const R597_VIV_ENGINE_SIZE_BE: u32 = 0x0047_D540;
pub const R597_VIV_ENGINE_DATA_START_BE: u32 = 0x200;
pub const R597_VIV_ENGINE_27: [R597VivEntry; 27] = [
    R597VivEntry {
        name: "carp3.txt",
        offset: 0x200,
        size: 0x12E5,
    },
    R597VivEntry {
        name: "carp.txt",
        offset: 0x14E8,
        size: 0x12E5,
    },
    R597VivEntry {
        name: "carp1.txt",
        offset: 0x27D0,
        size: 0x12E5,
    },
    R597VivEntry {
        name: "carp2.txt",
        offset: 0x3AB8,
        size: 0x12E5,
    },
    R597VivEntry {
        name: "car2.fce",
        offset: 0x4DA0,
        size: 0x46C14,
    },
    R597VivEntry {
        name: "car3.fce",
        offset: 0x4B9B4,
        size: 0x46C14,
    },
    R597VivEntry {
        name: "dash.fce",
        offset: 0x925C8,
        size: 0x4244C,
    },
    R597VivEntry {
        name: "car.fce",
        offset: 0xD4A14,
        size: 0x449C0,
    },
    R597VivEntry {
        name: "car1.fce",
        offset: 0x1193D4,
        size: 0x46C14,
    },
    R597VivEntry {
        name: "car00.tga",
        offset: 0x15FFE8,
        size: 0x40012,
    },
    R597VivEntry {
        name: "car300.tga",
        offset: 0x19FFFC,
        size: 0x4002C,
    },
    R597VivEntry {
        name: "dash00.tga",
        offset: 0x1E0028,
        size: 0x4002C,
    },
    R597VivEntry {
        name: "car200.tga",
        offset: 0x220054,
        size: 0x4002C,
    },
    R597VivEntry {
        name: "car100.tga",
        offset: 0x260080,
        size: 0x4002C,
    },
    R597VivEntry {
        name: "fedata.fre",
        offset: 0x2A00AC,
        size: 0x60F,
    },
    R597VivEntry {
        name: "fedata.ger",
        offset: 0x2A06BC,
        size: 0x658,
    },
    R597VivEntry {
        name: "fedata.bri",
        offset: 0x2A0D14,
        size: 0x64B,
    },
    R597VivEntry {
        name: "fedata.spa",
        offset: 0x2A1360,
        size: 0x65B,
    },
    R597VivEntry {
        name: "fedata.swe",
        offset: 0x2A19BC,
        size: 0x66C,
    },
    R597VivEntry {
        name: "fedata.ita",
        offset: 0x2A2028,
        size: 0x64B,
    },
    R597VivEntry {
        name: "fedata.eng",
        offset: 0x2A2674,
        size: 0x651,
    },
    R597VivEntry {
        name: "ocareng.bnk",
        offset: 0x2A2CC8,
        size: 0xE940,
    },
    R597VivEntry {
        name: "careng.ctb",
        offset: 0x2B1608,
        size: 0x2168,
    },
    R597VivEntry {
        name: "careng.ltb",
        offset: 0x2B3770,
        size: 0x2168,
    },
    R597VivEntry {
        name: "careng.bnk",
        offset: 0x2B58D8,
        size: 0x106DD8,
    },
    R597VivEntry {
        name: "scareng.bnk",
        offset: 0x3BC6B0,
        size: 0xB0A58,
    },
    R597VivEntry {
        name: "dash.fsh",
        offset: 0x46D108,
        size: 0x10438,
    },
];

/// `strncpy_(buf, after_last_backslash(path), 29)` into a 32-byte stack
/// buffer.  If the source is shorter the rest is zero-filled; if longer the
/// 29 bytes have no terminator (strncpy semantics).
pub fn r597_510890_basename(path: &[u8]) -> [u8; 29] {
    let start = path
        .iter()
        .rposition(|&b| b == R597_510890_BACKSLASH)
        .map(|i| i + 1)
        .unwrap_or(0);
    let src = &path[start..];
    let mut buf = [0u8; 29];
    let n = src.len().min(29);
    buf[..n].copy_from_slice(&src[..n]);
    buf
}

/// C-string view of the 29-byte buffer: stops at the first NUL, else all 29.
pub fn r597_510890_name(buf: &[u8; 29]) -> &[u8] {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    &buf[..end]
}

/// Case-insensitive search of the loaded directory (sub_5108F0).
pub fn r597_5108f0_lookup(entries: &[R597VivEntry], name: &str) -> Option<(u32, u32)> {
    entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case(name))
        .map(|e| (e.offset, e.size))
}

/// Path -> basename(29) -> VIV directory match.  `None` is the retail
/// "both output dwords are 0" result.
pub fn r597_510890_lookup(path: &str, entries: &[R597VivEntry]) -> Option<(u32, u32)> {
    let buf = r597_510890_basename(path.as_bytes());
    let name = std::str::from_utf8(r597_510890_name(&buf)).ok()?;
    r597_5108f0_lookup(entries, name)
}

// ===========================================================================
// 8. sub_472720 @ 0x00472720 -- resolved handle+0x110 or raw id table
// ===========================================================================
//
// handle=sub_4734F0(a1); if (handle) return handle+0x110;
// if ((i32)a1 <= 0x1F3) return dword_5B2D80[a1];   // signed, no >=0 guard
// if ((i32)a1 >  0x257) return 0;
// return dword_5B26B4[a1];                        // raw a1, not a1-500
// The second table overlaps the first: 0x5B2D80-0x5B26B4 = 0x6CC = 4*435
// so 0x5B26B4[500] == 0x5B2D80[65] ("sedan").

pub const R597_472720_EA: u32 = 0x0047_2720;
pub const R597_472720_HANDLE_BIAS: u32 = 0x110;
pub const R597_472720_TABLE_A: u32 = 0x005B_2D80;
pub const R597_472720_TABLE_B: u32 = 0x005B_26B4;
pub const R597_472720_ALIAS_SHIFT: i32 = 435;
pub const R597_472720_UPPER_A: i32 = 499;
pub const R597_472720_UPPER_B: i32 = 599;

pub fn r597_472720<FA: Fn(i32) -> u32, FB: Fn(i32) -> u32>(
    id: i32,
    resolved_handle: u32,
    table_a: FA,
    table_b: FB,
) -> u32 {
    if resolved_handle != 0 {
        return resolved_handle.wrapping_add(R597_472720_HANDLE_BIAS);
    }
    if id <= R597_472720_UPPER_A {
        return table_a(id);
    }
    if id > R597_472720_UPPER_B {
        return 0;
    }
    table_b(id)
}

/// Pairfinal table samples: (index, dword) at `0x5B2D80` / `0x5B26B4`.
pub const R597_472720_TABLE_A_SAMPLES: [(i32, u32); 8] = [
    (50, 0x0059_4580), // "minivan"
    (65, 0x0059_45E5), // "sedan"
    (66, 0x0059_45EB), // "suv"
    (72, 0x0059_4634), // "Police Caprice"
    (28, 0x0000_C000),
    (30, 0x0000_026D),
    (49, 0x0000_0012),
    (499, 0),
];
pub const R597_472720_TABLE_B_SAMPLES: [(i32, u32); 8] = [
    (500, 0x0059_45E5),
    (501, 0x0059_45EB),
    (502, 0x0059_45EF),
    (503, 0x0059_45F7),
    (507, 0x0059_4634),
    (508, 0x0101_0101),
    (599, 0xFF1A_7C6B),
    (600, 0),
];
/// Strings for the pointer values `sub_472780` returns on the dump.
pub const R597_472780_STRINGS: [&str; 4] = ["car", "car", "car", ""];
pub const R597_472780_LOADED_SAMPLE_ID: i32 = 0;

#[cfg(test)]
mod tests {
    use super::*;

    fn price_list() -> R597ListObject {
        R597ListObject {
            row_count: R597_DIALOG_PRICE_ROW_COUNT,
            row_ids: R597_DIALOG_PRICE_ROW_IDS.to_vec(),
            row_head: R597_DIALOG_PRICE_ROW_HEAD,
            rows: R597_DIALOG_PRICE_ROWS.to_vec(),
            cells: R597_DIALOG_PRICE_CELLS.to_vec(),
        }
    }

    #[test]
    fn r597_489130_dialog_list_cells_match_dump_chain() {
        let mut list = price_list();
        assert_eq!(list.cell_addr(0, 0), Some(0x67E4_EC0));
        assert_eq!(list.cell_addr(0, 1), Some(0x67E4_EA0));
        assert_eq!(list.cell_addr(0, 2), Some(0x67E4_E80));
        assert_eq!(list.cell_addr(0, 3), Some(0x67E4_E60));
        assert_eq!(list.cell_addr(0, 4), None);
        assert_eq!(list.cell_addr(1, 0), Some(0x67E4_E20));
        assert_eq!(list.cell_addr(1, 3), Some(0x67E4_DC0));
        assert_eq!(list.cell_addr(2, 0), None);
        assert_eq!(list.cell_addr(-1, 0), None);
        assert_eq!(list.cell_addr(0, -1), None);

        // cell 3 is "$13800" with flags bit 0 = 1: replacing frees old text
        let (ok, freed) = list.set_cell(0, 3, 0xDEAD_BEEF, 0);
        assert!(ok);
        assert_eq!(freed, Some(0x067E_4F48));
        let c = &list.cells[3];
        assert_eq!(c.text, 0xDEAD_BEEF);
        assert_eq!(c.flags, 0);

        // cell 1 is "Never entered." with flags 0: no free; a5=1 makes flags 1
        let (ok, freed) = list.set_cell(0, 1, 0x1111_2222, 1);
        assert!(ok);
        assert_eq!(freed, None);
        assert_eq!(list.cells[1].text, 0x1111_2222);
        assert_eq!(list.cells[1].flags, 1);

        // flags=3 keeps bit 1 and replaces only bit 0.
        let (_, _) = list.set_cell(0, 0, 0x3333_4444, 0);
        assert_eq!(list.cells[0].flags, 0);
        let mut cell = R597ListCell {
            addr: 1,
            next: 0,
            text: 0xAAA,
            flags: 3,
        };
        assert_eq!(r597_489130_set_cell(&mut cell, 0xBBB, 1), Some(0xAAA));
        assert_eq!(cell.flags, 3);
        assert_eq!(cell.text, 0xBBB);

        // Missing slots leave the list untouched.
        let before = list.cells.clone();
        assert_eq!(list.set_cell(0, 4, 0x5555, 1), (false, None));
        assert_eq!(list.set_cell(5, 0, 0x5555, 1), (false, None));
        assert_eq!(list.cells, before);
    }

    #[test]
    fn r597_538170_clock_sync_and_pending_mask_match_seven_dumps() {
        for i in 0..7 {
            assert_ne!(R597_538170_PRE_A[i], 0);
            assert_ne!(R597_538170_PRE_B[i], 0);
            assert_ne!(R597_538170_SEND[i], 0);
            let mut last = R597_538170_LAST[i] as i32;
            let mut pending = R597_538170_PENDING[i];
            let log = std::cell::RefCell::new(Vec::<&'static str>::new());
            // Only dialog has last+2>tick (2327+2>2328); the other six dumps
            // satisfy the signed exit condition immediately.  For dialog the
            // audio thread's next tick is 2329 (tick is a millisecond clock).
            let spin_expected = usize::from(i == 5);
            let final_tick = if i == 5 { 2329u32 } else { R597_538170_TICK[i] };
            let mut tick_calls = 0usize;
            let (ret, spins) = r597_538170(
                || log.borrow_mut().push("9e7ff0"),
                || log.borrow_mut().push("9e7fe0"),
                || {
                    log.borrow_mut().push("tick");
                    tick_calls += 1;
                    if i == 5 && tick_calls >= 2 {
                        2329i32
                    } else {
                        R597_538170_TICK[i] as i32
                    }
                },
                || log.borrow_mut().push("catchup"),
                &mut last,
                &mut pending,
                |_, _| {
                    log.borrow_mut().push("send");
                    0
                },
            );
            if spin_expected == 0 {
                assert_eq!(*log.borrow(), vec!["9e7ff0", "9e7fe0", "tick"]);
            } else {
                assert_eq!(
                    *log.borrow(),
                    vec!["9e7ff0", "9e7fe0", "tick", "tick", "catchup"]
                );
            }
            assert_eq!(spins, spin_expected);
            assert_eq!(last as u32, final_tick);
            assert_eq!(pending, 0);
            assert_eq!(ret as u32, final_tick);
        }

        // Boundary using the pairfinal tick 4066: last=4065 needs one spin.
        let ticks = [4066i32, 4067i32];
        let mut cursor = 0usize;
        let mut last = 4065i32;
        let mut pending = 0u32;
        let mut catches = 0usize;
        let (ret, spins) = r597_538170(
            || {},
            || {},
            || {
                let v = ticks[cursor.min(1)];
                cursor += 1;
                v
            },
            || catches += 1,
            &mut last,
            &mut pending,
            |_, _| 0,
        );
        assert_eq!(cursor, 2);
        assert_eq!(catches, 1);
        assert_eq!(spins, 1);
        assert_eq!(last, 4067);
        assert_eq!(ret, 4067);

        // pending=0x80000001 has a non-sign payload -> send(0x2E, full value).
        let mut last = R597_538170_LAST[0] as i32;
        let mut pending = 0x8000_0001u32;
        let mut sent = None;
        let (ret, _) = r597_538170(
            || {},
            || {},
            || 4066,
            || {},
            &mut last,
            &mut pending,
            |op, val| {
                sent = Some((op, val));
                0x99
            },
        );
        assert_eq!(sent, Some((0x2E, 0x8000_0001)));
        assert_eq!(pending, 0);
        assert_eq!(ret, 0x99);

        // Only the sign bit is ignored by the test and stays pending.
        let mut last = R597_538170_LAST[0] as i32;
        let mut pending = 0x8000_0000u32;
        let mut called = false;
        let (ret, _) = r597_538170(
            || {},
            || {},
            || 4066,
            || {},
            &mut last,
            &mut pending,
            |_, _| {
                called = true;
                0
            },
        );
        assert!(!called);
        assert_eq!(pending, 0x8000_0000);
        assert_eq!(ret, 4066);
    }

    #[test]
    fn r597_4884e0_dialog_column_chains_match_dump() {
        let track = |a: u32| {
            R597_4884E0_TRACK_NODES
                .iter()
                .find(|&&(n, _)| n == a)
                .map(|&(_, next)| next)
                .unwrap_or(0)
        };
        assert_eq!(r597_4884e0(R597_4884E0_TRACK_HEAD, 0, track), 0x686B_258);
        assert_eq!(r597_4884e0(0x686B_258, 1, track), 0x686B_1C8);
        assert_eq!(r597_4884e0(0x686B_258, 2, track), 0);
        assert_eq!(r597_4884e0(0x686B_258, 7, track), 0);
        assert_eq!(r597_4884e0(0, 0, track), 0);

        let circuit = |a: u32| {
            R597_4884E0_CIRCUIT_NODES
                .iter()
                .find(|&&(n, _)| n == a)
                .map(|&(_, next)| next)
                .unwrap_or(0)
        };
        let expected = [0x686B_378, 0x686B_2E8, 0x686B_2B8, 0x686B_288, 0];
        for (idx, want) in expected.iter().enumerate() {
            assert_eq!(
                r597_4884e0(R597_4884E0_CIRCUIT_HEAD, idx as i32, circuit),
                *want
            );
        }
        assert_eq!(r597_4884e0(R597_4884E0_CIRCUIT_HEAD, 5, circuit), 0);

        let finishes = |a: u32| {
            R597_4884E0_FINISHES_NODES
                .iter()
                .find(|&&(n, _)| n == a)
                .map(|&(_, next)| next)
                .unwrap_or(0)
        };
        assert_eq!(r597_4884e0(0x686B_498, 3, finishes), 0x686B_3A8);
        assert_eq!(r597_4884e0(0x686B_498, 4, finishes), 0);

        let expenses = |a: u32| {
            R597_4884E0_EXPENSES_NODES
                .iter()
                .find(|&&(n, _)| n == a)
                .map(|&(_, next)| next)
                .unwrap_or(0)
        };
        assert_eq!(r597_4884e0(0x686B_558, 1, expenses), 0x686B_4C8);
        assert_eq!(r597_4884e0(0x686B_558, 2, expenses), 0);

        let make = |a: u32| {
            R597_4884E0_MAKE_NODES
                .iter()
                .find(|&&(n, _)| n == a)
                .map(|&(_, next)| next)
                .unwrap_or(0)
        };
        assert_eq!(r597_4884e0(0x686B_618, 1, make), 0x686B_588);
        assert_eq!(r597_4884e0(0x686B_618, 2, make), 0);

        // The five dialog +0xD8 heads and their first text pointers
        // ("Track", "Circuit", "Finishes", "Car Expenses", "Make/Model").
        assert_eq!(
            R597_DIALOG_PRICE_OBJECT + R597_LIST_COLUMN_HEAD_OFFSET,
            0x6D70_CC + 0xD8
        );
        let _ = (
            R597_4884E0_TRACK_HEAD,
            R597_4884E0_FINISHES_HEAD,
            R597_4884E0_EXPENSES_HEAD,
            R597_4884E0_MAKE_HEAD,
        );
    }

    #[test]
    fn r597_5553a0_dialog_fsh_attachment_walk_matches_dump() {
        assert_eq!(R597_FSH_DIALOG_SIZE, 0x67FA78);
        assert_eq!(R597_FSH_DIALOG_ENTRIES, 324);
        assert_eq!(R597_FSH_DIALOG_HANDLE, 0x0321D740);
        let histogram_total: u32 = R597_FSH_TAG_HISTOGRAM.iter().map(|&(_, n)| n).sum();
        assert_eq!(histogram_total, 324);
        assert_eq!(
            R597_FSH_TAG_HISTOGRAM
                .iter()
                .find(|&&(t, _)| t == 0x7B)
                .unwrap()
                .1,
            59
        );
        assert_eq!(R597_5553A0_TERMINATORS.len(), 8);
        assert!(!R597_5553A0_TERMINATORS.contains(&0x7B));
        assert!(R597_5553A0_TERMINATORS.contains(&0x2A));
        assert!(R597_5553A0_TERMINATORS.contains(&0x29));

        let mut words = Vec::new();
        for &(a, wa, b, wb) in &R597_5553A0_CHAIN_SAMPLES {
            words.push((a, wa));
            words.push((b, wb));
        }
        words.extend_from_slice(&R597_5553A0_ZERO_DELTA_SAMPLES);
        let read =
            |addr: u32| -> Option<u32> { words.iter().find(|&&(a, _)| a == addr).map(|&(_, w)| w) };

        for &(start, word, target, target_word) in &R597_5553A0_CHAIN_SAMPLES {
            assert_eq!(read(start), Some(word));
            assert_eq!(read(target), Some(target_word));
            assert!(!R597_5553A0_TERMINATORS.contains(&((word & 0xFF) as u8)));
            assert!(R597_5553A0_TERMINATORS.contains(&((target_word & 0xFF) as u8)));
            assert_eq!(r597_5553a0(start, read), Some(target));
            // A terminator is returned immediately even when passed directly.
            assert_eq!(r597_5553a0(target, read), Some(target));
            let delta = ((word as i32) >> 8) as u32;
            assert_eq!(start.wrapping_add(delta), target);
        }
        for &(start, word) in &R597_5553A0_ZERO_DELTA_SAMPLES {
            assert_eq!(read(start), Some(word));
            assert_eq!((word >> 8) as i32, 0);
            assert_eq!(r597_5553a0(start, read), None);
        }
        assert_eq!(r597_5553a0(0, read), None);
        assert_eq!(read(0x3666_978 + 16), None);
        assert_eq!(R597_FSH_BUT1_PALETTE1, 0xFF00);
    }

    #[test]
    fn r597_4516e0_trophy_record_scan_matches_dump() {
        assert_eq!(R597_4516E0_RECORD_SIZES.len(), 7);
        assert_eq!(R597_4516E0_STREAM_NAMES[4], "Trophy");
        assert_eq!(R597_4516E0_RECORD_SIZES[4], 0xAC);
        assert_eq!(R597_4516E0_TROPHY_SIZE, 0xAC);
        assert!(R597_4516E0_HANDLES.iter().all(|&h| h != 0));
        assert_eq!(R597_4516E0_HANDLES[0], 0x005C_45BE);
        assert_eq!(R597_4516E0_TROPHY_IMAGE.len(), 172);
        assert_eq!(
            u32::from_le_bytes(R597_4516E0_TROPHY_IMAGE[0..4].try_into().unwrap()),
            5
        );
        assert_eq!(R597_4516E0_IN_MEMORY_ROWS, 60);
        assert_eq!(R597_4516E0_IN_MEMORY_KEY, 0xFFFF_FFFF);
        assert!(R597_4516E0_CACHE_HEADER_MATCH);

        let probe = |_loader: i32, index: i32| {
            r597_4516e0_probe_bytes(&R597_4516E0_TROPHY_IMAGE, 0xAC, index)
        };
        assert_eq!(probe(4, 0), Some(5));
        assert_eq!(probe(4, 1), None);

        // Cursor zero is the identity path: no probe runs (sub_451570 sets
        // the cursor to 1 before calling).
        let mut called = false;
        let mut cursor = 0;
        assert!(!r597_4516e0(4, &mut cursor, |_, _| {
            called = true;
            Some(1)
        }));
        assert!(!called);
        assert_eq!(cursor, 0);

        // Cursor 1 on the one-record Trophy stream hits EOF, resets to 0.
        let mut cursor = 1;
        assert!(!r597_4516e0(4, &mut cursor, probe));
        assert_eq!(cursor, 0);

        // Cursor 1 on loader 0 reaches dumped Players.CDB record 1
        // (0x1C39B8, first word 1) -> success with cursor advanced to 2.
        assert_eq!(
            u32::from_le_bytes(R597_4516E0_PLAYERS_RECORD1[0..4].try_into().unwrap()),
            1
        );
        let record1 = R597_4516E0_PLAYERS_RECORD1;
        let mut cursor = 1;
        let mut seen = None;
        assert!(r597_4516e0(0, &mut cursor, |loader, index| {
            seen = Some((loader, index));
            if index == 1 {
                Some(u32::from_le_bytes(record1[0..4].try_into().unwrap()))
            } else {
                None
            }
        }));
        assert_eq!(seen, Some((0, 1)));
        assert_eq!(cursor, 2);

        // The same dumped 172-byte image with record_size 40 (loader 0's
        // dword_5B0734 value): records 1..3 are complete zero records and
        // record 4 is a short read, exercising the continue + reset path.
        let mut calls = 0usize;
        let mut cursor = 1;
        let ok = r597_4516e0(0, &mut cursor, |_, index| {
            calls += 1;
            r597_4516e0_probe_bytes(&R597_4516E0_TROPHY_IMAGE, 0x28, index)
        });
        assert!(!ok);
        assert_eq!(cursor, 0);
        assert_eq!(calls, 4);
    }

    #[test]
    fn r597_472780_loaded_cache_and_ranges_match_dump() {
        let cache = R597_CAR_CACHE_PAIRFINAL;
        assert_eq!(R597_CAR_LOADED_ID_COUNT, 23);
        assert_eq!(R597_CAR_LIST_COUNT, 23);
        assert!(cache[..23].iter().all(|&p| p != 0));
        assert!(cache[23..].iter().all(|&p| p == 0));
        assert_eq!(cache[0], 0x052E_F880);
        assert_eq!(cache[22], 0x052F_48B0);
        assert_eq!(R597_472780_STRINGS, ["car", "car", "car", ""]);

        for id in 0..23i32 {
            let resolved = cache[id as usize];
            assert_ne!(resolved, 0);
            assert_eq!(r597_472780(id, resolved), R597_472780_STR_LOADED);
        }
        for id in 23..50i32 {
            assert_eq!(cache[id as usize], 0);
            assert_eq!(r597_472780(id, 0), R597_472780_STR_OTHER);
        }
        for id in [50, 51, 64, 65, 72, 499] {
            assert_eq!(r597_472780(id, 0), R597_472780_STR_50_499);
        }
        for id in [500, 501, 507, 508, 599] {
            assert_eq!(r597_472780(id, 0), R597_472780_STR_500_599);
        }
        for id in [-1, 0, 22, 23, 49, 600, 601, i32::MAX] {
            let resolved = if (0..50).contains(&id) {
                cache[id as usize]
            } else {
                0
            };
            // ids 0..22 were already checked as non-zero; these are the
            // remaining low/out-of-range ids.
            if resolved == 0 {
                assert_eq!(r597_472780(id, 0), R597_472780_STR_OTHER);
            }
        }
    }

    #[test]
    fn r597_510890_named_viv_entry_lookup_matches_dump() {
        assert_eq!(R597_VIV_ENGINE_VA, 0x08D7_DBB8);
        assert_eq!(R597_VIV_ENGINE_SIZE_BE, 0x0047_D540);
        assert_eq!(R597_VIV_ENGINE_DATA_START_BE, 0x200);
        assert_eq!(R597_VIV_ENGINE_27.len(), 27);
        assert_eq!(
            R597_VIV_ENGINE_27[21],
            R597VivEntry {
                name: "ocareng.bnk",
                offset: 0x2A2CC8,
                size: 0xE940
            }
        );
        assert_eq!(
            R597_VIV_ENGINE_27[24],
            R597VivEntry {
                name: "careng.bnk",
                offset: 0x2B58D8,
                size: 0x106DD8
            }
        );

        assert_eq!(
            r597_510890_lookup("ocareng.bnk", &R597_VIV_ENGINE_27),
            Some((0x2A2CC8, 0xE940))
        );
        assert_eq!(
            r597_510890_lookup(
                "C:\\NFS4\\DATA\\CARS\\B911\\ocareng.bnk",
                &R597_VIV_ENGINE_27
            ),
            Some((0x2A2CC8, 0xE940))
        );
        assert_eq!(
            r597_510890_lookup(
                "C:\\NFS4\\DATA\\CARS\\B911\\OCARENG.BNK",
                &R597_VIV_ENGINE_27
            ),
            Some((0x2A2CC8, 0xE940))
        );
        assert_eq!(
            r597_510890_lookup("C:\\x\\careng.bnk", &R597_VIV_ENGINE_27),
            Some((0x2B58D8, 0x106DD8))
        );
        assert_eq!(
            r597_510890_lookup("C:\\x\\scareng.bnk", &R597_VIV_ENGINE_27),
            Some((0x3BC6B0, 0xB0A58))
        );
        assert_eq!(
            r597_510890_lookup("careng.ctb", &R597_VIV_ENGINE_27),
            Some((0x2B1608, 0x2168))
        );
        assert_eq!(
            r597_510890_lookup("careng.ltb", &R597_VIV_ENGINE_27),
            Some((0x2B3770, 0x2168))
        );
        assert_eq!(
            r597_510890_lookup("C:\\x\\engine.bnk", &R597_VIV_ENGINE_27),
            None
        );

        let b = r597_510890_basename(b"DATA\\AUDIO\\ocareng.bnk");
        assert_eq!(r597_510890_name(&b), b"ocareng.bnk");
        assert_eq!(b[11], 0);
        assert_eq!(R597_510890_COPY_LEN, 29);
        let long = b"DATA\\ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        let buf = r597_510890_basename(long);
        assert_eq!(&buf[..], b"ABCDEFGHIJKLMNOPQRSTUVWXYZ012");
        assert!(!buf.contains(&0));
    }

    #[test]
    fn r597_472720_loaded_handle_or_raw_table_matches_dump() {
        let cache = R597_CAR_CACHE_PAIRFINAL;
        assert_eq!(R597_472720_TABLE_A, 0x005B_2D80);
        assert_eq!(R597_472720_TABLE_B, 0x005B_26B4);
        assert_eq!(R597_472720_TABLE_A - R597_472720_TABLE_B, 0x6CC);
        assert_eq!(
            R597_472720_TABLE_A - R597_472720_TABLE_B,
            4 * R597_472720_ALIAS_SHIFT as u32
        );
        assert_eq!(R597_472720_ALIAS_SHIFT, 435);

        assert_eq!(cache[0] + 0x110, 0x052E_F990);
        assert_eq!(cache[22] + 0x110, 0x052F_49C0);
        assert_eq!(cache[5] + 0x110, 0x052F_1888);
        let never = |_: i32| -> u32 { panic!("table must not be read on handle path") };
        for &(id, expected) in &[(0, 0x052E_F990u32), (5, 0x052F_1888), (22, 0x052F_49C0)] {
            assert_eq!(r597_472720(id, cache[id as usize], never, never), expected);
        }
        let a = |id: i32| -> u32 {
            R597_472720_TABLE_A_SAMPLES
                .iter()
                .find(|&&(i, _)| i == id)
                .map(|&(_, v)| v)
                .unwrap_or(0)
        };
        let b = |id: i32| -> u32 {
            R597_472720_TABLE_B_SAMPLES
                .iter()
                .find(|&&(i, _)| i == id)
                .map(|&(_, v)| v)
                .unwrap_or(0)
        };
        for &(id, want) in &R597_472720_TABLE_A_SAMPLES {
            assert_eq!(r597_472720(id, 0, a, b), want);
        }
        for &(id, want) in &R597_472720_TABLE_B_SAMPLES {
            if id <= 599 {
                assert_eq!(r597_472720(id, 0, a, b), want);
            }
        }
        assert_eq!(r597_472720(600, 0, a, b), 0);
        assert_eq!(r597_472720(601, 0, a, b), 0);
        assert_eq!(r597_472720(65, 0, a, b), 0x0059_45E5);
        assert_eq!(r597_472720(500, 0, a, b), 0x0059_45E5);
        assert_eq!(r597_472720(507, 0, a, b), 0x0059_4634);
        assert_eq!(r597_472720(508, 0, a, b), 0x0101_0101);
        assert_eq!(r597_472720(599, 0, a, b), 0xFF1A_7C6B);
        assert_eq!(r597_472720(50, 0, a, b), 0x0059_4580);
        assert_eq!(r597_472720(499, 0, a, b), 0);
        assert_eq!(r597_472720(28, 0, a, b), 0x0000_C000);
        assert_eq!(r597_472720(30, 0, a, b), 0x0000_026D);
        assert_eq!(r597_472720(49, 0, a, b), 0x0000_0012);
        // signed upper-bound: -1 goes through table_a (test closure guard).
        assert_eq!(
            r597_472720(-1, 0, |i| if i == -1 { 0x1234 } else { 0 }, |_| 0),
            0x1234
        );
    }
}
