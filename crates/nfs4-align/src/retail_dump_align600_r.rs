//! Round 600 batch R: dump-numeric alignment of eight five-caller functions.
//!
//! Evidence is limited to the retail decompilation (`re/decompiled/all/`) and
//! seven sparse full-process dumps, each addressed through its
//! `.full.bin.ranges.json` sidecar (a VA is never used as a flat mmap index):
//! `pairfinal` (dword_853B5C tick 559), `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, the R594-A `dialog` snapshot and the R595-C
//! `pause` snapshot.
//!
//! The `R600R_*_DUMP*` constants below were read from those dumps by
//! `build/recon/agent_round600/batch_r/verify_dump_numbers_r.py` (it also
//! writes `dump_observations_r.json` and re-hashes the instruction bytes of
//! every dump at each EA).  The eight code bodies are byte-identical in all
//! seven dumps (SHA-256 + FNV-1a-64 below).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_41EB40` | verified | 6 dumps: 256/256 camera slots have active=0, start=-1; slot 0 carries residual [0,-1,0,2,1,0] (41E9F0's +12=2/+16=1 left untouched by 41EB40); dialog: 162 mapped entries all zero |
//! | `sub_49DB30` | verified | 5C3998=0 in 7/7; 729284=1 in 6 dumps / 0 in dialog; dialog 5B84A0[1]=0x686bbb0 whose +92/+96/+100/+104 all = 0xff5abeff (49DA90 alpha=FF); dbl_59792D=0x3F70101010101010=1/255 |
//! | `sub_4DF590` | verified | 81A8A0[32]=0 in 7/7; tick 853B68=[291,269,270,410,411,0,310]; every (bit,edge) query = 0 |
//! | `sub_472620` | verified | 68A094[0..22] non-null in 7/7 dumps; all 23 `[+888]&4 == 0` and `&8 == 0`; base 5BD2DC[12]="Data\\Showcase\\" + "%sArt" -> "Data\\Showcase\\Art" |
//! | `sub_407AA0` | verified | dump 681DD8=0/681DD4=0 7/7; R645 W6 dump-code oracle (scratch entity+dst) writes 3 packets, EAX=dst, byte7 kept |
//! | `sub_407C60` | verified | dump index/ptr all 0; R645 W6 dump-code oracle with scratch a1 runs real 407B10: unpack fields + zero dwords, byte7 kept (7/7) |
//! | `sub_40D650` | verified | 6 dumps x 8 racers (surface_code 1, mode 0, flag 0) -> table[3]=1.0; dialog racers all zero -> table[0]=1.0; flt_591544=0.5 |
//! | `sub_546D10` | verified | dbl_5A9E68/5A9E70=6.283184714; racer +0x974/+0x978 = 0 in 7x8; pairfinal r1 wz=-1.695e-4 passes the 3e-5 gate -> z turn -2.649e-6 -> [c,s,0;-s,c,0;0,0,1] |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// Dump order used by every `R600R_*_DUMP*` table.
pub const R600R_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// 64-bit FNV-1a; pins the instruction bytes hashed by the Python verifier.
pub fn r600r_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// Instruction-code pins: identical in all seven dumps.
// ===========================================================================

pub const R600R_407AA0_EA: u32 = 0x0040_7AA0;
pub const R600R_407AA0_SIZE: usize = 102;
pub const R600R_407AA0_SHA256: &str =
    "71fb54059420dee357de4ecc904ef334b22a2c7ae1100db452ab1b658bbae2e4";
pub const R600R_407AA0_FNV1A64: u64 = 0x0A52_5B47_7C9F_B515;

pub const R600R_407C60_EA: u32 = 0x0040_7C60;
pub const R600R_407C60_SIZE: usize = 102;
pub const R600R_407C60_SHA256: &str =
    "52cd73e141402dfd10b52f5ab2a119740078b5cbf3525947f779f064acddc334";
pub const R600R_407C60_FNV1A64: u64 = 0x7971_C416_DF3B_06B4;

pub const R600R_40D650_EA: u32 = 0x0040_D650;
pub const R600R_40D650_SIZE: usize = 94;
pub const R600R_40D650_SHA256: &str =
    "31cadc95b56d84acc60e2132855846f6c129a8249fd42a8b99df87e039406ebf";
pub const R600R_40D650_FNV1A64: u64 = 0x01D8_DF0C_3EA5_E49D;

pub const R600R_41EB40_EA: u32 = 0x0041_EB40;
pub const R600R_41EB40_SIZE: usize = 114;
pub const R600R_41EB40_SHA256: &str =
    "39a9dded8246be79a91723495fb4251950703047070b65d31d21865eb94cea1b";
pub const R600R_41EB40_FNV1A64: u64 = 0x59B2_A5AF_6B84_7510;

pub const R600R_472620_EA: u32 = 0x0047_2620;
pub const R600R_472620_SIZE: usize = 103;
pub const R600R_472620_SHA256: &str =
    "77589eb11aa7cd3ebeabe89e4892a7d179a89284dec8ef236f61846bb379a5c8";
pub const R600R_472620_FNV1A64: u64 = 0x6499_F6A8_39F9_82E4;

pub const R600R_49DB30_EA: u32 = 0x0049_DB30;
pub const R600R_49DB30_SIZE: usize = 107;
pub const R600R_49DB30_SHA256: &str =
    "9a64043c390f4a9eb3a8c68ad4ec2b6c5eadcc071c731009c140a92615a657cb";
pub const R600R_49DB30_FNV1A64: u64 = 0x4885_13B2_1801_4B46;

pub const R600R_4DF590_EA: u32 = 0x004D_F590;
pub const R600R_4DF590_SIZE: usize = 106;
pub const R600R_4DF590_SHA256: &str =
    "60082541c5189cbba7d671829bdd65fd0c4b1a5351cd9ad449c20b5bd9b3092f";
pub const R600R_4DF590_FNV1A64: u64 = 0x5509_0F35_BE45_4CFC;

pub const R600R_546D10_EA: u32 = 0x0054_6D10;
pub const R600R_546D10_SIZE: usize = 94;
pub const R600R_546D10_SHA256: &str =
    "15a74ecf03564909abda883e200893fe1c73bc727aa7756bf5502a224cd8065d";
pub const R600R_546D10_FNV1A64: u64 = 0x3732_4D53_0837_D571;

// ===========================================================================
// sub_41EB40 — camera-animation slot release (114 B, 5 callers)
// ===========================================================================
//
// Table `dword_5CD0BC`, 256 slots x 6 dwords (24 bytes):
//   +0 = active payload pointer, +4 = start tick (dword_5CD0C0),
//   +8 = dword_5CD0C4, +12 = dword_5CD0C8, +16 = dword_5CD0CC,
//   +20 = dword_5CD0D0.
// `sub_41E6F0` initialises +0/+4/+8 to 0/-1/0 for all 256 slots;
// `sub_41E9F0` (the only allocator) writes payload, tick, +12=2, +16=1,
// +20=0.  `sub_41EB40` only clears +0/+4/+8 and leaves +12/+16/+20 alone.
//
// Dumps: in pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2/pause
// all 256 slots have +0 == 0 and +4 == 0xffffffff; 255 of them are
// [0,-1,0,0,0,0], and slot 0 is the freed-slot fingerprint
// [0,-1,0,2,1,0]: 41EB40's three clears on top of 41E9F0's +12=2/+16=1/+20=0.
// The dialog snapshot (early menu state) maps 162 complete entries of the
// table and all of them are still zero (41E6F0 not run yet); descriptor
// table 5CD0A0 has the same 7 non-null pointers in the other six dumps and
// is entirely zero in dialog.

pub const R600R_41EB40_SLOT_COUNT: usize = 256;
pub const R600R_41EB40_STRIDE_DWORDS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600r41eb40Slot {
    pub first: u32,
    pub second: u32,
    pub third: u32,
    pub trailing: [u32; 3],
}

impl R600r41eb40Slot {
    pub const fn from_dwords(w: [u32; 6]) -> Self {
        Self {
            first: w[0],
            second: w[1],
            third: w[2],
            trailing: [w[3], w[4], w[5]],
        }
    }

    pub const fn dwords(&self) -> [u32; 6] {
        [
            self.first,
            self.second,
            self.third,
            self.trailing[0],
            self.trailing[1],
            self.trailing[2],
        ]
    }
}

/// `sub_41EB40(eax=a1)`: empty slot -> -1 without touching the table;
/// otherwise clear +0/+4/+8 to 0/-1/0 and return 1.  +12/+16/+20 stay.
pub fn r600r_41eb40_free(slot: &mut R600r41eb40Slot) -> i32 {
    if slot.first == 0 {
        return -1;
    }
    slot.first = 0;
    slot.second = u32::MAX;
    slot.third = 0;
    1
}

/// Complete 24-byte entries readable in each dump (256 is the loop bound of
/// 41E6F0/41E990; dialog's sparse range ends inside entry 162).
pub const R600R_41EB40_DUMP_ENTRIES: [usize; 7] = [256, 256, 256, 256, 256, 162, 256];
/// Number of slots whose +0 active pointer is non-zero, per dump.
pub const R600R_41EB40_DUMP_ACTIVE: [u32; 7] = [0; 7];
/// Number of slots with +4 == 0xffffffff, per dump.
pub const R600R_41EB40_DUMP_START_MINUS_ONE: [u32; 7] = [256, 256, 256, 256, 256, 0, 256];
/// Number of non-null dwords in the 7-entry descriptor table 5CD0A0.
pub const R600R_41EB40_DUMP_DESC_NONNULL: [u32; 7] = [7, 7, 7, 7, 7, 0, 7];
/// Slot 0's six dwords: the residual left by an earlier 41EB40 free.
pub const R600R_41EB40_DUMP_SLOT0: [[u32; 6]; 7] = [
    [0, u32::MAX, 0, 2, 1, 0],
    [0, u32::MAX, 0, 2, 1, 0],
    [0, u32::MAX, 0, 2, 1, 0],
    [0, u32::MAX, 0, 2, 1, 0],
    [0, u32::MAX, 0, 2, 1, 0],
    [0, 0, 0, 0, 0, 0],
    [0, u32::MAX, 0, 2, 1, 0],
];
/// Slot 1 is the plain initialised value in all six non-dialog dumps.
pub const R600R_41EB40_DUMP_SLOT1: [u32; 6] = [0, u32::MAX, 0, 0, 0, 0];

// ===========================================================================
// sub_49DB30 — ARGB text-colour setter / scratch-window bracket (107 B)
// ===========================================================================
//
// Disassembly 0x49DB30:
//   eax = 5C3998 (saved); 5C3998 = 16;
//   if (729284 != 0) 5C09A0 = a1;                       // hardware path
//   else { local = a1; 49DA90(&local, 0);               // premultiply
//          eax = *(5B8490 + (72B5BC<<4)); edx = 12;
//          ebx = local; 552550(eax, edx=12, ebx=local); }
//   5C3998 = saved; return saved.
// 49DA90: if alpha byte != 0xff: scale = alpha * dbl_59792D (1.0/255.0);
// B,G,R = (int)(channel * scale); alpha = 0xff.
// 552550's switch case 12 writes the colour into obj+92/+96/+100/+104.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R600r49db30Effect {
    /// 729284 != 0: plain store into 5C09A0 (the 6 gameplay dumps).
    DirectStore(u32),
    /// 729284 == 0: 49DA90 premultiply then 552550(command 12) on the
    /// state object selected by 72B5BC (the dialog dump).
    SoftwareState(u32),
}

/// `sub_49DA90` colour conversion: B,G,R stored at bytes 0,1,2; alpha at 3.
pub fn r600r_49da90_premultiply(argb: u32) -> u32 {
    let alpha = (argb >> 24) & 0xFF;
    if alpha == 0xFF {
        return argb;
    }
    let scale = f64::from(alpha) * f64::from_bits(R600R_49DB30_ALPHA_SCALE_BITS);
    let b = (((argb & 0xFF) as f64) * scale) as u32;
    let g = ((((argb >> 8) & 0xFF) as f64) * scale) as u32;
    let r = ((((argb >> 16) & 0xFF) as f64) * scale) as u32;
    (0xFF << 24) | (r << 16) | (g << 8) | b
}

/// Returns the restored 5C3998 value and the branch effect actually observed
/// by the other globals (`add_flag(_)` is 729284).
pub fn r600r_49db30_dispatch(
    saved_window: u32,
    flag_729284: u32,
    argb: u32,
) -> (u32, R600r49db30Effect) {
    if flag_729284 != 0 {
        (saved_window, R600r49db30Effect::DirectStore(argb))
    } else {
        (
            saved_window,
            R600r49db30Effect::SoftwareState(r600r_49da90_premultiply(argb)),
        )
    }
}

pub const R600R_49DB30_DUMP_5C3998: [u32; 7] = [0; 7];
pub const R600R_49DB30_DUMP_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R600R_49DB30_DUMP_5C09A0: [u32; 7] = [
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFC0_C0C0,
    0xFFFF_FFFF,
    0xFFFF_E440,
];
pub const R600R_49DB30_DUMP_72B5BC: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];
/// f64 `dbl_59792D` bits; numerically exactly 1.0/255.0.
pub const R600R_49DB30_ALPHA_SCALE_BITS: u64 = 0x3F70_1010_1010_1010;
/// Dialog's `72B5BC` selects table entry 1: *(5B8490 + 16) = 0x686bbb0.
pub const R600R_49DB30_DIALOG_STATE_PTR: u32 = 0x0686_BBB0;
pub const R600R_49DB30_DIALOG_STATE_OFFSETS: [u32; 4] = [92, 96, 100, 104];
/// obj+92, +96, +100, +104 in dialog: all 0xff5abeff.
pub const R600R_49DB30_DIALOG_STATE_WORDS: [u32; 4] =
    [0xFF5A_BEFF, 0xFF5A_BEFF, 0xFF5A_BEFF, 0xFF5A_BEFF];

// ===========================================================================
// sub_4DF590 — rolling 32-slot input bit ring predicate (106 B)
// ===========================================================================
//
// ring = dword_81A8A0[32], tick = dword_853B68.
//   mask = 1 << a1; now = ring[tick & 31];
//   if (a2 != 0) return (now & mask & ~ring[(tick-1)&31]) != 0;
//   return (now & mask) != 0;
// `sub_4DF600` ORs a bit into ring[(tick-1)&31] and ring[tick&31].
// Dumps: ring is zero for all 32 dwords in every dump, tick values
// [291,269,270,410,411,0,310] -> index [3,13,14,26,27,0,22].  Therefore
// every (bit 0..31, edge 0/1) query returns 0 at snapshot time.

pub const R600R_4DF590_RING_DWORDS: usize = 32;
pub const R600R_4DF590_DUMP_TICK: [u32; 7] = [291, 269, 270, 410, 411, 0, 310];
pub const R600R_4DF590_DUMP_TICK_INDEX: [u32; 7] = [3, 13, 14, 26, 27, 0, 22];
pub const R600R_4DF590_DUMP_RING_OR: [u32; 7] = [0; 7];

pub fn r600r_4df590(bit: u32, edge: u32, tick: u32, ring: &[u32; 32]) -> bool {
    if bit >= 32 {
        // Callers only use bits 1..28; C's `shl cl` would mask the count.
        return false;
    }
    let mask = 1u32 << bit;
    let now = (tick & 0x1F) as usize;
    let prev = (tick.wrapping_sub(1) & 0x1F) as usize;
    if edge != 0 {
        (ring[now] & mask) != 0 && (ring[prev] & mask) == 0
    } else {
        (ring[now] & mask) != 0
    }
}

/// `sub_4DF600` (the writer): OR the bit into the previous and current tick
/// slots and return tick & 31.  Included so the two-slot ring convention is
/// pinned next to the reader.
pub fn r600r_4df600_set_bit(bit: u32, tick: u32, ring: &mut [u32; 32]) -> u32 {
    if bit >= 32 {
        return tick & 0x1F;
    }
    let mask = 1u32 << bit;
    let prev = (tick.wrapping_sub(1) & 0x1F) as usize;
    ring[prev] |= mask;
    ring[(tick & 0x1F) as usize] |= mask;
    tick & 0x1F
}

// ===========================================================================
// sub_472620 — cached car-node art path / fallback (103 B)
// ===========================================================================
//
// eax=a1 (car slot index 0..49), edx=out; *out=0; node = 4734F0(a1)
// (dword_68A094[a1]); node==0 -> -1; 472D40(a1) = node[+888] & 4;
// if bit4 != 0 call 472690(a1,out), else sprintf(out,"%sArt",
// 4FC9D0(12)); return 0.
// 4FC9D0(12) = *(5BD2DC+48) -> "Data\\Showcase\\" (0x59bb3b) and the
// format string at 0x5944c3 is "%sArt".
// Dumps: dword_68A094 has 23 non-null entries at indices 0..22 in all 7
// dumps; every one of their +888 dwords has bit2 (4) and bit3 (8) clear:
// [14338,14594,49411,49155,14594,14594,14498,15010,14594,16385,14338,
//  30722,30754,14626,14594,10242,16402,16403,16402,16403,16401,16402,16416].
// So all 23 cached nodes take the "%sArt" branch -> "Data\\Showcase\\Art".

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R600r472620Outcome {
    /// 4734F0 returned 0 -> function returns -1 and leaves *out = 0.
    MissingNode,
    /// bit2 of [+888] == 0: writes "Data\\Showcase\\Art".
    ArtSuffix,
    /// bit2 of [+888] != 0: delegates to 472690.
    Delegate472690,
}

pub fn r600r_472620_outcome(node_present: bool, field888: u32) -> R600r472620Outcome {
    if !node_present {
        R600r472620Outcome::MissingNode
    } else if (field888 & 4) != 0 {
        R600r472620Outcome::Delegate472690
    } else {
        R600r472620Outcome::ArtSuffix
    }
}

/// `sprintf(out, "%sArt", base)` — only the branch taken by the dumps.
pub fn r600r_472620_art_path(base: &str) -> String {
    format!("{base}Art")
}

pub const R600R_472620_CACHE_COUNT: [u32; 7] = [23; 7];
pub const R600R_472620_NODE_FLAG888: [u32; 23] = [
    14338, 14594, 49411, 49155, 14594, 14594, 14498, 15010, 14594, 16385, 14338, 30722, 30754,
    14626, 14594, 10242, 16402, 16403, 16402, 16403, 16401, 16402, 16416,
];
pub const R600R_472620_SHOWCASE_PTR: u32 = 0x0059_BB3B;
pub const R600R_472620_FMT_PTR: u32 = 0x0059_44C3;
pub const R600R_472620_SHOWCASE_BASE: &str = "Data\\Showcase\\";

// ===========================================================================
// sub_407AA0 — 12-byte audio/entity packet writer (102 B)
// ===========================================================================
//
// eax=a1 entity slot, dl=a2, cx=a3, ebx=a4, stack a5/a6.
// dst = *(dword_681DD4[a1] + 664)  (offset 0x298 in the disassembly);
//   dst[0]  = a2        dst[1] = 0        dst[2..4] = a3 (u16)
//   dst[4..6] = a5 (u16) dst[6] = a6      dst[8..12] = a4 (u32)
//   dst[7] is NOT written (struct padding) and a1/a5/a6 are stack args in
//   the __userpurge signature.  Returns dst.
// Dumps: dword_681DD8 (entity count) == 0 in all seven dumps and the first
// eight pointers of dword_681DD4 are zero; 405630 only installs dst pointers
// for i < dword_681DD8, so no call target exists in the dumps.  The static
// 0x5CBC44 12-byte buffer is idle: in the six gameplay dumps its six records
// are [0,0], [1,0,2,0,4], [8,16,32], [64,128,256], [512,1024,2048] (bytes),
// and all zero in dialog.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600r407aa0Packet {
    pub kind: u8,
    pub word2: u16,
    pub word4: u16,
    pub byte6: u8,
    pub dword8: u32,
}

/// The six 12-byte records at 0x5CBC44 observed in the six gameplay dumps.
pub const R600R_407AA0_IDLE_RECORDS: [[u8; 12]; 6] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 0, 0, 0, 2, 0, 0, 0, 4, 0, 0, 0],
    [8, 0, 0, 0, 16, 0, 0, 0, 32, 0, 0, 0],
    [64, 0, 0, 0, 128, 0, 0, 0, 0, 1, 0, 0],
    [0, 2, 0, 0, 0, 4, 0, 0, 0, 8, 0, 0],
];
pub const R600R_407AA0_DUMP_COUNT: [u32; 7] = [0; 7];
pub const R600R_407AA0_DUMP_NULL_TABLE_DWORDS: [u32; 7] = [8; 7];

pub fn r600r_407aa0_write_packet(
    dst: &mut [u8; 12],
    dl: u8,
    cx: u16,
    ebx: u32,
    stack4: u16,
    stack6: u8,
) -> R600r407aa0Packet {
    dst[0] = dl;
    dst[1] = 0;
    dst[2..4].copy_from_slice(&cx.to_le_bytes());
    dst[4..6].copy_from_slice(&stack4.to_le_bytes());
    dst[6] = stack6;
    dst[8..12].copy_from_slice(&ebx.to_le_bytes());
    // dst[7] is the struct padding byte and is deliberately left untouched.
    R600r407aa0Packet {
        kind: dl,
        word2: cx,
        word4: stack4,
        byte6: stack6,
        dword8: ebx,
    }
}

// ===========================================================================
// sub_407C60 — unpack one 20-byte 5CB4C8 record into a 407B10 call (102 B)
// ===========================================================================
//
// index = *(u32*)(a1 + 0x6C8 /* 1736 */); record = 5CB4C8 + 20*index;
// sub_407B10(a1, a2=record[0], a3=0, a4=0, a5=0,
//            a6=HIWORD(dword@record+0) = u16@2,
//            a7=HIWORD(dword@record+2) = u16@4,
//            a8=record[6]).
// The 20-byte table slot is only ever populated by 407CD0 copying 7 bytes
// out of *(a1+0x774 /* 1908 */); 407B10 writes that source buffer.
// Dumps: in 7 dumps x 8 fixed racer slots (0x661d98 + i*0xAD4; dialog all
// zero) +0x6C8 == 0 and +0x774 == 0; the first 200 bytes of the table
// (10 x 20) are zero and the next dword at 0x5CB598 is the racer pointer
// 0x661d98 in the six gameplay dumps (dialog: 0).  So the observed record is
// all-zero and no live source buffer exists (no write was ever observed).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600r407b10Args {
    /// record byte 0 -> sub_407B10 a2 (dl)
    pub kind: u8,
    /// HIWORD(dword@0) = u16@2 -> sub_407B10 a6
    pub word2: u16,
    /// HIWORD(dword@2) = u16@4 -> sub_407B10 a7
    pub word4: u16,
    /// record byte 6 -> sub_407B10 a8
    pub byte6: u8,
}

/// The three constant zero arguments a3/a4/a5 of sub_407B10 in 407C60.
pub const R600R_407C60_ZERO_ARGS: (u32, u32, u32) = (0, 0, 0);
pub const R600R_407C60_RECORD_STRIDE: usize = 20;
pub const R600R_407C60_TABLE_BYTES: usize = 200;
pub const R600R_407C60_DUMP_INDEX1736: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R600R_407C60_DUMP_PTR1908: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R600R_407C60_DUMP_TABLE_ZERO_DWORDS: [u32; 7] = [50; 7];
pub const R600R_407C60_DUMP_RACER_BASE: u32 = 0x0066_1D98;
pub const R600R_407C60_DUMP_RACER_STRIDE: u32 = 0xAD4;
/// The all-zero 20-byte record read at 5CB4C8 in every dump.
pub const R600R_407C60_DUMP_RECORD0: [u8; 20] = [0; 20];

pub fn r600r_407c60_unpack(entry: &[u8; 20]) -> R600r407b10Args {
    R600r407b10Args {
        kind: entry[0],
        word2: u16::from_le_bytes([entry[2], entry[3]]),
        word4: u16::from_le_bytes([entry[4], entry[5]]),
        byte6: entry[6],
    }
}

/// `sub_407B10` as called by 407C60 (EAX=a1, DL=a2, ECX=a3, EBX=a4, stack
/// a5/a6/a7) writes records into *(a1+0x774): byte0=kind, byte1=0,
/// u16@2=word2, u16@4=word4, byte6=byte6, +8=0, +0xC=0, +0x10=0, and leaves
/// byte7 untouched.  R645 W6 dump-code oracle (0x407C60/0x407B10 on pairfinal
/// memory with a scratch a1/dst) observed exactly these bytes:
/// 0x11,0,0x33,0x44,0x55,0x66,0x77,0xAA,0,0,0,0,0,0,0,0,0,0,0,0 for a
/// 0xAA-filled dst, 7/7 dumps identical.
pub fn r600r_407b10_write(dst: &mut [u8; 20], args: &R600r407b10Args) {
    dst[0] = args.kind;
    dst[1] = 0;
    dst[2..4].copy_from_slice(&args.word2.to_le_bytes());
    dst[4..6].copy_from_slice(&args.word4.to_le_bytes());
    dst[6] = args.byte6;
    // dst[7] is the 1-byte hole in the 7-byte record copy and stays untouched.
    dst[8..12].copy_from_slice(&0u32.to_le_bytes());
    dst[12..16].copy_from_slice(&0u32.to_le_bytes());
    dst[16..20].copy_from_slice(&0u32.to_le_bytes());
}

// ===========================================================================
// sub_40D650 — surface x drive-mode grip factor with halving flag (94 B)
// ===========================================================================
//
// eax=a1 racer; v2 = dword_5C0880[3*a1[118] + a1[56]];
// a1[118] = racer+0x1D8 road_surface_code, a1[56] = racer+0xE0 drive mode,
// a1[311] = racer+0x4DC half-factor flag; flt_591544 = 0.5.
// if flag != 0 return (v2 + 1.0) * 0.5 else return v2.
// The table at 0x5C0880 is 60 f32 words (20 rows x 3 columns) and is
// identical in all seven dumps.  In the six gameplay dumps all 8 fixed racer
// slots have (surface, mode, flag) = (1, 0, 0) -> table[3] = 1.0; dialog's
// eight racer slots are zero -> (0,0,0) -> table[0] = 1.0.  Hence every one
// of the 56 observed (dump, racer) rows returns 1.0 (bits 0x3f800000).
// 0x3f800000,0x3f5eb852,0x3f400000, ... (row 1 = [1.0,0.87,0.75]).

pub const R600R_40D650_TABLE_BITS: [u32; 60] = [
    0x3f800000, 0x3f5eb852, 0x3f400000, 0x3f800000, 0x3f5eb852, 0x3f400000, 0x3f400000, 0x3f270a3d,
    0x3f100000, 0x3f4ccccd, 0x3f322d0e, 0x3f19999a, 0x3f7ae148, 0x3f5a43fe, 0x3f3c28f6, 0x3f4ccccd,
    0x3f322d0e, 0x3f19999a, 0x3f400000, 0x3f270a3d, 0x3f100000, 0x3f733333, 0x3f539581, 0x3f366666,
    0x3f400000, 0x3f270a3d, 0x3f100000, 0x3f400000, 0x3f270a3d, 0x3f100000, 0x3f7ae148, 0x3f5a43fe,
    0x3f3c28f6, 0x3f733333, 0x3f539581, 0x3f366666, 0x3f733333, 0x3f539581, 0x3f366666, 0x3f4ccccd,
    0x3f322d0e, 0x3f19999a, 0x3f800000, 0x3f5eb852, 0x3f400000, 0x3f400000, 0x3f270a3d, 0x3f100000,
    0x3f7ae148, 0x3f5a43fe, 0x3f3c28f6, 0x3f7ae148, 0x3f5a43fe, 0x3f3c28f6, 0x3f4ccccd, 0x3f322d0e,
    0x3f19999a, 0x3f4ccccd, 0x3f322d0e, 0x3f19999a,
];
pub const R600R_40D650_ROW_NONDIALOG: [i32; 3] = [1, 0, 0];
pub const R600R_40D650_ROW_DIALOG: [i32; 3] = [0, 0, 0];
pub const R600R_40D650_HALF_FACTOR_BITS: u32 = 0x3F00_0000;
pub const R600R_40D650_DUMP_RESULT_BITS: [u32; 56] = [0x3F80_0000; 56];

/// Returns the f32 bit pattern the function would leave in ST0.
pub fn r600r_40d650_result(table: &[u32; 60], surface: i32, mode: i32, flag_4dc: u32) -> u32 {
    let idx = (3 * surface + mode) as usize;
    let v = f32::from_bits(table[idx]);
    if flag_4dc != 0 {
        ((v + 1.0) * f32::from_bits(R600R_40D650_HALF_FACTOR_BITS)).to_bits()
    } else {
        v.to_bits()
    }
}

// ===========================================================================
// sub_546D10 — row-major Z rotation matrix, angle in turns (94 B)
// ===========================================================================
//
// Disassembly 0x546D10 (eax=a1 input float pointer? no: ECX=a2 output
// matrix, stack a3 = angle in turns):
//   547200(eax=&stack_angle, edx=&sin, ebx=&cos):
//     5471C0 = sin(x * dbl_5A9E68), 5471E0 = cos(x * dbl_5A9E70);
//   ecx[0] = cos; ecx[1] = sin; ecx[2] = 0;
//   ecx[3] = -sin; ecx[4] = cos; ecx[5] = 0;
//   ecx[6] = 0; ecx[7] = 0; ecx[8] = 1.0 (0x3f800000); ret 4.
// Both doubles are 6.283184714 (bits 0x401921fb2c756daf), slightly below
// TAU = 6.283185307179586.
// Dump observations: racer +0x974 / +0x978 (pitch/yaw turns fed by 50BFA0's
// sub_546D10(v44[606]) after clamping) are exactly 0.0 in 7 dumps x 8 fixed
// racer slots -> identity matrix.  In pairfinal racer 1 the stored angular
// velocity z is -1.6953572e-4 (bits 0xb931c566) and |wx|+|wy|+|wz| =
// 0.05727279 (bits 0x3d6a96e0).  4F6EF0 passes the already-scaled triplet
// (a2=64 -> v9=1/64): scaled sum 8.9488737e-4 >= the 3.0e-5 gate
// (0x37fba882) of 4F6DD0, so it can call 546D10 with z turn = wz/64 =
// -2.6489956e-6 (bits 0xb631c566) -> sin = -1.6644129e-5, cos = 1.0
// (shown by the x87 constants above).  With 1/64, 19/56 dump racer rows
// pass the gate (pairfinal rows 1,3,4,5,7; inputlive/inputlive2 rows 1..7).

pub const R600R_546D10_TRIG_TURN_BITS: u64 = 0x4019_21FB_2C75_6DAF;
pub const R600R_546D10_GATE_THRESHOLD_BITS: u32 = 0x37FB_A882;
pub const R600R_546D10_PAIRFINAL_R1_WZ_BITS: u32 = 0xB931_C566;
pub const R600R_546D10_PAIRFINAL_R1_ANGVEL_SUM_BITS: u32 = 0x3D6A_96E0;
pub const R600R_546D10_DUMP_974_BITS: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R600R_546D10_DUMP_978_BITS: [[u32; 8]; 7] = [[0; 8]; 7];

/// Row-major 3x3: `[c, s, 0; -s, c, 0; 0, 0, 1]` for `angle` in turns.
pub fn r600r_546d10_rotation_z(turns: f32) -> [f32; 9] {
    let rad = f64::from(turns) * f64::from_bits(R600R_546D10_TRIG_TURN_BITS);
    let s = rad.sin() as f32;
    let c = rad.cos() as f32;
    [c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0]
}

/// 4F6EF0 step scale: a2 == 64 -> 1/64, a2 == 32 -> 1/32, else 1/a2.
pub fn r600r_4f6ef0_step_scale(period: u32) -> f32 {
    match period {
        64 => 0.015625,
        32 => 0.03125,
        _ => 1.0 / (period as f32),
    }
}

// ===========================================================================
// Tests — every observation constant is a dump value (see Python verifier).
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r600r_code_pins_are_eight_distinct_function_bodies() {
        let pins = [
            (R600R_407AA0_EA, R600R_407AA0_SIZE, R600R_407AA0_FNV1A64),
            (R600R_407C60_EA, R600R_407C60_SIZE, R600R_407C60_FNV1A64),
            (R600R_40D650_EA, R600R_40D650_SIZE, R600R_40D650_FNV1A64),
            (R600R_41EB40_EA, R600R_41EB40_SIZE, R600R_41EB40_FNV1A64),
            (R600R_472620_EA, R600R_472620_SIZE, R600R_472620_FNV1A64),
            (R600R_49DB30_EA, R600R_49DB30_SIZE, R600R_49DB30_FNV1A64),
            (R600R_4DF590_EA, R600R_4DF590_SIZE, R600R_4DF590_FNV1A64),
            (R600R_546D10_EA, R600R_546D10_SIZE, R600R_546D10_FNV1A64),
        ];
        let mut seen = std::collections::BTreeSet::new();
        for (ea, size, fnv) in pins {
            assert!((0x0040_1000..0x0059_0000).contains(&ea), "{ea:#x}");
            assert!((94..=114).contains(&size));
            assert!(seen.insert(fnv), "duplicate code pin {fnv:#x}");
        }
        assert_eq!(r600r_fnv1a64(&[]), 0xCBF2_9CE4_8422_2325);
        assert_eq!(r600r_fnv1a64(&[0]), 0xAF63_BD4C_8601_B7DF);
    }

    // ------------------------------------------------------------------ 41EB40

    #[test]
    fn r600r_41eb40_freed_slot0_fingerprint_and_empty_slots_match_dumps() {
        assert_eq!(R600R_41EB40_DUMP_ACTIVE, [0; 7]);
        assert_eq!(
            R600R_41EB40_DUMP_ENTRIES,
            [256, 256, 256, 256, 256, 162, 256]
        );
        assert_eq!(
            R600R_41EB40_DUMP_START_MINUS_ONE,
            [256, 256, 256, 256, 256, 0, 256]
        );
        assert_eq!(R600R_41EB40_DUMP_DESC_NONNULL, [7, 7, 7, 7, 7, 0, 7]);
        for (i, words) in R600R_41EB40_DUMP_SLOT0.iter().enumerate() {
            let mut slot = R600r41eb40Slot::from_dwords(*words);
            assert_eq!(slot.first, 0, "dump {i}");
            // Active pointer is 0: the function returns -1 and writes nothing.
            assert_eq!(r600r_41eb40_free(&mut slot), -1, "dump {i}");
            assert_eq!(slot.dwords(), *words, "dump {i} must stay unchanged");
        }
        // Slot 0 residuals in the six gameplay dumps are the freed fingerprint.
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R600R_41EB40_DUMP_SLOT0[i], [0, u32::MAX, 0, 2, 1, 0]);
            assert_eq!(R600R_41EB40_DUMP_SLOT0[i][3..], [2, 1, 0]);
        }
        // Non-dialog slot 1 is the plain initial value.
        assert_eq!(R600R_41EB40_DUMP_SLOT1, [0, u32::MAX, 0, 0, 0, 0]);
        // Dialog's 162 mapped entries are still zero.
        assert_eq!(R600R_41EB40_DUMP_SLOT0[5], [0; 6]);
    }

    #[test]
    fn r600r_41eb40_live_slot_clears_only_first_three_dwords() {
        // Synthetic live slot: 41E9F0's allocation marks +12=2,+16=1,+20=0.
        let mut live = R600r41eb40Slot::from_dwords([0x005C_35B2, 559, 0xDEAD, 2, 1, 0]);
        assert_eq!(r600r_41eb40_free(&mut live), 1);
        // Exactly the [0,-1,0,2,1,0] fingerprint seen at slot 0 in the dumps.
        assert_eq!(live.dwords(), [0, u32::MAX, 0, 2, 1, 0]);
        assert_eq!(r600r_41eb40_free(&mut live), -1);
        assert_eq!(live.dwords(), [0, u32::MAX, 0, 2, 1, 0]);
    }

    // ------------------------------------------------------------------ 49DB30

    #[test]
    fn r600r_49db30_branches_follow_dumped_729284_and_restore_5c3998() {
        assert_eq!(R600R_49DB30_DUMP_5C3998, [0; 7]);
        assert_eq!(R600R_49DB30_DUMP_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R600R_49DB30_DUMP_72B5BC, [0, 0, 0, 0, 0, 1, 0]);
        for i in 0..7 {
            let (restored, effect) = r600r_49db30_dispatch(
                R600R_49DB30_DUMP_5C3998[i],
                R600R_49DB30_DUMP_729284[i],
                R600R_49DB30_DUMP_5C09A0[i],
            );
            assert_eq!(restored, 0, "5C3998 restored in dump {i}");
            if R600R_49DB30_DUMP_729284[i] != 0 {
                assert_eq!(
                    effect,
                    R600r49db30Effect::DirectStore(R600R_49DB30_DUMP_5C09A0[i])
                );
            } else {
                // dialog: 5C09A0 (0xffffffff) is not what gets stored; the
                // software state object is set through 552550 instead.
                assert_eq!(effect, R600r49db30Effect::SoftwareState(0xFFFF_FFFF));
            }
        }
        // The six direct-store colors observed in 5C09A0.
        assert_eq!(
            R600R_49DB30_DUMP_5C09A0,
            [0xFFC0C0C0, 0xFFC0C0C0, 0xFFC0C0C0, 0xFFC0C0C0, 0xFFC0C0C0, 0xFFFFFFFF, 0xFFFFE440]
        );
    }

    #[test]
    fn r600r_49db30_dialog_software_state_matches_49da90_and_552550_case12() {
        // dbl_59792D is exactly 1.0/255.0 (bits from all seven dumps).
        let scale = f64::from_bits(R600R_49DB30_ALPHA_SCALE_BITS);
        assert_eq!(scale.to_bits(), (1.0f64 / 255.0).to_bits());
        assert_eq!(R600R_49DB30_DIALOG_STATE_PTR, 0x0686_BBB0);
        assert_eq!(R600R_49DB30_DIALOG_STATE_OFFSETS, [92, 96, 100, 104]);
        assert_eq!(R600R_49DB30_DIALOG_STATE_WORDS, [0xFF5A_BEFF; 4]);
        // Alpha is 0xff, so 49DA90 leaves the colour unchanged, and 552550
        // case 12 writes the same dword into obj+92/+96/+100/+104.
        let converted = r600r_49da90_premultiply(0xFF5A_BEFF);
        assert_eq!(converted, 0xFF5A_BEFF);
        for w in R600R_49DB30_DIALOG_STATE_WORDS {
            assert_eq!(w, converted);
        }
        // Alpha < 0xff: channel * alpha / 255, truncated to int, alpha=0xff.
        // 0x80808080 -> B=G=R=128 -> 128*128/255 = 64.25 -> 64 = 0x40.
        assert_eq!(r600r_49da90_premultiply(0x8080_8080), 0xFF40_4040);
        // 49DA90's observed boundary: full alpha is an exact fixed point.
        assert_eq!(r600r_49da90_premultiply(0xFFFF_FFFF), 0xFFFF_FFFF);
    }

    // ------------------------------------------------------------------ 4DF590

    #[test]
    fn r600r_4df590_all_seven_dump_rings_are_zero_so_every_query_is_false() {
        assert_eq!(R600R_4DF590_DUMP_TICK, [291, 269, 270, 410, 411, 0, 310]);
        assert_eq!(R600R_4DF590_DUMP_TICK_INDEX, [3, 13, 14, 26, 27, 0, 22]);
        assert_eq!(R600R_4DF590_DUMP_RING_OR, [0; 7]);
        for i in 0..7 {
            let tick = R600R_4DF590_DUMP_TICK[i];
            assert_eq!(tick & 31, R600R_4DF590_DUMP_TICK_INDEX[i]);
            let ring = [R600R_4DF590_DUMP_RING_OR[i]; 32];
            assert_eq!(ring, [0u32; 32]);
            for bit in 0..32u32 {
                for edge in [0u32, 1] {
                    assert!(
                        !r600r_4df590(bit, edge, tick, &ring),
                        "dump {i} bit {bit} edge {edge}"
                    );
                }
            }
        }
    }

    #[test]
    fn r600r_4df590_level_and_rising_edge_truth_table() {
        let mut ring = [0u32; 32];
        // tick 291 -> now slot 3, previous slot 2.
        ring[3] = 1 << 7;
        assert!(r600r_4df590(7, 0, 291, &ring));
        assert!(r600r_4df590(7, 1, 291, &ring));
        assert!(!r600r_4df590(6, 0, 291, &ring));
        // Bit held in both now and prev: no rising edge.
        ring[2] = 1 << 7;
        assert!(r600r_4df590(7, 0, 291, &ring));
        assert!(!r600r_4df590(7, 1, 291, &ring));
        // Bit only in prev: neither level nor rising edge.
        let mut only_prev = [0u32; 32];
        only_prev[2] = 1 << 7;
        assert!(!r600r_4df590(7, 0, 291, &only_prev));
        assert!(!r600r_4df590(7, 1, 291, &only_prev));
        // tick 0 wraps the previous index to 31.
        let mut wrap = [0u32; 32];
        wrap[0] = 1 << 22;
        assert!(r600r_4df590(22, 1, 0, &wrap));
        wrap[31] = 1 << 22;
        assert!(!r600r_4df590(22, 1, 0, &wrap));
    }

    #[test]
    fn r600r_4df600_writer_sets_previous_and_current_slots() {
        let mut ring = [0u32; 32];
        // tick 291 from the pairfinal dump; slot for (tick-1) is 2.
        assert_eq!(r600r_4df600_set_bit(7, 291, &mut ring), 3);
        assert_eq!(ring[2], 1 << 7);
        assert_eq!(ring[3], 1 << 7);
        assert_eq!(ring.iter().filter(|&&v| v != 0).count(), 2);
        assert!(r600r_4df590(7, 0, 291, &ring));
        assert!(!r600r_4df590(7, 1, 291, &ring));
    }

    // ------------------------------------------------------------------ 472620

    #[test]
    fn r600r_472620_all_23_cached_nodes_take_the_art_suffix_branch() {
        assert_eq!(R600R_472620_CACHE_COUNT, [23; 7]);
        assert_eq!(R600R_472620_NODE_FLAG888.len(), 23);
        for (i, &flags) in R600R_472620_NODE_FLAG888.iter().enumerate() {
            assert_eq!(flags & 4, 0, "node {i} bit4");
            assert_eq!(flags & 8, 0, "node {i} bit8");
            assert_eq!(
                r600r_472620_outcome(true, flags),
                R600r472620Outcome::ArtSuffix,
                "node {i}"
            );
        }
        assert_eq!(R600R_472620_NODE_FLAG888[0], 14338);
        assert_eq!(R600R_472620_NODE_FLAG888[22], 16416);
    }

    #[test]
    fn r600r_472620_art_path_is_showcase_base_plus_art() {
        assert_eq!(R600R_472620_SHOWCASE_PTR, 0x0059_BB3B);
        assert_eq!(R600R_472620_FMT_PTR, 0x0059_44C3);
        assert_eq!(R600R_472620_SHOWCASE_BASE, "Data\\Showcase\\");
        assert_eq!(R600R_472620_SHOWCASE_BASE.len(), 14);
        let out = r600r_472620_art_path(R600R_472620_SHOWCASE_BASE);
        assert_eq!(out.as_bytes(), b"Data\\Showcase\\Art");
        assert_eq!(out.len(), 17);
        assert_eq!(
            r600r_472620_outcome(false, 0),
            R600r472620Outcome::MissingNode
        );
        // Only bit2 (4) selects 472690; bit3 (8) is checked inside 472690,
        // not by 472620 itself.
        assert_eq!(
            r600r_472620_outcome(true, 4),
            R600r472620Outcome::Delegate472690
        );
        assert_eq!(r600r_472620_outcome(true, 8), R600r472620Outcome::ArtSuffix);
    }

    // ------------------------------------------------------------------ 407AA0

    #[test]
    fn r600r_407aa0_no_live_audio_entity_and_idle_records_in_seven_dumps() {
        assert_eq!(R600R_407AA0_DUMP_COUNT, [0; 7]);
        assert_eq!(R600R_407AA0_DUMP_NULL_TABLE_DWORDS, [8; 7]);
        // The six gameplay dumps share the idle 5CBC44 pattern.  It is NOT a
        // 407AA0 packet table: every 407AA0 write forces byte 1 = 0, but the
        // idle record 5 has byte 1 = 2 (and record 2 has kind=1 with a
        // dword8=4 that no caller pair produces).  All records have padding
        // byte 7 = 0.
        for (i, rec) in R600R_407AA0_IDLE_RECORDS.iter().enumerate() {
            assert_eq!(rec[7], 0, "record {i} padding byte7");
        }
        assert_eq!(R600R_407AA0_IDLE_RECORDS[0], [0u8; 12]);
        assert_eq!(R600R_407AA0_IDLE_RECORDS[1], [0u8; 12]);
        assert_eq!(R600R_407AA0_IDLE_RECORDS[4][1], 0);
        assert_eq!(R600R_407AA0_IDLE_RECORDS[5][1], 2);
        assert_eq!(R600R_407AA0_IDLE_RECORDS[2][8..12], [4, 0, 0, 0]);
        assert_eq!(R600R_407AA0_IDLE_RECORDS[5][8..12], [0, 8, 0, 0]);
        // Dialog's 72 bytes are zero (checked by the Python verifier).
    }

    #[test]
    fn r600r_407aa0_packet_layout_clears_byte1_and_leaves_padding_byte7() {
        let observed = R600R_407AA0_IDLE_RECORDS[2];
        let mut buf = observed;
        let pkt = r600r_407aa0_write_packet(&mut buf, 5, 0, 0x1122_3344, 100, 7);
        assert_eq!(
            pkt,
            R600r407aa0Packet {
                kind: 5,
                word2: 0,
                word4: 100,
                byte6: 7,
                dword8: 0x1122_3344
            }
        );
        assert_eq!(buf[0], 5);
        assert_eq!(buf[1], 0);
        assert_eq!(u16::from_le_bytes([buf[2], buf[3]]), 0);
        assert_eq!(u16::from_le_bytes([buf[4], buf[5]]), 100);
        assert_eq!(buf[6], 7);
        // byte 7 is never written by 407AA0 -> still the observed template's 0.
        assert_eq!(buf[7], observed[7]);
        assert_eq!(&buf[8..12], &0x1122_3344u32.to_le_bytes());
        // Even with a non-zero template padding byte it stays untouched.
        let mut dirty = [0xAAu8; 12];
        let _ = r600r_407aa0_write_packet(&mut dirty, 0, 0, 0, 0, 0);
        assert_eq!(dirty, [0, 0, 0, 0, 0, 0, 0, 0xAA, 0, 0, 0, 0]);
    }

    // ------------------------------------------------------------------ 407C60

    #[test]
    fn r600r_407c60_dumped_racers_use_zero_index_and_null_source_buffer() {
        assert_eq!(R600R_407C60_DUMP_INDEX1736, [[0u32; 8]; 7]);
        assert_eq!(R600R_407C60_DUMP_PTR1908, [[0u32; 8]; 7]);
        assert_eq!(R600R_407C60_DUMP_TABLE_ZERO_DWORDS, [50; 7]);
        assert_eq!(R600R_407C60_DUMP_RACER_BASE, 0x661d98);
        assert_eq!(R600R_407C60_DUMP_RACER_STRIDE, 0xAD4);
        assert_eq!(R600R_407C60_RECORD_STRIDE, 20);
        assert_eq!(R600R_407C60_TABLE_BYTES, 10 * 20);
        assert_eq!(R600R_407C60_DUMP_RECORD0, [0u8; 20]);
        let args = r600r_407c60_unpack(&R600R_407C60_DUMP_RECORD0);
        assert_eq!(
            args,
            R600r407b10Args {
                kind: 0,
                word2: 0,
                word4: 0,
                byte6: 0
            }
        );
        assert_eq!(R600R_407C60_ZERO_ARGS, (0, 0, 0));
    }

    #[test]
    fn r600r_407c60_unpack_reads_byte0_word2_word4_byte6() {
        // Synthetic record exercising the two HIWORD extractions.
        let mut entry = [0u8; 20];
        entry[0] = 0x11;
        entry[2] = 0x33;
        entry[3] = 0x44;
        entry[4] = 0x55;
        entry[5] = 0x66;
        entry[6] = 0x77;
        let args = r600r_407c60_unpack(&entry);
        assert_eq!(args.kind, 0x11);
        assert_eq!(args.word2, 0x4433);
        assert_eq!(args.word4, 0x6655);
        assert_eq!(args.byte6, 0x77);
    }

    // ------------------------------------------------------------------ 40D650

    #[test]
    fn r600r_40d650_every_dumped_racer_reads_table_index_3_or_0_as_one() {
        assert_eq!(R600R_40D650_ROW_NONDIALOG, [1, 0, 0]);
        assert_eq!(R600R_40D650_ROW_DIALOG, [0, 0, 0]);
        assert_eq!(R600R_40D650_TABLE_BITS.len(), 60);
        assert_eq!(R600R_40D650_TABLE_BITS[3], 0x3F80_0000);
        assert_eq!(R600R_40D650_TABLE_BITS[0], 0x3F80_0000);
        // Row 1 of the observed table is [1.0, 0.87, 0.75].
        assert_eq!(f32::from_bits(R600R_40D650_TABLE_BITS[3]), 1.0);
        assert!((f32::from_bits(R600R_40D650_TABLE_BITS[4]) - 0.87).abs() < 1e-6);
        assert!((f32::from_bits(R600R_40D650_TABLE_BITS[5]) - 0.75).abs() < 1e-6);
        assert_eq!(R600R_40D650_HALF_FACTOR_BITS, 0x3F00_0000);
        // 6 gameplay dumps x 8 racers (1,0,0) and dialog x 8 (0,0,0).
        let mut results = [0u32; 56];
        let mut k = 0;
        for i in 0..7 {
            let row = if i == 5 {
                R600R_40D650_ROW_DIALOG
            } else {
                R600R_40D650_ROW_NONDIALOG
            };
            for _ in 0..8 {
                results[k] =
                    r600r_40d650_result(&R600R_40D650_TABLE_BITS, row[0], row[1], row[2] as u32);
                k += 1;
            }
        }
        assert_eq!(results, R600R_40D650_DUMP_RESULT_BITS);
        assert!(results.iter().all(|&b| b == 0x3F80_0000));
    }

    #[test]
    fn r600r_40d650_half_flag_applies_the_observed_0_5_factor() {
        // v2 = 0.87 (table[4], surface=1 mode=1): (0.87+1.0)*0.5 = 0.935.
        let bits = r600r_40d650_result(&R600R_40D650_TABLE_BITS, 1, 1, 1);
        let v = f32::from_bits(bits);
        assert!((v - 0.935).abs() < 1e-6, "{v}");
        // With flag == 0 the same cell is returned untouched.
        assert_eq!(
            r600r_40d650_result(&R600R_40D650_TABLE_BITS, 1, 1, 0),
            R600R_40D650_TABLE_BITS[4]
        );
    }

    // ------------------------------------------------------------------ 546D10

    #[test]
    fn r600r_546d10_trig_constant_and_zero_angle_racer_fields_from_dumps() {
        let k = f64::from_bits(R600R_546D10_TRIG_TURN_BITS);
        assert!((k - 6.283_184_714).abs() < 1e-12, "{k}");
        // Dump constant is 2*pi - 5.93e-7, not TAU.
        let tau = std::f64::consts::TAU;
        assert!((tau - k).abs() > 5.9e-7 && (tau - k).abs() < 6.0e-7);
        assert_eq!(R600R_546D10_DUMP_974_BITS, [[0u32; 8]; 7]);
        assert_eq!(R600R_546D10_DUMP_978_BITS, [[0u32; 8]; 7]);
        // 7 dumps x 8 racer rows: +0x974/+0x978 are +0.0.
        for dump in 0..7 {
            for i in 0..8 {
                let pitch = f32::from_bits(R600R_546D10_DUMP_974_BITS[dump][i]);
                let yaw = f32::from_bits(R600R_546D10_DUMP_978_BITS[dump][i]);
                assert_eq!(pitch.to_bits(), 0, "dump {dump} racer {i} +0x974");
                assert_eq!(yaw.to_bits(), 0, "dump {dump} racer {i} +0x978");
            }
        }
        // Observed live angle 0.0 -> identity matrix.  The x87 `fchs` stores
        // -sin, i.e. -0.0 (bits 0x80000000) at ecx[3] even when sin=+0.0.
        let m = r600r_546d10_rotation_z(0.0);
        assert_eq!(
            m.map(f32::to_bits),
            [
                0x3F80_0000,
                0,
                0,
                0x8000_0000,
                0x3F80_0000,
                0,
                0,
                0,
                0x3F80_0000
            ]
        );
        assert_eq!(m, [1.0, 0.0, 0.0, -0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn r600r_546d10_pairfinal_racer1_nonzero_omega_passes_gate_and_rotates() {
        let wz = f32::from_bits(R600R_546D10_PAIRFINAL_R1_WZ_BITS);
        let sum = f32::from_bits(R600R_546D10_PAIRFINAL_R1_ANGVEL_SUM_BITS);
        let gate = f32::from_bits(R600R_546D10_GATE_THRESHOLD_BITS);
        assert_eq!(wz.to_bits(), 0xB931_C566);
        assert_eq!(sum.to_bits(), 0x3D6A_96E0);
        assert_eq!(gate.to_bits(), 0x37FB_A882);
        assert_eq!(r600r_4f6ef0_step_scale(64), 0.015625);
        assert_eq!(r600r_4f6ef0_step_scale(32), 0.03125);
        // 4F6EF0 already scaled the triplet by v9=1/64 before calling 4F6DD0.
        let scaled_sum = sum * r600r_4f6ef0_step_scale(64);
        assert_eq!(scaled_sum.to_bits(), 0x3A6A_96E0);
        assert!(scaled_sum >= gate, "scaled sum {scaled_sum} gate {gate}");
        let turn = wz * r600r_4f6ef0_step_scale(64);
        assert_eq!(turn.to_bits(), 0xB631_C566);
        let m = r600r_546d10_rotation_z(turn);
        // c = 1.0 (f32), s = -1.6644129e-5.
        assert_eq!(m[0], 1.0);
        assert_eq!(m[4], 1.0);
        assert_eq!(m[8], 1.0);
        assert!((m[1] - (-1.664_413e-5)).abs() < 2e-9, "{}", m[1]);
        assert_eq!(m[3], -m[1]);
        assert_eq!(m[2], 0.0);
        assert_eq!(m[5], 0.0);
        assert_eq!(m[6], 0.0);
        assert_eq!(m[7], 0.0);
    }

    #[test]
    fn r600r_546d10_quarter_and_eighth_turn_use_the_dumped_2pi_constant() {
        // 0.25 turn with 6.283184714: sin ~ 1, cos = +1.48e-7 (not exactly 0).
        let quarter = r600r_546d10_rotation_z(0.25);
        assert!((quarter[1] - 1.0).abs() < 1e-9);
        assert!(quarter[0].abs() < 2e-7);
        assert_eq!(quarter[2], 0.0);
        assert_eq!(quarter[3], -quarter[1]);
        assert_eq!(quarter[4], quarter[0]);
        assert_eq!(quarter[8], 1.0);
        // 0.125 turn: 0.7071068.
        let eighth = r600r_546d10_rotation_z(0.125);
        assert!((eighth[0] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
        assert!((eighth[1] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
        assert_eq!(eighth[3], -eighth[1]);
        assert_eq!(eighth[4], eighth[0]);
    }
    // ------------------------------------------------- R645 W6 dump-code oracles

    #[test]
    fn r645_w6_407aa0_dump_code_oracle_writes_packet() {
        // R645 W6 oracle: dump bytes 0x407AA0 in pairfinal memory, scratch
        // entity at 0x10013000 with [entity+0x298]=dst 0x10013400 and
        // dword_681DD4[0]=entity; dst prefilled 0xAA.  All 7 dumps identical.
        // Case A (dl=5, cx=0, ebx=0x11223344, stack4=100, stack6=7):
        //   EAX = dst, dst = 05000000640007aa44332211.
        // Case B (dl=0xff, cx=0xabcd, ebx=0xdeadbeef, stack4=0x1234,
        //   stack6=0xfe, dst prefill 0x55): EAX = dst,
        //   dst = ff00cdab3412fe55efbeadde (byte7 keeps 0x55).
        // Case C (all zero): dst = 000000000000000000000000.
        const DST_RET: u32 = 0x1001_3400;
        const ORACLE_A: [u8; 12] = [
            0x05, 0x00, 0x00, 0x00, 0x64, 0x00, 0x07, 0xAA, 0x44, 0x33, 0x22, 0x11,
        ];
        const ORACLE_B: [u8; 12] = [
            0xFF, 0x00, 0xCD, 0xAB, 0x34, 0x12, 0xFE, 0x55, 0xEF, 0xBE, 0xAD, 0xDE,
        ];
        assert_eq!(DST_RET, 0x1001_3400);
        let mut buf = [0xAAu8; 12];
        let pkt = r600r_407aa0_write_packet(&mut buf, 5, 0, 0x1122_3344, 100, 7);
        assert_eq!(buf, ORACLE_A);
        assert_eq!(pkt.kind, 5);
        assert_eq!(pkt.word2, 0);
        assert_eq!(pkt.word4, 100);
        assert_eq!(pkt.byte6, 7);
        assert_eq!(pkt.dword8, 0x1122_3344);
        let mut buf = [0x55u8; 12];
        let pkt = r600r_407aa0_write_packet(&mut buf, 0xFF, 0xABCD, 0xDEAD_BEEF, 0x1234, 0xFE);
        assert_eq!(buf, ORACLE_B);
        assert_eq!(pkt.kind, 0xFF);
        assert_eq!(pkt.word2, 0xABCD);
        assert_eq!(pkt.word4, 0x1234);
        assert_eq!(pkt.byte6, 0xFE);
        assert_eq!(pkt.dword8, 0xDEAD_BEEF);
        let mut buf = [0u8; 12];
        let _ = r600r_407aa0_write_packet(&mut buf, 0, 0, 0, 0, 0);
        assert_eq!(buf, [0u8; 12]);
    }

    #[test]
    fn r645_w6_407c60_dump_code_oracle_407b10_write() {
        // R645 W6 oracle: dump 0x407C60 in pairfinal memory executed with a
        // scratch a1 (index=0, +0x774=dst 0x10015400 prefilled 0xAA) and the
        // 0x5CB4C8 record filled with [0x11,0,0x33,0x44,0x55,0x66,0x77,0,...].
        // EAX = dst and the first 20 bytes become
        //   11003344556677aa000000000000000000000000
        // i.e. unpack fields at +0/+2/+4/+6, byte1=0, zero dwords at +8/+0xC/+0x10,
        // byte7 untouched (0xAA), because 407B10's a3/a4/a5 are all zero.
        // With index=2 and record [0x22,0xaa,0xcd,0xab,0xef,0xbe,0x77,0x12] the
        // write is 2200cdabefbe7755000000000000000000000000 (byte7=0x55 kept).
        // Identical in all 7 dumps.
        let mut rec = [0u8; 20];
        rec[..7].copy_from_slice(&[0x11, 0, 0x33, 0x44, 0x55, 0x66, 0x77]);
        let args = r600r_407c60_unpack(&rec);
        assert_eq!(
            args,
            R600r407b10Args {
                kind: 0x11,
                word2: 0x4433,
                word4: 0x6655,
                byte6: 0x77
            }
        );
        let mut dst = [0xAAu8; 20];
        r600r_407b10_write(&mut dst, &args);
        assert_eq!(
            dst,
            [
                0x11, 0x00, 0x33, 0x44, 0x55, 0x66, 0x77, 0xAA, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00
            ]
        );
        let mut rec2 = [0u8; 20];
        rec2[..8].copy_from_slice(&[0x22, 0xAA, 0xCD, 0xAB, 0xEF, 0xBE, 0x77, 0x12]);
        let args2 = r600r_407c60_unpack(&rec2);
        let mut dst2 = [0x55u8; 20];
        r600r_407b10_write(&mut dst2, &args2);
        assert_eq!(
            dst2,
            [
                0x22, 0x00, 0xCD, 0xAB, 0xEF, 0xBE, 0x77, 0x55, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00
            ]
        );
        assert_eq!(args2.kind, 0x22);
        assert_eq!(args2.word2, 0xABCD);
        assert_eq!(args2.word4, 0xBEEF);
        assert_eq!(args2.byte6, 0x77);
    }
}
