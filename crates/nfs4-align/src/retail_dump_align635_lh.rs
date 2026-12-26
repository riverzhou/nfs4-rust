//! Round 635 Batch LH -- dump-numeric alignment of ten 1880..2082 B UI/geometry functions.
//!
//! Evidence is restricted to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned code
//! in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the state
//! extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All ten code ranges are byte-identical in 7/7 dumps (19710 bytes). `R635LH_OBS` holds the
//! observed dword in each dump, in `R635LH_DUMPS` order; constants and tests are table-driven
//! over those values. `sub_4991A0` case 7 was cross-checked with Capstone because Hex-Rays
//! dropped the two register arguments there (0x49985C sets edx=8/ebx=0, 0x499875 sets
//! edx=3/ebx=1, 0x499893 sets edx=4/ebx=1).

#![allow(dead_code)]

pub const R635LH_DUMPS: [&str; 7] = crate::common::DUMPS;

pub type R635LhFn = crate::common::FnMeta;

pub const R635LH_FUNCS: [R635LhFn; 10] = [
    R635LhFn {
        name: "sub_4991A0",
        ea: 0x004991A0,
        size: 1880,
        sha256: "1fe9f96ffe48cfd5a6e04a11e819534efb69375d1467bb44309d8f55d5b05d82",
        fnv64: 0xF21154AE73E13FF5,
        semantic: "menu/HUD query dispatch on eax case: v12={5B831C,5B8320,5B8324}={3,5,5}; case1 returns 180 for a2=0, 110 for 0<a2<=2 else 0; cases 2/3/4 return 4/3/30; case5 draws row v12[a2&0xffff] colour 0xFF004A96 when bit17 of a2 is set else 0xFF34F9D5; case6 per-car row from 4A5850(0,(a2>>8)&0xff) with base colours 0xFF004A96/0xFF1A7C6B/0xFF800000, selection overrides to 0xFFFFFFFF, text '%d(+%d)' or '%d' and '%d (%s)'; case7 calls 4A5700(a3,edx,ebx) with (8,0)/(3,1)/(4,1) for a2 0/1/2; case8 returns 741404; case9 returns 741404>=2",
        test: "r635lh_4991a0_dispatch",
    },
    R635LhFn {
        name: "sub_51FC50",
        ea: 0x0051FC50,
        size: 1899,
        sha256: "06d1638946bcec3676eb8cd2943a9743c605bd9f7f0164777fb07c48c0bcb8e3",
        fnv64: 0x716833967F0BBA57,
        semantic: "standings list: four frame lines 0xFF00FFFF between rect points v66[0]/[1]/[3]/[4]/[5]/[8]; player rows 741404, name colour 0xFFFFFF00 when byte(v75+504)&4 else 0xFFFFFFFF, sum dword(v75+172); type 1 pair 0xFFAAAAAA then 0xFFAA0000, type 2 reversed, type 3 white/white, type 4/6 0xFFAA0000 then 0xFFFFFFFF (type 4 uses 0xFFAAAAAA when 7C4CA0==1); opponent rows 741408, name '%s %s'; flags v72(type3), v71(type1), v68(type6 or dword(v75+122)!=0); final pair (any type1 -> 0xFFAAAAAA/0xFFAA0000, done -> 0xFFAA0000/0xFFFFFFFF, else 0xFFAA0000/0xFFAAAAAA), done also when 74140C==3 or 7C4CA0!=1 && v72==0; total v69 drawn at v66[4],v66[5] mode 4",
        test: "r635lh_51fc50_rows",
    },
    R635LhFn {
        name: "sub_4BEB60",
        ea: 0x004BEB60,
        size: 1906,
        sha256: "fbe54aff05ecd8c29650c5f20d6cb307d3b399a621ed8b1f370f6300dc0f8103",
        fnv64: 0x233A4A6CF8B3D9D2,
        semantic: "scroll list panel: word236 state 2 increments word238 by 20 up to 680 then state 3; state 1 decrements word238 by 20 down to word12 then state 0; when state!=3 draws with 4BF420, 490430 -> row flag bit1, callbacks a1+116; colours 0x7F000000,0xFF000000,0xFF00AAAA,0xFF0000AA; visible rows=min(hi16(a1+110),v15), v22=(visible+1)*hi16(a1+108); row gradient and per-column gradient from hi16(a1+8*i+124/126) and hi16(a1+88+2*i); flags: bit0 selected hi16(a1+232)==i, bit1 490430, bit2 a2 && 4EC990; bottom hint 4BCC10 when hi16(a1+110)<v15; per-column text 4EC990 and 536A10; draws 4BCCF0 when v25 && word236==0",
        test: "r635lh_4beb60_scroll",
    },
    R635LhFn {
        name: "sub_483270",
        ea: 0x00483270,
        size: 1968,
        sha256: "8fc5259080ecbc689a476fc2e6f32d04d99ee2b56cd7e675e769b8c15b3aa99d",
        fnv64: 0x3D843AB904C51129,
        semantic: "scrolling text panel over rect flt_726E7C..98: hover inside x band (821B30 > x1 and x1+width > 821B30) reads 4EC950 slot; slot<row_count sets top 726E60=726E70+slot; out-of-range with 726BCC+32<9E6D54 sets 726BCC=9E6D54 and steps top -1 (slot<0) or +1 (slot>=row_count); 483130, 42E0F0(36,127) on change; gradient shades 0xC0120B37/0xC015113C/0xC00F0532; .rdata 5960CF=140,5960D3=5,5960D7=-5,5960DB=-16,5960DF=15,5960E3=-15,5960E7=-1,5960EB=10,5960EF=-6; item text 49F990(3, colour) colour 0xFFFFFFFF for top row else (726C9C<<24)|0x1A7C6B; scrollbar 0xFF0851C5/0xFF0A1A5A, selected background 0x800851C5; rows 726E70..726E74 capped by 726E64, item text from *(726E68+4*i) or callback 726E9C",
        test: "r635lh_483270_panel",
    },
    R635LhFn {
        name: "sub_541D50",
        ea: 0x00541D50,
        size: 1974,
        sha256: "3fc26657bc3111cadf1510c5d3efbe87af32fa837f231bfcaa6c47958147fe38",
        fnv64: 0x51BD509D01FDE45C,
        semantic: "4x4 tile grid update: 8B0F84=125 when 490430 else 8B0F88; gate 8B1B94==0 && hi16(5C37DE)==2 && 8B0FA0==0 && 5C37F0 not 3/7; counter/130==1 clears the 4x4 board and seeds 6 cells from 5C3638/5C363C pairs, /300==1 advances 5C3758 modulo 33 (or 29 when 8B0F9C==0); cell dword index 36*col+9*row maps 8B0FA8/8B0FAC/8B0FB6(+word)/8B0FBC/8B0FC0; full scan sets 8B0FA0=0; else random col=5474D8&3,row=5474D8%5C37E4, occupied cell cleared then animation starts, else retry counter>5 clears first empty; draw 53E770(col, value+row, 90*row+60, 96*col+249, 1,1,(8B0F84<<24)|0xFFFFFF); animation count>24 pops; 5C37F0==8 overlays 47E4C0(249,60,90,96) and 47E7B0(249,60,360,384); 52A9D0/53F260/53EE80",
        test: "r635lh_541d50_grid",
    },
    R635LhFn {
        name: "sub_4C5A30",
        ea: 0x004C5A30,
        size: 1976,
        sha256: "2aeeff913171974fc365c002069a7de98404b283a66a85f90e62afcf4cc9d67e",
        fnv64: 0x1658A46DB1D92303,
        semantic: "result row list (8 slots): 7C4D10=2 iff word_5B46CA[7C4CE4]==530 else 1; defaults 7C4D14=0,7C4D18=3,7C4D1C=0,7C4D20=2,7C4CC8=0,7C4CD4=7C4CC0,7C4CD8=7C4CC4; switch 7C4BEC: case0 rows from 472EA0(7C4B40) and 7C4CA4 (7C4CA0=7C4CA4); case1 rows from 7C4B40 and 7C4B94, counts select 7C4CA0=6/4/5 with 54/58/5C=0/5/1, 2/0/2, 0/0/4; cases2..4 materialise hi16(826566) rows from 5BA268/472D10; sum clamps: no success -> CA0=9, 5C=1 (4C<4) else 0, 58=clamp(8-5C-4C,1,5); 4C!=0 -> CA0=8, 5C=clamp(8-4C-50,0,4); else CA0=7, 5C=1 (50<5) or 4C, 54=clamp(8-5C-50,1,5); 4C37A0 every third row when 825D6C==0 and not (4C==1 and 7C4D04 in 3,4); 4C40E0(54+4C,0); completion 7C4CA0=0 -> CAC=CEC+1, CA8=CAC*(4C+54), flags [1,1,1,0], 1 -> CAC=1/CA8=999 flags [0,1,0,1], 2 -> CAC=999/CA8=999 flags [0,0,1,1], >=3 -> CAC=CEC+1/CA8=999 flags [0,1,1,0]",
        test: "r635lh_4c5a30_rows",
    },
    R635LhFn {
        name: "sub_588438",
        ea: 0x00588438,
        size: 1980,
        sha256: "8fba4094e37d2559f0e4627eb9e98f2f1b4cbe8f2e3c9917273f87154408a43e",
        fnv64: 0x7D2D6D06FABF6819,
        semantic: "12-tap recursive filter over a4 records at a1+a2*4+417*4: 588378(a1+69) fills coefs v24..v35; bias v36=12582912.0 when a3 else 0.0; per record t: slot S=11-(t%12) of ring a1[81..92], dot = coefs[0]*ring[(S+1)%12]+old + coefs[1..11]*ring[(S+i)%12], ring[S]=dot, stored float=dot+bias (12 outputs stride 48)",
        test: "r635lh_588438_taps",
    },
    R635LhFn {
        name: "sub_4FEB60",
        ea: 0x004FEB60,
        size: 2017,
        sha256: "eb92dbaf417bfb4937a41c8ccbda0027370f5478135e5da7052477b152d7fc86",
        fnv64: 0x1763565D67D6F012,
        semantic: "car input/steer state: budget 49152 when a1[488]!=0 else 0x3FFF when 7C4BEC==1, else 0; 4FE800; reset block when byte1135 (dword1124=0, bytes 1100/1104/1108=0, 1102=1107=1109=1, 1101=1105=-1; scales a1[20..22] and a1[88..90] by flt_59BBEC=0.98 when word420==0); steer step v57=(int)((ratio*(536)+68 - 1)*60)+16 when ratio>1 and 7C4BEC<=1 and 7C4BF4 not 1/2; byte1104 tracks byte1100 by -min(v57,d) or +min(16,d); byte1105 tracks byte1101 using table *(1140)+0x1A4/0x1C4 floats when *(536)+52!=0; word1112 decrements when hi16(a1+1110)>0; byte1102 state with 7C4D84[28*a1[488]]==1 and 853B64+60>853B5C hysteresis; target row scan i<*(1140)+12 accepts int(*(1140)+0x178)*float(a1+0x498+4*i) < float(a1+0x43C); a1[1124] slews to a1[1120] with round(*(1140)+0x1F4) same-sign or round(*(1140)+0x1F8) opposite-sign; stores min(byte/255,1) at a1+550/54C and 1360/1356, abs(a1[1124]+1)/128 at 1352",
        test: "r635lh_4feb60_steer",
    },
    R635LhFn {
        name: "sub_433EA0",
        ea: 0x00433EA0,
        size: 2028,
        sha256: "859f45d785b0b4f17cb18b96fbfebab7ce8659719ea38729f62f1746202e327d",
        fnv64: 0xA8C232D41310C5D4,
        semantic: "quad batcher: record 5E05B4[378*a2], count=v51[a4], triangle list v51[a4+11], triangles stride 13; four corners at 28*idx+a3 in order 1,0,3,2; require float(*(corner+8)+8) <= float(655B94+44); depth bytes corner+20 of 4 corners AND to 0, packed hi16(corner+2) of 4 corners AND to 0 and OR without 0x20; accept when triangle byte11<0 or OR of depth bytes has 0x10 or 686370==(cross1<) or 686370==(cross2<); then either merge max of corner bytes +20/+21/+22 into geom bytes +16/+17/+18 (when 64F9D8[12*idx]&4 or *a1==1 or 7C3D4C gate) or emit 192-byte node copying x/y/z, colour/flags and 4 corner structs; bump 828FD8 by 192 per node and align up to 32, abort 4010E0 when over pool; return node count",
        test: "r635lh_433ea0_quad_batch",
    },
    R635LhFn {
        name: "sub_4BB410",
        ea: 0x004BB410,
        size: 2082,
        sha256: "420c94e48855e101a00646e922b5f2735b107abd40b24b3a8ba738f03161175f",
        fnv64: 0xD2BDA93E88062589,
        semantic: "race info panel: template 64 bytes from 741C30; if 825D6C && !(byte36&1) byte8|=1; rows from table 5B945C/5B9680 driven by hi16(a1+92), item geometry hi16(a1+10/12/142+8i/144+8i), row pointer v22 = *(&5B9680+7*v3+i); quad strokes 538970 with colours dword_7CB094/-1, i=0 uses v22[2..9] twice (half split at +v26/2), i=2 uses v22[2..9] at offset hi16(v22+2)/v22[1], i=3..6 use v22[11..18] when 4B9060!=0 else v22[2..9]; colour bars 538CD0 alternating 0x98900010/0x98186A02 across hi16(a1+138..188); name text a1+124 at (hi16(a1+38)-10, hi16(a1+42)/2+hi16(a1+36)-7) colour -1 when a2 else 0xFF34F9D5; percent x=a1[112],y=a1[116] via 4B92C0(0.01,..)*100 +/-0.005 then int; sprintf '(%02d%%, %02d%%)' with y first then x; 49F990(v14, hi16(a1+40)+hi16(a1+38)+10,0,hi16(a1+36),0,v35)",
        test: "r635lh_4bb410_gauge",
    },
];

pub type R635LhObs = crate::common::ObsRow;

#[rustfmt::skip]
pub const R635LH_OBS: [R635LhObs; 195] = [
    crate::obs_row!("4991A0.t0", 0x005B831C, [0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003]),
    crate::obs_row!("4991A0.t1", 0x005B8320, [0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005]),
    crate::obs_row!("4991A0.t2", 0x005B8324, [0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005]),
    crate::obs_row!("4991A0.g741404", 0x00741404, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g741408", 0x00741408, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g74140C", 0x0074140C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g7C4CA0", 0x007C4CA0, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g7C4CA4", 0x007C4CA4, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g7C4D04", 0x007C4D04, [0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002]),
    crate::obs_row!("4991A0.g7C4D24", 0x007C4D24, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g7C4BEC", 0x007C4BEC, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g7C4CE4", 0x007C4CE4, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g7C4C9C", 0x007C4C9C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g82651C", 0x0082651C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g72AF20", 0x0072AF20, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4991A0.g5B9E18", 0x005B9E18, [0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005]),
    crate::obs_row!("4991A0.g5B9EC0", 0x005B9EC0, [0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006, 0x00000006]),
    crate::obs_row!("4991A0.c0", 0x004991A0, [0x55575651, 0x55575651, 0x55575651, 0x55575651, 0x55575651, 0x55575651, 0x55575651]),
    crate::obs_row!("4991A0.c4a96", 0x0049931B, [0xFF004A96, 0xFF004A96, 0xFF004A96, 0xFF004A96, 0xFF004A96, 0xFF004A96, 0xFF004A96]),
    crate::obs_row!("4991A0.c34f9", 0x00499331, [0xFF34F9D5, 0xFF34F9D5, 0xFF34F9D5, 0xFF34F9D5, 0xFF34F9D5, 0xFF34F9D5, 0xFF34F9D5]),
    crate::obs_row!("4991A0.c1a7c", 0x00499458, [0xFF1A7C6B, 0xFF1A7C6B, 0xFF1A7C6B, 0xFF1A7C6B, 0xFF1A7C6B, 0xFF1A7C6B, 0xFF1A7C6B]),
    crate::obs_row!("4991A0.c800000", 0x00499546, [0xFF800000, 0xFF800000, 0xFF800000, 0xFF800000, 0xFF800000, 0xFF800000, 0xFF800000]),
    crate::obs_row!("51FC50.c0", 0x0051FC50, [0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153]),
    crate::obs_row!("51FC50.cntA", 0x00741404, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("51FC50.cntB", 0x00741408, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("51FC50.cntC", 0x0074140C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("51FC50.ca0", 0x007C4CA0, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("51FC50.ce4", 0x007C4CE4, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("51FC50.bec", 0x007C4BEC, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("51FC50.bf4", 0x007C4BF4, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("51FC50.f074", 0x007CB074, [0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x00000000, 0x402CCCCD]),
    crate::obs_row!("51FC50.c00ffff", 0x0051FC95, [0xFF00FFFF, 0xFF00FFFF, 0xFF00FFFF, 0xFF00FFFF, 0xFF00FFFF, 0xFF00FFFF, 0xFF00FFFF]),
    crate::obs_row!("51FC50.caaaaaa", 0x0051FDA7, [0xFFAAAAAA, 0xFFAAAAAA, 0xFFAAAAAA, 0xFFAAAAAA, 0xFFAAAAAA, 0xFFAAAAAA, 0xFFAAAAAA]),
    crate::obs_row!("51FC50.caa0000", 0x0051FDD4, [0xFFAA0000, 0xFFAA0000, 0xFFAA0000, 0xFFAA0000, 0xFFAA0000, 0xFFAA0000, 0xFFAA0000]),
    crate::obs_row!("51FC50.cffff00", 0x0051FFB4, [0xFFFFFF00, 0xFFFFFF00, 0xFFFFFF00, 0xFFFFFF00, 0xFFFFFF00, 0xFFFFFF00, 0xFFFFFF00]),
    crate::obs_row!("4BEB60.c0", 0x004BEB60, [0x57565153, 0x57565153, 0x57565153, 0x57565153, 0x57565153, 0x57565153, 0x57565153]),
    crate::obs_row!("4BEB60.c680", 0x004BEB9B, [0x000002A8, 0x000002A8, 0x000002A8, 0x000002A8, 0x000002A8, 0x000002A8, 0x000002A8]),
    crate::obs_row!("4BEB60.c7f000000", 0x004BECB3, [0x7F000000, 0x7F000000, 0x7F000000, 0x7F000000, 0x7F000000, 0x7F000000, 0x7F000000]),
    crate::obs_row!("4BEB60.cff00aaaa", 0x004BEC95, [0xFF00AAAA, 0xFF00AAAA, 0xFF00AAAA, 0xFF00AAAA, 0xFF00AAAA, 0xFF00AAAA, 0xFF00AAAA]),
    crate::obs_row!("4BEB60.cff0000aa", 0x004BEC9C, [0xFF0000AA, 0xFF0000AA, 0xFF0000AA, 0xFF0000AA, 0xFF0000AA, 0xFF0000AA, 0xFF0000AA]),
    crate::obs_row!("4BEB60.cff000000", 0x004BECF9, [0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000]),
    crate::obs_row!("4BEB60.g3d4c", 0x007C3D4C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4BEB60.gca0", 0x007C4CA0, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4BEB60.g6d54", 0x009E6D54, [0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650]),
    crate::obs_row!("483270.c0", 0x00483270, [0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153]),
    crate::obs_row!("483270.r6E78", 0x00726E78, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E6C", 0x00726E6C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E64", 0x00726E64, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E60", 0x00726E60, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E70", 0x00726E70, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E74", 0x00726E74, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E68", 0x00726E68, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E9C", 0x00726E9C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r821B30", 0x00821B30, [0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x00000167, 0x00000038]),
    crate::obs_row!("483270.r821B34", 0x00821B34, [0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000000CA, 0x00000067]),
    crate::obs_row!("483270.r6C9C", 0x00726C9C, [0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF]),
    crate::obs_row!("483270.r6BCC", 0x00726BCC, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E7C", 0x00726E7C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E80", 0x00726E80, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E84", 0x00726E84, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E88", 0x00726E88, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E8C", 0x00726E8C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E90", 0x00726E90, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E94", 0x00726E94, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.r6E98", 0x00726E98, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("483270.c140", 0x005960CF, [0x430C0000, 0x430C0000, 0x430C0000, 0x430C0000, 0x430C0000, 0x430C0000, 0x430C0000]),
    crate::obs_row!("483270.c5", 0x005960D3, [0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000]),
    crate::obs_row!("483270.cm5", 0x005960D7, [0xC0A00000, 0xC0A00000, 0xC0A00000, 0xC0A00000, 0xC0A00000, 0xC0A00000, 0xC0A00000]),
    crate::obs_row!("483270.cm16", 0x005960DB, [0xC1800000, 0xC1800000, 0xC1800000, 0xC1800000, 0xC1800000, 0xC1800000, 0xC1800000]),
    crate::obs_row!("483270.c15", 0x005960DF, [0x41700000, 0x41700000, 0x41700000, 0x41700000, 0x41700000, 0x41700000, 0x41700000]),
    crate::obs_row!("483270.cm15", 0x005960E3, [0xC1700000, 0xC1700000, 0xC1700000, 0xC1700000, 0xC1700000, 0xC1700000, 0xC1700000]),
    crate::obs_row!("483270.cm1", 0x005960E7, [0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000]),
    crate::obs_row!("483270.c10", 0x005960EB, [0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000]),
    crate::obs_row!("483270.cm6", 0x005960EF, [0xC0C00000, 0xC0C00000, 0xC0C00000, 0xC0C00000, 0xC0C00000, 0xC0C00000, 0xC0C00000]),
    crate::obs_row!("541D50.c0", 0x00541D50, [0x57565153, 0x57565153, 0x57565153, 0x57565153, 0x57565153, 0x57565153, 0x57565153]),
    crate::obs_row!("541D50.a84", 0x008B0F84, [0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF]),
    crate::obs_row!("541D50.a88", 0x008B0F88, [0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF]),
    crate::obs_row!("541D50.b94", 0x008B1B94, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("541D50.pde", 0x005C37DE, [0x00023F80, 0x00023F80, 0x00023F80, 0x00023F80, 0x00023F80, 0x00023F80, 0x00023F80]),
    crate::obs_row!("541D50.fa0", 0x008B0FA0, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001, 0x00000000]),
    crate::obs_row!("541D50.f80", 0x008B0F80, [0x00000085, 0x0000008B, 0x00000088, 0x0000008C, 0x00000097, 0x00000000, 0x00000046]),
    crate::obs_row!("541D50.f7c", 0x008B0F7C, [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000]),
    crate::obs_row!("541D50.fa4", 0x008B0FA4, [0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000000, 0x00000000]),
    crate::obs_row!("541D50.e4", 0x005C37E4, [0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004]),
    crate::obs_row!("541D50.c0g", 0x008287C0, [0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008]),
    crate::obs_row!("541D50.f0", 0x005C37F0, [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001]),
    crate::obs_row!("541D50.c38", 0x005C3638, [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001]),
    crate::obs_row!("541D50.c3c", 0x005C363C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("541D50.c58", 0x005C3658, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("541D50.c60", 0x005C3660, [0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003]),
    crate::obs_row!("541D50.fc0", 0x008B0FC0, [0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000000, 0x00000000]),
    crate::obs_row!("541D50.fb6", 0x008B0FB6, [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001]),
    crate::obs_row!("541D50.fa8", 0x008B0FA8, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001, 0x00000000]),
    crate::obs_row!("541D50.fbc", 0x008B0FBC, [0x00000000, 0x00000000, 0x00000019, 0x00000019, 0x00000019, 0x00000003, 0x00000019]),
    crate::obs_row!("541D50.cell10", 0x008B103C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001, 0x00000000]),
    crate::obs_row!("541D50.cell20", 0x008B10CC, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("541D50.fc10", 0x008B1050, [0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000000, 0x00000000]),
    crate::obs_row!("541D50.fc20", 0x008B10E0, [0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.c0", 0x004C5A30, [0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153]),
    crate::obs_row!("4C5A30.d10", 0x007C4D10, [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001]),
    crate::obs_row!("4C5A30.ce4", 0x007C4CE4, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.w46ca", 0x005B46CA, [0x02100210, 0x02100210, 0x02100210, 0x02100210, 0x02100210, 0x02100210, 0x02100210]),
    crate::obs_row!("4C5A30.d20", 0x007C4D20, [0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002]),
    crate::obs_row!("4C5A30.d18", 0x007C4D18, [0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003]),
    crate::obs_row!("4C5A30.d1c", 0x007C4D1C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.d14", 0x007C4D14, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.d24", 0x007C4D24, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.cc8", 0x007C4CC8, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.cc0", 0x007C4CC0, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.cc4", 0x007C4CC4, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.cd4", 0x007C4CD4, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.cd8", 0x007C4CD8, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.bec", 0x007C4BEC, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.ca0", 0x007C4CA0, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.ca4", 0x007C4CA4, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.b40", 0x007C4B40, [0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A]),
    crate::obs_row!("4C5A30.b94", 0x007C4B94, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.x26566", 0x00826566, [0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000]),
    crate::obs_row!("4C5A30.d04", 0x007C4D04, [0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002]),
    crate::obs_row!("4C5A30.cec", 0x007C4CEC, [0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002]),
    crate::obs_row!("4C5A30.d44", 0x007C4D44, [0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008]),
    crate::obs_row!("4C5A30.d48", 0x007C4D48, [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001]),
    crate::obs_row!("4C5A30.d4c", 0x007C4D4C, [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001]),
    crate::obs_row!("4C5A30.d50", 0x007C4D50, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.d54", 0x007C4D54, [0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007]),
    crate::obs_row!("4C5A30.d58", 0x007C4D58, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.d5c", 0x007C4D5C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.d80", 0x007C4D80, [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001]),
    crate::obs_row!("4C5A30.ca8", 0x007C4CA8, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.cac", 0x007C4CAC, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.cb0", 0x007C4CB0, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.cb1", 0x007C4CB1, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.cb2", 0x007C4CB2, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.cb3", 0x007C4CB3, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4C5A30.e5d6c", 0x00825D6C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("588438.c0", 0x00588438, [0xEC835756, 0xEC835756, 0xEC835756, 0xEC835756, 0xEC835756, 0xEC835756, 0xEC835756]),
    crate::obs_row!("588438.imm", 0x00588BEB, [0x4B400000, 0x4B400000, 0x4B400000, 0x4B400000, 0x4B400000, 0x4B400000, 0x4B400000]),
    crate::obs_row!("4FEB60.c0", 0x004FEB60, [0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153]),
    crate::obs_row!("4FEB60.bec", 0x007C4BEC, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4FEB60.bf4", 0x007C4BF4, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4FEB60.fEC", 0x0059BBEC, [0x3F7AE148, 0x3F7AE148, 0x3F7AE148, 0x3F7AE148, 0x3F7AE148, 0x3F7AE148, 0x3F7AE148]),
    crate::obs_row!("4FEB60.fF0", 0x0059BBF0, [0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000]),
    crate::obs_row!("4FEB60.fF4", 0x0059BBF4, [0x42700000, 0x42700000, 0x42700000, 0x42700000, 0x42700000, 0x42700000, 0x42700000]),
    crate::obs_row!("4FEB60.fF8", 0x0059BBF8, [0x3B808081, 0x3B808081, 0x3B808081, 0x3B808081, 0x3B808081, 0x3B808081, 0x3B808081]),
    crate::obs_row!("4FEB60.fFC", 0x0059BBFC, [0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000]),
    crate::obs_row!("4FEB60.gB58", 0x00853B58, [0x00000001, 0x00000000, 0x00000000, 0x00000001, 0x00000001, 0x00000000, 0x00000000]),
    crate::obs_row!("4FEB60.gB64", 0x00853B64, [0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000000, 0x00000200]),
    crate::obs_row!("4FEB60.gB5C", 0x00853B5C, [0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6]),
    crate::obs_row!("4FEB60.d84", 0x007C4D84, [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001]),
    crate::obs_row!("4FEB60.d24", 0x007C4D24, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4FEB60.c000", 0x004FEB8A, [0x0000C000, 0x0000C000, 0x0000C000, 0x0000C000, 0x0000C000, 0x0000C000, 0x0000C000]),
    crate::obs_row!("4FEB60.c3FFF", 0x004FEB93, [0x00003FFF, 0x00003FFF, 0x00003FFF, 0x00003FFF, 0x00003FFF, 0x00003FFF, 0x00003FFF]),
    crate::obs_row!("433EA0.c0", 0x00433EA0, [0x89555756, 0x89555756, 0x89555756, 0x89555756, 0x89555756, 0x89555756, 0x89555756]),
    crate::obs_row!("433EA0.g3d4c", 0x007C3D4C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("433EA0.g87c8", 0x008287C8, [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001]),
    crate::obs_row!("433EA0.pFD8", 0x00828FD8, [0x053DDCA0, 0x02A4FD40, 0x02ACCE80, 0x02A6D940, 0x02A4DEE0, 0x02A11A20, 0x029B3620]),
    crate::obs_row!("433EA0.pFD0", 0x00828FD0, [0x053A1A10, 0x02A11A10, 0x02AC1A10, 0x02A31A10, 0x02A11A10, 0x02A11A10, 0x02991A10]),
    crate::obs_row!("433EA0.pFD4", 0x00828FD4, [0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C]),
    crate::obs_row!("433EA0.p655b94", 0x00655B94, [0x00655A54, 0x00655A54, 0x00655AA4, 0x00655A54, 0x00655A54, 0x00000000, 0x00655A54]),
    crate::obs_row!("433EA0.f44", 0x00655A80, [0x43FA0000, 0x43FA0000, 0x43FA0000, 0x43FA0000, 0x43FA0000, 0x00000000, 0x43FA0000]),
    crate::obs_row!("433EA0.f40", 0x00655A7C, [0xC0A00000, 0xC0A00000, 0xC0A00000, 0xC0A00000, 0xC0A00000, 0x00000000, 0xC0A00000]),
    crate::obs_row!("433EA0.g86370", 0x00686370, [0x00000000, 0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("433EA0.b64f9d8", 0x0064F9D8, [0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000000, 0x00000004]),
    crate::obs_row!("433EA0.g64f1b4", 0x0064F1B4, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("433EA0.m5e05b4", 0x005E05B4, [0x00000023, 0x00000023, 0x00000023, 0x00000023, 0x00000023, 0x00000000, 0x00000023]),
    crate::obs_row!("433EA0.m5e05b8", 0x005E05B8, [0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000000, 0x00000004]),
    crate::obs_row!("433EA0.m5e05c4", 0x005E05C4, [0x00000065, 0x00000065, 0x00000065, 0x00000065, 0x00000065, 0x00000000, 0x00000065]),
    crate::obs_row!("433EA0.m5e05c8", 0x005E05C8, [0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000000, 0x00000008]),
    crate::obs_row!("433EA0.m5e05cc", 0x005E05CC, [0x00000018, 0x00000018, 0x00000018, 0x00000018, 0x00000018, 0x00000000, 0x00000018]),
    crate::obs_row!("433EA0.m5e05d0", 0x005E05D0, [0x0000002F, 0x0000002F, 0x0000002F, 0x0000002F, 0x0000002F, 0x00000000, 0x0000002F]),
    crate::obs_row!("4BB410.c0", 0x004BB410, [0x57565153, 0x57565153, 0x57565153, 0x57565153, 0x57565153, 0x57565153, 0x57565153]),
    crate::obs_row!("4BB410.g25d6c", 0x00825D6C, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4BB410.t945c", 0x005B945C, [0x00598A4A, 0x00598A4A, 0x00598A4A, 0x00598A4A, 0x00598A4A, 0x00598A4A, 0x00598A4A]),
    crate::obs_row!("4BB410.t9460", 0x005B9460, [0x00050005, 0x00050005, 0x00050005, 0x00050005, 0x00050005, 0x00050005, 0x00050005]),
    crate::obs_row!("4BB410.t9464", 0x005B9464, [0x00050007, 0x00050007, 0x00050007, 0x00050007, 0x00050007, 0x00050007, 0x00050007]),
    crate::obs_row!("4BB410.t9468", 0x005B9468, [0x00050005, 0x00050005, 0x00050005, 0x00050005, 0x00050005, 0x00050005, 0x00050005]),
    crate::obs_row!("4BB410.t946c", 0x005B946C, [0x000D0018, 0x000D0018, 0x000D0018, 0x000D0018, 0x000D0018, 0x000D0018, 0x000D0018]),
    crate::obs_row!("4BB410.t9470", 0x005B9470, [0x00020000, 0x00020000, 0x00020000, 0x00020000, 0x00020000, 0x00020000, 0x00020000]),
    crate::obs_row!("4BB410.t9474", 0x005B9474, [0x3E200000, 0x3E200000, 0x3E200000, 0x3E200000, 0x3E200000, 0x3E200000, 0x3E200000]),
    crate::obs_row!("4BB410.t9478", 0x005B9478, [0x3F120000, 0x3F120000, 0x3F120000, 0x3F120000, 0x3F120000, 0x3F120000, 0x3F120000]),
    crate::obs_row!("4BB410.t947c", 0x005B947C, [0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000]),
    crate::obs_row!("4BB410.t9680", 0x005B9680, [0x005B94B8, 0x005B94B8, 0x005B94B8, 0x005B94B8, 0x005B94B8, 0x005B94B8, 0x005B94B8]),
    crate::obs_row!("4BB410.t9688", 0x005B9688, [0x005B946C, 0x005B946C, 0x005B946C, 0x005B946C, 0x005B946C, 0x005B946C, 0x005B946C]),
    crate::obs_row!("4BB410.t968c", 0x005B968C, [0x005B9504, 0x005B9504, 0x005B9504, 0x005B9504, 0x005B9504, 0x005B9504, 0x005B9504]),
    crate::obs_row!("4BB410.t9690", 0x005B9690, [0x005B9550, 0x005B9550, 0x005B9550, 0x005B9550, 0x005B9550, 0x005B9550, 0x005B9550]),
    crate::obs_row!("4BB410.t741c30", 0x00741C30, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4BB410.g7cb094", 0x007CB094, [0x000010DC, 0x000010DC, 0x000010DC, 0x000010DC, 0x000010DC, 0x00000000, 0x000010DC]),
    crate::obs_row!("4BB410.f8aab", 0x00598AAB, [0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000]),
    crate::obs_row!("4BB410.f8ab3", 0x00598AB3, [0x3BA3D70A, 0x3BA3D70A, 0x3BA3D70A, 0x3BA3D70A, 0x3BA3D70A, 0x3BA3D70A, 0x3BA3D70A]),
    crate::obs_row!("4BB410.f8aaf", 0x00598AAF, [0xBBA3D70A, 0xBBA3D70A, 0xBBA3D70A, 0xBBA3D70A, 0xBBA3D70A, 0xBBA3D70A, 0xBBA3D70A]),
    crate::obs_row!("4BB410.c4b9060", 0x004B9060, [0xE5895551, 0xE5895551, 0xE5895551, 0xE5895551, 0xE5895551, 0xE5895551, 0xE5895551]),
    crate::obs_row!("4BB410.bec", 0x007C4BEC, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4BB410.d24", 0x007C4D24, [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000]),
    crate::obs_row!("4BB410.c98900010", 0x004BB841, [0x98900010, 0x98900010, 0x98900010, 0x98900010, 0x98900010, 0x98900010, 0x98900010]),
    crate::obs_row!("4BB410.c98186a02", 0x004BB8F5, [0x98186A02, 0x98186A02, 0x98186A02, 0x98186A02, 0x98186A02, 0x98186A02, 0x98186A02]),
];

pub fn r635lh_obs(label: &str) -> [u32; 7] {
    for o in &R635LH_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label {label}");
}

// ---------------------------------------------------------------------------
// sub_4991A0: menu/HUD query dispatch
// ---------------------------------------------------------------------------

pub const R635LH_4991A0_ROWS: [u32; 3] = [3, 5, 5];
pub const R635LH_4991A0_HOT: u32 = 0xFF00_4A96;
pub const R635LH_4991A0_GOLD: u32 = 0xFF1A_7C6B;
pub const R635LH_4991A0_GREY: u32 = 0xFF34_F9D5;
pub const R635LH_4991A0_DIM: u32 = 0xFF80_0000;
pub const R635LH_4991A0_WHITE: u32 = 0xFFFF_FFFF;

pub fn r635lh_4991a0_scalar(case_idx: u32, a2: u32, g741404: u32) -> Option<u32> {
    match case_idx {
        1 => Some(if a2 == 0 {
            180
        } else if a2 <= 2 {
            110
        } else {
            0
        }),
        2 => Some(4),
        3 => Some(3),
        4 => Some(30),
        8 => Some(g741404),
        9 => Some(u32::from(g741404 >= 2)),
        _ => None,
    }
}

/// Capstone cross-check of the register arguments Hex-Rays dropped on case 7.
pub fn r635lh_4991a0_case7(a2: u32) -> Option<(u32, u32)> {
    match a2 {
        0 => Some((8, 0)),
        1 => Some((3, 1)),
        2 => Some((4, 1)),
        _ => None,
    }
}

pub fn r635lh_4991a0_case5_color(packed: u32) -> u32 {
    if packed & 0x0002_0000 != 0 {
        R635LH_4991A0_HOT
    } else {
        R635LH_4991A0_GREY
    }
}

pub fn r635lh_4991a0_row_color(packed: u32, unavailable: bool, selected: bool) -> u32 {
    if selected {
        R635LH_4991A0_WHITE
    } else if packed & 0x0002_0000 != 0 {
        R635LH_4991A0_HOT
    } else if unavailable {
        R635LH_4991A0_DIM
    } else {
        R635LH_4991A0_GOLD
    }
}

// ---------------------------------------------------------------------------
// sub_51FC50: standings row pair colours and completion flags
// ---------------------------------------------------------------------------

pub const R635LH_51FC50_FRAME: u32 = 0xFF00_FFFF;
pub const R635LH_51FC50_DIM: u32 = 0xFFAA_AAAA;
pub const R635LH_51FC50_HOT: u32 = 0xFFAA_0000;
pub const R635LH_51FC50_WHITE: u32 = 0xFFFF_FFFF;
pub const R635LH_51FC50_MUTED: u32 = 0xFFFF_FF00;

pub fn r635lh_51fc50_entry_color(flags_504: u32) -> u32 {
    if flags_504 & 4 != 0 {
        R635LH_51FC50_MUTED
    } else {
        R635LH_51FC50_WHITE
    }
}

pub fn r635lh_51fc50_pair(kind: u32, mode_7c4ca0: u32) -> [u32; 2] {
    match kind {
        1 => [R635LH_51FC50_DIM, R635LH_51FC50_HOT],
        2 => [R635LH_51FC50_HOT, R635LH_51FC50_DIM],
        3 => [R635LH_51FC50_WHITE, R635LH_51FC50_WHITE],
        4 if mode_7c4ca0 == 1 => [R635LH_51FC50_HOT, R635LH_51FC50_DIM],
        4 | 6 => [R635LH_51FC50_HOT, R635LH_51FC50_WHITE],
        _ => [0, 0],
    }
}

pub fn r635lh_51fc50_final(any_type1: bool, done_flag: bool) -> [u32; 2] {
    if any_type1 {
        [R635LH_51FC50_DIM, R635LH_51FC50_HOT]
    } else if done_flag {
        [R635LH_51FC50_HOT, R635LH_51FC50_WHITE]
    } else {
        [R635LH_51FC50_HOT, R635LH_51FC50_DIM]
    }
}

pub fn r635lh_51fc50_done(race_state_74140c: u32, mode_7c4ca0: u32, finished_rows: u32) -> bool {
    race_state_74140c == 3 || (mode_7c4ca0 != 1 && finished_rows == 0)
}

// ---------------------------------------------------------------------------
// sub_4BEB60: scroll list panel
// ---------------------------------------------------------------------------

pub const R635LH_4BEB60_COLORS: [u32; 4] = [0x7F00_0000, 0xFF00_0000, 0xFF00_AAAA, 0xFF00_00AA];

pub fn r635lh_4beb60_scroll_step(state: u16, pos: i32, floor: i32) -> (u16, i32) {
    let mut s = state;
    let mut p = pos;
    if s == 2 {
        p += 20;
        if p >= 680 {
            s = 3;
            p = 680;
        }
    }
    if s == 1 {
        p -= 20;
        if p <= floor {
            s = 0;
            p = floor;
        }
    }
    (s, p)
}

pub fn r635lh_4beb60_visible(limit: i32, avail: i32) -> i32 {
    limit.min(avail)
}

pub fn r635lh_4beb60_pitch(visible: i32, row_h: i32) -> i32 {
    (visible + 1) * row_h
}

pub fn r635lh_4beb60_flags(selected: bool, game_gate: bool, secondary: bool) -> u16 {
    let mut f = 0u16;
    if selected {
        f |= 1;
    }
    if game_gate {
        f |= 2;
    }
    if secondary {
        f |= 4;
    }
    f
}

// ---------------------------------------------------------------------------
// sub_483270: scrolling text panel
// ---------------------------------------------------------------------------

pub const R635LH_483270_GOLD: [f32; 9] = [140.0, 5.0, -5.0, -16.0, 15.0, -15.0, -1.0, 10.0, -6.0];
pub const R635LH_483270_SHADE: [u32; 3] = [0xC012_0B37, 0xC015_113C, 0xC00F_0532];
pub const R635LH_483270_SCROLL: [u32; 2] = [0xFF08_51C5, 0xFF0A_1A5A];
pub const R635LH_483270_SELECTED_BG: u32 = 0x8008_51C5;

pub fn r635lh_483270_hover(
    in_x: bool,
    row: i32,
    row_count: i32,
    base: i32,
    top: i32,
    accumulator: u32,
    threshold: u32,
) -> (i32, u32) {
    if !in_x {
        return (top, accumulator);
    }
    let mut new_top = top;
    let mut new_acc = accumulator;
    let v29 = accumulator.wrapping_add(32);
    if row >= 0 {
        if row < row_count {
            new_top = base + row;
        } else if v29 < threshold {
            new_acc = threshold;
            new_top = top + 1;
        }
    } else if v29 < threshold {
        new_acc = threshold;
        new_top = top - 1;
    }
    (new_top, new_acc)
}

pub fn r635lh_483270_text_color(index: u32, top: u32, palette_hi: u32) -> u32 {
    if index == top {
        0xFFFF_FFFF
    } else {
        (palette_hi << 24) | 0x001A_7C6B
    }
}

// ---------------------------------------------------------------------------
// sub_541D50: 4x4 tile grid update
// ---------------------------------------------------------------------------

pub const R635LH_541D50_BLOCKED_ALPHA: u32 = 125;
pub const R635LH_541D50_LIFE: u32 = 24;

pub fn r635lh_541d50_alpha(blocked: bool, normal: u32) -> u32 {
    if blocked {
        R635LH_541D50_BLOCKED_ALPHA
    } else {
        normal
    }
}

pub fn r635lh_541d50_rgba(alpha: u32) -> u32 {
    (alpha << 24) | 0x00FF_FFFF
}

pub fn r635lh_541d50_cell(col: usize, row: usize) -> usize {
    36 * col + 9 * row
}

pub fn r635lh_541d50_pos(col: usize, row: usize) -> (i32, i32) {
    (96 * col as i32 + 249, 90 * row as i32 + 60)
}

pub fn r635lh_541d50_phase(counter: u32) -> (bool, bool) {
    (counter / 130 == 1, counter / 300 == 1)
}

pub fn r635lh_541d50_try_clear(counter: &mut u32) -> bool {
    *counter += 1;
    if *counter > 5 {
        *counter = 0;
        true
    } else {
        false
    }
}

pub fn r635lh_541d50_life_over(count: &mut u32) -> bool {
    *count += 1;
    *count > R635LH_541D50_LIFE
}

// ---------------------------------------------------------------------------
// sub_4C5A30: result row list
// ---------------------------------------------------------------------------

/// [d54, d58, d5c] indexed by `(ok as usize) << 1 | (ca4 == 1) as usize`; ca0 is ca4.
pub const R635LH_4C5A30_CASE0: [[u32; 3]; 4] = [[1, 5, 2], [0, 5, 3], [2, 4, 2], [1, 4, 3]];
pub const R635LH_4C5A30_CASE1: [[u32; 4]; 3] = [[0, 5, 1, 6], [2, 0, 2, 4], [0, 0, 4, 5]];

pub fn r635lh_4c5a30_flag(word: u16) -> u32 {
    if word == 530 {
        2
    } else {
        1
    }
}

pub fn r635lh_4c5a30_case0(ok: bool, ca4: u32) -> [u32; 4] {
    let r = R635LH_4C5A30_CASE0[((ok as usize) << 1) | (ca4 == 1) as usize];
    [r[0], r[1], r[2], ca4]
}

pub fn r635lh_4c5a30_case1(d4c: u32, d50: u32) -> [u32; 4] {
    if d4c == 2 {
        R635LH_4C5A30_CASE1[0]
    } else if d50 == 2 {
        R635LH_4C5A30_CASE1[1]
    } else {
        R635LH_4C5A30_CASE1[2]
    }
}

/// Returns `(cac, ca8, result, [cb0, cb1, cb2, cb3])`.
pub fn r635lh_4c5a30_complete(ca0: u32, cec: u32, d4c: u32, d54: u32) -> (u32, u32, u32, [u8; 4]) {
    match ca0 {
        0 => {
            let x = cec + 1;
            (x, x * (d4c + d54), x, [1, 1, 1, 0])
        }
        1 => (1, 999, 1, [0, 1, 0, 1]),
        2 => (999, 999, 1, [0, 0, 1, 1]),
        _ => {
            let x = cec + 1;
            (x, 999, x, [0, 1, 1, 0])
        }
    }
}

pub fn r635lh_4c5a30_alt_row(d4c: u32, d04: u32, overlay_825d6c: bool, j: u32) -> bool {
    if overlay_825d6c {
        true
    } else {
        let v15 = d4c != 1 || (d04 != 3 && d04 != 4);
        v15 && j % 3 == 2
    }
}

// ---------------------------------------------------------------------------
// sub_588438: 12-tap recursive filter
// ---------------------------------------------------------------------------

pub const R635LH_588438_BIAS: f32 = 12582912.0;

pub fn r635lh_588438_bias(a3: u32) -> f32 {
    if a3 != 0 {
        R635LH_588438_BIAS
    } else {
        0.0
    }
}

/// One record step. The ring is the 12 floats a1[81..93]; `t` is the record index.
pub fn r635lh_588438_step(
    coefs: &[f32; 12],
    ring: &mut [f32; 12],
    t: u32,
    old: f32,
    bias: f32,
) -> f32 {
    let slot = 11 - (t % 12) as usize;
    let k0 = (slot + 1) % 12;
    let mut acc = coefs[0] * ring[k0] + old;
    for i in 1..12 {
        acc += coefs[i] * ring[(k0 + i) % 12];
    }
    ring[slot] = acc;
    acc + bias
}

// ---------------------------------------------------------------------------
// sub_4FEB60: car input/steer state
// ---------------------------------------------------------------------------

pub const R635LH_4FEB60_DECAY: f32 = f32::from_bits(0x3F7A_E148); // 0.98
pub const R635LH_4FEB60_UNIT8: f32 = f32::from_bits(0x3B80_8081); // 1/255
pub const R635LH_4FEB60_HALF128: f32 = f32::from_bits(0x3C00_0000); // 1/128

pub fn r635lh_4feb60_budget(flag_7c4bec: u32, slot488_nonzero: bool) -> u32 {
    if flag_7c4bec == 1 {
        if slot488_nonzero {
            49152
        } else {
            0x3FFF
        }
    } else {
        0
    }
}

pub fn r635lh_4feb60_step(g: f32) -> u32 {
    if g > 1.0 {
        ((((g - 1.0) * 60.0).round()) as i32 + 16) as u32
    } else {
        16
    }
}

/// Byte 1104 follows byte 1100: down moves use `down_step` (v57), up moves use 16.
pub fn r635lh_4feb60_approach(cur: u8, target: u8, down_step: u32) -> u8 {
    let c = cur as i32;
    let t = target as i32;
    if c > t {
        (c - down_step.min((c - t) as u32) as i32) as u8
    } else {
        (c + 16u32.min((t - c) as u32) as i32) as u8
    }
}

/// a1[1124] slews to a1[1120]; branch test is the decompiled `(t<0||c>=0)&&(t>0||c<=0)`.
pub fn r635lh_4feb60_slew(target: i32, cur: i32, step_same: i32, step_flip: i32) -> i32 {
    let same = (target < 0 || cur >= 0) && (target > 0 || cur <= 0);
    if same {
        if target >= cur {
            cur + (target - cur).min(step_same)
        } else {
            cur - (cur - target).min(step_same)
        }
    } else if cur > 0 {
        cur - cur.min(step_flip)
    } else {
        cur + (-cur).min(step_flip)
    }
}

pub fn r635lh_4feb60_ratio(byte: u8) -> f32 {
    let v = byte as f32 * R635LH_4FEB60_UNIT8;
    if v < 1.0 {
        v
    } else {
        1.0
    }
}

pub fn r635lh_4feb60_scaled_abs(v: i32) -> f32 {
    ((v + 1) as f32).abs() * R635LH_4FEB60_HALF128
}

// ---------------------------------------------------------------------------
// sub_433EA0: quad batcher
// ---------------------------------------------------------------------------

pub const R635LH_433EA0_QUAD: [usize; 4] = [1, 0, 3, 2];
pub const R635LH_433EA0_NODE: u32 = 192;

pub fn r635lh_433ea0_corner(base: u32, corner: usize) -> u32 {
    base + 28 * R635LH_433EA0_QUAD[corner] as u32
}

pub fn r635lh_433ea0_depth_ok(z: f32, threshold: f32) -> bool {
    z <= threshold
}

pub fn r635lh_433ea0_merge(src: [u8; 3], dst: [u8; 3]) -> [u8; 3] {
    [src[0].max(dst[0]), src[1].max(dst[1]), src[2].max(dst[2])]
}

pub fn r635lh_433ea0_cross_less(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    (a[1] - b[1]) * (c[0] - b[0]) < (c[1] - b[1]) * (a[0] - b[0])
}

pub fn r635lh_433ea0_cull_eq(flag_686370: i32, cross: bool) -> bool {
    flag_686370 == i32::from(cross)
}

pub fn r635lh_433ea0_gate_depth(depth: [u8; 4]) -> bool {
    (depth[0] & depth[1] & depth[2] & depth[3]) == 0
}

pub fn r635lh_433ea0_gate_clip(v: [u32; 4]) -> bool {
    let and = v[0] & v[1] & v[2] & v[3];
    let or = v[0] | v[1] | v[2] | v[3];
    and == 0 && (or & 0x20) == 0
}

pub fn r635lh_433ea0_align_up(p: u32) -> u32 {
    (p + 31) & !31
}

// ---------------------------------------------------------------------------
// sub_4BB410: race info panel
// ---------------------------------------------------------------------------

pub const R635LH_4BB410_STROKE: [u32; 2] = [0x9890_0010, 0x9818_6A02];
pub const R635LH_4BB410_FAINT: u32 = 0xFF34_F9D5;

pub fn r635lh_4bb410_flag(a2: u32) -> u32 {
    if a2 != 0 {
        0xFFFF_FFFF
    } else {
        R635LH_4BB410_FAINT
    }
}

pub fn r635lh_4bb410_pct(x: f32) -> i32 {
    (x * 100.0).round() as i32
}

pub fn r635lh_4bb410_line(x: f32, y: f32) -> String {
    format!(
        "({:02}%, {:02}%)",
        r635lh_4bb410_pct(y),
        r635lh_4bb410_pct(x)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r635lh_obs(label)
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "{a} != {b}");
    }

    #[test]
    fn r635lh_table_well_formed() {
        assert_eq!(R635LH_DUMPS.len(), 7);
        assert_eq!(R635LH_FUNCS.len(), 10);
        assert_eq!(R635LH_OBS.len(), 195);
        let mut names = std::collections::BTreeSet::new();
        let mut labels = std::collections::BTreeSet::new();
        let mut total = 0u32;
        for f in &R635LH_FUNCS {
            assert!(names.insert(f.name), "duplicate {}", f.name);
            assert!(!f.semantic.is_empty() && !f.test.is_empty());
            assert_eq!(f.sha256.len(), 64);
            let prefix = &f.name[4..];
            assert!(
                R635LH_OBS.iter().any(|o| o.label.starts_with(prefix)),
                "no observation for {}",
                f.name
            );
            total += f.size as u32;
        }
        for o in &R635LH_OBS {
            assert!(labels.insert(o.label), "duplicate {}", o.label);
        }
        assert_eq!(total, 19710);
        assert_eq!(obs("4991A0.t0"), [3; 7]);
        assert_eq!(obs("4991A0.t1"), [5; 7]);
        assert_eq!(obs("4991A0.t2"), [5; 7]);
        assert_eq!(obs("4991A0.g7C4D04"), [2; 7]);
    }

    #[test]
    fn r635lh_4991a0_dispatch() {
        assert_eq!(R635LH_4991A0_ROWS, [3, 5, 5]);
        assert_eq!(r635lh_4991a0_scalar(1, 0, 0), Some(180));
        assert_eq!(r635lh_4991a0_scalar(1, 1, 0), Some(110));
        assert_eq!(r635lh_4991a0_scalar(1, 2, 0), Some(110));
        assert_eq!(r635lh_4991a0_scalar(1, 3, 0), Some(0));
        assert_eq!(r635lh_4991a0_scalar(2, 0, 0), Some(4));
        assert_eq!(r635lh_4991a0_scalar(3, 0, 0), Some(3));
        assert_eq!(r635lh_4991a0_scalar(4, 0, 0), Some(30));
        assert_eq!(r635lh_4991a0_scalar(5, 0, 0), None);
        assert_eq!(r635lh_4991a0_scalar(6, 0, 0), None);
        assert_eq!(r635lh_4991a0_scalar(7, 0, 0), None);
        assert_eq!(r635lh_4991a0_scalar(8, 0, 0), Some(0));
        assert_eq!(r635lh_4991a0_scalar(8, 0, 3), Some(3));
        assert_eq!(r635lh_4991a0_scalar(9, 0, 0), Some(0));
        assert_eq!(r635lh_4991a0_scalar(9, 0, 1), Some(0));
        assert_eq!(r635lh_4991a0_scalar(9, 0, 2), Some(1));
        assert_eq!(r635lh_4991a0_scalar(0, 0, 3), None);
        assert_eq!(r635lh_4991a0_case7(0), Some((8, 0)));
        assert_eq!(r635lh_4991a0_case7(1), Some((3, 1)));
        assert_eq!(r635lh_4991a0_case7(2), Some((4, 1)));
        assert_eq!(r635lh_4991a0_case7(3), None);
        assert_eq!(r635lh_4991a0_case5_color(0), R635LH_4991A0_GREY);
        assert_eq!(r635lh_4991a0_case5_color(0x0002_0000), R635LH_4991A0_HOT);
        assert_eq!(r635lh_4991a0_row_color(0, false, false), R635LH_4991A0_GOLD);
        assert_eq!(r635lh_4991a0_row_color(0, true, false), R635LH_4991A0_DIM);
        assert_eq!(r635lh_4991a0_row_color(0, false, true), R635LH_4991A0_WHITE);
        assert_eq!(
            r635lh_4991a0_row_color(0x0002_0000, true, false),
            R635LH_4991A0_HOT
        );

        assert_eq!(obs("4991A0.c4a96"), [0xFF00_4A96; 7]);
        assert_eq!(obs("4991A0.c34f9"), [0xFF34_F9D5; 7]);
        assert_eq!(obs("4991A0.c1a7c"), [0xFF1A_7C6B; 7]);
        assert_eq!(obs("4991A0.c800000"), [0xFF80_0000; 7]);
        assert_eq!(obs("4991A0.g7C4CA0"), [0; 7]);
        assert_eq!(obs("4991A0.g7C4CE4"), [0; 7]);
        assert_eq!(obs("4991A0.g5B9E18"), [5; 7]);
        assert_eq!(obs("4991A0.g5B9EC0"), [6; 7]);
        assert_eq!(obs("4991A0.g741404"), [0; 7]);
    }

    #[test]
    fn r635lh_51fc50_rows() {
        assert_eq!(obs("51FC50.c00ffff"), [0xFF00_FFFF; 7]);
        assert_eq!(obs("51FC50.caaaaaa"), [0xFFAA_AAAA; 7]);
        assert_eq!(obs("51FC50.caa0000"), [0xFFAA_0000; 7]);
        assert_eq!(obs("51FC50.cffff00"), [0xFFFF_FF00; 7]);
        assert_eq!(obs("51FC50.cntA"), [0; 7]);
        assert_eq!(obs("51FC50.cntB"), [0; 7]);
        assert_eq!(obs("51FC50.cntC"), [0; 7]);
        assert_eq!(obs("51FC50.ca0"), [0; 7]);
        assert_eq!(obs("51FC50.bec"), [0; 7]);
        assert_eq!(obs("51FC50.bf4"), [0; 7]);
        assert_eq!(obs("51FC50.ce4"), [0; 7]);

        assert_eq!(r635lh_51fc50_entry_color(0), R635LH_51FC50_WHITE);
        assert_eq!(r635lh_51fc50_entry_color(4), R635LH_51FC50_MUTED);
        assert_eq!(r635lh_51fc50_entry_color(0xFFFFFFFF), R635LH_51FC50_MUTED);

        assert_eq!(
            r635lh_51fc50_pair(1, 0),
            [R635LH_51FC50_DIM, R635LH_51FC50_HOT]
        );
        assert_eq!(
            r635lh_51fc50_pair(2, 0),
            [R635LH_51FC50_HOT, R635LH_51FC50_DIM]
        );
        assert_eq!(r635lh_51fc50_pair(3, 0), [R635LH_51FC50_WHITE; 2]);
        assert_eq!(
            r635lh_51fc50_pair(4, 0),
            [R635LH_51FC50_HOT, R635LH_51FC50_WHITE]
        );
        assert_eq!(
            r635lh_51fc50_pair(4, 1),
            [R635LH_51FC50_HOT, R635LH_51FC50_DIM]
        );
        assert_eq!(
            r635lh_51fc50_pair(6, 0),
            [R635LH_51FC50_HOT, R635LH_51FC50_WHITE]
        );
        assert_eq!(
            r635lh_51fc50_pair(6, 1),
            [R635LH_51FC50_HOT, R635LH_51FC50_WHITE]
        );
        assert_eq!(r635lh_51fc50_pair(0, 0), [0, 0]);
        assert_eq!(r635lh_51fc50_pair(7, 0), [0, 0]);

        assert_eq!(
            r635lh_51fc50_final(true, false),
            [R635LH_51FC50_DIM, R635LH_51FC50_HOT]
        );
        assert_eq!(
            r635lh_51fc50_final(false, true),
            [R635LH_51FC50_HOT, R635LH_51FC50_WHITE]
        );
        assert_eq!(
            r635lh_51fc50_final(false, false),
            [R635LH_51FC50_HOT, R635LH_51FC50_DIM]
        );

        assert!(r635lh_51fc50_done(3, 0, 1));
        assert!(r635lh_51fc50_done(0, 0, 0));
        assert!(!r635lh_51fc50_done(0, 1, 0));
        assert!(!r635lh_51fc50_done(0, 0, 1));
    }

    #[test]
    fn r635lh_4beb60_scroll() {
        assert_eq!(R635LH_4BEB60_COLORS[0], obs("4BEB60.c7f000000")[0]);
        assert_eq!(R635LH_4BEB60_COLORS[1], obs("4BEB60.cff000000")[0]);
        assert_eq!(R635LH_4BEB60_COLORS[2], obs("4BEB60.cff00aaaa")[0]);
        assert_eq!(R635LH_4BEB60_COLORS[3], obs("4BEB60.cff0000aa")[0]);
        assert_eq!(obs("4BEB60.c680"), [680; 7]);
        assert_eq!(obs("4BEB60.g3d4c"), [0; 7]);
        assert_eq!(obs("4BEB60.gca0"), [0; 7]);
        assert_eq!(
            obs("4BEB60.g6d54"),
            [0x0FE2, 0x0F78, 0x0F7A, 0x11AF, 0x11AF, 0x0918, 0x1650]
        );

        assert_eq!(r635lh_4beb60_scroll_step(2, 100, 10), (2, 120));
        assert_eq!(r635lh_4beb60_scroll_step(2, 660, 10), (3, 680));
        assert_eq!(r635lh_4beb60_scroll_step(2, 670, 10), (3, 680));
        assert_eq!(r635lh_4beb60_scroll_step(1, 31, 10), (1, 11));
        assert_eq!(r635lh_4beb60_scroll_step(1, 30, 10), (0, 10));
        assert_eq!(r635lh_4beb60_scroll_step(1, 20, 10), (0, 10));
        assert_eq!(r635lh_4beb60_scroll_step(1, 15, 10), (0, 10));
        assert_eq!(r635lh_4beb60_scroll_step(1, 10, 10), (0, 10));
        assert_eq!(r635lh_4beb60_scroll_step(0, 5, 3), (0, 5));
        assert_eq!(r635lh_4beb60_scroll_step(3, 5, 3), (3, 5));

        assert_eq!(r635lh_4beb60_visible(10, 4), 4);
        assert_eq!(r635lh_4beb60_visible(3, 5), 3);
        assert_eq!(r635lh_4beb60_pitch(4, 12), 60);
        assert_eq!(r635lh_4beb60_pitch(0, 14), 14);
        assert_eq!(r635lh_4beb60_flags(false, false, false), 0);
        assert_eq!(r635lh_4beb60_flags(true, false, false), 1);
        assert_eq!(r635lh_4beb60_flags(true, true, false), 3);
        assert_eq!(r635lh_4beb60_flags(true, true, true), 7);
    }

    #[test]
    fn r635lh_483270_panel() {
        let bits = [
            ("483270.c140", 0x430C_0000u32),
            ("483270.c5", 0x40A0_0000),
            ("483270.cm5", 0xC0A0_0000),
            ("483270.cm16", 0xC180_0000),
            ("483270.c15", 0x4170_0000),
            ("483270.cm15", 0xC170_0000),
            ("483270.cm1", 0xBF80_0000),
            ("483270.c10", 0x4120_0000),
            ("483270.cm6", 0xC0C0_0000),
        ];
        for (i, (label, value)) in bits.iter().enumerate() {
            assert_eq!(obs(label), [*value; 7], "{label}");
            assert_eq!(R635LH_483270_GOLD[i].to_bits(), *value, "{label}");
        }
        assert_eq!(obs("483270.r6C9C"), [0xFF; 7]);
        assert_eq!(obs("483270.r6BCC"), [0; 7]);
        assert_eq!(obs("483270.r6E9C"), [0; 7]);
        assert_eq!(
            obs("483270.r821B30"),
            [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38]
        );
        assert_eq!(
            obs("483270.r821B34"),
            [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67]
        );
        assert_eq!(R635LH_483270_SHADE, [0xC012_0B37, 0xC015_113C, 0xC00F_0532]);
        assert_eq!(R635LH_483270_SCROLL, [0xFF08_51C5, 0xFF0A_1A5A]);
        assert_eq!(R635LH_483270_SELECTED_BG, 0x8008_51C5);

        let threshold = 0xFE2u32;
        assert_eq!(
            r635lh_483270_hover(true, -1, 0, 0, 0, 0, threshold),
            (-1, threshold)
        );
        assert_eq!(
            r635lh_483270_hover(true, 0, 0, 0, 0, 0, threshold),
            (1, threshold)
        );
        assert_eq!(
            r635lh_483270_hover(true, 2, 5, 10, 0, 0, threshold),
            (12, 0)
        );
        assert_eq!(
            r635lh_483270_hover(true, 5, 5, 10, 0, 0, threshold),
            (1, threshold)
        );
        assert_eq!(
            r635lh_483270_hover(true, 2, 5, 10, 0, threshold - 32, threshold),
            (12, threshold - 32)
        );
        assert_eq!(
            r635lh_483270_hover(true, 5, 5, 10, 0, threshold - 32, threshold),
            (0, threshold - 32)
        );
        assert_eq!(
            r635lh_483270_hover(false, 2, 5, 10, 7, 9, threshold),
            (7, 9)
        );

        assert_eq!(r635lh_483270_text_color(0, 0, 0xFF), 0xFFFF_FFFF);
        assert_eq!(r635lh_483270_text_color(1, 0, 0xFF), 0xFF1A_7C6B);
        assert_eq!(r635lh_483270_text_color(1, 0, 0), 0x001A_7C6B);
    }

    #[test]
    fn r635lh_541d50_grid() {
        assert_eq!(obs("541D50.a84"), [0xFF; 7]);
        assert_eq!(obs("541D50.a88"), [0xFF; 7]);
        assert_eq!(obs("541D50.b94"), [0; 7]);
        assert_eq!(obs("541D50.pde"), [0x0002_3F80; 7]);
        assert_eq!(obs("541D50.pde")[0] >> 16, 2);
        assert_eq!(obs("541D50.e4"), [4; 7]);
        assert_eq!(obs("541D50.c0g"), [8; 7]);
        assert_eq!(obs("541D50.c0g")[0] & 1, 0);
        assert_eq!(obs("541D50.f0"), [1; 7]);
        assert_ne!(obs("541D50.f0")[0], 3);
        assert_ne!(obs("541D50.f0")[0], 7);
        assert_eq!(obs("541D50.fa0"), [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(obs("541D50.fa4"), [4, 4, 4, 4, 4, 0, 0]);

        assert_eq!(r635lh_541d50_alpha(true, 255), 125);
        assert_eq!(r635lh_541d50_alpha(false, obs("541D50.a88")[0]), 255);
        assert_eq!(r635lh_541d50_rgba(0xFF), 0xFFFF_FFFF);
        assert_eq!(r635lh_541d50_rgba(125), 0x7DFF_FFFF);

        assert_eq!(r635lh_541d50_cell(1, 0), 36);
        assert_eq!(r635lh_541d50_cell(2, 0), 72);
        assert_eq!(r635lh_541d50_cell(2, 1), 81);
        assert_eq!(r635lh_541d50_cell(3, 3), 135);
        assert_eq!(obs("541D50.cell10"), [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(obs("541D50.cell20"), [0; 7]);
        assert_eq!(obs("541D50.fc10"), [4, 4, 4, 4, 4, 0, 0]);
        assert_eq!(obs("541D50.fc20"), [4, 4, 4, 4, 4, 0, 0]);
        assert_eq!(r635lh_541d50_pos(0, 0), (249, 60));
        assert_eq!(r635lh_541d50_pos(1, 0), (345, 60));
        assert_eq!(r635lh_541d50_pos(0, 1), (249, 150));
        assert_eq!(r635lh_541d50_pos(3, 3), (537, 330));

        assert_eq!(r635lh_541d50_phase(129), (false, false));
        assert_eq!(r635lh_541d50_phase(130), (true, false));
        assert_eq!(r635lh_541d50_phase(260), (false, false));
        assert_eq!(r635lh_541d50_phase(300), (false, true));

        let mut counter = 0u32;
        for _ in 0..5 {
            assert!(!r635lh_541d50_try_clear(&mut counter));
        }
        assert_eq!(counter, 5);
        assert!(r635lh_541d50_try_clear(&mut counter));
        assert_eq!(counter, 0);

        let mut life = 0u32;
        for _ in 0..24 {
            assert!(!r635lh_541d50_life_over(&mut life));
        }
        assert!(r635lh_541d50_life_over(&mut life));
        assert_eq!(life, 25);
    }

    #[test]
    fn r635lh_4c5a30_rows() {
        assert_eq!(obs("4C5A30.w46ca")[0] & 0xFFFF, 0x0210);
        assert_eq!(r635lh_4c5a30_flag(0x0210), 1);
        assert_eq!(r635lh_4c5a30_flag(530), 2);
        assert_eq!(r635lh_4c5a30_flag(0x0211), 1);
        assert_eq!(obs("4C5A30.d10"), [1; 7]);
        assert_eq!(obs("4C5A30.d20"), [2; 7]);
        assert_eq!(obs("4C5A30.d18"), [3; 7]);
        assert_eq!(obs("4C5A30.d1c"), [0; 7]);
        assert_eq!(obs("4C5A30.d14"), [0; 7]);
        assert_eq!(obs("4C5A30.ca0"), [0; 7]);
        assert_eq!(obs("4C5A30.ca4"), [0; 7]);
        assert_eq!(obs("4C5A30.b40"), [10; 7]);
        assert_eq!(obs("4C5A30.b94"), [0; 7]);
        assert_eq!(obs("4C5A30.x26566"), [0x0001_0000; 7]);
        assert_eq!(obs("4C5A30.d04"), [2; 7]);
        assert_eq!(obs("4C5A30.cec"), [2; 7]);
        assert_eq!(obs("4C5A30.d44"), [8; 7]);
        assert_eq!(obs("4C5A30.d48"), [1; 7]);

        assert_eq!(r635lh_4c5a30_case0(false, 0), [1, 5, 2, 0]);
        assert_eq!(r635lh_4c5a30_case0(false, 1), [0, 5, 3, 1]);
        assert_eq!(r635lh_4c5a30_case0(true, 0), [2, 4, 2, 0]);
        assert_eq!(r635lh_4c5a30_case0(true, 1), [1, 4, 3, 1]);
        assert_eq!(r635lh_4c5a30_case0(true, 2), [2, 4, 2, 2]);
        assert_eq!(r635lh_4c5a30_case1(2, 0), [0, 5, 1, 6]);
        assert_eq!(r635lh_4c5a30_case1(0, 2), [2, 0, 2, 4]);
        assert_eq!(r635lh_4c5a30_case1(1, 1), [0, 0, 4, 5]);
        assert_eq!(r635lh_4c5a30_case1(1, 0), [0, 0, 4, 5]);

        let cec = obs("4C5A30.cec")[0];
        let d4c = obs("4C5A30.d4c")[0];
        let d54 = obs("4C5A30.d54")[0];
        assert_eq!((d4c, d54), (1, 7));
        assert_eq!(
            r635lh_4c5a30_complete(0, cec, d4c, d54),
            (3, 24, 3, [1, 1, 1, 0])
        );
        assert_eq!(
            r635lh_4c5a30_complete(1, cec, d4c, d54),
            (1, 999, 1, [0, 1, 0, 1])
        );
        assert_eq!(
            r635lh_4c5a30_complete(2, cec, d4c, d54),
            (999, 999, 1, [0, 0, 1, 1])
        );
        assert_eq!(
            r635lh_4c5a30_complete(3, cec, d4c, d54),
            (3, 999, 3, [0, 1, 1, 0])
        );

        assert!(!r635lh_4c5a30_alt_row(1, 2, false, 0));
        assert!(r635lh_4c5a30_alt_row(1, 2, false, 2));
        assert!(!r635lh_4c5a30_alt_row(1, 3, false, 1));
        assert!(!r635lh_4c5a30_alt_row(1, 3, false, 0));
        assert!(!r635lh_4c5a30_alt_row(1, 3, false, 2));
        assert!(r635lh_4c5a30_alt_row(2, 3, false, 2));
        assert!(r635lh_4c5a30_alt_row(1, 2, true, 0));
        assert!(r635lh_4c5a30_alt_row(1, 3, true, 0));
        assert!(!r635lh_4c5a30_alt_row(1, 3, false, 5));
    }

    #[test]
    fn r635lh_588438_taps() {
        assert_eq!(obs("588438.imm"), [0x4B40_0000; 7]);
        assert_eq!(obs("588438.imm")[0], 1262485504);
        assert_eq!(r635lh_588438_bias(1).to_bits(), 0x4B40_0000);
        assert_eq!(r635lh_588438_bias(0), 0.0);

        let coefs = [1.0f32; 12];
        let mut ring = [1.0f32; 12];
        assert_eq!(r635lh_588438_step(&coefs, &mut ring, 0, 0.0, 0.0), 12.0);
        assert_eq!(ring[11], 12.0);
        assert_eq!(r635lh_588438_step(&coefs, &mut ring, 1, 0.0, 0.0), 23.0);
        assert_eq!(ring[10], 23.0);
        assert_eq!(r635lh_588438_step(&coefs, &mut ring, 2, 0.0, 0.0), 45.0);
        assert_eq!(ring[9], 45.0);

        let mut ring2 = [1.0f32; 12];
        let out = r635lh_588438_step(&coefs, &mut ring2, 0, 0.0, 12582912.0);
        assert_eq!(out, 12582924.0);
        assert_eq!(ring2[11], 12.0);
        let out = r635lh_588438_step(&coefs, &mut ring2, 12, 0.0, 0.0);
        assert_eq!(out, 23.0);
    }

    #[test]
    fn r635lh_4feb60_steer() {
        assert_eq!(obs("4FEB60.fEC"), [0x3F7A_E148; 7]);
        assert_eq!(obs("4FEB60.fF0"), [0xBF80_0000; 7]);
        assert_eq!(obs("4FEB60.fF4"), [0x4270_0000; 7]);
        assert_eq!(obs("4FEB60.fF8"), [0x3B80_8081; 7]);
        assert_eq!(obs("4FEB60.fFC"), [0x3C00_0000; 7]);
        assert_eq!(R635LH_4FEB60_DECAY.to_bits(), 0x3F7A_E148);
        assert_eq!(f32::from_bits(0x4270_0000), 60.0);
        assert_eq!(obs("4FEB60.c000"), [49152; 7]);
        assert_eq!(obs("4FEB60.c3FFF"), [0x3FFF; 7]);
        assert_eq!(obs("4FEB60.bec"), [0; 7]);
        assert_eq!(obs("4FEB60.bf4"), [0; 7]);
        assert_eq!(obs("4FEB60.d84"), [1; 7]);
        assert_eq!(obs("4FEB60.gB58"), [1, 0, 0, 1, 1, 0, 0]);
        assert_eq!(
            obs("4FEB60.gB64"),
            [0x200, 0x200, 0x200, 0x200, 0x200, 0, 0x200]
        );
        assert_eq!(
            obs("4FEB60.gB5C"),
            [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]
        );

        assert_eq!(r635lh_4feb60_budget(0, true), 0);
        assert_eq!(r635lh_4feb60_budget(0, false), 0);
        assert_eq!(r635lh_4feb60_budget(1, true), 49152);
        assert_eq!(r635lh_4feb60_budget(1, false), 0x3FFF);

        assert_eq!(r635lh_4feb60_step(1.0), 16);
        assert_eq!(r635lh_4feb60_step(0.5), 16);
        assert_eq!(r635lh_4feb60_step(1.01), 17);
        assert_eq!(r635lh_4feb60_step(1.5), 46);
        assert_eq!(r635lh_4feb60_step(2.0), 76);

        assert_eq!(r635lh_4feb60_approach(10, 50, 7), 26);
        assert_eq!(r635lh_4feb60_approach(10, 15, 7), 15);
        assert_eq!(r635lh_4feb60_approach(100, 90, 7), 93);
        assert_eq!(r635lh_4feb60_approach(100, 96, 7), 96);
        assert_eq!(r635lh_4feb60_approach(5, 5, 7), 5);
        assert_eq!(r635lh_4feb60_approach(255, 240, 4), 251);

        assert_eq!(r635lh_4feb60_slew(100, 0, 15, 7), 15);
        assert_eq!(r635lh_4feb60_slew(100, 10, 15, 7), 25);
        assert_eq!(r635lh_4feb60_slew(-5, 10, 15, 7), 3);
        assert_eq!(r635lh_4feb60_slew(-20, 5, 15, 7), 0);
        assert_eq!(r635lh_4feb60_slew(0, 10, 15, 7), 3);
        assert_eq!(r635lh_4feb60_slew(0, -10, 15, 7), -3);
        assert_eq!(r635lh_4feb60_slew(10, -5, 15, 7), 0);
        assert_eq!(r635lh_4feb60_slew(-10, 0, 15, 7), -10);
        assert_eq!(r635lh_4feb60_slew(-20, -5, 15, 7), -20);
        assert_eq!(r635lh_4feb60_slew(5, 5, 15, 7), 5);

        assert_eq!(r635lh_4feb60_ratio(0), 0.0);
        assert_eq!(r635lh_4feb60_ratio(255), 1.0);
        close(r635lh_4feb60_ratio(128), 128.0 / 255.0);
        assert_eq!(r635lh_4feb60_scaled_abs(-1), 0.0);
        assert_eq!(r635lh_4feb60_scaled_abs(127), 1.0);
        assert_eq!(r635lh_4feb60_scaled_abs(255), 2.0);
        assert_eq!(r635lh_4feb60_scaled_abs(0), 0.0078125);
    }

    #[test]
    fn r635lh_433ea0_quad_batch() {
        assert_eq!(obs("433EA0.g3d4c"), [0; 7]);
        assert_eq!(obs("433EA0.g87c8"), [1; 7]);
        assert_eq!(obs("433EA0.g86370"), [0, 0, 1, 0, 0, 0, 0]);
        assert_eq!(obs("433EA0.b64f9d8"), [4, 4, 4, 4, 4, 0, 4]);
        assert_eq!(obs("433EA0.g64f1b4"), [0; 7]);
        assert_eq!(
            obs("433EA0.m5e05b4"),
            [0x23, 0x23, 0x23, 0x23, 0x23, 0, 0x23]
        );
        assert_eq!(obs("433EA0.pFD4"), [0x007F_FF9C; 7]);
        assert_eq!(f32::from_bits(obs("433EA0.f44")[0]), 500.0);
        assert_eq!(f32::from_bits(obs("433EA0.f40")[0]), -5.0);
        assert_eq!(obs("433EA0.p655b94")[0], 0x0065_5A54);

        assert_eq!(R635LH_433EA0_QUAD, [1, 0, 3, 2]);
        assert_eq!(r635lh_433ea0_corner(1000, 0), 1028);
        assert_eq!(r635lh_433ea0_corner(1000, 1), 1000);
        assert_eq!(r635lh_433ea0_corner(1000, 2), 1084);
        assert_eq!(r635lh_433ea0_corner(1000, 3), 1056);
        assert!(r635lh_433ea0_depth_ok(500.0, 500.0));
        assert!(!r635lh_433ea0_depth_ok(500.1, 500.0));
        assert!(r635lh_433ea0_gate_depth([0, 255, 255, 255]));
        assert!(!r635lh_433ea0_gate_depth([255, 255, 255, 255]));
        assert!(r635lh_433ea0_gate_clip([0, 0, 0, 0]));
        assert!(!r635lh_433ea0_gate_clip([0, 0xFF, 0xFF, 0x1F]));
        assert!(!r635lh_433ea0_gate_clip([0x0002_0000; 4]));
        assert_eq!(r635lh_433ea0_merge([1, 5, 3], [2, 4, 4]), [2, 5, 4]);
        assert!(r635lh_433ea0_cross_less([0.0, 0.0], [0.0, 4.0], [4.0, 0.0]));
        assert!(!r635lh_433ea0_cross_less(
            [0.0, 0.0],
            [4.0, 0.0],
            [0.0, 4.0]
        ));
        assert!(r635lh_433ea0_cross_less(
            [0.0, 0.0],
            [4.0, 0.0],
            [0.0, -4.0]
        ));
        assert!(!r635lh_433ea0_cull_eq(0, true));
        assert!(r635lh_433ea0_cull_eq(0, false));
        assert!(r635lh_433ea0_cull_eq(1, true));
        assert!(!r635lh_433ea0_cull_eq(1, false));
        assert_eq!(r635lh_433ea0_align_up(1), 32);
        assert_eq!(r635lh_433ea0_align_up(32), 32);
        assert_eq!(r635lh_433ea0_align_up(33), 64);
        assert_eq!(R635LH_433EA0_NODE, 192);
    }

    #[test]
    fn r635lh_4bb410_gauge() {
        assert_eq!(obs("4BB410.t741c30"), [0; 7]);
        assert_eq!(obs("4BB410.g25d6c"), [0; 7]);
        assert_eq!(obs("4BB410.t945c"), [0x0059_8A4A; 7]);
        assert_eq!(obs("4BB410.t9460"), [0x0005_0005; 7]);
        assert_eq!(obs("4BB410.t9464"), [0x0005_0007; 7]);
        assert_eq!(obs("4BB410.t9468"), [0x0005_0005; 7]);
        assert_eq!(obs("4BB410.t946c"), [0x000D_0018; 7]);
        assert_eq!(obs("4BB410.t9470"), [0x0002_0000; 7]);
        assert_eq!(obs("4BB410.t9680"), [0x005B_94B8; 7]);
        assert_eq!(obs("4BB410.t9688"), [0x005B_946C; 7]);
        assert_eq!(obs("4BB410.t968c"), [0x005B_9504; 7]);
        assert_eq!(obs("4BB410.t9690"), [0x005B_9550; 7]);
        assert_eq!(obs("4BB410.c98900010"), [0x9890_0010; 7]);
        assert_eq!(obs("4BB410.c98186a02"), [0x9818_6A02; 7]);
        assert_eq!(obs("4BB410.c4b9060"), [0xE589_5551; 7]);
        assert_eq!(
            obs("4BB410.g7cb094"),
            [0x10DC, 0x10DC, 0x10DC, 0x10DC, 0x10DC, 0, 0x10DC]
        );
        assert_eq!(f32::from_bits(obs("4BB410.f8aab")[0]), 100.0);
        assert_eq!(f32::from_bits(obs("4BB410.f8ab3")[0]), 0.005);
        assert_eq!(f32::from_bits(obs("4BB410.f8aaf")[0]), -0.005);
        assert_eq!(R635LH_4BB410_STROKE, [0x9890_0010, 0x9818_6A02]);
        assert_eq!(R635LH_4BB410_FAINT, 0xFF34_F9D5);

        assert_eq!(r635lh_4bb410_flag(0), 0xFF34_F9D5);
        assert_eq!(r635lh_4bb410_flag(1), 0xFFFF_FFFF);
        assert_eq!(r635lh_4bb410_flag(0x8000_0000), 0xFFFF_FFFF);
        assert_eq!(r635lh_4bb410_pct(0.0), 0);
        assert_eq!(r635lh_4bb410_pct(0.1234), 12);
        assert_eq!(r635lh_4bb410_pct(0.9876), 99);
        assert_eq!(r635lh_4bb410_pct(-0.0123), -1);
        assert_eq!(r635lh_4bb410_line(0.1234, 0.9876), "(99%, 12%)");
        assert_eq!(r635lh_4bb410_line(0.0, 0.0), "(00%, 00%)");
        assert_eq!(r635lh_4bb410_line(1.0, 0.5), "(50%, 100%)");
    }
}
