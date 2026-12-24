//! Round 632 Batch KL -- dump-numeric alignment of 12 functions (676..695 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays body, the byte-pinned code in the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`), and the state extracts in
//! `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (8079 bytes total).  The
//! const tables below are either Hex-Rays immediates or dumped global values;
//! the observation tables hold the value seen in each of the seven dumps in
//! `R632KL_DUMPS` order.  Tests are table-driven over those constants.

#![allow(dead_code)]

pub const R632KL_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R632KlFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R632KL_TOTAL_BYTES: u32 = 8246;

pub const R632KL_FUNCS: [R632KlFn; 12] = [
    R632KlFn {
        name: "sub_402400",
        ea: 0x0040_2400,
        size: 676,
        sha256: "c7c48f2085f5035e970954217d57567766677dffb5e2bb27203a411fe23079de",
        fnv64: 0x5CDB_87BC_A9FF_C5E3,
        semantic: "event gate: dword181F400 kind 2 + obj504 flag 4 / obj1672==6 + distance < 16 -> true; else near (dist<20 && obj2084<=5CBC08) & word420==0 & f128>0.2: if flag40 clear -> 4017A0, f1748=now+192, set flag40; if now<=f1748: flag4 && byte1104<12 -> f1748-=2; else kind=2, v11[2]=now+320",
        test: "r632kl_402400_event_gate",
    },
    R632KlFn {
        name: "sub_4F8318",
        ea: 0x004F_8318,
        size: 678,
        sha256: "6f9330ca2b2b4df1cab19a7a137d53deae03d7cee5985fe69e533a92848abc8a",
        fnv64: 0x07B2_1944_8818_896C,
        semantic: "argument scan over the 5BD198 table (id, name pointer, description): each argv entry compared with stricmp, hit sets dword_825D40[id]=1; unmatched entry whose upper-cased form passes the sscanf %d branch sets dword_825D4C=1 and dword_8287A0=value; all matched -> 1, any miss -> usage MessageBox and 0",
        test: "r632kl_4f8318_argument_scan",
    },
    R632KlFn {
        name: "sub_411470",
        ea: 0x0041_1470,
        size: 680,
        sha256: "2a3a578f3138d65cff725964ea49531c1c573c43935bb54282f0d184c17549c8",
        fnv64: 0xC300_A606_CE9A_94CC,
        semantic: "close-racer damping: candidate 5CCE30 (504&0x20 clear, self checks, same z sign); v4=max(1,(int)((152a+152b)*0.21666667)); v4<=5CCE3C; z gap 2084; (152sum+2.5)*0.21666667 compared with chp; other504&2 -> 0.9*z; v9=table90[key]>=5 -> ramp; class=table8C[key]; ramp v12 32/24/20/12, v11=6*limit, v16=1-v11/(v12+gap), class 1 *=0.75, class 0 *=0.5, apply to f2052",
        test: "r632kl_411470_close_damping",
    },
    R632KlFn {
        name: "sub_4266B0",
        ea: 0x0042_66B0,
        size: 680,
        sha256: "b88d813cdc7d850dbb13481c0caa67424ab02617ff2c55612a76d186ac901d39",
        fnv64: 0x90FF_01E2_1135_C727,
        semantic: "backfire trigger: ids 25/26 with level 1..3 and word320!=0 -> 42E1F0(64); ids outside [120,145] [455,500] [570,615] [670,705] [810,920]: rng%8000>0x1F22 and 439AB0==0 -> pitch rng&0x7F, delay rng%70+28, 7C4BEC==1 && a3!=0 ? 49152 : (7C4BEC==1 ? 0x3FFF : rng%0xFFFF); inside bands -> same except delay thunk only when gate == 1",
        test: "r632kl_4266b0_backfire_trigger",
    },
    R632KlFn {
        name: "sub_43B0E0",
        ea: 0x0043_B0E0,
        size: 685,
        sha256: "8c858ed35a3dcce69c6dfbea972179a2bc78da446b49f205dec3e1cda9ad7e97",
        fnv64: 0x6CB3_8AD1_B9E2_C9B5,
        semantic: "entity draw loop: list A dword_86FA60[dword_86FA88] (byte+4!=0), list B unk_5CF3B0 stride 548, list C dword_64F1A8 stride 96 (f92!=0 && f48!=0 && 4392D0(sel, f52>>3)!=0; pos=f0..2 + f24..32 * f60; offset f56+3, f60*0.5+5, f64+3; 547600; radius+4 > dist), list D dword_661A88[dword_661A60]; draw when distance <= f39+4.0",
        test: "r632kl_43b0e0_entity_draw",
    },
    R632KlFn {
        name: "sub_4F1120",
        ea: 0x004F_1120,
        size: 689,
        sha256: "491986c8999f5e27647b913367f66951c4173529de67191376addfd67221cba7",
        fnv64: 0x30C0_A4A3_0DF4_920C,
        semantic: "instance transform: idx<v22[71], ptr v22[idx+328]!=0, key v22[idx+264]; v30=v22+2062; table/vertex byte offsets from v22[5,6,8,9,10,16]+stride v31; default 3x3 identity 5C3A3C, default zero 5C3A30; two chained 3x3+translation transforms; 54B9E0, 4F04A0, 823C9C==1 ? 4F0580 : 4F0830(5BD000), 4F0A70",
        test: "r632kl_4f1120_instance_transform",
    },
    R632KlFn {
        name: "sub_5699B0",
        ea: 0x0056_99B0,
        size: 691,
        sha256: "fac5ecdce56bd319a88d86d7708517166b91be18b10added8aac4da08c35b21a",
        fnv64: 0x5401_2243_AE0B_A3C1,
        semantic: "printf-style scanner: charloop through IsTable class-2 characters, '%' -> 569C64 reads specifier; specifier mapping d,i,o,p,x,X -> 56A450(1), u -> 56A450(0), s -> 569E90, S -> 569E90+state|=0x20, e,f,g,E,G -> 56A178, C -> 569DA8+state|=0x20, [ -> 56A08C, n -> 569FE8, '%' -> 5699A0 match path; state bit0 counts, bit1 aborts; result v5 or -1",
        test: "r632kl_5699b0_printf_dispatch",
    },
    R632KlFn {
        name: "sub_51D4F0",
        ea: 0x0051_D4F0,
        size: 692,
        sha256: "44500294b563a15704935cb659f60221a38c0d45165adc469bc6ce4430219629",
        fnv64: 0xEDD6_5F29_08A3_1BC6,
        semantic: "centered banner quad: if 7C4BE4>1 return; 51A080 gives w=v32,h=v33; 530080 + asc_59EC5A; text scale = w*0.8*0.0015625 passed to 52F950; 52FA80/52FBE0 give glyph height v28 and full text width v29; rect x0=w/2-3*v28/4, x1=w/2+3*v28/4, y0=h/2-v29, y1=h/2+v29; two 4DA810 calls with corners (x0,y0,x1,y0,x1,y1,x0,y1), color 0x7F000000",
        test: "r632kl_51d4f0_banner_quad",
    },
    R632KlFn {
        name: "sub_52BD50",
        ea: 0x0052_BD50,
        size: 693,
        sha256: "c1ece9aac04a0c9aa35ddd6501ae402f4049b72e019acacfe9a5f6e480ad1213",
        fnv64: 0x2059_E3D4_F0EE_CD47,
        semantic: "grid/race wave: 7C4CA0==2 -> parity ((now&0xFE)==(prev&0xFE)) resets and marks byte+1135=1, prev+448<now -> v15=1; count live racers 661A88 (flag1/state684/field544, state 1/3/4 rules, 504&0x20 split v9/v10, 7C4BEC==4 && 8264FC[f488] -> state684=1); v10==0&&v9==0 -> 1; 661BC8 scan; v10==0&&v11==0&&v9!=0 -> 1; on v15 set f700=f560 for state3, else state684=2 (if 7C4CA0==2) and f700=now-base-448",
        test: "r632kl_52bd50_grid_wave",
    },
    R632KlFn {
        name: "sub_552CD0",
        ea: 0x0055_2CD0,
        size: 693,
        sha256: "4228df57d5f8a82bcf99fe233aaae8c2458981d8d1bc44dd3e9f5b451a0512e0",
        fnv64: 0xA892_B3C4_A286_684E,
        semantic: "quad clipping against rect f208..f220: four vertices (x,y at 8k, u,v at 8k+6); clamp x0-x3/y0-y3 with linear u/v rescale on entry and exit edges (x0<xmin uses v1 u; y0<ymin uses v3 v; x1>xmax from v0; y1<ymin from v2; x2>xmax from v3; y2>ymax from v1; x3<xmin from v2; y3>ymax from v0); opposing side only clamps the coordinate",
        test: "r632kl_552cd0_quad_clip",
    },
    R632KlFn {
        name: "sub_408C40",
        ea: 0x0040_8C40,
        size: 694,
        sha256: "982726a344e82c76532c23c802217739e8b0b438dcf316a410f5e0e308f79799",
        fnv64: 0xB2F8_0F14_A736_AB7B,
        semantic: "eligibility + respawn bookkeeping: v9 = 7C4CA0==1 ? 4 : 2; 689DBC=5B2C48*5B2C44; 5B2C44=low16; gate (v9*((prod&0xFFFF00)>>8))>>16 == 0; then 4084B0 non-null; 7C4CF0 != (byte1449&2==0) ? +3 : -3 with wrap at dword_65A9D0; push a1 at v10[v10[2]+++3]; 407B10; 4085C0 -> maybe push; 408730; return 1",
        test: "r632kl_408c40_respawn_gate",
    },
    R632KlFn {
        name: "sub_410CD0",
        ea: 0x0041_0CD0,
        size: 695,
        sha256: "70e00aac8286f9e26eb63f5f0a31646f870d3e7654abbe57cb38d6831cb69838",
        fnv64: 0x5031_7AC3_ADB8_38DA,
        semantic: "overtake score: 7C4BF4==3, word_5CCB4E!=0 triples five 3-word tables; gate 7C4CA0==1 && f1688!=0 && now>f1696; list A 5CCB50[count 5CCB4C]: positive byte1732 -> bit1733&1 ? 30 : 10 else 1; list B 5CCB70[count 5CCB4E]: positive -> &4 100 / &8 16 / &1 20 / 10 else 1; +15 if 1449&2, +45 if 1672==3; &0x20 at 1448 doubles v8 else v7; 5CCB90<26 -> v7>>=2; class 5ABC90 row -> 30/35/45/50/55/default 40; compare v8-v7 or v7-v8 > threshold",
        test: "r632kl_410cd0_overtake_score",
    },
];

pub struct R632KlU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

// @@U32@@
pub const R632KL_U32_OBS: &[R632KlU32Obs] = &[
    R632KlU32Obs {
        label: "853B5C",
        ea: 0x00853B5C,
        vals: [0x22f, 0x1d2, 0x1d4, 0x29d, 0x2a2, 0, 0x1d6],
    },
    R632KlU32Obs {
        label: "853B60",
        ea: 0x00853B60,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "853B64",
        ea: 0x00853B64,
        vals: [0x200, 0x200, 0x200, 0x200, 0x200, 0, 0x200],
    },
    R632KlU32Obs {
        label: "5BD198",
        ea: 0x005BD198,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KlU32Obs {
        label: "5BD19C",
        ea: 0x005BD19C,
        vals: [
            0x59a9d5, 0x59a9d5, 0x59a9d5, 0x59a9d5, 0x59a9d5, 0x59a9d5, 0x59a9d5,
        ],
    },
    R632KlU32Obs {
        label: "5BD1A0",
        ea: 0x005BD1A0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "825D44",
        ea: 0x00825D44,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "825D4C",
        ea: 0x00825D4C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "8287A0",
        ea: 0x008287A0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5CCE30",
        ea: 0x005CCE30,
        vals: [0x666964, 0x665e90, 0, 0x666964, 0x6653bc, 0, 0],
    },
    R632KlU32Obs {
        label: "5CCE3C",
        ea: 0x005CCE3C,
        vals: [6, 6, 0xa, 3, 2, 0, 0xa],
    },
    R632KlU32Obs {
        label: "7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "7C4BE4",
        ea: 0x007C4BE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "7C4CA0",
        ea: 0x007C4CA0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "7C4BF4",
        ea: 0x007C4BF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "7C4CF0",
        ea: 0x007C4CF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5E05B0",
        ea: 0x005E05B0,
        vals: [0xc, 0xc, 0xc, 0xc, 0xc, 0, 0xc],
    },
    R632KlU32Obs {
        label: "64F194",
        ea: 0x0064F194,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R632KlU32Obs {
        label: "661A60",
        ea: 0x00661A60,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R632KlU32Obs {
        label: "661A70",
        ea: 0x00661A70,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R632KlU32Obs {
        label: "661A74",
        ea: 0x00661A74,
        vals: [7, 7, 7, 7, 7, 0, 7],
    },
    R632KlU32Obs {
        label: "86FA88",
        ea: 0x0086FA88,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "86FA60",
        ea: 0x0086FA60,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "64F1A8",
        ea: 0x0064F1A8,
        vals: [
            0x5bad740, 0x321d740, 0x32cd740, 0x323d740, 0x321d740, 0, 0x319d740,
        ],
    },
    R632KlU32Obs {
        label: "661A88",
        ea: 0x00661A88,
        vals: [
            0x661d98, 0x661d98, 0x661d98, 0x661d98, 0x661d98, 0, 0x661d98,
        ],
    },
    R632KlU32Obs {
        label: "661B88",
        ea: 0x00661B88,
        vals: [
            0x661d98, 0x661d98, 0x661d98, 0x661d98, 0x661d98, 0, 0x661d98,
        ],
    },
    R632KlU32Obs {
        label: "661BC8",
        ea: 0x00661BC8,
        vals: [
            0x66286c, 0x66286c, 0x66286c, 0x66286c, 0x66286c, 0, 0x66286c,
        ],
    },
    R632KlU32Obs {
        label: "823C9C",
        ea: 0x00823C9C,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R632KlU32Obs {
        label: "5CCB50",
        ea: 0x005CCB50,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5CCB70",
        ea: 0x005CCB70,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5CCB90",
        ea: 0x005CCB90,
        vals: [0x2710, 0x2710, 0x2710, 0x2710, 0x2710, 0, 0x2710],
    },
    R632KlU32Obs {
        label: "5CCEC8",
        ea: 0x005CCEC8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5CCEF8",
        ea: 0x005CCEF8,
        vals: [0xfffffffa, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5CCE80",
        ea: 0x005CCE80,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5CCEB0",
        ea: 0x005CCEB0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5CCED4",
        ea: 0x005CCED4,
        vals: [0xfffffff8, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5B2C48",
        ea: 0x005B2C48,
        vals: [
            0x4df7493, 0x5014659, 0x502616d, 0x6b1d093, 0x6b2bd05, 1, 0xab36ad5,
        ],
    },
    R632KlU32Obs {
        label: "5B2C44",
        ea: 0x005B2C44,
        vals: [0xb597, 0xb64b, 0x4e27, 0xa997, 0x772f, 0xf874af01, 0xea1f],
    },
    R632KlU32Obs {
        label: "65A9D0",
        ea: 0x0065A9D0,
        vals: [0x43f, 0x43f, 0x43f, 0x43f, 0x43f, 0, 0x43f],
    },
    R632KlU32Obs {
        label: "689DBC",
        ea: 0x00689DBC,
        vals: [
            0xace2b597, 0x6a1ab64b, 0x2c894e27, 0x1f5da997, 0xfe4772f, 0, 0x7cdfea1f,
        ],
    },
    R632KlU32Obs {
        label: "5BAD770",
        ea: 0x05BAD770,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5BAD79C",
        ea: 0x05BAD79C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5ABC8C+0",
        ea: 0x005ABC8C,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R632KlU32Obs {
        label: "5ABC90+0",
        ea: 0x005ABC90,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R632KlU32Obs {
        label: "5ABC8C+32",
        ea: 0x005ABCAC,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R632KlU32Obs {
        label: "5ABC90+32",
        ea: 0x005ABCB0,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R632KlU32Obs {
        label: "5ABC8C+64",
        ea: 0x005ABCCC,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KlU32Obs {
        label: "5ABC90+64",
        ea: 0x005ABCD0,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R632KlU32Obs {
        label: "5ABC8C+96",
        ea: 0x005ABCEC,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KlU32Obs {
        label: "5ABC90+96",
        ea: 0x005ABCF0,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R632KlU32Obs {
        label: "5ABC8C+128",
        ea: 0x005ABD0C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5ABC90+128",
        ea: 0x005ABD10,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KlU32Obs {
        label: "5ABC8C+160",
        ea: 0x005ABD2C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU32Obs {
        label: "5ABC90+160",
        ea: 0x005ABD30,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
];

pub struct R632KlU16Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u16; 7],
}

pub const R632KL_U16_OBS: &[R632KlU16Obs] = &[
    R632KlU16Obs {
        label: "5CCB4C",
        ea: 0x005CCB4C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU16Obs {
        label: "5CCB4E",
        ea: 0x005CCB4E,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KlU16Obs {
        label: "8264FC",
        ea: 0x008264FC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
];

pub struct R632KlF32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub bits: [u32; 7],
}

pub const R632KL_F32_OBS: &[R632KlF32Obs] = &[
    R632KlF32Obs {
        label: "5CBC08",
        ea: 0x005CBC08,
        bits: [
            0x4132CFDF, 0x4132CFDF, 0x4132CFDF, 0x4132CFDF, 0x4132CFDF, 0x00000000, 0x4132CFDF,
        ],
    },
    R632KlF32Obs {
        label: "591828",
        ea: 0x00591828,
        bits: [
            0x40200000, 0x40200000, 0x40200000, 0x40200000, 0x40200000, 0x40200000, 0x40200000,
        ],
    },
    R632KlF32Obs {
        label: "59182C",
        ea: 0x0059182C,
        bits: [
            0x3F666666, 0x3F666666, 0x3F666666, 0x3F666666, 0x3F666666, 0x3F666666, 0x3F666666,
        ],
    },
    R632KlF32Obs {
        label: "591840",
        ea: 0x00591840,
        bits: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R632KlF32Obs {
        label: "592A15",
        ea: 0x00592A15,
        bits: [
            0x40400000, 0x40400000, 0x40400000, 0x40400000, 0x40400000, 0x40400000, 0x40400000,
        ],
    },
    R632KlF32Obs {
        label: "592A19",
        ea: 0x00592A19,
        bits: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R632KlF32Obs {
        label: "592A1D",
        ea: 0x00592A1D,
        bits: [
            0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000,
        ],
    },
    R632KlF32Obs {
        label: "592A21",
        ea: 0x00592A21,
        bits: [
            0x40800000, 0x40800000, 0x40800000, 0x40800000, 0x40800000, 0x40800000, 0x40800000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A30",
        ea: 0x005C3A30,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A34",
        ea: 0x005C3A34,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A38",
        ea: 0x005C3A38,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A3C",
        ea: 0x005C3A3C,
        bits: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A40",
        ea: 0x005C3A40,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A44",
        ea: 0x005C3A44,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A48",
        ea: 0x005C3A48,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A4C",
        ea: 0x005C3A4C,
        bits: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A50",
        ea: 0x005C3A50,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A54",
        ea: 0x005C3A54,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A58",
        ea: 0x005C3A58,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R632KlF32Obs {
        label: "5C3A5C",
        ea: 0x005C3A5C,
        bits: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R632KlF32Obs {
        label: "59EC60",
        ea: 0x0059EC60,
        bits: [
            0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD,
        ],
    },
    R632KlF32Obs {
        label: "59EC64",
        ea: 0x0059EC64,
        bits: [
            0x3ACCCCCD, 0x3ACCCCCD, 0x3ACCCCCD, 0x3ACCCCCD, 0x3ACCCCCD, 0x3ACCCCCD, 0x3ACCCCCD,
        ],
    },
    R632KlF32Obs {
        label: "5BD000",
        ea: 0x005BD000,
        bits: [
            0xFFA0A9EF, 0xFF9CA5EB, 0xFF414683, 0xFF5C6299, 0xFFA0A9EF, 0xFF7F7F7F, 0xFF6F75B0,
        ],
    },
    R632KlF32Obs {
        label: "661E34",
        ea: 0x00661E34,
        bits: [
            0x4021CB66, 0x4021CB66, 0x4021CB66, 0x4021CB66, 0x4021CB66, 0x00000000, 0x4021CB66,
        ],
    },
    R632KlF32Obs {
        label: "5CF6AC",
        ea: 0x005CF6AC,
        bits: [
            0x42139154, 0x42139154, 0x42139154, 0x42139154, 0x42139154, 0x00000000, 0x42139154,
        ],
    },
    R632KlF32Obs {
        label: "5CF3B0",
        ea: 0x005CF3B0,
        bits: [
            0xFFFFFFFE, 0xFFFFFFFE, 0xFFFFFFFE, 0xFFFFFFFE, 0xFFFFFFFE, 0x00000000, 0xFFFFFFFE,
        ],
    },
];

pub struct R632KlF64Obs {
    pub label: &'static str,
    pub ea: u32,
    pub bits: [u64; 7],
}

pub const R632KL_F64_OBS: &[R632KlF64Obs] = &[
    R632KlF64Obs {
        label: "59106F",
        ea: 0x0059106F,
        bits: [
            0x4030000000000000,
            0x4030000000000000,
            0x4030000000000000,
            0x4030000000000000,
            0x4030000000000000,
            0x4030000000000000,
            0x4030000000000000,
        ],
    },
    R632KlF64Obs {
        label: "591077",
        ea: 0x00591077,
        bits: [
            0x3FC999999999999A,
            0x3FC999999999999A,
            0x3FC999999999999A,
            0x3FC999999999999A,
            0x3FC999999999999A,
            0x3FC999999999999A,
            0x3FC999999999999A,
        ],
    },
    R632KlF64Obs {
        label: "591820",
        ea: 0x00591820,
        bits: [
            0x3FCBBBBBBBBBBBBC,
            0x3FCBBBBBBBBBBBBC,
            0x3FCBBBBBBBBBBBBC,
            0x3FCBBBBBBBBBBBBC,
            0x3FCBBBBBBBBBBBBC,
            0x3FCBBBBBBBBBBBBC,
            0x3FCBBBBBBBBBBBBC,
        ],
    },
    R632KlF64Obs {
        label: "591830",
        ea: 0x00591830,
        bits: [
            0x4018000000000000,
            0x4018000000000000,
            0x4018000000000000,
            0x4018000000000000,
            0x4018000000000000,
            0x4018000000000000,
            0x4018000000000000,
        ],
    },
    R632KlF64Obs {
        label: "591838",
        ea: 0x00591838,
        bits: [
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
        ],
    },
    R632KlF64Obs {
        label: "592A0D",
        ea: 0x00592A0D,
        bits: [
            0x4010000000000000,
            0x4010000000000000,
            0x4010000000000000,
            0x4010000000000000,
            0x4010000000000000,
            0x4010000000000000,
            0x4010000000000000,
        ],
    },
];

// ---------------------------------------------------------------------------
// shared helpers
// ---------------------------------------------------------------------------

#[cfg(test)]
fn obs(label: &str) -> [u32; 7] {
    R632KL_U32_OBS
        .iter()
        .find(|o| o.label == label)
        .unwrap_or_else(|| panic!("no u32 observation {label}"))
        .vals
}

#[cfg(test)]
fn obs16(label: &str) -> [u16; 7] {
    R632KL_U16_OBS
        .iter()
        .find(|o| o.label == label)
        .unwrap_or_else(|| panic!("no u16 observation {label}"))
        .vals
}

#[cfg(test)]
fn obs32(label: &str) -> [u32; 7] {
    R632KL_F32_OBS
        .iter()
        .find(|o| o.label == label)
        .unwrap_or_else(|| panic!("no f32 observation {label}"))
        .bits
}

#[cfg(test)]
fn obs64(label: &str) -> [u64; 7] {
    R632KL_F64_OBS
        .iter()
        .find(|o| o.label == label)
        .unwrap_or_else(|| panic!("no f64 observation {label}"))
        .bits
}

// ---------------------------------------------------------------------------
// sub_402400 -- event gate (distance windows, 0x40 latch, +192/+320 timers)
// ---------------------------------------------------------------------------

pub const R632KL_402400_FAR: f64 = 16.0; // dbl_59106F
pub const R632KL_402400_NEAR: f64 = 20.0;
pub const R632KL_402400_LOW: f64 = 0.2; // dbl_591077
pub const R632KL_402400_BAR: f32 = f32::from_bits(0x4132_CFDF); // dword_5CBC08
pub const R632KL_402400_LATCH: u8 = 0x40;
pub const R632KL_402400_GRACE: i32 = 192;
pub const R632KL_402400_HOLD: i32 = 320;
pub const R632KL_402400_LEVEL: u8 = 12;

#[derive(Clone, Copy, Debug)]
pub struct R632Kl402In {
    pub has1456: bool,
    pub has1460: bool,
    pub v11_kind: i32,
    pub obj_is6: bool,
    pub obj504_4: bool,
    pub obj1104: u8,
    pub dist: f64,
    pub obj2084: f32,
    pub word420: u16,
    pub f128: f32,
    pub flag1732: u8,
    pub f1748: i32,
    pub v11_2: i32,
    pub now: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Kl402Out {
    pub ret: bool,
    pub flag1732: u8,
    pub f1748: i32,
    pub v11_kind: i32,
    pub v11_2: i32,
    pub call4017a0: bool,
}

pub fn r632kl_402400_step(i: &R632Kl402In) -> R632Kl402Out {
    let mut o = R632Kl402Out {
        ret: false,
        flag1732: i.flag1732,
        f1748: i.f1748,
        v11_kind: i.v11_kind,
        v11_2: i.v11_2,
        call4017a0: false,
    };
    if !i.has1456 || !i.has1460 {
        return o;
    }
    // Both obj504&4 arms of the first window collapse to obj1672 == 6.
    if i.v11_kind == 2 && i.obj_is6 && i.dist < R632KL_402400_FAR {
        o.ret = true;
        return o;
    }
    let v5 = i.dist < R632KL_402400_NEAR && (i.obj2084 as f64) <= R632KL_402400_BAR as f64;
    if !v5 || i.word420 != 0 || (i.f128 as f64) <= R632KL_402400_LOW {
        o.flag1732 &= !R632KL_402400_LATCH;
        o.ret = i.v11_kind == 2 && i.obj_is6 && i.now > i.v11_2;
        return o;
    }
    if o.flag1732 & R632KL_402400_LATCH != 0 {
        if i.now <= i.f1748 {
            if i.obj504_4 && i.obj1104 < R632KL_402400_LEVEL {
                o.f1748 -= 2;
            }
            return o;
        }
        o.v11_kind = 2;
        o.v11_2 = i.now + R632KL_402400_HOLD;
        o.ret = i.obj_is6;
        return o;
    }
    o.f1748 = i.now + R632KL_402400_GRACE;
    o.flag1732 |= R632KL_402400_LATCH;
    o.call4017a0 = true;
    o
}

pub const R632KL_402400_BASE: R632Kl402In = R632Kl402In {
    has1456: true,
    has1460: true,
    v11_kind: 0,
    obj_is6: false,
    obj504_4: false,
    obj1104: 0,
    dist: 30.0,
    obj2084: 0.0,
    word420: 0,
    f128: 1.0,
    flag1732: 0,
    f1748: 0,
    v11_2: 0,
    now: 559,
};

pub const R632KL_402400_CASES: &[(R632Kl402In, R632Kl402Out)] = &[
    (
        R632Kl402In {
            has1460: false,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: false,
            flag1732: 0,
            f1748: 0,
            v11_kind: 0,
            v11_2: 0,
            call4017a0: false,
        },
    ),
    (
        R632Kl402In {
            v11_kind: 2,
            obj_is6: true,
            dist: 10.0,
            flag1732: 0x40,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: true,
            flag1732: 0x40,
            f1748: 0,
            v11_kind: 2,
            v11_2: 0,
            call4017a0: false,
        },
    ),
    (
        R632Kl402In {
            flag1732: 0x40,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: false,
            flag1732: 0,
            f1748: 0,
            v11_kind: 0,
            v11_2: 0,
            call4017a0: false,
        },
    ),
    (
        R632Kl402In {
            dist: 10.0,
            obj2084: 12.0,
            flag1732: 0x40,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: false,
            flag1732: 0,
            f1748: 0,
            v11_kind: 0,
            v11_2: 0,
            call4017a0: false,
        },
    ),
    (
        R632Kl402In {
            dist: 10.0,
            word420: 1,
            flag1732: 0x40,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: false,
            flag1732: 0,
            f1748: 0,
            v11_kind: 0,
            v11_2: 0,
            call4017a0: false,
        },
    ),
    (
        R632Kl402In {
            dist: 30.0,
            v11_kind: 2,
            obj_is6: true,
            v11_2: 100,
            flag1732: 0x40,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: true,
            flag1732: 0,
            f1748: 0,
            v11_kind: 2,
            v11_2: 100,
            call4017a0: false,
        },
    ),
    (
        R632Kl402In {
            dist: 10.0,
            flag1732: 0x40,
            f1748: 600,
            obj504_4: true,
            obj1104: 5,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: false,
            flag1732: 0x40,
            f1748: 598,
            v11_kind: 0,
            v11_2: 0,
            call4017a0: false,
        },
    ),
    (
        R632Kl402In {
            dist: 10.0,
            flag1732: 0x40,
            f1748: 600,
            obj504_4: true,
            obj1104: 12,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: false,
            flag1732: 0x40,
            f1748: 600,
            v11_kind: 0,
            v11_2: 0,
            call4017a0: false,
        },
    ),
    (
        R632Kl402In {
            dist: 10.0,
            obj_is6: true,
            flag1732: 0x40,
            f1748: 100,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: true,
            flag1732: 0x40,
            f1748: 100,
            v11_kind: 2,
            v11_2: 879,
            call4017a0: false,
        },
    ),
    (
        R632Kl402In {
            dist: 10.0,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: false,
            flag1732: 0x40,
            f1748: 751,
            v11_kind: 0,
            v11_2: 0,
            call4017a0: true,
        },
    ),
    (
        R632Kl402In {
            dist: 10.0,
            f128: 0.1,
            flag1732: 0x40,
            ..R632KL_402400_BASE
        },
        R632Kl402Out {
            ret: false,
            flag1732: 0,
            f1748: 0,
            v11_kind: 0,
            v11_2: 0,
            call4017a0: false,
        },
    ),
];

// ---------------------------------------------------------------------------
// sub_4F8318 -- command-line switch scan over the 5BD198 table
// ---------------------------------------------------------------------------

pub const R632KL_4F8318_NAMES: [(&str, u32); 1] = [("PatchRestart", 1)];
pub const R632KL_4F8318_ID: u32 = 1;
pub const R632KL_4F8318_FLAGS_EA: u32 = 0x0082_5D40;
pub const R632KL_4F8318_NUM_FLAG_EA: u32 = 0x0082_5D4C;
pub const R632KL_4F8318_NUM_VALUE_EA: u32 = 0x0082_87A0;

pub fn r632kl_4f8318_option_id(name: &str) -> Option<u32> {
    R632KL_4F8318_NAMES
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, id)| *id)
}

#[derive(Clone, Copy, Debug)]
pub struct R632Kl4fArg {
    pub text: &'static str,
    /// Already classified by the sscanf("%d") branch of the second strncmp arm.
    pub number: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Kl4fOut {
    pub accepted: bool,
    pub flag_mask: u32,
    pub numeric_flag: bool,
    pub numeric_value: i32,
}

pub fn r632kl_4f8318_scan(args: &[R632Kl4fArg]) -> R632Kl4fOut {
    let mut flags = 0u32;
    let mut numeric_flag = false;
    let mut numeric_value = 0i32;
    let mut last_ok = true;
    for a in args {
        last_ok = false;
        if let Some(id) = r632kl_4f8318_option_id(a.text) {
            flags |= 1 << id;
            last_ok = true;
        } else if let Some(n) = a.number {
            numeric_flag = true;
            numeric_value = n;
            last_ok = true;
        } else {
            break;
        }
    }
    R632Kl4fOut {
        accepted: last_ok,
        flag_mask: flags,
        numeric_flag,
        numeric_value,
    }
}

pub const R632KL_4F8318_CASES: &[(&[R632Kl4fArg], R632Kl4fOut)] = &[
    (
        &[],
        R632Kl4fOut {
            accepted: true,
            flag_mask: 0,
            numeric_flag: false,
            numeric_value: 0,
        },
    ),
    (
        &[R632Kl4fArg {
            text: "PatchRestart",
            number: None,
        }],
        R632Kl4fOut {
            accepted: true,
            flag_mask: 2,
            numeric_flag: false,
            numeric_value: 0,
        },
    ),
    (
        &[R632Kl4fArg {
            text: "patchRESTART",
            number: None,
        }],
        R632Kl4fOut {
            accepted: true,
            flag_mask: 2,
            numeric_flag: false,
            numeric_value: 0,
        },
    ),
    (
        &[R632Kl4fArg {
            text: "bogus",
            number: None,
        }],
        R632Kl4fOut {
            accepted: false,
            flag_mask: 0,
            numeric_flag: false,
            numeric_value: 0,
        },
    ),
    (
        &[
            R632Kl4fArg {
                text: "bogus",
                number: None,
            },
            R632Kl4fArg {
                text: "PatchRestart",
                number: None,
            },
        ],
        R632Kl4fOut {
            accepted: false,
            flag_mask: 0,
            numeric_flag: false,
            numeric_value: 0,
        },
    ),
    (
        &[R632Kl4fArg {
            text: "12345",
            number: Some(12345),
        }],
        R632Kl4fOut {
            accepted: true,
            flag_mask: 0,
            numeric_flag: true,
            numeric_value: 12345,
        },
    ),
    (
        &[
            R632Kl4fArg {
                text: "PatchRestart",
                number: None,
            },
            R632Kl4fArg {
                text: "-5",
                number: Some(-5),
            },
        ],
        R632Kl4fOut {
            accepted: true,
            flag_mask: 2,
            numeric_flag: true,
            numeric_value: -5,
        },
    ),
    (
        &[R632Kl4fArg {
            text: "PatchRestart ",
            number: None,
        }],
        R632Kl4fOut {
            accepted: false,
            flag_mask: 0,
            numeric_flag: false,
            numeric_value: 0,
        },
    ),
];

// ---------------------------------------------------------------------------
// sub_411470 -- close-racer damping ramp
// ---------------------------------------------------------------------------

pub const R632KL_411470_HALF: f64 = 0.21666666666666667; // dbl_591820
pub const R632KL_411470_BIAS: f32 = 2.5; // flt_591828
pub const R632KL_411470_BAND: f64 = 6.0; // dbl_591830
pub const R632KL_411470_SLOW: f64 = 0.75; // dbl_591838
pub const R632KL_411470_FAST: f32 = 0.5; // flt_591840
pub const R632KL_411470_DAMP: f32 = 0.9; // flt_59182C
pub const R632KL_411470_CLASS_TABLE_EA: u32 = 0x005A_BC8C;
pub const R632KL_411470_VALUE_TABLE_EA: u32 = 0x005A_BC90;

#[derive(Clone, Copy, Debug)]
pub struct R632Kl411In {
    pub has_other: bool,
    pub other504_20: bool,
    pub other504_2: bool,
    pub f1680: i32,
    pub f1456: u32,
    pub other_addr: u32,
    pub sign_a: bool,
    pub sign_b: bool,
    pub f152_a: f32,
    pub f152_b: f32,
    pub f2084_a: f32,
    pub f2084_b: f32,
    pub f2052: f32,
    pub limit: i32,
    /// Result of the x87 `_CHP` conversion the decompiler compares with `(int)v5`.
    pub chp_v6: i32,
}

fn r632kl_411470_ramp(i: &R632Kl411In, class: u32, v9: u32, v18: f32) -> Option<f32> {
    if (v18 as f64) <= 0.0 {
        return None;
    }
    let v12: f64 = match v9 {
        0 => 32.0,
        1 => 24.0,
        2 => 20.0,
        3..=5 => 12.0,
        _ => 20.0,
    };
    let v11 = i.limit as f64 * R632KL_411470_BAND;
    let v13 = v12 + v18 as f64;
    if v11 > v13 {
        return None;
    }
    let mut v16 = 1.0 - v11 / v13;
    if class == 1 {
        v16 *= R632KL_411470_SLOW;
    }
    if class == 0 {
        v16 *= R632KL_411470_FAST as f64;
    }
    let v15 = (v18 as f64 * v16) as f32;
    if i.f2052 > 0.0 {
        Some(i.f2052 - v15)
    } else {
        Some(i.f2052 + v15)
    }
}

/// `None` when the function writes nothing; `Some(new f2052)` otherwise.
pub fn r632kl_411470_step(i: &R632Kl411In, class: u32, v9: u32) -> Option<f32> {
    let sign_same = (i.f2084_a < 0.0) == (i.f2084_b < 0.0);
    let entered = i.has_other
        && !i.other504_20
        && (i.f1680 == 0 || i.f1456 == 0 || i.f1456 != i.other_addr)
        && sign_same;
    if !entered {
        return None;
    }
    let v2 = (i.f152_a as f64 + i.f152_b as f64) * R632KL_411470_HALF;
    let v4 = if (v2 as i32) <= 1 { 1 } else { v2 as i32 };
    if v4 > i.limit {
        return None;
    }
    let v18 = i.f2084_a - i.f2084_b;
    let v5 = (i.f152_a as f64 + i.f152_b as f64 + R632KL_411470_BIAS as f64) * R632KL_411470_HALF;
    if i.chp_v6 > v5 as i32 {
        return r632kl_411470_ramp(i, class, v9, v18);
    }
    if i.other504_2 {
        return Some(i.f2084_b * R632KL_411470_DAMP);
    }
    if v9 >= 5 {
        return r632kl_411470_ramp(i, class, v9, v18);
    }
    let v10 = if v9 < 3 {
        i.f2084_b * R632KL_411470_DAMP
    } else {
        i.f2084_b
    };
    Some(v10)
}

pub const R632KL_411470_BASE: R632Kl411In = R632Kl411In {
    has_other: true,
    other504_20: false,
    other504_2: false,
    f1680: 0,
    f1456: 0x1111,
    other_addr: 0x2222,
    sign_a: true,
    sign_b: true,
    f152_a: 10.0,
    f152_b: 20.0,
    f2084_a: 5.0,
    f2084_b: 4.0,
    f2052: 100.0,
    limit: 6,
    chp_v6: 0,
};

// ---------------------------------------------------------------------------
// sub_4266B0 -- backfire trigger / gate selection
// ---------------------------------------------------------------------------

pub const R632KL_4266B0_SPECIAL_IDS: [i32; 2] = [25, 26];
pub const R632KL_4266B0_SPECIAL_LEVEL: i32 = 64;
pub const R632KL_4266B0_RAND_MOD: u64 = 8000;
pub const R632KL_4266B0_RAND_CUT: u64 = 0x1F22; // 7970
pub const R632KL_4266B0_RAND_RANGE: u64 = 0x46; // 70
pub const R632KL_4266B0_RAND_MIN: u64 = 28;
pub const R632KL_4266B0_PITCH_MASK: u64 = 0x7F;
pub const R632KL_4266B0_GATE_ON: u32 = 49152;
pub const R632KL_4266B0_GATE_OFF: u32 = 0x3FFF;
pub const R632KL_4266B0_IDLE_MOD: u64 = 0xFFFF;
pub const R632KL_4266B0_IDLE_BANDS: [(i32, i32); 5] =
    [(120, 145), (455, 500), (570, 615), (670, 705), (810, 920)];

pub fn r632kl_4266b0_special(id: i32, level: i32, word320: u16) -> bool {
    R632KL_4266B0_SPECIAL_IDS.contains(&id) && (1..=3).contains(&level) && word320 != 0
}

pub fn r632kl_4266b0_idle_band(id: i32) -> bool {
    R632KL_4266B0_IDLE_BANDS
        .iter()
        .any(|&(lo, hi)| id >= lo && id <= hi)
}

pub fn r632kl_4266b0_gate(active: bool, a3: bool) -> Option<u32> {
    if active {
        Some(if a3 {
            R632KL_4266B0_GATE_ON
        } else {
            R632KL_4266B0_GATE_OFF
        })
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Kl426Plan {
    pub fire: bool,
    pub pitch: u32,
    pub delay: u32,
    pub throttle: Option<u32>,
}

/// One RNG sample stands in for the sequential 5474D8 draws (pitch/delay/throttle).
pub fn r632kl_4266b0_plan(
    id: i32,
    gate_active: bool,
    a3: bool,
    v24_is_zero: bool,
    rng: u64,
) -> R632Kl426Plan {
    let rem = rng % R632KL_4266B0_RAND_MOD;
    let fire = rem > R632KL_4266B0_RAND_CUT && v24_is_zero;
    if !fire {
        return R632Kl426Plan {
            fire: false,
            pitch: 0,
            delay: 0,
            throttle: None,
        };
    }
    let pitch = (rng & R632KL_4266B0_PITCH_MASK) as u32;
    let delay = (rng % R632KL_4266B0_RAND_RANGE + R632KL_4266B0_RAND_MIN) as u32;
    let throttle = if r632kl_4266b0_idle_band(id) {
        r632kl_4266b0_gate(gate_active, a3)
    } else if gate_active {
        r632kl_4266b0_gate(true, a3)
    } else {
        Some((rng % R632KL_4266B0_IDLE_MOD) as u32)
    };
    R632Kl426Plan {
        fire,
        pitch,
        delay,
        throttle,
    }
}

pub const R632KL_4266B0_PLAN_CASES: &[(i32, bool, bool, bool, u64, R632Kl426Plan)] = &[
    (
        120,
        true,
        true,
        true,
        7971,
        R632Kl426Plan {
            fire: true,
            pitch: 35,
            delay: 89,
            throttle: Some(49152),
        },
    ),
    (
        120,
        false,
        true,
        true,
        7971,
        R632Kl426Plan {
            fire: true,
            pitch: 35,
            delay: 89,
            throttle: None,
        },
    ),
    (
        120,
        true,
        false,
        true,
        7971,
        R632Kl426Plan {
            fire: true,
            pitch: 35,
            delay: 89,
            throttle: Some(0x3FFF),
        },
    ),
    (
        500,
        false,
        false,
        true,
        7971,
        R632Kl426Plan {
            fire: true,
            pitch: 35,
            delay: 89,
            throttle: None,
        },
    ),
    (
        200,
        false,
        false,
        true,
        7971,
        R632Kl426Plan {
            fire: true,
            pitch: 35,
            delay: 89,
            throttle: Some(7971),
        },
    ),
    (
        200,
        true,
        false,
        true,
        7971,
        R632Kl426Plan {
            fire: true,
            pitch: 35,
            delay: 89,
            throttle: Some(0x3FFF),
        },
    ),
    (
        200,
        true,
        true,
        true,
        15971,
        R632Kl426Plan {
            fire: true,
            pitch: 99,
            delay: 39,
            throttle: Some(49152),
        },
    ),
    (
        200,
        true,
        true,
        true,
        7970,
        R632Kl426Plan {
            fire: false,
            pitch: 0,
            delay: 0,
            throttle: None,
        },
    ),
    (
        200,
        true,
        true,
        false,
        7971,
        R632Kl426Plan {
            fire: false,
            pitch: 0,
            delay: 0,
            throttle: None,
        },
    ),
    (
        200,
        true,
        true,
        true,
        8000,
        R632Kl426Plan {
            fire: false,
            pitch: 0,
            delay: 0,
            throttle: None,
        },
    ),
];

// ---------------------------------------------------------------------------
// sub_43B0E0 -- entity draw distance loops
// ---------------------------------------------------------------------------

pub const R632KL_43B0E0_REACH: f64 = 4.0; // dbl_592A0D
pub const R632KL_43B0E0_NEAR: f32 = 4.0; // flt_592A21
pub const R632KL_43B0E0_OFF3: f32 = 3.0; // flt_592A15
pub const R632KL_43B0E0_HALF: f32 = 0.5; // flt_592A19
pub const R632KL_43B0E0_OFF5: f32 = 5.0; // flt_592A1D
pub const R632KL_43B0E0_LIST2_STRIDE: usize = 548;
pub const R632KL_43B0E0_REC3_STRIDE: usize = 96;

pub fn r632kl_43b0e0_in_reach(dist: f64, f39: f32) -> bool {
    dist <= f39 as f64 + R632KL_43B0E0_REACH
}

pub fn r632kl_43b0e0_record3_gate(f48: u32, f92: u32, selected: bool) -> bool {
    f92 != 0 && f48 != 0 && selected
}

#[derive(Clone, Copy, Debug)]
pub struct R632Kl43Rec3 {
    pub base: [f32; 3],
    pub dir: [f32; 3],
    pub f56: f32,
    pub f60: f32,
    pub f64: f32,
}

/// `(position, offset, radius)` model of the 547600 call's 9 float arguments.
pub fn r632kl_43b0e0_record3_geom(r: &R632Kl43Rec3) -> ([f32; 3], [f32; 3]) {
    let s = r.f60;
    (
        [
            r.base[0] + r.dir[0] * s,
            r.base[1] + r.dir[1] * s,
            r.base[2] + r.dir[2] * s,
        ],
        [
            r.f56 + R632KL_43B0E0_OFF3,
            s * R632KL_43B0E0_HALF + R632KL_43B0E0_OFF5,
            R632KL_43B0E0_OFF3 + r.f64,
        ],
    )
}

pub fn r632kl_43b0e0_record3_near(radius: f32, dist: f64) -> bool {
    radius as f64 + R632KL_43B0E0_REACH as f64 > dist
}

// ---------------------------------------------------------------------------
// sub_4F1120 -- instance transform and slot gating
// ---------------------------------------------------------------------------

pub const R632KL_4F1120_SLOT_COUNT: usize = 71;
pub const R632KL_4F1120_PTR_OFFSET: usize = 328;
pub const R632KL_4F1120_KEY_OFFSET: usize = 264;
pub const R632KL_4F1120_AUX_DWORD: u32 = 2062;
pub const R632KL_4F1120_ZERO: [f32; 3] = [0.0; 3];
pub const R632KL_4F1120_IDENTITY: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

pub fn r632kl_4f1120_slot_ok(count: u32, idx: i32, ptr: u32) -> bool {
    idx >= 0 && (idx as u32) < count && ptr != 0
}

/// Row-major 3x3 (`m[0..3]` first row is the x output row of the decompiled sums).
pub fn r632kl_4f1120_apply(v: [f32; 3], m: &[f32; 9], t: [f32; 3]) -> [f32; 3] {
    [
        v[0] * m[0] + v[1] * m[3] + v[2] * m[6] + t[0],
        v[0] * m[1] + v[1] * m[4] + v[2] * m[7] + t[1],
        v[0] * m[2] + v[1] * m[5] + v[2] * m[8] + t[2],
    ]
}

pub fn r632kl_4f1120_chain(
    v: [f32; 3],
    m1: &[f32; 9],
    t1: [f32; 3],
    m2: &[f32; 9],
    t2: [f32; 3],
) -> [f32; 3] {
    r632kl_4f1120_apply(r632kl_4f1120_apply(v, m1, t1), m2, t2)
}

/// Byte offsets relative to `v22+2062` (the dword base `v30`).
pub fn r632kl_4f1120_offsets(
    v31: u32,
    o5: u32,
    o6: u32,
    o8: u32,
    o9: u32,
    o10: u32,
    o16: u32,
) -> [u32; 6] {
    let base = R632KL_4F1120_AUX_DWORD * 4;
    [
        base + 12 * v31 + o5,      // v24: &v30[3*v31] + v22[5]
        base + 12 * v31 + o6,      // v25: &v30[3*v31] + v22[6]
        base + 4 * o8 + 32 * v31,  // v26: (int)v30 + v22[8] + 32*v31
        base + 4 * o9 + 12 * v31,  // v27: (float*)v30 + v22[9] + 3*v31
        base + 4 * o10 + 12 * v31, // v29: (float*)v30 + v22[10] + 3*v31
        base + 4 * v31 + o16,      // v28: &v30[v31] + v22[16]
    ]
}

// ---------------------------------------------------------------------------
// sub_5699B0 -- printf-style specifier dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R632Kl569Kind {
    Signed,   // sub_56A450(1, ...)
    Unsigned, // sub_56A450(0, ...)
    Str,      // sub_569E90
    WideStr,  // sub_569E90 with state |= 0x20
    Float,    // sub_56A178
    Char,     // sub_569DA8 with state |= 0x20
    Bracket,  // sub_56A08C
    Count,    // sub_569FE8
    Percent,  // 5699A0 check / 5699A8 literal path
}

pub fn r632kl_5699b0_spec(c: u8) -> Option<R632Kl569Kind> {
    Some(match c {
        b'd' | b'i' | b'o' | b'p' | b'x' | b'X' => R632Kl569Kind::Signed,
        b'u' => R632Kl569Kind::Unsigned,
        b's' => R632Kl569Kind::Str,
        b'S' => R632Kl569Kind::WideStr,
        b'e' | b'f' | b'g' | b'E' | b'G' => R632Kl569Kind::Float,
        b'C' => R632Kl569Kind::Char,
        b'[' => R632Kl569Kind::Bracket,
        b'n' => R632Kl569Kind::Count,
        b'%' => R632Kl569Kind::Percent,
        _ => return None,
    })
}

pub fn r632kl_5699b0_widen(c: u8) -> bool {
    matches!(c, b'S' | b'C')
}

/// `v5 != 0 || state bit1 clear` -> v5, else -1.
pub fn r632kl_5699b0_result(v5: i32, state: u8) -> i32 {
    if v5 != 0 || state & 2 == 0 {
        v5
    } else {
        -1
    }
}

pub const R632KL_5699B0_CASES: &[(u8, Option<R632Kl569Kind>, bool)] = &[
    (b'd', Some(R632Kl569Kind::Signed), false),
    (b'i', Some(R632Kl569Kind::Signed), false),
    (b'o', Some(R632Kl569Kind::Signed), false),
    (b'p', Some(R632Kl569Kind::Signed), false),
    (b'x', Some(R632Kl569Kind::Signed), false),
    (b'X', Some(R632Kl569Kind::Signed), false),
    (b'u', Some(R632Kl569Kind::Unsigned), false),
    (b's', Some(R632Kl569Kind::Str), false),
    (b'S', Some(R632Kl569Kind::WideStr), true),
    (b'e', Some(R632Kl569Kind::Float), false),
    (b'f', Some(R632Kl569Kind::Float), false),
    (b'g', Some(R632Kl569Kind::Float), false),
    (b'E', Some(R632Kl569Kind::Float), false),
    (b'G', Some(R632Kl569Kind::Float), false),
    (b'c', None, false),
    (b'F', None, false),
    (b'C', Some(R632Kl569Kind::Char), true),
    (b'[', Some(R632Kl569Kind::Bracket), false),
    (b'n', Some(R632Kl569Kind::Count), false),
    (b'%', Some(R632Kl569Kind::Percent), false),
    (b'j', None, false),
    (b'Y', None, false),
    (b'z', None, false),
    (b'A', None, false),
    (0, None, false),
];

// ---------------------------------------------------------------------------
// sub_51D4F0 -- centered banner quad
// ---------------------------------------------------------------------------

pub const R632KL_51D4F0_APPEND: &str = "..."; // asc_59EC5A
pub const R632KL_51D4F0_COLOR: u32 = 0x7F00_0000;
pub const R632KL_51D4F0_SCALE: f32 = 0.8; // flt_59EC60
pub const R632KL_51D4F0_INV: f32 = 0.0015625; // flt_59EC64

pub fn r632kl_51d4f0_scale(screen_w: i32) -> f32 {
    ((screen_w as f64) * R632KL_51D4F0_SCALE as f64 * R632KL_51D4F0_INV as f64) as f32
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R632Kl51Rect {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

pub fn r632kl_51d4f0_rect(w: i32, h: i32, glyph_h: i32, text_w: i32) -> R632Kl51Rect {
    R632Kl51Rect {
        left: (w / 2 - (3 * glyph_h) / 4) as f32,
        right: (w / 2 + (3 * glyph_h) / 4) as f32,
        top: (h / 2 - text_w) as f32,
        bottom: (h / 2 + text_w) as f32,
    }
}

pub fn r632kl_51d4f0_corners(r: &R632Kl51Rect) -> [f32; 8] {
    [
        r.left, r.top, r.right, r.top, r.right, r.bottom, r.left, r.bottom,
    ]
}

// ---------------------------------------------------------------------------
// sub_52BD50 -- grid wave state machine
// ---------------------------------------------------------------------------

pub const R632KL_52BD50_WINDOW: i32 = 448;
pub const R632KL_52BD50_SPECIAL: u32 = 0x20;
pub const R632KL_52BD50_FLAG1: u32 = 1;

#[derive(Clone, Copy, Debug)]
pub struct R632Kl52Racer {
    pub flag1: bool,
    pub special20: bool,
    pub state684: i32,
    pub f544: i32,
    pub f488: u32,
    pub f560: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct R632Kl52Extra {
    pub flag1: bool,
    pub state684: i32,
    pub f544: i32,
}

pub fn r632kl_52bd50_parity(prev: u32, now: u32) -> bool {
    (prev & 0xFE) == (now & 0xFE)
}

pub fn r632kl_52bd50_active(flag1: bool, state684: i32, f544: i32, now: i32) -> bool {
    let g1 = !flag1 || state684 != 4;
    let g2 = !flag1 || state684 != 3 || f544 + R632KL_52BD50_WINDOW >= now;
    g1 && g2 && state684 != 1
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Kl52Out {
    pub ret: bool,
    pub parity_reset: bool,
}

pub fn r632kl_52bd50_eval(
    class2: bool,
    prev: u32,
    now: u32,
    racers: &[R632Kl52Racer],
    extras: &[R632Kl52Extra],
    gate4: bool,
    word8264: &[u32],
) -> R632Kl52Out {
    let mut v15 = false;
    let mut reset = false;
    if class2 {
        if r632kl_52bd50_parity(prev, now) {
            reset = true;
        }
        if prev.wrapping_add(R632KL_52BD50_WINDOW as u32) < now {
            v15 = true;
        }
    }
    let now_i = now as i32;
    let mut v9 = 0u32;
    let mut v10 = 0u32;
    if !v15 {
        for r in racers {
            let mut state = r.state684;
            if gate4 && word8264.get(r.f488 as usize).copied().unwrap_or(0) != 0 {
                state = 1;
            }
            if r632kl_52bd50_active(r.flag1, state, r.f544, now_i) {
                if r.special20 {
                    v9 += 1;
                } else {
                    v10 += 1;
                }
            }
        }
        if v10 == 0 && v9 == 0 {
            v15 = true;
        }
    }
    if !v15 {
        let mut v11 = false;
        for e in extras {
            if r632kl_52bd50_active(e.flag1, e.state684, e.f544, now_i) {
                v11 = true;
                break;
            }
        }
        if v10 == 0 && !v11 && v9 != 0 {
            v15 = true;
        }
    }
    R632Kl52Out {
        ret: v15,
        parity_reset: reset,
    }
}

/// `(state684 after, f700)`; `None` when the racer keeps state 4 with flag1 set.
pub fn r632kl_52bd50_respawn(
    flag1: bool,
    state684: i32,
    f560: i32,
    now: u32,
    base: u32,
    class2: bool,
) -> Option<(i32, i32)> {
    if flag1 && state684 == 3 {
        return Some((state684, f560));
    }
    if !flag1 || state684 != 4 {
        let new_state = if class2 { 2 } else { state684 };
        let pos = (now as i32)
            .wrapping_sub(base as i32)
            .wrapping_sub(R632KL_52BD50_WINDOW);
        return Some((new_state, pos));
    }
    None
}

// ---------------------------------------------------------------------------
// sub_552CD0 -- quad clipping with linear u/v rescale
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R632Kl552Rect {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

pub fn r632kl_552cd0_clip(q: &mut [f32; 32], r: &R632Kl552Rect) {
    // vertex 0: x = q[0], y = q[1], u = q[6], v = q[7]
    if (q[0] as f64) < r.xmin as f64 {
        q[6] = q[14] - (q[8] - r.xmin) / (q[8] - q[0]) * (q[14] - q[6]);
        q[0] = r.xmin;
    } else if (q[0] as f64) > r.xmax as f64 {
        q[0] = r.xmax;
    }
    if (q[1] as f64) < r.ymin as f64 {
        q[7] = q[31] - (q[25] - r.ymin) / (q[25] - q[1]) * (q[31] - q[7]);
        q[1] = r.ymin;
    } else if (q[1] as f64) > r.ymax as f64 {
        q[1] = r.ymax;
    }
    // vertex 1
    if (q[8] as f64) > r.xmax as f64 {
        q[14] = (r.xmax - q[0]) / (q[8] - q[0]) * (q[14] - q[6]) + q[6];
        q[8] = r.xmax;
    } else if (q[8] as f64) < r.xmin as f64 {
        q[8] = r.xmin;
    }
    if (q[9] as f64) < r.ymin as f64 {
        q[15] = q[23] - (q[17] - r.ymin) / (q[17] - q[9]) * (q[23] - q[15]);
        q[9] = r.ymin;
    } else if (q[9] as f64) > r.ymax as f64 {
        q[9] = r.ymax;
    }
    // vertex 2
    if (q[16] as f64) > r.xmax as f64 {
        q[22] = (r.xmax - q[24]) / (q[16] - q[24]) * (q[22] - q[30]) + q[30];
        q[16] = r.xmax;
    } else if (q[16] as f64) < r.xmin as f64 {
        q[16] = r.xmin;
    }
    if (q[17] as f64) > r.ymax as f64 {
        q[23] = (r.ymax - q[9]) / (q[17] - q[9]) * (q[23] - q[15]) + q[15];
        q[17] = r.ymax;
    } else if (q[17] as f64) < r.ymin as f64 {
        q[17] = r.ymin;
    }
    // vertex 3
    if (q[24] as f64) < r.xmin as f64 {
        q[30] = q[22] - (q[16] - r.xmin) / (q[16] - q[24]) * (q[22] - q[30]);
        q[24] = r.xmin;
    } else if (q[24] as f64) > r.xmax as f64 {
        q[24] = r.xmax;
    }
    if (q[25] as f64) > r.ymax as f64 {
        q[31] = (r.ymax - q[1]) / (q[25] - q[1]) * (q[31] - q[7]) + q[7];
        q[25] = r.ymax;
    } else if (q[25] as f64) < r.ymin as f64 {
        q[25] = r.ymin;
    }
}

// ---------------------------------------------------------------------------
// sub_408C40 -- eligibility gate and ±3 respawn index step
// ---------------------------------------------------------------------------

pub const R632KL_408C40_STEP: i32 = 3;
pub const R632KL_408C40_CAP: i32 = 1087; // dword_65A9D0
pub const R632KL_408C40_TERM_LOW: u32 = 0x00FF_FF00;

pub fn r632kl_408c40_hash(class1: bool, a: u32, b: u32) -> u32 {
    let v9: u32 = if class1 { 4 } else { 2 };
    let prod = a.wrapping_mul(b);
    let mid = (prod & R632KL_408C40_TERM_LOW) >> 8;
    v9.wrapping_mul(mid) >> 16
}

pub fn r632kl_408c40_delta(toggle: bool, a1449_bit2: bool) -> i32 {
    if toggle != (a1449_bit2 == false) {
        R632KL_408C40_STEP
    } else {
        -R632KL_408C40_STEP
    }
}

pub fn r632kl_408c40_step(pos: i32, period: i32, delta: i32) -> i32 {
    let n = pos + delta;
    if delta > 0 {
        if n < period {
            n
        } else {
            n - period
        }
    } else if n >= 0 {
        n
    } else {
        n + period
    }
}

// ---------------------------------------------------------------------------
// sub_410CD0 -- overtake score
// ---------------------------------------------------------------------------

pub const R632KL_410CD0_TRIPLE: i32 = 3;
pub const R632KL_410CD0_A_POSITIVE: [i32; 2] = [10, 30];
pub const R632KL_410CD0_TURN_SMALL: i32 = 26;
pub const R632KL_410CD0_A1449_BIT: u8 = 2;
pub const R632KL_410CD0_A1448_BIT: u8 = 0x20;

pub fn r632kl_410cd0_threshold(skill: u32) -> i32 {
    match skill {
        0 => 30,
        1 => 35,
        3 => 45,
        4 => 50,
        5 => 55,
        _ => 40,
    }
}

pub fn r632kl_410cd0_weight_a(positive: bool, bits1733: u8) -> i32 {
    if positive {
        if bits1733 & 1 != 0 {
            30
        } else {
            10
        }
    } else {
        1
    }
}

pub fn r632kl_410cd0_weight_b(positive: bool, bits1733: u8) -> i32 {
    if !positive {
        1
    } else if bits1733 & 4 != 0 {
        100
    } else if bits1733 & 8 != 0 {
        16
    } else if bits1733 & 1 != 0 {
        20
    } else {
        10
    }
}

/// `(v7, v8)` after the +15/+45 bonus, the x2 on one channel and `v7 >>= 2`.
pub fn r632kl_410cd0_adjust(
    mut v7: i32,
    mut v8: i32,
    a1449_bit2: bool,
    a1672_is3: bool,
    a1448_bit20: bool,
    ccb90: i32,
) -> (i32, i32) {
    if a1449_bit2 {
        v7 += 15;
    }
    if a1672_is3 {
        v7 += 45;
    }
    if a1448_bit20 {
        v8 *= 2;
    } else {
        v7 *= 2;
    }
    if ccb90 < R632KL_410CD0_TURN_SMALL {
        v7 >>= 2;
    }
    (v7, v8)
}

pub fn r632kl_410cd0_win(v7: i32, v8: i32, a1449_bit2: bool, skill: u32) -> bool {
    let v9 = r632kl_410cd0_threshold(skill);
    let v1 = if a1449_bit2 { v8 - v7 } else { v7 - v8 };
    v1 > v9
}

#[derive(Clone, Copy, Debug)]
pub struct R632Kl410In {
    pub bf4: u32,
    pub class1: bool,
    pub f1688: i32,
    pub now: u32,
    pub f1696: u32,
    pub a1449_bit2: bool,
    pub a1672_is3: bool,
    pub a1448_bit20: bool,
    pub ccb90: i32,
    pub skill: u32,
}

/// `None` = early return 0; `Some(win)` = final `v1 > v9`.
pub fn r632kl_410cd0_score(
    i: &R632Kl410In,
    list_a: &[(bool, u8)],
    list_b: &[(bool, u8)],
) -> Option<bool> {
    if i.bf4 != 3 || !i.class1 || i.f1688 == 0 || i.now <= i.f1696 {
        return None;
    }
    let mut v8 = 0i32;
    let mut v7 = 0i32;
    for &(pos, bits) in list_a {
        v8 += r632kl_410cd0_weight_a(pos, bits);
    }
    for &(pos, bits) in list_b {
        v7 += r632kl_410cd0_weight_b(pos, bits);
    }
    let (v7, v8) = r632kl_410cd0_adjust(v7, v8, i.a1449_bit2, i.a1672_is3, i.a1448_bit20, i.ccb90);
    Some(r632kl_410cd0_win(v7, v8, i.a1449_bit2, i.skill))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) {
        let tol = 1e-4 * (1.0 + b.abs());
        assert!((a - b).abs() <= tol, "{a} vs {b}");
    }

    fn close64(a: f64, b: f64) {
        let tol = 1e-9 * (1.0 + b.abs());
        assert!((a - b).abs() <= tol, "{a} vs {b}");
    }

    #[test]
    fn r632kl_table_pins() {
        assert_eq!(R632KL_FUNCS.len(), 12);
        let mut total = 0u32;
        for f in &R632KL_FUNCS {
            total += f.size as u32;
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert_ne!(f.fnv64, 0, "{}", f.name);
            assert!(f.test.starts_with("r632kl_"));
        }
        assert_eq!(total, R632KL_TOTAL_BYTES);
        assert_eq!(R632KL_U32_OBS.len(), 54);
        assert_eq!(R632KL_U16_OBS.len(), 3);
        assert_eq!(R632KL_F32_OBS.len(), 26);
        assert_eq!(R632KL_F64_OBS.len(), 6);
        assert_eq!(R632KL_DUMPS.len(), 7);
        assert!(obs("853B5C").contains(&559));
        assert!(obs32("5CBC08").contains(&0x4132_CFDF));
        assert!(obs64("59106F").contains(&0x4030_0000_0000_0000));
        assert_eq!(obs16("5CCB4C").len(), 7);
    }

    #[test]
    fn r632kl_402400_event_gate() {
        assert_eq!(obs("853B5C"), [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(obs64("59106F"), [0x4030_0000_0000_0000; 7]);
        assert_eq!(obs64("591077"), [0x3FC9_9999_9999_999A; 7]);
        assert_eq!(obs32("5CBC08")[0], 0x4132_CFDF);
        assert_eq!(obs32("5CBC08")[5], 0);
        assert_eq!(R632KL_402400_FAR, 16.0);
        assert_eq!(R632KL_402400_NEAR, 20.0);
        assert_eq!(R632KL_402400_LOW, 0.2);
        assert_eq!(R632KL_402400_BAR.to_bits(), 0x4132_CFDF);
        close(R632KL_402400_BAR, 11.17575);
        assert_eq!(R632KL_402400_GRACE, 192);
        assert_eq!(R632KL_402400_HOLD, 320);
        assert_eq!(R632KL_402400_LEVEL, 12);
        for (n, (i, o)) in R632KL_402400_CASES.iter().enumerate() {
            assert_eq!(r632kl_402400_step(i), *o, "case {n}");
        }
        // 0.2 is the closed lower gate on f128
        let edge = R632Kl402In {
            dist: 10.0,
            f128: 0.2000001,
            ..R632KL_402400_BASE
        };
        assert_eq!(r632kl_402400_step(&edge).flag1732, 0x40);
    }

    #[test]
    fn r632kl_4f8318_argument_scan() {
        assert_eq!(obs("5BD198"), [1; 7]);
        assert_eq!(obs("5BD19C"), [0x0059_A9D5; 7]);
        assert_eq!(obs("5BD1A0"), [0; 7]);
        assert_eq!(obs("825D44"), [0; 7]);
        assert_eq!(obs("825D4C"), [0; 7]);
        assert_eq!(obs("8287A0"), [0; 7]);
        assert_eq!(R632KL_4F8318_NAMES, [("PatchRestart", 1)]);
        assert_eq!("PatchRestart".len(), 12);
        assert_eq!(r632kl_4f8318_option_id("PatchRestart"), Some(1));
        assert_eq!(r632kl_4f8318_option_id("PATCHRESTART"), Some(1));
        assert_eq!(r632kl_4f8318_option_id("PatchRestar"), None);
        for (args, want) in R632KL_4F8318_CASES {
            assert_eq!(r632kl_4f8318_scan(args), *want);
        }
    }

    #[test]
    fn r632kl_411470_close_damping() {
        assert_eq!(obs("5CCE30"), [6711652, 6708880, 0, 6711652, 6706108, 0, 0]);
        assert_eq!(obs("5CCE3C"), [6, 6, 10, 3, 2, 0, 10]);
        assert_eq!(obs32("591828"), [0x4020_0000; 7]);
        assert_eq!(obs64("591820"), [0x3FCB_BBBB_BBBB_BBBC; 7]);
        assert_eq!(obs64("591830"), [0x4018_0000_0000_0000; 7]);
        assert_eq!(obs64("591838"), [0x3FE8_0000_0000_0000; 7]);
        assert_eq!(obs32("591840"), [0x3F00_0000; 7]);
        assert_eq!(obs32("59182C"), [0x3F66_6666; 7]);
        assert_eq!(obs("5ABC8C+0"), [2; 7]);
        assert_eq!(obs("5ABC90+0"), [2; 7]);
        assert_eq!(obs("5ABC8C+32"), [2; 7]);
        assert_eq!(obs("5ABC90+32"), [2; 7]);
        assert_eq!(obs("5ABC8C+64"), [1; 7]);
        assert_eq!(obs("5ABC90+64"), [5; 7]);
        assert_eq!(obs("5ABC8C+96"), [1; 7]);
        assert_eq!(obs("5ABC90+96"), [5; 7]);
        assert_eq!(obs("5ABC8C+128"), [0; 7]);
        assert_eq!(obs("5ABC90+128"), [1; 7]);
        assert_eq!(obs("5ABC8C+160"), [0; 7]);
        assert_eq!(obs("5ABC90+160"), [4; 7]);
        close64(R632KL_411470_HALF, 0.21666666666666667);
        close(R632KL_411470_BIAS, 2.5);
        close64(R632KL_411470_BAND, 6.0);
        close64(R632KL_411470_SLOW, 0.75);
        close(R632KL_411470_FAST, 0.5);
        close(R632KL_411470_DAMP, 0.9);
        let b = R632Kl411In {
            ..R632KL_411470_BASE
        };
        assert_eq!(r632kl_411470_step(&b, 2, 2), Some(3.6));
        let cases: &[(R632Kl411In, u32, u32, Option<f32>)] = &[
            (b, 2, 2, Some(3.6)),
            (
                R632Kl411In {
                    other504_2: true,
                    ..b
                },
                2,
                5,
                Some(3.6),
            ),
            (
                R632Kl411In {
                    other504_20: true,
                    ..b
                },
                2,
                2,
                None,
            ),
            (
                R632Kl411In {
                    has_other: false,
                    ..b
                },
                2,
                2,
                None,
            ),
            (R632Kl411In { f2084_b: -4.0, ..b }, 2, 2, None),
            (
                R632Kl411In {
                    f1680: 1,
                    f1456: 0x2222,
                    ..b
                },
                2,
                2,
                None,
            ),
            (
                R632Kl411In {
                    f152_a: 20.0,
                    f152_b: 20.0,
                    ..b
                },
                2,
                2,
                None,
            ),
            (R632Kl411In { chp_v6: 100, ..b }, 2, 2, None),
            (
                R632Kl411In {
                    chp_v6: 100,
                    f2084_a: 44.0,
                    ..b
                },
                1,
                2,
                Some(88.0),
            ),
            (
                R632Kl411In {
                    chp_v6: 100,
                    f2084_a: 44.0,
                    f2052: -10.0,
                    ..b
                },
                0,
                2,
                Some(-2.0),
            ),
            (
                R632Kl411In {
                    chp_v6: 100,
                    f2084_a: 44.0,
                    ..b
                },
                2,
                2,
                Some(84.0),
            ),
            (
                R632Kl411In {
                    chp_v6: 100,
                    f2084_a: 24.0,
                    f2052: 50.0,
                    f152_a: 2.0,
                    f152_b: 3.0,
                    limit: 3,
                    ..b
                },
                2,
                4,
                Some(41.25),
            ),
            (
                R632Kl411In {
                    chp_v6: 100,
                    f2084_a: 154.0,
                    f2052: 200.0,
                    ..b
                },
                2,
                6,
                Some(81.7647),
            ),
            (b, 2, 4, Some(4.0)),
            (R632Kl411In { chp_v6: 100, ..b }, 2, 5, None),
            (
                R632Kl411In {
                    other504_2: true,
                    ..b
                },
                2,
                6,
                Some(3.6),
            ),
            (
                R632Kl411In {
                    f152_a: 0.0,
                    f152_b: 0.0,
                    ..b
                },
                2,
                2,
                Some(3.6),
            ),
        ];
        for (n, (inp, class, v9, want)) in cases.iter().enumerate() {
            match want {
                Some(w) => {
                    let got = r632kl_411470_step(inp, *class, *v9)
                        .unwrap_or_else(|| panic!("case {n}: expected write"));
                    close(got, *w);
                }
                None => assert!(
                    r632kl_411470_step(inp, *class, *v9).is_none(),
                    "case {n}: expected no write"
                ),
            }
        }
    }

    #[test]
    fn r632kl_4266b0_backfire_trigger() {
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(R632KL_4266B0_SPECIAL_IDS, [25, 26]);
        assert_eq!(R632KL_4266B0_SPECIAL_LEVEL, 64);
        assert_eq!(R632KL_4266B0_RAND_MOD, 8000);
        assert_eq!(R632KL_4266B0_RAND_CUT, 7970);
        assert_eq!(R632KL_4266B0_RAND_RANGE, 70);
        assert_eq!(R632KL_4266B0_RAND_MIN, 28);
        assert_eq!(R632KL_4266B0_PITCH_MASK, 127);
        assert_eq!(R632KL_4266B0_GATE_ON, 49152);
        assert_eq!(R632KL_4266B0_GATE_OFF, 0x3FFF);
        assert!(r632kl_4266b0_special(25, 1, 1));
        assert!(r632kl_4266b0_special(26, 3, 1));
        assert!(!r632kl_4266b0_special(26, 0, 1));
        assert!(!r632kl_4266b0_special(26, 4, 1));
        assert!(!r632kl_4266b0_special(27, 1, 1));
        assert!(!r632kl_4266b0_special(25, 1, 0));
        for &(id, want) in &[
            (119, false),
            (120, true),
            (145, true),
            (146, false),
            (454, false),
            (455, true),
            (500, true),
            (501, false),
            (569, false),
            (570, true),
            (615, true),
            (616, false),
            (669, false),
            (670, true),
            (705, true),
            (706, false),
            (809, false),
            (810, true),
            (920, true),
            (921, false),
        ] {
            assert_eq!(r632kl_4266b0_idle_band(id), want, "id {id}");
        }
        assert_eq!(r632kl_4266b0_gate(true, true), Some(49152));
        assert_eq!(r632kl_4266b0_gate(true, false), Some(16383));
        assert_eq!(r632kl_4266b0_gate(false, true), None);
        for &(id, gate, a3, zero, rng, plan) in R632KL_4266B0_PLAN_CASES {
            assert_eq!(
                r632kl_4266b0_plan(id, gate, a3, zero, rng),
                plan,
                "id {id} gate {gate} a3 {a3} zero {zero} rng {rng}"
            );
        }
    }

    #[test]
    fn r632kl_43b0e0_entity_draw() {
        assert_eq!(obs("86FA88"), [0; 7]);
        assert_eq!(obs("5E05B0"), [12, 12, 12, 12, 12, 0, 12]);
        assert_eq!(obs("64F194"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("661A60"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("86FA60"), [0; 7]);
        assert_eq!(obs("64F1A8")[0], 0x05BA_D740);
        assert_eq!(obs("5BAD770"), [0; 7]);
        assert_eq!(obs("5BAD79C"), [0; 7]);
        assert_eq!(obs64("592A0D"), [0x4010_0000_0000_0000; 7]);
        assert_eq!(obs32("592A15"), [0x4040_0000; 7]);
        assert_eq!(obs32("592A19"), [0x3F00_0000; 7]);
        assert_eq!(obs32("592A1D"), [0x40A0_0000; 7]);
        assert_eq!(obs32("592A21"), [0x4080_0000; 7]);
        assert_eq!(obs32("661E34")[0], 0x4021_CB66);
        close(f32::from_bits(obs32("661E34")[0]), 2.5280395);
        assert_eq!(obs32("661E34")[5], 0);
        let rec = f32::from_bits(obs32("661E34")[0]);
        assert!(r632kl_43b0e0_in_reach(rec as f64 + 4.0, rec));
        assert!(!r632kl_43b0e0_in_reach(rec as f64 + 4.0001, rec));
        assert!(r632kl_43b0e0_in_reach(6.5, 2.5));
        assert!(!r632kl_43b0e0_in_reach(6.5001, 2.5));
        assert!(r632kl_43b0e0_record3_gate(1, 1, true));
        assert!(!r632kl_43b0e0_record3_gate(0, 1, true));
        assert!(!r632kl_43b0e0_record3_gate(1, 0, true));
        assert!(!r632kl_43b0e0_record3_gate(1, 1, false));
        let r3 = R632Kl43Rec3 {
            base: [1.0, 2.0, 3.0],
            dir: [0.5, 0.0, 1.0],
            f56: 10.0,
            f60: 2.0,
            f64: 7.0,
        };
        let (pos, off) = r632kl_43b0e0_record3_geom(&r3);
        assert_eq!(pos, [2.0, 2.0, 5.0]);
        assert_eq!(off, [13.0, 6.0, 10.0]);
        assert!(r632kl_43b0e0_record3_near(3.0, 6.9));
        assert!(!r632kl_43b0e0_record3_near(3.0, 7.0));
        assert!(r632kl_43b0e0_record3_near(4.0, 7.9));
        assert!(!r632kl_43b0e0_record3_near(4.0, 8.0));
        assert_eq!(R632KL_43B0E0_LIST2_STRIDE, 548);
        assert_eq!(R632KL_43B0E0_REC3_STRIDE, 96);
        assert_eq!(R632KL_43B0E0_REACH, 4.0);
        close(R632KL_43B0E0_NEAR, 4.0);
        close(R632KL_43B0E0_OFF3, 3.0);
        close(R632KL_43B0E0_HALF, 0.5);
        close(R632KL_43B0E0_OFF5, 5.0);
    }

    #[test]
    fn r632kl_4f1120_instance_transform() {
        assert_eq!(obs("823C9C"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs32("5C3A30"), [0; 7]);
        assert_eq!(obs32("5C3A34"), [0; 7]);
        assert_eq!(obs32("5C3A38"), [0; 7]);
        let labels = [
            "5C3A3C", "5C3A40", "5C3A44", "5C3A48", "5C3A4C", "5C3A50", "5C3A54", "5C3A58",
            "5C3A5C",
        ];
        let want_bits = [0x3F80_0000u32, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000];
        for (i, label) in labels.iter().enumerate() {
            assert_eq!(obs32(label), [want_bits[i]; 7], "{label}");
        }
        assert_eq!(R632KL_4F1120_AUX_DWORD, 2062);
        assert_eq!(R632KL_4F1120_SLOT_COUNT, 71);
        assert_eq!(R632KL_4F1120_PTR_OFFSET, 328);
        assert_eq!(R632KL_4F1120_KEY_OFFSET, 264);
        assert!(r632kl_4f1120_slot_ok(71, 0, 1));
        assert!(r632kl_4f1120_slot_ok(71, 70, 1));
        assert!(!r632kl_4f1120_slot_ok(71, 71, 1));
        assert!(!r632kl_4f1120_slot_ok(71, -1, 1));
        assert!(!r632kl_4f1120_slot_ok(71, 0, 0));
        let v = [1.0f32, 2.0, 3.0];
        assert_eq!(
            r632kl_4f1120_apply(v, &R632KL_4F1120_IDENTITY, R632KL_4F1120_ZERO),
            v
        );
        let m = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let t = [4.0f32, 5.0, 6.0];
        assert_eq!(r632kl_4f1120_apply(v, &m, t), [34.0, 41.0, 48.0]);
        let m2 = [2.0f32, 0.0, 1.0, 0.0, 3.0, 0.0, 1.0, 0.0, 2.0];
        let t2 = [-1.0f32, 0.5, 7.0];
        assert_eq!(
            r632kl_4f1120_chain(v, &m, t, &m2, t2),
            [115.0, 123.5, 137.0]
        );
        assert_eq!(
            r632kl_4f1120_offsets(2, 0, 0, 0, 0, 0, 0),
            [8272, 8272, 8312, 8272, 8272, 8256]
        );
        assert_eq!(
            r632kl_4f1120_offsets(0, 1, 2, 3, 4, 5, 6),
            [8249, 8250, 8260, 8264, 8268, 8254]
        );
        assert_eq!(obs("823C9C")[0], 1); // 4F0580 branch in 6 of 7 dumps
        assert_eq!(obs("823C9C")[5], 0); // dialog dump takes 4F0830
        assert_eq!(obs32("5BD000").len(), 7);
    }

    #[test]
    fn r632kl_5699b0_printf_dispatch() {
        for &(c, want, widen) in R632KL_5699B0_CASES {
            assert_eq!(r632kl_5699b0_spec(c), want, "char {c:#x}");
            assert_eq!(r632kl_5699b0_widen(c), widen, "char {c:#x}");
        }
        assert_eq!(r632kl_5699b0_spec(b'%'), Some(R632Kl569Kind::Percent));
        assert_ne!(r632kl_5699b0_spec(b'd'), r632kl_5699b0_spec(b'u'));
        assert_eq!(r632kl_5699b0_result(0, 0), 0);
        assert_eq!(r632kl_5699b0_result(0, 2), -1);
        assert_eq!(r632kl_5699b0_result(3, 2), 3);
        assert_eq!(r632kl_5699b0_result(0, 1), 0);
        assert_eq!(r632kl_5699b0_result(0, 3), -1);
        assert_eq!(r632kl_5699b0_result(2, 0), 2);
        assert_eq!(r632kl_5699b0_result(-1, 2), -1);
    }

    #[test]
    fn r632kl_51d4f0_banner_quad() {
        assert_eq!(obs("7C4BE4"), [0; 7]);
        assert_eq!(obs32("59EC60"), [0x3F4C_CCCD; 7]);
        assert_eq!(obs32("59EC64"), [0x3ACC_CCCD; 7]);
        close(f32::from_bits(0x3F4C_CCCD), 0.8);
        close(f32::from_bits(0x3ACC_CCCD), 0.0015625);
        assert_eq!(R632KL_51D4F0_APPEND, "...");
        assert_eq!(R632KL_51D4F0_COLOR, 0x7F00_0000);
        close(r632kl_51d4f0_scale(3840), 4.8);
        close(r632kl_51d4f0_scale(640), 0.8);
        close(r632kl_51d4f0_scale(0), 0.0);
        let r = r632kl_51d4f0_rect(640, 480, 24, 200);
        assert_eq!(
            r,
            R632Kl51Rect {
                left: 302.0,
                right: 338.0,
                top: 40.0,
                bottom: 440.0
            }
        );
        assert_eq!(
            r632kl_51d4f0_corners(&r),
            [302.0, 40.0, 338.0, 40.0, 338.0, 440.0, 302.0, 440.0]
        );
        let r2 = r632kl_51d4f0_rect(3840, 2160, 90, 800);
        assert_eq!(
            r2,
            R632Kl51Rect {
                left: 1853.0,
                right: 1987.0,
                top: 280.0,
                bottom: 1880.0
            }
        );
        assert_eq!(r632kl_51d4f0_corners(&r2)[0], 1853.0);
        assert_eq!(r632kl_51d4f0_corners(&r2)[4], 1987.0);
    }

    #[test]
    fn r632kl_52bd50_grid_wave() {
        assert_eq!(obs("7C4CA0"), [0; 7]);
        assert_eq!(obs("853B60"), [0; 7]);
        assert_eq!(obs("853B5C"), [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(obs("853B64"), [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(obs("661A60"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("661A70"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("661A74"), [7, 7, 7, 7, 7, 0, 7]);
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs16("8264FC"), [0; 7]);
        assert!(r632kl_52bd50_parity(512, 513));
        assert!(r632kl_52bd50_parity(512, 512));
        assert!(!r632kl_52bd50_parity(512, 559));
        assert!(r632kl_52bd50_active(true, 0, 0, 559));
        assert!(!r632kl_52bd50_active(true, 4, 0, 559));
        assert!(!r632kl_52bd50_active(true, 1, 0, 559));
        assert!(!r632kl_52bd50_active(true, 3, 0, 559));
        assert!(r632kl_52bd50_active(true, 3, 1000, 559));
        assert!(r632kl_52bd50_active(false, 4, 0, 559));
        assert!(!r632kl_52bd50_active(false, 1, 0, 559));
        let normal = R632Kl52Racer {
            flag1: true,
            special20: false,
            state684: 0,
            f544: 0,
            f488: 0,
            f560: 512,
        };
        let special = R632Kl52Racer {
            special20: true,
            ..normal
        };
        let state4 = R632Kl52Racer {
            state684: 4,
            ..normal
        };
        let state1 = R632Kl52Racer {
            state684: 1,
            ..normal
        };
        let state3_old = R632Kl52Racer {
            state684: 3,
            f544: 0,
            ..normal
        };
        let state3_live = R632Kl52Racer {
            state684: 3,
            f544: 1000,
            ..normal
        };
        let extra = R632Kl52Extra {
            flag1: true,
            state684: 0,
            f544: 0,
        };
        let out = r632kl_52bd50_eval(false, 512, 559, &[], &[], false, &[]);
        assert_eq!(
            out,
            R632Kl52Out {
                ret: true,
                parity_reset: false
            }
        );
        let out = r632kl_52bd50_eval(true, 0, 559, &[], &[], false, &[]);
        assert_eq!(
            out,
            R632Kl52Out {
                ret: true,
                parity_reset: false
            }
        );
        let out = r632kl_52bd50_eval(true, 512, 513, &[], &[], false, &[]);
        assert_eq!(
            out,
            R632Kl52Out {
                ret: true,
                parity_reset: true
            }
        );
        let out = r632kl_52bd50_eval(true, 512, 559, &[normal], &[], false, &[]);
        assert_eq!(
            out,
            R632Kl52Out {
                ret: false,
                parity_reset: false
            }
        );
        let out = r632kl_52bd50_eval(true, 512, 559, &[special], &[], false, &[]);
        assert!(out.ret);
        let out = r632kl_52bd50_eval(true, 512, 559, &[special], &[extra], false, &[]);
        assert!(!out.ret);
        for r in [state4, state1, state3_old] {
            let out = r632kl_52bd50_eval(true, 512, 559, &[r], &[], false, &[]);
            assert!(out.ret, "state {}", r.state684);
        }
        let out = r632kl_52bd50_eval(true, 512, 559, &[state3_live], &[], false, &[]);
        assert!(!out.ret);
        let out = r632kl_52bd50_eval(true, 512, 559, &[normal], &[], true, &[0u32]);
        assert!(!out.ret);
        let out = r632kl_52bd50_eval(true, 512, 559, &[normal], &[], true, &[1u32]);
        assert!(out.ret);
        assert_eq!(
            r632kl_52bd50_respawn(true, 3, 512, 559, 512, true),
            Some((3, 512))
        );
        assert_eq!(r632kl_52bd50_respawn(true, 4, 512, 559, 512, true), None);
        assert_eq!(
            r632kl_52bd50_respawn(true, 0, 512, 559, 512, true),
            Some((2, -401))
        );
        assert_eq!(
            r632kl_52bd50_respawn(true, 0, 512, 559, 512, false),
            Some((0, -401))
        );
        assert_eq!(
            r632kl_52bd50_respawn(false, 4, 512, 559, 512, true),
            Some((2, -401))
        );
        assert_eq!(
            r632kl_52bd50_respawn(true, 2, 512, 559, 512, true),
            Some((2, -401))
        );
    }

    fn make_quad(v: [(f32, f32, f32, f32); 4]) -> [f32; 32] {
        let mut q = [0.0f32; 32];
        for (k, &(x, y, u, vv)) in v.iter().enumerate() {
            q[8 * k] = x;
            q[8 * k + 1] = y;
            q[8 * k + 6] = u;
            q[8 * k + 7] = vv;
        }
        q
    }

    #[test]
    fn r632kl_552cd0_quad_clip() {
        let full = R632Kl552Rect {
            xmin: 0.0,
            xmax: 100.0,
            ymin: 0.0,
            ymax: 100.0,
        };
        let right20 = R632Kl552Rect { xmax: 20.0, ..full };
        let bottom20 = R632Kl552Rect { ymax: 20.0, ..full };
        // completely inside: no attribute changes
        let mut q = make_quad([(10.0, 10.0, 1.0, 2.0); 4]);
        r632kl_552cd0_clip(&mut q, &full);
        assert_eq!(q[0], 10.0);
        assert_eq!(q[6], 1.0);
        assert_eq!(q[7], 2.0);
        assert_eq!(q[8], 10.0);
        // x0 < xmin: u0 interpolates from vertex 0..1 at xmin
        let mut q = make_quad([
            (-10.0, 20.0, 0.0, 5.0),
            (30.0, 20.0, 10.0, 6.0),
            (30.0, 60.0, 11.0, 7.0),
            (-10.0, 60.0, 12.0, 8.0),
        ]);
        r632kl_552cd0_clip(&mut q, &full);
        assert_eq!(q[0], 0.0);
        assert_eq!(q[6], 2.5);
        assert_eq!(q[8], 30.0);
        // x0 > xmax: coordinate clamp only
        let mut q = make_quad([
            (110.0, 20.0, 0.0, 5.0),
            (30.0, 20.0, 10.0, 6.0),
            (30.0, 60.0, 11.0, 7.0),
            (110.0, 60.0, 12.0, 8.0),
        ]);
        r632kl_552cd0_clip(&mut q, &full);
        assert_eq!(q[0], 100.0);
        assert_eq!(q[6], 0.0);
        // y0 < ymin: v0 interpolates against vertex 3 (q[31]/q[25])
        let mut q = make_quad([
            (20.0, -10.0, 1.0, 0.0),
            (20.0, 20.0, 2.0, 5.0),
            (60.0, 20.0, 3.0, 6.0),
            (60.0, 30.0, 4.0, 10.0),
        ]);
        r632kl_552cd0_clip(&mut q, &full);
        assert_eq!(q[1], 0.0);
        assert_eq!(q[7], 2.5);
        // x1 > xmax: u1 from vertex 0..1
        let mut q = make_quad([
            (0.0, 20.0, 0.0, 0.0),
            (40.0, 20.0, 10.0, 1.0),
            (40.0, 60.0, 11.0, 2.0),
            (0.0, 60.0, 12.0, 3.0),
        ]);
        r632kl_552cd0_clip(&mut q, &right20);
        assert_eq!(q[8], 20.0);
        assert_eq!(q[14], 5.0);
        // y1 < ymin: v1 from vertex 1..2
        let mut q = make_quad([
            (20.0, 0.0, 1.0, 0.0),
            (20.0, -10.0, 1.0, 0.0),
            (20.0, 30.0, 2.0, 10.0),
            (20.0, 30.0, 3.0, 11.0),
        ]);
        r632kl_552cd0_clip(&mut q, &full);
        assert_eq!(q[9], 0.0);
        assert_eq!(q[15], 2.5);
        // x2 > xmax: u2 from vertex 3..2
        let mut q = make_quad([
            (0.0, 20.0, 0.0, 0.0),
            (0.0, 20.0, 1.0, 1.0),
            (40.0, 20.0, 10.0, 2.0),
            (0.0, 20.0, 0.0, 3.0),
        ]);
        r632kl_552cd0_clip(&mut q, &right20);
        assert_eq!(q[16], 20.0);
        assert_eq!(q[22], 5.0);
        // y2 > ymax: v2 from vertex 1..2
        let mut q = make_quad([
            (20.0, 0.0, 1.0, 0.0),
            (20.0, 0.0, 1.0, 0.0),
            (20.0, 40.0, 2.0, 10.0),
            (20.0, 40.0, 3.0, 11.0),
        ]);
        r632kl_552cd0_clip(&mut q, &bottom20);
        assert_eq!(q[17], 20.0);
        assert_eq!(q[23], 5.0);
        // x3 < xmin: u3 from vertex 2..3
        let mut q = make_quad([
            (10.0, 20.0, 1.0, 0.0),
            (10.0, 20.0, 1.0, 0.0),
            (30.0, 20.0, 10.0, 2.0),
            (-10.0, 20.0, 0.0, 3.0),
        ]);
        r632kl_552cd0_clip(&mut q, &full);
        assert_eq!(q[24], 0.0);
        assert_eq!(q[30], 2.5);
        // y3 > ymax: v3 from vertex 0..3
        let mut q = make_quad([
            (20.0, 0.0, 1.0, 0.0),
            (20.0, 0.0, 1.0, 0.0),
            (20.0, 20.0, 2.0, 10.0),
            (20.0, 40.0, 3.0, 10.0),
        ]);
        r632kl_552cd0_clip(&mut q, &bottom20);
        assert_eq!(q[25], 20.0);
        assert_eq!(q[31], 5.0);
        // opposing sides clamp the coordinate only
        let mut q = make_quad([
            (130.0, 20.0, 1.0, 2.0),
            (30.0, 20.0, 3.0, 4.0),
            (30.0, 60.0, 5.0, 6.0),
            (130.0, 60.0, 7.0, 8.0),
        ]);
        r632kl_552cd0_clip(&mut q, &full);
        assert_eq!(q[0], 100.0);
        assert_eq!(q[1], 20.0);
        assert_eq!(q[6], 1.0);
        assert_eq!(q[7], 2.0);
        assert_eq!(q[24], 100.0);
        assert_eq!(q[25], 60.0);
        assert_eq!(q[30], 7.0);
    }

    #[test]
    fn r632kl_408c40_respawn_gate() {
        let a = obs("5B2C48");
        let b = obs("5B2C44");
        assert_eq!(
            a,
            [81753235, 83969625, 84042093, 112316563, 112377093, 1, 179530453]
        );
        assert_eq!(b, [46487, 46667, 20007, 43415, 30511, 4168396545, 59935]);
        assert_eq!(obs("7C4CA0"), [0; 7]);
        assert_eq!(obs("7C4CF0"), [0; 7]);
        assert_eq!(obs("65A9D0"), [1087, 1087, 1087, 1087, 1087, 0, 1087]);
        assert_eq!(obs("689DBC").len(), 7);
        assert_eq!(R632KL_408C40_STEP, 3);
        assert_eq!(R632KL_408C40_CAP, 1087);
        // (class1, pair index, expected hash)
        let hash_cases: &[(bool, usize, u32)] = &[
            (true, 0, 0),
            (false, 0, 0),
            (true, 1, 1),
            (false, 1, 0),
            (true, 2, 0),
            (false, 2, 0),
            (true, 3, 2),
            (false, 3, 1),
            (true, 4, 2),
            (false, 4, 1),
            (true, 5, 1),
            (false, 5, 0),
            (true, 6, 1),
            (false, 6, 0),
        ];
        for &(class1, idx, want) in hash_cases {
            assert_eq!(
                r632kl_408c40_hash(class1, a[idx], b[idx]),
                want,
                "class1 {class1} idx {idx}"
            );
            assert_eq!(r632kl_408c40_hash(class1, a[idx], b[idx]) == 0, want == 0);
        }
        for &(toggle, bit2, want) in &[
            (true, false, -3),
            (false, false, 3),
            (true, true, 3),
            (false, true, -3),
        ] {
            assert_eq!(r632kl_408c40_delta(toggle, bit2), want);
        }
        for &(pos, delta, want) in &[
            (10, 3, 13),
            (10, -3, 7),
            (1086, 3, 2),
            (1085, 3, 1),
            (2, -3, 1086),
            (0, -3, 1084),
            (1087, -3, 1084),
        ] {
            assert_eq!(
                r632kl_408c40_step(pos, R632KL_408C40_CAP, delta),
                want,
                "pos {pos} delta {delta}"
            );
        }
    }

    #[test]
    fn r632kl_410cd0_overtake_score() {
        assert_eq!(obs("7C4BF4"), [0; 7]);
        assert_eq!(obs("7C4CA0"), [0; 7]);
        assert_eq!(obs16("5CCB4C"), [0; 7]);
        assert_eq!(obs16("5CCB4E"), [0; 7]);
        assert_eq!(obs("5CCB90"), [10000, 10000, 10000, 10000, 10000, 0, 10000]);
        assert_eq!(obs("5CCB50"), [0; 7]);
        assert_eq!(obs("5CCB70"), [0; 7]);
        assert_eq!(obs("5CCEC8"), [0; 7]);
        assert_eq!(obs("5CCEF8"), [0xFFFF_FFFA, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("5CCE80"), [0; 7]);
        assert_eq!(obs("5CCEB0"), [0; 7]);
        assert_eq!(obs("5CCED4"), [0xFFFF_FFF8, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("5ABC8C+0"), [2; 7]);
        assert_eq!(obs("5ABC90+0"), [2; 7]);
        assert_eq!(obs("5ABC8C+64"), [1; 7]);
        assert_eq!(obs("5ABC90+64"), [5; 7]);
        for &(skill, want) in &[
            (0, 30),
            (1, 35),
            (2, 40),
            (3, 45),
            (4, 50),
            (5, 55),
            (6, 40),
            (99, 40),
        ] {
            assert_eq!(r632kl_410cd0_threshold(skill), want, "skill {skill}");
        }
        for &(pos, bits, want) in &[
            (true, 0, 10),
            (true, 1, 30),
            (true, 4, 10),
            (true, 0x21, 30),
            (false, 0, 1),
            (false, 1, 1),
        ] {
            assert_eq!(r632kl_410cd0_weight_a(pos, bits), want);
        }
        for &(pos, bits, want) in &[
            (true, 0, 10),
            (true, 1, 20),
            (true, 4, 100),
            (true, 8, 16),
            (true, 0xC, 100),
            (true, 9, 16),
            (false, 4, 1),
            (true, 0x14, 100),
        ] {
            assert_eq!(r632kl_410cd0_weight_b(pos, bits), want);
        }
        for &(v7, v8, bit2, is3, bit20, ccb90, w7, w8) in &[
            (10, 5, false, false, false, 10000, 20, 5),
            (10, 5, true, false, false, 10000, 50, 5),
            (10, 5, false, true, false, 10000, 110, 5),
            (10, 5, true, false, true, 10000, 25, 10),
            (100, 5, false, false, false, 25, 50, 5),
            (100, 5, true, false, false, 25, 57, 5),
            (100, 5, true, true, false, 25, 80, 5),
        ] {
            assert_eq!(
                r632kl_410cd0_adjust(v7, v8, bit2, is3, bit20, ccb90),
                (w7, w8)
            );
        }
        for &(v7, v8, bit2, skill, want) in &[
            (20, 5, false, 0, false),
            (40, 5, false, 0, true),
            (5, 40, true, 0, true),
            (5, 30, true, 0, false),
            (50, 5, false, 2, true),
            (50, 5, false, 1, true),
            (50, 5, false, 5, false),
        ] {
            assert_eq!(r632kl_410cd0_win(v7, v8, bit2, skill), want);
        }
        let base = R632Kl410In {
            bf4: 3,
            class1: true,
            f1688: 1,
            now: 559,
            f1696: 512,
            a1449_bit2: false,
            a1672_is3: false,
            a1448_bit20: false,
            ccb90: 10000,
            skill: 0,
        };
        assert_eq!(
            r632kl_410cd0_score(&base, &[(true, 0)], &[(true, 0)]),
            Some(false)
        );
        assert_eq!(
            r632kl_410cd0_score(&base, &[(true, 0)], &[(true, 4)]),
            Some(true)
        );
        assert_eq!(
            r632kl_410cd0_score(&base, &[(true, 1), (true, 0), (false, 0)], &[(true, 8)]),
            Some(false)
        );
        let bit2 = R632Kl410In {
            a1449_bit2: true,
            ..base
        };
        assert_eq!(
            r632kl_410cd0_score(&bit2, &[(true, 0)], &[(true, 4)]),
            Some(false)
        );
        assert_eq!(
            r632kl_410cd0_score(&R632Kl410In { bf4: 2, ..base }, &[], &[]),
            None
        );
        assert_eq!(
            r632kl_410cd0_score(
                &R632Kl410In {
                    class1: false,
                    ..base
                },
                &[],
                &[]
            ),
            None
        );
        assert_eq!(
            r632kl_410cd0_score(&R632Kl410In { f1688: 0, ..base }, &[], &[]),
            None
        );
        assert_eq!(
            r632kl_410cd0_score(&R632Kl410In { now: 512, ..base }, &[], &[]),
            None
        );
    }
}
