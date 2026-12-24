//! Round 634 Batch LD -- dump-numeric alignment of 24 functions (1248..1362 B).
//!
//! Evidence is restricted to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! state extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All 24 code ranges are byte-identical in 7/7 dumps (31342 bytes total).
//! `R634LD_OBS` holds the observed value in each of the seven dumps, in `R634LD_DUMPS`
//! order; the constant tables and tests below are table-driven over those values.

#![allow(dead_code)]

pub const R634LD_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R634LdFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R634LD_FUNCS: [R634LdFn; 24] = [

    R634LdFn {
        name: "sub_4A5220",
        ea: 0x004A5220,
        size: 1248,
        sha256: "e9272d6105dfd67f61decb85e79a1a69d17413c02f1070dc62a1b7557a5a69ab",
        fnv64: 0x6EFC88AE28080F5A,
        semantic: "track racer comparator: mode 5B8988 selects 560 (int), 668 (float), 7C4C3A table words at +34/+66 via record 536->104 with 504&4 tiebreak, 692, 688, 700/692 fallback, or stricmp name; mode 8 name compare; 741414==1 negates; zero falls back to 560",
        test: "r634ld_4a5220",
    },
    R634LdFn {
        name: "sub_47B9C0",
        ea: 0x0047B9C0,
        size: 1250,
        sha256: "ad2683f43374bb18746695e7489ac1300294222615b24aa6c9b8dc76af4d9fb5",
        fnv64: 0xE9887DE6412FAD09,
        semantic: "list key handler: gate 47A2D0; key 9 toggles word172 between 1/2 (dropped when byte11&0x20), sets 821B30/34 from half of 158/160 or 166/168 plus fields 10/12/156/154/162/164 and plays 42E0F0(37,127)/4EC710; key 13 runs 47A570/47A3F0/47A5A0 by state; key 0x1B next state; 0x4800/0x4900/0x4D00/0x5000/0x5100 step fields 96/100/104 by 10 clamped 0..255",
        test: "r634ld_47b9c0",
    },
    R634LdFn {
        name: "sub_4047A0",
        ea: 0x004047A0,
        size: 1255,
        sha256: "9eb4bb534df1970154b6faef4be67eaa3d6d7398b7e266185ca74089afbd29d7",
        fnv64: 0x448B5762DD53B058,
        semantic: "race finish state advance: reads state byte at 1908; 401B30; states 0..8 move 1724 (4/1/2/9/10/11/7); 6 arms 1760 from 853B5C+384 when 1404<=591127 double; 4/3/5/7 test 404360 and set 1732 bit0x10/1772; state 7 adds +/-48 along 65A9D0 lap wrap using 7C4CF0 direction; default resets to 1 and checks 1448&0x200 vs byte",
        test: "r634ld_4047a0",
    },
    R634LdFn {
        name: "sub_4FD580",
        ea: 0x004FD580,
        size: 1260,
        sha256: "1256195ed0b7fd299d835b052964b27c05c9c7d92d67bbc7b4604fec3548a7ad",
        fnv64: 0x9C109C3E9CF2DEDA,
        semantic: "steering assist: 7C4CF0 picks +-7; field 1100+256-1101 heading delta clamped +-32 toward 528; 520 vs 212 wrap distance picks 248 +/-10, 4F3C90 -> 828610 wrapped +-512 then IIR (7*524+delta)/8 -> 524; |828610| thresholds 604/608/612 pick gain 616/620/624 else 1.0; 41C500(v7)*gain - 1084 -> 1128/1104/1105 shade bytes; 1128 clamped 0..v19",
        test: "r634ld_4fd580",
    },
    R634LdFn {
        name: "sub_56CEC0",
        ea: 0x0056CEC0,
        size: 1260,
        sha256: "e3e527fa144173efda34c31241d5883ed20d7432eb6445b1073951d97738b59c",
        fnv64: 0x50E661B09D906B03,
        semantic: "depth-mode blitter: clips a1..a1+a6/a2..a2+a7 to 5C447C/80/84/88; mode byte 5C448C 16 = 16-bit 5-6-5 blend using 16-entry palette 5C712C (two nibbles per byte), 15 = 16-bit with palette alpha, 8 = 56E8EC path; rows step a8, cols palette 5C449C[4*row], surface base 5C4490 + 5C44A0[4*x]; fallback 56E660 per nibble",
        test: "r634ld_56cec0",
    },
    R634LdFn {
        name: "sub_4B4E30",
        ea: 0x004B4E30,
        size: 1272,
        sha256: "939beef47fbb9b3b26c52aedfa94a10beadeab628f7778293a5e27e8d591f93f",
        fnv64: 0x1FA199A7B5183E9B,
        semantic: "quad projection bounds: w at +148 (0 -> 1/65536), inv=1/w; x=5B0950*inv*140+680F98, y=5B0954*inv*144+680F9C; clip code bits 16 (w outside 680F94), 8/4 (y vs 680F80/84), 1/2 (x vs 680F78/7C); 546C50/547340/547410 produce 8 viewport vectors from 66=(+92); expands min/max and writes 4 words (xmin,ymin,w,h)",
        test: "r634ld_4b4e30",
    },
    R634LdFn {
        name: "sub_40F570",
        ea: 0x0040F570,
        size: 1276,
        sha256: "752a8a29b87821d2c53eb7e9d39b8b9252a74544eb5fe634c42005554399cc85",
        fnv64: 0xC5A4C0C98A66B458,
        semantic: "driver input update: FPU clamps of 5CCB0C/10/14/18/00 and 591718/20 around 19C speed, 434/444; 40D550 vs 40D910+40D650 feed 40 flags; 5CCB38=1-5CCB30 blend; 7C4D10 0/<=1/2 scales var34/var44 by 591748/50, 591758/60, 591768/70; writes 1296/1300, 1064/1072, 736/740, clears 5CCB3C/40/44",
        test: "r634ld_40f570",
    },
    R634LdFn {
        name: "sub_4B5FE0",
        ea: 0x004B5FE0,
        size: 1285,
        sha256: "f68bdff7e1483d12ff48f5379f7d7ef018ad288b6a002d6087f1f9231bb24f33",
        fnv64: 0xBFE5B01BC9296BEE,
        semantic: "race HUD compose: emulates 546C50/547340/547410 matrix and draws speed/gear digits via 4F0E00; speed 54CE80 clamped [0,0x10000]; alpha 0.5^2 color XOR 0x80 on high bytes 15/19/23; 728CD8 toggles word204 0/1 and decays 192 by 598932 threshold 59893A; draws 5 strings 5B9400..9410 when 202 and !(8287C0&1), then diamond; 46C900, 469170(4,8287C8), 510A00, 4694D0",
        test: "r634ld_4b5fe0",
    },
    R634LdFn {
        name: "sub_424DA0",
        ea: 0x00424DA0,
        size: 1287,
        sha256: "cefd6bb8a79deb17096a9df6f75b69aec9dda380c2075ac40eaa0e817645647f",
        fnv64: 0x08BE355D9A2872E7,
        semantic: "ambient event selector by track section 248 & progress 1476: ranges 328..335 (>=8, mod 2000>1950, 7-bit id, optionally 42E1F0), 2 and 10 (<=3, >1990), 1082..1084 (<=3, >1990), 20..220 & 410..630 (mod 8000>7900, 28..117), 240..300 (mod 8000>7950, 28..67), 110..130 (mod 8000>7900, 48..117); dword 7C4BEC==1 changes RNG consumption",
        test: "r634ld_424da0",
    },
    R634LdFn {
        name: "sub_4A2B70",
        ea: 0x004A2B70,
        size: 1296,
        sha256: "2aa5ceb22a58060ea1d1c397feba943bcb658aa62dfa8b007c758a22038e1bbd",
        fnv64: 0xF11433F5DEA8C8AA,
        semantic: "rev/speed bar draw: 10 dwords from 472560(72B848/84C, 5B8758[i]) scaled by 597D05 + 597D0D clamped to [597CFD,597D01] -> ints; draws pairs at 24*i+84 and +175 with 530080; bar top y=145*value/20+458 (463..468 ->469); colors 72B858/5C/60/64, 27905/196097 and 0x6D0000/16580612; 72B5 arrays",
        test: "r634ld_4a2b70",
    },
    R634LdFn {
        name: "sub_50D6F0",
        ea: 0x0050D6F0,
        size: 1296,
        sha256: "ecc52a0d9f22648989a7aff990b193a07fa1a2793b45777a0514ca539c20d660",
        fnv64: 0xBF818370F88E02D5,
        semantic: "target marker draw: gate *a1!=1 and 7C3D38; scans 7 lanes +-i with 4399D0, alpha 256-16*i/256-32*i; color from a3 RGB via 4EDF60 and blends with 7C8B64 by (256-v44)/v44>>8, darkens by 96/256 and 1/512, clamps 0..255 floor 127; two colors from 4EE210; 4F0350; returns *(8AA39C+4)",
        test: "r634ld_50d6f0",
    },
    R634LdFn {
        name: "sub_465560",
        ea: 0x00465560,
        size: 1300,
        sha256: "2421276781543236d5b79e333da5f69bbe0a959f06cdf83d3978048ccb5d824a",
        fnv64: 0x12D1C7AAA7C0C216,
        semantic: "championship menu build: 7419EC=1; 451120/451150/453090/526480 when 676170; 451090 -> 452C20 tier <=2; 47EE80 maineffects 'Back'/'tbg2'; for tier 1..11 label 'tier%d'/'BT%02d' (sub 530080) and 'st%02d' with text from 5B2948[v32], 729290/4922C0/534620; 465D30 callbacks; 'sgge' node flag 0x81 callback 465500; copy 5B2958 strings minus 120 chars; 547DE0 -> 7C4808=1",
        test: "r634ld_465560",
    },
    R634LdFn {
        name: "sub_4F68B0",
        ea: 0x004F68B0,
        size: 1310,
        sha256: "dc7043a237757932f48a4c924ff57c3d714e01d8190a5a6dd64ee3472c6838d4",
        fnv64: 0x892D2651C1AF428D,
        semantic: "crash physics: when 2048 in {2,6} and !(1919&8): dt=(853B34-1912)*59A56D; predicted pos 1968..76*dt+1920..28 minus 8..16 -> 720/724/728 scaled 59A575/79 clamped +-10,+-3; if |dx|<5BD064 snap 20, |dz| snap 28, |dxz|<eps and |dy|<59A57D snap 24; speed 59A581 triggers 460+=2; integrate 24 += 724*dt+59A585, sign fix; circle clamp 1132068864=22.5^2, +-245 clamp, pos += 20/24/28*dt; else 4F6850",
        test: "r634ld_4f68b0",
    },
    R634LdFn {
        name: "sub_425E60",
        ea: 0x00425E60,
        size: 1313,
        sha256: "fc471186562b34a8ab5a72955db88dec20ddea396e88327c1bcd37ef7fc5326d",
        fnv64: 0xB26FB856865E8741,
        semantic: "environment sound selector: 439AB0(section,248); when 7C4BEC==1 masks 3FFF or 49152; section 840..1020/60..232/260..320 mod 200 packet >195, id 7-bit, 34..73 (or 16-range near 145..156/168..194); 1040..1074 or <=21 mod 8000>7800 id, 28..127; 630..805/335..570 mod 8000>7900, 28..97; 613..618 & progress>=9 mod 200>190; 1036..1042 & progress>=8 mod 200>195; 19..23 & progress>=8 mod 2000>1995",
        test: "r634ld_425e60",
    },
    R634LdFn {
        name: "sub_405A00",
        ea: 0x00405A00,
        size: 1316,
        sha256: "6a15a00609a95108bbcf30225725f914ffd4e773b15b58abebff4f2c04cd24d2",
        fnv64: 0x8D0C68093DDC60C3,
        semantic: "AI race event: actor 668 -> 1460 world; dword 5CBC3C < 1128136704; 4094D0 codes 7/5/3/1/14/6/8/10/11/13/16 by flags; compares 41D060 to word1520; nearest of 4E9830 over 1460+60 entries starting 64 (60.0 init); 661A64/661AC8 proximity within 591157; 4 tracks 5CBD4C stride 132 direction spin +-5 with 7C4CF0 and 41D960",
        test: "r634ld_405a00",
    },
    R634LdFn {
        name: "sub_4E6F80",
        ea: 0x004E6F80,
        size: 1327,
        sha256: "e3d652d5766cbbce3921a24f5eca8d11478b4b4ceaedd7bafc8b0de2d3c917f9",
        fnv64: 0x5FA19F5FB4682306,
        semantic: "track sprite projection: for 240 entries at 81B00C stride 48: drop dword0==0; alpha 510*dword0/5BCEE8 capped 255 -> color E2E2FF | a<<24 (0 when dword1); project center using 19/22/25 w reciprocal and 17/20/23, 18/21/24 with 5B0950/54+680F98/9C; clip flags 16/8/4/1/2; for count dword7 sprite pointers j+8, project each, and when flags disjoint call 510B60(192) build 4 quads with +1.0 offsets",
        test: "r634ld_4e6f80",
    },
    R634LdFn {
        name: "sub_4DF9C0",
        ea: 0x004DF9C0,
        size: 1331,
        sha256: "57c5de49fc6198d9da807608fa148aa13bbb677439fa8411e2b384cc0423b39e",
        fnv64: 0xE86D6CDEF78E16F8,
        semantic: "wide-angle ground grid: center (a1+a4/2, a2+a3/2); zoom a7 >=1 times a4*599D40; a6 clamp +-32; loops 1x4x16x16 grid (v41=a6+(i<<8)-128, v40=((a5+(j<<8))&0x3FF)-384, cell 16); for v24 -112..96 and v23 -144..128: R=181.56029; x'=x*R/(R^2-x^2)*scale+cx (v31=(a4*599D40*zoom)); emit 4 vertices with uv 599D44 and clip flags, 469170+454E60; 51A080/51A120",
        test: "r634ld_4df9c0",
    },
    R634LdFn {
        name: "sub_4E5DE0",
        ea: 0x004E5DE0,
        size: 1333,
        sha256: "f3846fa6d58fea783c3b15bbca6194305d0a2035474d1d7805c24a6edf1f3d3d",
        fnv64: 0x0E0433A0C4732845,
        semantic: "list navigation: now=9E6D54; key 0x5000 index+1 (revert when >=4E5530 count; if index>=word142 then index-=... row+1), 0x5100 row += word142 (wrap to count-word142), 0x4900 row-=word142 (zero+index when count<=0), 0x4800 decrement index/row, 13 re-read 4EC950(16) selection, compare with 72B5B8; change clears 160; dispatch 168 callback when 160+125<now; else 4EC990 row scan with 132 byte widths toggling 156/158; 42E0F0(37,127) return 2",
        test: "r634ld_4e5de0",
    },
    R634LdFn {
        name: "sub_440B50",
        ea: 0x00440B50,
        size: 1346,
        sha256: "99ff7ae328b5675cc684d6f098663fcffb946579abe6b9fb867e6a65ed722ce3",
        fnv64: 0xB83584770D6A5C28,
        semantic: "AI steering: node 4 -> 6==0 else 43E5D0; direction 5B0480/5C or 5B0460/5A by 7C4CF0, sign 1/-1; counter 660F80[type] vs 5A/5C[660F90[type]]; advance 660F88 by +-1 modulo 65A9D0; PI target: step 3/5/7 by residual >=4/5.5/7, or -3/-5 by <=592AEE; else position blend (counter/den)*delta from 440A10, y += 592AFA - min(3.5, dist*592AF2) when below 592AF6",
        test: "r634ld_440b50",
    },
    R634LdFn {
        name: "sub_436430",
        ea: 0x00436430,
        size: 1348,
        sha256: "2c8670ae0e9cb15b3caa123718c8c4fbd63243246deae8f66878a4f56ccef46f",
        fnv64: 0xEC0FCB1FCDCF6EF6,
        semantic: "race actor draw pass: bump 828FD8 += 28*a2+31, align down 32, compare (new-828FD0)<=828FD4 else 4010E0 + 0; loops 661A60 actors 661A88: skip !2316, flag504&0x40, !byte4; filter lap |252-a4| 3..655B9C-2 with 4392D0; squared XZ distance to 5E05B4[378*a4+30/32] <=1185925120 (34.4^2); 4337D0/432FE0 for 1772 and 1524 with alpha 1-(v28/count)*5928B9; 433EA0 passes a8,a8+1,7,8,9 (+6 if a8==4); 681DD8/681DD4 extra actor 668+500 path",
        test: "r634ld_436430",
    },
    R634LdFn {
        name: "sub_433950",
        ea: 0x00433950,
        size: 1351,
        sha256: "b56144d069bcb30244afc253d5df80f1c30548544258b6306a60ee43834e1576",
        fnv64: 0x5527E3153DBE9D34,
        semantic: "track vertex light accumulate: entry 5E05B4[378*a1], count [a2], pointer [a2+11]; records 13 bytes at (28*idx+a3), 4 corner indices per record; skip when vertex+8 first float <= 655B94[44] or any corner flag byte+20&20 set; for each corner if word+4==0 max rgb bytes +18/17/16 with record +22/21/20, and if word+6==0 max with +26/25/24",
        test: "r634ld_433950",
    },
    R634LdFn {
        name: "sub_468680",
        ea: 0x00468680,
        size: 1360,
        sha256: "5ec741f62fa40b3e1a2945540b154e6f7fa637d8af2c501a0a383628b7e8c5f1",
        fnv64: 0x3549533EB00B0D74,
        semantic: "dialog layout: 68603C=0, funcs 686034/38 4676C0/468BD0, 684A48=-1, 684A3C=280 684A40=150 684A2C=180 684A30=165; items 684A54 stride 70*4, count 684A44; types 4/14 labels with bitmap &7C3C1C / &7C3C3C, text widths >>17, x = left + width/2 - (w>>17) or 20 columns, y = 20*row + 165 + 20; edit type 7 copies 'Save Password' to 683828, len flag; two type 6 buttons 466FA0 x=left+10 / right-10-w, y=bottom-8-h",
        test: "r634ld_468680",
    },
    R634LdFn {
        name: "sub_4C3B10",
        ea: 0x004C3B10,
        size: 1360,
        sha256: "da5c02d0fab21a81c7b2f4ab014a87b47c7cf46c7e9637f8bed96175183635ce",
        fnv64: 0xA26690150D796D11,
        semantic: "race event pool config: a1+32=1, +100=0, +28=2, +104=a2, +36=4C61F0()&1, copy 5BA268 28B to +60, 5C3A30/34/38 to +88; build ranges from 451CB0/1CF0/1D30 *598CCC; rand range loop 0..50 + bias; fills 5B9D80[3] pools from 409F60(0/1/2); remove dword 7C4DD0[28*i] from 3 lists for i 1..a2-1; second range (451BF0/1C30/1C70); pick pool >67 -> 37-list, >34 -> 38-list else 39-list, fallback 5B9D80; +108 = pool[rand%n]; 40A4C0/40A4E0/4C2D70; +36 cleared when 472BE0(20)==0 or 7C4CFC",
        test: "r634ld_4c3b10",
    },
    R634LdFn {
        name: "sub_483F80",
        ea: 0x00483F80,
        size: 1362,
        sha256: "82cd3078486ce8f47693a82540186a66cf162fb2d7d800b10bd57868e5cd7ee3",
        fnv64: 0x9828A6788ED09314,
        semantic: "text entry key handling: 19200/0x4D00 (if !726E78) step selection with wrap 726CF0 and 480130 then 4817A0; 0x5000 next selection (726E6C) copy name from list 726E68[sel] or hook 726E9C(0); 0x4800 prev; 8 backspace; 13 submit toggles 726E78 by 47FC10(821B30,34, rect 726E7C..88 or 8C..98), copies name and strlen -> 726D0C; 27 cancel returns 3; 21248 clears flags; default appends printable if len<726D10 via 47FFE0",
        test: "r634ld_483f80",
    },


];

#[derive(Clone, Copy, Debug)]
pub struct R634LdObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R634LD_OBS: [R634LdObs; 238] = [
    R634LdObs {
        label: "sub_4A5220.code",
        ea: 0x004A5220,
        vals: [
            1431785811, 1431785811, 1431785811, 1431785811, 1431785811, 1431785811, 1431785811,
        ],
    },
    R634LdObs {
        label: "sub_4A5220.sort",
        ea: 0x005B8988,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LdObs {
        label: "sub_4A5220.reverse",
        ea: 0x00741414,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A5220.tbl34",
        ea: 0x007C4C5C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A5220.tbl66",
        ea: 0x007C4C7C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_47B9C0.code",
        ea: 0x0047B9C0,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634LdObs {
        label: "sub_47B9C0.w",
        ea: 0x00821B30,
        vals: [365, 365, 365, 365, 365, 359, 56],
    },
    R634LdObs {
        label: "sub_47B9C0.h",
        ea: 0x00821B34,
        vals: [460, 460, 460, 460, 460, 202, 103],
    },
    R634LdObs {
        label: "sub_4047A0.code",
        ea: 0x004047A0,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LdObs {
        label: "sub_4047A0.rev",
        ea: 0x007C4CF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4047A0.lap",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R634LdObs {
        label: "sub_4047A0.tick",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R634LdObs {
        label: "sub_4047A0.half",
        ea: 0x00591127,
        vals: [
            2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378,
        ],
    },
    R634LdObs {
        label: "sub_4047A0.halfhi",
        ea: 0x0059112B,
        vals: [
            1071225241, 1071225241, 1071225241, 1071225241, 1071225241, 1071225241, 1071225241,
        ],
    },
    R634LdObs {
        label: "sub_4FD580.code",
        ea: 0x004FD580,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LdObs {
        label: "sub_4FD580.rev",
        ea: 0x007C4CF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4FD580.lap",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R634LdObs {
        label: "sub_4FD580.delta",
        ea: 0x00828610,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4FD580.g0",
        ea: 0x0059BBB8,
        vals: [
            1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608,
        ],
    },
    R634LdObs {
        label: "sub_4FD580.g1",
        ea: 0x0059BBBC,
        vals: [
            1059816735, 1059816735, 1059816735, 1059816735, 1059816735, 1059816735, 1059816735,
        ],
    },
    R634LdObs {
        label: "sub_4FD580.g2",
        ea: 0x0059BBC0,
        vals: [
            1132462080, 1132462080, 1132462080, 1132462080, 1132462080, 1132462080, 1132462080,
        ],
    },
    R634LdObs {
        label: "sub_56CEC0.code",
        ea: 0x0056CEC0,
        vals: [
            2203408214, 2203408214, 2203408214, 2203408214, 2203408214, 2203408214, 2203408214,
        ],
    },
    R634LdObs {
        label: "sub_56CEC0.mode",
        ea: 0x005C448C,
        vals: [96272, 96272, 96272, 96272, 96272, 96272, 96272],
    },
    R634LdObs {
        label: "sub_56CEC0.enable",
        ea: 0x005C448E,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LdObs {
        label: "sub_56CEC0.cl",
        ea: 0x005C447C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_56CEC0.ct",
        ea: 0x005C4480,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_56CEC0.cr",
        ea: 0x005C4484,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_56CEC0.cb",
        ea: 0x005C4488,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_56CEC0.pal",
        ea: 0x005C712C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_56CEC0.base",
        ea: 0x005C4490,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4B4E30.code",
        ea: 0x004B4E30,
        vals: [
            1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707,
        ],
    },
    R634LdObs {
        label: "sub_4B4E30.sx",
        ea: 0x005B0950,
        vals: [
            1152703086, 1152703086, 3282236624, 1152703086, 1152703086, 1141543023, 1152703086,
        ],
    },
    R634LdObs {
        label: "sub_4B4E30.sy",
        ea: 0x005B0954,
        vals: [
            3300186734, 3300186734, 3282236624, 3300186734, 3300186734, 3289026671, 3300186734,
        ],
    },
    R634LdObs {
        label: "sub_4B4E30.ox",
        ea: 0x00680F98,
        vals: [
            1156579328, 1156579328, 1155698688, 1156579328, 1156579328, 1134559232, 1156579328,
        ],
    },
    R634LdObs {
        label: "sub_4B4E30.oy",
        ea: 0x00680F9C,
        vals: [
            1149173760, 1149173760, 1120927744, 1149173760, 1149173760, 1131413504, 1149173760,
        ],
    },
    R634LdObs {
        label: "sub_4B4E30.xmin",
        ea: 0x00680F78,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4B4E30.xmax",
        ea: 0x00680F7C,
        vals: [
            1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936,
        ],
    },
    R634LdObs {
        label: "sub_4B4E30.ymin",
        ea: 0x00680F80,
        vals: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R634LdObs {
        label: "sub_4B4E30.ymax",
        ea: 0x00680F84,
        vals: [
            1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656,
        ],
    },
    R634LdObs {
        label: "sub_4B4E30.wmax",
        ea: 0x00680F94,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LdObs {
        label: "sub_40F570.code",
        ea: 0x0040F570,
        vals: [
            1431720529, 1431720529, 1431720529, 1431720529, 1431720529, 1431720529, 1431720529,
        ],
    },
    R634LdObs {
        label: "sub_40F570.c00",
        ea: 0x005CCB00,
        vals: [
            1107296256, 1107296256, 1107296256, 1107296256, 1107296256, 0, 1107296256,
        ],
    },
    R634LdObs {
        label: "sub_40F570.c04",
        ea: 0x005CCB04,
        vals: [
            1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 0, 1092616192,
        ],
    },
    R634LdObs {
        label: "sub_40F570.c08",
        ea: 0x005CCB08,
        vals: [
            1084227584, 1084227584, 1084227584, 1084227584, 1084227584, 0, 1084227584,
        ],
    },
    R634LdObs {
        label: "sub_40F570.c0c",
        ea: 0x005CCB0C,
        vals: [
            1077936128, 1077936128, 1077936128, 1077936128, 1077936128, 0, 1077936128,
        ],
    },
    R634LdObs {
        label: "sub_40F570.c10",
        ea: 0x005CCB10,
        vals: [
            1077936128, 1077936128, 1077936128, 1077936128, 1077936128, 0, 1077936128,
        ],
    },
    R634LdObs {
        label: "sub_40F570.c14",
        ea: 0x005CCB14,
        vals: [
            1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 0, 1045220557,
        ],
    },
    R634LdObs {
        label: "sub_40F570.c18",
        ea: 0x005CCB18,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216,
        ],
    },
    R634LdObs {
        label: "sub_40F570.c20",
        ea: 0x005CCB20,
        vals: [
            1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 0, 1045220557,
        ],
    },
    R634LdObs {
        label: "sub_40F570.c24",
        ea: 0x005CCB24,
        vals: [
            1025758986, 1025758986, 1025758986, 1025758986, 1025758986, 0, 1025758986,
        ],
    },
    R634LdObs {
        label: "sub_40F570.c30",
        ea: 0x005CCB30,
        vals: [1022286528, 0, 0, 3155276224, 3155397312, 0, 0],
    },
    R634LdObs {
        label: "sub_40F570.c38",
        ea: 0x005CCB38,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_40F570.mode",
        ea: 0x007C4D10,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LdObs {
        label: "sub_4B5FE0.code",
        ea: 0x004B5FE0,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LdObs {
        label: "sub_4B5FE0.a",
        ea: 0x005B93F4,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LdObs {
        label: "sub_4B5FE0.b",
        ea: 0x005B93F8,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LdObs {
        label: "sub_4B5FE0.c",
        ea: 0x005B93FC,
        vals: [
            3212836864, 3212836864, 3212836864, 3212836864, 3212836864, 3212836864, 3212836864,
        ],
    },
    R634LdObs {
        label: "sub_4B5FE0.q0",
        ea: 0x00829058,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4B5FE0.q1",
        ea: 0x0082905C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4B5FE0.t0",
        ea: 0x005B9400,
        vals: [
            5867986, 5867986, 5867986, 5867986, 5867986, 5867986, 5867986,
        ],
    },
    R634LdObs {
        label: "sub_4B5FE0.t1",
        ea: 0x005B9404,
        vals: [
            5867993, 5867993, 5867993, 5867993, 5867993, 5867993, 5867993,
        ],
    },
    R634LdObs {
        label: "sub_4B5FE0.t2",
        ea: 0x005B9408,
        vals: [
            5868000, 5868000, 5868000, 5868000, 5868000, 5868000, 5868000,
        ],
    },
    R634LdObs {
        label: "sub_4B5FE0.t3",
        ea: 0x005B940C,
        vals: [
            5868007, 5868007, 5868007, 5868007, 5868007, 5868007, 5868007,
        ],
    },
    R634LdObs {
        label: "sub_4B5FE0.t4",
        ea: 0x005B9410,
        vals: [
            5868014, 5868014, 5868014, 5868014, 5868014, 5868014, 5868014,
        ],
    },
    R634LdObs {
        label: "sub_4B5FE0.decay",
        ea: 0x00598932,
        vals: [
            1064514355, 1064514355, 1064514355, 1064514355, 1064514355, 1064514355, 1064514355,
        ],
    },
    R634LdObs {
        label: "sub_4B5FE0.gate",
        ea: 0x00728CD8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4B5FE0.flags",
        ea: 0x008287C0,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R634LdObs {
        label: "sub_424DA0.code",
        ea: 0x00424DA0,
        vals: [
            2304071249, 2304071249, 2304071249, 2304071249, 2304071249, 2304071249, 2304071249,
        ],
    },
    R634LdObs {
        label: "sub_424DA0.sort",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A2B70.code",
        ea: 0x004A2B70,
        vals: [
            1431785811, 1431785811, 1431785811, 1431785811, 1431785811, 1431785811, 1431785811,
        ],
    },
    R634LdObs {
        label: "sub_4A2B70.c0",
        ea: 0x0072B848,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A2B70.c1",
        ea: 0x0072B84C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A2B70.c2",
        ea: 0x0072B858,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A2B70.c3",
        ea: 0x0072B85C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A2B70.c4",
        ea: 0x0072B860,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A2B70.c5",
        ea: 0x0072B864,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A2B70.lo",
        ea: 0x00597CFD,
        vals: [
            1101004800, 1101004800, 1101004800, 1101004800, 1101004800, 1101004800, 1101004800,
        ],
    },
    R634LdObs {
        label: "sub_4A2B70.hi",
        ea: 0x00597D01,
        vals: [
            1077936128, 1077936128, 1077936128, 1077936128, 1077936128, 1077936128, 1077936128,
        ],
    },
    R634LdObs {
        label: "sub_4A2B70.mul",
        ea: 0x00597D05,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A2B70.add",
        ea: 0x00597D0D,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A2B70.mulhi",
        ea: 0x00597D09,
        vals: [
            1077149696, 1077149696, 1077149696, 1077149696, 1077149696, 1077149696, 1077149696,
        ],
    },
    R634LdObs {
        label: "sub_4A2B70.addhi",
        ea: 0x00597D11,
        vals: [
            1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672,
        ],
    },
    R634LdObs {
        label: "sub_4A2B70.flags",
        ea: 0x008287C0,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R634LdObs {
        label: "sub_4A2B70.s0",
        ea: 0x005B8758,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4A2B70.s4",
        ea: 0x005B8768,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R634LdObs {
        label: "sub_50D6F0.code",
        ea: 0x0050D6F0,
        vals: [
            1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089,
        ],
    },
    R634LdObs {
        label: "sub_50D6F0.gate",
        ea: 0x007C3D38,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LdObs {
        label: "sub_50D6F0.lap",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R634LdObs {
        label: "sub_50D6F0.color",
        ea: 0x007C8B64,
        vals: [
            4288717000, 4288717000, 4288717000, 4288717000, 4288717000, 0, 4288717000,
        ],
    },
    R634LdObs {
        label: "sub_50D6F0.dsp",
        ea: 0x008AA39C,
        vals: [8161988, 8161988, 8161988, 8161988, 8161988, 0, 8161988],
    },
    R634LdObs {
        label: "sub_50D6F0.dsp4",
        ea: 0x008AA3A0,
        vals: [4194368, 4194368, 4194368, 4194368, 4194368, 0, 4194368],
    },
    R634LdObs {
        label: "sub_465560.code",
        ea: 0x00465560,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LdObs {
        label: "sub_465560.flag",
        ea: 0x007419EC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_465560.cond",
        ea: 0x00676170,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_465560.idx",
        ea: 0x00676174,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_465560.tier",
        ea: 0x00676188,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_465560.cup",
        ea: 0x007C4CE0,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LdObs {
        label: "sub_465560.evt",
        ea: 0x007C4B80,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LdObs {
        label: "sub_465560.tbl",
        ea: 0x005B06B0,
        vals: [11, 11, 11, 11, 11, 11, 11],
    },
    R634LdObs {
        label: "sub_465560.flag2",
        ea: 0x007C4808,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_465560.str0",
        ea: 0x005B2948,
        vals: [
            5848964, 5848964, 5848964, 5848964, 5848964, 5848964, 5848964,
        ],
    },
    R634LdObs {
        label: "sub_465560.str1",
        ea: 0x005B294C,
        vals: [
            5848967, 5848967, 5848967, 5848967, 5848967, 5848967, 5848967,
        ],
    },
    R634LdObs {
        label: "sub_465560.str2",
        ea: 0x005B2950,
        vals: [
            5848970, 5848970, 5848970, 5848970, 5848970, 5848970, 5848970,
        ],
    },
    R634LdObs {
        label: "sub_465560.go",
        ea: 0x00593F84,
        vals: [
            1929408359, 1929408359, 1929408359, 1929408359, 1929408359, 1929408359, 1929408359,
        ],
    },
    R634LdObs {
        label: "sub_465560.si",
        ea: 0x00593F87,
        vals: [
            1644194163, 1644194163, 1644194163, 1644194163, 1644194163, 1644194163, 1644194163,
        ],
    },
    R634LdObs {
        label: "sub_465560.br",
        ea: 0x00593F8A,
        vals: [
            620786274, 620786274, 620786274, 620786274, 620786274, 620786274, 620786274,
        ],
    },
    R634LdObs {
        label: "sub_465560.enc0",
        ea: 0x005B2958,
        vals: [
            3822836186, 3822836186, 3822836186, 3822836186, 3822836186, 3822836186, 3822836186,
        ],
    },
    R634LdObs {
        label: "sub_465560.enc1",
        ea: 0x005B295C,
        vals: [
            3941066716, 3941066716, 3941066716, 3941066716, 3941066716, 3941066716, 3941066716,
        ],
    },
    R634LdObs {
        label: "sub_465560.enc2",
        ea: 0x005B2960,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4F68B0.code",
        ea: 0x004F68B0,
        vals: [
            1465274963, 1465274963, 1465274963, 1465274963, 1465274963, 1465274963, 1465274963,
        ],
    },
    R634LdObs {
        label: "sub_4F68B0.fx",
        ea: 0x0059A575,
        vals: [
            1051260355, 1051260355, 1051260355, 1051260355, 1051260355, 1051260355, 1051260355,
        ],
    },
    R634LdObs {
        label: "sub_4F68B0.fy",
        ea: 0x0059A579,
        vals: [
            1098907648, 1098907648, 1098907648, 1098907648, 1098907648, 1098907648, 1098907648,
        ],
    },
    R634LdObs {
        label: "sub_4F68B0.dt",
        ea: 0x0059A56D,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4F68B0.eps",
        ea: 0x005BD064,
        vals: [
            1067450368, 1067450368, 1067450368, 1067450368, 1067450368, 1067450368, 1067450368,
        ],
    },
    R634LdObs {
        label: "sub_4F68B0.vx",
        ea: 0x0059A57D,
        vals: [
            1040187392, 1040187392, 1040187392, 1040187392, 1040187392, 1040187392, 1040187392,
        ],
    },
    R634LdObs {
        label: "sub_4F68B0.spd",
        ea: 0x0059A581,
        vals: [
            1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 1092616192,
        ],
    },
    R634LdObs {
        label: "sub_4F68B0.grv",
        ea: 0x0059A585,
        vals: [
            3178963665, 3178963665, 3178963665, 3178963665, 3178963665, 3178963665, 3178963665,
        ],
    },
    R634LdObs {
        label: "sub_4F68B0.tick",
        ea: 0x00853B34,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R634LdObs {
        label: "sub_4F68B0.dthi",
        ea: 0x0059A571,
        vals: [
            1066401792, 1066401792, 1066401792, 1066401792, 1066401792, 1066401792, 1066401792,
        ],
    },
    R634LdObs {
        label: "sub_425E60.code",
        ea: 0x00425E60,
        vals: [
            2304071249, 2304071249, 2304071249, 2304071249, 2304071249, 2304071249, 2304071249,
        ],
    },
    R634LdObs {
        label: "sub_425E60.sort",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_405A00.code",
        ea: 0x00405A00,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LdObs {
        label: "sub_405A00.gap",
        ea: 0x005CBC3C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_405A00.maskA",
        ea: 0x005CBD14,
        vals: [32, 32, 32, 32, 32, 0, 32],
    },
    R634LdObs {
        label: "sub_405A00.maskB",
        ea: 0x005CBD0C,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R634LdObs {
        label: "sub_405A00.rev",
        ea: 0x007C4CF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_405A00.flag",
        ea: 0x007C4CF8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_405A00.lap",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R634LdObs {
        label: "sub_405A00.camcount",
        ea: 0x00661A64,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R634LdObs {
        label: "sub_405A00.thr0",
        ea: 0x00591137,
        vals: [
            3882650436, 3882650436, 3882650436, 3882650436, 3882650436, 3882650436, 3882650436,
        ],
    },
    R634LdObs {
        label: "sub_405A00.thr1",
        ea: 0x00591147,
        vals: [
            3085504505, 3085504505, 3085504505, 3085504505, 3085504505, 3085504505, 3085504505,
        ],
    },
    R634LdObs {
        label: "sub_405A00.thr0hi",
        ea: 0x0059113B,
        vals: [
            1078352379, 1078352379, 1078352379, 1078352379, 1078352379, 1078352379, 1078352379,
        ],
    },
    R634LdObs {
        label: "sub_405A00.thr1hi",
        ea: 0x0059114B,
        vals: [
            1078132655, 1078132655, 1078132655, 1078132655, 1078132655, 1078132655, 1078132655,
        ],
    },
    R634LdObs {
        label: "sub_405A00.rect",
        ea: 0x005CBD4C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4E6F80.code",
        ea: 0x004E6F80,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LdObs {
        label: "sub_4E6F80.xmin",
        ea: 0x00680F78,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4E6F80.xmax",
        ea: 0x00680F7C,
        vals: [
            1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936,
        ],
    },
    R634LdObs {
        label: "sub_4E6F80.ymin",
        ea: 0x00680F80,
        vals: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R634LdObs {
        label: "sub_4E6F80.ymax",
        ea: 0x00680F84,
        vals: [
            1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656,
        ],
    },
    R634LdObs {
        label: "sub_4E6F80.wmax",
        ea: 0x00680F94,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LdObs {
        label: "sub_4E6F80.sx",
        ea: 0x005B0950,
        vals: [
            1152703086, 1152703086, 3282236624, 1152703086, 1152703086, 1141543023, 1152703086,
        ],
    },
    R634LdObs {
        label: "sub_4E6F80.sy",
        ea: 0x005B0954,
        vals: [
            3300186734, 3300186734, 3282236624, 3300186734, 3300186734, 3289026671, 3300186734,
        ],
    },
    R634LdObs {
        label: "sub_4E6F80.ox",
        ea: 0x00680F98,
        vals: [
            1156579328, 1156579328, 1155698688, 1156579328, 1156579328, 1134559232, 1156579328,
        ],
    },
    R634LdObs {
        label: "sub_4E6F80.oy",
        ea: 0x00680F9C,
        vals: [
            1149173760, 1149173760, 1120927744, 1149173760, 1149173760, 1131413504, 1149173760,
        ],
    },
    R634LdObs {
        label: "sub_4E6F80.cap",
        ea: 0x005BCEE8,
        vals: [24, 24, 24, 24, 24, 24, 24],
    },
    R634LdObs {
        label: "sub_4E6F80.e0",
        ea: 0x0081B00C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4E6F80.e1",
        ea: 0x0081B010,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4E6F80.e2",
        ea: 0x0081B014,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4E6F80.e3",
        ea: 0x0081B018,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4DF9C0.code",
        ea: 0x004DF9C0,
        vals: [
            2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510,
        ],
    },
    R634LdObs {
        label: "sub_4DF9C0.r",
        ea: 0x00599D40,
        vals: [
            998244352, 998244352, 998244352, 998244352, 998244352, 998244352, 998244352,
        ],
    },
    R634LdObs {
        label: "sub_4DF9C0.du",
        ea: 0x00599D44,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4DF9C0.du1",
        ea: 0x00599D48,
        vals: [
            1068498944, 1068498944, 1068498944, 1068498944, 1068498944, 1068498944, 1068498944,
        ],
    },
    R634LdObs {
        label: "sub_4DF9C0.tbl",
        ea: 0x0081ACC4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4DF9C0.xmin",
        ea: 0x00680F78,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4DF9C0.wmax",
        ea: 0x00680F94,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LdObs {
        label: "sub_4E5DE0.code",
        ea: 0x004E5DE0,
        vals: [
            2304071249, 2304071249, 2304071249, 2304071249, 2304071249, 2304071249, 2304071249,
        ],
    },
    R634LdObs {
        label: "sub_4E5DE0.now",
        ea: 0x009E6D54,
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R634LdObs {
        label: "sub_4E5DE0.menu",
        ea: 0x0072B5B8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_440B50.code",
        ea: 0x00440B50,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LdObs {
        label: "sub_440B50.rev",
        ea: 0x007C4CF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_440B50.tick2",
        ea: 0x00853B2C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_440B50.lap",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R634LdObs {
        label: "sub_440B50.lut0",
        ea: 0x005B0460,
        vals: [
            1082130432, 1082130432, 1082130432, 1082130432, 1082130432, 1082130432, 1082130432,
        ],
    },
    R634LdObs {
        label: "sub_440B50.lut1",
        ea: 0x005B0464,
        vals: [
            1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 1092616192,
        ],
    },
    R634LdObs {
        label: "sub_440B50.lut6",
        ea: 0x005B0478,
        vals: [
            1121976320, 1121976320, 1121976320, 1121976320, 1121976320, 1121976320, 1121976320,
        ],
    },
    R634LdObs {
        label: "sub_440B50.lutb0",
        ea: 0x005B0480,
        vals: [
            3272343552, 3272343552, 3272343552, 3272343552, 3272343552, 3272343552, 3272343552,
        ],
    },
    R634LdObs {
        label: "sub_440B50.cnt",
        ea: 0x00660F80,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_440B50.pos",
        ea: 0x00660F88,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_440B50.idx",
        ea: 0x00660F90,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_440B50.node",
        ea: 0x0064F1A4,
        vals: [
            96694316, 53112876, 53833772, 53243948, 53112876, 0, 52588588,
        ],
    },
    R634LdObs {
        label: "sub_440B50.e1",
        ea: 0x00592AEA,
        vals: [
            3231711232, 3231711232, 3231711232, 3231711232, 3231711232, 3231711232, 3231711232,
        ],
    },
    R634LdObs {
        label: "sub_440B50.e2",
        ea: 0x00592AEE,
        vals: [
            3238002688, 3238002688, 3238002688, 3238002688, 3238002688, 3238002688, 3238002688,
        ],
    },
    R634LdObs {
        label: "sub_440B50.e3",
        ea: 0x00592AF2,
        vals: [
            1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000,
        ],
    },
    R634LdObs {
        label: "sub_440B50.e4",
        ea: 0x00592AF6,
        vals: [
            1080033280, 1080033280, 1080033280, 1080033280, 1080033280, 1080033280, 1080033280,
        ],
    },
    R634LdObs {
        label: "sub_440B50.e5",
        ea: 0x00592AFA,
        vals: [
            1084227584, 1084227584, 1084227584, 1084227584, 1084227584, 1084227584, 1084227584,
        ],
    },
    R634LdObs {
        label: "sub_436430.code",
        ea: 0x00436430,
        vals: [
            2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510,
        ],
    },
    R634LdObs {
        label: "sub_436430.next",
        ea: 0x00828FD8,
        vals: [
            87940256, 44367168, 44879488, 44489024, 44359392, 44112416, 43726368,
        ],
    },
    R634LdObs {
        label: "sub_436430.base",
        ea: 0x00828FD0,
        vals: [
            87693840, 44112400, 44833296, 44243472, 44112400, 44112400, 43588112,
        ],
    },
    R634LdObs {
        label: "sub_436430.size",
        ea: 0x00828FD4,
        vals: [
            8388508, 8388508, 8388508, 8388508, 8388508, 8388508, 8388508,
        ],
    },
    R634LdObs {
        label: "sub_436430.racers",
        ea: 0x00661A60,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R634LdObs {
        label: "sub_436430.actor0",
        ea: 0x00661A88,
        vals: [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248],
    },
    R634LdObs {
        label: "sub_436430.lim",
        ea: 0x00655B9C,
        vals: [135, 135, 135, 135, 135, 0, 135],
    },
    R634LdObs {
        label: "sub_436430.obs",
        ea: 0x00681DD8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_436430.obs0",
        ea: 0x00681DD4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_436430.scale",
        ea: 0x005928B9,
        vals: [
            1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912,
        ],
    },
    R634LdObs {
        label: "sub_436430.cam0",
        ea: 0x005E05B4,
        vals: [35, 35, 35, 35, 35, 0, 35],
    },
    R634LdObs {
        label: "sub_433950.code",
        ea: 0x00433950,
        vals: [
            3850982737, 3850982737, 3850982737, 3850982737, 3850982737, 3850982737, 3850982737,
        ],
    },
    R634LdObs {
        label: "sub_433950.ent0",
        ea: 0x005E05B4,
        vals: [35, 35, 35, 35, 35, 0, 35],
    },
    R634LdObs {
        label: "sub_433950.ent1",
        ea: 0x005E05B8,
        vals: [4, 4, 4, 4, 4, 0, 4],
    },
    R634LdObs {
        label: "sub_433950.ptr",
        ea: 0x005E05E0,
        vals: [
            96999200, 53417760, 54138656, 53548832, 53417760, 0, 52893472,
        ],
    },
    R634LdObs {
        label: "sub_433950.lim",
        ea: 0x00655B94,
        vals: [6642260, 6642260, 6642340, 6642260, 6642260, 0, 6642260],
    },
    R634LdObs {
        label: "sub_468680.code",
        ea: 0x00468680,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LdObs {
        label: "sub_468680.w",
        ea: 0x00684A3C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_468680.h",
        ea: 0x00684A40,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_468680.x",
        ea: 0x00684A2C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_468680.y",
        ea: 0x00684A30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_468680.count",
        ea: 0x00684A44,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_468680.fn0",
        ea: 0x00686034,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_468680.fn1",
        ea: 0x00686038,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_468680.items",
        ea: 0x00684A54,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_468680.zero",
        ea: 0x0068603C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4C3B10.code",
        ea: 0x004C3B10,
        vals: [
            1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089,
        ],
    },
    R634LdObs {
        label: "sub_4C3B10.s0",
        ea: 0x005B9D80,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LdObs {
        label: "sub_4C3B10.s1",
        ea: 0x005B9D84,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R634LdObs {
        label: "sub_4C3B10.s2",
        ea: 0x005B9D88,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4C3B10.scale",
        ea: 0x00598CCC,
        vals: [
            1120403456, 1120403456, 1120403456, 1120403456, 1120403456, 1120403456, 1120403456,
        ],
    },
    R634LdObs {
        label: "sub_4C3B10.bias",
        ea: 0x00598CD0,
        vals: [
            3259498496, 3259498496, 3259498496, 3259498496, 3259498496, 3259498496, 3259498496,
        ],
    },
    R634LdObs {
        label: "sub_4C3B10.v0",
        ea: 0x005BA268,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LdObs {
        label: "sub_4C3B10.v1",
        ea: 0x005BA26C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4C3B10.v2",
        ea: 0x005BA270,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LdObs {
        label: "sub_4C3B10.v3",
        ea: 0x005BA274,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634LdObs {
        label: "sub_4C3B10.cx",
        ea: 0x005C3A30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4C3B10.cy",
        ea: 0x005C3A34,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4C3B10.cz",
        ea: 0x005C3A38,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4C3B10.flag",
        ea: 0x007C4CFC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_4C3B10.ev0",
        ea: 0x007C4DD0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.code",
        ea: 0x00483F80,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634LdObs {
        label: "sub_483F80.flags",
        ea: 0x00726E78,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.len",
        ea: 0x00726D0C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.mode",
        ea: 0x00726E6C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.sel",
        ea: 0x00726E60,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.ready",
        ea: 0x00726E64,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.list",
        ea: 0x00726E68,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.hook",
        ea: 0x00726E9C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.count",
        ea: 0x00726CF0,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R634LdObs {
        label: "sub_483F80.cap",
        ea: 0x00726D10,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.cur",
        ea: 0x005B7614,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.w",
        ea: 0x00821B30,
        vals: [365, 365, 365, 365, 365, 359, 56],
    },
    R634LdObs {
        label: "sub_483F80.h",
        ea: 0x00821B34,
        vals: [460, 460, 460, 460, 460, 202, 103],
    },
    R634LdObs {
        label: "sub_483F80.r0",
        ea: 0x00726E7C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.r1",
        ea: 0x00726E80,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.r2",
        ea: 0x00726E84,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.r3",
        ea: 0x00726E88,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.r4",
        ea: 0x00726E8C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.r5",
        ea: 0x00726E90,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.r6",
        ea: 0x00726E94,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LdObs {
        label: "sub_483F80.r7",
        ea: 0x00726E98,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
];

pub fn r634ld_obs(label: &str) -> [u32; 7] {
    for o in R634LD_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

pub const R634LD_TOTAL_BYTES: u32 = 31342;

pub fn r634ld_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

pub fn r634ld_f64(lo: u32, hi: u32) -> f64 {
    f64::from_bits(((hi as u64) << 32) | lo as u64)
}

pub fn r634ld_assert_all(label: &str, value: u32) {
    assert_eq!(r634ld_obs(label), [value; 7], "{label}");
}

pub fn r634ld_assert_eq_bits(a: &str, b: [u32; 7]) {
    assert_eq!(r634ld_obs(a), b, "{a}");
}

// ---------------------------------------------------------------------------
// 4A5220 -- track racer comparator
// ---------------------------------------------------------------------------

pub const R634LD_4A5220_MODE: u32 = 0x005B_8988;
pub const R634LD_4A5220_REVERSE: u32 = 0x0074_1414;
pub const R634LD_4A5220_INT_KEY: u32 = 560;
pub const R634LD_4A5220_FLOAT_KEY: u32 = 668;
pub const R634LD_4A5220_TABLE_PTR: u32 = 536;
pub const R634LD_4A5220_TABLE_INDEX: u32 = 104;
pub const R634LD_4A5220_TABLE_OFF_A: u32 = 34;
pub const R634LD_4A5220_TABLE_OFF_B: u32 = 66;
pub const R634LD_4A5220_AUX: u32 = 692;
pub const R634LD_4A5220_AUX2: u32 = 688;
pub const R634LD_4A5220_OPTIONAL: u32 = 700;
pub const R634LD_4A5220_BASE_TABLE: u32 = 0x007C_4C3A;

pub fn r634ld_4a5220_cmp_i32(a: i32, b: i32) -> i32 {
    if a < b {
        -1
    } else if a > b {
        1
    } else {
        0
    }
}

/// Mode 3/4 tiebreak on byte 504 bit 2: flagged entry sorts first.
pub fn r634ld_4a5220_flagged_tiebreak(a_flags: u8, b_flags: u8) -> i32 {
    if a_flags & 4 != 0 {
        (b_flags & 4 == 0) as i32
    } else if b_flags & 4 != 0 {
        -1
    } else {
        0
    }
}

/// Mode 7: optional key 700 dominates; when both are absent the 692 order is inverted.
pub fn r634ld_4a5220_mode7(a_opt: u32, b_opt: u32, a_aux: i32, b_aux: i32) -> i32 {
    if a_opt != 0 && b_opt != 0 {
        r634ld_4a5220_cmp_i32(a_opt as i32, b_opt as i32)
    } else if a_opt != 0 {
        -1
    } else if b_opt != 0 {
        1
    } else {
        -r634ld_4a5220_cmp_i32(a_aux, b_aux)
    }
}

pub fn r634ld_4a5220_finish(primary: i32, reverse: u32, a560: i32, b560: i32) -> i32 {
    let mut v = primary;
    if reverse == 1 {
        v = -v;
    }
    if v == 0 {
        r634ld_4a5220_cmp_i32(a560, b560)
    } else {
        v
    }
}

#[test]
fn r634ld_4a5220() {
    r634ld_assert_all("sub_4A5220.code", 0x5557_5153);
    r634ld_assert_all("sub_4A5220.sort", 1);
    r634ld_assert_all("sub_4A5220.reverse", 0);
    r634ld_assert_all("sub_4A5220.tbl34", 0);
    r634ld_assert_all("sub_4A5220.tbl66", 0);
    assert_eq!(r634ld_4a5220_cmp_i32(-3, 7), -1);
    assert_eq!(r634ld_4a5220_cmp_i32(7, 7), 0);
    assert_eq!(r634ld_4a5220_cmp_i32(9, 2), 1);
    assert_eq!(r634ld_4a5220_flagged_tiebreak(0, 4), -1);
    assert_eq!(r634ld_4a5220_flagged_tiebreak(4, 0), 1);
    assert_eq!(r634ld_4a5220_flagged_tiebreak(4, 4), 0);
    assert_eq!(r634ld_4a5220_mode7(5, 0, 9, 1), -1);
    assert_eq!(r634ld_4a5220_mode7(0, 5, 9, 1), 1);
    assert_eq!(r634ld_4a5220_mode7(0, 0, 1, 9), 1);
    assert_eq!(r634ld_4a5220_mode7(0, 0, 9, 9), 0);
    assert_eq!(r634ld_4a5220_finish(1, 0, 2, 1), 1);
    assert_eq!(r634ld_4a5220_finish(1, 1, 2, 1), -1);
    assert_eq!(r634ld_4a5220_finish(0, 0, 2, 1), 1);
    assert_eq!(r634ld_4a5220_finish(0, 0, 1, 1), 0);
}

// ---------------------------------------------------------------------------
// 47B9C0 -- list key handler
// ---------------------------------------------------------------------------

pub const R634LD_47B9C0_STEP: i32 = 10;
pub const R634LD_47B9C0_MAX: i32 = 255;
pub const R634LD_47B9C0_WANT_WORD: u32 = 172;
pub const R634LD_47B9C0_FIELD_A: u32 = 96;
pub const R634LD_47B9C0_FIELD_B: u32 = 100;
pub const R634LD_47B9C0_FIELD_C: u32 = 104;
pub const R634LD_47B9C0_CENTER_W: u32 = 0x0082_1B30;
pub const R634LD_47B9C0_CENTER_H: u32 = 0x0082_1B34;

/// (field offset, delta) for the six scroll keys; other keys return None.
pub fn r634ld_47b9c0_scroll(key: u32) -> Option<(u32, i32)> {
    match key {
        0x4800 => Some((R634LD_47B9C0_FIELD_C, R634LD_47B9C0_STEP)),
        0x5000 => Some((R634LD_47B9C0_FIELD_C, -R634LD_47B9C0_STEP)),
        0x4900 => Some((R634LD_47B9C0_FIELD_A, -R634LD_47B9C0_STEP)),
        0x5100 => Some((R634LD_47B9C0_FIELD_A, R634LD_47B9C0_STEP)),
        0x4B00 => Some((R634LD_47B9C0_FIELD_B, R634LD_47B9C0_STEP)),
        0x4D00 => Some((R634LD_47B9C0_FIELD_B, -R634LD_47B9C0_STEP)),
        _ => None,
    }
}

pub fn r634ld_47b9c0_step(old: i32, delta: i32) -> i32 {
    (old + delta).clamp(0, R634LD_47B9C0_MAX)
}

/// Key 9: held flag forces wanted=1, otherwise 1 and 2 alternate.
pub fn r634ld_47b9c0_wanted(old: u16, held: bool) -> u16 {
    if held {
        1
    } else if old == 1 {
        2
    } else {
        1
    }
}

/// Center of a control: half of the high word of the extent plus two offsets.
pub fn r634ld_47b9c0_center(extent: u32, extra: u32, third: u32) -> u32 {
    (extent >> 16) / 2 + (extra >> 16) + (third >> 16)
}

#[test]
fn r634ld_47b9c0() {
    assert_eq!(
        r634ld_obs("sub_47B9C0.w"),
        [365, 365, 365, 365, 365, 359, 56]
    );
    assert_eq!(
        r634ld_obs("sub_47B9C0.h"),
        [460, 460, 460, 460, 460, 202, 103]
    );
    assert_eq!(r634ld_47b9c0_scroll(0x4800), Some((104, 10)));
    assert_eq!(r634ld_47b9c0_scroll(0x5000), Some((104, -10)));
    assert_eq!(r634ld_47b9c0_scroll(0x4900), Some((96, -10)));
    assert_eq!(r634ld_47b9c0_scroll(0x5100), Some((96, 10)));
    assert_eq!(r634ld_47b9c0_scroll(0x4B00), Some((100, 10)));
    assert_eq!(r634ld_47b9c0_scroll(0x4D00), Some((100, -10)));
    assert_eq!(r634ld_47b9c0_scroll(0x1B00), None);
    assert_eq!(r634ld_47b9c0_step(250, 10), 255);
    assert_eq!(r634ld_47b9c0_step(5, -10), 0);
    assert_eq!(r634ld_47b9c0_step(120, 10), 130);
    assert_eq!(r634ld_47b9c0_wanted(1, false), 2);
    assert_eq!(r634ld_47b9c0_wanted(2, false), 1);
    assert_eq!(r634ld_47b9c0_wanted(2, true), 1);
    assert_eq!(
        r634ld_47b9c0_center(0x00A0_0000, 0x0020_0000, 0x000C_0000),
        0x7C
    );
}

// ---------------------------------------------------------------------------
// 4047A0 -- race finish state advance
// ---------------------------------------------------------------------------

pub const R634LD_4047A0_STATE_OFF: u32 = 1724;
pub const R634LD_4047A0_STATE_BYTE: u32 = 1908;
pub const R634LD_4047A0_FLAG_BYTE: u32 = 1732;
pub const R634LD_4047A0_FLAG_BIT: u8 = 0x10;
pub const R634LD_4047A0_LAP: u32 = 0x0065_A9D0;
pub const R634LD_4047A0_TICK: u32 = 0x0085_3B5C;
pub const R634LD_4047A0_ARM_DELAY: u32 = 384;
pub const R634LD_4047A0_LAP_DELTA: i32 = 48;

/// Next 1724 state; None leaves the state unchanged (state 3 while 404360 succeeds).
pub fn r634ld_4047a0_next(state: u8, ok: bool) -> Option<u32> {
    match state {
        0 => Some(if ok { 4 } else { 1 }),
        1 => Some(2),
        3 => {
            if ok {
                None
            } else {
                Some(9)
            }
        }
        4 => Some(if ok { 10 } else { 9 }),
        5 => Some(if ok { 4 } else { 9 }),
        6 => Some(11),
        7 => Some(if ok { 7 } else { 9 }),
        _ => Some(1),
    }
}

pub fn r634ld_4047a0_wrap_add(pos: i32, delta: i32, lap: i32) -> i32 {
    let mut v = pos + delta;
    if v < 0 {
        v += lap;
    } else if v >= lap {
        v -= lap;
    }
    v
}

pub fn r634ld_4047a0_arm(now: u32, f: f32, limit: f64) -> u32 {
    if f as f64 <= limit {
        now + R634LD_4047A0_ARM_DELAY
    } else {
        0
    }
}

#[test]
fn r634ld_4047a0() {
    assert_eq!(r634ld_obs("sub_4047A0.rev"), [0; 7]);
    assert_eq!(
        r634ld_obs("sub_4047A0.lap"),
        [1087, 1087, 1087, 1087, 1087, 0, 1087]
    );
    assert_eq!(
        r634ld_obs("sub_4047A0.tick"),
        [559, 466, 468, 669, 674, 0, 470]
    );
    let half = r634ld_f64(
        r634ld_obs("sub_4047A0.half")[0],
        r634ld_obs("sub_4047A0.halfhi")[0],
    );
    assert_eq!(half, 0.4);
    assert_eq!(r634ld_4047a0_next(0, false), Some(1));
    assert_eq!(r634ld_4047a0_next(0, true), Some(4));
    assert_eq!(r634ld_4047a0_next(1, false), Some(2));
    assert_eq!(r634ld_4047a0_next(3, true), None);
    assert_eq!(r634ld_4047a0_next(3, false), Some(9));
    assert_eq!(r634ld_4047a0_next(4, true), Some(10));
    assert_eq!(r634ld_4047a0_next(5, true), Some(4));
    assert_eq!(r634ld_4047a0_next(6, false), Some(11));
    assert_eq!(r634ld_4047a0_next(7, true), Some(7));
    assert_eq!(r634ld_4047a0_next(9, true), Some(1));
    assert_eq!(r634ld_4047a0_wrap_add(1080, 48, 1087), 41);
    assert_eq!(r634ld_4047a0_wrap_add(20, -48, 1087), 1059);
    assert_eq!(r634ld_4047a0_wrap_add(100, 48, 1087), 148);
    assert_eq!(r634ld_4047a0_arm(500, 0.25, 0.4), 884);
    assert_eq!(r634ld_4047a0_arm(500, 0.5, 0.4), 0);
}

// ---------------------------------------------------------------------------
// 4FD580 -- steering assist
// ---------------------------------------------------------------------------

pub const R634LD_4FD580_STEER_STEP: i32 = 7;
pub const R634LD_4FD580_CATCHUP: i32 = 32;
pub const R634LD_4FD580_IIR_SHIFT: i32 = 3;
pub const R634LD_4FD580_HALF_LAP: i32 = 512;
pub const R634LD_4FD580_DELTA: u32 = 0x0082_8610;
pub const R634LD_4FD580_POS_GAIN: u32 = 0x0059_BBC0;
pub const R634LD_4FD580_NEG_GAIN: u32 = 0x0059_BBBC;
pub const R634LD_4FD580_POS_SCALE: u32 = 0x0059_BBB8;
pub const R634LD_4FD580_REV: u32 = 0x007C_4CF0;
pub const R634LD_4FD580_LAP: u32 = 0x0065_A9D0;

/// Move current toward target by at most 32.
pub fn r634ld_4fd580_catch_up(cur: i32, target: i32) -> i32 {
    if cur < target {
        (target - R634LD_4FD580_CATCHUP).max(cur)
    } else if cur > target {
        (target + R634LD_4FD580_CATCHUP).min(cur)
    } else {
        cur
    }
}

/// Wrap raw delta into the half-lap window [-512, 512) then blend with 7/8 old value.
pub fn r634ld_4fd580_follow(prev: i32, raw: i32) -> i32 {
    let d = if raw > R634LD_4FD580_HALF_LAP {
        raw - 2 * R634LD_4FD580_HALF_LAP
    } else if raw < -R634LD_4FD580_HALF_LAP {
        raw + 2 * R634LD_4FD580_HALF_LAP
    } else {
        raw
    };
    ((R634LD_4FD580_STEER_STEP * prev + d) >> R634LD_4FD580_IIR_SHIFT) as i32
}

/// Three dynamic thresholds/gains at record offsets 604/608/612 and 616/620/624.
pub fn r634ld_4fd580_gain(ad: f32, t0: f32, t1: f32, t2: f32, g1: f32, g2: f32, g3: f32) -> f32 {
    if ad > t0 {
        if ad >= t1 {
            if ad >= t2 {
                g3
            } else {
                g2
            }
        } else {
            g1
        }
    } else {
        1.0
    }
}

/// Shade byte pair (1104, 1105) from the 1128 accumulator.
pub fn r634ld_4fd580_shade(acc: i32) -> (u8, u8) {
    if acc < 255 {
        let lo = acc.clamp(0, 255) as u8;
        (0, 255u8.wrapping_sub(lo))
    } else {
        ((acc - 256).max(0).min(255) as u8, 0)
    }
}

#[test]
fn r634ld_4fd580() {
    r634ld_assert_all("sub_4FD580.rev", 0);
    r634ld_assert_all("sub_4FD580.delta", 0);
    assert_eq!(
        r634ld_obs("sub_4FD580.lap"),
        [1087, 1087, 1087, 1087, 1087, 0, 1087]
    );
    assert_eq!(r634ld_f32(r634ld_obs("sub_4FD580.g0")[0]), 0.5);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4FD580.g1")[0]), 0.67);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4FD580.g2")[0]), 256.0);
    assert_eq!(r634ld_4fd580_catch_up(0, 100), 68);
    assert_eq!(r634ld_4fd580_catch_up(100, 0), 32);
    assert_eq!(r634ld_4fd580_catch_up(100, 100), 100);
    assert_eq!(r634ld_4fd580_follow(0, 100), 12);
    assert_eq!(r634ld_4fd580_follow(0, 600), -53);
    assert_eq!(r634ld_4fd580_follow(0, -600), 53);
    assert_eq!(r634ld_4fd580_gain(2.0, 2.0, 4.0, 6.0, 0.5, 0.7, 0.9), 1.0);
    assert_eq!(r634ld_4fd580_gain(3.0, 2.0, 4.0, 6.0, 0.5, 0.7, 0.9), 0.5);
    assert_eq!(r634ld_4fd580_gain(5.0, 2.0, 4.0, 6.0, 0.5, 0.7, 0.9), 0.7);
    assert_eq!(r634ld_4fd580_gain(7.0, 2.0, 4.0, 6.0, 0.5, 0.7, 0.9), 0.9);
    assert_eq!(r634ld_4fd580_shade(10), (0, 245));
    assert_eq!(r634ld_4fd580_shade(256), (0, 0));
    assert_eq!(r634ld_4fd580_shade(300), (44, 0));
}

// ---------------------------------------------------------------------------
// 56CEC0 -- depth-mode blitter
// ---------------------------------------------------------------------------

pub const R634LD_56CEC0_MODE_16: u8 = 16;
pub const R634LD_56CEC0_MODE_15: u8 = 15;
pub const R634LD_56CEC0_MODE_8: u8 = 8;
pub const R634LD_56CEC0_MODE: u32 = 0x005C_448C;
pub const R634LD_56CEC0_ENABLE: u32 = 0x005C_448E;
pub const R634LD_56CEC0_PALETTE: u32 = 0x005C_712C;
pub const R634LD_56CEC0_ALPHA_LO: u32 = 0x1000_0000;
pub const R634LD_56CEC0_ALPHA_HI: u32 = 0xFC00_0000;

/// All four clip edges are inclusive-start / exclusive-end.
#[allow(clippy::too_many_arguments)]
pub fn r634ld_56cec0_inside(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) -> bool {
    x >= left
        && x < right
        && y >= top
        && y < bottom
        && x + w >= left
        && x + w < right
        && y + h >= top
        && y + h < bottom
}

/// Bytes consumed per row: (width + 1) >> 1, each byte holds two nibbles.
pub fn r634ld_56cec0_pairs(width: i32) -> i32 {
    (width + 1) >> 1
}

/// Palette words inside [0x10000000, 0xFC000000) go through the blend path.
pub fn r634ld_56cec0_blended(word: u32) -> bool {
    word >= R634LD_56CEC0_ALPHA_LO && word < R634LD_56CEC0_ALPHA_HI
}

/// Mode 16 expands the hi/lo nibbles as two 16-bit destination words;
/// mode 15 additionally marks both words with 0x8000.
pub fn r634ld_56cec0_pair_marks(mode: u8) -> u16 {
    if mode == R634LD_56CEC0_MODE_15 {
        0x8000
    } else {
        0
    }
}

#[test]
fn r634ld_56cec0() {
    r634ld_assert_all("sub_56CEC0.code", 0x8355_5756);
    assert_eq!(r634ld_obs("sub_56CEC0.mode")[0] & 0xFF, 0x10);
    assert_eq!(r634ld_obs("sub_56CEC0.enable")[0] & 0xFF, 1);
    r634ld_assert_all("sub_56CEC0.cl", 0);
    r634ld_assert_all("sub_56CEC0.cr", 0);
    r634ld_assert_all("sub_56CEC0.ct", 0);
    r634ld_assert_all("sub_56CEC0.cb", 0);
    r634ld_assert_all("sub_56CEC0.pal", 0);
    r634ld_assert_all("sub_56CEC0.base", 0);
    assert!(r634ld_56cec0_inside(10, 20, 100, 50, 0, 0, 200, 200));
    assert!(!r634ld_56cec0_inside(150, 20, 100, 50, 0, 0, 200, 200));
    assert!(!r634ld_56cec0_inside(-5, 20, 100, 50, 0, 0, 200, 200));
    assert_eq!(r634ld_56cec0_pairs(1), 1);
    assert_eq!(r634ld_56cec0_pairs(2), 1);
    assert_eq!(r634ld_56cec0_pairs(7), 4);
    assert!(!r634ld_56cec0_blended(0x0FFF_FFFF));
    assert!(r634ld_56cec0_blended(0x1000_0000));
    assert!(r634ld_56cec0_blended(0xFBFF_FFFF));
    assert!(!r634ld_56cec0_blended(0xFC00_0000));
    assert_eq!(r634ld_56cec0_pair_marks(15), 0x8000);
    assert_eq!(r634ld_56cec0_pair_marks(16), 0);
}

// ---------------------------------------------------------------------------
// 4B4E30 / 4E6F80 -- shared viewport projection and clip flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R634LdProj {
    pub sx: f32,
    pub sy: f32,
    pub ox: f32,
    pub oy: f32,
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
    pub wmax: f32,
}

pub const R634LD_PROJ_SX: u32 = 0x005B_0950;
pub const R634LD_PROJ_SY: u32 = 0x005B_0954;
pub const R634LD_PROJ_OX: u32 = 0x0068_0F98;
pub const R634LD_PROJ_OY: u32 = 0x0068_0F9C;
pub const R634LD_PROJ_XMIN: u32 = 0x0068_0F78;
pub const R634LD_PROJ_XMAX: u32 = 0x0068_0F7C;
pub const R634LD_PROJ_YMIN: u32 = 0x0068_0F80;
pub const R634LD_PROJ_YMAX: u32 = 0x0068_0F84;
pub const R634LD_PROJ_WMAX: u32 = 0x0068_0F94;
pub const R634LD_PROJ_W_EPS: f32 = 1.0 / 65536.0;

pub fn r634ld_proj_flag(x: f32, y: f32, inv_w: f32, p: &R634LdProj) -> u8 {
    if inv_w < 0.0 || inv_w >= p.wmax {
        return 16;
    }
    let mut code = 0u8;
    if y < 0.0 || y < p.ymin {
        code = 8;
    } else if y > p.ymax {
        code = 4;
    }
    if x < 0.0 || x < p.xmin {
        code |= 1;
    } else if x > p.xmax {
        code |= 2;
    }
    code
}

pub fn r634ld_project(p: &R634LdProj, wx: f32, wy: f32, w: f32) -> (f32, f32, u8) {
    let ww = if w.abs() == 0.0 { R634LD_PROJ_W_EPS } else { w };
    let inv = 1.0 / ww;
    let x = p.sx * inv * wx + p.ox;
    let y = p.sy * inv * wy + p.oy;
    (x, y, r634ld_proj_flag(x, y, inv, p))
}

pub const R634LD_4B4E30_W: u32 = 148;
pub const R634LD_4B4E30_XY: [u32; 2] = [140, 144];
pub const R634LD_4B4E30_VIEWPORT_PTR: u32 = 92;
pub const R634LD_4B4E30_VIEW_COUNT: usize = 8;

/// Expand min/max over projected points and return (ymin, xmin, width, height).
pub fn r634ld_4b4e30_bounds(pts: &[(f32, f32)]) -> Option<(i32, i32, i32, i32)> {
    if pts.is_empty() {
        return None;
    }
    let mut x0 = f32::INFINITY;
    let mut x1 = f32::NEG_INFINITY;
    let mut y0 = f32::INFINITY;
    let mut y1 = f32::NEG_INFINITY;
    for &(x, y) in pts {
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    Some((y0 as i32, x0 as i32, (x1 - x0) as i32, (y1 - y0) as i32))
}

#[test]
fn r634ld_4b4e30() {
    r634ld_assert_all("sub_4B4E30.code", 0x57565153);
    let p = R634LdProj {
        sx: r634ld_f32(r634ld_obs("sub_4B4E30.sx")[0]),
        sy: r634ld_f32(r634ld_obs("sub_4B4E30.sy")[0]),
        ox: r634ld_f32(r634ld_obs("sub_4B4E30.ox")[0]),
        oy: r634ld_f32(r634ld_obs("sub_4B4E30.oy")[0]),
        xmin: r634ld_f32(r634ld_obs("sub_4B4E30.xmin")[0]),
        xmax: r634ld_f32(r634ld_obs("sub_4B4E30.xmax")[0]),
        ymin: r634ld_f32(r634ld_obs("sub_4B4E30.ymin")[0]),
        ymax: r634ld_f32(r634ld_obs("sub_4B4E30.ymax")[0]),
        wmax: r634ld_f32(r634ld_obs("sub_4B4E30.wmax")[0]),
    };
    assert_eq!(p.wmax, 1.0);
    assert_eq!(p.xmin, 0.0);
    assert_eq!(r634ld_proj_flag(200.0, 500.0, 0.5, &p), 0);
    assert_eq!(r634ld_proj_flag(200.0, 500.0, 1.5, &p), 16);
    assert_eq!(r634ld_proj_flag(200.0, 500.0, -0.5, &p), 16);
    assert_eq!(r634ld_proj_flag(-1.0, 500.0, 0.5, &p), 1);
    assert_eq!(r634ld_proj_flag(p.xmax + 1.0, 500.0, 0.5, &p), 2);
    assert_eq!(r634ld_proj_flag(200.0, -1.0, 0.5, &p), 8);
    assert_eq!(r634ld_proj_flag(200.0, p.ymax + 1.0, 0.5, &p), 4);
    let (x, y, code) = r634ld_project(&p, 140.0, 144.0, 1.0);
    assert_eq!(x, p.sx * 140.0 + p.ox);
    assert_eq!(y, p.sy * 144.0 + p.oy);
    assert_eq!(code, r634ld_proj_flag(x, y, 1.0, &p));
    let (_, _, cz) = r634ld_project(&p, 0.0, 0.0, 0.0);
    assert_eq!(cz, 16);
    let b = r634ld_4b4e30_bounds(&[(10.0, 20.0), (50.0, 5.0), (-2.0, 30.0)]).unwrap();
    assert_eq!(b, (5, -2, 52, 25));
}

// ---------------------------------------------------------------------------
// 40F570 -- driver input update
// ---------------------------------------------------------------------------

pub const R634LD_40F570_MODE: u32 = 0x007C_4D10;
pub const R634LD_40F570_BLEND_MIX: u32 = 0x005C_CB30;
pub const R634LD_40F570_BLEND_OUT: u32 = 0x005C_CB38;
pub const R634LD_40F570_CAP_A: u32 = 0x005C_CB00;
pub const R634LD_40F570_CAP_B: u32 = 0x005C_CB04;
pub const R634LD_40F570_CAP_C: u32 = 0x005C_CB08;
pub const R634LD_40F570_LIMIT: u32 = 0x005C_CB10;
pub const R634LD_40F570_STEP: u32 = 0x005C_CB14;
pub const R634LD_40F570_SPEED_SCALE: u32 = 0x005C_CB24;
pub const R634LD_40F570_DIRECT: [u32; 2] = [0x0059_1718, 0x0059_1720];

/// 5CCB38 = 1 - 5CCB30 (the mix is stored as a bit pattern in the dump).
pub fn r634ld_40f570_blend(mix_bits: u32) -> f32 {
    1.0 - f32::from_bits(mix_bits)
}

pub fn r634ld_40f570_symmetric_clamp(v: f32, limit: f32) -> f32 {
    v.clamp(-limit, limit)
}

/// Mode 0 -> (0.8, 1.5), mode 1 -> (0.9, 1.25), mode 2 -> (0.95, 1.1); else unchanged.
pub fn r634ld_40f570_mode_scale(mode: u32, a: f64, b: f64) -> (f64, f64) {
    match mode {
        0 => (a * 0.8, b * 1.5),
        1 => (a * 0.9, b * 1.25),
        2 => (a * 0.95, b * 1.1),
        _ => (a, b),
    }
}

/// Post-blend write of 1296: (0,0) when v+592? below zero, else the blended pair.
pub fn r634ld_40f570_fade_pair(v: f32, offset: f32) -> (f32, f32) {
    if v + offset > 0.0 {
        (v, v)
    } else {
        (0.0, 0.0)
    }
}

#[test]
fn r634ld_40f570() {
    r634ld_assert_all("sub_40F570.code", 0x55565251);
    assert_eq!(r634ld_f32(r634ld_obs("sub_40F570.c00")[0]), 32.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_40F570.c04")[0]), 10.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_40F570.c08")[0]), 5.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_40F570.c0c")[0]), 3.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_40F570.c10")[0]), 3.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_40F570.c14")[0]), 0.2);
    assert_eq!(r634ld_f32(r634ld_obs("sub_40F570.c18")[0]), 1.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_40F570.c20")[0]), 0.2);
    assert_eq!(r634ld_f32(r634ld_obs("sub_40F570.c24")[0]), 0.04);
    assert_eq!(r634ld_obs("sub_40F570.mode")[0], 1);
    assert_eq!(r634ld_obs("sub_40F570.c38")[0], 0);
    assert_eq!(
        r634ld_40f570_blend(0x3CEE_DAC0),
        1.0 - f32::from_bits(0x3CEE_DAC0)
    );
    assert_eq!(r634ld_40f570_symmetric_clamp(4.0, 3.0), 3.0);
    assert_eq!(r634ld_40f570_symmetric_clamp(-4.0, 3.0), -3.0);
    assert_eq!(r634ld_40f570_symmetric_clamp(1.5, 3.0), 1.5);
    assert_eq!(r634ld_40f570_mode_scale(0, 10.0, 20.0), (8.0, 30.0));
    assert_eq!(r634ld_40f570_mode_scale(1, 10.0, 20.0), (9.0, 25.0));
    assert_eq!(r634ld_40f570_mode_scale(2, 10.0, 20.0), (9.5, 22.0));
    assert_eq!(r634ld_40f570_mode_scale(3, 10.0, 20.0), (10.0, 20.0));
    assert_eq!(r634ld_40f570_fade_pair(1.0, -0.5), (1.0, 1.0));
    assert_eq!(r634ld_40f570_fade_pair(0.2, -0.5), (0.0, 0.0));
}

// ---------------------------------------------------------------------------
// 4B5FE0 -- race HUD compose
// ---------------------------------------------------------------------------

pub const R634LD_4B5FE0_SPEED_MAX: i32 = 0x1_0000;
pub const R634LD_4B5FE0_STATE_GATE: u32 = 0x0072_8CD8;
pub const R634LD_4B5FE0_FLAGS: u32 = 0x0082_87C0;
pub const R634LD_4B5FE0_DECAY: u32 = 0x0059_8932;
pub const R634LD_4B5FE0_STRINGS_PTR: u32 = 0x005B_9400;
pub const R634LD_4B5FE0_STRING_COUNT: usize = 5;
pub const R634LD_4B5FE0_STRING_BASE: u32 = 0x005B_93F4;

pub fn r634ld_4b5fe0_clamp_speed(v: i32) -> i32 {
    v.clamp(0, R634LD_4B5FE0_SPEED_MAX)
}

/// Flip the top bit of a dword (color/alpha XOR 0x80 high byte).
pub fn r634ld_4b5fe0_flip_hi(w: u32) -> u32 {
    w ^ 0x8000_0000
}

pub fn r634ld_4b5fe0_decay(v: f32, factor: f32, eps: f32) -> f32 {
    let d = v * factor;
    if d.abs() < eps {
        0.0
    } else {
        d
    }
}

/// Word 204 state: 1 when the gate is clear, else 0 (and the 192 decay runs).
pub fn r634ld_4b5fe0_word204(gate: u32) -> u16 {
    if gate == 0 {
        1
    } else {
        0
    }
}

#[test]
fn r634ld_4b5fe0() {
    r634ld_assert_all("sub_4B5FE0.code", 0x56525153);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4B5FE0.a")[0]), 1.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4B5FE0.b")[0]), 1.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4B5FE0.c")[0]), -1.0);
    r634ld_assert_all("sub_4B5FE0.q0", 0);
    r634ld_assert_all("sub_4B5FE0.q1", 0);
    assert_eq!(r634ld_obs("sub_4B5FE0.t0")[0], 0x0059_89D2);
    assert_eq!(r634ld_obs("sub_4B5FE0.t4")[0], 0x0059_89EE);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4B5FE0.decay")[0]), 0.95);
    r634ld_assert_all("sub_4B5FE0.gate", 0);
    r634ld_assert_all("sub_4B5FE0.flags", 8);
    assert_eq!(r634ld_4b5fe0_clamp_speed(-7), 0);
    assert_eq!(r634ld_4b5fe0_clamp_speed(40000), 40000);
    assert_eq!(r634ld_4b5fe0_clamp_speed(70000), 65536);
    assert_eq!(r634ld_4b5fe0_clamp_speed(65536), 65536);
    assert_eq!(r634ld_4b5fe0_flip_hi(0x1234_5678), 0x9234_5678);
    assert!((r634ld_4b5fe0_decay(1.0, 0.95, 0.01) - 0.95).abs() < 1e-6);
    assert_eq!(r634ld_4b5fe0_decay(0.001, 0.95, 0.01), 0.0);
    assert_eq!(r634ld_4b5fe0_word204(0), 1);
    assert_eq!(r634ld_4b5fe0_word204(1), 0);
}

// ---------------------------------------------------------------------------
// 424DA0 -- ambient event selector
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R634Ld424Range {
    pub first: i32,
    pub last: i32,
    pub progress_min: i32,
    pub progress_max: i32,
    pub modulus: u32,
    pub threshold: u32,
    pub extra_base: u32,
    pub extra_span: u32,
    pub double_rng: bool,
}

const UNBOUNDED_MIN: i32 = i32::MIN;
const UNBOUNDED_MAX: i32 = i32::MAX;

pub const R634LD_424DA0_RANGES: [R634Ld424Range; 8] = [
    R634Ld424Range {
        first: 328,
        last: 335,
        progress_min: 8,
        progress_max: UNBOUNDED_MAX,
        modulus: 2000,
        threshold: 1950,
        extra_base: 64,
        extra_span: 64,
        double_rng: true,
    },
    R634Ld424Range {
        first: 2,
        last: 2,
        progress_min: UNBOUNDED_MIN,
        progress_max: 3,
        modulus: 2000,
        threshold: 1990,
        extra_base: 0,
        extra_span: 0,
        double_rng: false,
    },
    R634Ld424Range {
        first: 10,
        last: 10,
        progress_min: UNBOUNDED_MIN,
        progress_max: 3,
        modulus: 2000,
        threshold: 1990,
        extra_base: 0,
        extra_span: 0,
        double_rng: false,
    },
    R634Ld424Range {
        first: 1082,
        last: 1084,
        progress_min: UNBOUNDED_MIN,
        progress_max: 3,
        modulus: 2000,
        threshold: 1990,
        extra_base: 0,
        extra_span: 0,
        double_rng: false,
    },
    R634Ld424Range {
        first: 20,
        last: 220,
        progress_min: UNBOUNDED_MIN,
        progress_max: UNBOUNDED_MAX,
        modulus: 8000,
        threshold: 7900,
        extra_base: 28,
        extra_span: 90,
        double_rng: true,
    },
    R634Ld424Range {
        first: 410,
        last: 630,
        progress_min: UNBOUNDED_MIN,
        progress_max: UNBOUNDED_MAX,
        modulus: 8000,
        threshold: 7900,
        extra_base: 28,
        extra_span: 90,
        double_rng: true,
    },
    R634Ld424Range {
        first: 240,
        last: 300,
        progress_min: UNBOUNDED_MIN,
        progress_max: UNBOUNDED_MAX,
        modulus: 8000,
        threshold: 7950,
        extra_base: 28,
        extra_span: 40,
        double_rng: false,
    },
    R634Ld424Range {
        first: 110,
        last: 130,
        progress_min: UNBOUNDED_MIN,
        progress_max: UNBOUNDED_MAX,
        modulus: 8000,
        threshold: 7900,
        extra_base: 48,
        extra_span: 70,
        double_rng: false,
    },
];

/// Every clause evaluated for a (section, progress) pair, in decompiled order.
///
/// The eight blocks in sub_424DA0 are independent `if` statements, so ranges
/// can overlap: sections 110..=130 match both the general 20..=220 clause
/// (28 + rng % 90) and the extra 110..=130 clause (48 + rng % 70).
pub fn r634ld_424da0_ranges(
    section: i32,
    progress: i32,
) -> impl Iterator<Item = &'static R634Ld424Range> {
    R634LD_424DA0_RANGES.iter().filter(move |r| {
        section >= r.first
            && section <= r.last
            && progress >= r.progress_min
            && progress <= r.progress_max
    })
}

pub fn r634ld_424da0_range(section: i32, progress: i32) -> Option<&'static R634Ld424Range> {
    r634ld_424da0_ranges(section, progress).next()
}

pub fn r634ld_424da0_hit(r: &R634Ld424Range, roll: u32) -> bool {
    roll % r.modulus > r.threshold
}

pub fn r634ld_424da0_extra(r: &R634Ld424Range, roll: u32) -> u32 {
    if r.extra_span == 0 {
        0
    } else {
        roll % r.extra_span + r.extra_base
    }
}

#[test]
fn r634ld_424da0() {
    r634ld_assert_all("sub_424DA0.code", 0x89555651);
    r634ld_assert_all("sub_424DA0.sort", 0);
    let r = r634ld_424da0_range(330, 8).unwrap();
    assert_eq!(r.modulus, 2000);
    assert_eq!(r.threshold, 1950);
    assert!(!r634ld_424da0_hit(r, 1950));
    assert!(r634ld_424da0_hit(r, 1951));
    assert!(r634ld_424da0_hit(r, 1999));
    assert_eq!(r634ld_424da0_extra(r, 70), 70 % 64 + 64);
    assert!(r634ld_424da0_range(330, 7).is_none());
    assert_eq!(r634ld_424da0_range(2, 3).unwrap().threshold, 1990);
    assert!(r634ld_424da0_range(2, 4).is_none());
    assert_eq!(r634ld_424da0_range(1083, 0).unwrap().modulus, 2000);
    assert_eq!(r634ld_424da0_range(500, 99).unwrap().extra_span, 90);
    assert_eq!(r634ld_424da0_range(270, 0).unwrap().threshold, 7950);
    let at_120: Vec<_> = r634ld_424da0_ranges(120, 0).collect();
    assert_eq!(at_120.len(), 2);
    assert_eq!(at_120[0].extra_base, 28);
    assert_eq!(at_120[0].extra_span, 90);
    assert_eq!(at_120[1].extra_base, 48);
    assert_eq!(at_120[1].extra_span, 70);
    assert_eq!(r634ld_424da0_range(120, 0).unwrap().extra_base, 28);
    assert!(r634ld_424da0_range(900, 99).is_none());
}

// ---------------------------------------------------------------------------
// 4A2B70 -- rev/speed bar draw
// ---------------------------------------------------------------------------

pub const R634LD_4A2B70_LO: u32 = 0x0059_7CFD;
pub const R634LD_4A2B70_HI: u32 = 0x0059_7D01;
pub const R634LD_4A2B70_MUL: u32 = 0x0059_7D05;
pub const R634LD_4A2B70_ADD: u32 = 0x0059_7D0D;
pub const R634LD_4A2B70_LEVELS: usize = 5;
pub const R634LD_4A2B70_X0: i32 = 84;
pub const R634LD_4A2B70_XSTEP: i32 = 24;
pub const R634LD_4A2B70_XTEXT: i32 = 175;
pub const R634LD_4A2B70_Y0: i32 = 458;
pub const R634LD_4A2B70_YSCALE: i32 = 145;
pub const R634LD_4A2B70_YDIV: i32 = 20;
pub const R634LD_4A2B70_YMIN: i32 = 469;

/// Raw value is scaled by the double at 597D05 and shifted by 597D0D,
/// then clamped between the swapped pair 597CFD/597D01 and truncated.
pub fn r634ld_4a2b70_level(raw: f32, mul: f64, add: f64, lo: f32, hi: f32) -> i32 {
    let v = raw as f64 * mul + add;
    let (a, b) = if lo <= hi {
        (lo as f64, hi as f64)
    } else {
        (hi as f64, lo as f64)
    };
    v.max(a).min(b) as i32
}

pub fn r634ld_4a2b70_bar_y(level: i32) -> i32 {
    let mut y = R634LD_4A2B70_YSCALE * level / R634LD_4A2B70_YDIV + R634LD_4A2B70_Y0;
    if y - 463 < 6 {
        y = R634LD_4A2B70_YMIN;
    }
    y
}

/// Colors are swapped when the top level is below the bottom level.
pub fn r634ld_4a2b70_color_pair(top: i32, bottom: i32, hi: u32, lo: u32) -> (u32, u32) {
    if top < bottom {
        (hi, lo)
    } else {
        (lo, hi)
    }
}

#[test]
fn r634ld_4a2b70() {
    r634ld_assert_all("sub_4A2B70.code", 0x55575153);
    let lo = r634ld_f32(r634ld_obs("sub_4A2B70.lo")[0]);
    let hi = r634ld_f32(r634ld_obs("sub_4A2B70.hi")[0]);
    let mul = r634ld_f64(
        r634ld_obs("sub_4A2B70.mul")[0],
        r634ld_obs("sub_4A2B70.mulhi")[0],
    );
    let add = r634ld_f64(
        r634ld_obs("sub_4A2B70.add")[0],
        r634ld_obs("sub_4A2B70.addhi")[0],
    );
    assert_eq!(lo, 20.0);
    assert_eq!(hi, 3.0);
    assert_eq!(mul, 20.0);
    assert_eq!(add, 0.5);
    assert_eq!(r634ld_4a2b70_level(0.0, mul, add, lo, hi), 3);
    assert_eq!(r634ld_4a2b70_level(0.5, mul, add, lo, hi), 10);
    assert_eq!(r634ld_4a2b70_level(1.0, mul, add, lo, hi), 20);
    assert_eq!(r634ld_4a2b70_level(2.0, mul, add, lo, hi), 20);
    assert_eq!(r634ld_4a2b70_bar_y(0), 469);
    assert_eq!(r634ld_4a2b70_bar_y(1), 469);
    assert_eq!(r634ld_4a2b70_bar_y(10), 530);
    assert_eq!(r634ld_4a2b70_bar_y(20), 603);
    assert_eq!(r634ld_4a2b70_color_pair(1, 2, 0xAA, 0xBB), (0xAA, 0xBB));
    assert_eq!(r634ld_4a2b70_color_pair(2, 1, 0xAA, 0xBB), (0xBB, 0xAA));
    r634ld_assert_all("sub_4A2B70.c2", 0);
    r634ld_assert_all("sub_4A2B70.c3", 0);
    r634ld_assert_all("sub_4A2B70.c4", 0);
    r634ld_assert_all("sub_4A2B70.c5", 0);
    r634ld_assert_all("sub_4A2B70.flags", 8);
    r634ld_assert_all("sub_4A2B70.s0", 0);
    r634ld_assert_all("sub_4A2B70.s4", 4);
}

// ---------------------------------------------------------------------------
// 50D6F0 -- target marker draw
// ---------------------------------------------------------------------------

pub const R634LD_50D6F0_GATE: u32 = 0x007C_3D38;
pub const R634LD_50D6F0_LAP: u32 = 0x0065_A9D0;
pub const R634LD_50D6F0_COLOR: u32 = 0x007C_8B64;
pub const R634LD_50D6F0_DISPATCH: u32 = 0x008A_A39C;
pub const R634LD_50D6F0_LANES: i32 = 7;
pub const R634LD_50D6F0_ALPHA: i32 = 256;
pub const R634LD_50D6F0_ALPHA_STEP_A: i32 = 16;
pub const R634LD_50D6F0_ALPHA_STEP_B: i32 = 32;
pub const R634LD_50D6F0_LEVEL_MIN: i32 = 127;

pub fn r634ld_50d6f0_lane_alpha(i: i32) -> (i32, i32) {
    (
        R634LD_50D6F0_ALPHA - R634LD_50D6F0_ALPHA_STEP_A * i,
        R634LD_50D6F0_ALPHA - R634LD_50D6F0_ALPHA_STEP_B * i,
    )
}

/// Fixed-point channel blend `(a*(256-w) + b*w) >> 8`.
pub fn r634ld_50d6f0_blend(a: u32, b: u32, w: u32) -> u32 {
    ((a * (256 - w) + b * w) >> 8) & 0xFF
}

pub fn r634ld_50d6f0_clamp(c: i32, floor: i32) -> i32 {
    c.clamp(floor, 255)
}

#[test]
fn r634ld_50d6f0() {
    r634ld_assert_all("sub_50D6F0.code", 0x55575651);
    r634ld_assert_all("sub_50D6F0.gate", 1);
    assert_eq!(
        r634ld_obs("sub_50D6F0.lap"),
        [1087, 1087, 1087, 1087, 1087, 0, 1087]
    );
    assert_eq!(
        r634ld_obs("sub_50D6F0.color"),
        [4288717000, 4288717000, 4288717000, 4288717000, 4288717000, 0, 4288717000]
    );
    assert_eq!(r634ld_obs("sub_50D6F0.dsp")[0], 8161988);
    assert_eq!(r634ld_obs("sub_50D6F0.dsp4")[0], 4194368);
    assert_eq!(r634ld_50d6f0_lane_alpha(1), (240, 224));
    assert_eq!(r634ld_50d6f0_lane_alpha(7), (144, 32));
    assert_eq!(r634ld_50d6f0_blend(0, 255, 128), 127);
    assert_eq!(r634ld_50d6f0_blend(200, 100, 64), 175);
    assert_eq!(r634ld_50d6f0_clamp(100, 127), 127);
    assert_eq!(r634ld_50d6f0_clamp(300, 0), 255);
    assert_eq!(r634ld_50d6f0_clamp(-4, 0), 0);
}

// ---------------------------------------------------------------------------
// 465560 -- championship menu build
// ---------------------------------------------------------------------------

pub const R634LD_465560_FLAG: u32 = 0x0074_19EC;
pub const R634LD_465560_COND: u32 = 0x0067_6170;
pub const R634LD_465560_TIER: u32 = 0x0067_6188;
pub const R634LD_465560_CUP: u32 = 0x007C_4CE0;
pub const R634LD_465560_EVENT: u32 = 0x007C_4B80;
pub const R634LD_465560_TABLE: u32 = 0x005B_06B0;
pub const R634LD_465560_FLAG2: u32 = 0x007C_4808;
pub const R634LD_465560_SUFFIXES: [&str; 3] = ["go", "si", "br"];
pub const R634LD_465560_TIER_LIMIT: u32 = 12;

pub fn r634ld_465560_track_file(id: u32, suffix: usize) -> String {
    format!("{}{}.qfs", id, R634LD_465560_SUFFIXES[suffix])
}

pub fn r634ld_465560_track_label(id: u32, suffix: usize) -> String {
    format!("{}{}", id, R634LD_465560_SUFFIXES[suffix])
}

pub fn r634ld_465560_special_file(suffix: usize) -> String {
    format!("11{}.qfs", R634LD_465560_SUFFIXES[suffix])
}

/// Text bytes stored in the dump are the plain byte minus 120.
pub fn r634ld_465560_unmask(raw: &[u8]) -> String {
    let mut out = Vec::new();
    for &b in raw {
        if b == 0 {
            break;
        }
        out.push(b.wrapping_sub(120));
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[test]
fn r634ld_465560() {
    r634ld_assert_all("sub_465560.code", 0x56525153);
    r634ld_assert_all("sub_465560.flag", 0);
    r634ld_assert_all("sub_465560.cond", 0);
    r634ld_assert_all("sub_465560.idx", 0);
    r634ld_assert_all("sub_465560.tier", 0);
    r634ld_assert_all("sub_465560.cup", 1);
    r634ld_assert_all("sub_465560.evt", 1);
    r634ld_assert_all("sub_465560.tbl", 11);
    r634ld_assert_all("sub_465560.flag2", 0);
    assert_eq!(r634ld_obs("sub_465560.go"), [0x7300_6F67; 7]);
    assert_eq!(r634ld_obs("sub_465560.si"), [0x6200_6973; 7]);
    assert_eq!(r634ld_obs("sub_465560.br"), [0x2500_7262; 7]);
    assert_eq!(r634ld_obs("sub_465560.go")[0] & 0x00FF_FFFF, 0x006F_67);
    assert_eq!(r634ld_obs("sub_465560.si")[0] & 0x00FF_FFFF, 0x0069_73);
    assert_eq!(r634ld_obs("sub_465560.br")[0] & 0x00FF_FFFF, 0x0072_62);
    assert_eq!(r634ld_465560_track_file(1, 0), "1go.qfs");
    assert_eq!(r634ld_465560_track_label(1, 2), "1br");
    assert_eq!(r634ld_465560_special_file(1), "11si.qfs");
    let mut raw = Vec::new();
    for l in ["sub_465560.enc0", "sub_465560.enc1", "sub_465560.enc2"] {
        raw.extend_from_slice(&r634ld_obs(l)[0].to_le_bytes());
    }
    assert_eq!(r634ld_465560_unmask(&raw), "backdoor");
}

// ---------------------------------------------------------------------------
// 4F68B0 -- crash physics
// ---------------------------------------------------------------------------

pub const R634LD_4F68B0_MODE: u32 = 2048;
pub const R634LD_4F68B0_BLOCK: u32 = 1919;
pub const R634LD_4F68B0_TICK: u32 = 0x0085_3B34;
pub const R634LD_4F68B0_FX: u32 = 0x0059_A575;
pub const R634LD_4F68B0_FY: u32 = 0x0059_A579;
pub const R634LD_4F68B0_DT: u32 = 0x0059_A56D;
pub const R634LD_4F68B0_SNAP: u32 = 0x005B_D064;
pub const R634LD_4F68B0_DY_EPS: u32 = 0x0059_A57D;
pub const R634LD_4F68B0_SPEED_GATE: u32 = 0x0059_A581;
pub const R634LD_4F68B0_GRAVITY: u32 = 0x0059_A585;
pub const R634LD_4F68B0_LIMIT_XZ: f32 = 10.0;
pub const R634LD_4F68B0_LIMIT_Y: f32 = 3.0;
pub const R634LD_4F68B0_RADIUS2: f32 = 250.0;
pub const R634LD_4F68B0_CLAMP_POS: f32 = 245.0;

pub fn r634ld_4f68b0_judge(mode: u32, blocked: bool) -> bool {
    (mode == 2 || mode == 6) && !blocked
}

pub fn r634ld_4f68b0_velocity(delta: f32, scale: f32, limit: f32) -> f32 {
    (delta * scale).clamp(-limit, limit)
}

pub fn r634ld_4f68b0_snap(dist: f32, eps: f32) -> bool {
    dist < eps
}

pub fn r634ld_4f68b0_speed(x: f32, z: f32) -> f32 {
    (x * x + z * z).sqrt()
}

/// If the summed position is inside radius 250, take it; otherwise keep/add per axis.
pub fn r634ld_4f68b0_radius(old_x: f32, old_z: f32, dx: f32, dz: f32) -> (f32, f32) {
    let nx = old_x + dx;
    let nz = old_z + dz;
    if r634ld_4f68b0_speed(nx, nz) >= R634LD_4F68B0_RADIUS2 {
        (
            if old_x.abs() > nx.abs() { nx } else { old_x },
            if old_z.abs() > nz.abs() { nz } else { old_z },
        )
    } else {
        (nx, nz)
    }
}

pub fn r634ld_4f68b0_clamp_pos(v: f32) -> f32 {
    v.clamp(-R634LD_4F68B0_CLAMP_POS, R634LD_4F68B0_CLAMP_POS)
}

pub fn r634ld_4f68b0_step_vy(vy: f32, accel: f32, dt: f32, gravity: f32) -> f32 {
    vy + accel * dt + gravity
}

#[test]
fn r634ld_4f68b0() {
    r634ld_assert_all("sub_4F68B0.code", 0x57565253);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4F68B0.fx")[0]), 0.33);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4F68B0.fy")[0]), 16.0);
    let dt = r634ld_f64(
        r634ld_obs("sub_4F68B0.dt")[0],
        r634ld_obs("sub_4F68B0.dthi")[0],
    );
    assert_eq!(dt, 0.015625);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4F68B0.eps")[0]), 1.25);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4F68B0.vx")[0]), 0.125);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4F68B0.spd")[0]), 10.0);
    assert!((r634ld_f32(r634ld_obs("sub_4F68B0.grv")[0]) + 0.061288_f32).abs() < 1e-4);
    assert_eq!(r634ld_obs("sub_4F68B0.tick")[0], 559);
    assert!(r634ld_4f68b0_judge(2, false));
    assert!(r634ld_4f68b0_judge(6, false));
    assert!(!r634ld_4f68b0_judge(2, true));
    assert!(!r634ld_4f68b0_judge(1, false));
    assert_eq!(r634ld_4f68b0_velocity(100.0, 0.33, 10.0), 10.0);
    assert_eq!(r634ld_4f68b0_velocity(-100.0, 0.33, 10.0), -10.0);
    assert_eq!(r634ld_4f68b0_velocity(0.1, 16.0, 3.0), 1.6);
    assert!(r634ld_4f68b0_snap(1.0, 1.25));
    assert!(!r634ld_4f68b0_snap(1.25, 1.25));
    assert_eq!(r634ld_4f68b0_radius(1.0, 1.0, 2.0, 2.0), (3.0, 3.0));
    assert_eq!(
        r634ld_4f68b0_radius(100.0, 100.0, 100.0, 100.0),
        (100.0, 100.0)
    );
    assert_eq!(r634ld_4f68b0_clamp_pos(300.0), 245.0);
    assert_eq!(r634ld_4f68b0_clamp_pos(-300.0), -245.0);
    assert!((r634ld_4f68b0_step_vy(1.0, 2.0, 0.5, -0.5) - 1.5).abs() < 1e-6);
}

// ---------------------------------------------------------------------------
// 425E60 -- environment sound selector
// ---------------------------------------------------------------------------

pub const R634LD_425E60_SORT: u32 = 0x007C_4BEC;
pub const R634LD_425E60_MASK_DEFAULT: u32 = 0x3FFF;
pub const R634LD_425E60_MASK_ALT: u32 = 49152;

/// Selector rules in decompiled evaluation order: (class, modulus, gate).
const R634LD_425E60_RULES: [(&str, u32, u32); 6] = [
    ("A", 200, 195),
    ("B", 8000, 7800),
    ("C", 8000, 7900),
    ("D", 200, 190),
    ("E", 200, 195),
    ("F", 2000, 1995),
];

fn r634ld_425e60_rule_hit(rule: usize, section: i32, progress: i32) -> bool {
    match rule {
        0 => {
            (section > 840 && section < 1020)
                || (section > 60 && section < 232)
                || (section >= 260 && section < 320)
        }
        1 => (section >= 1040 && section <= 1074) || section <= 21,
        2 => (section >= 630 && section <= 805) || (section >= 335 && section <= 570),
        3 => section >= 613 && section <= 618 && progress >= 9,
        4 => section >= 1036 && section <= 1042 && progress >= 8,
        _ => section >= 19 && section <= 23 && progress >= 8,
    }
}

/// Every selector block evaluated for a (section, progress) pair, in
/// decompiled order.  The blocks are independent `if` statements: for example
/// sections 1040..=1042 at progress >= 8 match both B and E.
pub fn r634ld_425e60_classes(section: i32, progress: i32) -> Vec<(&'static str, u32, u32)> {
    (0..R634LD_425E60_RULES.len())
        .filter(|&i| r634ld_425e60_rule_hit(i, section, progress))
        .map(|i| R634LD_425E60_RULES[i])
        .collect()
}

/// First matching selector rule; `r634ld_425e60_classes` lists all of them.
pub fn r634ld_425e60_class(section: i32, progress: i32) -> Option<(&'static str, u32, u32)> {
    r634ld_425e60_classes(section, progress).into_iter().next()
}

pub fn r634ld_425e60_hit(roll: u32, modulus: u32, gate: u32) -> bool {
    roll % modulus > gate
}

/// Class A extra span: 16 inside the 146..155 / 169..193 bands, otherwise 40.
pub fn r634ld_425e60_span_a(section: i32) -> u32 {
    let outside_first = section <= 145 || section >= 156;
    let outside_second = section <= 168 || section >= 194;
    if outside_first && outside_second {
        40
    } else {
        16
    }
}

#[test]
fn r634ld_425e60() {
    r634ld_assert_all("sub_425E60.code", 0x89555651);
    r634ld_assert_all("sub_425E60.sort", 0);
    assert_eq!(r634ld_425e60_class(900, 0), Some(("A", 200, 195)));
    assert_eq!(r634ld_425e60_class(1050, 0), Some(("B", 8000, 7800)));
    assert_eq!(r634ld_425e60_class(10, 0), Some(("B", 8000, 7800)));
    assert_eq!(r634ld_425e60_class(400, 0), Some(("C", 8000, 7900)));
    assert_eq!(r634ld_425e60_class(615, 9), Some(("D", 200, 190)));
    assert_eq!(r634ld_425e60_class(615, 8), None);
    assert_eq!(r634ld_425e60_class(1038, 8), Some(("E", 200, 195)));
    assert_eq!(r634ld_425e60_classes(1038, 8), vec![("E", 200, 195)]);
    assert_eq!(r634ld_425e60_class(1040, 8), Some(("B", 8000, 7800)));
    assert_eq!(
        r634ld_425e60_classes(1040, 8),
        vec![("B", 8000, 7800), ("E", 200, 195)]
    );
    assert_eq!(r634ld_425e60_class(22, 8), Some(("F", 2000, 1995)));
    assert_eq!(r634ld_425e60_class(22, 7), None);
    assert!(!r634ld_425e60_hit(195, 200, 195));
    assert!(r634ld_425e60_hit(196, 200, 195));
    assert!(!r634ld_425e60_hit(7800, 8000, 7800));
    assert!(r634ld_425e60_hit(7801, 8000, 7800));
    assert_eq!(r634ld_425e60_span_a(100), 40);
    assert_eq!(r634ld_425e60_span_a(150), 16);
    assert_eq!(r634ld_425e60_span_a(180), 16);
    assert_eq!(r634ld_425e60_span_a(200), 40);
}

// ---------------------------------------------------------------------------
// 405A00 -- AI race event
// ---------------------------------------------------------------------------

pub const R634LD_405A00_GAP: u32 = 0x005C_BC3C;
pub const R634LD_405A00_MASK_A: u32 = 0x005C_BD14;
pub const R634LD_405A00_MASK_B: u32 = 0x005C_BD0C;
pub const R634LD_405A00_REV: u32 = 0x007C_4CF0;
pub const R634LD_405A00_FLAG: u32 = 0x007C_4CF8;
pub const R634LD_405A00_LAP: u32 = 0x0065_A9D0;
pub const R634LD_405A00_ACTORS: u32 = 0x0066_1A64;
pub const R634LD_405A00_ACTOR_TABLE: u32 = 0x0066_1AC8;
pub const R634LD_405A00_THR0: u32 = 0x0059_1137;
pub const R634LD_405A00_THR1: u32 = 0x0059_1147;
pub const R634LD_405A00_RECTS: u32 = 0x005C_BD4C;
pub const R634LD_405A00_RECT_STRIDE: u32 = 132;
pub const R634LD_405A00_RECT_COUNT: usize = 4;
pub const R634LD_405A00_SPIN: i32 = 5;
pub const R634LD_405A00_GAP_LIMIT: f32 = 190.0;

pub fn r634ld_405a00_gap_ok(gap_bits: u32) -> bool {
    f32::from_bits(gap_bits) < R634LD_405A00_GAP_LIMIT
}

/// Nearest sample below the initial 60.0 threshold; 0 when none is closer.
pub fn r634ld_405a00_nearest(samples: &[(f32, u32)], initial: f32) -> u32 {
    let mut best = initial;
    let mut id = 0u32;
    for &(d, who) in samples {
        if d < best {
            best = d;
            id = who;
        }
    }
    id
}

/// Rect entry 0 == 1 spins its offset by +-5 along the lap using the 7C4CF0 direction.
pub fn r634ld_405a00_spin(rect0: i32, pos: i32, rev: u32, lap: i32) -> Option<i32> {
    if rect0 != 1 {
        return None;
    }
    let dir = if rev != 0 { -1 } else { 1 };
    let mut v = pos + R634LD_405A00_SPIN * dir;
    if v < 0 {
        v += lap;
    } else if v >= lap {
        v -= lap;
    }
    Some(v)
}

pub fn r634ld_405a00_near_any(samples: &[f32], limit: f32) -> bool {
    samples.iter().any(|&d| d < limit)
}

#[test]
fn r634ld_405a00() {
    r634ld_assert_all("sub_405A00.code", 0x56525153);
    r634ld_assert_all("sub_405A00.gap", 0);
    assert_eq!(r634ld_obs("sub_405A00.maskA")[0], 32);
    assert_eq!(r634ld_obs("sub_405A00.maskB")[0], 8);
    r634ld_assert_all("sub_405A00.rev", 0);
    r634ld_assert_all("sub_405A00.flag", 0);
    assert_eq!(r634ld_obs("sub_405A00.lap")[0], 1087);
    assert_eq!(r634ld_obs("sub_405A00.camcount")[0], 8);
    r634ld_assert_all("sub_405A00.rect", 0);
    let thr0 = r634ld_f64(
        r634ld_obs("sub_405A00.thr0")[0],
        r634ld_obs("sub_405A00.thr0hi")[0],
    );
    let thr1 = r634ld_f64(
        r634ld_obs("sub_405A00.thr1")[0],
        r634ld_obs("sub_405A00.thr1hi")[0],
    );
    assert!((thr0 - 44.703).abs() < 1e-3);
    assert!((thr1 - 37.99755).abs() < 1e-4);
    assert!(r634ld_405a00_gap_ok(0));
    assert!(!r634ld_405a00_gap_ok(190.0f32.to_bits()));
    assert_eq!(r634ld_405a00_nearest(&[], 60.0), 0);
    assert_eq!(
        r634ld_405a00_nearest(&[(59.0, 7), (30.0, 9), (45.0, 3)], 60.0),
        9
    );
    assert_eq!(r634ld_405a00_nearest(&[(60.0, 7)], 60.0), 0);
    assert_eq!(r634ld_405a00_spin(0, 1080, 0, 1087), None);
    assert_eq!(r634ld_405a00_spin(1, 1080, 0, 1087), Some(1085));
    assert_eq!(r634ld_405a00_spin(1, 1080, 1, 1087), Some(1075));
    assert_eq!(r634ld_405a00_spin(1, 1083, 0, 1087), Some(1));
    assert!(r634ld_405a00_near_any(&[59.0, 61.0], 60.0));
    assert!(!r634ld_405a00_near_any(&[60.0, 61.0], 60.0));
}

// ---------------------------------------------------------------------------
// 4E6F80 -- track sprite projection
// ---------------------------------------------------------------------------

pub const R634LD_4E6F80_ENTRIES: usize = 240;
pub const R634LD_4E6F80_STRIDE: usize = 48;
pub const R634LD_4E6F80_CAP: u32 = 0x005B_CEE8;
pub const R634LD_4E6F80_COLOR_RGB: u32 = 0x00E2_E2FF;
pub const R634LD_4E6F80_ALPHA_SPAN: u32 = 510;

pub fn r634ld_4e6f80_alpha(weight: u32, capacity: u32) -> u32 {
    if capacity == 0 {
        0
    } else {
        (R634LD_4E6F80_ALPHA_SPAN * weight / capacity).min(255)
    }
}

/// Color dword: alpha<<24 | 0xE2E2FF, or 0 when the entry's second dword is set.
pub fn r634ld_4e6f80_color(weight: u32, capacity: u32, suppressed: bool) -> u32 {
    if suppressed {
        0
    } else {
        (r634ld_4e6f80_alpha(weight, capacity) << 24) | R634LD_4E6F80_COLOR_RGB
    }
}

pub fn r634ld_4e6f80_visible(center_flag: u8, vertex_flag: u8) -> bool {
    center_flag & vertex_flag == 0
}

#[test]
fn r634ld_4e6f80() {
    r634ld_assert_all("sub_4E6F80.code", 0x56525153);
    r634ld_assert_eq_bits("sub_4E6F80.sx", r634ld_obs("sub_4B4E30.sx"));
    r634ld_assert_eq_bits("sub_4E6F80.sy", r634ld_obs("sub_4B4E30.sy"));
    r634ld_assert_eq_bits("sub_4E6F80.ox", r634ld_obs("sub_4B4E30.ox"));
    r634ld_assert_eq_bits("sub_4E6F80.oy", r634ld_obs("sub_4B4E30.oy"));
    r634ld_assert_eq_bits("sub_4E6F80.xmax", r634ld_obs("sub_4B4E30.xmax"));
    r634ld_assert_eq_bits("sub_4E6F80.ymax", r634ld_obs("sub_4B4E30.ymax"));
    r634ld_assert_all("sub_4E6F80.wmax", 0x3F800000);
    r634ld_assert_all("sub_4E6F80.cap", 24);
    r634ld_assert_all("sub_4E6F80.e0", 0);
    r634ld_assert_all("sub_4E6F80.e1", 0);
    r634ld_assert_all("sub_4E6F80.e2", 0);
    r634ld_assert_all("sub_4E6F80.e3", 0);
    assert_eq!(r634ld_4e6f80_alpha(0, 24), 0);
    assert_eq!(r634ld_4e6f80_alpha(1, 24), 21);
    assert_eq!(r634ld_4e6f80_alpha(12, 24), 255);
    assert_eq!(r634ld_4e6f80_alpha(24, 24), 255);
    assert_eq!(r634ld_4e6f80_color(12, 24, false), 0xFFE2E2FF);
    assert_eq!(r634ld_4e6f80_color(12, 24, true), 0);
    assert!(r634ld_4e6f80_visible(0, 16));
    assert!(r634ld_4e6f80_visible(1, 16));
    assert!(!r634ld_4e6f80_visible(16, 16));
}

// ---------------------------------------------------------------------------
// 4DF9C0 -- wide-angle ground grid
// ---------------------------------------------------------------------------

pub const R634LD_4DF9C0_RADIUS: f32 = 181.56029;
pub const R634LD_4DF9C0_SCALE: u32 = 0x0059_9D40;
pub const R634LD_4DF9C0_UV: u32 = 0x0059_9D44;
pub const R634LD_4DF9C0_TABLE: u32 = 0x0081_ACC4;
pub const R634LD_4DF9C0_CELL: i32 = 16;
pub const R634LD_4DF9C0_SKEW_LIMIT: i32 = 32;
pub const R634LD_4DF9C0_ROW_LO: i32 = -112;
pub const R634LD_4DF9C0_ROW_HI: i32 = 96;
pub const R634LD_4DF9C0_COL_LO: i32 = -144;
pub const R634LD_4DF9C0_COL_HI: i32 = 128;

/// Width times the 1/256 scale times zoom (zoom clamped to >= 1).
pub fn r634ld_4df9c0_zoom(scale_bits: u32, width: i32, zoom: f32) -> f32 {
    let z = if zoom < 1.0 { 1.0 } else { zoom };
    width as f32 * f32::from_bits(scale_bits) * z
}

/// Fisheye ground mapping: x*R/sqrt(R^2 - x^2) * zoom + center.
pub fn r634ld_4df9c0_lens(coord: f32, r: f32, zoom: f32, center: f32) -> f32 {
    let d = r * r - coord * coord;
    if d <= 0.0 {
        center
    } else {
        coord * r / d.sqrt() * zoom + center
    }
}

pub fn r634ld_4df9c0_uv(step_bits_lo: u32, step_bits_hi: u32, index: i32) -> f32 {
    index as f32 * r634ld_f64(step_bits_lo, step_bits_hi) as f32
}

pub fn r634ld_4df9c0_cell_ok(row: i32, col: i32) -> bool {
    row >= R634LD_4DF9C0_ROW_LO
        && row <= R634LD_4DF9C0_ROW_HI
        && col >= R634LD_4DF9C0_COL_LO
        && col <= R634LD_4DF9C0_COL_HI
}

#[test]
fn r634ld_4df9c0() {
    r634ld_assert_all("sub_4DF9C0.code", 0x89555756);
    assert_eq!(r634ld_obs("sub_4DF9C0.r")[0], 0x3B80_0000);
    assert_eq!(r634ld_obs("sub_4DF9C0.du")[0], 0);
    assert_eq!(r634ld_obs("sub_4DF9C0.du1")[0], 0x3FB0_0000);
    r634ld_assert_all("sub_4DF9C0.tbl", 0);
    r634ld_assert_all("sub_4DF9C0.wmax", 0x3F80_0000);
    let step = r634ld_f64(
        r634ld_obs("sub_4DF9C0.du")[0],
        r634ld_obs("sub_4DF9C0.du1")[0],
    );
    assert_eq!(step, 0.0625);
    assert_eq!(
        r634ld_4df9c0_uv(
            r634ld_obs("sub_4DF9C0.du")[0],
            r634ld_obs("sub_4DF9C0.du1")[0],
            0
        ),
        0.0
    );
    assert_eq!(
        r634ld_4df9c0_uv(
            r634ld_obs("sub_4DF9C0.du")[0],
            r634ld_obs("sub_4DF9C0.du1")[0],
            16
        ),
        1.0
    );
    assert_eq!(
        r634ld_4df9c0_zoom(r634ld_obs("sub_4DF9C0.r")[0], 640, 0.0),
        2.5
    );
    assert_eq!(
        r634ld_4df9c0_zoom(r634ld_obs("sub_4DF9C0.r")[0], 640, 2.0),
        5.0
    );
    let r = R634LD_4DF9C0_RADIUS;
    assert_eq!(r634ld_4df9c0_lens(0.0, r, 2.5, 320.0), 320.0);
    let plus = r634ld_4df9c0_lens(90.0, r, 2.5, 320.0);
    let minus = r634ld_4df9c0_lens(-90.0, r, 2.5, 320.0);
    assert!((plus + minus - 640.0).abs() < 1e-3);
    assert!(plus > 320.0);
    assert!(r634ld_4df9c0_cell_ok(-112, -144));
    assert!(r634ld_4df9c0_cell_ok(96, 128));
    assert!(!r634ld_4df9c0_cell_ok(-128, 0));
    assert!(!r634ld_4df9c0_cell_ok(0, 144));
}

// ---------------------------------------------------------------------------
// 4E5DE0 -- list navigation
// ---------------------------------------------------------------------------

pub const R634LD_4E5DE0_NOW: u32 = 0x009E_6D54;
pub const R634LD_4E5DE0_MENU: u32 = 0x0072_B5B8;
pub const R634LD_4E5DE0_INDEX: u32 = 152;
pub const R634LD_4E5DE0_ROW: u32 = 150;
pub const R634LD_4E5DE0_VISIBLE: u32 = 142;
pub const R634LD_4E5DE0_LAST: u32 = 154;
pub const R634LD_4E5DE0_TOGGLE_INDEX: u32 = 156;
pub const R634LD_4E5DE0_TOGGLE_BYTE: u32 = 158;
pub const R634LD_4E5DE0_REPEAT: u32 = 160;
pub const R634LD_4E5DE0_CALLBACK: u32 = 168;
pub const R634LD_4E5DE0_REPEAT_GAP: u32 = 125;

pub fn r634ld_4e5de0_up(index: i32, row: i32) -> (i32, i32) {
    if index > 0 {
        (index - 1, row)
    } else if row > 0 {
        (0, row - 1)
    } else {
        (0, 0)
    }
}

pub fn r634ld_4e5de0_down(index: i32, row: i32, visible: i32, count: i32) -> (i32, i32) {
    let next = index + 1;
    if next >= count {
        (index, row)
    } else if next >= visible {
        (index, row + 1)
    } else {
        (next, row)
    }
}

pub fn r634ld_4e5de0_page_down(row: i32, visible: i32, count: i32) -> i32 {
    let r = row + visible;
    if r >= count {
        (count - visible).max(0)
    } else {
        r
    }
}

/// Key 13 selection change: returns (new_index, toggles_byte) when hit == current.
pub fn r634ld_4e5de0_selection(current: i32, hit: i32) -> (i32, bool) {
    if hit == current {
        (current, true)
    } else {
        (hit, false)
    }
}

/// Repeat gate: last==0 arms; a second press within 125 ticks clears and fires.
pub fn r634ld_4e5de0_repeat(last: u32, now: u32) -> (u32, bool) {
    if last == 0 {
        (now, false)
    } else if last.wrapping_add(R634LD_4E5DE0_REPEAT_GAP) >= now {
        (0, true)
    } else {
        (now, false)
    }
}

#[test]
fn r634ld_4e5de0() {
    r634ld_assert_all("sub_4E5DE0.code", 0x89555651);
    assert_eq!(
        r634ld_obs("sub_4E5DE0.now"),
        [4066, 3960, 3962, 4527, 4527, 2328, 5712]
    );
    r634ld_assert_all("sub_4E5DE0.menu", 0);
    assert_eq!(r634ld_4e5de0_up(3, 0), (2, 0));
    assert_eq!(r634ld_4e5de0_up(0, 2), (0, 1));
    assert_eq!(r634ld_4e5de0_up(0, 0), (0, 0));
    assert_eq!(r634ld_4e5de0_down(1, 0, 10, 20), (2, 0));
    assert_eq!(r634ld_4e5de0_down(9, 0, 10, 20), (9, 1));
    assert_eq!(r634ld_4e5de0_down(19, 0, 10, 20), (19, 0));
    assert_eq!(r634ld_4e5de0_page_down(0, 10, 20), 10);
    assert_eq!(r634ld_4e5de0_page_down(15, 10, 20), 10);
    assert_eq!(r634ld_4e5de0_selection(4, 4), (4, true));
    assert_eq!(r634ld_4e5de0_selection(4, 6), (6, false));
    assert_eq!(r634ld_4e5de0_repeat(0, 100), (100, false));
    assert_eq!(r634ld_4e5de0_repeat(100, 200), (0, true));
    assert_eq!(r634ld_4e5de0_repeat(100, 225), (0, true));
    assert_eq!(r634ld_4e5de0_repeat(100, 226), (226, false));
}

// ---------------------------------------------------------------------------
// 440B50 -- AI steering
// ---------------------------------------------------------------------------

pub const R634LD_440B50_REV: u32 = 0x007C_4CF0;
pub const R634LD_440B50_TICK2: u32 = 0x0085_3B2C;
pub const R634LD_440B50_LAP: u32 = 0x0065_A9D0;
pub const R634LD_440B50_LUT_A: u32 = 0x005B_0460;
pub const R634LD_440B50_LUT_B: u32 = 0x005B_0480;
pub const R634LD_440B50_LUT_LEN: usize = 7;
pub const R634LD_440B50_COUNTER: u32 = 0x0066_0F80;
pub const R634LD_440B50_OFFSET: u32 = 0x0066_0F88;
pub const R634LD_440B50_INDEX: u32 = 0x0066_0F90;
pub const R634LD_440B50_EDGE: u32 = 0x0059_2AEA;
pub const R634LD_440B50_EDGE2: u32 = 0x0059_2AEE;
pub const R634LD_440B50_SLOPE: u32 = 0x0059_2AF2;
pub const R634LD_440B50_CAP: u32 = 0x0059_2AF6;
pub const R634LD_440B50_LIFT: u32 = 0x0059_2AFA;

pub fn r634ld_440b50_wrap(cur: i32, dir: i32, lap: i32) -> i32 {
    let mut v = cur + dir;
    if v < 0 {
        v += lap;
    } else if v >= lap {
        v -= lap;
    }
    v
}

/// First index whose LUT value is >= value; 7 when none.
pub fn r634ld_440b50_lut_index(value: f32, lut: &[f32; 7]) -> usize {
    let mut i = 0;
    while i < 7 {
        if value <= lut[i] {
            break;
        }
        i += 1;
    }
    i
}

/// Correction spin based on residual; positive direction uses +3/+5/+7,
/// negative direction uses -3 or -5 at/below -8.
pub fn r634ld_440b50_correction(residual: f32, positive: bool) -> i32 {
    if positive {
        if residual >= 15.0 {
            7
        } else if residual >= 3.0 {
            5
        } else {
            3
        }
    } else if residual <= -8.0 {
        -5
    } else {
        -3
    }
}

pub fn r634ld_440b50_interp(counter: i32, den: i32, start: f32, end: f32) -> f32 {
    if den == 0 {
        start
    } else {
        (counter as f32 / den as f32) * (end - start) + start
    }
}

/// Downward offset: base - min(cap, dist * slope).
pub fn r634ld_440b50_hover(dist: f32, slope: f32, cap: f32, base: f32) -> f32 {
    let d = dist * slope;
    let sub = if d <= cap { d } else { 3.5 };
    base - sub
}

#[test]
fn r634ld_440b50() {
    r634ld_assert_all("sub_440B50.code", 0x56525153);
    r634ld_assert_all("sub_440B50.rev", 0);
    r634ld_assert_all("sub_440B50.tick2", 0);
    let lap = r634ld_obs("sub_440B50.lap")[0] as i32;
    assert_eq!(lap, 1087);
    let lut0 = r634ld_f32(r634ld_obs("sub_440B50.lut0")[0]);
    let lut1 = r634ld_f32(r634ld_obs("sub_440B50.lut1")[0]);
    let lut6 = r634ld_f32(r634ld_obs("sub_440B50.lut6")[0]);
    assert_eq!((lut0, lut1, lut6), (4.0, 10.0, 112.0));
    assert_eq!(r634ld_f32(r634ld_obs("sub_440B50.lutb0")[0]), -140.0);
    assert_eq!(r634ld_obs("sub_440B50.cnt")[0], 0);
    assert_eq!(r634ld_obs("sub_440B50.pos")[0], 0);
    assert_eq!(r634ld_obs("sub_440B50.idx")[0], 0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_440B50.e1")[0]), -5.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_440B50.e2")[0]), -8.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_440B50.e3")[0]), 0.25);
    assert_eq!(r634ld_f32(r634ld_obs("sub_440B50.e4")[0]), 3.5);
    assert_eq!(r634ld_f32(r634ld_obs("sub_440B50.e5")[0]), 5.0);
    assert_eq!(r634ld_440b50_wrap(0, -1, lap), 1086);
    assert_eq!(r634ld_440b50_wrap(1086, 1, lap), 0);
    assert_eq!(r634ld_440b50_wrap(50, 1, lap), 51);
    let lut = [4.0f32, 10.0, 20.0, 40.0, 60.0, 84.0, 112.0];
    assert_eq!(r634ld_440b50_lut_index(0.0, &lut), 0);
    assert_eq!(r634ld_440b50_lut_index(4.0, &lut), 0);
    assert_eq!(r634ld_440b50_lut_index(4.1, &lut), 1);
    assert_eq!(r634ld_440b50_lut_index(112.0, &lut), 6);
    assert_eq!(r634ld_440b50_lut_index(113.0, &lut), 7);
    assert_eq!(r634ld_440b50_correction(16.0, true), 7);
    assert_eq!(r634ld_440b50_correction(3.0, true), 5);
    assert_eq!(r634ld_440b50_correction(0.0, true), 3);
    assert_eq!(r634ld_440b50_correction(-8.0, false), -5);
    assert_eq!(r634ld_440b50_correction(-1.0, false), -3);
    assert_eq!(r634ld_440b50_interp(1, 4, 10.0, 18.0), 12.0);
    assert_eq!(r634ld_440b50_hover(100.0, 0.25, 3.5, 5.0), 1.5);
    assert_eq!(r634ld_440b50_hover(1000.0, 0.25, 3.5, 5.0), 1.5);
    assert_eq!(r634ld_440b50_hover(4.0, 0.25, 3.5, 5.0), 4.0);
}

// ---------------------------------------------------------------------------
// 436430 -- race actor draw pass
// ---------------------------------------------------------------------------

pub const R634LD_436430_NEXT: u32 = 0x0082_8FD8;
pub const R634LD_436430_BASE: u32 = 0x0082_8FD0;
pub const R634LD_436430_SIZE: u32 = 0x0082_8FD4;
pub const R634LD_436430_ACTORS: u32 = 0x0066_1A60;
pub const R634LD_436430_ACTOR_TABLE: u32 = 0x0066_1A88;
pub const R634LD_436430_LIMIT: u32 = 0x0065_5B9C;
pub const R634LD_436430_OBS: u32 = 0x0068_1DD8;
pub const R634LD_436430_OBS_TABLE: u32 = 0x0068_1DD4;
pub const R634LD_436430_ALPHA_SCALE: u32 = 0x0059_28B9;
pub const R634LD_436430_CAMERA: u32 = 0x005E_05B4;
pub const R634LD_436430_CAM_STRIDE: usize = 378;
pub const R634LD_436430_ITEM: usize = 28;
pub const R634LD_436430_DIST2: u32 = 1_185_925_120;

pub fn r634ld_436430_bump(next: u32, count: u32) -> u32 {
    (next.wrapping_add(R634LD_436430_ITEM as u32 * count + 31)) & !0x1F
}

pub fn r634ld_436430_fits(next: u32, base: u32, size: u32) -> bool {
    next.wrapping_sub(base) <= size
}

pub fn r634ld_436430_in_range(dx: f32, dz: f32) -> bool {
    dx * dx + dz * dz <= f32::from_bits(R634LD_436430_DIST2)
}

pub fn r634ld_436430_alpha(index: usize, count: usize, scale: f32) -> f32 {
    if count == 0 {
        1.0
    } else {
        1.0 - index as f32 / count as f32 * scale
    }
}

/// Lap gate: very close or beyond limit-2 laps, or an explicit link, passes.
pub fn r634ld_436430_lap_gate(diff: i32, limit: i32, linked: bool) -> bool {
    diff < 3 || diff > limit - 2 || linked
}

/// Actor passes for a8: a8, a8+1, 7, 8, 9, and extra 6 when a8 == 4.
pub fn r634ld_436430_pass_list(a8: u8) -> Vec<u8> {
    let mut v = vec![a8, a8 + 1, 7, 8, 9];
    if a8 == 4 {
        v.push(6);
    }
    v
}

#[test]
fn r634ld_436430() {
    r634ld_assert_all("sub_436430.code", 0x89555756);
    let next = r634ld_obs("sub_436430.next")[0];
    let base = r634ld_obs("sub_436430.base")[0];
    let size = r634ld_obs("sub_436430.size")[0];
    assert_eq!(size, 8_388_508);
    assert!(next > base);
    assert!(r634ld_436430_fits(next, base, size));
    assert_eq!(r634ld_obs("sub_436430.racers")[0], 8);
    assert_eq!(r634ld_obs("sub_436430.actor0")[0], 6_692_248);
    assert_eq!(r634ld_obs("sub_436430.lim")[0], 135);
    assert_eq!(r634ld_obs("sub_436430.obs")[0], 0);
    assert_eq!(r634ld_obs("sub_436430.obs0")[0], 0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_436430.scale")[0]), 0.75);
    assert_eq!(r634ld_obs("sub_436430.cam0")[0], 35);
    assert_eq!(r634ld_436430_bump(0, 0), 0);
    assert_eq!(r634ld_436430_bump(1, 0), 32);
    assert_eq!(r634ld_436430_bump(0, 1), 32);
    assert_eq!(r634ld_436430_bump(100, 8), (100 + 224 + 31) & !31);
    assert!(r634ld_436430_fits(100, 50, 50));
    assert!(!r634ld_436430_fits(101, 50, 50));
    let r2 = f32::from_bits(R634LD_436430_DIST2);
    assert!(r634ld_436430_in_range(0.0, 0.0));
    assert!(r634ld_436430_in_range(r2.sqrt() * 0.999, 0.0));
    assert!(!r634ld_436430_in_range(r2.sqrt() * 1.001, 0.0));
    assert_eq!(r634ld_436430_alpha(0, 8, 0.75), 1.0);
    assert_eq!(r634ld_436430_alpha(4, 8, 0.75), 0.625);
    assert_eq!(r634ld_436430_alpha(7, 8, 0.75), 0.34375);
    assert!(r634ld_436430_lap_gate(2, 135, false));
    assert!(r634ld_436430_lap_gate(134, 135, false));
    assert!(!r634ld_436430_lap_gate(50, 135, false));
    assert!(r634ld_436430_lap_gate(50, 135, true));
    assert_eq!(r634ld_436430_pass_list(4), vec![4, 5, 7, 8, 9, 6]);
    assert_eq!(r634ld_436430_pass_list(0), vec![0, 1, 7, 8, 9]);
}

// ---------------------------------------------------------------------------
// 433950 -- track vertex light accumulate
// ---------------------------------------------------------------------------

pub const R634LD_433950_TABLE: u32 = 0x005E_05B4;
pub const R634LD_433950_STRIDE: usize = 378;
pub const R634LD_433950_COUNT_OFF: usize = 0;
pub const R634LD_433950_REC_PTR_WORD: usize = 11;
pub const R634LD_433950_REC_BYTES: usize = 13;
pub const R634LD_433950_VERTEX_BYTES: usize = 28;
pub const R634LD_433950_LIGHT_PTR: u32 = 0x0065_5B94;
pub const R634LD_433950_FLAG_MASK: u8 = 0x20;

pub fn r634ld_433950_max3(dst: [u8; 3], src: [u8; 3]) -> [u8; 3] {
    [dst[0].max(src[0]), dst[1].max(src[1]), dst[2].max(src[2])]
}

pub fn r634ld_433950_merge(word6: u16, dst: [u8; 3], src: [u8; 3]) -> [u8; 3] {
    if word6 == 0 {
        r634ld_433950_max3(dst, src)
    } else {
        dst
    }
}

/// Process a record only when the vertex depth is at/below the light limit
/// and none of the four corner flag bytes has bit 0x20 set.
pub fn r634ld_433950_process(v_depth: f32, limit: f32, corner_flags: [u8; 4]) -> bool {
    let any = corner_flags
        .iter()
        .any(|&f| f & R634LD_433950_FLAG_MASK != 0);
    v_depth <= limit && !any
}

#[test]
fn r634ld_433950() {
    r634ld_assert_all("sub_433950.code", 0xE5895551);
    assert_eq!(r634ld_obs("sub_433950.ent0")[0], 35);
    assert_eq!(r634ld_obs("sub_433950.ent1")[0], 4);
    let ptr = r634ld_obs("sub_433950.ptr");
    assert_eq!(ptr[0], 96_999_200);
    assert_eq!(ptr[5], 0);
    assert_eq!(ptr[6], 52_893_472);
    let lim = r634ld_obs("sub_433950.lim");
    assert_eq!(lim[0], 6_642_260);
    assert_eq!(lim[2], 6_642_340);
    assert_eq!(r634ld_433950_max3([1, 9, 3], [7, 2, 3]), [7, 9, 3]);
    assert_eq!(r634ld_433950_merge(0, [1, 2, 3], [9, 0, 4]), [9, 2, 4]);
    assert_eq!(r634ld_433950_merge(1, [1, 2, 3], [9, 0, 4]), [1, 2, 3]);
    assert!(r634ld_433950_process(100.0, 101.0, [0, 0, 0, 0]));
    assert!(!r634ld_433950_process(102.0, 101.0, [0, 0, 0, 0]));
    assert!(!r634ld_433950_process(100.0, 101.0, [0, 0x20, 0, 0]));
    assert!(!r634ld_433950_process(100.0, 101.0, [0, 0, 0, 0x20]));
}

// ---------------------------------------------------------------------------
// 468680 -- dialog layout
// ---------------------------------------------------------------------------

pub const R634LD_468680_WIDTH: u32 = 0x0068_4A3C;
pub const R634LD_468680_HEIGHT: u32 = 0x0068_4A40;
pub const R634LD_468680_LEFT: u32 = 0x0068_4A2C;
pub const R634LD_468680_TOP: u32 = 0x0068_4A30;
pub const R634LD_468680_COUNT: u32 = 0x0068_4A44;
pub const R634LD_468680_ITEMS: u32 = 0x0068_4A54;
pub const R634LD_468680_ITEM_BYTES: usize = 280;
pub const R634LD_468680_ROW_HEIGHT: u32 = 20;
pub const R634LD_468680_MARGIN: u32 = 20;
pub const R634LD_468680_FN0: u32 = 0x0068_6034;
pub const R634LD_468680_FN1: u32 = 0x0068_6038;
pub const R634LD_468680_ZERO: u32 = 0x0068_603C;
pub const R634LD_468680_ROW_STRIDE_WORDS: usize = 70;
pub const R634LD_468680_BUTTON_GAP: u32 = 10;
pub const R634LD_468680_BUTTON_GAP_Y: u32 = 8;

pub fn r634ld_468680_row_y(row: u32, top: u32) -> u32 {
    R634LD_468680_ROW_HEIGHT * row + top + R634LD_468680_MARGIN
}

pub fn r634ld_468680_center_x(left: u32, width: u32, text_half: u32) -> u32 {
    left + (width >> 1) - text_half
}

pub fn r634ld_468680_button_left(left: u32) -> u32 {
    left + R634LD_468680_BUTTON_GAP
}

pub fn r634ld_468680_button_right(right: u32, w: u32) -> u32 {
    right - R634LD_468680_BUTTON_GAP - w
}

pub fn r634ld_468680_button_bottom(bottom: u32, h: u32) -> u32 {
    bottom - R634LD_468680_BUTTON_GAP_Y - h
}

pub fn r634ld_468680_edit_flag(first_byte: u8) -> u16 {
    (first_byte != 0) as u16
}

#[test]
fn r634ld_468680() {
    r634ld_assert_all("sub_468680.code", 0x56525153);
    for l in [
        "sub_468680.w",
        "sub_468680.h",
        "sub_468680.x",
        "sub_468680.y",
        "sub_468680.count",
        "sub_468680.fn0",
        "sub_468680.fn1",
        "sub_468680.items",
        "sub_468680.zero",
    ] {
        r634ld_assert_all(l, 0);
    }
    assert_eq!(r634ld_468680_row_y(0, 165), 185);
    assert_eq!(r634ld_468680_row_y(5, 165), 285);
    assert_eq!(r634ld_468680_center_x(180, 280, 50), 270);
    assert_eq!(r634ld_468680_button_left(180), 190);
    assert_eq!(r634ld_468680_button_right(460, 80), 370);
    assert_eq!(r634ld_468680_button_bottom(315, 20), 287);
    assert_eq!(r634ld_468680_edit_flag(0), 0);
    assert_eq!(r634ld_468680_edit_flag(1), 1);
    assert_eq!(R634LD_468680_ITEM_BYTES, R634LD_468680_ROW_STRIDE_WORDS * 4);
}

// ---------------------------------------------------------------------------
// 4C3B10 -- race event pool config
// ---------------------------------------------------------------------------

pub const R634LD_4C3B10_SEL: u32 = 0x005B_9D80;
pub const R634LD_4C3B10_SCALE: u32 = 0x0059_8CCC;
pub const R634LD_4C3B10_BIAS: u32 = 0x0059_8CD0;
/// Float stored at `R634LD_4C3B10_BIAS`: 0xC2480000 = -50.0 in all 7 dumps.
pub const R634LD_4C3B10_BIAS_F32: f32 = f32::from_bits(0xC248_0000);
pub const R634LD_4C3B10_VEC: u32 = 0x005B_A268;
pub const R634LD_4C3B10_CAM: u32 = 0x005C_3A30;
pub const R634LD_4C3B10_FLAG: u32 = 0x007C_4CFC;
pub const R634LD_4C3B10_EVENTS: u32 = 0x007C_4DD0;
pub const R634LD_4C3B10_EVENT_STRIDE: usize = 28;
pub const R634LD_4C3B10_ROLL_MOD: u32 = 51;
pub const R634LD_4C3B10_PICK_HI: i32 = 67;
pub const R634LD_4C3B10_PICK_LO: i32 = 34;
pub const R634LD_4C3B10_VEC_DWORDS: usize = 7;

/// Pool choice in argument order [pool0(sel=2), pool1(sel=1), pool2(sel=0)]:
/// roll>67 picks pool2, else roll>34 picks pool1, else pool0;
/// when the chosen pool is empty walk 5B9D80 and map 0->pool2, 1->pool1, 2->pool0.
pub fn r634ld_4c3b10_choice(pick: i32, lens: [usize; 3], sel: [u32; 3]) -> usize {
    if pick > R634LD_4C3B10_PICK_HI && lens[2] > 0 {
        return 2;
    }
    if pick > R634LD_4C3B10_PICK_LO && lens[1] > 0 {
        return 1;
    }
    if lens[0] > 0 {
        return 0;
    }
    for &s in &sel {
        let p = match s {
            0 => 2,
            1 => 1,
            _ => 0,
        };
        if lens[p] > 0 {
            return p;
        }
    }
    0
}

pub fn r634ld_4c3b10_scaled(a: f32, b: f32, c: f32, scale: f32) -> (f32, f32, f32) {
    (a * scale, b * scale, c * scale)
}

/// Valid when the cast integer `trunc(roll + middle + bias)` lies within
/// `[low, high]`; the decompiled do-while compares that integer to both bounds.
pub fn r634ld_4c3b10_roll_ok(roll: f32, low: f32, middle: f32, high: f32) -> bool {
    let v = (roll + middle + R634LD_4C3B10_BIAS_F32).trunc();
    v >= low && v <= high
}

#[test]
fn r634ld_4c3b10() {
    r634ld_assert_all("sub_4C3B10.code", 0x55575651);
    assert_eq!(r634ld_obs("sub_4C3B10.s0"), [1, 1, 1, 1, 1, 1, 1]);
    assert_eq!(r634ld_obs("sub_4C3B10.s1"), [2, 2, 2, 2, 2, 2, 2]);
    r634ld_assert_all("sub_4C3B10.s2", 0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4C3B10.scale")[0]), 100.0);
    assert_eq!(
        r634ld_f32(r634ld_obs("sub_4C3B10.bias")[0]),
        R634LD_4C3B10_BIAS_F32
    );
    assert_eq!(r634ld_f32(r634ld_obs("sub_4C3B10.v0")[0]), 1.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4C3B10.v1")[0]), 0.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4C3B10.v2")[0]), 1.0);
    assert_eq!(r634ld_f32(r634ld_obs("sub_4C3B10.v3")[0]), 1.0);
    r634ld_assert_all("sub_4C3B10.cx", 0);
    r634ld_assert_all("sub_4C3B10.cy", 0);
    r634ld_assert_all("sub_4C3B10.cz", 0);
    r634ld_assert_all("sub_4C3B10.flag", 0);
    r634ld_assert_all("sub_4C3B10.ev0", 0);
    let sel = [1u32, 2, 0];
    assert_eq!(r634ld_4c3b10_choice(70, [2, 3, 4], sel), 2);
    assert_eq!(r634ld_4c3b10_choice(40, [2, 3, 4], sel), 1);
    assert_eq!(r634ld_4c3b10_choice(10, [2, 3, 4], sel), 0);
    assert_eq!(r634ld_4c3b10_choice(10, [0, 3, 4], sel), 1);
    assert_eq!(r634ld_4c3b10_choice(10, [2, 0, 0], sel), 0);
    assert_eq!(
        r634ld_4c3b10_scaled(1.0, 2.0, 3.0, 100.0),
        (100.0, 200.0, 300.0)
    );
    assert!(r634ld_4c3b10_roll_ok(50.0, 100.0, 100.0, 300.0));
    assert!(!r634ld_4c3b10_roll_ok(49.0, 100.0, 100.0, 300.0));
    assert!(!r634ld_4c3b10_roll_ok(301.0, 100.0, 100.0, 300.0));
    assert!(!r634ld_4c3b10_roll_ok(260.0, 100.0, 100.0, 300.0));
}

// ---------------------------------------------------------------------------
// 483F80 -- text entry key handling
// ---------------------------------------------------------------------------

pub const R634LD_483F80_FLAGS: u32 = 0x0072_6E78;
pub const R634LD_483F80_LEN: u32 = 0x0072_6D0C;
pub const R634LD_483F80_MODE: u32 = 0x0072_6E6C;
pub const R634LD_483F80_SEL: u32 = 0x0072_6E60;
pub const R634LD_483F80_READY: u32 = 0x0072_6E64;
pub const R634LD_483F80_LIST: u32 = 0x0072_6E68;
pub const R634LD_483F80_HOOK: u32 = 0x0072_6E9C;
pub const R634LD_483F80_COUNT: u32 = 0x0072_6CF0;
pub const R634LD_483F80_CAP: u32 = 0x0072_6D10;
pub const R634LD_483F80_CUR: u32 = 0x005B_7614;
pub const R634LD_483F80_HANDLER: u32 = 0x005B_7618;
pub const R634LD_483F80_KEY_BACKSPACE: u32 = 8;
pub const R634LD_483F80_KEY_SUBMIT: u32 = 13;
pub const R634LD_483F80_KEY_CANCEL: u32 = 27;
pub const R634LD_483F80_KEY_CLEAR: u32 = 21248;
pub const R634LD_483F80_KEY_PREV: u32 = 0x4800;
pub const R634LD_483F80_KEY_PREV_ALT: u32 = 0x4B00;
pub const R634LD_483F80_KEY_NEXT: u32 = 0x5000;
pub const R634LD_483F80_KEY_NEXT_ALT: u32 = 0x4D00;
pub const R634LD_483F80_RECTS: u32 = 0x0072_6E7C;
pub const R634LD_483F80_RECTS_ALT: u32 = 0x0072_6E8C;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R634LdEditAct {
    None,
    Prev,
    Next,
    Backspace,
    SubmitCheck,
    SubmitApply,
    Clear,
    Cancel,
    Append,
}

pub fn r634ld_483f80_action(code: u32, editing: bool, has_mode: bool) -> R634LdEditAct {
    match code {
        R634LD_483F80_KEY_PREV => {
            if has_mode {
                R634LdEditAct::Prev
            } else {
                R634LdEditAct::None
            }
        }
        R634LD_483F80_KEY_NEXT => {
            if has_mode {
                R634LdEditAct::Next
            } else {
                R634LdEditAct::None
            }
        }
        R634LD_483F80_KEY_PREV_ALT => {
            if has_mode && !editing {
                R634LdEditAct::Prev
            } else {
                R634LdEditAct::None
            }
        }
        R634LD_483F80_KEY_NEXT_ALT => {
            if has_mode && !editing {
                R634LdEditAct::Next
            } else {
                R634LdEditAct::None
            }
        }
        R634LD_483F80_KEY_BACKSPACE => R634LdEditAct::Backspace,
        R634LD_483F80_KEY_SUBMIT => {
            if !has_mode || !editing {
                R634LdEditAct::SubmitCheck
            } else {
                R634LdEditAct::SubmitApply
            }
        }
        R634LD_483F80_KEY_CANCEL => {
            if editing {
                R634LdEditAct::Clear
            } else {
                R634LdEditAct::Cancel
            }
        }
        R634LD_483F80_KEY_CLEAR => R634LdEditAct::Clear,
        _ => R634LdEditAct::Append,
    }
}

pub fn r634ld_483f80_wrap(cur: i32, delta: i32, count: i32) -> i32 {
    if count <= 0 {
        return cur;
    }
    let mut v = cur + delta;
    if v < 0 {
        v = count - 1;
    } else if v >= count {
        v = 0;
    }
    v
}

pub fn r634ld_483f80_append(cur: &str, cap: usize, ch: u8) -> String {
    let mut v = cur.as_bytes().to_vec();
    if v.len() < cap {
        v.push(ch);
    }
    String::from_utf8_lossy(&v).into_owned()
}

pub fn r634ld_483f80_backspace(cur: &str) -> String {
    let mut v = cur.as_bytes().to_vec();
    if !v.is_empty() {
        v.pop();
    }
    String::from_utf8_lossy(&v).into_owned()
}

#[test]
fn r634ld_483f80() {
    r634ld_assert_all("sub_483F80.code", 0x56525153);
    r634ld_assert_all("sub_483F80.flags", 0);
    r634ld_assert_all("sub_483F80.len", 0);
    r634ld_assert_all("sub_483F80.mode", 0);
    r634ld_assert_all("sub_483F80.sel", 0);
    r634ld_assert_all("sub_483F80.ready", 0);
    r634ld_assert_all("sub_483F80.list", 0);
    r634ld_assert_all("sub_483F80.hook", 0);
    r634ld_assert_all("sub_483F80.count", 5);
    r634ld_assert_all("sub_483F80.cap", 0);
    r634ld_assert_all("sub_483F80.cur", 0);
    r634ld_assert_eq_bits("sub_483F80.w", [365, 365, 365, 365, 365, 359, 56]);
    r634ld_assert_eq_bits("sub_483F80.h", [460, 460, 460, 460, 460, 202, 103]);
    for l in [
        "sub_483F80.r0",
        "sub_483F80.r1",
        "sub_483F80.r2",
        "sub_483F80.r3",
        "sub_483F80.r4",
        "sub_483F80.r5",
        "sub_483F80.r6",
        "sub_483F80.r7",
    ] {
        r634ld_assert_all(l, 0);
    }
    assert_eq!(
        r634ld_483f80_action(8, false, true),
        R634LdEditAct::Backspace
    );
    assert_eq!(
        r634ld_483f80_action(13, false, true),
        R634LdEditAct::SubmitCheck
    );
    assert_eq!(
        r634ld_483f80_action(13, true, true),
        R634LdEditAct::SubmitApply
    );
    assert_eq!(r634ld_483f80_action(27, true, true), R634LdEditAct::Clear);
    assert_eq!(r634ld_483f80_action(27, false, true), R634LdEditAct::Cancel);
    assert_eq!(
        r634ld_483f80_action(21248, true, true),
        R634LdEditAct::Clear
    );
    assert_eq!(
        r634ld_483f80_action(0x4800, false, true),
        R634LdEditAct::Prev
    );
    assert_eq!(
        r634ld_483f80_action(0x4800, false, false),
        R634LdEditAct::None
    );
    assert_eq!(
        r634ld_483f80_action(0x5000, false, true),
        R634LdEditAct::Next
    );
    assert_eq!(
        r634ld_483f80_action(0x4B00, true, true),
        R634LdEditAct::None
    );
    assert_eq!(
        r634ld_483f80_action(0x4D00, false, true),
        R634LdEditAct::Next
    );
    assert_eq!(
        r634ld_483f80_action(0x41, false, true),
        R634LdEditAct::Append
    );
    assert_eq!(r634ld_483f80_wrap(4, 1, 5), 0);
    assert_eq!(r634ld_483f80_wrap(0, -1, 5), 4);
    assert_eq!(r634ld_483f80_wrap(2, 1, 5), 3);
    assert_eq!(r634ld_483f80_wrap(2, 1, 0), 2);
    assert_eq!(r634ld_483f80_append("abc", 5, b'd'), "abcd");
    assert_eq!(r634ld_483f80_append("abcd", 4, b'e'), "abcd");
    assert_eq!(r634ld_483f80_append("", 0, b'a'), "");
    assert_eq!(r634ld_483f80_backspace("abcd"), "abc");
    assert_eq!(r634ld_483f80_backspace(""), "");
}

#[test]
fn r634ld_table() {
    assert_eq!(R634LD_FUNCS.len(), 24);
    let mut total = 0u32;
    let mut seen = std::collections::BTreeSet::new();
    for f in R634LD_FUNCS {
        assert_eq!(f.name.len(), 10, "{}", f.name);
        assert!(seen.insert(f.ea), "duplicate ea {:08X}", f.ea);
        assert_eq!(f.sha256.len(), 64);
        total += f.size as u32;
    }
    assert_eq!(total, R634LD_TOTAL_BYTES);
    let mut labels = std::collections::BTreeSet::new();
    for o in R634LD_OBS {
        assert!(labels.insert(o.label), "duplicate obs {}", o.label);
    }
    assert_eq!(R634LD_OBS.len(), 238);
    r634ld_assert_all("sub_4A5220.sort", 1);
}
