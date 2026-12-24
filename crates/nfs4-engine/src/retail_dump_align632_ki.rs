//! Round 632 Batch KI -- dump-numeric alignment of 12 functions (600..619 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays body, the capstone disassembly of the same
//! bytes, the byte-pinned code in the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`; every
//! read goes through the ranges map), and the numeric state extracts in
//! `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (7257 bytes total) except
//! sub_504898: its call rel32 at +0x10D..+0x10E is 0x70D1CA75 in pairfinal, 0x72F6CA75
//! in gstatecheck/gstatecheck2/inputlive/inputlive2 and 0x72C8CA75 in dialog/pause.
//! Zeroing exactly those two bytes gives the 7/7-identical masked body
//! sha256 5289549021d0b64855489e6d8e6e9e1946615311ee985a2d8ae3db6b20a62663.
//!
//! `R632KI_U32_OBS` / `R632KI_F32_OBS` / `R632KI_F64_OBS` hold the observed value in
//! each of the seven dumps in `R632KI_DUMPS` order.  The tests are table-driven over
//! those observations and the small model constants below.

#![allow(dead_code)]

pub const R632KI_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R632KiFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R632KI_FUNCS: [R632KiFn; 12] = [
    R632KiFn {
        name: "sub_40D6B0",
        ea: 0x0040_D6B0,
        size: 600,
        sha256: "e523136eb6ac6bdb98444575b56b6f19ee4678ae76d18775b56b4cd7b8c83f5b",
        fnv64: 0x3E91_321B_F117_2A33,
        semantic: "if f[+1084]<=8.9406: t=M(a1+52)*v(a1+88) (out0=v0*m0+v1*m3+v2*m6); b=|t.y|*2pi*[[a1+1140]+0x210]*0.5; if |c|>|a| or (|c|<|a| && 547600(a1+1076)<2.0): if |c|<b && |a|<b then t.y*=min(0.98,|c|/b) with a=f[1076],c=f[1084]; a1+88=M*t; otherwise untouched",
        test: "r632ki_40d6b0_axis_scale",
    },
    R632KiFn {
        name: "sub_4D09B0",
        ea: 0x004D_09B0,
        size: 600,
        sha256: "583eca55979f4f04695c6423b1a532007f9092672c92289156be37861f4ba969",
        fnv64: 0x306F_8546_567E_6134,
        semantic: "gate (BF4!=3||CB2!=0) && (BE4!=2||853B74==0||51EDA0()!=0) && 853B64+32>853B5C && 853B64-224<853B5C && byte 5AEBF0<=3; then 5BA334/338=4.5*224/4.5*144, 5BA354/374=4.5*(192+224), 5BA378/398=4.5*(48+144), 5BA394=5BA334; 469170(1,0)+9E7FEC quad+469170(1,7CB094); tiles x=224+48i,y=144 (i<3 0xFFFF0000, i=3 0xFF00FF00); last 4D0C10(72,224-12+mode_off,136,color): mode3:+0,2:+48,1:+96,0:+144; color mode0=0xA000FF00 else 0xA0FF0000",
        test: "r632ki_4d09b0_gate_layout",
    },
    R632KiFn {
        name: "sub_4F0580",
        ea: 0x004F_0580,
        size: 600,
        sha256: "5a45098999acac85849a0eb284e7d7ec693503b5642701dbb6a03f949657d959",
        fnv64: 0x360A_1B20_6268_6693,
        semantic: "per vertex copy a4; if (a8[i]&4)==0 apply 3x3 a6 then always 3x3 a7 (out0=v0*m0+v1*m3+v2*m6); 5470E0(table); each w: w<=0 -> 5BD004; else n=(int)(w*65536); r=((n*5BCFF0)>>16)+823CA0 clamped 5BCFE4, g analog 5BCFF4/823CA4/5BCFE8, b analog 5BCFF8/823CA8/5BCFEC; color=(g<<8)|5BD00C|(r<<16)|b",
        test: "r632ki_4f0580_transform_color",
    },
    R632KiFn {
        name: "sub_40C310",
        ea: 0x0040_C310,
        size: 602,
        sha256: "809a486accbaddef91cb252bfff402ab9263bd8ca0818839d185aa8a1252bd54",
        fnv64: 0xB8D8_818A_3153_B7CF,
        semantic: "null/zero -> false; if *v11==2 && state[1672]==6 && dist<15 -> true; dist<7 && state[2084]<=20.11635 && word[420]==0 && f[128]>0.5: bit0x40 set ? (tick>rec[1748] ? (*v11=2, v11[2]=tick+640, true iff state==6) : false) : (4298F0, rec[1748]=tick+24, set bit, false); gate false: clear bit, return *v11==2 && state==6 && tick>v11[2]",
        test: "r632ki_40c310_step",
    },
    R632KiFn {
        name: "sub_424B40",
        ea: 0x0042_4B40,
        size: 602,
        sha256: "38b0068c36f4e5cfdddd88353bb055c08311da2c806217608feb9d3f1c2f5e6c",
        fnv64: 0xB987_6540_DDC0_080F,
        semantic: "slot=a1[248]; 980<=slot<=1115: rand%8000>0x1F27 -> 42E1F0(kind=11,pitch=rand&0x7F,dur=rand%40+50); >0x1EDC -> kind 9,pitch=(rand&0x1F)+64,dur 50..89; slot<73||slot>1218||(126<slot<177): rand%8000>0x1E14 -> kind 2,pitch 64..95,dur 50..89; >0x1F2C -> kind 1,pitch 64,dur 30..69; param=7C4BEC==1?(a3?0xC000:0x3FFF):7C4CF4?0xC000+(rand&0x3FFF):0x2000+(rand&0x3FFF)+a2 &0xFFFF; extra rand draw when 7C4BEC!=1",
        test: "r632ki_424b40_roll_threshold",
    },
    R632KiFn {
        name: "sub_52B100",
        ea: 0x0052_B100,
        size: 602,
        sha256: "fbfc197dc142b16aef88f8f556e9779032392db485b0e723691e15aa71ff2ad0",
        fnv64: 0xBBB2_7A8C_9BCF_5EF2,
        semantic: "if byte[504]&2 -> 52B360; else if d[684]==0: if |f[1084]|>=0.5: f1084>=26.79&&604==0->604=tick-600; >=27.738->608; >=44.64->612; >=44.38->616 (all tick-600); f672+=547600(); >=402.3->620; >=400->624; >=1609.3->628; >=1000->632; else 600=tick",
        test: "r632ki_52b100_milestones",
    },
    R632KiFn {
        name: "sub_4D00B0",
        ea: 0x004D_00B0,
        size: 603,
        sha256: "3dc71b15a7763c397d5247f6e8f52565545f6e638482c8084f5ab11b420bfa06",
        fnv64: 0xB690_F213_B09B_EF39,
        semantic: "v16=min(a2,7); a3!=0: 810A7C[v16]=[a3+536], 810A9C[v16]=[a3+688], 810ABC[80*a1+10*v16]=a4, 810AE0+320*a1+40*v16=a3; mult=3.6 if d7C3DC0[24*a1] not in {0,1} && (!=4||7C3C10!=0) else 2.2369; if [a3+1460]!=0 && int[[a3+1460]+44]>0x40000000: sprintf('%d %s',(int)(f2084*mult),530080(0x386 if mph else 0x387)) plus unit 530080(0x38E) and (int)(child44*mult) else sprintf('%d %s',(int)(f2084*mult),530080(id)); else 810A7C[v16]=0; return 4*v16",
        test: "r632ki_4d00b0_row_mult",
    },
    R632KiFn {
        name: "sub_4D16B0",
        ea: 0x004D_16B0,
        size: 604,
        sha256: "7c009cbd1bc4eedaf4999a5ec7c09cc49b2d0c7f116a21501bb59b8523d76a7c",
        fnv64: 0x8A68_292A_C086_3DB0,
        semantic: "7CBACC=7CBAD0=7CBAD4=0; 54BE60(&v14)!=0 && v13 && v14: 545990,548660; dst=4EF280(); if 7C4CF4 -> 4ECCF0; copy 65 dwords a3[520..584] -> dst[2080..2344] (four 16-dword chunks +2084,+2148,+2212,+2276 plus dword +2080); if dst: 7CBAD8=a1; if 8287C0&1: 54C0B0,54C348,5553A0,4EEA10, 4690D0(*(v15+2)>>16,*(v15+4)>>16,2,4,0)->dst[7992], 9E8004(...); else 54C0B0,4EF920(a2,0,7EBADC); 7CBAD4=0,7CBACC=1, return 4D1580(); else return 64",
        test: "r632ki_4d16b0_copy_layout",
    },
    R632KiFn {
        name: "sub_504898",
        ea: 0x0050_4898,
        size: 606,
        sha256: "1a64c5cba2092de01516d72526627523e783871e44eba387ef1ef14b8cf1e226",
        fnv64: 0x3714_61BB_D7AF_A31F,
        semantic: "5C3928=640,5C392C=480,5C3930=16,5C3934=1; 5BEF98=5BEF9C=5BEF94=1; 55B0A0,5047A0,504BDC; 82879C=&Filename; 8287BC=bsf_forward(8287C0) (0->0); if 8287C0&1: 5B036C=5AF96C; 504640; 5047C0; 828820=401060; if <27058176 error CannotAllocate; 504060,4BFC90,5041C0; 51A710; 5BEF98=51A530(); 519890,51A320,51A360; 5B0830=1.0,5B0834=0.0; 54DB30(536,504720); 5C3AC8=0; 548A20; 5C397C=v8; 54F340,553D10,46D2F0,475C10(0); 473D20!=0->504530(6); 472060==0->504530(7); ...; 821564=821560; 821560 &= 0xFFFFF0FF; return masked",
        test: "r632ki_504898_startup",
    },
    R632KiFn {
        name: "sub_497E40",
        ea: 0x0049_7E40,
        size: 609,
        sha256: "8662268b0c39d6805b4c5200f990213be381557378d7e55aa31c8f734059b5d2",
        fnv64: 0xB54F_6409_5CC7_FE3F,
        semantic: "v8=a1==1?1:7C4D24; v7=4A4C50(a2,v8) (one retry); 7C4BF4 switch: 0: 741404>1 && 4A5850(0,0)==v7 -> 497DF0(10); 1: 7C4CE4==5B9E18[42*7C4C9C]: 4A5850(0,k)==v7 -> 7/8/9; 2: result=[v7+536]; 689FBC==[result+20] -> result; 7C4CE4==5BA02C[49*idx] -> 6 if eq00 else 3; [v7+684]==2 -> 3; 7C4CE4==5BA010[49*idx] -> 5 else 4; 3: 7C4CD8==0: 74140C in 3,5 -> 11; 7,9 -> 12",
        test: "r632ki_497e40_event_switch",
    },
    R632KiFn {
        name: "sub_5559A0",
        ea: 0x0055_59A0,
        size: 610,
        sha256: "d15fba7a7e541d04f9bd02c8c268c1e604523a49d5e42a37025cd60bf7d206e9",
        fnv64: 0xBAF4_331D_70A8_CD3C,
        semantic: "i=0..127 (v=i-63.5): 9EA3A8[i]=0x2C821871+i*0x00800801; 9EA5A8[i]=(rnd(v*1.772)&0x1FF)|((rnd(v*-0.3441)&0x1FF)<<11); 9EA7A4[i+1]=((rnd(v*-0.7141)&0x1FF)<<11)+(((u16)rnd(v*1.402))<<23) (round-half-up, dump-verified 128/128); 9EA144[v]=hi<<11+lo<<27 for v=-153..152 (hi=min(31,(t+4)>>3),lo=t>>3; a1==15: <<10/<<26); 9E9CD0[v] v=-131..130: a1!=15 hi=min(63,(t+2)>>2),lo=t>>2,(lo<<21)+32*hi; a1==15 hi=min(31,(t+4)>>3); 9E9800[v] v=-177..176: (lo<<16)+hi; t=clamp(2v+129,0,255)",
        test: "r632ki_5559a0_luts",
    },
    R632KiFn {
        name: "sub_556540",
        ea: 0x0055_6540,
        size: 619,
        sha256: "5da75efb003916d0f94cf10ff41fd4bcb98157c4e5ff9675a28d60238bc7cd59",
        fnv64: 0xAA3C_83F7_25E3_659F,
        semantic: "byte 9EAAE8[(u8)v0]=clamp(v0,-64,63)+64 for v0=-128..126 (index 127 untouched); 9EB6E8=15, 9EB6E4[2..8]=31, 9EB704[0..7]=47, 9EBAE4[0..127]=63; 94 recs at 5C4884[4+4k..] (v8,src,_,v7): v9=((src&0xFC00)<<6)|(src<<22); v7&0xFC00 ? fill 9EB6E4[(v7>>7)+1..] 1<<(9-v8) with v8|v9 : 9EB2E4[(v7>>2)+1..] 1<<(14-v8) with (v8-6)|v9; 128 recs at 5C4E74[4k..] (v0,src,_,v15): v15&0x8000 ? 9EB2E4[(v15>>10)+1..] 1<<(6-v0) with (v0+2)|v16 : 9EAEE4[(v15>>7)+1..] 1<<(9-v0) with (v0-1)|v16; 9EADE4[0..31]=1; 16x pair 9EAE68[i]=(0x400000*(i+1))|6, 9EAEA4[i+1]=(-0x4000000+0x400000*i)|6; 9EC2E8=1; return 64",
        test: "r632ki_556540_lookup_tables",
    },
];

pub const R632KI_TOTAL_BYTES: u32 = 7257;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R632KI_DUMPS)
// ---------------------------------------------------------------------------

pub struct R632KiU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R632KI_U32_OBS: &[R632KiU32Obs] = &[
    R632KiU32Obs {
        label: "7C4BF4",
        ea: 0x007C4BF4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "7C4CB2",
        ea: 0x007C4CB2,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "7C4BE4",
        ea: 0x007C4BE4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "853B74",
        ea: 0x00853B74,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "853B64",
        ea: 0x00853B64,
        vals: [0x200, 0x200, 0x200, 0x200, 0x200, 0x0, 0x200],
    },
    R632KiU32Obs {
        label: "853B5C",
        ea: 0x00853B5C,
        vals: [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0x0, 0x1D6],
    },
    R632KiU32Obs {
        label: "5AEBF0",
        ea: 0x005AEBF0,
        vals: [0x0, 0x1, 0x1, 0x0, 0x0, 0x4, 0x1],
    },
    R632KiU32Obs {
        label: "7CB094",
        ea: 0x007CB094,
        vals: [0x10DC, 0x10DC, 0x10DC, 0x10DC, 0x10DC, 0x0, 0x10DC],
    },
    R632KiU32Obs {
        label: "5BD004",
        ea: 0x005BD004,
        vals: [
            0xFF353877, 0xFF343775, 0xFF151741, 0xFF1E204C, 0xFF353877, 0xFF000000, 0xFF252758,
        ],
    },
    R632KiU32Obs {
        label: "5BCFF0",
        ea: 0x005BCFF0,
        vals: [0xCA, 0xCB, 0x6D, 0x9A, 0xCA, 0xFF, 0xB9],
    },
    R632KiU32Obs {
        label: "5BCFF4",
        ea: 0x005BCFF4,
        vals: [0xC7, 0xC8, 0x75, 0xA4, 0xC7, 0xFF, 0xC3],
    },
    R632KiU32Obs {
        label: "5BCFF8",
        ea: 0x005BCFF8,
        vals: [0x88, 0x8A, 0xBE, 0xB3, 0x88, 0xFF, 0xA7],
    },
    R632KiU32Obs {
        label: "823CA0",
        ea: 0x00823CA0,
        vals: [0x28, 0x15, 0x15, 0x35, 0x24, 0x0, 0x25],
    },
    R632KiU32Obs {
        label: "823CA4",
        ea: 0x00823CA4,
        vals: [0x2A, 0x17, 0x17, 0x38, 0x26, 0x0, 0x27],
    },
    R632KiU32Obs {
        label: "823CA8",
        ea: 0x00823CA8,
        vals: [0x5B, 0x41, 0x41, 0x77, 0x53, 0x0, 0x58],
    },
    R632KiU32Obs {
        label: "5BCFE4",
        ea: 0x005BCFE4,
        vals: [0xFF, 0xFF, 0x82, 0xB8, 0xFF, 0xFF, 0xDE],
    },
    R632KiU32Obs {
        label: "5BCFE8",
        ea: 0x005BCFE8,
        vals: [0xFF, 0xFF, 0x8C, 0xC4, 0xFF, 0xFF, 0xEA],
    },
    R632KiU32Obs {
        label: "5BCFEC",
        ea: 0x005BCFEC,
        vals: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
    },
    R632KiU32Obs {
        label: "5BD00C",
        ea: 0x005BD00C,
        vals: [
            0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000,
        ],
    },
    R632KiU32Obs {
        label: "7C4BEC",
        ea: 0x007C4BEC,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "7C4CF4",
        ea: 0x007C4CF4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "5CF0BC",
        ea: 0x005CF0BC,
        vals: [0x5, 0x5, 0x5, 0x5, 0x5, 0xFFFFFFFF, 0x5],
    },
    R632KiU32Obs {
        label: "7C3C10",
        ea: 0x007C3C10,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "7C3DC0[0]",
        ea: 0x007C3DC0,
        vals: [0x4, 0x4, 0x4, 0x4, 0x4, 0x4, 0x4],
    },
    R632KiU32Obs {
        label: "7C3DC0[24]",
        ea: 0x007C3E20,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1],
    },
    R632KiU32Obs {
        label: "7C3DC0[48]",
        ea: 0x007C3E80,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1],
    },
    R632KiU32Obs {
        label: "7C3DC0[72]",
        ea: 0x007C3EE0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "7C3DC0[96]",
        ea: 0x007C3F40,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "7C3DC0[120]",
        ea: 0x007C3FA0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "8287C0",
        ea: 0x008287C0,
        vals: [0x8, 0x8, 0x8, 0x8, 0x8, 0x8, 0x8],
    },
    R632KiU32Obs {
        label: "7CBACC",
        ea: 0x007CBACC,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1],
    },
    R632KiU32Obs {
        label: "7CBAD0",
        ea: 0x007CBAD0,
        vals: [
            0x5DB1408, 0x3421408, 0x34D1408, 0x3441408, 0x3421408, 0x0, 0x33A1408,
        ],
    },
    R632KiU32Obs {
        label: "7CBAD4",
        ea: 0x007CBAD4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "7CBAD8",
        ea: 0x007CBAD8,
        vals: [0x10D1, 0x10D1, 0x10D1, 0x10D1, 0x10D1, 0x0, 0x10D1],
    },
    R632KiU32Obs {
        label: "8287BC",
        ea: 0x008287BC,
        vals: [0x3, 0x3, 0x3, 0x3, 0x3, 0x3, 0x3],
    },
    R632KiU32Obs {
        label: "82879C",
        ea: 0x0082879C,
        vals: [
            0x82850C, 0x82850C, 0x82850C, 0x82850C, 0x82850C, 0x82850C, 0x82850C,
        ],
    },
    R632KiU32Obs {
        label: "5B036C",
        ea: 0x005B036C,
        vals: [
            0x5AEF6C, 0x5AEF6C, 0x5AEF6C, 0x5AEF6C, 0x5AEF6C, 0x5AEF6C, 0x5AEF6C,
        ],
    },
    R632KiU32Obs {
        label: "5BEF98",
        ea: 0x005BEF98,
        vals: [0x12, 0x12, 0x12, 0x12, 0x12, 0x15, 0x12],
    },
    R632KiU32Obs {
        label: "5BEF9C",
        ea: 0x005BEF9C,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1],
    },
    R632KiU32Obs {
        label: "5BEF94",
        ea: 0x005BEF94,
        vals: [0x12, 0x12, 0x12, 0x12, 0x12, 0x1, 0x12],
    },
    R632KiU32Obs {
        label: "5C3928",
        ea: 0x005C3928,
        vals: [0x280, 0x280, 0x280, 0x280, 0x280, 0x280, 0x280],
    },
    R632KiU32Obs {
        label: "5C392C",
        ea: 0x005C392C,
        vals: [0x1E0, 0x1E0, 0x1E0, 0x1E0, 0x1E0, 0x1E0, 0x1E0],
    },
    R632KiU32Obs {
        label: "5C3930",
        ea: 0x005C3930,
        vals: [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10],
    },
    R632KiU32Obs {
        label: "5C3934",
        ea: 0x005C3934,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x5, 0x1],
    },
    R632KiU32Obs {
        label: "828820",
        ea: 0x00828820,
        vals: [
            0x3FFFF70, 0x3FFFF70, 0x3FFFF70, 0x3FFFF70, 0x3FFFF70, 0x3FFFF70, 0x3FFFF70,
        ],
    },
    R632KiU32Obs {
        label: "821560",
        ea: 0x00821560,
        vals: [0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F],
    },
    R632KiU32Obs {
        label: "821564",
        ea: 0x00821564,
        vals: [0x37F, 0x37F, 0x37F, 0x37F, 0x37F, 0x37F, 0x37F],
    },
    R632KiU32Obs {
        label: "7C4D24",
        ea: 0x007C4D24,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "7C4CE4",
        ea: 0x007C4CE4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "7C4C9C",
        ea: 0x007C4C9C,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "741404",
        ea: 0x00741404,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "74140C",
        ea: 0x0074140C,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "7C4CD8",
        ea: 0x007C4CD8,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "689FBC",
        ea: 0x00689FBC,
        vals: [0x16, 0x16, 0x16, 0x16, 0x16, 0x16, 0x16],
    },
    R632KiU32Obs {
        label: "5B9E18[0]",
        ea: 0x005B9E18,
        vals: [0x5, 0x5, 0x5, 0x5, 0x5, 0x5, 0x5],
    },
    R632KiU32Obs {
        label: "5BA02C[0]",
        ea: 0x005BA02C,
        vals: [0x7, 0x7, 0x7, 0x7, 0x7, 0x7, 0x7],
    },
    R632KiU32Obs {
        label: "5BA010[0]",
        ea: 0x005BA010,
        vals: [0x5, 0x5, 0x5, 0x5, 0x5, 0x5, 0x5],
    },
    R632KiU32Obs {
        label: "9EA3A8[0]",
        ea: 0x009EA3A8,
        vals: [
            0x2C821871, 0x2C821871, 0x2C821871, 0x2C821871, 0x2C821871, 0x2C821871, 0x2C821871,
        ],
    },
    R632KiU32Obs {
        label: "9EA3A8[127]",
        ea: 0x009EA5A4,
        vals: [
            0x6C0610F0, 0x6C0610F0, 0x6C0610F0, 0x6C0610F0, 0x6C0610F0, 0x6C0610F0, 0x6C0610F0,
        ],
    },
    R632KiU32Obs {
        label: "9EA5A8[0]",
        ea: 0x009EA5A8,
        vals: [0xB18F, 0xB18F, 0xB18F, 0xB18F, 0xB18F, 0xB18F, 0xB18F],
    },
    R632KiU32Obs {
        label: "9EA7A4[1]",
        ea: 0x009EA7A8,
        vals: [
            0xD3816800, 0xD3816800, 0xD3816800, 0xD3816800, 0xD3816800, 0xD3816800, 0xD3816800,
        ],
    },
    R632KiU32Obs {
        label: "9EA144[-153]",
        ea: 0x009E9EE0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "9EA144[152]",
        ea: 0x009EA3A4,
        vals: [
            0xF800F800, 0xF800F800, 0xF800F800, 0xF800F800, 0xF800F800, 0xF800F800, 0xF800F800,
        ],
    },
    R632KiU32Obs {
        label: "9E9CD0[-131]",
        ea: 0x009E9AC4,
        vals: [
            0x1F001F, 0x1F001F, 0x1F001F, 0x1F001F, 0x1F001F, 0x1F001F, 0x1F001F,
        ],
    },
    R632KiU32Obs {
        label: "9E9800[-177]",
        ea: 0x009E953C,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KiU32Obs {
        label: "9EAAE8[0]",
        ea: 0x009EAAE8,
        vals: [0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40],
    },
    R632KiU32Obs {
        label: "9EAAE8[255]",
        ea: 0x009EABE7,
        vals: [0x3F, 0x3F, 0x3F, 0x3F, 0x3F, 0x3F, 0x3F],
    },
    R632KiU32Obs {
        label: "9EB6E4[17]",
        ea: 0x009EB728,
        vals: [
            0x820008, 0x820008, 0x820008, 0x820008, 0x820008, 0x820008, 0x820008,
        ],
    },
    R632KiU32Obs {
        label: "9EB2E4[33]",
        ea: 0x009EB368,
        vals: [
            0x8A0008, 0x8A0008, 0x8A0008, 0x8A0008, 0x8A0008, 0x8A0008, 0x8A0008,
        ],
    },
    R632KiU32Obs {
        label: "9EAEE4[33]",
        ea: 0x009EAF68,
        vals: [
            0x4810008, 0x4810008, 0x4810008, 0x4810008, 0x4810008, 0x4810008, 0x4810008,
        ],
    },
    R632KiU32Obs {
        label: "9EAE68[0]",
        ea: 0x009EAE68,
        vals: [
            0x400006, 0x400006, 0x400006, 0x400006, 0x400006, 0x400006, 0x400006,
        ],
    },
    R632KiU32Obs {
        label: "9EAEA4[1]",
        ea: 0x009EAEA8,
        vals: [
            0xFC000006, 0xFC000006, 0xFC000006, 0xFC000006, 0xFC000006, 0xFC000006, 0xFC000006,
        ],
    },
    R632KiU32Obs {
        label: "9EADE4[1]",
        ea: 0x009EADE8,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1],
    },
    R632KiU32Obs {
        label: "9EC2E8",
        ea: 0x009EC2E8,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1],
    },
    R632KiU32Obs {
        label: "5C4884[0]",
        ea: 0x005C4884,
        vals: [0x2, 0x2, 0x2, 0x2, 0x2, 0x2, 0x2],
    },
    R632KiU32Obs {
        label: "5C4884[1]",
        ea: 0x005C4888,
        vals: [0xFE00, 0xFE00, 0xFE00, 0xFE00, 0xFE00, 0xFE00, 0xFE00],
    },
    R632KiU32Obs {
        label: "5C4884[3]",
        ea: 0x005C4890,
        vals: [0x8000, 0x8000, 0x8000, 0x8000, 0x8000, 0x8000, 0x8000],
    },
    R632KiU32Obs {
        label: "5C4884[4]",
        ea: 0x005C4894,
        vals: [0x3, 0x3, 0x3, 0x3, 0x3, 0x3, 0x3],
    },
    R632KiU32Obs {
        label: "5C4890[4]",
        ea: 0x005C48A0,
        vals: [0xC000, 0xC000, 0xC000, 0xC000, 0xC000, 0xC000, 0xC000],
    },
    R632KiU32Obs {
        label: "5C4E74[0]",
        ea: 0x005C4E74,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x6, 0x6],
    },
    R632KiU32Obs {
        label: "5C4E80[0]",
        ea: 0x005C4E80,
        vals: [0xD000, 0xD000, 0xD000, 0xD000, 0xD000, 0xD000, 0xD000],
    },
];

pub struct R632KiF32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub bits: [u32; 7],
}

pub const R632KI_F32_OBS: &[R632KiF32Obs] = &[
    R632KiF32Obs {
        label: "591548",
        ea: 0x00591548,
        bits: [
            0x40C90FDB, 0x40C90FDB, 0x40C90FDB, 0x40C90FDB, 0x40C90FDB, 0x40C90FDB, 0x40C90FDB,
        ],
    },
    R632KiF32Obs {
        label: "591558",
        ea: 0x00591558,
        bits: [
            0x3F7AE148, 0x3F7AE148, 0x3F7AE148, 0x3F7AE148, 0x3F7AE148, 0x3F7AE148, 0x3F7AE148,
        ],
    },
    R632KiF32Obs {
        label: "7CB088",
        ea: 0x007CB088,
        bits: [
            0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000,
        ],
    },
    R632KiF32Obs {
        label: "7CB08C",
        ea: 0x007CB08C,
        bits: [
            0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000,
        ],
    },
    R632KiF32Obs {
        label: "59979B",
        ea: 0x0059979B,
        bits: [
            0x43400000, 0x43400000, 0x43400000, 0x43400000, 0x43400000, 0x43400000, 0x43400000,
        ],
    },
    R632KiF32Obs {
        label: "59979F",
        ea: 0x0059979F,
        bits: [
            0x42400000, 0x42400000, 0x42400000, 0x42400000, 0x42400000, 0x42400000, 0x42400000,
        ],
    },
    R632KiF32Obs {
        label: "5997A3",
        ea: 0x005997A3,
        bits: [
            0x42C00000, 0x42C00000, 0x42C00000, 0x42C00000, 0x42C00000, 0x42C00000, 0x42C00000,
        ],
    },
    R632KiF32Obs {
        label: "5997A7",
        ea: 0x005997A7,
        bits: [
            0x43100000, 0x43100000, 0x43100000, 0x43100000, 0x43100000, 0x43100000, 0x43100000,
        ],
    },
    R632KiF32Obs {
        label: "5997AB",
        ea: 0x005997AB,
        bits: [
            0xC1000000, 0xC1000000, 0xC1000000, 0xC1000000, 0xC1000000, 0xC1000000, 0xC1000000,
        ],
    },
    R632KiF32Obs {
        label: "5997AF",
        ea: 0x005997AF,
        bits: [
            0xC1400000, 0xC1400000, 0xC1400000, 0xC1400000, 0xC1400000, 0xC1400000, 0xC1400000,
        ],
    },
    R632KiF32Obs {
        label: "59A35C",
        ea: 0x0059A35C,
        bits: [
            0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000,
        ],
    },
    R632KiF32Obs {
        label: "5CCA1C",
        ea: 0x005CCA1C,
        bits: [
            0x41A0EE49, 0x41A0EE49, 0x41A0EE49, 0x41A0EE49, 0x41A0EE49, 0x00000000, 0x41A0EE49,
        ],
    },
    R632KiF32Obs {
        label: "59F058",
        ea: 0x0059F058,
        bits: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R632KiF32Obs {
        label: "5B0830",
        ea: 0x005B0830,
        bits: [
            0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000,
        ],
    },
    R632KiF32Obs {
        label: "5B0834",
        ea: 0x005B0834,
        bits: [
            0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x00000000,
        ],
    },
];

pub struct R632KiF64Obs {
    pub label: &'static str,
    pub ea: u32,
    pub bits: [u64; 7],
}

pub const R632KI_F64_OBS: &[R632KiF64Obs] = &[
    R632KiF64Obs {
        label: "591550",
        ea: 0x00591550,
        bits: [
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
        ],
    },
    R632KiF64Obs {
        label: "591560",
        ea: 0x00591560,
        bits: [
            0x4000000000000000,
            0x4000000000000000,
            0x4000000000000000,
            0x4000000000000000,
            0x4000000000000000,
            0x4000000000000000,
            0x4000000000000000,
        ],
    },
    R632KiF64Obs {
        label: "5914A8",
        ea: 0x005914A8,
        bits: [
            0x402E000000000000,
            0x402E000000000000,
            0x402E000000000000,
            0x402E000000000000,
            0x402E000000000000,
            0x402E000000000000,
            0x402E000000000000,
        ],
    },
    R632KiF64Obs {
        label: "5914B0",
        ea: 0x005914B0,
        bits: [
            0x401C000000000000,
            0x401C000000000000,
            0x401C000000000000,
            0x401C000000000000,
            0x401C000000000000,
            0x401C000000000000,
            0x401C000000000000,
        ],
    },
    R632KiF64Obs {
        label: "5914B8",
        ea: 0x005914B8,
        bits: [
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
        ],
    },
    R632KiF64Obs {
        label: "5AA29C",
        ea: 0x005AA29C,
        bits: [
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
        ],
    },
    R632KiF64Obs {
        label: "5AA27C",
        ea: 0x005AA27C,
        bits: [
            0xBFD605BC01A36E2F,
            0xBFD605BC01A36E2F,
            0xBFD605BC01A36E2F,
            0xBFD605BC01A36E2F,
            0xBFD605BC01A36E2F,
            0xBFD605BC01A36E2F,
            0xBFD605BC01A36E2F,
        ],
    },
    R632KiF64Obs {
        label: "5AA28C",
        ea: 0x005AA28C,
        bits: [
            0x3FF66E978D4FDF3B,
            0x3FF66E978D4FDF3B,
            0x3FF66E978D4FDF3B,
            0x3FF66E978D4FDF3B,
            0x3FF66E978D4FDF3B,
            0x3FF66E978D4FDF3B,
            0x3FF66E978D4FDF3B,
        ],
    },
    R632KiF64Obs {
        label: "5AA284",
        ea: 0x005AA284,
        bits: [
            0x3FFC5A1CAC083127,
            0x3FFC5A1CAC083127,
            0x3FFC5A1CAC083127,
            0x3FFC5A1CAC083127,
            0x3FFC5A1CAC083127,
            0x3FFC5A1CAC083127,
            0x3FFC5A1CAC083127,
        ],
    },
    R632KiF64Obs {
        label: "5AA294",
        ea: 0x005AA294,
        bits: [
            0xBFE6D9E83E425AEE,
            0xBFE6D9E83E425AEE,
            0xBFE6D9E83E425AEE,
            0xBFE6D9E83E425AEE,
            0xBFE6D9E83E425AEE,
            0xBFE6D9E83E425AEE,
            0xBFE6D9E83E425AEE,
        ],
    },
];

// ---------------------------------------------------------------------------
// Models.  Constants below are the dumped bits (see R632KI_*_OBS).
// ---------------------------------------------------------------------------

pub const R632KI_40D6B0_GUARD: f32 = f32::from_bits(0x410F0CB3); // 8.9406004
pub const R632KI_40D6B0_TAU: f32 = f32::from_bits(0x40C90FDB); // 6.2831855
pub const R632KI_40D6B0_MIN: f32 = f32::from_bits(0x3F7AE148); // 0.98
pub const R632KI_40D6B0_NOISE: f64 = 2.0;

pub fn r632ki_40d6b0_rot(m: &[f32; 9], v: [f32; 3]) -> [f32; 3] {
    [
        v[0] * m[0] + v[1] * m[3] + v[2] * m[6],
        v[0] * m[1] + v[1] * m[4] + v[2] * m[7],
        v[0] * m[2] + v[1] * m[5] + v[2] * m[8],
    ]
}

pub fn r632ki_40d6b0_bound(y: f32, child210: f32) -> f32 {
    y.abs() * R632KI_40D6B0_TAU * child210 * 0.5
}

/// |c| and |a| gate; returns the post-mid-transform y.
pub fn r632ki_40d6b0_scaled_y(y: f32, a: f32, c: f32, child210: f32) -> f32 {
    let b = r632ki_40d6b0_bound(y, child210);
    if c.abs() < b && a.abs() < b {
        y * (c.abs() / b).min(R632KI_40D6B0_MIN)
    } else {
        y
    }
}

pub fn r632ki_40d6b0_apply(
    m: &[f32; 9],
    v: [f32; 3],
    a: f32,
    c: f32,
    child210: f32,
    noise: f64,
) -> [f32; 3] {
    if c > R632KI_40D6B0_GUARD {
        return v;
    }
    let mut mid = r632ki_40d6b0_rot(m, v);
    let scale = if c.abs() > a.abs() {
        true
    } else if c.abs() < a.abs() {
        noise < R632KI_40D6B0_NOISE
    } else {
        false
    };
    if scale {
        mid[1] = r632ki_40d6b0_scaled_y(mid[1], a, c, child210);
    }
    r632ki_40d6b0_rot(m, mid)
}

pub fn r632ki_4d09b0_gate(
    b_f4: u32,
    b_cb2: u8,
    b_e4: u32,
    b_374: u32,
    sub_51eda0: bool,
    b_64: u32,
    b_5c: u32,
    aebf0: u8,
) -> bool {
    let base = b_64 as i32;
    let tick = b_5c as i32;
    (b_f4 != 3 || b_cb2 != 0)
        && (b_e4 != 2 || b_374 == 0 || sub_51eda0)
        && base + 32 > tick
        && base - 224 < tick
        && aebf0 <= 3
}

pub fn r632ki_4d09b0_dims(sx: f32, sy: f32) -> ([f32; 2], [f32; 2]) {
    (
        [sx * 224.0, sy * 144.0],
        [sx * (192.0 + 224.0), sy * (48.0 + 144.0)],
    )
}

pub fn r632ki_4d09b0_tile_x(i: usize) -> f32 {
    224.0 + 48.0 * i as f32
}

pub fn r632ki_4d09b0_tile_color(i: usize) -> u32 {
    if i == 3 {
        0xFF00_FF00
    } else {
        0xFFFF_0000
    }
}

pub fn r632ki_4d09b0_last_x(mode: u8) -> f32 {
    224.0
        + match mode {
            2 => 48.0,
            1 => 96.0,
            0 => 144.0,
            _ => 0.0,
        }
}

pub fn r632ki_4d09b0_last_color(mode: u8) -> u32 {
    if mode == 0 {
        0xA000_FF00
    } else {
        0xA0FF_0000
    }
}

#[derive(Clone, Copy, Debug)]
pub struct R632Ki4fLut {
    pub inv: f32,
    pub rsc: u32,
    pub gsc: u32,
    pub bsc: u32,
    pub rbase: u32,
    pub gbase: u32,
    pub bbase: u32,
    pub rmax: u32,
    pub gmax: u32,
    pub bmax: u32,
    pub alpha: u32,
    pub zero: u32,
}

pub const R632KI_4F_LUTS: [R632Ki4fLut; 7] = [
    R632Ki4fLut {
        inv: 65536.0,
        rsc: 0xCA,
        gsc: 0xC7,
        bsc: 0x88,
        rbase: 0x28,
        gbase: 0x2A,
        bbase: 0x5B,
        rmax: 0xFF,
        gmax: 0xFF,
        bmax: 0xFF,
        alpha: 0xFF00_0000,
        zero: 0xFF35_3877,
    },
    R632Ki4fLut {
        inv: 65536.0,
        rsc: 0xCB,
        gsc: 0xC8,
        bsc: 0x8A,
        rbase: 0x15,
        gbase: 0x17,
        bbase: 0x41,
        rmax: 0xFF,
        gmax: 0xFF,
        bmax: 0xFF,
        alpha: 0xFF00_0000,
        zero: 0xFF34_3775,
    },
    R632Ki4fLut {
        inv: 65536.0,
        rsc: 0x6D,
        gsc: 0x75,
        bsc: 0xBE,
        rbase: 0x15,
        gbase: 0x17,
        bbase: 0x41,
        rmax: 0x82,
        gmax: 0x8C,
        bmax: 0xFF,
        alpha: 0xFF00_0000,
        zero: 0xFF15_1741,
    },
    R632Ki4fLut {
        inv: 65536.0,
        rsc: 0x9A,
        gsc: 0xA4,
        bsc: 0xB3,
        rbase: 0x35,
        gbase: 0x38,
        bbase: 0x77,
        rmax: 0xB8,
        gmax: 0xC4,
        bmax: 0xFF,
        alpha: 0xFF00_0000,
        zero: 0xFF1E_204C,
    },
    R632Ki4fLut {
        inv: 65536.0,
        rsc: 0xCA,
        gsc: 0xC7,
        bsc: 0x88,
        rbase: 0x24,
        gbase: 0x26,
        bbase: 0x53,
        rmax: 0xFF,
        gmax: 0xFF,
        bmax: 0xFF,
        alpha: 0xFF00_0000,
        zero: 0xFF35_3877,
    },
    R632Ki4fLut {
        inv: 65536.0,
        rsc: 0xFF,
        gsc: 0xFF,
        bsc: 0xFF,
        rbase: 0x00,
        gbase: 0x00,
        bbase: 0x00,
        rmax: 0xFF,
        gmax: 0xFF,
        bmax: 0xFF,
        alpha: 0xFF00_0000,
        zero: 0xFF00_0000,
    },
    R632Ki4fLut {
        inv: 65536.0,
        rsc: 0xB9,
        gsc: 0xC3,
        bsc: 0xA7,
        rbase: 0x25,
        gbase: 0x27,
        bbase: 0x58,
        rmax: 0xDE,
        gmax: 0xEA,
        bmax: 0xFF,
        alpha: 0xFF00_0000,
        zero: 0xFF25_2758,
    },
];

/// (dump index, w bits, packed colour) pairs read off the seven dumps.
pub const R632KI_4F_PROBES: [(usize, u32, u32); 14] = [
    (0, 0x3F00_0000, 0xFF8D_8D9F),
    (0, 0x447A_0000, 0xFFFF_FFFF),
    (1, 0x3F00_0000, 0xFF7A_7B86),
    (1, 0x447A_0000, 0xFFFF_FFFF),
    (2, 0x3F00_0000, 0xFF4B_51A0),
    (2, 0x447A_0000, 0xFF82_8CFF),
    (3, 0x3F00_0000, 0xFF82_8AD0),
    (3, 0x447A_0000, 0xFFB8_C4FF),
    (4, 0x3F00_0000, 0xFF89_8997),
    (4, 0x447A_0000, 0xFFFF_FFFF),
    (5, 0x3F00_0000, 0xFF7F_7F7F),
    (5, 0x447A_0000, 0xFFFF_FFFF),
    (6, 0x3F00_0000, 0xFF81_88AB),
    (6, 0x447A_0000, 0xFFDE_EAFF),
];

pub fn r632ki_4f0580_xform(v: [f32; 3], m: &[f32; 9]) -> [f32; 3] {
    r632ki_40d6b0_rot(m, v)
}

pub fn r632ki_4f0580_transform(flag: u8, v: [f32; 3], a6: &[f32; 9], a7: &[f32; 9]) -> [f32; 3] {
    let o = if flag & 4 == 0 {
        r632ki_4f0580_xform(v, a6)
    } else {
        v
    };
    r632ki_4f0580_xform(o, a7)
}

pub fn r632ki_4f0580_color(w: f32, l: &R632Ki4fLut) -> u32 {
    if w <= 0.0 {
        return l.zero;
    }
    let n = (w * l.inv) as i32 as u32;
    let r = ((n.wrapping_mul(l.rsc) >> 16).wrapping_add(l.rbase)).min(l.rmax);
    let g = ((n.wrapping_mul(l.gsc) >> 16).wrapping_add(l.gbase)).min(l.gmax);
    let b = ((n.wrapping_mul(l.bsc) >> 16).wrapping_add(l.bbase)).min(l.bmax);
    (g << 8) | l.alpha | (r << 16) | b
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R632Ki40cIn {
    pub present: bool,
    pub v11_is2: bool,
    pub state_is6: bool,
    pub dist: f32,
    pub state2084: f32,
    pub word420: u16,
    pub f128: f32,
    pub armed: bool,
    pub tick: u32,
    pub rec: u32,
    pub deadline: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R632Ki40cOut {
    pub ret: bool,
    pub v11_is2: bool,
    pub armed: bool,
    pub rec: u32,
    pub deadline: u32,
}

pub const R632KI_40C310_CLOSE: f64 = 15.0;
pub const R632KI_40C310_GATE: f64 = 7.0;
pub const R632KI_40C310_F128: f64 = 0.5;
pub const R632KI_40C310_CAP: f32 = f32::from_bits(0x41A0_EE49); // 20.11635
pub const R632KI_40C310_ARM: u32 = 24;
pub const R632KI_40C310_FIRE: u32 = 640;

pub fn r632ki_40c310_decide(i: R632Ki40cIn) -> R632Ki40cOut {
    let mut o = R632Ki40cOut {
        ret: false,
        v11_is2: i.v11_is2,
        armed: i.armed,
        rec: i.rec,
        deadline: i.deadline,
    };
    if !i.present {
        return o;
    }
    if i.v11_is2 && i.state_is6 && (i.dist as f64) < R632KI_40C310_CLOSE {
        o.ret = true;
        return o;
    }
    let gate = (i.dist as f64) < R632KI_40C310_GATE
        && (i.state2084 as f64) <= (R632KI_40C310_CAP as f64)
        && i.word420 == 0
        && (i.f128 as f64) > R632KI_40C310_F128;
    if gate {
        if i.armed {
            if i.tick > i.rec {
                o.v11_is2 = true;
                o.deadline = i.tick.wrapping_add(R632KI_40C310_FIRE);
                o.ret = i.state_is6;
            }
        } else {
            o.rec = i.tick.wrapping_add(R632KI_40C310_ARM);
            o.armed = true;
        }
    } else {
        o.armed = false;
        o.ret = o.v11_is2 && i.state_is6 && i.tick > i.deadline;
    }
    o
}

pub const R632KI_424B40_MOD: u32 = 8000;
pub const R632KI_424B40_LIMITS: [u32; 4] = [0x1F27, 0x1EDC, 0x1E14, 0x1F2C];

pub fn r632ki_424b40_special(slot: i32) -> bool {
    (980..=1115).contains(&slot)
}

pub fn r632ki_424b40_body(slot: i32) -> bool {
    slot < 73 || slot > 1218 || (126 < slot && slot < 177)
}

pub fn r632ki_424b40_roll(x: u32) -> u32 {
    x % R632KI_424B40_MOD
}

pub fn r632ki_424b40_hit(roll: u32, limit: u32) -> bool {
    roll > limit
}

pub fn r632ki_424b40_pitch(kind: u32, rnd: u32) -> u8 {
    match kind {
        11 => (rnd & 0x7F) as u8,
        9 | 2 => ((rnd & 0x1F) + 64) as u8,
        1 => 64,
        _ => 0,
    }
}

pub fn r632ki_424b40_duration(kind: u32, rnd: u32) -> u32 {
    match kind {
        1 => rnd % 40 + 30,
        _ => rnd % 40 + 50,
    }
}

pub fn r632ki_424b40_param_fixed(a3_nonzero: bool) -> u32 {
    if a3_nonzero {
        0xC000
    } else {
        0x3FFF
    }
}

pub fn r632ki_424b40_param_body(flag_7c4cf4: bool, rnd: u32, a2: u32) -> u32 {
    let base = if flag_7c4cf4 { 0xC000u32 } else { 0x2000u32 };
    base.wrapping_add(rnd & 0x3FFF).wrapping_add(a2) & 0xFFFF
}

pub const R632KI_52B100_FLOOR: f32 = f32::from_bits(0x3F00_0000);

/// (field offset, threshold bits) in code order from the decompiled body.
pub const R632KI_52B100_RPM: [(u32, u32); 4] = [
    (604, 0x41D6_51EC),
    (608, 0x41DD_E76D),
    (612, 0x4232_8F5C),
    (616, 0x4231_851F),
];

pub const R632KI_52B100_DIST: [(u32, u32); 4] = [
    (620, 0x43C9_2666),
    (624, 0x43C8_0000),
    (628, 0x44C9_299A),
    (632, 0x447A_0000),
];

pub fn r632ki_52b100_active(flag504_bit2: bool, d684: u32, f1084: f32) -> bool {
    !flag504_bit2 && d684 == 0 && f1084.abs() >= R632KI_52B100_FLOOR
}

pub fn r632ki_52b100_due(val: f32, threshold_bits: u32) -> bool {
    (val as f64) >= (f32::from_bits(threshold_bits) as f64)
}

pub const R632KI_4D00B0_FORMAT: &str = "%d %s";
pub const R632KI_4D00B0_UNIT: u32 = 0x38E;
pub const R632KI_4D00B0_ID_MPH: u32 = 0x386;
pub const R632KI_4D00B0_ID_KPH: u32 = 0x387;
pub const R632KI_4D00B0_KPH_MULT: f32 = f32::from_bits(0x400F_295F); // 2.2369
pub const R632KI_4D00B0_MPH_MULT: f32 = f32::from_bits(0x4066_6666); // 3.6

pub fn r632ki_4d00b0_slot(a2: i32) -> usize {
    if a2 >= 8 {
        7
    } else {
        a2 as usize
    }
}

pub fn r632ki_4d00b0_mult(policy: u32, flag_7c3c10: u32) -> f32 {
    if policy != 0 && policy != 1 && (policy != 4 || flag_7c3c10 != 0) {
        R632KI_4D00B0_MPH_MULT
    } else {
        R632KI_4D00B0_KPH_MULT
    }
}

pub fn r632ki_4d00b0_use_child(ptr1460: u32, child44: i32) -> bool {
    ptr1460 != 0 && child44 > 0x4000_0000
}

pub fn r632ki_4d00b0_string_id(is_mph: bool) -> u32 {
    if is_mph {
        R632KI_4D00B0_ID_MPH
    } else {
        R632KI_4D00B0_ID_KPH
    }
}

pub const R632KI_4D16B0_DWORDS: usize = 65;
pub const R632KI_4D16B0_SRC0: usize = 520;
pub const R632KI_4D16B0_DST0: usize = 2080;
pub const R632KI_4D16B0_RET: u32 = 64;

/// Map an a3 dword index in [520,584] to its byte offset in the dst object.
pub fn r632ki_4d16b0_dst_dword(src_index: usize) -> Option<u32> {
    if (R632KI_4D16B0_SRC0..R632KI_4D16B0_SRC0 + R632KI_4D16B0_DWORDS).contains(&src_index) {
        Some((R632KI_4D16B0_DST0 + 4 * (src_index - R632KI_4D16B0_SRC0)) as u32)
    } else {
        None
    }
}

pub fn r632ki_4d16b0_copy(src: &[u32; R632KI_4D16B0_DWORDS]) -> [u32; R632KI_4D16B0_DWORDS] {
    let mut dst = [0u32; R632KI_4D16B0_DWORDS];
    dst.copy_from_slice(src);
    dst
}

pub fn r632ki_4d16b0_gate(rc: u32, v13: u32, v14: u32, dst: u32) -> bool {
    rc != 0 && v13 != 0 && v14 != 0 && dst != 0
}

pub const R632KI_504898_INIT: [(u32, u32); 4] = [
    (0x5C3928, 640),
    (0x5C392C, 480),
    (0x5C3930, 16),
    (0x5C3934, 1),
];

pub const R632KI_504898_ALLOC_MIN: u32 = 27_058_176;
pub const R632KI_504898_MASK: u32 = 0xFFFF_F0FF;

pub fn r632ki_504898_bsf(v: u32) -> u32 {
    if v == 0 {
        0
    } else {
        v.trailing_zeros()
    }
}

pub fn r632ki_504898_mask(v: u32) -> u32 {
    v & R632KI_504898_MASK
}

pub fn r632ki_504898_alloc_ok(size: u32) -> bool {
    size >= R632KI_504898_ALLOC_MIN
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R632Ki497Out {
    None,
    Code(u32),
    Hit,
}

pub fn r632ki_497e40_mode0(flag_741404: u32, eq00: bool) -> Option<u32> {
    if flag_741404 > 1 && eq00 {
        Some(10)
    } else {
        None
    }
}

pub fn r632ki_497e40_mode1(ce4: u32, table_5b9e18: u32, eq: [bool; 3]) -> Option<u32> {
    if ce4 != table_5b9e18 {
        return None;
    }
    if eq[0] {
        Some(7)
    } else if eq[1] {
        Some(8)
    } else if eq[2] {
        Some(9)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Ki497Mode2 {
    pub ce4_eq_5ba02c: bool,
    pub eq00: bool,
    pub field684_is2: bool,
    pub ce4_eq_5ba010: bool,
    pub marker_hit: bool,
}

pub fn r632ki_497e40_mode2(c: &R632Ki497Mode2) -> R632Ki497Out {
    if c.marker_hit {
        return R632Ki497Out::Hit;
    }
    if c.ce4_eq_5ba02c {
        return R632Ki497Out::Code(if c.eq00 { 6 } else { 3 });
    }
    if c.field684_is2 {
        return R632Ki497Out::Code(3);
    }
    if c.ce4_eq_5ba010 {
        R632Ki497Out::Code(5)
    } else {
        R632Ki497Out::Code(4)
    }
}

pub fn r632ki_497e40_mode3(cd8: u32, val_74140c: u32) -> Option<u32> {
    if cd8 != 0 {
        return None;
    }
    match val_74140c {
        3 | 5 => Some(11),
        7 | 9 => Some(12),
        _ => None,
    }
}

pub const R632KI_5559A0_DOUBLES: [f64; 5] = [
    0.5,     // 5AA29C
    -0.3441, // 5AA27C
    1.402,   // 5AA28C
    1.772,   // 5AA284
    -0.7141, // 5AA294
];

/// The body's double->int converts round half away from zero (dump: 128/128
/// 9EA5A8/9EA7A4 entries match this, while plain truncation matches 34/128 and 32/128).
pub fn r632ki_5559a0_rnd(x: f64) -> i32 {
    (x + 0.5).floor() as i32
}

pub fn r632ki_5559a0_plane(i: u32) -> u32 {
    0x2C82_1871u32.wrapping_add(i.wrapping_mul(0x0080_0801))
}

pub fn r632ki_5559a0_chroma(v: f64) -> u32 {
    let a = (r632ki_5559a0_rnd(v * 1.772) & 0x1FF) as u32;
    let b = (r632ki_5559a0_rnd(v * -0.3441) & 0x1FF) as u32;
    a | (b << 11)
}

pub fn r632ki_5559a0_sat(v: f64) -> u32 {
    let lo = (r632ki_5559a0_rnd(v * -0.7141) & 0x1FF) as u32;
    let hi = ((r632ki_5559a0_rnd(v * 1.402) as u16) as u32) << 23;
    (lo << 11).wrapping_add(hi)
}

fn r632ki_5559a0_t(v: i32) -> u32 {
    (2 * v + 129).clamp(0, 255) as u32
}

pub fn r632ki_5559a0_mono(v: i32, a1_is15: bool) -> u32 {
    let t = r632ki_5559a0_t(v);
    let hi = ((t + 4) >> 3).min(31);
    let lo = t >> 3;
    if a1_is15 {
        (hi << 10).wrapping_add(lo << 26)
    } else {
        (hi << 11).wrapping_add(lo << 27)
    }
}

pub fn r632ki_5559a0_bits(v: i32, a1_is15: bool) -> u32 {
    let t = r632ki_5559a0_t(v);
    if a1_is15 {
        let hi = ((t + 4) >> 3).min(31);
        let lo = t >> 3;
        (lo << 21).wrapping_add(32 * hi)
    } else {
        let hi = ((t + 2) >> 2).min(63);
        let lo = t >> 2;
        (lo << 21).wrapping_add(32 * hi)
    }
}

pub fn r632ki_5559a0_rgb(v: i32) -> u32 {
    let t = r632ki_5559a0_t(v);
    let hi = ((t + 4) >> 3).min(31);
    let lo = t >> 3;
    (lo << 16).wrapping_add(hi)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Ki556First {
    pub v8: u32,
    pub src: u32,
    pub v7: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Ki556Second {
    pub v0: u32,
    pub src: u32,
    pub v15: u32,
}

pub const R632KI_556540_HEADER: [u32; 4] = [2, 0xFE00, 0, 0x8000];
pub const R632KI_556540_ARG: u32 = 0x3F4; // first second-table source word
pub const R632KI_556540_END: u32 = 0x2001; // last first-table source word
pub const R632KI_556540_RET: u32 = 64;

pub fn r632ki_556540_pack(src: u32) -> u32 {
    ((src & 0xFC00) << 6) | src.wrapping_shl(22)
}

/// (to_e6, start index, count, value) for a 4-dword record of the 5C4884 table.
pub fn r632ki_556540_first(r: &R632Ki556First) -> (bool, u32, u32, u32) {
    let v9 = r632ki_556540_pack(r.src);
    if r.v7 & 0xFC00 != 0 {
        (true, (r.v7 >> 7) + 1, 1u32 << (9 - r.v8), r.v8 | v9)
    } else {
        let v26 = r.v8 - 6;
        (false, (r.v7 >> 2) + 1, 1u32 << (8 - v26), v26 | v9)
    }
}

/// (to_9eb2e4, start index, count, value) for a 4-dword record of the 5C4E74 table.
pub fn r632ki_556540_second(r: &R632Ki556Second) -> (bool, u32, u32, u32) {
    let v16 = r632ki_556540_pack(r.src);
    if r.v15 & 0x8000 != 0 {
        let v31 = r.v0 + 2;
        (true, (r.v15 >> 10) + 1, 1u32 << (8 - v31), v31 | v16)
    } else {
        let v17 = r.v0 as i32 - 1;
        (
            false,
            (r.v15 >> 7) + 1,
            1u32 << (8 - v17) as u32,
            (v17 as u32) | v16,
        )
    }
}

/// Index/value pair written by the 9EAAE8 byte loop (None for the skipped index 127).
pub fn r632ki_556540_byte(v0: i32) -> Option<(u8, u8)> {
    if !(-128..127).contains(&v0) {
        return None;
    }
    Some((v0 as i8 as u8, (v0.clamp(-64, 63) + 64) as u8))
}

pub fn r632ki_556540_pair(i: u32) -> (u32, u32) {
    let e68 = (0x40_0000u32.wrapping_mul(i + 1)) | 6;
    let ea4 = (0u32
        .wrapping_sub(0x400_0000)
        .wrapping_add(0x40_0000u32.wrapping_mul(i)))
        | 6;
    (e68, ea4)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u32s(label: &str) -> [u32; 7] {
        R632KI_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap()
            .vals
    }
    fn f32bits(label: &str) -> [u32; 7] {
        R632KI_F32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap()
            .bits
    }
    fn f64bits(label: &str) -> [u64; 7] {
        R632KI_F64_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap()
            .bits
    }
    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 2e-5, "{a} vs {b}");
    }

    #[test]
    fn r632ki_table_pins() {
        assert_eq!(R632KI_DUMPS.len(), 7);
        assert_eq!(R632KI_FUNCS.len(), 12);
        let mut total = 0u32;
        for (i, f) in R632KI_FUNCS.iter().enumerate() {
            total += f.size as u32;
            assert_eq!(f.sha256.len(), 64);
            assert_ne!(f.fnv64, 0);
            assert!(!f.semantic.is_empty());
            assert!(f.test.starts_with("r632ki_"));
            for g in R632KI_FUNCS.iter().skip(i + 1) {
                assert_ne!(f.name, g.name);
                assert_ne!(f.ea, g.ea);
            }
        }
        assert_eq!(total, R632KI_TOTAL_BYTES);
        assert_eq!(total, 7257);
        assert!(R632KI_U32_OBS.iter().all(|o| o.vals.len() == 7));
        assert!(R632KI_F32_OBS.iter().all(|o| o.bits.len() == 7));
        assert!(R632KI_F64_OBS.iter().all(|o| o.bits.len() == 7));
        assert_eq!(u32s("7C4BEC"), [0; 7]);
        assert_eq!(u32s("7C4CF4"), [0; 7]);
        assert_eq!(u32s("8287C0"), [8; 7]);
        assert_eq!(u32s("7C4BF4"), [0; 7]);
        assert_eq!(f32bits("59A35C"), [0x4780_0000; 7]);
        assert_eq!(f64bits("591560"), [0x4000_0000_0000_0000; 7]);
    }

    #[test]
    fn r632ki_40d6b0_axis_scale() {
        assert_eq!(f32bits("591548"), [0x40C9_0FDB; 7]);
        assert_eq!(f32bits("591558"), [0x3F7A_E148; 7]);
        assert_eq!(f64bits("591550"), [0x3FE0_0000_0000_0000; 7]);
        assert_eq!(f64bits("591560"), [0x4000_0000_0000_0000; 7]);
        let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let v = [3.0, 4.0, 5.0];
        assert_eq!(r632ki_40d6b0_rot(&id, v), v);
        let rot = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let rr = r632ki_40d6b0_rot(&rot, [1.0, 2.0, 3.0]);
        close(rr[0], -2.0);
        close(rr[1], 1.0);
        close(rr[2], 3.0);
        // guard: 20 > 8.9406 leaves the vector untouched
        assert_eq!(r632ki_40d6b0_apply(&id, v, 1.0, 20.0, 1.0, 0.0), v);
        // |c| > |a|: scales without the noise test; b=4*2pi*1*0.5
        let s = r632ki_40d6b0_apply(&id, v, 1.0, 3.0, 1.0, 9.0);
        close(s[1], 4.0 * (3.0 / r632ki_40d6b0_bound(4.0, 1.0)));
        // |c| < |a| needs noise < 2
        assert_eq!(r632ki_40d6b0_apply(&id, v, 5.0, 2.0, 1.0, 2.0), v);
        let s2 = r632ki_40d6b0_apply(&id, v, 5.0, 2.0, 1.0, 1.5);
        close(s2[1], 4.0 * (2.0 / r632ki_40d6b0_bound(4.0, 1.0)));
        // equal magnitudes never scale
        assert_eq!(r632ki_40d6b0_apply(&id, v, 2.0, 2.0, 1.0, 0.0), v);
        // 0.98 clamp: bound = 0.29*2pi*10*0.5 = 9.110; 8.94/9.110 > 0.98
        let c = r632ki_40d6b0_apply(&id, [0.0, 0.29, 0.0], 1.0, 8.94, 10.0, 0.0);
        close(c[1], 0.29 * 0.98);
    }

    #[test]
    fn r632ki_4d09b0_gate_layout() {
        assert_eq!(u32s("7C4BF4"), [0; 7]);
        assert_eq!(u32s("7C4BE4"), [0; 7]);
        assert_eq!(u32s("853B74"), [0; 7]);
        assert_eq!(u32s("5AEBF0"), [0, 1, 1, 0, 0, 4, 1]);
        let b64 = u32s("853B64");
        let b5c = u32s("853B5C");
        let aeb = u32s("5AEBF0");
        let pass: Vec<bool> = (0..7)
            .map(|i| r632ki_4d09b0_gate(0, 0, 0, 0, false, b64[i], b5c[i], aeb[i] as u8))
            .collect();
        assert_eq!(pass, vec![false, true, true, false, false, false, true]);
        assert!(r632ki_4d09b0_gate(0, 0, 0, 0, false, 512, 543, 0));
        assert!(!r632ki_4d09b0_gate(0, 0, 0, 0, false, 512, 544, 0));
        assert!(r632ki_4d09b0_gate(0, 0, 0, 0, false, 512, 289, 0));
        assert!(!r632ki_4d09b0_gate(0, 0, 0, 0, false, 512, 288, 0));
        assert!(!r632ki_4d09b0_gate(3, 0, 0, 0, false, 512, 400, 0));
        assert!(r632ki_4d09b0_gate(3, 1, 0, 0, false, 512, 400, 0));
        assert!(!r632ki_4d09b0_gate(0, 0, 2, 7, false, 512, 400, 0));
        assert!(r632ki_4d09b0_gate(0, 0, 2, 7, true, 512, 400, 0));
        assert!(!r632ki_4d09b0_gate(0, 0, 0, 0, false, 512, 400, 4));
        let (a, b) = r632ki_4d09b0_dims(4.5, 4.5);
        close(a[0], 1008.0);
        close(a[1], 648.0);
        close(b[0], 1872.0);
        close(b[1], 864.0);
        for i in 0..4 {
            close(r632ki_4d09b0_tile_x(i), 224.0 + 48.0 * i as f32);
        }
        assert_eq!(r632ki_4d09b0_tile_color(0), 0xFFFF_0000);
        assert_eq!(r632ki_4d09b0_tile_color(3), 0xFF00_FF00);
        close(r632ki_4d09b0_last_x(0), 368.0);
        close(r632ki_4d09b0_last_x(1), 320.0);
        close(r632ki_4d09b0_last_x(2), 272.0);
        close(r632ki_4d09b0_last_x(3), 224.0);
        assert_eq!(r632ki_4d09b0_last_color(0), 0xA000_FF00);
        assert_eq!(r632ki_4d09b0_last_color(2), 0xA0FF_0000);
    }

    #[test]
    fn r632ki_4f0580_transform_color() {
        assert_eq!(f32bits("59A35C"), [0x4780_0000; 7]);
        for &(i, wbits, want) in R632KI_4F_PROBES.iter() {
            let w = f32::from_bits(wbits);
            assert_eq!(r632ki_4f0580_color(w, &R632KI_4F_LUTS[i]), want);
        }
        for l in R632KI_4F_LUTS.iter() {
            assert_eq!(r632ki_4f0580_color(0.0, l), l.zero);
            assert_eq!(r632ki_4f0580_color(-1.0, l), l.zero);
        }
        let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let dbl = [2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0];
        let v = [1.0, 2.0, 3.0];
        assert_eq!(r632ki_4f0580_transform(0, v, &dbl, &id), [2.0, 4.0, 6.0]);
        assert_eq!(r632ki_4f0580_transform(4, v, &dbl, &id), v);
        assert_eq!(r632ki_4f0580_transform(0, v, &id, &dbl), [2.0, 4.0, 6.0]);
    }

    fn c310(
        present: bool,
        v11_is2: bool,
        state_is6: bool,
        dist: f32,
        armed: bool,
        tick: u32,
        rec: u32,
        deadline: u32,
    ) -> R632Ki40cIn {
        R632Ki40cIn {
            present,
            v11_is2,
            state_is6,
            dist,
            state2084: 10.0,
            word420: 0,
            f128: 1.0,
            armed,
            tick,
            rec,
            deadline,
        }
    }

    #[test]
    fn r632ki_40c310_step() {
        assert_eq!(f64bits("5914A8"), [15.0f64.to_bits(); 7]);
        assert_eq!(f64bits("5914B0"), [7.0f64.to_bits(); 7]);
        assert_eq!(f64bits("5914B8"), [0.5f64.to_bits(); 7]);
        assert_eq!(f32bits("5CCA1C")[0], 0x41A0_EE49);
        assert!(!r632ki_40c310_decide(c310(false, true, true, 1.0, false, 0, 0, 0)).ret);
        assert!(r632ki_40c310_decide(c310(true, true, true, 14.9, false, 10, 20, 1000)).ret);
        // dist==15 skips the close path; tail needs tick > deadline (10 is not)
        assert!(!r632ki_40c310_decide(c310(true, true, true, 15.0, false, 10, 20, 1000)).ret);
        let arm = r632ki_40c310_decide(c310(true, false, false, 3.0, false, 100, 0, 0));
        assert!(!arm.ret);
        assert!(arm.armed);
        assert_eq!(arm.rec, 124);
        let fire = r632ki_40c310_decide(c310(true, false, true, 3.0, true, 200, 150, 0));
        assert!(fire.ret);
        assert!(fire.v11_is2);
        assert_eq!(fire.deadline, 840);
        let wait = r632ki_40c310_decide(c310(true, false, false, 3.0, true, 100, 150, 0));
        assert!(!wait.ret);
        assert!(!wait.v11_is2);
        assert_eq!(wait.deadline, 0);
        assert_eq!(wait.rec, 150);
        // gate false: dist 8 >= 7 but < 15, tail evaluates v11[2]
        let tail = r632ki_40c310_decide(c310(true, true, true, 16.0, true, 200, 150, 100));
        assert!(tail.ret);
        assert!(!tail.armed);
        let tail_miss = r632ki_40c310_decide(c310(true, true, true, 16.0, true, 50, 150, 100));
        assert!(!tail_miss.ret);
        assert!(!tail_miss.armed);
        // each tier-2 predicate is required
        let mut i = c310(true, false, false, 3.0, true, 200, 150, 0);
        i.f128 = 0.4;
        assert!(!r632ki_40c310_decide(i).armed);
        let mut i = c310(true, false, false, 3.0, true, 200, 150, 0);
        i.state2084 = 20.2;
        assert!(!r632ki_40c310_decide(i).armed);
        let mut i = c310(true, false, false, 3.0, true, 200, 150, 0);
        i.word420 = 1;
        assert!(!r632ki_40c310_decide(i).armed);
        assert!(!r632ki_40c310_decide(c310(true, false, false, 7.0, true, 200, 150, 0)).armed);
        // tick must be strictly greater than rec
        assert!(!r632ki_40c310_decide(c310(true, false, false, 3.0, true, 150, 150, 0)).v11_is2);
    }

    #[test]
    fn r632ki_424b40_roll_threshold() {
        assert_eq!(u32s("7C4BEC"), [0; 7]);
        assert_eq!(u32s("7C4CF4"), [0; 7]);
        assert_eq!(R632KI_424B40_LIMITS, [0x1F27, 0x1EDC, 0x1E14, 0x1F2C]);
        let ranges = [
            (72, false, true),
            (73, false, false),
            (126, false, false),
            (127, false, true),
            (176, false, true),
            (177, false, false),
            (979, false, false),
            (980, true, false),
            (1115, true, false),
            (1116, false, false),
            (1218, false, false),
            (1219, false, true),
        ];
        for &(slot, special, body) in ranges.iter() {
            assert_eq!(r632ki_424b40_special(slot), special, "{slot}");
            assert_eq!(r632ki_424b40_body(slot), body, "{slot}");
        }
        for lim in R632KI_424B40_LIMITS.iter() {
            assert!(!r632ki_424b40_hit(*lim, *lim));
            assert!(r632ki_424b40_hit(*lim + 1, *lim));
        }
        let pc = [
            (11u32, 0x7Fu32, 127u8, 57u32),
            (11, 0x80, 0, 58),
            (9, 0, 64, 50),
            (9, 31, 95, 81),
            (2, 0, 64, 50),
            (2, 31, 95, 81),
            (1, 0, 64, 30),
            (1, 39, 64, 69),
        ];
        for &(kind, rnd, pitch, dur) in pc.iter() {
            assert_eq!(r632ki_424b40_pitch(kind, rnd), pitch);
            assert_eq!(r632ki_424b40_duration(kind, rnd), dur);
        }
        assert_eq!(r632ki_424b40_param_fixed(true), 0xC000);
        assert_eq!(r632ki_424b40_param_fixed(false), 0x3FFF);
        assert_eq!(r632ki_424b40_param_body(true, 0, 0), 0xC000);
        assert_eq!(r632ki_424b40_param_body(false, 0, 0), 0x2000);
        assert_eq!(r632ki_424b40_param_body(false, 0x3FFF, 0), 0x5FFF);
        assert_eq!(r632ki_424b40_param_body(false, 0x3FFF, 0xA001), 0);
        assert_eq!(r632ki_424b40_roll(8000), 0);
        assert_eq!(r632ki_424b40_roll(8000 + 0x1F27), 0x1F27);
    }

    #[test]
    fn r632ki_52b100_milestones() {
        assert_eq!(f32bits("59F058"), [0x3F00_0000; 7]);
        for &(field, bits) in R632KI_52B100_RPM.iter().chain(R632KI_52B100_DIST.iter()) {
            let t = f32::from_bits(bits);
            assert!(r632ki_52b100_due(t, bits), "{field}");
            assert!(
                !r632ki_52b100_due(f32::from_bits(bits - 1), bits),
                "{field}"
            );
        }
        assert_eq!(R632KI_52B100_RPM[0].1, 1_104_564_716);
        assert_eq!(R632KI_52B100_RPM[1].1, 1_105_061_741);
        assert_eq!(R632KI_52B100_RPM[2].1, 1_110_609_756);
        assert_eq!(R632KI_52B100_RPM[3].1, 1_110_541_599);
        assert!(r632ki_52b100_active(false, 0, 0.5));
        assert!(r632ki_52b100_active(false, 0, -0.5));
        assert!(!r632ki_52b100_active(false, 0, 0.499));
        assert!(!r632ki_52b100_active(true, 0, 10.0));
        assert!(!r632ki_52b100_active(false, 1, 10.0));
        let fields: Vec<u32> = R632KI_52B100_RPM
            .iter()
            .chain(R632KI_52B100_DIST.iter())
            .map(|e| e.0)
            .collect();
        assert_eq!(fields, vec![604, 608, 612, 616, 620, 624, 628, 632]);
    }

    #[test]
    fn r632ki_4d00b0_row_mult() {
        assert_eq!(u32s("7C3C10"), [0; 7]);
        assert_eq!(u32s("7C3DC0[0]"), [4; 7]);
        assert_eq!(u32s("7C3DC0[24]"), [1; 7]);
        assert_eq!(u32s("7C3DC0[48]"), [1; 7]);
        assert_eq!(u32s("7C3DC0[72]"), [0; 7]);
        assert_eq!(u32s("7C3DC0[96]"), [0; 7]);
        assert_eq!(u32s("7C3DC0[120]"), [0; 7]);
        for &p in [4u32, 1, 1, 0, 0, 0].iter() {
            assert_eq!(r632ki_4d00b0_mult(p, 0), R632KI_4D00B0_KPH_MULT);
        }
        assert_eq!(r632ki_4d00b0_mult(2, 0), R632KI_4D00B0_MPH_MULT);
        assert_eq!(r632ki_4d00b0_mult(4, 1), R632KI_4D00B0_MPH_MULT);
        assert_eq!(r632ki_4d00b0_mult(4, 0), R632KI_4D00B0_KPH_MULT);
        assert_eq!(r632ki_4d00b0_mult(1, 1), R632KI_4D00B0_KPH_MULT);
        assert_eq!(R632KI_4D00B0_KPH_MULT.to_bits(), 0x400F_295F);
        assert_eq!(R632KI_4D00B0_MPH_MULT.to_bits(), 0x4066_6666);
        assert_eq!(r632ki_4d00b0_slot(0), 0);
        assert_eq!(r632ki_4d00b0_slot(7), 7);
        assert_eq!(r632ki_4d00b0_slot(8), 7);
        assert_eq!(r632ki_4d00b0_slot(100), 7);
        assert!(!r632ki_4d00b0_use_child(0, i32::MAX));
        assert!(!r632ki_4d00b0_use_child(1, 0x4000_0000));
        assert!(r632ki_4d00b0_use_child(1, 0x4000_0001));
        assert_eq!(r632ki_4d00b0_string_id(true), 0x386);
        assert_eq!(r632ki_4d00b0_string_id(false), 0x387);
        assert_eq!(R632KI_4D00B0_UNIT, 0x38E);
        assert_eq!(R632KI_4D00B0_FORMAT, "%d %s");
    }

    #[test]
    fn r632ki_4d16b0_copy_layout() {
        assert_eq!(u32s("7C4CF4"), [0; 7]);
        assert_eq!(u32s("8287C0"), [8; 7]);
        assert_eq!(u32s("7CBACC"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(u32s("7CBAD4"), [0; 7]);
        assert_eq!(
            u32s("7CBAD8"),
            [0x10D1, 0x10D1, 0x10D1, 0x10D1, 0x10D1, 0, 0x10D1]
        );
        let mut src = [0u32; R632KI_4D16B0_DWORDS];
        for (i, e) in src.iter_mut().enumerate() {
            *e = 0x1111_0000 + i as u32;
        }
        let dst = r632ki_4d16b0_copy(&src);
        for (i, v) in dst.iter().enumerate() {
            assert_eq!(*v, 0x1111_0000 + i as u32);
        }
        assert_eq!(r632ki_4d16b0_dst_dword(519), None);
        assert_eq!(r632ki_4d16b0_dst_dword(520), Some(2080));
        assert_eq!(r632ki_4d16b0_dst_dword(584), Some(2336));
        assert_eq!(r632ki_4d16b0_dst_dword(585), None);
        for i in 0..4u32 {
            assert_eq!(
                r632ki_4d16b0_dst_dword(521 + 16 * i as usize),
                Some(2084 + 64 * i)
            );
        }
        assert!(!r632ki_4d16b0_gate(0, 1, 1, 1));
        assert!(!r632ki_4d16b0_gate(1, 1, 1, 0));
        assert!(r632ki_4d16b0_gate(1, 1, 1, 1));
        assert_eq!(R632KI_4D16B0_RET, 64);
    }

    #[test]
    fn r632ki_504898_startup() {
        assert_eq!(
            R632KI_504898_INIT,
            [
                (0x5C3928, 640),
                (0x5C392C, 480),
                (0x5C3930, 16),
                (0x5C3934, 1)
            ]
        );
        assert_eq!(u32s("5C3928"), [640; 7]);
        assert_eq!(u32s("5C392C"), [480; 7]);
        assert_eq!(u32s("5C3930"), [16; 7]);
        assert_eq!(u32s("5C3934"), [1, 1, 1, 1, 1, 5, 1]);
        assert_eq!(u32s("8287C0"), [8; 7]);
        assert_eq!(u32s("8287BC"), [3; 7]);
        assert_eq!(r632ki_504898_bsf(8), 3);
        assert_eq!(r632ki_504898_bsf(0), 0);
        assert_eq!(u32s("828820"), [0x3FFFF70; 7]);
        assert!(r632ki_504898_alloc_ok(0x3FFFF70));
        assert!(r632ki_504898_alloc_ok(R632KI_504898_ALLOC_MIN));
        assert!(!r632ki_504898_alloc_ok(R632KI_504898_ALLOC_MIN - 1));
        assert_eq!(r632ki_504898_mask(0x37F), 0x7F);
        assert_eq!(r632ki_504898_mask(0x7F), 0x7F);
        assert_eq!(r632ki_504898_mask(0xFFFF_FFFF), 0xFFFF_F0FF);
        assert_eq!(u32s("821560"), [0x7F; 7]);
        assert_eq!(u32s("821564"), [0x37F; 7]);
        assert_eq!(u32s("5BEF98"), [0x12, 0x12, 0x12, 0x12, 0x12, 0x15, 0x12]);
        assert_eq!(u32s("5BEF9C"), [1; 7]);
        assert_eq!(u32s("5BEF94"), [0x12, 0x12, 0x12, 0x12, 0x12, 1, 0x12]);
        assert_eq!(u32s("82879C"), [0x82850C; 7]);
        assert_eq!(u32s("5B036C"), [0x5AEF6C; 7]);
        assert_eq!(f32bits("5B0830")[0], 0x3F4C_CCCD);
    }

    #[test]
    fn r632ki_497e40_event_switch() {
        assert_eq!(u32s("7C4BF4"), [0; 7]);
        assert_eq!(u32s("7C4D24"), [0; 7]);
        assert_eq!(u32s("7C4CE4"), [0; 7]);
        assert_eq!(u32s("7C4C9C"), [0; 7]);
        assert_eq!(u32s("741404"), [0; 7]);
        assert_eq!(u32s("74140C"), [0; 7]);
        assert_eq!(u32s("7C4CD8"), [0; 7]);
        assert_eq!(u32s("689FBC"), [0x16; 7]);
        assert_eq!(u32s("5B9E18[0]"), [5; 7]);
        assert_eq!(u32s("5BA02C[0]"), [7; 7]);
        assert_eq!(u32s("5BA010[0]"), [5; 7]);
        assert_eq!(r632ki_497e40_mode0(0, true), None);
        assert_eq!(r632ki_497e40_mode0(2, true), Some(10));
        assert_eq!(r632ki_497e40_mode0(2, false), None);
        assert_eq!(r632ki_497e40_mode1(5, 5, [true, false, false]), Some(7));
        assert_eq!(r632ki_497e40_mode1(5, 5, [false, true, false]), Some(8));
        assert_eq!(r632ki_497e40_mode1(5, 5, [false, false, true]), Some(9));
        assert_eq!(r632ki_497e40_mode1(5, 5, [false, false, false]), None);
        assert_eq!(r632ki_497e40_mode1(4, 5, [true, true, true]), None);
        let base = R632Ki497Mode2 {
            ce4_eq_5ba02c: false,
            eq00: false,
            field684_is2: false,
            ce4_eq_5ba010: false,
            marker_hit: false,
        };
        assert_eq!(r632ki_497e40_mode2(&base), R632Ki497Out::Code(4));
        assert_eq!(
            r632ki_497e40_mode2(&R632Ki497Mode2 {
                ce4_eq_5ba010: true,
                ..base
            }),
            R632Ki497Out::Code(5)
        );
        assert_eq!(
            r632ki_497e40_mode2(&R632Ki497Mode2 {
                field684_is2: true,
                ..base
            }),
            R632Ki497Out::Code(3)
        );
        assert_eq!(
            r632ki_497e40_mode2(&R632Ki497Mode2 {
                ce4_eq_5ba02c: true,
                ..base
            }),
            R632Ki497Out::Code(3)
        );
        assert_eq!(
            r632ki_497e40_mode2(&R632Ki497Mode2 {
                ce4_eq_5ba02c: true,
                eq00: true,
                ..base
            }),
            R632Ki497Out::Code(6)
        );
        assert_eq!(
            r632ki_497e40_mode2(&R632Ki497Mode2 {
                marker_hit: true,
                ..base
            }),
            R632Ki497Out::Hit
        );
        for (v, want) in [
            (3, Some(11)),
            (5, Some(11)),
            (7, Some(12)),
            (9, Some(12)),
            (4, None),
            (8, None),
        ] {
            assert_eq!(r632ki_497e40_mode3(0, v), want);
            assert_eq!(r632ki_497e40_mode3(1, v), None);
        }
    }

    #[test]
    fn r632ki_5559a0_luts() {
        assert_eq!(f64bits("5AA29C"), [0x3FE0_0000_0000_0000; 7]);
        assert_eq!(R632KI_5559A0_DOUBLES[0].to_bits(), 0x3FE0_0000_0000_0000);
        assert_eq!(R632KI_5559A0_DOUBLES[1].to_bits(), f64bits("5AA27C")[0]);
        assert_eq!(R632KI_5559A0_DOUBLES[2].to_bits(), f64bits("5AA28C")[0]);
        assert_eq!(R632KI_5559A0_DOUBLES[3].to_bits(), f64bits("5AA284")[0]);
        assert_eq!(R632KI_5559A0_DOUBLES[4].to_bits(), f64bits("5AA294")[0]);
        assert_eq!(r632ki_5559a0_plane(0), u32s("9EA3A8[0]")[0]);
        assert_eq!(r632ki_5559a0_plane(127), u32s("9EA3A8[127]")[0]);
        assert_eq!(r632ki_5559a0_chroma(-63.5), u32s("9EA5A8[0]")[0]);
        assert_eq!(r632ki_5559a0_sat(-63.5), u32s("9EA7A4[1]")[0]);
        assert_eq!(r632ki_5559a0_mono(-153, false), u32s("9EA144[-153]")[0]);
        assert_eq!(r632ki_5559a0_mono(152, false), u32s("9EA144[152]")[0]);
        assert_eq!(r632ki_5559a0_rgb(-177), u32s("9E9800[-177]")[0]);
        assert_eq!(r632ki_5559a0_rgb(176), 0x1F00_1F);
        // spot values: v=-63.5 is the first of the 128 loops
        assert_eq!(r632ki_5559a0_chroma(-63.5), 0xB18F);
        assert_eq!(r632ki_5559a0_sat(-63.5), 0xD381_6800);
        assert_eq!(r632ki_5559a0_chroma(-62.5), 0xB191);
        assert_eq!(r632ki_5559a0_sat(-62.5), 0xD401_6800);
        // 16-bit build (a1==15) branches differ from the dump's a1!=15 path
        assert_ne!(r632ki_5559a0_mono(0, true), r632ki_5559a0_mono(0, false));
        assert_ne!(r632ki_5559a0_bits(0, true), r632ki_5559a0_bits(0, false));
        assert_eq!(r632ki_5559a0_bits(0, false), 0x0400_0400);
    }

    #[test]
    fn r632ki_556540_lookup_tables() {
        assert_eq!(u32s("5C4884[0]"), [2; 7]);
        assert_eq!(u32s("5C4884[1]"), [0xFE00; 7]);
        assert_eq!(u32s("5C4884[3]"), [0x8000; 7]);
        assert_eq!(u32s("5C4884[4]"), [3; 7]);
        assert_eq!(u32s("5C4890[4]"), [0xC000; 7]);
        assert_eq!(u32s("5C4E74[0]"), [6; 7]);
        assert_eq!(u32s("5C4E80[0]"), [0xD000; 7]);
        assert_eq!(R632KI_556540_HEADER, [2, 0xFE00, 0, 0x8000]);
        let f = R632Ki556First {
            v8: 8,
            src: 0x802,
            v7: 0x800,
        };
        assert_eq!(r632ki_556540_first(&f), (true, 17, 2, 0x820008));
        assert_eq!(u32s("9EB6E4[17]")[0], 0x820008);
        let s2 = R632Ki556Second {
            v0: 6,
            src: 0x2802,
            v15: 0x8000,
        };
        assert_eq!(r632ki_556540_second(&s2), (true, 33, 1, 0x8A0008));
        assert_eq!(u32s("9EB2E4[33]")[0], 0x8A0008);
        let s3 = R632Ki556Second {
            v0: 9,
            src: 0x412,
            v15: 0x1000,
        };
        assert_eq!(r632ki_556540_second(&s3), (false, 33, 1, 0x4810008));
        assert_eq!(u32s("9EAEE4[33]")[0], 0x4810008);
        assert_eq!(u32s("9EAAE8[0]")[0], 64);
        assert_eq!(u32s("9EAAE8[255]")[0], 63);
        assert_eq!(r632ki_556540_byte(0), Some((0, 64)));
        assert_eq!(r632ki_556540_byte(-1), Some((255, 63)));
        assert_eq!(r632ki_556540_byte(126), Some((126, 127)));
        assert_eq!(r632ki_556540_byte(127), None);
        let mut written = 0;
        let mut seen127 = false;
        for v0 in -128..128 {
            match r632ki_556540_byte(v0) {
                Some((idx, val)) => {
                    written += 1;
                    assert_eq!(val as i32, v0.clamp(-64, 63) + 64);
                    if idx == 127 {
                        seen127 = true;
                    }
                }
                None => assert_eq!(v0, 127),
            }
        }
        assert_eq!(written, 255);
        assert!(!seen127);
        let (e68, ea4) = r632ki_556540_pair(0);
        assert_eq!((e68, ea4), (0x400006, 0xFC000006));
        assert_eq!(e68, u32s("9EAE68[0]")[0]);
        assert_eq!(ea4, u32s("9EAEA4[1]")[0]);
        let (last68, last_a4) = r632ki_556540_pair(15);
        assert_eq!(last68, 0x4000006);
        assert_eq!(last_a4, 0xFFC00006);
        assert_eq!(u32s("9EADE4[1]")[0], 1);
        assert_eq!(u32s("9EC2E8")[0], 1);
        assert_eq!(R632KI_556540_RET, 64);
    }
}
