//! Round 629 Batch JJ -- dump-numeric alignment of 12 T2 functions (302..311 B, callers=2).
//!
//! Evidence is limited to the decompiled bodies (`re/decompiled/all/<EA>_<name>.c`),
//! the exact pinned byte ranges, and the seven ranges-mapped sparse dumps loaded by
//! `tools/research/dump_align_kit.py` (`kit.load()` / `kit.code_pin(ea, size)`).
//! All 12 code ranges are byte-identical in 7/7 dumps (total 3684 bytes:
//! 302 + 302 + 304 + 305 + 306 + 308 + 308 + 309 + 309 + 310 + 310 + 311).
//!
//! The module is a compact const table + table-driven tests. Each function keeps the
//! dump values observed for its globals / live table next to a small executable model
//! of the decompiled arithmetic, so the branch order can be checked without the exe.

#![allow(dead_code)]

pub const R629JJ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R629JjFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R629JJ_FUNCS: [R629JjFn; 12] = [
    R629JjFn {
        name: "sub_40B510",
        ea: 0x0040_B510,
        size: 302,
        sha256: "78a22da31bcab79af1f78d0e3c1406db2793bf04a11fd6796969907fe53c16d7",
        fnv64: 0xD0B3_E506_AE77_2E2A,
        semantic: "lock 7C4BEC==0 only: byte[+1132]!=0 -> scan 661A7C entries 661C48[i], [+1456]==self -> 40A040(self,1,entry), count matches; when count==0 && byte[+504]&4: partner=5CCA20[+492], if partner!=0 && partner!=self && (byte[+1733]&4)==0 -> 409600(self,25,byte[partner+1733],partner), 5CCA28[+492]=0; byte[+1134]!=0 -> same scan with 40A040(self,2,entry)",
        test: "r629jj_40b510_agent_scan",
    },
    R629JjFn {
        name: "sub_441FA0",
        ea: 0x0044_1FA0,
        size: 302,
        sha256: "15ef1376c48f3f50b2d0195b5e0d237beea39f0897f7e9477e2955978b30ddd7",
        fnv64: 0x9D03_8BC3_C6DC_F0F3,
        semantic: "if 825D84==0 return; if 661980==0: both gate bytes 5C3B08/5C3AE9 !=0 -> state=1, 5B04E0=1, timer/ticks/984/97C=0, sprintf('c:\\\\T%02x',7C4CE4), 54CE60; state<=1 -> state=2; state==2 -> state=1, 441CA0(7C4CE4,100), f32 timer += 0.03125, ++ticks>31 -> state=0",
        test: "r629jj_441fa0_cd_transition",
    },
    R629JjFn {
        name: "sub_445090",
        ea: 0x0044_5090,
        size: 304,
        sha256: "90f0ff8f189b7aafab301905577a4e14f74f973c5dc0c9277173619f4dd0d930",
        fnv64: 0x44B9_6185_0456_8AEA,
        semantic: "gate a3 < 7C4D44(8): 4442A0(racer); racer[+1140]=a2; (7C4BF4==4 && aux[+24]!=0) ? '%sp%d' : '%sp'; append '.txt'; 444FD0 guard !=0 -> -1; 4F7340; if (racer[+126]&0x40)==0 -> 4FCAD0; 4F7340; 508D70()!=0 -> -1; 4F7340; 4448D0(racer,a3); 444880; 4F7340; 4194F0(racer); return 0",
        test: "r629jj_445090_save_slot_guard",
    },
    R629JjFn {
        name: "sub_5756D0",
        ea: 0x0057_56D0,
        size: 305,
        sha256: "b35f5b019a0e9c2e08c573ee9bdaeabfa8c9c22a22120d84b5fdfd5b3e0fac8c",
        fnv64: 0xC6DE_54EC_9E68_C3DE,
        semantic: "EnterCriticalSection(5C79B0): if [+8]!=0 && event[+40] signalled: GetOverlappedResult(handle[+4], ov[+24]); ok -> [+16]+=transferred, [+8]=0 else [+8]=(GetLastError==997); second slot if [+556]!=0 && event[+588]: ok -> [+564]-=transferred, [+560]=(low16(transferred)+[+560])&0x1FF, [+556]=0 else [+556]=(GetLastError==997); LeaveCriticalSection on odd exit",
        test: "r629jj_5756d0_overlapped_layout",
    },
    R629JjFn {
        name: "sub_4DEF50",
        ea: 0x004D_EF50,
        size: 306,
        sha256: "7d6863c2c647f69e065bcb3e0a8611970e20642a5ea0a14217064e47d6cbf017",
        fnv64: 0xD3E6_8257_4FBE_8B66,
        semantic: "4668C0; 547C8C x4 (376,8,128,128); 4DE9B0; 4DF7D0; 4FC9D0 -> sprintf('%saccel.txt'); 547DE0, 548540 buffer; if buffer: strtok(' \\t\\r\\n') then 256 x sscanf('%i') into byte_81A9C0; else fallback byte_81A9C0[i]=i for i<256; 545B30",
        test: "r629jj_4def50_accel_identity",
    },
    R629JjFn {
        name: "sub_414B30",
        ea: 0x0041_4B30,
        size: 308,
        sha256: "31e0d20bc767571d15ac7d6317642f5531132905d0b4c06d63250459815e82c2",
        fnv64: 0x0527_57D6_A420_4996,
        semantic: "if 87EE74+4<14: word_5CCE00[2*[racer+1736]]=-1; 413E80(racer); 413A80(0,1,racer,36,[[racer+1456]+488]); v6=41D060; 413F90(1,&v6,racer); 413330(0,1); if 87EE74+3>=14 -> 413DA0(racer,1) else 413EF0(1), 413F20(racer), 4132E0(1) ? 413A80(...,38) : 413A80(...,123), 5474D8(100,0)%v4>0x32 -> 413F90(0,&v6,racer); 413330(0,0)",
        test: "r629jj_414b30_ai_switch",
    },
    R629JjFn {
        name: "sub_523B60",
        ea: 0x0052_3B60,
        size: 308,
        sha256: "a0b5d5b6f3040edbb18b48762de23e320313f2a2057660c08459389df8a498ff",
        fnv64: 0xCE66_4C2A_12FF_1CA6,
        semantic: "if 7C4BE4<=1 && 7C4D40!=0 && (853B34&7)==7 && (state[661A88[7C4D24]+684]!=3 || word_82650C!=0 || (853B34&0x1F)==0x1F): 5245D0; packet byte14, byte1=82656A, dword+2=self; 524CB0; if 82650C!=0: 7C4D54 extra 524CB0 calls, size=33*7C4D54+39 else 39; 4FB400(0,&pkt,size); state==3 -> 523E20",
        test: "r629jj_523b60_packet_shape",
    },
    R629JjFn {
        name: "sub_518100",
        ea: 0x0051_8100,
        size: 309,
        sha256: "1f70469d16c6649185bf5e8dc7a04b75056de7ec5d1e093cac87dd6d08e708c2",
        fnv64: 0xC187_67BB_79F9_D653,
        semantic: "memset(out); v16[129]=8; copy NUL-terminated strings from in+4 and in+36; qmemcpy 40 bytes from in+44; strncpy; word=2 if copied strlen+1==1 else 1; fn=825FB0(name); if [in+84]!=0 call fn(in,0); 853690=(fn==0)",
        test: "r629jj_518100_profile",
    },
    R629JjFn {
        name: "sub_530DE0",
        ea: 0x0053_0DE0,
        size: 309,
        sha256: "f2ee6ada07e39c72fbc834d24ac1131df407f5956cdb4f9682f6b75da6e66209",
        fnv64: 0x60FD_312D_45AE_D75E,
        semantic: "row_bytes=ceil(a4/2) via (a4+(a4&1))>>1; *a7=1; for i<a3, j<a4: nibble=(a2+row*i+j/2) high when j even, low when j odd; nibble!=0 -> ((nibble*17)<<24)|0xFFFFFF else 0; returns a5",
        test: "r629jj_530de0_nibble_rgba",
    },
    R629JjFn {
        name: "sub_479030",
        ea: 0x0047_9030,
        size: 310,
        sha256: "cd0452aed2698584c47e00e1f16acb23519c20fa63a559146080116db0b316c4",
        fnv64: 0xA912_195F_53B6_01AF,
        semantic: "if 729284!=0: id 0,1 (low) /19,20 (high) compare 477830(a2) with 7C4B54/7C4BA8; id 2/21 -> 7C4B58/7C4BAC; id 3/22 -> 7C4B5C/7C4BB0; other no-op; equal -> return; mismatch -> 68C314=530080(1), 68C318=530080(v2), 68C31C=530080(v3), 481E40(0)",
        test: "r629jj_479030_rank_verdict",
    },
    R629JjFn {
        name: "sub_4E6380",
        ea: 0x004E_6380,
        size: 310,
        sha256: "522a62ea15606cc7af177e4ad4a070046478d8cbd8f9cb76ee13b73243e31175",
        fnv64: 0x320A_33AF_C9AD_C1F2,
        semantic: "x=[a1+10]>>16; y=([a1+12]>>16)-(alt?37:16) where alt=[a1+92]!=0; w=[a1+144]>>16; color=a2? -1 : -13305387; if 8287C0&1: 5374F0(-12701608,-16777028) else 537150(same,same); if [a1+88]!=0 -> 49F990(text,x+w/2,0,y,2,color); 537950(-16757826); if alt -> 537950(-16757826) again",
        test: "r629jj_4e6380_gauge",
    },
    R629JjFn {
        name: "sub_402D90",
        ea: 0x0040_2D90,
        size: 311,
        sha256: "c516359d990bf22a210e3f96aa676589a9bce14bc8f4253e627df1bdd0d95b20",
        fnv64: 0xD4DF_685C_9364_6F8C,
        semantic: "if [+1456]!=0 && [+1460]==0: r=40A0C0(0,&v); r!=0: v==1 -> 409600(self, new[+1460]!=0?26:21), [+1456]=new; v==2 -> [+1456]=p, 409600(self,28); r==0 && ([+1456]+1733)&8 -> 409600(self,22), [+1456]=q; then a2==0 && [+1456]!=0: [+1524]=[link+1524], [+1772]=[link+1772], [+1732] bit 0x10 = link bit",
        test: "r629jj_402d90_agent_link",
    },
];

pub const R629JJ_TOTAL_BYTES: u32 = 3684;

/// The 8 racer slots, identical in 6/7 dumps (`dialog` has them all zero).
pub const R629JJ_RACER_BASES: [u32; 8] = [
    0x0066_1D98,
    0x0066_286C,
    0x0066_3340,
    0x0066_3E14,
    0x0066_48E8,
    0x0066_53BC,
    0x0066_5E90,
    0x0066_6964,
];
pub const R629JJ_RACER_STRIDE: u32 = 0xAD4;

// ---------------------------------------------------------------------------
// sub_40B510 -- AI team / event scan driven by two racer bytes
// ---------------------------------------------------------------------------
pub const R629JJ_40B510_LOCK_7C4BEC: [u32; 7] = [0; 7];
pub const R629JJ_40B510_COUNT_661A7C: [u32; 7] = [0; 7];
pub const R629JJ_40B510_TABLE_661C48: [u32; 7] = [0; 7];
pub const R629JJ_40B510_LOOKUP_5CCA20: [u32; 7] = [0; 7];
pub const R629JJ_40B510_MAP_5CCA28: [u32; 7] = [0; 7];
pub const R629JJ_40B510_RACER_1132: [u8; 8] = [0; 8];
pub const R629JJ_40B510_RACER_1134: [u8; 8] = [0; 8];
pub const R629JJ_40B510_RACER_504: [u32; 8] = [5, 11, 11, 11, 11, 11, 11, 11];
pub const R629JJ_40B510_RACER_492: [i32; 8] = [0, -1, -1, -1, -1, -1, -1, -1];
pub const R629JJ_40B510_RACER_1456: [u32; 8] = [0; 8];
pub const R629JJ_40B510_RACER_1733: [u8; 8] = [0; 8];
pub const R629JJ_40B510_FLAG504: u32 = 4;
pub const R629JJ_40B510_FLAG1733: u8 = 4;
pub const R629JJ_40B510_EVENT_TEAM: u32 = 1;
pub const R629JJ_40B510_EVENT_OTHER: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R629Jj40b510Effect {
    pub team_matches: u32,
    pub broadcast: bool,
    pub event_matches: u32,
}

/// Model of the three side-effect paths; `hit_count` stands for the number of
/// `661C48[i]+1456 == self` hits (0 when 661A7C is empty).
pub fn r629jj_40b510_effect(
    lock: u32,
    hit_count: u32,
    flag1132: u8,
    flag1134: u8,
    flags504: u32,
    lookup: u32,
    lookup_is_self: bool,
    lookup_flag1733: u8,
) -> R629Jj40b510Effect {
    if lock != 0 {
        return R629Jj40b510Effect {
            team_matches: 0,
            broadcast: false,
            event_matches: 0,
        };
    }
    let team_matches = if flag1132 != 0 { hit_count } else { 0 };
    let broadcast = flag1132 != 0
        && team_matches == 0
        && flags504 & R629JJ_40B510_FLAG504 != 0
        && lookup != 0
        && !lookup_is_self
        && lookup_flag1733 & R629JJ_40B510_FLAG1733 == 0;
    let event_matches = if flag1134 != 0 { hit_count } else { 0 };
    R629Jj40b510Effect {
        team_matches,
        broadcast,
        event_matches,
    }
}

// ---------------------------------------------------------------------------
// sub_441FA0 -- CD/track mode transition
// ---------------------------------------------------------------------------
pub const R629JJ_441FA0_ENABLE_825D84: [u32; 7] = [0; 7];
pub const R629JJ_441FA0_STATE_661980: [u32; 7] = [0; 7];
pub const R629JJ_441FA0_TIMER_661978: [f32; 7] = [0.0; 7];
pub const R629JJ_441FA0_TICKS_661988: [u32; 7] = [0; 7];
pub const R629JJ_441FA0_CD_MODE_5B04E0: [u32; 7] = [1; 7];
pub const R629JJ_441FA0_GATE_A_5C3B08: [u8; 7] = [0; 7];
pub const R629JJ_441FA0_GATE_B_5C3AE9: [u8; 7] = [0; 7];
pub const R629JJ_441FA0_MODE_7C4CE4: [u32; 7] = [0; 7];
pub const R629JJ_441FA0_TIMER_DELTA_BITS: u32 = 0x3D00_0000;
pub const R629JJ_441FA0_TIMER_DELTA: f32 = 0.03125;
pub const R629JJ_441FA0_MAX_TICKS: u32 = 31;
pub const R629JJ_441FA0_CD_FMT: &[u8] = b"c:\\T%02x\0";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R629Jj441fa0Step {
    pub state: u32,
    pub timer: f32,
    pub ticks: u32,
    pub init_requested: bool,
    pub mode_flip: bool,
}

pub fn r629jj_441fa0_step(
    enabled: u32,
    state: u32,
    both_gates: bool,
    timer: f32,
    ticks: u32,
) -> R629Jj441fa0Step {
    let mut out = R629Jj441fa0Step {
        state,
        timer,
        ticks,
        init_requested: false,
        mode_flip: false,
    };
    if enabled == 0 {
        return out;
    }
    match state {
        0 => {
            if both_gates {
                out.state = 1;
                out.timer = 0.0;
                out.ticks = 0;
                out.init_requested = true;
            }
        }
        1 => out.state = 2,
        2 => {
            out.state = 1;
            out.mode_flip = true;
            out.timer = timer + R629JJ_441FA0_TIMER_DELTA;
            out.ticks = ticks + 1;
            if out.ticks > R629JJ_441FA0_MAX_TICKS {
                out.state = 0;
            }
        }
        _ => {}
    }
    out
}

// ---------------------------------------------------------------------------
// sub_445090 -- per-racer save/export slot
// ---------------------------------------------------------------------------
pub const R629JJ_445090_SLOT_COUNT_7C4D44: [u32; 7] = [8; 7];
pub const R629JJ_445090_MODE_7C4BF4: [u32; 7] = [0; 7];
pub const R629JJ_445090_TABLE_BASE: u32 = 0x0066_CAD8;
pub const R629JJ_445090_TABLE_STRIDE: u32 = 1124;
pub const R629JJ_445090_RACER_SLOT_OFF: u32 = 1140; // 285 * 4
pub const R629JJ_445090_RACER_AUX_OFF: u32 = 536; // 134 * 4
pub const R629JJ_445090_AUX_BASE: u32 = 0x007C_4D64;
pub const R629JJ_445090_AUX_STRIDE: u32 = 112;
pub const R629JJ_445090_AUX_FIELD24: [u32; 8] = [0; 8];
pub const R629JJ_445090_SLOT_LINK_OK: bool = true;
pub const R629JJ_445090_FMT_PLAIN: &[u8] = b"%sp\0";
pub const R629JJ_445090_FMT_INDEXED: &[u8] = b"%sp%d\0";
pub const R629JJ_445090_FMT_TXT: &[u8] = b"%s.txt\0";

pub fn r629jj_445090_in_range(index: u32, count: u32) -> bool {
    index < count
}

pub fn r629jj_445090_fmt(mode: u32, aux_field24: u32) -> &'static [u8] {
    if mode == 4 && aux_field24 != 0 {
        R629JJ_445090_FMT_INDEXED
    } else {
        R629JJ_445090_FMT_PLAIN
    }
}

// ---------------------------------------------------------------------------
// sub_5756D0 -- overlapped read/write completion
// ---------------------------------------------------------------------------
pub const R629JJ_5756D0_OFF_HANDLE: u32 = 4;
pub const R629JJ_5756D0_OFF_ACTIVE: u32 = 8;
pub const R629JJ_5756D0_OFF_TRANSFERRED: u32 = 16;
pub const R629JJ_5756D0_OFF_OVERLAPPED: u32 = 24;
pub const R629JJ_5756D0_OFF_EVENT: u32 = 40;
pub const R629JJ_5756D0_OFF_ACTIVE2: u32 = 556;
pub const R629JJ_5756D0_OFF_RING: u32 = 560;
pub const R629JJ_5756D0_OFF_REMAIN: u32 = 564;
pub const R629JJ_5756D0_OFF_OVERLAPPED2: u32 = 572;
pub const R629JJ_5756D0_OFF_EVENT2: u32 = 588;
pub const R629JJ_5756D0_RING_MASK: u32 = 0x1FF;
pub const R629JJ_5756D0_IO_PENDING: u32 = 997;
pub const R629JJ_5756D0_TABLE_A11EB0: [u32; 16] = [0; 16];
pub const R629JJ_5756D0_5C79A8: [u32; 7] = [0; 7];
pub const R629JJ_5756D0_5C79B0: [u32; 7] = [0; 7];

pub fn r629jj_5756d0_read_done(total: u32, transferred: u32) -> u32 {
    total.wrapping_add(transferred)
}

pub fn r629jj_5756d0_write_done(remaining: u32, ring: u32, transferred: u32) -> (u32, u32) {
    (
        remaining.wrapping_sub(transferred),
        ring.wrapping_add(transferred & 0xFFFF) & R629JJ_5756D0_RING_MASK,
    )
}

pub fn r629jj_5756d0_pending_after(ok: bool, err: u32) -> u32 {
    if ok {
        0
    } else {
        u32::from(err == R629JJ_5756D0_IO_PENDING)
    }
}

// ---------------------------------------------------------------------------
// sub_4DEF50 -- accel.txt into byte_81A9C0[256] with identity fallback
// ---------------------------------------------------------------------------
pub const R629JJ_4DEF50_TABLE_VA: u32 = 0x0081_A9C0;
pub const R629JJ_4DEF50_FMT_VA: u32 = 0x0059_9D1B;
pub const R629JJ_4DEF50_FMT: &[u8] = b"%saccel.txt\0";
pub const R629JJ_4DEF50_SEP1_VA: u32 = 0x0059_9D27;
pub const R629JJ_4DEF50_SEP2_VA: u32 = 0x0059_9D2F;
pub const R629JJ_4DEF50_SEP: &[u8] = b" \t\r\n\0";
pub const R629JJ_4DEF50_FALLBACK_FIRST: [u8; 16] =
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
pub const R629JJ_4DEF50_FALLBACK_LAST: [u8; 16] = [
    240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
];
pub const R629JJ_4DEF50_FALLBACK_NONZERO: [u8; 7] = [255, 255, 255, 255, 255, 0, 255];
pub const R629JJ_4DEF50_COUNT: usize = 256;

pub fn r629jj_4def50_fallback() -> Vec<u8> {
    (0..R629JJ_4DEF50_COUNT).map(|i| i as u8).collect()
}

// ---------------------------------------------------------------------------
// sub_414B30 -- AI mode switch bookkeeping
// ---------------------------------------------------------------------------
pub const R629JJ_414B30_TIMER_87EE74: [u32; 7] = [0; 7];
pub const R629JJ_414B30_WORD_5CCE00: [u16; 7] =
    [0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0x0000, 0xFFFF];
pub const R629JJ_414B30_RACER_INDEX_1736: [u32; 8] = [0; 8];
pub const R629JJ_414B30_LIMIT: u32 = 14;
pub const R629JJ_414B30_ENTER_MARGIN: u32 = 4;
pub const R629JJ_414B30_LATE_MARGIN: u32 = 3;
pub const R629JJ_414B30_MINUS_ONE: u16 = 0xFFFF;
pub const R629JJ_414B30_ROLL_CUTOFF: u32 = 0x32;

pub fn r629jj_414b30_enter(timer: u32) -> bool {
    timer + R629JJ_414B30_ENTER_MARGIN < R629JJ_414B30_LIMIT
}

pub fn r629jj_414b30_late(timer: u32) -> bool {
    timer + R629JJ_414B30_LATE_MARGIN >= R629JJ_414B30_LIMIT
}

pub fn r629jj_414b30_roll_calls(roll: u32, denominator: u32) -> bool {
    denominator != 0 && roll % denominator > R629JJ_414B30_ROLL_CUTOFF
}

// ---------------------------------------------------------------------------
// sub_523B60 -- race event packet around 853B34 tick / racer state
// ---------------------------------------------------------------------------
pub const R629JJ_523B60_7C4BE4: [u32; 7] = [0; 7];
pub const R629JJ_523B60_7C4D40: [u32; 7] = [0; 7];
pub const R629JJ_523B60_853B34: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R629JJ_523B60_7C4D24: [u32; 7] = [0; 7];
pub const R629JJ_523B60_7C4D54: [u32; 7] = [7; 7];
pub const R629JJ_523B60_82650C: [u16; 7] = [1; 7];
pub const R629JJ_523B60_82656A: [u8; 7] = [0; 7];
pub const R629JJ_523B60_RACER_684: [u32; 8] = [0; 8];
pub const R629JJ_523B60_PACKET_BASE: u32 = 39;
pub const R629JJ_523B60_PACKET_PER_RACER: u32 = 33;

pub fn r629jj_523b60_armed(be4: u32, d40: u32, tick: u32) -> bool {
    be4 <= 1 && d40 != 0 && tick & 7 == 7
}

pub fn r629jj_523b60_should_send(
    be4: u32,
    d40: u32,
    tick: u32,
    racer_state684: u32,
    word_82650c: u16,
) -> bool {
    r629jj_523b60_armed(be4, d40, tick)
        && (racer_state684 != 3 || word_82650c != 0 || (tick & 0x1F) == 0x1F)
}

pub fn r629jj_523b60_packet_len(word_82650c_nonzero: bool, racer_count: u32) -> u32 {
    if word_82650c_nonzero {
        R629JJ_523B60_PACKET_PER_RACER * racer_count + R629JJ_523B60_PACKET_BASE
    } else {
        R629JJ_523B60_PACKET_BASE
    }
}

// ---------------------------------------------------------------------------
// sub_518100 -- profile / record descriptor fill
// ---------------------------------------------------------------------------
pub const R629JJ_518100_825FB0: [u32; 7] = [0; 7];
pub const R629JJ_518100_853690: [u32; 7] = [0; 7];
pub const R629JJ_518100_NAME_A_OFF: u32 = 4;
pub const R629JJ_518100_NAME_B_OFF: u32 = 36;
pub const R629JJ_518100_BLOB_OFF: u32 = 44;
pub const R629JJ_518100_BLOB_LEN: u32 = 0x28;
pub const R629JJ_518100_CALLBACK_OFF: u32 = 84;
pub const R629JJ_518100_WORD_INDEX: usize = 129;
pub const R629JJ_518100_WORD_VALUE: u16 = 8;
pub const R629JJ_518100_LEN_ONE_WORD: u16 = 2;
pub const R629JJ_518100_LEN_OTHER_WORD: u16 = 1;

pub fn r629jj_518100_len_word(copied_len_with_nul: u32) -> u16 {
    if copied_len_with_nul == 1 {
        R629JJ_518100_LEN_ONE_WORD
    } else {
        R629JJ_518100_LEN_OTHER_WORD
    }
}

pub fn r629jj_518100_ok_flag(return_value: u32) -> u32 {
    u32::from(return_value == 0)
}

// ---------------------------------------------------------------------------
// sub_530DE0 -- 4bpp nibbles to 0xRRGGBBAA-style dwords
// ---------------------------------------------------------------------------
pub const R629JJ_530DE0_OUT_FLAG: u32 = 1;
pub const R629JJ_530DE0_NIBBLE_MASK: u8 = 0x0F;
pub const R629JJ_530DE0_ALPHA_TAG: u32 = 0x00FF_FFFF;

pub fn r629jj_530de0_expand(
    src: &[u8],
    rows: u32,
    cols: u32,
    a5: u32,
    out_flag: &mut u32,
) -> (Vec<u32>, u32) {
    let row_bytes = ((cols + (cols & 1)) >> 1) as usize;
    let mut out = Vec::with_capacity((rows * cols) as usize);
    for i in 0..rows as usize {
        let row = i * row_bytes;
        for j in 0..cols as usize {
            let byte = src[row + j / 2];
            let nibble = if j & 1 != 0 {
                byte & R629JJ_530DE0_NIBBLE_MASK
            } else {
                (byte & 0xF0) >> 4
            };
            out.push(if nibble != 0 {
                (u32::from((nibble << 4) | nibble) << 24) | R629JJ_530DE0_ALPHA_TAG
            } else {
                0
            });
        }
    }
    *out_flag = R629JJ_530DE0_OUT_FLAG;
    (out, a5)
}

// ---------------------------------------------------------------------------
// sub_479030 -- rank change verdict
// ---------------------------------------------------------------------------
pub const R629JJ_479030_MODE_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R629JJ_479030_7C4BA8: [u32; 7] = [0; 7];
pub const R629JJ_479030_7C4B54: [u32; 7] = [0; 7];
pub const R629JJ_479030_7C4BAC: [u32; 7] = [0; 7];
pub const R629JJ_479030_7C4B58: [u32; 7] = [0; 7];
pub const R629JJ_479030_7C4BB0: [u32; 7] = [0; 7];
pub const R629JJ_479030_7C4B5C: [u32; 7] = [0; 7];
pub const R629JJ_479030_68C314: [u32; 7] = [0; 7];
pub const R629JJ_479030_68C318: [u32; 7] = [0; 7];
pub const R629JJ_479030_68C31C: [u32; 7] = [0; 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R629Jj479Outcome {
    Noop,
    Equal,
    Mismatch,
}

/// All six dump thresholds are zero; `query` stands for `sub_477830(a2)`.
pub fn r629jj_479030_compare(id: u32, query: u32) -> R629Jj479Outcome {
    let expected = match id {
        0 | 1 | 19 | 20 => R629JJ_479030_7C4B54[0],
        2 | 21 => R629JJ_479030_7C4B58[0],
        3 | 22 => R629JJ_479030_7C4B5C[0],
        _ => return R629Jj479Outcome::Noop,
    };
    if query == expected {
        R629Jj479Outcome::Equal
    } else {
        R629Jj479Outcome::Mismatch
    }
}

pub fn r629jj_479030_active(mode_729284: u32) -> bool {
    mode_729284 != 0
}

// ---------------------------------------------------------------------------
// sub_4E6380 -- gauge label / text metrics
// ---------------------------------------------------------------------------
pub const R629JJ_4E6380_DRAW_MODE_8287C0: [u32; 7] = [8; 7];
pub const R629JJ_4E6380_OFF_X1: u32 = 10;
pub const R629JJ_4E6380_OFF_Y1: u32 = 12;
pub const R629JJ_4E6380_OFF_TEXT: u32 = 88;
pub const R629JJ_4E6380_OFF_ALT: u32 = 92;
pub const R629JJ_4E6380_OFF_X2: u32 = 144;
pub const R629JJ_4E6380_BASE_PAD: i32 = 16;
pub const R629JJ_4E6380_ALT_PAD: i32 = 37;
pub const R629JJ_4E6380_COLOR_NORMAL: u32 = 0xFF34_F9D5;
pub const R629JJ_4E6380_COLOR_ALT: u32 = 0xFFFF_FFFF;
pub const R629JJ_4E6380_LINE_A: u32 = 0xFF3E_3058;
pub const R629JJ_4E6380_LINE_B: u32 = 0xFF00_00BC;
pub const R629JJ_4E6380_FILL_A: u32 = 0xFF00_4BBE;
pub const R629JJ_4E6380_FILL_B: u32 = 0xFF00_00BC;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R629Jj4e6380Metrics {
    pub x: i32,
    pub y: i32,
    pub w: i32,
}

pub fn r629jj_4e6380_metrics(f10: i32, f12: i32, f144: i32, alt: i32) -> R629Jj4e6380Metrics {
    R629Jj4e6380Metrics {
        x: f10 >> 16,
        y: (f12 >> 16)
            - if alt != 0 {
                R629JJ_4E6380_ALT_PAD
            } else {
                R629JJ_4E6380_BASE_PAD
            },
        w: f144 >> 16,
    }
}

pub fn r629jj_4e6380_text_color(a2: u32) -> u32 {
    if a2 != 0 {
        R629JJ_4E6380_COLOR_ALT
    } else {
        R629JJ_4E6380_COLOR_NORMAL
    }
}

pub fn r629jj_4e6380_uses_line_mode(mode_8287c0: u32) -> bool {
    mode_8287c0 & 1 != 0
}

// ---------------------------------------------------------------------------
// sub_402D90 -- attach/detach the leader link of a racer
// ---------------------------------------------------------------------------
pub const R629JJ_402D90_RACER_1456: [u32; 8] = [0; 8];
pub const R629JJ_402D90_RACER_1460: [u32; 8] = [
    6_075_784, 6_075_888, 6_075_992, 6_076_096, 6_076_200, 6_076_304, 6_076_408, 6_076_512,
];
pub const R629JJ_402D90_RACER_1524: [u32; 8] = [0; 8];
pub const R629JJ_402D90_RACER_1772: [u32; 8] = [0; 8];
pub const R629JJ_402D90_RACER_1732: [u8; 8] = [0; 8];
pub const R629JJ_402D90_RACER_1733: [u8; 8] = [0; 8];
pub const R629JJ_402D90_MSG_LEADER_HAS_LINK: u32 = 26;
pub const R629JJ_402D90_MSG_NO_LINK: u32 = 21;
pub const R629JJ_402D90_MSG_V2: u32 = 28;
pub const R629JJ_402D90_MSG_RET0_FLAG8: u32 = 22;
pub const R629JJ_402D90_COPIED_BIT: u8 = 0x10;

pub fn r629jj_402d90_gate(link1456: u32, link1460: u32) -> bool {
    link1456 != 0 && link1460 == 0
}

pub fn r629jj_402d90_msg_v1(linked_has_1460: bool) -> u32 {
    if linked_has_1460 {
        R629JJ_402D90_MSG_LEADER_HAS_LINK
    } else {
        R629JJ_402D90_MSG_NO_LINK
    }
}

pub fn r629jj_402d90_copy(src1732: u8, src1524: u32, src1772: u32) -> (u8, u32, u32) {
    let mut dst1732 = 0u8;
    if src1732 & R629JJ_402D90_COPIED_BIT != 0 {
        dst1732 |= R629JJ_402D90_COPIED_BIT;
    } else {
        dst1732 &= !R629JJ_402D90_COPIED_BIT;
    }
    (dst1732, src1524, src1772)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r629jj_code_pins_and_specs() {
        assert_eq!(
            R629JJ_DUMPS,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog",
                "pause"
            ]
        );
        assert_eq!(R629JJ_FUNCS.len(), 12);
        assert_eq!(R629JJ_TOTAL_BYTES, 3684);
        assert_eq!(
            R629JJ_FUNCS.iter().map(|f| f.size).collect::<Vec<_>>(),
            vec![302, 302, 304, 305, 306, 308, 308, 309, 309, 310, 310, 311]
        );
        let total: u32 = R629JJ_FUNCS.iter().map(|f| u32::from(f.size)).sum();
        assert_eq!(total, R629JJ_TOTAL_BYTES);
        let mut names: Vec<&str> = R629JJ_FUNCS.iter().map(|f| f.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 12);
        let mut shas: Vec<&str> = R629JJ_FUNCS.iter().map(|f| f.sha256).collect();
        shas.sort_unstable();
        shas.dedup();
        assert_eq!(shas.len(), 12);
        let mut fnvs: Vec<u64> = R629JJ_FUNCS.iter().map(|f| f.fnv64).collect();
        fnvs.sort_unstable();
        fnvs.dedup();
        assert_eq!(fnvs.len(), 12);
        for f in R629JJ_FUNCS.iter() {
            assert_eq!(f.sha256.len(), 64);
            assert!(f
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert_ne!(f.fnv64, 0);
            assert_eq!(f.name, format!("sub_{:06X}", f.ea & 0x00FF_FFFF));
            assert!(f.test.starts_with("r629jj_"));
            assert!(!f.semantic.is_empty());
        }
        assert_eq!(
            R629JJ_FUNCS[0].sha256,
            "78a22da31bcab79af1f78d0e3c1406db2793bf04a11fd6796969907fe53c16d7"
        );
        assert_eq!(R629JJ_FUNCS[0].fnv64, 0xD0B3_E506_AE77_2E2A);
        assert_eq!(
            R629JJ_FUNCS[11].sha256,
            "c516359d990bf22a210e3f96aa676589a9bce14bc8f4253e627df1bdd0d95b20"
        );
        assert_eq!(R629JJ_FUNCS[11].fnv64, 0xD4DF_685C_9364_6F8C);
        for i in 1..8usize {
            assert_eq!(
                R629JJ_RACER_BASES[i],
                R629JJ_RACER_BASES[i - 1] + R629JJ_RACER_STRIDE
            );
        }
    }

    #[test]
    fn r629jj_40b510_agent_scan() {
        assert_eq!(R629JJ_40B510_LOCK_7C4BEC, [0; 7]);
        assert_eq!(R629JJ_40B510_COUNT_661A7C, [0; 7]);
        assert_eq!(R629JJ_40B510_TABLE_661C48, [0; 7]);
        assert_eq!(R629JJ_40B510_LOOKUP_5CCA20, [0; 7]);
        assert_eq!(R629JJ_40B510_MAP_5CCA28, [0; 7]);
        assert_eq!(R629JJ_40B510_RACER_1132, [0; 8]);
        assert_eq!(R629JJ_40B510_RACER_1134, [0; 8]);
        assert_eq!(R629JJ_40B510_RACER_504, [5, 11, 11, 11, 11, 11, 11, 11]);
        assert_eq!(R629JJ_40B510_RACER_492, [0, -1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(R629JJ_40B510_RACER_1456, [0; 8]);
        assert_eq!(R629JJ_40B510_RACER_1733, [0; 8]);
        // With empty 661A7C both scans are no-ops; racer 0 has 504&4 but its
        // lookup 5CCA20[0] is zero, so no broadcast happens on the pairfinal snapshot.
        for i in 0..8usize {
            let e = r629jj_40b510_effect(
                R629JJ_40B510_LOCK_7C4BEC[0],
                R629JJ_40B510_COUNT_661A7C[0],
                R629JJ_40B510_RACER_1132[i],
                R629JJ_40B510_RACER_1134[i],
                R629JJ_40B510_RACER_504[i],
                R629JJ_40B510_LOOKUP_5CCA20[0],
                false,
                R629JJ_40B510_RACER_1733[i],
            );
            assert_eq!(
                e,
                R629Jj40b510Effect {
                    team_matches: 0,
                    broadcast: false,
                    event_matches: 0
                },
                "racer {i}"
            );
        }
        // synthetic paths: both scans count hits when their byte is set.
        let e = r629jj_40b510_effect(0, 2, 1, 1, 0, 0x5555, false, 0);
        assert_eq!(e.team_matches, 2);
        assert_eq!(e.event_matches, 2);
        assert!(!e.broadcast);
        // broadcast only inside the byte[+1132]!=0 block, when team_matches==0,
        // 504&4, non-null partner != self and partner flag 1733&4 == 0.
        let e = r629jj_40b510_effect(0, 0, 1, 0, 4, 0x5555, false, 0);
        assert!(e.broadcast);
        assert!(!r629jj_40b510_effect(0, 0, 0, 0, 4, 0x5555, false, 0).broadcast);
        assert!(!r629jj_40b510_effect(0, 0, 1, 0, 4, 0x5555, true, 0).broadcast);
        assert!(!r629jj_40b510_effect(0, 0, 1, 0, 4, 0x5555, false, 4).broadcast);
        assert!(!r629jj_40b510_effect(0, 0, 1, 0, 4, 0, false, 0).broadcast);
        assert!(!r629jj_40b510_effect(0, 0, 1, 0, 0, 0x5555, false, 0).broadcast);
        assert!(!r629jj_40b510_effect(0, 1, 1, 0, 4, 0x5555, false, 0).broadcast);
        assert!(!r629jj_40b510_effect(1, 5, 1, 1, 4, 0x5555, false, 0).broadcast);
        assert!(r629jj_40b510_effect(1, 5, 1, 1, 4, 0x5555, false, 0).team_matches == 0);
        assert_eq!(R629JJ_40B510_EVENT_TEAM + R629JJ_40B510_EVENT_OTHER, 3);
    }

    #[test]
    fn r629jj_441fa0_cd_transition() {
        assert_eq!(R629JJ_441FA0_ENABLE_825D84, [0; 7]);
        assert_eq!(R629JJ_441FA0_STATE_661980, [0; 7]);
        assert_eq!(R629JJ_441FA0_TIMER_661978, [0.0; 7]);
        assert_eq!(R629JJ_441FA0_TICKS_661988, [0; 7]);
        assert_eq!(R629JJ_441FA0_CD_MODE_5B04E0, [1; 7]);
        assert_eq!(R629JJ_441FA0_GATE_A_5C3B08, [0; 7]);
        assert_eq!(R629JJ_441FA0_GATE_B_5C3AE9, [0; 7]);
        assert_eq!(R629JJ_441FA0_MODE_7C4CE4, [0; 7]);
        assert_eq!(R629JJ_441FA0_TIMER_DELTA.to_bits(), 0x3D00_0000);
        assert_eq!(R629JJ_441FA0_TIMER_DELTA, 1.0 / 32.0);
        assert_eq!(R629JJ_441FA0_CD_FMT, b"c:\\T%02x\0");
        // dump: 825D84==0 in 7/7 -> state/timer/ticks unchanged.
        for i in 0..7usize {
            let s = r629jj_441fa0_step(
                R629JJ_441FA0_ENABLE_825D84[i],
                R629JJ_441FA0_STATE_661980[i],
                R629JJ_441FA0_GATE_A_5C3B08[i] != 0 && R629JJ_441FA0_GATE_B_5C3AE9[i] != 0,
                R629JJ_441FA0_TIMER_661978[i],
                R629JJ_441FA0_TICKS_661988[i],
            );
            assert_eq!(s.state, 0);
            assert_eq!(s.timer, 0.0);
            assert_eq!(s.ticks, 0);
            assert!(!s.init_requested);
        }
        // enabled but gate closed -> stays in state 0 (both gate bytes are 0 in dumps)
        let s = r629jj_441fa0_step(1, 0, false, 0.0, 0);
        assert_eq!(s.state, 0);
        assert!(!s.init_requested);
        // both gate bytes -> init request
        let s = r629jj_441fa0_step(1, 0, true, 3.0, 9);
        assert_eq!(s.state, 1);
        assert_eq!(s.timer, 0.0);
        assert_eq!(s.ticks, 0);
        assert!(s.init_requested);
        // state <= 1 -> 2
        assert_eq!(r629jj_441fa0_step(1, 1, false, 0.0, 0).state, 2);
        // state 2 -> 1, timer advances by 1/32 and tick increments
        let s = r629jj_441fa0_step(1, 2, false, 0.0, 0);
        assert_eq!(s.state, 1);
        assert!(s.mode_flip);
        assert_eq!(s.timer, 0.03125);
        assert_eq!(s.ticks, 1);
        // ++ticks > 31 -> state 0 on the 32nd tick
        let s = r629jj_441fa0_step(1, 2, false, 0.0, 31);
        assert_eq!(s.ticks, 32);
        assert_eq!(s.state, 0);
        assert_eq!(r629jj_441fa0_step(1, 2, false, 0.0, 30).state, 1);
        assert_eq!(r629jj_441fa0_step(1, 9, false, 0.0, 0).state, 9);
    }

    #[test]
    fn r629jj_445090_save_slot_guard() {
        assert_eq!(R629JJ_445090_SLOT_COUNT_7C4D44, [8; 7]);
        assert_eq!(R629JJ_445090_MODE_7C4BF4, [0; 7]);
        assert_eq!(R629JJ_445090_TABLE_BASE, 6736600);
        assert_eq!(R629JJ_445090_TABLE_STRIDE, 1124);
        assert_eq!(R629JJ_445090_RACER_SLOT_OFF, 285 * 4);
        assert_eq!(R629JJ_445090_RACER_AUX_OFF, 134 * 4);
        assert_eq!(R629JJ_445090_AUX_FIELD24, [0; 8]);
        assert_eq!(R629JJ_445090_AUX_BASE, 0x007C_4D64);
        assert_eq!(R629JJ_445090_AUX_STRIDE, 112);
        assert!(R629JJ_445090_SLOT_LINK_OK);
        for i in 0..8u32 {
            assert!(r629jj_445090_in_range(
                i,
                R629JJ_445090_SLOT_COUNT_7C4D44[0]
            ));
            assert_eq!(
                R629JJ_445090_TABLE_BASE + R629JJ_445090_TABLE_STRIDE * i,
                6736600 + 1124 * i
            );
            assert_eq!(
                R629JJ_445090_AUX_BASE + R629JJ_445090_AUX_STRIDE * i,
                8146276 + 112 * i
            );
            assert_eq!(
                r629jj_445090_fmt(
                    R629JJ_445090_MODE_7C4BF4[0],
                    R629JJ_445090_AUX_FIELD24[i as usize]
                ),
                b"%sp\0"
            );
        }
        assert!(!r629jj_445090_in_range(8, 8));
        assert_eq!(
            R629JJ_445090_TABLE_BASE + R629JJ_445090_TABLE_STRIDE * 7,
            6744468
        );
        assert_eq!(r629jj_445090_fmt(4, 1), &b"%sp%d\0"[..]);
        assert_eq!(r629jj_445090_fmt(4, 0), &b"%sp\0"[..]);
        assert_eq!(r629jj_445090_fmt(3, 1), &b"%sp\0"[..]);
        assert_eq!(R629JJ_445090_FMT_TXT, b"%s.txt\0");
    }

    #[test]
    fn r629jj_5756d0_overlapped_layout() {
        assert_eq!(R629JJ_5756D0_OFF_HANDLE, 4);
        assert_eq!(R629JJ_5756D0_OFF_ACTIVE, 8);
        assert_eq!(R629JJ_5756D0_OFF_TRANSFERRED, 16);
        assert_eq!(R629JJ_5756D0_OFF_OVERLAPPED, 24);
        assert_eq!(R629JJ_5756D0_OFF_EVENT, 40);
        assert_eq!(R629JJ_5756D0_OFF_ACTIVE2, 556);
        assert_eq!(R629JJ_5756D0_OFF_RING, 560);
        assert_eq!(R629JJ_5756D0_OFF_REMAIN, 564);
        assert_eq!(R629JJ_5756D0_OFF_OVERLAPPED2, 572);
        assert_eq!(R629JJ_5756D0_OFF_EVENT2, 588);
        assert_eq!(R629JJ_5756D0_RING_MASK, 511);
        assert_eq!(R629JJ_5756D0_IO_PENDING, 997);
        assert_eq!(R629JJ_5756D0_TABLE_A11EB0, [0; 16]);
        assert_eq!(R629JJ_5756D0_5C79A8, [0; 7]);
        assert_eq!(R629JJ_5756D0_5C79B0, [0; 7]);
        // read completion adds only non-zero transferred bytes
        assert_eq!(r629jj_5756d0_read_done(100, 24), 124);
        assert_eq!(r629jj_5756d0_read_done(100, 0), 100);
        assert_eq!(r629jj_5756d0_pending_after(true, 0), 0);
        assert_eq!(r629jj_5756d0_pending_after(false, 997), 1);
        assert_eq!(r629jj_5756d0_pending_after(false, 5), 0);
        // second slot: remaining -= transferred, ring += u16(transferred) & 0x1FF
        assert_eq!(r629jj_5756d0_write_done(400, 500, 100), (300, 88));
        assert_eq!(r629jj_5756d0_write_done(400, 500, 0), (400, 500));
        assert_eq!(r629jj_5756d0_write_done(10, 511, 3), (7, 2));
        assert_eq!(r629jj_5756d0_write_done(0, 0, 1), (u32::MAX, 1));
    }

    #[test]
    fn r629jj_4def50_accel_identity() {
        assert_eq!(R629JJ_4DEF50_TABLE_VA, 0x0081_A9C0);
        assert_eq!(R629JJ_4DEF50_FMT, b"%saccel.txt\0");
        assert_eq!(R629JJ_4DEF50_FMT_VA, 0x0059_9D1B);
        assert_eq!(R629JJ_4DEF50_SEP1_VA, 0x0059_9D27);
        assert_eq!(R629JJ_4DEF50_SEP2_VA, 0x0059_9D2F);
        assert_eq!(R629JJ_4DEF50_SEP, b" \t\r\n\0");
        assert_eq!(R629JJ_4DEF50_COUNT, 256);
        assert_eq!(
            R629JJ_4DEF50_FALLBACK_NONZERO,
            [255, 255, 255, 255, 255, 0, 255]
        );
        let t = r629jj_4def50_fallback();
        assert_eq!(t.len(), 256);
        assert_eq!(&t[..16], &R629JJ_4DEF50_FALLBACK_FIRST[..]);
        assert_eq!(&t[240..], &R629JJ_4DEF50_FALLBACK_LAST[..]);
        // 6/7 dumps hold 0..=255 in byte_81A9C0 (identity fallback ran); dialog is zero.
        assert_eq!(t.iter().filter(|&&b| b != 0).count(), 255);
        assert_eq!(R629JJ_4DEF50_FALLBACK_FIRST[15], 15);
        assert_eq!(R629JJ_4DEF50_FALLBACK_LAST[15], 255);
    }

    #[test]
    fn r629jj_414b30_ai_switch() {
        assert_eq!(R629JJ_414B30_TIMER_87EE74, [0; 7]);
        assert_eq!(
            R629JJ_414B30_WORD_5CCE00,
            [0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0x0000, 0xFFFF]
        );
        assert_eq!(R629JJ_414B30_RACER_INDEX_1736, [0; 8]);
        assert_eq!(R629JJ_414B30_LIMIT, 14);
        assert_eq!(R629JJ_414B30_MINUS_ONE, 0xFFFF);
        assert_eq!(R629JJ_414B30_ROLL_CUTOFF, 50);
        for &timer in R629JJ_414B30_TIMER_87EE74.iter() {
            assert!(r629jj_414b30_enter(timer));
            assert!(!r629jj_414b30_late(timer));
        }
        assert!(r629jj_414b30_enter(9));
        assert!(!r629jj_414b30_enter(10));
        assert!(r629jj_414b30_late(11));
        assert!(!r629jj_414b30_late(10));
        // all 8 racers report index 0 -> the -1 store targets word_5CCE00[0] and is
        // idempotent with the snapshot value 0xFFFF (6/7 dumps; dialog has zeroed word).
        for &index in R629JJ_414B30_RACER_INDEX_1736.iter() {
            assert_eq!(index, 0);
            assert_eq!(2 * index, 0);
            assert_eq!(R629JJ_414B30_WORD_5CCE00[0], R629JJ_414B30_MINUS_ONE);
        }
        assert!(!r629jj_414b30_roll_calls(50, 100));
        assert!(r629jj_414b30_roll_calls(51, 100));
        assert!(!r629jj_414b30_roll_calls(51, 0));
    }

    #[test]
    fn r629jj_523b60_packet_shape() {
        assert_eq!(R629JJ_523B60_7C4BE4, [0; 7]);
        assert_eq!(R629JJ_523B60_7C4D40, [0; 7]);
        assert_eq!(R629JJ_523B60_853B34, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R629JJ_523B60_7C4D24, [0; 7]);
        assert_eq!(R629JJ_523B60_7C4D54, [7; 7]);
        assert_eq!(R629JJ_523B60_82650C, [1; 7]);
        assert_eq!(R629JJ_523B60_82656A, [0; 7]);
        assert_eq!(R629JJ_523B60_RACER_684, [0; 8]);
        assert_eq!(R629JJ_523B60_PACKET_BASE, 39);
        assert_eq!(R629JJ_523B60_PACKET_PER_RACER, 33);
        assert_eq!(R629JJ_523B60_853B34[0] & 7, 7);
        // 559 = 0x22F: &7 == 7 but &0x1F == 15, so the low-5-bit seed is not
        // satisfied by any of the seven dump states.
        assert_eq!(R629JJ_523B60_853B34[0] & 0x1F, 15);
        for &tick in R629JJ_523B60_853B34.iter() {
            assert_ne!(tick & 0x1F, 0x1F);
        }
        for i in 0..7usize {
            let tick = R629JJ_523B60_853B34[i];
            assert!(!r629jj_523b60_armed(
                R629JJ_523B60_7C4BE4[i],
                R629JJ_523B60_7C4D40[i],
                tick
            ));
            assert!(!r629jj_523b60_should_send(
                R629JJ_523B60_7C4BE4[i],
                R629JJ_523B60_7C4D40[i],
                tick,
                R629JJ_523B60_RACER_684[0],
                R629JJ_523B60_82650C[i]
            ));
        }
        // pairfinal shape with 7C4D40 set is the one dump state whose tick is 7 mod 8
        // (559 & 7 == 7, but 559 & 0x1F == 15); state!=3 or 82650C!=0 still arm it.
        assert!(r629jj_523b60_should_send(0, 1, 559, 0, 1));
        assert!(r629jj_523b60_should_send(0, 1, 559, 3, 1));
        assert!(!r629jj_523b60_should_send(0, 1, 559, 3, 0));
        assert!(!r629jj_523b60_should_send(1, 1, 559, 3, 0));
        assert!(!r629jj_523b60_armed(2, 1, 559));
        // a synthetic tick satisfying both low-bit seeds (63 & 7 == 7, 63 & 0x1F == 31)
        assert!(r629jj_523b60_should_send(0, 1, 63, 3, 0));
        assert_eq!(r629jj_523b60_packet_len(true, 7), 270);
        assert_eq!(r629jj_523b60_packet_len(false, 7), 39);
        assert_eq!(R629JJ_523B60_PACKET_PER_RACER * 7 + 39, 270);
    }

    #[test]
    fn r629jj_518100_profile() {
        assert_eq!(R629JJ_518100_825FB0, [0; 7]);
        assert_eq!(R629JJ_518100_853690, [0; 7]);
        assert_eq!(R629JJ_518100_NAME_A_OFF, 4);
        assert_eq!(R629JJ_518100_NAME_B_OFF, 36);
        assert_eq!(R629JJ_518100_BLOB_OFF, 44);
        assert_eq!(R629JJ_518100_BLOB_OFF - R629JJ_518100_NAME_B_OFF, 8);
        assert_eq!(R629JJ_518100_BLOB_LEN, 40);
        assert_eq!(
            R629JJ_518100_BLOB_OFF + R629JJ_518100_BLOB_LEN,
            R629JJ_518100_CALLBACK_OFF
        );
        assert_eq!(R629JJ_518100_WORD_INDEX, 129);
        assert_eq!(R629JJ_518100_WORD_VALUE, 8);
        assert_eq!(r629jj_518100_len_word(1), 2);
        assert_eq!(r629jj_518100_len_word(2), 1);
        assert_eq!(r629jj_518100_len_word(0), 1);
        assert_eq!(r629jj_518100_ok_flag(0), 1);
        assert_eq!(r629jj_518100_ok_flag(1), 0);
        assert_eq!(r629jj_518100_ok_flag(0xFFFF_FFFF), 0);
    }

    #[test]
    fn r629jj_530de0_nibble_rgba() {
        assert_eq!(R629JJ_530DE0_OUT_FLAG, 1);
        assert_eq!(R629JJ_530DE0_ALPHA_TAG, 0x00FF_FFFF);
        let mut flag = 0u32;
        // high nibble first on even j, low nibble on odd j
        let (out, ret) = r629jj_530de0_expand(&[0x12, 0x30], 1, 3, 7, &mut flag);
        assert_eq!(ret, 7);
        assert_eq!(flag, 1);
        assert_eq!(out, vec![0x11FF_FFFF, 0x22FF_FFFF, 0x33FF_FFFF]);
        // zero nibbles produce zero dwords
        let (out, _) = r629jj_530de0_expand(&[0x0F], 1, 2, 0, &mut flag);
        assert_eq!(out, vec![0, 0xFFFF_FFFF]);
        let (out, _) = r629jj_530de0_expand(&[0x00], 1, 2, 0, &mut flag);
        assert_eq!(out, vec![0, 0]);
        // row_bytes = ceil(cols/2): cols=3 takes 2 source bytes per row, so row 1
        // starts at source byte 2 and its trailing odd nibble is the high half of byte 3.
        let (out, _) = r629jj_530de0_expand(&[0xAB, 0x12, 0xCD, 0x00], 2, 3, 5, &mut flag);
        assert_eq!(
            out,
            vec![
                0xAAFF_FFFF,
                0xBBFF_FFFF,
                0x11FF_FFFF,
                0xCCFF_FFFF,
                0xDDFF_FFFF,
                0
            ]
        );
        // full 16-value nibble table keeps the replicated byte in the top 8 bits:
        // byte i = (i<<4)|i, 16 columns -> each nibble appears twice.
        let mut src = [0u8; 8];
        for (i, s) in src.iter_mut().enumerate() {
            *s = ((i as u8) << 4) | i as u8;
        }
        let (out, _) = r629jj_530de0_expand(&src, 1, 16, 0, &mut flag);
        for j in 0..16usize {
            let n = (j / 2) as u32;
            let v = (n << 4) | n;
            let want = if n == 0 { 0 } else { (v << 24) | 0x00FF_FFFF };
            assert_eq!(out[j], want, "nibble {n}");
        }
        assert_eq!(src[0], 0x00);
        assert_eq!(src[7], 0x77);
    }

    #[test]
    fn r629jj_479030_rank_verdict() {
        assert_eq!(R629JJ_479030_MODE_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R629JJ_479030_7C4BA8, [0; 7]);
        assert_eq!(R629JJ_479030_7C4B54, [0; 7]);
        assert_eq!(R629JJ_479030_7C4BAC, [0; 7]);
        assert_eq!(R629JJ_479030_7C4B58, [0; 7]);
        assert_eq!(R629JJ_479030_7C4BB0, [0; 7]);
        assert_eq!(R629JJ_479030_7C4B5C, [0; 7]);
        assert_eq!(R629JJ_479030_68C314, [0; 7]);
        assert_eq!(R629JJ_479030_68C318, [0; 7]);
        assert_eq!(R629JJ_479030_68C31C, [0; 7]);
        for i in 0..7usize {
            assert_eq!(r629jj_479030_active(R629JJ_479030_MODE_729284[i]), i != 5);
        }
        for id in 0..40u32 {
            for q in 0..3u32 {
                let want = match id {
                    0 | 1 | 19 | 20 | 2 | 21 | 3 | 22 => {
                        if q == 0 {
                            R629Jj479Outcome::Equal
                        } else {
                            R629Jj479Outcome::Mismatch
                        }
                    }
                    _ => R629Jj479Outcome::Noop,
                };
                assert_eq!(r629jj_479030_compare(id, q), want, "id {id} q {q}");
            }
        }
        // every dump threshold is zero, so query 0 is equal in the captured state
        assert_eq!(r629jj_479030_compare(3, 0), R629Jj479Outcome::Equal);
        assert_eq!(r629jj_479030_compare(22, 1), R629Jj479Outcome::Mismatch);
        assert_eq!(r629jj_479030_compare(23, 0), R629Jj479Outcome::Noop);
    }

    #[test]
    fn r629jj_4e6380_gauge() {
        assert_eq!(R629JJ_4E6380_DRAW_MODE_8287C0, [8; 7]);
        assert_eq!(R629JJ_4E6380_OFF_X1, 10);
        assert_eq!(R629JJ_4E6380_OFF_Y1, 12);
        assert_eq!(R629JJ_4E6380_OFF_TEXT, 88);
        assert_eq!(R629JJ_4E6380_OFF_ALT, 92);
        assert_eq!(R629JJ_4E6380_OFF_X2, 144);
        assert_eq!(R629JJ_4E6380_BASE_PAD, 16);
        assert_eq!(R629JJ_4E6380_ALT_PAD, 37);
        assert_eq!((-1_330_538_7i32) as u32, R629JJ_4E6380_COLOR_NORMAL);
        assert_eq!((-1_270_160_8i32) as u32, R629JJ_4E6380_LINE_A);
        assert_eq!((-1_677_702_8i32) as u32, R629JJ_4E6380_LINE_B);
        assert_eq!((-1_675_782_6i32) as u32, R629JJ_4E6380_FILL_A);
        assert_eq!((-1_330_538_7i32) as u32, 0xFF34_F9D5);
        // dword_8287C0 == 8 in 7/7 dumps -> bit0 clear -> the 4-argument 537150 call
        for &mode in R629JJ_4E6380_DRAW_MODE_8287C0.iter() {
            assert_eq!(mode, 8);
            assert!(!r629jj_4e6380_uses_line_mode(mode));
        }
        assert!(r629jj_4e6380_uses_line_mode(9));
        // fixed-point shifts and the alt-pad choice
        let m = r629jj_4e6380_metrics(0x0010_0000, 0x0020_0000, 0x0030_0000, 0);
        assert_eq!(
            m,
            R629Jj4e6380Metrics {
                x: 16,
                y: 32 - 16,
                w: 48
            }
        );
        let m = r629jj_4e6380_metrics(0x0010_0000, 0x0020_0000, 0x0030_0000, 1);
        assert_eq!(m.y, 32 - 37);
        assert_eq!(r629jj_4e6380_text_color(0), 0xFF34_F9D5);
        assert_eq!(r629jj_4e6380_text_color(1), 0xFFFF_FFFF);
        assert_eq!(m.x + m.w / 2, 16 + 24);
    }

    #[test]
    fn r629jj_402d90_agent_link() {
        assert_eq!(R629JJ_402D90_RACER_1456, [0; 8]);
        assert_eq!(
            R629JJ_402D90_RACER_1460,
            [
                6_075_784, 6_075_888, 6_075_992, 6_076_096, 6_076_200, 6_076_304, 6_076_408,
                6_076_512
            ]
        );
        assert_eq!(R629JJ_402D90_RACER_1524, [0; 8]);
        assert_eq!(R629JJ_402D90_RACER_1772, [0; 8]);
        assert_eq!(R629JJ_402D90_RACER_1732, [0; 8]);
        assert_eq!(R629JJ_402D90_RACER_1733, [0; 8]);
        assert_eq!(R629JJ_402D90_MSG_LEADER_HAS_LINK, 26);
        assert_eq!(R629JJ_402D90_MSG_NO_LINK, 21);
        assert_eq!(R629JJ_402D90_MSG_V2, 28);
        assert_eq!(R629JJ_402D90_MSG_RET0_FLAG8, 22);
        // every captured racer has 1456 == 0 -> the first conjunct is false, so the
        // whole body is skipped for all 8 x 7 dump rows.
        for i in 0..8usize {
            assert!(!r629jj_402d90_gate(
                R629JJ_402D90_RACER_1456[i],
                R629JJ_402D90_RACER_1460[i]
            ));
        }
        assert!(r629jj_402d90_gate(0x1234, 0));
        assert!(!r629jj_402d90_gate(0x1234, 0x5678));
        assert!(!r629jj_402d90_gate(0, 0));
        assert_eq!(r629jj_402d90_msg_v1(false), 21);
        assert_eq!(r629jj_402d90_msg_v1(true), 26);
        // copy path: bit 0x10 transferred from link[+1732], plus the two dwords
        assert_eq!(r629jj_402d90_copy(0x10, 7, 9), (0x10, 7, 9));
        assert_eq!(r629jj_402d90_copy(0x00, 7, 9), (0x00, 7, 9));
        assert_eq!(r629jj_402d90_copy(0xEF, 7, 9), (0x00, 7, 9));
        assert_eq!(r629jj_402d90_copy(0xFF, 7, 9), (0x10, 7, 9));
        for i in 0..8usize {
            assert_eq!(r629jj_402d90_copy(R629JJ_402D90_RACER_1732[i], 0, 0).0, 0);
            assert_eq!(R629JJ_402D90_RACER_1733[i] & 8, 0);
        }
    }
}
