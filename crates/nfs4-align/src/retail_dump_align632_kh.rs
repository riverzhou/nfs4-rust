//! Round 632 Batch KH -- dump-numeric alignment of 12 functions (574..599 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays bodies in `re/decompiled/all`, the seven
//! sparse, ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`; never raw VA indexing), and the state
//! extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! Eleven of twelve code ranges are byte-identical in 7/7 dumps.  `sub_4C29A0` has a
//! runtime-instrumented `call rel32` at +0x215: operand bytes at +0x218/+0x219 differ in three groups
//! but every target trampoline starts `52 50 b9 30 a5 51 00 ff d1` and calls the
//! original `0x51A530`; the three pin groups are listed in `R632KH_4C29A0_PIN_GROUPS`.
//! All other observations live in `R632KH_U32_OBS` / `R632KH_U64_OBS` (seven dumps in
//! `R632KH_DUMPS` order) and the tests below compare both constants and formulas to
//! those dump values.

#![allow(dead_code)]

pub const R632KH_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R632KhFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub uniform: bool,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R632KH_TOTAL_BYTES: u32 = 7040;

pub const R632KH_FUNCS: [R632KhFn; 12] = [
    R632KhFn {
        name: "sub_52DD70",
        ea: 0x0052_DD70,
        size: 574,
        sha256: "67f3724a72163760c728490866c8460c91c7030b801a4661baea906dcd868e0d",
        fnv64: 0x33F1_3F5A_ABEF_A944,
        uniform: true,
        semantic: "stream handle cancel walk: sub_52C700(handle,&v7,&v9)!=0 -> sub_4010E0(msg); EnterCriticalSection(v7[1]); v8=sub_52C980(v7,a2); if v8!=null && v8[1]!=4: v8[1]==1 -> sub_52C9F0, else v8[1]=4, v12=(v8==v7[19])?v7[16]:v8[73], v13=(v8[3]!=0&&*(v8[3]+4)!=1)?*(v8[3]+292):v7[17]; Leave; for i<v7[7], slot=v7[6]+16i: if slot[2]>0: sub_52C760(v11,v12,slot[3])!=0 -> walk v10 from v12 to v13: *v10==-1 -> v10=v7[8], else v14=v10[1]&0xFFFFFF; (v10[1]&0xFF000000)==slot[1]<<24 -> slot[2]-=v14, sub_52C7B0(v7,v14), *v10=-2, v10[1]=v14, v10+=v14; else sub_52C760(v12,v13,slot[3])!=0 -> sub_52E0F0()+sub_52E200() loop while slot[2]>0 && sub_52C760",
        test: "r632kh_52dd70_stream_cancel",
    },
    R632KhFn {
        name: "sub_4F77E0",
        ea: 0x004F_77E0,
        size: 576,
        sha256: "64c54ed4468791cb0414fa294ecf092b7012b3d6002302be96f4e7ce11dd162e",
        fnv64: 0x61EE_4A41_B093_CB00,
        uniform: true,
        semantic: "level transition: qmemcpy(v10,7C3C04,6308); 82581C=0; 54753E(); if 7C4BE4!=2 && 7C3C00!=1 -> 4C6250(); 729284=1; v4=4F73B0(); 82581C=v4; if v4!=0: 729284=0; 4F7720(1); restore 6308B; if 7C4BEC>1 && 826518!=0 -> word_826512=1 return 11; v12!=0 -> 4C2030/unwind; v13==0 -> 11 else 12; else: 853B38=(v13==1)?0:2; while 853B18!=0: 853B18=0; 4F7320,54A790,429EF0,521060,51C6D0; 729284=0; if 853B40!=0 -> 7C4BE4=853B18; if 853B38!=1 && v12==0 && 7C4BEC>1 && (word_82650E!=0 || 826518==0) -> 853B38=2; elif 853B38==1 v8=0 else v8=1; 4F7720(v8); if v12==0 && (853B38==0 || 7C4BF4==4 && 853B38!=0) && 853B40==0 -> 4A4B50(); v12!=0 -> qmemcpy(v11,7C3C10,3868),4C2030,restore,unwind; if 7C4BF4==4 -> 4974D0(); return 853B38==0 ? (7C4BF4==4?11:12) : (853B38<=1?10:11)",
        test: "r632kh_4f77e0_level_state",
    },
    R632KhFn {
        name: "sub_440300",
        ea: 0x0044_0300,
        size: 579,
        sha256: "1ed6fe92404ebae5a039ddeccee606725f6b5671f0217585b77791ed6abefcc9",
        fnv64: 0xD324_903E_42C9_3E16,
        uniform: true,
        semantic: "camera/transform refresh: a1[84]=1067030938 (1.2f); if a1[336]!=-1: 41F220(a1[336],&v9,v6); if 41F360(a1[336])==0: 41EB40(a1[336]); a1[336]=-1; if 7C4BEC>1: for i<7C4D4C, rec=661A88[i]: ((byte504&4)==0 || 7C4BEC<=1 || word_8264FC[dword488]==0) && dword684==0 && (i8)byte504>=0 && (byte504&1)!=0 -> 7C4D28=i, 43A990(0,i), if 853B14==0 -> 4DE930(), 853B14=1; return; else 41F170(a1[332],2,v12,1,v7); scale v12[0..3] and v7[0..8],v8 by flt_592AD2 (2^-16); goto sync: a1[20..28]=a1[4][8..16]+v9..v11; qmemcpy(a1+44,v6,36); return a1",
        test: "r632kh_440300_target_pick",
    },
    R632KhFn {
        name: "sub_44AEA0",
        ea: 0x0044_AEA0,
        size: 579,
        sha256: "0ab19dda1081a56e34b1a41c81bbffb175272b4e99463fc0f8939d15f3beaa99",
        fnv64: 0x607A_C843_28A6_580A,
        uniform: true,
        semantic: "per-slot blend state (a2 index, a3 mode): v12=0.18f, v13=a4; 4497D0(a1,a2,&v12); v4=(word[a1+420]!=0 || dword[a1+80*a2+808]==0)?dword[a1+472]:(byte[*(a1+80*a2+812)+8]&0x1F); v7/v8/v9=dword[a1+80*a2+752/756/760]; if byte[a1+2508+a2]!=0 && !=(u8)a3 -> 539950(); if dword[a1+80*a2+808]!=0: a3==2 -> v12*=flt_59321D(2.25), v13=1.0; 539A70(0,v13,v12,a3,dword[a1+80*a2+748]); store v7/v8/v9 to a1+12*a2+2512/2516/2520; byte[a1+2508+a2]=a3; byte[a1+2560+a2]=byte_5BFE1C[864*dword[a1+224]+36*v4]; else 539950(), state byte=0, byte2560=0, return a2+a1",
        test: "r632kh_44aea0_slot_blend",
    },
    R632KhFn {
        name: "sub_504E40",
        ea: 0x0050_4E40,
        size: 581,
        sha256: "8446988b040788d4b5be9c5d140a0a66e801e92841ead5d04f7b46d6dd20062b",
        fnv64: 0x6AD4_2AF2_7E59_5AB2,
        uniform: true,
        semantic: "DirectDraw capability probe: (u8)GetVersion()<4 -> 0; LoadLibraryA(\"DDRAW.DLL\")==null -> 0; GetProcAddress(\"DirectDrawCreate\")==null or hr<0 -> 0; QI(v9,&5C9690,&v4) hr<0 -> 1; v4->Release; memset(v2,108); v2[0]=?,v2[1]=1,v2[26]=512; (*v9+80)(v9,0,8)<0 or (*v9+24)(v9,v2,&v7,0)<0 -> release/free 0; QI(v7,&5C96A0,v8)>=0 -> release v7,v9; free lib; 5 else release v9, free, 3",
        test: "r632kh_504e40_ddraw_probe",
    },
    R632KhFn {
        name: "sub_419530",
        ea: 0x0041_9530,
        size: 588,
        sha256: "84028d8f4de3399604ed36ba61d53414997ace9d0465053da200011501462867",
        fnv64: 0x5173_002A_4132_FD54,
        uniform: true,
        semantic: "reset per-AI state: zero 23 dwords at fixed a1 offsets (1464,1668,688,2056,2052,2060,2064,2068,2080,2084,2072,532,2088,1456,1460,2100,2096,1448,1452,1524,1644,1772,1892), f32[a1+2076]=1.0, plus memsets(a2) and three more pointer clears; if byte504&0x10 -> byte1448|=2; if byte504&0x20 && !(byte504&4) -> |=2; if byte504&4 -> byte504&=~2; if byte504&0x20 -> f[a1+1764]=f[*(a1+1140)+384]; if 7C4CFC!=0 -> dword[a1+1524]=1; if 7C4CF8!=0 -> result=(byte504&4)?2:1, dword[a1+1524]=result; return result (else a1)",
        test: "r632kh_419530_reset_flags",
    },
    R632KhFn {
        name: "sub_475F40",
        ea: 0x0047_5F40,
        size: 589,
        sha256: "6882db39b045b9580035c9f0a4144507a60a2549c30ee5c048e18f20aa194766",
        fnv64: 0x7D66_FABE_4934_60F7,
        uniform: true,
        semantic: "lobby/list refresh: 68AB04=0; if 7C4CE0>=1: 475F10(); count=v11 from 451120(&7C4CE0,...), v14=451060(&7C4B80,&7C4CE0,&v6,0), v15=451090(...); for i<5: word_5B46BE[i]=(i<v11); entry=dword_5B3640[7*i+28]; byte[entry+118]=-2; if i<v11: v17=452980(7C4B80,7C4CE0,i); if v17!=-1 byte118=v17; byte8&=~1; if v14!=0 && v7!=-1 && i!=v7 byte8|=1; 451150(&v12[i],0,v8); v5=451AD0(v8); sprintf(byte_68A9C0+64*i,530080(...),v8[3],v5); word[entry+122]=453090(v8); else byte8|=1, byte_68A9C0[64*i]=0, byte118=-1",
        test: "r632kh_475f40_row_state",
    },
    R632KhFn {
        name: "sub_51D7B0",
        ea: 0x0051_D7B0,
        size: 590,
        sha256: "71c001acca416309fb894ec31dcc5a1c201667d37e8a25a56bac6c276821b584",
        fnv64: 0xAD4F_6983_F30A_3C62,
        uniform: true,
        semantic: "profile table init: 85546C=&7C4BE0, 855468=0; if word_82650C==0: v9=545990(7C4BE0,1792); copy 16*112B from 7C4D64; 4FBF90(60,3,..); if word_82650C!=0: chunk 248B from 4BE0 to 54A4 (span 2244); 4FB400(0,&v6,0,len+1); dword_85546C+=len; 4FBF90(60,4,..); if word_82650C==0: for i<16: if dword[v9+112*i+20]<0x32 -> dword_7C4D78[28*i]=that; dword_7C4DC8[28*i]=dword[v9+112*i+100]; 545B30; result=dword[826568]>>16; 7C4D24=result; 7C4D28[0]=result; if 7C4D40!=0: for k<7C4D48: if k!=7C4D24 -> dword_7C4D84[28*k]=1",
        test: "r632kh_51d7b0_chunk_copy",
    },
    R632KhFn {
        name: "sub_41B8B0",
        ea: 0x0041_B8B0,
        size: 594,
        sha256: "7a68a1fcf4035ccd1891bc1aa90c364c177d34804a630090a2af5ee1ae8803ed",
        fnv64: 0xE886_BB2E_3CF8_8A6F,
        uniform: true,
        semantic: "AI steering mode select: byte[a1+1449] bits in priority 0x40->41B0A0, 0x04->41B110, 0x10->41B1D0, 0x08->41B250, 0x80->41B400; else if dword[a1+1516]!=0 && !=dword[a1+248] && f[a1+2084]<10.0 -> 41B7E0; else if 41DF60(a2)==0: f[a1+2104]=0; if f[a1+2084]<=10.0: if dword[a1+1508]>8 -> 448FC0(6), f1508=0; else if >4: entry=64F1A4+84*dword[a1+248]; if 6-dword[entry+68]>dword[a1+1476] || dword[entry+72]+7<dword[a1+1476] -> 41B1D0; else 41B6D0; else f1508=0; else path: if abs(f[a1+1084])<3.0 ++dword[a1+2104]; if (u8)f2104&0x20 -> 41B1D0 else 41B6D0; if dword2104>1000: f2104=0, if (f[a1+1448]&1)==0 -> 448FC0(6); sync f[a1]=f[a1+16..24] via v8; return a1",
        test: "r632kh_41b8b0_route",
    },
    R632KhFn {
        name: "sub_4C29A0",
        ea: 0x004C_29A0,
        size: 595,
        sha256: "3785f6704bbf1be2c0de913bc0e2998011034b58eead9fb8d0135581cdb6eecb",
        fnv64: 0x0CF4_B5A3_EFAA_CD2D,
        uniform: false,
        semantic: "menu/setup bring-up: stack copies of 7 pointer-array menus at 5B9CA4..5B9D0C; 4753B0; 7C4D30=7C4D34=0; off_5C3A10=4EC6F0; 4C27B0; if 7C3C18==0&&82581C==0&&825D54==0&&5B9A54!=0 -> 4E94A0,4E94A0,4E95F0,82155C=1; 4C27C0; if 5B9A54!=0&&82581C==0 -> 4C2740; if 741D70!=0 -> 741D70=0,4C2440; 552110; 7C4BE4=0,7C4BE8=0; 4A37D0; 4C6830; route v22: a1!=0->v16; else 5B9A54!=0 ? (825D44!=0->v15:null); else 7C4BEC!=0 ? (7C4BEC==1->v17; 82651C==2->v13; 82650E!=0->v18; else v14; 7C4D3C=0,4F22B0); else v19 (7C4BF4==4 -> 4C2870()); 5B9A54=0; 7C4BF0=503EF0(); v8=51A530(); 4878F0(v8); label=825DA0!=0?\"gridtest\":\"setup\"; return 4927B0(label,v22); 4C2820",
        test: "r632kh_4c29a0_menu_route",
    },
    R632KhFn {
        name: "sub_4E64C0",
        ea: 0x004E_64C0,
        size: 596,
        sha256: "41a434c996c2f417a27223a316971a761f8bed6f51e0c3cc38f85529d984f40a",
        fnv64: 0x3BCC_DDAA_F1D4_3640,
        uniform: true,
        semantic: "grid/list row draw: if dword[a1+92]==0 return; for i<(dword[a1+142]>>16): selected=(dword[a1+154]>>16==i) -> v6=0xFF02132A,v5=0xFFFFFFFF else v6=0xFF000F26,v5=0xFF34F9D5; v4=byte[dword_81B008+i+132]; v3=dword[a1+10]>>16 + sum_{j<i} byte[a1+132+j]; if i==0 v3+=3 else if count-1==i nothing; if i==0 || i==count-1: v4-=3; 537820(v6) x4 [v6,0xFF041658,0xFF041658,0xFF041658]; if dword[a1+4*i+92]!=0: 49F4F0(ptr,(v4>>1)+v3,0,5,v5,v4); if 4EC990()!=0 -> 537950(-1)",
        test: "r632kh_4e64c0_row_layout",
    },
    R632KhFn {
        name: "sub_407CD0",
        ea: 0x0040_7CD0,
        size: 599,
        sha256: "a2501b6f921aa47d13c4545fe892c5c262534f720fa720d3eddccdb4b687c747",
        fnv64: 0x0D58_C8B8_787B_EC9A,
        uniform: true,
        semantic: "animated table/track step: v14=dword[a1+1736]; v16=5CB4C8+20*v14; v17=*(a1+1908); v12=65A9D0/(661A7C+1); p=5B2C44*5B2C48; v1=(p&0xFFFF00)>>8; if 7C4CA0==1: 689DBC=p; 5B2C44=(u16)p; v8=((v1*(v12/2))>>16)+v12*v14; v13=2*v12/3; v2=41E610()-v13/2; clamp>=0; if 41D960(v2,v11,a1,v8)!=0: 689DBC=5B2C48*5B2C44; v3=(...)&0xFFFF00; 5B2C44=(u16)(...); v9=(((v3>>8)*(v12/2))>>16)+v12*dword_661A7C; 407B10(a1, v14?1:2, 0,0,0,v9,v12, v14? v14&1:1); else: v15=v14+1; v10=((v1*(v12/2))>>16)+v12*v15; v4=5B2C48*(u16)(5B2C44*5B2C48); 5B2C44=(u16)v4; 689DBC=v4; 407B10(a1, ((5*((v4&0xFFFF00)>>8))>>16)!=0?1:0, 0,0,0,v10,v12,v15&1); then copy 7B (*v17 -> *v16: dword,word,word,byte)",
        test: "r632kh_407cd0_step_pos",
    },
];

/// `sub_4C29A0` is the one non-uniform body: its `call rel32` at +0x215 is
/// redirected to a runtime trampoline in six dumps (target preserved via 0x51A530).
pub const R632KH_4C29A0_PATCH_OFFSET: usize = 0x215;
pub const R632KH_4C29A0_PATCH_BYTE_OFFSETS: [usize; 2] = [0x218, 0x219];
pub const R632KH_4C29A0_ORIGINAL_TARGET: u32 = 0x51A530;
pub const R632KH_4C29A0_PATCH_TARGETS: [u32; 7] = [
    0x7122_141F,
    0x7347_141F,
    0x7347_141F,
    0x7347_141F,
    0x7347_141F,
    0x7319_141F,
    0x7319_141F,
];
pub const R632KH_4C29A0_PIN_GROUPS: [(&str, &str, u64); 3] = [
    (
        "pairfinal",
        "3785f6704bbf1be2c0de913bc0e2998011034b58eead9fb8d0135581cdb6eecb",
        0x0CF4_B5A3_EFAA_CD2D,
    ),
    (
        "gstatecheck,gstatecheck2,inputlive,inputlive2",
        "a92fe5956cd1a5a328776ce7d915b4ec7d2146fd913b05d5ff6e4edc39882564",
        0x0B21_C5D0_B56D_78DE,
    ),
    (
        "dialog,pause",
        "2befe8e7c9debdf698006b3da08261ee04c02619bab3b013b882f49ce80f27f8",
        0xCCFD_9E79_4BF8_D868,
    ),
];

#[derive(Clone, Copy, Debug)]
pub struct R632KhU32Obs {
    pub label: &'static str,
    pub vals: [u32; 7],
}

#[derive(Clone, Copy, Debug)]
pub struct R632KhU64Obs {
    pub label: &'static str,
    pub vals: [u64; 7],
}

pub const R632KH_U32_OBS: [R632KhU32Obs; 68] = [
    R632KhU32Obs {
        label: "7C3C04",
        vals: [0x18A4; 7],
    },
    R632KhU32Obs {
        label: "82581C",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4BE4",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C3C00",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "729284",
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1],
    },
    R632KhU32Obs {
        label: "7C4BEC",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "826518",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "853B38",
        vals: [0x2, 0x2, 0x2, 0x2, 0x2, 0x0, 0x2],
    },
    R632KhU32Obs {
        label: "853B18",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "853B40",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4BF4",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C3C10",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "592AD2",
        vals: [0x37800000; 7],
    },
    R632KhU32Obs {
        label: "7C4D4C",
        vals: [0x1; 7],
    },
    R632KhU32Obs {
        label: "661A88",
        vals: [
            0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x0, 0x661D98,
        ],
    },
    R632KhU32Obs {
        label: "7C4D28",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "853B14",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "661D98+504",
        vals: [0x5, 0x5, 0x5, 0x5, 0x5, 0x0, 0x5],
    },
    R632KhU32Obs {
        label: "661D98+684",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "661D98+488",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "8264FC",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "59321D",
        vals: [0x40100000; 7],
    },
    R632KhU32Obs {
        label: "5BFE1C",
        vals: [0x1; 7],
    },
    R632KhU32Obs {
        label: "7C4CFC",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4CF8",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "68AB04",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4CE0",
        vals: [0x1; 7],
    },
    R632KhU32Obs {
        label: "7C4B80",
        vals: [0x1; 7],
    },
    R632KhU32Obs {
        label: "5B46BE",
        vals: [0x10001; 7],
    },
    R632KhU32Obs {
        label: "5B46C2",
        vals: [0x10001; 7],
    },
    R632KhU32Obs {
        label: "5B46C6",
        vals: [0x1; 7],
    },
    R632KhU32Obs {
        label: "82650C",
        vals: [0x1; 7],
    },
    R632KhU32Obs {
        label: "826568",
        vals: [0x1; 7],
    },
    R632KhU32Obs {
        label: "7C4D24",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4D40",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4D48",
        vals: [0x1; 7],
    },
    R632KhU32Obs {
        label: "7C4D64",
        vals: [0x65766952; 7],
    },
    R632KhU32Obs {
        label: "7C4D64+20",
        vals: [0xA; 7],
    },
    R632KhU32Obs {
        label: "7C4D64+100",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4D78",
        vals: [0xA; 7],
    },
    R632KhU32Obs {
        label: "7C4DC8",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "85546C",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "855468",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "64F1A4",
        vals: [
            0x5C3702C, 0x32A702C, 0x335702C, 0x32C702C, 0x32A702C, 0x0, 0x322702C,
        ],
    },
    R632KhU32Obs {
        label: "5C3A10",
        vals: [0x4EC6F0; 7],
    },
    R632KhU32Obs {
        label: "7C4D30",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4D34",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C3C18",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "825D54",
        vals: [0x1; 7],
    },
    R632KhU32Obs {
        label: "5B9A54",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "82155C",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "741D70",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4BE8",
        vals: [0x22E, 0x0, 0x0, 0x29C, 0x2A1, 0x0, 0x0],
    },
    R632KhU32Obs {
        label: "82651C",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "825D44",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4BF0",
        vals: [
            0x4DF7492, 0x5014659, 0x502616D, 0x6B1D092, 0x6B2BD05, 0xA96E476, 0xAB36AD5,
        ],
    },
    R632KhU32Obs {
        label: "825DA0",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "82650E",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "81B008",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "65A9D0",
        vals: [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0x0, 0x43F],
    },
    R632KhU32Obs {
        label: "661A7C",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "7C4CA0",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "5B2C44",
        vals: [0xB597, 0xB64B, 0x4E27, 0xA997, 0x772F, 0xF874AF01, 0xEA1F],
    },
    R632KhU32Obs {
        label: "5B2C48",
        vals: [
            0x4DF7493, 0x5014659, 0x502616D, 0x6B1D093, 0x6B2BD05, 0x1, 0xAB36AD5,
        ],
    },
    R632KhU32Obs {
        label: "689DBC",
        vals: [
            0xACE2B597, 0x6A1AB64B, 0x2C894E27, 0x1F5DA997, 0xFE4772F, 0x0, 0x7CDFEA1F,
        ],
    },
    R632KhU32Obs {
        label: "5CB4C8",
        vals: [0x0; 7],
    },
    R632KhU32Obs {
        label: "59F4F6",
        vals: [0x45525453; 7],
    },
    R632KhU32Obs {
        label: "5C61DF",
        vals: [0x23F00206; 7],
    },
];

pub const R632KH_U64_OBS: [R632KhU64Obs; 2] = [
    R632KhU64Obs {
        label: "591F50",
        vals: [
            0x4024000000000000,
            0x4024000000000000,
            0x4024000000000000,
            0x4024000000000000,
            0x4024000000000000,
            0x4024000000000000,
            0x4024000000000000,
        ],
    },
    R632KhU64Obs {
        label: "591F58",
        vals: [
            0x4008000000000000,
            0x4008000000000000,
            0x4008000000000000,
            0x4008000000000000,
            0x4008000000000000,
            0x4008000000000000,
            0x4008000000000000,
        ],
    },
];

// ---------------------------------------------------------------------------
// sub_52DD70 -- stream handle cancel walk
// ---------------------------------------------------------------------------

pub const R632KH_52DD70_MSG: &str = "STREAM_cancelrequest - invalid stream handle\n";
pub const R632KH_52DD70_STATE_CANCEL: u32 = 1;
pub const R632KH_52DD70_STATE_DONE: u32 = 4;
pub const R632KH_52DD70_WRAP: u32 = u32::MAX;
pub const R632KH_52DD70_CANCELLED: u32 = 0xFFFF_FFFE;
pub const R632KH_52DD70_LEN_MASK: u32 = 0x00FF_FFFF;
pub const R632KH_52DD70_TAG_SHIFT: u32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R632Kh52RecState {
    Absent,
    Cancel,
    Marked,
    AlreadyDone,
}

pub fn r632kh_52dd70_rec_state(present: bool, state: u32) -> R632Kh52RecState {
    if !present {
        R632Kh52RecState::Absent
    } else if state == R632KH_52DD70_STATE_DONE {
        R632Kh52RecState::AlreadyDone
    } else if state == R632KH_52DD70_STATE_CANCEL {
        R632Kh52RecState::Cancel
    } else {
        R632Kh52RecState::Marked
    }
}

pub fn r632kh_52dd70_range_source(is_tail_record: bool, rec16: u32, rec73: u32) -> u32 {
    if is_tail_record {
        rec16
    } else {
        rec73
    }
}

pub fn r632kh_52dd70_limit_source(rec3: u32, rec3_flag: u32, rec292: u32, rec17: u32) -> u32 {
    if rec3 != 0 && rec3_flag != 1 {
        rec292
    } else {
        rec17
    }
}

pub fn r632kh_52dd70_frag_len(word1: u32) -> u32 {
    word1 & R632KH_52DD70_LEN_MASK
}

pub fn r632kh_52dd70_frag_owner(word1: u32) -> u32 {
    word1 >> R632KH_52DD70_TAG_SHIFT
}

pub fn r632kh_52dd70_frag_match(slot_tag: u32, word1: u32) -> bool {
    r632kh_52dd70_frag_owner(word1) == (slot_tag & 0xFF)
}

pub fn r632kh_52dd70_is_wrap(word0: u32) -> bool {
    word0 == R632KH_52DD70_WRAP
}

pub fn r632kh_52dd70_remaining(slot2: u32, frag_len: u32) -> u32 {
    slot2.wrapping_sub(frag_len)
}

// ---------------------------------------------------------------------------
// sub_4F77E0 -- level transition state machine
// ---------------------------------------------------------------------------

pub const R632KH_4F77E0_SAVED_BYTES: usize = 6308;
pub const R632KH_4F77E0_ROLLBACK_BYTES: usize = 3868;
pub const R632KH_4F77E0_RET_EARLY: u32 = 11;
pub const R632KH_4F77E0_RET_CONTINUE: u32 = 12;
pub const R632KH_4F77E0_RET_MENU: u32 = 10;

pub fn r632kh_4f77e0_state_after_clear(v13: u32) -> u32 {
    if v13 == 1 {
        0
    } else {
        2
    }
}

pub fn r632kh_4f77e0_promote(
    state: u32,
    v12_nonzero: bool,
    bec_gt1: bool,
    word82650e: bool,
    d826518_nonzero: bool,
) -> u32 {
    if state != 1 && !v12_nonzero && bec_gt1 && (word82650e || !d826518_nonzero) {
        2
    } else {
        state
    }
}

pub fn r632kh_4f77e0_final_code(state: u32, f7c4bf4: u32) -> u32 {
    if state == 0 {
        if f7c4bf4 == 4 {
            11
        } else {
            12
        }
    } else if state <= 1 {
        10
    } else {
        11
    }
}

pub fn r632kh_4f77e0_failure_code(v13: u32) -> u32 {
    if v13 == 0 {
        11
    } else {
        12
    }
}

pub fn r632kh_4f77e0_gate_hit(bec_gt1: bool, d826518_nonzero: bool) -> bool {
    bec_gt1 && d826518_nonzero
}

// ---------------------------------------------------------------------------
// sub_440300 -- camera/transform refresh and candidate scan
// ---------------------------------------------------------------------------

pub const R632KH_440300_TURN_RATE_BITS: u32 = 1_067_030_938; // 0x3F99999A = 1.2f
pub const R632KH_440300_SCALE_BITS: u32 = 0x3780_0000; // 2^-16 = 1.5258789e-5
pub const R632KH_440300_LIST_COUNT: u32 = 1;
pub const R632KH_440300_HANDLE_OFF: u32 = 336;

pub fn r632kh_440300_candidate(flags504: u8, bec: u32, slot_count_word: u16, d684: u32) -> bool {
    let first = (flags504 & 4) == 0 || bec <= 1 || slot_count_word == 0;
    first && d684 == 0 && (flags504 as i8) >= 0 && (flags504 & 1) != 0
}

pub fn r632kh_440300_pick(records: &[(u8, u32, u16)], bec: u32) -> Option<usize> {
    records
        .iter()
        .enumerate()
        .find(|(_, &(flags, d684, slot))| r632kh_440300_candidate(flags, bec, slot, d684))
        .map(|(i, _)| i)
}

pub fn r632kh_440300_scaled(value: i32) -> f32 {
    value as f32 * f32::from_bits(R632KH_440300_SCALE_BITS)
}

// ---------------------------------------------------------------------------
// sub_44AEA0 -- per-slot blend state
// ---------------------------------------------------------------------------

pub const R632KH_44AEA0_BLEND_BITS: u32 = 0x3E38_51EC; // 0.18f
pub const R632KH_44AEA0_DOUBLE_FACTOR_BITS: u32 = 0x4010_0000; // 2.25
pub const R632KH_44AEA0_TABLE_RECORD_BYTES: usize = 864;
pub const R632KH_44AEA0_TABLE_SLOT_BYTES: usize = 36;
pub const R632KH_44AEA0_SLOT_STRIDE: usize = 12;
pub const R632KH_44AEA0_SAVE_OFFSET: usize = 2512;
pub const R632KH_44AEA0_STATE_OFFSET: usize = 2508;
pub const R632KH_44AEA0_RESULT_OFFSET: usize = 2560;
pub const R632KH_44AEA0_DWORD_STATE: u32 = 224;

pub const R632KH_5BFE1C_HEAD: [u8; 32] = [
    1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 3, 0, 0, 0,
];

pub fn r632kh_44aea0_blend(a3: u32, v12: f32, v13: f32) -> (f32, f32) {
    if a3 == 2 {
        (v12 * f32::from_bits(R632KH_44AEA0_DOUBLE_FACTOR_BITS), 1.0)
    } else {
        (v12, v13)
    }
}

pub fn r632kh_44aea0_tint(word420: u16, d808: u32, d472: u32, table_byte: u8) -> u32 {
    if word420 != 0 || d808 == 0 {
        d472
    } else {
        u32::from(table_byte & 0x1F)
    }
}

pub fn r632kh_44aea0_table_index(rec224: u32, v15: u32) -> usize {
    R632KH_44AEA0_TABLE_RECORD_BYTES * rec224 as usize
        + R632KH_44AEA0_TABLE_SLOT_BYTES * v15 as usize
}

// ---------------------------------------------------------------------------
// sub_504E40 -- DirectDraw capability probe
// ---------------------------------------------------------------------------

pub const R632KH_504E40_DDRAW: &str = "DDRAW.DLL";
pub const R632KH_504E40_DRAW_CREATE: &str = "DirectDrawCreate";
pub const R632KH_504E40_IID1: [u8; 16] = [
    0xE0, 0xF3, 0xA6, 0xB3, 0x43, 0x2B, 0xCF, 0x11, 0xA2, 0xDE, 0x00, 0xAA, 0x00, 0xB9, 0x33, 0x56,
];
pub const R632KH_504E40_IID2: [u8; 16] = [
    0x00, 0x4E, 0x04, 0xDA, 0xB2, 0x69, 0xD0, 0x11, 0xA1, 0xD5, 0x00, 0xAA, 0x00, 0xB8, 0xDF, 0xBB,
];
pub const R632KH_504E40_COOP_FLAG: u32 = 8;
pub const R632KH_504E40_CAPS: u32 = 512;
pub const R632KH_504E40_STRUCT_BYTES: usize = 108;
pub const R632KH_504E40_STAGE_VERSION: u8 = 0;
pub const R632KH_504E40_STAGE_LOAD: u8 = 1;
pub const R632KH_504E40_STAGE_CREATE: u8 = 2;
pub const R632KH_504E40_STAGE_QI1: u8 = 3;
pub const R632KH_504E40_STAGE_COOP: u8 = 4;
pub const R632KH_504E40_STAGE_SURFACE: u8 = 5;
pub const R632KH_504E40_STAGE_QI2: u8 = 6;

pub fn r632kh_504e40_version_ok(major: u8) -> bool {
    major >= 4
}

pub fn r632kh_504e40_result(failed_stage: Option<u8>) -> u32 {
    match failed_stage {
        None => 5,
        Some(3) => 1,
        Some(6) => 3,
        Some(_) => 0,
    }
}

// ---------------------------------------------------------------------------
// sub_419530 -- per-AI reset and flag derivation
// ---------------------------------------------------------------------------

pub const R632KH_419530_ZERO_OFFSETS: [u32; 23] = [
    1464, 1668, 688, 2056, 2052, 2060, 2064, 2068, 2080, 2084, 2072, 532, 2088, 1456, 1460, 2100,
    2096, 1448, 1452, 1524, 1644, 1772, 1892,
];
pub const R632KH_419530_ONE_OFFSET: u32 = 2076;
pub const R632KH_419530_ONE_BITS: u32 = 1_065_353_216;
pub const R632KH_419530_FLAG_FIELD: u32 = 504;
pub const R632KH_419530_FLAG_OUT: u32 = 1448;
pub const R632KH_419530_SPEED_FIELD: u32 = 1764;
pub const R632KH_419530_SPEED_SRC: u32 = 1140;
pub const R632KH_419530_SPEED_SRC_FIELD: u32 = 384;
pub const R632KH_419530_STATE_FIELD: u32 = 1524;
pub const R632KH_419530_GATE_STATE: u32 = 0x7C4CFC;
pub const R632KH_419530_GATE_STATE2: u32 = 0x7C4CF8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Kh419Out {
    pub flag1448: u8,
    pub flag504: u8,
    pub speed_from_parent: bool,
    pub state1524: u32,
    pub returns_state: bool,
}

pub fn r632kh_419530_init(flag504: u8, gate_cfc: bool, gate_cf8: bool) -> R632Kh419Out {
    let mut flag = flag504;
    let mut out1448 = 0u8;
    if flag & 0x10 != 0 {
        out1448 |= 2;
    }
    if flag & 0x20 != 0 && flag & 0x04 == 0 {
        out1448 |= 2;
    }
    if flag & 0x04 != 0 {
        flag &= !2;
    }
    let speed = flag & 0x20 != 0;
    let mut state = 0u32;
    if gate_cfc {
        state = 1;
    }
    if gate_cf8 {
        state = if flag & 0x04 != 0 { 2 } else { 1 };
    }
    R632Kh419Out {
        flag1448: out1448,
        flag504: flag,
        speed_from_parent: speed,
        state1524: state,
        returns_state: gate_cf8,
    }
}

// ---------------------------------------------------------------------------
// sub_475F40 -- lobby row refresh
// ---------------------------------------------------------------------------

pub const R632KH_475F40_ROWS: usize = 5;
pub const R632KH_475F40_TEXT_ROW_BYTES: usize = 64;
pub const R632KH_475F40_ENTRY_PTRS: [u32; 5] = [0x68F9D4, 0x68FAEC, 0x68FC04, 0x68FD1C, 0x68FE34];
pub const R632KH_475F40_ROW_OFFSETS: [usize; 5] = [28, 35, 42, 49, 56];

pub fn r632kh_475f40_enabled(i: usize, count: u32) -> bool {
    (i as u32) < count
}

pub fn r632kh_475f40_byte118(active: bool, lookup: i32) -> i32 {
    if !active {
        -1
    } else if lookup != -1 {
        lookup
    } else {
        -2
    }
}

pub fn r632kh_475f40_flag_bit0(active: bool, v14_hit: bool, v7: i32, i: i32) -> u8 {
    if !active {
        1
    } else {
        u8::from(v14_hit && v7 != -1 && i != v7)
    }
}

pub fn r632kh_475f40_text_offset(i: usize) -> usize {
    R632KH_475F40_TEXT_ROW_BYTES * i
}

// ---------------------------------------------------------------------------
// sub_51D7B0 -- profile table init and relay chunking
// ---------------------------------------------------------------------------

pub const R632KH_51D7B0_RECORDS: usize = 16;
pub const R632KH_51D7B0_RECORD_BYTES: usize = 112;
pub const R632KH_51D7B0_TABLE_BYTES: usize = 1792;
pub const R632KH_51D7B0_CHUNK_BYTES: usize = 248;
pub const R632KH_51D7B0_RELAY_BYTES: usize = 0x7C54A4 - 0x7C4BE0;
pub const R632KH_51D7B0_SHORT_LIMIT: u32 = 0x32;
pub const R632KH_51D7B0_ENTRY_DWORDS: usize = 28;

pub fn r632kh_51d7b0_copy_count(word82650c: u32) -> usize {
    if word82650c == 0 {
        R632KH_51D7B0_RECORDS
    } else {
        0
    }
}

pub fn r632kh_51d7b0_chunk_len(remaining: usize) -> usize {
    remaining.min(R632KH_51D7B0_CHUNK_BYTES)
}

pub fn r632kh_51d7b0_chunk_count(total: usize) -> usize {
    (total + R632KH_51D7B0_CHUNK_BYTES - 1) / R632KH_51D7B0_CHUNK_BYTES
}

pub fn r632kh_51d7b0_short(entry20: u32) -> bool {
    entry20 < R632KH_51D7B0_SHORT_LIMIT
}

pub fn r632kh_51d7b0_selected_word(raw: u32) -> u32 {
    raw >> 16
}

pub fn r632kh_51d7b0_skip_mark(enabled: bool, k: usize, selected: u32) -> bool {
    enabled && k as u32 != selected
}

// ---------------------------------------------------------------------------
// sub_41B8B0 -- AI steering mode select
// ---------------------------------------------------------------------------

pub const R632KH_41B8B0_SLOW_BAND_BITS: u64 = 0x4024_0000_0000_0000; // 10.0
pub const R632KH_41B8B0_TURN_BAND_BITS: u64 = 0x4008_0000_0000_0000; // 3.0
pub const R632KH_41B8B0_FLAG_MASKS: [u8; 5] = [0x40, 0x04, 0x10, 0x08, 0x80];
pub const R632KH_41B8B0_FLAG_TARGETS: [u32; 5] = [0x41B0A0, 0x41B110, 0x41B1D0, 0x41B250, 0x41B400];
pub const R632KH_41B8B0_LATE_TARGET: u32 = 0x41B7E0;
pub const R632KH_41B8B0_SLOW_TARGET: u32 = 0x41B6D0;
pub const R632KH_41B8B0_TURN_TARGET: u32 = 0x41B1D0;
pub const R632KH_41B8B0_HEALTH_TARGET: u32 = 0x448FC0;

pub fn r632kh_41b8b0_flag_route(flags1449: u8) -> Option<u32> {
    for i in 0..R632KH_41B8B0_FLAG_MASKS.len() {
        if flags1449 & R632KH_41B8B0_FLAG_MASKS[i] != 0 {
            return Some(R632KH_41B8B0_FLAG_TARGETS[i]);
        }
    }
    None
}

pub fn r632kh_41b8b0_late_gate(tag1516: u32, tag248: u32, f2084: f32) -> bool {
    tag1516 != 0
        && tag1516 != tag248
        && (f2084 as f64) < f64::from_bits(R632KH_41B8B0_SLOW_BAND_BITS)
}

pub fn r632kh_41b8b0_speed_route(v377: i32, f521: f32) -> u32 {
    if (f521 as f64) > f64::from_bits(R632KH_41B8B0_SLOW_BAND_BITS) {
        0
    } else if v377 > 8 {
        6
    } else if v377 > 4 {
        0x10
    } else {
        0
    }
}

pub fn r632kh_41b8b0_slow_counter(abs271: f32, counter: u32) -> u32 {
    if (abs271.abs() as f64) < f64::from_bits(R632KH_41B8B0_TURN_BAND_BITS) {
        counter.wrapping_add(1)
    } else {
        counter
    }
}

pub fn r632kh_41b8b0_counter_route(counter: u32) -> u32 {
    if (counter as u8 & 0x20) != 0 {
        0x10
    } else {
        0
    }
}

pub fn r632kh_41b8b0_counter_limit(counter: u32) -> bool {
    counter > 1000
}

// ---------------------------------------------------------------------------
// sub_4C29A0 -- menu/setup bring-up
// ---------------------------------------------------------------------------

pub const R632KH_4C29A0_CALLBACK: u32 = 0x4EC6F0;
pub const R632KH_4C29A0_LABEL_GRID: &str = "gridtest";
pub const R632KH_4C29A0_LABEL_SETUP: &str = "setup";
pub const R632KH_4C29A0_MENUS: [&[&str]; 7] = [
    &["loadsave", "setup"],
    &["main", "setup"],
    &["mainsplt", "setup"],
    &["mainmult", "connect", "setup"],
    &["connect", "setup"],
    &[
        "rnetloby", "rnetmain", "rnetname", "rnetlog", "connect", "setup",
    ],
    &["rnetlog", "connect", "setup"],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R632Kh4cRoute {
    None,
    LoadSave,
    Main,
    MainSplit,
    MainMulti,
    Connect,
    RnetLobby,
    RnetLog,
    Custom,
}

pub fn r632kh_4c29a0_route(
    a1_nonzero: bool,
    flag_5b9a54: bool,
    flag_825d44: bool,
    v_7c4bec: u32,
    v_82651c: u32,
    flag_82650e: bool,
    v_7c4bf4: u32,
) -> R632Kh4cRoute {
    if a1_nonzero {
        return R632Kh4cRoute::LoadSave;
    }
    if flag_5b9a54 {
        return if flag_825d44 {
            R632Kh4cRoute::RnetLog
        } else {
            R632Kh4cRoute::None
        };
    }
    if v_7c4bec != 0 {
        if v_7c4bec == 1 {
            return R632Kh4cRoute::MainSplit;
        }
        if v_82651c == 2 {
            return R632Kh4cRoute::RnetLobby;
        }
        return if flag_82650e {
            R632Kh4cRoute::Connect
        } else {
            R632Kh4cRoute::MainMulti
        };
    }
    if v_7c4bf4 == 4 {
        R632Kh4cRoute::Custom
    } else {
        R632Kh4cRoute::Main
    }
}

pub fn r632kh_4c29a0_label(gridtest: bool) -> &'static str {
    if gridtest {
        R632KH_4C29A0_LABEL_GRID
    } else {
        R632KH_4C29A0_LABEL_SETUP
    }
}

// ---------------------------------------------------------------------------
// sub_4E64C0 -- grid/list row layout
// ---------------------------------------------------------------------------

pub const R632KH_4E64C0_ACTIVE: u32 = 0xFF02_132A; // -16641238
pub const R632KH_4E64C0_IDLE: u32 = 0xFF00_0F26; // -16773338
pub const R632KH_4E64C0_SHADE: u32 = 0xFF34_F9D5; // -13305387
pub const R632KH_4E64C0_GRID: u32 = 0xFF04_1658; // -16509352
pub const R632KH_4E64C0_SELECTED: i32 = -1;
pub const R632KH_4E64C0_EDGE_TRIM: u8 = 3;
pub const R632KH_4E64C0_WIDTH_TABLE: u32 = 0x81B008;
pub const R632KH_4E64C0_WIDTH_BASE: u32 = 132;

pub fn r632kh_4e64c0_width(i: usize, count: usize, raw: u8) -> i32 {
    let mut w = i32::from(raw);
    if i == 0 || i + 1 == count {
        w -= i32::from(R632KH_4E64C0_EDGE_TRIM);
    }
    w
}

pub fn r632kh_4e64c0_x(i: usize, count: usize, base: i32, widths: &[u8]) -> i32 {
    let mut x = base;
    for w in &widths[..i] {
        x += i32::from(*w);
    }
    if i == 0 {
        x += i32::from(R632KH_4E64C0_EDGE_TRIM);
    }
    x + (r632kh_4e64c0_width(i, count, widths[i]) >> 1)
}

pub fn r632kh_4e64c0_colors(i: usize, selected: i32) -> (u32, u32) {
    if i as i32 == selected {
        (R632KH_4E64C0_ACTIVE, 0xFFFF_FFFF)
    } else {
        (R632KH_4E64C0_IDLE, R632KH_4E64C0_SHADE)
    }
}

pub fn r632kh_4e64c0_selected(raw: u32) -> i32 {
    (raw >> 16) as i32
}

// ---------------------------------------------------------------------------
// sub_407CD0 -- animated table/track step
// ---------------------------------------------------------------------------

pub const R632KH_407CD0_TABLE_BASE: u32 = 0x5CB4C8;
pub const R632KH_407CD0_TABLE_RECORD: usize = 20;
pub const R632KH_407CD0_STATE: u32 = 0x5B2C44;
pub const R632KH_407CD0_MULT: u32 = 0x5B2C48;
pub const R632KH_407CD0_ACC: u32 = 0x689DBC;
pub const R632KH_407CD0_MODE: u32 = 0x7C4CA0;
pub const R632KH_407CD0_TIMER: u32 = 0x65A9D0;
pub const R632KH_407CD0_TIMER_DEN: u32 = 0x661A7C;
pub const R632KH_407CD0_COPY_BYTES: usize = 7;

pub fn r632kh_407cd0_v12(total: i32, denom: i32) -> i32 {
    total / (denom + 1)
}

pub fn r632kh_407cd0_v13(v12: i32) -> i32 {
    2 * v12 / 3
}

pub fn r632kh_407cd0_v1(product: u32) -> u32 {
    (product & 0x00FF_FF00) >> 8
}

pub fn r632kh_407cd0_frac(v1: u32, v12: i32) -> i32 {
    let half = (v12 / 2) as u32;
    (v1.wrapping_mul(half) >> 16) as i32
}

pub fn r632kh_407cd0_pos(slot: i32, v12: i32, v1: u32) -> i32 {
    r632kh_407cd0_frac(v1, v12) + v12 * slot
}

pub fn r632kh_407cd0_cond(acc: u32) -> bool {
    ((5 * ((acc & 0x00FF_FF00) >> 8)) >> 16) != 0
}

/// `7C4CA0 != 1` path: first product feeds `v1`, then the truncated product is
/// multiplied again and becomes the new state / accumulator.
pub fn r632kh_407cd0_step_first(state: u32, mult: u32) -> (u32, u16, u32) {
    let product = state.wrapping_mul(mult);
    let v1 = r632kh_407cd0_v1(product);
    (v1, (product & 0xFFFF) as u16, product)
}

pub fn r632kh_407cd0_step_second(state: u32, mult: u32) -> (u32, u16, u32, bool) {
    let product = state.wrapping_mul(mult);
    let v1 = r632kh_407cd0_v1(product);
    let acc = (product & 0xFFFF).wrapping_mul(mult);
    (v1, (acc & 0xFFFF) as u16, acc, r632kh_407cd0_cond(acc))
}

mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R632KH_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u32 obs {label}"))
            .vals
    }

    fn obs64(label: &str) -> [u64; 7] {
        R632KH_U64_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u64 obs {label}"))
            .vals
    }

    #[test]
    fn r632kh_table_pins() {
        assert_eq!(R632KH_FUNCS.len(), 12);
        let mut total = 0u32;
        for f in &R632KH_FUNCS {
            total += u32::from(f.size);
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert_ne!(f.fnv64, 0, "{}", f.name);
            assert!(f.test.starts_with("r632kh_"), "{}", f.name);
        }
        assert_eq!(total, R632KH_TOTAL_BYTES);
        assert_eq!(R632KH_TOTAL_BYTES, 7040);
        assert_eq!(R632KH_U32_OBS.len(), 68);
        assert_eq!(R632KH_U64_OBS.len(), 2);
        assert_eq!(R632KH_DUMPS[0], "pairfinal");
        assert_eq!(R632KH_DUMPS[6], "pause");
        assert_eq!(R632KH_FUNCS.iter().filter(|f| !f.uniform).count(), 1);
        let f = R632KH_FUNCS
            .iter()
            .find(|f| f.name == "sub_4C29A0")
            .unwrap();
        assert_eq!((f.ea, f.size, f.uniform), (0x004C_29A0, 595, false));
        assert_eq!(R632KH_4C29A0_PATCH_OFFSET, 0x215);
        assert_eq!(R632KH_4C29A0_PATCH_BYTE_OFFSETS, [0x218, 0x219]);
        assert_eq!(R632KH_4C29A0_ORIGINAL_TARGET, 0x51A530);
        assert_eq!(R632KH_4C29A0_PATCH_TARGETS[0], 0x7122_141F);
        assert_eq!(R632KH_4C29A0_PATCH_TARGETS[1], 0x7347_141F);
        assert_eq!(R632KH_4C29A0_PATCH_TARGETS[5], 0x7319_141F);
        assert_eq!(R632KH_4C29A0_PIN_GROUPS[0].2, f.fnv64);
        assert_eq!(R632KH_4C29A0_PIN_GROUPS[0].1, f.sha256);
    }

    #[test]
    fn r632kh_52dd70_stream_cancel() {
        assert_eq!(R632KH_52DD70_MSG.len(), 45);
        assert_eq!(obs("59F4F6")[0], u32::from_le_bytes(*b"STRE"));
        assert_eq!(R632KH_52DD70_MSG.as_bytes()[44], b'\n');
        assert_eq!(r632kh_52dd70_rec_state(false, 0), R632Kh52RecState::Absent);
        assert_eq!(r632kh_52dd70_rec_state(true, 1), R632Kh52RecState::Cancel);
        assert_eq!(
            r632kh_52dd70_rec_state(true, 4),
            R632Kh52RecState::AlreadyDone
        );
        assert_eq!(r632kh_52dd70_rec_state(true, 2), R632Kh52RecState::Marked);
        assert_eq!(
            r632kh_52dd70_range_source(true, 0x1111_0000, 0x2222_0000),
            0x1111_0000
        );
        assert_eq!(
            r632kh_52dd70_range_source(false, 0x1111_0000, 0x2222_0000),
            0x2222_0000
        );
        assert_eq!(r632kh_52dd70_limit_source(0, 0, 0xAAAA, 0xBBBB), 0xBBBB);
        assert_eq!(r632kh_52dd70_limit_source(5, 1, 0xAAAA, 0xBBBB), 0xBBBB);
        assert_eq!(r632kh_52dd70_limit_source(5, 0, 0xAAAA, 0xBBBB), 0xAAAA);
        for (word, tag, want) in [
            (0xA512_3456u32, 0xA5u32, true),
            (0xA512_3456, 0x5A, false),
            (0x0012_3456, 0x00, true),
            (0xFF12_3456, 0xFF, true),
        ] {
            assert_eq!(r632kh_52dd70_frag_owner(word), word >> 24);
            assert_eq!(r632kh_52dd70_frag_match(tag, word), want);
        }
        assert_eq!(r632kh_52dd70_frag_len(0xA512_3456), 0x0012_3456);
        assert_eq!(r632kh_52dd70_frag_len(0xFFFF_FFFF), 0x00FF_FFFF);
        assert!(r632kh_52dd70_is_wrap(0xFFFF_FFFF));
        assert!(!r632kh_52dd70_is_wrap(0xFFFF_FFFE));
        assert_eq!(r632kh_52dd70_remaining(100, 20), 80);
        assert_eq!(r632kh_52dd70_remaining(10, 20), 0xFFFF_FFF6);
    }

    #[test]
    fn r632kh_4f77e0_level_state() {
        assert_eq!(obs("7C3C04"), [0x18A4; 7]);
        assert_eq!(obs("7C3C04")[0] as usize, R632KH_4F77E0_SAVED_BYTES);
        assert_eq!(R632KH_4F77E0_SAVED_BYTES, 6308);
        assert_eq!(R632KH_4F77E0_ROLLBACK_BYTES, 3868);
        assert_eq!(obs("7C3C10"), [0; 7]);
        assert_eq!(obs("7C4BE4"), [0; 7]);
        assert_eq!(obs("7C3C00"), [0; 7]);
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("826518"), [0; 7]);
        assert_eq!(obs("853B18"), [0; 7]);
        assert_eq!(obs("853B40"), [0; 7]);
        assert_eq!(obs("7C4BF4"), [0; 7]);
        assert_eq!(obs("729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("853B38"), [2, 2, 2, 2, 2, 0, 2]);
        assert_eq!(r632kh_4f77e0_state_after_clear(1), 0);
        assert_eq!(r632kh_4f77e0_state_after_clear(0), 2);
        assert_eq!(r632kh_4f77e0_state_after_clear(2), 2);
        assert_eq!(r632kh_4f77e0_promote(0, false, true, false, false), 2);
        assert_eq!(r632kh_4f77e0_promote(0, false, true, false, true), 0);
        assert_eq!(r632kh_4f77e0_promote(2, false, true, false, false), 2);
        assert_eq!(r632kh_4f77e0_promote(1, false, true, false, false), 1);
        assert_eq!(r632kh_4f77e0_promote(0, true, true, false, false), 0);
        assert_eq!(r632kh_4f77e0_final_code(0, 4), 11);
        assert_eq!(r632kh_4f77e0_final_code(0, 0), 12);
        assert_eq!(r632kh_4f77e0_final_code(1, 0), 10);
        assert_eq!(r632kh_4f77e0_final_code(2, 0), 11);
        assert_eq!(r632kh_4f77e0_final_code(99, 0), 11);
        assert_eq!(r632kh_4f77e0_failure_code(0), 11);
        assert_eq!(r632kh_4f77e0_failure_code(1), 12);
        assert!(r632kh_4f77e0_gate_hit(true, true));
        assert!(!r632kh_4f77e0_gate_hit(true, false));
    }

    #[test]
    fn r632kh_440300_target_pick() {
        assert_eq!(obs("592AD2"), [0x3780_0000; 7]);
        assert_eq!(obs("592AD2")[0], R632KH_440300_SCALE_BITS);
        assert!((r632kh_440300_scaled(65536) - 1.0).abs() < 1e-6);
        assert_eq!(R632KH_440300_TURN_RATE_BITS, 1_067_030_938);
        assert_eq!(
            f32::from_bits(R632KH_440300_TURN_RATE_BITS).to_bits(),
            0x3F99_999A
        );
        assert_eq!(obs("7C4D4C"), [1; 7]);
        assert_eq!(obs("7C4D4C")[0], R632KH_440300_LIST_COUNT);
        assert_eq!(
            obs("661A88"),
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(obs("7C4D28"), [0; 7]);
        assert_eq!(obs("853B14"), [0; 7]);
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("661D98+504"), [5, 5, 5, 5, 5, 0, 5]);
        assert_eq!(obs("661D98+684"), [0; 7]);
        assert_eq!(obs("661D98+488"), [0; 7]);
        assert_eq!(obs("8264FC")[0], 0);
        assert!(r632kh_440300_candidate(5, 0, 0, 0));
        assert!(!r632kh_440300_candidate(4, 0, 0, 0));
        assert!(!r632kh_440300_candidate(0x85, 0, 0, 0));
        assert!(!r632kh_440300_candidate(5, 0, 0, 1));
        assert!(!r632kh_440300_candidate(5, 2, 1, 0));
        assert!(r632kh_440300_candidate(5, 2, 0, 0));
        assert_eq!(r632kh_440300_pick(&[(5, 0, 0)], 0), Some(0));
        assert_eq!(r632kh_440300_pick(&[], 0), None);
        assert_eq!(r632kh_440300_pick(&[(4, 0, 0), (5, 0, 0)], 0), Some(1));
    }

    #[test]
    fn r632kh_44aea0_slot_blend() {
        assert_eq!(obs("59321D"), [0x4010_0000; 7]);
        assert_eq!(f32::from_bits(0x4010_0000), 2.25);
        assert_eq!(0.18_f32.to_bits(), R632KH_44AEA0_BLEND_BITS);
        assert_eq!(R632KH_44AEA0_BLEND_BITS, 0x3E38_51EC);
        assert_eq!(R632KH_5BFE1C_HEAD[0], obs("5BFE1C")[0] as u8);
        assert_eq!(R632KH_5BFE1C_HEAD[24], 1);
        assert_eq!(R632KH_5BFE1C_HEAD[28], 3);
        assert_eq!(R632KH_44AEA0_TABLE_RECORD_BYTES, 864);
        assert_eq!(R632KH_44AEA0_TABLE_SLOT_BYTES, 36);
        assert_eq!(R632KH_44AEA0_SLOT_STRIDE, 12);
        assert_eq!(R632KH_44AEA0_STATE_OFFSET, 2508);
        assert_eq!(R632KH_44AEA0_SAVE_OFFSET, 2512);
        assert_eq!(R632KH_44AEA0_RESULT_OFFSET, 2560);
        assert_eq!(R632KH_44AEA0_DWORD_STATE, 224);
        assert_eq!(r632kh_44aea0_table_index(1, 2), 864 + 72);
        assert_eq!(r632kh_44aea0_table_index(0, 0), 0);
        let (a, b) = r632kh_44aea0_blend(2, 2.0, 0.5);
        assert!((a - 4.5).abs() < 1e-6);
        assert_eq!(b, 1.0);
        assert_eq!(r632kh_44aea0_blend(1, 2.0, 0.5), (2.0, 0.5));
        assert_eq!(r632kh_44aea0_tint(1, 0, 7, 0xAB), 7);
        assert_eq!(r632kh_44aea0_tint(0, 1, 7, 0xAB), 11);
        assert_eq!(r632kh_44aea0_tint(0, 0, 7, 0xAB), 7);
        assert_eq!(r632kh_44aea0_tint(0, 0, 7, 0xFF), 7);
        assert_eq!(r632kh_44aea0_tint(0, 1, 7, 0xFF), 0x1F);
    }

    #[test]
    fn r632kh_504e40_ddraw_probe() {
        assert_eq!(obs("5C61DF"), [0x23F0_0206; 7]);
        assert_eq!(obs("5C61DF")[0] as u8, 6);
        assert!(r632kh_504e40_version_ok(6));
        assert!(!r632kh_504e40_version_ok(3));
        assert_eq!(R632KH_504E40_DDRAW, "DDRAW.DLL");
        assert_eq!(R632KH_504E40_DRAW_CREATE, "DirectDrawCreate");
        assert_eq!(
            R632KH_504E40_IID1,
            [
                0xE0, 0xF3, 0xA6, 0xB3, 0x43, 0x2B, 0xCF, 0x11, 0xA2, 0xDE, 0x00, 0xAA, 0x00, 0xB9,
                0x33, 0x56
            ]
        );
        assert_eq!(
            R632KH_504E40_IID2,
            [
                0x00, 0x4E, 0x04, 0xDA, 0xB2, 0x69, 0xD0, 0x11, 0xA1, 0xD5, 0x00, 0xAA, 0x00, 0xB8,
                0xDF, 0xBB
            ]
        );
        assert_eq!(R632KH_504E40_COOP_FLAG, 8);
        assert_eq!(R632KH_504E40_CAPS, 512);
        assert_eq!(R632KH_504E40_STRUCT_BYTES, 108);
        let cases: [(Option<u8>, u32); 8] = [
            (None, 5),
            (Some(0), 0),
            (Some(1), 0),
            (Some(2), 0),
            (Some(3), 1),
            (Some(4), 0),
            (Some(5), 0),
            (Some(6), 3),
        ];
        for (stage, want) in cases {
            assert_eq!(r632kh_504e40_result(stage), want, "{stage:?}");
        }
    }

    #[test]
    fn r632kh_419530_reset_flags() {
        assert_eq!(obs("7C4CFC"), [0; 7]);
        assert_eq!(obs("7C4CF8"), [0; 7]);
        assert_eq!(R632KH_419530_ZERO_OFFSETS.len(), 23);
        assert!(R632KH_419530_ZERO_OFFSETS.contains(&1464));
        assert!(R632KH_419530_ZERO_OFFSETS.contains(&1892));
        assert_eq!(R632KH_419530_ONE_OFFSET, 2076);
        assert_eq!(R632KH_419530_ONE_BITS, 1.0_f32.to_bits());
        assert_eq!(R632KH_419530_ONE_BITS, 1_065_353_216);
        assert_eq!(R632KH_419530_FLAG_OUT, 1448);
        let out = r632kh_419530_init(0x10, false, false);
        assert_eq!(
            out,
            R632Kh419Out {
                flag1448: 2,
                flag504: 0x10,
                speed_from_parent: false,
                state1524: 0,
                returns_state: false,
            }
        );
        let out = r632kh_419530_init(0x20, false, false);
        assert_eq!(out.flag1448, 2);
        assert!(out.speed_from_parent);
        assert_eq!(out.state1524, 0);
        let out = r632kh_419530_init(0x24, false, true);
        assert_eq!(out.flag1448, 0);
        assert!(out.speed_from_parent);
        assert_eq!(out.state1524, 2);
        assert!(out.returns_state);
        let out = r632kh_419530_init(0x10, false, true);
        assert_eq!(out.state1524, 1);
        assert!(out.returns_state);
        let out = r632kh_419530_init(0, true, false);
        assert_eq!(out.state1524, 1);
        assert!(!out.returns_state);
        let out = r632kh_419530_init(0, true, true);
        assert_eq!(out.state1524, 1);
        assert!(out.returns_state);
    }

    #[test]
    fn r632kh_475f40_row_state() {
        assert_eq!(obs("68AB04"), [0; 7]);
        assert_eq!(obs("7C4CE0"), [1; 7]);
        assert_eq!(obs("7C4B80"), [1; 7]);
        assert_eq!(obs("5B46BE"), [0x0001_0001; 7]);
        assert_eq!(obs("5B46C2"), [0x0001_0001; 7]);
        assert_eq!(obs("5B46C6"), [0x0000_0001; 7]);
        let words = [
            obs("5B46BE")[0] as u16,
            (obs("5B46BE")[0] >> 16) as u16,
            obs("5B46C2")[0] as u16,
            (obs("5B46C2")[0] >> 16) as u16,
            obs("5B46C6")[0] as u16,
        ];
        assert_eq!(words, [1, 1, 1, 1, 1]);
        for i in 0..R632KH_475F40_ROWS {
            assert!(r632kh_475f40_enabled(i, 5));
            assert_eq!(R632KH_475F40_ROW_OFFSETS[i], 7 * i + 28, "row index {i}");
        }
        assert!(!r632kh_475f40_enabled(5, 5));
        assert_eq!(r632kh_475f40_byte118(true, -1), -2);
        assert_eq!(r632kh_475f40_byte118(true, 7), 7);
        assert_eq!(r632kh_475f40_byte118(false, 7), -1);
        assert_eq!(r632kh_475f40_flag_bit0(false, false, 0, 0), 1);
        assert_eq!(r632kh_475f40_flag_bit0(true, false, 0, 0), 0);
        assert_eq!(r632kh_475f40_flag_bit0(true, true, 2, 0), 1);
        assert_eq!(r632kh_475f40_flag_bit0(true, true, 2, 2), 0);
        assert_eq!(r632kh_475f40_flag_bit0(true, true, -1, 0), 0);
        assert_eq!(r632kh_475f40_text_offset(4), 256);
        assert_eq!(R632KH_475F40_ENTRY_PTRS.len(), 5);
    }

    #[test]
    fn r632kh_51d7b0_chunk_copy() {
        assert_eq!(obs("82650C"), [1; 7]);
        assert_eq!(obs("826568"), [1; 7]);
        assert_eq!(obs("7C4D24"), [0; 7]);
        assert_eq!(obs("7C4D40"), [0; 7]);
        assert_eq!(obs("7C4D48"), [1; 7]);
        assert_eq!(obs("7C4D64+20"), [10; 7]);
        assert_eq!(obs("7C4D64+100"), [0; 7]);
        assert_eq!(obs("7C4D78"), [10; 7]);
        assert_eq!(obs("7C4DC8"), [0; 7]);
        assert_eq!(obs("85546C"), [0; 7]);
        assert_eq!(obs("855468"), [0; 7]);
        assert_eq!(R632KH_51D7B0_RECORDS, 16);
        assert_eq!(
            R632KH_51D7B0_RECORDS * R632KH_51D7B0_RECORD_BYTES,
            R632KH_51D7B0_TABLE_BYTES
        );
        assert_eq!(R632KH_51D7B0_TABLE_BYTES, 1792);
        assert_eq!(R632KH_51D7B0_RELAY_BYTES, 2244);
        assert_eq!(R632KH_51D7B0_RELAY_BYTES, 0x7C54A4 - 0x7C4BE0);
        assert_eq!(r632kh_51d7b0_copy_count(obs("82650C")[0]), 0);
        assert_eq!(r632kh_51d7b0_copy_count(0), 16);
        assert_eq!(
            r632kh_51d7b0_selected_word(obs("826568")[0]),
            obs("7C4D24")[0]
        );
        assert!(r632kh_51d7b0_short(obs("7C4D64+20")[0]));
        assert!(!r632kh_51d7b0_short(0x32));
        assert_eq!(obs("7C4D78")[0], obs("7C4D64+20")[0]);
        assert_eq!(obs("7C4DC8")[0], obs("7C4D64+100")[0]);
        assert_eq!(r632kh_51d7b0_chunk_count(2244), 10);
        let mut sum = 0usize;
        for i in 0..10 {
            let left = 2244 - i * R632KH_51D7B0_CHUNK_BYTES;
            let len = r632kh_51d7b0_chunk_len(left);
            sum += len;
            if i < 9 {
                assert_eq!(len, 248, "chunk {i}");
            } else {
                assert_eq!(len, 12);
            }
        }
        assert_eq!(sum, 2244);
        assert_eq!(r632kh_51d7b0_chunk_len(2244), 248);
        assert!(r632kh_51d7b0_skip_mark(true, 1, 0));
        assert!(!r632kh_51d7b0_skip_mark(true, 0, 0));
        assert!(!r632kh_51d7b0_skip_mark(
            obs("7C4D40")[0] != 0,
            1,
            obs("7C4D24")[0]
        ));
    }

    #[test]
    fn r632kh_41b8b0_route() {
        assert_eq!(obs64("591F50"), [0x4024_0000_0000_0000; 7]);
        assert_eq!(obs64("591F58"), [0x4008_0000_0000_0000; 7]);
        assert_eq!(f64::from_bits(0x4024_0000_0000_0000), 10.0);
        assert_eq!(f64::from_bits(0x4008_0000_0000_0000), 3.0);
        assert_eq!(obs("64F1A4")[5], 0);
        assert_ne!(obs("64F1A4")[0], obs("64F1A4")[5]);
        let cases: [(u8, Option<u32>); 8] = [
            (0, None),
            (0x40, Some(0x41B0A0)),
            (0x04, Some(0x41B110)),
            (0x10, Some(0x41B1D0)),
            (0x08, Some(0x41B250)),
            (0x80, Some(0x41B400)),
            (0x50, Some(0x41B0A0)),
            (0x1C, Some(0x41B110)),
        ];
        for (flags, want) in cases {
            assert_eq!(r632kh_41b8b0_flag_route(flags), want, "flags {flags:#x}");
        }
        assert!(r632kh_41b8b0_late_gate(1, 0, 9.99));
        assert!(!r632kh_41b8b0_late_gate(1, 1, 0.0));
        assert!(!r632kh_41b8b0_late_gate(0, 0, 0.0));
        assert!(!r632kh_41b8b0_late_gate(1, 0, 10.0));
        assert_eq!(r632kh_41b8b0_speed_route(9, 10.0), 6);
        assert_eq!(r632kh_41b8b0_speed_route(5, 10.0), 0x10);
        assert_eq!(r632kh_41b8b0_speed_route(4, 10.0), 0);
        assert_eq!(r632kh_41b8b0_speed_route(9, 10.5), 0);
        assert_eq!(r632kh_41b8b0_slow_counter(2.9, 5), 6);
        assert_eq!(r632kh_41b8b0_slow_counter(3.0, 5), 5);
        assert_eq!(r632kh_41b8b0_slow_counter(-2.9, 5), 6);
        assert_eq!(r632kh_41b8b0_counter_route(0x20), 0x10);
        assert_eq!(r632kh_41b8b0_counter_route(0x1F), 0);
        assert!(r632kh_41b8b0_counter_limit(1001));
        assert!(!r632kh_41b8b0_counter_limit(1000));
    }

    #[test]
    fn r632kh_4c29a0_menu_route() {
        assert_eq!(obs("5C3A10"), [0x4EC6F0; 7]);
        assert_eq!(obs("5C3A10")[0], R632KH_4C29A0_CALLBACK);
        assert_eq!(obs("7C4D30"), [0; 7]);
        assert_eq!(obs("7C4D34"), [0; 7]);
        assert_eq!(obs("7C3C18"), [0; 7]);
        assert_eq!(obs("825D54"), [1; 7]);
        assert_eq!(obs("5B9A54"), [0; 7]);
        assert_eq!(obs("82155C"), [0; 7]);
        assert_eq!(obs("741D70"), [0; 7]);
        assert_eq!(obs("82651C"), [0; 7]);
        assert_eq!(obs("825D44"), [0; 7]);
        assert_eq!(obs("825DA0"), [0; 7]);
        assert_eq!(obs("82650E"), [0; 7]);
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("7C4BF4"), [0; 7]);
        assert_eq!(
            R632KH_4C29A0_MENUS.iter().map(|m| m.len()).sum::<usize>(),
            20
        );
        assert_eq!(R632KH_4C29A0_MENUS[0], &["loadsave", "setup"][..]);
        assert_eq!(R632KH_4C29A0_MENUS[1], &["main", "setup"][..]);
        assert_eq!(R632KH_4C29A0_MENUS[2], &["mainsplt", "setup"][..]);
        assert_eq!(
            R632KH_4C29A0_MENUS[3],
            &["mainmult", "connect", "setup"][..]
        );
        assert_eq!(R632KH_4C29A0_MENUS[4], &["connect", "setup"][..]);
        assert_eq!(
            R632KH_4C29A0_MENUS[5],
            &["rnetloby", "rnetmain", "rnetname", "rnetlog", "connect", "setup"][..]
        );
        assert_eq!(R632KH_4C29A0_MENUS[6], &["rnetlog", "connect", "setup"][..]);
        let cases: [(bool, bool, bool, u32, u32, bool, u32, R632Kh4cRoute); 10] = [
            (true, false, false, 0, 0, false, 0, R632Kh4cRoute::LoadSave),
            (false, true, true, 0, 0, false, 0, R632Kh4cRoute::RnetLog),
            (false, true, false, 0, 0, false, 0, R632Kh4cRoute::None),
            (
                false,
                false,
                false,
                1,
                0,
                false,
                0,
                R632Kh4cRoute::MainSplit,
            ),
            (
                false,
                false,
                false,
                2,
                0,
                false,
                0,
                R632Kh4cRoute::MainMulti,
            ),
            (false, false, false, 2, 0, true, 0, R632Kh4cRoute::Connect),
            (
                false,
                false,
                false,
                2,
                2,
                false,
                0,
                R632Kh4cRoute::RnetLobby,
            ),
            (false, false, false, 0, 0, false, 0, R632Kh4cRoute::Main),
            (false, false, false, 0, 0, false, 4, R632Kh4cRoute::Custom),
            (false, false, false, 2, 2, true, 4, R632Kh4cRoute::RnetLobby),
        ];
        for (a1, b54, d44, bec, c1, w0e, bf4, want) in cases {
            assert_eq!(r632kh_4c29a0_route(a1, b54, d44, bec, c1, w0e, bf4), want);
        }
        assert_eq!(
            r632kh_4c29a0_route(
                false,
                obs("5B9A54")[0] != 0,
                false,
                obs("7C4BEC")[0],
                0,
                false,
                obs("7C4BF4")[0]
            ),
            R632Kh4cRoute::Main
        );
        assert_eq!(
            r632kh_4c29a0_label(obs("825DA0")[0] != 0),
            R632KH_4C29A0_LABEL_SETUP
        );
        assert_eq!(r632kh_4c29a0_label(true), R632KH_4C29A0_LABEL_GRID);
    }

    #[test]
    fn r632kh_4e64c0_row_layout() {
        assert_eq!(obs("81B008"), [0; 7]);
        assert_eq!(R632KH_4E64C0_ACTIVE, (-16_641_238_i32) as u32);
        assert_eq!(R632KH_4E64C0_IDLE, (-16_773_338_i32) as u32);
        assert_eq!(R632KH_4E64C0_SHADE, (-13_305_387_i32) as u32);
        assert_eq!(R632KH_4E64C0_GRID, (-16_509_352_i32) as u32);
        let widths = [8u8; 5];
        for (i, want) in [(0usize, 5i32), (1, 12), (2, 20), (3, 28), (4, 34)] {
            assert_eq!(r632kh_4e64c0_x(i, 5, 0, &widths), want, "row {i}");
        }
        assert_eq!(r632kh_4e64c0_width(0, 5, 8), 5);
        assert_eq!(r632kh_4e64c0_width(2, 5, 8), 8);
        assert_eq!(r632kh_4e64c0_width(4, 5, 8), 5);
        assert_eq!(r632kh_4e64c0_width(0, 1, 8), 5);
        assert_eq!(r632kh_4e64c0_width(0, 5, 2), -1);
        assert_eq!(
            r632kh_4e64c0_colors(0, 0),
            (R632KH_4E64C0_ACTIVE, 0xFFFF_FFFF)
        );
        assert_eq!(
            r632kh_4e64c0_colors(0, R632KH_4E64C0_SELECTED),
            (R632KH_4E64C0_IDLE, R632KH_4E64C0_SHADE)
        );
        assert_eq!(
            r632kh_4e64c0_colors(0, 2),
            (R632KH_4E64C0_IDLE, R632KH_4E64C0_SHADE)
        );
        assert_eq!(r632kh_4e64c0_selected(0x0002_0000), 2);
        assert_eq!(r632kh_4e64c0_selected(1), 0);
    }

    #[test]
    fn r632kh_407cd0_step_pos() {
        assert_eq!(obs("65A9D0"), [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F]);
        assert_eq!(obs("661A7C"), [0; 7]);
        assert_eq!(obs("7C4CA0"), [0; 7]);
        assert_eq!(r632kh_407cd0_v12(0x43F, 0), 1087);
        assert_eq!(r632kh_407cd0_v12(0, 0), 0);
        assert_eq!(r632kh_407cd0_v13(1087), 724);
        assert_eq!(
            r632kh_407cd0_v12(obs("65A9D0")[0] as i32, obs("661A7C")[0] as i32),
            1087
        );
        assert_eq!(
            r632kh_407cd0_step_first(0xB597, 0x4DF7493),
            (0x39B1, 0xB1B5, 0xDD39B1B5)
        );
        assert_eq!(
            r632kh_407cd0_step_second(0xB597, 0x4DF7493),
            (0x39B1, 0x0EEF, 0xF1970EEF, true)
        );
        assert_eq!(
            r632kh_407cd0_step_second(0xB64B, 0x5014659),
            (0x62E2, 0xCA9B, 0x7F32CA9B, false)
        );
        assert_eq!(r632kh_407cd0_frac(0x39B1, 1087), 122);
        assert_eq!(r632kh_407cd0_pos(1, 1087, 0x39B1), 1209);
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(
                obs("689DBC")[i] & 0xFFFF,
                obs("5B2C44")[i] & 0xFFFF,
                "index {i}"
            );
        }
        assert_eq!(obs("5CB4C8"), [0; 7]);
    }
}
