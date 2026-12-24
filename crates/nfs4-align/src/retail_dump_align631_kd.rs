//! Round 631 Batch KD -- dump-numeric alignment of 12 functions (509..515 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays bodies in `re/decompiled/all/`, the pinned
//! bytes of each function (`kit.code_pin(ea, size)`) and the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`; never raw VA indexing).
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (6147 bytes total).
//! Two decompiler gaps were corrected from the pinned bytes with capstone:
//!   * sub_405790 @ 0x405982..0x405985: `[eax+0x2A4]` receives the ST0 return of
//!     sub_547250, not the third squared distance that Hex-Rays printed (`v8`).
//!   * sub_42DBC0: the `__CFSHL__` shapes are signed `/128` and `/65536`,
//!     truncated toward zero (sar/sbb/idiv sequences).
//!
//! The const tables below hold the dumped globals/immediates the models are driven
//! by.  `R631KD_U32_OBS` / `R631KD_F32_OBS` / `R631KD_F64_OBS` record the observed
//! value in each of the seven dumps in `R631KD_DUMPS` order.  Tests are table
//! driven over those constants.

#![allow(dead_code)]

pub const R631KD_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R631KdFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R631KD_FUNCS: [R631KdFn; 12] = [
    R631KdFn {
        name: "sub_4CB610",
        ea: 0x004C_B610,
        size: 509,
        sha256: "271fb79951899b8945c8388e27bbeaab8bf6e5c81e41518c13efa78b90fcedea",
        fnv64: 0xD75A_9D4B_2601_550E,
        semantic: "texel ring: sub_4CB1B0(a1,-1200,1200,&v22,v16,v17); if ok: v25=(int)(v22*16); v26=7C8514; v27=7C8510; sub_4CA9F0(0x11,...,-1) twice; for i<16: v24=i+v25; if v24>=16 v24-=16; if 7C84A4!=0 && v24>7 swap the v14/v15 pair roles; sub_510B60(&v20,192); sub_4CA190(4x8 dwords,v27,v27,v26,v26,1)",
        test: "r631kd_4cb610_slot_ring",
    },
    R631KdFn {
        name: "sub_4AB6C0",
        ea: 0x004A_B6C0,
        size: 511,
        sha256: "0c9704e40ee7810902d0ee26a2266c0d9c97fdcab85b4c3bb946872e4c6f3f17",
        fnv64: 0xE318_1B43_B279_7726,
        semantic: "dialog row label: 8287C0&1 gate; [a1+118]==0xFF short path; buffer = a2? '  hi' : '  nm' (aNm/aHi); suffix word[a1+122]: 0/1 'ki', 2 'hs', else 'ti'; grade=102 if [a1+8]&1 else 255; argb=(grade<<24)+0xFFFFFF (66FFFFFF / FFFFFFFF); y=(dword[a1+10]>>16)-21; if [a1+118]!=0xFE: id=min(byte[a1+118],3) -> 'A%02d'; icon flag |=8 if id>2 or grade!=255; icon x=word[a1+12]+54, y=word[a1+14]-24",
        test: "r631kd_4ab6c0_label",
    },
    R631KdFn {
        name: "sub_4CA730",
        ea: 0x004C_A730,
        size: 511,
        sha256: "314060cf7e574905f0b4f77e1b8c57284ea69263987683569ebcf0746ed6ba27",
        fnv64: 0xD2BC_3362_AB9A_5AC8,
        semantic: "camera matrix builder: rows dot with (5BA2E4,5BA2E8,5BA2EC)=(0,0,1) and (5BA2D8,5BA2DC,5BA2E0)=(0,1,0); a4[1]=0; 547090/547250; *a5=v6+5995A3(0.5)+7C857C(0.22); 547070 of 7C54A8..B0 minus a4 and 5BA2D8..E0 minus a4; v27=7C8518*5995A7*0.0625(5995AB); rows scaled by 7C8518, a3 and v27; rows added; a2 added to a4[1],a4[4],a4[7]; return 1",
        test: "r631kd_4ca730_matrix",
    },
    R631KdFn {
        name: "sub_5168D0",
        ea: 0x0051_68D0,
        size: 511,
        sha256: "802a735c788339f1ee3f33dc5540f2a3a9825f053756e47bcb9f9fbf9555586f",
        fnv64: 0x60FE_3407_2E22_3434,
        semantic: "contact wait: 517490/517890 poll, 517360, dword_853568 abort; sub_4F16D0 gate; v10=9E6D54+5760 ticks; text 'Contacted %d of %d racers.' (59E79E) with hi=826566>>16 and 53B030()-v6, updates hi-1 / total-1; loop 4E9F60 until timer; success if hi==total in loop or hi>1 at timeout; 530080 + 517920; return 1",
        test: "r631kd_5168d0_contact",
    },
    R631KdFn {
        name: "sub_518550",
        ea: 0x0051_8550,
        size: 511,
        sha256: "9821cb8036c097fbe65f582571cb13d9c4746f1a23a3bff9960489ed4a403d59",
        fnv64: 0x78A0_FF45_7532_7BFE,
        semantic: "session connect init: if 853694==0 && 4FADB0(0)!=0: callbacks {518F40, 87EE40, 518D10, 0}; copy 85363C host; 825DE4(...,10) up to 2 tries while -2 -> 8535EC; if >=0 copy 'TCPwDrop', {mode=1,55,0,0,0}, 825DEC(fd,55,1,...,0x4000); ret 1 -> v23=0; else close fd and 8535EC=-20; invoke [a1+84] callback; if v23==0 853694=1",
        test: "r631kd_518550_connect",
    },
    R631KdFn {
        name: "sub_56F480",
        ea: 0x0056_F480,
        size: 511,
        sha256: "dcfe83322a03f6c0332206bce0b1fb4f1df0c40c91a3b268810b2ef80adc512d",
        fnv64: 0xE4D9_AC65_001D_D807,
        semantic: "channel ramp pack: byte table 9EAAE8[256] = i<0x7F: min(i+0x40,0x7F); i>=0x7F: clamp(i-0xC0,0,0x3F) (0..3E ramp 40..7E, 3F..7E plateau 7F, 7F..C0 zero, C1..FF ramp 01..3F); writes 8 dwords: byte0=T[a2[258+4k]], byte1=T[a2[2+4k]], byte2=T[a1[2+8k]], byte3=T[a1[6+8k]]",
        test: "r631kd_56f480_pack",
    },
    R631KdFn {
        name: "sub_54F940",
        ea: 0x0054_F940,
        size: 512,
        sha256: "63c16018a4203b82673bbeff12d60fe5817fa5ab33fd06422fb89b8819939a6a",
        fnv64: 0x10B1_0301_4A06_9D0D,
        semantic: "DirectDraw query caps -> dword_5C4374 bitfield: v13&8 -> 8; v12&8 -> 800; if (v10&1)==0 or (set 20 and v10&2==0): v10&40 -> 40, v13&4 -> 80, v11&2 -> 100, v13&#0x80 -> 400; v13&1 && v14&2 -> 200; v15&10 -> 10; query size 364 (0x16C) at vtable+44; guid 5C9690; returns 1 when *v1!=0",
        test: "r631kd_54f940_caps",
    },
    R631KdFn {
        name: "sub_42DBC0",
        ea: 0x0042_DBC0,
        size: 513,
        sha256: "eb3a649080e2c66c00dc1a449cd677a4f7db4e81905d919512d894741bdae4b3",
        fnv64: 0xD796_1045_3FA1_9CC4,
        semantic: "alpha ramp: active 5AEBF4!=0; base=10000 if 7C4BE4 else 5625; a2==1: if base/16>a5 v20=127*(base/16-a5)/(base/16); else if base>a5 v20=127*(base-a5)/base then *(a4+40)/128, clamp 0..127; s=min(|a7|/65536,40) -> 5CEFD8; if a2==1 v20=v20*s/40; v16=min(v20,127); if v16!=0 or v17==-1 -> 42CE90(v17,a2,v16,a3*a4/65536,a6); else if 5CF1F4[2*v17]!=-1 -> 42CDF0(v17)",
        test: "r631kd_42dbc0_shade",
    },
    R631KdFn {
        name: "sub_43B940",
        ea: 0x0043_B940,
        size: 513,
        sha256: "4748f015e414c6e886f774e22415bb9d4c44cf985e14afbcf3d8ee1dad0d24c1",
        fnv64: 0x4EF2_4527_2454_6B5A,
        semantic: "camera lag: gate [a1+184]!=0 && (byte[[a1+188]+8]&0x1F) not in {0,0xE}: 4E9B50 with 4 triples at [a1+140,144,148,152]; v7=4E9A50()+1.5 (dbl_592A35); [a2+4]=max([a2+4],v7)",
        test: "r631kd_43b940_gate",
    },
    R631KdFn {
        name: "sub_405790",
        ea: 0x0040_5790,
        size: 515,
        sha256: "4c59707e5738abf9a34473339f4cdb71d75be93d16871b6f40af01bba8d2350f",
        fnv64: 0xE082_FE60_3E68_7DFF,
        semantic: "nearest node on 84-byte table 64F1A4 (x at +0, z at +8), count 65A9D0: node=**[a1+664]>>16; mid=node+delta/2 wrapped; far=node+delta wrapped (signed div by 2, trunc); d^2 from a1+8 and +16; strict-min pick 0/1/2; 547250(dx,dy); [a1+676] (0x2A4) receives its ST0 result per disasm 405982/405985 (Hex-Rays printed the 3rd distance)",
        test: "r631kd_405790_nearest",
    },
    R631KdFn {
        name: "sub_4B3D20",
        ea: 0x004B_3D20,
        size: 515,
        sha256: "42ce02f2b3ea2219d6e7edf454ed8c86d11d933ca9f86368130ddb48d0dd81ef",
        fnv64: 0x00AB_612F_190F_9E34,
        semantic: "fade ramp A: x=-v15; if (int)x>1053609165: x=(x-0.4)*1.666666666; v24=1.0 if x>0.25 else x*4.0; v33=x if x>=0.25 else 0.25; v27=v33*0.8*0.7*a8; v29=v34*128*0.8 -> alpha=clamp(int,0,255); argb=(alpha<<24)|a7 premultiplied by a6 via 0xFF00FF / 0xFF00FF00 masks; sub_4B3560(x,y,z,argb,v27)",
        test: "r631kd_4b3d20_fade",
    },
    R631KdFn {
        name: "sub_4B4210",
        ea: 0x004B_4210,
        size: 515,
        sha256: "0236679898e166e60e1c454434c804ebd4faada1b51d7299ec218c99429e1165",
        fnv64: 0xA61C_B176_6558_F896,
        semantic: "fade ramp B (same body as sub_4B3D20 with 59881A..598856): x=-v15; if (int)x>1053609165: x=(x-0.4)*1.666666666; v24=1.0 if x>0.25 else x*4.0; v33=x if x>=0.25 else 0.25; v27=v33*0.8*0.7*a8; v29=v34*128*0.8 -> alpha=clamp(int,0,255); argb=(alpha<<24)|a7 premultiplied by a6; sub_4B3560(x,y,z,argb,v27)",
        test: "r631kd_4b4210_fade",
    },
];

pub const R631KD_TOTAL_BYTES: u32 = 6147;

// ---------------------------------------------------------------------------
// Dump observations (kit.load(), ranges-mapped reads only; order = R631KD_DUMPS)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R631KdU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

#[derive(Clone, Copy, Debug)]
pub struct R631KdF32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub bits: [u32; 7],
}

#[derive(Clone, Copy, Debug)]
pub struct R631KdF64Obs {
    pub label: &'static str,
    pub ea: u32,
    pub bits: [u64; 7],
}

pub const R631KD_U32_OBS: &[R631KdU32Obs] = &[
    R631KdU32Obs {
        label: "7C84A4",
        ea: 0x007C84A4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "7C8510",
        ea: 0x007C8510,
        vals: [
            0x00667573, 0x00667573, 0x00667573, 0x00667573, 0x00667573, 0x00000000, 0x00667573,
        ],
    },
    R631KdU32Obs {
        label: "7C8514",
        ea: 0x007C8514,
        vals: [
            0x00667573, 0x00667573, 0x00667573, 0x00667573, 0x00667573, 0x00000000, 0x00667573,
        ],
    },
    R631KdU32Obs {
        label: "8287C0",
        ea: 0x008287C0,
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
        ],
    },
    R631KdU32Obs {
        label: "853568",
        ea: 0x00853568,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "9E6D54",
        ea: 0x009E6D54,
        vals: [
            0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650,
        ],
    },
    R631KdU32Obs {
        label: "826566",
        ea: 0x00826566,
        vals: [
            0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000,
        ],
    },
    R631KdU32Obs {
        label: "82650C",
        ea: 0x0082650C,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KdU32Obs {
        label: "853694",
        ea: 0x00853694,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "8535E8",
        ea: 0x008535E8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "85363C",
        ea: 0x0085363C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "8535EC",
        ea: 0x008535EC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "8535F0",
        ea: 0x008535F0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "87EE40",
        ea: 0x0087EE40,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "5C3934",
        ea: 0x005C3934,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000005, 0x00000001,
        ],
    },
    R631KdU32Obs {
        label: "5C4374",
        ea: 0x005C4374,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "5C5A24",
        ea: 0x005C5A24,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "5C3A24",
        ea: 0x005C3A24,
        vals: [
            0x00B40FE0, 0x001F0FE0, 0x001F0FE0, 0x028F0FE0, 0x001F0FE0, 0x00A80FE0, 0x001F0FE0,
        ],
    },
    R631KdU32Obs {
        label: "9E94E0",
        ea: 0x009E94E0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "9E94E4",
        ea: 0x009E94E4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "9E94E8",
        ea: 0x009E94E8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "9E94EC",
        ea: 0x009E94EC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "9E94F0",
        ea: 0x009E94F0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "5C9690",
        ea: 0x005C9690,
        vals: [
            0xB3A6F3E0, 0xB3A6F3E0, 0xB3A6F3E0, 0xB3A6F3E0, 0xB3A6F3E0, 0xB3A6F3E0, 0xB3A6F3E0,
        ],
    },
    R631KdU32Obs {
        label: "5C9694",
        ea: 0x005C9694,
        vals: [
            0x11CF2B43, 0x11CF2B43, 0x11CF2B43, 0x11CF2B43, 0x11CF2B43, 0x11CF2B43, 0x11CF2B43,
        ],
    },
    R631KdU32Obs {
        label: "5C9698",
        ea: 0x005C9698,
        vals: [
            0xAA00DEA2, 0xAA00DEA2, 0xAA00DEA2, 0xAA00DEA2, 0xAA00DEA2, 0xAA00DEA2, 0xAA00DEA2,
        ],
    },
    R631KdU32Obs {
        label: "5C969C",
        ea: 0x005C969C,
        vals: [
            0x5633B900, 0x5633B900, 0x5633B900, 0x5633B900, 0x5633B900, 0x5633B900, 0x5633B900,
        ],
    },
    R631KdU32Obs {
        label: "5AEBF4",
        ea: 0x005AEBF4,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KdU32Obs {
        label: "7C4BE4",
        ea: 0x007C4BE4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "5CEFD8",
        ea: 0x005CEFD8,
        vals: [
            0x00000004, 0x00000000, 0x00000000, 0x00000012, 0x00000013, 0x00000000, 0x00000000,
        ],
    },
    R631KdU32Obs {
        label: "5CF1F4",
        ea: 0x005CF1F4,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631KdU32Obs {
        label: "5CF1FC",
        ea: 0x005CF1FC,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631KdU32Obs {
        label: "5CF204",
        ea: 0x005CF204,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631KdU32Obs {
        label: "64F1A4",
        ea: 0x0064F1A4,
        vals: [
            0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0x00000000, 0x0322702C,
        ],
    },
    R631KdU32Obs {
        label: "65A9D0",
        ea: 0x0065A9D0,
        vals: [
            0x0000043F, 0x0000043F, 0x0000043F, 0x0000043F, 0x0000043F, 0x00000000, 0x0000043F,
        ],
    },
];

pub const R631KD_F32_OBS: &[R631KdF32Obs] = &[
    R631KdF32Obs {
        label: "7C84AC",
        ea: 0x007C84AC,
        bits: [
            0xC4960000, 0xC4960000, 0xC4960000, 0xC4960000, 0xC4960000, 0x00000000, 0xC4960000,
        ],
    },
    R631KdF32Obs {
        label: "7C84B4",
        ea: 0x007C84B4,
        bits: [
            0x44960000, 0x44960000, 0x44960000, 0x44960000, 0x44960000, 0x00000000, 0x44960000,
        ],
    },
    R631KdF32Obs {
        label: "5995C7",
        ea: 0x005995C7,
        bits: [
            0x41800000, 0x41800000, 0x41800000, 0x41800000, 0x41800000, 0x41800000, 0x41800000,
        ],
    },
    R631KdF32Obs {
        label: "5BA2D8",
        ea: 0x005BA2D8,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdF32Obs {
        label: "5BA2DC",
        ea: 0x005BA2DC,
        bits: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R631KdF32Obs {
        label: "5BA2E0",
        ea: 0x005BA2E0,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdF32Obs {
        label: "5BA2E4",
        ea: 0x005BA2E4,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdF32Obs {
        label: "5BA2E8",
        ea: 0x005BA2E8,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdF32Obs {
        label: "5BA2EC",
        ea: 0x005BA2EC,
        bits: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R631KdF32Obs {
        label: "7C54A8",
        ea: 0x007C54A8,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdF32Obs {
        label: "7C54AC",
        ea: 0x007C54AC,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdF32Obs {
        label: "7C54B0",
        ea: 0x007C54B0,
        bits: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KdF32Obs {
        label: "7C8518",
        ea: 0x007C8518,
        bits: [
            0x44960000, 0x44960000, 0x44960000, 0x44960000, 0x44960000, 0x00000000, 0x44960000,
        ],
    },
    R631KdF32Obs {
        label: "5995A3",
        ea: 0x005995A3,
        bits: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R631KdF32Obs {
        label: "7C857C",
        ea: 0x007C857C,
        bits: [
            0x3E6147AE, 0x3E6147AE, 0x3E6147AE, 0x3E6147AE, 0x3E6147AE, 0x00000000, 0x3E6147AE,
        ],
    },
    R631KdF32Obs {
        label: "5995A7",
        ea: 0x005995A7,
        bits: [
            0x40C90FD0, 0x40C90FD0, 0x40C90FD0, 0x40C90FD0, 0x40C90FD0, 0x40C90FD0, 0x40C90FD0,
        ],
    },
    R631KdF32Obs {
        label: "5995AB",
        ea: 0x005995AB,
        bits: [
            0x3D800000, 0x3D800000, 0x3D800000, 0x3D800000, 0x3D800000, 0x3D800000, 0x3D800000,
        ],
    },
    R631KdF32Obs {
        label: "5987AA",
        ea: 0x005987AA,
        bits: [
            0xBECCCCCD, 0xBECCCCCD, 0xBECCCCCD, 0xBECCCCCD, 0xBECCCCCD, 0xBECCCCCD, 0xBECCCCCD,
        ],
    },
    R631KdF32Obs {
        label: "5987CA",
        ea: 0x005987CA,
        bits: [
            0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000,
        ],
    },
    R631KdF32Obs {
        label: "5987E2",
        ea: 0x005987E2,
        bits: [
            0x43000000, 0x43000000, 0x43000000, 0x43000000, 0x43000000, 0x43000000, 0x43000000,
        ],
    },
    R631KdF32Obs {
        label: "5987E6",
        ea: 0x005987E6,
        bits: [
            0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD,
        ],
    },
    R631KdF32Obs {
        label: "59881A",
        ea: 0x0059881A,
        bits: [
            0xBECCCCCD, 0xBECCCCCD, 0xBECCCCCD, 0xBECCCCCD, 0xBECCCCCD, 0xBECCCCCD, 0xBECCCCCD,
        ],
    },
    R631KdF32Obs {
        label: "59883A",
        ea: 0x0059883A,
        bits: [
            0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000,
        ],
    },
    R631KdF32Obs {
        label: "598852",
        ea: 0x00598852,
        bits: [
            0x43000000, 0x43000000, 0x43000000, 0x43000000, 0x43000000, 0x43000000, 0x43000000,
        ],
    },
    R631KdF32Obs {
        label: "598856",
        ea: 0x00598856,
        bits: [
            0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD,
        ],
    },
];

pub const R631KD_F64_OBS: &[R631KdF64Obs] = &[
    R631KdF64Obs {
        label: "592A35",
        ea: 0x00592A35,
        bits: [
            0x3FF8000000000000,
            0x3FF8000000000000,
            0x3FF8000000000000,
            0x3FF8000000000000,
            0x3FF8000000000000,
            0x3FF8000000000000,
            0x3FF8000000000000,
        ],
    },
    R631KdF64Obs {
        label: "5987B2",
        ea: 0x005987B2,
        bits: [
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
        ],
    },
    R631KdF64Obs {
        label: "5987BA",
        ea: 0x005987BA,
        bits: [
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
        ],
    },
    R631KdF64Obs {
        label: "5987C2",
        ea: 0x005987C2,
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
    R631KdF64Obs {
        label: "5987D2",
        ea: 0x005987D2,
        bits: [
            0x3FE999999999999A,
            0x3FE999999999999A,
            0x3FE999999999999A,
            0x3FE999999999999A,
            0x3FE999999999999A,
            0x3FE999999999999A,
            0x3FE999999999999A,
        ],
    },
    R631KdF64Obs {
        label: "5987DA",
        ea: 0x005987DA,
        bits: [
            0x3FE6666666666666,
            0x3FE6666666666666,
            0x3FE6666666666666,
            0x3FE6666666666666,
            0x3FE6666666666666,
            0x3FE6666666666666,
            0x3FE6666666666666,
        ],
    },
    R631KdF64Obs {
        label: "598822",
        ea: 0x00598822,
        bits: [
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
            0x3FFAAAAAAA7CDA8B,
        ],
    },
    R631KdF64Obs {
        label: "59882A",
        ea: 0x0059882A,
        bits: [
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
        ],
    },
    R631KdF64Obs {
        label: "598832",
        ea: 0x00598832,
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
    R631KdF64Obs {
        label: "598842",
        ea: 0x00598842,
        bits: [
            0x3FE999999999999A,
            0x3FE999999999999A,
            0x3FE999999999999A,
            0x3FE999999999999A,
            0x3FE999999999999A,
            0x3FE999999999999A,
            0x3FE999999999999A,
        ],
    },
    R631KdF64Obs {
        label: "59884A",
        ea: 0x0059884A,
        bits: [
            0x3FE6666666666666,
            0x3FE6666666666666,
            0x3FE6666666666666,
            0x3FE6666666666666,
            0x3FE6666666666666,
            0x3FE6666666666666,
            0x3FE6666666666666,
        ],
    },
];

// ---------------------------------------------------------------------------
// sub_4CB610: 16-slot rotation ring fed by the -1200..1200 texel sweep
// ---------------------------------------------------------------------------

pub const R631KD_4CB610_RING: i32 = 16;
pub const R631KD_4CB610_ALLOC: u32 = 192;

/// `v25 = (int)(v22 * flt_5995C7)`, `flt_5995C7 = 16.0` (0x41800000).
pub fn r631kd_4cb610_bias(v22: f32) -> i32 {
    (v22 * 16.0f32) as i32
}

/// `v24 = i + v25; if v24 >= 16 v24 -= 16;` then the `7C84A4 && v24 > 7` role swap.
pub fn r631kd_4cb610_slot(i: i32, bias: i32, flag: bool) -> (i32, bool) {
    let mut slot = i + bias;
    if slot >= R631KD_4CB610_RING {
        slot -= R631KD_4CB610_RING;
    }
    (slot, flag && slot > 7)
}

pub const R631KD_4CB610_BIAS_CASES: &[(f32, i32)] = &[
    (0.0, 0),
    (0.5, 8),
    (0.999, 15),
    (1.0, 16),
    (-0.4, -6),
    (0.25, 4),
];

pub const R631KD_4CB610_CASES: &[(i32, i32, bool, i32, bool)] = &[
    (0, 0, false, 0, false),
    (15, 0, false, 15, false),
    (15, 1, false, 0, false),
    (10, 7, true, 1, false),
    (14, 7, true, 5, false),
    (7, 0, true, 7, false),
    (8, 0, true, 8, true),
    (0, 15, true, 15, true),
    (1, 15, false, 0, false),
    (14, 15, true, 13, true),
];

// ---------------------------------------------------------------------------
// sub_4AB6C0: dialog-row label / grade / icon placement
// ---------------------------------------------------------------------------

pub const R631KD_4AB6C0_NM: &[u8] = b"  nm\0";
pub const R631KD_4AB6C0_HI: &[u8] = b"  hi\0";
pub const R631KD_4AB6C0_ANUM: &[u8] = b"A%02d\0";
pub const R631KD_4AB6C0_NM_EA: u32 = 0x0059_82AF;
pub const R631KD_4AB6C0_HI_EA: u32 = 0x0059_82B4;
pub const R631KD_4AB6C0_ANUM_EA: u32 = 0x0059_3C29;

pub fn r631kd_4ab6c0_suffix(tier: u16) -> &'static [u8; 2] {
    match tier {
        0 | 1 => b"ki",
        2 => b"hs",
        _ => b"ti",
    }
}

/// `v10 = 255; if [a1+8]&1 { v10 = 102 }`, `argb = (v10<<24) + 0xFFFFFF`.
pub fn r631kd_4ab6c0_texel(active: bool) -> u32 {
    let grade: u32 = if active { 102 } else { 255 };
    (grade << 24) + 0x00FF_FFFF
}

/// `min(byte[a1+118], 3)` formatted with `A%02d`.
pub fn r631kd_4ab6c0_anim_id(v: u8) -> u32 {
    u32::from(v.min(3))
}

/// `if byte[a1+118] > 2 || grade != 255 { icon flags |= 8 }`.
pub fn r631kd_4ab6c0_icon_visible(v: u8, active: bool) -> bool {
    v > 2 || active
}

/// `word[a1+12]+54`, `word[a1+14]-24` (16-bit writes).
pub fn r631kd_4ab6c0_icon_xy(x: u16, y: u16) -> (u16, u16) {
    (x.wrapping_add(54), y.wrapping_sub(24))
}

pub const R631KD_4AB6C0_SUFFIX_CASES: &[(u16, &[u8; 2])] = &[
    (0, b"ki"),
    (1, b"ki"),
    (2, b"hs"),
    (3, b"ti"),
    (0xFFFF, b"ti"),
];

pub const R631KD_4AB6C0_ICON_CASES: &[(u8, bool, bool)] = &[
    (0, false, false),
    (1, false, false),
    (2, false, false),
    (3, false, true),
    (3, true, true),
    (1, true, true),
    (0, true, true),
];

pub const R631KD_4AB6C0_XY_CASES: &[(u16, u16, u16, u16)] = &[
    (0, 40, 54, 16),
    (100, 24, 154, 0),
    (0, 0, 54, 0xFFE8),
    (0xFFFF, 0xFFFF, 53, 0xFFE7),
];

// ---------------------------------------------------------------------------
// sub_4CA730: camera matrix scaling + pitch bias (dumped basis / constants)
// ---------------------------------------------------------------------------

/// `v27 = flt_7C8518 * flt_5995A7 * flt_5995AB` (turn * tau * 1/16).
pub fn r631kd_4ca730_v27(turn: f32, tau: f32, eighth: f32) -> f32 {
    turn * tau * eighth
}

/// `*a5 = v6 + flt_5995A3 + flt_7C857C` (v6 + 0.5 + 0.22).
pub fn r631kd_4ca730_heading(v6: f32, base: f32, extra: f32) -> f32 {
    v6 + base + extra
}

pub fn r631kd_4ca730_scale3(p: [f32; 3], turn: f32) -> [f32; 3] {
    [p[0] * turn, p[1] * turn, p[2] * turn]
}

/// The three matrix rows get `a2` added to their y column (indices 1, 4, 7).
pub fn r631kd_4ca730_shift_y(mut m: [f32; 9], dy: f32) -> [f32; 9] {
    m[1] += dy;
    m[4] += dy;
    m[7] += dy;
    m
}

pub const R631KD_4CA730_TURN_CASES: &[(f32, u32)] = &[
    (1200.0, 0x43EB_9E88),
    (0.0, 0x0000_0000),
    (600.0, 0x436B_9E88),
];

pub const R631KD_4CA730_HEADING_CASES: &[(f32, f32, f32, u32)] = &[
    (0.0, 0.5, 0.22, 0x3F38_51EC),
    (0.1, 0.5, 0.22, 0x3F51_EB86),
    (-0.1, 0.5, 0.22, 0x3F1E_B852),
    (3.0, 0.5, 0.22, 0x406E_147B),
];

pub const R631KD_4CA730_SCALE_CASES: &[([f32; 3], f32, [f32; 3])] = &[
    ([1.0, 2.0, 3.0], 1200.0, [1200.0, 2400.0, 3600.0]),
    ([-1.0, 0.5, 0.25], 1200.0, [-1200.0, 600.0, 300.0]),
    ([1.0, 2.0, 3.0], 0.0, [0.0, 0.0, 0.0]),
];

// ---------------------------------------------------------------------------
// sub_5168D0: contact progress wait (5760-tick window, hi word of 826566)
// ---------------------------------------------------------------------------

pub const R631KD_5168D0_SPAN: u32 = 5760;
pub const R631KD_5168D0_FMT_EA: u32 = 0x0059_E79E;
pub const R631KD_5168D0_FMT: &[u8] = b"Contacted %d of %d racers.\0";

/// The timeout check is `dword_9E6D54 < dword_9E6D54 + 5760`; `826566 >> 16`
/// is the contacted counter and `53B030()` the racer total.
pub fn r631kd_5168d0_progress(start: u32, hi: u32, racers: u32) -> (u32, bool, u32, u32) {
    let end = start.wrapping_add(R631KD_5168D0_SPAN);
    // LABEL_21 inside the loop when v8 == v11; otherwise after timeout if hi > 1.
    let success = hi == racers || hi > 1;
    (end, success, hi.saturating_sub(1), racers.saturating_sub(1))
}

pub fn r631kd_5168d0_line(n: u32, d: u32) -> String {
    format!("Contacted {} of {} racers.", n, d)
}

pub const R631KD_5168D0_CASES: &[(u32, u32, u32, u32, bool, u32, u32)] = &[
    (0x0FE2, 1, 8, 0x2662, false, 0, 7),
    (0x0FE2, 1, 1, 0x2662, true, 0, 0),
    (0x11AF, 4, 4, 0x282F, true, 3, 3),
    (0x11AF, 2, 8, 0x282F, true, 1, 7),
    (0x1650, 1, 2, 0x2CD0, false, 0, 1),
];

// ---------------------------------------------------------------------------
// sub_518550: session connect state machine
// ---------------------------------------------------------------------------

pub const R631KD_518550_HOST: &[u8] = b"TCPwDrop\0";
pub const R631KD_518550_HOST_EA: u32 = 0x0059_EA06;
pub const R631KD_518550_PORT: u32 = 55;
pub const R631KD_518550_FLAGS: u32 = 0x4000;
pub const R631KD_518550_TRIES: u32 = 2;
pub const R631KD_518550_ENTRY_COUNT: u32 = 10;
pub const R631KD_518550_PENDING: i32 = -2;
pub const R631KD_518550_ERROR: i32 = -20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R631KdConnect {
    Already,
    NoHost,
    ProbeFailed(i32),
    LinkError,
    Linked,
}

/// Outcome of `if 853694==0 { if 4FADB0(0)!=0 { ... } }`.
/// `probe` is the last value stored in `dword_8535EC`; `connect_ret` the
/// return of `825DEC(..., 0x4000)` (1 is remapped to success/v23==0).
pub fn r631kd_518550_outcome(
    already: bool,
    host_ok: bool,
    probe: i32,
    connect_ret: i32,
) -> R631KdConnect {
    if already {
        return R631KdConnect::Already;
    }
    if !host_ok {
        return R631KdConnect::NoHost;
    }
    if probe < 0 {
        return R631KdConnect::ProbeFailed(probe);
    }
    if connect_ret == 1 {
        R631KdConnect::Linked
    } else {
        R631KdConnect::LinkError
    }
}

pub const R631KD_518550_CASES: &[(bool, bool, i32, i32, R631KdConnect)] = &[
    (true, true, 0, 1, R631KdConnect::Already),
    (false, false, -5, 0, R631KdConnect::NoHost),
    (false, true, -2, 0, R631KdConnect::ProbeFailed(-2)),
    (false, true, -5, 0, R631KdConnect::ProbeFailed(-5)),
    (false, true, 0, 1, R631KdConnect::Linked),
    (false, true, 3, 1, R631KdConnect::Linked),
    (false, true, 0, 0, R631KdConnect::LinkError),
    (false, true, 0, -1, R631KdConnect::LinkError),
    (false, true, 7, 1, R631KdConnect::Linked),
];

// ---------------------------------------------------------------------------
// sub_56F480: 9EAAE8 channel ramp + 8-dword pack
// ---------------------------------------------------------------------------

/// `byte_9EAAE8[i]` reconstructed from the decompiled arithmetic and checked
/// against the dumped anchors below.
pub const fn r631kd_56_entry(i: u8) -> u8 {
    let v = i as i32;
    if v < 0x7F {
        let s = v + 0x40;
        if s > 0x7F {
            0x7F
        } else {
            s as u8
        }
    } else {
        let s = v - 0xC0;
        if s < 0 {
            0
        } else if s > 0x3F {
            0x3F
        } else {
            s as u8
        }
    }
}

const fn r631kd_56_build() -> [u8; 256] {
    let mut t = [0u8; 256];
    let mut i = 0usize;
    while i < 256 {
        t[i] = r631kd_56_entry(i as u8);
        i += 1;
    }
    t
}

pub const R631KD_56_TABLE: [u8; 256] = r631kd_56_build();

/// Anchors read from the dumped 9EAAE8 table (7/7 dumps identical).
pub const R631KD_56_ANCHORS: &[(u8, u8)] = &[
    (0x00, 0x40),
    (0x10, 0x50),
    (0x3F, 0x7F),
    (0x40, 0x7F),
    (0x7E, 0x7F),
    (0x7F, 0x00),
    (0x80, 0x00),
    (0xC0, 0x00),
    (0xC1, 0x01),
    (0xF0, 0x30),
    (0xFF, 0x3F),
];

/// Writes `a3[0..8]`: for lane `k`, byte0 = T[a2[258+4k]], byte1 = T[a2[2+4k]],
/// byte2 = T[a1[2+8k]], byte3 = T[a1[6+8k]].  Returns 0.
pub fn r631kd_56_pack(a1: &[u8], a2: &[u8], table: &[u8; 256]) -> [u32; 8] {
    let mut out = [0u32; 8];
    for k in 0..8 {
        let b0 = u32::from(table[a2[258 + 4 * k] as usize]);
        let b1 = u32::from(table[a2[2 + 4 * k] as usize]);
        let b2 = u32::from(table[a1[2 + 8 * k] as usize]);
        let b3 = u32::from(table[a1[6 + 8 * k] as usize]);
        out[k] = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
    }
    out
}

// ---------------------------------------------------------------------------
// sub_54F940: DirectDraw caps query -> 5C4374 capability flags
// ---------------------------------------------------------------------------

pub const R631KD_54F940_QUERY_SIZE: u32 = 364;
pub const R631KD_54F940_VTBL_OFFSET: u32 = 44;

pub fn r631kd_54f940_flags(v10: u8, v11: u8, v12: u8, v13: u8, v14: u8, v15: u8) -> u32 {
    let mut d = 0u32;
    if v13 & 8 != 0 {
        d = 8;
    }
    if v12 & 8 != 0 {
        d |= 8 << 8;
    }
    // `(v10 & 1) == 0 || (d |= 0x20, (v10 & 2) == 0)`
    if v10 & 1 == 0 {
        // short-circuit: 0x20 is NOT set
        if v10 & 0x40 != 0 {
            d |= 0x40;
        }
        if v13 & 4 != 0 {
            d |= 0x80;
        }
        if v11 & 2 != 0 {
            d |= 0x100;
        }
        if v13 & 0x80 != 0 {
            d |= 0x400;
        }
    } else {
        d |= 0x20;
        if v10 & 2 == 0 {
            if v10 & 0x40 != 0 {
                d |= 0x40;
            }
            if v13 & 4 != 0 {
                d |= 0x80;
            }
            if v11 & 2 != 0 {
                d |= 0x100;
            }
            if v13 & 0x80 != 0 {
                d |= 0x400;
            }
        }
    }
    if v13 & 1 != 0 && v14 & 2 != 0 {
        d |= 0x200;
    }
    if v15 & 0x10 != 0 {
        d |= 0x10;
    }
    d
}

pub const R631KD_54F940_FLAG_CASES: &[(u8, u8, u8, u8, u8, u8, u32)] = &[
    (0, 0, 0, 0, 0, 0, 0x000),
    (0, 0, 8, 0, 0, 0, 0x800),
    (0, 0, 0, 8, 0, 0, 0x008),
    (0, 0, 8, 8, 0, 0, 0x808),
    (0x40, 0, 0, 0, 0, 0, 0x040),
    (0x03, 0, 0, 0, 0, 0, 0x020),
    (0x41, 0, 0, 0, 0, 0, 0x060),
    (1, 0, 0, 0, 0, 0, 0x020),
    (2, 0, 0, 0, 0, 0, 0x000),
    (0, 2, 0, 0, 0, 0, 0x100),
    (0, 0, 0, 4, 0, 0, 0x080),
    (0, 0, 0, 0x80, 0, 0, 0x400),
    (0, 0, 0, 1, 2, 0, 0x200),
    (0, 0, 0, 1, 0, 0, 0x000),
    (0, 0, 0, 0, 0, 0x10, 0x010),
    (0x40, 2, 8, 0x84, 0, 0x10, 0xDD0),
    (0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xA38),
];

// ---------------------------------------------------------------------------
// sub_42DBC0: distance-based alpha ramp (5625 / 10000 base)
// ---------------------------------------------------------------------------

pub const R631KD_42DBC0_BASE_STD: i64 = 5625;
pub const R631KD_42DBC0_BASE_WIDE: i64 = 10000;

/// Returns `(v16, dword_5CEFD8, alpha_arg)` where `alpha_arg = a3*a4/65536`
/// truncated toward zero.  `wide` selects the 10000 base (`dword_7C4BE4 != 0`).
pub fn r631kd_42dbc0_model(
    a2: i32,
    a3: i64,
    a4: i64,
    a5: i64,
    a7: i64,
    wide: bool,
) -> (i32, i64, i64) {
    let base = if wide {
        R631KD_42DBC0_BASE_WIDE
    } else {
        R631KD_42DBC0_BASE_STD
    };
    let mut v20: i64 = 0;
    if a2 == 1 {
        let bh = base / 16;
        if bh > a5 {
            v20 = (127 * (bh - a5) / bh).clamp(0, 127);
        }
    } else if base > a5 {
        let v21 = 127 * (base - a5) / base;
        let v22 = v21 * (a4 + 40) / 128;
        v20 = v22.clamp(0, 127);
    }
    let s = (a7.abs() / 65536).min(40);
    if a2 == 1 {
        v20 = v20 * s / 40;
    }
    let v16 = v20.min(127) as i32;
    (v16, s, a3 * a4 / 65536)
}

pub const R631KD_42DBC0_CASES: &[(i32, i64, i64, i64, i64, bool, i32, i64, i64)] = &[
    (0, 100_000, 40, 0, 40 << 16, false, 79, 40, 61),
    (0, 100_000, 40, 5625, 40 << 16, false, 0, 40, 61),
    (0, 100_000, 40, 6000, 0, false, 0, 0, 61),
    (0, 100_000, 40, 2812, 20 << 16, false, 39, 20, 61),
    (1, 100_000, 40, 0, 40 << 16, false, 127, 40, 61),
    (1, 100_000, 40, 0, 20 << 16, false, 63, 20, 61),
    (1, 100_000, 40, 0, 0, false, 0, 0, 61),
    (1, 100_000, 40, 350, 40 << 16, false, 0, 40, 61),
    (0, 100_000, 40, 0, 40 << 16, true, 79, 40, 61),
    (2, 64000, 100, 1000, 30 << 16, false, 113, 30, 97),
    (0, -100_000, 40, 100, -30 << 16, false, 77, 30, -61),
    (1, 65536, 3, 100, 60000, true, 0, 0, 3),
];

// ---------------------------------------------------------------------------
// sub_43B940: camera-lag gate + max(a2[1], 4E9A50() + 1.5)
// ---------------------------------------------------------------------------

pub fn r631kd_43b940_gate_ok(has_obj: bool, flag: u8) -> bool {
    let low = flag & 0x1F;
    has_obj && low != 0 && low != 0x0E
}

pub fn r631kd_43b940_layer(cur: f32, base: f32) -> f32 {
    cur.max(base + 1.5f32)
}

pub const R631KD_43B940_GATE_CASES: &[(bool, u8, bool)] = &[
    (false, 0, false),
    (false, 1, false),
    (true, 0, false),
    (true, 0x0E, false),
    (true, 0x0A, true),
    (true, 1, true),
    (true, 0x1F, true),
    (true, 0xE0, false),
    (true, 0xEF, true),
];

pub const R631KD_43B940_LAYER_CASES: &[(f32, f32, f32)] = &[
    (0.0, 0.0, 1.5),
    (2.0, 0.0, 2.0),
    (1.5, 0.0, 1.5),
    (1.4999, 0.0, 1.5),
    (-1.0, 0.5, 2.0),
    (0.75, 0.5, 2.0),
    (3.25, 0.5, 3.25),
];

// ---------------------------------------------------------------------------
// sub_405790: nearest of three 84-byte node rows (64F1A4), count 65A9D0
// ---------------------------------------------------------------------------

pub const R631KD_405790_STRIDE: u32 = 84;
pub const R631KD_405790_STORE_OFFSET: u32 = 0x2A4;

/// `node + delta` wrapped once into `0..n`: negative delta adds `n` if under 0,
/// non-negative delta subtracts `n` if at/over `n`.
pub fn r631kd_405790_wrap(node: i32, delta: i32, n: i32) -> i32 {
    let mut v = node + delta;
    if delta < 0 {
        if v < 0 {
            v += n;
        }
    } else if v >= n {
        v -= n;
    }
    v
}

/// Candidate indices: `[node, wrap(node, delta/2), wrap(node, delta)]`
/// (`delta/2` is a signed truncating division, per the `sar edx,0x1f / sub / sar 1`
/// sequence at 0x405822..0x405829).
pub fn r631kd_405790_candidates(node: i32, delta: i32, n: i32) -> [i32; 3] {
    [
        node,
        r631kd_405790_wrap(node, delta / 2, n),
        r631kd_405790_wrap(node, delta, n),
    ]
}

/// Strict `<` in candidate order 1 then 2 (0 is the incumbent).
pub fn r631kd_405790_pick(d: [f32; 3]) -> usize {
    let mut best = d[0];
    let mut which = 0usize;
    if d[1] < best {
        best = d[1];
        which = 1;
    }
    if d[2] < best {
        which = 2;
    }
    which
}

pub const R631KD_405790_WRAP_CASES: &[(i32, i32, i32, i32)] = &[
    (100, 10, 1024, 110),
    (1019, 10, 1024, 5),
    (3, -10, 1024, 1017),
    (20, -10, 1024, 10),
    (0, 0, 1024, 0),
    (1023, 0, 1024, 1023),
    (0, 1024, 1024, 0),
];

pub const R631KD_405790_CAND_CASES: &[(i32, i32, i32, [i32; 3])] = &[
    (100, 10, 1024, [100, 105, 110]),
    (1019, 10, 1024, [1019, 0, 5]),
    (3, -10, 1024, [3, 1022, 1017]),
    (20, -10, 1024, [20, 15, 10]),
    (100, 3, 1024, [100, 101, 103]),
    (0, -1, 1024, [0, 0, 1023]),
];

pub const R631KD_405790_NEAREST_CASES: &[([f32; 3], usize)] = &[
    ([1.0, 2.0, 3.0], 0),
    ([2.0, 1.0, 3.0], 1),
    ([2.0, 3.0, 1.0], 2),
    ([1.0, 1.0, 0.5], 2),
    ([1.0, 1.0, 1.0], 0),
    ([0.0, 0.0, 0.0], 0),
];

// ---------------------------------------------------------------------------
// sub_4B3D20 / sub_4B4210: identical fade ramps with two constant blocks
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R631KdFadeConsts {
    pub bias_bits: u32,
    pub gain_bits: u64,
    pub cutoff_bits: u64,
    pub slope_bits: u64,
    pub floor_bits: u32,
    pub fade_a_bits: u64,
    pub fade_b_bits: u64,
    pub alpha_a_bits: u32,
    pub alpha_b_bits: u32,
}

pub const R631KD_4B3D20_FADE: R631KdFadeConsts = R631KdFadeConsts {
    bias_bits: 0xBECC_CCCD,
    gain_bits: 0x3FFA_AAAA_AA7C_DA8B,
    cutoff_bits: 0x3FD0_0000_0000_0000,
    slope_bits: 0x4010_0000_0000_0000,
    floor_bits: 0x3E80_0000,
    fade_a_bits: 0x3FE9_9999_9999_999A,
    fade_b_bits: 0x3FE6_6666_6666_6666,
    alpha_a_bits: 0x4300_0000,
    alpha_b_bits: 0x3F4C_CCCD,
};

pub const R631KD_4B4210_FADE: R631KdFadeConsts = R631KdFadeConsts {
    bias_bits: 0xBECC_CCCD,
    gain_bits: 0x3FFA_AAAA_AA7C_DA8B,
    cutoff_bits: 0x3FD0_0000_0000_0000,
    slope_bits: 0x4010_0000_0000_0000,
    floor_bits: 0x3E80_0000,
    fade_a_bits: 0x3FE9_9999_9999_999A,
    fade_b_bits: 0x3FE6_6666_6666_6666,
    alpha_a_bits: 0x4300_0000,
    alpha_b_bits: 0x3F4C_CCCD,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R631KdFadeOut {
    pub colour: u32,
    pub fade: f32,
}

/// The guard compares the raw integer bits of `-v15` against 1053609165
/// (0x3ECCCCCD, f32 0.4; positive float bits order like signed ints).
/// Each intermediate `*(float *)&v32 = ...` store rounds back to f32.
pub fn r631kd_fade_model(
    v15: f32,
    a6: u8,
    a7: u32,
    a8: f32,
    c: &R631KdFadeConsts,
) -> Option<R631KdFadeOut> {
    let x = -v15;
    if (x.to_bits() as i32) <= 1_053_609_165 {
        return None;
    }
    let x = ((x + f32::from_bits(c.bias_bits)) as f64 * f64::from_bits(c.gain_bits)) as f32;
    let xd = x as f64;
    let v24 = if xd > f64::from_bits(c.cutoff_bits) {
        1.0f64
    } else {
        xd * f64::from_bits(c.slope_bits)
    };
    let v34 = v24 as f32;
    let floor = f32::from_bits(c.floor_bits);
    let v33 = if xd >= floor as f64 { x } else { floor };
    let fade =
        (v33 as f64 * f64::from_bits(c.fade_a_bits) * f64::from_bits(c.fade_b_bits) * a8 as f64)
            as f32;
    let v29 = v34 * f32::from_bits(c.alpha_a_bits) * f32::from_bits(c.alpha_b_bits);
    let alpha = (v29 as i32).clamp(0, 255) as u32;
    let base = (alpha << 24) | a7;
    let k = a6 as u64;
    let lo = ((k * (base as u64 & 0xFF00FF)) >> 8) & 0xFF00FF;
    let hi = (k * ((base as u64 & 0xFF00FF00) >> 8)) & 0xFF00FF00;
    Some(R631KdFadeOut {
        colour: (lo | hi) as u32,
        fade,
    })
}

/// `(v15, a6, a7, a8, expected (colour bits, fade bits) or None)`.
pub const R631KD_FADE_CASES: &[(f32, u8, u32, f32, Option<(u32, u32)>)] = &[
    (0.0, 255, 0x00FF_8040, 1.0, None),
    (-0.4, 255, 0x00FF_8040, 1.0, None),
    (
        -0.41,
        255,
        0x00FF_8040,
        1.0,
        Some((0x05FE_7F3F, 0x3E0F_5C29)),
    ),
    (
        -0.41,
        128,
        0x00FF_8040,
        0.5,
        Some((0x037F_4020, 0x3D8F_5C29)),
    ),
    (
        -0.43,
        255,
        0x00FF_8040,
        1.0,
        Some((0x13FE_7F3F, 0x3E0F_5C29)),
    ),
    (
        -0.5,
        255,
        0x00FF_8040,
        1.0,
        Some((0x43FE_7F3F, 0x3E0F_5C29)),
    ),
    (
        -0.6,
        255,
        0x00FF_8040,
        1.0,
        Some((0x65FE_7F3F, 0x3E3F_258D)),
    ),
    (
        -1.0,
        255,
        0x00FF_8040,
        1.0,
        Some((0x65FE_7F3F, 0x3F0F_5C29)),
    ),
    (
        -10.0,
        128,
        0x00FF_8040,
        0.5,
        Some((0x337F_4020, 0x408F_5C29)),
    ),
    (-0.5, 0, 0x00FF_FFFF, 1.0, Some((0x0000_0000, 0x3E0F_5C29))),
];

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn find_u32(label: &str) -> [u32; 7] {
        R631KD_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u32 obs {}", label))
            .vals
    }

    fn find_f32(label: &str) -> [u32; 7] {
        R631KD_F32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing f32 obs {}", label))
            .bits
    }

    fn find_f64(label: &str) -> [u64; 7] {
        R631KD_F64_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing f64 obs {}", label))
            .bits
    }

    fn f32v(label: &str) -> f32 {
        f32::from_bits(find_f32(label)[0])
    }

    fn f64v(label: &str) -> f64 {
        f64::from_bits(find_f64(label)[0])
    }

    #[test]
    fn r631kd_code_pins_total() {
        assert_eq!(R631KD_FUNCS.len(), 12);
        assert_eq!(R631KD_DUMPS.len(), 7);
        let mut total = 0u32;
        let mut shas = std::collections::BTreeSet::new();
        let mut names = std::collections::BTreeSet::new();
        let mut tests = std::collections::BTreeSet::new();
        for f in R631KD_FUNCS.iter() {
            assert!(f.size >= 509 && f.size <= 515);
            assert!(f.test.starts_with("r631kd_"));
            assert_eq!(f.sha256.len(), 64);
            assert!(shas.insert(f.sha256));
            assert!(names.insert(f.name));
            assert!(tests.insert(f.test));
            assert_ne!(f.fnv64, 0);
            total += u32::from(f.size);
        }
        assert_eq!(total, R631KD_TOTAL_BYTES);
        assert_eq!(R631KD_TOTAL_BYTES, 6147);
        let sizes: Vec<u16> = R631KD_FUNCS.iter().map(|f| f.size).collect();
        assert_eq!(
            sizes,
            vec![509, 511, 511, 511, 511, 511, 512, 513, 513, 515, 515, 515]
        );
        assert_eq!(R631KD_FUNCS[0].ea, 0x004C_B610);
        assert_eq!(
            R631KD_FUNCS[0].sha256,
            "271fb79951899b8945c8388e27bbeaab8bf6e5c81e41518c13efa78b90fcedea"
        );
        assert_eq!(R631KD_FUNCS[0].fnv64, 0xD75A_9D4B_2601_550E);
        assert_eq!(R631KD_FUNCS[11].ea, 0x004B_4210);
        assert_eq!(
            R631KD_FUNCS[11].sha256,
            "0236679898e166e60e1c454434c804ebd4faada1b51d7299ec218c99429e1165"
        );
        assert_eq!(R631KD_FUNCS[11].fnv64, 0xA61C_B176_6558_F896);
        let mut labels = std::collections::BTreeSet::new();
        for o in R631KD_U32_OBS {
            assert!(labels.insert(o.label), "dup obs {}", o.label);
            assert_eq!(o.vals.len(), 7);
        }
        for o in R631KD_F32_OBS {
            assert!(labels.insert(o.label), "dup obs {}", o.label);
            assert_eq!(o.bits.len(), 7);
        }
        for o in R631KD_F64_OBS {
            assert!(labels.insert(o.label), "dup obs {}", o.label);
            assert_eq!(o.bits.len(), 7);
        }
    }

    #[test]
    fn r631kd_4cb610_slot_ring() {
        assert_eq!(find_u32("7C84A4"), [0; 7]);
        assert_eq!(
            find_u32("7C8510"),
            [
                0x0066_7573,
                0x0066_7573,
                0x0066_7573,
                0x0066_7573,
                0x0066_7573,
                0,
                0x0066_7573
            ]
        );
        assert_eq!(find_u32("7C8514"), find_u32("7C8510"));
        assert_eq!(find_f32("5995C7"), [0x4180_0000; 7]);
        assert_eq!(
            find_f32("7C84AC"),
            [
                0xC496_0000,
                0xC496_0000,
                0xC496_0000,
                0xC496_0000,
                0xC496_0000,
                0,
                0xC496_0000
            ]
        );
        assert_eq!(
            find_f32("7C84B4"),
            [
                0x4496_0000,
                0x4496_0000,
                0x4496_0000,
                0x4496_0000,
                0x4496_0000,
                0,
                0x4496_0000
            ]
        );
        assert_eq!(f32v("7C84AC"), -1200.0);
        assert_eq!(f32v("7C84B4"), 1200.0);
        assert_eq!(f32v("5995C7"), 16.0);
        assert_eq!(R631KD_4CB610_RING, 16);
        assert_eq!(R631KD_4CB610_ALLOC, 192);
        for &(v22, want) in R631KD_4CB610_BIAS_CASES {
            assert_eq!(r631kd_4cb610_bias(v22), want, "v22 {v22}");
        }
        for &(i, bias, flag, want_slot, want_swap) in R631KD_4CB610_CASES {
            assert_eq!(
                r631kd_4cb610_slot(i, bias, flag),
                (want_slot, want_swap),
                "i {i} bias {bias} flag {flag}"
            );
        }
    }

    #[test]
    fn r631kd_4ab6c0_label() {
        assert_eq!(find_u32("8287C0"), [8; 7]);
        assert_eq!(R631KD_4AB6C0_NM, b"  nm\0");
        assert_eq!(R631KD_4AB6C0_HI, b"  hi\0");
        assert_eq!(R631KD_4AB6C0_ANUM, b"A%02d\0");
        for &(tier, want) in R631KD_4AB6C0_SUFFIX_CASES {
            assert_eq!(r631kd_4ab6c0_suffix(tier), want, "tier {tier}");
        }
        assert_eq!(r631kd_4ab6c0_texel(true), 0x66FF_FFFF);
        assert_eq!(r631kd_4ab6c0_texel(false), 0xFFFF_FFFF);
        for v in 0..=255u16 {
            let id = r631kd_4ab6c0_anim_id(v as u8);
            assert_eq!(id, u32::from(v.min(3)));
            assert!(id <= 3);
        }
        for &(v, active, want) in R631KD_4AB6C0_ICON_CASES {
            assert_eq!(
                r631kd_4ab6c0_icon_visible(v, active),
                want,
                "v {v} active {active}"
            );
        }
        for &(x, y, wx, wy) in R631KD_4AB6C0_XY_CASES {
            assert_eq!(r631kd_4ab6c0_icon_xy(x, y), (wx, wy), "x {x} y {y}");
        }
    }

    #[test]
    fn r631kd_4ca730_matrix() {
        assert_eq!(find_f32("5995A3"), [0x3F00_0000; 7]);
        assert_eq!(find_f32("5995A7"), [0x40C9_0FD0; 7]);
        assert_eq!(find_f32("5995AB"), [0x3D80_0000; 7]);
        assert_eq!(find_f32("7C857C")[0], 0x3E61_47AE);
        assert_eq!(
            find_f32("7C8518"),
            [
                0x4496_0000,
                0x4496_0000,
                0x4496_0000,
                0x4496_0000,
                0x4496_0000,
                0,
                0x4496_0000
            ]
        );
        assert_eq!(
            [f32v("5BA2D8"), f32v("5BA2DC"), f32v("5BA2E0")],
            [0.0, 1.0, 0.0]
        );
        assert_eq!(
            [f32v("5BA2E4"), f32v("5BA2E8"), f32v("5BA2EC")],
            [0.0, 0.0, 1.0]
        );
        assert_eq!(
            [f32v("7C54A8"), f32v("7C54AC"), f32v("7C54B0")],
            [0.0, 0.0, 0.0]
        );
        for &(turn, want_bits) in R631KD_4CA730_TURN_CASES {
            let v27 = r631kd_4ca730_v27(turn, f32v("5995A7"), f32v("5995AB"));
            assert_eq!(v27.to_bits(), want_bits, "turn {turn}");
        }
        for &(v6, base, extra, want_bits) in R631KD_4CA730_HEADING_CASES {
            let got = r631kd_4ca730_heading(v6, base, extra);
            assert_eq!(
                got.to_bits(),
                want_bits,
                "v6 {v6} base {base} extra {extra}"
            );
        }
        for &(p, turn, want) in R631KD_4CA730_SCALE_CASES {
            assert_eq!(r631kd_4ca730_scale3(p, turn), want, "turn {turn}");
        }
        let mut m = [1.0f32; 9];
        m[1] = 0.0;
        m[4] = 0.0;
        m[7] = 0.0;
        let shifted = r631kd_4ca730_shift_y(m, 5.0);
        assert_eq!(shifted[1], 5.0);
        assert_eq!(shifted[4], 5.0);
        assert_eq!(shifted[7], 5.0);
        assert_eq!(shifted[0], 1.0);
        assert_eq!(shifted[2], 1.0);
    }

    #[test]
    fn r631kd_5168d0_contact() {
        assert_eq!(find_u32("853568"), [0; 7]);
        assert_eq!(
            find_u32("9E6D54"),
            [0x0FE2, 0x0F78, 0x0F7A, 0x11AF, 0x11AF, 0x0918, 0x1650]
        );
        assert_eq!(find_u32("826566"), [0x0001_0000; 7]);
        for v in find_u32("826566") {
            assert_eq!(v >> 16, 1);
        }
        assert_eq!(R631KD_5168D0_SPAN, 5760);
        assert_eq!(R631KD_5168D0_FMT_EA, 0x0059_E79E);
        assert_eq!(R631KD_5168D0_FMT, b"Contacted %d of %d racers.\0");
        for &(start, hi, racers, end, success, n, d) in R631KD_5168D0_CASES {
            assert_eq!(
                r631kd_5168d0_progress(start, hi, racers),
                (end, success, n, d),
                "start {start:#x} hi {hi} racers {racers}"
            );
        }
        assert_eq!(r631kd_5168d0_line(0, 7), "Contacted 0 of 7 racers.");
        assert_eq!(r631kd_5168d0_line(3, 3), "Contacted 3 of 3 racers.");
    }

    #[test]
    fn r631kd_518550_connect() {
        assert_eq!(find_u32("853694"), [0; 7]);
        assert_eq!(find_u32("8535E8"), [0; 7]);
        assert_eq!(find_u32("85363C"), [0; 7]);
        assert_eq!(find_u32("8535EC"), [0; 7]);
        assert_eq!(find_u32("8535F0"), [0; 7]);
        assert_eq!(find_u32("87EE40"), [0; 7]);
        assert_eq!(find_u32("82650C"), [1; 7]);
        assert_eq!(R631KD_518550_HOST, b"TCPwDrop\0");
        assert_eq!(R631KD_518550_HOST_EA, 0x0059_EA06);
        assert_eq!(R631KD_518550_PORT, 55);
        assert_eq!(R631KD_518550_FLAGS, 0x4000);
        assert_eq!(R631KD_518550_TRIES, 2);
        assert_eq!(R631KD_518550_ENTRY_COUNT, 10);
        assert_eq!(R631KD_518550_PENDING, -2);
        assert_eq!(R631KD_518550_ERROR, -20);
        for &(already, host_ok, probe, connect_ret, want) in R631KD_518550_CASES {
            assert_eq!(
                r631kd_518550_outcome(already, host_ok, probe, connect_ret),
                want,
                "already {already} host {host_ok} probe {probe} ret {connect_ret}"
            );
        }
    }

    #[test]
    fn r631kd_56f480_pack() {
        for &(i, want) in R631KD_56_ANCHORS {
            assert_eq!(R631KD_56_TABLE[i as usize], want, "anchor {i:#x}");
        }
        for i in 0..256usize {
            let v = i as i32;
            let want = if v < 0x7F {
                (v + 0x40).min(0x7F) as u8
            } else {
                (v - 0xC0).clamp(0, 0x3F) as u8
            };
            assert_eq!(R631KD_56_TABLE[i], want, "index {i:#x}");
            assert_eq!(R631KD_56_TABLE[i], r631kd_56_entry(i as u8));
        }
        let mut a1 = [0u8; 64];
        let mut a2 = [0u8; 290];
        for k in 0..8usize {
            a1[2 + 8 * k] = 0x10 + k as u8;
            a1[6 + 8 * k] = 0x50;
            a2[2 + 4 * k] = 0x80;
            a2[258 + 4 * k] = 0xF0 + k as u8;
        }
        let out = r631kd_56_pack(&a1, &a2, &R631KD_56_TABLE);
        assert_eq!(out[0], 0x7F50_0030);
        assert_eq!(out[1], 0x7F51_0031);
        for k in 0..8usize {
            let want = u32::from(R631KD_56_TABLE[(0xF0 + k) as usize])
                | (u32::from(R631KD_56_TABLE[0x80]) << 8)
                | (u32::from(R631KD_56_TABLE[(0x10 + k) as usize]) << 16)
                | (u32::from(R631KD_56_TABLE[0x50]) << 24);
            assert_eq!(out[k], want, "lane {k}");
        }
        let zero = r631kd_56_pack(&[0u8; 64], &[0u8; 290], &R631KD_56_TABLE);
        assert_eq!(zero, [0x4040_4040; 8]);
    }

    #[test]
    fn r631kd_54f940_caps() {
        assert_eq!(find_u32("5C3934"), [1, 1, 1, 1, 1, 5, 1]);
        assert_eq!(find_u32("5C4374"), [0; 7]);
        assert_eq!(find_u32("5C5A24"), [0; 7]);
        assert_eq!(
            find_u32("5C3A24"),
            [
                0x00B4_0FE0,
                0x001F_0FE0,
                0x001F_0FE0,
                0x028F_0FE0,
                0x001F_0FE0,
                0x00A8_0FE0,
                0x001F_0FE0
            ]
        );
        assert_eq!(find_u32("9E94E0"), [0; 7]);
        assert_eq!(find_u32("9E94E4"), [0; 7]);
        assert_eq!(find_u32("9E94E8"), [0; 7]);
        assert_eq!(find_u32("9E94EC"), [0; 7]);
        assert_eq!(find_u32("9E94F0"), [0; 7]);
        assert_eq!(find_u32("5C9690"), [0xB3A6_F3E0; 7]);
        assert_eq!(find_u32("5C9694"), [0x11CF_2B43; 7]);
        assert_eq!(find_u32("5C9698"), [0xAA00_DEA2; 7]);
        assert_eq!(find_u32("5C969C"), [0x5633_B900; 7]);
        let mut zero_flag = 0u32;
        for v in find_u32("5C3934") {
            assert_eq!(v & 0x80, 0);
            zero_flag += v;
        }
        assert_eq!(zero_flag, 11);
        assert_eq!(R631KD_54F940_QUERY_SIZE, 364);
        assert_eq!(R631KD_54F940_VTBL_OFFSET, 44);
        for &(v10, v11, v12, v13, v14, v15, want) in R631KD_54F940_FLAG_CASES {
            assert_eq!(
                r631kd_54f940_flags(v10, v11, v12, v13, v14, v15),
                want,
                "v10 {v10:#04x} v13 {v13:#04x}"
            );
        }
    }

    #[test]
    fn r631kd_42dbc0_shade() {
        assert_eq!(find_u32("5AEBF4"), [1; 7]);
        assert_eq!(find_u32("7C4BE4"), [0; 7]);
        assert_eq!(find_u32("5CEFD8"), [0x4, 0, 0, 0x12, 0x13, 0, 0]);
        assert_eq!(
            find_u32("5CF1F4"),
            [
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0,
                0xFFFF_FFFF
            ]
        );
        assert_eq!(find_u32("5CF1FC"), find_u32("5CF1F4"));
        assert_eq!(find_u32("5CF204"), find_u32("5CF1F4"));
        assert_eq!(R631KD_42DBC0_BASE_STD, 5625);
        assert_eq!(R631KD_42DBC0_BASE_WIDE, 10000);
        for &(a2, a3, a4, a5, a7, wide, want16, want_s, want_arg) in R631KD_42DBC0_CASES {
            assert_eq!(
                r631kd_42dbc0_model(a2, a3, a4, a5, a7, wide),
                (want16, want_s, want_arg),
                "a2 {a2} a5 {a5} a7 {a7} wide {wide}"
            );
        }
    }

    #[test]
    fn r631kd_43b940_gate() {
        assert_eq!(find_f64("592A35"), [0x3FF8_0000_0000_0000; 7]);
        assert_eq!(f64v("592A35"), 1.5);
        for &(has_obj, flag, want) in R631KD_43B940_GATE_CASES {
            assert_eq!(
                r631kd_43b940_gate_ok(has_obj, flag),
                want,
                "has_obj {has_obj} flag {flag:#04x}"
            );
        }
        for &(cur, base, want) in R631KD_43B940_LAYER_CASES {
            assert_eq!(
                r631kd_43b940_layer(cur, base),
                want,
                "cur {cur} base {base}"
            );
        }
    }

    #[test]
    fn r631kd_405790_nearest() {
        assert_eq!(
            find_u32("64F1A4"),
            [
                0x05C3_702C,
                0x032A_702C,
                0x0335_702C,
                0x032C_702C,
                0x032A_702C,
                0,
                0x0322_702C
            ]
        );
        assert_eq!(
            find_u32("65A9D0"),
            [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F]
        );
        assert_eq!(R631KD_405790_STRIDE, 84);
        assert_eq!(R631KD_405790_STORE_OFFSET, 0x2A4);
        for &(node, delta, n, want) in R631KD_405790_WRAP_CASES {
            assert_eq!(
                r631kd_405790_wrap(node, delta, n),
                want,
                "node {node} delta {delta} n {n}"
            );
        }
        for &(node, delta, n, want) in R631KD_405790_CAND_CASES {
            assert_eq!(
                r631kd_405790_candidates(node, delta, n),
                want,
                "node {node} delta {delta} n {n}"
            );
        }
        for &(d, want) in R631KD_405790_NEAREST_CASES {
            assert_eq!(r631kd_405790_pick(d), want, "d {d:?}");
        }
    }

    #[test]
    fn r631kd_4b3d20_fade() {
        assert_eq!(find_f32("5987AA"), [0xBECC_CCCD; 7]);
        assert_eq!(find_f32("5987CA"), [0x3E80_0000; 7]);
        assert_eq!(find_f32("5987E2"), [0x4300_0000; 7]);
        assert_eq!(find_f32("5987E6"), [0x3F4C_CCCD; 7]);
        assert_eq!(find_f64("5987B2"), [0x3FFA_AAAA_AA7C_DA8B; 7]);
        assert_eq!(find_f64("5987BA"), [0x3FD0_0000_0000_0000; 7]);
        assert_eq!(find_f64("5987C2"), [0x4010_0000_0000_0000; 7]);
        assert_eq!(find_f64("5987D2"), [0x3FE9_9999_9999_999A; 7]);
        assert_eq!(find_f64("5987DA"), [0x3FE6_6666_6666_6666; 7]);
        let c = &R631KD_4B3D20_FADE;
        assert_eq!(c.bias_bits, find_f32("5987AA")[0]);
        assert_eq!(c.gain_bits, find_f64("5987B2")[0]);
        assert_eq!(c.cutoff_bits, find_f64("5987BA")[0]);
        assert_eq!(c.slope_bits, find_f64("5987C2")[0]);
        assert_eq!(c.floor_bits, find_f32("5987CA")[0]);
        assert_eq!(c.fade_a_bits, find_f64("5987D2")[0]);
        assert_eq!(c.fade_b_bits, find_f64("5987DA")[0]);
        assert_eq!(c.alpha_a_bits, find_f32("5987E2")[0]);
        assert_eq!(c.alpha_b_bits, find_f32("5987E6")[0]);
        for &(v15, a6, a7, a8, want) in R631KD_FADE_CASES {
            let got = r631kd_fade_model(v15, a6, a7, a8, c);
            match want {
                None => assert!(got.is_none(), "v15 {v15}"),
                Some((colour, fade_bits)) => {
                    let out = got.unwrap_or_else(|| panic!("expected Some for {v15}"));
                    assert_eq!(out.colour, colour, "v15 {v15} a6 {a6}");
                    assert_eq!(out.fade.to_bits(), fade_bits, "v15 {v15} a8 {a8}");
                }
            }
        }
    }

    #[test]
    fn r631kd_4b4210_fade() {
        assert_eq!(find_f32("59881A"), [0xBECC_CCCD; 7]);
        assert_eq!(find_f32("59883A"), [0x3E80_0000; 7]);
        assert_eq!(find_f32("598852"), [0x4300_0000; 7]);
        assert_eq!(find_f32("598856"), [0x3F4C_CCCD; 7]);
        assert_eq!(find_f64("598822"), [0x3FFA_AAAA_AA7C_DA8B; 7]);
        assert_eq!(find_f64("59882A"), [0x3FD0_0000_0000_0000; 7]);
        assert_eq!(find_f64("598832"), [0x4010_0000_0000_0000; 7]);
        assert_eq!(find_f64("598842"), [0x3FE9_9999_9999_999A; 7]);
        assert_eq!(find_f64("59884A"), [0x3FE6_6666_6666_6666; 7]);
        let c = &R631KD_4B4210_FADE;
        assert_eq!(c.bias_bits, find_f32("59881A")[0]);
        assert_eq!(c.gain_bits, find_f64("598822")[0]);
        assert_eq!(c.cutoff_bits, find_f64("59882A")[0]);
        assert_eq!(c.slope_bits, find_f64("598832")[0]);
        assert_eq!(c.floor_bits, find_f32("59883A")[0]);
        assert_eq!(c.fade_a_bits, find_f64("598842")[0]);
        assert_eq!(c.fade_b_bits, find_f64("59884A")[0]);
        assert_eq!(c.alpha_a_bits, find_f32("598852")[0]);
        assert_eq!(c.alpha_b_bits, find_f32("598856")[0]);
        for &(v15, a6, a7, a8, want) in R631KD_FADE_CASES {
            let got = r631kd_fade_model(v15, a6, a7, a8, c);
            match want {
                None => assert!(got.is_none(), "v15 {v15}"),
                Some((colour, fade_bits)) => {
                    let out = got.unwrap_or_else(|| panic!("expected Some for {v15}"));
                    assert_eq!(out.colour, colour, "v15 {v15} a6 {a6}");
                    assert_eq!(out.fade.to_bits(), fade_bits, "v15 {v15} a8 {a8}");
                }
            }
        }
    }
}
