//! Round 630 Batch JV -- dump-numeric alignment of 12 functions (407..414 B, callers=2).
//!
//! All twelve code ranges were hashed through the shared toolkit
//! (`tools/research/dump_align_kit.py`: `kit.load()`, `kit.code_pin(ea, size)`), and the
//! dumped globals below were read through its ranges mapping (`kit.row` / `write_ledger`).
//! Eleven ranges are byte-identical in 7/7 dumps (total 4523 B).  `sub_51B890` is
//! identical in six dumps; the `pause` snapshot replaced its five-byte prologue with
//! `e9 6f 63 d1 0b` (an entry jmp patch), leaving 403 identical bytes.  That one
//! exception is kept explicit in the pin table and tests.
//!
//! The executable models are pure and table-driven: popped-fpu/side-effect order is a
//! separate event stream, so branch order, arithmetic and dumped values can be checked
//! without the retail binary.  Field offsets and constants were cross-checked against
//! the instruction stream (ml32) because Hex-Rays dropped several custom-convention
//! arguments in these functions.

#![allow(dead_code)]

pub const R630JV_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R630JvFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R630JV_FUNCS: [R630JvFn; 12] = [
    R630JvFn {
        name: "sub_4A67B0",
        ea: 0x004A_67B0,
        size: 407,
        sha256: "7e8232b12c942e480c6ffd98338498d8c21f3c68c0784ddea4668b98cb68e98d",
        fnv64: 0x5394_A745_8AA4_D968,
        semantic: "if 4AA050(this)==0 -> 0; 7C4CE4!=741474 -> 9; 4A66C0; 74142C+=4, 5354F0(74142C,1.0) with 5B8A42/5B8A54[7C4CE4]>>16 and 741458>>16; ring=(741478+16)%512, t=ring>=256?511-ring:ring; if 526220&&741428 { ++741470; <5 => word[741458]=4A6950(741456>>16,count-1); 741464=741468=0; count<=5B8B88[idx] => 526230 }; 741428=1; if 0<count<=limit && word[74142e+2*count]!=0 => 536110((t<<24)+FFFFFF, {74142c,741434,74143c}[count]>>16); 526220 -> 4A6410 store 741428; return 0",
        test: "r630jv_4a67b0_ring_and_retry",
    },
    R630JvFn {
        name: "sub_417BC0",
        ea: 0x0041_7BC0,
        size: 408,
        sha256: "6eae0534956f64b7f490380fbde995fbebcdef7cd8c0f919f45522e50d652ee1",
        fnv64: 0xAB8C_3DCD_7565_1BA7,
        semantic: "41AFD0, 416FE0; word[+77E]: bit5 -> dword[+510]=0x41200000(10.0) else 0; bit6 -> dword[+514]=10.0 else 0; byte[+453]=(word>>7)&0xF; bit4 -> byte[+451]=FF else 0; v8=5470C0(+14,+160); v11=(float)i32[*(+474)+178]; v13=(float)i32[*(+474)+174]; v9=min-threshold: v8*float[+478+4*byte453]*v11 > v13 ? that : v13; dword[+4E0]=(int)v9; if dword[+7C8]!=dword[+778]: (byte[+77F]&8)==0 || dword[+470]!=0 ? +7C8=+778, return it : return 417100(this)",
        test: "r630jv_417bc0_flag_derivation",
    },
    R630JvFn {
        name: "sub_51B890",
        ea: 0x0051_B890,
        size: 408,
        sha256: "705486716cf6d9d899eaca8315477b0d3250be95c31dbe2d758552185c9ac13c",
        fnv64: 0xEE13_EA0A_6D9B_E50F,
        semantic: "zero 853B18/1C/24/2C/30/34/40/3C/74/58/5C/14, copy dword block 7C3C04->853B9C; 853B64=(7C4BF4!=3 || byte7C4CB2!=0)?512:320; 4F7340; if 82581C==0: alloc 519240(8,798),519240(?,177), 519300(obj,44E150), 4F7340 x8 around 46F5E0,445560,461260,5229A0,431490,4C03B0; 40A2C0,40CD10,41D3C0,4194E0,(7C4BF4==3?414370),4168C0,526AB0,52ADF0,429D50,492E50,439290,511690; else return 4F7340 result",
        test: "r630jv_51b890_globals_init",
    },
    R630JvFn {
        name: "sub_4917F0",
        ea: 0x0049_17F0,
        size: 410,
        sha256: "e09c8e80a4563a0c5132ece6e6adbb40c0a3a7e29b65bf64add4329e9f893088",
        fnv64: 0x4CEB_DC4A_1144_2D95,
        semantic: "v8=0; retry<=9998: v9=9999; i=word[a1+18]; entry=dword_68DB34+280*i; entry[0]==0 -> v8=v9 retry; v10=entry[2]|(!sub_490340(entry,a2)); v10&0x89 skip; entry[0E]>>16 != v8 -> if >v8 && <v9 v9=that, skip; need entry[24]>>16<821B34<entry[24]+entry[2A] (all >>16, strict upper) and entry[26]>>16<821B30<entry[26]+entry[28] (same); return i-(dword[a1+16]>>16); if word[a1+18]!=that-return && (v10&81)==0 notify 42E0F0(24,7F,821B34)",
        test: "r630jv_4917f0_slot_scan",
    },
    R630JvFn {
        name: "sub_4F1F70",
        ea: 0x004F_1F70,
        size: 410,
        sha256: "bb825ea391456d70f489e8f6e5e6a76b3f396d270f6f311189d626668347e8dc",
        fnv64: 0x1977_57F5_D7AD_B0E8,
        semantic: "if 826518!=3 ->0; word82650C==0 -> 4FBF40; v7=0; if 82651C!=2: for i<7 if dword[826168+112i]==0 && dword[826154+112i]!=0 -> 4F2540, v7=1; loop { if 4F2EA0()!=0 break; if 4E5420(824444,0,stack)==0 return 0; i=first 0..8 with [826168+112i]==0; 8244D8=9E6D54+640; v=4F24A0(i); if 82651C==2 || 557AE0(v,250,823D48,7)!=0: ++word[826568], v7=1, 4FC3F0(v) else 4F2CA0; 8244D8=0FFFFFFF }; v7|=word[8264C2]; if (v7&FFFF)!=0 4FBBF0; return (i16)v7",
        test: "r630jv_4f1f70_slot_cycle",
    },
    R630JvFn {
        name: "sub_5133E0",
        ea: 0x0051_33E0,
        size: 410,
        sha256: "4674e4789faf3d4dc1d9156b027c057b54824385295e91853802a43b7f8f9044",
        fnv64: 0xFFB8_2EC8_A965_8030,
        semantic: "if 8290A0!=0 return 853B5C; v1=max(0,853B5C-853B64); v3=v1/120; if v3>=299 return v3; for i<word661A60: ptr=661A88[i], v6=0; v5=13..: while --v5!=0 && v6==0 switch: 11 byte[+1F8]&1 && dword[+2AC]==3; 10 override=8524F8[i] nonzero -> v6=it, clear; 9 43E1D0(byte[+1EC]&1)!=-1; 8 -> v6=8 (unconditional => 7/6 unreachable); 7 +92C!=0; 6 word[+1A4]>20; if v6>dword[848E98+64*v3+4*i] store; return i(count)",
        test: "r630jv_5133e0_priority_scan",
    },
    R630JvFn {
        name: "sub_435A30",
        ea: 0x0043_5A30,
        size: 411,
        sha256: "cf40c74287e9ba3c398db3cc769364292a90a1abbf3e1cdc9c4e21383eb1699d",
        fnv64: 0x5B45_6583_07A8_53B0,
        semantic: "for i<6: if dword[a3+4i]!=0: out[8i]=a3[i]; *dword[a1[i]]=0; out[8i+4]=a1[i]; else out[8i]=qword829058(0); a3[i]=a1[i]=0; 523520(86FAA0), 523520(86FAA8), 523520(86FAAC), 523520(86FAA4), 5237A0(out[2C],out[28],86FA8C), 5237A0(out[24],out[20],86FA8C), 523810(qword829058), 5234E0; zero out+0,+8,+18,+10,+20,+28 qwords to 829058; return 510CD0(eax_arg=original eax, edx=&local[-1C], 0.0)",
        test: "r630jv_435a30_swap_zero",
    },
    R630JvFn {
        name: "sub_4BCDA0",
        ea: 0x004B_CDA0,
        size: 413,
        sha256: "95f7c262de817e9abab535391ae4924b43169fbb4a1af4d626fbf1dc8fd025a0",
        fnv64: 0xB8A3_C834_5CA5_10F8,
        semantic: "count=dword[a1+60]>>16; loop1 i<count: local=[a1+0e]+word[a1+60] incremented by word[a1+60] each miss; 4EC990(&local)!=0 -> 4A5850(0,(dword[a1+a0]>>16)+i,0,0); null -> break to loop2; field+2AC!=4 -> return 1; ==4 -> break; if 7C4BF4==3 return 0; loop2 same with a1+5c/+5e locals and 4A5850 hit !=null -> return 2; else 0",
        test: "r630jv_4bcda0_racer_loop",
    },
    R630JvFn {
        name: "sub_505A60",
        ea: 0x0050_5A60,
        size: 413,
        sha256: "032aabfd78d4efd0fc51be61a2ba0d6fab2c3bceba31499021aab94089f4781f",
        fnv64: 0x30A6_F7F9_77B2_384E,
        semantic: "488FB0(a1); 4510F0(0,&7C4CDC,&v13,0)!=0: 473450,472590,4896D0(a1,0,0,ptr); 489410; 4891C0(handle,366); 475E70->4892C0(1,n); for i=1..3 (ecx=1 survives 4892C0): 489410; 530080(1BE); sprintf(\"%s %d\",name,i); 489200(text,0); if v14[1]<i -> 489200(\"-\",1) else 475E20(i)->4892C0(1,n); then 489410 x2, 4891C0(handle,364), 4520B0 float -> 4892C0(1,float); return last result",
        test: "r630jv_505a60_rows",
    },
    R630JvFn {
        name: "sub_57E9C0",
        ea: 0x0057_E9C0,
        size: 413,
        sha256: "10ce5e9bc240702562a2cbed8c5d115deae3976b2cf3771c7f92e76cef5c6225",
        fnv64: 0x646E_2802_2667_C066,
        semantic: "null ->0; p=2, if BE16(data[0..2])==0x47FB p=5; size=BE24(p) (3 bytes); marker[data[p+3]]=1; count=data[p+4]; for count: marker[sym]=FF, lo[sym]=next, hi[sym]=next; loop: sym=data[q++], marker 0 -> literal emit; marker<0 -> 57E970(lo[sym]), 57E970(hi[sym]); marker>0 -> b=data[q++], b==0 -> end, else emit b; return size; globals A1E310/A1E314/A1E318/A1E31C/A1E320 point to out/lo/cursor/hi/marker",
        test: "r630jv_57e9c0_decode",
    },
    R630JvFn {
        name: "sub_4456E0",
        ea: 0x0044_56E0,
        size: 414,
        sha256: "042016f3903925568c216a3fbb856ade9ce102da6f5921e744b1733f94f038fc",
        fnv64: 0x67C1_CCA9_B3A5_9793,
        semantic: "if 7C4D30&2: id=7C4D34; <15 -> \"%straffic\\%s\\%s.viv\" (idx=id+0x32); <=20 -> \"%straffic\\pursuit\\%s\\%s.viv\" (idx=id+0x1E3); >20 -> \"%sknoc\\car.viv\"; else id=dword[a1+14]: 0..49 -> 472690(id,buf) then append \"\\%s.viv\" with 472780(id); 500..599 -> \"%straffic\\pursuit...\"; else -> \"%straffic...\"; base=4FC9D0(4), names 472720(idx)/472780(idx); return dword_661A5C=548540(buf,0x10)",
        test: "r630jv_4456e0_path_select",
    },
    R630JvFn {
        name: "sub_4A49B0",
        ea: 0x004A_49B0,
        size: 414,
        sha256: "202753e476fbf1dc22f950bcf6986356d25914eccc71a95ef4e28ecea0a33e03",
        fnv64: 0x954F_2370_A362_3EE3,
        semantic: "if 7C4BF4==2: 4A5700(this,1); for i<741404: r=4A5850(0,i), if r && byte[r+1F8]&80 -> dword[r+2AC]=2; 4A5700(2,1); p=4A5850(0,0); if p: v=p[+230]+60; for j<n: r=4A5850(2,j), if r dword[r+230]=++v; for k<n: r=4A5850(4,k), if r dword[r+230]=++v; 4A5700(0,1); for m=1,idx<741404: r=4A5850(0,idx), if r dword[r+2A4]=m; return idx",
        test: "r630jv_4a49b0_field_assign",
    },
];

pub const R630JV_TOTAL_BYTES: u32 = 4931;
/// Eleven ranges: 7/7 dumps identical.  `sub_51B890` is 6/7 (pause entry jmp).
pub const R630JV_PIN_DUMPS_AGREE: u8 = 7;
pub const R630JV_PIN_FUNCS_7_OF_7: u8 = 11;
pub const R630JV_51B890_SAME_DUMPS: u8 = 6;
pub const R630JV_51B890_PAUSE_ENTRY_JMP: [u8; 5] = [0xE9, 0x6F, 0x63, 0xD1, 0x0B];
pub const R630JV_51B890_PAUSE_SHA256: &str =
    "7439f0446d6b6e7809f1bf2c4a52edde1c51f690e42217023da9d5e6f3c982c4";
pub const R630JV_51B890_PAUSE_FNV64: u64 = 0xA8EB_9CC7_2164_694B;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R630JV_DUMPS)
// ---------------------------------------------------------------------------

pub struct R630JvU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R630JV_U32_OBS: &[R630JvU32Obs] = &[
    R630JvU32Obs {
        label: "4A67B0.5B8B88",
        ea: 0x005B8B88,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R630JvU32Obs {
        label: "4A67B0.5B8A42",
        ea: 0x005B8A42,
        vals: [
            0x00CE0059, 0x00CE0059, 0x00CE0059, 0x00CE0059, 0x00CE0059, 0x00CE0059, 0x00CE0059,
        ],
    },
    R630JvU32Obs {
        label: "4A67B0.5B8A54",
        ea: 0x005B8A54,
        vals: [
            0x01150222, 0x01150222, 0x01150222, 0x01150222, 0x01150222, 0x01150222, 0x01150222,
        ],
    },
    R630JvU32Obs {
        label: "4A67B0.7C4CE4",
        ea: 0x007C4CE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4A67B0.741474",
        ea: 0x00741474,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4A67B0.741478",
        ea: 0x00741478,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4A67B0.741428",
        ea: 0x00741428,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4A67B0.741470",
        ea: 0x00741470,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4A67B0.741458",
        ea: 0x00741458,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4A67B0.7C3C10",
        ea: 0x007C3C10,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "51B890.853B30",
        ea: 0x00853B30,
        vals: [
            0x0000022E, 0x000001D1, 0x000001D3, 0x0000029C, 0x000002A1, 0, 0x000001D7,
        ],
    },
    R630JvU32Obs {
        label: "51B890.7C3C04",
        ea: 0x007C3C04,
        vals: [
            0x000018A4, 0x000018A4, 0x000018A4, 0x000018A4, 0x000018A4, 0x000018A4, 0x000018A4,
        ],
    },
    R630JvU32Obs {
        label: "51B890.7C4BF4",
        ea: 0x007C4BF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "51B890.7C4CB2",
        ea: 0x007C4CB2,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JvU32Obs {
        label: "51B890.82581C",
        ea: 0x0082581C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "51B890.853B64",
        ea: 0x00853B64,
        vals: [
            0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0, 0x00000200,
        ],
    },
    R630JvU32Obs {
        label: "51B890.853B18",
        ea: 0x00853B18,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4917F0.821B34",
        ea: 0x00821B34,
        vals: [
            0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000000CA, 0x00000067,
        ],
    },
    R630JvU32Obs {
        label: "4917F0.821B30",
        ea: 0x00821B30,
        vals: [
            0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x00000167, 0x00000038,
        ],
    },
    R630JvU32Obs {
        label: "4917F0.68DB34",
        ea: 0x0068DB34,
        vals: [4, 4, 4, 4, 4, 6, 4],
    },
    R630JvU32Obs {
        label: "4917F0.68DB3C",
        ea: 0x0068DB3C,
        vals: [
            0x00000048, 0x00000048, 0x00000048, 0x00000048, 0x00000048, 0x00000040, 0x00000048,
        ],
    },
    R630JvU32Obs {
        label: "4917F0.68DB42",
        ea: 0x0068DB42,
        vals: [
            0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0006005A, 0x0000000A,
        ],
    },
    R630JvU32Obs {
        label: "4917F0.68DB58",
        ea: 0x0068DB58,
        vals: [
            0x000A0001, 0x000A0001, 0x000A0001, 0x000A0001, 0x000A0001, 0x005A0000, 0x000A0001,
        ],
    },
    R630JvU32Obs {
        label: "4917F0.68DB5A",
        ea: 0x0068DB5A,
        vals: [
            0x0140000A, 0x0140000A, 0x0140000A, 0x0140000A, 0x0140000A, 0x0006005A, 0x0140000A,
        ],
    },
    R630JvU32Obs {
        label: "4917F0.68DB5C",
        ea: 0x0068DB5C,
        vals: [
            0x00640140, 0x00640140, 0x00640140, 0x00640140, 0x00640140, 0x00990006, 0x00640140,
        ],
    },
    R630JvU32Obs {
        label: "4F1F70.826518",
        ea: 0x00826518,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4F1F70.82650C",
        ea: 0x0082650C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R630JvU32Obs {
        label: "4F1F70.82651C",
        ea: 0x0082651C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4F1F70.826168",
        ea: 0x00826168,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4F1F70.826154",
        ea: 0x00826154,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4F1F70.824444",
        ea: 0x00824444,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4F1F70.9E6D54",
        ea: 0x009E6D54,
        vals: [
            0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650,
        ],
    },
    R630JvU32Obs {
        label: "4F1F70.826566",
        ea: 0x00826566,
        vals: [
            0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000,
        ],
    },
    R630JvU32Obs {
        label: "4F1F70.8264C2",
        ea: 0x008264C2,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4F1F70.8244D8",
        ea: 0x008244D8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "5133E0.853B5C",
        ea: 0x00853B5C,
        vals: [
            0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0, 0x000001D6,
        ],
    },
    R630JvU32Obs {
        label: "5133E0.853B64",
        ea: 0x00853B64,
        vals: [
            0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0, 0x00000200,
        ],
    },
    R630JvU32Obs {
        label: "5133E0.8290A0",
        ea: 0x008290A0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "5133E0.661A60",
        ea: 0x00661A60,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R630JvU32Obs {
        label: "5133E0.661A88",
        ea: 0x00661A88,
        vals: [
            0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0, 0x00661D98,
        ],
    },
    R630JvU32Obs {
        label: "5133E0.8524F8",
        ea: 0x008524F8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "5133E0.848E98",
        ea: 0x00848E98,
        vals: [
            0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C, 0, 0x0000000C,
        ],
    },
    R630JvU32Obs {
        label: "435A30.829058",
        ea: 0x00829058,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "435A30.86FAA0",
        ea: 0x0086FAA0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "435A30.86FAA4",
        ea: 0x0086FAA4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "435A30.86FAA8",
        ea: 0x0086FAA8,
        vals: [
            0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0, 0x41200000,
        ],
    },
    R630JvU32Obs {
        label: "435A30.86FAAC",
        ea: 0x0086FAAC,
        vals: [
            0x40C00000, 0x40C00000, 0x40C00000, 0x40C00000, 0x40C00000, 0, 0x40C00000,
        ],
    },
    R630JvU32Obs {
        label: "435A30.86FA8C",
        ea: 0x0086FA8C,
        vals: [
            0x40800000, 0x40800000, 0x40800000, 0x40800000, 0x40800000, 0, 0x40800000,
        ],
    },
    R630JvU32Obs {
        label: "4BCDA0.7C4BF4",
        ea: 0x007C4BF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "505A60.7C4CDC",
        ea: 0x007C4CDC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "505A60.59E082",
        ea: 0x0059E082,
        vals: [
            0x7325002D, 0x7325002D, 0x7325002D, 0x7325002D, 0x7325002D, 0x7325002D, 0x7325002D,
        ],
    },
    R630JvU32Obs {
        label: "505A60.59E07C",
        ea: 0x0059E07C,
        vals: [
            0x25207325, 0x25207325, 0x25207325, 0x25207325, 0x25207325, 0x25207325, 0x25207325,
        ],
    },
    R630JvU32Obs {
        label: "57E9C0.A1E310",
        ea: 0x00A1E310,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "57E9C0.A1E314",
        ea: 0x00A1E314,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "57E9C0.A1E318",
        ea: 0x00A1E318,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "57E9C0.A1E31C",
        ea: 0x00A1E31C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "57E9C0.A1E320",
        ea: 0x00A1E320,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4456E0.7C4D30",
        ea: 0x007C4D30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4456E0.7C4D34",
        ea: 0x007C4D34,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4456E0.661A5C",
        ea: 0x00661A5C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4A49B0.7C4BF4",
        ea: 0x007C4BF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JvU32Obs {
        label: "4A49B0.741404",
        ea: 0x00741404,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
];

// ---------------------------------------------------------------------------
// String / constant observations (pinned dumps; bytes of the retail strings)
// ---------------------------------------------------------------------------

pub const R630JV_4A67B0_RING_MOD: u32 = 512;
pub const R630JV_4A67B0_RING_HALF: u32 = 256;
pub const R630JV_4A67B0_RING_STEP: u32 = 16;
pub const R630JV_4A67B0_COUNT_LIMIT: u32 = 5;
pub const R630JV_4A67B0_ALPHA_MASK: u32 = 0x00FF_FFFF;
pub const R630JV_4A67B0_FIXED_ONE: u32 = 0x3F80_0000;
pub const R630JV_4A67B0_STRIDE: u32 = 4;

pub const R630JV_417BC0_TEN_BITS: u32 = 0x4120_0000; // 1092616192 (10.0)
pub const R630JV_417BC0_FIELD_1918: u32 = 0x77E;
pub const R630JV_417BC0_FIELD_1919: u32 = 0x77F;
pub const R630JV_417BC0_FIELD_1107: u32 = 0x453;
pub const R630JV_417BC0_FIELD_1105: u32 = 0x451;
pub const R630JV_417BC0_FIELD_1296: u32 = 0x510;
pub const R630JV_417BC0_FIELD_1300: u32 = 0x514;
pub const R630JV_417BC0_FIELD_1140: u32 = 0x474;
pub const R630JV_417BC0_FIELD_1136: u32 = 0x470;
pub const R630JV_417BC0_FIELD_1248: u32 = 0x4E0;
pub const R630JV_417BC0_FIELD_1912: u32 = 0x778;
pub const R630JV_417BC0_FIELD_1992: u32 = 0x7C8;
pub const R630JV_417BC0_FIELD_1144: u32 = 0x478;
pub const R630JV_417BC0_RATIO: u32 = 0x174;
pub const R630JV_417BC0_BASE: u32 = 0x178;

pub const R630JV_51B890_COPY_SRC: u32 = 0x7C3C04;
pub const R630JV_51B890_COPY_DST: u32 = 0x853B9C;
pub const R630JV_51B890_CAPTURE_512: u32 = 512;
pub const R630JV_51B890_CAPTURE_320: u32 = 320;
pub const R630JV_51B890_ALLOC_A: u32 = 0x31E; // 798
pub const R630JV_51B890_ALLOC_B: u32 = 0xB1; // 177

pub const R630JV_4917F0_STRIDE: u32 = 280;
pub const R630JV_4917F0_OUTER_LIMIT: i32 = 9999;
pub const R630JV_4917F0_ACTIVE_MASK: u32 = 0x89;
pub const R630JV_4917F0_NOTIFY_MASK: u32 = 0x81;
pub const R630JV_4917F0_NOTIFY_A: u32 = 36; // 0x24
pub const R630JV_4917F0_NOTIFY_B: u32 = 127; // 0x7F
pub const R630JV_4917F0_OFF_HI: u32 = 0xE;
pub const R630JV_4917F0_OFF_X0: u32 = 0x24;
pub const R630JV_4917F0_OFF_Y0: u32 = 0x26;
pub const R630JV_4917F0_OFF_Y1: u32 = 0x28;
pub const R630JV_4917F0_OFF_X1: u32 = 0x2A;

pub const R630JV_4F1F70_SLOT_STRIDE: u32 = 112; // 0x70
pub const R630JV_4F1F70_SLOT_COUNT: u32 = 8;
pub const R630JV_4F1F70_INIT_SLOTS: u32 = 7;
pub const R630JV_4F1F70_TIMEOUT: u32 = 250; // 0xFA
pub const R630JV_4F1F70_TIMER_ADD: u32 = 640; // 0x280
pub const R630JV_4F1F70_TIMER_IDLE: u32 = 0x0FFF_FFFF;

pub const R630JV_5133E0_DIV: i32 = 120; // 0x78
pub const R630JV_5133E0_LIMIT: i32 = 299; // 0x12B
pub const R630JV_5133E0_CASES: i32 = 13;
pub const R630JV_5133E0_TABLE_STRIDE: i32 = 16; // 64 bytes

pub const R630JV_435A30_COUNT: usize = 6;
pub const R630JV_435A30_FLOAT_A: u32 = 0x86FAA0;
pub const R630JV_435A30_FLOAT_A4: u32 = 0x86FAA4;
pub const R630JV_435A30_FLOAT_A8: u32 = 0x86FAA8;
pub const R630JV_435A30_FLOAT_AC: u32 = 0x86FAAC;
pub const R630JV_435A30_FLOAT_8C: u32 = 0x86FA8C;

pub const R630JV_4BCDA0_FIELDS: [u32; 7] = [0x58, 0x5A, 0x5C, 0x5E, 0x60, 0xA0, 0xA8];
pub const R630JV_4BCDA0_EQL: u32 = 4;

pub const R630JV_505A60_TAG_366: u32 = 0x16E;
pub const R630JV_505A60_TAG_364: u32 = 0x16C;
pub const R630JV_505A60_NAME_ID: u32 = 0x1BE;
pub const R630JV_505A60_ROWS: u32 = 4;
pub const R630JV_505A60_FIRST_ROW: u32 = 1;
pub const R630JV_505A60_FMT_EA: u32 = 0x59E07C;
pub const R630JV_505A60_FMT: &[u8] = b"%s %d\0";
pub const R630JV_505A60_DASH_EA: u32 = 0x59E082;
pub const R630JV_505A60_DASH: &[u8] = b"-\0";

pub const R630JV_57E9C0_MAGIC: u32 = 18427; // 0x47FB
pub const R630JV_57E9C0_MARKER_LITERAL: i8 = 0;
pub const R630JV_57E9C0_MARKER_ESCAPE: i8 = 1;
pub const R630JV_57E9C0_MARKER_DICT: i8 = -1;

pub const R630JV_4456E0_D30: u32 = 0x7C4D30;
pub const R630JV_4456E0_D34: u32 = 0x7C4D34;
pub const R630JV_4456E0_D34_SPLIT: u32 = 15;
pub const R630JV_4456E0_D34_PURSUIT_END: u32 = 20;
pub const R630JV_4456E0_D34_SS_ADD: u32 = 0x32;
pub const R630JV_4456E0_D34_PURSUIT_ADD: u32 = 0x1E3;
pub const R630JV_4456E0_OBJ_SS_END: i32 = 49;
pub const R630JV_4456E0_OBJ_PURSUIT_START: i32 = 500;
pub const R630JV_4456E0_OBJ_PURSUIT_END: i32 = 599;
pub const R630JV_4456E0_HANDLE_TAG: u32 = 0x10;
pub const R630JV_4456E0_RESULT: u32 = 0x661A5C;
pub const R630JV_4456E0_FMT_SS_EA: u32 = 0x592FDE;
pub const R630JV_4456E0_FMT_PURSUIT_EA: u32 = 0x592FF2;
pub const R630JV_4456E0_FMT_KNOC_EA: u32 = 0x59300E;
pub const R630JV_4456E0_FMT_SHORT_TAIL: &[u8] = b"\\%s.viv\0";
pub const R630JV_4456E0_PATH_SS: &str = "%straffic\\%s\\%s.viv";
pub const R630JV_4456E0_PATH_PURSUIT: &str = "%straffic\\pursuit\\%s\\%s.viv";
pub const R630JV_4456E0_PATH_KNOC: &str = "%sknoc\\car.viv";

pub const R630JV_4A49B0_MODE2: u32 = 2;
pub const R630JV_4A49B0_RACER_FIELD_1F8: u32 = 0x1F8;
pub const R630JV_4A49B0_RACER_FIELD_230: u32 = 0x230;
pub const R630JV_4A49B0_RACER_FIELD_2A4: u32 = 0x2A4;
pub const R630JV_4A49B0_RACER_FIELD_2AC: u32 = 0x2AC;
pub const R630JV_4A49B0_INIT_ADD: u32 = 60;
pub const R630JV_4A49B0_FLAG_BIT: u8 = 0x80;

// ---------------------------------------------------------------------------
// Pure models (table-driven; no retail binary or dump access)
// ---------------------------------------------------------------------------

// --- sub_4A67B0 --------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R630Jv4aState {
    pub d74142c: u32,
    pub d741478: u32,
    pub d741428: u32,
    pub d741470: u32,
    pub d741464: u32,
    pub d741468: u32,
    pub w741458: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jv4aIn {
    pub a050: bool,
    pub sp220: bool,
    pub s6950: u16,
    pub s6410: u32,
    pub entry_nonzero: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jv4aEv {
    S4A66C0,
    S5354F0(u32),
    S4A6950,
    S526230,
    S536110,
    S526220,
    S4A6410,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jv4aOut {
    pub ret: u32,
    pub tri: u32,
    pub events: Vec<R630Jv4aEv>,
}

pub fn r630jv_4a67b0_model(
    s: &mut R630Jv4aState,
    i: &R630Jv4aIn,
    d7c4ce4: u32,
    d741474: u32,
    limit: u32,
) -> R630Jv4aOut {
    let mut ev = Vec::new();
    if !i.a050 {
        return R630Jv4aOut {
            ret: 0,
            tri: 0,
            events: ev,
        };
    }
    if d7c4ce4 != d741474 {
        return R630Jv4aOut {
            ret: 9,
            tri: 0,
            events: ev,
        };
    }
    ev.push(R630Jv4aEv::S4A66C0);
    s.d74142c = s.d74142c.wrapping_add(4);
    ev.push(R630Jv4aEv::S5354F0(s.d74142c));
    let v2 = (s.d741478 + R630JV_4A67B0_RING_STEP) % R630JV_4A67B0_RING_MOD;
    s.d741478 = v2;
    let tri = if v2 >= R630JV_4A67B0_RING_HALF {
        511 - v2
    } else {
        v2
    };
    if i.sp220 && s.d741428 != 0 {
        s.d741470 = s.d741470.wrapping_add(1);
        if s.d741470 < R630JV_4A67B0_COUNT_LIMIT {
            s.w741458 = i.s6950;
            ev.push(R630Jv4aEv::S4A6950);
        }
        s.d741468 = 0;
        s.d741464 = 0;
        if s.d741470 <= limit {
            ev.push(R630Jv4aEv::S526230);
        }
    }
    s.d741428 = 1;
    if s.d741470 <= limit && s.d741470 > 0 {
        if i.entry_nonzero {
            ev.push(R630Jv4aEv::S536110);
        }
        ev.push(R630Jv4aEv::S526220);
        s.d741428 = i.s6410;
        ev.push(R630Jv4aEv::S4A6410);
    }
    R630Jv4aOut {
        ret: 0,
        tri,
        events: ev,
    }
}

// --- sub_417BC0 --------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R630Jv417In {
    pub a1: u32,
    pub word1918: u16,
    pub byte1919: u8,
    pub f1136: u32,
    pub f1140: u32,
    pub f1912: u32,
    pub f1992: u32,
    pub v8: f32,
    pub n372: i32,
    pub n376: i32,
    pub f1144: [f32; 16],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R630Jv417Out {
    pub d1296: u32,
    pub d1300: u32,
    pub b1107: u8,
    pub b1105: u8,
    pub d1248: i32,
    pub new1992: u32,
    pub ret: u32,
    pub call417100: bool,
}

pub fn r630jv_417bc0_model(i: &R630Jv417In) -> R630Jv417Out {
    let w = i.word1918;
    let d1296 = if w & 0x20 != 0 {
        R630JV_417BC0_TEN_BITS
    } else {
        0
    };
    let d1300 = if w & 0x40 != 0 {
        R630JV_417BC0_TEN_BITS
    } else {
        0
    };
    let b1107 = ((w >> 7) & 0xF) as u8;
    let b1105 = if w & 0x10 != 0 { 0xFF } else { 0 };
    // `v3 = 4 * byte[+453]` is a byte offset; the float array at +0x478 has
    // 16 entries, so the element index is exactly b1107 (0..=15).
    let v3 = b1107 as usize;
    let v8 = i.v8;
    let v11 = i.n376 as f32;
    let v13 = i.n372 as f32;
    let prod = v8 * i.f1144[v3] * v11;
    let v9 = if prod <= v13 { v13 } else { prod };
    let d1248 = v9 as i32;
    let mut new1992 = i.f1992;
    let mut ret = i.a1;
    let mut call417100 = false;
    if i.f1992 != i.f1912 {
        if (i.byte1919 & 8) == 0 || i.f1136 != 0 {
            new1992 = i.f1912;
            ret = i.f1912;
        } else {
            call417100 = true;
        }
    }
    R630Jv417Out {
        d1296,
        d1300,
        b1107,
        b1105,
        d1248,
        new1992,
        ret,
        call417100,
    }
}

// --- sub_51B890 --------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jv51Out {
    pub g64: u32,
    pub copied_first: u32,
    pub resets_zero: bool,
    pub init_branch: bool,
    pub events: Vec<&'static str>,
}

pub fn r630jv_51b890_model(d7c4bf4: u32, b7c4cb2: u8, d82581c: u32, src_first: u32) -> R630Jv51Out {
    let mut ev = vec!["4F7340"];
    let g64 = if d7c4bf4 != 3 || b7c4cb2 != 0 {
        R630JV_51B890_CAPTURE_512
    } else {
        R630JV_51B890_CAPTURE_320
    };
    let init_branch = d82581c == 0;
    if init_branch {
        ev.extend_from_slice(&[
            "519240(8,798)",
            "519240(?,177)",
            "519300(obj,44E150)",
            "4F7340",
            "46F5E0(7C4BF0)",
            "4F7340",
            "445560",
            "4F7340",
            "461260",
            "4F7340",
            "5229A0",
            "4F7340",
            "431490",
            "4F7340",
            "4C03B0",
            "4F7340",
            "40A2C0",
            "40CD10",
            "41D3C0",
            "4194E0",
            "4168C0",
            "526AB0",
            "52ADF0",
            "429D50",
            "492E50",
            "439290",
            "511690",
        ]);
        if d7c4bf4 == 3 {
            // disasm: 414370 sits between 4194E0 and 4168C0.
            let pos = ev
                .iter()
                .position(|&e| e == "4168C0")
                .expect("4168C0 in init order");
            ev.insert(pos, "414370");
        }
    }
    R630Jv51Out {
        g64,
        copied_first: src_first,
        resets_zero: true,
        init_branch,
        events: ev,
    }
}

// --- sub_4917F0 --------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jv49Entry {
    pub active: u32,
    pub val8: u32,
    pub v0e: i32,
    pub v24: i32,
    pub v26: i32,
    pub v28: i32,
    pub v2a: i32,
    pub probe_ok: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jv49Out {
    pub ret: i32,
    pub notified: bool,
    pub v8: i32,
}

pub fn r630jv_4917f0_model(
    entries: &[R630Jv49Entry],
    start_i: u32,
    delta: i32,
    b34: i32,
    b30: i32,
) -> R630Jv49Out {
    let mut v8 = 0i32;
    loop {
        if v8 >= R630JV_4917F0_OUTER_LIMIT {
            return R630Jv49Out {
                ret: -1,
                notified: false,
                v8,
            };
        }
        let mut v9 = R630JV_4917F0_OUTER_LIMIT;
        let mut i = start_i as i32;
        loop {
            if i < 0 || i as usize >= entries.len() {
                v8 = R630JV_4917F0_OUTER_LIMIT;
                break;
            }
            let e = &entries[i as usize];
            if e.active == 0 {
                v8 = v9;
                break;
            }
            let mut v10 = e.val8;
            if !e.probe_ok {
                v10 |= 1;
            }
            if v10 & R630JV_4917F0_ACTIVE_MASK != 0 {
                i += 1;
                continue;
            }
            if e.v0e != v8 {
                if e.v0e < v9 && e.v0e > v8 {
                    v9 = e.v0e;
                }
                i += 1;
                continue;
            }
            if e.v24 >= b34 {
                i += 1;
                continue;
            }
            if e.v24 + e.v2a <= b34 {
                i += 1;
                continue;
            }
            if e.v26 >= b30 {
                i += 1;
                continue;
            }
            if e.v26 + e.v28 <= b30 {
                i += 1;
                continue;
            }
            let ret = i - delta;
            let notified = start_i as i32 != ret && (v10 & R630JV_4917F0_NOTIFY_MASK) == 0;
            return R630Jv49Out { ret, notified, v8 };
        }
    }
}

// --- sub_4F1F70 --------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jv4fStep {
    Stall,
    Fail,
    Ok { slot: usize, threshold_ok: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jv4fEv {
    C4FBF40,
    C4F2540(usize),
    C4F2EA0,
    C4E5420,
    C4F24A0(usize),
    C4FC3F0,
    C4F2CA0,
    C4FBBF0,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jv4fRet {
    Value(i16),
    Delegate4FBF40,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jv4fOut {
    pub ret: R630Jv4fRet,
    pub word826568: u16,
    pub v7: u32,
    pub events: Vec<R630Jv4fEv>,
}

pub fn r630jv_4f1f70_model(
    g826518: u32,
    w82650c: u16,
    g82651c: u32,
    occupied: [bool; 8],
    pending: [bool; 7],
    word826568: u16,
    word8264c2: u16,
    steps: &[R630Jv4fStep],
) -> R630Jv4fOut {
    let mut ev = Vec::new();
    if g826518 != 3 {
        return R630Jv4fOut {
            ret: R630Jv4fRet::Value(0),
            word826568,
            v7: 0,
            events: ev,
        };
    }
    if w82650c == 0 {
        ev.push(R630Jv4fEv::C4FBF40);
        return R630Jv4fOut {
            ret: R630Jv4fRet::Delegate4FBF40,
            word826568,
            v7: 0,
            events: ev,
        };
    }
    let mut w = word826568;
    let mut v7 = 0u32;
    if g82651c != 2 {
        for i in 0..7 {
            if !occupied[i] && pending[i] {
                ev.push(R630Jv4fEv::C4F2540(i));
                v7 = 1;
            }
        }
    }
    for st in steps {
        ev.push(R630Jv4fEv::C4F2EA0);
        match *st {
            R630Jv4fStep::Stall => break,
            R630Jv4fStep::Fail => {
                ev.push(R630Jv4fEv::C4E5420);
                return R630Jv4fOut {
                    ret: R630Jv4fRet::Value(0),
                    word826568: w,
                    v7,
                    events: ev,
                };
            }
            R630Jv4fStep::Ok { slot, threshold_ok } => {
                ev.push(R630Jv4fEv::C4E5420);
                let mut cnt = 0usize;
                while cnt < 8 && occupied[cnt] {
                    cnt += 1;
                }
                ev.push(R630Jv4fEv::C4F24A0(cnt));
                let _ = slot;
                if g82651c == 2 || threshold_ok {
                    w = w.wrapping_add(1);
                    v7 = 1;
                    ev.push(R630Jv4fEv::C4FC3F0);
                } else {
                    ev.push(R630Jv4fEv::C4F2CA0);
                }
            }
        }
    }
    v7 |= word8264c2 as u32;
    if (v7 & 0xFFFF) != 0 {
        ev.push(R630Jv4fEv::C4FBBF0);
    }
    R630Jv4fOut {
        ret: R630Jv4fRet::Value(v7 as u16 as i16),
        word826568: w,
        v7,
        events: ev,
    }
}

// --- sub_5133E0 --------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jv513Entry {
    pub word420: u16,
    pub d2348: u32,
    pub byte492: u8,
    pub probe_ok: bool,
    pub byte504: u8,
    pub d684: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jv513Out {
    pub ret: i32,
    pub v3: i32,
    pub v6: Vec<i32>,
}

pub fn r630jv_5133e0_model(
    g8290a0: u32,
    g853b5c: i32,
    g853b64: i32,
    count: i32,
    entries: &[R630Jv513Entry],
    overrides: &mut [u32],
    table: &mut [i32],
) -> R630Jv513Out {
    if g8290a0 != 0 {
        return R630Jv513Out {
            ret: g853b5c,
            v3: 0,
            v6: vec![],
        };
    }
    let v1 = if g853b5c - g853b64 >= 0 {
        g853b5c - g853b64
    } else {
        0
    };
    let v3 = v1 / R630JV_5133E0_DIV;
    if v3 >= R630JV_5133E0_LIMIT {
        return R630Jv513Out {
            ret: v3,
            v3,
            v6: vec![],
        };
    }
    let mut chosen = Vec::with_capacity(count.max(0) as usize);
    for i in 0..count {
        let e = &entries[i as usize];
        let mut v6 = 0i32;
        let mut v5 = R630JV_5133E0_CASES;
        loop {
            v5 -= 1;
            if v5 == 0 || v6 != 0 {
                break;
            }
            match v5 {
                6 => {
                    if e.word420 > 0x20 {
                        v6 = 6;
                    }
                }
                7 => {
                    if e.d2348 != 0 {
                        v6 = 7;
                    }
                }
                8 => v6 = 8,
                9 => {
                    if e.probe_ok {
                        v6 = 9;
                    }
                }
                10 => {
                    if overrides[i as usize] != 0 {
                        v6 = overrides[i as usize] as i32;
                        overrides[i as usize] = 0;
                    }
                }
                11 => {
                    if (e.byte504 & 1) != 0 && e.d684 == 3 {
                        v6 = 11;
                    }
                }
                _ => {}
            }
        }
        chosen.push(v6);
        let idx = 16 * v3 as usize + i as usize;
        if idx < table.len() && v6 > table[idx] {
            table[idx] = v6;
        }
    }
    R630Jv513Out {
        ret: count.max(0),
        v3,
        v6: chosen,
    }
}

// --- sub_435A30 --------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jv435Out {
    pub out: [[u32; 2]; 6],
    /// The six slots as written during the copy loop, before the tail clears them.
    pub filled: [[u32; 2]; 6],
    pub zeroed_ptrs: Vec<u32>,
    pub events: Vec<&'static str>,
    pub ret: i32,
    pub dst_zeroed: bool,
}

pub fn r630jv_435a30_model(
    dst_vals: [u32; 6],
    src_ptrs: [u32; 6],
    zero_qword: [u32; 2],
    floats: [u32; 5],
    callee_ret: i32,
) -> R630Jv435Out {
    let mut out = [[0u32; 2]; 6];
    let mut zeroed = Vec::new();
    for i in 0..6 {
        if dst_vals[i] != 0 {
            out[i][0] = dst_vals[i];
            zeroed.push(src_ptrs[i]);
            out[i][1] = src_ptrs[i];
        } else {
            out[i] = zero_qword;
        }
    }
    let z = zero_qword;
    let mut ev = vec![
        "523520(86FAA0)",
        "523520(86FAA8)",
        "523520(86FAAC)",
        "523520(86FAA4)",
        "5237A0(2C,28,86FA8C)",
        "5237A0(24,20,86FA8C)",
        "523810(829058)",
        "5234E0",
        "510CD0",
    ];
    let _ = floats;
    // The tail rewrites all six 8-byte slots in `a2` with qword_829058.
    let filled = out;
    let out = [z; 6];
    ev.shrink_to_fit();
    R630Jv435Out {
        out,
        filled,
        zeroed_ptrs: zeroed,
        events: ev,
        ret: callee_ret,
        dst_zeroed: true,
    }
}

// --- sub_4BCDA0 --------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jv4bFields {
    pub w0e: u16,
    pub w58: u16,
    pub w5a: u16,
    pub w5c: u16,
    pub w5e: u16,
    pub d60: u32,
    pub da0: u32,
    pub wa8: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jv4bOut {
    pub ret: i32,
    pub first_iters: u32,
    pub second_iters: u32,
    pub first_local: u16,
    pub second_local: u16,
}

fn r630jv_4b_hit_get(v: &[bool], i: usize) -> bool {
    v.get(i).copied().unwrap_or(false)
}

fn r630jv_4b_racer_get(v: &[Option<u32>], i: usize) -> Option<u32> {
    v.get(i).copied().flatten()
}

pub fn r630jv_4bcda0_model(
    f: &R630Jv4bFields,
    hit1: &[bool],
    racer1: &[Option<u32>],
    hit2: &[bool],
    racer2: &[Option<u32>],
    d7c4bf4: u32,
) -> R630Jv4bOut {
    let count = (f.d60 >> 16) as i32;
    let w60lo = (f.d60 & 0xFFFF) as u16;
    let mut first_local = f.w0e.wrapping_add(w60lo);
    let mut first_iters = 0u32;
    let mut i = 0usize;
    while (i as i32) < count {
        if !r630jv_4b_hit_get(hit1, i) {
            first_local = first_local.wrapping_add(w60lo);
            i += 1;
            continue;
        }
        match r630jv_4b_racer_get(racer1, i) {
            None => break,
            Some(v) => {
                if v != R630JV_4BCDA0_EQL {
                    return R630Jv4bOut {
                        ret: 1,
                        first_iters: i as u32,
                        second_iters: 0,
                        first_local,
                        second_local: 0,
                    };
                }
                break;
            }
        }
    }
    first_iters = i as u32;
    let mut second_local = 0u16;
    let mut second_iters = 0u32;
    let mut ret = 0;
    if d7c4bf4 != 3 {
        second_local = f.w0e.wrapping_add(w60lo);
        let mut j = 0usize;
        while (j as i32) < count {
            if !r630jv_4b_hit_get(hit2, j) {
                second_local = second_local.wrapping_add(w60lo);
                j += 1;
                continue;
            }
            match r630jv_4b_racer_get(racer2, j) {
                Some(_) => {
                    second_iters = j as u32;
                    ret = 2;
                    break;
                }
                None => {
                    second_iters = j as u32;
                    break;
                }
            }
        }
        second_iters = j as u32;
    }
    R630Jv4bOut {
        ret,
        first_iters,
        second_iters,
        first_local,
        second_local,
    }
}

// --- sub_505A60 --------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jv505Out {
    pub ret: u32,
    pub rows: Vec<(u32, Option<i32>)>,
    pub events: Vec<&'static str>,
}

pub fn r630jv_505a60_model(
    first_ok: bool,
    row_count: u32,
    row_values: &[i32],
    initial_value: i32,
    final_ret: u32,
) -> R630Jv505Out {
    let mut ev = vec!["488FB0", "4510F0"];
    let mut rows = Vec::new();
    if !first_ok {
        return R630Jv505Out {
            ret: 0,
            rows,
            events: ev,
        };
    }
    ev.extend_from_slice(&[
        "473450",
        "472590",
        "4896D0",
        "489410",
        "4891C0(366)",
        "475E70",
        "4892C0",
    ]);
    let _ = initial_value;
    for i in R630JV_505A60_FIRST_ROW..R630JV_505A60_ROWS {
        ev.extend_from_slice(&["489410", "530080(1BE)", "sprintf(%s %d)", "489200(text,0)"]);
        if row_count < i {
            ev.push("489200(dash,1)");
            rows.push((i, None));
        } else {
            ev.extend_from_slice(&["475E20", "4892C0"]);
            rows.push((i, Some(row_values.get(i as usize).copied().unwrap_or(0))));
        }
    }
    ev.extend_from_slice(&["489410", "489410", "4891C0(364)", "4520B0", "4892C0"]);
    R630Jv505Out {
        ret: final_ret,
        rows,
        events: ev,
    }
}

// --- sub_57E9C0 --------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct R630Jv57Out {
    pub size: u32,
    pub out: Vec<u8>,
    pub callbacks: Vec<(u8, u8)>,
}

pub fn r630jv_57e9c0_model(a1: Option<&[u8]>) -> R630Jv57Out {
    let data = match a1 {
        None => return R630Jv57Out::default(),
        Some(d) => d,
    };
    if data.len() < 2 {
        return R630Jv57Out::default();
    }
    let magic = ((data[0] as u32) << 8) | data[1] as u32;
    let mut p = 2usize;
    if magic == R630JV_57E9C0_MAGIC {
        p = 5;
    }
    if p + 3 > data.len() {
        return R630Jv57Out::default();
    }
    let size = ((data[p] as u32) << 16) | ((data[p + 1] as u32) << 8) | data[p + 2] as u32;
    if p + 5 > data.len() {
        return R630Jv57Out {
            size,
            out: vec![],
            callbacks: vec![],
        };
    }
    let mut marker = [0i8; 256];
    let mut lo = [0u8; 256];
    let mut hi = [0u8; 256];
    let first = data[p + 3];
    let count = data[p + 4];
    marker[first as usize] = R630JV_57E9C0_MARKER_ESCAPE;
    let mut q = p + 5;
    for _ in 0..count {
        if q + 2 >= data.len() {
            break;
        }
        let sym = data[q];
        lo[sym as usize] = data[q + 1];
        hi[sym as usize] = data[q + 2];
        marker[sym as usize] = R630JV_57E9C0_MARKER_DICT;
        q += 3;
    }
    let mut out = Vec::new();
    let mut callbacks = Vec::new();
    while q < data.len() {
        let sym = data[q];
        let m = marker[sym as usize];
        q += 1;
        if m == R630JV_57E9C0_MARKER_LITERAL {
            out.push(sym);
            continue;
        }
        if m < 0 {
            callbacks.push((lo[sym as usize], hi[sym as usize]));
            continue;
        }
        if q >= data.len() {
            break;
        }
        let b = data[q];
        q += 1;
        if b == 0 {
            break;
        }
        out.push(b);
    }
    R630Jv57Out {
        size,
        out,
        callbacks,
    }
}

// --- sub_4456E0 --------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jv445Out {
    pub path: String,
    pub handle: u32,
    pub used_short: bool,
}

pub fn r630jv_4456e0_model(
    d30: u32,
    d34: u32,
    id: i32,
    base: &str,
    name720: &str,
    name780: &str,
    prefix690: &str,
    handle: u32,
) -> R630Jv445Out {
    let (path, used_short) = if (d30 & 2) != 0 {
        if d34 < R630JV_4456E0_D34_SPLIT {
            (
                format!("{}traffic\\{}\\{}.viv", base, name720, name780),
                false,
            )
        } else if d34 <= R630JV_4456E0_D34_PURSUIT_END {
            (
                format!("{}traffic\\pursuit\\{}\\{}.viv", base, name720, name780),
                false,
            )
        } else {
            (format!("{}knoc\\car.viv", base), false)
        }
    } else if (0..=R630JV_4456E0_OBJ_SS_END).contains(&id) {
        (format!("{}\\{}.viv", prefix690, name780), true)
    } else if (R630JV_4456E0_OBJ_PURSUIT_START..=R630JV_4456E0_OBJ_PURSUIT_END).contains(&id) {
        (
            format!("{}traffic\\pursuit\\{}\\{}.viv", base, name720, name780),
            false,
        )
    } else {
        (
            format!("{}traffic\\{}\\{}.viv", base, name720, name780),
            false,
        )
    };
    R630Jv445Out {
        path,
        handle,
        used_short,
    }
}

// --- sub_4A49B0 --------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R630Jv4a49Racer {
    pub f1f8: u8,
    pub f2ac: u32,
    pub f230: u32,
    pub f2a4: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jv4a49Out {
    pub ret: u32,
    pub events: Vec<&'static str>,
}

pub fn r630jv_4a49b0_model(
    mode: u32,
    racers: &mut [R630Jv4a49Racer],
    cat0: &[Option<usize>],
    cat2: &[Option<usize>],
    cat4: &[Option<usize>],
) -> R630Jv4a49Out {
    let n = cat0.len() as u32;
    let mut ev = Vec::new();
    ev.push("4A5700");
    if mode == R630JV_4A49B0_MODE2 {
        for i in 0..n as usize {
            if let Some(idx) = cat0[i] {
                if racers[idx].f1f8 & R630JV_4A49B0_FLAG_BIT != 0 {
                    racers[idx].f2ac = 2;
                }
            }
        }
    }
    ev.push("4A5700");
    if !cat0.is_empty() {
        if let Some(p) = cat0[0] {
            let mut v = racers[p].f230 + R630JV_4A49B0_INIT_ADD;
            for j in 0..n as usize {
                if let Some(idx) = cat2[j] {
                    v += 1;
                    racers[idx].f230 = v;
                }
            }
            for k in 0..n as usize {
                if let Some(idx) = cat4.get(k).copied().flatten() {
                    v += 1;
                    racers[idx].f230 = v;
                }
            }
        }
    }
    ev.push("4A5700");
    for i in 0..n as usize {
        if let Some(idx) = cat0[i] {
            racers[idx].f2a4 = (i as u32) + 1;
        }
    }
    R630Jv4a49Out { ret: n, events: ev }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R630JV_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    #[test]
    fn r630jv_code_pins_total() {
        assert_eq!(R630JV_FUNCS.len(), 12);
        assert_eq!(R630JV_TOTAL_BYTES, 4931);
        assert_eq!(R630JV_PIN_DUMPS_AGREE, 7);
        assert_eq!(R630JV_PIN_FUNCS_7_OF_7, 11);
        assert_eq!(R630JV_51B890_SAME_DUMPS, 6);
        let names = [
            "sub_4A67B0",
            "sub_417BC0",
            "sub_51B890",
            "sub_4917F0",
            "sub_4F1F70",
            "sub_5133E0",
            "sub_435A30",
            "sub_4BCDA0",
            "sub_505A60",
            "sub_57E9C0",
            "sub_4456E0",
            "sub_4A49B0",
        ];
        let sizes = [
            407u16, 408, 408, 410, 410, 410, 411, 413, 413, 413, 414, 414,
        ];
        let mut total = 0u32;
        for (i, f) in R630JV_FUNCS.iter().enumerate() {
            assert_eq!(f.name, names[i]);
            assert_eq!(f.size, sizes[i], "{}", f.name);
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert_ne!(f.fnv64, 0, "{}", f.name);
            assert!(f.test.starts_with("r630jv_"), "{}", f.name);
            assert!(!f.semantic.is_empty());
            total += u32::from(f.size);
        }
        assert_eq!(total, R630JV_TOTAL_BYTES);
        assert_eq!(R630JV_FUNCS[0].ea, 0x004A_67B0);
        assert_eq!(
            R630JV_FUNCS[0].sha256,
            "7e8232b12c942e480c6ffd98338498d8c21f3c68c0784ddea4668b98cb68e98d"
        );
        assert_eq!(R630JV_FUNCS[0].fnv64, 0x5394_A745_8AA4_D968);
        assert_eq!(R630JV_FUNCS[11].ea, 0x004A_49B0);
        assert_eq!(
            R630JV_FUNCS[11].sha256,
            "202753e476fbf1dc22f950bcf6986356d25914eccc71a95ef4e28ecea0a33e03"
        );
        assert_eq!(R630JV_FUNCS[11].fnv64, 0x954F_2370_A362_3EE3);
        // sub_51B890: six dumps share the prologue hash, the pause dump starts with a jmp.
        assert_eq!(
            R630JV_FUNCS[2].sha256,
            "705486716cf6d9d899eaca8315477b0d3250be95c31dbe2d758552185c9ac13c"
        );
        assert_eq!(R630JV_FUNCS[2].fnv64, 0xEE13_EA0A_6D9B_E50F);
        assert_eq!(R630JV_51B890_PAUSE_SHA256.len(), 64);
        assert_eq!(R630JV_51B890_PAUSE_FNV64, 0xA8EB_9CC7_2164_694B);
        assert_eq!(
            R630JV_51B890_PAUSE_ENTRY_JMP,
            [0xE9, 0x6F, 0x63, 0xD1, 0x0B]
        );
        assert_eq!(408 - 5, 403, "pause keeps 403 of 408 code bytes");
        let mut labels: Vec<&str> = R630JV_U32_OBS.iter().map(|o| o.label).collect();
        let n = labels.len();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), n, "observation labels must be unique");
        assert_eq!(R630JV_DUMPS.len(), 7);
    }

    #[test]
    fn r630jv_4a67b0_ring_and_retry() {
        assert_eq!(obs("4A67B0.5B8B88"), [4; 7]);
        assert_eq!(obs("4A67B0.5B8A42")[0] >> 16, 0x00CE);
        assert_eq!(obs("4A67B0.5B8A54")[0] >> 16, 0x0115);
        assert_eq!(obs("4A67B0.7C4CE4"), [0; 7]);
        assert_eq!(obs("4A67B0.741474"), [0; 7]);
        assert_eq!(obs("4A67B0.741478"), [0; 7]);
        assert_eq!(obs("4A67B0.741428"), [0; 7]);
        assert_eq!(obs("4A67B0.741470"), [0; 7]);
        assert_eq!(obs("4A67B0.741458"), [0; 7]);
        assert_eq!(obs("4A67B0.7C3C10"), [0; 7]);
        assert_eq!(f32::from_bits(R630JV_4A67B0_FIXED_ONE), 1.0);
        assert_eq!(R630JV_4A67B0_STRIDE, 4);
        assert_eq!(R630JV_4A67B0_RING_MOD, 512);
        assert_eq!(R630JV_4A67B0_ALPHA_MASK, 0x00FF_FFFF);
        // dump: 7C4CE4 == 741474 (both 0), so the real entry path does not return 9.

        // gates: a050 false -> untouched; ce4 != 741474 -> 9.
        let mut s = R630Jv4aState::default();
        let i = R630Jv4aIn {
            a050: false,
            sp220: true,
            s6950: 0x1234,
            s6410: 7,
            entry_nonzero: false,
        };
        let o = r630jv_4a67b0_model(&mut s, &i, 0, 0, 4);
        assert_eq!((o.ret, o.tri), (0, 0));
        assert!(o.events.is_empty());
        assert_eq!(s, R630Jv4aState::default());
        let mut s = R630Jv4aState::default();
        let i_ok = R630Jv4aIn { a050: true, ..i };
        let o = r630jv_4a67b0_model(&mut s, &i_ok, 1, 0, 4);
        assert_eq!(o.ret, 9);
        assert!(o.events.is_empty());
        assert_eq!(s, R630Jv4aState::default());

        // real path: 74142c += 4; ring 500 -> 4; count 0 -> 1 (<5) sets 741458=4A6950();
        let mut s = R630Jv4aState {
            d74142c: 100,
            d741478: 500,
            d741428: 1,
            d741470: 0,
            ..Default::default()
        };
        let o = r630jv_4a67b0_model(
            &mut s,
            &R630Jv4aIn {
                a050: true,
                sp220: true,
                s6950: 0x1234,
                s6410: 7,
                entry_nonzero: false,
            },
            0,
            0,
            4,
        );
        assert_eq!(o.ret, 0);
        assert_eq!(o.tri, 4);
        assert_eq!(s.d74142c, 104);
        assert_eq!(s.d741478, 4);
        assert_eq!(s.d741470, 1);
        assert_eq!(s.w741458, 0x1234);
        assert_eq!(s.d741428, 7);
        assert_eq!(s.d741464, 0);
        assert_eq!(s.d741468, 0);
        assert_eq!(
            o.events,
            vec![
                R630Jv4aEv::S4A66C0,
                R630Jv4aEv::S5354F0(104),
                R630Jv4aEv::S4A6950,
                R630Jv4aEv::S526230,
                R630Jv4aEv::S526220,
                R630Jv4aEv::S4A6410
            ]
        );
        // triangle wave of the 512-ring: 16->16, 256->255, 500->4, wrap 496->0.
        for &(start, next, tri) in &[
            (0u32, 16u32, 16u32),
            (240, 256, 255),
            (496, 0, 0),
            (500, 4, 4),
        ] {
            let mut s = R630Jv4aState {
                d741478: start,
                d741428: 0,
                ..Default::default()
            };
            let o = r630jv_4a67b0_model(
                &mut s,
                &R630Jv4aIn {
                    a050: true,
                    sp220: true,
                    s6950: 0x55AA,
                    s6410: 3,
                    entry_nonzero: false,
                },
                0,
                0,
                4,
            );
            assert_eq!(s.d741478, next, "start {}", start);
            assert_eq!(o.tri, tri, "start {}", start);
            // sp220 && 741428==0 -> no increment/call, then 741428=1 and count=0.
            assert_eq!(s.d741470, 0);
            assert_eq!(
                o.events,
                vec![R630Jv4aEv::S4A66C0, R630Jv4aEv::S5354F0(s.d74142c)]
            );
        }
        // count reaches 5: no 4A6950, no 526230; count > limit -> no final block.
        let mut s = R630Jv4aState {
            d741428: 1,
            d741470: 4,
            d741478: 0,
            ..Default::default()
        };
        let o = r630jv_4a67b0_model(
            &mut s,
            &R630Jv4aIn {
                a050: true,
                sp220: true,
                s6950: 0x9999,
                s6410: 3,
                entry_nonzero: true,
            },
            0,
            0,
            4,
        );
        assert_eq!(s.d741470, 5);
        assert_eq!(s.w741458, 0);
        assert_eq!(s.d741428, 1);
        assert_eq!(o.events, vec![R630Jv4aEv::S4A66C0, R630Jv4aEv::S5354F0(4)]);
        // entry_nonzero adds 536110; count 5 <= limit 5 enables the final block.
        let mut s = R630Jv4aState {
            d741428: 1,
            d741470: 4,
            ..Default::default()
        };
        let o = r630jv_4a67b0_model(
            &mut s,
            &R630Jv4aIn {
                a050: true,
                sp220: true,
                s6950: 0x9999,
                s6410: 9,
                entry_nonzero: true,
            },
            0,
            0,
            5,
        );
        assert!(o.events.contains(&R630Jv4aEv::S526230));
        assert!(o.events.contains(&R630Jv4aEv::S536110));
        assert_eq!(s.d741428, 9);
    }

    #[test]
    fn r630jv_417bc0_flag_derivation() {
        assert_eq!(R630JV_417BC0_TEN_BITS, 1_092_616_192);
        assert_eq!(f32::from_bits(R630JV_417BC0_TEN_BITS), 10.0);
        assert_eq!(R630JV_417BC0_FIELD_1918, 0x77E);
        assert_eq!(R630JV_417BC0_FIELD_1107, 0x453);
        assert_eq!(R630JV_417BC0_FIELD_1105, 0x451);
        assert_eq!(R630JV_417BC0_FIELD_1296, 0x510);
        assert_eq!(R630JV_417BC0_FIELD_1300, 0x514);
        assert_eq!(R630JV_417BC0_FIELD_1248, 0x4E0);
        assert_eq!(R630JV_417BC0_FIELD_1912, 0x778);
        assert_eq!(R630JV_417BC0_FIELD_1992, 0x7C8);
        assert_eq!(R630JV_417BC0_FIELD_1136, 0x470);
        assert_eq!(R630JV_417BC0_FIELD_1140, 0x474);
        assert_eq!(R630JV_417BC0_FIELD_1144, 0x478);
        assert_eq!(R630JV_417BC0_RATIO, 0x174);
        assert_eq!(R630JV_417BC0_BASE, 0x178);
        let mut f = [0.0f32; 16];
        f[0] = 1.0;
        f[1] = 2.0;
        f[15] = 4.0;
        let base = R630Jv417In {
            a1: 0x1000,
            word1918: 0,
            byte1919: 0,
            f1136: 0,
            f1140: 0x2000,
            f1912: 5,
            f1992: 5,
            v8: 1.0,
            n372: 5,
            n376: 10,
            f1144: f,
        };
        let o = r630jv_417bc0_model(&base);
        assert_eq!((o.d1296, o.d1300, o.b1107, o.b1105), (0, 0, 0, 0));
        assert_eq!(o.d1248, 10); // 1*1*10 > 5
        assert_eq!(o.ret, 0x1000);
        assert_eq!(o.new1992, 5);
        assert!(!o.call417100);

        // each flag bit: 0x20/0x40 -> 10.0 bits, 0x10 -> FF, high nibble via >>7.
        let mut i = base;
        i.word1918 = 0x0020;
        assert_eq!(r630jv_417bc0_model(&i).d1296, R630JV_417BC0_TEN_BITS);
        i.word1918 = 0x0040;
        assert_eq!(r630jv_417bc0_model(&i).d1300, R630JV_417BC0_TEN_BITS);
        i.word1918 = 0x0010;
        assert_eq!(r630jv_417bc0_model(&i).b1105, 0xFF);
        i.word1918 = 0x0020 | 0x0040 | 0x0010 | 0x0780;
        let o = r630jv_417bc0_model(&i);
        assert_eq!(o.d1296, R630JV_417BC0_TEN_BITS);
        assert_eq!(o.d1300, R630JV_417BC0_TEN_BITS);
        assert_eq!(o.b1105, 0xFF);
        assert_eq!(o.b1107, 0x0F);
        i.word1918 = 0x0080; // bit7 -> index 1 -> f[1]=2
        let o = r630jv_417bc0_model(&i);
        assert_eq!(o.b1107, 1);
        assert_eq!(o.d1248, 20); // 1*2*10
        i.word1918 = 0x8000; // bit15 -> (>>7)&0xF=0
        assert_eq!(r630jv_417bc0_model(&i).b1107, 0);
        // threshold: product <= v13 picks v13; equality is <= (picks v13, same value).
        i.word1918 = 0;
        i.v8 = 1.0;
        i.n376 = 1;
        i.n372 = 5;
        assert_eq!(r630jv_417bc0_model(&i).d1248, 5);
        i.n372 = 1;
        assert_eq!(r630jv_417bc0_model(&i).d1248, 1);
        i.v8 = 1.9;
        i.n376 = 10;
        i.n372 = 1;
        assert_eq!(r630jv_417bc0_model(&i).d1248, 19);

        // 1992/1912 cache update and the 417100 branch.
        let mut i = base;
        i.f1992 = 7;
        i.f1912 = 5;
        let o = r630jv_417bc0_model(&i);
        assert_eq!((o.ret, o.new1992), (5, 5));
        assert!(!o.call417100);
        i.byte1919 = 8;
        i.f1136 = 0;
        let o = r630jv_417bc0_model(&i);
        assert_eq!((o.ret, o.new1992), (0x1000, 7));
        assert!(o.call417100);
        i.f1136 = 1;
        let o = r630jv_417bc0_model(&i);
        assert_eq!((o.ret, o.new1992), (5, 5));
        assert!(!o.call417100);
    }

    #[test]
    fn r630jv_51b890_globals_init() {
        assert_eq!(obs("51B890.7C3C04"), [0x18A4; 7]);
        assert_eq!(obs("51B890.7C4BF4"), [0; 7]);
        assert_eq!(obs("51B890.7C4CB2"), [0; 7]);
        assert_eq!(obs("51B890.82581C"), [0; 7]);
        assert_eq!(obs("51B890.853B18"), [0; 7]);
        let g64 = obs("51B890.853B64");
        assert_eq!(g64, [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(obs("51B890.853B30")[0], 0x22E);
        assert_eq!(obs("51B890.853B30")[5], 0);
        assert_eq!(R630JV_51B890_COPY_SRC, 0x7C3C04);
        assert_eq!(R630JV_51B890_COPY_DST, 0x853B9C);
        assert_eq!(R630JV_51B890_ALLOC_A, 798);
        assert_eq!(R630JV_51B890_ALLOC_B, 177);
        // dump 7C3C04=0x18A4 always; 853B9C shows the copied first word.
        assert_eq!(R630JV_51B890_COPY_SRC, 0x007C_3C04);
        // (3, non-zero) and (non-3, 0) both take the 512 branch; only (3,0) takes 320.
        for &(bf4, cb2, want) in &[(0u32, 0u8, 512u32), (0, 1, 512), (3, 1, 512), (3, 0, 320)] {
            let o = r630jv_51b890_model(bf4, cb2, 1, 0x18A4);
            assert_eq!(o.g64, want, "bf4={} cb2={}", bf4, cb2);
            assert_eq!(o.copied_first, 0x18A4);
            assert!(!o.init_branch);
            assert_eq!(o.events, vec!["4F7340"]);
        }
        // the dump has 82581C==0: allocation/init chain runs and returns via 511690.
        let o = r630jv_51b890_model(0, 0, 0, 0x18A4);
        assert!(o.init_branch);
        assert_eq!(o.events.first(), Some(&"4F7340"));
        assert_eq!(o.events.last(), Some(&"511690"));
        assert!(o.events.contains(&"519240(8,798)"));
        assert!(o.events.contains(&"519300(obj,44E150)"));
        assert!(!o.events.contains(&"414370"));
        assert_eq!(o.events.iter().filter(|&&e| e == "4F7340").count(), 8);
        let o = r630jv_51b890_model(3, 0, 0, 0x18A4);
        assert_eq!(o.g64, 320);
        assert!(o.events.contains(&"414370"));
        assert_eq!(o.events.last(), Some(&"511690"));
        for g in &[
            "853B18", "853B1C", "853B24", "853B2C", "853B30", "853B34", "853B40", "853B3C",
            "853B74", "853B58", "853B5C", "853B14",
        ] {
            let _ = g; // reset list encoded in the `resets_zero` flag / semantic string
        }
        assert!(o.resets_zero);
    }

    #[test]
    fn r630jv_4917f0_slot_scan() {
        assert_eq!(obs("4917F0.821B34")[0], 0x1CC);
        assert_eq!(obs("4917F0.821B30")[0], 0x16D);
        assert_eq!(obs("4917F0.821B34")[5], 0xCA);
        assert_eq!(obs("4917F0.821B30")[6], 0x38);
        assert_eq!(obs("4917F0.68DB34")[0], 4);
        assert_eq!(obs("4917F0.68DB3C")[0], 0x48);
        assert_eq!(obs("4917F0.68DB42")[0], 0x0A);
        assert_eq!(obs("4917F0.68DB58")[0], 0x000A_0001);
        assert_eq!(obs("4917F0.68DB5A")[0], 0x0140_000A);
        assert_eq!(obs("4917F0.68DB5C")[0], 0x0064_0140);
        assert_eq!(70 * 4, R630JV_4917F0_STRIDE);
        assert_eq!(R630JV_4917F0_OUTER_LIMIT, 9999);
        assert_eq!(R630JV_4917F0_ACTIVE_MASK, 0x89);
        assert_eq!(R630JV_4917F0_NOTIFY_MASK, 0x81);
        assert_eq!(R630JV_4917F0_NOTIFY_A, 36);
        assert_eq!(R630JV_4917F0_NOTIFY_B, 127);

        let dead = R630Jv49Entry {
            active: 0,
            val8: 0,
            v0e: 0,
            v24: 0,
            v26: 0,
            v28: 0,
            v2a: 0,
            probe_ok: true,
        };
        let good = R630Jv49Entry {
            active: 1,
            val8: 0,
            v0e: 0,
            v24: 0x100,
            v26: 0x100,
            v28: 0x100,
            v2a: 0x100,
            probe_ok: true,
        };
        // active==0 at the start: v9 stays 9999 -> outer limit -> -1 (dump has no terminator hit).
        let o = r630jv_4917f0_model(&[dead], 0, 0, 0x1CC, 0x16D);
        assert_eq!((o.ret, o.notified), (-1, false));
        // entries before start_i are not inspected; good at i=3 yields 3-1=2.
        let entries = [dead, dead, dead, good, dead];
        let o = r630jv_4917f0_model(&entries, 3, 1, 0x1CC, 0x16D);
        assert_eq!(o.ret, 2);
        assert!(o.notified); // 3 != 2 and v10 flag 0
                             // notification is suppressed when i == start_i (delta 0).
        let o = r630jv_4917f0_model(&entries, 3, 0, 0x1CC, 0x16D);
        assert_eq!(o.ret, 3);
        assert!(!o.notified);
        // 0x89 bits skip the candidate; the next good entry at i=4 is found.
        let mut skip = good;
        skip.val8 = 0x80;
        let entries2 = [dead, dead, dead, skip, good, dead];
        let o = r630jv_4917f0_model(&entries2, 3, 1, 0x1CC, 0x16D);
        assert_eq!(o.ret, 3);
        // !probe_ok sets bit0 => always skipped.
        let mut badprobe = good;
        badprobe.probe_ok = false;
        let entries3 = [dead, dead, dead, badprobe, good, dead];
        let o = r630jv_4917f0_model(&entries3, 3, 1, 0x1CC, 0x16D);
        assert_eq!(o.ret, 3);

        // X range: lo < B34 < hi strictly.
        let mut e = good;
        e.v24 = 0x1CC;
        assert_eq!(
            r630jv_4917f0_model(&[dead, dead, dead, e, dead], 3, 1, 0x1CC, 0x16D).ret,
            -1
        );
        let mut e = good;
        e.v24 = 0x1CB;
        e.v2a = 1; // 0x1CC <= B34 -> fail
        assert_eq!(
            r630jv_4917f0_model(&[dead, dead, dead, e, dead], 3, 1, 0x1CC, 0x16D).ret,
            -1
        );
        e.v2a = 2; // 0x1CD > 0x1CC -> passes
        assert_eq!(
            r630jv_4917f0_model(&[dead, dead, dead, e, dead], 3, 1, 0x1CC, 0x16D).ret,
            2
        );
        // Y range: same strict inequalities with B30.
        let mut e = good;
        e.v26 = 0x16D;
        assert_eq!(
            r630jv_4917f0_model(&[dead, dead, dead, e, dead], 3, 1, 0x1CC, 0x16D).ret,
            -1
        );
        let mut e = good;
        e.v26 = 0x16C;
        e.v28 = 1;
        assert_eq!(
            r630jv_4917f0_model(&[dead, dead, dead, e, dead], 3, 1, 0x1CC, 0x16D).ret,
            -1
        );
        e.v28 = 2;
        assert_eq!(
            r630jv_4917f0_model(&[dead, dead, dead, e, dead], 3, 1, 0x1CC, 0x16D).ret,
            2
        );

        // v0e raises the floor: first pass sets v9=5, terminator restarts at v8=5; then v0e==v8.
        let mut e = good;
        e.v0e = 5;
        let entries4 = [dead, dead, dead, e, dead];
        let o = r630jv_4917f0_model(&entries4, 3, 1, 0x1CC, 0x16D);
        assert_eq!(o.ret, 2);
        assert!(o.notified);
        // v0e <= v8 is ignored for the floor and never equals v8 -> continues to terminator.
        let mut e = good;
        e.v0e = -1;
        let o = r630jv_4917f0_model(&[dead, dead, dead, e, dead], 3, 0, 0x1CC, 0x16D);
        assert_eq!(o.ret, -1);
    }

    #[test]
    fn r630jv_4f1f70_slot_cycle() {
        assert_eq!(obs("4F1F70.826518"), [0; 7]);
        assert_eq!(obs("4F1F70.82650C"), [1; 7]);
        assert_eq!(obs("4F1F70.82651C"), [0; 7]);
        assert_eq!(obs("4F1F70.826168"), [0; 7]);
        assert_eq!(obs("4F1F70.826154"), [0; 7]);
        assert_eq!(obs("4F1F70.824444"), [0; 7]);
        assert_eq!(obs("4F1F70.8264C2"), [0; 7]);
        assert_eq!(obs("4F1F70.8244D8"), [0; 7]);
        assert_eq!(obs("4F1F70.826566"), [0x0001_0000; 7]);
        assert_eq!(obs("4F1F70.9E6D54")[0], 0xFE2);
        assert_eq!(R630JV_4F1F70_SLOT_STRIDE, 112);
        assert_eq!(R630JV_4F1F70_SLOT_COUNT, 8);
        assert_eq!(R630JV_4F1F70_INIT_SLOTS, 7);
        assert_eq!(R630JV_4F1F70_TIMEOUT, 250);
        assert_eq!(R630JV_4F1F70_TIMER_ADD, 640);
        assert_eq!(R630JV_4F1F70_TIMER_IDLE, 0x0FFF_FFFF);
        let occ0 = [false; 8];
        let pend0 = [false; 7];
        // gate: the dumps have 826518==0, so the retail call returns 0 immediately.
        let o = r630jv_4f1f70_model(0, 1, 0, occ0, pend0, 1, 0, &[]);
        assert_eq!(o.ret, R630Jv4fRet::Value(0));
        assert!(o.events.is_empty());
        // 82650C==0 delegates to 4FBF40.
        let o = r630jv_4f1f70_model(3, 0, 0, occ0, pend0, 1, 0, &[]);
        assert_eq!(o.ret, R630Jv4fRet::Delegate4FBF40);
        assert_eq!(o.events, vec![R630Jv4fEv::C4FBF40]);

        // dump: occupied/pending arrays all zero, HIWORD(826566)==1, 8264C2==0.
        let w = (obs("4F1F70.826566")[0] >> 16) as u16;
        assert_eq!(w, 1);
        let mut pend = [false; 7];
        pend[0] = true;
        pend[2] = true;
        pend[6] = true;
        let o = r630jv_4f1f70_model(3, 1, 0, occ0, pend, w, 0, &[R630Jv4fStep::Stall]);
        assert_eq!(o.ret, R630Jv4fRet::Value(1));
        assert_eq!(o.word826568, 1);
        assert_eq!(
            o.events,
            vec![
                R630Jv4fEv::C4F2540(0),
                R630Jv4fEv::C4F2540(2),
                R630Jv4fEv::C4F2540(6),
                R630Jv4fEv::C4F2EA0,
                R630Jv4fEv::C4FBBF0
            ]
        );
        // mode 2 skips the pending sweep; an empty loop returns word8264C2 alone.
        let o = r630jv_4f1f70_model(3, 1, 2, occ0, pend, w, 0, &[R630Jv4fStep::Stall]);
        assert_eq!(o.ret, R630Jv4fRet::Value(0));
        assert_eq!(o.events, vec![R630Jv4fEv::C4F2EA0]);
        let o = r630jv_4f1f70_model(3, 1, 2, occ0, pend, w, 7, &[R630Jv4fStep::Stall]);
        assert_eq!(o.ret, R630Jv4fRet::Value(7));
        assert!(o.events.contains(&R630Jv4fEv::C4FBBF0));

        // consume fail: 4E5420==0 returns 0 without the final 4FBBF0.
        let o = r630jv_4f1f70_model(3, 1, 0, occ0, pend, w, 0, &[R630Jv4fStep::Fail]);
        assert_eq!(o.ret, R630Jv4fRet::Value(0));
        assert_eq!(
            o.events,
            vec![
                R630Jv4fEv::C4F2540(0),
                R630Jv4fEv::C4F2540(2),
                R630Jv4fEv::C4F2540(6),
                R630Jv4fEv::C4F2EA0,
                R630Jv4fEv::C4E5420
            ]
        );
        // first free slot: occupied [true,true,false...] -> index 2.
        let mut occ = [false; 8];
        occ[0] = true;
        occ[1] = true;
        let o = r630jv_4f1f70_model(
            3,
            1,
            0,
            occ,
            pend0,
            w,
            0,
            &[
                R630Jv4fStep::Ok {
                    slot: 2,
                    threshold_ok: false,
                },
                R630Jv4fStep::Stall,
            ],
        );
        assert_eq!(o.ret, R630Jv4fRet::Value(0));
        assert_eq!(o.word826568, 1);
        assert_eq!(
            o.events,
            vec![
                R630Jv4fEv::C4F2EA0,
                R630Jv4fEv::C4E5420,
                R630Jv4fEv::C4F24A0(2),
                R630Jv4fEv::C4F2CA0,
                R630Jv4fEv::C4F2EA0
            ]
        );
        // threshold true: counter increments and v7 becomes 1 -> final 4FBBF0.
        let o = r630jv_4f1f70_model(
            3,
            1,
            0,
            occ,
            pend0,
            w,
            0,
            &[
                R630Jv4fStep::Ok {
                    slot: 2,
                    threshold_ok: true,
                },
                R630Jv4fStep::Stall,
            ],
        );
        assert_eq!(o.ret, R630Jv4fRet::Value(1));
        assert_eq!(o.word826568, w + 1);
        assert!(o.events.contains(&R630Jv4fEv::C4FC3F0));
        assert!(o.events.contains(&R630Jv4fEv::C4FBBF0));
        // mode 2 takes the threshold branch even when threshold_ok is false.
        let o = r630jv_4f1f70_model(
            3,
            1,
            2,
            occ,
            pend0,
            w,
            0,
            &[
                R630Jv4fStep::Ok {
                    slot: 0,
                    threshold_ok: false,
                },
                R630Jv4fStep::Stall,
            ],
        );
        assert_eq!(o.word826568, w + 1);
        assert_eq!(o.ret, R630Jv4fRet::Value(1));
        // 4FBBF0 is gated on (v7 & 0xffff)!=0; 0x1_0000 has zero low word.
        let o = r630jv_4f1f70_model(3, 1, 2, occ0, pend0, w, 0x0001, &[]);
        assert_eq!(o.ret, R630Jv4fRet::Value(1));
        assert_eq!(o.v7, 1);
    }

    #[test]
    fn r630jv_5133e0_priority_scan() {
        assert_eq!(obs("5133E0.853B5C")[0], 0x22F);
        assert_eq!(obs("5133E0.853B64")[0], 0x200);
        assert_eq!(obs("5133E0.8290A0"), [0; 7]);
        assert_eq!(obs("5133E0.661A60")[0], 8);
        assert_eq!(obs("5133E0.661A60")[5], 0);
        assert_eq!(obs("5133E0.661A88")[0], 0x0066_1D98);
        assert_eq!(obs("5133E0.661A88")[5], 0);
        assert_eq!(obs("5133E0.8524F8"), [0; 7]);
        assert_eq!(obs("5133E0.848E98")[0], 12);
        assert_eq!(R630JV_5133E0_DIV, 120);
        assert_eq!(R630JV_5133E0_LIMIT, 299);
        assert_eq!(R630JV_5133E0_CASES, 13);
        assert_eq!(R630JV_5133E0_TABLE_STRIDE, 16);
        assert_eq!(0x12B, 299);

        let e0 = R630Jv513Entry {
            word420: 0,
            d2348: 0,
            byte492: 0,
            probe_ok: false,
            byte504: 0,
            d684: 0,
        };
        let mut ov = vec![0u32; 8];
        let mut table = vec![0i32; 16];
        // 8290A0!=0: early return of raw 853B5C, no table work.
        let o = r630jv_5133e0_model(1, 559, 512, 8, &[e0; 8], &mut ov, &mut table);
        assert_eq!(o.ret, 559);
        assert!(o.v6.is_empty());
        assert!(table.iter().all(|&v| v == 0));
        // dump case: 559-512=47 -> /120 = 0; every fall-through entry gets 8 (case 8).
        let o = r630jv_5133e0_model(0, 559, 512, 8, &[e0; 8], &mut ov, &mut table);
        assert_eq!(o.ret, 8);
        assert_eq!(o.v3, 0);
        assert_eq!(o.v6, vec![8; 8]);
        assert_eq!(&table[..8], &[8; 8]);
        assert_eq!(&table[8..], &[0; 8]);
        // v3>=299 returns v3 without touching the table.
        let mut t = vec![0i32; 16];
        let o = r630jv_5133e0_model(0, 512 + 299 * 120, 512, 8, &[e0; 8], &mut ov, &mut t);
        assert_eq!(o.ret, 299);
        assert_eq!(o.v3, 299);
        assert!(o.v6.is_empty());
        assert!(t.iter().all(|&v| v == 0));
        // clamp the subtraction at 0.
        let mut t = vec![0i32; 16];
        let o = r630jv_5133e0_model(0, 100, 512, 0, &[], &mut ov, &mut t);
        assert_eq!(o.ret, 0);
        assert_eq!(o.v3, 0);
        // case 11: byte[+504]&1 && dword[+684]==3
        let e11 = R630Jv513Entry {
            byte504: 1,
            d684: 3,
            ..e0
        };
        let mut t = vec![0i32; 16];
        let o = r630jv_5133e0_model(0, 559, 512, 1, &[e11], &mut ov, &mut t);
        assert_eq!(o.v6, vec![11]);
        // case 10: override consumed and cleared, value can be anything non-zero
        let mut ov = vec![0u32; 8];
        ov[0] = 0x77;
        let mut t = vec![0i32; 16];
        let o = r630jv_5133e0_model(0, 559, 512, 1, &[e0], &mut ov, &mut t);
        assert_eq!(o.v6, vec![0x77]);
        assert_eq!(ov[0], 0);
        assert_eq!(t[0], 0x77);
        // case 9: probe result != -1
        let e9 = R630Jv513Entry {
            probe_ok: true,
            ..e0
        };
        let mut t = vec![0i32; 16];
        let o = r630jv_5133e0_model(0, 559, 512, 1, &[e9], &mut ov, &mut t);
        assert_eq!(o.v6, vec![9]);
        // cases 6/7 are unreachable because the descending counter hits case 8 first.
        let e6 = R630Jv513Entry {
            word420: 0x21,
            d2348: 1,
            ..e0
        };
        let mut t = vec![0i32; 16];
        let o = r630jv_5133e0_model(0, 559, 512, 1, &[e6], &mut ov, &mut t);
        assert_eq!(o.v6, vec![8]);
        // a shorter entry list is not read beyond count.
        let mut t = vec![0i32; 20];
        let o = r630jv_5133e0_model(0, 559, 512, 4, &[e0; 4], &mut ov, &mut t);
        assert_eq!(o.ret, 4);
        assert_eq!(o.v6.len(), 4);
        assert_eq!(o.v6, vec![8, 8, 8, 8]);
        // only updates when v6 > stored; v3=1 -> index 16+i.
        let mut t = vec![0i32; 40];
        t[16] = 20;
        let o = r630jv_5133e0_model(0, 512 + 120, 512, 2, &[e0, e0], &mut ov, &mut t);
        assert_eq!(o.ret, 2);
        assert_eq!(o.v3, 1);
        assert_eq!(t[16], 20);
        assert_eq!(t[17], 8);
    }

    #[test]
    fn r630jv_435a30_swap_zero() {
        assert_eq!(obs("435A30.829058"), [0; 7]);
        assert_eq!(obs("435A30.86FAA0"), [0; 7]);
        assert_eq!(obs("435A30.86FAA4"), [0; 7]);
        assert_eq!(
            obs("435A30.86FAA8"),
            [
                0x4120_0000,
                0x4120_0000,
                0x4120_0000,
                0x4120_0000,
                0x4120_0000,
                0,
                0x4120_0000
            ]
        );
        assert_eq!(
            obs("435A30.86FAAC"),
            [
                0x40C0_0000,
                0x40C0_0000,
                0x40C0_0000,
                0x40C0_0000,
                0x40C0_0000,
                0,
                0x40C0_0000
            ]
        );
        assert_eq!(
            obs("435A30.86FA8C"),
            [
                0x4080_0000,
                0x4080_0000,
                0x4080_0000,
                0x4080_0000,
                0x4080_0000,
                0,
                0x4080_0000
            ]
        );
        assert_eq!(f32::from_bits(0x4120_0000), 10.0);
        assert_eq!(f32::from_bits(0x40C0_0000), 6.0);
        assert_eq!(f32::from_bits(0x4080_0000), 4.0);
        assert_eq!(R630JV_435A30_COUNT, 6);
        let dst_vals = [0u32, 1, 0, 0xCAFE, 0, 0];
        let src_ptrs = [0x100u32, 0x200, 0x300, 0x400, 0x500, 0x600];
        let o = r630jv_435a30_model(
            dst_vals,
            src_ptrs,
            [0, 0],
            [0, 0, 0x4120_0000, 0x40C0_0000, 0x4080_0000],
            0x55,
        );
        // the copy loop wrote the slots, then the tail cleared all six again.
        assert_eq!(o.filled[0], [0, 0]);
        assert_eq!(o.filled[1], [1, 0x200]);
        assert_eq!(o.filled[2], [0, 0]);
        assert_eq!(o.filled[3], [0xCAFE, 0x400]);
        assert_eq!(o.filled[4], [0, 0]);
        assert_eq!(o.filled[5], [0, 0]);
        assert!(o.out.iter().all(|&p| p == [0, 0]));
        assert_eq!(o.zeroed_ptrs, vec![0x200, 0x400]);
        assert_eq!(o.ret, 0x55);
        assert_eq!(
            o.events,
            vec![
                "523520(86FAA0)",
                "523520(86FAA8)",
                "523520(86FAAC)",
                "523520(86FAA4)",
                "5237A0(2C,28,86FA8C)",
                "5237A0(24,20,86FA8C)",
                "523810(829058)",
                "5234E0",
                "510CD0"
            ]
        );
        // all-zero destination: every out slot is the 8-byte 829058 constant (zero).
        let o = r630jv_435a30_model([0; 6], src_ptrs, [0, 0], [0; 5], 0);
        assert!(o.out.iter().all(|&p| p == [0, 0]));
        assert!(o.zeroed_ptrs.is_empty());
        // generic qword content (not the dumped zero) is copied for empty slots.
        let o = r630jv_435a30_model([0, 0, 0, 0, 0, 1], src_ptrs, [5, 6], [0; 5], 0);
        assert_eq!(o.filled[0], [5, 6]);
        assert_eq!(o.filled[5], [1, 0x600]);
        // the tail stores the same qword_829058 value into every slot.
        assert!(o.out.iter().all(|&p| p == [5, 6]));
        assert_eq!(o.zeroed_ptrs, vec![0x600]);
    }

    #[test]
    fn r630jv_4bcda0_racer_loop() {
        assert_eq!(obs("4BCDA0.7C4BF4"), [0; 7]);
        assert_eq!(
            R630JV_4BCDA0_FIELDS,
            [0x58, 0x5A, 0x5C, 0x5E, 0x60, 0xA0, 0xA8]
        );
        assert_eq!(R630JV_4BCDA0_EQL, 4);
        let f = R630Jv4bFields {
            w0e: 2,
            w58: 10,
            w5a: 20,
            w5c: 30,
            w5e: 40,
            d60: (3 << 16) | 5,
            da0: 100,
            wa8: 0,
        };
        // no hit: three miss iterations add the low word each time to local 0x18.
        let o = r630jv_4bcda0_model(&f, &[], &[], &[], &[], 0);
        assert_eq!((o.ret, o.first_iters, o.second_iters), (0, 3, 3));
        assert_eq!(o.first_local, 22);
        assert_eq!(o.second_local, 22);
        // first loop hit with racer field !=4 -> return 1 after one miss.
        let o = r630jv_4bcda0_model(
            &f,
            &[false, true],
            &[None, Some(7)],
            &[false, false, false],
            &[None, None, None],
            0,
        );
        assert_eq!(o.ret, 1);
        assert_eq!(o.first_iters, 1);
        assert_eq!(o.first_local, 12);
        assert_eq!(o.second_iters, 0);
        // field==4 breaks to loop 2; 7C4BF4==3 suppresses loop 2 entirely.
        let o = r630jv_4bcda0_model(
            &f,
            &[false, true],
            &[None, Some(4)],
            &[true, true, true],
            &[Some(8), Some(8), Some(8)],
            3,
        );
        assert_eq!((o.ret, o.first_iters), (0, 1));
        assert_eq!((o.second_iters, o.second_local), (0, 0));
        // same break but mode !=3: loop 2 hit at j=0 -> return 2.
        let o = r630jv_4bcda0_model(
            &f,
            &[false, true],
            &[None, Some(4)],
            &[true, true, true],
            &[Some(8), Some(8), Some(8)],
            0,
        );
        assert_eq!(o.ret, 2);
        assert_eq!(o.second_iters, 0);
        assert_eq!(o.second_local, 7); // init 0x0e(2)+5, no miss added
                                       // hit with null racer returns 0 (not 2).
        let o = r630jv_4bcda0_model(&f, &[], &[], &[false, false, true], &[None, None, None], 0);
        assert_eq!(o.ret, 0);
        assert_eq!(o.second_iters, 2);
        assert_eq!(o.second_local, 17);
        // first-loop hit with null racer also breaks to loop 2.
        let o = r630jv_4bcda0_model(&f, &[true], &[None], &[true], &[Some(1)], 0);
        assert_eq!(o.ret, 2);
        assert_eq!(o.second_iters, 0);
        // a zero high word means zero loop iterations.
        let f0 = R630Jv4bFields { d60: 5, ..f };
        let o = r630jv_4bcda0_model(&f0, &[], &[], &[], &[], 0);
        assert_eq!((o.ret, o.first_iters, o.second_iters), (0, 0, 0));
        assert_eq!((o.first_local, o.second_local), (7, 7));
    }

    #[test]
    fn r630jv_505a60_rows() {
        assert_eq!(obs("505A60.7C4CDC"), [0; 7]);
        assert_eq!(obs("505A60.59E082"), [0x7325_002D; 7]);
        assert_eq!(obs("505A60.59E07C"), [0x2520_7325; 7]);
        assert_eq!(R630JV_505A60_FMT, b"%s %d\0");
        assert_eq!(R630JV_505A60_DASH, b"-\0");
        assert_eq!(
            &R630JV_505A60_FMT[..4],
            &obs("505A60.59E07C")[0].to_le_bytes()
        );
        assert_eq!(
            &R630JV_505A60_DASH[..2],
            &obs("505A60.59E082")[0].to_le_bytes()[..2]
        );
        assert_eq!(R630JV_505A60_TAG_366, 366);
        assert_eq!(R630JV_505A60_TAG_364, 364);
        assert_eq!(R630JV_505A60_NAME_ID, 0x1BE);
        assert_eq!(R630JV_505A60_ROWS, 4);
        assert_eq!(R630JV_505A60_FIRST_ROW, 1);
        // dump: 4510F0 gate nonzero, 4 rows, rows 1..3 filled or dashed.
        let o = r630jv_505a60_model(true, 1, &[0, 11, 22, 33], 99, 0x77);
        assert_eq!(o.ret, 0x77);
        assert_eq!(o.rows, vec![(1, Some(11)), (2, None), (3, None)]);
        assert_eq!(o.events.len(), 30);
        assert_eq!(o.events[0], "488FB0");
        assert_eq!(o.events[1], "4510F0");
        assert!(o.events.contains(&"4891C0(366)"));
        assert!(o.events.contains(&"530080(1BE)"));
        assert!(o.events.contains(&"sprintf(%s %d)"));
        assert!(o.events.contains(&"489200(dash,1)"));
        assert!(o.events.contains(&"4891C0(364)"));
        assert!(o.events.contains(&"4520B0"));
        assert_eq!(o.events.last(), Some(&"4892C0"));
        // gate zero: 488FB0,4510F0 and return 0; no rows.
        let o = r630jv_505a60_model(false, 4, &[0, 1, 2, 3], 0, 9);
        assert_eq!(o.ret, 0);
        assert!(o.rows.is_empty());
        assert_eq!(o.events, vec!["488FB0", "4510F0"]);
        // row_count 4: all three rows numeric, event count shrinks to 32? no: 9+18+5=32.
        let o = r630jv_505a60_model(true, 4, &[0, 1, 2, 3], 0, 0);
        assert_eq!(o.rows, vec![(1, Some(1)), (2, Some(2)), (3, Some(3))]);
        assert_eq!(o.events.len(), 32);
        // row_count 0: every i in 1..3 is a dash; loop starts at 1, not 0.
        let o = r630jv_505a60_model(true, 0, &[], 0, 0);
        assert_eq!(o.rows, vec![(1, None), (2, None), (3, None)]);
        assert_eq!(o.events.len(), 9 + 5 + 5 + 5 + 5);
    }

    #[test]
    fn r630jv_57e9c0_decode() {
        for l in [
            "57E9C0.A1E310",
            "57E9C0.A1E314",
            "57E9C0.A1E318",
            "57E9C0.A1E31C",
            "57E9C0.A1E320",
        ] {
            assert_eq!(obs(l), [0; 7], "{}", l);
        }
        assert_eq!(R630JV_57E9C0_MAGIC, 18427);
        assert_eq!(R630JV_57E9C0_MARKER_LITERAL, 0);
        assert_eq!(R630JV_57E9C0_MARKER_ESCAPE, 1);
        assert_eq!(R630JV_57E9C0_MARKER_DICT, -1);
        // null input: all dwords swallowed, returns 0 with globals pointing at local buffers.
        let o = r630jv_57e9c0_model(None);
        assert_eq!(o, R630Jv57Out::default());
        assert_eq!(r630jv_57e9c0_model(Some(&[])), R630Jv57Out::default());
        // no magic: size=BE24 at +2, marker table at +5, count at +6, code at +7.
        let data = [0u8, 0, 0, 0, 5, 0x7F, 0, 0x41, 0x7F, 0x42, 0x43, 0x7F, 0x00];
        let o = r630jv_57e9c0_model(Some(&data));
        assert_eq!(o.size, 5);
        assert_eq!(o.out, b"ABC");
        assert!(o.callbacks.is_empty());
        // 0x47FB magic skips five bytes; dictionary entry 0x55 -> callbacks (X,Y).
        let magic = [
            0x47u8, 0xFB, 0, 0, 0, 0, 0, 7, 0x7F, 1, 0x55, b'X', b'Y', 0x41, 0x55, 0x7F, b'B',
            0x43, 0x7F, 0,
        ];
        let o = r630jv_57e9c0_model(Some(&magic));
        assert_eq!(o.size, 7);
        assert_eq!(o.out, b"ABC");
        assert_eq!(o.callbacks, vec![(b'X', b'Y')]);
        // 24-bit size with zero-latch escape; no literal output.
        let big = [0u8, 0, 0x12, 0x34, 0x56, 0x7F, 0, 0x7F, 0];
        let o = r630jv_57e9c0_model(Some(&big));
        assert_eq!(o.size, 0x0012_3456);
        assert!(o.out.is_empty());
        // A positive marker only emits if the following byte is nonzero.
        let latch = [0u8, 0, 0, 0, 1, 0x7F, 0, 0x44, 0x7F, 0, 0x45];
        let o = r630jv_57e9c0_model(Some(&latch));
        assert_eq!(o.size, 1);
        assert_eq!(o.out, b"D");
    }

    #[test]
    fn r630jv_4456e0_path_select() {
        assert_eq!(obs("4456E0.7C4D30"), [0; 7]);
        assert_eq!(obs("4456E0.7C4D34"), [0; 7]);
        assert_eq!(obs("4456E0.661A5C"), [0; 7]);
        assert_eq!(R630JV_4456E0_PATH_SS, "%straffic\\%s\\%s.viv");
        assert_eq!(R630JV_4456E0_PATH_PURSUIT, "%straffic\\pursuit\\%s\\%s.viv");
        assert_eq!(R630JV_4456E0_PATH_KNOC, "%sknoc\\car.viv");
        assert_eq!(R630JV_4456E0_FMT_SHORT_TAIL, b"\\%s.viv\0");
        assert_eq!(R630JV_4456E0_D34_SPLIT, 15);
        assert_eq!(R630JV_4456E0_D34_PURSUIT_END, 20);
        assert_eq!(R630JV_4456E0_D34_SS_ADD, 50);
        assert_eq!(R630JV_4456E0_D34_PURSUIT_ADD, 483);
        assert_eq!(R630JV_4456E0_OBJ_SS_END, 49);
        assert_eq!(R630JV_4456E0_HANDLE_TAG, 0x10);
        assert_eq!(R630JV_4456E0_FMT_SS_EA, 0x0059_2FDE);
        assert_eq!(R630JV_4456E0_FMT_PURSUIT_EA, 0x0059_2FF2);
        assert_eq!(R630JV_4456E0_FMT_KNOC_EA, 0x0059_300E);
        let base = "B/";
        let n720 = "N720";
        let n780 = "N780";
        let pre = "P690";
        // 7C4D30&2 == 0 path: id ranges.
        let id_cases: [(i32, &str, bool); 8] = [
            (0, "P690\\N780.viv", true),
            (49, "P690\\N780.viv", true),
            (50, "B/traffic\\N720\\N780.viv", false),
            (499, "B/traffic\\N720\\N780.viv", false),
            (500, "B/traffic\\pursuit\\N720\\N780.viv", false),
            (599, "B/traffic\\pursuit\\N720\\N780.viv", false),
            (600, "B/traffic\\N720\\N780.viv", false),
            (-1, "B/traffic\\N720\\N780.viv", false),
        ];
        for &(id, want, short) in id_cases.iter() {
            let o = r630jv_4456e0_model(0, 0, id, base, n720, n780, pre, 0x1234);
            assert_eq!(o.path, want, "id={}", id);
            assert_eq!(o.used_short, short, "id={}", id);
            assert_eq!(o.handle, 0x1234);
        }
        // 7C4D30&2 != 0 path: 7C4D34 thresholds 15/20.
        let d_cases: [(u32, &str); 6] = [
            (0, "B/traffic\\N720\\N780.viv"),
            (14, "B/traffic\\N720\\N780.viv"),
            (15, "B/traffic\\pursuit\\N720\\N780.viv"),
            (20, "B/traffic\\pursuit\\N720\\N780.viv"),
            (21, "B/knoc\\car.viv"),
            (0x100, "B/knoc\\car.viv"),
        ];
        for &(d34, want) in d_cases.iter() {
            let o = r630jv_4456e0_model(2, d34, 500, base, n720, n780, pre, 7);
            assert_eq!(o.path, want, "d34={}", d34);
            assert!(!o.used_short);
            assert_eq!(o.handle, 7);
        }
        // Only bit 1 of 7C4D30 is tested.
        let o = r630jv_4456e0_model(0xFFFF_FFFD, 100, 0, base, n720, n780, pre, 0);
        assert_eq!(o.path, "P690\\N780.viv");
    }

    #[test]
    fn r630jv_4a49b0_field_assign() {
        assert_eq!(obs("4A49B0.7C4BF4"), [0; 7]);
        assert_eq!(obs("4A49B0.741404"), [0; 7]);
        assert_eq!(R630JV_4A49B0_MODE2, 2);
        assert_eq!(R630JV_4A49B0_INIT_ADD, 60);
        assert_eq!(R630JV_4A49B0_FLAG_BIT, 0x80);
        assert_eq!(R630JV_4A49B0_RACER_FIELD_1F8, 504);
        assert_eq!(R630JV_4A49B0_RACER_FIELD_230, 560);
        assert_eq!(R630JV_4A49B0_RACER_FIELD_2A4, 676);
        assert_eq!(R630JV_4A49B0_RACER_FIELD_2AC, 684);
        let cat0 = [Some(0usize), None, Some(2)];
        let cat2 = [None, Some(1usize), None];
        let cat4 = [Some(1usize), None, None];
        let mut rs = [
            R630Jv4a49Racer {
                f1f8: 0x80,
                f2ac: 0,
                f230: 10,
                f2a4: 0,
            },
            R630Jv4a49Racer {
                f1f8: 0,
                f2ac: 0,
                f230: 100,
                f2a4: 0,
            },
            R630Jv4a49Racer {
                f1f8: 0,
                f2ac: 0,
                f230: 7,
                f2a4: 0,
            },
        ];
        let o = r630jv_4a49b0_model(2, &mut rs, &cat0, &cat2, &cat4);
        assert_eq!(o.ret, 3);
        assert_eq!(o.events, vec!["4A5700", "4A5700", "4A5700"]);
        assert_eq!(rs[0].f2ac, 2);
        assert_eq!(rs[1].f2ac, 0);
        assert_eq!(rs[0].f230, 10); // cat2/cat4 only list racer 1
        assert_eq!(rs[1].f230, 72);
        assert_eq!(rs[2].f230, 7);
        assert_eq!(rs[0].f2a4, 1);
        assert_eq!(rs[1].f2a4, 0);
        assert_eq!(rs[2].f2a4, 3);
        // mode !=2: no f2ac rewrite, even with the flag set.
        let mut rs = [
            R630Jv4a49Racer {
                f1f8: 0x80,
                f2ac: 0,
                f230: 10,
                f2a4: 0,
            },
            R630Jv4a49Racer::default(),
            R630Jv4a49Racer::default(),
        ];
        r630jv_4a49b0_model(0, &mut rs, &cat0, &cat2, &cat4);
        assert_eq!(rs[0].f2ac, 0);
        // 0x80 is the only tested bit: 0x7F does not trigger, 0x81 does.
        let mut rs = [
            R630Jv4a49Racer {
                f1f8: 0x7F,
                ..Default::default()
            },
            R630Jv4a49Racer::default(),
            R630Jv4a49Racer::default(),
        ];
        r630jv_4a49b0_model(2, &mut rs, &cat0, &cat2, &cat4);
        assert_eq!(rs[0].f2ac, 0);
        let mut rs = [
            R630Jv4a49Racer {
                f1f8: 0x81,
                ..Default::default()
            },
            R630Jv4a49Racer::default(),
            R630Jv4a49Racer::default(),
        ];
        r630jv_4a49b0_model(2, &mut rs, &cat0, &cat2, &cat4);
        assert_eq!(rs[0].f2ac, 2);
        // missing cat0[0]: no f230 redistribution, but f2a4 still assigned by index.
        let no0 = [None, None, Some(2usize)];
        let mut rs = [
            R630Jv4a49Racer {
                f1f8: 0,
                f2ac: 0,
                f230: 10,
                f2a4: 0,
            },
            R630Jv4a49Racer {
                f1f8: 0,
                f2ac: 0,
                f230: 100,
                f2a4: 0,
            },
            R630Jv4a49Racer {
                f1f8: 0,
                f2ac: 0,
                f230: 7,
                f2a4: 0,
            },
        ];
        let o = r630jv_4a49b0_model(0, &mut rs, &no0, &cat2, &cat4);
        assert_eq!(o.ret, 3);
        assert_eq!(rs[1].f230, 100);
        assert_eq!(rs[0].f230, 10);
        assert_eq!(rs[2].f2a4, 3);
        assert_eq!(rs[0].f2a4, 0);
        // empty racer list returns 0 and still calls 4A5700.
        let mut rs0: [R630Jv4a49Racer; 0] = [];
        let o = r630jv_4a49b0_model(0, &mut rs0, &[], &[], &[]);
        assert_eq!(o.ret, 0);
        assert_eq!(o.events.len(), 3);
    }
}
