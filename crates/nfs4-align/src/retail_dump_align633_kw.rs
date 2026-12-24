//! Round 633 Batch KW -- dump-numeric alignment of 24 functions (566..698 B).
//!
//! Evidence is restricted to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! state extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All 24 code ranges are byte-identical in 7/7 dumps (15010 bytes total).
//! `R633KW_OBS` holds the observed value in each of the seven dumps, in `R633KW_DUMPS`
//! order; the constant tables and tests below are table-driven over those values.

#![allow(dead_code)]

pub const R633KW_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R633KwFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R633KW_FUNCS: [R633KwFn; 24] = [
    R633KwFn {
        name: "sub_48FEA0",
        ea: 0x0048_FEA0,
        size: 566,
        sha256: "6dc50505f7ead1c6d6b37541fec2e0d783b236be8e3a4e1ad1a5e15d159a792c",
        fnv64: 0x4949_8114_C29F_7A71,
        semantic: "race settings menu refresh: flag 7C4BEC=1; mode 7C4BF4 in {1,2} clears 0x80 on gamelevel nodes and sets the gamelevel1 font, mode 3 toggles Bu/Ca flags; the subtitle node gets a formatted '<a> - <b>' title; ctx+92 = 530080(mode)",
        test: "r633kw_48fea0_modes",
    },
    R633KwFn {
        name: "sub_56D4A0",
        ea: 0x0056_D4A0,
        size: 566,
        sha256: "9d8c3b5e291fbb3ce501694e201f7fe28213e8d0f42217df17099bdbf3fa2de0",
        fnv64: 0x673D_E97E_1FB7_6A99,
        semantic: "depth-mode dispatch (8, 15, 16, 24, 32) to 56DAF0/56DB40/56DB90/56DC20; rect clipped to 5C447C/80/84/88; 8-aligned start, full bytes plus masked tail per row over 5C449C/5C4498 strides; 16-byte header offset",
        test: "r633kw_56d4a0_blit",
    },
    R633KwFn {
        name: "sub_47BFA0",
        ea: 0x0047_BFA0,
        size: 571,
        sha256: "d20e66e9c6dd90660ae0b2bb58b0574479b95f3238d996b66b909c70c7c68020",
        fnv64: 0xD3F5_D6A4_920C_5CA1,
        semantic: "widget layout: word fields at 88/90=163/187 and 132..166 table, dwords 96/100/104/108=127/223/79/127, six 534620 font probes at 176..186, text widths 49F240+15 at 160/168 with height 18, flag byte 8 |=0x80 &=~0x20, tail 47A0F0",
        test: "r633kw_47bfa0_layout",
    },
    R633KwFn {
        name: "sub_4F8040",
        ea: 0x004F_8040,
        size: 578,
        sha256: "23b924d0efe93ff8c2ca557ad6d68612377f0f92f6d1a79af88de728cca38749",
        fnv64: 0x850B_88E3_1795_E7D1,
        semantic: "SEH frame state machine: state 11 -> 4C29A0 -> 6/7 -> 4F77E0 -> 12 -> 4C2C00 -> 10; 49EA00(13) each step; globals 5C39AC=0 8287E8=0 8287E4=1 8287E0=2; after states 11/12 copy 821560 to 821564 and mask 821560 with FFFFF0FF",
        test: "r633kw_4f8040_state_machine",
    },
    R633KwFn {
        name: "sub_463F30",
        ea: 0x0046_3F30,
        size: 584,
        sha256: "ce66ebef3a03123a9933666ca44cbfc999619594e6e0df4a6835caeab0051f27",
        fnv64: 0xC94F_2656_1B79_836C,
        semantic: "race entry resolve: 450FC0(1,7C4B80); count>=2 scan 451060 entries for state v9[2]!=-1 && v9[1721]==7C4CDC -> 682190; else count 4510F0 matches of 473030; one match -> variant 2 plus formatted buffer, overflow beyond 0x80; tail 481A00(0,0,0,463E50)",
        test: "r633kw_463f30_entry",
    },
    R633KwFn {
        name: "sub_450330",
        ea: 0x0045_0330,
        size: 593,
        sha256: "46439818c15b97707c95e434f9949ff1cc3c975850c2e450d52a876c719e0426",
        fnv64: 0x4667_CA47_BFE8_B14D,
        semantic: "save slot compact: off_5B07A0[a1] stream, resolver 5B076C[a1] else 450220; record size 5B0734[a1]; ftell/record_size = count; count==1 -> 1; trim trailing zero records via 4536F0, chsize, second trim pass",
        test: "r633kw_450330_compact",
    },
    R633KwFn {
        name: "sub_51ACF0",
        ea: 0x0051_ACF0,
        size: 602,
        sha256: "12917cd61dd8597db64fc7a967a3ef6e229ffed28e0d28799f924557b6123d85",
        fnv64: 0x1484_E7AF_F97A_2C71,
        semantic: "label render: word146!=0 -> 536A10(key>>16+1) else 537820(0xFF000006 x4)+537950(0xFF004BBE); first value (word148>>16) drawn when flag2 ? (probe ? word136 : word132) : word134; second (word156>>16) with flag4 and 142/138/140",
        test: "r633kw_51acf0_labels",
    },
    R633KwFn {
        name: "sub_463290",
        ea: 0x0046_3290,
        size: 609,
        sha256: "ba8fb9367e20ddb44e6467a1bd50142f43bb363d5281ea6f2f247eac4cee36af",
        fnv64: 0xE75E_C527_2ACD_918D,
        semantic: "entry check: 451060(7C4B80,7C4CE0) nonzero with v10[2]!=-1 -> 6; key = *(5B21E4+116)>>16; 451120/451150; 451890 sample v14[5] >= v12 else 530080(1)+481E40; 476DD0; 450FC0 count<2 and 453090==2 fail; success fills 681DF8..681E0C and 481A00(0,0,0,462F30)",
        test: "r633kw_463290_gate",
    },
    R633KwFn {
        name: "sub_5325E0",
        ea: 0x0053_25E0,
        size: 610,
        sha256: "ce5e3bcca6d59b9ab614771a9c6ca80a725f4caf7a7cff44e8260713929b129d",
        fnv64: 0xF928_243F_5454_7884,
        semantic: "HUD texture decode: magic byte 126; width=(dword at +2)>>16, height=a1[1]>>16; each set 0x8000 sample averages 5-5-5 components with weight 4 per set 4-neighbour, re-packs 0x8000|R|G<<5|B<<10; returns 2*w*h and copies back",
        test: "r633kw_5325e0_decode",
    },
    R633KwFn {
        name: "sub_485B80",
        ea: 0x0048_5B80,
        size: 613,
        sha256: "157b549d9659b141947f1412c033c3ce5af337c1fa17ff0e4edf557e979370ca",
        fnv64: 0x4338_2A8D_8EC7_D5C3,
        semantic: "save slot operation: 489520 -> 488FF0 name; path '<base>Saves\\<name>.'; mode 7273A0 0 -> .rp4 (empty when name matches 530080), 1 -> .gst, 2 -> .kot, 3 -> .trn; 512770/485550/485480/4856F0 success -> 7 (mode 0) or 6; failure -> 485B20 and 2",
        test: "r633kw_485b80_save",
    },
    R633KwFn {
        name: "sub_4B64F0",
        ea: 0x004B_64F0,
        size: 613,
        sha256: "cb77d80f5965154f9ad464cc80c483ade811750250e7f80fe6408a744b3dd197",
        fnv64: 0x7D6A_CE38_2666_53C0,
        semantic: "vehicle state step: gate word200==8 && 7C4D04==0 -> 232=-1, 248 -> 4EFE50; else 4B8160 when 92!=0; dt from 9E6D54 via 216; 4B4AD0/4B4D00; f192 decays by 0.98 per tick while |f192| > |f132|/360; debug 825D84 -> color 0xFF000000/0xFF00FF00 and f180=661978, else integrate f176/f180/f184 by dt*0.0078125; copy 140..160; callback 272; 4B6820",
        test: "r633kw_4b64f0_step",
    },
    R633KwFn {
        name: "sub_51AF50",
        ea: 0x0051_AF50,
        size: 618,
        sha256: "62f9734527405e9c30a35982528ce1ef102a97d363b21f6af16f754b38c0c190",
        fnv64: 0xFF5C_8F9E_6954_A080,
        semantic: "key dispatch: valid codes 13, 0x4800, 0x4900, 0x5000, 0x5100 return 2 after 4EC710(a1,821B30,821B34)+42E0F0(37,127); 0x4900/0x4800 callback if flags&2 and ptr172+72; 0x5000/0x5100 if flags&4; 13 callback when 72B5B8 and (probe148 -> flag2 : probe156 and flag4)",
        test: "r633kw_51af50_keys",
    },
    R633KwFn {
        name: "sub_55E450",
        ea: 0x0055_E450,
        size: 619,
        sha256: "9705948a72df7ed19a29dedf640f2e7407c333f17c0347ebceeb152f766b3675",
        fnv64: 0xAC84_EEE2_4DC1_23DF,
        semantic: "line message callback: msg 1 CALLINFO, 2 CALLSTATE, 8 DEVSTATE, 12 REPLY, else unhandled; CALLSTATE code from a4: 0x40->12, 0x100->9, 0x4000->(a5 8->14, 0x20->12, 0x40->13 else 11), a4=1 -> 9EEB84=1, a4=2 -> 9EEB74=a1; REPLY a5!=0 -> code 15, busy",
        test: "r633kw_55e450_line",
    },
    R633KwFn {
        name: "sub_4945E0",
        ea: 0x0049_45E0,
        size: 635,
        sha256: "d1d2cdf9bce287ca888f18013b3bc9d8212af25d27cbb2cb41ab29858507aec1",
        fnv64: 0x4D5A_33BA_A6FD_BDAB,
        semantic: "race slot update: word88 1 clears low 7 bits then OR 0x81 unless mode==4 and !(tree30&4); word88 2 OR 0x81 if 826518==0; word104 path probes a124/a132, calls 506100/45F2E0, copies words 12/14 to ptr120+34/36; flag20 from 68DB3C[70*(x>>16)+70*(y>>16)]&0x20 when word26!=100; 4943E0 then 491990/490500 state sync and 490290",
        test: "r633kw_4945e0_update",
    },
    R633KwFn {
        name: "sub_4AA970",
        ea: 0x004A_A970,
        size: 639,
        sha256: "d3cf5e70a418d07db0b1a4533550801fda73ee9a686ec61e117958f50a1e2a62",
        fnv64: 0xADC4_63A3_701B_B5CF,
        semantic: "button draw switch on word116: 0 -> 1 x 537820(rect88), 1 -> 4 x, 2 -> 537B20(0xA0000060,0xA0000050,0xD0000020,0xD0000010) if 4AA050 and !490430, 3 -> done, 4 -> 9E8010 if 8287C0&1, 5 -> 4 x if 4AA050 and 480190==0; then call *(a1+112) if anything drew",
        test: "r633kw_4aa970_button",
    },
    R633KwFn {
        name: "sub_502370",
        ea: 0x0050_2370,
        size: 644,
        sha256: "0638bf65a83f5999f27a4ef618b03a06033e51328e1f0acf01fc7beede547eb0",
        fnv64: 0xE4ED_FE3C_CA80_850A,
        semantic: "actor body step: flags504&2 -> 40FF70; byte5!=0 or f32[32]<0.9 -> reset 313/320/324/325, clock312 rebase (anchor+500>=old ? anchor : old-500), 4F39C0+52B100; else 546FE0 basis, rotate f5..7 and (word210==0) f22..24 by matrix, gravity (0,-9.81,0), lane scale 5C0820[dword118], 5017B0/501800/501860, 52B100",
        test: "r633kw_502370_body",
    },
    R633KwFn {
        name: "sub_421130",
        ea: 0x0042_1130,
        size: 649,
        sha256: "6080f4b8a34ca4253c5c645b21edebd7b4d21da17a2a81cfdb9fccec94ecf11f",
        fnv64: 0xE352_716C_884D_E246,
        semantic: "race UI confirm (A): key 729284!=0 ? 7C3CFC : 7C3CF0; a1 in {1,3} only; a1==1 probe 4819F0: 1 -> active 7C3CE4=689E14=1 tag 592259 check 420E40; 0 -> inactive tag 592258 check 420DC0 (+421720); a1==3 active tag 530080(a3) check 420E40; 4200A0(98,key,...,729284==0); writes outcome to *a2",
        test: "r633kw_421130_select",
    },
    R633KwFn {
        name: "sub_462270",
        ea: 0x0046_2270,
        size: 649,
        sha256: "777d5d09d92f946228ac2fadd53df40e6ef133d3a02a8b8e1b5421ec054e652c",
        fnv64: 0x145D_4BE3_8632_FE27,
        semantic: "transform update: zero 776..784 and 740..748; 546FE0 basis; f788..796 = f5..7 x basis; f808=460DB0(52,z), 460DE0 -> f800/f804; f812=1-5470C0; 462030/461ED0; f764..772 = f776..784 x basis; f728..736 = f740..748 x basis; pos f20..28 += f764..772/32, f88..96 += f728..736/32; 461DC0",
        test: "r633kw_462270_transform",
    },
    R633KwFn {
        name: "sub_41CDC0",
        ea: 0x0041_CDC0,
        size: 664,
        sha256: "be646f9e07d92b01528438fc5ed39dccce48254590a9268e77c0021f730f74a2",
        fnv64: 0xA53A_51AD_9377_EA00,
        semantic: "gear/position string: seed 7 bytes 0x2D over 5ADCD8..; for i 0..6 mark char from 41CC00(a1,i): 'S' at boundaries 6-gap68 / gap72+7, 'O' outside, 'P' inside [7-gap68, gap72+6]; same for i+7; sprintf '%s %s'",
        test: "r633kw_41cdc0_display",
    },
    R633KwFn {
        name: "sub_420E90",
        ea: 0x0042_0E90,
        size: 667,
        sha256: "564cc51c95ac6c2de4a71c359d23aff59f8bfad6b0c25e47456ebb4dfef3fd0f",
        fnv64: 0x2B15_0FDA_4047_1FD6,
        semantic: "race UI confirm (B), complementary: a1==1 probe 4819F0: 1 -> inactive tag 592256 check 420DC0 (+421720); 0 -> active tag 592255 check 420E40; a1==3 inactive check 420DC0; 4200A0(98,key,...,729284==0); writes outcome to *a2",
        test: "r633kw_420e90_select",
    },
    R633KwFn {
        name: "sub_44E380",
        ea: 0x0044_E380,
        size: 668,
        sha256: "61e22dcd1fe6b15cdd1e4530c3c47319ed09e20f51541ff1c88892320fcedf30",
        fnv64: 0x1653_AE64_447E_8F6B,
        semantic: "chase camera anchor: active if byte504&0x20 && dword1772 && 7C4CF8; f1848..1856 = f8..16 + f64..72; copy 36 B 52 -> 1776; f1872..1880 = 3.5/15.0/30.0; f1884=f2668, f1888=f2672, f1900=0, f1904=1.0; 547340(v14,1776); 546FE0 basis at 1812; f1860..1868 = -(f1848..1856) x basis; 1892=&8AA3B8; scan ptr2584 rows stride 64 for byte 'S' with gates; else 1892=0",
        test: "r633kw_44e380_camera",
    },
    R633KwFn {
        name: "sub_4311F0",
        ea: 0x0043_11F0,
        size: 670,
        sha256: "7ce458ffcd8a1b2081aebd41e3fe3e8c55fde147b058a4cd6e769d42bcf9295d",
        fnv64: 0xB8F5_FA8B_6275_CE72,
        semantic: "visibility sweep: for each of 5E05B0 entries (stride 548, flag+4==0): probe 4E9830(point+2) against entry f39 + 661A88[j]+156, active other entries f39+, or 64F1A8 rows stride 96 dword+92!=0 with 547600(); when 853B5C&7!=0 and nothing set, clear active entries with word210==0, dword103 bits < 0.15f, |f23|<0.05, |f22|,|f24|<0.02",
        test: "r633kw_4311f0_visibility",
    },
    R633KwFn {
        name: "sub_49D5A0",
        ea: 0x0049_D5A0,
        size: 685,
        sha256: "ac50e5464e228de96b722ae07e90e39a7e24d6e0bb517c26f49bb03b55698554",
        fnv64: 0x5EA5_802B_896C_5E3D,
        semantic: "fade counters: four groups 72B58C/588/584/580; counter>0: increment, k=1-(old+1)*0.01, multiply 4/4/1/1 floats, 5471B0/49CE30; at count>=100 zero floats and reset counter; group 580 also 547C8C(0,16)/(?,64), 545B30, 4EF160",
        test: "r633kw_49d5a0_fade",
    },
    R633KwFn {
        name: "sub_4A5EA0",
        ea: 0x004A_5EA0,
        size: 698,
        sha256: "f5a92bf8fb1ca0e1967eef57d04b64b1d7c74ffa7185524225425f8f1ebb2041",
        fnv64: 0xA99D_9775_68DA_2EE3,
        semantic: "list scroll keys: 535480; code 13 two rectangle probes 4EC990 -> dec else inc; 0x4800 dec; 0x5000 inc; 0x4700 cursor=0; 0x4F00 = word94-word100; 0x4900 -= word100; 0x5100 += word100 wrap to word94-word100; return 2 on handled",
        test: "r633kw_4a5ea0_scroll",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R633KwObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R633KW_OBS: [R633KwObs; 145] = [
    R633KwObs {
        label: "48FEA0.flag",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R633KwObs {
        label: "48FEA0.mode",
        ea: 0x007C4BF4,
        vals: [0; 7],
    },
    R633KwObs {
        label: "48FEA0.ctx",
        ea: 0x005B8120,
        vals: [6893420; 7],
    },
    R633KwObs {
        label: "48FEA0.font",
        ea: 0x005B8120,
        vals: [0, 0, 0, 0, 0, 52530762, 0],
    },
    R633KwObs {
        label: "48FEA0.title0",
        ea: 0x00729200,
        vals: [541412943; 7],
    },
    R633KwObs {
        label: "48FEA0.title1",
        ea: 0x00729204,
        vals: [1497451600; 7],
    },
    R633KwObs {
        label: "48FEA0.title2",
        ea: 0x00729208,
        vals: [757092933; 7],
    },
    R633KwObs {
        label: "48FEA0.title3",
        ea: 0x0072920C,
        vals: [1852396320; 7],
    },
    R633KwObs {
        label: "48FEA0.title4",
        ea: 0x00729210,
        vals: [543517799; 7],
    },
    R633KwObs {
        label: "48FEA0.title5",
        ea: 0x00729214,
        vals: [1701011794; 7],
    },
    R633KwObs {
        label: "56D4A0.mode",
        ea: 0x005C448C,
        vals: [16; 7],
    },
    R633KwObs {
        label: "56D4A0.clip_l",
        ea: 0x005C447C,
        vals: [0; 7],
    },
    R633KwObs {
        label: "56D4A0.clip_t",
        ea: 0x005C4480,
        vals: [0; 7],
    },
    R633KwObs {
        label: "56D4A0.clip_r",
        ea: 0x005C4484,
        vals: [0; 7],
    },
    R633KwObs {
        label: "56D4A0.clip_b",
        ea: 0x005C4488,
        vals: [0; 7],
    },
    R633KwObs {
        label: "56D4A0.surf",
        ea: 0x005C44A0,
        vals: [
            86902832, 43321392, 44042288, 43452464, 43321392, 43321392, 42797104,
        ],
    },
    R633KwObs {
        label: "56D4A0.rowstep",
        ea: 0x005C44A0,
        vals: [2; 7],
    },
    R633KwObs {
        label: "56D4A0.base",
        ea: 0x005C4490,
        vals: [0; 7],
    },
    R633KwObs {
        label: "56D4A0.xstride",
        ea: 0x005C4498,
        vals: [0; 7],
    },
    R633KwObs {
        label: "56D4A0.dither",
        ea: 0x005C70CC,
        vals: [0; 7],
    },
    R633KwObs {
        label: "47BFA0.code",
        ea: 0x0047BFA0,
        vals: [3850982738; 7],
    },
    R633KwObs {
        label: "4F8040.g0",
        ea: 0x005C39AC,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4F8040.g1",
        ea: 0x008287E8,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4F8040.g2",
        ea: 0x008287E4,
        vals: [1; 7],
    },
    R633KwObs {
        label: "4F8040.g3",
        ea: 0x008287E0,
        vals: [2; 7],
    },
    R633KwObs {
        label: "4F8040.flags0",
        ea: 0x00821560,
        vals: [127; 7],
    },
    R633KwObs {
        label: "4F8040.flags1",
        ea: 0x00821564,
        vals: [895; 7],
    },
    R633KwObs {
        label: "463F30.sel",
        ea: 0x007C4B80,
        vals: [1; 7],
    },
    R633KwObs {
        label: "463F30.key",
        ea: 0x007C4CDC,
        vals: [0; 7],
    },
    R633KwObs {
        label: "463F30.d0",
        ea: 0x00682190,
        vals: [0; 7],
    },
    R633KwObs {
        label: "463F30.d1",
        ea: 0x00682194,
        vals: [0; 7],
    },
    R633KwObs {
        label: "463F30.d2",
        ea: 0x00682198,
        vals: [0; 7],
    },
    R633KwObs {
        label: "463F30.d3",
        ea: 0x0068219C,
        vals: [0; 7],
    },
    R633KwObs {
        label: "463F30.buf0",
        ea: 0x00682220,
        vals: [0; 7],
    },
    R633KwObs {
        label: "463F30.buf1",
        ea: 0x00682224,
        vals: [0; 7],
    },
    R633KwObs {
        label: "450330.rec0",
        ea: 0x005B0734,
        vals: [40; 7],
    },
    R633KwObs {
        label: "450330.rec1",
        ea: 0x005B0738,
        vals: [168; 7],
    },
    R633KwObs {
        label: "450330.rec2",
        ea: 0x005B073C,
        vals: [12; 7],
    },
    R633KwObs {
        label: "450330.rec3",
        ea: 0x005B0740,
        vals: [8880; 7],
    },
    R633KwObs {
        label: "450330.rec4",
        ea: 0x005B0744,
        vals: [172; 7],
    },
    R633KwObs {
        label: "450330.rec5",
        ea: 0x005B0748,
        vals: [108; 7],
    },
    R633KwObs {
        label: "450330.rec6",
        ea: 0x005B074C,
        vals: [336; 7],
    },
    R633KwObs {
        label: "450330.rec7",
        ea: 0x005B0750,
        vals: [5965500; 7],
    },
    R633KwObs {
        label: "450330.fh0",
        ea: 0x005B07A0,
        vals: [6788728; 7],
    },
    R633KwObs {
        label: "450330.mod0",
        ea: 0x005B076C,
        vals: [6788688; 7],
    },
    R633KwObs {
        label: "51ACF0.code",
        ea: 0x0051ACF0,
        vals: [2304069971; 7],
    },
    R633KwObs {
        label: "463290.sel",
        ea: 0x007C4B80,
        vals: [1; 7],
    },
    R633KwObs {
        label: "463290.selval",
        ea: 0x007C4CE0,
        vals: [1; 7],
    },
    R633KwObs {
        label: "463290.ptr",
        ea: 0x005B21E4,
        vals: [6943820; 7],
    },
    R633KwObs {
        label: "463290.ptr116",
        ea: 0x005B21E4,
        vals: [0; 7],
    },
    R633KwObs {
        label: "5325E0.code",
        ea: 0x005325E0,
        vals: [1465274707; 7],
    },
    R633KwObs {
        label: "485B80.mode",
        ea: 0x007273A0,
        vals: [0; 7],
    },
    R633KwObs {
        label: "485B80.code",
        ea: 0x00485B80,
        vals: [1448235347; 7],
    },
    R633KwObs {
        label: "4B64F0.mode",
        ea: 0x007C4D04,
        vals: [2; 7],
    },
    R633KwObs {
        label: "4B64F0.now",
        ea: 0x009E6D54,
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R633KwObs {
        label: "4B64F0.dbg",
        ea: 0x00825D84,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4B64F0.gate",
        ea: 0x005B04E0,
        vals: [1; 7],
    },
    R633KwObs {
        label: "4B64F0.shadow",
        ea: 0x0066197C,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4B64F0.color",
        ea: 0x00661978,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4B64F0.limit",
        ea: 0x0059894A,
        vals: [993397601; 7],
    },
    R633KwObs {
        label: "4B64F0.retain",
        ea: 0x0059894E,
        vals: [1065017672; 7],
    },
    R633KwObs {
        label: "4B64F0.stephi",
        ea: 0x00598956,
        vals: [1065353216; 7],
    },
    R633KwObs {
        label: "51AF50.w",
        ea: 0x00821B30,
        vals: [365, 365, 365, 365, 365, 359, 56],
    },
    R633KwObs {
        label: "51AF50.h",
        ea: 0x00821B34,
        vals: [460, 460, 460, 460, 460, 202, 103],
    },
    R633KwObs {
        label: "51AF50.enable",
        ea: 0x0072B5B8,
        vals: [0; 7],
    },
    R633KwObs {
        label: "51AF50.code",
        ea: 0x0051AF50,
        vals: [3850982737; 7],
    },
    R633KwObs {
        label: "55E450.line",
        ea: 0x009EEB74,
        vals: [0; 7],
    },
    R633KwObs {
        label: "55E450.state",
        ea: 0x009EEB84,
        vals: [0; 7],
    },
    R633KwObs {
        label: "55E450.code",
        ea: 0x009EEB88,
        vals: [0; 7],
    },
    R633KwObs {
        label: "55E450.msg",
        ea: 0x005C799C,
        vals: [0; 7],
    },
    R633KwObs {
        label: "55E450.dev",
        ea: 0x009EEB60,
        vals: [0; 7],
    },
    R633KwObs {
        label: "55E450.buf",
        ea: 0x009EEB8C,
        vals: [0; 7],
    },
    R633KwObs {
        label: "55E450.code0",
        ea: 0x0055E450,
        vals: [2203407955; 7],
    },
    R633KwObs {
        label: "4945E0.tree",
        ea: 0x0072939C,
        vals: [
            6867056, 6867056, 6867056, 6867056, 6867056, 6867152, 6867056,
        ],
    },
    R633KwObs {
        label: "4945E0.tree30",
        ea: 0x0072939C,
        vals: [2; 7],
    },
    R633KwObs {
        label: "4945E0.mode",
        ea: 0x007C4BF4,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4945E0.gate",
        ea: 0x00826518,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4945E0.slot",
        ea: 0x00729458,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4945E0.mask0",
        ea: 0x0068DB3C,
        vals: [72, 72, 72, 72, 72, 64, 72],
    },
    R633KwObs {
        label: "4945E0.ptr0",
        ea: 0x0068DB48,
        vals: [0, 0, 0, 0, 0, 52515786, 0],
    },
    R633KwObs {
        label: "4945E0.code",
        ea: 0x004945E0,
        vals: [2212858197; 7],
    },
    R633KwObs {
        label: "4AA970.tick",
        ea: 0x008287C0,
        vals: [8; 7],
    },
    R633KwObs {
        label: "4AA970.code",
        ea: 0x004AA970,
        vals: [1465274707; 7],
    },
    R633KwObs {
        label: "502370.tick",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R633KwObs {
        label: "502370.cmp",
        ea: 0x00853B64,
        vals: [512, 512, 512, 512, 512, 0, 512],
    },
    R633KwObs {
        label: "502370.tbl0",
        ea: 0x005C0820,
        vals: [1065353216; 7],
    },
    R633KwObs {
        label: "502370.tbl1",
        ea: 0x005C0824,
        vals: [1065353216; 7],
    },
    R633KwObs {
        label: "502370.tbl2",
        ea: 0x005C0828,
        vals: [1061158912; 7],
    },
    R633KwObs {
        label: "502370.tbl3",
        ea: 0x005C082C,
        vals: [1061997773; 7],
    },
    R633KwObs {
        label: "502370.code",
        ea: 0x00502370,
        vals: [1465274963; 7],
    },
    R633KwObs {
        label: "421130.mode",
        ea: 0x00729284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R633KwObs {
        label: "421130.a",
        ea: 0x007C3CFC,
        vals: [100, 100, 100, 100, 100, 97, 97],
    },
    R633KwObs {
        label: "421130.b",
        ea: 0x007C3CF0,
        vals: [100, 100, 100, 100, 100, 97, 97],
    },
    R633KwObs {
        label: "421130.active",
        ea: 0x007C3CE4,
        vals: [0; 7],
    },
    R633KwObs {
        label: "421130.flag",
        ea: 0x00689E14,
        vals: [0; 7],
    },
    R633KwObs {
        label: "421130.qword",
        ea: 0x005CEB98,
        vals: [0; 7],
    },
    R633KwObs {
        label: "462270.u0",
        ea: 0x005B2184,
        vals: [0; 7],
    },
    R633KwObs {
        label: "462270.u1",
        ea: 0x005B2188,
        vals: [1065353216; 7],
    },
    R633KwObs {
        label: "462270.u2",
        ea: 0x005B218C,
        vals: [0; 7],
    },
    R633KwObs {
        label: "462270.dt",
        ea: 0x00593C25,
        vals: [1023410176; 7],
    },
    R633KwObs {
        label: "41CDC0.ptr",
        ea: 0x0064F1A4,
        vals: [
            96694316, 53112876, 53833772, 53243948, 53112876, 0, 52588588,
        ],
    },
    R633KwObs {
        label: "41CDC0.gap0a",
        ea: 0x0064F1A4,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R633KwObs {
        label: "41CDC0.gap0b",
        ea: 0x0064F1A4,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R633KwObs {
        label: "41CDC0.seed0",
        ea: 0x005ADCD8,
        vals: [32; 7],
    },
    R633KwObs {
        label: "41CDC0.seed1",
        ea: 0x005ADCDC,
        vals: [0; 7],
    },
    R633KwObs {
        label: "41CDC0.seed2",
        ea: 0x005ADCE0,
        vals: [32; 7],
    },
    R633KwObs {
        label: "41CDC0.seed3",
        ea: 0x005ADCE4,
        vals: [0; 7],
    },
    R633KwObs {
        label: "41CDC0.code",
        ea: 0x0041CDC0,
        vals: [1465274707; 7],
    },
    R633KwObs {
        label: "420E90.a",
        ea: 0x007C3CFC,
        vals: [100, 100, 100, 100, 100, 97, 97],
    },
    R633KwObs {
        label: "420E90.b",
        ea: 0x007C3CF0,
        vals: [100, 100, 100, 100, 100, 97, 97],
    },
    R633KwObs {
        label: "420E90.active",
        ea: 0x007C3CE4,
        vals: [0; 7],
    },
    R633KwObs {
        label: "420E90.flag",
        ea: 0x00689E14,
        vals: [0; 7],
    },
    R633KwObs {
        label: "420E90.code",
        ea: 0x00420E90,
        vals: [1465274707; 7],
    },
    R633KwObs {
        label: "44E380.cf8",
        ea: 0x007C4CF8,
        vals: [0; 7],
    },
    R633KwObs {
        label: "44E380.actor504",
        ea: 0x00661A88,
        vals: [5, 5, 5, 5, 5, 0, 5],
    },
    R633KwObs {
        label: "44E380.actor1772",
        ea: 0x00661A88,
        vals: [0; 7],
    },
    R633KwObs {
        label: "44E380.code",
        ea: 0x0044E380,
        vals: [1448235347; 7],
    },
    R633KwObs {
        label: "4311F0.count",
        ea: 0x005E05B0,
        vals: [12, 12, 12, 12, 12, 0, 12],
    },
    R633KwObs {
        label: "4311F0.camcount",
        ea: 0x007C4D44,
        vals: [8; 7],
    },
    R633KwObs {
        label: "4311F0.obscount",
        ea: 0x0064F194,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R633KwObs {
        label: "4311F0.tick",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R633KwObs {
        label: "4311F0.epsylo",
        ea: 0x00592834,
        vals: [2576980378; 7],
    },
    R633KwObs {
        label: "4311F0.epsyhi",
        ea: 0x00592834,
        vals: [1068079513; 7],
    },
    R633KwObs {
        label: "4311F0.epsxzlo",
        ea: 0x0059283C,
        vals: [1202590843; 7],
    },
    R633KwObs {
        label: "4311F0.epsxzhi",
        ea: 0x0059283C,
        vals: [1066695393; 7],
    },
    R633KwObs {
        label: "4311F0.flow",
        ea: 0x005CF3B4,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4311F0.f39",
        ea: 0x005CF3B0,
        vals: [
            1061635425, 1061635425, 1061635425, 1061635425, 1061635425, 0, 1061635425,
        ],
    },
    R633KwObs {
        label: "4311F0.fx",
        ea: 0x005CF3B0,
        vals: [
            3289304588, 3289304588, 3289304588, 3289304588, 3289304588, 0, 3289304588,
        ],
    },
    R633KwObs {
        label: "4311F0.fy",
        ea: 0x005CF3B0,
        vals: [
            1108636244, 1108636244, 1108636244, 1108636244, 1108636244, 0, 1108636244,
        ],
    },
    R633KwObs {
        label: "4311F0.fz",
        ea: 0x005CF3B0,
        vals: [
            3290441910, 3290441910, 3290441910, 3290441910, 3290441910, 0, 3290441910,
        ],
    },
    R633KwObs {
        label: "4311F0.cam0",
        ea: 0x00661A88,
        vals: [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248],
    },
    R633KwObs {
        label: "4311F0.cam0f",
        ea: 0x00661A88,
        vals: [
            1075956582, 1075956582, 1075956582, 1075956582, 1075956582, 0, 1075956582,
        ],
    },
    R633KwObs {
        label: "4311F0.obs0",
        ea: 0x0064F1A8,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4311F0.code",
        ea: 0x004311F0,
        vals: [1465012563; 7],
    },
    R633KwObs {
        label: "49D5A0.c0",
        ea: 0x0072B58C,
        vals: [0; 7],
    },
    R633KwObs {
        label: "49D5A0.c1",
        ea: 0x0072B588,
        vals: [0; 7],
    },
    R633KwObs {
        label: "49D5A0.c2",
        ea: 0x0072B584,
        vals: [0; 7],
    },
    R633KwObs {
        label: "49D5A0.c3",
        ea: 0x0072B580,
        vals: [0; 7],
    },
    R633KwObs {
        label: "49D5A0.step",
        ea: 0x005978F0,
        vals: [1008981770; 7],
    },
    R633KwObs {
        label: "49D5A0.f0",
        ea: 0x0072B548,
        vals: [0; 7],
    },
    R633KwObs {
        label: "49D5A0.f4",
        ea: 0x0072B558,
        vals: [0; 7],
    },
    R633KwObs {
        label: "49D5A0.f8",
        ea: 0x0072B568,
        vals: [0; 7],
    },
    R633KwObs {
        label: "49D5A0.fc",
        ea: 0x0072B56C,
        vals: [0; 7],
    },
    R633KwObs {
        label: "49D5A0.flag",
        ea: 0x0072B448,
        vals: [0; 7],
    },
    R633KwObs {
        label: "4A5EA0.code",
        ea: 0x004A5EA0,
        vals: [2304071505; 7],
    },
];

pub fn r633kw_obs(label: &str) -> [u32; 7] {
    for o in R633KW_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// 48FEA0 -- race settings menu refresh
// ---------------------------------------------------------------------------

pub const R633KW_48FEA0_FLAG: u32 = 0x007C_4BEC;
pub const R633KW_48FEA0_MODE: u32 = 0x007C_4BF4;
pub const R633KW_48FEA0_CTX_FONT: u32 = 92;
pub const R633KW_48FEA0_NODE_FLAGS: u32 = 8;
pub const R633KW_48FEA0_NODE_FONT: u32 = 20;
pub const R633KW_48FEA0_NODE_TITLE: u32 = 88;
pub const R633KW_48FEA0_TITLE_DWORDS: u32 = 6;
pub const R633KW_48FEA0_MODE_ALT: u32 = 3;
pub const R633KW_48FEA0_FLAG_HI: u8 = 0x80;
pub const R633KW_48FEA0_FLAG_TEXT: u8 = 0x01;
pub const R633KW_48FEA0_FLAG_BOTH: u8 = 0x81;
pub const R633KW_48FEA0_FLAG_CLEAR: u8 = 0x7E;

pub fn r633kw_48fea0_classic(mode: u32) -> bool {
    mode == 1 || mode == 2
}

pub fn r633kw_48fea0_gamelevel_flags(old: u8, mode: u32) -> u8 {
    if r633kw_48fea0_classic(mode) {
        old & !R633KW_48FEA0_FLAG_HI
    } else {
        old | R633KW_48FEA0_FLAG_HI
    }
}

pub fn r633kw_48fea0_gamelevel_font(mode: u32, classic_font: u32) -> u32 {
    if r633kw_48fea0_classic(mode) {
        classic_font
    } else {
        0
    }
}

pub fn r633kw_48fea0_opponent_bu(old: u8, mode: u32) -> u8 {
    if mode == R633KW_48FEA0_MODE_ALT {
        old | R633KW_48FEA0_FLAG_TEXT
    } else {
        old & !R633KW_48FEA0_FLAG_TEXT
    }
}

pub fn r633kw_48fea0_opponent_ca(old: u8, mode: u32) -> u8 {
    if mode == R633KW_48FEA0_MODE_ALT {
        old | R633KW_48FEA0_FLAG_BOTH
    } else {
        old & R633KW_48FEA0_FLAG_CLEAR
    }
}

pub fn r633kw_48fea0_subtitle(a: &str, b: &str) -> String {
    format!("{a} - {b}")
}

// ---------------------------------------------------------------------------
// 56D4A0 -- clipped depth-mode blit
// ---------------------------------------------------------------------------

pub const R633KW_56D4A0_DEPTH8: u8 = 8;
pub const R633KW_56D4A0_DEPTH15: u8 = 15;
pub const R633KW_56D4A0_DEPTH16: u8 = 16;
pub const R633KW_56D4A0_DEPTH24: u8 = 24;
pub const R633KW_56D4A0_DEPTH32: u8 = 32;
pub const R633KW_56D4A0_ROUTE_A: u32 = 0x0056_DAF0;
pub const R633KW_56D4A0_ROUTE_B: u32 = 0x0056_DB40;
pub const R633KW_56D4A0_ROUTE_C: u32 = 0x0056_DB90;
pub const R633KW_56D4A0_ROUTE_D: u32 = 0x0056_DC20;
pub const R633KW_56D4A0_ALIGN: i32 = 8;
pub const R633KW_56D4A0_HEADER_BYTES: i32 = 16;

/// Route selector: 0 -> 56DAF0, 1 -> 56DB40, 2 -> 56DB90, 3 -> 56DC20.
pub fn r633kw_56d4a0_route(mode: u8) -> Option<u8> {
    match mode {
        8 => Some(0),
        15 | 16 => Some(1),
        24 => Some(2),
        32 => Some(3),
        _ => None,
    }
}

pub fn r633kw_56d4a0_route_target(route: u8) -> u32 {
    match route {
        0 => R633KW_56D4A0_ROUTE_A,
        1 => R633KW_56D4A0_ROUTE_B,
        2 => R633KW_56D4A0_ROUTE_C,
        3 => R633KW_56D4A0_ROUTE_D,
        _ => 0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R633Kw56Clip {
    pub xoff: i32,
    pub yoff: i32,
    pub width: i32,
    pub height: i32,
}

pub fn r633kw_56d4a0_clip(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) -> Option<R633Kw56Clip> {
    let xoff = if x < left { left - x } else { 0 };
    let yoff = if y < top { top - y } else { 0 };
    let width = if x + w > right { right - x } else { w };
    let height = if y + h > bottom { bottom - y } else { h };
    if width >= 0 && height >= 0 && xoff < width && yoff < height {
        Some(R633Kw56Clip {
            xoff,
            yoff,
            width,
            height,
        })
    } else {
        None
    }
}

/// (aligned offset, full bytes, tail bits, tail mask)
pub fn r633kw_56d4a0_span(xoff: i32, width: i32) -> (i32, i32, i32, u8) {
    let aligned = xoff & !(R633KW_56D4A0_ALIGN - 1);
    let v12 = width - aligned;
    let full = v12 >> 3;
    let tail = v12 - (full << 3);
    let mask = if tail != 0 {
        ((-1i8).wrapping_shl((8 - tail) as u32)) as u8
    } else {
        0
    };
    (aligned, full, tail, mask)
}

pub fn r633kw_56d4a0_start(aligned: i32, add: i32, yoff: i32, yadd: i32, a4: i32, a8: i32) -> i32 {
    ((aligned + add) >> 3) + a8 * (yoff + yadd) + a4 + R633KW_56D4A0_HEADER_BYTES
}

// ---------------------------------------------------------------------------
// 47BFA0 -- widget layout table
// ---------------------------------------------------------------------------

pub const R633KW_47BFA0_WORDS: [(u32, u16); 18] = [
    (88, 163),
    (90, 187),
    (132, 22),
    (134, 40),
    (136, 100),
    (138, 100),
    (140, 22),
    (142, 15),
    (144, 15),
    (146, 100),
    (148, 107),
    (150, 115),
    (152, 40),
    (154, 15),
    (156, 162),
    (158, 15),
    (164, 138),
    (166, 15),
];
pub const R633KW_47BFA0_DEFAULTS: [(u32, u16); 2] = [(88, 80), (90, 80)];
pub const R633KW_47BFA0_DWORDS: [(u32, u32); 4] = [(96, 127), (100, 223), (104, 79), (108, 127)];
pub const R633KW_47BFA0_ZERO_DWORD: (u32, u32) = (128, 0);
pub const R633KW_47BFA0_FONT_WORDS: [u32; 6] = [176, 178, 180, 182, 184, 186];
pub const R633KW_47BFA0_ZERO_WORDS: [u32; 2] = [172, 174];
pub const R633KW_47BFA0_TEXT_WIDTH_WORDS: [u32; 2] = [160, 168];
pub const R633KW_47BFA0_TEXT_HEIGHT_WORDS: [u32; 2] = [162, 170];
pub const R633KW_47BFA0_TEXT_HEIGHT: u16 = 18;
pub const R633KW_47BFA0_TEXT_PAD: u16 = 15;
pub const R633KW_47BFA0_FLAG_ON: u8 = 0x80;
pub const R633KW_47BFA0_FLAG_OFF: u8 = 0x20;

pub fn r633kw_47bfa0_default(old: u16) -> u16 {
    if old == 0 {
        80
    } else {
        old
    }
}

pub fn r633kw_47bfa0_text_width(base: u16) -> u16 {
    base.wrapping_add(R633KW_47BFA0_TEXT_PAD)
}

pub fn r633kw_47bfa0_flags(old: u8) -> u8 {
    (old | R633KW_47BFA0_FLAG_ON) & !R633KW_47BFA0_FLAG_OFF
}

// ---------------------------------------------------------------------------
// 4F8040 -- SEH frame state machine
// ---------------------------------------------------------------------------

pub const R633KW_4F8040_INIT_STATE: i32 = 11;
pub const R633KW_4F8040_FINAL_STATE: i32 = 10;
pub const R633KW_4F8040_STEP_MSG: u32 = 13;
pub const R633KW_4F8040_MASK: u32 = 0xFFFF_F0FF;
pub const R633KW_4F8040_GLOBALS: [(u32, u32); 4] = [
    (0x005C_39AC, 0),
    (0x0082_87E8, 0),
    (0x0082_87E4, 1),
    (0x0082_87E0, 2),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R633Kw4fRoute {
    Case6,
    Case7,
    Case11,
    Case12,
    Default11,
}

pub fn r633kw_4f8040_route(state: i32) -> R633Kw4fRoute {
    match state {
        6 => R633Kw4fRoute::Case6,
        7 => R633Kw4fRoute::Case7,
        11 => R633Kw4fRoute::Case11,
        12 => R633Kw4fRoute::Case12,
        _ => R633Kw4fRoute::Default11,
    }
}

/// Target implemented by the branch (0 for the default reset to state 11).
pub fn r633kw_4f8040_target(route: R633Kw4fRoute) -> u32 {
    match route {
        R633Kw4fRoute::Case6 | R633Kw4fRoute::Case7 => 0x004F_77E0,
        R633Kw4fRoute::Case11 => 0x004C_29A0,
        R633Kw4fRoute::Case12 => 0x004C_2C00,
        R633Kw4fRoute::Default11 => 0,
    }
}

/// (v6, v7) written after the branch
pub fn r633kw_4f8040_after(route: R633Kw4fRoute) -> (i32, i32) {
    match route {
        R633Kw4fRoute::Case6 => (2, 0),
        R633Kw4fRoute::Case7 => (2, 1),
        R633Kw4fRoute::Case11 => (0, 0),
        R633Kw4fRoute::Case12 => (1, 0),
        R633Kw4fRoute::Default11 => (0, 0),
    }
}

/// (copied 821564 value, masked 821560 value)
pub fn r633kw_4f8040_save_flags(flags: u32) -> (u32, u32) {
    (flags, flags & R633KW_4F8040_MASK)
}

// ---------------------------------------------------------------------------
// 463F30 -- race entry resolve
// ---------------------------------------------------------------------------

pub const R633KW_463F30_ENTRY_DWORDS: u32 = 2220;
pub const R633KW_463F30_STATE_DWORD: u32 = 2;
pub const R633KW_463F30_KEY_DWORD: u32 = 1721;
pub const R633KW_463F30_MIN_ENTRIES: i32 = 2;
pub const R633KW_463F30_BUFFER_BYTES: usize = 0x80;
pub const R633KW_463F30_TRACE_LIMIT: u32 = 40;
pub const R633KW_463F30_TRACE_CODE: u32 = 218;
pub const R633KW_463F30_ONE_MATCH: i32 = 2;
pub const R633KW_463F30_MANY_MATCH: i32 = 1;

pub fn r633kw_463f30_has_key_match(entries: &[(i32, u32)], key: u32) -> bool {
    entries.iter().any(|&(state, k)| state != -1 && k == key)
}

pub fn r633kw_463f30_match_count(ids: &[u32], first: u32) -> usize {
    ids.iter().filter(|&&x| x == first).count()
}

pub fn r633kw_463f30_variant(matches: usize) -> i32 {
    if matches == 1 {
        R633KW_463F30_ONE_MATCH
    } else {
        R633KW_463F30_MANY_MATCH
    }
}

pub fn r633kw_463f30_overflow(len: usize) -> bool {
    len + 1 > R633KW_463F30_BUFFER_BYTES
}

pub fn r633kw_463f30_tail(s: &str) -> Option<&str> {
    s.rfind('\\').map(|i| &s[i + 1..])
}

// ---------------------------------------------------------------------------
// 450330 -- save slot compaction
// ---------------------------------------------------------------------------

pub const R633KW_450330_RECORD_SIZES: [u32; 8] = [40, 168, 12, 8880, 172, 108, 336, 5_965_500];
pub const R633KW_450330_FILE_HANDLES: [u32; 8] = [
    0x0067_9678,
    0x0067_96A0,
    0x0067_9748,
    0x0067_9754,
    0x0067_BA04,
    0x0067_BAB0,
    0x0067_BB1C,
    0x005B_06D8,
];
pub const R633KW_450330_MODULES: [u32; 8] = [
    0x0067_9650,
    0x0067_9654,
    0x0067_965C,
    0x0067_9660,
    0x0067_9658,
    0x0067_9664,
    0x0067_9668,
    0x0203_0202,
];

pub fn r633kw_450330_record_count(file_len: u32, slot: usize) -> u32 {
    file_len / R633KW_450330_RECORD_SIZES[slot]
}

pub fn r633kw_450330_new_size(records: u32, slot: usize) -> u64 {
    records as u64 * R633KW_450330_RECORD_SIZES[slot] as u64
}

pub fn r633kw_450330_trim_trailing(
    count: u32,
    mut record_ok: impl FnMut(u32) -> bool,
    mut flag_zero: impl FnMut(u32) -> bool,
) -> u32 {
    let mut n = count;
    while n > 1 && record_ok(n) && flag_zero(n) {
        n -= 1;
    }
    n
}

// ---------------------------------------------------------------------------
// 51ACF0 -- label render
// ---------------------------------------------------------------------------

pub const R633KW_51ACF0_COLOR_BG: u32 = 0xFF00_0006;
pub const R633KW_51ACF0_COLOR_TEXT: u32 = 0xFF00_4BBE;
pub const R633KW_51ACF0_FLAG_2: u8 = 2;
pub const R633KW_51ACF0_FLAG_4: u8 = 4;
pub const R633KW_51ACF0_PROMPT_WORD: u32 = 146;
pub const R633KW_51ACF0_KEY_WORD: u32 = 10;
pub const R633KW_51ACF0_FIRST_WORDS: [u32; 3] = [132, 134, 136];
pub const R633KW_51ACF0_SECOND_WORDS: [u32; 3] = [138, 140, 142];
pub const R633KW_51ACF0_VALUE_WORDS: [u32; 2] = [148, 156];

pub fn r633kw_51acf0_prompt_index(word10: u32) -> u32 {
    (word10 >> 16) + 1
}

pub fn r633kw_51acf0_first_visible(
    flags: u8,
    w132: u16,
    w134: u16,
    w136: u16,
    probe: bool,
) -> bool {
    if flags & R633KW_51ACF0_FLAG_2 != 0 {
        if probe {
            w136 != 0
        } else {
            w132 != 0
        }
    } else {
        w134 != 0
    }
}

pub fn r633kw_51acf0_second_visible(
    flags: u8,
    w138: u16,
    w140: u16,
    w142: u16,
    probe: bool,
) -> bool {
    if flags & R633KW_51ACF0_FLAG_4 != 0 {
        if probe {
            w142 != 0
        } else {
            w138 != 0
        }
    } else {
        w140 != 0
    }
}

// ---------------------------------------------------------------------------
// 463290 -- entry gate
// ---------------------------------------------------------------------------

pub const R633KW_463290_RETRY: i32 = 6;
pub const R633KW_463290_STATE_DWORD: u32 = 2;
pub const R633KW_463290_KEY_OFF: u32 = 116;
pub const R633KW_463290_WINDOW_INDEX: usize = 5;
pub const R633KW_463290_ADVANCE: u32 = 2;
pub const R633KW_463290_MIN_COUNT: i32 = 2;

pub fn r633kw_463290_early(entry_nonzero: u32, state: i32) -> bool {
    entry_nonzero != 0 && state != -1
}

pub fn r633kw_463290_key(raw: u32) -> u32 {
    raw >> 16
}

pub fn r633kw_463290_gate_ok(sample5: f64, threshold: f32) -> bool {
    sample5 >= threshold as f64
}

pub fn r633kw_463290_needs_advance(count0: i32, adv: u32) -> bool {
    count0 < R633KW_463290_MIN_COUNT && adv == R633KW_463290_ADVANCE
}

// ---------------------------------------------------------------------------
// 5325E0 -- HUD 5-5-5 texture decode with 4-neighbour weighting
// ---------------------------------------------------------------------------

pub const R633KW_5325E0_MAGIC: u8 = 126;
pub const R633KW_5325E0_SET_BIT: u16 = 0x8000;
pub const R633KW_5325E0_BASE_WEIGHT: u32 = 32;
pub const R633KW_5325E0_NEIGHBOUR_WEIGHT: u32 = 4;

fn r633kw_5325e0_add(s: u16, r: &mut u32, g: &mut u32, b: &mut u32, weight: &mut u32) {
    if s & R633KW_5325E0_SET_BIT != 0 {
        *r += 4 * (s & 0x1F) as u32;
        *g += ((s & 0x3E0) >> 3) as u32;
        *b += ((s & 0x7C00) >> 8) as u32;
        *weight += R633KW_5325E0_NEIGHBOUR_WEIGHT;
    }
}

pub fn r633kw_5325e0_decode_samples(src: &[u16], w: usize, h: usize) -> Vec<u16> {
    let mut out = vec![0u16; w * h];
    for i in 0..h {
        for j in 0..w {
            let raw = src[i * w + j];
            if raw & R633KW_5325E0_SET_BIT == 0 {
                out[i * w + j] = raw;
                continue;
            }
            let mut r = 32 * (raw & 0x1F) as u32;
            let mut g = (raw & 0x3E0) as u32;
            let mut b = ((raw & 0x7C00) >> 5) as u32;
            let mut weight = R633KW_5325E0_BASE_WEIGHT;
            if i > 0 {
                r633kw_5325e0_add(src[(i - 1) * w + j], &mut r, &mut g, &mut b, &mut weight);
            }
            if i + 1 < h {
                r633kw_5325e0_add(src[(i + 1) * w + j], &mut r, &mut g, &mut b, &mut weight);
            }
            if j > 0 {
                r633kw_5325e0_add(src[i * w + j - 1], &mut r, &mut g, &mut b, &mut weight);
            }
            if j + 1 < w {
                r633kw_5325e0_add(src[i * w + j + 1], &mut r, &mut g, &mut b, &mut weight);
            }
            let v = (r / weight)
                | (32 * (g / weight))
                | ((b / weight) << 10)
                | R633KW_5325E0_SET_BIT as u32;
            out[i * w + j] = v as u16;
        }
    }
    out
}

pub fn r633kw_5325e0_bytes(w: u16, h: u16) -> u32 {
    2 * w as u32 * h as u32
}

// ---------------------------------------------------------------------------
// 485B80 -- save slot operation
// ---------------------------------------------------------------------------

pub const R633KW_485B80_EXT: [&str; 4] = ["rp4", "gst", "kot", "trn"];
pub const R633KW_485B80_MODE: u32 = 0x0072_73A0;
pub const R633KW_485B80_RESULT_OK_MODE0: u32 = 7;
pub const R633KW_485B80_RESULT_OK: u32 = 6;
pub const R633KW_485B80_RESULT_FAIL: u32 = 2;

pub fn r633kw_485b80_ext(mode: u32) -> Option<&'static str> {
    R633KW_485B80_EXT.get(mode as usize).copied()
}

pub fn r633kw_485b80_join(base: &str, name: &str) -> String {
    format!("{base}Saves\\{name}.")
}

pub fn r633kw_485b80_append(mut path: String, mode: u32) -> String {
    if !path.is_empty() {
        if let Some(ext) = r633kw_485b80_ext(mode) {
            path.push_str(ext);
        }
    }
    path
}

pub fn r633kw_485b80_result(mode: u32, ok: bool) -> u32 {
    match mode {
        0 => {
            if ok {
                R633KW_485B80_RESULT_OK_MODE0
            } else {
                R633KW_485B80_RESULT_FAIL
            }
        }
        1..=3 => {
            if ok {
                R633KW_485B80_RESULT_OK
            } else {
                R633KW_485B80_RESULT_FAIL
            }
        }
        _ => R633KW_485B80_RESULT_FAIL,
    }
}

// ---------------------------------------------------------------------------
// 4B64F0 -- vehicle state step
// ---------------------------------------------------------------------------

pub const R633KW_4B64F0_STATE_WORD: u32 = 200;
pub const R633KW_4B64F0_STATE_EXPECT: u16 = 8;
pub const R633KW_4B64F0_STATE_GLOBAL: u32 = 0x007C_4D04;
pub const R633KW_4B64F0_OFF_ACTIVE: u32 = 92;
pub const R633KW_4B64F0_OFF_RESET: u32 = 262;
pub const R633KW_4B64F0_OFF_PREV: u32 = 216;
pub const R633KW_4B64F0_OFF_NOW: u32 = 0x009E_6D54;
pub const R633KW_4B64F0_OFF_ALT: u32 = 100;
pub const R633KW_4B64F0_OFF_DECAY: u32 = 192;
pub const R633KW_4B64F0_OFF_LIMIT: u32 = 132;
pub const R633KW_4B64F0_OFF_LIMIT_SCALE: u32 = 0x0059_894A;
pub const R633KW_4B64F0_OFF_RETAIN: u32 = 0x0059_894E;
pub const R633KW_4B64F0_OFF_STEP_DOUBLE: u32 = 0x0059_8952;
pub const R633KW_4B64F0_OFF_DEBUG: u32 = 0x0082_5D84;
pub const R633KW_4B64F0_OFF_GATE: u32 = 0x005B_04E0;
pub const R633KW_4B64F0_OFF_SHADOW: u32 = 0x0066_197C;
pub const R633KW_4B64F0_OFF_COLOR: u32 = 0x0066_1978;
pub const R633KW_4B64F0_OFF_FORCE: u32 = 180;
pub const R633KW_4B64F0_COLOR_DARK: u32 = 0xFF00_0000;
pub const R633KW_4B64F0_COLOR_BRIGHT: u32 = 0xFF00_FF00;
pub const R633KW_4B64F0_LIMIT_BITS: u32 = 0x3B36_0B61;
pub const R633KW_4B64F0_RETAIN_BITS: u32 = 0x3F7A_E148;
pub const R633KW_4B64F0_STEP_HI: u32 = 0x3F80_0000;

pub fn r633kw_4b64f0_normal_gate(word200: u16, state_global: u32) -> bool {
    word200 == R633KW_4B64F0_STATE_EXPECT && state_global == 0
}

pub fn r633kw_4b64f0_delta(prev: u32, now: u32) -> u32 {
    if prev == 0 {
        0
    } else {
        now.wrapping_sub(prev)
    }
}

pub fn r633kw_4b64f0_decay(step: u32, value: f32, limit: f32) -> f32 {
    let limit_scaled = (limit * f32::from_bits(R633KW_4B64F0_LIMIT_BITS)).abs();
    if limit_scaled < value.abs() {
        let mut v = value;
        let retain = f32::from_bits(R633KW_4B64F0_RETAIN_BITS);
        for _ in 0..step {
            v *= retain;
        }
        v
    } else {
        value
    }
}

pub fn r633kw_4b64f0_force_color(debug: u32, gate: u32, shadow: u32) -> Option<u32> {
    if debug != 0 {
        Some(if gate == 0 || shadow != 0 {
            R633KW_4B64F0_COLOR_DARK
        } else {
            R633KW_4B64F0_COLOR_BRIGHT
        })
    } else {
        None
    }
}

pub fn r633kw_4b64f0_integrate(pos: f32, rate: f32, dt: u32, step_double: f64) -> f32 {
    pos + dt as f32 * rate * step_double as f32
}

// ---------------------------------------------------------------------------
// 51AF50 -- key dispatch
// ---------------------------------------------------------------------------

pub const R633KW_51AF50_MSG_SELECT: u16 = 13;
pub const R633KW_51AF50_KEY_UP: u16 = 0x4900;
pub const R633KW_51AF50_KEY_DOWN: u16 = 0x5000;
pub const R633KW_51AF50_KEY_PAGEUP: u16 = 0x5100;
pub const R633KW_51AF50_KEY_STEP: u16 = 0x4800;
pub const R633KW_51AF50_NOTIFY_FUNC: u32 = 0x004E_C710;
pub const R633KW_51AF50_SOUND_FUNC: u32 = 0x0042_E0F0;
pub const R633KW_51AF50_SOUND_A: u32 = 37;
pub const R633KW_51AF50_SOUND_B: u32 = 127;

pub fn r633kw_51af50_handled(code: u16) -> bool {
    matches!(code, 13 | 0x4800 | 0x4900 | 0x5000 | 0x5100)
}

pub fn r633kw_51af50_callback(
    code: u16,
    flags: u8,
    ptr172: u32,
    cb72: u32,
    gate_b5b8: u32,
    sel148: bool,
    sel156: bool,
) -> bool {
    let ready = ptr172 != 0 && cb72 != 0;
    match code {
        13 => {
            gate_b5b8 != 0
                && ((sel148 && flags & 2 != 0 && ready)
                    || (!sel148 && sel156 && flags & 4 != 0 && ready))
        }
        0x4800 | 0x4900 => flags & 2 != 0 && ready,
        0x5000 | 0x5100 => flags & 4 != 0 && ready,
        _ => false,
    }
}

pub fn r633kw_51af50_status(code: u16) -> u16 {
    if r633kw_51af50_handled(code) {
        2
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 55E450 -- line message callback
// ---------------------------------------------------------------------------

pub const R633KW_55E450_MSG_CALLINFO: u32 = 1;
pub const R633KW_55E450_MSG_CALLSTATE: u32 = 2;
pub const R633KW_55E450_MSG_DEVSTATE: u32 = 8;
pub const R633KW_55E450_MSG_REPLY: u32 = 12;
pub const R633KW_55E450_STATE_BUSY: u32 = 0x009E_EB84;
pub const R633KW_55E450_STATE_CODE: u32 = 0x009E_EB88;
pub const R633KW_55E450_STATE_LINE: u32 = 0x009E_EB74;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R633Kw55Msg {
    CallInfo,
    CallState,
    DevState,
    Reply,
    Unhandled,
}

pub fn r633kw_55e450_kind(msg: u32) -> R633Kw55Msg {
    match msg {
        1 => R633Kw55Msg::CallInfo,
        2 => R633Kw55Msg::CallState,
        8 => R633Kw55Msg::DevState,
        12 => R633Kw55Msg::Reply,
        _ => R633Kw55Msg::Unhandled,
    }
}

pub fn r633kw_55e450_line_state(a4: u32, a5: u32) -> Option<u32> {
    match a4 {
        0x40 => Some(12),
        0x100 => Some(9),
        0x4000 => Some(match a5 {
            8 => 14,
            0x20 => 12,
            0x40 => 13,
            _ => 11,
        }),
        _ => None,
    }
}

pub fn r633kw_55e450_sets_busy(a4: u32) -> bool {
    a4 == 1 || matches!(a4, 0x40 | 0x100 | 0x4000)
}

pub fn r633kw_55e450_sets_line(a4: u32) -> bool {
    a4 == 2
}

pub fn r633kw_55e450_reply(a5: u32) -> Option<u32> {
    if a5 != 0 {
        Some(15)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 4945E0 -- race slot update
// ---------------------------------------------------------------------------

pub const R633KW_4945E0_OFF_FLAGS: u32 = 8;
pub const R633KW_4945E0_OFF_WORD88: u32 = 88;
pub const R633KW_4945E0_OFF_MODE: u32 = 104;
pub const R633KW_4945E0_TREE_MASK: u32 = 4;
pub const R633KW_4945E0_LOW7: u8 = 0x7E;
pub const R633KW_4945E0_PAIR: u8 = 0x81;
pub const R633KW_4945E0_MODE_SPECIAL: u32 = 4;
pub const R633KW_4945E0_WORD_ID: u32 = 26;
pub const R633KW_4945E0_ID_SENTINEL: u16 = 100;
pub const R633KW_4945E0_STRIDE: u32 = 70;
pub const R633KW_4945E0_FLAG20: u32 = 0x20;

pub fn r633kw_4945e0_rule(word88: u16, old: u8, tree_mask: u32, mode: u32, gate: u32) -> u8 {
    match word88 {
        1 => {
            let f = old & R633KW_4945E0_LOW7;
            if (tree_mask & R633KW_4945E0_TREE_MASK != 0) || mode != R633KW_4945E0_MODE_SPECIAL {
                f | R633KW_4945E0_PAIR
            } else {
                f
            }
        }
        2 => {
            let f = old & R633KW_4945E0_LOW7;
            if gate == 0 {
                f | R633KW_4945E0_PAIR
            } else {
                f
            }
        }
        _ => old,
    }
}

pub fn r633kw_4945e0_row_index(ix: u32, iy: u32) -> u32 {
    R633KW_4945E0_STRIDE * ix + R633KW_4945E0_STRIDE * iy
}

pub fn r633kw_4945e0_masked(entry: u32) -> u8 {
    (entry & R633KW_4945E0_FLAG20) as u8
}

pub fn r633kw_4945e0_id_or_default(v15: i32) -> u16 {
    if v15 == -1 {
        R633KW_4945E0_ID_SENTINEL
    } else {
        v15 as u16
    }
}

pub fn r633kw_4945e0_call_target(word88: u16) -> Option<u32> {
    match word88 {
        0 | 1 => Some(0x0050_6100),
        2 => Some(0x0045_F2E0),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 4AA970 -- button draw switch
// ---------------------------------------------------------------------------

pub const R633KW_4AA970_SWITCH_WORD: u32 = 116;
pub const R633KW_4AA970_RECT_WORDS: [u32; 4] = [88, 92, 96, 100];
pub const R633KW_4AA970_CB_WORD: u32 = 112;
pub const R633KW_4AA970_TICK_GLOBAL: u32 = 0x0082_87C0;
pub const R633KW_4AA970_BANNER_COLORS: [u32; 4] =
    [0xA000_0060, 0xA000_0050, 0xD000_0020, 0xD000_0010];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R633Kw4aPlan {
    pub draws: u8,
    pub banner: bool,
    pub toggle: bool,
    pub notify: bool,
}

impl R633Kw4aPlan {
    pub const NONE: Self = Self {
        draws: 0,
        banner: false,
        toggle: false,
        notify: false,
    };
}

pub fn r633kw_4aa970_plan(
    code: u16,
    res4050: u32,
    res490430: u32,
    res480190: u32,
    tick_bit1: bool,
) -> R633Kw4aPlan {
    match code {
        0 => R633Kw4aPlan {
            draws: 1,
            banner: false,
            toggle: false,
            notify: true,
        },
        1 => R633Kw4aPlan {
            draws: 4,
            banner: false,
            toggle: false,
            notify: true,
        },
        2 => {
            if res4050 != 0 && res490430 == 0 {
                R633Kw4aPlan {
                    draws: 0,
                    banner: true,
                    toggle: false,
                    notify: true,
                }
            } else {
                R633Kw4aPlan::NONE
            }
        }
        3 => R633Kw4aPlan {
            draws: 0,
            banner: false,
            toggle: false,
            notify: true,
        },
        4 => R633Kw4aPlan {
            draws: 0,
            banner: false,
            toggle: tick_bit1,
            notify: true,
        },
        5 => {
            if res4050 != 0 && res480190 == 0 {
                R633Kw4aPlan {
                    draws: 4,
                    banner: false,
                    toggle: false,
                    notify: true,
                }
            } else {
                R633Kw4aPlan::NONE
            }
        }
        _ => R633Kw4aPlan::NONE,
    }
}

pub fn r633kw_4aa970_notifies(plan: R633Kw4aPlan, cb112: u32) -> bool {
    plan.notify && cb112 != 0
}

// ---------------------------------------------------------------------------
// 502370 -- actor body step
// ---------------------------------------------------------------------------

pub const R633KW_502370_OFF_FLAGS: u32 = 504;
pub const R633KW_502370_HANDOFF_BIT: u8 = 2;
pub const R633KW_502370_OFF_BYTE5: u32 = 5;
pub const R633KW_502370_OFF_BITS32: u32 = 32;
pub const R633KW_502370_THRESHOLD_BITS: u32 = 0x3F66_6666;
pub const R633KW_502370_CLOCK_STEP: u32 = 500;
pub const R633KW_502370_CLOCK_OFF: u32 = 372;
pub const R633KW_502370_FIELD: u32 = 312;
pub const R633KW_502370_GRAVITY: f32 = -9.81;
pub const R633KW_502370_SPEED_TABLE: [f32; 8] = [1.0, 1.0, 0.75, 0.8, 0.98, 0.8, 0.75, 0.95];

pub fn r633kw_502370_fast_branch(byte5: u8, bits32: u32) -> bool {
    byte5 != 0 || bits32 < R633KW_502370_THRESHOLD_BITS
}

pub fn r633kw_502370_rebase(old: u32, anchor: u32) -> u32 {
    if anchor.wrapping_add(R633KW_502370_CLOCK_STEP) >= old {
        anchor
    } else {
        old.wrapping_sub(R633KW_502370_CLOCK_STEP)
    }
}

pub fn r633kw_502370_mul3(v: [f32; 3], m: &[f32; 12]) -> [f32; 3] {
    [
        v[0] * m[0] + v[1] * m[3] + v[2] * m[6],
        v[0] * m[1] + v[1] * m[4] + v[2] * m[7],
        v[0] * m[2] + v[1] * m[5] + v[2] * m[8],
    ]
}

pub fn r633kw_502370_gravity(m: &[f32; 12]) -> [f32; 3] {
    [
        R633KW_502370_GRAVITY * m[3],
        R633KW_502370_GRAVITY * m[4],
        R633KW_502370_GRAVITY * m[5],
    ]
}

pub fn r633kw_502370_speed(index: usize) -> f32 {
    R633KW_502370_SPEED_TABLE[index & 7]
}

// ---------------------------------------------------------------------------
// 421130 / 420E90 -- race UI confirm (A / B)
// ---------------------------------------------------------------------------

pub const R633KW_42_MODE_GLOBAL: u32 = 0x0072_9284;
pub const R633KW_42_KEY_A: u32 = 0x007C_3CFC;
pub const R633KW_42_KEY_B: u32 = 0x007C_3CF0;
pub const R633KW_42_ACTIVE: u32 = 0x007C_3CE4;
pub const R633KW_42_FLAG: u32 = 0x0068_9E14;
pub const R633KW_42_QWORD: u32 = 0x005C_EB98;
pub const R633KW_42_CONFIRM_CODE: u32 = 98;
pub const R633KW_421130_TAG_V0: u32 = 0x0059_2258;
pub const R633KW_421130_TAG_V1: u32 = 0x0059_2259;
pub const R633KW_420E90_TAG_V0: u32 = 0x0059_2255;
pub const R633KW_420E90_TAG_V1: u32 = 0x0059_2256;
pub const R633KW_42_DC0: u32 = 0x0042_0DC0;
pub const R633KW_42_E40: u32 = 0x0042_0E40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R633Kw42Plan {
    pub active: u32,
    pub tag: u32,
    pub need_e40: bool,
    pub call_421720: bool,
}

pub fn r633kw_421130_key(mode_global: u32, a: u32, b: u32) -> u32 {
    if mode_global != 0 {
        a
    } else {
        b
    }
}

pub fn r633kw_421130_plan(a1: u32, probe: u32, dynamic_tag: u32) -> Option<R633Kw42Plan> {
    match a1 {
        1 => match probe {
            0 => Some(R633Kw42Plan {
                active: 0,
                tag: R633KW_421130_TAG_V0,
                need_e40: false,
                call_421720: true,
            }),
            1 => Some(R633Kw42Plan {
                active: 1,
                tag: R633KW_421130_TAG_V1,
                need_e40: true,
                call_421720: false,
            }),
            _ => None,
        },
        3 => Some(R633Kw42Plan {
            active: 1,
            tag: dynamic_tag,
            need_e40: true,
            call_421720: false,
        }),
        _ => None,
    }
}

pub fn r633kw_420e90_plan(a1: u32, probe: u32, dynamic_tag: u32) -> Option<R633Kw42Plan> {
    match a1 {
        1 => match probe {
            0 => Some(R633Kw42Plan {
                active: 1,
                tag: R633KW_420E90_TAG_V0,
                need_e40: true,
                call_421720: false,
            }),
            1 => Some(R633Kw42Plan {
                active: 0,
                tag: R633KW_420E90_TAG_V1,
                need_e40: false,
                call_421720: true,
            }),
            _ => None,
        },
        3 => Some(R633Kw42Plan {
            active: 0,
            tag: dynamic_tag,
            need_e40: false,
            call_421720: true,
        }),
        _ => None,
    }
}

pub fn r633kw_42_check(plan: R633Kw42Plan) -> u32 {
    if plan.need_e40 {
        R633KW_42_E40
    } else {
        R633KW_42_DC0
    }
}

// ---------------------------------------------------------------------------
// 462270 -- transform update
// ---------------------------------------------------------------------------

pub const R633KW_462270_UP_WORDS: [u32; 3] = [0x005B_2184, 0x005B_2188, 0x005B_218C];
pub const R633KW_462270_UP: [f32; 3] = [0.0, 1.0, 0.0];
pub const R633KW_462270_DT: f32 = 0.03125;
pub const R633KW_462270_CLEAR_WORDS: [u32; 6] = [776, 780, 784, 740, 744, 748];
pub const R633KW_462270_SRC_LOW: [u32; 3] = [20, 24, 28];
pub const R633KW_462270_SRC_HIGH: [u32; 3] = [88, 92, 96];
pub const R633KW_462270_VEL_LOW: [u32; 3] = [764, 768, 772];
pub const R633KW_462270_VEL_HIGH: [u32; 3] = [728, 732, 736];
pub const R633KW_462270_VEL_SRC_LOW: [u32; 3] = [776, 780, 784];
pub const R633KW_462270_VEL_SRC_HIGH: [u32; 3] = [740, 744, 748];

pub fn r633kw_462270_mul3(v: [f32; 3], m: &[f32; 12]) -> [f32; 3] {
    [
        v[0] * m[0] + v[1] * m[3] + v[2] * m[6],
        v[0] * m[1] + v[1] * m[4] + v[2] * m[7],
        v[0] * m[2] + v[1] * m[5] + v[2] * m[8],
    ]
}

pub fn r633kw_462270_add_scaled(pos: &mut [f32; 3], velocity: &[f32; 3], dt: f32) {
    for i in 0..3 {
        pos[i] += velocity[i] * dt;
    }
}

// ---------------------------------------------------------------------------
// 41CDC0 -- gear / position string
// ---------------------------------------------------------------------------

pub const R633KW_41CDC0_TABLE: u32 = 0x0064_F1A4;
pub const R633KW_41CDC0_RECORD_BYTES: u32 = 84;
pub const R633KW_41CDC0_GAP_START: u32 = 68;
pub const R633KW_41CDC0_GAP_END: u32 = 72;
pub const R633KW_41CDC0_SEED: [u32; 2] = [0x005A_DCD8, 0x005A_DCE0];
pub const R633KW_41CDC0_CHAR_DASH: u8 = b'-';
pub const R633KW_41CDC0_CHAR_START: u8 = b'S';
pub const R633KW_41CDC0_CHAR_OUT: u8 = b'O';
pub const R633KW_41CDC0_CHAR_IN: u8 = b'P';
pub const R633KW_41CDC0_SLOTS: i32 = 7;

pub fn r633kw_41cdc0_mark(idx: i32, present: bool, gap_start: i32, gap_end: i32) -> u8 {
    let mut c = R633KW_41CDC0_CHAR_DASH;
    if present {
        if idx == 6 - gap_start || idx == gap_end + 7 {
            c = R633KW_41CDC0_CHAR_START;
        }
        if idx < 6 - gap_start || idx > gap_end + 7 {
            c = R633KW_41CDC0_CHAR_OUT;
        }
        if idx >= 7 - gap_start && idx <= gap_end + 6 {
            c = R633KW_41CDC0_CHAR_IN;
        }
    }
    c
}

pub fn r633kw_41cdc0_build(present: &[bool; 14], gap_start: i32, gap_end: i32) -> String {
    let mut a = [b'-'; 7];
    let mut b = [b'-'; 7];
    for i in 0..7 {
        a[i] = r633kw_41cdc0_mark(i as i32, present[i], gap_start, gap_end);
        b[i] = r633kw_41cdc0_mark(i as i32 + 7, present[7 + i], gap_start, gap_end);
    }
    let a = std::str::from_utf8(&a).unwrap();
    let b = std::str::from_utf8(&b).unwrap();
    format!("{a} {b}")
}

// ---------------------------------------------------------------------------
// 44E380 -- chase camera anchor
// ---------------------------------------------------------------------------

pub const R633KW_44E380_OFF_FLAGS: u32 = 504;
pub const R633KW_44E380_TRIGGER: u8 = 0x20;
pub const R633KW_44E380_OFF_PTR1772: u32 = 1772;
pub const R633KW_44E380_CF8: u32 = 0x007C_4CF8;
pub const R633KW_44E380_POS_WORDS: [u32; 3] = [8, 12, 16];
pub const R633KW_44E380_CAM_WORDS: [u32; 3] = [64, 68, 72];
pub const R633KW_44E380_COPY_SRC: u32 = 52;
pub const R633KW_44E380_COPY_DST: u32 = 1776;
pub const R633KW_44E380_COPY_BYTES: u32 = 0x24;
pub const R633KW_44E380_ANCHOR_WORDS: [u32; 3] = [1848, 1852, 1856];
pub const R633KW_44E380_RANGE_BITS: [u32; 3] = [0x4060_0000, 0x4170_0000, 0x41F0_0000];
pub const R633KW_44E380_ONE_BITS: u32 = 0x3F80_0000;
pub const R633KW_44E380_SCAN_PTR: u32 = 2584;
pub const R633KW_44E380_SCAN_COUNT: u32 = 88;
pub const R633KW_44E380_ROW_BYTES: u32 = 64;
pub const R633KW_44E380_CHAR_OFF: u32 = 2600;
pub const R633KW_44E380_CHAR_S: u8 = b'S';
pub const R633KW_44E380_COMPARE_WORD: u32 = 1892;
pub const R633KW_44E380_VAR: u32 = 0x008A_A3B8;
pub const R633KW_44E380_OUT_WORDS: [u32; 3] = [1860, 1864, 1868];

pub fn r633kw_44e380_active(flags: u8, ptr1772: u32, flag_cf8: u32) -> bool {
    flags & R633KW_44E380_TRIGGER != 0 && ptr1772 != 0 && flag_cf8 != 0
}

pub fn r633kw_44e380_anchor(pos: [f32; 3], cam: [f32; 3]) -> [f32; 3] {
    [pos[0] + cam[0], pos[1] + cam[1], pos[2] + cam[2]]
}

pub fn r633kw_44e380_neg(v: [f32; 3]) -> [f32; 3] {
    [-v[0], -v[1], -v[2]]
}

pub fn r633kw_44e380_mul3(v: [f32; 3], m: &[f32; 12]) -> [f32; 3] {
    [
        v[0] * m[0] + v[1] * m[3] + v[2] * m[6],
        v[0] * m[1] + v[1] * m[4] + v[2] * m[7],
        v[0] * m[2] + v[1] * m[5] + v[2] * m[8],
    ]
}

pub fn r633kw_44e380_has_s(rows: &[u8]) -> bool {
    rows.iter().any(|&c| c == R633KW_44E380_CHAR_S)
}

// ---------------------------------------------------------------------------
// 4311F0 -- visibility sweep
// ---------------------------------------------------------------------------

pub const R633KW_4311F0_COUNT_GLOBAL: u32 = 0x005E_05B0;
pub const R633KW_4311F0_CAM_COUNT: u32 = 0x007C_4D44;
pub const R633KW_4311F0_OBS_COUNT: u32 = 0x0064_F194;
pub const R633KW_4311F0_CAM_TABLE: u32 = 0x0066_1A88;
pub const R633KW_4311F0_OBS_TABLE: u32 = 0x0064_F1A8;
pub const R633KW_4311F0_TICK: u32 = 0x0085_3B5C;
pub const R633KW_4311F0_ENTRY_BYTES: u32 = 548;
pub const R633KW_4311F0_ENTRY_FLAG: u32 = 4;
pub const R633KW_4311F0_OFF_FX: u32 = 88;
pub const R633KW_4311F0_OFF_FY: u32 = 92;
pub const R633KW_4311F0_OFF_FZ: u32 = 96;
pub const R633KW_4311F0_OFF_DIST: u32 = 156;
pub const R633KW_4311F0_OFF_D103: u32 = 412;
pub const R633KW_4311F0_OFF_W210: u32 = 420;
pub const R633KW_4311F0_D103_GATE_BITS: u32 = 0x3E19_999A;
pub const R633KW_4311F0_EPS_Y: f64 = 0.05;
pub const R633KW_4311F0_EPS_XZ: f64 = 0.02;
pub const R633KW_4311F0_CAM_DIST: u32 = 156;
pub const R633KW_4311F0_OBS_DIST: u32 = 92;
pub const R633KW_4311F0_OBS_STRIDE: u32 = 96;

pub fn r633kw_4311f0_metric_hit(metric: f64, base: f32, add: f32) -> bool {
    metric < (base as f64 + add as f64)
}

pub fn r633kw_4311f0_cleanup(
    flag: u8,
    w210: u16,
    d103_bits: u32,
    fx: f32,
    fy: f32,
    fz: f32,
) -> bool {
    flag != 0
        && w210 == 0
        && (d103_bits as i32) < (R633KW_4311F0_D103_GATE_BITS as i32)
        && fy.abs() < R633KW_4311F0_EPS_Y as f32
        && fx.abs() < R633KW_4311F0_EPS_XZ as f32
        && fz.abs() < R633KW_4311F0_EPS_XZ as f32
}

pub fn r633kw_4311f0_sweep_window(tick: u32) -> bool {
    tick & 7 != 0
}

// ---------------------------------------------------------------------------
// 49D5A0 -- fade counters
// ---------------------------------------------------------------------------

pub const R633KW_49D5A0_STEP_BITS: u32 = 0x3C23_D70A;
pub const R633KW_49D5A0_LIMIT: u32 = 100;
pub const R633KW_49D5A0_COUNTERS: [u32; 4] = [0x0072_B58C, 0x0072_B588, 0x0072_B584, 0x0072_B580];
pub const R633KW_49D5A0_FLOATS_A: [u32; 4] = [0x0072_B558, 0x0072_B55C, 0x0072_B560, 0x0072_B564];
pub const R633KW_49D5A0_FLOATS_B: [u32; 4] = [0x0072_B548, 0x0072_B54C, 0x0072_B550, 0x0072_B554];
pub const R633KW_49D5A0_FLOAT_C: u32 = 0x0072_B56C;
pub const R633KW_49D5A0_FLOAT_D: u32 = 0x0072_B568;
pub const R633KW_49D5A0_STEP_GLOBAL: u32 = 0x0059_78F0;

pub fn r633kw_49d5a0_scale(counter: u32) -> f32 {
    let step = f32::from_bits(R633KW_49D5A0_STEP_BITS) as f64;
    (1.0_f64 - (counter as f64 + 1.0) * step) as f32
}

/// Returns true when the group hit the 100-tick limit and was zeroed.
pub fn r633kw_49d5a0_tick(counter: &mut u32, vals: &mut [f32]) -> bool {
    let old = *counter;
    *counter += 1;
    let k = r633kw_49d5a0_scale(old);
    for v in vals.iter_mut() {
        *v *= k;
    }
    if *counter >= R633KW_49D5A0_LIMIT {
        for v in vals.iter_mut() {
            *v = 0.0;
        }
        *counter = 0;
        true
    } else {
        false
    }
}

// ---------------------------------------------------------------------------
// 4A5EA0 -- list scroll keys
// ---------------------------------------------------------------------------

pub const R633KW_4A5EA0_CURSOR_OFF: u32 = 102;
pub const R633KW_4A5EA0_STEP_OFF: u32 = 100;
pub const R633KW_4A5EA0_SPAN_OFF: u32 = 92;
pub const R633KW_4A5EA0_VIEW_OFF: u32 = 98;
pub const R633KW_4A5EA0_WORD94: u32 = 94;
pub const R633KW_4A5EA0_CODES: [u16; 7] = [13, 0x4800, 0x5000, 0x4700, 0x4F00, 0x4900, 0x5100];

pub fn r633kw_4a5ea0_apply(
    code: u16,
    cursor: &mut u16,
    word94: u16,
    dword100: u32,
    dword92: u32,
    dword98: u32,
    first_probe: bool,
    second_probe: bool,
) -> u16 {
    let word100 = dword100 as u16;
    let hi100 = (dword100 as i32) >> 16;
    let top = ((dword92 as i32) >> 16) - ((dword98 as i32) >> 16);
    match code {
        13 => {
            if first_probe {
                *cursor = cursor.wrapping_sub(1);
                if hi100 < 0 {
                    *cursor = 0;
                }
                2
            } else if second_probe {
                *cursor = cursor.wrapping_add(1);
                if hi100 > top {
                    *cursor = cursor.wrapping_sub(1);
                }
                2
            } else {
                0
            }
        }
        0x4800 => {
            *cursor = cursor.wrapping_sub(1);
            if hi100 < 0 {
                *cursor = 0;
            }
            2
        }
        0x5000 => {
            *cursor = cursor.wrapping_add(1);
            if hi100 > top {
                *cursor = cursor.wrapping_sub(1);
            }
            2
        }
        0x4700 => {
            *cursor = 0;
            2
        }
        0x4F00 => {
            *cursor = word94.wrapping_sub(word100);
            2
        }
        0x4900 => {
            *cursor = cursor.wrapping_sub(word100);
            if hi100 < 0 {
                *cursor = 0;
            }
            2
        }
        0x5100 => {
            *cursor = cursor.wrapping_add(word100);
            if hi100 > top {
                *cursor = word94.wrapping_sub(word100);
            }
            2
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r633kw_obs(label)
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    #[test]
    fn r633kw_obs_table_well_formed() {
        assert_eq!(R633KW_OBS.len(), 145);
        let mut labels = std::collections::BTreeSet::new();
        for o in &R633KW_OBS {
            assert!(labels.insert(o.label), "duplicate {}", o.label);
            assert!(o.label.len() >= 8);
        }
        for f in &R633KW_FUNCS {
            let prefix = &f.name[4..];
            assert!(
                R633KW_OBS.iter().any(|o| o.label.starts_with(prefix)),
                "no observation for {}",
                f.name
            );
            assert!(!f.semantic.is_empty());
            assert!(!f.test.is_empty());
        }
        let mut names = std::collections::BTreeSet::new();
        for f in &R633KW_FUNCS {
            assert!(names.insert(f.name), "duplicate function {}", f.name);
        }
        assert_eq!(R633KW_FUNCS.len(), 24);
        assert_eq!(R633KW_DUMPS.len(), 7);
    }

    #[test]
    fn r633kw_48fea0_modes() {
        assert_eq!(obs("48FEA0.flag"), [0; 7]);
        assert_eq!(obs("48FEA0.mode"), [0; 7]);
        assert_eq!(obs("48FEA0.ctx"), [0x0069_2F6C; 7]);
        assert_eq!(obs("48FEA0.font"), [0, 0, 0, 0, 0, 52_530_762, 0]);
        assert_eq!(obs("48FEA0.title0"), [0x2045_4E4F; 7]);
        assert_eq!(obs("48FEA0.title1"), [0x5941_4C50; 7]);
        assert_eq!(obs("48FEA0.title2"), [0x2D20_5245; 7]);
        assert_eq!(obs("48FEA0.title3"), [0x6E69_5320; 7]);
        assert_eq!(obs("48FEA0.title4"), [0x2065_6C67; 7]);
        assert_eq!(obs("48FEA0.title5"), [0x6563_6152; 7]);

        let mut title = Vec::new();
        for i in 0..6 {
            title.extend_from_slice(&obs(&format!("48FEA0.title{i}"))[0].to_le_bytes());
        }
        assert_eq!(&title[..24], b"ONE PLAYER - Single Race");

        assert!(!r633kw_48fea0_classic(0));
        assert!(r633kw_48fea0_classic(1));
        assert!(r633kw_48fea0_classic(2));
        assert!(!r633kw_48fea0_classic(3));
        assert_eq!(r633kw_48fea0_gamelevel_flags(0xFF, 1), 0x7F);
        assert_eq!(r633kw_48fea0_gamelevel_flags(0x00, 3), 0x80);
        assert_eq!(r633kw_48fea0_gamelevel_font(2, 777), 777);
        assert_eq!(r633kw_48fea0_gamelevel_font(3, 777), 0);
        assert_eq!(r633kw_48fea0_opponent_bu(0, 3), 1);
        assert_eq!(r633kw_48fea0_opponent_bu(1, 0), 0);
        assert_eq!(r633kw_48fea0_opponent_ca(0, 3), 0x81);
        assert_eq!(r633kw_48fea0_opponent_ca(0xFF, 0), 0x7E);
        assert_eq!(r633kw_48fea0_subtitle("A", "B"), "A - B");
    }

    #[test]
    fn r633kw_56d4a0_blit() {
        assert_eq!(obs("56D4A0.mode"), [16; 7]);
        assert_eq!(obs("56D4A0.clip_l"), [0; 7]);
        assert_eq!(obs("56D4A0.clip_t"), [0; 7]);
        assert_eq!(obs("56D4A0.clip_r"), [0; 7]);
        assert_eq!(obs("56D4A0.clip_b"), [0; 7]);
        assert_eq!(obs("56D4A0.rowstep"), [2; 7]);
        assert_eq!(obs("56D4A0.base"), [0; 7]);
        assert_eq!(obs("56D4A0.xstride"), [0; 7]);
        assert_eq!(obs("56D4A0.dither"), [0; 7]);
        assert_eq!(obs("56D4A0.surf")[0], 86_902_832);

        for m in [8u8, 15, 16, 24, 32] {
            assert!(r633kw_56d4a0_route(m).is_some(), "mode {m}");
        }
        assert_eq!(r633kw_56d4a0_route(16), Some(1));
        assert_eq!(r633kw_56d4a0_route(15), Some(1));
        assert_eq!(r633kw_56d4a0_route(8), Some(0));
        assert_eq!(r633kw_56d4a0_route(24), Some(2));
        assert_eq!(r633kw_56d4a0_route(32), Some(3));
        for m in [0u8, 7, 9, 17, 23, 25, 31, 33, 255] {
            assert_eq!(r633kw_56d4a0_route(m), None, "mode {m}");
        }
        assert_eq!(r633kw_56d4a0_route_target(0), R633KW_56D4A0_ROUTE_A);
        assert_eq!(r633kw_56d4a0_route_target(1), R633KW_56D4A0_ROUTE_B);
        assert_eq!(r633kw_56d4a0_route_target(2), R633KW_56D4A0_ROUTE_C);
        assert_eq!(r633kw_56d4a0_route_target(3), R633KW_56D4A0_ROUTE_D);
        assert_eq!(r633kw_56d4a0_route_target(4), 0);

        // dump: mode 16 (route B), clip 0/0/0/0, rowstep 2
        assert_eq!(r633kw_56d4a0_route(obs("56D4A0.mode")[0] as u8), Some(1));
        let c = r633kw_56d4a0_clip(10, 20, 100, 50, 0, 0, 50, 40).unwrap();
        assert_eq!(
            c,
            R633Kw56Clip {
                xoff: 0,
                yoff: 0,
                width: 40,
                height: 20
            }
        );
        let c = r633kw_56d4a0_clip(-5, -3, 20, 20, 0, 0, 100, 100).unwrap();
        assert_eq!(
            c,
            R633Kw56Clip {
                xoff: 5,
                yoff: 3,
                width: 20,
                height: 20
            }
        );
        assert!(r633kw_56d4a0_clip(200, 10, 10, 10, 0, 0, 100, 100).is_none());
        assert!(r633kw_56d4a0_clip(5, 5, 10, 10, 5, 5, 20, 20).is_some());
        // zero clip bounds: dump function returns before any write
        assert!(r633kw_56d4a0_clip(0, 0, 1, 1, 0, 0, 0, 0).is_none());

        let (a, full, tail, mask) = r633kw_56d4a0_span(5, 20);
        assert_eq!((a, full, tail, mask), (0, 2, 4, 0xF0));
        assert_eq!(r633kw_56d4a0_span(8, 16), (8, 1, 0, 0));
        assert_eq!(r633kw_56d4a0_span(3, 5), (0, 0, 5, 0xF8));
        assert_eq!(r633kw_56d4a0_start(8, 8, 2, 3, 100, 10), 168);
    }

    #[test]
    fn r633kw_47bfa0_layout() {
        assert_eq!(obs("47BFA0.code"), [0xE589_5552; 7]);
        assert_eq!(R633KW_47BFA0_WORDS.len(), 18);
        let find = |off: u32| -> u16 {
            R633KW_47BFA0_WORDS
                .iter()
                .find(|&&(o, _)| o == off)
                .unwrap()
                .1
        };
        assert_eq!(find(88), 163);
        assert_eq!(find(90), 187);
        assert_eq!(find(132), 22);
        assert_eq!(find(134), 40);
        assert_eq!(find(136), 100);
        assert_eq!(find(138), 100);
        assert_eq!(find(140), 22);
        assert_eq!(find(142), 15);
        assert_eq!(find(148), 107);
        assert_eq!(find(150), 115);
        assert_eq!(find(152), 40);
        assert_eq!(find(156), 162);
        assert_eq!(find(164), 138);
        assert_eq!(find(166), 15);
        assert_eq!(R633KW_47BFA0_DEFAULTS, [(88, 80), (90, 80)]);
        assert_eq!(
            R633KW_47BFA0_DWORDS,
            [(96, 127), (100, 223), (104, 79), (108, 127)]
        );
        assert_eq!(R633KW_47BFA0_FONT_WORDS, [176, 178, 180, 182, 184, 186]);
        assert_eq!(R633KW_47BFA0_TEXT_HEIGHT, 18);
        assert_eq!(r633kw_47bfa0_default(0), 80);
        assert_eq!(r633kw_47bfa0_default(7), 7);
        assert_eq!(r633kw_47bfa0_text_width(100), 115);
        assert_eq!(r633kw_47bfa0_text_width(49), 64);
        assert_eq!(r633kw_47bfa0_flags(0x20), 0x80);
        assert_eq!(r633kw_47bfa0_flags(0x80), 0x80);
        assert_eq!(r633kw_47bfa0_flags(0xFF), 0xDF);
    }

    #[test]
    fn r633kw_4f8040_state_machine() {
        assert_eq!(obs("4F8040.g0"), [0; 7]);
        assert_eq!(obs("4F8040.g1"), [0; 7]);
        assert_eq!(obs("4F8040.g2"), [1; 7]);
        assert_eq!(obs("4F8040.g3"), [2; 7]);
        assert_eq!(obs("4F8040.flags0"), [127; 7]);
        assert_eq!(obs("4F8040.flags1"), [895; 7]);

        assert_eq!(R633KW_4F8040_INIT_STATE, 11);
        assert_eq!(R633KW_4F8040_FINAL_STATE, 10);
        assert_eq!(R633KW_4F8040_STEP_MSG, 13);
        assert_eq!(R633KW_4F8040_MASK, 0xFFFF_F0FF);
        assert_eq!(R633KW_4F8040_GLOBALS[0], (0x005C_39AC, 0));
        assert_eq!(R633KW_4F8040_GLOBALS[3], (0x0082_87E0, 2));

        assert_eq!(r633kw_4f8040_route(6), R633Kw4fRoute::Case6);
        assert_eq!(r633kw_4f8040_route(7), R633Kw4fRoute::Case7);
        assert_eq!(r633kw_4f8040_route(11), R633Kw4fRoute::Case11);
        assert_eq!(r633kw_4f8040_route(12), R633Kw4fRoute::Case12);
        assert_eq!(r633kw_4f8040_route(10), R633Kw4fRoute::Default11);
        assert_eq!(r633kw_4f8040_route(0), R633Kw4fRoute::Default11);
        assert_eq!(r633kw_4f8040_target(R633Kw4fRoute::Case6), 0x004F_77E0);
        assert_eq!(r633kw_4f8040_target(R633Kw4fRoute::Case7), 0x004F_77E0);
        assert_eq!(r633kw_4f8040_target(R633Kw4fRoute::Case11), 0x004C_29A0);
        assert_eq!(r633kw_4f8040_target(R633Kw4fRoute::Case12), 0x004C_2C00);
        assert_eq!(r633kw_4f8040_target(R633Kw4fRoute::Default11), 0);
        assert_eq!(r633kw_4f8040_after(R633Kw4fRoute::Case6), (2, 0));
        assert_eq!(r633kw_4f8040_after(R633Kw4fRoute::Case7), (2, 1));
        assert_eq!(r633kw_4f8040_after(R633Kw4fRoute::Case11), (0, 0));
        assert_eq!(r633kw_4f8040_after(R633Kw4fRoute::Case12), (1, 0));

        // dumped pair: 821560=127, 821564=895; 895 & FFFFF0FF == 127
        assert_eq!(
            r633kw_4f8040_save_flags(obs("4F8040.flags1")[0]),
            (obs("4F8040.flags1")[0], obs("4F8040.flags0")[0])
        );
    }

    #[test]
    fn r633kw_463f30_entry() {
        assert_eq!(obs("463F30.sel"), [1; 7]);
        assert_eq!(obs("463F30.key"), [0; 7]);
        assert_eq!(obs("463F30.d0"), [0; 7]);
        assert_eq!(obs("463F30.d1"), [0; 7]);
        assert_eq!(obs("463F30.d2"), [0; 7]);
        assert_eq!(obs("463F30.d3"), [0; 7]);
        assert_eq!(obs("463F30.buf0"), [0; 7]);
        assert_eq!(obs("463F30.buf1"), [0; 7]);

        assert_eq!(R633KW_463F30_ENTRY_DWORDS, 2220);
        assert_eq!(R633KW_463F30_KEY_DWORD * 4, 6884);
        assert!(!r633kw_463f30_has_key_match(&[(-1, 0)], 0));
        assert!(r633kw_463f30_has_key_match(&[(-1, 0), (1, 0)], 0));
        assert!(r633kw_463f30_has_key_match(&[(5, 7)], 7));
        assert!(!r633kw_463f30_has_key_match(&[(5, 8)], 7));
        assert_eq!(r633kw_463f30_match_count(&[3, 4, 3, 3], 3), 3);
        assert_eq!(r633kw_463f30_variant(1), 2);
        assert_eq!(r633kw_463f30_variant(0), 1);
        assert_eq!(r633kw_463f30_variant(2), 1);
        assert!(!r633kw_463f30_overflow(127));
        assert!(r633kw_463f30_overflow(128));
        assert_eq!(r633kw_463f30_tail("A\\B\\C"), Some("C"));
        assert_eq!(r633kw_463f30_tail("A\\"), Some(""));
        assert_eq!(r633kw_463f30_tail("abc"), None);
    }

    #[test]
    fn r633kw_450330_compact() {
        assert_eq!(obs("450330.rec0"), [40; 7]);
        assert_eq!(obs("450330.rec1"), [168; 7]);
        assert_eq!(obs("450330.rec2"), [12; 7]);
        assert_eq!(obs("450330.rec3"), [8880; 7]);
        assert_eq!(obs("450330.rec4"), [172; 7]);
        assert_eq!(obs("450330.rec5"), [108; 7]);
        assert_eq!(obs("450330.rec6"), [336; 7]);
        assert_eq!(obs("450330.rec7"), [5_965_500; 7]);
        assert_eq!(obs("450330.fh0"), [0x0067_9678; 7]);
        assert_eq!(obs("450330.mod0"), [0x0067_9650; 7]);
        assert_eq!(R633KW_450330_RECORD_SIZES[4], 172);
        assert_eq!(R633KW_450330_FILE_HANDLES[3], 0x0067_9754);
        assert_eq!(R633KW_450330_MODULES[3], 0x0067_9660);

        assert_eq!(r633kw_450330_record_count(1000, 0), 25);
        assert_eq!(r633kw_450330_record_count(168 * 3, 1), 3);
        assert_eq!(r633kw_450330_record_count(5_965_500, 7), 1);
        assert_eq!(r633kw_450330_new_size(3, 1), 504);
        assert_eq!(r633kw_450330_new_size(2, 2), 24);
        assert_eq!(r633kw_450330_trim_trailing(5, |_| true, |i| i >= 3), 2);
        assert_eq!(r633kw_450330_trim_trailing(5, |_| true, |i| i >= 4), 3);
        assert_eq!(r633kw_450330_trim_trailing(5, |i| i < 4, |_| true), 5);
        assert_eq!(r633kw_450330_trim_trailing(1, |_| true, |_| true), 1);
    }

    #[test]
    fn r633kw_51acf0_labels() {
        assert_eq!(obs("51ACF0.code"), [0x8955_5153; 7]);
        assert_eq!(R633KW_51ACF0_COLOR_BG, 0xFF00_0006);
        assert_eq!(R633KW_51ACF0_COLOR_TEXT, 0xFF00_4BBE);
        assert_eq!(r633kw_51acf0_prompt_index(0x0005_0000), 6);
        assert_eq!(r633kw_51acf0_prompt_index(0), 1);
        assert!(r633kw_51acf0_first_visible(0, 0, 1, 0, false));
        assert!(!r633kw_51acf0_first_visible(0, 0, 0, 1, false));
        assert!(!r633kw_51acf0_first_visible(2, 0, 1, 0, false));
        assert!(r633kw_51acf0_first_visible(2, 1, 0, 0, false));
        assert!(!r633kw_51acf0_first_visible(2, 0, 1, 0, true));
        assert!(r633kw_51acf0_first_visible(2, 0, 0, 1, true));
        assert!(r633kw_51acf0_second_visible(0, 0, 1, 0, false));
        assert!(!r633kw_51acf0_second_visible(0, 0, 0, 1, false));
        assert!(r633kw_51acf0_second_visible(4, 1, 0, 0, false));
        assert!(r633kw_51acf0_second_visible(4, 0, 0, 1, true));
        assert!(!r633kw_51acf0_second_visible(4, 1, 0, 0, true));
    }

    #[test]
    fn r633kw_463290_gate() {
        assert_eq!(obs("463290.sel"), [1; 7]);
        assert_eq!(obs("463290.selval"), [1; 7]);
        assert_eq!(obs("463290.ptr"), [0x0069_F44C; 7]);
        assert_eq!(obs("463290.ptr116"), [0; 7]);
        assert_eq!(R633KW_463290_RETRY, 6);
        assert!(r633kw_463290_early(1, 0));
        assert!(!r633kw_463290_early(0, 0));
        assert!(!r633kw_463290_early(1, -1));
        assert_eq!(r633kw_463290_key(0x0007_0000), 7);
        assert_eq!(r633kw_463290_key(obs("463290.ptr116")[0]), 0);
        assert!(r633kw_463290_gate_ok(1.5, 1.5));
        assert!(!r633kw_463290_gate_ok(1.49, 1.5));
        assert!(r633kw_463290_gate_ok(2.0, 1.5));
        assert!(r633kw_463290_needs_advance(1, 2));
        assert!(!r633kw_463290_needs_advance(2, 2));
        assert!(!r633kw_463290_needs_advance(1, 3));
    }

    #[test]
    fn r633kw_5325e0_decode() {
        assert_eq!(obs("5325E0.code"), [0x5756_5153; 7]);
        assert_eq!(R633KW_5325E0_MAGIC, 126);
        assert_eq!(r633kw_5325e0_bytes(320, 240), 153_600);
        // one set sample is unchanged
        assert_eq!(r633kw_5325e0_decode_samples(&[0x8C41], 1, 1), vec![0x8C41]);
        // unset samples pass through
        assert_eq!(r633kw_5325e0_decode_samples(&[0x0400], 1, 1), vec![0x0400]);
        // 2x1: two set samples average with weight 4
        assert_eq!(
            r633kw_5325e0_decode_samples(&[0x801F, 0x83E0], 2, 1),
            vec![0x807B, 0x8363]
        );
        // 2x2: every set sample has two set neighbours
        assert_eq!(
            r633kw_5325e0_decode_samples(&[0x801F, 0x83E0, 0x801F, 0x83E0], 2, 2),
            vec![0x807B, 0x8363, 0x807B, 0x8363]
        );
    }

    #[test]
    fn r633kw_485b80_save() {
        assert_eq!(obs("485B80.mode"), [0; 7]);
        assert_eq!(obs("485B80.code"), [0x5652_5153; 7]);
        assert_eq!(R633KW_485B80_EXT, ["rp4", "gst", "kot", "trn"]);
        assert_eq!(r633kw_485b80_ext(0), Some("rp4"));
        assert_eq!(r633kw_485b80_ext(1), Some("gst"));
        assert_eq!(r633kw_485b80_ext(2), Some("kot"));
        assert_eq!(r633kw_485b80_ext(3), Some("trn"));
        assert_eq!(r633kw_485b80_ext(4), None);
        assert_eq!(
            r633kw_485b80_join("C:\\data\\", "slot1"),
            "C:\\data\\Saves\\slot1."
        );
        assert_eq!(r633kw_485b80_append(String::from("C:\\x."), 1), "C:\\x.gst");
        assert_eq!(r633kw_485b80_append(String::new(), 2), "");
        assert_eq!(r633kw_485b80_result(0, true), 7);
        assert_eq!(r633kw_485b80_result(0, false), 2);
        assert_eq!(r633kw_485b80_result(1, true), 6);
        assert_eq!(r633kw_485b80_result(3, false), 2);
        assert_eq!(r633kw_485b80_result(4, true), 2);
    }

    #[test]
    fn r633kw_4b64f0_step() {
        assert_eq!(obs("4B64F0.mode"), [2; 7]);
        assert_eq!(obs("4B64F0.dbg"), [0; 7]);
        assert_eq!(obs("4B64F0.gate"), [1; 7]);
        assert_eq!(obs("4B64F0.shadow"), [0; 7]);
        assert_eq!(obs("4B64F0.color"), [0; 7]);
        assert_eq!(obs("4B64F0.limit"), [0x3B36_0B61; 7]);
        assert_eq!(obs("4B64F0.retain"), [0x3F7A_E148; 7]);
        assert_eq!(obs("4B64F0.stephi"), [0x3F80_0000; 7]);
        assert_eq!(
            obs("4B64F0.now"),
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );

        assert!(r633kw_4b64f0_normal_gate(8, 0));
        assert!(!r633kw_4b64f0_normal_gate(8, 2));
        assert!(!r633kw_4b64f0_normal_gate(7, 0));
        assert!(!r633kw_4b64f0_normal_gate(obs("4B64F0.mode")[0] as u16, 2));
        assert_eq!(r633kw_4b64f0_delta(0, 100), 0);
        assert_eq!(r633kw_4b64f0_delta(100, 166), 66);
        close(r633kw_4b64f0_decay(2, 2.0, 360.0), 2.0 * 0.98 * 0.98);
        close(r633kw_4b64f0_decay(2, 0.5, 360.0), 0.5);
        close(r633kw_4b64f0_decay(0, 5.0, 0.0), 5.0);
        assert_eq!(r633kw_4b64f0_force_color(0, 0, 0), None);
        assert_eq!(
            r633kw_4b64f0_force_color(1, 1, 0),
            Some(R633KW_4B64F0_COLOR_BRIGHT)
        );
        assert_eq!(
            r633kw_4b64f0_force_color(1, 0, 0),
            Some(R633KW_4B64F0_COLOR_DARK)
        );
        assert_eq!(
            r633kw_4b64f0_force_color(1, 1, 1),
            Some(R633KW_4B64F0_COLOR_DARK)
        );
        let step = f64::from_bits((R633KW_4B64F0_STEP_HI as u64) << 32);
        assert_eq!(step, 0.0078125);
        assert_eq!(r633kw_4b64f0_integrate(1.0, 2.0, 256, step), 5.0);
    }

    #[test]
    fn r633kw_51af50_keys() {
        assert_eq!(obs("51AF50.code"), [0xE589_5551; 7]);
        assert_eq!(obs("51AF50.w"), [365, 365, 365, 365, 365, 359, 56]);
        assert_eq!(obs("51AF50.h"), [460, 460, 460, 460, 460, 202, 103]);
        assert_eq!(obs("51AF50.enable"), [0; 7]);
        for c in [13u16, 0x4800, 0x4900, 0x5000, 0x5100] {
            assert!(r633kw_51af50_handled(c), "code {c:#x}");
            assert_eq!(r633kw_51af50_status(c), 2);
        }
        for c in [0u16, 12, 0x4F00, 0x5200, 0xFFFF] {
            assert!(!r633kw_51af50_handled(c), "code {c:#x}");
            assert_eq!(r633kw_51af50_status(c), 0);
        }
        assert_eq!(R633KW_51AF50_NOTIFY_FUNC, 0x004E_C710);
        assert_eq!(R633KW_51AF50_SOUND_FUNC, 0x0042_E0F0);
        assert_eq!(R633KW_51AF50_SOUND_A, 37);
        assert_eq!(R633KW_51AF50_SOUND_B, 127);

        assert!(r633kw_51af50_callback(13, 2, 1, 1, 1, true, false));
        assert!(!r633kw_51af50_callback(13, 2, 1, 1, 0, true, false));
        assert!(!r633kw_51af50_callback(13, 0, 1, 1, 1, true, false));
        assert!(r633kw_51af50_callback(13, 4, 1, 1, 1, false, true));
        assert!(!r633kw_51af50_callback(13, 4, 1, 1, 1, false, false));
        assert!(r633kw_51af50_callback(0x4900, 2, 1, 1, 0, false, false));
        assert!(r633kw_51af50_callback(0x4800, 2, 1, 1, 0, false, false));
        assert!(!r633kw_51af50_callback(0x4900, 4, 1, 1, 0, false, false));
        assert!(r633kw_51af50_callback(0x5000, 4, 1, 1, 0, false, false));
        assert!(r633kw_51af50_callback(0x5100, 4, 1, 1, 0, false, false));
        assert!(!r633kw_51af50_callback(0x5100, 2, 1, 1, 0, false, false));
        assert!(!r633kw_51af50_callback(0x5100, 4, 1, 0, 0, false, false));
        assert!(!r633kw_51af50_callback(0x5100, 4, 0, 1, 0, false, false));
    }

    #[test]
    fn r633kw_55e450_line() {
        assert_eq!(obs("55E450.line"), [0; 7]);
        assert_eq!(obs("55E450.state"), [0; 7]);
        assert_eq!(obs("55E450.code"), [0; 7]);
        assert_eq!(obs("55E450.msg"), [0; 7]);
        assert_eq!(obs("55E450.dev"), [0; 7]);
        assert_eq!(obs("55E450.buf"), [0; 7]);
        assert_eq!(obs("55E450.code0"), [0x8355_5653; 7]);

        assert_eq!(r633kw_55e450_kind(1), R633Kw55Msg::CallInfo);
        assert_eq!(r633kw_55e450_kind(2), R633Kw55Msg::CallState);
        assert_eq!(r633kw_55e450_kind(8), R633Kw55Msg::DevState);
        assert_eq!(r633kw_55e450_kind(12), R633Kw55Msg::Reply);
        assert_eq!(r633kw_55e450_kind(0), R633Kw55Msg::Unhandled);
        assert_eq!(r633kw_55e450_kind(7), R633Kw55Msg::Unhandled);
        assert_eq!(r633kw_55e450_line_state(0x40, 0), Some(12));
        assert_eq!(r633kw_55e450_line_state(0x100, 99), Some(9));
        assert_eq!(r633kw_55e450_line_state(0x4000, 8), Some(14));
        assert_eq!(r633kw_55e450_line_state(0x4000, 0x20), Some(12));
        assert_eq!(r633kw_55e450_line_state(0x4000, 0x40), Some(13));
        for a5 in [0u32, 7, 9, 31, 33, 65] {
            assert_eq!(r633kw_55e450_line_state(0x4000, a5), Some(11));
        }
        assert_eq!(r633kw_55e450_line_state(0x1000, 0), None);
        assert_eq!(r633kw_55e450_line_state(1, 0), None);
        assert_eq!(r633kw_55e450_line_state(0x4001, 0), None);
        assert!(r633kw_55e450_sets_busy(1));
        assert!(r633kw_55e450_sets_busy(0x40));
        assert!(r633kw_55e450_sets_busy(0x100));
        assert!(r633kw_55e450_sets_busy(0x4000));
        assert!(!r633kw_55e450_sets_busy(2));
        assert!(r633kw_55e450_sets_line(2));
        assert!(!r633kw_55e450_sets_line(1));
        assert_eq!(r633kw_55e450_reply(0), None);
        assert_eq!(r633kw_55e450_reply(1), Some(15));
    }

    #[test]
    fn r633kw_4945e0_update() {
        assert_eq!(obs("4945E0.tree")[0], 0x0068_C870);
        assert_eq!(obs("4945E0.tree")[5], 0x0068_C8D0);
        assert_eq!(obs("4945E0.tree30"), [2; 7]);
        assert_eq!(obs("4945E0.mode"), [0; 7]);
        assert_eq!(obs("4945E0.gate"), [0; 7]);
        assert_eq!(obs("4945E0.slot"), [0; 7]);
        assert_eq!(obs("4945E0.mask0"), [72, 72, 72, 72, 72, 64, 72]);
        assert_eq!(obs("4945E0.ptr0"), [0, 0, 0, 0, 0, 52_515_786, 0]);
        assert_eq!(obs("4945E0.code"), [0x83E5_8955; 7]);

        assert_eq!(r633kw_4945e0_rule(1, 0x55, 2, 0, 0), 0xD5);
        assert_eq!(r633kw_4945e0_rule(1, 0xFF, 2, 4, 0), 0x7E);
        assert_eq!(r633kw_4945e0_rule(1, 0xFF, 4, 4, 0), 0xFF);
        assert_eq!(r633kw_4945e0_rule(2, 0xFF, 0, 0, 0), 0xFF);
        assert_eq!(r633kw_4945e0_rule(2, 0xFF, 0, 0, 1), 0x7E);
        assert_eq!(r633kw_4945e0_rule(3, 0x55, 0, 0, 0), 0x55);
        assert_eq!(r633kw_4945e0_row_index(1, 2), 210);
        assert_eq!(r633kw_4945e0_row_index(0, 0), 0);
        assert_eq!(r633kw_4945e0_masked(0x20), 0x20);
        assert_eq!(r633kw_4945e0_masked(0xDF), 0);
        assert_eq!(r633kw_4945e0_masked(obs("4945E0.mask0")[0]), 0);
        assert_eq!(r633kw_4945e0_id_or_default(-1), 100);
        assert_eq!(r633kw_4945e0_id_or_default(7), 7);
        assert_eq!(r633kw_4945e0_call_target(0), Some(0x0050_6100));
        assert_eq!(r633kw_4945e0_call_target(1), Some(0x0050_6100));
        assert_eq!(r633kw_4945e0_call_target(2), Some(0x0045_F2E0));
        assert_eq!(r633kw_4945e0_call_target(3), None);
    }

    #[test]
    fn r633kw_4aa970_button() {
        assert_eq!(obs("4AA970.tick"), [8; 7]);
        assert_eq!(obs("4AA970.code"), [0x5756_5153; 7]);
        assert_eq!(R633KW_4AA970_RECT_WORDS, [88, 92, 96, 100]);
        assert_eq!(
            R633KW_4AA970_BANNER_COLORS,
            [0xA000_0060, 0xA000_0050, 0xD000_0020, 0xD000_0010]
        );
        let p = r633kw_4aa970_plan(0, 0, 0, 0, false);
        assert_eq!(
            (p.draws, p.banner, p.toggle, p.notify),
            (1, false, false, true)
        );
        let p = r633kw_4aa970_plan(1, 0, 0, 0, false);
        assert_eq!(
            (p.draws, p.banner, p.toggle, p.notify),
            (4, false, false, true)
        );
        let p = r633kw_4aa970_plan(2, 1, 0, 0, false);
        assert_eq!(
            (p.draws, p.banner, p.toggle, p.notify),
            (0, true, false, true)
        );
        assert_eq!(r633kw_4aa970_plan(2, 0, 0, 0, false), R633Kw4aPlan::NONE);
        assert_eq!(r633kw_4aa970_plan(2, 1, 1, 0, false), R633Kw4aPlan::NONE);
        let p = r633kw_4aa970_plan(3, 0, 0, 0, false);
        assert_eq!((p.draws, p.notify), (0, true));
        assert!(!r633kw_4aa970_plan(4, 0, 0, 0, false).toggle);
        assert!(r633kw_4aa970_plan(4, 0, 0, 0, true).toggle);
        assert!(r633kw_4aa970_plan(4, 0, 0, 0, true).notify);
        let p = r633kw_4aa970_plan(5, 1, 0, 0, false);
        assert_eq!((p.draws, p.notify), (4, true));
        assert_eq!(r633kw_4aa970_plan(5, 0, 0, 0, false), R633Kw4aPlan::NONE);
        assert_eq!(r633kw_4aa970_plan(5, 1, 0, 1, false), R633Kw4aPlan::NONE);
        assert_eq!(r633kw_4aa970_plan(6, 1, 0, 0, false), R633Kw4aPlan::NONE);
        assert!(r633kw_4aa970_notifies(
            r633kw_4aa970_plan(0, 0, 0, 0, false),
            7
        ));
        assert!(!r633kw_4aa970_notifies(
            r633kw_4aa970_plan(0, 0, 0, 0, false),
            0
        ));
        assert!(!r633kw_4aa970_notifies(R633Kw4aPlan::NONE, 7));
    }

    #[test]
    fn r633kw_502370_body() {
        assert_eq!(obs("502370.tick"), [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(obs("502370.cmp"), [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(obs("502370.tbl0"), [0x3F80_0000; 7]);
        assert_eq!(obs("502370.tbl1"), [0x3F80_0000; 7]);
        assert_eq!(obs("502370.tbl2"), [0x3F40_0000; 7]);
        assert_eq!(obs("502370.tbl3"), [0x3F4C_CCCD; 7]);
        assert_eq!(R633KW_502370_SPEED_TABLE[0], 1.0);
        close(R633KW_502370_SPEED_TABLE[2], 0.75);
        assert_eq!(R633KW_502370_THRESHOLD_BITS, 0x3F66_6666);
        assert_eq!(R633KW_502370_CLOCK_STEP, 500);
        assert_eq!(R633KW_502370_GRAVITY, -9.81);

        assert!(r633kw_502370_fast_branch(1, 0x7F7F_FFFF));
        assert!(r633kw_502370_fast_branch(0, 0x3F66_6665));
        assert!(!r633kw_502370_fast_branch(0, 0x3F66_6666));
        assert!(!r633kw_502370_fast_branch(0, 0x4000_0000));
        assert_eq!(r633kw_502370_rebase(1000, 600), 600);
        assert_eq!(r633kw_502370_rebase(2000, 600), 1500);
        assert_eq!(r633kw_502370_rebase(1100, 600), 600);

        let ident = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        assert_eq!(r633kw_502370_mul3([1.0, 2.0, 3.0], &ident), [1.0, 2.0, 3.0]);
        let rot = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        assert_eq!(r633kw_502370_mul3([1.0, 2.0, 3.0], &rot), [-2.0, 1.0, 3.0]);
        let g = r633kw_502370_gravity(&ident);
        close(g[0], 0.0);
        close(g[1], -9.81);
        close(g[2], 0.0);
        let mut m2 = [0.0f32; 12];
        m2[3] = 1.0;
        m2[4] = 2.0;
        m2[5] = 3.0;
        let g2 = r633kw_502370_gravity(&m2);
        close(g2[0], -9.81);
        close(g2[1], -19.62);
        close(g2[2], -29.43);
        assert_eq!(r633kw_502370_speed(0), 1.0);
        assert_eq!(r633kw_502370_speed(7), 0.95);
        assert_eq!(r633kw_502370_speed(9), 1.0);
    }

    #[test]
    fn r633kw_421130_select() {
        assert_eq!(obs("421130.mode"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("421130.a"), [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(obs("421130.b"), [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(obs("421130.active"), [0; 7]);
        assert_eq!(obs("421130.flag"), [0; 7]);
        assert_eq!(obs("421130.qword"), [0; 7]);

        assert_eq!(
            r633kw_421130_key(
                obs("421130.mode")[0],
                obs("421130.a")[0],
                obs("421130.b")[0]
            ),
            100
        );
        assert_eq!(
            r633kw_421130_key(
                obs("421130.mode")[5],
                obs("421130.a")[5],
                obs("421130.b")[5]
            ),
            97
        );
        assert_eq!(r633kw_421130_plan(0, 0, 1), None);
        assert_eq!(r633kw_421130_plan(2, 0, 1), None);
        assert_eq!(r633kw_421130_plan(4, 0, 1), None);
        assert_eq!(r633kw_421130_plan(1, 2, 1), None);
        let p = r633kw_421130_plan(1, 0, 9).unwrap();
        assert_eq!(
            (p.active, p.tag, p.need_e40, p.call_421720),
            (0, 0x0059_2258, false, true)
        );
        let p = r633kw_421130_plan(1, 1, 9).unwrap();
        assert_eq!(
            (p.active, p.tag, p.need_e40, p.call_421720),
            (1, 0x0059_2259, true, false)
        );
        let p = r633kw_421130_plan(3, 9, 0x1234).unwrap();
        assert_eq!((p.active, p.tag, p.need_e40), (1, 0x1234, true));
        assert_eq!(r633kw_42_check(p), R633KW_42_E40);
        let p = r633kw_421130_plan(1, 0, 9).unwrap();
        assert_eq!(r633kw_42_check(p), R633KW_42_DC0);
        assert_eq!(R633KW_42_CONFIRM_CODE, 98);
    }

    #[test]
    fn r633kw_420e90_select() {
        assert_eq!(obs("420E90.a"), [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(obs("420E90.b"), [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(obs("420E90.active"), [0; 7]);
        assert_eq!(obs("420E90.flag"), [0; 7]);
        assert_eq!(obs("420E90.code"), [0x5756_5153; 7]);

        assert_eq!(r633kw_420e90_plan(0, 1, 0), None);
        assert_eq!(r633kw_420e90_plan(2, 1, 0), None);
        assert_eq!(r633kw_420e90_plan(1, 2, 0), None);
        let p = r633kw_420e90_plan(1, 0, 9).unwrap();
        assert_eq!(
            (p.active, p.tag, p.need_e40, p.call_421720),
            (1, 0x0059_2255, true, false)
        );
        let p = r633kw_420e90_plan(1, 1, 9).unwrap();
        assert_eq!(
            (p.active, p.tag, p.need_e40, p.call_421720),
            (0, 0x0059_2256, false, true)
        );
        assert_eq!(r633kw_42_check(p), R633KW_42_DC0);
        let p = r633kw_420e90_plan(3, 9, 0x1234).unwrap();
        assert_eq!(
            (p.active, p.tag, p.need_e40, p.call_421720),
            (0, 0x1234, false, true)
        );
        // The two confirm helpers use disjoint tag pools.
        assert_ne!(R633KW_421130_TAG_V0, R633KW_420E90_TAG_V0);
        assert_ne!(R633KW_421130_TAG_V1, R633KW_420E90_TAG_V1);
    }

    #[test]
    fn r633kw_462270_transform() {
        assert_eq!(obs("462270.u0"), [0; 7]);
        assert_eq!(obs("462270.u1"), [0x3F80_0000; 7]);
        assert_eq!(obs("462270.u2"), [0; 7]);
        assert_eq!(obs("462270.dt"), [0x3D00_0000; 7]);

        assert_eq!(R633KW_462270_UP, [0.0, 1.0, 0.0]);
        close(f32::from_bits(obs("462270.u1")[0]), 1.0);
        assert_eq!(f32::from_bits(obs("462270.dt")[0]), R633KW_462270_DT);
        assert_eq!(R633KW_462270_DT, 0.03125);
        assert_eq!(R633KW_462270_CLEAR_WORDS, [776, 780, 784, 740, 744, 748]);

        let ident = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        assert_eq!(r633kw_462270_mul3([1.0, 2.0, 3.0], &ident), [1.0, 2.0, 3.0]);
        let rot = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        assert_eq!(r633kw_462270_mul3([1.0, 2.0, 3.0], &rot), [-2.0, 1.0, 3.0]);
        let mut pos = [1.0f32, 2.0, 3.0];
        r633kw_462270_add_scaled(&mut pos, &[4.0, 5.0, 6.0], R633KW_462270_DT);
        assert_eq!(pos, [1.125, 2.15625, 3.1875]);
    }

    #[test]
    fn r633kw_41cdc0_display() {
        assert_eq!(obs("41CDC0.ptr")[0], 0x005C_3702C);
        assert_eq!(obs("41CDC0.ptr")[5], 0);
        assert_eq!(obs("41CDC0.gap0a"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("41CDC0.gap0b"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("41CDC0.seed0"), [32; 7]);
        assert_eq!(obs("41CDC0.seed1"), [0; 7]);
        assert_eq!(obs("41CDC0.seed2"), [32; 7]);
        assert_eq!(obs("41CDC0.seed3"), [0; 7]);
        assert_eq!(obs("41CDC0.code"), [0x5756_5153; 7]);

        assert_eq!(r633kw_41cdc0_mark(5, true, 1, 1), b'S');
        assert_eq!(r633kw_41cdc0_mark(6, true, 1, 1), b'P');
        assert_eq!(r633kw_41cdc0_mark(0, true, 1, 1), b'O');
        assert_eq!(r633kw_41cdc0_mark(5, false, 1, 1), b'-');
        assert_eq!(r633kw_41cdc0_build(&[true; 14], 1, 1), "OOOOOSP PSOOOOO");
        assert_eq!(r633kw_41cdc0_build(&[true; 14], 0, 0), "OOOOOOS SOOOOOO");
        assert_eq!(r633kw_41cdc0_build(&[false; 14], 1, 1), "------- -------");
        assert_eq!(R633KW_41CDC0_RECORD_BYTES, 84);
        assert_eq!(R633KW_41CDC0_GAP_START, 68);
        assert_eq!(R633KW_41CDC0_GAP_END, 72);
    }

    #[test]
    fn r633kw_44e380_camera() {
        assert_eq!(obs("44E380.cf8"), [0; 7]);
        assert_eq!(obs("44E380.actor504"), [5, 5, 5, 5, 5, 0, 5]);
        assert_eq!(obs("44E380.actor1772"), [0; 7]);
        assert_eq!(obs("44E380.code"), [0x5652_5153; 7]);

        // dump values: 7C4CF8=0 and 1772=0 keep the anchor inactive
        assert!(!r633kw_44e380_active(
            obs("44E380.actor504")[0] as u8,
            obs("44E380.actor1772")[0],
            obs("44E380.cf8")[0]
        ));
        assert!(!r633kw_44e380_active(5, 1, 0));
        assert!(!r633kw_44e380_active(5, 0, 1));
        assert!(!r633kw_44e380_active(5, 1, 1));
        assert!(r633kw_44e380_active(0x20, 1, 1));
        assert!(r633kw_44e380_active(0xFF, 1, 1));
        assert!(!r633kw_44e380_active(0x00, 1, 1));

        assert_eq!(
            r633kw_44e380_anchor([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]),
            [5.0, 7.0, 9.0]
        );
        assert_eq!(r633kw_44e380_neg([1.0, -2.0, 3.0]), [-1.0, 2.0, -3.0]);
        let ident = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        assert_eq!(r633kw_44e380_mul3([1.0, 2.0, 3.0], &ident), [1.0, 2.0, 3.0]);
        let rot = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        assert_eq!(r633kw_44e380_mul3([1.0, 2.0, 3.0], &rot), [-2.0, 1.0, 3.0]);
        assert!(r633kw_44e380_has_s(&[b'H', b'S', b'R']));
        assert!(!r633kw_44e380_has_s(&[b'H', b'T', b'R']));
        assert_eq!(R633KW_44E380_CHAR_S, b'S');
        assert_eq!(f32::from_bits(R633KW_44E380_RANGE_BITS[0]), 3.5);
        assert_eq!(f32::from_bits(R633KW_44E380_RANGE_BITS[1]), 15.0);
        assert_eq!(f32::from_bits(R633KW_44E380_RANGE_BITS[2]), 30.0);
        assert_eq!(f32::from_bits(R633KW_44E380_ONE_BITS), 1.0);
        assert_eq!(R633KW_44E380_COPY_BYTES, 36);
    }

    #[test]
    fn r633kw_4311f0_visibility() {
        assert_eq!(obs("4311F0.count"), [12, 12, 12, 12, 12, 0, 12]);
        assert_eq!(obs("4311F0.camcount"), [8; 7]);
        assert_eq!(obs("4311F0.obscount"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("4311F0.flow"), [0; 7]);
        assert_eq!(obs("4311F0.f39")[0], 0x3F47_4561);
        assert_eq!(obs("4311F0.fx")[0], 0xC40E_CE0C);
        assert_eq!(obs("4311F0.fy")[0], 0x4214_7254);
        assert_eq!(obs("4311F0.fz")[0], 0xC420_28B6);
        assert_eq!(obs("4311F0.cam0")[0], 0x0066_1D98);
        assert_eq!(obs("4311F0.cam0f")[0], 0x4021_CB66);
        assert_eq!(obs("4311F0.obs0"), [0; 7]);
        assert_eq!(obs("4311F0.code"), [0x5752_5153; 7]);

        let eps_y =
            f64::from_bits((obs("4311F0.epsyhi")[0] as u64) << 32 | obs("4311F0.epsylo")[0] as u64);
        let eps_xz = f64::from_bits(
            (obs("4311F0.epsxzhi")[0] as u64) << 32 | obs("4311F0.epsxzlo")[0] as u64,
        );
        assert_eq!(eps_y, 0.05);
        assert_eq!(eps_xz, 0.02);
        assert_eq!(R633KW_4311F0_EPS_Y, 0.05);
        assert_eq!(R633KW_4311F0_EPS_XZ, 0.02);
        assert_eq!(R633KW_4311F0_D103_GATE_BITS, 0x3E19_999A);
        assert_eq!(f32::from_bits(R633KW_4311F0_D103_GATE_BITS), 0.15f32);

        assert!(r633kw_4311f0_metric_hit(0.5, 0.4, 0.2));
        assert!(!r633kw_4311f0_metric_hit(1.0, 0.4, 0.2));
        assert!(r633kw_4311f0_metric_hit(0.0, 0.0, 0.0) == false);
        assert!(r633kw_4311f0_cleanup(1, 0, 0, 0.0, 0.0, 0.0));
        assert!(!r633kw_4311f0_cleanup(0, 0, 0, 0.0, 0.0, 0.0));
        assert!(!r633kw_4311f0_cleanup(1, 1, 0, 0.0, 0.0, 0.0));
        assert!(!r633kw_4311f0_cleanup(1, 0, 0x3E19_999A, 0.0, 0.0, 0.0));
        assert!(!r633kw_4311f0_cleanup(1, 0, 0, 0.03, 0.0, 0.0));
        assert!(!r633kw_4311f0_cleanup(1, 0, 0, 0.0, 0.06, 0.0));
        assert!(!r633kw_4311f0_cleanup(1, 0, 0, 0.0, 0.0, 0.03));
        assert!(r633kw_4311f0_cleanup(1, 0, 0x3E00_0000, 0.01, 0.01, 0.01));

        assert!(r633kw_4311f0_sweep_window(1));
        assert!(!r633kw_4311f0_sweep_window(8));
        assert!(!r633kw_4311f0_sweep_window(0));
        for (i, &t) in obs("4311F0.tick").iter().enumerate() {
            assert_eq!(r633kw_4311f0_sweep_window(t), t & 7 != 0, "dump {i}");
        }
    }

    #[test]
    fn r633kw_49d5a0_fade() {
        assert_eq!(obs("49D5A0.c0"), [0; 7]);
        assert_eq!(obs("49D5A0.c1"), [0; 7]);
        assert_eq!(obs("49D5A0.c2"), [0; 7]);
        assert_eq!(obs("49D5A0.c3"), [0; 7]);
        assert_eq!(obs("49D5A0.step"), [0x3C23_D70A; 7]);
        assert_eq!(obs("49D5A0.f0"), [0; 7]);
        assert_eq!(obs("49D5A0.f4"), [0; 7]);
        assert_eq!(obs("49D5A0.f8"), [0; 7]);
        assert_eq!(obs("49D5A0.fc"), [0; 7]);
        assert_eq!(obs("49D5A0.flag"), [0; 7]);

        assert_eq!(R633KW_49D5A0_STEP_BITS, 0x3C23_D70A);
        assert_eq!(R633KW_49D5A0_STEP_GLOBAL, 0x0059_78F0);
        assert_eq!(R633KW_49D5A0_LIMIT, 100);
        close(f32::from_bits(R633KW_49D5A0_STEP_BITS), 0.01);
        close(r633kw_49d5a0_scale(0), 0.99);
        close(r633kw_49d5a0_scale(1), 0.98);
        close(r633kw_49d5a0_scale(98), 0.01);
        assert!(r633kw_49d5a0_scale(99).abs() < 1e-6);

        let mut counter = 0u32;
        let mut vals = [1.0f32, 2.0, 3.0, 4.0];
        assert!(!r633kw_49d5a0_tick(&mut counter, &mut vals));
        assert_eq!(counter, 1);
        close(vals[0], 0.99);
        close(vals[3], 3.96);

        let mut counter = 99u32;
        let mut vals = [1.0f32, 2.0];
        assert!(r633kw_49d5a0_tick(&mut counter, &mut vals));
        assert_eq!(counter, 0);
        assert_eq!(vals, [0.0, 0.0]);

        let mut counter = 50u32;
        let mut vals = [1.0f32];
        assert!(!r633kw_49d5a0_tick(&mut counter, &mut vals));
        assert_eq!(counter, 51);
        close(vals[0], r633kw_49d5a0_scale(50));
    }

    #[test]
    fn r633kw_4a5ea0_scroll() {
        assert_eq!(obs("4A5EA0.code"), [0x8955_5751; 7]);
        assert_eq!(R633KW_4A5EA0_CURSOR_OFF, 102);
        assert_eq!(
            R633KW_4A5EA0_CODES,
            [13, 0x4800, 0x5000, 0x4700, 0x4F00, 0x4900, 0x5100]
        );

        let mut c = 5u16;
        assert_eq!(
            r633kw_4a5ea0_apply(13, &mut c, 0x1234, 0, 10 << 16, 2 << 16, true, false),
            2
        );
        assert_eq!(c, 4);
        let mut c = 5u16;
        assert_eq!(
            r633kw_4a5ea0_apply(13, &mut c, 0x1234, 0, 10 << 16, 2 << 16, false, true),
            2
        );
        assert_eq!(c, 6);
        let mut c = 5u16;
        assert_eq!(
            r633kw_4a5ea0_apply(13, &mut c, 0x1234, 0, 10 << 16, 2 << 16, false, false),
            0
        );
        assert_eq!(c, 5);

        let mut c = 5u16;
        assert_eq!(
            r633kw_4a5ea0_apply(0x4800, &mut c, 0, 0, 10 << 16, 2 << 16, false, false),
            2
        );
        assert_eq!(c, 4);
        let mut c = 5u16;
        assert_eq!(
            r633kw_4a5ea0_apply(0x4800, &mut c, 0, 0xFFFF_FFFF, 0, 0, false, false),
            2
        );
        assert_eq!(c, 0);
        let mut c = 8u16;
        assert_eq!(
            r633kw_4a5ea0_apply(0x5000, &mut c, 0, 0, 10 << 16, 2 << 16, false, false),
            2
        );
        assert_eq!(c, 9);
        let mut c = 8u16;
        assert_eq!(
            r633kw_4a5ea0_apply(0x5000, &mut c, 0, 1 << 16, 0, 0, false, false),
            2
        );
        assert_eq!(c, 8);
        let mut c = 9u16;
        assert_eq!(
            r633kw_4a5ea0_apply(0x4700, &mut c, 0, 0, 0, 0, false, false),
            2
        );
        assert_eq!(c, 0);
        let mut c = 9u16;
        assert_eq!(
            r633kw_4a5ea0_apply(0x4F00, &mut c, 0x1000, 0x0300, 0, 0, false, false),
            2
        );
        assert_eq!(c, 0x0D00);
        let mut c = 9u16;
        assert_eq!(
            r633kw_4a5ea0_apply(0x4900, &mut c, 0, 4, 0, 0, false, false),
            2
        );
        assert_eq!(c, 5);
        let mut c = 9u16;
        assert_eq!(
            r633kw_4a5ea0_apply(0x5100, &mut c, 0, 4, 10 << 16, 2 << 16, false, false),
            2
        );
        assert_eq!(c, 13);
        let mut c = 5u16;
        assert_eq!(
            r633kw_4a5ea0_apply(
                0x5100,
                &mut c,
                0x1234,
                1 << 16,
                4 << 16,
                4 << 16,
                false,
                false
            ),
            2
        );
        assert_eq!(c, 0x1234);
        let mut c = 5u16;
        assert_eq!(r633kw_4a5ea0_apply(0, &mut c, 0, 0, 0, 0, false, false), 0);
        assert_eq!(c, 5);
    }
}
