//! Round 631 Batch KA -- dump-numeric alignment of 12 functions (462..474 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays body, the capstone disassembly of the exact
//! pinned ranges (a few decompiler gaps are corrected from the disassembly and noted
//! below) and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`; never
//! raw VA indexing).
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (5607 bytes total).  The
//! const tables below hold the dumped globals/immediates the models are driven by;
//! `R631KA_U32_OBS` records the observed value in each of the seven dumps in
//! `R631KA_DUMPS` order.  The tests are table-driven over those constants.

#![allow(dead_code)]

pub const R631KA_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R631KaFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R631KA_FUNCS: [R631KaFn; 12] = [
    R631KaFn {
        name: "sub_5318F0",
        ea: 0x005318F0,
        size: 462,
        sha256: "abf0937d520da8ec6674989421231353eb059e455b1f244af80894bfbea0fa1f",
        fnv64: 0x59C546B30E0D4F00,
        semantic: "ARGB8888->ARGB1555 point resample: a3=src rows (ecx), a4=src cols (ebx), a5=dst cols, a6=dst rows; row=chop(i*(a3/a6)), col accum f32 a4/a5 then chop; sentinel 0xFF00F800/0xFF00FB00 -> out=0,*a7=1; else hi bit (alpha>=0x80)->0x8000|R5<<10|G5<<5|B5; hi bit clear -> 0,*a7=1; return a6",
        test: "r631ka_5318f0_argb1555_resample",
    },
    R631KaFn {
        name: "sub_40B340",
        ea: 0x0040B340,
        size: 463,
        sha256: "337c5b1567bad5f5e3637dfa9fe66c3b9abaec0cba47fae9ba33cb79119f1989",
        fnv64: 0x110AEE0014B5FD79,
        semantic: "for i<661A84: match a1==661CC8[i]: 444820(0,&v17,&copy(5CCA30..38)) then span=2*(i/2)+2; if 7C4CF0: v8=span+v17, slot=v8>=65A9D0?v8-wrap:v8 else v5=v17-span, slot=v5<0?v5+wrap:v5; entry=64F1A4+84*slot; (i even)!=(5ACEB0>0) ? -(i68*f56) : i72*f60; *a3=v6*dbl_5914A0(0.5); a3[1]=0.5,a3[2]=0; return a3",
        test: "r631ka_40b340_slot_value",
    },
    R631KaFn {
        name: "sub_50BDD0",
        ea: 0x0050BDD0,
        size: 463,
        sha256: "d32a3f601bff6deac0769495e023ccf50a3013cebbaf8dcb9fd309ecb432f97c",
        fnv64: 0x45C9DF7959A73BFD,
        semantic: "phase=(f32)this[43C]*(1/30)+int[4E4]*0.1, clamp +-0.5 (byte[455]!=0: +-0.05); delta=853B5C-828F58; if |phase|!=0 && delta>0 && !(byte[4EC]&2): acc=this[994]+(delta*0.25)*phase (f32); wrap acc by +-1.0 loops; 546C50(acc)->36B copied to a2 and a3 (9 dwords); if 7C4CD4<=1: this[570]/[574] bitwise nonzero -> 547410(scale*0.025,ptr)",
        test: "r631ka_50bdd0_phase_advance",
    },
    R631KaFn {
        name: "sub_4943E0",
        ea: 0x004943E0,
        size: 464,
        sha256: "7e5a4642f0306a20661ec524d68247e05a667d7a51f2febc97b6f7a5070c025e",
        fnv64: 0x7680E9257CF701AD,
        semantic: "if byte8&1 return 0; mode=word[58]; if mode==1: w70=w0C+w64-w72, w6e=w0E-w74 else w70=w0C-w6A+207(0xCF); if (w68==0 || *ptr7C!=0) { mode1 -> rect(0,0,640,480); mode2 -> rect(w0C,w0E,w64,w66); mode0 -> no rect write } else rect(w70,w6e,w72,w74); 491A00(ptr78); i=*(u16*)(ptr78+0x18); while dword_68DB34[70*i]!=0: word_68DB5C[140*i]+=w0C; word_68DB5A[140*i]+=w0E; ++i; return 0",
        test: "r631ka_4943e0_layout_rect",
    },
    R631KaFn {
        name: "sub_534D90",
        ea: 0x00534D90,
        size: 464,
        sha256: "1369ddd59748f0fd9004e20fa2b3974c81a39b51025e9bbe565f082a72e6f31f",
        fnv64: 0xB508213929793F78,
        semantic: "if a3!=0: byte_8AA490[15*r+i]=(r<a1 && i<a2) for r<20,i<15; else if grid[a1][a2]!=0: for span=8;span!=0;span/=2 if a1+span<=20 && a2+span<=15 && every cell in [a1,a1+span)x[a2,a2+span) nonzero: clear block, return 32*span; return 0",
        test: "r631ka_534d90_occupancy_grid",
    },
    R631KaFn {
        name: "sub_429170",
        ea: 0x00429170,
        size: 467,
        sha256: "95f93b8115c88484757afcbe94d61c352529910b61d8e9f1f359e9aad9100995",
        fnv64: 0x3A27B5FB1FA0CF38,
        semantic: "v7=a1(level), n=a2 (1 from 429AC0); slots init only first (id0,score 100000); for i<681DD8: id=681DD4[i], s=4293F0(5CEF24,id+8,ecx); if s<75 insert at first j with s<slot[j].score (shift right); clear 5CEDF0[49*v7]; for i<n: if id!=0 write {id,score,score*score, i+37+(v7!=0)} at 5CED9C[49*v7+22+4*i], count++; return n",
        test: "r631ka_429170_rank_list",
    },
    R631KaFn {
        name: "sub_462630",
        ea: 0x00462630,
        size: 467,
        sha256: "a56f51c10230c35ad37ea40dc6921e2217ddee81892fef1bc3a1f45ff8c64f02",
        fnv64: 0xE1E6278A29EC888A,
        semantic: "index=(u32[5B21E4][+0x74]>>16); 451120(&7C4CE0,0,v18); 451150(&v18[index+13],0,v15); 462500;462BA0;462970; sprintf 681FE8 text 0x40E+':', 681F68 text 0x209+': '+453550(v15), 682068 text 0x200+': '+v16, 6820B8 text 0x20D+': '+v17; 7C4CEC=v17; 7C4CE8=(i16)52C680(); 7C4D00=v16; 5B2238[8]|=1; if 451060(&7C4B80,&7C4CE0,v14,0)!=0 && v14[2]!=-1 && 4530B0(v14)>0 -> &=~1; i=1,2: 5B2190[7*i+98][8]|=0x80; 453090(v15)->idx: 5B2190[7*idx+98][8]&=0x7f; 5057A0; return 0",
        test: "r631ka_462630_menu_refresh",
    },
    R631KaFn {
        name: "sub_5548A0",
        ea: 0x005548A0,
        size: 467,
        sha256: "5cf74893600b497804e59d4c702e4efb270c47d59e00038551b147a94a9c13a0",
        fnv64: 0x5CA2EE03F6A26B56,
        semantic: "pal=256 dwords A1133C -> bytes [byte2,byte1,byte0] per entry; for row in 0..256, col in 0..64: p=a1[col], a=p>>24; if a==0 out[row*256+col]=row; else q2=p2+(255-a)*palR/255 clamp255, q1=p1+(255-a)*palG/255, q0=p0+(255-a)*palB/255; out=5555E0(a<<24|q2<<16|q1<<8|q0); row stride 256; returns 768",
        test: "r631ka_5548a0_palette_lut",
    },
    R631KaFn {
        name: "sub_4915B0",
        ea: 0x004915B0,
        size: 470,
        sha256: "a501fe4f7f208600e0f135fa56c6462eb82371fabe74b1b50d9fa0af73252ba7",
        fnv64: 0x28C477F2300A1016,
        semantic: "start=*(i16*)(a1+0x18); max layer over j from start while 68DB34[70j]!=0 of 68DB42[70j]>>16; for layer=max..0: for j=start.. while present: if layer match: mark=(word[a1+0x1a] not 0xFFFF/100) && j==(dword[a1+0x16]>>16)+(dword[a1+0x18]>>16) && a5; cb=[e+0x44]; if cb!=0 && byte[e+8]>=0: tmp x,y; x+=word[a1+0x22]; y+=word[a1+0x24]; cb(e,mark); restore; return chop(a4)+1 (a3=0x3F7FFF00,a4=0x37800080 -> 1)",
        test: "r631ka_4915b0_layer_sweep",
    },
    R631KaFn {
        name: "sub_41E760",
        ea: 0x0041E760,
        size: 473,
        sha256: "c229329081523a092eb5b7a48b36730000ebef600dd5781fea1529e4fd4423bb",
        fnv64: 0x93CC3BC2733F4264,
        semantic: "41E6F0(); for i<7: 4F7340(); 5CD0A0[i]=0; if 82581C==0: buf=sprintf('%s%02da.can',prefix,0); while i<7 && 547DE0(buf)!=0: h=548540(buf,0); 5CD0A0[i]=h; for j<*(u16*)(h+4): 3 ints at h+8+20j scaled by f32 592010 (1/65536), f64 592018 (0.769230769), f32 592020 (65536) -> nearest-even; i++; sprintf(buf,'%s%02d.can',prefix,i); return i",
        test: "r631ka_41e760_can_loader",
    },
    R631KaFn {
        name: "sub_579A80",
        ea: 0x00579A80,
        size: 473,
        sha256: "d0c6112f87f719b438ebe6170d6c949cd84d7f5042c8b6fb14dadf016c4730c0",
        fnv64: 0x430F2E0823691ED5,
        semantic: "chunks via 5799D0: 0x88 data_off,0x8A v2,0x93 v21,0x85 v17,0x81 bits,0x82 channels(1),0x84 rate(22050),0x83 format,0x86 v20(-1),0x87 v19(-1),0x92 block_align+ptr v13,0xFE end; *v2=v14+a2; if block_align==2: srcfmt = fmt7->3, 9->4, 0&&bits16->0, 0&&bits8->2; ret=9E6D9C(channels,srcfmt,rate,v17,v20,v19,offset); *v21=ret; if ret!=0 *v13=3; return 8",
        test: "r631ka_579a80_wav_chunks",
    },
    R631KaFn {
        name: "sub_41FB30",
        ea: 0x0041FB30,
        size: 474,
        sha256: "87cb32b2ff21e13091049c6e2dc31f323f0c5a71ff07407a76bf0c54f15fe350",
        fnv64: 0xEBE48582853CC60D,
        semantic: "5AEC04: 7C3D0C==1->0, ==0->1; v5=7C3CDC; a1==2->5CEA74=1,a1'=0 else 5CEA74=0; if 5AEBF4|5AEBF8: r=54909C(-1); mask by (v5,a1'): (0,0)=0x808,(0,1)=0x804,(1,0)=0x802,(1,1)=0x801; arg=(r&mask)==mask ? mask|(5CEA74?0x20000:0) : -1; sw=549A40(arg,-1); if sw<0: 5AEBF4=5AEBF8=0 (ret r) else 42E560(); r=54909C(-1); return r; if flags both 0 return a1==2?1:7C3CDC",
        test: "r631ka_41fb30_switch",
    },
];

pub const R631KA_TOTAL_BYTES: u32 = 5607;

#[derive(Clone, Copy, Debug)]
pub struct R631KaObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R631KA_U32_OBS: &[R631KaObs] = &[
    R631KaObs {
        label: "531A7A",
        ea: 0x00531A7A,
        vals: [
            0xFF00F800, 0xFF00F800, 0xFF00F800, 0xFF00F800, 0xFF00F800, 0xFF00F800, 0xFF00F800,
        ],
    },
    R631KaObs {
        label: "531A96",
        ea: 0x00531A96,
        vals: [
            0xFF00FB00, 0xFF00FB00, 0xFF00FB00, 0xFF00FB00, 0xFF00FB00, 0xFF00FB00, 0xFF00FB00,
        ],
    },
    R631KaObs {
        label: "5319BE",
        ea: 0x005319BE,
        vals: [
            0x00F80000, 0x00F80000, 0x00F80000, 0x00F80000, 0x00F80000, 0x00F80000, 0x00F80000,
        ],
    },
    R631KaObs {
        label: "5319DF",
        ea: 0x005319DF,
        vals: [
            0x0000F800, 0x0000F800, 0x0000F800, 0x0000F800, 0x0000F800, 0x0000F800, 0x0000F800,
        ],
    },
    R631KaObs {
        label: "5CCA30",
        ea: 0x005CCA30,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "5CCA34",
        ea: 0x005CCA34,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "5CCA38",
        ea: 0x005CCA38,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "661A84",
        ea: 0x00661A84,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "661CC8",
        ea: 0x00661CC8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "7C4CF0",
        ea: 0x007C4CF0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "5ACEB0",
        ea: 0x005ACEB0,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0x00000001, 0xFFFFFFFF,
        ],
    },
    R631KaObs {
        label: "65A9D0",
        ea: 0x0065A9D0,
        vals: [
            0x0000043F, 0x0000043F, 0x0000043F, 0x0000043F, 0x0000043F, 0x00000000, 0x0000043F,
        ],
    },
    R631KaObs {
        label: "64F1A4",
        ea: 0x0064F1A4,
        vals: [
            0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0x00000000, 0x0322702C,
        ],
    },
    R631KaObs {
        label: "5914A0_LO",
        ea: 0x005914A0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "5914A0_HI",
        ea: 0x005914A4,
        vals: [
            0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000,
        ],
    },
    R631KaObs {
        label: "7C4CD4",
        ea: 0x007C4CD4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "828F58",
        ea: 0x00828F58,
        vals: [
            0x0000022E, 0x000001D1, 0x000001D3, 0x0000029C, 0x000002A1, 0x00000000, 0x000001D6,
        ],
    },
    R631KaObs {
        label: "853B5C",
        ea: 0x00853B5C,
        vals: [
            0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6,
        ],
    },
    R631KaObs {
        label: "59E307",
        ea: 0x0059E307,
        vals: [
            0x3D088889, 0x3D088889, 0x3D088889, 0x3D088889, 0x3D088889, 0x3D088889, 0x3D088889,
        ],
    },
    R631KaObs {
        label: "59E317",
        ea: 0x0059E317,
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R631KaObs {
        label: "59E31B",
        ea: 0x0059E31B,
        vals: [
            0xBF000000, 0xBF000000, 0xBF000000, 0xBF000000, 0xBF000000, 0xBF000000, 0xBF000000,
        ],
    },
    R631KaObs {
        label: "59E31F",
        ea: 0x0059E31F,
        vals: [
            0x3D4CCCCD, 0x3D4CCCCD, 0x3D4CCCCD, 0x3D4CCCCD, 0x3D4CCCCD, 0x3D4CCCCD, 0x3D4CCCCD,
        ],
    },
    R631KaObs {
        label: "59E323",
        ea: 0x0059E323,
        vals: [
            0xBD4CCCCD, 0xBD4CCCCD, 0xBD4CCCCD, 0xBD4CCCCD, 0xBD4CCCCD, 0xBD4CCCCD, 0xBD4CCCCD,
        ],
    },
    R631KaObs {
        label: "59E32F",
        ea: 0x0059E32F,
        vals: [
            0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000,
        ],
    },
    R631KaObs {
        label: "59E30F_LO",
        ea: 0x0059E30F,
        vals: [
            0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A,
        ],
    },
    R631KaObs {
        label: "59E30F_HI",
        ea: 0x0059E313,
        vals: [
            0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999,
        ],
    },
    R631KaObs {
        label: "59E327_LO",
        ea: 0x0059E327,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "59E327_HI",
        ea: 0x0059E32B,
        vals: [
            0x3FD00000, 0x3FD00000, 0x3FD00000, 0x3FD00000, 0x3FD00000, 0x3FD00000, 0x3FD00000,
        ],
    },
    R631KaObs {
        label: "59E337_LO",
        ea: 0x0059E337,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "59E337_HI",
        ea: 0x0059E33B,
        vals: [
            0xBFF00000, 0xBFF00000, 0xBFF00000, 0xBFF00000, 0xBFF00000, 0xBFF00000, 0xBFF00000,
        ],
    },
    R631KaObs {
        label: "59E33F_LO",
        ea: 0x0059E33F,
        vals: [
            0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A,
        ],
    },
    R631KaObs {
        label: "59E33F_HI",
        ea: 0x0059E343,
        vals: [
            0x3F999999, 0x3F999999, 0x3F999999, 0x3F999999, 0x3F999999, 0x3F999999, 0x3F999999,
        ],
    },
    R631KaObs {
        label: "68DB34",
        ea: 0x0068DB34,
        vals: [
            0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000006, 0x00000004,
        ],
    },
    R631KaObs {
        label: "68DB5A",
        ea: 0x0068DB5A,
        vals: [
            0x0140000A, 0x0140000A, 0x0140000A, 0x0140000A, 0x0140000A, 0x0006005A, 0x0140000A,
        ],
    },
    R631KaObs {
        label: "68DB5C",
        ea: 0x0068DB5C,
        vals: [
            0x00640140, 0x00640140, 0x00640140, 0x00640140, 0x00640140, 0x00990006, 0x00640140,
        ],
    },
    R631KaObs {
        label: "68DB40",
        ea: 0x0068DB40,
        vals: [
            0x000A0140, 0x000A0140, 0x000A0140, 0x000A0140, 0x000A0140, 0x005A0006, 0x000A0140,
        ],
    },
    R631KaObs {
        label: "68DB42",
        ea: 0x0068DB42,
        vals: [
            0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0006005A, 0x0000000A,
        ],
    },
    R631KaObs {
        label: "68DB78",
        ea: 0x0068DB78,
        vals: [
            0x004AAC80, 0x004AAC80, 0x004AAC80, 0x004AAC80, 0x004AAC80, 0x004AB8C0, 0x004AAC80,
        ],
    },
    R631KaObs {
        label: "68DC4C",
        ea: 0x0068DC4C,
        vals: [
            0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006,
        ],
    },
    R631KaObs {
        label: "68DC72",
        ea: 0x0068DC72,
        vals: [
            0x003001B5, 0x003001B5, 0x003001B5, 0x003001B5, 0x003001B5, 0x0006005A, 0x003001B5,
        ],
    },
    R631KaObs {
        label: "68DC74",
        ea: 0x0068DC74,
        vals: [
            0x00650030, 0x00650030, 0x00650030, 0x00650030, 0x00650030, 0x00990006, 0x00650030,
        ],
    },
    R631KaObs {
        label: "8AA490",
        ea: 0x008AA490,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "681DD4",
        ea: 0x00681DD4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "681DD8",
        ea: 0x00681DD8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "5CEDF0",
        ea: 0x005CEDF0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "5CED9C",
        ea: 0x005CED9C,
        vals: [
            0x00000004, 0x00000004, 0x00000004, 0x00000003, 0x00000003, 0x00000000, 0x00000004,
        ],
    },
    R631KaObs {
        label: "5CEF24",
        ea: 0x005CEF24,
        vals: [
            0xC29F7FC3, 0xC29FAE4B, 0xC29FAE4B, 0xC29F120E, 0xC29F0C14, 0x00000000, 0xC29FAE4B,
        ],
    },
    R631KaObs {
        label: "5B21E4",
        ea: 0x005B21E4,
        vals: [
            0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C,
        ],
    },
    R631KaObs {
        label: "5B2190",
        ea: 0x005B2190,
        vals: [
            0x0069F564, 0x0069F564, 0x0069F564, 0x0069F564, 0x0069F564, 0x0069F564, 0x0069F564,
        ],
    },
    R631KaObs {
        label: "5B2238",
        ea: 0x005B2238,
        vals: [
            0x0069F9C4, 0x0069F9C4, 0x0069F9C4, 0x0069F9C4, 0x0069F9C4, 0x0069F9C4, 0x0069F9C4,
        ],
    },
    R631KaObs {
        label: "7C4B80",
        ea: 0x007C4B80,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KaObs {
        label: "7C4CE0",
        ea: 0x007C4CE0,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KaObs {
        label: "7C4CE8",
        ea: 0x007C4CE8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "7C4CEC",
        ea: 0x007C4CEC,
        vals: [
            0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002,
        ],
    },
    R631KaObs {
        label: "7C4D00",
        ea: 0x007C4D00,
        vals: [
            0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007,
        ],
    },
    R631KaObs {
        label: "462695",
        ea: 0x00462695,
        vals: [
            0x0000040E, 0x0000040E, 0x0000040E, 0x0000040E, 0x0000040E, 0x0000040E, 0x0000040E,
        ],
    },
    R631KaObs {
        label: "4626BE",
        ea: 0x004626BE,
        vals: [
            0x00000209, 0x00000209, 0x00000209, 0x00000209, 0x00000209, 0x00000209, 0x00000209,
        ],
    },
    R631KaObs {
        label: "4626E2",
        ea: 0x004626E2,
        vals: [
            0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200,
        ],
    },
    R631KaObs {
        label: "462706",
        ea: 0x00462706,
        vals: [
            0x0000020D, 0x0000020D, 0x0000020D, 0x0000020D, 0x0000020D, 0x0000020D, 0x0000020D,
        ],
    },
    R631KaObs {
        label: "5B2334",
        ea: 0x005B2334,
        vals: [
            0x006A1A94, 0x006A1A94, 0x006A1A94, 0x006A1A94, 0x006A1A94, 0x006A1A94, 0x006A1A94,
        ],
    },
    R631KaObs {
        label: "5B2350",
        ea: 0x005B2350,
        vals: [
            0x006A1BAC, 0x006A1BAC, 0x006A1BAC, 0x006A1BAC, 0x006A1BAC, 0x006A1BAC, 0x006A1BAC,
        ],
    },
    R631KaObs {
        label: "6A1A9C",
        ea: 0x006A1A9C,
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
        ],
    },
    R631KaObs {
        label: "6A1AB4",
        ea: 0x006A1AB4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "69F9CC",
        ea: 0x0069F9CC,
        vals: [
            0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040,
        ],
    },
    R631KaObs {
        label: "A1133C[0]",
        ea: 0x00A1133C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00FFFFFF, 0x00000000,
        ],
    },
    R631KaObs {
        label: "A1133C[1]",
        ea: 0x00A11340,
        vals: [
            0x1F000000, 0x1F000000, 0x1F000000, 0x1F000000, 0x1F000000, 0x11FFFFFF, 0x1F000000,
        ],
    },
    R631KaObs {
        label: "A1133C[2]",
        ea: 0x00A11344,
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x22FFFFFF, 0x3F000000,
        ],
    },
    R631KaObs {
        label: "A1133C[3]",
        ea: 0x00A11348,
        vals: [
            0x5F000000, 0x5F000000, 0x5F000000, 0x5F000000, 0x5F000000, 0x33FFFFFF, 0x5F000000,
        ],
    },
    R631KaObs {
        label: "A1133C[4]",
        ea: 0x00A1134C,
        vals: [
            0x7F000000, 0x7F000000, 0x7F000000, 0x7F000000, 0x7F000000, 0x44FFFFFF, 0x7F000000,
        ],
    },
    R631KaObs {
        label: "A1133C[5]",
        ea: 0x00A11350,
        vals: [
            0x9F000000, 0x9F000000, 0x9F000000, 0x9F000000, 0x9F000000, 0x55FFFFFF, 0x9F000000,
        ],
    },
    R631KaObs {
        label: "A1133C[6]",
        ea: 0x00A11354,
        vals: [
            0xBF000000, 0xBF000000, 0xBF000000, 0xBF000000, 0xBF000000, 0x66FFFFFF, 0xBF000000,
        ],
    },
    R631KaObs {
        label: "A1133C[7]",
        ea: 0x00A11358,
        vals: [
            0xDF000000, 0xDF000000, 0xDF000000, 0xDF000000, 0xDF000000, 0x77FFFFFF, 0xDF000000,
        ],
    },
    R631KaObs {
        label: "82581C",
        ea: 0x0082581C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "592010",
        ea: 0x00592010,
        vals: [
            0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000,
        ],
    },
    R631KaObs {
        label: "592018_LO",
        ea: 0x00592018,
        vals: [
            0xD89D89D9, 0xD89D89D9, 0xD89D89D9, 0xD89D89D9, 0xD89D89D9, 0xD89D89D9, 0xD89D89D9,
        ],
    },
    R631KaObs {
        label: "592018_HI",
        ea: 0x0059201C,
        vals: [
            0x3FE89D89, 0x3FE89D89, 0x3FE89D89, 0x3FE89D89, 0x3FE89D89, 0x3FE89D89, 0x3FE89D89,
        ],
    },
    R631KaObs {
        label: "592020",
        ea: 0x00592020,
        vals: [
            0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000,
        ],
    },
    R631KaObs {
        label: "5CD0A0",
        ea: 0x005CD0A0,
        vals: [
            0x05C35B20, 0x032A5B20, 0x03355B20, 0x032C5B20, 0x032A5B20, 0x00000000, 0x03225B20,
        ],
    },
    R631KaObs {
        label: "5CD0A4",
        ea: 0x005CD0A4,
        vals: [
            0x05C35F38, 0x032A5F38, 0x03355F38, 0x032C5F38, 0x032A5F38, 0x00000000, 0x03225F38,
        ],
    },
    R631KaObs {
        label: "5CD0A8",
        ea: 0x005CD0A8,
        vals: [
            0x05C36288, 0x032A6288, 0x03356288, 0x032C6288, 0x032A6288, 0x00000000, 0x03226288,
        ],
    },
    R631KaObs {
        label: "5CD0AC",
        ea: 0x005CD0AC,
        vals: [
            0x05C36318, 0x032A6318, 0x03356318, 0x032C6318, 0x032A6318, 0x00000000, 0x03226318,
        ],
    },
    R631KaObs {
        label: "5CD0B0",
        ea: 0x005CD0B0,
        vals: [
            0x05C36488, 0x032A6488, 0x03356488, 0x032C6488, 0x032A6488, 0x00000000, 0x03226488,
        ],
    },
    R631KaObs {
        label: "5CD0B4",
        ea: 0x005CD0B4,
        vals: [
            0x05C368A0, 0x032A68A0, 0x033568A0, 0x032C68A0, 0x032A68A0, 0x00000000, 0x032268A0,
        ],
    },
    R631KaObs {
        label: "5CD0B8",
        ea: 0x005CD0B8,
        vals: [
            0x05C36CB8, 0x032A6CB8, 0x03356CB8, 0x032C6CB8, 0x032A6CB8, 0x00000000, 0x03226CB8,
        ],
    },
    R631KaObs {
        label: "9E6D9C",
        ea: 0x009E6D9C,
        vals: [
            0x1BEF2FEC, 0x1BE22FEC, 0x1BE22FEC, 0x1BE32FEC, 0x1BE12FEC, 0x1C0B2FEC, 0x19262FEC,
        ],
    },
    R631KaObs {
        label: "7C3D0C",
        ea: 0x007C3D0C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "7C3CDC",
        ea: 0x007C3CDC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "5AEC04",
        ea: 0x005AEC04,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KaObs {
        label: "5CEA74",
        ea: 0x005CEA74,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KaObs {
        label: "5AEBF4",
        ea: 0x005AEBF4,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KaObs {
        label: "5AEBF8",
        ea: 0x005AEBF8,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KaObs {
        label: "41FBC6",
        ea: 0x0041FBC6,
        vals: [
            0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000808,
        ],
    },
    R631KaObs {
        label: "41FC11",
        ea: 0x0041FC11,
        vals: [
            0x00000804, 0x00000804, 0x00000804, 0x00000804, 0x00000804, 0x00000804, 0x00000804,
        ],
    },
    R631KaObs {
        label: "41FC5C",
        ea: 0x0041FC5C,
        vals: [
            0x00000802, 0x00000802, 0x00000802, 0x00000802, 0x00000802, 0x00000802, 0x00000802,
        ],
    },
    R631KaObs {
        label: "41FCA5",
        ea: 0x0041FCA5,
        vals: [
            0x00000801, 0x00000801, 0x00000801, 0x00000801, 0x00000801, 0x00000801, 0x00000801,
        ],
    },
    R631KaObs {
        label: "41FBE9",
        ea: 0x0041FBE9,
        vals: [
            0x00020808, 0x00020808, 0x00020808, 0x00020808, 0x00020808, 0x00020808, 0x00020808,
        ],
    },
    R631KaObs {
        label: "41FC34",
        ea: 0x0041FC34,
        vals: [
            0x00020804, 0x00020804, 0x00020804, 0x00020804, 0x00020804, 0x00020804, 0x00020804,
        ],
    },
    R631KaObs {
        label: "41FC7F",
        ea: 0x0041FC7F,
        vals: [
            0x00020802, 0x00020802, 0x00020802, 0x00020802, 0x00020802, 0x00020802, 0x00020802,
        ],
    },
    R631KaObs {
        label: "41FCC8",
        ea: 0x0041FCC8,
        vals: [
            0x00020801, 0x00020801, 0x00020801, 0x00020801, 0x00020801, 0x00020801, 0x00020801,
        ],
    },
    R631KaObs {
        label: "6A1BB4",
        ea: 0x006A1BB4,
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
        ],
    },
    R631KaObs {
        label: "68DC90",
        ea: 0x0068DC90,
        vals: [
            0x004AB8C0, 0x004AB8C0, 0x004AB8C0, 0x004AB8C0, 0x004AB8C0, 0x004AB8C0, 0x004AB8C0,
        ],
    },
    R631KaObs {
        label: "68DC5A",
        ea: 0x0068DC5A,
        vals: [
            0x000001B8, 0x000001B8, 0x000001B8, 0x000001B8, 0x000001B8, 0x0006005A, 0x000001B8,
        ],
    },
    R631KaObs {
        label: "68DC54",
        ea: 0x0068DC54,
        vals: [
            0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040,
        ],
    },
    R631KaObs {
        label: "68DC58",
        ea: 0x0068DC58,
        vals: [
            0x01B80040, 0x01B80040, 0x01B80040, 0x01B80040, 0x01B80040, 0x005A0006, 0x01B80040,
        ],
    },
];

// ---------------------------------------------------------------------------
// sub_5318F0 (462 B): ARGB8888 -> ARGB1555 point-sampled resampler
// ---------------------------------------------------------------------------

pub const R631KA_5318F0_SENTINEL_A: u32 = 0xFF00_F800;
pub const R631KA_5318F0_SENTINEL_B: u32 = 0xFF00_FB00;

/// One texel: returns (ARGB1555 word, transparent/tainted flag).
pub fn r631ka_5318f0_texel(p: u32) -> (u16, bool) {
    if p == R631KA_5318F0_SENTINEL_A || p == R631KA_5318F0_SENTINEL_B {
        return (0, true);
    }
    let alpha = (p >> 31) & 1;
    let r = (p & 0x00F8_0000) >> 19;
    let g = (p & 0x0000_F800) >> 11;
    let b = (p & 0x0000_00F8) >> 3;
    let word = ((alpha << 15) | (r << 10) | (g << 5) | b) as u16;
    if alpha == 0 {
        (0, true)
    } else {
        (word, false)
    }
}

/// `a3`=src rows, `a4`=src cols, `a5`=dst cols, `a6`=dst rows.  Both the row index
/// and the accumulated column index are chopped (546C28 sets x87 RC=3) from f32.
pub fn r631ka_5318f0_convert(
    src: &[u32],
    src_rows: u32,
    src_cols: u32,
    dst_cols: u32,
    dst_rows: u32,
) -> (Vec<u16>, bool) {
    let mut out = Vec::with_capacity((dst_cols * dst_rows) as usize);
    let mut tainted = false;
    if dst_rows == 0 || dst_cols == 0 {
        return (out, tainted);
    }
    let step_y = src_rows as f32 / dst_rows as f32;
    let step_x = src_cols as f32 / dst_cols as f32;
    for i in 0..dst_rows {
        let row = ((i as f32) * step_y) as i32;
        let row_base = row * src_cols as i32;
        let mut acc = 0.0f32;
        for _ in 0..dst_cols {
            let col = acc as i32;
            let p = src[(row_base + col) as usize];
            let (w, t) = r631ka_5318f0_texel(p);
            out.push(w);
            tainted |= t;
            acc += step_x;
        }
    }
    (out, tainted)
}

pub const R631KA_5318F0_TEXELS: &[(u32, u16, bool)] = &[
    (0xFFFF_FFFF, 0xFFFF, false),
    (0x8000_0000, 0x8000, false),
    (0x80FF_0000, 0xFC00, false),
    (0x8000_F800, 0x83E0, false),
    (0x8000_00F8, 0x801F, false),
    (0x7FFF_FFFF, 0, true),
    (0x0000_0000, 0, true),
    (0xFF00_F800, 0, true),
    (0xFF00_FB00, 0, true),
    (0x00FF_0000, 0, true),
];

// ---------------------------------------------------------------------------
// sub_40B340 (463 B): racer slot lookup / sign value
// ---------------------------------------------------------------------------

pub const R631KA_40B340_WRAP: i32 = 0x43F; // 1087 (65A9D0 in 6/7 dumps, 0 in dialog)

/// `(f32 @64F1A4+56, f32 @+60, i32 @+68, i32 @+72)` for entry 0 of each dump;
/// the dialog dump has 64F1A4 == 0 so its row is zero.
pub const R631KA_40B340_ENTRY0: [(f32, f32, i32, i32); 7] = [
    (4.5, 4.5, 1, 1),
    (4.5, 4.5, 1, 1),
    (4.5, 4.5, 1, 1),
    (4.5, 4.5, 1, 1),
    (4.5, 4.5, 1, 1),
    (0.0, 0.0, 0, 0),
    (4.5, 4.5, 1, 1),
];

pub const R631KA_40B340_TAIL: [f32; 3] = [0.0, 0.5, 0.0];

/// `v7 = 2*(i/2) + 2`; forward (7C4CF0 != 0) adds v17 and subtracts the wrap once;
/// reverse subtracts v7 from v17 and adds the wrap when negative.
pub fn r631ka_40b340_route(i: i32, offset: i32, wrap: i32, forward: bool) -> i32 {
    let span = 2 * (i / 2) + 2;
    if forward {
        let v8 = span + offset;
        if v8 >= wrap {
            v8 - wrap
        } else {
            v8
        }
    } else {
        let v5 = offset - span;
        if v5 < 0 {
            v5 + wrap
        } else {
            v5
        }
    }
}

/// Even index vs sign of 5ACEB0 chooses `-(i68*f56)` or `(i72*f60)`; both are then
/// multiplied by dbl_5914A0 (0.5).
pub fn r631ka_40b340_value(
    i: i32,
    f56: f32,
    f60: f32,
    i68: i32,
    i72: i32,
    neg5ace: bool,
    scale: f64,
) -> f32 {
    let sign_flip = (i % 2 == 0) != neg5ace;
    let v6 = if sign_flip {
        -((i68 as f64) * (f56 as f64))
    } else {
        (i72 as f64) * (f60 as f64)
    };
    (v6 * scale) as f32
}

pub fn r631ka_40b340_match(a1: i32, ids: &[i32]) -> Option<usize> {
    // the original loop has no break: a later match overwrites the earlier result.
    ids.iter().rposition(|&id| id == a1)
}

pub fn r631ka_40b340_compute(
    a1: i32,
    ids: &[i32],
    offset: i32,
    wrap: i32,
    forward: bool,
    neg5ace: bool,
    f56: f32,
    f60: f32,
    i68: i32,
    i72: i32,
    scale: f64,
) -> Option<(i32, [f32; 3])> {
    let i = r631ka_40b340_match(a1, ids)?;
    let slot = r631ka_40b340_route(i as i32, offset, wrap, forward);
    let first = r631ka_40b340_value(i as i32, f56, f60, i68, i72, neg5ace, scale);
    Some((slot, [first, 0.5, 0.0]))
}

// ---------------------------------------------------------------------------
// sub_50BDD0 (463 B): phase accumulator + wrapped [-1, 1] value
// ---------------------------------------------------------------------------

pub const R631KA_50BDD0_F307: f32 = f32::from_bits(0x3D08_8889); // 0.033333335
pub const R631KA_50BDD0_F317: f32 = f32::from_bits(0x3F00_0000); // 0.5
pub const R631KA_50BDD0_F31B: f32 = f32::from_bits(0xBF00_0000); // -0.5
pub const R631KA_50BDD0_F31F: f32 = f32::from_bits(0x3D4C_CCCD); // 0.05
pub const R631KA_50BDD0_F323: f32 = f32::from_bits(0xBD4C_CCCD); // -0.05
pub const R631KA_50BDD0_F32F: f32 = f32::from_bits(0xBF80_0000); // -1.0
pub const R631KA_50BDD0_D30F: f64 = f64::from_bits(0x3FB9_9999_9999_999A); // 0.1
pub const R631KA_50BDD0_D327: f64 = f64::from_bits(0x3FD0_0000_0000_0000); // 0.25
pub const R631KA_50BDD0_D337: f64 = f64::from_bits(0xBFF0_0000_0000_0000); // -1.0
pub const R631KA_50BDD0_D33F: f64 = f64::from_bits(0x3F99_9999_9999_999A); // 0.025

#[derive(Clone, Copy, Debug)]
pub struct R631Ka50Case {
    pub f43c: f32,
    pub i4e4: i32,
    pub narrow: bool,
    pub delta: i32,
    pub flags: u8,
    pub acc: f32,
    pub out_bits: u32,
}

pub fn r631ka_50bdd0_wrap(mut v: f32) -> f32 {
    while v > 1.0 {
        v += R631KA_50BDD0_F32F;
    }
    while v < -1.0 {
        v += 1.0;
    }
    v
}

pub fn r631ka_50bdd0_clamp(v: f32, narrow: bool) -> f32 {
    let (lo, hi) = if narrow {
        (R631KA_50BDD0_F323, R631KA_50BDD0_F31F)
    } else {
        (R631KA_50BDD0_F31B, R631KA_50BDD0_F317)
    };
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// `this[+994]` is the accumulator; when delta>0, `this[4EC]&2 == 0` and the clamped
/// phase is non-zero, add `delta * 0.25 * phase` to it, then wrap the accumulator.
pub fn r631ka_50bdd0_advance(
    f43c: f32,
    i4e4: i32,
    narrow: bool,
    delta: i32,
    flags4ec: u8,
    acc: f32,
) -> f32 {
    let raw =
        ((f43c as f64) * (R631KA_50BDD0_F307 as f64) + (i4e4 as f64) * R631KA_50BDD0_D30F) as f32;
    let v = r631ka_50bdd0_clamp(raw, narrow);
    let mut a = acc;
    if (v.to_bits() & 0x7FFF_FFFF) != 0 && delta > 0 && (flags4ec & 2) == 0 {
        a = ((a as f64) + (delta as f64) * R631KA_50BDD0_D327 * (v as f64)) as f32;
    }
    r631ka_50bdd0_wrap(a)
}

/// Post 546C50 branch: when 7C4CD4 <= 1, fields +570 and +574 (bitwise non-zero)
/// each call 547410(scale*0.025, ptr).  None = no call.
pub fn r631ka_50bdd0_tail(seven_cd4: u32, v570: f32, v574: f32) -> [Option<f32>; 2] {
    if seven_cd4 > 1 {
        return [None, None];
    }
    let a = if (v570.to_bits() & 0x7FFF_FFFF) != 0 {
        Some(((v570 as f64) * R631KA_50BDD0_D33F) as f32)
    } else {
        None
    };
    let b = if (v574.to_bits() & 0x7FFF_FFFF) != 0 {
        Some(((v574 as f64) * R631KA_50BDD0_D33F) as f32)
    } else {
        None
    };
    [a, b]
}

pub const R631KA_50BDD0_CASES: &[R631Ka50Case] = &[
    R631Ka50Case {
        f43c: 0.0,
        i4e4: 0,
        narrow: false,
        delta: 1,
        flags: 0,
        acc: 0.0,
        out_bits: 0x0000_0000,
    },
    R631Ka50Case {
        f43c: 15.0,
        i4e4: 0,
        narrow: false,
        delta: 1,
        flags: 0,
        acc: 0.0,
        out_bits: 0x3E00_0000,
    },
    R631Ka50Case {
        f43c: -15.0,
        i4e4: 0,
        narrow: false,
        delta: 0,
        flags: 0,
        acc: -0.5,
        out_bits: 0xBF00_0000,
    },
    R631Ka50Case {
        f43c: 30.0,
        i4e4: 0,
        narrow: false,
        delta: 1,
        flags: 0,
        acc: 0.0,
        out_bits: 0x3E00_0000,
    },
    R631Ka50Case {
        f43c: 3.0,
        i4e4: 0,
        narrow: true,
        delta: 1,
        flags: 0,
        acc: 0.0,
        out_bits: 0x3C4C_CCCD,
    },
    R631Ka50Case {
        f43c: 0.0,
        i4e4: 1,
        narrow: false,
        delta: 1,
        flags: 0,
        acc: 0.0,
        out_bits: 0x3CCC_CCCD,
    },
    R631Ka50Case {
        f43c: 0.0,
        i4e4: 1,
        narrow: false,
        delta: 1,
        flags: 0,
        acc: 0.9,
        out_bits: 0x3F6C_CCCC,
    },
    R631Ka50Case {
        f43c: 12.0,
        i4e4: 0,
        narrow: false,
        delta: 4,
        flags: 0,
        acc: 0.0,
        out_bits: 0x3ECC_CCCE,
    },
    R631Ka50Case {
        f43c: 12.0,
        i4e4: 0,
        narrow: false,
        delta: 4,
        flags: 2,
        acc: 0.0,
        out_bits: 0,
    },
    R631Ka50Case {
        f43c: 0.0,
        i4e4: 0,
        narrow: false,
        delta: 1,
        flags: 0,
        acc: 1.25,
        out_bits: 0x3E80_0000,
    },
    R631Ka50Case {
        f43c: 0.0,
        i4e4: 0,
        narrow: false,
        delta: 1,
        flags: 0,
        acc: -1.25,
        out_bits: 0xBE80_0000,
    },
    R631Ka50Case {
        f43c: 1.0,
        i4e4: 0,
        narrow: false,
        delta: 1,
        flags: 0,
        acc: 0.9,
        out_bits: 0x3F68_8888,
    },
    R631Ka50Case {
        f43c: 12.0,
        i4e4: 0,
        narrow: false,
        delta: 1,
        flags: 0,
        acc: 0.9,
        out_bits: 0x3F80_0000,
    },
    R631Ka50Case {
        f43c: 12.0,
        i4e4: 0,
        narrow: false,
        delta: 2,
        flags: 0,
        acc: 0.9,
        out_bits: 0x3DCC_CCD0,
    },
];

// ---------------------------------------------------------------------------
// sub_4943E0 (464 B): panel rectangle recompute + header-field shift loop
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631KaRect {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Ka494Plan {
    pub w70: u16,
    pub w6e: Option<u16>,
    pub rect: Option<R631KaRect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Ka68Slot {
    pub present: bool,
    pub w5a: u16,
    pub w5c: u16,
}

pub fn r631ka_4943e0_plan(
    flag8: u8,
    mode58: u16,
    x0c: u16,
    y0e: u16,
    w64: u16,
    h66: u16,
    w68: u16,
    w6a: u16,
    w72: u16,
    h74: u16,
    ptr7c_nonzero: bool,
) -> Option<R631Ka494Plan> {
    if flag8 & 1 != 0 {
        return None;
    }
    let w70;
    let mut w6e = None;
    if mode58 == 1 {
        w70 = x0c.wrapping_add(w64).wrapping_sub(w72);
        w6e = Some(y0e.wrapping_sub(h74));
    } else {
        w70 = x0c.wrapping_sub(w6a).wrapping_add(0xCF);
    }
    let rect = if w68 == 0 || ptr7c_nonzero {
        match mode58 {
            1 => Some(R631KaRect {
                x: 0,
                y: 0,
                w: 640,
                h: 480,
            }),
            2 => Some(R631KaRect {
                x: x0c,
                y: y0e,
                w: w64,
                h: h66,
            }),
            _ => None,
        }
    } else {
        // direct copy; the mode!=1 stale w6e case is not modelled (0 placeholder)
        Some(R631KaRect {
            x: w70,
            y: w6e.unwrap_or(0),
            w: w72,
            h: h74,
        })
    };
    Some(R631Ka494Plan { w70, w6e, rect })
}

/// While 68DB34[70*i] != 0: word_68DB5C[140*i] += dx (w0c), word_68DB5A[140*i] += dy
/// (w0e).  Returns the number of visited slots.
pub fn r631ka_4943e0_shift(slots: &mut [R631Ka68Slot], start: usize, dx: u16, dy: u16) -> usize {
    let mut i = start;
    while i < slots.len() && slots[i].present {
        slots[i].w5c = slots[i].w5c.wrapping_add(dx);
        slots[i].w5a = slots[i].w5a.wrapping_add(dy);
        i += 1;
    }
    i - start
}

// ---------------------------------------------------------------------------
// sub_534D90 (464 B): 20x15 occupancy grid fill / largest-square probe
// ---------------------------------------------------------------------------

pub const R631KA_534D90_ROWS: usize = 20;
pub const R631KA_534D90_COLS: usize = 15;

pub fn r631ka_534d90_fill(a1: i32, a2: i32) -> [[u8; 15]; 20] {
    let mut grid = [[0u8; 15]; 20];
    for r in 0..20 {
        for c in 0..15 {
            grid[r][c] = u8::from((r as i32) < a1 && (c as i32) < a2);
        }
    }
    grid
}

pub fn r631ka_534d90_probe(grid: &mut [[u8; 15]; 20], a1: i32, a2: i32) -> u32 {
    if a1 < 0 || a2 < 0 || a1 >= 20 || a2 >= 15 || grid[a1 as usize][a2 as usize] == 0 {
        return 0;
    }
    let mut span = 8i32;
    while span != 0 {
        if a1 + span <= 20 && a2 + span <= 15 {
            let mut all = true;
            'rows: for r in a1..a1 + span {
                for c in a2..a2 + span {
                    if grid[r as usize][c as usize] == 0 {
                        all = false;
                        break 'rows;
                    }
                }
            }
            if all {
                for r in a1..a1 + span {
                    for c in a2..a2 + span {
                        grid[r as usize][c as usize] = 0;
                    }
                }
                return (32 * span) as u32;
            }
        }
        span /= 2;
    }
    0
}

// ---------------------------------------------------------------------------
// sub_429170 (467 B): top-1 candidate rank list builder
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Ka429Slot {
    pub id: i32,
    pub score: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Ka429Record {
    pub id: i32,
    pub score: i32,
    pub score_sq: i32,
    pub tag: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R631Ka429Plan {
    pub slots: Vec<R631Ka429Slot>,
    pub records: Vec<R631Ka429Record>,
    pub count: u32,
    pub ret: usize,
}

/// `n` is `a2` (=1 from 429AC0); only slot 0 is initialised in the original, so the
/// model is only meaningful at n=1.  `scores[i]` is the 4293F0 result for items[i].
pub fn r631ka_429170_rank(v7: u32, n: usize, items: &[i32], scores: &[i32]) -> R631Ka429Plan {
    assert_eq!(items.len(), scores.len());
    let mut slots = vec![R631Ka429Slot { id: 0, score: 0 }; n];
    if n > 0 {
        slots[0].score = 100_000;
    }
    for (&id, &sc) in items.iter().zip(scores.iter()) {
        if sc < 75 {
            for j in 0..n {
                if sc < slots[j].score {
                    for k in (j + 1..n).rev() {
                        slots[k] = slots[k - 1];
                    }
                    slots[j] = R631Ka429Slot { id, score: sc };
                    break;
                }
            }
        }
    }
    let tag_base = if v7 == 0 { 37 } else { 38 };
    let mut records = Vec::new();
    for (i, s) in slots.iter().enumerate() {
        if s.id != 0 {
            records.push(R631Ka429Record {
                id: s.id,
                score: s.score,
                score_sq: s.score.wrapping_mul(s.score),
                tag: i as i32 + tag_base,
            });
        }
    }
    let count = records.len() as u32;
    R631Ka429Plan {
        slots,
        records,
        count,
        ret: n,
    }
}

// ---------------------------------------------------------------------------
// sub_462630 (467 B): menu/record text refresh driver
// ---------------------------------------------------------------------------

pub const R631KA_462630_TEXT: [u32; 4] = [0x40E, 0x209, 0x200, 0x20D];
pub const R631KA_462630_FMT: [&str; 4] = ["%s:", "%s: %s", "%s: %d", "%s: %d"];
pub const R631KA_462630_DST: [u32; 4] = [0x681FE8, 0x681F68, 0x682068, 0x6820B8];
pub const R631KA_462630_CALL_ORDER: [u32; 19] = [
    0x451120, 0x451150, 0x462500, 0x462BA0, 0x462970, 0x530080, 0x545E80, 0x453550, 0x530080,
    0x545E80, 0x530080, 0x545E80, 0x530080, 0x545E80, 0x52C680, 0x451060, 0x4530B0, 0x453090,
    0x5057A0,
];

/// `(u32[5B21E4][+0x74] >> 16)` measured through the pointer in every dump.
pub const R631KA_462630_INDEX: [u32; 7] = [0; 7];

pub fn r631ka_462630_index(word: u32) -> u32 {
    word >> 16
}

pub fn r631ka_462630_flag(initial: u8, hit: bool) -> u8 {
    let mut f = initial | 1;
    if hit {
        f &= !1;
    }
    f
}

pub fn r631ka_462630_mark_slots(slots: &mut [u8; 2], selected: usize) {
    for s in slots.iter_mut() {
        *s |= 0x80;
    }
    if selected < 2 {
        slots[selected] &= 0x7F;
    }
}

// ---------------------------------------------------------------------------
// sub_5548A0 (467 B): palette expand + 256x64 blend LUT
// ---------------------------------------------------------------------------

pub const R631KA_5548A0_RET: u32 = 768;

pub fn r631ka_5548a0_palette(pal: &[u32; 256]) -> [u8; 768] {
    let mut out = [0u8; 768];
    for i in 0..256 {
        let d = pal[i];
        out[3 * i] = (d >> 16) as u8;
        out[3 * i + 1] = (d >> 8) as u8;
        out[3 * i + 2] = d as u8;
    }
    out
}

/// ARGB texel `p` blended with one palette color; None = alpha 0 (caller uses row).
pub fn r631ka_5548a0_blend(p: u32, pal_r: u8, pal_g: u8, pal_b: u8) -> Option<u32> {
    let a = (p >> 24) & 0xFF;
    if a == 0 {
        return None;
    }
    let t = 255 - a;
    let c2 = (((p >> 16) & 0xFF) + t * pal_r as u32 / 255).min(255);
    let c1 = (((p >> 8) & 0xFF) + t * pal_g as u32 / 255).min(255);
    let c0 = ((p & 0xFF) + t * pal_b as u32 / 255).min(255);
    Some((a << 24) | (c2 << 16) | (c1 << 8) | c0)
}

pub fn r631ka_5548a0_map(sources: &[u32], pal: &[u32; 256]) -> Vec<Option<u32>> {
    let rgb = r631ka_5548a0_palette(pal);
    let mut out = vec![None; 256 * 64];
    for row in 0..256 {
        for col in 0..64 {
            out[row * 64 + col] = r631ka_5548a0_blend(
                sources[col],
                rgb[3 * row],
                rgb[3 * row + 1],
                rgb[3 * row + 2],
            );
        }
    }
    out
}

/// Destination stride is 256 bytes, 256 rows x 64 columns are written; a None entry
/// stores the row index (the alpha==0 path), Some calls the 5555E0-style lookup.
pub fn r631ka_5548a0_build<F: Fn(u32) -> u8>(
    sources: &[u32],
    pal: &[u32; 256],
    lookup: F,
) -> Vec<u8> {
    let m = r631ka_5548a0_map(sources, pal);
    let mut out = vec![0u8; 256 * 256];
    for row in 0..256 {
        for col in 0..64 {
            out[row * 256 + col] = match m[row * 64 + col] {
                Some(c) => lookup(c),
                None => row as u8,
            };
        }
    }
    out
}

// ---------------------------------------------------------------------------
// sub_4915B0 (470 B): layer-ordered draw callback sweep
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Ka491Entry {
    pub layer: i32,
    pub x: u16,
    pub y: u16,
    pub cb: u32,
    pub hidden: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Ka491Call {
    pub idx: usize,
    pub mark: bool,
    pub x: u16,
    pub y: u16,
}

pub fn r631ka_4915b0_max_layer(entries: &[R631Ka491Entry]) -> Option<i32> {
    entries.iter().map(|e| e.layer).max()
}

pub fn r631ka_4915b0_plan(
    entries: &[R631Ka491Entry],
    start: usize,
    mark: Option<usize>,
    allow_mark: bool,
    dx: u16,
    dy: u16,
) -> Vec<R631Ka491Call> {
    let mut out = Vec::new();
    let max = match entries.get(start..).and_then(r631ka_4915b0_max_layer) {
        Some(m) => m,
        None => return out,
    };
    for layer in (0..=max).rev() {
        for (j, e) in entries.iter().enumerate().skip(start) {
            if e.layer == layer && e.cb != 0 && !e.hidden {
                out.push(R631Ka491Call {
                    idx: j,
                    mark: allow_mark && mark == Some(j),
                    x: e.x.wrapping_add(dx),
                    y: e.y.wrapping_add(dy),
                });
            }
        }
    }
    out
}

/// Both a3 and a4 go through 546C28 (chop) + 1; the function actually returns the
/// a4 one (0x37800080 -> 0 + 1 = 1).
pub fn r631ka_4915b0_extent(a3: f32, a4: f32) -> (i32, i32) {
    (a3 as i32 + 1, a4 as i32 + 1)
}

pub fn r631ka_4915b0_ret(a4: f32) -> i32 {
    a4 as i32 + 1
}

// ---------------------------------------------------------------------------
// sub_41E760 (473 B): car .can file loader + 0.1 fixed-point rescale
// ---------------------------------------------------------------------------

pub const R631KA_41E760_FMT_A: &str = "%s%02da.can";
pub const R631KA_41E760_FMT_B: &str = "%s%02d.can";

/// (count at handle+4, first triple at handle+8) read via kit for each dump;
/// dialog has 5CD0A0[0] == 0.
pub const R631KA_41E760_COUNT: [u16; 7] = [51, 51, 51, 51, 51, 0, 51];
pub const R631KA_41E760_FIRST: [[i32; 3]; 7] = [
    [2710046, 347648, 771622],
    [2710046, 347648, 771622],
    [2710046, 347648, 771622],
    [2710046, 347648, 771622],
    [2710046, 347648, 771622],
    [0, 0, 0],
    [2710046, 347648, 771622],
];

/// int -> f32*65536^-1 -> (f64 0.769230769...)->f32 -> *65536 -> fistp (nearest even).
pub fn r631ka_41e760_scale(x: i32) -> i32 {
    let a = (x as f32) * f32::from_bits(0x3780_0000);
    let b = ((a as f64) * f64::from_bits(0x3FE8_9D89_D89D_89D9)) as f32;
    let c = b * f32::from_bits(0x4780_0000);
    c.round_ties_even() as i32
}

pub fn r631ka_41e760_names(prefix: &str) -> Vec<String> {
    (0..7)
        .map(|i| {
            if i == 0 {
                format!("{}{:02}a.can", prefix, i)
            } else {
                format!("{}{:02}.can", prefix, i)
            }
        })
        .collect()
}

pub fn r631ka_41e760_loop(exists: &[bool; 7]) -> usize {
    let mut i = 0;
    while i < 7 && exists[i] {
        i += 1;
    }
    i
}

// ---------------------------------------------------------------------------
// sub_579A80 (473 B): WAV-ish chunk scan + 9E6D9C open call
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Ka579Fmt {
    pub bits: i32,
    pub channels: i32,
    pub sample_rate: i32,
    pub format: i32,
    pub v17: i32,
    pub v20: i32,
    pub v19: i32,
    pub block_align: i32,
    pub data_off: i32,
}

impl R631Ka579Fmt {
    pub const fn default_fmt() -> Self {
        Self {
            bits: 16,
            channels: 1,
            sample_rate: 22050,
            format: 0,
            v17: 0,
            v20: -1,
            v19: -1,
            block_align: 0,
            data_off: 0,
        }
    }
}

pub fn r631ka_579a80_apply(chunks: &[(u8, i32)]) -> R631Ka579Fmt {
    let mut f = R631Ka579Fmt::default_fmt();
    for &(id, v) in chunks {
        match id {
            0x88 => f.data_off = v,
            0x85 => f.v17 = v,
            0x81 => f.bits = v,
            0x82 => f.channels = v,
            0x84 => f.sample_rate = v,
            0x83 => f.format = v,
            0x86 => f.v20 = v,
            0x87 => f.v19 = v,
            0x92 => f.block_align = v,
            0xFE => break,
            _ => {}
        }
    }
    f
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Ka579Plan {
    pub offset: i32,
    pub source_format: Option<i32>,
    pub args: Option<[i32; 7]>,
    pub mark_status: bool,
    pub ret: i32,
}

pub fn r631ka_579a80_plan(f: &R631Ka579Fmt, base: i32, open_ok: bool) -> R631Ka579Plan {
    let offset = f.data_off.wrapping_add(base);
    let mut source_format = None;
    let mut args = None;
    let mut mark = false;
    if f.block_align == 2 {
        let sf = match f.format {
            7 => Some(3),
            9 => Some(4),
            0 if f.bits == 16 => Some(0),
            0 if f.bits == 8 => Some(f.block_align),
            _ => None,
        };
        if let Some(sf) = sf {
            source_format = Some(sf);
            args = Some([f.channels, sf, f.sample_rate, f.v17, f.v20, f.v19, offset]);
            mark = open_ok;
        }
    }
    R631Ka579Plan {
        offset,
        source_format,
        args,
        mark_status: mark,
        ret: 8,
    }
}

// ---------------------------------------------------------------------------
// sub_41FB30 (474 B): bitmask-matched front-end switch
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Ka41fbOut {
    pub vol_5aec04: i32,
    pub vol_5cea74: i32,
    pub probe_called: bool,
    pub mask: Option<u32>,
    pub switch_arg: Option<i32>,
    pub post_called: bool,
    pub cleared_flags: bool,
    pub ret: i32,
}

/// mode = 7C3D0C, cur = 7C3CDC, vol_5aec04 = 5AEC04 (before write), f4/f8 =
/// 5AEBF4/5AEBF8.  probe1/probe2 are the two 54909C(-1) results and switch_res is
/// the 549A40(arg, -1) result.  `a1` is transformed by the a1==2 special case.
pub fn r631ka_41fb30_step(
    a1: i32,
    mode: i32,
    cur: i32,
    vol_5aec04: i32,
    f4: i32,
    f8: i32,
    probe1: i32,
    switch_res: i32,
    probe2: i32,
) -> R631Ka41fbOut {
    let vol = if mode == 1 {
        0
    } else if mode == 0 {
        1
    } else {
        vol_5aec04
    };
    let (vol5cea74, aloc) = if a1 == 2 { (1, 0) } else { (0, a1) };
    if f4 == 0 && f8 == 0 {
        let ret = if a1 == 2 { 1 } else { cur };
        return R631Ka41fbOut {
            vol_5aec04: vol,
            vol_5cea74: vol5cea74,
            probe_called: false,
            mask: None,
            switch_arg: None,
            post_called: false,
            cleared_flags: false,
            ret,
        };
    }
    let mask = match (cur, aloc) {
        (0, 0) => Some(0x808u32),
        (0, 1) => Some(0x804u32),
        (1, 0) => Some(0x802u32),
        (1, 1) => Some(0x801u32),
        _ => None,
    };
    let mask = match mask {
        Some(m) => m,
        None => {
            return R631Ka41fbOut {
                vol_5aec04: vol,
                vol_5cea74: vol5cea74,
                probe_called: true,
                mask: None,
                switch_arg: None,
                post_called: false,
                cleared_flags: false,
                ret: probe1,
            }
        }
    };
    let arg = if (probe1 as u32 & mask) == mask {
        (mask | if vol5cea74 != 0 { 0x20000 } else { 0 }) as i32
    } else {
        -1
    };
    if switch_res < 0 {
        R631Ka41fbOut {
            vol_5aec04: vol,
            vol_5cea74: vol5cea74,
            probe_called: true,
            mask: Some(mask),
            switch_arg: Some(arg),
            post_called: false,
            cleared_flags: true,
            ret: probe1,
        }
    } else {
        R631Ka41fbOut {
            vol_5aec04: vol,
            vol_5cea74: vol5cea74,
            probe_called: true,
            mask: Some(mask),
            switch_arg: Some(arg),
            post_called: true,
            cleared_flags: false,
            ret: probe2,
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R631KA_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    #[test]
    fn r631ka_code_pins() {
        assert_eq!(R631KA_FUNCS.len(), 12);
        let mut total = 0u32;
        let mut shas = std::collections::BTreeSet::new();
        for f in R631KA_FUNCS.iter() {
            assert!(f.size >= 462 && f.size <= 474);
            assert!(f.test.starts_with("r631ka_"));
            assert_eq!(f.sha256.len(), 64);
            assert!(shas.insert(f.sha256));
            assert_ne!(f.fnv64, 0);
            total += u32::from(f.size);
        }
        assert_eq!(total, R631KA_TOTAL_BYTES);
        assert_eq!(R631KA_TOTAL_BYTES, 5607);
        let sizes: Vec<u16> = R631KA_FUNCS.iter().map(|f| f.size).collect();
        assert_eq!(
            sizes,
            vec![462, 463, 463, 464, 464, 467, 467, 467, 470, 473, 473, 474]
        );
        assert_eq!(R631KA_DUMPS.len(), 7);
        let mut labels = std::collections::BTreeSet::new();
        for o in R631KA_U32_OBS {
            assert!(labels.insert(o.label), "dup obs {}", o.label);
            assert_eq!(o.vals.len(), 7);
        }
    }

    #[test]
    fn r631ka_5318f0_argb1555_resample() {
        assert_eq!(obs("531A7A"), [0xFF00_F800; 7]);
        assert_eq!(obs("531A96"), [0xFF00_FB00; 7]);
        assert_eq!(obs("5319BE"), [0x00F8_0000; 7]);
        assert_eq!(obs("5319DF"), [0x0000_F800; 7]);
        for &(p, want, tainted) in R631KA_5318F0_TEXELS {
            assert_eq!(r631ka_5318f0_texel(p), (want, tainted), "texel {p:#x}");
        }
        // 3x2 src, (dst_cols=2, dst_rows=2): step_x=1.5 -> col 0 then 1 (chop 1.5)
        let src = [
            0x80FF_0000,
            0x8000_F800,
            0x8000_00F8,
            0xFF00_F800,
            0x8000_0000,
            0x8000_00F8,
        ];
        let (out, flag) = r631ka_5318f0_convert(&src, 2, 3, 2, 2);
        assert_eq!(out, vec![0xFC00, 0x83E0, 0, 0x8000]);
        assert!(flag);
        // row 1 of dst from a 3-row src: 1*1.5 chops to row 1, not row 2
        let rows = [0x80FF_0000, 0x8000_F800, 0x8000_00F8];
        let (out2, _) = r631ka_5318f0_convert(&rows, 3, 1, 1, 2);
        assert_eq!(out2, vec![0xFC00, 0x83E0]);
        // all-opaque source without a sentinel leaves the taint flag clear
        let clean = [0xFFFF_FFFF, 0x8000_0000, 0x80FF_0000, 0x8000_F800];
        let (out3, flag3) = r631ka_5318f0_convert(&clean, 2, 2, 2, 2);
        assert_eq!(out3, vec![0xFFFF, 0x8000, 0xFC00, 0x83E0]);
        assert!(!flag3);
    }

    #[test]
    fn r631ka_40b340_slot_value() {
        assert_eq!(obs("5CCA30"), [0; 7]);
        assert_eq!(obs("5CCA34"), [0; 7]);
        assert_eq!(obs("5CCA38"), [0; 7]);
        assert_eq!(obs("661A84"), [0; 7]);
        assert_eq!(obs("661CC8"), [0; 7]);
        assert_eq!(obs("7C4CF0"), [0; 7]);
        assert_eq!(
            obs("5ACEB0"),
            [
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0x0000_0001,
                0xFFFF_FFFF
            ]
        );
        assert_eq!(obs("65A9D0"), [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F]);
        assert_eq!(obs("5914A0_LO"), [0; 7]);
        assert_eq!(obs("5914A0_HI"), [0x3FE0_0000; 7]);
        assert_eq!(
            f64::from_bits(((obs("5914A0_HI")[0] as u64) << 32) | obs("5914A0_LO")[0] as u64),
            0.5
        );
        assert_eq!(R631KA_40B340_ENTRY0[0], (4.5, 4.5, 1, 1));
        assert!(R631KA_40B340_ENTRY0[..5]
            .iter()
            .all(|&e| e == (4.5, 4.5, 1, 1)));
        assert_eq!(R631KA_40B340_ENTRY0[5], (0.0, 0.0, 0, 0));
        assert_eq!(R631KA_40B340_ENTRY0[6], (4.5, 4.5, 1, 1));

        assert_eq!(r631ka_40b340_route(0, 0, 1087, false), 1085);
        assert_eq!(r631ka_40b340_route(1, 0, 1087, false), 1085);
        assert_eq!(r631ka_40b340_route(2, 0, 1087, false), 1083);
        assert_eq!(r631ka_40b340_route(0, 0, 1087, true), 2);
        assert_eq!(r631ka_40b340_route(1, 0, 1087, true), 2);
        assert_eq!(r631ka_40b340_route(1, 1086, 1087, true), 1);
        assert_eq!(r631ka_40b340_route(0, 2, 1087, false), 0);
        assert_eq!(r631ka_40b340_route(2, 0, 1087, true), 4);

        let (f56, f60, i68, i72) = (4.5f32, 4.5f32, 1i32, 1i32);
        assert_eq!(
            r631ka_40b340_value(0, f56, f60, i68, i72, false, 0.5),
            -2.25
        );
        assert_eq!(r631ka_40b340_value(1, f56, f60, i68, i72, false, 0.5), 2.25);
        assert_eq!(r631ka_40b340_value(0, f56, f60, i68, i72, true, 0.5), 2.25);
        assert_eq!(r631ka_40b340_value(1, f56, f60, i68, i72, true, 0.5), -2.25);

        let ids = [101i32, 102];
        let got = r631ka_40b340_compute(
            102,
            &ids,
            0,
            R631KA_40B340_WRAP,
            false,
            false,
            f56,
            f60,
            i68,
            i72,
            0.5,
        );
        assert_eq!(got, Some((1085, [2.25, 0.5, 0.0])));
        assert_eq!(
            r631ka_40b340_compute(
                999,
                &ids,
                0,
                R631KA_40B340_WRAP,
                false,
                false,
                f56,
                f60,
                i68,
                i72,
                0.5
            ),
            None
        );
        assert_eq!(R631KA_40B340_TAIL, [0.0, 0.5, 0.0]);
        // no match with the dumped empty table leaves the tail untouched
        assert_eq!(obs("661A84")[0], 0);
    }

    #[test]
    fn r631ka_50bdd0_phase_advance() {
        assert_eq!(obs("7C4CD4"), [0; 7]);
        assert_eq!(obs("828F58"), [558, 465, 467, 668, 673, 0, 470]);
        assert_eq!(obs("853B5C"), [559, 466, 468, 669, 674, 0, 470]);
        let deltas: Vec<i64> = obs("853B5C")
            .iter()
            .zip(obs("828F58").iter())
            .map(|(a, b)| *a as i64 - *b as i64)
            .collect();
        assert_eq!(deltas, vec![1, 1, 1, 1, 1, 0, 0]);

        assert_eq!(obs("59E307"), [0x3D08_8889; 7]);
        assert_eq!(obs("59E317"), [0x3F00_0000; 7]);
        assert_eq!(obs("59E31B"), [0xBF00_0000; 7]);
        assert_eq!(obs("59E31F"), [0x3D4C_CCCD; 7]);
        assert_eq!(obs("59E323"), [0xBD4C_CCCD; 7]);
        assert_eq!(obs("59E32F"), [0xBF80_0000; 7]);
        assert_eq!(obs("59E30F_LO"), [0x9999_999A; 7]);
        assert_eq!(obs("59E30F_HI"), [0x3FB9_9999; 7]);
        assert_eq!(obs("59E327_LO"), [0; 7]);
        assert_eq!(obs("59E327_HI"), [0x3FD0_0000; 7]);
        assert_eq!(obs("59E337_LO"), [0; 7]);
        assert_eq!(obs("59E337_HI"), [0xBFF0_0000; 7]);
        assert_eq!(obs("59E33F_LO"), [0x9999_999A; 7]);
        assert_eq!(obs("59E33F_HI"), [0x3F99_9999; 7]);

        assert_eq!(R631KA_50BDD0_F307, 0.033333335f32);
        assert_eq!(R631KA_50BDD0_D30F, 0.1);
        assert_eq!(R631KA_50BDD0_D327, 0.25);
        assert_eq!(R631KA_50BDD0_D33F, 0.025);
        assert_eq!(R631KA_50BDD0_D337, -1.0);

        for c in R631KA_50BDD0_CASES {
            let got = r631ka_50bdd0_advance(c.f43c, c.i4e4, c.narrow, c.delta, c.flags, c.acc);
            assert_eq!(
                got.to_bits(),
                c.out_bits,
                "f43c {} i4e4 {} acc {}",
                c.f43c,
                c.i4e4,
                c.acc
            );
        }
        assert_eq!(r631ka_50bdd0_wrap(1.25).to_bits(), 0x3E80_0000);
        assert_eq!(r631ka_50bdd0_wrap(-1.25).to_bits(), 0xBE80_0000);
        assert_eq!(r631ka_50bdd0_wrap(1.0), 1.0);
        assert_eq!(r631ka_50bdd0_wrap(-1.0), -1.0);

        let tl = r631ka_50bdd0_tail(0, 1.0, 0.0);
        assert_eq!(tl[0].map(f32::to_bits), Some(0x3CCC_CCCD));
        assert_eq!(tl[1], None);
        let tl = r631ka_50bdd0_tail(1, 0.0, -0.5);
        assert_eq!(tl[0], None);
        assert_eq!(tl[1].map(f32::to_bits), Some(0xBC4C_CCCD));
        assert_eq!(r631ka_50bdd0_tail(2, 1.0, 1.0), [None, None]);
    }

    #[test]
    fn r631ka_4943e0_layout_rect() {
        assert_eq!(obs("68DB34"), [4, 4, 4, 4, 4, 6, 4]);
        assert_eq!(
            obs("68DB5A"),
            [
                0x0140_000A,
                0x0140_000A,
                0x0140_000A,
                0x0140_000A,
                0x0140_000A,
                0x0006_005A,
                0x0140_000A
            ]
        );
        assert_eq!(
            obs("68DB5C"),
            [
                0x0064_0140,
                0x0064_0140,
                0x0064_0140,
                0x0064_0140,
                0x0064_0140,
                0x0099_0006,
                0x0064_0140
            ]
        );
        // word at +0x26 (= w5a) and word at +0x28 (= w5c) for entry 0
        assert_eq!(obs("68DB5A")[0] & 0xFFFF, 10);
        assert_eq!(obs("68DB5A")[0] >> 16, 320);
        assert_eq!(obs("68DB5C")[0] & 0xFFFF, 320);
        assert_eq!(obs("68DB5C")[5] & 0xFFFF, 6);

        assert!(r631ka_4943e0_plan(1, 1, 100, 20, 300, 200, 1, 10, 50, 40, true).is_none());

        let p1 = r631ka_4943e0_plan(0, 1, 100, 20, 300, 200, 1, 10, 50, 40, true).unwrap();
        assert_eq!(p1.w70, 350);
        assert_eq!(p1.w6e, Some(20u16.wrapping_sub(40)));
        assert_eq!(
            p1.rect,
            Some(R631KaRect {
                x: 0,
                y: 0,
                w: 640,
                h: 480
            })
        );

        let p2 = r631ka_4943e0_plan(0, 2, 100, 20, 300, 200, 1, 10, 50, 40, true).unwrap();
        assert_eq!(p2.w70, 297);
        assert_eq!(p2.w6e, None);
        assert_eq!(
            p2.rect,
            Some(R631KaRect {
                x: 100,
                y: 20,
                w: 300,
                h: 200
            })
        );

        let p0 = r631ka_4943e0_plan(0, 0, 100, 20, 300, 200, 1, 10, 50, 40, true).unwrap();
        assert_eq!(p0.w70, 297);
        assert_eq!(p0.w6e, None);
        assert_eq!(p0.rect, None);

        let pd = r631ka_4943e0_plan(0, 1, 100, 20, 300, 200, 1, 10, 50, 40, false).unwrap();
        assert_eq!(pd.w70, 350);
        assert_eq!(pd.w6e, Some(20u16.wrapping_sub(40)));
        assert_eq!(
            pd.rect,
            Some(R631KaRect {
                x: 350,
                y: 20u16.wrapping_sub(40),
                w: 50,
                h: 40
            })
        );

        let mut slots = [
            R631Ka68Slot {
                present: true,
                w5a: 10,
                w5c: 320,
            },
            R631Ka68Slot {
                present: true,
                w5a: 437,
                w5c: 48,
            },
            R631Ka68Slot {
                present: true,
                w5a: 437,
                w5c: 268,
            },
            R631Ka68Slot {
                present: false,
                w5a: 0,
                w5c: 0,
            },
        ];
        assert_eq!(r631ka_4943e0_shift(&mut slots, 0, 5, 7), 3);
        assert_eq!(slots[0].w5c, 325);
        assert_eq!(slots[0].w5a, 17);
        assert_eq!(slots[1].w5c, 53);
        assert_eq!(slots[1].w5a, 444);
        assert_eq!(slots[2].w5c, 273);
        assert_eq!(slots[2].w5a, 444);
        assert_eq!(r631ka_4943e0_shift(&mut slots, 3, 5, 7), 0);
    }

    #[test]
    fn r631ka_534d90_occupancy_grid() {
        assert_eq!(obs("8AA490"), [0; 7]);
        let mut g = r631ka_534d90_fill(20, 15);
        assert!(g.iter().all(|row| row.iter().all(|&c| c == 1)));
        assert_eq!(r631ka_534d90_probe(&mut g, 0, 0), 256);
        assert!(g[..8].iter().all(|row| row[..8].iter().all(|&c| c == 0)));

        let mut g = r631ka_534d90_fill(3, 3);
        assert_eq!(r631ka_534d90_probe(&mut g, 0, 0), 64);
        assert_eq!(r631ka_534d90_probe(&mut g, 2, 2), 32);
        assert_eq!(r631ka_534d90_probe(&mut g, 2, 2), 0);

        let mut g = r631ka_534d90_fill(5, 5);
        assert_eq!(r631ka_534d90_probe(&mut g, 0, 0), 128);
        assert_eq!(r631ka_534d90_probe(&mut g, 0, 0), 0);

        let mut g = r631ka_534d90_fill(20, 15);
        // at the far corner only the 1-step square fits a2+span<=15, a1+span<=20
        assert_eq!(r631ka_534d90_probe(&mut g, 19, 14), 32);
        assert_eq!(r631ka_534d90_probe(&mut g, 19, 14), 0);

        let mut empty = r631ka_534d90_fill(0, 0);
        assert_eq!(r631ka_534d90_probe(&mut empty, 0, 0), 0);
        // out-of-range probe must not panic
        assert_eq!(r631ka_534d90_probe(&mut empty, 20, 0), 0);
        assert_eq!(r631ka_534d90_probe(&mut empty, 0, 15), 0);
    }

    #[test]
    fn r631ka_429170_rank_list() {
        assert_eq!(obs("681DD4"), [0; 7]);
        assert_eq!(obs("681DD8"), [0; 7]);
        assert_eq!(obs("5CEDF0"), [0; 7]);
        assert_eq!(obs("5CED9C"), [4, 4, 4, 3, 3, 0, 4]);
        assert_eq!(
            obs("5CEF24"),
            [
                0xC29F_7FC3,
                0xC29F_AE4B,
                0xC29F_AE4B,
                0xC29F_120E,
                0xC29F_0C14,
                0x0000_0000,
                0xC29F_AE4B
            ]
        );

        let items = [10, 20, 30];
        let scores = [50, -5, 80];
        let p = r631ka_429170_rank(0, 1, &items, &scores);
        assert_eq!(p.slots, vec![R631Ka429Slot { id: 20, score: -5 }]);
        assert_eq!(
            p.records,
            vec![R631Ka429Record {
                id: 20,
                score: -5,
                score_sq: 25,
                tag: 37
            }]
        );
        assert_eq!(p.count, 1);
        assert_eq!(p.ret, 1);

        // score == 75 is not < 75 -> the initial slot (id 0) stays and writes no record
        let p = r631ka_429170_rank(1, 1, &[7], &[75]);
        assert_eq!(
            p.slots,
            vec![R631Ka429Slot {
                id: 0,
                score: 100_000
            }]
        );
        assert!(p.records.is_empty());
        assert_eq!(p.count, 0);

        let p = r631ka_429170_rank(1, 1, &[7], &[74]);
        assert_eq!(
            p.records,
            vec![R631Ka429Record {
                id: 7,
                score: 74,
                score_sq: 5476,
                tag: 38
            }]
        );
        // id 0 in the first slot still suppresses the record (record check is id != 0)
        let p = r631ka_429170_rank(0, 1, &[0], &[1]);
        assert_eq!(p.slots, vec![R631Ka429Slot { id: 0, score: 1 }]);
        assert!(p.records.is_empty());
        // the loop stops at the first entry that fails s < slot.score
        let p = r631ka_429170_rank(0, 1, &[5, 6], &[40, 41]);
        assert_eq!(p.slots, vec![R631Ka429Slot { id: 5, score: 40 }]);
    }

    #[test]
    fn r631ka_462630_menu_refresh() {
        assert_eq!(obs("5B21E4"), [0x0069_F44C; 7]);
        assert_eq!(obs("5B2190"), [0x0069_F564; 7]);
        assert_eq!(obs("5B2238"), [0x0069_F9C4; 7]);
        assert_eq!(obs("7C4B80"), [1; 7]);
        assert_eq!(obs("7C4CE0"), [1; 7]);
        assert_eq!(obs("7C4CE8"), [0; 7]);
        assert_eq!(obs("7C4CEC"), [2; 7]);
        assert_eq!(obs("7C4D00"), [7; 7]);
        assert_eq!(R631KA_462630_INDEX, [0; 7]);
        assert_eq!(r631ka_462630_index(0), 0);

        assert_eq!(obs("462695"), [0x40E; 7]);
        assert_eq!(obs("4626BE"), [0x209; 7]);
        assert_eq!(obs("4626E2"), [0x200; 7]);
        assert_eq!(obs("462706"), [0x20D; 7]);
        assert_eq!(R631KA_462630_TEXT, [0x40E, 0x209, 0x200, 0x20D]);
        assert_eq!(R631KA_462630_FMT, ["%s:", "%s: %s", "%s: %d", "%s: %d"]);
        assert_eq!(R631KA_462630_DST, [0x681FE8, 0x681F68, 0x682068, 0x6820B8]);
        assert_eq!(R631KA_462630_CALL_ORDER.len(), 19);

        assert_eq!(obs("5B2334"), [0x006A_1A94; 7]);
        assert_eq!(obs("5B2350"), [0x006A_1BAC; 7]);
        assert_eq!(obs("6A1A9C"), [8; 7]);
        assert_eq!(obs("6A1BB4"), [8; 7]);
        assert_eq!(obs("69F9CC"), [0x40; 7]);

        assert_eq!(r631ka_462630_flag(0x40, false), 0x41);
        assert_eq!(r631ka_462630_flag(0x40, true), 0x40);
        assert_eq!(r631ka_462630_flag(0x01, true), 0x00);

        let mut slots = [8u8, 8];
        r631ka_462630_mark_slots(&mut slots, 1);
        assert_eq!(slots, [0x88, 0x08]);
        let mut slots = [8u8, 8];
        r631ka_462630_mark_slots(&mut slots, 0);
        assert_eq!(slots, [0x08, 0x88]);
    }

    #[test]
    fn r631ka_5548a0_palette_lut() {
        assert_eq!(obs("A1133C[0]"), [0, 0, 0, 0, 0, 0x00FF_FFFF, 0]);
        assert_eq!(
            obs("A1133C[1]"),
            [
                0x1F00_0000,
                0x1F00_0000,
                0x1F00_0000,
                0x1F00_0000,
                0x1F00_0000,
                0x11FF_FFFF,
                0x1F00_0000
            ]
        );
        assert_eq!(
            obs("A1133C[2]"),
            [
                0x3F00_0000,
                0x3F00_0000,
                0x3F00_0000,
                0x3F00_0000,
                0x3F00_0000,
                0x22FF_FFFF,
                0x3F00_0000
            ]
        );
        assert_eq!(
            obs("A1133C[3]"),
            [
                0x5F00_0000,
                0x5F00_0000,
                0x5F00_0000,
                0x5F00_0000,
                0x5F00_0000,
                0x33FF_FFFF,
                0x5F00_0000
            ]
        );
        assert_eq!(
            obs("A1133C[4]"),
            [
                0x7F00_0000,
                0x7F00_0000,
                0x7F00_0000,
                0x7F00_0000,
                0x7F00_0000,
                0x44FF_FFFF,
                0x7F00_0000
            ]
        );
        assert_eq!(
            obs("A1133C[5]"),
            [
                0x9F00_0000,
                0x9F00_0000,
                0x9F00_0000,
                0x9F00_0000,
                0x9F00_0000,
                0x55FF_FFFF,
                0x9F00_0000
            ]
        );
        assert_eq!(
            obs("A1133C[6]"),
            [
                0xBF00_0000,
                0xBF00_0000,
                0xBF00_0000,
                0xBF00_0000,
                0xBF00_0000,
                0x66FF_FFFF,
                0xBF00_0000
            ]
        );
        assert_eq!(
            obs("A1133C[7]"),
            [
                0xDF00_0000,
                0xDF00_0000,
                0xDF00_0000,
                0xDF00_0000,
                0xDF00_0000,
                0x77FF_FFFF,
                0xDF00_0000
            ]
        );

        let mut pal = [0u32; 256];
        for i in 1..8 {
            pal[i] = obs(&format!("A1133C[{i}]"))[0];
        }
        assert_eq!(pal[1], 0x1F00_0000);
        assert_eq!(pal[7], 0xDF00_0000);
        // 0x1F000000 >> 16 = 0x1F00 so byte16..23 is 0: the disassembly extracts
        // [byte2, byte1, byte0] = [0,0,0] for these ramp dwords.
        let rgb = r631ka_5548a0_palette(&pal);
        assert_eq!(&rgb[3..9], &[0, 0, 0, 0, 0, 0]);
        let mut pal3 = [0u32; 256];
        pal3[3] = 0x0012_3456;
        assert_eq!(&r631ka_5548a0_palette(&pal3)[9..12], &[0x12, 0x34, 0x56]);

        assert_eq!(r631ka_5548a0_blend(0, 1, 2, 3), None);
        assert_eq!(
            r631ka_5548a0_blend(0x80FF_0000, 0x12, 0x34, 0x56),
            Some(0x80FF_192A)
        );
        assert_eq!(
            r631ka_5548a0_blend(0xFFFF_FFFF, 0x12, 0x34, 0x56),
            Some(0xFFFF_FFFF)
        );

        let mut pal2 = [0u32; 256];
        pal2[5] = 0x0012_3456;
        let mut sources = [0u32; 64];
        sources[0] = 0;
        sources[1] = 0x80FF_0000;
        sources[2] = 0x00FF_0000;
        let map = r631ka_5548a0_map(&sources, &pal2);
        assert_eq!(map.len(), 256 * 64);
        assert_eq!(map[5 * 64], None);
        assert_eq!(map[5 * 64 + 1], Some(0x80FF_192A));
        assert_eq!(map[5 * 64 + 2], None);
        assert_eq!(map[0 * 64 + 1], Some(0x80FF_0000));

        let built = r631ka_5548a0_build(&sources, &pal2, |c| (c & 0xFF) as u8);
        assert_eq!(built.len(), 256 * 256);
        assert_eq!(built[5 * 256], 5);
        assert_eq!(built[5 * 256 + 1], 0x2A);
        assert_eq!(built[0 * 256 + 1], 0x00);
        assert_eq!(R631KA_5548A0_RET, 768);
    }

    #[test]
    fn r631ka_4915b0_layer_sweep() {
        assert_eq!(obs("68DB34"), [4, 4, 4, 4, 4, 6, 4]);
        assert_eq!(
            obs("68DB42"),
            [
                0x0000_000A,
                0x0000_000A,
                0x0000_000A,
                0x0000_000A,
                0x0000_000A,
                0x0006_005A,
                0x0000_000A
            ]
        );
        let layers: Vec<i32> = obs("68DB42").iter().map(|&v| (v >> 16) as i32).collect();
        assert_eq!(layers, vec![0, 0, 0, 0, 0, 6, 0]);
        assert_eq!(
            obs("68DB78"),
            [
                0x004A_AC80,
                0x004A_AC80,
                0x004A_AC80,
                0x004A_AC80,
                0x004A_AC80,
                0x004A_B8C0,
                0x004A_AC80
            ]
        );
        assert_eq!(
            obs("68DB40"),
            [
                0x000A_0140,
                0x000A_0140,
                0x000A_0140,
                0x000A_0140,
                0x000A_0140,
                0x005A_0006,
                0x000A_0140
            ]
        );
        assert_eq!(obs("68DC4C"), [6; 7]);
        assert_eq!(
            obs("68DC5A"),
            [0x1B8, 0x1B8, 0x1B8, 0x1B8, 0x1B8, 0x0006_005A, 0x1B8]
        );
        assert_eq!(obs("68DC90"), [0x004A_B8C0; 7]);
        // entry 0 word +0xc / +0xe = 0x140 / 0xA, layer 0, callback 0x4AAC80, byte8=0x48
        let d = obs("68DB40")[0];
        assert_eq!(d & 0xFFFF, 0x140);
        assert_eq!(d >> 16, 0x000A);

        let entries = [
            R631Ka491Entry {
                layer: 0,
                x: 10,
                y: 20,
                cb: 0x1111,
                hidden: false,
            },
            R631Ka491Entry {
                layer: 2,
                x: 30,
                y: 40,
                cb: 0x2222,
                hidden: false,
            },
            R631Ka491Entry {
                layer: 2,
                x: 50,
                y: 60,
                cb: 0,
                hidden: false,
            },
            R631Ka491Entry {
                layer: 1,
                x: 70,
                y: 80,
                cb: 0x3333,
                hidden: false,
            },
            R631Ka491Entry {
                layer: 0,
                x: 90,
                y: 100,
                cb: 0x4444,
                hidden: true,
            },
        ];
        assert_eq!(r631ka_4915b0_max_layer(&entries), Some(2));
        let calls = r631ka_4915b0_plan(&entries, 0, Some(3), true, 5, 6);
        assert_eq!(
            calls,
            vec![
                R631Ka491Call {
                    idx: 1,
                    mark: false,
                    x: 35,
                    y: 46
                },
                R631Ka491Call {
                    idx: 3,
                    mark: true,
                    x: 75,
                    y: 86
                },
                R631Ka491Call {
                    idx: 0,
                    mark: false,
                    x: 15,
                    y: 26
                },
            ]
        );
        let calls = r631ka_4915b0_plan(&entries, 1, Some(3), true, 0, 0);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].idx, 1);
        assert!(calls.iter().all(|c| c.mark == (c.idx == 3)));
        let calls = r631ka_4915b0_plan(&entries, 0, Some(3), false, 0, 0);
        assert!(calls.iter().all(|c| !c.mark));
        let calls = r631ka_4915b0_plan(&entries, 0, None, true, 0, 0);
        assert!(calls.iter().all(|c| !c.mark));
        assert!(r631ka_4915b0_plan(&[], 0, None, true, 0, 0).is_empty());

        let a3 = f32::from_bits(0x3F7F_FF00);
        let a4 = f32::from_bits(0x3780_0080);
        assert_eq!(r631ka_4915b0_extent(a3, a4), (1, 1));
        assert_eq!(r631ka_4915b0_ret(a4), 1);
    }

    #[test]
    fn r631ka_41e760_can_loader() {
        assert_eq!(obs("82581C"), [0; 7]);
        assert_eq!(obs("592010"), [0x3780_0000; 7]);
        assert_eq!(obs("592020"), [0x4780_0000; 7]);
        assert_eq!(obs("592018_LO"), [0xD89D_89D9; 7]);
        assert_eq!(obs("592018_HI"), [0x3FE8_9D89; 7]);
        let d = f64::from_bits(((obs("592018_HI")[0] as u64) << 32) | obs("592018_LO")[0] as u64);
        assert_eq!(d, 0.7692307692307693);
        assert_eq!(f32::from_bits(0x3780_0000), 1.5258789e-5);
        assert_eq!(f32::from_bits(0x4780_0000), 65536.0);
        assert_eq!(R631KA_41E760_FMT_A, "%s%02da.can");
        assert_eq!(R631KA_41E760_FMT_B, "%s%02d.can");

        assert_eq!(
            obs("5CD0A0"),
            [
                0x05C3_5B20,
                0x032A_5B20,
                0x0335_5B20,
                0x032C_5B20,
                0x032A_5B20,
                0,
                0x0322_5B20
            ]
        );
        assert_eq!(obs("5CD0A0")[5], 0);
        assert_eq!(R631KA_41E760_COUNT, [51, 51, 51, 51, 51, 0, 51]);
        assert_eq!(R631KA_41E760_FIRST[0], [2710046, 347648, 771622]);
        assert_eq!(R631KA_41E760_FIRST[5], [0, 0, 0]);

        assert_eq!(r631ka_41e760_scale(2710046), 2084651);
        assert_eq!(r631ka_41e760_scale(347648), 267422);
        assert_eq!(r631ka_41e760_scale(771622), 593555);
        assert_eq!(r631ka_41e760_scale(0), 0);
        assert_eq!(r631ka_41e760_scale(1), 1);
        assert_eq!(r631ka_41e760_scale(5), 4);
        assert_eq!(r631ka_41e760_scale(10), 8);
        assert_eq!(r631ka_41e760_scale(12345), 9496);
        assert_eq!(r631ka_41e760_scale(12346), 9497);
        assert_eq!(r631ka_41e760_scale(-7), -5);

        let names = r631ka_41e760_names("car");
        assert_eq!(names[0], "car00a.can");
        assert_eq!(names[1], "car01.can");
        assert_eq!(names[2], "car02.can");
        assert_eq!(names[6], "car06.can");
        assert_eq!(
            r631ka_41e760_loop(&[true, true, false, true, true, true, true]),
            2
        );
        assert_eq!(r631ka_41e760_loop(&[true; 7]), 7);
        assert_eq!(r631ka_41e760_loop(&[false; 7]), 0);
    }

    #[test]
    fn r631ka_579a80_wav_chunks() {
        assert_eq!(
            obs("9E6D9C"),
            [
                0x1BEF_2FEC,
                0x1BE2_2FEC,
                0x1BE2_2FEC,
                0x1BE3_2FEC,
                0x1BE1_2FEC,
                0x1C0B_2FEC,
                0x1926_2FEC
            ]
        );
        assert!(obs("9E6D9C").iter().all(|&x| x != 0));

        let d = R631Ka579Fmt::default_fmt();
        assert_eq!(
            (d.bits, d.channels, d.sample_rate, d.format, d.v17),
            (16, 1, 22050, 0, 0)
        );
        assert_eq!((d.v20, d.v19, d.block_align, d.data_off), (-1, -1, 0, 0));
        let p = r631ka_579a80_plan(&d, 0, false);
        assert_eq!(p.offset, 0);
        assert_eq!(p.source_format, None);
        assert_eq!(p.args, None);
        assert_eq!(p.ret, 8);
        assert!(!p.mark_status);

        let f = r631ka_579a80_apply(&[
            (0x84, 44100),
            (0x82, 2),
            (0x81, 8),
            (0x83, 0),
            (0x92, 2),
            (0x88, 4096),
            (0x85, 64),
            (0x86, 16),
            (0x87, 32),
        ]);
        assert_eq!(f.sample_rate, 44100);
        assert_eq!(f.channels, 2);
        assert_eq!(f.bits, 8);
        assert_eq!(f.block_align, 2);
        assert_eq!(f.data_off, 4096);
        assert_eq!((f.v17, f.v20, f.v19), (64, 16, 32));
        let p = r631ka_579a80_plan(&f, 100, true);
        assert_eq!(p.offset, 4196);
        assert_eq!(p.source_format, Some(2));
        assert_eq!(p.args, Some([2, 2, 44100, 64, 16, 32, 4196]));
        assert!(p.mark_status);
        assert_eq!(p.ret, 8);

        let mut f = R631Ka579Fmt::default_fmt();
        f.block_align = 2;
        f.format = 7;
        assert_eq!(r631ka_579a80_plan(&f, 0, true).source_format, Some(3));
        f.format = 9;
        assert_eq!(r631ka_579a80_plan(&f, 0, true).source_format, Some(4));
        f.format = 0;
        f.bits = 16;
        assert_eq!(r631ka_579a80_plan(&f, 0, true).source_format, Some(0));
        f.bits = 8;
        assert_eq!(r631ka_579a80_plan(&f, 0, true).source_format, Some(2));
        f.bits = 24;
        assert_eq!(r631ka_579a80_plan(&f, 0, true).source_format, None);
        f.format = 7;
        f.bits = 16;
        f.block_align = 1;
        let p = r631ka_579a80_plan(&f, 0, true);
        assert_eq!(p.source_format, None);
        assert_eq!(p.args, None);
        assert!(!p.mark_status);
        assert_eq!(p.ret, 8);

        // 0xFE stops the scan: a later 0x84 cannot overwrite the sample rate
        let g = r631ka_579a80_apply(&[(0x84, 22050), (0xFE, 0), (0x84, 9999)]);
        assert_eq!(g.sample_rate, 22050);
        // open failure leaves mark_status clear but still returns 8
        let h = r631ka_579a80_apply(&[(0x92, 2), (0x83, 7)]);
        let p = r631ka_579a80_plan(&h, 0, false);
        assert_eq!(p.source_format, Some(3));
        assert!(!p.mark_status);
        assert_eq!(p.ret, 8);
    }

    #[test]
    fn r631ka_41fb30_switch() {
        assert_eq!(obs("7C3D0C"), [0; 7]);
        assert_eq!(obs("7C3CDC"), [0; 7]);
        assert_eq!(obs("5AEC04"), [1; 7]);
        assert_eq!(obs("5CEA74"), [0; 7]);
        assert_eq!(obs("5AEBF4"), [1; 7]);
        assert_eq!(obs("5AEBF8"), [1; 7]);
        assert_eq!(obs("41FBC6"), [0x808; 7]);
        assert_eq!(obs("41FC11"), [0x804; 7]);
        assert_eq!(obs("41FC5C"), [0x802; 7]);
        assert_eq!(obs("41FCA5"), [0x801; 7]);
        assert_eq!(obs("41FBE9"), [0x20808; 7]);
        assert_eq!(obs("41FC34"), [0x20804; 7]);
        assert_eq!(obs("41FC7F"), [0x20802; 7]);
        assert_eq!(obs("41FCC8"), [0x20801; 7]);

        let o = r631ka_41fb30_step(0, 0, 0, 1, 1, 1, 0x808, 0, 0x1234);
        assert_eq!(o.vol_5aec04, 1);
        assert_eq!(o.vol_5cea74, 0);
        assert!(o.probe_called);
        assert_eq!(o.mask, Some(0x808));
        assert_eq!(o.switch_arg, Some(0x808));
        assert!(o.post_called);
        assert!(!o.cleared_flags);
        assert_eq!(o.ret, 0x1234);

        let o = r631ka_41fb30_step(1, 0, 0, 1, 1, 1, 0x804, 0, 0x1234);
        assert_eq!(o.mask, Some(0x804));
        assert_eq!(o.switch_arg, Some(0x804));
        assert_eq!(o.ret, 0x1234);

        let o = r631ka_41fb30_step(2, 0, 0, 1, 1, 1, 0x808, 0, 0x7777);
        assert_eq!(o.vol_5cea74, 1);
        assert_eq!(o.mask, Some(0x808));
        assert_eq!(o.switch_arg, Some(0x20808));
        assert_eq!(o.ret, 0x7777);

        let o = r631ka_41fb30_step(0, 0, 0, 1, 1, 1, 0x7F7, -1, -5);
        assert_eq!(o.switch_arg, Some(-1));
        assert!(o.cleared_flags);
        assert!(!o.post_called);
        assert_eq!(o.ret, 0x7F7);

        let o = r631ka_41fb30_step(0, 0, 0, 1, 1, 1, 0x7F7, 0, 0x99);
        assert_eq!(o.switch_arg, Some(-1));
        assert!(o.post_called);
        assert!(!o.cleared_flags);
        assert_eq!(o.ret, 0x99);

        let o = r631ka_41fb30_step(0, 0, 1, 1, 1, 1, 0x802, 0, -3);
        assert_eq!(o.mask, Some(0x802));
        assert_eq!(o.switch_arg, Some(0x802));
        let o = r631ka_41fb30_step(1, 0, 1, 1, 1, 1, 0x801, 0, -4);
        assert_eq!(o.mask, Some(0x801));
        assert_eq!(o.switch_arg, Some(0x801));

        let o = r631ka_41fb30_step(0, 1, 0, 1, 0, 0, 0, 0, 0);
        assert_eq!(o.vol_5aec04, 0);
        assert_eq!(o.vol_5cea74, 0);
        assert!(!o.probe_called);
        assert_eq!(o.ret, 0);
        let o = r631ka_41fb30_step(2, 0, 0, 1, 0, 0, 0, 0, 0);
        assert_eq!(o.vol_5cea74, 1);
        assert_eq!(o.ret, 1);
        let o = r631ka_41fb30_step(0, 2, 0, 1, 1, 1, 0x808, 0, 5);
        assert_eq!(o.vol_5aec04, 1);
        assert_eq!(o.ret, 5);
        let o = r631ka_41fb30_step(0, 0, 0, 0, 1, 1, 0x808, 0, 5);
        assert_eq!(o.vol_5aec04, 1);
        assert_eq!(o.ret, 5);
    }
}
