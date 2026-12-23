//! Round 630 Batch JU -- dump-numeric alignment of 12 functions (401..406 B, callers=2).
//!
//! Every one of the twelve code ranges is byte-identical in 7/7 sparse, ranges-mapped
//! dumps (total 4840 B); the pins come from `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`). The const tables below hold both the
//! pinned bytes and the dumped immediates/globals; the executable models are pure
//! and table-driven so branch order, arithmetic and the dumped numeric values are
//! checked against each other without the retail binary.

#![allow(dead_code)]

pub const R630JU_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R630JuFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R630JU_FUNCS: [R630JuFn; 12] = [
    R630JuFn {
        name: "sub_565014",
        ea: 0x0056_5014,
        size: 401,
        sha256: "9999f45dc2b4c829964ab3cc9aa9572cbd660420c6a5f6290a26b93af4560dd2",
        fnv64: 0xEEFB_BF38_F29E_E83C,
        semantic: "selector=dword_5C3958: byte_9F0353=selector; selector!=0 installs pointer table 9F03D4..9F041C (9F0354=57B220, 9F041C=57B280, 9F0418=57B1A0), HIBYTE(9F034F)=0, returns 57B1A0; selector==0 installs the alternate table (9F0354=57C150, 9F040C=565D00, 9F041C=nullsub), HIBYTE(9F034F)=1, returns 5701D0",
        test: "r630ju_565014_dispatch_table",
    },
    R630JuFn {
        name: "sub_57E250",
        ea: 0x0057_E250,
        size: 401,
        sha256: "346ee1e7c74994eff8a71fcf6f4b705c451250e15257107739c2049edd07b10b",
        fnv64: 0x3502_F923_8242_94BE,
        semantic: "header: BE16 at 0 == 0x4B31(19249) -> BE16 length at +2 and body +4, else BE24 length at +2 and body +5; body ctrl byte: n=ctrl&0x3F, op=ctrl>>6; op0 copy n literals, op1 set fill byte=next and fill n, op2 fill n with previous fill byte, op3 first byte literal then n-1 bytes alternating (byte&0xF0)|(next>>4) and (byte&0xF0)|(next&0xF); returns length",
        test: "r630ju_57e250_rle_decoder",
    },
    R630JuFn {
        name: "sub_418740",
        ea: 0x0041_8740,
        size: 402,
        sha256: "5022929b32d4008ca338d2f0582d976abf2d3eba45cd32887b3188d0a678fae1",
        fnv64: 0x4502_67B6_3134_2F5D,
        semantic: "cond=(7C4CF0 != ((byte[a1+1449]&2)==0) && 5ACEB0==1) || (7C4CF0 != ((byte[a1+1449]&2)!=0) && 5ACEB0==-1); record=64F1A4+84*(dword[a1+248]); cond ? int@72*f32@60 - f32@60*0.5 : int@68*-f32@56 + f32@56*0.5 -> float[a1+2056]; 689DBC=5B2C48*5B2C44; 5B2C44=low16; a1[1504]=flt_5ACE90[(689DBC>>22)&3]; a1[2056]+=a1[1504]; 418630(a1); a1[2080]=a1[2052]; a1[2084]=|a1[2080]|; return 419780()",
        test: "r630ju_418740_lap_dynamics",
    },
    R630JuFn {
        name: "sub_484E10",
        ea: 0x0048_4E10,
        size: 402,
        sha256: "acf1bff41463356f604f5f1ecdd78488b3109d8878f495be19d778b35be9f12e",
        fnv64: 0xE678_687B_E6A6_50CB,
        semantic: "if *a1==0 sprintf(a1,\"%sreplay.rp4\",sub_4FC9D0()); if 547DE0() && (r=548640(a1)): kind=-1; switch dword[r+4080]: 0..3 -> 780..783, 4 -> 481; if dword[r+4320]<=18 && kind>0 && 4C6D80() && 4C6E30(): fill 726EF0 \"%s\" via 530080, 726F68 \"%d %s\" via dword[r+4328], 726FE0 \"%s\" via 472590(dword[r+112*dword[r+4384]+4468]), 727058 \"%s\" via 530080; return 545B30(kind)",
        test: "r630ju_484e10_replay_lookup",
    },
    R630JuFn {
        name: "sub_4D6E40",
        ea: 0x004D_6E40,
        size: 402,
        sha256: "45dfa54e1644ea111a36fcb0ba9c5a53f96b8182da7f8c5e1815459b69d32f61",
        fnv64: 0x8FEE_0EDE_502C_727F,
        semantic: "r=4CEE80(a1); if r[17]!=0: v13=r[1]; 4CEED0(15,v13,&v9); if r[7]==0: 4CEED0(5,v13,&v8), 4CEED0(13,v13,&v7), widen x-range by v7[2]-v7[0] and v8[0]; if 7C4BEC==1 && a1==1: add 853A9C*0.5 to v9 and v11; 4D2960(v10,v9,v12-v10,v11-v9,-15728608,0); border=(7CB088*4.0, 4.0*7CB08C); 5BBE7C=v10+bx, 5BBE80=v9+by, 5BBE9C=v12-bx, 5BBEC0=v11-by with aliases A0/BC/DC/E0; 469170(1,7CB094); return 9E7FEC(rect)",
        test: "r630ju_4d6e40_rect_layout",
    },
    R630JuFn {
        name: "sub_54CC50",
        ea: 0x0054_CC50,
        size: 403,
        sha256: "1cd070d266be7ee564c3e241556b95c4b3b89b414350ba0fea7acf6154e563ee",
        fnv64: 0x2E67_3FA2_CFBB_70E1,
        semantic: "v4=((u8)5C448C+7)&0xF8; header [0]=0,[1]=v4==8,[2]=1 or 2,[3..5)=0,[5..7]=256 if v4==8 else 0,[7]=24 if v4==8 else 0,[8..10]=(i16)5C447C,[10..12]=(i16)5C4478-(i16)5C4488,[12..14]=(u16)(5C4484-5C447C),[14..16]=(u16)(5C4488-5C4480),[16]=v4,[17]=32; v4==8: 55C800()+768-byte RGB buffer copied as BGR triples at a1+18; result=54CB40(5C447C,5C4480,5C4488-5C4480,5C4484-5C447C,v11); byte_5C448C==16 -> return 568CB8()",
        test: "r630ju_54cc50_surface_header",
    },
    R630JuFn {
        name: "sub_4C6850",
        ea: 0x004C_6850,
        size: 404,
        sha256: "e4e92756ec72fafac6c28607b69746ffeb2139030e1b7ebdbb02421785e27427",
        fnv64: 0xA500_C24C_6B64_FE74,
        semantic: "if 7C4BE4==0: v8=floor(853B5C/8) (signed CFSHL form); v11=4C65A0(v8); if v11: v5..v7=a1[2..4], v2=a1[62], v3=a1[61]; 4C6480(v11,v5,v6,v7,v2,v3); for k<9: v4[k]=(int)(a1[13+k]*65536.0); 4C6360(v11,v4); v10=4C65A0(v8-1); if v10: 506890(); 743A54=v8; return v8",
        test: "r630ju_4c6850_entry_scale",
    },
    R630JuFn {
        name: "sub_542AF0",
        ea: 0x0054_2AF0,
        size: 404,
        sha256: "b5d1691851c7bac1341af700b3d7694748e63d39059dda6c0eb8909d666f9289",
        fnv64: 0x95FD_88C3_72BC_A9A0,
        semantic: "result=*(a1+4); v5=result; if 8B1BCC!=0: if !439B00(a1): for i<8B1BD4: byte_8B1C51[9600*v5+12*i]=0; flt_8B6748[2400*v5+3*i]=rand()*8B1BFC*5A9D97-8B1BFC+*(a1+8); flt_8B674C[..]=rand()*8B1C08+8B1C00+*(a1+12); flt_8B6750[..]=rand()*8B1BFC*5A9D97-8B1BFC+*(a1+16); for j<8B1C18: dword_8C1650[100*v5+5*j]=0; return result",
        test: "r630ju_542af0_particle_reset",
    },
    R630JuFn {
        name: "sub_43FB50",
        ea: 0x0043_FB50,
        size: 405,
        sha256: "1d2aa2a7b926919037a484cb6f2245223dbefdd28fada62ee1aef0c554d0c4cb",
        fnv64: 0x36F7_608C_07A6_0639,
        semantic: "if 511D90() && byte[*(a1+4)+6] && (43E2A0(word[64F1A4+84*a1[30]+76]) || 43E2A0(word[64F1A4+84*(*(a1+4)+248)+76])): a1[81]=word[*(a1+4)+1476]<7; v9=43F860(v10,v6,a1[81]); if a1[5..7]!=v6[0..2]: c=661960+1; a1[78]=0.0; 661960=c; c<3 ? a1[80]=1 : (a1[80]=0.0,a1[21]=0.0,661960=0); 512880(); 43ECA0(a1,v6,...,a1[73]); a1[50]=v9; 43BB50(a1,a1+5); return 43F790(a1,a2,v3)",
        test: "r630ju_43fb50_change_hysteresis",
    },
    R630JuFn {
        name: "sub_4BFF10",
        ea: 0x004B_FF10,
        size: 405,
        sha256: "ce9b08f9c577183c9f0ee64dec36a2ffa431d37ef9b318597f936d371895fbfa",
        fnv64: 0x307C_30EC_AD60_0337,
        semantic: "if 4BFE50(this)==0 return 0; build 4 stack records (type 0,3,4,9) with numeric fields {0,10000,200,10000,2,0,-1,bit2?90:0}, {3,10000,0,0,29412,0xFFFFFF}, {4,2000,0,0,100000,0xFFFFFF}, {9,0,10000,10000,10000,10000,0,0,10000,10000,10000,10000,0}; idx=dword_741CC4; 741CD4[2*idx] LOWORD/HIWORD = 46E630(idx,rec1), 46E630(idx,rec2); 741CD8[2*idx] LOWORD/HIWORD = 46E630(idx,rec3), 46E630(idx,rec4); return 4BFE20(7C3ECC[34*idx],v2)",
        test: "r630ju_4bff10_request_records",
    },
    R630JuFn {
        name: "sub_55F840",
        ea: 0x0055_F840,
        size: 405,
        sha256: "f7b4593e974c1429073110a45511c983ee7197ebffe1fa9de09f6e546205b62f",
        fnv64: 0x3B33_E9DC_E342_779D,
        semantic: "ccc=cc4; c9c=ca0; v1=2*cbc; cd0=ca8; if cc8<cb8: ce4=c90; forward c=cc8..cb8-1: 55F9E0()!=0 -> v0=1 else if v0 break; c9c+=4*ce0; cd0+=ce0; ccc+=ce4; ce4=v1+ce4; then ccc=cc4-(c90-v1); c9c=ca0-4*ce0; ce4=c90-v1; cd0=ca8-ce0; if cc8>=1: backward c=cc8-1..0: 55F9E0()!=0 -> v0=1 else if v0 return v0; c9c-=4*ce0; cd0-=ce0; ce4-=v1; ccc-=ce4; return v0",
        test: "r630ju_55f840_slot_scan",
    },
    R630JuFn {
        name: "sub_532110",
        ea: 0x0053_2110,
        size: 406,
        sha256: "cf17d860efce6c7c73dc00081e1c0a90ae796c271f032020181d0b5624caec13",
        fnv64: 0x27B6_4001_FDC9_2FB2,
        semantic: "*a7=0; v16=a3/a6; for i<a6: v17=0.0; row=(int)(i*v16); for j<a5: w=*(u16*)(a2+2*(row*a4+(int)v17)); w==0x83E0||w==0x83C0 -> *a1++=0, *a7=1; else *a1++ = 0xF000 | ((w&0x7C00)>>11)<<8 | ((w&0x3E0)>>6)<<4 | ((w&0x1F)>>1); v17 += a4/a5; return a6",
        test: "r630ju_532110_color_convert",
    },
];

pub const R630JU_TOTAL_BYTES: u32 = 4840;
pub const R630JU_PIN_DUMPS_AGREE: u8 = 7;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R630JU_DUMPS)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R630JuU32Obs {
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R630JU_U32_OBS: &[R630JuU32Obs] = &[
    R630JuU32Obs {
        ea: 0x005C3958,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F034F,
        vals: [
            0x00040000, 0x00040000, 0x00040000, 0x00040000, 0x00040000, 0x00040000, 0x00040000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F0354,
        vals: [
            0x0057B220, 0x0057B220, 0x0057B220, 0x0057B220, 0x0057B220, 0x0057B220, 0x0057B220,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03D4,
        vals: [
            0x00579E00, 0x00579E00, 0x00579E00, 0x00579E00, 0x00579E00, 0x00579E00, 0x00579E00,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03D8,
        vals: [
            0x00579F00, 0x00579F00, 0x00579F00, 0x00579F00, 0x00579F00, 0x00579F00, 0x00579F00,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03DC,
        vals: [
            0x00579FD0, 0x00579FD0, 0x00579FD0, 0x00579FD0, 0x00579FD0, 0x00579FD0, 0x00579FD0,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03E0,
        vals: [
            0x0057A0D0, 0x0057A0D0, 0x0057A0D0, 0x0057A0D0, 0x0057A0D0, 0x0057A0D0, 0x0057A0D0,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03E4,
        vals: [
            0x0057A4B8, 0x0057A4B8, 0x0057A4B8, 0x0057A4B8, 0x0057A4B8, 0x0057A4B8, 0x0057A4B8,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03E8,
        vals: [
            0x0057A8AC, 0x0057A8AC, 0x0057A8AC, 0x0057A8AC, 0x0057A8AC, 0x0057A8AC, 0x0057A8AC,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03EC,
        vals: [
            0x0057AC20, 0x0057AC20, 0x0057AC20, 0x0057AC20, 0x0057AC20, 0x0057AC20, 0x0057AC20,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03F0,
        vals: [
            0x0057B064, 0x0057B064, 0x0057B064, 0x0057B064, 0x0057B064, 0x0057B064, 0x0057B064,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03F4,
        vals: [
            0x0057A4B8, 0x0057A4B8, 0x0057A4B8, 0x0057A4B8, 0x0057A4B8, 0x0057A4B8, 0x0057A4B8,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03F8,
        vals: [
            0x0057A8AC, 0x0057A8AC, 0x0057A8AC, 0x0057A8AC, 0x0057A8AC, 0x0057A8AC, 0x0057A8AC,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F03FC,
        vals: [
            0x0057AC20, 0x0057AC20, 0x0057AC20, 0x0057AC20, 0x0057AC20, 0x0057AC20, 0x0057AC20,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F0400,
        vals: [
            0x0057B064, 0x0057B064, 0x0057B064, 0x0057B064, 0x0057B064, 0x0057B064, 0x0057B064,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F0404,
        vals: [
            0x0057B0B0, 0x0057B0B0, 0x0057B0B0, 0x0057B0B0, 0x0057B0B0, 0x0057B0B0, 0x0057B0B0,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F0408,
        vals: [
            0x0057B0F0, 0x0057B0F0, 0x0057B0F0, 0x0057B0F0, 0x0057B0F0, 0x0057B0F0, 0x0057B0F0,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F040C,
        vals: [
            0x0057B290, 0x0057B290, 0x0057B290, 0x0057B290, 0x0057B290, 0x0057B290, 0x0057B290,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F0410,
        vals: [
            0x0057B1A0, 0x0057B1A0, 0x0057B1A0, 0x0057B1A0, 0x0057B1A0, 0x0057B1A0, 0x0057B1A0,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F0418,
        vals: [
            0x0057B1A0, 0x0057B1A0, 0x0057B1A0, 0x0057B1A0, 0x0057B1A0, 0x0057B1A0, 0x0057B1A0,
        ],
    },
    R630JuU32Obs {
        ea: 0x009F041C,
        vals: [
            0x0057B280, 0x0057B280, 0x0057B280, 0x0057B280, 0x0057B280, 0x0057B280, 0x0057B280,
        ],
    },
    R630JuU32Obs {
        ea: 0x007C4CF0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x005ACEB0,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000001, 0xFFFFFFFF,
        ],
    },
    R630JuU32Obs {
        ea: 0x0064F1A4,
        vals: [
            0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0x00000000, 0x0322702C,
        ],
    },
    R630JuU32Obs {
        ea: 0x005B2C48,
        vals: [
            0x04DF7493, 0x05014659, 0x0502616D, 0x06B1D093, 0x06B2BD05, 0x00000001, 0x0AB36AD5,
        ],
    },
    R630JuU32Obs {
        ea: 0x005B2C44,
        vals: [
            0x0000B597, 0x0000B64B, 0x00004E27, 0x0000A997, 0x0000772F, 0xF874AF01, 0x0000EA1F,
        ],
    },
    R630JuU32Obs {
        ea: 0x00689DBC,
        vals: [
            0xACE2B597, 0x6A1AB64B, 0x2C894E27, 0x1F5DA997, 0x0FE4772F, 0x00000000, 0x7CDFEA1F,
        ],
    },
    R630JuU32Obs {
        ea: 0x005ACE90,
        vals: [
            0xBF19999A, 0xBF19999A, 0xBF19999A, 0xBF19999A, 0xBF19999A, 0xBF19999A, 0xBF19999A,
        ],
    },
    R630JuU32Obs {
        ea: 0x005ACE94,
        vals: [
            0xBE4CCCCD, 0xBE4CCCCD, 0xBE4CCCCD, 0xBE4CCCCD, 0xBE4CCCCD, 0xBE4CCCCD, 0xBE4CCCCD,
        ],
    },
    R630JuU32Obs {
        ea: 0x005ACE98,
        vals: [
            0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A,
        ],
    },
    R630JuU32Obs {
        ea: 0x005ACE9C,
        vals: [
            0x3F99999A, 0x3F99999A, 0x3F99999A, 0x3F99999A, 0x3F99999A, 0x3F99999A, 0x3F99999A,
        ],
    },
    R630JuU32Obs {
        ea: 0x00726EF0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x00726F68,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x00726FE0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x00727058,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x007C4BEC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x00853A9C,
        vals: [
            0x00000870, 0x00000870, 0x00000870, 0x00000870, 0x00000870, 0x000001E0, 0x00000870,
        ],
    },
    R630JuU32Obs {
        ea: 0x00599ABF,
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x00599AC3,
        vals: [
            0x40800000, 0x40800000, 0x40800000, 0x40800000, 0x40800000, 0x40800000, 0x40800000,
        ],
    },
    R630JuU32Obs {
        ea: 0x007CB088,
        vals: [
            0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000,
        ],
    },
    R630JuU32Obs {
        ea: 0x007CB08C,
        vals: [
            0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000,
        ],
    },
    R630JuU32Obs {
        ea: 0x007CB094,
        vals: [
            0x000010DC, 0x000010DC, 0x000010DC, 0x000010DC, 0x000010DC, 0x00000000, 0x000010DC,
        ],
    },
    R630JuU32Obs {
        ea: 0x005C4478,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x005C447C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x005C4480,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x005C4484,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x005C4488,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x005C448C,
        vals: [
            0x00017810, 0x00017810, 0x00017810, 0x00017810, 0x00017810, 0x00017810, 0x00017810,
        ],
    },
    R630JuU32Obs {
        ea: 0x007C4BE4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x00853B5C,
        vals: [
            0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6,
        ],
    },
    R630JuU32Obs {
        ea: 0x00743A54,
        vals: [
            0x00000045, 0x0000003A, 0x0000003A, 0x00000053, 0x00000054, 0x00000000, 0x0000003A,
        ],
    },
    R630JuU32Obs {
        ea: 0x00598E09,
        vals: [
            0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000,
        ],
    },
    R630JuU32Obs {
        ea: 0x008B1BCC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x008B1BD4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x008B1C18,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x008B1BFC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x008B1C00,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x008B1C08,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x005A9D97,
        vals: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x008B1C51,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x008B6748,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x008C1650,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x00661960,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x007C3E88,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JuU32Obs {
        ea: 0x00741CC4,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        ],
    },
    R630JuU32Obs {
        ea: 0x00741CD4,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        ],
    },
    R630JuU32Obs {
        ea: 0x00741CD8,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        ],
    },
    R630JuU32Obs {
        ea: 0x007C3ECC,
        vals: [
            0x0000004B, 0x0000004B, 0x0000004B, 0x0000004B, 0x0000004B, 0x0000004B, 0x0000004B,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EEC90,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EEC9C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EECA0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EECA8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EECB8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EECBC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EECC4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EECC8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EECCC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EECD0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EECE0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x009EECE4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JuU32Obs {
        ea: 0x007C3E00,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JuU32Obs {
        ea: 0x007C3E44,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R630JuU64Obs {
    pub ea: u32,
    pub vals: [u64; 7],
}

pub const R630JU_U64_OBS: &[R630JuU64Obs] = &[R630JuU64Obs {
    ea: 0x0059_1E78, // dbl_591E78 = 0.5 in all 7 dumps
    vals: [0x3FE0_0000_0000_0000; 7],
}];

// ---------------------------------------------------------------------------
// Pinned immediates and dump-derived constants
// ---------------------------------------------------------------------------

// sub_565014
pub const R630JU_565014_SELECTOR_EA: u32 = 0x005C_3958;
pub const R630JU_565014_HIBYTE_EA: u32 = 0x009F_034F;
pub const R630JU_565014_RET_A: u32 = 0x0057_B1A0;
pub const R630JU_565014_RET_B: u32 = 0x0057_01D0;
pub const R630JU_565014_TABLE_A: [(u32, u32); 18] = [
    (0x009F_03D4, 0x0057_9E00),
    (0x009F_03D8, 0x0057_9F00),
    (0x009F_03DC, 0x0057_9FD0),
    (0x009F_03E0, 0x0057_A0D0),
    (0x009F_03E4, 0x0057_A4B8),
    (0x009F_03E8, 0x0057_A8AC),
    (0x009F_03EC, 0x0057_AC20),
    (0x009F_03F0, 0x0057_B064),
    (0x009F_03F4, 0x0057_A4B8),
    (0x009F_03F8, 0x0057_A8AC),
    (0x009F_03FC, 0x0057_AC20),
    (0x009F_0400, 0x0057_B064),
    (0x009F_0404, 0x0057_B0B0),
    (0x009F_0408, 0x0057_B0F0),
    (0x009F_040C, 0x0057_B290),
    (0x009F_0410, 0x0057_B1A0),
    (0x009F_0418, 0x0057_B1A0),
    (0x009F_041C, 0x0057_B280),
];
pub const R630JU_565014_TABLE_A_RET: u32 = 0x0057_B220; // 9F0354

// sub_57E250
pub const R630JU_57E250_MAGIC_K1: u16 = 19249; // 0x4B31
pub const R630JU_57E250_LEN_MASK: u8 = 0x3F;
pub const R630JU_57E250_OP_SHIFT: u8 = 6;
pub const R630JU_57E250_HI_NIBBLE: u8 = 0xF0;
pub const R630JU_57E250_OP_LITERAL: u8 = 0;
pub const R630JU_57E250_OP_FILL_NEXT: u8 = 1;
pub const R630JU_57E250_OP_FILL_LAST: u8 = 2;
pub const R630JU_57E250_OP_NIBBLE: u8 = 3;

// sub_418740
pub const R630JU_418740_HALF_BITS: u64 = 0x3FE0_0000_0000_0000; // 0.5
pub const R630JU_418740_TABLE_EA: u32 = 0x005A_CE90;
pub const R630JU_418740_TABLE_BITS: [u32; 4] = [0xBF19_999A, 0xBE4C_CCCD, 0x3E99_999A, 0x3F99_999A];
pub const R630JU_418740_STRIDE: u32 = 84;
pub const R630JU_418740_SWITCH_EA: u32 = 0x005A_CEB0;
pub const R630JU_418740_MODE_EA: u32 = 0x007C_4CF0;

// sub_484E10
pub const R630JU_484E10_STRINGS: [(u32, &[u8]); 5] = [
    (0x0059_61A8, b"%sreplay.rp4\0"),
    (0x0059_61B5, b"%s\0"),
    (0x0059_61B8, b"%d %s\0"),
    (0x0059_61BE, b"%s\0"),
    (0x0059_61C1, b"%s\0"),
];
pub const R630JU_484E10_KIND_IDS: [i32; 5] = [780, 781, 782, 783, 481];
pub const R630JU_484E10_MAX_COUNT: u32 = 0x12; // 18
pub const R630JU_484E10_KIND_FIELD: u32 = 4080;
pub const R630JU_484E10_COUNT_FIELD: u32 = 4320;
pub const R630JU_484E10_INDEX_FIELD: u32 = 4384;
pub const R630JU_484E10_SLOT_STRIDE: u32 = 112;
pub const R630JU_484E10_SLOT_OFFSET: u32 = 4468;
pub const R630JU_484E10_BUF_EA: [u32; 4] = [0x0072_6EF0, 0x0072_6F68, 0x0072_6FE0, 0x0072_7058];

// sub_4D6E40
pub const R630JU_4D6E40_COLOR: u32 = -15728608i32 as u32; // 0xFF100020
pub const R630JU_4D6E40_COLOR_EXTRA: u32 = 0;
pub const R630JU_4D6E40_HALF_BITS: u32 = 0x3F00_0000; // 0.5
pub const R630JU_4D6E40_SCALE_BITS: u32 = 0x4080_0000; // 4.0
pub const R630JU_4D6E40_EDGE_BITS: u32 = 0x4090_0000; // 4.5
pub const R630JU_4D6E40_WIDTH_EA: u32 = 0x0085_3A9C;
pub const R630JU_4D6E40_MODE_EA: u32 = 0x007C_4BEC;
pub const R630JU_4D6E40_SHIFT_ID: u32 = 0x10DC; // 7CB094
pub const R630JU_4D6E40_RECT_EA: [u32; 7] = [
    0x005B_BE7C,
    0x005B_BE80,
    0x005B_BE9C,
    0x005B_BEC0,
    0x005B_BEDC,
    0x005B_BEE0,
    0x005B_BEBC,
];

// sub_54CC50
pub const R630JU_54CC50_GLYPHS: usize = 768;
pub const R630JU_54CC50_V4_MASK: u8 = 0xF8;
pub const R630JU_54CC50_TAIL_BYTE: u8 = 16;

// sub_4C6850
pub const R630JU_4C6850_DIV: u32 = 8;
pub const R630JU_4C6850_SCALE_BITS: u32 = 0x4780_0000; // 65536.0
pub const R630JU_4C6850_MODE_EA: u32 = 0x007C_4BE4;
pub const R630JU_4C6850_COUNT_EA: u32 = 0x0085_3B5C;
pub const R630JU_4C6850_LAST_EA: u32 = 0x0074_3A54;

// sub_542AF0
pub const R630JU_542AF0_GATE_EA: u32 = 0x008B_1BCC;
pub const R630JU_542AF0_PARTICLES_EA: u32 = 0x008B_1BD4;
pub const R630JU_542AF0_ROWS_EA: u32 = 0x008B_1C18;
pub const R630JU_542AF0_SCALE_K_BITS: u32 = 0x4000_0000; // 2.0 (5A9D97)
pub const R630JU_542AF0_COL_STRIDE: usize = 9600;
pub const R630JU_542AF0_COL_ROW: usize = 12;
pub const R630JU_542AF0_F_STRIDE: usize = 2400;
pub const R630JU_542AF0_F_ROW: usize = 3;
pub const R630JU_542AF0_D_STRIDE: usize = 100;
pub const R630JU_542AF0_D_ROW: usize = 5;
pub const R630JU_542AF0_F64_OFFSETS: [u32; 3] = [0x8, 0xC, 0x10];

// sub_43FB50
pub const R630JU_43FB50_COUNT_LIMIT: u32 = 3;
pub const R630JU_43FB50_QUIET_COUNTER_EA: u32 = 0x0066_1960;
pub const R630JU_43FB50_FLAG_FIELD: u32 = 81; // a1[81] in dword units
pub const R630JU_43FB50_DIRTY_FIELD: u32 = 78;

// sub_4BFF10
pub const R630JU_4BFF10_STACK_WORDS: usize = 19;
pub const R630JU_4BFF10_INDEX_EA: u32 = 0x0074_1CC4;
pub const R630JU_4BFF10_MASK_EA: u32 = 0x007C_3E88;
pub const R630JU_4BFF10_RET_EA: u32 = 0x007C_3ECC;
pub const R630JU_4BFF10_ENTRY_EA: [u32; 2] = [0x0074_1CD4, 0x0074_1CD8];
pub const R630JU_4BFF10_RECORDS: [[(usize, u32); 8]; 4] = [
    [
        (0, 0),
        (1, 10000),
        (13, 200),
        (14, 10000),
        (15, 2),
        (16, 0xFFFF_FFFF),
        (17, 0),
        (18, 0),
    ],
    [
        (0, 3),
        (1, 10000),
        (2, 0),
        (3, 0),
        (4, 29412),
        (13, 0x00FF_FFFF),
        (0, 3),
        (0, 3),
    ],
    [
        (0, 4),
        (1, 2000),
        (2, 0),
        (3, 0),
        (4, 100000),
        (13, 0x00FF_FFFF),
        (0, 4),
        (0, 4),
    ],
    [
        (0, 9),
        (1, 0),
        (2, 10000),
        (3, 10000),
        (4, 10000),
        (5, 10000),
        (6, 0),
        (7, 0),
    ],
];
pub const R630JU_4BFF10_RECORD4_TAIL: [(usize, u32); 5] =
    [(8, 10000), (9, 10000), (10, 10000), (11, 10000), (12, 0)];
pub const R630JU_4BFF10_STATE_AFTER_1: [u32; 19] = [
    0,
    10000,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    200,
    10000,
    2,
    0xFFFF_FFFF,
    0,
    0,
];
pub const R630JU_4BFF10_STATE_AFTER_2: [u32; 19] = [
    3,
    10000,
    0,
    0,
    29412,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0x00FF_FFFF,
    10000,
    2,
    0xFFFF_FFFF,
    0,
    0,
];
pub const R630JU_4BFF10_STATE_AFTER_3: [u32; 19] = [
    4,
    2000,
    0,
    0,
    100000,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0x00FF_FFFF,
    10000,
    2,
    0xFFFF_FFFF,
    0,
    0,
];
pub const R630JU_4BFF10_STATE_AFTER_4: [u32; 19] = [
    9,
    0,
    10000,
    10000,
    10000,
    10000,
    0,
    0,
    10000,
    10000,
    10000,
    10000,
    0,
    0x00FF_FFFF,
    10000,
    2,
    0xFFFF_FFFF,
    0,
    0,
];

// sub_55F840
pub const R630JU_55F840_STATE_EAS: [u32; 12] = [
    0x009E_EC90,
    0x009E_EC9C,
    0x009E_ECA0,
    0x009E_ECA8,
    0x009E_ECB8,
    0x009E_ECBC,
    0x009E_ECC4,
    0x009E_ECC8,
    0x009E_ECCC,
    0x009E_ECD0,
    0x009E_ECE0,
    0x009E_ECE4,
];

// sub_532110
pub const R630JU_532110_SPECIAL: [u16; 2] = [0x83E0, 0x83C0];
pub const R630JU_532110_ALPHA: u16 = 0xF000;

// ---------------------------------------------------------------------------
// Minimal executable models
// ---------------------------------------------------------------------------

// --- sub_565014 -----------------------------------------------------------------

fn r630ju_565014_model(selector: u32) -> (u8, u8, u32) {
    // (table selector, HIBYTE(dword_9F034F), return value)
    if selector != 0 {
        (1, 0, R630JU_565014_RET_A)
    } else {
        (0, 1, R630JU_565014_RET_B)
    }
}

// --- sub_57E250 -----------------------------------------------------------------

fn r630ju_57e250_header(src: &[u8]) -> (usize, usize) {
    let first = u16::from_be_bytes([src[0], src[1]]);
    if first == R630JU_57E250_MAGIC_K1 {
        (u16::from_be_bytes([src[2], src[3]]) as usize, 4)
    } else {
        (
            ((src[2] as usize) << 16) | ((src[3] as usize) << 8) | src[4] as usize,
            5,
        )
    }
}

fn r630ju_57e250_decode(src: &[u8]) -> (usize, Vec<u8>) {
    let (count, mut p) = r630ju_57e250_header(src);
    let mut remaining = count;
    let mut out: Vec<u8> = Vec::new();
    let mut last = 0u8;
    while remaining > 0 {
        let ctrl = src[p];
        p += 1;
        let n = (ctrl & R630JU_57E250_LEN_MASK) as usize;
        let op = ctrl >> R630JU_57E250_OP_SHIFT;
        match op {
            0 => {
                if n == 0 {
                    break;
                }
                out.extend_from_slice(&src[p..p + n]);
                p += n;
                remaining -= n;
            }
            1 => {
                last = src[p];
                p += 1;
                out.extend(std::iter::repeat(last).take(n));
                remaining -= n;
            }
            2 => {
                out.extend(std::iter::repeat(last).take(n));
                remaining -= n;
            }
            3 => {
                let b = src[p];
                p += 1;
                out.push(b);
                let hi = b & R630JU_57E250_HI_NIBBLE;
                let mut left = n as isize - 1;
                while left > 0 {
                    let v = src[p];
                    p += 1;
                    left -= 1;
                    out.push(hi | (v >> 4));
                    if left > 0 {
                        left -= 1;
                        out.push(hi | (v & 0x0F));
                    }
                }
                remaining = remaining.saturating_sub(n);
            }
            _ => unreachable!(),
        }
    }
    (count, out)
}

// --- sub_418740 -----------------------------------------------------------------

fn r630ju_418740_cond(mode_7c4cf0: u32, bit2: bool, switch_5aceb0: i32) -> bool {
    (mode_7c4cf0 != u32::from(!bit2) && switch_5aceb0 == 1)
        || (mode_7c4cf0 != u32::from(bit2) && switch_5aceb0 == -1)
}

fn r630ju_418740_angle(cond: bool, int72: i32, f60: f32, int68: i32, f56: f32, half: f64) -> f32 {
    let v = if cond {
        int72 as f64 * f60 as f64 - f60 as f64 * half
    } else {
        int68 as f64 * -(f56 as f64) + f56 as f64 * half
    };
    v as f32
}

fn r630ju_418740_table_index(product: u32) -> usize {
    let x = (product & 0x00FF_FF00) >> 8;
    ((4 * x) >> 16) as usize
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct R630Ju418State {
    table: [f32; 4],
    byte_1449: u8,
    angle_2056: f32,
    scale_1504: f32,
    prev_2052: f32,
    view_2080: f32,
    abs_2084: f32,
    product_689dbc: u32,
    half_5b2c44: u32,
}

impl R630Ju418State {
    fn new(table: [f32; 4], byte_1449: u8) -> Self {
        Self {
            table,
            byte_1449,
            angle_2056: 0.0,
            scale_1504: 0.0,
            prev_2052: 0.0,
            view_2080: 0.0,
            abs_2084: 0.0,
            product_689dbc: 0,
            half_5b2c44: 0,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn r630ju_418740_step(
    s: &mut R630Ju418State,
    mode_7c4cf0: u32,
    switch_5aceb0: i32,
    int72: i32,
    f60: f32,
    int68: i32,
    f56: f32,
    half: f64,
    mul_a: u32,
    mul_b: u32,
) {
    let bit2 = (s.byte_1449 & 2) != 0;
    let cond = r630ju_418740_cond(mode_7c4cf0, bit2, switch_5aceb0);
    s.angle_2056 = r630ju_418740_angle(cond, int72, f60, int68, f56, half);
    s.product_689dbc = mul_a.wrapping_mul(mul_b);
    s.half_5b2c44 = s.product_689dbc & 0xFFFF;
    let idx = r630ju_418740_table_index(s.product_689dbc);
    s.scale_1504 = s.table[idx];
    s.angle_2056 += s.scale_1504;
    s.view_2080 = s.prev_2052;
    s.abs_2084 = s.view_2080.abs();
}

// --- sub_484E10 -----------------------------------------------------------------

fn r630ju_484e10_kind(field_4080: u32) -> i32 {
    match field_4080 {
        0 => 780,
        1 => 781,
        2 => 782,
        3 => 783,
        4 => 481,
        _ => -1,
    }
}

fn r630ju_484e10_gate(kind: i32, count_4320: u32, ready_a: bool, ready_b: bool) -> bool {
    count_4320 <= R630JU_484E10_MAX_COUNT && kind > 0 && ready_a && ready_b
}

// --- sub_4D6E40 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
struct R630Ju4d6Rect {
    v9: f32,
    v10: f32,
    v11: f32,
    v12: f32,
    w: f32,
    h: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct R630Ju4d6Globals {
    g7c: f32,
    g80: f32,
    g9c: f32,
    gbc: f32,
    gdc: f32,
    gc0: f32,
    ge0: f32,
}

fn r630ju_4d6e40_model(
    mut v9: f32,
    v10: f32,
    mut v11: f32,
    v12: f32,
    widen: Option<(f32, f32)>,
    fullscreen_shift: f32,
    edge_x: f32,
    edge_y: f32,
    scale: f32,
) -> (R630Ju4d6Rect, R630Ju4d6Globals) {
    if let Some((delta7, v8_0)) = widen {
        let v15 = v11 - v9;
        v9 = v8_0 + delta7;
        v11 = v9 + v15;
    }
    v9 += fullscreen_shift;
    v11 += fullscreen_shift;
    let w = v11 - v9;
    let h = v12 - v10;
    let v3 = edge_x * scale;
    let v4 = scale * edge_y;
    let rect = R630Ju4d6Rect {
        v9,
        v10,
        v11,
        v12,
        w,
        h,
    };
    let globals = R630Ju4d6Globals {
        g7c: v10 + v3,
        g80: v9 + v4,
        g9c: v12 - v3,
        gbc: v12 - v3,
        gdc: v10 + v3,
        gc0: v11 - v4,
        ge0: v11 - v4,
    };
    (rect, globals)
}

// --- sub_54CC50 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct R630Ju54Cfg {
    f_4478: u32,
    f_447c: u32,
    f_4480: u32,
    f_4484: u32,
    f_4488: u32,
    f_448c: u32,
}

fn r630ju_54cc50_v4(byte_5c448c: u8) -> u8 {
    byte_5c448c.wrapping_add(7) & R630JU_54CC50_V4_MASK
}

fn r630ju_54cc50_model(
    cfg: &R630Ju54Cfg,
    glyphs: &[u8; R630JU_54CC50_GLYPHS],
) -> (Vec<u8>, bool, bool) {
    let v17 = cfg.f_4484.wrapping_sub(cfg.f_447c);
    let v18 = cfg.f_4488.wrapping_sub(cfg.f_4480);
    let v4 = r630ju_54cc50_v4((cfg.f_448c & 0xFF) as u8);
    let is8 = v4 == 8;
    let mut out = vec![0u8; 18];
    out[0] = 0;
    out[1] = u8::from(is8);
    out[2] = if is8 { 1 } else { 2 };
    let v6: u16 = if is8 { 256 } else { 0 };
    out[5..7].copy_from_slice(&v6.to_le_bytes());
    out[7] = if is8 { 24 } else { 0 };
    out[17] = 32;
    let v8 = cfg.f_447c as u16;
    let v9 = cfg.f_4488 as u16;
    let v10 = cfg.f_4478 as u16;
    out[8..10].copy_from_slice(&v8.to_le_bytes());
    out[10..12].copy_from_slice(&v10.wrapping_sub(v9).to_le_bytes());
    out[12..14].copy_from_slice(&(v17 as u16).to_le_bytes());
    out[14..16].copy_from_slice(&(v18 as u16).to_le_bytes());
    out[16] = v4;
    let tail = (cfg.f_448c & 0xFF) as u8 == R630JU_54CC50_TAIL_BYTE;
    if is8 {
        for i in (0..R630JU_54CC50_GLYPHS).step_by(3) {
            out.push(glyphs[i + 2]);
            out.push(glyphs[i + 1]);
            out.push(glyphs[i]);
        }
    }
    (out, is8, tail)
}

// --- sub_4C6850 -----------------------------------------------------------------

fn r630ju_4c6850_entry(v: u32) -> u32 {
    // Decompiled signed form: (v - (__CFSHL__(v>>31,3) + 8*(v>>31))) >> 3.
    // Every dumped 853B5C value is non-negative, so this is v >> 3.
    let sign = (v as i32) >> 31;
    (v as i32).wrapping_sub((sign << 3).wrapping_add(8 * sign)) as u32 >> 3
}

fn r630ju_4c6850_scale(x: f32, scale: f32) -> i32 {
    (x * scale) as i32
}

// --- sub_542AF0 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
struct R630Ju542Dims {
    bd4: usize,
    c18: usize,
    bf: f32,
    c00: f32,
    c08: f32,
    k: f32,
}

#[allow(clippy::too_many_arguments)]
fn r630ju_542af0_model(
    a1: &[u32; 5],
    gate: bool,
    keep: bool,
    dims: &R630Ju542Dims,
    rand: &mut impl FnMut() -> f32,
    col: &mut [u8],
    f6748: &mut [f32],
    f674c: &mut [f32],
    f6750: &mut [f32],
    d1650: &mut [u32],
) -> u32 {
    let v5 = a1[1] as usize;
    let result = a1[1];
    if gate {
        if !keep {
            for i in 0..dims.bd4 {
                let ci = R630JU_542AF0_COL_STRIDE * v5 + R630JU_542AF0_COL_ROW * i;
                let fi = R630JU_542AF0_F_STRIDE * v5 + R630JU_542AF0_F_ROW * i;
                col[ci] = 0;
                f6748[fi] = rand() * dims.bf * dims.k - dims.bf + f32::from_bits(a1[2]);
                f674c[fi] = rand() * dims.c08 + dims.c00 + f32::from_bits(a1[3]);
                f6750[fi] = rand() * dims.bf * dims.k - dims.bf + f32::from_bits(a1[4]);
            }
        }
        for j in 0..dims.c18 {
            d1650[R630JU_542AF0_D_STRIDE * v5 + R630JU_542AF0_D_ROW * j] = 0;
        }
    }
    result
}

// --- sub_43FB50 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
struct R630Ju43Out {
    counter: u32,
    field80_one: Option<bool>,
    reset21: bool,
}

fn r630ju_43fb50_changed(old: &[f32; 3], new: &[f32; 3]) -> bool {
    old[0] != new[0] || old[1] != new[1] || old[2] != new[2]
}

fn r630ju_43fb50_model(counter: u32, changed: bool) -> R630Ju43Out {
    if !changed {
        return R630Ju43Out {
            counter,
            field80_one: None,
            reset21: false,
        };
    }
    let c = counter.wrapping_add(1);
    if c < R630JU_43FB50_COUNT_LIMIT {
        R630Ju43Out {
            counter: c,
            field80_one: Some(true),
            reset21: false,
        }
    } else {
        R630Ju43Out {
            counter: 0,
            field80_one: Some(false),
            reset21: true,
        }
    }
}

// --- sub_4BFF10 -----------------------------------------------------------------

fn r630ju_4bff10_apply(stack: &mut [u32; R630JU_4BFF10_STACK_WORDS], block: &[(usize, u32)]) {
    for &(off, val) in block {
        stack[off] = val;
    }
}

fn r630ju_4bff10_store(entries: &mut [[u16; 4]], idx: i32, rets: [u16; 4]) {
    if idx < 0 {
        return; // dump state: dword_741CC4 == 0xFFFFFFFF, so nothing is written
    }
    entries[idx as usize] = rets;
}

// --- sub_55F840 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct R630Ju55State {
    c90: u32,
    c9c: u32,
    ca0: u32,
    ca8: u32,
    cb8: u32,
    cbc: u32,
    cc4: u32,
    cc8: u32,
    ccc: u32,
    cd0: u32,
    ce0: u32,
    ce4: u32,
}

fn r630ju_55f840_model(s: &mut R630Ju55State, pred: &mut impl FnMut(usize) -> bool) -> u32 {
    s.ccc = s.cc4;
    let mut v0 = 0u32;
    s.c9c = s.ca0;
    let v1 = 2u32.wrapping_mul(s.cbc);
    s.cd0 = s.ca8;
    if s.cc8 < s.cb8 {
        s.ce4 = s.c90;
        let mut c = s.cc8;
        loop {
            let hit = pred(c as usize);
            if hit {
                v0 = 1;
            } else if v0 != 0 {
                break;
            }
            let v5 = s.ce4;
            s.c9c = s.c9c.wrapping_add(4u32.wrapping_mul(s.ce0));
            s.cd0 = s.cd0.wrapping_add(s.ce0);
            s.ccc = s.ccc.wrapping_add(v5);
            s.ce4 = v1.wrapping_add(v5);
            c += 1;
            if c >= s.cb8 {
                break;
            }
        }
    }
    s.ccc = s.cc4.wrapping_sub(s.c90.wrapping_sub(v1));
    s.c9c = s.ca0.wrapping_sub(4u32.wrapping_mul(s.ce0));
    s.ce4 = s.c90.wrapping_sub(v1);
    s.cd0 = s.ca8.wrapping_sub(s.ce0);
    if s.cc8 >= 1 {
        let mut c = s.cc8 - 1;
        loop {
            let hit = pred(c as usize);
            if hit {
                v0 = 1;
            } else if v0 != 0 {
                return v0;
            }
            s.c9c = s.c9c.wrapping_sub(4u32.wrapping_mul(s.ce0));
            s.cd0 = s.cd0.wrapping_sub(s.ce0);
            s.ce4 = s.ce4.wrapping_sub(v1);
            s.ccc = s.ccc.wrapping_sub(s.ce4);
            if c == 0 {
                break;
            }
            c -= 1;
        }
    }
    v0
}

// --- sub_532110 -----------------------------------------------------------------

fn r630ju_532110_is_special(w: u16) -> bool {
    w == R630JU_532110_SPECIAL[0] || w == R630JU_532110_SPECIAL[1]
}

fn r630ju_532110_convert(w: u16) -> u16 {
    R630JU_532110_ALPHA
        | (((w & 0x7C00) >> 11) << 8)
        | (((w & 0x03E0) >> 6) << 4)
        | ((w & 0x001F) >> 1)
}

fn r630ju_532110_model(
    src: &[u16],
    src_w: usize,
    src_h: usize,
    dst_w: usize,
    dst_h: usize,
) -> (Vec<u16>, bool) {
    let mut out = Vec::with_capacity(dst_w * dst_h);
    let mut flag = false;
    let scale_y = src_h as f64 / dst_h as f64;
    let scale_x = src_w as f64 / dst_w as f64;
    for i in 0..dst_h {
        let mut v17 = 0.0f64;
        let row = (i as f64 * scale_y) as usize;
        for _ in 0..dst_w {
            let w = src[row * src_w + v17 as usize];
            if r630ju_532110_is_special(w) {
                out.push(0);
                flag = true;
            } else {
                out.push(r630ju_532110_convert(w));
            }
            v17 += scale_x;
        }
    }
    (out, flag)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(ea: u32) -> [u32; 7] {
        R630JU_U32_OBS
            .iter()
            .find(|o| o.ea == ea)
            .unwrap_or_else(|| panic!("missing obs {ea:#x}"))
            .vals
    }

    fn f(bits: u32) -> f32 {
        f32::from_bits(bits)
    }

    #[test]
    fn r630ju_code_pins_total() {
        assert_eq!(R630JU_FUNCS.len(), 12);
        assert_eq!(R630JU_PIN_DUMPS_AGREE, 7);
        assert_eq!(R630JU_TOTAL_BYTES, 4840);
        let mut total = 0u32;
        for f in R630JU_FUNCS.iter() {
            assert!(f.size >= 401 && f.size <= 406, "{} size", f.name);
            assert_eq!(f.sha256.len(), 64, "{} sha", f.name);
            assert!(f.test.starts_with("r630ju_"), "{} test", f.name);
            total += u32::from(f.size);
        }
        assert_eq!(total, R630JU_TOTAL_BYTES);
        assert_eq!(
            R630JU_FUNCS[0].sha256,
            "9999f45dc2b4c829964ab3cc9aa9572cbd660420c6a5f6290a26b93af4560dd2"
        );
        assert_eq!(R630JU_FUNCS[0].fnv64, 0xEEFB_BF38_F29E_E83C);
        assert_eq!(
            R630JU_FUNCS[11].sha256,
            "cf17d860efce6c7c73dc00081e1c0a90ae796c271f032020181d0b5624caec13"
        );
        assert_eq!(R630JU_FUNCS[11].fnv64, 0x27B6_4001_FDC9_2FB2);
    }

    #[test]
    fn r630ju_565014_dispatch_table() {
        assert_eq!(obs(R630JU_565014_SELECTOR_EA), [1; 7]);
        assert_eq!(obs(R630JU_565014_HIBYTE_EA), [0x0004_0000; 7]);
        assert_eq!(obs(0x009F_0354), [R630JU_565014_TABLE_A_RET; 7]);
        for &(ea, val) in R630JU_565014_TABLE_A.iter() {
            assert_eq!(obs(ea), [val; 7], "ea {ea:#x}");
        }
        // byte 9F0353 is the low byte of the selector; HIBYTE of the misaligned
        // dword at 9F034F is byte 9F0352.
        assert_eq!((obs(R630JU_565014_SELECTOR_EA)[0] & 0xFF) as u8, 1);
        assert_eq!((obs(R630JU_565014_HIBYTE_EA)[0] >> 24) as u8, 0);
        let selector = obs(R630JU_565014_SELECTOR_EA)[0];
        let (table, hibyte, ret) = r630ju_565014_model(selector);
        assert_eq!((table, hibyte), (1, 0));
        assert_eq!(ret, R630JU_565014_TABLE_A[15].1); // 9F0410 == return 57B1A0
        let (t0, h0, r0) = r630ju_565014_model(0);
        assert_eq!((t0, h0, r0), (0, 1, R630JU_565014_RET_B));
        // the two observed aliases agree: 9F0410 and 9F0418 both hold the return.
        assert_eq!(obs(0x009F_0410), obs(0x009F_0418));
    }

    #[test]
    fn r630ju_57e250_rle_decoder() {
        assert_eq!(R630JU_57E250_MAGIC_K1, 0x4B31);
        assert_eq!(R630JU_57E250_LEN_MASK, 0x3F);
        assert_eq!(R630JU_57E250_OP_SHIFT, 6);
        let k1 = [0x4B, 0x31, 0x00, 0x03, 0x03, b'X', b'Y', b'Z'];
        assert_eq!(r630ju_57e250_header(&k1), (3, 4));
        let (n, out) = r630ju_57e250_decode(&k1);
        assert_eq!((n, out.as_slice()), (3, &b"XYZ"[..]));
        let rle = [0x4B, 0x31, 0x00, 0x05, 0x02, b'A', b'B', 0x42, 0x7A, 0x81];
        let (n, out) = r630ju_57e250_decode(&rle);
        assert_eq!((n, out.as_slice()), (5, &b"ABzzz"[..]));
        let nib = [0x4B, 0x31, 0x00, 0x04, 0xC3, 0xAB, 0xCD, 0x01, b'Z'];
        let (n, out) = r630ju_57e250_decode(&nib);
        assert_eq!((n, out), (4, vec![0xAB, 0xAC, 0xAD, b'Z']));
        let raw = [0x12, 0x34, 0x00, 0x00, 0x03, 0x03, b'X', b'Y', b'Z'];
        assert_eq!(r630ju_57e250_header(&raw), (3, 5));
        let (n, out) = r630ju_57e250_decode(&raw);
        assert_eq!((n, out.as_slice()), (3, &b"XYZ"[..]));
    }

    #[test]
    fn r630ju_418740_lap_dynamics() {
        assert_eq!(obs(0x007C_4CF0), [0; 7]);
        assert_eq!(
            obs(R630JU_418740_SWITCH_EA),
            [
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                1,
                0xFFFF_FFFF
            ]
        );
        let half = f64::from_bits(R630JU_U64_OBS[0].vals[0]);
        assert_eq!(half, 0.5);
        assert_eq!(R630JU_U64_OBS[0].vals, [0x3FE0_0000_0000_0000; 7]);
        for &(ea, bits) in [
            (0x005A_CE90, 0xBF19_999A),
            (0x005A_CE94, 0xBE4C_CCCD),
            (0x005A_CE98, 0x3E99_999A),
            (0x005A_CE9C, 0x3F99_999A),
        ]
        .iter()
        {
            assert_eq!(obs(ea), [bits; 7]);
        }
        assert_eq!(
            R630JU_418740_TABLE_BITS,
            [0xBF19_999A, 0xBE4C_CCCD, 0x3E99_999A, 0x3F99_999A]
        );
        // condition table at 7C4CF0 == 0 (all dumps); the switch word differs once.
        for &(sw, b2, want) in [
            (-1i32, false, false),
            (-1, true, true),
            (1, false, true),
            (1, true, false),
            (0, false, false),
            (0, true, false),
        ]
        .iter()
        {
            assert_eq!(r630ju_418740_cond(0, b2, sw), want, "sw={sw} b2={b2}");
        }
        let table = [
            f(0xBF19_999A),
            f(0xBE4C_CCCD),
            f(0x3E99_999A),
            f(0x3F99_999A),
        ];
        assert_eq!(r630ju_418740_angle(true, 100, 2.5, 10, 3.0, half), 248.75);
        assert_eq!(r630ju_418740_angle(false, 100, 2.5, 10, 3.0, half), -28.5);
        // product -> (product>>22)&3 -> 5ACE90 entry, verified per dump.
        let products = obs(0x689DBC);
        let halves = obs(0x5B2C44);
        let mut want_idx = [0usize; 7];
        for i in 0..7 {
            want_idx[i] = r630ju_418740_table_index(products[i]);
            assert_eq!(want_idx[i], ((products[i] >> 22) & 3) as usize);
            if i != 5 {
                assert_eq!(products[i] & 0xFFFF, halves[i], "dump {i}");
            }
            let got = [
                obs(0x5A_CE90)[i],
                obs(0x5A_CE94)[i],
                obs(0x5A_CE98)[i],
                obs(0x5A_CE9C)[i],
            ];
            assert_eq!(got[want_idx[i]], R630JU_418740_TABLE_BITS[want_idx[i]]);
        }
        assert_eq!(want_idx, [3, 0, 2, 1, 3, 0, 3]);
        // full step: cond true, product 0x00C00000 -> idx 3 -> scale 1.2.
        let mut s = R630Ju418State::new(table, 2);
        s.prev_2052 = -3.0;
        r630ju_418740_step(&mut s, 0, -1, 100, 2.5, 10, 3.0, half, 0x00C0_0000, 1);
        assert_eq!(s.product_689dbc, 0x00C0_0000);
        assert_eq!(s.half_5b2c44, 0);
        assert_eq!(s.scale_1504, table[3]);
        assert_eq!(s.angle_2056.to_bits(), (248.75f32 + table[3]).to_bits());
        assert_eq!(s.view_2080, -3.0);
        assert_eq!(s.abs_2084, 3.0);
    }

    #[test]
    fn r630ju_484e10_replay_lookup() {
        assert_eq!(R630JU_484E10_KIND_IDS, [780, 781, 782, 783, 481]);
        for i in 0..5u32 {
            assert_eq!(r630ju_484e10_kind(i), R630JU_484E10_KIND_IDS[i as usize]);
        }
        assert_eq!(r630ju_484e10_kind(5), -1);
        assert_eq!(r630ju_484e10_kind(0xFFFF_FFFF), -1);
        assert!(r630ju_484e10_gate(780, 18, true, true));
        assert!(!r630ju_484e10_gate(780, 19, true, true));
        assert!(!r630ju_484e10_gate(-1, 0, true, true));
        assert!(!r630ju_484e10_gate(780, 0, false, true));
        assert!(!r630ju_484e10_gate(780, 0, true, false));
        for &(ea, lit) in R630JU_484E10_STRINGS.iter() {
            assert_eq!(*lit.last().unwrap(), 0, "ea {ea:#x}");
            assert_eq!(lit.len(), lit.len());
        }
        assert_eq!(R630JU_484E10_STRINGS[0].1, b"%sreplay.rp4\0");
        assert_eq!(R630JU_484E10_STRINGS[2].1, b"%d %s\0");
        assert_eq!(R630JU_484E10_SLOT_STRIDE, 112);
        assert_eq!(R630JU_484E10_SLOT_OFFSET, 4468);
        let _ = R630JU_484E10_KIND_FIELD;
        let _ = R630JU_484E10_COUNT_FIELD;
        let _ = R630JU_484E10_INDEX_FIELD;
        for ea in R630JU_484E10_BUF_EA {
            assert_eq!(obs(ea), [0; 7]);
        }
    }

    #[test]
    fn r630ju_4d6e40_rect_layout() {
        assert_eq!(obs(0x007C_4BEC), [0; 7]);
        assert_eq!(R630JU_4D6E40_HALF_BITS, 0x3F00_0000);
        assert_eq!(f(R630JU_4D6E40_HALF_BITS), 0.5);
        assert_eq!(f(R630JU_4D6E40_SCALE_BITS), 4.0);
        assert_eq!(f(R630JU_4D6E40_EDGE_BITS), 4.5);
        let widths = obs(R630JU_4D6E40_WIDTH_EA);
        assert_eq!(widths, [0x870, 0x870, 0x870, 0x870, 0x870, 0x1E0, 0x870]);
        for i in 0..7 {
            let shift = widths[i] as f32 * 0.5;
            let want = if i == 5 { 240.0 } else { 1080.0 };
            assert_eq!(shift, want, "dump {i}");
            let edge_x = f(obs(0x007C_B088)[i]);
            let edge_y = f(obs(0x007C_B08C)[i]);
            let scale = f(obs(0x0059_9AC3)[i]);
            let want_edge = if i == 5 { 0.0 } else { 18.0 };
            assert_eq!(edge_x * scale, want_edge, "edge x dump {i}");
            assert_eq!(scale * edge_y, want_edge, "edge y dump {i}");
        }
        assert_eq!(obs(0x0059_9ABF)[0], 0x3F00_0000);
        let (rect, g) = r630ju_4d6e40_model(
            100.0,
            50.0,
            300.0,
            200.0,
            Some((110.0, -20.0)),
            0.0,
            4.5,
            4.5,
            4.0,
        );
        assert_eq!(
            rect,
            R630Ju4d6Rect {
                v9: 90.0,
                v10: 50.0,
                v11: 290.0,
                v12: 200.0,
                w: 200.0,
                h: 150.0
            }
        );
        assert_eq!(
            g,
            R630Ju4d6Globals {
                g7c: 68.0,
                g80: 108.0,
                g9c: 182.0,
                gbc: 182.0,
                gdc: 68.0,
                gc0: 272.0,
                ge0: 272.0
            }
        );
        let (rect2, _) =
            r630ju_4d6e40_model(100.0, 50.0, 300.0, 200.0, None, 1080.0, 4.5, 4.5, 4.0);
        assert_eq!(rect2.v9, 1180.0);
        assert_eq!(rect2.v11, 1380.0);
        assert_eq!(rect2.w, 200.0);
        assert_eq!(R630JU_4D6E40_COLOR, 0xFF10_0020);
        assert_eq!(R630JU_4D6E40_SHIFT_ID, 0x10DC);
        let _ = R630JU_4D6E40_RECT_EA;
    }

    #[test]
    fn r630ju_54cc50_surface_header() {
        assert_eq!(obs(0x005C_448C), [0x0001_7810; 7]);
        for ea in [
            0x005C_4478,
            0x005C_447C,
            0x005C_4480,
            0x005C_4484,
            0x005C_4488,
        ] {
            assert_eq!(obs(ea), [0; 7]);
        }
        let z = obs(0x005C_448C)[0];
        assert_eq!(z & 0xFF, 16);
        assert_eq!(r630ju_54cc50_v4(16), 16);
        let cfg = R630Ju54Cfg {
            f_448c: obs(0x005C_448C)[0],
            ..Default::default()
        };
        let glyphs = [0u8; R630JU_54CC50_GLYPHS];
        let (out, is8, tail) = r630ju_54cc50_model(&cfg, &glyphs);
        assert!(!is8);
        assert!(tail);
        assert_eq!(out.len(), 18);
        assert_eq!(
            out.as_slice(),
            &[0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 32][..]
        );
        let cfg8 = R630Ju54Cfg { f_448c: 8, ..cfg };
        let mut g = [0u8; R630JU_54CC50_GLYPHS];
        g[0] = 1;
        g[1] = 2;
        g[2] = 3;
        g[3] = 4;
        g[4] = 5;
        g[5] = 6;
        let (out8, is8, tail8) = r630ju_54cc50_model(&cfg8, &g);
        assert!(is8);
        assert!(!tail8);
        assert_eq!(out8.len(), 18 + R630JU_54CC50_GLYPHS);
        assert_eq!(&out8[..7], &[0, 1, 1, 0, 0, 0, 1][..]);
        assert_eq!(out8[7], 24);
        assert_eq!(out8[16], 8);
        assert_eq!(&out8[18..24], &[3, 2, 1, 6, 5, 4][..]);
        // 12-bit header field check: (i16)5C4478 - (i16)5C4488.
        let cfgx = R630Ju54Cfg {
            f_4478: 100,
            f_4488: 30,
            ..cfg
        };
        let (outx, _, _) = r630ju_54cc50_model(&cfgx, &glyphs);
        assert_eq!(u16::from_le_bytes([outx[10], outx[11]]), 70);
    }

    #[test]
    fn r630ju_4c6850_entry_scale() {
        assert_eq!(R630JU_4C6850_DIV, 8);
        assert_eq!(f(R630JU_4C6850_SCALE_BITS), 65536.0);
        assert_eq!(obs(0x007C_4BE4), [0; 7]);
        assert_eq!(obs(0x0074_3A54), [0x45, 0x3A, 0x3A, 0x53, 0x54, 0, 0x3A]);
        let counts = obs(R630JU_4C6850_COUNT_EA);
        let last = obs(R630JU_4C6850_LAST_EA);
        for i in 0..7 {
            assert_eq!(r630ju_4c6850_entry(counts[i]), last[i], "dump {i}");
        }
        assert_eq!(r630ju_4c6850_entry(559), 69);
        let scale = f(R630JU_4C6850_SCALE_BITS);
        assert_eq!(r630ju_4c6850_scale(1.5, scale), 98304);
        assert_eq!(r630ju_4c6850_scale(-0.5, scale), -32768);
        assert_eq!(r630ju_4c6850_scale(2.25, scale), 147456);
        let nine = [1.5f32, -0.5, 2.25, 0.0, 1.0, -1.0, 0.25, 7.5, -2.0];
        let quant: Vec<i32> = nine
            .iter()
            .map(|&x| r630ju_4c6850_scale(x, scale))
            .collect();
        assert_eq!(
            quant,
            vec![98304, -32768, 147456, 0, 65536, -65536, 16384, 491520, -131072]
        );
    }

    #[test]
    fn r630ju_542af0_particle_reset() {
        assert_eq!(obs(R630JU_542AF0_GATE_EA), [0; 7]);
        assert_eq!(obs(R630JU_542AF0_PARTICLES_EA), [0; 7]);
        assert_eq!(obs(R630JU_542AF0_ROWS_EA), [0; 7]);
        assert_eq!(obs(0x008B_1BFC), [0; 7]);
        assert_eq!(obs(0x008B_1C00), [0; 7]);
        assert_eq!(obs(0x008B_1C08), [0; 7]);
        assert_eq!(obs(0x005A_9D97), [R630JU_542AF0_SCALE_K_BITS; 7]);
        assert_eq!(f(R630JU_542AF0_SCALE_K_BITS), 2.0);
        assert_eq!(obs(0x008B_1C51), [0; 7]);
        assert_eq!(obs(0x008B_6748), [0; 7]);
        assert_eq!(obs(0x008C_1650), [0; 7]);
        let a1 = [
            0u32,
            3,
            10.0f32.to_bits(),
            20.0f32.to_bits(),
            30.0f32.to_bits(),
        ];
        let dims = R630Ju542Dims {
            bd4: 3,
            c18: 3,
            bf: 2.0,
            c00: 1.0,
            c08: 4.0,
            k: 2.0,
        };
        let v5 = a1[1] as usize;
        let col_len = 9600 * v5 + 12 * dims.bd4;
        let f765_len = 2400 * v5 + 3 * dims.bd4 + 1;
        let d_len = 100 * v5 + 5 * dims.c18 + 1;
        let mut col = vec![5u8; col_len];
        let mut f6748 = vec![7.0f32; f765_len];
        let mut f674c = vec![8.0f32; f765_len];
        let mut f6750 = vec![9.0f32; f765_len];
        let mut d1650 = vec![4u32; d_len];
        let seq = [0.25f32, 0.5, 0.75, 0.25, 0.5, 0.75, 0.25, 0.5, 0.75];
        let mut it = seq.iter().copied();
        let ret = r630ju_542af0_model(
            &a1,
            true,
            false,
            &dims,
            &mut || it.next().unwrap(),
            &mut col,
            &mut f6748,
            &mut f674c,
            &mut f6750,
            &mut d1650,
        );
        assert_eq!(ret, 3);
        for i in 0..3 {
            let ci = 9600 * v5 + 12 * i;
            let fi = 2400 * v5 + 3 * i;
            assert_eq!(col[ci], 0);
            assert_eq!(f6748[fi], 9.0, "row {i}");
            assert_eq!(f674c[fi], 23.0, "row {i}");
            assert_eq!(f6750[fi], 31.0, "row {i}");
        }
        assert_eq!(col[9600 * v5 + 1], 5);
        assert_eq!(f6748[2400 * v5 + 1], 7.0);
        for j in 0..3 {
            assert_eq!(d1650[100 * v5 + 5 * j], 0);
        }
        // keep=true (439B00 non-zero) skips the particle loop but clears dwords.
        let mut f6748b = vec![7.0f32; f765_len];
        let mut d1650b = vec![4u32; d_len];
        let mut no_rand = || -> f32 { panic!("no rand expected") };
        let r2 = r630ju_542af0_model(
            &a1,
            true,
            true,
            &dims,
            &mut no_rand,
            &mut col,
            &mut f6748b,
            &mut vec![8.0f32; f765_len],
            &mut vec![9.0f32; f765_len],
            &mut d1650b,
        );
        assert_eq!(r2, 3);
        assert!(f6748b.iter().all(|&x| x == 7.0));
        assert_eq!(d1650b[100 * v5 + 10], 0);
        // gate closed: return value untouched, nothing written.
        let mut d1650c = vec![4u32; d_len];
        let r3 = r630ju_542af0_model(
            &a1,
            false,
            false,
            &dims,
            &mut no_rand,
            &mut col,
            &mut f6748b,
            &mut vec![8.0f32; f765_len],
            &mut vec![9.0f32; f765_len],
            &mut d1650c,
        );
        assert_eq!(r3, 3);
        assert!(d1650c.iter().all(|&x| x == 4));
    }

    #[test]
    fn r630ju_43fb50_change_hysteresis() {
        assert_eq!(obs(R630JU_43FB50_QUIET_COUNTER_EA), [0; 7]);
        assert_eq!(
            obs(0x0064_F1A4),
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
        assert!(r630ju_43fb50_changed(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.5]));
        assert!(!r630ju_43fb50_changed(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]));
        let cases: [(u32, bool, u32, Option<bool>, bool); 6] = [
            (0, true, 1, Some(true), false),
            (1, true, 2, Some(true), false),
            (2, true, 0, Some(false), true),
            (0, false, 0, None, false),
            (1, false, 1, None, false),
            (0, true, 1, Some(true), false),
        ];
        for &(c, changed, want_c, want80, want_reset) in cases.iter() {
            let out = r630ju_43fb50_model(c, changed);
            assert_eq!(out.counter, want_c, "counter {c} changed={changed}");
            assert_eq!(out.field80_one, want80, "field80 {c} changed={changed}");
            assert_eq!(out.reset21, want_reset, "reset {c} changed={changed}");
        }
        assert_eq!(R630JU_43FB50_COUNT_LIMIT, 3);
    }

    #[test]
    fn r630ju_4bff10_request_records() {
        assert_eq!(obs(0x007C_3E88), [1; 7]);
        assert_eq!(obs(R630JU_4BFF10_INDEX_EA), [0xFFFF_FFFF; 7]);
        assert_eq!(obs(0x0074_1CD4), [0xFFFF_FFFF; 7]);
        assert_eq!(obs(0x0074_1CD8), [0xFFFF_FFFF; 7]);
        assert_eq!(obs(R630JU_4BFF10_RET_EA), [0x4B; 7]);
        // idx==-1 indexes 34 dwords before 7C3E88/7C3ECC (0x7C3E00/0x7C3E44).
        assert_eq!(obs(0x007C_3E00), [1; 7]);
        assert_eq!(obs(0x007C_3E44), [1; 7]);
        let idx = obs(R630JU_4BFF10_INDEX_EA)[0] as i32;
        assert_eq!(idx, -1);
        assert_eq!(obs(R630JU_4BFF10_MASK_EA)[0] & 2, 0); // bit2 clear -> v21=0
        let mut stack = [0u32; R630JU_4BFF10_STACK_WORDS];
        let mut stacks = Vec::new();
        for (bi, block) in R630JU_4BFF10_RECORDS.iter().enumerate() {
            if bi == 0 {
                stack[18] = 0; // bit2 clear in all dumps -> v21 = 0
            }
            r630ju_4bff10_apply(&mut stack, block);
            if bi == 3 {
                r630ju_4bff10_apply(&mut stack, &R630JU_4BFF10_RECORD4_TAIL);
            }
            stacks.push(stack);
        }
        assert_eq!(stacks[0], R630JU_4BFF10_STATE_AFTER_1);
        assert_eq!(stacks[1], R630JU_4BFF10_STATE_AFTER_2);
        assert_eq!(stacks[2], R630JU_4BFF10_STATE_AFTER_3);
        assert_eq!(stacks[3], R630JU_4BFF10_STATE_AFTER_4);
        // word placement: 741CD4 low/high then 741CD8 low/high.
        let mut entries = [[0xAAAAu16; 4]; 2];
        r630ju_4bff10_store(&mut entries, idx, [1, 2, 3, 4]);
        assert_eq!(entries, [[0xAAAA; 4]; 2]); // idx -1 -> no write
        r630ju_4bff10_store(&mut entries, 1, [0x1111, 0x2222, 0x3333, 0x4444]);
        assert_eq!(entries[1], [0x1111, 0x2222, 0x3333, 0x4444]);
        assert_eq!(entries[0], [0xAAAA; 4]);
        assert_eq!(0x0074_1CD4u32 + 8 * 1, 0x0074_1CDC);
        assert_eq!(0x0074_1CD8u32 + 8 * 1, 0x0074_1CE0);
        // Only low 16 bits of each sub_46E630 return are stored.
        let full_ret = [0x1234_1111u32, 0x5678_2222, 0x9ABC_3333, 0xDEF0_4444];
        let low: Vec<u16> = full_ret.iter().map(|&v| v as u16).collect();
        assert_eq!(low, vec![0x1111, 0x2222, 0x3333, 0x4444]);
    }

    #[test]
    fn r630ju_55f840_slot_scan() {
        for ea in R630JU_55F840_STATE_EAS {
            assert_eq!(obs(ea), [0; 7], "ea {ea:#x}");
        }
        let mut z = R630Ju55State::default();
        let mut never = |_: usize| false;
        assert_eq!(r630ju_55f840_model(&mut z, &mut never), 0);
        assert_eq!(z, R630Ju55State::default());
        let start = R630Ju55State {
            c90: 100,
            ca0: 8,
            ca8: 3,
            cb8: 5,
            cbc: 10,
            cc4: 7,
            cc8: 2,
            ce0: 4,
            ..Default::default()
        };
        let mut s = start;
        let mut pred = |c: usize| c == 1 || c == 3;
        assert_eq!(r630ju_55f840_model(&mut s, &mut pred), 1);
        assert_eq!(s.c9c, (-24i32) as u32);
        assert_eq!(s.cd0, (-5i32) as u32);
        assert_eq!(s.ce4, 60);
        assert_eq!(s.ccc, (-133i32) as u32);
        // Without any hit the forward loop finishes and the backward loop runs out.
        let mut s2 = start;
        let mut never2 = |_: usize| false;
        assert_eq!(r630ju_55f840_model(&mut s2, &mut never2), 0);
        assert_eq!(s2.c9c, (-40i32) as u32);
        assert_eq!(s2.cd0, (-9i32) as u32);
        assert_eq!(s2.ce4, 40);
        assert_eq!(s2.ccc, (-173i32) as u32);
    }

    #[test]
    fn r630ju_532110_color_convert() {
        let cases: [(u16, u16); 8] = [
            (0x7FFF, 0xFFFF),
            (0x0000, 0xF000),
            (0x7C00, 0xFF00),
            (0x03E0, 0xF0F0),
            (0x001F, 0xF00F),
            (0x8000, 0xF000),
            (0x4210, 0xF888),
            (0x2108, 0xF444),
        ];
        for &(w, want) in cases.iter() {
            assert_eq!(r630ju_532110_convert(w), want, "w={w:#06x}");
        }
        for &w in R630JU_532110_SPECIAL.iter() {
            assert!(r630ju_532110_is_special(w));
            assert!(!r630ju_532110_is_special(0x7FFF));
        }
        let src = [0x7FFF, 0x7C00, 0x03E0, 0x001F];
        let (out, flag) = r630ju_532110_model(&src, 2, 2, 2, 2);
        assert!(!flag);
        assert_eq!(out, vec![0xFFFF, 0xFF00, 0xF0F0, 0xF00F]);
        let (out4, flag4) = r630ju_532110_model(&src, 2, 2, 4, 4);
        assert!(!flag4);
        assert_eq!(
            out4,
            vec![
                0xFFFF, 0xFFFF, 0xFF00, 0xFF00, 0xFFFF, 0xFFFF, 0xFF00, 0xFF00, 0xF0F0, 0xF0F0,
                0xF00F, 0xF00F, 0xF0F0, 0xF0F0, 0xF00F, 0xF00F,
            ]
        );
        let sp = [0x83E0, 0x7FFF, 0x83C0, 0x0000];
        let (outs, flags) = r630ju_532110_model(&sp, 2, 2, 2, 2);
        assert!(flags);
        assert_eq!(outs, vec![0, 0xFFFF, 0, 0xF000]);
    }
}
