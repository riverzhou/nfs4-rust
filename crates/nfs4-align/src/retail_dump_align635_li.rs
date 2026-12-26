//! Round 635 Batch LI -- dump-numeric alignment of 10 T2 functions (2096..2270 B).
//!
//! Evidence is limited to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! state extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! Eight of the ten code ranges are byte-identical in 7/7 dumps.  `sub_4D1C80` and
//! `sub_50CE40` differ in exactly two bytes (`0x4D24AB..AC` / `0x50D15B..5C`) inside the
//! pinned range; masking that 2-byte slot makes all seven copies identical
//! (`R635LI_SLOTS`).  `R635LI_OBS` holds the observed value in each of the seven dumps,
//! in `R635LI_DUMPS` order; the constant tables and tests below are table-driven over them.

#![allow(dead_code)]

pub const R635LI_DUMPS: [&str; 7] = crate::common::DUMPS;

#[derive(Clone, Copy, Debug)]
pub struct R635LiFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    /// Full range sha256 for uniform functions; slot-masked sha256 otherwise.
    pub sha256: &'static str,
    pub fnv64: u64,
    /// True when the full range hash is not identical in all seven dumps.
    pub masked: bool,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R635LI_FUNCS: [R635LiFn; 10] = [
    R635LiFn {
        name: "sub_447980",
        ea: 0x00447980,
        size: 2096,
        sha256: "2b54ce843a162639269199774d9424004284015a1f074dc21024a50f27858b79",
        fnv64: 0x108BE94797C3F6C0,
        masked: false,
        semantic: "mode-word marker draw: word@+200 picks 7C4B4C (0xB/1 eq), 7C4BA0 (2 eq), Dyn (8 v>=5, 0xD v==72B830, 0xC v==68BFD4) else 0; 546C50/547340/547410 matrix scaled by obj+80; second pass RGB^0x80 and y-radius/2; 446AE0 3D transform when +204!=0",
        test: "r635li_447980_marker_test",
    },
    R635LiFn {
        name: "sub_4D1C80",
        ea: 0x004D1C80,
        size: 2106,
        sha256: "a8fe0e8806e617ad6b0c3669e8bee8ce8eec6d3296105dc7a59fb663a4626ba2",
        fnv64: 0xDD2DDD818FAE0FCD,
        masked: true,
        semantic: "opponent marker/nameplate HUD: kind 661968[car+4] 1/3/2, 7C4CF4 swaps 2/3; 546FE0*5BA2FC camera matrix, car+990 negated, 1/77 scale; 7CBAD0+284 rows via strstr; ORM/OLM gates v45/v46; alpha 127, 255-v; fade (1-x)*v*0.5; rpm -60*car[281]",
        test: "r635li_4d1c80_flags_test",
    },
    R635LiFn {
        name: "sub_499C20",
        ea: 0x00499C20,
        size: 2113,
        sha256: "cde987f1ce2987bb26a3cbe1ee725706af9dd5b21bf5f4bda2e6a5de07d1594c",
        fnv64: 0xEFE14448D3B16A11,
        masked: false,
        semantic: "results sheet control binding: 52C380->72AF20; 47EE80 names (PG Speech, Track and Laps, HP/Records/Race summary/Tournament/Copy/Performance Sheet, Toggle Sheets/Cascade), size 3x680, callbacks 49B540 etc; 7C4BF4 gates replay/ghost/tournament; bits |0x81, &0x7E, |1; 42*sel+7*lo / 49*sel+7*hi table index",
        test: "r635li_499c20_binding_test",
    },
    R635LiFn {
        name: "sub_49B540",
        ea: 0x0049B540,
        size: 2122,
        sha256: "aa77123ec38159fc30c9b104b1b4d44dd6339774bcb2cc32a9699760b3687a06",
        fnv64: 0xFF448C35E53E0C20,
        masked: false,
        semantic: "results sheet cell: widths 5,3,3,5,5,5; 7C3C10 mode 1 codes 45/70/100/72/77/75, mode 3 45/70/95/72/86, else 45/70/100/72/75; 2->5, 3->6, 4->30; type 7 map 1,2,3,4,5,7; blink 9E6D54%128<64; colours 0xFF004A96/0xFF1A7C6B/0xFF34F9D5",
        test: "r635li_49b540_cell_test",
    },
    R635LiFn {
        name: "sub_435BD0",
        ea: 0x00435BD0,
        size: 2141,
        sha256: "08d335c15684c705cc88edbc9c81ea9a8039609a95ba7b8ffa62540ddc0eac64",
        fnv64: 0xF0D7BC0A856E347A,
        masked: false,
        semantic: "proximity effect trigger: 661A60 cars via 661A88, gates +2316!=0, 504&0x40==0, byte4!=0; |+252-a1| link ok if <3 or >655B9C-2 or 4392D0; xz dist^2<=22500; 681DD8 mirror objects (+668, 496&1); per-channel max of 655BB4..BA onto 655BA8[i]+16..18",
        test: "r635li_435bd0_trigger_test",
    },
    R635LiFn {
        name: "sub_4CD930",
        ea: 0x004CD930,
        size: 2153,
        sha256: "a535027576397b354059d30ffed89fec658e097a621483d08999b043a0dac781",
        fnv64: 0xF21C06370F576C91,
        masked: false,
        semantic: "ambient particle update: 3 records 7C6010 stride 12 (7C8AB4 gate, grid (v+3000)/450+0.5 clamp 0..12, life 96..159, *0.125/*0.1); 30 records 7C5AE8 stride 11 (7C8ABC halved per pass, life 64..127, vel*67.5); 7C85A4/A8 += 2^-12/2^-9 wrap 1.0; 7C85E0/E4 window",
        test: "r635li_4cd930_particle_test",
    },
    R635LiFn {
        name: "sub_50CE40",
        ea: 0x0050CE40,
        size: 2159,
        sha256: "bc421d4d11631fa25d1d9b063f9936364364dde496621381a058925654b69390",
        fnv64: 0x6F10B9424977B031,
        masked: true,
        semantic: "skid/steer gauge: 4C69F0 9+3 floats *2^-16; 4E9830 metric vs 300*alpha gate, levels 25 / 50*alpha / 100*alpha -> glyph sets HLFW.. / MB.. / LB / TB; alpha 1.0 or 1.5 from car+504&0x10; slot 48*idx+16*7C3D2C; colours 0x7F7F7F7F, 0x8F,0x4F,0xFF,0x7F",
        test: "r635li_50ce40_gauge_test",
    },
    R635LiFn {
        name: "sub_4B9540",
        ea: 0x004B9540,
        size: 2198,
        sha256: "68fead8eb7471732472e30ac63029f3fc9b754158c51355ecb56f2c16bfdd6fc",
        fnv64: 0x9C32616493F7D938,
        masked: false,
        semantic: "menu list row: 5 off_5B9680 arrows via 538970; active 0xFF908080/0x444444, idle 0xFF34F9D5/0xFFFFFF, selected 0xFFFFFFFF; percent=-(0.5-p)*2*100 +-0.005; 100px bars, 0.0020833/0.0015625 anchors, baseline -14, y gap -4",
        test: "r635li_4b9540_arrows_test",
    },
    R635LiFn {
        name: "sub_529580",
        ea: 0x00529580,
        size: 2260,
        sha256: "67bb26f6a81cc6b1f21bd3b6e4ba2a1c930d1e03929197d5983139737d12bdfe",
        fnv64: 0x7E3CC00AA3189E3F,
        masked: false,
        semantic: "particle quad submit: 600 records x128 at 87F76C; pos 12/16/20 * 3x3 a2 + 56/60/64; size +0x24 * 5B0950/54; z>=1 and tex+0x64*5BF300[7C3D3C] > z; reciprocal 1/65536 guard; clip 16/8/4/1/2 vs 680F78..94; 4x192B verts, attrs +20; 115200 budget, (used+192n+31)&~31",
        test: "r635li_529580_quad_test",
    },
    R635LiFn {
        name: "sub_42D2E0",
        ea: 0x0042D2E0,
        size: 2270,
        sha256: "2f8e5d274b03949f8f79946c8c3cd7771555caf4cc96ccf6a436c2c40ea4f2d3",
        fnv64: 0x92CCBF42876FB3C4,
        masked: false,
        semantic: "race HUD gauge update: 5AEBF4 gate; full scale 10000 or 5625; gears clamp(8-(2*|v|>>4),3..8); fade 127*(v36-a2)/v36; throttle clamp((a3*a4)>>16,0..100); pulse +-30; gain clamp((v43*(v35+40))>>7)*v41>>7; feeds 54ADF0 7C3D04*(extra+25)*v42>>14; mode cases 7/12 vs 2/10/11/13",
        test: "r635li_42d2e0_gauge_test",
    },
];

/// A two-byte code slot whose value differs per dump (masked out of the canonical pin).
#[derive(Clone, Copy, Debug)]
pub struct R635LiSlot {
    pub name: &'static str,
    pub slot: u32,
    /// Little-endian u16 read at `slot` in `R635LI_DUMPS` order.
    pub bytes: [u16; 7],
    pub masked_sha256: &'static str,
    pub masked_fnv64: u64,
}

pub const R635LI_SLOTS: [R635LiSlot; 2] = [
    R635LiSlot {
        name: "sub_4D1C80",
        slot: 0x004D24AB,
        bytes: [0x0259, 0x068B, 0x0B6E, 0x0748, 0x0B6D, 0x06BB, 0x0695],
        masked_sha256: "a8fe0e8806e617ad6b0c3669e8bee8ce8eec6d3296105dc7a59fb663a4626ba2",
        masked_fnv64: 0xDD2DDD818FAE0FCD,
    },
    R635LiSlot {
        name: "sub_50CE40",
        slot: 0x0050D15B,
        bytes: [0x70D1, 0x72F6, 0x72F6, 0x72F6, 0x72F6, 0x72C8, 0x72C8],
        masked_sha256: "bc421d4d11631fa25d1d9b063f9936364364dde496621381a058925654b69390",
        masked_fnv64: 0x6F10B9424977B031,
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R635LiObs {
    pub label: &'static str,
    pub vals: [u32; 7],
}

pub const R635LI_OBS: [R635LiObs; 154] = [
    R635LiObs {
        label: "447980.676104",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "447980.6760B8",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "447980.6760C0",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "447980.7C4B40",
        vals: [
            0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A,
        ],
    },
    R635LiObs {
        label: "447980.7C4B4C",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "447980.7C4B94",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "447980.7C4BA0",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "447980.72B830",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "447980.68BFD4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "447980.686370",
        vals: [
            0x00000000, 0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "447980.5930DD",
        vals: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R635LiObs {
        label: "447980.5C3A3C",
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R635LiObs {
        label: "447980.8287C0",
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
        ],
    },
    R635LiObs {
        label: "447980.8287C8",
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R635LiObs {
        label: "447980.829058lo",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4D1C80.661968",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4D1C80.7C4CF4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4D1C80.7CBAD4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4D1C80.7C4D24",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4D1C80.8AA470",
        vals: [
            0x00001030, 0x00001030, 0x00001030, 0x00001030, 0x00001030, 0x00000000, 0x00001030,
        ],
    },
    R635LiObs {
        label: "4D1C80.8AA39C",
        vals: [
            0x007C8AC4, 0x007C8AC4, 0x007C8AC4, 0x007C8AC4, 0x007C8AC4, 0x00000000, 0x007C8AC4,
        ],
    },
    R635LiObs {
        label: "4D1C80.7C4CF8",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4D1C80.5BA2FC",
        vals: [
            0xBF15495A, 0xBF15495A, 0xBF15495A, 0xBF15495A, 0xBF15495A, 0x00000000, 0xBF15495A,
        ],
    },
    R635LiObs {
        label: "4D1C80.7CBAD0",
        vals: [
            0x05DB1408, 0x03421408, 0x034D1408, 0x03441408, 0x03421408, 0x00000000, 0x033A1408,
        ],
    },
    R635LiObs {
        label: "4D1C80.599847",
        vals: [
            0x3C54C77B, 0x3C54C77B, 0x3C54C77B, 0x3C54C77B, 0x3C54C77B, 0x3C54C77B, 0x3C54C77B,
        ],
    },
    R635LiObs {
        label: "4D1C80.59984Flo",
        vals: [
            0x606A63BE, 0x606A63BE, 0x606A63BE, 0x606A63BE, 0x606A63BE, 0x606A63BE, 0x606A63BE,
        ],
    },
    R635LiObs {
        label: "4D1C80.80BADC",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4D1C80.80BAE0",
        vals: [
            0x3F0CCCCD, 0x3F0CCCCD, 0x3F0CCCCD, 0x3F0CCCCD, 0x3F0CCCCD, 0x00000000, 0x3F0CCCCD,
        ],
    },
    R635LiObs {
        label: "4D1C80.80BAE4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4D1C80.80BAE8",
        vals: [
            0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333, 0x00000000, 0x3F333333,
        ],
    },
    R635LiObs {
        label: "4D1C80.599857lo",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4D1C80.59985F",
        vals: [
            0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000,
        ],
    },
    R635LiObs {
        label: "499C20.72AF20",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.72AF24",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.741410",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.741404",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.72B350",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.72B354",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.72B358",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.72B35C",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.72B360",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.72B364",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.72B368",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.72B36C",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.72B3F0",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.7C4BF4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.7C4BEC",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.7C4CA4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.7C4BE8",
        vals: [
            0x0000022E, 0x00000000, 0x00000000, 0x0000029C, 0x000002A1, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.7C4D3C",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "499C20.7C4CEC",
        vals: [
            0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002,
        ],
    },
    R635LiObs {
        label: "499C20.72AE20",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "49B540.7C3C10",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "49B540.729288",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "49B540.9E6D54",
        vals: [
            0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650,
        ],
    },
    R635LiObs {
        label: "49B540.72B40C",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "49B540.72B410",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "49B540.7C4BF4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "435BD0.661A60",
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000000, 0x00000008,
        ],
    },
    R635LiObs {
        label: "435BD0.661A88",
        vals: [
            0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00000000, 0x00661D98,
        ],
    },
    R635LiObs {
        label: "435BD0.655B9C",
        vals: [
            0x00000087, 0x00000087, 0x00000087, 0x00000087, 0x00000087, 0x00000000, 0x00000087,
        ],
    },
    R635LiObs {
        label: "435BD0.681DD8",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "435BD0.681DD4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "435BD0.659250",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "435BD0.655BA0",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "435BD0.655BA4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "435BD0.655BB4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C85E0",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C85E4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C85C0",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C85C4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C85C8",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C85A4",
        vals: [
            0x342F4D35, 0x3412230D, 0x3412C39D, 0x3451CC25, 0x34535D8D, 0x00000000, 0x3413642D,
        ],
    },
    R635LiObs {
        label: "4CD930.7C85A8",
        vals: [
            0x3F56A830, 0x3F32F1DA, 0x3F33B676, 0x3B449BA6, 0x3C2C0832, 0x00000000, 0x3F347B12,
        ],
    },
    R635LiObs {
        label: "4CD930.7C3D44",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C4CF8",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C8AB4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C8ABC",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C6010",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C5AE8",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C85B8",
        vals: [
            0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x00000000, 0x42C80000,
        ],
    },
    R635LiObs {
        label: "4CD930.7C85BC",
        vals: [
            0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x00000000, 0x42C80000,
        ],
    },
    R635LiObs {
        label: "4CD930.59963B",
        vals: [
            0x453B8000, 0x453B8000, 0x453B8000, 0x453B8000, 0x453B8000, 0x453B8000, 0x453B8000,
        ],
    },
    R635LiObs {
        label: "4CD930.59963F",
        vals: [
            0x3B11A2B4, 0x3B11A2B4, 0x3B11A2B4, 0x3B11A2B4, 0x3B11A2B4, 0x3B11A2B4, 0x3B11A2B4,
        ],
    },
    R635LiObs {
        label: "4CD930.599643",
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R635LiObs {
        label: "4CD930.599653",
        vals: [
            0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000,
        ],
    },
    R635LiObs {
        label: "4CD930.599657",
        vals: [
            0x44BB8000, 0x44BB8000, 0x44BB8000, 0x44BB8000, 0x44BB8000, 0x44BB8000, 0x44BB8000,
        ],
    },
    R635LiObs {
        label: "4CD930.59965B",
        vals: [
            0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD,
        ],
    },
    R635LiObs {
        label: "4CD930.59965F",
        vals: [
            0x42480000, 0x42480000, 0x42480000, 0x42480000, 0x42480000, 0x42480000, 0x42480000,
        ],
    },
    R635LiObs {
        label: "4CD930.599663",
        vals: [
            0x42FA0000, 0x42FA0000, 0x42FA0000, 0x42FA0000, 0x42FA0000, 0x42FA0000, 0x42FA0000,
        ],
    },
    R635LiObs {
        label: "4CD930.599667",
        vals: [
            0xBE1CCCCD, 0xBE1CCCCD, 0xBE1CCCCD, 0xBE1CCCCD, 0xBE1CCCCD, 0xBE1CCCCD, 0xBE1CCCCD,
        ],
    },
    R635LiObs {
        label: "4CD930.59966B",
        vals: [
            0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000,
        ],
    },
    R635LiObs {
        label: "4CD930.599673lo",
        vals: [
            0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A,
        ],
    },
    R635LiObs {
        label: "4CD930.5BA30C",
        vals: [
            0xFFFF0000, 0xFFFF0000, 0xFFFF0000, 0xFFFF0000, 0xFFFF0000, 0xFFFF0000, 0xFFFF0000,
        ],
    },
    R635LiObs {
        label: "50CE40.8AA39C",
        vals: [
            0x007C8AC4, 0x007C8AC4, 0x007C8AC4, 0x007C8AC4, 0x007C8AC4, 0x00000000, 0x007C8AC4,
        ],
    },
    R635LiObs {
        label: "50CE40.828F54",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "50CE40.8287C8",
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R635LiObs {
        label: "50CE40.7C3D2C",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "50CE40.7C3D34",
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R635LiObs {
        label: "50CE40.7C3D38",
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R635LiObs {
        label: "50CE40.59E3B3",
        vals: [
            0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000,
        ],
    },
    R635LiObs {
        label: "50CE40.59E3B7",
        vals: [
            0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000,
        ],
    },
    R635LiObs {
        label: "50CE40.59E3BFlo",
        vals: [
            0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A,
        ],
    },
    R635LiObs {
        label: "50CE40.5BEC6C",
        vals: [
            0x41C80000, 0x41C80000, 0x41C80000, 0x41C80000, 0x41C80000, 0x41C80000, 0x41C80000,
        ],
    },
    R635LiObs {
        label: "50CE40.5BEC70",
        vals: [
            0x42480000, 0x42480000, 0x42480000, 0x42480000, 0x42480000, 0x42480000, 0x42480000,
        ],
    },
    R635LiObs {
        label: "50CE40.5BEC74",
        vals: [
            0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000,
        ],
    },
    R635LiObs {
        label: "50CE40.5BEC78",
        vals: [
            0x43960000, 0x43960000, 0x43960000, 0x43960000, 0x43960000, 0x43960000, 0x43960000,
        ],
    },
    R635LiObs {
        label: "4B9540.825D6C",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "4B9540.8287C0",
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
        ],
    },
    R635LiObs {
        label: "4B9540.7CB094",
        vals: [
            0x000010DC, 0x000010DC, 0x000010DC, 0x000010DC, 0x000010DC, 0x00000000, 0x000010DC,
        ],
    },
    R635LiObs {
        label: "4B9540.853A9C",
        vals: [
            0x00000870, 0x00000870, 0x00000870, 0x00000870, 0x00000870, 0x000001E0, 0x00000870,
        ],
    },
    R635LiObs {
        label: "4B9540.853A98",
        vals: [
            0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000280, 0x00000F00,
        ],
    },
    R635LiObs {
        label: "4B9540.598A67",
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R635LiObs {
        label: "4B9540.598A6B",
        vals: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R635LiObs {
        label: "4B9540.598A6F",
        vals: [
            0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000,
        ],
    },
    R635LiObs {
        label: "4B9540.598A73",
        vals: [
            0xBBA3D70A, 0xBBA3D70A, 0xBBA3D70A, 0xBBA3D70A, 0xBBA3D70A, 0xBBA3D70A, 0xBBA3D70A,
        ],
    },
    R635LiObs {
        label: "4B9540.598A77",
        vals: [
            0x3BA3D70A, 0x3BA3D70A, 0x3BA3D70A, 0x3BA3D70A, 0x3BA3D70A, 0x3BA3D70A, 0x3BA3D70A,
        ],
    },
    R635LiObs {
        label: "4B9540.598A57lo",
        vals: [
            0x11111111, 0x11111111, 0x11111111, 0x11111111, 0x11111111, 0x11111111, 0x11111111,
        ],
    },
    R635LiObs {
        label: "4B9540.598A5Flo",
        vals: [
            0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A,
        ],
    },
    R635LiObs {
        label: "4B9540.5B945C",
        vals: [
            0x00598A4A, 0x00598A4A, 0x00598A4A, 0x00598A4A, 0x00598A4A, 0x00598A4A, 0x00598A4A,
        ],
    },
    R635LiObs {
        label: "4B9540.5B9680",
        vals: [
            0x005B94B8, 0x005B94B8, 0x005B94B8, 0x005B94B8, 0x005B94B8, 0x005B94B8, 0x005B94B8,
        ],
    },
    R635LiObs {
        label: "4B9540.741BF0",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "529580.7C3D44",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "529580.828FD8",
        vals: [
            0x053DDCA0, 0x02A4FD40, 0x02ACCE80, 0x02A6D940, 0x02A4DEE0, 0x02A11A20, 0x029B3620,
        ],
    },
    R635LiObs {
        label: "529580.828FD0",
        vals: [
            0x053A1A10, 0x02A11A10, 0x02AC1A10, 0x02A31A10, 0x02A11A10, 0x02A11A10, 0x02991A10,
        ],
    },
    R635LiObs {
        label: "529580.828FD4",
        vals: [
            0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C,
        ],
    },
    R635LiObs {
        label: "529580.7C3D3C",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "529580.5B0950",
        vals: [
            0x44B4DA6E, 0x44B4DA6E, 0xC3A2F4D0, 0x44B4DA6E, 0x44B4DA6E, 0x440A906F, 0x44B4DA6E,
        ],
    },
    R635LiObs {
        label: "529580.5B0954",
        vals: [
            0xC4B4DA6E, 0xC4B4DA6E, 0xC3A2F4D0, 0xC4B4DA6E, 0xC4B4DA6E, 0xC40A906F, 0xC4B4DA6E,
        ],
    },
    R635LiObs {
        label: "529580.5BF300",
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R635LiObs {
        label: "529580.680F78",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "529580.680F7C",
        vals: [
            0x45700000, 0x45700000, 0x45700000, 0x45700000, 0x45700000, 0x44200000, 0x45700000,
        ],
    },
    R635LiObs {
        label: "529580.680F80",
        vals: [
            0x42F00000, 0x42F00000, 0x00000000, 0x42F00000, 0x42F00000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "529580.680F84",
        vals: [
            0x44FF0000, 0x44FF0000, 0x45070000, 0x44FF0000, 0x44FF0000, 0x43F00000, 0x45070000,
        ],
    },
    R635LiObs {
        label: "529580.680F94",
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R635LiObs {
        label: "529580.680F98",
        vals: [
            0x44F00000, 0x44F00000, 0x44E29000, 0x44F00000, 0x44F00000, 0x43A00000, 0x44F00000,
        ],
    },
    R635LiObs {
        label: "529580.680F9C",
        vals: [
            0x447F0000, 0x447F0000, 0x42D00000, 0x447F0000, 0x447F0000, 0x43700000, 0x447F0000,
        ],
    },
    R635LiObs {
        label: "529580.59EFF1",
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R635LiObs {
        label: "529580.87F76C",
        vals: [
            0x0000000D, 0x0000003B, 0x0000003A, 0x00000038, 0x00000035, 0x00000000, 0x00000039,
        ],
    },
    R635LiObs {
        label: "42D2E0.5AEBF4",
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R635LiObs {
        label: "42D2E0.7C4CE4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "42D2E0.7C4BEC",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "42D2E0.7C4BE4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "42D2E0.5CEFD4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "42D2E0.5CEFD0",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "42D2E0.5CF040",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "42D2E0.7C4CD4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "42D2E0.7C3D04",
        vals: [
            0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000061, 0x00000061,
        ],
    },
    R635LiObs {
        label: "42D2E0.5CEFE4",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "42D2E0.5CEFE0",
        vals: [
            0x00000055, 0x00000055, 0x00000055, 0x00000055, 0x00000055, 0x00000000, 0x00000055,
        ],
    },
    R635LiObs {
        label: "42D2E0.592535lo",
        vals: [
            0xCCCCCCCD, 0xCCCCCCCD, 0xCCCCCCCD, 0xCCCCCCCD, 0xCCCCCCCD, 0xCCCCCCCD, 0xCCCCCCCD,
        ],
    },
    R635LiObs {
        label: "42D2E0.59253Dlo",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "42D2E0.592545lo",
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R635LiObs {
        label: "42D2E0.5CF094",
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
        ],
    },
];

pub fn r635li_obs(label: &str) -> [u32; 7] {
    for o in &R635LI_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// sub_447980 @ 0x00447980 (2096 B) -- mode-word marker / indicator draw
// ---------------------------------------------------------------------------

/// Values observed at the marker-id globals (7/7 dumps, see R635LI_OBS).
pub const R635LI_447980_7C4B4C: u32 = 0;
pub const R635LI_447980_7C4BA0: u32 = 0;
pub const R635LI_447980_7C4B40: u32 = 10;
pub const R635LI_447980_72B830: u32 = 0;
pub const R635LI_447980_68BFD4: u32 = 0;
/// flt_5930DD = 2.0; unk_5C3A3C dword = 1.0.
pub const R635LI_447980_Y_DIV: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R635Li447980Marker {
    Zero,
    Main,
    Alt,
    Dyn,
}

/// `switch (*(WORD *)(obj+200))`: 0xB/1 -> 7C4B4C when the equality holds, 2 -> 7C4BA0,
/// 8 needs value >= 5, 0xD needs value == 72B830, 0xC needs value == 68BFD4.
/// `None` means the previous dword_676104 value is kept (the decompiled fall-through).
pub fn r635li_447980_marker(word: u16, v: u32, eq: bool) -> Option<R635Li447980Marker> {
    match word {
        0xB | 1 => eq.then_some(R635Li447980Marker::Main),
        2 => eq.then_some(R635Li447980Marker::Alt),
        8 => (v >= 5).then_some(R635Li447980Marker::Dyn),
        0xD => (v == R635LI_447980_72B830).then_some(R635Li447980Marker::Dyn),
        0xC => (v == R635LI_447980_68BFD4).then_some(R635Li447980Marker::Dyn),
        _ => Some(R635Li447980Marker::Zero),
    }
}

/// v37 += v11[3] * obj_scale, v38 += v11[4] * obj_scale, v39 += v11[5] * obj_scale.
pub fn r635li_447980_scaled_position(pos: [f32; 3], scale: f32, col: [f32; 3]) -> [f32; 3] {
    [
        pos[0] + col[0] * scale,
        pos[1] + col[1] * scale,
        pos[2] + col[2] * scale,
    ]
}

/// Second pass copies the vertex bytes and flips bit 7 of three colour bytes
/// (`v19 ^= 0x80, v20 ^= 0x80, v21 ^= 0x80`).
pub fn r635li_447980_flip_rgb(c: [u8; 3]) -> [u8; 3] {
    [c[0] ^ 0x80, c[1] ^ 0x80, c[2] ^ 0x80]
}

/// Second pass lowers y by radius / flt_5930DD (2.0).
pub fn r635li_447980_mirror_y(y: f32, radius: f32) -> f32 {
    y - radius / R635LI_447980_Y_DIV
}

// ---------------------------------------------------------------------------
// sub_4D1C80 @ 0x004D1C80 (2106 B) -- opponent marker / nameplate HUD
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R635Li4D1C80Flags {
    pub first: bool,
    pub second: bool,
    pub third: bool,
}

/// `dword_661968[car[1]]`: 1 -> v51, 3 -> v43, 2 -> v52; when 7C4CF4 != 0 the
/// second/third comparison is swapped (==2 / ==3).
pub fn r635li_4d1c80_flags(kind: i32, mirror: bool) -> R635Li4D1C80Flags {
    let (second, third) = if mirror {
        (kind == 2, kind == 3)
    } else {
        (kind == 3, kind == 2)
    };
    R635Li4D1C80Flags {
        first: kind == 1,
        second,
        third,
    }
}

/// `(1 - x) * value * dbl_599857(0.5)`, truncated to int (fistp).
pub fn r635li_4d1c80_fade(frac: f32, value: f32) -> i32 {
    (((1.0 - frac) * value) * 0.5) as i32
}

/// Three-float min as produced by the fcom/fxch ladder before `fchs`.
pub fn r635li_4d1c80_min3(a: f32, b: f32, c: f32) -> f32 {
    a.min(b).min(c)
}

/// `v58 = -60 * car[281]` (rpm gauge tick count from the 16-bit field scaled by 60).
pub fn r635li_4d1c80_rpm_ticks(car281: i32) -> i32 {
    -60 * car281
}

/// Scale 1/77 per `dbl_59984F` applied to all nine matrix floats of both 3x3 blocks.
pub fn r635li_4d1c80_mat_scale(v: f32) -> f32 {
    v * (1.0 / 77.0)
}

// ---------------------------------------------------------------------------
// sub_499C20 @ 0x00499C20 (2113 B) -- results sheet control binding
// ---------------------------------------------------------------------------

/// The race-description suffix is appended only when 52C4F0() != 0 and the race
/// type 7C4BF4 is 1 (single) or 2 (tournament).
pub fn r635li_499c20_race_tag(race_type: u32, ready: bool) -> bool {
    ready && (race_type == 1 || race_type == 2)
}

/// Table index built from 7C4C9C: type 1 -> 42*sel + 7*lo16(7C4C3A),
/// type 2 -> 49*sel + 7*hi16(7C4BF4+2).
pub fn r635li_499c20_table_index(
    race_type: u32,
    race_sel: u32,
    lo16: u16,
    hi16: u16,
) -> Option<u32> {
    match race_type {
        1 => Some(42 * race_sel + 7 * lo16 as u32),
        2 => Some(49 * race_sel + 7 * hi16 as u32),
        _ => None,
    }
}

/// One of the four button-flag recipes in the decompiled body: 0 -> `|= 0x81`,
/// 1 -> `&= 0x7E`, 2 -> `|= 1`, 3 -> `&= 0x7E` then `|= 1`.
pub fn r635li_499c20_bits(flags: u8, kind: u8) -> u8 {
    match kind {
        0 => flags | 0x81,
        1 => flags & 0x7E,
        2 => flags | 0x01,
        _ => (flags & 0x7E) | 0x01,
    }
}

// ---------------------------------------------------------------------------
// sub_49B540 @ 0x0049B540 (2122 B) -- results sheet cell formatter
// ---------------------------------------------------------------------------

/// Column widths v44..v49 = [5, 3, 3, 5, 5, 5] used by the type-5 layout.
pub const R635LI_49B540_WIDTHS: [i32; 6] = [5, 3, 3, 5, 5, 5];

/// `switch (a1 == 1) { switch (dword_7C3C10) ... }` accessor codes.
pub fn r635li_49b540_code(mode: i32, col: u32) -> i32 {
    match mode {
        1 => match col {
            0 => 45,
            1 => 70,
            2 => 100,
            3 => 72,
            4 => 77,
            5 => 75,
            _ => 0,
        },
        3 => match col {
            0 => 45,
            1 | 3 => 70,
            2 => 95,
            4 => 72,
            5 => 86,
            _ => 0,
        },
        _ => match col {
            0 => 45,
            1 => 70,
            2 => 100,
            3 => 72,
            4 | 5 => 75,
            _ => 0,
        },
    }
}

/// Types 2, 3, 4 return fixed codes 5, 6, 30.
pub fn r635li_49b540_fixed(kind: u32) -> i32 {
    match kind {
        2 => 5,
        3 => 6,
        4 => 30,
        _ => 0,
    }
}

/// Type-7 map: 0..5 -> 1, 2, 3, 4, 5, 7 (`v33` in the body is the 3 slot).
pub fn r635li_49b540_select(col: u32) -> i32 {
    match col {
        0 => 1,
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        5 => 7,
        _ => 0,
    }
}

/// Text attributes from the dump: normal 0xFF34F9D5, dim 0xFF1A7C6B,
/// highlight 0xFF004A96 and white 0xFFFFFFFF.
pub const R635LI_49B540_COLOR_NORMAL: i32 = -13305387;
pub const R635LI_49B540_COLOR_DIM: i32 = -15041429;
pub const R635LI_49B540_COLOR_HILITE: i32 = -16758122;

/// `((unsigned)v54 >> 8) & 2` picks the highlight colour, `v61 & 2` the white one.
pub fn r635li_49b540_color(flags: u32) -> i32 {
    if (flags >> 8) & 2 != 0 {
        R635LI_49B540_COLOR_HILITE
    } else if flags & 2 != 0 {
        -1
    } else {
        R635LI_49B540_COLOR_NORMAL
    }
}

// ---------------------------------------------------------------------------
// sub_435BD0 @ 0x00435BD0 (2141 B) -- proximity effect trigger
// ---------------------------------------------------------------------------

/// `if (a2 >= 500) v30 = 499`.
pub fn r635li_435bd0_count(a2: i32) -> i32 {
    if a2 >= 500 {
        499
    } else {
        a2
    }
}

/// xz squared distance: `(z - a[2])^2 + (x - a[0])^2` (y is not used).
pub fn r635li_435bd0_dist_sq(x: f32, z: f32, ax: f32, az: f32) -> f32 {
    (z - az) * (z - az) + (x - ax) * (x - ax)
}

/// float 0x46AFC800 == 22500.0 squared-distance cutoff.
pub const R635LI_435BD0_RADIUS_SQ: f32 = 22500.0;

/// `d < 3 || d > 655B9C - 2 || forced`, where d = |car[252] - a1|.
pub fn r635li_435bd0_link(d: i32, limit: i32, forced: bool) -> bool {
    d < 3 || d > limit - 2 || forced
}

/// Per-channel merge of the 28-byte effect probe records: keep the larger byte.
pub fn r635li_435bd0_chmax(cur: u8, cand: u8) -> u8 {
    if cand <= cur {
        cur
    } else {
        cand
    }
}

// ---------------------------------------------------------------------------
// sub_4CD930 @ 0x004CD930 (2153 B) -- ambient particle state update
// ---------------------------------------------------------------------------

/// `v6 = (int)v49; clamp to 0..12` for both grid coordinates.
pub fn r635li_4cd930_grid(v: f32) -> i32 {
    let x = ((v + 3000.0) * (1.0 / 450.0) + 0.5) as i32;
    x.clamp(0, 12)
}

/// `(v + (v + 1)) % ...` timers: add step, wrap to 0 when above 1.0.
pub fn r635li_4cd930_wrap01(v: f32, step: f32) -> f32 {
    let n = v + step;
    if n > 1.0 {
        0.0
    } else {
        n
    }
}

/// Random midpoint in [-750, 749]: `rand % 1500 - 750`.
pub fn r635li_4cd930_span(r: u32) -> i32 {
    (r % 1500) as i32 - 750
}

/// Foreground particle life: `(rand & 0x3F) + 96`.
pub fn r635li_4cd930_life(r: u32) -> u32 {
    (r & 0x3F) + 96
}

/// Background particle life: `12 - rand % 5`.
pub fn r635li_4cd930_countdown(r: u32) -> u32 {
    12 - r % 5
}

/// Alpha from remaining ticks: `ticks * flt_59966B(0.0078125)`.
pub fn r635li_4cd930_alpha(ticks: i32) -> f32 {
    ticks as f32 * 0.0078125
}

/// Velocity scale for the 30 background particles: `sin/cos * 67.5`.
pub fn r635li_4cd930_vel(direction: f32) -> f32 {
    direction * 67.5
}

/// `dword_853B5C % period == 0` spawn tick gate.
pub fn r635li_4cd930_tick(frame: u32, period: u32) -> bool {
    period != 0 && frame % period == 0
}

// ---------------------------------------------------------------------------
// sub_50CE40 @ 0x004D ... (2159 B) -- skid / steer gauge glyph selection
// ---------------------------------------------------------------------------

/// `v23 = 1.0` unless `car+504 & 0x10`, then 1.5.
pub fn r635li_50ce40_alpha(boost: bool) -> f32 {
    if boost {
        1.5
    } else {
        1.0
    }
}

/// v26 classification: `> 25` -> 1, `50*alpha < v` -> 2, `100*alpha < v` -> 3.
pub fn r635li_50ce40_level(v: f32, alpha: f32) -> u8 {
    let mut level = 0u8;
    if v > 25.0 {
        level = 1;
    }
    if 50.0 * alpha < v {
        level = 2;
    }
    if 100.0 * alpha < v {
        level = 3;
    }
    level
}

/// Gauge full-scale test: `300 * alpha >= v`.
pub fn r635li_50ce40_gate(v: f32, alpha: f32) -> bool {
    300.0 * alpha >= v
}

/// Column-major table slot: `48 * idx + 16 * 7C3D2C`.
pub fn r635li_50ce40_slot(idx: u32, cfg: u32) -> u32 {
    48 * idx + 16 * cfg
}

/// Tables read at 5BEC6C..5BEC78 (dump): 25, 50, 100, 300.
pub const R635LI_50CE40_LEVELS: [f32; 4] = [25.0, 50.0, 100.0, 300.0];

/// flt_59E3B3 == 2^-16, used to scale the 4C69F0 9+3 float result.
pub fn r635li_50ce40_scale(v: f32) -> f32 {
    v * (1.0 / 65536.0)
}

// ---------------------------------------------------------------------------
// sub_4B9540 @ 0x004B9540 (2198 B) -- menu list row arrows / percentage text
// ---------------------------------------------------------------------------

/// `-(0.5 - p) * 2.0 * 100.0`, plus 0.005 for non-negative and -0.005 for
/// negative before the int truncation (flt_598A77 / flt_598A73).
pub fn r635li_4b9540_percent(p: f32) -> i32 {
    let raw = -(0.5f64 - p as f64) * 2.0 * 100.0;
    let biased = if raw >= 0.0 {
        raw + 0.004999999888241291
    } else {
        raw - 0.004999999888241291
    };
    biased as i32
}

/// Row arrow colours: active (0xFF908080, 0x444444), idle (0xFF34F9D5, 0xFFFFFF),
/// selected-white `v35 != 0` (-1, 0xFFFFFF).
pub fn r635li_4b9540_arrow_color(active: bool, bright: bool) -> (i32, u32) {
    if active {
        (-7307136, 0x0044_4444)
    } else if bright {
        (-1, 0x00FF_FFFF)
    } else {
        (-13305387, 0x00FF_FFFF)
    }
}

/// `origin + size / 2` for the arrow/row centres.
pub fn r635li_4b9540_center(origin: i32, size: i32) -> i32 {
    origin + size / 2
}

/// Row text baseline: `centre - 14` (v33 == 14).
pub fn r635li_4b9540_baseline(centre: i32) -> i32 {
    centre - 14
}

// ---------------------------------------------------------------------------
// sub_529580 @ 0x00529580 (2260 B) -- particle quad submission
// ---------------------------------------------------------------------------

/// Batch guard: `used + 115200 - base > budget`.
pub fn r635li_529580_bail(used: i32, base: i32, budget: i32) -> bool {
    used + 115200 - base > budget
}

/// Per-record cursor step: `(used + 192*n + 31) & !31`.
pub fn r635li_529580_next(used: i32, n: i32) -> i32 {
    (used + 192 * n + 31) & !31
}

/// Depth/visibility gate: `z >= 1.0` and `tex_scale * scale_table > z`.
pub fn r635li_529580_visible(z: f32, tex_scale: f32, scale_table: f32) -> bool {
    z >= 1.0 && tex_scale * scale_table > z
}

/// `if (fabs(z) == 0.0) z = 0.000015259022` (1/65536), then reciprocal.
pub fn r635li_529580_inv(z: f32) -> f32 {
    let z = if z == 0.0 { 1.0 / 65536.0 } else { z };
    1.0 / z
}

/// Clip bits against 680F78..680F94.  The 16 bit is tested on the raw bit
/// pattern of `1/z` (vertex +12): `(int)inv_z_bits < 0 || inv_z_bits >=
/// dword_680F94`.  Otherwise the 680F78..680F84 rect gives 8/4 for y and
/// 1/2 for x; the upper bounds are inclusive.
pub fn r635li_529580_clip(
    x: i32,
    y: i32,
    inv_z_bits: i32,
    xlo: i32,
    xhi: i32,
    ylo: i32,
    yhi: i32,
    zmax_bits: i32,
) -> u8 {
    if inv_z_bits < 0 || inv_z_bits >= zmax_bits {
        return 16;
    }
    let mut f = 0u8;
    if y < 0 || y < ylo {
        f |= 8;
    } else if y > yhi {
        f |= 4;
    }
    if x < 0 || x < xlo {
        f |= 1;
    } else if x > xhi {
        f |= 2;
    }
    f
}

/// Record stride is 128 bytes and each record emits a 192-byte 4-vertex quad.
pub const R635LI_529580_RECORDS: usize = 600;
pub const R635LI_529580_RECORD_BYTES: usize = 128;
pub const R635LI_529580_VERTEX_BYTES: usize = 192;

// ---------------------------------------------------------------------------
// sub_42D2E0 @ 0x0042D2E0 (2270 B) -- race HUD gauge update
// ---------------------------------------------------------------------------

/// `v36 = 10000 if 7C4BE4 != 0 else 5625`.
pub fn r635li_42d2e0_full_scale(boost: bool) -> i32 {
    if boost {
        10000
    } else {
        5625
    }
}

/// `v14 = (2*|speed|) >> 4; v38 = max(3, 8 - v14)`.
pub fn r635li_42d2e0_gears(speed: f32) -> i32 {
    let n = speed as i32;
    let v13 = if n <= 0 { -n } else { n };
    let g = 8 - ((2 * v13) >> 4);
    if g < 3 {
        3
    } else {
        g
    }
}

/// `if a2 >= v36 {0} else {127 * (v36 - a2) / v36}`.
pub fn r635li_42d2e0_fade(a2: i32, v36: i32) -> i32 {
    if a2 >= v36 {
        0
    } else {
        127 * (v36 - a2) / v36
    }
}

/// `clamp((a3*a4) >> 16, 0..100)`.
pub fn r635li_42d2e0_throttle(a3: i32, a4: i32) -> i32 {
    let v = (((a3 as i64) * (a4 as i64)) >> 16) as i32;
    v.clamp(0, 100)
}

/// `v21 = clamp((v43*(v35+40)) >> 7, 0..127); v42 = (v21 * v41) >> 7`.
/// With v43 = 127 and v35 = 0 the gain is `(127*40) >> 7 = 39`, hence
/// `v42 = (39*127) >> 7 = 38` (the clamp only kicks in above 127).
pub fn r635li_42d2e0_blend(v43: i32, v35: i32, v41: i32) -> i32 {
    let mut v21 = (v43 * (v35 + 40)) >> 7;
    if v21 > 127 {
        v21 = 127;
    }
    if v21 < 0 {
        v21 = 0;
    }
    (v21 * v41) >> 7
}

/// `dword_5CEFD0` pulse: toggle 0 <-> 30.
pub fn r635li_42d2e0_pulse(cur: i32, toggle: bool) -> i32 {
    if toggle {
        if cur != 0 {
            0
        } else {
            30
        }
    } else {
        0
    }
}

/// `dword_5CEFD4 = (dword_5CEFD4 + 1) % v38`.
pub fn r635li_42d2e0_cycle(cur: i32, gears: i32) -> i32 {
    (cur + 1) % gears
}

/// Output scaling fed to sub_54ADF0: `v42 * 7C3D04 * (5CEFE4 + 25) >> 14`.
pub fn r635li_42d2e0_mix(v42: i32, v3d04: i32, extra: i32) -> i32 {
    (v3d04 * (extra + 25) * v42) >> 14
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r635li_obs(label)
    }

    #[test]
    fn r635li_function_table() {
        assert_eq!(R635LI_FUNCS.len(), 10);
        let total: usize = R635LI_FUNCS.iter().map(|f| f.size as usize).sum();
        assert_eq!(total, 21618);
        for f in R635LI_FUNCS {
            assert_eq!(f.sha256.len(), 64);
            assert!(f.fnv64 != 0);
            assert!(!f.semantic.is_empty());
            assert!(!f.test.is_empty());
            let prefix = f.name.trim_start_matches("sub_");
            assert!(R635LI_OBS.iter().any(|o| o.label.starts_with(prefix)));
        }
        assert_eq!(R635LI_DUMPS.len(), 7);
        assert_eq!(R635LI_SLOTS.len(), 2);
        assert_eq!(R635LI_FUNCS.iter().filter(|f| f.masked).count(), 2);
        assert!(R635LI_OBS.len() >= 100);
        let mut labels: Vec<&str> = R635LI_OBS.iter().map(|o| o.label).collect();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), R635LI_OBS.len());
        for o in &R635LI_OBS {
            assert_eq!(o.vals.len(), 7);
            assert_eq!(r635li_obs(o.label), o.vals);
        }
        for s in &R635LI_SLOTS {
            assert_eq!(s.masked_sha256.len(), 64);
            assert_eq!(s.bytes.len(), 7);
            assert!(s.bytes.iter().any(|b| *b != s.bytes[0]));
        }
    }

    #[test]
    fn r635li_447980_marker_test() {
        assert_eq!(obs("447980.676104"), [0; 7]);
        assert_eq!(obs("447980.6760B8"), [0; 7]);
        assert_eq!(obs("447980.6760C0"), [0; 7]);
        assert_eq!(obs("447980.7C4B40"), [10; 7]);
        assert_eq!(obs("447980.7C4B4C"), [0; 7]);
        assert_eq!(obs("447980.72B830"), [0; 7]);
        assert_eq!(obs("447980.686370"), [0, 0, 1, 0, 0, 0, 0]);
        assert_eq!(obs("447980.5930DD"), [0x4000_0000; 7]);
        assert_eq!(obs("447980.5C3A3C"), [0x3F80_0000; 7]);
        assert_eq!(obs("447980.8287C0"), [8; 7]);
        assert_eq!(obs("447980.8287C8"), [1; 7]);
        assert_eq!(obs("447980.829058lo"), [0; 7]);
        assert_eq!(r635li_447980_marker(0x0B, 0, false), None);
        assert_eq!(
            r635li_447980_marker(0x0B, 0, true),
            Some(R635Li447980Marker::Main)
        );
        assert_eq!(
            r635li_447980_marker(1, 0, true),
            Some(R635Li447980Marker::Main)
        );
        assert_eq!(
            r635li_447980_marker(2, 0, true),
            Some(R635Li447980Marker::Alt)
        );
        assert_eq!(r635li_447980_marker(2, 0, false), None);
        assert_eq!(r635li_447980_marker(8, 4, false), None);
        assert_eq!(
            r635li_447980_marker(8, 5, false),
            Some(R635Li447980Marker::Dyn)
        );
        assert_eq!(
            r635li_447980_marker(0x0D, 0, false),
            Some(R635Li447980Marker::Dyn)
        );
        assert_eq!(r635li_447980_marker(0x0C, 1, false), None);
        assert_eq!(
            r635li_447980_marker(7, 0, false),
            Some(R635Li447980Marker::Zero)
        );
        assert_eq!(
            r635li_447980_scaled_position([1.0, 2.0, 3.0], 2.0, [0.5, 1.5, 2.5]),
            [2.0, 5.0, 8.0]
        );
        assert_eq!(
            r635li_447980_flip_rgb([0x12, 0x34, 0x56]),
            [0x92, 0xB4, 0xD6]
        );
        assert_eq!(r635li_447980_mirror_y(10.0, 4.0), 8.0);
    }

    #[test]
    fn r635li_4d1c80_flags_test() {
        assert_eq!(obs("4D1C80.661968"), [0; 7]);
        assert_eq!(obs("4D1C80.7C4CF4"), [0; 7]);
        assert_eq!(obs("4D1C80.7CBAD4"), [0; 7]);
        assert_eq!(obs("4D1C80.7C4D24"), [0; 7]);
        assert_eq!(
            obs("4D1C80.8AA470"),
            [0x1030, 0x1030, 0x1030, 0x1030, 0x1030, 0, 0x1030]
        );
        assert_eq!(
            obs("4D1C80.8AA39C"),
            [0x7C8AC4, 0x7C8AC4, 0x7C8AC4, 0x7C8AC4, 0x7C8AC4, 0, 0x7C8AC4]
        );
        assert_eq!(obs("4D1C80.7C4CF8"), [0; 7]);
        assert_eq!(obs("4D1C80.5BA2FC")[0], 0xBF15_495A);
        assert_eq!(obs("4D1C80.5BA2FC")[5], 0);
        assert_eq!(obs("4D1C80.599847"), [0x3C54_C77B; 7]);
        assert_eq!(obs("4D1C80.59984Flo"), [0x606A_63BE; 7]);
        assert_eq!(obs("4D1C80.80BAE0")[0], 0x3F0C_CCCD);
        assert_eq!(obs("4D1C80.80BAE0")[5], 0);
        assert_eq!(obs("4D1C80.80BAE8")[0], 0x3F33_3333);
        assert_eq!(obs("4D1C80.59985F"), [0x3780_0000; 7]);
        assert_eq!(obs("4D1C80.599857lo"), [0; 7]);
        assert_eq!(
            r635li_4d1c80_flags(1, false),
            R635Li4D1C80Flags {
                first: true,
                second: false,
                third: false
            }
        );
        assert_eq!(
            r635li_4d1c80_flags(3, false),
            R635Li4D1C80Flags {
                first: false,
                second: true,
                third: false
            }
        );
        assert_eq!(
            r635li_4d1c80_flags(2, false),
            R635Li4D1C80Flags {
                first: false,
                second: false,
                third: true
            }
        );
        assert_eq!(
            r635li_4d1c80_flags(2, true),
            R635Li4D1C80Flags {
                first: false,
                second: true,
                third: false
            }
        );
        assert_eq!(
            r635li_4d1c80_flags(3, true),
            R635Li4D1C80Flags {
                first: false,
                second: false,
                third: true
            }
        );
        assert_eq!(r635li_4d1c80_fade(0.25, 8.0), 3);
        assert_eq!(r635li_4d1c80_fade(0.0, 7.0), 3);
        assert_eq!(r635li_4d1c80_fade(0.5, 1.0), 0);
        assert_eq!(r635li_4d1c80_min3(1.0, 2.0, 3.0), 1.0);
        assert_eq!(r635li_4d1c80_rpm_ticks(3), -180);
        assert_eq!(r635li_4d1c80_mat_scale(77.0), 1.0);
    }

    #[test]
    fn r635li_499c20_binding_test() {
        assert_eq!(obs("499C20.72AF20"), [0; 7]);
        assert_eq!(obs("499C20.72AF24"), [0; 7]);
        assert_eq!(obs("499C20.741410"), [0; 7]);
        assert_eq!(obs("499C20.741404"), [0; 7]);
        assert_eq!(obs("499C20.72B350"), [0; 7]);
        assert_eq!(obs("499C20.72B364"), [0; 7]);
        assert_eq!(obs("499C20.72B36C"), [0; 7]);
        assert_eq!(obs("499C20.72B3F0"), [0; 7]);
        assert_eq!(obs("499C20.7C4BF4"), [0; 7]);
        assert_eq!(obs("499C20.7C4BEC"), [0; 7]);
        assert_eq!(obs("499C20.7C4BE8"), [0x22E, 0, 0, 0x29C, 0x2A1, 0, 0]);
        assert_eq!(obs("499C20.7C4CEC"), [2; 7]);
        assert_eq!(obs("499C20.72AE20"), [0; 7]);
        assert!(r635li_499c20_race_tag(1, true));
        assert!(r635li_499c20_race_tag(2, true));
        assert!(!r635li_499c20_race_tag(0, true));
        assert!(!r635li_499c20_race_tag(1, false));
        assert_eq!(r635li_499c20_table_index(1, 2, 3, 4), Some(42 * 2 + 21));
        assert_eq!(r635li_499c20_table_index(2, 2, 3, 4), Some(49 * 2 + 28));
        assert_eq!(r635li_499c20_table_index(0, 2, 3, 4), None);
        assert_eq!(r635li_499c20_bits(0x00, 0), 0x81);
        assert_eq!(r635li_499c20_bits(0x81, 1), 0x00);
        assert_eq!(r635li_499c20_bits(0x80, 1), 0x00);
        assert_eq!(r635li_499c20_bits(0x00, 2), 0x01);
        assert_eq!(r635li_499c20_bits(0x80, 3), 0x01);
    }

    #[test]
    fn r635li_49b540_cell_test() {
        assert_eq!(obs("49B540.7C3C10"), [0; 7]);
        assert_eq!(obs("49B540.729288"), [0; 7]);
        assert_eq!(
            obs("49B540.9E6D54"),
            [0x0FE2, 0x0F78, 0x0F7A, 0x11AF, 0x11AF, 0x0918, 0x1650]
        );
        assert_eq!(obs("49B540.72B40C"), [0; 7]);
        assert_eq!(obs("49B540.72B410"), [0; 7]);
        assert_eq!(obs("49B540.7C4BF4"), [0; 7]);
        assert_eq!(R635LI_49B540_WIDTHS, [5, 3, 3, 5, 5, 5]);
        assert_eq!(r635li_49b540_code(1, 0), 45);
        assert_eq!(r635li_49b540_code(1, 4), 77);
        assert_eq!(r635li_49b540_code(3, 2), 95);
        assert_eq!(r635li_49b540_code(3, 5), 86);
        assert_eq!(r635li_49b540_code(0, 0), 45);
        assert_eq!(r635li_49b540_code(0, 4), 75);
        assert_eq!(r635li_49b540_code(7, 1), 70);
        assert_eq!(r635li_49b540_code(0, 9), 0);
        assert_eq!(r635li_49b540_fixed(2), 5);
        assert_eq!(r635li_49b540_fixed(3), 6);
        assert_eq!(r635li_49b540_fixed(4), 30);
        assert_eq!(r635li_49b540_fixed(1), 0);
        assert_eq!(r635li_49b540_select(0), 1);
        assert_eq!(r635li_49b540_select(2), 3);
        assert_eq!(r635li_49b540_select(5), 7);
        assert_eq!(r635li_49b540_select(6), 0);
        assert_eq!(R635LI_49B540_COLOR_NORMAL as u32, 0xFF34_F9D5);
        assert_eq!(R635LI_49B540_COLOR_DIM as u32, 0xFF1A_7C6B);
        assert_eq!(R635LI_49B540_COLOR_HILITE as u32, 0xFF00_4A96);
        assert_eq!(r635li_49b540_color(0), -13305387);
        assert_eq!(r635li_49b540_color(2), -1);
        assert_eq!(r635li_49b540_color(0x200), -16758122);
    }

    #[test]
    fn r635li_435bd0_trigger_test() {
        assert_eq!(obs("435BD0.661A60"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            obs("435BD0.661A88"),
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(
            obs("435BD0.655B9C"),
            [0x87, 0x87, 0x87, 0x87, 0x87, 0, 0x87]
        );
        assert_eq!(obs("435BD0.681DD8"), [0; 7]);
        assert_eq!(obs("435BD0.681DD4"), [0; 7]);
        assert_eq!(obs("435BD0.659250"), [0; 7]);
        assert_eq!(obs("435BD0.655BA0"), [0; 7]);
        assert_eq!(obs("435BD0.655BA4"), [0; 7]);
        assert_eq!(R635LI_435BD0_RADIUS_SQ.to_bits(), 0x46AF_C800);
        assert_eq!(r635li_435bd0_count(600), 499);
        assert_eq!(r635li_435bd0_count(500), 499);
        assert_eq!(r635li_435bd0_count(499), 499);
        assert_eq!(r635li_435bd0_count(5), 5);
        assert_eq!(r635li_435bd0_dist_sq(10.0, 20.0, 0.0, 0.0), 500.0);
        assert_eq!(r635li_435bd0_dist_sq(150.0, 150.0, 0.0, 0.0), 45000.0);
        assert!(r635li_435bd0_dist_sq(10.0, 20.0, 0.0, 0.0) <= R635LI_435BD0_RADIUS_SQ);
        assert!(!r635li_435bd0_link(3, 135, false));
        assert!(r635li_435bd0_link(2, 135, false));
        assert!(r635li_435bd0_link(134, 135, false));
        assert!(!r635li_435bd0_link(133, 135, false));
        assert!(r635li_435bd0_link(50, 135, true));
        assert_eq!(r635li_435bd0_chmax(0, 0), 0);
        assert_eq!(r635li_435bd0_chmax(10, 9), 10);
        assert_eq!(r635li_435bd0_chmax(9, 10), 10);
    }

    #[test]
    fn r635li_4cd930_particle_test() {
        assert_eq!(obs("4CD930.7C85E0"), [0; 7]);
        assert_eq!(obs("4CD930.7C85E4"), [0; 7]);
        assert_eq!(obs("4CD930.7C85C0"), [0; 7]);
        assert_eq!(obs("4CD930.7C85C4"), [0; 7]);
        assert_eq!(obs("4CD930.7C85C8"), [0; 7]);
        assert_eq!(
            obs("4CD930.7C85A4"),
            [
                0x342F_4D35,
                0x3412_230D,
                0x3412_C39D,
                0x3451_CC25,
                0x3453_5D8D,
                0,
                0x3413_642D
            ]
        );
        assert_eq!(
            obs("4CD930.7C85A8"),
            [
                0x3F56_A830,
                0x3F32_F1DA,
                0x3F33_B676,
                0x3B44_9BA6,
                0x3C2C_0832,
                0,
                0x3F34_7B12
            ]
        );
        assert_eq!(obs("4CD930.7C3D44"), [0; 7]);
        assert_eq!(obs("4CD930.7C4CF8"), [0; 7]);
        assert_eq!(obs("4CD930.7C8AB4"), [0; 7]);
        assert_eq!(obs("4CD930.7C8ABC"), [0; 7]);
        assert_eq!(obs("4CD930.7C6010"), [0; 7]);
        assert_eq!(obs("4CD930.7C5AE8"), [0; 7]);
        assert_eq!(obs("4CD930.7C85B8")[0], 0x42C8_0000);
        assert_eq!(obs("4CD930.7C85B8")[5], 0);
        assert_eq!(obs("4CD930.7C85BC")[0], 0x42C8_0000);
        assert_eq!(obs("4CD930.59963B"), [0x453B_8000; 7]);
        assert_eq!(obs("4CD930.59963F"), [0x3B11_A2B4; 7]);
        assert_eq!(obs("4CD930.599643"), [0x3F00_0000; 7]);
        assert_eq!(obs("4CD930.599653"), [0x3E80_0000; 7]);
        assert_eq!(obs("4CD930.599657"), [0x44BB_8000; 7]);
        assert_eq!(obs("4CD930.59965B"), [0x3F4C_CCCD; 7]);
        assert_eq!(obs("4CD930.59965F"), [0x4248_0000; 7]);
        assert_eq!(obs("4CD930.599663"), [0x42FA_0000; 7]);
        assert_eq!(obs("4CD930.599667"), [0xBE1C_CCCD; 7]);
        assert_eq!(obs("4CD930.59966B"), [0x3C00_0000; 7]);
        assert_eq!(obs("4CD930.599673lo"), [0x9999_999A; 7]);
        assert_eq!(obs("4CD930.5BA30C"), [0xFFFF_0000; 7]);
        assert_eq!(r635li_4cd930_grid(-3000.0), 0);
        assert_eq!(r635li_4cd930_grid(0.0), 7);
        assert_eq!(r635li_4cd930_grid(2400.0), 12);
        assert_eq!(r635li_4cd930_wrap01(0.95, 0.1), 0.0);
        assert_eq!(r635li_4cd930_wrap01(0.0, 0.1), 0.1);
        assert_eq!(r635li_4cd930_span(0), -750);
        assert_eq!(r635li_4cd930_span(1499), 749);
        assert_eq!(r635li_4cd930_life(0), 96);
        assert_eq!(r635li_4cd930_life(63), 159);
        assert_eq!(r635li_4cd930_countdown(0), 12);
        assert_eq!(r635li_4cd930_countdown(4), 8);
        assert_eq!(r635li_4cd930_alpha(64), 0.5);
        assert_eq!(r635li_4cd930_vel(2.0), 135.0);
        assert!(r635li_4cd930_tick(12, 4));
        assert!(!r635li_4cd930_tick(12, 5));
        assert!(!r635li_4cd930_tick(12, 0));
    }

    #[test]
    fn r635li_50ce40_gauge_test() {
        assert_eq!(obs("50CE40.8AA39C")[0], 0x7C8A_C4);
        assert_eq!(obs("50CE40.8AA39C")[5], 0);
        assert_eq!(obs("50CE40.828F54"), [0; 7]);
        assert_eq!(obs("50CE40.8287C8"), [1; 7]);
        assert_eq!(obs("50CE40.7C3D2C"), [0; 7]);
        assert_eq!(obs("50CE40.7C3D34"), [1; 7]);
        assert_eq!(obs("50CE40.7C3D38"), [1; 7]);
        assert_eq!(obs("50CE40.59E3B3"), [0x3780_0000; 7]);
        assert_eq!(obs("50CE40.59E3B7"), [0x3E80_0000; 7]);
        assert_eq!(obs("50CE40.59E3BFlo"), [0x9999_999A; 7]);
        assert_eq!(obs("50CE40.5BEC6C"), [0x41C8_0000; 7]);
        assert_eq!(obs("50CE40.5BEC70"), [0x4248_0000; 7]);
        assert_eq!(obs("50CE40.5BEC74"), [0x42C8_0000; 7]);
        assert_eq!(obs("50CE40.5BEC78"), [0x4396_0000; 7]);
        assert_eq!(R635LI_50CE40_LEVELS, [25.0, 50.0, 100.0, 300.0]);
        assert_eq!(r635li_50ce40_alpha(false), 1.0);
        assert_eq!(r635li_50ce40_alpha(true), 1.5);
        assert_eq!(r635li_50ce40_level(24.9, 1.0), 0);
        assert_eq!(r635li_50ce40_level(25.0, 1.0), 0);
        assert_eq!(r635li_50ce40_level(25.1, 1.0), 1);
        assert_eq!(r635li_50ce40_level(50.0, 1.0), 1);
        assert_eq!(r635li_50ce40_level(50.1, 1.0), 2);
        assert_eq!(r635li_50ce40_level(100.1, 1.0), 3);
        assert_eq!(r635li_50ce40_level(26.0, 1.5), 1);
        assert_eq!(r635li_50ce40_level(76.0, 1.5), 2);
        assert_eq!(r635li_50ce40_level(151.0, 1.5), 3);
        assert!(r635li_50ce40_gate(300.0, 1.0));
        assert!(!r635li_50ce40_gate(300.1, 1.0));
        assert!(r635li_50ce40_gate(450.0, 1.5));
        assert!(!r635li_50ce40_gate(450.1, 1.5));
        assert_eq!(r635li_50ce40_slot(2, 7), 48 * 2 + 112);
        assert_eq!(r635li_50ce40_scale(65536.0), 1.0);
    }

    #[test]
    fn r635li_4b9540_arrows_test() {
        assert_eq!(obs("4B9540.825D6C"), [0; 7]);
        assert_eq!(obs("4B9540.8287C0"), [8; 7]);
        assert_eq!(obs("4B9540.7CB094")[0], 0x10DC);
        assert_eq!(obs("4B9540.7CB094")[5], 0);
        assert_eq!(obs("4B9540.853A9C")[0], 0x0870);
        assert_eq!(obs("4B9540.853A9C")[5], 0x01E0);
        assert_eq!(obs("4B9540.853A98")[0], 0x0F00);
        assert_eq!(obs("4B9540.853A98")[5], 0x0280);
        assert_eq!(obs("4B9540.598A67"), [0x3F00_0000; 7]);
        assert_eq!(obs("4B9540.598A6B"), [0x4000_0000; 7]);
        assert_eq!(obs("4B9540.598A6F"), [0x42C8_0000; 7]);
        assert_eq!(obs("4B9540.598A73"), [0xBBA3_D70A; 7]);
        assert_eq!(obs("4B9540.598A77"), [0x3BA3_D70A; 7]);
        assert_eq!(obs("4B9540.598A57lo"), [0x1111_1111; 7]);
        assert_eq!(obs("4B9540.598A5Flo"), [0x9999_999A; 7]);
        assert_eq!(obs("4B9540.5B945C"), [0x598A_4A; 7]);
        assert_eq!(obs("4B9540.5B9680"), [0x5B94_B8; 7]);
        assert_eq!(obs("4B9540.741BF0"), [0; 7]);
        assert_eq!(r635li_4b9540_percent(0.5), 0);
        assert_eq!(r635li_4b9540_percent(1.0), 100);
        assert_eq!(r635li_4b9540_percent(0.0), -100);
        assert_eq!(r635li_4b9540_percent(0.25), -50);
        assert_eq!(r635li_4b9540_percent(0.75), 50);
        assert_eq!(r635li_4b9540_arrow_color(true, false), (-7307136, 0x444444));
        assert_eq!(r635li_4b9540_arrow_color(false, true), (-1, 0xFFFFFF));
        assert_eq!(
            r635li_4b9540_arrow_color(false, false),
            (-13305387, 0xFFFFFF)
        );
        assert_eq!(r635li_4b9540_center(10, 6), 13);
        assert_eq!(r635li_4b9540_baseline(13), -1);
    }

    #[test]
    fn r635li_529580_quad_test() {
        assert_eq!(obs("529580.7C3D44"), [0; 7]);
        assert_eq!(
            obs("529580.828FD8"),
            [
                0x053D_DCA0,
                0x02A4_FD40,
                0x02AC_CE80,
                0x02A6_D940,
                0x02A4_DEE0,
                0x02A1_1A20,
                0x029B_3620
            ]
        );
        assert_eq!(
            obs("529580.828FD0"),
            [
                0x053A_1A10,
                0x02A1_1A10,
                0x02AC_1A10,
                0x02A3_1A10,
                0x02A1_1A10,
                0x02A1_1A10,
                0x0299_1A10
            ]
        );
        assert_eq!(obs("529580.828FD4"), [0x007F_FF9C; 7]);
        assert_eq!(obs("529580.7C3D3C"), [0; 7]);
        assert_eq!(obs("529580.5B0950")[0], 0x44B4_DA6E);
        assert_eq!(obs("529580.5B0950")[2], 0xC3A2_F4D0);
        assert_eq!(obs("529580.5B0954")[0], 0xC4B4_DA6E);
        assert_eq!(obs("529580.5BF300"), [0x3F80_0000; 7]);
        assert_eq!(obs("529580.680F78"), [0; 7]);
        assert_eq!(obs("529580.680F94"), [0x3F80_0000; 7]);
        assert_eq!(obs("529580.680F80")[0], 0x42F0_0000);
        assert_eq!(obs("529580.680F80")[2], 0);
        assert_eq!(obs("529580.680F84")[0], 0x44FF_0000);
        assert_eq!(obs("529580.680F98")[0], 0x44F0_0000);
        assert_eq!(obs("529580.680F9C")[0], 0x447F_0000);
        assert_eq!(obs("529580.59EFF1"), [0x3F00_0000; 7]);
        assert_eq!(
            obs("529580.87F76C"),
            [0x0D, 0x3B, 0x3A, 0x38, 0x35, 0, 0x39]
        );
        assert_eq!(R635LI_529580_RECORDS, 600);
        assert_eq!(R635LI_529580_VERTEX_BYTES, 192);
        assert!(!r635li_529580_bail(0x053D_DCA0, 0x053A_1A10, 0x007F_FF9C));
        assert!(r635li_529580_bail(0x100, 0x0, 0x100));
        assert_eq!(r635li_529580_next(0x02A1_1A20, 1), 0x02A1_1AE0);
        assert_eq!(r635li_529580_next(0x20, 1), (0x20 + 192 + 31) & !31);
        assert!(!r635li_529580_visible(1.0, 1.0, 1.0));
        assert!(!r635li_529580_visible(2.0, 2.0, 1.0));
        assert!(r635li_529580_visible(2.0, 3.0, 1.0));
        assert!(!r635li_529580_visible(0.5, 100.0, 1.0));
        assert_eq!(r635li_529580_inv(2.0), 0.5);
        assert_eq!(r635li_529580_inv(0.0), 65536.0);
        let inv_z_bits = 0x3F00_0000; // 0.5f: inside the near plane
        let zmax_bits = 0x3F80_0000; // dword_680F94 = 1.0f bits in all 7 dumps
        assert_eq!(
            r635li_529580_clip(5, 5, inv_z_bits, 0, 100, 0, 100, zmax_bits),
            0
        );
        assert_eq!(
            r635li_529580_clip(-1, 5, inv_z_bits, 0, 100, 0, 100, zmax_bits),
            1
        );
        assert_eq!(
            r635li_529580_clip(101, 5, inv_z_bits, 0, 100, 0, 100, zmax_bits),
            2
        );
        assert_eq!(
            r635li_529580_clip(5, -1, inv_z_bits, 0, 100, 0, 100, zmax_bits),
            8
        );
        assert_eq!(
            r635li_529580_clip(5, 101, inv_z_bits, 0, 100, 0, 100, zmax_bits),
            4
        );
        // y == yhi is inside; bit 16 is the reciprocal-depth test only.
        assert_eq!(
            r635li_529580_clip(5, 100, inv_z_bits, 0, 100, 0, 100, zmax_bits),
            0
        );
        assert_eq!(
            r635li_529580_clip(5, 50, zmax_bits, 0, 100, 0, 100, zmax_bits),
            16
        );
        assert_eq!(
            r635li_529580_clip(5, 50, zmax_bits + 1, 0, 100, 0, 100, zmax_bits),
            16
        );
        assert_eq!(r635li_529580_clip(5, 50, -1, 0, 100, 0, 100, zmax_bits), 16);
    }

    #[test]
    fn r635li_42d2e0_gauge_test() {
        assert_eq!(obs("42D2E0.5AEBF4"), [1; 7]);
        assert_eq!(obs("42D2E0.7C4CE4"), [0; 7]);
        assert_eq!(obs("42D2E0.7C4BEC"), [0; 7]);
        assert_eq!(obs("42D2E0.7C4BE4"), [0; 7]);
        assert_eq!(obs("42D2E0.5CEFD4"), [0; 7]);
        assert_eq!(obs("42D2E0.5CEFD0"), [0; 7]);
        assert_eq!(obs("42D2E0.5CF040"), [0; 7]);
        assert_eq!(obs("42D2E0.7C4CD4"), [0; 7]);
        assert_eq!(
            obs("42D2E0.7C3D04"),
            [0x64, 0x64, 0x64, 0x64, 0x64, 0x61, 0x61]
        );
        assert_eq!(obs("42D2E0.5CEFE4"), [0; 7]);
        assert_eq!(
            obs("42D2E0.5CEFE0"),
            [0x55, 0x55, 0x55, 0x55, 0x55, 0, 0x55]
        );
        assert_eq!(obs("42D2E0.592535lo"), [0xCCCC_CCCD; 7]);
        assert_eq!(obs("42D2E0.59253Dlo"), [0; 7]);
        assert_eq!(obs("42D2E0.592545lo"), [0; 7]);
        assert_eq!(obs("42D2E0.5CF094"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r635li_42d2e0_full_scale(false), 5625);
        assert_eq!(r635li_42d2e0_full_scale(true), 10000);
        assert_eq!(r635li_42d2e0_gears(0.0), 8);
        assert_eq!(r635li_42d2e0_gears(7.9), 8);
        assert_eq!(r635li_42d2e0_gears(8.0), 7);
        assert_eq!(r635li_42d2e0_gears(100.0), 3);
        assert_eq!(r635li_42d2e0_fade(10000, 10000), 0);
        assert_eq!(r635li_42d2e0_fade(0, 10000), 127);
        assert_eq!(r635li_42d2e0_fade(5000, 10000), 63);
        assert_eq!(r635li_42d2e0_throttle(65536, 50), 50);
        assert_eq!(r635li_42d2e0_throttle(65536, 200), 100);
        assert_eq!(r635li_42d2e0_throttle(0, 50), 0);
        assert_eq!(r635li_42d2e0_throttle(65536, -5), 0);
        assert_eq!(r635li_42d2e0_blend(127, 100, 127), 126);
        assert_eq!(r635li_42d2e0_blend(0, 100, 127), 0);
        assert_eq!(r635li_42d2e0_blend(127, 0, 127), 38);
        assert_eq!(r635li_42d2e0_blend(127, -100, 127), 0);
        assert_eq!(r635li_42d2e0_pulse(0, true), 30);
        assert_eq!(r635li_42d2e0_pulse(30, true), 0);
        assert_eq!(r635li_42d2e0_pulse(30, false), 0);
        assert_eq!(r635li_42d2e0_cycle(0, 5), 1);
        assert_eq!(r635li_42d2e0_cycle(4, 5), 0);
        assert_eq!(r635li_42d2e0_mix(127, 100, 85), (100 * 110 * 127) >> 14);
    }
}
