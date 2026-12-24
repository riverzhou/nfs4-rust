//! Round 632 Batch KJ -- dump-numeric alignment of 12 functions (620..646 B, callers=2).
//!
//! The semantic of every entry comes from `re/decompiled/all/<EA>_<name>.c` plus a
//! Capstone pass over the pinned range (kept in
//! `build/recon/agent_round632/batch_kj/disasm/`).  Two decompiler gaps are called
//! out in the tables: `sub_450590` drops its post-open record chain, and
//! `sub_4F17C0` prints the selection-sort string argument as a null constant.
//!
//! The constant tables hold:
//! * `R632KJ_FUNCS`: `kit.code_pin(ea, size)` sha256/fnv64 over the seven sparse,
//!   ranges-mapped process dumps; all twelve ranges are byte-identical in 7/7 dumps
//!   (7568 bytes total).
//! * `R632KJ_U32_OBS` / `R632KJ_U8_OBS`: the dumped globals the models read, in
//!   `R632KJ_DUMPS` order (loaded through `tools/research/dump_align_kit.py`; never
//!   a raw VA index).
//! * decoded immediates: colours 0xFF34F9D5 / 0xFF1A7C6B, flag masks 0x20 / 0x80001,
//!   the BIGF magic 0x42494746, stride 64 / 96 / 52 and 16.16 shifts.
//! `build/recon/agent_round632/batch_kj/write_ledger.py` validates every table entry
//! and every code pin against the dumps before the ledger is written.  The tests
//! below are table-driven over these figures.

#![allow(dead_code)]

pub const R632KJ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R632KjFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R632KJ_FUNCS: [R632KjFn; 12] = [
    R632KjFn {
        name: "sub_4BD1C0",
        ea: 0x004B_D1C0,
        size: 620,
        sha256: "ae2b38d97bac2b3c552b40f74e55a5ed31003420990ab9149959b93c569fb45b",
        fnv64: 0x0969_44FF_32C3_5B50,
        semantic: "Racer stats card, integer-min highlight. w44=word[a1+88], w84=+168, w45=+90, w46=+92, w47=+94, w48=+96, w7=+14; v8=w44+w84+w45, v7=w48+w7, v9=w46+1. Card ptr=sub_4A5850(0,(i32[a1+160]>>16)+i,0,0) for i< (i32[a1+96]>>16); skip the whole draw when card[684]==4; else title font5 at x=v8+v9/2,y=v7+8,color 0xFF34F9D5; count n=dword_7C4CEC(2); best=argmin over j<n of int card[568+4j] (initial value card[568], strict <); for j<n: numeric text font4 at x=v8+v9-8, '%d)' font3 at x=v8+8, y=v7+24+15j, row color -1 if j==best else 0xFF1A7C6B. sub_4EC990()!=0 returns the lookup result at once, else v7+=w48 and retry.",
        test: "r632kj_4bd1c0_integer_min_rows",
    },
    R632KjFn {
        name: "sub_450590",
        ea: 0x0045_0590,
        size: 622,
        sha256: "bdf4cb2bb8c41f3fe3bb9bd394274a8c6c4c52d5495347a03aca0d7430e41406",
        fnv64: 0xB562_D907_AD80_92A2,
        semantic: "Replay/Trophy.CDB open+record validation. Decompiler dropped the chain after the first open; disassembly 0x450644..0x4507ed: 4500D0(this); both 451D70 and 451F20 must be nonzero; 450120(6,67BC70); 679668=fopen(path,'rb') else close 679664,679664=0,return 0; 4535A0(6) nonzero and type==4 else close both handles/zero them/return 0; 450120(5); 679664=fopen(path,'rb') (null -> return 0); 4535A0(5) nonzero and type==2 else 450800()/return 0; 450120(0); 548520(67BC70,0x5c) NUL; 54CE60; 4535A0(0) nonzero, (type,size)==(0x80001,0x28) else 453800(0..4); 4535A0(1..4) nonzero with expected pairs (8,0xa8),(1,0xc),(7,0x22b0),(5,0xac), mismatch calls 453800(i); return 1. Any 4535A0 returning 0 calls 450800() and returns 0. Dump: path at 67BC70 = 'SaveData\\DB\\Trophy.CDB', fopen mode bytes at 5934C1/5934C4 = 'rb'; 679668/679664 dump values 0x5C458A/0x5C45A4.",
        test: "r632kj_450590_record_validation",
    },
    R632KjFn {
        name: "sub_47AA90",
        ea: 0x0047_AA90,
        size: 622,
        sha256: "f0d4c3da139680056a4a0e6256ee9dbfa8e669caf0ab78eebfde4162ec959bf4",
        fnv64: 0x1D36_612D_FD11_DD5D,
        semantic: "Cursor readouts. If (byte[a1+11]&0x20)==0: y1=(i32[a1+164]>>16)+(i32[a1+10]>>16); sub_536A10(a2,y1) twice; sub_49F990 colour = -1 if word[a1+172]==2 else -13305387 (0xFF34F9D5). Always y2=(i32[a1+156]>>16)+(i32[a1+10]>>16); sub_536A10(a2,y2) twice; colour = -1 if word[a1+172]==1 else -13305387. Returns the last sub_49F990 result.",
        test: "r632kj_47aa90_cursor_rows",
    },
    R632KjFn {
        name: "sub_4F17C0",
        ea: 0x004F_17C0,
        size: 623,
        sha256: "91ed6f33366f25fcddd3acc3d9538142398fb315b0aa6cb0c7fdeb06dffa305c",
        fnv64: 0x2AB6_0D3F_3E2F_EB2F,
        semantic: "Record picker. Copies 16-byte descriptor 8244E0/8244E4/(low word 8244E8) and byte 5BD05C into the local, word 823F3C=0, v19=4F2830(a4). If dword_823E00!=a4: call 557120 when old owner nonzero, clear 823E00, call 556FD0(0,&desc,v17); nonzero sets 823E00=v18 and continues, zero returns &word_823F3C. Common: if a3!=0 call 54A6A0; 557160(&v26,4F2A20)!=0 -> if a3 call 54A740 and when (i32[823F3A]>>16)>1 selection-sort the 64-byte records at 823F40 ascending with strcmp (disasm call 54A970 compares the running string copy with record[i]; decompiler's v4=0 is a lost register); when 557160==0 and a3 call 54A740. End: dword_5C3998=16, return &word_823F3C. Dump: 823E00=823F3A=823F3C=0, 8244E0=E4=E8=0, 5BD05C=0, 5C3998=0.",
        test: "r632kj_4f17c0_sort_and_state",
    },
    R632KjFn {
        name: "sub_43DF50",
        ea: 0x0043_DF50,
        size: 626,
        sha256: "f5c501f6f8f28faa714fcf371dfa5591a80f67a4b381410bcb14dc816d044ec4",
        fnv64: 0x2B15_8113_A60F_49A2,
        semantic: "Mode dispatcher: slot=(7C4BEC==1 ? a1&1 : 0); ptr=661950[slot]; kind=ptr?*ptr:0. Return 16 early when ptr!=0 and kind==16. Return *(ptr+8) early when it differs from 661D10[slot] (mode<=1) or from 661A88[7C4D24] (mode>1). Then mode>1 && kind==17 -> 43DB90(slot,660EF0[0]); else mode==1 && (byte[661B88[slot]+504]&1) && dword[661B88[slot]+684]==3 -> 43DB90(slot,5B03B4[kind]); else kind!=19 -> v9=660EF0[kind], 43BF60(v9,slot,...), and if 43BF60 leaves *ptr==19 return 43DEA0(slot,v9). Always: kind==19 -> 43DB90(slot,*(ptr+368)); kind>6 -> 43DB90(slot,660EF0[0]); kind==9 -> 43A740(slot); return 43DEA0(slot, kind or 0). Dump: 7C4BEC=0, slot0 ptr 65B030 kind=2 field8=661D98 == 661D10[0], so 43BF60(660EF0[2]=1) then 43DEA0(0,2).",
        test: "r632kj_43df50_branch_plan",
    },
    R632KjFn {
        name: "sub_50ED00",
        ea: 0x0050_ED00,
        size: 630,
        sha256: "125cfc3b8ab058bcb9ade034578cea25203f8901d97db08a961be64618b368b2",
        fnv64: 0x6EE0_A16C_947E_D386,
        semantic: "Writes byte 5BED11=63 and 5BED10=0xFF first. If *(v5+460) and *(v5+464) are both nonzero: even (8287C0&1)==0 path computes f32 v7=1.0-current/total and stores 5BED10=fistp.round_nearest_even(v7*255.0f32), 5BED11=same(63.0*v7); odd path: if 853B5C != *(v5+2328) ++*(v5+2324), *(v5+2328)=853B5C, and returns v5 early when (byte[v5+2324]&1)!=0 && 853B24==0. Continue: switch *(v5+2308): 0..3 falls into the membership chain sub_4EDAE0(*(v5+2584), ':TB'/':LB'/':MB'/':HB') -> 50DD60(v5,v6,arg,local) with arg 0..3 (sel3: TB->3 else LB->2; sel2: LB->2 else MB->1; sel1: MB->1 else HB->0; sel0: HB->0 else MB->1 else LB->2 else TB->3 else return); sel>3 returns. If 8287C8==0 copy local[0..2] to local[2..4] and 522F70(local[0],local[1]); then 4EFEA0(v6,&local,f32[v5+2312]-flt_86FA94). Dump: 5BED10=0xFF,5BED11=0x3F, 8287C0=8,8287C8=1,853B24=0, 59E3EF=255.0,86FA94=0.",
        test: "r632kj_50ed00_fade_tier_timer",
    },
    R632KjFn {
        name: "sub_431DF0",
        ea: 0x0043_1DF0,
        size: 632,
        sha256: "43ba2231ee2195798017361014357e7aa0ac2bc96db790f80796444cb4bff21b",
        fnv64: 0xDC41_66E1_90AD_96EE,
        semantic: "BIGF builder (no globals). Requires 431D40's magic *a2==0x42494746 (else size 0), 431B20 count>=1, v15=16+sum(strlen(name)+9)>=0x10, v16+v15<=a3 with v16=431DA0=sum of node sizes (0 if any node size is zero); memset(a1,0,a3). Per node (name at +0, size +32, data +36, next +40): descriptor at a1+16..: BE u32 offset (data cursor - a1, starts a1+v15), BE u32 size, NUL-terminated name; data copied at a1+v15 advancing by size; descriptor advances 8+strlen(name)+1; count++. Then BE u32 header: 0x42494746 byte-reversed by 4317D0 -> 'BIGF' bytes at a1+0, a3 at +4, count at +8, v15 at +12. Returns 1.",
        test: "r632kj_431df0_build_header",
    },
    R632KjFn {
        name: "sub_4BCF40",
        ea: 0x004B_CF40,
        size: 632,
        sha256: "bf43196e648ce6b873b3958de8973c7065b3960075a3b30f4212d7771a4d2584",
        fnv64: 0x8B08_6C7F_50A9_A556,
        semantic: "Racer stats card, float-max highlight; dword_7C4BF4==3 returns. v7=w44+w84+w45+w46, v6=w48+w7, v8=w47+1. Card lookup for i<(i32[a1+96]>>16) via sub_4A5850(0,(i32[a1+160]>>16)+i,0,0); card[684]==4 draws nothing; else title font5 at x=v7+v8/2,y=v6+8 colour 0xFF34F9D5; n=dword_7C4CEC(2); best=first argmax over j<n of float card[636+4j] > 0.0 (init 0.0, strict >); rows j<n: y=v6+24+15j, numeric font4 at x=v7+v8-8, '%d)' font3 at x=v7+8, colour -1 if j==best else 0xFF1A7C6B. When sub_4EC990()==0 adds w48 to v6 and retries, otherwise returns the sub_4A5850 result. Dump: 7C4BF4=0, 7C4CEC=2.",
        test: "r632kj_4bcf40_float_max_rows",
    },
    R632KjFn {
        name: "sub_4C37A0",
        ea: 0x004C_37A0,
        size: 635,
        sha256: "f0f3e7a2fb19cf2ac7327a9bf5ca753eef3cec03f60dfd95b4b46c80d2c004ee",
        fnv64: 0x5571_8718_99D8_DCDF,
        semantic: "Mode->resource mapping on dword_7C4CE4 (jump table 4C3748, >0x12 default). Store *(a1+20)=473410(code) or literal: m0/1 a2?12:22; m2 20/503; m3 20/501; m4 32/22; m5 36/22; m6 32/501; m10/14 32/500; m11/15 36/502; m12/16 20/503; m13/17 12/501; m18 36/503; default 500. Then +32=1, +28=8, +24=0, +108=4C30B0(); 40A4C0 then 54D020 with EBX=0xB/ECX=7; rep movsd copies 7 dwords 5BA268.. to +60 (0x3F800000,0,0x3F800000 x5); +32=dword_7C4B48(1), +44..56=dword_7C4B54..60(0), +88/+92/+96=5C3A30/34/38(0), +36=0; return a1.",
        test: "r632kj_4c37a0_resource_map",
    },
    R632KjFn {
        name: "sub_432BC0",
        ea: 0x0043_2BC0,
        size: 638,
        sha256: "dfb99db0052bc68a28aab2043a64c8572a5b31fdae23d8ca79caaec1fe3e48bb",
        fnv64: 0xCFBA_A16B_2340_2ED2,
        semantic: "Bounds builder. If dword_64F194!=0: 64F1A8=545990(64F194,96*count); 547C8C(0,96*count); for i<count: rec=64F1A8+96i, obj=64F198+52i; rec+92=0; if obj[8]!=0 && obj[0]==3: obj[0]=5; rec+48=(dword_7C4CE4==3); rec+92=obj[7]; obj[7]=96i+base; over obj[8] points at *(obj+36): min/max xyz; rec+56/60/64=(max-min)*0.5 with double 592859=0.5. Other objects untouched. Dump: 64F194=8 (dialog 0), 7C4CE4=0, 592859=0.5 bits 000000000000e03f.",
        test: "r632kj_432bc0_bounds",
    },
    R632KjFn {
        name: "sub_505090",
        ea: 0x0050_5090,
        size: 642,
        sha256: "3feb2d07f80d5e02a62e5e5e2086db65882b2f8bdce5190f2da75310ba292bcc",
        fnv64: 0x525B_8D63_E27E_E2A1,
        semantic: "Init. 546540(); if dword_5C3908==0: setenv 5 names to empty with overwrite=1 (SST_VIDEO_24BPP,FX_GLIDE_SHAMELESS_PLUG,FX_GLIDE_NO_SPLASH,SST_DUALHEAD,SSTV2_DUALHEAD at 59C8AB/BC/D6/EB/FA); if getenv('SST_RGAMMA') delete SST_{R,G,B,}GAMMA, else if getenv('SSTV2_RGAMMA') delete SSTV2_{R,G,B,}GAMMA; set-if-unset SST_SWAP_EN_WAIT_ON_VSYNC and SSTV2_SWAP_EN_WAIT_ON_VSYNC to empty (59C9D1/59C9ED, overwrite EBX=0); 55C4B0(5C3928,5C392C,5C3930). If 5C3908 still 0 return 0. Else 55C790; 548A20; 549400(5C397C); save old 5C3998, set 16, 55C940; 4BFCA0; restore 5C3998; if 5C390C==0 55CA00; 5520C0; 55CDE0; 552000(551FF0); 55D730(0,0,0); 55E3A0; return 1. Dump: 5C3908=1,5C390C=1,5C3998=0.",
        test: "r632kj_505090_env_plan",
    },
    R632KjFn {
        name: "sub_45A550",
        ea: 0x0045_A550,
        size: 646,
        sha256: "e7697788426c8762c791fc53d6f7ff983fe62f5527111fbd1c628c0eb0a72143",
        fnv64: 0x073C_E30F_609D_5251,
        semantic: "x87 transform, no calls. a3=ECX,a4=EBX,a5=stack. pos.x=a3*C[6813F8]+a4*C[6813F4]+a5*C[6813FC]+C[68143C]; pos.y=a4*C[681400]+a3*C[681404]+a5*C[681408]+C[681440]; pos.z=a4*C[68140C]+a3*C[681410]+a5*C[681414]+C[681444]; stored to 6813C4/6813C8/6813CC even on reject. Reject (eax=0) unless pos.z<=a1[38] && -a1[38]<=pos.z && pos.x<=a1[36] && -a1[36]<=pos.x && pos.y<=a1[37] && -a1[37]<=pos.y. On accept: 681460=a2[13]*a2[36]*a4+a2[2]+a2[16]*a2[37]*a3+a2[19]*a2[38]*a5; 681464=a2[14]*a2[36]*a4+a2[3]+a2[17]*a2[37]*a3+a2[20]*a2[38]*a5; 681468=a2[15]*a2[36]*a4+a2[4]+a2[18]*a2[37]*a3+a2[21]*a2[38]*a5; return 1. Dump: all 18 coefficients/bias and 6813C4/C8/CC = 0 in 7/7 dumps.",
        test: "r632kj_45a550_transform_bounds",
    },
];

pub const R632KJ_TOTAL_BYTES: u32 = 7568;

// ---------------------------------------------------------------------------
// Dump observation tables (order = R632KJ_DUMPS; validated against the dumps)
// ---------------------------------------------------------------------------

pub struct R632KjObs32 {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R632KJ_U32_OBS: &[R632KjObs32] = &[
    R632KjObs32 {
        label: "7C4CEC",
        ea: 0x007C_4CEC,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R632KjObs32 {
        label: "679668",
        ea: 0x0067_9668,
        vals: [
            0x005C458A, 0x005C458A, 0x005C458A, 0x005C458A, 0x005C458A, 0x005C458A, 0x005C458A,
        ],
    },
    R632KjObs32 {
        label: "679664",
        ea: 0x0067_9664,
        vals: [
            0x005C45A4, 0x005C45A4, 0x005C45A4, 0x005C45A4, 0x005C45A4, 0x005C45A4, 0x005C45A4,
        ],
    },
    R632KjObs32 {
        label: "67BC70_SAV",
        ea: 0x0067_BC70,
        vals: [
            0x65766153, 0x65766153, 0x65766153, 0x65766153, 0x65766153, 0x65766153, 0x65766153,
        ],
    },
    R632KjObs32 {
        label: "823E00",
        ea: 0x0082_3E00,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "823F3A",
        ea: 0x0082_3F3A,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "823F3C",
        ea: 0x0082_3F3C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "823F40",
        ea: 0x0082_3F40,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "8244E0",
        ea: 0x0082_44E0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "8244E4",
        ea: 0x0082_44E4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "8244E8",
        ea: 0x0082_44E8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "5C3998",
        ea: 0x005C_3998,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "7C4BEC",
        ea: 0x007C_4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "7C4D24",
        ea: 0x007C_4D24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "5B03B4",
        ea: 0x005B_03B4,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KjObs32 {
        label: "5B03B8",
        ea: 0x005B_03B8,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R632KjObs32 {
        label: "5B03BC",
        ea: 0x005B_03BC,
        vals: [3, 3, 3, 3, 3, 3, 3],
    },
    R632KjObs32 {
        label: "5B03C0",
        ea: 0x005B_03C0,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R632KjObs32 {
        label: "5B03C4",
        ea: 0x005B_03C4,
        vals: [7, 7, 7, 7, 7, 7, 7],
    },
    R632KjObs32 {
        label: "5B03C8",
        ea: 0x005B_03C8,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KjObs32 {
        label: "5B03CC",
        ea: 0x005B_03CC,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KjObs32 {
        label: "5B03D0",
        ea: 0x005B_03D0,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R632KjObs32 {
        label: "660EF0_0",
        ea: 0x0066_0EF0,
        vals: [1, 1, 1, 1, 1, 0, 2],
    },
    R632KjObs32 {
        label: "660EF0_1",
        ea: 0x0066_0EF4,
        vals: [6, 6, 6, 6, 6, 0, 2],
    },
    R632KjObs32 {
        label: "660EF0_2",
        ea: 0x0066_0EF8,
        vals: [1, 1, 1, 1, 1, 0, 6],
    },
    R632KjObs32 {
        label: "661950",
        ea: 0x0066_1950,
        vals: [
            0x0065B030, 0x0065B030, 0x0065B030, 0x0065B030, 0x0065B030, 0, 0x0065B030,
        ],
    },
    R632KjObs32 {
        label: "661954",
        ea: 0x0066_1954,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "661A88",
        ea: 0x0066_1A88,
        vals: [
            0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0, 0x00661D98,
        ],
    },
    R632KjObs32 {
        label: "661A8C",
        ea: 0x0066_1A8C,
        vals: [
            0x0066286C, 0x0066286C, 0x0066286C, 0x0066286C, 0x0066286C, 0, 0x0066286C,
        ],
    },
    R632KjObs32 {
        label: "661B88",
        ea: 0x0066_1B88,
        vals: [
            0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0, 0x00661D98,
        ],
    },
    R632KjObs32 {
        label: "661B8C",
        ea: 0x0066_1B8C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "661D10",
        ea: 0x0066_1D10,
        vals: [
            0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0, 0x00661D98,
        ],
    },
    R632KjObs32 {
        label: "661D14",
        ea: 0x0066_1D14,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "65B030_KIND",
        ea: 0x0065_B030,
        vals: [2, 2, 2, 2, 2, 0, 2],
    },
    R632KjObs32 {
        label: "65B038_FIELD8",
        ea: 0x0065_B038,
        vals: [
            0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0, 0x00661D98,
        ],
    },
    R632KjObs32 {
        label: "661D98_KIND",
        ea: 0x0066_1D98,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "661D98_504",
        ea: 0x0066_1F90,
        vals: [5, 5, 5, 5, 5, 0, 5],
    },
    R632KjObs32 {
        label: "661D98_684",
        ea: 0x0066_2044,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "8287C0",
        ea: 0x0082_87C0,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R632KjObs32 {
        label: "8287C8",
        ea: 0x0082_87C8,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KjObs32 {
        label: "853B24",
        ea: 0x0085_3B24,
        vals: [0, 0, 0, 0, 0, 0, 1],
    },
    R632KjObs32 {
        label: "853B5C",
        ea: 0x0085_3B5C,
        vals: [
            0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0, 0x000001D6,
        ],
    },
    R632KjObs32 {
        label: "59E3EF",
        ea: 0x0059_E3EF,
        vals: [
            0x437F0000, 0x437F0000, 0x437F0000, 0x437F0000, 0x437F0000, 0x437F0000, 0x437F0000,
        ],
    },
    R632KjObs32 {
        label: "86FA94",
        ea: 0x0086_FA94,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "59E3D3",
        ea: 0x0059_E3D3,
        vals: [
            0x0042543A, 0x0042543A, 0x0042543A, 0x0042543A, 0x0042543A, 0x0042543A, 0x0042543A,
        ],
    },
    R632KjObs32 {
        label: "59E3D7",
        ea: 0x0059_E3D7,
        vals: [
            0x00424C3A, 0x00424C3A, 0x00424C3A, 0x00424C3A, 0x00424C3A, 0x00424C3A, 0x00424C3A,
        ],
    },
    R632KjObs32 {
        label: "59E3DB",
        ea: 0x0059_E3DB,
        vals: [
            0x00424D3A, 0x00424D3A, 0x00424D3A, 0x00424D3A, 0x00424D3A, 0x00424D3A, 0x00424D3A,
        ],
    },
    R632KjObs32 {
        label: "59E3DF",
        ea: 0x0059_E3DF,
        vals: [
            0x0042483A, 0x0042483A, 0x0042483A, 0x0042483A, 0x0042483A, 0x0042483A, 0x0042483A,
        ],
    },
    R632KjObs32 {
        label: "59E3E3",
        ea: 0x0059_E3E3,
        vals: [
            0x00424D3A, 0x00424D3A, 0x00424D3A, 0x00424D3A, 0x00424D3A, 0x00424D3A, 0x00424D3A,
        ],
    },
    R632KjObs32 {
        label: "59E3E7",
        ea: 0x0059_E3E7,
        vals: [
            0x00424C3A, 0x00424C3A, 0x00424C3A, 0x00424C3A, 0x00424C3A, 0x00424C3A, 0x00424C3A,
        ],
    },
    R632KjObs32 {
        label: "59E3EB",
        ea: 0x0059_E3EB,
        vals: [
            0x0042543A, 0x0042543A, 0x0042543A, 0x0042543A, 0x0042543A, 0x0042543A, 0x0042543A,
        ],
    },
    R632KjObs32 {
        label: "7C4BF4",
        ea: 0x007C_4BF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "7C4CE4",
        ea: 0x007C_4CE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "7C4B48",
        ea: 0x007C_4B48,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KjObs32 {
        label: "7C4B54",
        ea: 0x007C_4B54,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "7C4B58",
        ea: 0x007C_4B58,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "7C4B5C",
        ea: 0x007C_4B5C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "7C4B60",
        ea: 0x007C_4B60,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "5BA268",
        ea: 0x005B_A268,
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R632KjObs32 {
        label: "5BA26C",
        ea: 0x005B_A26C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "5BA270",
        ea: 0x005B_A270,
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R632KjObs32 {
        label: "5BA274",
        ea: 0x005B_A274,
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R632KjObs32 {
        label: "5BA278",
        ea: 0x005B_A278,
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R632KjObs32 {
        label: "5BA27C",
        ea: 0x005B_A27C,
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R632KjObs32 {
        label: "5BA280",
        ea: 0x005B_A280,
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R632KjObs32 {
        label: "5C3A30",
        ea: 0x005C_3A30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "5C3A34",
        ea: 0x005C_3A34,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "5C3A38",
        ea: 0x005C_3A38,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "64F194",
        ea: 0x0064_F194,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R632KjObs32 {
        label: "64F198",
        ea: 0x0064_F198,
        vals: [
            0x05DAE735, 0x0341E735, 0x034CE735, 0x0343E735, 0x0341E735, 0, 0x0339E735,
        ],
    },
    R632KjObs32 {
        label: "64F1A8",
        ea: 0x0064_F1A8,
        vals: [
            0x05BAD740, 0x0321D740, 0x032CD740, 0x0323D740, 0x0321D740, 0, 0x0319D740,
        ],
    },
    R632KjObs32 {
        label: "592859",
        ea: 0x0059_2859,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "59285D",
        ea: 0x0059_285D,
        vals: [
            0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000,
        ],
    },
    R632KjObs32 {
        label: "5C3908",
        ea: 0x005C_3908,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KjObs32 {
        label: "5C390C",
        ea: 0x005C_390C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R632KjObs32 {
        label: "6813C4",
        ea: 0x0068_13C4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "6813C8",
        ea: 0x0068_13C8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "6813CC",
        ea: 0x0068_13CC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "6813F4",
        ea: 0x0068_13F4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "6813F8",
        ea: 0x0068_13F8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "6813FC",
        ea: 0x0068_13FC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "681400",
        ea: 0x0068_1400,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "681404",
        ea: 0x0068_1404,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "681408",
        ea: 0x0068_1408,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "68140C",
        ea: 0x0068_140C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "681410",
        ea: 0x0068_1410,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "681414",
        ea: 0x0068_1414,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "68143C",
        ea: 0x0068_143C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "681440",
        ea: 0x0068_1440,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "681444",
        ea: 0x0068_1444,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "681460",
        ea: 0x0068_1460,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "681464",
        ea: 0x0068_1464,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R632KjObs32 {
        label: "681468",
        ea: 0x0068_1468,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
];

pub struct R632KjObs8 {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u8; 7],
}

pub const R632KJ_U8_OBS: &[R632KjObs8] = &[
    R632KjObs8 {
        label: "5BD05C",
        ea: 0x005B_D05C,
        vals: [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    },
    R632KjObs8 {
        label: "5BED10",
        ea: 0x005B_ED10,
        vals: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
    },
    R632KjObs8 {
        label: "5BED11",
        ea: 0x005B_ED11,
        vals: [0x3F, 0x3F, 0x3F, 0x3F, 0x3F, 0x3F, 0x3F],
    },
];

pub const R632KJ_COLOR_HIGHLIGHT: i32 = -1;
pub const R632KJ_COLOR_ROW: i32 = -15_041_429; // 0xFF1A7C6B
pub const R632KJ_COLOR_TITLE: i32 = -13_305_387; // 0xFF34F9D5

// ---------------------------------------------------------------------------
// sub_4BD1C0 / sub_4BCF40 -- racer stats cards
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632KjStatsDims {
    pub w7: i32,
    pub w44: i32,
    pub w45: i32,
    pub w46: i32,
    pub w47: i32,
    pub w48: i32,
    pub w84: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632KjStatsRow {
    pub index: i32,
    pub y: i32,
    pub index_x: i32,
    pub value_x: i32,
    pub color: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R632KjStatsLayout {
    pub title_x: i32,
    pub title_y: i32,
    pub rows: Vec<R632KjStatsRow>,
}

/// `sub_4BD1C0`: integer-min variant.  `card[684]==4` skips all drawing (returns
/// the card pointer); an empty `values` slice is not a snapshot shape (the dump
/// has `dword_7C4CEC == 2`).
pub fn r632kj_4bd1c0_rows(
    d: &R632KjStatsDims,
    kind684: i32,
    values: &[i32],
) -> Option<R632KjStatsLayout> {
    if kind684 == 4 {
        return None;
    }
    let v8 = d.w44 + d.w84 + d.w45;
    let v7 = d.w48 + d.w7;
    let v9 = d.w46 + 1;
    let mut best = 0usize;
    let mut best_v = values.first().copied().unwrap_or(0);
    for (j, &v) in values.iter().enumerate() {
        if v < best_v {
            best_v = v;
            best = j;
        }
    }
    let mut rows = Vec::with_capacity(values.len());
    for j in 0..values.len() {
        rows.push(R632KjStatsRow {
            index: j as i32,
            y: v7 + 24 + 15 * j as i32,
            index_x: v8 + 8,
            value_x: v8 + v9 - 8,
            color: if j == best {
                R632KJ_COLOR_HIGHLIGHT
            } else {
                R632KJ_COLOR_ROW
            },
        });
    }
    Some(R632KjStatsLayout {
        title_x: v8 + v9 / 2,
        title_y: v7 + 8,
        rows,
    })
}

/// `sub_4BCF40`: float-max variant; `mode_7c4bf4 == 3` returns before drawing.
pub fn r632kj_4bcf40_rows(
    mode_7c4bf4: i32,
    d: &R632KjStatsDims,
    kind684: i32,
    values: &[f32],
) -> Option<R632KjStatsLayout> {
    if mode_7c4bf4 == 3 || kind684 == 4 {
        return None;
    }
    let base_x = d.w44 + d.w84 + d.w45 + d.w46;
    let base_y = d.w48 + d.w7;
    let v8 = d.w47 + 1;
    let mut best: Option<usize> = None;
    let mut best_v = 0.0f32;
    for (j, &v) in values.iter().enumerate() {
        if v > best_v {
            best_v = v;
            best = Some(j);
        }
    }
    let mut rows = Vec::with_capacity(values.len());
    for j in 0..values.len() {
        rows.push(R632KjStatsRow {
            index: j as i32,
            y: base_y + 24 + 15 * j as i32,
            index_x: base_x + 8,
            value_x: base_x + v8 - 8,
            color: if best == Some(j) {
                R632KJ_COLOR_HIGHLIGHT
            } else {
                R632KJ_COLOR_ROW
            },
        });
    }
    Some(R632KjStatsLayout {
        title_x: base_x + v8 / 2,
        title_y: base_y + 8,
        rows,
    })
}

// ---------------------------------------------------------------------------
// sub_450590 -- replay record validation
// ---------------------------------------------------------------------------

/// Verbatim expected `(type, size)` pairs read by the seven `4535A0(i)` calls,
/// in call order: i = 6, 5, 0, 1, 2, 3, 4.  For i=6 and i=5 only the type is
/// compared; the remaining four rows are checked as `(type, size)` pairs.
pub const R632KJ_450590_RECORDS: [(u32, u32); 7] = [
    (4, 0),
    (2, 0),
    (0x0008_0001, 0x28),
    (8, 0xA8),
    (1, 0x0C),
    (7, 0x22B0),
    (5, 0xAC),
];

/// Pair (type, size) compared only on i=6 and i=5; compare both on i>=2.
pub const R632KJ_450590_CHECK_SIZE_FROM: usize = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R632Kj450590Outcome {
    pub ret: i32,
    pub call_450800: bool,
    pub close_both: bool,
    pub notices_453800: Vec<u8>,
    pub zero_679664: bool,
}

/// `sub_450590` record stage: `records[t]` is the `(type, size)` returned by
/// `4535A0(order[t])` where `order = [6,5,0,1,2,3,4]`; `failed_read` is the
/// index into `order` (if any) whose `4535A0` returned 0.
pub fn r632kj_450590_validate(
    records: &[(u32, u32); 7],
    failed_read: Option<usize>,
) -> R632Kj450590Outcome {
    let mut out = R632Kj450590Outcome::default();
    if failed_read.is_some() {
        out.call_450800 = true;
        return out;
    }
    for (idx, &(ty, sz)) in records.iter().enumerate() {
        let expect = R632KJ_450590_RECORDS[idx];
        if idx == 0 {
            if ty != expect.0 {
                out.close_both = true;
                out.zero_679664 = true;
                return out;
            }
        } else if idx == 1 {
            if ty != expect.0 {
                out.call_450800 = true;
                return out;
            }
        } else if idx == 2 {
            if ty != expect.0 || sz != expect.1 {
                out.notices_453800.extend(0..=4);
            }
        } else {
            let slot = (idx - 2) as u8;
            if ty != expect.0 || (idx >= R632KJ_450590_CHECK_SIZE_FROM && sz != expect.1) {
                out.notices_453800.push(slot);
            }
        }
    }
    out.ret = 1;
    out
}

// ---------------------------------------------------------------------------
// sub_47AA90 -- two 16.16 cursor rows
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R632KjCursorEvent {
    Scroll(i32),
    Color(i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632KjCursorState {
    pub flags11: u8,
    pub word10: i32,
    pub word156: i32,
    pub word164: i32,
    pub kind172: u16,
}

const R632KJ_CURSOR_FLAG: u8 = 0x20;

pub fn r632kj_47aa90_cursor(s: &R632KjCursorState) -> Vec<R632KjCursorEvent> {
    let base = s.word10 >> 16;
    let mut ev = Vec::new();
    if s.flags11 & R632KJ_CURSOR_FLAG == 0 {
        let y = (s.word164 >> 16) + base;
        ev.push(R632KjCursorEvent::Scroll(y));
        ev.push(R632KjCursorEvent::Scroll(y));
        ev.push(R632KjCursorEvent::Color(if s.kind172 == 2 {
            -1
        } else {
            -13_305_387
        }));
    }
    let y = (s.word156 >> 16) + base;
    ev.push(R632KjCursorEvent::Scroll(y));
    ev.push(R632KjCursorEvent::Scroll(y));
    ev.push(R632KjCursorEvent::Color(if s.kind172 == 1 {
        -1
    } else {
        -13_305_387
    }));
    ev
}

// ---------------------------------------------------------------------------
// sub_4F17C0 -- owner handoff and 64-byte record selection sort
// ---------------------------------------------------------------------------

/// Sort the record names the way the function does at `0x4F1922..0x4F19CE`
/// (selection sort; swap only when the best index moved).  Returns the number
/// of swaps.
pub fn r632kj_4f17c0_sort(records: &mut [String]) -> usize {
    let mut swaps = 0usize;
    let n = records.len();
    for i in 0..n {
        let mut best = i;
        for j in (i + 1)..n {
            if records[j] < records[best] {
                best = j;
            }
        }
        if best != i {
            records.swap(i, best);
            swaps += 1;
        }
    }
    swaps
}

/// Owner handoff at `0x4F1814..0x4F1875`: when the requested owner is already
/// current neither `557120` nor `556FD0` runs.  Otherwise the old owner (if
/// nonzero) is released before the load; a failed load leaves the owner zero.
pub fn r632kj_4f17c0_owner(owner_823e00: u32, a4: u32, load_ok: bool) -> (u32, bool) {
    if owner_823e00 == a4 {
        return (owner_823e00, false);
    }
    let released = owner_823e00 != 0;
    if load_ok {
        (a4, released)
    } else {
        (0, released)
    }
}

// ---------------------------------------------------------------------------
// sub_43DF50 -- dispatcher plan
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R632Kj43df50Input {
    pub mode_7c4bec: i32,
    pub al: u8,
    pub ptr_kind: Option<u32>,
    pub ptr_field8: u32,
    pub table_d10: u32,
    pub table_a88: u32,
    pub byte504: u8,
    pub dword684: u32,
    pub ptr368: u32,
    /// True when the `43BF60` call leaves `*ptr == 19` (checked at 0x43E0D3).
    pub bf60_sets_kind19: bool,
    pub e0: [u32; 16],
    pub b03b4: [u32; 16],
}

impl Default for R632Kj43df50Input {
    fn default() -> Self {
        Self {
            mode_7c4bec: 0,
            al: 0,
            ptr_kind: None,
            ptr_field8: 0,
            table_d10: 0,
            table_a88: 0,
            byte504: 0,
            dword684: 0,
            ptr368: 0,
            bf60_sets_kind19: false,
            e0: R632KJ_660EF0_PAIRFINAL,
            b03b4: R632KJ_5B03B4_PAIRFINAL,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R632Kj43df50Plan {
    pub slot: usize,
    /// When set, the function returns this value (dereferenced `*(ptr+8)` or 16)
    /// without any of the dispatch calls below.
    pub early_result: Option<u32>,
    /// Ordered `(slot, arg)` pairs passed to `43DB90`.
    pub switches: Vec<(u32, u32)>,
    /// Argument `v9` passed to `43BF60`.
    pub call_43bf60: Option<u32>,
    pub call_43a740: bool,
    pub call_43dea0: Option<u32>,
}

pub const R632KJ_660EF0_PAIRFINAL: [u32; 16] = [1, 6, 1, 2, 1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1];
pub const R632KJ_5B03B4_PAIRFINAL: [u32; 16] = [1, 2, 3, 4, 7, 1, 1, 8, 1, 1, 1, 1, 1, 1, 1, 1];

pub fn r632kj_43df50_plan(x: &R632Kj43df50Input) -> R632Kj43df50Plan {
    let slot = if x.mode_7c4bec == 1 {
        usize::from(x.al & 1)
    } else {
        0
    };
    let mut plan = R632Kj43df50Plan {
        slot,
        ..Default::default()
    };
    let kind = x.ptr_kind;
    if kind == Some(16) {
        plan.early_result = Some(16);
        return plan;
    }
    let field8_ok = if x.mode_7c4bec <= 1 {
        x.ptr_field8 == x.table_d10
    } else {
        x.ptr_field8 == x.table_a88
    };
    if !field8_ok {
        plan.early_result = Some(x.ptr_field8);
        return plan;
    }
    if x.mode_7c4bec > 1 && kind == Some(17) {
        plan.switches.push((slot as u32, x.e0[0]));
    } else if x.mode_7c4bec == 1 && (x.byte504 & 1) != 0 && x.dword684 == 3 {
        let k = kind.unwrap_or(0) as usize;
        plan.switches.push((slot as u32, x.b03b4[k & 15]));
    } else if kind != Some(19) {
        let k = kind.unwrap_or(0) as usize;
        let v9 = x.e0[k & 15];
        plan.call_43bf60 = Some(v9);
        if x.bf60_sets_kind19 {
            plan.call_43dea0 = Some(v9);
            return plan;
        }
    }
    if kind == Some(19) {
        plan.switches.push((slot as u32, x.ptr368));
    }
    if kind.is_some_and(|k| k > 6) {
        plan.switches.push((slot as u32, x.e0[0]));
    }
    if kind == Some(9) {
        plan.call_43a740 = true;
    }
    plan.call_43dea0 = Some(kind.unwrap_or(0));
    plan
}

// ---------------------------------------------------------------------------
// sub_50ED00 -- fade bytes, tier lookup chain, timer fold
// ---------------------------------------------------------------------------

/// The two bytes after the initial store at 0x50ED10..0x50ED1A.
pub const R632KJ_50ED00_INIT: (u8, u8) = (0xFF, 0x3F);

/// Fade branch (even `dword_8287C0`): x87 f32 `v7 = 1.0 - current/total`,
/// then `fistp` (round to nearest even) of `v7 * fade_max` and `63 * v7`.
/// `None` when either counter is zero (the bytes then retain `R632KJ_50ED00_INIT`).
pub fn r632kj_50ed00_fade(current: i32, total: i32, fade_max: f32) -> Option<(u8, u8)> {
    if current == 0 || total == 0 {
        return None;
    }
    let v7 = (1.0f64 - current as f64 / total as f64) as f32;
    let b10 = (f64::from(v7) * f64::from(fade_max)).round_ties_even() as i32 as u8;
    let b11 = (63.0f64 * f64::from(v7)).round_ties_even() as i32 as u8;
    Some((b10, b11))
}

/// Membership-lookup chain after the 0..=3 switch on `*(v5+2308)`:
/// the four flags are the results of `sub_4EDAE0(*(v5+2584), str) >= 0` for
/// `:TB`, `:LB`, `:MB`, `:HB`.  Returns the `50DD60` selector argument.
pub fn r632kj_50ed00_tier(
    selector: i32,
    has_tb: bool,
    has_lb: bool,
    has_mb: bool,
    has_hb: bool,
) -> Option<u8> {
    fn tail(tb: bool, lb: bool, mb: bool, hb: bool) -> Option<u8> {
        if hb {
            Some(0)
        } else if mb {
            Some(1)
        } else if lb {
            Some(2)
        } else if tb {
            Some(3)
        } else {
            None
        }
    }
    match selector {
        0 => tail(has_tb, has_lb, has_mb, has_hb),
        1 => {
            if has_mb {
                Some(1)
            } else {
                tail(has_tb, has_lb, has_mb, has_hb)
            }
        }
        2 => {
            if has_lb {
                Some(2)
            } else if has_mb {
                Some(1)
            } else {
                tail(has_tb, has_lb, has_mb, has_hb)
            }
        }
        3 => {
            if has_tb {
                Some(3)
            } else if has_lb {
                Some(2)
            } else if has_mb {
                Some(1)
            } else {
                tail(has_tb, has_lb, has_mb, has_hb)
            }
        }
        _ => None,
    }
}

/// Odd `dword_8287C0` timer fold at 0x50ED49..0x50ED8B.  Returns true when the
/// caller continues into the tier chain, false when the function returns early.
pub fn r632kj_50ed00_timer(
    counter: &mut u32,
    last_seen: &mut i32,
    now: i32,
    gate_853b24: bool,
) -> bool {
    if now != *last_seen {
        *counter = counter.wrapping_add(1);
    }
    *last_seen = now;
    (*counter & 1) == 0 || gate_853b24
}

// ---------------------------------------------------------------------------
// sub_431DF0 -- BIGF payload builder
// ---------------------------------------------------------------------------

pub const R632KJ_BIGF_MAGIC: u32 = 0x4249_4746; // 1112098630, reversed to "BIGF"

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632KjBigtNode<'a> {
    pub name: &'a str,
    pub data: &'a [u8],
}

/// `sub_431DF0`: `magic` is `*a2` (the `431D40` gate), `a3` the output capacity.
/// Returns the `a3`-byte buffer on success; `None` for the three reject
/// preconditions (magic mismatch, zero nodes, header+payload overflow).
pub fn r632kj_431df0_build(magic: u32, nodes: &[R632KjBigtNode], a3: usize) -> Option<Vec<u8>> {
    if magic != R632KJ_BIGF_MAGIC || nodes.is_empty() {
        return None;
    }
    let v15 = 16usize + nodes.iter().map(|n| n.name.len() + 9).sum::<usize>();
    let v16 = if nodes.iter().all(|n| !n.data.is_empty()) {
        nodes.iter().map(|n| n.data.len()).sum::<usize>()
    } else {
        0
    };
    if v15 < 0x10 || v16 + v15 > a3 {
        return None;
    }
    let mut buf = vec![0u8; a3];
    let count = nodes.len() as u32;
    buf[0..4].copy_from_slice(&R632KJ_BIGF_MAGIC.to_be_bytes());
    buf[4..8].copy_from_slice(&(a3 as u32).to_be_bytes());
    buf[8..12].copy_from_slice(&count.to_be_bytes());
    buf[12..16].copy_from_slice(&(v15 as u32).to_be_bytes());
    let mut cursor = 16usize;
    let mut data_cursor = v15;
    for node in nodes {
        let size = node.data.len() as u32;
        buf[cursor..cursor + 4].copy_from_slice(&(data_cursor as u32).to_be_bytes());
        buf[cursor + 4..cursor + 8].copy_from_slice(&size.to_be_bytes());
        let name = node.name.as_bytes();
        buf[cursor + 8..cursor + 8 + name.len()].copy_from_slice(name);
        buf[cursor + 8 + name.len()] = 0;
        buf[data_cursor..data_cursor + node.data.len()].copy_from_slice(node.data);
        data_cursor += node.data.len();
        cursor += 8 + name.len() + 1;
    }
    Some(buf)
}

// ---------------------------------------------------------------------------
// sub_4C37A0 -- mode resource map and post-switch constants
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R632KjResource {
    /// `sub_473410(code)` call result.
    Code(i32),
    /// Literal 500..503 stored directly.
    Literal(i32),
}

pub fn r632kj_4c37a0_resource(mode: i32, a2_nonzero: bool) -> R632KjResource {
    use R632KjResource::{Code, Literal};
    match mode {
        0 | 1 => Code(if a2_nonzero { 12 } else { 22 }),
        2 => {
            if a2_nonzero {
                Code(20)
            } else {
                Literal(503)
            }
        }
        3 => {
            if a2_nonzero {
                Code(20)
            } else {
                Literal(501)
            }
        }
        4 => Code(if a2_nonzero { 32 } else { 22 }),
        5 => Code(if a2_nonzero { 36 } else { 22 }),
        6 => {
            if a2_nonzero {
                Code(32)
            } else {
                Literal(501)
            }
        }
        10 | 14 => {
            if a2_nonzero {
                Code(32)
            } else {
                Literal(500)
            }
        }
        11 | 15 => {
            if a2_nonzero {
                Code(36)
            } else {
                Literal(502)
            }
        }
        12 | 16 => {
            if a2_nonzero {
                Code(20)
            } else {
                Literal(503)
            }
        }
        13 | 17 => {
            if a2_nonzero {
                Code(12)
            } else {
                Literal(501)
            }
        }
        18 => {
            if a2_nonzero {
                Code(36)
            } else {
                Literal(503)
            }
        }
        _ => Literal(500),
    }
}

pub const R632KJ_4C37A0_POST: [i32; 3] = [1, 8, 0]; // +32, +28, +24

/// Seven dwords copied from `0x5BA268` to `a1+0x3C` by the `rep movsd`
/// (ECX=7) at 0x4C39BE; all dumps hold 0x3F800000,0,0x3F800000 x5.
pub const R632KJ_4C37A0_COPY7: [u32; 7] = [
    0x3F80_0000,
    0,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
];

// ---------------------------------------------------------------------------
// sub_432BC0 -- bounds records
// ---------------------------------------------------------------------------

#[derive(Clone, Default, Debug, PartialEq)]
pub struct R632KjBoundsObject {
    pub kind: i32,
    pub point_count: i32,
    pub link: Option<usize>,
    pub points: Vec<[f32; 3]>,
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct R632KjBoundsRecord {
    pub flag48: i32,
    pub old_link: Option<usize>,
    pub extent: [f32; 3],
}

pub const R632KJ_BOUNDS_STRIDE_OBJ: usize = 52;
pub const R632KJ_BOUNDS_STRIDE_REC: usize = 96;
pub const R632KJ_BOUNDS_HALF: f64 = 0.5;

/// `sub_432BC0` for `count = dword_64F194`: builds `count` 96-byte records and
/// rewrites the qualifying objects (kind==3 && point_count!=0) to kind 5.
pub fn r632kj_432bc0_compute_bounds(
    objects: &mut [R632KjBoundsObject],
    count: usize,
    mode_7c4ce4: i32,
) -> Vec<R632KjBoundsRecord> {
    let mut records = vec![R632KjBoundsRecord::default(); count];
    for i in 0..count.min(objects.len()) {
        let obj = &mut objects[i];
        if obj.point_count == 0 || obj.kind != 3 {
            continue;
        }
        obj.kind = 5;
        records[i].flag48 = i32::from(mode_7c4ce4 == 3);
        records[i].old_link = obj.link;
        obj.link = Some(i);
        let n = (obj.point_count as usize).min(obj.points.len());
        if n == 0 {
            continue;
        }
        let mut lo = obj.points[0];
        let mut hi = obj.points[0];
        for p in obj.points.iter().take(n).skip(1) {
            for k in 0..3 {
                if p[k] < lo[k] {
                    lo[k] = p[k];
                }
                if p[k] > hi[k] {
                    hi[k] = p[k];
                }
            }
        }
        for k in 0..3 {
            records[i].extent[k] = ((hi[k] - lo[k]) as f64 * R632KJ_BOUNDS_HALF) as f32;
        }
    }
    records
}

// ---------------------------------------------------------------------------
// sub_505090 -- environment setup and init call order
// ---------------------------------------------------------------------------

pub const R632KJ_505090_ENV_SET: [&str; 5] = [
    "SST_VIDEO_24BPP",
    "FX_GLIDE_SHAMELESS_PLUG",
    "FX_GLIDE_NO_SPLASH",
    "SST_DUALHEAD",
    "SSTV2_DUALHEAD",
];

pub const R632KJ_505090_GAMMA_R: [&str; 4] =
    ["SST_RGAMMA", "SST_GGAMMA", "SST_BGAMMA", "SST_GAMMA"];
pub const R632KJ_505090_GAMMA_V2: [&str; 4] = [
    "SSTV2_RGAMMA",
    "SSTV2_GGAMMA",
    "SSTV2_BGAMMA",
    "SSTV2_GAMMA",
];
pub const R632KJ_505090_VSYNC: [&str; 2] =
    ["SST_SWAP_EN_WAIT_ON_VSYNC", "SSTV2_SWAP_EN_WAIT_ON_VSYNC"];

/// The ten unconditional init calls after `dword_5C3908 != 0`, in order.  The
/// first four are followed by `55CA00` when `dword_5C390C == 0`.
pub const R632KJ_505090_STEPS: [&str; 10] = [
    "55C790", "548A20", "549400", "55C940", "4BFCA0", "5520C0", "55CDE0", "552000", "55D730",
    "55E3A0",
];
pub const R632KJ_505090_OPTIONAL_STEP: &str = "55CA00";

/// Gamma group deletions: `if getenv("SST_RGAMMA")` deletes the SST list, else
/// `if getenv("SSTV2_RGAMMA")` deletes the SSTV2 list.
pub fn r632kj_505090_env_deletes(
    has_sst_rgamma: bool,
    has_sstv2_rgamma: bool,
) -> Vec<&'static str> {
    if has_sst_rgamma {
        R632KJ_505090_GAMMA_R.to_vec()
    } else if has_sstv2_rgamma {
        R632KJ_505090_GAMMA_V2.to_vec()
    } else {
        Vec::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R632Kj505090Plan {
    pub env_setup_round: bool,
    pub returns: i32,
    pub steps: Vec<&'static str>,
    pub sets_5c3998_16: bool,
    pub restores_5c3998: bool,
}

pub fn r632kj_505090_plan(
    already_configured: bool,
    env_setup_succeeds: bool,
    flag_5c390c: bool,
) -> R632Kj505090Plan {
    let configured = already_configured || env_setup_succeeds;
    let mut plan = R632Kj505090Plan {
        env_setup_round: !already_configured,
        ..Default::default()
    };
    if !configured {
        return plan;
    }
    plan.returns = 1;
    plan.sets_5c3998_16 = true;
    plan.restores_5c3998 = true;
    for (i, step) in R632KJ_505090_STEPS.iter().enumerate() {
        plan.steps.push(step);
        if i == 4 && !flag_5c390c {
            plan.steps.push(R632KJ_505090_OPTIONAL_STEP);
        }
    }
    plan
}

// ---------------------------------------------------------------------------
// sub_45A550 -- x87 box transform
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R632Kj45a550Out {
    pub pos: [f32; 3],
    pub out: [f32; 3],
    pub hit: bool,
}

/// `coeff[axis][j]` multiplies `a[j]` with `a = [a3, a4, a5]`.  Rows mirror the
/// x87 operand order:
/// row0 = [6813F8, 6813F4, 6813FC] + 68143C,
/// row1 = [681404, 681400, 681408] + 681440,
/// row2 = [681410, 68140C, 681414] + 681444.
pub fn r632kj_45a550_apply(
    coeff: &[[f32; 3]; 3],
    bias: &[f32; 3],
    bounds: &[f32; 3],
    a: &[i32; 3],
    a2: &[f32; 39],
) -> R632Kj45a550Out {
    let pos = [
        a[0] as f32 * coeff[0][0] + a[1] as f32 * coeff[0][1] + a[2] as f32 * coeff[0][2] + bias[0],
        a[0] as f32 * coeff[1][0] + a[1] as f32 * coeff[1][1] + a[2] as f32 * coeff[1][2] + bias[1],
        a[0] as f32 * coeff[2][0] + a[1] as f32 * coeff[2][1] + a[2] as f32 * coeff[2][2] + bias[2],
    ];
    let hit = !(pos[2] > bounds[2]
        || -bounds[2] > pos[2]
        || pos[0] > bounds[0]
        || -bounds[0] > pos[0]
        || pos[1] > bounds[1]
        || -bounds[1] > pos[1]);
    if !hit {
        return R632Kj45a550Out {
            pos,
            out: [0.0; 3],
            hit: false,
        };
    }
    let out = [
        a2[13] * a2[36] * a[1] as f32
            + a2[2]
            + a2[16] * a2[37] * a[0] as f32
            + a2[19] * a2[38] * a[2] as f32,
        a2[14] * a2[36] * a[1] as f32
            + a2[3]
            + a2[17] * a2[37] * a[0] as f32
            + a2[20] * a2[38] * a[2] as f32,
        a2[15] * a2[36] * a[1] as f32
            + a2[4]
            + a2[18] * a2[37] * a[0] as f32
            + a2[21] * a2[38] * a[2] as f32,
    ];
    R632Kj45a550Out {
        pos,
        out,
        hit: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dims() -> R632KjStatsDims {
        R632KjStatsDims {
            w7: 5,
            w44: 100,
            w45: 20,
            w46: 7,
            w47: 90,
            w48: 40,
            w84: 30,
        }
    }

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn r632kj_dump_tables_are_pinned() {
        assert_eq!(
            R632KJ_DUMPS,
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
        let mut total = 0u32;
        for f in &R632KJ_FUNCS {
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert!(f.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(f.semantic.len() > 40, "{}", f.name);
            assert!(f.test.starts_with("r632kj_"), "{}", f.name);
            total += u32::from(f.size);
        }
        assert_eq!(total, R632KJ_TOTAL_BYTES);
        assert_eq!(R632KJ_TOTAL_BYTES, 7568);
        assert_eq!(R632KJ_U32_OBS.len(), 93);
        assert_eq!(R632KJ_U8_OBS.len(), 3);
        for o in R632KJ_U32_OBS {
            assert_eq!(o.vals.len(), 7, "{}", o.label);
        }
        for o in R632KJ_U8_OBS {
            assert_eq!(o.vals.len(), 7, "{}", o.label);
        }
        // The dump-pinned globals that drive the dispatch tables.
        let e0 = R632KJ_U32_OBS
            .iter()
            .find(|o| o.label == "660EF0_0")
            .unwrap();
        assert_eq!(e0.vals, [1, 1, 1, 1, 1, 0, 2]);
        let b = R632KJ_U32_OBS.iter().find(|o| o.label == "5B03B4").unwrap();
        assert_eq!(b.vals, [1; 7]);
        let s = R632KJ_U32_OBS.iter().find(|o| o.label == "5B03C4").unwrap();
        assert_eq!(s.vals, [7; 7]);
        let c = R632KJ_U32_OBS.iter().find(|o| o.label == "5B03D0").unwrap();
        assert_eq!(c.vals, [8; 7]);
        let o = R632KJ_U32_OBS.iter().find(|o| o.label == "7C4CEC").unwrap();
        assert_eq!(o.vals, [2; 7]);
    }

    #[test]
    fn r632kj_4bd1c0_integer_min_rows() {
        let d = dims();
        // v8 = 150, v9 = 8, v7 = 45: title (154, 53); rows y=69,84.
        let rows = r632kj_4bd1c0_rows(&d, 0, &[9, 3]).unwrap();
        assert_eq!((rows.title_x, rows.title_y), (154, 53));
        assert_eq!(
            rows.rows,
            vec![
                R632KjStatsRow {
                    index: 0,
                    y: 69,
                    index_x: 158,
                    value_x: 150,
                    color: R632KJ_COLOR_ROW
                },
                R632KjStatsRow {
                    index: 1,
                    y: 84,
                    index_x: 158,
                    value_x: 150,
                    color: R632KJ_COLOR_HIGHLIGHT
                },
            ]
        );
        let cases: &[(&[i32], usize)] = &[(&[5, 3], 1), (&[3, 3], 0), (&[-7, -9], 1)];
        for &(vals, best) in cases {
            let g = r632kj_4bd1c0_rows(&d, 0, vals).unwrap();
            for (j, row) in g.rows.iter().enumerate() {
                let want = if j == best {
                    R632KJ_COLOR_HIGHLIGHT
                } else {
                    R632KJ_COLOR_ROW
                };
                assert_eq!(row.color, want, "{vals:?} row {j}");
            }
        }
        assert!(r632kj_4bd1c0_rows(&d, 4, &[1, 2]).is_none());
    }

    #[test]
    fn r632kj_4bcf40_float_max_rows() {
        let d = dims();
        // base_x = 157, base_y = 45, v8 = 91: title x=202, y=53; rows y=69,84.
        let rows = r632kj_4bcf40_rows(0, &d, 0, &[0.5, 2.0]).unwrap();
        assert_eq!((rows.title_x, rows.title_y), (202, 53));
        assert_eq!(
            rows.rows,
            vec![
                R632KjStatsRow {
                    index: 0,
                    y: 69,
                    index_x: 165,
                    value_x: 240,
                    color: R632KJ_COLOR_ROW
                },
                R632KjStatsRow {
                    index: 1,
                    y: 84,
                    index_x: 165,
                    value_x: 240,
                    color: R632KJ_COLOR_HIGHLIGHT
                },
            ]
        );
        // equal values keep the first (strict > against 0.0 means first positive).
        let rows = r632kj_4bcf40_rows(0, &d, 0, &[1.0, 1.0]).unwrap();
        assert_eq!(rows.rows[0].color, R632KJ_COLOR_HIGHLIGHT);
        assert_eq!(rows.rows[1].color, R632KJ_COLOR_ROW);
        // With no value > 0.0 the original never stores the best index (stack
        // garbage).  The model encodes that as "no highlight".
        let rows = r632kj_4bcf40_rows(0, &d, 0, &[-1.0, -2.0]).unwrap();
        assert_eq!(rows.rows[0].color, R632KJ_COLOR_ROW);
        assert_eq!(rows.rows[1].color, R632KJ_COLOR_ROW);
        assert!(r632kj_4bcf40_rows(3, &d, 0, &[1.0]).is_none());
        assert!(r632kj_4bcf40_rows(0, &d, 4, &[1.0]).is_none());
    }

    #[test]
    fn r632kj_450590_record_validation() {
        let good: [(u32, u32); 7] = R632KJ_450590_RECORDS;
        let out = r632kj_450590_validate(&good, None);
        assert_eq!(
            (out.ret, out.call_450800, out.close_both),
            (1, false, false)
        );
        assert!(out.notices_453800.is_empty());
        assert_eq!(out.zero_679664, false);

        let mut r = good;
        r[0].0 = 3;
        let out = r632kj_450590_validate(&r, None);
        assert_eq!((out.ret, out.close_both, out.zero_679664), (0, true, true));

        let mut r = good;
        r[1].0 = 1;
        let out = r632kj_450590_validate(&r, None);
        assert_eq!((out.ret, out.call_450800), (0, true));

        let mut r = good;
        r[2] = (0x80001, 0x29);
        let out = r632kj_450590_validate(&r, None);
        assert_eq!(out.ret, 1);
        assert_eq!(out.notices_453800, vec![0, 1, 2, 3, 4]);

        let cases: &[(usize, (u32, u32), Vec<u8>)] = &[
            (3, (9, 0xA8), vec![1]),
            (3, (8, 0xA9), vec![1]),
            (4, (2, 0x0C), vec![2]),
            (5, (7, 0x22B1), vec![3]),
            (6, (6, 0xAC), vec![4]),
        ];
        for &(idx, bad, ref want) in cases {
            let mut r = good;
            r[idx] = bad;
            let out = r632kj_450590_validate(&r, None);
            assert_eq!(out.ret, 1);
            assert_eq!(&out.notices_453800, want, "idx {idx}");
        }
        for fail in 0..7 {
            let out = r632kj_450590_validate(&good, Some(fail));
            assert_eq!((out.ret, out.call_450800), (0, true), "fail {fail}");
        }
    }

    #[test]
    fn r632kj_47aa90_cursor_rows() {
        use R632KjCursorEvent::{Color, Scroll};
        let base = R632KjCursorState {
            flags11: 0,
            word10: 0x0012_0000,
            word156: 0x0005_0000,
            word164: 0x0003_0000,
            kind172: 0,
        };
        assert_eq!(
            r632kj_47aa90_cursor(&base),
            vec![
                Scroll(21),
                Scroll(21),
                Color(-13_305_387),
                Scroll(23),
                Scroll(23),
                Color(-13_305_387)
            ]
        );
        let cases: &[(u8, u16, usize, &[i32])] = &[
            (0, 2, 6, &[-1, -13_305_387]),
            (0, 1, 6, &[-13_305_387, -1]),
            (0x20, 2, 3, &[-13_305_387]),
            (0x20, 1, 3, &[-1]),
            (0x20, 0, 3, &[-13_305_387]),
            (0x01, 0, 6, &[-13_305_387, -13_305_387]),
        ];
        for &(flags, kind, len, want_colors) in cases {
            let s = R632KjCursorState {
                flags11: flags,
                kind172: kind,
                ..base
            };
            let ev = r632kj_47aa90_cursor(&s);
            assert_eq!(ev.len(), len, "flags {flags:#x} kind {kind}");
            let colors: Vec<i32> = ev
                .iter()
                .filter_map(|e| match e {
                    Color(c) => Some(*c),
                    _ => None,
                })
                .collect();
            assert_eq!(colors, want_colors, "flags {flags:#x} kind {kind}");
        }
        // 16.16 is an arithmetic shift for negative coordinates.
        let neg = R632KjCursorState {
            word10: -0x0001_0000,
            word164: 0x0003_0000,
            ..base
        };
        assert_eq!(r632kj_47aa90_cursor(&neg)[0], Scroll(2));
    }

    #[test]
    fn r632kj_4f17c0_sort_and_state() {
        let cases: &[(&[&str], &[&str], usize)] = &[
            (&["b", "a", "c"], &["a", "b", "c"], 1),
            (&["c", "b", "a"], &["a", "b", "c"], 1),
            (&["b", "c", "a"], &["a", "b", "c"], 2),
            (&["a", "b"], &["a", "b"], 0),
            (&[], &[], 0),
        ];
        for &(input, expect, swaps) in cases {
            let mut v = names(input);
            let got = r632kj_4f17c0_sort(&mut v);
            assert_eq!(got, swaps, "{input:?}");
            assert_eq!(v, names(expect), "{input:?}");
        }
        assert_eq!(r632kj_4f17c0_owner(5, 5, true), (5, false));
        assert_eq!(r632kj_4f17c0_owner(5, 4, true), (4, true));
        assert_eq!(r632kj_4f17c0_owner(5, 4, false), (0, true));
        assert_eq!(r632kj_4f17c0_owner(0, 4, true), (4, false));
        assert_eq!(r632kj_4f17c0_owner(0, 4, false), (0, false));
    }

    #[test]
    fn r632kj_43df50_branch_plan() {
        // Dump-shaped default: mode 0, slot 0, kind 2, field8 == 661D10[0].
        let base = R632Kj43df50Input {
            ptr_kind: Some(2),
            ptr_field8: 0x661D98,
            table_d10: 0x661D98,
            table_a88: 0x661D98,
            byte504: 5,
            ..Default::default()
        };
        let p = r632kj_43df50_plan(&base);
        assert_eq!(p.slot, 0);
        assert_eq!(p.call_43bf60, Some(1)); // 660EF0[2] == 1 in the dump
        assert_eq!(p.call_43dea0, Some(2));
        assert_eq!(p.switches, vec![]);
        assert!(!p.call_43a740);
        assert_eq!(p.early_result, None);

        // kind 16 returns early with 16.
        let p = r632kj_43df50_plan(&R632Kj43df50Input {
            ptr_kind: Some(16),
            ..base.clone()
        });
        assert_eq!(p.early_result, Some(16));
        assert_eq!(p.call_43dea0, None);

        // field8 mismatch returns *(ptr+8) immediately.
        let p = r632kj_43df50_plan(&R632Kj43df50Input {
            ptr_kind: Some(2),
            ptr_field8: 0x1111,
            ..base.clone()
        });
        assert_eq!(p.early_result, Some(0x1111));
        assert_eq!(p.call_43bf60, None);

        // mode>1 && kind==17: 43DB90(e0[0]) and (because kind>6) again e0[0].
        let p = r632kj_43df50_plan(&R632Kj43df50Input {
            mode_7c4bec: 2,
            ptr_kind: Some(17),
            ptr_field8: 0x661D98,
            table_a88: 0x661D98,
            ..base.clone()
        });
        assert_eq!(p.switches, vec![(0, 1), (0, 1)]);
        assert_eq!(p.call_43bf60, None);
        assert_eq!(p.call_43dea0, Some(17));

        // mode 1 picks slot = al & 1 and the 504/684 gate selects 5B03B4[kind].
        let p = r632kj_43df50_plan(&R632Kj43df50Input {
            mode_7c4bec: 1,
            al: 3,
            ptr_kind: Some(3),
            ptr_field8: 0x661D98,
            table_d10: 0x661D98,
            byte504: 1,
            dword684: 3,
            ..base.clone()
        });
        assert_eq!(p.slot, 1);
        assert_eq!(p.switches, vec![(1, 4)]); // 5B03B4[3] == 4 in the dump
        assert_eq!(p.call_43dea0, Some(3));

        // kind 19: 43DB90(ptr+368), then kind>6 -> 43DB90(e0[0]), 43DEA0(19).
        let p = r632kj_43df50_plan(&R632Kj43df50Input {
            ptr_kind: Some(19),
            ptr368: 0x2038,
            ..base.clone()
        });
        assert_eq!(p.switches, vec![(0, 0x2038), (0, 1)]);
        assert_eq!(p.call_43dea0, Some(19));

        // kind 9 records 43A740 and still returns 43DEA0(9).
        let p = r632kj_43df50_plan(&R632Kj43df50Input {
            ptr_kind: Some(9),
            ..base.clone()
        });
        assert_eq!(p.call_43bf60, Some(1)); // 660EF0[9] == 1
        assert!(p.call_43a740);
        assert_eq!(p.switches, vec![(0, 1)]);
        assert_eq!(p.call_43dea0, Some(9));

        // If 43BF60 leaves *ptr==19 the function returns 43DEA0(slot, v9) early.
        let p = r632kj_43df50_plan(&R632Kj43df50Input {
            ptr_kind: Some(2),
            bf60_sets_kind19: true,
            ..base
        });
        assert_eq!(p.call_43bf60, Some(1));
        assert_eq!(p.call_43dea0, Some(1));
        assert_eq!(p.switches, vec![]);
    }

    #[test]
    fn r632kj_50ed00_fade_tier_timer() {
        // 1.0 - current/total is computed as f32, then fistp rounds ties to even.
        let cases: &[(i32, i32, Option<(u8, u8)>)] = &[
            (1, 2, Some((128, 32))),
            (1, 4, Some((191, 47))),
            (3, 4, Some((64, 16))),
            (4, 4, Some((0, 0))),
            (1, 3, Some((170, 42))),
            (0, 5, None),
            (5, 0, None),
        ];
        for &(cur, total, want) in cases {
            assert_eq!(r632kj_50ed00_fade(cur, total, 255.0), want, "{cur}/{total}");
        }
        assert_eq!(R632KJ_50ED00_INIT, (0xFF, 0x3F));

        use Option::Some as S;
        let tier_cases: &[(i32, bool, bool, bool, bool, Option<u8>)] = &[
            (0, false, false, false, true, S(0)),
            (0, false, false, true, false, S(1)),
            (0, false, true, false, false, S(2)),
            (0, true, false, false, false, S(3)),
            (0, false, false, false, false, None),
            (1, false, false, true, true, S(1)),
            (1, false, false, false, true, S(0)),
            (1, false, false, false, false, None),
            (2, true, false, false, false, S(3)),
            (2, false, true, false, false, S(2)),
            (2, false, false, true, true, S(1)),
            (2, false, false, false, true, S(0)),
            (3, true, false, false, false, S(3)),
            (3, false, true, false, false, S(2)),
            (3, false, false, true, true, S(1)),
            (3, false, false, false, true, S(0)),
            (3, false, false, false, false, None),
            (4, true, true, true, true, None),
            (-1, true, true, true, true, None),
        ];
        for &(sel, tb, lb, mb, hb, want) in tier_cases {
            assert_eq!(r632kj_50ed00_tier(sel, tb, lb, mb, hb), want, "sel {sel}");
        }

        let mut counter = 0u32;
        let mut last = 0i32;
        assert!(r632kj_50ed00_timer(&mut counter, &mut last, 0, false));
        assert_eq!((counter, last), (0, 0));
        assert!(!r632kj_50ed00_timer(&mut counter, &mut last, 7, false));
        assert_eq!((counter, last), (1, 7));
        assert!(r632kj_50ed00_timer(&mut counter, &mut last, 8, true));
        assert_eq!((counter, last), (2, 8));
        assert!(r632kj_50ed00_timer(&mut counter, &mut last, 8, false));
        assert_eq!((counter, last), (2, 8));
    }

    #[test]
    fn r632kj_431df0_build_header() {
        let a = R632KjBigtNode {
            name: "A",
            data: &[1, 2, 3, 4],
        };
        let buf = r632kj_431df0_build(R632KJ_BIGF_MAGIC, &[a], 64).unwrap();
        assert_eq!(&buf[0..4], b"BIGF");
        assert_eq!(&buf[4..8], &64u32.to_be_bytes());
        assert_eq!(&buf[8..12], &1u32.to_be_bytes());
        assert_eq!(&buf[12..16], &26u32.to_be_bytes()); // 16 + len("A") + 9
        assert_eq!(&buf[16..20], &26u32.to_be_bytes());
        assert_eq!(&buf[20..24], &4u32.to_be_bytes());
        assert_eq!(&buf[24..26], b"A\0");
        assert_eq!(&buf[26..30], &[1, 2, 3, 4]);
        assert!(r632kj_431df0_build(R632KJ_BIGF_MAGIC, &[a], 29).is_none());

        let ab = R632KjBigtNode {
            name: "AB",
            data: &[0xAA, 0xBB, 0xCC],
        };
        let c = R632KjBigtNode {
            name: "C",
            data: &[0x11, 0x22, 0x33, 0x44, 0x55],
        };
        let buf = r632kj_431df0_build(R632KJ_BIGF_MAGIC, &[ab, c], 45).unwrap();
        assert_eq!(&buf[0..4], b"BIGF");
        assert_eq!(&buf[4..8], &45u32.to_be_bytes());
        assert_eq!(&buf[8..12], &2u32.to_be_bytes());
        assert_eq!(&buf[12..16], &37u32.to_be_bytes()); // 16+(2+9)+(1+9)
        assert_eq!(&buf[16..20], &37u32.to_be_bytes());
        assert_eq!(&buf[20..24], &3u32.to_be_bytes());
        assert_eq!(&buf[24..27], b"AB\0");
        assert_eq!(&buf[27..31], &40u32.to_be_bytes());
        assert_eq!(&buf[31..35], &5u32.to_be_bytes());
        assert_eq!(&buf[35..37], b"C\0");
        assert_eq!(
            &buf[37..45],
            &[0xAA, 0xBB, 0xCC, 0x11, 0x22, 0x33, 0x44, 0x55]
        );
        assert!(r632kj_431df0_build(R632KJ_BIGF_MAGIC, &[], 64).is_none());
        assert!(r632kj_431df0_build(R632KJ_BIGF_MAGIC, &[ab, c], 44).is_none());
        assert!(r632kj_431df0_build(0x4647_4942, &[ab, c], 64).is_none());
    }

    #[test]
    fn r632kj_4c37a0_resource_map() {
        use R632KjResource::{Code, Literal};
        // expected [(a2 != 0), (a2 == 0)] for modes 0..=18.
        let table: [(R632KjResource, R632KjResource); 19] = [
            (Code(12), Code(22)),
            (Code(12), Code(22)),
            (Code(20), Literal(503)),
            (Code(20), Literal(501)),
            (Code(32), Code(22)),
            (Code(36), Code(22)),
            (Code(32), Literal(501)),
            (Literal(500), Literal(500)),
            (Literal(500), Literal(500)),
            (Literal(500), Literal(500)),
            (Code(32), Literal(500)),
            (Code(36), Literal(502)),
            (Code(20), Literal(503)),
            (Code(12), Literal(501)),
            (Code(32), Literal(500)),
            (Code(36), Literal(502)),
            (Code(20), Literal(503)),
            (Code(12), Literal(501)),
            (Code(36), Literal(503)),
        ];
        for (mode, &(nz, z)) in table.iter().enumerate() {
            assert_eq!(
                r632kj_4c37a0_resource(mode as i32, true),
                nz,
                "mode {mode} a2!=0"
            );
            assert_eq!(
                r632kj_4c37a0_resource(mode as i32, false),
                z,
                "mode {mode} a2==0"
            );
        }
        for mode in [19, 20, -1, 100] {
            assert_eq!(
                r632kj_4c37a0_resource(mode, true),
                Literal(500),
                "mode {mode}"
            );
        }
        assert_eq!(R632KJ_4C37A0_POST, [1, 8, 0]);
        assert_eq!(R632KJ_4C37A0_COPY7[0], 0x3F80_0000);
        assert_eq!(R632KJ_4C37A0_COPY7[1], 0);
        assert_eq!(&R632KJ_4C37A0_COPY7[2..], &[0x3F80_0000; 5]);
        assert_eq!(R632KJ_BOUNDS_STRIDE_OBJ, 52);
        assert_eq!(R632KJ_BOUNDS_STRIDE_REC, 96);
    }

    #[test]
    fn r632kj_432bc0_bounds() {
        let mut objects = vec![
            R632KjBoundsObject {
                kind: 3,
                point_count: 1,
                link: None,
                points: vec![[1.0, 2.0, 3.0]],
            },
            R632KjBoundsObject {
                kind: 2,
                point_count: 2,
                link: Some(7),
                points: vec![[0.0, 0.0, 0.0], [9.0, 9.0, 9.0]],
            },
            R632KjBoundsObject {
                kind: 3,
                point_count: 2,
                link: Some(9),
                points: vec![[0.0, 0.0, 0.0], [1.0, 2.0, 3.0]],
            },
        ];
        let recs = r632kj_432bc0_compute_bounds(&mut objects, 8, 3);
        assert_eq!(recs.len(), 8);
        assert_eq!(objects[0].kind, 5);
        assert_eq!(objects[0].link, Some(0));
        assert_eq!(recs[0].flag48, 1);
        assert_eq!(recs[0].extent, [0.0, 0.0, 0.0]);
        assert_eq!(objects[1].kind, 2);
        assert_eq!(recs[1], R632KjBoundsRecord::default());
        assert_eq!(objects[2].kind, 5);
        assert_eq!(recs[2].old_link, Some(9));
        assert_eq!(objects[2].link, Some(2));
        assert_eq!(recs[2].extent, [0.5, 1.0, 1.5]);
        assert_eq!(recs[2].flag48, 1);
        for r in &recs[3..] {
            assert_eq!(*r, R632KjBoundsRecord::default());
        }
        let mut other = vec![R632KjBoundsObject {
            kind: 3,
            point_count: 2,
            link: None,
            points: vec![[0.0; 3], [2.0, 4.0, 6.0]],
        }];
        let recs = r632kj_432bc0_compute_bounds(&mut other, 1, 0);
        assert_eq!(recs[0].extent, [1.0, 2.0, 3.0]);
        assert_eq!(recs[0].flag48, 0);
        let mut skipped = vec![R632KjBoundsObject {
            kind: 3,
            point_count: 0,
            link: None,
            points: vec![],
        }];
        let recs = r632kj_432bc0_compute_bounds(&mut skipped, 1, 0);
        assert_eq!(skipped[0].kind, 3);
        assert_eq!(recs[0], R632KjBoundsRecord::default());
    }

    #[test]
    fn r632kj_505090_env_plan() {
        assert_eq!(
            R632KJ_505090_ENV_SET,
            [
                "SST_VIDEO_24BPP",
                "FX_GLIDE_SHAMELESS_PLUG",
                "FX_GLIDE_NO_SPLASH",
                "SST_DUALHEAD",
                "SSTV2_DUALHEAD"
            ]
        );
        assert_eq!(r632kj_505090_env_deletes(false, false), Vec::<&str>::new());
        assert_eq!(
            r632kj_505090_env_deletes(true, false),
            vec!["SST_RGAMMA", "SST_GGAMMA", "SST_BGAMMA", "SST_GAMMA"]
        );
        assert_eq!(
            r632kj_505090_env_deletes(false, true),
            vec![
                "SSTV2_RGAMMA",
                "SSTV2_GGAMMA",
                "SSTV2_BGAMMA",
                "SSTV2_GAMMA"
            ]
        );
        // SST_RGAMMA wins when both are present.
        assert_eq!(r632kj_505090_env_deletes(true, true).len(), 4);
        assert_eq!(
            R632KJ_505090_VSYNC,
            ["SST_SWAP_EN_WAIT_ON_VSYNC", "SSTV2_SWAP_EN_WAIT_ON_VSYNC"]
        );

        let p = r632kj_505090_plan(true, false, false);
        assert_eq!(p.returns, 1);
        assert!(!p.env_setup_round);
        assert!(p.sets_5c3998_16 && p.restores_5c3998);
        assert_eq!(p.steps.len(), 11);
        assert_eq!(p.steps[4], "4BFCA0");
        assert_eq!(p.steps[5], "55CA00");
        assert_eq!(p.steps[10], "55E3A0");

        let p = r632kj_505090_plan(true, false, true);
        assert_eq!(p.returns, 1);
        assert_eq!(p.steps.len(), 10);
        assert_eq!(
            p.steps,
            vec![
                "55C790", "548A20", "549400", "55C940", "4BFCA0", "5520C0", "55CDE0", "552000",
                "55D730", "55E3A0"
            ]
        );

        let p = r632kj_505090_plan(false, false, false);
        assert_eq!((p.returns, p.env_setup_round), (0, true));
        assert!(p.steps.is_empty());
        assert!(!p.sets_5c3998_16);

        let p = r632kj_505090_plan(false, true, true);
        assert_eq!((p.returns, p.env_setup_round), (1, true));
        assert_eq!(p.steps.len(), 10);
        assert!(!p.steps.contains(&"55CA00"));
    }

    #[test]
    fn r632kj_45a550_transform_bounds() {
        // Dump state: all coefficients and biases are zero.
        let zero = [[0.0f32; 3]; 3];
        let a2 = [0.0f32; 39];
        let o = r632kj_45a550_apply(&zero, &[0.0; 3], &[1.0, 2.0, 3.0], &[3, 4, 5], &a2);
        assert_eq!(o.pos, [0.0, 0.0, 0.0]);
        assert!(o.hit);
        assert_eq!(o.out, [0.0, 0.0, 0.0]);

        let mut a2 = [0.0f32; 39];
        a2[2] = 1.5;
        a2[3] = -2.25;
        a2[4] = 4.0;
        let o = r632kj_45a550_apply(&zero, &[0.0; 3], &[1.0, 2.0, 3.0], &[3, 4, 5], &a2);
        assert!(o.hit);
        assert_eq!(o.out, [1.5, -2.25, 4.0]);

        // Non-zero rows pin the operand order: row0 = a3*F8 + a4*F4 + a5*FC + 43C.
        let coeff = [
            [0.5f32, 0.25, 0.125],
            [0.250, 0.125, 0.5],
            [0.125, 0.5, 0.25],
        ];
        let bias = [1.0f32, -1.0, 2.0];
        let o = r632kj_45a550_apply(&coeff, &bias, &[8.0, 8.0, 8.0], &[3, 4, 5], &a2);
        assert_eq!(o.pos, [4.125, 2.75, 5.625]);
        assert!(o.hit);
        assert_eq!(o.out, [1.5, -2.25, 4.0]);

        // Reject leaves out zero but still reports the transform.
        let o = r632kj_45a550_apply(&coeff, &bias, &[1.0, 8.0, 8.0], &[3, 4, 5], &a2);
        assert_eq!(o.pos, [4.125, 2.75, 5.625]);
        assert!(!o.hit);
        assert_eq!(o.out, [0.0, 0.0, 0.0]);
        // Negative side of the symmetric bound test.
        let o = r632kj_45a550_apply(
            &coeff,
            &[-10.0, 0.0, 0.0],
            &[4.0, 8.0, 8.0],
            &[0, 0, 0],
            &a2,
        );
        assert_eq!(o.pos[0], -10.0);
        assert!(!o.hit);

        // a2 winding of the accepted output: axis row uses [36] for a4, [37] for
        // a3 and [38] for a5.
        let mut a2 = [0.0f32; 39];
        a2[36] = 2.0;
        a2[37] = 4.0;
        a2[38] = 8.0;
        a2[13] = 1.0;
        a2[16] = 0.5;
        a2[19] = 0.25;
        a2[2] = 1.0;
        a2[14] = 2.0;
        a2[17] = 1.0;
        a2[20] = 0.5;
        a2[3] = 2.0;
        a2[15] = 4.0;
        a2[18] = 0.25;
        a2[21] = 1.0;
        a2[4] = 3.0;
        let o = r632kj_45a550_apply(&coeff, &bias, &[8.0; 3], &[3, 4, 5], &a2);
        assert!(o.hit);
        // out0 = 1*2*4 + 1 + 0.5*4*3 + 0.25*8*5 = 8+1+6+10 = 25
        // out1 = 2*2*4 + 2 + 1*4*3 + 0.5*8*5 = 16+2+12+20 = 50
        // out2 = 4*2*4 + 3 + 0.25*4*3 + 1*8*5 = 32+3+3+40 = 78
        assert_eq!(o.out, [25.0, 50.0, 78.0]);
    }
}
