//! Round 632 Batch KN -- dump-numeric alignment of 12 functions (741..777 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays body, the byte-pinned code in the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`; never raw VA indexing), and the state
//! extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (9128 bytes total). The
//! const tables below are the dumped globals/immediates that drive the models;
//! `R632KN_U32_OBS` / `R632KN_F32_OBS` / `R632KN_U64_OBS` hold the observed value in
//! each of the seven dumps in `R632KN_DUMPS` order. The tests are table-driven.

#![allow(dead_code)]

pub const R632KN_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R632KnFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R632KN_FUNCS: [R632KnFn; 12] = [
    R632KnFn {
        name: "sub_40FF70",
        ea: 0x0040_FF70,
        size: 741,
        sha256: "235be99bef3e2a8a585d81d5d8a5c2b9c26d0814d13abd4c36c29d907dcdc5cb",
        fnv64: 0x72D9_89EC_DF5D_FCEC,
        semantic: "v13=a1; v14=32; sub_5191E0(a2,*a1)!=0 -> return; 5CCA44=32/32; 5CCA40=float(1.0/32); if (byte[v13+1448]&4)==0: if byte[v13+5]!=0 || f[v13+32]<0.9 -> zero 313/320/324/325/315, v4=dword[v13+285], if dword[v4+372]+500>=dword[v13+312] -> v13[312]=dword[v4+372] else v13[312]-=500; else -> zero 179/315/313/324/325, if 853B58!=0: word[v13+210]==0 -> sub_546FE0(32,v12), rows v13[5..7] and v13[22..24] times 3x3 v12 -> v13[269..271]/[272..274]; (byte[v13+505]&2)!=0: mode dword[v13+512] in {1,4,5} -> 40FD90; else byte[v13+1448]>=0 -> 40FB90 else 40FA70; else (853B58==0): zero v13[5..7] and v13[22..24]",
        test: "r632kn_40ff70_scale_and_timer",
    },
    R632KnFn {
        name: "sub_5029B0",
        ea: 0x0050_29B0,
        size: 746,
        sha256: "a12b85b23689574aabb374c1be5e00500d3446008389cf1a98ceb6852ab37aa3",
        fnv64: 0xDA8F_272B_19BF_70F5,
        semantic: "entry gate (bits as int): i32bits[a1+1360]>=0.5, i32bits[a1+1356]>=0.75, |f[a1+1124]|>64.0, |f[a1+1084]|>5.0 -> otherwise damp: if |f1124|<4.0 && byte[a1+1107]==0 -> f[a1+1092]*=0.95, else f[a1+1092]=0; radius=|f1092|*2pi*f[dword[a1+1140]+0x210]*0.5; block A when |f1084|<=|f1076|: if |f1084|<radius && |f1076|<radius -> f1092*=max(|f1084|/radius,0.98) else *= (|f1280|<0.2 ? 0.9 : 0.95), then scale f[a1+20..28] and [ebx+0..8] by (|f1084|<5.0 ? 0.7 : 0.8); block B when |f1084|>|f1076|: same both-lt-radius ratio test, otherwise *= (|f1280|>=0.2 ? 0.99 : 0.95)",
        test: "r632kn_5029b0_damp_radius",
    },
    R632KnFn {
        name: "sub_510E30",
        ea: 0x0051_0E30,
        size: 747,
        sha256: "9ca93f85f8bd03e812fb7fc8ed496faf875a1767a63029c17899ca8fb04d4184",
        fnv64: 0x3F75_3DCD_2053_4175,
        semantic: "update order: a1==0 -> 469530; 469130,5234E0,523320,522FD0; if (8287C0&1): (8287C0&1 && a1==0) -> 9E8010, 469170(6,1); 4CD4A0(&828FE8),829050=v4,829054=v5,510C90; a1==0 -> 469550,469530; (8287C0&1) -> 469170(6,1); if 8287C8!=0: 435080,510C50,(v6[2],v6[3]),510C90, [469550,469530], 521E80,510C50,(v6[4],v6[5]),510C90, 50FC70,510C50,(v6[6],v6[7]),510C90, 529F00,523450 -> v1=v7; else 435080,[469550,469530],521E80,50FC70,529F00,523290 -> v1=v6; then 510C90,5448E0,510C90,544A40,510C90,529F50,510C90; a1==0: {7C4BEC!=1: 469390,4D1C80}, 51A360,469390,4CF3C0; a1==1: 510D90,469390,4D5B60; a1>=2 skip; 469430,510DC0; a1==0 -> 469550; (8287C0&1) -> 469170(6,0)",
        test: "r632kn_510e30_stage_plan",
    },
    R632KnFn {
        name: "sub_4BA4B0",
        ea: 0x004B_A4B0,
        size: 749,
        sha256: "817e64478b72615536bb65d27f3fdc4ee705c255b61d9aa210772b3d10d8a827",
        fnv64: 0x8E2C_822B_149D_6804,
        semantic: "if sub_4EC810()==0: byte[a1+8]&=~0x20, word[a1+200]=0, byte[a1+202]=0xFF, return; v7 = word[a1+200]!=0 ? 2 : sub_4B9110(a1); v7==2: byte8|=0x20, word200=1, v6 from 821B30 window (>=4B91D0 ? (4B9170<=821B30 ? 821B30-4B9170 : 0) : 4B9260) and if 4B9290!=v6 -> 4B9450(a1,v6,0); v7==3/4 -> byte[a1+8]|=0x20 and stamp dword[a1+196]=9E6D54 and byte[a1+202]=v7; step = (0<f[a1+96]<=1.0) ? f96 : f100; diff = 9E6D54==stamp ? 0 : 9E6D54-stamp; if diff>=0x20: state 3 -> f[a1+112]-=step clamp 0, state 4 -> += step clamp 1.0, then 4B9390(a1,value,0), stamp=9E6D54; stray state -> byte202=0xFF",
        test: "r632kn_4ba4b0_slider_step",
    },
    R632KnFn {
        name: "sub_5395C0",
        ea: 0x0053_95C0,
        size: 755,
        sha256: "aeeadddf6bfbd0cec9e0d17a22ed49a3856bd85fbe340652abac786cea035d48",
        fnv64: 0xA68A_64A9_D418_C748,
        semantic: "if 8287C8!=0 && 7C4CE4==3 && 7C4CF8!=0: two light quads at 64F1A8+288 and +672; per base: if sub_43AC40(*(int*)(base+340)>>3)!=0: a=base[15]*0.77, c=base[16]*0.98; p=base[0..2]+base[6..8]*a; point=p+base[9..11]*c; 4E3020(a1,point,-145566,2.0,0,0.0); jitter=(853B5C&0x3F)*0.015625; 4E3610(a1,point,base+3,-145566,15.0,0.5,1.75,jitter,0.0)",
        test: "r632kn_5395c0_light_quads",
    },
    R632KnFn {
        name: "sub_425B60",
        ea: 0x0042_5B60,
        size: 761,
        sha256: "31af4af9f145fd8a11e258262b58db2c6f81ebe7b24c5b0655d2c8570bb9d1d6",
        fnv64: 0x0021_761B_0A4B_8878,
        semantic: "v23=(7C4BEC==1); events: id in 510..560 -> roll%8000>7900: if !v23 draw 7C4BEC first, pitch=rand&0x7F, cooldown rand%60+25, 42E1F0(pitch); id<=250 or 300..500 -> roll%8000>7900: pitch=rand&0x7F, cooldown rand%60+28, extra draw when !v23, 42E1F0; id 682..700 && word[a1+1476]<=5 -> roll%2000>1990: (if !v23 one extra draw), pitch=rand&0x7F, 42E1F0; id 643..649 && word[a1+1476]>=8 -> roll%2000>1990, same; each hit: cooldown value consumed by sub_5474D8 and pitch by 42E1F0",
        test: "r632kn_425b60_backfire_zones",
    },
    R632KnFn {
        name: "sub_4B7E20",
        ea: 0x004B_7E20,
        size: 764,
        sha256: "380ae900003ad8acac1743d7939c2d26fa9eae816ee972c7af5f1ac6527de2a4",
        fnv64: 0xFA3F_1F89_C359_AAB9,
        semantic: "delay=128; if word[a1+200]==8 && 7C4D04 in 1..4: idx=dword[a1+232]-5; if idx>=0 && sub_472060()>idx && sub_473030(idx)==7C4D04-1 (edx=ecx-1, confirmed in disassembly) && sub_474540(idx)!=0 -> delay=640; if delay+dword[a1+240] < 9E6D54: dword[a1+240]=9E6D54; switch word[a1+200]: 1:src7C4B40, 2:src7C4B94, 5:src7C4CE4, 8:src7C4D04, 9:src72B848, 10:src72B84C, 11:src sub_4B7130(), 12:src68BFD4[0], 13:src72B830 -> if src!=dword[a1+232] && byte[a1+260]==0: byte[a1+259]=1; case 3: if byte260==0 && byte259==0: byte259=1; finally if byte[a1+261]!=0 && byte[a1+259]!=0 && byte[a1+260]==0: byte259=0, byte260=1, dword[dword[a1+264]+408]=1",
        test: "r632kn_4b7e20_delay_gate",
    },
    R632KnFn {
        name: "sub_52B7C0",
        ea: 0x0052_B7C0,
        size: 766,
        sha256: "ae4e7058cf4134ce21bae372be229fa9b45c69b72e1aa5e3cc160e0c1e65c40b",
        fnv64: 0x5626_35EC_5ADB_814F,
        semantic: "budget = (dword[a1+540]>0 && 853B64<dword[a1+544]) ? 65A9D0*(dword[a1+544]-853B64)*7C4CEC/dword[a1+540] : 2764800 -> dword[a1+560]; remaining=budget-sum(dword[a1+568+4i]); zeros=count==0; if zeros && remaining>0: for zero slots: next5B2C44=u16(5B2C48*5B2C44); v13=(((prod&0xFFFF00)>>8)*(remaining/(20*zeros)))>>16; budget+=v13; slot=remaining/zeros+v13; energy: f[a1+668]=f[a1+636]; for j<7C4CEC: if (a1[636+4j]&0x7FFFFFFF)==0 && a1[568+4j]!=0 -> a1[636+4j]=f32(65A9D0*6.0*64.0/a1[568+4j]); a1+668=max; 7C4BF4==3: count=zeros*dword[a1+688]/(7C4CEC+1-zeros) loop: q=((3*((5B2C48*5B2C44&0xFFFF00)>>8))>>16), advance state, if q==0 && 7C4CAC-1>dword[a1+688] -> dword[a1+688]++; dword[a1+700]=budget; store 5B2C44/689DBC",
        test: "r632kn_52b7c0_budget_fill",
    },
    R632KnFn {
        name: "sub_4A4540",
        ea: 0x004A_4540,
        size: 772,
        sha256: "08d426f4ee6ac5c5a431839469bc600154cadf88b322ac3b95c28e47a421db84",
        fnv64: 0xFD3E_BD1B_2541_DF6A,
        semantic: "v5=(7C4BEC==1); v6=0; sub_4A5700(0,0); loop v4=start..=v5 with v10=v4+7C4D24; switch 7C4BF4: 1: entry=4A4C50 and 7C4CE4==5B9E18[42*7C4C9C] -> 4A5A30,4A4E40 x2, then flags 7C480C bits by 7C4C9C (0->bit0, 1->bit1|bit0, 2->bit2|bit1|bit0, >2 none), each new bit -> v6=240 if first else 241; 2: entry && 7C4CE4==5BA02C[49*7C4C9C] && dword[entry+684]!=2 -> for i<=7C4C9C: bit=5BA02C[49*i], 47F0B0(bit), if new: 7C4810|=1<<bit, v6=290 if first else 291; 3: 7C4CD8==0 && 7C4BEC==0 -> old=4A4470(), mask=1<<7C4CE4, 74140C==3: 7C4818[7C4CA4]|=mask, elif ==7: 7C4824[7C4CA4]|=mask, if old<4A4470() -> v6=4A44D0(new); 4: 497500(); return v6",
        test: "r632kn_4a4540_event_flags",
    },
    R632KnFn {
        name: "sub_4D7D40",
        ea: 0x004D_7D40,
        size: 774,
        sha256: "8c67d1972fc2151cf0a0b59fe9b5898583148b4b9a946ca5896950c31b8989ab",
        fnv64: 0xEFEC_AB4A_09CF_6FF9,
        semantic: "if 829060!=0 && (byte_821B39&1): 8ADBF4=0; v3=-1; for i<dword_810630[a1]: if 853B84>=f[810638+4*(80a1+5i)] && 853B88>=f[81063C..] && 853B84<=f[810640..] && 853B88<=f[810644..] -> v3=i, break; if v3!=-1 and (byte[661A88[810648[80a1+5v3]]+504]&1)==0 || dword[+684] not 3 and not 4, and (7C4BE4!=2 || 8290AC==0): if 7C4BE4<2 || x<853A98*0.3125 || x>853A98*0.6875 || y<853A9C*0.91 || y>853A9C*0.99 -> unk_821B38=0, 7C4D28[a1]=810648[...], sub_43A990(a1, 7C4D28[a1])",
        test: "r632kn_4d7d40_panel_hit",
    },
    R632KnFn {
        name: "sub_426960",
        ea: 0x0042_6960,
        size: 776,
        sha256: "51ac12d9597de753316c48149916f0db65cabd844e2257e2bdb25bf25e206050",
        fnv64: 0xFDBF_E188_44EE_0C16,
        semantic: "v28=sub_439AB0(a2,id); v27=(7C4BEC==1); id in 811..831 or id<16 -> roll%8000>7850: pitch=rand&0x7F, cooldown rand%100+28, (if !v27 extra draw), 42E1F0; else if id in 280..296 or 477..488: roll%8000>7875: pitch=rand&0x7F, cooldown rand%100+28, 42E1F0; independent tail: if v28==0: roll%8000>7950: pitch=rand&0x7F, cooldown rand%70+28, 42E1F0",
        test: "r632kn_426960_rand_thresholds",
    },
    R632KnFn {
        name: "sub_50FF60",
        ea: 0x0050_FF60,
        size: 777,
        sha256: "e4b2ad5744101659bab6513b47ae83f0e5115bb1ba1cc79242b0972fd51f9c0d",
        fnv64: 0x3F14_BE97_3F94_E23F,
        semantic: "if 852E34==0 return result; copy aNfsHighStakes_1 (59E4FB \"NFS High Stakes\") to 64-byte v10; v11=1; v12=852960; result==0: mode 7C4BF4 0->(v13=3,v14=5,++852E4C), 1->(3,8,++852E58), 2->(3,2,++852E40), else return; v15=11, v21=++852E64, v16=13, v22=852E6C=sub_5105D0(); result==2: v13=6; mode0->(v14=6,++852E50, 852E48+=(i16)a2, v15=4,v21=852E48, v16=5,v22=max(852E50,852E4C)); mode1->(v14=9,++852E5C, 852E54+=a2, v15=7,v21=852E54, v16=8,v22=max(852E5C,852E58)); mode2->(v14=3,++852E44, 852E3C+=a2, v15=1,v21=852E3C, v16=2,v22=max(852E44,852E40)); then v17=12,v23=++852E68, v18=10,v24=852E3C+852E54+852E48, v19=13,v25=852E6C=sub_5105D0(); sub_514AC0(); return 825EF8(v10, ...,0); result==1 returns immediately",
        test: "r632kn_50ff60_record_fields",
    },
];

pub const R632KN_TOTAL_BYTES: u32 = 9128;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R632KN_DUMPS)
// ---------------------------------------------------------------------------

pub struct R632KnU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R632KN_U32_OBS: &[R632KnU32Obs] = &[
    R632KnU32Obs {
        label: "5CCA40",
        ea: 0x005C_CA40,
        vals: [
            0x3D00_0000,
            0x3D00_0000,
            0x3D00_0000,
            0x3D00_0000,
            0x3D00_0000,
            0,
            0x3D00_0000,
        ],
    },
    R632KnU32Obs {
        label: "5CCA44",
        ea: 0x005C_CA44,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R632KnU32Obs {
        label: "853B58",
        ea: 0x0085_3B58,
        vals: [1, 0, 0, 1, 1, 0, 0],
    },
    R632KnU32Obs {
        label: "8287C0",
        ea: 0x0082_87C0,
        vals: [8; 7],
    },
    R632KnU32Obs {
        label: "8287C8",
        ea: 0x0082_87C8,
        vals: [1; 7],
    },
    R632KnU32Obs {
        label: "7C4BEC",
        ea: 0x007C_4BEC,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "828FE8",
        ea: 0x0082_8FE8,
        vals: [0, 0, 1, 0, 0, 0, 0],
    },
    R632KnU32Obs {
        label: "829050",
        ea: 0x0082_9050,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "829054",
        ea: 0x0082_9054,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "821B30",
        ea: 0x0082_1B30,
        vals: [365, 365, 365, 365, 365, 359, 56],
    },
    R632KnU32Obs {
        label: "9E6D54",
        ea: 0x009E_6D54,
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R632KnU32Obs {
        label: "7C4CE4",
        ea: 0x007C_4CE4,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "7C4CF8",
        ea: 0x007C_4CF8,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "64F1A8",
        ea: 0x0064_F1A8,
        vals: [
            96_130_880, 52_549_440, 53_270_336, 52_680_512, 52_549_440, 0, 52_025_152,
        ],
    },
    R632KnU32Obs {
        label: "7C4D04",
        ea: 0x007C_4D04,
        vals: [2; 7],
    },
    R632KnU32Obs {
        label: "7C4B40",
        ea: 0x007C_4B40,
        vals: [10; 7],
    },
    R632KnU32Obs {
        label: "7C4B94",
        ea: 0x007C_4B94,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "72B848",
        ea: 0x0072_B848,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "72B84C",
        ea: 0x0072_B84C,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "68BFD4",
        ea: 0x0068_BFD4,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "72B830",
        ea: 0x0072_B830,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "689DBC",
        ea: 0x0068_9DBC,
        vals: [
            2_900_538_775,
            1_780_135_499,
            747_195_943,
            526_231_959,
            266_630_959,
            0,
            2_095_049_247,
        ],
    },
    R632KnU32Obs {
        label: "5B2C44",
        ea: 0x005B_2C44,
        vals: [
            46_487,
            46_667,
            20_007,
            43_415,
            30_511,
            4_168_396_545,
            59_935,
        ],
    },
    R632KnU32Obs {
        label: "5B2C48",
        ea: 0x005B_2C48,
        vals: [
            81_753_235,
            83_969_625,
            84_042_093,
            112_316_563,
            112_377_093,
            1,
            179_530_453,
        ],
    },
    R632KnU32Obs {
        label: "853B64",
        ea: 0x0085_3B64,
        vals: [512, 512, 512, 512, 512, 0, 512],
    },
    R632KnU32Obs {
        label: "65A9D0",
        ea: 0x0065_A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R632KnU32Obs {
        label: "7C4CEC",
        ea: 0x007C_4CEC,
        vals: [2; 7],
    },
    R632KnU32Obs {
        label: "7C4BF4",
        ea: 0x007C_4BF4,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "7C4CAC",
        ea: 0x007C_4CAC,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "7C4D24",
        ea: 0x007C_4D24,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "7C4C9C",
        ea: 0x007C_4C9C,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "7C480C",
        ea: 0x007C_480C,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "7C4810",
        ea: 0x007C_4810,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "7C4CD8",
        ea: 0x007C_4CD8,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "74140C",
        ea: 0x0074_140C,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "7C4818",
        ea: 0x007C_4818,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "7C4824",
        ea: 0x007C_4824,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "7C4CA4",
        ea: 0x007C_4CA4,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "5B9E18",
        ea: 0x005B_9E18,
        vals: [5; 7],
    },
    R632KnU32Obs {
        label: "5BA02C",
        ea: 0x005B_A02C,
        vals: [7; 7],
    },
    R632KnU32Obs {
        label: "829060",
        ea: 0x0082_9060,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "821B39",
        ea: 0x0082_1B39,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "8ADBF4",
        ea: 0x008A_DBF4,
        vals: [1, 1, 1, 1, 1, 0, 0],
    },
    R632KnU32Obs {
        label: "810630",
        ea: 0x0081_0630,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R632KnU32Obs {
        label: "810648",
        ea: 0x0081_0648,
        vals: [7, 7, 7, 7, 7, 0, 7],
    },
    R632KnU32Obs {
        label: "661A88",
        ea: 0x0066_1A88,
        vals: [
            6_692_248, 6_692_248, 6_692_248, 6_692_248, 6_692_248, 0, 6_692_248,
        ],
    },
    R632KnU32Obs {
        label: "7C4BE4",
        ea: 0x007C_4BE4,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "8290AC",
        ea: 0x0082_90AC,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "853A98",
        ea: 0x0085_3A98,
        vals: [3840, 3840, 3840, 3840, 3840, 640, 3840],
    },
    R632KnU32Obs {
        label: "853A9C",
        ea: 0x0085_3A9C,
        vals: [2160, 2160, 2160, 2160, 2160, 480, 2160],
    },
    R632KnU32Obs {
        label: "853B84",
        ea: 0x0085_3B84,
        vals: [365, 365, 365, 365, 365, 0, 339],
    },
    R632KnU32Obs {
        label: "853B88",
        ea: 0x0085_3B88,
        vals: [460, 460, 460, 460, 460, 0, 464],
    },
    R632KnU32Obs {
        label: "852E34",
        ea: 0x0085_2E34,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852960",
        ea: 0x0085_2960,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E3C",
        ea: 0x0085_2E3C,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E40",
        ea: 0x0085_2E40,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E44",
        ea: 0x0085_2E44,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E48",
        ea: 0x0085_2E48,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E4C",
        ea: 0x0085_2E4C,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E50",
        ea: 0x0085_2E50,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E54",
        ea: 0x0085_2E54,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E58",
        ea: 0x0085_2E58,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E5C",
        ea: 0x0085_2E5C,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E60",
        ea: 0x0085_2E60,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E64",
        ea: 0x0085_2E64,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E68",
        ea: 0x0085_2E68,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "852E6C",
        ea: 0x0085_2E6C,
        vals: [0; 7],
    },
    R632KnU32Obs {
        label: "825EF8",
        ea: 0x0082_5EF8,
        vals: [0; 7],
    },
];

pub struct R632KnF32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub bits: [u32; 7],
}

pub const R632KN_F32_OBS: &[R632KnF32Obs] = &[
    R632KnF32Obs {
        label: "59BDF8",
        ea: 0x0059_BDF8,
        bits: [0x4280_0000; 7],
    },
    R632KnF32Obs {
        label: "59BDFC",
        ea: 0x0059_BDFC,
        bits: [0x40A0_0000; 7],
    },
    R632KnF32Obs {
        label: "59BE00",
        ea: 0x0059_BE00,
        bits: [0x4080_0000; 7],
    },
    R632KnF32Obs {
        label: "59BE04",
        ea: 0x0059_BE04,
        bits: [0x3F73_3333; 7],
    },
    R632KnF32Obs {
        label: "59BE08",
        ea: 0x0059_BE08,
        bits: [0x40C9_0FDB; 7],
    },
    R632KnF32Obs {
        label: "59BE18",
        ea: 0x0059_BE18,
        bits: [0x3F7A_E148; 7],
    },
    R632KnF32Obs {
        label: "59BE1C",
        ea: 0x0059_BE1C,
        bits: [0x3E4C_CCCD; 7],
    },
    R632KnF32Obs {
        label: "59BE20",
        ea: 0x0059_BE20,
        bits: [0x3F7D_70A4; 7],
    },
    R632KnF32Obs {
        label: "59BE30",
        ea: 0x0059_BE30,
        bits: [0x3F66_6666; 7],
    },
    R632KnF32Obs {
        label: "59BE34",
        ea: 0x0059_BE34,
        bits: [0x3F33_3333; 7],
    },
    R632KnF32Obs {
        label: "59BE38",
        ea: 0x0059_BE38,
        bits: [0x3F4C_CCCD; 7],
    },
    R632KnF32Obs {
        label: "5A975C",
        ea: 0x005A_975C,
        bits: [0x3F45_1EB8; 7],
    },
    R632KnF32Obs {
        label: "5A976C",
        ea: 0x005A_976C,
        bits: [0x3C80_0000; 7],
    },
    R632KnF32Obs {
        label: "810638",
        ea: 0x0081_0638,
        bits: [0x4190_0000; 7],
    },
    R632KnF32Obs {
        label: "81063C",
        ea: 0x0081_063C,
        bits: [0x44CD_6000; 7],
    },
    R632KnF32Obs {
        label: "810640",
        ea: 0x0081_0640,
        bits: [0x436A_0000; 7],
    },
    R632KnF32Obs {
        label: "810644",
        ea: 0x0081_0644,
        bits: [0x44D4_F000; 7],
    },
];

pub struct R632KnU64Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u64; 7],
}

pub const R632KN_U64_OBS: &[R632KnU64Obs] = &[
    R632KnU64Obs {
        label: "5917A8",
        ea: 0x0059_17A8,
        vals: [0x3FEC_CCCC_CCCC_CCCD; 7],
    },
    R632KnU64Obs {
        label: "59BE10",
        ea: 0x0059_BE10,
        vals: [0x3FE0_0000_0000_0000; 7],
    },
    R632KnU64Obs {
        label: "59BE28",
        ea: 0x0059_BE28,
        vals: [0x4000_0000_0000_0000; 7],
    },
    R632KnU64Obs {
        label: "5A9764",
        ea: 0x005A_9764,
        vals: [0x3FEF_5C28_F5C2_8F5C; 7],
    },
    R632KnU64Obs {
        label: "59F068",
        ea: 0x0059_F068,
        vals: [0x4018_0000_0000_0000; 7],
    },
    R632KnU64Obs {
        label: "59F070",
        ea: 0x0059_F070,
        vals: [0x4050_0000_0000_0000; 7],
    },
    R632KnU64Obs {
        label: "599AFB",
        ea: 0x0059_9AFB,
        vals: [0x3FD4_0000_0000_0000; 7],
    },
    R632KnU64Obs {
        label: "599B03",
        ea: 0x0059_9B03,
        vals: [0x3FE6_0000_0000_0000; 7],
    },
    R632KnU64Obs {
        label: "599B0B",
        ea: 0x0059_9B0B,
        vals: [0x3FED_1EB8_51EB_851F; 7],
    },
    R632KnU64Obs {
        label: "599B13",
        ea: 0x0059_9B13,
        vals: [0x3FEF_EB85_1EB8_51EC; 7],
    },
];

// ---------------------------------------------------------------------------
// sub_40FF70 -- actor pose timer reset / mode dispatch
// ---------------------------------------------------------------------------

pub const R632KN_40FF70_DIVISOR: u32 = 32;
pub const R632KN_40FF70_MODE_DONE: u8 = 4;
pub const R632KN_40FF70_AUX_MODE: u8 = 2;
pub const R632KN_40FF70_TIMER_WINDOW: u32 = 500;
pub const R632KN_40FF70_STEER_MODES: [u32; 3] = [1, 4, 5];
pub const R632KN_40FF70_F32_FLOOR: f32 = 0.9;

pub fn r632kn_40ff70_recip(divisor: u32) -> (u32, u32) {
    (32 / divisor, ((1.0_f64 / divisor as f64) as f32).to_bits())
}

pub fn r632kn_40ff70_runs(mode_byte: u8) -> bool {
    mode_byte & R632KN_40FF70_MODE_DONE == 0
}

pub fn r632kn_40ff70_reset(byte5: u8, at32: f32) -> bool {
    byte5 != 0 || at32 < R632KN_40FF70_F32_FLOOR
}

pub fn r632kn_40ff70_clock(old: u32, anchor: u32) -> u32 {
    if anchor.wrapping_add(R632KN_40FF70_TIMER_WINDOW) >= old {
        anchor
    } else {
        old - R632KN_40FF70_TIMER_WINDOW
    }
}

pub fn r632kn_40ff70_steer_mode(mode: u32) -> bool {
    matches!(mode, 1 | 4 | 5)
}

pub const R632KN_40FF70_CASES: &[(u8, u8, f32, bool, bool)] = &[
    (0, 0, 0.9, true, false),
    (0, 0, 0.89, true, true),
    (0, 1, 2.0, true, true),
    (4, 0, 0.0, false, true),
    (2, 2, 0.5, true, true),
    (5, 0, 0.5, false, true),
];

pub const R632KN_40FF70_CLOCK_CASES: &[(u32, u32, u32)] = &[
    (100, 0, 0),
    (100, 200, 200),
    (600, 0, 100),
    (500, 0, 0),
    (1000, 600, 600),
    (1000, 400, 500),
];

// ---------------------------------------------------------------------------
// sub_5029B0 -- vertical damping / radius clamp state machine
// ---------------------------------------------------------------------------

pub const R632KN_5029B0_MIN1360_BITS: u32 = 0x3F00_0000;
pub const R632KN_5029B0_MIN1356_BITS: u32 = 0x3F40_0000;
pub const R632KN_5029B0_ABS_X1124: f32 = 64.0;
pub const R632KN_5029B0_ABS_X1084: f32 = 5.0;
pub const R632KN_5029B0_ABS_X1124_LOW: f32 = 4.0;
pub const R632KN_5029B0_ABS_X1280: f32 = 0.2;
pub const R632KN_5029B0_RATIO_FLOOR: f32 = 0.98;
pub const R632KN_5029B0_DAMP_095: f32 = 0.95;
pub const R632KN_5029B0_DAMP_090: f32 = 0.9;
pub const R632KN_5029B0_DAMP_099: f32 = 0.99;
pub const R632KN_5029B0_SCALE_LOW: f32 = 0.7;
pub const R632KN_5029B0_SCALE_HIGH: f32 = 0.8;
pub const R632KN_5029B0_TAU: f32 = 6.2831855;
pub const R632KN_5029B0_RADIUS_HALF: f64 = 0.5;
pub const R632KN_5029B0_RAND_GATE: f64 = 2.0;

pub fn r632kn_5029b0_gate(f1360: f32, f1356: f32, f1124: f32, f1084: f32) -> bool {
    (f1360.to_bits() as i32) >= R632KN_5029B0_MIN1360_BITS as i32
        && (f1356.to_bits() as i32) >= R632KN_5029B0_MIN1356_BITS as i32
        && f1124.abs() > R632KN_5029B0_ABS_X1124
        && f1084.abs() > R632KN_5029B0_ABS_X1084
}

pub fn r632kn_5029b0_radius(f1092: f32, f210: f32) -> f32 {
    f1092.abs() * R632KN_5029B0_TAU * f210 * 0.5
}

/// Block A when `|f1084| <= |f1076|` (CF or ZF set), block B when greater.
pub fn r632kn_5029b0_block_a(abs1084: f32, abs1076: f32) -> bool {
    abs1084 <= abs1076
}

pub fn r632kn_5029b0_ratio_branch(abs1084: f32, abs1076: f32, radius: f32) -> bool {
    abs1084 < radius && abs1076 < radius
}

pub fn r632kn_5029b0_floor_ratio(abs1084: f32, radius: f32) -> f32 {
    (abs1084 / radius).abs().max(R632KN_5029B0_RATIO_FLOOR)
}

pub fn r632kn_5029b0_damp_slow(abs1280: f32) -> f32 {
    if abs1280 < R632KN_5029B0_ABS_X1280 {
        R632KN_5029B0_DAMP_090
    } else {
        R632KN_5029B0_DAMP_095
    }
}

pub fn r632kn_5029b0_damp_fast(abs1280: f32) -> f32 {
    if abs1280 >= R632KN_5029B0_ABS_X1280 {
        R632KN_5029B0_DAMP_099
    } else {
        R632KN_5029B0_DAMP_095
    }
}

pub fn r632kn_5029b0_scale(abs1084: f32) -> f32 {
    if abs1084 < R632KN_5029B0_ABS_X1084 {
        R632KN_5029B0_SCALE_LOW
    } else {
        R632KN_5029B0_SCALE_HIGH
    }
}

pub const R632KN_5029B0_GATE_CASES: &[(f32, f32, f32, f32, bool)] = &[
    (0.5, 0.75, 64.1, 5.1, true),
    (0.49, 0.75, 64.1, 5.1, false),
    (0.5, 0.74, 64.1, 5.1, false),
    (0.5, 0.75, 64.0, 5.1, false),
    (0.5, 0.75, 64.1, 5.0, false),
    (0.5, 0.75, -65.0, -6.0, true),
    (0.5, 0.75, 3.9, 1.0, false),
    (1.0, 1.0, 0.0, 0.0, false),
];

pub const R632KN_5029B0_SLOW_CASES: &[(f32, f32)] =
    &[(0.0, 0.9), (0.19, 0.9), (0.2, 0.95), (1.0, 0.95)];

pub const R632KN_5029B0_FAST_CASES: &[(f32, f32)] =
    &[(0.0, 0.95), (0.19, 0.95), (0.2, 0.99), (1.0, 0.99)];

pub const R632KN_5029B0_SCALE_CASES: &[(f32, f32)] =
    &[(0.0, 0.7), (4.9, 0.7), (5.0, 0.8), (9.0, 0.8)];

pub const R632KN_5029B0_RATIO_CASES: &[(f32, f32, f32)] = &[
    (0.5, 1.0, 0.98),
    (0.98, 1.0, 0.98),
    (0.99, 1.0, 0.99),
    (1.5, 1.0, 1.5),
];

pub const R632KN_5029B0_BLOCK_CASES: &[(f32, f32, bool, bool)] = &[
    (0.5, 0.75, true, true),
    (1.0, 1.0, true, false),
    (0.5, 1.0, true, false),
    (1.0, 0.5, false, false),
    (0.75, 0.5, false, true),
    (1.5, 0.5, false, false),
];

// ---------------------------------------------------------------------------
// sub_510E30 -- frame update orchestration
// ---------------------------------------------------------------------------

pub const R632KN_510E30_PRELUDE: &[&str] =
    &["469130", "5234E0", "523320", "522FD0", "4CD4A0", "510C90"];
pub const R632KN_510E30_SOUND_ON: &[&str] = &["9E8010", "469170(6,1)"];
pub const R632KN_510E30_MUSIC_ON: &[&str] = &[
    "435080", "510C50", "510C90", "521E80", "510C50", "510C90", "50FC70", "510C50", "510C90",
    "529F00", "523450", "510C90", "5448E0", "510C90", "544A40", "510C90", "529F50", "510C90",
];
pub const R632KN_510E30_MUSIC_OFF: &[&str] = &[
    "435080", "521E80", "50FC70", "529F00", "523290", "510C90", "5448E0", "510C90", "544A40",
    "510C90", "529F50", "510C90",
];
pub const R632KN_510E30_CLOSE: &[&str] = &["469430", "510DC0"];

pub fn r632kn_510e30_sound_on(flag8287c0: u32) -> bool {
    flag8287c0 & 1 != 0
}

pub fn r632kn_510e30_mode_stages(v8: u32, sevenbec: u32) -> Vec<&'static str> {
    match v8 {
        0 => {
            let mut v = Vec::new();
            if sevenbec != 1 {
                v.extend_from_slice(&["469390", "4D1C80"]);
            }
            v.extend_from_slice(&["51A360", "469390", "4CF3C0"]);
            v
        }
        1 => vec!["510D90", "469390", "4D5B60"],
        _ => Vec::new(),
    }
}

pub const R632KN_510E30_MODE_CASES: &[(u32, u32, &[&str])] = &[
    (0, 0, &["469390", "4D1C80", "51A360", "469390", "4CF3C0"]),
    (0, 1, &["51A360", "469390", "4CF3C0"]),
    (1, 0, &["510D90", "469390", "4D5B60"]),
    (1, 1, &["510D90", "469390", "4D5B60"]),
    (2, 0, &[]),
    (3, 0, &[]),
];

// ---------------------------------------------------------------------------
// sub_4BA4B0 -- time-gated 3/4 slider (states 3 = decrement, 4 = increment)
// ---------------------------------------------------------------------------

pub const R632KN_4BA4B0_COOLDOWN: u32 = 0x20;
pub const R632KN_4BA4B0_MAX_BITS: u32 = 0x3F80_0000;
pub const R632KN_4BA4B0_ACTIVE_FLAG: u8 = 0x20;
pub const R632KN_4BA4B0_LAST_INVALID: u8 = 0xFF;
pub const R632KN_4BA4B0_HOLD: u8 = 2;
pub const R632KN_4BA4B0_DEC: u8 = 3;
pub const R632KN_4BA4B0_INC: u8 = 4;

pub fn r632kn_4ba4b0_step(f96: f32, f100: f32) -> f32 {
    if f96 > 0.0 && f96.to_bits() <= R632KN_4BA4B0_MAX_BITS {
        f96
    } else {
        f100
    }
}

pub fn r632kn_4ba4b0_elapsed(now: u32, stamp: u32) -> u32 {
    if now == stamp {
        0
    } else {
        now.wrapping_sub(stamp)
    }
}

pub fn r632kn_4ba4b0_next_state(v7: u8, prev: u8) -> Option<u8> {
    match v7 {
        R632KN_4BA4B0_DEC if prev != R632KN_4BA4B0_DEC => Some(R632KN_4BA4B0_DEC),
        R632KN_4BA4B0_INC if prev != R632KN_4BA4B0_INC => Some(R632KN_4BA4B0_INC),
        _ => None,
    }
}

pub fn r632kn_4ba4b0_move(cur: f32, step: f32, inc: bool) -> u32 {
    let mut v = if inc { cur + step } else { cur - step };
    if v < 0.0 {
        v = 0.0;
    } else if v > 1.0 {
        v = 1.0;
    }
    v.to_bits()
}

pub const R632KN_4BA4B0_MOVE_CASES: &[(f32, f32, bool, u32)] = &[
    (0.5, 0.25, false, 0x3E80_0000),
    (0.25, 0.125, true, 0x3EC0_0000),
    (0.9, 0.25, true, 0x3F80_0000),
    (0.1, 0.25, false, 0x0000_0000),
    (1.0, 0.5, true, 0x3F80_0000),
    (0.0, 0.25, false, 0x0000_0000),
];

pub const R632KN_4BA4B0_STEP_CASES: &[(f32, f32, f32)] = &[
    (0.25, 0.5, 0.25),
    (0.0, 0.5, 0.5),
    (1.5, 0.5, 0.5),
    (1.0, 0.5, 1.0),
    (-1.0, 0.5, 0.5),
];

pub const R632KN_4BA4B0_STATE_CASES: &[(u8, u8, Option<u8>)] = &[
    (3, 0xFF, Some(3)),
    (3, 3, None),
    (4, 0xFF, Some(4)),
    (4, 4, None),
    (2, 0xFF, None),
    (4, 3, Some(4)),
];

pub const R632KN_4BA4B0_ELAPSED_CASES: &[(u32, u32, u32)] = &[
    (100, 68, 32),
    (100, 100, 0),
    (68, 100, 0xFFFF_FFE0),
    (100, 80, 20),
    (100, 69, 31),
];

// ---------------------------------------------------------------------------
// sub_5395C0 -- two light quads (position jitter)
// ---------------------------------------------------------------------------

pub const R632KN_5395C0_LIGHT_OFFSETS: [u32; 2] = [288, 672];
pub const R632KN_5395C0_ATTR_OFFSETS: [u32; 2] = [340, 724];
pub const R632KN_5395C0_SCALE_A: f32 = 0.77;
pub const R632KN_5395C0_SCALE_B: f64 = 0.98;
pub const R632KN_5395C0_JITTER: f32 = 0.015625;
pub const R632KN_5395C0_JITTER_MASK: u32 = 0x3F;
pub const R632KN_5395C0_COLOR: i32 = -145_566;
pub const R632KN_5395C0_ALPHA: f32 = 2.0;
pub const R632KN_5395C0_WIDTH: f32 = 15.0;
pub const R632KN_5395C0_PARAM: [f32; 2] = [0.5, 1.75];

pub fn r632kn_5395c0_open(music8287c8: u32, mode7c4ce4: u32, flag7c4cf8: u32) -> bool {
    music8287c8 != 0 && mode7c4ce4 == 3 && flag7c4cf8 != 0
}

/// `p` is the first axis term, `q` the final vertex passed to 4E3020/4E3610.
pub fn r632kn_5395c0_points(b: &[f32; 17]) -> ([f32; 3], [f32; 3]) {
    let a = b[15] * R632KN_5395C0_SCALE_A;
    let c = (b[16] as f64 * R632KN_5395C0_SCALE_B) as f32;
    let p = [b[0] + b[6] * a, b[1] + b[7] * a, b[2] + b[8] * a];
    let q = [p[0] + b[9] * c, p[1] + b[10] * c, p[2] + b[11] * c];
    (p, q)
}

pub fn r632kn_5395c0_jitter(tick: u32) -> f32 {
    (tick & R632KN_5395C0_JITTER_MASK) as f32 * R632KN_5395C0_JITTER
}

pub const R632KN_5395C0_BASE: [f32; 17] = [
    10.0, 20.0, 30.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 0.5, 1.0, 1.5, 0.0, 0.0, 0.0, 2.0, 1.0,
];

pub const R632KN_5395C0_P_WANT: [f32; 3] = [11.54, 23.08, 34.62];
pub const R632KN_5395C0_Q_WANT: [f32; 3] = [12.03, 24.06, 36.09];

pub const R632KN_5395C0_JITTER_CASES: &[(u32, f32)] = &[
    (0, 0.0),
    (1, 0.015625),
    (63, 0.984375),
    (64, 0.0),
    (365, 0.703125),
];

pub const R632KN_5395C0_OPEN_CASES: &[(u32, u32, u32, bool)] = &[
    (1, 3, 1, true),
    (0, 3, 1, false),
    (1, 2, 1, false),
    (1, 3, 0, false),
];

// ---------------------------------------------------------------------------
// sub_425B60 -- backfire event ranges (two RNG moduli)
// ---------------------------------------------------------------------------

pub const R632KN_425B60_MOD: u32 = 0x1F40;
pub const R632KN_425B60_TRIGGER: u32 = 0x1EDC;
pub const R632KN_425B60_FAST_MOD: u32 = 0x7D0;
pub const R632KN_425B60_FAST_TRIGGER: u32 = 0x7C6;
pub const R632KN_425B60_LEVEL_C_MAX: i32 = 5;
pub const R632KN_425B60_LEVEL_D_MIN: i32 = 8;
pub const R632KN_425B60_COOLDOWN_MOD: u32 = 0x3C;
pub const R632KN_425B60_COOLDOWN_MOD_CD: u32 = 0x64;
pub const R632KN_425B60_COOLDOWN_A: u32 = 25;
pub const R632KN_425B60_COOLDOWN_B: u32 = 28;
pub const R632KN_425B60_PITCH_MASK: u32 = 0x7F;

pub fn r632kn_425b60_zone(id: i32, level: i32) -> u8 {
    if (510..=560).contains(&id) {
        1
    } else if id <= 250 || (300..=500).contains(&id) {
        2
    } else if (682..=700).contains(&id) && level <= R632KN_425B60_LEVEL_C_MAX {
        3
    } else if (643..=649).contains(&id) && level >= R632KN_425B60_LEVEL_D_MIN {
        4
    } else {
        0
    }
}

pub fn r632kn_425b60_fires(zone: u8, roll: u32) -> bool {
    match zone {
        1 | 2 => roll % R632KN_425B60_MOD > R632KN_425B60_TRIGGER,
        3 | 4 => roll % R632KN_425B60_FAST_MOD > R632KN_425B60_FAST_TRIGGER,
        _ => false,
    }
}

pub fn r632kn_425b60_pitch(v: u32) -> u8 {
    (v & R632KN_425B60_PITCH_MASK) as u8
}

pub fn r632kn_425b60_cooldown(zone: u8, r: u32) -> u32 {
    match zone {
        1 => R632KN_425B60_COOLDOWN_A + r % R632KN_425B60_COOLDOWN_MOD,
        2 => R632KN_425B60_COOLDOWN_B + r % R632KN_425B60_COOLDOWN_MOD,
        _ => R632KN_425B60_COOLDOWN_B + r % R632KN_425B60_COOLDOWN_MOD_CD,
    }
}

pub fn r632kn_425b60_extra_draw(mode: u32) -> bool {
    mode != 1
}

pub const R632KN_425B60_ZONE_CASES: &[(i32, i32, u8)] = &[
    (510, 0, 1),
    (511, 0, 1),
    (560, 9, 1),
    (509, 0, 0),
    (561, 0, 0),
    (250, 0, 2),
    (300, 9, 2),
    (500, 9, 2),
    (251, 0, 0),
    (299, 0, 0),
    (501, 0, 0),
    (682, 5, 3),
    (682, 6, 0),
    (700, 0, 3),
    (701, 0, 0),
    (681, 0, 0),
    (643, 8, 4),
    (643, 7, 0),
    (649, 8, 4),
    (650, 8, 0),
];

pub const R632KN_425B60_ROLL_CASES: &[(u8, u32, bool)] = &[
    (0, 7999, false),
    (1, 0, false),
    (1, 7900, false),
    (1, 7901, true),
    (1, 7999, true),
    (2, 7900, false),
    (2, 7901, true),
    (3, 0, false),
    (3, 1990, false),
    (3, 1991, true),
    (3, 1999, true),
    (4, 1990, false),
    (4, 1991, true),
];

pub const R632KN_425B60_COOLDOWN_CASES: &[(u8, u32, u32)] = &[
    (1, 0, 25),
    (1, 59, 84),
    (2, 0, 28),
    (2, 59, 87),
    (3, 0, 28),
    (3, 99, 127),
    (4, 0, 28),
    (4, 99, 127),
];

// ---------------------------------------------------------------------------
// sub_4B7E20 -- tutorial/timer state notifier
// ---------------------------------------------------------------------------

pub const R632KN_4B7E20_DELAY_DEFAULT: u32 = 128;
pub const R632KN_4B7E20_DELAY_EXTENDED: u32 = 640;
pub const R632KN_4B7E20_EXT_STATE: u16 = 8;
pub const R632KN_4B7E20_INDEX_BIAS: i32 = 5;
pub const R632KN_4B7E20_GLOBAL_LIMIT: u32 = 5;
pub const R632KN_4B7E20_NOTIFY_OFFSET: u32 = 408;

pub fn r632kn_4b7e20_delay(
    state: u16,
    src: u32,
    idx: i32,
    rng_gt: bool,
    api_slot: u32,
    api_nonzero: bool,
) -> u32 {
    if state == R632KN_4B7E20_EXT_STATE
        && src != 0
        && src < R632KN_4B7E20_GLOBAL_LIMIT
        && idx >= 0
        && rng_gt
        && api_slot == src.wrapping_sub(1)
        && api_nonzero
    {
        R632KN_4B7E20_DELAY_EXTENDED
    } else {
        R632KN_4B7E20_DELAY_DEFAULT
    }
}

pub fn r632kn_4b7e20_ready(last: u32, now: u32, delay: u32) -> bool {
    last.wrapping_add(delay) < now
}

pub fn r632kn_4b7e20_source(state: u16) -> &'static str {
    match state {
        1 => "7C4B40",
        2 => "7C4B94",
        3 => "case3",
        5 => "7C4CE4",
        8 => "7C4D04",
        9 => "72B848",
        10 => "72B84C",
        11 => "sub_4B7130",
        12 => "68BFD4",
        13 => "72B830",
        _ => "-",
    }
}

pub fn r632kn_4b7e20_trigger(
    state: u16,
    has_source: bool,
    src: u32,
    cursor: u32,
    locked260: u8,
    entered259: u8,
) -> bool {
    if locked260 != 0 {
        return false;
    }
    match state {
        3 => entered259 == 0,
        1 | 2 | 5 | 8 | 9 | 10 | 11 | 12 | 13 => has_source && src != cursor,
        _ => false,
    }
}

pub fn r632kn_4b7e20_handoff(flag261: u8, flag259: u8, flag260: u8) -> bool {
    flag261 != 0 && flag259 != 0 && flag260 == 0
}

pub const R632KN_4B7E20_DELAY_CASES: &[(u16, u32, i32, bool, u32, bool, u32)] = &[
    (8, 2, 10, true, 1, true, 640),
    (8, 4, 0, true, 3, true, 640),
    (8, 2, 4, true, 1, true, 640),
    (8, 2, -1, true, 1, true, 128),
    (8, 2, 10, false, 1, true, 128),
    (8, 2, 10, true, 1, false, 128),
    (8, 2, 10, true, 0, true, 128),
    (8, 0, 10, true, 0, true, 128),
    (8, 5, 10, true, 4, true, 128),
    (1, 2, 10, true, 1, true, 128),
];

pub const R632KN_4B7E20_SOURCE_CASES: &[(u16, &str)] = &[
    (1, "7C4B40"),
    (2, "7C4B94"),
    (3, "case3"),
    (5, "7C4CE4"),
    (8, "7C4D04"),
    (9, "72B848"),
    (10, "72B84C"),
    (11, "sub_4B7130"),
    (12, "68BFD4"),
    (13, "72B830"),
    (0, "-"),
    (4, "-"),
];

pub const R632KN_4B7E20_READY_CASES: &[(u32, u32, u32, bool)] = &[
    (0, 128, 128, false),
    (0, 129, 128, true),
    (100, 740, 640, false),
    (100, 741, 640, true),
    (0, 127, 128, false),
];

pub const R632KN_4B7E20_TRIGGER_CASES: &[(u16, bool, u32, u32, u8, u8, bool)] = &[
    (1, true, 10, 11, 0, 0, true),
    (1, true, 10, 10, 0, 0, false),
    (2, false, 0, 0, 0, 0, false),
    (3, false, 0, 0, 0, 0, true),
    (3, false, 0, 0, 0, 1, false),
    (5, true, 10, 11, 1, 0, false),
    (0, true, 10, 11, 0, 0, false),
];

pub const R632KN_4B7E20_HANDOFF_CASES: &[(u8, u8, u8, bool)] = &[
    (1, 1, 0, true),
    (0, 1, 0, false),
    (1, 0, 0, false),
    (1, 1, 1, false),
];

// ---------------------------------------------------------------------------
// sub_52B7C0 -- budget fill / energy normalization
// ---------------------------------------------------------------------------

pub const R632KN_52B7C0_DEFAULT_BUDGET: u32 = 2_764_800;
pub const R632KN_52B7C0_FILL_DIVISOR: u32 = 20;
pub const R632KN_52B7C0_STEP_FACTOR: u32 = 3;
pub const R632KN_52B7C0_F64_UNIT: f64 = 6.0;
pub const R632KN_52B7C0_F64_SCALE: f64 = 64.0;
pub const R632KN_52B7C0_LANES_BIAS: u32 = 1;
pub const R632KN_52B7C0_MODE: u32 = 3;

pub fn r632kn_52b7c0_budget(nodes: u32, den: u32, target: u32, clock: u32, lanes: u32) -> u32 {
    if den > 0 && clock < target {
        nodes * (target - clock) * lanes / den
    } else {
        R632KN_52B7C0_DEFAULT_BUDGET
    }
}

pub fn r632kn_52b7c0_q8(prod: u32) -> u32 {
    (prod & 0x00FF_FF00) >> 8
}

pub fn r632kn_52b7c0_fill(prod: u32, remaining: u32, zeros: u32) -> u32 {
    let unit = remaining / (R632KN_52B7C0_FILL_DIVISOR * zeros);
    (r632kn_52b7c0_q8(prod) * unit) >> 16
}

pub fn r632kn_52b7c0_energy(nodes: u32, weight: u32) -> f32 {
    (nodes as f64 * R632KN_52B7C0_F64_UNIT * R632KN_52B7C0_F64_SCALE / weight as f64) as f32
}

pub fn r632kn_52b7c0_step_count(zeros: u32, field688: u32, lanes: u32) -> u32 {
    zeros * field688 / (lanes + R632KN_52B7C0_LANES_BIAS - zeros)
}

pub fn r632kn_52b7c0_step_q(prod: u32) -> u32 {
    (R632KN_52B7C0_STEP_FACTOR * r632kn_52b7c0_q8(prod)) >> 16
}

pub const R632KN_52B7C0_BUDGET_CASES: &[(u32, u32, u32, u32, u32, u32)] = &[
    (1087, 1000, 512, 512, 2, 2_764_800),
    (1087, 1000, 1512, 512, 2, 2174),
    (1087, 0, 1512, 512, 2, 2_764_800),
    (1, 1, 10, 0, 1, 10),
    (1087, 1000, 1512, 512, 0, 0),
];

pub const R632KN_52B7C0_Q8_CASES: &[(u32, u32)] = &[
    (0, 0),
    (0x0000_0100, 1),
    (0x0080_0000, 0x8000),
    (0x00FF_0000, 0xFF00),
    (0x0100_0000, 0),
];

pub const R632KN_52B7C0_FILL_CASES: &[(u32, u32, u32, u32)] = &[
    (0, 200, 1, 0),
    (0x0080_0000, 200, 1, 5),
    (0x00FF_0000, 200, 1, 9),
    (0x0080_0000, 400, 2, 5),
    (0x0080_0000, 0, 1, 0),
];

pub const R632KN_52B7C0_ENERGY_CASES: &[(u32, u32, f32)] = &[
    (1087, 64, 6522.0),
    (1087, 2, 208_704.0),
    (1, 1, 384.0),
    (0, 1, 0.0),
];

pub const R632KN_52B7C0_STEP_CASES: &[(u32, u32, u32, u32)] = &[
    (0, 4, 2, 0),
    (1, 4, 2, 2),
    (2, 4, 2, 8),
    (1, 7, 2, 3),
    (2, 4, 4, 2),
];

pub const R632KN_52B7C0_STEP_Q_CASES: &[(u32, u32)] =
    &[(0, 0), (0x0001_0000, 0), (0x0080_0000, 1), (0x00FF_0000, 2)];

// ---------------------------------------------------------------------------
// sub_4A4540 -- race event flag/return-code table
// ---------------------------------------------------------------------------

pub const R632KN_4A4540_SET_BASE_A: u32 = 240;
pub const R632KN_4A4540_SET_BASE_B: u32 = 290;
pub const R632KN_4A4540_SET_TWIN: u32 = 1;
pub const R632KN_4A4540_FLAG_BITS: [u8; 3] = [4, 2, 1];

pub fn r632kn_4a4540_case1_add(old: u8, idx: u32) -> (u8, u32) {
    let mask: u8 = match idx {
        0 => 1,
        1 => 3,
        2 => 7,
        _ => 0,
    };
    let new = old | mask;
    let added = (mask & !old).count_ones();
    let code = match added {
        0 => 0,
        1 => R632KN_4A4540_SET_BASE_A,
        _ => R632KN_4A4540_SET_BASE_A + R632KN_4A4540_SET_TWIN,
    };
    (new, code)
}

pub fn r632kn_4a4540_case2_add(old: u32, vals: &[u32]) -> (u32, u32) {
    let mut mask = 0u32;
    for v in vals {
        mask |= 1u32 << (v & 31);
    }
    let new = old | mask;
    let added = (mask & !old).count_ones();
    let code = match added {
        0 => 0,
        1 => R632KN_4A4540_SET_BASE_B,
        _ => R632KN_4A4540_SET_BASE_B + R632KN_4A4540_SET_TWIN,
    };
    (new, code)
}

/// `table 1 = 7C4818 (selector 3)`, `table 2 = 7C4824 (selector 7)`.
pub fn r632kn_4a4540_case3_table(selector: u32, ce: u32) -> (u8, u32) {
    match selector {
        3 => (1, 1u32 << (ce & 31)),
        7 => (2, 1u32 << (ce & 31)),
        _ => (0, 0),
    }
}

pub const R632KN_4A4540_CASE1_CASES: &[(u8, u32, u8, u32)] = &[
    (0, 0, 1, 240),
    (1, 0, 1, 0),
    (0, 1, 3, 241),
    (2, 1, 3, 240),
    (0, 2, 7, 241),
    (6, 2, 7, 240),
    (7, 2, 7, 0),
    (0, 3, 0, 0),
    (5, 2, 7, 240),
];

pub struct R632Kn4aCase2 {
    pub old: u32,
    pub vals: &'static [u32],
    pub new: u32,
    pub code: u32,
}

pub const R632KN_4A4540_CASE2_CASES: &[R632Kn4aCase2] = &[
    R632Kn4aCase2 {
        old: 0,
        vals: &[7],
        new: 0x80,
        code: 290,
    },
    R632Kn4aCase2 {
        old: 0x80,
        vals: &[7],
        new: 0x80,
        code: 0,
    },
    R632Kn4aCase2 {
        old: 0,
        vals: &[7, 9],
        new: 0x280,
        code: 291,
    },
    R632Kn4aCase2 {
        old: 0x80,
        vals: &[7, 9],
        new: 0x280,
        code: 290,
    },
];

pub const R632KN_4A4540_CASE3_CASES: &[(u32, u32, u8, u32)] = &[
    (3, 0, 1, 1),
    (3, 2, 1, 4),
    (7, 1, 2, 2),
    (7, 2, 2, 4),
    (0, 0, 0, 0),
    (4, 3, 0, 0),
];

// ---------------------------------------------------------------------------
// sub_4D7D40 -- panel hit test (dumped first panel's rectangles)
// ---------------------------------------------------------------------------

pub const R632KN_4D7D40_PANELS: usize = 8;
pub const R632KN_4D7D40_GROUP_STRIDE: usize = 80;
pub const R632KN_4D7D40_ENTRY_STEP: usize = 5;
pub const R632KN_4D7D40_X_LO: f64 = 0.3125;
pub const R632KN_4D7D40_X_HI: f64 = 0.6875;
pub const R632KN_4D7D40_Y_LO: f64 = 0.91;
pub const R632KN_4D7D40_Y_HI: f64 = 0.99;

/// `(x1, y1, x2, y2, entry_id)` read from `810638..` in pairfinal (group a1=0).
pub const R632KN_4D7D40_RECTS: [(f32, f32, f32, f32, u32); 8] = [
    (18.0, 1643.0, 234.0, 1703.75, 7),
    (18.0, 1703.75, 234.0, 1764.5, 6),
    (18.0, 1764.5, 234.0, 1825.25, 5),
    (18.0, 1825.25, 234.0, 1886.0, 4),
    (18.0, 1886.0, 234.0, 1946.75, 3),
    (18.0, 1946.75, 234.0, 2007.5, 2),
    (18.0, 2007.5, 234.0, 2068.25, 1),
    (18.0, 2068.25, 234.0, 2129.0, 0),
];

pub fn r632kn_4d7d40_hit(rects: &[(f32, f32, f32, f32, u32)], x: f64, y: f64) -> Option<u32> {
    for &(x1, y1, x2, y2, entry) in rects {
        if x >= x1 as f64 && y >= y1 as f64 && x <= x2 as f64 && y <= y2 as f64 {
            return Some(entry);
        }
    }
    None
}

pub fn r632kn_4d7d40_available(flag504: u8, kind684: u32) -> bool {
    flag504 & 1 == 0 || (kind684 != 3 && kind684 != 4)
}

pub fn r632kn_4d7d40_window_blocks(be4: u32, width: f64, height: f64, x: f64, y: f64) -> bool {
    if be4 < 2 {
        return false;
    }
    x >= width * R632KN_4D7D40_X_LO
        && x <= width * R632KN_4D7D40_X_HI
        && y >= height * R632KN_4D7D40_Y_LO
        && y <= height * R632KN_4D7D40_Y_HI
}

pub const R632KN_4D7D40_HIT_CASES: &[(f64, f64, Option<u32>)] = &[
    (18.0, 1643.0, Some(7)),
    (234.0, 1703.75, Some(7)),
    (18.0, 1703.76, Some(6)),
    (17.99, 1643.0, None),
    (234.01, 1643.0, None),
    (100.0, 2129.0, Some(0)),
    (100.0, 2129.01, None),
    (365.0, 460.0, None),
];

pub const R632KN_4D7D40_AVAILABLE_CASES: &[(u8, u32, bool)] = &[
    (0, 3, true),
    (1, 3, false),
    (1, 4, false),
    (1, 0, true),
    (1, 5, true),
    (1, 2, true),
];

pub const R632KN_4D7D40_WINDOW_CASES: &[(u32, f64, f64, bool)] = &[
    (0, 1920.0, 2052.0, false),
    (2, 1920.0, 2052.0, true),
    (2, 1199.0, 2052.0, false),
    (2, 2641.0, 2052.0, false),
    (2, 1920.0, 1965.59, false),
    (2, 1920.0, 2138.41, false),
    (2, 365.0, 460.0, false),
];

// ---------------------------------------------------------------------------
// sub_426960 -- random emission thresholds per node-id band
// ---------------------------------------------------------------------------

pub const R632KN_426960_MOD: u32 = 0x1F40;
pub const R632KN_426960_LOW_ID: i32 = 16;
pub const R632KN_426960_TRIG_A: u32 = 0x1EAA;
pub const R632KN_426960_TRIG_B: u32 = 0x1EC3;
pub const R632KN_426960_TRIG_EXTRA: u32 = 0x1F0E;
pub const R632KN_426960_COOL_MOD_100: u32 = 0x64;
pub const R632KN_426960_COOL_MOD_70: u32 = 0x46;
pub const R632KN_426960_COOL_BASE: u32 = 28;

pub fn r632kn_426960_zone(id: i32) -> u8 {
    if (811..=831).contains(&id) || id < R632KN_426960_LOW_ID {
        1
    } else if (280..=296).contains(&id) || (477..=488).contains(&id) {
        2
    } else {
        0
    }
}

pub fn r632kn_426960_trigger(zone: u8) -> Option<u32> {
    match zone {
        1 => Some(R632KN_426960_TRIG_A),
        2 => Some(R632KN_426960_TRIG_B),
        _ => None,
    }
}

pub fn r632kn_426960_fires(trigger: u32, roll: u32) -> bool {
    roll % R632KN_426960_MOD > trigger
}

pub fn r632kn_426960_cooldown(modulus: u32, r: u32) -> u32 {
    R632KN_426960_COOL_BASE + r % modulus
}

pub fn r632kn_426960_extra_draw(mode: u32) -> bool {
    mode != 1
}

pub const R632KN_426960_ZONE_CASES: &[(i32, u8)] = &[
    (811, 1),
    (831, 1),
    (810, 0),
    (832, 0),
    (15, 1),
    (0, 1),
    (16, 0),
    (280, 2),
    (296, 2),
    (279, 0),
    (297, 0),
    (477, 2),
    (488, 2),
    (489, 0),
];

pub const R632KN_426960_ROLL_CASES: &[(u32, u32, bool)] = &[
    (0x1EAA, 7850, false),
    (0x1EAA, 7851, true),
    (0x1EC3, 7875, false),
    (0x1EC3, 7876, true),
    (0x1EC3, 7999, true),
    (0x1F0E, 7950, false),
    (0x1F0E, 7951, true),
    (0x1F0E, 0, false),
];

pub const R632KN_426960_COOLDOWN_CASES: &[(u32, u32, u32)] = &[
    (100, 0, 28),
    (100, 99, 127),
    (100, 100, 28),
    (70, 0, 28),
    (70, 69, 97),
];

// ---------------------------------------------------------------------------
// sub_50FF60 -- stats record builder (open/close field tags)
// ---------------------------------------------------------------------------

pub const R632KN_50FF60_NAME_EA: u32 = 0x0059_E4FB;
pub const R632KN_50FF60_NAME: &str = "NFS High Stakes";
pub const R632KN_50FF60_TAG_OPEN: i16 = 1;
pub const R632KN_50FF60_TAG_CLOSE: i16 = 6;
pub const R632KN_50FF60_TAG_17: i16 = 12;
pub const R632KN_50FF60_TAG_18: i16 = 10;
pub const R632KN_50FF60_TAG_19: i16 = 13;
pub const R632KN_50FF60_TOTAL_COUNTER: &str = "852E68";
pub const R632KN_50FF60_TOTAL_SUM: &str = "852E60";
pub const R632KN_50FF60_CLOCK_FIELD: &str = "852E6C";
pub const R632KN_50FF60_OPEN_COUNTER: &str = "852E64";

pub struct R632Kn50Mode {
    pub mode: u32,
    pub open_tag: i16,
    pub open_field: i16,
    pub open_counter: &'static str,
    pub close_field: i16,
    pub close_counter: &'static str,
    pub close_sum: &'static str,
    pub close_count_tag: i16,
    pub close_total_tag: i16,
    pub close_max_a: &'static str,
    pub close_max_b: &'static str,
}

pub const R632KN_50FF60_MODES: [R632Kn50Mode; 3] = [
    R632Kn50Mode {
        mode: 0,
        open_tag: 3,
        open_field: 5,
        open_counter: "852E4C",
        close_field: 6,
        close_counter: "852E50",
        close_sum: "852E48",
        close_count_tag: 4,
        close_total_tag: 5,
        close_max_a: "852E50",
        close_max_b: "852E4C",
    },
    R632Kn50Mode {
        mode: 1,
        open_tag: 3,
        open_field: 8,
        open_counter: "852E58",
        close_field: 9,
        close_counter: "852E5C",
        close_sum: "852E54",
        close_count_tag: 7,
        close_total_tag: 8,
        close_max_a: "852E5C",
        close_max_b: "852E58",
    },
    R632Kn50Mode {
        mode: 2,
        open_tag: 3,
        open_field: 2,
        open_counter: "852E40",
        close_field: 3,
        close_counter: "852E44",
        close_sum: "852E3C",
        close_count_tag: 1,
        close_total_tag: 2,
        close_max_a: "852E44",
        close_max_b: "852E40",
    },
];

pub fn r632kn_50ff60_add_low16(base: u32, low16: i16) -> u32 {
    base.wrapping_add(low16 as i32 as u32)
}

pub const R632KN_50FF60_ADD_CASES: &[(u32, i16, u32)] =
    &[(0, 0, 0), (100, 5, 105), (100, -1, 99), (0xFFFF_FFFF, 1, 0)];

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R632KN_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {label}"))
            .vals
    }

    fn obs_bits(label: &str) -> [u32; 7] {
        R632KN_F32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing f32 obs {label}"))
            .bits
    }

    fn obs64(label: &str) -> [u64; 7] {
        R632KN_U64_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {label}"))
            .vals
    }

    fn close(a: f32, b: f32, tol: f32) {
        assert!((a - b).abs() <= tol, "{a} != {b}");
    }

    #[test]
    fn r632kn_table_pins() {
        assert_eq!(R632KN_FUNCS.len(), 12);
        let mut total = 0u32;
        for f in &R632KN_FUNCS {
            total += f.size as u32;
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert_ne!(f.fnv64, 0, "{}", f.name);
            assert!(f.test.starts_with("r632kn_"));
        }
        assert_eq!(total, R632KN_TOTAL_BYTES);
        assert_eq!(R632KN_U32_OBS.len(), 68);
        assert_eq!(R632KN_F32_OBS.len(), 17);
        assert_eq!(R632KN_U64_OBS.len(), 10);
        assert_eq!(R632KN_DUMPS.len(), 7);
    }

    #[test]
    fn r632kn_40ff70_scale_and_timer() {
        assert_eq!(&obs("5CCA40")[..5], &[0x3D00_0000; 5][..]);
        assert_eq!(obs("5CCA40")[5], 0);
        assert_eq!(obs("5CCA40")[6], 0x3D00_0000);
        assert_eq!(obs("5CCA44"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("853B58"), [1, 0, 0, 1, 1, 0, 0]);
        assert_eq!(obs64("5917A8"), [0x3FEC_CCCC_CCCC_CCCD; 7]);
        assert_eq!(R632KN_40FF70_DIVISOR, 32);
        assert_eq!(r632kn_40ff70_recip(32), (1, 0x3D00_0000));
        assert_eq!(r632kn_40ff70_recip(64), (0, 0x3C80_0000));
        assert_eq!(obs("5CCA44")[0], r632kn_40ff70_recip(32).0);
        assert_eq!(obs("5CCA40")[0], r632kn_40ff70_recip(32).1);
        for &(mode, byte5, at32, runs, reset) in R632KN_40FF70_CASES {
            assert_eq!(r632kn_40ff70_runs(mode), runs, "mode {mode:#x}");
            assert_eq!(r632kn_40ff70_reset(byte5, at32), reset, "at32 {at32}");
        }
        for &(old, anchor, want) in R632KN_40FF70_CLOCK_CASES {
            assert_eq!(r632kn_40ff70_clock(old, anchor), want);
        }
        for mode in R632KN_40FF70_STEER_MODES {
            assert!(r632kn_40ff70_steer_mode(mode));
        }
        assert!(!r632kn_40ff70_steer_mode(0));
        assert!(!r632kn_40ff70_steer_mode(2));
        assert_eq!(R632KN_40FF70_TIMER_WINDOW, 500);
        assert_eq!(r632kn_40ff70_clock(1000, 500), 500);
        assert_eq!(r632kn_40ff70_clock(1001, 500), 501);
    }

    #[test]
    fn r632kn_5029b0_damp_radius() {
        assert_eq!(obs_bits("59BDF8"), [0x4280_0000; 7]);
        assert_eq!(obs_bits("59BDFC"), [0x40A0_0000; 7]);
        assert_eq!(obs_bits("59BE00"), [0x4080_0000; 7]);
        assert_eq!(obs_bits("59BE04"), [0x3F73_3333; 7]);
        assert_eq!(obs_bits("59BE08"), [0x40C9_0FDB; 7]);
        assert_eq!(obs_bits("59BE18"), [0x3F7A_E148; 7]);
        assert_eq!(obs_bits("59BE1C"), [0x3E4C_CCCD; 7]);
        assert_eq!(obs_bits("59BE20"), [0x3F7D_70A4; 7]);
        assert_eq!(obs_bits("59BE30"), [0x3F66_6666; 7]);
        assert_eq!(obs_bits("59BE34"), [0x3F33_3333; 7]);
        assert_eq!(obs_bits("59BE38"), [0x3F4C_CCCD; 7]);
        assert_eq!(obs64("59BE10"), [0x3FE0_0000_0000_0000; 7]);
        assert_eq!(obs64("59BE28"), [0x4000_0000_0000_0000; 7]);
        assert_eq!(R632KN_5029B0_MIN1360_BITS, 0x3F00_0000);
        assert_eq!(R632KN_5029B0_MIN1356_BITS, 0x3F40_0000);
        assert_eq!(R632KN_5029B0_ABS_X1124, 64.0);
        assert_eq!(R632KN_5029B0_ABS_X1084, 5.0);
        assert_eq!(R632KN_5029B0_ABS_X1124_LOW, 4.0);
        assert_eq!(R632KN_5029B0_ABS_X1280, 0.2);
        for &(f1360, f1356, f1124, f1084, want) in R632KN_5029B0_GATE_CASES {
            assert_eq!(
                r632kn_5029b0_gate(f1360, f1356, f1124, f1084),
                want,
                "{f1360} {f1356} {f1124} {f1084}"
            );
        }
        for &(v, want) in R632KN_5029B0_SLOW_CASES {
            assert_eq!(r632kn_5029b0_damp_slow(v), want);
        }
        for &(v, want) in R632KN_5029B0_FAST_CASES {
            assert_eq!(r632kn_5029b0_damp_fast(v), want);
        }
        for &(v, want) in R632KN_5029B0_SCALE_CASES {
            assert_eq!(r632kn_5029b0_scale(v), want);
        }
        for &(num, radius, want) in R632KN_5029B0_RATIO_CASES {
            assert_eq!(r632kn_5029b0_floor_ratio(num, radius), want);
        }
        for &(a, b, want_block, want_ratio) in R632KN_5029B0_BLOCK_CASES {
            assert_eq!(r632kn_5029b0_block_a(a, b), want_block, "{a} {b}");
            assert_eq!(r632kn_5029b0_ratio_branch(a, b, 1.0), want_ratio, "{a} {b}");
        }
        // radius = |f1092| * 2pi * f210 * 0.5
        let r = r632kn_5029b0_radius(1.0, 0.5);
        close(r, std::f32::consts::FRAC_PI_2, 1e-5);
        let r2 = r632kn_5029b0_radius(-2.0, 0.25);
        close(r2, std::f32::consts::FRAC_PI_2, 1e-5);
    }

    #[test]
    fn r632kn_510e30_stage_plan() {
        assert_eq!(obs("8287C0"), [8; 7]);
        assert_eq!(obs("8287C8"), [1; 7]);
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("828FE8"), [0, 0, 1, 0, 0, 0, 0]);
        assert!(r632kn_510e30_sound_on(0x8001));
        assert!(!r632kn_510e30_sound_on(obs("8287C0")[0]));
        assert_eq!(R632KN_510E30_PRELUDE.len(), 6);
        assert_eq!(R632KN_510E30_PRELUDE[0], "469130");
        assert_eq!(R632KN_510E30_PRELUDE[5], "510C90");
        assert_eq!(R632KN_510E30_SOUND_ON, &["9E8010", "469170(6,1)"][..]);
        assert_eq!(R632KN_510E30_MUSIC_ON.len(), 18);
        assert_eq!(R632KN_510E30_MUSIC_OFF.len(), 12);
        assert_eq!(R632KN_510E30_CLOSE, &["469430", "510DC0"][..]);
        assert_eq!(R632KN_510E30_MUSIC_ON[11], "510C90");
        assert_eq!(R632KN_510E30_MUSIC_ON[17], "510C90");
        assert_eq!(R632KN_510E30_MUSIC_OFF[11], "510C90");
        for &(v8, sevenbec, want) in R632KN_510E30_MODE_CASES {
            assert_eq!(
                r632kn_510e30_mode_stages(v8, sevenbec).as_slice(),
                want,
                "v8 {v8} sevenbec {sevenbec}"
            );
        }
    }

    #[test]
    fn r632kn_4ba4b0_slider_step() {
        assert_eq!(obs("821B30"), [365, 365, 365, 365, 365, 359, 56]);
        assert_eq!(obs("9E6D54")[0], 4066);
        assert_eq!(obs("9E6D54")[6], 5712);
        assert_eq!(R632KN_4BA4B0_COOLDOWN, 32);
        assert_eq!(R632KN_4BA4B0_MAX_BITS, 0x3F80_0000);
        for &(f96, f100, want) in R632KN_4BA4B0_STEP_CASES {
            assert_eq!(r632kn_4ba4b0_step(f96, f100), want);
        }
        for &(now, stamp, want) in R632KN_4BA4B0_ELAPSED_CASES {
            assert_eq!(r632kn_4ba4b0_elapsed(now, stamp), want, "{now} {stamp}");
        }
        for &(v7, prev, want) in R632KN_4BA4B0_STATE_CASES {
            assert_eq!(r632kn_4ba4b0_next_state(v7, prev), want);
        }
        for &(cur, step, inc, want) in R632KN_4BA4B0_MOVE_CASES {
            assert_eq!(
                r632kn_4ba4b0_move(cur, step, inc),
                want,
                "{cur} {step} {inc}"
            );
        }
        assert_eq!(r632kn_4ba4b0_elapsed(100, 68), R632KN_4BA4B0_COOLDOWN);
    }

    #[test]
    fn r632kn_5395c0_light_quads() {
        assert_eq!(obs("8287C8"), [1; 7]);
        assert_eq!(obs("7C4CE4"), [0; 7]);
        assert_eq!(obs("7C4CF8"), [0; 7]);
        assert!(!r632kn_5395c0_open(1, 0, 0));
        assert_eq!(obs_bits("5A975C"), [0x3F45_1EB8; 7]);
        assert_eq!(obs_bits("5A976C"), [0x3C80_0000; 7]);
        assert_eq!(obs64("5A9764"), [0x3FEF_5C28_F5C2_8F5C; 7]);
        for &(music, mode, flag, want) in R632KN_5395C0_OPEN_CASES {
            assert_eq!(r632kn_5395c0_open(music, mode, flag), want);
        }
        let (p, q) = r632kn_5395c0_points(&R632KN_5395C0_BASE);
        for i in 0..3 {
            close(p[i], R632KN_5395C0_P_WANT[i], 1e-3);
            close(q[i], R632KN_5395C0_Q_WANT[i], 1e-3);
        }
        for &(tick, want) in R632KN_5395C0_JITTER_CASES {
            assert_eq!(r632kn_5395c0_jitter(tick), want);
        }
        assert_eq!(R632KN_5395C0_LIGHT_OFFSETS, [288, 672]);
        assert_eq!(R632KN_5395C0_ATTR_OFFSETS, [340, 724]);
        assert_eq!(R632KN_5395C0_COLOR, -145_566);
    }

    #[test]
    fn r632kn_425b60_backfire_zones() {
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(R632KN_425B60_MOD, 8000);
        assert_eq!(R632KN_425B60_TRIGGER, 7900);
        assert_eq!(R632KN_425B60_FAST_MOD, 2000);
        assert_eq!(R632KN_425B60_FAST_TRIGGER, 1990);
        for &(id, level, want) in R632KN_425B60_ZONE_CASES {
            assert_eq!(r632kn_425b60_zone(id, level), want, "{id} {level}");
        }
        for &(zone, roll, want) in R632KN_425B60_ROLL_CASES {
            assert_eq!(r632kn_425b60_fires(zone, roll), want, "{zone} {roll}");
        }
        for &(zone, r, want) in R632KN_425B60_COOLDOWN_CASES {
            assert_eq!(r632kn_425b60_cooldown(zone, r), want);
        }
        assert!(!r632kn_425b60_extra_draw(1));
        assert!(r632kn_425b60_extra_draw(0));
        assert!(r632kn_425b60_extra_draw(2));
        assert_eq!(r632kn_425b60_pitch(0xFF), 0x7F);
        assert_eq!(r632kn_425b60_pitch(0x80), 0x00);
    }

    #[test]
    fn r632kn_4b7e20_delay_gate() {
        assert_eq!(obs("9E6D54")[0], 4066);
        assert_eq!(obs("7C4D04"), [2; 7]);
        assert_eq!(obs("7C4B40"), [10; 7]);
        assert_eq!(obs("7C4B94"), [0; 7]);
        assert_eq!(obs("72B848"), [0; 7]);
        assert_eq!(obs("72B84C"), [0; 7]);
        assert_eq!(obs("68BFD4"), [0; 7]);
        assert_eq!(obs("72B830"), [0; 7]);
        assert_eq!(R632KN_4B7E20_DELAY_DEFAULT, 128);
        assert_eq!(R632KN_4B7E20_DELAY_EXTENDED, 640);
        for &(state, src, idx, rng, api_slot, api_nonzero, want) in R632KN_4B7E20_DELAY_CASES {
            assert_eq!(
                r632kn_4b7e20_delay(state, src, idx, rng, api_slot, api_nonzero),
                want,
                "{state} {src} {idx} {rng} {api_slot} {api_nonzero}"
            );
        }
        for &(state, want) in R632KN_4B7E20_SOURCE_CASES {
            assert_eq!(r632kn_4b7e20_source(state), want);
        }
        for &(last, now, delay, want) in R632KN_4B7E20_READY_CASES {
            assert_eq!(r632kn_4b7e20_ready(last, now, delay), want);
        }
        for &(state, has_src, src, cursor, locked, entered, want) in R632KN_4B7E20_TRIGGER_CASES {
            assert_eq!(
                r632kn_4b7e20_trigger(state, has_src, src, cursor, locked, entered),
                want,
                "{state} {has_src} {src} {cursor} {locked} {entered}"
            );
        }
        for &(a, b, c, want) in R632KN_4B7E20_HANDOFF_CASES {
            assert_eq!(r632kn_4b7e20_handoff(a, b, c), want);
        }
        assert_eq!(R632KN_4B7E20_GLOBAL_LIMIT, 5);
        assert_eq!(R632KN_4B7E20_NOTIFY_OFFSET, 408);
    }

    #[test]
    fn r632kn_52b7c0_budget_fill() {
        assert_eq!(obs("65A9D0")[0], 1087);
        assert_eq!(obs("65A9D0")[0], obs("65A9D0")[4]);
        assert_eq!(obs("7C4CEC"), [2; 7]);
        assert_eq!(obs("7C4BF4"), [0; 7]);
        assert_eq!(obs("853B64")[0], 512);
        assert_eq!(obs("7C4CAC"), [0; 7]);
        assert_ne!(obs("5B2C44")[0], obs("5B2C44")[1]);
        assert_ne!(obs("689DBC")[0], obs("689DBC")[1]);
        assert_eq!(obs64("59F068"), [0x4018_0000_0000_0000; 7]);
        assert_eq!(obs64("59F070"), [0x4050_0000_0000_0000; 7]);
        assert_eq!(R632KN_52B7C0_DEFAULT_BUDGET, 2_764_800);
        assert_eq!(R632KN_52B7C0_MODE, 3);
        for &(nodes, den, target, clock, lanes, want) in R632KN_52B7C0_BUDGET_CASES {
            assert_eq!(
                r632kn_52b7c0_budget(nodes, den, target, clock, lanes),
                want,
                "{nodes} {den} {target} {clock} {lanes}"
            );
        }
        for &(prod, want) in R632KN_52B7C0_Q8_CASES {
            assert_eq!(r632kn_52b7c0_q8(prod), want);
        }
        for &(prod, remaining, zeros, want) in R632KN_52B7C0_FILL_CASES {
            assert_eq!(
                r632kn_52b7c0_fill(prod, remaining, zeros),
                want,
                "{prod:#x} {remaining} {zeros}"
            );
        }
        for &(nodes, weight, want) in R632KN_52B7C0_ENERGY_CASES {
            assert_eq!(r632kn_52b7c0_energy(nodes, weight), want);
        }
        for &(zeros, field688, lanes, want) in R632KN_52B7C0_STEP_CASES {
            assert_eq!(r632kn_52b7c0_step_count(zeros, field688, lanes), want);
        }
        for &(prod, want) in R632KN_52B7C0_STEP_Q_CASES {
            assert_eq!(r632kn_52b7c0_step_q(prod), want);
        }
    }

    #[test]
    fn r632kn_4a4540_event_flags() {
        assert_eq!(obs("7C4BF4"), [0; 7]);
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("5B9E18"), [5; 7]);
        assert_eq!(obs("5BA02C"), [7; 7]);
        assert_eq!(obs("7C480C"), [0; 7]);
        assert_eq!(obs("7C4810"), [0; 7]);
        assert_eq!(obs("7C4818"), [0; 7]);
        assert_eq!(obs("7C4824"), [0; 7]);
        assert_eq!(obs("7C4C9C"), [0; 7]);
        assert_eq!(obs("7C4CA4"), [0; 7]);
        assert_eq!(obs("7C4CD8"), [0; 7]);
        assert_eq!(obs("74140C"), [0; 7]);
        // Captured gate values: 7C4CE4=0 differs from both mode-selected tables.
        assert_ne!(obs("7C4CE4")[0], obs("5B9E18")[0]);
        assert_ne!(obs("7C4CE4")[0], obs("5BA02C")[0]);
        assert_eq!(R632KN_4A4540_SET_BASE_A, 240);
        assert_eq!(R632KN_4A4540_SET_BASE_B, 290);
        assert_eq!(R632KN_4A4540_FLAG_BITS, [4, 2, 1]);
        for &(old, idx, want_new, want_code) in R632KN_4A4540_CASE1_CASES {
            assert_eq!(
                r632kn_4a4540_case1_add(old, idx),
                (want_new, want_code),
                "{old} {idx}"
            );
        }
        for c in R632KN_4A4540_CASE2_CASES {
            assert_eq!(
                r632kn_4a4540_case2_add(c.old, c.vals),
                (c.new, c.code),
                "{:?}",
                c.vals
            );
        }
        for &(selector, ce, want_tbl, want_mask) in R632KN_4A4540_CASE3_CASES {
            assert_eq!(
                r632kn_4a4540_case3_table(selector, ce),
                (want_tbl, want_mask)
            );
        }
    }

    #[test]
    fn r632kn_4d7d40_panel_hit() {
        assert_eq!(obs("829060"), [0; 7]);
        assert_eq!(obs("821B39"), [0; 7]);
        assert_eq!(obs("8ADBF4"), [1, 1, 1, 1, 1, 0, 0]);
        assert_eq!(obs("810630"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("810648"), [7, 7, 7, 7, 7, 0, 7]);
        assert_eq!(obs("661A88")[0], 6_692_248);
        assert_eq!(obs("7C4BE4"), [0; 7]);
        assert_eq!(obs("8290AC"), [0; 7]);
        assert_eq!(obs("853A98"), [3840, 3840, 3840, 3840, 3840, 640, 3840]);
        assert_eq!(obs("853A9C"), [2160, 2160, 2160, 2160, 2160, 480, 2160]);
        assert_eq!(obs("853B84"), [365, 365, 365, 365, 365, 0, 339]);
        assert_eq!(obs("853B88"), [460, 460, 460, 460, 460, 0, 464]);
        assert_eq!(obs_bits("810638"), [0x4190_0000; 7]);
        assert_eq!(obs_bits("81063C"), [0x44CD_6000; 7]);
        assert_eq!(obs_bits("810640"), [0x436A_0000; 7]);
        assert_eq!(obs_bits("810644"), [0x44D4_F000; 7]);
        assert_eq!(obs64("599AFB"), [0x3FD4_0000_0000_0000; 7]);
        assert_eq!(obs64("599B03"), [0x3FE6_0000_0000_0000; 7]);
        assert_eq!(obs64("599B0B"), [0x3FED_1EB8_51EB_851F; 7]);
        assert_eq!(obs64("599B13"), [0x3FEF_EB85_1EB8_51EC; 7]);
        assert_eq!(R632KN_4D7D40_RECTS.len(), R632KN_4D7D40_PANELS);
        assert_eq!(R632KN_4D7D40_RECTS[0], (18.0, 1643.0, 234.0, 1703.75, 7));
        assert_eq!(R632KN_4D7D40_RECTS[7].4, 0);
        assert_eq!(R632KN_4D7D40_GROUP_STRIDE, 80);
        assert_eq!(R632KN_4D7D40_ENTRY_STEP, 5);
        for &(x, y, want) in R632KN_4D7D40_HIT_CASES {
            assert_eq!(
                r632kn_4d7d40_hit(&R632KN_4D7D40_RECTS, x, y),
                want,
                "{x} {y}"
            );
        }
        for &(flag, kind, want) in R632KN_4D7D40_AVAILABLE_CASES {
            assert_eq!(r632kn_4d7d40_available(flag, kind), want);
        }
        for &(be4, x, y, want) in R632KN_4D7D40_WINDOW_CASES {
            assert_eq!(
                r632kn_4d7d40_window_blocks(be4, 3840.0, 2160.0, x, y),
                want,
                "{be4} {x} {y}"
            );
        }
    }

    #[test]
    fn r632kn_426960_rand_thresholds() {
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(R632KN_426960_MOD, 8000);
        assert_eq!(R632KN_426960_TRIG_A, 7850);
        assert_eq!(R632KN_426960_TRIG_B, 7875);
        assert_eq!(R632KN_426960_TRIG_EXTRA, 7950);
        assert_eq!(R632KN_426960_COOL_MOD_100, 100);
        assert_eq!(R632KN_426960_COOL_MOD_70, 70);
        assert_eq!(R632KN_426960_COOL_BASE, 28);
        for &(id, want) in R632KN_426960_ZONE_CASES {
            assert_eq!(r632kn_426960_zone(id), want, "{id}");
        }
        assert_eq!(r632kn_426960_trigger(1), Some(7850));
        assert_eq!(r632kn_426960_trigger(2), Some(7875));
        assert_eq!(r632kn_426960_trigger(0), None);
        for &(trigger, roll, want) in R632KN_426960_ROLL_CASES {
            assert_eq!(r632kn_426960_fires(trigger, roll), want);
        }
        for &(modulus, r, want) in R632KN_426960_COOLDOWN_CASES {
            assert_eq!(r632kn_426960_cooldown(modulus, r), want);
        }
        assert!(!r632kn_426960_extra_draw(1));
        assert!(r632kn_426960_extra_draw(0));
        assert!(r632kn_426960_extra_draw(2));
    }

    #[test]
    fn r632kn_50ff60_record_fields() {
        assert_eq!(obs("852E34"), [0; 7]);
        assert_eq!(obs("852960"), [0; 7]);
        assert_eq!(obs("825EF8"), [0; 7]);
        for label in [
            "852E3C", "852E40", "852E44", "852E48", "852E4C", "852E50", "852E54", "852E58",
            "852E5C", "852E60", "852E64", "852E68", "852E6C",
        ] {
            assert_eq!(obs(label), [0; 7], "{label}");
        }
        assert_eq!(R632KN_50FF60_NAME_EA, 0x0059_E4FB);
        assert_eq!(R632KN_50FF60_NAME.len(), 15);
        assert_eq!(R632KN_50FF60_NAME, "NFS High Stakes");
        assert_eq!(R632KN_50FF60_TAG_OPEN, 1);
        assert_eq!(R632KN_50FF60_TAG_CLOSE, 6);
        assert_eq!(R632KN_50FF60_TAG_17, 12);
        assert_eq!(R632KN_50FF60_TAG_18, 10);
        assert_eq!(R632KN_50FF60_TAG_19, 13);
        assert_eq!(R632KN_50FF60_MODES.len(), 3);
        for (i, m) in R632KN_50FF60_MODES.iter().enumerate() {
            assert_eq!(m.mode as usize, i);
            assert_eq!(m.open_tag, 3);
            assert_eq!(m.close_total_tag, m.open_field);
            assert_eq!(m.close_count_tag, m.close_field - 2);
            assert_eq!(m.close_max_a, m.close_counter);
            assert_eq!(m.close_max_b, m.open_counter);
        }
        assert_eq!(R632KN_50FF60_MODES[0].open_field, 5);
        assert_eq!(R632KN_50FF60_MODES[1].open_field, 8);
        assert_eq!(R632KN_50FF60_MODES[2].open_field, 2);
        assert_eq!(R632KN_50FF60_TOTAL_COUNTER, "852E68");
        assert_eq!(R632KN_50FF60_TOTAL_SUM, "852E60");
        assert_eq!(R632KN_50FF60_CLOCK_FIELD, "852E6C");
        assert_eq!(R632KN_50FF60_OPEN_COUNTER, "852E64");
        for &(base, add, want) in R632KN_50FF60_ADD_CASES {
            assert_eq!(r632kn_50ff60_add_low16(base, add), want);
        }
    }
}
