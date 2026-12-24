//! Round 628 Batch JH -- dump-numeric alignment of 12 functions (288..297 B, callers=2).
//!
//! Evidence comes from the Hex-Rays bodies under `re/decompiled/all/`, the capstone
//! disassembly of the exact pinned byte ranges, and the seven sparse, ranges-mapped
//! dumps loaded through `tools/research/dump_align_kit.py` (`kit.load()`,
//! `kit.code_pin(ea, size)`, `kit.row(...)`; never raw VA indexing).
//!
//! 11 of the 12 code ranges are byte-identical in 7/7 dumps (3517 bytes total). The
//! remaining one, `sub_51EC70`, is identical in 6/7 dumps; the `pause` capture has a
//! 5-byte `jmp` hook at entry (bytes +0..+4), while bytes +5..+289 hash identically in
//! all seven. `R628JH_51EC70_*` below records both pins so the hook is not hidden.
//!
//! The module is deliberately table-driven: const tables hold the dumped globals and
//! immediates, and the small pure state machines (dispatch, roll selection, HUD call
//! order, score slot allocation, key navigation) are executed by the tests.

#![allow(dead_code)]

pub const R628JH_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R628JhFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R628JH_FUNCS: [R628JhFn; 12] = [
    R628JhFn {
        name: "sub_51DA60",
        ea: 0x0051_DA60,
        size: 288,
        sha256: "e945b2e9f65646c7dc56b483df55cda6347ebe5dff9568328914d6a2b17ffd15",
        fnv64: 0x26C9_3775_5C92_3AE4,
        semantic: "if 82651C==1 && word82650C!=0: enter CS; 5211F0 probe false or 7C4D40!=0 -> leave+return; else 521620(&9), leave, 4FB400(0,&9,ecx,33). elif 7C4D40!=0: 5211F0(a2,a1); return. else 855449=5217A0(); if 82651C!=0 || 5211F0 probe!=0: 855448=9, 85544A=*a1, 4FB400(0,&855448,4,6)",
        test: "r628jh_51da60_dispatch",
    },
    R628JhFn {
        name: "sub_409170",
        ea: 0x0040_9170,
        size: 290,
        sha256: "ad63a2866305d82be4ac22093083eee6a1df003678979d6c842213808de6119e",
        fnv64: 0xA67E_0941_3756_969D,
        semantic: "n=5BF2B4+960; if n>=853B5C return n; r=5474D8(6,0)%6; jump[r]: 0..3 candidate,4..5 free. candidate i<661A64: p=*(661AC8[i]+1460); if p[0]==1 && p[15]>=1 -> 416590, v9=edx; v9==0 -> free. free i<661A7C: keep 661C48[i] if (byte[i+504]&4)==0 && *(i+1460)==0; if count>0 rand%count -> 416590",
        test: "r628jh_409170_candidate_scan",
    },
    R628JhFn {
        name: "sub_51EC70",
        ea: 0x0051_EC70,
        size: 290,
        sha256: "9e90ab013d6c722d4a02ad6090221cd5b485b3012c59be8010f7bef57e3f46e5",
        fnv64: 0xBC6B_97E9_E469_01DA,
        semantic: "if 853B24==0 && 7C4BE4==2 && 853B74!=0: 519FA0(853A90,...); v5=640*853B84/v3, v6=640*853B88/v3; if 853B6C==0 && 4DF6E0(57,1): 51C230(7C4BF4==4?4:3); if 853B8C!=0 && 855470==0 && 8554A4+598<v5<8554A4+618 && 14<v6<34: 853B6C=-(853B6C or 1); 855470=853B8C",
        test: "r628jh_51ec70_phase_gate",
    },
    R628JhFn {
        name: "sub_467EE0",
        ea: 0x0046_7EE0,
        size: 291,
        sha256: "c4d26a29b50e9710437679d7dbecb59cefdd06ad651b2619f6dd463a7ab3131d",
        fnv64: 0x41B6_2364_DBCA_E439,
        semantic: "v5=*(i32*)(a1+38)>>16; if a2!=0: word[a1+110]!=0 -> 536110(-1,v5) else if a2==0: word[a1+108]!=0 -> same; if word[a1+112]!=0 && a2!=0 && 4AA050(-1)!=0 && (8287C0&1)==0: v7=4AB620(); 4AB5B0(); 536110(v7,v5-4); return 49F990(3, a2!=0 ? -1 : -13305387)",
        test: "r628jh_467ee0_hud_calls",
    },
    R628JhFn {
        name: "sub_484930",
        ea: 0x0048_4930,
        size: 291,
        sha256: "2fdff2652753aca36b368031cc7ff316cc0fc30d089b8d8bdf9a7fc3bffbe014",
        fnv64: 0x7006_0DC1_E59D_F4F0,
        semantic: "17x (i16)534620 -> dwords 726C60,64,68,6C,70,74,5B7608,5B760C,726C7C,726C84,726C80,726C88,726C8C,726C90,726C94,726C98, and if (8287C0&1)==0 also 726C78; then 483200",
        test: "r628jh_484930_read_sequence",
    },
    R628JhFn {
        name: "sub_4C1030",
        ea: 0x004C_1030,
        size: 293,
        sha256: "365f213d8509a0c3b0ab4f12c21149cd55b7088875523c0112c6cc8efb1d2e31",
        fnv64: 0xC472_23C2_B28E_F097,
        semantic: "v=*(a1+1248); v9=v/375+10; v1=max(v-5000,0); v6[0]=min((10<<((v1/180)&31))+1700,5000); if 7C4CD4 in {0,2}: v6[0]=min((i32)(i64)(*(f32*)(a1+1404)*5000.0+v6[0]),10000); v6[1..2]=0; v6[3]=(i32)(1e6/v9+0.5); 46EB20(u16@741CD0,1,0,0,&7C4710,v6,0,0)",
        test: "r628jh_4c1030_purse_stats",
    },
    R628JhFn {
        name: "sub_452750",
        ea: 0x0045_2750,
        size: 294,
        sha256: "9bcf3c5c957a4149a2f37aa6f18956ffe761977d09ca12ad13c04e924f7040da",
        fnv64: 0xDF0E_F617_72DF_48B7,
        semantic: "v19=451090(&v16,&v15,&v11,0); if v19==0: 452480(v11,v16,v15); v19=4512E0(&v11); if v19==0 return false. v11[15]=452C20(); v11[13]=a4; ++v13[a4]; if v11[a4+2]==-1 || v11[a4+2]>=a5 { v11[a4+2]=a5; v11[a4+7]=a3 }; v13[a4+5]=a5; v13[a4+10]=a3; v13[a4+15]+=a6; v14+=a6; 4512E0; v12=v11[12]==0 && 452C20()!=-1; return 4512E0!=0",
        test: "r628jh_452750_agg_slots",
    },
    R628JhFn {
        name: "sub_4C3440",
        ea: 0x004C_3440,
        size: 295,
        sha256: "0296f5de057029cd888511f905e2b59c4d5a098ebd55b5a7187dd8a6bc2b805e",
        fnv64: 0xA0B9_EE8D_D859_272F,
        semantic: "a3==0 -> v14=7C4B30; a3==1 -> v14=7C4B84 (else v14 uninitialised). out+20=*(v14+16); out+100=0; out+32=*(v14+24); out+36=*(v14+28); 4510F0(0,7C4CDC,buf,0); out+40..43=buf[0x90..]; out+24=buf[3]; out+28=1; out+44..56=*(v14+36..48); 54D020(out,v14,11); out+104=a2; memcpy(out+60,5BA268,28); r=4728B0(*(out+20)); out+88..96=r[0..2]",
        test: "r628jh_4c3440_cfg_fill",
    },
    R628JhFn {
        name: "sub_401810",
        ea: 0x0040_1810,
        size: 296,
        sha256: "09cf78ecfe2c6615a98e0bb9b3cc2e20b7046e3b65f67ef7557b9363d3434e77",
        fnv64: 0xBBBB_F272_52EA_D25F,
        semantic: "if a1[364]!=0: 5CB414=*(f32*)(p+1084)>0; 5CB418=(byte[p+504]&4)? *(u32*)(p+1364)==0 : (byte[p+1449]&2)==0; 5CB41C=41C9C0(p[62],a1[62]); if 7C4CF0!=0 neg; 5CB424=5CB418^(5CB41C>=0); compare signed p[369] vs a1[369]: < ->0, == ->1, > ->2 -> 5CB420",
        test: "r628jh_401810_condition_state",
    },
    R628JhFn {
        name: "sub_509AB0",
        ea: 0x0050_9AB0,
        size: 296,
        sha256: "50abed325b498d2817358383cddfd33a639e6fe66f3aadc993cad3404b311de9",
        fnv64: 0xB3A1_8F7D_6195_D643,
        semantic: "memcpy(a2,a1+13,36); a2+12=0; a2+16=1.0f; a2+20=0. if (i32)a1[17]>=0.5: 547030(ebx=a2+24,edx=a2+12,eax=a1+13); 4E9C80(a2+24); 547030(a2+24,a2+24,a2+12); 4E9C80(a2). elif (i32)a1[14]>0.5: 547030(a2,a1+19,a2+12); 4E9C80(a2); 547030(a2+24,a2+12,a2); 4E9C80(a2+24). else: 547030(a2,a2+12,a1+19); 4E9C80(a2); 547030(a2+24,a2+12,a2); 4E9C80(a2+24)",
        test: "r628jh_509ab0_axis_branches",
    },
    R628JhFn {
        name: "sub_525800",
        ea: 0x0052_5800,
        size: 296,
        sha256: "f59df94b2cc2c2c70c332578dbab92f5736b132286184e873a03384def22e2a1",
        fnv64: 0xD311_DA58_F00B_BE8F,
        semantic: "slot=a5(stack); if 87F318[2*slot]==0: r=5474D8(10,0)%10; while r==5BF2AC r=5474D8(10,0)%10; 87F318[2*slot]=1; 87F314[2*slot]=a1; v13=127*(5625-a2)/5625; v14=(a3<<6)>>16, min(v14,127); if 87EE5C!=0 && slot==0: 54ADF0(*(87EE44),0); if 87EE60!=0 && slot==0: 54ADF0(*(87EE48),0); 87EE4C[slot]=42E290(5CF0F8,r,v13,v14); 5BF2AC=r; return r; else return slot",
        test: "r628jh_525800_slot_roll",
    },
    R628JhFn {
        name: "sub_481C50",
        ea: 0x0048_1C50,
        size: 297,
        sha256: "9c8eb3dc27c0e3198ea4168426d06a320130e3b1e74b61ab748c6a0d69d74d72",
        fnv64: 0x49A8_59DD_B380_BA75,
        semantic: "key a1: <0x4800: ==13 -> (5B7614==-1 || 480130(5B7614)) ? 1 : 0; ==27 -> 3; else 0 (state unchanged). key==0x4800 or 0x4B00: prev state=(state-1; if <0 count-1) until 480130(state)!=0; 4817A0(state); return 0. key==0x4D00 or 0x5000: next state=(state+1; if >726CF0-1 0) until 480130(state)!=0; 4817A0(state); return 0. all other keys return 0 unchanged",
        test: "r628jh_481c50_key_navigation",
    },
];

pub const R628JH_TOTAL_BYTES: u32 = 3517;

// ---------------------------------------------------------------------------
// Dump observations (all loaded through `kit.load()`; ranges-mapped values only).
// ---------------------------------------------------------------------------

pub struct R628JhU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R628JH_U32_OBS: &[R628JhU32Obs] = &[
    R628JhU32Obs {
        label: "51DA60.82651C",
        ea: 0x0082_651C,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51DA60.82650C",
        ea: 0x0082_650C,
        vals: [1; 7],
    },
    R628JhU32Obs {
        label: "51DA60.7C4D40",
        ea: 0x007C_4D40,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51DA60.855448",
        ea: 0x0085_5448,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51DA60.85544A",
        ea: 0x0085_544A,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51DA60.855450",
        ea: 0x0085_5450,
        vals: [
            0x00B4_0D00,
            0x001F_0D00,
            0x001F_0D00,
            0x028F_0D00,
            0x001F_0D00,
            0,
            0x001F_0D00,
        ],
    },
    R628JhU32Obs {
        label: "409170.5BF2B4",
        ea: 0x005B_F2B4,
        vals: [100000; 7],
    },
    R628JhU32Obs {
        label: "409170.853B5C",
        ea: 0x0085_3B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R628JhU32Obs {
        label: "409170.661A64",
        ea: 0x0066_1A64,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R628JhU32Obs {
        label: "409170.661A7C",
        ea: 0x0066_1A7C,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "409170.661C48",
        ea: 0x0066_1C48,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "409170.661AC8",
        ea: 0x0066_1AC8,
        vals: [
            0x0066_1D98,
            0x0066_1D98,
            0x0066_1D98,
            0x0066_1D98,
            0x0066_1D98,
            0,
            0x0066_1D98,
        ],
    },
    R628JhU32Obs {
        label: "409170.jump0",
        ea: 0x0040_9150,
        vals: [0x0040_91B5; 7],
    },
    R628JhU32Obs {
        label: "409170.jump4",
        ea: 0x0040_9160,
        vals: [0x0040_920A; 7],
    },
    R628JhU32Obs {
        label: "51EC70.853B24",
        ea: 0x0085_3B24,
        vals: [0, 0, 0, 0, 0, 0, 1],
    },
    R628JhU32Obs {
        label: "51EC70.7C4BE4",
        ea: 0x007C_4BE4,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51EC70.853B74",
        ea: 0x0085_3B74,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51EC70.853B84",
        ea: 0x0085_3B84,
        vals: [365, 365, 365, 365, 365, 0, 339],
    },
    R628JhU32Obs {
        label: "51EC70.853B88",
        ea: 0x0085_3B88,
        vals: [460, 460, 460, 460, 460, 0, 464],
    },
    R628JhU32Obs {
        label: "51EC70.853B6C",
        ea: 0x0085_3B6C,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51EC70.7C4BF4",
        ea: 0x007C_4BF4,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51EC70.853B8C",
        ea: 0x0085_3B8C,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51EC70.855470",
        ea: 0x0085_5470,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51EC70.8554A4",
        ea: 0x0085_54A4,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "51EC70.853A90",
        ea: 0x0085_3A90,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "467EE0.8287C0",
        ea: 0x0082_87C0,
        vals: [8; 7],
    },
    R628JhU32Obs {
        label: "4C1030.7C4CD4",
        ea: 0x007C_4CD4,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "4C1030.741CC4",
        ea: 0x0074_1CC4,
        vals: [0xFFFF_FFFF; 7],
    },
    R628JhU32Obs {
        label: "4C1030.741CCC",
        ea: 0x0074_1CCC,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "4C1030.741CD0",
        ea: 0x0074_1CD0,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "4C1030.741CD4",
        ea: 0x0074_1CD4,
        vals: [0xFFFF_FFFF; 7],
    },
    R628JhU32Obs {
        label: "4C1030.598C44",
        ea: 0x0059_8C44,
        vals: [0x459C_4000; 7],
    },
    R628JhU32Obs {
        label: "4C1030.598C48LO",
        ea: 0x0059_8C48,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "4C1030.598C48HI",
        ea: 0x0059_8C4C,
        vals: [0x412E_8480; 7],
    },
    R628JhU32Obs {
        label: "4C1030.598C50LO",
        ea: 0x0059_8C50,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "4C1030.598C50HI",
        ea: 0x0059_8C54,
        vals: [0x3FE0_0000; 7],
    },
    R628JhU32Obs {
        label: "4C3440.7C4CDC.d0",
        ea: 0x007C_4CDC,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "4C3440.7C4CDC.d3",
        ea: 0x007C_4CE8,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "4C3440.7C4CDC.d4",
        ea: 0x007C_4CEC,
        vals: [2; 7],
    },
    R628JhU32Obs {
        label: "401810.7C4CF0",
        ea: 0x007C_4CF0,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "401810.5CB414",
        ea: 0x005C_B414,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "401810.5CB418",
        ea: 0x005C_B418,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "401810.5CB41C",
        ea: 0x005C_B41C,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "401810.5CB420",
        ea: 0x005C_B420,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "401810.5CB424",
        ea: 0x005C_B424,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "525800.5BF2AC",
        ea: 0x005B_F2AC,
        vals: [0xFFFF_FFFF; 7],
    },
    R628JhU32Obs {
        label: "525800.5CF0F8",
        ea: 0x005C_F0F8,
        vals: [0xFFFF_FFFF; 7],
    },
    R628JhU32Obs {
        label: "525800.87F318",
        ea: 0x0087_F318,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "525800.87F314",
        ea: 0x0087_F314,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "525800.87EE4C",
        ea: 0x0087_EE4C,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "525800.87EE5C",
        ea: 0x0087_EE5C,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "525800.87EE60",
        ea: 0x0087_EE60,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "525800.87EE44",
        ea: 0x0087_EE44,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "525800.87EE48",
        ea: 0x0087_EE48,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "481C50.5B7614",
        ea: 0x005B_7614,
        vals: [0; 7],
    },
    R628JhU32Obs {
        label: "481C50.726CF0",
        ea: 0x0072_6CF0,
        vals: [5; 7],
    },
];

pub const R628JH_51DA60_BYTE_855449: [u8; 7] = [0; 7];

// sub_51DA60
pub const R628JH_51DA60_TAG: u8 = 9;
pub const R628JH_51DA60_MSG_LEN: u32 = 33; // 0x21, first path
pub const R628JH_51DA60_FALLBACK_LEN: u32 = 6;
pub const R628JH_51DA60_COPY_DWORDS: u32 = 4; // ecx = 4 in the fallback path
pub const R628JH_51DA60_BUF_855448: u32 = 0x0085_5448;
pub const R628JH_51DA60_BUF_85544A: u32 = 0x0085_544A;

// sub_409170
pub const R628JH_409170_ADD: u32 = 960;
pub const R628JH_409170_ROLLS: u32 = 6;
pub const R628JH_409170_JUMP: [u32; 6] = [
    0x0040_91B5,
    0x0040_91B5,
    0x0040_91B5,
    0x0040_91B5,
    0x0040_920A,
    0x0040_920A,
];
pub const R628JH_409170_ENTRY_PTRS: [u32; 8] = [
    0x0066_1D98,
    0x0066_286C,
    0x0066_3340,
    0x0066_3E14,
    0x0066_48E8,
    0x0066_53BC,
    0x0066_5E90,
    0x0066_6964,
];
pub const R628JH_409170_ENTRY_P: [u32; 8] = [
    0x005C_B588,
    0x005C_B5F0,
    0x005C_B658,
    0x005C_B6C0,
    0x005C_B728,
    0x005C_B790,
    0x005C_B7F8,
    0x005C_B860,
];
pub const R628JH_409170_ENTRY_P0: [u32; 8] = [0; 8];
pub const R628JH_409170_ENTRY_P15: [u32; 8] = [0; 8];

// sub_51EC70 (290 bytes; 6/7 exact pin, `pause` has a 5-byte entry jmp hook)
pub const R628JH_51EC70_PAUSE_SHA256: &str =
    "82c95612db65adf60d5de0caad6306c932a6a5bb0cb5fcdb237bfd7748e28364";
pub const R628JH_51EC70_PAUSE_FNV64: u64 = 0x9580_2C7F_4637_CC5C;
pub const R628JH_51EC70_TAIL_OFFSET: u32 = 5;
pub const R628JH_51EC70_TAIL_LEN: u32 = 285;
pub const R628JH_51EC70_TAIL_SHA256: &str =
    "65b79a35ae0bcb1a818b190a2665c2f02afc5deff65436674cd02f12c5a0c9a2";
pub const R628JH_51EC70_SCALE: u32 = 640;
pub const R628JH_51EC70_PHASE: u32 = 2;
pub const R628JH_51EC70_FILTER: u32 = 57;
pub const R628JH_51EC70_MODE4: u32 = 4;
pub const R628JH_51EC70_MODE_DEFAULT: u32 = 3;
pub const R628JH_51EC70_WINDOW_LO: i64 = 598;
pub const R628JH_51EC70_WINDOW_HI: i64 = 618;
pub const R628JH_51EC70_HEIGHT_LO: i64 = 14;
pub const R628JH_51EC70_HEIGHT_HI: i64 = 34;

// sub_467EE0
pub const R628JH_467EE0_FALSE_COLOR: u32 = 0xFF34_F9D5; // -13305387
pub const R628JH_467EE0_OFF_DWORD38: u32 = 38;
pub const R628JH_467EE0_OFF_W110: u32 = 110;
pub const R628JH_467EE0_OFF_W108: u32 = 108;
pub const R628JH_467EE0_OFF_W112: u32 = 112;

// sub_484930: call order + the values seen in all seven dumps (1..17).
pub const R628JH_484930_TARGETS: [(u32, u32); 17] = [
    (0x0072_6C60, 1),
    (0x0072_6C64, 2),
    (0x0072_6C68, 3),
    (0x0072_6C6C, 4),
    (0x0072_6C70, 5),
    (0x0072_6C74, 6),
    (0x005B_7608, 7),
    (0x005B_760C, 8),
    (0x0072_6C7C, 9),
    (0x0072_6C84, 10),
    (0x0072_6C80, 11),
    (0x0072_6C88, 12),
    (0x0072_6C8C, 13),
    (0x0072_6C90, 14),
    (0x0072_6C94, 15),
    (0x0072_6C98, 16),
    (0x0072_6C78, 17),
];
pub const R628JH_484930_UNCONDITIONAL: usize = 16;

// sub_4C1030
pub const R628JH_4C1030_OFF_PURSE: u32 = 1248;
pub const R628JH_4C1030_OFF_SPEC: u32 = 1404;
pub const R628JH_4C1030_DIV375: i32 = 375;
pub const R628JH_4C1030_BASE: u32 = 10;
pub const R628JH_4C1030_SUB5000: i32 = 5000;
pub const R628JH_4C1030_DIV180: i32 = 180;
pub const R628JH_4C1030_SHIFT_ADD: u32 = 1700;
pub const R628JH_4C1030_CAP_BASE: u32 = 5000; // 0x1388
pub const R628JH_4C1030_CAP_WEIGHT: u32 = 10000; // 0x2710
pub const R628JH_4C1030_WEIGHT_MUL: f32 = 5000.0;
pub const R628JH_4C1030_TIME_NUM: f64 = 1_000_000.0;
pub const R628JH_4C1030_TIME_ADD: f64 = 0.5;
pub const R628JH_4C1030_TABLE_IDX: u32 = 0xFFFF_FFFF;
pub const R628JH_4C1030_TABLE_WORD: u16 = 0; // u16 at 741CD0 for idx 0xFFFFFFFF
pub const R628JH_4C1030_CTX: u32 = 0x007C_4710;
pub const R628JH_4C1030_CALL_ENTRY: u32 = 0x0046_EB20;
pub const R628JH_4C1030_598C44_BITS: u32 = 0x459C_4000;
pub const R628JH_4C1030_598C48_BITS: u64 = 0x412E_8480_0000_0000;
pub const R628JH_4C1030_598C50_BITS: u64 = 0x3FE0_0000_0000_0000;

// sub_452750
pub const R628JH_452750_IDX_FLAG12: usize = 12;
pub const R628JH_452750_IDX_SLOT: usize = 13;
pub const R628JH_452750_IDX_PROBE: usize = 15;
pub const R628JH_452750_BASE2: usize = 2;
pub const R628JH_452750_BASE7: usize = 7;
pub const R628JH_452750_GROUP5: usize = 5;
pub const R628JH_452750_GROUP10: usize = 10;
pub const R628JH_452750_ACC15: usize = 15;
pub const R628JH_452750_NONE: i32 = -1;
pub const R628JH_452750_V13_LEN: usize = 20;
pub const R628JH_452750_V11_LEN: usize = 16;

// sub_4C3440
pub const R628JH_4C3440_SETUP: u32 = 0x007C_4CDC;
pub const R628JH_4C3440_SETUP_DWORDS: [u32; 8] = [0, 1, 0, 0, 2, 0, 0, 0];
pub const R628JH_4C3440_SETUP_DWORD3: u32 = 0;
pub const R628JH_4C3440_SETUP_TAIL: [u8; 4] = [0; 4];
pub const R628JH_4C3440_FILL: [u32; 7] = [
    0x3F80_0000,
    0,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
];
pub const R628JH_4C3440_COPY_LEN: u32 = 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628Jh4c3440Cfg {
    pub base: u32,
    pub copy11: [u8; 11],
    pub d16: u32,
    pub d24: u32,
    pub d28: u32,
    pub d36: u32,
    pub d40: u32,
    pub d44: u32,
    pub d48: u32,
}

pub const R628JH_4C3440_CFGS: [R628Jh4c3440Cfg; 2] = [
    R628Jh4c3440Cfg {
        base: 0x007C_4B30,
        copy11: [0x52, 0x69, 0x76, 0x65, 0x72, 0x00, 0x31, 0, 0, 0, 0],
        d16: 0x10,
        d24: 1,
        d28: 0,
        d36: 0,
        d40: 0,
        d44: 0,
        d48: 0,
    },
    R628Jh4c3440Cfg {
        base: 0x007C_4B84,
        copy11: [0; 11],
        d16: 0,
        d24: 1,
        d28: 0,
        d36: 0,
        d40: 0,
        d44: 0,
        d48: 1,
    },
];

// sub_401810
pub const R628JH_401810_OFF_PLAYER: u32 = 1456; // a1[364]
pub const R628JH_401810_OFF_PLAYER62: u32 = 248; // a1[62]
pub const R628JH_401810_OFF_369: u32 = 1476; // a1[369]
pub const R628JH_401810_OFF_FLOAT1084: u32 = 1084;
pub const R628JH_401810_OFF_BYTE504: u32 = 504;
pub const R628JH_401810_OFF_DWORD1364: u32 = 1364;
pub const R628JH_401810_OFF_BYTE1449: u32 = 1449;
pub const R628JH_401810_MASK_B504: u8 = 4;
pub const R628JH_401810_MASK_B1449: u8 = 2;

// sub_509AB0
pub const R628JH_509AB0_COPY_DWORDS: u32 = 9; // 36 bytes from a1+13
pub const R628JH_509AB0_HDR_RESET_OFF: u32 = 12;
pub const R628JH_509AB0_HDR_ONE_OFF: u32 = 16;
pub const R628JH_509AB0_HDR_ONE_BITS: u32 = 0x3F80_0000;
pub const R628JH_509AB0_HDR_ZERO_OFF: u32 = 20;
pub const R628JH_509AB0_HALF_BITS: u32 = 0x3F00_0000; // 0.5f
pub const R628JH_509AB0_OFF_I17: u32 = 0x44;
pub const R628JH_509AB0_OFF_I14: u32 = 0x38;
pub const R628JH_509AB0_OFF_A1_13: u32 = 0x34;
pub const R628JH_509AB0_OFF_A1_19: u32 = 0x4C;
pub const R628JH_509AB0_OUT_PLUS12: u32 = 0x0C;
pub const R628JH_509AB0_OUT_PLUS24: u32 = 0x18;

// sub_525800
pub const R628JH_525800_ROLLS: u32 = 10;
pub const R628JH_525800_TABLE: i32 = 5625; // 0x15F9
pub const R628JH_525800_SCALE: i32 = 127;
pub const R628JH_525800_SHIFT: i32 = 6;
pub const R628JH_525800_SHIFT_RIGHT: i32 = 16;
pub const R628JH_525800_CLAMP: i32 = 127;
pub const R628JH_525800_SLOT_STRIDE_DWORDS: u32 = 2;
pub const R628JH_525800_SLOT_A: u32 = 0x0087_F318;
pub const R628JH_525800_SLOT_B: u32 = 0x0087_F314;
pub const R628JH_525800_OUT: u32 = 0x0087_EE4C;
pub const R628JH_525800_FLAG_A: u32 = 0x0087_EE5C;
pub const R628JH_525800_FLAG_B: u32 = 0x0087_EE60;
pub const R628JH_525800_LATCH_A: u32 = 0x0087_EE44;
pub const R628JH_525800_LATCH_B: u32 = 0x0087_EE48;
pub const R628JH_525800_LAST: u32 = 0x005B_F2AC;
pub const R628JH_525800_FN: u32 = 0x005C_F0F8;
pub const R628JH_525800_MODEL_SLOTS: usize = 4;
pub const R628JH_525800_NONE: u32 = 0xFFFF_FFFF;

// sub_481C50
pub const R628JH_481C50_KEY_13: u16 = 0x0D;
pub const R628JH_481C50_KEY_27: u16 = 27;
pub const R628JH_481C50_KEY_4800: u16 = 0x4800;
pub const R628JH_481C50_KEY_4B00: u16 = 0x4B00;
pub const R628JH_481C50_KEY_4D00: u16 = 0x4D00;
pub const R628JH_481C50_KEY_5000: u16 = 0x5000;
pub const R628JH_481C50_STATE: u32 = 0x005B_7614;
pub const R628JH_481C50_COUNT: u32 = 0x0072_6CF0;

fn r628jh_obs(label: &str) -> &'static [u32; 7] {
    &R628JH_U32_OBS
        .iter()
        .find(|o| o.label == label)
        .unwrap_or_else(|| panic!("missing dump obs {label}"))
        .vals
}

fn r628jh_put32(buf: &mut [u8; 108], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn r628jh_get32(buf: &[u8; 108], off: usize) -> u32 {
    u32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
}

// ---------------------------------------------------------------------------
// Minimal executable models (pure Rust; no retail code/data copied).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R628Jh51Path {
    None,
    Queue33,
    Direct,
    Queue6,
}

/// sub_51DA60: returns (path, critical-section enters, leaves).
fn r628jh_51da60_model(
    g82651c: u32,
    g82650c: u16,
    g7c4d40: u32,
    probe_cs: bool,
    probe_normal: bool,
) -> (R628Jh51Path, u8, u8) {
    if g82651c == 1 && g82650c != 0 {
        if !probe_cs || g7c4d40 != 0 {
            return (R628Jh51Path::None, 1, 1);
        }
        return (R628Jh51Path::Queue33, 1, 1);
    }
    if g7c4d40 != 0 {
        return (R628Jh51Path::Direct, 0, 0);
    }
    if g82651c != 0 || probe_normal {
        (R628Jh51Path::Queue6, 0, 0)
    } else {
        (R628Jh51Path::None, 0, 0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R628Jh409Out {
    Gated,
    Candidate(usize),
    Free(usize),
    Nothing,
}

/// sub_409170 gate: (5BF2B4 + 960) < 853B5C.
fn r628jh_409170_gate(g5bf2b4: u32, g853b5c: u32) -> bool {
    g5bf2b4.wrapping_add(R628JH_409170_ADD) < g853b5c
}

fn r628jh_409170_model(
    g5bf2b4: u32,
    g853b5c: u32,
    roll: u32,
    candidates: &[(u32, i32, bool)],
    free: &[(u8, u32)],
    roll2: u32,
) -> R628Jh409Out {
    if !r628jh_409170_gate(g5bf2b4, g853b5c) {
        return R628Jh409Out::Gated;
    }
    if roll <= 3 {
        for (i, &(p0, p15, probe_ok)) in candidates.iter().enumerate() {
            if p0 == 1 && p15 >= 1 {
                if probe_ok {
                    return R628Jh409Out::Candidate(i);
                }
                break; // the scan breaks after the first qualifying candidate
            }
        }
    } else if roll > 5 {
        return R628Jh409Out::Nothing;
    }
    let kept: Vec<usize> = free
        .iter()
        .enumerate()
        .filter(|&(_, &(b504, d1460))| (b504 & 4) == 0 && d1460 == 0)
        .map(|(i, _)| i)
        .collect();
    if kept.is_empty() {
        return R628Jh409Out::Nothing;
    }
    let pick = (roll2 as usize) % kept.len();
    R628Jh409Out::Free(kept[pick])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R628Jh51ecState {
    g853b24: u32,
    g7c4be4: u32,
    g853b74: u32,
    g853a90: u32,
    g853b84: u32,
    g853b88: u32,
    g853b6c: i32,
    g7c4bf4: u32,
    g853b8c: u32,
    g855470: u32,
    g8554a4: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R628Jh51ecOut {
    state: R628Jh51ecState,
    v5: i64,
    v6: i64,
    mode_call: Option<u32>,
}

fn r628jh_51ec70_model(mut st: R628Jh51ecState, v3: u32, probe57: bool) -> R628Jh51ecOut {
    let mut out = R628Jh51ecOut {
        state: st,
        v5: 0,
        v6: 0,
        mode_call: None,
    };
    if !(st.g853b24 == 0 && st.g7c4be4 == R628JH_51EC70_PHASE && st.g853b74 != 0) || v3 == 0 {
        return out;
    }
    let v5 = i64::from(R628JH_51EC70_SCALE) * i64::from(st.g853b84) / i64::from(v3);
    let v6 = i64::from(R628JH_51EC70_SCALE) * i64::from(st.g853b88) / i64::from(v3);
    let mut mode = None;
    if st.g853b6c == 0 && probe57 {
        mode = Some(if st.g7c4bf4 == R628JH_51EC70_MODE4 {
            R628JH_51EC70_MODE4
        } else {
            R628JH_51EC70_MODE_DEFAULT
        });
    }
    let x = i64::from(st.g8554a4);
    if st.g853b8c != 0
        && st.g855470 == 0
        && x + R628JH_51EC70_WINDOW_LO < v5
        && x + R628JH_51EC70_WINDOW_HI > v5
        && v6 > R628JH_51EC70_HEIGHT_LO
        && v6 < R628JH_51EC70_HEIGHT_HI
    {
        st.g853b6c = if st.g853b6c != 0 { -st.g853b6c } else { -1 };
    }
    st.g855470 = st.g853b8c;
    out.state = st;
    out.v5 = v5;
    out.v6 = v6;
    out.mode_call = mode;
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R628Jh467Out {
    ret_arg: u32,
    calls: Vec<(u32, i32)>,
}

fn r628jh_467ee0_model(
    dword38: i32,
    w110: u16,
    w108: u16,
    w112: u16,
    a2: bool,
    probe4aa050: bool,
    probe4ab620: u32,
    g8287c0: u32,
) -> R628Jh467Out {
    let v5 = dword38 >> 16;
    let mut calls = Vec::new();
    if (a2 && w110 != 0) || (!a2 && w108 != 0) {
        calls.push((u32::MAX, v5));
    }
    if w112 != 0 && a2 && probe4aa050 && (g8287c0 & 1) == 0 {
        calls.push((probe4ab620, v5 - 4));
    }
    R628Jh467Out {
        ret_arg: if a2 {
            0xFFFF_FFFF
        } else {
            R628JH_467EE0_FALSE_COLOR
        },
        calls,
    }
}

fn r628jh_484930_model(g8287c0: u32, mut next: impl FnMut() -> i32) -> Vec<(u32, i32)> {
    let n = if g8287c0 & 1 == 0 {
        R628JH_484930_TARGETS.len()
    } else {
        R628JH_484930_UNCONDITIONAL
    };
    R628JH_484930_TARGETS[..n]
        .iter()
        .map(|&(ea, _)| (ea, (next() as i16) as i32))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct R628Jh4c1030Out {
    v9: u32,
    v6: [i32; 4],
}

fn r628jh_4c1030_model(v: i32, spec: f32, g7c4cd4: u32) -> R628Jh4c1030Out {
    let v9 = v / R628JH_4C1030_DIV375 + R628JH_4C1030_BASE as i32;
    let v1 = (v - R628JH_4C1030_SUB5000).max(0);
    let shift = ((v1 / R628JH_4C1030_DIV180) as u32) & 31;
    let raw = R628JH_4C1030_BASE
        .wrapping_shl(shift)
        .wrapping_add(R628JH_4C1030_SHIFT_ADD);
    let mut first = raw.min(R628JH_4C1030_CAP_BASE);
    if g7c4cd4 == 0 || g7c4cd4 == 2 {
        let weighted = f64::from(spec) * f64::from(R628JH_4C1030_WEIGHT_MUL) + f64::from(first);
        let w = (weighted as i64) as i32;
        first = if (w as u32) > R628JH_4C1030_CAP_WEIGHT {
            R628JH_4C1030_CAP_WEIGHT
        } else {
            w as u32
        };
    }
    let time = (R628JH_4C1030_TIME_NUM / f64::from(v9) + R628JH_4C1030_TIME_ADD) as i32;
    R628Jh4c1030Out {
        v9: v9 as u32,
        v6: [first as i32, 0, 0, time],
    }
}

#[derive(Clone, Debug, PartialEq)]
struct R628Jh452750State {
    v11: [i32; 16],
    v13: [f32; 20],
    v14: f32,
}

impl Default for R628Jh452750State {
    fn default() -> Self {
        Self {
            v11: [0; 16],
            v13: [0.0; 20],
            v14: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct R628Jh452750Out {
    state: R628Jh452750State,
    v12: bool,
    ret: bool,
}

fn r628jh_452750_model(
    mut st: R628Jh452750State,
    a4: usize,
    a5: i32,
    a3_bits: u32,
    a6: f32,
    init_ok: bool,
    repair_ok: bool,
    probe1: u32,
    probe2: u32,
    final_ok: bool,
) -> R628Jh452750Out {
    debug_assert!(a4 <= 4);
    if !init_ok && !repair_ok {
        return R628Jh452750Out {
            state: st,
            v12: false,
            ret: false,
        };
    }
    st.v11[R628JH_452750_IDX_PROBE] = probe1 as i32;
    st.v11[R628JH_452750_IDX_SLOT] = a4 as i32;
    st.v13[a4] = f32::from_bits(st.v13[a4].to_bits().wrapping_add(1));
    let slot = a4 + R628JH_452750_BASE2;
    if st.v11[slot] == R628JH_452750_NONE || st.v11[slot] >= a5 {
        st.v11[slot] = a5;
        st.v11[a4 + R628JH_452750_BASE7] = a3_bits as i32;
    }
    st.v13[a4 + R628JH_452750_GROUP5] = f32::from_bits(a5 as u32);
    st.v13[a4 + R628JH_452750_GROUP10] = f32::from_bits(a3_bits);
    st.v13[a4 + R628JH_452750_ACC15] += a6;
    st.v14 += a6;
    let v12 = st.v11[R628JH_452750_IDX_FLAG12] == 0 && probe2 != R628JH_525800_NONE;
    R628Jh452750Out {
        state: st,
        v12,
        ret: final_ok,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R628Jh4c3440Out {
    bytes: [u8; 108],
    returned: [u32; 3],
}

fn r628jh_4c3440_model(
    a2: u32,
    a3: u32,
    setup_dword3: u32,
    setup_tail: [u8; 4],
    lookup: [u32; 3],
) -> Option<R628Jh4c3440Out> {
    let cfg = match a3 {
        0 => &R628JH_4C3440_CFGS[0],
        1 => &R628JH_4C3440_CFGS[1],
        _ => return None,
    };
    let mut b = [0u8; 108];
    b[..11].copy_from_slice(&cfg.copy11);
    r628jh_put32(&mut b, 20, cfg.d16);
    r628jh_put32(&mut b, 100, 0);
    r628jh_put32(&mut b, 32, cfg.d24);
    r628jh_put32(&mut b, 36, cfg.d28);
    r628jh_put32(&mut b, 40, u32::from_le_bytes(setup_tail));
    r628jh_put32(&mut b, 24, setup_dword3);
    r628jh_put32(&mut b, 28, 1);
    r628jh_put32(&mut b, 44, cfg.d36);
    r628jh_put32(&mut b, 48, cfg.d40);
    r628jh_put32(&mut b, 52, cfg.d44);
    r628jh_put32(&mut b, 56, cfg.d48);
    r628jh_put32(&mut b, 104, a2);
    for (i, w) in R628JH_4C3440_FILL.iter().enumerate() {
        r628jh_put32(&mut b, 60 + 4 * i, *w);
    }
    for (i, w) in lookup.iter().enumerate() {
        r628jh_put32(&mut b, 88 + 4 * i, *w);
    }
    Some(R628Jh4c3440Out {
        bytes: b,
        returned: lookup,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R628Jh401810Player {
    d1084_bits: u32,
    b504: u8,
    d1364: u32,
    b1449: u8,
    d369: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R628Jh401810Out {
    g414: u32,
    g418: u32,
    g41c: i32,
    g420: u32,
    g424: u32,
}

fn r628jh_401810_model(
    player: Option<R628Jh401810Player>,
    self369: i32,
    call_ret: i32,
    g7c4cf0: u32,
    old: R628Jh401810Out,
) -> R628Jh401810Out {
    let p = match player {
        Some(p) => p,
        None => return old,
    };
    let g414 = u32::from(f32::from_bits(p.d1084_bits) > 0.0);
    let g418 = if p.b504 & R628JH_401810_MASK_B504 != 0 {
        u32::from(p.d1364 == 0)
    } else {
        u32::from(p.b1449 & R628JH_401810_MASK_B1449 == 0)
    };
    let g41c = if g7c4cf0 != 0 {
        call_ret.wrapping_neg()
    } else {
        call_ret
    };
    let g424 = g418 ^ u32::from(g41c >= 0);
    let g420 = if p.d369 < self369 {
        0
    } else if p.d369 == self369 {
        1
    } else {
        2
    };
    R628Jh401810Out {
        g414,
        g418,
        g41c,
        g420,
        g424,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R628JhPtr {
    A1(u32),
    A2(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628Jh509Call {
    ebx: R628JhPtr,
    edx: R628JhPtr,
    eax: R628JhPtr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R628Jh509Branch {
    High17,
    Mid14,
    Low,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R628Jh509Out {
    branch: R628Jh509Branch,
    copied: [u32; 9],
    calls: [R628Jh509Call; 2],
    posts: [R628JhPtr; 2],
    hdr: [u32; 3],
}

fn r628jh_509ab0_branch(i17: u32, i14: u32) -> R628Jh509Branch {
    if (i17 as i32) >= R628JH_509AB0_HALF_BITS as i32 {
        R628Jh509Branch::High17
    } else if (i14 as i32) > R628JH_509AB0_HALF_BITS as i32 {
        R628Jh509Branch::Mid14
    } else {
        R628Jh509Branch::Low
    }
}

fn r628jh_509ab0_model(a1: &[u32; 22]) -> R628Jh509Out {
    let branch = r628jh_509ab0_branch(a1[17], a1[14]);
    let copied: [u32; 9] = a1[13..22].try_into().unwrap();
    let (calls, posts) = match branch {
        R628Jh509Branch::High17 => (
            [
                R628Jh509Call {
                    ebx: R628JhPtr::A2(0x18),
                    edx: R628JhPtr::A2(0x0C),
                    eax: R628JhPtr::A1(0x34),
                },
                R628Jh509Call {
                    ebx: R628JhPtr::A2(0x18),
                    edx: R628JhPtr::A2(0x18),
                    eax: R628JhPtr::A2(0x0C),
                },
            ],
            [R628JhPtr::A2(0x18), R628JhPtr::A2(0x00)],
        ),
        R628Jh509Branch::Mid14 => (
            [
                R628Jh509Call {
                    ebx: R628JhPtr::A2(0x00),
                    edx: R628JhPtr::A1(0x4C),
                    eax: R628JhPtr::A2(0x0C),
                },
                R628Jh509Call {
                    ebx: R628JhPtr::A2(0x18),
                    edx: R628JhPtr::A2(0x0C),
                    eax: R628JhPtr::A2(0x00),
                },
            ],
            [R628JhPtr::A2(0x00), R628JhPtr::A2(0x18)],
        ),
        R628Jh509Branch::Low => (
            [
                R628Jh509Call {
                    ebx: R628JhPtr::A2(0x00),
                    edx: R628JhPtr::A2(0x0C),
                    eax: R628JhPtr::A1(0x4C),
                },
                R628Jh509Call {
                    ebx: R628JhPtr::A2(0x18),
                    edx: R628JhPtr::A2(0x0C),
                    eax: R628JhPtr::A2(0x00),
                },
            ],
            [R628JhPtr::A2(0x00), R628JhPtr::A2(0x18)],
        ),
    };
    R628Jh509Out {
        branch,
        copied,
        calls,
        posts,
        hdr: [0, R628JH_509AB0_HDR_ONE_BITS, 0],
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R628Jh525State {
    occupied: [u32; R628JH_525800_MODEL_SLOTS],
    assigned: [u32; R628JH_525800_MODEL_SLOTS],
    result: [u32; R628JH_525800_MODEL_SLOTS],
    last: u32,
    sound_flags: [u32; 2],
    sound_latch: [u32; 2],
}

impl Default for R628Jh525State {
    fn default() -> Self {
        Self {
            occupied: [0; R628JH_525800_MODEL_SLOTS],
            assigned: [0; R628JH_525800_MODEL_SLOTS],
            result: [0; R628JH_525800_MODEL_SLOTS],
            last: R628JH_525800_NONE,
            sound_flags: [0; 2],
            sound_latch: [0; 2],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R628Jh525Out {
    ret: u32,
    rolled: bool,
    rand: u32,
    score: i32,
    v14: i32,
    sounds: Vec<(u32, u32)>,
}

fn r628jh_525800_model(
    st: &mut R628Jh525State,
    a1: u32,
    a2: i32,
    a3: i32,
    slot: usize,
    rolls: &[u32],
    result: impl Fn(u32, i32, i32) -> u32,
) -> Option<R628Jh525Out> {
    if st.occupied[slot] != 0 {
        return Some(R628Jh525Out {
            ret: slot as u32,
            rolled: false,
            rand: 0,
            score: 0,
            v14: 0,
            sounds: Vec::new(),
        });
    }
    let mut rand = None;
    for &r in rolls {
        let v = r % R628JH_525800_ROLLS;
        if v != st.last {
            rand = Some(v);
            break;
        }
    }
    let rand = rand?;
    let score = R628JH_525800_SCALE * (R628JH_525800_TABLE - a2) / R628JH_525800_TABLE;
    let mut v14 = (a3.wrapping_shl(R628JH_525800_SHIFT as u32)) >> R628JH_525800_SHIFT_RIGHT;
    if v14 > R628JH_525800_CLAMP {
        v14 = R628JH_525800_CLAMP;
    }
    st.occupied[slot] = 1;
    st.assigned[slot] = a1;
    let mut sounds = Vec::new();
    if slot == 0 {
        for i in 0..2 {
            if st.sound_flags[i] != 0 {
                sounds.push((st.sound_latch[i], 0));
            }
        }
    }
    st.result[slot] = result(rand, score, v14);
    st.last = rand;
    Some(R628Jh525Out {
        ret: rand,
        rolled: true,
        rand,
        score,
        v14,
        sounds,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628Jh481Out {
    ret: i32,
    state: i32,
    scans: u32,
    moved: bool,
}

fn r628jh_481c50_model(
    key: u16,
    state: i32,
    count: i32,
    valid: impl Fn(i32) -> bool,
) -> R628Jh481Out {
    let mut out = R628Jh481Out {
        ret: 0,
        state,
        scans: 0,
        moved: false,
    };
    match key {
        R628JH_481C50_KEY_13 => {
            if state == -1 || valid(state) {
                out.ret = 1;
            }
        }
        R628JH_481C50_KEY_27 => out.ret = 3,
        R628JH_481C50_KEY_4800 | R628JH_481C50_KEY_4B00 => {
            let mut s = state;
            for _ in 0..count.max(0) {
                let mut v2 = s - 1;
                if v2 < 0 {
                    v2 = count - 1;
                }
                s = v2;
                out.scans += 1;
                if valid(s) {
                    out.moved = true;
                    break;
                }
            }
            out.state = s;
        }
        R628JH_481C50_KEY_4D00 | R628JH_481C50_KEY_5000 => {
            let mut s = state;
            for _ in 0..count.max(0) {
                let mut v5 = s + 1;
                if v5 > count - 1 {
                    v5 = 0;
                }
                s = v5;
                out.scans += 1;
                if valid(s) {
                    out.moved = true;
                    break;
                }
            }
            out.state = s;
        }
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r628jh_code_pins_and_specs() {
        assert_eq!(
            R628JH_DUMPS,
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
        assert_eq!(R628JH_FUNCS.len(), 12);
        assert_eq!(R628JH_TOTAL_BYTES, 3517);
        let total: u32 = R628JH_FUNCS.iter().map(|f| u32::from(f.size)).sum();
        assert_eq!(total, R628JH_TOTAL_BYTES);
        assert_eq!(
            R628JH_FUNCS
                .iter()
                .map(|f| u32::from(f.size))
                .collect::<Vec<_>>(),
            vec![288, 290, 290, 291, 291, 293, 294, 295, 296, 296, 296, 297]
        );
        let mut names: Vec<&str> = R628JH_FUNCS.iter().map(|f| f.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 12);
        let mut shas: Vec<&str> = R628JH_FUNCS.iter().map(|f| f.sha256).collect();
        shas.sort_unstable();
        shas.dedup();
        assert_eq!(shas.len(), 12);
        let mut fnvs: Vec<u64> = R628JH_FUNCS.iter().map(|f| f.fnv64).collect();
        fnvs.sort_unstable();
        fnvs.dedup();
        assert_eq!(fnvs.len(), 12);
        let mut tests: Vec<&str> = R628JH_FUNCS.iter().map(|f| f.test).collect();
        tests.sort_unstable();
        tests.dedup();
        assert_eq!(tests.len(), 12);
        for f in R628JH_FUNCS.iter() {
            assert_eq!(f.sha256.len(), 64);
            assert!(f
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert_ne!(f.fnv64, 0);
            assert_eq!(f.name, format!("sub_{:06X}", f.ea & 0x00FF_FFFF));
            assert!(f.test.starts_with("r628jh_"));
            assert!(!f.semantic.is_empty());
        }
        assert_eq!(
            R628JH_FUNCS[0].sha256,
            "e945b2e9f65646c7dc56b483df55cda6347ebe5dff9568328914d6a2b17ffd15"
        );
        assert_eq!(R628JH_FUNCS[0].fnv64, 0x26C9_3775_5C92_3AE4);
        assert_eq!(
            R628JH_FUNCS[11].sha256,
            "9c8eb3dc27c0e3198ea4168426d06a320130e3b1e74b61ab748c6a0d69d74d72"
        );
        assert_eq!(R628JH_FUNCS[11].fnv64, 0x49A8_59DD_B380_BA75);
        // sub_51EC70 is the one non-uniform pin; the pause entry hook is explicit.
        assert_eq!(
            R628JH_FUNCS[2].sha256,
            "9e90ab013d6c722d4a02ad6090221cd5b485b3012c59be8010f7bef57e3f46e5"
        );
        assert_eq!(R628JH_FUNCS[2].fnv64, 0xBC6B_97E9_E469_01DA);
        assert_eq!(
            R628JH_51EC70_PAUSE_SHA256,
            "82c95612db65adf60d5de0caad6306c932a6a5bb0cb5fcdb237bfd7748e28364"
        );
        assert_eq!(R628JH_51EC70_PAUSE_FNV64, 0x9580_2C7F_4637_CC5C);
        assert_eq!(
            R628JH_51EC70_TAIL_SHA256,
            "65b79a35ae0bcb1a818b190a2665c2f02afc5deff65436674cd02f12c5a0c9a2"
        );
        assert_eq!(R628JH_51EC70_TAIL_OFFSET + R628JH_51EC70_TAIL_LEN, 290);
        assert_eq!(R628JH_51EC70_TAIL_OFFSET, 5);
    }

    #[test]
    fn r628jh_dump_global_table() {
        assert_eq!(R628JH_U32_OBS.len(), 56);
        for obs in R628JH_U32_OBS.iter() {
            assert_eq!(obs.vals.len(), 7, "{}", obs.label);
        }
        assert_eq!(*r628jh_obs("51DA60.82651C"), [0; 7]);
        assert_eq!(*r628jh_obs("51DA60.82650C"), [1; 7]);
        assert_eq!(*r628jh_obs("51DA60.7C4D40"), [0; 7]);
        assert_eq!(R628JH_51DA60_BYTE_855449, [0; 7]);
        assert_eq!(R628JH_51DA60_MSG_LEN, 33);
        assert_eq!(R628JH_51DA60_FALLBACK_LEN, 6);
        assert_eq!(R628JH_51DA60_TAG, 9);
        assert_eq!(R628JH_51DA60_COPY_DWORDS, 4);
        assert_eq!(R628JH_51DA60_BUF_855448 + 2, R628JH_51DA60_BUF_85544A);

        assert_eq!(*r628jh_obs("409170.5BF2B4"), [100000; 7]);
        assert_eq!(
            *r628jh_obs("409170.853B5C"),
            [559, 466, 468, 669, 674, 0, 470]
        );
        assert_eq!(*r628jh_obs("409170.661A64"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(*r628jh_obs("409170.661A7C"), [0; 7]);
        assert_eq!(*r628jh_obs("409170.661C48"), [0; 7]);
        assert_eq!(R628JH_409170_ADD, 960);
        assert_eq!(R628JH_409170_ROLLS, 6);
        assert_eq!(R628JH_409170_JUMP[..4], [0x0040_91B5; 4]);
        assert_eq!(R628JH_409170_JUMP[4..], [0x0040_920A; 2]);
        assert_eq!(R628JH_409170_ENTRY_PTRS[0], 0x0066_1D98);
        assert_eq!(R628JH_409170_ENTRY_PTRS[7], 0x0066_6964);
        assert_eq!(
            R628JH_409170_ENTRY_PTRS[1] - R628JH_409170_ENTRY_PTRS[0],
            0xAD4
        );
        assert_eq!(R628JH_409170_ENTRY_P[1] - R628JH_409170_ENTRY_P[0], 0x68);
        assert_eq!(R628JH_409170_ENTRY_P0, [0; 8]);
        assert_eq!(R628JH_409170_ENTRY_P15, [0; 8]);

        assert_eq!(*r628jh_obs("51EC70.853B24"), [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(*r628jh_obs("51EC70.7C4BE4"), [0; 7]);
        assert_eq!(*r628jh_obs("51EC70.853B74"), [0; 7]);
        assert_eq!(
            *r628jh_obs("51EC70.853B84"),
            [365, 365, 365, 365, 365, 0, 339]
        );
        assert_eq!(
            *r628jh_obs("51EC70.853B88"),
            [460, 460, 460, 460, 460, 0, 464]
        );
        assert_eq!(*r628jh_obs("51EC70.853B6C"), [0; 7]);
        assert_eq!(*r628jh_obs("51EC70.7C4BF4"), [0; 7]);
        assert_eq!(*r628jh_obs("51EC70.853B8C"), [0; 7]);
        assert_eq!(*r628jh_obs("51EC70.855470"), [0; 7]);
        assert_eq!(*r628jh_obs("51EC70.8554A4"), [0; 7]);
        assert_eq!(*r628jh_obs("51EC70.853A90"), [0; 7]);
        assert_eq!(R628JH_51EC70_SCALE, 640);
        assert_eq!(R628JH_51EC70_PHASE, 2);
        assert_eq!(R628JH_51EC70_FILTER, 57);
        assert_eq!(R628JH_51EC70_WINDOW_LO, 598);
        assert_eq!(R628JH_51EC70_WINDOW_HI, 618);
        assert_eq!(R628JH_51EC70_HEIGHT_LO, 14);
        assert_eq!(R628JH_51EC70_HEIGHT_HI, 34);

        assert_eq!(*r628jh_obs("467EE0.8287C0"), [8; 7]);
        assert_eq!(R628JH_467EE0_FALSE_COLOR, (-13305387i32) as u32);
        assert_eq!(R628JH_467EE0_FALSE_COLOR, 0xFF34_F9D5);
        assert_eq!(R628JH_467EE0_OFF_DWORD38, 38);
        assert_eq!(R628JH_467EE0_OFF_W110, 110);
        assert_eq!(R628JH_467EE0_OFF_W108, 108);
        assert_eq!(R628JH_467EE0_OFF_W112, 112);

        assert_eq!(R628JH_484930_TARGETS.len(), 17);
        assert_eq!(R628JH_484930_UNCONDITIONAL, 16);
        for (i, &(_, v)) in R628JH_484930_TARGETS.iter().enumerate() {
            assert_eq!(v, i as u32 + 1);
        }
        assert_eq!(R628JH_484930_TARGETS[16].0, 0x0072_6C78);

        assert_eq!(*r628jh_obs("4C1030.7C4CD4"), [0; 7]);
        assert_eq!(*r628jh_obs("4C1030.741CC4"), [0xFFFF_FFFF; 7]);
        assert_eq!(*r628jh_obs("4C1030.741CCC"), [0; 7]);
        assert_eq!(*r628jh_obs("4C1030.741CD0"), [0; 7]);
        assert_eq!(*r628jh_obs("4C1030.741CD4"), [0xFFFF_FFFF; 7]);
        assert_eq!(f32::from_bits(R628JH_4C1030_598C44_BITS), 5000.0);
        assert_eq!(f64::from_bits(R628JH_4C1030_598C48_BITS), 1_000_000.0);
        assert_eq!(f64::from_bits(R628JH_4C1030_598C50_BITS), 0.5);
        assert_eq!(*r628jh_obs("4C1030.598C44"), [0x459C_4000; 7]);
        assert_eq!(*r628jh_obs("4C1030.598C48LO"), [0; 7]);
        assert_eq!(*r628jh_obs("4C1030.598C48HI"), [0x412E_8480; 7]);
        assert_eq!(*r628jh_obs("4C1030.598C50LO"), [0; 7]);
        assert_eq!(*r628jh_obs("4C1030.598C50HI"), [0x3FE0_0000; 7]);
        assert_eq!(R628JH_4C1030_CAP_BASE, 0x1388);
        assert_eq!(R628JH_4C1030_CAP_WEIGHT, 0x2710);
        assert_eq!(R628JH_4C1030_TABLE_WORD, 0);

        assert_eq!(*r628jh_obs("4C3440.7C4CDC.d0"), [0; 7]);
        assert_eq!(*r628jh_obs("4C3440.7C4CDC.d3"), [0; 7]);
        assert_eq!(*r628jh_obs("4C3440.7C4CDC.d4"), [2; 7]);
        assert_eq!(R628JH_4C3440_SETUP_DWORDS[4], 2);
        assert_eq!(R628JH_4C3440_SETUP_DWORDS[3], R628JH_4C3440_SETUP_DWORD3);
        assert_eq!(R628JH_4C3440_SETUP_TAIL, [0; 4]);
        assert_eq!(R628JH_4C3440_COPY_LEN, 11);
        assert_eq!(R628JH_4C3440_CFGS[0].base, 0x007C_4B30);
        assert_eq!(R628JH_4C3440_CFGS[1].base, 0x007C_4B84);
        assert_eq!(
            R628JH_4C3440_CFGS[1].base - R628JH_4C3440_CFGS[0].base,
            0x54
        );
        assert_eq!(
            R628JH_4C3440_CFGS[0].copy11,
            [0x52, 0x69, 0x76, 0x65, 0x72, 0x00, 0x31, 0, 0, 0, 0]
        );
        assert_eq!(R628JH_4C3440_CFGS[0].d16, 0x10);
        assert_eq!(R628JH_4C3440_CFGS[1].d16, 0);
        assert_eq!(R628JH_4C3440_CFGS[0].d24, 1);
        assert_eq!(R628JH_4C3440_CFGS[0].d48, 0);
        assert_eq!(R628JH_4C3440_CFGS[1].d48, 1);
        assert_eq!(R628JH_4C3440_FILL[0], 0x3F80_0000);
        assert_eq!(R628JH_4C3440_FILL[1], 0);

        for k in [
            "401810.7C4CF0",
            "401810.5CB414",
            "401810.5CB418",
            "401810.5CB41C",
            "401810.5CB420",
            "401810.5CB424",
        ] {
            assert_eq!(*r628jh_obs(k), [0; 7], "{k}");
        }
        assert_eq!(R628JH_401810_OFF_PLAYER, 364 * 4);
        assert_eq!(R628JH_401810_OFF_369, 369 * 4);

        assert_eq!(R628JH_509AB0_COPY_DWORDS, 9);
        assert_eq!(R628JH_509AB0_HDR_ONE_BITS, 0x3F80_0000);
        assert_eq!(R628JH_509AB0_HALF_BITS, 0x3F00_0000);
        assert_eq!(R628JH_509AB0_OFF_A1_13, 13 * 4);
        assert_eq!(R628JH_509AB0_OFF_A1_19, 19 * 4);
        assert_eq!(R628JH_509AB0_COPY_DWORDS * 4, 36);

        assert_eq!(*r628jh_obs("525800.5BF2AC"), [0xFFFF_FFFF; 7]);
        assert_eq!(*r628jh_obs("525800.5CF0F8"), [0xFFFF_FFFF; 7]);
        for k in [
            "525800.87F318",
            "525800.87F314",
            "525800.87EE4C",
            "525800.87EE5C",
            "525800.87EE60",
            "525800.87EE44",
            "525800.87EE48",
        ] {
            assert_eq!(*r628jh_obs(k), [0; 7], "{k}");
        }
        assert_eq!(R628JH_525800_TABLE, 5625);
        assert_eq!(R628JH_525800_SCALE, 127);
        assert_eq!(R628JH_525800_SLOT_STRIDE_DWORDS * 4, 8);
        assert_eq!(R628JH_525800_NONE, 0xFFFF_FFFF);

        assert_eq!(*r628jh_obs("481C50.5B7614"), [0; 7]);
        assert_eq!(*r628jh_obs("481C50.726CF0"), [5; 7]);
        assert_eq!(R628JH_481C50_KEY_13, 13);
        assert_eq!(R628JH_481C50_KEY_27, 27);
        assert_eq!(R628JH_481C50_KEY_4800, 18432);
        assert_eq!(R628JH_481C50_KEY_4B00, 19200);
        assert_eq!(R628JH_481C50_KEY_4D00, 19712);
        assert_eq!(R628JH_481C50_KEY_5000, 20480);
    }

    #[test]
    fn r628jh_51da60_dispatch() {
        let g82651c = r628jh_obs("51DA60.82651C")[5]; // dialog = 0
        let g82650c = r628jh_obs("51DA60.82650C")[0] as u16;
        let g7c4d40 = r628jh_obs("51DA60.7C4D40")[0];
        assert_eq!((g82651c, g82650c, g7c4d40), (0, 1, 0));
        // dump state: 82651C=0, 7C4D40=0 -> 5217A0() then 5211F0 probe decides
        assert_eq!(
            r628jh_51da60_model(0, 1, 0, true, true),
            (R628Jh51Path::Queue6, 0, 0)
        );
        assert_eq!(
            r628jh_51da60_model(0, 1, 0, true, false),
            (R628Jh51Path::None, 0, 0)
        );
        // CS path (synthetic 82651C=1): probe fail or 7C4D40!=0 -> leave/return
        assert_eq!(
            r628jh_51da60_model(1, 1, 0, false, true),
            (R628Jh51Path::None, 1, 1)
        );
        assert_eq!(
            r628jh_51da60_model(1, 1, 1, true, true),
            (R628Jh51Path::None, 1, 1)
        );
        assert_eq!(
            r628jh_51da60_model(1, 1, 0, true, true),
            (R628Jh51Path::Queue33, 1, 1)
        );
        // 82650C == 0 skips the CS path, falls through to the ordinary path
        assert_eq!(
            r628jh_51da60_model(1, 0, 1, true, false),
            (R628Jh51Path::Direct, 0, 0)
        );
        assert_eq!(
            r628jh_51da60_model(5, 1, 0, true, false),
            (R628Jh51Path::Queue6, 0, 0)
        );
        assert_eq!(
            r628jh_51da60_model(0, 1, 0, true, false),
            (R628Jh51Path::None, 0, 0)
        );
        // 855450 is non-null in 6/7 captures, null only in dialog
        let p = r628jh_obs("51DA60.855450");
        assert_eq!(p.iter().filter(|&&v| v != 0).count(), 6);
        assert_eq!(p[5], 0);
    }

    #[test]
    fn r628jh_409170_candidate_scan() {
        // dump: 5BF2B4=100000, 853B5C <= 674 -> n=100960 >= 853B5C, body not run
        for i in 0..7 {
            assert!(!r628jh_409170_gate(100000, r628jh_obs("409170.853B5C")[i]));
        }
        assert_eq!(
            r628jh_409170_model(100000, 559, 0, &[], &[], 0),
            R628Jh409Out::Gated
        );
        assert!(r628jh_409170_gate(0, 961));
        assert!(!r628jh_409170_gate(0, 960));
        // dump candidate table: all 8 p[0]==0, p[15]==0 -> scan falls to free list
        let dump_cands: Vec<(u32, i32, bool)> = (0..8)
            .map(|i| {
                (
                    R628JH_409170_ENTRY_P0[i],
                    R628JH_409170_ENTRY_P15[i] as i32,
                    true,
                )
            })
            .collect();
        assert_eq!(
            r628jh_409170_model(0, 961, 0, &dump_cands, &[], 0),
            R628Jh409Out::Nothing
        );
        // roll 0..=3 -> candidates; first p[0]==1 && p[15]>=1 wins
        let cands = [(0, 5, false), (1, 1, true), (1, 4, true)];
        assert_eq!(
            r628jh_409170_model(0, 961, 3, &cands, &[], 0),
            R628Jh409Out::Candidate(1)
        );
        // a failed probe still breaks the scan and goes to the free list
        let cands2 = [(1, 1, false), (1, 2, true)];
        let free = [(4u8, 0u32), (0, 0), (4, 5), (0, 0)];
        assert_eq!(
            r628jh_409170_model(0, 961, 0, &cands2, &free, 3),
            R628Jh409Out::Free(3)
        );
        assert_eq!(
            r628jh_409170_model(0, 961, 0, &cands2, &free, 2),
            R628Jh409Out::Free(1)
        );
        // 4/5 skip the candidate scan entirely
        assert_eq!(
            r628jh_409170_model(0, 961, 4, &cands, &free, 0),
            R628Jh409Out::Free(1)
        );
        assert_eq!(
            r628jh_409170_model(0, 961, 5, &cands, &[(4, 0), (0, 5)], 0),
            R628Jh409Out::Nothing
        );
        assert_eq!(
            r628jh_409170_model(0, 961, 6, &cands, &free, 0),
            R628Jh409Out::Nothing
        );
    }

    #[test]
    fn r628jh_51ec70_phase_gate() {
        // dump: guard false in all captures (7C4BE4=0 x7, 853B74=0 x7)
        let dump_state = R628Jh51ecState {
            g853b24: 0,
            g7c4be4: r628jh_obs("51EC70.7C4BE4")[0],
            g853b74: r628jh_obs("51EC70.853B74")[0],
            g853a90: 0,
            g853b84: 365,
            g853b88: 460,
            g853b6c: 0,
            g7c4bf4: 0,
            g853b8c: 0,
            g855470: 0,
            g8554a4: 0,
        };
        let out = r628jh_51ec70_model(dump_state, 1, true);
        assert_eq!(out.state, dump_state);
        assert_eq!(out.mode_call, None);
        assert_eq!(out.v5, 0);
        // pause has 853B24=1: still no-op
        let mut pause = dump_state;
        pause.g853b24 = 1;
        assert_eq!(r628jh_51ec70_model(pause, 1, true).state, pause);
        // 7C4BE4 must be exactly 2 and 853B74 nonzero
        let mut active = dump_state;
        active.g7c4be4 = 2;
        active.g853b74 = 1;
        active.g853b24 = 0;
        assert_eq!(r628jh_51ec70_model(active, 1, true).v5, 640 * 365);

        #[derive(Clone, Copy)]
        struct Case {
            b84: u32,
            b88: u32,
            b8c: u32,
            g470: u32,
            b6c: i32,
            bf4: u32,
            v3: u32,
            probe: bool,
            want_b6c: i32,
            want_470: u32,
            want_mode: Option<u32>,
        }
        let cases = [
            // dump-value ratios (#84=365, #88=460) cannot hit the 14..34 window
            Case {
                b84: 365,
                b88: 460,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: 0,
                want_470: 1,
                want_mode: Some(3),
            },
            // inside: 598 < 610 < 618 and 14 < 20 < 34 -> negate 0 to -1
            Case {
                b84: 610,
                b88: 20,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: -1,
                want_470: 1,
                want_mode: Some(3),
            },
            // 7C4BF4==4 picks mode 4; probe false suppresses 51C230
            Case {
                b84: 610,
                b88: 20,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 4,
                v3: 640,
                probe: true,
                want_b6c: -1,
                want_470: 1,
                want_mode: Some(4),
            },
            Case {
                b84: 610,
                b88: 20,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 4,
                v3: 640,
                probe: false,
                want_b6c: -1,
                want_470: 1,
                want_mode: None,
            },
            // boundaries fail: 598, 618, 14, 34 (strict inequalities)
            Case {
                b84: 598,
                b88: 20,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: 0,
                want_470: 1,
                want_mode: Some(3),
            },
            Case {
                b84: 618,
                b88: 20,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: 0,
                want_470: 1,
                want_mode: Some(3),
            },
            Case {
                b84: 610,
                b88: 14,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: 0,
                want_470: 1,
                want_mode: Some(3),
            },
            Case {
                b84: 610,
                b88: 34,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: 0,
                want_470: 1,
                want_mode: Some(3),
            },
            // just inside the vertical window
            Case {
                b84: 610,
                b88: 15,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: -1,
                want_470: 1,
                want_mode: Some(3),
            },
            Case {
                b84: 610,
                b88: 33,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: -1,
                want_470: 1,
                want_mode: Some(3),
            },
            // 853B8C==0 -> no latch write, no flip; 855470!=0 blocks the flip
            Case {
                b84: 610,
                b88: 20,
                b8c: 0,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: 0,
                want_470: 0,
                want_mode: Some(3),
            },
            Case {
                b84: 610,
                b88: 20,
                b8c: 1,
                g470: 1,
                b6c: 0,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: 0,
                want_470: 1,
                want_mode: Some(3),
            },
            // nonzero 853B6C is negated, and suppresses the mode call
            Case {
                b84: 610,
                b88: 20,
                b8c: 1,
                g470: 0,
                b6c: -5,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: 5,
                want_470: 1,
                want_mode: None,
            },
            Case {
                b84: 610,
                b88: 20,
                b8c: 1,
                g470: 0,
                b6c: 7,
                bf4: 0,
                v3: 640,
                probe: true,
                want_b6c: -7,
                want_470: 1,
                want_mode: None,
            },
            // scaling uses v3: 640*305/320 = 610, 640*10/320 = 20
            Case {
                b84: 305,
                b88: 10,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 320,
                probe: true,
                want_b6c: -1,
                want_470: 1,
                want_mode: Some(3),
            },
            Case {
                b84: 305,
                b88: 10,
                b8c: 1,
                g470: 0,
                b6c: 0,
                bf4: 0,
                v3: 300,
                probe: true,
                want_b6c: 0,
                want_470: 1,
                want_mode: Some(3),
            },
        ];
        for (i, c) in cases.iter().enumerate() {
            let mut st = active;
            st.g853b84 = c.b84;
            st.g853b88 = c.b88;
            st.g853b8c = c.b8c;
            st.g855470 = c.g470;
            st.g853b6c = c.b6c;
            st.g7c4bf4 = c.bf4;
            let o = r628jh_51ec70_model(st, c.v3, c.probe);
            assert_eq!(o.state.g853b6c, c.want_b6c, "case {i}");
            assert_eq!(o.state.g855470, c.want_470, "case {i}");
            assert_eq!(o.mode_call, c.want_mode, "case {i}");
        }
    }

    #[test]
    fn r628jh_467ee0_hud_calls() {
        assert_eq!(*r628jh_obs("467EE0.8287C0"), [8; 7]);
        assert_eq!(R628JH_467EE0_FALSE_COLOR, (-13305387i32) as u32);
        struct Case {
            dword38: i32,
            w110: u16,
            w108: u16,
            w112: u16,
            a2: bool,
            probe4aa050: bool,
            probe4ab620: u32,
            g8287c0: u32,
            want_calls: &'static [(u32, i32)],
            want_arg: u32,
        }
        let cases = [
            // a2!=0 reads word+110 only; a2==0 reads word+108 only
            Case {
                dword38: 0x0007_1234,
                w110: 1,
                w108: 0,
                w112: 0,
                a2: true,
                probe4aa050: false,
                probe4ab620: 0,
                g8287c0: 8,
                want_calls: &[(0xFFFF_FFFF, 7)],
                want_arg: 0xFFFF_FFFF,
            },
            Case {
                dword38: 0x0007_1234,
                w110: 1,
                w108: 0,
                w112: 0,
                a2: false,
                probe4aa050: false,
                probe4ab620: 0,
                g8287c0: 8,
                want_calls: &[],
                want_arg: 0xFF34_F9D5,
            },
            Case {
                dword38: 0x0007_1234,
                w110: 0,
                w108: 1,
                w112: 0,
                a2: false,
                probe4aa050: false,
                probe4ab620: 0,
                g8287c0: 8,
                want_calls: &[(0xFFFF_FFFF, 7)],
                want_arg: 0xFF34_F9D5,
            },
            Case {
                dword38: 0x0007_1234,
                w110: 0,
                w108: 1,
                w112: 0,
                a2: true,
                probe4aa050: false,
                probe4ab620: 0,
                g8287c0: 8,
                want_calls: &[],
                want_arg: 0xFFFF_FFFF,
            },
            // negative high word: arithmetic shift keeps the sign
            Case {
                dword38: 0xFFF5_1234u32 as i32,
                w110: 1,
                w108: 1,
                w112: 0,
                a2: true,
                probe4aa050: false,
                probe4ab620: 0,
                g8287c0: 8,
                want_calls: &[(0xFFFF_FFFF, -11)],
                want_arg: 0xFFFF_FFFF,
            },
            // second HUD call: word112!=0 && a2!=0 && probe && (8287C0&1)==0
            Case {
                dword38: 0x0007_1234,
                w110: 0,
                w108: 0,
                w112: 1,
                a2: true,
                probe4aa050: true,
                probe4ab620: 42,
                g8287c0: 8,
                want_calls: &[(42, 3)],
                want_arg: 0xFFFF_FFFF,
            },
            Case {
                dword38: 0x0007_1234,
                w110: 0,
                w108: 0,
                w112: 1,
                a2: true,
                probe4aa050: false,
                probe4ab620: 42,
                g8287c0: 8,
                want_calls: &[],
                want_arg: 0xFFFF_FFFF,
            },
            Case {
                dword38: 0x0007_1234,
                w110: 0,
                w108: 0,
                w112: 1,
                a2: true,
                probe4aa050: true,
                probe4ab620: 42,
                g8287c0: 9,
                want_calls: &[],
                want_arg: 0xFFFF_FFFF,
            },
            Case {
                dword38: 0x0007_1234,
                w110: 0,
                w108: 0,
                w112: 1,
                a2: false,
                probe4aa050: true,
                probe4ab620: 42,
                g8287c0: 8,
                want_calls: &[],
                want_arg: 0xFF34_F9D5,
            },
            Case {
                dword38: 0x0007_1234,
                w110: 0,
                w108: 0,
                w112: 0,
                a2: true,
                probe4aa050: true,
                probe4ab620: 42,
                g8287c0: 8,
                want_calls: &[],
                want_arg: 0xFFFF_FFFF,
            },
            // both calls can fire in one invocation
            Case {
                dword38: 0x0008_0000,
                w110: 1,
                w108: 0,
                w112: 1,
                a2: true,
                probe4aa050: true,
                probe4ab620: 0x1234,
                g8287c0: 8,
                want_calls: &[(0xFFFF_FFFF, 8), (0x1234, 4)],
                want_arg: 0xFFFF_FFFF,
            },
        ];
        for (i, c) in cases.iter().enumerate() {
            let o = r628jh_467ee0_model(
                c.dword38,
                c.w110,
                c.w108,
                c.w112,
                c.a2,
                c.probe4aa050,
                c.probe4ab620,
                c.g8287c0,
            );
            assert_eq!(o.calls, c.want_calls.to_vec(), "case {i}");
            assert_eq!(o.ret_arg, c.want_arg, "case {i}");
        }
    }

    #[test]
    fn r628jh_484930_read_sequence() {
        let g = r628jh_obs("467EE0.8287C0"); // same global object; 8 in all 7 dumps
        assert_eq!(*g, [8; 7]);
        let mut v = 0i32;
        let seq = r628jh_484930_model(8, || {
            v += 1;
            v
        });
        assert_eq!(seq.len(), 17);
        let want: Vec<(u32, i32)> = R628JH_484930_TARGETS
            .iter()
            .map(|&(ea, val)| (ea, val as i32))
            .collect();
        assert_eq!(seq, want);
        assert_eq!(seq[0], (0x0072_6C60, 1));
        assert_eq!(seq[8], (0x0072_6C7C, 9));
        assert_eq!(seq[9], (0x0072_6C84, 10));
        assert_eq!(seq[10], (0x0072_6C80, 11));
        assert_eq!(seq[15], (0x0072_6C98, 16));
        assert_eq!(seq[16], (0x0072_6C78, 17));
        // (8287C0 & 1) != 0 skips only 726C78
        let mut v = 0i32;
        let seq16 = r628jh_484930_model(9, || {
            v += 1;
            v
        });
        assert_eq!(seq16.len(), 16);
        assert_eq!(seq16, want[..16].to_vec());
        assert!(!seq16.iter().any(|&(ea, _)| ea == 0x0072_6C78));
        // (i16) truncates then sign-extends
        let neg = r628jh_484930_model(8, || 0x18001);
        assert_eq!(neg[0].1, -32767);
    }

    #[test]
    fn r628jh_4c1030_purse_stats() {
        assert_eq!(*r628jh_obs("4C1030.7C4CD4"), [0; 7]);
        assert_eq!(r628jh_obs("4C1030.741CC4")[0], R628JH_4C1030_TABLE_IDX);
        assert_eq!(*r628jh_obs("4C1030.741CD0"), [0; 7]);
        // dump constants: 598C44=5000.0f, 598C48=1e6, 598C50=0.5
        assert_eq!(f32::from_bits(r628jh_obs("4C1030.598C44")[0]), 5000.0);
        assert_eq!(f64::from_bits(R628JH_4C1030_598C48_BITS), 1_000_000.0);
        assert_eq!(f64::from_bits(R628JH_4C1030_598C50_BITS), 0.5);
        struct Case {
            v: i32,
            spec: f32,
            mode: u32,
            want_v9: u32,
            want_v6: [i32; 4],
        }
        let cases = [
            // v=0: v1=0, shift=0, base=1710; 0.2*5000+1710=2710; 1e6/10+0.5=100000
            Case {
                v: 0,
                spec: 0.2,
                mode: 0,
                want_v9: 10,
                want_v6: [2710, 0, 0, 100000],
            },
            // weight cap: 2.0*5000+1710 -> 10000
            Case {
                v: 0,
                spec: 2.0,
                mode: 0,
                want_v9: 10,
                want_v6: [10000, 0, 0, 100000],
            },
            // mode 2 also takes the weighted branch
            Case {
                v: 0,
                spec: 2.0,
                mode: 2,
                want_v9: 10,
                want_v6: [10000, 0, 0, 100000],
            },
            // mode 1 skips the weight branch
            Case {
                v: 0,
                spec: 99.0,
                mode: 1,
                want_v9: 10,
                want_v6: [1710, 0, 0, 100000],
            },
            // v=6000: v1=1000, shift=5, base=2020, weighted=3020, v9=16+10
            Case {
                v: 6000,
                spec: 0.2,
                mode: 0,
                want_v9: 26,
                want_v6: [3020, 0, 0, 38462],
            },
            // v=5000: v1=0, v9=13+10=23
            Case {
                v: 5000,
                spec: 0.0,
                mode: 2,
                want_v9: 23,
                want_v6: [1710, 0, 0, 43478],
            },
            // v=10000: v1=5000, shift=27 -> base saturates 5000, v9=26+10=36
            Case {
                v: 10000,
                spec: 0.0,
                mode: 0,
                want_v9: 36,
                want_v6: [5000, 0, 0, 27778],
            },
            // shift count masks to 5 bits: 35000/180=194 -> 2; 10<<2+1700=1740
            Case {
                v: 40000,
                spec: 0.0,
                mode: 0,
                want_v9: 116,
                want_v6: [1740, 0, 0, 8621],
            },
            // negative v: v1 clamped to 0, v9 = 0+10
            Case {
                v: -1,
                spec: 0.1,
                mode: 0,
                want_v9: 10,
                want_v6: [2210, 0, 0, 100000],
            },
        ];
        for (i, c) in cases.iter().enumerate() {
            let o = r628jh_4c1030_model(c.v, c.spec, c.mode);
            assert_eq!(o.v9, c.want_v9, "case {i}");
            assert_eq!(o.v6, c.want_v6, "case {i}");
        }
    }

    #[test]
    fn r628jh_452750_agg_slots() {
        // baseline: init_ok, slot a4=1 empty threat threshold, probe1=77, probe2=5
        let base = R628Jh452750State::default();
        let o = r628jh_452750_model(
            base.clone(),
            1,
            300,
            0x3FC0_0000,
            0.25,
            true,
            true,
            77,
            5,
            true,
        );
        assert!(o.ret);
        assert!(o.v12);
        assert_eq!(o.state.v11[15], 77);
        assert_eq!(o.state.v11[13], 1);
        assert_eq!(o.state.v13[1].to_bits(), 1);
        assert_eq!(o.state.v11[3], 0); // 0 >= 300 false, not -1 -> unchanged
        assert_eq!(o.state.v11[8], 0);
        assert_eq!(o.state.v13[6].to_bits(), 300);
        assert_eq!(o.state.v13[11].to_bits(), 0x3FC0_0000);
        assert_eq!(o.state.v13[16], 0.25);
        assert_eq!(o.state.v14, 0.25);

        #[derive(Clone, Copy)]
        struct Case {
            slot_val: i32,
            a5: i32,
            probe2: u32,
            flag12: i32,
            want_slot: i32,
            want7: i32,
            want_v12: bool,
        }
        let cases = [
            Case {
                slot_val: -1,
                a5: 300,
                probe2: 5,
                flag12: 0,
                want_slot: 300,
                want7: 0x3FC0_0000,
                want_v12: true,
            },
            Case {
                slot_val: 300,
                a5: 300,
                probe2: 5,
                flag12: 0,
                want_slot: 300,
                want7: 0x3FC0_0000,
                want_v12: true,
            },
            Case {
                slot_val: 301,
                a5: 300,
                probe2: 5,
                flag12: 0,
                want_slot: 300,
                want7: 0x3FC0_0000,
                want_v12: true,
            },
            Case {
                slot_val: 299,
                a5: 300,
                probe2: 5,
                flag12: 0,
                want_slot: 299,
                want7: 0,
                want_v12: true,
            },
            Case {
                slot_val: -1,
                a5: 300,
                probe2: 0xFFFF_FFFF,
                flag12: 0,
                want_slot: 300,
                want7: 0x3FC0_0000,
                want_v12: false,
            },
            Case {
                slot_val: -1,
                a5: 300,
                probe2: 5,
                flag12: 1,
                want_slot: 300,
                want7: 0x3FC0_0000,
                want_v12: false,
            },
            Case {
                slot_val: -2,
                a5: -1,
                probe2: 5,
                flag12: 0,
                want_slot: -2,
                want7: 0,
                want_v12: true,
            },
        ];
        for (i, c) in cases.iter().enumerate() {
            let mut s = base.clone();
            s.v11[3] = c.slot_val;
            s.v11[12] = c.flag12;
            let o =
                r628jh_452750_model(s, 1, c.a5, 0x3FC0_0000, 0.5, true, true, 1, c.probe2, true);
            assert_eq!(o.state.v11[3], c.want_slot, "case {i}");
            assert_eq!(o.state.v11[8], c.want7, "case {i}");
            assert_eq!(o.v12, c.want_v12, "case {i}");
            assert_eq!(o.state.v13[16], 0.5, "case {i}");
            assert_eq!(o.state.v14, 0.5, "case {i}");
        }
        // 4512E0 (repair) failure returns false; a successful repair continues
        let fail = r628jh_452750_model(base.clone(), 0, 10, 0, 0.0, false, false, 1, 2, true);
        assert!(!fail.ret);
        assert!(!fail.v12);
        assert_eq!(fail.state, base);
        let repaired = r628jh_452750_model(base.clone(), 0, 10, 0, 0.0, false, true, 1, 2, true);
        assert!(repaired.ret);
        // final 4512E0 failure is propagated
        let final_fail = r628jh_452750_model(base.clone(), 0, 10, 0, 0.0, true, true, 1, 2, false);
        assert!(!final_fail.ret);
        // slot 4 still fits: v13[4], v13[9], v13[14], v13[19] and v11[6]/v11[11]
        let mut slot4 = base.clone();
        slot4.v11[6] = -1;
        let o4 = r628jh_452750_model(slot4, 4, 999, 0x4040_0000, 1.0, true, true, 3, 4, true);
        assert_eq!(o4.state.v11[6], 999);
        assert_eq!(o4.state.v11[11], 0x4040_0000);
        assert_eq!(o4.state.v13[4].to_bits(), 1);
        assert_eq!(o4.state.v13[9].to_bits(), 999);
        assert_eq!(o4.state.v13[14].to_bits(), 0x4040_0000);
        assert_eq!(o4.state.v13[19], 1.0);
        assert_eq!(R628JH_452750_V11_LEN, 16);
        assert_eq!(R628JH_452750_V13_LEN, 20);
    }

    #[test]
    fn r628jh_4c3440_cfg_fill() {
        // dump: table A (7C4B30) has "River" + 0x31 in bytes 0..5; B is empty
        // A dword[4]=0x10, both dword[6]=1,dword[7]=0; A dword[12]=0, B dword[12]=1
        assert_eq!(&R628JH_4C3440_CFGS[0].copy11[..6], b"River\0");
        assert_eq!(R628JH_4C3440_CFGS[0].copy11[6], 0x31);
        assert_eq!(R628JH_4C3440_CFGS[0].d16, 0x10);
        assert_eq!(R628JH_4C3440_CFGS[1].d16, 0);
        assert_eq!(R628JH_4C3440_CFGS[0].d24, 1);
        assert_eq!(R628JH_4C3440_CFGS[1].d24, 1);
        assert_eq!(R628JH_4C3440_CFGS[0].d28, 0);
        assert_eq!(R628JH_4C3440_CFGS[1].d28, 0);
        assert_eq!(R628JH_4C3440_CFGS[0].d48, 0);
        assert_eq!(R628JH_4C3440_CFGS[1].d48, 1);
        let lookup = [0x1111_2222, 0x3333_4444, 0x5555_6666];
        let out0 = r628jh_4c3440_model(
            0xDEAD_BEEF,
            0,
            R628JH_4C3440_SETUP_DWORD3,
            R628JH_4C3440_SETUP_TAIL,
            lookup,
        )
        .unwrap();
        assert_eq!(&out0.bytes[..11], &R628JH_4C3440_CFGS[0].copy11);
        assert_eq!(r628jh_get32(&out0.bytes, 20), 0x10);
        assert_eq!(r628jh_get32(&out0.bytes, 32), 1);
        assert_eq!(r628jh_get32(&out0.bytes, 36), 0);
        assert_eq!(r628jh_get32(&out0.bytes, 40), 0);
        assert_eq!(r628jh_get32(&out0.bytes, 24), 0);
        assert_eq!(r628jh_get32(&out0.bytes, 28), 1);
        for off in [44usize, 48, 52, 56] {
            assert_eq!(r628jh_get32(&out0.bytes, off), 0, "A off {off}");
        }
        assert_eq!(r628jh_get32(&out0.bytes, 100), 0);
        assert_eq!(r628jh_get32(&out0.bytes, 104), 0xDEAD_BEEF);
        for i in 0..7 {
            assert_eq!(r628jh_get32(&out0.bytes, 60 + 4 * i), R628JH_4C3440_FILL[i]);
        }
        for i in 0..3 {
            assert_eq!(r628jh_get32(&out0.bytes, 88 + 4 * i), lookup[i]);
        }
        assert_eq!(out0.returned, lookup);

        let out1 =
            r628jh_4c3440_model(7, 1, 0x1122_3344, [0xAA, 0xBB, 0xCC, 0xDD], [1, 2, 3]).unwrap();
        assert_eq!(&out1.bytes[..11], &[0u8; 11]);
        assert_eq!(r628jh_get32(&out1.bytes, 20), 0);
        assert_eq!(r628jh_get32(&out1.bytes, 32), 1);
        assert_eq!(r628jh_get32(&out1.bytes, 36), 0);
        assert_eq!(r628jh_get32(&out1.bytes, 40), 0xDDCC_BBAA);
        assert_eq!(r628jh_get32(&out1.bytes, 24), 0x1122_3344);
        assert_eq!(r628jh_get32(&out1.bytes, 28), 1);
        assert_eq!(r628jh_get32(&out1.bytes, 44), 0);
        assert_eq!(r628jh_get32(&out1.bytes, 56), 1);
        assert_eq!(r628jh_get32(&out1.bytes, 104), 7);
        assert_eq!(out1.returned, [1, 2, 3]);
        assert!(r628jh_4c3440_model(0, 2, 0, [0; 4], [0; 3]).is_none());
    }

    #[test]
    fn r628jh_401810_condition_state() {
        let zero = R628Jh401810Out::default();
        // dump: all six statics are zero; 7C4CF0 is zero in 7/7
        for k in [
            "401810.7C4CF0",
            "401810.5CB414",
            "401810.5CB418",
            "401810.5CB41C",
            "401810.5CB420",
            "401810.5CB424",
        ] {
            assert_eq!(*r628jh_obs(k), [0; 7], "{k}");
        }
        // null player: early return, statics unchanged
        assert_eq!(r628jh_401810_model(None, 0, 5, 0, zero), zero);
        struct Case {
            d1084: u32,
            b504: u8,
            d1364: u32,
            b1449: u8,
            self369: i32,
            call_ret: i32,
            g7c4cf0: u32,
            want: R628Jh401810Out,
        }
        let cases = [
            // positive float, low-bit branch -> g418=1, ret=5 -> g424=1^1=0, player<self ->420=0
            Case {
                d1084: 0x3F80_0000,
                b504: 0,
                d1364: 0,
                b1449: 0,
                self369: 11,
                call_ret: 5,
                g7c4cf0: 0,
                want: R628Jh401810Out {
                    g414: 1,
                    g418: 1,
                    g41c: 5,
                    g420: 0,
                    g424: 0,
                },
            },
            // zero float; mask4 set and d1364==1 -> g418=0; ret=0 -> g424=1; equal -> g420=1
            Case {
                d1084: 0,
                b504: 4,
                d1364: 1,
                b1449: 0,
                self369: 11,
                call_ret: 0,
                g7c4cf0: 0,
                want: R628Jh401810Out {
                    g414: 0,
                    g418: 0,
                    g41c: 0,
                    g420: 1,
                    g424: 1,
                },
            },
            // mask4 set and d1364==0 -> g418=1; negative float; 7C4CF0!=0 negates -3 -> 3
            Case {
                d1084: 0xBF80_0000,
                b504: 4,
                d1364: 0,
                b1449: 2,
                self369: 11,
                call_ret: -3,
                g7c4cf0: 9,
                want: R628Jh401810Out {
                    g414: 0,
                    g418: 1,
                    g41c: 3,
                    g420: 2,
                    g424: 0,
                },
            },
            // mask4 clear: b1449 bit 2 set -> g418=0; ret=-3 -> g424=0; player>self -> 2
            Case {
                d1084: 0,
                b504: 0,
                d1364: 0,
                b1449: 2,
                self369: 11,
                call_ret: -3,
                g7c4cf0: 0,
                want: R628Jh401810Out {
                    g414: 0,
                    g418: 0,
                    g41c: -3,
                    g420: 2,
                    g424: 0,
                },
            },
            // INT_MIN neg wraps to itself and stays negative
            Case {
                d1084: 0xBF80_0000,
                b504: 0,
                d1364: 0,
                b1449: 0,
                self369: -5,
                call_ret: i32::MIN,
                g7c4cf0: 1,
                want: R628Jh401810Out {
                    g414: 0,
                    g418: 1,
                    g41c: i32::MIN,
                    g420: 2,
                    g424: 1,
                },
            },
            // player < self is signed
            Case {
                d1084: 0x3F80_0000,
                b504: 0,
                d1364: 0,
                b1449: 0,
                self369: -1,
                call_ret: 1,
                g7c4cf0: 0,
                want: R628Jh401810Out {
                    g414: 1,
                    g418: 1,
                    g41c: 1,
                    g420: 0,
                    g424: 0,
                },
            },
        ];
        for (i, c) in cases.iter().enumerate() {
            let p = R628Jh401810Player {
                d1084_bits: c.d1084,
                b504: c.b504,
                d1364: c.d1364,
                b1449: c.b1449,
                d369: c.self369.saturating_sub(1),
            };
            // pick player369 so the expected g420 holds: equal when want 1, lower when 0, higher when 2
            let mut p = p;
            p.d369 = match c.want.g420 {
                0 => c.self369 - 1,
                1 => c.self369,
                _ => c.self369 + 1,
            };
            let o = r628jh_401810_model(Some(p), c.self369, c.call_ret, c.g7c4cf0, zero);
            assert_eq!(o, c.want, "case {i}");
        }
    }

    #[test]
    fn r628jh_509ab0_axis_branches() {
        assert_eq!(R628JH_509AB0_HALF_BITS, 0x3F00_0000);
        assert_eq!(f32::from_bits(R628JH_509AB0_HALF_BITS), 0.5);
        assert_eq!(R628JH_509AB0_HDR_ONE_BITS, 0x3F80_0000);
        // signed bit-pattern compares (jge / jg / jle): equality at 0.5
        assert_eq!(
            r628jh_509ab0_branch(0x3F00_0000, 0),
            R628Jh509Branch::High17
        );
        assert_eq!(
            r628jh_509ab0_branch(0x3EFF_FFFF, 0x3F00_0001),
            R628Jh509Branch::Mid14
        );
        assert_eq!(
            r628jh_509ab0_branch(0x3EFF_FFFF, 0x3F00_0000),
            R628Jh509Branch::Low
        );
        assert_eq!(r628jh_509ab0_branch(0xBF00_0000, 0), R628Jh509Branch::Low);
        assert_eq!(
            r628jh_509ab0_branch(0xBF00_0000, 0x4000_0000),
            R628Jh509Branch::Mid14
        );
        assert_eq!(
            r628jh_509ab0_branch(0x8000_0000, 0x3F00_0000),
            R628Jh509Branch::Low
        );

        use R628Jh509Branch::*;
        use R628JhPtr::*;
        struct Case {
            i17: u32,
            i14: u32,
            want_branch: R628Jh509Branch,
            want_calls: [(R628JhPtr, R628JhPtr, R628JhPtr); 2],
            want_posts: [R628JhPtr; 2],
        }
        let cases = [
            Case {
                i17: 0x3F00_0000,
                i14: 0,
                want_branch: High17,
                want_calls: [
                    (A2(0x18), A2(0x0C), A1(0x34)),
                    (A2(0x18), A2(0x18), A2(0x0C)),
                ],
                want_posts: [A2(0x18), A2(0x00)],
            },
            Case {
                i17: 0x3EFF_FFFF,
                i14: 0x3F00_0001,
                want_branch: Mid14,
                want_calls: [
                    (A2(0x00), A1(0x4C), A2(0x0C)),
                    (A2(0x18), A2(0x0C), A2(0x00)),
                ],
                want_posts: [A2(0x00), A2(0x18)],
            },
            Case {
                i17: 0x3EFF_FFFF,
                i14: 0x3F00_0000,
                want_branch: Low,
                want_calls: [
                    (A2(0x00), A2(0x0C), A1(0x4C)),
                    (A2(0x18), A2(0x0C), A2(0x00)),
                ],
                want_posts: [A2(0x00), A2(0x18)],
            },
            Case {
                i17: 0xBF00_0000,
                i14: 0x4000_0000,
                want_branch: Mid14,
                want_calls: [
                    (A2(0x00), A1(0x4C), A2(0x0C)),
                    (A2(0x18), A2(0x0C), A2(0x00)),
                ],
                want_posts: [A2(0x00), A2(0x18)],
            },
        ];
        let mut a1 = [0u32; 22];
        for i in 0..22 {
            a1[i] = 0xA000_0000 + i as u32;
        }
        for (i, c) in cases.iter().enumerate() {
            a1[17] = c.i17;
            a1[14] = c.i14;
            let o = r628jh_509ab0_model(&a1);
            assert_eq!(o.branch, c.want_branch, "case {i}");
            assert_eq!(o.copied, a1[13..22], "case {i}");
            assert_eq!(o.hdr, [0, 0x3F80_0000, 0], "case {i}");
            for j in 0..2 {
                assert_eq!(
                    (o.calls[j].ebx, o.calls[j].edx, o.calls[j].eax),
                    c.want_calls[j],
                    "case {i} call {j}"
                );
                assert_eq!(o.posts[j], c.want_posts[j], "case {i} post {j}");
            }
        }
    }

    #[test]
    fn r628jh_525800_slot_roll() {
        assert_eq!(*r628jh_obs("525800.5BF2AC"), [0xFFFF_FFFF; 7]);
        assert_eq!(*r628jh_obs("525800.5CF0F8"), [0xFFFF_FFFF; 7]);
        for k in [
            "525800.87F318",
            "525800.87F314",
            "525800.87EE4C",
            "525800.87EE5C",
            "525800.87EE60",
            "525800.87EE44",
            "525800.87EE48",
        ] {
            assert_eq!(*r628jh_obs(k), [0; 7], "{k}");
        }
        assert_eq!(R628JH_525800_TABLE, 5625);
        assert_eq!(R628JH_525800_SCALE, 127);
        // slot 0 free, last=NONE, first roll 7 -> occupied, score 127*(5625-2763)/5625=64
        let mut st = R628Jh525State::default();
        let o = r628jh_525800_model(&mut st, 0x1234, 2763, 65536, 0, &[7], |r, s, v| {
            (r << 16) | ((s as u32 & 0xFF) << 8) | (v as u32 & 0xFF)
        })
        .unwrap();
        assert!(o.rolled);
        assert_eq!((o.ret, o.rand, o.score, o.v14), (7, 7, 64, 64));
        assert_eq!(o.sounds, Vec::<(u32, u32)>::new());
        assert_eq!(st.occupied[0], 1);
        assert_eq!(st.assigned[0], 0x1234);
        assert_eq!(st.result[0], (7 << 16) | (64 << 8) | 64);
        assert_eq!(st.last, 7);
        // already occupied -> return the slot index, no roll, no state change
        let before = st.clone();
        let o2 = r628jh_525800_model(&mut st, 0x9999, 0, 0, 0, &[], |_, _, _| 0xDEAD).unwrap();
        assert!(!o2.rolled);
        assert_eq!(o2.ret, 0);
        assert_eq!(st, before);
        // reroll while == 5BF2AC, duplicates skipped
        let mut st = R628Jh525State::default();
        st.last = 5;
        let o = r628jh_525800_model(&mut st, 1, 5625, 0, 1, &[5, 5, 3], |_, s, v| {
            ((s as u32) << 8) | v as u32
        })
        .unwrap();
        assert_eq!((o.rand, o.score, o.v14), (3, 0, 0));
        assert_eq!(st.last, 3);
        assert_eq!(st.occupied[1], 1);
        assert_eq!(st.result[1], 0);
        // exhausted rolls in the model -> None and no mutation
        let mut st = R628Jh525State::default();
        st.last = 5;
        let before = st.clone();
        assert!(r628jh_525800_model(&mut st, 1, 0, 0, 2, &[5, 5], |_, _, _| 7).is_none());
        assert_eq!(st, before);
        // v14 = (a3<<6)>>16, upper clamp 127 only
        for (a3, want) in [
            (0i32, 0i32),
            (65536, 64),
            (131072, 127),
            (-1, -1),
            (1 << 20, 127),
        ] {
            let mut st = R628Jh525State::default();
            let o = r628jh_525800_model(&mut st, 0, 0, a3, 0, &[1], |_, _, _| 0).unwrap();
            assert_eq!(o.v14, want, "a3 {a3}");
        }
        // score is signed integer division, no clamp
        for (a2, want) in [(0i32, 127i32), (5625, 0), (2763, 64), (6000, -8)] {
            let mut st = R628Jh525State::default();
            let o = r628jh_525800_model(&mut st, 0, a2, 0, 0, &[1], |_, _, _| 0).unwrap();
            assert_eq!(o.score, want, "a2 {a2}");
        }
        // sounds only for slot 0 and only when the matching flag is nonzero
        let mut st = R628Jh525State::default();
        st.sound_flags = [1, 1];
        st.sound_latch = [11, 22];
        let o = r628jh_525800_model(&mut st, 0, 0, 0, 0, &[1], |_, _, _| 0).unwrap();
        assert_eq!(o.sounds, vec![(11, 0), (22, 0)]);
        let mut st = R628Jh525State::default();
        st.sound_flags = [1, 1];
        st.sound_latch = [11, 22];
        let o = r628jh_525800_model(&mut st, 0, 0, 0, 1, &[1], |_, _, _| 0).unwrap();
        assert_eq!(o.sounds, Vec::<(u32, u32)>::new());
        let mut st = R628Jh525State::default();
        st.sound_flags = [0, 1];
        st.sound_latch = [11, 22];
        let o = r628jh_525800_model(&mut st, 0, 0, 0, 0, &[1], |_, _, _| 0).unwrap();
        assert_eq!(o.sounds, vec![(22, 0)]);
    }

    #[test]
    fn r628jh_481c50_key_navigation() {
        assert_eq!(*r628jh_obs("481C50.5B7614"), [0; 7]);
        assert_eq!(*r628jh_obs("481C50.726CF0"), [5; 7]);
        let valid_even = |s: i32| s % 2 == 0;
        // enter: state -1 accepted without a validity probe; invalid current state fails
        let enter = r628jh_481c50_model(13, -1, 5, |_| false);
        assert_eq!(
            (enter.ret, enter.state, enter.scans, enter.moved),
            (1, -1, 0, false)
        );
        let enter_ok = r628jh_481c50_model(13, 0, 5, valid_even);
        assert_eq!((enter_ok.ret, enter_ok.state), (1, 0));
        let enter_bad = r628jh_481c50_model(13, 1, 5, valid_even);
        assert_eq!((enter_bad.ret, enter_bad.state), (0, 1));
        let esc = r628jh_481c50_model(27, 3, 5, valid_even);
        assert_eq!((esc.ret, esc.state), (3, 3));
        #[derive(Clone, Copy)]
        struct Case {
            key: u16,
            state: i32,
            valid_even_only: bool,
            want_ret: i32,
            want_state: i32,
            want_scans: u32,
            want_moved: bool,
        }
        let cases = [
            // dump state 0, count 5, valid even: 0x4800 -> 4; 0x4B00 -> 4
            Case {
                key: 0x4800,
                state: 0,
                valid_even_only: true,
                want_ret: 0,
                want_state: 4,
                want_scans: 1,
                want_moved: true,
            },
            Case {
                key: 0x4B00,
                state: 0,
                valid_even_only: true,
                want_ret: 0,
                want_state: 4,
                want_scans: 1,
                want_moved: true,
            },
            // prev with odd state 3: 2 is even
            Case {
                key: 0x4B00,
                state: 3,
                valid_even_only: true,
                want_ret: 0,
                want_state: 2,
                want_scans: 1,
                want_moved: true,
            },
            // next with dump state 0: 1 odd, 2 even
            Case {
                key: 0x4D00,
                state: 0,
                valid_even_only: true,
                want_ret: 0,
                want_state: 2,
                want_scans: 2,
                want_moved: true,
            },
            // next wrapping: state 4 -> 5>4 -> 0
            Case {
                key: 0x5000,
                state: 4,
                valid_even_only: true,
                want_ret: 0,
                want_state: 0,
                want_scans: 1,
                want_moved: true,
            },
            // single valid slot is reached after wrapping (5 scans, still calls 4817A0)
            Case {
                key: 0x5000,
                state: 2,
                valid_even_only: false,
                want_ret: 0,
                want_state: 2,
                want_scans: 5,
                want_moved: true,
            },
            // keys in the gaps and other keys leave state alone and return 0
            Case {
                key: 0x4D01,
                state: 2,
                valid_even_only: true,
                want_ret: 0,
                want_state: 2,
                want_scans: 0,
                want_moved: false,
            },
            Case {
                key: 0x5001,
                state: 2,
                valid_even_only: true,
                want_ret: 0,
                want_state: 2,
                want_scans: 0,
                want_moved: false,
            },
            Case {
                key: 0x4A00,
                state: 2,
                valid_even_only: true,
                want_ret: 0,
                want_state: 2,
                want_scans: 0,
                want_moved: false,
            },
            Case {
                key: 0x0100,
                state: 2,
                valid_even_only: true,
                want_ret: 0,
                want_state: 2,
                want_scans: 0,
                want_moved: false,
            },
        ];
        for (i, c) in cases.iter().enumerate() {
            let pred = |s: i32| {
                if c.valid_even_only {
                    s % 2 == 0
                } else {
                    s == 2
                }
            };
            let o = r628jh_481c50_model(c.key, c.state, 5, pred);
            assert_eq!(o.ret, c.want_ret, "case {i}");
            assert_eq!(o.state, c.want_state, "case {i}");
            assert_eq!(o.scans, c.want_scans, "case {i}");
            assert_eq!(o.moved, c.want_moved, "case {i}");
        }
    }
}
