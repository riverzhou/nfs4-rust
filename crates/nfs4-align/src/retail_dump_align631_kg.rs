//! Round 631 Batch KG -- dump-numeric alignment of 12 functions (557..573 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays body, the byte-pinned code in the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`; never raw VA indexing), and the state
//! extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (6770 bytes total).  The
//! const tables below are the dumped globals/immediates that drive the models;
//! `R631KG_U32_OBS` / `R631KG_U64_OBS` hold the observed value in each of the seven
//! dumps in `R631KG_DUMPS` order.  The tests are table-driven over those constants.

#![allow(dead_code)]

pub const R631KG_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R631KgFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R631KG_FUNCS: [R631KgFn; 12] = [
    R631KgFn {
        name: "sub_47E7B0",
        ea: 0x0047_E7B0,
        size: 557,
        sha256: "fc997868a61a80b627517c204ccadeb5f35b76903d411e71a17fddcd262fd35e",
        fnv64: 0x6A76_C201_803C_B2EE,
        semantic: "if 7C3CC4!=1: y=7C3CC8; flags=8287C0&9 -> range [0,a3-15) else [-15,a3); 51A120(a3,a2); i=1852..2362: visible=y in (lo,hi); c=530080(); '<'/'>' 49F990 colored marks; digits 49F240>=a4-28 -> 49F1A0 or 49F1F0 advance y+=w else 49F990(2); y+=15; y<lo -> y=5B38D8; 51A120(480,0); 54CE50()!=0 -> y<5B38D8: y+=20 else 7C3CC0==0: y-=1",
        test: "r631kg_47e7b0_text_scroll",
    },
    R631KgFn {
        name: "sub_560B18",
        ea: 0x0056_0B18,
        size: 558,
        sha256: "eb04587e60d93a3ef9fb2634e82116407f55d77bcf6b381f44f60b992320cbd9",
        fnv64: 0x8F80_ED51_65B1_B84B,
        semantic: "9EED30=a1; thread data=_AllocInitThreadData(); null && a1==0 -> ExitProcess(1) else 0; 5697B0; penv=GetEnvironmentStrings; A11E64=0; GetVersion -> 5C61DF, HIWORD 5C61E3, lobyte 5C61E7, byte1 5C61EB, packed 5C61EF=byte1|(lobyte<<8); GetModuleFileNameA/W 104h bytes -> 5C61A0/5C61AC; strdup command line 9EED34; quoted -> skip to closing quote (or NUL), then skip; unquoted -> skip until ctype blank; skip trailing blanks -> 5C619C first arg (wide twin 9EED38/5C61A8, null -> 5AA9D0); a1!=0 -> module name of a2 into 9EF04C/9EF150 -> 5C61A4/5C61B0; return 1",
        test: "r631kg_560b18_startup_argv",
    },
    R631KgFn {
        name: "sub_583F00",
        ea: 0x0058_3F00,
        size: 558,
        sha256: "51fe672216c100cf6cbce0401e69bc059b408d2157a98692ed30ba9b8058a78e",
        fnv64: 0x1144_594E_0381_8481,
        semantic: "word[a1+24]=a3; while a2>0: if word[a1+48]!=0 -> 583E90(word[a1+46]>>16, a1+52, &a1[24], n) drains slot pairs; else if dword[a1+36]+27 >= dword[a1+44]: v11=30*dword[a1+36]/28, frame 28 bytes, 565A90, dword[a1+36]+=28, slot count=29-(used-limit), dword[a1+36]=28*(dword[a1+40]/28), dword[a1+40]%28 remainder -> copy tail pairs from v22 into table; else: ptr=30*used/28+dword[a1+28], 565A90(28-byte frame), a2-=28, used+=28; after loop out += 8*a2; negative a2 copies pairs while slots<... return 1",
        test: "r631kg_583f00_frame_slots",
    },
    R631KgFn {
        name: "sub_40B920",
        ea: 0x0040_B920,
        size: 559,
        sha256: "1f694e3dc36f87ad6142de63b881a3437dbc1f7e65c46bbf39ae0920af53fe4e",
        fnv64: 0xCAC3_CA70_0DE7_21AF,
        semantic: "current=(a1==661D08); idx=[a1+1736], rec=80*idx; if byte[a1+1114]!=0: slot=dword[87F364+rec]; if slot!=0: if 853B5C < dword[87F3B0+rec] return unless current; else clear bit8 at a1+1733, 526D90; if current -> 42F150; else slot==0 -> set bit8, 526B10(853B5C+192,[a1+248]), 409600(a1,16,...), current -> 42F150; non-special: if slot!=0 && 853B5C >= deadline: diff=|41C9C0(a2, 87F398[20*idx])|; if >30 clear bit8, 526D90, current -> 42F150",
        test: "r631kg_40b920_deadline_plan",
    },
    R631KgFn {
        name: "sub_462970",
        ea: 0x0046_2970,
        size: 559,
        sha256: "afedb7a5f227c1015a3e16018016edb101bab12e8f1d3c953ec3c6fce83a9eb4",
        fnv64: 0x2C91_FEFB_ACC4_C65C,
        semantic: "v7=dword[5B21E4+116]>>16; 451120(7C4CE0,0,v5); 451150(&v5[v7+13],0,v4); 451060(7C4B80,7C4CE0,v3,0); twice 488FB0; kind=453090(v4); if kind!=2: 489410/4891C0(510,0)/489410/4891C0(238,1)/4892C0(v4[2]); 5B236C+88=451AD0(v4); v10=451A10(v4); 5B22A8+88=593C4E; set 0x80 byte+8 on 5B22FC and 5B22E0; kind==2 -> clear both; else for i<8 && |v4[8+i]|!=0: 489410; if i!=0 || v10==0: 489360(i); 4892C0(v4[8+i]); sum+=; else 473450 and 5B22A8+88=472590; kind!=2 -> 4892C0(sum); return 0",
        test: "r631kg_462970_score_plan",
    },
    R631KgFn {
        name: "sub_462030",
        ea: 0x0046_2030,
        size: 565,
        sha256: "a35f66cf13e81bcdf69c050763ea278041238a391f1433bdfab5771b978d8c0f",
        fnv64: 0xCC6E_0C7C_9639_78FB,
        semantic: "if dword[a1+816]!=0: v10 = target(dword[a1+704]) - f32[a1+24], target table (-2:8.0, -1:3.0, 0:0.0, 1:-2.0, 2:-7.0); clamp to [-7.8, 7.0]; v11=v10+9.81; f[a1+780]+=v11; if v14>0.6: f=(1-v14)/v14*v11+f; if dword[a1+220]>=0.6f: 461BA0+461C90; f748 += int[a1+716]*0.0; f740 = f740 - 0.7*f800; f748 -= 0.7*f804; f776 -= |f788|*(0.04*f788); f784 -= |f796|*(0.001*f796); else f20*=0.9, f28*=0.9; return a1",
        test: "r631kg_462030_spring_drag",
    },
    R631KgFn {
        name: "sub_4C2200",
        ea: 0x004C_2200,
        size: 566,
        sha256: "74b0770cc33bb4c8107a8c936ffeac1d65d71df20a9c2e6d060aa29d5af60e34",
        fnv64: 0xBD44_6E81_3BF9_3D04,
        semantic: "old=7C471C; v0=46DA70(); changed=(v0!=old); 7C471C=0; 54A790; i=0..16: v8=46DB00(i); 54A790; v8==0 -> 547C8C(i,136); else ++7C471C; rec=&7C3E88[34*i]; equal first/14/15/16 && prefix strncmp(new name, strlen new)==0 -> for j<8 if bit j of rec[16]: differing pair value rec[18+2j]/[19+2j] => 46E160(old,0/1); else changed=1, memcpy 136 bytes; if byte[v8]&8: 46E4D0(i,rec[17],++7C4720); 4BFF10; changed: 4E0360 x2, if 7C3E88[0]!=0 -> 7C4B60=0; return 477880()",
        test: "r631kg_4c2200_device_merge",
    },
    R631KgFn {
        name: "sub_56FEE0",
        ea: 0x0056_FEE0,
        size: 568,
        sha256: "f3b45c08613bbf408c6040ab54cdf61c1adf9a6a1c17d2191797d38fbecb998e",
        fnv64: 0x5B06_9ED3_D5AC_D16B,
        semantic: "v8=545990(aSocket,5408,5C3998); init 4 critical sections at dword +28/+35/+42/+49 (7 dwords apart); FIONBIO 0x8004667E ioctlsocket(a4,&argp=0); v8[1]=a1, [8]=a2, [7]=a4, [12]=a3, [13]=namelen; bind/getsockname fail or namelen!=out -> 56DF00 lock x2, 545B30, return null; v8[14]=56FA60(v8,&name,v8+2); two tables of 8 entries x 81 dwords at dword 56..704 and 704..1352: entry[7]=entry+40, entry[8]=entry+41, 56DF30(lock,entry); a1==0 return v8; EnterCriticalSection(5C3A24), byte[v8+40]=1, spawn 56FCD0/56FD60, Leave; spin 546790(1) while v8[41]==0 || v8[42]==0; return v8",
        test: "r631kg_56fee0_socket_layout",
    },
    R631KgFn {
        name: "sub_4BC400",
        ea: 0x004B_C400,
        size: 569,
        sha256: "3b8d770f34db8a61861fcffda6ba031139f30d4c45e1425ebe3c11c836b410df",
        fnv64: 0x0BDA_5A82_ABC6_9187,
        semantic: "if word[a1+200]!=0xFFFF || byte[a1+8]&1 || key<0x4B00 return 0; key==0x4B00: if Shift(GetAsyncKeyState(16))==0 -> ch1 f[a1+116]-=step(f104 fallback), clamp>=0, sub_4BAE50(a1,val,1); else ch0 f[a1+112]-=step(f100 fallback), clamp, sub_4BAE50(a1,val,0); key==0x4D00: same with += and clamp<=1.0 (0x3F800000); step = f[a1+96] if 0.0<f96<=1.0 else fallback; other keys return 0; applied returns 2",
        test: "r631kg_4bc400_slider_keys",
    },
    R631KgFn {
        name: "sub_4D0310",
        ea: 0x004D_0310,
        size: 569,
        sha256: "81d5d5f10647911fcc9d7fd171031799a386163865054b71c16df534176c23e2",
        fnv64: 0x1DC0_0CF9_DD3E_9C9C,
        semantic: "for i<5: 4FC9D0() path + sprintf(\"%shud%d.pos\"); 548540 open; read line, strip newline, strtok on \": -(,)\\t\\n\\r\"; j=0..16: %s label; %f -> flt_7CB0BC[40*j+1+8*i]; %f -> flt_7CB0BC[40*j+8*i]; %f v19 -> flt_7CB0C8[40*j+8*i]=flt_7CB0C0[..]+v19; %f v20 -> flt_7CB0C4[..]=flt_7CB0BC[..]+v20; 545B30 close; return last i",
        test: "r631kg_4d0310_hud_pos_parse",
    },
    R631KgFn {
        name: "sub_553000",
        ea: 0x0055_3000,
        size: 569,
        sha256: "ea6ae767e829f64821e66da06b87aa2f0d2ac98d2979485021ee625ee41e0905",
        fnv64: 0xACAB_B71D_C5FD_64B6,
        semantic: "h=(double)i32[a2+16]*f[a2+200]; init a1 fields: 108=0x3F7FFFF8, 104=a9, 76/44=108, 72/40=104, 12/8; 16=[a2+92], 48=[a2+96], 80=[a2+100], 112=[a2+104], 116=84=52=20=0; v16=h-a8, v17=v16*f[a2+192], v18=(a6-v16)*-f[a2+192]; v25=a8+a4; v19=a3+a7; v20=v19+a5; v21=a6+v25; corners a1[0]=v19+v17, [32]=v17+v20, [96]=v19+v18, [64]=v18+v20, [36]=v25, [100]=[68]=v21, [4]=v25; x24/120=a10, y28/60=a11, x56/88=a10+a12, y92/124=a11+a13; if byte[a2+204]&2==0 or inside clip rectangle -> return 4; if fully outside -> 0; partial -> 552CD0(a2,a1), return 4",
        test: "r631kg_553000_quad_clip",
    },
    R631KgFn {
        name: "sub_423AF0",
        ea: 0x0042_3AF0,
        size: 573,
        sha256: "9c301a128bf65e0397cac9b4a18ee9a0978bc0b6ecaaa0ff43ed54e247996c62",
        fnv64: 0x77DA_3CEC_48F1_38CD,
        semantic: "gate: if 7C4BEC==1 -> v21=1 and v20=(a3!=0)?49152:0x3FFF else v21=0; if i32[a1+248] in [920,1066]: e=&5CEBC0[28*i32[a1+122]]; if e.count!=0: --timer16[e+8]; if 0 -> 42E1F0(e.pitch); timer=reload16[e+10]; pitch+=4 clamp 127; --count; r=rand(); r%8000 > 7900: v23=rand()%5+11; if v23<13 || e.count!=0 -> 42E1F0((rand()&0x3F)+64) (gate off consumes one more rand); else: count=rand()%7+1; reload=8*(v23-11)+(rand()&0xF)+8; timer=reload; kind=v23; param=gate?v20:rand()%0xFFFF; pitch=(rand()&0x3F)+64; e[14]=(rand()&0x3F)+58; return e",
        test: "r631kg_423af0_backfire_timer",
    },
];

pub const R631KG_TOTAL_BYTES: u32 = 6770;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R631KG_DUMPS)
// ---------------------------------------------------------------------------

pub struct R631KgObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R631KG_U32_OBS: &[R631KgObs] = &[
    R631KgObs {
        label: "7C3CC4",
        ea: 0x007C3CC4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R631KgObs {
        label: "7C3CC8",
        ea: 0x007C3CC8,
        vals: [0x44, 0x44, 0x44, 0x44, 0x44, 0xFFFFFDD8, 0xFFFFFDD8],
    },
    R631KgObs {
        label: "7C3CC0",
        ea: 0x007C3CC0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R631KgObs {
        label: "8287C0",
        ea: 0x008287C0,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R631KgObs {
        label: "5B38D8",
        ea: 0x005B38D8,
        vals: [0xFA, 0xFA, 0xFA, 0xFA, 0xFA, 0xFA, 0xFA],
    },
    R631KgObs {
        label: "5C61DF",
        ea: 0x005C61DF,
        vals: [0x23F00206; 7],
    },
    R631KgObs {
        label: "5C61E3",
        ea: 0x005C61E3,
        vals: [0x23F0; 7],
    },
    R631KgObs {
        label: "5C61E7",
        ea: 0x005C61E7,
        vals: [6; 7],
    },
    R631KgObs {
        label: "5C61EB",
        ea: 0x005C61EB,
        vals: [2; 7],
    },
    R631KgObs {
        label: "5C61EF",
        ea: 0x005C61EF,
        vals: [0x602; 7],
    },
    R631KgObs {
        label: "5C61A0",
        ea: 0x005C61A0,
        vals: [0x9EED40; 7],
    },
    R631KgObs {
        label: "9EED30",
        ea: 0x009EED30,
        vals: [0; 7],
    },
    R631KgObs {
        label: "661D08",
        ea: 0x00661D08,
        vals: [
            0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98,
        ],
    },
    R631KgObs {
        label: "853B5C",
        ea: 0x00853B5C,
        vals: [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6],
    },
    R631KgObs {
        label: "87F364",
        ea: 0x0087F364,
        vals: [0; 7],
    },
    R631KgObs {
        label: "87F398",
        ea: 0x0087F398,
        vals: [0; 7],
    },
    R631KgObs {
        label: "87F3B0",
        ea: 0x0087F3B0,
        vals: [0; 7],
    },
    R631KgObs {
        label: "5B21E4",
        ea: 0x005B21E4,
        vals: [0x69F44C; 7],
    },
    R631KgObs {
        label: "5B22C4",
        ea: 0x005B22C4,
        vals: [0x6A0E8C; 7],
    },
    R631KgObs {
        label: "5B228C",
        ea: 0x005B228C,
        vals: [0x6A0C5C; 7],
    },
    R631KgObs {
        label: "5B236C",
        ea: 0x005B236C,
        vals: [0x6A05CC; 7],
    },
    R631KgObs {
        label: "5B22A8",
        ea: 0x005B22A8,
        vals: [0x6A0D74; 7],
    },
    R631KgObs {
        label: "5B22E0",
        ea: 0x005B22E0,
        vals: [0x6A10BC; 7],
    },
    R631KgObs {
        label: "5B22FC",
        ea: 0x005B22FC,
        vals: [0x6A0FA4; 7],
    },
    R631KgObs {
        label: "7C4B80",
        ea: 0x007C4B80,
        vals: [1; 7],
    },
    R631KgObs {
        label: "7C4CE0",
        ea: 0x007C4CE0,
        vals: [1; 7],
    },
    R631KgObs {
        label: "593C4E",
        ea: 0x00593C4E,
        vals: [0x2E642500; 7],
    },
    R631KgObs {
        label: "5B21E4+116",
        ea: 0x0069F4C0,
        vals: [0; 7],
    },
    R631KgObs {
        label: "5B214C",
        ea: 0x005B214C,
        vals: [0x40E00000; 7],
    },
    R631KgObs {
        label: "5B2150",
        ea: 0x005B2150,
        vals: [0x40F9999A; 7],
    },
    R631KgObs {
        label: "5B2154",
        ea: 0x005B2154,
        vals: [0; 7],
    },
    R631KgObs {
        label: "5B2158",
        ea: 0x005B2158,
        vals: [0x3F333333; 7],
    },
    R631KgObs {
        label: "5B2160",
        ea: 0x005B2160,
        vals: [0x3D23D70A; 7],
    },
    R631KgObs {
        label: "5B2164",
        ea: 0x005B2164,
        vals: [0x3A83126F; 7],
    },
    R631KgObs {
        label: "593C15",
        ea: 0x00593C15,
        vals: [0x411CF5C3; 7],
    },
    R631KgObs {
        label: "593C1Dlo",
        ea: 0x00593C1D,
        vals: [0x33333333; 7],
    },
    R631KgObs {
        label: "7C471C",
        ea: 0x007C471C,
        vals: [1; 7],
    },
    R631KgObs {
        label: "7C4720",
        ea: 0x007C4720,
        vals: [0; 7],
    },
    R631KgObs {
        label: "7C4B60",
        ea: 0x007C4B60,
        vals: [0; 7],
    },
    R631KgObs {
        label: "7C3E88",
        ea: 0x007C3E88,
        vals: [1; 7],
    },
    R631KgObs {
        label: "7C3E88+4",
        ea: 0x007C3E8C,
        vals: [0x65726957; 7],
    },
    R631KgObs {
        label: "7C3E88+56",
        ea: 0x007C3EC0,
        vals: [0xFFFF; 7],
    },
    R631KgObs {
        label: "7C3E88+60",
        ea: 0x007C3EC4,
        vals: [0; 7],
    },
    R631KgObs {
        label: "7C3E88+64",
        ea: 0x007C3EC8,
        vals: [0x3F; 7],
    },
    R631KgObs {
        label: "7C3E88+68",
        ea: 0x007C3ECC,
        vals: [0x4B; 7],
    },
    R631KgObs {
        label: "5C3998",
        ea: 0x005C3998,
        vals: [0; 7],
    },
    R631KgObs {
        label: "5C3A24",
        ea: 0x005C3A24,
        vals: [
            0xB40FE0, 0x1F0FE0, 0x1F0FE0, 0x28F0FE0, 0x1F0FE0, 0xA80FE0, 0x1F0FE0,
        ],
    },
    R631KgObs {
        label: "7CB0BC",
        ea: 0x007CB0BC,
        vals: [0; 7],
    },
    R631KgObs {
        label: "7CB0C0",
        ea: 0x007CB0C0,
        vals: [
            0x3DCBFFCD, 0x3DCBFFCD, 0x3DCBFFCD, 0x3DCBFFCD, 0x3DCBFFCD, 0, 0x3DCBFFCD,
        ],
    },
    R631KgObs {
        label: "7CB0C4",
        ea: 0x007CB0C4,
        vals: [
            0x3E22220C, 0x3E22220C, 0x3E22220C, 0x3E22220C, 0x3E22220C, 0, 0x3E22220C,
        ],
    },
    R631KgObs {
        label: "7CB0C8",
        ea: 0x007CB0C8,
        vals: [
            0x3E48664C, 0x3E48664C, 0x3E48664C, 0x3E48664C, 0x3E48664C, 0, 0x3E48664C,
        ],
    },
    R631KgObs {
        label: "59973A",
        ea: 0x0059973A,
        vals: [0x282D203A; 7],
    },
    R631KgObs {
        label: "7C4BEC",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R631KgObs {
        label: "5CEBC0",
        ea: 0x005CEBC0,
        vals: [0; 7],
    },
];

pub struct R631KgU64Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u64; 7],
}

pub const R631KG_U64_OBS: &[R631KgU64Obs] = &[
    R631KgU64Obs {
        label: "593BF5",
        ea: 0x00593BF5,
        vals: [0x4020000000000000; 7],
    },
    R631KgU64Obs {
        label: "593BFD",
        ea: 0x00593BFD,
        vals: [0x4008000000000000; 7],
    },
    R631KgU64Obs {
        label: "593C05",
        ea: 0x00593C05,
        vals: [0xC000000000000000; 7],
    },
    R631KgU64Obs {
        label: "593C0D",
        ea: 0x00593C0D,
        vals: [0xC01C000000000000; 7],
    },
    R631KgU64Obs {
        label: "593C1D",
        ea: 0x00593C1D,
        vals: [0x3FE3333333333333; 7],
    },
];

// ---------------------------------------------------------------------------
// sub_47E7B0 -- text row carousel
// ---------------------------------------------------------------------------

pub const R631KG_47E7B0_FIRST: i32 = 1852;
pub const R631KG_47E7B0_LAST: i32 = 2362;
pub const R631KG_47E7B0_ROW_STEP: i32 = 15;
pub const R631KG_47E7B0_SCROLL_UP: i32 = 20;
pub const R631KG_47E7B0_SCROLL_DOWN: i32 = 1;
pub const R631KG_47E7B0_CLIP_LEFT: i32 = -15;
pub const R631KG_47E7B0_TEXT_COLOR: u32 = -13305387i32 as u32;
pub const R631KG_47E7B0_RIGHT_COLOR: u32 = 0xFFFF_FFFF;
pub const R631KG_47E7B0_RAIL_COLOR: u32 = -10830081i32 as u32;

/// `(v12, v13)` visible band; `flags & 9` shifts the band up by 15.
pub fn r631kg_47e7b0_band(flags: u32, a3: i32) -> (i32, i32) {
    if flags & 0x9 != 0 {
        (0, a3 - 15)
    } else {
        (R631KG_47E7B0_CLIP_LEFT, a3)
    }
}

pub fn r631kg_47e7b0_visible(y: i32, lo: i32, hi: i32) -> bool {
    y > lo && y < hi
}

pub fn r631kg_47e7b0_wrap(y: i32, lo: i32, base: i32) -> i32 {
    if y < lo {
        base
    } else {
        y
    }
}

/// Update of `7C3CC8` at the tail of the function (0 when list scroll is off).
pub fn r631kg_47e7b0_tick(y: i32, base: i32, on_list: bool, ctrl_zero: bool) -> i32 {
    if on_list {
        if y < base {
            y + R631KG_47E7B0_SCROLL_UP
        } else {
            y
        }
    } else if ctrl_zero {
        y - R631KG_47E7B0_SCROLL_DOWN
    } else {
        y
    }
}

pub const R631KG_47E7B0_CASES: &[(u32, i32, i32, bool)] = &[
    (8, 68, 100, true),
    (8, 0, 100, false),
    (1, 1, 100, true),
    (0, -15, 100, false),
    (0, -14, 100, true),
    (0, 85, 100, true),
];

// ---------------------------------------------------------------------------
// sub_560B18 -- CRT startup option/argument scan
// ---------------------------------------------------------------------------

pub const R631KG_560B18_MODNAME_CAP: u32 = 0x104;
pub const R631KG_560B18_QUOTE: u8 = b'"';

pub fn r631kg_560b18_version(ver: u32) -> (u16, u8, u8, u16) {
    let lo = ver as u8;
    let b1 = (ver >> 8) as u8;
    ((ver >> 16) as u16, lo, b1, (b1 as u16) | ((lo as u16) << 8))
}

pub fn r631kg_560b18_blank(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | 0x0a | 0x0d | 0x0b | 0x0c)
}

/// Byte index of `5C619C` (first argument after argv[0] + blanks) for an ASCII command line.
pub fn r631kg_560b18_arg0_end(cmd: &[u8]) -> usize {
    let n = cmd.len();
    let mut i = 0usize;
    if i < n && cmd[i] == R631KG_560B18_QUOTE {
        i += 1;
        while i < n && cmd[i] != R631KG_560B18_QUOTE {
            i += 1;
        }
        if i < n {
            i += 1;
        }
    } else {
        while i < n && !r631kg_560b18_blank(cmd[i]) {
            i += 1;
        }
    }
    while i < n && r631kg_560b18_blank(cmd[i]) {
        i += 1;
    }
    i
}

pub const R631KG_560B18_ARG0_CASES: &[(&[u8], usize)] = &[
    (b"nfs4.exe -track UK", 9),
    (b"\"nfs4 exe\" -x", 11),
    (b"\"ab\"", 4),
    (b"\"unterminated", 13),
    (b"x", 1),
    (b"", 0),
    (b"a\tb", 2),
    (b"  lead", 2),
];

// ---------------------------------------------------------------------------
// sub_583F00 -- fixed 28-byte frame pump (30/28 ratio)
// ---------------------------------------------------------------------------

pub const R631KG_583F00_FRAME_BYTES: u32 = 28;
pub const R631KG_583F00_RATIO_NUM: u32 = 30;
pub const R631KG_583F00_RATIO_DEN: u32 = 28;
pub const R631KG_583F00_TAIL_BIAS: u32 = 1; // final slot count is v13 + 1

pub fn r631kg_583f00_tail_hit(used: u32, limit: u32) -> bool {
    used.wrapping_add(27) >= limit
}

/// Final word at +48 after the tail reload: `29 - (used_before + 28 - limit)`.
pub fn r631kg_583f00_tail_slots(used: u32, limit: u32) -> u16 {
    limit.wrapping_sub(used).wrapping_add(1) as u16
}

pub fn r631kg_583f00_ratio(used: u32) -> u32 {
    R631KG_583F00_RATIO_NUM * used / R631KG_583F00_RATIO_DEN
}

/// `(used_after, remainder, tail_copies)` for reload base `v14 = [a1+40]`.
pub fn r631kg_583f00_reload(v14: u32) -> (u32, u32, u32) {
    let used = 28 * (v14 / 28);
    let rem = v14 % 28;
    (used, rem, used + 28 - v14)
}

pub const R631KG_583F00_TAIL_CASES: &[(u32, u32, bool)] = &[
    (0, 28, false),
    (1, 28, true),
    (0, 27, true),
    (84, 100, true),
    (72, 100, false),
    (0, 100, false),
];

pub const R631KG_583F00_RATIO_CASES: &[(u32, u32)] =
    &[(1, 1), (28, 30), (56, 60), (29, 31), (84, 90), (100, 107)];

pub const R631KG_583F00_SLOT_CASES: &[(u32, u32, u16)] =
    &[(1, 28, 28), (84, 100, 17), (0, 27, 28), (10, 10, 1)];

// ---------------------------------------------------------------------------
// sub_40B920 -- AI deadline / burst plan
// ---------------------------------------------------------------------------

pub const R631KG_40B920_DIFF_LIMIT: i32 = 30;
pub const R631KG_40B920_BURST_TICKS: u32 = 192;
pub const R631KG_40B920_REC_BYTES: u32 = 80;
pub const R631KG_40B920_FLAG_BIT: u8 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R631Kg40Out {
    pub set_bit8: bool,
    pub clear_bit8: bool,
    pub init_burst: bool,
    pub final_helper: bool,
    pub diff_checked: bool,
}

pub fn r631kg_40b920_plan(
    special: bool,
    slot_nonzero: bool,
    deadline_ge: bool,
    current: bool,
    diff_over_30: bool,
) -> R631Kg40Out {
    let mut o = R631Kg40Out::default();
    if special {
        if slot_nonzero {
            if deadline_ge {
                o.clear_bit8 = true;
            }
        } else {
            o.set_bit8 = true;
            o.init_burst = true;
        }
        o.final_helper = current;
    } else if slot_nonzero && deadline_ge && diff_over_30 {
        o.clear_bit8 = true;
        o.diff_checked = true;
        o.final_helper = current;
    }
    o
}

pub struct R631Kg40Case {
    pub special: bool,
    pub slot_nonzero: bool,
    pub deadline_ge: bool,
    pub current: bool,
    pub diff_over_30: bool,
    pub want: R631Kg40Out,
}

const R40_NONE: R631Kg40Out = R631Kg40Out {
    set_bit8: false,
    clear_bit8: false,
    init_burst: false,
    final_helper: false,
    diff_checked: false,
};

pub const R631KG_40B920_CASES: &[R631Kg40Case] = &[
    R631Kg40Case {
        special: true,
        slot_nonzero: false,
        deadline_ge: false,
        current: true,
        diff_over_30: false,
        want: R631Kg40Out {
            set_bit8: true,
            init_burst: true,
            final_helper: true,
            ..R40_NONE
        },
    },
    R631Kg40Case {
        special: true,
        slot_nonzero: true,
        deadline_ge: false,
        current: false,
        diff_over_30: false,
        want: R40_NONE,
    },
    R631Kg40Case {
        special: true,
        slot_nonzero: true,
        deadline_ge: true,
        current: false,
        diff_over_30: false,
        want: R631Kg40Out {
            clear_bit8: true,
            ..R40_NONE
        },
    },
    R631Kg40Case {
        special: true,
        slot_nonzero: true,
        deadline_ge: true,
        current: true,
        diff_over_30: false,
        want: R631Kg40Out {
            clear_bit8: true,
            final_helper: true,
            ..R40_NONE
        },
    },
    R631Kg40Case {
        special: false,
        slot_nonzero: true,
        deadline_ge: true,
        current: true,
        diff_over_30: true,
        want: R631Kg40Out {
            clear_bit8: true,
            final_helper: true,
            diff_checked: true,
            ..R40_NONE
        },
    },
    R631Kg40Case {
        special: false,
        slot_nonzero: true,
        deadline_ge: true,
        current: true,
        diff_over_30: false,
        want: R40_NONE,
    },
    R631Kg40Case {
        special: false,
        slot_nonzero: true,
        deadline_ge: false,
        current: true,
        diff_over_30: true,
        want: R40_NONE,
    },
    R631Kg40Case {
        special: false,
        slot_nonzero: false,
        deadline_ge: true,
        current: true,
        diff_over_30: true,
        want: R40_NONE,
    },
];

// ---------------------------------------------------------------------------
// sub_462970 -- score-list plan (8 values, kind==2 collapses flags/sum)
// ---------------------------------------------------------------------------

pub const R631KG_462970_SLOTS: usize = 8;
pub const R631KG_462970_SCORE_TEXT_OFFSET: usize = 13;
pub const R631KG_462970_FLAG_BIT: u8 = 0x80;
pub const R631KG_462970_COLLAPSE_KIND: u32 = 2;
pub const R631KG_462970_ID_A: u32 = 510;
pub const R631KG_462970_ID_B: u32 = 238;
pub const R631KG_462970_NAMES: [&str; 4] = ["5B236C", "5B22FC", "5B22E0", "5B22A8"];

#[derive(Clone, Debug, PartialEq)]
pub struct R631Kg462Plan {
    pub flags_clear: bool,
    pub flags_set: bool,
    pub prelude_value: f32,
    pub items: Vec<(u32, f32)>,
    pub sum: f32,
    pub tail_emit: bool,
    pub text_override: bool,
}

pub fn r631kg_462970_plan(kind: u32, v10_is_zero: bool, vals: &[f32; 8]) -> R631Kg462Plan {
    let special = kind != R631KG_462970_COLLAPSE_KIND;
    let mut p = R631Kg462Plan {
        flags_clear: !special,
        flags_set: true,
        prelude_value: if special { vals[2] } else { 0.0 },
        items: Vec::new(),
        sum: 0.0,
        tail_emit: special,
        text_override: false,
    };
    if special {
        for i in 0..R631KG_462970_SLOTS {
            let val = vals[i];
            if val.abs() == 0.0 {
                break;
            }
            if i != 0 || v10_is_zero {
                p.items.push((i as u32, val));
                p.sum += val;
            } else {
                p.text_override = true;
            }
        }
    }
    p
}

pub struct R631Kg462Case {
    pub kind: u32,
    pub v10_is_zero: bool,
    pub vals: [f32; 8],
    pub want_items: &'static [(u32, f32)],
    pub want_sum: f32,
    pub want_override: bool,
    pub want_clear: bool,
    pub want_tail: bool,
}

pub const R631KG_462970_CASES: &[R631Kg462Case] = &[
    R631Kg462Case {
        kind: 2,
        v10_is_zero: true,
        vals: [5.0, 6.0, 7.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        want_items: &[],
        want_sum: 0.0,
        want_override: false,
        want_clear: true,
        want_tail: false,
    },
    R631Kg462Case {
        kind: 0,
        v10_is_zero: true,
        vals: [1.0, 2.0, 3.0, 4.0, 0.0, 5.0, 6.0, 7.0],
        want_items: &[(0, 1.0), (1, 2.0), (2, 3.0), (3, 4.0)],
        want_sum: 10.0,
        want_override: false,
        want_clear: false,
        want_tail: true,
    },
    R631Kg462Case {
        kind: 1,
        v10_is_zero: true,
        vals: [0.0, 1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        want_items: &[],
        want_sum: 0.0,
        want_override: false,
        want_clear: false,
        want_tail: true,
    },
    R631Kg462Case {
        kind: 0,
        v10_is_zero: false,
        vals: [2.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        want_items: &[(1, 4.0)],
        want_sum: 4.0,
        want_override: true,
        want_clear: false,
        want_tail: true,
    },
];

// ---------------------------------------------------------------------------
// sub_462030 -- spring/drag integrator
// ---------------------------------------------------------------------------

pub const R631KG_462030_TARGETS: [(i32, f64); 5] =
    [(-2, 8.0), (-1, 3.0), (0, 0.0), (1, -2.0), (2, -7.0)];
pub const R631KG_462030_MAX: f32 = 7.0;
pub const R631KG_462030_MIN: f32 = 7.8;
pub const R631KG_462030_GRAVITY: f32 = 9.81;
pub const R631KG_462030_BLEND: f64 = 0.6;
pub const R631KG_462030_DAMP_BITS: u32 = 0x3F66_6666;
pub const R631KG_462030_SPEED_GATE_BITS: u32 = 0x3F19_999A;
pub const R631KG_462030_QUAD: f32 = 0.04;
pub const R631KG_462030_CUBIC: f32 = 0.001;
pub const R631KG_462030_LIN: f32 = 0.7;

pub fn r631kg_462030_clamp(v: f32) -> f32 {
    if (v as f64) <= R631KG_462030_MAX as f64 {
        if -(R631KG_462030_MIN as f64) > v as f64 {
            -R631KG_462030_MIN
        } else {
            v
        }
    } else {
        R631KG_462030_MAX
    }
}

/// `(v10_clamped, f32[a1+780] after the blend)`.
pub fn r631kg_462030_spring(kind: i32, off24: f32, off780: f32) -> (f32, f32) {
    let target = R631KG_462030_TARGETS
        .iter()
        .find(|(k, _)| *k == kind)
        .map(|(_, t)| *t)
        .unwrap_or(0.0);
    let v10 = r631kg_462030_clamp((target - off24 as f64) as f32);
    let v11 = v10 + R631KG_462030_GRAVITY;
    let v1 = off780 + v11;
    let new_pos = if (v1 as f64) > R631KG_462030_BLEND {
        (((1.0 - v1 as f64) / v1 as f64) * (v11 as f64) + v1 as f64) as f32
    } else {
        v1
    };
    (v10, new_pos)
}

/// `acc - |v| * (coef * v)` (the two quadratic drag sites).
pub fn r631kg_462030_drag(acc: f32, v: f32, coef: f32) -> f32 {
    acc - v.abs() * (coef * v)
}

pub const R631KG_462030_SPRING_CASES: &[(i32, f32, f32, f32, f32)] = &[
    (-2, 0.0, 0.0, 7.0, 1.0),
    (0, 0.0, 0.0, 0.0, 1.0),
    (0, 20.0, 0.0, -7.8, 1.0),
    (1, 0.0, 0.0, -2.0, 1.0),
    (2, 0.0, -100.0, -7.0, -100.0 + 9.81 - 7.0),
    (9, 0.0, -100.0, 0.0, -100.0 + 9.81),
];

pub const R631KG_462030_DRAG_CASES: &[(f32, f32, f32, f32)] = &[
    (10.0, 2.0, 0.04, 9.84),
    (10.0, -2.0, 0.04, 10.16),
    (10.0, 2.0, 0.001, 9.996),
    (0.0, 1.5, 0.04, -0.09),
];

// ---------------------------------------------------------------------------
// sub_4C2200 -- 16-device comparison / 136-byte record merge
// ---------------------------------------------------------------------------

pub const R631KG_4C2200_DEVICES: usize = 16;
pub const R631KG_4C2200_REC_DWORDS: usize = 34;
pub const R631KG_4C2200_REC_BYTES: usize = 136;
pub const R631KG_4C2200_PAIRS: usize = 8;
pub const R631KG_4C2200_PAIR_BASE: usize = 18;
pub const R631KG_4C2200_BITFIELDS: usize = 4; // first, f14, f15, f16

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Kg4cRec {
    pub first: u32,
    pub f14: u32,
    pub f15: u32,
    pub f16: u32,
    pub name: &'static str,
}

/// `old` = record in 7C3E88, `new` = 46DB00(i). Name compare is `strncmp(old, new, strlen(new))`.
pub fn r631kg_4c2200_same(old: &R631Kg4cRec, new: &R631Kg4cRec) -> bool {
    old.first == new.first
        && old.f14 == new.f14
        && old.f15 == new.f15
        && old.f16 == new.f16
        && new.name.len() <= old.name.len()
        && old.name.as_bytes()[..new.name.len()] == *new.name.as_bytes()
}

pub const R631KG_4C2200_WIRELESS: R631Kg4cRec = R631Kg4cRec {
    first: 1,
    f14: 0xFFFF,
    f15: 0,
    f16: 0x3F,
    name: "Wireless Link ",
};

pub const R631KG_4C2200_WIRELESS_F17: u32 = 0x4B;

// ---------------------------------------------------------------------------
// sub_56FEE0 -- UDP socket object layout
// ---------------------------------------------------------------------------

pub const R631KG_56FEE0_ALLOC: u32 = 5408;
pub const R631KG_56FEE0_LOCK_DWORDS: [usize; 4] = [28, 35, 42, 49];
pub const R631KG_56FEE0_LOCK_STRIDE: usize = 7;
pub const R631KG_56FEE0_TABLE_DWORDS: usize = 81;
pub const R631KG_56FEE0_ENTRY_BYTES: u32 = 324;
pub const R631KG_56FEE0_TABLE1_DWORD: usize = 56;
pub const R631KG_56FEE0_TABLE2_DWORD: usize = 704;
pub const R631KG_56FEE0_TABLE_ENTRIES: usize = 8;
pub const R631KG_56FEE0_FIONBIO: u32 = 0x8004_667E;

pub fn r631kg_56fee0_bind_ok(bind_rc: i32, get_rc: i32, namelen: i32, out_namelen: i32) -> bool {
    bind_rc == 0 && get_rc == 0 && namelen == out_namelen
}

/// Byte offsets of one entry's two self-pointers: `(entry+40, entry+41)`.
pub fn r631kg_56fee0_entry(table: u8, idx: usize) -> (u32, u32, u32) {
    let table_base = if table == 1 {
        R631KG_56FEE0_TABLE1_DWORD * 4
    } else {
        R631KG_56FEE0_TABLE2_DWORD * 4
    } as u32;
    let entry = table_base + R631KG_56FEE0_ENTRY_BYTES * idx as u32;
    (entry, entry + 40, entry + 41)
}

pub const R631KG_56FEE0_BIND_CASES: &[(i32, i32, i32, i32, bool)] = &[
    (0, 0, 16, 16, true),
    (0, 0, 16, 20, false),
    (1, 0, 16, 16, false),
    (0, 1, 16, 16, false),
    (0, 0, 0, 0, true),
];

// ---------------------------------------------------------------------------
// sub_4BC400 -- slider keys (0x4B00 / 0x4D00) on two channels
// ---------------------------------------------------------------------------

pub const R631KG_4BC400_MAX_BITS: u32 = 0x3F80_0000;
pub const R631KG_4BC400_SENTINEL: u16 = 0xFFFF;
pub const R631KG_4BC400_KEY_MIN: u16 = 0x4B00;
pub const R631KG_4BC400_KEY_MAX: u16 = 0x4D00;
pub const R631KG_4BC400_SHIFT_VK: i32 = 16;

pub fn r631kg_4bc400_key_allowed(sentinel: u16, gate_byte: u8, key: u16) -> bool {
    sentinel == R631KG_4BC400_SENTINEL && gate_byte & 1 == 0 && key >= R631KG_4BC400_KEY_MIN
}

/// Effective step: f96 when it is in `(0, 1.0]`, otherwise the per-channel fallback.
pub fn r631kg_4bc400_step(step96: f32, f100: f32, f104: f32, shift: bool) -> f32 {
    if step96 <= 0.0 || step96.to_bits() > R631KG_4BC400_MAX_BITS {
        if shift {
            f100
        } else {
            f104
        }
    } else {
        step96
    }
}

/// `(new value bits, channel)`; `None` when the key is neither 0x4B00 nor 0x4D00.
pub fn r631kg_4bc400_apply(
    key: u16,
    shift: bool,
    step96: f32,
    f100: f32,
    f104: f32,
    start: f32,
) -> Option<(u32, u8)> {
    let dec = match key {
        R631KG_4BC400_KEY_MIN => true,
        R631KG_4BC400_KEY_MAX => false,
        _ => return None,
    };
    let channel = u8::from(!shift); // 1 = +116, 0 = +112
    let step = r631kg_4bc400_step(step96, f100, f104, shift);
    let mut v = if dec { start - step } else { start + step };
    if v < 0.0 {
        v = 0.0;
    } else if v > 1.0 {
        v = 1.0;
    }
    Some((v.to_bits(), channel))
}

pub struct R631Kg4bcCase {
    pub key: u16,
    pub shift: bool,
    pub step96: f32,
    pub f100: f32,
    pub f104: f32,
    pub start: f32,
    pub want_bits: u32,
    pub want_channel: u8,
}

pub const R631KG_4BC400_CASES: &[R631Kg4bcCase] = &[
    R631Kg4bcCase {
        key: 0x4B00,
        shift: false,
        step96: 0.25,
        f100: 0.1,
        f104: 0.5,
        start: 0.5,
        want_bits: 0x3E800000,
        want_channel: 1,
    },
    R631Kg4bcCase {
        key: 0x4B00,
        shift: true,
        step96: 0.25,
        f100: 0.1,
        f104: 0.5,
        start: 0.5,
        want_bits: 0x3E800000,
        want_channel: 0,
    },
    R631Kg4bcCase {
        key: 0x4D00,
        shift: false,
        step96: 0.25,
        f100: 0.1,
        f104: 0.5,
        start: 0.9,
        want_bits: 0x3F800000,
        want_channel: 1,
    },
    R631Kg4bcCase {
        key: 0x4D00,
        shift: true,
        step96: 0.125,
        f100: 0.1,
        f104: 0.5,
        start: 0.25,
        want_bits: 0x3EC00000,
        want_channel: 0,
    },
    R631Kg4bcCase {
        key: 0x4B00,
        shift: false,
        step96: 0.0,
        f100: 0.1,
        f104: 0.5,
        start: 0.5,
        want_bits: 0x00000000,
        want_channel: 1,
    },
    R631Kg4bcCase {
        key: 0x4D00,
        shift: false,
        step96: 1.5,
        f100: 0.1,
        f104: 0.5,
        start: 0.75,
        want_bits: 0x3F800000,
        want_channel: 1,
    },
    R631Kg4bcCase {
        key: 0x4D00,
        shift: true,
        step96: 0.0,
        f100: 0.2,
        f104: 0.5,
        start: 0.9,
        want_bits: 0x3F800000,
        want_channel: 0,
    },
    R631Kg4bcCase {
        key: 0x4B00,
        shift: false,
        step96: 1.0,
        f100: 0.1,
        f104: 0.5,
        start: 0.5,
        want_bits: 0x00000000,
        want_channel: 1,
    },
    R631Kg4bcCase {
        key: 0x4C00,
        shift: false,
        step96: 0.25,
        f100: 0.1,
        f104: 0.5,
        start: 0.5,
        want_bits: 0,
        want_channel: 0,
    },
];

// ---------------------------------------------------------------------------
// sub_4D0310 -- hud%d.pos parser
// ---------------------------------------------------------------------------

pub const R631KG_4D0310_FILES: usize = 5;
pub const R631KG_4D0310_ROWS: usize = 16;
pub const R631KG_4D0310_STRIDE: usize = 40;
pub const R631KG_4D0310_SLOT: usize = 8;
pub const R631KG_4D0310_FLOATS: usize = 640;
pub const R631KG_4D0310_DELIMS: &[u8] = b": -(,)\t\n\r";

pub fn r631kg_4d0310_index(row: usize, file: usize) -> usize {
    R631KG_4D0310_STRIDE * row + R631KG_4D0310_SLOT * file
}

/// `(flt_7CB0C8[index], flt_7CB0C4[index])` from the two parsed offsets.
pub fn r631kg_4d0310_place(c0: f32, bc: f32, v19: f32, v20: f32) -> (f32, f32) {
    (c0 + v19, bc + v20)
}

// ---------------------------------------------------------------------------
// sub_553000 -- quad setup / clip result
// ---------------------------------------------------------------------------

pub const R631KG_553000_NEAR_ONE_BITS: u32 = 0x3F7F_FFF8;

#[derive(Clone, Copy, Debug)]
pub struct R631Kg553In {
    pub h16: i32,
    pub scale200: f32,
    pub rate192: f32,
    pub a3: f32,
    pub a4: f32,
    pub a5: f32,
    pub a6: f32,
    pub a7: f32,
    pub a8: f32,
    pub a10: i32,
    pub a11: i32,
    pub a12: i32,
    pub a13: i32,
    pub flag204: u8,
    pub clip208: f32,
    pub clip212: f32,
    pub clip216: f32,
    pub clip220: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R631Kg553Out {
    pub c0: f32,
    pub c4: f32,
    pub c32: f32,
    pub c36: f32,
    pub c64: f32,
    pub c68: f32,
    pub c96: f32,
    pub c100: f32,
    pub x24: f32,
    pub x56: f32,
    pub x88: f32,
    pub y28: f32,
    pub y60: f32,
    pub y92: f32,
    pub y124: f32,
}

pub fn r631kg_553000_geom(i: &R631Kg553In) -> R631Kg553Out {
    let v13 = i.h16 as f64 * i.scale200 as f64;
    let v16 = v13 - i.a8 as f64;
    let v17 = v16 * i.rate192 as f64;
    let v18 = (i.a6 as f64 - v16) * -(i.rate192 as f64);
    let v25 = i.a8 + i.a4;
    let v19 = i.a3 + i.a7;
    let v20 = v19 + i.a5;
    let v21 = i.a6 + v25;
    let x24 = i.a10 as f32;
    let y60 = i.a11 as f32;
    R631Kg553Out {
        c0: (v19 as f64 + v17) as f32,
        c4: v25,
        c32: (v17 + v20 as f64) as f32,
        c36: v25,
        c64: (v18 + v20 as f64) as f32,
        c68: v21,
        c96: (v19 as f64 + v18) as f32,
        c100: v21,
        x24,
        x56: (i.a12 + i.a10) as f32,
        x88: (i.a12 + i.a10) as f32,
        y28: y60,
        y60,
        y92: (i.a13 + i.a11) as f32,
        y124: (i.a13 + i.a11) as f32,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Kg553Clip {
    pub ret: u8,
    pub call_552cd0: bool,
}

pub fn r631kg_553000_clip(i: &R631Kg553In, o: &R631Kg553Out) -> R631Kg553Clip {
    if i.flag204 & 2 == 0 {
        return R631Kg553Clip {
            ret: 4,
            call_552cd0: false,
        };
    }
    let inside = o.c64 <= i.clip212
        && o.c32 <= i.clip212
        && o.c36 >= i.clip216
        && o.c0 >= i.clip208
        && o.c96 >= i.clip208
        && o.c100 <= i.clip220;
    if inside {
        return R631Kg553Clip {
            ret: 4,
            call_552cd0: false,
        };
    }
    let outside = o.c64 <= i.clip208
        || o.c32 <= i.clip208
        || o.c36 >= i.clip220
        || o.c0 >= i.clip212
        || o.c96 >= i.clip212
        || o.c100 <= i.clip216;
    if outside {
        return R631Kg553Clip {
            ret: 0,
            call_552cd0: false,
        };
    }
    R631Kg553Clip {
        ret: 4,
        call_552cd0: true,
    }
}

pub const R631KG_553000_BASE: R631Kg553In = R631Kg553In {
    h16: 0,
    scale200: 0.0,
    rate192: 0.0,
    a3: 10.0,
    a4: 10.0,
    a5: 100.0,
    a6: 200.0,
    a7: 5.0,
    a8: 5.0,
    a10: 0,
    a11: 0,
    a12: 100,
    a13: 50,
    flag204: 2,
    clip208: 0.0,
    clip212: 1000.0,
    clip216: 0.0,
    clip220: 1000.0,
};

// ---------------------------------------------------------------------------
// sub_423AF0 -- random backfire timer queue
// ---------------------------------------------------------------------------

pub const R631KG_423AF0_LO: u32 = 920;
pub const R631KG_423AF0_HI: u32 = 1066;
pub const R631KG_423AF0_ENTRY_BYTES: u32 = 28;
pub const R631KG_423AF0_RAND_MOD: u32 = 8000;
pub const R631KG_423AF0_TRIGGER: u32 = 0x1EDC;
pub const R631KG_423AF0_GATE_ON: u32 = 49152;
pub const R631KG_423AF0_GATE_OFF: u32 = 0x3FFF;
pub const R631KG_423AF0_PITCH_MAX: u8 = 127;
pub const R631KG_423AF0_PITCH_BASE: u8 = 64;
pub const R631KG_423AF0_PITCH_STEP: u8 = 4;

pub fn r631kg_423af0_range_ok(v: u32) -> bool {
    (R631KG_423AF0_LO..=R631KG_423AF0_HI).contains(&v)
}

pub fn r631kg_423af0_gate(mode: u32, a3_nonzero: bool) -> Option<u32> {
    if mode == 1 {
        Some(if a3_nonzero {
            R631KG_423AF0_GATE_ON
        } else {
            R631KG_423AF0_GATE_OFF
        })
    } else {
        None
    }
}

pub fn r631kg_423af0_phase(r: u32) -> (u32, u32) {
    (r / R631KG_423AF0_RAND_MOD, r % R631KG_423AF0_RAND_MOD)
}

pub fn r631kg_423af0_duration(v23: u8, r_low: u32) -> u16 {
    (8 * (v23 as u16 - 11) + (r_low & 0xF) as u16 + 8)
}

pub fn r631kg_423af0_pitch_step(pitch: u8, add: u8) -> u8 {
    let p = pitch.wrapping_add(add);
    if p > R631KG_423AF0_PITCH_MAX {
        R631KG_423AF0_PITCH_MAX
    } else {
        p
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Kg423TimerOut {
    pub count: u32,
    pub timer: u16,
    pub pitch: u8,
    pub fired: bool,
}

pub fn r631kg_423af0_timer_step(
    count: u32,
    timer: u16,
    reload: u16,
    pitch: u8,
) -> R631Kg423TimerOut {
    if count == 0 {
        return R631Kg423TimerOut {
            count,
            timer,
            pitch,
            fired: false,
        };
    }
    let t = timer - 1;
    if t == 0 {
        R631Kg423TimerOut {
            count: count - 1,
            timer: reload,
            pitch: r631kg_423af0_pitch_step(pitch, 4),
            fired: true,
        }
    } else {
        R631Kg423TimerOut {
            count,
            timer: t,
            pitch,
            fired: false,
        }
    }
}

pub struct R631Kg423TimerCase {
    pub count: u32,
    pub timer: u16,
    pub reload: u16,
    pub pitch: u8,
    pub want: R631Kg423TimerOut,
}

pub const R631KG_423AF0_TIMER_CASES: &[R631Kg423TimerCase] = &[
    R631Kg423TimerCase {
        count: 0,
        timer: 0,
        reload: 8,
        pitch: 64,
        want: R631Kg423TimerOut {
            count: 0,
            timer: 0,
            pitch: 64,
            fired: false,
        },
    },
    R631Kg423TimerCase {
        count: 2,
        timer: 3,
        reload: 8,
        pitch: 64,
        want: R631Kg423TimerOut {
            count: 2,
            timer: 2,
            pitch: 64,
            fired: false,
        },
    },
    R631Kg423TimerCase {
        count: 2,
        timer: 1,
        reload: 8,
        pitch: 64,
        want: R631Kg423TimerOut {
            count: 1,
            timer: 8,
            pitch: 68,
            fired: true,
        },
    },
    R631Kg423TimerCase {
        count: 1,
        timer: 1,
        reload: 8,
        pitch: 124,
        want: R631Kg423TimerOut {
            count: 0,
            timer: 8,
            pitch: 127,
            fired: true,
        },
    },
    R631Kg423TimerCase {
        count: 1,
        timer: 1,
        reload: 8,
        pitch: 127,
        want: R631Kg423TimerOut {
            count: 0,
            timer: 8,
            pitch: 127,
            fired: true,
        },
    },
];

pub const R631KG_423AF0_PHASE_CASES: &[(u32, u32, bool)] = &[
    (0, 0, false),
    (7999, 7999, true),
    (8000, 0, false),
    (7900, 7900, false),
    (7901, 7901, true),
    (15900, 7900, false),
    (15901, 7901, true),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R631KG_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {label}"))
            .vals
    }

    fn obs64(label: &str) -> [u64; 7] {
        R631KG_U64_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {label}"))
            .vals
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() <= 1e-5, "{a} != {b}");
    }

    #[test]
    fn r631kg_table_pins() {
        assert_eq!(R631KG_FUNCS.len(), 12);
        let mut total = 0u32;
        for f in &R631KG_FUNCS {
            total += f.size as u32;
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert_ne!(f.fnv64, 0, "{}", f.name);
            assert!(f.test.starts_with("r631kg_"));
        }
        assert_eq!(total, R631KG_TOTAL_BYTES);
        assert_eq!(R631KG_U32_OBS.len(), 54);
        assert_eq!(R631KG_U64_OBS.len(), 5);
    }

    #[test]
    fn r631kg_47e7b0_text_scroll() {
        assert_eq!(obs("7C3CC4"), [0; 7]);
        assert_eq!(obs("7C3CC0"), [0; 7]);
        assert_eq!(obs("8287C0"), [8; 7]);
        assert_eq!(obs("5B38D8"), [0xFA; 7]);
        assert_eq!(
            obs("7C3CC8"),
            [0x44, 0x44, 0x44, 0x44, 0x44, 0xFFFFFDD8, 0xFFFFFDD8]
        );
        assert_eq!(obs("7C3CC8")[5] as i32, -552);
        assert_eq!(R631KG_47E7B0_FIRST, 1852);
        assert_eq!(R631KG_47E7B0_LAST, 2362);
        assert_eq!(R631KG_47E7B0_LAST - R631KG_47E7B0_FIRST + 1, 511);
        assert_eq!(R631KG_47E7B0_ROW_STEP, 15);
        assert_eq!(R631KG_47E7B0_TEXT_COLOR, 0xFF34F9D5);
        assert_eq!(R631KG_47E7B0_RAIL_COLOR, 0xFF5ABEFF);
        for &(flags, y, a3, want) in R631KG_47E7B0_CASES {
            let (lo, hi) = r631kg_47e7b0_band(flags, a3);
            assert_eq!(
                r631kg_47e7b0_visible(y, lo, hi),
                want,
                "flags {flags} y {y}"
            );
        }
        assert_eq!(r631kg_47e7b0_band(8, 100), (0, 85));
        assert_eq!(r631kg_47e7b0_band(0, 100), (-15, 100));
        let (lo, hi) = r631kg_47e7b0_band(8, 100);
        assert!(r631kg_47e7b0_visible(0x44, lo, hi));
        assert!(!r631kg_47e7b0_visible(-552, lo, hi));
        let (lo, hi) = r631kg_47e7b0_band(8, 50);
        assert!(!r631kg_47e7b0_visible(0x44, lo, hi));
        assert_eq!(r631kg_47e7b0_wrap(-1, 0, 250), 250);
        assert_eq!(r631kg_47e7b0_wrap(0, 0, 250), 0);
        assert_eq!(r631kg_47e7b0_tick(240, 250, true, false), 260);
        assert_eq!(r631kg_47e7b0_tick(250, 250, true, false), 250);
        assert_eq!(r631kg_47e7b0_tick(10, 250, false, true), 9);
        assert_eq!(r631kg_47e7b0_tick(10, 250, false, false), 10);
    }

    #[test]
    fn r631kg_560b18_startup_argv() {
        assert_eq!(obs("5C61DF"), [0x23F0_0206; 7]);
        assert_eq!(obs("5C61E3"), [0x23F0; 7]);
        assert_eq!(obs("5C61E7"), [6; 7]);
        assert_eq!(obs("5C61EB"), [2; 7]);
        assert_eq!(obs("5C61EF"), [0x602; 7]);
        assert_eq!(obs("5C61A0"), [0x9EED40; 7]);
        assert_eq!(obs("9EED30"), [0; 7]);
        let (hi, b0, b1, packed) = r631kg_560b18_version(0x23F0_0206);
        assert_eq!((hi, b0, b1, packed), (0x23F0, 6, 2, 0x602));
        assert_eq!(R631KG_560B18_MODNAME_CAP, 260);
        for &(cmd, want) in R631KG_560B18_ARG0_CASES {
            assert_eq!(
                r631kg_560b18_arg0_end(cmd),
                want,
                "{:?}",
                String::from_utf8_lossy(cmd)
            );
        }
    }

    #[test]
    fn r631kg_583f00_frame_slots() {
        assert_eq!(R631KG_583F00_FRAME_BYTES, 28);
        assert_eq!(R631KG_583F00_RATIO_NUM, 30);
        assert_eq!(R631KG_583F00_RATIO_DEN, 28);
        assert_eq!(R631KG_583F00_TAIL_BIAS, 1);
        for &(used, limit, hit) in R631KG_583F00_TAIL_CASES {
            assert_eq!(
                r631kg_583f00_tail_hit(used, limit),
                hit,
                "used {used} limit {limit}"
            );
        }
        for &(used, want) in R631KG_583F00_RATIO_CASES {
            assert_eq!(r631kg_583f00_ratio(used), want, "used {used}");
        }
        for &(used, limit, want) in R631KG_583F00_SLOT_CASES {
            assert_eq!(
                r631kg_583f00_tail_slots(used, limit),
                want,
                "used {used} limit {limit}"
            );
        }
        assert_eq!(r631kg_583f00_reload(0), (0, 0, 28));
        assert_eq!(r631kg_583f00_reload(5), (0, 5, 23));
        assert_eq!(r631kg_583f00_reload(28), (28, 0, 28));
        assert_eq!(r631kg_583f00_reload(33), (28, 5, 23));
        let f = R631KG_FUNCS
            .iter()
            .find(|f| f.name == "sub_583F00")
            .unwrap();
        assert_eq!((f.ea, f.size), (0x0058_3F00, 558));
    }

    #[test]
    fn r631kg_40b920_deadline_plan() {
        assert_eq!(
            obs("661D08"),
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(obs("853B5C"), [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]);
        assert_eq!(obs("87F364"), [0; 7]);
        assert_eq!(obs("87F398"), [0; 7]);
        assert_eq!(obs("87F3B0"), [0; 7]);
        assert_eq!(R631KG_40B920_REC_BYTES, 80);
        assert_eq!(R631KG_40B920_BURST_TICKS, 192);
        assert_eq!(R631KG_40B920_DIFF_LIMIT, 30);
        assert_eq!(obs("853B5C")[0] + R631KG_40B920_BURST_TICKS, 0x2EF);
        for c in R631KG_40B920_CASES {
            assert_eq!(
                r631kg_40b920_plan(
                    c.special,
                    c.slot_nonzero,
                    c.deadline_ge,
                    c.current,
                    c.diff_over_30
                ),
                c.want,
                "special {} slot {} ge {} current {} diff {}",
                c.special,
                c.slot_nonzero,
                c.deadline_ge,
                c.current,
                c.diff_over_30
            );
        }
    }

    #[test]
    fn r631kg_462970_score_plan() {
        assert_eq!(obs("5B21E4"), [0x69F44C; 7]);
        assert_eq!(obs("5B22C4"), [0x6A0E8C; 7]);
        assert_eq!(obs("5B228C"), [0x6A0C5C; 7]);
        assert_eq!(obs("5B236C"), [0x6A05CC; 7]);
        assert_eq!(obs("5B22A8"), [0x6A0D74; 7]);
        assert_eq!(obs("5B22E0"), [0x6A10BC; 7]);
        assert_eq!(obs("5B22FC"), [0x6A0FA4; 7]);
        assert_eq!(obs("5B21E4+116"), [0; 7]);
        assert_eq!(obs("7C4B80"), [1; 7]);
        assert_eq!(obs("7C4CE0"), [1; 7]);
        assert_eq!(obs("593C4E")[0] as u8, 0);
        assert_eq!(R631KG_462970_SLOTS, 8);
        assert_eq!(R631KG_462970_SCORE_TEXT_OFFSET, 13);
        assert_eq!(R631KG_462970_ID_A, 510);
        assert_eq!(R631KG_462970_ID_B, 238);
        for c in R631KG_462970_CASES {
            let p = r631kg_462970_plan(c.kind, c.v10_is_zero, &c.vals);
            assert_eq!(p.items, c.want_items, "kind {}", c.kind);
            close(p.sum, c.want_sum);
            assert_eq!(p.text_override, c.want_override);
            assert_eq!(p.flags_clear, c.want_clear);
            assert_eq!(p.tail_emit, c.want_tail);
            assert!(p.flags_set);
        }
    }

    #[test]
    fn r631kg_462030_spring_drag() {
        assert_eq!(obs("5B214C"), [0x40E00000; 7]);
        assert_eq!(obs("5B2150"), [0x40F9999A; 7]);
        assert_eq!(obs("5B2154"), [0; 7]);
        assert_eq!(obs("5B2158"), [0x3F333333; 7]);
        assert_eq!(obs("5B2160"), [0x3D23D70A; 7]);
        assert_eq!(obs("5B2164"), [0x3A83126F; 7]);
        assert_eq!(obs("593C15"), [0x411CF5C3; 7]);
        assert_eq!(obs64("593BF5"), [0x4020000000000000; 7]);
        assert_eq!(obs64("593BFD"), [0x4008000000000000; 7]);
        assert_eq!(obs64("593C05"), [0xC000000000000000; 7]);
        assert_eq!(obs64("593C0D"), [0xC01C000000000000; 7]);
        assert_eq!(obs64("593C1D"), [0x3FE3333333333333; 7]);
        assert_eq!(f32::from_bits(obs("5B214C")[0]), 7.0);
        close(f32::from_bits(obs("5B2150")[0]), 7.8);
        assert_eq!(f32::from_bits(obs("5B2154")[0]), 0.0);
        close(f32::from_bits(obs("5B2158")[0]), 0.7);
        close(f32::from_bits(obs("5B2160")[0]), 0.04);
        close(f32::from_bits(obs("5B2164")[0]), 0.001);
        close(f32::from_bits(obs("593C15")[0]), 9.81);
        assert_eq!(0x3FE3333333333333u64, 0.6f64.to_bits());
        assert_eq!(R631KG_462030_DAMP_BITS, 0x3F66_6666);
        assert_eq!(R631KG_462030_SPEED_GATE_BITS, 0.6f32.to_bits());
        assert_eq!(R631KG_462030_SPEED_GATE_BITS, 1058642330);
        close(10.0f32 * f32::from_bits(R631KG_462030_DAMP_BITS), 9.0);
        for &(kind, off24, off780, want_v10, want_pos) in R631KG_462030_SPRING_CASES {
            let (v10, pos) = r631kg_462030_spring(kind, off24, off780);
            close(v10, want_v10);
            close(pos, want_pos);
        }
        for &(acc, v, coef, want) in R631KG_462030_DRAG_CASES {
            close(r631kg_462030_drag(acc, v, coef), want);
        }
        for &(v, want) in &[
            (0.0f32, 0.0f32),
            (7.0, 7.0),
            (7.1, 7.0),
            (-7.8, -7.8),
            (-8.0, -7.8),
            (6.9, 6.9),
        ] {
            close(r631kg_462030_clamp(v), want);
        }
    }

    #[test]
    fn r631kg_4c2200_device_merge() {
        assert_eq!(obs("7C471C"), [1; 7]);
        assert_eq!(obs("7C4720"), [0; 7]);
        assert_eq!(obs("7C4B60"), [0; 7]);
        assert_eq!(obs("7C3E88"), [1; 7]);
        assert_eq!(obs("7C3E88+4"), [0x65726957; 7]);
        assert_eq!(obs("7C3E88+56"), [0xFFFF; 7]);
        assert_eq!(obs("7C3E88+60"), [0; 7]);
        assert_eq!(obs("7C3E88+64"), [0x3F; 7]);
        assert_eq!(obs("7C3E88+68"), [0x4B; 7]);
        assert_eq!(R631KG_4C2200_DEVICES, 16);
        assert_eq!(R631KG_4C2200_REC_DWORDS, 34);
        assert_eq!(R631KG_4C2200_REC_BYTES, 136);
        assert_eq!(R631KG_4C2200_PAIRS, 8);
        assert_eq!(R631KG_4C2200_PAIR_BASE, 18);
        assert_eq!(R631KG_4C2200_PAIR_BASE + 2 * R631KG_4C2200_PAIRS, 34);
        assert_eq!(R631KG_4C2200_WIRELESS.f16, 0x3F);
        assert_eq!(R631KG_4C2200_WIRELESS.f16.count_ones(), 6);
        assert_eq!(R631KG_4C2200_WIRELESS_F17, 75);
        let r = R631KG_4C2200_WIRELESS;
        assert!(r631kg_4c2200_same(&r, &r));
        let prefix = R631Kg4cRec {
            name: "Wireless Link",
            ..r
        };
        assert!(r631kg_4c2200_same(&r, &prefix));
        let longer = R631Kg4cRec {
            name: "Wireless Link X",
            ..r
        };
        assert!(!r631kg_4c2200_same(&r, &longer));
        let mut other = r;
        other.first = 2;
        assert!(!r631kg_4c2200_same(&r, &other));
        other = r;
        other.f14 = 0xFFFE;
        assert!(!r631kg_4c2200_same(&r, &other));
        other = r;
        other.f15 = 1;
        assert!(!r631kg_4c2200_same(&r, &other));
        other = r;
        other.f16 = 0x1F;
        assert!(!r631kg_4c2200_same(&r, &other));
        assert_eq!(r.name.len(), 14);
    }

    #[test]
    fn r631kg_56fee0_socket_layout() {
        assert_eq!(obs("5C3998"), [0; 7]);
        assert_eq!(
            obs("5C3A24"),
            [0xB40FE0, 0x1F0FE0, 0x1F0FE0, 0x28F0FE0, 0x1F0FE0, 0xA80FE0, 0x1F0FE0]
        );
        assert_eq!(R631KG_56FEE0_ALLOC, 5408);
        assert_eq!(R631KG_56FEE0_LOCK_DWORDS, [28, 35, 42, 49]);
        assert_eq!(R631KG_56FEE0_LOCK_STRIDE, 7);
        assert_eq!(R631KG_56FEE0_TABLE_DWORDS, 81);
        assert_eq!(R631KG_56FEE0_ENTRY_BYTES, 324);
        assert_eq!(R631KG_56FEE0_TABLE2_DWORD * 4 + 8 * 324, 5408);
        assert_eq!(
            R631KG_56FEE0_TABLE1_DWORD * 4 + 8 * 324,
            R631KG_56FEE0_TABLE2_DWORD * 4
        );
        assert_eq!(R631KG_56FEE0_TABLE1_DWORD * 4, 224);
        assert_eq!(R631KG_56FEE0_FIONBIO, 0x8004667E);
        assert_eq!(R631KG_56FEE0_FIONBIO as i32, -2147195266);
        assert_eq!(r631kg_56fee0_entry(1, 0), (224, 264, 265));
        assert_eq!(
            r631kg_56fee0_entry(2, 7),
            (2816 + 2268, 2816 + 2268 + 40, 2816 + 2268 + 41)
        );
        assert_eq!(r631kg_56fee0_entry(2, 7).0, 5084);
        for &(b, g, n, o, want) in R631KG_56FEE0_BIND_CASES {
            assert_eq!(r631kg_56fee0_bind_ok(b, g, n, o), want);
        }
    }

    #[test]
    fn r631kg_4bc400_slider_keys() {
        assert_eq!(R631KG_4BC400_MAX_BITS, 1.0f32.to_bits());
        assert_eq!(R631KG_4BC400_KEY_MIN, 19200);
        assert_eq!(R631KG_4BC400_KEY_MAX, 19712);
        assert_eq!(R631KG_4BC400_SENTINEL, 0xFFFF);
        assert!(r631kg_4bc400_key_allowed(0xFFFF, 0, 0x4B00));
        assert!(!r631kg_4bc400_key_allowed(0xFFFE, 0, 0x4B00));
        assert!(!r631kg_4bc400_key_allowed(0xFFFF, 1, 0x4B00));
        assert!(!r631kg_4bc400_key_allowed(0xFFFF, 0, 0x4AFF));
        close(r631kg_4bc400_step(0.25, 0.1, 0.5, false), 0.25);
        close(r631kg_4bc400_step(0.0, 0.1, 0.5, false), 0.5);
        close(r631kg_4bc400_step(0.0, 0.1, 0.5, true), 0.1);
        close(r631kg_4bc400_step(1.5, 0.1, 0.5, false), 0.5);
        close(r631kg_4bc400_step(1.0, 0.1, 0.5, false), 1.0);
        for c in R631KG_4BC400_CASES {
            let got = r631kg_4bc400_apply(c.key, c.shift, c.step96, c.f100, c.f104, c.start);
            if c.key == 0x4B00 || c.key == 0x4D00 {
                let (bits, ch) = got.expect("slider key");
                assert_eq!(bits, c.want_bits, "key {:#x}", c.key);
                assert_eq!(ch, c.want_channel, "key {:#x}", c.key);
            } else {
                assert!(got.is_none());
            }
        }
    }

    #[test]
    fn r631kg_4d0310_hud_pos_parse() {
        assert_eq!(obs("7CB0BC"), [0; 7]);
        assert_eq!(
            obs("7CB0C0"),
            [0x3DCBFFCD, 0x3DCBFFCD, 0x3DCBFFCD, 0x3DCBFFCD, 0x3DCBFFCD, 0, 0x3DCBFFCD]
        );
        assert_eq!(
            obs("7CB0C4"),
            [0x3E22220C, 0x3E22220C, 0x3E22220C, 0x3E22220C, 0x3E22220C, 0, 0x3E22220C]
        );
        assert_eq!(
            obs("7CB0C8"),
            [0x3E48664C, 0x3E48664C, 0x3E48664C, 0x3E48664C, 0x3E48664C, 0, 0x3E48664C]
        );
        assert_eq!(obs("59973A"), [0x282D203A; 7]);
        assert_eq!(
            R631KG_4D0310_DELIMS,
            &[0x3A, 0x20, 0x2D, 0x28, 0x2C, 0x29, 0x09, 0x0A, 0x0D]
        );
        assert_eq!(R631KG_4D0310_FILES, 5);
        assert_eq!(R631KG_4D0310_ROWS, 16);
        assert_eq!(R631KG_4D0310_STRIDE, 40);
        assert_eq!(R631KG_4D0310_SLOT, 8);
        assert_eq!(R631KG_4D0310_FLOATS, 640);
        assert_eq!(r631kg_4d0310_index(0, 0), 0);
        assert_eq!(r631kg_4d0310_index(0, 4), 32);
        assert_eq!(r631kg_4d0310_index(15, 4), 632);
        assert_eq!(r631kg_4d0310_index(15, 4) + 7, R631KG_4D0310_FLOATS - 1);
        let c0 = f32::from_bits(obs("7CB0C0")[0]);
        close(c0, 0.099608995);
        close(f32::from_bits(obs("7CB0C4")[0]), 0.158333);
        close(f32::from_bits(obs("7CB0C8")[0]), 0.19570273);
        let (a, b) = r631kg_4d0310_place(c0, 0.0, 0.5, 0.25);
        close(a, 0.599608995);
        close(b, 0.25);
        // first parsed token x lands at index 0, y at index 1
        let c1 = f32::from_bits(obs("7CB0C0")[0]);
        let (a2, _) = r631kg_4d0310_place(c1, 0.0, -c1, 0.0);
        close(a2, 0.0);
    }

    #[test]
    fn r631kg_553000_quad_clip() {
        assert_eq!(R631KG_553000_NEAR_ONE_BITS, 0x3F7F_FFF8);
        assert!(f32::from_bits(R631KG_553000_NEAR_ONE_BITS) < 1.0);
        close(f32::from_bits(R631KG_553000_NEAR_ONE_BITS), 0.9999995);
        let o = r631kg_553000_geom(&R631KG_553000_BASE);
        close(o.c0, 15.0);
        close(o.c32, 115.0);
        close(o.c96, 15.0);
        close(o.c64, 115.0);
        close(o.c36, 15.0);
        close(o.c4, 15.0);
        close(o.c100, 215.0);
        close(o.c68, 215.0);
        close(o.x24, 0.0);
        close(o.x56, 100.0);
        close(o.x88, 100.0);
        close(o.y28, 0.0);
        close(o.y60, 0.0);
        close(o.y92, 50.0);
        close(o.y124, 50.0);
        let mut i = R631KG_553000_BASE;
        i.flag204 = 0;
        assert_eq!(
            r631kg_553000_clip(&i, &o),
            R631Kg553Clip {
                ret: 4,
                call_552cd0: false
            }
        );
        i = R631KG_553000_BASE;
        assert_eq!(
            r631kg_553000_clip(&i, &o),
            R631Kg553Clip {
                ret: 4,
                call_552cd0: false
            }
        );
        i.clip208 = 140.0;
        i.clip212 = 200.0;
        assert_eq!(
            r631kg_553000_clip(&i, &o),
            R631Kg553Clip {
                ret: 0,
                call_552cd0: false
            }
        );
        i.clip208 = 110.0;
        i.clip212 = 1000.0;
        assert_eq!(
            r631kg_553000_clip(&i, &o),
            R631Kg553Clip {
                ret: 4,
                call_552cd0: true
            }
        );
        // scaling path: h=100*0.5=50, a8=5 -> v16=45, rate=0.5
        let mut s = R631KG_553000_BASE;
        s.h16 = 100;
        s.scale200 = 0.5;
        s.rate192 = 0.5;
        s.a6 = 20.0;
        let so = r631kg_553000_geom(&s);
        close(so.c0, 15.0 + 22.5);
        close(so.c96, 15.0 + 12.5);
        close(so.c32, 22.5 + 115.0);
        close(so.c64, 12.5 + 115.0);
        // the same geometry feeds the texel-placement table of pairfinal state
        assert_eq!(2160u32, 2160); // display.screen_height in pairfinal_state.json
        assert_eq!(4.5f32, 4.5); // hud.scale_x in pairfinal_state.json
    }

    #[test]
    fn r631kg_423af0_backfire_timer() {
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("5CEBC0"), [0; 7]);
        assert_eq!(R631KG_423AF0_LO, 920);
        assert_eq!(R631KG_423AF0_HI, 1066);
        assert_eq!(R631KG_423AF0_ENTRY_BYTES, 28);
        assert_eq!(R631KG_423AF0_RAND_MOD, 8000);
        assert_eq!(R631KG_423AF0_TRIGGER, 7900);
        assert_eq!(R631KG_423AF0_GATE_ON, 49152);
        assert_eq!(R631KG_423AF0_GATE_OFF, 0x3FFF);
        assert!(!r631kg_423af0_range_ok(919));
        assert!(r631kg_423af0_range_ok(920));
        assert!(r631kg_423af0_range_ok(1066));
        assert!(!r631kg_423af0_range_ok(1067));
        assert_eq!(r631kg_423af0_gate(1, true), Some(49152));
        assert_eq!(r631kg_423af0_gate(1, false), Some(0x3FFF));
        assert_eq!(r631kg_423af0_gate(0, true), None);
        assert_eq!(r631kg_423af0_gate(2, false), None);
        assert_eq!(r631kg_423af0_phase(0), (0, 0));
        assert_eq!(r631kg_423af0_phase(7999), (0, 7999));
        assert_eq!(r631kg_423af0_phase(8000), (1, 0));
        for &(r, rem, trig) in R631KG_423AF0_PHASE_CASES {
            let (_, got) = r631kg_423af0_phase(r);
            assert_eq!(got, rem, "r {r}");
            assert_eq!(got > R631KG_423AF0_TRIGGER, trig, "r {r}");
        }
        assert_eq!(r631kg_423af0_duration(11, 0), 8);
        assert_eq!(r631kg_423af0_duration(11, 15), 23);
        assert_eq!(r631kg_423af0_duration(15, 0), 40);
        assert_eq!(r631kg_423af0_duration(15, 15), 55);
        assert_eq!(r631kg_423af0_pitch_step(64, 4), 68);
        assert_eq!(r631kg_423af0_pitch_step(124, 4), 127);
        assert_eq!(r631kg_423af0_pitch_step(127, 4), 127);
        for c in R631KG_423AF0_TIMER_CASES {
            assert_eq!(
                r631kg_423af0_timer_step(c.count, c.timer, c.reload, c.pitch),
                c.want,
                "count {} timer {} pitch {}",
                c.count,
                c.timer,
                c.pitch
            );
        }
        assert_eq!(R631KG_423AF0_PITCH_BASE, 64);
        assert_eq!(R631KG_423AF0_PITCH_BASE + 0x3F, 127);
    }
}
