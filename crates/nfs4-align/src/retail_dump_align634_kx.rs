//! Round 634 Batch KX -- dump-numeric alignment of 24 functions (704..819 B).
//!
//! Evidence is restricted to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! state extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All 24 code ranges are byte-identical in 7/7 dumps (18832 bytes total).
//! `R634KX_OBS` holds the observed value in each of the seven dumps, in `R634KX_DUMPS`
//! order; the constant tables and tests below are table-driven over those values.

#![allow(dead_code)]

pub const R634KX_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R634KxFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R634KX_FUNCS: [R634KxFn; 24] = [
    R634KxFn {
        name: "sub_48FB30",
        ea: 0x0048_FB30,
        size: 704,
        sha256: "5a232f31993aa30e14e7c71d979bf80eb10d9d616209b6be5feb5c5a24c33f36",
        fnv64: 0x9A1CDF4601E472EC,
        semantic: "mode-gated opponent/gamelevel menu: ctx+92=530080(a2); mode 1|2 enables gamelevel1/2 and font 530080, mode 3 enables pursuit rows and Bu/Ca flags; subtitle buf 729200 = '<A> - <B>'; row flag byte8 |=0x80 when disabled; tail 48FA30",
        test: "r634kx_48fb30",
    },
    R634KxFn {
        name: "sub_4EFB80",
        ea: 0x004E_FB80,
        size: 712,
        sha256: "77dc7bfa9eee2e55677171bf0fb0c1ded1cdce37d33cd4ba507d6e9d008ba9e5",
        fnv64: 0x6B248ED06882C992,
        semantic: "sprite load: 548540 then 4EF280('%s.fce'); when obj[4]==1 && 547DE0(): '%s00.tga' + 4EF920, else '%s.art' + 4EF730; palette colour = dword obj[521+v19%obj[520]]; null frees 545B30 else error 4EFE50",
        test: "r634kx_4efb80",
    },
    R634KxFn {
        name: "sub_571D80",
        ea: 0x0057_1D80,
        size: 714,
        sha256: "55b8fb8298067587c97a65688b0937a6747d385f1dd4e1b6e86cff6bc39f86b5",
        fnv64: 0xD91B4B0ECF69A70F,
        semantic: "protocol encode: a2!=0 != a1[43]!=0 return 0; a2 copies 5 dwords to a1[9..13]; direct path when a1[7]!=0 && 5572A0(a1,0): callback(1,a1+14) then callback(0, entry) for set bits of (table+80) with count (table+132)-1 stride 100; else 20-dword seed at 570650, 5708F0(...,172), emit per set bit of seed[2], 31-bit loop",
        test: "r634kx_571d80",
    },
    R634KxFn {
        name: "sub_4673B0",
        ea: 0x0046_73B0,
        size: 738,
        sha256: "ece42549010466dccb318b41fa34c7d549d5bd2cfa15ab8a046d49c896b3b603",
        fnv64: 0x4251F7EB32599006,
        semantic: "download UI by 826080(&cur,&total): 0 init / 1 verify / 2 check / 3 'Downloading Updates %d/%d...' 100*cur/total / 4 install 100 / 5 100 + 826074(0) + 686040() / 7 825820=4, 466D50(), return 10; 8..10/default set err ptr 683444, 481E40(0); 7C3C10 clears 683A28",
        test: "r634kx_4673b0",
    },
    R634KxFn {
        name: "sub_48D5C0",
        ea: 0x0048_D5C0,
        size: 743,
        sha256: "4a10bb6ecd0bbc2bd6b08b64075a4245658a5abf65ca5d91895fc04f22004354",
        fnv64: 0x611E444E440BEA02,
        semantic: "settings snapshot: 7C4BEC==1 picks 7C3DC8 else 7C3D68; copies 728B18/14; 728B1C 0/5/>0 -> slots {4,2,22}; 728B20 0/3/>0 -> {5,3,20}; 728B38 -> 7,23=v-1; 728B28 -> 4DDF90(slot18,v-1,1) else (slot18,slot19,0); flag504&0x20 selects 10=(728B30!=0) else 9=(728B2C!=0); 728B34 -> 12,21=v-1; !classic slot6=(728B24!=0); node *==6 && 47ED80(...,'PshudCancel',..) copies 728B3C table into snapshot",
        test: "r634kx_48d5c0",
    },
    R634KxFn {
        name: "sub_4077A0",
        ea: 0x0040_77A0,
        size: 767,
        sha256: "9817dabbdd8a02ed7778c85c72da01df58439edb36ec7c567ded351a036abf68",
        fnv64: 0x6A8FE551C44CA23C,
        semantic: "vehicle state machine (+648): 1 return; 2 probe 406C00 & flag (5CD09C+4*id+1)&2 -> state3 else subsystem calls; 3 +672=30.0, 407040/70A0/62D0/67A0 -> state2/4; 4 sets 100.0/50.0/10.0, 4059A0 -> 3 else 405790; 5 +672=5.0 +684=34.0, 496|=2 if 7C4CF8|CFC, ->4 at +220>=dbl_591227; 6/8 +688=0; 7/default +688=0, **(*+664)!=1 -> +660=853B5C ->5",
        test: "r634kx_4077a0",
    },
    R634KxFn {
        name: "sub_4549C0",
        ea: 0x0045_49C0,
        size: 772,
        sha256: "f87e06a7203ec37846b6eeb3e3c05d21ba2eb94088ab3f7007036faa130d8806",
        fnv64: 0x37233A99E3ECA528,
        semantic: "tri flag merge: OR/AND byte+20 over 3-vertex triples; AND==0 && OR!=0 -> 454CD0(a3, vertex[a4[1]]) per tri; both zero -> alpha = 0.88*(1-float12)+0.2 when char15>=0 && float12<=1.0 else 0.0 stored at +8, tail dword_9E7FC4(a1,a2,a4)",
        test: "r634kx_4549c0",
    },
    R634KxFn {
        name: "sub_51A9D0",
        ea: 0x0051_A9D0,
        size: 773,
        sha256: "a3d8b11dd21953995d2679864c8811a673f4c101763c1c9752539abf6ec88019",
        fnv64: 0xAEE8307197FF5F56,
        semantic: "label layout: defaults +100..+120 (UDA3,UDA4,UDA5,DDA1,DDA2,DDA5); copy a1 words 12/14/88/90 to 150/148/152/154; 5346E0 measures -> words 132/136/134/138/142/140 clamped>=0; measured nonzero sets src 152/154 or 160/162 from probe +4/+6; word88 default 152; word90 default 162+154+180; word158=12; word156=90+14-probe6; 160=88; 162=90",
        test: "r634kx_51a9d0",
    },
    R634KxFn {
        name: "sub_499910",
        ea: 0x0049_9910,
        size: 784,
        sha256: "36211da65937ff85e693fd870115a3ebf9da02ff13d569e1a29f15719cba6b1f",
        fnv64: 0x8FD1E5D2EDD70E59,
        semantic: "race-type menu: 7C4BEC>1 && 82650E && 826518 -> 72AE18=530080(1), 481E40(...512), 826512=0; 82651C==2 -> 82650E=1, 826518=0, 517360 else 4FBAE0; 52C4F0()==0 -> 'RaceNow' flags|=1, 7C4D3C=0; need 72B350..36C nonnull; word+236 (72B350:+166) !=3 -> 2; flags |=1; 72AF24 switch sets field=1 & flags&=~1: 0 -> 72B368(mode3) else 72B350, 1 -> 72B35C(mode3) else 72B360, 2 -> 72B36C, 3 -> 72B364 when mode in {1,4}",
        test: "r634kx_499910",
    },
    R634KxFn {
        name: "sub_4AA640",
        ea: 0x004A_A640,
        size: 785,
        sha256: "edc9edb10e226e66a14c5ed585fda2fc7f75ed413e9614c44a273202073af691",
        fnv64: 0x3C374DB67220ADB7,
        semantic: "assist menu: mode==3 && 7C4BEC==0 -> copassist1/2 &=0x7E, braking/collision/traction pairs |=1/0x81; mode 1|2 -> every pair |=1/0x81; else copassist1/2 |=1/0x81, braking/collision/traction &=0x7E",
        test: "r634kx_4aa640",
    },
    R634KxFn {
        name: "sub_57E560",
        ea: 0x0057_E560,
        size: 804,
        sha256: "daa4f4b7d4792cf9443604a70093838ad91860daaf961be3a7d09339147047f4",
        fnv64: 0xB417059FF000DD3B,
        semantic: "4x4 block expand: a=word(a3-2)>>16, b=word(a3)>>16; a<=b one average colour, else two weighted 2/3 a+1/3 b and 1/3 a+2/3 b; selectors a3+4..7 give four 2-bit indices per row, written as 4x4 words row stride a2",
        test: "r634kx_57e560",
    },
    R634KxFn {
        name: "sub_416590",
        ea: 0x0041_6590,
        size: 805,
        sha256: "09361a6f2379793d06bb9a2d93550a4303dee4c66de4cf258e7ad6c0df0c4c7d",
        fnv64: 0x3C4CBA9D5FC0A694,
        semantic: "event emit: 5CCE24 0 -> base 8, 1 -> base 7; 4132E0(0) fail returns; word_5CCE00[2*a1[434]]=-1; a1[365]!=0 path: 413F20, random%100>50 checks, msg 72, 4133B0(0,1), 413A80(...35,*(a1[364]+488)), v29=41D060, 413F90(1,&v29), random<=50 -> 142 else 4140E0, 413330(0,1), 413DA0(a1,1), random>50 -> 73, 413330(0,0); other path emits 71/107/141/142",
        test: "r634kx_416590",
    },
    R634KxFn {
        name: "sub_4176E0",
        ea: 0x0041_76E0,
        size: 805,
        sha256: "1df45982410b323936806df6e7e2cb3d2f5e49a2bb08dc96ae61432b024e2c5f",
        fnv64: 0x6E3C57A5936B708F,
        semantic: "gait state machine (+2048): speed +1996, |err|=(+2042>>16), probes 4175F0/417570, threshold flt_591E20; s1: <=32 & probeA ->3; <=32 & |err|<=5 ->2; >32 ->4; >256 ->5; s2: <=32 & |err|<=5 & probeB ->6 else >5 ->1; s3 ->1; s4: <=256 & >=32 & probeB ->6, <32 ->1; s5: <32 & <=32 & |err|<=5 & probeB ->6 else 2, >5 ->1; s6: <=256 & |err|<=5 & |float2036|>thr ->2; else 1/5; state change to 0/1/5 writes 1716=853B5C and 5CCE28",
        test: "r634kx_4176e0",
    },
    R634KxFn {
        name: "sub_4A1BB0",
        ea: 0x004A_1BB0,
        size: 806,
        sha256: "bc904356cdbaad8b6d9ededb92e24f56be86125a729a5368a241adb69c6872f7",
        fnv64: 0xA7D3C88C4FF83F2B,
        semantic: "row list: colour 0xFF004A96 or 0xFF34F9D5 via 490430; 72B834 0 -> label at a2 + 7 rows 3..9 step15; <=1 -> label + 3 rows 18..20, label +2 rows 21..22; ==2 -> label + 7 rows 10..16, optional strstr(row0) adds 17; 49F990(...,mode) pairs",
        test: "r634kx_4a1bb0",
    },
    R634KxFn {
        name: "sub_4940B0",
        ea: 0x0049_40B0,
        size: 807,
        sha256: "2a7aa99ecdfa34ab6325fe8620b120cd0821c2e326210c899110901932839d0a",
        fnv64: 0x40E672E26631DC20,
        semantic: "widget key: flag byte8&1 -> 0; word88==2 & 4ECA00 -> 460660(a3); row 68DB34[70*k] word26!=100 & flags&0x20 -> slot18(a1+120 gi) call; key13 & word104 & 4EC990 toggles *word124, *dword132=1 return 0; key27 & *word124 -> clear, return 2; word88!=2 & *word124 & 4EC990==0 toggles; key 0x4800 -> 490620, 0x4D00/0x5000 -> 490950 after 42E0F0(36,127,a2), returns 2",
        test: "r634kx_4940b0",
    },
    R634KxFn {
        name: "sub_537C00",
        ea: 0x0053_7C00,
        size: 807,
        sha256: "312c63840cae854d4e928984d48782bcd26ab4b90e4f8b06c826584549919e53",
        fnv64: 0x76ECF0CBBDE17BB5,
        semantic: "audio pan: index a1 into 8ACED2[5*a1]>>16 != -1 and 729284==0; init 4 pairs from 5C2EB4/5C2EB8; set coords a2..a5; 469170(1,8AA5C0[3*v13]); 4 classify codes: z<0||z>=680F94 ->16, y<680F80 ->8, y>680F84 ->4, x<680F78 ->1, x>680F7C ->2; store 5C2ED0/EF0/F10/F30; 454E60",
        test: "r634kx_537c00",
    },
    R634KxFn {
        name: "sub_4AF450",
        ea: 0x004A_F450,
        size: 809,
        sha256: "7b87729ee9bb425df0b6915933b8e9730772d0c98d397ce756eb6fe19d841af5",
        fnv64: 0x60BD74F907A8ED1B,
        semantic: "listbox draw when (825D84==0||661980==0) && 480190()==0 && 4AA050(): colour = (a2?-1:0xFF34F9D5)|0xFF000000; top=max(16*word108,word44); rect x=word38,y=word40-10,x2=word38+top,y2=word40+10+word42; 4801B0(255), 4801D0(rect); label at word42/2+word12+26, word14+19 mode2; item rows from word112..limits at x=word38+10 step16 y0=word38+57, selected colour -1 else -13305387; overflow glyph ptr92 until top edge; scroll buttons 4EC990/536A10",
        test: "r634kx_4af450",
    },
    R634KxFn {
        name: "sub_4F60A0",
        ea: 0x004F_60A0,
        size: 809,
        sha256: "b72603839e570c238441f15e3b0fbe11b551fc60a7bb6e47e0f2f2c42aba0cfa",
        fnv64: 0x1D62B8120DDB7ACD,
        semantic: "vehicle drag: active if byte6!=0 && dword1140!=0; !(flag504&0x10) && float128>dbl_59A535 && dword412>10.0: v29=*(1140+516); if 1400!=0 v29*=1.0-f1400*flt_59A53D; v33=5470C0(a2,+76); if flag505&2 v29*=dbl_59A545; basis at +52..84 rotates (+20..28), x -= v29*v33 when v33>0; word420!=0 lateral damping: |basis| coeffs 0.004/0.006/0.004 or 0.004/0.006/0.002, scale x^2/z^2*flt_59A54D, applied opposite sign of +20/+28",
        test: "r634kx_4f60a0",
    },
    R634KxFn {
        name: "sub_4EE620",
        ea: 0x004E_E620,
        size: 810,
        sha256: "46e6ea23e54405bb8a4cf208ed1be3b2d488228a3facfaafc7132d5164909d02",
        fnv64: 0x1966973799356213,
        semantic: "resample RGBA -> A1RGB1555: step a4/a5, a3/a6; flips a7/a8 reverse start/step/sentinel; row 4*a4*(i*v24)+a2, col 4*(int)v25; bit15 set when alpha!=0, else R>>3|(G>>3)<<5|(B>>3)<<10; thresholds pick remap a12:<0x40, a11:<0x80, a10:<0xC4, a9: only !=255, else direct; 4EE550 remap or direct",
        test: "r634kx_4ee620",
    },
    R634KxFn {
        name: "sub_459EE0",
        ea: 0x0045_9EE0,
        size: 811,
        sha256: "6df965db64d5011e0424782c4b020c82eacc44ffd7cd25c992bc8d39c1d6791e",
        fnv64: 0x09BD463CD36E9B24,
        semantic: "bounds A: project a3/a4/a5 through 6813F4..414 + offsets 68143C/40/44 into 6813C4/C8/CC; reject if |z|>a1[38] or |x|>a1[36] or |y|>a1[37]; else velocity 681454..5C = a2[13..21]*input; anchor 681460..68 = a2[2..4] + scaled columns (a2[13]*a2[36]*a4 etc); return 1",
        test: "r634kx_459ee0",
    },
    R634KxFn {
        name: "sub_438790",
        ea: 0x0043_8790,
        size: 814,
        sha256: "d7d545fc3db1499a87efb07d18fad2716e715dd08b882c021472ef09ee83ffb7",
        fnv64: 0xD2AF9272512DDE6E,
        semantic: "chat log: count=54C344(); step from 5BCEFC..5BCF0C * dbl_592915/59291D; v7=(7C4CE4==9 && 7C4CF8==0 && 7C4CF4==0 && 4DF6E0()); start row index 7, per i: 4F7340, y+=step, 4E7B80(y), line 54C348, filter strstr, 64F9D0+12*i gets 64F9DC 3 dwords when v7 && match; '{' -> 533770 else 5334F0(3); '}' -> 5334F0(7) & |=0x40; 'wind' |=0x20; 'win2' |=0x80; stop if 82581C!=0",
        test: "r634kx_438790",
    },
    R634KxFn {
        name: "sub_45A210",
        ea: 0x0045_A210,
        size: 817,
        sha256: "5471725f7b664c66f5e4ed36a543b705d1b7c1d16761212a93395c32b3efc99a",
        fnv64: 0x141F74807A808667,
        semantic: "bounds B: project a3/a4/a5 through 681418..438 minus 681448/44C/450 into 6813C4..CC; reject if |z|>a2[38] or |x|>a2[36] or |y|>a2[37]; else velocity = -a1[13..21]*input at 681454..5C; anchor 681460..68 = a1[2..4] + column terms; return 1",
        test: "r634kx_45a210",
    },
    R634KxFn {
        name: "sub_503480",
        ea: 0x0050_3480,
        size: 817,
        sha256: "680aa0b6a2d78f29d54930ccb34431e013f6de0db6a20976fa76c28e713d0476",
        fnv64: 0x7F41D103307686FC,
        semantic: "script run: 5037C0(a3,0), pos=v13, 828620=pos; while a4-1>pos: 5031F0(a2,buf,pos,a4); buf[0]!=0 && 503160(buf,&i): word_5BD424[10*i]=1; entry 5*i: opcode=low16(dword_5BD420[5*i]) 0..3 -> 502F40(buf,dst=dword_5BD41C[5*i]+a1,size=hi16, 5BD3FC[word@entry+6]) case4 -> 503040; default skip; count unmarked off_5BD414[5*i]!=0; if >0 5032B0(a1,0); return count",
        test: "r634kx_503480",
    },
    R634KxFn {
        name: "sub_482DF0",
        ea: 0x0048_2DF0,
        size: 819,
        sha256: "c5219da7a42f942e3a4be3cc0386fbc22719848a37db33db68ac410522cea4df",
        fnv64: 0x4F6EF34C12682497,
        semantic: "panel layout: zero rect, 4800E0(a3), 4902F0(); 726BF4=v12, 726C20=a1, 726C24=a2, 726C14=4, 5B761C=-1, 726C10=1, 726E50=a4, 726E54=a3, 726E58=a5, 726E5C=a6, 726CF8=a9, 726CF0=a7, 726CF4=a8; 5B7614=clamp(a10,0,a7-1); rects 480550/480700; v41=18*a4+20; anchor 5960AB; a11 branch sets 726CFC=(int)v34 or v34-v44*k; 726EA0=(int)(v34-v40*5960C3+5960C7); 726EA4=(int)(30*a1+v35-v43*5960C3+5960CB); 726C50..5C; 4828E0, 480890, 4817A0; return a12 or result",
        test: "r634kx_482df0",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R634KxObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R634KX_OBS: [R634KxObs; 272] = [
    R634KxObs {
        label: "48FB30.code",
        ea: 0x0048FB30,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634KxObs {
        label: "48FB30.mode",
        ea: 0x007C4BF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48FB30.flag",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48FB30.ctx",
        ea: 0x005B8078,
        vals: [
            6885300, 6885300, 6885300, 6885300, 6885300, 6885300, 6885300,
        ],
    },
    R634KxObs {
        label: "48FB30.font",
        ea: 0x005B8078,
        vals: [
            96113160, 52531720, 53252616, 52662792, 52531720, 52528296, 52007432,
        ],
    },
    R634KxObs {
        label: "48FB30.title0",
        ea: 0x00729200,
        vals: [
            541412943, 541412943, 541412943, 541412943, 541412943, 541412943, 541412943,
        ],
    },
    R634KxObs {
        label: "48FB30.title1",
        ea: 0x00729204,
        vals: [
            1497451600, 1497451600, 1497451600, 1497451600, 1497451600, 1497451600, 1497451600,
        ],
    },
    R634KxObs {
        label: "48FB30.title2",
        ea: 0x00729208,
        vals: [
            757092933, 757092933, 757092933, 757092933, 757092933, 757092933, 757092933,
        ],
    },
    R634KxObs {
        label: "4EFB80.code",
        ea: 0x004EFB80,
        vals: [
            3850982737, 3850982737, 3850982737, 3850982737, 3850982737, 3850982737, 3850982737,
        ],
    },
    R634KxObs {
        label: "4EFB80.fn547DE0",
        ea: 0x00547DE0,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634KxObs {
        label: "4EFB80.fn4EF280",
        ea: 0x004EF280,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634KxObs {
        label: "4EFB80.fn548540",
        ea: 0x00548540,
        vals: [
            1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707, 1465274707,
        ],
    },
    R634KxObs {
        label: "4EFB80.fn4EF920",
        ea: 0x004EF920,
        vals: [
            3850982743, 3850982743, 3850982743, 3850982743, 3850982743, 3850982743, 3850982743,
        ],
    },
    R634KxObs {
        label: "4EFB80.fn4EF730",
        ea: 0x004EF730,
        vals: [
            3850982743, 3850982743, 3850982743, 3850982743, 3850982743, 3850982743, 3850982743,
        ],
    },
    R634KxObs {
        label: "4EFB80.fn4EFE50",
        ea: 0x004EFE50,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634KxObs {
        label: "571D80.code",
        ea: 0x00571D80,
        vals: [
            1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089,
        ],
    },
    R634KxObs {
        label: "571D80.width",
        ea: 0x005C397C,
        vals: [128, 128, 128, 128, 128, 128, 128],
    },
    R634KxObs {
        label: "571D80.seed0",
        ea: 0x00570650,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "571D80.seed1",
        ea: 0x00570654,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "571D80.seed2",
        ea: 0x00570658,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "571D80.fn5708F0",
        ea: 0x005708F0,
        vals: [
            2203408214, 2203408214, 2203408214, 2203408214, 2203408214, 2203408214, 2203408214,
        ],
    },
    R634KxObs {
        label: "4673B0.state",
        ea: 0x007C3C10,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4673B0.cur",
        ea: 0x00825820,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4673B0.errptr",
        ea: 0x00683444,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4673B0.flag",
        ea: 0x00686268,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4673B0.ctl826074",
        ea: 0x00826074,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4673B0.ctl826080",
        ea: 0x00826080,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4673B0.buf0",
        ea: 0x00683628,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4673B0.errbuf0",
        ea: 0x006833E0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4673B0.bytesa28",
        ea: 0x00683A28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4673B0.fn466D50",
        ea: 0x00466D50,
        vals: [
            1465274961, 1465274961, 1465274961, 1465274961, 1465274961, 1465274961, 1465274961,
        ],
    },
    R634KxObs {
        label: "4673B0.fn481E40",
        ea: 0x00481E40,
        vals: [
            3850982743, 3850982743, 3850982743, 3850982743, 3850982743, 3850982743, 3850982743,
        ],
    },
    R634KxObs {
        label: "48D5C0.flag",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.v14",
        ea: 0x00728B14,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.v18",
        ea: 0x00728B18,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.v1c",
        ea: 0x00728B1C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.v20",
        ea: 0x00728B20,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.v24",
        ea: 0x00728B24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.v28",
        ea: 0x00728B28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.v2c",
        ea: 0x00728B2C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.v30",
        ea: 0x00728B30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.v34",
        ea: 0x00728B34,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.v38",
        ea: 0x00728B38,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "48D5C0.snapA0",
        ea: 0x007C3DC8,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634KxObs {
        label: "48D5C0.snapA22",
        ea: 0x007C3E20,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634KxObs {
        label: "48D5C0.snapA4",
        ea: 0x007C3DD8,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634KxObs {
        label: "48D5C0.snapB0",
        ea: 0x007C3D68,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634KxObs {
        label: "48D5C0.snapB22",
        ea: 0x007C3DC0,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R634KxObs {
        label: "48D5C0.fn43C660",
        ea: 0x0043C660,
        vals: [
            2304070227, 2304070227, 2304070227, 2304070227, 2304070227, 2304070227, 2304070227,
        ],
    },
    R634KxObs {
        label: "48D5C0.tbl",
        ea: 0x0068DB34,
        vals: [4, 4, 4, 4, 4, 6, 4],
    },
    R634KxObs {
        label: "48D5C0.tbl34",
        ea: 0x0068DB78,
        vals: [
            4893824, 4893824, 4893824, 4893824, 4893824, 4896960, 4893824,
        ],
    },
    R634KxObs {
        label: "4077A0.cf8",
        ea: 0x007C4CF8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4077A0.cfc",
        ea: 0x007C4CFC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4077A0.ptr",
        ea: 0x005CD09C,
        vals: [
            153958008, 110376568, 111097464, 110507640, 110376568, 0, 109852280,
        ],
    },
    R634KxObs {
        label: "4077A0.gateL",
        ea: 0x00591227,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4077A0.gateH",
        ea: 0x00591227,
        vals: [
            1078034432, 1078034432, 1078034432, 1078034432, 1078034432, 1078034432, 1078034432,
        ],
    },
    R634KxObs {
        label: "4077A0.g853",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R634KxObs {
        label: "4549C0.code",
        ea: 0x004549C0,
        vals: [
            1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089,
        ],
    },
    R634KxObs {
        label: "4549C0.scale",
        ea: 0x005B0830,
        vals: [
            1061997773, 1061997773, 1045220557, 1061997773, 1061997773, 1065353216, 1065353216,
        ],
    },
    R634KxObs {
        label: "4549C0.bias",
        ea: 0x005B0834,
        vals: [1045220557, 1045220557, 0, 1045220557, 1045220557, 0, 0],
    },
    R634KxObs {
        label: "4549C0.tail",
        ea: 0x009E7FC4,
        vals: [
            1898058528, 1934037792, 1934037792, 1934037792, 1934037792, 1931023136, 1931023136,
        ],
    },
    R634KxObs {
        label: "51A9D0.code",
        ea: 0x0051A9D0,
        vals: [
            1431720531, 1431720531, 1431720531, 1431720531, 1431720531, 1431720531, 1431720531,
        ],
    },
    R634KxObs {
        label: "51A9D0.measure",
        ea: 0x005346E0,
        vals: [
            2304069971, 2304069971, 2304069971, 2304069971, 2304069971, 2304069971, 2304069971,
        ],
    },
    R634KxObs {
        label: "51A9D0.fn5346E0",
        ea: 0x005346E0,
        vals: [
            2304069971, 2304069971, 2304069971, 2304069971, 2304069971, 2304069971, 2304069971,
        ],
    },
    R634KxObs {
        label: "499910.flag",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.w650E",
        ea: 0x0082650E,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.d6518",
        ea: 0x00826518,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.d651C",
        ea: 0x0082651C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.d7C4D40",
        ea: 0x007C4D40,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.mode",
        ea: 0x007C4BF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.vAF24",
        ea: 0x0072AF24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.ae18",
        ea: 0x0072AE18,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.w6512",
        ea: 0x00826512,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.d7C4D3C",
        ea: 0x007C4D3C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.n350",
        ea: 0x0072B350,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.n35C",
        ea: 0x0072B35C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.n360",
        ea: 0x0072B360,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.n364",
        ea: 0x0072B364,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.n368",
        ea: 0x0072B368,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.n36C",
        ea: 0x0072B36C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "499910.fn52C4F0",
        ea: 0x0052C4F0,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634KxObs {
        label: "4AA640.code",
        ea: 0x004AA640,
        vals: [
            3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738,
        ],
    },
    R634KxObs {
        label: "4AA640.mode",
        ea: 0x007C4BF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4AA640.flag",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4AA640.find",
        ea: 0x0047EE80,
        vals: [
            3850982737, 3850982737, 3850982737, 3850982737, 3850982737, 3850982737, 3850982737,
        ],
    },
    R634KxObs {
        label: "57E560.code",
        ea: 0x0057E560,
        vals: [
            1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089,
        ],
    },
    R634KxObs {
        label: "416590.code",
        ea: 0x00416590,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634KxObs {
        label: "416590.s24",
        ea: 0x005CCE24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "416590.s28",
        ea: 0x005CCE28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "416590.c7C3C10",
        ea: 0x007C3C10,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "416590.w5CCE00",
        ea: 0x005CCE00,
        vals: [65535, 65535, 65535, 65535, 65535, 0, 65535],
    },
    R634KxObs {
        label: "416590.rnd",
        ea: 0x005474D8,
        vals: [
            1547336865, 1547336865, 1547336865, 1547336865, 1547336865, 1547336865, 1547336865,
        ],
    },
    R634KxObs {
        label: "416590.f41D060",
        ea: 0x0041D060,
        vals: [
            3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738,
        ],
    },
    R634KxObs {
        label: "416590.f4132E0",
        ea: 0x004132E0,
        vals: [
            3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738,
        ],
    },
    R634KxObs {
        label: "4176E0.code",
        ea: 0x004176E0,
        vals: [
            2304071506, 2304071506, 2304071506, 2304071506, 2304071506, 2304071506, 2304071506,
        ],
    },
    R634KxObs {
        label: "4176E0.s28",
        ea: 0x005CCE28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4176E0.s24",
        ea: 0x005CCE24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4176E0.thr",
        ea: 0x00591E20,
        vals: [
            1074728115, 1074728115, 1074728115, 1074728115, 1074728115, 1074728115, 1074728115,
        ],
    },
    R634KxObs {
        label: "4176E0.g853",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R634KxObs {
        label: "4176E0.fn4175F0",
        ea: 0x004175F0,
        vals: [
            2304070227, 2304070227, 2304070227, 2304070227, 2304070227, 2304070227, 2304070227,
        ],
    },
    R634KxObs {
        label: "4176E0.fn417570",
        ea: 0x00417570,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634KxObs {
        label: "4A1BB0.code",
        ea: 0x004A1BB0,
        vals: [
            1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089,
        ],
    },
    R634KxObs {
        label: "4A1BB0.v834",
        ea: 0x0072B834,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4A1BB0.ptr",
        ea: 0x0072B82C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4A1BB0.fn490430",
        ea: 0x00490430,
        vals: [
            3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738,
        ],
    },
    R634KxObs {
        label: "4A1BB0.fn473580",
        ea: 0x00473580,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634KxObs {
        label: "4A1BB0.fn49F990",
        ea: 0x0049F990,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 3507908585, 2212858197,
        ],
    },
    R634KxObs {
        label: "4A1BB0.fn530080",
        ea: 0x00530080,
        vals: [
            2304070225, 2304070225, 2304070225, 2304070225, 2304070225, 2304070225, 2304070225,
        ],
    },
    R634KxObs {
        label: "4940B0.code",
        ea: 0x004940B0,
        vals: [
            2304071505, 2304071505, 2304071505, 2304071505, 2304071505, 2304071505, 2304071505,
        ],
    },
    R634KxObs {
        label: "4940B0.row00",
        ea: 0x0068DB34,
        vals: [4, 4, 4, 4, 4, 6, 4],
    },
    R634KxObs {
        label: "4940B0.row02",
        ea: 0x0068DB3C,
        vals: [72, 72, 72, 72, 72, 64, 72],
    },
    R634KxObs {
        label: "4940B0.row018",
        ea: 0x0068DB7C,
        vals: [0, 0, 0, 0, 0, 4901488, 0],
    },
    R634KxObs {
        label: "4940B0.row10",
        ea: 0x0068DB7A,
        vals: [74, 74, 74, 74, 74, 3396337738, 74],
    },
    R634KxObs {
        label: "4940B0.row12",
        ea: 0x0068DB82,
        vals: [74, 74, 74, 74, 74, 3392143434, 74],
    },
    R634KxObs {
        label: "4940B0.row118",
        ea: 0x0068DBC2,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4940B0.row20",
        ea: 0x0068DBC0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4940B0.row22",
        ea: 0x0068DBC8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4940B0.row218",
        ea: 0x0068DC08,
        vals: [0, 0, 0, 0, 0, 4910736, 0],
    },
    R634KxObs {
        label: "4940B0.fn4ECA00",
        ea: 0x004ECA00,
        vals: [
            3850982743, 3850982743, 3850982743, 3850982743, 3850982743, 3850982743, 3850982743,
        ],
    },
    R634KxObs {
        label: "4940B0.fn460660",
        ea: 0x00460660,
        vals: [
            3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738,
        ],
    },
    R634KxObs {
        label: "4940B0.fn4EC990",
        ea: 0x004EC990,
        vals: [
            1431458131, 1431458131, 1431458131, 1431458131, 1431458131, 1431458131, 1431458131,
        ],
    },
    R634KxObs {
        label: "4940B0.fn42E0F0",
        ea: 0x0042E0F0,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634KxObs {
        label: "537C00.code",
        ea: 0x00537C00,
        vals: [
            2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510,
        ],
    },
    R634KxObs {
        label: "537C00.d729284",
        ea: 0x00729284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R634KxObs {
        label: "537C00.tbl0",
        ea: 0x008ACED2,
        vals: [
            4294901760, 4294901760, 4294901760, 4294901760, 4294901760, 4294901760, 4294901760,
        ],
    },
    R634KxObs {
        label: "537C00.tbl04",
        ea: 0x008ACED6,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "537C00.snd0",
        ea: 0x008AA5C0,
        vals: [4148, 4148, 4148, 4148, 4148, 4148, 4148],
    },
    R634KxObs {
        label: "537C00.tbl1",
        ea: 0x008ACEE6,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R634KxObs {
        label: "537C00.tbl14",
        ea: 0x008ACEEA,
        vals: [
            1718484994, 1718484994, 1718484994, 1718484994, 1718484994, 1718484994, 1718484994,
        ],
    },
    R634KxObs {
        label: "537C00.snd1",
        ea: 0x008AA5CC,
        vals: [4149, 4149, 4149, 4149, 4149, 4149, 4149],
    },
    R634KxObs {
        label: "537C00.c2EB4",
        ea: 0x005C2EB4,
        vals: [
            1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960,
        ],
    },
    R634KxObs {
        label: "537C00.c2EB8",
        ea: 0x005C2EB8,
        vals: [
            931135616, 931135616, 931135616, 931135616, 931135616, 931135616, 931135616,
        ],
    },
    R634KxObs {
        label: "537C00.b78",
        ea: 0x00680F78,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "537C00.b7C",
        ea: 0x00680F7C,
        vals: [
            1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936,
        ],
    },
    R634KxObs {
        label: "537C00.b80",
        ea: 0x00680F80,
        vals: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R634KxObs {
        label: "537C00.b84",
        ea: 0x00680F84,
        vals: [
            1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656,
        ],
    },
    R634KxObs {
        label: "537C00.b94",
        ea: 0x00680F94,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634KxObs {
        label: "537C00.oD0",
        ea: 0x005C2ED0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "537C00.oF0",
        ea: 0x005C2EF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "537C00.o110",
        ea: 0x005C2F10,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "537C00.o130",
        ea: 0x005C2F30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "537C00.fn454E60",
        ea: 0x00454E60,
        vals: [
            3850982742, 3850982742, 3850982742, 3850982742, 3850982742, 3586891753, 3720585193,
        ],
    },
    R634KxObs {
        label: "4AF450.code",
        ea: 0x004AF450,
        vals: [
            1431720275, 1431720275, 1431720275, 1431720275, 1431720275, 1431720275, 1431720275,
        ],
    },
    R634KxObs {
        label: "4AF450.d825D84",
        ea: 0x00825D84,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4AF450.d661980",
        ea: 0x00661980,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4AF450.f480190",
        ea: 0x00480190,
        vals: [
            2699397461, 2699397461, 2699397461, 2699397461, 2699397461, 2699397461, 2699397461,
        ],
    },
    R634KxObs {
        label: "4AF450.f4AA050",
        ea: 0x004AA050,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634KxObs {
        label: "4AF450.f4801B0",
        ea: 0x004801B0,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634KxObs {
        label: "4AF450.f4801D0",
        ea: 0x004801D0,
        vals: [
            1465012563, 1465012563, 1465012563, 1465012563, 1465012563, 1465012563, 1465012563,
        ],
    },
    R634KxObs {
        label: "4AF450.f49F990",
        ea: 0x0049F990,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 3507908585, 2212858197,
        ],
    },
    R634KxObs {
        label: "4F60A0.code",
        ea: 0x004F60A0,
        vals: [
            1465274963, 1465274963, 1465274963, 1465274963, 1465274963, 1465274963, 1465274963,
        ],
    },
    R634KxObs {
        label: "4F60A0.d535lo",
        ea: 0x0059A535,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4F60A0.d535hi",
        ea: 0x0059A535,
        vals: [
            1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960,
        ],
    },
    R634KxObs {
        label: "4F60A0.f53d",
        ea: 0x0059A53D,
        vals: [
            1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 1045220557,
        ],
    },
    R634KxObs {
        label: "4F60A0.d545lo",
        ea: 0x0059A545,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "4F60A0.d545hi",
        ea: 0x0059A545,
        vals: [
            1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824,
        ],
    },
    R634KxObs {
        label: "4F60A0.f54d",
        ea: 0x0059A54D,
        vals: [
            1023410176, 1023410176, 1023410176, 1023410176, 1023410176, 1023410176, 1023410176,
        ],
    },
    R634KxObs {
        label: "4EE620.code",
        ea: 0x004EE620,
        vals: [
            3850982742, 3850982742, 3850982742, 3850982742, 3850982742, 3850982742, 3850982742,
        ],
    },
    R634KxObs {
        label: "4EE620.fn4EE550",
        ea: 0x004EE550,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634KxObs {
        label: "459EE0.code",
        ea: 0x00459EE0,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634KxObs {
        label: "459EE0.c0",
        ea: 0x006813F4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c1",
        ea: 0x006813F8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c2",
        ea: 0x006813FC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c3",
        ea: 0x00681400,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c4",
        ea: 0x00681404,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c5",
        ea: 0x00681408,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c6",
        ea: 0x0068140C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c7",
        ea: 0x00681410,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c8",
        ea: 0x00681414,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c9",
        ea: 0x0068143C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c10",
        ea: 0x00681440,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c11",
        ea: 0x00681444,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c12",
        ea: 0x00681454,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c13",
        ea: 0x00681458,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c14",
        ea: 0x0068145C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c15",
        ea: 0x00681460,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c16",
        ea: 0x00681464,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "459EE0.c17",
        ea: 0x00681468,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "438790.code",
        ea: 0x00438790,
        vals: [
            1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347, 1448235347,
        ],
    },
    R634KxObs {
        label: "438790.cEFC",
        ea: 0x005BCEFC,
        vals: [
            1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000,
        ],
    },
    R634KxObs {
        label: "438790.cF00",
        ea: 0x005BCF00,
        vals: [
            1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000,
        ],
    },
    R634KxObs {
        label: "438790.cF04",
        ea: 0x005BCF04,
        vals: [
            1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608,
        ],
    },
    R634KxObs {
        label: "438790.cF08",
        ea: 0x005BCF08,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R634KxObs {
        label: "438790.cF0C",
        ea: 0x005BCF0C,
        vals: [
            1101004800, 1101004800, 1101004800, 1101004800, 1101004800, 1101004800, 1101004800,
        ],
    },
    R634KxObs {
        label: "438790.d915lo",
        ea: 0x00592915,
        vals: [
            858993459, 858993459, 858993459, 858993459, 858993459, 858993459, 858993459,
        ],
    },
    R634KxObs {
        label: "438790.d915hi",
        ea: 0x00592915,
        vals: [
            1070805811, 1070805811, 1070805811, 1070805811, 1070805811, 1070805811, 1070805811,
        ],
    },
    R634KxObs {
        label: "438790.d91dlo",
        ea: 0x0059291D,
        vals: [
            2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378,
        ],
    },
    R634KxObs {
        label: "438790.d91dhi",
        ea: 0x0059291D,
        vals: [
            1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817,
        ],
    },
    R634KxObs {
        label: "438790.e4",
        ea: 0x007C4CE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "438790.f4",
        ea: 0x007C4CF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "438790.f8",
        ea: 0x007C4CF8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "438790.c0",
        ea: 0x008287C0,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R634KxObs {
        label: "438790.t0",
        ea: 0x0064F9D0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "438790.tC",
        ea: 0x0064F9DC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "438790.s1C",
        ea: 0x0082581C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "438790.fn54C344",
        ea: 0x0054C344,
        vals: [
            3272097931, 3272097931, 3272097931, 3272097931, 3272097931, 3272097931, 3272097931,
        ],
    },
    R634KxObs {
        label: "45A210.code",
        ea: 0x0045A210,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634KxObs {
        label: "45A210.c0",
        ea: 0x00681418,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c1",
        ea: 0x0068141C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c2",
        ea: 0x00681420,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c3",
        ea: 0x00681424,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c4",
        ea: 0x00681428,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c5",
        ea: 0x0068142C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c6",
        ea: 0x00681430,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c7",
        ea: 0x00681434,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c8",
        ea: 0x00681438,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c9",
        ea: 0x00681448,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c10",
        ea: 0x0068144C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c11",
        ea: 0x00681450,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c12",
        ea: 0x00681454,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c13",
        ea: 0x00681458,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c14",
        ea: 0x0068145C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c15",
        ea: 0x00681460,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c16",
        ea: 0x00681464,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "45A210.c17",
        ea: 0x00681468,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "503480.code",
        ea: 0x00503480,
        vals: [
            2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510,
        ],
    },
    R634KxObs {
        label: "503480.g620",
        ea: 0x00828620,
        vals: [163, 163, 163, 163, 163, 0, 163],
    },
    R634KxObs {
        label: "503480.v414_0",
        ea: 0x005BD414,
        vals: [
            5881543, 5881543, 5881543, 5881543, 5881543, 5881543, 5881543,
        ],
    },
    R634KxObs {
        label: "503480.v41C_0",
        ea: 0x005BD41C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "503480.v420_0",
        ea: 0x005BD420,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
    R634KxObs {
        label: "503480.v424_0",
        ea: 0x005BD424,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R634KxObs {
        label: "503480.v414_1",
        ea: 0x005BD428,
        vals: [
            5881557, 5881557, 5881557, 5881557, 5881557, 5881557, 5881557,
        ],
    },
    R634KxObs {
        label: "503480.v41C_1",
        ea: 0x005BD430,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R634KxObs {
        label: "503480.v420_1",
        ea: 0x005BD434,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
    R634KxObs {
        label: "503480.v424_1",
        ea: 0x005BD44C,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R634KxObs {
        label: "503480.v414_2",
        ea: 0x005BD43C,
        vals: [
            5881576, 5881576, 5881576, 5881576, 5881576, 5881576, 5881576,
        ],
    },
    R634KxObs {
        label: "503480.v41C_2",
        ea: 0x005BD444,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R634KxObs {
        label: "503480.v420_2",
        ea: 0x005BD448,
        vals: [65540, 65540, 65540, 65540, 65540, 65540, 65540],
    },
    R634KxObs {
        label: "503480.v424_2",
        ea: 0x005BD474,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R634KxObs {
        label: "503480.v414_3",
        ea: 0x005BD450,
        vals: [
            5881586, 5881586, 5881586, 5881586, 5881586, 5881586, 5881586,
        ],
    },
    R634KxObs {
        label: "503480.v41C_3",
        ea: 0x005BD458,
        vals: [12, 12, 12, 12, 12, 12, 12],
    },
    R634KxObs {
        label: "503480.v420_3",
        ea: 0x005BD45C,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
    R634KxObs {
        label: "503480.v424_3",
        ea: 0x005BD49C,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R634KxObs {
        label: "503480.v3FC_0",
        ea: 0x005BD3FC,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R634KxObs {
        label: "503480.v3FC_1",
        ea: 0x005BD400,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634KxObs {
        label: "503480.v3FC_2",
        ea: 0x005BD404,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R634KxObs {
        label: "503480.v3FC_3",
        ea: 0x005BD408,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R634KxObs {
        label: "503480.f37C0",
        ea: 0x005037C0,
        vals: [
            3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738, 3850982738,
        ],
    },
    R634KxObs {
        label: "503480.f31F0",
        ea: 0x005031F0,
        vals: [
            2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197, 2212858197,
        ],
    },
    R634KxObs {
        label: "503480.f3160",
        ea: 0x00503160,
        vals: [
            1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089,
        ],
    },
    R634KxObs {
        label: "503480.f2F40",
        ea: 0x00502F40,
        vals: [
            2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510,
        ],
    },
    R634KxObs {
        label: "503480.f3040",
        ea: 0x00503040,
        vals: [
            2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510,
        ],
    },
    R634KxObs {
        label: "503480.f32B0",
        ea: 0x005032B0,
        vals: [
            1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089, 1431787089,
        ],
    },
    R634KxObs {
        label: "482DF0.code",
        ea: 0x00482DF0,
        vals: [
            2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510, 2304071510,
        ],
    },
    R634KxObs {
        label: "482DF0.cf0",
        ea: 0x00726CF0,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R634KxObs {
        label: "482DF0.cf4",
        ea: 0x00726CF4,
        vals: [
            7517864, 7517864, 7517864, 7517864, 7517864, 7517864, 7517864,
        ],
    },
    R634KxObs {
        label: "482DF0.cf8",
        ea: 0x00726CF8,
        vals: [
            7517884, 7517884, 7517884, 7517884, 7517884, 7517884, 7517884,
        ],
    },
    R634KxObs {
        label: "482DF0.cFC",
        ea: 0x00726CFC,
        vals: [320, 320, 320, 320, 320, 320, 320],
    },
    R634KxObs {
        label: "482DF0.c20",
        ea: 0x00726C20,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634KxObs {
        label: "482DF0.c24",
        ea: 0x00726C24,
        vals: [
            7517860, 7517860, 7517860, 7517860, 7517860, 7517860, 7517860,
        ],
    },
    R634KxObs {
        label: "482DF0.ea0",
        ea: 0x00726EA0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.ea4",
        ea: 0x00726EA4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.c18",
        ea: 0x00726C18,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.e50",
        ea: 0x00726E50,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.e54",
        ea: 0x00726E54,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.e58",
        ea: 0x00726E58,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.e5C",
        ea: 0x00726E5C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.614",
        ea: 0x005B7614,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.61C",
        ea: 0x005B761C,
        vals: [
            4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
        ],
    },
    R634KxObs {
        label: "482DF0.c10",
        ea: 0x00726C10,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.c50",
        ea: 0x00726C50,
        vals: [
            1124007936, 1124007936, 1124007936, 1124007936, 1124007936, 1124007936, 1124007936,
        ],
    },
    R634KxObs {
        label: "482DF0.c54",
        ea: 0x00726C54,
        vals: [
            1130430464, 1130430464, 1130430464, 1130430464, 1130430464, 1130430464, 1130430464,
        ],
    },
    R634KxObs {
        label: "482DF0.c58",
        ea: 0x00726C58,
        vals: [
            1135624192, 1135624192, 1135624192, 1135624192, 1135624192, 1135624192, 1135624192,
        ],
    },
    R634KxObs {
        label: "482DF0.c5C",
        ea: 0x00726C5C,
        vals: [
            1137672192, 1137672192, 1137672192, 1137672192, 1137672192, 1137672192, 1137672192,
        ],
    },
    R634KxObs {
        label: "482DF0.ab",
        ea: 0x005960AB,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.abhi",
        ea: 0x005960AB,
        vals: [
            1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672,
        ],
    },
    R634KxObs {
        label: "482DF0.b3",
        ea: 0x005960B3,
        vals: [
            3245342720, 3245342720, 3245342720, 3245342720, 3245342720, 3245342720, 3245342720,
        ],
    },
    R634KxObs {
        label: "482DF0.bb",
        ea: 0x005960BB,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634KxObs {
        label: "482DF0.bbhi",
        ea: 0x005960BB,
        vals: [
            3225288704, 3225288704, 3225288704, 3225288704, 3225288704, 3225288704, 3225288704,
        ],
    },
    R634KxObs {
        label: "482DF0.c3",
        ea: 0x005960C3,
        vals: [
            1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608,
        ],
    },
    R634KxObs {
        label: "482DF0.c7",
        ea: 0x005960C7,
        vals: [
            1097859072, 1097859072, 1097859072, 1097859072, 1097859072, 1097859072, 1097859072,
        ],
    },
    R634KxObs {
        label: "482DF0.cb",
        ea: 0x005960CB,
        vals: [
            1108082688, 1108082688, 1108082688, 1108082688, 1108082688, 1108082688, 1108082688,
        ],
    },
];

pub fn r634kx_obs(label: &str) -> [u32; 7] {
    for o in R634KX_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// 48FB30 -- mode-gated opponent/gamelevel menu refresh
// ---------------------------------------------------------------------------

pub const R634KX_48FB30_MODE: u32 = 0x007C_4BF4;
pub const R634KX_48FB30_FLAG: u32 = 0x007C_4BEC;
pub const R634KX_48FB30_CTX: u32 = 0x005B_8078;
pub const R634KX_48FB30_CTX_FONT: u32 = 92;
pub const R634KX_48FB30_NODE_FLAGS: u32 = 8;
pub const R634KX_48FB30_NODE_FONT: u32 = 20;
pub const R634KX_48FB30_NODE_TEXT: u32 = 88;
pub const R634KX_48FB30_NODE_TAG: u32 = 23;
pub const R634KX_48FB30_SUBTITLE: u32 = 0x0072_9200;
pub const R634KX_48FB30_FLAG_OFF: u8 = 0x80;
pub const R634KX_48FB30_FLAG_TEXT: u8 = 0x01;
pub const R634KX_48FB30_FLAG_BOTH: u8 = 0x81;
pub const R634KX_48FB30_FLAG_CLEAR: u8 = 0x7E;

pub fn r634kx_48fb30_classic(mode: u32) -> bool {
    matches!(mode, 1 | 2)
}

pub fn r634kx_48fb30_pursuit(mode: u32) -> bool {
    mode == 3
}

/// Enable/disable one menu row: disabled rows carry flag bit 0x80.
pub fn r634kx_48fb30_row_flag(old: u8, enabled: bool) -> u8 {
    if enabled {
        old & 0x7F
    } else {
        old | R634KX_48FB30_FLAG_OFF
    }
}

pub fn r634kx_48fb30_gamelevel_font(mode: u32, font: u32) -> u32 {
    if r634kx_48fb30_classic(mode) {
        font
    } else {
        0
    }
}

pub fn r634kx_48fb30_opponent_flag(mode: u32, old: u8, is_ca: bool) -> u8 {
    if mode == 3 {
        old | if is_ca { 0x81 } else { 0x01 }
    } else {
        old & if is_ca { 0x7E } else { 0xFE }
    }
}

pub fn r634kx_48fb30_title(a: &str, b: &str) -> String {
    format!("{a} - {b}")
}

// ---------------------------------------------------------------------------
// 4EFB80 -- FCE sprite load, palette select and TGA/ART fallback
// ---------------------------------------------------------------------------

pub const R634KX_4EFB80_OBJ_FLAG: u32 = 4;
pub const R634KX_4EFB80_PAL_COUNT: u32 = 520;
pub const R634KX_4EFB80_PAL_FIRST: u32 = 521;

pub fn r634kx_4efb80_fce_path(base: &str) -> String {
    format!("{base}.fce")
}

pub fn r634kx_4efb80_tga_path(base: &str) -> String {
    format!("{base}00.tga")
}

pub fn r634kx_4efb80_art_path(base: &str) -> String {
    format!("{base}.art")
}

pub fn r634kx_4efb80_use_tga(obj_flag: u32, probe: bool) -> bool {
    obj_flag == 1 && probe
}

pub fn r634kx_4efb80_color_index(selector: i32, count: u32) -> Option<u32> {
    if count == 0 {
        None
    } else {
        Some(selector.rem_euclid(count as i32) as u32)
    }
}

pub fn r634kx_4efb80_color_word(entries: &[u32], selector: i32) -> Option<u32> {
    let idx = r634kx_4efb80_color_index(selector, entries.len() as u32)?;
    Some(entries[idx as usize])
}

// ---------------------------------------------------------------------------
// 571D80 -- protocol encode seed / callback path
// ---------------------------------------------------------------------------

pub const R634KX_571D80_COPY_DWORDS: usize = 5;
pub const R634KX_571D80_ENTRY_STRIDE: u32 = 100;
pub const R634KX_571D80_MASK_OFF: u32 = 80;
pub const R634KX_571D80_COUNT_OFF: u32 = 132;
pub const R634KX_571D80_DATA_OFF: u32 = 136;
pub const R634KX_571D80_SEED_WORD: u32 = 0x0057_0650;
pub const R634KX_571D80_SEED_DWORDS: usize = 20;
pub const R634KX_571D80_ARG_DIRECT: u32 = 172;
pub const R634KX_571D80_ARG_SEED: u32 = 28;
pub const R634KX_571D80_WIDTH: u32 = 0x005C_397C;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R634Kx571Gate {
    Stop,
    CopyContinue,
    Continue,
}

pub fn r634kx_571d80_gate(a2_present: bool, has_43: bool) -> R634Kx571Gate {
    if a2_present || !has_43 {
        if a2_present && has_43 {
            return R634Kx571Gate::Stop;
        }
        if !a2_present {
            return R634Kx571Gate::Stop;
        }
        return R634Kx571Gate::CopyContinue;
    }
    R634Kx571Gate::Continue
}

pub fn r634kx_571d80_selected_bits(mask: u32, count: u32) -> Vec<u32> {
    let limit = count.saturating_sub(1).min(32);
    (0..limit).filter(|i| mask & (1u32 << i) != 0).collect()
}

pub fn r634kx_571d80_seed_bits(mask: u32) -> Vec<u32> {
    (0..31).filter(|i| mask & (1u32 << i) != 0).collect()
}

pub fn r634kx_571d80_entry_offset(i: u32) -> u32 {
    i * R634KX_571D80_ENTRY_STRIDE
}

pub fn r634kx_571d80_swap(i: u32) -> u32 {
    i.swap_bytes()
}

pub fn r634kx_571d80_encode_width(width: u32) -> u32 {
    2 * width
}

// ---------------------------------------------------------------------------
// 4673B0 -- download state text / progress
// ---------------------------------------------------------------------------

pub const R634KX_4673B0_STATE: u32 = 0x007C_3C10;
pub const R634KX_4673B0_A28: u32 = 0x0068_3A28;
pub const R634KX_4673B0_PAIR: u32 = 0x0082_6080;
pub const R634KX_4673B0_PROGRESS: u32 = 0x0082_5820;
pub const R634KX_4673B0_TEXT_BUF: u32 = 0x0068_3628;
pub const R634KX_4673B0_ERR_BUF: u32 = 0x0068_33E0;
pub const R634KX_4673B0_ERR_PTR: u32 = 0x0068_3444;
pub const R634KX_4673B0_DONE_CODE: i32 = 10;
pub const R634KX_4673B0_LABELS: [&str; 5] = [
    "Initializing",
    "Verifying file i",
    "Checking for upd",
    "Installing upda",
    "",
];

pub fn r634kx_4673b0_label(state: u32) -> &'static str {
    match state {
        0..=2 => R634KX_4673B0_LABELS[state as usize],
        4 => R634KX_4673B0_LABELS[3],
        _ => "",
    }
}

pub fn r634kx_4673b0_error_label(state: u32) -> &'static str {
    match state {
        9 => "Transmission er",
        10 => "Disk full please",
        _ => "Unknown error",
    }
}

pub fn r634kx_4673b0_banner(state: u32, cur: u32, total: u32) -> String {
    if state == 3 {
        format!("Downloading Updates {cur}/{total}...")
    } else if (0..=4).contains(&state) && state != 3 {
        r634kx_4673b0_label(state).to_string()
    } else {
        r634kx_4673b0_error_label(state).to_string()
    }
}

pub fn r634kx_4673b0_progress(state: u32, cur: u32, total: u32) -> Option<u32> {
    match state {
        3 => Some(if total == 0 { 0 } else { 100 * cur / total }),
        4 | 5 => Some(100),
        _ => None,
    }
}

pub fn r634kx_4673b0_next_code(state: u32) -> i32 {
    if state == 7 {
        R634KX_4673B0_DONE_CODE
    } else {
        0
    }
}

pub fn r634kx_4673b0_clears_a28(state_flag: u32) -> bool {
    state_flag != 0
}

// ---------------------------------------------------------------------------
// 48D5C0 -- settings snapshot fill
// ---------------------------------------------------------------------------

pub const R634KX_48D5C0_FLAG: u32 = 0x007C_4BEC;
pub const R634KX_48D5C0_SNAP_A: u32 = 0x007C_3DC8;
pub const R634KX_48D5C0_SNAP_B: u32 = 0x007C_3D68;
pub const R634KX_48D5C0_SOURCE: u32 = 0x0072_8B3C;
pub const R634KX_48D5C0_NODE_TABLE: u32 = 0x0068_DB34;
pub const R634KX_48D5C0_NODE_STRIDE: u32 = 70;
pub const R634KX_48D5C0_NODE_SHIFT: u32 = 16;

pub struct R634Kx48dTriple {
    pub special: u32,
    pub enabled: u32,
    pub index: u32,
}

pub fn r634kx_48d5c0_triple(v: u32, special: u32, special_index: u32) -> R634Kx48dTriple {
    if v == special {
        R634Kx48dTriple {
            special: 1,
            enabled: 0,
            index: special_index,
        }
    } else if v != 0 {
        R634Kx48dTriple {
            special: 0,
            enabled: 1,
            index: v - 1,
        }
    } else {
        R634Kx48dTriple {
            special: 0,
            enabled: 0,
            index: 0,
        }
    }
}

pub fn r634kx_48d5c0_index_pair(v: u32) -> (u32, u32) {
    if v != 0 {
        (1, v - 1)
    } else {
        (0, 0)
    }
}

pub fn r634kx_48d5c0_bool_slot(flag_504_20: bool, v2c: u32, v30: u32) -> (u32, u32) {
    if flag_504_20 {
        (10, u32::from(v30 != 0))
    } else {
        (9, u32::from(v2c != 0))
    }
}

pub fn r634kx_48d5c0_ddf90_args(v28: u32, slot18: u32, slot19: u32) -> (u32, u32, u32) {
    if v28 != 0 {
        (slot18, v28 - 1, 1)
    } else {
        (slot18, slot19, 0)
    }
}

pub fn r634kx_48d5c0_node_index(x: u32, y: u32) -> u32 {
    R634KX_48D5C0_NODE_STRIDE * (x >> R634KX_48D5C0_NODE_SHIFT)
        + R634KX_48D5C0_NODE_STRIDE * (y >> R634KX_48D5C0_NODE_SHIFT)
}

pub fn r634kx_48d5c0_snapshot_addr(classic: bool) -> u32 {
    if classic {
        R634KX_48D5C0_SNAP_A
    } else {
        R634KX_48D5C0_SNAP_B
    }
}

// ---------------------------------------------------------------------------
// 4077A0 -- vehicle state machine
// ---------------------------------------------------------------------------

pub const R634KX_4077A0_STATE: u32 = 648;
pub const R634KX_4077A0_STATE2_FLAG: u32 = 2;
pub const R634KX_4077A0_FIELD_672: u32 = 672;
pub const R634KX_4077A0_FIELD_684: u32 = 684;
pub const R634KX_4077A0_FIELD_688: u32 = 688;
pub const R634KX_4077A0_FIELD_660: u32 = 660;
pub const R634KX_4077A0_FIELD_664: u32 = 664;
pub const R634KX_4077A0_FIELD_668: u32 = 668;
pub const R634KX_4077A0_FIELD_496: u32 = 496;
pub const R634KX_4077A0_SPEED_FIELD: u32 = 220;
pub const R634KX_4077A0_GLOBAL_853: u32 = 0x0085_3B5C;
pub const R634KX_4077A0_CF8: u32 = 0x007C_4CF8;
pub const R634KX_4077A0_CFC: u32 = 0x007C_4CFC;
pub const R634KX_4077A0_GATE: u32 = 0x0059_1227;
pub const R634KX_4077A0_F_PLUS: [u32; 3] = [0x41F0_0000, 0x42C8_0000, 0x4248_0000];
pub const R634KX_4077A0_F_SMALL: [u32; 2] = [0x40A0_0000, 0x4208_0000];
pub const R634KX_4077A0_F_ENTER4: [u32; 3] = [0x42C8_0000, 0x4248_0000, 0x4120_0000];

pub fn r634kx_4077a0_state2(probe_ok: bool, flag2: bool) -> u32 {
    if probe_ok && flag2 {
        3
    } else {
        2
    }
}

pub fn r634kx_4077a0_state3(restart: bool, done: bool) -> u32 {
    if restart {
        2
    } else if done {
        4
    } else {
        3
    }
}

pub fn r634kx_4077a0_state4(done: bool) -> u32 {
    if done {
        3
    } else {
        4
    }
}

pub fn r634kx_4077a0_state5(at_limit: bool) -> u32 {
    if at_limit {
        4
    } else {
        5
    }
}

pub fn r634kx_4077a0_state7(tag: u8) -> u32 {
    if tag != 1 {
        5
    } else {
        7
    }
}

pub fn r634kx_4077a0_default_state() -> u32 {
    7
}

pub fn r634kx_4077a0_flag_adds2(cf8: u32, cfc: u32) -> bool {
    cf8 != 0 || cfc != 0
}

pub fn r634kx_4077a0_default_tag_field() -> u32 {
    R634KX_4077A0_FIELD_660
}

// ---------------------------------------------------------------------------
// 4549C0 -- triangle flag merge and alpha ramp
// ---------------------------------------------------------------------------

pub const R634KX_4549C0_VERTEX_STRIDE: u32 = 32;
pub const R634KX_4549C0_FLAGS_OFF: u32 = 20;
pub const R634KX_4549C0_ALPHA_SRC_OFF: u32 = 12;
pub const R634KX_4549C0_ALPHA_OUT_OFF: u32 = 8;
pub const R634KX_4549C0_CHAR_OFF: u32 = 15;
pub const R634KX_4549C0_ONE_BITS: u32 = 0x3F80_0000;
pub const R634KX_4549C0_SCALE: u32 = 0x3F4C_CCCD;
pub const R634KX_4549C0_BIAS: u32 = 0x3E4C_CCCD;

pub fn r634kx_4549c0_flag_or(flags: &[u8]) -> u8 {
    flags.iter().fold(0u8, |a, &b| a | b)
}

pub fn r634kx_4549c0_flag_and(flags: &[u8]) -> u8 {
    flags.iter().fold(0xFFu8, |a, &b| a & b)
}

pub fn r634kx_4549c0_alpha(flag15: u8, src_bits: u32, scale_bits: u32, bias_bits: u32) -> f32 {
    let in_range = (flag15 as i8) >= 0 && (src_bits as i32) <= R634KX_4549C0_ONE_BITS as i32;
    if in_range {
        let src = f32::from_bits(src_bits);
        let scale = f32::from_bits(scale_bits);
        let bias = f32::from_bits(bias_bits);
        scale * (1.0 - src) + bias
    } else {
        0.0
    }
}

// ---------------------------------------------------------------------------
// 51A9D0 -- label layout defaults and measured word clamping
// ---------------------------------------------------------------------------

pub const R634KX_51A9D0_DEFAULT_WORDS: [(u32, &str); 6] = [
    (100, "UDA3"),
    (104, "UDA4"),
    (108, "UDA5"),
    (112, "DDA1"),
    (116, "DDA2"),
    (120, "DDA5"),
];
pub const R634KX_51A9D0_COPY_WORDS: [(u32, u32); 4] = [(150, 12), (148, 14), (152, 88), (154, 90)];
pub const R634KX_51A9D0_MEASURE_WORDS: [u32; 6] = [132, 136, 134, 138, 142, 140];
pub const R634KX_51A9D0_TWO_WORDS: [(u32, u32); 2] = [(152, 154), (160, 162)];
pub const R634KX_51A9D0_POS_FIELD: u32 = 90;
pub const R634KX_51A9D0_FALLBACK_BIAS: u16 = 180;
pub const R634KX_51A9D0_HEIGHT_FIELD: u16 = 90;
pub const R634KX_51A9D0_Y_ADD: u16 = 14;
pub const R634KX_51A9D0_WORD_156: u32 = 156;
pub const R634KX_51A9D0_WORD_158: u32 = 158;

pub fn r634kx_51a9d0_clamp(word: u16) -> u16 {
    if (word as i16) <= 0 {
        0
    } else {
        word
    }
}

pub fn r634kx_51a9d0_measure_word(measured: u16) -> u16 {
    r634kx_51a9d0_clamp(measured)
}

pub fn r634kx_51a9d0_default_xy(
    word88: u16,
    word152: u16,
    word90: u16,
    w162: u16,
    w154: u16,
) -> (u16, u16) {
    let x = if word88 == 0 { word152 } else { word88 };
    let y = if word90 == 0 {
        w162.wrapping_add(w154)
            .wrapping_add(R634KX_51A9D0_FALLBACK_BIAS)
    } else {
        word90
    };
    (x, y)
}

pub fn r634kx_51a9d0_word156(word90: u16, word14: u16, probe6: u16) -> u16 {
    word90.wrapping_add(word14).wrapping_sub(probe6)
}

pub fn r634kx_51a9d0_pair(
    measured_nonzero: bool,
    old: (u16, u16),
    probe: (u16, u16),
) -> (u16, u16) {
    if measured_nonzero {
        probe
    } else {
        old
    }
}

// ---------------------------------------------------------------------------
// 499910 -- race-type menu selection
// ---------------------------------------------------------------------------

pub const R634KX_499910_FLAG: u32 = 0x007C_4BEC;
pub const R634KX_499910_MODE: u32 = 0x007C_4BF4;
pub const R634KX_499910_SELECT: u32 = 0x0072_AF24;
pub const R634KX_499910_W50E: u32 = 0x0082_650E;
pub const R634KX_499910_D518: u32 = 0x0082_6518;
pub const R634KX_499910_D51C: u32 = 0x0082_651C;
pub const R634KX_499910_AE18: u32 = 0x0072_AE18;
pub const R634KX_499910_W512: u32 = 0x0082_6512;
pub const R634KX_499910_D40: u32 = 0x007C_4D40;
pub const R634KX_499910_D3C: u32 = 0x007C_4D3C;
pub const R634KX_499910_NODES: [u32; 6] = [
    0x0072_B350,
    0x0072_B35C,
    0x0072_B360,
    0x0072_B364,
    0x0072_B368,
    0x0072_B36C,
];
pub const R634KX_499910_NODE_FIELDS: [(u32, u32); 6] = [
    (0x0072_B350, 166),
    (0x0072_B35C, 236),
    (0x0072_B360, 236),
    (0x0072_B364, 236),
    (0x0072_B368, 236),
    (0x0072_B36C, 236),
];
pub const R634KX_499910_FLAG_BIT: u8 = 1;
pub const R634KX_499910_FLAG_CLEAR: u8 = 0xFE;
pub const R634KX_499910_FIELD_DEFAULT: u16 = 2;
pub const R634KX_499910_FIELD_KEEP: u16 = 3;

pub fn r634kx_499910_should_refresh(flag: u32, w50e: u16, d518: u32) -> bool {
    flag > 1 && w50e != 0 && d518 != 0
}

pub fn r634kx_499910_field(cur: u16) -> u16 {
    if cur != R634KX_499910_FIELD_KEEP {
        R634KX_499910_FIELD_DEFAULT
    } else {
        cur
    }
}

pub fn r634kx_499910_pick(sel: u32, mode: u32) -> Option<(u32, u32)> {
    match sel {
        0 => {
            if mode == 3 {
                Some((0x0072_B368, 236))
            } else {
                Some((0x0072_B350, 166))
            }
        }
        1 => {
            if mode == 3 {
                Some((0x0072_B35C, 236))
            } else {
                Some((0x0072_B360, 236))
            }
        }
        2 => Some((0x0072_B36C, 236)),
        3 => {
            if mode == 0 || (mode > 1 && mode != 4) {
                None
            } else {
                Some((0x0072_B364, 236))
            }
        }
        _ => None,
    }
}

pub fn r634kx_499910_apply_flag(old: u8) -> u8 {
    old | R634KX_499910_FLAG_BIT
}

pub fn r634kx_499910_clear_flag(old: u8) -> u8 {
    old & R634KX_499910_FLAG_CLEAR
}

// ---------------------------------------------------------------------------
// 4AA640 -- assist menu visibility table
// ---------------------------------------------------------------------------

pub const R634KX_4AA640_MODE: u32 = 0x007C_4BF4;
pub const R634KX_4AA640_FLAG: u32 = 0x007C_4BEC;
pub const R634KX_4AA640_NAMES: [&str; 8] = [
    "CoPassist1",
    "CoPassist2",
    "Braking1",
    "Braking2",
    "Collision1",
    "Collision2",
    "Traction1",
    "Traction2",
];
/// 0 = clear bits 1..6, 1 = set bit 0, 2 = set bits 0 and 7.
pub const R634KX_4AA640_OPS: [[u8; 8]; 3] = [
    [0, 0, 1, 2, 1, 2, 1, 2],
    [1, 2, 1, 2, 1, 2, 1, 2],
    [1, 2, 0, 0, 0, 0, 0, 0],
];

pub fn r634kx_4aa640_branch(mode: u32, flag: u32) -> u8 {
    if mode == 3 && flag == 0 {
        0
    } else if matches!(mode, 1 | 2) {
        1
    } else {
        2
    }
}

pub fn r634kx_4aa640_op(branch: u8, node: usize) -> u8 {
    R634KX_4AA640_OPS[branch as usize][node]
}

pub fn r634kx_4aa640_apply(old: u8, op: u8) -> u8 {
    match op {
        0 => old & 0x7E,
        1 => old | 0x01,
        _ => old | 0x81,
    }
}

// ---------------------------------------------------------------------------
// 57E560 -- 4x4 colour block expansion from two source colours
// ---------------------------------------------------------------------------

pub const R634KX_57E560_MASKS: [u16; 3] = [0x001F, 0x07E0, 0xF800];
pub const R634KX_57E560_WEIGHT_A: [u32; 2] = [43690, 21846];
pub const R634KX_57E560_WEIGHT_B: [u32; 2] = [21846, 43690];

fn r634kx_57e560_weighted(a: u16, b: u16, wa: u32, wb: u32) -> u16 {
    let mut out = 0u32;
    for &mask in &R634KX_57E560_MASKS {
        let ca = (a & mask) as u32;
        let cb = (b & mask) as u32;
        out |= ((wa * ca + wb * cb) >> 16) & mask as u32;
    }
    out as u16
}

fn r634kx_57e560_average(a: u16, b: u16) -> u16 {
    let mut out = 0u32;
    for &mask in &R634KX_57E560_MASKS {
        out |= ((((a & mask) as u32) + ((b & mask) as u32)) >> 1) & mask as u32;
    }
    out as u16
}

/// Returns the 4-entry local table: [a, b, hi, lo]. For a <= b only the
/// single average colour (hi) is produced and lo is zero.
pub fn r634kx_57e560_table(a: u16, b: u16) -> [u16; 4] {
    if a <= b {
        [a, b, r634kx_57e560_average(a, b), 0]
    } else {
        [
            a,
            b,
            r634kx_57e560_weighted(a, b, R634KX_57E560_WEIGHT_A[0], R634KX_57E560_WEIGHT_B[0]),
            r634kx_57e560_weighted(a, b, R634KX_57E560_WEIGHT_A[1], R634KX_57E560_WEIGHT_B[1]),
        ]
    }
}

pub fn r634kx_57e560_selector(byte: u8, lane: u8) -> usize {
    ((byte >> (2 * lane)) & 3) as usize
}

pub fn r634kx_57e560_row(table: &[u16; 4], byte: u8) -> [u16; 4] {
    [
        table[r634kx_57e560_selector(byte, 0)],
        table[r634kx_57e560_selector(byte, 1)],
        table[r634kx_57e560_selector(byte, 2)],
        table[r634kx_57e560_selector(byte, 3)],
    ]
}

// ---------------------------------------------------------------------------
// 416590 -- event / AI emit and random slot selection
// ---------------------------------------------------------------------------

pub const R634KX_416590_S24: u32 = 0x005C_CE24;
pub const R634KX_416590_S28: u32 = 0x005C_CE28;
pub const R634KX_416590_WORD: u32 = 0x005C_CE00;
pub const R634KX_416590_FLAG: u32 = 0x007C_3C10;
pub const R634KX_416590_SLOT: u32 = 434;
pub const R634KX_416590_SLOT_WORD: usize = 868;
pub const R634KX_416590_MSG: [u32; 6] = [71, 72, 73, 107, 141, 142];
pub const R634KX_416590_ARG35: u32 = 35;
pub const R634KX_416590_MSG72: u32 = 72;
pub const R634KX_416590_MSG73: u32 = 73;
pub const R634KX_416590_MSG71: u32 = 71;
pub const R634KX_416590_MSG107: u32 = 107;
pub const R634KX_416590_MSG141: u32 = 141;
pub const R634KX_416590_MSG142: u32 = 142;
pub const R634KX_416590_ROLL_LIMIT: u32 = 50;
pub const R634KX_416590_MOD: u32 = 100;
pub const R634KX_416590_RETRY_SLOT: u32 = 6;

pub fn r634kx_416590_base(s24: u32) -> u32 {
    if s24 == 1 {
        7
    } else {
        8
    }
}

pub fn r634kx_416590_high(roll: u32, modulus: u32) -> bool {
    modulus != 0 && roll % modulus > R634KX_416590_ROLL_LIMIT
}

pub fn r634kx_416590_retry_slot(roll100: u32, base: u32) -> u32 {
    if roll100 % R634KX_416590_MOD <= R634KX_416590_ROLL_LIMIT {
        R634KX_416590_RETRY_SLOT
    } else {
        base
    }
}

pub fn r634kx_416590_slot_word(slot: u32) -> usize {
    2 * slot as usize
}

pub fn r634kx_416590_path(a365_nonzero: bool) -> u8 {
    if a365_nonzero {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 4176E0 -- gait state machine
// ---------------------------------------------------------------------------

pub const R634KX_4176E0_STATE: u32 = 2048;
pub const R634KX_4176E0_SPEED: u32 = 1996;
pub const R634KX_4176E0_ERR: u32 = 2042;
pub const R634KX_4176E0_FLOAT: u32 = 2036;
pub const R634KX_4176E0_LAST_FIELD: u32 = 1716;
pub const R634KX_4176E0_LAST_STATE: u32 = 0x005C_CE28;
pub const R634KX_4176E0_GLOBAL: u32 = 0x0085_3B5C;
pub const R634KX_4176E0_THRESHOLD: u32 = 0x0059_1E20;
pub const R634KX_4176E0_SPEED_FAST: i32 = 32;
pub const R634KX_4176E0_SPEED_MAX: i32 = 256;
pub const R634KX_4176E0_ERR_LIMIT: i32 = 5;
pub const R634KX_4176E0_THRESHOLD_BITS: u32 = 0x400F_0CB3;

pub fn r634kx_4176e0_abs_err(err_hi: i32) -> i32 {
    let v = err_hi >> 16;
    if v <= 0 {
        -v
    } else {
        v
    }
}

/// `probe_a` is 4175F0, `probe_b` is 417570, `fbits` is the float at +2036.
pub fn r634kx_4176e0_next(
    state: u32,
    speed: i32,
    err_hi: i32,
    probe_a: bool,
    probe_b: bool,
    fbits: u32,
    threshold_bits: u32,
) -> u32 {
    let abs_err = r634kx_4176e0_abs_err(err_hi);
    let err_ok = abs_err <= R634KX_4176E0_ERR_LIMIT;
    let f_abs = f32::from_bits(fbits).abs();
    let f_gt = f_abs as f64 > f32::from_bits(threshold_bits) as f64;
    match state {
        1 => {
            if speed > 256 {
                5
            } else if speed > 32 {
                4
            } else if probe_a {
                3
            } else if err_ok {
                2
            } else {
                1
            }
        }
        2 => {
            if speed > 256 {
                5
            } else if speed > 32 {
                4
            } else if err_ok {
                if probe_b {
                    6
                } else {
                    2
                }
            } else {
                1
            }
        }
        3 => 1,
        4 => {
            if speed > 256 {
                5
            } else if speed >= 32 {
                if probe_b {
                    6
                } else {
                    4
                }
            } else {
                1
            }
        }
        5 => {
            if speed < 32 {
                if err_ok {
                    if probe_b {
                        6
                    } else {
                        2
                    }
                } else {
                    1
                }
            } else {
                5
            }
        }
        6 => {
            if speed > 256 {
                5
            } else if err_ok {
                if f_gt {
                    2
                } else {
                    6
                }
            } else {
                1
            }
        }
        _ => 2,
    }
}

pub fn r634kx_4176e0_returns(result: u32) -> bool {
    result != 0
}

pub fn r634kx_4176e0_last_update(old_last: u32, new_state: u32) -> (u32, bool) {
    let updated = old_last != new_state && new_state != 0 && (new_state <= 1 || new_state == 5);
    (new_state, updated)
}

// ---------------------------------------------------------------------------
// 4A1BB0 -- row list draw plan
// ---------------------------------------------------------------------------

pub const R634KX_4A1BB0_MODE: u32 = 0x0072_B834;
pub const R634KX_4A1BB0_CTX: u32 = 0x0072_B82C;
pub const R634KX_4A1BB0_COLOR_A: u32 = 0xFF00_4A96;
pub const R634KX_4A1BB0_COLOR_B: u32 = 0xFF34_F9D5;
pub const R634KX_4A1BB0_COLOR_NONE: u32 = 0xFFFF_FFFF;
pub const R634KX_4A1BB0_STEP: i32 = 15;
pub const R634KX_4A1BB0_B0_ROWS: [u32; 7] = [3, 4, 5, 6, 7, 8, 9];
pub const R634KX_4A1BB0_B1_ROWS_A: [u32; 3] = [18, 19, 20];
pub const R634KX_4A1BB0_B1_ROWS_B: [u32; 2] = [21, 22];
pub const R634KX_4A1BB0_B2_ROWS: [u32; 7] = [10, 11, 12, 13, 14, 15, 16];
pub const R634KX_4A1BB0_B2_EXTRA: u32 = 17;
pub const R634KX_4A1BB0_B1_LABEL2_Y: i32 = 75;
pub const R634KX_4A1BB0_B1_B_START_Y: i32 = 90;

pub fn r634kx_4a1bb0_colors(sub490430: bool) -> (u32, u32) {
    if sub490430 {
        (R634KX_4A1BB0_COLOR_A, R634KX_4A1BB0_COLOR_A)
    } else {
        (R634KX_4A1BB0_COLOR_B, R634KX_4A1BB0_COLOR_NONE)
    }
}

pub fn r634kx_4a1bb0_rows_a(mode: u32) -> &'static [u32] {
    match mode {
        0 => &R634KX_4A1BB0_B0_ROWS,
        1 => &R634KX_4A1BB0_B1_ROWS_A,
        2 => &R634KX_4A1BB0_B2_ROWS,
        _ => &[],
    }
}

pub fn r634kx_4a1bb0_rows_b(mode: u32) -> &'static [u32] {
    if mode == 1 {
        &R634KX_4A1BB0_B1_ROWS_B
    } else {
        &[]
    }
}

pub fn r634kx_4a1bb0_extra(mode: u32) -> Option<u32> {
    if mode == 2 {
        Some(R634KX_4A1BB0_B2_EXTRA)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 4940B0 -- widget key handler
// ---------------------------------------------------------------------------

pub const R634KX_4940B0_FLAG_BIT: u8 = 1;
pub const R634KX_4940B0_WORD88: u32 = 88;
pub const R634KX_4940B0_WORD104: u32 = 104;
pub const R634KX_4940B0_WORD124: u32 = 124;
pub const R634KX_4940B0_DWORD132: u32 = 132;
pub const R634KX_4940B0_KEY_ENTER: u16 = 13;
pub const R634KX_4940B0_KEY_ESC: u16 = 27;
pub const R634KX_4940B0_KEY_HOME: u16 = 0x4800;
pub const R634KX_4940B0_KEY_DEC: u16 = 0x4D00;
pub const R634KX_4940B0_KEY_INC: u16 = 0x5000;
pub const R634KX_4940B0_ROUTE_DEC: u32 = 0x0049_0620;
pub const R634KX_4940B0_ROUTE_INC: u32 = 0x0049_0950;
pub const R634KX_4940B0_PREP: [i32; 2] = [36, 127];
pub const R634KX_4940B0_ROW_TABLE: u32 = 0x0068_DB34;
pub const R634KX_4940B0_ROW_STRIDE: u32 = 70;
pub const R634KX_4940B0_ROW_FLAG_BIT: u32 = 0x20;

pub fn r634kx_4940b0_ignored(flag8: u8) -> bool {
    flag8 & R634KX_4940B0_FLAG_BIT != 0
}

pub fn r634kx_4940b0_enter_toggles(word104: u16, dialog_ok: bool) -> bool {
    word104 != 0 && dialog_ok
}

pub fn r634kx_4940b0_escape_clears(word104: u16, current: bool) -> bool {
    word104 != 0 && current
}

pub fn r634kx_4940b0_route_gate(word104: u16, current: bool) -> bool {
    word104 == 0 || current
}

pub fn r634kx_4940b0_route(key: u16) -> Option<u32> {
    match key {
        R634KX_4940B0_KEY_HOME => Some(R634KX_4940B0_ROUTE_DEC),
        R634KX_4940B0_KEY_DEC | R634KX_4940B0_KEY_INC => Some(R634KX_4940B0_ROUTE_INC),
        _ => None,
    }
}

pub fn r634kx_4940b0_row_has_handler(flags: u32) -> bool {
    flags & R634KX_4940B0_ROW_FLAG_BIT != 0
}

pub fn r634kx_4940b0_row_entry(x: u32, y: u32) -> u32 {
    R634KX_4940B0_ROW_STRIDE * (x >> 16) + R634KX_4940B0_ROW_STRIDE * (y >> 16)
}

// ---------------------------------------------------------------------------
// 537C00 -- audio pan corner classification
// ---------------------------------------------------------------------------

pub const R634KX_537C00_D729284: u32 = 0x0072_9284;
pub const R634KX_537C00_TABLE: u32 = 0x008A_CED2;
pub const R634KX_537C00_SOUND: u32 = 0x008A_A5C0;
pub const R634KX_537C00_BOUND_ZERO: u32 = 0x0000_0000;
pub const R634KX_537C00_BOUND_X: u32 = 0x4570_0000;
pub const R634KX_537C00_BOUND_Y_LO: u32 = 0x42F0_0000;
pub const R634KX_537C00_BOUND_Y_HI: u32 = 0x44FF_0000;
pub const R634KX_537C00_BOUND_Z_HI: u32 = 0x3F80_0000;
pub const R634KX_537C00_Z_CONST: u32 = 0x3780_0080;
pub const R634KX_537C00_SCALE_CONST: u32 = 0x3F7F_FF00;
pub const R634KX_537C00_WORD_OFFSETS: [u32; 4] = [0x5C2E_D0, 0x5C2E_F0, 0x5C2F_10, 0x5C2F_30];

pub fn r634kx_537c00_valid(table_word: u32, d729284: u32) -> bool {
    (table_word >> 16) != 0xFFFF && d729284 == 0
}

pub fn r634kx_537c00_classify(x_bits: u32, y_bits: u32, z_bits: u32) -> u8 {
    if (z_bits as i32) < 0 || (z_bits as i32) >= R634KX_537C00_BOUND_Z_HI as i32 {
        return 16;
    }
    let mut code = 0u8;
    if (y_bits as i32) < 0 || (y_bits as i32) < R634KX_537C00_BOUND_Y_LO as i32 {
        code = 8;
    } else if (y_bits as i32) > R634KX_537C00_BOUND_Y_HI as i32 {
        code = 4;
    }
    if (x_bits as i32) < 0 || (x_bits as i32) < R634KX_537C00_BOUND_ZERO as i32 {
        code |= 1;
    } else if (x_bits as i32) > R634KX_537C00_BOUND_X as i32 {
        code |= 2;
    }
    code
}

pub fn r634kx_537c00_quad(a2: f32, a3: f32, a4: f32, a5: f32) -> [u8; 4] {
    let z = R634KX_537C00_Z_CONST;
    [
        r634kx_537c00_classify(a2.to_bits(), a4.to_bits(), z),
        r634kx_537c00_classify(a3.to_bits(), a4.to_bits(), z),
        r634kx_537c00_classify(a3.to_bits(), a5.to_bits(), z),
        r634kx_537c00_classify(a2.to_bits(), a5.to_bits(), z),
    ]
}

pub fn r634kx_537c00_table_index(a1: u32) -> u32 {
    a1 * 5
}

// ---------------------------------------------------------------------------
// 4AF450 -- listbox draw geometry
// ---------------------------------------------------------------------------

pub const R634KX_4AF450_D825D84: u32 = 0x0082_5D84;
pub const R634KX_4AF450_D661980: u32 = 0x0066_1980;
pub const R634KX_4AF450_COLOR_SELECTED: u32 = 0xFFFF_FFFF;
pub const R634KX_4AF450_COLOR_ITEM: u32 = 0xFF34_F9D5;
pub const R634KX_4AF450_COLOR_OVERFLOW: u32 = 0xFF00_4A96;
pub const R634KX_4AF450_ROW_STEP: i32 = 16;
pub const R634KX_4AF450_TOP_MUL: i32 = 16;
pub const R634KX_4AF450_Y_PAD: i32 = 10;
pub const R634KX_4AF450_X_PAD: i32 = 10;
pub const R634KX_4AF450_LABEL_DX: i32 = 26;
pub const R634KX_4AF450_LABEL_DY: i32 = 19;
pub const R634KX_4AF450_ITEM_DY: i32 = 57;

pub fn r634kx_4af450_gate(allow_a: bool, allow_b: bool, probe: bool) -> bool {
    allow_a && allow_b && probe
}

pub fn r634kx_4af450_colors(selected: bool) -> (u32, u32) {
    let label = if selected {
        R634KX_4AF450_COLOR_SELECTED
    } else {
        R634KX_4AF450_COLOR_ITEM
    };
    (label, label)
}

pub fn r634kx_4af450_top(w108: i32, w44: i32) -> i32 {
    (R634KX_4AF450_TOP_MUL * w108).max(w44)
}

pub fn r634kx_4af450_rect(x: i16, y: i32, h: i32, top: i32) -> [i32; 4] {
    [
        x as i32,
        y - R634KX_4AF450_Y_PAD,
        top + x as i32,
        y + R634KX_4AF450_Y_PAD + h,
    ]
}

pub fn r634kx_4af450_label_pos(w42: i32, w12: i32, w14: i32) -> (i32, i32) {
    (
        w42 / 2 + w12 + R634KX_4AF450_LABEL_DX,
        w14 + R634KX_4AF450_LABEL_DY,
    )
}

pub fn r634kx_4af450_item_color(i: u32, selected: u32) -> u32 {
    if i == selected {
        R634KX_4AF450_COLOR_SELECTED
    } else {
        R634KX_4AF450_COLOR_ITEM
    }
}

pub fn r634kx_4af450_item_start(w38: i32) -> (i32, i32) {
    (w38 + R634KX_4AF450_X_PAD, w38 + R634KX_4AF450_ITEM_DY)
}

// ---------------------------------------------------------------------------
// 4F60A0 -- vehicle air/steer drag
// ---------------------------------------------------------------------------

pub const R634KX_4F60A0_D535: u64 = 0x3FE8_0000_0000_0000; // 0.75
pub const R634KX_4F60A0_F53D: u32 = 0x3E4C_CCCD; // 0.2
pub const R634KX_4F60A0_D545: u64 = 0x4000_0000_0000_0000; // 2.0
pub const R634KX_4F60A0_F54D: u32 = 0x3D00_0000; // 0.03125
pub const R634KX_4F60A0_D412_LIMIT: u32 = 0x4120_0000; // 10.0
pub const R634KX_4F60A0_FLAG_504_BIT: u32 = 0x10;
pub const R634KX_4F60A0_FLAG_505_BIT: u32 = 2;
pub const R634KX_4F60A0_COEFF: [f64; 3] = [0.004, 0.006, 0.004];
pub const R634KX_4F60A0_COEFF_LOOSE: [f64; 3] = [0.004, 0.006, 0.002];

pub fn r634kx_4f60a0_enter(
    byte6: u8,
    d1140: u32,
    flags504: u32,
    f128: f32,
    d412_bits: u32,
) -> bool {
    byte6 != 0
        && d1140 != 0
        && flags504 & R634KX_4F60A0_FLAG_504_BIT == 0
        && f128 as f64 > f64::from_bits(R634KX_4F60A0_D535)
        && (d412_bits as i32) > R634KX_4F60A0_D412_LIMIT as i32
}

pub fn r634kx_4f60a0_speed_scale(v29: f64, f1400_bits: u32) -> f64 {
    if f1400_bits & 0x7FFF_FFFF != 0 {
        let rate = f32::from_bits(R634KX_4F60A0_F53D) as f64;
        v29 * (1.0 - f32::from_bits(f1400_bits) as f64 * rate)
    } else {
        v29
    }
}

pub fn r634kx_4f60a0_brake_scale(v29: f64, flag505: u32) -> f64 {
    if flag505 & R634KX_4F60A0_FLAG_505_BIT != 0 {
        v29 * f64::from_bits(R634KX_4F60A0_D545)
    } else {
        v29
    }
}

pub fn r634kx_4f60a0_dragged(v: f64, v29: f64, v33: f64) -> f64 {
    if v33 > 0.0 {
        v - v29 * v33
    } else {
        v
    }
}

/// Row terms are `[|m52|, |m64|, |m76|]` for x and `[|m60|, |m72|, |m84|]`
/// for z; `tight` selects the 0.004 z coefficient (flag504 bit 0x10).
pub fn r634kx_4f60a0_lateral(
    x: f32,
    z: f32,
    x_row: [f64; 3],
    z_row: [f64; 3],
    tight: bool,
) -> (f32, f32) {
    let c = if tight {
        R634KX_4F60A0_COEFF
    } else {
        R634KX_4F60A0_COEFF_LOOSE
    };
    let scale = f32::from_bits(R634KX_4F60A0_F54D) as f64;
    let wx = c[0] * x_row[0] + c[1] * x_row[1] + c[2] * x_row[2];
    let wz = c[0] * z_row[0] + c[1] * z_row[1] + c[2] * z_row[2];
    let xd = x as f64;
    let zd = z as f64;
    let v15 = wx * xd * xd * scale;
    let v16 = scale * (wz * zd * zd);
    let nx = xd + if x <= 0.0 { v15 } else { -v15 };
    let nz = zd + if z <= 0.0 { v16 } else { -v16 };
    (nx as f32, nz as f32)
}

// ---------------------------------------------------------------------------
// 4EE620 -- RGBA -> 15-bit resample
// ---------------------------------------------------------------------------

pub const R634KX_4EE620_FLAG_TOP: u16 = 0x8000;
pub const R634KX_4EE620_ALPHA_A12: u8 = 0x40;
pub const R634KX_4EE620_ALPHA_A11: u8 = 0x80;
pub const R634KX_4EE620_ALPHA_A10: u8 = 0xC4;
pub const R634KX_4EE620_ALPHA_A9: u8 = 0xFF;

pub fn r634kx_4ee620_pack(r: u8, g: u8, b: u8, a: u8) -> u16 {
    let top = if a != 0 { R634KX_4EE620_FLAG_TOP } else { 0 };
    ((b >> 3) as u16) << 10 | ((g >> 3) as u16) << 5 | ((r >> 3) as u16) | top
}

/// Returns 12/11/10/9 for the remap argument, or 0 for the direct pack.
pub fn r634kx_4ee620_remap_which(
    alpha: u8,
    has_a12: bool,
    has_a11: bool,
    has_a10: bool,
    has_a9: bool,
) -> u8 {
    if has_a12 && alpha < R634KX_4EE620_ALPHA_A12 {
        12
    } else if has_a11 && alpha < R634KX_4EE620_ALPHA_A11 {
        11
    } else if has_a10 && alpha < R634KX_4EE620_ALPHA_A10 {
        10
    } else if !has_a9 || alpha == R634KX_4EE620_ALPHA_A9 {
        0
    } else {
        9
    }
}

/// Enumerates (row, column) source indices in the exact loop order.
pub fn r634kx_4ee620_indices(
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    flip_x: bool,
    flip_y: bool,
) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    let v24 = a3 as f32 / a6 as f32;
    let (i_start, i_end, i_step): (i32, i32, i32) = if flip_y {
        (a6 as i32 - 1, -1, -1)
    } else {
        (0, a6 as i32, 1)
    };
    let (j_start, j_end, j_step): (i32, i32, i32) = if flip_x {
        (a5 as i32 - 1, -1, -1)
    } else {
        (0, a5 as i32, 1)
    };
    let mut i = i_start;
    while i != i_end {
        let row = (i as f64 * v24 as f64) as i32;
        let mut v25: f32 = if flip_x { a5 as f32 } else { 0.0 };
        let v23: f32 = if flip_x {
            -(a4 as f32 / a5 as f32)
        } else {
            a4 as f32 / a5 as f32
        };
        let mut j = j_start;
        while j != j_end {
            out.push((row, v25 as i32));
            v25 += v23;
            j += j_step;
        }
        i += i_step;
    }
    out
}

// ---------------------------------------------------------------------------
// 459EE0 / 45A210 -- symmetric half-extent bounds checks
// ---------------------------------------------------------------------------

pub const R634KX_459EE0_GLOBALS: [u32; 18] = [
    0x0068_13F4,
    0x0068_13F8,
    0x0068_13FC,
    0x0068_1400,
    0x0068_1404,
    0x0068_1408,
    0x0068_140C,
    0x0068_1410,
    0x0068_1414,
    0x0068_143C,
    0x0068_1440,
    0x0068_1444,
    0x0068_1454,
    0x0068_1458,
    0x0068_145C,
    0x0068_1460,
    0x0068_1464,
    0x0068_1468,
];
pub const R634KX_45A210_GLOBALS: [u32; 18] = [
    0x0068_1418,
    0x0068_141C,
    0x0068_1420,
    0x0068_1424,
    0x0068_1428,
    0x0068_142C,
    0x0068_1430,
    0x0068_1434,
    0x0068_1438,
    0x0068_1448,
    0x0068_144C,
    0x0068_1450,
    0x0068_1454,
    0x0068_1458,
    0x0068_145C,
    0x0068_1460,
    0x0068_1464,
    0x0068_1468,
];

pub fn r634kx_459ee0_accept(x: f64, y: f64, z: f64, half: [f32; 3]) -> bool {
    !(z > half[2] as f64
        || -half[2] as f64 > z
        || x > half[0] as f64
        || -half[0] as f64 > x
        || y > half[1] as f64
        || -half[1] as f64 > y)
}

pub fn r634kx_45a210_accept(x: f64, y: f64, z: f64, half: [f32; 3]) -> bool {
    r634kx_459ee0_accept(x, y, z, half)
}

/// One projected row: a3 * c3 + a4 * c4 + a5 * c5 + bias.
pub fn r634kx_45a210_row(a3: f32, a4: f32, a5: f32, c: [f32; 3], bias: f32) -> f32 {
    a3 * c[0] + a4 * c[1] + a5 * c[2] + bias
}

/// Velocity component: a4 * u + a3 * v + a5 * w (decompiler order).
pub fn r634kx_459ee0_linear(a4: f32, a3: f32, a5: f32, u: f32, v: f32, w: f32) -> f32 {
    a4 * u + a3 * v + a5 * w
}

pub fn r634kx_45a210_negated(v: f32) -> f32 {
    -v
}

// ---------------------------------------------------------------------------
// 438790 -- chat log scroll and line flags
// ---------------------------------------------------------------------------

pub const R634KX_438790_FIRST_ROW: i32 = 7;
pub const R634KX_438790_SLOT_STRIDE: u32 = 12;
pub const R634KX_438790_SLOT_BASE: u32 = 0x0064_F9D0;
pub const R634KX_438790_FLAG_CLOSE: u8 = 0x40;
pub const R634KX_438790_FLAG_WIND: u8 = 0x20;
pub const R634KX_438790_FLAG_WIN2: u8 = 0x80;
pub const R634KX_438790_OPEN: u8 = b'{';
pub const R634KX_438790_CLOSE: u8 = b'}';
pub const R634KX_438790_CONSTANTS: [u32; 5] = [
    0x3E80_0000,
    0x3E80_0000,
    0x3F00_0000,
    0x3F80_0000,
    0x41A0_0000,
];
pub const R634KX_438790_D915: u64 = 0x3FD3_3333_3333_3333;
pub const R634KX_438790_D91D: u64 = 0x3FE9_9999_9999_999A;
pub const R634KX_438790_E4: u32 = 0x007C_4CE4;
pub const R634KX_438790_F4: u32 = 0x007C_4CF4;
pub const R634KX_438790_F8: u32 = 0x007C_4CF8;
pub const R634KX_438790_C0: u32 = 0x0082_87C0;
pub const R634KX_438790_S1C: u32 = 0x0082_581C;

pub fn r634kx_438790_metrics(a: f64, b: f64, count: u32) -> (f64, f64) {
    let c: Vec<f64> = R634KX_438790_CONSTANTS
        .iter()
        .map(|&v| f32::from_bits(v) as f64)
        .collect();
    let v0 = c[0] + c[1] + c[2] + c[3];
    let v1 = c[4] * a + v0;
    let mut step = v0 + c[4] * b - v1;
    if count != 0 {
        step /= count as f64;
    }
    (v1, step)
}

pub fn r634kx_438790_v7(e4: u32, f8: u32, f4: u32, probe: bool) -> bool {
    e4 == 9 && f8 == 0 && f4 == 0 && probe
}

pub fn r634kx_438790_line_flags(is_close: bool, text: &str) -> u8 {
    let mut flags = 0u8;
    if is_close {
        flags |= R634KX_438790_FLAG_CLOSE;
    }
    if text.eq_ignore_ascii_case("wind") {
        flags |= R634KX_438790_FLAG_WIND;
    }
    if text.eq_ignore_ascii_case("win2") {
        flags |= R634KX_438790_FLAG_WIN2;
    }
    flags
}

/// Returns (callee, argument) for the first-char branch of the loop.
pub fn r634kx_438790_control(ch: u8, c0_bit: bool) -> (u32, u32) {
    if c0_bit && ch == R634KX_438790_OPEN {
        (0x0053_3770, 0)
    } else if ch == R634KX_438790_CLOSE {
        (0x0053_34F0, 7)
    } else {
        (0x0053_34F0, 3)
    }
}

pub fn r634kx_438790_slot(row: u32) -> u32 {
    R634KX_438790_SLOT_BASE + R634KX_438790_SLOT_STRIDE * row
}

// ---------------------------------------------------------------------------
// 503480 -- script opcode interpreter
// ---------------------------------------------------------------------------

pub const R634KX_503480_TABLE_BASE: u32 = 0x005B_D414;
pub const R634KX_503480_ENTRY_STRIDE: u32 = 5;
pub const R634KX_503480_ENTRY_BYTES: u32 = 20;
pub const R634KX_503480_VISIT_STRIDE: u32 = 10;
pub const R634KX_503480_HANDLER_PFM: u32 = 0x0050_2F40;
pub const R634KX_503480_HANDLER_DWORD: u32 = 0x0050_3040;
pub const R634KX_503480_OPCODE_DWORD: u32 = 4;

pub fn r634kx_503480_opcode(word: u32) -> u32 {
    word & 0xFFFF
}

pub fn r634kx_503480_size(word: u32) -> u32 {
    word >> 16
}

pub fn r634kx_503480_handler(op: u32) -> Option<u32> {
    match op {
        0..=3 => Some(R634KX_503480_HANDLER_PFM),
        4 => Some(R634KX_503480_HANDLER_DWORD),
        _ => None,
    }
}

pub fn r634kx_503480_missing(visited: &[bool], present: &[bool]) -> u32 {
    visited
        .iter()
        .zip(present.iter())
        .filter(|(&v, &p)| p && !v)
        .count() as u32
}

// ---------------------------------------------------------------------------
// 482DF0 -- text panel layout
// ---------------------------------------------------------------------------

pub const R634KX_482DF0_TAG_20: u32 = 0x0072_6C20;
pub const R634KX_482DF0_TAG_24: u32 = 0x0072_6C24;
pub const R634KX_482DF0_SLOT: u32 = 0x005B_7614;
pub const R634KX_482DF0_FLAG_10: u32 = 0x0072_6C10;
pub const R634KX_482DF0_TAG_F0: u32 = 0x0072_6CF0;
pub const R634KX_482DF0_TAG_F4: u32 = 0x0072_6CF4;
pub const R634KX_482DF0_TAG_F8: u32 = 0x0072_6CF8;
pub const R634KX_482DF0_TAG_E50: u32 = 0x0072_6E50;
pub const R634KX_482DF0_X0: u32 = 0x0072_6EA0;
pub const R634KX_482DF0_Y0: u32 = 0x0072_6EA4;
pub const R634KX_482DF0_FIRST: u32 = 0x0072_6CFC;
pub const R634KX_482DF0_RECT_X: u32 = 0x0072_6C50;
pub const R634KX_482DF0_RECT_Y: u32 = 0x0072_6C54;
pub const R634KX_482DF0_RECT_2X: u32 = 0x0072_6C5C;
pub const R634KX_482DF0_RECT_2Y: u32 = 0x0072_6C58;
pub const R634KX_482DF0_ANCHOR: u64 = 0x3FE0_0000_0000_0000; // 0.5
pub const R634KX_482DF0_B3: u32 = 0xC170_0000; // -15.0
pub const R634KX_482DF0_BB: u64 = 0xC03E_0000_0000_0000; // -30.0
pub const R634KX_482DF0_C3: u32 = 0x3F00_0000; // 0.5
pub const R634KX_482DF0_C7: u32 = 0x4170_0000; // 15.0
pub const R634KX_482DF0_CB: u32 = 0x420C_0000; // 35.0
pub const R634KX_482DF0_ROW_MUL: i32 = 30;

pub fn r634kx_482df0_clamp_index(a10: i32, a7: i32) -> i32 {
    if a10 >= 0 {
        a10.min(a7 - 1)
    } else {
        0
    }
}

pub fn r634kx_482df0_mix(a: f32, b: f32, k: f64) -> f32 {
    (a as f64 + (b as f64 - a as f64) * k) as f32
}

pub fn r634kx_482df0_height(a4: i32) -> f32 {
    (18 * a4 + 20) as f32
}

pub fn r634kx_482df0_span_max(v36: f32, v38: f32, v40: f32) -> f32 {
    v36.max(v38).max(v40)
}

pub mod r634kx_482df0_local {
    use super::*;
    pub struct Layout {
        pub first: i32,
        pub x0: i32,
        pub y0: i32,
        pub v42: f32,
        pub v43: f32,
        pub rect: [f32; 4],
    }

    /// Inputs after the rect probes: v26..v29, the two v30/v31 spans
    /// (v38/v39 and v40) and v41 = 18*a4 + 20.
    pub fn layout(
        a1: i32,
        v26: f32,
        v27: f32,
        v28: f32,
        v29: f32,
        v38: f32,
        v39: f32,
        v40: f32,
        v41: f32,
        more: bool,
    ) -> Layout {
        let v36 = v29 - v27;
        let v37 = v28 - v26;
        let k = f64::from_bits(R634KX_482DF0_ANCHOR);
        let v34 = r634kx_482df0_mix(v27, v29, k);
        let v35 = r634kx_482df0_mix(v26, v28, k);
        let v43;
        let v42;
        let first;
        if more {
            v43 = v37 + v39 + v41 - 15.0;
            v42 = r634kx_482df0_span_max(v36, v38, v40);
            first = v34 as i32;
        } else {
            let v44 = v38 - 30.0;
            first = (v34 as f64 - v44 as f64 * k) as i32;
            v42 = r634kx_482df0_span_max(v36, v38, v40);
            v43 = v37 + v41;
        }
        let c3 = f32::from_bits(R634KX_482DF0_C3);
        let x0 = (v34 as f64 - v40 as f64 * c3 as f64 + 15.0) as i32;
        let y0 = (30 * a1) as f64 + v35 as f64 - v43 as f64 * c3 as f64 + 35.0;
        let rect = [
            v35 - v43 * c3,
            v34 - v42 * c3,
            v42 * c3 + v34,
            c3 * v43 + v35,
        ];
        Layout {
            first,
            x0,
            y0: y0 as i32,
            v42,
            v43,
            rect,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r634kx_obs(label)
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "{a} != {b}");
    }

    fn close64(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} != {b}");
    }

    #[test]
    fn r634kx_obs_table_well_formed() {
        assert_eq!(R634KX_OBS.len(), 272);
        assert_eq!(R634KX_FUNCS.len(), 24);
        let mut labels = std::collections::BTreeSet::new();
        for o in &R634KX_OBS {
            assert!(labels.insert(o.label), "duplicate {}", o.label);
            assert_eq!(o.vals.len(), 7);
            assert!(o.label.len() >= 8);
        }
        for f in &R634KX_FUNCS {
            let prefix = &f.name[4..];
            assert!(
                R634KX_OBS.iter().any(|o| o.label.starts_with(prefix)),
                "no observation for {}",
                f.name
            );
            assert_eq!(f.sha256.len(), 64);
            assert_ne!(f.fnv64, 0);
            assert_eq!(f.test, format!("r634kx_{}", prefix.to_lowercase()));
            assert!((704..=819).contains(&f.size), "{} size {}", f.name, f.size);
            assert!(!f.semantic.is_empty());
        }
        let bytes: usize = R634KX_FUNCS.iter().map(|f| f.size as usize).sum();
        assert_eq!(bytes, 18832);
        assert_eq!(
            R634KX_FUNCS
                .iter()
                .filter(|f| f.sha256 == R634KX_FUNCS[0].sha256)
                .count(),
            1
        );
    }

    #[test]
    fn r634kx_48fb30() {
        assert_eq!(obs("48FB30.code"), [1448235347; 7]);
        assert_eq!(obs("48FB30.mode"), [0; 7]);
        assert_eq!(obs("48FB30.flag"), [0; 7]);
        assert_eq!(obs("48FB30.ctx"), [6885300; 7]);
        assert_eq!(obs("48FB30.font")[0], 96113160);
        assert_eq!(obs("48FB30.title0")[0], 0x2045_4E4F);
        assert_eq!(obs("48FB30.title1")[0], 0x5941_4C50);
        assert_eq!(obs("48FB30.title2")[0], 0x2D20_5245);
        let mut title = Vec::new();
        for i in 0..3 {
            title.extend_from_slice(&obs(&format!("48FB30.title{i}"))[0].to_le_bytes());
        }
        assert_eq!(&title, b"ONE PLAYER -");

        assert_eq!(R634KX_48FB30_CTX_FONT, 92);
        assert_eq!(R634KX_48FB30_NODE_FLAGS, 8);
        assert_eq!(R634KX_48FB30_NODE_FONT, 20);
        assert_eq!(R634KX_48FB30_NODE_TEXT, 88);
        assert_eq!(R634KX_48FB30_NODE_TAG, 23);
        assert_eq!(R634KX_48FB30_SUBTITLE, 0x0072_9200);

        assert!(r634kx_48fb30_classic(1) && r634kx_48fb30_classic(2));
        assert!(!r634kx_48fb30_classic(0) && !r634kx_48fb30_classic(3));
        assert!(r634kx_48fb30_pursuit(3) && !r634kx_48fb30_pursuit(1));

        assert_eq!(r634kx_48fb30_row_flag(0x00, true), 0x00);
        assert_eq!(r634kx_48fb30_row_flag(0x80, true), 0x00);
        assert_eq!(r634kx_48fb30_row_flag(0x00, false), 0x80);
        assert_eq!(r634kx_48fb30_row_flag(0x81, true), 0x01);

        assert_eq!(r634kx_48fb30_gamelevel_font(2, 0x1234), 0x1234);
        assert_eq!(r634kx_48fb30_gamelevel_font(3, 0x1234), 0);
        assert_eq!(r634kx_48fb30_opponent_flag(3, 0, false), 0x01);
        assert_eq!(r634kx_48fb30_opponent_flag(3, 0, true), 0x81);
        assert_eq!(r634kx_48fb30_opponent_flag(0, 0x81, true), 0x00);
        assert_eq!(r634kx_48fb30_opponent_flag(0, 0x81, false), 0x80);
        assert_eq!(
            r634kx_48fb30_title("ONE PLAYER", "Single Race"),
            "ONE PLAYER - Single Race"
        );
    }

    #[test]
    fn r634kx_4efb80() {
        assert_eq!(obs("4EFB80.code"), [3850982737; 7]);
        assert_eq!(obs("4EFB80.fn547DE0"), [1448235347; 7]);
        assert_eq!(obs("4EFB80.fn4EF280"), [1448235347; 7]);

        assert_eq!(r634kx_4efb80_fce_path("CAR"), "CAR.fce");
        assert_eq!(r634kx_4efb80_tga_path("CAR"), "CAR00.tga");
        assert_eq!(r634kx_4efb80_art_path("CAR"), "CAR.art");
        assert!(r634kx_4efb80_use_tga(1, true));
        assert!(!r634kx_4efb80_use_tga(1, false));
        assert!(!r634kx_4efb80_use_tga(0, true));
        assert_eq!(r634kx_4efb80_color_index(9, 4), Some(1));
        assert_eq!(r634kx_4efb80_color_index(4, 4), Some(0));
        assert_eq!(r634kx_4efb80_color_index(-1, 3), Some(2));
        assert_eq!(r634kx_4efb80_color_index(0, 0), None);
        assert_eq!(r634kx_4efb80_color_word(&[10, 20, 30, 40], 5), Some(20));
        assert_eq!(R634KX_4EFB80_PAL_COUNT, 520);
        assert_eq!(R634KX_4EFB80_PAL_FIRST, 521);
        assert_eq!(R634KX_4EFB80_OBJ_FLAG, 4);
    }

    #[test]
    fn r634kx_571d80() {
        assert_eq!(obs("571D80.code"), [1431787089; 7]);
        assert_eq!(obs("571D80.width"), [128; 7]);
        assert_eq!(obs("571D80.seed0"), [0; 7]);
        assert_eq!(obs("571D80.seed1"), [0; 7]);
        assert_eq!(obs("571D80.seed2"), [0; 7]);
        assert_eq!(R634KX_571D80_SEED_WORD, 0x0057_0650);

        use R634Kx571Gate::*;
        assert_eq!(r634kx_571d80_gate(true, false), CopyContinue);
        assert_eq!(r634kx_571d80_gate(true, true), Stop);
        assert_eq!(r634kx_571d80_gate(false, false), Stop);
        assert_eq!(r634kx_571d80_gate(false, true), Continue);
        assert_eq!(R634KX_571D80_COPY_DWORDS, 5);

        assert_eq!(r634kx_571d80_selected_bits(0b1111, 4), vec![0, 1, 2]);
        assert_eq!(r634kx_571d80_selected_bits(0b1111, 1), Vec::<u32>::new());
        assert_eq!(r634kx_571d80_selected_bits(0b1001, 4), vec![0]);
        assert_eq!(r634kx_571d80_seed_bits(0x8000_0001), vec![0]);
        assert_eq!(r634kx_571d80_seed_bits(0).len(), 0);
        assert_eq!(r634kx_571d80_seed_bits(0x7FFF_FFFF).len(), 31);
        assert_eq!(r634kx_571d80_entry_offset(3), 300);
        assert_eq!(r634kx_571d80_swap(0x0102_0304), 0x0403_0201);
        assert_eq!(r634kx_571d80_encode_width(128), 256);
        assert_eq!(R634KX_571D80_ARG_DIRECT, 172);
        assert_eq!(R634KX_571D80_ARG_SEED, 28);
        assert_eq!(R634KX_571D80_SEED_DWORDS, 20);
        assert_eq!(R634KX_571D80_MASK_OFF, 80);
        assert_eq!(R634KX_571D80_COUNT_OFF, 132);
        assert_eq!(R634KX_571D80_DATA_OFF, 136);
    }

    #[test]
    fn r634kx_4673b0() {
        assert_eq!(obs("4673B0.state"), [0; 7]);
        assert_eq!(obs("4673B0.cur"), [0; 7]);
        assert_eq!(obs("4673B0.errptr"), [0; 7]);
        assert_eq!(obs("4673B0.flag"), [0; 7]);
        assert_eq!(obs("4673B0.ctl826074"), [0; 7]);
        assert_eq!(obs("4673B0.ctl826080"), [0; 7]);
        assert_eq!(obs("4673B0.bytesa28"), [0; 7]);

        assert_eq!(r634kx_4673b0_banner(3, 2, 5), "Downloading Updates 2/5...");
        assert_eq!(r634kx_4673b0_banner(0, 0, 0), "Initializing");
        assert_eq!(r634kx_4673b0_banner(1, 0, 0), "Verifying file i");
        assert_eq!(r634kx_4673b0_banner(2, 0, 0), "Checking for upd");
        assert_eq!(r634kx_4673b0_banner(4, 0, 0), "Installing upda");
        assert_eq!(r634kx_4673b0_banner(9, 0, 0), "Transmission er");
        assert_eq!(r634kx_4673b0_banner(10, 0, 0), "Disk full please");
        assert_eq!(r634kx_4673b0_banner(11, 0, 0), "Unknown error");

        assert_eq!(r634kx_4673b0_progress(3, 1, 4), Some(25));
        assert_eq!(r634kx_4673b0_progress(3, 3, 4), Some(75));
        assert_eq!(r634kx_4673b0_progress(3, 0, 0), Some(0));
        assert_eq!(r634kx_4673b0_progress(4, 0, 0), Some(100));
        assert_eq!(r634kx_4673b0_progress(5, 1, 9), Some(100));
        assert_eq!(r634kx_4673b0_progress(0, 1, 9), None);
        assert_eq!(r634kx_4673b0_next_code(7), 10);
        assert_eq!(r634kx_4673b0_next_code(5), 0);
        assert!(r634kx_4673b0_clears_a28(1));
        assert!(!r634kx_4673b0_clears_a28(0));
        assert_eq!(R634KX_4673B0_LABELS[3], "Installing upda");
        assert_eq!(R634KX_4673B0_LABELS[4], "");
    }

    #[test]
    fn r634kx_48d5c0() {
        assert_eq!(obs("48D5C0.flag"), [0; 7]);
        for name in [
            "v14", "v18", "v1c", "v20", "v24", "v28", "v2c", "v30", "v34", "v38",
        ] {
            assert_eq!(obs(&format!("48D5C0.{name}")), [0; 7], "{name}");
        }
        assert_eq!(obs("48D5C0.snapA0"), [1; 7]);
        assert_eq!(obs("48D5C0.snapA22"), [1; 7]);
        assert_eq!(obs("48D5C0.snapA4"), [1; 7]);
        assert_eq!(obs("48D5C0.snapB0"), [1; 7]);
        assert_eq!(obs("48D5C0.snapB22"), [4; 7]);

        let a = r634kx_48d5c0_triple(5, 5, 4);
        assert_eq!((a.special, a.enabled, a.index), (1, 0, 4));
        let b = r634kx_48d5c0_triple(3, 5, 4);
        assert_eq!((b.special, b.enabled, b.index), (0, 1, 2));
        let c = r634kx_48d5c0_triple(0, 5, 4);
        assert_eq!((c.special, c.enabled, c.index), (0, 0, 0));
        let d = r634kx_48d5c0_triple(3, 3, 2);
        assert_eq!((d.special, d.enabled, d.index), (1, 0, 2));

        assert_eq!(r634kx_48d5c0_index_pair(0), (0, 0));
        assert_eq!(r634kx_48d5c0_index_pair(4), (1, 3));
        assert_eq!(r634kx_48d5c0_bool_slot(false, 1, 0), (9, 1));
        assert_eq!(r634kx_48d5c0_bool_slot(true, 1, 0), (10, 0));
        assert_eq!(r634kx_48d5c0_bool_slot(true, 0, 1), (10, 1));
        assert_eq!(r634kx_48d5c0_ddf90_args(0, 5, 6), (5, 6, 0));
        assert_eq!(r634kx_48d5c0_ddf90_args(3, 5, 6), (5, 2, 1));
        assert_eq!(r634kx_48d5c0_node_index(2 << 16, 4 << 16), 420);
        assert_eq!(r634kx_48d5c0_snapshot_addr(true), 0x007C_3DC8);
        assert_eq!(r634kx_48d5c0_snapshot_addr(false), 0x007C_3D68);
        assert_eq!(R634KX_48D5C0_SOURCE, 0x0072_8B3C);
    }

    #[test]
    fn r634kx_4077a0() {
        assert_eq!(obs("4077A0.cf8"), [0; 7]);
        assert_eq!(obs("4077A0.cfc"), [0; 7]);
        let g = (obs("4077A0.gateH")[0] as u64) << 32 | obs("4077A0.gateL")[0] as u64;
        assert_eq!(f64::from_bits(g), 35.0);
        assert_eq!(obs("4077A0.g853")[0], 559);

        assert_eq!(f32::from_bits(R634KX_4077A0_F_PLUS[0]), 30.0);
        assert_eq!(f32::from_bits(R634KX_4077A0_F_PLUS[1]), 100.0);
        assert_eq!(f32::from_bits(R634KX_4077A0_F_PLUS[2]), 50.0);
        assert_eq!(f32::from_bits(R634KX_4077A0_F_SMALL[0]), 5.0);
        assert_eq!(f32::from_bits(R634KX_4077A0_F_SMALL[1]), 34.0);
        assert_eq!(f32::from_bits(R634KX_4077A0_F_ENTER4[0]), 100.0);
        assert_eq!(f32::from_bits(R634KX_4077A0_F_ENTER4[1]), 50.0);
        assert_eq!(f32::from_bits(R634KX_4077A0_F_ENTER4[2]), 10.0);

        assert_eq!(r634kx_4077a0_state2(true, true), 3);
        assert_eq!(r634kx_4077a0_state2(false, true), 2);
        assert_eq!(r634kx_4077a0_state2(true, false), 2);
        assert_eq!(r634kx_4077a0_state3(true, false), 2);
        assert_eq!(r634kx_4077a0_state3(false, true), 4);
        assert_eq!(r634kx_4077a0_state3(false, false), 3);
        assert_eq!(r634kx_4077a0_state4(true), 3);
        assert_eq!(r634kx_4077a0_state4(false), 4);
        assert_eq!(r634kx_4077a0_state5(true), 4);
        assert_eq!(r634kx_4077a0_state5(false), 5);
        assert_eq!(r634kx_4077a0_state7(1), 7);
        assert_eq!(r634kx_4077a0_state7(0), 5);
        assert_eq!(r634kx_4077a0_default_state(), 7);
        assert!(!r634kx_4077a0_flag_adds2(0, 0));
        assert!(r634kx_4077a0_flag_adds2(0, 1));
        assert_eq!(r634kx_4077a0_default_tag_field(), 660);
        assert_eq!(R634KX_4077A0_STATE, 648);
    }

    #[test]
    fn r634kx_4549c0() {
        assert_eq!(obs("4549C0.code"), [1431787089; 7]);
        let scale = obs("4549C0.scale")[0];
        let bias = obs("4549C0.bias")[0];
        assert_eq!(scale, R634KX_4549C0_SCALE);
        assert_eq!(bias, R634KX_4549C0_BIAS);
        close(f32::from_bits(scale), 0.8);
        close(f32::from_bits(bias), 0.2);
        assert_eq!(obs("4549C0.tail")[0], 1898058528);

        close(r634kx_4549c0_alpha(0, 0, scale, bias), 1.0);
        close(r634kx_4549c0_alpha(0, 0x3F00_0000, scale, bias), 0.6);
        close(r634kx_4549c0_alpha(0, 0x3F80_0000, scale, bias), 0.2);
        assert_eq!(r634kx_4549c0_alpha(0, 0x3F80_0001, scale, bias), 0.0);
        assert_eq!(r634kx_4549c0_alpha(0x80, 0, scale, bias), 0.0);
        assert_eq!(r634kx_4549c0_alpha(0, 0x7FC0_0000, scale, bias), 0.0);

        assert_eq!(r634kx_4549c0_flag_or(&[0x10, 0x01, 0x04]), 0x15);
        assert_eq!(r634kx_4549c0_flag_and(&[0x13, 0x11, 0x17]), 0x11);
        assert_eq!(r634kx_4549c0_flag_and(&[]), 0xFF);
        assert_eq!(R634KX_4549C0_VERTEX_STRIDE, 32);
        assert_eq!(R634KX_4549C0_FLAGS_OFF, 20);
    }

    #[test]
    fn r634kx_51a9d0() {
        assert_eq!(obs("51A9D0.code"), [1431720531; 7]);
        assert_eq!(obs("51A9D0.measure"), [2304069971; 7]);
        assert_eq!(R634KX_51A9D0_DEFAULT_WORDS.len(), 6);
        assert_eq!(R634KX_51A9D0_DEFAULT_WORDS[0], (100, "UDA3"));
        assert_eq!(R634KX_51A9D0_DEFAULT_WORDS[5], (120, "DDA5"));
        assert_eq!(
            R634KX_51A9D0_COPY_WORDS,
            [(150, 12), (148, 14), (152, 88), (154, 90)]
        );
        assert_eq!(R634KX_51A9D0_MEASURE_WORDS, [132, 136, 134, 138, 142, 140]);
        assert_eq!(R634KX_51A9D0_TWO_WORDS, [(152, 154), (160, 162)]);

        assert_eq!(r634kx_51a9d0_clamp(0xFFFF), 0);
        assert_eq!(r634kx_51a9d0_clamp(0xFFF0), 0);
        assert_eq!(r634kx_51a9d0_clamp(0), 0);
        assert_eq!(r634kx_51a9d0_clamp(1), 1);
        assert_eq!(r634kx_51a9d0_clamp(5), 5);
        assert_eq!(r634kx_51a9d0_measure_word(12), 12);
        assert_eq!(r634kx_51a9d0_measure_word(0xFFF0), 0);

        assert_eq!(r634kx_51a9d0_default_xy(0, 10, 0, 20, 5), (10, 205));
        assert_eq!(r634kx_51a9d0_default_xy(7, 10, 9, 20, 5), (7, 9));
        assert_eq!(r634kx_51a9d0_default_xy(0, 10, 9, 20, 5), (10, 9));
        assert_eq!(r634kx_51a9d0_default_xy(7, 10, 0, 20, 5), (7, 205));
        assert_eq!(r634kx_51a9d0_word156(204, 4, 6), 202);
        assert_eq!(r634kx_51a9d0_pair(true, (1, 2), (3, 4)), (3, 4));
        assert_eq!(r634kx_51a9d0_pair(false, (1, 2), (3, 4)), (1, 2));
        assert_eq!(R634KX_51A9D0_FALLBACK_BIAS, 180);
        assert_eq!(R634KX_51A9D0_POS_FIELD, 90);
    }

    #[test]
    fn r634kx_499910() {
        assert_eq!(obs("499910.flag"), [0; 7]);
        assert_eq!(obs("499910.w650E"), [0; 7]);
        assert_eq!(obs("499910.d6518"), [0; 7]);
        assert_eq!(obs("499910.d651C"), [0; 7]);
        assert_eq!(obs("499910.mode"), [0; 7]);
        assert_eq!(obs("499910.vAF24"), [0; 7]);
        for name in ["n350", "n35C", "n360", "n364", "n368", "n36C"] {
            assert_eq!(obs(&format!("499910.{name}")), [0; 7]);
        }

        assert!(!r634kx_499910_should_refresh(0, 0, 0));
        assert!(r634kx_499910_should_refresh(2, 1, 1));
        assert!(!r634kx_499910_should_refresh(1, 1, 1));
        assert!(!r634kx_499910_should_refresh(2, 0, 1));
        assert!(!r634kx_499910_should_refresh(2, 1, 0));

        assert_eq!(r634kx_499910_field(3), 3);
        assert_eq!(r634kx_499910_field(0), 2);
        assert_eq!(r634kx_499910_field(2), 2);

        assert_eq!(r634kx_499910_pick(0, 0), Some((0x0072_B350, 166)));
        assert_eq!(r634kx_499910_pick(0, 3), Some((0x0072_B368, 236)));
        assert_eq!(r634kx_499910_pick(1, 0), Some((0x0072_B360, 236)));
        assert_eq!(r634kx_499910_pick(1, 3), Some((0x0072_B35C, 236)));
        assert_eq!(r634kx_499910_pick(2, 0), Some((0x0072_B36C, 236)));
        assert_eq!(r634kx_499910_pick(2, 3), Some((0x0072_B36C, 236)));
        assert_eq!(r634kx_499910_pick(3, 0), None);
        assert_eq!(r634kx_499910_pick(3, 2), None);
        assert_eq!(r634kx_499910_pick(3, 3), None);
        assert_eq!(r634kx_499910_pick(3, 1), Some((0x0072_B364, 236)));
        assert_eq!(r634kx_499910_pick(3, 4), Some((0x0072_B364, 236)));
        assert_eq!(r634kx_499910_pick(4, 0), None);

        assert_eq!(r634kx_499910_apply_flag(0), 1);
        assert_eq!(r634kx_499910_clear_flag(0x81), 0x80);
        assert_eq!(R634KX_499910_NODE_FIELDS[0], (0x0072_B350, 166));
    }

    #[test]
    fn r634kx_4aa640() {
        assert_eq!(obs("4AA640.code"), [3850982738; 7]);
        assert_eq!(obs("4AA640.mode"), [0; 7]);
        assert_eq!(obs("4AA640.flag"), [0; 7]);
        assert_eq!(obs("4AA640.find"), [3850982737; 7]);

        assert_eq!(r634kx_4aa640_branch(3, 0), 0);
        assert_eq!(r634kx_4aa640_branch(3, 5), 2);
        assert_eq!(r634kx_4aa640_branch(1, 0), 1);
        assert_eq!(r634kx_4aa640_branch(2, 7), 1);
        assert_eq!(r634kx_4aa640_branch(0, 0), 2);
        assert_eq!(r634kx_4aa640_branch(4, 0), 2);

        assert_eq!(R634KX_4AA640_OPS[0], [0, 0, 1, 2, 1, 2, 1, 2]);
        assert_eq!(R634KX_4AA640_OPS[1], [1, 2, 1, 2, 1, 2, 1, 2]);
        assert_eq!(R634KX_4AA640_OPS[2], [1, 2, 0, 0, 0, 0, 0, 0]);
        for node in 0..8 {
            assert_eq!(r634kx_4aa640_op(1, node), R634KX_4AA640_OPS[1][node]);
        }
        assert_eq!(r634kx_4aa640_apply(0x00, 0), 0x00);
        assert_eq!(r634kx_4aa640_apply(0x81, 0), 0x00);
        assert_eq!(r634kx_4aa640_apply(0x80, 1), 0x81);
        assert_eq!(r634kx_4aa640_apply(0x00, 2), 0x81);
        assert_eq!(r634kx_4aa640_apply(0x81, 2), 0x81);
        assert_eq!(r634kx_4aa640_apply(0x01, 1), 0x01);
        assert_eq!(R634KX_4AA640_NAMES[0], "CoPassist1");
    }

    #[test]
    fn r634kx_57e560() {
        assert_eq!(obs("57E560.code"), [1431787089; 7]);

        assert_eq!(
            r634kx_57e560_table(0x001F, 0x03E0),
            [0x001F, 0x03E0, 495, 0]
        );
        let t = r634kx_57e560_table(0x001F, 0x0000);
        assert_eq!(t[0], 0x001F);
        assert_eq!(t[1], 0x0000);
        assert_eq!(t[2], 20);
        assert_eq!(t[3], 10);
        assert_eq!(
            r634kx_57e560_table(0x03E0, 0x03E0),
            [0x03E0, 0x03E0, 0x03E0, 0]
        );

        assert_eq!(r634kx_57e560_selector(0xE4, 0), 0);
        assert_eq!(r634kx_57e560_selector(0xE4, 1), 1);
        assert_eq!(r634kx_57e560_selector(0xE4, 2), 2);
        assert_eq!(r634kx_57e560_selector(0xE4, 3), 3);
        assert_eq!(r634kx_57e560_selector(0x1B, 0), 3);
        assert_eq!(r634kx_57e560_selector(0x1B, 1), 2);
        assert_eq!(r634kx_57e560_selector(0x1B, 2), 1);
        assert_eq!(r634kx_57e560_selector(0x1B, 3), 0);
        assert_eq!(r634kx_57e560_row(&t, 0xE4), t);
        assert_eq!(r634kx_57e560_row(&t, 0x00), [t[0]; 4]);
        assert_eq!(r634kx_57e560_row(&t, 0xFF), [t[3]; 4]);
    }

    #[test]
    fn r634kx_416590() {
        assert_eq!(obs("416590.code"), [1448235347; 7]);
        assert_eq!(obs("416590.s24"), [0; 7]);
        assert_eq!(obs("416590.s28"), [0; 7]);
        assert_eq!(obs("416590.c7C3C10"), [0; 7]);
        assert_eq!(obs("416590.w5CCE00")[0], 65535);

        assert_eq!(r634kx_416590_base(0), 8);
        assert_eq!(r634kx_416590_base(1), 7);
        assert_eq!(r634kx_416590_base(2), 8);
        assert!(r634kx_416590_high(51, 100));
        assert!(!r634kx_416590_high(50, 100));
        assert!(!r634kx_416590_high(50, 0));
        assert_eq!(r634kx_416590_retry_slot(50, 8), 6);
        assert_eq!(r634kx_416590_retry_slot(51, 8), 8);
        assert_eq!(r634kx_416590_retry_slot(0, 7), 6);
        assert_eq!(r634kx_416590_slot_word(434), 868);
        assert_eq!(r634kx_416590_slot_word(0), 0);
        assert_eq!(r634kx_416590_path(true), 1);
        assert_eq!(r634kx_416590_path(false), 0);
        assert_eq!(R634KX_416590_SLOT_WORD, 868);
        assert_eq!(R634KX_416590_MSG, [71, 72, 73, 107, 141, 142]);
        assert_eq!(R634KX_416590_ARG35, 35);
        assert_eq!(R634KX_416590_MOD, 100);
        assert_eq!(R634KX_416590_ROLL_LIMIT, 50);
    }

    #[test]
    fn r634kx_4176e0() {
        assert_eq!(obs("4176E0.code"), [2304071506; 7]);
        assert_eq!(obs("4176E0.s28"), [0; 7]);
        assert_eq!(obs("4176E0.s24"), [0; 7]);
        assert_eq!(obs("4176E0.thr")[0], 1074728115);
        assert_eq!(obs("4176E0.thr")[0], R634KX_4176E0_THRESHOLD_BITS);
        close(f32::from_bits(obs("4176E0.thr")[0]), 2.23515);
        assert_eq!(obs("4176E0.g853")[0], 559);

        let t = R634KX_4176E0_THRESHOLD_BITS;
        assert_eq!(r634kx_4176e0_next(1, 300, 0, false, false, 0, t), 5);
        assert_eq!(r634kx_4176e0_next(1, 33, 0, false, false, 0, t), 4);
        assert_eq!(r634kx_4176e0_next(1, 32, 0, false, false, 0, t), 2);
        assert_eq!(r634kx_4176e0_next(1, 10, 0, true, false, 0, t), 3);
        assert_eq!(r634kx_4176e0_next(1, 10, 5 << 16, false, false, 0, t), 2);
        assert_eq!(r634kx_4176e0_next(1, 10, (-5 << 16), false, false, 0, t), 2);
        assert_eq!(r634kx_4176e0_next(1, 10, 6 << 16, false, false, 0, t), 1);
        assert_eq!(r634kx_4176e0_next(2, 10, 0, false, true, 0, t), 6);
        assert_eq!(r634kx_4176e0_next(2, 10, 0, false, false, 0, t), 2);
        assert_eq!(r634kx_4176e0_next(2, 10, 6 << 16, false, true, 0, t), 1);
        assert_eq!(r634kx_4176e0_next(3, 100, 0, true, true, 0, t), 1);
        assert_eq!(r634kx_4176e0_next(4, 32, 0, false, true, 0, t), 6);
        assert_eq!(r634kx_4176e0_next(4, 31, 0, false, true, 0, t), 1);
        assert_eq!(r634kx_4176e0_next(4, 300, 0, false, true, 0, t), 5);
        assert_eq!(r634kx_4176e0_next(5, 31, 0, false, true, 0, t), 6);
        assert_eq!(r634kx_4176e0_next(5, 31, 0, false, false, 0, t), 2);
        assert_eq!(r634kx_4176e0_next(5, 31, 6 << 16, false, false, 0, t), 1);
        assert_eq!(r634kx_4176e0_next(5, 32, 0, false, true, 0, t), 5);
        assert_eq!(
            r634kx_4176e0_next(6, 100, 0, false, false, 0x400F_0CB4, t),
            2
        );
        assert_eq!(
            r634kx_4176e0_next(6, 100, 0, false, false, 0xC00F_0CB4, t),
            2
        );
        assert_eq!(r634kx_4176e0_next(6, 100, 0, false, false, 0, t), 6);
        assert_eq!(r634kx_4176e0_next(6, 100, 6 << 16, false, false, 0, t), 1);
        assert_eq!(r634kx_4176e0_next(6, 300, 0, false, false, 0, t), 5);
        assert_eq!(r634kx_4176e0_next(9, 0, 0, false, false, 0, t), 2);

        assert_eq!(r634kx_4176e0_abs_err(5 << 16), 5);
        assert_eq!(r634kx_4176e0_abs_err(-5 << 16), 5);
        assert_eq!(r634kx_4176e0_last_update(0, 1), (1, true));
        assert_eq!(r634kx_4176e0_last_update(1, 1), (1, false));
        assert_eq!(r634kx_4176e0_last_update(0, 4), (4, false));
        assert_eq!(r634kx_4176e0_last_update(0, 5), (5, true));
        assert_eq!(r634kx_4176e0_last_update(0, 0), (0, false));
    }

    #[test]
    fn r634kx_4a1bb0() {
        assert_eq!(obs("4A1BB0.code"), [1431787089; 7]);
        assert_eq!(obs("4A1BB0.v834"), [0; 7]);
        assert_eq!(obs("4A1BB0.ptr"), [0; 7]);

        assert_eq!(r634kx_4a1bb0_colors(true), (0xFF00_4A96, 0xFF00_4A96));
        assert_eq!(r634kx_4a1bb0_colors(false), (0xFF34_F9D5, 0xFFFF_FFFF));
        assert_eq!(R634KX_4A1BB0_COLOR_A, (-16758122i32) as u32);
        assert_eq!(R634KX_4A1BB0_COLOR_B, (-13305387i32) as u32);
        assert_eq!(r634kx_4a1bb0_rows_a(0), &[3u32, 4, 5, 6, 7, 8, 9][..]);
        assert_eq!(r634kx_4a1bb0_rows_a(1), &[18u32, 19, 20][..]);
        assert_eq!(
            r634kx_4a1bb0_rows_a(2),
            &[10u32, 11, 12, 13, 14, 15, 16][..]
        );
        assert!(r634kx_4a1bb0_rows_a(3).is_empty());
        assert_eq!(r634kx_4a1bb0_rows_b(1), &[21u32, 22][..]);
        assert!(r634kx_4a1bb0_rows_b(0).is_empty());
        assert_eq!(r634kx_4a1bb0_extra(2), Some(17));
        assert_eq!(r634kx_4a1bb0_extra(0), None);
        assert_eq!(R634KX_4A1BB0_STEP, 15);
        assert_eq!(R634KX_4A1BB0_B1_LABEL2_Y, 75);
        assert_eq!(R634KX_4A1BB0_B1_B_START_Y, 90);
        assert_eq!(
            R634KX_4A1BB0_B1_LABEL2_Y + R634KX_4A1BB0_STEP,
            R634KX_4A1BB0_B1_B_START_Y
        );
    }

    #[test]
    fn r634kx_4940b0() {
        assert_eq!(obs("4940B0.code"), [2304071505; 7]);
        assert_eq!(obs("4940B0.row00")[0], 4);
        assert_eq!(obs("4940B0.row02")[0], 72);
        assert_eq!(obs("4940B0.row018")[0], 0);
        assert_eq!(obs("4940B0.row10")[0], 74);
        assert_eq!(obs("4940B0.row12")[0], 74);
        assert_eq!(obs("4940B0.row118")[0], 0);
        assert_eq!(obs("4940B0.row20")[0], 0);
        assert_eq!(obs("4940B0.row22")[0], 0);
        assert_eq!(obs("4940B0.row218")[0], 0);
        assert_eq!(obs("4940B0.row00")[5], 6);

        assert!(r634kx_4940b0_ignored(1));
        assert!(!r634kx_4940b0_ignored(0xFE));
        assert!(r634kx_4940b0_enter_toggles(1, true));
        assert!(!r634kx_4940b0_enter_toggles(1, false));
        assert!(!r634kx_4940b0_enter_toggles(0, true));
        assert!(r634kx_4940b0_escape_clears(1, true));
        assert!(!r634kx_4940b0_escape_clears(0, true));
        assert!(r634kx_4940b0_route_gate(0, false));
        assert!(!r634kx_4940b0_route_gate(1, false));
        assert!(r634kx_4940b0_route_gate(1, true));
        assert_eq!(r634kx_4940b0_route(0x4800), Some(0x0049_0620));
        assert_eq!(r634kx_4940b0_route(0x4D00), Some(0x0049_0950));
        assert_eq!(r634kx_4940b0_route(0x5000), Some(0x0049_0950));
        assert_eq!(r634kx_4940b0_route(13), None);
        assert_eq!(r634kx_4940b0_route(27), None);
        assert!(r634kx_4940b0_row_has_handler(0x20));
        assert!(!r634kx_4940b0_row_has_handler(0xDF));
        assert_eq!(r634kx_4940b0_row_entry(2 << 16, 4 << 16), 420);
        assert_eq!(R634KX_4940B0_PREP, [36, 127]);
    }

    #[test]
    fn r634kx_537c00() {
        assert_eq!(obs("537C00.code"), [2304071510; 7]);
        assert_eq!(obs("537C00.d729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("537C00.b78"), [0x0000_0000; 7]);
        assert_eq!(obs("537C00.b7C")[0], 0x4570_0000);
        assert_eq!(obs("537C00.b80")[0], 0x42F0_0000);
        assert_eq!(obs("537C00.b84")[0], 0x44FF_0000);
        assert_eq!(obs("537C00.b94"), [0x3F80_0000; 7]);
        assert_eq!(obs("537C00.c2EB4")[0], 0x3F7F_FF00);
        assert_eq!(obs("537C00.c2EB8")[0], 0x3780_0080);
        close(f32::from_bits(obs("537C00.b7C")[0]), 3840.0);
        close(f32::from_bits(obs("537C00.b80")[0]), 120.0);
        close(f32::from_bits(obs("537C00.b84")[0]), 2040.0);

        let z = R634KX_537C00_Z_CONST;
        assert_eq!(
            r634kx_537c00_classify(100f32.to_bits(), 500f32.to_bits(), z),
            0
        );
        assert_eq!(
            r634kx_537c00_classify((-1f32).to_bits(), 500f32.to_bits(), z),
            1
        );
        assert_eq!(
            r634kx_537c00_classify(4000f32.to_bits(), 500f32.to_bits(), z),
            2
        );
        assert_eq!(
            r634kx_537c00_classify(100f32.to_bits(), 50f32.to_bits(), z),
            8
        );
        assert_eq!(
            r634kx_537c00_classify(100f32.to_bits(), 2100f32.to_bits(), z),
            4
        );
        assert_eq!(
            r634kx_537c00_classify(100f32.to_bits(), 500f32.to_bits(), 0),
            0
        );
        assert_eq!(
            r634kx_537c00_classify(100f32.to_bits(), 500f32.to_bits(), 1.0f32.to_bits()),
            16
        );
        assert_eq!(
            r634kx_537c00_classify(100f32.to_bits(), 500f32.to_bits(), (-0.1f32).to_bits()),
            16
        );
        assert_eq!(r634kx_537c00_quad(100.0, 500.0, 200.0, 800.0), [0, 0, 0, 0]);
        assert_eq!(r634kx_537c00_quad(-10.0, 100.0, 200.0, 800.0), [1, 0, 0, 1]);
        assert_eq!(r634kx_537c00_quad(100.0, 500.0, -1.0, 800.0), [8, 8, 0, 0]);

        assert!(r634kx_537c00_valid(obs("537C00.tbl1")[0], 0));
        assert!(!r634kx_537c00_valid(obs("537C00.tbl0")[0], 0));
        assert!(!r634kx_537c00_valid(obs("537C00.tbl1")[0], 1));
        assert_eq!(r634kx_537c00_table_index(3), 15);
        assert_eq!(
            R634KX_537C00_WORD_OFFSETS,
            [0x5C2E_D0, 0x5C2E_F0, 0x5C2F_10, 0x5C2F_30]
        );
    }

    #[test]
    fn r634kx_4af450() {
        assert_eq!(obs("4AF450.code"), [1431720275; 7]);
        assert_eq!(obs("4AF450.d825D84"), [0; 7]);
        assert_eq!(obs("4AF450.d661980"), [0; 7]);

        assert!(r634kx_4af450_gate(true, true, true));
        assert!(!r634kx_4af450_gate(false, true, true));
        assert!(!r634kx_4af450_gate(true, false, true));
        assert!(!r634kx_4af450_gate(true, true, false));
        assert_eq!(r634kx_4af450_colors(true), (0xFFFF_FFFF, 0xFFFF_FFFF));
        assert_eq!(r634kx_4af450_colors(false), (0xFF34_F9D5, 0xFF34_F9D5));
        assert_eq!(r634kx_4af450_top(10, 200), 200);
        assert_eq!(r634kx_4af450_top(20, 100), 320);
        assert_eq!(r634kx_4af450_rect(100, 500, 50, 300), [100, 490, 400, 560]);
        assert_eq!(r634kx_4af450_label_pos(100, 10, 20), (86, 39));
        assert_eq!(r634kx_4af450_item_color(3, 3), 0xFFFF_FFFF);
        assert_eq!(r634kx_4af450_item_color(2, 3), 0xFF34_F9D5);
        assert_eq!(r634kx_4af450_item_start(100), (110, 157));
        assert_eq!(R634KX_4AF450_COLOR_ITEM, (-13305387i32) as u32);
        assert_eq!(R634KX_4AF450_COLOR_OVERFLOW, (-16758122i32) as u32);
    }

    #[test]
    fn r634kx_4f60a0() {
        assert_eq!(obs("4F60A0.code"), [1465274963; 7]);
        let g = (obs("4F60A0.d535hi")[0] as u64) << 32 | obs("4F60A0.d535lo")[0] as u64;
        assert_eq!(f64::from_bits(g), 0.75);
        assert_eq!(f64::from_bits(R634KX_4F60A0_D535), 0.75);
        close(f32::from_bits(obs("4F60A0.f53d")[0]), 0.2);
        let g2 = (obs("4F60A0.d545hi")[0] as u64) << 32 | obs("4F60A0.d545lo")[0] as u64;
        assert_eq!(f64::from_bits(g2), 2.0);
        assert_eq!(f64::from_bits(R634KX_4F60A0_D545), 2.0);
        close(f32::from_bits(obs("4F60A0.f54d")[0]), 0.03125);

        assert!(r634kx_4f60a0_enter(1, 1, 0, 1.0, 0x4120_0001));
        assert!(!r634kx_4f60a0_enter(1, 1, 0x10, 1.0, 0x4120_0001));
        assert!(!r634kx_4f60a0_enter(1, 1, 0, 0.5, 0x4120_0001));
        assert!(!r634kx_4f60a0_enter(1, 1, 0, 1.0, 0x4120_0000));
        assert!(!r634kx_4f60a0_enter(0, 1, 0, 1.0, 0x4120_0001));
        assert!(!r634kx_4f60a0_enter(1, 0, 0, 1.0, 0x4120_0001));

        assert_eq!(r634kx_4f60a0_speed_scale(10.0, 0), 10.0);
        close64(r634kx_4f60a0_speed_scale(10.0, 0x3F80_0000), 8.0);
        assert_eq!(r634kx_4f60a0_speed_scale(10.0, 0x8000_0000), 10.0);
        close64(r634kx_4f60a0_speed_scale(10.0, 0xBF80_0000), 12.0);
        close64(r634kx_4f60a0_brake_scale(10.0, 2), 20.0);
        assert_eq!(r634kx_4f60a0_brake_scale(10.0, 0), 10.0);
        assert_eq!(r634kx_4f60a0_dragged(10.0, 2.0, 3.0), 4.0);
        assert_eq!(r634kx_4f60a0_dragged(10.0, 2.0, 0.0), 10.0);

        assert_eq!(
            r634kx_4f60a0_lateral(1.0, 1.0, [0.0; 3], [0.0; 3], false),
            (1.0, 1.0)
        );
        let (x, _) = r634kx_4f60a0_lateral(1.0, 1.0, [0.0, 0.0, 1.0], [0.0; 3], true);
        close(x, 1.0 - 0.004 * 0.03125);
        let (x2, _) = r634kx_4f60a0_lateral(1.0, 1.0, [0.0, 0.0, 1.0], [0.0; 3], false);
        close(x2, 1.0 - 0.002 * 0.03125);
        let (xn, zn) = r634kx_4f60a0_lateral(-1.0, -1.0, [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], true);
        close(xn, -1.0 + 0.004 * 0.03125);
        close(zn, -1.0 + 0.004 * 0.03125);
        assert_eq!(R634KX_4F60A0_F53D, 0x3E4C_CCCD);
        assert_eq!(R634KX_4F60A0_F54D, 0x3D00_0000);
    }

    #[test]
    fn r634kx_4ee620() {
        assert_eq!(obs("4EE620.code"), [3850982742; 7]);
        assert_eq!(obs("4EE620.fn4EE550"), [2212858197; 7]);

        assert_eq!(r634kx_4ee620_pack(255, 0, 0, 0), 0x001F);
        assert_eq!(r634kx_4ee620_pack(0, 255, 0, 0), 0x03E0);
        assert_eq!(r634kx_4ee620_pack(0, 0, 255, 0), 0x7C00);
        assert_eq!(r634kx_4ee620_pack(0, 0, 0, 0), 0x0000);
        assert_eq!(r634kx_4ee620_pack(248, 248, 248, 255), 0xFFFF);
        assert_eq!(r634kx_4ee620_pack(0, 0, 0, 1), 0x8000);

        assert_eq!(r634kx_4ee620_remap_which(0x10, true, true, true, true), 12);
        assert_eq!(r634kx_4ee620_remap_which(0x50, true, true, true, true), 11);
        assert_eq!(r634kx_4ee620_remap_which(0x90, true, true, true, true), 10);
        assert_eq!(r634kx_4ee620_remap_which(0xC5, true, true, true, true), 9);
        assert_eq!(r634kx_4ee620_remap_which(0xFF, true, true, true, true), 0);
        assert_eq!(
            r634kx_4ee620_remap_which(0x10, false, false, false, false),
            0
        );
        assert_eq!(r634kx_4ee620_remap_which(0xC5, true, true, true, false), 0);
        assert_eq!(
            r634kx_4ee620_remap_which(0x50, false, true, false, false),
            11
        );

        assert_eq!(
            r634kx_4ee620_indices(4, 2, 2, 2, false, false),
            vec![(0, 0), (0, 1), (2, 0), (2, 1)]
        );
        assert_eq!(
            r634kx_4ee620_indices(4, 2, 2, 2, true, true),
            vec![(2, 2), (2, 1), (0, 2), (0, 1)]
        );
    }

    #[test]
    fn r634kx_459ee0() {
        assert_eq!(obs("459EE0.code"), [2212858197; 7]);
        for i in 0..18 {
            assert_eq!(obs(&format!("459EE0.c{i}")), [0; 7], "c{i}");
        }
        assert_eq!(R634KX_459EE0_GLOBALS.len(), 18);
        assert_eq!(R634KX_459EE0_GLOBALS[0], 0x0068_13F4);
        assert_eq!(R634KX_459EE0_GLOBALS[17], 0x0068_1468);

        assert!(r634kx_459ee0_accept(0.0, 0.0, 0.0, [1.0, 1.0, 1.0]));
        assert!(r634kx_459ee0_accept(1.0, -1.0, 1.0, [1.0, 1.0, 1.0]));
        assert!(!r634kx_459ee0_accept(1.01, 0.0, 0.0, [1.0, 1.0, 1.0]));
        assert!(!r634kx_459ee0_accept(-1.01, 0.0, 0.0, [1.0, 1.0, 1.0]));
        assert!(!r634kx_459ee0_accept(0.0, 0.0, 2.0, [1.0, 1.0, 1.0]));
        assert!(!r634kx_459ee0_accept(0.0, 2.0, 0.0, [1.0, 1.0, 1.0]));
        close(r634kx_45a210_row(1.0, 2.0, 3.0, [0.1, 0.2, 0.3], 0.5), 1.9);
        close(r634kx_459ee0_linear(2.0, 1.0, 3.0, 4.0, 5.0, 6.0), 31.0);
        close(r634kx_45a210_negated(2.5), -2.5);
        assert_eq!(r634kx_45a210_accept(0.0, 0.0, 0.0, [1.0, 1.0, 1.0]), true);
        assert_eq!(r634kx_45a210_accept(0.0, 0.0, 1.01, [1.0, 1.0, 1.0]), false);
    }

    #[test]
    fn r634kx_438790() {
        assert_eq!(obs("438790.code"), [1448235347; 7]);
        assert_eq!(obs("438790.cEFC")[0], 0x3E80_0000);
        assert_eq!(obs("438790.cF00")[0], 0x3E80_0000);
        assert_eq!(obs("438790.cF04")[0], 0x3F00_0000);
        assert_eq!(obs("438790.cF08")[0], 0x3F80_0000);
        assert_eq!(obs("438790.cF0C")[0], 0x41A0_0000);
        let d915 = (obs("438790.d915hi")[0] as u64) << 32 | obs("438790.d915lo")[0] as u64;
        let d91d = (obs("438790.d91dhi")[0] as u64) << 32 | obs("438790.d91dlo")[0] as u64;
        assert_eq!(d915, R634KX_438790_D915);
        assert_eq!(d91d, R634KX_438790_D91D);
        close64(f64::from_bits(d915), 0.3);
        close64(f64::from_bits(d91d), 0.8);
        assert_eq!(obs("438790.e4"), [0; 7]);
        assert_eq!(obs("438790.f4"), [0; 7]);
        assert_eq!(obs("438790.f8"), [0; 7]);
        assert_eq!(obs("438790.c0")[0], 8);
        assert_eq!(obs("438790.t0"), [0; 7]);
        assert_eq!(obs("438790.s1C"), [0; 7]);

        let (v1, step0) = r634kx_438790_metrics(0.3, 0.8, 0);
        close64(v1, 8.0);
        close64(step0, 10.0);
        let (_, step5) = r634kx_438790_metrics(0.3, 0.8, 5);
        close64(step5, 2.0);

        assert!(r634kx_438790_v7(9, 0, 0, true));
        assert!(!r634kx_438790_v7(0, 0, 0, true));
        assert!(!r634kx_438790_v7(9, 1, 0, true));
        assert!(!r634kx_438790_v7(9, 0, 1, true));
        assert!(!r634kx_438790_v7(9, 0, 0, false));

        assert_eq!(r634kx_438790_line_flags(false, "wind"), 0x20);
        assert_eq!(r634kx_438790_line_flags(false, "WIN2"), 0x80);
        assert_eq!(r634kx_438790_line_flags(true, "wind"), 0x60);
        assert_eq!(r634kx_438790_line_flags(true, "win2"), 0xC0);
        assert_eq!(r634kx_438790_line_flags(true, "other"), 0x40);
        assert_eq!(r634kx_438790_line_flags(false, "wind2"), 0);

        assert_eq!(r634kx_438790_control(b'{', true), (0x0053_3770, 0));
        assert_eq!(r634kx_438790_control(b'{', false), (0x0053_34F0, 3));
        assert_eq!(r634kx_438790_control(b'}', true), (0x0053_34F0, 7));
        assert_eq!(r634kx_438790_control(b'a', true), (0x0053_34F0, 3));
        assert_eq!(r634kx_438790_slot(7), 0x0064_F9D0 + 84);
        assert_eq!(r634kx_438790_slot(8), 0x0064_F9D0 + 96);
        assert_eq!(R634KX_438790_FIRST_ROW, 7);
    }

    #[test]
    fn r634kx_45a210() {
        assert_eq!(obs("45A210.code"), [2212858197; 7]);
        for i in 0..18 {
            assert_eq!(obs(&format!("45A210.c{i}")), [0; 7], "c{i}");
        }
        assert_eq!(R634KX_45A210_GLOBALS[0], 0x0068_1418);
        assert_eq!(R634KX_45A210_GLOBALS[8], 0x0068_1438);
        assert_eq!(R634KX_45A210_GLOBALS[9], 0x0068_1448);

        close(r634kx_45a210_row(1.0, 2.0, 3.0, [0.1, 0.2, 0.3], 0.5), 1.9);
        close(
            r634kx_45a210_row(0.0, 0.0, 0.0, [1.0, 1.0, 1.0], -30.0),
            -30.0,
        );
        close(r634kx_45a210_negated(2.5), -2.5);
        close(
            r634kx_459ee0_linear(1.0, 2.0, 3.0, 0.5, 0.25, 0.125),
            0.5 + 0.5 + 0.375,
        );
        assert!(r634kx_45a210_accept(1.0, 1.0, 1.0, [1.0, 1.0, 1.0]));
        assert!(!r634kx_45a210_accept(1.0, 1.0, 1.0001, [1.0, 1.0, 1.0]));
    }

    #[test]
    fn r634kx_503480() {
        assert_eq!(obs("503480.code"), [2304071510; 7]);
        assert_eq!(obs("503480.g620")[0], 163);
        assert_eq!(obs("503480.v420_0")[0], 65536);
        assert_eq!(obs("503480.v420_1")[0], 65536);
        assert_eq!(obs("503480.v420_2")[0], 65540);
        assert_eq!(obs("503480.v420_3")[0], 65536);
        assert_eq!(obs("503480.v41C_1")[0], 4);
        assert_eq!(obs("503480.v41C_2")[0], 8);
        assert_eq!(obs("503480.v3FC_0")[0], 4);
        assert_eq!(obs("503480.v3FC_1")[0], 1);

        assert_eq!(r634kx_503480_opcode(65536), 0);
        assert_eq!(r634kx_503480_size(65536), 1);
        assert_eq!(r634kx_503480_opcode(65540), 4);
        assert_eq!(r634kx_503480_size(65540), 1);
        assert_eq!(r634kx_503480_handler(0), Some(0x0050_2F40));
        assert_eq!(r634kx_503480_handler(3), Some(0x0050_2F40));
        assert_eq!(r634kx_503480_handler(4), Some(0x0050_3040));
        assert_eq!(r634kx_503480_handler(5), None);
        assert_eq!(
            r634kx_503480_missing(&[true, false, true], &[true, true, true]),
            1
        );
        assert_eq!(r634kx_503480_missing(&[false, false], &[true, false]), 1);
        assert_eq!(r634kx_503480_missing(&[], &[]), 0);
        assert_eq!(R634KX_503480_ENTRY_STRIDE, 5);
        assert_eq!(R634KX_503480_ENTRY_BYTES, 20);
        assert_eq!(R634KX_503480_VISIT_STRIDE, 10);
    }

    #[test]
    fn r634kx_482df0() {
        assert_eq!(obs("482DF0.code"), [2304071510; 7]);
        assert_eq!(obs("482DF0.cf0")[0], 5);
        assert_eq!(obs("482DF0.cf4")[0], 7517864);
        assert_eq!(obs("482DF0.cf8")[0], 7517884);
        assert_eq!(obs("482DF0.cFC"), [320; 7]);
        assert_eq!(obs("482DF0.c20"), [1; 7]);
        assert_eq!(obs("482DF0.c24"), [7517860; 7]);
        assert_eq!(obs("482DF0.ea0"), [0; 7]);
        assert_eq!(obs("482DF0.ea4"), [0; 7]);
        assert_eq!(obs("482DF0.c18"), [0; 7]);
        assert_eq!(obs("482DF0.614"), [0; 7]);
        assert_eq!(obs("482DF0.61C"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs("482DF0.c10"), [0; 7]);
        for name in ["c50", "c54", "c58", "c5C"] {
            assert_ne!(obs(&format!("482DF0.{name}"))[0], 0);
        }

        let ab = (obs("482DF0.abhi")[0] as u64) << 32 | obs("482DF0.ab")[0] as u64;
        let bb = (obs("482DF0.bbhi")[0] as u64) << 32 | obs("482DF0.bb")[0] as u64;
        assert_eq!(f64::from_bits(ab), 0.5);
        assert_eq!(f64::from_bits(bb), -30.0);
        assert_eq!(f32::from_bits(obs("482DF0.b3")[0]), -15.0);
        assert_eq!(f32::from_bits(obs("482DF0.c3")[0]), 0.5);
        assert_eq!(f32::from_bits(obs("482DF0.c7")[0]), 15.0);
        assert_eq!(f32::from_bits(obs("482DF0.cb")[0]), 35.0);
        assert_eq!(f64::from_bits(R634KX_482DF0_ANCHOR), 0.5);
        assert_eq!(R634KX_482DF0_BB, 0xC03E_0000_0000_0000);

        assert_eq!(r634kx_482df0_clamp_index(-1, 5), 0);
        assert_eq!(r634kx_482df0_clamp_index(0, 5), 0);
        assert_eq!(r634kx_482df0_clamp_index(4, 5), 4);
        assert_eq!(r634kx_482df0_clamp_index(10, 5), 4);
        assert_eq!(r634kx_482df0_clamp_index(3, 1), 0);
        assert_eq!(r634kx_482df0_height(0), 20.0);
        assert_eq!(r634kx_482df0_height(1), 38.0);
        assert_eq!(r634kx_482df0_height(2), 56.0);
        assert_eq!(r634kx_482df0_mix(0.0, 10.0, 0.5), 5.0);
        assert_eq!(r634kx_482df0_span_max(3.0, 5.0, 4.0), 5.0);

        use r634kx_482df0_local::layout;
        let l = layout(1, 0.0, 0.0, 10.0, 20.0, 0.0, 0.0, 0.0, 38.0, false);
        assert_eq!(l.first, 25);
        assert_eq!(l.x0, 25);
        assert_eq!(l.y0, 46);
        close(l.rect[0], -19.0);
        close(l.rect[1], 0.0);
        close(l.rect[2], 20.0);
        close(l.rect[3], 29.0);

        let m = layout(1, 0.0, 0.0, 10.0, 20.0, 0.0, 0.0, 0.0, 38.0, true);
        assert_eq!(m.first, 10);
        assert_eq!(m.x0, 25);
        assert_eq!(m.y0, 53);
        close(m.rect[0], -11.5);
        close(m.rect[1], 0.0);
        close(m.rect[2], 20.0);
        close(m.rect[3], 21.5);
    }
}
