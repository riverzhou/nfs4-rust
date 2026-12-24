//! Round 634 Batch LB -- dump-numeric alignment of 24 functions (1000..1125 B).
//!
//! Evidence is restricted to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! state extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All 24 code ranges are byte-identical in the seven dumps (25_227 bytes total).
//! `R634LB_OBS` holds the observed u32 value in each dump, in `R634LB_DUMPS` order;
//! the constant tables and tests below are table-driven over those values.

#![allow(dead_code)]

pub const R634LB_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R634LbFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R634LB_FUNCS: [R634LbFn; 24] = [
    R634LbFn {
        name: "sub_541920",
        ea: 0x00541920,
        size: 1000,
        sha256: "9d2891b574d542368e11d4aca10095e33ef4fc361bdfbb8b8930bdd445b8015d",
        fnv64: 0x108D_EFDA_9048_5087,
        semantic: "demo scene tick: timer 5C3758 advances, wraps at 33 when 505380() nonzero else 29; ids 545990(5/260); byte8|=0x10; 53E150; 8B0F7C=0, 8B0F94=472060-5B31D4; mode 5C37F0 in {5,8} -> 8B0F88/84=125 else 255; word47 0->1, ==5 -> 8B1B94=1; 8B0F98 0->1; mode 3/7 -> 5400A0/53FFC0; HIWORD(5C37DE)==2 or 53F490 -> 5405E0; mode 4 -> mad index 7C4CE4 reset >17, T%d_00..03.mad via 52A470; 8B0F8C=4; 54CFA0(4,'shac'/'shav') -> 534AD0(&8B1B78/7C,7,32); free 24..27 via 545B30",
        test: "r634lb_541920_scene",
    },
    R634LbFn {
        name: "sub_43E7D0",
        ea: 0x0043E7D0,
        size: 1004,
        sha256: "683872ff10f4270f4eb11391b323df5a4fe78834675d46b400efe28fec958541",
        fnv64: 0x5373_9507_9CD7_1027,
        semantic: "body basis step: body+128 < 0.707f forces state 3, else state 0 runs 43E270/43E310 unless class 1/2/3; tilt (v58,v59,v60) class 1 negates z, class 3 x=z z=0, class 2 x=-y z=0; 9.0/0.5 axis scaling then 3x3 rotate at body+52; state 1 adopts new basis, else basis from 65A9D4[2*class] ? pos+diff : a1+8; (a1+5..7) and (a1+8..10) = pos + delta; nonzero state decremented",
        test: "r634lb_43e7d0_basis",
    },
    R634LbFn {
        name: "sub_40C5F0",
        ea: 0x0040C5F0,
        size: 1008,
        sha256: "79f4e8793d2af6d67998ad182f640fddb1b2f01276675285181112f5e42ce1fa",
        fnv64: 0x8A28_7699_1345_BDB6,
        semantic: "racer state machine 1672: 1 -> 5 when 401770 true (1460+52 = 853B5C+320, flag504|=2); 2 -> 3 if 1460!=0; 3 -> 4 via 40C310 else 2 via 40C570 else 404680; 4 -> 2 when 1456==0; 5 -> 6 when 420==0 and f128>0.9 and (f2084<3.0 or 853B5C>1460+52); 6 -> 1 clears 504&2, 1449&1; default -> 2 if 504&0x20 else 1",
        test: "r634lb_40c5f0_states",
    },
    R634LbFn {
        name: "sub_446AE0",
        ea: 0x00446AE0,
        size: 1008,
        sha256: "324a76ac1e1232b0277b430603d8cca6853caa0624784a3be74f26a40e64c92d",
        fnv64: 0xA192_8CFF_FB66_0FFB,
        semantic: "steering/camera shake: dt = 9E6D54*0.25, 6711D8 advances; rotate (a4,a5,a6) rows vs (a7..a15); 5B0950/54 scaled projection of 821B30/34 minus 680F98/F9C; inv z or 65535; zero -> 1.5259022e-5; 593065=2/9, 593075=-1/9 clamp bias 6760FC; 593079=0.05/59307D=-0.05 clamp 676100; dt scale 89128.96; 546CB0/547270",
        test: "r634lb_446ae0_shake",
    },
    R634LbFn {
        name: "sub_4BF6A0",
        ea: 0x004BF6A0,
        size: 1009,
        sha256: "019482498b087449056f48ada779c01106900fecdfffd8bf57632b95945e445d",
        fnv64: 0x727E_2E2A_EC65_1ABC,
        semantic: "car list keys: 4BF420; v13=call(a1+116), v12=call(a1+116,0); scan sub_4EC990 for index v17; key13 with hit -> word234=v17, 42E0F0(37,127), 2; 19712/19200 move clamped [0,(word86>>16)-1], cursor 821B30 = x + 3w/4, 821B34 = y + h/2 (+center), 4EC710(_,821B30); word110>>16 < v12: 18688/20736 scroll word232 -/+ gated; key13 enters",
        test: "r634lb_4bf6a0_list",
    },
    R634LbFn {
        name: "sub_4C41B0",
        ea: 0x004C41B0,
        size: 1010,
        sha256: "3f15d93e7bb2f969db29a9c597a35d03991ccad3580b2815e02aec27eb92e681",
        fnv64: 0x0ADD_022B_8430_DD6D,
        semantic: "lobby rows: clear 7C4D44..60; 7C4D10 ranks (d14,d18,d1c,d20) = 0->(0,2,0,1), 1->(0,3,0,2), 2->(0,4,1,2); 7C4BEC 0/1/2..4 builds 1/2/(826566>>16) rows via 4C3570 or 4C3A20; 4C3A20 fills until 8 rows; 7C4D00 limited to 8-4C4D4C; 4C4D54 clamp; 7C4D0C&&4C30E0(7C4CE4) -> 4C4060 rows to 8; d48=count, d44=d5c+d54+count; 4C40E0; >1 zeroes d30/d34 returns 0",
        test: "r634lb_4c41b0_lobby",
    },
    R634LbFn {
        name: "sub_550390",
        ea: 0x00550390,
        size: 1012,
        sha256: "2cf119e456b0347c59584dfb99f72861279dab47dadc4c505a5d496a932e5e41",
        fnv64: 0x1B92_6ABF_C32A_A9EF,
        semantic: "display mode: null -> 9ED650; 1121 byte set: a2<0 -> 640x480x16, a2>=count -> 0, entry 4+20*a2 {w,h,byte18=bpp,dword8}; vtable+84 -> rc; fit w=min(w,sys_w), 282=(sys_w-w)/2; h likewise; rc==225 -> -1, rc!=0||bpp!=got -> byte15|=0x80, else 1; dword7=v17, dword3=a2, RegFlushKey; else window path GetClientRect/AdjustWindowRect/SetWindowPos -> 1",
        test: "r634lb_550390_display",
    },
    R634LbFn {
        name: "sub_536D50",
        ea: 0x00536D50,
        size: 1013,
        sha256: "72d1be677debf1e761b76a929139543954b2e3db36dae9deedade6ade2012de8",
        fnv64: 0x95E6_FEB2_DD09_9B17,
        semantic: "sprite clip: 4 corner coords from a2/a3/a4/a5 swapped by a8; clip flags from 680F78=1920/7C=3840/80=1020/84=2160/94=1.0: y<0 or y>=94 -> 16 else y<80 -> 8, y>84 -> 4, x<78 -> 1, x>7C -> 2; unk_5C2ED0/EF0/F10/F30; a6/a7 set 5C2ED4/5C2F14/5C2F34/5C2F38 etc; a9 -> 5C2ECC/EEC/F0C/F2C; 454E60; reset 5C2ED4/5C2EF4/5C2F14/5C2F38",
        test: "r634lb_536d50_clip",
    },
    R634LbFn {
        name: "sub_4327B0",
        ea: 0x004327B0,
        size: 1030,
        sha256: "385a628a444ae60a16c98d28ddb0155261074179dc98e6a434efd4d2fd14d4c8",
        fnv64: 0x5834_B439_DC12_8F9C,
        semantic: "track pack buffer: 432F80(64F1AC); 548540 -> 64F1B0/AC; 432780(v14,36,64F1B0) -> 655B9C, 65A9D0; 64F1A4=AC; AC += 84*v16; per section i<=655B9C, record 378 dwords: 5E0624=v0; +12*5E060C, +4*same, +24*5E0B38, +20*5E0B5C, +20*5E0B64, +16*5E0B6C, +16*5E0B74; 11 sub-arrays each 13*count or 0; 4325F0 pairs 345/347/349/351; final 64F194(4B) 4325F0, 64F19C 4325F0; 5E05B0=64F19C",
        test: "r634lb_4327b0_pack",
    },
    R634LbFn {
        name: "sub_479170",
        ea: 0x00479170,
        size: 1033,
        sha256: "a3dff8ec9a492670487e2fcff3efd7134ecf016cb18583b68cc95210ca0b3ef7",
        fnv64: 0x993F_7B79_7515_8B34,
        semantic: "race list nav: open slot word88!=-1 sets 2, clears flag8 0x20, stores 68C444 or 478DE0(a2) result into row, word88=-1; closed: v12=4EC950(5B37E8); classic 7C4BEC==1: row>=threshold+273 adds 19; 19200 up (-19 if >=19), 19712 down (+19 if <19), 20480 page+ (wraps at 19 / 68C340), 18432 page- (68C340-1); non-classic 20480/18432 +/-1 under 19; key13 commits when v12<19 or classic<38: 479E60, 68C444=slot, 68C448=0, slot=0, word88=v12, flag8|=0x20",
        test: "r634lb_479170_nav",
    },
    R634LbFn {
        name: "sub_46C310",
        ea: 0x0046C310,
        size: 1034,
        sha256: "0179ecbb702c1acbc27e8b7079a323a9a59a6190215e90904e5d643b1d7cdf9e",
        fnv64: 0x0940_8D8E_FC4F_732A,
        semantic: "effect list: if 5B2B94!=0 -> 0 + 9E800C(104,0); pass word2==3: flag&0x80: pos/scale 16..18 (pass1), 29..31 (pass2); if 6 copy 8..13 at +24/+28, 9E800C(1,x) on change; +20 any -> 454CD0 else f8=1-f12, f8=5B0830*f8+5B0834 (0.8/0.2, dialog 1.0/0.0), 9E8014; clear 0x40; set 5B2B94=1 + 9E800C(104,1)",
        test: "r634lb_46c310_alpha",
    },
    R634LbFn {
        name: "sub_5273C0",
        ea: 0x005273C0,
        size: 1037,
        sha256: "6c8e933768a0801379bb04bf4031141cfd998cf30455990843b84dd3638dc9ed",
        fnv64: 0xCACB_A8DD_2FF2_4D9E,
        semantic: "particle spawn: kind lookup 661958/661950[a2]==1 && 7CBACC && 7C4D24==7C4D28[0] && 7C4BEC!=1 -> flag; gates 7C3D44>=1, slot, 853B24; allowed if (a1+132)&0x7fffffff==0 or 54B9B0<=a1+132; a6 times: find 200-slot free (89236C[3000*a2+1+15j]==0); a5 nonzero else 1.5259022e-5; v29=a3/v14, v22=a4/v14; if a1+124 abs !=0 add t*inv*59EEE5-inv; collide 200 with r=v25[13]*59EEED; type10 vs 11 halves; else fill lifetime 5474D8((a1+112)>>1), pos a1, radius decay 54B9B0, corners (v29+/-v15, v22+/-v15), word10=*(a1+128), word14=flag; type4 -> 421BB0",
        test: "r634lb_5273c0_spawn",
    },
    R634LbFn {
        name: "sub_4C4B30",
        ea: 0x004C4B30,
        size: 1039,
        sha256: "c81eea9a66618b546e455dd4b83b6fd65bcf13ae4ad452b0ed246943ce3d9920",
        fnv64: 0x02AB_F2BD_B447_85D2,
        semantic: "grid init: seed 7C4C3A[i+1]=i for i 0..16; row=7C4C9C; v2=7*row; tables 5B9D8C..A0 -> 7C4CE4/D10/CF0/CF4/CF8/CFC; 547C8C(168*row,20/16); row rank 0->(1c,20,14)=(0,1,1), 1->(0,2,1), 2->(1,2,1); d18=5B9DA4[42*row+7*word0]; d44..60=0; 4C4CEC=4 if 7C4BEC<=1 else 2; 0 -> 1 row, 1 -> 2, 2..4 -> 826566>>16 via 4FBBA0 (-1 skip); fill 8-count by 4C3A20; d48=count, d44=d54+count; 4C40E0",
        test: "r634lb_4c4b30_grid",
    },
    R634LbFn {
        name: "sub_56A450",
        ea: 0x0056A450,
        size: 1053,
        sha256: "d12b9089290f7e9643725b32e45c4340e20010716a1ef7cd3fc2b630a77899a0",
        fnv64: 0x6E93_D689_B67B_4A6A,
        semantic: "atoi/strtol: skip ctype IsTable[c+1]&2; sign at +12; base 8/10/16 (0, 0x/0X); accumulate v35=d*base+v35 or 64-bit v30; count v4; flags&0x40 64-bit negate when '-'; else 32-bit negate; store byte/word/dword/qword via flags&1,&4,&8,&0x10; return count incl. skipped/sign",
        test: "r634lb_56a450_atoi",
    },
    R634LbFn {
        name: "sub_45FFA0",
        ea: 0x0045FFA0,
        size: 1059,
        sha256: "34c8b37119dd0a910571e9bfd99eeee6ecf497998a8b485bbcd9536ec5d9c02b",
        fnv64: 0x939B_89DE_5A6D_4163,
        semantic: "HUD status: gate word_82650E!=0 or 826518==0 -> 0; rect 6817F4=281, 6817FC=416, 6817F0=151, 6817F8=490; 537150 colors 0x7F000008/0x11, pairs 0xFF000040/0xFF000008 x7, 4x -1; 4ECA00(135,281)==0 or 480190()!=0 -> 6817EC=0; else word==0&&dword!=0 -> 1, else {0; word_681714=0}; 4x 537150(-1); 52F9A0, 49DD00(0.899999976), 44F9B0(151,279), 44FAA0(&byte_681808), 52F9B0",
        test: "r634lb_45ffa0_hud",
    },
    R634LbFn {
        name: "sub_423D30",
        ea: 0x00423D30,
        size: 1064,
        sha256: "e2471544bcc6a9fd2647f00b36b456e102ddcebb304ff5982cb7f7bb99cb6b30",
        fnv64: 0xA474_26A7_5665_430D,
        semantic: "race audio triggers: classic 7C4BEC==1 -> v18=49152 if a3 else 0x3FFF; pos a1[62]: 652..=945 & t%4000>3990 -> rand 64..127 tone; (20..=400 or 1400..=1480): slot 5CEBC0+28*a1[122]: word+4-- reload word+5, +4000, byte14-=15, low16 or v18; expire t%8000>7980 -> count=rand%3+3, word5=rand&0xF+16, byte12=10, offset rand%0xFFFF or v18, 13=64, 14=127; (20..=400 or 1400..=1480) t%5000>4975 -> rand%45+80 tone; 1320..=1372 t%5000>4950 && 5CEBBC==0 && 5CEBB8<=a1[127] -> 64 + 5CEBBC=1; 857..=904 t%5000>4950 && 5CEBBC==1 -> 64 + 5CEBBC=2",
        test: "r634lb_423d30_audio",
    },
    R634LbFn {
        name: "sub_497500",
        ea: 0x00497500,
        size: 1064,
        sha256: "156f1b34743350ca3e5cf008350e485208b18aa3f3335f7206680c53a2844dba",
        fnv64: 0xB739_8667_D9EC_4D28,
        semantic: "race result list: 497480; 7C4B80,+/-1 init; byte_72AF50=0; 4A4C50==0 return; 451030/451060/451120/451090 gather; 4530B0(&v11)!=-1 -> 451150(...v21+13), 453090==2 -> 72AF28[0]=&byte_72AF50, '%s:  %d' with 530080 and v13[3]-v30, 72AF2C=strlen+1+ptr, 0; else proceed predicate (v19!=0 ? v31<3 : v15!=0 && (v18==-1 or v31<v18) && v31<3) -> v25/v27=v21[19/20], 452960/452910; v15||v19 -> 4974A0(&v11); v25>0 && 4510C0==0 -> 451300(&v24), 476730(2); v27 likewise; 453090==2 -> v20[v16]!=0 ? sprintf(530080) : 452260+sprintf+advance 72AF2C",
        test: "r634lb_497500_result",
    },
    R634LbFn {
        name: "sub_51F3D0",
        ea: 0x0051F3D0,
        size: 1067,
        sha256: "926b102846e74ab0cf971353539b0d7ad14a3c8e5e9e0baf68bc97c0b4840fcb",
        fnv64: 0xD6A6_4754_C730_D0DE,
        semantic: "standings render: 530080 title copy; 4x 520E40(7CB074=2.7, 0xFF00FFFF, ...); for i<741404[0]: 4A5850 -> row; y=i*v29[7]+v29[6]; entry v34[171]==1 -> copy 530080(1) and color 0xFFAAAAAA else 4A4EF0 and -1; 520E40 x0,1,3,4; 4A4E90/4A4F40; v34[504]&4 -> 0xFFFFFF00; 530080 copy; sprintf v27[i]; tail: 72AF28[0]!=0 -> 520E40(7CB070=3.6,-256,v29[5],y); j>=1 520E40(-1, j==2?v29[1]:v29[0], 0, y), y+=2*v29[9]",
        test: "r634lb_51f3d0_standings",
    },
    R634LbFn {
        name: "sub_53A280",
        ea: 0x0053A280,
        size: 1098,
        sha256: "ca4f4b37790caab4341c76a39213612d3bbba096534078b2deb7a54be451b2d1",
        fnv64: 0xD387_43FE_E38D_8702,
        semantic: "menu table: 8AF08C=&8AF088; 4E4DC0 3 blocks (8AF090 count6, 8AF1B0 count2, 8AF2D0 count6) callbacks 53BE20/53BEA0/53BFA0, 53C630/53C6A0, 53CAB0/53CC00; rect 8AF3F0=275,119,614,239,404=120,408=275,40C=102,410=614,414=116,41C=14; 8 rows x=275,y=14i+123,x2=614,y2=y+14,w=339,h=14; tables: 530080(5C33DC[16j+2i]); width=5C33E0[...]+x-1",
        test: "r634lb_53a280_menu",
    },
    R634LbFn {
        name: "sub_43EE70",
        ea: 0x0043EE70,
        size: 1099,
        sha256: "86d8ef6257b2f633b50439d62bfe62647c60940aa696805178c0fa41a0cf3ebc",
        fnv64: 0x523F_99DC_7370_B18D,
        semantic: "camera basis step B: class 65A9D8[2*class]>32 -> tilt (0,1,-3.25); gate body+128<0.707f; state0: 43E270, 43E310; y -= 0.5*(f94*0.5); speed=sqrt(f434^2+f43C^2)*0.05 clamp 6.0 then y-=speed; tilt 0.05/0.5 via 3x3 at body+52; class1/2/3 variants; state1 adopts else 65A9D4 gated pos+diff; final copy",
        test: "r634lb_43ee70_basis",
    },
    R634LbFn {
        name: "sub_468BD0",
        ea: 0x00468BD0,
        size: 1114,
        sha256: "b37546da9b1eba67d871a9793d811ae1abf98b0c840614df2e10f38199a8a83a",
        fnv64: 0xB26E_88CA_71C7_A414,
        semantic: "text key handler: row 684A48, table 684A54 (70 dwords each), count 684A44; 19200 up, 19712 down (skip type4 rows), 13 enter, 8 backspace, 9 tab, 21248 clear, else char input; editing type14 max len 31 if row==1 else 7, 47FFE0 gate; type6 enter -> 1 if word57 else 3; type7 -> toggle word46; dword_684A4C length; 726BF8=0",
        test: "r634lb_468bd0_text",
    },
    R634LbFn {
        name: "sub_428C40",
        ea: 0x00428C40,
        size: 1123,
        sha256: "50e09ac897bba3ce6ce852c4cbd4b83dac0b73b0871d5b1feabcb355eb8c0c42",
        fnv64: 0x40F8_7A5A_C9C1_F375,
        semantic: "racer draw: 427520(model+8, model+20, off_5AE5E0)>=0; classic: a1!=0 -> 49152/off+6 else 0x3FFF/off+4; nonclassic 429350()/off+4; model flag 0x10==0 && 853B64>853B5C && off<3 && a1==0 -> 428640; v7=fabs(model+2080 - 5CEE58[49a1]+2080) or model+2084; 42DBC0(a2[2],v4,(int)(v7*65536)); byte_5CEF98[off]=1; entries model+2108: +24i+2116>-1 -> sheet off+22 (or +24), 42DEC0; flag 0x20: 42E8A0==0 -> 42CDF0; flag1732&0x10 -> 427670 else 42ED40; 5256A0; else 42E8A0!=0 -> 42ED40; byte1110 -> 427BE0, a2[4]=1; else a2[4]!=0 -> 42CDF0, a2[4]=0",
        test: "r634lb_428c40_draw",
    },
    R634LbFn {
        name: "sub_419D10",
        ea: 0x00419D10,
        size: 1124,
        sha256: "258d2cce1919742d1f93932e6e0bad210c08b729db64c9c5f4373b48a85dc9c8",
        fnv64: 0x6C7B_9A48_D4D3_34C9,
        semantic: "position tick: v12[0]=a1+248, if != a2: i 1..19: delta = (7C4CF0 != ((flag1449&2)==0)) ? i : -i; sum wrapped into [0,65A9D0); stop at target; j<3 mask=41CC80(): (64F1A4+84*v12[0]+76)&mask==0 -> 5CCEA4[j]-=200, 5CCE6C = j==0?1:(j==2?-1:0); else inner k<i miss -> 5CCEA4[j]-=65; 7C4CE4==15 & pos 1200..1260 or 1418..1454: 1476 3->AC,5->AC+A4[0],7->A4[0]; flag504&1 & 7C4CE4==10 & 7C4CF0!=0 & pos 521..540: 1476 7->A4[0],6->A8,5->AC; flag1 & CE4==16 & CF0==0 & pos 296..320: 1476<=6 (==6 AC) else AC+A8",
        test: "r634lb_419d10_tick",
    },
    R634LbFn {
        name: "sub_579560",
        ea: 0x00579560,
        size: 1125,
        sha256: "0f3abed2d5ab8705bc10a97c47ab796f875fff4fb76a6f913657fd48f88c8e01",
        fnv64: 0xAD37_2ADD_069E_EB85,
        semantic: "audio wave: tags 138 path,147 second,133 v33,129 bits,130 channels,132 rate 22050,131 v32,134 v9,135 v10,145 v11,146 mode,254 end; a1==2 resets v9/v33/v10; v9>=-1; v10>0 -> v25=1 else -1; write rate,bits,channels,v32,v33,byte5=a9,word5=a7; mode 0/2 -> 57C7C0/57C980; 1 -> 57C7F0+bytes8/9; 3 -> v19=a5*0.000244140625*rate, 9E6DA4>=0 ok else mode=0; fmt (16,1)=4,(16,2)=8,(8,1)=1,(8,2)=2; v14=clamp((9E6D70>>16)+v11,0,100); v15=a5*0.000244140625*v31/(u16)9E6D70*dbl_5AB414; 565318(...)",
        test: "r634lb_579560_wave",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R634LbObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R634LB_OBS: [R634LbObs; 300] = [
    R634LbObs {
        label: "541920.5B31D4",
        ea: 0x005B31D4,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "541920.5BA1D0",
        ea: 0x005BA1D0,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "541920.5C3758",
        ea: 0x005C3758,
        vals: [1, 1, 1, 1, 1, 2, 3],
    },
    R634LbObs {
        label: "541920.5C37DE",
        ea: 0x005C37DE,
        vals: [147328, 147328, 147328, 147328, 147328, 147328, 147328],
    },
    R634LbObs {
        label: "541920.5C37F0",
        ea: 0x005C37F0,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "541920.741BD0",
        ea: 0x00741BD0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "541920.7C4CE4",
        ea: 0x007C4CE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "541920.7C4D04",
        ea: 0x007C4D04,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R634LbObs {
        label: "541920.8B0F7C",
        ea: 0x008B0F7C,
        vals: [1, 1, 1, 1, 1, 0, 0],
    },
    R634LbObs {
        label: "541920.8B0F84",
        ea: 0x008B0F84,
        vals: [255, 255, 255, 255, 255, 255, 255],
    },
    R634LbObs {
        label: "541920.8B0F88",
        ea: 0x008B0F88,
        vals: [255, 255, 255, 255, 255, 255, 255],
    },
    R634LbObs {
        label: "541920.8B0F8C",
        ea: 0x008B0F8C,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R634LbObs {
        label: "541920.8B0F94",
        ea: 0x008B0F94,
        vals: [22, 22, 22, 22, 22, 22, 22],
    },
    R634LbObs {
        label: "541920.8B0F98",
        ea: 0x008B0F98,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "541920.8B0F9C",
        ea: 0x008B0F9C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "541920.8B1B78",
        ea: 0x008B1B78,
        vals: [4553, 4553, 4553, 4553, 4553, 4553, 4553],
    },
    R634LbObs {
        label: "541920.8B1B7C",
        ea: 0x008B1B7C,
        vals: [4554, 4554, 4554, 4554, 4554, 4554, 4554],
    },
    R634LbObs {
        label: "541920.8B1B94",
        ea: 0x008B1B94,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "43E7D0.592A8A",
        ea: 0x00592A8A,
        vals: [1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616],
    },
    R634LbObs {
        label: "43E7D0.592A8E",
        ea: 0x00592A8E,
        vals: [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608],
    },
    R634LbObs {
        label: "43E7D0.65A9D4",
        ea: 0x0065A9D4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "43E7D0.661968",
        ea: 0x00661968,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "40C5F0.5914C8",
        ea: 0x005914C8,
        vals: [3435973837, 3435973837, 3435973837, 3435973837, 3435973837, 3435973837, 3435973837],
    },
    R634LbObs {
        label: "40C5F0.5914D0",
        ea: 0x005914D0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "40C5F0.853B5C",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R634LbObs {
        label: "446AE0.59305D",
        ea: 0x0059305D,
        vals: [1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000],
    },
    R634LbObs {
        label: "446AE0.593061",
        ea: 0x00593061,
        vals: [3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472, 3221225472],
    },
    R634LbObs {
        label: "446AE0.593065",
        ea: 0x00593065,
        vals: [1038323257, 1038323257, 1038323257, 1038323257, 1038323257, 1038323257, 1038323257],
    },
    R634LbObs {
        label: "446AE0.59306D",
        ea: 0x0059306D,
        vals: [1202590843, 1202590843, 1202590843, 1202590843, 1202590843, 1202590843, 1202590843],
    },
    R634LbObs {
        label: "446AE0.593075",
        ea: 0x00593075,
        vals: [3185806905, 3185806905, 3185806905, 3185806905, 3185806905, 3185806905, 3185806905],
    },
    R634LbObs {
        label: "446AE0.593079",
        ea: 0x00593079,
        vals: [1028443341, 1028443341, 1028443341, 1028443341, 1028443341, 1028443341, 1028443341],
    },
    R634LbObs {
        label: "446AE0.59307D",
        ea: 0x0059307D,
        vals: [3175926989, 3175926989, 3175926989, 3175926989, 3175926989, 3175926989, 3175926989],
    },
    R634LbObs {
        label: "446AE0.5B0950",
        ea: 0x005B0950,
        vals: [1152703086, 1152703086, 3282236624, 1152703086, 1152703086, 1141543023, 1152703086],
    },
    R634LbObs {
        label: "446AE0.5B0954",
        ea: 0x005B0954,
        vals: [3300186734, 3300186734, 3282236624, 3300186734, 3300186734, 3289026671, 3300186734],
    },
    R634LbObs {
        label: "446AE0.6711D8",
        ea: 0x006711D8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "446AE0.6760FC",
        ea: 0x006760FC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "446AE0.676100",
        ea: 0x00676100,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "446AE0.680F98",
        ea: 0x00680F98,
        vals: [1156579328, 1156579328, 1155698688, 1156579328, 1156579328, 1134559232, 1156579328],
    },
    R634LbObs {
        label: "446AE0.680F9C",
        ea: 0x00680F9C,
        vals: [1149173760, 1149173760, 1120927744, 1149173760, 1149173760, 1131413504, 1149173760],
    },
    R634LbObs {
        label: "446AE0.821B30",
        ea: 0x00821B30,
        vals: [365, 365, 365, 365, 365, 359, 56],
    },
    R634LbObs {
        label: "446AE0.821B34",
        ea: 0x00821B34,
        vals: [460, 460, 460, 460, 460, 202, 103],
    },
    R634LbObs {
        label: "446AE0.9E6D54",
        ea: 0x009E6D54,
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R634LbObs {
        label: "4BF6A0.821B30",
        ea: 0x00821B30,
        vals: [365, 365, 365, 365, 365, 359, 56],
    },
    R634LbObs {
        label: "4BF6A0.821B34",
        ea: 0x00821B34,
        vals: [460, 460, 460, 460, 460, 202, 103],
    },
    R634LbObs {
        label: "4C41B0.5BA268",
        ea: 0x005BA268,
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R634LbObs {
        label: "4C41B0.7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4CB4",
        ea: 0x007C4CB4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4CB8",
        ea: 0x007C4CB8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4CBC",
        ea: 0x007C4CBC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4CC0",
        ea: 0x007C4CC0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4CC8",
        ea: 0x007C4CC8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4CCC",
        ea: 0x007C4CCC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4CD0",
        ea: 0x007C4CD0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4CD4",
        ea: 0x007C4CD4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4CD8",
        ea: 0x007C4CD8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4CE4",
        ea: 0x007C4CE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D00",
        ea: 0x007C4D00,
        vals: [7, 7, 7, 7, 7, 7, 7],
    },
    R634LbObs {
        label: "4C41B0.7C4D0C",
        ea: 0x007C4D0C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D10",
        ea: 0x007C4D10,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "4C41B0.7C4D14",
        ea: 0x007C4D14,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D18",
        ea: 0x007C4D18,
        vals: [3, 3, 3, 3, 3, 3, 3],
    },
    R634LbObs {
        label: "4C41B0.7C4D1C",
        ea: 0x007C4D1C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D20",
        ea: 0x007C4D20,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R634LbObs {
        label: "4C41B0.7C4D24",
        ea: 0x007C4D24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D28",
        ea: 0x007C4D28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D2C",
        ea: 0x007C4D2C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "4C41B0.7C4D30",
        ea: 0x007C4D30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D34",
        ea: 0x007C4D34,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D44",
        ea: 0x007C4D44,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R634LbObs {
        label: "4C41B0.7C4D48",
        ea: 0x007C4D48,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "4C41B0.7C4D4C",
        ea: 0x007C4D4C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "4C41B0.7C4D50",
        ea: 0x007C4D50,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D54",
        ea: 0x007C4D54,
        vals: [7, 7, 7, 7, 7, 7, 7],
    },
    R634LbObs {
        label: "4C41B0.7C4D58",
        ea: 0x007C4D58,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D5C",
        ea: 0x007C4D5C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D60",
        ea: 0x007C4D60,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.7C4D64",
        ea: 0x007C4D64,
        vals: [1702259026, 1702259026, 1702259026, 1702259026, 1702259026, 1702259026, 1702259026],
    },
    R634LbObs {
        label: "4C41B0.7C4D78",
        ea: 0x007C4D78,
        vals: [10, 10, 10, 10, 10, 10, 10],
    },
    R634LbObs {
        label: "4C41B0.7C4D80",
        ea: 0x007C4D80,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "4C41B0.7C4DA0",
        ea: 0x007C4DA0,
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R634LbObs {
        label: "4C41B0.7C4DC8",
        ea: 0x007C4DC8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C41B0.826566",
        ea: 0x00826566,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
    R634LbObs {
        label: "550390.5C3930",
        ea: 0x005C3930,
        vals: [16, 16, 16, 16, 16, 16, 16],
    },
    R634LbObs {
        label: "550390.9ED650",
        ea: 0x009ED650,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "536D50.5C2EB4",
        ea: 0x005C2EB4,
        vals: [1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960],
    },
    R634LbObs {
        label: "536D50.5C2EB8",
        ea: 0x005C2EB8,
        vals: [931135616, 931135616, 931135616, 931135616, 931135616, 931135616, 931135616],
    },
    R634LbObs {
        label: "536D50.5C2EBC",
        ea: 0x005C2EBC,
        vals: [1164181504, 1164181504, 1164181504, 1164181504, 1164181504, 1135706112, 1164181504],
    },
    R634LbObs {
        label: "536D50.5C2EC0",
        ea: 0x005C2EC0,
        vals: [1157365760, 1157365760, 1157365760, 1157365760, 1157365760, 1128857600, 1157365760],
    },
    R634LbObs {
        label: "536D50.5C2EC4",
        ea: 0x005C2EC4,
        vals: [1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960],
    },
    R634LbObs {
        label: "536D50.5C2EC8",
        ea: 0x005C2EC8,
        vals: [931135616, 931135616, 931135616, 931135616, 931135616, 931135616, 931135616],
    },
    R634LbObs {
        label: "536D50.5C2ECC",
        ea: 0x005C2ECC,
        vals: [4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295],
    },
    R634LbObs {
        label: "536D50.5C2ED0",
        ea: 0x005C2ED0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "536D50.5C2ED4",
        ea: 0x005C2ED4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "536D50.5C2ED8",
        ea: 0x005C2ED8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "536D50.5C2EDC",
        ea: 0x005C2EDC,
        vals: [1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1136754688, 1164967936],
    },
    R634LbObs {
        label: "536D50.5C2EE0",
        ea: 0x005C2EE0,
        vals: [1157365760, 1157365760, 1157365760, 1157365760, 1157365760, 1128857600, 1157365760],
    },
    R634LbObs {
        label: "536D50.5C2EE4",
        ea: 0x005C2EE4,
        vals: [1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960],
    },
    R634LbObs {
        label: "536D50.5C2EE8",
        ea: 0x005C2EE8,
        vals: [931135616, 931135616, 931135616, 931135616, 931135616, 931135616, 931135616],
    },
    R634LbObs {
        label: "536D50.5C2EEC",
        ea: 0x005C2EEC,
        vals: [4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295],
    },
    R634LbObs {
        label: "536D50.5C2EF0",
        ea: 0x005C2EF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "536D50.5C2EF4",
        ea: 0x005C2EF4,
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R634LbObs {
        label: "536D50.5C2EF8",
        ea: 0x005C2EF8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "536D50.5C2EFC",
        ea: 0x005C2EFC,
        vals: [1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1136754688, 1164967936],
    },
    R634LbObs {
        label: "536D50.5C2F00",
        ea: 0x005C2F00,
        vals: [1158086656, 1158086656, 1158086656, 1158086656, 1158086656, 1130954752, 1158086656],
    },
    R634LbObs {
        label: "536D50.5C2F04",
        ea: 0x005C2F04,
        vals: [1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960],
    },
    R634LbObs {
        label: "536D50.5C2F08",
        ea: 0x005C2F08,
        vals: [931135616, 931135616, 931135616, 931135616, 931135616, 931135616, 931135616],
    },
    R634LbObs {
        label: "536D50.5C2F0C",
        ea: 0x005C2F0C,
        vals: [4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295],
    },
    R634LbObs {
        label: "536D50.5C2F10",
        ea: 0x005C2F10,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "536D50.5C2F14",
        ea: 0x005C2F14,
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R634LbObs {
        label: "536D50.5C2F18",
        ea: 0x005C2F18,
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R634LbObs {
        label: "536D50.5C2F1C",
        ea: 0x005C2F1C,
        vals: [1164181504, 1164181504, 1164181504, 1164181504, 1164181504, 1135706112, 1164181504],
    },
    R634LbObs {
        label: "536D50.5C2F20",
        ea: 0x005C2F20,
        vals: [1158086656, 1158086656, 1158086656, 1158086656, 1158086656, 1130954752, 1158086656],
    },
    R634LbObs {
        label: "536D50.5C2F24",
        ea: 0x005C2F24,
        vals: [1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960, 1065352960],
    },
    R634LbObs {
        label: "536D50.5C2F28",
        ea: 0x005C2F28,
        vals: [931135616, 931135616, 931135616, 931135616, 931135616, 931135616, 931135616],
    },
    R634LbObs {
        label: "536D50.5C2F2C",
        ea: 0x005C2F2C,
        vals: [4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295],
    },
    R634LbObs {
        label: "536D50.5C2F30",
        ea: 0x005C2F30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "536D50.5C2F34",
        ea: 0x005C2F34,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "536D50.5C2F38",
        ea: 0x005C2F38,
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R634LbObs {
        label: "536D50.680F78",
        ea: 0x00680F78,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "536D50.680F7C",
        ea: 0x00680F7C,
        vals: [1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936],
    },
    R634LbObs {
        label: "536D50.680F80",
        ea: 0x00680F80,
        vals: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R634LbObs {
        label: "536D50.680F84",
        ea: 0x00680F84,
        vals: [1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656],
    },
    R634LbObs {
        label: "536D50.680F94",
        ea: 0x00680F94,
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R634LbObs {
        label: "4327B0.5E05B0",
        ea: 0x005E05B0,
        vals: [12, 12, 12, 12, 12, 0, 12],
    },
    R634LbObs {
        label: "4327B0.5E05B4",
        ea: 0x005E05B4,
        vals: [35, 35, 35, 35, 35, 0, 35],
    },
    R634LbObs {
        label: "4327B0.5E05E0",
        ea: 0x005E05E0,
        vals: [96999200, 53417760, 54138656, 53548832, 53417760, 0, 52893472],
    },
    R634LbObs {
        label: "4327B0.5E060C",
        ea: 0x005E060C,
        vals: [399, 399, 399, 399, 399, 0, 399],
    },
    R634LbObs {
        label: "4327B0.5E0624",
        ea: 0x005E0624,
        vals: [96991256, 53409816, 54130712, 53540888, 53409816, 0, 52885528],
    },
    R634LbObs {
        label: "4327B0.5E0628",
        ea: 0x005E0628,
        vals: [96996044, 53414604, 54135500, 53545676, 53414604, 0, 52890316],
    },
    R634LbObs {
        label: "4327B0.5E0B38",
        ea: 0x005E0B38,
        vals: [60, 60, 60, 60, 60, 0, 60],
    },
    R634LbObs {
        label: "4327B0.5E0B54",
        ea: 0x005E0B54,
        vals: [96997640, 53416200, 54137096, 53547272, 53416200, 0, 52891912],
    },
    R634LbObs {
        label: "4327B0.5E0B5C",
        ea: 0x005E0B5C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4327B0.5E0B60",
        ea: 0x005E0B60,
        vals: [96999080, 53417640, 54138536, 53548712, 53417640, 0, 52893352],
    },
    R634LbObs {
        label: "4327B0.5E0B64",
        ea: 0x005E0B64,
        vals: [6, 6, 6, 6, 6, 0, 6],
    },
    R634LbObs {
        label: "4327B0.5E0B68",
        ea: 0x005E0B68,
        vals: [96999080, 53417640, 54138536, 53548712, 53417640, 0, 52893352],
    },
    R634LbObs {
        label: "4327B0.5E0B6C",
        ea: 0x005E0B6C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4327B0.5E0B70",
        ea: 0x005E0B70,
        vals: [96999200, 53417760, 54138656, 53548832, 53417760, 0, 52893472],
    },
    R634LbObs {
        label: "4327B0.5E0B74",
        ea: 0x005E0B74,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4327B0.5E0B78",
        ea: 0x005E0B78,
        vals: [96999200, 53417760, 54138656, 53548832, 53417760, 0, 52893472],
    },
    R634LbObs {
        label: "4327B0.64F194",
        ea: 0x0064F194,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R634LbObs {
        label: "4327B0.64F19C",
        ea: 0x0064F19C,
        vals: [12, 12, 12, 12, 12, 0, 12],
    },
    R634LbObs {
        label: "4327B0.64F1A4",
        ea: 0x0064F1A4,
        vals: [96694316, 53112876, 53833772, 53243948, 53112876, 0, 52588588],
    },
    R634LbObs {
        label: "4327B0.64F1AC",
        ea: 0x0064F1AC,
        vals: [98243573, 54662133, 55383029, 54793205, 54662133, 0, 54137845],
    },
    R634LbObs {
        label: "4327B0.64F1B0",
        ea: 0x0064F1B0,
        vals: [96694280, 53112840, 53833736, 53243912, 53112840, 0, 52588552],
    },
    R634LbObs {
        label: "4327B0.655B9C",
        ea: 0x00655B9C,
        vals: [135, 135, 135, 135, 135, 0, 135],
    },
    R634LbObs {
        label: "4327B0.65A9D0",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R634LbObs {
        label: "479170.5B37E8",
        ea: 0x005B37E8,
        vals: [20, 20, 20, 20, 20, 20, 20],
    },
    R634LbObs {
        label: "479170.68C340",
        ea: 0x0068C340,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "479170.68C438",
        ea: 0x0068C438,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "479170.68C43C",
        ea: 0x0068C43C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "479170.68C440",
        ea: 0x0068C440,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "479170.68C444",
        ea: 0x0068C444,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "479170.68C448",
        ea: 0x0068C448,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "479170.729284",
        ea: 0x00729284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LbObs {
        label: "479170.72B5B4",
        ea: 0x0072B5B4,
        vals: [13, 13, 13, 13, 13, 13, 13],
    },
    R634LbObs {
        label: "479170.7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "479170.821B30",
        ea: 0x00821B30,
        vals: [365, 365, 365, 365, 365, 359, 56],
    },
    R634LbObs {
        label: "46C310.5B0830",
        ea: 0x005B0830,
        vals: [1061997773, 1061997773, 1045220557, 1061997773, 1061997773, 1065353216, 1065353216],
    },
    R634LbObs {
        label: "46C310.5B0834",
        ea: 0x005B0834,
        vals: [1045220557, 1045220557, 0, 1045220557, 1045220557, 0, 0],
    },
    R634LbObs {
        label: "46C310.5B2B90",
        ea: 0x005B2B90,
        vals: [4310, 4309, 4294967295, 4311, 4308, 4107, 0],
    },
    R634LbObs {
        label: "46C310.5B2B94",
        ea: 0x005B2B94,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "46C310.9E800C",
        ea: 0x009E800C,
        vals: [1898058592, 1934037856, 1934037856, 1934037856, 1934037856, 1931023200, 1931023200],
    },
    R634LbObs {
        label: "46C310.9E8014",
        ea: 0x009E8014,
        vals: [1898058464, 1934037728, 1934037728, 1934037728, 1934037728, 1931023072, 1931023072],
    },
    R634LbObs {
        label: "5273C0.59EEE5",
        ea: 0x0059EEE5,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "5273C0.59EEED",
        ea: 0x0059EEED,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "5273C0.661950",
        ea: 0x00661950,
        vals: [6664240, 6664240, 6664240, 6664240, 6664240, 0, 6664240],
    },
    R634LbObs {
        label: "5273C0.661958",
        ea: 0x00661958,
        vals: [0, 0, 0, 0, 0, 0, 6681040],
    },
    R634LbObs {
        label: "5273C0.7C3D44",
        ea: 0x007C3D44,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "5273C0.7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "5273C0.7C4D24",
        ea: 0x007C4D24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "5273C0.7C4D28",
        ea: 0x007C4D28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "5273C0.7CBACC",
        ea: 0x007CBACC,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LbObs {
        label: "5273C0.853B24",
        ea: 0x00853B24,
        vals: [0, 0, 0, 0, 0, 0, 1],
    },
    R634LbObs {
        label: "5273C0.89236C",
        ea: 0x0089236C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "5273C0.89812C",
        ea: 0x0089812C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.5B9D8C",
        ea: 0x005B9D8C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.5B9D90",
        ea: 0x005B9D90,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.5B9D94",
        ea: 0x005B9D94,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.5B9D98",
        ea: 0x005B9D98,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.5B9D9C",
        ea: 0x005B9D9C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.5B9DA0",
        ea: 0x005B9DA0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.5B9DA4",
        ea: 0x005B9DA4,
        vals: [3, 3, 3, 3, 3, 3, 3],
    },
    R634LbObs {
        label: "4C4B30.5BA268",
        ea: 0x005BA268,
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R634LbObs {
        label: "4C4B30.7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4C3A",
        ea: 0x007C4C3A,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4C9C",
        ea: 0x007C4C9C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4CE4",
        ea: 0x007C4CE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4CEC",
        ea: 0x007C4CEC,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R634LbObs {
        label: "4C4B30.7C4CF0",
        ea: 0x007C4CF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4CF4",
        ea: 0x007C4CF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4CF8",
        ea: 0x007C4CF8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4CFC",
        ea: 0x007C4CFC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D10",
        ea: 0x007C4D10,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "4C4B30.7C4D14",
        ea: 0x007C4D14,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D18",
        ea: 0x007C4D18,
        vals: [3, 3, 3, 3, 3, 3, 3],
    },
    R634LbObs {
        label: "4C4B30.7C4D1C",
        ea: 0x007C4D1C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D20",
        ea: 0x007C4D20,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R634LbObs {
        label: "4C4B30.7C4D24",
        ea: 0x007C4D24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D28",
        ea: 0x007C4D28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D2C",
        ea: 0x007C4D2C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "4C4B30.7C4D30",
        ea: 0x007C4D30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D34",
        ea: 0x007C4D34,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D44",
        ea: 0x007C4D44,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R634LbObs {
        label: "4C4B30.7C4D48",
        ea: 0x007C4D48,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "4C4B30.7C4D4C",
        ea: 0x007C4D4C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "4C4B30.7C4D50",
        ea: 0x007C4D50,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D54",
        ea: 0x007C4D54,
        vals: [7, 7, 7, 7, 7, 7, 7],
    },
    R634LbObs {
        label: "4C4B30.7C4D58",
        ea: 0x007C4D58,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D5C",
        ea: 0x007C4D5C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D60",
        ea: 0x007C4D60,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4D64",
        ea: 0x007C4D64,
        vals: [1702259026, 1702259026, 1702259026, 1702259026, 1702259026, 1702259026, 1702259026],
    },
    R634LbObs {
        label: "4C4B30.7C4D78",
        ea: 0x007C4D78,
        vals: [10, 10, 10, 10, 10, 10, 10],
    },
    R634LbObs {
        label: "4C4B30.7C4D80",
        ea: 0x007C4D80,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "4C4B30.7C4DA0",
        ea: 0x007C4DA0,
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R634LbObs {
        label: "4C4B30.7C4DC8",
        ea: 0x007C4DC8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.7C4DCC",
        ea: 0x007C4DCC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "4C4B30.826566",
        ea: 0x00826566,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
    R634LbObs {
        label: "45FFA0.681714",
        ea: 0x00681714,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "45FFA0.6817EC",
        ea: 0x006817EC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "45FFA0.6817F0",
        ea: 0x006817F0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "45FFA0.6817F4",
        ea: 0x006817F4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "45FFA0.6817F8",
        ea: 0x006817F8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "45FFA0.6817FC",
        ea: 0x006817FC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "45FFA0.681808",
        ea: 0x00681808,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "45FFA0.82650E",
        ea: 0x0082650E,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "45FFA0.826518",
        ea: 0x00826518,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "423D30.5CEBB8",
        ea: 0x005CEBB8,
        vals: [0, 0, 0, 0, 1, 0, 1],
    },
    R634LbObs {
        label: "423D30.5CEBBC",
        ea: 0x005CEBBC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "423D30.5CEBC0",
        ea: 0x005CEBC0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "423D30.7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "497500.72AF28",
        ea: 0x0072AF28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "497500.72AF2C",
        ea: 0x0072AF2C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "497500.72AF50",
        ea: 0x0072AF50,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "497500.7C4B80",
        ea: 0x007C4B80,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "497500.7C4CE0",
        ea: 0x007C4CE0,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R634LbObs {
        label: "51F3D0.72AF28",
        ea: 0x0072AF28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "51F3D0.741404",
        ea: 0x00741404,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "51F3D0.7CB070",
        ea: 0x007CB070,
        vals: [1080452711, 1080452711, 1080452711, 1080452711, 1080452711, 0, 1080452711],
    },
    R634LbObs {
        label: "51F3D0.7CB074",
        ea: 0x007CB074,
        vals: [1076677837, 1076677837, 1076677837, 1076677837, 1076677837, 0, 1076677837],
    },
    R634LbObs {
        label: "53A280.5C33DC",
        ea: 0x005C33DC,
        vals: [15, 15, 15, 15, 15, 15, 15],
    },
    R634LbObs {
        label: "53A280.5C33E0",
        ea: 0x005C33E0,
        vals: [23, 23, 23, 23, 23, 23, 23],
    },
    R634LbObs {
        label: "53A280.8AF088",
        ea: 0x008AF088,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "53A280.8AF08C",
        ea: 0x008AF08C,
        vals: [9105544, 9105544, 9105544, 9105544, 9105544, 9105544, 9105544],
    },
    R634LbObs {
        label: "53A280.8AF090",
        ea: 0x008AF090,
        vals: [153072008, 109490568, 110211464, 109621640, 109490568, 109490568, 108966280],
    },
    R634LbObs {
        label: "53A280.8AF094",
        ea: 0x008AF094,
        vals: [6, 6, 6, 6, 6, 6, 6],
    },
    R634LbObs {
        label: "53A280.8AF1B0",
        ea: 0x008AF1B0,
        vals: [153071944, 109490504, 110211400, 109621576, 109490504, 109490504, 108966216],
    },
    R634LbObs {
        label: "53A280.8AF2D0",
        ea: 0x008AF2D0,
        vals: [153071880, 109490440, 110211336, 109621512, 109490440, 109490440, 108966152],
    },
    R634LbObs {
        label: "53A280.8AF3F0",
        ea: 0x008AF3F0,
        vals: [275, 275, 275, 275, 275, 275, 275],
    },
    R634LbObs {
        label: "53A280.8AF3F4",
        ea: 0x008AF3F4,
        vals: [119, 119, 119, 119, 119, 119, 119],
    },
    R634LbObs {
        label: "53A280.8AF3F8",
        ea: 0x008AF3F8,
        vals: [614, 614, 614, 614, 614, 614, 614],
    },
    R634LbObs {
        label: "53A280.8AF3FC",
        ea: 0x008AF3FC,
        vals: [239, 239, 239, 239, 239, 239, 239],
    },
    R634LbObs {
        label: "53A280.8AF400",
        ea: 0x008AF400,
        vals: [339, 339, 339, 339, 339, 339, 339],
    },
    R634LbObs {
        label: "53A280.8AF404",
        ea: 0x008AF404,
        vals: [120, 120, 120, 120, 120, 120, 120],
    },
    R634LbObs {
        label: "53A280.8AF408",
        ea: 0x008AF408,
        vals: [275, 275, 275, 275, 275, 275, 275],
    },
    R634LbObs {
        label: "53A280.8AF40C",
        ea: 0x008AF40C,
        vals: [102, 102, 102, 102, 102, 102, 102],
    },
    R634LbObs {
        label: "53A280.8AF410",
        ea: 0x008AF410,
        vals: [614, 614, 614, 614, 614, 614, 614],
    },
    R634LbObs {
        label: "53A280.8AF414",
        ea: 0x008AF414,
        vals: [116, 116, 116, 116, 116, 116, 116],
    },
    R634LbObs {
        label: "53A280.8AF418",
        ea: 0x008AF418,
        vals: [339, 339, 339, 339, 339, 339, 339],
    },
    R634LbObs {
        label: "53A280.8AF41C",
        ea: 0x008AF41C,
        vals: [14, 14, 14, 14, 14, 14, 14],
    },
    R634LbObs {
        label: "53A280.8AF420",
        ea: 0x008AF420,
        vals: [275, 275, 275, 275, 275, 275, 275],
    },
    R634LbObs {
        label: "53A280.8AF424",
        ea: 0x008AF424,
        vals: [123, 123, 123, 123, 123, 123, 123],
    },
    R634LbObs {
        label: "53A280.8AF428",
        ea: 0x008AF428,
        vals: [614, 614, 614, 614, 614, 614, 614],
    },
    R634LbObs {
        label: "53A280.8AF42C",
        ea: 0x008AF42C,
        vals: [137, 137, 137, 137, 137, 137, 137],
    },
    R634LbObs {
        label: "53A280.8AF430",
        ea: 0x008AF430,
        vals: [339, 339, 339, 339, 339, 339, 339],
    },
    R634LbObs {
        label: "53A280.8AF434",
        ea: 0x008AF434,
        vals: [14, 14, 14, 14, 14, 14, 14],
    },
    R634LbObs {
        label: "53A280.8AF4E0",
        ea: 0x008AF4E0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "53A280.8AF548",
        ea: 0x008AF548,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "53A280.8AF54C",
        ea: 0x008AF54C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "53A280.8AF550",
        ea: 0x008AF550,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "43EE70.592AA6",
        ea: 0x00592AA6,
        vals: [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608],
    },
    R634LbObs {
        label: "43EE70.592AAA",
        ea: 0x00592AAA,
        vals: [1028443341, 1028443341, 1028443341, 1028443341, 1028443341, 1028443341, 1028443341],
    },
    R634LbObs {
        label: "43EE70.65A9D4",
        ea: 0x0065A9D4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "43EE70.65A9D8",
        ea: 0x0065A9D8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "43EE70.661968",
        ea: 0x00661968,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "468BD0.684A44",
        ea: 0x00684A44,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "468BD0.684A48",
        ea: 0x00684A48,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "468BD0.684A4C",
        ea: 0x00684A4C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "468BD0.684A50",
        ea: 0x00684A50,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "468BD0.684A54",
        ea: 0x00684A54,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "468BD0.726BF8",
        ea: 0x00726BF8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "428C40.5922DD",
        ea: 0x005922DD,
        vals: [1199570944, 1199570944, 1199570944, 1199570944, 1199570944, 1199570944, 1199570944],
    },
    R634LbObs {
        label: "428C40.5AE5E0",
        ea: 0x005AE5E0,
        vals: [6692268, 6692268, 6692268, 6692268, 6692268, 6090628, 6692268],
    },
    R634LbObs {
        label: "428C40.5CEE58",
        ea: 0x005CEE58,
        vals: [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248],
    },
    R634LbObs {
        label: "428C40.5CEF98",
        ea: 0x005CEF98,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "428C40.7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "428C40.853B5C",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R634LbObs {
        label: "428C40.853B64",
        ea: 0x00853B64,
        vals: [512, 512, 512, 512, 512, 0, 512],
    },
    R634LbObs {
        label: "419D10.5CCE6C",
        ea: 0x005CCE6C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "419D10.5CCEA4",
        ea: 0x005CCEA4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "419D10.5CCEA8",
        ea: 0x005CCEA8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "419D10.5CCEAC",
        ea: 0x005CCEAC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "419D10.64F1A4",
        ea: 0x0064F1A4,
        vals: [96694316, 53112876, 53833772, 53243948, 53112876, 0, 52588588],
    },
    R634LbObs {
        label: "419D10.65A9D0",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R634LbObs {
        label: "419D10.7C4CE4",
        ea: 0x007C4CE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "419D10.7C4CF0",
        ea: 0x007C4CF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "579560.5AB40C",
        ea: 0x005AB40C,
        vals: [964689920, 964689920, 964689920, 964689920, 964689920, 964689920, 964689920],
    },
    R634LbObs {
        label: "579560.5AB414",
        ea: 0x005AB414,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R634LbObs {
        label: "579560.9E6D70",
        ea: 0x009E6D70,
        vals: [22050, 22050, 22050, 22050, 22050, 22050, 22050],
    },
    R634LbObs {
        label: "579560.9E6DA4",
        ea: 0x009E6DA4,
        vals: [468660424, 467808456, 467808456, 467873992, 467742920, 470495432, 421933256],
    },
    R634LbObs {
        label: "579560.9E6DC0",
        ea: 0x009E6DC0,
        vals: [34625058, 34625058, 17847842, 34625058, 34625058, 34647108, 34625058],
    },
];

pub fn r634lb_obs(label: &str) -> [u32; 7] {
    for o in &R634LB_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown r634lb observation label: {label}");
}


// ---------------------------------------------------------------------------
// Numeric models distilled from the Hex-Rays bodies. Each helper mirrors one
// branch or arithmetic rule whose constants are listed in the `semantic` field
// of `R634LB_FUNCS` and whose runtime values are in `R634LB_OBS`.
// ---------------------------------------------------------------------------

/// sub_541920: frame timer wrap (33 when 505380() is set, else 29).
pub fn r634lb_541920_timer(next: u32, flag: bool) -> u32 {
    let limit = if flag { 33 } else { 29 };
    if next >= limit {
        0
    } else {
        next
    }
}

/// sub_541920: 8B0F88/8B0F84 = 125 for modes 5 and 8, otherwise 255.
pub fn r634lb_541920_fade(mode: u32) -> u32 {
    if mode == 5 || mode == 8 {
        125
    } else {
        255
    }
}

/// sub_541920: mad index reset when 7C4CE4 exceeds 17.
pub fn r634lb_541920_mad_index(idx: u32) -> u32 {
    if idx > 17 {
        0
    } else {
        idx
    }
}

/// sub_541920: word47 == 0 becomes 1; only 5 sets 8B1B94 = 1.
pub fn r634lb_541920_word47(word: u16) -> (u16, bool) {
    if word == 0 {
        (1, false)
    } else {
        (word, word == 5)
    }
}

/// sub_43E7D0: class 1/2/3 take the dedicated tilt paths, everything else 43E310.
pub fn r634lb_43e7d0_needs_tilt(kind: u32) -> bool {
    !matches!(kind, 1 | 2 | 3)
}

/// sub_43E7D0 / sub_43EE70: tilt vector per class (x, y, z).
pub fn r634lb_43e7d0_tilt(kind: u32, x: f32, y: f32, z: f32) -> (f32, f32, f32) {
    match kind {
        1 => (x, y, -z),
        3 => (z, y, 0.0),
        2 => (-y, y, 0.0),
        _ => (x, y, z),
    }
}

/// sub_43E7D0 / sub_43EE70: skip when body + 128 is below 0.707f (1060437492).
pub fn r634lb_43e7d0_skip(body128: i32) -> bool {
    body128 < 1_060_437_492
}

/// sub_43E7D0: row-vector times the 3x3 at body+52 (9 floats, row-major).
pub fn r634lb_43e7d0_rotate(m: &[f32; 9], v: [f32; 3]) -> [f32; 3] {
    let mut o = [0.0f32; 3];
    for i in 0..3 {
        o[i] = v[0] * m[i] + v[1] * m[3 + i] + v[2] * m[6 + i];
    }
    o
}

/// sub_40C5F0: state 1 -> 5 when 401770 succeeds, and the deadline is now+320.
pub fn r634lb_40c5f0_state1(ready: bool) -> u32 {
    if ready {
        5
    } else {
        1
    }
}

pub fn r634lb_40c5f0_deadline(now: u32) -> u32 {
    now.wrapping_add(320)
}

/// sub_40C5F0: state 2 -> 3 only when the 1460 body exists.
pub fn r634lb_40c5f0_state2(body: bool) -> u32 {
    if body {
        3
    } else {
        2
    }
}

/// sub_40C5F0: state 3 -> 4 via 40C310, -> 2 via 40C570, otherwise stays 3.
pub fn r634lb_40c5f0_state3(via_4: bool, via_2: bool) -> u32 {
    if via_4 {
        4
    } else if via_2 {
        2
    } else {
        3
    }
}

/// sub_40C5F0: state 5 -> 6 gate (0.9f = 1063675494, 3.0 = dbl_5914D0).
pub fn r634lb_40c5f0_state5(
    flag420_zero: bool,
    f128: f32,
    f2084: f32,
    timer: u32,
    deadline: u32,
) -> u32 {
    if flag420_zero && f128 > 0.899_999_98 && (f2084 < 3.0 || timer > deadline) {
        6
    } else {
        5
    }
}

/// sub_40C5F0: default state goes to 2 with 504 & 0x20, else 1.
pub fn r634lb_40c5f0_default(flag504: u8) -> u32 {
    if flag504 & 0x20 != 0 {
        2
    } else {
        1
    }
}

/// sub_446AE0: rotate (a4,a5,a6) against the direction rows at a7..a15.
pub fn r634lb_446ae0_rotate(a4: f32, a5: f32, a6: f32, r: &[f32; 9]) -> [f32; 3] {
    [
        a4 * r[0] + a5 * r[3] + a6 * r[6],
        a4 * r[1] + a5 * r[4] + a6 * r[7],
        a4 * r[2] + a5 * r[5] + a6 * r[8],
    ]
}

/// sub_446AE0: 1/z, or 65535 for a zero z.
pub fn r634lb_446ae0_inv(z: f32) -> f32 {
    if z.abs() != 0.0 {
        1.0 / z
    } else {
        65535.0
    }
}

/// sub_446AE0: a zero inverse is replaced by 1/65535.
pub fn r634lb_446ae0_nonzero(inv: f32) -> f32 {
    if inv.abs() == 0.0 {
        0.000_015_259_022
    } else {
        inv
    }
}

/// sub_446AE0: clamp `cur` into [lo, hi] but force lo below lo.
pub fn r634lb_446ae0_clamp(cur: f32, lo: f32, hi: f32) -> f32 {
    if cur >= lo {
        cur.min(hi)
    } else {
        lo
    }
}

/// sub_446AE0: dt = 9E6D54 * 0.25 and damping dt * 0.005.
pub fn r634lb_446ae0_dt(ticks: u32) -> f32 {
    ticks as f32 * 0.25
}

pub fn r634lb_446ae0_damping(ticks: u32) -> f32 {
    r634lb_446ae0_dt(ticks) * 0.005
}

/// sub_4BF6A0: 19712 (down) / 19200 (up) clamp into [0, count-1].
pub fn r634lb_4bf6a0_step(cur: i16, key: u32, count: u16) -> i16 {
    let mut next = if key == 19712 {
        cur + 1
    } else if key == 19200 {
        cur - 1
    } else {
        cur
    };
    if next < 0 {
        next = 0;
    }
    let max = count as i16 - 1;
    if next > max {
        next = max;
    }
    next
}

/// sub_4BF6A0: cursor = (x + 3w/4, y + h/2) from the 4 words at +120..126.
pub fn r634lb_4bf6a0_cursor(x: u32, y: u32, w: u32, h: u32) -> (u32, u32) {
    (x + 3 * w / 4, y + h / 2)
}

/// sub_4C41B0: 7C4D10 = 0/1/2 selects (d14, d18, d1c, d20).
pub fn r634lb_4c41b0_rank(v: u32) -> [u32; 4] {
    match v {
        0 => [0, 2, 0, 1],
        1 => [0, 3, 0, 2],
        _ => [0, 4, 1, 2],
    }
}

/// sub_4C41B0: clamp the row limit to the room left in 8 rows.
pub fn r634lb_4c41b0_extra(count: u32, limit: i32) -> (u32, i32) {
    if limit >= 0 {
        let room = 8u32.saturating_sub(count) as i32;
        if room >= limit {
            (limit as u32, limit)
        } else {
            (room.max(0) as u32, room.max(0))
        }
    } else {
        (0, 0)
    }
}

/// sub_4C41B0: 7C4D44 = d5c + d54 + d4c.
pub fn r634lb_4c41b0_total(d5c: u32, d54: u32, d4c: u32) -> u32 {
    d5c + d54 + d4c
}

/// sub_4C41B0: row count for 7C4BEC 0 / 1 / 2..4.
pub fn r634lb_4c41b0_rows(mode: u32, dyn_rows: u32) -> u32 {
    match mode {
        0 => 1,
        1 => 2,
        2..=4 => dyn_rows,
        _ => 0,
    }
}

/// sub_550390: negative mode = 640x480x16, else clamp mode to count.
pub fn r634lb_550390_select(mode: i32, count: u32) -> Option<u32> {
    if mode < 0 {
        None
    } else if mode as u32 >= count {
        Some(0)
    } else {
        Some(mode as u32)
    }
}

/// sub_550390: fit into the client size, centring when smaller.
pub fn r634lb_550390_fit(req: u32, sys: u32) -> (u32, Option<u32>) {
    if req < sys {
        (req, Some((sys - req) >> 1))
    } else {
        (sys, None)
    }
}

/// sub_550390: 225 -> -1, other failure sets byte15 |= 0x80, success -> 1.
pub fn r634lb_550390_result(rc: u32, req_bpp: u16, got_bpp: u16) -> i32 {
    if rc != 0 || req_bpp != got_bpp {
        if rc == 225 {
            -1
        } else {
            0
        }
    } else {
        1
    }
}

/// sub_536D50: clip code from the 5 bounds (680F78, 7C, 80, 84, 94).
/// The original compares the raw f32 bit patterns as signed i32 (sign bit = outside).
pub fn r634lb_536d50_flag(y: f32, x: f32, bounds: &[i32; 5]) -> u8 {
    let yi = y.to_bits() as i32;
    let xi = x.to_bits() as i32;
    if yi < 0 || yi >= bounds[4] {
        return 16;
    }
    let mut f = 0u8;
    if yi < bounds[2] {
        f = 8;
    } else if yi > bounds[3] {
        f = 4;
    }
    if xi < bounds[0] {
        f |= 1;
    } else if xi > bounds[1] {
        f |= 2;
    }
    f
}

/// sub_536D50: a8 swaps which variable pair gets (a2, a2+a3).
pub fn r634lb_536d50_swap(a2: i32, a3: i32, swap: bool) -> (i32, i32) {
    if swap {
        (a2 + a3, a2)
    } else {
        (a2, a2 + a3)
    }
}

/// sub_536D50: identity/x/y scale pairs written by the setup tail.
pub fn r634lb_536d50_finish(prev: u32) -> (u32, u32) {
    let one = 1.0f32.to_bits();
    (prev, one)
}

/// sub_4327B0: the fixed chain of section pointers in each 378-dword record.
pub fn r634lb_4327b0_chain(
    base: u32,
    c0: u32,
    c1: u32,
    c2: u32,
    c3: u32,
    c4: u32,
    c5: u32,
) -> [u32; 8] {
    let p1 = base.wrapping_add(12 * c0);
    let p2 = p1.wrapping_add(4 * c0);
    let p3 = p2.wrapping_add(24 * c1);
    let p4 = p3.wrapping_add(20 * c2);
    let p5 = p4.wrapping_add(20 * c3);
    let p6 = p5.wrapping_add(16 * c4);
    let p7 = p6.wrapping_add(16 * c5);
    [base, p1, p2, p3, p4, p5, p6, p7]
}

/// sub_4327B0: 11 sub-arrays, 13 bytes per count, zero count => null entry.
pub fn r634lb_4327b0_sub_offsets(start: u32, counts: &[u32; 11]) -> ([u32; 11], u32) {
    let mut out = [0u32; 11];
    let mut cur = start;
    for j in 0..11 {
        if counts[j] != 0 {
            out[j] = cur;
            cur = cur.wrapping_add(13 * counts[j]);
        }
    }
    (out, cur)
}

/// sub_479170: classic (7C4BEC == 1) list navigation.
pub fn r634lb_479170_classic(
    mut idx: i32,
    key: u32,
    row: i32,
    base_min: i32,
    timer: i32,
) -> (i32, bool) {
    let mut handled = false;
    if row + 273 < timer {
        idx += 19;
    }
    match key {
        19200 if idx >= 19 => {
            idx -= 19;
            handled = true;
        }
        19712 if idx < 19 => {
            idx += 19;
            handled = true;
        }
        20480 => {
            idx += 1;
            if row + 19 > idx {
                if idx < 19 && idx >= base_min {
                    idx = 19;
                }
                handled = true;
            }
        }
        18432 if idx != 0 => {
            idx -= 1;
            if idx < 19 && idx >= base_min {
                idx = base_min - 1;
            }
            handled = true;
        }
        _ => {}
    }
    (idx, handled)
}

/// sub_479170: non-classic navigation only moves inside the first page.
pub fn r634lb_479170_simple(idx: i32, key: u32) -> (i32, bool) {
    match key {
        20480 => (idx + 1, idx + 1 < 19),
        18432 if idx != 0 => (idx - 1, true),
        _ => (idx, false),
    }
}

/// sub_46C310: f8 = scale*(1 - f12) + bias (0.8/0.2 normally, 1.0/0.0 dialog).
pub fn r634lb_46c310_fade(f12: f32, scale: f32, bias: f32) -> f32 {
    bias + scale * (1.0 - f12)
}

/// sub_46C310: one call to 9E800C(1, x) per parameter change.
pub fn r634lb_46c310_change(prev: u32, want: u32) -> Option<u32> {
    if prev != want {
        Some(want)
    } else {
        None
    }
}

/// sub_5273C0: divide by f32::from_bits(a5) unless it is zero (then 1/65535).
pub fn r634lb_5273c0_denom(bits: u32) -> f32 {
    if bits & 0x7fff_ffff != 0 {
        f32::from_bits(bits)
    } else {
        0.000_015_259_022
    }
}

/// sub_5273C0: the four UV corners (u,v) of the billboard, clockwise.
pub fn r634lb_5273c0_corners(cx: f32, cy: f32, r: f32) -> [f32; 8] {
    [
        cx - r,
        cy + r,
        cx + r,
        cy + r,
        cx + r,
        cy - r,
        cx - r,
        cy - r,
    ]
}

/// sub_5273C0: collision box test against an occupied slot.
pub fn r634lb_5273c0_hit(cx: f32, cy: f32, ox: f32, oy: f32, radius: f32) -> bool {
    (cx - ox).abs() < radius && (cy - oy).abs() < radius
}

/// sub_5273C0: radius decays by t * radius * 59EEED.
pub fn r634lb_5273c0_decay(radius: f32, t: f32, k: f32) -> f32 {
    radius - t * (radius * k)
}

/// sub_5273C0: lifetime gate — zero radius always spawns, otherwise t <= radius.
pub fn r634lb_5273c0_allowed(radius: f32, t: f32) -> bool {
    radius.to_bits() & 0x7fff_ffff == 0 || t <= radius
}

/// sub_4C4B30: the 17-entry seed 7C4C3A[i+1] = i.
pub fn r634lb_4c4b30_seed() -> [u16; 17] {
    core::array::from_fn(|i| i as u16)
}

/// sub_4C4B30: row 0/1/2 rank triple (d14, d1c, d20).
pub fn r634lb_4c4b30_rank(row: u32) -> [u32; 3] {
    match row {
        0 => [1, 0, 1],
        1 => [1, 0, 2],
        _ => [1, 1, 2],
    }
}

/// sub_4C4B30: page size 4 for 7C4BEC <= 1, else 2.
pub fn r634lb_4c4b30_limit(mode: u32) -> u32 {
    if mode <= 1 {
        4
    } else {
        2
    }
}

/// sub_4C4B30: 42 dwords per row, 7 per entry.
pub fn r634lb_4c4b30_slot(row: u32, col: u32) -> u32 {
    42 * row + 7 * col
}

/// sub_4C4B30: row count 0 -> 1, 1 -> 2, 2..4 -> 826566>>16.
pub fn r634lb_4c4b30_rows(mode: u32, dyn_rows: u32) -> u32 {
    match mode {
        0 => 1,
        1 => 2,
        2..=4 => dyn_rows,
        _ => 0,
    }
}

/// sub_56A450: ctype digit value of an ASCII character.
pub fn r634lb_56a450_digit(c: u32) -> Option<u32> {
    match c {
        48..=57 => Some(c - 48),
        65..=70 => Some(c - 55),
        97..=102 => Some(c - 87),
        _ => None,
    }
}

/// sub_56A450: leading 0 -> base 8, 0x/0X -> 16, otherwise 10.
pub fn r634lb_56a450_base(saw_zero: bool, saw_x: bool) -> u32 {
    if saw_x {
        16
    } else if saw_zero {
        8
    } else {
        10
    }
}

/// sub_56A450: accumulate digits in `base`.
pub fn r634lb_56a450_accumulate(base: u32, digits: &[u32]) -> i64 {
    digits
        .iter()
        .fold(0i64, |acc, &d| acc * base as i64 + d as i64)
}

/// sub_56A450: 64-bit negate when 0x40 is set, else 32-bit negate.
pub fn r634lb_56a450_finish(mag: i64, neg: bool, wide: bool) -> i64 {
    if wide {
        if neg {
            mag.wrapping_neg()
        } else {
            mag
        }
    } else {
        let v = mag as i32;
        (if neg { v.wrapping_neg() } else { v }) as i64
    }
}

/// sub_45FFA0: early-out gate.
pub fn r634lb_45ffa0_gate(word: u16, dword: u32) -> bool {
    word != 0 || dword == 0
}

/// sub_45FFA0: the four fixed rect fields 281/416/151/490.
pub fn r634lb_45ffa0_rect() -> [u32; 4] {
    [281, 416, 151, 490]
}

/// sub_45FFA0: (6817EC, clear word_681714).
pub fn r634lb_45ffa0_status(
    probe_zero: bool,
    block: bool,
    word: u16,
    dword: u32,
) -> (u32, bool) {
    if probe_zero || block {
        (0, false)
    } else if word == 0 && dword != 0 {
        (1, false)
    } else {
        (0, true)
    }
}

/// sub_423D30: siren audio position window 652..=945.
pub fn r634lb_423d30_siren(pos: i32) -> bool {
    (652..=945).contains(&pos)
}

/// sub_423D30: engine window (20..=400) or (1400..=1480).
pub fn r634lb_423d30_range(pos: i32) -> bool {
    (20..=400).contains(&pos) || (1400..=1480).contains(&pos)
}

pub fn r634lb_423d30_siren_tick(pos: i32, t: u32) -> bool {
    r634lb_423d30_siren(pos) && t % 4000 > 3990
}

pub fn r634lb_423d30_env_tick(pos: i32, t: u32) -> bool {
    r634lb_423d30_range(pos) && t % 5000 > 4975
}

pub fn r634lb_423d30_respawn(t: u32) -> bool {
    t % 8000 > 7980
}

pub fn r634lb_423d30_count(rand: u32) -> u16 {
    (rand as u16 & 0xF) + 16
}

pub fn r634lb_423d30_slots(rand: u32) -> u32 {
    rand % 3 + 3
}

pub fn r634lb_423d30_tone(rand: u32) -> u32 {
    rand % 45 + 80
}

pub fn r634lb_423d30_classic_limit(a3: bool) -> u32 {
    if a3 {
        49152
    } else {
        0x3FFF
    }
}

/// sub_497500: should the v21 entry be chosen for (v25, v27)?
pub fn r634lb_497500_proceed(v15: i32, v18: i32, v19: i32, v31: i32) -> bool {
    if v19 != 0 {
        v31 < 3
    } else {
        v15 != 0 && (v18 == -1 || v31 < v18) && v31 < 3
    }
}

/// sub_497500: v13[3] - v30 when the gather returned a row.
pub fn r634lb_497500_delta(v30: i32, v13_3: i32) -> Option<i32> {
    if v30 != -1 {
        Some(v13_3 - v30)
    } else {
        None
    }
}

/// sub_497500: "%s:  %d" (two spaces) formatting.
pub fn r634lb_497500_line(name: &str, delta: i32) -> String {
    format!("{name}:  {delta}")
}

/// sub_497500: 72AF2C = ptr + strlen + 1.
pub fn r634lb_497500_next_ptr(start: usize, text: &str) -> usize {
    start + text.len() + 1
}

/// sub_51F3D0: y = base + i * step.
pub fn r634lb_51f3d0_row_y(base: i32, i: i32, step: i32) -> i32 {
    base + i * step
}

/// sub_51F3D0: focus colour 0xFFAAAAAA, flagged 0xFFFFFF00, else -1.
pub fn r634lb_51f3d0_color(focused: bool, flagged: bool) -> i32 {
    if focused {
        -5_592_406
    } else if flagged {
        -256
    } else {
        -1
    }
}

/// sub_51F3D0: extra-line advance is 2 * step.
pub fn r634lb_51f3d0_tail_y(y: i32, step: i32) -> i32 {
    y + 2 * step
}

/// sub_53A280: x/y/x2/y2 of row i (275, 14i+123, 614, y+14).
pub fn r634lb_53a280_row(i: u32) -> [u32; 4] {
    let y = 14 * i + 123;
    [275, y, 614, y + 14]
}

/// sub_53A280: w/h pair derived from the four edges.
pub fn r634lb_53a280_wh(i: u32) -> (u32, u32) {
    let y = 14 * i + 123;
    (614 - 275, (y + 14) - y)
}

/// sub_53A280: per-table entry count, 6/2/6.
pub fn r634lb_53a280_counts() -> [u32; 3] {
    [6, 2, 6]
}

/// sub_43EE70: 65A9D8[2*class] > 32 forces the (0,1,-3.25) tilt.
pub fn r634lb_43ee70_force(class_count: u32) -> bool {
    class_count > 32
}

/// sub_43EE70: sqrt(f434^2 + f43C^2) * 0.05, clamped to 6.0.
pub fn r634lb_43ee70_speed(f434: f32, f43c: f32) -> f32 {
    ((f434 * f434 + f43c * f43c).sqrt() * 0.05).min(6.0)
}

/// sub_43EE70: v59 += 0.5*f94, v60 -= 0.5*f98.
pub fn r634lb_43ee70_tilt(v59: f32, v60: f32, f94: f32, f98: f32) -> (f32, f32) {
    (v59 + 0.5 * f94, v60 - 0.5 * f98)
}

/// sub_468BD0: editable text width 31 on row 1, else 7.
pub fn r634lb_468bd0_max_len(row: i32) -> usize {
    if row == 1 {
        31
    } else {
        7
    }
}

/// sub_468BD0: append accepted character when gate is open and there is room.
pub fn r634lb_468bd0_accept(row: i32, len: usize, gate: bool) -> Option<usize> {
    if gate && len < r634lb_468bd0_max_len(row) {
        Some(len + 1)
    } else {
        None
    }
}

/// sub_468BD0: type 6 enter result (1 with word57, else 3).
pub fn r634lb_468bd0_kind(kind: u32, word57: u16) -> u32 {
    if kind == 6 {
        if word57 != 0 {
            1
        } else {
            3
        }
    } else {
        0
    }
}

/// sub_428C40: classic draw mode (limit, offset).
pub fn r634lb_428c40_mode(classic: bool, a1: i32) -> (u32, i32) {
    if classic {
        if a1 != 0 {
            (49152, 6)
        } else {
            (0x3FFF, 4)
        }
    } else {
        (0, 4)
    }
}

/// sub_428C40: sheet index (a2[3] + 22/24/6/4).
pub fn r634lb_428c40_sheet(classic: bool, a1: i32, slot: i32) -> i32 {
    if classic {
        if a1 != 0 {
            slot + 24
        } else {
            slot + 22
        }
    } else {
        slot + 22
    }
}

/// sub_428C40: (int)(v7 * 65536.0f) scale argument.
pub fn r634lb_428c40_scale(v7: f32) -> i32 {
    (v7 * 65536.0) as i32
}

/// sub_428C40: 428640 extra-call gate.
pub fn r634lb_428c40_gate(flag504: u8, timer64: u32, timer5c: u32, slot: i32, a1: i32) -> bool {
    flag504 & 0x10 == 0 && timer64 > timer5c && slot < 3 && a1 == 0
}

/// sub_419D10: wrap pos+delta into [0, window).
pub fn r634lb_419d10_wrap(pos: i32, delta: i32, window: i32) -> i32 {
    (pos + delta).rem_euclid(window)
}

/// sub_419D10: +i or -i scanning direction.
pub fn r634lb_419d10_delta(reverse: bool, i: i32) -> i32 {
    if reverse {
        i
    } else {
        -i
    }
}

/// sub_419D10: 7C4CF0 != ((1449 & 2) == 0).
pub fn r634lb_419d10_reverse(sel: i32, flag1449: u8) -> bool {
    sel != i32::from(flag1449 & 2 == 0)
}

/// sub_419D10: missing-symbol penalty 200 for j==0, else 65.
pub fn r634lb_419d10_penalty(j: usize) -> i32 {
    if j == 0 {
        200
    } else {
        65
    }
}

/// sub_419D10: 5CCE6C signal per missing symbol index.
pub fn r634lb_419d10_signal(j: usize) -> i32 {
    match j {
        0 => 1,
        2 => -1,
        _ => 0,
    }
}

/// sub_419D10: inclusive [lo, hi] position window.
pub fn r634lb_419d10_range(pos: i32, lo: i32, hi: i32) -> bool {
    (lo..=hi).contains(&pos)
}

/// sub_579560: tag -> field name (5799D0 reader).
pub fn r634lb_579560_tag(tag: u16) -> Option<&'static str> {
    Some(match tag {
        138 => "path",
        147 => "second",
        133 => "v33",
        129 => "bits",
        130 => "channels",
        132 => "rate",
        131 => "v32",
        134 => "v9",
        135 => "v10",
        145 => "v11",
        146 => "mode",
        254 => "end",
        _ => return None,
    })
}

/// sub_579560: (bits, channels) -> DirectSound format code.
pub fn r634lb_579560_fmt(bits: u32, channels: u32) -> Option<u32> {
    match (bits, channels) {
        (16, 1) => Some(4),
        (16, 2) => Some(8),
        (8, 1) => Some(1),
        (8, 2) => Some(2),
        _ => None,
    }
}

/// sub_579560: v19 = a5 * (1/4096) * rate.
pub fn r634lb_579560_bytes(a5: u32, rate: u32) -> i64 {
    (a5 as f64 * 0.000_244_140_625 * rate as f64) as i64
}

/// sub_579560: v14 = clamp((9E6D70 >> 16) + v11, 0, 100).
pub fn r634lb_579560_percent(v11: i32, word: u32) -> i32 {
    ((word >> 16) as i32 + v11).clamp(0, 100)
}

/// sub_579560: v15 = a5/4096 * rate / 22050 * 65536.
pub fn r634lb_579560_length(a5: u32, rate: u32, word: u32) -> f64 {
    a5 as f64 * 0.000_244_140_625 * rate as f64 / (word as u16) as f64 * 65536.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r634lb_obs(label)
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    #[test]
    fn r634lb_obs_table_well_formed() {
        assert_eq!(R634LB_DUMPS.len(), 7);
        assert_eq!(R634LB_FUNCS.len(), 24);
        assert_eq!(R634LB_OBS.len(), 300);
        let mut labels = std::collections::BTreeSet::new();
        for o in &R634LB_OBS {
            assert!(labels.insert(o.label), "duplicate {}", o.label);
            assert!(o.label.len() >= 10);
        }
        let mut names = std::collections::BTreeSet::new();
        let mut sizes = 0u32;
        for f in &R634LB_FUNCS {
            assert!(names.insert(f.name), "duplicate function {}", f.name);
            assert_eq!(f.sha256.len(), 64);
            assert!(f.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert_ne!(f.fnv64, 0);
            assert!(!f.semantic.is_empty());
            assert!(f.test.starts_with("r634lb_"));
            sizes += f.size as u32;
            let prefix = &f.name[4..];
            if f.name != "sub_56A450" {
                assert!(
                    R634LB_OBS.iter().any(|o| o.label.starts_with(prefix)),
                    "no observation for {}",
                    f.name
                );
            }
        }
        assert_eq!(sizes, 25_227);
        let pins = [
            ("sub_541920", "9d2891b574d5", 0x108D_EFDA_9048_5087),
            ("sub_43E7D0", "683872ff10f4", 0x5373_9507_9CD7_1027),
            ("sub_40C5F0", "79f4e8793d2a", 0x8A28_7699_1345_BDB6),
            ("sub_446AE0", "324a76ac1e12", 0xA192_8CFF_FB66_0FFB),
            ("sub_4BF6A0", "019482498b08", 0x727E_2E2A_EC65_1ABC),
            ("sub_4C41B0", "3f15d93e7bb2", 0x0ADD_022B_8430_DD6D),
            ("sub_550390", "2cf119e456b0", 0x1B92_6ABF_C32A_A9EF),
            ("sub_536D50", "72d1be677deb", 0x95E6_FEB2_DD09_9B17),
            ("sub_4327B0", "385a628a444a", 0x5834_B439_DC12_8F9C),
            ("sub_479170", "a3dff8ec9a49", 0x993F_7B79_7515_8B34),
            ("sub_46C310", "0179ecbb702c", 0x0940_8D8E_FC4F_732A),
            ("sub_5273C0", "6c8e933768a0", 0xCACB_A8DD_2FF2_4D9E),
            ("sub_4C4B30", "c81eea9a6661", 0x02AB_F2BD_B447_85D2),
            ("sub_56A450", "d12b9089290f", 0x6E93_D689_B67B_4A6A),
            ("sub_45FFA0", "34c8b37119dd", 0x939B_89DE_5A6D_4163),
            ("sub_423D30", "e2471544bcc6", 0xA474_26A7_5665_430D),
            ("sub_497500", "156f1b347433", 0xB739_8667_D9EC_4D28),
            ("sub_51F3D0", "926b102846e7", 0xD6A6_4754_C730_D0DE),
            ("sub_53A280", "ca4f4b37790c", 0xD387_43FE_E38D_8702),
            ("sub_43EE70", "86d8ef6257b2", 0x523F_99DC_7370_B18D),
            ("sub_468BD0", "b37546da9b1e", 0xB26E_88CA_71C7_A414),
            ("sub_428C40", "50e09ac897bb", 0x40F8_7A5A_C9C1_F375),
            ("sub_419D10", "258d2cce1919", 0x6C7B_9A48_D4D3_34C9),
            ("sub_579560", "0f3abed2d5ab", 0xAD37_2ADD_069E_EB85),
        ];
        for (name, sha, fnv) in pins {
            let f = R634LB_FUNCS.iter().find(|f| f.name == name).unwrap();
            assert_eq!(&f.sha256[..12], sha, "{name} sha256");
            assert_eq!(f.fnv64, fnv, "{name} fnv64");
        }
    }

    #[test]
    fn r634lb_541920_scene() {
        assert_eq!(obs("541920.5C37F0")[0], 1);
        assert_eq!(r634lb_541920_fade(obs("541920.5C37F0")[0]), 255);
        assert_eq!(obs("541920.8B0F84"), [255; 7]);
        assert_eq!(obs("541920.8B0F88"), [255; 7]);
        assert_eq!(r634lb_541920_fade(5), 125);
        assert_eq!(r634lb_541920_fade(8), 125);
        assert_eq!(r634lb_541920_fade(3), 255);
        assert_eq!(g_u32("541920.8B0F8C"), 4);
        assert_eq!(g_u32("541920.8B0F98"), 1);
        assert_eq!(g_u32("541920.8B0F7C"), 1);
        assert_eq!(r634lb_541920_timer(32, true), 32);
        assert_eq!(r634lb_541920_timer(33, true), 0);
        assert_eq!(r634lb_541920_timer(28, false), 28);
        assert_eq!(r634lb_541920_timer(29, false), 0);
        assert_eq!(r634lb_541920_timer(obs("541920.5C3758")[0] + 1, false), 2);
        assert_eq!(r634lb_541920_mad_index(17), 17);
        assert_eq!(r634lb_541920_mad_index(18), 0);
        assert_eq!(r634lb_541920_word47(0), (1, false));
        assert_eq!(r634lb_541920_word47(5), (5, true));
        assert_eq!(r634lb_541920_word47(3), (3, false));
        assert_eq!(obs("541920.5C37DE")[0] >> 16, 2);
        assert_eq!(obs("541920.8B0F94")[0], 22);
        assert_eq!(obs("541920.8B0F9C")[0], 0);
        assert_eq!(obs("541920.5C3758")[0], 1);
        assert_eq!(obs("541920.8B1B78")[0], 4553);
        assert_eq!(obs("541920.8B1B7C")[0], 4554);
        assert_eq!(obs("541920.8B1B94")[0], 0);
        assert_eq!(obs("541920.5B31D4")[0], 1);
    }

    #[test]
    fn r634lb_43e7d0_basis() {
        assert_eq!(obs("43E7D0.592A8A")[0], 9.0f32.to_bits());
        assert_eq!(obs("43E7D0.592A8E")[0], 0.5f32.to_bits());
        assert_eq!(obs("43E7D0.65A9D4")[0], 0);
        assert_eq!(obs("43E7D0.661968")[0], 0);
        assert!(r634lb_43e7d0_needs_tilt(0));
        assert!(!r634lb_43e7d0_needs_tilt(1));
        assert!(!r634lb_43e7d0_needs_tilt(2));
        assert!(!r634lb_43e7d0_needs_tilt(3));
        assert_eq!(r634lb_43e7d0_tilt(0, 0.1, 0.2, 0.3), (0.1, 0.2, 0.3));
        let t1 = r634lb_43e7d0_tilt(1, 0.1, 0.2, 0.3);
        close(t1.2, -0.3);
        assert_eq!(r634lb_43e7d0_tilt(3, 0.1, 0.2, 0.3), (0.3, 0.2, 0.0));
        assert_eq!(r634lb_43e7d0_tilt(2, 0.1, 0.2, 0.3), (-0.2, 0.2, 0.0));
        assert_eq!(
            r634lb_43e7d0_rotate(&[1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0], [1.0, 1.0, 1.0]),
            [1.0, 2.0, 3.0]
        );
        let m = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(r634lb_43e7d0_rotate(&m, [1.0, 0.0, 0.0]), [0.0, 1.0, 0.0]);
        assert!(r634lb_43e7d0_skip(1_060_437_491));
        assert!(!r634lb_43e7d0_skip(1_060_437_492));
    }

    #[test]
    fn r634lb_40c5f0_states() {
        assert_eq!(r634lb_40c5f0_state1(true), 5);
        assert_eq!(r634lb_40c5f0_state1(false), 1);
        assert_eq!(r634lb_40c5f0_deadline(7), 327);
        assert_eq!(r634lb_40c5f0_deadline(0xFFFF_FFFF), 319);
        assert_eq!(r634lb_40c5f0_state2(true), 3);
        assert_eq!(r634lb_40c5f0_state2(false), 2);
        assert_eq!(r634lb_40c5f0_state3(true, true), 4);
        assert_eq!(r634lb_40c5f0_state3(false, true), 2);
        assert_eq!(r634lb_40c5f0_state3(false, false), 3);
        assert_eq!(r634lb_40c5f0_state5(true, 0.91, 2.0, 100, 200), 6);
        assert_eq!(r634lb_40c5f0_state5(true, 0.9, 2.0, 100, 200), 5);
        assert_eq!(r634lb_40c5f0_state5(true, 0.95, 3.5, 100, 200), 5);
        assert_eq!(r634lb_40c5f0_state5(true, 0.95, 3.5, 201, 200), 6);
        assert_eq!(r634lb_40c5f0_state5(false, 0.95, 2.0, 201, 200), 5);
        assert_eq!(r634lb_40c5f0_default(0x20), 2);
        assert_eq!(r634lb_40c5f0_default(0xDF), 1);
        assert_eq!(obs("40C5F0.5914C8")[0], 3_435_973_837);
        assert_eq!(obs("40C5F0.5914D0")[0], 0);
        assert_eq!(obs("40C5F0.853B5C")[0], 559);
    }

    #[test]
    fn r634lb_446ae0_shake() {
        assert_eq!(obs("446AE0.59305D")[0], 0.25f32.to_bits());
        assert_eq!(obs("446AE0.593061")[0], (-2.0f32).to_bits());
        assert_eq!(obs("446AE0.59306D")[0], 1_202_590_843);
        assert_eq!(obs("446AE0.593065")[0], (1.0f32 / 9.0).to_bits());
        assert_eq!(obs("446AE0.593075")[0], (-1.0f32 / 9.0).to_bits());
        assert_eq!(obs("446AE0.593079")[0], 0.05f32.to_bits());
        assert_eq!(obs("446AE0.59307D")[0], (-0.05f32).to_bits());
        let ticks = obs("446AE0.9E6D54")[0];
        assert_eq!(ticks, 4066);
        assert_eq!(r634lb_446ae0_dt(ticks), 1016.5);
        close(r634lb_446ae0_damping(ticks), 1016.5 * 0.005);
        assert_eq!(r634lb_446ae0_inv(0.0), 65535.0);
        assert_eq!(r634lb_446ae0_inv(2.0), 0.5);
        assert_eq!(r634lb_446ae0_nonzero(0.0), 0.000_015_259_022);
        assert_eq!(r634lb_446ae0_nonzero(2.0), 2.0);
        assert_eq!(r634lb_446ae0_clamp(0.5, -0.05, 0.05), 0.05);
        assert_eq!(r634lb_446ae0_clamp(-0.2, -0.05, 0.05), -0.05);
        assert_eq!(r634lb_446ae0_clamp(0.01, -0.05, 0.05), 0.01);
        let r = [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0];
        assert_eq!(
            r634lb_446ae0_rotate(1.0, 2.0, 3.0, &r),
            [1.0, 4.0, 9.0]
        );
        assert_eq!(obs("446AE0.680F98")[0], 1920.0f32.to_bits());
        assert_eq!(obs("446AE0.680F9C")[0], 1020.0f32.to_bits());
        assert_eq!(obs("446AE0.821B30")[0], 365);
        assert_eq!(obs("446AE0.821B34")[0], 460);
        assert_eq!(obs("446AE0.6711D8")[0], 0);
        assert_eq!(obs("446AE0.6760FC")[0], 0);
        assert_eq!(obs("446AE0.676100")[0], 0);
        assert_eq!(obs("446AE0.5B0950")[0], 1_152_703_086);
        assert_eq!(obs("446AE0.5B0954")[0], 3_300_186_734);
        assert_eq!(obs("446AE0.9E6D54")[1], 3960);
    }

    #[test]
    fn r634lb_4bf6a0_list() {
        assert_eq!(obs("4BF6A0.821B30")[0], 365);
        assert_eq!(obs("4BF6A0.821B34")[0], 460);
        assert_eq!(r634lb_4bf6a0_step(5, 19712, 10), 6);
        assert_eq!(r634lb_4bf6a0_step(9, 19712, 10), 9);
        assert_eq!(r634lb_4bf6a0_step(0, 19200, 10), 0);
        assert_eq!(r634lb_4bf6a0_step(3, 19200, 10), 2);
        assert_eq!(r634lb_4bf6a0_step(3, 13, 10), 3);
        assert_eq!(r634lb_4bf6a0_step(-1, 19712, 1), 0);
        assert_eq!(r634lb_4bf6a0_cursor(100, 50, 40, 20), (130, 60));
        assert_eq!(r634lb_4bf6a0_cursor(0, 0, 0, 0), (0, 0));
        assert_eq!(
            r634lb_4bf6a0_cursor(365, 460, 100, 24),
            (365 + 75, 460 + 12)
        );
    }

    #[test]
    fn r634lb_4c41b0_lobby() {
        assert_eq!(obs("4C41B0.7C4D10")[0], 1);
        assert_eq!(r634lb_4c41b0_rank(0), [0, 2, 0, 1]);
        assert_eq!(r634lb_4c41b0_rank(1), [0, 3, 0, 2]);
        assert_eq!(r634lb_4c41b0_rank(2), [0, 4, 1, 2]);
        assert_eq!(
            r634lb_4c41b0_rank(obs("4C41B0.7C4D10")[0]),
            [
                obs("4C41B0.7C4D14")[0],
                obs("4C41B0.7C4D18")[0],
                obs("4C41B0.7C4D1C")[0],
                obs("4C41B0.7C4D20")[0]
            ]
        );
        assert_eq!(obs("4C41B0.7C4D00")[0], 7);
        assert_eq!(obs("4C41B0.7C4D44")[0], 8);
        assert_eq!(obs("4C41B0.7C4D48")[0], 1);
        assert_eq!(obs("4C41B0.7C4D4C")[0], 1);
        assert_eq!(obs("4C41B0.7C4D54")[0], 7);
        let (extra, limit) = r634lb_4c41b0_extra(1, 7);
        assert_eq!((extra, limit), (7, 7));
        assert_eq!(r634lb_4c41b0_total(0, extra, 1), 8);
        assert_eq!(obs("4C41B0.7C4D44")[0], 8);
        assert_eq!(r634lb_4c41b0_extra(1, -1), (0, 0));
        assert_eq!(r634lb_4c41b0_extra(8, 5), (0, 0));
        assert_eq!(r634lb_4c41b0_extra(3, 2), (2, 2));
        assert_eq!(r634lb_4c41b0_rows(0, 1), 1);
        assert_eq!(r634lb_4c41b0_rows(1, 1), 2);
        assert_eq!(r634lb_4c41b0_rows(4, 3), 3);
        assert_eq!(obs("4C41B0.826566")[0] >> 16, 1);
        assert_eq!(r634lb_4c41b0_rows(2, obs("4C41B0.826566")[0] >> 16), 1);
        assert_eq!(obs("4C41B0.5BA268")[0], 1.0f32.to_bits());
        assert_eq!(obs("4C41B0.7C4D30")[0], 0);
        assert_eq!(obs("4C41B0.7C4D34")[0], 0);
        assert_eq!(obs("4C41B0.7C4D5C")[0], 0);
        assert_eq!(obs("4C41B0.7C4D60")[0], 0);
    }

    #[test]
    fn r634lb_550390_display() {
        assert_eq!(obs("550390.5C3930")[0], 16);
        assert_eq!(obs("550390.9ED650")[0], 0);
        assert_eq!(r634lb_550390_select(-1, 12), None);
        assert_eq!(r634lb_550390_select(0, 12), Some(0));
        assert_eq!(r634lb_550390_select(11, 12), Some(11));
        assert_eq!(r634lb_550390_select(12, 12), Some(0));
        assert_eq!(r634lb_550390_fit(640, 1280), (640, Some(320)));
        assert_eq!(r634lb_550390_fit(1920, 1280), (1280, None));
        assert_eq!(r634lb_550390_fit(640, 640), (640, None));
        assert_eq!(r634lb_550390_result(0, 16, 16), 1);
        assert_eq!(r634lb_550390_result(225, 16, 16), -1);
        assert_eq!(r634lb_550390_result(225, 16, 8), -1);
        assert_eq!(r634lb_550390_result(5, 16, 16), 0);
        assert_eq!(r634lb_550390_result(0, 16, 8), 0);
    }

    #[test]
    fn r634lb_536d50_clip() {
        let b = [
            obs("536D50.680F78")[0] as i32,
            obs("536D50.680F7C")[0] as i32,
            obs("536D50.680F80")[0] as i32,
            obs("536D50.680F84")[0] as i32,
            obs("536D50.680F94")[0] as i32,
        ];
        assert_eq!(b[0], 0);
        assert_eq!(f32::from_bits(b[1] as u32), 3840.0);
        assert_eq!(f32::from_bits(b[2] as u32), 120.0);
        assert_eq!(f32::from_bits(b[3] as u32), 2040.0);
        assert_eq!(b[4], 1.0f32.to_bits() as i32);
        assert_eq!(r634lb_536d50_flag(-1.0, 0.0, &b), 16);
        assert_eq!(r634lb_536d50_flag(1.0, 0.0, &b), 16);
        assert_eq!(r634lb_536d50_flag(-0.0, 0.0, &b), 16);
        assert_eq!(r634lb_536d50_flag(0.0, 0.0, &b), 8);
        assert_eq!(r634lb_536d50_flag(0.5, 100.0, &b), 8);
        assert_eq!(r634lb_536d50_flag(0.5, 3000.0, &b), 8);
        assert_eq!(r634lb_536d50_flag(0.5, 3840.0, &b), 8);
        assert_eq!(r634lb_536d50_flag(0.5, 4000.0, &b), 10);
        assert_eq!(r634lb_536d50_flag(0.5, 5000.0, &b), 10);
        assert_eq!(r634lb_536d50_flag(0.5, -1.0, &b), 9);
        assert_eq!(r634lb_536d50_flag(1100.0, 5000.0, &b), 16);
        assert_eq!(r634lb_536d50_flag(1.5259022e-5, 1.5259022e-5, &b), 8);
        let raw = [i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX];
        assert_eq!(r634lb_536d50_flag(0.0, 0.0, &raw), 9);
        assert_eq!(r634lb_536d50_swap(10, 5, true), (15, 10));
        assert_eq!(r634lb_536d50_swap(10, 5, false), (10, 15));
        assert_eq!(r634lb_536d50_finish(7), (7, 1.0f32.to_bits()));
        assert_eq!(obs("536D50.5C2EB4")[0], 1_065_352_960);
        assert_eq!(obs("536D50.5C2EB8")[0], 931_135_616);
        assert_eq!(obs("536D50.5C2EF4")[0], 1.0f32.to_bits());
        assert_eq!(obs("536D50.5C2F14")[0], 1.0f32.to_bits());
        assert_eq!(obs("536D50.5C2F18")[0], 1.0f32.to_bits());
        assert_eq!(obs("536D50.5C2ECC")[0], 0xFFFF_FFFF);
        assert_eq!(obs("536D50.680F7C")[0], 1_164_967_936);
    }

    #[test]
    fn r634lb_4327b0_pack() {
        assert_eq!(obs("4327B0.5E060C")[0], 399);
        assert_eq!(obs("4327B0.5E0B38")[0], 60);
        assert_eq!(obs("4327B0.5E0B64")[0], 6);
        assert_eq!(obs("4327B0.5E0B5C")[0], 0);
        assert_eq!(obs("4327B0.5E0B6C")[0], 0);
        assert_eq!(obs("4327B0.5E0B74")[0], 0);
        let c = r634lb_4327b0_chain(1000, 399, 60, 0, 6, 0, 0);
        assert_eq!(c, [1000, 5788, 7384, 8824, 8824, 8944, 8944, 8944]);
        let counts = [1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3];
        let (off, end) = r634lb_4327b0_sub_offsets(100, &counts);
        assert_eq!(off, [100, 0, 113, 0, 0, 0, 0, 0, 0, 0, 139]);
        assert_eq!(end, 178);
        assert_eq!(obs("4327B0.655B9C")[0], 135);
        assert_eq!(obs("4327B0.65A9D0")[0], 1087);
        assert_eq!(obs("4327B0.5E05B0")[0], 12);
        assert_eq!(obs("4327B0.64F194")[0], 8);
        assert_eq!(obs("4327B0.64F19C")[0], 12);
        assert_eq!(obs("4327B0.64F1B0")[0], 96_694_280);
        assert_eq!(obs("4327B0.64F1B0")[0] + 36, obs("4327B0.64F1A4")[0]);
        assert_eq!(obs("4327B0.64F1AC")[0] - obs("4327B0.64F1A4")[0], 1_549_257);
    }

    #[test]
    fn r634lb_479170_nav() {
        assert_eq!(obs("479170.7C4BEC")[0], 0);
        assert_eq!(obs("479170.5B37E8")[0], 20);
        assert_eq!(obs("479170.68C340")[0], 0);
        assert_eq!(obs("479170.68C438")[0], 0);
        assert_eq!(obs("479170.72B5B4")[0], 13);
        assert_eq!(obs("479170.821B30")[0], 365);
        assert_eq!(r634lb_479170_simple(5, 20480), (6, true));
        assert_eq!(r634lb_479170_simple(18, 20480), (19, false));
        assert_eq!(r634lb_479170_simple(5, 18432), (4, true));
        assert_eq!(r634lb_479170_simple(0, 18432), (0, false));
        assert_eq!(r634lb_479170_simple(5, 13), (5, false));
        assert_eq!(r634lb_479170_simple(5, 19200), (5, false));
        assert_eq!(r634lb_479170_classic(40, 19200, 0, 0, 0), (21, true));
        assert_eq!(r634lb_479170_classic(10, 19712, 0, 0, 0), (29, true));
        assert_eq!(r634lb_479170_classic(2, 20480, 0, 0, 0), (19, true));
        assert_eq!(r634lb_479170_classic(50, 20480, 0, 0, 0), (51, false));
        assert_eq!(r634lb_479170_classic(5, 18432, 0, 0, 0), (-1, true));
        assert_eq!(r634lb_479170_classic(0, 18432, 0, 0, 0), (0, false));
        assert_eq!(r634lb_479170_classic(0, 13, 0, 0, 0), (0, false));
        assert_eq!(r634lb_479170_classic(5, 20480, 0, 5, 0), (19, true));
        assert_eq!(r634lb_479170_classic(5, 19200, -200, 0, 100), (5, true));
        assert_eq!(r634lb_479170_classic(5, 13, -200, 0, 100), (24, false));
        assert_eq!(r634lb_479170_classic(40, 19200, -200, 0, 100), (40, true));
    }

    #[test]
    fn r634lb_46c310_alpha() {
        assert_eq!(obs("46C310.5B0830")[0], 0.8f32.to_bits());
        assert_eq!(obs("46C310.5B0834")[0], 0.2f32.to_bits());
        assert_eq!(obs("46C310.5B0830")[5], 1.0f32.to_bits());
        assert_eq!(obs("46C310.5B0834")[5], 0.0f32.to_bits());
        assert_eq!(obs("46C310.5B0830")[6], 1.0f32.to_bits());
        assert_eq!(obs("46C310.5B0834")[6], 0.0f32.to_bits());
        assert_eq!(obs("46C310.5B2B94")[0], 0);
        assert_eq!(obs("46C310.5B2B90")[0], 4310);
        close(r634lb_46c310_fade(0.5, 0.8, 0.2), 0.6);
        close(r634lb_46c310_fade(0.0, 1.0, 0.0), 1.0);
        close(r634lb_46c310_fade(1.0, 0.8, 0.2), 0.2);
        assert_eq!(r634lb_46c310_change(4310, 4310), None);
        assert_eq!(r634lb_46c310_change(4310, 4311), Some(4311));
    }

    #[test]
    fn r634lb_5273c0_spawn() {
        assert_eq!(obs("5273C0.59EEE5")[0], 0);
        assert_eq!(obs("5273C0.59EEED")[0], 0);
        assert_eq!(obs("5273C0.7C4D24")[0], 0);
        assert_eq!(obs("5273C0.7C4D28")[0], 0);
        assert_eq!(obs("5273C0.7CBACC")[0], 1);
        assert_eq!(obs("5273C0.853B24")[0], 0);
        assert_eq!(obs("5273C0.89236C")[0], 0);
        assert_eq!(obs("5273C0.661950")[0], 6_664_240);
        assert_eq!(obs("5273C0.661958")[0], 0);
        assert_eq!(obs("5273C0.7C3D44")[0], 0);
        assert_eq!(
            r634lb_5273c0_denom(0).to_bits(),
            0.000_015_259_022f32.to_bits()
        );
        assert_eq!(r634lb_5273c0_denom(0x4000_0000), 2.0);
        assert_eq!(r634lb_5273c0_denom(0x8000_0000), 0.000_015_259_022);
        assert_eq!(
            r634lb_5273c0_corners(0.0, 0.0, 1.0),
            [-1.0, 1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0]
        );
        assert!(r634lb_5273c0_hit(0.0, 0.0, 1.0, 1.0, 1.5));
        assert!(!r634lb_5273c0_hit(0.0, 0.0, 1.0, 1.0, 0.5));
        close(r634lb_5273c0_decay(2.0, 0.5, 0.1), 1.9);
        assert!(r634lb_5273c0_allowed(0.0, 1.0));
        assert!(r634lb_5273c0_allowed(2.0, 1.5));
        assert!(!r634lb_5273c0_allowed(2.0, 2.5));
        assert!(r634lb_5273c0_allowed(-0.0, 1.0));
    }

    #[test]
    fn r634lb_4c4b30_grid() {
        assert_eq!(obs("4C4B30.7C4C9C")[0], 0);
        assert_eq!(obs("4C4B30.7C4CEC")[0], 2);
        assert_eq!(obs("4C4B30.7C4D44")[0], 8);
        assert_eq!(obs("4C4B30.7C4D48")[0], 1);
        assert_eq!(obs("4C4B30.7C4D4C")[0], 1);
        assert_eq!(obs("4C4B30.7C4D54")[0], 7);
        assert_eq!(obs("4C4B30.7C4D18")[0], 3);
        assert_eq!(obs("4C4B30.7C4D24")[0], 0);
        assert_eq!(obs("4C4B30.7C4D28")[0], 0);
        assert_eq!(obs("4C4B30.5B9DA4")[0], 3);
        assert_eq!(r634lb_4c4b30_seed()[0], 0);
        assert_eq!(r634lb_4c4b30_seed()[16], 16);
        assert_eq!(r634lb_4c4b30_rank(0), [1, 0, 1]);
        assert_eq!(r634lb_4c4b30_rank(1), [1, 0, 2]);
        assert_eq!(r634lb_4c4b30_rank(2), [1, 1, 2]);
        assert_eq!(r634lb_4c4b30_limit(0), 4);
        assert_eq!(r634lb_4c4b30_limit(1), 4);
        assert_eq!(r634lb_4c4b30_limit(2), 2);
        assert_eq!(r634lb_4c4b30_limit(obs("4C4B30.7C4BEC")[0]), 4);
        assert_eq!(r634lb_4c4b30_slot(0, 0), 0);
        assert_eq!(r634lb_4c4b30_slot(2, 3), 105);
        assert_eq!(r634lb_4c4b30_rows(0, 1), 1);
        assert_eq!(r634lb_4c4b30_rows(1, 1), 2);
        assert_eq!(r634lb_4c4b30_rows(2, 1), 1);
        assert_eq!(
            r634lb_4c4b30_rows(3, obs("4C4B30.826566")[0] >> 16),
            1
        );
        assert_eq!(obs("4C4B30.7C4D10")[0], 1);
        assert_eq!(obs("4C4B30.7C4D14")[0], 0);
        assert_eq!(obs("4C4B30.7C4D1C")[0], 0);
        assert_eq!(obs("4C4B30.7C4D20")[0], 2);
    }

    #[test]
    fn r634lb_56a450_atoi() {
        assert_eq!(r634lb_56a450_digit(b'7' as u32), Some(7));
        assert_eq!(r634lb_56a450_digit(b'a' as u32), Some(10));
        assert_eq!(r634lb_56a450_digit(b'F' as u32), Some(15));
        assert_eq!(r634lb_56a450_digit(b'Z' as u32), None);
        assert_eq!(r634lb_56a450_digit(b' ' as u32), None);
        assert_eq!(r634lb_56a450_base(false, false), 10);
        assert_eq!(r634lb_56a450_base(true, false), 8);
        assert_eq!(r634lb_56a450_base(true, true), 16);
        assert_eq!(r634lb_56a450_accumulate(10, &[1, 2, 3]), 123);
        assert_eq!(r634lb_56a450_accumulate(16, &[10, 11]), 171);
        assert_eq!(r634lb_56a450_accumulate(8, &[7, 7]), 63);
        assert_eq!(r634lb_56a450_finish(123, true, false), -123);
        assert_eq!(r634lb_56a450_finish(123, false, false), 123);
        assert_eq!(r634lb_56a450_finish(123, true, true), -123);
        assert_eq!(
            r634lb_56a450_finish(0x8000_0000, false, false),
            i32::MIN as i64
        );
        assert_eq!(
            r634lb_56a450_finish(0x1_0000_0000, true, true),
            -0x1_0000_0000i64
        );
        let f = R634LB_FUNCS
            .iter()
            .find(|f| f.name == "sub_56A450")
            .unwrap();
        assert_eq!(f.size, 1053);
        assert_eq!(&f.sha256[..12], "d12b9089290f");
        assert_eq!(f.fnv64, 0x6E93_D689_B67B_4A6A);
    }

    #[test]
    fn r634lb_45ffa0_hud() {
        assert_eq!(obs("45FFA0.82650E")[0], 0);
        assert_eq!(obs("45FFA0.826518")[0], 0);
        assert!(r634lb_45ffa0_gate(0, 0));
        assert!(!r634lb_45ffa0_gate(0, 1));
        assert!(r634lb_45ffa0_gate(1, 1));
        assert_eq!(r634lb_45ffa0_rect(), [281, 416, 151, 490]);
        assert_eq!(r634lb_45ffa0_status(true, false, 0, 1), (0, false));
        assert_eq!(r634lb_45ffa0_status(false, true, 0, 1), (0, false));
        assert_eq!(r634lb_45ffa0_status(false, false, 0, 1), (1, false));
        assert_eq!(r634lb_45ffa0_status(false, false, 1, 1), (0, true));
        assert_eq!(r634lb_45ffa0_status(false, false, 0, 0), (0, true));
        assert_eq!(obs("45FFA0.6817F4")[0], 0);
        assert_eq!(obs("45FFA0.6817EC")[0], 0);
        assert_eq!(
            [0x7F00_0008u32, 0x7F00_0008, 0x7F00_0011, 0x7F00_0011],
            [2_130_706_440, 2_130_706_440, 2_130_706_449, 2_130_706_449]
        );
        assert_eq!(
            [0xFF00_0040u32, 0xFF00_0008],
            [(-16_777_152i32) as u32, (-16_777_208i32) as u32]
        );
    }

    #[test]
    fn r634lb_423d30_audio() {
        assert_eq!(obs("423D30.7C4BEC")[0], 0);
        assert_eq!(obs("423D30.5CEBBC")[0], 0);
        assert_eq!(obs("423D30.5CEBC0")[0], 0);
        assert_eq!(obs("423D30.5CEBB8")[0], 0);
        assert!(r634lb_423d30_siren(652));
        assert!(r634lb_423d30_siren(945));
        assert!(!r634lb_423d30_siren(651));
        assert!(!r634lb_423d30_siren(946));
        assert!(r634lb_423d30_range(20));
        assert!(r634lb_423d30_range(400));
        assert!(r634lb_423d30_range(1400));
        assert!(r634lb_423d30_range(1480));
        assert!(!r634lb_423d30_range(19));
        assert!(!r634lb_423d30_range(401));
        assert!(!r634lb_423d30_range(1399));
        assert!(r634lb_423d30_siren_tick(700, 3991));
        assert!(!r634lb_423d30_siren_tick(700, 3990));
        assert!(!r634lb_423d30_siren_tick(700, 4000));
        assert!(!r634lb_423d30_siren_tick(600, 3991));
        assert!(r634lb_423d30_env_tick(100, 4976));
        assert!(!r634lb_423d30_env_tick(100, 4975));
        assert!(!r634lb_423d30_env_tick(500, 4976));
        assert!(r634lb_423d30_respawn(7981));
        assert!(!r634lb_423d30_respawn(7980));
        assert!(!r634lb_423d30_respawn(8000));
        assert_eq!(r634lb_423d30_count(0), 16);
        assert_eq!(r634lb_423d30_count(0xF), 31);
        assert_eq!(r634lb_423d30_slots(0), 3);
        assert_eq!(r634lb_423d30_slots(3), 3);
        assert_eq!(r634lb_423d30_slots(5), 5);
        assert_eq!(r634lb_423d30_tone(0), 80);
        assert_eq!(r634lb_423d30_tone(44), 124);
        assert_eq!(r634lb_423d30_tone(45), 80);
        assert_eq!(r634lb_423d30_classic_limit(true), 49152);
        assert_eq!(r634lb_423d30_classic_limit(false), 0x3FFF);
    }

    #[test]
    fn r634lb_497500_result() {
        assert_eq!(obs("497500.7C4B80")[0], 1);
        assert_eq!(obs("497500.7C4CE0")[0], 1);
        assert_eq!(obs("497500.72AF28")[0], 0);
        assert_eq!(obs("497500.72AF2C")[0], 0);
        assert_eq!(obs("497500.72AF50")[0], 0);
        assert!(r634lb_497500_proceed(1, -1, 0, 2));
        assert!(!r634lb_497500_proceed(0, -1, 0, 2));
        assert!(r634lb_497500_proceed(1, 3, 0, 2));
        assert!(!r634lb_497500_proceed(1, 2, 0, 2));
        assert!(r634lb_497500_proceed(0, -1, 1, 2));
        assert!(!r634lb_497500_proceed(0, -1, 1, 3));
        assert!(!r634lb_497500_proceed(1, 100, 0, 3));
        assert_eq!(r634lb_497500_delta(-1, 10), None);
        assert_eq!(r634lb_497500_delta(4, 10), Some(6));
        assert_eq!(r634lb_497500_line("ONE", 6), "ONE:  6");
        assert_eq!(r634lb_497500_next_ptr(1000, "ONE"), 1004);
    }

    #[test]
    fn r634lb_51f3d0_standings() {
        assert_eq!(obs("51F3D0.741404")[0], 0);
        assert_eq!(obs("51F3D0.72AF28")[0], 0);
        assert_eq!(obs("51F3D0.7CB070")[0], 1_080_452_711);
        assert_eq!(obs("51F3D0.7CB074")[0], 1_076_677_837);
        assert_eq!(r634lb_51f3d0_row_y(100, 0, 20), 100);
        assert_eq!(r634lb_51f3d0_row_y(100, 3, 20), 160);
        assert_eq!(r634lb_51f3d0_color(true, false), -5_592_406);
        assert_eq!(r634lb_51f3d0_color(false, true), -256);
        assert_eq!(r634lb_51f3d0_color(false, false), -1);
        assert_eq!(r634lb_51f3d0_tail_y(50, 20), 90);
        assert_eq!((-5_592_406i32) as u32, 0xFFAA_AAAA);
        assert_eq!((-256i32) as u32, 0xFFFF_FF00);
        assert_eq!((-16_711_681i32) as u32, 0xFF00_FFFF);
    }

    #[test]
    fn r634lb_53a280_menu() {
        assert_eq!(obs("53A280.8AF420")[0], 275);
        assert_eq!(obs("53A280.8AF424")[0], 123);
        assert_eq!(obs("53A280.8AF428")[0], 614);
        assert_eq!(obs("53A280.8AF42C")[0], 137);
        assert_eq!(obs("53A280.8AF430")[0], 339);
        assert_eq!(obs("53A280.8AF434")[0], 14);
        assert_eq!(r634lb_53a280_row(0), [275, 123, 614, 137]);
        assert_eq!(r634lb_53a280_row(1), [275, 137, 614, 151]);
        assert_eq!(r634lb_53a280_row(7), [275, 221, 614, 235]);
        assert_eq!(r634lb_53a280_wh(0), (339, 14));
        assert_eq!(r634lb_53a280_counts(), [6, 2, 6]);
        assert_eq!(obs("53A280.5C33DC")[0], 15);
        assert_eq!(obs("53A280.5C33E0")[0], 23);
        assert_eq!(obs("53A280.8AF094")[0], 6);
        assert_eq!(obs("53A280.8AF3F0")[0], 275);
        assert_eq!(obs("53A280.8AF3F8")[0], 614);
        assert_eq!(obs("53A280.8AF3FC")[0], 239);
        assert_eq!(obs("53A280.8AF404")[0], 120);
        assert_eq!(obs("53A280.8AF414")[0], 116);
        assert_eq!(obs("53A280.8AF41C")[0], 14);
        assert_eq!(r634lb_53a280_row(0)[0] - 1, 274);
    }

    #[test]
    fn r634lb_43ee70_basis() {
        assert_eq!(obs("43EE70.592AA6")[0], 0.5f32.to_bits());
        assert_eq!(obs("43EE70.592AAA")[0], 0.05f32.to_bits());
        assert_eq!(obs("43EE70.65A9D4")[0], 0);
        assert_eq!(obs("43EE70.65A9D8")[0], 0);
        assert_eq!(obs("43EE70.661968")[0], 0);
        assert!(r634lb_43ee70_force(33));
        assert!(!r634lb_43ee70_force(32));
        close(r634lb_43ee70_speed(3.0, 4.0), 0.25);
        close(r634lb_43ee70_speed(1000.0, 0.0), 6.0);
        close(r634lb_43ee70_speed(10.0, 0.0), 0.5);
        assert_eq!(r634lb_43ee70_tilt(1.0, 2.0, 0.5, 4.0), (1.25, 0.0));
        assert_eq!(r634lb_43ee70_tilt(0.0, 0.0, 0.0, 0.0), (0.0, 0.0));
        assert_eq!(
            r634lb_43e7d0_rotate(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], [1.0, 2.0, 3.0]),
            [1.0, 2.0, 3.0]
        );
        assert_eq!(r634lb_43e7d0_skip(1_060_437_491), true);
    }

    #[test]
    fn r634lb_468bd0_text() {
        assert_eq!(obs("468BD0.684A44")[0], 0);
        assert_eq!(obs("468BD0.684A48")[0], 0);
        assert_eq!(obs("468BD0.684A4C")[0], 0);
        assert_eq!(obs("468BD0.684A50")[0], 0);
        assert_eq!(obs("468BD0.726BF8")[0], 0);
        assert_eq!(r634lb_468bd0_max_len(1), 31);
        assert_eq!(r634lb_468bd0_max_len(0), 7);
        assert_eq!(r634lb_468bd0_max_len(14), 7);
        assert_eq!(r634lb_468bd0_accept(0, 6, true), Some(7));
        assert_eq!(r634lb_468bd0_accept(0, 7, true), None);
        assert_eq!(r634lb_468bd0_accept(0, 6, false), None);
        assert_eq!(r634lb_468bd0_accept(1, 30, true), Some(31));
        assert_eq!(r634lb_468bd0_accept(1, 31, true), None);
        assert_eq!(r634lb_468bd0_kind(6, 0), 3);
        assert_eq!(r634lb_468bd0_kind(6, 1), 1);
        assert_eq!(r634lb_468bd0_kind(7, 1), 0);
    }

    #[test]
    fn r634lb_428c40_draw() {
        assert_eq!(obs("428C40.5922DD")[0], 65536.0f32.to_bits());
        assert_eq!(obs("428C40.7C4BEC")[0], 0);
        assert_eq!(obs("428C40.853B5C")[0], 559);
        assert_eq!(obs("428C40.853B64")[0], 512);
        assert_eq!(obs("428C40.5CEF98")[0], 0);
        assert_eq!(r634lb_428c40_mode(true, 1), (49152, 6));
        assert_eq!(r634lb_428c40_mode(true, 0), (0x3FFF, 4));
        assert_eq!(r634lb_428c40_mode(false, 1), (0, 4));
        assert_eq!(r634lb_428c40_sheet(true, 1, 22), 46);
        assert_eq!(r634lb_428c40_sheet(true, 0, 22), 44);
        assert_eq!(r634lb_428c40_sheet(false, 1, 22), 44);
        assert_eq!(r634lb_428c40_scale(2.5), 163_840);
        assert_eq!(r634lb_428c40_scale(1.0), 65_536);
        assert!(r634lb_428c40_gate(0, 600, 500, 2, 0));
        assert!(!r634lb_428c40_gate(0x10, 600, 500, 2, 0));
        assert!(!r634lb_428c40_gate(0, 500, 500, 2, 0));
        assert!(!r634lb_428c40_gate(0, 600, 500, 3, 0));
        assert!(!r634lb_428c40_gate(0, 600, 500, 2, 1));
    }

    #[test]
    fn r634lb_419d10_tick() {
        assert_eq!(obs("419D10.7C4CE4")[0], 0);
        assert_eq!(obs("419D10.7C4CF0")[0], 0);
        assert_eq!(obs("419D10.65A9D0")[0], 1087);
        assert_eq!(obs("419D10.5CCE6C")[0], 0);
        assert_eq!(obs("419D10.5CCEA4")[0], 0);
        assert_eq!(obs("419D10.5CCEA8")[0], 0);
        assert_eq!(obs("419D10.5CCEAC")[0], 0);
        assert_eq!(r634lb_419d10_wrap(0, -1, 1087), 1086);
        assert_eq!(r634lb_419d10_wrap(1086, 1, 1087), 0);
        assert_eq!(r634lb_419d10_wrap(5, 3, 8), 0);
        assert_eq!(r634lb_419d10_wrap(5, -3, 8), 2);
        assert_eq!(r634lb_419d10_delta(true, 3), 3);
        assert_eq!(r634lb_419d10_delta(false, 3), -3);
        assert_eq!(r634lb_419d10_penalty(0), 200);
        assert_eq!(r634lb_419d10_penalty(1), 65);
        assert_eq!(r634lb_419d10_penalty(2), 65);
        assert_eq!(r634lb_419d10_signal(0), 1);
        assert_eq!(r634lb_419d10_signal(1), 0);
        assert_eq!(r634lb_419d10_signal(2), -1);
        assert!(r634lb_419d10_range(1200, 1200, 1260));
        assert!(!r634lb_419d10_range(1261, 1200, 1260));
        assert!(r634lb_419d10_range(521, 521, 540));
        assert!(!r634lb_419d10_reverse(1, 0));
        assert!(r634lb_419d10_reverse(0, 0));
        assert!(r634lb_419d10_reverse(1, 2));
        assert!(!r634lb_419d10_reverse(0, 2));
    }

    #[test]
    fn r634lb_579560_wave() {
        assert_eq!(obs("579560.5AB40C")[0], 0.000_244_140_625f32.to_bits());
        assert_eq!(obs("579560.5AB40C")[0], 964_689_920);
        assert_eq!(obs("579560.9E6D70")[0], 22050);
        assert_eq!(obs("579560.9E6DC0")[0], 34_625_058);
        assert_eq!(obs("579560.9E6DA4")[0], 468_660_424);
        assert_eq!(r634lb_579560_tag(138), Some("path"));
        assert_eq!(r634lb_579560_tag(132), Some("rate"));
        assert_eq!(r634lb_579560_tag(146), Some("mode"));
        assert_eq!(r634lb_579560_tag(254), Some("end"));
        assert_eq!(r634lb_579560_tag(0), None);
        assert_eq!(r634lb_579560_fmt(16, 1), Some(4));
        assert_eq!(r634lb_579560_fmt(16, 2), Some(8));
        assert_eq!(r634lb_579560_fmt(8, 1), Some(1));
        assert_eq!(r634lb_579560_fmt(8, 2), Some(2));
        assert_eq!(r634lb_579560_fmt(24, 2), None);
        assert_eq!(r634lb_579560_bytes(4096, 22050), 22050);
        assert_eq!(r634lb_579560_bytes(0, 22050), 0);
        assert_eq!(r634lb_579560_percent(0, 22050), 0);
        assert_eq!(r634lb_579560_percent(23, 22050), 23);
        assert_eq!(r634lb_579560_percent(200, 22050), 100);
        assert_eq!(r634lb_579560_percent(-5, 22050), 0);
        assert_eq!(
            r634lb_579560_percent(0, 22050 << 16),
            100
        );
        close(
            r634lb_579560_length(4096, 22050, 22050) as f32 / 65536.0,
            1.0,
        );
        assert_eq!(r634lb_579560_length(4096, 22050, 22050), 65536.0);
    }

    fn g_u32(label: &str) -> u32 {
        obs(label)[0]
    }
}
