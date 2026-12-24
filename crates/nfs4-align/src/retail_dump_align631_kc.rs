//! Round 631 Batch KC -- dump-numeric alignment of 12 functions (496..507 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays bodies in `re/decompiled/`, the exact pinned
//! code bytes and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`; never
//! raw VA indexing). `R631KC_U32_OBS` / `R631KC_F64_OBS` hold the value seen in each of
//! the seven dumps in `R631KC_DUMPS` order; `R631KC_FUNCS` pins each function body.
//! Every helper is exercised through a const case table in the tests at the bottom.
//!
//! `sub_4F4D90` has no global references at all: its only numeric gate is the immediate
//! `0x3F4CCCCD` (0.8f) visible in the pinned body, so the table records that gate.

#![allow(dead_code)]

pub const R631KC_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R631KcFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R631KC_FUNCS: [R631KcFn; 12] = [
    R631KcFn {
        name: "sub_4CF560",
        ea: 0x004C_F560,
        size: 496,
        sha256: "90970fb066b6a6d441ca11b0067d88dd4a7c0f9138c23fbee18a9a64fc561f13",
        fnv64: 0x07C3_F3C4_1409_F23F,
        semantic: "post-race tick: v6=43C660(*(a1+4)), v7=4CEE80(*(a1+4)); if *(v6+2580)!=0 { 7C4CA0==2 -> 4CFBE0; 530080; 4D5370; return 1 } else { 4D5A60; if *v7!=0 { 4CFA30; 4CFBE0; 4D3CF0; 4D3250; if 7C4BF4==3 && 853B5C>853B64 && !((*(v6+504)&1) && count684 in {3,4}) { 42F100(*(v6+1688),v5); 4DAE30 } 4D6080; 7C4BF4==3 -> 4D6BF0(7C4CB1?7C4CAC:0,12); 661A64>1 -> 4CF010/52B0A0/4D6FE0 }; return 0 }",
        test: "r631kc_4cf560_tick",
    },
    R631KcFn {
        name: "sub_5268B0",
        ea: 0x0052_68B0,
        size: 497,
        sha256: "3ae78321a7f9bd8af3cce0418ca953f6453ded2df9e93a05ddcb5a270363c583",
        fnv64: 0x46EA_C4D2_3CCC_CD3C,
        semantic: "anchor point: rec=64F1A4+84*a1 (f32 xyz +0/+4/+8, dir xyz +36/+40/+44, f32 56/60, int 68/72); s=5266D0(a1,a2); off=(int68*f56+int72*f60)*0.3; k=s+(a3?off:-off)*0.5; p=base+dir*k; 439830(scratch,&p,a1); out=p",
        test: "r631kc_5268b0_anchor",
    },
    R631KcFn {
        name: "sub_402FB0",
        ea: 0x0040_2FB0,
        size: 498,
        sha256: "7adc7089bfcd7b365f416532cf46e596b092a644bc404b1c04b8eff10811cb06",
        fnv64: 0x766A_B73E_8968_0DD1,
        semantic: "score tick: gate result[364]!=0 && result[365]!=0; f32[r364+2084]<15.64605 && result[525]==0 && abs(5CB41C)<5 -> byte[r+1449]|=4; 5CB424!=0 -> 5CCF1C[5CB420]+=10; else if 5CB41C!=0 || 41DE40()!=0 { sign(f364+2080)!=sign(f520) -> 5CCEC8[slot]+=70; else if 5CB41C>6 || *v2==2 -> 5CCF1C[slot]+=10; else slot0 -> 5CCF20+=30,5CCF1C[0]+=10; slot1 -> 5CCF24+=30,5CCF20+=10,5CCF1C[0]+=30; slot2 -> 5CCF24+=10,5CCF20+=30 } else byte[r+1449]|=4, return",
        test: "r631kc_402fb0_score",
    },
    R631KcFn {
        name: "sub_43AEE0",
        ea: 0x0043_AEE0,
        size: 498,
        sha256: "03e892dd487ba37703cafcf791f69195508f6f64735ab920ecf3974d59eb5578",
        fnv64: 0xAAFA_D084_A8CA_AA0E,
        semantic: "ellipse clamp: d=a1-a2; v=sub_5470C0(d,a3+0/+12/+24); e=a4+2.0 per axis; if |v|<e: sign=v.y<=0?-1:1; r=1-(z*z/e2*e2+x*x/e0*e0); if r>=0: bound=sqrt(e1*e1*r) [5471B0=sqrt]; if |v.y|<bound: q=(v.x,bound*sign,v.z); 546FE0 transposes a3 3x3, result=a2+transpose(a3)*q with y abs",
        test: "r631kc_43aee0_ellipse",
    },
    R631KcFn {
        name: "sub_4DC000",
        ea: 0x004D_C000,
        size: 498,
        sha256: "5d1bb508c1be6302b73e1828e088c91f6565de66173bfb4e9ae4e736eb98c9e8",
        fnv64: 0xE25B_8BBE_EFA0_8A61,
        semantic: "HUD marker: color 0xFF000000 if 661D08[a1]==a2 else 0xFF3F3FFF; byte[a2+1732]&0x10 -> ((853B5C>>5)+[a2+488])%2 ? 0xFF0000F8 : 0xFFF80000; else **(byte**)(a2+1908)==7 -> 0xFF00F800; size/color: first=661D08[a1]==a2 -> 84; second=661D10[a1]==a2 -> 132; (5CCA20[a1]==a2 && 853B5C<5CCA28[a1]) -> color=0xFFFFFF00,84; else 54; 4DBA60; rect y=a4y+-a5/2, x=a4x+-a3/2; uv 1/64..63/64; 4D12C0(...,color,1)",
        test: "r631kc_4dc000_marker",
    },
    R631KcFn {
        name: "sub_4F4D90",
        ea: 0x004F_4D90,
        size: 498,
        sha256: "669e0dec665c7e9f7c3c8eb5dfe24653b731febe81bbaa2e13c19ed2d062ad09",
        fnv64: 0xA6B4_E6E3_6486_BF98,
        semantic: "halo corners: near = (int(obj+0x80) <= 0.8f bits 0x3F4CCCCD); u=vec(obj+0x160)*f32(obj+0x98); v=vec(obj+0x148)*f32(obj+0x90); if near center=vec(obj+8) (+ y from obj+216 slot) else center=vec(obj+8)+vec(obj+0xB0)*(-obj+0x94-obj+0xDC); store c-u,c+u,c-v,c+v at obj+0x16C/0x178/0x184/0x190",
        test: "r631kc_4f4d90_halo",
    },
    R631KcFn {
        name: "sub_528A20",
        ea: 0x0052_8A20,
        size: 499,
        sha256: "6907cfd0dd28ebf4276a843c1e782f96a0fc514af49e7f652ce33ec9c983ba06",
        fnv64: 0x009E_1C79_9CED_8F1D,
        semantic: "garage slots: 16 x (zero 5BF378[36i],5BF398[36i]; 4F7340; if 5BF314[36i]!=0 { label = i==12&&7C4CE4==4 ? (7C4CF8?'CHBN':'CHBD') : (7C4CF8?'SN%02d':'SP%02d'); 5334F0(0); 5BF378[36i]=0x87F5EC+12i }; if 5BF37C[36i]!=0 { 'SL%02d'; 5334F0(0); 5BF398[36i]=0x87F6AC+12i })",
        test: "r631kc_528a20_slots",
    },
    R631KcFn {
        name: "sub_423630",
        ea: 0x0042_3630,
        size: 501,
        sha256: "3436061f16a69ebb0429e92684c060f51d188889cba274a55e6cfce9c2736428",
        fnv64: 0x8E85_F48C_EB6C_6581,
        semantic: "random triggers by pos=*(a1+248): 235..485 or 580..850 && rand%8000>7800 -> 42E1F0(rand&0x7F) (plus rand%100+28 and extra rand when 7C4BEC!=1); 65<pos<85 && rand%5000>4958 -> 42E1F0(64); 935<pos<940 && *(a1+1476)>10 && rand%5000>4980 -> 42E1F0(64)",
        test: "r631kc_423630_triggers",
    },
    R631KcFn {
        name: "sub_5254A0",
        ea: 0x0052_54A0,
        size: 503,
        sha256: "a347ead5f30d6d31e5932deb7a166218d583c3342d34b42b98e6988c04298e8c",
        fnv64: 0x52D5_D3B8_91AE_02A1,
        semantic: "HUD queue: a1>1 -> a1=0; if 87EE5C[a1]!=0 && 54AFB0()!=0 { if 87EE74[0]==0 && 87EE68!=0 -> 54B010(),87EE68=0; 87EE5C[a1]=0; 87EE6C[a1]==4 -> 0 }; if 87EE74[a1]!=0 && 87EE5C[a1]==0 { 525210(a1? &87F0D4:&87EE94); --87EE74[a1]; if !=0 shift rows of 8 dwords left }; return a1",
        test: "r631kc_5254a0_queue",
    },
    R631KcFn {
        name: "sub_4118C0",
        ea: 0x0041_18C0,
        size: 506,
        sha256: "9efc26884af66444e699ca7dc920491822d1971c5642b21592921a5d65b7fbb2",
        fnv64: 0x29ED_3CF0_F739_1EF8,
        semantic: "score highlight: clear flag 0x80; sum 15 signed globals (5CCEDC,5CCED8,5CCED4,5CCEB8,5CCEB4,5CCEB0,5CCE88,5CCE84,5CCE80,5CCF00,5CCEFC,5CCEF8,5CCED0,5CCECC,5CCEC8); v4=5CCE68-*(a1+1476)+1; if 7C4D10!=0 && 41DD20(5CCEDC,0)==0 && (flag1449&2)==0 && sum==0 { value=41C590((flag1450&1)); if 41CCE0(value)==5CCE68 && ((value<=[a1+2072] && v4!=2)||(value>=[a1+2072] && v4!=0)) flag|=0x80 }",
        test: "r631kc_4118c0_highlight_flag",
    },
    R631KcFn {
        name: "sub_462BA0",
        ea: 0x0046_2BA0,
        size: 506,
        sha256: "10b744ced47902776caabf83ee4483cfad80522b72902772e7e14ce5ca3c862f",
        fnv64: 0x7F5C_1AED_8207_02C9,
        semantic: "save row list: v7=(*(5B21E4+116)>>16)=0; 451120(&7C4CE0,0,v5); 451150(&v5[v7+13],0,v4); 476CB0; 451060(&7C4B80,&7C4CE0,v3,0); if v6!=0: v11=4530B0(v3), -1->0; for i<v4[3]: 489410; draw '%d.' i+1; draw 4C6C10('%s'); if v11==i: 7C4CE4=row[28], 7C4CF4=row[31], 7C4CFC=row[29], 7C4CF8=row[30], 7C4CF0=row[32], *(5B221C+88)=4C6C10(); 489580(); return 0",
        test: "r631kc_462ba0_saves",
    },
    R631KcFn {
        name: "sub_40FB90",
        ea: 0x0040_FB90,
        size: 507,
        sha256: "853884822aecefc102c5f0724fd99a918523a48ec0a3bd18f12bc57a763e13e8",
        fnv64: 0x5708_1876_4BFA_F14E,
        semantic: "driver AI tick: word[r+420]!=0 -> return; f32[r+68]<0.3f -> 4F39C0; byte[r+1135] -> 40E340+40D2E0; else 40FE70(0.2),40D2E0,40D080,40DFA0,v2=40D650; [r+2100]==1 || f[r+1084]<0 -> 40EBA0; else if flag[r+505]&2 || (lat bounds contain [r+2072] && v2*0.04>=|5CCB30| && 853B5C>=[r+1512] && ([r+412]<=2.5 || |f[r+1076]|<=f[r+1084]*0.5)): f[r+2084]<13.4109 -> 40EBA0 else 40E610; else 853B5C>=[r+1512] -> 40EE90 else 40F570; return 40E0A0",
        test: "r631kc_40fb90_driver_ai",
    },
];

pub const R631KC_TOTAL_BYTES: u32 = 6007;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R631KC_DUMPS)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R631KcObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R631KC_U32_OBS: &[R631KcObs] = &[
    R631KcObs {
        label: "853B5C",
        ea: 0x00853B5C,
        vals: [
            0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6,
        ],
    },
    R631KcObs {
        label: "853B64",
        ea: 0x00853B64,
        vals: [
            0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000000, 0x00000200,
        ],
    },
    R631KcObs {
        label: "7C4BF4",
        ea: 0x007C4BF4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "7C4CA0",
        ea: 0x007C4CA0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "7C4CAC",
        ea: 0x007C4CAC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "661A64",
        ea: 0x00661A64,
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000000, 0x00000008,
        ],
    },
    R631KcObs {
        label: "7C4BEC",
        ea: 0x007C4BEC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "7C4CE4",
        ea: 0x007C4CE4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "7C4CF8",
        ea: 0x007C4CF8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "7C4CE0",
        ea: 0x007C4CE0,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KcObs {
        label: "7C4B80",
        ea: 0x007C4B80,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KcObs {
        label: "7C4D10",
        ea: 0x007C4D10,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KcObs {
        label: "5CB41C",
        ea: 0x005CB41C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CB420",
        ea: 0x005CB420,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CB424",
        ea: 0x005CB424,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCF20",
        ea: 0x005CCF20,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCF24",
        ea: 0x005CCF24,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCF1C",
        ea: 0x005CCF1C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCEC8",
        ea: 0x005CCEC8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCE68",
        ea: 0x005CCE68,
        vals: [
            0x00000006, 0x00000006, 0x00000006, 0x00000007, 0x00000007, 0x00000000, 0x00000006,
        ],
    },
    R631KcObs {
        label: "5CCED4",
        ea: 0x005CCED4,
        vals: [
            0xFFFFFFF8, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCED8",
        ea: 0x005CCED8,
        vals: [
            0xFFFFFFF9, 0xFFFFFFF9, 0x00000000, 0xFFFFFFF8, 0xFFFFFFF8, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCEDC",
        ea: 0x005CCEDC,
        vals: [
            0x00000000, 0xFFFFFFF8, 0x00000000, 0xFFFFFFFC, 0xFFFFFFFE, 0x00000000, 0xFFFFFFF8,
        ],
    },
    R631KcObs {
        label: "5CCEF8",
        ea: 0x005CCEF8,
        vals: [
            0xFFFFFFFA, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCEFC",
        ea: 0x005CCEFC,
        vals: [
            0xFFFFFFFA, 0xFFFFFFFA, 0x00000000, 0xFFFFFFFA, 0xFFFFFFF4, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCF00",
        ea: 0x005CCF00,
        vals: [
            0x00000000, 0xFFFFFFFA, 0x00000000, 0xFFFFFFFD, 0xFFFFFFFD, 0x00000000, 0xFFFFFFFA,
        ],
    },
    R631KcObs {
        label: "5CCECC",
        ea: 0x005CCECC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCED0",
        ea: 0x005CCED0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCE80",
        ea: 0x005CCE80,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCE84",
        ea: 0x005CCE84,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCE88",
        ea: 0x005CCE88,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCEB0",
        ea: 0x005CCEB0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCEB4",
        ea: 0x005CCEB4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5CCEB8",
        ea: 0x005CCEB8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "87EE5C",
        ea: 0x0087EE5C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "87EE60",
        ea: 0x0087EE60,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "87EE68",
        ea: 0x0087EE68,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "87EE6C",
        ea: 0x0087EE6C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "87EE70",
        ea: 0x0087EE70,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "87EE74",
        ea: 0x0087EE74,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "87EE78",
        ea: 0x0087EE78,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "87EE94",
        ea: 0x0087EE94,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "87F0D4",
        ea: 0x0087F0D4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5BF314[0]",
        ea: 0x005BF314,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5BF314[1]",
        ea: 0x005BF3A4,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R631KcObs {
        label: "5BF314[12]",
        ea: 0x005BF9D4,
        vals: [
            0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002,
        ],
    },
    R631KcObs {
        label: "5BF314[14]",
        ea: 0x005BFAF4,
        vals: [
            0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F, 0x0000000F,
        ],
    },
    R631KcObs {
        label: "5BF378[1]",
        ea: 0x005BF408,
        vals: [
            0x0087F5F8, 0x0087F5F8, 0x0087F5F8, 0x0087F5F8, 0x0087F5F8, 0x00000000, 0x0087F5F8,
        ],
    },
    R631KcObs {
        label: "5BF398[1]",
        ea: 0x005BF428,
        vals: [
            0x0087F6B8, 0x0087F6B8, 0x0087F6B8, 0x0087F6B8, 0x0087F6B8, 0x00000000, 0x0087F6B8,
        ],
    },
    R631KcObs {
        label: "5BF378[2]",
        ea: 0x005BF498,
        vals: [
            0x0087F604, 0x0087F604, 0x0087F604, 0x0087F604, 0x0087F604, 0x00000000, 0x0087F604,
        ],
    },
    R631KcObs {
        label: "5BF398[4]",
        ea: 0x005BF5D8,
        vals: [
            0x0087F6DC, 0x0087F6DC, 0x0087F6DC, 0x0087F6DC, 0x0087F6DC, 0x00000000, 0x0087F6DC,
        ],
    },
    R631KcObs {
        label: "5B21E4",
        ea: 0x005B21E4,
        vals: [
            0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C,
        ],
    },
    R631KcObs {
        label: "5B21E4+116",
        ea: 0x0069F4C0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "5B221C",
        ea: 0x005B221C,
        vals: [
            0x0069F8AC, 0x0069F8AC, 0x0069F8AC, 0x0069F8AC, 0x0069F8AC, 0x0069F8AC, 0x0069F8AC,
        ],
    },
    R631KcObs {
        label: "5B2270",
        ea: 0x005B2270,
        vals: [
            0x0069F21C, 0x0069F21C, 0x0069F21C, 0x0069F21C, 0x0069F21C, 0x0069F21C, 0x0069F21C,
        ],
    },
    R631KcObs {
        label: "64F1A4",
        ea: 0x0064F1A4,
        vals: [
            0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0x00000000, 0x0322702C,
        ],
    },
    R631KcObs {
        label: "59EEB1",
        ea: 0x0059EEB1,
        vals: [
            0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A,
        ],
    },
    R631KcObs {
        label: "59EEB5",
        ea: 0x0059EEB5,
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R631KcObs {
        label: "592A05",
        ea: 0x00592A05,
        vals: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R631KcObs {
        label: "591778",
        ea: 0x00591778,
        vals: [
            0x3D23D70A, 0x3D23D70A, 0x3D23D70A, 0x3D23D70A, 0x3D23D70A, 0x3D23D70A, 0x3D23D70A,
        ],
    },
    R631KcObs {
        label: "591788",
        ea: 0x00591788,
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R631KcObs {
        label: "5CCB30",
        ea: 0x005CCB30,
        vals: [
            0x3CEEDAC0, 0x00000000, 0x00000000, 0xBC11B1C0, 0xBC138AC0, 0x00000000, 0x00000000,
        ],
    },
    R631KcObs {
        label: "81A5D8",
        ea: 0x0081A5D8,
        vals: [
            0x42580000, 0x42580000, 0x42580000, 0x42580000, 0x42580000, 0x00000000, 0x42580000,
        ],
    },
    R631KcObs {
        label: "81A5E0",
        ea: 0x0081A5E0,
        vals: [
            0x43040000, 0x43040000, 0x43040000, 0x43040000, 0x43040000, 0x00000000, 0x43040000,
        ],
    },
    R631KcObs {
        label: "81A5E8",
        ea: 0x0081A5E8,
        vals: [
            0x42A80000, 0x42A80000, 0x42A80000, 0x42A80000, 0x42A80000, 0x00000000, 0x42A80000,
        ],
    },
    R631KcObs {
        label: "59EFAD",
        ea: 0x0059EFAD,
        vals: [
            0x4E424843, 0x4E424843, 0x4E424843, 0x4E424843, 0x4E424843, 0x4E424843, 0x4E424843,
        ],
    },
    R631KcObs {
        label: "59EFB2",
        ea: 0x0059EFB2,
        vals: [
            0x44424843, 0x44424843, 0x44424843, 0x44424843, 0x44424843, 0x44424843, 0x44424843,
        ],
    },
    R631KcObs {
        label: "59EFB7",
        ea: 0x0059EFB7,
        vals: [
            0x30254E53, 0x30254E53, 0x30254E53, 0x30254E53, 0x30254E53, 0x30254E53, 0x30254E53,
        ],
    },
    R631KcObs {
        label: "59EFBE",
        ea: 0x0059EFBE,
        vals: [
            0x30255053, 0x30255053, 0x30255053, 0x30255053, 0x30255053, 0x30255053, 0x30255053,
        ],
    },
    R631KcObs {
        label: "59EFC5",
        ea: 0x0059EFC5,
        vals: [
            0x30254C53, 0x30254C53, 0x30254C53, 0x30254C53, 0x30254C53, 0x30254C53, 0x30254C53,
        ],
    },
    R631KcObs {
        label: "64F1A4[0]+0",
        ea: 0x0064F1A4,
        vals: [
            0xBF66E200, 0xBF66E200, 0xBF66E200, 0xBF66E200, 0xBF66E200, 0, 0xBF66E200,
        ],
    },
    R631KcObs {
        label: "64F1A4[0]+4",
        ea: 0x0064F1A4,
        vals: [
            0xBD4BD000, 0xBD4BD000, 0xBD4BD000, 0xBD4BD000, 0xBD4BD000, 0, 0xBD4BD000,
        ],
    },
    R631KcObs {
        label: "64F1A4[0]+8",
        ea: 0x0064F1A4,
        vals: [
            0x3FF3C880, 0x3FF3C880, 0x3FF3C880, 0x3FF3C880, 0x3FF3C880, 0, 0x3FF3C880,
        ],
    },
    R631KcObs {
        label: "64F1A4[0]+36",
        ea: 0x0064F1A4,
        vals: [
            0xBF1A0000, 0xBF1A0000, 0xBF1A0000, 0xBF1A0000, 0xBF1A0000, 0, 0xBF1A0000,
        ],
    },
    R631KcObs {
        label: "64F1A4[0]+40",
        ea: 0x0064F1A4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0, 0x00000000,
        ],
    },
    R631KcObs {
        label: "64F1A4[0]+44",
        ea: 0x0064F1A4,
        vals: [
            0xBF480000, 0xBF480000, 0xBF480000, 0xBF480000, 0xBF480000, 0, 0xBF480000,
        ],
    },
    R631KcObs {
        label: "64F1A4[0]+56",
        ea: 0x0064F1A4,
        vals: [
            0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0, 0x40900000,
        ],
    },
    R631KcObs {
        label: "64F1A4[0]+60",
        ea: 0x0064F1A4,
        vals: [
            0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0, 0x40900000,
        ],
    },
    R631KcObs {
        label: "64F1A4[0]+68",
        ea: 0x0064F1A4,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0, 0x00000001,
        ],
    },
    R631KcObs {
        label: "64F1A4[0]+72",
        ea: 0x0064F1A4,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0, 0x00000001,
        ],
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R631KcObs64 {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u64; 7],
}

pub const R631KC_F64_OBS: &[R631KcObs64] = &[
    R631KcObs64 {
        label: "5910BF",
        ea: 0x005910BF,
        vals: [
            0x402F4AC710CB295F,
            0x402F4AC710CB295F,
            0x402F4AC710CB295F,
            0x402F4AC710CB295F,
            0x402F4AC710CB295F,
            0x402F4AC710CB295F,
            0x402F4AC710CB295F,
        ],
    },
    R631KcObs64 {
        label: "599C6B",
        ea: 0x00599C6B,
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
    R631KcObs64 {
        label: "591780",
        ea: 0x00591780,
        vals: [
            0x4004000000000000,
            0x4004000000000000,
            0x4004000000000000,
            0x4004000000000000,
            0x4004000000000000,
            0x4004000000000000,
            0x4004000000000000,
        ],
    },
    R631KcObs64 {
        label: "591790",
        ea: 0x00591790,
        vals: [
            0x402AD2617C1BDA51,
            0x402AD2617C1BDA51,
            0x402AD2617C1BDA51,
            0x402AD2617C1BDA51,
            0x402AD2617C1BDA51,
            0x402AD2617C1BDA51,
            0x402AD2617C1BDA51,
        ],
    },
];

pub fn r631kc_obs(label: &str) -> [u32; 7] {
    R631KC_U32_OBS
        .iter()
        .find(|o| o.label == label)
        .map(|o| o.vals)
        .unwrap_or_else(|| panic!("missing u32 observation {label}"))
}

pub fn r631kc_f64(label: &str) -> [f64; 7] {
    R631KC_F64_OBS
        .iter()
        .find(|o| o.label == label)
        .map(|o| o.vals.map(f64::from_bits))
        .unwrap_or_else(|| panic!("missing f64 observation {label}"))
}

// ---------------------------------------------------------------------------
// sub_4CF560 -- post-race tick / mode-3 overtake gate
// ---------------------------------------------------------------------------

pub fn r631kc_4cf560_early(slot_2580: u32) -> bool {
    slot_2580 != 0
}

/// `7C4BF4==3 && 853B5C>853B64 && ((flag504&1)==0 || count!=3) && (... count!=4)`.
pub fn r631kc_4cf560_overtake(
    mode: u32,
    elapsed: u32,
    limit: u32,
    flags_504: u8,
    count_684: u32,
) -> bool {
    mode == 3 && elapsed > limit && !((flags_504 & 1) != 0 && (count_684 == 3 || count_684 == 4))
}

/// (mode, elapsed, limit, flags_504, count_684, expected overtake branch).
pub const R631KC_4CF560_CASES: &[(u32, u32, u32, u8, u32, bool)] = &[
    (3, 559, 512, 0, 0, true),
    (3, 513, 512, 1, 3, false),
    (3, 513, 512, 1, 4, false),
    (3, 513, 512, 1, 5, true),
    (3, 512, 512, 0, 0, false),
    (2, 559, 512, 0, 0, false),
    (0, 559, 512, 0, 0, false),
];

// ---------------------------------------------------------------------------
// sub_5268B0 -- anchor point: base + dir * (s + sign(a3) * off * 0.3 * 0.5)
// ---------------------------------------------------------------------------

pub const R631KC_5268B0_ALONG: f32 = 0.3;
pub const R631KC_5268B0_HALF: f32 = 0.5;

pub fn r631kc_5268b0_scale(s: f32, off: f32, a3: bool) -> f32 {
    let v28 = off * R631KC_5268B0_ALONG;
    let signed = if a3 { v28 } else { -v28 };
    s + signed * R631KC_5268B0_HALF
}

pub fn r631kc_5268b0_point(base: [f32; 3], dir: [f32; 3], s: f32, off: f32, a3: bool) -> [f32; 3] {
    let k = r631kc_5268b0_scale(s, off, a3);
    [
        base[0] + dir[0] * k,
        base[1] + dir[1] * k,
        base[2] + dir[2] * k,
    ]
}

/// (name, s, off, a3, expected scale).
pub const R631KC_5268B0_CASES: &[(&str, f32, f32, bool, f32)] = &[
    ("observed_rec0_on", 2.5, 9.0, true, 3.85),
    ("observed_rec0_off", 2.5, 9.0, false, 1.15),
    ("no_offset_on", 2.5, 0.0, true, 2.5),
    ("no_offset_off", 2.5, 0.0, false, 2.5),
];

/// Expected point bits for base/dir of 64F1A4[0], s=2.5, off=9.0, a3=true.
pub const R631KC_5268B0_POINT_BITS: [u32; 3] = [0xC04D_F219, 0xBD4B_D000, 0xBF8D_3780];

// ---------------------------------------------------------------------------
// sub_402FB0 -- score / penalty counter bump
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R631Kc402Out {
    pub flag4: bool,
    pub cf1c_slot: u32,
    pub cf1c0: u32,
    pub c8_slot: u32,
    pub cf20: u32,
    pub cf24: u32,
}

pub fn r631kc_402fb0_model(
    gate: bool,
    err_below: bool,
    flag525_zero: bool,
    c41c: i32,
    c424: u32,
    c420: u32,
    probe_41de40: bool,
    sign_diff: bool,
    v2_is2: bool,
) -> R631Kc402Out {
    let mut o = R631Kc402Out::default();
    if !gate {
        return o;
    }
    if err_below && flag525_zero {
        let abs = if c41c <= 0 { -c41c } else { c41c };
        if abs < 5 {
            o.flag4 = true;
        }
    }
    if c424 != 0 {
        o.cf1c_slot += 10;
    } else if c41c != 0 || probe_41de40 {
        if sign_diff {
            o.c8_slot += 70;
        } else if c41c > 6 || v2_is2 {
            o.cf1c_slot += 10;
        } else {
            match c420 {
                0 => {
                    o.cf20 += 30;
                    o.cf1c_slot += 10;
                }
                1 => {
                    o.cf24 += 30;
                    o.cf20 += 10;
                    o.cf1c0 += 30;
                }
                2 => {
                    o.cf24 += 10;
                    o.cf20 += 30;
                }
                _ => {}
            }
        }
    } else {
        o.flag4 = true;
    }
    o
}

pub struct R631Kc402Case {
    pub name: &'static str,
    pub gate: bool,
    pub err_below: bool,
    pub flag525_zero: bool,
    pub c41c: i32,
    pub c424: u32,
    pub c420: u32,
    pub probe: bool,
    pub sign_diff: bool,
    pub v2_is2: bool,
    pub want: R631Kc402Out,
}

const R631KC_402_ZERO: R631Kc402Out = R631Kc402Out {
    flag4: false,
    cf1c_slot: 0,
    cf1c0: 0,
    c8_slot: 0,
    cf20: 0,
    cf24: 0,
};

pub const R631KC_402FB0_CASES: &[R631Kc402Case] = &[
    R631Kc402Case {
        name: "gate_closed",
        gate: false,
        err_below: true,
        flag525_zero: true,
        c41c: 0,
        c424: 0,
        c420: 0,
        probe: false,
        sign_diff: true,
        v2_is2: false,
        want: R631KC_402_ZERO,
    },
    R631Kc402Case {
        name: "observed_zero_globals_flag4",
        gate: true,
        err_below: false,
        flag525_zero: true,
        c41c: 0,
        c424: 0,
        c420: 0,
        probe: false,
        sign_diff: false,
        v2_is2: false,
        want: R631Kc402Out {
            flag4: true,
            ..R631KC_402_ZERO
        },
    },
    R631Kc402Case {
        name: "below_err_sets_flag_then_slot1",
        gate: true,
        err_below: true,
        flag525_zero: true,
        c41c: 3,
        c424: 0,
        c420: 1,
        probe: false,
        sign_diff: false,
        v2_is2: false,
        want: R631Kc402Out {
            flag4: true,
            cf24: 30,
            cf20: 10,
            cf1c0: 30,
            ..R631KC_402_ZERO
        },
    },
    R631Kc402Case {
        name: "abs_not_lt5_no_flag",
        gate: true,
        err_below: true,
        flag525_zero: true,
        c41c: -5,
        c424: 0,
        c420: 2,
        probe: false,
        sign_diff: false,
        v2_is2: false,
        want: R631Kc402Out {
            cf24: 10,
            cf20: 30,
            ..R631KC_402_ZERO
        },
    },
    R631Kc402Case {
        name: "c424_slot2",
        gate: true,
        err_below: false,
        flag525_zero: true,
        c41c: 0,
        c424: 7,
        c420: 2,
        probe: false,
        sign_diff: false,
        v2_is2: false,
        want: R631Kc402Out {
            cf1c_slot: 10,
            ..R631KC_402_ZERO
        },
    },
    R631Kc402Case {
        name: "sign_diff_70",
        gate: true,
        err_below: false,
        flag525_zero: true,
        c41c: -20,
        c424: 0,
        c420: 0,
        probe: false,
        sign_diff: true,
        v2_is2: false,
        want: R631Kc402Out {
            c8_slot: 70,
            ..R631KC_402_ZERO
        },
    },
    R631Kc402Case {
        name: "probe_hit_slot0",
        gate: true,
        err_below: false,
        flag525_zero: true,
        c41c: 0,
        c424: 0,
        c420: 0,
        probe: true,
        sign_diff: false,
        v2_is2: false,
        want: R631Kc402Out {
            cf20: 30,
            cf1c_slot: 10,
            ..R631KC_402_ZERO
        },
    },
    R631Kc402Case {
        name: "c41c_gt6",
        gate: true,
        err_below: false,
        flag525_zero: true,
        c41c: 7,
        c424: 0,
        c420: 0,
        probe: false,
        sign_diff: false,
        v2_is2: false,
        want: R631Kc402Out {
            cf1c_slot: 10,
            ..R631KC_402_ZERO
        },
    },
    R631Kc402Case {
        name: "v2_is2",
        gate: true,
        err_below: false,
        flag525_zero: true,
        c41c: 2,
        c424: 0,
        c420: 2,
        probe: false,
        sign_diff: false,
        v2_is2: true,
        want: R631Kc402Out {
            cf1c_slot: 10,
            ..R631KC_402_ZERO
        },
    },
    R631Kc402Case {
        name: "slot_out_of_range",
        gate: true,
        err_below: false,
        flag525_zero: true,
        c41c: 2,
        c424: 0,
        c420: 5,
        probe: false,
        sign_diff: false,
        v2_is2: false,
        want: R631KC_402_ZERO,
    },
];

// ---------------------------------------------------------------------------
// sub_43AEE0 -- ellipsoid clamp (sqrt is sub_5471B0; disasm 0x43B043)
// ---------------------------------------------------------------------------

pub const R631KC_43AEE0_PAD: f32 = 2.0;

/// e = a4 + 2.0 on each axis; returns the clamped point `(v.x, bound*sign(v.y), v.z)`
/// only when the input is inside the padded ellipsoid and `|v.y| < bound`.
pub fn r631kc_43aee0_clamped(off: [f32; 3], ext: [f32; 3]) -> Option<[f32; 3]> {
    let e = [ext[0] + 2.0, ext[1] + 2.0, ext[2] + 2.0];
    if !(off[0].abs() < e[0] && off[1].abs() < e[1] && off[2].abs() < e[2]) {
        return None;
    }
    let r = 1.0 - (off[2] * off[2] / (e[2] * e[2]) + off[0] * off[0] / (e[0] * e[0]));
    if r < 0.0 {
        return None;
    }
    let bound = (e[1] * e[1] * r).max(0.0).sqrt();
    let signed = if off[1] <= 0.0 { -bound } else { bound };
    if off[1].abs() < bound {
        Some([off[0], signed, off[2]])
    } else {
        None
    }
}

pub struct R631Kc43Case {
    pub off: [f32; 3],
    pub ext: [f32; 3],
    pub want: Option<[f32; 3]>,
}

pub const R631KC_43AEE0_CASES: &[R631Kc43Case] = &[
    R631Kc43Case {
        off: [3.0, 1.0, 1.0],
        ext: [8.0, 4.0, 2.0],
        want: Some([3.0, 5.523_586, 1.0]),
    },
    R631Kc43Case {
        off: [3.0, -1.0, 1.0],
        ext: [8.0, 4.0, 2.0],
        want: Some([3.0, -5.523_586, 1.0]),
    },
    R631Kc43Case {
        off: [0.0, 0.0, 0.0],
        ext: [8.0, 4.0, 2.0],
        want: Some([0.0, -6.0, 0.0]),
    },
    R631Kc43Case {
        off: [0.0, 5.9, 0.0],
        ext: [8.0, 4.0, 2.0],
        want: Some([0.0, 6.0, 0.0]),
    },
    R631Kc43Case {
        off: [0.0, 6.0, 0.0],
        ext: [8.0, 4.0, 2.0],
        want: None,
    },
    R631Kc43Case {
        off: [10.0, 0.0, 0.0],
        ext: [8.0, 4.0, 2.0],
        want: None,
    },
    R631Kc43Case {
        off: [9.9, 0.0, 3.9],
        ext: [8.0, 4.0, 2.0],
        want: None,
    },
    R631Kc43Case {
        off: [3.0, 1.0, 1.0],
        ext: [0.0, 0.0, 0.0],
        want: None,
    },
];

// ---------------------------------------------------------------------------
// sub_4DC000 -- HUD marker: color + size + rectangle + uv
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Kc4dcOut {
    pub color: u32,
    pub size: u32,
}

pub const R631KC_4DC000_COLOR_FIRST: u32 = 0xFF00_0000;
pub const R631KC_4DC000_COLOR_OTHER: u32 = 0xFF3F_3FFF;
pub const R631KC_4DC000_COLOR_PULSE_A: u32 = 0xFF00_00F8;
pub const R631KC_4DC000_COLOR_PULSE_B: u32 = 0xFFF8_0000;
pub const R631KC_4DC000_COLOR_TYPE7: u32 = 0xFF00_F800;
pub const R631KC_4DC000_COLOR_LAP: u32 = 0xFFFF_FF00;
pub const R631KC_4DC000_UV_MIN: f32 = 0.015625;
pub const R631KC_4DC000_UV_MAX: f32 = 0.984375;
pub const R631KC_4DC000_SIZE_FIRST: u32 = 84;
pub const R631KC_4DC000_SIZE_SECOND: u32 = 132;
pub const R631KC_4DC000_SIZE_OTHER: u32 = 54;

pub fn r631kc_4dc000_model(
    first: bool,
    second: bool,
    third: bool,
    flags_1732: u8,
    frame: u32,
    phase: i32,
    deadline: u32,
    type7: bool,
) -> R631Kc4dcOut {
    let mut color = if first {
        R631KC_4DC000_COLOR_FIRST
    } else {
        R631KC_4DC000_COLOR_OTHER
    };
    if flags_1732 & 0x10 != 0 {
        let word = ((frame >> 5) as i32).wrapping_add(phase) & 1;
        color = if word != 0 {
            R631KC_4DC000_COLOR_PULSE_A
        } else {
            R631KC_4DC000_COLOR_PULSE_B
        };
    } else if type7 {
        color = R631KC_4DC000_COLOR_TYPE7;
    }
    let mut size = R631KC_4DC000_SIZE_OTHER;
    if first {
        size = R631KC_4DC000_SIZE_FIRST;
    } else if second {
        size = R631KC_4DC000_SIZE_SECOND;
    } else if third && frame < deadline {
        color = R631KC_4DC000_COLOR_LAP;
        size = R631KC_4DC000_SIZE_FIRST;
    }
    R631Kc4dcOut { color, size }
}

/// Call argument order of 4D12C0: `(y0=cy-hh/2, x0=cx-hw/2, y1=cy+hh/2, x1=cx+hw/2)`.
pub fn r631kc_4dc000_rect(cx: f32, cy: f32, hw: f32, hh: f32) -> [f32; 4] {
    [cy - hh * 0.5, cx - hw * 0.5, cy + hh * 0.5, cx + hw * 0.5]
}

pub struct R631Kc4dcCase {
    pub name: &'static str,
    pub first: bool,
    pub second: bool,
    pub third: bool,
    pub flags: u8,
    pub frame: u32,
    pub phase: i32,
    pub deadline: u32,
    pub type7: bool,
    pub want: R631Kc4dcOut,
}

const fn r631kc_4dc(color: u32, size: u32) -> R631Kc4dcOut {
    R631Kc4dcOut { color, size }
}

pub const R631KC_4DC000_CASES: &[R631Kc4dcCase] = &[
    R631Kc4dcCase {
        name: "first",
        first: true,
        second: false,
        third: false,
        flags: 0,
        frame: 559,
        phase: 0,
        deadline: 0,
        type7: false,
        want: r631kc_4dc(0xFF00_0000, 84),
    },
    R631Kc4dcCase {
        name: "second",
        first: false,
        second: true,
        third: false,
        flags: 0,
        frame: 559,
        phase: 0,
        deadline: 0,
        type7: false,
        want: r631kc_4dc(0xFF3F_3FFF, 132),
    },
    R631Kc4dcCase {
        name: "third_before_deadline",
        first: false,
        second: false,
        third: true,
        flags: 0,
        frame: 100,
        phase: 0,
        deadline: 200,
        type7: false,
        want: r631kc_4dc(0xFFFF_FF00, 84),
    },
    R631Kc4dcCase {
        name: "third_after_deadline",
        first: false,
        second: false,
        third: true,
        flags: 0,
        frame: 300,
        phase: 0,
        deadline: 200,
        type7: false,
        want: r631kc_4dc(0xFF3F_3FFF, 54),
    },
    R631Kc4dcCase {
        name: "pulse_odd_frame_phase0",
        first: false,
        second: false,
        third: false,
        flags: 0x10,
        frame: 559,
        phase: 0,
        deadline: 0,
        type7: false,
        want: r631kc_4dc(0xFF00_00F8, 54),
    },
    R631Kc4dcCase {
        name: "pulse_even_frame_phase0",
        first: false,
        second: false,
        third: false,
        flags: 0x10,
        frame: 64,
        phase: 0,
        deadline: 0,
        type7: false,
        want: r631kc_4dc(0xFFF8_0000, 54),
    },
    R631Kc4dcCase {
        name: "pulse_phase_toggles",
        first: false,
        second: false,
        third: false,
        flags: 0x10,
        frame: 64,
        phase: 1,
        deadline: 0,
        type7: false,
        want: r631kc_4dc(0xFF00_00F8, 54),
    },
    R631Kc4dcCase {
        name: "type7",
        first: false,
        second: false,
        third: false,
        flags: 0,
        frame: 0,
        phase: 0,
        deadline: 0,
        type7: true,
        want: r631kc_4dc(0xFF00_F800, 54),
    },
    R631Kc4dcCase {
        name: "third_overrides_pulse_color",
        first: false,
        second: false,
        third: true,
        flags: 0x10,
        frame: 64,
        phase: 0,
        deadline: 1000,
        type7: false,
        want: r631kc_4dc(0xFFFF_FF00, 84),
    },
];

// ---------------------------------------------------------------------------
// sub_4F4D90 -- halo corners (no globals; immediate 0x3F4CCCCD only)
// ---------------------------------------------------------------------------

pub const R631KC_4F4D90_NEAR_MAX_BITS: u32 = 0x3F4C_CCCD;

pub fn r631kc_4f4d90_near(bits: u32) -> bool {
    bits <= R631KC_4F4D90_NEAR_MAX_BITS
}

/// Corner offsets written to obj+0x16C / 0x178 / 0x184 / 0x190.
pub fn r631kc_4f4d90_corners(center: [f32; 3], u: [f32; 3], v: [f32; 3]) -> [[f32; 3]; 4] {
    [
        [center[0] - u[0], center[1] - u[1], center[2] - u[2]],
        [center[0] + u[0], center[1] + u[1], center[2] + u[2]],
        [center[0] - v[0], center[1] - v[1], center[2] - v[2]],
        [center[0] + v[0], center[1] + v[1], center[2] + v[2]],
    ]
}

// ---------------------------------------------------------------------------
// sub_528A20 -- garage slot labels / pointer table
// ---------------------------------------------------------------------------

pub const R631KC_528A20_SLOTS: u32 = 16;
pub const R631KC_528A20_STRIDE_DWORDS: u32 = 36;
pub const R631KC_528A20_PRIMARY_BASE: u32 = 0x0087_F5EC;
pub const R631KC_528A20_SECONDARY_BASE: u32 = 0x0087_F6AC;

pub fn r631kc_528a20_template(i: u32, c4ce4: u32, c4cf8: u32, secondary: bool) -> &'static str {
    if secondary {
        "SL%02d"
    } else if i == 12 && c4ce4 == 4 {
        if c4cf8 != 0 {
            "CHBN"
        } else {
            "CHBD"
        }
    } else if c4cf8 != 0 {
        "SN%02d"
    } else {
        "SP%02d"
    }
}

pub fn r631kc_528a20_name(i: u32, c4ce4: u32, c4cf8: u32, secondary: bool) -> String {
    match r631kc_528a20_template(i, c4ce4, c4cf8, secondary) {
        "SN%02d" => format!("SN{i:02}"),
        "SP%02d" => format!("SP{i:02}"),
        "SL%02d" => format!("SL{i:02}"),
        other => other.to_string(),
    }
}

pub fn r631kc_528a20_slot_ptr(i: u32, secondary: bool) -> u32 {
    let base = if secondary {
        R631KC_528A20_SECONDARY_BASE
    } else {
        R631KC_528A20_PRIMARY_BASE
    };
    base + 12 * i
}

/// (i, c4ce4, c4cf8, secondary, expected name text).
pub const R631KC_528A20_CASES: &[(u32, u32, u32, bool, &str)] = &[
    (0, 0, 0, false, "SP00"),
    (1, 0, 0, false, "SP01"),
    (1, 0, 1, false, "SN01"),
    (12, 4, 0, false, "CHBD"),
    (12, 4, 1, false, "CHBN"),
    (12, 3, 0, false, "SP12"),
    (13, 4, 0, false, "SP13"),
    (4, 0, 0, true, "SL04"),
    (14, 4, 1, true, "SL14"),
];

// ---------------------------------------------------------------------------
// sub_423630 -- random event triggers
// ---------------------------------------------------------------------------

pub const R631KC_423630_WINDOWS: &[(u32, u32, u8)] = &[
    (8000, 7800, 1), // main: rand % 8000 > 7800
    (5000, 4958, 2), // short: rand % 5000 > 4958
    (5000, 4980, 4), // end: rand % 5000 > 4980
];

pub fn r631kc_423630_class(pos: i32, timer: i32) -> u8 {
    let mut out = 0u8;
    if (235..=485).contains(&pos) || (580..=850).contains(&pos) {
        out |= 1;
    }
    if pos > 65 && pos < 85 {
        out |= 2;
    }
    if pos > 935 && pos < 940 && timer > 10 {
        out |= 4;
    }
    out
}

pub fn r631kc_423630_hit(roll: u32, modulus: u32, threshold: u32) -> bool {
    roll % modulus > threshold
}

/// (pos, timer, expected class bits: 1 main, 2 short, 4 end).
pub const R631KC_423630_POS_CASES: &[(i32, i32, u8)] = &[
    (234, 100, 0),
    (235, 100, 1),
    (485, 100, 1),
    (486, 100, 0),
    (579, 100, 0),
    (580, 100, 1),
    (850, 100, 1),
    (851, 100, 0),
    (65, 0, 0),
    (66, 0, 2),
    (84, 0, 2),
    (85, 0, 0),
    (935, 11, 0),
    (936, 10, 0),
    (936, 11, 4),
    (939, 11, 4),
    (940, 11, 0),
    (936, 0, 0),
    (0, 0, 0),
];

/// (roll, modulus, threshold, expected hit).
pub const R631KC_423630_ROLL_CASES: &[(u32, u32, u32, bool)] = &[
    (0, 8000, 7800, false),
    (7800, 8000, 7800, false),
    (7801, 8000, 7800, true),
    (7999, 8000, 7800, true),
    (0, 5000, 4958, false),
    (4958, 5000, 4958, false),
    (4959, 5000, 4958, true),
    (4999, 5000, 4958, true),
    (0, 5000, 4980, false),
    (4980, 5000, 4980, false),
    (4981, 5000, 4980, true),
    (4999, 5000, 4980, true),
];

// ---------------------------------------------------------------------------
// sub_5254A0 -- two-lane HUD queue pop / clear
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Kc525State {
    pub pending: [u32; 2], // 87EE5C[0..2)
    pub count: [u32; 2],   // 87EE74[0..2)
    pub kind: [u32; 2],    // 87EE6C[0..2)
    pub shared68: u32,     // 87EE68
}

pub const R631KC_5254A0_ZERO: R631Kc525State = R631Kc525State {
    pending: [0, 0],
    count: [0, 0],
    kind: [0, 0],
    shared68: 0,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R631Kc525Step {
    pub cleared: bool,
    pub reset_kind4: bool,
    pub reset_shared: bool,
    pub popped: bool,
    pub shifted: bool,
}

pub fn r631kc_5254a0_index(a1: i32) -> u32 {
    if a1 > 1 || a1 < 0 {
        0
    } else {
        a1 as u32
    }
}

pub fn r631kc_5254a0_model(a1: i32, debounce: bool, st: &mut R631Kc525State) -> R631Kc525Step {
    let idx = r631kc_5254a0_index(a1) as usize;
    let mut step = R631Kc525Step::default();
    if st.pending[idx] != 0 && debounce {
        if st.count[0] == 0 && st.shared68 != 0 {
            st.shared68 = 0;
            step.reset_shared = true;
        }
        st.pending[idx] = 0;
        step.cleared = true;
        if st.kind[idx] == 4 {
            st.kind[idx] = 0;
            step.reset_kind4 = true;
        }
    }
    if st.count[idx] != 0 && st.pending[idx] == 0 {
        st.count[idx] -= 1;
        step.popped = true;
        if st.count[idx] != 0 {
            step.shifted = true;
        }
    }
    step
}

// ---------------------------------------------------------------------------
// sub_4118C0 -- score highlight flag
// ---------------------------------------------------------------------------

pub const R631KC_4118C0_SUM_LABELS: [&str; 15] = [
    "5CCEDC", "5CCED8", "5CCED4", "5CCEB8", "5CCEB4", "5CCEB0", "5CCE88", "5CCE84", "5CCE80",
    "5CCF00", "5CCEFC", "5CCEF8", "5CCED0", "5CCECC", "5CCEC8",
];

pub fn r631kc_4118c0_sum(vals: &[u32; 15]) -> i64 {
    vals.iter().map(|&v| i64::from(v as i32)).sum()
}

pub fn r631kc_4118c0_gate(flag_7c4d10: u32, probe_41dd20: u32, flags_1449: u8, sum: i64) -> bool {
    flag_7c4d10 != 0 && probe_41dd20 == 0 && (flags_1449 & 2) == 0 && sum == 0
}

pub fn r631kc_4118c0_v4(state_5cce68: i32, slot_1476: i32) -> i32 {
    state_5cce68 - slot_1476 + 1
}

pub fn r631kc_4118c0_highlight(candidate_eq: bool, value: f32, target: f32, v4: i32) -> bool {
    candidate_eq && ((value <= target && v4 != 2) || (value >= target && v4 != 0))
}

/// (candidate_eq, value, target, v4, expected).
pub const R631KC_4118C0_CASES: &[(bool, f32, f32, i32, bool)] = &[
    (true, 5.0, 10.0, 2, false),
    (true, 5.0, 10.0, 0, true),
    (true, 15.0, 10.0, 0, false),
    (true, 15.0, 10.0, 1, true),
    (true, 15.0, 10.0, 2, true),
    (true, 10.0, 10.0, 0, true),
    (true, 10.0, 10.0, 2, true),
    (false, 10.0, 10.0, 0, false),
];

// ---------------------------------------------------------------------------
// sub_462BA0 -- save-slot row -> menu globals
// ---------------------------------------------------------------------------

pub fn r631kc_462ba0_fields(row: &[u32; 7]) -> [u32; 5] {
    // v4[7i+28], [+31], [+29], [+30], [+32] -> 7C4CE4, 7C4CF4, 7C4CFC, 7C4CF8, 7C4CF0
    [row[0], row[3], row[1], row[2], row[4]]
}

pub fn r631kc_462ba0_selected(rows: &[[u32; 7]], selected: i32) -> Option<[u32; 5]> {
    if selected < 0 {
        return None;
    }
    rows.get(selected as usize).map(r631kc_462ba0_fields)
}

// ---------------------------------------------------------------------------
// sub_40FB90 -- driver AI tick action choice
// ---------------------------------------------------------------------------

pub const R631KC_40FB90_SPEED_MIN_BITS: u32 = 0x3E99_999A; // 0.3f
pub const R631KC_40FB90_PLAN_RATE: f32 = 0.04; // flt_591778
pub const R631KC_40FB90_WIDE_ANGLE: f64 = 2.5; // dbl_591780
pub const R631KC_40FB90_ACCEL_ANGLE: f64 = 13.4109; // dbl_591790
pub const R631KC_40FB90_HALF: f32 = 0.5; // flt_591788
pub const R631KC_40FB90_DECEL_STEP: f32 = 0.2; // 40FE70(0.2)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R631Kc40fbAction {
    NoOp,
    Slow,
    Flag1135,
    Accelerate,
    Hold,
    SlowDown,
    Backup,
}

#[derive(Clone, Copy, Debug)]
pub struct R631Kc40fbIn {
    pub locked: bool,
    pub speed_bits: u32,
    pub flag1135: bool,
    pub d2100: u32,
    pub f1084: f32,
    pub flags505: u8,
    pub lat_lo: f32,
    pub lat_hi: f32,
    pub limit: f32,
    pub v2: f32,
    pub ccb30: f32,
    pub time: u32,
    pub deadline: u32,
    pub f412: f32,
    pub f1076: f32,
    pub f2084: f32,
}

pub const R631KC_40FB90_BASE: R631Kc40fbIn = R631Kc40fbIn {
    locked: false,
    speed_bits: 0x3F00_0000, // 0.5f
    flag1135: false,
    d2100: 0,
    f1084: 0.0,
    flags505: 0,
    lat_lo: -100.0,
    lat_hi: 100.0,
    limit: 0.0,
    v2: 1.0,
    ccb30: 0.0,
    time: 1000,
    deadline: 500,
    f412: 1.0,
    f1076: 0.0,
    f2084: 10.0,
};

pub fn r631kc_40fb90_action(i: &R631Kc40fbIn) -> R631Kc40fbAction {
    use R631Kc40fbAction::*;
    if i.locked {
        return NoOp;
    }
    if (i.speed_bits as i32) < R631KC_40FB90_SPEED_MIN_BITS as i32 {
        return Slow;
    }
    if i.flag1135 {
        return Flag1135;
    }
    if i.d2100 == 1 || i.f1084 < 0.0 {
        return Accelerate;
    }
    let corridor = (i.flags505 & 2) != 0
        || (i.lat_lo <= i.limit
            && i.lat_hi >= i.limit
            && i.v2 * R631KC_40FB90_PLAN_RATE >= i.ccb30.abs()
            && i.time >= i.deadline
            && (i.f412 <= R631KC_40FB90_WIDE_ANGLE as f32
                || i.f1076.abs() <= i.f1084 * R631KC_40FB90_HALF));
    if corridor {
        if f64::from(i.f2084) < R631KC_40FB90_ACCEL_ANGLE {
            Accelerate
        } else {
            Hold
        }
    } else if i.time >= i.deadline {
        SlowDown
    } else {
        Backup
    }
}

pub struct R631Kc40fbCase {
    pub name: &'static str,
    pub input: R631Kc40fbIn,
    pub want: R631Kc40fbAction,
}

pub const R631KC_40FB90_CASES: &[R631Kc40fbCase] = &[
    R631Kc40fbCase {
        name: "locked",
        input: R631Kc40fbIn {
            locked: true,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::NoOp,
    },
    R631Kc40fbCase {
        name: "speed_below_0p3",
        input: R631Kc40fbIn {
            speed_bits: 0x3E99_9999,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Slow,
    },
    R631Kc40fbCase {
        name: "speed_equal_0p3",
        input: R631Kc40fbIn {
            speed_bits: 0x3E99_999A,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Accelerate,
    },
    R631Kc40fbCase {
        name: "flag1135",
        input: R631Kc40fbIn {
            flag1135: true,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Flag1135,
    },
    R631Kc40fbCase {
        name: "d2100_one",
        input: R631Kc40fbIn {
            d2100: 1,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Accelerate,
    },
    R631Kc40fbCase {
        name: "negative_f1084",
        input: R631Kc40fbIn {
            f1084: -0.1,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Accelerate,
    },
    R631Kc40fbCase {
        name: "flag505_bypass",
        input: R631Kc40fbIn {
            flags505: 2,
            v2: 0.0,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Accelerate,
    },
    R631Kc40fbCase {
        name: "corridor_hold",
        input: R631Kc40fbIn {
            f2084: 14.0,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Hold,
    },
    R631Kc40fbCase {
        name: "corridor_accelerate",
        input: R631Kc40fbIn {
            f2084: 13.0,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Accelerate,
    },
    R631Kc40fbCase {
        name: "lane_speed_below_skip_rate",
        input: R631Kc40fbIn {
            v2: 0.5,
            ccb30: 0.029157,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::SlowDown,
    },
    R631Kc40fbCase {
        name: "lane_rate_ok_but_too_early",
        input: R631Kc40fbIn {
            time: 400,
            deadline: 500,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Backup,
    },
    R631Kc40fbCase {
        name: "wide_angle_fallback_small_yaw",
        input: R631Kc40fbIn {
            f412: 3.0,
            f1076: 1.0,
            f1084: 2.0,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Accelerate,
    },
    R631Kc40fbCase {
        name: "wide_angle_fallback_big_yaw",
        input: R631Kc40fbIn {
            f412: 3.0,
            f1076: 1.5,
            f1084: 2.0,
            time: 400,
            deadline: 500,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::Backup,
    },
    R631Kc40fbCase {
        name: "lateral_limit_outside",
        input: R631Kc40fbIn {
            lat_lo: 1.0,
            lat_hi: 100.0,
            limit: 0.0,
            ..R631KC_40FB90_BASE
        },
        want: R631Kc40fbAction::SlowDown,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r631kc_obs(label)
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn r631kc_metadata() {
        assert_eq!(R631KC_FUNCS.len(), 12);
        assert_eq!(R631KC_TOTAL_BYTES, 6007);
        assert_eq!(R631KC_U32_OBS.len(), 80);
        assert_eq!(R631KC_F64_OBS.len(), 4);
        assert_eq!(R631KC_DUMPS.len(), 7);
        let names: Vec<&str> = R631KC_FUNCS.iter().map(|f| f.name).collect();
        assert_eq!(
            names,
            vec![
                "sub_4CF560",
                "sub_5268B0",
                "sub_402FB0",
                "sub_43AEE0",
                "sub_4DC000",
                "sub_4F4D90",
                "sub_528A20",
                "sub_423630",
                "sub_5254A0",
                "sub_4118C0",
                "sub_462BA0",
                "sub_40FB90",
            ]
        );
        let sizes: Vec<u16> = R631KC_FUNCS.iter().map(|f| f.size).collect();
        assert_eq!(
            sizes,
            vec![496, 497, 498, 498, 498, 498, 499, 501, 503, 506, 506, 507]
        );
        assert_eq!(R631KC_FUNCS[0].ea, 0x004C_F560);
        assert_eq!(R631KC_FUNCS[11].ea, 0x0040_FB90);
        for f in R631KC_FUNCS.iter() {
            assert_eq!(f.sha256.len(), 64);
            assert!(f.test.starts_with("r631kc_"));
            assert!(f.semantic.len() > 40);
        }
        for o in R631KC_U32_OBS.iter() {
            assert_eq!(o.vals.len(), 7);
        }
        for o in R631KC_F64_OBS.iter() {
            assert_eq!(o.vals.len(), 7);
        }
    }

    #[test]
    fn r631kc_4cf560_tick() {
        assert_eq!(obs("7C4BF4"), [0; 7]);
        assert_eq!(obs("7C4CA0"), [0; 7]);
        assert_eq!(obs("7C4CAC"), [0; 7]);
        assert_eq!(obs("661A64"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("853B64"), [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(obs("853B5C"), [559, 466, 468, 669, 674, 0, 470]);
        // 7C4BF4 == 0 in every dump -> the mode-3 overtake branch never opens as observed.
        for d in 0..7 {
            assert!(!r631kc_4cf560_overtake(
                obs("7C4BF4")[d],
                obs("853B5C")[d],
                obs("853B64")[d],
                0,
                0
            ));
            assert!(!r631kc_4cf560_early(0));
        }
        for &(mode, elapsed, limit, flags, count, want) in R631KC_4CF560_CASES {
            assert_eq!(
                r631kc_4cf560_overtake(mode, elapsed, limit, flags, count),
                want,
                "mode {mode} elapsed {elapsed} limit {limit} flags {flags} count {count}"
            );
        }
        assert!(r631kc_4cf560_early(1));
    }

    #[test]
    fn r631kc_5268b0_anchor() {
        let base_bits = [
            obs("64F1A4[0]+0")[0],
            obs("64F1A4[0]+4")[0],
            obs("64F1A4[0]+8")[0],
        ];
        let dir_bits = [
            obs("64F1A4[0]+36")[0],
            obs("64F1A4[0]+40")[0],
            obs("64F1A4[0]+44")[0],
        ];
        assert_eq!(base_bits, [0xBF66_E200, 0xBD4B_D000, 0x3FF3_C880]);
        assert_eq!(dir_bits, [0xBF1A_0000, 0, 0xBF48_0000]);
        assert_eq!(
            obs("64F1A4[0]+56"),
            [0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0, 0x40900000]
        );
        assert_eq!(
            obs("64F1A4[0]+60"),
            [0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0, 0x40900000]
        );
        assert_eq!(obs("64F1A4[0]+68"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("64F1A4[0]+72"), [1, 1, 1, 1, 1, 0, 1]);
        let base = base_bits.map(f32::from_bits);
        let dir = dir_bits.map(f32::from_bits);
        let off = (obs("64F1A4[0]+68")[0] as f32) * f32::from_bits(obs("64F1A4[0]+56")[0])
            + (obs("64F1A4[0]+72")[0] as f32) * f32::from_bits(obs("64F1A4[0]+60")[0]);
        assert_eq!(off, 9.0);
        let p = r631kc_5268b0_point(base, dir, 2.5, off, true);
        let got_bits = [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()];
        assert_eq!(got_bits, R631KC_5268B0_POINT_BITS);
        for &(name, s, off, a3, want) in R631KC_5268B0_CASES {
            assert_eq!(r631kc_5268b0_scale(s, off, a3), want, "{name}");
        }
        assert_eq!(obs("59EEB1"), [0x3E99999A; 7]);
        assert_eq!(obs("59EEB5"), [0x3F000000; 7]);
    }

    #[test]
    fn r631kc_402fb0_score() {
        assert_eq!(obs("5CB41C"), [0; 7]);
        assert_eq!(obs("5CB420"), [0; 7]);
        assert_eq!(obs("5CB424"), [0; 7]);
        assert_eq!(obs("5CCF20"), [0; 7]);
        assert_eq!(obs("5CCF24"), [0; 7]);
        assert_eq!(obs("5CCF1C"), [0; 7]);
        assert_eq!(obs("5CCEC8"), [0; 7]);
        for v in r631kc_f64("5910BF") {
            assert!((v - 15.64605).abs() < 1e-9);
        }
        // With the dumped globals (all zero, probe unknown=false) the only effect is flag4.
        let c41c = obs("5CB41C")[0] as i32;
        let c424 = obs("5CB424")[0];
        let c420 = obs("5CB420")[0];
        let got = r631kc_402fb0_model(true, false, true, c41c, c424, c420, false, false, false);
        assert_eq!(
            got,
            R631Kc402Out {
                flag4: true,
                ..R631KC_402_ZERO
            }
        );
        for c in R631KC_402FB0_CASES {
            let got = r631kc_402fb0_model(
                c.gate,
                c.err_below,
                c.flag525_zero,
                c.c41c,
                c.c424,
                c.c420,
                c.probe,
                c.sign_diff,
                c.v2_is2,
            );
            assert_eq!(got, c.want, "{}", c.name);
        }
    }

    #[test]
    fn r631kc_43aee0_ellipse() {
        assert_eq!(obs("592A05"), [0x40000000; 7]);
        assert_eq!(R631KC_43AEE0_PAD, 2.0);
        for (ci, c) in R631KC_43AEE0_CASES.iter().enumerate() {
            match (r631kc_43aee0_clamped(c.off, c.ext), c.want) {
                (None, None) => {}
                (Some(got), Some(want)) => {
                    for k in 0..3 {
                        assert!(
                            close(got[k], want[k]),
                            "case {ci} axis {k}: {got:?} != {want:?}"
                        );
                    }
                }
                (got, want) => panic!("case {ci}: {got:?} != {want:?}"),
            }
        }
    }

    #[test]
    fn r631kc_4dc000_marker() {
        assert_eq!(obs("7C4CE4"), [0; 7]);
        assert_eq!(obs("7C4CE0"), [1; 7]);
        assert_eq!(obs("7C4B80"), [1; 7]);
        assert_eq!(obs("7C4D10"), [1; 7]);
        assert_eq!(
            obs("81A5D8"),
            [0x42580000, 0x42580000, 0x42580000, 0x42580000, 0x42580000, 0, 0x42580000]
        );
        assert_eq!(
            obs("81A5E0"),
            [0x43040000, 0x43040000, 0x43040000, 0x43040000, 0x43040000, 0, 0x43040000]
        );
        assert_eq!(
            obs("81A5E8"),
            [0x42A80000, 0x42A80000, 0x42A80000, 0x42A80000, 0x42A80000, 0, 0x42A80000]
        );
        for v in r631kc_f64("599C6B") {
            assert_eq!(v, 0.5);
        }
        assert_eq!(R631KC_4DC000_UV_MIN, 1.0 / 64.0);
        assert_eq!(R631KC_4DC000_UV_MAX, 63.0 / 64.0);
        assert_eq!(
            r631kc_4dc000_rect(10.0, 20.0, 8.0, 6.0),
            [17.0, 6.0, 23.0, 14.0]
        );
        for c in R631KC_4DC000_CASES {
            let got = r631kc_4dc000_model(
                c.first, c.second, c.third, c.flags, c.frame, c.phase, c.deadline, c.type7,
            );
            assert_eq!(got, c.want, "{}", c.name);
        }
    }

    #[test]
    fn r631kc_4f4d90_halo() {
        assert_eq!(R631KC_4F4D90_NEAR_MAX_BITS, 0x3F4C_CCCD);
        assert_eq!(f32::from_bits(R631KC_4F4D90_NEAR_MAX_BITS), 0.8);
        assert!(r631kc_4f4d90_near(0x3F4C_CCCD));
        assert!(r631kc_4f4d90_near(0x3F00_0000));
        assert!(!r631kc_4f4d90_near(0x3F4C_CCCE));
        let corners = r631kc_4f4d90_corners([1.0, 2.0, 3.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(
            corners,
            [
                [0.0, 2.0, 3.0],
                [2.0, 2.0, 3.0],
                [1.0, 1.0, 3.0],
                [1.0, 3.0, 3.0]
            ]
        );
        let corners2 = r631kc_4f4d90_corners([0.0; 3], [1.0, 2.0, 3.0], [4.0, 5.0, 6.0]);
        assert_eq!(
            corners2,
            [
                [-1.0, -2.0, -3.0],
                [1.0, 2.0, 3.0],
                [-4.0, -5.0, -6.0],
                [4.0, 5.0, 6.0]
            ]
        );
    }

    #[test]
    fn r631kc_528a20_slots() {
        assert_eq!(obs("5BF314[0]"), [0; 7]);
        assert_eq!(obs("5BF314[1]"), [1; 7]);
        assert_eq!(obs("5BF314[12]"), [2; 7]);
        assert_eq!(obs("5BF314[14]"), [15; 7]);
        assert_eq!(
            obs("5BF378[1]"),
            [0x0087F5F8, 0x0087F5F8, 0x0087F5F8, 0x0087F5F8, 0x0087F5F8, 0, 0x0087F5F8]
        );
        assert_eq!(
            obs("5BF378[2]"),
            [0x0087F604, 0x0087F604, 0x0087F604, 0x0087F604, 0x0087F604, 0, 0x0087F604]
        );
        assert_eq!(
            obs("5BF398[1]"),
            [0x0087F6B8, 0x0087F6B8, 0x0087F6B8, 0x0087F6B8, 0x0087F6B8, 0, 0x0087F6B8]
        );
        assert_eq!(
            obs("5BF398[4]"),
            [0x0087F6DC, 0x0087F6DC, 0x0087F6DC, 0x0087F6DC, 0x0087F6DC, 0, 0x0087F6DC]
        );
        assert_eq!(obs("7C4CE4"), [0; 7]);
        assert_eq!(obs("7C4CF8"), [0; 7]);
        for &(i, c4ce4, c4cf8, secondary, want) in R631KC_528A20_CASES {
            assert_eq!(r631kc_528a20_name(i, c4ce4, c4cf8, secondary), want);
        }
        assert_eq!(r631kc_528a20_slot_ptr(1, false), obs("5BF378[1]")[0]);
        assert_eq!(r631kc_528a20_slot_ptr(2, false), obs("5BF378[2]")[0]);
        assert_eq!(r631kc_528a20_slot_ptr(1, true), obs("5BF398[1]")[0]);
        assert_eq!(r631kc_528a20_slot_ptr(4, true), obs("5BF398[4]")[0]);
        assert_eq!(obs("59EFAD")[0].to_le_bytes(), *b"CHBN");
        assert_eq!(obs("59EFB2")[0].to_le_bytes(), *b"CHBD");
        assert_eq!(obs("59EFB7")[0].to_le_bytes(), *b"SN%0");
        assert_eq!(obs("59EFBE")[0].to_le_bytes(), *b"SP%0");
        assert_eq!(obs("59EFC5")[0].to_le_bytes(), *b"SL%0");
        assert_eq!(R631KC_528A20_SLOTS, 16);
        assert_eq!(R631KC_528A20_STRIDE_DWORDS, 36);
    }

    #[test]
    fn r631kc_423630_triggers() {
        assert_eq!(obs("7C4BEC"), [0; 7]);
        for &(pos, timer, want) in R631KC_423630_POS_CASES {
            assert_eq!(
                r631kc_423630_class(pos, timer),
                want,
                "pos {pos} timer {timer}"
            );
        }
        for &(roll, modulus, threshold, want) in R631KC_423630_ROLL_CASES {
            assert_eq!(r631kc_423630_hit(roll, modulus, threshold), want);
        }
        for &(m, t, bit) in R631KC_423630_WINDOWS {
            assert!(!r631kc_423630_hit(t, m, t));
            assert!(r631kc_423630_hit(t + 1, m, t));
            assert_eq!(bit.count_ones(), 1);
        }
    }

    #[test]
    fn r631kc_5254a0_queue() {
        for label in [
            "87EE5C", "87EE60", "87EE68", "87EE6C", "87EE70", "87EE74", "87EE78", "87EE94",
            "87F0D4",
        ] {
            assert_eq!(obs(label), [0; 7], "{label}");
        }
        assert_eq!(r631kc_5254a0_index(2), 0);
        assert_eq!(r631kc_5254a0_index(1), 1);
        let mut st = R631KC_5254A0_ZERO;
        let step = r631kc_5254a0_model(0, true, &mut st);
        assert_eq!(step, R631Kc525Step::default());
        assert_eq!(st, R631KC_5254A0_ZERO);
        let mut st = R631Kc525State {
            pending: [5, 0],
            count: [0, 0],
            kind: [4, 0],
            shared68: 9,
        };
        let step = r631kc_5254a0_model(0, true, &mut st);
        assert!(step.cleared && step.reset_kind4 && step.reset_shared && !step.popped);
        assert_eq!(
            st,
            R631Kc525State {
                pending: [0, 0],
                count: [0, 0],
                kind: [0, 0],
                shared68: 0
            }
        );
        let mut st = R631Kc525State {
            pending: [0, 0],
            count: [0, 3],
            kind: [0, 0],
            shared68: 0,
        };
        let step = r631kc_5254a0_model(1, false, &mut st);
        assert!(step.popped && step.shifted && !step.cleared);
        assert_eq!(st.count, [0, 2]);
        let mut st = R631Kc525State {
            pending: [0, 0],
            count: [0, 1],
            kind: [0, 0],
            shared68: 0,
        };
        let step = r631kc_5254a0_model(1, false, &mut st);
        assert!(step.popped && !step.shifted);
        assert_eq!(st.count, [0, 0]);
        // clearing pending then the pop branch fires in the same call
        let mut st = R631Kc525State {
            pending: [5, 0],
            count: [1, 0],
            kind: [0, 0],
            shared68: 0,
        };
        let step = r631kc_5254a0_model(0, true, &mut st);
        assert!(step.cleared && step.popped && !step.shifted);
        assert_eq!(st.count[0], 0);
        // no debounce -> pending stays, no pop
        let mut st = R631Kc525State {
            pending: [5, 0],
            count: [0, 0],
            kind: [0, 0],
            shared68: 0,
        };
        let step = r631kc_5254a0_model(0, false, &mut st);
        assert_eq!(step, R631Kc525Step::default());
        assert_eq!(
            st,
            R631Kc525State {
                pending: [5, 0],
                count: [0, 0],
                kind: [0, 0],
                shared68: 0
            }
        );
        // a1=2 clamps to lane 0
        let mut st = R631Kc525State {
            pending: [5, 0],
            count: [0, 0],
            kind: [4, 0],
            shared68: 0,
        };
        let step = r631kc_5254a0_model(2, true, &mut st);
        assert!(step.cleared && step.reset_kind4);
        assert_eq!(st.pending, [0, 0]);
    }

    #[test]
    fn r631kc_4118c0_highlight_flag() {
        assert_eq!(obs("7C4D10"), [1; 7]);
        assert_eq!(obs("5CCE68"), [6, 6, 6, 7, 7, 0, 6]);
        let mut sums = [0i64; 7];
        for d in 0..7 {
            let mut vals = [0u32; 15];
            for (k, label) in R631KC_4118C0_SUM_LABELS.iter().enumerate() {
                vals[k] = obs(label)[d];
            }
            sums[d] = r631kc_4118c0_sum(&vals);
        }
        assert_eq!(sums, [-27, -27, 0, -21, -25, 0, -14]);
        for d in 0..7 {
            assert_eq!(
                r631kc_4118c0_gate(obs("7C4D10")[d], 0, 0, sums[d]),
                sums[d] == 0
            );
            assert!(!r631kc_4118c0_gate(obs("7C4D10")[d], 1, 0, sums[d]));
            assert!(!r631kc_4118c0_gate(obs("7C4D10")[d], 0, 2, sums[d]));
        }
        assert_eq!(r631kc_4118c0_v4(6, 5), 2);
        assert_eq!(r631kc_4118c0_v4(6, 6), 1);
        assert_eq!(r631kc_4118c0_v4(7, 8), 0);
        for &(candidate_eq, value, target, v4, want) in R631KC_4118C0_CASES {
            assert_eq!(
                r631kc_4118c0_highlight(candidate_eq, value, target, v4),
                want
            );
        }
    }

    #[test]
    fn r631kc_462ba0_saves() {
        assert_eq!(obs("5B21E4"), [0x0069F44C; 7]);
        assert_eq!(obs("5B21E4+116"), [0; 7]);
        assert_eq!(obs("5B221C"), [0x0069F8AC; 7]);
        assert_eq!(obs("5B2270"), [0x0069F21C; 7]);
        assert_eq!(obs("5B21E4")[0] + 116, 0x0069F4C0);
        let rows = [[10, 11, 12, 13, 14, 15, 16], [20, 21, 22, 23, 24, 25, 26]];
        assert_eq!(r631kc_462ba0_selected(&rows, 0), Some([10, 13, 11, 12, 14]));
        assert_eq!(r631kc_462ba0_selected(&rows, 1), Some([20, 23, 21, 22, 24]));
        assert_eq!(r631kc_462ba0_selected(&rows, 2), None);
        assert_eq!(r631kc_462ba0_selected(&rows, -1), None);
    }

    #[test]
    fn r631kc_40fb90_driver_ai() {
        assert_eq!(R631KC_40FB90_SPEED_MIN_BITS, 1050253722);
        assert_eq!(f32::from_bits(R631KC_40FB90_SPEED_MIN_BITS), 0.3);
        assert_eq!(R631KC_40FB90_PLAN_RATE.to_bits(), obs("591778")[0]);
        assert_eq!(R631KC_40FB90_HALF.to_bits(), obs("591788")[0]);
        let wide = r631kc_f64("591780");
        assert_eq!(wide, [2.5; 7]);
        assert_eq!(R631KC_40FB90_WIDE_ANGLE, 2.5);
        let acc = r631kc_f64("591790");
        for v in acc {
            assert!((v - 13.4109).abs() < 1e-9);
        }
        assert_eq!(
            obs("5CCB30"),
            [0x3CEEDAC0, 0, 0, 0xBC11B1C0, 0xBC138AC0, 0, 0]
        );
        assert!((f32::from_bits(obs("5CCB30")[0]) - 0.029157).abs() < 1e-6);
        assert_eq!(R631KC_40FB90_DECEL_STEP, 0.2);
        assert_eq!(obs("853B5C"), [559, 466, 468, 669, 674, 0, 470]);
        for c in R631KC_40FB90_CASES {
            assert_eq!(r631kc_40fb90_action(&c.input), c.want, "{}", c.name);
        }
    }
}
