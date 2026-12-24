//! Round 635 Batch LK -- dump-numeric alignment of 6 T2 functions (2947..3555 B).
//!
//! Evidence is limited to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! constant/state words read from those same dumps with `kit`'s ranges mapping.
//!
//! All six code ranges are byte-identical in 7/7 dumps (19908 bytes total).
//! `R635LK_OBS` holds the observed value in each of the seven dumps, in `R635LK_DUMPS`
//! order; the constant tables and tests below are table-driven over those values.

#![allow(dead_code)]

pub const R635LK_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R635LkFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R635LK_FUNCS: [R635LkFn; 6] = [
    R635LkFn {
        name: "sub_4747E0",
        ea: 0x0047_47E0,
        size: 2947,
        sha256: "c891459a6c0d25274c61d9ae113bc3b49ba421793d6b2104604f04524b7cd529",
        fnv64: 0xD1F2_38AB_CCFA_16AB,
        semantic: "racer slot eligibility filter (a1=flags, a2=advance): flags 0x10/0x20/0x40/0x80 test 473030 kind 0..3; 0x100000 test 472D40 || !472DC0 || 472E00 || 472CC0; 0x200000/0x400000/0x800000/0x1000000 test 472A50/472B40/472A00/472AA0 == 0; 0x4000/0x8000/0x10000/0x20000/0x40000/0x80000 test 472E00/4729A0/472EA0 both ways/472DC0/472D70; 0x4000000 test 472F40(i,7C4CE4); flag 0x8 clears when 4734F0(i)+888 bit0 && 4737A0; lanes word_5B309A (bit0) and word_5B2EA4 (bit1, low-word kind tests also need 472EA0==0); 0x100..0x1000 clear word_5B3090..98; 0x2000 clears all word_5B309A; 0x2000000 scans 50 entries 450EC0(1,&7C4B80,j,0)->68A15C[rec[2]]->word_5B2EA4=1; 82651C==2 pre-clears on 472D40||!472DC0||472CC0; a2 advances 7C4D04 over v8+5 word_5B3090 entries and 7C4B40/7C4B94 over v8 word_5B2EA4 entries",
        test: "r635lk_4747e0_filter",
    },
    R635LkFn {
        name: "sub_4B5330",
        ea: 0x004B_5330,
        size: 3235,
        sha256: "2242d08cc65ce5b814e4cc1944daecd1fe171b4a3bdcd018b936ba5241dfcb9a",
        fnv64: 0x2765_6FD9_2E74_DDB9,
        semantic: "HUD panel draw: gate 7C3D38 -> 741BA8; 36-byte template 5C3A3C copied to 5 buffers (first 0x3F800000, rest 0); alpha xor 0x80 on three paint bytes; word+200==11 -> 4B70E0/472C30 else 472C30(236); 4EDAE0 label probes ':OD'/':OH'/':OC'/':HB'/':OT' select 4F0E00 draws; (155*x)>>8 scaling; frame/state gates 825D84, 5B04E0, 66197C, 8287C0&1, 8287C8; vector tables at v54+152 consumed by 4B48B0/4B4780 and 4F0E00; offsets 92/152/176/180/184/200/202/212/236/260/276",
        test: "r635lk_4b5330_hud",
    },
    R635LkFn {
        name: "sub_4B0080",
        ea: 0x004B_0080,
        size: 3287,
        sha256: "614cbb5f297315dcdd3b3c935d9d8e06c21fe6b1718bb2fe645fdab0a6d2b761",
        fnv64: 0xF2E7_D30C_7F28_0543,
        semantic: "menu list rows: gate 825D84&&661980 -> 0; special = 7C4BEC==0 && 7C4BF4==3 && stricmp(track,'tracks'|'rectrk'); row start 35 special else 15; title y 140 if byte+11&0x10 else 226; v57=100 after list hit; clamp selected to [0,47F2E0-1]; row step 16; default colour 0xFF34F9D5, selected item -1, disabled 0xFF908080, marker state 2 -> -1 else 0xA0A0A0A0 at dy -33/-17; page names owned->7C4B40, circShowRoom/cars/car2/carCompare1/carCompare2/opcars; fallback v57+=25; 49F240 width >200 draws at v57+v54-100 and returns; final colour -1 if a2 else 0xFF34F9D5, top byte 0x66 when byte+8&1; 49F990/49F4B0/49DBA0(0.3)/51A120(480,0)",
        test: "r635lk_4b0080_list",
    },
    R635LkFn {
        name: "sub_4FFA20",
        ea: 0x004F_FA20,
        size: 3365,
        sha256: "6fe1d3b125628cece114c212214f0a54348994cc54b03d5571ca573ce6689486",
        fnv64: 0xEAAA_D38A_F558_F54C,
        semantic: "vehicle speed/lean integration: v76=*(a1+1140), v74=v76[94]/6, cur=*(a1+1248) clamped to [v76[93],v76[94]]; over-max sets v68 and byte1109 when cur>max+max/3; lean base v79 = 0.24504773 when 7C4BEC>1 || 7C4BF4 in {1,2} else (1+*(*(a1+536)+0x50))*(1/3)*0.3675716; v78=*(a1+1240)*(1+0.5*(a1+0x578))*a43c^3*v79 + max(0,|a43c|-limit)^2*0.01; filters at table 498h/4B8h and 59BC40..68 (14/10/-6/8/500/-0.3/10240/1.15/0.6/1.5/2); approach steps 40 with +-300/200 window and floor 76[93]; hold +250 cap at target; queue step +1/+3/+4 clamped to 384 by *(a1+224); roll delta -25/-50/-75 doubled when v68; byte1135 -> cur-150; byte1107/1104/1105/1102/1108 branch flags",
        test: "r635lk_4ffa20_step",
    },
    R635LkFn {
        name: "sub_4BD440",
        ea: 0x004B_D440,
        size: 3519,
        sha256: "d9624d7f8c0269cbb597e2dfae21ed5528cd4bfbd66d9b002b47abcb8e94c893",
        fnv64: 0xC43D_7BA4_11A3_B915,
        semantic: "settings list panel: phase word+166 (2 -> +20 capped 680 then phase 3; 1 -> -20 floor word+12 then phase 0); 4A5700 args by word+164 kind: 0/2->(0,1,0), 1->(0,8,0), 3->(0,6,1) when 7C4BF4==3 else (82651C==2&&7C4BF4==0)->(0,1,0) else (0,2,1); rows=min(hi16(v55[24]), dword_741404[0]); basis=(rows+1)*hi16(v55[94]); colours 0xFF00AAAA/0xFF0000AA/0x7F000000/0xFF004A96/0xFF34F9D5/0xFF1A7C6B/0xFF800000; 4x label table 5B9A38 words [0x317,0x2FF,0x232,0x233,5,3,5,5], kind 5 advances half-row else +10; per-row 4A5850/4A4E90/4A4EAF/49F990 and state colours; 49F990(label,x,0,y,style,col)",
        test: "r635lk_4bd440_panel",
    },
    R635LkFn {
        name: "sub_477950",
        ea: 0x0047_7950,
        size: 3555,
        sha256: "523e57ce33644ba1048d916c07f2167d90b9dd445711d4eef45dca1d06d6b02d",
        fnv64: 0xF527_E372_818B_715E,
        semantic: "settings row render (a2=type|flags, a3=x, a4=y): low byte type 1..4; type1 = '%s %d' then glyph class from high byte v40 and colour bytes (0x80/0xFF,0x7F/0,0,0xFF,0x80,other) remapped 0..3 -> 9..11 when v40 in 3..5, then one of 12 538970 quads with 1024-grid corners 0.5..0.66 x 0..0.36 and anchor offsets 9/12/18/19 by 9/12/18/22; type2 = '%s %d' + '%s %c' char ((v35<<4)>>12)+65; type3 angle=45*(((v35>>8)&15)-1) (0->360), char ((v35<<4)>>24)+49, '%s %c  %d %s' with 'deg' when 729284; type4 479CF0; name table 5B37C8 = X,Y,Z,x,y,z,S,T at 5947D6..E4; row shift 68C438/68C43C; blink counter 68C300 wraps >30 second cue >15 when 8287C0&1==0; gates 7C4BB4/7C4B60/729284, colour 7CB094",
        test: "r635lk_477950_row",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R635LkObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R635LK_OBS: [R635LkObs; 133] = [
    R635LkObs {
        label: "4747E0.5b31d4",
        ea: 0x005b31d4,
        vals: [0x00000001; 7],
    },
    R635LkObs {
        label: "4747E0.82651c",
        ea: 0x0082651c,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4747E0.7c4b40",
        ea: 0x007c4b40,
        vals: [0x0000000a; 7],
    },
    R635LkObs {
        label: "4747E0.7c4b94",
        ea: 0x007c4b94,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4747E0.7c4d04",
        ea: 0x007c4d04,
        vals: [0x00000002; 7],
    },
    R635LkObs {
        label: "4747E0.7c4ce4",
        ea: 0x007c4ce4,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4747E0.68a15c",
        ea: 0x0068a15c,
        vals: [0xffffffff; 7],
    },
    R635LkObs {
        label: "4747E0.7c4b80",
        ea: 0x007c4b80,
        vals: [0x00000001; 7],
    },
    R635LkObs {
        label: "4747E0.5b3090",
        ea: 0x005b3090,
        vals: [0x01010101; 7],
    },
    R635LkObs {
        label: "4747E0.5b309a",
        ea: 0x005b309a,
        vals: [0x01010101; 7],
    },
    R635LkObs {
        label: "4747E0.5b2ea4",
        ea: 0x005b2ea4,
        vals: [0x01010101; 7],
    },
    R635LkObs {
        label: "4747E0.m100000",
        ea: 0x00474815,
        vals: [0x00100000; 7],
    },
    R635LkObs {
        label: "4747E0.m2000000",
        ea: 0x00474940,
        vals: [0x02000000; 7],
    },
    R635LkObs {
        label: "4747E0.m4000000",
        ea: 0x00475170,
        vals: [0x04000000; 7],
    },
    R635LkObs {
        label: "4B5330.5b93e8",
        ea: 0x005b93e8,
        vals: [0x3f800000; 7],
    },
    R635LkObs {
        label: "4B5330.5b93ec",
        ea: 0x005b93ec,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B5330.5b93f0",
        ea: 0x005b93f0,
        vals: [0xbf800000; 7],
    },
    R635LkObs {
        label: "4B5330.829058",
        ea: 0x00829058,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B5330.82905c",
        ea: 0x0082905c,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B5330.5c3a3c",
        ea: 0x005c3a3c,
        vals: [0x3f800000; 7],
    },
    R635LkObs {
        label: "4B5330.5c3a40",
        ea: 0x005c3a40,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B5330.5c3a44",
        ea: 0x005c3a44,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B5330.7c3d38",
        ea: 0x007c3d38,
        vals: [0x00000001; 7],
    },
    R635LkObs {
        label: "4B5330.741ba8",
        ea: 0x00741ba8,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B5330.598912",
        ea: 0x00598912,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B5330.598916",
        ea: 0x00598916,
        vals: [0x3fe00000; 7],
    },
    R635LkObs {
        label: "4B5330.59891a",
        ea: 0x0059891a,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B5330.59891e",
        ea: 0x0059891e,
        vals: [0x40000000; 7],
    },
    R635LkObs {
        label: "4B5330.825d84",
        ea: 0x00825d84,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B5330.5b04e0",
        ea: 0x005b04e0,
        vals: [0x00000001; 7],
    },
    R635LkObs {
        label: "4B5330.66197c",
        ea: 0x0066197c,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B5330.8287c0",
        ea: 0x008287c0,
        vals: [0x00000008; 7],
    },
    R635LkObs {
        label: "4B5330.8287c8",
        ea: 0x008287c8,
        vals: [0x00000001; 7],
    },
    R635LkObs {
        label: "4B5330.5988b2",
        ea: 0x005988b2,
        vals: [0x00444f3a; 7],
    },
    R635LkObs {
        label: "4B5330.5988b6",
        ea: 0x005988b6,
        vals: [0x00484f3a; 7],
    },
    R635LkObs {
        label: "4B5330.5988ba",
        ea: 0x005988ba,
        vals: [0x00434f3a; 7],
    },
    R635LkObs {
        label: "4B5330.5988be",
        ea: 0x005988be,
        vals: [0x0042483a; 7],
    },
    R635LkObs {
        label: "4B5330.5988c2",
        ea: 0x005988c2,
        vals: [0x00544f3a; 7],
    },
    R635LkObs {
        label: "4B0080.825d84",
        ea: 0x00825d84,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B0080.661980",
        ea: 0x00661980,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B0080.7c4bec",
        ea: 0x007c4bec,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B0080.7c4bf4",
        ea: 0x007c4bf4,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B0080.7c4b40",
        ea: 0x007c4b40,
        vals: [0x0000000a; 7],
    },
    R635LkObs {
        label: "4B0080.9e6d54",
        ea: 0x009e6d54,
        vals: [
            0x00000fe2, 0x00000f78, 0x00000f7a, 0x000011af, 0x000011af, 0x00000918, 0x00001650,
        ],
    },
    R635LkObs {
        label: "4B0080.7419dc",
        ea: 0x007419dc,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4B0080.8287c0",
        ea: 0x008287c0,
        vals: [0x00000008; 7],
    },
    R635LkObs {
        label: "4B0080.598477",
        ea: 0x00598477,
        vals: [0x63617274; 7],
    },
    R635LkObs {
        label: "4B0080.59847e",
        ea: 0x0059847e,
        vals: [0x74636572; 7],
    },
    R635LkObs {
        label: "4B0080.598485",
        ea: 0x00598485,
        vals: [0x20746f6e; 7],
    },
    R635LkObs {
        label: "4B0080.598494",
        ea: 0x00598494,
        vals: [0x656e776f; 7],
    },
    R635LkObs {
        label: "4B0080.59849a",
        ea: 0x0059849a,
        vals: [0x63726963; 7],
    },
    R635LkObs {
        label: "4B0080.5984a7",
        ea: 0x005984a7,
        vals: [0x73726163; 7],
    },
    R635LkObs {
        label: "4B0080.5984ac",
        ea: 0x005984ac,
        vals: [0x32726163; 7],
    },
    R635LkObs {
        label: "4B0080.5984b1",
        ea: 0x005984b1,
        vals: [0x43726163; 7],
    },
    R635LkObs {
        label: "4B0080.5984bd",
        ea: 0x005984bd,
        vals: [0x43726163; 7],
    },
    R635LkObs {
        label: "4B0080.5984c9",
        ea: 0x005984c9,
        vals: [0x6163706f; 7],
    },
    R635LkObs {
        label: "4B0080.c03",
        ea: 0x004b0ac5,
        vals: [0x3e99999a; 7],
    },
    R635LkObs {
        label: "4B0080.cm8",
        ea: 0x004b0238,
        vals: [0xc1000000; 7],
    },
    R635LkObs {
        label: "4B0080.ctag",
        ea: 0x004b0455,
        vals: [0xff34f9d5; 7],
    },
    R635LkObs {
        label: "4B0080.cdim",
        ea: 0x004b04f1,
        vals: [0xff908080; 7],
    },
    R635LkObs {
        label: "4B0080.cgrey",
        ea: 0x004b0604,
        vals: [0xa0a0a0a0; 7],
    },
    R635LkObs {
        label: "4B0080.cbase",
        ea: 0x004b0ade,
        vals: [0xff0b5bc8; 7],
    },
    R635LkObs {
        label: "4FFA20.7c4bec",
        ea: 0x007c4bec,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4FFA20.7c4bf4",
        ea: 0x007c4bf4,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4FFA20.7c4d84",
        ea: 0x007c4d84,
        vals: [0x00000001; 7],
    },
    R635LkObs {
        label: "4FFA20.f30",
        ea: 0x0059bc30,
        vals: [0x3eaaaaab; 7],
    },
    R635LkObs {
        label: "4FFA20.f34",
        ea: 0x0059bc34,
        vals: [0x3ebc3258; 7],
    },
    R635LkObs {
        label: "4FFA20.f38",
        ea: 0x0059bc38,
        vals: [0x3f000000; 7],
    },
    R635LkObs {
        label: "4FFA20.f3c",
        ea: 0x0059bc3c,
        vals: [0x3c23d70a; 7],
    },
    R635LkObs {
        label: "4FFA20.f40",
        ea: 0x0059bc40,
        vals: [0x41600000; 7],
    },
    R635LkObs {
        label: "4FFA20.f44",
        ea: 0x0059bc44,
        vals: [0x41200000; 7],
    },
    R635LkObs {
        label: "4FFA20.f48",
        ea: 0x0059bc48,
        vals: [0xc0c00000; 7],
    },
    R635LkObs {
        label: "4FFA20.f4c",
        ea: 0x0059bc4c,
        vals: [0x41000000; 7],
    },
    R635LkObs {
        label: "4FFA20.f50",
        ea: 0x0059bc50,
        vals: [0x43fa0000; 7],
    },
    R635LkObs {
        label: "4FFA20.f54",
        ea: 0x0059bc54,
        vals: [0xbe99999a; 7],
    },
    R635LkObs {
        label: "4FFA20.f58",
        ea: 0x0059bc58,
        vals: [0x46200000; 7],
    },
    R635LkObs {
        label: "4FFA20.f5c",
        ea: 0x0059bc5c,
        vals: [0x3f933333; 7],
    },
    R635LkObs {
        label: "4FFA20.f60",
        ea: 0x0059bc60,
        vals: [0x3f19999a; 7],
    },
    R635LkObs {
        label: "4FFA20.f64",
        ea: 0x0059bc64,
        vals: [0x3fc00000; 7],
    },
    R635LkObs {
        label: "4FFA20.f68",
        ea: 0x0059bc68,
        vals: [0x40000000; 7],
    },
    R635LkObs {
        label: "4FFA20.c2450",
        ea: 0x004ffb27,
        vals: [0x3e7aedcb; 7],
    },
    R635LkObs {
        label: "4FFA20.c003",
        ea: 0x005001ee,
        vals: [0x3cf5c28f; 7],
    },
    R635LkObs {
        label: "4FFA20.c001",
        ea: 0x005003cb,
        vals: [0x3c23d70a; 7],
    },
    R635LkObs {
        label: "4FFA20.c030",
        ea: 0x00500140,
        vals: [0x3e99999a; 7],
    },
    R635LkObs {
        label: "4BD440.7c4bf4",
        ea: 0x007c4bf4,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4BD440.82651c",
        ea: 0x0082651c,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4BD440.741404",
        ea: 0x00741404,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4BD440.7c4d24",
        ea: 0x007c4d24,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4BD440.7c4bec",
        ea: 0x007c4bec,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4BD440.7c4cac",
        ea: 0x007c4cac,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4BD440.7c4cb1",
        ea: 0x007c4cb1,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "4BD440.5b9a38",
        ea: 0x005b9a38,
        vals: [0x02ff0317; 7],
    },
    R635LkObs {
        label: "4BD440.5b9a3c",
        ea: 0x005b9a3c,
        vals: [0x02330232; 7],
    },
    R635LkObs {
        label: "4BD440.5b9a40",
        ea: 0x005b9a40,
        vals: [0x00030005; 7],
    },
    R635LkObs {
        label: "4BD440.5b9a44",
        ea: 0x005b9a44,
        vals: [0x00050005; 7],
    },
    R635LkObs {
        label: "4BD440.caaaa",
        ea: 0x004bd61f,
        vals: [0xff00aaaa; 7],
    },
    R635LkObs {
        label: "4BD440.c0000aa",
        ea: 0x004bd626,
        vals: [0xff0000aa; 7],
    },
    R635LkObs {
        label: "4BD440.c7f",
        ea: 0x004bd63d,
        vals: [0x7f000000; 7],
    },
    R635LkObs {
        label: "4BD440.c4a96",
        ea: 0x004bd9d1,
        vals: [0xff004a96; 7],
    },
    R635LkObs {
        label: "4BD440.cf9d5",
        ea: 0x004bd9de,
        vals: [0xff34f9d5; 7],
    },
    R635LkObs {
        label: "4BD440.c7c6b",
        ea: 0x004bdb14,
        vals: [0xff1a7c6b; 7],
    },
    R635LkObs {
        label: "4BD440.c800000",
        ea: 0x004bdc2b,
        vals: [0xff800000; 7],
    },
    R635LkObs {
        label: "4BD440.cffff",
        ea: 0x004bdb4a,
        vals: [0xffffffff; 7],
    },
    R635LkObs {
        label: "477950.729284",
        ea: 0x00729284,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
        ],
    },
    R635LkObs {
        label: "477950.68c300",
        ea: 0x0068c300,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "477950.68c438",
        ea: 0x0068c438,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "477950.68c43c",
        ea: 0x0068c43c,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "477950.7c4bb4",
        ea: 0x007c4bb4,
        vals: [0x00000001; 7],
    },
    R635LkObs {
        label: "477950.7c4b60",
        ea: 0x007c4b60,
        vals: [0x00000000; 7],
    },
    R635LkObs {
        label: "477950.7cb094",
        ea: 0x007cb094,
        vals: [
            0x000010dc, 0x000010dc, 0x000010dc, 0x000010dc, 0x000010dc, 0x00000000, 0x000010dc,
        ],
    },
    R635LkObs {
        label: "477950.8287c0",
        ea: 0x008287c0,
        vals: [0x00000008; 7],
    },
    R635LkObs {
        label: "477950.5b37c8",
        ea: 0x005b37c8,
        vals: [0x005947d6; 7],
    },
    R635LkObs {
        label: "477950.5b37cc",
        ea: 0x005b37cc,
        vals: [0x005947d8; 7],
    },
    R635LkObs {
        label: "477950.5b37d0",
        ea: 0x005b37d0,
        vals: [0x005947da; 7],
    },
    R635LkObs {
        label: "477950.5b37d4",
        ea: 0x005b37d4,
        vals: [0x005947dc; 7],
    },
    R635LkObs {
        label: "477950.5b37d8",
        ea: 0x005b37d8,
        vals: [0x005947de; 7],
    },
    R635LkObs {
        label: "477950.5b37dc",
        ea: 0x005b37dc,
        vals: [0x005947e0; 7],
    },
    R635LkObs {
        label: "477950.5b37e0",
        ea: 0x005b37e0,
        vals: [0x005947e2; 7],
    },
    R635LkObs {
        label: "477950.5b37e4",
        ea: 0x005b37e4,
        vals: [0x005947e4; 7],
    },
    R635LkObs {
        label: "477950.sxy",
        ea: 0x005947d6,
        vals: [0x00590058; 7],
    },
    R635LkObs {
        label: "477950.szxi",
        ea: 0x005947da,
        vals: [0x0078005a; 7],
    },
    R635LkObs {
        label: "477950.syzi",
        ea: 0x005947de,
        vals: [0x007a0079; 7],
    },
    R635LkObs {
        label: "477950.sst",
        ea: 0x005947e2,
        vals: [0x00540053; 7],
    },
    R635LkObs {
        label: "477950.fmtd",
        ea: 0x00594714,
        vals: [0x25207325; 7],
    },
    R635LkObs {
        label: "477950.fmtc",
        ea: 0x00594720,
        vals: [0x25207325; 7],
    },
    R635LkObs {
        label: "477950.deg",
        ea: 0x00594732,
        vals: [0x00676564; 7],
    },
    R635LkObs {
        label: "477950.fmtfull",
        ea: 0x00594736,
        vals: [0x25207325; 7],
    },
    R635LkObs {
        label: "477950.c3d2",
        ea: 0x00477d85,
        vals: [0x3d200000; 7],
    },
    R635LkObs {
        label: "477950.c3f16",
        ea: 0x00477d8a,
        vals: [0x3f160000; 7],
    },
    R635LkObs {
        label: "477950.c3f22",
        ea: 0x00477d94,
        vals: [0x3f220000; 7],
    },
    R635LkObs {
        label: "477950.c3f20",
        ea: 0x0047805a,
        vals: [0x3f200000; 7],
    },
    R635LkObs {
        label: "477950.c3f01",
        ea: 0x00478201,
        vals: [0x3f010000; 7],
    },
    R635LkObs {
        label: "477950.c3b80",
        ea: 0x004783b6,
        vals: [0x3b800000; 7],
    },
];

pub fn r635lk_obs(label: &str) -> [u32; 7] {
    for o in R635LK_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// sub_4747E0 -- racer slot eligibility filter
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
pub struct R635LkRacer {
    pub d40: bool,
    pub dc0: bool,
    pub cc0: bool,
    pub e00: bool,
    pub a50: bool,
    pub b40: bool,
    pub a00: bool,
    pub aa0: bool,
    pub a9a0: bool,
    pub ea0: bool,
    pub d70: bool,
    pub f40: bool,
    pub kind3: u8,
    pub owned: bool,
}

/// The 16 masks of sub_4747E0 whose block clears `word_5B309A` (lane 0) or
/// `word_5B2EA4` (lane 1) for one racer; a block only runs when bit `lane` is set.
pub const R635LK_4747E0_MASKS: [u32; 16] = [
    0x10,
    0x20,
    0x40,
    0x80,
    0x0010_0000,
    0x0020_0000,
    0x0040_0000,
    0x0080_0000,
    0x0100_0000,
    0x4000,
    0x8000,
    0x0001_0000,
    0x0002_0000,
    0x0004_0000,
    0x0008_0000,
    0x0400_0000,
];

pub fn r635lk_4747e0_clear(mask: u32, lane: u32, r: &R635LkRacer) -> bool {
    if mask & (1 << lane) == 0 {
        return false;
    }
    let low = lane == 0;
    let lane1_ea_guard = !low && r.ea0;
    match mask & !0x3 {
        0x10 => r.kind3 == 0 && !lane1_ea_guard,
        0x20 => r.kind3 == 1 && !lane1_ea_guard,
        0x40 => r.kind3 == 2 && !lane1_ea_guard,
        0x80 => r.kind3 == 3 && !lane1_ea_guard,
        0x0010_0000 => r.d40 || !r.dc0 || (low && (r.e00 || r.cc0)),
        0x0020_0000 => !r.a50,
        0x0040_0000 => !r.b40,
        0x0080_0000 => !r.a00,
        0x0100_0000 => !r.aa0,
        0x4000 => r.e00,
        0x8000 => r.a9a0,
        0x0001_0000 => r.ea0,
        0x0002_0000 => !r.ea0,
        0x0004_0000 => !r.dc0,
        0x0008_0000 => !r.d70,
        0x0400_0000 => !r.f40,
        _ => false,
    }
}

pub fn r635lk_4747e0_owned_clear(mask: u32, lane: u32, owned: bool) -> bool {
    mask & 0x8 != 0 && owned && mask & (1 << lane) != 0
}

pub fn r635lk_4747e0_mode2_clear(r: &R635LkRacer) -> bool {
    r.d40 || !r.dc0 || r.cc0
}

pub const R635LK_4747E0_SINGLES: [u32; 5] = [0x100, 0x200, 0x400, 0x800, 0x1000];

pub fn r635lk_4747e0_single_index(mask: u32) -> Option<usize> {
    R635LK_4747E0_SINGLES.iter().position(|m| *m == mask)
}

/// `dword_7C4D04 = (dword_7C4D04 + 1) % (v8 + 5)` / `(v7 + 1) % v8` scan:
/// return the first set slot, or None after one full lap.
pub fn r635lk_4747e0_next_set(
    start: usize,
    len: usize,
    set: impl Fn(usize) -> bool,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let mut i = start % len;
    for _ in 0..len {
        if set(i) {
            return Some(i);
        }
        i = (i + 1) % len;
    }
    None
}

/// `dword_68A15C[v4[2]]`: -1 means no racer slot, otherwise the index is written.
pub fn r635lk_4747e0_slot(slot: i32, table: &[i32]) -> Option<usize> {
    if slot < 0 {
        return None;
    }
    table
        .get(slot as usize)
        .copied()
        .filter(|x| *x >= 0)
        .map(|x| x as usize)
}

// ---------------------------------------------------------------------------
// sub_4B5330 -- HUD panel draw
// ---------------------------------------------------------------------------

pub fn r635lk_4b5330_value(enabled: u32, value: u32) -> u32 {
    if enabled != 0 {
        value
    } else {
        0
    }
}

/// `v33 ^= 0x80; v34 ^= 0x80; v35 ^= 0x80;` on the three paint bytes.
pub fn r635lk_4b5330_alpha(byte: u8) -> u8 {
    byte ^ 0x80
}

/// `(155 * x) >> 8` followed by `sub_4F0260(v17)`; valid for non-negative inputs.
pub fn r635lk_4b5330_scaled(x: i32) -> i32 {
    (155 * x) >> 8
}

/// The three gates `825D84`, `5B04E0`, `66197C` of the label/draw blocks.
pub fn r635lk_4b5330_gates(wide: u32, house: u32, front: u32) -> (bool, bool, bool) {
    let a = wide == 0 || (house != 0 && front == 0);
    let b = wide == 0 || front != 0;
    let c = wide == 0 || (house == 0 && front == 0);
    (a, b, c)
}

pub const R635LK_4B5330_TAGS: [(&str, &str, u32); 5] = [
    (":OD", "4B5330.5988b2", 0x0059_88B2),
    (":OH", "4B5330.5988b6", 0x0059_88B6),
    (":OC", "4B5330.5988ba", 0x0059_88BA),
    (":HB", "4B5330.5988be", 0x0059_88BE),
    (":OT", "4B5330.5988c2", 0x0059_88C2),
];

// ---------------------------------------------------------------------------
// sub_4B0080 -- menu list rows
// ---------------------------------------------------------------------------

pub const R635LK_4B0080_COLORS: [u32; 7] = [
    0xFF34_F9D5,
    0xFF90_8080,
    0xFFFF_FFFF,
    0xFF0B_5BC8,
    0xA0A0_A0A0,
    0xFF00_4A96,
    0xFF1A_7C6B,
];

pub fn r635lk_4b0080_special(mode: u32, class: u32, track: &str) -> bool {
    mode == 0
        && class == 3
        && (track.eq_ignore_ascii_case("tracks") || track.eq_ignore_ascii_case("rectrk"))
}

pub fn r635lk_4b0080_row_start(special: bool) -> i32 {
    if special {
        35
    } else {
        15
    }
}

pub fn r635lk_4b0080_title_x(highlight: bool) -> i32 {
    if highlight {
        140
    } else {
        226
    }
}

pub fn r635lk_4b0080_clamp_sel(v: i32, count: i32) -> i32 {
    if count <= 0 {
        0
    } else {
        v.clamp(0, count - 1)
    }
}

pub fn r635lk_4b0080_page_index(name: &str, sel: i32, owned: i32) -> Option<i32> {
    match name.to_ascii_lowercase().as_str() {
        "owned" => Some(owned),
        "circshowroom" | "cars" | "car2" | "carcompare1" | "carcompare2" => Some(sel),
        "opcars" if sel >= 5 => Some(sel - 5),
        _ => None,
    }
}

/// Item text colour: highlighted wins, then the per-item colour with opaque top
/// byte, otherwise the disabled grey.
pub fn r635lk_4b0080_item_color(highlight: bool, enabled: bool, item_color: u32) -> u32 {
    if highlight {
        0xFFFF_FFFF
    } else if enabled {
        item_color | 0xFF00_0000
    } else {
        0xFF90_8080
    }
}

pub fn r635lk_4b0080_marker_color(state: u32) -> u32 {
    if state == 2 {
        0xFFFF_FFFF
    } else {
        0xA0A0_A0A0
    }
}

pub const R635LK_4B0080_MARKER_DY: [i32; 2] = [-33, -17];

pub fn r635lk_4b0080_total_color(selected: bool, dim: bool) -> u32 {
    let mut c = if selected { 0xFFFF_FFFF } else { 0xFF34_F9D5 };
    if dim {
        c = (c & 0x00FF_FFFF) | 0x6600_0000;
    }
    c
}

// ---------------------------------------------------------------------------
// sub_4FFA20 -- vehicle speed / lean integration
// ---------------------------------------------------------------------------

pub const R635LK_4FFA20_ONE_THIRD: f32 = f32::from_bits(0x3EAA_AAAB);
pub const R635LK_4FFA20_SLOPE: f32 = f32::from_bits(0x3EBC_3258);
pub const R635LK_4FFA20_ALT_BASE: f32 = f32::from_bits(0x3E7A_EDCB);

/// `if (cur > max) { v68 = 1; ... byte1109 = cur > max + max/3; cur = max; }`.
pub fn r635lk_4ffa20_over(cur: i32, max: i32) -> (bool, bool) {
    if cur > max {
        (true, cur > max + max / 3)
    } else {
        (false, false)
    }
}

/// Brace/lean base factor: fixed 0.24504773 in the special modes, otherwise
/// `(1 + coupling) * (1/3) * 0.3675716` from 59BC30/59BC34.
pub fn r635lk_4ffa20_lean_base(alt_mode: bool, coupling: f32) -> f32 {
    if alt_mode {
        R635LK_4FFA20_ALT_BASE
    } else {
        (1.0 + coupling) * R635LK_4FFA20_ONE_THIRD * R635LK_4FFA20_SLOPE
    }
}

/// v78 = cur*(1+0.5*spring)*a43c^3*base, then the squared excess above `limit`
/// weighted by 59BC3C (0.01).
pub fn r635lk_4ffa20_decay(cur: f32, spring: f32, a43c: f32, base: f32, limit: f32) -> f32 {
    let mut v = cur * (1.0 + 0.5 * spring);
    v *= a43c;
    v *= a43c;
    v *= a43c;
    v *= base;
    let mag = a43c.abs();
    if mag > limit {
        let d = mag - limit;
        v += d * d * 0.01;
    }
    v
}

/// Fallback roll/drag delta: -25 when *(v76+596)==8, -50 when v76[5]>4,
/// otherwise -75; doubled when the over-max flag v68 is set.
pub fn r635lk_4ffa20_roll_delta(kind8: bool, v5: i32, over: bool) -> i32 {
    let mut b = if kind8 {
        -25
    } else if v5 > 4 {
        -50
    } else {
        -75
    };
    if over {
        b *= 2;
    }
    b
}

/// The hold branch: target += inc, then cur = min(cur + 250, target), floor low.
/// Returns None when the branch condition does not hold.
pub fn r635lk_4ffa20_hold(cur: i32, target: i32, low: i32, inc: i32, holding: bool) -> Option<i32> {
    if !holding {
        return None;
    }
    let target = target + inc;
    if cur >= target {
        return None;
    }
    Some((cur + 250).min(target).max(low))
}

/// `*(v71+1116) += 3|4|1` by `*(v71+224)` 1/2/other, capped at 384.
pub fn r635lk_4ffa20_queue_step(cur: u32, mode: i32) -> u32 {
    let step = match mode {
        1 => 3,
        2 => 4,
        _ => 1,
    };
    (cur + step).min(384)
}

// ---------------------------------------------------------------------------
// sub_4BD440 -- settings list panel
// ---------------------------------------------------------------------------

pub fn r635lk_4bd440_phase(phase: u16, offset: u16, floor: u16) -> (u16, u16) {
    let mut p = phase;
    let mut o = offset as i32;
    let fl = floor as i32;
    if p == 2 {
        o += 20;
        if o >= 680 {
            p = 3;
            o = 680;
        }
    }
    if p == 1 {
        o -= 20;
        if o <= fl {
            p = 0;
            o = fl;
        }
    }
    (p, o as u16)
}

/// `sub_4A5700(0, v3, v2)` args for the word+164 panel kind. `None` = no call.
pub fn r635lk_4bd440_switch(kind: u16, mode: u32, secret: u32) -> Option<(u32, u32, u32)> {
    match kind {
        0 | 2 => Some((0, 1, 0)),
        1 => Some((0, 8, 0)),
        3 => {
            if mode == 3 {
                Some((0, 6, 1))
            } else if secret == 2 && mode == 0 {
                Some((0, 1, 0))
            } else {
                Some((0, 2, 1))
            }
        }
        _ => None,
    }
}

pub fn r635lk_4bd440_visible_rows(raw_rows: u16, total: i32) -> u32 {
    (raw_rows as i32).min(total.max(0)) as u32
}

pub fn r635lk_4bd440_basis(rows: u32, step: i32) -> i32 {
    (rows as i32 + 1) * step
}

pub fn r635lk_4bd440_label_advance(kind: u16, next_half: i32) -> i32 {
    if kind == 5 {
        next_half / 2
    } else {
        10
    }
}

pub fn r635lk_4bd440_is_pair(kind: u32) -> bool {
    kind == 2 || kind == 4
}

pub fn r635lk_4bd440_label_color(alt: bool, focus: bool) -> u32 {
    if alt {
        0xFF00_4A96
    } else if focus {
        0xFFFF_FFFF
    } else {
        0xFF34_F9D5
    }
}

pub fn r635lk_4bd440_item_color(alt: bool, pair: bool) -> u32 {
    if alt {
        0xFF00_4A96
    } else if pair {
        0xFF80_0000
    } else {
        0xFF1A_7C6B
    }
}

/// Lo/hi 16-bit words of the 8-word label table at 5B9A38.
pub const R635LK_4BD440_TABLE: [u16; 8] = [0x0317, 0x02FF, 0x0232, 0x0233, 5, 3, 5, 5];
pub const R635LK_4BD440_LABEL_KINDS: [u16; 4] = [5, 3, 5, 5];

// ---------------------------------------------------------------------------
// sub_477950 -- settings row render
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R635LkQuad {
    pub dx2: i32,
    pub dy2: i32,
    /// Eight float bit patterns on the 1024-unit grid: (x0,y0,x1,y1,x2,y2,x3,y3).
    pub xy: [u32; 8],
}

pub const R635LK_477950_QUADS: [R635LkQuad; 12] = [
    R635LkQuad {
        dx2: 12,
        dy2: 9,
        xy: [
            0x3F16_0000,
            0x3B80_0000,
            0x3F22_0000,
            0x3B80_0000,
            0x3F22_0000,
            0x3D20_0000,
            0x3F16_0000,
            0x3D20_0000,
        ],
    },
    R635LkQuad {
        dx2: 12,
        dy2: 9,
        xy: [
            0x3F16_0000,
            0x3D20_0000,
            0x3F22_0000,
            0x3D20_0000,
            0x3F22_0000,
            0x3D98_0000,
            0x3F16_0000,
            0x3D98_0000,
        ],
    },
    R635LkQuad {
        dx2: 18,
        dy2: 9,
        xy: [
            0x3F16_0000,
            0x3E54_0000,
            0x3F28_0000,
            0x3E54_0000,
            0x3F28_0000,
            0x3E78_0000,
            0x3F16_0000,
            0x3E78_0000,
        ],
    },
    R635LkQuad {
        dx2: 18,
        dy2: 9,
        xy: [
            0x3F16_0000,
            0x3E78_0000,
            0x3F28_0000,
            0x3E78_0000,
            0x3F28_0000,
            0x3E8E_0000,
            0x3F16_0000,
            0x3E8E_0000,
        ],
    },
    R635LkQuad {
        dx2: 9,
        dy2: 18,
        xy: [
            0x3F16_0000,
            0x3E08_0000,
            0x3F1F_0000,
            0x3E08_0000,
            0x3F1F_0000,
            0x3E50_0000,
            0x3F16_0000,
            0x3E50_0000,
        ],
    },
    R635LkQuad {
        dx2: 9,
        dy2: 18,
        xy: [
            0x3F20_0000,
            0x3E08_0000,
            0x3F29_0000,
            0x3E08_0000,
            0x3F29_0000,
            0x3E50_0000,
            0x3F20_0000,
            0x3E50_0000,
        ],
    },
    R635LkQuad {
        dx2: 9,
        dy2: 12,
        xy: [
            0x3F16_0000,
            0x3DA8_0000,
            0x3F1F_0000,
            0x3DA8_0000,
            0x3F1F_0000,
            0x3E04_0000,
            0x3F16_0000,
            0x3E04_0000,
        ],
    },
    R635LkQuad {
        dx2: 9,
        dy2: 12,
        xy: [
            0x3F20_0000,
            0x3DA8_0000,
            0x3F29_0000,
            0x3DA8_0000,
            0x3F29_0000,
            0x3E04_0000,
            0x3F20_0000,
            0x3E04_0000,
        ],
    },
    R635LkQuad {
        dx2: 19,
        dy2: 22,
        xy: [
            0x3F01_0000,
            0x3DC0_0000,
            0x3F14_0000,
            0x3DC0_0000,
            0x3F14_0000,
            0x3E38_0000,
            0x3F01_0000,
            0x3E38_0000,
        ],
    },
    R635LkQuad {
        dx2: 19,
        dy2: 22,
        xy: [
            0x3F01_0000,
            0x3E8C_0000,
            0x3F14_0000,
            0x3E8C_0000,
            0x3F14_0000,
            0x3EB8_0000,
            0x3F01_0000,
            0x3EB8_0000,
        ],
    },
    R635LkQuad {
        dx2: 19,
        dy2: 22,
        xy: [
            0x3F01_0000,
            0x3E3C_0000,
            0x3F14_0000,
            0x3E3C_0000,
            0x3F14_0000,
            0x3E8A_0000,
            0x3F01_0000,
            0x3E8A_0000,
        ],
    },
    R635LkQuad {
        dx2: 19,
        dy2: 22,
        xy: [
            0x3F01_0000,
            0x3B80_0000,
            0x3F14_0000,
            0x3B80_0000,
            0x3F14_0000,
            0x3DB8_0000,
            0x3F01_0000,
            0x3DB8_0000,
        ],
    },
];

pub const R635LK_477950_NAMES: [(&str, &str, u32); 8] = [
    ("X", "477950.5b37c8", 0x0059_47D6),
    ("Y", "477950.5b37cc", 0x0059_47D8),
    ("Z", "477950.5b37d0", 0x0059_47DA),
    ("x", "477950.5b37d4", 0x0059_47DC),
    ("y", "477950.5b37d8", 0x0059_47DE),
    ("z", "477950.5b37dc", 0x0059_47E0),
    ("S", "477950.5b37e0", 0x0059_47E2),
    ("T", "477950.5b37e4", 0x0059_47E4),
];

/// Type-1 glyph class from the high byte and the two colour bytes; when the
/// high byte is 3..5 the classes 0..3 are shifted to 9..11.
pub fn r635lk_477950_glyph_class(v35: u32) -> u32 {
    let v40 = (v35 << 4) >> 28;
    let mid = (v35 >> 16) & 0xFF;
    let low = (v35 >> 8) & 0xFF;
    let mut v39 = if mid == 0x80 && low == 0xFF {
        match v40 {
            0 => 0,
            6 => 1,
            7 => 7,
            _ => 6,
        }
    } else if mid == 0x7F && low == 0 {
        match v40 {
            0 => 1,
            6 => 0,
            7 => 6,
            _ => 7,
        }
    } else if mid == 0 {
        if v40 == 0 || v40 == 6 {
            2
        } else {
            4
        }
    } else if mid == 0xFF {
        if v40 == 0 || v40 == 6 {
            3
        } else {
            5
        }
    } else if mid == 0x80 {
        0
    } else {
        1
    };
    if (3..=5).contains(&v40) {
        v39 = match v39 {
            0 => 9,
            1 => 8,
            2 => 10,
            3 => 11,
            x => x,
        };
    }
    v39
}

pub fn r635lk_477950_row_index(v35: u32) -> u32 {
    (v35 >> 28) + 1
}

pub fn r635lk_477950_type(v35: u32) -> u8 {
    (v35 & 0xFF) as u8
}

/// Type 2 gear letter: `((16 * v35) >> 12) + 65`.
pub fn r635lk_477950_gear_char(v35: u32) -> u32 {
    (((v35 << 4) >> 12) + 65) & 0xFF
}

/// Type 3 directional letter: `((16 * v35) >> 24) + 49`.
pub fn r635lk_477950_dir_char(v35: u32) -> u32 {
    (((v35 << 4) >> 24) + 49) & 0xFF
}

/// Type 3 heading in degrees: `45 * (((v35 << 12) >> 20) - 1)`, 0 -> 360.
pub fn r635lk_477950_angle(v35: u32) -> i32 {
    let k = ((v35 << 12) >> 20) as i32;
    let a = 45 * (k - 1);
    if a == 0 {
        360
    } else {
        a
    }
}

/// `dword_68C300 = (v+1 > 30) ? 0 : v+1`, plus the second-cue test.
pub fn r635lk_477950_blink(counter: u32, flags: u32) -> (u32, bool) {
    let mut c = counter + 1;
    if c > 30 {
        c = 0;
    }
    let second = flags & 1 == 0 && c > 15;
    (c, second)
}

/// Type 3 uses the degree-text format (`"%s %c  %d %s"` with `"deg"`) when
/// `dword_729284 != 0`; otherwise it draws only the direction letter.
pub fn r635lk_477950_degree_branch(deg_flag: u32) -> bool {
    deg_flag != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r635lk_obs(label)
    }

    fn obs_one(label: &str) -> u32 {
        let v = obs(label);
        assert!(
            v.iter().all(|x| *x == v[0]),
            "{label} differs across dumps: {v:?}"
        );
        v[0]
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "{a} != {b}");
    }

    #[test]
    fn r635lk_meta() {
        let sizes = [2947u16, 3235, 3287, 3365, 3519, 3555];
        for (i, f) in R635LK_FUNCS.iter().enumerate() {
            assert_eq!(f.size, sizes[i]);
            assert_eq!(f.sha256.len(), 64);
            assert!(f.test.starts_with("r635lk_"));
            assert!(!f.semantic.is_empty());
        }
        let mut labels: Vec<&str> = R635LK_OBS.iter().map(|o| o.label).collect();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), R635LK_OBS.len());
    }

    #[test]
    fn r635lk_4747e0_filter() {
        assert_eq!(obs("4747E0.5b31d4"), [1; 7]);
        assert_eq!(obs("4747E0.82651c"), [0; 7]);
        assert_eq!(obs("4747E0.7c4b40"), [10; 7]);
        assert_eq!(obs("4747E0.7c4b94"), [0; 7]);
        assert_eq!(obs("4747E0.7c4d04"), [2; 7]);
        assert_eq!(obs("4747E0.7c4ce4"), [0; 7]);
        assert_eq!(obs("4747E0.68a15c"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs("4747E0.7c4b80"), [1; 7]);
        assert_eq!(obs("4747E0.5b3090"), [0x0101_0101; 7]);
        assert_eq!(obs("4747E0.5b309a"), [0x0101_0101; 7]);
        assert_eq!(obs("4747E0.5b2ea4"), [0x0101_0101; 7]);
        assert_eq!(obs("4747E0.m100000"), [0x0010_0000; 7]);
        assert_eq!(obs("4747E0.m2000000"), [0x0200_0000; 7]);
        assert_eq!(obs("4747E0.m4000000"), [0x0400_0000; 7]);

        let base = R635LkRacer {
            dc0: true,
            a50: true,
            b40: true,
            a00: true,
            aa0: true,
            ea0: true,
            d70: true,
            f40: true,
            kind3: 9,
            ..Default::default()
        };
        for &m in &R635LK_4747E0_MASKS {
            if m == 0x0001_0000 {
                continue; // base.ea0 == true intentionally fires 0x10000
            }
            assert!(
                !r635lk_4747e0_clear(m | 1, 0, &base),
                "baseline {m:#x} lane0"
            );
            assert!(
                !r635lk_4747e0_clear(m | 2, 1, &base),
                "baseline {m:#x} lane1"
            );
        }
        let hits: [(u32, R635LkRacer); 16] = [
            (
                0x10,
                R635LkRacer {
                    kind3: 0,
                    ea0: false,
                    ..base
                },
            ),
            (
                0x20,
                R635LkRacer {
                    kind3: 1,
                    ea0: false,
                    ..base
                },
            ),
            (
                0x40,
                R635LkRacer {
                    kind3: 2,
                    ea0: false,
                    ..base
                },
            ),
            (
                0x80,
                R635LkRacer {
                    kind3: 3,
                    ea0: false,
                    ..base
                },
            ),
            (0x0010_0000, R635LkRacer { dc0: false, ..base }),
            (0x0020_0000, R635LkRacer { a50: false, ..base }),
            (0x0040_0000, R635LkRacer { b40: false, ..base }),
            (0x0080_0000, R635LkRacer { a00: false, ..base }),
            (0x0100_0000, R635LkRacer { aa0: false, ..base }),
            (0x4000, R635LkRacer { e00: true, ..base }),
            (0x8000, R635LkRacer { a9a0: true, ..base }),
            (0x0001_0000, R635LkRacer { ea0: true, ..base }),
            (0x0002_0000, R635LkRacer { ea0: false, ..base }),
            (0x0004_0000, R635LkRacer { dc0: false, ..base }),
            (0x0008_0000, R635LkRacer { d70: false, ..base }),
            (0x0400_0000, R635LkRacer { f40: false, ..base }),
        ];
        assert_eq!(hits.len(), R635LK_4747E0_MASKS.len());
        for (m, r) in &hits {
            assert!(R635LK_4747E0_MASKS.contains(m), "unlisted mask {m:#x}");
            assert!(r635lk_4747e0_clear(*m | 1, 0, r), "hit {m:#x} lane0");
            assert!(r635lk_4747e0_clear(*m | 2, 1, r), "hit {m:#x} lane1");
            assert!(!r635lk_4747e0_clear(*m, 0, r), "lane bit missing {m:#x}");
        }
        // bit1 kind blocks also require 472EA0 == 0; lane0 does not.
        let kind0 = R635LkRacer { kind3: 0, ..base };
        assert!(r635lk_4747e0_clear(0x11, 0, &kind0));
        assert!(!r635lk_4747e0_clear(0x12, 1, &kind0));
        // the low-word-only conditions of 0x100000.
        let e00 = R635LkRacer { e00: true, ..base };
        assert!(r635lk_4747e0_clear(0x0010_0001, 0, &e00));
        assert!(!r635lk_4747e0_clear(0x0010_0002, 1, &e00));
        assert!(r635lk_4747e0_mode2_clear(&R635LkRacer {
            cc0: true,
            ..base
        }));
        assert!(!r635lk_4747e0_mode2_clear(&base));

        let idx: Vec<Option<usize>> = R635LK_4747E0_SINGLES
            .iter()
            .map(|m| r635lk_4747e0_single_index(*m))
            .collect();
        assert_eq!(idx, vec![Some(0), Some(1), Some(2), Some(3), Some(4)]);
        assert_eq!(r635lk_4747e0_single_index(0x2000), None);
        assert_eq!(r635lk_4747e0_single_index(0x100), Some(0));

        assert!(r635lk_4747e0_owned_clear(0x9, 0, true));
        assert!(!r635lk_4747e0_owned_clear(0x8, 0, true));
        assert!(r635lk_4747e0_owned_clear(0xA, 1, true));
        assert!(!r635lk_4747e0_owned_clear(0xB, 1, false));
        assert!(r635lk_4747e0_owned_clear(0xB, 0, true));
        assert!(r635lk_4747e0_owned_clear(0xB, 1, true));
        assert!(!r635lk_4747e0_owned_clear(0x9, 0, false));

        let mut flags = [false; 10];
        flags[7] = true;
        assert_eq!(r635lk_4747e0_next_set(2, 10, |i| flags[i]), Some(7));
        assert_eq!(r635lk_4747e0_next_set(7, 10, |i| flags[i]), Some(7));
        assert_eq!(r635lk_4747e0_next_set(8, 10, |i| flags[i]), Some(7));
        assert_eq!(r635lk_4747e0_next_set(2, 10, |_| false), None);
        assert_eq!(r635lk_4747e0_next_set(0, 0, |_| true), None);

        let table = [-1, 4, -1, 9];
        assert_eq!(r635lk_4747e0_slot(1, &table), Some(4));
        assert_eq!(r635lk_4747e0_slot(3, &table), Some(9));
        assert_eq!(r635lk_4747e0_slot(0, &table), None);
        assert_eq!(r635lk_4747e0_slot(-1, &table), None);
        assert_eq!(r635lk_4747e0_slot(99, &table), None);
    }

    #[test]
    fn r635lk_4b5330_hud() {
        assert_eq!(obs("4B5330.5b93e8"), [0x3F80_0000; 7]);
        assert_eq!(obs("4B5330.5b93ec"), [0; 7]);
        assert_eq!(obs("4B5330.5b93f0"), [0xBF80_0000; 7]);
        assert_eq!(obs("4B5330.829058"), [0; 7]);
        assert_eq!(obs("4B5330.82905c"), [0; 7]);
        assert_eq!(obs("4B5330.5c3a3c"), [0x3F80_0000; 7]);
        assert_eq!(obs("4B5330.5c3a40"), [0; 7]);
        assert_eq!(obs("4B5330.5c3a44"), [0; 7]);
        assert_eq!(obs("4B5330.7c3d38"), [1; 7]);
        assert_eq!(obs("4B5330.741ba8"), [0; 7]);
        assert_eq!(obs("4B5330.598912"), [0; 7]);
        assert_eq!(obs("4B5330.598916"), [0x3FE0_0000; 7]);
        assert_eq!(obs("4B5330.59891a"), [0; 7]);
        assert_eq!(obs("4B5330.59891e"), [0x4000_0000; 7]);
        assert_eq!(obs("4B5330.825d84"), [0; 7]);
        assert_eq!(obs("4B5330.5b04e0"), [1; 7]);
        assert_eq!(obs("4B5330.66197c"), [0; 7]);
        assert_eq!(obs("4B5330.8287c0"), [8; 7]);
        assert_eq!(obs("4B5330.8287c8"), [1; 7]);
        assert_eq!(f32::from_bits(obs("4B5330.598916")[0]), 1.75);
        assert_eq!(f32::from_bits(obs("4B5330.59891e")[0]), 2.0);

        for (tag, label, ea) in R635LK_4B5330_TAGS {
            let o = R635LK_OBS.iter().find(|o| o.label == label).unwrap();
            assert_eq!(o.ea, ea);
            let raw = obs_one(label).to_le_bytes();
            assert_eq!(&raw[..3], tag.as_bytes(), "{label}");
            assert_eq!(raw[3], 0, "{label}");
        }

        // 7C3D38=1 selects 741BA8=0.
        assert_eq!(
            r635lk_4b5330_value(obs_one("4B5330.7c3d38"), obs_one("4B5330.741ba8")),
            0
        );
        assert_eq!(r635lk_4b5330_value(0, 0x1234_5678), 0);
        assert_eq!(r635lk_4b5330_value(1, 0x1234_5678), 0x1234_5678);

        for (x, y) in [
            (0, 0),
            (1, 0),
            (100, 60),
            (128, 77),
            (256, 155),
            (512, 310),
            (1024, 620),
        ] {
            assert_eq!(r635lk_4b5330_scaled(x), y, "scaled({x})");
        }
        for (a, b) in [(0u8, 0x80u8), (0x80, 0), (0x7F, 0xFF), (0x12, 0x92)] {
            assert_eq!(r635lk_4b5330_alpha(a), b);
        }
        let (wide, house, front) = (
            obs_one("4B5330.825d84"),
            obs_one("4B5330.5b04e0"),
            obs_one("4B5330.66197c"),
        );
        assert_eq!((wide, house, front), (0, 1, 0));
        assert_eq!(r635lk_4b5330_gates(wide, house, front), (true, true, true));
        assert_eq!(r635lk_4b5330_gates(1, 1, 0), (true, false, false));
        assert_eq!(r635lk_4b5330_gates(1, 0, 1), (false, true, false));
        assert_eq!(r635lk_4b5330_gates(1, 1, 1), (false, true, false));
        assert_eq!(r635lk_4b5330_gates(1, 0, 0), (false, false, true));
        assert_eq!(obs_one("4B5330.8287c0") & 1, 0);
    }

    #[test]
    fn r635lk_4b0080_list() {
        assert_eq!(obs("4B0080.825d84"), [0; 7]);
        assert_eq!(obs("4B0080.661980"), [0; 7]);
        assert_eq!(obs("4B0080.7c4bec"), [0; 7]);
        assert_eq!(obs("4B0080.7c4bf4"), [0; 7]);
        assert_eq!(obs("4B0080.7c4b40"), [10; 7]);
        assert_eq!(obs("4B0080.7419dc"), [0; 7]);
        assert_eq!(obs("4B0080.8287c0"), [8; 7]);
        assert_eq!(
            obs("4B0080.9e6d54"),
            [0x0FE2, 0x0F78, 0x0F7A, 0x11AF, 0x11AF, 0x0918, 0x1650]
        );
        assert_eq!(obs("4B0080.598477"), [u32::from_le_bytes(*b"trac"); 7]);
        assert_eq!(obs("4B0080.59847e"), [u32::from_le_bytes(*b"rect"); 7]);
        assert_eq!(obs("4B0080.598485"), [u32::from_le_bytes(*b"not "); 7]);
        assert_eq!(obs("4B0080.598494"), [u32::from_le_bytes(*b"owne"); 7]);
        assert_eq!(obs("4B0080.59849a"), [u32::from_le_bytes(*b"circ"); 7]);
        assert_eq!(obs("4B0080.5984a7"), [u32::from_le_bytes(*b"cars"); 7]);
        assert_eq!(obs("4B0080.5984ac"), [u32::from_le_bytes(*b"car2"); 7]);
        assert_eq!(obs("4B0080.5984b1"), [u32::from_le_bytes(*b"carC"); 7]);
        assert_eq!(obs("4B0080.5984bd"), [u32::from_le_bytes(*b"carC"); 7]);
        assert_eq!(obs("4B0080.5984c9"), [u32::from_le_bytes(*b"opca"); 7]);
        assert_eq!(obs("4B0080.c03"), [0x3E99_999A; 7]);
        assert_eq!(obs("4B0080.cm8"), [0xC100_0000; 7]);
        assert_eq!(obs("4B0080.ctag"), [0xFF34_F9D5; 7]);
        assert_eq!(obs("4B0080.cdim"), [0xFF90_8080; 7]);
        assert_eq!(obs("4B0080.cgrey"), [0xA0A0_A0A0; 7]);
        assert_eq!(obs("4B0080.cbase"), [0xFF0B_5BC8; 7]);
        close(f32::from_bits(obs_one("4B0080.c03")), 0.3);
        assert_eq!(f32::from_bits(obs_one("4B0080.cm8")), -8.0);
        assert_eq!(R635LK_4B0080_COLORS[0], obs_one("4B0080.ctag"));
        assert_eq!(R635LK_4B0080_COLORS[1], obs_one("4B0080.cdim"));
        assert_eq!(R635LK_4B0080_COLORS[3], obs_one("4B0080.cbase"));
        assert_eq!(R635LK_4B0080_COLORS[4], obs_one("4B0080.cgrey"));

        let special = [
            (0, 3, "tracks", true),
            (0, 3, "rectrk", true),
            (0, 3, "TRACKS", true),
            (0, 3, "Rectrk", true),
            (1, 3, "tracks", false),
            (0, 2, "tracks", false),
            (0, 3, "cars", false),
        ];
        for (mode, class, track, want) in special {
            assert_eq!(r635lk_4b0080_special(mode, class, track), want, "{track}");
        }
        assert_eq!(r635lk_4b0080_row_start(true), 35);
        assert_eq!(r635lk_4b0080_row_start(false), 15);
        assert_eq!(r635lk_4b0080_title_x(true), 140);
        assert_eq!(r635lk_4b0080_title_x(false), 226);
        for (v, n, want) in [(5, 10, 5), (-1, 10, 0), (10, 10, 9), (3, 1, 0), (3, 0, 0)] {
            assert_eq!(r635lk_4b0080_clamp_sel(v, n), want);
        }
        let pages = [
            ("owned", 3, 10, Some(10)),
            ("circShowRoom", 3, 10, Some(3)),
            ("cars", 3, 10, Some(3)),
            ("car2", 3, 10, Some(3)),
            ("carCompare1", 3, 10, Some(3)),
            ("carCompare2", 3, 10, Some(3)),
            ("opcars", 7, 10, Some(2)),
            ("opcars", 4, 10, None),
            ("tracks", 3, 10, None),
        ];
        for (name, sel, owned, want) in pages {
            assert_eq!(r635lk_4b0080_page_index(name, sel, owned), want, "{name}");
        }
        assert_eq!(
            r635lk_4b0080_item_color(true, true, 0x1234_5678),
            0xFFFF_FFFF
        );
        assert_eq!(
            r635lk_4b0080_item_color(false, true, 0x1234_5678),
            0xFF34_5678
        );
        assert_eq!(
            r635lk_4b0080_item_color(false, false, 0x1234_5678),
            0xFF90_8080
        );
        assert_eq!(r635lk_4b0080_marker_color(2), 0xFFFF_FFFF);
        assert_eq!(r635lk_4b0080_marker_color(1), 0xA0A0_A0A0);
        assert_eq!(r635lk_4b0080_marker_color(0), 0xA0A0_A0A0);
        assert_eq!(R635LK_4B0080_MARKER_DY, [-33, -17]);
        assert_eq!(r635lk_4b0080_total_color(true, false), 0xFFFF_FFFF);
        assert_eq!(r635lk_4b0080_total_color(false, false), 0xFF34_F9D5);
        assert_eq!(r635lk_4b0080_total_color(false, true), 0x6634_F9D5);
        assert_eq!(r635lk_4b0080_total_color(true, true), 0x66FF_FFFF);
    }

    #[test]
    fn r635lk_4ffa20_step() {
        assert_eq!(obs("4FFA20.7c4bec"), [0; 7]);
        assert_eq!(obs("4FFA20.7c4bf4"), [0; 7]);
        assert_eq!(obs("4FFA20.7c4d84"), [1; 7]);
        let bits = [
            ("4FFA20.f30", 0x3EAA_AAABu32),
            ("4FFA20.f34", 0x3EBC_3258),
            ("4FFA20.f38", 0x3F00_0000),
            ("4FFA20.f3c", 0x3C23_D70A),
            ("4FFA20.f40", 0x4160_0000),
            ("4FFA20.f44", 0x4120_0000),
            ("4FFA20.f48", 0xC0C0_0000),
            ("4FFA20.f4c", 0x4100_0000),
            ("4FFA20.f50", 0x43FA_0000),
            ("4FFA20.f54", 0xBE99_999A),
            ("4FFA20.f58", 0x4620_0000),
            ("4FFA20.f5c", 0x3F93_3333),
            ("4FFA20.f60", 0x3F19_999A),
            ("4FFA20.f64", 0x3FC0_0000),
            ("4FFA20.f68", 0x4000_0000),
        ];
        for (label, want) in bits {
            assert_eq!(obs(label), [want; 7], "{label}");
        }
        assert_eq!(obs("4FFA20.c2450"), [0x3E7A_EDCB; 7]);
        assert_eq!(obs("4FFA20.c030"), [0x3E99_999A; 7]);
        assert_eq!(obs("4FFA20.c003"), [0x3CF5_C28F; 7]);
        assert_eq!(obs("4FFA20.c001"), [0x3C23_D70A; 7]);
        close(f32::from_bits(obs_one("4FFA20.c2450")), 0.24504773);
        close(f32::from_bits(obs_one("4FFA20.c003")), 0.03);
        close(f32::from_bits(obs_one("4FFA20.c001")), 0.01);
        close(f32::from_bits(obs_one("4FFA20.c030")), 0.3);
        assert_eq!(
            R635LK_4FFA20_ALT_BASE,
            f32::from_bits(obs_one("4FFA20.c2450"))
        );
        assert_eq!(
            R635LK_4FFA20_ONE_THIRD,
            f32::from_bits(obs_one("4FFA20.f30"))
        );
        assert_eq!(R635LK_4FFA20_SLOPE, f32::from_bits(obs_one("4FFA20.f34")));

        for (cur, max, want) in [
            (100, 100, (false, false)),
            (101, 100, (true, false)),
            (133, 100, (true, false)),
            (134, 100, (true, true)),
            (0, 0, (false, false)),
        ] {
            assert_eq!(r635lk_4ffa20_over(cur, max), want, "over({cur},{max})");
        }
        assert_eq!(r635lk_4ffa20_lean_base(true, 3.0), R635LK_4FFA20_ALT_BASE);
        close(
            r635lk_4ffa20_lean_base(false, 0.5),
            1.5 * R635LK_4FFA20_ONE_THIRD * R635LK_4FFA20_SLOPE,
        );
        close(r635lk_4ffa20_lean_base(false, -1.0), 0.0);
        let alt = R635LK_4FFA20_ALT_BASE;
        close(r635lk_4ffa20_decay(1.0, 0.0, 1.0, alt, 1.0), alt);
        close(
            r635lk_4ffa20_decay(1.0, 1.0, 0.5, alt, 0.2),
            1.5 * 0.125 * alt + 0.3 * 0.3 * 0.01,
        );
        close(
            r635lk_4ffa20_decay(0.0, 1.0, 0.3, alt, 0.2),
            0.1 * 0.1 * 0.01,
        );
        let rolls = [
            (true, 0, false, -25),
            (false, 5, false, -50),
            (false, 0, false, -75),
            (true, 0, true, -50),
            (false, 5, true, -100),
            (false, 0, true, -150),
        ];
        for (k8, v5, over, want) in rolls {
            assert_eq!(
                r635lk_4ffa20_roll_delta(k8, v5, over),
                want,
                "{k8},{v5},{over}"
            );
        }
        for (cur, mode, want) in [
            (0, 0, 1),
            (0, 1, 3),
            (0, 2, 4),
            (382, 1, 384),
            (383, 2, 384),
            (383, 0, 384),
            (0, -1, 1),
            (10, 1, 13),
        ] {
            assert_eq!(r635lk_4ffa20_queue_step(cur, mode), want, "{cur},{mode}");
        }
        assert_eq!(r635lk_4ffa20_hold(100, 120, 0, 10, true), Some(130));
        assert_eq!(r635lk_4ffa20_hold(100, 300, 0, 0, true), Some(300));
        assert_eq!(r635lk_4ffa20_hold(500, 400, 0, 10, true), None);
        assert_eq!(r635lk_4ffa20_hold(130, 120, 50, 10, true), None);
        assert_eq!(r635lk_4ffa20_hold(100, 50, 80, 0, true), None);
        assert_eq!(r635lk_4ffa20_hold(100, 120, 0, 10, false), None);
        assert_eq!(obs_one("4FFA20.7c4d84"), 1);
    }

    #[test]
    fn r635lk_4bd440_panel() {
        assert_eq!(obs("4BD440.7c4bf4"), [0; 7]);
        assert_eq!(obs("4BD440.82651c"), [0; 7]);
        assert_eq!(obs("4BD440.741404"), [0; 7]);
        assert_eq!(obs("4BD440.7c4d24"), [0; 7]);
        assert_eq!(obs("4BD440.7c4bec"), [0; 7]);
        assert_eq!(obs("4BD440.7c4cac"), [0; 7]);
        assert_eq!(obs("4BD440.7c4cb1"), [0; 7]);
        assert_eq!(obs("4BD440.5b9a38"), [0x02FF_0317; 7]);
        assert_eq!(obs("4BD440.5b9a3c"), [0x0233_0232; 7]);
        assert_eq!(obs("4BD440.5b9a40"), [0x0003_0005; 7]);
        assert_eq!(obs("4BD440.5b9a44"), [0x0005_0005; 7]);
        assert_eq!(obs("4BD440.caaaa"), [0xFF00_AAAA; 7]);
        assert_eq!(obs("4BD440.c0000aa"), [0xFF00_00AA; 7]);
        assert_eq!(obs("4BD440.c7f"), [0x7F00_0000; 7]);
        assert_eq!(obs("4BD440.c4a96"), [0xFF00_4A96; 7]);
        assert_eq!(obs("4BD440.cf9d5"), [0xFF34_F9D5; 7]);
        assert_eq!(obs("4BD440.c7c6b"), [0xFF1A_7C6B; 7]);
        assert_eq!(obs("4BD440.c800000"), [0xFF80_0000; 7]);
        assert_eq!(obs("4BD440.cffff"), [0xFFFF_FFFF; 7]);

        let mut words = [0u16; 8];
        for (i, label) in [
            "4BD440.5b9a38",
            "4BD440.5b9a3c",
            "4BD440.5b9a40",
            "4BD440.5b9a44",
        ]
        .iter()
        .enumerate()
        {
            let w = obs_one(label);
            words[2 * i] = (w & 0xFFFF) as u16;
            words[2 * i + 1] = (w >> 16) as u16;
        }
        assert_eq!(words, R635LK_4BD440_TABLE);
        assert_eq!(&words[4..8], &R635LK_4BD440_LABEL_KINDS);

        let phases = [
            ((2u16, 660u16, 10u16), (3u16, 680u16)),
            ((2, 670, 10), (3, 680)),
            ((2, 10, 10), (2, 30)),
            ((1, 30, 10), (0, 10)),
            ((1, 40, 10), (1, 20)),
            ((1, 20, 10), (0, 10)),
            ((1, 10, 10), (0, 10)),
            ((0, 50, 10), (0, 50)),
            ((3, 680, 10), (3, 680)),
        ];
        for ((p, o, f), want) in phases {
            assert_eq!(r635lk_4bd440_phase(p, o, f), want, "{p},{o},{f}");
        }
        let sw = [
            (0u16, 0u32, 0u32, Some((0, 1, 0))),
            (2, 0, 0, Some((0, 1, 0))),
            (1, 0, 0, Some((0, 8, 0))),
            (3, 3, 0, Some((0, 6, 1))),
            (3, 0, 2, Some((0, 1, 0))),
            (3, 0, 0, Some((0, 2, 1))),
            (3, 2, 2, Some((0, 2, 1))),
            (4, 0, 0, None),
            (9, 3, 2, None),
        ];
        for (kind, mode, secret, want) in sw {
            assert_eq!(
                r635lk_4bd440_switch(kind, mode, secret),
                want,
                "{kind},{mode},{secret}"
            );
        }
        assert_eq!(r635lk_4bd440_visible_rows(5, 3), 3);
        assert_eq!(r635lk_4bd440_visible_rows(2, 5), 2);
        assert_eq!(r635lk_4bd440_visible_rows(0, 5), 0);
        assert_eq!(r635lk_4bd440_visible_rows(5, 0), 0);
        assert_eq!(r635lk_4bd440_basis(3, 16), 64);
        assert_eq!(r635lk_4bd440_basis(0, 22), 22);
        assert_eq!(r635lk_4bd440_label_advance(5, 24), 12);
        assert_eq!(r635lk_4bd440_label_advance(3, 24), 10);
        assert!(r635lk_4bd440_is_pair(2));
        assert!(r635lk_4bd440_is_pair(4));
        assert!(!r635lk_4bd440_is_pair(1));
        assert_eq!(r635lk_4bd440_label_color(true, true), 0xFF00_4A96);
        assert_eq!(r635lk_4bd440_label_color(false, true), 0xFFFF_FFFF);
        assert_eq!(r635lk_4bd440_label_color(false, false), 0xFF34_F9D5);
        assert_eq!(r635lk_4bd440_item_color(true, true), 0xFF00_4A96);
        assert_eq!(r635lk_4bd440_item_color(false, true), 0xFF80_0000);
        assert_eq!(r635lk_4bd440_item_color(false, false), 0xFF1A_7C6B);
    }

    #[test]
    fn r635lk_477950_row() {
        assert_eq!(obs("477950.729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("477950.68c300"), [0; 7]);
        assert_eq!(obs("477950.68c438"), [0; 7]);
        assert_eq!(obs("477950.68c43c"), [0; 7]);
        assert_eq!(obs("477950.7c4bb4"), [1; 7]);
        assert_eq!(obs("477950.7c4b60"), [0; 7]);
        assert_eq!(
            obs("477950.7cb094"),
            [0x10DC, 0x10DC, 0x10DC, 0x10DC, 0x10DC, 0, 0x10DC]
        );
        assert_eq!(obs("477950.8287c0"), [8; 7]);
        assert_eq!(
            obs("477950.sxy"),
            [u32::from_le_bytes([b'X', 0, b'Y', 0]); 7]
        );
        assert_eq!(
            obs("477950.szxi"),
            [u32::from_le_bytes([b'Z', 0, b'x', 0]); 7]
        );
        assert_eq!(
            obs("477950.syzi"),
            [u32::from_le_bytes([b'y', 0, b'z', 0]); 7]
        );
        assert_eq!(
            obs("477950.sst"),
            [u32::from_le_bytes([b'S', 0, b'T', 0]); 7]
        );
        assert_eq!(obs("477950.fmtd"), [u32::from_le_bytes(*b"%s %"); 7]);
        assert_eq!(obs("477950.fmtc"), [u32::from_le_bytes(*b"%s %"); 7]);
        assert_eq!(
            obs("477950.deg"),
            [u32::from_le_bytes([b'd', b'e', b'g', 0]); 7]
        );
        assert_eq!(obs("477950.fmtfull"), [u32::from_le_bytes(*b"%s %"); 7]);
        assert_eq!(obs("477950.c3d2"), [0x3D20_0000; 7]);
        assert_eq!(obs("477950.c3f16"), [0x3F16_0000; 7]);
        assert_eq!(obs("477950.c3f22"), [0x3F22_0000; 7]);
        assert_eq!(obs("477950.c3f20"), [0x3F20_0000; 7]);
        assert_eq!(obs("477950.c3f01"), [0x3F01_0000; 7]);
        assert_eq!(obs("477950.c3b80"), [0x3B80_0000; 7]);

        for (sym, label, want_addr) in R635LK_477950_NAMES {
            assert_eq!(obs_one(label), want_addr, "{sym}");
        }
        // QUADS[0] starts at the observed code constants.
        assert_eq!(R635LK_477950_QUADS[0].xy[0], obs_one("477950.c3f16"));
        assert_eq!(R635LK_477950_QUADS[0].xy[1], obs_one("477950.c3b80"));
        assert_eq!(R635LK_477950_QUADS[0].xy[2], obs_one("477950.c3f22"));
        assert_eq!(R635LK_477950_QUADS[0].xy[5], obs_one("477950.c3d2"));
        assert_eq!(R635LK_477950_QUADS[5].xy[0], obs_one("477950.c3f20"));
        assert_eq!(R635LK_477950_QUADS[8].xy[0], obs_one("477950.c3f01"));
        assert_eq!(R635LK_477950_QUADS[11].xy[1], obs_one("477950.c3b80"));
        for (i, q) in R635LK_477950_QUADS.iter().enumerate() {
            let x = |j: usize| f32::from_bits(q.xy[2 * j]);
            let y = |j: usize| f32::from_bits(q.xy[2 * j + 1]);
            assert!(x(0) < x(1), "quad {i} x0<x1");
            assert!(x(2) == x(1) && x(3) == x(0), "quad {i} x pairs");
            assert!(y(0) == y(1) && y(2) == y(3), "quad {i} y pairs");
            assert!(y(0) < y(2), "quad {i} y0<y2");
            assert!((0.0..=1.0).contains(&x(0)) && (0.0..=1.0).contains(&y(2)));
            assert_eq!(
                (q.dx2, q.dy2),
                [
                    (12, 9),
                    (12, 9),
                    (18, 9),
                    (18, 9),
                    (9, 18),
                    (9, 18),
                    (9, 12),
                    (9, 12),
                    (19, 22),
                    (19, 22),
                    (19, 22),
                    (19, 22)
                ][i]
            );
        }

        assert_eq!(r635lk_477950_type(0x1234_5601), 1);
        assert_eq!(r635lk_477950_row_index(0xA000_0000), 11);
        assert_eq!(r635lk_477950_row_index(0x0000_0001), 1);

        let glyphs: [(u32, u32); 16] = [
            ((0 << 24) | (0x80 << 16) | (0xFF << 8) | 1, 0),
            ((1 << 24) | (0x80 << 16) | (0xFF << 8) | 1, 6),
            ((3 << 24) | (0x80 << 16) | (0xFF << 8) | 1, 6),
            ((6 << 24) | (0x80 << 16) | (0xFF << 8) | 1, 1),
            ((7 << 24) | (0x80 << 16) | (0xFF << 8) | 1, 7),
            ((8 << 24) | (0x80 << 16) | (0xFF << 8) | 1, 6),
            ((0 << 24) | (0x7F << 16) | (0x00 << 8) | 1, 1),
            ((6 << 24) | (0x7F << 16) | (0x00 << 8) | 1, 0),
            ((7 << 24) | (0x7F << 16) | (0x00 << 8) | 1, 6),
            ((4 << 24) | (0x7F << 16) | (0x00 << 8) | 1, 7),
            ((4 << 24) | (0x00 << 16) | (0x12 << 8) | 1, 4),
            ((6 << 24) | (0x00 << 16) | (0x12 << 8) | 1, 2),
            ((0 << 24) | (0x00 << 16) | (0x12 << 8) | 1, 2),
            ((4 << 24) | (0xFF << 16) | (0x12 << 8) | 1, 5),
            ((6 << 24) | (0xFF << 16) | (0x12 << 8) | 1, 3),
            ((4 << 24) | (0x81 << 16) | (0x12 << 8) | 1, 8),
        ];
        for (v35, want) in glyphs {
            assert_eq!(r635lk_477950_glyph_class(v35), want, "{v35:#010x}");
        }
        // high byte 4 in 3..=5 remaps classes 0..3 to 9..11.
        assert_eq!(
            r635lk_477950_glyph_class((4 << 24) | (0x80 << 16) | (0x00 << 8) | 1),
            9
        );
        assert_eq!(
            r635lk_477950_glyph_class((4 << 24) | (0x80 << 16) | (0xFF << 8) | 1),
            6
        );
        assert_eq!(
            r635lk_477950_glyph_class((4 << 24) | (0x00 << 16) | (0x00 << 8) | 1),
            4
        );

        assert_eq!(r635lk_477950_gear_char((1 << 8) | 2), 66);
        assert_eq!(r635lk_477950_gear_char((3 << 8) | 2), 68);
        assert_eq!(r635lk_477950_dir_char((1 << 20) | 3), 50);
        assert_eq!(r635lk_477950_dir_char((8 << 20) | 3), 57);
        for (k, want) in [(0i32, -45), (1, 360), (2, 45), (3, 90), (5, 180), (8, 315)] {
            assert_eq!(r635lk_477950_angle(((k as u32) << 8) | 3), want, "k={k}");
        }
        assert_eq!(r635lk_477950_blink(0, 8), (1, false));
        assert_eq!(r635lk_477950_blink(15, 8), (16, true));
        assert_eq!(r635lk_477950_blink(29, 8), (30, true));
        assert_eq!(r635lk_477950_blink(30, 8), (0, false));
        assert_eq!(r635lk_477950_blink(29, 9), (30, false));
        // dword_729284 is dump state: 1 in six dumps and 0 in "dialog", so
        // the type-3 branch follows each dump's observed word.
        let deg_flag = obs("477950.729284");
        for (i, &v) in deg_flag.iter().enumerate() {
            assert_eq!(
                r635lk_477950_degree_branch(v),
                i != 5,
                "dump {i} ({}) flag {v}",
                R635LK_DUMPS[i]
            );
        }
        assert_eq!(
            deg_flag
                .iter()
                .filter(|&&v| r635lk_477950_degree_branch(v))
                .count(),
            6
        );
    }
}
