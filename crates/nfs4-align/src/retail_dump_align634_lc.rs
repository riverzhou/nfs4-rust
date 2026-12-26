//! Round 634 Batch LC -- dump-numeric alignment of 24 functions (1126..1247 B, T2).
//!
//! Evidence is restricted to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`).
//!
//! All 24 code ranges are byte-identical in 7/7 dumps (28543 bytes total).
//! `R634LC_OBS` holds the observed value in each of the seven dumps in `R634LC_DUMPS`
//! order; the constant tables and tests below are table-driven over those values.

#![allow(dead_code)]

pub const R634LC_DUMPS: [&str; 7] = crate::common::DUMPS;

pub type R634LcFn = crate::common::FnMeta;

pub const R634LC_FUNCS: [R634LcFn; 24] = [
    R634LcFn {
        name: "sub_4B2750",
        ea: 0x004B2750,
        size: 1126,
        sha256: "f6ca8bc25e32ea42da99db5d8cf275d9f432675fcaa1a97c7712c495f4a1cb5f",
        fnv64: 0xDE5A365E_4C837F0B,
        semantic: concat!(
            "menu text list renderer: leading-0x80 entry gets '<...>' brackets, y advances by glyph ",
            "height + 5, entry index clipped to (end>>16)-1, scrollbar uses ",
            "word94/word88/word92/word102 and ARGB ",
            "0xFFAA0000/0xFFAA00AA/0xFF505050/0xFFAA5000/0xFFAAAAAA"
        ),
        test: "r634lc_4b2750_list",
    },
    R634LcFn {
        name: "sub_5365A0",
        ea: 0x005365A0,
        size: 1131,
        sha256: "25dbc1f798f6d2cd96b17aa36fb1d6ce2cc83a433c0248c7585a47466dea06cb",
        fnv64: 0x348A86D8_1590371D,
        semantic: concat!(
            "ticker row loop: only when tick bit0 clear and mode 729284==0; rows from 8ACED2[5*id] ",
            "start/end, rectangles from 8AA5C4/8AA5C0, per-corner clip code 16/8/4/1/2 against ",
            "680F78..94, 4 sub-rects 5C2EBC..5C2F28, resets to 0/-1/1.0"
        ),
        test: "r634lc_5365a0_ticker",
    },
    R634LcFn {
        name: "sub_51CF00",
        ea: 0x0051CF00,
        size: 1134,
        sha256: "d82d891d6e8664289624af3cbe9b79f62aa0c930f42bbe5924e8e620cce9479d",
        fnv64: 0x47BA063B_2776F9C0,
        semantic: concat!(
            "menu input command: gate 7C4BEC>=2 && 7C4BE4<=1; key repeat delay +5 same / +15 new from ",
            "9E6D54; click codes 9->1, 10->2, 11->3, 32->4; queue word_82650C handles 8264EC state ",
            "11; node count 661A70 sets +684=1"
        ),
        test: "r634lc_51cf00_keys",
    },
    R634LcFn {
        name: "sub_521E80",
        ea: 0x00521E80,
        size: 1140,
        sha256: "e67cc2c3495e732eb71890d17f560ed412957625976e26b46c147cb86c0eccf4",
        fnv64: 0x21239395_49C38C3B,
        semantic: concat!(
            "hud icon pass: index 43ADC0>>3, table 5E05B4+378*idx+45, scale 59ED2D/59ED31 and range ",
            "59ED39, world rows at 867504 stride 13844, emits 192-byte records 828FD8 aligned to 32, ",
            "capacity 828FD4, dispatch 8287C8"
        ),
        test: "r634lc_521e80_icons",
    },
    R634LcFn {
        name: "sub_496D90",
        ea: 0x00496D90,
        size: 1143,
        sha256: "05c9df68b7e98df2ab12648dd83192bf4487315de4633538795ad2e705329f09",
        fnv64: 0x9785BACC_47B50008,
        semantic: concat!(
            "menu text label: flag 0x20 delegates 4967E0; flag 0x10 gives height 160 vs 250, text ",
            "positions offset by float 88/92 plus flt_59761C/597628, color 0xFF006D01.. / 0xFF6D0000, ",
            "dim via 490430, fade 0.3 vs 0.0, state at +108/+116"
        ),
        test: "r634lc_496d90_label",
    },
    R634LcFn {
        name: "sub_4949B0",
        ea: 0x004949B0,
        size: 1147,
        sha256: "c6f4a559af5e4bff605a96ab737737f913880883aba0254a2d9b935c33a4e85b",
        fnv64: 0x988E45DB_89439009,
        semantic: concat!(
            "rotated quad sprite loop: 32 records 68 bytes at 72945C, progress = cur/total, alpha = ",
            "f10*(1-t)+f9, zero scale replaced by 0x37800080, w=1 scale, quad corners from ",
            "(x+-v19,y+-v18) with clip code per corner, draw 454E60 and atlas 469170"
        ),
        test: "r634lc_4949b0_quads",
    },
    R634LcFn {
        name: "sub_427E10",
        ea: 0x00427E10,
        size: 1149,
        sha256: "8650ae88f3bcb8e117e80189003802822b22218e90c75d585230496f7363b1f2",
        fnv64: 0x1C0EEB_2F2434C4,
        semantic: concat!(
            "racer progress bar: v30=127*(total-prev)/total with total=i16(v37)^2, table ",
            "5CF1F8[2*((flag?34:20)+ctx[4])], sentinel ids FFFE/FFFD/FFFC, linear interpolation ",
            "v30*(b-cur)/(b-a), visibility byte 5CEF98[v36]=1, fallback 42CDF0"
        ),
        test: "r634lc_427e10_racer",
    },
    R634LcFn {
        name: "sub_412A00",
        ea: 0x00412A00,
        size: 1151,
        sha256: "3ad016a6f97ebcc57ce60c9108ef091115cfcf7f95286a2e04ca63072c86a5f8",
        fnv64: 0x448C7C5A_CD51D83E,
        semantic: concat!(
            "viv speech loader: gate 5AEBF4, path '%s%s.viv' with prefix table off_5ACE28/5ACE58 from ",
            "cup 7C3C10 and menu 7C4CE4, 100-roll <15 forces 99, 'IPspchA/N' names, loads BNK via ",
            "510890 and 4 cop .pat slots, records into 5CCB98/5CF098"
        ),
        test: "r634lc_412a00_speech",
    },
    R634LcFn {
        name: "sub_511790",
        ea: 0x00511790,
        size: 1176,
        sha256: "9999e7ee76622ef4a820629af86d965d0badf2910df217c8022f58787f04d54b",
        fnv64: 0x865F9F4C_2C14B5D3,
        semantic: concat!(
            "racer texture animation: elapsed=(853B5C-853B64)/120 clamped at 0; phase 511F40()-3 ",
            "switch clears per-racer flag slots in 36-dword arrays 8294DC.., index 5BEE84[8294D4], ",
            "racer count 7C4D28, 32 bits per racer, fallback 512880"
        ),
        test: "r634lc_511790_texture_phase",
    },
    R634LcFn {
        name: "sub_461430",
        ea: 0x00461430,
        size: 1180,
        sha256: "f83a805c86d74e7a9dd442894e53fe7dc25da1399573cf8cbd1a9ae8f01fff21",
        fnv64: 0x98E1705F_D038ADAD,
        semantic: concat!(
            "track marker draw: count at caller[1100]+88, 64-byte records, char +2600 in HTRSBP, ",
            "+2601 ARGB palette (white/red/yellow/0xE4A000), +2604 digit*flt_593B6D(0.2) glyph size, ",
            "lighting via 4E9C80/5470C0, tick masks 853B5C, heading H also draws glow"
        ),
        test: "r634lc_461430_markers",
    },
    R634LcFn {
        name: "sub_4D24C0",
        ea: 0x004D24C0,
        size: 1180,
        sha256: "e2fc69a3b794d0ac5b6290a5a4457ee5b55a98eb5cc485bc3e2064e91252836b",
        fnv64: 0xD3195D62_983ADE78,
        semantic: concat!(
            "leaderboard time state: clock from 52F950/52FB30, scale 7CB078..7CB08C, /853A9C and ",
            "/853A98, buffer 80BB10 (unk_59986D), 5 rows via 4CEF40(7,j) and (8,j), labels '99 ",
            "%s'/'999 %s', players 661A64, flag 7C4D40"
        ),
        test: "r634lc_4d24c0_board",
    },
    R634LcFn {
        name: "sub_5203D0",
        ea: 0x005203D0,
        size: 1195,
        sha256: "5dd829256ab0263755aa99d670df1c5567b248708da9c07c64755a5daabed0ff",
        fnv64: 0xFF1706ED_290D3FE4,
        semantic: concat!(
            "table rows draw: font flt_7CB074, 4 fixed rows 520E40*, row loop over 741404 with 4A5850 ",
            "records, type 171 in {1,3,4} picks 0xFFAA0000/0xFFFFFFFF, bar at +504 bit4, lap 500..599 ",
            "suppresses text, numeric +172/+173, stride [7]"
        ),
        test: "r634lc_5203d0_rows",
    },
    R634LcFn {
        name: "sub_508D70",
        ea: 0x00508D70,
        size: 1199,
        sha256: "fee05b6769cf4609b4ec9d4d31ebb1524f4d641fc3cd0f9323b25a7aeac8a888",
        fnv64: 0x8D81CBC9_D7E82217,
        semantic: concat!(
            "racer draw setup: style 5BECFC/5BED00 = 256, copies 12 floats 5BED04..0C ",
            "(0.18,0.19,0.19) into +651..662, racer count 661A60, label table 7C4D78 stride 28, name ",
            "lookup 4EDAE0 for hlfw/mlfw/hrfw/mrfw/hrrw/mlrw/hlrw/mrrw, +646 handle, +692 mode 1/2"
        ),
        test: "r634lc_508d70_setup",
    },
    R634LcFn {
        name: "sub_54FED0",
        ea: 0x0054FED0,
        size: 1207,
        sha256: "458ef3cefbfde5ff8b572419874dc0c63a12272e97e59cd3bae20f85232a5e59",
        fnv64: 0x434CB61C_788D177A,
        semantic: concat!(
            "display/video init state machine: 1079 0->1, +1124 bit0x10, +1126 bit8, ",
            "+1077/+1078/+1079=2 on 1122, flag byte1 0x40/0x08 plus 0x02 for default 9ED650, 54F3F0 ",
            "creates, +274..277 objects, 56A9E0 keys -1/-2, error text 5C5A24"
        ),
        test: "r634lc_54fed0_init",
    },
    R634LcFn {
        name: "sub_446ED0",
        ea: 0x00446ED0,
        size: 1212,
        sha256: "c32864f581a45a0029080462e6f28a5ad8ca3af3ae5cea3bccf88539c6b70f98",
        fnv64: 0xB66B1C0B_78820062,
        semantic: concat!(
            "192-segment ring: colours 6760B8/BC/C0 and 5C3A30/34/38, 92 object expands edges by ",
            "v14/v16*depth, colour mask from field 212 <<8 with 0x7F00FF00, ring 6723F4 stride 32 ",
            "+6144, tables 675FF4 (group i>>3) / 6753F4 / 6759F4, quad 454E60, tick 8287C0"
        ),
        test: "r634lc_446ed0_ring",
    },
    R634LcFn {
        name: "sub_4252B0",
        ea: 0x004252B0,
        size: 1213,
        sha256: "610b2e6503cf20fe164e2db38e3f80a049a13ae0e63046d71f01fc1d46b17f8a",
        fnv64: 0xE132E265_338923AA,
        semantic: concat!(
            "random effect trigger: field 248 windows 550..575, 30..50, 3..10 (1476<=5), 890..893 ",
            "(1476<=4 / >=9), long windows 60..150/350..535/580..670/760..870/915..1070; roll %8000 ",
            "above 7950/7942/7854/7884, 0x7F random id, 42E1F0, mode 7C4BEC==1 skips roll"
        ),
        test: "r634lc_4252b0_windows",
    },
    R634LcFn {
        name: "sub_5121D0",
        ea: 0x005121D0,
        size: 1213,
        sha256: "035c0066674980e1a4b093ac1b9b70d92a437ef90a12d11e09c405a3d9b7fcbe",
        fnv64: 0xB837D7D5_F3635DBA,
        semantic: concat!(
            "menu controller: mode 7C4BEC==1 -> two players else one; pending 8290C0/8290C4/8290B8, ",
            "timer 8290BC (8/24), selector 8290C8 cases 0..4, sub 8290B0 wraps mod 4, toggle 8290AC ",
            "^=1, slot (B8+1)%9, ids 5BEE60=15, map 5BEE84, key probes 75/77/80/28/72, 32-bit flags"
        ),
        test: "r634lc_5121d0_controller",
    },
    R634LcFn {
        name: "sub_424160",
        ea: 0x00424160,
        size: 1215,
        sha256: "9cacb33e1d4b8067b15213167dc9e8e5ef37f2071560353cd36e9e2e6cec2788",
        fnv64: 0x4B0D0A26_C2ECC2F6,
        semantic: concat!(
            "dust/spark effect: mode 7C4BEC==1 uses mask 0x3FFF / 0xC000, ring 5CEBC0 stride 28 word ",
            "+4 countdown, window 300..500 spawn, roll %8000 (0x1F40), spark power = ",
            "127*(v23-dist2)/v23 with v23=(10000 or 5625)>>2, 0x1F2C threshold, 5922BD scale, dir ",
            "5AE5D0, flags 5CEBB0/5CEBB4, cup 7C4CE4"
        ),
        test: "r634lc_424160_sparks",
    },
    R634LcFn {
        name: "sub_554A80",
        ea: 0x00554A80,
        size: 1218,
        sha256: "d5b8a2ea1845f844101ccaa198785230bd9dfaa4080df86f906ff9b8fc820c73",
        fnv64: 0x140A8C76_31FF2CF9,
        semantic: concat!(
            "blitter: mode 5C448C==16/15 16-bit alpha blend (5C451C+84 / +20), ==8 delegates 56E8EC, ",
            "else 4/8bpp via 56E660; clip 5C447C..88; rows 5C449C stride 5C4498, base 5C4490, xoff ",
            "5C44A0, (a5+1)>>1 pairs, guard 5C448E/9EDA94"
        ),
        test: "r634lc_554a80_blitter",
    },
    R634LcFn {
        name: "sub_533A80",
        ea: 0x00533A80,
        size: 1238,
        sha256: "563c89619fd3faa92ce839fbf55d3afd50bf0d9bdb93e31e7223ddd322903492",
        fnv64: 0xF908006_792CDCB6,
        semantic: concat!(
            "sfx texture load: builds '%ssfx.fsh', loads lin0..lin9, shad/csha, skd0/skd1/skdg, ",
            "glw0..glw7, tchr, spkb, mouse/cursor set, ghst; transforms ",
            "5BCEFC+F00+F04+F08*5A962C/34/3C/44, flags |=4 on 64F9D8[12*i], |=8 on 8AA3A8/CC/D8, ",
            "colors 7C4D8C..8E"
        ),
        test: "r634lc_533a80_sfx",
    },
    R634LcFn {
        name: "sub_4A6F90",
        ea: 0x004A6F90,
        size: 1240,
        sha256: "75392fc3333321c4db485cc1b9090e314fcbc0fa93b53396ada2fc5e1fcadbad",
        fnv64: 0x1C123184_79244764,
        semantic: concat!(
            "menu row draw: guard +116, flag 0x20 from +122 word, brightness 4AA380, colour ",
            "(v14<<24)+545221 and +277399, gradient 536110/536A10, rows +108 at 16 pitch from word ",
            "table 5B9256+2*(+92>>16) +72, selected row 0x800851C5"
        ),
        test: "r634lc_4a6f90_row",
    },
    R634LcFn {
        name: "sub_470EF0",
        ea: 0x00470EF0,
        size: 1244,
        sha256: "db30b671720ff7a23c060d9cc5b3f0796a2346c4efbb56a147efb2f7d737dab7",
        fnv64: 0x34A876F0_4AD9D2CC,
        semantic: concat!(
            "race tune menu sync: mode 729284, menu 5CEA70==3 -> 5CEA78 count, list ",
            "word_5B465A[i]=674+i up to 24, resets 7C3CF8/7C3CEC, labels via 47EE80 (6 tune strings), ",
            "change handlers on 7C3D0C/7C3CE4/7C3CE8/7C3CEC/7C3CF4/7C3CF8, 15 racer calls, 689DEC"
        ),
        test: "r634lc_470ef0_tune_menu",
    },
    R634LcFn {
        name: "sub_4BE620",
        ea: 0x004BE620,
        size: 1245,
        sha256: "792a5704f3c3bbe170775a5d990288cca39ec9c436916c7cbc8df22815dcce61",
        fnv64: 0x2D9F8047_127830D4,
        semantic: concat!(
            "slider control: count 741404>1 && 52C380==0 gate; 4 hit slots via 4EC990; click 13 sets ",
            "+164 0..3; keys 19712/19200 step +-1 clamped 0..3, 18688/20736 adjust word 162 bounded ",
            "by +160+96>>16 < count; cursor 821B30/34 = left+3*w/4, top+h/2"
        ),
        test: "r634lc_4be620_slider",
    },
    R634LcFn {
        name: "sub_49AFA0",
        ea: 0x0049AFA0,
        size: 1247,
        sha256: "60b4ab3477162c563244ebb0a0a5a6f2d3178d90199b0442d14a79522a6b15b5",
        fnv64: 0xE7CFD73F_20DA1B75,
        semantic: concat!(
            "menu metric helper: kind 1 -> 45/70/100/72 by sub index, 2->5, 3->4, 4->30, 5 text at ",
            "centre (w/2+left or left+3, y=top+h/2-5) with colours 0xFF004A96/0xFF34F9D5/0xFFFFFFFF, ",
            "kind6 table 7C4830+380*(byte1)+20*72B40C, kind8->2, widths 5/3/3/5"
        ),
        test: "r634lc_49afa0_metrics",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R634LcObs {
    pub label: &'static str,
    pub ea: u32,
    pub v: [u32; 7],
}

pub const R634LC_OBS: [R634LcObs; 230] = [
    R634LcObs {
        label: "4B2750.str",
        ea: 0x00598727,
        v: [65, 65, 65, 65, 65, 65, 65],
    },
    R634LcObs {
        label: "4B2750.line",
        ea: 0x00741A58,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "4B2750.code",
        ea: 0x004B2750,
        v: [
            2304069971, 2304069971, 2304069971, 2304069971, 2304069971, 2304069971, 2304069971,
        ],
    },
    R634LcObs {
        label: "5365A0.tick",
        ea: 0x008287C0,
        v: [8, 8, 8, 8, 8, 8, 8],
    },
    R634LcObs {
        label: "5365A0.mode",
        ea: 0x00729284,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "5365A0.clipL",
        ea: 0x00680F78,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5365A0.clipR",
        ea: 0x00680F7C,
        v: [
            1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936,
        ],
    },
    R634LcObs {
        label: "5365A0.clipT",
        ea: 0x00680F80,
        v: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R634LcObs {
        label: "5365A0.clipB",
        ea: 0x00680F84,
        v: [
            1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656,
        ],
    },
    R634LcObs {
        label: "5365A0.clipFar",
        ea: 0x00680F94,
        v: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LcObs {
        label: "5365A0.initXLo",
        ea: 0x005C2EB4,
        v: [
            1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960,
        ],
    },
    R634LcObs {
        label: "5365A0.initXHi",
        ea: 0x005C2EB8,
        v: [
            931135616, 931135616, 931135616, 931135616, 931135616, 931135616, 931135616,
        ],
    },
    R634LcObs {
        label: "5365A0.rows",
        ea: 0x008ACED2,
        v: [
            4294901760, 4294901760, 4294901760, 4294901760, 4294901760, 4294901760, 4294901760,
        ],
    },
    R634LcObs {
        label: "5365A0.rects",
        ea: 0x008ACEC4,
        v: [171, 171, 171, 171, 171, 171, 171],
    },
    R634LcObs {
        label: "5365A0.cell",
        ea: 0x008AA5C4,
        v: [64, 64, 64, 64, 64, 64, 64],
    },
    R634LcObs {
        label: "5365A0.cell2",
        ea: 0x008AA5C0,
        v: [4148, 4148, 4148, 4148, 4148, 4148, 4148],
    },
    R634LcObs {
        label: "5365A0.box",
        ea: 0x005C2F1C,
        v: [
            1164181504, 1164181504, 1164181504, 1164181504, 1164181504, 1135706112, 1164181504,
        ],
    },
    R634LcObs {
        label: "51CF00.mode",
        ea: 0x007C4BEC,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "51CF00.gate",
        ea: 0x007C4BE4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "51CF00.queue",
        ea: 0x0082650C,
        v: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LcObs {
        label: "51CF00.count",
        ea: 0x007C4D48,
        v: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LcObs {
        label: "51CF00.tick",
        ea: 0x009E6D54,
        v: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R634LcObs {
        label: "51CF00.key",
        ea: 0x00855444,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "51CF00.keyAt",
        ea: 0x00855440,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "51CF00.nodes",
        ea: 0x00661A70,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "51CF00.list",
        ea: 0x00661B88,
        v: [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248],
    },
    R634LcObs {
        label: "51CF00.keycode",
        ea: 0x008264CE,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "51CF00.center",
        ea: 0x005BF270,
        v: [0, 0, 0, 0, 0, 1, 0],
    },
    R634LcObs {
        label: "521E80.mode",
        ea: 0x007C3D44,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "521E80.limit",
        ea: 0x00655B9C,
        v: [135, 135, 135, 135, 135, 0, 135],
    },
    R634LcObs {
        label: "521E80.list",
        ea: 0x005E05B4,
        v: [35, 35, 35, 35, 35, 0, 35],
    },
    R634LcObs {
        label: "521E80.dispatch",
        ea: 0x008287C8,
        v: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LcObs {
        label: "521E80.cap",
        ea: 0x00828FD4,
        v: [
            8388508, 8388508, 8388508, 8388508, 8388508, 8388508, 8388508,
        ],
    },
    R634LcObs {
        label: "521E80.base",
        ea: 0x00828FD0,
        v: [
            87693840, 44112400, 44833296, 44243472, 44112400, 44112400, 43588112,
        ],
    },
    R634LcObs {
        label: "521E80.cursor",
        ea: 0x00828FD8,
        v: [
            87940256, 44367168, 44879488, 44489024, 44359392, 44112416, 43726368,
        ],
    },
    R634LcObs {
        label: "521E80.world",
        ea: 0x00867504,
        v: [
            102248312, 58699544, 59421352, 58797944, 58694112, 0, 58175256,
        ],
    },
    R634LcObs {
        label: "521E80.scale",
        ea: 0x0059ED2D,
        v: [
            1050253722, 1050253722, 1050253722, 1050253722, 1050253722, 1050253722, 1050253722,
        ],
    },
    R634LcObs {
        label: "521E80.scaleHi",
        ea: 0x0059ED35,
        v: [
            1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960,
        ],
    },
    R634LcObs {
        label: "521E80.dist",
        ea: 0x0059ED39,
        v: [
            1123024896, 1123024896, 1123024896, 1123024896, 1123024896, 1123024896, 1123024896,
        ],
    },
    R634LcObs {
        label: "521E80.low",
        ea: 0x0086FA90,
        v: [
            1086324736, 1086324736, 1086324736, 1086324736, 1086324736, 0, 1086324736,
        ],
    },
    R634LcObs {
        label: "496D90.yOff1",
        ea: 0x0059761C,
        v: [
            3235905536, 3235905536, 3235905536, 3235905536, 3235905536, 3235905536, 3235905536,
        ],
    },
    R634LcObs {
        label: "496D90.yOff2",
        ea: 0x00597628,
        v: [
            3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472,
        ],
    },
    R634LcObs {
        label: "496D90.tick",
        ea: 0x008287C0,
        v: [8, 8, 8, 8, 8, 8, 8],
    },
    R634LcObs {
        label: "496D90.code",
        ea: 0x00496D90,
        v: [
            1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707,
        ],
    },
    R634LcObs {
        label: "4949B0.list",
        ea: 0x0072945C,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "4949B0.scaleX",
        ea: 0x005B0950,
        v: [
            1152703086, 1152703086, 3282236624, 1152703086, 1152703086, 1141543023, 1152703086,
        ],
    },
    R634LcObs {
        label: "4949B0.scaleY",
        ea: 0x005B0954,
        v: [
            3300186734, 3300186734, 3282236624, 3300186734, 3300186734, 3289026671, 3300186734,
        ],
    },
    R634LcObs {
        label: "4949B0.clipL",
        ea: 0x00680F78,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "4949B0.clipR",
        ea: 0x00680F7C,
        v: [
            1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936,
        ],
    },
    R634LcObs {
        label: "4949B0.clipT",
        ea: 0x00680F80,
        v: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R634LcObs {
        label: "4949B0.clipB",
        ea: 0x00680F84,
        v: [
            1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656,
        ],
    },
    R634LcObs {
        label: "4949B0.clipFar",
        ea: 0x00680F94,
        v: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LcObs {
        label: "4949B0.ox",
        ea: 0x00680F98,
        v: [
            1156579328, 1156579328, 1155698688, 1156579328, 1156579328, 1134559232, 1156579328,
        ],
    },
    R634LcObs {
        label: "4949B0.oy",
        ea: 0x00680F9C,
        v: [
            1149173760, 1149173760, 1120927744, 1149173760, 1149173760, 1131413504, 1149173760,
        ],
    },
    R634LcObs {
        label: "4949B0.code",
        ea: 0x004949B0,
        v: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LcObs {
        label: "427E10.obj",
        ea: 0x005AE5E0,
        v: [
            6692268, 6692268, 6692268, 6692268, 6692268, 6090628, 6692268,
        ],
    },
    R634LcObs {
        label: "427E10.colour",
        ea: 0x005CF1F8,
        v: [
            4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 0, 4294967295,
        ],
    },
    R634LcObs {
        label: "427E10.vis",
        ea: 0x005CEF98,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "427E10.code",
        ea: 0x00427E10,
        v: [
            1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707,
        ],
    },
    R634LcObs {
        label: "412A00.gate",
        ea: 0x005AEBF4,
        v: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LcObs {
        label: "412A00.tblA",
        ea: 0x005ACE28,
        v: [
            5840304, 5840304, 5840304, 5840304, 5840304, 5840304, 5840304,
        ],
    },
    R634LcObs {
        label: "412A00.tblB",
        ea: 0x005ACE58,
        v: [
            5840340, 5840340, 5840340, 5840340, 5840340, 5840340, 5840340,
        ],
    },
    R634LcObs {
        label: "412A00.voice",
        ea: 0x005CF0A0,
        v: [
            104131112, 60582344, 61304152, 60680744, 60576912, 109515976, 60058056,
        ],
    },
    R634LcObs {
        label: "412A00.speech",
        ea: 0x005CCDF8,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "412A00.cup",
        ea: 0x007C3C10,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "412A00.menu",
        ea: 0x007C4CE4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "412A00.t0",
        ea: 0x00591DD4,
        v: [69, 69, 69, 69, 69, 69, 69],
    },
    R634LcObs {
        label: "412A00.t1",
        ea: 0x00591DD6,
        v: [71, 71, 71, 71, 71, 71, 71],
    },
    R634LcObs {
        label: "412A00.t2",
        ea: 0x00591DD8,
        v: [70, 70, 70, 70, 70, 70, 70],
    },
    R634LcObs {
        label: "412A00.t3",
        ea: 0x00591DDA,
        v: [69, 69, 69, 69, 69, 69, 69],
    },
    R634LcObs {
        label: "412A00.t4",
        ea: 0x00591DDC,
        v: [69, 69, 69, 69, 69, 69, 69],
    },
    R634LcObs {
        label: "412A00.t5",
        ea: 0x00591DDE,
        v: [69, 69, 69, 69, 69, 69, 69],
    },
    R634LcObs {
        label: "511790.tick",
        ea: 0x00853B5C,
        v: [559, 466, 468, 669, 674, 0, 470],
    },
    R634LcObs {
        label: "511790.start",
        ea: 0x00853B64,
        v: [512, 512, 512, 512, 512, 0, 512],
    },
    R634LcObs {
        label: "511790.racers",
        ea: 0x007C4D28,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "511790.bits",
        ea: 0x008294DC,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "511790.p0",
        ea: 0x008294E0,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "511790.p1",
        ea: 0x008294F8,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "511790.p2",
        ea: 0x008294FC,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "511790.p3",
        ea: 0x00829500,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "511790.p4",
        ea: 0x00829504,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "511790.p5",
        ea: 0x0082950C,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "511790.p6",
        ea: 0x00829510,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "511790.p7",
        ea: 0x00829524,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "511790.map",
        ea: 0x005BEE84,
        v: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LcObs {
        label: "461430.step",
        ea: 0x00593B6D,
        v: [
            1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 1045220557,
        ],
    },
    R634LcObs {
        label: "461430.thrLo",
        ea: 0x00593B75,
        v: [
            858993459, 858993459, 858993459, 858993459, 858993459, 858993459, 858993459,
        ],
    },
    R634LcObs {
        label: "461430.thrHi",
        ea: 0x00593B79,
        v: [
            3218289459, 3218289459, 3218289459, 3218289459, 3218289459, 3218289459, 3218289459,
        ],
    },
    R634LcObs {
        label: "461430.tick",
        ea: 0x00853B5C,
        v: [559, 466, 468, 669, 674, 0, 470],
    },
    R634LcObs {
        label: "461430.code",
        ea: 0x00461430,
        v: [
            1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707,
        ],
    },
    R634LcObs {
        label: "4D24C0.r0",
        ea: 0x007CB078,
        v: [
            1074790400, 1074790400, 1074790400, 1074790400, 1074790400, 0, 1074790400,
        ],
    },
    R634LcObs {
        label: "4D24C0.r1",
        ea: 0x007CB07C,
        v: [
            1116733440, 1116733440, 1116733440, 1116733440, 1116733440, 0, 1116733440,
        ],
    },
    R634LcObs {
        label: "4D24C0.r2",
        ea: 0x007CB080,
        v: [
            1104674816, 1104674816, 1104674816, 1104674816, 1104674816, 0, 1104674816,
        ],
    },
    R634LcObs {
        label: "4D24C0.r3",
        ea: 0x007CB088,
        v: [
            1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008,
        ],
    },
    R634LcObs {
        label: "4D24C0.r4",
        ea: 0x007CB08C,
        v: [
            1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008,
        ],
    },
    R634LcObs {
        label: "4D24C0.m1",
        ea: 0x0059989F,
        v: [
            1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824,
        ],
    },
    R634LcObs {
        label: "4D24C0.m2",
        ea: 0x005998A3,
        v: [
            1090519040, 1090519040, 1090519040, 1090519040, 1090519040, 1090519040, 1090519040,
        ],
    },
    R634LcObs {
        label: "4D24C0.m3",
        ea: 0x005998A7,
        v: [
            1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616,
        ],
    },
    R634LcObs {
        label: "4D24C0.players",
        ea: 0x00661A64,
        v: [8, 8, 8, 8, 8, 0, 8],
    },
    R634LcObs {
        label: "4D24C0.width",
        ea: 0x00853A98,
        v: [3840, 3840, 3840, 3840, 3840, 640, 3840],
    },
    R634LcObs {
        label: "4D24C0.height",
        ea: 0x00853A9C,
        v: [2160, 2160, 2160, 2160, 2160, 480, 2160],
    },
    R634LcObs {
        label: "4D24C0.clock",
        ea: 0x0080BAF0,
        v: [
            1129840640, 1129840640, 1129840640, 1129840640, 1129840640, 0, 1129840640,
        ],
    },
    R634LcObs {
        label: "4D24C0.clock2",
        ea: 0x0080BAF4,
        v: [
            1107034112, 1107034112, 1107034112, 1107034112, 1107034112, 0, 1107034112,
        ],
    },
    R634LcObs {
        label: "4D24C0.clock3",
        ea: 0x0080BAF8,
        v: [
            1129545728, 1129545728, 1129545728, 1129545728, 1129545728, 0, 1129545728,
        ],
    },
    R634LcObs {
        label: "4D24C0.clock4",
        ea: 0x0080BAFC,
        v: [
            1114832896, 1114832896, 1114832896, 1114832896, 1114832896, 0, 1114832896,
        ],
    },
    R634LcObs {
        label: "4D24C0.buf",
        ea: 0x0080BB10,
        v: [45, 45, 45, 45, 45, 0, 45],
    },
    R634LcObs {
        label: "4D24C0.flag",
        ea: 0x007C4D40,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5203D0.font",
        ea: 0x007CB074,
        v: [
            1076677837, 1076677837, 1076677837, 1076677837, 1076677837, 0, 1076677837,
        ],
    },
    R634LcObs {
        label: "5203D0.count",
        ea: 0x00741404,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5203D0.count2",
        ea: 0x00741408,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5203D0.code",
        ea: 0x005203D0,
        v: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LcObs {
        label: "508D70.styleA",
        ea: 0x005BECFC,
        v: [256, 256, 256, 256, 256, 256, 256],
    },
    R634LcObs {
        label: "508D70.styleB",
        ea: 0x005BED00,
        v: [256, 256, 256, 256, 256, 128, 256],
    },
    R634LcObs {
        label: "508D70.vec0",
        ea: 0x005BED04,
        v: [
            1043878380, 1043878380, 1043878380, 1043878380, 1043878380, 1043878380, 1043878380,
        ],
    },
    R634LcObs {
        label: "508D70.vec1",
        ea: 0x005BED08,
        v: [
            1044549468, 1044549468, 1044549468, 1044549468, 1044549468, 1044549468, 1044549468,
        ],
    },
    R634LcObs {
        label: "508D70.vec2",
        ea: 0x005BED0C,
        v: [
            1044549468, 1044549468, 1044549468, 1044549468, 1044549468, 1044549468, 1044549468,
        ],
    },
    R634LcObs {
        label: "508D70.racers",
        ea: 0x00661A60,
        v: [8, 8, 8, 8, 8, 0, 8],
    },
    R634LcObs {
        label: "508D70.list",
        ea: 0x00661A88,
        v: [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248],
    },
    R634LcObs {
        label: "508D70.label",
        ea: 0x007C4D78,
        v: [10, 10, 10, 10, 10, 10, 10],
    },
    R634LcObs {
        label: "508D70.off",
        ea: 0x008AA358,
        v: [4148, 4148, 4148, 4148, 4148, 0, 4148],
    },
    R634LcObs {
        label: "508D70.mode",
        ea: 0x007C3C00,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "54FED0.lock",
        ea: 0x005C3A24,
        v: [
            11800544, 2035680, 2035680, 42930144, 2035680, 11014112, 2035680,
        ],
    },
    R634LcObs {
        label: "54FED0.def",
        ea: 0x009ED650,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "54FED0.cb",
        ea: 0x005C5974,
        v: [
            5615488, 5615488, 5615488, 5615488, 5615488, 5615488, 5615488,
        ],
    },
    R634LcObs {
        label: "54FED0.msg",
        ea: 0x005C5A24,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "54FED0.tmpl",
        ea: 0x005C44E0,
        v: [
            1464421956, 1464421956, 1464421956, 1464421956, 1464421956, 1464421956, 1464421956,
        ],
    },
    R634LcObs {
        label: "54FED0.err",
        ea: 0x005AA118,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.tick",
        ea: 0x008287C0,
        v: [8, 8, 8, 8, 8, 8, 8],
    },
    R634LcObs {
        label: "446ED0.a0",
        ea: 0x006760B8,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.a1",
        ea: 0x006760BC,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.a2",
        ea: 0x006760C0,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.c0",
        ea: 0x005C3A30,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.c1",
        ea: 0x005C3A34,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.c2",
        ea: 0x005C3A38,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.ring",
        ea: 0x006723F4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.grp",
        ea: 0x00675FF4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.xs",
        ea: 0x006753F4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.ys",
        ea: 0x006759F4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "446ED0.code",
        ea: 0x00446ED0,
        v: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LcObs {
        label: "4252B0.mode",
        ea: 0x007C4BEC,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "4252B0.code",
        ea: 0x004252B0,
        v: [
            2304071249, 2304071249, 2304071249, 2304071249, 2304071249, 2304071249, 2304071249,
        ],
    },
    R634LcObs {
        label: "5121D0.mode",
        ea: 0x007C4BEC,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5121D0.cur",
        ea: 0x008290C4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5121D0.pending",
        ea: 0x008290C0,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5121D0.timer",
        ea: 0x008290BC,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5121D0.slot",
        ea: 0x008290B8,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5121D0.result",
        ea: 0x008290C8,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5121D0.sub",
        ea: 0x008290B0,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5121D0.toggle",
        ea: 0x008290AC,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "5121D0.ids",
        ea: 0x005BEE60,
        v: [15, 15, 15, 15, 15, 15, 15],
    },
    R634LcObs {
        label: "5121D0.map",
        ea: 0x005BEE84,
        v: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LcObs {
        label: "5121D0.sel",
        ea: 0x008294CC,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "5121D0.bits",
        ea: 0x008294DC,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "424160.mode",
        ea: 0x007C4BEC,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "424160.mode2",
        ea: 0x007C4BE4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "424160.scale",
        ea: 0x005922BD,
        v: [
            931135488, 931135488, 931135488, 931135488, 931135488, 931135488, 931135488,
        ],
    },
    R634LcObs {
        label: "424160.d0",
        ea: 0x005AE5D0,
        v: [
            4293941039, 4293941039, 4293941039, 4293941039, 4293941039, 4293941039, 4293941039,
        ],
    },
    R634LcObs {
        label: "424160.d1",
        ea: 0x005AE5D4,
        v: [756110, 756110, 756110, 756110, 756110, 756110, 756110],
    },
    R634LcObs {
        label: "424160.d2",
        ea: 0x005AE5D8,
        v: [
            4238894393, 4238894393, 4238894393, 4238894393, 4238894393, 4238894393, 4238894393,
        ],
    },
    R634LcObs {
        label: "424160.f0",
        ea: 0x005CEBB0,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "424160.f1",
        ea: 0x005CEBB4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "424160.entry",
        ea: 0x005CEBC0,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "424160.cup",
        ea: 0x007C4CE4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "554A80.mode",
        ea: 0x005C448C,
        v: [16, 16, 16, 16, 16, 16, 16],
    },
    R634LcObs {
        label: "554A80.guard",
        ea: 0x005C448E,
        v: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LcObs {
        label: "554A80.clipL",
        ea: 0x005C447C,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "554A80.clipT",
        ea: 0x005C4480,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "554A80.clipR",
        ea: 0x005C4484,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "554A80.clipB",
        ea: 0x005C4488,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "554A80.base",
        ea: 0x005C4490,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "554A80.row",
        ea: 0x005C449C,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "554A80.xoff",
        ea: 0x005C44A0,
        v: [
            86902832, 43321392, 44042288, 43452464, 43321392, 43321392, 42797104,
        ],
    },
    R634LcObs {
        label: "554A80.stride",
        ea: 0x005C4498,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "554A80.src",
        ea: 0x005C451C,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "554A80.depth",
        ea: 0x009EDA94,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "533A80.s0",
        ea: 0x005BCEFC,
        v: [
            1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000,
        ],
    },
    R634LcObs {
        label: "533A80.s1",
        ea: 0x005BCF00,
        v: [
            1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000,
        ],
    },
    R634LcObs {
        label: "533A80.s2",
        ea: 0x005BCF04,
        v: [
            1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608,
        ],
    },
    R634LcObs {
        label: "533A80.s3",
        ea: 0x005BCF08,
        v: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LcObs {
        label: "533A80.at0lo",
        ea: 0x005A962C,
        v: [
            2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378,
        ],
    },
    R634LcObs {
        label: "533A80.at0hi",
        ea: 0x005A9630,
        v: [
            1070176665, 1070176665, 1070176665, 1070176665, 1070176665, 1070176665, 1070176665,
        ],
    },
    R634LcObs {
        label: "533A80.at1lo",
        ea: 0x005A9634,
        v: [
            2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378,
        ],
    },
    R634LcObs {
        label: "533A80.at1hi",
        ea: 0x005A9638,
        v: [
            1071225241, 1071225241, 1071225241, 1071225241, 1071225241, 1071225241, 1071225241,
        ],
    },
    R634LcObs {
        label: "533A80.at2lo",
        ea: 0x005A963C,
        v: [
            858993459, 858993459, 858993459, 858993459, 858993459, 858993459, 858993459,
        ],
    },
    R634LcObs {
        label: "533A80.at2hi",
        ea: 0x005A9640,
        v: [
            1071854387, 1071854387, 1071854387, 1071854387, 1071854387, 1071854387, 1071854387,
        ],
    },
    R634LcObs {
        label: "533A80.at3lo",
        ea: 0x005A9644,
        v: [
            2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378,
        ],
    },
    R634LcObs {
        label: "533A80.at3hi",
        ea: 0x005A9648,
        v: [
            1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817,
        ],
    },
    R634LcObs {
        label: "533A80.tick",
        ea: 0x008287C0,
        v: [8, 8, 8, 8, 8, 8, 8],
    },
    R634LcObs {
        label: "533A80.screen",
        ea: 0x0087F358,
        v: [32, 32, 32, 32, 32, 0, 32],
    },
    R634LcObs {
        label: "533A80.flag",
        ea: 0x0064F9D8,
        v: [4, 4, 4, 4, 4, 0, 4],
    },
    R634LcObs {
        label: "533A80.col0",
        ea: 0x007C4D8C,
        v: [198, 198, 198, 198, 198, 198, 198],
    },
    R634LcObs {
        label: "533A80.col1",
        ea: 0x007C4D8D,
        v: [207, 207, 207, 207, 207, 207, 207],
    },
    R634LcObs {
        label: "533A80.col2",
        ea: 0x007C4D8E,
        v: [210, 210, 210, 210, 210, 210, 210],
    },
    R634LcObs {
        label: "533A80.flagA",
        ea: 0x008AA3A8,
        v: [12, 12, 12, 12, 12, 0, 12],
    },
    R634LcObs {
        label: "533A80.flagB",
        ea: 0x008AA3CC,
        v: [12, 12, 12, 12, 12, 0, 12],
    },
    R634LcObs {
        label: "533A80.flagC",
        ea: 0x008AA3D8,
        v: [12, 12, 12, 12, 12, 0, 12],
    },
    R634LcObs {
        label: "533A80.lin",
        ea: 0x008AA378,
        v: [2097184, 2097184, 2097184, 2097184, 2097184, 0, 2097184],
    },
    R634LcObs {
        label: "533A80.glw",
        ea: 0x008AA3A0,
        v: [4194368, 4194368, 4194368, 4194368, 4194368, 0, 4194368],
    },
    R634LcObs {
        label: "533A80.shad",
        ea: 0x008AA360,
        v: [4194368, 4194368, 4194368, 4194368, 4194368, 0, 4194368],
    },
    R634LcObs {
        label: "533A80.csha",
        ea: 0x008AA36C,
        v: [4194368, 4194368, 4194368, 4194368, 4194368, 0, 4194368],
    },
    R634LcObs {
        label: "4A6F90.table",
        ea: 0x005B9256,
        v: [393216, 393216, 393216, 393216, 393216, 1245184, 393216],
    },
    R634LcObs {
        label: "4A6F90.code",
        ea: 0x004A6F90,
        v: [
            1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707,
        ],
    },
    R634LcObs {
        label: "470EF0.mode",
        ea: 0x00729284,
        v: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LcObs {
        label: "470EF0.menu",
        ea: 0x005CEA70,
        v: [2, 2, 2, 2, 2, 1, 2],
    },
    R634LcObs {
        label: "470EF0.count",
        ea: 0x005CEA78,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.word",
        ea: 0x005B465A,
        v: [674, 674, 674, 674, 674, 674, 674],
    },
    R634LcObs {
        label: "470EF0.a",
        ea: 0x007C3CE4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.b",
        ea: 0x007C3CE8,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.c",
        ea: 0x007C3CEC,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.d",
        ea: 0x007C3CF0,
        v: [100, 100, 100, 100, 100, 97, 97],
    },
    R634LcObs {
        label: "470EF0.e",
        ea: 0x007C3CF4,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.f",
        ea: 0x007C3CF8,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.g",
        ea: 0x007C3CFC,
        v: [100, 100, 100, 100, 100, 97, 97],
    },
    R634LcObs {
        label: "470EF0.h",
        ea: 0x007C3D0C,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.i",
        ea: 0x00689E0C,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.j",
        ea: 0x00689E14,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.k",
        ea: 0x00689E00,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.l",
        ea: 0x00689DFC,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.m",
        ea: 0x00689E08,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.n",
        ea: 0x00689E04,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.o",
        ea: 0x00689E10,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "470EF0.p",
        ea: 0x00689DEC,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "4BE620.count",
        ea: 0x00741404,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "4BE620.x",
        ea: 0x00821B30,
        v: [365, 365, 365, 365, 365, 359, 56],
    },
    R634LcObs {
        label: "4BE620.y",
        ea: 0x00821B34,
        v: [460, 460, 460, 460, 460, 202, 103],
    },
    R634LcObs {
        label: "4BE620.code",
        ea: 0x004BE620,
        v: [
            1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089,
        ],
    },
    R634LcObs {
        label: "49AFA0.list",
        ea: 0x007C4830,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "49AFA0.metric",
        ea: 0x0072B40C,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "49AFA0.pair",
        ea: 0x0072B3F0,
        v: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LcObs {
        label: "49AFA0.code",
        ea: 0x0049AFA0,
        v: [
            1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089,
        ],
    },
];

/// Look up the seven observed dump values for one label.
pub fn r634lc_obs(label: &str) -> [u32; 7] {
    for o in &R634LC_OBS {
        if o.label == label {
            return o.v;
        }
    }
    panic!("unknown observation label: {}", label);
}

// ===========================================================================
// Per-function constant tables and pure models of the Hex-Rays arithmetic.
// ===========================================================================

// ---- sub_4B2750: text list + scrollbar ------------------------------------
pub const R634LC_4B2750_BRACKET_BIT: u8 = 0x80;
pub const R634LC_4B2750_LINE_GAP: i32 = 5;
pub const R634LC_4B2750_COLOR_PLAIN: i32 = -5_636_096;
pub const R634LC_4B2750_COLOR_HOT: i32 = -7_307_136;
pub const R634LC_4B2750_COLOR_DIM: i32 = -11_513_776;
pub const R634LC_4B2750_COLOR_BAR: [i32; 2] = [-5_635_926, -11_513_776];
pub const R634LC_4B2750_COLOR_BG: [i32; 2] = [-5_615_616, -16_777_216];
pub const R634LC_4B2750_COLOR_TRI: [i32; 2] = [-5_592_406, -11_513_776];

pub fn r634lc_4b2750_count(start: i32, count: i32, limit: i32) -> i32 {
    let mut i = 0;
    while i < count && start + i <= limit - 1 {
        i += 1;
    }
    i
}

pub fn r634lc_4b2750_format(high: bool, s: &str) -> String {
    if high {
        format!("<{}>", s)
    } else {
        s.to_string()
    }
}

pub fn r634lc_4b2750_next_y(y: i32, line_height: i32) -> i32 {
    y + line_height + R634LC_4B2750_LINE_GAP
}

pub fn r634lc_4b2750_scrollbar(word94: u16, end: i32, visible: i32, start: i32) -> bool {
    word94 != 0 || end > visible + start
}

// ---- sub_5365A0: ticker rows + corner clip --------------------------------
pub fn r634lc_5365a0_corner(
    x: f32,
    y: f32,
    w: f32,
    l: f32,
    t: f32,
    r: f32,
    b: f32,
    far: f32,
) -> u8 {
    if w < 0.0 || (w.to_bits() as i32) >= (far.to_bits() as i32) {
        return 16;
    }
    let yb = y.to_bits() as i32;
    let xb = x.to_bits() as i32;
    let mut f = 0u8;
    if y < 0.0 || yb < (t.to_bits() as i32) {
        f = 8;
    } else if yb > (b.to_bits() as i32) {
        f = 4;
    }
    if x < 0.0 || xb < (l.to_bits() as i32) {
        f |= 1;
    } else if xb > (r.to_bits() as i32) {
        f |= 2;
    }
    f
}

pub fn r634lc_5365a0_row_count(first: u32, last: u32) -> i32 {
    let a = (first >> 16) as i32 as i16 as i32;
    let b = (last >> 16) as i32 as i16 as i32;
    (b - a).max(0)
}

// ---- sub_51CF00: menu key repeat + command map ----------------------------
pub const R634LC_51CF00_REPEAT_SAME: u32 = 5;
pub const R634LC_51CF00_REPEAT_NEW: u32 = 15;

pub fn r634lc_51cf00_gate(mode: u32, gate: u32) -> bool {
    mode >= 2 && gate <= 1
}

pub fn r634lc_51cf00_key_state(last_key: u32, last_at: u32, key: u32, tick: u32) -> (u32, u32) {
    if key == 0 || (key == last_key && tick <= last_at) {
        (0, 0)
    } else {
        let at = if key == last_key {
            tick + R634LC_51CF00_REPEAT_SAME
        } else {
            tick + R634LC_51CF00_REPEAT_NEW
        };
        (key, at)
    }
}

pub fn r634lc_51cf00_command(code: u16) -> u32 {
    match code {
        9 => 1,
        10 => 2,
        11 => 3,
        32 => 4,
        _ => 0,
    }
}

// ---- sub_521E80: icon record cursor ---------------------------------------
pub const R634LC_521E80_RECORD: u32 = 192;
pub const R634LC_521E80_ALIGN: u32 = 32;
pub const R634LC_521E80_WORLD_STRIDE: u32 = 13_844;

pub fn r634lc_521e80_table(handle: u32) -> u32 {
    handle >> 3
}

pub fn r634lc_521e80_cursor_after(base: u32, records: u32) -> u32 {
    // 0x0052225F..0x00522271: ecx = cursor + 192*records; cursor = ecx + 31;
    // `and byte ptr [0x828FD8], 0xE0` clears the low five bits (round up to 32).
    // For base=0 and one record this is (192 + 31) & !31 == 192, not 224.
    (base + R634LC_521E80_RECORD * records + R634LC_521E80_ALIGN - 1) & !(R634LC_521E80_ALIGN - 1)
}

pub fn r634lc_521e80_fits(base: u32, records: u32, start: u32, cap: u32) -> bool {
    base + R634LC_521E80_RECORD * records - start <= cap
}

pub fn r634lc_521e80_in_range(dist2: f32, radius: f32, factor: f32) -> bool {
    dist2.sqrt() <= radius * factor
}

// ---- sub_496D90: menu label geometry --------------------------------------
pub const R634LC_496D90_HEIGHT: i32 = 250;
pub const R634LC_496D90_HEIGHT_COMPACT: i32 = 160;
pub const R634LC_496D90_FADE_COMPACT: f32 = 0.0;
pub const R634LC_496D90_FADE_OPEN: f32 = 0.3;

pub fn r634lc_496d90_height(flags: u8) -> i32 {
    if flags & 0x10 != 0 {
        R634LC_496D90_HEIGHT_COMPACT
    } else {
        R634LC_496D90_HEIGHT
    }
}

pub fn r634lc_496d90_anchor(x: i32, offset: i32, compact: bool) -> i32 {
    if compact {
        x + offset + 105
    } else {
        x + offset
    }
}

pub fn r634lc_496d90_y(base: i32, height: i32, factor: f32, bias: f32) -> i32 {
    (base as f64 + height as f64 * factor as f64 + bias as f64) as i32
}

// ---- sub_4949B0: rotated quad sprite --------------------------------------
pub const R634LC_4949B0_QUADS: usize = 32;
pub const R634LC_4949B0_STRIDE: usize = 68;
pub const R634LC_4949B0_UV: [[u8; 2]; 4] = [[0, 0], [1, 0], [1, 1], [0, 1]];
pub const R634LC_4949B0_ZERO_SCALE: u32 = 0x3780_0080;

pub fn r634lc_4949b0_progress(cur: i32, total: i32) -> f32 {
    cur as f32 / total as f32
}

pub fn r634lc_4949b0_alpha(f9: f32, f10: f32, t: f32) -> f32 {
    // 0x00494A15..0x00494A27: fld [rec+0x28] (f10); fld t; fld1; fsubrp
    // (1 - t); fmulp; fadd [rec+0x24] (f9).  The f9 term is not weighted by t.
    f10 * (1.0 - t) + f9
}

pub fn r634lc_4949b0_scale(s: f32) -> f32 {
    if s.to_bits() & 0x7FFF_FFFF == 0 {
        f32::from_bits(R634LC_4949B0_ZERO_SCALE)
    } else {
        s
    }
}

pub fn r634lc_4949b0_quad(cx: f32, cy: f32, v18: f32, v19: f32) -> [[f32; 2]; 4] {
    [
        [cx - v18, cy + v19],
        [cx + v19, cy + v18],
        [cx + v18, cy - v19],
        [cx - v19, cy - v18],
    ]
}

// ---- sub_427E10: racer progress interpolation -----------------------------
pub const R634LC_427E10_ID_END: i32 = 0xFFFE;
pub const R634LC_427E10_ID_A: i32 = 0xFFFD;
pub const R634LC_427E10_ID_B: i32 = 0xFFFC;
pub const R634LC_427E10_SCALE: i32 = 127;

pub fn r634lc_427e10_pct(current: i32, total: i32) -> i32 {
    if total == 0 {
        0
    } else {
        R634LC_427E10_SCALE * (total - current) / total
    }
}

pub fn r634lc_427e10_interp(v30: i32, cur: i32, a: i32, b: i32) -> i32 {
    if b == a {
        v30
    } else {
        v30 * (b - cur) / (b - a)
    }
}

pub fn r634lc_427e10_slot(flag: bool, ctx4: u32) -> u32 {
    (if flag { 34 } else { 20 }) + ctx4
}

pub fn r634lc_427e10_sentinel(id: i16) -> i8 {
    match id as u16 {
        0xFFFE => 4,
        0xFFFD => 3,
        0xFFFC => 2,
        _ => 0,
    }
}

// ---- sub_412A00: speech viv loader ----------------------------------------
pub const R634LC_412A00_ROLL_LIMIT: u32 = 100;
pub const R634LC_412A00_ROLL_FORCE: u32 = 15;
pub const R634LC_412A00_ROLL_SPEAK: u32 = 0x32;
pub const R634LC_412A00_COP_SLOTS: usize = 4;

pub fn r634lc_412a00_force(start: bool) -> u32 {
    if start {
        R634LC_412A00_ROLL_LIMIT - 1
    } else {
        R634LC_412A00_ROLL_LIMIT
    }
}

pub fn r634lc_412a00_roll(roll: u32) -> u32 {
    if roll % R634LC_412A00_ROLL_LIMIT < R634LC_412A00_ROLL_FORCE {
        R634LC_412A00_ROLL_LIMIT - 1
    } else {
        roll
    }
}

// ---- sub_511790: racer texture phase --------------------------------------
pub const R634LC_511790_FRAME: u32 = 120;
pub const R634LC_511790_LIMIT: u32 = 600;
pub const R634LC_511790_SLOTS: [u32; 9] = [
    0x0082_94DC,
    0x0082_94E0,
    0x0082_94F8,
    0x0082_94FC,
    0x0082_9500,
    0x0082_9504,
    0x0082_950C,
    0x0082_9510,
    0x0082_9524,
];

pub fn r634lc_511790_elapsed(tick: u32, start: u32) -> u32 {
    tick.saturating_sub(start) / R634LC_511790_FRAME
}

pub fn r634lc_511790_clears(phase: i32) -> u32 {
    match phase {
        0 => 1 << 1,
        1 => (1 << 5) | (1 << 6) | (1 << 7),
        2 => (1 << 2) | (1 << 5) | (1 << 6) | (1 << 7),
        3 => (1 << 5) | (1 << 3) | (1 << 8) | (1 << 2),
        4 => (1 << 4) | (1 << 5) | (1 << 6) | (1 << 7),
        _ => 0,
    }
}

// ---- sub_461430: track marker draw ----------------------------------------
pub const R634LC_461430_STEP: f32 = 0.2; // 0x3E4CCCCD
pub const R634LC_461430_THRESHOLD: f64 = -0.3;
pub const R634LC_461430_DEFAULT_DIGIT: u32 = 5;
pub const R634LC_461430_ALPHA: u32 = 0xF000_0000;

pub fn r634lc_461430_marker_ok(c: u8) -> bool {
    matches!(c, b'H' | b'T' | b'R' | b'S' | b'B' | b'P')
}

pub fn r634lc_461430_digit(c: u8) -> u32 {
    if c.is_ascii_digit() {
        (c - b'0') as u32
    } else {
        R634LC_461430_DEFAULT_DIGIT
    }
}

pub fn r634lc_461430_color(c: u8) -> u32 {
    match c {
        b'B' => 0x0000FF,
        b'O' => 14_984_192,
        b'R' => 0xFF0000,
        b'Y' => 0xFFFF00,
        _ => 0xFFFFFF,
    }
}

pub fn r634lc_461430_visible(c: u8, heading_flag: bool, tick: u32, s_digit: u8, s_dir: u8) -> bool {
    match c {
        b'B' | b'P' | b'T' | b'R' => true,
        b'H' => heading_flag,
        b'S' => {
            let bit = tick & (1 << (s_digit.min(31)));
            let want = s_dir == b'O';
            (bit != 0) != want
        }
        _ => false,
    }
}

// ---- sub_4D24C0: leaderboard time state -----------------------------------
pub const R634LC_4D24C0_ROWS: usize = 5;

pub fn r634lc_4d24c0_row_delta(sum: f32, denom: f32) -> f32 {
    sum / denom
}

pub fn r634lc_4d24c0_tick_scaled(players: u32, rate: f32, a: f32, b: f32, height: u32) -> f32 {
    (b + a + players as f32 * rate) / height as f32
}

// ---- sub_5203D0: table rows -----------------------------------------------
pub fn r634lc_5203d0_show_lap(lap: i32) -> bool {
    // 0x00520763..0x0052077C: signed `cmp lap,500; jl true` then
    // `cmp lap,599; jle false`: true exactly when lap < 500 or lap > 599.
    !(500..=599).contains(&lap)
}

pub fn r634lc_5203d0_row_y(base: i32, stride: i32, index: i32) -> i32 {
    base + stride * index
}

pub fn r634lc_5203d0_type_color(kind: u32) -> u32 {
    if kind == 3 {
        0xFFFF_FFFF
    } else {
        0xFFAA_0000
    }
}

// ---- sub_508D70: racer draw setup -----------------------------------------
pub const R634LC_508D70_STYLE: u32 = 256;
pub const R634LC_508D70_VEC: [u32; 3] = [0x3E3851EC, 0x3E428F5C, 0x3E428F5C];
pub const R634LC_508D70_LABEL_STRIDE: u32 = 28;
pub const R634LC_508D70_COPY_DWORDS: usize = 12;
pub const R634LC_508D70_LAP_LIMIT: u32 = 0x31;

pub fn r634lc_508d70_label_slot(slot: u32) -> u32 {
    R634LC_508D70_LABEL_STRIDE * slot
}

pub fn r634lc_508d70_suffix_mode(lap: u32, main: bool) -> u32 {
    let _ = main;
    if lap > R634LC_508D70_LAP_LIMIT {
        0
    } else {
        1
    }
}

// ---- sub_54FED0: display init state machine -------------------------------
pub const R634LC_54FED0_DEFAULT_FLAGS: u8 = 0x02;
pub const R634LC_54FED0_GOOD_FLAGS: u8 = 0x40;
pub const R634LC_54FED0_FALLBACK_FLAGS: u8 = 0x08;
pub const R634LC_54FED0_RETRY_FLAGS: u8 = 0x2A;

pub fn r634lc_54fed0_flags(
    is_default: bool,
    adaptive: bool,
    hint: bool,
    active: bool,
    state: u8,
) -> u8 {
    let mut f = 0u8;
    if state > 1 {
        let v7 = active;
        if (adaptive || !hint) && (active || !v7) {
            f |= R634LC_54FED0_GOOD_FLAGS;
        } else {
            f |= R634LC_54FED0_FALLBACK_FLAGS;
        }
    }
    if is_default {
        f |= R634LC_54FED0_DEFAULT_FLAGS;
    }
    f
}

// ---- sub_446ED0: 192-segment ring -----------------------------------------
pub const R634LC_446ED0_SEGMENTS: i32 = 192;
pub const R634LC_446ED0_GROUP: i32 = 8;

pub fn r634lc_446ed0_next(i: i32) -> i32 {
    (i + 1) % R634LC_446ED0_SEGMENTS
}

pub fn r634lc_446ed0_group(i: i32) -> i32 {
    i / R634LC_446ED0_GROUP
}

pub fn r634lc_446ed0_span(min: f32, max: f32, delta: f32, depth: f32) -> (f32, f32) {
    let d = delta * depth;
    if delta <= 0.0 {
        (min, max - d)
    } else {
        (min + d, max)
    }
}

pub fn r634lc_446ed0_colour(value: u32) -> u32 {
    // 0x00447088..0x0044709D: `shl ecx,8; cmp ecx,0x10000; jl` is a SIGNED
    // compare; the saturated path loads 0xFFFF before `shr ecx,8; and ecx,0xFF`.
    // A shifted value with bit31 set therefore is not saturated (k = value & 0xFF).
    let shifted = value.wrapping_shl(8) as i32;
    let k = if shifted >= 0x1_0000 {
        0xFF
    } else {
        ((shifted as u32) >> 8) & 0xFF
    };
    // 0x00447083..0x004470C4: 0x00FF00FF*k >> 8 & 0x00FF00FF |
    // 0x006F00FF*k & 0x7F00FF00.  k=1 truncates to 0 in both channels (as in
    // the pinned retail instruction sequence); k=2 is the first non-zero value.
    ((16_711_935u32.wrapping_mul(k) >> 8) & 0x00FF_00FF)
        | (7_274_751u32.wrapping_mul(k) & 0x7F00_FF00)
}

// ---- sub_4252B0: random effect trigger ------------------------------------
pub const R634LC_4252B0_ROLL: u32 = 0x1F40;

pub fn r634lc_4252b0_threshold(pos: i32) -> Option<u32> {
    match pos {
        550..=575 | 30..=50 | 890..=893 => Some(0x1F0E),
        3..=10 => Some(0x1E78),
        60..=150 | 350..=535 | 580..=670 | 760..=870 | 915..=1070 => Some(0x1EDC),
        _ => None,
    }
}

pub fn r634lc_4252b0_triggers(pos: i32, roll: u32) -> bool {
    matches!(r634lc_4252b0_threshold(pos), Some(t) if roll % R634LC_4252B0_ROLL > t)
}

// ---- sub_5121D0: menu controller ------------------------------------------
pub const R634LC_5121D0_SLOTS: u32 = 9;
pub const R634LC_5121D0_SUBS: u32 = 4;

pub fn r634lc_5121d0_players(mode: u32) -> u32 {
    if mode == 1 {
        2
    } else {
        1
    }
}

pub fn r634lc_5121d0_next_slot(cur: u32) -> u32 {
    (cur + 1) % R634LC_5121D0_SLOTS
}

pub fn r634lc_5121d0_prev_slot(cur: u32) -> u32 {
    (cur + R634LC_5121D0_SLOTS - 1) % R634LC_5121D0_SLOTS
}

pub fn r634lc_5121d0_sub_step(cur: u32, delta: u32) -> u32 {
    (cur + delta) % R634LC_5121D0_SUBS
}

pub fn r634lc_5121d0_toggle(cur: u32) -> u32 {
    cur ^ 1
}

// ---- sub_424160: spark power ----------------------------------------------
pub const R634LC_424160_WIDE_POWER: u32 = 10_000;
pub const R634LC_424160_TIGHT_POWER: u32 = 5_625;
pub const R634LC_424160_LIMIT: u32 = 127;

pub fn r634lc_424160_power(dist2: u32, tight: bool) -> u32 {
    let v7 = if tight {
        R634LC_424160_TIGHT_POWER
    } else {
        R634LC_424160_WIDE_POWER
    };
    let v23 = v7 >> 2;
    if dist2 <= v23 {
        R634LC_424160_LIMIT * (v23 - dist2) / v23
    } else {
        0
    }
}

pub fn r634lc_424160_band(pos: i32) -> bool {
    // 0x00424380..0x004243D5: signed compares against 0xEB/0x136, 0x19F/0x24E
    // and 0x262/0x3FA, joined by OR (jle 0x4243D7); position 531 lies inside
    // the second window 415..=590.
    (235..=310).contains(&pos) || (415..=590).contains(&pos) || (610..=1018).contains(&pos)
}

// ---- sub_554A80: blitter --------------------------------------------------
pub const R634LC_554A80_MODE_BLEND16: u8 = 16;
pub const R634LC_554A80_MODE_BLEND15: u8 = 15;
pub const R634LC_554A80_MODE_DELEGATE: u8 = 8;

pub fn r634lc_554a80_kind(mode: u8) -> &'static str {
    match mode {
        R634LC_554A80_MODE_BLEND16 => "blend16",
        R634LC_554A80_MODE_BLEND15 => "blend15",
        R634LC_554A80_MODE_DELEGATE => "delegate8",
        _ => "bpp",
    }
}

pub fn r634lc_554a80_fast(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    l: i32,
    t: i32,
    r: i32,
    b: i32,
    guard: bool,
    depth: bool,
) -> bool {
    !(guard && depth) && x >= l && x < r && y >= t && y < b && x + w < r && y + h < b
}

pub fn r634lc_554a80_pairs(width: i32) -> i32 {
    (width + 1) >> 1
}

// ---- sub_533A80: sfx texture load -----------------------------------------
pub const R634LC_533A80_LIN_BASE: u32 = 24_576;
pub const R634LC_533A80_LIN_STRIDE: u32 = 12;
pub const R634LC_533A80_TEX_FLAG: u8 = 4;
pub const R634LC_533A80_LOADED_FLAG: u8 = 8;

pub fn r634lc_533a80_lin_offset(i: u32) -> u32 {
    R634LC_533A80_LIN_BASE + R634LC_533A80_LIN_STRIDE * i
}

pub fn r634lc_533a80_tone(s0: f32, s1: f32, s2: f32, s3: f32, at: f64) -> f32 {
    (s0 as f64 + s1 as f64 + s2 as f64 + s3 as f64 * at) as f32
}

// ---- sub_4A6F90: menu row draw --------------------------------------------
pub const R634LC_4A6F90_ROW_PITCH: i32 = 16;
pub const R634LC_4A6F90_FIRST_ROW: i32 = 15;
pub const R634LC_4A6F90_SEL_COLOR: u32 = 0x8008_51C5;

pub fn r634lc_4a6f90_bright_a(v: u32) -> u32 {
    (v << 24).wrapping_add(545_221)
}

pub fn r634lc_4a6f90_bright_b(v: u32) -> u32 {
    (v << 24).wrapping_add(277_399)
}

pub fn r634lc_4a6f90_text_color(v: u32) -> u32 {
    if v < 255 {
        (v << 24) + 0x00FF_FFFF
    } else {
        0xFFFF_FFFF
    }
}

pub fn r634lc_4a6f90_row_y(first: i32, i: i32) -> i32 {
    first + R634LC_4A6F90_ROW_PITCH * i
}

// ---- sub_470EF0: tune menu sync -------------------------------------------
pub const R634LC_470EF0_LIST_BASE: u16 = 674;
pub const R634LC_470EF0_LIST_MAX: u32 = 24;

pub fn r634lc_470ef0_list(count: u32) -> Vec<u16> {
    let n = count.min(R634LC_470EF0_LIST_MAX) as usize;
    let mut v = vec![0u16; n + 1];
    for (i, e) in v.iter_mut().enumerate().take(n) {
        *e = R634LC_470EF0_LIST_BASE + i as u16;
    }
    v
}

pub fn r634lc_470ef0_resets(count: u32, f: u32, e: u32) -> u32 {
    let mut out = 0;
    if count + 1 < f {
        out |= 1;
    }
    if count + 1 < e {
        out |= 2;
    }
    out
}

// ---- sub_4BE620: slider control -------------------------------------------
pub const R634LC_4BE620_SLOTS: i32 = 4;

pub fn r634lc_4be620_cursor(left: u32, top: u32, w: u32, h: u32) -> (u32, u32) {
    (left + (3 * w) / 4, top + h / 2)
}

pub fn r634lc_4be620_step(cur: i32, delta: i32) -> u32 {
    let v = cur + delta;
    if v < 0 {
        0
    } else if v > R634LC_4BE620_SLOTS - 1 {
        (R634LC_4BE620_SLOTS - 1) as u32
    } else {
        v as u32
    }
}

// ---- sub_49AFA0: menu metric helper ---------------------------------------
pub const R634LC_49AFA0_WIDTHS: [u32; 4] = [5, 3, 3, 5];
pub const R634LC_49AFA0_COLOR_BASE: i32 = -16_758_122;
pub const R634LC_49AFA0_COLOR_DISABLED: i32 = -13_305_387;
pub const R634LC_49AFA0_COLOR_ALT: i32 = -15_041_429;

pub fn r634lc_49afa0_metric(kind: u32, sub: u32) -> u32 {
    match kind {
        1 => match sub {
            0 => 45,
            1 => 70,
            2 => 100,
            3 => 72,
            _ => 0,
        },
        2 => 5,
        3 => 4,
        4 => 30,
        8 => 2,
        _ => 0,
    }
}

pub fn r634lc_49afa0_text_left(sub: u32, left: u32, width: u32) -> u32 {
    if R634LC_49AFA0_WIDTHS[sub as usize] == 5 {
        left + width / 2
    } else {
        left + 3
    }
}

pub fn r634lc_49afa0_text_top(top: i32, height: i32) -> i32 {
    top + height / 2 - 5
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn r634lc_meta() {
        assert_eq!(R634LC_FUNCS.len(), 24);
        assert_eq!(R634LC_OBS.len(), 230);
        let mut total = 0u32;
        for f in &R634LC_FUNCS {
            assert_eq!(f.sha256.len(), 64);
            assert!(f.semantic.len() > 20);
            assert!(f.test.starts_with("r634lc_"));
            assert!(f.ea >= 0x0040_0000 && f.ea + f.size as u32 <= 0x005C_0000);
            total += f.size as u32;
        }
        assert_eq!(total, 28_543);
        let mut labels: Vec<&str> = R634LC_OBS.iter().map(|o| o.label).collect();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), 230);
        assert_eq!(R634LC_DUMPS.len(), 7);
    }

    #[test]
    fn r634lc_4b2750_list() {
        assert_eq!(r634lc_obs("4B2750.str"), [65, 65, 65, 65, 65, 65, 65]);
        assert_eq!(r634lc_obs("4B2750.line"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("4B2750.code"),
            [2304069971, 2304069971, 2304069971, 2304069971, 2304069971, 2304069971, 2304069971]
        );
        assert_eq!(R634LC_4B2750_BRACKET_BIT, 0x80);
        assert_eq!(r634lc_4b2750_count(0, 5, 5), 5);
        assert_eq!(r634lc_4b2750_count(0, 5, 3), 3);
        assert_eq!(r634lc_4b2750_count(4, 5, 3), 0);
        assert_eq!(r634lc_4b2750_format(true, "OPT"), "<OPT>");
        assert_eq!(r634lc_4b2750_format(false, "OPT"), "OPT");
        assert_eq!(r634lc_4b2750_next_y(10, 18), 33);
        assert!(r634lc_4b2750_scrollbar(1, 0, 0, 0));
        assert!(r634lc_4b2750_scrollbar(0, 20, 10, 5));
        assert!(!r634lc_4b2750_scrollbar(0, 15, 10, 5));
        assert_eq!(R634LC_4B2750_COLOR_PLAIN as u32, 0xFFAA_0000);
        assert_eq!(R634LC_4B2750_COLOR_HOT as u32, 0xFF90_8080);
        assert_eq!(R634LC_4B2750_COLOR_DIM as u32, 0xFF50_5050);
    }

    #[test]
    fn r634lc_5365a0_ticker() {
        assert_eq!(r634lc_obs("5365A0.tick"), [8, 8, 8, 8, 8, 8, 8]);
        assert_eq!(r634lc_obs("5365A0.mode"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("5365A0.clipL"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("5365A0.clipR"),
            [1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936]
        );
        assert_eq!(
            r634lc_obs("5365A0.clipT"),
            [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0]
        );
        assert_eq!(
            r634lc_obs("5365A0.clipB"),
            [1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656]
        );
        assert_eq!(
            r634lc_obs("5365A0.clipFar"),
            [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]
        );
        assert_eq!(
            r634lc_obs("5365A0.initXLo"),
            [1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960]
        );
        assert_eq!(
            r634lc_obs("5365A0.initXHi"),
            [931135616, 931135616, 931135616, 931135616, 931135616, 931135616, 931135616]
        );
        assert_eq!(
            r634lc_obs("5365A0.rows"),
            [4294901760, 4294901760, 4294901760, 4294901760, 4294901760, 4294901760, 4294901760]
        );
        assert_eq!(
            r634lc_obs("5365A0.rects"),
            [171, 171, 171, 171, 171, 171, 171]
        );
        assert_eq!(r634lc_obs("5365A0.cell"), [64, 64, 64, 64, 64, 64, 64]);
        assert_eq!(
            r634lc_obs("5365A0.cell2"),
            [4148, 4148, 4148, 4148, 4148, 4148, 4148]
        );
        assert_eq!(
            r634lc_obs("5365A0.box"),
            [1164181504, 1164181504, 1164181504, 1164181504, 1164181504, 1135706112, 1164181504]
        );
        let l = f32::from_bits(r634lc_obs("5365A0.clipL")[0]);
        let t = f32::from_bits(r634lc_obs("5365A0.clipT")[0]);
        let r = f32::from_bits(r634lc_obs("5365A0.clipR")[0]);
        let b = f32::from_bits(r634lc_obs("5365A0.clipB")[0]);
        let far = f32::from_bits(r634lc_obs("5365A0.clipFar")[0]);
        assert_eq!((l, t, r, b, far), (0.0, 120.0, 3840.0, 2040.0, 1.0));
        assert_eq!(r634lc_5365a0_corner(100.0, 500.0, 0.5, l, t, r, b, far), 0);
        assert_eq!(r634lc_5365a0_corner(-1.0, 500.0, 0.5, l, t, r, b, far), 1);
        assert_eq!(r634lc_5365a0_corner(4000.0, 500.0, 0.5, l, t, r, b, far), 2);
        assert_eq!(r634lc_5365a0_corner(100.0, 100.0, 0.5, l, t, r, b, far), 8);
        assert_eq!(r634lc_5365a0_corner(100.0, 3000.0, 0.5, l, t, r, b, far), 4);
        assert_eq!(
            r634lc_5365a0_corner(100.0, 500.0, -0.1, l, t, r, b, far),
            16
        );
        assert_eq!(r634lc_5365a0_corner(100.0, 500.0, 1.0, l, t, r, b, far), 16);
        assert_eq!(
            f32::from_bits(r634lc_obs("5365A0.initXLo")[0]),
            0.9999847412109375
        );
        assert_eq!(r634lc_obs("5365A0.initXHi")[0], 0x3780_0080);
        assert_eq!(r634lc_5365a0_row_count(0x0001_0000, 0x0003_0000), 2);
        assert_eq!(r634lc_5365a0_row_count(0x0003_0000, 0x0001_0000), 0);
        assert_eq!(r634lc_obs("5365A0.rows")[0] >> 16, 0xFFFF);
    }

    #[test]
    fn r634lc_51cf00_keys() {
        assert_eq!(r634lc_obs("51CF00.mode"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("51CF00.gate"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("51CF00.queue"), [1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(r634lc_obs("51CF00.count"), [1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(
            r634lc_obs("51CF00.tick"),
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(r634lc_obs("51CF00.key"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("51CF00.keyAt"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("51CF00.nodes"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(
            r634lc_obs("51CF00.list"),
            [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248]
        );
        assert_eq!(r634lc_obs("51CF00.keycode"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("51CF00.center"), [0, 0, 0, 0, 0, 1, 0]);
        assert!(!r634lc_51cf00_gate(0, 0));
        assert!(!r634lc_51cf00_gate(2, 2));
        assert!(r634lc_51cf00_gate(2, 0));
        assert_eq!(r634lc_51cf00_key_state(0, 0, 65, 4066), (65, 4081));
        assert_eq!(r634lc_51cf00_key_state(65, 4090, 65, 4066), (0, 0));
        assert_eq!(r634lc_51cf00_key_state(65, 4000, 65, 4066), (65, 4071));
        assert_eq!(r634lc_51cf00_key_state(65, 4000, 66, 4066), (66, 4081));
        assert_eq!(r634lc_51cf00_key_state(65, 4090, 0, 4066), (0, 0));
        for (code, cmd) in [
            (9u16, 1u32),
            (10, 2),
            (11, 3),
            (32, 4),
            (12, 0),
            (0, 0),
            (13, 0),
        ] {
            assert_eq!(r634lc_51cf00_command(code), cmd);
        }
    }

    #[test]
    fn r634lc_521e80_icons() {
        assert_eq!(r634lc_obs("521E80.mode"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("521E80.limit"),
            [135, 135, 135, 135, 135, 0, 135]
        );
        assert_eq!(r634lc_obs("521E80.list"), [35, 35, 35, 35, 35, 0, 35]);
        assert_eq!(r634lc_obs("521E80.dispatch"), [1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(
            r634lc_obs("521E80.cap"),
            [8388508, 8388508, 8388508, 8388508, 8388508, 8388508, 8388508]
        );
        assert_eq!(
            r634lc_obs("521E80.base"),
            [87693840, 44112400, 44833296, 44243472, 44112400, 44112400, 43588112]
        );
        assert_eq!(
            r634lc_obs("521E80.cursor"),
            [87940256, 44367168, 44879488, 44489024, 44359392, 44112416, 43726368]
        );
        assert_eq!(
            r634lc_obs("521E80.world"),
            [102248312, 58699544, 59421352, 58797944, 58694112, 0, 58175256]
        );
        assert_eq!(
            r634lc_obs("521E80.scale"),
            [1050253722, 1050253722, 1050253722, 1050253722, 1050253722, 1050253722, 1050253722]
        );
        assert_eq!(
            r634lc_obs("521E80.scaleHi"),
            [1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960]
        );
        assert_eq!(
            r634lc_obs("521E80.dist"),
            [1123024896, 1123024896, 1123024896, 1123024896, 1123024896, 1123024896, 1123024896]
        );
        assert_eq!(
            r634lc_obs("521E80.low"),
            [1086324736, 1086324736, 1086324736, 1086324736, 1086324736, 0, 1086324736]
        );
        assert_eq!(r634lc_521e80_table(0x0F), 1);
        // 0x52225F..0x522271: (0 + 192*1 + 31) & !31 == 192 (round up to 32).
        assert_eq!(r634lc_521e80_cursor_after(0, 1), 192);
        assert_eq!(r634lc_521e80_cursor_after(0, 0), 0);
        assert_eq!(r634lc_521e80_cursor_after(1, 1), 224);
        assert_eq!(r634lc_521e80_cursor_after(0x21, 1), 256);
        assert_eq!(r634lc_521e80_cursor_after(32, 0), 32);
        assert_eq!(r634lc_521e80_cursor_after(1, 2), 416);
        assert!(r634lc_521e80_fits(100, 1, 100, 192));
        assert!(!r634lc_521e80_fits(100, 2, 100, 192));
        assert!(r634lc_521e80_in_range(9.0, 10.0, 0.5));
        assert!(!r634lc_521e80_in_range(400.0, 10.0, 0.3));
        assert_eq!(
            f32::from_bits(r634lc_obs("521E80.scale")[0]),
            0.30000001192092896
        );
        // 0x59ED2D: f32 0.3; 0x59ED31: f64 0.75 (`dbl_59ED31`, low dword 0,
        // high dword 0x3FE80000 in all 7 dumps); 0x59ED39: f32 120.0.
        assert_eq!(r634lc_obs("521E80.scaleHi")[0], 0x3FE80000);
        assert_eq!(
            f64::from_bits((r634lc_obs("521E80.scaleHi")[0] as u64) << 32),
            0.75
        );
        assert_eq!(f32::from_bits(r634lc_obs("521E80.dist")[0]), 120.0);
        assert_eq!(f32::from_bits(r634lc_obs("521E80.low")[0]), 6.0);
    }

    #[test]
    fn r634lc_496d90_label() {
        assert_eq!(
            r634lc_obs("496D90.yOff1"),
            [3235905536, 3235905536, 3235905536, 3235905536, 3235905536, 3235905536, 3235905536]
        );
        assert_eq!(
            r634lc_obs("496D90.yOff2"),
            [3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472]
        );
        assert_eq!(r634lc_obs("496D90.tick"), [8, 8, 8, 8, 8, 8, 8]);
        assert_eq!(
            r634lc_obs("496D90.code"),
            [1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707]
        );
        assert_eq!(f32::from_bits(r634lc_obs("496D90.yOff1")[0]), -7.0);
        assert_eq!(f32::from_bits(r634lc_obs("496D90.yOff2")[0]), -2.0);
        assert_eq!(r634lc_496d90_height(0), 250);
        assert_eq!(r634lc_496d90_height(0x10), 160);
        assert_eq!(r634lc_496d90_height(0x20), 250);
        assert_eq!(r634lc_496d90_anchor(100, 20, false), 120);
        assert_eq!(r634lc_496d90_anchor(100, 20, true), 225);
        assert_eq!(r634lc_496d90_y(100, 250, 0.5, -7.0), 218);
        assert_eq!(r634lc_496d90_y(50, 160, 0.25, -2.0), 88);
        assert_eq!(R634LC_496D90_FADE_OPEN, 0.3);
        assert_eq!(R634LC_496D90_FADE_COMPACT, 0.0);
    }

    #[test]
    fn r634lc_4949b0_quads() {
        assert_eq!(r634lc_obs("4949B0.list"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("4949B0.scaleX"),
            [1152703086, 1152703086, 3282236624, 1152703086, 1152703086, 1141543023, 1152703086]
        );
        assert_eq!(
            r634lc_obs("4949B0.scaleY"),
            [3300186734, 3300186734, 3282236624, 3300186734, 3300186734, 3289026671, 3300186734]
        );
        assert_eq!(r634lc_obs("4949B0.clipL"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("4949B0.clipR"),
            [1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936]
        );
        assert_eq!(
            r634lc_obs("4949B0.clipT"),
            [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0]
        );
        assert_eq!(
            r634lc_obs("4949B0.clipB"),
            [1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656]
        );
        assert_eq!(
            r634lc_obs("4949B0.clipFar"),
            [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]
        );
        assert_eq!(
            r634lc_obs("4949B0.ox"),
            [1156579328, 1156579328, 1155698688, 1156579328, 1156579328, 1134559232, 1156579328]
        );
        assert_eq!(
            r634lc_obs("4949B0.oy"),
            [1149173760, 1149173760, 1120927744, 1149173760, 1149173760, 1131413504, 1149173760]
        );
        assert_eq!(
            r634lc_obs("4949B0.code"),
            [1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347]
        );
        assert_eq!(r634lc_4949b0_progress(1, 4), 0.25);
        // 0x494A15..0x494A27: f10*(1-t)+f9 (not f10*(1-t)+f9*t, not f9*(1-t)+f10*t).
        assert!(close(r634lc_4949b0_alpha(0.2, 0.8, 0.25), 0.8));
        assert!(close(r634lc_4949b0_alpha(0.2, 0.8, 0.0), 1.0));
        assert!(close(r634lc_4949b0_alpha(0.2, 0.8, 1.0), 0.2));
        assert!(close(r634lc_4949b0_alpha(0.2, 0.8, 0.5), 0.6));
        assert_eq!(r634lc_4949b0_scale(0.0).to_bits(), 0x3780_0080);
        assert_eq!(r634lc_4949b0_scale(2.0), 2.0);
        let q = r634lc_4949b0_quad(10.0, 20.0, 4.0, 2.0);
        // 0x494B9D..0x494D60: (-v18,+v19), (+v19,+v18), (+v18,-v19), (-v19,-v18).
        assert_eq!(q, [[6.0, 22.0], [12.0, 24.0], [14.0, 18.0], [8.0, 16.0]]);
        assert_eq!(R634LC_4949B0_UV, [[0, 0], [1, 0], [1, 1], [0, 1]]);
        assert_eq!(R634LC_4949B0_QUADS, 32);
        assert_eq!(R634LC_4949B0_STRIDE, 68);
        assert_eq!(
            f32::from_bits(r634lc_obs("4949B0.scaleX")[0]),
            1446.825927734375
        );
        assert_eq!(f32::from_bits(r634lc_obs("4949B0.ox")[0]), 1920.0);
        assert_eq!(f32::from_bits(r634lc_obs("4949B0.oy")[0]), 1020.0);
    }

    #[test]
    fn r634lc_427e10_racer() {
        assert_eq!(
            r634lc_obs("427E10.obj"),
            [6692268, 6692268, 6692268, 6692268, 6692268, 6090628, 6692268]
        );
        assert_eq!(
            r634lc_obs("427E10.colour"),
            [4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 0, 4294967295]
        );
        assert_eq!(r634lc_obs("427E10.vis"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("427E10.code"),
            [1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707]
        );
        assert_eq!(r634lc_427e10_pct(25, 100), 95);
        assert_eq!(r634lc_427e10_pct(100, 100), 0);
        assert_eq!(r634lc_427e10_interp(127, 150, 100, 200), 63);
        assert_eq!(r634lc_427e10_interp(127, 250, 100, 200), -63);
        assert_eq!(r634lc_427e10_slot(false, 0), 20);
        assert_eq!(r634lc_427e10_slot(true, 3), 37);
        assert_eq!(r634lc_427e10_sentinel(0xFFFEu16 as i16), 4);
        assert_eq!(r634lc_427e10_sentinel(0xFFFDu16 as i16), 3);
        assert_eq!(r634lc_427e10_sentinel(0xFFFCu16 as i16), 2);
        assert_eq!(r634lc_427e10_sentinel(5), 0);
    }

    #[test]
    fn r634lc_412a00_speech() {
        assert_eq!(r634lc_obs("412A00.gate"), [1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(
            r634lc_obs("412A00.tblA"),
            [5840304, 5840304, 5840304, 5840304, 5840304, 5840304, 5840304]
        );
        assert_eq!(
            r634lc_obs("412A00.tblB"),
            [5840340, 5840340, 5840340, 5840340, 5840340, 5840340, 5840340]
        );
        assert_eq!(
            r634lc_obs("412A00.voice"),
            [104131112, 60582344, 61304152, 60680744, 60576912, 109515976, 60058056]
        );
        assert_eq!(r634lc_obs("412A00.speech"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("412A00.cup"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("412A00.menu"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("412A00.t0"), [69, 69, 69, 69, 69, 69, 69]);
        assert_eq!(r634lc_obs("412A00.t1"), [71, 71, 71, 71, 71, 71, 71]);
        assert_eq!(r634lc_obs("412A00.t2"), [70, 70, 70, 70, 70, 70, 70]);
        assert_eq!(r634lc_obs("412A00.t3"), [69, 69, 69, 69, 69, 69, 69]);
        assert_eq!(r634lc_obs("412A00.t4"), [69, 69, 69, 69, 69, 69, 69]);
        assert_eq!(r634lc_obs("412A00.t5"), [69, 69, 69, 69, 69, 69, 69]);
        assert_eq!(r634lc_412a00_force(true), 99);
        assert_eq!(r634lc_412a00_force(false), 100);
        assert_eq!(r634lc_412a00_roll(14), 99);
        assert_eq!(r634lc_412a00_roll(15), 15);
        assert_eq!(R634LC_412A00_COP_SLOTS, 4);
        assert_eq!(r634lc_obs("412A00.t0")[0], 0x45);
        assert_eq!(r634lc_obs("412A00.t1")[0], 0x47);
        assert_eq!(r634lc_obs("412A00.t2")[0], 0x46);
    }

    #[test]
    fn r634lc_511790_texture_phase() {
        assert_eq!(r634lc_obs("511790.tick"), [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(
            r634lc_obs("511790.start"),
            [512, 512, 512, 512, 512, 0, 512]
        );
        assert_eq!(r634lc_obs("511790.racers"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("511790.bits"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("511790.p0"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("511790.p1"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("511790.p2"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("511790.p3"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("511790.p4"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("511790.p5"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("511790.p6"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("511790.p7"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("511790.map"), [1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(r634lc_511790_elapsed(559, 512), 0);
        assert_eq!(r634lc_511790_elapsed(632, 512), 1);
        assert_eq!(r634lc_511790_elapsed(100, 512), 0);
        assert_eq!(r634lc_511790_elapsed(512 + 120 * 600, 512), 600);
        assert_eq!(r634lc_511790_clears(0), 0b10);
        assert_eq!(r634lc_511790_clears(1), 0b1110_0000);
        assert_eq!(r634lc_511790_clears(2), 0b1110_0100);
        assert_eq!(r634lc_511790_clears(3), 0b1_0010_1100);
        assert_eq!(r634lc_511790_clears(4), 0xF0);
        assert_eq!(r634lc_511790_clears(5), 0);
        assert_eq!(R634LC_511790_SLOTS.len(), 9);
        assert_eq!(
            r634lc_511790_elapsed(r634lc_obs("511790.tick")[0], r634lc_obs("511790.start")[0]),
            0
        );
    }

    #[test]
    fn r634lc_461430_markers() {
        assert_eq!(
            r634lc_obs("461430.step"),
            [1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 1045220557]
        );
        assert_eq!(
            r634lc_obs("461430.thrLo"),
            [858993459, 858993459, 858993459, 858993459, 858993459, 858993459, 858993459]
        );
        assert_eq!(
            r634lc_obs("461430.thrHi"),
            [3218289459, 3218289459, 3218289459, 3218289459, 3218289459, 3218289459, 3218289459]
        );
        assert_eq!(r634lc_obs("461430.tick"), [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(
            r634lc_obs("461430.code"),
            [1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707]
        );
        assert_eq!(f32::from_bits(r634lc_obs("461430.step")[0]), 0.2f32);
        let bits =
            ((r634lc_obs("461430.thrHi")[0] as u64) << 32) | r634lc_obs("461430.thrLo")[0] as u64;
        assert!((f64::from_bits(bits) + 0.3).abs() < 1e-12);
        assert!(r634lc_461430_marker_ok(b'H'));
        assert!(r634lc_461430_marker_ok(b'P'));
        assert!(!r634lc_461430_marker_ok(b'X'));
        assert_eq!(r634lc_461430_digit(b'7'), 7);
        assert_eq!(r634lc_461430_digit(b'x'), 5);
        assert_eq!(r634lc_461430_color(b'R'), 0xFF0000);
        assert_eq!(r634lc_461430_color(b'Y'), 0xFFFF00);
        assert_eq!(r634lc_461430_color(b'B'), 0xFF);
        assert_eq!(r634lc_461430_color(b'?'), 0xFFFFFF);
        assert_eq!(r634lc_461430_color(b'O'), 14_984_192);
        assert!(r634lc_461430_visible(b'T', false, 0, 0, 0));
        assert!(!r634lc_461430_visible(b'H', false, 0, 0, 0));
        assert!(r634lc_461430_visible(b'H', true, 0, 0, 0));
        assert!(r634lc_461430_visible(b'S', false, 1, 0, 0));
        assert!(!r634lc_461430_visible(b'S', false, 1, 0, b'O'));
    }

    #[test]
    fn r634lc_4d24c0_board() {
        assert_eq!(
            r634lc_obs("4D24C0.r0"),
            [1074790400, 1074790400, 1074790400, 1074790400, 1074790400, 0, 1074790400]
        );
        assert_eq!(
            r634lc_obs("4D24C0.r1"),
            [1116733440, 1116733440, 1116733440, 1116733440, 1116733440, 0, 1116733440]
        );
        assert_eq!(
            r634lc_obs("4D24C0.r2"),
            [1104674816, 1104674816, 1104674816, 1104674816, 1104674816, 0, 1104674816]
        );
        assert_eq!(
            r634lc_obs("4D24C0.r3"),
            [1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008]
        );
        assert_eq!(
            r634lc_obs("4D24C0.r4"),
            [1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008]
        );
        assert_eq!(
            r634lc_obs("4D24C0.m1"),
            [1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824]
        );
        assert_eq!(
            r634lc_obs("4D24C0.m2"),
            [1090519040, 1090519040, 1090519040, 1090519040, 1090519040, 1090519040, 1090519040]
        );
        assert_eq!(
            r634lc_obs("4D24C0.m3"),
            [1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616]
        );
        assert_eq!(r634lc_obs("4D24C0.players"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            r634lc_obs("4D24C0.width"),
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(
            r634lc_obs("4D24C0.height"),
            [2160, 2160, 2160, 2160, 2160, 480, 2160]
        );
        assert_eq!(
            r634lc_obs("4D24C0.clock"),
            [1129840640, 1129840640, 1129840640, 1129840640, 1129840640, 0, 1129840640]
        );
        assert_eq!(
            r634lc_obs("4D24C0.clock2"),
            [1107034112, 1107034112, 1107034112, 1107034112, 1107034112, 0, 1107034112]
        );
        assert_eq!(
            r634lc_obs("4D24C0.clock3"),
            [1129545728, 1129545728, 1129545728, 1129545728, 1129545728, 0, 1129545728]
        );
        assert_eq!(
            r634lc_obs("4D24C0.clock4"),
            [1114832896, 1114832896, 1114832896, 1114832896, 1114832896, 0, 1114832896]
        );
        assert_eq!(r634lc_obs("4D24C0.buf"), [45, 45, 45, 45, 45, 0, 45]);
        assert_eq!(r634lc_obs("4D24C0.flag"), [0, 0, 0, 0, 0, 0, 0]);
        assert!(close(r634lc_4d24c0_row_delta(117.0, 2160.0), 0.054166667));
        assert!(close(
            r634lc_4d24c0_tick_scaled(8, 2.25, 27.0, 72.0, 2160),
            (72.0 + 27.0 + 18.0) / 2160.0
        ));
        assert_eq!(R634LC_4D24C0_ROWS, 5);
        assert_eq!(f32::from_bits(r634lc_obs("4D24C0.r0")[0]), 2.25);
        assert_eq!(f32::from_bits(r634lc_obs("4D24C0.r1")[0]), 72.0);
        assert_eq!(f32::from_bits(r634lc_obs("4D24C0.r2")[0]), 27.0);
        assert_eq!(f32::from_bits(r634lc_obs("4D24C0.m1")[0]), 2.0);
        assert_eq!(f32::from_bits(r634lc_obs("4D24C0.m2")[0]), 8.0);
        assert_eq!(f32::from_bits(r634lc_obs("4D24C0.m3")[0]), 9.0);
        assert_eq!(r634lc_obs("4D24C0.buf")[0], b'-' as u32);
    }

    #[test]
    fn r634lc_5203d0_rows() {
        assert_eq!(
            r634lc_obs("5203D0.font"),
            [1076677837, 1076677837, 1076677837, 1076677837, 1076677837, 0, 1076677837]
        );
        assert_eq!(r634lc_obs("5203D0.count"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("5203D0.count2"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("5203D0.code"),
            [1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347]
        );
        assert!(r634lc_5203d0_show_lap(0));
        assert!(r634lc_5203d0_show_lap(499));
        // 0x520763..0x52077C signed cmp: lap<500 || lap>599; 500 and 599 are inside.
        assert!(!r634lc_5203d0_show_lap(500));
        assert!(!r634lc_5203d0_show_lap(501));
        assert!(!r634lc_5203d0_show_lap(550));
        assert!(!r634lc_5203d0_show_lap(599));
        assert!(r634lc_5203d0_show_lap(600));
        assert_eq!(r634lc_5203d0_row_y(10, 7, 3), 31);
        assert_eq!(r634lc_5203d0_type_color(1), 0xFFAA_0000);
        assert_eq!(r634lc_5203d0_type_color(3), 0xFFFF_FFFF);
        assert_eq!(r634lc_5203d0_type_color(0), 0xFFAA_0000);
        assert_eq!(
            f32::from_bits(r634lc_obs("5203D0.font")[0]),
            2.700000047683716
        );
    }

    #[test]
    fn r634lc_508d70_setup() {
        assert_eq!(
            r634lc_obs("508D70.styleA"),
            [256, 256, 256, 256, 256, 256, 256]
        );
        assert_eq!(
            r634lc_obs("508D70.styleB"),
            [256, 256, 256, 256, 256, 128, 256]
        );
        assert_eq!(
            r634lc_obs("508D70.vec0"),
            [1043878380, 1043878380, 1043878380, 1043878380, 1043878380, 1043878380, 1043878380]
        );
        assert_eq!(
            r634lc_obs("508D70.vec1"),
            [1044549468, 1044549468, 1044549468, 1044549468, 1044549468, 1044549468, 1044549468]
        );
        assert_eq!(
            r634lc_obs("508D70.vec2"),
            [1044549468, 1044549468, 1044549468, 1044549468, 1044549468, 1044549468, 1044549468]
        );
        assert_eq!(r634lc_obs("508D70.racers"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            r634lc_obs("508D70.list"),
            [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248]
        );
        assert_eq!(r634lc_obs("508D70.label"), [10, 10, 10, 10, 10, 10, 10]);
        assert_eq!(
            r634lc_obs("508D70.off"),
            [4148, 4148, 4148, 4148, 4148, 0, 4148]
        );
        assert_eq!(r634lc_obs("508D70.mode"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(R634LC_508D70_STYLE, 256);
        assert_eq!(r634lc_obs("508D70.styleA")[0], 256);
        assert_eq!(r634lc_obs("508D70.styleB")[0], 256);
        assert_eq!(f32::from_bits(R634LC_508D70_VEC[0]), 0.18000000715255737);
        assert_eq!(f32::from_bits(R634LC_508D70_VEC[1]), 0.1899999976158142);
        assert_eq!(R634LC_508D70_VEC[2], 0x3E42_8F5C);
        assert_eq!(r634lc_508d70_label_slot(2), 56);
        assert_eq!(r634lc_508d70_suffix_mode(49, false), 1);
        assert_eq!(r634lc_508d70_suffix_mode(50, false), 0);
        assert_eq!(R634LC_508D70_COPY_DWORDS, 12);
    }

    #[test]
    fn r634lc_54fed0_init() {
        assert_eq!(
            r634lc_obs("54FED0.lock"),
            [11800544, 2035680, 2035680, 42930144, 2035680, 11014112, 2035680]
        );
        assert_eq!(r634lc_obs("54FED0.def"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("54FED0.cb"),
            [5615488, 5615488, 5615488, 5615488, 5615488, 5615488, 5615488]
        );
        assert_eq!(r634lc_obs("54FED0.msg"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("54FED0.tmpl"),
            [1464421956, 1464421956, 1464421956, 1464421956, 1464421956, 1464421956, 1464421956]
        );
        assert_eq!(r634lc_obs("54FED0.err"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_54fed0_flags(true, true, false, false, 2), 0x42);
        assert_eq!(r634lc_54fed0_flags(false, false, true, true, 2), 0x08);
        assert_eq!(r634lc_54fed0_flags(true, false, false, false, 1), 0x02);
        assert_eq!(r634lc_54fed0_flags(false, true, false, false, 1), 0x00);
        assert_eq!(r634lc_obs("54FED0.cb")[0], 0x55_AF80);
        assert_eq!(R634LC_54FED0_RETRY_FLAGS, 0x2A);
    }

    #[test]
    fn r634lc_446ed0_ring() {
        assert_eq!(r634lc_obs("446ED0.tick"), [8, 8, 8, 8, 8, 8, 8]);
        assert_eq!(r634lc_obs("446ED0.a0"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("446ED0.a1"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("446ED0.a2"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("446ED0.c0"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("446ED0.c1"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("446ED0.c2"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("446ED0.ring"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("446ED0.grp"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("446ED0.xs"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("446ED0.ys"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("446ED0.code"),
            [1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347]
        );
        assert_eq!(r634lc_446ed0_next(191), 0);
        assert_eq!(r634lc_446ed0_next(0), 1);
        assert_eq!(r634lc_446ed0_group(9), 1);
        assert_eq!(r634lc_446ed0_group(191), 23);
        assert_eq!(r634lc_446ed0_span(10.0, 20.0, 2.0, 3.0), (16.0, 20.0));
        assert_eq!(r634lc_446ed0_span(10.0, 20.0, -2.0, 3.0), (10.0, 26.0));
        assert_eq!(r634lc_446ed0_colour(0), 0);
        // 0x447083..0x4470C4: k=1 truncates to 0 in both channels; k=2 is non-zero.
        assert_eq!(r634lc_446ed0_colour(1), 0);
        assert_eq!(r634lc_446ed0_colour(2), 0x0001_0101);
        assert_eq!(r634lc_446ed0_colour(16), 0x060F_0F0F);
        assert_eq!(r634lc_446ed0_colour(127), 0x377E_7E7E);
        assert_eq!(r634lc_446ed0_colour(128), 0x377F_7F7F);
        assert_eq!(r634lc_446ed0_colour(255), 0x6EFE_FEFE);
        assert_eq!(r634lc_446ed0_colour(256), 0x6EFE_FEFE);
        // 0x44708B is a signed `jl`: a negative shifted value skips saturation.
        assert_eq!(r634lc_446ed0_colour(0x0080_0000), 0);
        assert_eq!(R634LC_446ED0_SEGMENTS, 192);
        assert_eq!(R634LC_446ED0_GROUP, 8);
    }

    #[test]
    fn r634lc_4252b0_windows() {
        assert_eq!(r634lc_obs("4252B0.mode"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("4252B0.code"),
            [2304071249, 2304071249, 2304071249, 2304071249, 2304071249, 2304071249, 2304071249]
        );
        assert_eq!(r634lc_4252b0_threshold(550), Some(0x1F0E));
        assert_eq!(r634lc_4252b0_threshold(30), Some(0x1F0E));
        assert_eq!(r634lc_4252b0_threshold(3), Some(0x1E78));
        assert_eq!(r634lc_4252b0_threshold(60), Some(0x1EDC));
        assert_eq!(r634lc_4252b0_threshold(1070), Some(0x1EDC));
        assert_eq!(r634lc_4252b0_threshold(1071), None);
        assert_eq!(r634lc_4252b0_threshold(0), None);
        assert!(r634lc_4252b0_triggers(550, 7951));
        assert!(!r634lc_4252b0_triggers(550, 7950));
        assert!(r634lc_4252b0_triggers(3, 7801));
        assert!(!r634lc_4252b0_triggers(3, 7800));
        assert!(r634lc_4252b0_triggers(60, 7901));
        assert!(!r634lc_4252b0_triggers(60, 7900));
        assert!(!r634lc_4252b0_triggers(0, 7999));
    }

    #[test]
    fn r634lc_5121d0_controller() {
        assert_eq!(r634lc_obs("5121D0.mode"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("5121D0.cur"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("5121D0.pending"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("5121D0.timer"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("5121D0.slot"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("5121D0.result"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("5121D0.sub"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("5121D0.toggle"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("5121D0.ids"), [15, 15, 15, 15, 15, 15, 15]);
        assert_eq!(r634lc_obs("5121D0.map"), [1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(r634lc_obs("5121D0.sel"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("5121D0.bits"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_5121d0_players(0), 1);
        assert_eq!(r634lc_5121d0_players(1), 2);
        assert_eq!(r634lc_5121d0_next_slot(8), 0);
        assert_eq!(r634lc_5121d0_next_slot(3), 4);
        assert_eq!(r634lc_5121d0_prev_slot(0), 8);
        assert_eq!(r634lc_5121d0_sub_step(3, 1), 0);
        assert_eq!(r634lc_5121d0_sub_step(0, 1), 1);
        assert_eq!(r634lc_5121d0_toggle(0), 1);
        assert_eq!(r634lc_5121d0_toggle(1), 0);
        assert_eq!(r634lc_5121d0_toggle(7), 6);
    }

    #[test]
    fn r634lc_424160_sparks() {
        assert_eq!(r634lc_obs("424160.mode"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("424160.mode2"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("424160.scale"),
            [931135488, 931135488, 931135488, 931135488, 931135488, 931135488, 931135488]
        );
        assert_eq!(
            r634lc_obs("424160.d0"),
            [4293941039, 4293941039, 4293941039, 4293941039, 4293941039, 4293941039, 4293941039]
        );
        assert_eq!(
            r634lc_obs("424160.d1"),
            [756110, 756110, 756110, 756110, 756110, 756110, 756110]
        );
        assert_eq!(
            r634lc_obs("424160.d2"),
            [4238894393, 4238894393, 4238894393, 4238894393, 4238894393, 4238894393, 4238894393]
        );
        assert_eq!(r634lc_obs("424160.f0"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("424160.f1"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("424160.entry"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("424160.cup"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(5625u32 >> 2, 1406);
        assert_eq!(r634lc_424160_power(0, true), 127);
        assert_eq!(r634lc_424160_power(1406, true), 0);
        assert_eq!(r634lc_424160_power(1407, true), 0);
        assert_eq!(r634lc_424160_power(1250, false), 63);
        assert_eq!(r634lc_424160_power(2500, false), 0);
        assert!(r634lc_424160_band(235));
        assert!(r634lc_424160_band(1018));
        assert!(!r634lc_424160_band(234));
        // 0x424380..0x4243D5: signed windows 235..310 | 415..590 | 610..1018.
        assert!(!r634lc_424160_band(310 + 1));
        assert!(!r634lc_424160_band(415 - 1));
        assert!(r634lc_424160_band(531));
        assert!(r634lc_424160_band(550));
        assert!(r634lc_424160_band(590));
        assert!(!r634lc_424160_band(591));
        assert!(!r634lc_424160_band(610 - 1));
        assert!(r634lc_424160_band(610));
        assert!(!r634lc_424160_band(1019));
        assert_eq!(r634lc_obs("424160.scale")[0], 0x3780_0000);
    }

    #[test]
    fn r634lc_554a80_blitter() {
        assert_eq!(r634lc_obs("554A80.mode"), [16, 16, 16, 16, 16, 16, 16]);
        assert_eq!(r634lc_obs("554A80.guard"), [1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(r634lc_obs("554A80.clipL"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("554A80.clipT"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("554A80.clipR"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("554A80.clipB"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("554A80.base"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("554A80.row"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("554A80.xoff"),
            [86902832, 43321392, 44042288, 43452464, 43321392, 43321392, 42797104]
        );
        assert_eq!(r634lc_obs("554A80.stride"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("554A80.src"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("554A80.depth"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_554a80_kind(16), "blend16");
        assert_eq!(r634lc_554a80_kind(15), "blend15");
        assert_eq!(r634lc_554a80_kind(8), "delegate8");
        assert_eq!(r634lc_554a80_kind(0), "bpp");
        assert!(r634lc_554a80_fast(
            10, 10, 20, 20, 0, 0, 100, 100, false, false
        ));
        assert!(!r634lc_554a80_fast(
            10, 10, 20, 20, 0, 0, 100, 100, true, true
        ));
        assert!(!r634lc_554a80_fast(
            90, 10, 20, 20, 0, 0, 100, 100, false, false
        ));
        assert!(!r634lc_554a80_fast(
            10, 90, 20, 20, 0, 0, 100, 100, false, false
        ));
        assert_eq!(r634lc_554a80_pairs(5), 3);
        assert_eq!(r634lc_554a80_pairs(4), 2);
        assert_eq!(r634lc_554a80_pairs(1), 1);
    }

    #[test]
    fn r634lc_533a80_sfx() {
        assert_eq!(
            r634lc_obs("533A80.s0"),
            [1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000]
        );
        assert_eq!(
            r634lc_obs("533A80.s1"),
            [1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000]
        );
        assert_eq!(
            r634lc_obs("533A80.s2"),
            [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]
        );
        assert_eq!(
            r634lc_obs("533A80.s3"),
            [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]
        );
        assert_eq!(
            r634lc_obs("533A80.at0lo"),
            [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378]
        );
        assert_eq!(
            r634lc_obs("533A80.at0hi"),
            [1070176665, 1070176665, 1070176665, 1070176665, 1070176665, 1070176665, 1070176665]
        );
        assert_eq!(
            r634lc_obs("533A80.at1lo"),
            [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378]
        );
        assert_eq!(
            r634lc_obs("533A80.at1hi"),
            [1071225241, 1071225241, 1071225241, 1071225241, 1071225241, 1071225241, 1071225241]
        );
        assert_eq!(
            r634lc_obs("533A80.at2lo"),
            [858993459, 858993459, 858993459, 858993459, 858993459, 858993459, 858993459]
        );
        assert_eq!(
            r634lc_obs("533A80.at2hi"),
            [1071854387, 1071854387, 1071854387, 1071854387, 1071854387, 1071854387, 1071854387]
        );
        assert_eq!(
            r634lc_obs("533A80.at3lo"),
            [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378]
        );
        assert_eq!(
            r634lc_obs("533A80.at3hi"),
            [1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817]
        );
        assert_eq!(r634lc_obs("533A80.tick"), [8, 8, 8, 8, 8, 8, 8]);
        assert_eq!(r634lc_obs("533A80.screen"), [32, 32, 32, 32, 32, 0, 32]);
        assert_eq!(r634lc_obs("533A80.flag"), [4, 4, 4, 4, 4, 0, 4]);
        assert_eq!(
            r634lc_obs("533A80.col0"),
            [198, 198, 198, 198, 198, 198, 198]
        );
        assert_eq!(
            r634lc_obs("533A80.col1"),
            [207, 207, 207, 207, 207, 207, 207]
        );
        assert_eq!(
            r634lc_obs("533A80.col2"),
            [210, 210, 210, 210, 210, 210, 210]
        );
        assert_eq!(r634lc_obs("533A80.flagA"), [12, 12, 12, 12, 12, 0, 12]);
        assert_eq!(r634lc_obs("533A80.flagB"), [12, 12, 12, 12, 12, 0, 12]);
        assert_eq!(r634lc_obs("533A80.flagC"), [12, 12, 12, 12, 12, 0, 12]);
        assert_eq!(
            r634lc_obs("533A80.lin"),
            [2097184, 2097184, 2097184, 2097184, 2097184, 0, 2097184]
        );
        assert_eq!(
            r634lc_obs("533A80.glw"),
            [4194368, 4194368, 4194368, 4194368, 4194368, 0, 4194368]
        );
        assert_eq!(
            r634lc_obs("533A80.shad"),
            [4194368, 4194368, 4194368, 4194368, 4194368, 0, 4194368]
        );
        assert_eq!(
            r634lc_obs("533A80.csha"),
            [4194368, 4194368, 4194368, 4194368, 4194368, 0, 4194368]
        );
        assert_eq!(r634lc_533a80_lin_offset(0), 24_576);
        assert_eq!(r634lc_533a80_lin_offset(9), 24_684);
        assert!(close(r634lc_533a80_tone(0.25, 0.25, 0.5, 1.0, 0.2), 1.2));
        for i in 0..10u32 {
            assert_eq!(24_576 + 12 * i, r634lc_533a80_lin_offset(i));
        }
        assert_eq!(r634lc_obs("533A80.flag")[0] & 4, 4);
        assert_eq!(r634lc_obs("533A80.flagA")[0] & 8, 8);
        assert_eq!(r634lc_obs("533A80.flagB")[0] & 8, 8);
        assert_eq!(r634lc_obs("533A80.flagC")[0] & 8, 8);
        assert_eq!(r634lc_obs("533A80.col0")[0], 198);
        assert_eq!(r634lc_obs("533A80.col1")[0], 207);
        assert_eq!(r634lc_obs("533A80.col2")[0], 210);
    }

    #[test]
    fn r634lc_4a6f90_row() {
        assert_eq!(
            r634lc_obs("4A6F90.table"),
            [393216, 393216, 393216, 393216, 393216, 1245184, 393216]
        );
        assert_eq!(
            r634lc_obs("4A6F90.code"),
            [1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707]
        );
        assert_eq!(r634lc_4a6f90_bright_a(0), 545_221);
        assert_eq!(r634lc_4a6f90_bright_b(0), 277_399);
        assert_eq!(
            r634lc_4a6f90_bright_a(255),
            255u32.wrapping_shl(24).wrapping_add(545_221)
        );
        assert_eq!(r634lc_4a6f90_text_color(0), 0x00FF_FFFF);
        assert_eq!(r634lc_4a6f90_text_color(254), (254u32 << 24) + 0xFF_FFFF);
        assert_eq!(r634lc_4a6f90_text_color(255), 0xFFFF_FFFF);
        assert_eq!(r634lc_4a6f90_row_y(15, 2), 47);
        assert_eq!(R634LC_4A6F90_SEL_COLOR, 0x8008_51C5);
    }

    #[test]
    fn r634lc_470ef0_tune_menu() {
        assert_eq!(r634lc_obs("470EF0.mode"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(r634lc_obs("470EF0.menu"), [2, 2, 2, 2, 2, 1, 2]);
        assert_eq!(r634lc_obs("470EF0.count"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("470EF0.word"),
            [674, 674, 674, 674, 674, 674, 674]
        );
        assert_eq!(r634lc_obs("470EF0.a"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.b"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.c"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.d"), [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(r634lc_obs("470EF0.e"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.f"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.g"), [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(r634lc_obs("470EF0.h"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.i"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.j"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.k"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.l"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.m"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.n"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.o"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("470EF0.p"), [0, 0, 0, 0, 0, 0, 0]);
        let l = r634lc_470ef0_list(3);
        assert_eq!(l, vec![674, 675, 676, 0]);
        let l = r634lc_470ef0_list(30);
        assert_eq!(l.len(), 25);
        assert_eq!(l[23], 674 + 23);
        assert_eq!(l[24], 0);
        assert_eq!(r634lc_470ef0_resets(5, 7, 10), 3);
        assert_eq!(r634lc_470ef0_resets(5, 6, 10), 2);
        assert_eq!(r634lc_470ef0_resets(5, 7, 6), 1);
        assert_eq!(r634lc_470ef0_resets(5, 6, 6), 0);
    }

    #[test]
    fn r634lc_4be620_slider() {
        assert_eq!(r634lc_obs("4BE620.count"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("4BE620.x"), [365, 365, 365, 365, 365, 359, 56]);
        assert_eq!(r634lc_obs("4BE620.y"), [460, 460, 460, 460, 460, 202, 103]);
        assert_eq!(
            r634lc_obs("4BE620.code"),
            [1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089]
        );
        assert_eq!(r634lc_4be620_cursor(100, 50, 400, 80), (400, 90));
        assert_eq!(r634lc_4be620_step(0, -1), 0);
        assert_eq!(r634lc_4be620_step(3, 1), 3);
        assert_eq!(r634lc_4be620_step(1, 1), 2);
        assert_eq!(r634lc_4be620_step(2, -1), 1);
        assert!(r634lc_obs("4BE620.count")[0] <= 1);
    }

    #[test]
    fn r634lc_49afa0_metrics() {
        assert_eq!(r634lc_obs("49AFA0.list"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("49AFA0.metric"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r634lc_obs("49AFA0.pair"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r634lc_obs("49AFA0.code"),
            [1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089]
        );
        assert_eq!(r634lc_49afa0_metric(1, 0), 45);
        assert_eq!(r634lc_49afa0_metric(1, 1), 70);
        assert_eq!(r634lc_49afa0_metric(1, 2), 100);
        assert_eq!(r634lc_49afa0_metric(1, 3), 72);
        assert_eq!(r634lc_49afa0_metric(1, 4), 0);
        assert_eq!(r634lc_49afa0_metric(2, 0), 5);
        assert_eq!(r634lc_49afa0_metric(3, 0), 4);
        assert_eq!(r634lc_49afa0_metric(4, 0), 30);
        assert_eq!(r634lc_49afa0_metric(8, 0), 2);
        assert_eq!(r634lc_49afa0_metric(0, 0), 0);
        assert_eq!(R634LC_49AFA0_WIDTHS, [5, 3, 3, 5]);
        assert_eq!(r634lc_49afa0_text_left(0, 10, 40), 30);
        assert_eq!(r634lc_49afa0_text_left(1, 10, 40), 13);
        assert_eq!(r634lc_49afa0_text_top(10, 40), 25);
    }
}
