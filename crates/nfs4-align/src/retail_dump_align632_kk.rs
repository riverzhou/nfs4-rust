//! Round 632 Batch KK -- dump-numeric alignment of 12 functions (646..674 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays body, the byte-pinned code in the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`; never raw VA indexing), and the state extracts
//! in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! Eleven of the twelve code ranges are byte-identical in 7/7 dumps.  `sub_4E8A30`
//! is 2/7: its only varying bytes are the top two bytes of the rel32 at +112 for the
//! `call` at +109 (the `81EB44 == 0` path); in each dump that rel32 lands on a
//! generated per-run trampoline whose body calls the original `sub_544FC0` and
//! returns.  The remaining 647 bytes are identical in 7/7 dumps.  The const tables
//! below are the dumped globals/immediates that drive the models; `R632KK_U32_OBS` /
//! `R632KK_U64_OBS` hold the observed value in each of the seven dumps in
//! `R632KK_DUMPS` order.  The tests are table-driven over those constants.

#![allow(dead_code)]

pub const R632KK_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R632KkFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R632KK_FUNCS: [R632KkFn; 12] = [
    R632KkFn {
        name: "sub_45A7E0",
        ea: 0x0045_A7E0,
        size: 646,
        sha256: "81136f104585019468a2d677fb5ddef35feec6cc3190e08b00b4c3e47c80d1bd",
        fnv64: 0xBD60_F0EB_7F98_2C98,
        semantic: "view transform + extent clip: out0=a3*681424+a4*681418+a5*681430-681448, out1=a4*68141C+a3*681428+a5*681434-68144C, out2=a4*681420+a3*68142C+a5*681438-681450 -> 6813C4/C8/CC; reject if |out|>a2[36]/[37]/[38] (f32 at +0x90/+0x94/+0x98); accept: 681460=a1[13]*a1[36]*a4+a1[2]+a1[16]*a1[37]*a3+a1[19]*a1[38]*a5 and +1 per component (a1[14]/[3]/[17]/[20], a1[15]/[4]/[18]/[21]), return 1",
        test: "r632kk_45a7e0_view_clip",
    },
    R632KkFn {
        name: "sub_476EF0",
        ea: 0x0047_6EF0,
        size: 647,
        sha256: "79825b4352b112b80eb474d06e07c5db572b11aac6a11487419fc05306460c3a",
        fnv64: 0xC9B9_61B5_EED0_5731,
        semantic: "event list build: 68C2F8=68C2FC=0; 450FC0(2,7C4B80,&v14); memset(68BFD8,0xFF,0x320); v13=451A70(a1); loop i=4734F0(i)!=0: v13==-1: kind==32 -> 68C2F8=1 and ids {18,2,42}; else hide ids {41,42,39,24}, else blocked if 472EA0||472C80, else 476DD0; v13!=-1 -> 473450(&v13)==i; emit 1 or 4 (472AF0) rows {i,j,byte(472530(i,j)*20.0)}; hide row if j>0&&kind in {1,2}&&v14==1 or a1[6]==2&&(i8)score_byte>a2+1; 476E60!=0 -> qsort(476EA0) and return 1",
        test: "r632kk_476ef0_event_list",
    },
    R632KkFn {
        name: "sub_4EB870",
        ea: 0x004E_B870,
        size: 648,
        sha256: "7b7f710aed7a6de0ae0819fafd410ceb9b08081fdfe2c71448d0aef687c1818c",
        fnv64: 0x5594_A389_AFC7_FB11,
        semantic: "two screen passes over count=hi16(826566): 82650C!=0 -> first pass 4FBF90(row i+15), then second pass per row 4FBBA0: 0xFFFF -> row i+23; else byte 8215B3[60*row] -> 473410; 0xFFFF -> 4010E0(aHostDoesnTHave); 472980(byte)!=0 -> 4EB5D0(type 20,index)+4EB760; row i+23; 82650C==0 -> 4FBF90(i+23) only; 82651C==2 -> ebx=517890; 0x1E=30 byte per row",
        test: "r632kk_4eb870_menu_rows",
    },
    R632KkFn {
        name: "sub_449160",
        ea: 0x0044_9160,
        size: 649,
        sha256: "580bcce8293adb2bad91af9468f5c69102f5b1aef28323af90c2e7940e1d69fe",
        fnv64: 0xF3F9_B8F5_A587_50DE,
        semantic: "AI hesitation timer at a1+2304 (0x900): if >0: v1=(c138==0?1:byte[c13c]); dec1 if c128<0.1||!(b1f8&4); sub2 if c138==0||(v1&0x1f)==0||==0xE; c220<5.0&&w1a4==0&&c128<0.5 -> f58/f5c/f60 -= x*0.015625; |f18|+f19c<1.0&&w1a4==0 -> sub8; (b1f8&4)&&b44c>0xC8&&c128<0.1 -> dec1; (b1f9&2)&&d800==1 -> timer=0 else if >0 goto LABEL31; timer=0 and !(b1f8&0x10) -> 448E60 unless (b1f8&2)&&(b5a8&1); LABEL31: c128>=0.75&&c1d8 not 0/14 -> w1a4==0&&c128>0.9 -> timer=0; else timer<=0 -> refill 676120=700, if (b1f8&4)&&7C4CCC!=0 -> 676124=175",
        test: "r632kk_449160_hesitation_timer",
    },
    R632KkFn {
        name: "sub_4E8A30",
        ea: 0x004E_8A30,
        size: 651,
        sha256: "85cd3dc51cfe2d5e590f5ba9a566792336923083490272f43e10b04bc41c706c",
        fnv64: 0x4132_43F6_BDB9_8E11,
        semantic: "event queue advance: n=81EB4C; 0 -> 0; a1<81EB5C[0] -> 0; i=1 while i<n && a1>=81EB5C[2i]; 81EB44!=0 -> 54CA40 + 9E7FDC(2)/9E8010/9E8004/9E7FD8/9E7FEC 4 corners per cell over 81EBE0 x 81EBDC grid/9E7FF0/9E7FE0, else call at +109 (rel32 patched per dump -> trampoline calling 544FC0); 81EB58 += a1 - 81EB54[2i]; 81EB54[0]+=i-1; ++81EB50; rotate 81EB5C pair & 81EB60 slot left by i for 81EB48-i; 81EB4C-=i; return 1",
        test: "r632kk_4e8a30_queue_advance",
    },
    R632KkFn {
        name: "sub_5069C0",
        ea: 0x0050_69C0,
        size: 652,
        sha256: "a6b9120cd0190f0aff6a0b765cb0ca85da95f97a56b1826db9aa41534b166e27",
        fnv64: 0x9F78_FF4C_5C6C_6F27,
        semantic: "3x3 integer matrix -> 4 quaternion words: trace=m00+m11+m22; trace>0: s=fast_sqrt(trace+0x10000) via 32-entry bsr tables 5C5DB8/5C5E3C, out3=s>>1, q=0x80000000/s, out0=round(q*(m12-m21)/2^16), out1=round(q*(m20-m02)), out2=round(q*(m01-m10)); trace<=0: pick max diagonal i1 via m11>m00 and m22>m(i1,i1), i2=perm[i1], i3=perm[i2] (perm {1,2,0} at 5BEC50), s=fast_sqrt(m(i1,i1)-m(i2,i2)-m(i3,i3)+0x10000), out[i1]=s>>1, q=..., out3=round(q*(m(i2,i3)-m(i3,i2))), out[i2]/out[i3]=round(q*(m(i1,ij)+m(ij,i1))); emit out[k]>>2 as u16 words",
        test: "r632kk_5069c0_matrix_quat",
    },
    R632KkFn {
        name: "sub_44D7E0",
        ea: 0x0044_D7E0,
        size: 653,
        sha256: "65a6ed6c810993bd19156631093bfb0660a16ab499af9335ca2ab15baa030f84",
        fnv64: 0x7D4E_17BD_A492_597E,
        semantic: "effect trigger: if dword[a1+2316]==0 return; if timer(a1+2348)>0 ++timer; if timer!=0: v7=true; if dword[a1+536]+20 <= 0x31: 473450(...), v7=(472B90()==0); if v7: local=(f2756..2764) x basis(f52..84) + trans(f8..16); timer<=64 -> 527E80 else 528090; if 7C4CD4<=1 && f1404>0.5 -> 527F60(local,f1404); if timer!=0&&w420==0&&f128>=0.5&&|f88|<0.2&&|f96|<0.2 -> timer=0",
        test: "r632kk_44d7e0_effect_trigger",
    },
    R632KkFn {
        name: "sub_429650",
        ea: 0x0042_9650,
        size: 658,
        sha256: "caa0c24f99d25db4a475825dc19dd31f83a1cb754bd48ea064765511aeb097ed",
        fnv64: 0x6D14_5839_C848_6A75,
        semantic: "opponent distance slots: v12=5CEE58[49*a1]; init 4 slots {0,100000}; for i<661A60: p=661A88[i]; skip if ((p[504]&4)&&!(7C4BEC>1&&p!=v12)) || (p[1448]&1) || p[4]==0; d=4293F0(&5CEF24,p+8,4*n); if d<75 insert sorted into 4 slots; store 5CED9C[49*a1]: count=0 then per non-null slot {ptr,dist,dist*dist,i}, ++count; null -> 42E8A0/42ED40 hook",
        test: "r632kk_429650_distance_slots",
    },
    R632KkFn {
        name: "sub_47B5B0",
        ea: 0x0047_B5B0,
        size: 662,
        sha256: "81bb1c800385b9ab13df424548923305df33ce869ce1238dc85f21ed784ed984",
        fnv64: 0x9B78_92ED_906B_DC0A,
        semantic: "hit test: px=821B30-(i32[a1+10]>>16), py=821B34-(i32[a1+12]>>16); !4EC990(a1+0x26) -> 5; rect1 x+156/w+158 y+154/h+160 -> 1; if !(b11&0x20) rect2 x+164/w+166 y+162/h+168 -> 2; ellipse x+132/w+134 y+130/h+136 -> half=w/2, t=clamp(py-y,0,h), a=255-255*t/h, px in [x+half-half*a/255, x+half*a/255+half] -> 3; rect4 x+140/w+142 y+138/h+144 -> 4; else 0 (all fields i32>>16, strict inequalities)",
        test: "r632kk_47b5b0_hit_rects",
    },
    R632KkFn {
        name: "sub_4EA310",
        ea: 0x004E_A310,
        size: 662,
        sha256: "9ba5ac2141fd634d97d9671c1694752e750229432be5a943cd1e2622a9e2a443",
        fnv64: 0xCD9A_17E0_C12F_E575,
        semantic: "8-slot list refresh: 4E4F10(a2,a3); critical section; snapshot 548660(82159C,480 B -> v18[60*i]) and 548660(82656C,16 B -> v25[8]); per i: w25==0xFFFF -> 821898[i]=0, and if i32[rec+4]==i -> rec+4=0; else if rec[4..8]==i: composed flags bit1=rec[8]&1, bit2=rec[59]&1, bit3=(rec[59]>>1)&1, bit4=(i==0), word=rec+10, wide-copy rec+12 and rec+24 strings, 548660(...,+31), 4E4FC0; else 821898[i]=0",
        test: "r632kk_4ea310_slot_refresh",
    },
    R632KkFn {
        name: "sub_4AD830",
        ea: 0x004A_D830,
        size: 668,
        sha256: "9abc5fa3789331a641f1d85d2bf37f0b8b780ad2bdf990d5ddf15cadd91ee93c",
        fnv64: 0x8275_FEC3_E722_B9F3,
        semantic: "menu label: sprintf(a1,\"%s\",530080(a2)); 7C3C10 in {4,5} and word[a3+2*(*a2)] in {625,810} -> 530080 override; 7C4BEC<=1: stricmp opcars (index>=5 -> index-5), car2/cars/circShowRoom -> *a2, owned -> 7C4B40; if v46!=-1 && 472EA0(v46)==0: rank 473030 0..3 -> append \" (AAA)\"/\" (AA)\"/\" (A)\"/\" (B)\"; if stricmp(name,tracks)==0 -> sprintf(a1,\"%s (%d %s)\",530080(...),7C4CEC,530080(...))",
        test: "r632kk_4ad830_label_alias",
    },
    R632KkFn {
        name: "sub_4043A0",
        ea: 0x0040_43A0,
        size: 674,
        sha256: "d0da6d0480f30320a6b1459a1211833bb62b22b73c4adecc7eb1a9eee53ba4a8",
        fnv64: 0x6F02_014E_0610_6AC3,
        semantic: "lane/line pick: v17=a1[477], v16=[v17+8]; count<=1 -> v15=[v16+4]; else find i with [v16+4i+12]==a1; dir=7C4CF0?-1:1; a=dir*4*i; a<0 -> (a+base>=0 ? a+base : 65A9D0+a+base), else a+base>=65A9D0 ? a+base-65A9D0 : a+base; word[v17+2]=(u16)v15, word[v17+4]=3; if 404360(a1,a2)==0 return 0; if 7C4CF0!=(a1[362]&0x200) 4E9D20(); d=|4E9D20(a1[52],a1[82])|; return d>175&&d<270&&7-q68<=a1[369]&&q72+6>=a1[369] for q=64F1A4+84*a1[62]",
        test: "r632kk_4043a0_lane_pick",
    },
];

pub const R632KK_TOTAL_BYTES: u32 = 7870;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() ranges-mapped reads only; order = R632KK_DUMPS)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R632KkObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

#[derive(Clone, Copy, Debug)]
pub struct R632KkObs64 {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u64; 7],
}

pub const R632KK_U32_OBS: &[R632KkObs] = &[
    R632KkObs {
        label: "7C4B80",
        ea: 0x007C4B80,
        vals: [1; 7],
    },
    R632KkObs {
        label: "5946A6",
        ea: 0x005946A6,
        vals: [0x41A00000; 7],
    },
    R632KkObs {
        label: "68C2F8",
        ea: 0x0068C2F8,
        vals: [0; 7],
    },
    R632KkObs {
        label: "68C2FC",
        ea: 0x0068C2FC,
        vals: [0; 7],
    },
    R632KkObs {
        label: "82650C",
        ea: 0x0082650C,
        vals: [1; 7],
    },
    R632KkObs {
        label: "826566",
        ea: 0x00826566,
        vals: [0x10000; 7],
    },
    R632KkObs {
        label: "8215B3",
        ea: 0x008215B3,
        vals: [0; 7],
    },
    R632KkObs {
        label: "593135",
        ea: 0x00593135,
        vals: [0x3C800000; 7],
    },
    R632KkObs {
        label: "676120",
        ea: 0x00676120,
        vals: [0x2bc, 0x2bc, 0x2bc, 0x2bc, 0x2bc, 0, 0x2bc],
    },
    R632KkObs {
        label: "676124",
        ea: 0x00676124,
        vals: [0xaf, 0xaf, 0xaf, 0xaf, 0xaf, 0, 0xaf],
    },
    R632KkObs {
        label: "7C4CCC",
        ea: 0x007C4CCC,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EB4C",
        ea: 0x0081EB4C,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EB44",
        ea: 0x0081EB44,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EB58",
        ea: 0x0081EB58,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EB54",
        ea: 0x0081EB54,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EB50",
        ea: 0x0081EB50,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EB48",
        ea: 0x0081EB48,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EB5C",
        ea: 0x0081EB5C,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EB60",
        ea: 0x0081EB60,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EB40",
        ea: 0x0081EB40,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EBE0",
        ea: 0x0081EBE0,
        vals: [0; 7],
    },
    R632KkObs {
        label: "81EBDC",
        ea: 0x0081EBDC,
        vals: [0; 7],
    },
    R632KkObs {
        label: "821524",
        ea: 0x00821524,
        vals: [0; 7],
    },
    R632KkObs {
        label: "5BEC50",
        ea: 0x005BEC50,
        vals: [1; 7],
    },
    R632KkObs {
        label: "5BEC54",
        ea: 0x005BEC54,
        vals: [2; 7],
    },
    R632KkObs {
        label: "5BEC58",
        ea: 0x005BEC58,
        vals: [0; 7],
    },
    R632KkObs {
        label: "7C4CD4",
        ea: 0x007C4CD4,
        vals: [0; 7],
    },
    R632KkObs {
        label: "661A60",
        ea: 0x00661A60,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R632KkObs {
        label: "661A88",
        ea: 0x00661A88,
        vals: [
            0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98,
        ],
    },
    R632KkObs {
        label: "5CEE58",
        ea: 0x005CEE58,
        vals: [
            0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98,
        ],
    },
    R632KkObs {
        label: "5CED9C",
        ea: 0x005CED9C,
        vals: [4, 4, 4, 3, 3, 0, 4],
    },
    R632KkObs {
        label: "821B30",
        ea: 0x00821B30,
        vals: [0x16d, 0x16d, 0x16d, 0x16d, 0x16d, 0x167, 0x38],
    },
    R632KkObs {
        label: "821B34",
        ea: 0x00821B34,
        vals: [0x1cc, 0x1cc, 0x1cc, 0x1cc, 0x1cc, 0xca, 0x67],
    },
    R632KkObs {
        label: "821898",
        ea: 0x00821898,
        vals: [0; 7],
    },
    R632KkObs {
        label: "8218B4",
        ea: 0x008218B4,
        vals: [0; 7],
    },
    R632KkObs {
        label: "82159C",
        ea: 0x0082159C,
        vals: [0; 7],
    },
    R632KkObs {
        label: "82656C",
        ea: 0x0082656C,
        vals: [0; 7],
    },
    R632KkObs {
        label: "7C3C10",
        ea: 0x007C3C10,
        vals: [0; 7],
    },
    R632KkObs {
        label: "7C4BEC",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R632KkObs {
        label: "7C4CEC",
        ea: 0x007C4CEC,
        vals: [2; 7],
    },
    R632KkObs {
        label: "7C4B40",
        ea: 0x007C4B40,
        vals: [0xA; 7],
    },
    R632KkObs {
        label: "7C4CF0",
        ea: 0x007C4CF0,
        vals: [0; 7],
    },
    R632KkObs {
        label: "65A9D0",
        ea: 0x0065A9D0,
        vals: [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F],
    },
    R632KkObs {
        label: "64F1A4",
        ea: 0x0064F1A4,
        vals: [
            0x5C3702C, 0x32A702C, 0x335702C, 0x32C702C, 0x32A702C, 0, 0x322702C,
        ],
    },
    R632KkObs {
        label: "59836D",
        ea: 0x0059836D,
        vals: [0x6163706F; 7],
    },
    R632KkObs {
        label: "598374",
        ea: 0x00598374,
        vals: [0x32726163; 7],
    },
    R632KkObs {
        label: "598379",
        ea: 0x00598379,
        vals: [0x73726163; 7],
    },
    R632KkObs {
        label: "59837E",
        ea: 0x0059837E,
        vals: [0x63726963; 7],
    },
    R632KkObs {
        label: "59838B",
        ea: 0x0059838B,
        vals: [0x656E776F; 7],
    },
    R632KkObs {
        label: "598391",
        ea: 0x00598391,
        vals: [0x41412820; 7],
    },
    R632KkObs {
        label: "598398",
        ea: 0x00598398,
        vals: [0x41412820; 7],
    },
    R632KkObs {
        label: "59839E",
        ea: 0x0059839E,
        vals: [0x29412820; 7],
    },
    R632KkObs {
        label: "5983A3",
        ea: 0x005983A3,
        vals: [0x29422820; 7],
    },
    R632KkObs {
        label: "5983A8",
        ea: 0x005983A8,
        vals: [0x63617274; 7],
    },
];

pub const R632KK_U64_OBS: &[R632KkObs64] = &[
    R632KkObs64 {
        label: "59339D",
        ea: 0x0059339D,
        vals: [0x3FE0000000000000; 7],
    },
    R632KkObs64 {
        label: "5933A5",
        ea: 0x005933A5,
        vals: [0x3FC999999999999A; 7],
    },
];

// ---------------------------------------------------------------------------
// sub_45A7E0 -- view transform and extent clip
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R632Kk45F32 {
    pub label: &'static str,
    pub ea: u32,
    pub bits: u32,
}

pub const R632KK_45A7E0_VIEW_F32: [R632Kk45F32; 18] = [
    R632Kk45F32 {
        label: "6813C4",
        ea: 0x006813C4,
        bits: 0,
    },
    R632Kk45F32 {
        label: "6813C8",
        ea: 0x006813C8,
        bits: 0,
    },
    R632Kk45F32 {
        label: "6813CC",
        ea: 0x006813CC,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681418",
        ea: 0x00681418,
        bits: 0,
    },
    R632Kk45F32 {
        label: "68141C",
        ea: 0x0068141C,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681420",
        ea: 0x00681420,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681424",
        ea: 0x00681424,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681428",
        ea: 0x00681428,
        bits: 0,
    },
    R632Kk45F32 {
        label: "68142C",
        ea: 0x0068142C,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681430",
        ea: 0x00681430,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681434",
        ea: 0x00681434,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681438",
        ea: 0x00681438,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681448",
        ea: 0x00681448,
        bits: 0,
    },
    R632Kk45F32 {
        label: "68144C",
        ea: 0x0068144C,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681450",
        ea: 0x00681450,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681460",
        ea: 0x00681460,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681464",
        ea: 0x00681464,
        bits: 0,
    },
    R632Kk45F32 {
        label: "681468",
        ea: 0x00681468,
        bits: 0,
    },
];

/// `m[r]` is ordered (a3, a4, a5) for row r; x87 fild/fmul/fadd is f64 intermediate.
pub fn r632kk_45a7e0_project(
    m: &[[f32; 3]; 3],
    off: &[f32; 3],
    a3: i32,
    a4: i32,
    a5: i32,
) -> [f32; 3] {
    let v = [a3 as f64, a4 as f64, a5 as f64];
    let mut out = [0f32; 3];
    for r in 0..3 {
        let s =
            m[r][0] as f64 * v[0] + m[r][1] as f64 * v[1] + m[r][2] as f64 * v[2] - off[r] as f64;
        out[r] = s as f32;
    }
    out
}

/// `lim = [a2+0x90, a2+0x94, a2+0x98]` (x, y, z half extents); strict outside rejects.
pub fn r632kk_45a7e0_clip(out: [f32; 3], lim: [f32; 3]) -> bool {
    out[0] <= lim[0]
        && -lim[0] <= out[0]
        && out[1] <= lim[1]
        && -lim[1] <= out[1]
        && out[2] <= lim[2]
        && -lim[2] <= out[2]
}

/// Accepted-branch world position: a1[13+r], a1[16+r], a1[19+r] columns scaled by
/// a1[36..38], plus base a1[2+r]; all products accumulate in f64 before f32 store.
pub fn r632kk_45a7e0_world(a1: &[f32], a3: i32, a4: i32, a5: i32) -> [f32; 3] {
    let v3 = a3 as f64;
    let v4 = a4 as f64;
    let v5 = a5 as f64;
    let mut out = [0f32; 3];
    for r in 0..3 {
        let s = a1[13 + r] as f64 * a1[36] as f64 * v4
            + a1[2 + r] as f64
            + a1[16 + r] as f64 * a1[37] as f64 * v3
            + a1[19 + r] as f64 * a1[38] as f64 * v5;
        out[r] = s as f32;
    }
    out
}

// ---------------------------------------------------------------------------
// sub_476EF0 -- event row list
// ---------------------------------------------------------------------------

pub const R632KK_476EF0_LIST_BYTES: usize = 0x320;
pub const R632KK_476EF0_ENTRY_BYTES: usize = 4;
pub const R632KK_476EF0_ENTRIES: usize = R632KK_476EF0_LIST_BYTES / R632KK_476EF0_ENTRY_BYTES;
pub const R632KK_476EF0_SHOW_KIND: i32 = 32;
pub const R632KK_476EF0_SHOW_IDS: [i32; 3] = [18, 2, 42];
pub const R632KK_476EF0_HIDE_IDS: [i32; 4] = [41, 42, 39, 24];
pub const R632KK_476EF0_VARIANTS: i32 = 4;
pub const R632KK_476EF0_SCORE_SCALE_BITS: u32 = 0x41A00000;

pub fn r632kk_476ef0_show_id(id: i32) -> bool {
    R632KK_476EF0_SHOW_IDS.contains(&id)
}

pub fn r632kk_476ef0_hide_id(id: i32) -> bool {
    R632KK_476EF0_HIDE_IDS.contains(&id)
}

/// `v13_is_minus1` selects the 451A70 path; otherwise the single v13 comparison
/// (passed as `single_hit`) decides.  The kind==32 branch wins over blocked/dd.
pub fn r632kk_476ef0_selected(
    v13_is_minus1: bool,
    single_hit: bool,
    kind: i32,
    id: i32,
    blocked: bool,
    dd: bool,
) -> bool {
    if !v13_is_minus1 {
        return single_hit;
    }
    if kind == R632KK_476EF0_SHOW_KIND {
        return r632kk_476ef0_show_id(id);
    }
    if r632kk_476ef0_hide_id(id) {
        return false;
    }
    if blocked {
        return false;
    }
    dd
}

/// (v13_is_minus1, single_hit, kind, id, blocked, dd, want)
pub const R632KK_476EF0_GATE_CASES: &[(bool, bool, i32, i32, bool, bool, bool)] = &[
    (false, true, 1, 0, false, false, true),
    (false, false, 1, 0, false, true, false),
    (true, false, 32, 18, false, false, true),
    (true, false, 32, 2, false, false, true),
    (true, false, 32, 42, true, false, true),
    (true, false, 32, 41, false, true, false),
    (true, false, 1, 41, false, true, false),
    (true, false, 2, 24, false, true, false),
    (true, false, 1, 7, true, true, false),
    (true, false, 1, 7, false, true, true),
    (true, false, 0, 7, false, false, false),
    (true, false, 2, 18, false, true, true),
];

pub fn r632kk_476ef0_variant_count(four: bool) -> i32 {
    if four {
        R632KK_476EF0_VARIANTS
    } else {
        1
    }
}

/// Keeps the row when neither hide rule fires: `j>0 && kind in {1,2} && v14==1`
/// or `a1[6]==2 && score_low_byte(as i8) > a2+1`.
pub fn r632kk_476ef0_keep(
    j: i32,
    kind: i32,
    v14: i32,
    a1_6: i32,
    score_low_byte: i8,
    a2: i32,
) -> bool {
    let hide_first = j > 0 && (kind == 1 || kind == 2) && v14 == 1;
    let rank_cut = a1_6 == 2 && (score_low_byte as i32) > a2 + 1;
    !(hide_first || rank_cut)
}

/// (j, kind, v14, a1_6, score_low_byte, a2, want_keep)
pub const R632KK_476EF0_KEEP_CASES: &[(i32, i32, i32, i32, i8, i32, bool)] = &[
    (0, 1, 1, 0, 0, 0, true),
    (1, 1, 1, 0, 0, 0, false),
    (1, 0, 1, 0, 0, 0, true),
    (1, 2, 0, 0, 0, 0, true),
    (1, 2, 2, 0, 0, 0, true),
    (0, 1, 0, 2, 2, 0, false),
    (0, 1, 0, 2, 1, 0, true),
    (0, 1, 0, 2, 2, 1, true),
    (0, 1, 0, 0, 127, 0, true),
    (0, 1, 0, 2, -1, 0, true),
    (0, 0, 0, 2, 5, 0, false),
    (1, 1, 1, 2, 5, 0, false),
    (2, 0, 1, 0, 0, 0, true),
];

// ---------------------------------------------------------------------------
// sub_4EB870 -- menu rows over hi16(826566)
// ---------------------------------------------------------------------------

pub const R632KK_4EB870_ROW_FIRST: i32 = 15;
pub const R632KK_4EB870_ROW_SECOND: i32 = 23;
pub const R632KK_4EB870_SENTINEL: u16 = 0xFFFF;
pub const R632KK_4EB870_PLAYER_BYTES: usize = 60;
pub const R632KK_4EB870_ALT_MODE: u32 = 2;

pub fn r632kk_4eb870_count(word: u32) -> i32 {
    ((word >> 16) as u16 as i16) as i32
}

pub fn r632kk_4eb870_row(i: i32, base: i32) -> i32 {
    i + base
}

pub fn r632kk_4eb870_sentinel(entry: u16) -> bool {
    entry == R632KK_4EB870_SENTINEL
}

pub const R632KK_4EB870_COUNT_CASES: &[(u32, i32)] =
    &[(0x10000, 1), (0, 0), (0x00030000, 3), (0xFFFF0000, -1)];

pub const R632KK_4EB870_ROW_CASES: &[(i32, i32, i32)] =
    &[(0, 15, 15), (1, 15, 16), (0, 23, 23), (2, 23, 25)];

// ---------------------------------------------------------------------------
// sub_449160 -- AI hesitation timer
// ---------------------------------------------------------------------------

pub const R632KK_449160_DAMP_BITS: u32 = 0x3C80_0000;
pub const R632KK_449160_GATE_01: f32 = 0.1;
pub const R632KK_449160_GATE_05: f32 = 0.5;
pub const R632KK_449160_GATE_50: f32 = 5.0;
pub const R632KK_449160_GATE_075: f32 = 0.75;
pub const R632KK_449160_GATE_09: f32 = 0.9;
pub const R632KK_449160_REFILL_DEFAULT: i32 = 0x2BC;
pub const R632KK_449160_REFILL_FAST: i32 = 0xAF;
pub const R632KK_449160_STALE_COUNT: u8 = 0xC8;
pub const R632KK_449160_LOW5_SKIP: u8 = 0x0E;

pub struct R632Kk449Dec {
    pub c128: f32,
    pub c220: f32,
    pub w420_zero: bool,
    pub c312_zero: bool,
    pub v1_low5: u8,
    pub b504: u8,
    pub b1100: u8,
    pub f24: f32,
    pub f412: f32,
    pub want: i32,
}

/// Total decrement applied to a1+2304 while it starts > 0.
pub fn r632kk_449160_dec(c: &R632Kk449Dec) -> i32 {
    let mut d = 0;
    if c.c128 < R632KK_449160_GATE_01 || c.b504 & 4 == 0 {
        d -= 1;
    }
    let low5 = c.v1_low5 & 0x1F;
    if c.c312_zero || low5 == 0 || low5 == R632KK_449160_LOW5_SKIP {
        d -= 2;
    }
    if (c.f24.abs() + c.f412) < 1.0 && c.w420_zero {
        d -= 8;
    }
    if c.b504 & 4 != 0 && c.b1100 > R632KK_449160_STALE_COUNT && c.c128 < R632KK_449160_GATE_01 {
        d -= 1;
    }
    d
}

pub const R632KK_449160_DEC_CASES: &[R632Kk449Dec] = &[
    R632Kk449Dec {
        c128: 0.5,
        c220: 1.0,
        w420_zero: true,
        c312_zero: false,
        v1_low5: 1,
        b504: 4,
        b1100: 0,
        f24: 0.0,
        f412: 0.0,
        want: -8,
    },
    R632Kk449Dec {
        c128: 0.05,
        c220: 1.0,
        w420_zero: true,
        c312_zero: false,
        v1_low5: 1,
        b504: 0,
        b1100: 0,
        f24: 2.0,
        f412: 0.0,
        want: -1,
    },
    R632Kk449Dec {
        c128: 0.05,
        c220: 1.0,
        w420_zero: false,
        c312_zero: true,
        v1_low5: 1,
        b504: 4,
        b1100: 0,
        f24: 2.0,
        f412: 0.0,
        want: -3,
    },
    R632Kk449Dec {
        c128: 0.5,
        c220: 1.0,
        w420_zero: false,
        c312_zero: false,
        v1_low5: 0,
        b504: 4,
        b1100: 0,
        f24: 2.0,
        f412: 0.0,
        want: -2,
    },
    R632Kk449Dec {
        c128: 0.5,
        c220: 1.0,
        w420_zero: false,
        c312_zero: false,
        v1_low5: 0x0E,
        b504: 4,
        b1100: 0,
        f24: 2.0,
        f412: 0.0,
        want: -2,
    },
    R632Kk449Dec {
        c128: 0.05,
        c220: 1.0,
        w420_zero: false,
        c312_zero: false,
        v1_low5: 1,
        b504: 4,
        b1100: 201,
        f24: 2.0,
        f412: 0.0,
        want: -2,
    },
    R632Kk449Dec {
        c128: 0.2,
        c220: 1.0,
        w420_zero: true,
        c312_zero: false,
        v1_low5: 1,
        b504: 4,
        b1100: 201,
        f24: 0.25,
        f412: 0.25,
        want: -8,
    },
    R632Kk449Dec {
        c128: 0.2,
        c220: 1.0,
        w420_zero: false,
        c312_zero: false,
        v1_low5: 1,
        b504: 4,
        b1100: 201,
        f24: 0.75,
        f412: 0.5,
        want: 0,
    },
    R632Kk449Dec {
        c128: 0.2,
        c220: 1.0,
        w420_zero: false,
        c312_zero: false,
        v1_low5: 1,
        b504: 4,
        b1100: 201,
        f24: 0.0,
        f412: 0.0,
        want: 0,
    },
    R632Kk449Dec {
        c128: 0.2,
        c220: 1.0,
        w420_zero: true,
        c312_zero: false,
        v1_low5: 1,
        b504: 4,
        b1100: 201,
        f24: 0.0,
        f412: 0.0,
        want: -8,
    },
];

/// `c220 < 5.0 && w420 == 0 && c128 < 0.5` -> subtract 0.015625 fraction.
pub fn r632kk_449160_damp(c220: f32, w420_zero: bool, c128: f32, v: f32) -> f32 {
    if c220 < R632KK_449160_GATE_50 && w420_zero && c128 < R632KK_449160_GATE_05 {
        let k = f32::from_bits(R632KK_449160_DAMP_BITS) as f64;
        (v as f64 - v as f64 * k) as f32
    } else {
        v
    }
}

/// (c220, w420_zero, c128, v, want)
pub const R632KK_449160_DAMP_CASES: &[(f32, bool, f32, f32, f32)] = &[
    (1.0, true, 0.4, 32.0, 31.5),
    (4.0, true, 0.4, 32.0, 31.5),
    (5.0, true, 0.4, 32.0, 32.0),
    (1.0, false, 0.4, 32.0, 32.0),
    (1.0, true, 0.5, 32.0, 32.0),
    (1.0, true, 0.49, 4.0, 3.9375),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Kk449Out {
    pub timer: i32,
    pub call_448e60: bool,
}

pub struct R632Kk449Tail {
    pub entered: bool,
    pub timer_in: i32,
    pub c128: f32,
    pub c472: u32,
    pub w420_zero: bool,
    pub b504: u8,
    pub b505: u8,
    pub d2048: u32,
    pub b1448: u8,
    pub d7c4ccc: u32,
    pub want_timer: i32,
    pub want_call: bool,
}

/// Replays the tail of the `a1+2304 > 0` block (forced zero / LABEL_31 / refill)
/// as well as the direct LABEL_31 entry when the timer was <= 0 at entry.
pub fn r632kk_449160_tail(c: &R632Kk449Tail) -> R632Kk449Out {
    let mut timer = c.timer_in;
    if c.entered {
        if c.b505 & 2 != 0 && c.d2048 == 1 {
            timer = 0;
        } else if timer > 0 {
            if c.c128 >= R632KK_449160_GATE_075 && c.c472 != 0 && c.c472 != 14 {
                if c.w420_zero && c.c128 > R632KK_449160_GATE_09 {
                    timer = 0;
                }
                return R632Kk449Out {
                    timer,
                    call_448e60: false,
                };
            }
            // LABEL_31 else-branch: timer > 0, nothing to refill
            return R632Kk449Out {
                timer,
                call_448e60: false,
            };
        }
        timer = 0;
        if c.b504 & 0x10 == 0 {
            let call = if c.b504 & 2 == 0 {
                true
            } else {
                c.b1448 & 1 == 0
            };
            return R632Kk449Out {
                timer,
                call_448e60: call,
            };
        }
    }
    if c.c128 >= R632KK_449160_GATE_075 && c.c472 != 0 && c.c472 != 14 {
        if c.w420_zero && c.c128 > R632KK_449160_GATE_09 {
            timer = 0;
        }
        return R632Kk449Out {
            timer,
            call_448e60: false,
        };
    }
    if timer <= 0 {
        timer = R632KK_449160_REFILL_DEFAULT;
        if c.b504 & 4 != 0 && c.d7c4ccc != 0 {
            timer = R632KK_449160_REFILL_FAST;
        }
    }
    R632Kk449Out {
        timer,
        call_448e60: false,
    }
}

pub const R632KK_449160_TAIL_CASES: &[R632Kk449Tail] = &[
    R632Kk449Tail {
        entered: true,
        timer_in: 10,
        c128: 0.05,
        c472: 0,
        w420_zero: false,
        b504: 0,
        b505: 0,
        d2048: 0,
        b1448: 0,
        d7c4ccc: 0,
        want_timer: 10,
        want_call: false,
    },
    R632Kk449Tail {
        entered: true,
        timer_in: 0,
        c128: 0.05,
        c472: 0,
        w420_zero: false,
        b504: 0,
        b505: 0,
        d2048: 0,
        b1448: 0,
        d7c4ccc: 0,
        want_timer: 0,
        want_call: true,
    },
    R632Kk449Tail {
        entered: true,
        timer_in: 0,
        c128: 0.05,
        c472: 0,
        w420_zero: false,
        b504: 2,
        b505: 0,
        d2048: 0,
        b1448: 1,
        d7c4ccc: 0,
        want_timer: 0,
        want_call: false,
    },
    R632Kk449Tail {
        entered: true,
        timer_in: 0,
        c128: 0.05,
        c472: 0,
        w420_zero: false,
        b504: 2,
        b505: 0,
        d2048: 0,
        b1448: 0,
        d7c4ccc: 0,
        want_timer: 0,
        want_call: true,
    },
    R632Kk449Tail {
        entered: false,
        timer_in: 0,
        c128: 0.05,
        c472: 0,
        w420_zero: false,
        b504: 4,
        b505: 0,
        d2048: 0,
        b1448: 0,
        d7c4ccc: 1,
        want_timer: 175,
        want_call: false,
    },
    R632Kk449Tail {
        entered: false,
        timer_in: 0,
        c128: 0.05,
        c472: 0,
        w420_zero: false,
        b504: 0,
        b505: 0,
        d2048: 0,
        b1448: 0,
        d7c4ccc: 1,
        want_timer: 700,
        want_call: false,
    },
    R632Kk449Tail {
        entered: false,
        timer_in: 0,
        c128: 0.8,
        c472: 5,
        w420_zero: false,
        b504: 0,
        b505: 0,
        d2048: 0,
        b1448: 0,
        d7c4ccc: 0,
        want_timer: 0,
        want_call: false,
    },
    R632Kk449Tail {
        entered: true,
        timer_in: 5,
        c128: 0.95,
        c472: 5,
        w420_zero: true,
        b504: 0,
        b505: 0,
        d2048: 0,
        b1448: 0,
        d7c4ccc: 0,
        want_timer: 0,
        want_call: false,
    },
    R632Kk449Tail {
        entered: true,
        timer_in: 5,
        c128: 0.8,
        c472: 5,
        w420_zero: true,
        b504: 0,
        b505: 0,
        d2048: 0,
        b1448: 0,
        d7c4ccc: 0,
        want_timer: 5,
        want_call: false,
    },
    R632Kk449Tail {
        entered: true,
        timer_in: 5,
        c128: 0.8,
        c472: 0,
        w420_zero: true,
        b504: 0,
        b505: 0,
        d2048: 0,
        b1448: 0,
        d7c4ccc: 0,
        want_timer: 5,
        want_call: false,
    },
    R632Kk449Tail {
        entered: true,
        timer_in: 1,
        c128: 0.05,
        c472: 0,
        w420_zero: false,
        b504: 0x10,
        b505: 2,
        d2048: 1,
        b1448: 0,
        d7c4ccc: 0,
        want_timer: 700,
        want_call: false,
    },
    R632Kk449Tail {
        entered: true,
        timer_in: 3,
        c128: 0.05,
        c472: 0,
        w420_zero: false,
        b504: 4,
        b505: 2,
        d2048: 1,
        b1448: 0,
        d7c4ccc: 0,
        want_timer: 0,
        want_call: true,
    },
    R632Kk449Tail {
        entered: false,
        timer_in: -3,
        c128: 0.5,
        c472: 0,
        w420_zero: true,
        b504: 0,
        b505: 0,
        d2048: 0,
        b1448: 0,
        d7c4ccc: 0,
        want_timer: 700,
        want_call: false,
    },
];

// ---------------------------------------------------------------------------
// sub_4E8A30 -- event queue advance
// ---------------------------------------------------------------------------

pub const R632KK_4E8A30_QUEUE_COUNT_EA: u32 = 0x0081EB4C;

/// i = first index in 1..n with a1 < time[i] (or n); None when n==0 or a1<time[0].
pub fn r632kk_4e8a30_index(n: u32, times: &[u32], a1: u32) -> Option<u32> {
    if n == 0 || a1 < times[0] {
        return None;
    }
    let mut i = 1u32;
    while i < n && a1 >= times[i as usize] {
        i += 1;
    }
    Some(i)
}

pub fn r632kk_4e8a30_elapsed(a1: u32, bonus_i: u32) -> u32 {
    a1.wrapping_sub(bonus_i)
}

pub fn r632kk_4e8a30_remaining(n: u32, i: u32) -> u32 {
    n - i
}

pub fn r632kk_4e8a30_bonus0_add(bonus0: u32, i: u32) -> u32 {
    bonus0.wrapping_add(i - 1)
}

/// (n, a1, want_opt_i) for times = [10, 20, 30, 40]
pub const R632KK_4E8A30_INDEX_CASES: &[(u32, u32, Option<u32>)] = &[
    (0, 0, None),
    (1, 9, None),
    (1, 10, Some(1)),
    (4, 10, Some(1)),
    (4, 19, Some(1)),
    (4, 20, Some(2)),
    (4, 35, Some(3)),
    (4, 40, Some(4)),
    (4, 100000, Some(4)),
    (2, 25, Some(2)),
];

// ---------------------------------------------------------------------------
// sub_5069C0 -- 3x3 integer matrix -> quaternion words
// ---------------------------------------------------------------------------

/// dword_5C5DB8[0..32]: linear coefficients (updated by the bsr exponent index).
pub const R632KK_5069C0_SQRT_MUL: [u32; 32] = [
    0x6a09e6, 0x4afb0d, 0x3504f3, 0x257d86, 0x1a827a, 0x12bec3, 0x0d413d, 0x095f62, 0x06a09e,
    0x04afb1, 0x03504f, 0x0257d8, 0x01a828, 0x012bec, 0x00d414, 0x0095f6, 0x006a0a, 0x004afb,
    0x003505, 0x00257e, 0x001a82, 0x0012bf, 0x000d41, 0x00095f, 0x0006a1, 0x0004b0, 0x000350,
    0x000258, 0x0001a8, 0x00012c, 0x0000d4, 0x000096,
];

/// dword_5C5E3C[0..32]: additive coefficients indexed by bsr(x).
pub const R632KK_5069C0_SQRT_ADD: [u32; 32] = [
    0x98, 0xd7, 0x130, 0x1ae, 0x260, 0x35c, 0x4c1, 0x6b9, 0x981, 0xd71, 0x1303, 0x1ae3, 0x2606,
    0x35c5, 0x4c0b, 0x6b8b, 0x9816, 0xd715, 0x1302c, 0x1ae2a, 0x26058, 0x35c54, 0x4c0b0, 0x6b8a8,
    0x98161, 0xd7151, 0x1302c2, 0x1ae2a2, 0x260583, 0x35c544, 0x4c0b06, 0x6b8a88,
];

/// 5BEC50..5BEC58 = [1, 2, 0] (dumped through R632KK_U32_OBS 5BEC50/54/58).
pub const R632KK_5069C0_PERM: [usize; 3] = [1, 2, 0];

/// bsr(x) -> add[k] + ((mul[k] * x) >> 16); x==0 stays 0.
pub fn r632kk_5069c0_scale(x: u32) -> u32 {
    if x == 0 {
        return 0;
    }
    let k = 31 - x.leading_zeros();
    let lin = ((R632KK_5069C0_SQRT_MUL[k as usize] as u64 * x as u64) >> 16) as u32;
    R632KK_5069C0_SQRT_ADD[k as usize].wrapping_add(lin)
}

pub fn r632kk_5069c0_recip(scale: u32) -> u32 {
    if scale == 0 {
        0
    } else {
        0x8000_0000u32 / scale
    }
}

/// imul + (hi<<16) + (lo>>16) + CF: `(q * v + 0x8000) >> 16` (signed q,v).
pub fn r632kk_5069c0_mul_round(q: u32, v: i32) -> i32 {
    let prod = (q as i32 as i64).wrapping_mul(v as i64);
    (prod.wrapping_add(0x8000) >> 16) as i32
}

pub fn r632kk_5069c0_quat(m: &[i32; 9]) -> [u16; 4] {
    let trace = m[0].wrapping_add(m[4]).wrapping_add(m[8]);
    let mut out = [0i32; 4];
    if trace > 0 {
        let s = r632kk_5069c0_scale((trace as u32).wrapping_add(0x10000));
        out[3] = (s >> 1) as i32;
        let q = r632kk_5069c0_recip(s);
        out[0] = r632kk_5069c0_mul_round(q, m[5].wrapping_sub(m[7]));
        out[1] = r632kk_5069c0_mul_round(q, m[6].wrapping_sub(m[2]));
        out[2] = r632kk_5069c0_mul_round(q, m[1].wrapping_sub(m[3]));
    } else {
        let mut i1 = if m[4] > m[0] { 1 } else { 0 };
        if m[8] > m[4 * i1] {
            i1 = 2;
        }
        let i2 = R632KK_5069C0_PERM[i1];
        let i3 = R632KK_5069C0_PERM[i2];
        let v = (m[4 * i1] as i64 - m[4 * i2] as i64 - m[4 * i3] as i64 + 0x10000) as u32;
        let s = r632kk_5069c0_scale(v);
        out[i1] = (s >> 1) as i32;
        let q = r632kk_5069c0_recip(s);
        out[3] = r632kk_5069c0_mul_round(q, m[3 * i2 + i3].wrapping_sub(m[3 * i3 + i2]));
        out[i2] = r632kk_5069c0_mul_round(q, m[3 * i1 + i2].wrapping_add(m[3 * i2 + i1]));
        out[i3] = r632kk_5069c0_mul_round(q, m[3 * i1 + i3].wrapping_add(m[3 * i3 + i1]));
    }
    [
        (out[0] >> 2) as u16,
        (out[1] >> 2) as u16,
        (out[2] >> 2) as u16,
        (out[3] >> 2) as u16,
    ]
}

/// (x, want_scale) computed with the observed tables.
pub const R632KK_5069C0_SCALE_CASES: &[(u32, u32)] = &[
    (0, 0),
    (1, 0x102),
    (2, 0x16C),
    (0xFFFF, 0x10180),
    (0x10000, 0x10220),
    (0x30000, 0x1B806),
    (0x40000, 0x20440),
    (0x7FFFFFFF, 0xB60B05),
    (0x12345678, 0x442C32),
];

pub struct R632KkQuatCase {
    pub m: [i32; 9],
    pub want: [u16; 4],
}

const fn r632kk_q(x: i32) -> i32 {
    x * 0x10000
}

pub const R632KK_5069C0_QUAT_CASES: &[R632KkQuatCase] = &[
    R632KkQuatCase {
        m: [r632kk_q(1), 0, 0, 0, r632kk_q(1), 0, 0, 0, r632kk_q(1)],
        want: [0, 0, 0, 0x4088],
    },
    R632KkQuatCase {
        m: [0, r632kk_q(-1), 0, r632kk_q(1), 0, 0, 0, 0, r632kk_q(1)],
        want: [0, 0, 0xD31E, 0x2DA1],
    },
    R632KkQuatCase {
        m: [r632kk_q(-1), 0, 0, 0, r632kk_q(1), 0, 0, 0, r632kk_q(-1)],
        want: [0, 0x4088, 0, 0],
    },
    R632KkQuatCase {
        m: [r632kk_q(1), 0, 0, 0, r632kk_q(-1), 0, 0, 0, r632kk_q(-1)],
        want: [0x4088, 0, 0, 0],
    },
    R632KkQuatCase {
        m: [0, 0, r632kk_q(1), 0, 0, 0, r632kk_q(-1), 0, 0],
        want: [0x2044, 0, 0, 0],
    },
    R632KkQuatCase {
        m: [r632kk_q(2), 0, 0, 0, r632kk_q(1), 0, 0, 0, 0x8000],
        want: [0, 0, 0, 0x43D8],
    },
];

// ---------------------------------------------------------------------------
// sub_44D7E0 -- effect trigger
// ---------------------------------------------------------------------------

pub const R632KK_44D7E0_OFF_ENABLE: u32 = 0x90C;
pub const R632KK_44D7E0_OFF_TIMER: u32 = 0x92C;
pub const R632KK_44D7E0_OFF_SCALAR: u32 = 0x57C;
pub const R632KK_44D7E0_LOD_MAX: i32 = 0x40;
pub const R632KK_44D7E0_GATE_MAX: u32 = 1;
pub const R632KK_44D7E0_SPARK_EPS: f64 = 0.5;
pub const R632KK_44D7E0_CLEAR_EPS: f64 = 0.2;

pub fn r632kk_44d7e0_world(m: &[f32; 9], pos: &[f32; 3], trans: &[f32; 3]) -> [f32; 3] {
    let mut out = [0f32; 3];
    for r in 0..3 {
        let s = pos[0] as f64 * m[r] as f64
            + pos[1] as f64 * m[3 + r] as f64
            + pos[2] as f64 * m[6 + r] as f64
            + trans[r] as f64;
        out[r] = s as f32;
    }
    out
}

pub fn r632kk_44d7e0_low_lod(timer: i32) -> bool {
    timer <= R632KK_44D7E0_LOD_MAX
}

pub fn r632kk_44d7e0_spark(gate: u32, scalar: f32) -> bool {
    gate <= R632KK_44D7E0_GATE_MAX && scalar as f64 > R632KK_44D7E0_SPARK_EPS
}

pub fn r632kk_44d7e0_clear(timer: i32, w420_zero: bool, speed: f32, f88: f32, f96: f32) -> bool {
    timer != 0
        && w420_zero
        && speed >= 0.5
        && (f88 as f64).abs() < R632KK_44D7E0_CLEAR_EPS
        && (f96 as f64).abs() < R632KK_44D7E0_CLEAR_EPS
}

pub const R632KK_44D7E0_WORLD_CASES: [([f32; 9], [f32; 3], [f32; 3], [f32; 3]); 2] = [
    (
        [2.0, 0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 8.0],
        [1.0, 2.0, 3.0],
        [10.0, 20.0, 30.0],
        [12.0, 28.0, 54.0],
    ),
    (
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        [0.5, -1.0, 2.0],
        [3.0, 4.0, 5.0],
        [3.5, 3.0, 7.0],
    ),
];

pub const R632KK_44D7E0_LOD_CASES: &[(i32, bool)] =
    &[(0, true), (64, true), (65, false), (-1, true)];

pub const R632KK_44D7E0_SPARK_CASES: &[(u32, f32, bool)] = &[
    (0, 0.6, true),
    (1, 0.5, false),
    (1, 0.5001, true),
    (2, 0.9, false),
    (0, 0.2, false),
];

/// (timer, w420_zero, speed, f88, f96, want)
pub const R632KK_44D7E0_CLEAR_CASES: &[(i32, bool, f32, f32, f32, bool)] = &[
    (1, true, 0.5, 0.0, 0.0, true),
    (0, true, 0.5, 0.0, 0.0, false),
    (1, false, 0.5, 0.0, 0.0, false),
    (1, true, 0.49, 0.0, 0.0, false),
    (1, true, 0.5, 0.2, 0.0, false),
    (1, true, 0.5, 0.0, -0.2, false),
    (1, true, 0.5, -0.19, 0.19, true),
];

// ---------------------------------------------------------------------------
// sub_429650 -- opponent distance slots
// ---------------------------------------------------------------------------

pub const R632KK_429650_RECORDS: usize = 4;
pub const R632KK_429650_RECORD_DWORDS: usize = 5;
pub const R632KK_429650_SLOT_DWORDS: usize = 49;
pub const R632KK_429650_MIN_DIST: i32 = 0x4B;
pub const R632KK_429650_EMPTY_DIST: i32 = 0x186A0;
pub const R632KK_429650_MAX_ACTIVE: u32 = 8;

pub fn r632kk_429650_eligible(b504: u8, b1448: u8, b4: u8, is_v12: bool, d7c4bec: u32) -> bool {
    let special = b504 & 4 == 0 || (d7c4bec > 1 && !is_v12);
    special && b1448 & 1 == 0 && b4 != 0
}

pub fn r632kk_429650_offer(slots: &mut [(u32, i32); 4], id: u32, dist: i32) -> bool {
    if dist >= R632KK_429650_MIN_DIST {
        return false;
    }
    for j in 0..R632KK_429650_RECORDS {
        if dist < slots[j].1 {
            for k in (j + 1..R632KK_429650_RECORDS).rev() {
                slots[k] = slots[k - 1];
            }
            slots[j] = (id, dist);
            return true;
        }
    }
    false
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R632Kk429Stored {
    pub ptr: u32,
    pub dist: i32,
    pub dist_sq: i32,
    pub index: i32,
}

pub fn r632kk_429650_store(slots: &[(u32, i32); 4]) -> (i32, [R632Kk429Stored; 4]) {
    let mut out = [R632Kk429Stored::default(); 4];
    let mut count = 0;
    for i in 0..4 {
        if slots[i].0 != 0 {
            out[i] = R632Kk429Stored {
                ptr: slots[i].0,
                dist: slots[i].1,
                dist_sq: slots[i].1 * slots[i].1,
                index: i as i32,
            };
            count += 1;
        }
    }
    (count, out)
}

/// (b504, b1448, b4, is_v12, d7c4bec, want)
pub const R632KK_429650_ELIG_CASES: &[(u8, u8, u8, bool, u32, bool)] = &[
    (0, 0, 1, false, 0, true),
    (4, 0, 1, true, 0, false),
    (4, 0, 1, false, 2, true),
    (4, 0, 1, true, 2, false),
    (4, 1, 1, false, 2, false),
    (0, 0, 0, false, 0, false),
    (4, 0, 1, false, 1, false),
    (5, 0, 0, false, 2, false),
];

/// pairfinal slot 0 record table at 5CED9C: (dist, dist_sq, index).
pub const R632KK_429650_PAIRFINAL_RECORDS: [(i32, i32, i32); 4] =
    [(15, 225, 0), (28, 784, 1), (42, 1764, 2), (56, 3136, 3)];

// ---------------------------------------------------------------------------
// sub_47B5B0 -- four-rectangle hit test
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R632Kk47Rect {
    pub x: i32,
    pub w: i32,
    pub y: i32,
    pub h: i32,
}

pub fn r632kk_47b5b0_inside(r: R632Kk47Rect, px: i32, py: i32) -> bool {
    r.x < px && r.x + r.w > px && r.y < py && r.y + r.h > py
}

pub fn r632kk_47b5b0_ellipse(r: R632Kk47Rect, px: i32, py: i32) -> bool {
    if r.h == 0 {
        return false;
    }
    let half = r.w / 2;
    let dy = py - r.y;
    let t = if dy < 0 {
        0
    } else if dy > r.h {
        r.h
    } else {
        dy
    };
    let a = 255 - 255 * t / r.h;
    let lo = r.x + half - half * a / 255;
    let hi = r.x + half * a / 255 + half;
    px >= lo && px <= hi
}

#[derive(Clone, Copy, Debug)]
pub struct R632Kk47HitInput {
    pub gated: bool,
    pub px: i32,
    pub py: i32,
    pub r1: R632Kk47Rect,
    pub r2: R632Kk47Rect,
    pub ell: R632Kk47Rect,
    pub r4: R632Kk47Rect,
    pub hide_r2: bool,
}

pub fn r632kk_47b5b0_hit(c: &R632Kk47HitInput) -> i32 {
    if !c.gated {
        return 5;
    }
    if r632kk_47b5b0_inside(c.r1, c.px, c.py) {
        return 1;
    }
    if !c.hide_r2 && r632kk_47b5b0_inside(c.r2, c.px, c.py) {
        return 2;
    }
    if r632kk_47b5b0_ellipse(c.ell, c.px, c.py) {
        return 3;
    }
    if r632kk_47b5b0_inside(c.r4, c.px, c.py) {
        return 4;
    }
    0
}

pub const R632KK_47B5B0_R1: R632Kk47Rect = R632Kk47Rect {
    x: 100,
    w: 10,
    y: 50,
    h: 10,
};
pub const R632KK_47B5B0_R2: R632Kk47Rect = R632Kk47Rect {
    x: 200,
    w: 10,
    y: 50,
    h: 10,
};
pub const R632KK_47B5B0_ELL: R632Kk47Rect = R632Kk47Rect {
    x: 300,
    w: 40,
    y: 50,
    h: 20,
};
pub const R632KK_47B5B0_R4: R632Kk47Rect = R632Kk47Rect {
    x: 400,
    w: 20,
    y: 50,
    h: 20,
};

pub const R632KK_47B5B0_BASE: R632Kk47HitInput = R632Kk47HitInput {
    gated: true,
    px: 0,
    py: 0,
    r1: R632KK_47B5B0_R1,
    r2: R632KK_47B5B0_R2,
    ell: R632KK_47B5B0_ELL,
    r4: R632KK_47B5B0_R4,
    hide_r2: false,
};

/// (gated, px, py, hide_r2, want)
pub const R632KK_47B5B0_HIT_CASES: &[(bool, i32, i32, bool, i32)] = &[
    (true, 105, 55, false, 1),
    (true, 205, 55, false, 2),
    (true, 205, 55, true, 0),
    (true, 310, 60, false, 3),
    (true, 309, 60, false, 0),
    (true, 320, 70, false, 3),
    (true, 321, 70, false, 0),
    (true, 410, 60, false, 4),
    (true, 0, 0, false, 0),
    (true, 100, 55, false, 0),
    (true, 105, 60, false, 0),
    (false, 105, 55, false, 5),
    (true, 110, 50, false, 0),
];

// ---------------------------------------------------------------------------
// sub_4EA310 -- 8-slot list refresh
// ---------------------------------------------------------------------------

pub const R632KK_4EA310_SLOTS: usize = 8;
pub const R632KK_4EA310_REC_BYTES: usize = 60;
pub const R632KK_4EA310_SENTINEL: u16 = 0xFFFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R632Kk4eaAction {
    Clear,
    ClearIndex,
    Keep,
}

/// w25==0xFFFF clears the 821898 entry and zeroes rec[4..8] when it equals i;
/// otherwise rec[4..8]==i keeps the slot, any other value clears it.
pub fn r632kk_4ea310_action(word: u16, idx_field: u32, i: usize) -> R632Kk4eaAction {
    if word == R632KK_4EA310_SENTINEL {
        if idx_field == i as u32 {
            R632Kk4eaAction::ClearIndex
        } else {
            R632Kk4eaAction::Clear
        }
    } else if idx_field == i as u32 {
        R632Kk4eaAction::Keep
    } else {
        R632Kk4eaAction::Clear
    }
}

/// Composed flag byte: bit1=rec[8]&1, bit2=rec[59]&1, bit3=(rec[59]>>1)&1,
/// bit4=(i==0).
pub fn r632kk_4ea310_flags(src8: u8, src59: u8, i: usize) -> u8 {
    let mut f = 0u8;
    f |= (src8 & 1) << 1;
    f |= (src59 & 1) << 2;
    f |= ((src59 >> 1) & 1) << 3;
    if i == 0 {
        f |= 0x10;
    }
    f
}

pub const R632KK_4EA310_ACTION_CASES: &[(u16, u32, usize, R632Kk4eaAction)] = &[
    (0xFFFF, 0, 0, R632Kk4eaAction::ClearIndex),
    (0xFFFF, 1, 0, R632Kk4eaAction::Clear),
    (0xFFFF, 7, 7, R632Kk4eaAction::ClearIndex),
    (5, 0, 0, R632Kk4eaAction::Keep),
    (5, 1, 0, R632Kk4eaAction::Clear),
    (0, 0, 1, R632Kk4eaAction::Clear),
    (0, 1, 1, R632Kk4eaAction::Keep),
];

pub const R632KK_4EA310_FLAG_CASES: &[(u8, u8, usize, u8)] = &[
    (0, 0, 0, 0x10),
    (1, 0, 0, 0x12),
    (0, 1, 1, 0x04),
    (0, 3, 2, 0x0C),
    (0, 2, 2, 0x08),
    (0xFF, 0xFF, 0, 0x1E),
    (0, 0, 7, 0x00),
];

// ---------------------------------------------------------------------------
// sub_4AD830 -- menu label build
// ---------------------------------------------------------------------------

pub const R632KK_4AD830_SPECIAL_MODES: [u32; 2] = [4, 5];
pub const R632KK_4AD830_SPECIAL_IDS: [u16; 2] = [625, 810];
pub const R632KK_4AD830_OWNED_DEFAULT: i32 = 10;

pub fn r632kk_4ad830_resolve(name: &str, selected_index: i32, owned: i32) -> Option<i32> {
    if name.eq_ignore_ascii_case("opcars") {
        if selected_index >= 5 {
            Some(selected_index - 5)
        } else {
            None
        }
    } else if name.eq_ignore_ascii_case("car2")
        || name.eq_ignore_ascii_case("cars")
        || name.eq_ignore_ascii_case("circShowRoom")
    {
        Some(selected_index)
    } else if name.eq_ignore_ascii_case("owned") {
        Some(owned)
    } else {
        None
    }
}

pub fn r632kk_4ad830_suffix(rank: i32) -> &'static str {
    match rank {
        0 => " (AAA)",
        1 => " (AA)",
        2 => " (A)",
        3 => " (B)",
        _ => "",
    }
}

pub fn r632kk_4ad830_tracks_label(prefix: &str, count: i32, suffix: &str) -> String {
    format!("{prefix} ({count} {suffix})")
}

pub fn r632kk_4ad830_special_override(mode: u32, id: u16) -> bool {
    R632KK_4AD830_SPECIAL_MODES.contains(&mode) && R632KK_4AD830_SPECIAL_IDS.contains(&id)
}

pub const R632KK_4AD830_ALIAS_CASES: &[(&str, i32, Option<i32>)] = &[
    ("owned", 0, Some(10)),
    ("car2", 7, Some(7)),
    ("cars", 3, Some(3)),
    ("circShowRoom", 2, Some(2)),
    ("opcars", 7, Some(2)),
    ("opcars", 5, Some(0)),
    ("opcars", 4, None),
    ("tracks", 2, None),
    ("CIRCSHOWROOM", 4, Some(4)),
];

pub const R632KK_4AD830_SUFFIX_CASES: &[(i32, &str)] = &[
    (0, " (AAA)"),
    (1, " (AA)"),
    (2, " (A)"),
    (3, " (B)"),
    (4, ""),
    (-1, ""),
];

pub const R632KK_4AD830_SPECIAL_CASES: &[(u32, u16, bool)] = &[
    (4, 625, true),
    (5, 810, true),
    (4, 810, true),
    (3, 625, false),
    (5, 624, false),
    (0, 810, false),
];

// ---------------------------------------------------------------------------
// sub_4043A0 -- lane / line pick
// ---------------------------------------------------------------------------

pub const R632KK_4043A0_WRAP_TOTAL_DEFAULT: i32 = 0x43F;
pub const R632KK_4043A0_STRIDE: i32 = 0x54;
pub const R632KK_4043A0_LO: i32 = 175;
pub const R632KK_4043A0_HI: i32 = 270;
pub const R632KK_4043A0_STATE_WORD: u16 = 3;
pub const R632KK_4043A0_EDGE: u32 = 0x200;
pub const R632KK_4043A0_NEAR_HI: i32 = 7;
pub const R632KK_4043A0_FAR_LO: i32 = 6;

/// Returns the word stored at `[v17+2]`: count<=1 leaves `base`; otherwise the
/// dir-signed 4*i offset relative to base with wrap at 65A9D0.
pub fn r632kk_4043a0_next_index(n: i32, i: i32, base: i32, flag: u32, total: i32) -> u16 {
    if n <= 1 {
        return base as u16;
    }
    let dir = if flag != 0 { -1i32 } else { 1i32 };
    let a = dir.wrapping_mul(4).wrapping_mul(i);
    let v = if a < 0 {
        if a + base >= 0 {
            a + base
        } else {
            total + a + base
        }
    } else if a + base >= total {
        a + base - total
    } else {
        a + base
    };
    v as u16
}

pub fn r632kk_4043a0_gate(d: i32, q68: i32, q72: i32, field369: i32) -> bool {
    d > R632KK_4043A0_LO
        && d < R632KK_4043A0_HI
        && R632KK_4043A0_NEAR_HI - q68 <= field369
        && q72 + R632KK_4043A0_FAR_LO >= field369
}

pub fn r632kk_4043a0_refresh(flag: u32, field362: u32) -> bool {
    (field362 & R632KK_4043A0_EDGE) != flag
}

/// (n, i, base, flag, total, want_u16)
pub const R632KK_4043A0_INDEX_CASES: &[(i32, i32, i32, u32, i32, u16)] = &[
    (4, 1, 100, 0, 0x43F, 104),
    (4, 3, 1080, 0, 0x43F, 5),
    (4, 2, 10, 1, 0x43F, 2),
    (4, 3, 2, 1, 0x43F, 1077),
    (1, 0, 42, 0, 0x43F, 42),
    (0, 0, 42, 0, 0x43F, 42),
    (2, 0, 0, 1, 0x43F, 0),
    (2, 1, 0, 0, 0x43F, 4),
    (4, 1, 0, 1, 0x43F, 1083),
    (4, 1, 1087, 0, 0x43F, 4),
    (4, 1, 1087, 1, 0x43F, 1083),
];

/// (d, q68, q72, field369, want)
pub const R632KK_4043A0_GATE_CASES: &[(i32, i32, i32, i32, bool)] = &[
    (200, 3, 5, 4, true),
    (176, 3, 5, 4, true),
    (175, 3, 5, 4, false),
    (270, 3, 5, 4, false),
    (269, 3, 5, 4, true),
    (200, 4, 5, 3, true),
    (200, 4, 5, 2, false),
    (200, 3, 5, 12, false),
    (200, 3, 5, 11, true),
    (200, 5, 5, 2, true),
];

pub const R632KK_4043A0_REFRESH_CASES: &[(u32, u32, bool)] = &[
    (0, 0, false),
    (0, 0x200, true),
    (0x200, 0x200, false),
    (0x200, 0, true),
];

/// 64F1A4 pointer per dump (6/7 live; dialog 0) with the loaded q68/q72 words.
pub const R632KK_4043A0_PTR_SEEDS: [(u32, i32, i32); 6] = [
    (0x5C3702C, 1, 1),
    (0x32A702C, 1, 1),
    (0x335702C, 1, 1),
    (0x32C702C, 1, 1),
    (0x32A702C, 1, 1),
    (0x322702C, 1, 1),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R632KK_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {label}"))
            .vals
    }

    fn obs64(label: &str) -> [u64; 7] {
        R632KK_U64_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs64 {label}"))
            .vals
    }

    #[test]
    fn r632kk_table_pins() {
        assert_eq!(R632KK_FUNCS.len(), 12);
        let mut total = 0u32;
        for f in &R632KK_FUNCS {
            total += f.size as u32;
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert_ne!(f.fnv64, 0, "{}", f.name);
            assert!(f.test.starts_with("r632kk_"));
        }
        assert_eq!(total, R632KK_TOTAL_BYTES);
        assert_eq!(R632KK_U32_OBS.len(), 54);
        assert_eq!(R632KK_U64_OBS.len(), 2);
        assert_eq!(obs("826566"), [0x10000; 7]);
        assert_eq!(obs("676120"), [0x2bc, 0x2bc, 0x2bc, 0x2bc, 0x2bc, 0, 0x2bc]);
        assert_eq!(
            obs("821B30"),
            [0x16d, 0x16d, 0x16d, 0x16d, 0x16d, 0x167, 0x38]
        );
        assert_eq!(obs("65A9D0"), [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F]);
        assert_eq!(obs64("59339D"), [0x3FE0000000000000; 7]);
        assert_eq!(obs64("5933A5"), [0x3FC999999999999A; 7]);
    }

    #[test]
    fn r632kk_45a7e0_view_clip() {
        for o in &R632KK_45A7E0_VIEW_F32 {
            assert_eq!(o.bits, 0, "{}", o.label);
        }
        assert_eq!(R632KK_45A7E0_VIEW_F32.len(), 18);
        let zero = r632kk_45a7e0_project(&[[0.0; 3]; 3], &[0.0; 3], 5, 6, 7);
        assert_eq!(zero, [0.0, 0.0, 0.0]);
        assert!(r632kk_45a7e0_clip(zero, [0.0, 0.0, 0.0]));
        let m = [[2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]];
        let out = r632kk_45a7e0_project(&m, &[1.0, 1.0, 1.0], 3, 4, 5);
        assert_eq!(out, [5.0, 7.0, 9.0]);
        assert!(r632kk_45a7e0_clip(out, [5.0, 7.0, 9.0]));
        assert!(!r632kk_45a7e0_clip(out, [5.0, 7.0, 8.0]));
        assert!(!r632kk_45a7e0_clip([-1.0, 0.0, 0.0], [0.5, 1.0, 1.0]));
        let mut a1 = [0.0f32; 40];
        a1[2] = 1.0;
        a1[3] = 2.0;
        a1[4] = 3.0;
        a1[36] = 1.0;
        a1[37] = 0.5;
        a1[38] = 0.25;
        a1[13] = 2.0;
        a1[16] = 4.0;
        a1[19] = 8.0;
        assert_eq!(r632kk_45a7e0_world(&a1, 1, 2, 3), [13.0, 2.0, 3.0]);
    }

    #[test]
    fn r632kk_476ef0_event_list() {
        assert_eq!(obs("7C4B80"), [1; 7]);
        assert_eq!(obs("5946A6"), [0x41A00000; 7]);
        assert_eq!(obs("68C2F8"), [0; 7]);
        assert_eq!(obs("68C2FC"), [0; 7]);
        assert_eq!(R632KK_476EF0_ENTRIES, 200);
        assert_eq!(R632KK_476EF0_SCORE_SCALE_BITS, 0x41A00000);
        for &(v13m, single, kind, id, blocked, dd, want) in R632KK_476EF0_GATE_CASES {
            assert_eq!(
                r632kk_476ef0_selected(v13m, single, kind, id, blocked, dd),
                want,
                "gate kind {kind} id {id}"
            );
        }
        assert_eq!(r632kk_476ef0_variant_count(false), 1);
        assert_eq!(r632kk_476ef0_variant_count(true), 4);
        for &(j, kind, v14, a16, score, a2, want) in R632KK_476EF0_KEEP_CASES {
            assert_eq!(r632kk_476ef0_keep(j, kind, v14, a16, score, a2), want);
        }
    }

    #[test]
    fn r632kk_4eb870_menu_rows() {
        assert_eq!(obs("82650C"), [1; 7]);
        assert_eq!(obs("826566"), [0x10000; 7]);
        assert_eq!(obs("8215B3"), [0; 7]);
        for &(w, want) in R632KK_4EB870_COUNT_CASES {
            assert_eq!(r632kk_4eb870_count(w), want);
        }
        for &(i, base, want) in R632KK_4EB870_ROW_CASES {
            assert_eq!(r632kk_4eb870_row(i, base), want);
        }
        assert!(r632kk_4eb870_sentinel(0xFFFF));
        assert!(!r632kk_4eb870_sentinel(0));
        assert_eq!(r632kk_4eb870_count(obs("826566")[0]), 1);
    }

    #[test]
    fn r632kk_449160_hesitation_timer() {
        assert_eq!(obs("593135")[0], 0x3C800000);
        assert_eq!(f32::from_bits(obs("593135")[0]), 0.015625);
        assert_eq!(obs("676120")[0], 700);
        assert_eq!(obs("676124")[0], 175);
        assert_eq!(obs("7C4CCC"), [0; 7]);
        for c in R632KK_449160_DEC_CASES {
            assert_eq!(r632kk_449160_dec(c), c.want, "c128 {}", c.c128);
        }
        for &(c220, w420, c128, v, want) in R632KK_449160_DAMP_CASES {
            assert_eq!(r632kk_449160_damp(c220, w420, c128, v), want);
        }
        for c in R632KK_449160_TAIL_CASES {
            let want = R632Kk449Out {
                timer: c.want_timer,
                call_448e60: c.want_call,
            };
            assert_eq!(
                r632kk_449160_tail(c),
                want,
                "entered {} timer {}",
                c.entered,
                c.timer_in
            );
        }
    }

    #[test]
    fn r632kk_4e8a30_queue_advance() {
        let times = [10u32, 20, 30, 40];
        for &(n, a1, want) in R632KK_4E8A30_INDEX_CASES {
            assert_eq!(r632kk_4e8a30_index(n, &times, a1), want, "n {n} a1 {a1}");
        }
        for label in [
            "81EB4C", "81EB44", "81EB58", "81EB54", "81EB50", "81EB48", "81EB5C", "81EB60",
            "81EB40", "81EBE0", "81EBDC", "821524",
        ] {
            assert_eq!(obs(label), [0; 7], "{label}");
        }
        assert_eq!(r632kk_4e8a30_index(obs("81EB4C")[0], &times, 100), None);
        assert_eq!(r632kk_4e8a30_elapsed(35, 12), 23);
        assert_eq!(r632kk_4e8a30_remaining(4, 3), 1);
        assert_eq!(r632kk_4e8a30_bonus0_add(7, 3), 9);
    }

    #[test]
    fn r632kk_5069c0_matrix_quat() {
        assert_eq!(R632KK_5069C0_SQRT_MUL[0], 0x6a09e6);
        assert_eq!(R632KK_5069C0_SQRT_ADD[0], 0x98);
        assert_eq!(R632KK_5069C0_SQRT_MUL[31], 0x96);
        assert_eq!(R632KK_5069C0_SQRT_ADD[31], 0x6b8a88);
        assert_eq!(R632KK_5069C0_PERM, [1, 2, 0]);
        assert_eq!(obs("5BEC50"), [1; 7]);
        assert_eq!(obs("5BEC54"), [2; 7]);
        assert_eq!(obs("5BEC58"), [0; 7]);
        for &(x, want) in R632KK_5069C0_SCALE_CASES {
            assert_eq!(r632kk_5069c0_scale(x), want, "x {x:#x}");
        }
        assert_eq!(r632kk_5069c0_recip(0), 0);
        assert_eq!(r632kk_5069c0_recip(1), 0x8000_0000);
        for c in R632KK_5069C0_QUAT_CASES {
            assert_eq!(r632kk_5069c0_quat(&c.m), c.want, "m {:?}", c.m);
        }
    }

    #[test]
    fn r632kk_44d7e0_effect_trigger() {
        assert_eq!(obs("7C4CD4"), [0; 7]);
        assert_eq!(obs64("59339D"), [0x3FE0000000000000; 7]);
        assert_eq!(obs64("5933A5"), [0x3FC999999999999A; 7]);
        assert_eq!(f64::from_bits(obs64("59339D")[0]), 0.5);
        assert_eq!(f64::from_bits(obs64("5933A5")[0]), 0.2);
        for &(m, pos, trans, want) in &R632KK_44D7E0_WORLD_CASES {
            assert_eq!(r632kk_44d7e0_world(&m, &pos, &trans), want);
        }
        for &(timer, want) in R632KK_44D7E0_LOD_CASES {
            assert_eq!(r632kk_44d7e0_low_lod(timer), want);
        }
        for &(gate, scalar, want) in R632KK_44D7E0_SPARK_CASES {
            assert_eq!(r632kk_44d7e0_spark(gate, scalar), want);
        }
        for &(timer, w420, speed, f88, f96, want) in R632KK_44D7E0_CLEAR_CASES {
            assert_eq!(r632kk_44d7e0_clear(timer, w420, speed, f88, f96), want);
        }
    }

    #[test]
    fn r632kk_429650_distance_slots() {
        assert_eq!(obs("661A60"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("661A88"), obs("5CEE58"));
        assert_eq!(obs("5CED9C"), [4, 4, 4, 3, 3, 0, 4]);
        assert_eq!(R632KK_429650_RECORD_DWORDS * R632KK_429650_RECORDS, 20);
        for &(b504, b1448, b4, is_v12, gate, want) in R632KK_429650_ELIG_CASES {
            assert_eq!(r632kk_429650_eligible(b504, b1448, b4, is_v12, gate), want);
        }
        for &(dist, sq, idx) in &R632KK_429650_PAIRFINAL_RECORDS {
            assert_eq!(dist * dist, sq, "dist {dist}");
            assert!((0..4).contains(&idx));
        }
        let mut slots = [(0u32, R632KK_429650_EMPTY_DIST); 4];
        let offers = [
            (11u32, 50i32),
            (12, 20),
            (13, 75),
            (14, 10),
            (15, 60),
            (16, 5),
        ];
        let wants = [true, true, false, true, true, true];
        for (i, &(id, dist)) in offers.iter().enumerate() {
            assert_eq!(
                r632kk_429650_offer(&mut slots, id, dist),
                wants[i],
                "offer {i}"
            );
        }
        assert_eq!(
            slots.iter().map(|s| s.1).collect::<Vec<_>>(),
            vec![5, 10, 20, 50]
        );
        assert_eq!(
            slots.iter().map(|s| s.0).collect::<Vec<_>>(),
            vec![16, 14, 12, 11]
        );
        let (count, rec) = r632kk_429650_store(&slots);
        assert_eq!(count, 4);
        assert_eq!(
            rec[0],
            R632Kk429Stored {
                ptr: 16,
                dist: 5,
                dist_sq: 25,
                index: 0
            }
        );
        assert_eq!(
            rec[3],
            R632Kk429Stored {
                ptr: 11,
                dist: 50,
                dist_sq: 2500,
                index: 3
            }
        );
        let mut prev = -1;
        for &(dist, _, _) in &R632KK_429650_PAIRFINAL_RECORDS {
            assert!(dist > prev);
            prev = dist;
        }
    }

    #[test]
    fn r632kk_47b5b0_hit_rects() {
        assert_eq!(
            obs("821B30"),
            [0x16d, 0x16d, 0x16d, 0x16d, 0x16d, 0x167, 0x38]
        );
        assert_eq!(
            obs("821B34"),
            [0x1cc, 0x1cc, 0x1cc, 0x1cc, 0x1cc, 0xca, 0x67]
        );
        for &(gated, px, py, hide_r2, want) in R632KK_47B5B0_HIT_CASES {
            let mut c = R632KK_47B5B0_BASE;
            c.gated = gated;
            c.px = px;
            c.py = py;
            c.hide_r2 = hide_r2;
            assert_eq!(r632kk_47b5b0_hit(&c), want, "px {px} py {py} gated {gated}");
        }
    }

    #[test]
    fn r632kk_4ea310_slot_refresh() {
        assert_eq!(obs("826566"), [0x10000; 7]);
        assert_eq!(obs("821898"), [0; 7]);
        assert_eq!(obs("8218B4"), [0; 7]);
        assert_eq!(obs("82159C"), [0; 7]);
        assert_eq!(obs("82656C"), [0; 7]);
        assert_eq!(R632KK_4EA310_SLOTS * R632KK_4EA310_REC_BYTES, 480);
        for &(word, idx_field, i, want) in R632KK_4EA310_ACTION_CASES {
            assert_eq!(r632kk_4ea310_action(word, idx_field, i), want);
        }
        for &(src8, src59, i, want) in R632KK_4EA310_FLAG_CASES {
            assert_eq!(r632kk_4ea310_flags(src8, src59, i), want);
        }
    }

    #[test]
    fn r632kk_4ad830_label_alias() {
        assert_eq!(obs("7C3C10"), [0; 7]);
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("7C4CEC"), [2; 7]);
        assert_eq!(obs("7C4B40"), [0xA; 7]);
        assert_eq!(obs("59836D"), [0x6163706F; 7]);
        assert_eq!(obs("598374"), [0x32726163; 7]);
        assert_eq!(obs("598379"), [0x73726163; 7]);
        assert_eq!(obs("59837E"), [0x63726963; 7]);
        assert_eq!(obs("59838B"), [0x656E776F; 7]);
        assert_eq!(obs("598391"), [0x41412820; 7]);
        assert_eq!(obs("598398"), [0x41412820; 7]);
        assert_eq!(obs("59839E"), [0x29412820; 7]);
        assert_eq!(obs("5983A3"), [0x29422820; 7]);
        assert_eq!(obs("5983A8"), [0x63617274; 7]);
        for &(name, idx, want) in R632KK_4AD830_ALIAS_CASES {
            assert_eq!(
                r632kk_4ad830_resolve(name, idx, R632KK_4AD830_OWNED_DEFAULT),
                want,
                "{name}"
            );
        }
        for &(rank, want) in R632KK_4AD830_SUFFIX_CASES {
            assert_eq!(r632kk_4ad830_suffix(rank), want);
        }
        for &(mode, id, want) in R632KK_4AD830_SPECIAL_CASES {
            assert_eq!(r632kk_4ad830_special_override(mode, id), want);
        }
        assert_eq!(
            r632kk_4ad830_tracks_label("Tracks", 2, "UK"),
            "Tracks (2 UK)"
        );
        assert_eq!(R632KK_4AD830_OWNED_DEFAULT, obs("7C4B40")[0] as i32);
    }

    #[test]
    fn r632kk_4043a0_lane_pick() {
        assert_eq!(obs("7C4CF0"), [0; 7]);
        assert_eq!(obs("65A9D0"), [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F]);
        assert_eq!(
            obs("64F1A4"),
            [0x5C3702C, 0x32A702C, 0x335702C, 0x32C702C, 0x32A702C, 0, 0x322702C]
        );
        let ptrs = obs("64F1A4");
        assert_eq!(ptrs[0], R632KK_4043A0_PTR_SEEDS[0].0);
        assert_eq!(ptrs[4], R632KK_4043A0_PTR_SEEDS[4].0);
        assert_eq!(ptrs[6], R632KK_4043A0_PTR_SEEDS[5].0);
        assert_eq!(ptrs[5], 0);
        for &(_, q68, q72) in &R632KK_4043A0_PTR_SEEDS {
            assert_eq!((q68, q72), (1, 1));
        }
        for &(n, i, base, flag, total, want) in R632KK_4043A0_INDEX_CASES {
            assert_eq!(
                r632kk_4043a0_next_index(n, i, base, flag, total),
                want,
                "n {n} i {i} base {base} flag {flag}"
            );
        }
        for &(d, q68, q72, f369, want) in R632KK_4043A0_GATE_CASES {
            assert_eq!(r632kk_4043a0_gate(d, q68, q72, f369), want);
        }
        for &(flag, f362, want) in R632KK_4043A0_REFRESH_CASES {
            assert_eq!(r632kk_4043a0_refresh(flag, f362), want);
        }
        assert_eq!(R632KK_4043A0_STATE_WORD, 3);
    }
}
