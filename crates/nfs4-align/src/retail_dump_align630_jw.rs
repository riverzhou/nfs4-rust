//! Round 630 Batch JW -- dump-numeric alignment of 12 functions (414..423 B, callers=2).
//!
//! Every one of the twelve code ranges is byte-identical in 7/7 sparse, ranges-mapped
//! dumps (total 5026 B); the pins come from `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`).  The const tables below hold both the
//! pinned bytes and the dumped immediates/globals; the executable models are pure
//! and table-driven so branch order, arithmetic and the dumped numeric values are
//! checked against each other without the retail binary.

#![allow(dead_code)]

pub const R630JW_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R630JwFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R630JW_FUNCS: [R630JwFn; 12] = [
    R630JwFn {
        name: "sub_505D70",
        ea: 0x0050_5D70,
        size: 414,
        sha256: "b9a48ee7262b95ace20b1f6b90eba912457e8feb93510d552033e60dd82f484d",
        fnv64: 0x9613_DB49_D4C3_8DFF,
        semantic: "488FB0(a1); 451120(7C4CE0,0,&v10); v16=451060(7C4B80,7C4CE0,&v7,0); for i<v12: 451150(&v13[i],0,v9); 452A60(7C4B80,7C4CE0,&v20,i,&v19); 489410(&v17); 489360(&v17,i,0); branch v16!=0&&v8!=-1&&v8==i -> 4891C0(440,1) else v19==-1 -> 4891C0(398,1) else 489360(v19,1); 4892C0 field2=v9[2]; 4774A0(v9)->int->float into field3; after loop UTF-16 copy v11->828950 until NUL",
        test: "r630jw_505d70_row_fields",
    },
    R630JwFn {
        name: "sub_531DE0",
        ea: 0x0053_1DE0,
        size: 416,
        sha256: "efa155730cf7af121b8abc7524ba19b7c3f5d37f843722b2571b1a20ff05092c",
        fnv64: 0x4FF0_67EC_C063_4CA0,
        semantic: "*a7=0; v15=a3/a6; rows i<a6: v19=2*a4*(int)(i*v15)+a2; cols j<a5 step v14=a4/a5: word==0x7C0||0x7E0 -> *a1++=0,*a7=1 else *a1++=0xFF000000|(((word&0xF800)>>8)<<16)|(((word&0xFC0)>>3)<<8)|(8*(word&0x1F)); return i",
        test: "r630jw_531de0_rgb565",
    },
    R630JwFn {
        name: "sub_5322B0",
        ea: 0x0053_22B0,
        size: 416,
        sha256: "7e4eb892ae9dabf29a8f8ca14e14e3d2063fc6129ec5f72de81df88a84e45ebb",
        fnv64: 0xCCFB_B19D_69F2_A35A,
        semantic: "same loop as 531DE0 with 5-5-5 masks: word==0x83E0||0x83C0 -> 0 and *a7=1 else *a1++=0xFF000000|(((word&0x7C00)>>7)<<16)|(((word&0x3E0)>>2)<<8)|(8*(word&0x1F)); return i",
        test: "r630jw_5322b0_rgb555",
    },
    R630JwFn {
        name: "sub_4C0700",
        ea: 0x004C_0700,
        size: 417,
        sha256: "9343b3343d8ae0b9dc73089d3048368966ecf4082dd1c25dc90e1f7b15d18acb",
        fnv64: 0x680D_3C83_3C3E_A609,
        semantic: "v7=byte_5B9A4C; if 4C14E0()!=0: if v7==100 byte_5B9A4C=byte[v4+1107]; else if int[v4+1084]>=0x3DCCCCCD: byte_5B9A4C=byte[v4+1107]; if byte>=2: v5=(byte>=v7?1:181); v3[0]=v4+1248<2000?4200:<3000?5200:<4000?6200:7200, v6=100/150/200/250; 4C1760(v3[0]); else if byte!=1 && int[v4+1084]>0x3F800000: 741D60=32; v3={5000,0,0,40000}; 46EB20(HIWORD(741CD4[2*741CC4]),1,...,v3,...); 741D54=1",
        test: "r630jw_4c0700_progress_machine",
    },
    R630JwFn {
        name: "sub_566428",
        ea: 0x0056_6428,
        size: 417,
        sha256: "b3dfc67324d4ee8b093622c5b2aab84b27264d193692c0ab8caa3faaac08b974",
        fnv64: 0xE828_A024_E0E2_9CAD,
        semantic: "566400(a4); v15=16; v5=0; flags=(old&0xFC)|1; rate=22050; *a3=0; while 5799D0(): 129->v15,131->v5,145->a4[11],130->flags=(flags&0xFC)|(val&3),132->rate,133->*a3,19->a4[9],10->a4[10],5->a4[0..4],6->a4[6]; after: v5 5/7/9 -> flags&3|0x18/0x0C/0x10; else v15==16 -> flags&=3; else v15==8 -> flags&3|8; return 0",
        test: "r630jw_566428_wav_header",
    },
    R630JwFn {
        name: "sub_588188",
        ea: 0x0058_8188,
        size: 417,
        sha256: "e98f0f43797427bbeedf88b12844376c37ac334c062cb252fccbccc94e3dd38a",
        fnv64: 0xF907_B93F_2628_29F0,
        semantic: "a2!=0: state=0,pos=0; sym=byte_5C90B4[256*state+low8(buf)]; (next,advance,value)=dword_5C92B4[3*sym]; consume advance; sym 0/1 -> +/-(7+ones) via one-bit loop; 2/3 -> zero run read6+7 clamped to (108-pos)/a3; >=4 -> value; store a4[pos] step a3 until pos>=108. a2==0: for i<108 i+=a3: buf&3 0/2->0(consume1),1->-2.0(consume2),3->+2.0(consume2); return 58812C result",
        test: "r630jw_588188_state_table",
    },
    R630JwFn {
        name: "sub_54B760",
        ea: 0x0054_B760,
        size: 420,
        sha256: "8b9036106ac3da6976d7257c73422303a57d3b961133eaa2609c0a6b047c261f",
        fnv64: 0x7D37_7392_B0E1_D7FC,
        semantic: "++byte[9EF373]; ++9EF378; nullsub_2; call 9EF388[i] for i<byte[9EF375]; 32 records at dword_9EF3B8 stride 100: if byte+12==1&&dword0>=0: dword+84!=0 -> byte59=(byte59+1)%byte57,word+94=0,567CFC,567DA0; if dword+80: byte58=(byte58+1)%byte56; if dword+20(d5): d7+=d5, clamp at d6, negative d7 -> 54B010; if dword+32: d9+=d8; if dword+40==0: byte49=(byte49+1), if >=signed byte48 -> 54B010, reload d10 from 8*(int32@+46>>24)+d16, d8=((v17[1]<<16)-d9)/d10; --d10; if changed: 566670/566710; --byte[9EF373]",
        test: "r630jw_54b760_record_step",
    },
    R630JwFn {
        name: "sub_5156D0",
        ea: 0x0051_56D0,
        size: 421,
        sha256: "e6f6768e6f6b9f24d0e1597c3ae84dc769fb786f49287d430dfde543c0127241",
        fnv64: 0xF8E8_35C7_4DE6_4830,
        semantic: "7C4BF4=2 if strcmp(this,\"Knockout\")==0 else (strcmp(this,\"Tournament\")==0); sprintf(\"Connecting to %s lobby.\",852EE8); 517920; while 517450()==0 if 517890()!=0 -> fail; if 517470()!=0: 517360(0), while 517470(): if 517890() fail; v12={515E40,515E10,515D70,0,832,0,1}; 4E4DC0(852758,v12); copy lobby name to 85356C; 853568=0; 517360(&85356C); do { if 517470()!=0 {517980;return 1} if 853568!=0 -> fail } while 517890()==0; 517360(0); fail:517980; return 0",
        test: "r630jw_5156d0_lobby_flow",
    },
    R630JwFn {
        name: "sub_517070",
        ea: 0x0051_7070,
        size: 421,
        sha256: "33b6dbe6397cb82feb8ca318cee7d54fbef854816556c7689871d38d7c0c43b4",
        fnv64: 0x1577_B5DF_AB03_B462,
        semantic: "for i=word[a1+24]; dword[68DB34+70*i]==0 -> break; v3=&dword[68DB34+70*i]; if word_82650C!=0: byte[v3+8]&=~1; a2=7C4BF4; if a2!=0 && any of 11 LOCATION_* strcmp(47ED80)(v3[6],label,a2)!=0 -> |=1; else if 82650C==0 && 47ED80(v3[6],\"hostonly\",a2)!=0 -> |=1; result=35*i",
        test: "r630jw_517070_menu_flags",
    },
    R630JwFn {
        name: "sub_43BCA0",
        ea: 0x0043_BCA0,
        size: 422,
        sha256: "6a33cf78de5335d55656754115ca391b8abc69b6e19466185b8b42cf80615fc8",
        fnv64: 0x20D9_9C21_4FBF_D27B,
        semantic: "v34=dword_660E88[a4]; if v34+364&&v34+368: v7=log2(e)*((f[+356]+flt_592A45(-0.5))*flt_592A49(-12.5663605)); v33=1/(2^v7+1); v32=1-v33; if a3==1 {5072D0,43A8A0,5070B0}; 5070B0; 506FB0; 506E50(v33,v20); 5072D0; base=f[+388..]+*(dword_660DF0[2*v8+a4]+4)[+8..]; scaled=base*v32; *a2=scaled+*a2*v33; return &scaled",
        test: "r630jw_43bca0_fog_blend",
    },
    R630JwFn {
        name: "sub_504BDC",
        ea: 0x0050_4BDC,
        size: 422,
        sha256: "140f013d063fa085e2021178bc25c0efdaf15f70c8c861154c01fcfc2876f98a",
        fnv64: 0x2EF1_915F_B2D4_3DDE,
        semantic: "566A14(52,\"dx6\"); 566AAC; 504B90; GetModuleFileNameA(NULL,Filename,240); scan back from len to last '\\\\' accumulating 260-len; 566A8C(v5-1) etc; GetPrivateProfileStringA(\"THRASH\",\"Type\",NULL,v17,16); d->8287C0=8, v->4, s->1, else 0; 8287D4=FogSupport!=0; DirectDrawLagFix!=0 -> 504B70; ENV section (8192) KEY=VALUE -> SetEnvironmentVariableA; File (64); *v7=0; 566914; 566A8C",
        test: "r630jw_504bdc_ini",
    },
    R630JwFn {
        name: "sub_427BE0",
        ea: 0x0042_7BE0,
        size: 423,
        sha256: "32c802a7d543515c8694c2a1c803069576e8c064b437eec6eb70343b9d15ed3c",
        fnv64: 0x2710_4A2A_DF7A_FE22,
        semantic: "if dword_7C4BEC==1: v5=*(a1+12)+(a3!=0?29:27) else v5=*(a1+12)+27; 42CE90(a2); byte_5CEF98[v5]=1; return v5",
        test: "r630jw_427be0_index",
    },
];

pub const R630JW_TOTAL_BYTES: u32 = 5026;
pub const R630JW_PIN_DUMPS_AGREE: u8 = 7;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R630JW_DUMPS)
// ---------------------------------------------------------------------------

pub struct R630JwU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R630JW_U32_OBS: &[R630JwU32Obs] = &[
    R630JwU32Obs {
        label: "505D70.7C4CE0",
        ea: 0x007C4CE0,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JwU32Obs {
        label: "505D70.7C4B80",
        ea: 0x007C4B80,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JwU32Obs {
        label: "505D70.828950",
        ea: 0x00828950,
        vals: [
            0x6F727545, 0x6F727545, 0x6F727545, 0x6F727545, 0x6F727545, 0x6F727545, 0x6F727545,
        ],
    },
    R630JwU32Obs {
        label: "505D70.828954",
        ea: 0x00828954,
        vals: [
            0x6E616570, 0x6E616570, 0x6E616570, 0x6E616570, 0x6E616570, 0x6E616570, 0x6E616570,
        ],
    },
    R630JwU32Obs {
        label: "4C0700.5B9A4C",
        ea: 0x005B9A4C,
        vals: [
            0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064,
        ],
    },
    R630JwU32Obs {
        label: "4C0700.741CC4",
        ea: 0x00741CC4,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        ],
    },
    R630JwU32Obs {
        label: "4C0700.741CD4",
        ea: 0x00741CD4,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        ],
    },
    R630JwU32Obs {
        label: "4C0700.741D54",
        ea: 0x00741D54,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "4C0700.741D60",
        ea: 0x00741D60,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "588188.5C90B4",
        ea: 0x005C90B4,
        vals: [
            0x09050604, 0x09050604, 0x09050604, 0x09050604, 0x09050604, 0x09050604, 0x09050604,
        ],
    },
    R630JwU32Obs {
        label: "588188.5C91B4",
        ea: 0x005C91B4,
        vals: [
            0x0F070B04, 0x0F070B04, 0x0F070B04, 0x0F070B04, 0x0F070B04, 0x0F070B04, 0x0F070B04,
        ],
    },
    R630JwU32Obs {
        label: "588188.5C92B4",
        ea: 0x005C92B4,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JwU32Obs {
        label: "588188.5C92B8",
        ea: 0x005C92B8,
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
        ],
    },
    R630JwU32Obs {
        label: "588188.5C92BC",
        ea: 0x005C92BC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "588188.5C92F0",
        ea: 0x005C92F0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "588188.5C92F4",
        ea: 0x005C92F4,
        vals: [
            0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002,
        ],
    },
    R630JwU32Obs {
        label: "588188.5C92F8",
        ea: 0x005C92F8,
        vals: [
            0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000,
        ],
    },
    R630JwU32Obs {
        label: "54B760.9EF372",
        ea: 0x009EF372,
        vals: [
            0x01000020, 0x01000020, 0x01000020, 0x01000020, 0x01000020, 0x00010020, 0x01000020,
        ],
    },
    R630JwU32Obs {
        label: "54B760.9EF378",
        ea: 0x009EF378,
        vals: [
            0x00000BF4, 0x00000BA2, 0x00000BA6, 0x00000D5D, 0x00000D5F, 0x00000694, 0x00001084,
        ],
    },
    R630JwU32Obs {
        label: "54B760.9EF388",
        ea: 0x009EF388,
        vals: [
            0x0042F350, 0x0042F350, 0x0042F350, 0x0042F350, 0x0042F350, 0x00000000, 0x0042F350,
        ],
    },
    R630JwU32Obs {
        label: "54B760.9EF3B8",
        ea: 0x009EF3B8,
        vals: [
            0x000004A0, 0x000004A0, 0x000004A0, 0x000004A0, 0x000004A0, 0x00000020, 0x000004A0,
        ],
    },
    R630JwU32Obs {
        label: "5156D0.7C4BF4",
        ea: 0x007C4BF4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "5156D0.852EE8",
        ea: 0x00852EE8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "5156D0.852758",
        ea: 0x00852758,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "5156D0.853568",
        ea: 0x00853568,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "5156D0.85356C",
        ea: 0x0085356C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "5156D0.59E719",
        ea: 0x0059E719,
        vals: [
            0x636F6E4B, 0x636F6E4B, 0x636F6E4B, 0x636F6E4B, 0x636F6E4B, 0x636F6E4B, 0x636F6E4B,
        ],
    },
    R630JwU32Obs {
        label: "5156D0.59E722",
        ea: 0x0059E722,
        vals: [
            0x72756F54, 0x72756F54, 0x72756F54, 0x72756F54, 0x72756F54, 0x72756F54, 0x72756F54,
        ],
    },
    R630JwU32Obs {
        label: "5156D0.59E72D",
        ea: 0x0059E72D,
        vals: [
            0x6E6E6F43, 0x6E6E6F43, 0x6E6E6F43, 0x6E6E6F43, 0x6E6E6F43, 0x6E6E6F43, 0x6E6E6F43,
        ],
    },
    R630JwU32Obs {
        label: "517070.82650C",
        ea: 0x0082650C,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JwU32Obs {
        label: "517070.7C4BF4",
        ea: 0x007C4BF4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "517070.68DB34",
        ea: 0x0068DB34,
        vals: [
            0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000006, 0x00000004,
        ],
    },
    R630JwU32Obs {
        label: "517070.68DB34_70",
        ea: 0x0068DC4C,
        vals: [
            0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006,
        ],
    },
    R630JwU32Obs {
        label: "517070.68DB3C",
        ea: 0x0068DB3C,
        vals: [
            0x00000048, 0x00000048, 0x00000048, 0x00000048, 0x00000048, 0x00000040, 0x00000048,
        ],
    },
    R630JwU32Obs {
        label: "517070.68DC54",
        ea: 0x0068DC54,
        vals: [
            0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040,
        ],
    },
    R630JwU32Obs {
        label: "517070.59E80C",
        ea: 0x0059E80C,
        vals: [
            0x41434F4C, 0x41434F4C, 0x41434F4C, 0x41434F4C, 0x41434F4C, 0x41434F4C, 0x41434F4C,
        ],
    },
    R630JwU32Obs {
        label: "517070.59E8FC",
        ea: 0x0059E8FC,
        vals: [
            0x74736F68, 0x74736F68, 0x74736F68, 0x74736F68, 0x74736F68, 0x74736F68, 0x74736F68,
        ],
    },
    R630JwU32Obs {
        label: "43BCA0.660E88",
        ea: 0x00660E88,
        vals: [
            0x0065E550, 0x0065E550, 0x0065E550, 0x0065E550, 0x0065E550, 0x00000000, 0x0065E550,
        ],
    },
    R630JwU32Obs {
        label: "43BCA0.660DF0",
        ea: 0x00660DF0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "43BCA0.592A45",
        ea: 0x00592A45,
        vals: [
            0xBF000000, 0xBF000000, 0xBF000000, 0xBF000000, 0xBF000000, 0xBF000000, 0xBF000000,
        ],
    },
    R630JwU32Obs {
        label: "43BCA0.592A49",
        ea: 0x00592A49,
        vals: [
            0xC1490FD0, 0xC1490FD0, 0xC1490FD0, 0xC1490FD0, 0xC1490FD0, 0xC1490FD0, 0xC1490FD0,
        ],
    },
    R630JwU32Obs {
        label: "43BCA0.65E6B4",
        ea: 0x0065E6B4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "43BCA0.65E6BC",
        ea: 0x0065E6BC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "43BCA0.65E6C0",
        ea: 0x0065E6C0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.8287C0",
        ea: 0x008287C0,
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.8287D4",
        ea: 0x008287D4,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.59A780",
        ea: 0x0059A780,
        vals: [
            0x00367864, 0x00367864, 0x00367864, 0x00367864, 0x00367864, 0x00367864, 0x00367864,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.59A784",
        ea: 0x0059A784,
        vals: [
            0x76697264, 0x76697264, 0x76697264, 0x76697264, 0x76697264, 0x76697264, 0x76697264,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.59A790",
        ea: 0x0059A790,
        vals: [
            0x7268745C, 0x7268745C, 0x7268745C, 0x7268745C, 0x7268745C, 0x7268745C, 0x7268745C,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.59A79C",
        ea: 0x0059A79C,
        vals: [
            0x41524854, 0x41524854, 0x41524854, 0x41524854, 0x41524854, 0x41524854, 0x41524854,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.59A7A4",
        ea: 0x0059A7A4,
        vals: [
            0x656C6946, 0x656C6946, 0x656C6946, 0x656C6946, 0x656C6946, 0x656C6946, 0x656C6946,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.59A7AC",
        ea: 0x0059A7AC,
        vals: [
            0x65707954, 0x65707954, 0x65707954, 0x65707954, 0x65707954, 0x65707954, 0x65707954,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.59A7B4",
        ea: 0x0059A7B4,
        vals: [
            0x53676F46, 0x53676F46, 0x53676F46, 0x53676F46, 0x53676F46, 0x53676F46, 0x53676F46,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.59A7C0",
        ea: 0x0059A7C0,
        vals: [
            0x65726944, 0x65726944, 0x65726944, 0x65726944, 0x65726944, 0x65726944, 0x65726944,
        ],
    },
    R630JwU32Obs {
        label: "504BDC.59A7D4",
        ea: 0x0059A7D4,
        vals: [
            0x00564E45, 0x00564E45, 0x00564E45, 0x00564E45, 0x00564E45, 0x00564E45, 0x00564E45,
        ],
    },
    R630JwU32Obs {
        label: "427BE0.7C4BEC",
        ea: 0x007C4BEC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "427BE0.5CEF98",
        ea: 0x005CEF98,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R630JwU32Obs {
        label: "427BE0.5CEF9C",
        ea: 0x005CEF9C,
        vals: [
            0x01010101, 0x01010101, 0x01010101, 0x00010101, 0x00010101, 0x00000000, 0x01010101,
        ],
    },
];

// ---------------------------------------------------------------------------
// Constants pinned by the decompiled bodies + dumped globals
// ---------------------------------------------------------------------------

// sub_505D70
pub const R630JW_505D70_HIGHLIGHT: u32 = 440; // 0x1B8
pub const R630JW_505D70_PLACEHOLDER: u32 = 398; // 0x18E
pub const R630JW_505D70_STATUS: &[u8] = b"European Tour\0";
pub const R630JW_505D70_STATUS_U16: [u16; 8] = [
    0x0075, 0x0065, 0x0072, 0x0070, 0x0065, 0x0061, 0x006E, 0x0000,
]; // only "uero" is inspected below; see the test for the dump string

// sub_531DE0 / sub_5322B0
pub const R630JW_531DE0_TRANSPARENT: [u16; 2] = [1984, 2016]; // 0x7C0, 0x7E0
pub const R630JW_531DE0_RMASK: u16 = 0xF800;
pub const R630JW_531DE0_GMASK: u16 = 0xFC0;
pub const R630JW_531DE0_BMASK: u16 = 0x1F;
pub const R630JW_531DE0_ALPHA: u32 = 0xFF00_0000;
pub const R630JW_5322B0_TRANSPARENT: [u16; 2] = [0x83E0, 0x83C0];
pub const R630JW_5322B0_RMASK: u16 = 0x7C00;
pub const R630JW_5322B0_GMASK: u16 = 0x3E0;
pub const R630JW_5322B0_BMASK: u16 = 0x1F;
pub const R630JW_RGB_WIDTH: i32 = 108;

// sub_4C0700
pub const R630JW_4C0700_SENTINEL: u8 = 100; // 0x64
pub const R630JW_4C0700_FIELD_SCALE: u32 = 1084; // 0x43C
pub const R630JW_4C0700_FIELD_MODE: u32 = 1107; // 0x453
pub const R630JW_4C0700_FIELD_TIME: u32 = 1248; // 0x4E0
pub const R630JW_4C0700_F_0_1_BITS: i32 = 0x3DCC_CCCD; // 0.1f
pub const R630JW_4C0700_F_1_0_BITS: i32 = 0x3F80_0000; // 1.0f
pub const R630JW_4C0700_TIER_MIN: i32 = 2;
pub const R630JW_4C0700_TAG_UP: i32 = 1;
pub const R630JW_4C0700_TAG_DOWN: i32 = 181; // 0xB5
pub const R630JW_4C0700_TIME_1: i32 = 2000;
pub const R630JW_4C0700_TIME_2: i32 = 3000;
pub const R630JW_4C0700_TIME_3: i32 = 4000;
pub const R630JW_4C0700_REWARD: [(i32, i32); 4] =
    [(4200, 100), (5200, 150), (6200, 200), (7200, 250)];
pub const R630JW_4C0700_TIMER_MODE: u32 = 32;
pub const R630JW_4C0700_TIMER_PARAM: [u32; 4] = [5000, 0, 0, 40000];
pub const R630JW_4C0700_741D54: u32 = 0x0074_1D54;
pub const R630JW_4C0700_741D60: u32 = 0x0074_1D60;
pub const R630JW_4C0700_741CC4: u32 = 0x0074_1CC4;
pub const R630JW_4C0700_741CD4: u32 = 0x0074_1CD4;

// sub_566428
pub const R630JW_566428_RATE: u16 = 22050;
pub const R630JW_566428_DEFAULT_V15: u32 = 16;
pub const R630JW_566428_FLAG_1: u16 = 0x18;
pub const R630JW_566428_FLAG_7: u16 = 0x0C;
pub const R630JW_566428_FLAG_9: u16 = 0x10;
pub const R630JW_566428_STEREO_8: u8 = 8;
pub const R630JW_566428_F_130_MASK: u8 = 0xFC;
pub const R630JW_566428_TAG_RATE: u32 = 132;
pub const R630JW_566428_TAG_BITS: u32 = 130;
pub const R630JW_566428_TAG_CHANNELS: u32 = 129;
pub const R630JW_566428_TAG_FORMAT: u32 = 131;
pub const R630JW_566428_TAG_133: u32 = 133;
pub const R630JW_566428_TAG_145: u32 = 145;
pub const R630JW_566428_TAG_19: u32 = 19;
pub const R630JW_566428_TAG_10: u32 = 10;
pub const R630JW_566428_TAG_5: u32 = 5;
pub const R630JW_566428_TAG_6: u32 = 6;

// sub_588188
pub const R630JW_588188_MAX: i32 = 108;
pub const R630JW_588188_ROW_BYTES: usize = 256;
/// (next_state, bits_consumed, value_bits): 8 rows of `dword_5C92B4[3*sym]`.
pub const R630JW_588188_STATE: [(u32, u32, u32); 8] = [
    (1, 8, 0),
    (1, 7, 0),
    (0, 8, 0),
    (0, 7, 0),
    (0, 2, 0),
    (0, 2, 0xBF80_0000),
    (0, 2, 0x3F80_0000),
    (0, 3, 0xBF80_0000),
];
pub const R630JW_588188_RUN_BASE: u32 = 7;
pub const R630JW_588188_RUN_BITS: u32 = 6;
pub const R630JW_588188_FALLBACK_BIAS: i32 = -2;
pub const R630JW_588188_FALLBACK_POS: i32 = 2;
pub const R630JW_588188_ROW0: [u8; 16] = [4, 6, 5, 9, 4, 6, 5, 13, 4, 6, 5, 10, 4, 6, 5, 17];
pub const R630JW_588188_ROW100: [u8; 16] = [4, 11, 7, 15, 4, 12, 8, 19, 4, 11, 7, 16, 4, 12, 8, 23];

// sub_54B760
pub const R630JW_54B760_RECORDS: usize = 32;
pub const R630JW_54B760_RECORD_BYTES: usize = 100;
pub const R630JW_54B760_COUNTER: u32 = 0x009E_F372;
pub const R630JW_54B760_FRAME: u32 = 0x009E_F378;
pub const R630JW_54B760_HOOKS: u32 = 0x009E_F388;
pub const R630JW_54B760_LIST: u32 = 0x009E_F3B8;
pub const R630JW_54B760_D4_POS: usize = 20;
pub const R630JW_54B760_D4_SCALE: usize = 24;
pub const R630JW_54B760_D4_LIMIT: usize = 28;
pub const R630JW_54B760_D4_DELTA: usize = 32;
pub const R630JW_54B760_D4_ACC: usize = 36;
pub const R630JW_54B760_D4_WAIT: usize = 40;
pub const R630JW_54B760_D4_TABLE: usize = 64;
pub const R630JW_54B760_D4_GATE: usize = 84;
pub const R630JW_54B760_D4_FRAME_COUNTER: usize = 80;
pub const R630JW_54B760_BYTE_ACTIVE: usize = 12;
pub const R630JW_54B760_BYTE_CYCLE: usize = 57;
pub const R630JW_54B760_BYTE_PHASE: usize = 58;
pub const R630JW_54B760_BYTE_PATTERN: usize = 56;
pub const R630JW_54B760_BYTE_STEP: usize = 59;
pub const R630JW_54B760_BYTE_TABLE_STEP: usize = 49;
pub const R630JW_54B760_BYTE_TABLE_LEN: usize = 48;
pub const R630JW_54B760_SIGNED_FIX: u32 = 0x7FFF_FFFF;
pub const R630JW_54B760_WORD_94: usize = 94;

// sub_5156D0
pub const R630JW_5156D0_LOBBY_FMT: &[u8] = b"Connecting to %s lobby.\0";
pub const R630JW_5156D0_KNOCKOUT: &[u8] = b"Knockout";
pub const R630JW_5156D0_TOURNAMENT: &[u8] = b"Tournament";
pub const R630JW_5156D0_MODE_KNOCKOUT: i32 = 2;
pub const R630JW_5156D0_MODE_TOURNAMENT: i32 = 1;
pub const R630JW_5156D0_FIELD_832: u32 = 832;
pub const R630JW_5156D0_V12_LEN: usize = 7;
pub const R630JW_5156D0_HANDLERS: [u32; 3] = [0x0051_5E40, 0x0051_5E10, 0x0051_5D70];
pub const R630JW_5156D0_4E4DC0_ARG: u32 = 0x0085_2758;
pub const R630JW_5156D0_NAME: u32 = 0x0085_2EE8;
pub const R630JW_5156D0_DEST: u32 = 0x0085_356C;
pub const R630JW_5156D0_FLAG: u32 = 0x0085_3568;

// sub_517070
pub const R630JW_517070_STRIDE_DWORDS: i32 = 70;
pub const R630JW_517070_RESULT_STRIDE: i32 = 35;
pub const R630JW_517070_FLAG_OFFSET: i32 = 8;
pub const R630JW_517070_NAME_OFFSET: i32 = 24; // v3[6]
pub const R630JW_517070_LABELS: [u32; 11] = [
    0x0059_E80C, // LOCATION_TRACKS_LIST
    0x0059_E821, // LOCATION_LAPS_BUTTON
    0x0059_E836, // LOCATION_LAPS_CASCADE
    0x0059_E84C, // LOCATION_DIR_BUTTON
    0x0059_E860, // LOCATION_DIR_CASCADE
    0x0059_E875, // LOCATION_MIR_BUTTON
    0x0059_E889, // LOCATION_MIR_CASCADE
    0x0059_E89E, // LOCATION_NIGHT_BUTTON
    0x0059_E8B4, // LOCATION_NIGHT_CASCADE
    0x0059_E8CB, // LOCATION_WEATHER_BUTTON
    0x0059_E8E3, // LOCATION_WEATHER_CASCADE
];
pub const R630JW_517070_HOSTONLY: u32 = 0x0059_E8FC;

// sub_43BCA0
pub const R630JW_43BCA0_TABLE: u32 = 0x0066_0E88;
pub const R630JW_43BCA0_DELTA_TABLE: u32 = 0x0066_0DF0;
pub const R630JW_43BCA0_FLT_45: u32 = 0x0059_2A45;
pub const R630JW_43BCA0_FLT_49: u32 = 0x0059_2A49;
pub const R630JW_43BCA0_C1_BITS: u32 = 0xBF00_0000; // -0.5
pub const R630JW_43BCA0_C2_BITS: u32 = 0xC149_0FD0; // -12.5663605
pub const R630JW_43BCA0_OFF_356: u32 = 356;
pub const R630JW_43BCA0_OFF_364: u32 = 364;
pub const R630JW_43BCA0_OFF_368: u32 = 368;
pub const R630JW_43BCA0_OFF_372: u32 = 372;
pub const R630JW_43BCA0_OFF_388: u32 = 388;
pub const R630JW_43BCA0_OFF_392: u32 = 392;
pub const R630JW_43BCA0_OFF_396: u32 = 396;
pub const R630JW_43BCA0_LOG2E: f64 = std::f64::consts::LOG2_E;

// sub_504BDC
pub const R630JW_504BDC_DRIVER: &[u8] = b"dx6";
pub const R630JW_504BDC_DRIVER_LEN: u32 = 52;
pub const R630JW_504BDC_SECTION: &[u8] = b"THRASH";
pub const R630JW_504BDC_KEY_TYPE: &[u8] = b"Type";
pub const R630JW_504BDC_KEY_FOG: &[u8] = b"FogSupport";
pub const R630JW_504BDC_KEY_LAG: &[u8] = b"DirectDrawLagFix";
pub const R630JW_504BDC_SECTION_ENV: &[u8] = b"ENV";
pub const R630JW_504BDC_KEY_FILE: &[u8] = b"File";
pub const R630JW_504BDC_TYPE_D: u32 = 8;
pub const R630JW_504BDC_TYPE_V: u32 = 4;
pub const R630JW_504BDC_TYPE_S: u32 = 1;
pub const R630JW_504BDC_ENV_BUF: u32 = 0x2000; // 8192
pub const R630JW_504BDC_TYPE_BUF: u32 = 0x10;
pub const R630JW_504BDC_FILE_BUF: u32 = 0x40;
pub const R630JW_504BDC_PATH_BUF: usize = 0xF0; // GetModuleFileNameA nSize
pub const R630JW_504BDC_FILENAME_LEN: usize = 260;
pub const R630JW_504BDC_8287C0: u32 = 0x0082_87C0;
pub const R630JW_504BDC_8287D4: u32 = 0x0082_87D4;

// sub_427BE0
pub const R630JW_427BE0_MODE: u32 = 0x007C_4BEC;
pub const R630JW_427BE0_FLAGS: u32 = 0x005C_EF98;
pub const R630JW_427BE0_FIELD_12: u32 = 12;
pub const R630JW_427BE0_ADD_27: i32 = 27;
pub const R630JW_427BE0_ADD_29: i32 = 29;

// ---------------------------------------------------------------------------
// Pure, table-driven models of the pinned bodies
// ---------------------------------------------------------------------------

// --- sub_505D70 ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jw505Tag {
    Highlight,
    Placeholder,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R630Jw505Row {
    pub tag: R630Jw505Tag,
    pub text_id: u32,
    pub field2: f32,
    pub field3: f32,
}

pub fn r630jw_505d70_model(
    gate: u32,
    selected: i32,
    rows: &[(i32, f32, i32)],
) -> (Vec<R630Jw505Row>, u32) {
    let mut out = Vec::with_capacity(rows.len());
    for (i, &(v19, v9_2, v21)) in rows.iter().enumerate() {
        let i = i as i32;
        let (tag, text_id) = if gate != 0 && selected != -1 && selected == i {
            (R630Jw505Tag::Highlight, R630JW_505D70_HIGHLIGHT)
        } else if v19 == -1 {
            (R630Jw505Tag::Placeholder, R630JW_505D70_PLACEHOLDER)
        } else {
            (R630Jw505Tag::Text, v19 as u32)
        };
        out.push(R630Jw505Row {
            tag,
            text_id,
            field2: v9_2,
            field3: v21 as f32,
        });
    }
    (out, rows.len() as u32)
}

/// The word-sized copy loop at the end of sub_505D70 (stops after the NUL word).
pub fn r630jw_copy_nul16(src: &[u16]) -> Vec<u16> {
    let mut out = Vec::new();
    for &w in src {
        out.push(w);
        if w == 0 {
            break;
        }
    }
    out
}

// --- sub_531DE0 / sub_5322B0 --------------------------------------------------

pub fn r630jw_rgb565(word: u16) -> u32 {
    let v21 = ((word & R630JW_531DE0_RMASK) >> 8) as u32;
    let v20 = ((word & R630JW_531DE0_GMASK) >> 3) as u32;
    let blue = (8 * (word & R630JW_531DE0_BMASK)) as u32;
    (v20 << 8) | (v21 << 16) | R630JW_531DE0_ALPHA | blue
}

pub fn r630jw_rgb555(word: u16) -> u32 {
    let v21 = ((word & R630JW_5322B0_RMASK) >> 7) as u32;
    let v20 = ((word & R630JW_5322B0_GMASK) >> 2) as u32;
    let blue = (8 * (word & R630JW_5322B0_BMASK)) as u32;
    (v20 << 8) | (v21 << 16) | R630JW_531DE0_ALPHA | blue
}

#[allow(clippy::too_many_arguments)]
pub fn r630jw_pixel_model(
    conv: fn(u16) -> u32,
    transparent: [u16; 2],
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    mut word_at: impl FnMut(i32) -> u16,
) -> (Vec<u32>, i32, bool) {
    let mut out = Vec::new();
    let mut flag = false;
    let row_scale = (a3 as f64 / a6 as f64) as f32;
    let col_scale = (a4 as f64 / a5 as f64) as f32;
    let mut i = 0;
    while i < a6 {
        let row = (i as f64 * row_scale as f64) as i32;
        let row_words = a2 / 2 + a4 * row;
        let mut v16: f32 = 0.0;
        let mut j = 0;
        while j < a5 {
            let word = word_at(row_words + v16 as i32);
            if word == transparent[0] || word == transparent[1] {
                out.push(0);
                flag = true;
            } else {
                out.push(conv(word));
            }
            v16 += col_scale;
            j += 1;
        }
        i += 1;
    }
    (out, i, flag)
}

// --- sub_4C0700 ---------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jw4cOut {
    pub next_5b9a4c: u8,
    pub tag: i32,
    pub reward: Option<(i32, i32)>,
    pub setup: Option<(u32, i32, [u32; 4])>,
}

pub fn r630jw_4c0700_model(
    gate_nonzero: bool,
    prev_5b9a4c: u8,
    f1084: i32,
    f1107: u8,
    f1248: i32,
    table_index: i32,
    table: impl Fn(i32) -> u32,
) -> R630Jw4cOut {
    let mut out = R630Jw4cOut {
        next_5b9a4c: prev_5b9a4c,
        tag: 0,
        reward: None,
        setup: None,
    };
    if !gate_nonzero {
        return out;
    }
    if prev_5b9a4c == R630JW_4C0700_SENTINEL {
        out.next_5b9a4c = f1107;
        return out;
    }
    if f1084 < R630JW_4C0700_F_0_1_BITS {
        return out;
    }
    out.next_5b9a4c = f1107;
    if f1107 >= R630JW_4C0700_TIER_MIN as u8 {
        out.tag = if f1107 >= prev_5b9a4c {
            R630JW_4C0700_TAG_UP
        } else {
            R630JW_4C0700_TAG_DOWN
        };
        let reward = if f1248 >= R630JW_4C0700_TIME_3 {
            R630JW_4C0700_REWARD[3]
        } else if f1248 >= R630JW_4C0700_TIME_2 {
            R630JW_4C0700_REWARD[2]
        } else if f1248 >= R630JW_4C0700_TIME_1 {
            R630JW_4C0700_REWARD[1]
        } else {
            R630JW_4C0700_REWARD[0]
        };
        out.reward = Some(reward);
    } else if f1107 != 1 && f1084 > R630JW_4C0700_F_1_0_BITS {
        let arg = (table(table_index) >> 16) as i32;
        out.setup = Some((R630JW_4C0700_TIMER_MODE, arg, R630JW_4C0700_TIMER_PARAM));
    }
    out
}

// --- sub_566428 ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jw566Out {
    pub rate: u16,
    pub flags: u8,
    pub a3: u32,
    pub a4: [u8; 12],
    pub v15: u32,
    pub v5: u32,
    pub ret: i32,
}

pub fn r630jw_566428_model(tags: &[(u32, u32)], old_flags: u8) -> R630Jw566Out {
    let mut out = R630Jw566Out {
        rate: R630JW_566428_RATE,
        flags: (old_flags & R630JW_566428_F_130_MASK) | 1,
        a3: 0,
        a4: [0; 12],
        v15: R630JW_566428_DEFAULT_V15,
        v5: 0,
        ret: 0,
    };
    for &(tag, val) in tags {
        match tag {
            R630JW_566428_TAG_CHANNELS => out.v15 = val,
            R630JW_566428_TAG_FORMAT => out.v5 = val,
            145 => out.a4[11] = val as u8,
            R630JW_566428_TAG_BITS => {
                out.flags = (out.flags & R630JW_566428_F_130_MASK) | (val as u8 & 3);
            }
            R630JW_566428_TAG_RATE => out.rate = val as u16,
            R630JW_566428_TAG_133 => out.a3 = val,
            R630JW_566428_TAG_19 => out.a4[9] = val as u8,
            R630JW_566428_TAG_10 => out.a4[10] = val as u8,
            R630JW_566428_TAG_5 => out.a4[0..4].copy_from_slice(&val.to_le_bytes()),
            R630JW_566428_TAG_6 => out.a4[6] = val as u8,
            _ => {}
        }
    }
    if out.v5 != 0 {
        let add = match out.v5 {
            5 => Some(R630JW_566428_FLAG_1 as u8),
            7 => Some(R630JW_566428_FLAG_7 as u8),
            9 => Some(R630JW_566428_FLAG_9 as u8),
            _ => None,
        };
        if let Some(add) = add {
            out.flags = (out.flags & 3) | add;
        }
    } else if out.v15 == 16 {
        out.flags &= 3;
    } else if out.v15 == 8 {
        out.flags = (out.flags & 3) | R630JW_566428_STEREO_8;
    }
    out.ret = 0;
    out
}

// --- sub_588188 ---------------------------------------------------------------

pub struct R630Jw588Bits {
    pub buf: u64,
    pub nbits: u32,
    pub idx: usize,
    pub src: Vec<u8>,
}

impl R630Jw588Bits {
    pub fn new(src: &[u8]) -> Self {
        R630Jw588Bits {
            buf: 0,
            nbits: 0,
            idx: 0,
            src: src.to_vec(),
        }
    }

    fn refill(&mut self) {
        while self.nbits <= 56 && self.idx < self.src.len() {
            self.buf |= (self.src[self.idx] as u64) << self.nbits;
            self.idx += 1;
            self.nbits += 8;
        }
    }

    pub fn peek8(&mut self) -> u8 {
        self.refill();
        (self.buf & 0xFF) as u8
    }

    pub fn consume(&mut self, n: u32) {
        self.refill();
        self.buf >>= n;
        self.nbits = self.nbits.saturating_sub(n);
    }

    pub fn read(&mut self, n: u32) -> u32 {
        self.refill();
        let mask = (1u64 << n) - 1;
        let v = (self.buf & mask) as u32;
        self.consume(n);
        v
    }
}

/// Full decode with an explicit 8x256 transition-symbol table (row = state, col = buf low byte).
pub fn r630jw_588188_model(
    a2_nonzero: bool,
    a3: i32,
    bytes: &[u8],
    key_rows: &[u8; 8 * 256],
) -> (Vec<f32>, u32, usize) {
    let mut out = vec![0f32; R630JW_588188_MAX as usize];
    let mut reader = R630Jw588Bits::new(bytes);
    if !a2_nonzero {
        reader.refill();
        let mut i = 0;
        while i < R630JW_588188_MAX {
            let low = (reader.buf & 3) as u32;
            let (val, sign) = match low {
                1 => (-2.0f32, 2),
                3 => (2.0f32, 2),
                _ => (0.0f32, 1),
            };
            out[i as usize] = val;
            reader.consume(sign);
            i += a3;
        }
        return (out, 0, 0);
    }
    let mut state = 0usize;
    let mut pos = 0i32;
    let mut steps = 0usize;
    while pos < R630JW_588188_MAX {
        let key = reader.peek8();
        let sym = key_rows[state * R630JW_588188_ROW_BYTES + key as usize];
        let (next, advance, value) = R630JW_588188_STATE[sym as usize];
        state = next as usize;
        reader.consume(advance);
        steps += 1;
        match sym {
            0 | 1 => {
                let mut count = R630JW_588188_RUN_BASE;
                while reader.read(1) == 1 {
                    count += 1;
                }
                let sign = reader.read(1);
                out[pos as usize] = if sign == 1 {
                    count as f32
                } else {
                    -(count as f32)
                };
                if a3 + pos >= R630JW_588188_MAX {
                    return (out, sign, steps);
                }
                pos += a3;
            }
            2 | 3 => {
                let mut n = reader.read(R630JW_588188_RUN_BITS) + R630JW_588188_RUN_BASE;
                if pos + a3 * n as i32 > R630JW_588188_MAX {
                    n = ((R630JW_588188_MAX - pos) / a3) as u32;
                }
                if n == 0 {
                    if pos >= R630JW_588188_MAX {
                        return (out, 0, steps);
                    }
                    continue;
                }
                for _ in 0..n {
                    out[pos as usize] = 0.0;
                    pos += a3;
                }
                if pos >= R630JW_588188_MAX {
                    return (out, 0, steps);
                }
            }
            _ => {
                out[pos as usize] = f32::from_bits(value);
                if a3 + pos >= R630JW_588188_MAX {
                    return (out, value, steps);
                }
                pos += a3;
            }
        }
    }
    (out, 0, steps)
}

// --- sub_54B760 ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jw54Record {
    pub d0: i32,
    pub byte12: u8,
    pub d20: i32,
    pub d5: i32,
    pub d6: i32,
    pub d7: i32,
    pub d8: i32,
    pub d9: i32,
    pub d10: i32,
    pub d16: i32,
    pub d21: i32,
    pub byte48: i8,
    pub byte49: u8,
    pub byte56: u8,
    pub byte57: u8,
    pub byte58: u8,
    pub byte59: u8,
    pub word94: u16,
}

impl Default for R630Jw54Record {
    fn default() -> Self {
        R630Jw54Record {
            d0: 0,
            byte12: 0,
            d20: 0,
            d5: 0,
            d6: 0,
            d7: 0,
            d8: 0,
            d9: 0,
            d10: 0,
            d16: 0,
            d21: 0,
            byte48: 0,
            byte49: 0,
            byte56: 0,
            byte57: 0,
            byte58: 0,
            byte59: 0,
            word94: 0,
        }
    }
}

pub fn r630jw_54b760_record(
    rec: &mut R630Jw54Record,
    mut mem: impl FnMut(i32) -> i32,
    ev: &mut Vec<&'static str>,
) -> Option<i32> {
    if rec.byte12 != 1 || rec.d0 < 0 {
        return None;
    }
    if rec.d21 != 0 {
        let v6 = rec.byte59.wrapping_add(1);
        rec.byte59 = if v6 >= rec.byte57 { 0 } else { v6 };
        rec.word94 = 0;
        ev.push("567CFC");
        ev.push("567DA0");
    }
    let mut changed = false;
    if rec.d20 != 0 {
        let v10 = rec.byte58.wrapping_add(1);
        rec.byte58 = if v10 >= rec.byte56 { 0 } else { v10 };
        changed = true;
    }
    if rec.d5 != 0 {
        changed = true;
        let v12 = rec.d5.wrapping_add(rec.d7);
        rec.d7 = v12;
        if rec.d5 < 0 {
            if v12 <= rec.d6 {
                rec.d5 = 0;
                rec.d7 = rec.d6;
            }
        } else if v12 >= rec.d6 {
            rec.d5 = 0;
            rec.d7 = rec.d6;
        }
        if rec.d7 < 0 {
            ev.push("54B010");
            return Some(0);
        }
    }
    if rec.d8 != 0 {
        rec.d9 = rec.d9.wrapping_add(rec.d8);
        changed = true;
    }
    if rec.d10 == 0 {
        let v15 = rec.byte49.wrapping_add(1);
        rec.byte49 = v15;
        if v15 as i32 >= rec.byte48 as i32 {
            ev.push("54B010");
            return Some(0);
        }
        let idx = (rec.byte49 as i8) as i32;
        let base = rec.d16.wrapping_add(idx.wrapping_mul(8));
        let v18 = mem(base);
        rec.d10 = if v18 < 0 {
            R630JW_54B760_SIGNED_FIX as i32
        } else {
            v18
        };
        let v17_1 = mem(base + 4);
        rec.d8 = ((v17_1 << 16).wrapping_sub(rec.d9)) / rec.d10;
    }
    rec.d10 = rec.d10.wrapping_sub(1);
    if changed {
        ev.push("566670");
    }
    Some(0)
}

// --- sub_5156D0 ---------------------------------------------------------------

/// Table-driven lobby handshake.  `f450`/`f470`/`f890` are the three pollers;
/// returning `true` means the original call returned non-zero.
pub fn r630jw_5156d0_model(
    kind: &[u8],
    stop_flag: bool,
    mut f450: impl FnMut() -> bool,
    mut f470: impl FnMut() -> bool,
    mut f890: impl FnMut() -> bool,
) -> (i32, i32, Vec<&'static str>) {
    let mut ev = Vec::new();
    let mode = if kind == R630JW_5156D0_KNOCKOUT {
        R630JW_5156D0_MODE_KNOCKOUT
    } else if kind == R630JW_5156D0_TOURNAMENT {
        R630JW_5156D0_MODE_TOURNAMENT
    } else {
        0
    };
    ev.push("sprintf");
    ev.push("517920");
    while !f450() {
        if f890() {
            ev.push("517980");
            return (0, mode, ev);
        }
    }
    if f470() {
        ev.push("517360.0");
        while f470() {
            if f890() {
                ev.push("517980");
                return (0, mode, ev);
            }
        }
    }
    ev.push("4E4DC0");
    ev.push("copy_name");
    ev.push("853568=0");
    ev.push("517360.name");
    loop {
        if f470() {
            ev.push("517980");
            return (1, mode, ev);
        }
        if stop_flag {
            ev.push("517980");
            return (0, mode, ev);
        }
        if f890() {
            break;
        }
    }
    ev.push("517360.0");
    ev.push("517980");
    (0, mode, ev)
}

// --- sub_517070 ---------------------------------------------------------------

pub fn r630jw_517070_model(
    start: i16,
    mode_on: bool,
    mode_val: i32,
    hostonly_match: bool,
    match_label: impl Fn(usize) -> bool,
    live: &[bool],
) -> (i32, Vec<u8>) {
    let mut flags = Vec::new();
    let mut i = start;
    loop {
        let idx = (i - start) as usize;
        if !live.get(idx).copied().unwrap_or(false) {
            break;
        }
        let mut flag = 0u8;
        if mode_on {
            flag &= !1;
            if mode_val != 0 && (0..R630JW_517070_LABELS.len()).any(|k| match_label(k)) {
                flag |= 1;
            }
        } else if hostonly_match {
            flag |= 1;
        }
        flags.push(flag);
        i = i.wrapping_add(1);
    }
    (R630JW_517070_RESULT_STRIDE * i as i32, flags)
}

// --- sub_43BCA0 ---------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct R630Jw43Out {
    pub early: bool,
    pub v33: f32,
    pub v32: f32,
    pub out: [f32; 3],
    pub scaled_base: [f32; 3],
    pub events: Vec<&'static str>,
}

pub fn r630jw_43bca0_model(
    f364: u32,
    f368: u32,
    f356: f32,
    base_plus_delta: [f32; 3],
    pos: [f32; 3],
    a3: i32,
) -> R630Jw43Out {
    let mut events = Vec::new();
    if f364 == 0 || f368 == 0 {
        return R630Jw43Out {
            early: true,
            v33: 0.0,
            v32: 0.0,
            out: [0.0; 3],
            scaled_base: [0.0; 3],
            events,
        };
    }
    let c1 = f32::from_bits(R630JW_43BCA0_C1_BITS) as f64;
    let c2 = f32::from_bits(R630JW_43BCA0_C2_BITS) as f64;
    let v7 = R630JW_43BCA0_LOG2E * ((f356 as f64 + c1) * c2);
    let v33 = (1.0 / (2.0f64.powf(v7) + 1.0)) as f32;
    let v32 = 1.0 - v33;
    if a3 == 1 {
        events.push("5072D0");
        events.push("43A8A0");
        events.push("5070B0");
    }
    events.push("5070B0");
    events.push("506FB0");
    events.push("506E50");
    events.push("5072D0");
    let mut scaled = [0.0f32; 3];
    let mut out = [0.0f32; 3];
    for k in 0..3 {
        scaled[k] = base_plus_delta[k] * v32;
        out[k] = scaled[k] + pos[k] * v33;
    }
    R630Jw43Out {
        early: false,
        v33,
        v32,
        out,
        scaled_base: scaled,
        events,
    }
}

// --- sub_504BDC ---------------------------------------------------------------

pub fn r630jw_504bdc_type(c: u8) -> u32 {
    match c {
        b'd' => R630JW_504BDC_TYPE_D,
        b'v' => R630JW_504BDC_TYPE_V,
        b's' => R630JW_504BDC_TYPE_S,
        _ => 0,
    }
}

/// `KEY=VALUE\0...KEY=VALUE\0\0` section buffer -> pairs.
pub fn r630jw_504bdc_env(section: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut out = Vec::new();
    for line in section.split(|&b| b == 0) {
        if line.is_empty() {
            continue;
        }
        if let Some(eq) = line.iter().position(|&b| b == b'=') {
            out.push((line[..eq].to_vec(), line[eq + 1..].to_vec()));
        }
    }
    out
}

/// Returns (v5-1, offset of v7): 260-byte Filename buffer with NUL at `len`.
pub fn r630jw_504bdc_path(buf: &[u8], len: usize) -> (usize, usize) {
    let mut v4 = len;
    let mut v5 = R630JW_504BDC_FILENAME_LEN - len;
    while buf[v4] != b'\\' {
        v4 -= 1;
        v5 += 1;
    }
    (v5 - 1, v4 + 2)
}

// --- sub_427BE0 ---------------------------------------------------------------

pub fn r630jw_427be0_model(mode: i32, a3_nonzero: bool, field_12: i32) -> i32 {
    if mode == 1 {
        field_12 + if a3_nonzero { 29 } else { 27 }
    } else {
        field_12 + R630JW_427BE0_ADD_27
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R630JW_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    #[test]
    fn r630jw_code_pins_total() {
        assert_eq!(R630JW_FUNCS.len(), 12);
        assert_eq!(R630JW_PIN_DUMPS_AGREE, 7);
        assert_eq!(R630JW_TOTAL_BYTES, 5026);
        let mut total = 0u32;
        for f in R630JW_FUNCS.iter() {
            assert!(f.size >= 414 && f.size <= 423, "{} size", f.name);
            assert_eq!(f.sha256.len(), 64, "{} sha", f.name);
            assert!(f.test.starts_with("r630jw_"), "{} test", f.name);
            total += u32::from(f.size);
        }
        assert_eq!(total, R630JW_TOTAL_BYTES);
        assert_eq!(
            R630JW_FUNCS[0].sha256,
            "b9a48ee7262b95ace20b1f6b90eba912457e8feb93510d552033e60dd82f484d"
        );
        assert_eq!(R630JW_FUNCS[0].fnv64, 0x9613_DB49_D4C3_8DFF);
        assert_eq!(
            R630JW_FUNCS[11].sha256,
            "32c802a7d543515c8694c2a1c803069576e8c064b437eec6eb70343b9d15ed3c"
        );
        assert_eq!(R630JW_FUNCS[11].fnv64, 0x2710_4A2A_DF7A_FE22);
    }

    #[test]
    fn r630jw_505d70_row_fields() {
        assert_eq!(obs("505D70.7C4CE0"), [1; 7]);
        assert_eq!(obs("505D70.7C4B80"), [1; 7]);
        assert_eq!(obs("505D70.828950"), [0x6F72_7545; 7]);
        assert_eq!(obs("505D70.828954"), [0x6E61_6570; 7]);
        // first 8 bytes of the dumped buffer spell "European Tour\0".
        assert_eq!(
            &R630JW_505D70_STATUS[..8],
            &[0x45, 0x75, 0x72, 0x6F, 0x70, 0x65, 0x61, 0x6E]
        );
        assert_eq!(R630JW_505D70_HIGHLIGHT, 440);
        assert_eq!(R630JW_505D70_PLACEHOLDER, 398);
        let rows = [
            (3i32, 1.5f32, 7i32),
            (-1, 2.5, 9),
            (5, 0.0, -1),
            (-1, 0.25, -2),
        ];
        let (out, n) = r630jw_505d70_model(1, 1, &rows);
        assert_eq!(n, 4);
        assert_eq!(out.len(), 4);
        assert_eq!(out[0].tag, R630Jw505Tag::Text);
        assert_eq!(out[0].text_id, 3);
        assert_eq!(out[0].field2, 1.5);
        assert_eq!(out[0].field3, 7.0);
        assert_eq!(out[1].tag, R630Jw505Tag::Highlight);
        assert_eq!(out[1].text_id, 440);
        assert_eq!(out[2].tag, R630Jw505Tag::Text);
        assert_eq!(out[2].text_id, 5);
        assert_eq!(out[3].tag, R630Jw505Tag::Placeholder);
        assert_eq!(out[3].text_id, 398);
        // gate == 0 -> never the 440 highlight; v19==-1 becomes the placeholder.
        let (g, _) = r630jw_505d70_model(0, 1, &rows);
        assert_eq!(g[1].tag, R630Jw505Tag::Placeholder);
        assert_eq!(g[1].text_id, 398);
        // UTF-16 NUL-terminated copy.
        let src = [0x45u16, 0x75, 0x72, 0, 0x99];
        assert_eq!(r630jw_copy_nul16(&src), vec![0x45, 0x75, 0x72, 0]);
        assert_eq!(R630JW_505D70_STATUS_U16[7], 0);
    }

    #[test]
    fn r630jw_531de0_rgb565() {
        assert_eq!(R630JW_531DE0_TRANSPARENT, [0x7C0, 0x7E0]);
        // plain 5-6-5 masks are applied exactly as the pinned shifts say.
        assert_eq!(r630jw_rgb565(0x7C0), 0xFF00_F800, "green-middle word");
        assert_eq!(r630jw_rgb565(0xF800), 0xFFF9_0000);
        assert_eq!(r630jw_rgb565(0x07E0), 0xFF00_F800);
        assert_eq!(r630jw_rgb565(0x001F), 0xFF00_00F8);
        let mut pixels: Vec<u16> = vec![0; 16];
        pixels[0] = 0x7C0;
        pixels[2] = 0xF800;
        pixels[3] = 0x001F;
        let px = pixels.clone();
        let (out, ret, flag) = r630jw_pixel_model(
            r630jw_rgb565,
            R630JW_531DE0_TRANSPARENT,
            0,
            1,
            4,
            4,
            1,
            |i| px[i as usize],
        );
        assert_eq!(ret, 1);
        assert!(flag);
        assert_eq!(out[0], 0);
        assert_eq!(out[1], r630jw_rgb565(0));
        assert_eq!(out[2], 0xFFF9_0000);
        assert_eq!(out[3], 0xFF00_00F8);
        // 2 rows: row step truncates i*(a3/a6) and the row pitch is 2*a4 bytes.
        let mut grid: Vec<u16> = vec![0; 32];
        grid[0] = 0xF800;
        grid[8] = 0x001F;
        let g = grid.clone();
        let (o2, ret2, f2) = r630jw_pixel_model(
            r630jw_rgb565,
            R630JW_531DE0_TRANSPARENT,
            0,
            2,
            8,
            1,
            2,
            |i| g[i as usize],
        );
        assert_eq!(ret2, 2);
        assert!(!f2);
        assert_eq!(o2[0], 0xFFF9_0000);
        assert_eq!(o2[1], 0xFF00_00F8);
    }

    #[test]
    fn r630jw_5322b0_rgb555() {
        assert_eq!(R630JW_5322B0_TRANSPARENT, [0x83E0, 0x83C0]);
        assert_eq!(r630jw_rgb555(0x83E0), 0xFF00_F800);
        assert_eq!(r630jw_rgb555(0x7C00), 0xFFF8_0000);
        assert_eq!(r630jw_rgb555(0x03E0), 0xFF00_F800);
        assert_eq!(r630jw_rgb555(0x001F), 0xFF00_00F8);
        let mut pixels: Vec<u16> = vec![0; 8];
        pixels[0] = 0x83C0;
        pixels[1] = 0x7C00;
        pixels[2] = 0x03E0;
        pixels[3] = 0x001F;
        let px = pixels.clone();
        let (out, ret, flag) = r630jw_pixel_model(
            r630jw_rgb555,
            R630JW_5322B0_TRANSPARENT,
            0,
            1,
            4,
            4,
            1,
            |i| px[i as usize],
        );
        assert_eq!(ret, 1);
        assert!(flag);
        assert_eq!(out[0], 0);
        assert_eq!(out[1], 0xFFF8_0000);
        assert_eq!(out[2], 0xFF00_F800);
        assert_eq!(out[3], 0xFF00_00F8);
    }

    #[test]
    fn r630jw_4c0700_progress_machine() {
        assert_eq!(obs("4C0700.5B9A4C"), [100; 7]);
        assert_eq!(obs("4C0700.741CC4"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs("4C0700.741CD4"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs("4C0700.741D54"), [0; 7]);
        assert_eq!(obs("4C0700.741D60"), [0; 7]);
        let tbl = |i: i32| if i == 2 { 0x1234_5678u32 } else { 0 };
        // gate off keeps the previous sentinel
        let a = r630jw_4c0700_model(false, 100, 0x3F80_0001, 3, 5000, 0, tbl);
        assert_eq!(a.next_5b9a4c, 100);
        assert!(a.reward.is_none() && a.setup.is_none());
        // sentinel 100 branch: straight copy, no reward/setup
        let b = r630jw_4c0700_model(true, 100, 0x3F80_0001, 3, 5000, 0, tbl);
        assert_eq!(b.next_5b9a4c, 3);
        assert!(b.reward.is_none() && b.setup.is_none());
        // below 0.1f: no state change at all
        let c = r630jw_4c0700_model(true, 50, 0x3DCC_CCCC, 2, 5000, 0, tbl);
        assert_eq!(c.next_5b9a4c, 50);
        assert!(c.reward.is_none() && c.setup.is_none());
        // tier >= 2: tag 181 when dropping from 50 to 2; threshold table
        let d = r630jw_4c0700_model(true, 50, 0x3DCC_CCCD, 2, 2500, 0, tbl);
        assert_eq!(d.next_5b9a4c, 2);
        assert_eq!(d.tag, 181);
        assert_eq!(d.reward, Some((5200, 150)));
        assert!(d.setup.is_none());
        let e = r630jw_4c0700_model(true, 2, 0x3DCC_CCCD, 2, 4000, 0, tbl);
        assert_eq!(e.tag, 1);
        assert_eq!(e.reward, Some((7200, 250)));
        let f = r630jw_4c0700_model(true, 2, 0x3DCC_CCCD, 2, 1999, 0, tbl);
        assert_eq!(f.reward, Some((4200, 100)));
        let g = r630jw_4c0700_model(true, 2, 0x3DCC_CCCD, 2, 3001, 0, tbl);
        assert_eq!(g.reward, Some((6200, 200)));
        // mode 0 / 1 with scale > 1.0f: timer setup only when mode != 1
        let h = r630jw_4c0700_model(true, 5, 0x3F80_0001, 0, 2500, 2, tbl);
        assert_eq!(h.next_5b9a4c, 0);
        assert_eq!(h.setup, Some((32, 0x1234, [5000, 0, 0, 40000])));
        let i = r630jw_4c0700_model(true, 5, 0x3F80_0001, 1, 2500, 2, tbl);
        assert!(i.setup.is_none());
        let j = r630jw_4c0700_model(true, 5, 0x3F80_0000, 0, 2500, 2, tbl);
        assert!(j.setup.is_none());
        assert_eq!(R630JW_4C0700_TIMER_PARAM, [5000, 0, 0, 40000]);
    }

    #[test]
    fn r630jw_566428_wav_header() {
        let s = r630jw_566428_model(&[], 0);
        assert_eq!(s.rate, 22050);
        assert_eq!(s.flags, 1);
        assert_eq!(s.v15, 16);
        assert_eq!(s.ret, 0);
        let s = r630jw_566428_model(&[(129, 8)], 0);
        assert_eq!(s.flags, 9);
        let s = r630jw_566428_model(&[(131, 5)], 0);
        assert_eq!(s.flags, 0x19);
        let s = r630jw_566428_model(&[(131, 7)], 0);
        assert_eq!(s.flags, 0x0D);
        let s = r630jw_566428_model(&[(131, 9)], 0);
        assert_eq!(s.flags, 0x11);
        let s = r630jw_566428_model(&[(131, 2)], 0);
        assert_eq!(s.flags, 1);
        let s = r630jw_566428_model(&[(130, 2)], 0);
        assert_eq!(s.flags, 2);
        let s = r630jw_566428_model(&[(129, 8), (130, 3)], 0);
        assert_eq!(s.flags, 0x0B);
        let s = r630jw_566428_model(&[(132, 44100), (133, 1234)], 0);
        assert_eq!(s.rate, 44100);
        assert_eq!(s.a3, 1234);
        let s = r630jw_566428_model(
            &[(145, 7), (19, 8), (10, 9), (5, 0x1122_3344), (6, 0xAA)],
            0,
        );
        assert_eq!(s.a4[11], 7);
        assert_eq!(s.a4[9], 8);
        assert_eq!(s.a4[10], 9);
        assert_eq!(&s.a4[0..4], &[0x44, 0x33, 0x22, 0x11]);
        assert_eq!(s.a4[6], 0xAA);
        let s = r630jw_566428_model(&[], 0xFF);
        assert_eq!(s.flags, 1);
        assert_eq!(R630JW_566428_RATE, 22050);
    }

    #[test]
    fn r630jw_588188_state_table() {
        assert_eq!(obs("588188.5C90B4"), [0x0905_0604; 7]);
        assert_eq!(obs("588188.5C91B4"), [0x0F07_0B04; 7]);
        assert_eq!(obs("588188.5C92B4"), [1; 7]);
        assert_eq!(obs("588188.5C92B8"), [8; 7]);
        assert_eq!(obs("588188.5C92BC"), [0; 7]);
        assert_eq!(obs("588188.5C92F0"), [0; 7]);
        assert_eq!(obs("588188.5C92F4"), [2; 7]);
        assert_eq!(obs("588188.5C92F8"), [0xBF80_0000; 7]);
        assert_eq!(R630JW_588188_STATE[0], (1, 8, 0));
        assert_eq!(R630JW_588188_STATE[5], (0, 2, 0xBF80_0000));
        assert_eq!(R630JW_588188_STATE[6], (0, 2, 0x3F80_0000));
        assert_eq!(R630JW_588188_STATE[7], (0, 3, 0xBF80_0000));
        assert_eq!(&R630JW_588188_ROW0[..4], &[4, 6, 5, 9]);
        assert_eq!(&R630JW_588188_ROW100[..4], &[4, 11, 7, 15]);

        // constant fill: row for every state says symbol 6 (+1.0), next=0 advance=2
        let mut rows = [6u8; 8 * 256];
        for state in 0..8 {
            rows[state * 256] = 6;
        }
        let (out, ret, steps) = r630jw_588188_model(true, 1, &[0u8; 8], &rows);
        assert_eq!(steps, 108);
        assert_eq!(ret, 0x3F80_0000);
        assert!(out.iter().all(|&v| v == 1.0));

        // run-length symbol 0: after consuming 8 bits -> ones,ones,zero,sign=1 -> +9
        let mut rows = [4u8; 8 * 256];
        rows[0] = 0;
        let (out, ret, _) = r630jw_588188_model(true, 1, &[0x00, 0x0B, 0xFF, 0xFF], &rows);
        assert_eq!(out[0], 9.0);
        assert_eq!(ret, 0);
        assert_eq!(out[1], 0.0);

        // negative run: ones=0 then sign=0 -> -7
        let mut rows = [4u8; 8 * 256];
        rows[0] = 1;
        let (out, ret, _) = r630jw_588188_model(true, 1, &[0x00, 0x00, 0xFF, 0xFF], &rows);
        assert_eq!(out[0], -7.0);
        assert_eq!(ret, 0);

        // zero-run symbol 2: read6 == 0 -> n=7 zeros
        let mut rows = [2u8; 8 * 256];
        rows[0] = 2;
        let (out, ret, _) = r630jw_588188_model(true, 1, &[0u8; 16], &rows);
        assert!(out.iter().all(|&v| v == 0.0));
        assert_eq!(ret, 0);

        // -1.0 symbol 7
        let mut rows = [7u8; 8 * 256];
        rows[0] = 7;
        let (out, ret, _) = r630jw_588188_model(true, 1, &[0u8; 16], &rows);
        assert_eq!(out[0], -1.0);
        assert_eq!(ret, 0xBF80_0000);

        // a2 == 0 fallback: low2=1 -> -2.0, consume 2, then low2=0 -> 0.0
        let rows = [4u8; 8 * 256];
        let (out, _, _) = r630jw_588188_model(false, 1, &[0x01, 0x00], &rows);
        assert_eq!(out[0], -2.0);
        assert_eq!(out[1], 0.0);
        let (out, _, _) = r630jw_588188_model(false, 1, &[0x03, 0x00], &rows);
        assert_eq!(out[0], 2.0);
    }

    #[test]
    fn r630jw_54b760_record_step() {
        assert_eq!(obs("54B760.9EF372")[0], 0x0100_0020);
        assert_eq!(obs("54B760.9EF372")[5], 0x0001_0020);
        assert_eq!(obs("54B760.9EF378")[0], 0xBF4);
        assert_eq!(obs("54B760.9EF388")[0], 0x42F350);
        assert_eq!(obs("54B760.9EF388")[5], 0);
        assert_eq!(obs("54B760.9EF3B8")[0], 1184);
        assert_eq!(obs("54B760.9EF3B8")[5], 32);
        assert_eq!(R630JW_54B760_RECORDS, 32);
        assert_eq!(R630JW_54B760_RECORD_BYTES, 100);
        // inactive record: untouched
        let mut rec = R630Jw54Record::default();
        let mut ev = Vec::new();
        assert_eq!(r630jw_54b760_record(&mut rec, |_| 0, &mut ev), None);
        assert!(ev.is_empty());
        // active, d21: increments byte59 with wrap at byte57, clears word94
        let mut rec = R630Jw54Record {
            byte12: 1,
            d10: 100,
            d21: 1,
            byte57: 3,
            byte59: 2,
            word94: 7,
            byte48: 100,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert_eq!(r630jw_54b760_record(&mut rec, |_| 0, &mut ev), Some(0));
        assert_eq!(rec.byte59, 0);
        assert_eq!(rec.word94, 0);
        assert_eq!(ev, vec!["567CFC", "567DA0"]);
        // d20 arms byte58 modulo byte56
        let mut rec = R630Jw54Record {
            byte12: 1,
            d10: 100,
            d20: 1,
            byte56: 3,
            byte58: 2,
            byte48: 100,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert_eq!(r630jw_54b760_record(&mut rec, |_| 0, &mut ev), Some(0));
        assert_eq!(rec.byte58, 0);
        // d5 positive clamp at d6
        let mut rec = R630Jw54Record {
            byte12: 1,
            d10: 100,
            d5: 5,
            d6: 10,
            d7: 8,
            byte48: 100,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert_eq!(r630jw_54b760_record(&mut rec, |_| 0, &mut ev), Some(0));
        assert_eq!((rec.d5, rec.d7), (0, 10));
        // d5 negative clamp at d6
        let mut rec = R630Jw54Record {
            byte12: 1,
            d10: 100,
            d5: -5,
            d6: 10,
            d7: 8,
            byte48: 100,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert_eq!(r630jw_54b760_record(&mut rec, |_| 0, &mut ev), Some(0));
        assert_eq!((rec.d5, rec.d7), (0, 10));
        // negative d7 -> 54B010 early return
        let mut rec = R630Jw54Record {
            byte12: 1,
            d10: 100,
            d5: -5,
            d6: -10,
            d7: -8,
            byte48: 100,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert_eq!(r630jw_54b760_record(&mut rec, |_| 0, &mut ev), Some(0));
        assert_eq!(ev.last(), Some(&"54B010"));
        // d8 adds to d9
        let mut rec = R630Jw54Record {
            byte12: 1,
            d10: 100,
            d8: 4,
            d9: 10,
            byte48: 100,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert_eq!(r630jw_54b760_record(&mut rec, |_| 0, &mut ev), Some(0));
        assert_eq!(rec.d9, 14);
        // d10 == 0 reload: byte49 -> 1, idx=1, table base d16+8
        let mut rec = R630Jw54Record {
            byte12: 1,
            d10: 0,
            byte48: 10,
            byte49: 0,
            d16: 0x1000,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert_eq!(
            r630jw_54b760_record(&mut rec, |a| if a == 0x1008 { 3 } else { 16 }, &mut ev),
            Some(0)
        );
        assert_eq!(rec.byte49, 1);
        assert_eq!(rec.d10, 2); // loaded 3, then --d10
        assert_eq!(rec.d8, (16i32 << 16) / 3);
        assert_eq!(rec.d9, 0);
        // table value negative -> clamp to 0x7fffffff
        let mut rec = R630Jw54Record {
            byte12: 1,
            d10: 0,
            byte48: 10,
            byte49: 0,
            d16: 0x2000,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert_eq!(
            r630jw_54b760_record(&mut rec, |a| if a == 0x2008 { -1 } else { 0 }, &mut ev),
            Some(0)
        );
        assert_eq!(rec.d10, 0x7FFF_FFFE);
        assert_eq!(rec.d8, 0);
        // byte49 overflow at byte48 -> 54B010
        let mut rec = R630Jw54Record {
            byte12: 1,
            d10: 0,
            byte48: 10,
            byte49: 9,
            d16: 0x3000,
            ..Default::default()
        };
        let mut ev = Vec::new();
        assert_eq!(r630jw_54b760_record(&mut rec, |_| 0, &mut ev), Some(0));
        assert_eq!(ev.last(), Some(&"54B010"));
    }

    #[test]
    fn r630jw_5156d0_lobby_flow() {
        assert_eq!(obs("5156D0.7C4BF4"), [0; 7]);
        assert_eq!(obs("5156D0.852EE8"), [0; 7]);
        assert_eq!(obs("5156D0.852758"), [0; 7]);
        assert_eq!(obs("5156D0.853568"), [0; 7]);
        assert_eq!(obs("5156D0.85356C"), [0; 7]);
        assert_eq!(obs("5156D0.59E719"), [0x636F_6E4B; 7]);
        assert_eq!(obs("5156D0.59E722"), [0x7275_6F54; 7]);
        assert_eq!(obs("5156D0.59E72D"), [0x6E6E_6F43; 7]);
        assert_eq!(R630JW_5156D0_KNOCKOUT, b"Knockout");
        assert_eq!(R630JW_5156D0_TOURNAMENT, b"Tournament");
        assert_eq!(R630JW_5156D0_LOBBY_FMT, b"Connecting to %s lobby.\0");
        assert_eq!(
            R630JW_5156D0_HANDLERS,
            [0x0051_5E40, 0x0051_5E10, 0x0051_5D70]
        );
        // mode selection: f470 true on its 2nd poll -> ret 1 from the final loop.
        let mut k470 = vec![false, true].into_iter();
        let (ret, mode, ev) = r630jw_5156d0_model(
            b"Knockout",
            false,
            || true,
            || k470.next().unwrap_or(false),
            || false,
        );
        assert_eq!(mode, 2);
        assert_eq!(ret, 1);
        assert_eq!(ev.last(), Some(&"517980"));
        assert!(ev.contains(&"4E4DC0"));
        let mut t470 = vec![false, true].into_iter();
        let (ret, mode, _) = r630jw_5156d0_model(
            b"Tournament",
            false,
            || true,
            || t470.next().unwrap_or(false),
            || false,
        );
        assert_eq!(mode, 1);
        assert_eq!(ret, 1);
        let mut o470 = vec![false, true].into_iter();
        let (_, mode, _) = r630jw_5156d0_model(
            b"Other",
            false,
            || true,
            || o470.next().unwrap_or(false),
            || false,
        );
        assert_eq!(mode, 0);
        // immediate 517450 non-zero, f470 false initially, true in the final loop
        let mut f450 = vec![true].into_iter();
        let mut f470 = vec![false, true].into_iter();
        let mut f890 = Vec::<bool>::new().into_iter();
        let (ret, _, ev) = r630jw_5156d0_model(
            b"Other",
            false,
            || f450.next().unwrap_or(false),
            || f470.next().unwrap_or(false),
            || f890.next().unwrap_or(false),
        );
        assert_eq!(ret, 1);
        assert!(ev.contains(&"517360.name"));
        // f450 false then true; f890 eventually true -> return 0 after 517360(0)
        let mut f450 = vec![false, true].into_iter();
        let mut f470 = Vec::<bool>::new().into_iter();
        let mut f890 = vec![false, false, true].into_iter();
        let (ret, _, ev) = r630jw_5156d0_model(
            b"Other",
            false,
            || f450.next().unwrap_or(false),
            || f470.next().unwrap_or(false),
            || f890.next().unwrap_or(false),
        );
        assert_eq!(ret, 0);
        assert_eq!(ev.last(), Some(&"517980"));
        assert_eq!(ev[ev.len() - 2], "517360.0");
        // fail while waiting for the lobby
        let (ret, _, ev) = r630jw_5156d0_model(b"Other", false, || false, || false, || true);
        assert_eq!(ret, 0);
        assert_eq!(ev, vec!["sprintf", "517920", "517980"]);
    }

    #[test]
    fn r630jw_517070_menu_flags() {
        assert_eq!(obs("517070.82650C"), [1; 7]);
        assert_eq!(obs("517070.7C4BF4"), [0; 7]);
        assert_eq!(obs("517070.68DB34"), [4, 4, 4, 4, 4, 6, 4]);
        assert_eq!(obs("517070.68DB34_70"), [6; 7]);
        assert_eq!(
            obs("517070.68DB3C"),
            [0x48, 0x48, 0x48, 0x48, 0x48, 0x40, 0x48]
        );
        assert_eq!(obs("517070.68DC54"), [0x40; 7]);
        assert_eq!(obs("517070.59E80C"), [0x4143_4F4C; 7]);
        assert_eq!(obs("517070.59E8FC"), [0x7473_6F68; 7]);
        assert_eq!(R630JW_517070_LABELS.len(), 11);
        let live = [true, true, true, false];
        // 82650C != 0, 7C4BF4 == 0: only clear bit0 -> all zero
        let (ret, fl) = r630jw_517070_model(0, true, 0, false, |_| true, &live);
        assert_eq!(ret, 105); // 35 * 3
        assert_eq!(fl, vec![0, 0, 0]);
        // non-zero mode + any label match -> bit0 set
        let (_, fl) = r630jw_517070_model(0, true, 2, false, |k| k == 7, &live);
        assert_eq!(fl, vec![1, 1, 1]);
        let (_, fl) = r630jw_517070_model(0, true, 2, false, |_| false, &live);
        assert_eq!(fl, vec![0, 0, 0]);
        // 82650C == 0 branch: hostonly match sets bit0 and never clears
        let (_, fl) = r630jw_517070_model(0, false, 0, true, |_| false, &live);
        assert_eq!(fl, vec![1, 1, 1]);
        let (_, fl) = r630jw_517070_model(0, false, 0, false, |_| true, &live);
        assert_eq!(fl, vec![0, 0, 0]);
    }

    #[test]
    fn r630jw_43bca0_fog_blend() {
        assert_eq!(
            obs("43BCA0.660E88"),
            [0x65E550, 0x65E550, 0x65E550, 0x65E550, 0x65E550, 0, 0x65E550]
        );
        assert_eq!(obs("43BCA0.660DF0"), [0; 7]);
        assert_eq!(obs("43BCA0.592A45"), [0xBF00_0000; 7]);
        assert_eq!(obs("43BCA0.592A49"), [0xC149_0FD0; 7]);
        assert_eq!(obs("43BCA0.65E6B4"), [0; 7]); // +356
        assert_eq!(obs("43BCA0.65E6BC"), [0; 7]); // +364
        assert_eq!(obs("43BCA0.65E6C0"), [0; 7]); // +368
        assert_eq!(f32::from_bits(R630JW_43BCA0_C1_BITS), -0.5);
        assert_eq!(f32::from_bits(R630JW_43BCA0_C2_BITS), -12.566360473632812);
        // dumped object has +364 == 0 -> the early return path is the live one
        let early = r630jw_43bca0_model(0, 0, 0.0, [1.0, 2.0, 3.0], [0.0; 3], 0);
        assert!(early.early);
        assert!(early.events.is_empty());
        assert_eq!(early.out, [0.0; 3]);
        // midpoint x=0.5 -> v7 = 0 -> v33 = 0.5, v32 = 0.5
        let mid = r630jw_43bca0_model(1, 1, 0.5, [2.0, 4.0, 6.0], [10.0, 20.0, 30.0], 0);
        assert!(!mid.early);
        assert!((mid.v33 - 0.5).abs() < 1e-7);
        assert!((mid.v32 - 0.5).abs() < 1e-7);
        assert_eq!(mid.scaled_base, [1.0, 2.0, 3.0]);
        assert_eq!(mid.out, [6.0, 12.0, 18.0]);
        assert_eq!(mid.events, vec!["5070B0", "506FB0", "506E50", "5072D0"]);
        // x=0 -> v33 = 1/(2^9.064713+1) = 0.00186397135 (f64 exp2 of the same constants)
        let zero = r630jw_43bca0_model(1, 1, 0.0, [1.0, 1.0, 1.0], [0.0; 3], 1);
        assert!((zero.v33 - 0.0018639714).abs() < 1e-7, "{}", zero.v33);
        assert!((zero.v32 - 0.99813604).abs() < 1e-7);
        assert_eq!(zero.events.len(), 7);
        assert_eq!(zero.events[1], "43A8A0");
        // x=1 -> symmetric
        let one = r630jw_43bca0_model(1, 1, 1.0, [1.0, 1.0, 1.0], [0.0; 3], 0);
        assert!((one.v33 - 0.99813604).abs() < 1e-7);
    }

    #[test]
    fn r630jw_504bdc_ini() {
        assert_eq!(obs("504BDC.8287C0"), [8; 7]);
        assert_eq!(obs("504BDC.8287D4"), [1; 7]);
        assert_eq!(obs("504BDC.59A780"), [0x0036_7864; 7]);
        assert_eq!(obs("504BDC.59A784"), [0x7669_7264; 7]);
        assert_eq!(obs("504BDC.59A790"), [0x7268_745C; 7]);
        assert_eq!(obs("504BDC.59A79C"), [0x4152_4854; 7]);
        assert_eq!(obs("504BDC.59A7A4"), [0x656C_6946; 7]);
        assert_eq!(obs("504BDC.59A7AC"), [0x6570_7954; 7]);
        assert_eq!(obs("504BDC.59A7B4"), [0x5367_6F46; 7]);
        assert_eq!(obs("504BDC.59A7C0"), [0x6572_6944; 7]);
        assert_eq!(obs("504BDC.59A7D4"), [0x0056_4E45; 7]);
        assert_eq!(R630JW_504BDC_TYPE_D, 8);
        assert_eq!(r630jw_504bdc_type(b'd'), 8);
        assert_eq!(r630jw_504bdc_type(b'v'), 4);
        assert_eq!(r630jw_504bdc_type(b's'), 1);
        assert_eq!(r630jw_504bdc_type(b'x'), 0);
        assert_eq!(r630jw_504bdc_type(0), 0);
        assert_eq!(
            r630jw_504bdc_env(b"A=1\0B=two\0\0"),
            vec![
                (b"A".to_vec(), b"1".to_vec()),
                (b"B".to_vec(), b"two".to_vec())
            ]
        );
        let mut buf = vec![0u8; R630JW_504BDC_FILENAME_LEN];
        let path = b"C:\\Games\\NFS4\\nfs4.exe";
        buf[..path.len()].copy_from_slice(path);
        assert_eq!(path.len(), 22);
        assert_eq!(r630jw_504bdc_path(&buf, 22), (246, 15));
        assert_eq!(R630JW_504BDC_ENV_BUF, 0x2000);
        assert_eq!(R630JW_504BDC_TYPE_BUF, 0x10);
        assert_eq!(R630JW_504BDC_FILE_BUF, 0x40);
    }

    #[test]
    fn r630jw_427be0_index() {
        assert_eq!(obs("427BE0.7C4BEC"), [0; 7]);
        assert_eq!(obs("427BE0.5CEF98"), [0; 7]);
        assert_eq!(
            obs("427BE0.5CEF9C"),
            [
                0x0101_0101,
                0x0101_0101,
                0x0101_0101,
                0x0001_0101,
                0x0001_0101,
                0,
                0x0101_0101
            ]
        );
        assert_eq!(r630jw_427be0_model(0, true, 0), 27);
        assert_eq!(r630jw_427be0_model(0, false, 0), 27);
        assert_eq!(r630jw_427be0_model(1, false, 0), 27);
        assert_eq!(r630jw_427be0_model(1, true, 0), 29);
        assert_eq!(r630jw_427be0_model(1, true, 5), 34);
        // dumped 7C4BEC is 0 -> always +27; byte_5CEF98[4..7] are the set tail
        let tail = obs("427BE0.5CEF9C")[0];
        let bytes = tail.to_le_bytes();
        assert_eq!(bytes, [1, 1, 1, 1]);
    }
}
