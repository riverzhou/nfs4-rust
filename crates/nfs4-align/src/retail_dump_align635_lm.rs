//! Round 635 Batch LM -- dump-numeric alignment of the two largest T2 bodies:
//! `sub_50A3B0` (5710 B) and `sub_4DC790` (6130 B).
//!
//! Primary references: `re/decompiled/all/0050A3B0_sub_50A3B0.c` and
//! `re/decompiled/all/004DC790_sub_4DC790.c`. All values below were read through the
//! shared `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! `kit.row(...)`, `kit.write_ledger(out_dir, rows)`) over its seven ranges-mapped
//! sparse dumps. `R635LM_OBS` holds the observed dword in each dump, in
//! `R635LM_DUMPS` order. Both code ranges are byte-identical in 7/7 dumps.
//!
//! `sub_50A3B0` is the per-racer lamp/glow billboard batch: it walks the 64-byte
//! descriptor list reached from racer+2584 (count at +88), transforms descriptor
//! positions (base+92+12*i) by the 3x3+translation arguments, picks the ARGB from the
//! descriptor colour char, and applies per-opcode enable gates plus a time fade, a
//! pulse ramp and a distance-derived size/alpha.
//!
//! `sub_4DC790` is the radar/track plot: it rotates the 137-point map polyline by the
//! player's 24-node heading, clips segments to the fixed radar rectangle, appends
//! 32-byte points to the 0x811570 buffer (count at 0x81156C, id at +16), then draws
//! racer markers (84/60/84 units) and runs the cursor hit test against the buffer.

#![allow(dead_code)]

pub const R635LM_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R635LmFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R635LM_FUNCS: [R635LmFn; 2] = [
    R635LmFn {
        name: "sub_50A3B0",
        ea: 0x0050_A3B0,
        size: 5710,
        sha256: "628e0de94e05b600a9ceb2ddf6957bcca347ca50183a7b0e6761dec1e555ad3f",
        fnv64: 0x0058_B65C_E968_2A55,
        semantic: "per-racer lamp/glow batch: 15-item 64-B list at racer+2584 (count +88); skip hidden racer+2676+i; op char item+2600 in P/R/B/T/H/S, colour char +2601 B/R/O/W/Y, cond +2603, kind/period/phase +2604/+2605/+2606; position base+92+12*i -> column-vector 3x3 matrix + translation; gates P:ctx1524, R:ctx1107==0, B:ctx1105, T:ctx1524||ctx1105, H/S special ctx504&0x20 && ctx1772 && letter(cond); fade=clamp(1-t/765*0.3,0.7,1); pulse(t>30)=(t-30)/30 half when classic; gain=(x>0.25?1:4x); size x*0.8 (R max(x,0.25)*0.3)*fade*0.2*kind; alpha gain*{P128,R255,B198,H198,T ctx451?198:128}*fade; shadow argb*166>>8 when ctx2312<100; phase letter O<=0.5 else E; tail ctx908 - flt_86FA94",
        test: "r635lm_50a3b0_markers",
    },
    R635LmFn {
        name: "sub_4DC790",
        ea: 0x004D_C790,
        size: 6130,
        sha256: "0e40e8fa2cd9fb09327b17852066fd61529e250a5015bdcf6b37969a39872891",
        fnv64: 0xBA6C_79F1_74C1_7F30,
        semantic: "radar/track plot: 137-point polyline 810D3C/40 rotated by 24-node heading sum (sub_547250=atan2(x,y)*0x5A9E78=0.159154958) -> sin@81A570 cos@81A574; centre 81A578/80, scale 81A588=193.5, flip 7C4CF4; rect 4.5/391.5/76.5/526.5 at 81154C..58; clip bits 1/2/8/4, endpoint clip + 32-B points at 811570 (count 81156C+=2, id +16); 8 racers 661AC8 (id+488), sizes 84/60/84 from 81A5E8/F0/F8, colours 81A590; cursor 853B84/88 hit, 7C4BE4 exclusion 0.3125/0.6875 x 0.91/0.9975, pick 43A990, 52F950(0.6), clamp sw-8-w",
        test: "r635lm_4dc790_radar",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R635LmObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R635LM_OBS: [R635LmObs; 124] = [
    R635LmObs {
        label: "50A3B0.code",
        ea: 0x0050A3B0,
        vals: [
            2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510,
        ],
    },
    R635LmObs {
        label: "50A3B0.tick",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R635LmObs {
        label: "50A3B0.qword",
        ea: 0x00829058,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.qword_hi",
        ea: 0x0082905C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.flip",
        ea: 0x007C4CF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.aim_extra",
        ea: 0x007C4CF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.drawgate",
        ea: 0x00829060,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.hudgate",
        ea: 0x00828FDC,
        vals: [0, 0, 0, 0, 0, 0, 1],
    },
    R635LmObs {
        label: "50A3B0.ghost",
        ea: 0x007C3C00,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.classic",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.sel",
        ea: 0x007C4D24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.sw",
        ea: 0x00853A98,
        vals: [3840, 3840, 3840, 3840, 3840, 640, 3840],
    },
    R635LmObs {
        label: "50A3B0.sh",
        ea: 0x00853A9C,
        vals: [2160, 2160, 2160, 2160, 2160, 480, 2160],
    },
    R635LmObs {
        label: "50A3B0.mouse_x",
        ea: 0x00853B84,
        vals: [365, 365, 365, 365, 365, 0, 339],
    },
    R635LmObs {
        label: "50A3B0.mouse_y",
        ea: 0x00853B88,
        vals: [460, 460, 460, 460, 460, 0, 464],
    },
    R635LmObs {
        label: "50A3B0.hover",
        ea: 0x00821B39,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.hovergate",
        ea: 0x008290AC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.nodes",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R635LmObs {
        label: "50A3B0.points",
        ea: 0x0081153C,
        vals: [137, 137, 137, 137, 137, 0, 137],
    },
    R635LmObs {
        label: "50A3B0.racers",
        ea: 0x00661A64,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R635LmObs {
        label: "50A3B0.police",
        ea: 0x00661A7C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.f0.7",
        ea: 0x0059E24F,
        vals: [
            1060320051, 1060320051, 1060320051, 1060320051, 1060320051, 1060320051, 1060320051,
        ],
    },
    R635LmObs {
        label: "50A3B0.fneg30",
        ea: 0x0059E25F,
        vals: [
            3253731328, 3253731328, 3253731328, 3253731328, 3253731328, 3253731328, 3253731328,
        ],
    },
    R635LmObs {
        label: "50A3B0.fthird",
        ea: 0x0059E263,
        vals: [
            1023969417, 1023969417, 1023969417, 1023969417, 1023969417, 1023969417, 1023969417,
        ],
    },
    R635LmObs {
        label: "50A3B0.f228",
        ea: 0x0059E277,
        vals: [
            1130627072, 1130627072, 1130627072, 1130627072, 1130627072, 1130627072, 1130627072,
        ],
    },
    R635LmObs {
        label: "50A3B0.f0.2",
        ea: 0x0059E27B,
        vals: [
            1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 1045220557,
        ],
    },
    R635LmObs {
        label: "50A3B0.f128",
        ea: 0x0059E297,
        vals: [
            1124073472, 1124073472, 1124073472, 1124073472, 1124073472, 1124073472, 1124073472,
        ],
    },
    R635LmObs {
        label: "50A3B0.f0.25",
        ea: 0x0059E29B,
        vals: [
            1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000,
        ],
    },
    R635LmObs {
        label: "50A3B0.f255",
        ea: 0x0059E29F,
        vals: [
            1132396544, 1132396544, 1132396544, 1132396544, 1132396544, 1132396544, 1132396544,
        ],
    },
    R635LmObs {
        label: "50A3B0.f198",
        ea: 0x0059E2A3,
        vals: [
            1128660992, 1128660992, 1128660992, 1128660992, 1128660992, 1128660992, 1128660992,
        ],
    },
    R635LmObs {
        label: "50A3B0.f2",
        ea: 0x0059E2A7,
        vals: [
            1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824,
        ],
    },
    R635LmObs {
        label: "50A3B0.d23f.lo",
        ea: 0x0059E23F,
        vals: [
            359317526, 359317526, 359317526, 359317526, 359317526, 359317526, 359317526,
        ],
    },
    R635LmObs {
        label: "50A3B0.d23f.hi",
        ea: 0x0059E243,
        vals: [
            1062562496, 1062562496, 1062562496, 1062562496, 1062562496, 1062562496, 1062562496,
        ],
    },
    R635LmObs {
        label: "50A3B0.d247.lo",
        ea: 0x0059E247,
        vals: [
            858993459, 858993459, 858993459, 858993459, 858993459, 858993459, 858993459,
        ],
    },
    R635LmObs {
        label: "50A3B0.d247.hi",
        ea: 0x0059E24B,
        vals: [
            1070805811, 1070805811, 1070805811, 1070805811, 1070805811, 1070805811, 1070805811,
        ],
    },
    R635LmObs {
        label: "50A3B0.d257.lo",
        ea: 0x0059E257,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.d257.hi",
        ea: 0x0059E25B,
        vals: [
            1077805056, 1077805056, 1077805056, 1077805056, 1077805056, 1077805056, 1077805056,
        ],
    },
    R635LmObs {
        label: "50A3B0.d267.lo",
        ea: 0x0059E267,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.d267.hi",
        ea: 0x0059E26B,
        vals: [
            1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672,
        ],
    },
    R635LmObs {
        label: "50A3B0.d26f.lo",
        ea: 0x0059E26F,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.d26f.hi",
        ea: 0x0059E273,
        vals: [
            1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912,
        ],
    },
    R635LmObs {
        label: "50A3B0.d27f.lo",
        ea: 0x0059E27F,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.d27f.hi",
        ea: 0x0059E283,
        vals: [
            1070596096, 1070596096, 1070596096, 1070596096, 1070596096, 1070596096, 1070596096,
        ],
    },
    R635LmObs {
        label: "50A3B0.d287.lo",
        ea: 0x0059E287,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.d287.hi",
        ea: 0x0059E28B,
        vals: [
            1074790400, 1074790400, 1074790400, 1074790400, 1074790400, 1074790400, 1074790400,
        ],
    },
    R635LmObs {
        label: "50A3B0.d28f.lo",
        ea: 0x0059E28F,
        vals: [
            2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378,
        ],
    },
    R635LmObs {
        label: "50A3B0.d28f.hi",
        ea: 0x0059E293,
        vals: [
            1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817,
        ],
    },
    R635LmObs {
        label: "50A3B0.d2af.lo",
        ea: 0x0059E2AF,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.d2af.hi",
        ea: 0x0059E2B3,
        vals: [
            1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824,
        ],
    },
    R635LmObs {
        label: "50A3B0.d2b7.lo",
        ea: 0x0059E2B7,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.d2b7.hi",
        ea: 0x0059E2BB,
        vals: [
            1073217536, 1073217536, 1073217536, 1073217536, 1073217536, 1073217536, 1073217536,
        ],
    },
    R635LmObs {
        label: "50A3B0.d2bf.lo",
        ea: 0x0059E2BF,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "50A3B0.d2bf.hi",
        ea: 0x0059E2C3,
        vals: [
            1081073664, 1081073664, 1081073664, 1081073664, 1081073664, 1081073664, 1081073664,
        ],
    },
    R635LmObs {
        label: "50A3B0.cls_digit",
        ea: 0x005C41B1,
        vals: [
            943208504, 943208504, 943208504, 943208504, 943208504, 943208504, 943208504,
        ],
    },
    R635LmObs {
        label: "50A3B0.cls_N",
        ea: 0x005C41CF,
        vals: [
            1212696648, 1212696648, 1212696648, 1212696648, 1212696648, 1212696648, 1212696648,
        ],
    },
    R635LmObs {
        label: "50A3B0.cls_R",
        ea: 0x005C41D3,
        vals: [
            1212696648, 1212696648, 1212696648, 1212696648, 1212696648, 1212696648, 1212696648,
        ],
    },
    R635LmObs {
        label: "50A3B0.cls_B",
        ea: 0x005C41C3,
        vals: [
            1482184792, 1482184792, 1482184792, 1482184792, 1482184792, 1482184792, 1482184792,
        ],
    },
    R635LmObs {
        label: "4DC790.code",
        ea: 0x004DC790,
        vals: [
            1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707,
        ],
    },
    R635LmObs {
        label: "4DC790.points",
        ea: 0x0081153C,
        vals: [137, 137, 137, 137, 137, 0, 137],
    },
    R635LmObs {
        label: "4DC790.xlo",
        ea: 0x00811550,
        vals: [
            1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008,
        ],
    },
    R635LmObs {
        label: "4DC790.xhi",
        ea: 0x00811558,
        vals: [
            1136902144, 1136902144, 1136902144, 1136902144, 1136902144, 0, 1136902144,
        ],
    },
    R635LmObs {
        label: "4DC790.ylo",
        ea: 0x0081154C,
        vals: [
            1117323264, 1117323264, 1117323264, 1117323264, 1117323264, 0, 1117323264,
        ],
    },
    R635LmObs {
        label: "4DC790.yhi",
        ea: 0x00811554,
        vals: [
            1141088256, 1141088256, 1141088256, 1141088256, 1141088256, 0, 1141088256,
        ],
    },
    R635LmObs {
        label: "4DC790.cx",
        ea: 0x0081A578,
        vals: [
            1128660992, 1128660992, 1128660992, 1128660992, 1128660992, 0, 1128660992,
        ],
    },
    R635LmObs {
        label: "4DC790.cy",
        ea: 0x0081A580,
        vals: [
            1133953024, 1133953024, 1133953024, 1133953024, 1133953024, 0, 1133953024,
        ],
    },
    R635LmObs {
        label: "4DC790.scale",
        ea: 0x0081A588,
        vals: [
            1128366080, 1128366080, 1128366080, 1128366080, 1128366080, 0, 1128366080,
        ],
    },
    R635LmObs {
        label: "4DC790.sin",
        ea: 0x0081A570,
        vals: [
            1062419344, 1062419344, 1062419344, 1062419344, 1062419344, 0, 0,
        ],
    },
    R635LmObs {
        label: "4DC790.cos",
        ea: 0x0081A574,
        vals: [
            3205537877, 3205537877, 3205537877, 3205537877, 3205537877, 0, 0,
        ],
    },
    R635LmObs {
        label: "4DC790.selfw",
        ea: 0x0081A5E8,
        vals: [
            1118306304, 1118306304, 1118306304, 1118306304, 1118306304, 0, 1118306304,
        ],
    },
    R635LmObs {
        label: "4DC790.selfh",
        ea: 0x0081A5EC,
        vals: [
            1118306304, 1118306304, 1118306304, 1118306304, 1118306304, 0, 1118306304,
        ],
    },
    R635LmObs {
        label: "4DC790.otherw",
        ea: 0x0081A5F8,
        vals: [
            1114636288, 1114636288, 1114636288, 1114636288, 1114636288, 0, 1114636288,
        ],
    },
    R635LmObs {
        label: "4DC790.otherh",
        ea: 0x0081A5FC,
        vals: [
            1114636288, 1114636288, 1114636288, 1114636288, 1114636288, 0, 1114636288,
        ],
    },
    R635LmObs {
        label: "4DC790.chkw",
        ea: 0x0081A5F0,
        vals: [
            1118306304, 1118306304, 1118306304, 1118306304, 1118306304, 0, 1118306304,
        ],
    },
    R635LmObs {
        label: "4DC790.chkh",
        ea: 0x0081A5F4,
        vals: [
            1118306304, 1118306304, 1118306304, 1118306304, 1118306304, 0, 1118306304,
        ],
    },
    R635LmObs {
        label: "4DC790.col0",
        ea: 0x0081A590,
        vals: [
            4294048767, 4294048767, 4294048767, 4294048767, 4294048767, 0, 4294048767,
        ],
    },
    R635LmObs {
        label: "4DC790.col1",
        ea: 0x0081A594,
        vals: [
            4293852159, 4294955264, 4294955265, 4293852159, 4294904832, 0, 4294955264,
        ],
    },
    R635LmObs {
        label: "4DC790.col2",
        ea: 0x0081A598,
        vals: [
            4294904832, 4294904832, 4293852159, 4294904832, 4279769112, 0, 4283193343,
        ],
    },
    R635LmObs {
        label: "4DC790.col3",
        ea: 0x0081A59C,
        vals: [
            4294955265, 4294903553, 4294959128, 4294955265, 4282816511, 0, 4294959128,
        ],
    },
    R635LmObs {
        label: "4DC790.col4",
        ea: 0x0081A5A0,
        vals: [
            4279769112, 4293918719, 4293522431, 4279769112, 4294955264, 0, 4278220543,
        ],
    },
    R635LmObs {
        label: "4DC790.col5",
        ea: 0x0081A5A4,
        vals: [
            4293522431, 4283193343, 4279440152, 4293522431, 4294048767, 0, 4293918719,
        ],
    },
    R635LmObs {
        label: "4DC790.col6",
        ea: 0x0081A5A8,
        vals: [
            4283193343, 4294955264, 4282532351, 4283193343, 4294955264, 0, 4294903553,
        ],
    },
    R635LmObs {
        label: "4DC790.col7",
        ea: 0x0081A5AC,
        vals: [
            4294955264, 4293131007, 4294955264, 4294955264, 4294048767, 0, 4293918719,
        ],
    },
    R635LmObs {
        label: "4DC790.nodes",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R635LmObs {
        label: "4DC790.racers",
        ea: 0x00661A64,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R635LmObs {
        label: "4DC790.police",
        ea: 0x00661A7C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.sw",
        ea: 0x00853A98,
        vals: [3840, 3840, 3840, 3840, 3840, 640, 3840],
    },
    R635LmObs {
        label: "4DC790.sh",
        ea: 0x00853A9C,
        vals: [2160, 2160, 2160, 2160, 2160, 480, 2160],
    },
    R635LmObs {
        label: "4DC790.mouse_x",
        ea: 0x00853B84,
        vals: [365, 365, 365, 365, 365, 0, 339],
    },
    R635LmObs {
        label: "4DC790.mouse_y",
        ea: 0x00853B88,
        vals: [460, 460, 460, 460, 460, 0, 464],
    },
    R635LmObs {
        label: "4DC790.flip",
        ea: 0x007C4CF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.classic",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.sel",
        ea: 0x007C4D24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.aim",
        ea: 0x007C4D28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.drawgate",
        ea: 0x00829060,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.hudgate",
        ea: 0x00828FDC,
        vals: [0, 0, 0, 0, 0, 0, 1],
    },
    R635LmObs {
        label: "4DC790.ghost",
        ea: 0x007C3C00,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.hover",
        ea: 0x00821B39,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.hovergate",
        ea: 0x008290AC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.rectptr",
        ea: 0x007CBAC4,
        vals: [8459596, 8459596, 8459596, 8459596, 8459596, 0, 8459596],
    },
    R635LmObs {
        label: "4DC790.bufcount",
        ea: 0x0081A600,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.clipmode",
        ea: 0x0081A5D0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.f0.5",
        ea: 0x00599C77,
        vals: [
            1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608,
        ],
    },
    R635LmObs {
        label: "4DC790.fneg1",
        ea: 0x00599C7B,
        vals: [
            3212836864, 3212836864, 3212836864, 3212836864, 3212836864, 3212836864, 3212836864,
        ],
    },
    R635LmObs {
        label: "4DC790.ftau",
        ea: 0x00599C7F,
        vals: [
            1086918619, 1086918619, 1086918619, 1086918619, 1086918619, 1086918619, 1086918619,
        ],
    },
    R635LmObs {
        label: "4DC790.f10",
        ea: 0x00599C83,
        vals: [
            1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 1092616192,
        ],
    },
    R635LmObs {
        label: "4DC790.finv65536",
        ea: 0x00599C93,
        vals: [
            931135488, 931135488, 931135488, 931135488, 931135488, 931135488, 931135488,
        ],
    },
    R635LmObs {
        label: "4DC790.d8b.lo",
        ea: 0x00599C8B,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.d8b.hi",
        ea: 0x00599C8F,
        vals: [
            1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672,
        ],
    },
    R635LmObs {
        label: "4DC790.d9b.lo",
        ea: 0x00599C9B,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.d9b.hi",
        ea: 0x00599C9F,
        vals: [
            1070858240, 1070858240, 1070858240, 1070858240, 1070858240, 1070858240, 1070858240,
        ],
    },
    R635LmObs {
        label: "4DC790.da3.lo",
        ea: 0x00599CA3,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LmObs {
        label: "4DC790.da3.hi",
        ea: 0x00599CA7,
        vals: [
            1072037888, 1072037888, 1072037888, 1072037888, 1072037888, 1072037888, 1072037888,
        ],
    },
    R635LmObs {
        label: "4DC790.dab.lo",
        ea: 0x00599CAB,
        vals: [
            1374389535, 1374389535, 1374389535, 1374389535, 1374389535, 1374389535, 1374389535,
        ],
    },
    R635LmObs {
        label: "4DC790.dab.hi",
        ea: 0x00599CAF,
        vals: [
            1072504504, 1072504504, 1072504504, 1072504504, 1072504504, 1072504504, 1072504504,
        ],
    },
    R635LmObs {
        label: "4DC790.db3.lo",
        ea: 0x00599CB3,
        vals: [
            515396076, 515396076, 515396076, 515396076, 515396076, 515396076, 515396076,
        ],
    },
    R635LmObs {
        label: "4DC790.db3.hi",
        ea: 0x00599CB7,
        vals: [
            1072688005, 1072688005, 1072688005, 1072688005, 1072688005, 1072688005, 1072688005,
        ],
    },
    R635LmObs {
        label: "4DC790.px0",
        ea: 0x00810D3C,
        vals: [
            1061687501, 1061687501, 1061687501, 1061687501, 1061687501, 0, 1061687501,
        ],
    },
    R635LmObs {
        label: "4DC790.py0",
        ea: 0x00810D40,
        vals: [
            1038809566, 1038809566, 1038809566, 1038809566, 1038809566, 0, 1038809566,
        ],
    },
    R635LmObs {
        label: "4DC790.px1",
        ea: 0x00810D44,
        vals: [
            1062225954, 1062225954, 1062225954, 1062225954, 1062225954, 0, 1062225954,
        ],
    },
    R635LmObs {
        label: "4DC790.py1",
        ea: 0x00810D48,
        vals: [
            1035613540, 1035613540, 1035613540, 1035613540, 1035613540, 0, 1035613540,
        ],
    },
    R635LmObs {
        label: "4DC790.px2",
        ea: 0x00810D4C,
        vals: [
            1062772732, 1062772732, 1062772732, 1062772732, 1062772732, 0, 1062772732,
        ],
    },
    R635LmObs {
        label: "4DC790.py2",
        ea: 0x00810D50,
        vals: [
            1032509629, 1032509629, 1032509629, 1032509629, 1032509629, 0, 1032509629,
        ],
    },
    R635LmObs {
        label: "4DC790.px3",
        ea: 0x00810D54,
        vals: [
            1063318316, 1063318316, 1063318316, 1063318316, 1063318316, 0, 1063318316,
        ],
    },
    R635LmObs {
        label: "4DC790.py3",
        ea: 0x00810D58,
        vals: [
            1026993355, 1026993355, 1026993355, 1026993355, 1026993355, 0, 1026993355,
        ],
    },
];

pub fn r635lm_obs(label: &str) -> [u32; 7] {
    let mut i = 0;
    while i < R635LM_OBS.len() {
        if R635LM_OBS[i].label == label {
            return R635LM_OBS[i].vals;
        }
        i += 1;
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// IsTable @ 0x5C4180 -- 256-byte character class table used by 50A3B0
// ---------------------------------------------------------------------------

pub const R635LM_ISTABLE: [u8; 256] = [
    0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x03, 0x03, 0x01,
    0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
    0x01, 0x0A, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C,
    0x0C, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C,
    0x0C, 0x0C, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48,
    0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x0C, 0x0C, 0x0C, 0x0C,
    0x0C, 0x0C, 0x98, 0x98, 0x98, 0x98, 0x98, 0x98, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88,
    0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x0C, 0x0C, 0x0C, 0x0C,
    0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

pub const R635LM_ISTABLE_FNV64: u64 = 0x5604_25DC_EE3E_6B50;

pub fn r635lm_50a3b0_class(c: u8) -> u8 {
    if c == 255 {
        return 0;
    }
    R635LM_ISTABLE[c as usize + 1]
}

pub fn r635lm_50a3b0_is_digit(c: u8) -> bool {
    r635lm_50a3b0_class(c) & 0x20 != 0
}

/// `&0xC0 != 0 && c != 'N'` -- the non-'N' letter/class test used for the shadow and
/// condition bytes of a 50A3B0 descriptor.
pub fn r635lm_50a3b0_is_letter(c: u8) -> bool {
    c != b'N' && r635lm_50a3b0_class(c) & 0xC0 != 0
}

pub fn r635lm_50a3b0_digit(c: u8, default: u32) -> u32 {
    if r635lm_50a3b0_is_digit(c) {
        (c - b'0') as u32
    } else {
        default
    }
}

// ---------------------------------------------------------------------------
// sub_50A3B0 -- per-racer lamp/glow billboard batch
// ---------------------------------------------------------------------------

/// Descriptor-list fields, relative to `*(racer + 0x2584)` (one 64-byte item).
pub const R635LM_HD_ITEM_STEP: usize = 64;
pub const R635LM_HD_OPCODE_OFF: usize = 2600;
pub const R635LM_HD_COLOR_OFF: usize = 2601;
pub const R635LM_HD_SHADOW_OFF: usize = 2602;
pub const R635LM_HD_COND_OFF: usize = 2603;
pub const R635LM_HD_KIND_OFF: usize = 2604;
pub const R635LM_HD_PERIOD_OFF: usize = 2605;
pub const R635LM_HD_PHASE_OFF: usize = 2606;
pub const R635LM_HD_COUNT_OFF: usize = 88;
pub const R635LM_HD_POS_OFF: usize = 92;
pub const R635LM_HD_POS_STEP: usize = 12;
/// Per-item hidden byte: `racer + 2676 + i`.
pub const R635LM_HD_HIDDEN_OFF: usize = 2676;

pub const R635LM_HD_OPCODES: [u8; 6] = *b"PRBTHS";

/// `descriptor+2601`: the colour code for the ARGB low 24 bits. Unlisted chars are
/// 0xFFFFFF (the decompiled default `v193 = 0xFFFFFF`).
pub const R635LM_HD_COLOR_CODES: [(u8, u32); 5] = [
    (b'B', 0x00_00FF),
    (b'R', 0xFF_0000),
    (b'O', 0xE4_A400),
    (b'W', 0xFF_FFFF),
    (b'Y', 0xFF_FF00),
];

pub fn r635lm_50a3b0_color(c: u8) -> u32 {
    let mut i = 0;
    while i < R635LM_HD_COLOR_CODES.len() {
        if R635LM_HD_COLOR_CODES[i].0 == c {
            return R635LM_HD_COLOR_CODES[i].1;
        }
        i += 1;
    }
    0x00FF_FFFF
}

/// Gates read by the `switch (item+2600)` cases P/R/B/T. H and S are resolved by
/// `r635lm_50a3b0_h_mode` / `r635lm_50a3b0_is_special` and never by this table.
pub const R635LM_HD_GATES: [(u8, u8); 4] = [(b'P', 1), (b'R', 2), (b'B', 3), (b'T', 4)];

pub fn r635lm_50a3b0_gate(op: u8, ctx1524: bool, ctx1105: bool, ctx1107: bool) -> bool {
    match op {
        b'P' => ctx1524,
        b'R' => !ctx1107,
        b'B' => ctx1105,
        b'T' => ctx1524 || ctx1105,
        _ => false,
    }
}

/// Time fade: `clamp(1 - t * 0.0013071895424836603 * 0.3, 0.7, 1.0)`.
pub fn r635lm_50a3b0_fade(t: f64) -> f64 {
    let v = 1.0 - t * 0.001307_189_542_483_660_3 * 0.3;
    if v < 0.7 {
        0.7
    } else if v > 1.0 {
        1.0
    } else {
        v
    }
}

/// Pulse ramp entered only when the time argument is above 30.0: `(t-30)/30`,
/// clamped to [0,1], then halved when the classic flag `ctx+1524` is 1.
pub fn r635lm_50a3b0_pulse(t: f64, classic: bool) -> f64 {
    let mut r = (t - 30.0) / 30.0;
    if r < 0.0 {
        r = 0.0;
    } else if r > 1.0 {
        r = 1.0;
    }
    if classic {
        r * 0.5
    } else {
        r
    }
}

/// Alpha gain, `0x50A81B..0x50A847`: `x > 0.25 ? 1.0 : x*4.0` (the draw itself is
/// skipped for `x <= 0.0` at `0x50A80B..0x50A815`).
pub fn r635lm_50a3b0_gain(x: f64) -> f64 {
    if x > 0.25 {
        1.0
    } else {
        x * 4.0
    }
}

/// Per-opcode size multiplier (before `fade * 0.2*t`, where `t` is
/// `digit(item+2604, 5)`). P/B/T/H share 0.8; R instead uses
/// `max(x, 0.25) * 0.3` (see `r635lm_50a3b0_size_r`).
pub const R635LM_HD_SIZE_K: [(u8, f64); 4] = [(b'P', 0.8), (b'R', 0.3), (b'B', 0.8), (b'T', 0.8)];

pub fn r635lm_50a3b0_size(x: f64, k: f64, fade: f64, t: f64) -> f64 {
    x * k * fade * (t * 0.2)
}

/// R-case size, `0x50AAE8..0x50AB08`: `max(x, 0.25) * 0.3 * fade * (t * 0.2)`.
pub fn r635lm_50a3b0_size_r(x: f64, fade: f64, t: f64) -> f64 {
    x.max(0.25) * 0.3 * fade * (t * 0.2)
}

/// Per-opcode alpha multiplier: P 128 (`0x59E297`), R 255 (`0x59E29F`), B 198
/// (`0x59E2A3`), H 198 (`0x59E2A3`). T is not static; see `r635lm_50a3b0_alpha_t`.
pub const R635LM_HD_ALPHA_K: [(u8, f64); 4] =
    [(b'P', 128.0), (b'R', 255.0), (b'B', 198.0), (b'H', 198.0)];

/// T-case alpha multiplier, `0x50B075..0x50B094`: 198.0 when `byte[ctx+0x451] != 0`,
/// else 128.0.
pub fn r635lm_50a3b0_alpha_t(ctx451: u8) -> f64 {
    if ctx451 != 0 {
        198.0
    } else {
        128.0
    }
}

/// x87 `fistp` with the default control word rounds half to even.
pub fn r635lm_50a3b0_alpha(gain: f64, k: f64, fade: f64) -> u8 {
    let v = (gain * k * fade).round_ties_even();
    if v <= 0.0 {
        0
    } else if v >= 255.0 {
        255
    } else {
        v as u8
    }
}

/// Shadow ARGB: `((166 * (c & 0x00FF00FF)) >> 8) & 0x00FF00FF` OR the same on the
/// shifted `0xFF00FF00` half. Used when `ctx2312 < 100.0` and the shadow char passes
/// the letter test.
pub fn r635lm_50a3b0_shadow_argb(c: u32) -> u32 {
    let lo = ((166u32.wrapping_mul(c & 0x00FF_00FF)) >> 8) & 0x00FF_00FF;
    let hi = (166u32.wrapping_mul((c & 0xFF00_FF00) >> 8)) & 0xFF00_FF00;
    lo | hi
}

/// Descriptor position (base+92+12*i) transformed by the 3x3 argument matrix and the
/// translation argument. The retail body multiplies in column-vector order
/// (`0x50A6CE..0x50A71F`: `x = p.x*m[0]+p.y*m[3]+p.z*m[6]+t[0]`, etc.), which is
/// `m * p + t`.
pub fn r635lm_50a3b0_project(p: [f32; 3], m: [f32; 9], t: [f32; 3]) -> [f32; 3] {
    [
        p[0] * m[0] + p[1] * m[3] + p[2] * m[6] + t[0],
        p[0] * m[1] + p[1] * m[4] + p[2] * m[7] + t[1],
        p[0] * m[2] + p[1] * m[5] + p[2] * m[8] + t[2],
    ]
}

/// Special-condition gate shared by the H and S descriptor cases:
/// `(ctx504 & 0x20) != 0 && ctx1772 != 0 && is_letter(cond)`.
pub fn r635lm_50a3b0_is_special(flags504: u32, ctx1772: u32, cond: u8) -> bool {
    flags504 & 0x20 != 0 && ctx1772 != 0 && r635lm_50a3b0_is_letter(cond)
}

/// H/S blink phase: `(3*digit(phase_byte,0) + tick) % (1 << digit(period_byte,5))`.
pub fn r635lm_50a3b0_phase(tick: u32, phase_byte: u8, period_byte: u8) -> (u32, u32) {
    let period = 1u32 << r635lm_50a3b0_digit(period_byte, 5);
    let phase = r635lm_50a3b0_digit(phase_byte, 0)
        .wrapping_mul(3)
        .wrapping_add(tick)
        % period;
    (phase, period)
}

/// At or below half a period the H case selects 'O', above half 'E'.
pub fn r635lm_50a3b0_letter(phase: u32, period: u32) -> u8 {
    if (phase as f64) / (period as f64) <= 0.5 {
        b'O'
    } else {
        b'E'
    }
}

/// H mode: 2 when the special condition matched the blink letter, otherwise 1 when
/// `ctx1524` was set and the special condition did not run, else 0.
pub fn r635lm_50a3b0_h_mode(
    ctx1524: bool,
    special: bool,
    cond_letter: u8,
    phase: u32,
    period: u32,
) -> u8 {
    if special {
        if cond_letter == r635lm_50a3b0_letter(phase, period) {
            2
        } else {
            0
        }
    } else if ctx1524 {
        1
    } else {
        0
    }
}

/// H draws at 1.5 scale when mode==2 (`0x3FF8000000000000`), else 1.0.
pub fn r635lm_50a3b0_h_scale(mode: u8) -> f64 {
    if mode == 2 {
        1.5
    } else {
        1.0
    }
}

/// S-case triangle wave: `r = phase/period*2`, folded back with `2-r` above 1.
pub fn r635lm_50a3b0_triangle(phase: u32, period: u32) -> f64 {
    let r = (phase as f64) / (period as f64) * 2.0;
    if r < 1.0 {
        r
    } else {
        2.0 - r
    }
}

/// S-case `(size_multiplier, alpha_multiplier)` for the 'O' condition branch and its
/// complement, `0x50B89A..0x50B93F`: the size term floors at 0.25 and scales by 1.5,
/// alpha is `r*255` ('O') or `(1-r)*255`; fade multiplies later.
pub fn r635lm_50a3b0_s_factors(r: f64, orange: bool) -> (f64, f64) {
    if orange {
        (r.max(0.25) * 1.5, r * 255.0)
    } else {
        ((1.0 - r).max(0.25) * 1.5, (1.0 - r) * 255.0)
    }
}

/// Tick accumulator: `(prev + max(0, tick-last)*step) & 0x7FF`; the sample counter
/// conversion is `acc * 0.00048828125` (1/2048) and the pulse alpha is
/// `clamp(round(pulse*228), 0,255)`.
pub fn r635lm_50a3b0_accum(prev: u32, last: u32, tick: u32, step: u32) -> u32 {
    let delta = tick.wrapping_sub(last) as i32;
    let d = if delta >= 0 { delta as u32 } else { 0 };
    prev.wrapping_add(d.wrapping_mul(step)) & 0x7FF
}

pub fn r635lm_50a3b0_pulse_alpha(pulse: f64) -> u8 {
    let v = (pulse * 228.0).round_ties_even();
    if v <= 0.0 {
        0
    } else if v >= 255.0 {
        255
    } else {
        v as u8
    }
}

/// Tail return bias: `(float)*(ctx+0x908) - flt_86FA94`.
pub fn r635lm_50a3b0_return_bias(ctx908: f32, flt86fa94: f32) -> f32 {
    ctx908 - flt86fa94
}

// pairfinal racer0 (0x661D98) snapshot, read with kit. The descriptor list lives at
// 0x5BAEB60 (racer+2584); its count is 15 and the hidden bytes racer+2676.. are all 0.
pub const R635LM_PF_RACER: u32 = 0x0066_1D98;
pub const R635LM_PF_LIST: u32 = 0x05BA_EB60;
pub const R635LM_PF_COUNT: u32 = 15;
pub const R635LM_PF_FLAGS504: u32 = 5;
pub const R635LM_PF_1524: u8 = 0;
pub const R635LM_PF_1105: u8 = 0;
pub const R635LM_PF_1107: u8 = 2;
pub const R635LM_PF_1772: u32 = 0;
pub const R635LM_PF_2568: u32 = 0;
pub const R635LM_PF_ROAD_NODE: u32 = 1065;

/// Descriptor bytes 2600..2606 of the 15 pairfinal items @0x5BAEB60.
pub const R635LM_PF_MARKERS: [[u8; 7]; 15] = [
    [b'H', b'W', b'Y', b'N', 0, 0, 0],
    [b'H', b'W', b'Y', b'N', 0, 0, 0],
    [b'T', b'R', b'Y', b'N', b'5', 0, 0],
    [b'T', b'R', b'Y', b'N', b'5', 0, 0],
    [b'T', b'R', b'Y', b'N', b'5', 0, 0],
    [b'T', b'R', b'Y', b'N', b'5', 0, 0],
    [b'P', b'O', b'Y', b'N', b'3', 0, 0],
    [b'P', b'O', b'Y', b'N', b'3', 0, 0],
    [b'H', b'W', b'Y', b'N', b'3', b'5', b'0'],
    [b'H', b'W', b'Y', b'N', b'3', b'5', b'0'],
    [b'R', b'W', b'Y', b'N', b'3', 0, 0],
    [b'R', b'W', b'Y', b'N', b'3', 0, 0],
    [b':', b'L', b'I', b'C', b'E', b'N', b'S'],
    [b':', b'L', b'I', b'C', b'L', b'O', b'W'],
    [b':', b'L', b'I', b'C', b'M', b'E', b'D'],
];

/// Position bits (x,y,z) of the 15 pairfinal descriptors at list+92+12*i.
pub const R635LM_PF_POS_BITS: [[u32; 3]; 15] = [
    [0x3EF3_E9FC, 0x3D14_3B10, 0x3FFF_E6E1],
    [0xBEF0_0284, 0x3D14_3B10, 0x3FFF_E6E1],
    [0x3F30_82A2, 0x3E87_27A8, 0xC006_20E4],
    [0xBF34_80B4, 0x3E87_27A8, 0xC005_83BD],
    [0xBF0A_1019, 0x3E87_27A8, 0xC006_BE0D],
    [0x3F12_CD68, 0x3E87_27A8, 0xC006_BE0D],
    [0x3F24_C44F, 0xBDF0_32B8, 0x4004_EA0F],
    [0xBF27_0112, 0xBDF0_32B8, 0x4004_EA0F],
    [0xBF11_6A0E, 0xBE8F_8A00, 0x4005_79DA],
    [0x3F0A_EED6, 0xBE8F_8A00, 0x4006_1701],
    [0xBEFA_EF18, 0xBDD7_7840, 0xC00D_B43C],
    [0x3EFC_E494, 0xBDD7_7840, 0xC00D_B43C],
    [0x3B80_D48B, 0x3D0E_8020, 0xC009_395B],
    [0x3B80_D48B, 0x3D0E_8020, 0xC00E_5813],
    [0x3B80_D48B, 0x3D0E_8020, 0xC00C_6C8E],
];

// ---------------------------------------------------------------------------
// sub_4DC790 -- radar/track plot
// ---------------------------------------------------------------------------

/// Player-0 radar rectangle at 0x81154C: [ymin, xmin, ymax, xmax].
pub const R635LM_RADAR_RECT: [f64; 4] = [76.5, 4.5, 526.5, 391.5];
pub const R635LM_RADAR_SCALE: f64 = 193.5;
pub const R635LM_RADAR_CX: f64 = 198.0;
pub const R635LM_RADAR_CY: f64 = 301.5;
pub const R635LM_RADAR_POINTS: usize = 137;
pub const R635LM_RADAR_RACERS: usize = 8;
pub const R635LM_RADAR_NODES: usize = 1087;
/// `dword_64F1A4` table stride; the 24-node heading reads +24 (x) and +32 (y).
pub const R635LM_NODE_STRIDE: usize = 84;

/// Per-racer transform fields in the 32'-byte point buffer at 0x811570.
pub const R635LM_POINT_STRIDE: usize = 32;
pub const R635LM_POINT_ID_OFF: usize = 16;
pub const R635LM_POINT_COUNT_ADDR: u32 = 0x0081_156C;
pub const R635LM_POINT_BUF_ADDR: u32 = 0x0081_1570;

/// `0x5A9E78 = 0.159154958` (1/2pi); `0x599C7F = 6.2831855` (2pi);
/// `0x599C77 = 0.5`; `0x599C7B = -1.0`; `0x599C83 = 10.0`; `0x599C93 = 1/65536`.
pub const R635LM_TURN_FACTOR: f64 = 0.159_154_958;
pub const R635LM_TAU: f64 = 6.283_185_482_025_146_5;

pub fn r635lm_4dc790_clip_flags(x: f64, y: f64) -> u8 {
    let mut f = 0u8;
    if x < 4.5 {
        f |= 1;
    } else if x >= 391.5 {
        f |= 2;
    }
    if y < 76.5 {
        f |= 8;
    } else if y >= 526.5 {
        f |= 4;
    }
    f
}

pub fn r635lm_4dc790_in_rect(x: f64, y: f64) -> bool {
    x >= 4.5 && x <= 391.5 && y >= 76.5 && y <= 526.5
}

/// Loose segment/rectangle overlap predicate used before the per-endpoint clip.
pub fn r635lm_4dc790_overlap(x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
    (x1 >= 4.5 || x2 >= 4.5)
        && (x1 <= 391.5 || x2 <= 391.5)
        && (y1 >= 76.5 || y2 >= 76.5)
        && (y1 <= 526.5 || y2 <= 526.5)
}

/// Radar rotation by the heading pair (sin@81A570, cos@81A574), then
/// `x' = flip*scale*rx + cx`, `y' = cy - scale*ry` where flip is -1 when 7C4CF4 != 0.
pub fn r635lm_4dc790_project(
    x: f64,
    y: f64,
    cx: f64,
    cy: f64,
    scale: f64,
    cos: f64,
    sin: f64,
    flip: bool,
) -> (f64, f64) {
    let rx = x * cos - y * sin;
    let ry = y * cos + x * sin;
    let s = if flip { -1.0 } else { 1.0 };
    (s * scale * rx + cx, cy - scale * ry)
}

/// `sub_547250(x,y) = atan2(x,y) * 0.159154958` (turns). At `0x547250` the first
/// argument is loaded into ST1 and the second into ST0 before FPATAN, so the first
/// is the y/sin accumulator and the second the x/cos accumulator. Adding 0.5 wraps
/// at 1.0.
pub fn r635lm_4dc790_turn(sum_x: f64, sum_y: f64, near: bool, cf0: bool) -> f64 {
    let mut t = sum_x.atan2(sum_y) * R635LM_TURN_FACTOR;
    if near {
        t += 0.5;
        if t >= 1.0 {
            t -= 1.0;
        }
    }
    if cf0 {
        t += 0.5;
        if t >= 1.0 {
            t -= 1.0;
        }
    }
    t
}

/// Half-turn addition helper (both `ctx2568 >= 148` and `7C4CF0 != 0` paths).
pub fn r635lm_4dc790_add_half(t: f64) -> f64 {
    let v = t + 0.5;
    if v >= 1.0 {
        v - 1.0
    } else {
        v
    }
}

/// `dword_81A5D0[player] == 0` was true in 7/7 dumps: the clipped-endpoint path.
pub fn r635lm_4dc790_clipped(clip_mode: u32) -> bool {
    clip_mode == 0
}

/// Marker half extents: self 84/84, other racers 60/60, checkpoint 84/84.
pub const R635LM_RADAR_SIZES: [[f64; 2]; 3] = [[84.0, 84.0], [60.0, 60.0], [84.0, 84.0]];

pub fn r635lm_4dc790_box(cx: f64, cy: f64, w: f64, h: f64) -> [f64; 4] {
    [cx - w * 0.5, cy - h * 0.5, cx + w * 0.5, cy + h * 0.5]
}

pub fn r635lm_4dc790_hit(x: f64, y: f64, box4: [f64; 4]) -> bool {
    x >= box4[0] && x <= box4[2] && y >= box4[1] && y <= box4[3]
}

/// Cursor-pick admission: (be4<2 || outside the 0.3125..0.6875 x 0.91..0.9975
/// exclusion box) && (be4 != 2 || 8290AC == 0). The `gate8290ac` argument is that
/// `dword_8290AC == 0` predicate.
pub fn r635lm_4dc790_pick_allowed(
    be4: i32,
    x: f64,
    y: f64,
    sw: f64,
    sh: f64,
    gate8290ac: bool,
) -> bool {
    let inside = x >= 0.3125 * sw && x <= 0.6875 * sw && y >= 0.91 * sh && y <= 0.9975 * sh;
    (be4 < 2 || !inside) && (be4 != 2 || gate8290ac)
}

/// `if (cur + width >= screen_w) cur = screen_w - 8 - width`.
pub fn r635lm_4dc790_cursor_clamp(cur: f64, width: f64, sw: f64) -> f64 {
    if cur + width >= sw {
        sw - 8.0 - width
    } else {
        cur
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r635lm_obs(label)
    }

    fn f32obs(label: &str) -> f32 {
        f32::from_bits(obs(label)[0])
    }

    fn d64(lo: &str, hi: &str) -> f64 {
        f64::from_bits(((obs(hi)[0] as u64) << 32) | obs(lo)[0] as u64)
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn r635lm_function_table() {
        assert_eq!(R635LM_FUNCS.len(), 2);
        let total: usize = R635LM_FUNCS.iter().map(|f| f.size as usize).sum();
        assert_eq!(total, 11840);
        assert_eq!(R635LM_DUMPS.len(), 7);
        assert_eq!(R635LM_OBS.len(), 124);
        for f in R635LM_FUNCS {
            assert_eq!(f.sha256.len(), 64);
            assert_ne!(f.fnv64, 0);
            assert!(!f.semantic.is_empty());
            assert!(!f.test.is_empty());
        }
        for o in R635LM_OBS {
            assert_eq!(o.vals.len(), 7);
            assert!(o.label.contains('.'));
        }
        // 7/7 dump first code dwords of both bodies.
        assert_eq!(obs("50A3B0.code"), [0x8955_5756; 7]);
        assert_eq!(obs("4DC790.code"), [0x5756_5153; 7]);
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for b in R635LM_ISTABLE {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        assert_eq!(h, R635LM_ISTABLE_FNV64);
    }

    #[test]
    fn r635lm_50a3b0_markers() {
        // ---- dump constants -------------------------------------------------
        assert_eq!(obs("50A3B0.tick"), [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(f32obs("50A3B0.f0.7").to_bits(), 0x3F33_3333);
        assert_eq!(f32obs("50A3B0.fneg30"), -30.0);
        assert_eq!(f32obs("50A3B0.fthird").to_bits(), 0x3D08_8889);
        assert_eq!(f32obs("50A3B0.f228"), 228.0);
        assert_eq!(f32obs("50A3B0.f0.2").to_bits(), 0x3E4C_CCCD);
        assert_eq!(f32obs("50A3B0.f128"), 128.0);
        assert_eq!(f32obs("50A3B0.f0.25"), 0.25);
        assert_eq!(f32obs("50A3B0.f255"), 255.0);
        assert_eq!(f32obs("50A3B0.f198"), 198.0);
        assert_eq!(f32obs("50A3B0.f2"), 2.0);
        assert!(close(
            d64("50A3B0.d23f.lo", "50A3B0.d23f.hi"),
            0.0013071895424836603
        ));
        assert!(close(d64("50A3B0.d247.lo", "50A3B0.d247.hi"), 0.3));
        assert!(close(d64("50A3B0.d257.lo", "50A3B0.d257.hi"), 30.0));
        assert!(close(d64("50A3B0.d267.lo", "50A3B0.d267.hi"), 0.5));
        assert!(close(
            d64("50A3B0.d26f.lo", "50A3B0.d26f.hi"),
            0.00048828125
        ));
        assert!(close(d64("50A3B0.d27f.lo", "50A3B0.d27f.hi"), 0.25));
        assert!(close(d64("50A3B0.d287.lo", "50A3B0.d287.hi"), 4.0));
        assert!(close(d64("50A3B0.d28f.lo", "50A3B0.d28f.hi"), 0.8));
        assert!(close(d64("50A3B0.d2af.lo", "50A3B0.d2af.hi"), 2.0));
        assert!(close(d64("50A3B0.d2b7.lo", "50A3B0.d2b7.hi"), 1.5));
        assert!(close(d64("50A3B0.d2bf.lo", "50A3B0.d2bf.hi"), 255.0));

        // ---- IsTable classes ------------------------------------------------
        assert_eq!(obs("50A3B0.cls_digit")[0] & 0xFF, 0x38);
        assert_eq!(obs("50A3B0.cls_N")[0] & 0xFF, 0x48);
        assert_eq!(obs("50A3B0.cls_R")[0] & 0xFF, 0x48);
        assert_eq!(obs("50A3B0.cls_B")[0] & 0xFF, 0x58);
        for c in b"0123456789" {
            assert!(r635lm_50a3b0_is_digit(*c), "digit {c}");
            assert_eq!(r635lm_50a3b0_digit(*c, 5), (c - b'0') as u32);
        }
        for c in b"RBTHPSOYW" {
            assert!(!r635lm_50a3b0_is_digit(*c));
            assert!(r635lm_50a3b0_is_letter(*c));
            assert_eq!(r635lm_50a3b0_digit(*c, 5), 5);
        }
        assert!(!r635lm_50a3b0_is_letter(b'N'));
        assert!(!r635lm_50a3b0_is_letter(0));
        assert!(!r635lm_50a3b0_is_digit(b'A'));

        // ---- colours --------------------------------------------------------
        assert_eq!(r635lm_50a3b0_color(b'B'), 0x0000FF);
        assert_eq!(r635lm_50a3b0_color(b'R'), 0xFF0000);
        assert_eq!(r635lm_50a3b0_color(b'O'), 0xE4A400);
        assert_eq!(r635lm_50a3b0_color(b'W'), 0xFFFFFF);
        assert_eq!(r635lm_50a3b0_color(b'Y'), 0xFFFF00);
        assert_eq!(r635lm_50a3b0_color(b'Z'), 0xFFFFFF);

        // ---- fade / pulse / gain / size / alpha / accum ---------------------
        assert_eq!(r635lm_50a3b0_fade(0.0), 1.0);
        assert!((r635lm_50a3b0_fade(100.0) - (1.0 - 100.0 / 765.0 * 0.3)).abs() < 1e-15);
        assert_eq!(r635lm_50a3b0_fade(765.0), 0.7);
        assert_eq!(r635lm_50a3b0_fade(5000.0), 0.7);
        assert_eq!(r635lm_50a3b0_pulse(30.0, false), 0.0);
        assert!((r635lm_50a3b0_pulse(45.0, false) - 0.5).abs() < 1e-15);
        assert!((r635lm_50a3b0_pulse(45.0, true) - 0.25).abs() < 1e-15);
        assert_eq!(r635lm_50a3b0_pulse(90.0, false), 1.0);
        // 0x50A81B..0x50A847: x > 0.25 -> 1.0, else x*4.0 (draw skipped at x<=0).
        assert_eq!(r635lm_50a3b0_gain(0.0), 0.0);
        assert_eq!(r635lm_50a3b0_gain(0.1), 0.4);
        assert_eq!(r635lm_50a3b0_gain(0.25), 1.0);
        assert_eq!(r635lm_50a3b0_gain(0.5), 1.0);
        assert_eq!(r635lm_50a3b0_gain(1.0), 1.0);
        assert_eq!(r635lm_50a3b0_size(0.5, 0.8, 1.0, 100.0), 8.0);
        // R uses max(x, 0.25)*0.3 (0x50AAE8..0x50AB08), not x*0.075.
        assert!(close(r635lm_50a3b0_size_r(0.5, 1.0, 100.0), 3.0));
        assert!(close(r635lm_50a3b0_size_r(0.1, 1.0, 100.0), 1.5));
        assert_eq!(r635lm_50a3b0_alpha(2.0, 128.0, 1.0), 255);
        assert_eq!(r635lm_50a3b0_alpha(1.0, 128.0, 1.0), 128);
        // x87 fistp rounds half to even: 178.5 -> 178 (retail fade is f32 0.7f).
        assert_eq!(r635lm_50a3b0_alpha(1.0, 255.0, 0.7), 178);
        assert_eq!(r635lm_50a3b0_alpha(0.0, 255.0, 1.0), 0);
        assert_eq!(r635lm_50a3b0_shadow_argb(0xFFFF_FFFF), 0xA5A5_A5A5);
        assert_eq!(r635lm_50a3b0_shadow_argb(0xFF80_4020), 0xA553_2914);
        assert_eq!(r635lm_50a3b0_shadow_argb(0xFF00_0000), 0xA500_0000);
        assert_eq!(r635lm_50a3b0_accum(0, 100, 120, 3), 60);
        assert_eq!(r635lm_50a3b0_accum(2040, 100, 130, 3), 82);
        assert_eq!(r635lm_50a3b0_accum(7, 100, 90, 3), 7);
        assert_eq!(r635lm_50a3b0_pulse_alpha(1.0), 228);
        assert_eq!(r635lm_50a3b0_pulse_alpha(0.0), 0);
        assert_eq!(r635lm_50a3b0_return_bias(133.0, 0.0), 133.0);
        assert_eq!(r635lm_50a3b0_return_bias(133.0, 1.5), 131.5);

        // ---- descriptor projection, H/S phase logic -------------------------
        let id = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            r635lm_50a3b0_project([1.0, 2.0, 3.0], id, [10.0, 20.0, 30.0]),
            [11.0, 22.0, 33.0]
        );
        let m = [2.0f32, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        // 0x50A6CE..0x50A71F: 1*2 + 2*5 + 3*8 + 1 = 37; 1*3 + 2*6 + 3*9 + 1 = 43;
        // 1*4 + 2*7 + 3*10 + 1 = 49.
        assert_eq!(
            r635lm_50a3b0_project([1.0, 2.0, 3.0], m, [1.0, 1.0, 1.0]),
            [37.0, 43.0, 49.0]
        );
        // (3*digit(phase@2606) + tick) % (1 << digit(period@2605)) (0x50B3xx).
        assert_eq!(r635lm_50a3b0_phase(7, b'5', b'5'), (22, 32));
        assert_eq!(r635lm_50a3b0_phase(7, b'9', b'0'), (0, 1));
        // pairfinal item 8: period '5', phase '0', dump tick 559 -> 559 % 32.
        let h8 = R635LM_PF_MARKERS[8];
        assert_eq!(
            r635lm_50a3b0_phase(obs("50A3B0.tick")[0], h8[6], h8[5]),
            (15, 32)
        );
        assert_eq!(r635lm_50a3b0_letter(16, 32), b'O');
        assert_eq!(r635lm_50a3b0_letter(17, 32), b'E');
        assert_eq!(r635lm_50a3b0_h_mode(false, false, b'N', 0, 32), 0);
        assert_eq!(r635lm_50a3b0_h_mode(true, false, b'N', 0, 32), 1);
        assert_eq!(r635lm_50a3b0_h_mode(false, true, b'O', 16, 32), 2);
        assert_eq!(r635lm_50a3b0_h_mode(true, true, b'E', 16, 32), 0);
        assert_eq!(r635lm_50a3b0_h_scale(2), 1.5);
        assert_eq!(r635lm_50a3b0_h_scale(1), 1.0);
        assert_eq!(r635lm_50a3b0_triangle(8, 32), 0.5);
        assert!((r635lm_50a3b0_triangle(12, 32) - 0.75).abs() < 1e-15);
        assert_eq!(r635lm_50a3b0_triangle(24, 32), 0.5);
        let (s, a) = r635lm_50a3b0_s_factors(0.25, true);
        assert!((s - 0.375).abs() < 1e-15 && (a - 63.75).abs() < 1e-15);
        let (s, a) = r635lm_50a3b0_s_factors(0.25, false);
        assert!((s - 1.125).abs() < 1e-15 && (a - 191.25).abs() < 1e-15);
        // 0.25 floor on the size term (0x50B89A..0x50B93F).
        let (s, a) = r635lm_50a3b0_s_factors(0.1, true);
        assert!((s - 0.375).abs() < 1e-15 && (a - 25.5).abs() < 1e-15);
        assert!(!r635lm_50a3b0_is_special(5, 0, b'Y'));
        assert!(r635lm_50a3b0_is_special(0x25, 1, b'Y'));
        assert!(!r635lm_50a3b0_is_special(0x25, 1, b'N'));

        // ---- pairfinal item list (15 descriptors @0x5BAEB60, racer0) --------
        assert_eq!(obs("50A3B0.classic"), [0; 7]);
        assert_eq!(obs("50A3B0.flip"), [0; 7]);
        assert_eq!(obs("50A3B0.aim_extra"), [0; 7]);
        assert_eq!(obs("50A3B0.drawgate"), [0; 7]);
        assert_eq!(R635LM_PF_RACER, 0x0066_1D98);
        assert_eq!(R635LM_PF_LIST, 0x05BA_EB60);
        assert_eq!(R635LM_PF_COUNT as usize, R635LM_PF_MARKERS.len());
        assert_eq!(R635LM_PF_MARKERS[0], [b'H', b'W', b'Y', b'N', 0, 0, 0]);
        assert_eq!(R635LM_PF_MARKERS[2], [b'T', b'R', b'Y', b'N', b'5', 0, 0]);
        assert_eq!(
            R635LM_PF_MARKERS[8],
            [b'H', b'W', b'Y', b'N', b'3', b'5', b'0']
        );
        assert_eq!(
            R635LM_PF_MARKERS[12],
            [b':', b'L', b'I', b'C', b'E', b'N', b'S']
        );
        // pairfinal descriptor positions @0x5BAEB60+92: exact f32 bit values.
        assert_eq!(f32::from_bits(R635LM_PF_POS_BITS[0][0]), 0.476_394_53);
        assert_eq!(f32::from_bits(R635LM_PF_POS_BITS[0][1]), 0.036_189_139);
        assert_eq!(f32::from_bits(R635LM_PF_POS_BITS[0][2]), 1.999_233_4);
        assert_eq!(f32::from_bits(R635LM_PF_POS_BITS[10][0]), -0.490_105_4);
        // hidden bytes racer0+2676.. are all zero, including the 15 items.
        assert_eq!(R635LM_HD_HIDDEN_OFF, 2676);
        assert_eq!(R635LM_HD_ITEM_STEP, 64);
        // Last descriptor (i=14) x/y/z at 92+14*12 .. +12 -> ends at 272.
        assert_eq!(
            R635LM_HD_POS_OFF + 14 * R635LM_HD_POS_STEP + 12,
            92 + 168 + 12
        );
        // selected opcodes in pairfinal: P gate false, R gate false (1107=2), B and T
        // gate false (1105=0); H/S need flags504&0x20 which is unset (504=5).
        let drawn_pf: Vec<usize> = (0..15)
            .filter(|&i| {
                let m = R635LM_PF_MARKERS[i];
                let special = r635lm_50a3b0_is_special(5, 0, m[3]);
                match m[0] {
                    b'H' => r635lm_50a3b0_h_mode(false, special, m[3], 0, 32) != 0,
                    b'S' => special,
                    op => r635lm_50a3b0_gate(op, false, false, true),
                }
            })
            .collect();
        assert!(drawn_pf.is_empty());
        // gstatecheck has byte 1105 = 255: only the four T items become eligible.
        let drawn_gs: Vec<usize> = (0..15)
            .filter(|&i| {
                let m = R635LM_PF_MARKERS[i];
                let special = r635lm_50a3b0_is_special(5, 0, m[3]);
                match m[0] {
                    b'H' => r635lm_50a3b0_h_mode(false, special, m[3], 0, 32) != 0,
                    b'S' => special,
                    op => r635lm_50a3b0_gate(op, false, true, true),
                }
            })
            .collect();
        assert_eq!(drawn_gs, vec![2, 3, 4, 5]);
        // byte 1107==0 exposes the two R items; ctx1524 exposes P and H.
        let drawn_r: Vec<usize> = (0..15)
            .filter(|&i| r635lm_50a3b0_gate(R635LM_PF_MARKERS[i][0], false, false, false))
            .collect();
        assert_eq!(drawn_r, vec![10, 11]);
        let drawn_p: Vec<usize> = (0..15)
            .filter(|&i| r635lm_50a3b0_gate(R635LM_PF_MARKERS[i][0], true, false, true))
            .collect();
        // ctx1524 opens P (6,7) and T (2,3,4,5; T gate is ctx1524 || ctx1105).
        assert_eq!(drawn_p, vec![2, 3, 4, 5, 6, 7]);
        assert_eq!(R635LM_HD_ALPHA_K[0], (b'P', 128.0));
        assert_eq!(R635LM_HD_SIZE_K[1], (b'R', 0.3));
        assert_eq!(r635lm_50a3b0_alpha_t(0), 128.0);
        assert_eq!(r635lm_50a3b0_alpha_t(1), 198.0);
    }

    #[test]
    fn r635lm_4dc790_radar() {
        // ---- dump constants -------------------------------------------------
        assert_eq!(obs("4DC790.points"), [137, 137, 137, 137, 137, 0, 137]);
        assert_eq!(obs("4DC790.nodes"), [1087, 1087, 1087, 1087, 1087, 0, 1087]);
        assert_eq!(obs("4DC790.racers"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("4DC790.police"), [0; 7]);
        assert_eq!(f32obs("4DC790.xlo"), 4.5);
        assert_eq!(f32obs("4DC790.xhi"), 391.5);
        assert_eq!(f32obs("4DC790.ylo"), 76.5);
        assert_eq!(f32obs("4DC790.yhi"), 526.5);
        assert_eq!(f32obs("4DC790.cx"), 198.0);
        assert_eq!(f32obs("4DC790.cy"), 301.5);
        assert_eq!(f32obs("4DC790.scale"), 193.5);
        assert_eq!(f32obs("4DC790.selfw"), 84.0);
        assert_eq!(f32obs("4DC790.selfh"), 84.0);
        assert_eq!(f32obs("4DC790.otherw"), 60.0);
        assert_eq!(f32obs("4DC790.otherh"), 60.0);
        assert_eq!(f32obs("4DC790.chkw"), 84.0);
        assert_eq!(f32obs("4DC790.chkh"), 84.0);
        assert_eq!(obs("4DC790.sw"), [3840, 3840, 3840, 3840, 3840, 640, 3840]);
        assert_eq!(obs("4DC790.drawgate"), [0; 7]);
        assert_eq!(obs("4DC790.hover"), [0; 7]);
        assert_eq!(obs("4DC790.bufcount"), [0; 7]);
        assert_eq!(obs("4DC790.clipmode"), [0; 7]);
        assert_eq!(
            obs("4DC790.rectptr"),
            [
                0x0081_154C,
                0x0081_154C,
                0x0081_154C,
                0x0081_154C,
                0x0081_154C,
                0,
                0x0081_154C
            ]
        );
        assert_eq!(f32obs("4DC790.f0.5").to_bits(), 0x3F00_0000);
        assert_eq!(f32obs("4DC790.fneg1").to_bits(), 0xBF80_0000);
        assert_eq!(f32obs("4DC790.ftau").to_bits(), 0x40C9_0FDB);
        assert_eq!(f32obs("4DC790.f10"), 10.0);
        assert_eq!(f32obs("4DC790.finv65536").to_bits(), 0x3780_0000);
        assert!(close(f32obs("4DC790.ftau") as f64, R635LM_TAU));
        assert!(close(d64("4DC790.d8b.lo", "4DC790.d8b.hi"), 0.5));
        assert!(close(d64("4DC790.d9b.lo", "4DC790.d9b.hi"), 0.3125));
        assert!(close(d64("4DC790.da3.lo", "4DC790.da3.hi"), 0.6875));
        assert!(close(d64("4DC790.dab.lo", "4DC790.dab.hi"), 0.91));
        assert!(close(d64("4DC790.db3.lo", "4DC790.db3.hi"), 0.9975));
        // rect words in dump order: [ymin, xmin, ymax, xmax].
        assert_eq!(R635LM_RADAR_RECT, [76.5, 4.5, 526.5, 391.5]);
        // 7-dump per-racer colour words (vary with race state in dialog/pause = 0).
        assert_eq!(
            obs("4DC790.col0"),
            [
                0xFFF1_FBFF,
                0xFFF1_FBFF,
                0xFFF1_FBFF,
                0xFFF1_FBFF,
                0xFFF1_FBFF,
                0,
                0xFFF1_FBFF
            ]
        );
        // col4 is per-race-state too (0x81A5A0): pairfinal/inputlive keep 0xFF181818,
        // gstatecheck/gstatecheck2/pause differ, dialog maps 0.
        assert_eq!(
            obs("4DC790.col4"),
            [
                0xFF18_1818,
                0xFFEF_FFFF,
                0xFFE9_F3FF,
                0xFF18_1818,
                0xFFFF_D100,
                0,
                0xFF00_76FF
            ]
        );

        // ---- polyline point bits and heading ---------------------------------
        assert!((f32obs("4DC790.px0") as f64 - 0.781506359577179).abs() < 1e-7);
        assert!((f32obs("4DC790.py0") as f64 - 0.11473439633846283).abs() < 1e-7);
        assert!((f32obs("4DC790.px1") as f64 - 0.8136006593704224).abs() < 1e-7);
        assert!((f32obs("4DC790.py1") as f64 - 0.09092214703559875).abs() < 1e-7);
        let cos = f32obs("4DC790.cos") as f64; // 81A574
        let sin = f32obs("4DC790.sin") as f64; // 81A570
        assert!((cos * cos + sin * sin - 1.0).abs() < 1e-6);
        // 12 forward + 12 backward nodes from racer+248=1065 at dword_64F1A4
        // (+24 x, +32 y, stride 84) gives (19.375, -13.265625); sub_547250 is
        // atan2(x,y)*0.159154958, so turn*2pi matches the dump sin/cos (81A570/74).
        let turn = r635lm_4dc790_turn(19.375, -13.265625, false, false);
        let rad = turn * R635LM_TAU;
        assert!((rad.cos() - cos).abs() < 5e-7);
        assert!((rad.sin() - sin).abs() < 5e-7);
        assert!((r635lm_4dc790_add_half(0.9) - 0.4).abs() < 1e-15);
        assert!((r635lm_4dc790_add_half(0.2) - 0.7).abs() < 1e-15);
        assert_eq!(R635LM_PF_ROAD_NODE, 1065);
        assert_eq!(obs("4DC790.flip"), [0; 7]);
        assert_eq!(obs("4DC790.classic"), [0; 7]);
        assert!(obs("4DC790.sw")[0] >= 640);
        // project the first map point with the dumped cos/sin/centre/scale.
        let (px, py) = r635lm_4dc790_project(
            f32obs("4DC790.px0") as f64,
            f32obs("4DC790.py0") as f64,
            198.0,
            301.5,
            193.5,
            cos,
            sin,
            false,
        );
        // With the retail cos=-0.56494647 (81A574), sin=0.82512760 (81A570):
        // rx = px*cos - py*sin -> 94.2492, ry = py*cos + px*sin -> 189.2654.
        assert!((px - 94.249_212_866_617_98).abs() < 1e-7);
        assert!((py - 189.265_418_765_786_2).abs() < 1e-7);
        let (qx, _) = r635lm_4dc790_project(1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, true);
        assert_eq!(qx, -1.0);
        let (_, qy) = r635lm_4dc790_project(0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, false);
        assert_eq!(qy, -1.0);

        // ---- rect flags / contains / overlap --------------------------------
        assert_eq!(r635lm_4dc790_clip_flags(4.5, 76.5), 0);
        assert_eq!(r635lm_4dc790_clip_flags(4.4, 76.5), 1);
        assert_eq!(r635lm_4dc790_clip_flags(391.5, 76.5), 2);
        assert_eq!(r635lm_4dc790_clip_flags(4.5, 76.4), 8);
        assert_eq!(r635lm_4dc790_clip_flags(4.5, 526.5), 4);
        assert!(r635lm_4dc790_in_rect(4.5, 76.5));
        assert!(r635lm_4dc790_in_rect(391.5, 526.5));
        assert!(!r635lm_4dc790_in_rect(4.4, 76.5));
        assert!(r635lm_4dc790_overlap(0.0, 100.0, 10.0, 120.0));
        assert!(!r635lm_4dc790_overlap(0.0, 100.0, 4.0, 120.0));
        assert!(!r635lm_4dc790_overlap(400.0, 100.0, 450.0, 120.0));
        assert_eq!(R635LM_RADAR_SIZES[0], [84.0, 84.0]);
        assert_eq!(R635LM_RADAR_SIZES[1], [60.0, 60.0]);
        let b = r635lm_4dc790_box(100.0, 200.0, 84.0, 60.0);
        assert_eq!(b, [58.0, 170.0, 142.0, 230.0]);
        assert!(r635lm_4dc790_hit(58.0, 170.0, b));
        assert!(!r635lm_4dc790_hit(57.9, 170.0, b));
        assert_eq!(R635LM_POINT_STRIDE, 32);
        assert_eq!(R635LM_POINT_ID_OFF, 16);

        // ---- cursor pick admission and clamp --------------------------------
        assert!(r635lm_4dc790_pick_allowed(
            0, 1000.0, 1000.0, 3840.0, 2160.0, false
        ));
        assert!(!r635lm_4dc790_pick_allowed(
            2, 1500.0, 2000.0, 3840.0, 2160.0, false
        ));
        // be4==2 inside the exclusion box stays rejected even when 8290AC==0.
        assert!(!r635lm_4dc790_pick_allowed(
            2, 1500.0, 2000.0, 3840.0, 2160.0, true
        ));
        // be4==2 outside the box needs dword_8290AC==0 (the nested 0x4DC790 gate).
        assert!(!r635lm_4dc790_pick_allowed(
            2, 100.0, 2000.0, 3840.0, 2160.0, false
        ));
        assert!(r635lm_4dc790_pick_allowed(
            2, 100.0, 2000.0, 3840.0, 2160.0, true
        ));
        assert!(r635lm_4dc790_pick_allowed(
            0, 1500.0, 2000.0, 3840.0, 2160.0, false
        ));
        assert!(!r635lm_4dc790_pick_allowed(
            3, 1500.0, 2000.0, 3840.0, 2160.0, false
        ));
        assert!(r635lm_4dc790_pick_allowed(
            3, 1000.0, 1000.0, 3840.0, 2160.0, false
        ));
        assert_eq!(r635lm_4dc790_cursor_clamp(3831.0, 10.0, 3840.0), 3822.0);
        assert_eq!(r635lm_4dc790_cursor_clamp(100.0, 10.0, 3840.0), 100.0);
    }
}
