//! Round 629 Batch JP -- dump-numeric alignment of 12 functions (353..362 B, callers=2).
//!
//! Evidence is limited to the decompiled bodies (`re/decompiled/all/`), capstone over
//! the pinned ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`, never raw
//! VA indexing). All twelve code ranges are byte-identical in 7/7 dumps: total 4277 B
//! (2x353 + 3x354 + 2x355 + 357 + 358 + 2x361 + 362).
//!
//! The dump observations live in the const tables below; the executable models are
//! driven by those constants and by the disassembly immediates. Test names match the
//! `rust_impl` column of `build/recon/agent_round629/batch_jp/ledger_rows.json`.

#![allow(dead_code)]

pub const R629JP_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R629JpFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R629JP_FUNCS: [R629JpFn; 12] = [
    R629JpFn {
        name: "sub_415E70",
        ea: 0x0041_5E70,
        size: 353,
        sha256: "91407c1aaecd24c38949a60c9235d1dc4af0ed4a4e773b5b9a8805d357ea05c0",
        fnv64: 0xB754_7EED_3530_2BDF,
        semantic: "v12=5CCE24==0?0x4F:(==1?0x4E:undef); if 87EE74+3<14: 413420(v12); (4132E0(1)||rand%100>50)?413420(0x58):(rand%100<=50?0x86:0x88)413A80(0,2,0,v5,dword[*(a1+0x29c)+0x1e8]); v11=41D060(); if 15<v11<32 v11-=16; 413F90(2,&v11,a2); 413330(0,2,0,0); 87EE74+2>=14||4132E0(0)?413DA0(0,1):(413EF0;413550(0,0,0,75);413F90(0,&v11,0)); return 413330(0,0,0,0)",
        test: "r629jp_415e70_menu_flow",
    },
    R629JpFn {
        name: "sub_4AEE90",
        ea: 0x004A_EE90,
        size: 353,
        sha256: "9f976f50598229a9ed4427c4cf60d39305d0ac5ac858ab931380d1eb34ad5b78",
        fnv64: 0x87A4_D6B7_8F1F_78E7,
        semantic: "v7=47F320(dword[a1+0x1c],&v8,a2); name==tracks|rectrk?35:15; if word[a1+0x64]!=0&&v7!=0: word[a1+0x2a]=40; while signed word[v7+2i]!=0 (signed max of 49F240(530080(word),0)); byte[a1+0xb]&8 -> +=49F240('(AAA)',0)+10; +=v9+5; word[a1+0x2c]=16*word[a1+0x7a]+14; word[a1+0x28]=word[a1+0xc]-word[a1+0x2a]; word[a1+0x26]=word[a1+0xe]+16; else 4AD630(a1); return 0",
        test: "r629jp_4aee90_layout",
    },
    R629JpFn {
        name: "sub_475900",
        ea: 0x0047_5900,
        size: 354,
        sha256: "f10293ba38ab3545a631aa1b6a0eca2d8cfaef1220a476db1c57de0afde1d121",
        fnv64: 0x5823_709C_2B64_72F4,
        semantic: "copy a1 path; strrchr(path,'\\\\')+1 -> overwrite filename with 'carp.txt'; dst=fopen(a1,'r+b'); src=fopen(path,'rb'); fseek END/ftell on dst then src; rewind dst, 512-byte fread/fwrite loop; fclose(src); fseek(dst,16)+4758C0(dst,dst_size); fseek(dst,20)+4758C0(dst,src_size); fclose(dst)",
        test: "r629jp_475900_carp_copy",
    },
    R629JpFn {
        name: "sub_530B40",
        ea: 0x0053_0B40,
        size: 354,
        sha256: "025557b526a9a49a828f395410ef0457b4ba61e850d2a587fa0a3b80aa01c902",
        fnv64: 0x662B_25CF_173F_E4B6,
        semantic: "row_bytes=ceil(a4/2); *a7=0; v17=a3/a6 f32; for i<a6: for j<a5: row=trunc(i*v17); byte=src[a2+row_bytes*row+j/2]; nibble = j odd? byte&0xF : byte>>4; nonzero -> (n<<12)|(n<<7)|(n<<1), zero -> 0 and *a7=1; returns a6",
        test: "r629jp_530b40_nibble_expand",
    },
    R629JpFn {
        name: "sub_564705",
        ea: 0x0056_4705,
        size: 354,
        sha256: "4bae638de9a92b27e4d9ca0db45bd9c147f9faee47710bbefeec5afea3ccff39",
        fnv64: 0x6B5A_E5D8_0258_E910,
        semantic: "fast copy: if dst&7!=0 head copies 1/2/4 when dst bit set and n enough; loops n>=128 (16 qwords), >=32 (4), >=8 (1), each qword i64->f64->i64 via fild/fistp; tail copies 4/2/1 bytes; returns advanced dst",
        test: "r629jp_564705_fast_copy",
    },
    R629JpFn {
        name: "sub_451D70",
        ea: 0x0045_1D70,
        size: 355,
        sha256: "6e5d5f29951e3e41a3bf215f3a5c5246a348f57f719b21a82e029537c72b71ce",
        fnv64: 0xEF41_91C1_3D0B_E731,
        semantic: "memset 0x84 @67EAC0; path=sprintf('%smam.dat',4FC9D0(eax=9)); f=fopen(path,'rb'); 3 passes x 11 fread(&v,4,1,f)==1 else return 0 without fclose; table dword[67EAC0+12*i+{0,4,8}]=v; fclose; return 1",
        test: "r629jp_451d70_mam_table",
    },
    R629JpFn {
        name: "sub_4B76A0",
        ea: 0x004B_76A0,
        size: 355,
        sha256: "523bad64c0b4f24a226cc57fc07e62bae92b414d2cbdf4d6cc7c7e44f6464a77",
        fnv64: 0xC758_90DC_8D1C_9E14,
        semantic: "if dword[a1+0x160]==0 return false; bswap32 dwords a1[93](+0x174), a1[96](+0x180), a1[95](+0x17c); a1[98](+0x188)=545990(ecx=a2,eax=0x5989C0,edx=a1[96]+0x20,ebx=0x10); if 0 return false; 554150(); a1[89](+0x164)=5542E0(eax=0,edx=a1[98],ebx=a1[96]+0x20); return a1[89]!=0",
        test: "r629jp_4b76a0_bswap_decode",
    },
    R629JpFn {
        name: "sub_528090",
        ea: 0x0052_8090,
        size: 357,
        sha256: "ede8865504a1941556fda3ff209dc83f04ab06498d4f1875bc5ec67d9e1d2670",
        fnv64: 0xBAA9_D514_BE84_6489,
        semantic: "fields=a1[5..8]; v7=[a2,a3,a4,0,0,0]; 5277D0(5BF820,v7,1.0,...); 5277D0(5BF700,...); m=853B5C%48; if m<8 && rand48&1: v7[3..6]=args, 527C90(a1,args,20.0); r=rand48; if r&7: angle=m*(1/48), vel=fields*0.5, return 5277D0(5BF790,v7,angle,...) with result+0x40=0; else return (char*)r",
        test: "r629jp_528090_effect_spawn",
    },
    R629JpFn {
        name: "sub_430130",
        ea: 0x0043_0130,
        size: 358,
        sha256: "62ca8af4ab313b9a940c935c970dec9dbbe28f9f3bfb902ef22d5ee9351723b7",
        fnv64: 0x4BD2_DF0E_9D8F_182C,
        semantic: "p=5CF390[a1]; if 0 return a1; p[1]=0; for i<16: a=p+12i+36,b=p+12i+228; if a!=-1 54B010(a); if b!=-1 54B010(b); a=b=-1; if (7C4BEC!=1&&a1==0)||a1==1 54B950(eax=0x42F350); 545B30(5CF398[8a1]); 545B30(5CF39C[8a1]); 545B30(5CF390[4a1]); 5CF390[a1]=0; return a1",
        test: "r629jp_430130_slot_free",
    },
    R629JpFn {
        name: "sub_44DC60",
        ea: 0x0044_DC60,
        size: 361,
        sha256: "477caaa4378488b26ede2322ffc185cce13ba9e35d05b8ca07fb20234d3c9a7a",
        fnv64: 0x511A_FDE6_B0DF_77E7,
        semantic: "if byte[a1+0x1a6]!=0 && (dword[a1+0x1ac]&0x7fffffff)==0 && dot(a1+0x14,a1+0xb0)>0: v440[i]=dot(a1+0x58,row_i of 3x3@0x34), x*=676110,z*=676108; if byte[a1+0x1f8]&4: x+=f[a1+0x430]*676114, z-=f[a1+0x428]*67610c; 546FE0 transposes 3x3; a1+0x58..60[i]=dot(v440,t[i])",
        test: "r629jp_44dc60_basis_transform",
    },
    R629JpFn {
        name: "sub_511FA0",
        ea: 0x0051_1FA0,
        size: 361,
        sha256: "afe5ed9c2a1254d8d295d6a740eaff61e25b30f5381cb6b5708125d1afe72003",
        fnv64: 0x265B_C270_3896_5C98,
        semantic: "if pos[a1]==0: byte_82AE98[829078]!=0 ? 512BC0()+copy 128B to 8290CC+128a1 : 8290A0=3; out4=planes 8290CC/EC/10C/12C at 128a1+pos[a1]; v1=7C4BEC; pos[a1]++; if ((v1<2||7C4D24!=a1)&&v1!=0): v1==1&&gate[36a1]!=0&&853B58!=0 -> 511790(a1); else if gate0!=0&&853B58!=0 -> 511790(0); if pos[a1]==32 pos=0; return a1",
        test: "r629jp_511fa0_plane_cycler",
    },
    R629JpFn {
        name: "sub_411720",
        ea: 0x0041_1720,
        size: 362,
        sha256: "151dc8c276b26c2c2b94d98daaada36eae72d23d3f99b9f656b4ecc6d27bcddd",
        fnv64: 0x820E_A3B4_2BB7_24B8,
        semantic: "ecx=661A64; r=41DA90(eax=a1); if r!=0 return r; off=32*dword[*(a1+0x218)+0x6c]; if dword[5ABC90+off]<=2 return off; if 41DD20(eax=a1,edx=0)!=0 return r; for i<3: v6=5CCE44[i]; if v6&&word_5CCE62[i]&&(7C4D10!=2||flags&4): (7C4D10==1&&flags&4==0 || 7C4D10==0) && ecx/2>dword[a1+0x2a4] -> return ecx/2; if -5CCE50[i]<13 && > trunc((f[v6+0x98]+f[a1+0x98]+2.5)*dbl591848) -> 5CCF10[i]+=15; return 2, 661A64=ecx",
        test: "r629jp_411720_actor_tick",
    },
];

pub const R629JP_TOTAL_BYTES: u32 = 4277;

// ---------------------------------------------------------------------------
// Dump observation tables (order = R629JP_DUMPS; read via kit.load() only)
// ---------------------------------------------------------------------------

pub struct R629JpU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub struct R629JpU16Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u16; 7],
}

pub struct R629JpBytesObs {
    pub label: &'static str,
    pub ea: u32,
    pub bytes: &'static [u8],
}

pub const R629JP_U32_OBS: &[R629JpU32Obs] = &[
    // sub_415E70
    R629JpU32Obs {
        label: "415E70.5CCE24",
        ea: 0x005C_CE24,
        vals: [0; 7],
    },
    R629JpU32Obs {
        label: "415E70.87EE74",
        ea: 0x0087_EE74,
        vals: [0; 7],
    },
    // sub_4AEE90 / sub_475900 / sub_451D70 / sub_4B76A0 have byte-string observations
    // below; sub_530B40 and sub_564705 are pure conversions with no globals.
    // sub_451D70: first three dwords of the 3x11 table at 67EAC0 (stride 12).
    R629JpU32Obs {
        label: "451D70.67EAC0",
        ea: 0x0067_EAC0,
        vals: [1; 7],
    },
    R629JpU32Obs {
        label: "451D70.67EAC4",
        ea: 0x0067_EAC4,
        vals: [26; 7],
    },
    R629JpU32Obs {
        label: "451D70.67EAC8",
        ea: 0x0067_EAC8,
        vals: [99; 7],
    },
    // sub_528090
    R629JpU32Obs {
        label: "528090.853B5C",
        ea: 0x0085_3B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R629JpU32Obs {
        label: "528090.5BF820",
        ea: 0x005B_F820,
        vals: [9; 7],
    },
    R629JpU32Obs {
        label: "528090.5BF700",
        ea: 0x005B_F700,
        vals: [7; 7],
    },
    R629JpU32Obs {
        label: "528090.5BF790",
        ea: 0x005B_F790,
        vals: [8; 7],
    },
    R629JpU32Obs {
        label: "528090.59EF6D",
        ea: 0x0059_EF6D,
        vals: [0x3F00_0000; 7],
    },
    R629JpU32Obs {
        label: "528090.59EF65.lo",
        ea: 0x0059_EF65,
        vals: [0x5555_5555; 7],
    },
    R629JpU32Obs {
        label: "528090.59EF65.hi",
        ea: 0x0059_EF69,
        vals: [0x3F95_5555; 7],
    },
    // sub_430130
    R629JpU32Obs {
        label: "430130.5CF390",
        ea: 0x005C_F390,
        vals: [
            96653256, 53071816, 53792712, 53202888, 53071816, 0, 52547528,
        ],
    },
    R629JpU32Obs {
        label: "430130.5CF398",
        ea: 0x005C_F398,
        vals: [
            96660224, 53078784, 53799680, 53209856, 53078784, 0, 52554496,
        ],
    },
    R629JpU32Obs {
        label: "430130.5CF39C",
        ea: 0x005C_F39C,
        vals: [
            96653704, 53072264, 53793160, 53203336, 53072264, 0, 52547976,
        ],
    },
    R629JpU32Obs {
        label: "430130.5CF394",
        ea: 0x005C_F394,
        vals: [0; 7],
    },
    R629JpU32Obs {
        label: "430130.5CF3A0",
        ea: 0x005C_F3A0,
        vals: [0; 7],
    },
    R629JpU32Obs {
        label: "430130.5CF3A4",
        ea: 0x005C_F3A4,
        vals: [0; 7],
    },
    // sub_44DC60 (const floats stored as raw bits)
    R629JpU32Obs {
        label: "44DC60.676110",
        ea: 0x0067_6110,
        vals: [0x3E19_999A; 7],
    },
    R629JpU32Obs {
        label: "44DC60.676108",
        ea: 0x0067_6108,
        vals: [0x3F80_0000; 7],
    },
    R629JpU32Obs {
        label: "44DC60.676114",
        ea: 0x0067_6114,
        vals: [0xBB67_FF58; 7],
    },
    R629JpU32Obs {
        label: "44DC60.67610C",
        ea: 0x0067_610C,
        vals: [0xBD23_D70A; 7],
    },
    // shared mode flags
    R629JpU32Obs {
        label: "7C4BEC",
        ea: 0x007C_4BEC,
        vals: [0; 7],
    },
    // sub_511FA0
    R629JpU32Obs {
        label: "511FA0.7C4D24",
        ea: 0x007C_4D24,
        vals: [0; 7],
    },
    R629JpU32Obs {
        label: "511FA0.853B58",
        ea: 0x0085_3B58,
        vals: [1, 0, 0, 1, 1, 0, 0],
    },
    R629JpU32Obs {
        label: "511FA0.829078",
        ea: 0x0082_9078,
        vals: [0; 7],
    },
    R629JpU32Obs {
        label: "511FA0.82907C",
        ea: 0x0082_907C,
        vals: [24, 9, 10, 15, 17, 0, 11],
    },
    R629JpU32Obs {
        label: "511FA0.8290A0",
        ea: 0x0082_90A0,
        vals: [0; 7],
    },
    R629JpU32Obs {
        label: "511FA0.8294CC",
        ea: 0x0082_94CC,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R629JpU32Obs {
        label: "511FA0.8294CC1",
        ea: 0x0082_94F0,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R629JpU32Obs {
        label: "511FA0.8294CC2",
        ea: 0x0082_9514,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R629JpU32Obs {
        label: "511FA0.82AE98",
        ea: 0x0082_AE98,
        vals: [
            0x0020_0020,
            0x0020_0020,
            0x0020_0020,
            0x0020_0020,
            0x0020_0020,
            0,
            0x0020_0020,
        ],
    },
    // sub_411720
    R629JpU32Obs {
        label: "411720.661A64",
        ea: 0x0066_1A64,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R629JpU32Obs {
        label: "411720.7C4D10",
        ea: 0x007C_4D10,
        vals: [1; 7],
    },
    R629JpU32Obs {
        label: "411720.5CCE44.0",
        ea: 0x005C_CE44,
        vals: [6703336, 0, 6708880, 0, 0, 0, 0],
    },
    R629JpU32Obs {
        label: "411720.5CCE44.1",
        ea: 0x005C_CE48,
        vals: [6700564, 6697792, 6706108, 6706108, 6700564, 0, 6703336],
    },
    R629JpU32Obs {
        label: "411720.5CCE44.2",
        ea: 0x005C_CE4C,
        vals: [0, 6700564, 0, 6706108, 6700564, 0, 6706108],
    },
    R629JpU32Obs {
        label: "411720.5CCE50.0",
        ea: 0x005C_CE50,
        vals: [
            0xFFFF_FFFD,
            0xFFFF_FFF6,
            0xFFFF_FFFD,
            0xFFFF_FFF6,
            0xFFFF_FFF6,
            0,
            0xFFFF_FFF6,
        ],
    },
    R629JpU32Obs {
        label: "411720.5CCE50.1",
        ea: 0x005C_CE54,
        vals: [
            0xFFFF_FFFA,
            0xFFFF_FFFA,
            0xFFFF_FFFA,
            0xFFFF_FFFD,
            0xFFFF_FFFE,
            0,
            0xFFFF_FFFA,
        ],
    },
    R629JpU32Obs {
        label: "411720.5CCE50.2",
        ea: 0x005C_CE58,
        vals: [
            0xFFFF_FFF6,
            0xFFFF_FFFD,
            0xFFFF_FFF6,
            0xFFFF_FFFD,
            0xFFFF_FFFE,
            0,
            0xFFFF_FFFD,
        ],
    },
    R629JpU32Obs {
        label: "411720.5CCF10.0",
        ea: 0x005C_CF10,
        vals: [0; 7],
    },
    R629JpU32Obs {
        label: "411720.5CCF10.1",
        ea: 0x005C_CF14,
        vals: [0; 7],
    },
    R629JpU32Obs {
        label: "411720.5CCF10.2",
        ea: 0x005C_CF18,
        vals: [0; 7],
    },
    R629JpU32Obs {
        label: "411720.591844",
        ea: 0x0059_1844,
        vals: [0x4020_0000; 7],
    },
    R629JpU32Obs {
        label: "411720.591848.lo",
        ea: 0x0059_1848,
        vals: [0xBBBB_BBBC; 7],
    },
    R629JpU32Obs {
        label: "411720.591848.hi",
        ea: 0x0059_184C,
        vals: [0x3FCB_BBBB; 7],
    },
    R629JpU32Obs {
        label: "411720.5ABC90[0]",
        ea: 0x005A_BC90,
        vals: [2; 7],
    },
    R629JpU32Obs {
        label: "411720.5ABC90[2]",
        ea: 0x005A_BCD0,
        vals: [5; 7],
    },
    R629JpU32Obs {
        label: "411720.5ABC90[4]",
        ea: 0x005A_BD10,
        vals: [1; 7],
    },
    R629JpU32Obs {
        label: "411720.5ABC90[11]",
        ea: 0x005A_BDF0,
        vals: [3; 7],
    },
];

pub const R629JP_U16_OBS: &[R629JpU16Obs] = &[
    R629JpU16Obs {
        label: "411720.5CCE62.0",
        ea: 0x005C_CE62,
        vals: [1, 0, 1, 0, 0, 0, 0],
    },
    R629JpU16Obs {
        label: "411720.5CCE62.1",
        ea: 0x005C_CE64,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R629JpU16Obs {
        label: "411720.5CCE62.2",
        ea: 0x005C_CE66,
        vals: [0, 1, 0, 0, 0, 0, 1],
    },
];

pub const R629JP_BYTES_OBS: &[R629JpBytesObs] = &[
    R629JpBytesObs {
        label: "4AEE90.tracks",
        ea: 0x0059_840D,
        bytes: b"tracks\0",
    },
    R629JpBytesObs {
        label: "4AEE90.rectrk",
        ea: 0x0059_8414,
        bytes: b"rectrk\0",
    },
    R629JpBytesObs {
        label: "4AEE90.aaa",
        ea: 0x0059_841B,
        bytes: b"(AAA)\0",
    },
    R629JpBytesObs {
        label: "475900.carp",
        ea: 0x0059_454B,
        bytes: b"carp.txt\0",
    },
    R629JpBytesObs {
        label: "475900.mode_rplus",
        ea: 0x0059_4554,
        bytes: b"r+b\0",
    },
    R629JpBytesObs {
        label: "475900.mode_rb",
        ea: 0x0059_4558,
        bytes: b"rb\0",
    },
    R629JpBytesObs {
        label: "451D70.fmt",
        ea: 0x0059_3523,
        bytes: b"%smam.dat\0",
    },
    R629JpBytesObs {
        label: "451D70.mode",
        ea: 0x0059_352D,
        bytes: b"rb\0",
    },
    R629JpBytesObs {
        label: "4B76A0.str",
        ea: 0x0059_89C0,
        bytes: b"\x00\x00\x00logo\x00\x00\x00\x00\x00\x00\x00\x00\x00\xe0?",
    },
];

// ---------------------------------------------------------------------------
// Const tables per target (immediates / dump values)
// ---------------------------------------------------------------------------

// sub_415E70
pub const R629JP_415E70_V12_0: u32 = 0x4F; // 79
pub const R629JP_415E70_V12_1: u32 = 0x4E; // 78
pub const R629JP_415E70_V12_RETRY: u32 = 0x58; // 88
pub const R629JP_415E70_ITEM_A: u32 = 0x86; // 134
pub const R629JP_415E70_ITEM_B: u32 = 0x88; // 136
pub const R629JP_415E70_MOD100: u32 = 0x64;
pub const R629JP_415E70_MID: u32 = 0x32;
pub const R629JP_415E70_LIMIT3: u32 = 14;
pub const R629JP_415E70_LIMIT2: u32 = 14;
pub const R629JP_415E70_BUTTON: u32 = 0x4B; // 75
pub const R629JP_415E70_FOLD_LO: i16 = 15;
pub const R629JP_415E70_FOLD_HI: i16 = 32;
pub const R629JP_415E70_FOLD_SUB: i16 = 16;
pub const R629JP_415E70_A1_REF: u32 = 0x29C; // *(a1+0x29c) -> +0x1e8
pub const R629JP_415E70_REF_FIELD: u32 = 0x1E8;

// sub_4AEE90
pub const R629JP_4AEE90_TRACKS: &[u8] = b"tracks\0"; // 0x59840D
pub const R629JP_4AEE90_RECTRK: &[u8] = b"rectrk\0"; // 0x598414
pub const R629JP_4AEE90_AAA: &[u8] = b"(AAA)\0"; // 0x59841B
pub const R629JP_4AEE90_AAA_EA: u32 = 0x0059_841B;
pub const R629JP_4AEE90_BASE_TRACK: u16 = 35; // 0x23
pub const R629JP_4AEE90_BASE_OTHER: u16 = 15; // 0x0F
pub const R629JP_4AEE90_W42_START: u16 = 40; // 0x28
pub const R629JP_4AEE90_AAA_ADD: u16 = 10;
pub const R629JP_4AEE90_ADD5: u16 = 5;
pub const R629JP_4AEE90_FLAG: u8 = 8;

// sub_475900
pub const R629JP_475900_CARP: &[u8] = b"carp.txt\0";
pub const R629JP_475900_MODE_RP: &[u8] = b"r+b\0";
pub const R629JP_475900_MODE_R: &[u8] = b"rb\0";
pub const R629JP_475900_CHUNK: usize = 0x200;
pub const R629JP_475900_OFF_DSTLEN: usize = 16;
pub const R629JP_475900_OFF_SRCLEN: usize = 20;
pub const R629JP_475900_BACKSLASH: u8 = 0x5C;

// sub_530B40
pub const R629JP_530B40_NIBBLE_MASK: u8 = 0x0F;
pub const R629JP_530B40_OUT_ONES: u16 = 0x0F;
pub const R629JP_530B40_TAG: u16 = 0x0FFF;

// sub_564705
pub const R629JP_564705_CHUNK128: usize = 128;
pub const R629JP_564705_ELEM: usize = 8;

// sub_451D70
pub const R629JP_451D70_FMT: &[u8] = b"%smam.dat\0";
pub const R629JP_451D70_MODE: &[u8] = b"rb\0";
pub const R629JP_451D70_TABLE: u32 = 0x0067_EAC0;
pub const R629JP_451D70_TABLE_BYTES: u32 = 0x84; // 132 = 3*11 dwords
pub const R629JP_451D70_COUNT: usize = 11;
pub const R629JP_451D70_STRIDE: u32 = 12;
pub const R629JP_451D70_READ: u32 = 4;
pub const R629JP_451D70_STRID_PASS_EAX: u32 = 9;

// sub_4B76A0
pub const R629JP_4B76A0_GATE: u32 = 0x160;
pub const R629JP_4B76A0_F89: u32 = 0x164;
pub const R629JP_4B76A0_F93: u32 = 0x174;
pub const R629JP_4B76A0_F95: u32 = 0x17C;
pub const R629JP_4B76A0_F96: u32 = 0x180;
pub const R629JP_4B76A0_F98: u32 = 0x188;
pub const R629JP_4B76A0_STR: u32 = 0x0059_89C0;
pub const R629JP_4B76A0_PLUS20: u32 = 0x20;
pub const R629JP_4B76A0_EBX: u32 = 0x10;

// sub_528090
pub const R629JP_528090_NODE0: u32 = 0x005B_F820;
pub const R629JP_528090_NODE1: u32 = 0x005B_F700;
pub const R629JP_528090_NODE2: u32 = 0x005B_F790;
pub const R629JP_528090_MOD: u32 = 48;
pub const R629JP_528090_LOW: u32 = 8;
pub const R629JP_528090_ANGLE_SCALE_BITS: u64 = 0x3F95_5555_5555_5555; // 1/48
pub const R629JP_528090_VEL_SCALE_BITS: u32 = 0x3F00_0000; // 0.5
pub const R629JP_528090_NEAR: f32 = 20.0;
pub const R629JP_528090_OUT_OFF: u32 = 0x40;

// sub_430130
pub const R629JP_430130_MODE: u32 = 0x007C_4BEC;
pub const R629JP_430130_ARG: u32 = 0x0042_F350;
pub const R629JP_430130_SLOTS: usize = 16;
pub const R629JP_430130_SLOT_STRIDE: u32 = 12;
pub const R629JP_430130_SLOT_A: u32 = 0x24; // 36
pub const R629JP_430130_SLOT_B: u32 = 0xE4; // 228

// sub_44DC60
pub const R629JP_44DC60_FLT_676110_BITS: u32 = 0x3E19_999A; // 0.15
pub const R629JP_44DC60_FLT_676108_BITS: u32 = 0x3F80_0000; // 1.0
pub const R629JP_44DC60_FLT_676114_BITS: u32 = 0xBB67_FF58; // -0.00354
pub const R629JP_44DC60_FLT_67610C_BITS: u32 = 0xBD23_D70A; // -0.04
pub const R629JP_44DC60_FLAG_1F8: u8 = 4;

// sub_511FA0
pub const R629JP_511FA0_STRIDE: u32 = 128;
pub const R629JP_511FA0_MAXPOS: u32 = 32;
pub const R629JP_511FA0_STATUS3: u32 = 3;
pub const R629JP_511FA0_PLANES: [u32; 4] = [0x0082_90CC, 0x0082_90EC, 0x0082_910C, 0x0082_912C];
pub const R629JP_511FA0_GATE_STRIDE: u32 = 36;
pub const R629JP_511FA0_OUT: u32 = 0x0081_A894;

// sub_411720
pub const R629JP_411720_FLT_591844_BITS: u32 = 0x4020_0000; // 2.5
pub const R629JP_411720_DBL_591848_BITS: u64 = 0x3FCB_BBBB_BBBB_BBBC; // 0.21666666666666667
pub const R629JP_411720_FLAG_1F8: u8 = 4;
pub const R629JP_411720_ADD15: i32 = 15;
pub const R629JP_411720_LIMIT13: i32 = 13;
pub const R629JP_411720_ACTORS: usize = 3;
pub const R629JP_411720_F2A4: u32 = 0x2A4;
pub const R629JP_411720_F98: u32 = 0x98;
pub const R629JP_411720_A1_TABLE: u32 = 0x218;

// ---------------------------------------------------------------------------
// Minimal executable models
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
pub struct R629Jp415In {
    pub probe1: bool,
    pub roll_501: u32,
    pub roll_item: u32,
    pub probe0: bool,
    pub raw_v11: i32,
    pub final_result: i32,
}

/// `sub_415E70`: menu/state flow. Calls that take no returned data are recorded as
/// static tokens so the branch order is checkable; `final_result` is the return of
/// the closing `413330(0,0,0,0)`.
pub fn r629jp_415e70_model(
    cce24: u32,
    ee74: u32,
    st: &R629Jp415In,
    v11_out: &mut i16,
    calls: &mut Vec<&'static str>,
) -> i32 {
    let v12 = match cce24 {
        0 => Some(R629JP_415E70_V12_0),
        1 => Some(R629JP_415E70_V12_1),
        _ => None,
    };
    let result = ee74.wrapping_add(3);
    if result >= R629JP_415E70_LIMIT3 {
        return result as i32;
    }
    calls.push(match v12 {
        Some(0x4F) => "413420(0x4F)",
        Some(0x4E) => "413420(0x4E)",
        _ => "413420(undef)",
    });
    if st.probe1 || st.roll_501 % R629JP_415E70_MOD100 > R629JP_415E70_MID {
        calls.push("413420(0x58)");
    } else if st.roll_item % R629JP_415E70_MOD100 <= R629JP_415E70_MID {
        calls.push("413A80(v5=0x86)");
    } else {
        calls.push("413A80(v5=0x88)");
    }
    let mut v11 = st.raw_v11 as i16;
    if v11 > R629JP_415E70_FOLD_LO && v11 < R629JP_415E70_FOLD_HI {
        v11 -= R629JP_415E70_FOLD_SUB;
    }
    *v11_out = v11;
    calls.push("41D060");
    calls.push("413F90(2,&v11,a2)");
    calls.push("413330(0,2,0,0)");
    if ee74.wrapping_add(2) >= R629JP_415E70_LIMIT2 || st.probe0 {
        calls.push("413DA0(0,1)");
    } else {
        calls.push("413EF0");
        calls.push("413550(0,0,0,75)");
        calls.push("413F90(0,&v11,0)");
    }
    calls.push("413330(0,0,0,0)");
    st.final_result
}

// --- sub_4AEE90 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct R629Jp4aeeState {
    pub word96: u16,
    pub byte11: u8,
    pub w12: u16,
    pub w14: u16,
    pub w122: u16,
    pub w42: u16,
    pub w44: u16,
    pub w40: u16,
    pub w38: u16,
}

/// `sub_4AEE90`: HUD layout for a list of track names; returns 0 either way.
/// `handle_of` is `sub_530080(word)` and `width_of` is `sub_49F240(handle, 0)`.
#[allow(clippy::too_many_arguments)]
pub fn r629jp_4aee90_model(
    ids: &[i32],
    tracks: bool,
    rectrk: bool,
    s: &mut R629Jp4aeeState,
    handle_of: &dyn Fn(i32) -> i32,
    width_of: &dyn Fn(i32) -> i32,
    fallback: &mut bool,
) -> i32 {
    let v9: u16 = if tracks || rectrk {
        R629JP_4AEE90_BASE_TRACK
    } else {
        R629JP_4AEE90_BASE_OTHER
    };
    if s.word96 != 0 && !ids.is_empty() {
        s.w42 = R629JP_4AEE90_W42_START;
        for &id in ids {
            if id == 0 {
                break;
            }
            let h = handle_of(id);
            let w = width_of(h) as i16;
            if w > s.w42 as i16 {
                s.w42 = w as u16;
            }
        }
        if s.byte11 & R629JP_4AEE90_FLAG != 0 {
            let aaa = width_of(R629JP_4AEE90_AAA_EA as i32) as u16;
            s.w42 = s.w42.wrapping_add(aaa.wrapping_add(R629JP_4AEE90_AAA_ADD));
        }
        s.w42 = s.w42.wrapping_add(v9).wrapping_add(R629JP_4AEE90_ADD5);
        s.w44 = (s.w122 << 4).wrapping_add(14);
        s.w40 = s.w12.wrapping_sub(s.w42);
        s.w38 = s.w14.wrapping_add(16);
    } else {
        *fallback = true;
    }
    0
}

// --- sub_475900 -----------------------------------------------------------

/// Path rewrite: replace the final component after the last `\` with `carp.txt`.
pub fn r629jp_475900_path(input: &str) -> Option<String> {
    let cut = input.rfind('\\')? + 1;
    let mut out = String::with_capacity(cut + 8);
    out.push_str(&input[..cut]);
    out.push_str("carp.txt");
    Some(out)
}

#[derive(Clone, Debug)]
pub struct R629Jp475Out {
    pub path: String,
    pub dst: Vec<u8>,
    pub dst_len: u32,
    pub src_len: u32,
    pub written_at_16: u32,
    pub written_at_20: u32,
}

/// `sub_475900`: measure dst/src lengths, copy src into dst in 512-byte chunks,
/// then patch the measured dst length at +0x10 and the src length at +0x14.
pub fn r629jp_475900_model(input: &str, src: &[u8], dst: &[u8]) -> Option<R629Jp475Out> {
    let path = r629jp_475900_path(input)?;
    let dst_len = dst.len() as u32;
    let src_len = src.len() as u32;
    let mut out = dst.to_vec();
    if out.len() < src.len() {
        out.resize(src.len(), 0);
    }
    out[..src.len()].copy_from_slice(src); // 512-byte fread/fwrite loop copies the whole src
    let (mut left, mut chunks) = (src.len(), 0usize);
    while left > 0 {
        let take = left.min(R629JP_475900_CHUNK);
        left -= take;
        chunks += 1;
        if take < R629JP_475900_CHUNK {
            break;
        }
    }
    let _ = chunks;
    if out.len() >= R629JP_475900_OFF_SRCLEN + 4 {
        out[R629JP_475900_OFF_DSTLEN..R629JP_475900_OFF_DSTLEN + 4]
            .copy_from_slice(&dst_len.to_le_bytes());
        out[R629JP_475900_OFF_SRCLEN..R629JP_475900_OFF_SRCLEN + 4]
            .copy_from_slice(&src_len.to_le_bytes());
    }
    Some(R629Jp475Out {
        path,
        dst: out,
        dst_len,
        src_len,
        written_at_16: dst_len,
        written_at_20: src_len,
    })
}

// --- sub_530B40 -----------------------------------------------------------

/// `sub_530B40`: byte nibbles -> 16-bit `(n<<12)|(n<<7)|(n<<1)`; returns (zero flag, a6).
pub fn r629jp_530b40_model(
    src: &[u8],
    a2: usize,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    out: &mut Vec<u16>,
) -> (u32, u32) {
    let row_bytes = (a4.wrapping_add(a4 & 1) / 2) as usize;
    let v17 = a3 as f32 / a6 as f32;
    let mut zero_flag = 0u32;
    for i in 0..a6 {
        let row = ((i as f64) * (v17 as f64)) as i32;
        for j in 0..a5 {
            let idx = row_bytes * (row as usize) + a2 + (j / 2) as usize;
            let b = src[idx];
            let n = if j & 1 != 0 {
                b & R629JP_530B40_NIBBLE_MASK
            } else {
                (b & 0xF0) >> 4
            };
            if n != 0 {
                let n = u16::from(n);
                out.push((n << 12) | (n << 7) | (n << 1));
            } else {
                zero_flag = 1;
                out.push(0);
            }
        }
    }
    (zero_flag, a6)
}

// --- sub_564705 -----------------------------------------------------------

/// x87 `fild qword` -> double -> `fistp qword` (round to nearest even via the
/// default FPU control word); Rust's i64 -> f64 -> i64 cast has the same rounding.
fn r629jp_564705_conv(b: &[u8]) -> [u8; 8] {
    let v = i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
    ((v as f64) as i64).to_le_bytes()
}

/// `sub_564705`: unaligned head (1/2/4), qword conversion chunks (128/32/8), byte tail.
/// Returns the advanced dst offset.
pub fn r629jp_564705_model(dst: &mut [u8], start: usize, src: &[u8]) -> usize {
    let (mut o, mut s, mut n) = (start, 0usize, src.len());
    if o & 7 != 0 {
        if o & 1 != 0 && n >= 1 {
            dst[o] = src[s];
            o += 1;
            s += 1;
            n -= 1;
        }
        if o & 2 != 0 && n >= 2 {
            dst[o..o + 2].copy_from_slice(&src[s..s + 2]);
            o += 2;
            s += 2;
            n -= 2;
        }
        if o & 4 != 0 && n >= 4 {
            dst[o..o + 4].copy_from_slice(&src[s..s + 4]);
            o += 4;
            s += 4;
            n -= 4;
        }
    }
    while n >= 128 {
        for k in 0..16 {
            let r = r629jp_564705_conv(&src[s + 8 * k..s + 8 * k + 8]);
            dst[o + 8 * k..o + 8 * k + 8].copy_from_slice(&r);
        }
        o += 128;
        s += 128;
        n -= 128;
    }
    while n >= 32 {
        for k in 0..4 {
            let r = r629jp_564705_conv(&src[s + 8 * k..s + 8 * k + 8]);
            dst[o + 8 * k..o + 8 * k + 8].copy_from_slice(&r);
        }
        o += 32;
        s += 32;
        n -= 32;
    }
    while n >= 8 {
        let r = r629jp_564705_conv(&src[s..s + 8]);
        dst[o..o + 8].copy_from_slice(&r);
        o += 8;
        s += 8;
        n -= 8;
    }
    if n != 0 {
        if n >= 4 {
            dst[o..o + 4].copy_from_slice(&src[s..s + 4]);
            o += 4;
            s += 4;
            n -= 4;
        }
        if n >= 2 {
            dst[o..o + 2].copy_from_slice(&src[s..s + 2]);
            o += 2;
            s += 2;
            n -= 2;
        }
        if n != 0 {
            dst[o] = src[s];
            o += 1;
        }
    }
    o
}

// --- sub_451D70 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct R629Jp451Tables {
    pub a: [i32; 11],
    pub b: [i32; 11],
    pub c: [i32; 11],
    pub reads: u32,
    pub closed: bool,
}

/// `sub_451D70`: three passes of 11 little-endian dwords from `mam.dat`.
/// `None` models the early `return 0` (without fclose) on any short read.
pub fn r629jp_451d70_parse(reads: &[Option<i32>]) -> Option<R629Jp451Tables> {
    let mut t = R629Jp451Tables::default();
    let mut k = 0usize;
    for pass in 0..3 {
        for i in 0..R629JP_451D70_COUNT {
            let v = (*reads.get(k)?)?;
            match pass {
                0 => t.a[i] = v,
                1 => t.b[i] = v,
                _ => t.c[i] = v,
            }
            k += 1;
            t.reads += 1;
        }
    }
    t.closed = true;
    Some(t)
}

// --- sub_4B76A0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct R629Jp4b76State {
    pub gate88: u32,
    pub f89: u32,
    pub f93: u32,
    pub f95: u32,
    pub f96: u32,
    pub f98: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct R629Jp4b76Out {
    pub alloc_ecx: u32,
    pub alloc_edx: u32,
    pub alloc_ebx: u32,
    pub called_554150: bool,
    pub attach_eax: u32,
    pub attach_edx: u32,
    pub attach_ebx: u32,
}

/// `sub_4B76A0`: big-endian colour/mode dwords at +0x174/+0x180/+0x17c, then
/// `545990(ecx=a2, eax=0x5989C0, edx=f96+0x20, ebx=0x10)` and `5542E0`.
pub fn r629jp_4b76a0_model(
    s: &mut R629Jp4b76State,
    a2: u32,
    open_ok: bool,
    ctor_ok: bool,
    out: &mut R629Jp4b76Out,
) -> bool {
    if s.gate88 == 0 {
        return false;
    }
    s.f93 = s.f93.swap_bytes();
    s.f96 = s.f96.swap_bytes();
    s.f95 = s.f95.swap_bytes();
    out.alloc_ecx = a2;
    out.alloc_edx = s.f96 + R629JP_4B76A0_PLUS20;
    out.alloc_ebx = R629JP_4B76A0_EBX;
    s.f98 = u32::from(open_ok);
    if s.f98 == 0 {
        return false;
    }
    out.called_554150 = true;
    out.attach_eax = 0;
    out.attach_edx = s.f98;
    out.attach_ebx = s.f96 + R629JP_4B76A0_PLUS20;
    s.f89 = u32::from(ctor_ok);
    s.f89 != 0
}

// --- sub_528090 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R629Jp528Call {
    pub node: u32,
    pub angle: f32,
    pub vel: [f32; 3],
    pub v7_extra: [f32; 3], // v7[3..6]: zero on the two setup calls
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R629Jp528Result {
    Rng(i32),
    Spawn(Option<i64>),
}

#[derive(Clone, Debug)]
pub struct R629Jp528Out {
    pub calls: Vec<R629Jp528Call>,
    pub called_527c90: bool,
    pub near_arg: f32,
    pub result: R629Jp528Result,
    pub zeroed_offset_40: bool,
}

/// `sub_528090`: two setup probes (0x5BF820, 0x5BF700), a rare 527C90 near effect
/// (853B5C % 48 < 8 and odd rand48), then the 0x5BF790 spawn with speed fields * 0.5.
pub fn r629jp_528090_model(
    fields: [f32; 3],
    args: [f32; 3],
    g853b5c: u32,
    rand_first: i32,
    rand_second: i32,
    spawn_ret: Option<i64>,
) -> R629Jp528Out {
    let mut calls = Vec::new();
    let zero = [0.0f32; 3];
    calls.push(R629Jp528Call {
        node: R629JP_528090_NODE0,
        angle: 1.0,
        vel: zero,
        v7_extra: zero,
    });
    calls.push(R629Jp528Call {
        node: R629JP_528090_NODE1,
        angle: 1.0,
        vel: zero,
        v7_extra: zero,
    });
    let m = g853b5c % R629JP_528090_MOD;
    let mut extra = zero;
    let mut called_527c90 = false;
    if m < R629JP_528090_LOW && rand_first & 1 != 0 {
        extra = args;
        called_527c90 = true;
    }
    let mut out = R629Jp528Out {
        calls,
        called_527c90,
        near_arg: R629JP_528090_NEAR,
        result: R629Jp528Result::Rng(rand_second),
        zeroed_offset_40: false,
    };
    if rand_second & 7 != 0 {
        let angle = (m as f64 * f64::from_bits(R629JP_528090_ANGLE_SCALE_BITS)) as f32;
        let scale = f32::from_bits(R629JP_528090_VEL_SCALE_BITS);
        let vel = [fields[0] * scale, fields[1] * scale, fields[2] * scale];
        out.calls.push(R629Jp528Call {
            node: R629JP_528090_NODE2,
            angle,
            vel,
            v7_extra: extra,
        });
        out.result = R629Jp528Result::Spawn(spawn_ret);
        out.zeroed_offset_40 = spawn_ret.is_some();
    }
    out
}

// --- sub_430130 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct R629Jp430Slot {
    pub a: i32,
    pub b: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct R629Jp430Out {
    pub calls_54b010: Vec<i32>,
    pub called_54b950: bool,
    pub arg_42f350: u32,
    pub calls_545b30: Vec<u32>,
    pub returned: u32,
    pub cleared: bool,
}

/// `sub_430130`: free 16 slot pairs (12-byte stride: +0x24 / +0xE4), optionally
/// `54B950(eax=0x42F350)`, then `545B30` on the three pointer tables and clear.
pub fn r629jp_430130_model(
    a1: u32,
    g7c4bec: u32,
    slots: &mut [R629Jp430Slot; R629JP_430130_SLOTS],
    present: bool,
    arr: [u32; 3],
) -> R629Jp430Out {
    let mut out = R629Jp430Out {
        returned: a1,
        ..Default::default()
    };
    if !present {
        return out;
    }
    for s in slots.iter_mut() {
        if s.a != -1 {
            out.calls_54b010.push(s.a);
            if s.b != -1 {
                out.calls_54b010.push(s.b);
            }
            s.a = -1;
            s.b = -1;
        }
    }
    if (g7c4bec != 1 && a1 == 0) || a1 == 1 {
        out.called_54b950 = true;
        out.arg_42f350 = R629JP_430130_ARG;
    }
    out.calls_545b30 = arr.to_vec();
    out.cleared = true;
    out
}

// --- sub_44DC60 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct R629Jp44State {
    pub flag_1a6: u8,
    pub dword_1ac: u32,
    pub v14: [f32; 3],
    pub vb0: [f32; 3],
    pub v58: [f32; 3],
    /// 3x3 matrix at +0x34 (rows: +0x34, +0x40, +0x4c).
    pub m: [[f32; 3]; 3],
    pub v430: [f32; 3],
    pub v428: [f32; 3],
    pub out440: [f32; 3],
    pub flags_1f8: u8,
}

pub fn r629jp_44dc60_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `sub_44DC60`: project +0x58 onto the 3 rows of M, scale x by 676110 and z by
/// 676108, apply the flag-4 offsets, then `546FE0` (in-place 3x3 transpose) and
/// write the dot of out440 with each transposed row back to +0x58..+0x60.
pub fn r629jp_44dc60_model(s: &mut R629Jp44State) -> bool {
    if s.flag_1a6 == 0 || (s.dword_1ac & 0x7FFF_FFFF) != 0 {
        return false;
    }
    if r629jp_44dc60_dot(s.v14, s.vb0) <= 0.0 {
        return false;
    }
    let old = s.v58;
    let c15 = f32::from_bits(R629JP_44DC60_FLT_676110_BITS);
    let c108 = f32::from_bits(R629JP_44DC60_FLT_676108_BITS);
    let c114 = f32::from_bits(R629JP_44DC60_FLT_676114_BITS);
    let c10c = f32::from_bits(R629JP_44DC60_FLT_67610C_BITS);
    s.out440[0] = r629jp_44dc60_dot(old, s.m[0]) * c15;
    s.out440[1] = r629jp_44dc60_dot(old, s.m[1]);
    s.out440[2] = r629jp_44dc60_dot(old, s.m[2]) * c108;
    if s.flags_1f8 & R629JP_44DC60_FLAG_1F8 != 0 {
        s.out440[0] += s.v430[0] * c114;
        s.out440[2] -= s.v428[2] * c10c;
    }
    let mut t = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            t[i][j] = s.m[j][i];
        }
    }
    let o = s.out440;
    s.v58 = [
        r629jp_44dc60_dot(o, t[0]),
        r629jp_44dc60_dot(o, t[1]),
        r629jp_44dc60_dot(o, t[2]),
    ];
    true
}

// --- sub_511FA0 -----------------------------------------------------------

#[derive(Clone, Debug)]
pub struct R629Jp511State {
    pub pos: [u32; 3],
    pub idx: u32,
    pub fill_ok: bool,
    pub status: u32,
    pub planes: [[[u8; 128]; 3]; 4],
    pub out: [u8; 4],
    pub g7c4bec: u32,
    pub g7c4d24: u32,
    pub gate: [u32; 3],
    pub gate0: u32,
    pub g853b58: u32,
    pub calls: Vec<u32>,
    pub refills: u32,
}

impl Default for R629Jp511State {
    fn default() -> Self {
        Self {
            pos: [0; 3],
            idx: 0,
            fill_ok: false,
            status: 0,
            planes: [[[0u8; 128]; 3]; 4],
            out: [0; 4],
            g7c4bec: 0,
            g7c4d24: 0,
            gate: [0; 3],
            gate0: 0,
            g853b58: 0,
            calls: Vec::new(),
            refills: 0,
        }
    }
}

/// `sub_511FA0`: 4 planes x 3 slots x 128 bytes; on pos==0 refill plane0 from
/// `512BC0` when `byte_82AE98[829078] != 0` else status=3; emit 4 bytes, advance
/// the 32-entry ring, then optional 511790 callback according to 7C4BEC/7C4D24.
pub fn r629jp_511fa0_model(s: &mut R629Jp511State, a1: usize, fill: &[u8; 128]) -> u32 {
    if s.pos[a1] == 0 {
        if s.fill_ok {
            s.planes[0][a1] = *fill;
            s.refills += 1;
        } else {
            s.status = R629JP_511FA0_STATUS3;
        }
    }
    let p = s.pos[a1] as usize;
    for (k, byte) in s.out.iter_mut().enumerate() {
        *byte = s.planes[k][a1][p];
    }
    let v1 = s.g7c4bec;
    s.pos[a1] += 1;
    let toggled = (v1 < 2 || s.g7c4d24 != a1 as u32) && v1 != 0;
    if toggled {
        if v1 == 1 && s.gate[a1] != 0 && s.g853b58 != 0 {
            s.calls.push(a1 as u32);
        }
    } else if s.gate0 != 0 && s.g853b58 != 0 {
        s.calls.push(0);
    }
    if s.pos[a1] == R629JP_511FA0_MAXPOS {
        s.pos[a1] = 0;
    }
    a1 as u32
}

// --- sub_411720 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
pub struct R629Jp411Actor {
    pub v6: u32,
    pub word: u16,
    pub v20: i32,  // dword_5CCE50[i] (negated to v7 inside)
    pub f98: f32,  // float[v6+0x98]
    pub flags: u8, // byte[v6+0x1f8]
}

#[derive(Clone, Copy, Debug, Default)]
pub struct R629Jp411State {
    pub a1: i32,
    pub idx: u32,    // dword[*(a1+0x218)+0x6c]
    pub a1_2a4: i32, // dword[a1+0x2a4]
    pub a1_98: f32,  // float[a1+0x98]
    pub g661a64: i32,
    pub g7c4d10: u32,
    pub actors: [R629Jp411Actor; R629JP_411720_ACTORS],
    pub g5ccf10: [i32; R629JP_411720_ACTORS],
}

/// `sub_411720`: actor tick. `table(idx)` is `dword[5ABC90 + 32*idx]`,
/// `da90(a1, g661a64)` is `41DA90`, `dd20(a1)` is `41DD20`.
pub fn r629jp_411720_model(
    s: &mut R629Jp411State,
    table: &dyn Fn(u32) -> i32,
    da90: &dyn Fn(i32, i32) -> i32,
    dd20: &dyn Fn(i32) -> i32,
) -> i32 {
    let ecx = s.g661a64;
    let r0 = da90(s.a1, ecx);
    if r0 != 0 {
        return r0;
    }
    if table(s.idx) <= 2 {
        return 32 * s.idx as i32;
    }
    let r1 = dd20(s.a1);
    if r1 != 0 {
        return r1;
    }
    let mut result = 0i32;
    for i in 0..R629JP_411720_ACTORS {
        let a = s.actors[i];
        let flag4 = a.flags & R629JP_411720_FLAG_1F8 != 0;
        if a.v6 != 0 && a.word != 0 && (s.g7c4d10 != 2 || flag4) {
            if (s.g7c4d10 == 1 && !flag4) || s.g7c4d10 == 0 {
                let half = ecx >> 1;
                if half > s.a1_2a4 {
                    return half;
                }
            }
            let v7 = a.v20.wrapping_neg();
            if v7 < R629JP_411720_LIMIT13 {
                let sum = a.f98 + s.a1_98 + f32::from_bits(R629JP_411720_FLT_591844_BITS);
                let prod = (sum as f64) * f64::from_bits(R629JP_411720_DBL_591848_BITS);
                let v4 = prod as i32; // 546C28 -> truncate toward zero
                if v7 > v4 {
                    s.g5ccf10[i] += R629JP_411720_ADD15;
                }
            }
        }
        result = i as i32;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R629JP_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u32 obs {}", label))
            .vals
    }

    fn obs16(label: &str) -> [u16; 7] {
        R629JP_U16_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u16 obs {}", label))
            .vals
    }

    fn obsb(label: &str) -> &'static [u8] {
        R629JP_BYTES_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing bytes obs {}", label))
            .bytes
    }

    #[test]
    fn r629jp_code_pins_total() {
        assert_eq!(R629JP_FUNCS.len(), 12);
        assert_eq!(R629JP_DUMPS.len(), 7);
        let mut total = 0u32;
        for f in R629JP_FUNCS.iter() {
            assert!((353..=362).contains(&f.size), "{} size {}", f.name, f.size);
            assert!(f.test.starts_with("r629jp_"));
            assert_eq!(f.sha256.len(), 64);
            assert!(f
                .sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
            assert!(f.ea >= 0x0040_0000);
            total += u32::from(f.size);
        }
        assert_eq!(total, R629JP_TOTAL_BYTES);
        assert_eq!(R629JP_TOTAL_BYTES, 4277);
        let names: Vec<&str> = R629JP_FUNCS.iter().map(|f| f.name).collect();
        assert_eq!(
            names,
            vec![
                "sub_415E70",
                "sub_4AEE90",
                "sub_475900",
                "sub_530B40",
                "sub_564705",
                "sub_451D70",
                "sub_4B76A0",
                "sub_528090",
                "sub_430130",
                "sub_44DC60",
                "sub_511FA0",
                "sub_411720"
            ]
        );
    }

    #[test]
    fn r629jp_415e70_menu_flow() {
        assert_eq!(obs("415E70.5CCE24"), [0; 7]);
        assert_eq!(obs("415E70.87EE74"), [0; 7]);
        assert_eq!(
            (
                R629JP_415E70_V12_0,
                R629JP_415E70_V12_1,
                R629JP_415E70_V12_RETRY
            ),
            (79, 78, 88)
        );
        let base = R629Jp415In {
            probe1: false,
            roll_501: 51,
            roll_item: 0,
            probe0: false,
            raw_v11: 20,
            final_result: -7,
        };
        let mut calls = Vec::new();
        let mut v11 = 0i16;
        assert_eq!(r629jp_415e70_model(0, 0, &base, &mut v11, &mut calls), -7);
        assert_eq!(v11, 4); // 20 - 16
        assert_eq!(
            calls,
            vec![
                "413420(0x4F)",
                "413420(0x58)",
                "41D060",
                "413F90(2,&v11,a2)",
                "413330(0,2,0,0)",
                "413EF0",
                "413550(0,0,0,75)",
                "413F90(0,&v11,0)",
                "413330(0,0,0,0)",
            ]
        );
        // cce24==1 selects 0x4E; any other value leaves v12 undefined in the original.
        let mut calls = Vec::new();
        r629jp_415e70_model(1, 0, &base, &mut v11, &mut calls);
        assert_eq!(calls[0], "413420(0x4E)");
        let mut calls = Vec::new();
        r629jp_415e70_model(2, 0, &base, &mut v11, &mut calls);
        assert_eq!(calls[0], "413420(undef)");
        // rand%100 <= 50 takes the menu-item path: 0x86 for <=50, 0x88 for >50.
        let mut calls = Vec::new();
        r629jp_415e70_model(
            0,
            0,
            &R629Jp415In {
                roll_501: 50,
                roll_item: 50,
                ..base
            },
            &mut v11,
            &mut calls,
        );
        assert_eq!(calls[1], "413A80(v5=0x86)");
        let mut calls = Vec::new();
        r629jp_415e70_model(
            0,
            0,
            &R629Jp415In {
                roll_501: 50,
                roll_item: 51,
                ..base
            },
            &mut v11,
            &mut calls,
        );
        assert_eq!(calls[1], "413A80(v5=0x88)");
        // probe1 true forces 413420(0x58), ignoring both rand rolls.
        let mut calls = Vec::new();
        r629jp_415e70_model(
            0,
            0,
            &R629Jp415In {
                probe1: true,
                roll_501: 0,
                roll_item: 0,
                ..base
            },
            &mut v11,
            &mut calls,
        );
        assert_eq!(calls[1], "413420(0x58)");
        // the first gate ee74+3<14 leaves ee74<=10, so ee74+2>=14 is unreachable;
        // only probe0 selects 413DA0(0,1) here.
        let mut calls = Vec::new();
        assert_eq!(
            r629jp_415e70_model(
                0,
                0,
                &R629Jp415In {
                    probe0: true,
                    ..base
                },
                &mut v11,
                &mut calls
            ),
            -7
        );
        assert!(calls.contains(&"413DA0(0,1)"));
        assert!(!calls.contains(&"413EF0"));
        for (ee74, want) in [(10u32, 0), (11, 14), (20, 23)] {
            let mut c = Vec::new();
            let r = r629jp_415e70_model(0, ee74, &base, &mut v11, &mut c);
            if ee74 >= 11 {
                assert_eq!(r, want as i32);
                assert!(c.is_empty());
            } else {
                assert!(!c.is_empty());
            }
        }
        // v11 fold: only 16..=31 subtract 16.
        for (raw, want) in [(0, 0), (15, 15), (16, 0), (31, 15), (32, 32), (-3, -3)] {
            let mut c = Vec::new();
            let st = R629Jp415In {
                raw_v11: raw,
                ..base
            };
            r629jp_415e70_model(0, 0, &st, &mut v11, &mut c);
            assert_eq!(v11, want, "raw {}", raw);
        }
    }

    #[test]
    fn r629jp_4aee90_layout() {
        assert_eq!(obsb("4AEE90.tracks"), b"tracks\0");
        assert_eq!(obsb("4AEE90.rectrk"), b"rectrk\0");
        assert_eq!(obsb("4AEE90.aaa"), b"(AAA)\0");
        let aaa_ptr = R629JP_4AEE90_AAA_EA as i32;
        let handle = |id: i32| id * 10;
        let width = |h: i32| if h == aaa_ptr { 20 } else { h - 20 };
        let mk = || R629Jp4aeeState {
            word96: 1,
            byte11: 0,
            w12: 300,
            w14: 20,
            w122: 3,
            ..Default::default()
        };
        let mut fb = false;
        let mut s = mk();
        assert_eq!(
            r629jp_4aee90_model(&[5, 7], true, false, &mut s, &handle, &width, &mut fb),
            0
        );
        assert!(!fb);
        assert_eq!(s.w42, 50 + 35 + 5); // max(40, widths 30,50) + 35 + 5
        assert_eq!(s.w44, 16 * 3 + 14);
        assert_eq!(s.w40, 300 - 90);
        assert_eq!(s.w38, 36);
        // rectrk uses the same 35 base; others use 15.
        let mut s = mk();
        r629jp_4aee90_model(&[5], false, true, &mut s, &handle, &width, &mut fb);
        assert_eq!(s.w42, 40 + 35 + 5);
        let mut s = mk();
        r629jp_4aee90_model(&[5], false, false, &mut s, &handle, &width, &mut fb);
        assert_eq!(s.w42, 40 + 15 + 5);
        // byte11 & 8 adds width("(AAA)")+10 = 30.
        let mut s = mk();
        s.byte11 = 8;
        r629jp_4aee90_model(&[5, 7], true, false, &mut s, &handle, &width, &mut fb);
        assert_eq!(s.w42, 50 + 30 + 35 + 5);
        assert_eq!(s.w40, 300 - 120);
        // signed 16-bit comparison: a width that wraps negative does not replace w42.
        let huge = |h: i32| if h == aaa_ptr { 20 } else { h + 40000 };
        let mut s = mk();
        r629jp_4aee90_model(&[5], true, false, &mut s, &handle, &huge, &mut fb);
        assert_eq!(s.w42, 40 + 35 + 5);
        // gates: word96==0 or empty list -> 4AD630 fallback, struct untouched.
        let mut s = mk();
        s.word96 = 0;
        let before = s;
        let mut fb = false;
        r629jp_4aee90_model(&[5], true, false, &mut s, &handle, &width, &mut fb);
        assert!(fb);
        assert_eq!(s, before);
        let mut s = mk();
        let mut fb = false;
        r629jp_4aee90_model(&[], true, false, &mut s, &handle, &width, &mut fb);
        assert!(fb);
        // a zero terminator stops the scan.
        let mut s = mk();
        let mut fb = false;
        r629jp_4aee90_model(&[7, 0, 5], true, false, &mut s, &handle, &width, &mut fb);
        assert_eq!(s.w42, 50 + 35 + 5);
        assert!(!fb);
    }

    #[test]
    fn r629jp_475900_carp_copy() {
        assert_eq!(obsb("475900.carp"), b"carp.txt\0");
        assert_eq!(obsb("475900.mode_rplus"), b"r+b\0");
        assert_eq!(obsb("475900.mode_rb"), b"rb\0");
        assert_eq!(R629JP_475900_BACKSLASH, 0x5C);
        assert_eq!(
            r629jp_475900_path("DATA\\CARS\\CAR1.TXT").as_deref(),
            Some("DATA\\CARS\\carp.txt")
        );
        assert_eq!(
            r629jp_475900_path("C:\\A\\B.TXT").as_deref(),
            Some("C:\\A\\carp.txt")
        );
        assert_eq!(r629jp_475900_path("CAR1.TXT"), None);
        let src: Vec<u8> = (0..1000u32).map(|i| (i * 7 + 3) as u8).collect();
        let dst = vec![0xAAu8; 1200];
        let o = r629jp_475900_model("DATA\\CARS\\CAR1.TXT", &src, &dst).unwrap();
        assert_eq!(o.path, "DATA\\CARS\\carp.txt");
        assert_eq!((o.dst_len, o.src_len), (1200, 1000));
        assert_eq!(&o.dst[..16], &src[..16]);
        assert_eq!(&o.dst[24..1000], &src[24..1000]); // 16..24 was patched
        assert!(o.dst[1000..].iter().all(|&b| b == 0xAA));
        assert_eq!(&o.dst[16..20], &1200u32.to_le_bytes());
        assert_eq!(&o.dst[20..24], &1000u32.to_le_bytes());
        assert_eq!((o.written_at_16, o.written_at_20), (1200, 1000));
        // src length 1024 is an exact 2x512 chunk; the loop still copies all of it.
        let src = vec![7u8; 1024];
        let dst = vec![1u8; 1536];
        let o = r629jp_475900_model("X\\Y.PCK", &src, &dst).unwrap();
        assert_eq!(&o.dst[..16], &src[..16]);
        assert_eq!(&o.dst[24..1024], &src[24..1024]);
        assert!(o.dst[1024..].iter().all(|&b| b == 1));
        assert_eq!(&o.dst[16..20], &1536u32.to_le_bytes());
        assert_eq!(&o.dst[20..24], &1024u32.to_le_bytes());
        // the two patched dwords swap with the measured lengths.
        let src = vec![0u8; 100];
        let dst = vec![0xEEu8; 300];
        let o = r629jp_475900_model("A\\B", &src, &dst).unwrap();
        assert_eq!(&o.dst[16..20], &300u32.to_le_bytes());
        assert_eq!(&o.dst[20..24], &100u32.to_le_bytes());
    }

    #[test]
    fn r629jp_530b40_nibble_expand() {
        assert_eq!(R629JP_530B40_NIBBLE_MASK, 0x0F);
        let src: Vec<u8> = vec![
            0x12, 0x34, 0x56, 0x78, 0, 0, 0, 0, 0x00, 0x0F, 0x10, 0x01, 0, 0, 0, 0, 0x20, 0x02,
            0x30, 0x03, 0, 0, 0, 0, 0xFF, 0xF0, 0x0F, 0x00,
        ];
        let mut out = Vec::new();
        let (flag, ret) = r629jp_530b40_model(&src, 0, 8, 8, 8, 4, &mut out);
        assert_eq!(ret, 4);
        assert_eq!(flag, 1);
        assert_eq!(out.len(), 32);
        assert_eq!(
            out,
            vec![
                0x1082, 0x2104, 0x3186, 0x4208, 0x528A, 0x630C, 0x738E, 0x8410, // row 0
                0, 0, 0, 0xF79E, 0x1082, 0, 0, 0x1082, // row 2 (bytes 8..12)
                0x2104, 0, 0, 0x2104, 0x3186, 0, 0, 0x3186, // row 4 (bytes 16..20)
                0xF79E, 0xF79E, 0xF79E, 0, 0, 0xF79E, 0, 0, // row 6 (bytes 24..28)
            ]
        );
        // a2 shifts the byte base by 2 -> identical output.
        let mut src2 = vec![0x77u8, 0x77];
        src2.extend_from_slice(&src);
        let mut out2 = Vec::new();
        let (flag2, _) = r629jp_530b40_model(&src2, 2, 8, 8, 8, 4, &mut out2);
        assert_eq!(flag2, flag);
        assert_eq!(out2, out);
        // odd a4=5 -> row_bytes=3; a3=6,a6=4 -> trunc(i*1.5) = 0,1,3,4.
        let odd: Vec<u8> = vec![
            0xAB, 0xCD, 0, 0xEF, 0x01, 0, 0, 0, 0, 0x23, 0x45, 0, 0x67, 0x89,
        ];
        let mut out = Vec::new();
        let (flag, ret) = r629jp_530b40_model(&odd, 0, 6, 5, 4, 4, &mut out);
        assert_eq!(ret, 4);
        assert_eq!(flag, 1); // 0x01 in row 1 has a zero high nibble
        assert_eq!(
            out,
            vec![
                0xA514, 0xB596, 0xC618, 0xD69A, //
                0xE71C, 0xF79E, 0, 0x1082, //
                0x2104, 0x3186, 0x4208, 0x528A, //
                0x630C, 0x738E, 0x8410, 0x9492,
            ]
        );
        // a6=0: no rows, returns a6=0 and the flag stays 0.
        let mut out = Vec::new();
        assert_eq!(r629jp_530b40_model(&src, 0, 8, 8, 8, 0, &mut out), (0, 0));
        assert!(out.is_empty());
        // every nibble value 1..=15 maps through the same shift/or formula.
        for n in 1u8..=15 {
            let one = [n << 4];
            let mut o = Vec::new();
            let (f, _) = r629jp_530b40_model(&one, 0, 1, 1, 1, 1, &mut o);
            assert_eq!(
                o,
                vec![(u16::from(n) << 12) | (u16::from(n) << 7) | (u16::from(n) << 1)]
            );
            assert_eq!(f, 0);
        }
    }

    fn r629jp_564705_ref(start: usize, src: &[u8]) -> Vec<u8> {
        let n = src.len();
        let mut h = 0usize;
        let mut o = start;
        if o & 7 != 0 {
            if o & 1 != 0 && n - h >= 1 {
                h += 1;
                o += 1;
            }
            if o & 2 != 0 && n - h >= 2 {
                h += 2;
                o += 2;
            }
            if o & 4 != 0 && n - h >= 4 {
                h += 4;
                o += 4;
            }
        }
        let mut out = vec![0xEEu8; start + n];
        out[start..start + h].copy_from_slice(&src[..h]);
        let mut s = h;
        while n - s >= 8 {
            let v = i64::from_le_bytes(src[s..s + 8].try_into().unwrap());
            let r = (v as f64) as i64;
            out[start + s..start + s + 8].copy_from_slice(&r.to_le_bytes());
            s += 8;
        }
        out[start + s..start + n].copy_from_slice(&src[s..n]);
        out
    }

    #[test]
    fn r629jp_564705_fast_copy() {
        let sizes: &[usize] = &[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 15, 16, 24, 31, 32, 33, 63, 64, 127, 128, 129, 160, 255,
            300,
        ];
        for start in 0..8usize {
            for &n in sizes {
                let src: Vec<u8> = (0..n).map(|i| ((i * 73 + 11) & 0xFF) as u8).collect();
                let mut dst = vec![0xEEu8; start + n];
                let end = r629jp_564705_model(&mut dst, start, &src);
                assert_eq!(end, start + n, "start={} n={}", start, n);
                assert_eq!(
                    dst,
                    r629jp_564705_ref(start, &src),
                    "start={} n={}",
                    start,
                    n
                );
            }
        }
        // the qword body is not a plain byte copy: i64 -> f64 loses the low bit
        // above 2^53 (round to nearest even): 2^53+1 -> 2^53, 2^53+3 -> 2^53+4.
        let mut src = vec![0u8; 16];
        src[..8].copy_from_slice(&0x0020_0000_0000_0001i64.to_le_bytes());
        src[8..].copy_from_slice(&0x0020_0000_0000_0003i64.to_le_bytes());
        let mut dst = vec![0u8; 16];
        r629jp_564705_model(&mut dst, 0, &src);
        assert_eq!(
            i64::from_le_bytes(dst[..8].try_into().unwrap()),
            0x0020_0000_0000_0000
        );
        assert_eq!(
            i64::from_le_bytes(dst[8..].try_into().unwrap()),
            0x0020_0000_0000_0004
        );
        // under 2^53 the conversion is exact.
        let exact: i64 = 1_234_567_890_123;
        let src = exact.to_le_bytes().to_vec();
        let mut dst = vec![0u8; 8];
        r629jp_564705_model(&mut dst, 0, &src);
        assert_eq!(i64::from_le_bytes(dst.try_into().unwrap()), exact);
        // start=1 -> head copies 1+2+4=7 literal bytes; qwords begin at src[7].
        let mut src = vec![0u8; 16];
        for (i, b) in src.iter_mut().take(7).enumerate() {
            *b = 0x10 + i as u8;
        }
        src[7..15].copy_from_slice(&0x0020_0000_0000_0001i64.to_le_bytes());
        let mut dst = vec![0u8; 17];
        let end = r629jp_564705_model(&mut dst, 1, &src);
        assert_eq!(end, 17);
        assert_eq!(&dst[1..8], &src[..7]);
        assert_eq!(
            i64::from_le_bytes(dst[8..16].try_into().unwrap()),
            0x0020_0000_0000_0000
        );
    }

    #[test]
    fn r629jp_451d70_mam_table() {
        assert_eq!(obsb("451D70.fmt"), b"%smam.dat\0");
        assert_eq!(obsb("451D70.mode"), b"rb\0");
        assert_eq!(obs("451D70.67EAC0"), [1; 7]);
        assert_eq!(obs("451D70.67EAC4"), [26; 7]);
        assert_eq!(obs("451D70.67EAC8"), [99; 7]);
        assert_eq!(R629JP_451D70_TABLE, 0x67EAC0);
        assert_eq!(R629JP_451D70_TABLE_BYTES, 132);
        assert_eq!(R629JP_451D70_STRIDE * 11, R629JP_451D70_TABLE_BYTES);
        // three passes of 11 dwords: a first, then b, then c.
        let mut reads = Vec::new();
        reads.extend(std::iter::repeat(Some(1i32)).take(11));
        reads.extend(std::iter::repeat(Some(26)).take(11));
        reads.extend(std::iter::repeat(Some(99)).take(11));
        let t = r629jp_451d70_parse(&reads).unwrap();
        assert_eq!(t.a, [1; 11]);
        assert_eq!(t.b, [26; 11]);
        assert_eq!(t.c, [99; 11]);
        assert_eq!(t.reads, 33);
        assert!(t.closed);
        // loaded memory is the interleaved 3x11 table at 67EAC0: 1,26,99 repeated.
        let mut mem = [0i32; 33];
        for i in 0..11 {
            mem[3 * i] = t.a[i];
            mem[3 * i + 1] = t.b[i];
            mem[3 * i + 2] = t.c[i];
        }
        for c in mem.chunks(3) {
            assert_eq!(c, &[1, 26, 99][..]);
        }
        // any short read returns 0 (None) and never reaches fclose.
        for k in 0..33 {
            let mut r = reads.clone();
            r[k] = None;
            assert!(r629jp_451d70_parse(&r).is_none(), "k={}", k);
        }
        assert!(r629jp_451d70_parse(&reads[..32]).is_none());
        assert_eq!(R629JP_451D70_STRID_PASS_EAX, 9);
        assert_eq!(R629JP_451D70_READ, 4);
    }

    #[test]
    fn r629jp_4b76a0_bswap_decode() {
        assert_eq!(
            obsb("4B76A0.str"),
            b"\x00\x00\x00logo\x00\x00\x00\x00\x00\x00\x00\x00\x00\xe0?"
        );
        // gate dword[a1+0x160] == 0: false, nothing changed.
        let mut s = R629Jp4b76State::default();
        let mut o = R629Jp4b76Out::default();
        assert!(!r629jp_4b76a0_model(&mut s, 7, true, true, &mut o));
        assert_eq!(s, R629Jp4b76State::default());
        assert_eq!(o, R629Jp4b76Out::default());
        let mk = || R629Jp4b76State {
            gate88: 1,
            f93: 0x0102_0304,
            f95: 0x1122_3344,
            f96: 0x0100_0002,
            ..Default::default()
        };
        let mut s = mk();
        let mut o = R629Jp4b76Out::default();
        assert!(r629jp_4b76a0_model(&mut s, 0xA2, true, true, &mut o));
        assert_eq!(
            (s.f93, s.f96, s.f95),
            (0x0403_0201, 0x0200_0001, 0x4433_2211)
        );
        assert_eq!(s.f98, 1);
        assert_eq!(s.f89, 1);
        assert_eq!(o.alloc_ecx, 0xA2);
        assert_eq!(o.alloc_edx, 0x0200_0001 + 0x20);
        assert_eq!(o.alloc_ebx, 0x10);
        assert!(o.called_554150);
        assert_eq!(o.attach_eax, 0);
        assert_eq!(o.attach_edx, 1);
        assert_eq!(o.attach_ebx, 0x0200_0001 + 0x20);
        // allocator returns null -> false, 554150/5542E0 not called.
        let mut s = mk();
        let mut o = R629Jp4b76Out::default();
        assert!(!r629jp_4b76a0_model(&mut s, 1, false, true, &mut o));
        assert_eq!((s.f98, s.f89), (0, 0));
        assert!(!o.called_554150);
        assert_eq!(o.attach_edx, 0);
        // constructor returns null -> 554150 already called, return false.
        let mut s = mk();
        let mut o = R629Jp4b76Out::default();
        assert!(!r629jp_4b76a0_model(&mut s, 1, true, false, &mut o));
        assert_eq!(s.f98, 1);
        assert_eq!(s.f89, 0);
        assert!(o.called_554150);
        assert_eq!(0x1122_3344u32.swap_bytes(), 0x4433_2211);
        assert_eq!(0x0102_0304u32.swap_bytes(), 0x0403_0201);
    }

    #[test]
    fn r629jp_528090_effect_spawn() {
        assert_eq!(obs("528090.853B5C"), [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(obs("528090.59EF6D"), [0x3F00_0000; 7]);
        assert_eq!(obs("528090.5BF820"), [9; 7]);
        assert_eq!(obs("528090.5BF700"), [7; 7]);
        assert_eq!(obs("528090.5BF790"), [8; 7]);
        let lo = u64::from(obs("528090.59EF65.lo")[0]);
        let hi = u64::from(obs("528090.59EF65.hi")[0]);
        let one48 = f64::from_bits((hi << 32) | lo);
        assert_eq!(one48, 1.0f64 / 48.0);
        assert_eq!(f32::from_bits(R629JP_528090_VEL_SCALE_BITS), 0.5);
        let mods: Vec<u32> = obs("528090.853B5C").iter().map(|&g| g % 48).collect();
        assert_eq!(mods, vec![31, 34, 36, 45, 2, 0, 38]);
        // pairfinal mod 31: no near effect even if the first rand is odd.
        let o = r629jp_528090_model([2.0, 4.0, 6.0], [7.0, 8.0, 9.0], 559, 1, 7, Some(0x1234));
        assert_eq!(o.calls.len(), 3);
        assert_eq!(o.calls[0].node, R629JP_528090_NODE0);
        assert_eq!(o.calls[1].node, R629JP_528090_NODE1);
        assert_eq!(o.calls[2].node, R629JP_528090_NODE2);
        assert_eq!(o.calls[0].angle, 1.0);
        assert_eq!(o.calls[0].vel, [0.0; 3]);
        assert_eq!(o.calls[0].v7_extra, [0.0; 3]);
        assert!(!o.called_527c90);
        assert_eq!(o.calls[2].vel, [1.0, 2.0, 3.0]);
        assert_eq!(o.calls[2].v7_extra, [0.0; 3]);
        assert_eq!(o.calls[2].angle, (31.0f64 * one48) as f32);
        assert_eq!(o.result, R629Jp528Result::Spawn(Some(0x1234)));
        assert!(o.zeroed_offset_40);
        // inputlive2: 674 % 48 = 2 < 8 and rand_first odd -> 527C90(..., 20.0).
        let o = r629jp_528090_model([2.0, 4.0, 6.0], [7.0, 8.0, 9.0], 674, 1, 7, Some(5));
        assert!(o.called_527c90);
        assert_eq!(o.near_arg, 20.0);
        assert_eq!(o.calls[2].v7_extra, [7.0, 8.0, 9.0]);
        assert_eq!(o.calls[2].angle, (2.0f64 * one48) as f32);
        // even first rand -> no 527C90.
        let o = r629jp_528090_model([0.0; 3], [0.0; 3], 674, 0, 7, None);
        assert!(!o.called_527c90);
        assert_eq!(o.calls.len(), 3);
        // second rand & 7 == 0 -> return the raw rng value as the pointer, no spawn.
        let o = r629jp_528090_model([2.0, 4.0, 6.0], [7.0, 8.0, 9.0], 559, 1, 8, Some(9));
        assert_eq!(o.result, R629Jp528Result::Rng(8));
        assert_eq!(o.calls.len(), 2);
        assert!(!o.zeroed_offset_40);
        // spawn returning null -> null result and no write at +0x40.
        let o = r629jp_528090_model([1.0, 1.0, 1.0], [0.0; 3], 466, 0, 7, None);
        assert_eq!(o.result, R629Jp528Result::Spawn(None));
        assert!(!o.zeroed_offset_40);
        assert_eq!(o.calls[2].angle, (34.0f64 * one48) as f32); // 466 % 48 == 34
    }

    #[test]
    fn r629jp_430130_slot_free() {
        assert_eq!(
            obs("430130.5CF390"),
            [96653256, 53071816, 53792712, 53202888, 53071816, 0, 52547528]
        );
        assert_eq!(
            obs("430130.5CF398"),
            [96660224, 53078784, 53799680, 53209856, 53078784, 0, 52554496]
        );
        assert_eq!(
            obs("430130.5CF39C"),
            [96653704, 53072264, 53793160, 53203336, 53072264, 0, 52547976]
        );
        assert_eq!(obs("430130.5CF394"), [0; 7]);
        assert_eq!(obs("430130.5CF3A0"), [0; 7]);
        assert_eq!(obs("430130.5CF3A4"), [0; 7]);
        assert_eq!(obs("7C4BEC"), [0; 7]);
        let arr = [
            obs("430130.5CF398")[0],
            obs("430130.5CF39C")[0],
            obs("430130.5CF390")[0],
        ];
        let mut slots = [R629Jp430Slot { a: -1, b: -1 }; 16];
        slots[0] = R629Jp430Slot { a: 5, b: -1 };
        slots[1] = R629Jp430Slot { a: -1, b: 7 };
        slots[2] = R629Jp430Slot { a: 9, b: 10 };
        let o = r629jp_430130_model(0, 0, &mut slots, true, arr);
        assert_eq!(o.calls_54b010, vec![5, 9, 10]); // slot 1 has a == -1 -> whole slot skipped
        assert!(slots
            .iter()
            .enumerate()
            .all(|(i, s)| s.a == -1 && s.b == if i == 1 { 7 } else { -1 }));
        assert!(o.called_54b950);
        assert_eq!(o.arg_42f350, 0x42F350);
        assert_eq!(o.calls_545b30, arr.to_vec());
        assert_eq!(o.returned, 0);
        assert!(o.cleared);
        // 54B950 condition: (7C4BEC != 1 && a1 == 0) || a1 == 1.
        for (mode, a1, want) in [
            (0u32, 0u32, true),
            (0, 1, true),
            (0, 2, false),
            (1, 0, false),
            (1, 1, true),
            (1, 2, false),
            (2, 0, true),
            (2, 1, true),
        ] {
            let mut slots = [R629Jp430Slot { a: -1, b: -1 }; 16];
            let o = r629jp_430130_model(a1, mode, &mut slots, true, arr);
            assert_eq!(o.called_54b950, want, "mode={} a1={}", mode, a1);
            assert_eq!(o.returned, a1);
            assert_eq!(o.calls_545b30, arr.to_vec());
        }
        // absent object: return a1 immediately, no calls, state untouched.
        let mut slots = [R629Jp430Slot { a: 3, b: 4 }; 16];
        let o = r629jp_430130_model(0, 0, &mut slots, false, arr);
        assert!(o.calls_54b010.is_empty());
        assert!(o.calls_545b30.is_empty());
        assert!(!o.called_54b950);
        assert!(!o.cleared);
        assert_eq!(o.returned, 0);
        assert_eq!(slots[0], R629Jp430Slot { a: 3, b: 4 });
        // both slot ids equal -1 -> skipped and already free.
        let mut slots = [R629Jp430Slot { a: -1, b: -1 }; 16];
        let o = r629jp_430130_model(0, 0, &mut slots, true, arr);
        assert!(o.calls_54b010.is_empty());
        assert!(o.cleared);
    }

    #[test]
    fn r629jp_44dc60_basis_transform() {
        assert_eq!(obs("44DC60.676110"), [0x3E19_999A; 7]);
        assert_eq!(obs("44DC60.676108"), [0x3F80_0000; 7]);
        assert_eq!(obs("44DC60.676114"), [0xBB67_FF58; 7]);
        assert_eq!(obs("44DC60.67610C"), [0xBD23_D70A; 7]);
        assert_eq!(f32::from_bits(0x3E19_999A), 0.15f32);
        assert_eq!(f32::from_bits(0x3F80_0000), 1.0f32);
        let c15 = f32::from_bits(R629JP_44DC60_FLT_676110_BITS);
        let c108 = f32::from_bits(R629JP_44DC60_FLT_676108_BITS);
        let c114 = f32::from_bits(R629JP_44DC60_FLT_676114_BITS);
        let c10c = f32::from_bits(R629JP_44DC60_FLT_67610C_BITS);
        let ident = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mk = |flags: u8| R629Jp44State {
            flag_1a6: 1,
            dword_1ac: 0,
            v14: [1.0, 0.0, 0.0],
            vb0: [1.0, 0.0, 0.0],
            v58: [2.0, 4.0, 6.0],
            m: ident,
            v430: [100.0, 0.0, 0.0],
            v428: [0.0, 0.0, 50.0],
            flags_1f8: flags,
            ..Default::default()
        };
        // identity basis: x is scaled by 0.15, y is raw, z is scaled by 1.0;
        // with flags&4 clear the additive offsets are not applied.
        let mut s = mk(0);
        assert!(r629jp_44dc60_model(&mut s));
        assert_eq!(s.out440, [2.0 * c15, 4.0, 6.0 * c108]);
        assert_eq!(s.v58, s.out440);
        // flags&4: x += v430.x * -0.00354, z -= v428.z * -0.04.
        let mut s = mk(4);
        assert!(r629jp_44dc60_model(&mut s));
        let ex = 2.0 * c15 + 100.0 * c114;
        let ez = 6.0 * c108 - 50.0 * c10c;
        assert!((s.out440[0] - ex).abs() < 1e-5);
        assert!((s.out440[2] - ez).abs() < 1e-5);
        assert!((s.v58[0] - ex).abs() < 1e-5);
        assert!((s.v58[2] - ez).abs() < 1e-5);
        assert_eq!(s.out440[1], 4.0);
        // non-identity matrix: out440 = scaled M*dots, +0x58 = M^T * out440.
        let mut s = mk(0);
        s.v58 = [1.0, 0.0, 0.0];
        s.m = [[0.0, 2.0, 0.0], [0.0, 0.0, 3.0], [4.0, 0.0, 0.0]];
        assert!(r629jp_44dc60_model(&mut s));
        assert_eq!(s.out440, [0.0, 0.0, 4.0]);
        assert_eq!(s.v58, [16.0, 0.0, 0.0]);
        // gates: flag 1a6, abs(dword 1ac) == 0, dot(14,b0) > 0.
        let mut s = mk(0);
        s.flag_1a6 = 0;
        assert!(!r629jp_44dc60_model(&mut s));
        assert_eq!(s.v58, [2.0, 4.0, 6.0]);
        assert_eq!(s.out440, [0.0; 3]);
        let mut s = mk(0);
        s.dword_1ac = 1;
        assert!(!r629jp_44dc60_model(&mut s));
        let mut s = mk(0);
        s.dword_1ac = 0x8000_0000;
        assert!(r629jp_44dc60_model(&mut s));
        let mut s = mk(0);
        s.vb0 = [-1.0, 0.0, 0.0];
        assert!(!r629jp_44dc60_model(&mut s));
        let mut s = mk(0);
        s.vb0 = [0.0, -1.0, 1.0];
        assert!(!r629jp_44dc60_model(&mut s)); // dot == 0
        assert_eq!(r629jp_44dc60_dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]), 32.0);
    }

    fn r629jp_511_new() -> R629Jp511State {
        let mut s = R629Jp511State::default();
        for k in 0..4 {
            for p in 0..128 {
                s.planes[k][1][p] = (k * 100 + p) as u8;
            }
        }
        s.pos[1] = 3;
        s.g7c4bec = 2;
        s.g7c4d24 = 1;
        s.gate = [1, 1, 1];
        s.gate0 = 1;
        s.g853b58 = 1;
        s
    }

    #[test]
    fn r629jp_511fa0_plane_cycler() {
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("511FA0.7C4D24"), [0; 7]);
        assert_eq!(obs("511FA0.853B58"), [1, 0, 0, 1, 1, 0, 0]);
        assert_eq!(obs("511FA0.829078"), [0; 7]);
        assert_eq!(obs("511FA0.82907C"), [24, 9, 10, 15, 17, 0, 11]);
        assert_eq!(obs("511FA0.8290A0"), [0; 7]);
        assert_eq!(obs("511FA0.8294CC"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("511FA0.8294CC1"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("511FA0.8294CC2"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("511FA0.82AE98")[0] & 0xFF, 32);
        assert_eq!(
            R629JP_511FA0_PLANES,
            [0x8290CC, 0x8290EC, 0x82910C, 0x82912C]
        );
        assert_eq!(R629JP_511FA0_PLANES[1] - R629JP_511FA0_PLANES[0], 0x20);
        let fill: [u8; 128] = std::array::from_fn(|i| 0x80u8.wrapping_add(i as u8));
        // mode 2, a1 == 7C4D24 -> else branch: gate0 -> 511790(0).
        let mut s = r629jp_511_new();
        assert_eq!(r629jp_511fa0_model(&mut s, 1, &fill), 1);
        assert_eq!(s.out, [3u8, 103, 203, 47]);
        assert_eq!(s.pos[1], 4);
        assert_eq!(s.calls, vec![0]);
        assert_eq!(s.refills, 0);
        // mode 2, a1 != 7C4D24 -> toggled; v1 != 1 so no 511790 call.
        let mut s = r629jp_511_new();
        s.g7c4d24 = 0;
        r629jp_511fa0_model(&mut s, 1, &fill);
        assert!(s.calls.is_empty());
        assert_eq!(s.pos[1], 4);
        // mode 1, toggled -> 511790(a1) when gate[36*a1] and 853B58 are nonzero.
        for (gate, g58, want) in [(1u32, 1u32, true), (0, 1, false), (1, 0, false)] {
            let mut s = r629jp_511_new();
            s.g7c4bec = 1;
            s.gate[1] = gate;
            s.g853b58 = g58;
            r629jp_511fa0_model(&mut s, 1, &fill);
            assert_eq!(s.calls == vec![1], want);
        }
        // mode 1 with a1 == 7C4D24 is still in the toggled branch (v1 < 2).
        let mut s = r629jp_511_new();
        s.g7c4bec = 1;
        s.g7c4d24 = 1;
        r629jp_511fa0_model(&mut s, 1, &fill);
        assert_eq!(s.calls, vec![1]);
        // mode 0 -> else branch, gate0 only.
        let mut s = r629jp_511_new();
        s.g7c4bec = 0;
        r629jp_511fa0_model(&mut s, 1, &fill);
        assert_eq!(s.calls, vec![0]);
        // mode 2, a1 != 7C4D24 -> toggled, v1 != 1 -> still no call.
        let mut s = r629jp_511_new();
        s.g7c4d24 = 2;
        r629jp_511fa0_model(&mut s, 1, &fill);
        assert!(s.calls.is_empty());
        // ring wrap at 32.
        let mut s = r629jp_511_new();
        s.pos[1] = 31;
        s.g7c4bec = 0;
        r629jp_511fa0_model(&mut s, 1, &fill);
        assert_eq!(s.out, [31u8, 131, 231, 75]);
        assert_eq!(s.pos[1], 0);
        assert_eq!(s.calls, vec![0]);
        let mut s = r629jp_511_new();
        s.pos[1] = 30;
        s.g7c4bec = 0;
        r629jp_511fa0_model(&mut s, 1, &fill);
        assert_eq!(s.pos[1], 31);
        // pos==0 + fill_ok: plane0 slot 1 is replaced by the 512BC0 buffer,
        // planes 1..3 keep their old bytes; output reads index 0.
        let mut s = r629jp_511_new();
        s.pos[1] = 0;
        s.fill_ok = true;
        s.g7c4bec = 0;
        s.gate0 = 0;
        s.planes[1][1][0] = 11;
        s.planes[2][1][0] = 12;
        s.planes[3][1][0] = 13;
        r629jp_511fa0_model(&mut s, 1, &fill);
        assert_eq!(s.planes[0][1], fill);
        assert_eq!(s.out, [0x80, 11, 12, 13]);
        assert_eq!(s.refills, 1);
        assert_eq!(s.status, 0);
        assert_eq!(s.pos[1], 1);
        // pos==0 + !fill_ok: status=3, no replace, output uses the old plane0.
        let mut s = r629jp_511_new();
        s.pos[1] = 0;
        s.fill_ok = false;
        s.g7c4bec = 0;
        s.gate0 = 0;
        r629jp_511fa0_model(&mut s, 1, &fill);
        assert_eq!(s.status, 3);
        assert_eq!(s.refills, 0);
        assert_eq!(s.out, [0u8, 100, 200, 44]);
    }

    fn r629jp_411_actor(v6: u32, word: u16, v20: i32, f98: f32, flags: u8) -> R629Jp411Actor {
        R629Jp411Actor {
            v6,
            word,
            v20,
            f98,
            flags,
        }
    }

    #[test]
    fn r629jp_411720_actor_tick() {
        assert_eq!(obs("411720.661A64"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("411720.7C4D10"), [1; 7]);
        assert_eq!(obs("411720.5CCE44.0"), [6703336, 0, 6708880, 0, 0, 0, 0]);
        assert_eq!(
            obs("411720.5CCE44.1"),
            [6700564, 6697792, 6706108, 6706108, 6700564, 0, 6703336]
        );
        assert_eq!(
            obs("411720.5CCE44.2"),
            [0, 6700564, 0, 6706108, 6700564, 0, 6706108]
        );
        assert_eq!(
            obs("411720.5CCE50.0"),
            [
                0xFFFF_FFFD,
                0xFFFF_FFF6,
                0xFFFF_FFFD,
                0xFFFF_FFF6,
                0xFFFF_FFF6,
                0,
                0xFFFF_FFF6
            ]
        );
        assert_eq!(
            obs("411720.5CCE50.1"),
            [
                0xFFFF_FFFA,
                0xFFFF_FFFA,
                0xFFFF_FFFA,
                0xFFFF_FFFD,
                0xFFFF_FFFE,
                0,
                0xFFFF_FFFA
            ]
        );
        assert_eq!(
            obs("411720.5CCE50.2"),
            [
                0xFFFF_FFF6,
                0xFFFF_FFFD,
                0xFFFF_FFF6,
                0xFFFF_FFFD,
                0xFFFF_FFFE,
                0,
                0xFFFF_FFFD
            ]
        );
        assert_eq!(obs("411720.5CCF10.0"), [0; 7]);
        assert_eq!(obs("411720.5CCF10.1"), [0; 7]);
        assert_eq!(obs("411720.5CCF10.2"), [0; 7]);
        assert_eq!(obs16("411720.5CCE62.0"), [1, 0, 1, 0, 0, 0, 0]);
        assert_eq!(obs16("411720.5CCE62.1"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs16("411720.5CCE62.2"), [0, 1, 0, 0, 0, 0, 1]);
        assert_eq!(obs("411720.591844"), [0x4020_0000; 7]);
        assert_eq!(obs("411720.591848.lo"), [0xBBBB_BBBC; 7]);
        assert_eq!(obs("411720.591848.hi"), [0x3FCB_BBBB; 7]);
        assert_eq!(
            f64::from_bits(R629JP_411720_DBL_591848_BITS),
            0.21666666666666667
        );
        assert_eq!(obs("411720.5ABC90[0]"), [2; 7]);
        assert_eq!(obs("411720.5ABC90[2]"), [5; 7]);
        assert_eq!(obs("411720.5ABC90[4]"), [1; 7]);
        assert_eq!(obs("411720.5ABC90[11]"), [3; 7]);
        assert_eq!(obs("411720.5CCE50.0")[0] as i32, -3);
        let table = |idx: u32| -> i32 {
            match idx {
                0 => obs("411720.5ABC90[0]")[0] as i32,
                2 => obs("411720.5ABC90[2]")[0] as i32,
                4 => obs("411720.5ABC90[4]")[0] as i32,
                11 => obs("411720.5ABC90[11]")[0] as i32,
                _ => 7,
            }
        };
        let da0 = |_a1: i32, _g: i32| 0i32;
        let dd0 = |_a1: i32| 0i32;
        let base = |mode: u32, thresh: i32| R629Jp411State {
            a1: 0,
            idx: 2,
            a1_2a4: thresh,
            a1_98: 0.0,
            g661a64: 8,
            g7c4d10: mode,
            actors: [
                r629jp_411_actor(0x111, 1, -3, 10.0, 0),
                r629jp_411_actor(0x222, 1, -6, 100.0, 4),
                r629jp_411_actor(0, 1, -10, 0.0, 1),
            ],
            g5ccf10: [0; 3],
        };
        // 41DA90 nonzero short-circuits everything (no table access).
        let mut s = R629Jp411State::default();
        s.g661a64 = 11;
        assert_eq!(
            r629jp_411720_model(&mut s, &table, &|_, _| 0x55, &|_| 9),
            0x55
        );
        assert_eq!(s.g661a64, 11);
        // table[idx] <= 2 -> return 32*idx before 41DD20.
        let mut s = base(1, 10);
        s.idx = 0;
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &|_| 123), 0);
        let mut s = base(1, 10);
        s.idx = 4;
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &|_| 123), 128);
        // 41DD20 nonzero -> return its value.
        let mut s = base(1, 10);
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &|_| 9), 9);
        assert_eq!(s.g5ccf10, [0; 3]);
        // mode 1, threshold 10: half=4 <= 10; 3 > trunc((10+2.5)*0.21666)=2 -> +15.
        let mut s = base(1, 10);
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &dd0), 2);
        assert_eq!(s.g5ccf10, [15, 0, 0]);
        // mode 1, threshold 1: half=4 > 1 -> early return 4, no +15.
        let mut s = base(1, 1);
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &dd0), 4);
        assert_eq!(s.g5ccf10, [0; 3]);
        // mode 0: all actors take the half>threshold test.
        let mut s = base(0, 1);
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &dd0), 4);
        assert_eq!(s.g5ccf10, [0; 3]);
        let mut s = base(0, 10);
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &dd0), 2);
        assert_eq!(s.g5ccf10, [15, 0, 0]);
        // mode 2: actors with flags&4==0 are skipped; actor 1 is considered.
        let mut s = base(2, 10);
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &dd0), 2);
        assert_eq!(s.g5ccf10, [0, 0, 0]);
        let mut sb = base(2, 10);
        sb.actors[1].f98 = 10.0;
        assert_eq!(r629jp_411720_model(&mut sb, &table, &da0, &dd0), 2);
        assert_eq!(sb.g5ccf10, [0, 15, 0]);
        // v7 = -5CCE50[i] >= 13 skips the add.
        let mut s = base(1, 10);
        s.actors[0].v20 = -13;
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &dd0), 2);
        assert_eq!(s.g5ccf10, [0; 3]);
        // gate: word==0 or v6==0 skips the actor.
        let mut s = base(1, 10);
        s.actors[0].word = 0;
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &dd0), 2);
        assert_eq!(s.g5ccf10, [0; 3]);
        // truncation (546C28 frndint with RC=truncate): sum=22.15 -> 4.799 -> 4,
        // so v7=5 passes; rounding to 5 would have failed the strict >.
        let mut s = base(1, 10);
        s.actors[0].f98 = 19.65;
        s.actors[0].v20 = -5;
        let v4 =
            (((19.65f32 + 2.5f32) as f64) * f64::from_bits(R629JP_411720_DBL_591848_BITS)) as i32;
        assert_eq!(v4, 4);
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &dd0), 2);
        assert_eq!(s.g5ccf10, [15, 0, 0]);
        // idx=11 (table=3 > 2) with an all-zero actor set returns 2 after 41DD20=0.
        let mut s = R629Jp411State::default();
        s.idx = 11;
        assert_eq!(r629jp_411720_model(&mut s, &table, &da0, &dd0), 2);
        assert_eq!(s.g5ccf10, [0; 3]);
    }
}
