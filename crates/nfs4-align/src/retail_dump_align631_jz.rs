//! Round 631 Batch JZ -- dump-numeric alignment of 12 T2 functions (446..460 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays body, the capstone disassembly of the exact
//! pinned ranges (a few decompiler gaps are corrected from the disassembly and noted
//! below) and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`; never
//! raw VA indexing).
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (5432 bytes total).  The
//! const tables below hold the dumped globals/immediates the models are driven by;
//! `R631JZ_U32_OBS` records each observed value in `R631JZ_DUMPS` order.  The tests
//! are table-driven over those constants.
//!
//! Disassembly corrections versus the `.c` files (which are stale/truncated for a few
//! ranges): 4BC240 reads `u32[a1+0x5c]>>16`; 4881B0's truncated tail is the text
//! centering/selection block (92-byte table stride, 0x535480/0x536A10 calls);
//! 4E6C30's recursion uses cos/sin helpers and rint arguments; 42EDE0 also clamps a
//! 0..127 level from ebx and selects a channel object by index; 53B0C0's second-row
//! call passes edx=0x79.  Every semantic below follows the disassembly.

#![allow(dead_code)]

pub const R631JZ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R631JzFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R631JZ_FUNCS: [R631JzFn; 12] = [
    R631JzFn {
        name: "sub_4BC240",
        ea: 0x004B_C240,
        size: 446,
        sha256: "fad552f4d00be583e971ed391a424a392d85f270003c8cf59d6c7811eb0c2fae",
        fnv64: 0x1BB2_1DFB_370D_CA0E,
        semantic: "enable=4EC810(); slot=word[a1+C8]; if !enable { if slot!=-1 { flags&=~0x20; slot=-1 } } else if slot==-1 { r=4B9110(a1); if 3<=r<=6 { flags|=0x20; slot=r } }; if slot!=-1 && (int[a1+C6]>>16)>=3 && (int16)slot < word_5B9460[int[a1+5C]>>16] { lane=slot<=4?0:1; if slot in 3..6 { 4BAAA0(a1,lane,&v12,hi,&v13,&v14,&v15); v9 = (821B30>v13)?v14 : (821B30<v12?0:821B30-v12); if v9!=v15 { v5=(slot==4||slot==5)?v14-v9:v9; 4BB080(a1,v5,lane) } } }",
        test: "r631jz_4bc240_slot_lane",
    },
    R631JzFn {
        name: "sub_452590",
        ea: 0x0045_2590,
        size: 448,
        sha256: "d931cd59b86eb1ae209a2340ac0ea9d451d43ae357a3dfba35240d29de64f708",
        fnv64: 0x9EFE_CB50_F4D1_FB9B,
        semantic: "a4=class(ebx); a3=name(ecx); a5=int; a6=float; 451030/451090 init; on success v13[15]=452C20(); v13[13]=a4; ++v15[a4]; if v13[a4+2]==-1||>=a5 { v13[a4+2]=a5; v13[a4+7]=a3 }; v15[a4+5]=a5; v15[a4+10]=a3; a5!=0 ? (v17+=a6,++v19,451380(1,...,&7C4CDC)) : (v16+=a6,++v18,4510F0(7C4DE0)->v20,v20[0]=a1,v21|=1,451320); 4509D0(); 4512E0(); unused_flag=(v13[12]==0&&452C20()!=-1); 4512E0(); return v25!=0",
        test: "r631jz_452590_record_best",
    },
    R631JzFn {
        name: "sub_4881B0",
        ea: 0x0048_81B0,
        size: 448,
        sha256: "c3a03f96c9ab77de18aa3c3df76cb3169a9a1581d01cd95e568499ac4175aa0c",
        fnv64: 0xE579_975B_108B_3204,
        semantic: "row=0x5B7A18+92*(u32[a1+B0]); a2? (row[1],row[5]) : (row[3],row[7]) = (v7,v8); if v7==-1||v8==-1 return v8; 535480(v7,&w,&h); xbase = a2 ? row[16]+488C00(a1) : 488C40(a1)-h-row[17]; ybase=row[18]+488BB0(a1); hit = (w/2 > |a3-(w/2+ybase)|) && (h/2 > |a4-(h/2+xbase)|); 536A10(eax=hit?v8:v7, edx=ybase, ebx=xbase); return v8",
        test: "r631jz_4881b0_center_text",
    },
    R631JzFn {
        name: "sub_5517B0",
        ea: 0x0055_17B0,
        size: 448,
        sha256: "15a138357ee493e5f1541fffa73a6bba303dd3316db835ff46db2fe5042b29ea",
        fnv64: 0x66BA_1ED8_F19B_8DF1,
        semantic: "w=eax,h=edx,a3=ebx,a4=flag; if a3==0 a3=5C3930; if a3==0 a3=8; bpp=(a3==15?16:a3); if w>0x4000||h>0x2000 return 0; if 56AD10()==0 return 0; v8=(bpp*w+7)&~7; pitch=(bpp*(v8/bpp))>>3; fmt='%dx%dx%d' (w,h,a3); obj=545990(0x48+pitch*h); on null: if a4!=0 ++5C39A4; header dword0=57494E44, [1]=[5]=w, [2]=[6]=h, byte28=a3, byte29=(56AD10()&0xff); local header at +0x38: word[0x3c]=w, word[0x3e]=h; if 5C6CF8!=0: [10]=pitch,[11]=56AE10(h,pitch),[12]=56AE10(w,bpp), both nonzero else free; else free",
        test: "r631jz_5517b0_surface_layout",
    },
    R631JzFn {
        name: "sub_4E6C30",
        ea: 0x004E_6C30,
        size: 449,
        sha256: "0a8279d3336f72b5ebb8c9e4ef4eb42193c38bba1c292d1d20f1ca059bcb7b44",
        fnv64: 0xADEF_4B48_D7CB_E721,
        semantic: "if a4==0 return 0; obj=4E6BD0(); null -> 0; obj[0]=u32[a1]; obj[1]=0; rng=rand(); x=a5*(1/360)*(rng%5-2)+f32[a1+12]; obj[3]=x; y=cos(x*6.283184714)*40.0+f32[a1+16]->obj[4]; z=sin(x*6.283184714)*40.0+f32[a1+24]->obj[6]; 4CD600(obj+16); obj[2]=(1-a4/40.0)*3.0; obj[7]=0; if a4==a3 && rand()%a4!=0: recurse(a4-1,rint(a3*0.75),obj+32,9.0)+recurse(a4>>1,rint(a3*0.3),obj+36,18.0) else recurse(a4-1,a3,obj+32,9.0); obj[7]+=child ret; return 1",
        test: "r631jz_4e6c30_spawn",
    },
    R631JzFn {
        name: "sub_449960",
        ea: 0x0044_9960,
        size: 451,
        sha256: "3c18994c17689ebb36b218d89c91bce84d094112be1a564b871f5a4b903ef335",
        fnv64: 0x088F_BF9C_F52E_630D,
        semantic: "X=a1[36],Y=a1[37],Z=a1[38]; M=[-X*.75,-Y,Z*.45; X*.75,-Y,Z*.45; X*.75,-Y,-Z*.5; -X*.75,-Y,-Z*.5] (f32); trans[i]=a1[i+2]+s*a1[i+5], s=f32 0x3caaaaab, i=0..2; 54BB90(4,M,trans,a1+52,out48): out[row]=M[row]*L+trans, L=9 f32 at a1+52; for i<4: 439830(a1+186+20i,out+12i,out+12i,a1[62]) overwrites out[i].y; a1[617+i]=out[i].y-a1[189+20i]; a1[188+20i..190+20i]=out[i].xyz; return 3",
        test: "r631jz_449960_rigid_transform",
    },
    R631JzFn {
        name: "sub_58340C",
        ea: 0x0058_340C,
        size: 453,
        sha256: "18646ecc56f56d24da0763c2964dfe0a23a9c352dcbd782ea43d87c5fc2dd678",
        fnv64: 0x5291_6062_0283_8A9B,
        semantic: "a1 state (0=28 block words, 0x10 src ptr, 0x1c pos, 0x20 total bits, 0x24 limit, 0x28 buffered count, 0x2c float fifo[?], 0x108/0x10c saved); a1[0x10]=a3; while a2>0: if [0x28]!=0 call 5833B0([0x28],a1+0x2c,&a1+0x10,a2) consume; else if [0x1c]+27 >= [0x24] flush: 565C10; keep=28-([0x1c]+28-[0x24]); [0x28]=keep, [0x1c]=([0x20]/28)*28; [4]=[0x108]; [8]=[0x10c]; rem=[0x20]%28; rem!=0: second 565C10 into temp then copy carry=[0x1c]+28-[0x20] floats from temp[28-carry]; else [0xc]=[0x14]+15*[0x1c]/28; [0]=28; 565C10; a2-=28; [0x1c]+=28; after loop [0x10]+=4*a2; while a2<0 append *[0x10] to a1[0x2c+4*[0x28]], ++, a2++; return 1",
        test: "r631jz_58340c_block_walk",
    },
    R631JzFn {
        name: "sub_53B0C0",
        ea: 0x0053_B0C0,
        size: 455,
        sha256: "2212cbeb851d6bedefede680f6acf78bff9538cdacbb102de1902d3641f28e76",
        fnv64: 0x0C23_122B_3374_EA02,
        semantic: "row=0x8AF090+288*(u32*)0x8AF08C; 8AF538=a1; if 8AF54C==0 8AF548=0; for i<row[1]: v9=0xFF00A99E; copy 6 dwords row[6i+4..]; if 4ECA60(...) v9=-1 else if row[2]==i v9=0xFF00FADA; 49F990(eax=row[i+52], edx=a1+row[6i+4]+(row[6i+8]>>1), ecx=0, ebx=row[6i+5], stack 2, v9); if i!=0 45FC90(a1+row[6i+4],121); row[70]=0; if row[68]>=0 { row[68]=min(row[68],4E5530(row)) } else row[68]=0; row[71]=0; 4E5630(row, row[3]!=0?2:3, 0, 0); labels row[52..57]=Ready,Name,Delay,Car,Color,Trans",
        test: "r631jz_53b0c0_row_render",
    },
    R631JzFn {
        name: "sub_441670",
        ea: 0x0044_1670,
        size: 457,
        sha256: "2734150a1ec347bd9fea1ace8707a179f4efb964562993089aca437413dfa724",
        fnv64: 0xDD47_0519_E34D_F271,
        semantic: "ptr=661958[i]?661958[i]:661950[i]; prev=661968[i]; v4=*ptr; v4==0x13 keep; v4==0x0a -> (A&&!B&&!C)?1:0; v4 in {1..6,0x16,0x1a,0x1d} -> classify: 0, then A&&!B&&!C ->1, !A&&!B&&C ->2, !A&&B&&!C ->3; else 0; 661968[i]=state; if state!=prev 660F70[i]=1; return state (A=81A9A0[i],B=81A9B0[i],C=81A9A8[i])",
        test: "r631jz_441670_state_class",
    },
    R631JzFn {
        name: "sub_47AE70",
        ea: 0x0047_AE70,
        size: 457,
        sha256: "d7907c12f3fbeb2ca0b47fcfc0478bb04b9bd335d5ebae2ffdfb7d8c28a115fc",
        fnv64: 0x5D85_BEC3_6396_CD51,
        semantic: "v=[a1[24],255,255,255]; 4EE210(v,m[3]) -> color=(m[0]&FF)<<16|(m[1]&FF)<<8|(m[2]&FF); A=a1[0x0a]>>16,B=a1[0x0c]>>16,C=a1[0x82]>>16,D=a1[0x84]>>16,E=a1[0x86]>>16,F=a1[0x88]>>16; 537890(call0: eax=D+E+3,edx=ecx=A+B+3,ebx=D+E+F+3,x=D+E+F/2+3,y=A+B+C+3,c=FF000000 x3); call1: eax=D+E-1,edx=ecx=A+B-1,ebx=D+E+F+1,x=D+E+F/2,y=A+B+C+1,c=color|AF000000,AFFFFFFF,AF000000; call2: eax=D+E,edx=ecx=A+B+C,ebx=D+E+F,x=D+E+F/2,y=A+B+C,c=color|FF000000,FFFFFFFF,FF000000",
        test: "r631jz_47ae70_rects",
    },
    R631JzFn {
        name: "sub_41F730",
        ea: 0x0041_F730,
        size: 460,
        sha256: "01bb6c06b454c66d5db4fd2bd680667d7dc0c2d16514b705ea0fd7765636c98d",
        fnv64: 0x1E77_052E_0AEF_E0F4,
        semantic: "NumDevs=mixerGetNumDevs(); if 0 return; buf=GlobalAlloc(0x40,48*NumDevs); for dev<NumDevs: pmxl{cbStruct=168,dwComponentType=4101}; mixerGetLineInfoA(dev,&pmxl,3); on 0: pmxlc{cbStruct=24,dwLineID=pmxl.dwLineID,dwControlID=0x50030001,cControls=1,cbmxctrl=148,pamxctrl=&ctrl}; mixerGetLineControlsA(dev,&pmxlc,2); on 0: pmxcd{cbStruct=24,dwControlID=ctrl.dwControlID,cChannels=1,cMultipleItems=(v5&2)?v5:0,cbDetails=4}; dwBytes=(v4&2)?4*cMultipleItems*cChannels:4*cChannels; paDetails=GlobalAlloc(0x40,dwBytes); mixerGetControlDetailsA(dev,&pmxcd,0); on 0: v9=*paDetails>>9; mixerSetControlDetails(dev,&pmxcd,0); GlobalFree(paDetails); return v9",
        test: "r631jz_41f730_mixer_details",
    },
    R631JzFn {
        name: "sub_42EDE0",
        ea: 0x0042_EDE0,
        size: 460,
        sha256: "34615c5b5af2c548e87060d1ccbf1d835888bfc7820e62a68c659dad1a30eb77",
        fnv64: 0x0B9D_E9AF_4759_B4D3,
        semantic: "if 5CF348[i]==0 return; if 5CF360[i]==0: if ++5CF378[i]==5AED50[i] { 42E940(i); 5AED68[i]=rand()%60+120; 42E9C0(i) } else if ++5CF378[i]==5AED68[i] { 42EBA0(i); 5AED50[i]=rand()%120+240; 42E8C0(i) }; lvl=clamp((ebx<<6)/65536,0,127); ch=i==4?16:i==5?17:i+27; obj=u32[5CF1F4+8*ch]; 54B19C(obj,lvl); v=(a2*(5AED68[i]==-1?63:85)*7C3D00)>>14; 54ADF0(obj,v); 54B1D0(obj, 5AEC04!=0?ecx:0, 0)",
        test: "r631jz_42ede0_channel_volume",
    },
];

pub const R631JZ_TOTAL_BYTES: u32 = 5432;

#[derive(Clone, Copy, Debug)]
pub struct R631JzObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R631JZ_U32_OBS: &[R631JzObs] = &[
    R631JzObs {
        label: "821B30",
        ea: 0x00821B30,
        vals: [
            0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x00000167, 0x00000038,
        ],
    },
    R631JzObs {
        label: "7C4CDC",
        ea: 0x007C4CDC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "7C4CE0",
        ea: 0x007C4CE0,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631JzObs {
        label: "7C4CE4",
        ea: 0x007C4CE4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "7C4CE8",
        ea: 0x007C4CE8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "7C4CEC",
        ea: 0x007C4CEC,
        vals: [
            0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002,
        ],
    },
    R631JzObs {
        label: "7C4DE0",
        ea: 0x007C4DE0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "7C4DE4",
        ea: 0x007C4DE4,
        vals: [
            0x00000001, 0x00000006, 0x00000010, 0x00000001, 0x00000001, 0x00000006, 0x00000001,
        ],
    },
    R631JzObs {
        label: "7C4DE8",
        ea: 0x007C4DE8,
        vals: [
            0x00000007, 0x00000000, 0x0000000A, 0x00000007, 0x00000007, 0x00000000, 0x00000007,
        ],
    },
    R631JzObs {
        label: "7C4DEC",
        ea: 0x007C4DEC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5B7A18",
        ea: 0x005B7A18,
        vals: [
            0x00596680, 0x00596680, 0x00596680, 0x00596680, 0x00596680, 0x00596680, 0x00596680,
        ],
    },
    R631JzObs {
        label: "5B7A1C",
        ea: 0x005B7A1C,
        vals: [
            0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C,
        ],
    },
    R631JzObs {
        label: "5B7A24",
        ea: 0x005B7A24,
        vals: [
            0x0000000D, 0x0000000D, 0x0000000D, 0x0000000D, 0x0000000D, 0x0000000D, 0x0000000D,
        ],
    },
    R631JzObs {
        label: "5B7A2C",
        ea: 0x005B7A2C,
        vals: [
            0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F,
        ],
    },
    R631JzObs {
        label: "5B7A34",
        ea: 0x005B7A34,
        vals: [
            0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010,
        ],
    },
    R631JzObs {
        label: "5B7A58",
        ea: 0x005B7A58,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631JzObs {
        label: "5B7A60",
        ea: 0x005B7A60,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5B7A74",
        ea: 0x005B7A74,
        vals: [
            0x005966A0, 0x005966A0, 0x005966A0, 0x005966A0, 0x005966A0, 0x005966A0, 0x005966A0,
        ],
    },
    R631JzObs {
        label: "5B7A78",
        ea: 0x005B7A78,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5B7A80",
        ea: 0x005B7A80,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5B7A88",
        ea: 0x005B7A88,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5B7A90",
        ea: 0x005B7A90,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5B7AB4",
        ea: 0x005B7AB4,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631JzObs {
        label: "5B7AB8",
        ea: 0x005B7AB8,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631JzObs {
        label: "5B7ABC",
        ea: 0x005B7ABC,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631JzObs {
        label: "5B7AC0",
        ea: 0x005B7AC0,
        vals: [
            0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004,
        ],
    },
    R631JzObs {
        label: "5C3930",
        ea: 0x005C3930,
        vals: [
            0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010,
        ],
    },
    R631JzObs {
        label: "5C39A4",
        ea: 0x005C39A4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5C6CF8",
        ea: 0x005C6CF8,
        vals: [
            0x052E00A0, 0x029500A0, 0x02A000A0, 0x029700A0, 0x029500A0, 0x029500A0, 0x028D00A0,
        ],
    },
    R631JzObs {
        label: "8AF08C",
        ea: 0x008AF08C,
        vals: [
            0x008AF088, 0x008AF088, 0x008AF088, 0x008AF088, 0x008AF088, 0x008AF088, 0x008AF088,
        ],
    },
    R631JzObs {
        label: "8AF088",
        ea: 0x008AF088,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "8AF538",
        ea: 0x008AF538,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "8AF548",
        ea: 0x008AF548,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "8AF54C",
        ea: 0x008AF54C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "8AF090[0]",
        ea: 0x008AF090,
        vals: [
            0x091FB188, 0x0686B188, 0x0691B188, 0x0688B188, 0x0686B188, 0x0686B188, 0x067EB188,
        ],
    },
    R631JzObs {
        label: "8AF090[1]",
        ea: 0x008AF094,
        vals: [
            0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006,
        ],
    },
    R631JzObs {
        label: "8AF090[2]",
        ea: 0x008AF098,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "8AF090[3]",
        ea: 0x008AF09C,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631JzObs {
        label: "8AF090[4]",
        ea: 0x008AF0A0,
        vals: [
            0x00000113, 0x00000113, 0x00000113, 0x00000113, 0x00000113, 0x00000113, 0x00000113,
        ],
    },
    R631JzObs {
        label: "8AF090[5]",
        ea: 0x008AF0A4,
        vals: [
            0x00000066, 0x00000066, 0x00000066, 0x00000066, 0x00000066, 0x00000066, 0x00000066,
        ],
    },
    R631JzObs {
        label: "8AF090[8]",
        ea: 0x008AF0B0,
        vals: [
            0x00000016, 0x00000016, 0x00000016, 0x00000016, 0x00000016, 0x00000016, 0x00000016,
        ],
    },
    R631JzObs {
        label: "8AF090[10]",
        ea: 0x008AF0B8,
        vals: [
            0x00000129, 0x00000129, 0x00000129, 0x00000129, 0x00000129, 0x00000129, 0x00000129,
        ],
    },
    R631JzObs {
        label: "8AF090[52]",
        ea: 0x008AF160,
        vals: [
            0x05BA403B, 0x0321403B, 0x032C403B, 0x0323403B, 0x0321403B, 0x0321403B, 0x0319403B,
        ],
    },
    R631JzObs {
        label: "8AF090[53]",
        ea: 0x008AF164,
        vals: [
            0x05BA7655, 0x03217655, 0x032C7655, 0x03237655, 0x03217655, 0x03217655, 0x03197655,
        ],
    },
    R631JzObs {
        label: "8AF090[68]",
        ea: 0x008AF1A0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "8AF090[70]",
        ea: 0x008AF1A8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "8AF090[71]",
        ea: 0x008AF1AC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "661958[0]",
        ea: 0x00661958,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0065F1D0,
        ],
    },
    R631JzObs {
        label: "661950[0]",
        ea: 0x00661950,
        vals: [
            0x0065B030, 0x0065B030, 0x0065B030, 0x0065B030, 0x0065B030, 0x00000000, 0x0065B030,
        ],
    },
    R631JzObs {
        label: "661968[0]",
        ea: 0x00661968,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "81A9A0[0]",
        ea: 0x0081A9A0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "81A9B0[0]",
        ea: 0x0081A9B0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "81A9A8[0]",
        ea: 0x0081A9A8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "660F70[0]",
        ea: 0x00660F70,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5CF348[0]",
        ea: 0x005CF348,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5CF360[0]",
        ea: 0x005CF360,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5CF378[0]",
        ea: 0x005CF378,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631JzObs {
        label: "5AED50[0]",
        ea: 0x005AED50,
        vals: [
            0x000000F0, 0x000000F0, 0x000000F0, 0x000000F0, 0x000000F0, 0x000000F0, 0x000000F0,
        ],
    },
    R631JzObs {
        label: "5AED68[0]",
        ea: 0x005AED68,
        vals: [
            0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078,
        ],
    },
    R631JzObs {
        label: "5CF1F4[4]",
        ea: 0x005CF214,
        vals: [
            0x0000041F, 0x0000041F, 0x0000041F, 0x0000041F, 0x0000041F, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631JzObs {
        label: "5CF1F4[5]",
        ea: 0x005CF21C,
        vals: [
            0x00000421, 0x00000422, 0x00000422, 0x00000421, 0x00000421, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631JzObs {
        label: "5CF1F4[6]",
        ea: 0x005CF224,
        vals: [
            0x00000443, 0x00000443, 0x00000443, 0x00000443, 0x00000443, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631JzObs {
        label: "5CF1F4[7]",
        ea: 0x005CF22C,
        vals: [
            0x00000464, 0x00000464, 0x00000464, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631JzObs {
        label: "5CF1F4[8]",
        ea: 0x005CF234,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631JzObs {
        label: "5CF1F4[16]",
        ea: 0x005CF274,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631JzObs {
        label: "5CF1F4[17]",
        ea: 0x005CF27C,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631JzObs {
        label: "5CF1F4[27]",
        ea: 0x005CF2CC,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000000, 0xFFFFFFFF,
        ],
    },
    R631JzObs {
        label: "7C3D00",
        ea: 0x007C3D00,
        vals: [
            0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000061, 0x00000061,
        ],
    },
    R631JzObs {
        label: "5AEC04",
        ea: 0x005AEC04,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631JzObs {
        label: "5BCEF0",
        ea: 0x005BCEF0,
        vals: [
            0x00000028, 0x00000028, 0x00000028, 0x00000028, 0x00000028, 0x00000028, 0x00000028,
        ],
    },
    R631JzObs {
        label: "5BCEEC",
        ea: 0x005BCEEC,
        vals: [
            0x42200000, 0x42200000, 0x42200000, 0x42200000, 0x42200000, 0x42200000, 0x42200000,
        ],
    },
    R631JzObs {
        label: "5BCEF4",
        ea: 0x005BCEF4,
        vals: [
            0x40400000, 0x40400000, 0x40400000, 0x40400000, 0x40400000, 0x40400000, 0x40400000,
        ],
    },
    R631JzObs {
        label: "5BCEF8",
        ea: 0x005BCEF8,
        vals: [
            0x41100000, 0x41100000, 0x41100000, 0x41100000, 0x41100000, 0x41100000, 0x41100000,
        ],
    },
    R631JzObs {
        label: "59319D",
        ea: 0x0059319D,
        vals: [
            0x3CAAAAAB, 0x3CAAAAAB, 0x3CAAAAAB, 0x3CAAAAAB, 0x3CAAAAAB, 0x3CAAAAAB, 0x3CAAAAAB,
        ],
    },
    R631JzObs {
        label: "59A042",
        ea: 0x0059A042,
        vals: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R631JzU16Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u16; 7],
}

pub const R631JZ_U16_OBS: &[R631JzU16Obs] = &[
    R631JzU16Obs {
        label: "5B9460[0]",
        ea: 0x005B9460,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R631JzU16Obs {
        label: "5B9460[1]",
        ea: 0x005B9462,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R631JzU16Obs {
        label: "5B9460[2]",
        ea: 0x005B9464,
        vals: [7, 7, 7, 7, 7, 7, 7],
    },
    R631JzU16Obs {
        label: "5B9460[3]",
        ea: 0x005B9466,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R631JzU16Obs {
        label: "5B9460[4]",
        ea: 0x005B9468,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R631JzU16Obs {
        label: "5B9460[5]",
        ea: 0x005B946A,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R631JzU16Obs {
        label: "5B9460[6]",
        ea: 0x005B946C,
        vals: [24, 24, 24, 24, 24, 24, 24],
    },
    R631JzU16Obs {
        label: "5B9460[7]",
        ea: 0x005B946E,
        vals: [13, 13, 13, 13, 13, 13, 13],
    },
    R631JzU16Obs {
        label: "5B9460[8]",
        ea: 0x005B9470,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R631JzU16Obs {
        label: "5B9460[9]",
        ea: 0x005B9472,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R631JzU64Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u64; 7],
}

pub const R631JZ_U64_OBS: &[R631JzU64Obs] = &[
    R631JzU64Obs {
        label: "59A032",
        ea: 0x0059A032,
        vals: [
            0x3F66C16C16C16C16,
            0x3F66C16C16C16C16,
            0x3F66C16C16C16C16,
            0x3F66C16C16C16C16,
            0x3F66C16C16C16C16,
            0x3F66C16C16C16C16,
            0x3F66C16C16C16C16,
        ],
    },
    R631JzU64Obs {
        label: "59A03A",
        ea: 0x0059A03A,
        vals: [
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
        ],
    },
    R631JzU64Obs {
        label: "59A04A",
        ea: 0x0059A04A,
        vals: [
            0x3FD3333333333333,
            0x3FD3333333333333,
            0x3FD3333333333333,
            0x3FD3333333333333,
            0x3FD3333333333333,
            0x3FD3333333333333,
            0x3FD3333333333333,
        ],
    },
    R631JzU64Obs {
        label: "593185",
        ea: 0x00593185,
        vals: [
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
            0x3FE8000000000000,
        ],
    },
    R631JzU64Obs {
        label: "59318D",
        ea: 0x0059318D,
        vals: [
            0x3FDCCCCCCCCCCCCD,
            0x3FDCCCCCCCCCCCCD,
            0x3FDCCCCCCCCCCCCD,
            0x3FDCCCCCCCCCCCCD,
            0x3FDCCCCCCCCCCCCD,
            0x3FDCCCCCCCCCCCCD,
            0x3FDCCCCCCCCCCCCD,
        ],
    },
    R631JzU64Obs {
        label: "593195",
        ea: 0x00593195,
        vals: [
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
        ],
    },
    R631JzU64Obs {
        label: "5A9E68",
        ea: 0x005A9E68,
        vals: [
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
        ],
    },
    R631JzU64Obs {
        label: "5A9E70",
        ea: 0x005A9E70,
        vals: [
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
            0x401921FB2C756DAF,
        ],
    },
];

// Full dumped row 0 of the 0x5B7A18 menu resource table (23 dwords per row,
// rows at 0x5B7A18 + 92*index).  The 0x596680..0x59669b strings are
// uda1/dda1/uda2/dda2/bup1/bdn1 (pairs of name pointer + id).
pub const R631JZ_4881B0_ROW0: [u32; 23] = [
    0x00596680, 0x0000000C, 0x00596685, 0x0000000D, 0x0059668A, 0x0000000F, 0x0059668F, 0x00000010,
    0x00596694, 0x00000000, 0x00596695, 0x00000000, 0x00596696, 0x0000001F, 0x0059669B, 0x00000020,
    0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

// Full dumped 0x8AF090 row (288 bytes = 72 dwords): [1]=6 entries, [2]=0 selected,
// [3]=1, entries are 6 dwords at [6*i+4..], labels at [i+52] (Ready/Name/Delay/Car/Color/Trans).
pub const R631JZ_53B0C0_ROW0: [u32; 72] = [
    0x091FB188, 0x00000006, 0x00000000, 0x00000001, 0x00000113, 0x00000066, 0x00000129, 0x00000074,
    0x00000016, 0x0000000E, 0x00000129, 0x00000066, 0x00000182, 0x00000074, 0x00000059, 0x0000000E,
    0x00000182, 0x00000066, 0x000001A9, 0x00000074, 0x00000027, 0x0000000E, 0x000001A9, 0x00000066,
    0x00000216, 0x00000074, 0x0000006D, 0x0000000E, 0x00000216, 0x00000066, 0x00000233, 0x00000074,
    0x0000001D, 0x0000000E, 0x00000233, 0x00000066, 0x00000269, 0x00000074, 0x00000036, 0x0000000E,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x05BA403B, 0x05BA7655, 0x05BA4045, 0x05BA4041,
    0x05BA6F0F, 0x05BA6F15, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub fn r631jz_hi16(v: i32) -> i32 {
    v >> 16
}

// ---------------------------------------------------------------------------
// sub_4BC240 -- rank/slot promotion, threshold compare, progress-bar delta
// ---------------------------------------------------------------------------

pub const R631JZ_5B9460: [u16; 10] = [5, 5, 7, 5, 5, 5, 24, 13, 0, 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Jz4bc240Acquire {
    pub slot: i16,
    pub flags: u8,
    pub lane: Option<i32>,
}

pub fn r631jz_4bc240_acquire(
    enabled: bool,
    slot: i16,
    flags: u8,
    probe: i16,
) -> R631Jz4bc240Acquire {
    let mut slot = slot;
    let mut flags = flags;
    if !enabled {
        if slot != -1 {
            flags &= !0x20;
            slot = -1;
        }
    } else if slot == -1 && (3..=6).contains(&probe) {
        flags |= 0x20;
        slot = probe;
    }
    let lane = match slot {
        3 | 4 => Some(0),
        5 | 6 => Some(1),
        _ => None,
    };
    R631Jz4bc240Acquire { slot, flags, lane }
}

pub fn r631jz_4bc240_gate(hi: i32, slot: i16, limit: u16) -> bool {
    hi >= 3 && slot != -1 && (slot as i32) < limit as i32
}

pub fn r631jz_4bc240_elapsed(now: i32, v12: i32, v13: i32, v14: i32) -> i32 {
    if now <= v13 {
        if now < v12 {
            0
        } else {
            now - v12
        }
    } else {
        v14
    }
}

pub fn r631jz_4bc240_delta(slot: i16, v9: i32, v15: i32, v14: i32) -> Option<i32> {
    if v9 == v15 {
        None
    } else if slot == 4 || slot == 5 {
        Some(v14 - v9)
    } else {
        Some(v9)
    }
}

// ---------------------------------------------------------------------------
// sub_452590 -- per-class best/last record update + class totals
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R631Jz452590Rec {
    pub count: [u32; 4],
    pub last_value: [i32; 4],
    pub last_name: [i32; 4],
    pub best_value: [i32; 4],
    pub best_name: [i32; 4],
    pub total_zero: f32,
    pub total_nonzero: f32,
    pub n_zero: u32,
    pub n_nonzero: u32,
}

impl R631Jz452590Rec {
    pub fn new() -> Self {
        R631Jz452590Rec {
            count: [0; 4],
            last_value: [0; 4],
            last_name: [0; 4],
            best_value: [-1; 4],
            best_name: [0; 4],
            total_zero: 0.0,
            total_nonzero: 0.0,
            n_zero: 0,
            n_nonzero: 0,
        }
    }
}

pub fn r631jz_452590_can_take(previous: i32, a5: i32) -> bool {
    previous == -1 || previous >= a5
}

pub fn r631jz_452590_apply(rec: &mut R631Jz452590Rec, class: usize, a3: i32, a5: i32, a6: f32) {
    rec.count[class] += 1;
    if r631jz_452590_can_take(rec.best_value[class], a5) {
        rec.best_value[class] = a5;
        rec.best_name[class] = a3;
    }
    rec.last_value[class] = a5;
    rec.last_name[class] = a3;
    if a5 == 0 {
        rec.total_zero += a6;
        rec.n_zero += 1;
    } else {
        rec.total_nonzero += a6;
        rec.n_nonzero += 1;
    }
}

pub fn r631jz_452590_tail_flag(flag: i32, live_epoch: i32) -> bool {
    flag == 0 && live_epoch != -1
}

// ---------------------------------------------------------------------------
// sub_4881B0 -- 92-byte table rows -> glyph id + centered anchor
// ---------------------------------------------------------------------------

pub fn r631jz_4881b0_select(row: &[u32; 23], right: bool) -> (i32, i32) {
    if right {
        (row[1] as i32, row[5] as i32)
    } else {
        (row[3] as i32, row[7] as i32)
    }
}

pub fn r631jz_4881b0_anchor(
    row: &[u32; 23],
    right: bool,
    h: i32,
    c00: i32,
    c40: i32,
    bb0: i32,
) -> (i32, i32) {
    let xbase = if right {
        c00 + row[16] as i32
    } else {
        c40 - h - row[17] as i32
    };
    let ybase = row[18] as i32 + bb0;
    (xbase, ybase)
}

pub fn r631jz_4881b0_hit(w: i32, h: i32, xbase: i32, ybase: i32, a3: i32, a4: i32) -> bool {
    let dx = (a3 - (w / 2 + ybase)).abs();
    let dy = (a4 - (h / 2 + xbase)).abs();
    w / 2 > dx && h / 2 > dy
}

pub fn r631jz_4881b0_pick(v7: i32, v8: i32, hit: bool) -> i32 {
    if hit {
        v8
    } else {
        v7
    }
}

// ---------------------------------------------------------------------------
// sub_5517B0 -- surface allocation/layout descriptor (VIDEO/format resolution)
// ---------------------------------------------------------------------------

pub const R631JZ_5517B0_MAGIC: u32 = 0x5749_4E44;
pub const R631JZ_5517B0_MAX_W: i32 = 0x4000;
pub const R631JZ_5517B0_MAX_H: i32 = 0x2000;
pub const R631JZ_5517B0_HDR: u32 = 0x48;

pub fn r631jz_5517b0_resolved(a3: u32, default_bpp: u32) -> u32 {
    let mut r = a3;
    if r == 0 {
        r = default_bpp;
    }
    if r == 0 {
        r = 8;
    }
    r
}

pub fn r631jz_5517b0_guard(w: i32, h: i32) -> bool {
    w >= 0 && w <= R631JZ_5517B0_MAX_W && h >= 0 && h <= R631JZ_5517B0_MAX_H
}

pub fn r631jz_5517b0_pitch(w: u32, bpp: u32) -> u32 {
    let rounded = (w.wrapping_mul(bpp).wrapping_add(7)) & !7u32;
    let rows = rounded / bpp;
    (bpp.wrapping_mul(rows)) >> 3
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Jz5517b0Layout {
    pub resolved: u32,
    pub bpp: u32,
    pub pitch: u32,
    pub payload: u32,
    pub alloc: u32,
}

pub fn r631jz_5517b0_layout(
    w: i32,
    h: i32,
    a3: u32,
    default_bpp: u32,
) -> Option<R631Jz5517b0Layout> {
    if !r631jz_5517b0_guard(w, h) {
        return None;
    }
    let resolved = r631jz_5517b0_resolved(a3, default_bpp);
    let bpp = if resolved == 15 { 16 } else { resolved };
    let pitch = r631jz_5517b0_pitch(w as u32, bpp);
    let payload = pitch.wrapping_mul(h as u32);
    Some(R631Jz5517b0Layout {
        resolved,
        bpp,
        pitch,
        payload,
        alloc: R631JZ_5517B0_HDR + payload,
    })
}

// ---------------------------------------------------------------------------
// sub_4E6C30 -- spawn record: radial jitter position, alpha, recursive children
// ---------------------------------------------------------------------------

pub const R631JZ_4E6C30_SCALE: f64 = f64::from_bits(0x3F66_C16C_16C1_6C16); // one ulp below 1.0/360.0
pub const R631JZ_4E6C30_SPREAD: f32 = 40.0;
pub const R631JZ_4E6C30_ALPHA_N: u32 = 40;
pub const R631JZ_4E6C30_ALPHA_MAX: f32 = 3.0;
pub const R631JZ_4E6C30_ANGLE: f32 = 9.0;
pub const R631JZ_4E6C30_SPLIT_FACTOR: f32 = 2.0;
pub const R631JZ_4E6C30_RING_K: f64 = 6.283184714;
pub const R631JZ_4E6C30_SPLIT_A: f64 = 0.75;
pub const R631JZ_4E6C30_SPLIT_B: f64 = 0.3;

pub fn r631jz_4e6c30_jitter(rng: u64) -> i32 {
    (rng % 5) as i32 - 2
}

pub fn r631jz_4e6c30_x(a5: f32, rng: u64, base_x: f32) -> f32 {
    (a5 as f64 * R631JZ_4E6C30_SCALE * r631jz_4e6c30_jitter(rng) as f64 + base_x as f64) as f32
}

pub fn r631jz_4e6c30_y(x: f32, base_y: f32) -> f32 {
    (((x as f64) * R631JZ_4E6C30_RING_K).cos() * R631JZ_4E6C30_SPREAD as f64 + base_y as f64) as f32
}

pub fn r631jz_4e6c30_z(x: f32, base_z: f32) -> f32 {
    (((x as f64) * R631JZ_4E6C30_RING_K).sin() * R631JZ_4E6C30_SPREAD as f64 + base_z as f64) as f32
}

pub fn r631jz_4e6c30_alpha(a4: u32) -> f32 {
    ((1.0 - a4 as f64 / R631JZ_4E6C30_ALPHA_N as f64) * R631JZ_4E6C30_ALPHA_MAX as f64) as f32
}

pub fn r631jz_4e6c30_rint(x: f64) -> i32 {
    x.round_ties_even() as i32
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R631Jz4e6c30Child {
    pub a4: u32,
    pub a3: i32,
    pub a5: f32,
}

pub fn r631jz_4e6c30_children(
    a4: u32,
    a3: u32,
    rng_mod_a4: u32,
) -> (R631Jz4e6c30Child, Option<R631Jz4e6c30Child>) {
    if a4 == a3 && rng_mod_a4 != 0 {
        let c1 = R631Jz4e6c30Child {
            a4: a4 - 1,
            a3: r631jz_4e6c30_rint(a3 as f64 * R631JZ_4E6C30_SPLIT_A),
            a5: R631JZ_4E6C30_ANGLE,
        };
        let c2 = R631Jz4e6c30Child {
            a4: a4 >> 1,
            a3: r631jz_4e6c30_rint(a3 as f64 * R631JZ_4E6C30_SPLIT_B),
            a5: R631JZ_4E6C30_ANGLE * R631JZ_4E6C30_SPLIT_FACTOR,
        };
        (c1, Some(c2))
    } else {
        (
            R631Jz4e6c30Child {
                a4: a4 - 1,
                a3: a3 as i32,
                a5: R631JZ_4E6C30_ANGLE,
            },
            None,
        )
    }
}

// ---------------------------------------------------------------------------
// sub_449960 -- 4x3 rotation matrix, 4 point transform + y-delta bookkeeping
// ---------------------------------------------------------------------------

pub const R631JZ_449960_RX: f64 = 0.75;
pub const R631JZ_449960_RY: f64 = 0.45;
pub const R631JZ_449960_RZ: f64 = 0.5;
pub const R631JZ_449960_TRANS_BITS: u32 = 0x3CAA_AAAB; // f32 0.02083333395421505 = 1/48
pub const R631JZ_449960_VERTEX_BASE: usize = 188;
pub const R631JZ_449960_OLD_Y_BASE: usize = 189;
pub const R631JZ_449960_DELTA_BASE: usize = 617;

pub fn r631jz_449960_matrix(x: f32, y: f32, z: f32) -> [f32; 12] {
    let x = x as f64;
    let y = y as f64;
    let z = z as f64;
    let m = [
        -x * R631JZ_449960_RX,
        -y,
        z * R631JZ_449960_RY,
        x * R631JZ_449960_RX,
        -y,
        z * R631JZ_449960_RY,
        x * R631JZ_449960_RX,
        -y,
        -z * R631JZ_449960_RZ,
        -x * R631JZ_449960_RX,
        -y,
        -z * R631JZ_449960_RZ,
    ];
    m.map(|v| v as f32)
}

pub fn r631jz_449960_translate(base: f32, axis: f32, s: f32) -> f32 {
    (base as f64 + s as f64 * axis as f64) as f32
}

pub fn r631jz_449960_linear(m: &[f32; 12], l: &[f32; 9], t: &[f32; 3]) -> [f32; 12] {
    let mut out = [0f32; 12];
    for i in 0..4 {
        for j in 0..3 {
            let mut v = 0f64;
            for k in 0..3 {
                v += m[3 * i + k] as f64 * l[3 * k + j] as f64;
            }
            out[3 * i + j] = (v + t[j] as f64) as f32;
        }
    }
    out
}

pub fn r631jz_449960_delta(after_y: f32, old_y: f32) -> f32 {
    after_y - old_y
}

// ---------------------------------------------------------------------------
// sub_58340C -- 28-sample block writer / flush window arithmetic
// ---------------------------------------------------------------------------

pub const R631JZ_58340C_BLOCK: i32 = 28;
pub const R631JZ_58340C_GUARD: i32 = 27;
pub const R631JZ_58340C_SCALE_NUM: i32 = 15;

pub fn r631jz_58340c_bitpos(pos: i32) -> i32 {
    R631JZ_58340C_SCALE_NUM * pos / R631JZ_58340C_BLOCK
}

pub fn r631jz_58340c_flush(pos: i32, limit: i32) -> bool {
    pos + R631JZ_58340C_GUARD >= limit
}

pub fn r631jz_58340c_walk(count: i32) -> (i32, i32) {
    let mut left = count;
    let mut blocks = 0;
    while left > 0 {
        left -= R631JZ_58340C_BLOCK;
        blocks += 1;
    }
    (blocks, left)
}

pub fn r631jz_58340c_keep(new_pos: i32, limit: i32) -> (i32, i32) {
    let keep = R631JZ_58340C_BLOCK - (new_pos - limit);
    (keep, keep + 1)
}

pub fn r631jz_58340c_carry(new_pos: i32, total_bits: i32) -> i32 {
    new_pos - total_bits
}

pub fn r631jz_58340c_remainder(total_bits: i32) -> i32 {
    total_bits % R631JZ_58340C_BLOCK
}

// ---------------------------------------------------------------------------
// sub_53B0C0 -- 288-byte menu row: label/row placement + colour selection
// ---------------------------------------------------------------------------

pub const R631JZ_53B0C0_COLOR_DEFAULT: u32 = 0xFF00_A99E;
pub const R631JZ_53B0C0_COLOR_SELECTED: u32 = 0xFF00_FADA;
pub const R631JZ_53B0C0_LABELS: [&str; 6] = ["Ready", "Name", "Delay", "Car", "Color", "Trans"];
pub const R631JZ_53B0C0_SECOND_X_ADV: i32 = 0x79;

pub fn r631jz_53b0c0_color(valid: bool, selected: bool) -> i32 {
    if !valid {
        -1
    } else if selected {
        R631JZ_53B0C0_COLOR_SELECTED as i32
    } else {
        R631JZ_53B0C0_COLOR_DEFAULT as i32
    }
}

pub fn r631jz_53b0c0_text_x(base: i32, row: &[u32], i: usize) -> i32 {
    base + row[6 * i + 4] as i32 + ((row[6 * i + 8] as i32) >> 1)
}

pub fn r631jz_53b0c0_text_y(row: &[u32], i: usize) -> i32 {
    row[6 * i + 5] as i32
}

pub fn r631jz_53b0c0_settle(row: &mut [u32; 72], metric: i32) -> u32 {
    row[70] = 0;
    if (row[68] as i32) >= 0 {
        if metric < row[68] as i32 {
            row[68] = metric as u32;
        }
    } else {
        row[68] = 0;
    }
    row[71] = 0;
    if row[3] != 0 {
        2
    } else {
        3
    }
}

// ---------------------------------------------------------------------------
// sub_441670 -- racer state machine from record type v4 + three flag words
// ---------------------------------------------------------------------------

pub fn r631jz_441670_classify(a: bool, b: bool, c: bool) -> u8 {
    let mut state = 0u8;
    if a && !b && !c {
        state = 1;
    }
    if !a && !b && c {
        state = 2;
    }
    if !a && b && !c {
        state = 3;
    }
    state
}

pub fn r631jz_441670_state(v4: u32, a: bool, b: bool, c: bool) -> Option<u8> {
    match v4 {
        0x13 => None,
        0x0A => Some(if a && !b && !c { 1 } else { 0 }),
        1..=6 | 0x16 | 0x1A | 0x1D => Some(r631jz_441670_classify(a, b, c)),
        _ => Some(0),
    }
}

pub fn r631jz_441670_apply(v4: u32, a: bool, b: bool, c: bool, prev: u8) -> (u8, bool) {
    match r631jz_441670_state(v4, a, b, c) {
        None => (prev, false),
        Some(s) => (s, s != prev),
    }
}

// ---------------------------------------------------------------------------
// sub_47AE70 -- colour merge + three 9-argument 0x537890 rect calls
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Jz47Fields {
    pub m10: i32,
    pub m0c: i32,
    pub m82: i32,
    pub m84: i32,
    pub m86: i32,
    pub m88: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Jz47Call {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    pub x: i32,
    pub y: i32,
    pub c1: u32,
    pub c2: u32,
    pub c3: u32,
}

pub fn r631jz_47ae70_fields(hi: [i32; 6]) -> R631Jz47Fields {
    R631Jz47Fields {
        m10: hi[0],
        m0c: hi[1],
        m82: hi[2],
        m84: hi[3],
        m86: hi[4],
        m88: hi[5],
    }
}

pub fn r631jz_47ae70_color(m0: u32, m1: u32, m2: u32) -> u32 {
    ((m0 & 0xFF) << 16) | ((m1 & 0xFF) << 8) | (m2 & 0xFF)
}

pub fn r631jz_47ae70_call(index: usize, f: &R631Jz47Fields, color: u32) -> R631Jz47Call {
    let (a, b, c) = (f.m10, f.m0c, f.m82);
    let (d, e, ff) = (f.m84, f.m86, f.m88);
    let half = ff / 2;
    match index {
        0 => R631Jz47Call {
            eax: d + e + 3,
            edx: a + b + 3,
            ecx: a + b + 3,
            ebx: d + e + ff + 3,
            x: d + e + half + 3,
            y: a + b + c + 3,
            c1: 0xFF00_0000,
            c2: 0xFF00_0000,
            c3: 0xFF00_0000,
        },
        1 => R631Jz47Call {
            eax: d + e - 1,
            edx: a + b - 1,
            ecx: a + b - 1,
            ebx: d + e + ff + 1,
            x: d + e + half,
            y: a + b + c + 1,
            c1: color | 0xAF00_0000,
            c2: 0xAFFF_FFFF,
            c3: 0xAF00_0000,
        },
        2 => R631Jz47Call {
            eax: d + e,
            edx: a + b + c,
            ecx: a + b + c,
            ebx: d + e + ff,
            x: d + e + half,
            y: a + b + c,
            c1: color | 0xFF00_0000,
            c2: 0xFFFF_FFFF,
            c3: 0xFF00_0000,
        },
        _ => panic!("bad 47AE70 call index"),
    }
}

// ---------------------------------------------------------------------------
// sub_41F730 -- WinMM mixer control enumeration + detail buffer size/volume
// ---------------------------------------------------------------------------

pub const R631JZ_41F730_IMM: [u32; 12] =
    [168, 4101, 3, 24, 0x5003_0001, 1, 148, 2, 24, 4, 0x40, 48];

pub fn r631jz_41f730_dev_alloc(num_devs: u32) -> u32 {
    48u32.wrapping_mul(num_devs)
}

pub fn r631jz_41f730_detail_layout(v4: u32, v5: u32) -> (u32, u32) {
    let channels = 1u32;
    let multi = if v5 & 2 != 0 { v5 } else { 0 };
    let bytes = if v4 & 2 != 0 {
        4u32.wrapping_mul(multi).wrapping_mul(channels)
    } else {
        4 * channels
    };
    (multi, bytes)
}

pub fn r631jz_41f730_volume(raw: u32) -> u32 {
    raw >> 9
}

// ---------------------------------------------------------------------------
// sub_42EDE0 -- timer state machine + channel object lookup + volume scaling
// ---------------------------------------------------------------------------

pub fn r631jz_42ede0_next0(rem: u32) -> u32 {
    rem % 60 + 120
}

pub fn r631jz_42ede0_next1(rem: u32) -> u32 {
    rem % 120 + 240
}

pub fn r631jz_42ede0_channel(i: usize) -> u32 {
    match i {
        4 => 16,
        5 => 17,
        _ => i as u32 + 27,
    }
}

pub fn r631jz_42ede0_level(ebx: i32) -> i32 {
    let v = (((ebx as i64) << 6) / 0x1_0000).clamp(0, 127);
    v as i32
}

pub fn r631jz_42ede0_scale(is_neg1: bool, a2: i32, d7c3d00: i32) -> i32 {
    let coef: i32 = if is_neg1 { 63 } else { 85 };
    a2.wrapping_mul(coef).wrapping_mul(d7c3d00) >> 14
}

pub fn r631jz_42ede0_step(count: u32, threshold: u32) -> (u32, bool) {
    let n = count.wrapping_add(1);
    (n, n == threshold)
}

pub fn r631jz_42ede0_tail_edx(gate: u32, ecx: i32) -> i32 {
    if gate != 0 {
        ecx
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R631JZ_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u32 obs {}", label))
            .vals
    }

    fn obs16(label: &str) -> [u16; 7] {
        R631JZ_U16_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u16 obs {}", label))
            .vals
    }

    fn obs64(label: &str) -> [u64; 7] {
        R631JZ_U64_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u64 obs {}", label))
            .vals
    }

    #[test]
    fn r631jz_code_pins_total() {
        assert_eq!(R631JZ_FUNCS.len(), 12);
        let mut total = 0u32;
        let mut shas = std::collections::BTreeSet::new();
        for f in R631JZ_FUNCS.iter() {
            assert!(f.size >= 446 && f.size <= 460);
            assert!(f.test.starts_with("r631jz_"));
            assert_eq!(f.sha256.len(), 64);
            assert!(shas.insert(f.sha256));
            assert_ne!(f.fnv64, 0);
            total += u32::from(f.size);
        }
        assert_eq!(total, R631JZ_TOTAL_BYTES);
        assert_eq!(R631JZ_TOTAL_BYTES, 5432);
        let sizes: Vec<u16> = R631JZ_FUNCS.iter().map(|f| f.size).collect();
        assert_eq!(
            sizes,
            vec![446, 448, 448, 448, 449, 451, 453, 455, 457, 457, 460, 460]
        );
        assert_eq!(
            R631JZ_FUNCS[0].sha256,
            "fad552f4d00be583e971ed391a424a392d85f270003c8cf59d6c7811eb0c2fae"
        );
        assert_eq!(R631JZ_FUNCS[0].fnv64, 0x1BB2_1DFB_370D_CA0E);
        assert_eq!(
            R631JZ_FUNCS[11].sha256,
            "34615c5b5af2c548e87060d1ccbf1d835888bfc7820e62a68c659dad1a30eb77"
        );
        assert_eq!(R631JZ_FUNCS[11].fnv64, 0x0B9D_E9AF_4759_B4D3);
        assert_eq!(R631JZ_DUMPS.len(), 7);
        let mut labels = std::collections::BTreeSet::new();
        for o in R631JZ_U32_OBS {
            assert!(labels.insert(o.label), "dup obs {}", o.label);
            assert_eq!(o.vals.len(), 7);
        }
        let mut labels16 = std::collections::BTreeSet::new();
        for o in R631JZ_U16_OBS {
            assert!(labels16.insert(o.label), "dup u16 obs {}", o.label);
            assert_eq!(o.vals.len(), 7);
        }
        let mut labels64 = std::collections::BTreeSet::new();
        for o in R631JZ_U64_OBS {
            assert!(labels64.insert(o.label), "dup u64 obs {}", o.label);
            assert_eq!(o.vals.len(), 7);
        }
    }

    #[test]
    fn r631jz_4bc240_slot_lane() {
        for i in 0..10 {
            let label = format!("5B9460[{}]", i);
            assert_eq!(obs16(&label), [R631JZ_5B9460[i]; 7]);
        }
        assert_eq!(obs("821B30"), [365, 365, 365, 365, 365, 359, 56]);
        assert_eq!(r631jz_hi16(0x0005_005C), 5);
        for slot in 3i16..=6 {
            let a = r631jz_4bc240_acquire(true, -1, 0, slot);
            assert_eq!(a.slot, slot);
            assert_eq!(a.flags, 0x20);
            assert_eq!(a.lane, Some(if slot <= 4 { 0 } else { 1 }));
            assert_eq!(r631jz_4bc240_gate(3, slot, R631JZ_5B9460[0]), slot < 5);
        }
        assert_eq!(r631jz_4bc240_acquire(true, -1, 0, 2).slot, -1);
        assert_eq!(r631jz_4bc240_acquire(true, -1, 0, 2).lane, None);
        let off = r631jz_4bc240_acquire(false, 4, 0x20, 0);
        assert_eq!(off.slot, -1);
        assert_eq!(off.flags, 0);
        assert_eq!(r631jz_4bc240_acquire(false, -1, 0x20, 5).slot, -1);
        assert_eq!(r631jz_4bc240_gate(2, 4, 5), false);
        assert_eq!(r631jz_4bc240_gate(3, 5, 5), false);
        assert_eq!(r631jz_4bc240_gate(3, 3, R631JZ_5B9460[2]), true);
        assert_eq!(r631jz_4bc240_elapsed(365, 300, 372, 400), 65);
        assert_eq!(r631jz_4bc240_elapsed(365, 300, 360, 400), 400);
        assert_eq!(r631jz_4bc240_elapsed(365, 366, 372, 400), 0);
        assert_eq!(r631jz_4bc240_elapsed(365, 365, 365, 400), 0);
        assert_eq!(r631jz_4bc240_delta(4, 65, 350, 400), Some(335));
        assert_eq!(r631jz_4bc240_delta(5, 65, 350, 400), Some(335));
        assert_eq!(r631jz_4bc240_delta(3, 65, 350, 400), Some(65));
        assert_eq!(r631jz_4bc240_delta(6, 65, 350, 400), Some(65));
        assert_eq!(r631jz_4bc240_delta(5, 10, 10, 400), None);
    }

    #[test]
    fn r631jz_452590_record_best() {
        assert_eq!(obs("7C4CDC"), [0; 7]);
        assert_eq!(obs("7C4CE0"), [1; 7]);
        assert_eq!(obs("7C4CE4"), [0; 7]);
        assert_eq!(obs("7C4CE8"), [0; 7]);
        assert_eq!(obs("7C4CEC"), [2; 7]);
        assert_eq!(obs("7C4DE0"), [0; 7]);
        assert_eq!(obs("7C4DE4"), [1, 6, 16, 1, 1, 6, 1]);
        assert_eq!(obs("7C4DE8"), [7, 0, 10, 7, 7, 0, 7]);
        assert_eq!(obs("7C4DEC"), [0; 7]);
        assert!(r631jz_452590_can_take(-1, 100));
        assert!(r631jz_452590_can_take(100, 100));
        assert!(!r631jz_452590_can_take(100, 101));
        assert!(!r631jz_452590_can_take(99, 100));
        let mut rec = R631Jz452590Rec::new();
        r631jz_452590_apply(&mut rec, 2, 44, 5, 1.5);
        assert_eq!(rec.count[2], 1);
        assert_eq!(rec.best_value[2], 5);
        assert_eq!(rec.best_name[2], 44);
        assert_eq!(rec.last_value[2], 5);
        assert_eq!(rec.last_name[2], 44);
        assert_eq!(rec.n_zero, 0);
        assert_eq!(rec.n_nonzero, 1);
        r631jz_452590_apply(&mut rec, 2, 55, 3, 2.0);
        assert_eq!(rec.count[2], 2);
        assert_eq!(rec.best_value[2], 3);
        assert_eq!(rec.best_name[2], 55);
        assert_eq!(rec.last_value[2], 3);
        assert_eq!(rec.last_name[2], 55);
        assert_eq!(rec.n_zero, 0);
        assert_eq!(rec.n_nonzero, 2);
        r631jz_452590_apply(&mut rec, 2, 66, 7, 1.0);
        assert_eq!(rec.count[2], 3);
        assert_eq!(rec.best_value[2], 3);
        assert_eq!(rec.best_name[2], 55);
        assert_eq!(rec.last_value[2], 7);
        assert_eq!(rec.last_name[2], 66);
        assert_eq!(rec.n_zero, 0);
        assert_eq!(rec.n_nonzero, 3);
        r631jz_452590_apply(&mut rec, 2, 77, 0, 0.5);
        assert_eq!(rec.count[2], 4);
        assert_eq!(rec.best_value[2], 0);
        assert_eq!(rec.best_name[2], 77);
        assert_eq!(rec.last_value[2], 0);
        assert_eq!(rec.last_name[2], 77);
        assert_eq!(rec.n_zero, 1);
        assert_eq!(rec.n_nonzero, 3);
        assert_eq!(rec.count[0], 0);
        assert_eq!(rec.best_value[0], -1);
        assert!(r631jz_452590_tail_flag(0, 5));
        assert!(!r631jz_452590_tail_flag(0, -1));
        assert!(!r631jz_452590_tail_flag(1, 5));
    }

    #[test]
    fn r631jz_4881b0_center_text() {
        assert_eq!(obs("5B7A18"), [0x0059_6680; 7]);
        assert_eq!(obs("5B7A1C"), [12; 7]);
        assert_eq!(obs("5B7A24"), [13; 7]);
        assert_eq!(obs("5B7A2C"), [15; 7]);
        assert_eq!(obs("5B7A34"), [16; 7]);
        assert_eq!(obs("5B7A58"), [1; 7]);
        assert_eq!(obs("5B7A60"), [0; 7]);
        assert_eq!(R631JZ_4881B0_ROW0[1], obs("5B7A1C")[0]);
        assert_eq!(R631JZ_4881B0_ROW0[3], obs("5B7A24")[0]);
        assert_eq!(R631JZ_4881B0_ROW0[5], obs("5B7A2C")[0]);
        assert_eq!(R631JZ_4881B0_ROW0[7], obs("5B7A34")[0]);
        assert_eq!(R631JZ_4881B0_ROW0[16], obs("5B7A58")[0]);
        assert_eq!(R631JZ_4881B0_ROW0[18], obs("5B7A60")[0]);
        // row strides: 92 bytes; row 1 starts at 5B7A74
        assert_eq!(obs("5B7A74"), [0x0059_66A0; 7]);
        let row0 = R631JZ_4881B0_ROW0;
        assert_eq!(r631jz_4881b0_select(&row0, false), (13, 16));
        assert_eq!(r631jz_4881b0_select(&row0, true), (12, 15));
        assert_eq!(obs("5B7A78"), [0; 7]);
        assert_eq!(obs("5B7A80"), [0; 7]);
        assert_eq!(obs("5B7A88"), [0; 7]);
        assert_eq!(obs("5B7A90"), [0; 7]);
        assert_eq!(obs("5B7AB4"), [1; 7]);
        assert_eq!(obs("5B7AB8"), [1; 7]);
        assert_eq!(obs("5B7ABC"), [1; 7]);
        assert_eq!(obs("5B7AC0"), [4; 7]);
        let mut row1 = [0u32; 23];
        row1[0] = R631JZ_4881B0_ROW0[0] + 0x20;
        row1[16] = 1;
        row1[17] = 1;
        row1[18] = 1;
        row1[19] = 4;
        assert_eq!(r631jz_4881b0_select(&row1, false), (0, 0));
        assert_eq!(r631jz_4881b0_anchor(&row0, true, 20, 100, 50, 7), (101, 7));
        assert_eq!(r631jz_4881b0_anchor(&row0, false, 20, 100, 50, 7), (30, 7));
        assert_eq!(r631jz_4881b0_anchor(&row1, false, 20, 100, 50, 7), (29, 8));
        // hit: w=100,h=20 at anchors (0,0); a3=50 (x), a4=10 (y)
        assert!(r631jz_4881b0_hit(100, 20, 0, 0, 50, 10));
        assert!(!r631jz_4881b0_hit(100, 20, 0, 0, 50, 20));
        assert!(r631jz_4881b0_hit(100, 20, 0, 0, 49, 9));
        assert_eq!(r631jz_4881b0_pick(13, 16, true), 16);
        assert_eq!(r631jz_4881b0_pick(13, 16, false), 13);
    }

    #[test]
    fn r631jz_5517b0_surface_layout() {
        assert_eq!(obs("5C3930"), [16; 7]);
        assert_eq!(obs("5C39A4"), [0; 7]);
        assert_eq!(
            obs("5C6CF8"),
            [
                0x052E_00A0,
                0x0295_00A0,
                0x02A0_00A0,
                0x0297_00A0,
                0x0295_00A0,
                0x0295_00A0,
                0x028D_00A0
            ]
        );
        assert_eq!(R631JZ_5517B0_MAGIC, 0x5749_4E44);
        assert_eq!(R631JZ_5517B0_HDR, 0x48);
        assert_eq!(r631jz_5517b0_resolved(0, 16), 16);
        assert_eq!(r631jz_5517b0_resolved(0, 0), 8);
        assert_eq!(r631jz_5517b0_resolved(24, 16), 24);
        assert_eq!(r631jz_5517b0_resolved(15, 16), 15);
        assert_eq!(r631jz_5517b0_pitch(640, 16), 1280);
        assert_eq!(r631jz_5517b0_pitch(640, 32), 2560);
        assert_eq!(r631jz_5517b0_pitch(1, 16), 2);
        assert_eq!(r631jz_5517b0_pitch(1, 24), 3);
        assert_eq!(r631jz_5517b0_pitch(3, 8), 3);
        assert_eq!(r631jz_5517b0_pitch(1, 8), 1);
        let l = r631jz_5517b0_layout(640, 480, 0, 16).unwrap();
        assert_eq!(l.resolved, 16);
        assert_eq!(l.bpp, 16);
        assert_eq!(l.pitch, 1280);
        assert_eq!(l.payload, 614_400);
        assert_eq!(l.alloc, 614_472);
        let l15 = r631jz_5517b0_layout(320, 200, 15, 16).unwrap();
        assert_eq!(l15.resolved, 15);
        assert_eq!(l15.bpp, 16);
        assert_eq!(l15.pitch, 640);
        assert_eq!(l15.payload, 128_000);
        assert_eq!(r631jz_5517b0_layout(-1, 0, 16, 16), None);
        assert_eq!(r631jz_5517b0_layout(0x4001, 0, 16, 16), None);
        assert_eq!(r631jz_5517b0_layout(0, 0x2001, 16, 16), None);
        assert_eq!(
            r631jz_5517b0_layout(0x4000, 0x2000, 16, 16)
                .unwrap()
                .payload,
            0x4000u32 * 2 * 0x2000
        );
    }

    #[test]
    fn r631jz_4e6c30_spawn() {
        assert_eq!(obs64("59A032")[0], 0x3F66_C16C_16C1_6C16);
        assert_eq!(R631JZ_4E6C30_SCALE.to_bits(), obs64("59A032")[0]);
        assert_eq!(f64::from_bits(obs64("59A03A")[0]), 0.75);
        assert_eq!(f64::from_bits(obs64("59A04A")[0]), 0.3);
        assert_eq!(f32::from_bits(obs("59A042")[0]), 2.0);
        assert_eq!(f32::from_bits(obs("5BCEEC")[0]), 40.0);
        assert_eq!(obs("5BCEF0"), [40; 7]);
        assert_eq!(f32::from_bits(obs("5BCEF4")[0]), 3.0);
        assert_eq!(f32::from_bits(obs("5BCEF8")[0]), 9.0);
        assert_eq!(f64::from_bits(obs64("5A9E68")[0]), 6.283184714);
        assert_eq!(obs64("5A9E68"), obs64("5A9E70"));
        assert_eq!(r631jz_4e6c30_jitter(0), -2);
        assert_eq!(r631jz_4e6c30_jitter(2), 0);
        assert_eq!(r631jz_4e6c30_jitter(4), 2);
        assert_eq!(r631jz_4e6c30_jitter(7), 0);
        assert_eq!(r631jz_4e6c30_x(180.0, 4, 0.0), 1.0);
        assert_eq!(r631jz_4e6c30_x(180.0, 0, 2.0), 1.0);
        let x = r631jz_4e6c30_x(180.0, 4, 0.5);
        assert_eq!(x, 1.5);
        let ey = ((1.5f64 * 6.283184714).cos() * 40.0 + 2.0) as f32;
        let ez = ((1.5f64 * 6.283184714).sin() * 40.0 - 3.0) as f32;
        assert_eq!(r631jz_4e6c30_y(x, 2.0), ey);
        assert_eq!(r631jz_4e6c30_z(x, -3.0), ez);
        assert_eq!(r631jz_4e6c30_alpha(0), 3.0);
        assert_eq!(r631jz_4e6c30_alpha(20), 1.5);
        assert_eq!(r631jz_4e6c30_alpha(40), 0.0);
        assert_eq!(r631jz_4e6c30_alpha(10), 2.25);
        assert_eq!(r631jz_4e6c30_rint(1.2), 1);
        assert_eq!(r631jz_4e6c30_rint(-1.5), -2);
        let (c1, c2) = r631jz_4e6c30_children(4, 4, 1);
        assert_eq!(
            c1,
            R631Jz4e6c30Child {
                a4: 3,
                a3: 3,
                a5: 9.0
            }
        );
        assert_eq!(
            c2,
            Some(R631Jz4e6c30Child {
                a4: 2,
                a3: 1,
                a5: 18.0
            })
        );
        let (c1, c2) = r631jz_4e6c30_children(4, 4, 0);
        assert_eq!(
            c1,
            R631Jz4e6c30Child {
                a4: 3,
                a3: 4,
                a5: 9.0
            }
        );
        assert_eq!(c2, None);
        let (c1, c2) = r631jz_4e6c30_children(4, 3, 1);
        assert_eq!(
            c1,
            R631Jz4e6c30Child {
                a4: 3,
                a3: 3,
                a5: 9.0
            }
        );
        assert_eq!(c2, None);
        let (c1, c2) = r631jz_4e6c30_children(8, 8, 3);
        assert_eq!(c1.a3, 6);
        assert_eq!(c2.unwrap().a3, 2);
        assert_eq!(c2.unwrap().a4, 4);
    }

    #[test]
    fn r631jz_449960_rigid_transform() {
        assert_eq!(f64::from_bits(obs64("593185")[0]), 0.75);
        assert_eq!(f64::from_bits(obs64("59318D")[0]), 0.45);
        assert_eq!(f64::from_bits(obs64("593195")[0]), 0.5);
        assert_eq!(f32::from_bits(obs("59319D")[0]), 1.0 / 48.0);
        assert_eq!(R631JZ_449960_TRANS_BITS, obs("59319D")[0]);
        let m = r631jz_449960_matrix(1.0, 1.0, 1.0);
        assert_eq!(
            m,
            [-0.75, -1.0, 0.45, 0.75, -1.0, 0.45, 0.75, -1.0, -0.5, -0.75, -1.0, -0.5]
        );
        assert_eq!(r631jz_449960_matrix(0.0, 0.0, 0.0), [0.0; 12]);
        assert_eq!(r631jz_449960_translate(1.0, 2.0, 0.5), 2.0);
        assert!(
            (r631jz_449960_translate(0.5, -4.0, f32::from_bits(R631JZ_449960_TRANS_BITS))
                - (0.5 - 4.0 / 48.0))
                .abs()
                < 1e-6
        );
        let l = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let t = [1.0f32, 2.0, 3.0];
        let out = r631jz_449960_linear(&m, &l, &t);
        for i in 0..12 {
            let want = m[i] + t[i % 3];
            assert!(
                (out[i] - want).abs() < 1e-5,
                "i={} {} vs {}",
                i,
                out[i],
                want
            );
        }
        let l2 = [2.0f32, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0];
        let out2 = r631jz_449960_linear(&m, &l2, &[0.0; 3]);
        for i in 0..12 {
            assert!((out2[i] - 2.0 * m[i]).abs() < 1e-5);
        }
        assert_eq!(r631jz_449960_delta(11.0, 3.0), 8.0);
        assert_eq!(R631JZ_449960_VERTEX_BASE, 188);
        assert_eq!(R631JZ_449960_OLD_Y_BASE, 189);
        assert_eq!(R631JZ_449960_DELTA_BASE, 617);
        assert_eq!(188 + 20 * 3, 248);
        assert_eq!(617 + 3, 620);
    }

    #[test]
    fn r631jz_58340c_block_walk() {
        assert_eq!(R631JZ_58340C_BLOCK, 28);
        assert_eq!(R631JZ_58340C_GUARD, 27);
        assert_eq!(R631JZ_58340C_SCALE_NUM, 15);
        assert_eq!(r631jz_58340c_bitpos(0), 0);
        assert_eq!(r631jz_58340c_bitpos(28), 15);
        assert_eq!(r631jz_58340c_bitpos(56), 30);
        assert_eq!(r631jz_58340c_bitpos(1), 0);
        assert_eq!(r631jz_58340c_flush(0, 28), false);
        assert_eq!(r631jz_58340c_flush(1, 28), true);
        assert_eq!(r631jz_58340c_flush(28, 56), false);
        assert_eq!(r631jz_58340c_flush(29, 56), true);
        assert_eq!(r631jz_58340c_walk(0), (0, 0));
        assert_eq!(r631jz_58340c_walk(1), (1, -27));
        assert_eq!(r631jz_58340c_walk(28), (1, 0));
        assert_eq!(r631jz_58340c_walk(29), (2, -27));
        assert_eq!(r631jz_58340c_walk(56), (2, 0));
        assert_eq!(r631jz_58340c_walk(60), (3, -24));
        let (blocks, left) = r631jz_58340c_walk(60);
        assert_eq!(blocks * 28 + left, 60);
        assert_eq!(-left, 28 - 60 % 28);
        assert_eq!(r631jz_58340c_keep(56, 52), (24, 25));
        assert_eq!(r631jz_58340c_keep(28, 28), (28, 29));
        assert_eq!(r631jz_58340c_carry(56, 52), 4);
        assert_eq!(28 - r631jz_58340c_carry(56, 52), 24);
        assert_eq!(r631jz_58340c_remainder(52), 24);
        assert_eq!(r631jz_58340c_remainder(56), 0);
    }

    #[test]
    fn r631jz_53b0c0_row_render() {
        assert_eq!(obs("8AF08C"), [0x008A_F088; 7]);
        assert_eq!(obs("8AF088"), [0; 7]);
        assert_eq!(obs("8AF538"), [0; 7]);
        assert_eq!(obs("8AF548"), [0; 7]);
        assert_eq!(obs("8AF54C"), [0; 7]);
        assert_eq!(obs("8AF090[1]"), [6; 7]);
        assert_eq!(obs("8AF090[2]"), [0; 7]);
        assert_eq!(obs("8AF090[3]"), [1; 7]);
        assert_eq!(obs("8AF090[4]"), [0x113; 7]);
        assert_eq!(obs("8AF090[5]"), [0x66; 7]);
        assert_eq!(obs("8AF090[8]"), [0x16; 7]);
        assert_eq!(obs("8AF090[10]"), [0x129; 7]);
        assert_eq!(obs("8AF090[68]"), [0; 7]);
        assert_eq!(obs("8AF090[70]"), [0; 7]);
        assert_eq!(obs("8AF090[71]"), [0; 7]);
        let row = R631JZ_53B0C0_ROW0;
        assert_eq!(row[1], 6);
        assert_eq!(row[2], 0);
        assert_eq!(row[3], 1);
        assert_eq!(
            mut_row_first_entry(),
            [row[4], row[5], row[6], row[7], row[8], row[9]]
        );
        assert_eq!(
            R631JZ_53B0C0_LABELS,
            ["Ready", "Name", "Delay", "Car", "Color", "Trans"]
        );
        assert_eq!(
            r631jz_53b0c0_text_x(1000, &row, 0),
            1000 + 0x113 + (0x16 >> 1)
        );
        assert_eq!(r631jz_53b0c0_text_y(&row, 0), 0x66);
        assert_eq!(
            r631jz_53b0c0_text_x(1000, &row, 1),
            1000 + 0x129 + (0x59 >> 1)
        );
        assert_eq!(r631jz_53b0c0_text_y(&row, 1), 0x66);
        assert_eq!(r631jz_53b0c0_color(true, false), 0xFF00_A99E_u32 as i32);
        assert_eq!(r631jz_53b0c0_color(true, true), 0xFF00_FADA_u32 as i32);
        assert_eq!(r631jz_53b0c0_color(false, true), -1);
        let mut r = [0u32; 72];
        r[3] = 1;
        r[68] = 9;
        assert_eq!(r631jz_53b0c0_settle(&mut r, 4), 2);
        assert_eq!(r[68], 4);
        assert_eq!(r[70], 0);
        assert_eq!(r[71], 0);
        let mut r = [0u32; 72];
        r[68] = 9;
        assert_eq!(r631jz_53b0c0_settle(&mut r, 20), 3);
        assert_eq!(r[68], 9);
        let mut r = [0u32; 72];
        r[68] = 0xFFFF_FFFF;
        assert_eq!(r631jz_53b0c0_settle(&mut r, 3), 3);
        assert_eq!(r[68], 0);
        assert_eq!(R631JZ_53B0C0_SECOND_X_ADV, 121);
        assert_eq!(R631JZ_53B0C0_COLOR_DEFAULT, 0xFF00_A99E);
        assert_eq!(R631JZ_53B0C0_COLOR_SELECTED, 0xFF00_FADA);
    }

    #[test]
    fn r631jz_441670_state_class() {
        assert_eq!(obs("661958[0]"), [0, 0, 0, 0, 0, 0, 0x65F1D0]);
        assert_eq!(
            obs("661950[0]"),
            [0x65B030, 0x65B030, 0x65B030, 0x65B030, 0x65B030, 0, 0x65B030]
        );
        assert_eq!(obs("661968[0]"), [0; 7]);
        assert_eq!(obs("81A9A0[0]"), [0; 7]);
        assert_eq!(obs("81A9B0[0]"), [0; 7]);
        assert_eq!(obs("81A9A8[0]"), [0; 7]);
        assert_eq!(obs("660F70[0]"), [0; 7]);
        for v4 in 0u32..32 {
            let got = r631jz_441670_apply(v4, true, false, false, 0);
            if v4 == 0x13 {
                assert_eq!(got, (0, false), "v4 {} keep", v4);
            } else if matches!(v4, 1..=6 | 0x0A | 0x16 | 0x1A | 0x1D) {
                assert_eq!(got, (1, true), "v4 {} classify", v4);
            } else {
                assert_eq!(got, (0, false), "v4 {} zero", v4);
            }
        }
        assert_eq!(r631jz_441670_classify(true, false, false), 1);
        assert_eq!(r631jz_441670_classify(false, false, true), 2);
        assert_eq!(r631jz_441670_classify(false, true, false), 3);
        assert_eq!(r631jz_441670_classify(false, false, false), 0);
        assert_eq!(r631jz_441670_classify(true, true, false), 0);
        assert_eq!(r631jz_441670_classify(true, false, true), 0);
        assert_eq!(r631jz_441670_state(2, false, false, true), Some(2));
        assert_eq!(r631jz_441670_state(2, false, true, false), Some(3));
        assert_eq!(r631jz_441670_state(2, true, false, false), Some(1));
        assert_eq!(r631jz_441670_state(2, true, true, true), Some(0));
        assert_eq!(r631jz_441670_state(0x0A, true, false, false), Some(1));
        assert_eq!(r631jz_441670_state(0x0A, false, false, false), Some(0));
        assert_eq!(r631jz_441670_state(0x0A, false, true, false), Some(0));
        assert_eq!(r631jz_441670_state(0x13, true, false, false), None);
        assert_eq!(r631jz_441670_apply(0x13, true, false, false, 5), (5, false));
        assert_eq!(r631jz_441670_apply(2, true, false, false, 0), (1, true));
        assert_eq!(r631jz_441670_apply(2, true, false, false, 1), (1, false));
        assert_eq!(r631jz_441670_apply(0, true, false, false, 1), (0, true));
        assert_eq!(r631jz_441670_apply(2, false, true, false, 2), (3, true));
        assert_eq!(r631jz_441670_apply(2, false, true, false, 3), (3, false));
        assert_eq!(r631jz_441670_apply(7, true, false, false, 3), (0, true));
    }

    #[test]
    fn r631jz_47ae70_rects() {
        assert_eq!(r631jz_47ae70_color(0x1234, 0x5678, 0x9ABC), 0x0034_78BC);
        assert_eq!(r631jz_47ae70_color(0xFF, 0x00, 0x80), 0x00FF_0080);
        let f = r631jz_47ae70_fields([10, 20, 30, 40, 50, 60]);
        let color = 0x0034_78BC;
        let c0 = r631jz_47ae70_call(0, &f, color);
        assert_eq!(
            c0,
            R631Jz47Call {
                eax: 93,
                edx: 33,
                ecx: 33,
                ebx: 153,
                x: 123,
                y: 63,
                c1: 0xFF00_0000,
                c2: 0xFF00_0000,
                c3: 0xFF00_0000,
            }
        );
        let c1 = r631jz_47ae70_call(1, &f, color);
        assert_eq!(
            c1,
            R631Jz47Call {
                eax: 89,
                edx: 29,
                ecx: 29,
                ebx: 151,
                x: 120,
                y: 61,
                c1: 0xAF34_78BC,
                c2: 0xAFFF_FFFF,
                c3: 0xAF00_0000,
            }
        );
        let c2 = r631jz_47ae70_call(2, &f, color);
        assert_eq!(
            c2,
            R631Jz47Call {
                eax: 90,
                edx: 60,
                ecx: 60,
                ebx: 150,
                x: 120,
                y: 60,
                c1: 0xFF34_78BC,
                c2: 0xFFFF_FFFF,
                c3: 0xFF00_0000,
            }
        );
        let z = r631jz_47ae70_fields([0; 6]);
        assert_eq!(r631jz_47ae70_call(0, &z, 0).x, 3);
        assert_eq!(r631jz_47ae70_call(1, &z, 0).eax, -1);
        assert_eq!(r631jz_47ae70_call(2, &z, 0).eax, 0);
        assert_eq!(r631jz_hi16(0x0040_1234), 0x40);
        assert_eq!(r631jz_hi16(-0x0001_0000), -1);
    }

    #[test]
    fn r631jz_41f730_mixer_details() {
        assert_eq!(
            R631JZ_41F730_IMM,
            [168, 4101, 3, 24, 0x5003_0001, 1, 148, 2, 24, 4, 0x40, 48]
        );
        assert_eq!(1342373889u32, 0x5003_0001);
        assert_eq!(r631jz_41f730_dev_alloc(0), 0);
        assert_eq!(r631jz_41f730_dev_alloc(1), 48);
        assert_eq!(r631jz_41f730_dev_alloc(3), 144);
        assert_eq!(r631jz_41f730_detail_layout(0, 0), (0, 4));
        assert_eq!(r631jz_41f730_detail_layout(0, 2), (2, 4));
        assert_eq!(r631jz_41f730_detail_layout(2, 2), (2, 8));
        assert_eq!(r631jz_41f730_detail_layout(2, 5), (0, 0));
        assert_eq!(r631jz_41f730_detail_layout(3, 0), (0, 0));
        assert_eq!(r631jz_41f730_detail_layout(1, 7), (7, 4));
        assert_eq!(r631jz_41f730_volume(0x0000_3E00), 31);
        assert_eq!(r631jz_41f730_volume(0xFFFF_FC00), 0x007F_FFFE);
        assert_eq!(r631jz_41f730_volume(0x0000_0200), 1);
        assert_eq!(r631jz_41f730_volume(0x0000_01FF), 0);
        assert_eq!(r631jz_41f730_volume(0xFFFF_FFFF), 0x007F_FFFF);
        assert_eq!(r631jz_41f730_volume(0), 0);
        assert_eq!(r631jz_41f730_volume(0x8000_0000), 0x0040_0000);
    }

    #[test]
    fn r631jz_42ede0_channel_volume() {
        assert_eq!(obs("7C3D00"), [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(obs("5AEC04"), [1; 7]);
        assert_eq!(obs("5CF348[0]"), [0; 7]);
        assert_eq!(obs("5CF360[0]"), [0; 7]);
        assert_eq!(obs("5CF378[0]"), [0; 7]);
        assert_eq!(obs("5AED50[0]"), [240; 7]);
        assert_eq!(obs("5AED68[0]"), [120; 7]);
        assert_eq!(
            obs("5CF1F4[4]"),
            [0x41F, 0x41F, 0x41F, 0x41F, 0x41F, 0, 0xFFFF_FFFF]
        );
        assert_eq!(
            obs("5CF1F4[5]"),
            [0x421, 0x422, 0x422, 0x421, 0x421, 0, 0xFFFF_FFFF]
        );
        assert_eq!(
            obs("5CF1F4[6]"),
            [0x443, 0x443, 0x443, 0x443, 0x443, 0, 0xFFFF_FFFF]
        );
        assert_eq!(
            obs("5CF1F4[7]"),
            [
                0x464,
                0x464,
                0x464,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0,
                0xFFFF_FFFF
            ]
        );
        assert_eq!(obs("5CF1F4[8]")[0], 0xFFFF_FFFF);
        assert_eq!(obs("5CF1F4[16]")[0], 0xFFFF_FFFF);
        assert_eq!(obs("5CF1F4[17]")[0], 0xFFFF_FFFF);
        assert_eq!(obs("5CF1F4[27]")[0], 0xFFFF_FFFF);
        assert_eq!(r631jz_42ede0_channel(0), 27);
        assert_eq!(r631jz_42ede0_channel(3), 30);
        assert_eq!(r631jz_42ede0_channel(4), 16);
        assert_eq!(r631jz_42ede0_channel(5), 17);
        assert_eq!(r631jz_42ede0_channel(6), 33);
        assert_eq!(r631jz_42ede0_next0(0), 120);
        assert_eq!(r631jz_42ede0_next0(59), 179);
        assert_eq!(r631jz_42ede0_next0(60), 120);
        assert_eq!(r631jz_42ede0_next1(0), 240);
        assert_eq!(r631jz_42ede0_next1(119), 359);
        assert_eq!(r631jz_42ede0_next1(120), 240);
        assert_eq!(r631jz_42ede0_level(1023), 0);
        assert_eq!(r631jz_42ede0_level(1024), 1);
        assert_eq!(r631jz_42ede0_level(65535), 63);
        assert_eq!(r631jz_42ede0_level(131071), 127);
        assert_eq!(r631jz_42ede0_level(200000), 127);
        assert_eq!(r631jz_42ede0_level(-5), 0);
        assert_eq!(r631jz_42ede0_scale(false, 16384, 100), 8500);
        assert_eq!(r631jz_42ede0_scale(true, 16384, 100), 6300);
        assert_eq!(r631jz_42ede0_scale(false, 16384, 97), 8245);
        assert_eq!(r631jz_42ede0_scale(true, 0, 100), 0);
        assert_eq!(r631jz_42ede0_step(0, 240), (1, false));
        assert_eq!(r631jz_42ede0_step(239, 240), (240, true));
        assert_eq!(r631jz_42ede0_step(0, 120), (1, false));
        assert_eq!(r631jz_42ede0_step(119, 120), (120, true));
        assert_eq!(r631jz_42ede0_tail_edx(1, 0x30), 0x30);
        assert_eq!(r631jz_42ede0_tail_edx(0, 0x30), 0);
    }

    fn mut_row_first_entry() -> [u32; 6] {
        let row = R631JZ_53B0C0_ROW0;
        [row[4], row[5], row[6], row[7], row[8], row[9]]
    }
}
