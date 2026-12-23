//! Round 631 Batch KE -- dump-numeric alignment of 12 functions (517..531 B, callers=2).
//!
//! Evidence is the Hex-Rays body, the capstone disassembly of the pinned byte range
//! (a few decompiler gaps are corrected from the disassembly and recorded below), and
//! the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`; never
//! raw VA indexing).
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (6279 bytes total).  The
//! constants below hold the dumped globals/immediates the models are driven by;
//! `R631KE_U32_OBS` records the observed value in each of the seven dumps in
//! `R631KE_DUMPS` order.  The tests are table-driven over those constants.

#![allow(dead_code)]

pub const R631KE_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R631KeFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R631KE_FUNCS: [R631KeFn; 12] = [
    R631KeFn {
        name: "sub_4CAFA0",
        ea: 0x004C_AFA0,
        size: 517,
        sha256: "6c78a8ebc87de6ddec4e3a31b98eeeb0c7b836750ec6906b8631747ed3235774",
        fnv64: 0x0532_AF0B_3B46_58DB,
        semantic: "Hex-Rays emits only ';' (stack byte array).  Disassembly: if [8287D0]!=0 return eax unchanged; else stack colour {B=7C85EC low 3 bytes, A=0xFF at -9} and weight w=f32[7C85E8], target base=FF9696C8; each of the 3 low bytes out=clamp(round_nearest((in*(1-w)+base*w)*0.5)) using double 5995B3=0.5; output alpha=0xFF; return u32 at stack -0xC.  180 instructions end exactly at +517.",
        test: "r631ke_4cafa0_colour_blend",
    },
    R631KeFn {
        name: "sub_55F630",
        ea: 0x0055_F630,
        size: 518,
        sha256: "a9a415fa6b604c9d8e5c3b64f3db8e813ddce7e392c1a4ef96c2c3a39b1500e3",
        fnv64: 0x6512_CAA6_A28C_9646,
        semantic: "a4 = bit split: shift=8-a4, step=1<<shift (9EECB0), unit=1<<a4 (9EECB8/DC), pair=1<<(2*shift) (9EECBC), home=unit*unit (9EECE0); 55FE30 fills a3 with unit^3 dwords of -1.  For i<a1 where byte 5C4758[i]!=0: read 3 bytes at a2+4*i, c[b]=byte>>shift, residual[b]=byte-(step*c[b]+step/2), sq=sum residual^2, grad[b]=2*(pair*(c[b]+1)-step*byte), target= a5 + home*c[2] + unit*c[1] + c[0], offset= a3 + 4*(target-a5), then 55F840 walks the 8-neighbour square.  Loop index 9EECA4; carry 9EECB0 restored each iteration.",
        test: "r631ke_55f630_cell_split",
    },
    R631KeFn {
        name: "sub_5129B0",
        ea: 0x0051_29B0,
        size: 520,
        sha256: "b6a4c3782cf984c1e081cff11284f94b51f788b2b92131a301c482dcb38a3eec",
        fnv64: 0x701C_C612_FFDF_9C2D,
        semantic: "Mode switch on 8290A0: mode 0/1 clears 122880 bytes at 82AE98, 16 dwords 8524F8, sets 829078=829074=0, writes 12 to 16 dwords 848E98 and zeroes 16*599 dwords at +64*m (m=1..599).  mode 2/3 zero 8290AC/B4/BC/C0 and 829078, set 8290C8=2; mode 3 sets 8290C0=(8290B8!=0), mode 2 sets 8290B0=2,8290C4=8290B8=0.  Common: for ii=0,1 write 1 at 8294CC[36ii], 0 at D0/D4/D8[36ii], 1 at 32 words 8294DC[36ii..]; zero 8 dwords 82907C; returns last kk=7.",
        test: "r631ke_5129b0_mode_reset",
    },
    R631KeFn {
        name: "sub_40DD90",
        ea: 0x0040_DD90,
        size: 521,
        sha256: "e54dc0a689de35ae6959fb679640af648452baf85fa786e4f9c650f2d098d376",
        fnv64: 0x1AFC_4D6C_4B12_DF3D,
        semantic: "Direction = +2 if 7C4CF0 != ((byte[a1+0x5a9]&2)==0 ? 1:0), else -2.  index = a1[0xf8/4] + dir; wrap by +/-65A9D0 (one add or one subtract; n from dump is 1087).  Returns (f32) dot(a1+0x14, table_row[idx]+36..44) with table base 64F1A4 stride 84; sub_5470C0 is the 3-term dot product.  Decompiler duplicated the condition; disassembly is a single parity + two-step compare.",
        test: "r631ke_40dd90_sector_wrap",
    },
    R631KeFn {
        name: "sub_4ECDA0",
        ea: 0x004E_CDA0,
        size: 521,
        sha256: "7abab39a10a0a5e4663483b0d35404f732e21a27f179df3fb71af141677ac982",
        fnv64: 0xB59A_7FFC_BFB6_C001,
        semantic: "if 0<=a2<a1[71] (0x11c): count=a1[328+a2] (0x520), group=a1[264+a2] (0x420); base=a1+0x2038; three float3 arrays at base+a1[5]+12*group, base+a1[13]+12*group, base+a1[11]+12*group; for each of count entries multiply x by a3, y by a4, z by a5.  Returns count on the valid path (post-loop eax) and a2 when out of range.  Disassembly confirms 12-byte stride and the three out-of-line group offsets.",
        test: "r631ke_4ecda0_axis_scale",
    },
    R631KeFn {
        name: "sub_51CCE0",
        ea: 0x0051_CCE0,
        size: 521,
        sha256: "9b603c12a0c55358aed396919bd24ea2b33edc1921d9b3ceac1fff23b7ade7a3",
        fnv64: 0x850E_98E8_5C37_613F,
        semantic: "Gate: continue only when 7C4BEC>=2 and 7C4BE4<=1, else return input.  If 82651C==2 and input!=0: write 5BF26C=1,853B24=0,853B1C=1,853B20=0,853B18=0, call 52BAE0, set 853B38=2, word 82650E=1, call 517360(23,0,0,0), return 0.  Else when arg,855454==0,85545C==0 and 521780()>855460+32: post pause start (855454=1; if 82650C!=0 set 85545C=521740(), else 0).  Then finish only when 855454!=0, 85545C!=0 and 521780()>=85545C: 5BF26C=1, 855460=max(521790(),521780()), 855458=0, 4FBF90(30,8,0), clear 855454/85545C, drain while 552010()!=0 via 54A790(), return 1.",
        test: "r631ke_51cce0_pause_gate",
    },
    R631KeFn {
        name: "sub_5008C0",
        ea: 0x0050_08C0,
        size: 522,
        sha256: "1352329d69bf136aee24c6dadf73fed2be382036cfd9ff9cb1f299d4649338a1",
        fnv64: 0x7CC8_639A_501D_C4C8,
        semantic: "a1=state (eax), a2=path point (edx).  a1[0x4ec] += flag?1:2; acc=a2[0x2c]=flag?a1[0x510]:a1[0x514].  C=a2[4]*a2[8], D=hypot(a2[0x10],a2[0x18]); if D>C: w=0.7 when 7C4BEC>1 or 7C4BF4 in {1,2}, else 0.95-0.25*a1[0x218][0x54]; w=max(w,0.5); acc=(acc+D-C)*w; else acc=0.  clamp acc=min(acc,a1[0x544]).  residual=C*(1-table), table=a1[0x538+4*a1[0xe0]] bits; ratio= |residual|<|D| ? |residual/D| : 0.75; a2[0x1c]=500EB0(a1)*a2[0x10]*ratio; a2[0x20]=0; a2[0x24]=a2[0]*ratio; if byte[a1+0x453]==1 multiply 1c and 24 by 0.05; store acc to a1[0x510] (flag) or a1[0x514].",
        test: "r631ke_5008c0_approach_update",
    },
    R631KeFn {
        name: "sub_4F4F90",
        ea: 0x004F_4F90,
        size: 524,
        sha256: "b42d49385e940805ef40e9b35210f3734bafc01aafabeb3529c8a5f11a1df87d",
        fnv64: 0x4D3C_3E0C_0C44_9702,
        semantic: "45DC20(a1,v12) fills 84 floats; loop i=0..7: copy 20 dwords a1[0xf8] to classification struct, transform v12[3i..3i+3] by 3x3 matrix at a1+0x34 (row-major m0..m8, result[k]=v0*m[k]+v1*m[3+k]+v2*m[6+k]) plus translation a1+8, call 439FE0, gate: ptr16!=0 && [struct+76]==0 && ((byte[ptr17+8]&31) not in {0,14}); then diff=out-*(float**)&struct[5]; if dot(diff, struct+36)<0 and 45B200(a1,out,&ref,dir, flt_5BFC80[a1[0x1d8/4]])!=0 set result=1.  Table 5BFC80 = {1.0,0.98,0.93,0.9}.",
        test: "r631ke_4f4f90_transform_filter",
    },
    R631KeFn {
        name: "sub_401DC0",
        ea: 0x0040_1DC0,
        size: 525,
        sha256: "59c608ddcb5aba6100f9657162c9ae37e9028ecbbf4d38bc5d01bc573aba0cdb",
        fnv64: 0x5126_C304_3401_ED06,
        semantic: "copy 36 bytes identity 5C3A3C into a1+0x93c; idx=a1[0xf8/4]; sign=0; diff=a1+8 minus table_row[idx][0..3]; dot1=dot(diff,table_row[idx]+36); if dot1>0 sign^=1; dot2=dot(a1+0x160,table_row[idx]+24); if dot2<0 sign^=1; call 401CD0(a1,sign), 439830(&stack,a1+0x960,idx); if ([struct+76]!=0 || [struct+64]==0 || cls==0 || cls==0xE) sign^=1, repeat both calls; then a1[0x930]=1, a1[0x934]=1, a1[0x938]=sign; return sign.  cls=[struct+68] byte +8 &31 (1 when ptr==0).",
        test: "r631ke_401dc0_heading_sign",
    },
    R631KeFn {
        name: "sub_54FC20",
        ea: 0x0054_FC20,
        size: 528,
        sha256: "a025295e4adf3799d5e4eb1fbb258ddc1489a74b08ee070753bc607219bc7efc",
        fnv64: 0x3CE3_7FE7_95F8_2741,
        semantic: "Display-mode setup: null a1 uses 9ED650.  Fail (error ptr 5C5A24=5AA118, return 0) when *v1==0 or v1[278]==0, SetCooperativeLevel(vtable+80)!=0, EnumDisplayModes(vtable+32)!=0 or mode allocation null.  coop code = (byte[0x461]!=0 ? (5C4378 ? 0x51:0x11) : 8).  Free v1[4], count=max(9E94F0,16), alloc DDRAWMODES count*20 bytes; enum again; v1[10]=0x300, v1[11]=0x100; if byte[0x461]!=0 || v1[1]!=0 set v1[1]=0 else QueryInterface(vtable+16) and set mode on the new object (vtable+32); success error=0 return 1.  Disasm shows the decompiler's 'string ptr != null' tests fold to the always-nonzero 5AA140/5AA160/5AA17C/5AA1A0/5AA1AC/5AA1D4 addresses, so every failure stores the same 5AA118.",
        test: "r631ke_54fc20_display_modes",
    },
    R631KeFn {
        name: "sub_4F1A30",
        ea: 0x004F_1A30,
        size: 531,
        sha256: "d62351e9687c1f741f88e142f591513edbf530c51e19c9fdb20cf251e2dc1f3d",
        fnv64: 0xA790_51FB_FC10_BE88,
        semantic: "v18=4F2830(a2); 4FB790(1,3); 826518=edx(return); 8244D8=0x0FFFFFFF; byte 826544=1; word 82656A=0; 826568=1; 82656C=0; with i=1..7 *((u16*)82656A+2*(i+1))=-1; 4F2E40(); byte-copy string a1 to 823D14; 823D44=(82651C!=0)?8:2; if 823E00!=0 557120(); 823E00=0; callback= (823E1C[11*v18]!=0 ? (0,0):(4F2B90,1030)); 556FD0(v20,v15,arg, 11*v18 table, 5BD03C) ==0 -> 481FF0(0x2f9),4FB790(0),return 0.  Else 823E00=a2, 4FB9C0(); if 823E1C[11*v18]!=0: old=5C3998, set 16, 557190(4F2B30,&823D14,&local) failure -> 5C3998=0,481FF0(0x2f9),557510(),4E9E00(),4FB790(0),return 0; success restores old.  Final 8244D4=1, return 1.",
        test: "r631ke_4f1a30_session_open",
    },
    R631KeFn {
        name: "sub_565EC4",
        ea: 0x0056_5EC4,
        size: 531,
        sha256: "7bdd29c0c1f74bb77b4f04f1e68973ecf0a1d9a8307a61eddedce022f2cb60a3",
        fnv64: 0x5EA1_8FC0_7A15_5612,
        semantic: "if byte 9EF370==0 return -10.  v5=A11230[a1]; 54B904(); v9=564B1C(*(u32*)a4, edx=1, ebx=(i8)a4[3]); if v9<0: 54B91C(), return -9.  Record v5 (dword 0=[esp] uninitialised stack dword, 54B904 only locks and does not write it, 4=0, 0xa=0,0xc=-1,0xe=0,0x10=0,0x14=0,0x24=*a2).  Entry v10=9EF3B8+100*v9: byte a=FF, f=a3[7], 2c=a4[7],2e=a4[8],2f=a3[9],30=1,31=0,32=0,33=1,34=a4[9],35=a3[10],36=0,37=0,3d=a3[7]; u16 5c=a4[4..6],60=a3[12..14],5a=100*(i8)a4[10],5e=0; dword 14=0,1c=((i8)a3[8]<<16),20=0,24=0x7f0000,28=0x7fffffff,40..54=0.  Then 567CFC(v9),566670(v9,a2), 57C5F4(edx=v9, ecx=((i8)entry[0x2a]), ebx=((i8)entry[0xc]), stack args entry[0x5e,u16], quotient/(0x3f01), (i8)a4[8]); if <0 cleanup 564E04(v9),54B91C() (push/pop edx so the negative 57C5F4 code is returned in edx); else 54B91C() and return v5[0].",
        test: "r631ke_565ec4_slot_alloc",
    },
];

pub const R631KE_TOTAL_BYTES: u32 = 6279;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R631KE_DUMPS)
// ---------------------------------------------------------------------------

pub struct R631KeObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R631KE_U32_OBS: &[R631KeObs] = &[
    R631KeObs {
        label: "8287D0",
        ea: 0x0082_87D0,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R631KeObs {
        label: "7C85E8",
        ea: 0x007C_85E8,
        vals: [
            0x3F40_0000,
            0x3F40_0000,
            0x3F40_0000,
            0x3F40_0000,
            0x3F40_0000,
            0,
            0x3F40_0000,
        ],
    },
    R631KeObs {
        label: "7C85EC",
        ea: 0x007C_85EC,
        vals: [
            0x0096_96C8,
            0x0096_96C8,
            0x0096_96C8,
            0x0096_96C8,
            0x0096_96C8,
            0,
            0x0096_96C8,
        ],
    },
    R631KeObs {
        label: "5995B3_LO",
        ea: 0x0059_95B3,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R631KeObs {
        label: "5995B3_HI",
        ea: 0x0059_95B7,
        vals: [0x3FE0_0000; 7],
    },
    R631KeObs {
        label: "9EECB8",
        ea: 0x009E_ECB8,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9EECB0",
        ea: 0x009E_ECB0,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9EECBC",
        ea: 0x009E_ECBC,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9EECE0",
        ea: 0x009E_ECE0,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9EECDC",
        ea: 0x009E_ECDC,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9EECA4",
        ea: 0x009E_ECA4,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9EECC8",
        ea: 0x009E_ECC8,
        vals: [0; 7],
    },
    R631KeObs {
        label: "8290A0",
        ea: 0x0082_90A0,
        vals: [0; 7],
    },
    R631KeObs {
        label: "829074",
        ea: 0x0082_9074,
        vals: [64, 56, 56, 80, 84, 0, 56],
    },
    R631KeObs {
        label: "82907C",
        ea: 0x0082_907C,
        vals: [24, 9, 10, 15, 17, 0, 11],
    },
    R631KeObs {
        label: "8294CC",
        ea: 0x0082_94CC,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R631KeObs {
        label: "829078",
        ea: 0x0082_9078,
        vals: [0; 7],
    },
    R631KeObs {
        label: "7C4CF0",
        ea: 0x007C_4CF0,
        vals: [0; 7],
    },
    R631KeObs {
        label: "65A9D0",
        ea: 0x0065_A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R631KeObs {
        label: "64F1A4",
        ea: 0x0064_F1A4,
        vals: [
            0x05C3_702C,
            0x032A_702C,
            0x0335_702C,
            0x032C_702C,
            0x032A_702C,
            0,
            0x0322_702C,
        ],
    },
    R631KeObs {
        label: "7C4BEC",
        ea: 0x007C_4BEC,
        vals: [0; 7],
    },
    R631KeObs {
        label: "7C4BE4",
        ea: 0x007C_4BE4,
        vals: [0; 7],
    },
    R631KeObs {
        label: "82651C",
        ea: 0x0082_651C,
        vals: [0; 7],
    },
    R631KeObs {
        label: "855454",
        ea: 0x0085_5454,
        vals: [0; 7],
    },
    R631KeObs {
        label: "85545C",
        ea: 0x0085_545C,
        vals: [0; 7],
    },
    R631KeObs {
        label: "855460",
        ea: 0x0085_5460,
        vals: [32, 32, 32, 32, 32, 0, 32],
    },
    R631KeObs {
        label: "82650C",
        ea: 0x0082_650C,
        vals: [1; 7],
    },
    R631KeObs {
        label: "59BC9C",
        ea: 0x0059_BC9C,
        vals: [0x3E80_0000; 7],
    },
    R631KeObs {
        label: "59BCA0",
        ea: 0x0059_BCA0,
        vals: [0x3F73_3333; 7],
    },
    R631KeObs {
        label: "59BCA4",
        ea: 0x0059_BCA4,
        vals: [0x3F00_0000; 7],
    },
    R631KeObs {
        label: "59BCA8",
        ea: 0x0059_BCA8,
        vals: [0x3D4C_CCCD; 7],
    },
    R631KeObs {
        label: "7C4BF4",
        ea: 0x007C_4BF4,
        vals: [0; 7],
    },
    R631KeObs {
        label: "5C3998",
        ea: 0x005C_3998,
        vals: [0; 7],
    },
    R631KeObs {
        label: "5C4378",
        ea: 0x005C_4378,
        vals: [1; 7],
    },
    R631KeObs {
        label: "5C5A24",
        ea: 0x005C_5A24,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9E94F0",
        ea: 0x009E_94F0,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9E94F8",
        ea: 0x009E_94F8,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9ED650_0",
        ea: 0x009E_D650,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9EDAA8",
        ea: 0x009E_DAA8,
        vals: [
            0x0026_0594,
            0x00ED_0200,
            0x004F_068A,
            0x08F1_05FE,
            0x03AE_074C,
            0x027F_0CEE,
            0x0CEB_0750,
        ],
    },
    R631KeObs {
        label: "9EDB11",
        ea: 0x009E_DB11,
        vals: [
            0x0000_B40F,
            0x0000_1F0F,
            0x0000_1F0F,
            0x0002_8F0F,
            0x0000_1F0F,
            0x0000_A80F,
            0x0000_1F0F,
        ],
    },
    R631KeObs {
        label: "5BD05D",
        ea: 0x005B_D05D,
        vals: [0; 7],
    },
    R631KeObs {
        label: "826518",
        ea: 0x0082_6518,
        vals: [0; 7],
    },
    R631KeObs {
        label: "8244D8",
        ea: 0x0082_44D8,
        vals: [0; 7],
    },
    R631KeObs {
        label: "826544",
        ea: 0x0082_6544,
        vals: [0; 7],
    },
    R631KeObs {
        label: "826566",
        ea: 0x0082_6566,
        vals: [0x0001_0000; 7],
    },
    R631KeObs {
        label: "82656A",
        ea: 0x0082_656A,
        vals: [0; 7],
    },
    R631KeObs {
        label: "82656E",
        ea: 0x0082_656E,
        vals: [0; 7],
    },
    R631KeObs {
        label: "823D44",
        ea: 0x0082_3D44,
        vals: [0; 7],
    },
    R631KeObs {
        label: "823E00",
        ea: 0x0082_3E00,
        vals: [0; 7],
    },
    R631KeObs {
        label: "823E1C",
        ea: 0x0082_3E1C,
        vals: [0; 7],
    },
    R631KeObs {
        label: "8244D4",
        ea: 0x0082_44D4,
        vals: [0; 7],
    },
    R631KeObs {
        label: "9EF370",
        ea: 0x009E_F370,
        vals: [
            0x0020_7F01,
            0x0020_7F01,
            0x0020_7F01,
            0x0020_7F01,
            0x0020_7F01,
            0x0020_7F01,
            0x0020_0001,
        ],
    },
    R631KeObs {
        label: "A11230",
        ea: 0x00A1_1230,
        vals: [
            0x0536_EB20,
            0x029D_EB20,
            0x02A8_EB20,
            0x029F_EB20,
            0x029D_EB20,
            0x029D_EB20,
            0x0295_EB20,
        ],
    },
    R631KeObs {
        label: "9F033C",
        ea: 0x009F_033C,
        vals: [64, 64, 64, 64, 64, 0, 64],
    },
    R631KeObs {
        label: "9EF3B8",
        ea: 0x009E_F3B8,
        vals: [0x4A0, 0x4A0, 0x4A0, 0x4A0, 0x4A0, 0x20, 0x4A0],
    },
];

// Static tables repeated identically in all seven dumps.
pub const R631KE_5C3A3C: [u32; 9] = [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000];
pub const R631KE_5BFC80: [u32; 4] = [0x3F80_0000, 0x3F7A_E148, 0x3F6E_147B, 0x3F66_6666];
pub const R631KE_5C4758_HEAD: [u8; 16] = [1; 16];
pub const R631KE_64F1A4_ROW0: [u32; 21] = [
    0xBF66_E200,
    0xBD4B_D000,
    0x3FF3_C880,
    0,
    0x3F7C_0000,
    0,
    0x3F4A_0000,
    0,
    0xBF18_0000,
    0xBF1A_0000,
    0,
    0xBF48_0000,
    0x419D_C33F,
    0x419D_C33F,
    0x4090_0000,
    0x4090_0000,
    0xFFFF_FFFF,
    1,
    1,
    0x07F0,
    0x0304,
];
pub const R631KE_64F1A4_ROW1: [u32; 21] = [
    0x4031_5480,
    0xBD74_E000,
    0xBF63_ED00,
    0,
    0x3F7C_0000,
    0,
    0x3F4A_0000,
    0,
    0xBF18_0000,
    0xBF18_0000,
    0,
    0xBF4A_0000,
    0x419E_000D,
    0x419E_000D,
    0x4080_0000,
    0x4080_0000,
    0xFFFF_FFFF,
    1,
    1,
    0x07F0,
    0x0304,
];

// ---------------------------------------------------------------------------
// Pure models of the twelve functions
// ---------------------------------------------------------------------------

/// sub_4CAFA0: x87 helper, modelled with f64.  Channels are stored in BGRA bytes.
pub fn r631ke_4cafa0_colour(inp: u32, bypass: u32, w_bits: u32, base_rgb: u32) -> u32 {
    if bypass != 0 {
        return inp;
    }
    let w = f64::from(f32::from_bits(w_bits));
    let base = (base_rgb & 0x00FF_FFFF) | 0xFF00_0000;
    let mut out = 0xFF00_0000u32;
    for ch in 0..3u32 {
        let i = f64::from((inp >> (8 * ch)) & 0xFF);
        let b = f64::from((base >> (8 * ch)) & 0xFF);
        let v = ((i * (1.0 - w) + b * w) * 0.5)
            .round_ties_even()
            .clamp(0.0, 255.0);
        out |= (v as u32) << (8 * ch);
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R631Ke55f630 {
    pub shift: u32,
    pub step: u32,
    pub unit: u32,
    pub pair: u32,
    pub home: u32,
    pub fill_dwords: u32,
    pub c: [u32; 3],
    pub rem: [i32; 3],
    pub sq: i32,
    pub grad: [i32; 3],
    pub target: u32,
    pub byte_offset: u32,
}

pub fn r631ke_55f630_model(a4: u32, a3: u32, a5: u32, bytes: [u8; 3]) -> R631Ke55f630 {
    let shift = 8 - a4;
    let unit = 1u32 << a4;
    let step = 1u32 << shift;
    let pair = 1u32 << (2 * shift);
    let home = unit * unit;
    let fill_dwords = unit * unit * unit;
    let mut c = [0u32; 3];
    let mut rem = [0i32; 3];
    let mut grad = [0i32; 3];
    let mut sq = 0i32;
    for ch in 0..3 {
        let b = u32::from(bytes[ch]);
        c[ch] = b >> shift;
        rem[ch] = (b as i32) - (step as i32 * c[ch] as i32 + (step / 2) as i32);
        grad[ch] = 2 * (pair as i32 * (c[ch] as i32 + 1) - step as i32 * b as i32);
        sq += rem[ch] * rem[ch];
    }
    let target = a5 + home * c[2] + unit * c[1] + c[0];
    R631Ke55f630 {
        shift,
        step,
        unit,
        pair,
        home,
        fill_dwords,
        c,
        rem,
        sq,
        grad,
        target,
        byte_offset: a3 + 4 * (target - a5),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct R631Ke5129b0Plan {
    pub clear_bytes: u32,
    pub clear_dwords: u32,
    pub fill12_dwords: u32,
    pub clear_tail_dwords: u32,
    pub d078: Option<u32>,
    pub d074: Option<u32>,
    pub d0ac: Option<u32>,
    pub d0b4: Option<u32>,
    pub d0bc: Option<u32>,
    pub d0c0: Option<u32>,
    pub d0c8: Option<u32>,
    pub d0b0: Option<u32>,
    pub d0c4: Option<u32>,
    pub d0b8: Option<u32>,
    pub pair_blocks: u32,
    pub pair_dc_ones: u32,
    pub zero_07c: u32,
    pub ret: u32,
}

pub fn r631ke_5129b0_plan(mode: u32, b8: u32) -> R631Ke5129b0Plan {
    let mut p = R631Ke5129b0Plan {
        pair_blocks: 2,
        pair_dc_ones: 64,
        zero_07c: 8,
        ret: 7,
        ..Default::default()
    };
    if mode <= 1 {
        p.clear_bytes = 122_880;
        p.clear_dwords = 16;
        p.fill12_dwords = 16;
        p.clear_tail_dwords = 599 * 16;
        p.d078 = Some(0);
        p.d074 = Some(0);
    } else if mode == 2 || mode == 3 {
        p.d078 = Some(0);
        p.d0ac = Some(0);
        p.d0b4 = Some(0);
        p.d0bc = Some(0);
        p.d0c0 = Some(0);
        p.d0c8 = Some(2);
        if mode == 3 {
            p.d0c0 = Some(u32::from(b8 != 0));
        } else {
            p.d0b0 = Some(2);
            p.d0c4 = Some(0);
            p.d0b8 = Some(0);
        }
    }
    p
}

pub fn r631ke_40dd90_index(cur: i32, bit2: bool, glob: u32, n: i32) -> i32 {
    let parity = if bit2 { 0 } else { 1 };
    let same = parity == glob;
    let dir = if same { -2 } else { 2 };
    let mut v = cur + dir;
    if v < 0 {
        v += n;
    } else if v >= n {
        v -= n;
    }
    v
}

pub fn r631ke_dot3(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    a[2] * b[2] + a[1] * b[1] + a[0] * b[0]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R631Ke4ecda0Targets {
    pub count: u32,
    pub offsets: [u32; 3],
    pub ret: i32,
}

pub fn r631ke_4ecda0_targets(
    a2: i32,
    limit: i32,
    count: u32,
    group: u32,
    group_offsets: [u32; 3],
) -> Option<R631Ke4ecda0Targets> {
    if a2 < 0 || a2 >= limit {
        return None;
    }
    let mut offsets = [0u32; 3];
    for k in 0..3 {
        offsets[k] = 0x2038 + group_offsets[k] + 12 * group;
    }
    Some(R631Ke4ecda0Targets {
        count,
        offsets,
        ret: count as i32,
    })
}

pub fn r631ke_4ecda0_scale(buf: &mut [f32], count: u32, factors: [f32; 3]) {
    for i in 0..count as usize {
        for ch in 0..3 {
            buf[3 * i + ch] *= factors[ch];
        }
    }
}

pub fn r631ke_51cce0_gate(mode: u32, be4: u32) -> bool {
    mode >= 2 && be4 <= 1
}

/// returns true when now > timeout+32 (strict; the compare is `jge` = skip when timeout+32 >= now).
pub fn r631ke_51cce0_trigger(arg: bool, b454: u32, b45c: u32, timeout460: u32, now: i64) -> bool {
    arg && b454 == 0 && b45c == 0 && now > i64::from(timeout460) + 32
}

/// 0 = pending, 1 = completed.  Condition: b454!=0 && b45c!=0 && now>=b45c.
pub fn r631ke_51cce0_finish(b454: u32, b45c: u32, now: i64) -> u32 {
    if b454 == 0 || b45c == 0 || now < i64::from(b45c) {
        0
    } else {
        1
    }
}

/// Values written by the 82651C==2 pause branch, in order:
/// [5BF26C, 853B24, 853B1C, 853B20, 853B18, 853B38, word 82650E].
pub const R631KE_51CCE0_PAUSE2: [u32; 7] = [1, 0, 1, 0, 0, 2, 1];

#[derive(Clone, Copy, Debug)]
pub struct R631Ke5008c0Case {
    pub flag: bool,
    pub prev510: f32,
    pub prev514: f32,
    pub ab: f32,
    pub d16: f32,
    pub d18: f32,
    pub limit: f32,
    pub speed: f32,
    pub table: f32,
    pub mode_gt1: bool,
    pub mode_f4: u32,
    pub curve: f32,
    pub a0: f32,
    pub flag453: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct R631Ke5008c0Out {
    pub inc: u32,
    pub out1c: f32,
    pub out20: f32,
    pub out24: f32,
    pub next510: f32,
    pub next514: f32,
}

pub fn r631ke_5008c0_update(c: &R631Ke5008c0Case) -> R631Ke5008c0Out {
    let d = (c.d16 * c.d16 + c.d18 * c.d18).sqrt();
    let mut acc = if c.flag { c.prev510 } else { c.prev514 };
    if d > c.ab {
        let mut w = if c.mode_gt1 || c.mode_f4 == 1 || c.mode_f4 == 2 {
            0.7
        } else {
            0.95 - 0.25 * c.speed
        };
        if w < 0.5 {
            w = 0.5;
        }
        acc = (acc + d - c.ab) * w;
    } else {
        acc = 0.0;
    }
    if acc > c.limit {
        acc = c.limit;
    }
    let residual = c.ab - c.ab * c.table;
    let ratio = if residual.abs() < d.abs() {
        (residual / d).abs()
    } else {
        0.75
    };
    let mut out1c = c.curve * c.d16 * ratio;
    let out20 = 0.0;
    let mut out24 = c.a0 * ratio;
    if c.flag453 {
        out1c *= 0.05;
        out24 *= 0.05;
    }
    let (next510, next514) = if c.flag {
        (acc, c.prev514)
    } else {
        (c.prev510, acc)
    };
    R631Ke5008c0Out {
        inc: if c.flag { 1 } else { 2 },
        out1c,
        out20,
        out24,
        next510,
        next514,
    }
}

pub fn r631ke_4f4f90_transform(m: &[f32; 9], t: &[f32; 3], v: &[f32; 3]) -> [f32; 3] {
    [
        v[0] * m[0] + v[1] * m[3] + v[2] * m[6] + t[0],
        v[0] * m[1] + v[1] * m[4] + v[2] * m[7] + t[1],
        v[0] * m[2] + v[1] * m[5] + v[2] * m[8] + t[2],
    ]
}

pub fn r631ke_4f4f90_gate(ptr16: bool, byte8: u8, v19: u32) -> bool {
    if !ptr16 || v19 != 0 {
        return false;
    }
    let cls = u32::from(byte8 & 0x1F);
    cls != 0 && cls != 0xE
}

pub fn r631ke_4f4f90_hit(dot: f32, ptr16: bool, byte8: u8, v19: u32, callback: bool) -> bool {
    r631ke_4f4f90_gate(ptr16, byte8, v19) && dot < 0.0 && callback
}

pub fn r631ke_401dc0_class(has_ptr: bool, byte8: u8) -> u32 {
    if has_ptr {
        u32::from(byte8 & 0x1F)
    } else {
        1
    }
}

pub fn r631ke_401dc0_sign(dot_table_dir: f32, dot_aux_dir: f32) -> u32 {
    u32::from(dot_table_dir > 0.0) ^ u32::from(dot_aux_dir < 0.0)
}

pub fn r631ke_401dc0_gate(v16: u32, v19: u32, cls: u32) -> bool {
    v19 != 0 || v16 == 0 || cls == 0 || cls == 0xE
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum R631Ke54fc20Fail {
    None,
    NoDevice,
    NoMode,
    SetCoop,
    Enum,
    Alloc,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R631Ke54fc20Out {
    pub ret: u32,
    pub err: u32,
    pub coop: u32,
    pub cap: u32,
    pub alloc_bytes: u32,
    pub enum_calls: u32,
    pub query_iface: bool,
    pub freed_modebuf: bool,
    pub width: u32,
    pub height: u32,
}

pub fn r631ke_54fc20_run(
    fail: R631Ke54fc20Fail,
    coop_flag: bool,
    win: bool,
    has_iface: bool,
    count: u32,
    had_modebuf: bool,
) -> R631Ke54fc20Out {
    let fail = fail;
    let mut o = R631Ke54fc20Out {
        ret: 0,
        err: 0,
        coop: 0,
        cap: 0,
        alloc_bytes: 0,
        enum_calls: 0,
        query_iface: false,
        freed_modebuf: false,
        width: 0,
        height: 0,
    };
    if fail == R631Ke54fc20Fail::NoDevice {
        o.err = 0x005A_A118;
        return o;
    }
    if fail == R631Ke54fc20Fail::NoMode {
        o.err = 0x005A_A118;
        return o;
    }
    o.coop = if coop_flag {
        if win {
            0x51
        } else {
            0x11
        }
    } else {
        8
    };
    if fail == R631Ke54fc20Fail::SetCoop {
        o.err = 0x005A_A118;
        return o;
    }
    o.enum_calls = 1;
    if fail == R631Ke54fc20Fail::Enum {
        o.err = 0x005A_A118;
        return o;
    }
    o.freed_modebuf = had_modebuf;
    o.cap = count.max(16);
    o.alloc_bytes = 20 * o.cap;
    if fail == R631Ke54fc20Fail::Alloc {
        o.err = 0x005A_A118;
        return o;
    }
    o.enum_calls = 2;
    o.width = 0x300;
    o.height = 0x100;
    if !(coop_flag || has_iface) {
        o.query_iface = true;
    }
    o.ret = 1;
    o.err = 0;
    o
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R631Ke4f1a30Out {
    pub ret: u32,
    pub d8244d4: u32,
    pub c3998: u32,
    pub d823e00: u32,
}

pub fn r631ke_4f1a30_d44(mode_82651c: u32) -> u32 {
    if mode_82651c != 0 {
        8
    } else {
        2
    }
}

pub fn r631ke_4f1a30_callback(entry: u32) -> (u32, u32) {
    if entry != 0 {
        (0, 0)
    } else {
        (0x004F_2B90, 1030)
    }
}

pub fn r631ke_4f1a30_word(i: i32) -> u16 {
    if (1..8).contains(&i) {
        0xFFFF
    } else {
        0
    }
}

pub fn r631ke_4f1a30_finish(
    has_entry: bool,
    sub_ok: bool,
    sub2_ok: bool,
    old_c3998: u32,
    arg: u32,
) -> R631Ke4f1a30Out {
    let mut o = R631Ke4f1a30Out {
        ret: 0,
        d8244d4: 0,
        c3998: old_c3998,
        d823e00: 0,
    };
    if !sub_ok {
        return o;
    }
    o.d823e00 = arg;
    if has_entry {
        o.c3998 = 16;
        if !sub2_ok {
            o.c3998 = 0;
            return o;
        }
        o.c3998 = old_c3998;
    }
    o.d8244d4 = 1;
    o.ret = 1;
    o
}

pub fn r631ke_565ec4_ret(enabled: bool, alloc_res: i32, push_res: i32, stamp: u32) -> i32 {
    if !enabled {
        -10
    } else if alloc_res < 0 {
        -9
    } else if push_res < 0 {
        push_res
    } else {
        stamp as i32
    }
}

fn r631ke_w16(b: &mut [u8], off: usize, v: u16) {
    let x = v.to_le_bytes();
    b[off..off + 2].copy_from_slice(&x);
}

fn r631ke_w32(b: &mut [u8], off: usize, v: u32) {
    let x = v.to_le_bytes();
    b[off..off + 4].copy_from_slice(&x);
}

fn r631ke_r16(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

/// Writes the deterministic part of sub_565EC4's record (`rec`, >=0x28 bytes) and
/// table entry (`ent`, >=0x64 bytes).
pub fn r631ke_565ec4_write(
    rec: &mut [u8],
    ent: &mut [u8],
    stamp: u32,
    a2_first: u32,
    a3: &[u8],
    a4: &[u8],
) {
    r631ke_w32(rec, 0x00, stamp);
    r631ke_w32(rec, 0x04, 0);
    r631ke_w16(rec, 0x0A, 0);
    r631ke_w16(rec, 0x0C, 0xFFFF);
    r631ke_w16(rec, 0x0E, 0);
    r631ke_w32(rec, 0x10, 0);
    r631ke_w32(rec, 0x14, 0);
    r631ke_w32(rec, 0x24, a2_first);

    ent[0x0A] = 0xFF;
    ent[0x0F] = a3[7];
    r631ke_w16(ent, 0x5C, r631ke_r16(a4, 4));
    r631ke_w16(ent, 0x60, r631ke_r16(a3, 12));
    r631ke_w32(ent, 0x14, 0);
    r631ke_w32(ent, 0x20, 0);
    r631ke_w32(ent, 0x28, 0x7FFF_FFFF);
    r631ke_w32(ent, 0x24, 0x007F_0000);
    r631ke_w32(ent, 0x1C, ((a3[8] as i8 as i32) << 16) as u32);
    ent[0x2C] = a4[7];
    ent[0x2E] = a4[8];
    ent[0x30] = 1;
    ent[0x31] = 0;
    ent[0x32] = 0;
    ent[0x33] = 1;
    ent[0x2F] = a3[9];
    ent[0x34] = a4[9];
    ent[0x35] = a3[10];
    r631ke_w16(ent, 0x5A, (100 * (a4[10] as i8 as i32)) as i16 as u16);
    ent[0x37] = 0;
    ent[0x36] = 0;
    for off in [0x40usize, 0x44, 0x48, 0x4C, 0x50, 0x54] {
        r631ke_w32(ent, off, 0);
    }
    ent[0x3D] = a3[7];
    r631ke_w16(ent, 0x5E, 0);
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R631KE_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{} != {}", a, b);
    }

    #[test]
    fn r631ke_code_pins_total() {
        assert_eq!(R631KE_DUMPS.len(), 7);
        assert_eq!(R631KE_FUNCS.len(), 12);
        let mut total = 0u32;
        let mut shas = std::collections::BTreeSet::new();
        for f in R631KE_FUNCS.iter() {
            assert!(f.size >= 517 && f.size <= 531);
            assert!(f.test.starts_with("r631ke_"));
            assert_eq!(f.sha256.len(), 64);
            assert!(shas.insert(f.sha256));
            assert_ne!(f.fnv64, 0);
            total += u32::from(f.size);
        }
        assert_eq!(total, R631KE_TOTAL_BYTES);
        assert_eq!(R631KE_TOTAL_BYTES, 6279);
        let sizes: Vec<u16> = R631KE_FUNCS.iter().map(|f| f.size).collect();
        assert_eq!(
            sizes,
            vec![517, 518, 520, 521, 521, 521, 522, 524, 525, 528, 531, 531]
        );
        assert_eq!(R631KE_FUNCS[0].ea, 0x004C_AFA0);
        assert_eq!(R631KE_FUNCS[11].ea, 0x0056_5EC4);
        let mut labels = std::collections::BTreeSet::new();
        for o in R631KE_U32_OBS {
            assert!(labels.insert(o.label), "duplicate obs label {}", o.label);
            assert_eq!(o.vals.len(), 7);
        }
        assert_eq!(R631KE_64F1A4_ROW0.len(), 21);
        assert_eq!(R631KE_64F1A4_ROW1.len(), 21);
        assert_eq!(
            R631KE_5C3A3C,
            [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000]
        );
        assert_eq!(R631KE_5C4758_HEAD, [1u8; 16]);
        assert_eq!(
            R631KE_5BFC80,
            [0x3F80_0000, 0x3F7A_E148, 0x3F6E_147B, 0x3F66_6666]
        );
    }

    #[test]
    fn r631ke_4cafa0_colour_blend() {
        // 7/7 dumps have bypass=1, so the dumped call returns its eax unchanged.
        assert_eq!(obs("8287D0"), [1; 7]);
        assert_eq!(f32::from_bits(obs("7C85E8")[0]), 0.75);
        assert_eq!(f32::from_bits(obs("7C85E8")[5]), 0.0);
        assert_eq!(obs("7C85EC")[0], 0x0096_96C8);
        assert_eq!(obs("7C85EC")[5], 0);
        assert_eq!(
            obs("5995B3_HI")
                .iter()
                .map(|&x| u64::from(x) << 32 | 0u64)
                .collect::<Vec<_>>()[0],
            0x3FE0_0000_0000_0000
        );
        // bypass, everywhere present in the dumps
        for &x in &[0u32, 1, 0xFF00_0000, 0x1234_5678, 0xFFFF_FFFF] {
            assert_eq!(r631ke_4cafa0_colour(x, 1, 0x3F40_0000, 0x0096_96C8), x);
        }
        // w=0.75, base=FF9696C8
        assert_eq!(
            r631ke_4cafa0_colour(0xFF00_0000, 0, 0x3F40_0000, 0x0096_96C8),
            0xFF38_384B
        );
        assert_eq!(
            r631ke_4cafa0_colour(0xFFFF_FFFF, 0, 0x3F40_0000, 0x0096_96C8),
            0xFF58_586B
        );
        assert_eq!(
            r631ke_4cafa0_colour(0xFF00_00FF, 0, 0x3F40_0000, 0x0096_96C8),
            0xFF38_386B
        );
        // the dialog dump has w=0/base=0; the half scale rounds 127.5 to even 128.
        assert_eq!(r631ke_4cafa0_colour(0xFF00_00FF, 0, 0, 0), 0xFF00_0080);
        assert_eq!(r631ke_4cafa0_colour(0xFF01_0203, 0, 0, 0), 0xFF00_0102);
    }

    #[test]
    fn r631ke_55f630_cell_split() {
        for label in [
            "9EECB8", "9EECB0", "9EECBC", "9EECE0", "9EECDC", "9EECA4", "9EECC8",
        ] {
            assert_eq!(obs(label), [0; 7], "dump {}", label);
        }
        assert_eq!(R631KE_5C4758_HEAD, [1u8; 16]);
        let a = r631ke_55f630_model(4, 500_000, 1000, [10, 20, 30]);
        assert_eq!(a.shift, 4);
        assert_eq!((a.step, a.unit, a.pair, a.home), (16, 16, 256, 256));
        assert_eq!(a.fill_dwords, 4096);
        assert_eq!(a.c, [0, 1, 1]);
        assert_eq!(a.rem, [2, -4, 6]);
        assert_eq!(a.sq, 56);
        assert_eq!(a.grad, [192, 384, 64]);
        assert_eq!(a.target, 1272);
        assert_eq!(a.byte_offset, 501_088);

        let b = r631ke_55f630_model(0, 500_000, 1000, [255, 0, 255]);
        assert_eq!(
            (b.shift, b.step, b.unit, b.pair, b.home),
            (8, 256, 1, 65_536, 1)
        );
        assert_eq!(b.fill_dwords, 1);
        assert_eq!(b.c, [0, 0, 0]);
        assert_eq!(b.rem, [127, -128, 127]);
        assert_eq!(b.sq, 48_642);
        assert_eq!(b.grad, [512, 131_072, 512]);
        assert_eq!((b.target, b.byte_offset), (1000, 500_000));

        let c = r631ke_55f630_model(8, 100, 200, [10, 20, 30]);
        assert_eq!(
            (c.shift, c.step, c.unit, c.pair, c.home),
            (0, 1, 256, 1, 65_536)
        );
        assert_eq!(c.fill_dwords, 16_777_216);
        assert_eq!(c.c, [10, 20, 30]);
        assert_eq!(c.rem, [0, 0, 0]);
        assert_eq!(c.sq, 0);
        assert_eq!(c.grad, [2, 2, 2]);
        assert_eq!(c.target, 200 + 65_536 * 30 + 256 * 20 + 10);
        assert_eq!(c.byte_offset, 100 + 4 * (65_536 * 30 + 256 * 20 + 10));
    }

    #[test]
    fn r631ke_5129b0_mode_reset() {
        assert_eq!(obs("8290A0")[0], 0);
        assert_eq!(obs("829074"), [64, 56, 56, 80, 84, 0, 56]);
        assert_eq!(obs("82907C"), [24, 9, 10, 15, 17, 0, 11]);
        assert_eq!(obs("8294CC")[0], 1);
        assert_eq!(obs("829078"), [0; 7]);

        for mode in [0u32, 1] {
            let p = r631ke_5129b0_plan(mode, 0);
            assert_eq!(p.clear_bytes, 122_880);
            assert_eq!(p.clear_dwords, 16);
            assert_eq!(p.fill12_dwords, 16);
            assert_eq!(p.clear_tail_dwords, 9584);
            assert_eq!(p.d078, Some(0));
            assert_eq!(p.d074, Some(0));
            assert_eq!(p.d0c8, None);
            assert_eq!(
                (p.pair_blocks, p.pair_dc_ones, p.zero_07c, p.ret),
                (2, 64, 8, 7)
            );
        }
        let p2 = r631ke_5129b0_plan(2, 7);
        assert_eq!(p2.clear_bytes, 0);
        assert_eq!(
            (p2.d078, p2.d0ac, p2.d0b4, p2.d0bc),
            (Some(0), Some(0), Some(0), Some(0))
        );
        assert_eq!((p2.d0c8, p2.d0c0), (Some(2), Some(0)));
        assert_eq!((p2.d0b0, p2.d0c4, p2.d0b8), (Some(2), Some(0), Some(0)));
        let p3a = r631ke_5129b0_plan(3, 0);
        let p3b = r631ke_5129b0_plan(3, 1);
        assert_eq!(p3a.d0c0, Some(0));
        assert_eq!(p3b.d0c0, Some(1));
        assert_eq!(p3a.d0b0, None);
        assert_eq!(p3a.d0c8, Some(2));
        let p4 = r631ke_5129b0_plan(4, 0);
        assert_eq!(p4.clear_bytes, 0);
        assert_eq!(p4.d078, None);
        assert_eq!(p4.d0c8, None);
        assert_eq!(p4.ret, 7);
        // common tail is unconditional
        assert_eq!((p4.pair_blocks, p4.pair_dc_ones, p4.zero_07c), (2, 64, 8));
    }

    #[test]
    fn r631ke_40dd90_sector_wrap() {
        assert_eq!(obs("7C4CF0"), [0; 7]);
        assert_eq!(obs("65A9D0")[0], 1087);
        assert_eq!(obs("64F1A4")[0], 0x05C3_702C);
        let n = 1087;
        // 7C4CF0=0, bit2=0 -> parity 1 != glob -> +2; bit2=1 -> parity 0 == glob -> -2.
        assert_eq!(r631ke_40dd90_index(0, false, 0, n), 2);
        assert_eq!(r631ke_40dd90_index(0, true, 0, n), 1085);
        assert_eq!(r631ke_40dd90_index(1086, false, 0, n), 1);
        assert_eq!(r631ke_40dd90_index(1, true, 0, n), 1086);
        assert_eq!(r631ke_40dd90_index(500, false, 1, n), 498);
        assert_eq!(r631ke_40dd90_index(500, true, 1, n), 502);
        // index is a permutation on the ring
        let mut seen = vec![0u8; n as usize];
        for cur in 0..n {
            let a = r631ke_40dd90_index(cur, false, 0, n);
            let b = r631ke_40dd90_index(cur, true, 0, n);
            assert!((0..n).contains(&a) && (0..n).contains(&b));
            assert_eq!(a, (cur + 2) % n);
            assert_eq!(b, (cur + n - 2) % n);
            seen[a as usize] += 1;
        }
        assert!(seen.iter().all(|&x| x == 1));
        // table row 0 vector at +36..44
        let tab = [
            f32::from_bits(R631KE_64F1A4_ROW0[9]),
            f32::from_bits(R631KE_64F1A4_ROW0[10]),
            f32::from_bits(R631KE_64F1A4_ROW0[11]),
        ];
        assert_eq!(tab, [-0.6015625, 0.0, -0.78125]);
        assert_eq!(f32::from_bits(R631KE_64F1A4_ROW0[8]), -0.59375);
        close(
            r631ke_dot3(&tab, &tab),
            tab[0] * tab[0] + tab[1] * tab[1] + tab[2] * tab[2],
        );
        close(r631ke_dot3(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]), 32.0);
    }

    #[test]
    fn r631ke_4ecda0_axis_scale() {
        let ok = r631ke_4ecda0_targets(3, 8, 2, 1, [0x14, 0x34, 0x2C]).unwrap();
        assert_eq!(ok.count, 2);
        assert_eq!(ok.ret, 2);
        assert_eq!(
            ok.offsets,
            [0x2038 + 0x14 + 12, 0x2038 + 0x34 + 12, 0x2038 + 0x2C + 12]
        );
        assert_eq!(r631ke_4ecda0_targets(-1, 8, 2, 1, [0; 3]), None);
        assert_eq!(r631ke_4ecda0_targets(8, 8, 2, 1, [0; 3]), None);
        assert_eq!(r631ke_4ecda0_targets(7, 8, 0, 0, [0; 3]).unwrap().ret, 0);

        for k in 0..3 {
            let mut buf = vec![1.0f32, 2.0, 4.0, 8.0, 16.0, 32.0];
            r631ke_4ecda0_scale(&mut buf, 2, [2.0, 3.0, 4.0]);
            let want: Vec<f32> = if k == 0 {
                vec![2.0, 6.0, 16.0, 16.0, 48.0, 128.0]
            } else {
                buf.clone()
            };
            if k == 0 {
                assert_eq!(buf, want);
                assert_eq!(buf[0], 2.0);
                assert_eq!(buf[1], 6.0);
                assert_eq!(buf[2], 16.0);
                assert_eq!(buf[3], 16.0);
                assert_eq!(buf[4], 48.0);
                assert_eq!(buf[5], 128.0);
            }
        }
        let mut zero = vec![0.0f32; 6];
        r631ke_4ecda0_scale(&mut zero, 2, [0.0, 1.0, 2.0]);
        assert_eq!(zero, vec![0.0; 6]);
    }

    #[test]
    fn r631ke_51cce0_pause_gate() {
        // dumps: 7C4BEC=0 -> gate false -> return input for all 7.
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("7C4BE4")[0], 0);
        assert!(!r631ke_51cce0_gate(0, 0));
        assert!(!r631ke_51cce0_gate(1, 0));
        assert!(r631ke_51cce0_gate(2, 0));
        assert!(r631ke_51cce0_gate(9, 1));
        assert!(!r631ke_51cce0_gate(2, 2));
        assert_eq!(obs("82651C")[0], 0);
        assert_eq!(obs("855454")[0], 0);
        assert_eq!(obs("85545C")[0], 0);
        assert_eq!(obs("855460")[0], 32);
        assert_eq!(obs("82650C")[0], 1);
        assert_eq!(R631KE_51CCE0_PAUSE2, [1, 0, 1, 0, 0, 2, 1]);

        assert!(r631ke_51cce0_trigger(true, 0, 0, 32, 65));
        assert!(!r631ke_51cce0_trigger(true, 0, 0, 32, 64));
        assert!(!r631ke_51cce0_trigger(false, 0, 0, 32, 65));
        assert!(!r631ke_51cce0_trigger(true, 1, 0, 32, 65));
        assert!(!r631ke_51cce0_trigger(true, 0, 1, 32, 65));
        assert_eq!(r631ke_51cce0_finish(0, 5, 100), 0);
        assert_eq!(r631ke_51cce0_finish(1, 0, 100), 0);
        assert_eq!(r631ke_51cce0_finish(1, 101, 100), 0);
        assert_eq!(r631ke_51cce0_finish(1, 100, 100), 1);
        assert_eq!(r631ke_51cce0_finish(1, 5, 100), 1);
    }

    #[test]
    fn r631ke_5008c0_approach_update() {
        assert_eq!(f32::from_bits(obs("59BC9C")[0]), 0.25);
        assert_eq!(f32::from_bits(obs("59BCA0")[0]), 0.95);
        assert_eq!(f32::from_bits(obs("59BCA4")[0]), 0.5);
        assert_eq!(f32::from_bits(obs("59BCA8")[0]), 0.05);
        assert_eq!(f32::from_bits(0x3F33_3333), 0.7);
        assert_eq!(obs("7C4BEC")[0], 0);
        assert_eq!(obs("7C4BF4")[0], 0);
        let base = R631Ke5008c0Case {
            flag: true,
            prev510: 10.0,
            prev514: 99.0,
            ab: 3.0,
            d16: 3.0,
            d18: 4.0,
            limit: 20.0,
            speed: 0.2,
            table: 0.3,
            mode_gt1: false,
            mode_f4: 0,
            curve: 2.0,
            a0: 7.0,
            flag453: false,
        };
        let a = r631ke_5008c0_update(&base);
        assert_eq!(a.inc, 1);
        close(a.next510, 10.8);
        assert_eq!(a.next514, 99.0);
        close(a.out1c, 2.52);
        assert_eq!(a.out20, 0.0);
        close(a.out24, 2.94);

        let mut b = base;
        b.mode_gt1 = true;
        close(r631ke_5008c0_update(&b).next510, 12.0 * 0.7);
        let mut c = base;
        c.mode_f4 = 1;
        close(r631ke_5008c0_update(&c).next510, 12.0 * 0.7);
        let mut d = base;
        d.mode_f4 = 2;
        close(r631ke_5008c0_update(&d).next510, 12.0 * 0.7);
        let mut e = base;
        e.mode_f4 = 3;
        close(r631ke_5008c0_update(&e).next510, 10.8);
        let mut f = base;
        f.speed = 4.0; // 0.95-1.0 = -0.05 -> clamped to 0.5
        close(r631ke_5008c0_update(&f).next510, 12.0 * 0.5);
        let mut g = base;
        g.limit = 5.0;
        close(r631ke_5008c0_update(&g).next510, 5.0);
        let mut h = base;
        h.flag = false;
        h.limit = 200.0;
        let hh = r631ke_5008c0_update(&h);
        assert_eq!(hh.inc, 2);
        close(hh.next514, (99.0 + 2.0) * 0.9);
        assert_eq!(hh.next510, 10.0);
        let mut i = base;
        i.flag453 = true;
        let ii = r631ke_5008c0_update(&i);
        close(ii.out1c, 2.52 * 0.05);
        close(ii.out24, 2.94 * 0.05);
        let mut j = base;
        j.d16 = 0.0;
        j.d18 = 0.0;
        let jj = r631ke_5008c0_update(&j);
        close(jj.next510, 0.0);
        close(jj.out24, 5.25);
        close(jj.out1c, 0.0);
        let mut k = base;
        k.ab = 0.0;
        let kk = r631ke_5008c0_update(&k);
        close(kk.out1c, 0.0);
        close(kk.out24, 0.0);
        close(kk.next510, 13.5);
        let mut l = base;
        l.d16 = 3.0;
        l.d18 = 4.0;
        l.ab = 5.0; // D==C -> the jbe fallback zeroes acc
        let ll = r631ke_5008c0_update(&l);
        close(ll.next510, 0.0);
        close(ll.out24, 7.0 * 0.7);
    }

    #[test]
    fn r631ke_4f4f90_transform_filter() {
        assert_eq!(R631KE_5BFC80.map(f32::from_bits), [1.0, 0.98, 0.93, 0.9]);
        let m = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let t = [10.0, 20.0, 30.0];
        assert_eq!(
            r631ke_4f4f90_transform(&m, &t, &[1.0, 0.0, 0.0]),
            [11.0, 22.0, 33.0]
        );
        assert_eq!(
            r631ke_4f4f90_transform(&m, &t, &[0.0, 1.0, 0.0]),
            [14.0, 25.0, 36.0]
        );
        assert_eq!(
            r631ke_4f4f90_transform(&m, &t, &[0.0, 0.0, 1.0]),
            [17.0, 28.0, 39.0]
        );
        let ident = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            r631ke_4f4f90_transform(&ident, &[0.5, -1.5, 2.0], &[3.0, 4.0, 5.0]),
            [3.5, 2.5, 7.0]
        );

        assert!(!r631ke_4f4f90_gate(false, 1, 0));
        assert!(!r631ke_4f4f90_gate(true, 1, 1));
        assert!(!r631ke_4f4f90_gate(true, 0, 0));
        assert!(!r631ke_4f4f90_gate(true, 0xE, 0));
        assert!(!r631ke_4f4f90_gate(true, 0x20, 0));
        assert!(r631ke_4f4f90_gate(true, 1, 0));
        assert!(r631ke_4f4f90_gate(true, 0x15, 0));
        assert!(!r631ke_4f4f90_hit(-1.0, true, 1, 0, false));
        assert!(r631ke_4f4f90_hit(-1.0, true, 1, 0, true));
        assert!(!r631ke_4f4f90_hit(0.0, true, 1, 0, true));
        assert!(!r631ke_4f4f90_hit(-1.0, true, 0, 0, true));
    }

    #[test]
    fn r631ke_401dc0_heading_sign() {
        // identity table and the dumped row-0 vector fields
        assert_eq!(obs("64F1A4")[0], 0x05C3_702C);
        let v0 = [-0.6015625f32, 0.0, -0.78125];
        let v1 = [0.7890625f32, 0.0, -0.59375];
        let d1 = r631ke_dot3(&v0, &v0);
        let d2 = r631ke_dot3(&v1, &v0);
        assert_eq!(
            r631ke_401dc0_sign(d1, d2),
            u32::from(d1 > 0.0) ^ u32::from(d2 < 0.0)
        );
        assert_eq!(r631ke_401dc0_sign(-0.0, 1.0), 0);
        assert_eq!(r631ke_401dc0_sign(0.0, -1.0), 1);
        assert_eq!(r631ke_401dc0_sign(1.0, 0.0), 1);
        assert_eq!(r631ke_401dc0_sign(1.0, -1.0), 0);
        assert_eq!(r631ke_401dc0_sign(-1.0, -1.0), 1);

        assert_eq!(r631ke_401dc0_class(false, 0), 1);
        assert_eq!(r631ke_401dc0_class(true, 0xE5), 0x05);
        assert!(r631ke_401dc0_gate(1, 1, 5));
        assert!(r631ke_401dc0_gate(0, 0, 1));
        assert!(r631ke_401dc0_gate(1, 0, 0));
        assert!(r631ke_401dc0_gate(1, 0, 0xE));
        assert!(!r631ke_401dc0_gate(1, 0, 1));
        assert!(!r631ke_401dc0_gate(1, 0, 0x15));
    }

    #[test]
    fn r631ke_54fc20_display_modes() {
        assert_eq!(obs("9ED650_0"), [0; 7]); // default object has a null device
        assert_eq!(obs("9EDB11").map(|x| x & 0xFF), [15; 7]); // byte 0x461 !=0
        assert_eq!(obs("5C4378"), [1; 7]);
        assert_eq!(obs("5C3998")[0], 0);
        assert_eq!(obs("5C5A24"), [0; 7]);
        let o = r631ke_54fc20_run(R631Ke54fc20Fail::NoDevice, true, true, false, 0, false);
        assert_eq!((o.ret, o.err, o.coop), (0, 0x005A_A118, 0));
        let o = r631ke_54fc20_run(R631Ke54fc20Fail::NoMode, true, true, false, 0, false);
        assert_eq!((o.ret, o.err), (0, 0x005A_A118));
        let o = r631ke_54fc20_run(R631Ke54fc20Fail::SetCoop, true, true, false, 0, false);
        assert_eq!((o.ret, o.err, o.coop), (0, 0x005A_A118, 0x51));
        let o = r631ke_54fc20_run(R631Ke54fc20Fail::Enum, true, false, false, 0, false);
        assert_eq!((o.ret, o.err, o.coop), (0, 0x005A_A118, 0x11));
        let o = r631ke_54fc20_run(R631Ke54fc20Fail::Alloc, false, false, false, 100, false);
        assert_eq!((o.ret, o.err, o.coop), (0, 0x005A_A118, 8));
        assert_eq!((o.cap, o.alloc_bytes, o.enum_calls), (100, 2000, 1));

        let o = r631ke_54fc20_run(R631Ke54fc20Fail::None, false, false, false, 3, false);
        assert_eq!((o.ret, o.err, o.coop), (1, 0, 8));
        assert_eq!((o.cap, o.alloc_bytes, o.enum_calls), (16, 320, 2));
        assert_eq!((o.width, o.height), (0x300, 0x100));
        assert!(o.query_iface);
        let o = r631ke_54fc20_run(R631Ke54fc20Fail::None, true, true, false, 5, true);
        assert_eq!((o.ret, o.err, o.coop), (1, 0, 0x51));
        assert!(!o.query_iface);
        assert!(o.freed_modebuf);
        assert_eq!((o.cap, o.alloc_bytes), (16, 320));
        let o = r631ke_54fc20_run(R631Ke54fc20Fail::None, false, false, true, 64, false);
        assert_eq!((o.cap, o.alloc_bytes, o.query_iface), (64, 1280, false));
        let o = r631ke_54fc20_run(R631Ke54fc20Fail::None, true, false, false, 0, false);
        assert_eq!((o.ret, o.coop, o.query_iface), (1, 0x11, false));
    }

    #[test]
    fn r631ke_4f1a30_session_open() {
        assert_eq!(obs("5BD05D"), [0; 7]);
        assert_eq!(obs("826518"), [0; 7]);
        assert_eq!(obs("8244D8"), [0; 7]);
        assert_eq!(obs("826544"), [0; 7]);
        assert_eq!(obs("826566"), [0x0001_0000; 7]); // HIGHWORD(dword_826566)=1
        assert_eq!(obs("82656A"), [0; 7]);
        assert_eq!(obs("823D44"), [0; 7]);
        assert_eq!(obs("823E00"), [0; 7]);
        assert_eq!(obs("823E1C"), [0; 7]);
        assert_eq!(obs("8244D4"), [0; 7]);
        assert_eq!(obs("5C3998")[0], 0);
        assert_eq!(r631ke_4f1a30_d44(0), 2);
        assert_eq!(r631ke_4f1a30_d44(1), 8);
        assert_eq!(r631ke_4f1a30_callback(0), (0x004F_2B90, 1030));
        assert_eq!(r631ke_4f1a30_callback(1), (0, 0));
        assert_eq!(r631ke_4f1a30_word(0), 0);
        assert_eq!(r631ke_4f1a30_word(1), 0xFFFF);
        assert_eq!(r631ke_4f1a30_word(7), 0xFFFF);
        assert_eq!(r631ke_4f1a30_word(8), 0);
        let a = r631ke_4f1a30_finish(false, false, false, 64, 0x1234);
        assert_eq!((a.ret, a.d8244d4, a.c3998, a.d823e00), (0, 0, 64, 0));
        let b = r631ke_4f1a30_finish(true, true, false, 64, 0x1234);
        assert_eq!((b.ret, b.d8244d4, b.c3998, b.d823e00), (0, 0, 0, 0x1234));
        let c = r631ke_4f1a30_finish(true, true, true, 64, 0x1234);
        assert_eq!((c.ret, c.d8244d4, c.c3998, c.d823e00), (1, 1, 64, 0x1234));
        let d = r631ke_4f1a30_finish(false, true, false, 64, 0x55);
        assert_eq!((d.ret, d.d8244d4, d.c3998, d.d823e00), (1, 1, 64, 0x55));
    }

    #[test]
    fn r631ke_565ec4_slot_alloc() {
        assert_eq!(obs("9EF370")[0], 0x0020_7F01);
        assert_eq!(obs("9EF370")[6], 0x0020_0001);
        assert_eq!(obs("9F033C")[0], 64);
        assert_eq!(obs("9EF3B8")[0], 0x4A0);
        assert_eq!(obs("A11230")[0], 0x0536_EB20);
        assert_eq!(r631ke_565ec4_ret(false, -1, -5, 0), -10);
        assert_eq!(r631ke_565ec4_ret(true, -1, -5, 0), -9);
        assert_eq!(r631ke_565ec4_ret(true, 5, -77, 0), -77);
        assert_eq!(r631ke_565ec4_ret(true, 5, 0, 0x1234_5678), 0x1234_5678);

        let mut rec = [0xA5u8; 0x40];
        let mut ent = [0xA5u8; 0x68];
        let a3: Vec<u8> = (0u8..20).collect();
        let mut a4: Vec<u8> = vec![0u8; 16];
        a4[3] = 0x80;
        a4[4] = 0x34;
        a4[5] = 0x12;
        a4[7] = 0x21;
        a4[8] = 0x22;
        a4[9] = 0x23;
        a4[10] = 0x84; // -124 as i8
        r631ke_565ec4_write(&mut rec, &mut ent, 0xDEAD_BEEF, 0xCAFE_0001, &a3, &a4);
        assert_eq!(&rec[0..4], &0xDEAD_BEEFu32.to_le_bytes());
        assert_eq!(&rec[4..8], &[0, 0, 0, 0]);
        assert_eq!(&rec[0x0A..0x0C], &[0, 0]);
        assert_eq!(&rec[0x0C..0x0E], &0xFFFFu16.to_le_bytes());
        assert_eq!(&rec[0x0E..0x10], &[0, 0]);
        assert_eq!(&rec[0x10..0x18], &[0; 8]);
        assert_eq!(&rec[0x24..0x28], &0xCAFE_0001u32.to_le_bytes());

        assert_eq!(ent[0x0A], 0xFF);
        assert_eq!(ent[0x0F], a3[7]);
        assert_eq!(&ent[0x5C..0x5E], &0x1234u16.to_le_bytes());
        assert_eq!(&ent[0x60..0x62], &0x0D0Cu16.to_le_bytes()); // a3[12]=12,a3[13]=13
        assert_eq!(&ent[0x14..0x18], &[0; 4]);
        assert_eq!(&ent[0x20..0x24], &[0; 4]);
        assert_eq!(&ent[0x28..0x2C], &0x7FFF_FFFFu32.to_le_bytes());
        assert_eq!(&ent[0x24..0x28], &0x007F_0000u32.to_le_bytes());
        assert_eq!(&ent[0x1C..0x20], &0x0008_0000u32.to_le_bytes()); // (i8)a3[8]=8
        assert_eq!(ent[0x2C], 0x21);
        assert_eq!(ent[0x2E], 0x22);
        assert_eq!(ent[0x2F], a3[9]);
        assert_eq!(&ent[0x30..0x34], &[1, 0, 0, 1]);
        assert_eq!(ent[0x34], 0x23);
        assert_eq!(ent[0x35], a3[10]);
        assert_eq!(&ent[0x5A..0x5C], &((-12400i16) as u16).to_le_bytes());
        assert_eq!(ent[0x36], 0);
        assert_eq!(ent[0x37], 0);
        assert_eq!(&ent[0x40..0x58], &[0; 24]);
        assert_eq!(ent[0x3D], a3[7]);
        assert_eq!(&ent[0x5E..0x60], &[0, 0]);
        // untouched bytes stay as initialised
        assert_eq!(ent[0x00], 0xA5);
        assert_eq!(ent[0x64], 0xA5);
    }
}
