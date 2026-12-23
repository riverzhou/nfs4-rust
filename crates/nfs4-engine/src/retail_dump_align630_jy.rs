//! Round 630 Batch JY -- dump-numeric alignment of 12 functions (432..446 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays body, the capstone disassembly of the exact
//! pinned ranges (a few decompiler gaps are corrected from the disassembly and noted
//! below) and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`; never
//! raw VA indexing).
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (5258 bytes total).  The
//! const tables below hold the dumped globals/immediates the models are driven by;
//! `R630JY_U32_OBS` records the observed value in each of the seven dumps in
//! `R630JY_DUMPS` order.  The tests are table-driven over those constants.

#![allow(dead_code)]

pub const R630JY_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R630JyFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R630JY_FUNCS: [R630JyFn; 12] = [
    R630JyFn {
        name: "sub_56F2D0",
        ea: 0x0056_F2D0,
        size: 432,
        sha256: "a0290d85563cb965ad5c679c9a4546fb3672bf411c616465941507c68ee02371",
        fnv64: 0x7340_E443_7C87_B393,
        semantic: "bit reader: buf=9EC2EC, left=9EC2F4, ptr=9EC2F8; scale 9EA9E8=32768; idx=1; loop: op=table[9EB6E8][buf>>23] (low byte len) and (char)op<=9 uses it directly; 10..1F consume 6 + 9EB2E8[buf>>24]; 0..0F consume 9 + 9EAEE8[buf>>24]; 20..2F consume 6 then v7=(buf&FFFF0000)|0x10 (len 16); >=30 stop; refill 16 bits when left<16; left-=len; buf<<=len; nxt=idx+((v7>>16)&0x3F); idx=nxt+1; off=5C74AC[nxt]; 5C72AC[off]=9EA9E8[off]*(v7>>22) arithmetic; return idx",
        test: "r630jy_56f2d0_bit_reader",
    },
    R630JyFn {
        name: "sub_575520",
        ea: 0x0057_5520,
        size: 432,
        sha256: "6a6bf666f53bcabe0666b91a603a688a9f4468d1a0bca59c5fd65dedc7dc1589",
        fnv64: 0x2AA7_B27F_443D_8AAA,
        semantic: "EnterCriticalSection(5C79B0); if state[8]==0: pos=[16]; start=(pos+count)&511; end=(start>=count)?512:count; n=end-start; zero overlapped fields [24..36]; ReadFile([4],+44+start,n,&got,+24); [16]+=got; errno 0/997 -> [8]=1; then if [22C]==0: while [234]>0: pos=[230], n=min(len,512-pos); zero [23C..248]; WriteFile([4],+592+pos,n,&got,+23C); len-=got; pos=(pos+got)&511; errno 0/997 -> [22C]=1; LeaveCriticalSection",
        test: "r630jy_575520_ring_io",
    },
    R630JyFn {
        name: "sub_482470",
        ea: 0x0048_2470,
        size: 433,
        sha256: "4be547350872cc44b6456a1e4f4b7d72a7cea7443b41fe99a584925f328b284f",
        fnv64: 0x156B_7229_BB82_7A03,
        semantic: "key switch (ax, ecx=a2): 8 -> if 726D0C>0 { --726D0C; 726D18[count]=0 } ret 0; 13 -> ret 1; 27 -> ret 3; 0x4B00 -> if --5B7614<0 5B7614=726CF0-1, 4817A0(5B7614,a2); 0x4D00 -> ++5B7614, if >726CF0-1 wrap 0, 4817A0; 0x5300 -> memset(726D18,0,256), 726D0C=0; default if 726D10>726D0C && 47FFE0(al,5B7618)!=0 { if 726BF8 clear; 726D18[++726D0C]=key }; always 726BF8=0; ret v5 (0/1/3)",
        test: "r630jy_482470_key_dispatch",
    },
    R630JyFn {
        name: "sub_4E1510",
        ea: 0x004E_1510,
        size: 436,
        sha256: "7f0737a021b77c401478e1fd5f3ee8ff106ab8954ff87608b446db199aa72d35",
        fnv64: 0xE9E4_64A2_380F_1C9E,
        semantic: "4E04D0(a1,v5,a3,a2!=0); base=a2<<28; if 7C3EC8[34*a2]!=0: v5[0]=base+80FF01, v5[1]=base+7F0001, v5[2]=base+17F0001, v5[3]=base+180FF01; b0=7C3EC0[136*a2]: &1 v5[4]=base+2; &2 v5[7]=base+102; (&4&&&8) v5[5]=base+202, v5[6]=base+302; &10 v5[8]=base+402; &80 v5[10]=base+702; b1=7C3EC1[136*a2]: &1 v5[11]=base+802; &2 v5[12]=base+902; return 4E0450(a1,v5,a2!=0)",
        test: "r630jy_4e1510_packet_flags",
    },
    R630JyFn {
        name: "sub_4E16D0",
        ea: 0x004E_16D0,
        size: 436,
        sha256: "b6fbc36e3fe327d51df4c5473a0d8f465b3d1f91b04c22f3e468716957471386",
        fnv64: 0xA849_3F48_5E63_3FBF,
        semantic: "4E04D0(a1,v5,a3,a2!=0); base=a2<<28; same dword!=0 four writes (80FF01/7F0001/17F0001/180FF01); b0=7C3EC0[136*a2]: &1 v5[4]=+2; &2 v5[7]=+102; (&4&&&8) v5[5]=+202, v5[6]=+302; &10 v5[8]=+402; &20 v5[10]=+502; &40 v5[11]=+602; &80 v5[12]=+702; return 4E0450(a1,v5,a2!=0)",
        test: "r630jy_4e16d0_packet_flags",
    },
    R630JyFn {
        name: "sub_441840",
        ea: 0x0044_1840,
        size: 437,
        sha256: "e6db0d1f0ab3f2c656c74e9dd0151c96b804bcfa4323e15be048b0844f8eb6d4",
        fnv64: 0xD675_7E8F_9A3A_CC85,
        semantic: "a1 idx: v=661958[a1]?:661950[a1]; v13=*(v+4); v15=661958[a1]?*(u32*)661958[a1]:0; if byte[v13+6]!=0: if 853B24!=0 -> 441170, v14=23; else if [v13+A14(2580)]!=0 -> 441170, v14=21, [660E98[a1]+4]=*(v+4); else if [v13+A0C(2572)]!=0 -> 441170, v14=7; else if [v13+470(1136)]!=0 && a1+7C4D24==7C4D28[a1] -> 441170, v14=24; else v14=0. else: 441170; v14=31 if v15==31 (23 when 853B24!=0) else 0. result=43DC80(a1,v14); if v15==24 && v14==0 { 43DB90(a1,24); return 43BF60(*(u32*)661950[a1],a1,..) }",
        test: "r630jy_441840_player_state",
    },
    R630JyFn {
        name: "sub_531730",
        ea: 0x0053_1730,
        size: 438,
        sha256: "93751bdbc512bd1afba0a3bf9536f40b5002e46a8d725adecce6b2d8587bf550",
        fnv64: 0xC6B5_6B4B_E834_AD54,
        semantic: "out=eax, src=edx, a3=ecx, a4=ebx, a5,a6 stack, flag=*a7=0; v16=(f32)a4/a5 cols, v17=(f32)a3/a6 rows; for i<a6: row=rint(f32)i*v17; for j<a5: idx=rint(acc), acc+=v16; p=src[(i*a4*+row)+idx]; specials FFF800/FF00FB00 -> out16=0,*a7=1; else a=p>>24; out16=((a*(p&FF0000))>>27)<<11 | ((a*(p&FF00))>>18)*32 | ((a*(p&FF))>>11); return a6",
        test: "r630jy_531730_argb565",
    },
    R630JyFn {
        name: "sub_516570",
        ea: 0x0051_6570,
        size: 440,
        sha256: "d030b46ef35df3a8cec3d2456801d894ef32745a64a3ef6039e68fbfccaf250e",
        fnv64: 0x8362_8CE3_9A51_B5BA,
        semantic: "516BC0(&v17); fmt=530080(0x2A); 545E80(&v17,fmt,853228); 517920(1,&v17); while 517450()==0 { if 517890(&v17)!=0 { 517980(); return 0 } } if 517470(4)!=0 { 517360(15,0,0); while 517470(4)!=0 { if 517890(&v17)!=0 { 517980(); return 0 } } } word_82650C=1; 852EE0=852EDC=7C4D3C=0; copy 853228->85356C and 853250->85358C (u16 at a time); 548660(&v17,853594); 548660(&v17,852830); 853568=0; 517360(13,85356C,517A70); loop { if 517470(4)!=0 { 517980(); 547C8C(852830); return 5 } if 853568!=0 { 517980(); 517680(853568); return 0 } if 517890(&v17)!=0 { 517360(15,0,0); 517980(); return 0 } }",
        test: "r630jy_516570_session_plan",
    },
    R630JyFn {
        name: "sub_445C30",
        ea: 0x0044_5C30,
        size: 441,
        sha256: "94044deea6bb23cdbc7c6459121deece8f6c8c2d081fdd050167a8f26dadbde3",
        fnv64: 0x7824_E88D_4A57_39BB,
        semantic: "for i<661A60: e=661A88[i]; 5193E0(853B94,[e+580]); 5193E0(853B94,448520); if e.b1F8&1: 5193E0(853B90,[e+58C]); 5193E0(853B94,[e+590]); 5193E0(853B94,[e+594]); 5193E0(853B90,[e+598]); 5193E0(853B94,[e+5A0]); 5193E0(853B94,[e+5A4]); if 4C14E0(e)!=0: 5193E0(853B94,4C1570); 5193E0(853B90,[e+59C]); 445350(e,i); return i",
        test: "r630jy_445c30_race_loop",
    },
    R630JyFn {
        name: "sub_415970",
        ea: 0x0041_5970,
        size: 442,
        sha256: "2a056237d38c68294574b7a8410e38cfad357be0014494d1c21b080c009c8a1e",
        fnv64: 0x1CDD_56D8_C650_47EE,
        semantic: "v7 = (5CCE24==0 ? 5CCDFC+25 : 5CCE24==1 ? 5CCDFC+17 : unset); 5251C0(); if 4132E0(1): 413550(0,1,a1,[a2+6C8]+v7), 413550(0,1,a1,34), v8=41D060(a1), 413F90(1,&v8,a1), 413330(0,1,a1), 413550(0,1,a2,[a1+6C8]+v7), 413550(0,1,a2,33); else: 413550(0,1,a1,[a1+6C8]+v7), 413550(0,1,a1,[a2+6C8]+108+5CCDFC), 413550(0,1,a1,34), v8=41D060(a1), 413F90(1,&v8,a1), 413330(0,1,a1), 413550(0,1,a2,[a1+6C8]+v7), 413550(0,1,a2,33), 413550(0,1,a2,116)",
        test: "r630jy_415970_lap_banner",
    },
    R630JyFn {
        name: "sub_470AC0",
        ea: 0x0047_0AC0,
        size: 445,
        sha256: "a72a15cad444d6c8a9284189f24f605942b96cbfd2712a4b38d92e8568e57fd8",
        fnv64: 0x63D9_A23B_32AF_2699,
        semantic: "copy 14 dwords 5B2DF0..5B2E24 to outgoing args; if 689DEC!=0: v17=47EE80(this,\"audiotestText\"); if 54AFB0(5B2E14..5B2DF0)!=0: switch 7C3D0C: 0: ++689DF4, if <2 -> 47EE80 text=530080(0x26E), 42E1F0(5CF098[0],8,127,64,0x3FFF), 689DF0=ret; else 530080(0x319) text, 689DEC=0. 1: text=530080(0x319), 689DEC=689DF0=0. 2: ++689DF4, if <5 -> text=530080(word[0, 0x115, 0x117, 0x118][c-1]), 42E1F0(...,arg[0,0x2000,0x6000,0xA000][c-1]); else text 0x319, 689DEC=0. text written at [v17+88]",
        test: "r630jy_470ac0_audio_test",
    },
    R630JyFn {
        name: "sub_4BA7A0",
        ea: 0x004B_A7A0,
        size: 446,
        sha256: "db4eb2ae094a2de93809488f5359d5e5310f5f45ac5095716bf2a8cbfd23cca1",
        fnv64: 0xF267_F0C4_4513_DCF0,
        semantic: "v2 = (f32[a1+60] > 0 && bits<=3F800000 ? f32[a1+60] : f32[a1+64]); if word[a1+C8]!=0 return 0; key=ax: 4B00 -> v[a1+70]-=v2, clamp>=0, 4B9390(a1,v,0), return 2; 4D00 -> +=, clamp<=1.0, 4B9390, return 2; 13 -> r=4B9110(a1): r==3 -> -=v2 clamp0, 4B9390, return 2; r==4 -> +=v2 clamp1, 4B9390, return 2; else 0",
        test: "r630jy_4ba7a0_slider_step",
    },
];

pub const R630JY_TOTAL_BYTES: u32 = 5258;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R630JY_DUMPS)
// ---------------------------------------------------------------------------

pub struct R630JyObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R630JY_U32_OBS: &[R630JyObs] = &[
    R630JyObs {
        label: "9EC2F8",
        ea: 0x009EC2F8,
        vals: [
            0x062A4790, 0x03914B1E, 0x039C3C50, 0x039348C6, 0x039148C6, 0x03909B56, 0x0388F356,
        ],
    },
    R630JyObs {
        label: "9EC2EC",
        ea: 0x009EC2EC,
        vals: [
            0x00000000, 0x00105340, 0x00000000, 0x00010534, 0x00010534, 0x10534000, 0x0414D000,
        ],
    },
    R630JyObs {
        label: "9EC2F4",
        ea: 0x009EC2F4,
        vals: [
            0x00000011, 0x0000001A, 0x00000015, 0x0000001E, 0x0000001E, 0x00000012, 0x00000014,
        ],
    },
    R630JyObs {
        label: "9EA9E8",
        ea: 0x009EA9E8,
        vals: [
            0x00008000, 0x00008000, 0x00008000, 0x00008000, 0x00008000, 0x00008000, 0x00008000,
        ],
    },
    R630JyObs {
        label: "5C72AC",
        ea: 0x005C72AC,
        vals: [
            0xFFCD0000, 0xFFF38000, 0x00008000, 0xFFC90000, 0xFFC90000, 0xFFC80000, 0x00010000,
        ],
    },
    R630JyObs {
        label: "5C72B0",
        ea: 0x005C72B0,
        vals: [
            0x000BE548, 0x0007077C, 0x00000000, 0x00081C54, 0x00081C54, 0x0007077C, 0x0000735A,
        ],
    },
    R630JyObs {
        label: "9EB6E8",
        ea: 0x009EB6E8,
        vals: [
            0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F,
        ],
    },
    R630JyObs {
        label: "9EB2E8",
        ea: 0x009EB2E8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "9EAEE8",
        ea: 0x009EAEE8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "5C74AC",
        ea: 0x005C74AC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "5C79B0",
        ea: 0x005C79B0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "58F4F0",
        ea: 0x0058F4F0,
        vals: [
            0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x77B800C0, 0x77B800C0,
        ],
    },
    R630JyObs {
        label: "58F5FC",
        ea: 0x0058F5FC,
        vals: [
            0x761A3730, 0x761A3730, 0x761A3730, 0x761A3730, 0x761A3730, 0x76733730, 0x76733730,
        ],
    },
    R630JyObs {
        label: "58F694",
        ea: 0x0058F694,
        vals: [
            0x761A3820, 0x761A3820, 0x761A3820, 0x761A3820, 0x761A3820, 0x76733820, 0x76733820,
        ],
    },
    R630JyObs {
        label: "58F570",
        ea: 0x0058F570,
        vals: [
            0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7672E2B0, 0x7672E2B0,
        ],
    },
    R630JyObs {
        label: "58F5D0",
        ea: 0x0058F5D0,
        vals: [
            0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x77B7E8C0, 0x77B7E8C0,
        ],
    },
    R630JyObs {
        label: "726D0C",
        ea: 0x00726D0C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "726D10",
        ea: 0x00726D10,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "726CF0",
        ea: 0x00726CF0,
        vals: [
            0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005,
        ],
    },
    R630JyObs {
        label: "5B7614",
        ea: 0x005B7614,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "726BF8",
        ea: 0x00726BF8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "5B7618",
        ea: 0x005B7618,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JyObs {
        label: "7C3EC0",
        ea: 0x007C3EC0,
        vals: [
            0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF,
        ],
    },
    R630JyObs {
        label: "7C3EC8",
        ea: 0x007C3EC8,
        vals: [
            0x0000003F, 0x0000003F, 0x0000003F, 0x0000003F, 0x0000003F, 0x0000003F, 0x0000003F,
        ],
    },
    R630JyObs {
        label: "7C3EC0+136",
        ea: 0x007C3F48,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "7C3EC8+136",
        ea: 0x007C3F50,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "7C3EC0+272",
        ea: 0x007C3FD0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "7C3EC8+272",
        ea: 0x007C3FD8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "661958",
        ea: 0x00661958,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0065F1D0,
        ],
    },
    R630JyObs {
        label: "661950",
        ea: 0x00661950,
        vals: [
            0x0065B030, 0x0065B030, 0x0065B030, 0x0065B030, 0x0065B030, 0x00000000, 0x0065B030,
        ],
    },
    R630JyObs {
        label: "660E98",
        ea: 0x00660E98,
        vals: [
            0x0065EB90, 0x0065EB90, 0x0065EB90, 0x0065EB90, 0x0065EB90, 0x00000000, 0x0065EB90,
        ],
    },
    R630JyObs {
        label: "853B24",
        ea: 0x00853B24,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001,
        ],
    },
    R630JyObs {
        label: "7C4D24",
        ea: 0x007C4D24,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "7C4D28",
        ea: 0x007C4D28,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "7C4D2C",
        ea: 0x007C4D2C,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JyObs {
        label: "661958ptr+4",
        ea: 0x00661D9C,
        vals: [
            0x00010001, 0x00010001, 0x00010001, 0x00010001, 0x00010001, 0x00000000, 0x00010001,
        ],
    },
    R630JyObs {
        label: "853228",
        ea: 0x00853228,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "853250",
        ea: 0x00853250,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "853594",
        ea: 0x00853594,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "852830",
        ea: 0x00852830,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "85356C",
        ea: 0x0085356C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "85358C",
        ea: 0x0085358C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "853568",
        ea: 0x00853568,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "852EE0",
        ea: 0x00852EE0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "852EDC",
        ea: 0x00852EDC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "7C4D3C",
        ea: 0x007C4D3C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "82650C",
        ea: 0x0082650C,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JyObs {
        label: "661A60",
        ea: 0x00661A60,
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000000, 0x00000008,
        ],
    },
    R630JyObs {
        label: "661A88",
        ea: 0x00661A88,
        vals: [
            0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00000000, 0x00661D98,
        ],
    },
    R630JyObs {
        label: "853B90",
        ea: 0x00853B90,
        vals: [
            0x05C33A80, 0x032A3A80, 0x03353A80, 0x032C3A80, 0x032A3A80, 0x00000000, 0x03223A80,
        ],
    },
    R630JyObs {
        label: "853B94",
        ea: 0x00853B94,
        vals: [
            0x05C30878, 0x032A0878, 0x03350878, 0x032C0878, 0x032A0878, 0x00000000, 0x03220878,
        ],
    },
    R630JyObs {
        label: "661A88[0]+580",
        ea: 0x00662318,
        vals: [
            0x004F4310, 0x004F4310, 0x004F4310, 0x004F4310, 0x004F4310, 0x00000000, 0x004F4310,
        ],
    },
    R630JyObs {
        label: "661A88[0]+58C",
        ea: 0x00662324,
        vals: [
            0x0052B400, 0x0052B400, 0x0052B400, 0x0052B400, 0x0052B400, 0x00000000, 0x0052B400,
        ],
    },
    R630JyObs {
        label: "661A88[0]+590",
        ea: 0x00662328,
        vals: [
            0x00502370, 0x00502370, 0x00502370, 0x00502370, 0x00502370, 0x00000000, 0x00502370,
        ],
    },
    R630JyObs {
        label: "661A88[0]+594",
        ea: 0x0066232C,
        vals: [
            0x004F64E0, 0x004F64E0, 0x004F64E0, 0x004F64E0, 0x004F64E0, 0x00000000, 0x004F64E0,
        ],
    },
    R630JyObs {
        label: "661A88[0]+598",
        ea: 0x00662330,
        vals: [
            0x004F6850, 0x004F6850, 0x004F6850, 0x004F6850, 0x004F6850, 0x00000000, 0x004F6850,
        ],
    },
    R630JyObs {
        label: "661A88[0]+59C",
        ea: 0x00662334,
        vals: [
            0x004F7020, 0x004F7020, 0x004F7020, 0x004F7020, 0x004F7020, 0x00000000, 0x004F7020,
        ],
    },
    R630JyObs {
        label: "661A88[0]+5A0",
        ea: 0x00662338,
        vals: [
            0x0045E2B0, 0x0045E2B0, 0x0045E2B0, 0x0045E2B0, 0x0045E2B0, 0x00000000, 0x0045E2B0,
        ],
    },
    R630JyObs {
        label: "661A88[0]+5A4",
        ea: 0x0066233C,
        vals: [
            0x0044DDD0, 0x0044DDD0, 0x0044DDD0, 0x0044DDD0, 0x0044DDD0, 0x00000000, 0x0044DDD0,
        ],
    },
    R630JyObs {
        label: "661A88[0]+1F8",
        ea: 0x00661F90,
        vals: [
            0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000000, 0x00000005,
        ],
    },
    R630JyObs {
        label: "5CCE24",
        ea: 0x005CCE24,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "5CCDFC",
        ea: 0x005CCDFC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "5CCE00",
        ea: 0x005CCE00,
        vals: [
            0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x00000000, 0x0000FFFF,
        ],
    },
    R630JyObs {
        label: "5B2DF0",
        ea: 0x005B2DF0,
        vals: [
            0x0000C000, 0x0000C000, 0x0000C000, 0x0000C000, 0x0000C000, 0x0000C000, 0x0000C000,
        ],
    },
    R630JyObs {
        label: "5B2DF4",
        ea: 0x005B2DF4,
        vals: [
            0x00003FFF, 0x00003FFF, 0x00003FFF, 0x00003FFF, 0x00003FFF, 0x00003FFF, 0x00003FFF,
        ],
    },
    R630JyObs {
        label: "5B2DF8",
        ea: 0x005B2DF8,
        vals: [
            0x0000026D, 0x0000026D, 0x0000026D, 0x0000026D, 0x0000026D, 0x0000026D, 0x0000026D,
        ],
    },
    R630JyObs {
        label: "5B2DFC",
        ea: 0x005B2DFC,
        vals: [
            0x0000026E, 0x0000026E, 0x0000026E, 0x0000026E, 0x0000026E, 0x0000026E, 0x0000026E,
        ],
    },
    R630JyObs {
        label: "5B2E00",
        ea: 0x005B2E00,
        vals: [
            0x0000E000, 0x0000E000, 0x0000E000, 0x0000E000, 0x0000E000, 0x0000E000, 0x0000E000,
        ],
    },
    R630JyObs {
        label: "5B2E04",
        ea: 0x005B2E04,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "5B2E08",
        ea: 0x005B2E08,
        vals: [
            0x00002000, 0x00002000, 0x00002000, 0x00002000, 0x00002000, 0x00002000, 0x00002000,
        ],
    },
    R630JyObs {
        label: "5B2E0C",
        ea: 0x005B2E0C,
        vals: [
            0x00006000, 0x00006000, 0x00006000, 0x00006000, 0x00006000, 0x00006000, 0x00006000,
        ],
    },
    R630JyObs {
        label: "5B2E10",
        ea: 0x005B2E10,
        vals: [
            0x0000A000, 0x0000A000, 0x0000A000, 0x0000A000, 0x0000A000, 0x0000A000, 0x0000A000,
        ],
    },
    R630JyObs {
        label: "5B2E14",
        ea: 0x005B2E14,
        vals: [
            0x00000116, 0x00000116, 0x00000116, 0x00000116, 0x00000116, 0x00000116, 0x00000116,
        ],
    },
    R630JyObs {
        label: "5B2E18",
        ea: 0x005B2E18,
        vals: [
            0x00000114, 0x00000114, 0x00000114, 0x00000114, 0x00000114, 0x00000114, 0x00000114,
        ],
    },
    R630JyObs {
        label: "5B2E1C",
        ea: 0x005B2E1C,
        vals: [
            0x00000115, 0x00000115, 0x00000115, 0x00000115, 0x00000115, 0x00000115, 0x00000115,
        ],
    },
    R630JyObs {
        label: "5B2E20",
        ea: 0x005B2E20,
        vals: [
            0x00000117, 0x00000117, 0x00000117, 0x00000117, 0x00000117, 0x00000117, 0x00000117,
        ],
    },
    R630JyObs {
        label: "5B2E24",
        ea: 0x005B2E24,
        vals: [
            0x00000118, 0x00000118, 0x00000118, 0x00000118, 0x00000118, 0x00000118, 0x00000118,
        ],
    },
    R630JyObs {
        label: "689DEC",
        ea: 0x00689DEC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "689DF0",
        ea: 0x00689DF0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "689DF4",
        ea: 0x00689DF4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "7C3D0C",
        ea: 0x007C3D0C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "5CF098",
        ea: 0x005CF098,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "v13+470",
        ea: 0x00662208,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "v13+0A0C",
        ea: 0x006627A4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JyObs {
        label: "v13+0A14",
        ea: 0x006627AC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
];

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

/// x87 `_CHP` at 0x546C28 is a round-to-nearest-even `rint`.
pub fn r630jy_rint_i32(x: f32) -> i32 {
    x.round_ties_even() as i32
}

// ---------------------------------------------------------------------------
// sub_56F2D0 -- bit-reader / Huffman-ish scale step
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jy56Kind {
    Direct,
    Short9,
    Short6,
    Escape16,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jy56Step {
    pub kind: R630Jy56Kind,
    pub pre_shift: u32,
    pub lookup: u32,
    pub consume: u32,
}

pub const R630JY_56_STEP_TABLE: &[(u8, R630Jy56Step)] = &[
    (
        0,
        R630Jy56Step {
            kind: R630Jy56Kind::Direct,
            pre_shift: 0,
            lookup: 0,
            consume: 0,
        },
    ),
    (
        9,
        R630Jy56Step {
            kind: R630Jy56Kind::Direct,
            pre_shift: 0,
            lookup: 0,
            consume: 0,
        },
    ),
    (
        10,
        R630Jy56Step {
            kind: R630Jy56Kind::Short9,
            pre_shift: 9,
            lookup: 0x009EAEE8,
            consume: 9,
        },
    ),
    (
        15,
        R630Jy56Step {
            kind: R630Jy56Kind::Short9,
            pre_shift: 9,
            lookup: 0x009EAEE8,
            consume: 9,
        },
    ),
    (
        16,
        R630Jy56Step {
            kind: R630Jy56Kind::Short6,
            pre_shift: 6,
            lookup: 0x009EB2E8,
            consume: 6,
        },
    ),
    (
        31,
        R630Jy56Step {
            kind: R630Jy56Kind::Short6,
            pre_shift: 6,
            lookup: 0x009EB2E8,
            consume: 6,
        },
    ),
    (
        32,
        R630Jy56Step {
            kind: R630Jy56Kind::Escape16,
            pre_shift: 6,
            lookup: 0,
            consume: 16,
        },
    ),
    (
        47,
        R630Jy56Step {
            kind: R630Jy56Kind::Escape16,
            pre_shift: 6,
            lookup: 0,
            consume: 16,
        },
    ),
    (
        48,
        R630Jy56Step {
            kind: R630Jy56Kind::End,
            pre_shift: 0,
            lookup: 0,
            consume: 0,
        },
    ),
    (
        0x7F,
        R630Jy56Step {
            kind: R630Jy56Kind::End,
            pre_shift: 0,
            lookup: 0,
            consume: 0,
        },
    ),
    (
        0x80,
        R630Jy56Step {
            kind: R630Jy56Kind::Direct,
            pre_shift: 0,
            lookup: 0,
            consume: 0,
        },
    ),
    (
        0xFF,
        R630Jy56Step {
            kind: R630Jy56Kind::Direct,
            pre_shift: 0,
            lookup: 0,
            consume: 0,
        },
    ),
];

pub fn r630jy_56_step(op: u8) -> R630Jy56Step {
    let s = op as i8;
    let kind = if s <= 9 {
        R630Jy56Kind::Direct
    } else if s < 0x20 {
        if s >= 0x10 {
            R630Jy56Kind::Short6
        } else {
            R630Jy56Kind::Short9
        }
    } else if s >= 0x30 {
        R630Jy56Kind::End
    } else {
        R630Jy56Kind::Escape16
    };
    match kind {
        R630Jy56Kind::Direct => R630Jy56Step {
            kind,
            pre_shift: 0,
            lookup: 0,
            consume: 0,
        },
        R630Jy56Kind::Short9 => R630Jy56Step {
            kind,
            pre_shift: 9,
            lookup: 0x009EAEE8,
            consume: 9,
        },
        R630Jy56Kind::Short6 => R630Jy56Step {
            kind,
            pre_shift: 6,
            lookup: 0x009EB2E8,
            consume: 6,
        },
        R630Jy56Kind::Escape16 => R630Jy56Step {
            kind,
            pre_shift: 6,
            lookup: 0,
            consume: 16,
        },
        R630Jy56Kind::End => R630Jy56Step {
            kind,
            pre_shift: 0,
            lookup: 0,
            consume: 0,
        },
    }
}

/// Refill rule at every `if (v4 < 16)` site: `v3 |= word << (16 - v4); v4 += 16`.
pub fn r630jy_56_refill(bits: &mut u32, left: &mut i32, next_word: u16) -> bool {
    if *left < 16 {
        *bits |= u32::from(next_word) << (16 - *left);
        *left += 16;
        true
    } else {
        false
    }
}

pub struct R630Jy56RefillCase {
    pub bits: u32,
    pub left: i32,
    pub word: u16,
    pub out_bits: u32,
    pub out_left: i32,
    pub consumed: bool,
}

pub const R630JY_56_REFILL: &[R630Jy56RefillCase] = &[
    R630Jy56RefillCase {
        bits: 0,
        left: 0,
        word: 0x8000,
        out_bits: 0x8000_0000,
        out_left: 16,
        consumed: true,
    },
    R630Jy56RefillCase {
        bits: 1,
        left: 1,
        word: 0x8000,
        out_bits: 0x4000_0001,
        out_left: 17,
        consumed: true,
    },
    R630Jy56RefillCase {
        bits: 0x1234_5678,
        left: 20,
        word: 0xFFFF,
        out_bits: 0x1234_5678,
        out_left: 20,
        consumed: false,
    },
    R630Jy56RefillCase {
        bits: 0,
        left: 15,
        word: 0xFFFF,
        out_bits: 0x0001_FFFE,
        out_left: 31,
        consumed: true,
    },
];

/// `v11 = ((v7 >> 16) & 0x3F) + v6; v6 = v11 + 1`.
pub fn r630jy_56_next_index(index: u32, v7: u32) -> u32 {
    index.wrapping_add(1 + ((v7 >> 16) & 0x3F))
}

/// `*(int*)(&dword_9EA9E8 + off) * (v7 >> 22)` with the arithmetic shift from `sar eax,0x16`.
pub fn r630jy_56_scale(v7: u32, weight: i32) -> i32 {
    ((v7 as i32) >> 22).wrapping_mul(weight)
}

pub const R630JY_56_INDEX_CASES: &[(u32, u32, u32)] = &[
    (1, 0x0000_000F, 2),
    (5, 0x0025_000F, 0x2B),
    (63, 0x003F_000F, 127),
    (0, 0x0040_000F, 1),
];

pub const R630JY_56_SCALE_CASES: &[(u32, i32, i32)] = &[
    (0x0000_000F, 32768, 0),
    (0x0040_000F, 32768, 32768),
    (0x0080_000F, 32768, 65536),
    (0x8000_000F, 32768, -16777216),
];

// ---------------------------------------------------------------------------
// sub_575520 -- overlapped ring-buffer ReadFile / WriteFile pump
// ---------------------------------------------------------------------------

/// Reader: start = (pos + count) & 511; end = if start >= count { 512 } else { count }.
pub fn r630jy_575520_read_span(pos: u32, count: u32) -> (u32, u32) {
    let start = pos.wrapping_add(count) & 0x1FF;
    let end = if start >= count { 512 } else { count };
    (start, end - start)
}

/// Writer: n = if pos + len <= 512 { len } else { 512 - pos }.
pub fn r630jy_575520_write_span(pos: u32, len: u32) -> u32 {
    if pos + len <= 512 {
        len
    } else {
        512 - pos
    }
}

/// `if (GetLastError() == 0 || GetLastError() == 997) state = 1` (ERROR_IO_PENDING).
pub fn r630jy_575520_pending(err: u32) -> bool {
    err == 0 || err == 0x3E5
}

pub const R630JY_575520_READ_CASES: &[(u32, u32, u32, u32)] = &[
    (0, 512, 0, 512),
    (511, 512, 511, 1),
    (511, 1, 0, 1),
    (0, 1, 1, 511),
    (256, 256, 0, 256),
    (100, 100, 200, 312),
];

pub const R630JY_575520_WRITE_CASES: &[(u32, u32, u32)] = &[
    (0, 512, 512),
    (500, 12, 12),
    (511, 5, 1),
    (256, 256, 256),
    (100, 1, 1),
    (0, 0, 0),
];

pub const R630JY_575520_PENDING_CASES: &[(u32, bool)] = &[
    (0, true),
    (0x3E5, true),
    (5, false),
    (32, false),
    (0x3E4, false),
];

// ---------------------------------------------------------------------------
// sub_482470 -- 256-byte text-entry key handler
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jy482State {
    pub count: i32,
    pub max: i32,
    pub flag: bool,
    pub page: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jy482Effect {
    pub state: R630Jy482State,
    pub ret: u32,
    pub cleared: bool,
    pub page_helper: bool,
}

pub fn r630jy_482470_model(
    key: u16,
    page_count: i32,
    allowed: bool,
    before: R630Jy482State,
) -> R630Jy482Effect {
    let mut s = before;
    let mut ret = 0u32;
    let mut cleared = false;
    let mut helper = false;
    match key {
        8 => {
            if s.count > 0 {
                s.count -= 1;
            }
            s.flag = false;
        }
        13 => {
            ret = 1;
            s.flag = false;
        }
        27 => {
            ret = 3;
            s.flag = false;
        }
        0x4B00 => {
            s.page -= 1;
            if s.page < 0 {
                s.page = page_count - 1;
            }
            helper = true;
            s.flag = false;
        }
        0x4D00 => {
            s.page += 1;
            if s.page > page_count - 1 {
                s.page = 0;
            }
            helper = true;
            s.flag = false;
        }
        0x5300 => {
            cleared = true;
            s.count = 0;
            s.flag = false;
        }
        _ => {
            if s.max > s.count && allowed {
                if s.flag {
                    cleared = true;
                    s.count = 0;
                }
                s.count += 1;
            }
            s.flag = false;
        }
    }
    R630Jy482Effect {
        state: s,
        ret,
        cleared,
        page_helper: helper,
    }
}

pub struct R630Jy482Case {
    pub key: u16,
    pub page_count: i32,
    pub allowed: bool,
    pub before: R630Jy482State,
    pub after: R630Jy482State,
    pub ret: u32,
    pub cleared: bool,
    pub helper: bool,
}

const S482_0: R630Jy482State = R630Jy482State {
    count: 0,
    max: 0,
    flag: false,
    page: 0,
};

pub const R630JY_482470_CASES: &[R630Jy482Case] = &[
    R630Jy482Case {
        key: 13,
        page_count: 5,
        allowed: false,
        before: R630Jy482State {
            count: 2,
            max: 8,
            flag: true,
            page: 0,
        },
        after: R630Jy482State {
            count: 2,
            max: 8,
            flag: false,
            page: 0,
        },
        ret: 1,
        cleared: false,
        helper: false,
    },
    R630Jy482Case {
        key: 27,
        page_count: 5,
        allowed: false,
        before: R630Jy482State {
            count: 2,
            max: 8,
            flag: true,
            page: 0,
        },
        after: R630Jy482State {
            count: 2,
            max: 8,
            flag: false,
            page: 0,
        },
        ret: 3,
        cleared: false,
        helper: false,
    },
    R630Jy482Case {
        key: 8,
        page_count: 5,
        allowed: false,
        before: R630Jy482State {
            count: 3,
            max: 8,
            flag: false,
            page: 0,
        },
        after: R630Jy482State {
            count: 2,
            max: 8,
            flag: false,
            page: 0,
        },
        ret: 0,
        cleared: false,
        helper: false,
    },
    R630Jy482Case {
        key: 8,
        page_count: 5,
        allowed: true,
        before: S482_0,
        after: S482_0,
        ret: 0,
        cleared: false,
        helper: false,
    },
    R630Jy482Case {
        key: 0x4B00,
        page_count: 5,
        allowed: false,
        before: S482_0,
        after: R630Jy482State {
            count: 0,
            max: 0,
            flag: false,
            page: 4,
        },
        ret: 0,
        cleared: false,
        helper: true,
    },
    R630Jy482Case {
        key: 0x4B00,
        page_count: 5,
        allowed: false,
        before: R630Jy482State {
            count: 0,
            max: 0,
            flag: false,
            page: 2,
        },
        after: R630Jy482State {
            count: 0,
            max: 0,
            flag: false,
            page: 1,
        },
        ret: 0,
        cleared: false,
        helper: true,
    },
    R630Jy482Case {
        key: 0x4D00,
        page_count: 5,
        allowed: false,
        before: R630Jy482State {
            count: 0,
            max: 0,
            flag: false,
            page: 4,
        },
        after: S482_0,
        ret: 0,
        cleared: false,
        helper: true,
    },
    R630Jy482Case {
        key: 0x4D00,
        page_count: 5,
        allowed: false,
        before: R630Jy482State {
            count: 0,
            max: 0,
            flag: false,
            page: 1,
        },
        after: R630Jy482State {
            count: 0,
            max: 0,
            flag: false,
            page: 2,
        },
        ret: 0,
        cleared: false,
        helper: true,
    },
    R630Jy482Case {
        key: 0x5300,
        page_count: 5,
        allowed: false,
        before: R630Jy482State {
            count: 3,
            max: 8,
            flag: true,
            page: 2,
        },
        after: R630Jy482State {
            count: 0,
            max: 8,
            flag: false,
            page: 2,
        },
        ret: 0,
        cleared: true,
        helper: false,
    },
    R630Jy482Case {
        key: 65,
        page_count: 5,
        allowed: true,
        before: R630Jy482State {
            count: 0,
            max: 4,
            flag: false,
            page: 0,
        },
        after: R630Jy482State {
            count: 1,
            max: 4,
            flag: false,
            page: 0,
        },
        ret: 0,
        cleared: false,
        helper: false,
    },
    R630Jy482Case {
        key: 65,
        page_count: 5,
        allowed: true,
        before: R630Jy482State {
            count: 4,
            max: 4,
            flag: false,
            page: 0,
        },
        after: R630Jy482State {
            count: 4,
            max: 4,
            flag: false,
            page: 0,
        },
        ret: 0,
        cleared: false,
        helper: false,
    },
    R630Jy482Case {
        key: 65,
        page_count: 5,
        allowed: false,
        before: R630Jy482State {
            count: 1,
            max: 4,
            flag: true,
            page: 0,
        },
        after: R630Jy482State {
            count: 1,
            max: 4,
            flag: false,
            page: 0,
        },
        ret: 0,
        cleared: false,
        helper: false,
    },
    R630Jy482Case {
        key: 65,
        page_count: 5,
        allowed: true,
        before: R630Jy482State {
            count: 2,
            max: 4,
            flag: true,
            page: 0,
        },
        after: R630Jy482State {
            count: 1,
            max: 4,
            flag: false,
            page: 0,
        },
        ret: 0,
        cleared: true,
        helper: false,
    },
    R630Jy482Case {
        key: 0x1B,
        page_count: 5,
        allowed: false,
        before: S482_0,
        after: S482_0,
        ret: 3,
        cleared: false,
        helper: false,
    },
];

// ---------------------------------------------------------------------------
// sub_4E1510 / sub_4E16D0 -- option-bit packet construction (same shape, words differ)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jy4eRule {
    pub mask: u16,
    pub dword_req: bool,
    pub writes: &'static [(usize, u32)],
}

pub const R630JY_4E_DWORD_WRITES: &[(usize, u32)] = &[
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 0x017F_0001),
    (3, 0x0180_FF01),
];

pub const R630JY_4E1510_RULES: &[R630Jy4eRule] = &[
    R630Jy4eRule {
        mask: 0,
        dword_req: true,
        writes: R630JY_4E_DWORD_WRITES,
    },
    R630Jy4eRule {
        mask: 0x0001,
        dword_req: false,
        writes: &[(4, 2)],
    },
    R630Jy4eRule {
        mask: 0x0002,
        dword_req: false,
        writes: &[(7, 0x102)],
    },
    R630Jy4eRule {
        mask: 0x000C,
        dword_req: false,
        writes: &[(5, 0x202), (6, 0x302)],
    },
    R630Jy4eRule {
        mask: 0x0010,
        dword_req: false,
        writes: &[(8, 0x402)],
    },
    R630Jy4eRule {
        mask: 0x0080,
        dword_req: false,
        writes: &[(10, 0x702)],
    },
    R630Jy4eRule {
        mask: 0x0100,
        dword_req: false,
        writes: &[(11, 0x802)],
    },
    R630Jy4eRule {
        mask: 0x0200,
        dword_req: false,
        writes: &[(12, 0x902)],
    },
];

pub const R630JY_4E16D0_RULES: &[R630Jy4eRule] = &[
    R630Jy4eRule {
        mask: 0,
        dword_req: true,
        writes: R630JY_4E_DWORD_WRITES,
    },
    R630Jy4eRule {
        mask: 0x0001,
        dword_req: false,
        writes: &[(4, 2)],
    },
    R630Jy4eRule {
        mask: 0x0002,
        dword_req: false,
        writes: &[(7, 0x102)],
    },
    R630Jy4eRule {
        mask: 0x000C,
        dword_req: false,
        writes: &[(5, 0x202), (6, 0x302)],
    },
    R630Jy4eRule {
        mask: 0x0010,
        dword_req: false,
        writes: &[(8, 0x402)],
    },
    R630Jy4eRule {
        mask: 0x0020,
        dword_req: false,
        writes: &[(10, 0x502)],
    },
    R630Jy4eRule {
        mask: 0x0040,
        dword_req: false,
        writes: &[(11, 0x602)],
    },
    R630Jy4eRule {
        mask: 0x0080,
        dword_req: false,
        writes: &[(12, 0x702)],
    },
];

pub fn r630jy_4e_packet(
    flags: u16,
    dword: u32,
    base: u32,
    rules: &[R630Jy4eRule],
) -> [Option<u32>; 19] {
    let mut out = [None; 19];
    for r in rules {
        let hit = if r.dword_req {
            dword != 0
        } else {
            (flags & r.mask) == r.mask
        };
        if hit {
            for &(slot, add) in r.writes {
                out[slot] = Some(base.wrapping_add(add));
            }
        }
    }
    out
}

pub fn r630jy_4e_writes(
    flags: u16,
    dword: u32,
    base: u32,
    rules: &[R630Jy4eRule],
) -> Vec<(usize, u32)> {
    let mut v: Vec<(usize, u32)> = r630jy_4e_packet(flags, dword, base, rules)
        .iter()
        .enumerate()
        .filter_map(|(i, x)| x.map(|w| (i, w)))
        .collect();
    v.sort_unstable_by_key(|p| p.0);
    v
}

pub const R630JY_4E_FF_15: &[(usize, u32)] = &[
    (0, 0x80FF01),
    (1, 0x7F0001),
    (2, 0x017F0001),
    (3, 0x0180FF01),
    (4, 2),
    (5, 0x202),
    (6, 0x302),
    (7, 0x102),
    (8, 0x402),
    (10, 0x702),
    (11, 0x802),
    (12, 0x902),
];

pub const R630JY_4E_FF_16: &[(usize, u32)] = &[
    (0, 0x80FF01),
    (1, 0x7F0001),
    (2, 0x017F0001),
    (3, 0x0180FF01),
    (4, 2),
    (5, 0x202),
    (6, 0x302),
    (7, 0x102),
    (8, 0x402),
    (10, 0x502),
    (11, 0x602),
    (12, 0x702),
];

pub struct R630Jy4eCase {
    pub flags: u16,
    pub dword: u32,
    pub base: u32,
    pub out15: &'static [(usize, u32)],
    pub out16: &'static [(usize, u32)],
}

pub const R630JY_4E_CASES: &[R630Jy4eCase] = &[
    R630Jy4eCase {
        flags: 0,
        dword: 0,
        base: 0,
        out15: &[],
        out16: &[],
    },
    R630Jy4eCase {
        flags: 0x0001,
        dword: 0,
        base: 0,
        out15: &[(4, 2)],
        out16: &[(4, 2)],
    },
    R630Jy4eCase {
        flags: 0x0002,
        dword: 0,
        base: 0,
        out15: &[(7, 0x102)],
        out16: &[(7, 0x102)],
    },
    R630Jy4eCase {
        flags: 0x0004,
        dword: 0,
        base: 0,
        out15: &[],
        out16: &[],
    },
    R630Jy4eCase {
        flags: 0x000C,
        dword: 0,
        base: 0,
        out15: &[(5, 0x202), (6, 0x302)],
        out16: &[(5, 0x202), (6, 0x302)],
    },
    R630Jy4eCase {
        flags: 0x0010,
        dword: 0,
        base: 0,
        out15: &[(8, 0x402)],
        out16: &[(8, 0x402)],
    },
    R630Jy4eCase {
        flags: 0x0020,
        dword: 0,
        base: 0,
        out15: &[],
        out16: &[(10, 0x502)],
    },
    R630Jy4eCase {
        flags: 0x0040,
        dword: 0,
        base: 0,
        out15: &[],
        out16: &[(11, 0x602)],
    },
    R630Jy4eCase {
        flags: 0x0080,
        dword: 0,
        base: 0,
        out15: &[(10, 0x702)],
        out16: &[(12, 0x702)],
    },
    R630Jy4eCase {
        flags: 0x0100,
        dword: 0,
        base: 0,
        out15: &[(11, 0x802)],
        out16: &[],
    },
    R630Jy4eCase {
        flags: 0x0200,
        dword: 0,
        base: 0,
        out15: &[(12, 0x902)],
        out16: &[],
    },
    R630Jy4eCase {
        flags: 0x0001,
        dword: 0,
        base: 0x1000_0000,
        out15: &[(4, 0x1000_0002)],
        out16: &[(4, 0x1000_0002)],
    },
    R630Jy4eCase {
        flags: 0,
        dword: 0x3F,
        base: 0,
        out15: &[
            (0, 0x80FF01),
            (1, 0x7F0001),
            (2, 0x017F0001),
            (3, 0x0180FF01),
        ],
        out16: &[
            (0, 0x80FF01),
            (1, 0x7F0001),
            (2, 0x017F0001),
            (3, 0x0180FF01),
        ],
    },
    R630Jy4eCase {
        flags: 0xFFFF,
        dword: 0x3F,
        base: 0,
        out15: R630JY_4E_FF_15,
        out16: R630JY_4E_FF_16,
    },
];

// ---------------------------------------------------------------------------
// sub_441840 -- per-player state transition (v14) + delayed 24-dispatch
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jy441In {
    pub active: u32,
    pub fallback: u32,
    pub v13_byte6: u8,
    pub v13_2580: u32,
    pub v13_2572: u32,
    pub v13_1136: u32,
    pub flag_853b24: u32,
    pub sum_match: bool,
    pub active_first: u32,
    pub fallback_first: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jy441Out {
    pub v14: u32,
    pub set_ptr: bool,
    pub finish: bool,
    pub v16: u32,
}

pub fn r630jy_441840_model(i: &R630Jy441In) -> R630Jy441Out {
    let v15 = if i.active != 0 { i.active_first } else { 0 };
    let mut v14 = 0u32;
    let mut set_ptr = false;
    if i.v13_byte6 != 0 {
        if i.flag_853b24 != 0 {
            v14 = 23;
        } else if i.v13_2580 != 0 {
            v14 = 21;
            set_ptr = true;
        } else if i.v13_2572 != 0 {
            v14 = 7;
        } else if i.v13_1136 != 0 && i.sum_match {
            v14 = 24;
        }
    } else if v15 == 31 {
        v14 = if i.flag_853b24 != 0 { 23 } else { 31 };
    }
    let finish = v15 == 24 && v14 == 0;
    let v16 = if finish { i.fallback_first } else { 0 };
    R630Jy441Out {
        v14,
        set_ptr,
        finish,
        v16,
    }
}

pub const R630JY_441_CASES: &[R630Jy441Case] = &[
    R630Jy441Case {
        name: "pairfinal_idle",
        v13_byte6: 1,
        v13_2580: 0,
        v13_2572: 0,
        v13_1136: 0,
        flag: 0,
        sum_match: true,
        active: 0,
        active_first: 0,
        fallback_first: 0,
        v14: 0,
        set_ptr: false,
        finish: false,
        v16: 0,
    },
    R630Jy441Case {
        name: "pause_flag",
        v13_byte6: 1,
        v13_2580: 0,
        v13_2572: 0,
        v13_1136: 0,
        flag: 1,
        sum_match: true,
        active: 0x65F1D0,
        active_first: 23,
        fallback_first: 2,
        v14: 23,
        set_ptr: false,
        finish: false,
        v16: 0,
    },
    R630Jy441Case {
        name: "needs_ptr",
        v13_byte6: 1,
        v13_2580: 9,
        v13_2572: 0,
        v13_1136: 0,
        flag: 0,
        sum_match: false,
        active: 0,
        active_first: 0,
        fallback_first: 0,
        v14: 21,
        set_ptr: true,
        finish: false,
        v16: 0,
    },
    R630Jy441Case {
        name: "needs_7",
        v13_byte6: 1,
        v13_2580: 0,
        v13_2572: 4,
        v13_1136: 0,
        flag: 0,
        sum_match: false,
        active: 0,
        active_first: 0,
        fallback_first: 0,
        v14: 7,
        set_ptr: false,
        finish: false,
        v16: 0,
    },
    R630Jy441Case {
        name: "needs_24_sum",
        v13_byte6: 1,
        v13_2580: 0,
        v13_2572: 0,
        v13_1136: 1,
        flag: 0,
        sum_match: true,
        active: 0,
        active_first: 30,
        fallback_first: 0,
        v14: 24,
        set_ptr: false,
        finish: false,
        v16: 0,
    },
    R630Jy441Case {
        name: "sum_mismatch",
        v13_byte6: 1,
        v13_2580: 0,
        v13_2572: 0,
        v13_1136: 1,
        flag: 0,
        sum_match: false,
        active: 0,
        active_first: 0,
        fallback_first: 0,
        v14: 0,
        set_ptr: false,
        finish: false,
        v16: 0,
    },
    R630Jy441Case {
        name: "noflag_31",
        v13_byte6: 0,
        v13_2580: 0,
        v13_2572: 0,
        v13_1136: 0,
        flag: 0,
        sum_match: true,
        active: 0x1000,
        active_first: 31,
        fallback_first: 0,
        v14: 31,
        set_ptr: false,
        finish: false,
        v16: 0,
    },
    R630Jy441Case {
        name: "flag_31",
        v13_byte6: 0,
        v13_2580: 0,
        v13_2572: 0,
        v13_1136: 0,
        flag: 1,
        sum_match: true,
        active: 0x1000,
        active_first: 31,
        fallback_first: 0,
        v14: 23,
        set_ptr: false,
        finish: false,
        v16: 0,
    },
    R630Jy441Case {
        name: "delayed_24",
        v13_byte6: 0,
        v13_2580: 0,
        v13_2572: 0,
        v13_1136: 0,
        flag: 0,
        sum_match: true,
        active: 0x1000,
        active_first: 24,
        fallback_first: 0x65B030,
        v14: 0,
        set_ptr: false,
        finish: true,
        v16: 0x65B030,
    },
    R630Jy441Case {
        name: "idle_other",
        v13_byte6: 0,
        v13_2580: 0,
        v13_2572: 0,
        v13_1136: 0,
        flag: 0,
        sum_match: true,
        active: 0x1000,
        active_first: 7,
        fallback_first: 0,
        v14: 0,
        set_ptr: false,
        finish: false,
        v16: 0,
    },
    R630Jy441Case {
        name: "flag_wins",
        v13_byte6: 1,
        v13_2580: 9,
        v13_2572: 4,
        v13_1136: 1,
        flag: 1,
        sum_match: true,
        active: 0,
        active_first: 0,
        fallback_first: 0,
        v14: 23,
        set_ptr: false,
        finish: false,
        v16: 0,
    },
];

pub struct R630Jy441Case {
    pub name: &'static str,
    pub v13_byte6: u8,
    pub v13_2580: u32,
    pub v13_2572: u32,
    pub v13_1136: u32,
    pub flag: u32,
    pub sum_match: bool,
    pub active: u32,
    pub active_first: u32,
    pub fallback_first: u32,
    pub v14: u32,
    pub set_ptr: bool,
    pub finish: bool,
    pub v16: u32,
}

// ---------------------------------------------------------------------------
// sub_531730 -- alpha-scaled ARGB8888 -> RGB565 resample
// ---------------------------------------------------------------------------

pub fn r630jy_531730_pixel(pixel: u32) -> (u16, bool) {
    if pixel == 0xFF00_F800 || pixel == 0xFF00_FB00 {
        return (0, true);
    }
    let a = (pixel >> 24) & 0xFF;
    let r = (a * (pixel & 0xFF_0000)) >> 27;
    let g = (a * (pixel & 0xFF00)) >> 18;
    let b = (a * (pixel & 0xFF)) >> 11;
    (((r as u16) << 11) | ((g as u16) << 5) | b as u16, false)
}

pub fn r630jy_531730_coord(i: u32, src: u32, dst: u32) -> i32 {
    let step = src as f32 / dst as f32;
    r630jy_rint_i32((i as f32) * step)
}

pub const R630JY_531730_PIXELS: &[(u32, u16, bool)] = &[
    (0xFFFF_FFFF, 0xFFFF, false),
    (0xFF00_0000, 0x0000, false),
    (0xFFFF_0000, 0xF800, false),
    (0xFF00_FF00, 0x07E0, false),
    (0xFF00_00FF, 0x001F, false),
    (0xFF80_8080, 0x7BEF, false),
    (0x80FF_FFFF, 0x7BEF, false),
    (0xFF00_F800, 0x0000, true),
    (0xFF00_FB00, 0x0000, true),
    (0x0000_0000, 0x0000, false),
];

pub const R630JY_531730_COORDS: &[(u32, u32, u32, i32)] = &[
    (0, 3, 6, 0),
    (1, 3, 6, 0),
    (2, 3, 6, 1),
    (3, 3, 6, 2),
    (4, 3, 6, 2),
    (5, 3, 6, 2),
    (6, 3, 6, 3),
    (1, 4, 4, 1),
    (2, 5, 5, 2),
    (1, 1, 3, 0),
    (2, 1, 3, 1),
    (1, 3, 5, 1),
];

// ---------------------------------------------------------------------------
// sub_516570 -- match session handshake / copy setup driver
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jy516Outcome {
    pub tag: &'static str,
    pub ret_code: u32,
    pub cleanup: &'static [u32],
}

pub const R630JY_516570_OUTCOMES: &[R630Jy516Outcome] = &[
    R630Jy516Outcome {
        tag: "startup_wait_abort",
        ret_code: 0,
        cleanup: &[0x517980],
    },
    R630Jy516Outcome {
        tag: "connect_wait_abort",
        ret_code: 0,
        cleanup: &[0x517980],
    },
    R630Jy516Outcome {
        tag: "main_retry",
        ret_code: 5,
        cleanup: &[0x517980, 0x547C8C],
    },
    R630Jy516Outcome {
        tag: "main_done",
        ret_code: 0,
        cleanup: &[0x517980, 0x517680],
    },
    R630Jy516Outcome {
        tag: "main_finish",
        ret_code: 0,
        cleanup: &[0x517360, 0x517980],
    },
];

pub fn r630jy_516570_ret(tag: &str) -> u32 {
    R630JY_516570_OUTCOMES
        .iter()
        .find(|o| o.tag == tag)
        .map(|o| o.ret_code)
        .unwrap_or(0xFFFF_FFFF)
}

/// Happy path (517450()!=0, 517470(4)==0, 853568==0, 517890(&v17)!=0 on first probe).
pub const R630JY_516570_MAIN_PATH: &[u32] = &[
    0x516BC0, 0x530080, 0x545E80, 0x517920, 0x517450, 0x517470, 0x517360, 0x517470, 0x517890,
    0x517360, 0x517980,
];

pub const R630JY_516570_MAIN_ARGS: &[(u32, u32, u32, u32)] = &[
    (0x530080, 0x2A, 0, 0),
    (0x517920, 1, 0, 0),
    (0x517470, 4, 0, 0),
    (0x517360, 0x0D, 0x0085_356C, 0x0051_7A70),
    (0x517360, 0x0F, 0, 0),
];

// ---------------------------------------------------------------------------
// sub_445C30 -- race participant callback registration loop
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jy445Op {
    /// 0 = always, 1 = only when *(u8*)(entry+0x1F8) & 1, 2 = only when 4C14E0(entry)!=0.
    pub kind: u8,
    /// 0x5193E0 (register) or 0x445350 (per-entry finish).
    pub op: u32,
    /// 0 = logical 853B94, 1 = logical 853B90.
    pub logical: u8,
    pub value: u32,
    pub literal: bool,
}

pub const R630JY_445C30_PLAN: &[R630Jy445Op] = &[
    R630Jy445Op {
        kind: 0,
        op: 0x5193E0,
        logical: 0,
        value: 0x580,
        literal: false,
    },
    R630Jy445Op {
        kind: 0,
        op: 0x5193E0,
        logical: 0,
        value: 0x448520,
        literal: true,
    },
    R630Jy445Op {
        kind: 1,
        op: 0x5193E0,
        logical: 1,
        value: 0x58C,
        literal: false,
    },
    R630Jy445Op {
        kind: 0,
        op: 0x5193E0,
        logical: 0,
        value: 0x590,
        literal: false,
    },
    R630Jy445Op {
        kind: 0,
        op: 0x5193E0,
        logical: 0,
        value: 0x594,
        literal: false,
    },
    R630Jy445Op {
        kind: 0,
        op: 0x5193E0,
        logical: 1,
        value: 0x598,
        literal: false,
    },
    R630Jy445Op {
        kind: 0,
        op: 0x5193E0,
        logical: 0,
        value: 0x5A0,
        literal: false,
    },
    R630Jy445Op {
        kind: 0,
        op: 0x5193E0,
        logical: 0,
        value: 0x5A4,
        literal: false,
    },
    R630Jy445Op {
        kind: 2,
        op: 0x5193E0,
        logical: 0,
        value: 0x4C1570,
        literal: true,
    },
    R630Jy445Op {
        kind: 0,
        op: 0x5193E0,
        logical: 1,
        value: 0x59C,
        literal: false,
    },
    R630Jy445Op {
        kind: 0,
        op: 0x445350,
        logical: 0,
        value: 0,
        literal: false,
    },
];

pub fn r630jy_445c30_plan(flag1: bool, has_4c14e0: bool) -> Vec<(u32, u8, u32)> {
    let mut out = Vec::new();
    for op in R630JY_445C30_PLAN {
        if (op.kind == 1 && !flag1) || (op.kind == 2 && !has_4c14e0) {
            continue;
        }
        out.push((op.op, op.logical, op.value));
    }
    out
}

// ---------------------------------------------------------------------------
// sub_415970 -- lap/time banner call sequence
// ---------------------------------------------------------------------------

/// v7 = 5CCDFC + 25 (mode 0) or + 17 (mode 1); other modes leave the slot unset.
pub fn r630jy_415970_gap(mode: u32, base: u32) -> Option<u32> {
    match mode {
        0 => Some(base.wrapping_add(25)),
        1 => Some(base.wrapping_add(17)),
        _ => None,
    }
}

/// who: 0 = a1, 1 = a2, 2 = 41D060+413F90(a1), 3 = 413330(0,1,a1).
pub fn r630jy_415970_plan(
    probe_4132e0: bool,
    a1_6c8: u32,
    a2_6c8: u32,
    base: u32,
    gap: u32,
) -> Vec<(u8, u32)> {
    let mut v = if probe_4132e0 {
        vec![
            (1u8, a2_6c8.wrapping_add(gap)),
            (0u8, 34),
            (2u8, 0),
            (3u8, 0),
            (0u8, a1_6c8.wrapping_add(gap)),
            (0u8, 33),
        ]
    } else {
        vec![
            (0u8, a1_6c8.wrapping_add(gap)),
            (0u8, a2_6c8.wrapping_add(108).wrapping_add(base)),
            (0u8, 34),
            (2u8, 0),
            (3u8, 0),
            (1u8, a1_6c8.wrapping_add(gap)),
            (1u8, 33),
            (1u8, 116),
        ]
    };
    v.shrink_to_fit();
    v
}

pub const R630JY_415970_TRUE_CASE: &[(u8, u32)] =
    &[(1, 45), (0, 34), (2, 0), (3, 0), (0, 35), (0, 33)];

pub const R630JY_415970_FALSE_CASE: &[(u8, u32)] = &[
    (0, 35),
    (0, 128),
    (0, 34),
    (2, 0),
    (3, 0),
    (1, 35),
    (1, 33),
    (1, 116),
];

// ---------------------------------------------------------------------------
// sub_470AC0 -- audio self-test text / retry state machine
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jy470Action {
    Idle,
    Fire { arg: u32, word: u32, count: u32 },
    Finish { clear_df0: bool },
}

pub const R630JY_470_MODE2_ARG: [u32; 4] = [0x0000, 0x2000, 0x6000, 0xA000];
pub const R630JY_470_MODE2_WORD: [u32; 4] = [0x114, 0x115, 0x117, 0x118];

pub fn r630jy_470ac0_step(enabled: bool, probe: bool, mode: u32, count: u32) -> R630Jy470Action {
    if !enabled || !probe {
        return R630Jy470Action::Idle;
    }
    match mode {
        0 => {
            let c = count + 1;
            if c < 2 {
                R630Jy470Action::Fire {
                    arg: 0x3FFF,
                    word: 0x26E,
                    count: c,
                }
            } else {
                R630Jy470Action::Finish { clear_df0: false }
            }
        }
        1 => R630Jy470Action::Finish { clear_df0: true },
        2 => {
            let c = count + 1;
            if c < 5 {
                R630Jy470Action::Fire {
                    arg: R630JY_470_MODE2_ARG[(c - 1) as usize],
                    word: R630JY_470_MODE2_WORD[(c - 1) as usize],
                    count: c,
                }
            } else {
                R630Jy470Action::Finish { clear_df0: false }
            }
        }
        _ => R630Jy470Action::Idle,
    }
}

pub const R630JY_470_CASES: &[(bool, bool, u32, u32, R630Jy470Action)] = &[
    (false, true, 0, 0, R630Jy470Action::Idle),
    (true, false, 0, 0, R630Jy470Action::Idle),
    (
        true,
        true,
        0,
        0,
        R630Jy470Action::Fire {
            arg: 0x3FFF,
            word: 0x26E,
            count: 1,
        },
    ),
    (
        true,
        true,
        0,
        1,
        R630Jy470Action::Finish { clear_df0: false },
    ),
    (
        true,
        true,
        1,
        0,
        R630Jy470Action::Finish { clear_df0: true },
    ),
    (
        true,
        true,
        1,
        5,
        R630Jy470Action::Finish { clear_df0: true },
    ),
    (
        true,
        true,
        2,
        0,
        R630Jy470Action::Fire {
            arg: 0x0000,
            word: 0x114,
            count: 1,
        },
    ),
    (
        true,
        true,
        2,
        1,
        R630Jy470Action::Fire {
            arg: 0x2000,
            word: 0x115,
            count: 2,
        },
    ),
    (
        true,
        true,
        2,
        2,
        R630Jy470Action::Fire {
            arg: 0x6000,
            word: 0x117,
            count: 3,
        },
    ),
    (
        true,
        true,
        2,
        3,
        R630Jy470Action::Fire {
            arg: 0xA000,
            word: 0x118,
            count: 4,
        },
    ),
    (
        true,
        true,
        2,
        4,
        R630Jy470Action::Finish { clear_df0: false },
    ),
    (true, true, 3, 0, R630Jy470Action::Idle),
    (true, true, 7, 0, R630Jy470Action::Idle),
];

pub const R630JY_470_TITLE: &str = "audiotestText";

// ---------------------------------------------------------------------------
// sub_4BA7A0 -- slider value step (0x4B00/0x4D00/13 keys)
// ---------------------------------------------------------------------------

pub fn r630jy_4ba7a0_step(
    step_bits: u32,
    fallback_bits: u32,
    start_bits: u32,
    locked: bool,
    mode: i32,
    key: u16,
) -> (u32, u32) {
    let x = f32::from_bits(step_bits);
    let v2 = if x > 0.0 && step_bits <= 0x3F80_0000 {
        x
    } else {
        f32::from_bits(fallback_bits)
    };
    let mut v = f32::from_bits(start_bits);
    let mut ret = 0u32;
    if !locked {
        match key {
            0x4B00 => {
                v -= v2;
                if v < 0.0 {
                    v = 0.0;
                }
                ret = 2;
            }
            0x4D00 => {
                v += v2;
                if v > 1.0 {
                    v = 1.0;
                }
                ret = 2;
            }
            13 => match mode {
                3 => {
                    v -= v2;
                    if v < 0.0 {
                        v = 0.0;
                    }
                    ret = 2;
                }
                4 => {
                    v += v2;
                    if v > 1.0 {
                        v = 1.0;
                    }
                    ret = 2;
                }
                _ => {}
            },
            _ => {}
        }
    }
    (v.to_bits(), ret)
}

pub struct R630Jy4baCase {
    pub step_bits: u32,
    pub fallback_bits: u32,
    pub start_bits: u32,
    pub locked: bool,
    pub mode: i32,
    pub key: u16,
    pub end_bits: u32,
    pub ret: u32,
}

const F25: u32 = 0x3E80_0000; // 0.25
const F50: u32 = 0x3F00_0000; // 0.5
const F75: u32 = 0x3F40_0000; // 0.75
const F100: u32 = 0x3F80_0000; // 1.0
const F150: u32 = 0x3FC0_0000; // 1.5

pub const R630JY_4BA7A0_CASES: &[R630Jy4baCase] = &[
    R630Jy4baCase {
        step_bits: F25,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 0,
        key: 0x4B00,
        end_bits: F25,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: F25,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 0,
        key: 0x4D00,
        end_bits: F75,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: F25,
        fallback_bits: F50,
        start_bits: F25,
        locked: false,
        mode: 0,
        key: 0x4B00,
        end_bits: 0,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: F25,
        fallback_bits: F50,
        start_bits: F75,
        locked: false,
        mode: 0,
        key: 0x4D00,
        end_bits: F100,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: F25,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 3,
        key: 13,
        end_bits: F25,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: F25,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 4,
        key: 13,
        end_bits: F75,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: F25,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 2,
        key: 13,
        end_bits: F50,
        ret: 0,
    },
    R630Jy4baCase {
        step_bits: F25,
        fallback_bits: F50,
        start_bits: F50,
        locked: true,
        mode: 0,
        key: 0x4B00,
        end_bits: F50,
        ret: 0,
    },
    R630Jy4baCase {
        step_bits: F25,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 0,
        key: 0x20,
        end_bits: F50,
        ret: 0,
    },
    R630Jy4baCase {
        step_bits: 0,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 0,
        key: 0x4B00,
        end_bits: 0,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: 0,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 0,
        key: 0x4D00,
        end_bits: F100,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: F150,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 0,
        key: 0x4B00,
        end_bits: 0,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: 0x8000_0000,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 0,
        key: 0x4D00,
        end_bits: F100,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: 0x7FC0_0000,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 0,
        key: 0x4B00,
        end_bits: 0,
        ret: 2,
    },
    R630Jy4baCase {
        step_bits: F100,
        fallback_bits: F50,
        start_bits: F50,
        locked: false,
        mode: 0,
        key: 0x4D00,
        end_bits: F100,
        ret: 2,
    },
];

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R630JY_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    #[test]
    fn r630jy_code_pins_total() {
        assert_eq!(R630JY_FUNCS.len(), 12);
        let mut total = 0u32;
        let mut shas = std::collections::BTreeSet::new();
        for f in R630JY_FUNCS.iter() {
            assert!(f.size >= 432 && f.size <= 446);
            assert!(f.test.starts_with("r630jy_"));
            assert_eq!(f.sha256.len(), 64);
            assert!(shas.insert(f.sha256));
            assert_ne!(f.fnv64, 0);
            total += u32::from(f.size);
        }
        assert_eq!(total, R630JY_TOTAL_BYTES);
        assert_eq!(R630JY_TOTAL_BYTES, 5258);
        let sizes: Vec<u16> = R630JY_FUNCS.iter().map(|f| f.size).collect();
        assert_eq!(
            sizes,
            vec![432, 432, 433, 436, 436, 437, 438, 440, 441, 442, 445, 446]
        );
        assert_eq!(
            R630JY_FUNCS[0].sha256,
            "a0290d85563cb965ad5c679c9a4546fb3672bf411c616465941507c68ee02371"
        );
        assert_eq!(R630JY_FUNCS[0].fnv64, 0x7340_E443_7C87_B393);
        assert_eq!(
            R630JY_FUNCS[11].sha256,
            "db4eb2ae094a2de93809488f5359d5e5310f5f45ac5095716bf2a8cbfd23cca1"
        );
        assert_eq!(R630JY_FUNCS[11].fnv64, 0xF267_F0C4_4513_DCF0);
        assert_eq!(R630JY_DUMPS.len(), 7);
        // every observation label must be unique
        let mut labels = std::collections::BTreeSet::new();
        for o in R630JY_U32_OBS {
            assert!(labels.insert(o.label), "dup obs {}", o.label);
            assert_eq!(o.vals.len(), 7);
        }
    }

    #[test]
    fn r630jy_56f2d0_bit_reader() {
        assert_eq!(obs("9EA9E8"), [32768; 7]);
        assert_eq!(obs("9EC2F4"), [17, 26, 21, 30, 30, 18, 20]);
        assert_eq!(obs("9EB6E8"), [15; 7]);
        assert_eq!(obs("9EB2E8"), [0; 7]);
        assert_eq!(obs("9EAEE8"), [0; 7]);
        assert_eq!(obs("5C74AC"), [0; 7]);
        assert_eq!(
            obs("9EC2F8"),
            [0x062A4790, 0x03914B1E, 0x039C3C50, 0x039348C6, 0x039148C6, 0x03909B56, 0x0388F356]
        );
        assert_eq!(
            obs("9EC2EC"),
            [0, 0x105340, 0, 0x10534, 0x10534, 0x10534000, 0x0414D000]
        );
        assert_eq!(f32::from_bits(0), 0.0);
        for &(op, want) in R630JY_56_STEP_TABLE {
            assert_eq!(r630jy_56_step(op), want, "op {:#x}", op);
        }
        for c in R630JY_56_REFILL {
            let mut bits = c.bits;
            let mut left = c.left;
            let did = r630jy_56_refill(&mut bits, &mut left, c.word);
            assert_eq!((bits, left, did), (c.out_bits, c.out_left, c.consumed));
        }
        for &(idx, v7, want) in R630JY_56_INDEX_CASES {
            assert_eq!(r630jy_56_next_index(idx, v7), want);
        }
        for &(v7, w, want) in R630JY_56_SCALE_CASES {
            assert_eq!(r630jy_56_scale(v7, w), want);
        }
        // the 7 dumped bit counters are the pre-subtract-8 values: 17..30 -> v4 9..22.
        assert!(obs("9EC2F4").iter().all(|&b| (17..=30).contains(&b)));
    }

    #[test]
    fn r630jy_575520_ring_io() {
        assert_eq!(obs("5C79B0"), [0; 7]);
        assert_eq!(
            obs("58F4F0"),
            [0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x77B800C0, 0x77B800C0]
        );
        assert_eq!(
            obs("58F5FC"),
            [0x761A3730, 0x761A3730, 0x761A3730, 0x761A3730, 0x761A3730, 0x76733730, 0x76733730]
        );
        assert_eq!(
            obs("58F694"),
            [0x761A3820, 0x761A3820, 0x761A3820, 0x761A3820, 0x761A3820, 0x76733820, 0x76733820]
        );
        assert_eq!(
            obs("58F570"),
            [0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7672E2B0, 0x7672E2B0]
        );
        assert_eq!(
            obs("58F5D0"),
            [0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x77B7E8C0, 0x77B7E8C0]
        );
        for &(pos, count, start, n) in R630JY_575520_READ_CASES {
            assert_eq!(
                r630jy_575520_read_span(pos, count),
                (start, n),
                "read {}/{}",
                pos,
                count
            );
        }
        for &(pos, len, n) in R630JY_575520_WRITE_CASES {
            assert_eq!(
                r630jy_575520_write_span(pos, len),
                n,
                "write {}/{}",
                pos,
                len
            );
        }
        for &(err, pending) in R630JY_575520_PENDING_CASES {
            assert_eq!(r630jy_575520_pending(err), pending, "err {}", err);
        }
    }

    #[test]
    fn r630jy_482470_key_dispatch() {
        assert_eq!(obs("726CF0"), [5; 7]);
        assert_eq!(obs("5B7618"), [1; 7]);
        assert_eq!(obs("726D0C"), [0; 7]);
        assert_eq!(obs("726D10"), [0; 7]);
        assert_eq!(obs("5B7614"), [0; 7]);
        assert_eq!(obs("726BF8"), [0; 7]);
        for c in R630JY_482470_CASES {
            let got = r630jy_482470_model(c.key, c.page_count, c.allowed, c.before);
            assert_eq!(got.state, c.after, "key {:#x}", c.key);
            assert_eq!(got.ret, c.ret, "key {:#x}", c.key);
            assert_eq!(got.cleared, c.cleared, "key {:#x}", c.key);
            assert_eq!(got.page_helper, c.helper, "key {:#x}", c.key);
        }
    }

    #[test]
    fn r630jy_4e1510_packet_flags() {
        assert_eq!(obs("7C3EC0"), [0xFFFF; 7]);
        assert_eq!(obs("7C3EC8"), [0x3F; 7]);
        assert_eq!(obs("7C3EC0+136"), [0; 7]);
        assert_eq!(obs("7C3EC8+136"), [0; 7]);
        assert_eq!(obs("7C3EC0+272"), [0; 7]);
        assert_eq!(obs("7C3EC8+272"), [0; 7]);
        let flags = (obs("7C3EC0")[0] & 0xFFFF) as u16;
        assert_eq!(flags, 0xFFFF);
        assert_eq!(
            r630jy_4e_writes(flags, obs("7C3EC8")[0], 0, R630JY_4E1510_RULES),
            R630JY_4E_FF_15.to_vec()
        );
        for c in R630JY_4E_CASES {
            assert_eq!(
                r630jy_4e_writes(c.flags, c.dword, c.base, R630JY_4E1510_RULES),
                c.out15.to_vec(),
                "flags {:#x}",
                c.flags
            );
        }
    }

    #[test]
    fn r630jy_4e16d0_packet_flags() {
        assert_eq!(obs("7C3EC0"), [0xFFFF; 7]);
        assert_eq!(obs("7C3EC8"), [0x3F; 7]);
        let flags = (obs("7C3EC0")[0] & 0xFFFF) as u16;
        assert_eq!(
            r630jy_4e_writes(flags, obs("7C3EC8")[0], 0, R630JY_4E16D0_RULES),
            R630JY_4E_FF_16.to_vec()
        );
        for c in R630JY_4E_CASES {
            assert_eq!(
                r630jy_4e_writes(c.flags, c.dword, c.base, R630JY_4E16D0_RULES),
                c.out16.to_vec(),
                "flags {:#x}",
                c.flags
            );
        }
    }

    #[test]
    fn r630jy_441840_player_state() {
        assert_eq!(obs("661958"), [0, 0, 0, 0, 0, 0, 0x0065_F1D0]);
        assert_eq!(
            obs("661950"),
            [
                0x0065_B030,
                0x0065_B030,
                0x0065_B030,
                0x0065_B030,
                0x0065_B030,
                0,
                0x0065_B030
            ]
        );
        assert_eq!(
            obs("660E98"),
            [
                0x0065_EB90,
                0x0065_EB90,
                0x0065_EB90,
                0x0065_EB90,
                0x0065_EB90,
                0,
                0x0065_EB90
            ]
        );
        assert_eq!(obs("853B24"), [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(obs("7C4D24"), [0; 7]);
        assert_eq!(obs("7C4D28"), [0; 7]);
        assert_eq!(
            obs("661958ptr+4"),
            [
                0x0001_0001,
                0x0001_0001,
                0x0001_0001,
                0x0001_0001,
                0x0001_0001,
                0,
                0x0001_0001
            ]
        );
        assert_eq!(obs("v13+470"), [0; 7]);
        assert_eq!(obs("v13+0A0C"), [0; 7]);
        assert_eq!(obs("v13+0A14"), [0; 7]);
        // *(u8*)(v13+6) = low byte of 0x00010001? No: bytes at +4..+7 are 01 00 01 00; +6 is the high byte.
        assert_eq!((0x0001_0001u32 >> 16) as u8, 1);
        for c in R630JY_441_CASES {
            let i = R630Jy441In {
                active: c.active,
                fallback: 0,
                v13_byte6: c.v13_byte6,
                v13_2580: c.v13_2580,
                v13_2572: c.v13_2572,
                v13_1136: c.v13_1136,
                flag_853b24: c.flag,
                sum_match: c.sum_match,
                active_first: c.active_first,
                fallback_first: c.fallback_first,
            };
            let got = r630jy_441840_model(&i);
            assert_eq!(
                got,
                R630Jy441Out {
                    v14: c.v14,
                    set_ptr: c.set_ptr,
                    finish: c.finish,
                    v16: c.v16
                },
                "case {}",
                c.name
            );
        }
    }

    #[test]
    fn r630jy_531730_argb565() {
        assert_eq!(0xFF00_F800u32, (-16713728i32) as u32);
        assert_eq!(0xFF00_FB00u32, (-16712960i32) as u32);
        for &(p, want, flag) in R630JY_531730_PIXELS {
            assert_eq!(r630jy_531730_pixel(p), (want, flag), "texel {:#010x}", p);
        }
        for &(i, src, dst, want) in R630JY_531730_COORDS {
            assert_eq!(
                r630jy_531730_coord(i, src, dst),
                want,
                "coord {} {}/{}",
                i,
                src,
                dst
            );
        }
    }

    #[test]
    fn r630jy_516570_session_plan() {
        assert_eq!(obs("82650C"), [1; 7]);
        assert_eq!(obs("852EE0"), [0; 7]);
        assert_eq!(obs("852EDC"), [0; 7]);
        assert_eq!(obs("7C4D3C"), [0; 7]);
        assert_eq!(obs("853568"), [0; 7]);
        assert_eq!(obs("853228"), [0; 7]);
        assert_eq!(obs("853250"), [0; 7]);
        assert_eq!(obs("85356C"), [0; 7]);
        assert_eq!(obs("85358C"), [0; 7]);
        assert_eq!(obs("853594"), [0; 7]);
        assert_eq!(obs("852830"), [0; 7]);
        assert_eq!(R630JY_516570_MAIN_PATH.len(), 11);
        assert_eq!(R630JY_516570_MAIN_PATH[0], 0x516BC0);
        assert_eq!(R630JY_516570_MAIN_PATH[1], 0x530080);
        assert_eq!(R630JY_516570_MAIN_PATH[9], 0x517360);
        assert_eq!(R630JY_516570_MAIN_PATH[10], 0x517980);
        assert_eq!(R630JY_516570_MAIN_ARGS[0], (0x530080, 0x2A, 0, 0));
        assert_eq!(
            R630JY_516570_MAIN_ARGS[3],
            (0x517360, 0x0D, 0x0085_356C, 0x0051_7A70)
        );
        for o in R630JY_516570_OUTCOMES {
            assert_eq!(r630jy_516570_ret(o.tag), o.ret_code);
        }
        assert_eq!(r630jy_516570_ret("main_retry"), 5);
        assert_eq!(r630jy_516570_ret("main_done"), 0);
        assert_eq!(r630jy_516570_ret("unknown"), 0xFFFF_FFFF);
        assert_eq!(R630JY_516570_OUTCOMES[2].cleanup, &[0x517980, 0x547C8C]);
    }

    #[test]
    fn r630jy_445c30_race_loop() {
        assert_eq!(obs("661A60"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            obs("661A88"),
            [
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0,
                0x0066_1D98
            ]
        );
        assert_eq!(
            obs("661A88[0]+580"),
            [
                0x004F_4310,
                0x004F_4310,
                0x004F_4310,
                0x004F_4310,
                0x004F_4310,
                0,
                0x004F_4310
            ]
        );
        assert_eq!(
            obs("661A88[0]+58C"),
            [
                0x0052_B400,
                0x0052_B400,
                0x0052_B400,
                0x0052_B400,
                0x0052_B400,
                0,
                0x0052_B400
            ]
        );
        assert_eq!(
            obs("661A88[0]+590"),
            [
                0x0050_2370,
                0x0050_2370,
                0x0050_2370,
                0x0050_2370,
                0x0050_2370,
                0,
                0x0050_2370
            ]
        );
        assert_eq!(
            obs("661A88[0]+594"),
            [
                0x004F_64E0,
                0x004F_64E0,
                0x004F_64E0,
                0x004F_64E0,
                0x004F_64E0,
                0,
                0x004F_64E0
            ]
        );
        assert_eq!(
            obs("661A88[0]+598"),
            [
                0x004F_6850,
                0x004F_6850,
                0x004F_6850,
                0x004F_6850,
                0x004F_6850,
                0,
                0x004F_6850
            ]
        );
        assert_eq!(
            obs("661A88[0]+59C"),
            [
                0x004F_7020,
                0x004F_7020,
                0x004F_7020,
                0x004F_7020,
                0x004F_7020,
                0,
                0x004F_7020
            ]
        );
        assert_eq!(
            obs("661A88[0]+5A0"),
            [
                0x0045_E2B0,
                0x0045_E2B0,
                0x0045_E2B0,
                0x0045_E2B0,
                0x0045_E2B0,
                0,
                0x0045_E2B0
            ]
        );
        assert_eq!(
            obs("661A88[0]+5A4"),
            [
                0x0044_DDD0,
                0x0044_DDD0,
                0x0044_DDD0,
                0x0044_DDD0,
                0x0044_DDD0,
                0,
                0x0044_DDD0
            ]
        );
        assert_eq!(obs("661A88[0]+1F8"), [5, 5, 5, 5, 5, 0, 5]);
        assert!(obs("853B94")[0] != 0 && obs("853B90")[0] != 0);
        let full = r630jy_445c30_plan(true, true);
        // field offset -> dumped value at entry 0x661D98 (obs table above)
        let field_value = |off: u32| match off {
            0x580 => 0x004F_4310,
            0x58C => 0x0052_B400,
            0x590 => 0x0050_2370,
            0x594 => 0x004F_64E0,
            0x598 => 0x004F_6850,
            0x59C => 0x004F_7020,
            0x5A0 => 0x0045_E2B0,
            0x5A4 => 0x0044_DDD0,
            other => other,
        };
        let vals: Vec<u32> = full.iter().map(|x| field_value(x.2)).collect();
        assert_eq!(
            vals,
            vec![
                0x004F_4310,
                0x0044_8520,
                0x0052_B400,
                0x0050_2370,
                0x004F_64E0,
                0x004F_6850,
                0x0045_E2B0,
                0x0044_DDD0,
                0x004C_1570,
                0x004F_7020,
                0
            ]
        );
        // the per-entry finish call receives the entry pointer (value 0 + entry base)
        assert_eq!(full[10].0, 0x445350);
        assert_eq!(full[10].2, 0);
        assert_eq!(full[0].0, 0x5193E0);
        let noflag = r630jy_445c30_plan(false, false);
        assert_eq!(noflag.len(), 9);
        assert!(noflag.iter().all(|x| x.2 != 0x58C && x.2 != 0x4C1570));
        assert_eq!(full[2].1, 1);
        assert_eq!(full[0].1, 0);
    }

    #[test]
    fn r630jy_415970_lap_banner() {
        assert_eq!(obs("5CCE24"), [0; 7]);
        assert_eq!(obs("5CCDFC"), [0; 7]);
        assert_eq!(
            obs("5CCE00"),
            [0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0, 0xFFFF]
        );
        let gap = r630jy_415970_gap(obs("5CCE24")[0], obs("5CCDFC")[0]).unwrap();
        assert_eq!(gap, 25);
        assert_eq!(r630jy_415970_gap(0, 0), Some(25));
        assert_eq!(r630jy_415970_gap(1, 0), Some(17));
        assert_eq!(r630jy_415970_gap(0, 0x64), Some(125));
        assert_eq!(r630jy_415970_gap(1, 0x100), Some(273));
        assert_eq!(r630jy_415970_gap(2, 0), None);
        assert_eq!(
            r630jy_415970_plan(true, 10, 20, 0, gap),
            R630JY_415970_TRUE_CASE.to_vec()
        );
        assert_eq!(
            r630jy_415970_plan(false, 10, 20, 0, gap),
            R630JY_415970_FALSE_CASE.to_vec()
        );
    }

    #[test]
    fn r630jy_470ac0_audio_test() {
        assert_eq!(obs("5B2DF0"), [0xC000; 7]);
        assert_eq!(obs("5B2DF4"), [0x3FFF; 7]);
        assert_eq!(obs("5B2DF8"), [0x26D; 7]);
        assert_eq!(obs("5B2DFC"), [0x26E; 7]);
        assert_eq!(obs("5B2E00"), [0xE000; 7]);
        assert_eq!(obs("5B2E04"), [0; 7]);
        assert_eq!(obs("5B2E08"), [0x2000; 7]);
        assert_eq!(obs("5B2E0C"), [0x6000; 7]);
        assert_eq!(obs("5B2E10"), [0xA000; 7]);
        assert_eq!(obs("5B2E14"), [0x116; 7]);
        assert_eq!(obs("5B2E18"), [0x114; 7]);
        assert_eq!(obs("5B2E1C"), [0x115; 7]);
        assert_eq!(obs("5B2E20"), [0x117; 7]);
        assert_eq!(obs("5B2E24"), [0x118; 7]);
        assert_eq!(obs("689DEC"), [0; 7]);
        assert_eq!(obs("689DF0"), [0; 7]);
        assert_eq!(obs("689DF4"), [0; 7]);
        assert_eq!(obs("7C3D0C"), [0; 7]);
        assert_eq!(obs("5CF098"), [0; 7]);
        assert_eq!(R630JY_470_TITLE.as_bytes(), b"audiotestText");
        assert_eq!(R630JY_470_TITLE.len(), 13);
        assert_eq!(R630JY_470_MODE2_ARG, [0x0000, 0x2000, 0x6000, 0xA000]);
        assert_eq!(R630JY_470_MODE2_WORD, [0x114, 0x115, 0x117, 0x118]);
        for &(enabled, probe, mode, count, want) in R630JY_470_CASES {
            assert_eq!(
                r630jy_470ac0_step(enabled, probe, mode, count),
                want,
                "mode {} count {}",
                mode,
                count
            );
        }
    }

    #[test]
    fn r630jy_4ba7a0_slider_step() {
        assert_eq!(f32::from_bits(0x3F80_0000), 1.0);
        assert_eq!(f32::from_bits(F25), 0.25);
        assert_eq!(f32::from_bits(F50), 0.5);
        for c in R630JY_4BA7A0_CASES {
            let got = r630jy_4ba7a0_step(
                c.step_bits,
                c.fallback_bits,
                c.start_bits,
                c.locked,
                c.mode,
                c.key,
            );
            assert_eq!(got, (c.end_bits, c.ret), "key {:#x} mode {}", c.key, c.mode);
        }
        assert_eq!(0x4B00u16, 19200);
        assert_eq!(0x4D00u16, 19712);
    }
}
