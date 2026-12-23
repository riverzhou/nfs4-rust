//! Round 628 Batch JI -- dump-numeric alignment of 12 functions (297..301 B, callers=2).
//!
//! Evidence is limited to the decompiled bodies, the capstone disassembly of the exact
//! pinned ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`, never raw
//! VA indexing).  Eleven of the twelve code ranges are byte-identical in 7/7 dumps
//! (total 3596 bytes); `sub_51C0E0` is identical in 6/7 and the `pause` dump carries a
//! 5-byte `E9` hook at its entry (see the constants below), so its semantics are pinned
//! from the six clean copies plus the decompiled body.
//!
//! The models below are driven by the dumped globals and immediates in the const tables;
//! external callees are represented by booleans/closures and each small pure state
//! machine is executable so branch order and the dumped numeric values can be checked
//! against one another without the retail binary.

#![allow(dead_code)]

pub const R628JI_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R628JiFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R628JI_FUNCS: [R628JiFn; 12] = [
    R628JiFn {
        name: "sub_4B4D00",
        ea: 0x004B_4D00,
        size: 297,
        sha256: "07828408c2feb6196dcf818080aede2fc36c05e8c395a99d6dc8f99117c8dcf1",
        fnv64: 0xA02C_24A8_2C1C_D6D7,
        semantic: "timer224=min? if timer224+4 <= 9E6D54: snap to it, word204!=0 gates; mode!=13 || byte260!=0 -> clear flags8 bit0x20 + active208=0; else a2&&!active -> set bit, u16 timer210=821B30, active=1, f192=0; active: dt=821B30-u16(timer210), v6=dt*(1/640), f180-=v6, f192=-(v6*128)*0.25, timer210=now",
        test: "r628ji_4b4d00_timer_animation",
    },
    R628JiFn {
        name: "sub_530CB0",
        ea: 0x0053_0CB0,
        size: 297,
        sha256: "1be9417cef0199ae2689e1136fada25542536ffaef48ec5c4154cb5328e563d5",
        fnv64: 0x68F5_F1F1_030C_ABEA,
        semantic: "row_bytes=ceil(cols/2); *a7=1; for row<rows, col<cols: nibble=(col even? src>>4 : src&15); out word = nibble!=0 ? (nibble<<12)|0xFFF : 0; returns a5 (a6 ignored)",
        test: "r628ji_530cb0_nibble_expand",
    },
    R628JiFn {
        name: "sub_424620",
        ea: 0x0042_4620,
        size: 298,
        sha256: "ae73ecc2e576d3c7e8bc34c0d57467a586513981362cc49ed5280f2a083098b5",
        fnv64: 0x4A7C_59AA_CDDE_C8ED,
        semantic: "v2=7C4BEC; if v2==1 v12=1, v11=a2?0xC000:0x3FFF else v12=0; if id248 in {166,167} && dword472==10 && word320!=0: 42E1F0(a1=5CF0BC,a2=3,a3=0x7F,a4=64,ebx=v12?v11:0); if 500<id248<700: rand%5000>4980 -> a3=rand%37+90, v9=v12?v11:rand%65535, r=rand, 42E1F0(a1=5CF0BC,a2=(r&1)+10,a3,64)",
        test: "r628ji_424620_rng_branch",
    },
    R628JiFn {
        name: "sub_506890",
        ea: 0x0050_6890,
        size: 299,
        sha256: "a52613d21280f7b3a1dc7e077d5da30139fc0ca4faf6546e14588844192245b0",
        fnv64: 0xAD51_AEA1_BB90_B7C9,
        semantic: "treat a1,a2 as 4 x i16: r=(sum_i (a1_i-a2_i)^2)>>14; if r > (sum_i (a1_i+a2_i)^2)>>14 negate all four i16 of a2 and return a2 else return r",
        test: "r628ji_506890_nearest_of_pm",
    },
    R628JiFn {
        name: "sub_51C0E0",
        ea: 0x0051_C0E0,
        size: 300,
        sha256: "d81a177bc996e3426f95e02a1e4237fece326d00ad7c0519eb0259abf04fa453",
        fnv64: 0x6157_3535_C849_14E1,
        semantic: "46D730(&853B8C,&853B84,0,&853B88); if 853B84!=853B0C || 853B10!=853B88 sync 0B0C=84, 821B38=0, 0B10=88; if 7C4BEC==1: (v2,v1)=(853AE4<=853B88 ? 1 : 0, same) else (0,7C4D24); if 7C4D28[v2]!=v1 && (821B39&2) && (roblox504&1==0 || r684!=3) && (...!=4): 821B38=0, 7C4D28[v2]=v1, 43A990(v2,v1)",
        test: "r628ji_51c0e0_mode_dispatch",
    },
    R628JiFn {
        name: "sub_568580",
        ea: 0x0056_8580,
        size: 300,
        sha256: "9df8cd53a4ae14b307369e66536d64407cfa69e67d8f5422775d21c73b59fee7",
        fnv64: 0x0073_AB56_F86B_80A4,
        semantic: "if 9EF370==0 return -10; lock 54B904; v5=564F18(); if v5<0 unlock return -8; entry=e[25*v5]; if byte55!=0 scan all 32 entries (byte55 match, byte12==1, id>=0) writing byte[entry+53+a1]=a2; else write selected entry; each write scales signed byte+52/+84 * a1*16 * dword[9F033C+a1*16] / 0x3F01 and calls 57CB00 (returns its 0); unlock",
        test: "r628ji_568580_entry_update",
    },
    R628JiFn {
        name: "sub_5707C0",
        ea: 0x0057_07C0,
        size: 300,
        sha256: "bee38e7700abacfe364da4697a3351c6eae98483ed4acfd5fe6b77c78b049390",
        fnv64: 0x44C3_9F94_8FB3_A3B1,
        semantic: "if a3==0 && dword[a1+8]!=0 return a3; build 172-byte packet: be32(a3), v5[36..56], be32(v5+148), be16(v5+152), be16(v5+154), v5[156..164], strncpy32(a1+84), a1[116..120], be16(a1+120), be16(a1+122), be32(a1+124/128/132), be32(a1+80) at 108; call (*(v5+12))->fn80(ecx=buf, edx=a2, eax=*(v5+16), bl=100, stack=172)",
        test: "r628ji_5707c0_packet_layout",
    },
    R628JiFn {
        name: "sub_4B1850",
        ea: 0x004B_1850,
        size: 301,
        sha256: "a6d849be35e0701bdcb5f073345bcdd167fa8d9516cc729ba32ae0fef3eff02e",
        fnv64: 0xCB5D_56C4_05F5_3CF8,
        semantic: "if word96!=0: w40=w12+6, w42=(flags11&0x10)?135:219, w44=16*w122+5, w38=(flags11&0x20)? w14-5-16*w122 : w14+16; else: w40=(flags11&0x10)?w12+6:w12, w42=(flags11&0x10)?151:244, w38=w14, w44=16; always returns 0",
        test: "r628ji_4b1850_layout",
    },
    R628JiFn {
        name: "sub_4E7FA0",
        ea: 0x004E_7FA0,
        size: 301,
        sha256: "f424a5370917e37f63ac0ee89788337317389906e6507cf6e3d18851a6579bef",
        fnv64: 0x2135_44B3_01E2_40C0,
        semantic: "finit/fldcw 0x037F; 5388D0; path=4FC9D0(eax=0xB)+'Slides\\'+sprintf('%s.qfs',4C7060()); h=54C4A0(eax=path,edx=16); if 0 return 0; 54CF60(eax=h,edx='back'); n=(i16)535060(eax=h,edx=0); 3x[538150,536A10(eax=n,edx=0,ebx=0),538170]; 545B30(eax=h); 5388D0",
        test: "r628ji_4e7fa0_path_and_trace",
    },
    R628JiFn {
        name: "sub_4FDAC0",
        ea: 0x004F_DAC0,
        size: 301,
        sha256: "38f97876b8702a1b7ae902ab333765ff9d21d25642ac85ba16a7a605c25c9cca",
        fnv64: 0xB2A3_066B_846B_503B,
        semantic: "v=clamp(a2*flt_59BBC4, 0, 20) using bits<=0x41A00000; fl=floor(v), frac=abs(v-fl); if frac!=0 lerp table[*(a1+1140)+280+4*i] to [i+1]; else table[i]; if 7C4CD4==0||2 result=(1-f32[a1+1404]*flt_59BBC8)*result; returns as double",
        test: "r628ji_4fdac0_clamped_lerp",
    },
    R628JiFn {
        name: "sub_522DC0",
        ea: 0x0052_2DC0,
        size: 301,
        sha256: "605e1efee2ea0e8c903392e6a73e598a2da6925a21580bfbe89d2cd7c26c8d99",
        fnv64: 0x62C8_E55E_9F87_2574,
        semantic: "while node!=0: next=*node; if u16[node+4] <= 3: v5=(int)((float[node+28]-a2)*a3), bucket pair at 87B1B4+8*v5 (head) / 87B1B8+8*v5 (tail); walk while cur && weight>=cur.weight; insert before first heavier / append at tail, preserving ascending weight order; update head/tail; node=next; returns 0",
        test: "r628ji_522dc0_weight_chain",
    },
    R628JiFn {
        name: "sub_558680",
        ea: 0x0055_8680,
        size: 301,
        sha256: "918c8992262bf65fae49f4eb654f1a226231d174231811b1028ec1d4f28d7970",
        fnv64: 0x4F18_FE81_09B0_B282,
        semantic: "EnterCS(5C3A24); recv(fd=a2+0x4C,2,MSG_PEEK=2); n==0 or (n==-1 && WSA!=10035) fail; n>=2: len=ntohs(hdr), limit=u16[*(a2+0x14)+4]; len<=limit: recv(...,len+2,2) must equal len+2; callback [a1+0x40](eax=*(a2+0x50),edx=a2+0x38); 56F930(eax=a2,edx=buf+2,ebx=len)!=0 -> recv(fd,buf,len+2,0) consume; result 0 or -1 non-10035 -> fail(1); LeaveCS; return fail",
        test: "r628ji_558680_recv_window",
    },
];

pub const R628JI_TOTAL_BYTES: u32 = 3596;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R628JI_DUMPS)
// ---------------------------------------------------------------------------

pub struct R628JiU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R628JI_U32_OBS: &[R628JiU32Obs] = &[
    // sub_4B4D00
    R628JiU32Obs {
        label: "4B4D00.9E6D54",
        ea: 0x009E_6D54,
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R628JiU32Obs {
        label: "4B4D00.821B30",
        ea: 0x0082_1B30,
        vals: [365, 365, 365, 365, 365, 359, 56],
    },
    // sub_424620 (and shared)
    R628JiU32Obs {
        label: "7C4BEC",
        ea: 0x007C_4BEC,
        vals: [0; 7],
    },
    R628JiU32Obs {
        label: "424620.5CF0BC",
        ea: 0x005C_F0BC,
        vals: [5, 5, 5, 5, 5, 0xFFFF_FFFF, 5],
    },
    R628JiU32Obs {
        label: "424620.5AEBF4",
        ea: 0x005A_EBF4,
        vals: [1; 7],
    },
    // sub_51C0E0
    R628JiU32Obs {
        label: "51C0E0.853B8C",
        ea: 0x0085_3B8C,
        vals: [0; 7],
    },
    R628JiU32Obs {
        label: "51C0E0.853B84",
        ea: 0x0085_3B84,
        vals: [365, 365, 365, 365, 365, 0, 339],
    },
    R628JiU32Obs {
        label: "51C0E0.853B88",
        ea: 0x0085_3B88,
        vals: [460, 460, 460, 460, 460, 0, 464],
    },
    R628JiU32Obs {
        label: "51C0E0.853B0C",
        ea: 0x0085_3B0C,
        vals: [365, 365, 365, 365, 365, 0, 339],
    },
    R628JiU32Obs {
        label: "51C0E0.853B10",
        ea: 0x0085_3B10,
        vals: [460, 460, 460, 460, 460, 0, 464],
    },
    R628JiU32Obs {
        label: "51C0E0.853AE4",
        ea: 0x0085_3AE4,
        vals: [1080, 1080, 1080, 1080, 1080, 240, 1080],
    },
    R628JiU32Obs {
        label: "51C0E0.7C4D24",
        ea: 0x007C_4D24,
        vals: [0; 7],
    },
    R628JiU32Obs {
        label: "51C0E0.7C4D28",
        ea: 0x007C_4D28,
        vals: [0; 7],
    },
    R628JiU32Obs {
        label: "51C0E0.661A88",
        ea: 0x0066_1A88,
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
    R628JiU32Obs {
        label: "51C0E0.661A8C",
        ea: 0x0066_1A8C,
        vals: [
            0x0066_286C,
            0x0066_286C,
            0x0066_286C,
            0x0066_286C,
            0x0066_286C,
            0,
            0x0066_286C,
        ],
    },
    // sub_568580
    R628JiU32Obs {
        label: "568580.9EF370",
        ea: 0x009E_F370,
        vals: [1; 7],
    },
    R628JiU32Obs {
        label: "568580.9F033C",
        ea: 0x009F_033C,
        vals: [64, 64, 64, 64, 64, 0, 64],
    },
    R628JiU32Obs {
        label: "568580.9F034C",
        ea: 0x009F_034C,
        vals: [17, 14, 14, 17, 16, 16, 17],
    },
    // sub_4FDAC0
    R628JiU32Obs {
        label: "4FDAC0.7C4CD4",
        ea: 0x007C_4CD4,
        vals: [0; 7],
    },
    // sub_522DC0
    R628JiU32Obs {
        label: "522DC0.87B1B4",
        ea: 0x0087_B1B4,
        vals: [0; 7],
    },
    R628JiU32Obs {
        label: "522DC0.87B1B8",
        ea: 0x0087_B1B8,
        vals: [0; 7],
    },
    // sub_558680 (Win32 CRITICAL_SECTION pointer; rebased per process)
    R628JiU32Obs {
        label: "558680.5C3A24",
        ea: 0x005C_3A24,
        vals: [
            0x00B4_0FE0,
            0x001F_0FE0,
            0x001F_0FE0,
            0x028F_0FE0,
            0x001F_0FE0,
            0x00A8_0FE0,
            0x001F_0FE0,
        ],
    },
];

// 51C0E0: byte globals and guarded-object fields (object 0 = 0x661D98, 1 = 0x66286C;
// dialog has 661A88 == 0 so both object reads are N/A and recorded as 0).
pub const R628JI_51C0E0_821B39: [u8; 7] = [0; 7];
pub const R628JI_51C0E0_OBJ0_504: [u32; 7] = [5, 5, 5, 5, 5, 0, 5];
pub const R628JI_51C0E0_OBJ0_684: [u32; 7] = [0; 7];
pub const R628JI_51C0E0_OBJ1_504: [u32; 7] = [11, 11, 11, 11, 11, 0, 11];
pub const R628JI_51C0E0_OBJ1_684: [u32; 7] = [0; 7];
pub const R628JI_51C0E0_PIN_DUMPS_AGREE: u32 = 6;
pub const R628JI_51C0E0_PAUSE_SHA256: &str =
    "0580a710f823cd294d787976cf463723e21516175b7e8386783b9f0a98503bf1";
pub const R628JI_51C0E0_PAUSE_FNV64: u64 = 0x4133_BB57_E7CE_3797;
pub const R628JI_51C0E0_PAUSE_HOOK_BYTES: [u8; 5] = [0xE9, 0x1F, 0x75, 0xD1, 0x0B];
pub const R628JI_51C0E0_PAUSE_HOOK_TARGET: u32 = 0x0C23_3604;

// sub_568580: entry[0] of the 32 x 100-byte table at 0x9EF3B8.
pub const R628JI_568580_ENTRY0_ID: [i32; 7] = [1184, 1184, 1184, 1184, 1184, 32, 1184];
pub const R628JI_568580_ENTRY0_12: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R628JI_568580_ENTRY0_52: [u8; 7] = [100, 100, 100, 100, 100, 0, 127];
pub const R628JI_568580_ENTRY0_55: [u8; 7] = [0; 7];
pub const R628JI_568580_ENTRY0_84: [u8; 7] = [0; 7];
/// Number of the 32 entries whose byte +55 is non-zero, per dump.
pub const R628JI_568580_NONZERO_55_COUNT: [u8; 7] = [0; 7];

// sub_4E7FA0 strings / x87 control word read from the pairfinal dump.
pub const R628JI_4E7FA0_SLIDES: &[u8] = b"Slides\\\0"; // 0x59A0EE
pub const R628JI_4E7FA0_FMT: &[u8] = b"%s.qfs\0"; // 0x59A0F6
pub const R628JI_4E7FA0_BACK: &[u8] = b"back\0"; // 0x59A0FD
pub const R628JI_4E7FA0_FLDCW: u16 = 0x037F; // word at 0x821564
pub const R628JI_4E7FA0_STRING_ID: u32 = 0x0B; // eax before 4FC9D0
pub const R628JI_4E7FA0_OPEN_MODE: u32 = 16; // edx before 54C4A0

// ---------------------------------------------------------------------------
// Const tables per target
// ---------------------------------------------------------------------------

// sub_4B4D00
pub const R628JI_4B4D00_STEP: u32 = 4;
pub const R628JI_4B4D00_MODE: i32 = 13;
pub const R628JI_4B4D00_FLAG20: u8 = 0x20;
pub const R628JI_4B4D00_FLT_5988A2_BITS: u32 = 0x3ACC_CCCD; // 0.0015625 = 1/640
pub const R628JI_4B4D00_FLT_5988A6_BITS: u32 = 0x4300_0000; // 128.0
pub const R628JI_4B4D00_DBL_5988AA_BITS: u64 = 0x3FD0_0000_0000_0000; // 0.25

// sub_530CB0
pub const R628JI_530CB0_TAG: u16 = 0x0FFF;
pub const R628JI_530CB0_OUT_FLAG: u32 = 1;

// sub_424620
pub const R628JI_424620_ID_166: i32 = 166;
pub const R628JI_424620_ID_167: i32 = 167;
pub const R628JI_424620_F472: u32 = 10;
pub const R628JI_424620_LO: i32 = 500;
pub const R628JI_424620_HI: i32 = 700;
pub const R628JI_424620_MOD_5000: u32 = 0x1388;
pub const R628JI_424620_CUT_4980: u32 = 0x1374;
pub const R628JI_424620_MOD_37: u32 = 0x25;
pub const R628JI_424620_BASE_90: u32 = 0x5A;
pub const R628JI_424620_MOD_FFFF: u32 = 0xFFFF;
pub const R628JI_424620_V11_C000: u32 = 0xC000;
pub const R628JI_424620_V11_3FFF: u32 = 0x3FFF;
pub const R628JI_424620_ARG64: u32 = 0x40;
pub const R628JI_424620_ARG3: u32 = 3;
pub const R628JI_424620_ARG127: u32 = 0x7F;

// sub_506890
pub const R628JI_506890_SHIFT: u32 = 14;

// sub_51C0E0
pub const R628JI_51C0E0_IDX_7C4D28: u32 = 0x007C_4D28;
pub const R628JI_51C0E0_OBJS: u32 = 0x0066_1A88;
pub const R628JI_51C0E0_OBJ_504: u32 = 0x1F8;
pub const R628JI_51C0E0_OBJ_684: u32 = 0x2AC;
pub const R628JI_51C0E0_FLAG2: u8 = 2;

// sub_568580
pub const R628JI_568580_ENTRY_BYTES: u32 = 100;
pub const R628JI_568580_ENTRIES: u32 = 32;
pub const R628JI_568580_DIV: i64 = 0x3F01; // 16129
pub const R628JI_568580_STRIDE: u32 = 16; // a1 * 16 index for the 9F033C table
pub const R628JI_568580_ERR_DISABLED: i32 = -10;
pub const R628JI_568580_ERR_LOOKUP: i32 = -8;

// sub_5707C0
pub const R628JI_5707C0_PACKET_LEN: u32 = 172; // 0xAC
pub const R628JI_5707C0_VTABLE_FN: u32 = 0x50; // [v5+0x0C] vtable + 80
pub const R628JI_5707C0_BYTE100: u8 = 100;

// sub_4B1850
pub const R628JI_4B1850_6: u16 = 6;
pub const R628JI_4B1850_135: u16 = 135;
pub const R628JI_4B1850_219: u16 = 219;
pub const R628JI_4B1850_151: u16 = 151;
pub const R628JI_4B1850_244: u16 = 244;
pub const R628JI_4B1850_16: u16 = 16;
pub const R628JI_4B1850_5: u16 = 5;

// sub_4FDAC0
pub const R628JI_4FDAC0_FLT_59BBC4_BITS: u32 = 0x3B03_126F; // 0.002
pub const R628JI_4FDAC0_FLT_59BBC8_BITS: u32 = 0x3E80_0000; // 0.25
pub const R628JI_4FDAC0_MAX20_BITS: u32 = 0x41A0_0000; // 20.0
pub const R628JI_4FDAC0_FIELD_1404: u32 = 0x57C; // 1404
pub const R628JI_4FDAC0_TABLE_PTR: u32 = 0x474; // a1+1140
pub const R628JI_4FDAC0_TABLE_OFF: u32 = 0x118; // +280

// sub_522DC0
pub const R628JI_522DC0_KIND_MAX: u16 = 3; // accepted when u16 <= 3
pub const R628JI_522DC0_BUCKET_STRIDE: u32 = 8; // pair of dwords per bucket
pub const R628JI_522DC0_NODE_NEXT: u32 = 0;
pub const R628JI_522DC0_NODE_KIND: u32 = 4;
pub const R628JI_522DC0_NODE_WEIGHT: u32 = 28;

// sub_558680
pub const R628JI_558680_WSAEWOULDBLOCK: i32 = 10035; // 0x2733
pub const R628JI_558680_PEEK: i32 = 2; // MSG_PEEK
pub const R628JI_558680_HDR2: i32 = 2;
pub const R628JI_558680_BUF_BYTES: u32 = 1028; // 0x404 char buffer plus locals

// ---------------------------------------------------------------------------
// Minimal executable models
// ---------------------------------------------------------------------------

fn r628ji_le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn r628ji_le_i32(b: &[u8]) -> i32 {
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn r628ji_le_u16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

// --- sub_4B4D00 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct R628Ji4b4d00 {
    timer224: u32,
    flag204: u16,
    flag260: u8,
    flags8: u8,
    active: u8,
    last: u16,
    f180: f32,
    f192: f32,
}

/// `true` means the function returns its a1 argument; `false` means it returns the
/// early numeric `timer224 + 4` (i.e. the time gate did not pass).
fn r628ji_4b4d00_model(s: &mut R628Ji4b4d00, a2: bool, mode: i32, now: u32, world: u32) -> bool {
    let candidate = s.timer224.wrapping_add(R628JI_4B4D00_STEP);
    if (candidate as i32) > (world as i32) {
        return false;
    }
    s.timer224 = world;
    if s.flag204 == 0 {
        return true;
    }
    if mode != R628JI_4B4D00_MODE || s.flag260 != 0 {
        s.flags8 &= !R628JI_4B4D00_FLAG20;
        s.active = 0;
        return true;
    }
    if a2 && s.active == 0 {
        s.flags8 |= R628JI_4B4D00_FLAG20;
        s.last = now as u16;
        s.active = 1;
        s.f192 = 0.0;
    }
    if s.active != 0 {
        let dt = now as i32 - s.last as i32;
        let v6 = dt as f32 * f32::from_bits(R628JI_4B4D00_FLT_5988A2_BITS);
        s.f180 -= v6;
        s.f192 = -(v6 * f32::from_bits(R628JI_4B4D00_FLT_5988A6_BITS))
            * f64::from_bits(R628JI_4B4D00_DBL_5988AA_BITS) as f32;
        s.last = now as u16;
    }
    true
}

// --- sub_530CB0 -----------------------------------------------------------

/// Expands 4bpp nibbles into 16-bit words; returns the `a5` argument and sets `a7`.
fn r628ji_530cb0_model(src: &[u8], rows: u32, cols: u32, a5: u32, a7: &mut u32) -> (Vec<u16>, u32) {
    let row_bytes = ((cols + 1) / 2) as usize;
    let mut out = Vec::with_capacity((rows * cols) as usize);
    for i in 0..rows as usize {
        let row = i * row_bytes;
        for j in 0..cols as usize {
            let b = src[row + j / 2];
            let nibble = if j & 1 != 0 {
                b & 0x0F
            } else {
                (b & 0xF0) >> 4
            };
            out.push(if nibble != 0 {
                (u16::from(nibble) << 12) | R628JI_530CB0_TAG
            } else {
                0
            });
        }
    }
    *a7 = R628JI_530CB0_OUT_FLAG;
    (out, a5)
}

// --- sub_424620 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628Ji42Event {
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    ebx: u32,
}

fn r628ji_424620_early(
    id248: i32,
    d472: u32,
    w320: u16,
    pc: u32,
    v12: bool,
    v11: u32,
) -> Option<R628Ji42Event> {
    if (id248 == R628JI_424620_ID_166 || id248 == R628JI_424620_ID_167)
        && d472 == R628JI_424620_F472
        && w320 != 0
    {
        Some(R628Ji42Event {
            a1: pc,
            a2: R628JI_424620_ARG3,
            a3: R628JI_424620_ARG127,
            a4: R628JI_424620_ARG64,
            ebx: if v12 { v11 } else { 0 },
        })
    } else {
        None
    }
}

/// Roll branch; `rand` is the no-argument `sub_5474D8` draw (its register inputs are
/// ignored by the callee).  Draw order matches 0x4246EC..0x424727.
fn r628ji_424620_roll(
    id248: i32,
    pc: u32,
    v12: bool,
    v11: u32,
    rand: &mut impl FnMut() -> u32,
) -> Option<R628Ji42Event> {
    if !(id248 > R628JI_424620_LO && id248 < R628JI_424620_HI) {
        return None;
    }
    let r = rand();
    if r % R628JI_424620_MOD_5000 <= R628JI_424620_CUT_4980 {
        return None;
    }
    let a3 = rand() % R628JI_424620_MOD_37 + R628JI_424620_BASE_90;
    let ebx = if v12 {
        v11
    } else {
        rand() % R628JI_424620_MOD_FFFF
    };
    let r2 = rand();
    Some(R628Ji42Event {
        a1: pc,
        a2: (r2 & 1) + 10,
        a3,
        a4: R628JI_424620_ARG64,
        ebx,
    })
}

// --- sub_506890 -----------------------------------------------------------

fn r628ji_506890_model(a: [i16; 4], b: &mut [i16; 4]) -> i32 {
    let mut diff_sq: i32 = 0;
    let mut sum_sq: i32 = 0;
    for i in 0..4 {
        let d = a[i] as i32 - b[i] as i32;
        let s = a[i] as i32 + b[i] as i32;
        diff_sq = diff_sq.wrapping_add(d.wrapping_mul(d));
        sum_sq = sum_sq.wrapping_add(s.wrapping_mul(s));
    }
    let result = diff_sq >> R628JI_506890_SHIFT;
    if result > (sum_sq >> R628JI_506890_SHIFT) {
        for i in 0..4 {
            b[i] = b[i].wrapping_neg();
        }
    }
    result
}

// --- sub_51C0E0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R628Ji51State {
    b84: u32,
    b88: u32,
    b0c: u32,
    b10: u32,
    bae4: u32,
    g7c4bec: u32,
    g7c4d24: u32,
    arr28: [u32; 2],
    flag821b39: u8,
    flag821b38: u32,
    objs: [u32; 2],
    obj504: [u8; 2],
    obj684: [u32; 2],
}

/// Returns `Some((v2, new 7C4D28[v2]))` when `sub_43A990(v2, v1)` is reached.
fn r628ji_51c0e0_model(s: &mut R628Ji51State, new_b84: u32, new_b88: u32) -> Option<(u32, u32)> {
    s.b84 = new_b84;
    s.b88 = new_b88;
    if s.b84 != s.b0c || s.b10 != s.b88 {
        s.b0c = s.b84;
        s.flag821b38 = 0;
        s.b10 = s.b88;
    }
    let (v2, v1) = if s.g7c4bec == 1 {
        if s.bae4 <= s.b88 {
            (1, 1)
        } else {
            (0, 0)
        }
    } else {
        (0, s.g7c4d24)
    };
    let head = s.arr28[v2 as usize];
    if head == v1 || (s.flag821b39 & R628JI_51C0E0_FLAG2) == 0 {
        return None;
    }
    let byte = s.obj504[v1 as usize];
    let mode = s.obj684[v1 as usize];
    let allow3 = (byte & 1) == 0 || mode != 3;
    let allow4 = (byte & 1) == 0 || mode != 4;
    if allow3 && allow4 {
        s.flag821b38 = 0;
        s.arr28[v2 as usize] = v1;
        Some((v2, v1))
    } else {
        None
    }
}

// --- sub_568580 -----------------------------------------------------------

/// One 100-byte entry; only the fields read by the function are modelled.
type R628Ji568Entry = [u8; 100];

fn r628ji_568580_scaled(entry: &R628Ji568Entry, byte_off: usize, a1: i32, coeff: i32) -> i64 {
    let c = entry[byte_off] as i8 as i64;
    c * (a1 as i64 * 16) * coeff as i64 / R628JI_568580_DIV
}

/// `calls` receives `(entry_index, a1, scaled_value)` for each `sub_57CB00` call.
fn r628ji_568580_model(
    flag9ef370: u8,
    v5: i32,
    a1: i32,
    a2: u8,
    entries: &mut [R628Ji568Entry],
    coeff: i32,
    calls: &mut Vec<(u32, i32, i64)>,
) -> i32 {
    if flag9ef370 == 0 {
        return R628JI_568580_ERR_DISABLED;
    }
    if v5 < 0 {
        return R628JI_568580_ERR_LOOKUP;
    }
    let v6 = v5 as usize;
    let v7 = entries[v6][55];
    if v7 != 0 {
        for i in 0..32usize {
            let e = &mut entries[i];
            if e[55] == v7 && e[12] == 1 && r628ji_le_i32(&e[0..4]) >= 0 {
                e[53 + a1 as usize] = a2;
                let scaled = r628ji_568580_scaled(e, 84, a1, coeff);
                calls.push((i as u32, a1, scaled));
            }
        }
    } else {
        let e = &mut entries[v6];
        e[53 + a1 as usize] = a2;
        let scaled = r628ji_568580_scaled(e, 52, a1, coeff);
        calls.push((v5 as u32, a1, scaled));
    }
    0
}

// --- sub_5707C0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628Ji5707Call {
    buf: [u8; 172],
    edx_a2: u32,
    eax_v5_16: u32,
    stack_len: u32,
    bl: u8,
}

fn r628ji_5707c0_model(a1: &[u8], v5: &[u8], a2: u32, a3: u32) -> Option<R628Ji5707Call> {
    if a3 == 0 && r628ji_le_u32(&a1[8..12]) != 0 {
        return None;
    }
    let mut p = [0u8; 172];
    p[0..4].copy_from_slice(&a3.to_be_bytes());
    p[4..24].copy_from_slice(&v5[36..56]);
    p[24..28].copy_from_slice(&r628ji_le_u32(&v5[148..152]).to_be_bytes());
    p[28..30].copy_from_slice(&r628ji_le_u16(&v5[152..154]).to_be_bytes());
    p[30..32].copy_from_slice(&r628ji_le_u16(&v5[154..156]).to_be_bytes());
    p[32..40].copy_from_slice(&v5[156..164]);
    let name = &a1[84..116];
    let n = name.iter().position(|&b| b == 0).unwrap_or(32);
    p[40..40 + n].copy_from_slice(&name[..n]);
    p[72..76].copy_from_slice(&a1[116..120]);
    p[76..78].copy_from_slice(&r628ji_le_u16(&a1[120..122]).to_be_bytes());
    p[78..80].copy_from_slice(&r628ji_le_u16(&a1[122..124]).to_be_bytes());
    p[80..84].copy_from_slice(&r628ji_le_u32(&a1[124..128]).to_be_bytes());
    p[84..88].copy_from_slice(&r628ji_le_u32(&a1[128..132]).to_be_bytes());
    p[88..92].copy_from_slice(&r628ji_le_u32(&a1[132..136]).to_be_bytes());
    p[108..112].copy_from_slice(&r628ji_le_u32(&a1[80..84]).to_be_bytes());
    Some(R628Ji5707Call {
        buf: p,
        edx_a2: a2,
        eax_v5_16: r628ji_le_u32(&v5[16..20]),
        stack_len: R628JI_5707C0_PACKET_LEN,
        bl: R628JI_5707C0_BYTE100,
    })
}

// --- sub_4B1850 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R628Ji4b1850 {
    w12: u16,
    w14: u16,
    w96: u16,
    w122: u16,
    b11: u8,
    w38: u16,
    w40: u16,
    w42: u16,
    w44: u16,
}

fn r628ji_4b1850_model(s: &mut R628Ji4b1850) -> u16 {
    if s.w96 != 0 {
        s.w40 = s.w12.wrapping_add(R628JI_4B1850_6);
        s.w42 = if s.b11 & 0x10 != 0 {
            R628JI_4B1850_135
        } else {
            R628JI_4B1850_219
        };
        s.w44 = R628JI_4B1850_16
            .wrapping_mul(s.w122)
            .wrapping_add(R628JI_4B1850_5);
        if s.b11 & 0x20 == 0 {
            s.w38 = s.w14.wrapping_add(R628JI_4B1850_16);
        } else {
            s.w38 = s
                .w14
                .wrapping_sub(R628JI_4B1850_5)
                .wrapping_sub(R628JI_4B1850_16.wrapping_mul(s.w122));
        }
    } else {
        if s.b11 & 0x10 != 0 {
            s.w40 = s.w12.wrapping_add(R628JI_4B1850_6);
            s.w42 = R628JI_4B1850_151;
        } else {
            s.w40 = s.w12;
            s.w42 = R628JI_4B1850_244;
        }
        s.w38 = s.w14;
        s.w44 = R628JI_4B1850_16;
    }
    0
}

// --- sub_4E7FA0 -----------------------------------------------------------

fn r628ji_4e7fa0_path(base: &str, stem: &str) -> String {
    let mut s = String::from(base);
    s.push_str(std::str::from_utf8(&R628JI_4E7FA0_SLIDES[..7]).unwrap());
    s.push_str(stem);
    s.push_str(&std::str::from_utf8(&R628JI_4E7FA0_FMT[..6]).unwrap()[2..]);
    s
}

/// Call trace with external callees represented by names; `open_ok` is whether
/// `sub_54C4A0(path, 16)` returned non-zero.
fn r628ji_4e7fa0_model(open_ok: bool) -> Vec<&'static str> {
    let mut ev = vec![
        "5388D0",
        "4FC9D0(eax=11)",
        "4C7060",
        "54C4A0(eax=path,edx=16)",
    ];
    if !open_ok {
        return ev;
    }
    ev.push("54CF60(eax=handle,edx=back)");
    ev.push("535060(eax=handle,edx=0)");
    for _ in 0..3 {
        ev.push("538150");
        ev.push("536A10(eax=count,edx=0,ebx=0)");
        ev.push("538170");
    }
    ev.push("545B30(eax=handle)");
    ev.push("5388D0");
    ev
}

// --- sub_4FDAC0 -----------------------------------------------------------

fn r628ji_4fdac0_model(a2: i32, field1404: f32, g7c4cd4: u32, table: &[f32]) -> f32 {
    let mut v = a2 as f32 * f32::from_bits(R628JI_4FDAC0_FLT_59BBC4_BITS);
    if v > f32::from_bits(R628JI_4FDAC0_MAX20_BITS) {
        v = 20.0;
    } else if v < 0.0 {
        v = 0.0;
    }
    let fl = v.floor();
    let frac = (v - fl).abs();
    let mut v9;
    if frac.to_bits() != 0 {
        let i = fl as usize;
        let t0 = table[i];
        let t1 = table[i + 1];
        let d = t1 - t0;
        let v7 = t0 - (i as f32) * d;
        v9 = d * v + v7;
    } else {
        v9 = table[fl as usize];
    }
    if g7c4cd4 == 0 || g7c4cd4 == 2 {
        v9 = (1.0 - field1404 * f32::from_bits(R628JI_4FDAC0_FLT_59BBC8_BITS)) * v9;
    }
    v9
}

// --- sub_522DC0 -----------------------------------------------------------

const R628JI_522DC0_NONE: usize = usize::MAX;

#[derive(Clone, Copy, Debug)]
struct R628Ji522Node {
    kind: u16,
    weight: f32,
    next: usize,
}

/// Inserts the nodes of the chain starting at `first` into `buckets` (head, tail);
/// returns the final `result` (always NONE == 0).
fn r628ji_522dc0_model(
    nodes: &mut [R628Ji522Node],
    first: usize,
    a2: f32,
    a3: f32,
    buckets: &mut [[usize; 2]],
) -> usize {
    let mut cur = first;
    while cur != R628JI_522DC0_NONE {
        let next = nodes[cur].next;
        if nodes[cur].kind <= R628JI_522DC0_KIND_MAX {
            let weight = nodes[cur].weight;
            let v5 = ((weight - a2) * a3) as i32;
            assert!(v5 >= 0, "bucket index out of range");
            let b = &mut buckets[v5 as usize];
            let head = b[0];
            let mut tail = b[1];
            let mut v8 = head;
            let mut v9 = R628JI_522DC0_NONE;
            while v8 != R628JI_522DC0_NONE && weight >= nodes[v8].weight {
                v9 = v8;
                v8 = nodes[v8].next;
            }
            if v8 == head {
                nodes[cur].next = v8;
                b[0] = cur;
                if tail == R628JI_522DC0_NONE {
                    tail = cur;
                }
            } else if v8 != R628JI_522DC0_NONE {
                nodes[v9].next = cur;
                nodes[cur].next = v8;
            } else {
                nodes[cur].next = R628JI_522DC0_NONE;
                nodes[tail].next = cur;
                tail = cur;
            }
            b[1] = tail;
        }
        cur = next;
    }
    R628JI_522DC0_NONE
}

// --- sub_558680 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R628Ji558Input {
    first: i32,
    err_first: i32,
    header_len: u16,
    limit: u16,
    second: i32,
    err_last: i32,
    cb: bool,
    handler_ret: bool,
    consume: i32,
}

/// Returns the function's result (0 = success, 1 = failure) and fills `trace`.
fn r628ji_558680_model(i: &R628Ji558Input, trace: &mut Vec<&'static str>) -> i32 {
    trace.push("lock");
    let mut fail = false;
    let first_ok = i.first != 0 && (i.first != -1 || i.err_first == 10035);
    if !first_ok {
        fail = true;
    } else if i.first >= 2 {
        if i.header_len <= i.limit {
            trace.push("peek2");
            let expected = i.header_len as i32 + 2;
            let mut v10 = i.second;
            if v10 == expected {
                if i.cb {
                    trace.push("callback");
                }
                trace.push("handler");
                if i.handler_ret {
                    trace.push("consume");
                    v10 = i.consume;
                }
            }
            if v10 == 0 || (v10 == -1 && i.err_last != 10035) {
                fail = true;
            }
        } else {
            fail = true;
        }
    }
    trace.push("unlock");
    fail as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R628JI_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    #[test]
    fn r628ji_code_pins_total() {
        assert_eq!(R628JI_FUNCS.len(), 12);
        let mut total = 0u32;
        for f in R628JI_FUNCS.iter() {
            assert!(f.size >= 297 && f.size <= 301);
            assert!(f.test.starts_with("r628ji_"));
            assert_eq!(f.sha256.len(), 64);
            total += u32::from(f.size);
        }
        assert_eq!(total, R628JI_TOTAL_BYTES);
        assert_eq!(R628JI_TOTAL_BYTES, 3596);
        // sub_51C0E0 is the only range whose pin diverges (pause hook).
        assert_eq!(R628JI_51C0E0_PIN_DUMPS_AGREE, 6);
        assert_eq!(R628JI_FUNCS[4].name, "sub_51C0E0");
        assert_ne!(R628JI_FUNCS[4].sha256, R628JI_51C0E0_PAUSE_SHA256);
        assert_ne!(R628JI_FUNCS[4].fnv64, R628JI_51C0E0_PAUSE_FNV64);
        assert_eq!(
            R628JI_51C0E0_PAUSE_HOOK_TARGET,
            0x0051_C0E0 + 5 + 0x0BD1_751Fu32
        );
        assert_eq!(R628JI_51C0E0_PAUSE_HOOK_BYTES[0], 0xE9);
        // the other 11 are identical 7/7, total 3296 B (3596 - 300)
        assert_eq!(R628JI_TOTAL_BYTES - 300, 3296);
    }

    #[test]
    fn r628ji_4b4d00_timer_animation() {
        assert_eq!(
            obs("4B4D00.9E6D54"),
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(obs("4B4D00.821B30"), [365, 365, 365, 365, 365, 359, 56]);
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(f32::from_bits(R628JI_4B4D00_FLT_5988A2_BITS), 0.0015625);
        assert_eq!(f32::from_bits(R628JI_4B4D00_FLT_5988A6_BITS), 128.0);
        assert_eq!(f64::from_bits(R628JI_4B4D00_DBL_5988AA_BITS), 0.25);
        // world snapshot: candidate 0+4 <= 4066 -> timer snaps to the world value;
        // flag204==0 returns a1 immediately without touching the animation fields.
        let mut s = R628Ji4b4d00 {
            f180: 10.0,
            ..Default::default()
        };
        assert!(r628ji_4b4d00_model(&mut s, false, 13, 365, 4066));
        assert_eq!(s.timer224, 4066);
        assert_eq!((s.active, s.last, s.f180, s.f192), (0, 0, 10.0, 0.0));
        // active hold: last=350, now=365 -> dt=15 -> 15/640 = 0.0234375,
        // f180 -= 0.0234375, f192 = -(0.0234375*128)*0.25 = -0.75
        let mut s = R628Ji4b4d00 {
            flag204: 1,
            active: 1,
            last: 350,
            f180: 10.0,
            ..Default::default()
        };
        assert!(r628ji_4b4d00_model(&mut s, false, 13, 365, 4066));
        assert_eq!(s.last, 365);
        assert_eq!(s.f192, -0.75);
        assert!((s.f180 - 9.9765625).abs() < 1e-6);
        // activation: sets bit 0x20, last=now, active=1, f192=0; dt=0 so f180 stays.
        let mut s = R628Ji4b4d00 {
            flag204: 1,
            f180: 5.0,
            ..Default::default()
        };
        assert!(r628ji_4b4d00_model(&mut s, true, 13, 365, 4066));
        assert_eq!((s.flags8, s.active, s.last, s.f192), (0x20, 1, 365, 0.0));
        assert_eq!(s.f180, 5.0);
        // next call after 640 ms: v6=1.0 -> f192=-32, f180 -= 1
        assert!(r628ji_4b4d00_model(&mut s, false, 13, 1005, 4070));
        assert_eq!(s.f192, -32.0);
        assert_eq!(s.f180, 4.0);
        // mode != 13 or flag260 != 0 deactivates and clears bit 0x20.
        let mut s = R628Ji4b4d00 {
            flag204: 1,
            active: 1,
            flags8: 0x20,
            flag260: 0,
            ..Default::default()
        };
        assert!(r628ji_4b4d00_model(&mut s, true, 12, 365, 4066));
        assert_eq!((s.flags8 & 0x20, s.active), (0, 0));
        let mut s = R628Ji4b4d00 {
            flag204: 1,
            active: 1,
            flags8: 0x20,
            flag260: 1,
            ..Default::default()
        };
        assert!(r628ji_4b4d00_model(&mut s, true, 13, 365, 4066));
        assert_eq!((s.flags8 & 0x20, s.active), (0, 0));
        // world gate: 100+4 > 103 -> early numeric return, no write at all.
        let before = R628Ji4b4d00 {
            timer224: 100,
            active: 1,
            flags8: 0x20,
            last: 7,
            f180: 3.0,
            ..Default::default()
        };
        let mut s = before;
        assert!(!r628ji_4b4d00_model(&mut s, true, 13, 365, 103));
        assert_eq!(s, before);
    }

    #[test]
    fn r628ji_530cb0_nibble_expand() {
        let cases: &[(u32, u32, &[u8], &[u16])] = &[
            (
                2,
                3,
                &[0x12, 0x30, 0x45, 0x60],
                &[0x1FFF, 0x2FFF, 0x3FFF, 0x4FFF, 0x5FFF, 0x6FFF],
            ),
            (1, 2, &[0x0F], &[0, 0xFFFF]),
            (2, 1, &[0xF1, 0xA2], &[0xFFFF, 0xAFFF]),
            (1, 4, &[0x89, 0xAB], &[0x8FFF, 0x9FFF, 0xAFFF, 0xBFFF]),
        ];
        for (rows, cols, src, want) in cases {
            let mut a7 = 0u32;
            let (out, ret) = r628ji_530cb0_model(src, *rows, *cols, 0x1234, &mut a7);
            assert_eq!(out.as_slice(), *want, "rows={} cols={}", rows, cols);
            assert_eq!(ret, 0x1234);
            assert_eq!(a7, R628JI_530CB0_OUT_FLAG);
            assert_eq!(out.len(), (*rows * *cols) as usize);
        }
        // odd width: ceil(cols/2) bytes per row, so row stride is 2 for cols=3.
        assert_eq!(((3u32 + 1) / 2), 2);
        assert_eq!(R628JI_530CB0_TAG, 0x0FFF);
        // all-zero source: a7 still becomes 1 and every destination word is 0.
        let mut a7 = 9;
        let (out, _) = r628ji_530cb0_model(&[0, 0, 0, 0], 2, 2, 7, &mut a7);
        assert_eq!(out, vec![0u16; 4]);
        assert_eq!(a7, 1);
    }

    #[test]
    fn r628ji_424620_rng_branch() {
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("424620.5CF0BC"), [5, 5, 5, 5, 5, 0xFFFF_FFFF, 5]);
        assert_eq!(obs("424620.5AEBF4"), [1; 7]);
        // v12==0 in every dump (7C4BEC=0), so v11 is irrelevant there.
        let pc = obs("424620.5CF0BC")[0];
        let e = r628ji_424620_early(166, 10, 1, pc, false, 0).unwrap();
        assert_eq!(
            e,
            R628Ji42Event {
                a1: 5,
                a2: 3,
                a3: 127,
                a4: 64,
                ebx: 0
            }
        );
        assert_eq!(
            r628ji_424620_early(167, 10, 1, pc, true, 0x3FFF)
                .unwrap()
                .ebx,
            0x3FFF
        );
        assert!(r628ji_424620_early(168, 10, 1, pc, false, 0).is_none());
        assert!(r628ji_424620_early(166, 9, 1, pc, false, 0).is_none());
        assert!(r628ji_424620_early(166, 10, 0, pc, false, 0).is_none());
        // dialog capture has 5CF0BC == -1 (helper would early-return) while all
        // other captures hold 5; 5AEBF4 is 1 everywhere (enabled).
        assert_eq!(obs("424620.5CF0BC")[5], 0xFFFF_FFFF);
        // roll gate: (rand % 5000) > 4980, i.e. r % 5000 in 4981..4999.
        let mut calls = 0;
        let mut rand = || {
            calls += 1;
            4980
        };
        assert!(r628ji_424620_roll(600, pc, false, 0x3FFF, &mut rand).is_none());
        assert_eq!(calls, 1);
        let mut seq = [4981u32, 12345, 22, 7];
        let mut k = 0;
        let mut rand = || {
            let v = seq[k];
            k += 1;
            v
        };
        let e = r628ji_424620_roll(600, pc, false, 0x3FFF, &mut rand).unwrap();
        assert_eq!(k, 4);
        assert_eq!(
            e,
            R628Ji42Event {
                a1: 5,
                a2: 11, // (7 & 1) + 10
                a3: 12345 % 37 + 90,
                a4: 64,
                ebx: 22
            }
        );
        // v12==1 skips the rand()%65535 draw and carries v11 into ebx.
        let mut seq = [9981u32, 100, 8];
        let mut k = 0;
        let mut rand = || {
            let v = seq[k];
            k += 1;
            v
        };
        let e = r628ji_424620_roll(699, pc, true, 0x3FFF, &mut rand).unwrap();
        assert_eq!(k, 3);
        assert_eq!((e.ebx, e.a2, e.a3), (0x3FFF, 10, 100 % 37 + 90));
        // id bounds are strict: 500 and 700 do not roll and do not call rand.
        let mut calls = 0;
        let mut rand = || {
            calls += 1;
            4999
        };
        assert!(r628ji_424620_roll(500, pc, false, 0, &mut rand).is_none());
        assert!(r628ji_424620_roll(700, pc, false, 0, &mut rand).is_none());
        assert_eq!(calls, 0);
        assert_eq!(R628JI_424620_MOD_5000, 5000);
        assert_eq!(R628JI_424620_CUT_4980, 4980);
        assert_eq!(R628JI_424620_V11_C000, 49152);
        assert_eq!(R628JI_424620_V11_3FFF, 16383);
    }

    #[test]
    fn r628ji_506890_nearest_of_pm() {
        assert_eq!(R628JI_506890_SHIFT, 14);
        // 30000^2 >> 14 = 54931 vs 10000^2 >> 14 = 6103: flip wins.
        let mut b = [-20000i16, 0, 0, 0];
        let r = r628ji_506890_model([10000, 0, 0, 0], &mut b);
        assert_eq!(r, 54931);
        assert_eq!(b, [20000, 0, 0, 0]);
        // already the nearer sign: no flip, result stays the a1-a2 squared value.
        let mut b = [20000i16, 0, 0, 0];
        let r = r628ji_506890_model([10000, 0, 0, 0], &mut b);
        assert_eq!(r, 6103);
        assert_eq!(b, [20000, 0, 0, 0]);
        // tie (equal after >>14) -> strictly greater required, no flip.
        let mut b = [16384i16, 0, 0, 0];
        assert_eq!(r628ji_506890_model([0; 4], &mut b), 16384);
        assert_eq!(b, [16384, 0, 0, 0]);
        // all four i16 words participate: 4 * 3000^2 >> 14 = 2197 vs 4*1000^2>>14=244.
        let mut b = [-2000i16; 4];
        let r = r628ji_506890_model([1000; 4], &mut b);
        assert_eq!(r, 2197);
        assert_eq!(b, [2000; 4]);
        // only the 4th word differs.
        let mut b = [0i16, 0, 0, -2000];
        let r = r628ji_506890_model([0, 0, 0, 1000], &mut b);
        assert_eq!((r, b[3]), (549, 2000));
        // negating i16::MIN wraps, exactly as the 16-bit neg in the body.
        let mut b = [i16::MIN, 0, 0, 0];
        let _ = r628ji_506890_model([i16::MAX, 0, 0, 0], &mut b);
        assert_eq!(b[0], i16::MIN);
    }

    #[test]
    fn r628ji_51c0e0_mode_dispatch() {
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(R628JI_51C0E0_821B39, [0; 7]);
        assert_eq!(obs("51C0E0.853B84"), [365, 365, 365, 365, 365, 0, 339]);
        assert_eq!(obs("51C0E0.853B88"), [460, 460, 460, 460, 460, 0, 464]);
        assert_eq!(obs("51C0E0.853B0C"), obs("51C0E0.853B84"));
        assert_eq!(obs("51C0E0.853B10"), obs("51C0E0.853B88"));
        assert_eq!(
            obs("51C0E0.853AE4"),
            [1080, 1080, 1080, 1080, 1080, 240, 1080]
        );
        assert_eq!(obs("51C0E0.7C4D24"), [0; 7]);
        assert_eq!(obs("51C0E0.7C4D28"), [0; 7]);
        assert_eq!(R628JI_51C0E0_OBJ0_504, [5, 5, 5, 5, 5, 0, 5]);
        assert_eq!(R628JI_51C0E0_OBJ1_504, [11, 11, 11, 11, 11, 0, 11]);
        assert_eq!(R628JI_51C0E0_OBJ0_684, [0; 7]);
        // dump state: 7C4BEC != 1 -> v2=0, v1=7C4D24=0, 7C4D28[0]=0 == v1 -> no call.
        let mut st = R628Ji51State {
            b84: 365,
            b88: 460,
            b0c: 365,
            b10: 460,
            bae4: 1080,
            g7c4bec: 0,
            g7c4d24: 0,
            arr28: [0, 0],
            flag821b39: 0,
            flag821b38: 0,
            objs: [0x661d98, 0x66286c],
            obj504: [5, 11],
            obj684: [0, 0],
        };
        assert_eq!(r628ji_51c0e0_model(&mut st, 365, 460), None);
        assert_eq!(st.arr28, [0, 0]);
        // mode 7C4BEC==1 and 853AE4<=853B88 -> (v2,v1)=(1,1): updates slot 1.
        let mut st1 = R628Ji51State {
            b84: 365,
            b88: 1080,
            b0c: 365,
            b10: 1080,
            bae4: 1080,
            g7c4bec: 1,
            g7c4d24: 0,
            arr28: [0, 0],
            flag821b39: 2,
            flag821b38: 77,
            objs: [0x661d98, 0x66286c],
            obj504: [5, 11],
            obj684: [0, 0],
        };
        assert_eq!(r628ji_51c0e0_model(&mut st1, 365, 1080), Some((1, 1)));
        assert_eq!(st1.arr28, [0, 1]);
        assert_eq!(st1.flag821b38, 0);
        // gate: flag bit2 required.
        let mut st2 = st1;
        st2.arr28 = [0, 0];
        st2.flag821b39 = 0;
        assert_eq!(r628ji_51c0e0_model(&mut st2, 365, 1080), None);
        // gate: byte504 odd and mode 3 or 4 blocks the update.
        for mode in [3u32, 4] {
            let mut st3 = st1;
            st3.arr28 = [0, 0];
            st3.obj684[1] = mode;
            assert_eq!(r628ji_51c0e0_model(&mut st3, 365, 1080), None);
        }
        // even byte504 bypasses the mode checks.
        let mut st4 = st1;
        st4.arr28 = [0, 0];
        st4.obj504[1] = 10;
        st4.obj684[1] = 3;
        assert_eq!(r628ji_51c0e0_model(&mut st4, 365, 1080), Some((1, 1)));
        // 853AE4 > 853B88 -> (v2,v1)=(0,0); arr28[0]==0 so no dispatch.
        let mut st5 = st1;
        st5.b88 = 1000;
        st5.b10 = 1000;
        assert_eq!(r628ji_51c0e0_model(&mut st5, 365, 1000), None);
        // non-mode-1: v1=7C4D24, v2=0; sync cache resets 821B38 when geometry moves.
        let mut st6 = R628Ji51State {
            b84: 366,
            b88: 460,
            b0c: 365,
            b10: 460,
            bae4: 1080,
            g7c4bec: 0,
            g7c4d24: 1,
            arr28: [0, 0],
            flag821b39: 2,
            flag821b38: 77,
            objs: [0x661d98, 0x66286c],
            obj504: [5, 11],
            obj684: [0, 0],
        };
        assert_eq!(r628ji_51c0e0_model(&mut st6, 366, 460), Some((0, 1)));
        assert_eq!(
            (st6.b0c, st6.b10, st6.arr28[0], st6.flag821b38),
            (366, 460, 1, 0)
        );
        // pause copy: first 5 bytes are E9 1F 75 D1 0B -> 0x0C233604; only the six
        // other dumps match the pairfinal 300-byte pin.
        assert_eq!(
            R628JI_51C0E0_PAUSE_HOOK_BYTES,
            [0xE9, 0x1F, 0x75, 0xD1, 0x0B]
        );
    }

    #[test]
    fn r628ji_568580_entry_update() {
        assert_eq!(obs("568580.9EF370"), [1; 7]);
        assert_eq!(obs("568580.9F033C")[0], 64);
        assert_eq!(obs("568580.9F034C"), [17, 14, 14, 17, 16, 16, 17]);
        assert_eq!(
            R628JI_568580_ENTRY0_ID,
            [1184, 1184, 1184, 1184, 1184, 32, 1184]
        );
        assert_eq!(R628JI_568580_ENTRY0_12, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R628JI_568580_ENTRY0_55, [0; 7]);
        assert_eq!(R628JI_568580_ENTRY0_84, [0; 7]);
        assert_eq!(R628JI_568580_NONZERO_55_COUNT, [0; 7]);
        assert_eq!(R628JI_568580_ENTRY_BYTES, 100);
        assert_eq!(R628JI_568580_ENTRIES, 32);
        assert_eq!(R628JI_568580_DIV, 16129);
        // Live dump path: all 32 entries have byte55==0 -> single-entry branch.
        let mut entries = [[0u8; 100]; 32];
        for e in entries.iter_mut() {
            e[55] = 0;
            e[52] = 100;
        }
        let mut calls = Vec::new();
        assert_eq!(
            r628ji_568580_model(1, 0, 1, 0x7B, &mut entries, 17, &mut calls),
            0
        );
        assert_eq!(entries[0][54], 0x7B); // entry + 53 + a1 (a1=1)
        assert_eq!(calls, vec![(0u32, 1, 1i64)]); // 100 * 16 * 17 / 16129 = 1
                                                  // pause's entry0 has byte52=127 -> 127*16*17/16129 = 2.
        let mut e2 = entries;
        e2[0][52] = 127;
        let mut calls = Vec::new();
        r628ji_568580_model(1, 0, 1, 1, &mut e2, 17, &mut calls);
        assert_eq!(calls, vec![(0, 1, 2)]);
        // disabled / bad lookup return before touching the table.
        let mut entries = [[0u8; 100]; 32];
        let mut calls = Vec::new();
        assert_eq!(
            r628ji_568580_model(0, 0, 1, 9, &mut entries, 17, &mut calls),
            -10
        );
        assert_eq!(
            r628ji_568580_model(1, -1, 1, 9, &mut entries, 17, &mut calls),
            -8
        );
        assert!(calls.is_empty());
        assert_eq!(entries[0][54], 0);
        // byte55 != 0: scan all 32 and update each match (byte55 equal, byte12==1,
        // id >= 0).  Non-matching entries stay untouched.
        let mut entries = [[0u8; 100]; 32];
        for e in entries.iter_mut() {
            e[12] = 0;
        }
        entries[3][55] = 7;
        entries[3][12] = 1;
        entries[3][0..4].copy_from_slice(&1184i32.to_le_bytes());
        entries[3][84] = 100;
        entries[5][55] = 7;
        entries[5][12] = 1;
        entries[5][0..4].copy_from_slice(&1184i32.to_le_bytes());
        entries[5][84] = 127;
        entries[6][55] = 7;
        entries[6][12] = 0; // rejected: byte12 != 1
        entries[6][0..4].copy_from_slice(&1184i32.to_le_bytes());
        entries[7][55] = 7;
        entries[7][12] = 1;
        entries[7][0..4].copy_from_slice(&(-1i32).to_le_bytes()); // rejected: id < 0
        let mut calls = Vec::new();
        assert_eq!(
            r628ji_568580_model(1, 3, 1, 0xCC, &mut entries, 17, &mut calls),
            0
        );
        assert_eq!(entries[3][54], 0xCC);
        assert_eq!(entries[5][54], 0xCC);
        assert_eq!(entries[6][54], 0);
        assert_eq!(entries[7][54], 0);
        assert_eq!(calls, vec![(3u32, 1, 1i64), (5u32, 1, 2i64)]);
    }

    #[test]
    fn r628ji_5707c0_packet_layout() {
        assert_eq!(R628JI_5707C0_PACKET_LEN, 172);
        assert_eq!(R628JI_5707C0_BYTE100, 100);
        // deterministic byte patterns: a1[i]=(i+1), v5[i]=i
        let mut a1 = [0u8; 136];
        for (i, b) in a1.iter_mut().enumerate() {
            *b = (i + 1) as u8;
        }
        let mut v5 = [0u8; 164];
        for (i, b) in v5.iter_mut().enumerate() {
            *b = i as u8;
        }
        let c = r628ji_5707c0_model(&a1, &v5, 0xDEC0_ADD0, 0x1234_5678).unwrap();
        // packet body offsets from the disassembly (esp+8 base after push edi/esi).
        assert_eq!(&c.buf[0..4], &[0x12, 0x34, 0x56, 0x78]); // be32(a3)
        assert_eq!(&c.buf[4..24], &(36u8..56).collect::<Vec<_>>()[..]); // v5[36..56]
        assert_eq!(&c.buf[24..28], &[151, 150, 149, 148]); // be32(le v5[148..])
        assert_eq!(&c.buf[28..30], &[153, 152]); // be16(v5[152..])
        assert_eq!(&c.buf[30..32], &[155, 154]); // be16(v5[154..])
        assert_eq!(&c.buf[32..40], &(156u8..164).collect::<Vec<_>>()[..]);
        assert_eq!(&c.buf[40..72], &(85u8..117).collect::<Vec<_>>()[..]); // a1[84..116]
        assert_eq!(&c.buf[72..76], &[117, 118, 119, 120]); // a1[116..120]
        assert_eq!(&c.buf[76..78], &[122, 121]); // be16 a1[120..122]
        assert_eq!(&c.buf[78..80], &[124, 123]); // be16 a1[122..124]
        assert_eq!(&c.buf[80..84], &[128, 127, 126, 125]); // be32 a1[124..128]
        assert_eq!(&c.buf[84..88], &[132, 131, 130, 129]); // be32 a1[128..132]
        assert_eq!(&c.buf[88..92], &[136, 135, 134, 133]); // be32 a1[132..136]
        assert_eq!(&c.buf[108..112], &[84, 83, 82, 81]); // be32 a1[80..84]
                                                         // fields the builder never writes stay zero in this model.
        assert!(c.buf[92..108].iter().all(|&b| b == 0));
        assert!(c.buf[112..172].iter().all(|&b| b == 0));
        // call-site register evidence (disassembly): ecx=buf, edx=a2, eax=v5+16,
        // bl=100, stack arg 172; vtable at [v5+12]+0x50.
        assert_eq!(c.edx_a2, 0xDEC0_ADD0);
        assert_eq!(c.eax_v5_16, r628ji_le_u32(&v5[16..20]));
        assert_eq!(c.stack_len, 172);
        assert_eq!(c.bl, 100);
        // strncpy32 stops at the first NUL and zero-fills the rest of the 32 bytes.
        let mut a2n = a1;
        a2n[84..116].fill(b'A');
        a2n[89] = 0;
        let c2 = r628ji_5707c0_model(&a2n, &v5, 0, 1).unwrap();
        assert_eq!(&c2.buf[40..45], b"AAAAA");
        assert!(c2.buf[45..72].iter().all(|&b| b == 0));
        // guard: a3==0 and dword[a1+8]!=0 -> no packet/call at all.
        let mut a3z = a1;
        a3z[8..12].copy_from_slice(&7u32.to_le_bytes());
        assert!(r628ji_5707c0_model(&a3z, &v5, 1, 0).is_none());
        a3z[8..12].copy_from_slice(&0u32.to_le_bytes());
        let c3 = r628ji_5707c0_model(&a3z, &v5, 1, 0).unwrap();
        assert_eq!(&c3.buf[0..4], &[0, 0, 0, 0]);
    }

    #[test]
    fn r628ji_4b1850_layout() {
        // (w96, flags11, w12, w14, w122) -> (w38, w40, w42, w44)
        let cases: &[(u16, u8, u16, u16, u16, [u16; 4])] = &[
            (1, 0x00, 10, 20, 3, [36, 16, 219, 53]),
            (1, 0x10, 10, 20, 3, [36, 16, 135, 53]),
            (
                1,
                0x20,
                10,
                20,
                3,
                [(20u16.wrapping_sub(5).wrapping_sub(48)), 16, 219, 53],
            ),
            (
                1,
                0x30,
                10,
                20,
                3,
                [(20u16.wrapping_sub(5).wrapping_sub(48)), 16, 135, 53],
            ),
            (0, 0x00, 10, 20, 3, [20, 10, 244, 16]),
            (0, 0x10, 10, 20, 3, [20, 16, 151, 16]),
            (0, 0x20, 10, 20, 3, [20, 10, 244, 16]),
            (0, 0x30, 10, 20, 3, [20, 16, 151, 16]),
            (2, 0x00, 0, 0, 0, [16, 6, 219, 5]),
            (
                2,
                0x20,
                0,
                0,
                1,
                [0u16.wrapping_sub(5).wrapping_sub(16), 6, 219, 21],
            ),
            (
                2,
                0x10,
                0xFFFF,
                0xFFFF,
                2,
                [0xFFFFu16.wrapping_add(16), 5, 135, 37],
            ),
        ];
        for &(w96, b11, w12, w14, w122, want) in cases {
            let mut s = R628Ji4b1850 {
                w12,
                w14,
                w96,
                w122,
                b11,
                ..Default::default()
            };
            assert_eq!(r628ji_4b1850_model(&mut s), 0);
            assert_eq!(
                [s.w38, s.w40, s.w42, s.w44],
                want,
                "w96={} b11={:#x} w12={} w14={} w122={}",
                w96,
                b11,
                w12,
                w14,
                w122
            );
        }
        assert_eq!((R628JI_4B1850_135, R628JI_4B1850_219), (135, 219));
        assert_eq!((R628JI_4B1850_151, R628JI_4B1850_244), (151, 244));
    }

    #[test]
    fn r628ji_4e7fa0_path_and_trace() {
        assert_eq!(R628JI_4E7FA0_SLIDES, b"Slides\\\0");
        assert_eq!(R628JI_4E7FA0_FMT, b"%s.qfs\0");
        assert_eq!(R628JI_4E7FA0_BACK, b"back\0");
        assert_eq!(R628JI_4E7FA0_FLDCW, 0x037F);
        assert_eq!(R628JI_4E7FA0_STRING_ID, 0x0B);
        assert_eq!(R628JI_4E7FA0_OPEN_MODE, 16);
        assert_eq!(r628ji_4e7fa0_path("DATA\\", "UK"), "DATA\\Slides\\UK.qfs");
        assert_eq!(
            r628ji_4e7fa0_path("DATA\\", "HILLS"),
            "DATA\\Slides\\HILLS.qfs"
        );
        let ok = r628ji_4e7fa0_model(true);
        let fail = r628ji_4e7fa0_model(false);
        assert_eq!(fail.len(), 4);
        assert!(!fail.contains(&"54CF60(eax=handle,edx=back)"));
        assert_eq!(ok.first(), Some(&"5388D0"));
        assert_eq!(ok.last(), Some(&"5388D0"));
        assert_eq!(ok.iter().filter(|e| **e == "538150").count(), 3);
        assert_eq!(ok.iter().filter(|e| **e == "538170").count(), 3);
        assert_eq!(
            ok.iter()
                .filter(|e| **e == "536A10(eax=count,edx=0,ebx=0)")
                .count(),
            3
        );
        assert_eq!(ok.iter().filter(|e| **e == "4FC9D0(eax=11)").count(), 1);
        assert!(ok.contains(&"54CF60(eax=handle,edx=back)"));
        assert!(ok.contains(&"545B30(eax=handle)"));
        assert_eq!(ok.len(), 4 + 2 + 3 * 3 + 2);
        // finit/5388D0 precede and follow; the closing 5388D0 is only on success.
        assert_eq!(
            ok.iter().position(|e| *e == "54C4A0(eax=path,edx=16)"),
            Some(3)
        );
        assert_eq!(
            ok.iter().position(|e| *e == "54CF60(eax=handle,edx=back)"),
            Some(4)
        );
    }

    #[test]
    fn r628ji_4fdac0_clamped_lerp() {
        assert_eq!(obs("4FDAC0.7C4CD4"), [0; 7]);
        assert_eq!(f32::from_bits(R628JI_4FDAC0_FLT_59BBC4_BITS), 0.002);
        assert_eq!(f32::from_bits(R628JI_4FDAC0_FLT_59BBC8_BITS), 0.25);
        assert_eq!(f32::from_bits(R628JI_4FDAC0_MAX20_BITS), 20.0);
        let table: [f32; 21] = [
            0.0, 10.0, 30.0, 60.0, 100.0, 150.0, 210.0, 280.0, 360.0, 450.0, 550.0, 660.0, 780.0,
            910.0, 1050.0, 1200.0, 1360.0, 1530.0, 1710.0, 1900.0, 2100.0,
        ];
        // integer grid points and both clamps (g=0 -> 1 - field*0.25 factor).
        assert_eq!(r628ji_4fdac0_model(0, 0.0, 0, &table), 0.0);
        assert_eq!(r628ji_4fdac0_model(-100, 0.0, 0, &table), 0.0);
        assert_eq!(r628ji_4fdac0_model(2500, 0.0, 0, &table), 150.0);
        assert_eq!(r628ji_4fdac0_model(10000, 0.0, 0, &table), 2100.0);
        assert_eq!(r628ji_4fdac0_model(20000, 0.0, 0, &table), 2100.0);
        // 2750 * 0.002 = 5.5: table[5]=150, table[6]=210 -> d=60,
        // v7=150-5*60=-150, v9=60*5.5-150=180.
        assert!((r628ji_4fdac0_model(2750, 0.0, 0, &table) - 180.0).abs() < 0.001);
        assert!((r628ji_4fdac0_model(2501, 0.0, 0, &table) - 150.12).abs() < 0.01);
        // factor: 1 - 0.4*0.25 = 0.9 applied only when 7C4CD4 is 0 or 2.
        let want = (1.0f32 - 0.4 * 0.25) * 2100.0;
        assert_eq!(r628ji_4fdac0_model(10000, 0.4, 0, &table), want);
        assert_eq!(r628ji_4fdac0_model(10000, 0.4, 2, &table), want);
        assert_eq!(r628ji_4fdac0_model(10000, 0.4, 1, &table), 2100.0);
        assert_eq!(r628ji_4fdac0_model(10000, 0.4, 3, &table), 2100.0);
        assert_eq!(R628JI_4FDAC0_TABLE_PTR, 0x474);
        assert_eq!(R628JI_4FDAC0_TABLE_OFF, 0x118);
        assert_eq!(R628JI_4FDAC0_FIELD_1404, 0x57C);
        assert_eq!(4 * 0x118 / 4, 0x118);
    }

    #[test]
    fn r628ji_522dc0_weight_chain() {
        assert_eq!(obs("522DC0.87B1B4"), [0; 7]);
        assert_eq!(obs("522DC0.87B1B8"), [0; 7]);
        assert_eq!(R628JI_522DC0_KIND_MAX, 3);
        // chain 0(w10) -> 1(w30) -> 2(w20), all bucket 0 via (w-0)*0.01 = 0.
        let mut nodes = [
            R628Ji522Node {
                kind: 0,
                weight: 10.0,
                next: 1,
            },
            R628Ji522Node {
                kind: 0,
                weight: 30.0,
                next: 2,
            },
            R628Ji522Node {
                kind: 0,
                weight: 20.0,
                next: R628JI_522DC0_NONE,
            },
        ];
        let mut buckets = [[R628JI_522DC0_NONE; 2]; 8];
        assert_eq!(
            r628ji_522dc0_model(&mut nodes, 0, 0.0, 0.01, &mut buckets),
            R628JI_522DC0_NONE
        );
        assert_eq!(buckets[0][0], 0);
        assert_eq!(buckets[0][1], 1);
        let mut order = Vec::new();
        let mut p = buckets[0][0];
        while p != R628JI_522DC0_NONE {
            order.push((p, nodes[p].weight));
            p = nodes[p].next;
        }
        assert_eq!(order, vec![(0, 10.0), (2, 20.0), (1, 30.0)]);
        // buckets by (int)((weight-a2)*a3): weights 1,2,5 with a2=1,a3=0.5 ->
        // 0,0,2.  Node 2 has kind 3 (accepted), node 0 has kind 4 (skipped).
        let mut nodes = [
            R628Ji522Node {
                kind: 4,
                weight: 1.0,
                next: 1,
            },
            R628Ji522Node {
                kind: 3,
                weight: 2.0,
                next: 2,
            },
            R628Ji522Node {
                kind: 0,
                weight: 5.0,
                next: R628JI_522DC0_NONE,
            },
        ];
        let mut buckets = [[R628JI_522DC0_NONE; 2]; 8];
        assert_eq!(
            r628ji_522dc0_model(&mut nodes, 0, 1.0, 0.5, &mut buckets),
            R628JI_522DC0_NONE
        );
        assert_eq!(buckets[0], [1, 1]); // 2.0 is node 1 only; kind==3 accepted
        assert_eq!(buckets[2], [2, 2]);
        assert_eq!(buckets[1], [R628JI_522DC0_NONE; 2]); // kind==4 skipped
        assert_eq!(nodes[1].next, R628JI_522DC0_NONE);
        assert_eq!(nodes[2].next, R628JI_522DC0_NONE);
        // empty chain: nothing happens, returns 0.
        let mut buckets = [[R628JI_522DC0_NONE; 2]; 1];
        let mut no_nodes: [R628Ji522Node; 0] = [];
        assert_eq!(
            r628ji_522dc0_model(&mut no_nodes, R628JI_522DC0_NONE, 0.0, 1.0, &mut buckets),
            R628JI_522DC0_NONE
        );
        assert_eq!(buckets[0], [R628JI_522DC0_NONE; 2]);
    }

    #[test]
    fn r628ji_558680_recv_window() {
        assert_eq!(obs("558680.5C3A24")[0], 0x00B4_0FE0);
        assert_eq!(obs("558680.5C3A24")[3], 0x028F_0FE0);
        assert!(obs("558680.5C3A24").iter().all(|&v| v != 0));
        assert_eq!(R628JI_558680_WSAEWOULDBLOCK, 10035);
        let base = R628Ji558Input {
            first: 2,
            err_first: 0,
            header_len: 10,
            limit: 100,
            second: 12,
            err_last: 0,
            cb: true,
            handler_ret: true,
            consume: 12,
        };
        let mut tr = Vec::new();
        assert_eq!(r628ji_558680_model(&base, &mut tr), 0);
        assert_eq!(
            tr,
            vec!["lock", "peek2", "callback", "handler", "consume", "unlock"]
        );
        // WSAEWOULDBLOCK on the first peek is not a failure: first=-1 and
        // WSAGetLastError==10035 behaves like a short peek (returns 0, no peek2).
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    first: -1,
                    err_first: 10035,
                    ..base
                },
                &mut tr
            ),
            0
        );
        assert_eq!(tr, vec!["lock", "unlock"]);
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    first: -1,
                    err_first: 10060,
                    ..base
                },
                &mut tr
            ),
            1
        );
        assert_eq!(
            r628ji_558680_model(&R628Ji558Input { first: 0, ..base }, &mut tr),
            1
        );
        assert_eq!(
            r628ji_558680_model(&R628Ji558Input { first: 1, ..base }, &mut tr),
            0
        );
        // declared length above the u16 limit at [*(a2+0x14)+4] -> fail, no peek2.
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    header_len: 101,
                    limit: 100,
                    ..base
                },
                &mut tr
            ),
            1
        );
        assert_eq!(tr, vec!["lock", "unlock"]);
        // second peek must equal len+2 for callback/handler; a positive short read
        // is still a 0 result, just without processing.
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(&R628Ji558Input { second: 11, ..base }, &mut tr),
            0
        );
        assert_eq!(tr, vec!["lock", "peek2", "unlock"]);
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(&R628Ji558Input { second: 0, ..base }, &mut tr),
            1
        );
        assert_eq!(tr, vec!["lock", "peek2", "unlock"]);
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    second: -1,
                    err_last: 10035,
                    ..base
                },
                &mut tr
            ),
            0
        );
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    second: -1,
                    err_last: 10060,
                    ..base
                },
                &mut tr
            ),
            1
        );
        // callback gate and handler gate.
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    cb: false,
                    handler_ret: false,
                    ..base
                },
                &mut tr
            ),
            0
        );
        assert_eq!(tr, vec!["lock", "peek2", "handler", "unlock"]);
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    handler_ret: false,
                    ..base
                },
                &mut tr
            ),
            0
        );
        assert!(!tr.contains(&"consume"));
        // handler returns non-zero -> consume recv; its 0/-1 error result decides.
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(&R628Ji558Input { consume: 0, ..base }, &mut tr),
            1
        );
        assert!(tr.contains(&"consume"));
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    consume: 12,
                    ..base
                },
                &mut tr
            ),
            0
        );
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    consume: -1,
                    err_last: 10035,
                    ..base
                },
                &mut tr
            ),
            0
        );
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    consume: -1,
                    err_last: 10060,
                    ..base
                },
                &mut tr
            ),
            1
        );
        // boundary lengths: 0 and 65535 both allowed when <= limit.
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    header_len: 0,
                    second: 2,
                    ..base
                },
                &mut tr
            ),
            0
        );
        let mut tr = Vec::new();
        assert_eq!(
            r628ji_558680_model(
                &R628Ji558Input {
                    header_len: 65535,
                    limit: 65535,
                    second: 65537,
                    ..base
                },
                &mut tr
            ),
            0
        );
        assert!(tr.contains(&"callback"));
    }
}
