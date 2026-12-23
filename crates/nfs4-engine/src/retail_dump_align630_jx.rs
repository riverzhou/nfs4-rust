//! Round 630 Batch JX -- dump-numeric alignment of 12 functions (424..432 B, callers=2).
//!
//! Every one of the twelve code ranges was pinned from the seven sparse, ranges-mapped
//! dumps through `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea,size)`).
//! Eleven ranges are byte-identical in 7/7 dumps.  `sub_50FC70` differs only in the
//! two high relocation bytes of the `call` at 0x0050FC97 (0x0050FC9A..0x0050FC9B):
//! the other 426 bytes are identical, and its `sha256`/`fnv64` below are the hash of
//! the range with those two displacement bytes zeroed.
//!
//! The const tables hold the dumped immediates, globals, jump tables and the
//! 81-entry record-spec table; the executable models are pure and table-driven.
//! No retail binary is executed by the tests.

#![allow(dead_code)]

pub const R630JX_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R630JxFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub raw_sha256: &'static str,
    pub fnv64: u64,
    pub reloc_call: bool,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R630JX_FUNCS: [R630JxFn; 12] = [
    R630JxFn {
        name: "sub_4B7B40",
        ea: 0x004B_7B40,
        size: 424,
        sha256: "fe1391e37785fb559c41ba43025ff313786a0701a8075c57d3719de12aa67226",
        raw_sha256: "fe1391e37785fb559c41ba43025ff313786a0701a8075c57d3719de12aa67226",
        fnv64: 0x6CF5_A361_4BC1_A451,
        reloc_call: false,
        semantic: "a1==0||dword[a1+108]==0->0; byte[107]=0; if dword[state+194]&&dword_741BAC: 54CFA0(handle,\"logo\")->w, [741BC4]=w&FFF,[741BC8]=(w<<4)>>20,5348B0(741BAC,w,100,5B9314),byte[107]=1; if state+18C&&state+190: 4EFE50(f8),4EFE50(60),545B30(fc), f8=18C,fc=190, zero both, return 1",
        test: "r630jx_4b7b40_stage_swap",
    },
    R630JxFn {
        name: "sub_5259B0",
        ea: 0x0052_59B0,
        size: 424,
        sha256: "cbb9e13ddeb6142a98eeebe44266f71bf4f45ec98141a5a4d1ffa6cb1800949e",
        raw_sha256: "cbb9e13ddeb6142a98eeebe44266f71bf4f45ec98141a5a4d1ffa6cb1800949e",
        fnv64: 0x55D5_FE2C_B60C_D8EC,
        reloc_call: false,
        semantic: "dword_7C4BE4!=0->return a2; a2==1:(30,7), a2==2:(28,1), else:(20,8); frame=127*(5625-a3)/5625; code=5474D8()%span+base; 7C4CAC==1 && code in {30,32,36}->31; resample while code==5BF2B0 && span!=1; 7C4BEC?idx==0:3FFF else C000; 87F328[2*idx]=1; idx==0&&87EE5C->54ADF0(87EE44), idx==0&&87EE60->54ADF0(87EE48); 87EE7C=1; 87EE54[idx]=42E290(5CF0F8,code,frame,40); base==30->87EE84[idx]=1; 5BF2B0=code; return code",
        test: "r630jx_5259b0_tint_pick",
    },
    R630JxFn {
        name: "sub_40A9A0",
        ea: 0x0040_A9A0,
        size: 425,
        sha256: "d0c677cbde6b7d51fc583c0b0d5e6b1f7249de217be554e1eaaed2fa69a42c73",
        raw_sha256: "d0c677cbde6b7d51fc583c0b0d5e6b1f7249de217be554e1eaaed2fa69a42c73",
        fnv64: 0x5193_579C_88D4_3479,
        reloc_call: false,
        semantic: "p=dword[a1+1A8]; p==0||byte[p+6]==0->return p; p&1 && byte[a1+1F8]&20 && dword[a1+1AC]>40000000->403AF0(a1,p); 40A560(a1,p); if byte[a1+1F8]&2: v7=(7C4CD4 in {0,2})? (float[568]+[56C]+[570]+[574])*0.25 : 0; v6=(v7*0.5+1.0)*float[1AC]; t=fistp(v6*0.5); factor=(p&20&&p&4)?20:(p&4)?16:(a1&20)?5:14; dword[a1+5E8]=853B5C+factor*t; return it",
        test: "r630jx_40a9a0_aero_bar",
    },
    R630JxFn {
        name: "sub_4D51C0",
        ea: 0x004D_51C0,
        size: 425,
        sha256: "9894b7cfe38f911ee92d31ea0a68d96cd533889f47c2e919d2ebe4c32bb8a486",
        raw_sha256: "9894b7cfe38f911ee92d31ea0a68d96cd533889f47c2e919d2ebe4c32bb8a486",
        fnv64: 0x922A_FD0D_E6D9_24E9,
        reloc_call: false,
        semantic: "phase=((a7+a1)%a6)/a6; t=phase*2.0; t>1.0->2.0-t; fade=1.0-t; gain=max(0.25,fade); s=gain*1.5; alpha=clamp(trunc((1.0-t)*255),0,255); hw*=s;hh*=s; 4 corners into 5BB37C/39C/3BC/3DC with color (alpha<<24)|(a8&FFFFFF) at +10; 8287C0&1->469840(color); return 9E7FEC(quad)",
        test: "r630jx_4d51c0_alpha_quad",
    },
    R630JxFn {
        name: "sub_53E370",
        ea: 0x0053_E370,
        size: 425,
        sha256: "5c9d5a0c9979775256c4906e080be0124c6d0b44878f669c2c3b043af10bba85",
        raw_sha256: "5c9d5a0c9979775256c4906e080be0124c6d0b44878f669c2c3b043af10bba85",
        fnv64: 0xC893_5CC1_4355_DCB2,
        reloc_call: false,
        semantic: "buf=545990(5A995D,40000,16,16); img=551970(96*a4,90*a3+2,16,16); 54CA40; 555C10(a5..a8); 54CA30; target=[img+20]; 534C50(target,0); for i<3*a3, j<3*a4: 53E290(target,buf,30,32,32*j,30*i); 9E8004(8B11E8[36*a2+12*i+3*a1+j],buf,0); free buf; return 551E40()",
        test: "r630jx_53e370_grid_draw",
    },
    R630JxFn {
        name: "sub_443FE0",
        ea: 0x0044_3FE0,
        size: 426,
        sha256: "f64939249ae184d6cc9d95fd177db61d799abb7fbcb0ac2c5027c3bc1b8daeff",
        raw_sha256: "f64939249ae184d6cc9d95fd177db61d799abb7fbcb0ac2c5027c3bc1b8daeff",
        fnv64: 0x45FE_739E_C4C7_AAFB,
        reloc_call: false,
        semantic: "dword_661A10=a1; switch(dword_661A08): 1->sel=7C4B40,53DCD0(8AF960,8B0068,0),req=1; 2->sel=7C4B94,53DCD0(8AF960,8B0770,0),req=2; 3->sel=7C4B40,req=3; 4->v3=0; default: req==2/3/1->sel per req,53DCD0,cur=req else v3=1; v3!=0->return v3; 442E50(*sel); 729284!=0->49DD00(0.6f); cur 1/2/3->443E20(a1,cur,a1),return 0; cur==4->return 0; else return 1",
        test: "r630jx_443fe0_state_switch",
    },
    R630JxFn {
        name: "sub_4A6DE0",
        ea: 0x004A_6DE0,
        size: 426,
        sha256: "8b4f40cc4553d7035cadc6ce657122ee222c7aa69a4bb6b5e966f105d576e3fd",
        raw_sha256: "8b4f40cc4553d7035cadc6ce657122ee222c7aa69a4bb6b5e966f105d576e3fd",
        fnv64: 0xC0CC_08E9_3ECB_37DD,
        reloc_call: false,
        semantic: "if a6!=0: 473250(*(a1+74),a2,...)->color=FF000000|v22<<16|v19<<8|v21; 537910(color,a4,a3+1,13,10); 537AF0(a5?-1:FF7B8AB5,a4,a3+1,12,10); a4+=19; v17=a6 ? (a5?-1:FF1A7C6B) : (490430()? 660B5BC8 : FF0B5BC8); 825D84!=0->return; 4730C0(*(a1+74))==a2 ? (a6? sprintf(\"%s...\",530080(a6)) : 530080(235)) : 4731D0(*(a1+74),a2); 49F990(src,a4,0,a3,0,v17)",
        test: "r630jx_4a6de0_text_color",
    },
    R630JxFn {
        name: "sub_50FC70",
        ea: 0x0050_FC70,
        size: 428,
        sha256: "0c92e7e4180cef6ca6de4a8e2d31aae53731f1001707023b2b60ce60112871af",
        raw_sha256: "9ae125dad52b9128614328a1e125daa1177ff20428c4cf9310d234377ee7fceb",
        fnv64: 0xFBC0_29C0_CB63_3364,
        reloc_call: true,
        semantic: "for i<661A60: v=661A88[i]; 828F88[i]=v; v[908]=0; if byte[v+4]: v[904]=50F5F0(a1,v,v+908); qsort(50FC00,count); for j: v=828F88[j]; if byte[v+4] && v[904]>-1: if !(v[1F8]&20)&&v[A14]&&v[930]&&v[934] -> 50CC00(v,a1); 50ED00(v,a1); if 7C3C00==1: 50CE40(a1,661A88[7C4D24]); 526DC0(); 4309A0(a1); for k<681DD8: 50F3C0(681DD4[k],a1); for m<86FA88: 50F4F0(86FA60[m],a1); 828F58=853B5C; return 853B5C",
        test: "r630jx_50fc70_entity_pass",
    },
    R630JxFn {
        name: "sub_5032B0",
        ea: 0x0050_32B0,
        size: 429,
        sha256: "3fb626e96841e4cfa490963b4a4be6477c6ce2fc62552177ce7824ad7ec6a129",
        raw_sha256: "3fb626e96841e4cfa490963b4a4be6477c6ce2fc62552177ce7824ad7ec6a129",
        fnv64: 0x243B_0ED2_2054_2D3B,
        reloc_call: false,
        semantic: "result==0->0; a2!=0: copy 1124 B from 5BE344, return 1124; else i=0..: return 5*i when dword[5BD414+20i]==0; if word[5BD424+20i]==0: copy (f20>>16)*dword_5BD3FC[f20&FFFF] B from 5BE344+off (off=dword[5BD41C+20i]); if word[5BD418+20i]==1 copy same from 5BDEE0+off; 81 entries, terminator at i=81, return 405",
        test: "r630jx_5032b0_blob_copy",
    },
    R630JxFn {
        name: "sub_53A7B0",
        ea: 0x0053_A7B0,
        size: 430,
        sha256: "6fe1d4ec277b7b61e6854d23eaa49ffaa361c6500400f9a26fbee55618a29c8e",
        raw_sha256: "6fe1d4ec277b7b61e6854d23eaa49ffaa361c6500400f9a26fbee55618a29c8e",
        fnv64: 0x2883_5E25_0100_D21F,
        reloc_call: false,
        semantic: "entry=8AF090+288*(*dword_8AF08C); 53A960; if dword_82651C==2: 517470(2)&&53D060(852E98)->53D190; 517470(4): word_82650C?516F30 : (515880?515890(853228);516DC0); else 4EA310(1,entry); dword_8AF53C=-1; if 4ECA60(8AF3F0..404): v=53BD70(); v==-1->8AF54C=0 else 8AF53C=dword[8AF1A0+72*idx]+v,53BC60; 53A9F0(a1); if dword_82651C==2: cc=517470(4),ce=517470(2),d0=517470(3); if word[5C33CC+2*idx]==0: *dword_8AF08C=d0?2:1; return 0",
        test: "r630jx_53a7b0_mode_update",
    },
    R630JxFn {
        name: "sub_576F60",
        ea: 0x0057_6F60,
        size: 430,
        sha256: "86fce9f73bff4a69b772f56f1802cec716331424dd844ff7bdf878a5305ecb22",
        raw_sha256: "86fce9f73bff4a69b772f56f1802cec716331424dd844ff7bdf878a5305ecb22",
        fnv64: 0xFF64_7979_BE07_6BD4,
        reloc_call: false,
        semantic: "scan for FE unless byte[*(a1+4)+1F]!=0; no FE->a3; v8=byte[v5+1]; v8>dword[a1+C]: v5+=1(v8==FE) else 2; else if v5+6+v8<=a3: n=v8+6; 576C50: ok->[a1+28]=5C5790 if set; byte[v5+3]<=7F->576E60; byte[a1+13]=1; byte[v5+1]!=0 ? (byte[v5+2]>7F ? (==FC->56F930) : 576C00->56E4D0->548660/56E0A0,++*a2) : (byte[v5+2]<=7F->576ED0 : ==FF->576F20); v5+=n; fail->v5+=3; tail: [a1+24]+=(v5>v19); return v5",
        test: "r630jx_576f60_marker_parse",
    },
    R630JxFn {
        name: "sub_4D1950",
        ea: 0x004D_1950,
        size: 432,
        sha256: "ad0e39af453fca0f83067422d979d0ca8f1e748aa89d2fbd84d7ca78b0c1ecd3",
        raw_sha256: "ad0e39af453fca0f83067422d979d0ca8f1e748aa89d2fbd84d7ca78b0c1ecd3",
        fnv64: 0xBF64_C75A_C323_571D,
        reloc_call: false,
        semantic: "v14=v15=9-float identity 5C3A3C; vec=5C3A30; v16[9..11]=dword[7CBAD0+12*a4+120]; 4EFE80; v14*=77.0; 546FE0(a2+34,v16); 54B9E0(a1+14,v16,v15); 546FE0(v15); 4D1B00; vec*= -77.0; vec=row-dot(v15,vec); 4F0E00(v14,0,v15,&vec,a6); 4EFF00; a5!=0->522F70(x,y); return 46C970(a1,x,y)",
        test: "r630jx_4d1950_matrix_chain",
    },
];

pub const R630JX_TOTAL_BYTES: u32 = 5124;
pub const R630JX_PIN_DUMPS_AGREE: u8 = 7;
pub const R630JX_PIN_IDENTICAL_BYTES: u16 = 426;
pub const R630JX_50FC70_RELOC_BYTES: [u32; 2] = [0x0050_FC9A, 0x0050_FC9B];
pub const R630JX_50FC70_RAW_SHA256: &str =
    "9ae125dad52b9128614328a1e125daa1177ff20428c4cf9310d234377ee7fceb";
pub const R630JX_50FC70_NORM_SHA256: &str =
    "0c92e7e4180cef6ca6de4a8e2d31aae53731f1001707023b2b60ce60112871af";
pub const R630JX_50FC70_RAW_FNV64: u64 = 0x56DE_730E_7D6A_63B5;
pub const R630JX_50FC70_NORM_FNV64: u64 = 0xFBC0_29C0_CB63_3364;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R630JX_DUMPS)
// ---------------------------------------------------------------------------

pub struct R630JxU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R630JX_U32_OBS: &[R630JxU32Obs] = &[
    R630JxU32Obs {
        label: "4B7B40.741BAC",
        ea: 0x00741BAC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "4B7B40.741BC4",
        ea: 0x00741BC4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "4B7B40.741BC8",
        ea: 0x00741BC8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "4B7B40.5B9314",
        ea: 0x005B9314,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R630JxU32Obs {
        label: "4B7B40.LOGO0",
        ea: 0x005989C3,
        vals: [
            0x6F676F6C, 0x6F676F6C, 0x6F676F6C, 0x6F676F6C, 0x6F676F6C, 0x6F676F6C, 0x6F676F6C,
        ],
    },
    R630JxU32Obs {
        label: "5259B0.7C4BE4",
        ea: 0x007C4BE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.7C4CAC",
        ea: 0x007C4CAC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.5BF2B0",
        ea: 0x005BF2B0,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        ],
    },
    R630JxU32Obs {
        label: "5259B0.87EE5C",
        ea: 0x0087EE5C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.87EE60",
        ea: 0x0087EE60,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.87EE44",
        ea: 0x0087EE44,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.87EE48",
        ea: 0x0087EE48,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.5CF0F8",
        ea: 0x005CF0F8,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        ],
    },
    R630JxU32Obs {
        label: "5259B0.87EE7C",
        ea: 0x0087EE7C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.87EE8C",
        ea: 0x0087EE8C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.87EE54",
        ea: 0x0087EE54,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.87EE84",
        ea: 0x0087EE84,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "5259B0.87F328",
        ea: 0x0087F328,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "40A9A0.59127F",
        ea: 0x0059127F,
        vals: [
            0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000,
        ],
    },
    R630JxU32Obs {
        label: "40A9A0.591283",
        ea: 0x00591283,
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R630JxU32Obs {
        label: "40A9A0.7C4CD4",
        ea: 0x007C4CD4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "40A9A0.853B5C",
        ea: 0x00853B5C,
        vals: [
            0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0, 0x000001D6,
        ],
    },
    R630JxU32Obs {
        label: "4D51C0.599A1F",
        ea: 0x00599A1F,
        vals: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R630JxU32Obs {
        label: "4D51C0.599A23_LO",
        ea: 0x00599A23,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "4D51C0.599A23_HI",
        ea: 0x00599A27,
        vals: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R630JxU32Obs {
        label: "4D51C0.599A2B",
        ea: 0x00599A2B,
        vals: [
            0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000,
        ],
    },
    R630JxU32Obs {
        label: "4D51C0.599A2F",
        ea: 0x00599A2F,
        vals: [
            0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000,
        ],
    },
    R630JxU32Obs {
        label: "4D51C0.599A33_LO",
        ea: 0x00599A33,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "4D51C0.599A33_HI",
        ea: 0x00599A37,
        vals: [
            0x406FE000, 0x406FE000, 0x406FE000, 0x406FE000, 0x406FE000, 0x406FE000, 0x406FE000,
        ],
    },
    R630JxU32Obs {
        label: "4D51C0.8287C0",
        ea: 0x008287C0,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R630JxU32Obs {
        label: "53E370.8B11E8_0",
        ea: 0x008B11E8,
        vals: [
            0x000010A9, 0x000010A9, 0x000010A9, 0x000010A9, 0x000010A9, 0x000010A9, 0x000010A9,
        ],
    },
    R630JxU32Obs {
        label: "53E370.8B11E8_3",
        ea: 0x008B11F4,
        vals: [
            0x000010AC, 0x000010AC, 0x000010AC, 0x000010AC, 0x000010AC, 0x000010AC, 0x000010AC,
        ],
    },
    R630JxU32Obs {
        label: "53E370.8B11E8_128",
        ea: 0x008B13E8,
        vals: [
            0x00001129, 0x00001129, 0x00001129, 0x00001129, 0x00001129, 0x00001129, 0x00001129,
        ],
    },
    R630JxU32Obs {
        label: "53E370.8B11E8_143",
        ea: 0x008B1424,
        vals: [
            0x00001138, 0x00001138, 0x00001138, 0x00001138, 0x00001138, 0x00001138, 0x00001138,
        ],
    },
    R630JxU32Obs {
        label: "53E370.5A995D",
        ea: 0x005A995D,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "443FE0.661A08",
        ea: 0x00661A08,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "443FE0.661A04",
        ea: 0x00661A04,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "443FE0.661A0C",
        ea: 0x00661A0C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "443FE0.661A10",
        ea: 0x00661A10,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "443FE0.729284",
        ea: 0x00729284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R630JxU32Obs {
        label: "443FE0.JT0_0",
        ea: 0x00443FB8,
        vals: [
            0x004440D5, 0x004440D5, 0x004440D5, 0x004440D5, 0x004440D5, 0x004440D5, 0x004440D5,
        ],
    },
    R630JxU32Obs {
        label: "443FE0.JT0_1",
        ea: 0x00443FBC,
        vals: [
            0x0044400F, 0x0044400F, 0x0044400F, 0x0044400F, 0x0044400F, 0x0044400F, 0x0044400F,
        ],
    },
    R630JxU32Obs {
        label: "443FE0.JT0_2",
        ea: 0x00443FC0,
        vals: [
            0x00444078, 0x00444078, 0x00444078, 0x00444078, 0x00444078, 0x00444078, 0x00444078,
        ],
    },
    R630JxU32Obs {
        label: "443FE0.JT0_3",
        ea: 0x00443FC4,
        vals: [
            0x004440A0, 0x004440A0, 0x004440A0, 0x004440A0, 0x004440A0, 0x004440A0, 0x004440A0,
        ],
    },
    R630JxU32Obs {
        label: "443FE0.JT0_4",
        ea: 0x00443FC8,
        vals: [
            0x004440CD, 0x004440CD, 0x004440CD, 0x004440CD, 0x004440CD, 0x004440CD, 0x004440CD,
        ],
    },
    R630JxU32Obs {
        label: "443FE0.JT1_0",
        ea: 0x00443FCC,
        vals: [
            0x00444161, 0x00444161, 0x00444161, 0x00444161, 0x00444161, 0x00444161, 0x00444161,
        ],
    },
    R630JxU32Obs {
        label: "443FE0.JT1_1",
        ea: 0x00443FD0,
        vals: [
            0x00444161, 0x00444161, 0x00444161, 0x00444161, 0x00444161, 0x00444161, 0x00444161,
        ],
    },
    R630JxU32Obs {
        label: "443FE0.JT1_2",
        ea: 0x00443FD4,
        vals: [
            0x00444161, 0x00444161, 0x00444161, 0x00444161, 0x00444161, 0x00444161, 0x00444161,
        ],
    },
    R630JxU32Obs {
        label: "443FE0.JT1_3",
        ea: 0x00443FD8,
        vals: [
            0x0044417F, 0x0044417F, 0x0044417F, 0x0044417F, 0x0044417F, 0x0044417F, 0x0044417F,
        ],
    },
    R630JxU32Obs {
        label: "443FE0.8B0068_0",
        ea: 0x008B0068,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R630JxU32Obs {
        label: "443FE0.8B0068_3",
        ea: 0x008B0074,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "443FE0.8B0770_0",
        ea: 0x008B0770,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R630JxU32Obs {
        label: "443FE0.7C4B40_0",
        ea: 0x007C4B40,
        vals: [
            0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A,
        ],
    },
    R630JxU32Obs {
        label: "443FE0.7C4B40_2",
        ea: 0x007C4B48,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R630JxU32Obs {
        label: "443FE0.7C4B94_2",
        ea: 0x007C4B9C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R630JxU32Obs {
        label: "4A6DE0.825D84",
        ea: 0x00825D84,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "4A6DE0.597FFA",
        ea: 0x00597FFA,
        vals: [
            0x2E2E7325, 0x2E2E7325, 0x2E2E7325, 0x2E2E7325, 0x2E2E7325, 0x2E2E7325, 0x2E2E7325,
        ],
    },
    R630JxU32Obs {
        label: "50FC70.661A60",
        ea: 0x00661A60,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R630JxU32Obs {
        label: "50FC70.7C3C00",
        ea: 0x007C3C00,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "50FC70.7C4D24",
        ea: 0x007C4D24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "50FC70.681DD8",
        ea: 0x00681DD8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "50FC70.86FA88",
        ea: 0x0086FA88,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "50FC70.853B5C",
        ea: 0x00853B5C,
        vals: [
            0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0, 0x000001D6,
        ],
    },
    R630JxU32Obs {
        label: "50FC70.828F58",
        ea: 0x00828F58,
        vals: [
            0x0000022E, 0x000001D1, 0x000001D3, 0x0000029C, 0x000002A1, 0, 0x000001D6,
        ],
    },
    R630JxU32Obs {
        label: "50FC70.661A88_0",
        ea: 0x00661A88,
        vals: [
            0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0, 0x00661D98,
        ],
    },
    R630JxU32Obs {
        label: "50FC70.661A88_1",
        ea: 0x00661A8C,
        vals: [
            0x0066286C, 0x0066286C, 0x0066286C, 0x0066286C, 0x0066286C, 0, 0x0066286C,
        ],
    },
    R630JxU32Obs {
        label: "5032B0.5BD3FC_0",
        ea: 0x005BD3FC,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R630JxU32Obs {
        label: "5032B0.5BD3FC_1",
        ea: 0x005BD400,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R630JxU32Obs {
        label: "5032B0.5BD3FC_2",
        ea: 0x005BD404,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R630JxU32Obs {
        label: "5032B0.5BD3FC_3",
        ea: 0x005BD408,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R630JxU32Obs {
        label: "5032B0.5BD3FC_4",
        ea: 0x005BD40C,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R630JxU32Obs {
        label: "5032B0.5BD3FC_5",
        ea: 0x005BD410,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R630JxU32Obs {
        label: "5032B0.5BD414_0",
        ea: 0x005BD414,
        vals: [
            0x0059BEC7, 0x0059BEC7, 0x0059BEC7, 0x0059BEC7, 0x0059BEC7, 0x0059BEC7, 0x0059BEC7,
        ],
    },
    R630JxU32Obs {
        label: "5032B0.5BD424_0",
        ea: 0x005BD424,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R630JxU32Obs {
        label: "5032B0.5BD42C_1",
        ea: 0x005BD42C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R630JxU32Obs {
        label: "5032B0.5BE344_2",
        ea: 0x005BE34C,
        vals: [
            0x447A0000, 0x447A0000, 0x447A0000, 0x447A0000, 0x447A0000, 0x447A0000, 0x447A0000,
        ],
    },
    R630JxU32Obs {
        label: "5032B0.5BDEE0_2",
        ea: 0x005BDEE8,
        vals: [
            0x43C80000, 0x43C80000, 0x43C80000, 0x43C80000, 0x43C80000, 0x43C80000, 0x43C80000,
        ],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF08C",
        ea: 0x008AF08C,
        vals: [
            0x008AF088, 0x008AF088, 0x008AF088, 0x008AF088, 0x008AF088, 0x008AF088, 0x008AF088,
        ],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF088",
        ea: 0x008AF088,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "53A7B0.82651C",
        ea: 0x0082651C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "53A7B0.82650C",
        ea: 0x0082650C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF53C",
        ea: 0x008AF53C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF54C",
        ea: 0x008AF54C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF3F0",
        ea: 0x008AF3F0,
        vals: [
            0x00000113, 0x00000113, 0x00000113, 0x00000113, 0x00000113, 0x00000113, 0x00000113,
        ],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF3F4",
        ea: 0x008AF3F4,
        vals: [
            0x00000077, 0x00000077, 0x00000077, 0x00000077, 0x00000077, 0x00000077, 0x00000077,
        ],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF3F8",
        ea: 0x008AF3F8,
        vals: [
            0x00000266, 0x00000266, 0x00000266, 0x00000266, 0x00000266, 0x00000266, 0x00000266,
        ],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF3FC",
        ea: 0x008AF3FC,
        vals: [
            0x000000EF, 0x000000EF, 0x000000EF, 0x000000EF, 0x000000EF, 0x000000EF, 0x000000EF,
        ],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF400",
        ea: 0x008AF400,
        vals: [
            0x00000153, 0x00000153, 0x00000153, 0x00000153, 0x00000153, 0x00000153, 0x00000153,
        ],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF404",
        ea: 0x008AF404,
        vals: [
            0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078,
        ],
    },
    R630JxU32Obs {
        label: "53A7B0.8AF1A0",
        ea: 0x008AF1A0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "53A7B0.5C33CC",
        ea: 0x005C33CC,
        vals: [
            0x00010001, 0x00010001, 0x00010001, 0x00010001, 0x00010001, 0x00010001, 0x00010001,
        ],
    },
    R630JxU32Obs {
        label: "53A7B0.5C33D0",
        ea: 0x005C33D0,
        vals: [
            0x008B0001, 0x008B0001, 0x008B0001, 0x008B0001, 0x008B0001, 0x008B0001, 0x008B0001,
        ],
    },
    R630JxU32Obs {
        label: "576F60.5C5790",
        ea: 0x005C5790,
        vals: [
            0x00000190, 0x00000190, 0x00000190, 0x00000190, 0x00000190, 0x00000190, 0x00000190,
        ],
    },
    R630JxU32Obs {
        label: "4D1950.5C3A3C",
        ea: 0x005C3A3C,
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R630JxU32Obs {
        label: "4D1950.5C3A4C",
        ea: 0x005C3A4C,
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R630JxU32Obs {
        label: "4D1950.5C3A5C",
        ea: 0x005C3A5C,
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R630JxU32Obs {
        label: "4D1950.5C3A30",
        ea: 0x005C3A30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "4D1950.5997FF_LO",
        ea: 0x005997FF,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JxU32Obs {
        label: "4D1950.5997FF_HI",
        ea: 0x00599803,
        vals: [
            0x40534000, 0x40534000, 0x40534000, 0x40534000, 0x40534000, 0x40534000, 0x40534000,
        ],
    },
    R630JxU32Obs {
        label: "4D1950.599807",
        ea: 0x00599807,
        vals: [
            0xC29A0000, 0xC29A0000, 0xC29A0000, 0xC29A0000, 0xC29A0000, 0xC29A0000, 0xC29A0000,
        ],
    },
    R630JxU32Obs {
        label: "4D1950.7CBAD0_120",
        ea: 0x007CBBF0,
        vals: [
            0xE33AE33A, 0xE33AE33A, 0xE33AE33A, 0xE33AE33A, 0xE33AE33A, 0, 0xE33AE33A,
        ],
    },
    R630JxU32Obs {
        label: "4D1950.7CBAD0_124",
        ea: 0x007CBBF4,
        vals: [
            0xD2B5D6D7, 0xD2B5D6D7, 0xD2B5D6D7, 0xD2B5D6D7, 0xD2B5D6D7, 0, 0xD2B5D6D7,
        ],
    },
];

// ---------------------------------------------------------------------------
// Minimal executable models
// ---------------------------------------------------------------------------

// ---- sub_4B7B40 ---------------------------------------------------------------

pub const R630JX_4B7B40_STATE_OFF: u32 = 0x108;
pub const R630JX_4B7B40_FLAG_OFF: u32 = 0x107;
pub const R630JX_4B7B40_LOGO_OFF: u32 = 0x194;
pub const R630JX_4B7B40_PEND_A: u32 = 0x18C;
pub const R630JX_4B7B40_PEND_B: u32 = 0x190;
pub const R630JX_4B7B40_CUR_A: u32 = 0xF8;
pub const R630JX_4B7B40_CUR_A2: u32 = 0x5C;
pub const R630JX_4B7B40_CUR_B: u32 = 0x60;
pub const R630JX_4B7B40_CUR_C: u32 = 0xFC;
pub const R630JX_4B7B40_LOGO_LOW_MASK: u32 = 0xFFF;
pub const R630JX_4B7B40_LOGO_HIGH_SHIFT: u32 = 16;
pub const R630JX_4B7B40_LOGO_TAG_FLAGS: u32 = 0x100;
pub const R630JX_4B7B40_LOGO_PREFIX: u32 = 0x0059_89C3;
pub const R630JX_4B7B40_GATE: u32 = 0x0074_1BAC;
pub const R630JX_4B7B40_ID_OUT: u32 = 0x0074_1BC4;
pub const R630JX_4B7B40_SHIFT_OUT: u32 = 0x0074_1BC8;
pub const R630JX_4B7B40_TABLE: u32 = 0x005B_9314;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R630Jx4B7State {
    pub present: bool,
    pub has_state: bool,
    pub flag: u8,
    pub logo_handle: u32,
    pub pending_a: u32,
    pub pending_b: u32,
    pub cur_a: u32,
    pub cur_a2: u32,
    pub cur_b: u32,
    pub cur_c: u32,
    pub logo_id: u32,
    pub logo_shift: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jx4B7Event {
    LookupLogo(u32),
    StoreLogo { id: u32, shift: u32 },
    Call5348B0 { handle: u32, data: u32, flags: u32 },
    FreeA(u32),
    FreeB(u32),
    FreeC(u32),
}

fn r630jx_4b7b40_model(
    s: &mut R630Jx4B7State,
    logo_gate: u32,
    lookup_ok: bool,
    lookup_word: u32,
    events: &mut Vec<R630Jx4B7Event>,
) -> u32 {
    if !s.present || !s.has_state {
        return 0;
    }
    s.flag = 0;
    if s.logo_handle != 0 && logo_gate != 0 {
        events.push(R630Jx4B7Event::LookupLogo(s.logo_handle));
        if lookup_ok {
            let low = lookup_word & R630JX_4B7B40_LOGO_LOW_MASK;
            let high = (lookup_word >> R630JX_4B7B40_LOGO_HIGH_SHIFT) & R630JX_4B7B40_LOGO_LOW_MASK;
            s.logo_id = low;
            s.logo_shift = high;
            events.push(R630Jx4B7Event::StoreLogo {
                id: low,
                shift: high,
            });
            events.push(R630Jx4B7Event::Call5348B0 {
                handle: logo_gate,
                data: lookup_word,
                flags: R630JX_4B7B40_LOGO_TAG_FLAGS,
            });
            s.flag = 1;
        }
    }
    if s.pending_a != 0 && s.pending_b != 0 {
        if s.cur_a != 0 {
            events.push(R630Jx4B7Event::FreeA(s.cur_a));
            s.cur_a = 0;
            s.cur_a2 = 0;
        }
        if s.cur_b != 0 {
            events.push(R630Jx4B7Event::FreeB(s.cur_b));
            s.cur_b = 0;
        }
        if s.cur_c != 0 {
            events.push(R630Jx4B7Event::FreeC(s.cur_c));
            s.cur_c = 0;
        }
        s.cur_a = s.pending_a;
        s.cur_c = s.pending_b;
        s.pending_a = 0;
        s.pending_b = 0;
        return 1;
    }
    0
}

// ---- sub_5259B0 ---------------------------------------------------------------

pub const R630JX_5259B0_BASE: [u32; 3] = [0x20, 0x30, 0x28];
pub const R630JX_5259B0_SPAN: [u32; 3] = [8, 7, 1];
pub const R630JX_5259B0_MAX_FRAME: i32 = 127;
pub const R630JX_5259B0_FULL: i32 = 5625;
pub const R630JX_5259B0_SPECIAL: [u32; 3] = [0x30, 0x32, 0x36];
pub const R630JX_5259B0_SPECIAL_TO: u32 = 0x31;
pub const R630JX_5259B0_REMAP_ZERO: u32 = 0x3FFF;
pub const R630JX_5259B0_REMAP_OTHER: u32 = 0xC000;
pub const R630JX_5259B0_TINT_FLAG: u32 = 0x40;
pub const R630JX_5259B0_BASE48: u32 = 0x30;
pub const R630JX_5259B0_87EE5C: u32 = 0x0087_EE5C;
pub const R630JX_5259B0_87EE60: u32 = 0x0087_EE60;

#[derive(Clone, Copy, Debug)]
pub struct R630Jx52State {
    pub blocked: bool,
    pub special: bool,
    pub remap: bool,
    pub last: u32,
    pub regen_5c: bool,
    pub regen_60: bool,
    pub regen_44: u32,
    pub regen_48: u32,
    pub tint_base: u32,
    pub frame: [i32; 8],
    pub tint: [u32; 8],
    pub active: [u32; 8],
    pub base48: [u32; 8],
    pub flag_87ee7c: u32,
}

impl Default for R630Jx52State {
    fn default() -> Self {
        R630Jx52State {
            blocked: false,
            special: false,
            remap: false,
            last: u32::MAX,
            regen_5c: false,
            regen_60: false,
            regen_44: 0,
            regen_48: 0,
            tint_base: u32::MAX,
            frame: [0; 8],
            tint: [0; 8],
            active: [0; 8],
            base48: [0; 8],
            flag_87ee7c: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jx52Event {
    StoreFrame {
        idx: u32,
        frame: i32,
    },
    Sample {
        base: u32,
        span: u32,
        code: u32,
    },
    SpecialRemap(u32),
    Resample {
        code: u32,
    },
    Regen {
        which: u32,
        handle: u32,
    },
    TintCall {
        base: u32,
        code: u32,
        frame: i32,
        extra: u32,
        remap: u32,
    },
    TintStored {
        idx: u32,
        value: u32,
    },
}

fn r630jx_5259b0_model(
    idx: usize,
    a2: u32,
    a3: i32,
    rng: &mut impl FnMut() -> u32,
    s: &mut R630Jx52State,
    tint_return: u32,
    events: &mut Vec<R630Jx52Event>,
) -> u32 {
    if s.blocked {
        return a2;
    }
    let slot = match a2 {
        1 => 1,
        2 => 2,
        _ => 0,
    };
    let base = R630JX_5259B0_BASE[slot];
    let span = R630JX_5259B0_SPAN[slot];
    let frame = R630JX_5259B0_MAX_FRAME * (R630JX_5259B0_FULL - a3) / R630JX_5259B0_FULL;
    s.frame[idx] = frame;
    events.push(R630Jx52Event::StoreFrame {
        idx: idx as u32,
        frame,
    });
    let mut code = rng() % span + base;
    events.push(R630Jx52Event::Sample { base, span, code });
    if s.special && R630JX_5259B0_SPECIAL.contains(&code) {
        code = R630JX_5259B0_SPECIAL_TO;
        events.push(R630Jx52Event::SpecialRemap(code));
    }
    let mut resolved = false;
    while !resolved && span != 1 {
        if code == s.last {
            code = rng() % span + base;
            events.push(R630Jx52Event::Resample { code });
        } else {
            resolved = true;
        }
    }
    let remap = if s.remap {
        if idx == 0 {
            R630JX_5259B0_REMAP_ZERO
        } else {
            R630JX_5259B0_REMAP_OTHER
        }
    } else {
        0
    };
    s.active[idx] = 1;
    if s.regen_5c && idx == 0 {
        events.push(R630Jx52Event::Regen {
            which: R630JX_5259B0_87EE5C,
            handle: s.regen_44,
        });
    }
    if s.regen_60 && idx == 0 {
        events.push(R630Jx52Event::Regen {
            which: R630JX_5259B0_87EE60,
            handle: s.regen_48,
        });
    }
    s.flag_87ee7c = 1;
    events.push(R630Jx52Event::TintCall {
        base: s.tint_base,
        code,
        frame,
        extra: R630JX_5259B0_TINT_FLAG,
        remap,
    });
    s.tint[idx] = tint_return;
    events.push(R630Jx52Event::TintStored {
        idx: idx as u32,
        value: tint_return,
    });
    if base == R630JX_5259B0_BASE48 {
        s.base48[idx] = 1;
    }
    s.last = code;
    code
}

// ---- sub_40A9A0 ---------------------------------------------------------------

pub const R630JX_40A9A0_PTR_OFF: u32 = 0x1A8;
pub const R630JX_40A9A0_FLAGS_OFF: u32 = 0x1F8;
pub const R630JX_40A9A0_VALUE_OFF: u32 = 0x1AC;
pub const R630JX_40A9A0_SUM_OFF: u32 = 0x568;
pub const R630JX_40A9A0_STORE_OFF: u32 = 0x5E8;
pub const R630JX_40A9A0_GATE_D4: u32 = 0x007C_4CD4;
pub const R630JX_40A9A0_SCALE_SUM: u32 = 0x3E80_0000; // 0.25
pub const R630JX_40A9A0_SCALE_HALF: u32 = 0x3F00_0000; // 0.5
pub const R630JX_40A9A0_THRESHOLD: u32 = 0x4000_0000;
pub const R630JX_40A9A0_TIME_BASE: u32 = 0x0085_3B5C;
pub const R630JX_40A9A0_FACTORS: [u32; 4] = [20, 16, 5, 14];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jx40Event {
    Call403AF0,
    Call40A560,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct R630Jx40In {
    pub p: u32,
    pub p_byte6: bool,
    pub p_flags: u32,
    pub flags: u32,
    pub value_bits: u32,
    pub sum_f: f32,
    pub gate_d4: u32,
    pub time_base: u32,
    pub a1: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jx40Out {
    pub ret: u32,
    pub stored: Option<u32>,
    pub events: Vec<R630Jx40Event>,
}

fn r630jx_40a9a0_model(inp: &R630Jx40In) -> R630Jx40Out {
    let mut out = R630Jx40Out {
        ret: inp.p,
        stored: None,
        events: Vec::new(),
    };
    if inp.p == 0 || !inp.p_byte6 {
        return out;
    }
    if (inp.p_flags & 1) != 0 && (inp.flags & 0x20) != 0 && inp.value_bits > R630JX_40A9A0_THRESHOLD
    {
        out.events.push(R630Jx40Event::Call403AF0);
    }
    out.events.push(R630Jx40Event::Call40A560);
    out.ret = inp.a1;
    if (inp.flags & 2) == 0 {
        return out;
    }
    let v7 = if inp.gate_d4 != 0 && inp.gate_d4 != 2 {
        0.0f32
    } else {
        inp.sum_f * f32::from_bits(R630JX_40A9A0_SCALE_SUM)
    };
    let v6 =
        (v7 * f32::from_bits(R630JX_40A9A0_SCALE_HALF) + 1.0f32) * f32::from_bits(inp.value_bits);
    // The retail code converts with a bare x87 `fistp` and does not touch the
    // control word here, so the default round-to-nearest mode applies.
    let t = (v6 * f32::from_bits(R630JX_40A9A0_SCALE_HALF)).round_ties_even() as i32;
    let factor = if (inp.p_flags & 0x20) != 0 && (inp.p_flags & 4) != 0 {
        R630JX_40A9A0_FACTORS[0] as i32
    } else if (inp.p_flags & 4) != 0 {
        R630JX_40A9A0_FACTORS[1] as i32
    } else if (inp.flags & 0x20) != 0 {
        R630JX_40A9A0_FACTORS[2] as i32
    } else {
        R630JX_40A9A0_FACTORS[3] as i32
    };
    let v = inp.time_base.wrapping_add((factor.wrapping_mul(t)) as u32);
    out.stored = Some(v);
    out.ret = v;
    out
}

// ---- sub_4D51C0 ---------------------------------------------------------------

pub const R630JX_4D51C0_FIRST: f32 = 2.0;
pub const R630JX_4D51C0_FOLD: f32 = 2.0;
pub const R630JX_4D51C0_FLOOR: f32 = 0.25;
pub const R630JX_4D51C0_GROW: f32 = 1.5;
pub const R630JX_4D51C0_SCALE: f32 = 255.0;
pub const R630JX_4D51C0_FLAG_GATE: u32 = 0x0082_87C0;
pub const R630JX_4D51C0_VERTEX_BASE: u32 = 0x005B_B37C;
pub const R630JX_4D51C0_VERTEX_STRIDE: u32 = 0x20;
pub const R630JX_4D51C0_COLOR_OFF: u32 = 0x10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R630Jx4D51Out {
    pub alpha: u32,
    pub color: u32,
    pub half_w: f32,
    pub half_h: f32,
    pub vx: [f32; 4],
    pub vy: [f32; 4],
    pub vc: [u32; 4],
    pub fade: f32,
    pub gain: f32,
    pub called_469840: bool,
}

fn r630jx_4d51c0_model(
    a1: i32,
    cx: f32,
    cy: f32,
    hw: f32,
    hh: f32,
    a6: i32,
    a7: i32,
    a8: u32,
    g8287c0: u32,
) -> R630Jx4D51Out {
    let phase = (a7.wrapping_add(a1) % a6) as f32 / a6 as f32;
    let mut t = phase * R630JX_4D51C0_FIRST;
    if t > 1.0f32 {
        t = R630JX_4D51C0_FOLD - t;
    }
    let fade = 1.0f32 - t;
    let gain = if R630JX_4D51C0_FLOOR < fade {
        fade
    } else {
        R630JX_4D51C0_FLOOR
    };
    let s = gain * R630JX_4D51C0_GROW;
    let alpha_raw = ((1.0f32 - t) * R630JX_4D51C0_SCALE) as i32;
    let alpha = alpha_raw.clamp(0, 255) as u32;
    let color = (alpha << 24) | (a8 & 0x00FF_FFFF);
    let sx = hw * s;
    let sy = hh * s;
    let vx = [cx - sx, cx + sx, cx + sx, cx - sx];
    let vy = [cy - sy, cy - sy, cy + sy, cy + sy];
    R630Jx4D51Out {
        alpha,
        color,
        half_w: sx,
        half_h: sy,
        vx,
        vy,
        vc: [color; 4],
        fade,
        gain,
        called_469840: (g8287c0 & 1) != 0,
    }
}

// ---- sub_53E370 ---------------------------------------------------------------

pub const R630JX_53E370_BUF_NAME: u32 = 0x005A_995D;
pub const R630JX_53E370_BUF_SIZE: u32 = 0x0004_0000;
pub const R630JX_53E370_ALIGN: u32 = 0x10;
pub const R630JX_53E370_TABLE: u32 = 0x008B_11E8;
pub const R630JX_53E370_TABLE_FIRST: u32 = 0x0000_10A9;
pub const R630JX_53E370_TABLE_STRIDE: u32 = 1;
pub const R630JX_53E370_STEP_X: u32 = 0x20;
pub const R630JX_53E370_STEP_Y: u32 = 0x1E;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jx53EEvent {
    AllocShared {
        name: u32,
        size: u32,
        align: u32,
    },
    AllocImage {
        arg_eax: u32,
        arg_edx: u32,
        arg_ecx: u32,
        arg_ebx: u32,
    },
    Lock,
    SetView([u32; 4]),
    Unlock,
    ClearTarget(u32),
    Blit {
        row: u32,
        col: u32,
        x: u32,
        y: u32,
    },
    Draw {
        table_index: u32,
        table_word: u32,
    },
    FreeShared,
    Finish,
}

fn r630jx_53e370_model(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    view: [u32; 4],
    target: u32,
    mut table_word: impl FnMut(u32) -> u32,
    events: &mut Vec<R630Jx53EEvent>,
) {
    events.push(R630Jx53EEvent::AllocShared {
        name: R630JX_53E370_BUF_NAME,
        size: R630JX_53E370_BUF_SIZE,
        align: R630JX_53E370_ALIGN,
    });
    events.push(R630Jx53EEvent::AllocImage {
        arg_eax: 96u32.wrapping_mul(a4),
        arg_edx: 90u32.wrapping_mul(a3).wrapping_add(2),
        arg_ecx: 16,
        arg_ebx: 16,
    });
    events.push(R630Jx53EEvent::Lock);
    events.push(R630Jx53EEvent::SetView(view));
    events.push(R630Jx53EEvent::Unlock);
    events.push(R630Jx53EEvent::ClearTarget(target));
    for i in 0..3u32.wrapping_mul(a3) {
        for j in 0..3u32.wrapping_mul(a4) {
            let index = 36u32
                .wrapping_mul(a2)
                .wrapping_add(12u32.wrapping_mul(i))
                .wrapping_add(3u32.wrapping_mul(a1))
                .wrapping_add(j);
            events.push(R630Jx53EEvent::Blit {
                row: i,
                col: j,
                x: R630JX_53E370_STEP_X.wrapping_mul(j),
                y: R630JX_53E370_STEP_Y.wrapping_mul(i),
            });
            events.push(R630Jx53EEvent::Draw {
                table_index: index,
                table_word: table_word(index),
            });
        }
    }
    events.push(R630Jx53EEvent::FreeShared);
    events.push(R630Jx53EEvent::Finish);
}

// ---- sub_443FE0 ---------------------------------------------------------------

pub const R630JX_443FE0_SEL_A: u32 = 0x007C_4B40;
pub const R630JX_443FE0_SEL_B: u32 = 0x007C_4B94;
pub const R630JX_443FE0_DESC_A: u32 = 0x008B_0068;
pub const R630JX_443FE0_DESC_B: u32 = 0x008B_0770;
pub const R630JX_443FE0_TABLE_BASE: u32 = 0x008A_F960;
pub const R630JX_443FE0_SEL_WORD_A: u32 = 0x0000_000A;
pub const R630JX_443FE0_SEL_WORD_B: u32 = 0x0000_0000;
pub const R630JX_443FE0_SWITCH: [u32; 5] = [
    0x0044_40D5,
    0x0044_400F,
    0x0044_4078,
    0x0044_40A0,
    0x0044_40CD,
];
pub const R630JX_443FE0_POST: [u32; 4] = [0x0044_4161, 0x0044_4161, 0x0044_4161, 0x0044_417F];
pub const R630JX_443FE0_DELAY_BITS: u32 = 0x3F19_999A; // 0.6f

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R630Jx443State {
    pub cur: u32,
    pub req: u32,
    pub sel: u32,
    pub arg: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jx443Event {
    Call53DCD0 { desc: u32, sel: u32 },
    Call442E50 { sel: u32, word: u32 },
    Call49DD00,
    Call443E20 { a1: u32, state: u32 },
}

fn r630jx_443fe0_sel_word(sel: u32) -> u32 {
    if sel == R630JX_443FE0_SEL_A {
        R630JX_443FE0_SEL_WORD_A
    } else if sel == R630JX_443FE0_SEL_B {
        R630JX_443FE0_SEL_WORD_B
    } else {
        0
    }
}

fn r630jx_443fe0_model(
    s: &mut R630Jx443State,
    a1: u32,
    delay_gate: u32,
    events: &mut Vec<R630Jx443Event>,
) -> u32 {
    s.arg = a1;
    let mut v3 = 0u32;
    match s.cur {
        1 => {
            s.sel = R630JX_443FE0_SEL_A;
            events.push(R630Jx443Event::Call53DCD0 {
                desc: R630JX_443FE0_DESC_A,
                sel: s.sel,
            });
            s.req = 1;
        }
        2 => {
            s.sel = R630JX_443FE0_SEL_B;
            events.push(R630Jx443Event::Call53DCD0 {
                desc: R630JX_443FE0_DESC_B,
                sel: s.sel,
            });
            s.req = 2;
        }
        3 => {
            s.sel = R630JX_443FE0_SEL_A;
            events.push(R630Jx443Event::Call53DCD0 {
                desc: R630JX_443FE0_DESC_A,
                sel: s.sel,
            });
            s.req = 3;
        }
        4 => {}
        _ => match s.req {
            2 => {
                s.sel = R630JX_443FE0_SEL_B;
                events.push(R630Jx443Event::Call53DCD0 {
                    desc: R630JX_443FE0_DESC_B,
                    sel: s.sel,
                });
                s.cur = s.req;
            }
            3 => {
                s.sel = R630JX_443FE0_SEL_A;
                events.push(R630Jx443Event::Call53DCD0 {
                    desc: R630JX_443FE0_DESC_A,
                    sel: s.sel,
                });
                s.cur = s.req;
            }
            1 => {
                s.sel = R630JX_443FE0_SEL_A;
                events.push(R630Jx443Event::Call53DCD0 {
                    desc: R630JX_443FE0_DESC_A,
                    sel: s.sel,
                });
                s.cur = s.req;
            }
            _ => v3 = 1,
        },
    }
    if v3 != 0 {
        return v3;
    }
    events.push(R630Jx443Event::Call442E50 {
        sel: s.sel,
        word: r630jx_443fe0_sel_word(s.sel),
    });
    if delay_gate != 0 {
        events.push(R630Jx443Event::Call49DD00);
    }
    match s.cur {
        1 | 2 | 3 => {
            events.push(R630Jx443Event::Call443E20 { a1, state: s.cur });
            0
        }
        4 => v3,
        _ => 1,
    }
}

// ---- sub_4A6DE0 ---------------------------------------------------------------

pub const R630JX_4A6DE0_PTR_OFF: u32 = 0x74;
pub const R630JX_4A6DE0_STR_OFF: u32 = 0x5A;
pub const R630JX_4A6DE0_COLOR_MASK: u32 = 0x00FF_FFFF;
pub const R630JX_4A6DE0_ROW_ID: u32 = 0x235;
pub const R630JX_4A6DE0_FMT: u32 = 0x0059_7FFA;
pub const R630JX_4A6DE0_GATE: u32 = 0x0082_5D84;
pub const R630JX_4A6DE0_Y_STEP: u32 = 19;
pub const R630JX_4A6DE0_RECT_BYTES: u32 = 19;
pub const R630JX_4A6DE0_C1: u32 = 0xFF1A_7C6B;
pub const R630JX_4A6DE0_C2: u32 = 0xFF0B_5BC8;
pub const R630JX_4A6DE0_C2_LIT: u32 = 0x660B_5BC8;
pub const R630JX_4A6DE0_C3: u32 = 0xFF7B_8AB5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jx4ASource {
    Sprintf(u32),
    DynId(u32),
    Row(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jx4AOut {
    pub color: Option<u32>,
    pub y: u32,
    pub text_color: u32,
    pub sprintf_called: bool,
    pub source: Option<R630Jx4ASource>,
    pub rect: bool,
}

fn r630jx_4a6de0_model(
    a6: u32,
    a5: u32,
    g490430: bool,
    g825d84: u32,
    same_row: bool,
    y0: u32,
    probe: [u8; 3],
) -> R630Jx4AOut {
    let mut out = R630Jx4AOut {
        color: None,
        y: y0,
        text_color: 0,
        sprintf_called: false,
        source: None,
        rect: false,
    };
    if a6 != 0 {
        let color =
            0xFF00_0000 | ((probe[0] as u32) << 16) | ((probe[1] as u32) << 8) | (probe[2] as u32);
        out.color = Some(color);
        out.y = y0.wrapping_add(R630JX_4A6DE0_Y_STEP);
        out.rect = true;
    }
    let v17 = if a6 != 0 {
        if a5 != 0 {
            0xFFFF_FFFF
        } else {
            R630JX_4A6DE0_C1
        }
    } else if g490430 {
        R630JX_4A6DE0_C2_LIT
    } else {
        R630JX_4A6DE0_C2
    };
    out.text_color = v17;
    if g825d84 != 0 {
        return out;
    }
    if same_row {
        if a6 != 0 {
            out.sprintf_called = true;
            out.source = Some(R630Jx4ASource::Sprintf(a6));
        } else {
            out.source = Some(R630Jx4ASource::DynId(R630JX_4A6DE0_ROW_ID));
        }
    } else {
        out.source = Some(R630Jx4ASource::Row(0));
    }
    out
}

// ---- sub_50FC70 ---------------------------------------------------------------

pub const R630JX_50FC70_LIST: u32 = 0x0066_1A88;
pub const R630JX_50FC70_ORDER: u32 = 0x0082_8F88;
pub const R630JX_50FC70_RESULT_OFF: u32 = 0x904;
pub const R630JX_50FC70_INPUT_OFF: u32 = 0x908;
pub const R630JX_50FC70_ALIVE_OFF: u32 = 0x4;
pub const R630JX_50FC70_FLAGS_OFF: u32 = 0x1F8;
pub const R630JX_50FC70_A14_OFF: u32 = 0xA14;
pub const R630JX_50FC70_930_OFF: u32 = 0x930;
pub const R630JX_50FC70_934_OFF: u32 = 0x934;
pub const R630JX_50FC70_GATE_C3C00: u32 = 0x007C_3C00;
pub const R630JX_50FC70_IDX_7C4D24: u32 = 0x007C_4D24;
pub const R630JX_50FC70_COUNT_681DD8: u32 = 0x0068_1DD8;
pub const R630JX_50FC70_LIST_681DD4: u32 = 0x0068_1DD4;
pub const R630JX_50FC70_COUNT_86FA88: u32 = 0x0086_FA88;
pub const R630JX_50FC70_LIST_86FA60: u32 = 0x0086_FA60;
pub const R630JX_50FC70_TIME_OUT: u32 = 0x0082_8F58;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R630Jx50Ent {
    pub alive: bool,
    pub result: i32,
    pub flags: u32,
    pub a14: u32,
    pub a930: u32,
    pub a934: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jx50Event {
    Eval { idx: usize },
    Qsort { count: usize },
    Call50CC00 { idx: usize },
    Call50ED00 { idx: usize },
    Call50CE40 { index_word: u32 },
    Call526DC0,
    Call4309A0,
    Call50F3C0 { ptr: u32 },
    Call50F4F0 { ptr: u32 },
}

fn r630jx_50fc70_model(
    ents: &mut [R630Jx50Ent],
    count: usize,
    results: &[i32],
    g7c3c00: u32,
    g7c4d24: u32,
    extra_a: &[u32],
    extra_b: &[u32],
    time: u32,
    events: &mut Vec<R630Jx50Event>,
) -> u32 {
    for i in 0..count {
        ents[i].result = 0;
        if ents[i].alive {
            ents[i].result = results[i];
            events.push(R630Jx50Event::Eval { idx: i });
        }
    }
    events.push(R630Jx50Event::Qsort { count });
    for i in 0..count {
        if ents[i].alive && ents[i].result > -1 {
            if (ents[i].flags & 0x20) == 0
                && ents[i].a14 != 0
                && ents[i].a930 != 0
                && ents[i].a934 != 0
            {
                events.push(R630Jx50Event::Call50CC00 { idx: i });
            }
            events.push(R630Jx50Event::Call50ED00 { idx: i });
        }
    }
    if g7c3c00 == 1 {
        events.push(R630Jx50Event::Call50CE40 {
            index_word: g7c4d24,
        });
    }
    events.push(R630Jx50Event::Call526DC0);
    events.push(R630Jx50Event::Call4309A0);
    for &ptr in extra_a {
        events.push(R630Jx50Event::Call50F3C0 { ptr });
    }
    for &ptr in extra_b {
        events.push(R630Jx50Event::Call50F4F0 { ptr });
    }
    time
}

// ---- sub_5032B0 ---------------------------------------------------------------

pub const R630JX_5032B0_SRC_A: u32 = 0x005B_E344;
pub const R630JX_5032B0_SRC_B: u32 = 0x005B_DEE0;
pub const R630JX_5032B0_COPY_BYTES: u32 = 1124;
pub const R630JX_5032B0_STRIDE: u32 = 20;
pub const R630JX_5032B0_TABLE: u32 = 0x005B_D414;
pub const R630JX_5032B0_SCALES_EA: u32 = 0x005B_D3FC;
pub const R630JX_5032B0_SCALES: [u32; 6] = [4, 1, 2, 4, 4, 4];
pub const R630JX_5032B0_ENTRIES: usize = 81;
pub const R630JX_5032B0_RETURN: u32 = 405;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jx5032Entry {
    pub ptr: u32,
    pub flag4: u16,
    pub off: u16,
    pub f20: u32,
    pub flag16: u16,
}

pub const R630JX_5032B0_TABLE_DATA: [R630Jx5032Entry; 81] = [
    R630Jx5032Entry {
        ptr: 0x0059BEC7,
        flag4: 0,
        off: 0x0000,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BED5,
        flag4: 1,
        off: 0x0004,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BEE8,
        flag4: 2,
        off: 0x0008,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BEF2,
        flag4: 3,
        off: 0x000C,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BF26,
        flag4: 75,
        off: 0x0010,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BF51,
        flag4: 4,
        off: 0x0014,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BF6A,
        flag4: 5,
        off: 0x0018,
        f20: 0x00080000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BF85,
        flag4: 6,
        off: 0x0038,
        f20: 0x00080000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BFA0,
        flag4: 7,
        off: 0x0098,
        f20: 0x00080004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BFBF,
        flag4: 76,
        off: 0x00B8,
        f20: 0x00080004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BFE7,
        flag4: 8,
        off: 0x0058,
        f20: 0x00080004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059BFFC,
        flag4: 77,
        off: 0x0078,
        f20: 0x00080004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C01B,
        flag4: 9,
        off: 0x00D8,
        f20: 0x00080004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C034,
        flag4: 78,
        off: 0x00F8,
        f20: 0x00080004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C057,
        flag4: 10,
        off: 0x0118,
        f20: 0x00150004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C084,
        flag4: 11,
        off: 0x016C,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C08F,
        flag4: 79,
        off: 0x0170,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C0A4,
        flag4: 12,
        off: 0x0174,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C0B7,
        flag4: 13,
        off: 0x0178,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C0CD,
        flag4: 14,
        off: 0x017C,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C0EB,
        flag4: 15,
        off: 0x0180,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C0FF,
        flag4: 16,
        off: 0x0184,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C111,
        flag4: 17,
        off: 0x0188,
        f20: 0x00010001,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C12C,
        flag4: 18,
        off: 0x018C,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C149,
        flag4: 19,
        off: 0x0190,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C160,
        flag4: 20,
        off: 0x0194,
        f20: 0x00080001,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C175,
        flag4: 21,
        off: 0x019C,
        f20: 0x00080001,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C18A,
        flag4: 22,
        off: 0x01A4,
        f20: 0x00080004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C1A1,
        flag4: 23,
        off: 0x01C4,
        f20: 0x00080004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C1B8,
        flag4: 24,
        off: 0x01E4,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C1C3,
        flag4: 25,
        off: 0x01E8,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C1D3,
        flag4: 26,
        off: 0x01EC,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C1EC,
        flag4: 27,
        off: 0x01F0,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C20A,
        flag4: 28,
        off: 0x01F4,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C217,
        flag4: 29,
        off: 0x01F8,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C225,
        flag4: 30,
        off: 0x01FC,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C24A,
        flag4: 80,
        off: 0x0200,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C25E,
        flag4: 31,
        off: 0x0204,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C27F,
        flag4: 32,
        off: 0x0208,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C28E,
        flag4: 33,
        off: 0x020C,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C2A0,
        flag4: 34,
        off: 0x0210,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C2B6,
        flag4: 35,
        off: 0x0214,
        f20: 0x00030000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C2C7,
        flag4: 36,
        off: 0x0220,
        f20: 0x00030000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C2D7,
        flag4: 37,
        off: 0x022C,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C2E1,
        flag4: 38,
        off: 0x0230,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C2F2,
        flag4: 39,
        off: 0x0234,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C304,
        flag4: 40,
        off: 0x0238,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C317,
        flag4: 41,
        off: 0x023C,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C32F,
        flag4: 42,
        off: 0x0240,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C33B,
        flag4: 43,
        off: 0x0244,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C377,
        flag4: 44,
        off: 0x0248,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C3B4,
        flag4: 45,
        off: 0x024C,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C3C6,
        flag4: 46,
        off: 0x0250,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C3DC,
        flag4: 47,
        off: 0x0254,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C3F2,
        flag4: 48,
        off: 0x0258,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C411,
        flag4: 49,
        off: 0x025C,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C425,
        flag4: 50,
        off: 0x0260,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C438,
        flag4: 51,
        off: 0x0264,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C44A,
        flag4: 52,
        off: 0x0268,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C465,
        flag4: 53,
        off: 0x026C,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C47F,
        flag4: 54,
        off: 0x0270,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C49B,
        flag4: 55,
        off: 0x0274,
        f20: 0x00010000,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C4AB,
        flag4: 56,
        off: 0x0278,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C4B6,
        flag4: 57,
        off: 0x027C,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C4C2,
        flag4: 58,
        off: 0x0280,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C4D0,
        flag4: 59,
        off: 0x0284,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C4E2,
        flag4: 60,
        off: 0x0288,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C4F0,
        flag4: 61,
        off: 0x028C,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C4FE,
        flag4: 62,
        off: 0x0290,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C50D,
        flag4: 63,
        off: 0x0294,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C51D,
        flag4: 64,
        off: 0x0298,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C532,
        flag4: 65,
        off: 0x029C,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C53E,
        flag4: 66,
        off: 0x02A0,
        f20: 0x00010004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C54A,
        flag4: 67,
        off: 0x02A4,
        f20: 0x000E0004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C56D,
        flag4: 68,
        off: 0x02DC,
        f20: 0x000E0004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C590,
        flag4: 69,
        off: 0x0314,
        f20: 0x000E0004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C5B3,
        flag4: 70,
        off: 0x034C,
        f20: 0x000E0004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C5D6,
        flag4: 71,
        off: 0x0384,
        f20: 0x000E0004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C5F9,
        flag4: 72,
        off: 0x03BC,
        f20: 0x000E0004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C61C,
        flag4: 73,
        off: 0x03F4,
        f20: 0x000E0004,
        flag16: 1,
    },
    R630Jx5032Entry {
        ptr: 0x0059C63F,
        flag4: 74,
        off: 0x042C,
        f20: 0x000E0004,
        flag16: 1,
    },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jx5032Out {
    pub ret: u32,
    pub out: [u8; 1124],
    pub copies: Vec<(u16, u32)>,
}

fn r630jx_5032b0_model(
    result: u32,
    a2: u32,
    entries: &[R630Jx5032Entry],
    scales: &[u32; 6],
    src_a: &[u8; 1124],
    src_b: &[u8; 1124],
) -> R630Jx5032Out {
    let mut out = [0u8; 1124];
    let mut copies = Vec::new();
    if result == 0 {
        return R630Jx5032Out {
            ret: 0,
            out,
            copies,
        };
    }
    if a2 != 0 {
        out.copy_from_slice(src_a);
        return R630Jx5032Out {
            ret: R630JX_5032B0_COPY_BYTES,
            out,
            copies,
        };
    }
    let mut i = 0usize;
    let mut ret;
    loop {
        if i >= entries.len() {
            ret = 5u32.wrapping_mul(i as u32);
            break;
        }
        let e = entries[i];
        if e.ptr == 0 {
            ret = 5u32.wrapping_mul(i as u32);
            break;
        }
        if e.flag16 == 0 {
            let idx = (e.f20 & 0xFFFF) as usize;
            let scale = scales[idx] as usize;
            let size = (e.f20 >> 16) as usize * scale;
            let off = e.off as usize;
            out[off..off + size].copy_from_slice(&src_a[off..off + size]);
            copies.push((e.off, size as u32));
            if e.flag4 == 1 {
                out[off..off + size].copy_from_slice(&src_b[off..off + size]);
                copies.push((e.off, size as u32));
            }
        }
        i += 1;
    }
    R630Jx5032Out { ret, out, copies }
}

// ---- sub_53A7B0 ---------------------------------------------------------------

pub const R630JX_53A7B0_MODE_GLOBAL: u32 = 0x0082_651C;
pub const R630JX_53A7B0_WORD_GLOBAL: u32 = 0x0082_650C;
pub const R630JX_53A7B0_IDX_PTR: u32 = 0x008A_F08C;
pub const R630JX_53A7B0_ENTRY_BASE: u32 = 0x008A_F090;
pub const R630JX_53A7B0_ENTRY_STRIDE: u32 = 288;
pub const R630JX_53A7B0_BIAS_BASE: u32 = 0x008A_F1A0;
pub const R630JX_53A7B0_BIAS_STRIDE: u32 = 72;
pub const R630JX_53A7B0_ECA_ARGS: [u32; 6] = [
    0x008A_F3F0,
    0x008A_F3F4,
    0x008A_F3F8,
    0x008A_F3FC,
    0x008A_F400,
    0x008A_F404,
];
pub const R630JX_53A7B0_53C: u32 = 0x008A_F53C;
pub const R630JX_53A7B0_54C: u32 = 0x008A_F54C;
pub const R630JX_53A7B0_WORDS: u32 = 0x005C_33CC;
pub const R630JX_53A7B0_53D190_ARG: u32 = 0x0085_2E98;
pub const R630JX_53A7B0_515890_ARG: u32 = 0x0085_3228;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jx53AEvent {
    Call53A960,
    Call4EA310 { eax: u32, entry: u32 },
    Call53D190 { arg: u32 },
    Call515880,
    Call515890 { arg: u32 },
    Call516DC0,
    Call516F30,
    Call53BD70,
    Call53BC60 { value: i32 },
    Call53A9F0 { a1: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jx53AState {
    pub idx: u32,
    pub mode: u32,
    pub word_82650c: u16,
    pub word_cc: [u16; 3],
    pub dword_8af53c: i32,
    pub dword_8af54c: u32,
}

impl Default for R630Jx53AState {
    fn default() -> Self {
        R630Jx53AState {
            idx: 0,
            mode: 0,
            word_82650c: 1,
            word_cc: [1, 1, 1],
            dword_8af53c: 0,
            dword_8af54c: 0,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn r630jx_53a7b0_model(
    s: &mut R630Jx53AState,
    a1: u32,
    entry: u32,
    bias: i32,
    in2: bool,
    in3: bool,
    in4: bool,
    d3060: bool,
    has_515880: bool,
    eca_ret: bool,
    bd_ret: i32,
    events: &mut Vec<R630Jx53AEvent>,
) -> i32 {
    events.push(R630Jx53AEvent::Call53A960);
    if s.mode == 2 {
        if in2 && d3060 {
            events.push(R630Jx53AEvent::Call53D190 {
                arg: R630JX_53A7B0_53D190_ARG,
            });
        }
        if in4 {
            if s.word_82650c != 0 {
                events.push(R630Jx53AEvent::Call516F30);
            } else {
                events.push(R630Jx53AEvent::Call515880);
                if has_515880 {
                    events.push(R630Jx53AEvent::Call515890 {
                        arg: R630JX_53A7B0_515890_ARG,
                    });
                }
                events.push(R630Jx53AEvent::Call516DC0);
            }
        }
    } else {
        events.push(R630Jx53AEvent::Call4EA310 { eax: 1, entry });
    }
    s.dword_8af53c = -1;
    if eca_ret {
        events.push(R630Jx53AEvent::Call53BD70);
        if bd_ret == -1 {
            s.dword_8af54c = 0;
        } else {
            let v = bias.wrapping_add(bd_ret);
            s.dword_8af53c = v;
            events.push(R630Jx53AEvent::Call53BC60 { value: v });
        }
    }
    events.push(R630Jx53AEvent::Call53A9F0 { a1 });
    if s.mode == 2 {
        s.word_cc = [0; 3];
        s.word_cc[1] = in2 as u16;
        s.word_cc[2] = in3 as u16;
        s.word_cc[0] = in4 as u16;
        if s.word_cc[s.idx as usize] == 0 {
            s.idx = if s.word_cc[2] != 0 { 2 } else { 1 };
        }
    }
    0
}

// ---- sub_576F60 ---------------------------------------------------------------

pub const R630JX_576F60_MARKER: u8 = 0xFE;
pub const R630JX_576F60_HEADER: u32 = 6;
pub const R630JX_576F60_TYPE_LIMIT: u8 = 0x7F;
pub const R630JX_576F60_TYPE_FC: u8 = 0xFC;
pub const R630JX_576F60_TYPE_FF: u8 = 0xFF;
pub const R630JX_576F60_GATE_OFF: u32 = 0x1F;
pub const R630JX_576F60_LIMIT_OFF: u32 = 0x0C;
pub const R630JX_576F60_DWORD40_OFF: u32 = 0x28;
pub const R630JX_576F60_BYTE18_OFF: u32 = 0x12;
pub const R630JX_576F60_BYTE19_OFF: u32 = 0x13;
pub const R630JX_576F60_COUNT_OFF: u32 = 0x24;
pub const R630JX_576F60_DWORD112_OFF: u32 = 0x70;
pub const R630JX_576F60_FIELD120_OFF: u32 = 0x78;
pub const R630JX_576F60_FIELD148_OFF: u32 = 0x94;
pub const R630JX_576F60_5C5790_VALUE: u32 = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jx576Event {
    Validate { len: u32, ok: bool },
    SetDword40(u32),
    Call576E60(u8),
    SetByte19,
    BranchFc { v8: u32, offset: u32 },
    Lookup { key: u8, value: u32 },
    Find { value: u32, ok: bool },
    Copy { len: u32 },
    Append { value: u32 },
    IncrementCounter,
    Call576ED0(u8),
    Call576F20(u8),
    Resync { step: u32 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R630Jx576State {
    pub dword0: u32,
    pub gate_nul: bool,
    pub limit: u32,
    pub dword40: u32,
    pub dword112: u32,
    pub dword36: u32,
    pub byte19: bool,
    pub byte18: bool,
    pub counter: u32,
}

fn r630jx_576f60_model(
    s: &mut R630Jx576State,
    data: &[u8],
    prev_v19: u32,
    validate: &mut impl FnMut(&[u8]) -> bool,
    lookup: &mut impl FnMut(u8) -> u32,
    find: &mut impl FnMut(u32) -> u32,
    events: &mut Vec<R630Jx576Event>,
) -> u32 {
    let a3 = data.len() as u32;
    let mut v5: u32 = 0;
    if !s.gate_nul {
        while (v5 as usize) < data.len() && data[v5 as usize] != R630JX_576F60_MARKER {
            v5 += 1;
        }
    }
    if (v5 as usize) >= data.len() || data[v5 as usize] != R630JX_576F60_MARKER {
        return a3;
    }
    let mut v19 = prev_v19;
    if v5 + R630JX_576F60_HEADER <= a3 {
        let p = v5 as usize;
        let v8 = data[p + 1] as u32;
        if v8 > s.limit {
            let step = if v8 == R630JX_576F60_MARKER as u32 {
                1
            } else {
                2
            };
            events.push(R630Jx576Event::Resync { step });
            v5 += step;
        } else if v8 + v5 + R630JX_576F60_HEADER <= a3 {
            let n = v8 + R630JX_576F60_HEADER;
            let ok = validate(&data[p..p + n as usize]);
            events.push(R630Jx576Event::Validate { len: n, ok });
            if ok {
                if s.dword40 != 0 {
                    s.dword40 = R630JX_576F60_5C5790_VALUE;
                    events.push(R630Jx576Event::SetDword40(s.dword40));
                }
                if data[p + 3] <= R630JX_576F60_TYPE_LIMIT {
                    events.push(R630Jx576Event::Call576E60(data[p + 3]));
                }
                s.byte19 = true;
                events.push(R630Jx576Event::SetByte19);
                if data[p + 1] != 0 {
                    let v12 = data[p + 2];
                    if v12 > R630JX_576F60_TYPE_LIMIT {
                        if v12 == R630JX_576F60_TYPE_FC {
                            events.push(R630Jx576Event::BranchFc { v8, offset: v5 });
                        }
                    } else {
                        let key_val = lookup(v12);
                        events.push(R630Jx576Event::Lookup {
                            key: v12,
                            value: key_val,
                        });
                        let found = find(key_val);
                        s.byte18 = false;
                        events.push(R630Jx576Event::Find {
                            value: key_val,
                            ok: found != 0,
                        });
                        if found != 0 {
                            events.push(R630Jx576Event::Copy { len: n });
                            events.push(R630Jx576Event::Append { value: found });
                            s.counter += 1;
                            events.push(R630Jx576Event::IncrementCounter);
                        }
                    }
                } else {
                    let v17 = data[p + 2];
                    if v17 <= R630JX_576F60_TYPE_LIMIT {
                        events.push(R630Jx576Event::Call576ED0(v17));
                    } else if v17 == R630JX_576F60_TYPE_FF {
                        events.push(R630Jx576Event::Call576F20(v17));
                    }
                }
                v19 = n;
                v5 += n;
            } else {
                v5 += 3;
            }
        }
    }
    if v5 > v19 {
        s.dword36 += 1;
    }
    v5
}

// ---- sub_4D1950 ---------------------------------------------------------------

pub const R630JX_4D1950_IDENTITY: u32 = 0x005C_3A3C;
pub const R630JX_4D1950_VEC3: u32 = 0x005C_3A30;
pub const R630JX_4D1950_DBL_SCALE: u32 = 0x0059_97FF;
pub const R630JX_4D1950_FLT_SCALE: u32 = 0x0059_9807;
pub const R630JX_4D1950_MATRIX_PTR: u32 = 0x007C_BAD0;
pub const R630JX_4D1950_MATRIX_OFF: u32 = 0x120;
pub const R630JX_4D1950_MATRIX_STRIDE: u32 = 12;
pub const R630JX_4D1950_SCALE_BITS: u64 = 0x4053_4000_0000_0000; // 77.0
pub const R630JX_4D1950_NEG_SCALE_BITS: u32 = 0xC29A_0000; // -77.0f
pub const R630JX_4D1950_IDENTITY_WORDS: [u32; 9] =
    [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jx4DEvent {
    Call4EFE80,
    MulV14,
    Call546FE0A,
    Call54B9E0,
    Call546FE0B,
    Call4D1B00,
    Call4F0E00,
    Call4EFF00,
    Call522F70 { x: u32, y: u32 },
    Call46C970 { x: u32, y: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R630Jx4DOut {
    pub v14: [f32; 9],
    pub v15: [f32; 9],
    pub vec: [f32; 3],
    pub xy: [u32; 2],
    pub ret: u32,
}

fn r630jx_4d1950_model(
    v15: [f32; 9],
    vec_in: [f32; 3],
    a5: bool,
    xy: [u32; 2],
    final_ret: u32,
    events: &mut Vec<R630Jx4DEvent>,
) -> R630Jx4DOut {
    let scale = f64::from_bits(R630JX_4D1950_SCALE_BITS) as f32;
    let mut v14 = [0.0f32; 9];
    for i in 0..9 {
        v14[i] = f32::from_bits(R630JX_4D1950_IDENTITY_WORDS[i]) * scale;
    }
    events.push(R630Jx4DEvent::Call4EFE80);
    events.push(R630Jx4DEvent::Call546FE0A);
    events.push(R630Jx4DEvent::Call54B9E0);
    events.push(R630Jx4DEvent::Call546FE0B);
    events.push(R630Jx4DEvent::Call4D1B00);
    let vs = f32::from_bits(R630JX_4D1950_NEG_SCALE_BITS);
    let p = [vec_in[0] * vs, vec_in[1] * vs, vec_in[2] * vs];
    let n = [
        p[0] * v15[0] + p[1] * v15[3] + p[2] * v15[6],
        p[0] * v15[1] + p[1] * v15[4] + p[2] * v15[7],
        p[0] * v15[2] + p[1] * v15[5] + p[2] * v15[8],
    ];
    events.push(R630Jx4DEvent::Call4F0E00);
    events.push(R630Jx4DEvent::Call4EFF00);
    if a5 {
        events.push(R630Jx4DEvent::Call522F70 { x: xy[0], y: xy[1] });
    }
    events.push(R630Jx4DEvent::Call46C970 { x: xy[0], y: xy[1] });
    R630Jx4DOut {
        v14,
        v15,
        vec: n,
        xy,
        ret: final_ret,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R630JX_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    #[test]
    fn r630jx_code_pins_total() {
        assert_eq!(R630JX_FUNCS.len(), 12);
        assert_eq!(R630JX_PIN_DUMPS_AGREE, 7);
        assert_eq!(R630JX_TOTAL_BYTES, 5124);
        let mut total = 0u32;
        for (i, f) in R630JX_FUNCS.iter().enumerate() {
            assert!(f.size >= 424 && f.size <= 432, "{} size", f.name);
            assert_eq!(f.sha256.len(), 64, "{} sha", f.name);
            assert!(f.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(f.test.starts_with("r630jx_"), "{} test", f.name);
            assert_eq!(f.reloc_call, i == 7, "{} reloc", f.name);
            if i != 7 {
                assert_eq!(f.sha256, f.raw_sha256, "{} raw", f.name);
            }
            total += u32::from(f.size);
        }
        assert_eq!(total, R630JX_TOTAL_BYTES);
        assert_eq!(R630JX_PIN_IDENTICAL_BYTES, 426);
        assert_eq!(
            R630JX_FUNCS[0].sha256,
            "fe1391e37785fb559c41ba43025ff313786a0701a8075c57d3719de12aa67226"
        );
        assert_eq!(R630JX_FUNCS[0].fnv64, 0x6CF5_A361_4BC1_A451);
        assert_eq!(R630JX_FUNCS[7].sha256, R630JX_50FC70_NORM_SHA256);
        assert_eq!(R630JX_FUNCS[7].raw_sha256, R630JX_50FC70_RAW_SHA256);
        assert_eq!(R630JX_FUNCS[7].fnv64, R630JX_50FC70_NORM_FNV64);
        assert_eq!(
            R630JX_FUNCS[11].sha256,
            "ad0e39af453fca0f83067422d979d0ca8f1e748aa89d2fbd84d7ca78b0c1ecd3"
        );
        assert_eq!(R630JX_FUNCS[11].fnv64, 0xBF64_C75A_C323_571D);
        assert_eq!(R630JX_U32_OBS.len(), 103);
        assert_eq!(R630JX_50FC70_RELOC_BYTES, [0x0050_FC9A, 0x0050_FC9B]);
    }

    #[test]
    fn r630jx_4b7b40_stage_swap() {
        assert_eq!(obs("4B7B40.741BAC"), [0; 7]);
        assert_eq!(obs("4B7B40.741BC4"), [0; 7]);
        assert_eq!(obs("4B7B40.741BC8"), [0; 7]);
        assert_eq!(obs("4B7B40.5B9314"), [4; 7]);
        assert_eq!(obs("4B7B40.LOGO0"), [0x6F67_6F6C; 7]);
        assert_eq!(R630JX_4B7B40_LOGO_PREFIX, 0x0059_89C3);
        assert_eq!(R630JX_4B7B40_TABLE, 0x005B_9314);
        assert_eq!(R630JX_4B7B40_LOGO_LOW_MASK, 0xFFF);

        let mut s = R630Jx4B7State::default();
        let mut ev = Vec::new();
        assert_eq!(r630jx_4b7b40_model(&mut s, 0, true, 0, &mut ev), 0);
        s.present = true;
        s.has_state = true;
        assert_eq!(r630jx_4b7b40_model(&mut s, 0, true, 0, &mut ev), 0);
        assert!(ev.is_empty());
        assert_eq!(s.flag, 0);

        s.logo_handle = 0x77;
        s.pending_a = 0x1111;
        s.pending_b = 0x2222;
        s.cur_a = 0x33;
        s.cur_a2 = 0x44;
        s.cur_b = 0x55;
        s.cur_c = 0x66;
        ev.clear();
        assert_eq!(
            r630jx_4b7b40_model(&mut s, 0, true, 0x1234_5678, &mut ev),
            1
        );
        assert_eq!(
            ev,
            vec![
                R630Jx4B7Event::FreeA(0x33),
                R630Jx4B7Event::FreeB(0x55),
                R630Jx4B7Event::FreeC(0x66)
            ]
        );
        assert_eq!(s.cur_a, 0x1111);
        assert_eq!(s.cur_c, 0x2222);
        assert_eq!(s.cur_a2, 0);
        assert_eq!((s.pending_a, s.pending_b), (0, 0));
        // dumped 741BAC == 0 keeps the logo lookup off
        assert_eq!(s.flag, 0);
        assert_eq!(s.logo_id, 0);

        s.logo_handle = 0x77;
        ev.clear();
        assert_eq!(
            r630jx_4b7b40_model(&mut s, 0x100, true, 0x1234_5678, &mut ev),
            0
        );
        assert_eq!(s.logo_id, 0x678);
        assert_eq!(s.logo_shift, 0x234);
        assert_eq!(s.flag, 1);
        assert_eq!(
            ev,
            vec![
                R630Jx4B7Event::LookupLogo(0x77),
                R630Jx4B7Event::StoreLogo {
                    id: 0x678,
                    shift: 0x234
                },
                R630Jx4B7Event::Call5348B0 {
                    handle: 0x100,
                    data: 0x1234_5678,
                    flags: 0x100
                }
            ]
        );
        // one pending buffer missing -> no swap
        s.pending_a = 5;
        ev.clear();
        assert_eq!(r630jx_4b7b40_model(&mut s, 0, false, 0, &mut ev), 0);
        // failed lookup leaves the flag clear
        s.logo_handle = 0x77;
        ev.clear();
        assert_eq!(r630jx_4b7b40_model(&mut s, 0x100, false, 0, &mut ev), 0);
        assert_eq!(s.flag, 0);
    }

    #[test]
    fn r630jx_5259b0_tint_pick() {
        assert_eq!(obs("5259B0.7C4BE4"), [0; 7]);
        assert_eq!(obs("5259B0.7C4CAC"), [0; 7]);
        assert_eq!(obs("5259B0.7C4BEC"), [0; 7]);
        assert_eq!(obs("5259B0.5BF2B0"), [u32::MAX; 7]);
        assert_eq!(obs("5259B0.87EE5C"), [0; 7]);
        assert_eq!(obs("5259B0.87EE60"), [0; 7]);
        assert_eq!(obs("5259B0.87EE44"), [0; 7]);
        assert_eq!(obs("5259B0.87EE48"), [0; 7]);
        assert_eq!(obs("5259B0.5CF0F8"), [u32::MAX; 7]);
        assert_eq!(obs("5259B0.87EE7C"), [0; 7]);
        assert_eq!(obs("5259B0.87EE8C"), [0; 7]);
        assert_eq!(obs("5259B0.87EE54"), [0; 7]);
        assert_eq!(obs("5259B0.87EE84"), [0; 7]);
        assert_eq!(obs("5259B0.87F328"), [0; 7]);
        assert_eq!(R630JX_5259B0_BASE, [0x20, 0x30, 0x28]);
        assert_eq!(R630JX_5259B0_SPAN, [8, 7, 1]);

        let mut s = R630Jx52State::default();
        let mut ev = Vec::new();
        let mut r = || 0u32;
        assert_eq!(
            r630jx_5259b0_model(0, 1, 0, &mut r, &mut s, 0xABCD, &mut ev),
            0x30
        );
        assert_eq!(s.frame[0], 127);
        assert_eq!(s.tint[0], 0xABCD);
        assert_eq!(s.active[0], 1);
        assert_eq!(s.base48[0], 1);
        assert_eq!(s.last, 0x30);
        assert_eq!(s.flag_87ee7c, 1);
        assert_eq!(ev[0], R630Jx52Event::StoreFrame { idx: 0, frame: 127 });
        assert_eq!(
            ev[1],
            R630Jx52Event::Sample {
                base: 0x30,
                span: 7,
                code: 0x30
            }
        );
        assert!(ev.contains(&R630Jx52Event::TintCall {
            base: u32::MAX,
            code: 0x30,
            frame: 127,
            extra: 0x40,
            remap: 0
        }));

        let mut blocked = R630Jx52State::default();
        blocked.blocked = true;
        ev.clear();
        assert_eq!(
            r630jx_5259b0_model(0, 2, 0, &mut r, &mut blocked, 0xABCD, &mut ev),
            2
        );
        assert!(ev.is_empty());
        assert_eq!(blocked.frame[0], 0);

        let mut s2 = R630Jx52State::default();
        s2.last = 0x28;
        ev.clear();
        assert_eq!(
            r630jx_5259b0_model(1, 2, 0, &mut r, &mut s2, 0x11, &mut ev),
            0x28
        );
        assert_eq!(s2.base48[1], 0);
        assert_eq!(s2.active[1], 1);
        assert_eq!(
            ev.iter()
                .filter(|e| matches!(e, R630Jx52Event::Resample { .. }))
                .count(),
            0
        );

        let mut s3 = R630Jx52State::default();
        s3.special = true;
        s3.last = 0x31;
        let seq = [0u32, 0, 0, 1];
        let mut k = 0usize;
        let mut rs = || {
            let v = seq[k];
            k += 1;
            v
        };
        ev.clear();
        assert_eq!(
            r630jx_5259b0_model(0, 1, 0, &mut rs, &mut s3, 0x11, &mut ev),
            0x30
        );
        assert!(ev.contains(&R630Jx52Event::SpecialRemap(0x31)));
        assert!(ev.contains(&R630Jx52Event::Resample { code: 0x30 }));

        let mut s4 = R630Jx52State::default();
        ev.clear();
        assert_eq!(
            r630jx_5259b0_model(0, 1, 5625, &mut r, &mut s4, 0, &mut ev),
            0x30
        );
        assert_eq!(s4.frame[0], 0);
        let mut r1 = || 1u32;
        assert_eq!(
            r630jx_5259b0_model(0, 1, 6000, &mut r1, &mut s4, 0, &mut ev),
            0x31
        );
        assert_eq!(s4.frame[0], -8);

        let mut s5 = R630Jx52State::default();
        s5.remap = true;
        s5.regen_5c = true;
        s5.regen_60 = true;
        s5.regen_44 = 0x44;
        s5.regen_48 = 0x48;
        ev.clear();
        assert_eq!(
            r630jx_5259b0_model(0, 1, 0, &mut r, &mut s5, 0, &mut ev),
            0x30
        );
        assert!(ev.contains(&R630Jx52Event::Regen {
            which: 0x0087_EE5C,
            handle: 0x44
        }));
        assert!(ev.contains(&R630Jx52Event::Regen {
            which: 0x0087_EE60,
            handle: 0x48
        }));
        assert!(ev.contains(&R630Jx52Event::TintCall {
            base: u32::MAX,
            code: 0x30,
            frame: 127,
            extra: 0x40,
            remap: 0x3FFF
        }));
    }

    #[test]
    fn r630jx_40a9a0_aero_bar() {
        assert_eq!(obs("40A9A0.59127F"), [0x3E80_0000; 7]);
        assert_eq!(obs("40A9A0.591283"), [0x3F00_0000; 7]);
        assert_eq!(obs("40A9A0.7C4CD4"), [0; 7]);
        assert_eq!(obs("40A9A0.853B5C"), [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R630JX_40A9A0_SCALE_SUM, 0x3E80_0000);
        assert_eq!(R630JX_40A9A0_SCALE_HALF, 0x3F00_0000);
        assert_eq!(R630JX_40A9A0_FACTORS, [20, 16, 5, 14]);

        let base = R630Jx40In {
            p: 0x1000,
            p_byte6: true,
            p_flags: 0,
            flags: 0,
            value_bits: 0x4080_0000, // 4.0f
            sum_f: 4.0,
            gate_d4: 0,
            time_base: 559,
            a1: 0x2222_3333,
        };
        let mut z = base;
        z.p = 0;
        let out = r630jx_40a9a0_model(&z);
        assert_eq!(out.ret, 0);
        assert!(out.events.is_empty());
        let mut z = base;
        z.p_byte6 = false;
        let out = r630jx_40a9a0_model(&z);
        assert_eq!(out.ret, 0x1000);
        assert!(out.events.is_empty());

        let out = r630jx_40a9a0_model(&base);
        assert_eq!(out.events, vec![R630Jx40Event::Call40A560]);
        assert_eq!(out.ret, 0x2222_3333);
        assert!(out.stored.is_none());

        let mut a = base;
        a.p_flags = 0x25; // bit0 + 0x20 + 4
        a.flags = 0x22; // 0x20 + 2
        let out = r630jx_40a9a0_model(&a);
        assert_eq!(
            out.events,
            vec![R630Jx40Event::Call403AF0, R630Jx40Event::Call40A560]
        );
        assert_eq!(out.stored, Some(559 + 20 * 3));
        assert_eq!(out.ret, 619);

        let mut b = base;
        b.p_flags = 0x4;
        b.flags = 0x2;
        let out = r630jx_40a9a0_model(&b);
        assert_eq!(out.stored, Some(559 + 16 * 3));
        assert_eq!(out.ret, 607);

        let mut c = base;
        c.p_flags = 0;
        c.flags = 0x22;
        let out = r630jx_40a9a0_model(&c);
        assert_eq!(out.stored, Some(559 + 5 * 3));
        assert_eq!(out.ret, 574);
        assert!(!out.events.contains(&R630Jx40Event::Call403AF0));

        let mut d = base;
        d.flags = 0x2;
        let out = r630jx_40a9a0_model(&d);
        assert_eq!(out.stored, Some(559 + 14 * 3));
        assert_eq!(out.ret, 601);

        let mut e = base;
        e.flags = 0x2;
        e.gate_d4 = 1; // 7C4CD4 outside {0,2} -> v7 = 0
        let out = r630jx_40a9a0_model(&e);
        assert_eq!(out.stored, Some(559 + 14 * 2));
        assert_eq!(out.ret, 587);

        let mut f = base;
        f.p_flags = 1;
        f.flags = 0xA; // bit1 (store) + 0x8, no 0x20
        f.value_bits = 0x4000_0000; // exactly the threshold: no 403AF0
        let out = r630jx_40a9a0_model(&f);
        assert!(!out.events.contains(&R630Jx40Event::Call403AF0));
        assert_eq!(out.stored, Some(559 + 14 * 2));
    }

    #[test]
    fn r630jx_4d51c0_alpha_quad() {
        assert_eq!(obs("4D51C0.599A1F"), [0x4000_0000; 7]); // 2.0
        assert_eq!(obs("4D51C0.599A23_LO"), [0; 7]);
        assert_eq!(obs("4D51C0.599A23_HI"), [0x4000_0000; 7]); // double 2.0
        assert_eq!(obs("4D51C0.599A2B"), [0x3E80_0000; 7]); // 0.25
        assert_eq!(obs("4D51C0.599A2F"), [0x3FC0_0000; 7]); // 1.5
        assert_eq!(obs("4D51C0.599A33_LO"), [0; 7]);
        assert_eq!(obs("4D51C0.599A33_HI"), [0x406F_E000; 7]); // double 255.0
        assert_eq!(obs("4D51C0.8287C0"), [8; 7]); // bit 0 clear
        assert_eq!(R630JX_4D51C0_FIRST, 2.0);
        assert_eq!(R630JX_4D51C0_FOLD, 2.0);
        assert_eq!(R630JX_4D51C0_FLOOR, 0.25);
        assert_eq!(R630JX_4D51C0_GROW, 1.5);
        assert_eq!(R630JX_4D51C0_SCALE, 255.0);
        assert_eq!(R630JX_4D51C0_VERTEX_STRIDE, 0x20);
        assert_eq!(R630JX_4D51C0_COLOR_OFF, 0x10);

        // phase 0.0 -> t=0, fade=1, gain=1, alpha=255, scale=1.5
        let o = r630jx_4d51c0_model(0, 100.0, 50.0, 10.0, 5.0, 4, 0, 0x00AB_CDEF, 8);
        assert_eq!(o.alpha, 255);
        assert_eq!(o.color, 0xFFAB_CDEF);
        assert_eq!(o.vc, [0xFFAB_CDEF; 4]);
        assert_eq!((o.half_w, o.half_h), (15.0, 7.5));
        assert_eq!(o.vx, [85.0, 115.0, 115.0, 85.0]);
        assert_eq!(o.vy, [42.5, 42.5, 57.5, 57.5]);
        assert!(!o.called_469840);
        assert_eq!(o.gain, 1.0);

        // phase 0.25 -> t=0.5, fade=0.5, gain=0.5, scale=0.75, alpha=trunc(127.5)=127
        let o = r630jx_4d51c0_model(0, 0.0, 0.0, 10.0, 10.0, 4, 1, 0x0012_3456, 8);
        assert_eq!(o.alpha, 127);
        assert_eq!(o.color, 0x7F12_3456);
        assert_eq!((o.half_w, o.half_h), (7.5, 7.5));
        assert_eq!(o.vx, [-7.5, 7.5, 7.5, -7.5]);
        assert_eq!(o.vy, [-7.5, -7.5, 7.5, 7.5]);

        // phase 0.5 -> t=1.0, fade=0, gain=floor 0.25, scale=0.375, alpha=0
        let o = r630jx_4d51c0_model(0, 0.0, 0.0, 20.0, 10.0, 4, 2, 0x1122_3344, 8);
        assert_eq!(o.alpha, 0);
        assert_eq!(o.color, 0x0022_3344);
        assert_eq!((o.half_w, o.half_h), (7.5, 3.75));
        assert_eq!(o.fade, 0.0);
        assert_eq!(o.gain, 0.25);

        // phase 0.75 folds back to t=0.5
        let o = r630jx_4d51c0_model(0, 0.0, 0.0, 20.0, 10.0, 4, 3, 0x1122_3344, 8);
        assert_eq!(o.alpha, 127);
        assert_eq!(o.gain, 0.5);

        // negative remainder, C truncation: (-1)%4 = -1 -> phase -0.25 -> t -0.5 -> clamp 255
        let o = r630jx_4d51c0_model(0, 0.0, 0.0, 10.0, 10.0, 4, -1, 0, 8);
        assert_eq!(o.alpha, 255);
        assert_eq!(o.gain, 1.5);
        assert_eq!((o.half_w, o.half_h), (22.5, 22.5));

        // a1 shifts the phase; bit0 of 8287C0 selects the 469840 helper
        let o = r630jx_4d51c0_model(1, 0.0, 0.0, 10.0, 10.0, 4, 0, 0, 9);
        assert_eq!(o.alpha, 127);
        assert!(o.called_469840);
        assert_eq!(o.vc[0], 0x7F00_0000);
    }

    #[test]
    fn r630jx_53e370_grid_draw() {
        assert_eq!(obs("53E370.8B11E8_0"), [0x10A9; 7]);
        assert_eq!(obs("53E370.8B11E8_3"), [0x10AC; 7]);
        assert_eq!(obs("53E370.8B11E8_128"), [0x1129; 7]);
        assert_eq!(obs("53E370.8B11E8_143"), [0x1138; 7]);
        assert_eq!(obs("53E370.5A995D"), [0; 7]);
        for i in 0..7 {
            assert_eq!(obs("53E370.8B11E8_0")[i] + 3, obs("53E370.8B11E8_3")[i]);
            assert_eq!(
                obs("53E370.8B11E8_128")[i] + 15,
                obs("53E370.8B11E8_143")[i]
            );
        }
        assert_eq!(R630JX_53E370_TABLE_FIRST, 0x10A9);
        assert_eq!(R630JX_53E370_BUF_SIZE, 0x40000);
        assert_eq!(R630JX_53E370_STEP_X, 0x20);
        assert_eq!(R630JX_53E370_STEP_Y, 0x1E);

        let mut ev = Vec::new();
        let mut idx = Vec::new();
        r630jx_53e370_model(
            1,
            1,
            1,
            1,
            [0x1111, 0x2222, 0x3333, 0x4444],
            0x5555,
            |i| {
                idx.push(i);
                0x10A9 + i
            },
            &mut ev,
        );
        assert_eq!(idx, vec![39, 40, 41, 51, 52, 53, 63, 64, 65]);
        assert_eq!(
            ev[0],
            R630Jx53EEvent::AllocShared {
                name: 0x5A995D,
                size: 0x40000,
                align: 16
            }
        );
        assert_eq!(
            ev[1],
            R630Jx53EEvent::AllocImage {
                arg_eax: 96,
                arg_edx: 92,
                arg_ecx: 16,
                arg_ebx: 16
            }
        );
        assert_eq!(ev[2], R630Jx53EEvent::Lock);
        assert_eq!(
            ev[3],
            R630Jx53EEvent::SetView([0x1111, 0x2222, 0x3333, 0x4444])
        );
        assert_eq!(ev[4], R630Jx53EEvent::Unlock);
        assert_eq!(ev[5], R630Jx53EEvent::ClearTarget(0x5555));
        assert_eq!(
            ev[6],
            R630Jx53EEvent::Blit {
                row: 0,
                col: 0,
                x: 0,
                y: 0
            }
        );
        assert_eq!(
            ev[7],
            R630Jx53EEvent::Draw {
                table_index: 39,
                table_word: 0x10A9 + 39
            }
        );
        assert_eq!(
            ev[8],
            R630Jx53EEvent::Blit {
                row: 0,
                col: 1,
                x: 32,
                y: 0
            }
        );
        assert_eq!(
            ev[12],
            R630Jx53EEvent::Blit {
                row: 1,
                col: 0,
                x: 0,
                y: 30
            }
        );
        assert_eq!(
            ev[16],
            R630Jx53EEvent::Blit {
                row: 1,
                col: 2,
                x: 64,
                y: 30
            }
        );
        assert_eq!(
            ev[17],
            R630Jx53EEvent::Draw {
                table_index: 53,
                table_word: 0x10A9 + 53
            }
        );
        assert_eq!(
            ev[22],
            R630Jx53EEvent::Blit {
                row: 2,
                col: 2,
                x: 64,
                y: 60
            }
        );
        assert_eq!(
            ev[23],
            R630Jx53EEvent::Draw {
                table_index: 65,
                table_word: 0x10A9 + 65
            }
        );
        assert_eq!(ev.len(), 26);
        assert_eq!(ev[24], R630Jx53EEvent::FreeShared);
        assert_eq!(ev[25], R630Jx53EEvent::Finish);

        // zero grid still allocates/locks/clears and frees
        let mut ev2 = Vec::new();
        r630jx_53e370_model(0, 0, 0, 0, [0; 4], 0, |_| 0, &mut ev2);
        assert_eq!(ev2.len(), 8);
        assert_eq!(ev2[6], R630Jx53EEvent::FreeShared);
        assert_eq!(ev2[7], R630Jx53EEvent::Finish);
    }

    #[test]
    fn r630jx_443fe0_state_switch() {
        assert_eq!(obs("443FE0.661A08"), [0; 7]);
        assert_eq!(obs("443FE0.661A04"), [0; 7]);
        assert_eq!(obs("443FE0.661A0C"), [0; 7]);
        assert_eq!(obs("443FE0.661A10"), [0; 7]);
        assert_eq!(obs("443FE0.729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("443FE0.JT0_0"), [0x0044_40D5; 7]);
        assert_eq!(obs("443FE0.JT0_1"), [0x0044_400F; 7]);
        assert_eq!(obs("443FE0.JT0_2"), [0x0044_4078; 7]);
        assert_eq!(obs("443FE0.JT0_3"), [0x0044_40A0; 7]);
        assert_eq!(obs("443FE0.JT0_4"), [0x0044_40CD; 7]);
        assert_eq!(obs("443FE0.JT1_0"), [0x0044_4161; 7]);
        assert_eq!(obs("443FE0.JT1_1"), [0x0044_4161; 7]);
        assert_eq!(obs("443FE0.JT1_2"), [0x0044_4161; 7]);
        assert_eq!(obs("443FE0.JT1_3"), [0x0044_417F; 7]);
        assert_eq!(
            R630JX_443FE0_SWITCH,
            [
                0x0044_40D5,
                0x0044_400F,
                0x0044_4078,
                0x0044_40A0,
                0x0044_40CD
            ]
        );
        assert_eq!(
            R630JX_443FE0_POST,
            [0x0044_4161, 0x0044_4161, 0x0044_4161, 0x0044_417F]
        );
        assert_eq!(obs("443FE0.8B0068_0"), [1; 7]);
        assert_eq!(obs("443FE0.8B0068_3"), [0; 7]);
        assert_eq!(obs("443FE0.8B0770_0"), [1; 7]);
        assert_eq!(obs("443FE0.7C4B40_0"), [0xA; 7]);
        assert_eq!(obs("443FE0.7C4B40_2"), [1; 7]);
        assert_eq!(obs("443FE0.7C4B94_2"), [1; 7]);

        let mut s = R630Jx443State::default();
        let mut ev = Vec::new();
        assert_eq!(r630jx_443fe0_model(&mut s, 0x1234, 1, &mut ev), 1);
        assert!(ev.is_empty());
        assert_eq!(s.arg, 0x1234);

        s.req = 2;
        ev.clear();
        assert_eq!(r630jx_443fe0_model(&mut s, 0x1234, 1, &mut ev), 0);
        assert_eq!(
            ev,
            vec![
                R630Jx443Event::Call53DCD0 {
                    desc: 0x008B_0770,
                    sel: 0x007C_4B94
                },
                R630Jx443Event::Call442E50 {
                    sel: 0x007C_4B94,
                    word: 0
                },
                R630Jx443Event::Call49DD00,
                R630Jx443Event::Call443E20 {
                    a1: 0x1234,
                    state: 2
                },
            ]
        );
        assert_eq!(s.cur, 2);
        assert_eq!(s.req, 2);
        assert_eq!(s.sel, 0x007C_4B94);

        ev.clear();
        assert_eq!(r630jx_443fe0_model(&mut s, 0x1234, 1, &mut ev), 0);
        assert_eq!(ev.len(), 4);
        assert_eq!(
            ev[0],
            R630Jx443Event::Call53DCD0 {
                desc: 0x008B_0770,
                sel: 0x007C_4B94
            }
        );

        let mut s3 = R630Jx443State {
            req: 3,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(r630jx_443fe0_model(&mut s3, 0x55, 0, &mut ev), 0);
        assert_eq!(s3.cur, 3);
        assert_eq!(
            ev,
            vec![
                R630Jx443Event::Call53DCD0 {
                    desc: 0x008B_0068,
                    sel: 0x007C_4B40
                },
                R630Jx443Event::Call442E50 {
                    sel: 0x007C_4B40,
                    word: 0xA
                },
                R630Jx443Event::Call443E20 { a1: 0x55, state: 3 },
            ]
        );

        let mut s4 = R630Jx443State {
            cur: 4,
            sel: 0x007C_4B40,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(r630jx_443fe0_model(&mut s4, 0x7, 1, &mut ev), 0);
        assert_eq!(
            ev,
            vec![
                R630Jx443Event::Call442E50 {
                    sel: 0x007C_4B40,
                    word: 0xA
                },
                R630Jx443Event::Call49DD00,
            ]
        );

        let mut sb = R630Jx443State {
            req: 4,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(r630jx_443fe0_model(&mut sb, 0, 1, &mut ev), 1);
        assert!(ev.is_empty());
    }

    #[test]
    fn r630jx_4a6de0_text_color() {
        assert_eq!(obs("4A6DE0.825D84"), [0; 7]);
        assert_eq!(obs("4A6DE0.597FFA"), [0x2E2E_7325; 7]); // "%s..." little-endian
        assert_eq!(R630JX_4A6DE0_Y_STEP, 19);
        assert_eq!(R630JX_4A6DE0_RECT_BYTES, 19);
        assert_eq!(R630JX_4A6DE0_ROW_ID, 0x235);

        let o = r630jx_4a6de0_model(0x235, 0, false, 0, true, 100, [0x12, 0x34, 0x56]);
        assert_eq!(o.color, Some(0xFF12_3456));
        assert_eq!(o.y, 119);
        assert!(o.rect);
        assert_eq!(o.text_color, 0xFF1A_7C6B);
        assert!(o.sprintf_called);
        assert_eq!(o.source, Some(R630Jx4ASource::Sprintf(0x235)));

        let o = r630jx_4a6de0_model(0, 0, true, 0, true, 100, [0; 3]);
        assert_eq!(o.color, None);
        assert_eq!(o.y, 100);
        assert_eq!(o.text_color, 0x660B_5BC8);
        assert!(!o.sprintf_called);
        assert_eq!(o.source, Some(R630Jx4ASource::DynId(0x235)));

        let o = r630jx_4a6de0_model(0, 0, false, 0, false, 100, [0; 3]);
        assert_eq!(o.text_color, 0xFF0B_5BC8);
        assert_eq!(o.source, Some(R630Jx4ASource::Row(0)));

        let o = r630jx_4a6de0_model(0x77, 1, false, 0, true, 0, [0; 3]);
        assert_eq!(o.text_color, 0xFFFF_FFFF);
        assert_eq!(o.y, 19);
        assert_eq!(o.color, Some(0xFF00_0000));
        assert!(o.sprintf_called);

        let o = r630jx_4a6de0_model(0x77, 0, false, 0, true, 0, [0xFF, 0x00, 0x7F]);
        assert_eq!(o.color, Some(0xFFFF_007F));
        assert_eq!(o.text_color, 0xFF1A_7C6B);

        let o = r630jx_4a6de0_model(0x77, 0, false, 1, true, 0, [0; 3]);
        assert!(o.source.is_none());
        assert_eq!(o.text_color, 0xFF1A_7C6B);
        assert_eq!(o.y, 19);
    }

    #[test]
    fn r630jx_50fc70_entity_pass() {
        assert_eq!(obs("50FC70.661A60"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("50FC70.7C3C00"), [0; 7]);
        assert_eq!(obs("50FC70.7C4D24"), [0; 7]);
        assert_eq!(obs("50FC70.681DD8"), [0; 7]);
        assert_eq!(obs("50FC70.86FA88"), [0; 7]);
        assert_eq!(obs("50FC70.853B5C"), [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(obs("50FC70.828F58"), [558, 465, 467, 668, 673, 0, 470]);
        assert_eq!(
            obs("50FC70.661A88_0"),
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(
            obs("50FC70.661A88_1"),
            [0x66286C, 0x66286C, 0x66286C, 0x66286C, 0x66286C, 0, 0x66286C]
        );

        let mut ents = [R630Jx50Ent {
            alive: true,
            result: 0,
            flags: 0x5,
            a14: 0,
            a930: 0,
            a934: 0,
        }; 8];
        let results = [5i32; 8];
        let mut ev = Vec::new();
        let ret = r630jx_50fc70_model(&mut ents, 8, &results, 0, 0, &[], &[], 559, &mut ev);
        assert_eq!(ret, 559);
        assert_eq!(ents[0].result, 5);
        assert_eq!(
            ev.iter()
                .filter(|e| matches!(e, R630Jx50Event::Eval { .. }))
                .count(),
            8
        );
        assert_eq!(ev[8], R630Jx50Event::Qsort { count: 8 });
        assert_eq!(
            ev.iter()
                .filter(|e| matches!(e, R630Jx50Event::Call50ED00 { .. }))
                .count(),
            8
        );
        assert!(!ev
            .iter()
            .any(|e| matches!(e, R630Jx50Event::Call50CC00 { .. })));
        assert_eq!(ev.len(), 19);

        let mut ents = [R630Jx50Ent {
            alive: true,
            result: 0,
            flags: 0,
            a14: 1,
            a930: 1,
            a934: 1,
        }; 2];
        ev.clear();
        let ret = r630jx_50fc70_model(
            &mut ents,
            2,
            &[3, 4],
            1,
            7,
            &[0xAA],
            &[0xBB, 0xCC],
            470,
            &mut ev,
        );
        assert_eq!(ret, 470);
        assert!(ev.contains(&R630Jx50Event::Call50CC00 { idx: 0 }));
        assert!(ev.contains(&R630Jx50Event::Call50CC00 { idx: 1 }));
        assert!(ev.contains(&R630Jx50Event::Call50CE40 { index_word: 7 }));
        assert!(ev.contains(&R630Jx50Event::Call50F3C0 { ptr: 0xAA }));
        assert!(ev.contains(&R630Jx50Event::Call50F4F0 { ptr: 0xBB }));
        assert!(ev.contains(&R630Jx50Event::Call50F4F0 { ptr: 0xCC }));

        // flag 0x20 blocks 50CC00; result -1 skips both per-entity calls
        let mut ents = [
            R630Jx50Ent {
                alive: true,
                result: 0,
                flags: 0x20,
                a14: 1,
                a930: 1,
                a934: 1,
            },
            R630Jx50Ent {
                alive: true,
                result: 0,
                flags: 0,
                a14: 1,
                a930: 1,
                a934: 1,
            },
        ];
        ev.clear();
        r630jx_50fc70_model(&mut ents, 2, &[0, -1], 0, 0, &[], &[], 0, &mut ev);
        assert!(!ev.contains(&R630Jx50Event::Call50CC00 { idx: 0 }));
        assert!(ev.contains(&R630Jx50Event::Call50ED00 { idx: 0 }));
        assert!(!ev.contains(&R630Jx50Event::Call50ED00 { idx: 1 }));
        assert!(!ev.contains(&R630Jx50Event::Call50CC00 { idx: 1 }));

        // dialog dump: count 0 -> qsort(0) plus the two global calls only
        let mut ents: [R630Jx50Ent; 0] = [];
        ev.clear();
        let ret = r630jx_50fc70_model(&mut ents, 0, &[], 0, 0, &[], &[], 0, &mut ev);
        assert_eq!(ret, 0);
        assert_eq!(
            ev,
            vec![
                R630Jx50Event::Qsort { count: 0 },
                R630Jx50Event::Call526DC0,
                R630Jx50Event::Call4309A0,
            ]
        );
    }

    #[test]
    fn r630jx_5032b0_blob_copy() {
        assert_eq!(obs("5032B0.5BD3FC_0"), [4; 7]);
        assert_eq!(obs("5032B0.5BD3FC_1"), [1; 7]);
        assert_eq!(obs("5032B0.5BD3FC_2"), [2; 7]);
        assert_eq!(obs("5032B0.5BD3FC_3"), [4; 7]);
        assert_eq!(obs("5032B0.5BD3FC_4"), [4; 7]);
        assert_eq!(obs("5032B0.5BD3FC_5"), [4; 7]);
        assert_eq!(R630JX_5032B0_SCALES, [4, 1, 2, 4, 4, 4]);
        assert_eq!(obs("5032B0.5BD414_0"), [0x59BEC7; 7]);
        assert_eq!(obs("5032B0.5BD424_0"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("5032B0.5BD42C_1"), [1; 7]);
        assert_eq!(obs("5032B0.5BE344_2"), [0x447A_0000; 7]);
        assert_eq!(obs("5032B0.5BDEE0_2"), [0x43C8_0000; 7]);
        assert_eq!(R630JX_5032B0_TABLE_DATA.len(), 81);
        assert_eq!(R630JX_5032B0_ENTRIES, 81);
        assert_eq!(R630JX_5032B0_COPY_BYTES, 1124);

        let mut src_a = [0u8; 1124];
        let mut src_b = [0u8; 1124];
        for i in 0..1124 {
            src_a[i] = (i.wrapping_mul(3)) as u8;
            src_b[i] = (i ^ 0xA5) as u8;
        }
        let entries = &R630JX_5032B0_TABLE_DATA;
        // pairfinal-like dumps: word at +16 is 1 for all 81 entries -> skip all copies
        assert!(entries.iter().all(|e| e.flag16 == 1));
        let out = r630jx_5032b0_model(0x2000, 0, entries, &R630JX_5032B0_SCALES, &src_a, &src_b);
        assert_eq!(out.ret, 405);
        assert!(out.copies.is_empty());
        assert!(out.out.iter().all(|&b| b == 0));

        let out = r630jx_5032b0_model(0, 0, entries, &R630JX_5032B0_SCALES, &src_a, &src_b);
        assert_eq!(out.ret, 0);
        assert!(out.copies.is_empty());

        let out = r630jx_5032b0_model(0x2000, 1, entries, &R630JX_5032B0_SCALES, &src_a, &src_b);
        assert_eq!(out.ret, 1124);
        assert_eq!(out.out, src_a);

        // dialog dump variant: word at +16 is 0 for all 81 entries (the other fields match)
        let dialog: Vec<R630Jx5032Entry> = entries
            .iter()
            .map(|e| R630Jx5032Entry { flag16: 0, ..*e })
            .collect();
        let out = r630jx_5032b0_model(0x2000, 0, &dialog, &R630JX_5032B0_SCALES, &src_a, &src_b);
        assert_eq!(out.ret, 405);
        let total: u32 = out.copies.iter().map(|c| c.1).sum();
        assert_eq!(total, 1125);
        assert_eq!(out.copies.len(), 82);
        // entry 1 (off 4, 4 B) is the only flag4==1 entry -> second copy from src_b
        assert!(out.copies.contains(&(4u16, 4u32)));
        assert_eq!(&out.out[4..8], &src_b[4..8]);
        // entries 6 and 14 are copied from the first source
        assert_eq!(&out.out[0x18..0x18 + 32], &src_a[0x18..0x18 + 32]);
        assert_eq!(&out.out[0x118..0x118 + 84], &src_a[0x118..0x118 + 84]);

        let size = |e: &R630Jx5032Entry| -> u32 {
            (e.f20 >> 16) * R630JX_5032B0_SCALES[(e.f20 & 0xFFFF) as usize]
        };
        assert_eq!((entries[6].off, size(&entries[6])), (0x18, 32));
        assert_eq!((entries[14].off, size(&entries[14])), (0x118, 84));
        assert_eq!((entries[22].off, size(&entries[22])), (0x188, 1));
        assert_eq!((entries[25].off, size(&entries[25])), (0x194, 8));
        let max_end = entries
            .iter()
            .map(|e| e.off as u32 + size(e))
            .max()
            .unwrap();
        assert_eq!(max_end, R630JX_5032B0_COPY_BYTES);
        let sum: u32 = entries.iter().map(size).sum();
        assert_eq!(sum, 1121);
    }

    #[test]
    fn r630jx_53a7b0_mode_update() {
        assert_eq!(obs("53A7B0.8AF08C"), [0x008A_F088; 7]);
        assert_eq!(obs("53A7B0.8AF088"), [0; 7]);
        assert_eq!(obs("53A7B0.82651C"), [0; 7]);
        assert_eq!(obs("53A7B0.82650C"), [1; 7]);
        assert_eq!(obs("53A7B0.8AF53C"), [0; 7]);
        assert_eq!(obs("53A7B0.8AF54C"), [0; 7]);
        assert_eq!(obs("53A7B0.8AF3F0"), [275; 7]);
        assert_eq!(obs("53A7B0.8AF3F4"), [119; 7]);
        assert_eq!(obs("53A7B0.8AF3F8"), [614; 7]);
        assert_eq!(obs("53A7B0.8AF3FC"), [239; 7]);
        assert_eq!(obs("53A7B0.8AF400"), [339; 7]);
        assert_eq!(obs("53A7B0.8AF404"), [120; 7]);
        assert_eq!(obs("53A7B0.8AF1A0"), [0; 7]);
        assert_eq!(obs("53A7B0.5C33CC"), [0x0001_0001; 7]);
        assert_eq!(obs("53A7B0.5C33D0"), [0x008B_0001; 7]);
        assert_eq!(
            R630JX_53A7B0_ECA_ARGS,
            [
                0x008A_F3F0,
                0x008A_F3F4,
                0x008A_F3F8,
                0x008A_F3FC,
                0x008A_F400,
                0x008A_F404
            ]
        );

        let mut s = R630Jx53AState::default();
        let mut ev = Vec::new();
        assert_eq!(
            r630jx_53a7b0_model(
                &mut s, 0x1234, 0x8AF090, 0, false, false, false, false, false, false, 0, &mut ev
            ),
            0
        );
        assert_eq!(s.dword_8af53c, -1);
        assert_eq!(
            ev,
            vec![
                R630Jx53AEvent::Call53A960,
                R630Jx53AEvent::Call4EA310 {
                    eax: 1,
                    entry: 0x8AF090
                },
                R630Jx53AEvent::Call53A9F0 { a1: 0x1234 },
            ]
        );
        assert_eq!(s.idx, 0);
        assert_eq!(s.word_cc, [1, 1, 1]);

        ev.clear();
        r630jx_53a7b0_model(
            &mut s, 0x1234, 0, 7, false, false, false, false, false, true, 5, &mut ev,
        );
        assert_eq!(s.dword_8af53c, 12);
        assert!(ev.contains(&R630Jx53AEvent::Call53BD70));
        assert!(ev.contains(&R630Jx53AEvent::Call53BC60 { value: 12 }));

        ev.clear();
        r630jx_53a7b0_model(
            &mut s, 0, 0, 0, false, false, false, false, false, true, -1, &mut ev,
        );
        assert_eq!(s.dword_8af54c, 0);
        assert_eq!(s.dword_8af53c, -1);

        let mut s2 = R630Jx53AState {
            mode: 2,
            ..Default::default()
        };
        ev.clear();
        r630jx_53a7b0_model(
            &mut s2, 0, 0, 0, false, false, false, false, false, false, 0, &mut ev,
        );
        assert_eq!(s2.word_cc, [0, 0, 0]);
        assert_eq!(s2.idx, 1);
        assert_eq!(ev[0], R630Jx53AEvent::Call53A960);
        assert!(!ev
            .iter()
            .any(|e| matches!(e, R630Jx53AEvent::Call4EA310 { .. })));

        let mut s3 = R630Jx53AState {
            mode: 2,
            ..Default::default()
        };
        r630jx_53a7b0_model(
            &mut s3, 0, 0, 0, false, true, false, false, false, false, 0, &mut ev,
        );
        assert_eq!(s3.word_cc, [0, 0, 1]);
        assert_eq!(s3.idx, 2);

        let mut s4 = R630Jx53AState {
            mode: 2,
            ..Default::default()
        };
        ev.clear();
        r630jx_53a7b0_model(
            &mut s4, 0, 0, 0, true, false, true, true, false, false, 0, &mut ev,
        );
        assert!(ev.contains(&R630Jx53AEvent::Call53D190 { arg: 0x0085_2E98 }));
        assert!(ev.contains(&R630Jx53AEvent::Call516F30));
        assert_eq!(s4.word_cc, [1, 1, 0]);
        assert_eq!(s4.idx, 0);

        let mut s5 = R630Jx53AState {
            mode: 2,
            word_82650c: 0,
            ..Default::default()
        };
        ev.clear();
        r630jx_53a7b0_model(
            &mut s5, 0, 0, 0, false, false, true, false, true, false, 0, &mut ev,
        );
        assert!(ev.contains(&R630Jx53AEvent::Call515880));
        assert!(ev.contains(&R630Jx53AEvent::Call515890 { arg: 0x0085_3228 }));
        assert!(ev.contains(&R630Jx53AEvent::Call516DC0));
        assert_eq!(s5.word_cc, [1, 0, 0]);
        assert_eq!(s5.idx, 0);
    }

    #[test]
    fn r630jx_576f60_marker_parse() {
        assert_eq!(obs("576F60.5C5790"), [400; 7]);
        assert_eq!(R630JX_576F60_5C5790_VALUE, 400);
        assert_eq!(R630JX_576F60_MARKER, 0xFE);
        assert_eq!(R630JX_576F60_HEADER, 6);
        assert_eq!(R630JX_576F60_TYPE_FC, 0xFC);
        assert_eq!(R630JX_576F60_TYPE_FF, 0xFF);

        let mut always = |_: &[u8]| true;
        let mut never = |_: &[u8]| false;
        let mut lookup0 = |_k: u8| 0x77u32;
        let mut find_hit = |v: u32| if v == 0x77 { 0x999u32 } else { 0 };
        let mut find_miss = |_: u32| 0u32;
        let mut ev = Vec::new();

        let data = [0xFE, 0x02, 0x00, 0x05, 0xAA, 0xBB, 0xCC, 0xDD];
        let mut s = R630Jx576State {
            limit: 0x20,
            dword40: 0x99,
            ..Default::default()
        };
        assert_eq!(
            r630jx_576f60_model(
                &mut s,
                &data,
                0,
                &mut always,
                &mut lookup0,
                &mut find_hit,
                &mut ev
            ),
            8
        );
        assert!(s.byte19);
        assert!(!s.byte18);
        assert_eq!(s.counter, 1);
        assert_eq!(s.dword36, 0);
        assert_eq!(s.dword40, 400);
        assert!(ev.contains(&R630Jx576Event::Validate { len: 8, ok: true }));
        assert!(ev.contains(&R630Jx576Event::SetDword40(400)));
        assert!(ev.contains(&R630Jx576Event::Call576E60(5)));
        assert!(ev.contains(&R630Jx576Event::Lookup {
            key: 0,
            value: 0x77
        }));
        assert!(ev.contains(&R630Jx576Event::Find {
            value: 0x77,
            ok: true
        }));
        assert!(ev.contains(&R630Jx576Event::Copy { len: 8 }));
        assert!(ev.contains(&R630Jx576Event::Append { value: 0x999 }));
        assert!(ev.contains(&R630Jx576Event::IncrementCounter));

        let mut s2 = R630Jx576State {
            limit: 0x20,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(
            r630jx_576f60_model(
                &mut s2,
                &data,
                0,
                &mut always,
                &mut lookup0,
                &mut find_miss,
                &mut ev
            ),
            8
        );
        assert_eq!(s2.counter, 0);
        assert!(ev.contains(&R630Jx576Event::Find {
            value: 0x77,
            ok: false
        }));
        assert!(!ev.contains(&R630Jx576Event::IncrementCounter));

        // v8 > limit: resync by 2, or by 1 when v8 itself is FE
        let mut s3 = R630Jx576State {
            limit: 0x10,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(
            r630jx_576f60_model(
                &mut s3,
                &[0xFE, 0x20, 0, 0, 0, 0, 0, 0, 0],
                0,
                &mut never,
                &mut lookup0,
                &mut find_miss,
                &mut ev
            ),
            2
        );
        assert!(ev.contains(&R630Jx576Event::Resync { step: 2 }));
        assert_eq!(s3.dword36, 1);
        let mut s4 = R630Jx576State {
            limit: 0x10,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(
            r630jx_576f60_model(
                &mut s4,
                &[0xFE, 0xFE, 0, 0, 0, 0, 0, 0],
                0,
                &mut never,
                &mut lookup0,
                &mut find_miss,
                &mut ev
            ),
            1
        );
        assert!(ev.contains(&R630Jx576Event::Resync { step: 1 }));
        assert_eq!(s4.dword36, 1);

        // validation failure: skip 3 bytes, count the advance
        let mut s5 = R630Jx576State {
            limit: 0x20,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(
            r630jx_576f60_model(
                &mut s5,
                &[0xFE, 0x02, 0, 0, 0, 0, 0, 0],
                0,
                &mut never,
                &mut lookup0,
                &mut find_miss,
                &mut ev
            ),
            3
        );
        assert_eq!(s5.dword36, 1);
        assert!(ev.contains(&R630Jx576Event::Validate { len: 8, ok: false }));

        // too short: header not complete -> unchanged v5, no count increment
        let mut s6 = R630Jx576State {
            limit: 0x20,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(
            r630jx_576f60_model(
                &mut s6,
                &[0xFE, 0x02],
                0,
                &mut always,
                &mut lookup0,
                &mut find_miss,
                &mut ev
            ),
            0
        );
        assert_eq!(s6.dword36, 0);
        assert!(ev.is_empty());

        // no marker -> a3; gate_nul ignores the scan and still needs data[0]==FE
        let mut s7 = R630Jx576State {
            limit: 0x20,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(
            r630jx_576f60_model(
                &mut s7,
                &[1, 2, 3],
                0,
                &mut always,
                &mut lookup0,
                &mut find_miss,
                &mut ev
            ),
            3
        );
        assert!(ev.is_empty());
        let mut s8 = R630Jx576State {
            limit: 0x20,
            gate_nul: true,
            ..Default::default()
        };
        assert_eq!(
            r630jx_576f60_model(
                &mut s8,
                &[1, 0xFE, 0, 0, 0, 0, 0, 0, 0],
                0,
                &mut always,
                &mut lookup0,
                &mut find_miss,
                &mut ev
            ),
            9
        );

        // a 2-byte prefix before a valid packet counts the advance (v5 > v19)
        let mut s9 = R630Jx576State {
            limit: 0x20,
            ..Default::default()
        };
        ev.clear();
        let with_prefix = [0x11, 0x22, 0xFE, 0x02, 0x00, 0x05, 0xAA, 0xBB, 0xCC, 0xDD];
        assert_eq!(
            r630jx_576f60_model(
                &mut s9,
                &with_prefix,
                0,
                &mut always,
                &mut lookup0,
                &mut find_hit,
                &mut ev
            ),
            10
        );
        assert_eq!(s9.dword36, 1);
        assert_eq!(s9.counter, 1);

        // v8==0: sub-type byte selects 576ED0 (<=7F) or 576F20 (FF)
        let mut s10 = R630Jx576State {
            limit: 0x20,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(
            r630jx_576f60_model(
                &mut s10,
                &[0xFE, 0, 0x10, 0x05, 0, 0, 0, 0],
                0,
                &mut always,
                &mut lookup0,
                &mut find_miss,
                &mut ev
            ),
            6
        );
        assert!(ev.contains(&R630Jx576Event::Call576ED0(0x10)));
        assert!(ev.contains(&R630Jx576Event::Call576E60(5)));
        ev.clear();
        let mut s11 = R630Jx576State {
            limit: 0x20,
            ..Default::default()
        };
        assert_eq!(
            r630jx_576f60_model(
                &mut s11,
                &[0xFE, 0, 0xFF, 0x80, 1, 2, 3, 4, 5, 6],
                0,
                &mut always,
                &mut lookup0,
                &mut find_miss,
                &mut ev
            ),
            6
        );
        assert!(ev.contains(&R630Jx576Event::Call576F20(0xFF)));
        assert!(!ev.contains(&R630Jx576Event::Call576E60(0x80)));

        // sub-type FC branch when byte[+1] != 0
        let mut s12 = R630Jx576State {
            limit: 0x20,
            ..Default::default()
        };
        ev.clear();
        assert_eq!(
            r630jx_576f60_model(
                &mut s12,
                &[0xFE, 0x02, 0xFC, 0x05, 0, 0, 0, 0],
                0,
                &mut always,
                &mut lookup0,
                &mut find_miss,
                &mut ev
            ),
            8
        );
        assert!(ev.contains(&R630Jx576Event::BranchFc { v8: 2, offset: 0 }));
        assert!(!ev
            .iter()
            .any(|e| matches!(e, R630Jx576Event::Lookup { .. })));
    }

    #[test]
    fn r630jx_4d1950_matrix_chain() {
        assert_eq!(obs("4D1950.5C3A3C"), [0x3F80_0000; 7]);
        assert_eq!(obs("4D1950.5C3A4C"), [0x3F80_0000; 7]);
        assert_eq!(obs("4D1950.5C3A5C"), [0x3F80_0000; 7]);
        assert_eq!(obs("4D1950.5C3A30"), [0; 7]);
        assert_eq!(obs("4D1950.5997FF_LO"), [0; 7]);
        assert_eq!(obs("4D1950.5997FF_HI"), [0x4053_4000; 7]);
        assert_eq!(obs("4D1950.599807"), [0xC29A_0000; 7]);
        assert_eq!(
            obs("4D1950.7CBAD0_120"),
            [
                0xE33A_E33A,
                0xE33A_E33A,
                0xE33A_E33A,
                0xE33A_E33A,
                0xE33A_E33A,
                0,
                0xE33A_E33A
            ]
        );
        assert_eq!(
            obs("4D1950.7CBAD0_124"),
            [
                0xD2B5_D6D7,
                0xD2B5_D6D7,
                0xD2B5_D6D7,
                0xD2B5_D6D7,
                0xD2B5_D6D7,
                0,
                0xD2B5_D6D7
            ]
        );
        assert_eq!(R630JX_4D1950_SCALE_BITS, 0x4053_4000_0000_0000);
        assert_eq!(R630JX_4D1950_NEG_SCALE_BITS, 0xC29A_0000);
        assert_eq!(R630JX_4D1950_IDENTITY_WORDS[0], 0x3F80_0000);
        assert_eq!(R630JX_4D1950_IDENTITY_WORDS[4], 0x3F80_0000);
        assert_eq!(R630JX_4D1950_IDENTITY_WORDS[8], 0x3F80_0000);
        assert_eq!(R630JX_4D1950_MATRIX_OFF, 0x120);

        let id = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut ev = Vec::new();
        let o = r630jx_4d1950_model(id, [1.0, 2.0, 3.0], false, [0x10, 0x20], 0x77, &mut ev);
        assert_eq!(o.v14, [77.0, 0.0, 0.0, 0.0, 77.0, 0.0, 0.0, 0.0, 77.0]);
        assert_eq!(o.vec, [-77.0, -154.0, -231.0]);
        assert_eq!(o.ret, 0x77);
        assert_eq!(
            ev,
            vec![
                R630Jx4DEvent::Call4EFE80,
                R630Jx4DEvent::Call546FE0A,
                R630Jx4DEvent::Call54B9E0,
                R630Jx4DEvent::Call546FE0B,
                R630Jx4DEvent::Call4D1B00,
                R630Jx4DEvent::Call4F0E00,
                R630Jx4DEvent::Call4EFF00,
                R630Jx4DEvent::Call46C970 { x: 0x10, y: 0x20 },
            ]
        );
        ev.clear();
        let o = r630jx_4d1950_model(id, [1.0, 0.0, 0.0], true, [0x10, 0x20], 0, &mut ev);
        assert_eq!(o.vec, [-77.0, 0.0, 0.0]);
        assert_eq!(
            ev[ev.len() - 2],
            R630Jx4DEvent::Call522F70 { x: 0x10, y: 0x20 }
        );
        assert_eq!(
            ev[ev.len() - 1],
            R630Jx4DEvent::Call46C970 { x: 0x10, y: 0x20 }
        );
        let rot = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let o = r630jx_4d1950_model(rot, [1.0, 2.0, 3.0], false, [0, 0], 0, &mut ev);
        assert_eq!(o.vec, [154.0, -77.0, -231.0]);
        assert_eq!(o.v14[0], 77.0);
        assert_eq!(o.v15, rot);
    }
}
