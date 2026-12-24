//! Round 633 Batch KP -- dump-numeric alignment of 24 functions (259..280 B, callers=0).
//!
//! Evidence is limited to the Hex-Rays bodies, the byte-pinned code in seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`; never raw VA indexing), and the state
//! extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All 24 code ranges are byte-identical in 7/7 dumps (6455 bytes total).  The const
//! tables below are the dumped globals/immediates that drive the models; `R633KP_OBS`
//! holds the observed value in each of the seven dumps in `R633KP_DUMPS` order.

#![allow(dead_code)]

pub const R633KP_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R633KpFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R633KP_FUNCS: [R633KpFn; 24] = [
    R633KpFn { name: "sub_514340", ea: 0x0051_4340, size: 259, sha256: "a3373df3c329cd74356634fdf478be40bdb8c9cd67213eb5e973e0ce38125e87", fnv64: 0x6E0C_5CD7_5F16_7FA5, semantic: "confirm dialog: if 480190==0: v9=47EE80(492550()); if v9[43]: 8526AC=v9, 547C8C(0,1292), choice=byte[v9+158]?2:3, 4E5630(v9[43],choice,null), 8526AC=0; if byte_85292C: sprintf(buf,\"%s \\\"%s\\\"?\"), 3 args from 530080 -> 481A00(1,...) with 514870", test: "r633kp_514340_handler" },
    R633KpFn { name: "sub_56FD60", ea: 0x0056_FD60, size: 260, sha256: "83fae261a03871099a32731919ca5030c8bf560f570d7f2424da5519d70fc29a", fnv64: 0x6E5E_89C6_8957_04BA, semantic: "socket send loop: +44=5469B0(); +42=1; while byte[+40]: if cb[+36] && 56E170(state)==0 call cb; if 56E170(state)==0 546A20(+44); drain 56E030(+196) nodes: kind[+24]!=0 -> 56FB30 else 56FAD0; sendto(fd[+28], node+40, len[+36], 0, addr 16) under 5C3A24; 56DF30(+140,node); delay(+44); +42=0", test: "r633kp_56fd60_send_loop" },
    R633KpFn { name: "sub_57BEDC", ea: 0x0057_BEDC, size: 260, sha256: "4e731a4fcc9e16b3bfd314ffa1fe0665b4366e2503dc866197512bc7d98f1871", fnv64: 0x18AC_563E_CB9C_782B, semantic: "32-bit float resampler: flags byte+21 pushes a1[4] at a3-4, byte+20 pushes a1[3]; 582C40 advances phase; out = phase*dbl_5AB43C*Hi + (1-phase*dbl)*Lo (stride 4); a1[4]=next; phase+=step; carry sets byte+20 and a1[3]", test: "r633kp_57bedc_stereo_f32" },
    R633KpFn { name: "sub_57A30C", ea: 0x0057_A30C, size: 262, sha256: "b9f5dc1b41f73c4996d00a78c3231568e6b62981067c1e2582815c65fe7a8e51", fnv64: 0x8830_AA57_A3BE_2499, semantic: "8-bit resampler: flags byte+15 pushes a1+13, byte+14 pushes a1+12; 582970 advances phase; out = (u16)(((phase*(s1<<8))>>16) + (((s0<<8)*(0xFFFF-phase))>>16)) >> 8 (signed chars); carry sets byte+14 and a1+12", test: "r633kp_57a30c_stereo_u8" },
    R633KpFn { name: "sub_57B9CC", ea: 0x0057_B9CC, size: 263, sha256: "eef5c09523c358724ff9cbdae662a02de209178b840957fc1462efdc645a7487", fnv64: 0x04F6_7A90_FA42_0702, semantic: "32-bit stereo float resampler: flag+29 pushes a1[6],a1[5] (8 B); 582BB0 advances phase; two interpolated floats at stride 8 using dbl_5AB41C: hi*t+lo*(1-t); a1[5]=sample0, f[a1+24]=sample1; returns saved byte at +30 (high byte of dword+27)", test: "r633kp_57b9cc_stereo_pair" },
    R633KpFn { name: "sub_4E0980", ea: 0x004E_0980, size: 264, sha256: "362a06a7c84a04fbf73c4333da8396651be26f7582acc9da20ff6d7b04ef684a", fnv64: 0x99B2_A900_E4AC_8F24, semantic: "descriptor A: 4E04D0(a1,&slots,a3,a2!=0); slots[0]=0x80FF01+0x10000000*a2, [1]=0x7F0001+..., [2..8]=2,258,2306,0x0280FF01,0x027F0001,2562,770; [10..14]=1282,1026,2050,0x057F0001,0x0580FF01; all + (a2<<28); 4E0450(a1,a2!=0)", test: "r633kp_4e0980_descriptor" },
    R633KpFn { name: "sub_4E0D30", ea: 0x004E_0D30, size: 264, sha256: "f6a135ebee3537ef3ff3e77746708dfc31cfc2da4d8e486e849a2438bc526437", fnv64: 0xF19B_1F6A_512F_DFA6, semantic: "descriptor B: same bases/slots 0,1; [2..10]=0x017F0001,2,0x0180FF01,1538,1794,1026,258,770,514; [12..14]=1282,2050,2306; all + (a2<<28); 4E0450(a1,a2!=0)", test: "r633kp_4e0d30_descriptor" },
    R633KpFn { name: "sub_47CC50", ea: 0x0047_CC50, size: 265, sha256: "0571a7a3a7152e576fa4b463241f87482c3a80ff215fddb9503c47fc968a29c6", fnv64: 0x5F34_2DC6_B04F_A8AD, semantic: "menu confirm A: action 1: poll=4819F0(); poll>0 -> flag=poll==1, 49EA00; else 4820E0/47C200 -> copy name to 7C3C50, empty -> 0; else flag=1, word_82650C=0, 7C4BEC=2, 51B210!=0 -> 481E20(1),492760, ret 5 else 0; action 3 -> flag=1; 49EA00 at tail", test: "r633kp_47cc50_poll" },
    R633KpFn { name: "sub_4A0C30", ea: 0x004A_0C30, size: 266, sha256: "785e47aa7320f0a6fad264e69eb670272eb5c896b7db457d4a26e3327df6b38d", fnv64: 0x3ADB_B04C_04D9_B04A, semantic: "login transition A: action 3 -> ret 2 flag; action!=1 -> 0; poll==1 -> 2 flag; poll!=0 && 72B5B8!=0 -> 0; copy 4820E0 to 72B700; 4C1920==0 -> 484B80, 4A06D0(self,769), ret 2; copy to 7C4B84, 484B80, 72B800==0 -> 2 else 4A0E30", test: "r633kp_4a0c30_login" },
    R633KpFn { name: "sub_4A26E0", ea: 0x004A_26E0, size: 266, sha256: "54e51b3835d131ae21fd1c65f62d812f64d590fa14d9d153489de61b54fb71a7", fnv64: 0x626C_129A_5305_0835, semantic: "compare setup: if 729398!=9: if 4A1A10(a2): 72B848=4A1A10(a2); 72B84C = 7C4D04<5 ? 72B848 : 7C4D04-5; 72B878=72B820=0; 4A2A20(a1); sprintf('%scompare.qfs',4FC9D0()); 4922C0; 54CF60(); 72B85C=535060(); 72B868..74=4x534620()", test: "r633kp_4a26e0_compare_setup" },
    R633KpFn { name: "sub_442370", ea: 0x0044_2370, size: 267, sha256: "846ade0d98a5a0582f8bf8fa60942844bf00b70e05f1a3d778c39e82ba87dd51", fnv64: 0xAE83_7145_E04C_BD8B, semantic: "car UI bind: title=47EE80(aPlayercartitle), +88=530080(); 7C4BEC==1 -> +88=530080(); color handler +132=sub_442130; hidethis flags|=0x80; obj +268=sub_5413D0; if 7C4BEC>1 || 7C4BF4 in {1,2} flags|=1 else +132=sub_4420D0", test: "r633kp_442370_ui_bind" },
    R633KpFn { name: "sub_470DE0", ea: 0x0047_0DE0, size: 267, sha256: "a47dae2f9f52c030d4223cd786283e676a6c81b4bb8fca4513a3e8789eefe68d", fnv64: 0x6EB3_885E_68C8_3BFF, semantic: "frame mode: 729284==0 -> 41F4C0(10,7C3CF0); else 54A5F0, 5AEBF2 -> copy 5AEBFC/5AEC00 to 7C3D00/04; 5CEA70!=0||7C3CFC==0 -> 41F4C0(10, (5CEA70==3||5AEBF1==0)?0:7C3CFC) else 4200A0(98,7C3CFC,...,0); 54AE20; 689DF8=0; 729284==0&&689DE8!=0 -> clear,420500,4200A0(...,1); 689DEC!=0 -> 470C80", test: "r633kp_470de0_frame" },
    R633KpFn { name: "sub_48BF10", ea: 0x0048_BF10, size: 267, sha256: "94dbaaee85a1335140092023a0cc68be84946c04bd31cfc9fd1ea0c4cd031368", fnv64: 0x407A_E986_2086_3E65, semantic: "effects toggle: title 47EE80(a1,'maineffects'), sprintf(v2[22]); row=&68DB34[70*(hiword[a1+22])+70*(hiword[a1+24])]; if row[0]==6 && 47ED80(row[6],'cancel hud option')!=0: 7C4BEC==1 -> copy 96 B 728B3C to 7C3DC8 and 728B9C to 7C3E28; else copy 728B3C to 7C3D68; else 48C020", test: "r633kp_48bf10_effects" },
    R633KpFn { name: "sub_48C220", ea: 0x0048_C220, size: 268, sha256: "b8966b9ddfe17d1f5515777cc01d49e17b93e2ef8875da2f1b4efb2e2a9b84ea", fnv64: 0x42B3_C85E_E93B_1C85, semantic: "HUD item placement: 40 items off_5B7C94[3*i]: word[+12]=word_5B7C98[6*i]+276, word[+14]=word_5B7C9C[6*i]+138; 7C4BEC==1 ? 48C800 : 48C330; then 40 items: 728C24[j]==1 -> flags&~0x80 else flags|0x80", test: "r633kp_48c220_hud_items" },
    R633KpFn { name: "sub_47C870", ea: 0x0047_C870, size: 270, sha256: "9df9d34ab104e8b15345d0ff5be061ddb628d7682b6f644bc624f3ef534def9e", fnv64: 0x6057_0EAB_1D82_0EDA, semantic: "menu confirm B: action 1: poll=4819F0(); poll>0 -> flag=(poll==1); else 4820E0/47C200 -> copy to 7C3C6E; 4F1EF0!=0 -> flag=1, 481FF0, 15x 492760, 4F1C50!=0 -> ret 5, 481E20, 492760; action 3 -> flag=1; 49EA00", test: "r633kp_47c870_poll" },
    R633KpFn { name: "sub_462DA0", ea: 0x0046_2DA0, size: 272, sha256: "6bc0a01163d0795dd2b6a8e92e7e9b292e55e397991218b0bcbdbcf94546b027", fnv64: 0x5075_DC76_EB82_DEE7, semantic: "boot dialog: action 3 -> ret 2 flag; action!=1 -> 0; poll=4819F0(); poll!=0 -> ret 2, flag=(poll==1); else 451060(7C4B80,7C4CE0), 4523D0, 4512C0, 451090, if v12 && 452BB0: 4514A0(7C4B80,7C4CE0); ret 3 flag", test: "r633kp_462da0_boot" },
    R633KpFn { name: "sub_4F2A20", ea: 0x004F_2A20, size: 272, sha256: "bfa330487bde7829040a3215f0f218381902c1036f11e7389851cc18c868b44c", fnv64: 0x45E2_3B45_580E_7901, semantic: "bounded list add: count=hiword[823F3A]; count>=20 -> 0; if any 5572A0 -> 1; copy a2 (NUL string) to 823F40+64*count; dword_823F5C[16*count+j]=a2[j+32] for j<4; qmemcpy(entry+44,a1,20); word_823F3C++; return 1", test: "r633kp_4f2a20_list_add" },
    R633KpFn { name: "sub_4648B0", ea: 0x0046_48B0, size: 273, sha256: "0878933dd7e724345c15a43785c3eed0c3223d05baf6fc5a87d7037e67511187", fnv64: 0x7586_8A9C_D08A_82BD, semantic: "car buy screen: bit 0x80=hidden; item A 5B25E0 flags&=~0x80 (visible), item B 5B25FC flags|=0x80 (hidden); if 8287C0&1 reversed; handlers +132=464670/464550, obj+268=541270; 450FC0(1,7C4B80,&v11,0); 5B266C flags|=0x80, if 682310!=0 clear; v11==0 -> 682308=530080(0), 481E40, 464850, 5057C0; 4647A0(a1); 476B20", test: "r633kp_4648b0_buy_screen" },
    R633KpFn { name: "sub_41E3C0", ea: 0x0041_E3C0, size: 277, sha256: "9ed78e01671d76d728945a9183584c598867fd1d717f46f0bdbc776855bbf86c", fnv64: 0xB960_601F_4EEB_0868, semantic: "base+direction: t=41E0D0(a2,a1,0.0); table=dword_64F1A4, entry stride 84: out[0..2]=f[entry+0,4,8]+ t*f[entry+36,40,44]; writes 3 floats a3", test: "r633kp_41e3c0_base_direction" },
    R633KpFn { name: "sub_44DDD0", ea: 0x0044_DDD0, size: 278, sha256: "2ef3e285c773a1cc41b2965705c65c15b7465cf0296d8cd2b99ae52fbb5f0fcc", fnv64: 0xCEE8_C0F8_7475_6D86, semantic: "vehicle update branch: a1[2108]=0; if timer[1136]!=0 --; if byte[+4]: 449960; if (dword[428]&0x7FFFFFFF)&&dword[424]: 40D0E0,40A9A0; 44DC60,4496D0,449160,449B30,44DBF0; clear 428,424,456; return a1; else: if int[2304]>0 clear & 448E60; 2348=0; 44DA70(a1,a2); 1136=0; 547C8C(...,44)", test: "r633kp_44ddd0_step" },
    R633KpFn { name: "sub_4A2530", ea: 0x004A_2530, size: 278, sha256: "b9357fc00ede847119591bc82f197cc416e47114064ab695d9f9490ccf148529", fnv64: 0xFAB8_5364_7F0D_99DA, semantic: "marquee: Cutout_0 and Cutout2_0 word[+12]++ with wrap at >=640 subtract 1280; dword_72B814=(+1)%2; even: Base_2/Base2_0 word[+12]--, if <=-640 byte[+13]+=5; return 0", test: "r633kp_4a2530_marquee" },
    R633KpFn { name: "sub_57AA64", ea: 0x0057_AA64, size: 278, sha256: "3ff2e9fde132f806f97b132b765fddaf12755ccf83b94ba18ab9f11220d9560a", fnv64: 0xBA82_3EC2_6B5F_DCF1, semantic: "16-bit resampler: flag+17 pushes a1+14, flag+16 pushes a1+12; 582A90 advances phase; out = (s0*(0xFFFF-frac))>>16 + (s1*frac)>>16 (u16 words, hiword = s1); a1[3]=next; carry sets byte+16 and word+12", test: "r633kp_57aa64_stereo_u16" },
    R633KpFn { name: "sub_4A0B10", ea: 0x004A_0B10, size: 279, sha256: "aced94bbe7a4b29eee312ead3314acea8f804aeb43fe48c27e54fddf5aa252aa", fnv64: 0x10A3_B8B6_A487_27FA, semantic: "login transition B: same flow as 4A0C30; copy 4820E0 to 72B700; 4C1920==0 -> 484B80, 4A06D0(self, 7C4BEC==1?768:0), ret 2; copy to 7C4B30; 72B800==0 -> 2 else 4A0E30", test: "r633kp_4a0b10_login" },
    R633KpFn { name: "sub_587900", ea: 0x0058_7900, size: 280, sha256: "fb8df15148f6357a6da43b93c534030758a581577b855eb0baacf652e3738f22", fnv64: 0xCF96_1439_7D77_E438, semantic: "stream read: if word[+18]!=0: 5663E4(handle[+12],word+18,a1), word+18=0; while want>0: if pos[+8]>=avail[+4]: 566348(handle,&len,a1)->ptr[+0]; null -> zero-fill want<<shift if word+18!=0, return word+18; pos=0, avail=len; take=min(avail-pos,want); qmemcpy(out, ptr+(pos<<shift), take<<shift); want-=take; pos+=take; out+=take<<scale; word+18+=take", test: "r633kp_587900_stream_read" },
];

pub const R633KP_TOTAL_BYTES: u32 = 6455;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R633KP_DUMPS)
// ---------------------------------------------------------------------------

pub struct R633KpObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R633KP_OBS: &[R633KpObs] = &[
    R633KpObs {
        label: "514340.err_target",
        ea: 0x008526AC,
        vals: [0; 7],
    },
    R633KpObs {
        label: "514340.prompt_flag",
        ea: 0x0085292C,
        vals: [0; 7],
    },
    R633KpObs {
        label: "514340.prompt_buf",
        ea: 0x00852650,
        vals: [0; 7],
    },
    R633KpObs {
        label: "514340.prompt_arg0",
        ea: 0x008526A0,
        vals: [0; 7],
    },
    R633KpObs {
        label: "514340.prompt_arg1",
        ea: 0x008526A4,
        vals: [0; 7],
    },
    R633KpObs {
        label: "514340.prompt_arg2",
        ea: 0x008526A8,
        vals: [0; 7],
    },
    R633KpObs {
        label: "56FD60.critical",
        ea: 0x005C3A24,
        vals: [
            0x00B40FE0, 0x001F0FE0, 0x001F0FE0, 0x028F0FE0, 0x001F0FE0, 0x00A80FE0, 0x001F0FE0,
        ],
    },
    R633KpObs {
        label: "57BEDC.dbl_lo",
        ea: 0x005AB43C,
        vals: [0x8D54D68B; 7],
    },
    R633KpObs {
        label: "57BEDC.dbl_hi",
        ea: 0x005AB440,
        vals: [0x3EEFFF93; 7],
    },
    R633KpObs {
        label: "57B9CC.dbl_lo",
        ea: 0x005AB41C,
        vals: [0x8D54D68B; 7],
    },
    R633KpObs {
        label: "57B9CC.dbl_hi",
        ea: 0x005AB420,
        vals: [0x3EEFFF93; 7],
    },
    R633KpObs {
        label: "47CC50.mode",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R633KpObs {
        label: "47CC50.word",
        ea: 0x0082650C,
        vals: [0x00000001; 7],
    },
    R633KpObs {
        label: "47CC50.buf",
        ea: 0x007C3C50,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A0C30.state",
        ea: 0x0072B5B8,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A0C30.enabled",
        ea: 0x0072B800,
        vals: [0x00000001; 7],
    },
    R633KpObs {
        label: "4A0C30.work",
        ea: 0x0072B700,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A0C30.buf",
        ea: 0x007C4B84,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A0C30.mode",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A0B10.state",
        ea: 0x0072B5B8,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A0B10.enabled",
        ea: 0x0072B800,
        vals: [0x00000001; 7],
    },
    R633KpObs {
        label: "4A0B10.work",
        ea: 0x0072B700,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A0B10.buf",
        ea: 0x007C4B30,
        vals: [0x65766952; 7],
    },
    R633KpObs {
        label: "4A0B10.mode",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A26E0.page",
        ea: 0x00729398,
        vals: [0x00000005; 7],
    },
    R633KpObs {
        label: "4A26E0.level",
        ea: 0x007C4D04,
        vals: [0x00000002; 7],
    },
    R633KpObs {
        label: "4A26E0.sel",
        ea: 0x0072B848,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A26E0.sel_or",
        ea: 0x0072B84C,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A26E0.zero1",
        ea: 0x0072B878,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A26E0.zero2",
        ea: 0x0072B820,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A26E0.ti_a",
        ea: 0x0072B85C,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A26E0.ti_b",
        ea: 0x0072B868,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A26E0.ti_c",
        ea: 0x0072B86C,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A26E0.ti_d",
        ea: 0x0072B870,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4A26E0.ti_e",
        ea: 0x0072B874,
        vals: [0; 7],
    },
    R633KpObs {
        label: "442370.mode",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R633KpObs {
        label: "442370.sub",
        ea: 0x007C4BF4,
        vals: [0; 7],
    },
    R633KpObs {
        label: "470DE0.flag729284",
        ea: 0x00729284,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
        ],
    },
    R633KpObs {
        label: "470DE0.f0",
        ea: 0x007C3CF0,
        vals: [
            0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000061, 0x00000061,
        ],
    },
    R633KpObs {
        label: "470DE0.fc",
        ea: 0x007C3CFC,
        vals: [
            0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000061, 0x00000061,
        ],
    },
    R633KpObs {
        label: "470DE0.f2",
        ea: 0x005AEBF2,
        vals: [0x00010001; 7],
    },
    R633KpObs {
        label: "470DE0.fc0",
        ea: 0x005AEBFC,
        vals: [
            0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000061, 0x00000061,
        ],
    },
    R633KpObs {
        label: "470DE0.fc1",
        ea: 0x005AEC00,
        vals: [
            0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x0000007F, 0x00000061,
        ],
    },
    R633KpObs {
        label: "470DE0.mode",
        ea: 0x005CEA70,
        vals: [
            0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000001, 0x00000002,
        ],
    },
    R633KpObs {
        label: "470DE0.drive",
        ea: 0x005AEBF1,
        vals: [0x01000101; 7],
    },
    R633KpObs {
        label: "470DE0.pending",
        ea: 0x00689DE8,
        vals: [0; 7],
    },
    R633KpObs {
        label: "470DE0.run",
        ea: 0x00689DEC,
        vals: [0; 7],
    },
    R633KpObs {
        label: "470DE0.zero",
        ea: 0x00689DF8,
        vals: [0; 7],
    },
    R633KpObs {
        label: "48BF10.mode",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R633KpObs {
        label: "48BF10.table0",
        ea: 0x0068DB34,
        vals: [
            0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000006, 0x00000004,
        ],
    },
    R633KpObs {
        label: "48BF10.row1",
        ea: 0x0068DC4C,
        vals: [0x00000006; 7],
    },
    R633KpObs {
        label: "48BF10.blockA",
        ea: 0x007C3DC8,
        vals: [0x00000001; 7],
    },
    R633KpObs {
        label: "48BF10.blockB",
        ea: 0x007C3E28,
        vals: [0x00000001; 7],
    },
    R633KpObs {
        label: "48BF10.blockC",
        ea: 0x007C3D68,
        vals: [0x00000001; 7],
    },
    R633KpObs {
        label: "48BF10.src",
        ea: 0x00728B3C,
        vals: [0; 7],
    },
    R633KpObs {
        label: "48C220.mode",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R633KpObs {
        label: "48C220.ptr0",
        ea: 0x005B7C94,
        vals: [0x00596CDB; 7],
    },
    R633KpObs {
        label: "48C220.x0",
        ea: 0x005B7C98,
        vals: [0x0000002B; 7],
    },
    R633KpObs {
        label: "48C220.y0",
        ea: 0x005B7C9C,
        vals: [0; 7],
    },
    R633KpObs {
        label: "48C220.x3",
        ea: 0x005B7CBC,
        vals: [0x0000010D; 7],
    },
    R633KpObs {
        label: "48C220.y3",
        ea: 0x005B7CC0,
        vals: [0x000000C3; 7],
    },
    R633KpObs {
        label: "48C220.show0",
        ea: 0x00728C24,
        vals: [0; 7],
    },
    R633KpObs {
        label: "47C870.buf",
        ea: 0x007C3C6E,
        vals: [0; 7],
    },
    R633KpObs {
        label: "462DA0.a",
        ea: 0x007C4B80,
        vals: [0x00000001; 7],
    },
    R633KpObs {
        label: "462DA0.b",
        ea: 0x007C4CE0,
        vals: [0x00000001; 7],
    },
    R633KpObs {
        label: "4F2A20.count_word",
        ea: 0x00823F3A,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4F2A20.count",
        ea: 0x00823F3C,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4F2A20.entry0",
        ea: 0x00823F40,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4F2A20.tag0",
        ea: 0x00823F5C,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4648B0.ptr_a",
        ea: 0x005B25E0,
        vals: [0x0069E4FC; 7],
    },
    R633KpObs {
        label: "4648B0.ptr_b",
        ea: 0x005B25FC,
        vals: [0x0069E614; 7],
    },
    R633KpObs {
        label: "4648B0.ptr_c",
        ea: 0x005B266C,
        vals: [0x0069E09C; 7],
    },
    R633KpObs {
        label: "4648B0.mirror",
        ea: 0x008287C0,
        vals: [0x00000008; 7],
    },
    R633KpObs {
        label: "4648B0.unlock",
        ea: 0x00682310,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4648B0.text",
        ea: 0x00682308,
        vals: [0; 7],
    },
    R633KpObs {
        label: "4648B0.menu",
        ea: 0x007C4B80,
        vals: [0x00000001; 7],
    },
    R633KpObs {
        label: "4648B0.flag_a",
        ea: 0x0069E504,
        vals: [0x00000008; 7],
    },
    R633KpObs {
        label: "4648B0.flag_b",
        ea: 0x0069E61C,
        vals: [0x00000088; 7],
    },
    R633KpObs {
        label: "4648B0.flag_c",
        ea: 0x0069E0A4,
        vals: [0x00000040; 7],
    },
    R633KpObs {
        label: "41E3C0.table",
        ea: 0x0064F1A4,
        vals: [
            0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0x00000000, 0x0322702C,
        ],
    },
    R633KpObs {
        label: "4A2530.parity",
        ea: 0x0072B814,
        vals: [0; 7],
    },
];

pub fn r633kp_obs(label: &str) -> [u32; 7] {
    for o in R633KP_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// 514340 -- confirmation dialog
// ---------------------------------------------------------------------------

pub const R633KP_514340_CLEAR_SPAN: u32 = 1292;
pub const R633KP_514340_FLAG_OFF: u32 = 158;
pub const R633KP_514340_ITEM_OFF: u32 = 43;
pub const R633KP_514340_CHOICE_DEFAULT: u32 = 3;
pub const R633KP_514340_CHOICE_ALT: u32 = 2;
pub const R633KP_514340_CONFIRM_STYLE: i32 = 1;
pub const R633KP_514340_CONFIRM_BUTTONS: u32 = 2;
pub const R633KP_514340_CALLBACK: u32 = 0x0051_4870;

pub fn r633kp_514340_choice(flag: u8) -> u32 {
    if flag != 0 {
        R633KP_514340_CHOICE_ALT
    } else {
        R633KP_514340_CHOICE_DEFAULT
    }
}

pub fn r633kp_514340_confirm_style(prompt_flag: u32) -> i32 {
    if prompt_flag != 0 {
        R633KP_514340_CONFIRM_STYLE
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 56FD60 -- socket send loop
// ---------------------------------------------------------------------------

pub const R633KP_56FD60_SOCKET_OFF: u32 = 28;
pub const R633KP_56FD60_CB_OFF: u32 = 36;
pub const R633KP_56FD60_RUN_OFF: u32 = 40;
pub const R633KP_56FD60_BUSY_OFF: u32 = 42;
pub const R633KP_56FD60_HANDLE_OFF: u32 = 44;
pub const R633KP_56FD60_PEER_OFF: u32 = 54;
pub const R633KP_56FD60_QUEUE_OFF: u32 = 140;
pub const R633KP_56FD60_CURSOR_OFF: u32 = 196;
pub const R633KP_56FD60_NODE_ADDR_OFF: u32 = 4;
pub const R633KP_56FD60_NODE_KIND_OFF: u32 = 24;
pub const R633KP_56FD60_NODE_LEN_OFF: u32 = 36;
pub const R633KP_56FD60_NODE_DATA_OFF: u32 = 40;
pub const R633KP_56FD60_SOCKADDR_LEN: u32 = 16;
pub const R633KP_56FD60_CRITICAL: u32 = 0x005C_3A24;

pub fn r633kp_56fd60_use_name(kind: u32) -> bool {
    kind != 0
}

pub fn r633kp_56fd60_timer_fire(has_cb: bool, idle: bool) -> bool {
    has_cb && idle
}

pub fn r633kp_56fd60_send_len(node_len: u32) -> u32 {
    node_len
}

pub fn r633kp_56fd60_loop_again(run: u8) -> bool {
    run != 0
}

// ---------------------------------------------------------------------------
// 57BEDC / 57B9CC / 57AA64 / 57A30C -- resampler family (16.16 phase)
// ---------------------------------------------------------------------------

pub const R633KP_57BEDC_DBL_BITS: u64 = 0x3EEF_FF93_8D54_D68B;
pub const R633KP_57BEDC_DBL_LO: u32 = 0x8D54_D68B;
pub const R633KP_57BEDC_DBL_HI: u32 = 0x3EEF_FF93;
pub const R633KP_57BEDC_SAMPLE_BYTES: u32 = 4;
pub const R633KP_57BEDC_STATE_INDEX: u32 = 0;
pub const R633KP_57BEDC_STATE_PHASE: u32 = 4;
pub const R633KP_57BEDC_STATE_STEP: u32 = 8;
pub const R633KP_57BEDC_PREV_LEFT: u32 = 12;
pub const R633KP_57BEDC_PREV_RIGHT: u32 = 16;
pub const R633KP_57BEDC_LEFT_VALID: u32 = 20;
pub const R633KP_57BEDC_RIGHT_VALID: u32 = 21;

pub fn r633kp_57bedc_blend(phase: u32, lo: f32, hi: f32) -> f32 {
    let t = phase as f64 * f64::from_bits(R633KP_57BEDC_DBL_BITS);
    (t * hi as f64 + (1.0 - t) * lo as f64) as f32
}

pub fn r633kp_57bedc_advance(index: u32, phase: u32, step: u32) -> (u32, u32, bool) {
    let sum = phase.wrapping_add(step);
    (index.wrapping_add(sum >> 16), sum, sum < step)
}

pub fn r633kp_57bedc_push_words(left_valid: bool, right_valid: bool) -> u32 {
    u32::from(left_valid) + u32::from(right_valid)
}

pub const R633KP_57B9CC_DBL_BITS: u64 = R633KP_57BEDC_DBL_BITS;
pub const R633KP_57B9CC_DBL_LO: u32 = 0x8D54_D68B;
pub const R633KP_57B9CC_DBL_HI: u32 = 0x3EEF_FF93;
pub const R633KP_57B9CC_FRAME_BYTES: u32 = 8;
pub const R633KP_57B9CC_PREV_PAIR: u32 = 20;
pub const R633KP_57B9CC_PREV_FLOAT: u32 = 24;
pub const R633KP_57B9CC_SAVED_BYTE: u32 = 30;
pub const R633KP_57B9CC_PAIR_FLAG: u32 = 29;

pub fn r633kp_57b9cc_blend(phase: u32, lo0: f32, hi0: f32, lo1: f32, hi1: f32) -> (f32, f32) {
    let t = phase as f64 * f64::from_bits(R633KP_57B9CC_DBL_BITS);
    (
        (hi0 as f64 * t + lo0 as f64 * (1.0 - t)) as f32,
        (hi1 as f64 * t + lo1 as f64 * (1.0 - t)) as f32,
    )
}

pub fn r633kp_57b9cc_advance(index: u32, phase: u32, step: u32) -> (u32, u32, bool) {
    let sum = phase.wrapping_add(step);
    (index.wrapping_add(sum >> 16), sum, sum < step)
}

pub fn r633kp_57b9cc_resume(saved_byte: u8) -> u32 {
    saved_byte as u32
}

pub fn r633kp_57b9cc_push_bytes(pair_valid: bool) -> u32 {
    if pair_valid {
        2 * R633KP_57B9CC_FRAME_BYTES / 2
    } else {
        0
    }
}

pub const R633KP_57AA64_WORD_BYTES: u32 = 2;
pub const R633KP_57AA64_PREV_WORD: u32 = 12;
pub const R633KP_57AA64_NEXT_WORD: u32 = 14;
pub const R633KP_57AA64_PREV_VALID: u32 = 16;
pub const R633KP_57AA64_NEXT_VALID: u32 = 17;

pub fn r633kp_57aa64_blend(frac: u32, s0: i16, s1: i16) -> u16 {
    let a = ((s0 as i32 as u32).wrapping_mul(0xFFFFu32.wrapping_sub(frac)) >> 16) as u16;
    let b = ((s1 as i32 as u32).wrapping_mul(frac) >> 16) as u16;
    a.wrapping_add(b)
}

pub fn r633kp_57aa64_advance(index: u32, phase: u32, step: u32) -> (u32, u32, bool) {
    let sum = phase.wrapping_add(step);
    (index.wrapping_add(sum >> 16), sum, sum < step)
}

pub fn r633kp_57aa64_push_words(prev_valid: bool, next_valid: bool) -> u32 {
    u32::from(prev_valid) + u32::from(next_valid)
}

pub const R633KP_57A30C_SAMPLE_BYTES: u32 = 1;
pub const R633KP_57A30C_PREV_BYTE: u32 = 12;
pub const R633KP_57A30C_NEXT_BYTE: u32 = 13;
pub const R633KP_57A30C_PREV_VALID: u32 = 14;
pub const R633KP_57A30C_NEXT_VALID: u32 = 15;

pub fn r633kp_57a30c_blend(frac: u32, s0: i8, s1: i8) -> u8 {
    let a = (frac.wrapping_mul((s1 as i32 as u32) << 8) >> 16) as u16;
    let b = ((0xFFFFu32.wrapping_sub(frac)).wrapping_mul((s0 as i32 as u32) << 8) >> 16) as u16;
    (a.wrapping_add(b) >> 8) as u8
}

pub fn r633kp_57a30c_advance(index: u32, phase: u32, step: u32) -> (u32, u32, bool) {
    let sum = phase.wrapping_add(step);
    (index.wrapping_add(sum >> 16), sum, sum < step)
}

pub fn r633kp_57a30c_push_bytes(prev_valid: bool, next_valid: bool) -> u32 {
    u32::from(prev_valid) + u32::from(next_valid)
}

// ---------------------------------------------------------------------------
// 4E0980 / 4E0D30 -- descriptor builders (same base pointers, different tables)
// ---------------------------------------------------------------------------

pub const R633KP_4E_BASE_A: u32 = 0x0080_FF01;
pub const R633KP_4E_BASE_B: u32 = 0x007F_0001;
pub const R633KP_4E_CHANNEL_SHIFT: u32 = 28;

pub const R633KP_4E0980_SLOTS: [(u8, u32); 14] = [
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 2),
    (3, 0x102),
    (4, 0x902),
    (5, 0x0280_FF01),
    (6, 0x027F_0001),
    (7, 0xA02),
    (8, 0x302),
    (10, 0x502),
    (11, 0x402),
    (12, 0x802),
    (13, 0x057F_0001),
    (14, 0x0580_FF01),
];

pub const R633KP_4E0D30_SLOTS: [(u8, u32); 14] = [
    (0, 0x0080_FF01),
    (1, 0x007F_0001),
    (2, 0x017F_0001),
    (3, 0x2),
    (4, 0x0180_FF01),
    (5, 0x602),
    (6, 0x702),
    (7, 0x402),
    (8, 0x102),
    (9, 0x302),
    (10, 0x202),
    (12, 0x502),
    (13, 0x802),
    (14, 0x902),
];

pub fn r633kp_4e_slot(table: &[(u8, u32)], index: u8) -> Option<u32> {
    table.iter().find(|&&(i, _)| i == index).map(|&(_, v)| v)
}

pub fn r633kp_4e_value(base: u32, channel: u32) -> u32 {
    base.wrapping_add(channel.wrapping_mul(1u32 << R633KP_4E_CHANNEL_SHIFT))
}

// ---------------------------------------------------------------------------
// 47CC50 / 47C870 -- two menu confirmation actions
// ---------------------------------------------------------------------------

pub const R633KP_47CC50_MODE_AFTER: u32 = 2;
pub const R633KP_47CC50_WORD_AFTER: u32 = 0;
pub const R633KP_47CC50_RET_DONE: u32 = 5;

/// (return value if terminal, flag written, continue to the name/copy path)
pub fn r633kp_47cc50_step(action: u32, poll: u32) -> (u32, bool, bool) {
    if action == 1 {
        if poll > 0 {
            return (0, poll == 1, false);
        }
        return (0, false, true);
    }
    if action == 3 {
        return (0, true, false);
    }
    (0, false, false)
}

/// (return value, flag written) after the copy path succeeds (`copied_nonempty`).
pub fn r633kp_47cc50_finish(copied_nonempty: bool, service_ok: bool) -> (u32, bool) {
    if !copied_nonempty {
        (0, false)
    } else if service_ok {
        (R633KP_47CC50_RET_DONE, true)
    } else {
        (0, true)
    }
}

pub fn r633kp_47cc50_success_state() -> (u32, u32) {
    (R633KP_47CC50_WORD_AFTER, R633KP_47CC50_MODE_AFTER)
}

pub const R633KP_47C870_LOOP_LIMIT: u32 = 15;
pub const R633KP_47C870_RET_DONE: u32 = 5;

/// (return value if terminal, flag written, continue to the name path)
pub fn r633kp_47c870_step(action: u32, poll: u32) -> (u32, bool, bool) {
    if action == 3 {
        return (0, true, false);
    }
    if action != 1 {
        return (0, false, false);
    }
    if poll > 0 {
        return (0, poll == 1, false);
    }
    (0, false, true)
}

/// (492760 call count, return value); `reached` is the 47C200+4F1EF0 gate.
pub fn r633kp_47c870_run(reached: bool, final_ok: bool) -> (u32, u32) {
    if !reached {
        (0, 0)
    } else if final_ok {
        (R633KP_47C870_LOOP_LIMIT + 1, R633KP_47C870_RET_DONE)
    } else {
        (R633KP_47C870_LOOP_LIMIT, 0)
    }
}

// ---------------------------------------------------------------------------
// 4A0C30 / 4A0B10 -- login transitions (same flow, different call id)
// ---------------------------------------------------------------------------

pub const R633KP_4A0C30_CALL_ID: u32 = 769;
pub const R633KP_4A0B10_CALL_ID_OFF: u32 = 0;
pub const R633KP_4A0B10_CALL_ID_ON: u32 = 768;

/// (return value if terminal, flag written, continue to the copy/login path)
pub fn r633kp_4a0x30_step(action: u32, poll: u32, state: u32) -> (u32, bool, bool) {
    if action == 3 {
        return (2, true, false);
    }
    if action != 1 {
        return (0, false, false);
    }
    if poll == 1 {
        return (2, true, false);
    }
    if poll != 0 && state != 0 {
        return (0, false, false);
    }
    (0, false, true)
}

pub fn r633kp_4a0x30_finish(login_ok: bool, enabled: u32, login_ret: u32) -> u32 {
    if !login_ok || enabled == 0 {
        2
    } else {
        login_ret
    }
}

pub fn r633kp_4a0b10_call_id(mode: u32) -> u32 {
    if mode == 1 {
        R633KP_4A0B10_CALL_ID_ON
    } else {
        R633KP_4A0B10_CALL_ID_OFF
    }
}

// ---------------------------------------------------------------------------
// 4A26E0 -- comparison setup
// ---------------------------------------------------------------------------

pub const R633KP_4A26E0_PAGE_CUTOFF: u32 = 9;
pub const R633KP_4A26E0_LEVEL_CUTOFF: u32 = 5;
pub const R633KP_4A26E0_SUFFIX: &[u8] = b"compare.qfs";
pub const R633KP_4A26E0_SEL_OFF: u32 = 0;
pub const R633KP_4A26E0_SEL_OR_OFF: u32 = 4;

pub fn r633kp_4a26e0_flow(page: u32) -> bool {
    page != R633KP_4A26E0_PAGE_CUTOFF
}

/// (new 72B848, new 72B84C); page==9 leaves both unchanged.
pub fn r633kp_4a26e0_report(
    page: u32,
    level: u32,
    report: u32,
    sel: u32,
    sel_or: u32,
) -> (u32, u32) {
    if page == R633KP_4A26E0_PAGE_CUTOFF {
        return (sel, sel_or);
    }
    let s = if report != 0 { report } else { sel };
    let v = if level < R633KP_4A26E0_LEVEL_CUTOFF {
        s
    } else {
        level.saturating_sub(R633KP_4A26E0_LEVEL_CUTOFF)
    };
    (s, v)
}

pub fn r633kp_4a26e0_resets() -> (u32, u32) {
    (0, 0)
}

// ---------------------------------------------------------------------------
// 442370 -- car UI binding
// ---------------------------------------------------------------------------

pub const R633KP_442370_HIDE_FLAG_OFF: u32 = 8;
pub const R633KP_442370_TITLE_OFF: u32 = 88;
pub const R633KP_442370_HANDLER_OFF: u32 = 132;
pub const R633KP_442370_OBJ_HANDLER_OFF: u32 = 268;
pub const R633KP_442370_HIDE_BIT: u8 = 0x80;
pub const R633KP_442370_EDIT_BIT: u8 = 0x01;
pub const R633KP_442370_COLOR_HANDLER: u32 = 0x0044_2130;
pub const R633KP_442370_OBJ_HANDLER: u32 = 0x0054_13D0;
pub const R633KP_442370_EDIT_HANDLER: u32 = 0x0044_20D0;

pub fn r633kp_442370_title_alt(mode: u32) -> bool {
    mode == 1
}

pub fn r633kp_442370_edit_enabled(mode: u32, sub: u32) -> bool {
    mode > 1 || sub == 1 || sub == 2
}

// ---------------------------------------------------------------------------
// 470DE0 -- per-frame mode routing
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R633Kp470Call {
    Runtime(u32),
    Queue(u32),
}

pub const R633KP_470DE0_REDRAW_MSG: u32 = 10;
pub const R633KP_470DE0_QUEUE_MSG: u32 = 98;
pub const R633KP_470DE0_MODE_STOP: u32 = 3;

pub fn r633kp_470de0_route(flag: u32, cur: u32, next: u32, mode: u32, drive: u32) -> R633Kp470Call {
    if flag == 0 {
        R633Kp470Call::Runtime(cur)
    } else if mode != 0 || next == 0 {
        let v = if mode == R633KP_470DE0_MODE_STOP || drive == 0 {
            0
        } else {
            next
        };
        R633Kp470Call::Runtime(v)
    } else {
        R633Kp470Call::Queue(next)
    }
}

pub fn r633kp_470de0_mirror(enabled: bool, src: u32) -> Option<u32> {
    if enabled {
        Some(src)
    } else {
        None
    }
}

/// (replay 4200A0(...,1)?, call 470C80?)
pub fn r633kp_470de0_after_frame(flag: u32, pending: u32, active: u32) -> (bool, bool) {
    (flag == 0 && pending != 0, active != 0)
}

// ---------------------------------------------------------------------------
// 48BF10 -- effects / cancel option toggle
// ---------------------------------------------------------------------------

pub const R633KP_48BF10_ROW_DWORDS: u32 = 70;
pub const R633KP_48BF10_ROW_BYTES: u32 = 280;
pub const R633KP_48BF10_KIND_CANCEL: u32 = 6;
pub const R633KP_48BF10_BLOCK_BYTES: u32 = 96;
pub const R633KP_48BF10_BLOCK_A: u32 = 0x007C_3DC8;
pub const R633KP_48BF10_BLOCK_B: u32 = 0x007C_3E28;
pub const R633KP_48BF10_BLOCK_C: u32 = 0x007C_3D68;
pub const R633KP_48BF10_SRC_A: u32 = 0x0072_8B3C;
pub const R633KP_48BF10_SRC_B: u32 = 0x0072_8B9C;
pub const R633KP_48BF10_TEXT_OFF: u32 = 88;
pub const R633KP_48BF10_ROW_INDEX_OFFS: [u32; 2] = [22, 24];

pub fn r633kp_48bf10_row(index: u32) -> u32 {
    R633KP_48BF10_ROW_DWORDS * index
}

pub fn r633kp_48bf10_row_xy(x: u32, y: u32) -> u32 {
    R633KP_48BF10_ROW_DWORDS * (x + y)
}

pub fn r633kp_48bf10_take(kind: u32, has_text: bool) -> bool {
    kind == R633KP_48BF10_KIND_CANCEL && has_text
}

pub fn r633kp_48bf10_dest(mode: u32) -> (u32, u32) {
    if mode == 1 {
        (R633KP_48BF10_BLOCK_A, R633KP_48BF10_BLOCK_B)
    } else {
        (R633KP_48BF10_BLOCK_C, 0)
    }
}

// ---------------------------------------------------------------------------
// 48C220 -- 40 HUD item placements
// ---------------------------------------------------------------------------

pub const R633KP_48C220_N: usize = 40;
pub const R633KP_48C220_X_BIAS: u16 = 276;
pub const R633KP_48C220_Y_BIAS: u16 = 138;
pub const R633KP_48C220_HIDE_BIT: u8 = 0x80;
pub const R633KP_48C220_HELPER_MODE1: u32 = 0x0048_C800;
pub const R633KP_48C220_HELPER_MODE0: u32 = 0x0048_C330;
pub const R633KP_48C220_XS: [u16; 40] = [
    43, 43, 43, 269, 43, 43, 43, 217, 217, 269, 217, 217, 259, 259, 259, 259, 259, 259, 0, 0, 0, 0,
    0, 0, 275, 275, 100, 275, 275, 275, 0, 0, 0, 0, 102, 102, 259, 259, 259, 259,
];
pub const R633KP_48C220_YS: [u16; 40] = [
    0, 0, 0, 195, 120, 120, 120, 0, 0, 158, 120, 120, 0, 0, 0, 120, 120, 120, 0, 120, 0, 120, 228,
    228, 228, 228, 0, 177, 72, 192, 182, 216, 182, 216, 38, 122, 38, 38, 158, 158,
];
pub const R633KP_48C220_SHOW: [u32; 40] = [0; 40];

pub fn r633kp_48c220_place(i: usize) -> Option<(u16, u16)> {
    if i >= R633KP_48C220_N {
        return None;
    }
    Some((
        R633KP_48C220_XS[i].wrapping_add(R633KP_48C220_X_BIAS),
        R633KP_48C220_YS[i].wrapping_add(R633KP_48C220_Y_BIAS),
    ))
}

pub fn r633kp_48c220_helper(mode: u32) -> u32 {
    if mode == 1 {
        R633KP_48C220_HELPER_MODE1
    } else {
        R633KP_48C220_HELPER_MODE0
    }
}

pub fn r633kp_48c220_hidden(show_flag: u32) -> bool {
    show_flag != 1
}

pub fn r633kp_48c220_apply_flag(flags: u8, hidden: bool) -> u8 {
    if hidden {
        flags | R633KP_48C220_HIDE_BIT
    } else {
        flags & !R633KP_48C220_HIDE_BIT
    }
}

// ---------------------------------------------------------------------------
// 462DA0 -- boot dialog
// ---------------------------------------------------------------------------

pub const R633KP_462DA0_STAGE_A: u32 = 0x007C_4B80;
pub const R633KP_462DA0_STAGE_B: u32 = 0x007C_4CE0;

/// (return value, flag written)
pub fn r633kp_462da0(action: u32, poll: u32) -> (u32, bool) {
    match action {
        3 => (2, true),
        1 if poll == 0 => (3, true),
        1 => (2, poll == 1),
        _ => (0, false),
    }
}

// ---------------------------------------------------------------------------
// 4F2A20 -- bounded list add
// ---------------------------------------------------------------------------

pub const R633KP_4F2A20_MAX: u32 = 20;
pub const R633KP_4F2A20_STRIDE: u32 = 64;
pub const R633KP_4F2A20_COUNT_PTR: u32 = 0x0082_3F3A;
pub const R633KP_4F2A20_COUNT_WORD: u32 = 0x0082_3F3C;
pub const R633KP_4F2A20_ENTRIES: u32 = 0x0082_3F40;
pub const R633KP_4F2A20_TAGS: u32 = 0x0082_3F5C;
pub const R633KP_4F2A20_TAG_OFF: u32 = R633KP_4F2A20_TAGS - R633KP_4F2A20_ENTRIES;
pub const R633KP_4F2A20_TAG_BYTES: u32 = 4;
pub const R633KP_4F2A20_BLOB_OFF: u32 = 44;
pub const R633KP_4F2A20_BLOB_BYTES: u32 = 20;

/// `Some(new_count)` when accepted; `None` when full or duplicate/gate hit.
pub fn r633kp_4f2a20_add(count: u32, dup_or_gate: bool) -> Option<u32> {
    if count >= R633KP_4F2A20_MAX || dup_or_gate {
        None
    } else {
        Some(count + 1)
    }
}

pub fn r633kp_4f2a20_entry(count: u32) -> u32 {
    R633KP_4F2A20_ENTRIES.wrapping_add(R633KP_4F2A20_STRIDE.wrapping_mul(count))
}

// ---------------------------------------------------------------------------
// 4648B0 -- car buy-screen item toggles
// ---------------------------------------------------------------------------

pub const R633KP_4648B0_PTR_A: u32 = 0x005B_25E0;
pub const R633KP_4648B0_PTR_B: u32 = 0x005B_25FC;
pub const R633KP_4648B0_PTR_C: u32 = 0x005B_266C;
pub const R633KP_4648B0_FLAGS_OFF: u32 = 8;
pub const R633KP_4648B0_HANDLER_OFF: u32 = 132;
pub const R633KP_4648B0_OBJ_HANDLER_OFF: u32 = 268;
pub const R633KP_4648B0_HIDE_BIT: u8 = 0x80;
pub const R633KP_4648B0_MIRROR_ADDR: u32 = 0x0082_87C0;
pub const R633KP_4648B0_UNLOCK_ADDR: u32 = 0x0068_2310;
pub const R633KP_4648B0_TEXT_ADDR: u32 = 0x0068_2308;
pub const R633KP_4648B0_BUY_HANDLER: u32 = 0x0046_4670;
pub const R633KP_4648B0_COLOR_HANDLER: u32 = 0x0046_4550;
pub const R633KP_4648B0_OBJ_HANDLER: u32 = 0x0054_1270;
pub const R633KP_4648B0_MENU: u32 = 0x007C_4B80;

pub fn r633kp_4648b0_visible_swap(mirror_bit0: bool) -> (bool, bool) {
    if mirror_bit0 {
        (false, true)
    } else {
        (true, false)
    }
}

pub fn r633kp_4648b0_apply_flag(flags: u8, visible: bool) -> u8 {
    if visible {
        flags & !R633KP_4648B0_HIDE_BIT
    } else {
        flags | R633KP_4648B0_HIDE_BIT
    }
}

/// After setting bit 0x80, `unlock != 0` clears it again.
pub fn r633kp_4648b0_fade_hidden(unlock: u32) -> bool {
    unlock == 0
}

pub fn r633kp_4648b0_needs_text(v11: u32) -> bool {
    v11 == 0
}

// ---------------------------------------------------------------------------
// 41E3C0 -- table-driven base + direction
// ---------------------------------------------------------------------------

pub const R633KP_41E3C0_TABLE_PTR: u32 = 0x0064_F1A4;
pub const R633KP_41E3C0_STRIDE: u32 = 84;
pub const R633KP_41E3C0_POS_OFF: [u32; 3] = [0, 4, 8];
pub const R633KP_41E3C0_DIR_OFF: [u32; 3] = [36, 40, 44];
pub const R633KP_41E3C0_SAMPLE_POS_BITS: [u32; 3] = [0xBF66_E200, 0xBD4B_D000, 0x3FF3_C880];
pub const R633KP_41E3C0_SAMPLE_DIR_BITS: [u32; 3] = [0xBF1A_0000, 0x0000_0000, 0xBF48_0000];

pub fn r633kp_41e3c0_entry_offset(index: u32) -> u32 {
    R633KP_41E3C0_STRIDE.wrapping_mul(index)
}

pub fn r633kp_41e3c0_apply(base: [f32; 3], dir: [f32; 3], t: f32) -> [f32; 3] {
    [
        base[0] + dir[0] * t,
        base[1] + dir[1] * t,
        base[2] + dir[2] * t,
    ]
}

// ---------------------------------------------------------------------------
// 44DDD0 -- vehicle update step semantics
// ---------------------------------------------------------------------------

pub const R633KP_44DDD0_DONE_FLAG_OFF: u32 = 4;
pub const R633KP_44DDD0_A_OFF: u32 = 424;
pub const R633KP_44DDD0_B_OFF: u32 = 428;
pub const R633KP_44DDD0_F_OFF: u32 = 456;
pub const R633KP_44DDD0_TIMER_OFF: u32 = 1136;
pub const R633KP_44DDD0_GOAL_OFF: u32 = 2108;
pub const R633KP_44DDD0_MODE_OFF: u32 = 2304;
pub const R633KP_44DDD0_Q_OFF: u32 = 2348;
pub const R633KP_44DDD0_VEC_MASK: u32 = 0x7FFF_FFFF;
pub const R633KP_44DDD0_RESET_BYTES: u32 = 44;

pub fn r633kp_44ddd0_tick(timer: u32) -> u32 {
    timer.saturating_sub(1)
}

pub fn r633kp_44ddd0_has_orientation(a428: u32, b424: u32) -> bool {
    (a428 & R633KP_44DDD0_VEC_MASK) != 0 && b424 != 0
}

pub fn r633kp_44ddd0_active(byte4: u8) -> bool {
    byte4 != 0
}

pub fn r633kp_44ddd0_positive_mode(mode: i32) -> bool {
    mode > 0
}

// ---------------------------------------------------------------------------
// 4A2530 -- marquee wrap
// ---------------------------------------------------------------------------

pub const R633KP_4A2530_PARITY_ADDR: u32 = 0x0072_B814;
pub const R633KP_4A2530_X_WORD_OFF: u32 = 12;
pub const R633KP_4A2530_PAL_OFF: u32 = 13;
pub const R633KP_4A2530_WRAP: i32 = 1280;
pub const R633KP_4A2530_EDGE: i32 = 640;
pub const R633KP_4A2530_PAL_STEP: u8 = 5;

pub fn r633kp_4a2530_parity(v: u32) -> u32 {
    (v + 1) % 2
}

pub fn r633kp_4a2530_cutout(x: i16) -> i16 {
    let v = (x as i32 + 1) as i16;
    if v as i32 >= R633KP_4A2530_EDGE {
        (v as i32 - R633KP_4A2530_WRAP) as i16
    } else {
        v
    }
}

/// (new x, palette advance flag)
pub fn r633kp_4a2530_base(x: i16) -> (i16, bool) {
    let v = (x as i32 - 1) as i16;
    (v, v as i32 <= -R633KP_4A2530_EDGE)
}

// ---------------------------------------------------------------------------
// 587900 -- stream reader
// ---------------------------------------------------------------------------

pub const R633KP_587900_PTR_OFF: u32 = 0;
pub const R633KP_587900_AVAIL_OFF: u32 = 4;
pub const R633KP_587900_POS_OFF: u32 = 8;
pub const R633KP_587900_HANDLE_OFF: u32 = 12;
pub const R633KP_587900_SHIFT_FIELD: u32 = 14;
pub const R633KP_587900_COUNT_OFF: u32 = 18;

pub fn r633kp_587900_shift(field14: u32) -> u32 {
    (field14 >> 16) & 0xFF
}

pub fn r633kp_587900_bytes(field14: u32, items: u32) -> u32 {
    items.wrapping_shl(r633kp_587900_shift(field14))
}

pub fn r633kp_587900_needs_refill(pos: u32, avail: u32) -> bool {
    pos >= avail
}

/// (taken, still wanted) for one memcpy chunk; caller guarantees pos < avail.
pub fn r633kp_587900_take(avail: u32, pos: u32, want: u32) -> (u32, u32) {
    let left = avail.saturating_sub(pos);
    let take = left.min(want);
    (take, want - take)
}

pub fn r633kp_587900_zero_bytes(want: u32, field14: u32) -> u32 {
    r633kp_587900_bytes(field14, want)
}

// ---------------------------------------------------------------------------
// Tests: table-driven over the constants / dump observations above.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r633kp_obs(label)
    }

    fn all(label: &str, v: u32) {
        for x in obs(label) {
            assert_eq!(x, v, "{label}");
        }
    }

    #[test]
    fn r633kp_table_pins() {
        assert_eq!(R633KP_FUNCS.len(), 24);
        assert_eq!(R633KP_TOTAL_BYTES, 6455);
        assert_eq!(
            R633KP_FUNCS.iter().map(|f| f.size as u32).sum::<u32>(),
            R633KP_TOTAL_BYTES
        );
        assert_eq!(R633KP_DUMPS.len(), 7);
        assert_eq!(R633KP_OBS.len(), 81);
        for (i, a) in R633KP_FUNCS.iter().enumerate() {
            assert!(!a.sha256.is_empty() && a.sha256.len() == 64, "{}", a.name);
            assert!(!a.test.is_empty(), "{}", a.name);
            assert!(a.size >= 259 && a.size <= 280, "{}", a.name);
            for b in &R633KP_FUNCS[i + 1..] {
                assert_ne!(a.name, b.name);
                assert_ne!(a.ea, b.ea);
                assert_ne!(a.test, b.test);
            }
        }
        for (i, a) in R633KP_OBS.iter().enumerate() {
            for b in &R633KP_OBS[i + 1..] {
                assert_ne!(a.label, b.label);
            }
        }
    }

    #[test]
    fn r633kp_514340_handler() {
        all("514340.err_target", 0);
        all("514340.prompt_flag", 0);
        all("514340.prompt_buf", 0);
        all("514340.prompt_arg0", 0);
        all("514340.prompt_arg1", 0);
        all("514340.prompt_arg2", 0);
        assert_eq!(R633KP_514340_CLEAR_SPAN, 1292);
        assert_eq!(R633KP_514340_FLAG_OFF, 158);
        assert_eq!(R633KP_514340_ITEM_OFF, 43);
        assert_eq!(r633kp_514340_choice(0), 3);
        assert_eq!(r633kp_514340_choice(1), 2);
        assert_eq!(r633kp_514340_confirm_style(0), 0);
        assert_eq!(r633kp_514340_confirm_style(1), 1);
        assert_eq!(R633KP_514340_CONFIRM_BUTTONS, 2);
    }

    #[test]
    fn r633kp_56fd60_send_loop() {
        let c = obs("56FD60.critical");
        for v in c {
            assert_ne!(v, 0);
        }
        assert_eq!(
            c,
            [
                0x00B4_0FE0,
                0x001F_0FE0,
                0x001F_0FE0,
                0x028F_0FE0,
                0x001F_0FE0,
                0x00A8_0FE0,
                0x001F_0FE0
            ]
        );
        assert_eq!(R633KP_56FD60_CRITICAL, 0x005C_3A24);
        assert!(!r633kp_56fd60_use_name(0));
        assert!(r633kp_56fd60_use_name(1));
        assert!(r633kp_56fd60_timer_fire(true, true));
        assert!(!r633kp_56fd60_timer_fire(false, true));
        assert!(!r633kp_56fd60_timer_fire(true, false));
        assert_eq!(r633kp_56fd60_send_len(77), 77);
        assert!(r633kp_56fd60_loop_again(1));
        assert!(!r633kp_56fd60_loop_again(0));
        assert_eq!(R633KP_56FD60_NODE_DATA_OFF, 40);
        assert_eq!(R633KP_56FD60_NODE_LEN_OFF, 36);
        assert_eq!(R633KP_56FD60_SOCKADDR_LEN, 16);
        assert_eq!(R633KP_56FD60_NODE_KIND_OFF, 24);
        assert_eq!(R633KP_56FD60_SOCKET_OFF, 28);
        assert_eq!(R633KP_56FD60_RUN_OFF, 40);
        assert_eq!(R633KP_56FD60_BUSY_OFF, 42);
        assert_eq!(R633KP_56FD60_HANDLE_OFF, 44);
        assert_eq!(R633KP_56FD60_CURSOR_OFF, 196);
    }

    #[test]
    fn r633kp_57bedc_stereo_f32() {
        assert_eq!(obs("57BEDC.dbl_lo"), [R633KP_57BEDC_DBL_LO; 7]);
        assert_eq!(obs("57BEDC.dbl_hi"), [R633KP_57BEDC_DBL_HI; 7]);
        let d = f64::from_bits(((R633KP_57BEDC_DBL_HI as u64) << 32) | R633KP_57BEDC_DBL_LO as u64);
        assert!((d - 1.0 / 65536.0).abs() < 1e-8);
        assert_eq!(r633kp_57bedc_blend(0, 0.25, -0.5), 0.25);
        let near = r633kp_57bedc_blend(0xFFFF, 0.25, -0.5);
        assert!(near < 0.25 && near > -0.5);
        assert_eq!(
            r633kp_57bedc_advance(0, 0x8000, 0x1_8000),
            (2, 0x2_0000, false)
        );
        assert_eq!(
            r633kp_57bedc_advance(5, 0xFFFF_FF00, 0x200),
            (5, 0x100, true)
        );
        assert_eq!(r633kp_57bedc_push_words(true, true), 2);
        assert_eq!(r633kp_57bedc_push_words(true, false), 1);
        assert_eq!(r633kp_57bedc_push_words(false, false), 0);
        assert_eq!(R633KP_57BEDC_SAMPLE_BYTES, 4);
    }

    #[test]
    fn r633kp_57a30c_stereo_u8() {
        assert_eq!(r633kp_57a30c_blend(0, 64, -64), 63);
        assert_eq!(r633kp_57a30c_blend(0x8000, 64, -64), 0xFF);
        assert_eq!(r633kp_57a30c_blend(0xFFFF, 64, -64), 0xC0);
        assert_eq!(
            r633kp_57a30c_advance(0, 0x8000, 0x1_8000),
            (2, 0x2_0000, false)
        );
        assert_eq!(
            r633kp_57a30c_advance(5, 0xFFFF_FF00, 0x200),
            (5, 0x100, true)
        );
        assert_eq!(r633kp_57a30c_push_bytes(true, true), 2);
        assert_eq!(r633kp_57a30c_push_bytes(false, true), 1);
        assert_eq!(R633KP_57A30C_SAMPLE_BYTES, 1);
        assert_eq!(R633KP_57A30C_PREV_BYTE, 12);
        assert_eq!(R633KP_57A30C_NEXT_BYTE, 13);
    }

    #[test]
    fn r633kp_57b9cc_stereo_pair() {
        assert_eq!(obs("57B9CC.dbl_lo"), [R633KP_57B9CC_DBL_LO; 7]);
        assert_eq!(obs("57B9CC.dbl_hi"), [R633KP_57B9CC_DBL_HI; 7]);
        let (a, b) = r633kp_57b9cc_blend(0, 0.25, -0.5, 1.5, 2.5);
        assert_eq!(a, 0.25);
        assert_eq!(b, 1.5);
        let (a, b) = r633kp_57b9cc_blend(0xFFFF, 0.25, -0.5, 1.5, 2.5);
        assert!(a < 0.25 && a > -0.5);
        assert!(b > 1.5 && b < 2.5);
        assert_eq!(
            r633kp_57b9cc_advance(0, 0x8000, 0x1_8000),
            (2, 0x2_0000, false)
        );
        assert_eq!(
            r633kp_57b9cc_advance(5, 0xFFFF_FF00, 0x200),
            (5, 0x100, true)
        );
        assert_eq!(r633kp_57b9cc_resume(37), 37);
        assert_eq!(r633kp_57b9cc_push_bytes(true), 8);
        assert_eq!(r633kp_57b9cc_push_bytes(false), 0);
        assert_eq!(R633KP_57B9CC_SAVED_BYTE, 30);
    }

    #[test]
    fn r633kp_4e0980_descriptor() {
        assert_eq!(R633KP_4E0980_SLOTS.len(), 14);
        for &(i, base) in &R633KP_4E0980_SLOTS {
            assert_eq!(r633kp_4e_slot(&R633KP_4E0980_SLOTS, i), Some(base));
            assert_eq!(r633kp_4e_value(base, 0), base);
            assert_eq!(r633kp_4e_value(base, 1), base.wrapping_add(0x1000_0000));
            assert_eq!(r633kp_4e_value(base, 2), base.wrapping_add(0x2000_0000));
        }
        assert_eq!(r633kp_4e_slot(&R633KP_4E0980_SLOTS, 9), None);
        assert_eq!(
            r633kp_4e_slot(&R633KP_4E0980_SLOTS, 0),
            Some(R633KP_4E_BASE_A)
        );
        assert_eq!(
            r633kp_4e_slot(&R633KP_4E0980_SLOTS, 1),
            Some(R633KP_4E_BASE_B)
        );
        assert_eq!(r633kp_4e_slot(&R633KP_4E0980_SLOTS, 2), Some(0x2));
        assert_eq!(r633kp_4e_slot(&R633KP_4E0980_SLOTS, 5), Some(0x0280_FF01));
        assert_eq!(r633kp_4e_slot(&R633KP_4E0980_SLOTS, 14), Some(0x0580_FF01));
        assert_eq!(r633kp_4e_value(0x0280_FF01, 1), 0x1280_FF01);
    }

    #[test]
    fn r633kp_4e0d30_descriptor() {
        assert_eq!(R633KP_4E0D30_SLOTS.len(), 14);
        for &(i, base) in &R633KP_4E0D30_SLOTS {
            assert_eq!(r633kp_4e_slot(&R633KP_4E0D30_SLOTS, i), Some(base));
            assert_eq!(r633kp_4e_value(base, 1), base.wrapping_add(0x1000_0000));
        }
        assert_eq!(r633kp_4e_slot(&R633KP_4E0D30_SLOTS, 11), None);
        assert_eq!(r633kp_4e_slot(&R633KP_4E0D30_SLOTS, 2), Some(0x017F_0001));
        assert_eq!(r633kp_4e_slot(&R633KP_4E0D30_SLOTS, 4), Some(0x0180_FF01));
        assert_eq!(r633kp_4e_slot(&R633KP_4E0D30_SLOTS, 10), Some(0x202));
        assert_eq!(r633kp_4e_slot(&R633KP_4E0D30_SLOTS, 14), Some(0x902));
        assert_eq!(r633kp_4e_value(0x017F_0001, 1), 0x117F_0001);
    }

    #[test]
    fn r633kp_47cc50_poll() {
        all("47CC50.mode", 0);
        all("47CC50.word", 1);
        all("47CC50.buf", 0);
        assert_eq!(r633kp_47cc50_step(1, 0), (0, false, true));
        assert_eq!(r633kp_47cc50_step(1, 1), (0, true, false));
        assert_eq!(r633kp_47cc50_step(1, 7), (0, false, false));
        assert_eq!(r633kp_47cc50_step(3, 0), (0, true, false));
        assert_eq!(r633kp_47cc50_step(3, 9), (0, true, false));
        assert_eq!(r633kp_47cc50_step(0, 5), (0, false, false));
        assert_eq!(r633kp_47cc50_finish(false, true), (0, false));
        assert_eq!(r633kp_47cc50_finish(true, true), (5, true));
        assert_eq!(r633kp_47cc50_finish(true, false), (0, true));
        assert_eq!(r633kp_47cc50_success_state(), (0, 2));
    }

    #[test]
    fn r633kp_4a0c30_login() {
        all("4A0C30.state", 0);
        all("4A0C30.enabled", 1);
        all("4A0C30.work", 0);
        all("4A0C30.buf", 0);
        all("4A0C30.mode", 0);
        assert_eq!(r633kp_4a0x30_step(3, 9, 9), (2, true, false));
        assert_eq!(r633kp_4a0x30_step(0, 0, 0), (0, false, false));
        assert_eq!(r633kp_4a0x30_step(1, 1, 0), (2, true, false));
        assert_eq!(r633kp_4a0x30_step(1, 7, 1), (0, false, false));
        assert_eq!(r633kp_4a0x30_step(1, 7, 0), (0, false, true));
        assert_eq!(r633kp_4a0x30_step(1, 0, 0), (0, false, true));
        assert_eq!(r633kp_4a0x30_finish(false, 1, 9), 2);
        assert_eq!(r633kp_4a0x30_finish(true, 0, 9), 2);
        assert_eq!(r633kp_4a0x30_finish(true, 1, 7), 7);
        assert_eq!(R633KP_4A0C30_CALL_ID, 769);
    }

    #[test]
    fn r633kp_4a26e0_compare_setup() {
        all("4A26E0.page", 5);
        all("4A26E0.level", 2);
        all("4A26E0.sel", 0);
        all("4A26E0.sel_or", 0);
        all("4A26E0.zero1", 0);
        all("4A26E0.zero2", 0);
        all("4A26E0.ti_a", 0);
        all("4A26E0.ti_b", 0);
        all("4A26E0.ti_c", 0);
        all("4A26E0.ti_d", 0);
        all("4A26E0.ti_e", 0);
        assert_eq!(r633kp_4a26e0_report(5, 2, 0, 0, 0), (0, 0));
        assert_eq!(r633kp_4a26e0_report(9, 2, 7, 3, 4), (3, 4));
        assert_eq!(r633kp_4a26e0_report(5, 2, 7, 0, 0), (7, 7));
        assert_eq!(r633kp_4a26e0_report(5, 7, 7, 0, 0), (7, 2));
        assert_eq!(r633kp_4a26e0_report(5, 2, 0, 3, 0), (3, 3));
        assert!(r633kp_4a26e0_flow(5));
        assert!(!r633kp_4a26e0_flow(9));
        assert_eq!(r633kp_4a26e0_resets(), (0, 0));
        assert_eq!(R633KP_4A26E0_SUFFIX, &b"compare.qfs"[..]);
    }

    #[test]
    fn r633kp_442370_ui_bind() {
        all("442370.mode", 0);
        all("442370.sub", 0);
        assert!(!r633kp_442370_title_alt(0));
        assert!(r633kp_442370_title_alt(1));
        assert!(!r633kp_442370_edit_enabled(0, 0));
        assert!(r633kp_442370_edit_enabled(1, 1));
        assert!(r633kp_442370_edit_enabled(1, 2));
        assert!(!r633kp_442370_edit_enabled(1, 3));
        assert!(r633kp_442370_edit_enabled(2, 0));
        assert_eq!(R633KP_442370_HIDE_BIT, 0x80);
        assert_eq!(R633KP_442370_EDIT_BIT, 0x01);
        assert_eq!(R633KP_442370_TITLE_OFF, 88);
        assert_eq!(R633KP_442370_HANDLER_OFF, 132);
        assert_eq!(R633KP_442370_OBJ_HANDLER_OFF, 268);
    }

    #[test]
    fn r633kp_470de0_frame() {
        let flag = obs("470DE0.flag729284");
        let cur = obs("470DE0.f0");
        let next = obs("470DE0.fc");
        let mode = obs("470DE0.mode");
        let drive = obs("470DE0.drive");
        let expect = [100u32, 100, 100, 100, 100, 97, 97];
        for i in 0..7 {
            let got = r633kp_470de0_route(flag[i], cur[i], next[i], mode[i], drive[i] & 0xFF);
            assert_eq!(got, R633Kp470Call::Runtime(expect[i]));
        }
        assert_eq!(
            r633kp_470de0_route(1, 100, 0, 0, 1),
            R633Kp470Call::Runtime(0)
        );
        assert_eq!(
            r633kp_470de0_route(1, 100, 100, 0, 1),
            R633Kp470Call::Queue(100)
        );
        assert_eq!(
            r633kp_470de0_route(1, 100, 100, 3, 1),
            R633Kp470Call::Runtime(0)
        );
        assert_eq!(
            r633kp_470de0_route(1, 100, 100, 2, 0),
            R633Kp470Call::Runtime(0)
        );
        assert_eq!(
            r633kp_470de0_route(1, 100, 100, 2, 1),
            R633Kp470Call::Runtime(100)
        );
        let f2 = obs("470DE0.f2");
        let fc0 = obs("470DE0.fc0");
        let fc1 = obs("470DE0.fc1");
        for i in 0..7 {
            assert_eq!(
                r633kp_470de0_mirror((f2[i] & 0xFF) != 0, fc0[i]),
                Some(fc0[i])
            );
            assert_eq!(
                r633kp_470de0_mirror((f2[i] & 0xFF) != 0, fc1[i]),
                Some(fc1[i])
            );
        }
        assert_eq!(r633kp_470de0_mirror(false, 5), None);
        assert_eq!(r633kp_470de0_after_frame(0, 5, 4), (true, true));
        assert_eq!(r633kp_470de0_after_frame(1, 5, 0), (false, false));
        all("470DE0.pending", 0);
        all("470DE0.run", 0);
        all("470DE0.zero", 0);
    }

    #[test]
    fn r633kp_48bf10_effects() {
        all("48BF10.mode", 0);
        let t0 = obs("48BF10.table0");
        assert_eq!(t0, [4, 4, 4, 4, 4, 6, 4]);
        all("48BF10.row1", 6);
        all("48BF10.blockA", 1);
        all("48BF10.blockB", 1);
        all("48BF10.blockC", 1);
        all("48BF10.src", 0);
        assert_eq!(r633kp_48bf10_row(1), 70);
        assert_eq!(r633kp_48bf10_row_xy(1, 0), 70);
        assert_eq!(r633kp_48bf10_row_xy(0, 1), 70);
        assert_eq!(R633KP_48BF10_ROW_BYTES, 4 * R633KP_48BF10_ROW_DWORDS);
        assert!(r633kp_48bf10_take(6, true));
        assert!(!r633kp_48bf10_take(4, true));
        assert!(!r633kp_48bf10_take(6, false));
        assert_eq!(r633kp_48bf10_dest(1), (0x007C_3DC8, 0x007C_3E28));
        assert_eq!(r633kp_48bf10_dest(0), (0x007C_3D68, 0));
        assert_eq!(R633KP_48BF10_BLOCK_BYTES, 96);
        assert_eq!(R633KP_48BF10_TEXT_OFF, 88);
    }

    #[test]
    fn r633kp_48c220_hud_items() {
        all("48C220.mode", 0);
        all("48C220.ptr0", 0x0059_6CDB);
        all("48C220.x0", 43);
        all("48C220.y0", 0);
        all("48C220.x3", 269);
        all("48C220.y3", 195);
        all("48C220.show0", 0);
        assert_eq!(R633KP_48C220_XS.len(), R633KP_48C220_N);
        assert_eq!(R633KP_48C220_YS.len(), R633KP_48C220_N);
        assert_eq!(R633KP_48C220_SHOW.len(), R633KP_48C220_N);
        assert_eq!(r633kp_48c220_place(0), Some((319, 138)));
        assert_eq!(r633kp_48c220_place(3), Some((545, 333)));
        assert_eq!(r633kp_48c220_place(40), None);
        for i in 0..R633KP_48C220_N {
            let (x, y) = r633kp_48c220_place(i).unwrap();
            assert_eq!(x, R633KP_48C220_XS[i] + 276);
            assert_eq!(y, R633KP_48C220_YS[i] + 138);
            assert!(r633kp_48c220_hidden(R633KP_48C220_SHOW[i]));
            assert_eq!(r633kp_48c220_apply_flag(0x08, true), 0x88);
        }
        assert!(!r633kp_48c220_hidden(1));
        assert_eq!(r633kp_48c220_apply_flag(0x88, false), 0x08);
        assert_eq!(r633kp_48c220_helper(1), 0x0048_C800);
        assert_eq!(r633kp_48c220_helper(0), 0x0048_C330);
    }

    #[test]
    fn r633kp_47c870_poll() {
        all("47C870.buf", 0);
        assert_eq!(r633kp_47c870_step(3, 0), (0, true, false));
        assert_eq!(r633kp_47c870_step(0, 0), (0, false, false));
        assert_eq!(r633kp_47c870_step(1, 0), (0, false, true));
        assert_eq!(r633kp_47c870_step(1, 1), (0, true, false));
        assert_eq!(r633kp_47c870_step(1, 9), (0, false, false));
        assert_eq!(r633kp_47c870_run(false, true), (0, 0));
        assert_eq!(r633kp_47c870_run(true, false), (15, 0));
        assert_eq!(r633kp_47c870_run(true, true), (16, 5));
    }

    #[test]
    fn r633kp_462da0_boot() {
        all("462DA0.a", 1);
        all("462DA0.b", 1);
        assert_eq!(r633kp_462da0(0, 0), (0, false));
        assert_eq!(r633kp_462da0(3, 99), (2, true));
        assert_eq!(r633kp_462da0(1, 1), (2, true));
        assert_eq!(r633kp_462da0(1, 7), (2, false));
        assert_eq!(r633kp_462da0(1, 0), (3, true));
    }

    #[test]
    fn r633kp_4f2a20_list_add() {
        let cw = obs("4F2A20.count_word");
        let c = obs("4F2A20.count");
        for i in 0..7 {
            assert_eq!(cw[i] >> 16, c[i] & 0xFFFF);
            assert_eq!(cw[i] >> 16, 0);
        }
        all("4F2A20.entry0", 0);
        all("4F2A20.tag0", 0);
        assert_eq!(r633kp_4f2a20_add(0, false), Some(1));
        assert_eq!(r633kp_4f2a20_add(0, true), None);
        assert_eq!(r633kp_4f2a20_add(19, false), Some(20));
        assert_eq!(r633kp_4f2a20_add(20, false), None);
        assert_eq!(r633kp_4f2a20_entry(0), 0x0082_3F40);
        assert_eq!(r633kp_4f2a20_entry(19), 0x0082_3F40 + 64 * 19);
        assert_eq!(R633KP_4F2A20_TAG_OFF, 28);
        assert_eq!(R633KP_4F2A20_BLOB_OFF, 44);
        assert_eq!(R633KP_4F2A20_TAG_BYTES, 4);
        assert_eq!(R633KP_4F2A20_BLOB_BYTES, 20);
    }

    #[test]
    fn r633kp_4648b0_buy_screen() {
        all("4648B0.ptr_a", 0x0069_E4FC);
        all("4648B0.ptr_b", 0x0069_E614);
        all("4648B0.ptr_c", 0x0069_E09C);
        all("4648B0.mirror", 8);
        all("4648B0.unlock", 0);
        all("4648B0.text", 0);
        all("4648B0.menu", 1);
        all("4648B0.flag_a", 8);
        all("4648B0.flag_b", 0x88);
        all("4648B0.flag_c", 0x40);
        assert_eq!(r633kp_4648b0_visible_swap(false), (true, false));
        assert_eq!(r633kp_4648b0_visible_swap(true), (false, true));
        assert_eq!(r633kp_4648b0_apply_flag(8, true), 8);
        assert_eq!(r633kp_4648b0_apply_flag(0x88, false), 0x88);
        assert_eq!(r633kp_4648b0_apply_flag(0, false), 0x80);
        assert_eq!(r633kp_4648b0_apply_flag(0x80, true), 0);
        assert!(r633kp_4648b0_fade_hidden(0));
        assert!(!r633kp_4648b0_fade_hidden(1));
        assert!(r633kp_4648b0_needs_text(0));
        assert!(!r633kp_4648b0_needs_text(1));
        assert_eq!(R633KP_4648B0_FLAGS_OFF, 8);
        assert_eq!(R633KP_4648B0_OBJ_HANDLER_OFF, 268);
    }

    #[test]
    fn r633kp_41e3c0_base_direction() {
        let t = obs("41E3C0.table");
        assert_eq!(t[5], 0);
        for i in 0..7 {
            if i != 5 {
                assert_ne!(t[i], 0);
            }
        }
        assert_eq!(R633KP_41E3C0_STRIDE, 84);
        assert_eq!(r633kp_41e3c0_entry_offset(2), 168);
        let base = [
            f32::from_bits(R633KP_41E3C0_SAMPLE_POS_BITS[0]),
            f32::from_bits(R633KP_41E3C0_SAMPLE_POS_BITS[1]),
            f32::from_bits(R633KP_41E3C0_SAMPLE_POS_BITS[2]),
        ];
        let dir = [
            f32::from_bits(R633KP_41E3C0_SAMPLE_DIR_BITS[0]),
            f32::from_bits(R633KP_41E3C0_SAMPLE_DIR_BITS[1]),
            f32::from_bits(R633KP_41E3C0_SAMPLE_DIR_BITS[2]),
        ];
        assert_eq!(base[0].to_bits(), 0xBF66_E200);
        assert_eq!(base[1].to_bits(), 0xBD4B_D000);
        assert_eq!(base[2].to_bits(), 0x3FF3_C880);
        assert_eq!(dir[0].to_bits(), 0xBF1A_0000);
        assert_eq!(dir[1].to_bits(), 0);
        assert_eq!(dir[2].to_bits(), 0xBF48_0000);
        assert_eq!(r633kp_41e3c0_apply(base, dir, 0.0), base);
        let out = r633kp_41e3c0_apply(base, dir, 1.0);
        assert!((out[0] - (-1.503_448_5)).abs() < 1e-6);
        assert!((out[1] - (-0.049_758_911)).abs() < 1e-7);
        assert!((out[2] - 1.123_306_3).abs() < 1e-6);
        assert_eq!(R633KP_41E3C0_POS_OFF, [0, 4, 8]);
        assert_eq!(R633KP_41E3C0_DIR_OFF, [36, 40, 44]);
    }

    #[test]
    fn r633kp_44ddd0_step() {
        assert_eq!(r633kp_44ddd0_tick(0), 0);
        assert_eq!(r633kp_44ddd0_tick(3), 2);
        assert!(!r633kp_44ddd0_has_orientation(0x8000_0000, 1));
        assert!(r633kp_44ddd0_has_orientation(0x4000_0000, 1));
        assert!(!r633kp_44ddd0_has_orientation(0x4000_0000, 0));
        assert!(r633kp_44ddd0_active(1));
        assert!(!r633kp_44ddd0_active(0));
        assert!(r633kp_44ddd0_positive_mode(1));
        assert!(!r633kp_44ddd0_positive_mode(0));
        assert!(!r633kp_44ddd0_positive_mode(-1));
        assert_eq!(R633KP_44DDD0_VEC_MASK, 0x7FFF_FFFF);
        assert_eq!(R633KP_44DDD0_RESET_BYTES, 44);
        assert_eq!(R633KP_44DDD0_GOAL_OFF, 2108);
        assert_eq!(R633KP_44DDD0_TIMER_OFF, 1136);
        assert_eq!(R633KP_44DDD0_MODE_OFF, 2304);
        assert_eq!(R633KP_44DDD0_Q_OFF, 2348);
    }

    #[test]
    fn r633kp_4a2530_marquee() {
        all("4A2530.parity", 0);
        assert_eq!(r633kp_4a2530_parity(0), 1);
        assert_eq!(r633kp_4a2530_parity(1), 0);
        assert_eq!(r633kp_4a2530_cutout(0), 1);
        assert_eq!(r633kp_4a2530_cutout(638), 639);
        assert_eq!(r633kp_4a2530_cutout(639), -640);
        assert_eq!(r633kp_4a2530_cutout(-1), 0);
        assert_eq!(r633kp_4a2530_base(0), (-1, false));
        assert_eq!(r633kp_4a2530_base(-638), (-639, false));
        assert_eq!(r633kp_4a2530_base(-639), (-640, true));
        assert_eq!(r633kp_4a2530_base(-640), (-641, true));
        assert_eq!(R633KP_4A2530_EDGE, 640);
        assert_eq!(R633KP_4A2530_WRAP, 1280);
        assert_eq!(R633KP_4A2530_PAL_STEP, 5);
        assert_eq!(R633KP_4A2530_X_WORD_OFF, 12);
        assert_eq!(R633KP_4A2530_PAL_OFF, 13);
    }

    #[test]
    fn r633kp_57aa64_stereo_u16() {
        assert_eq!(r633kp_57aa64_blend(0, 1000, 2000), 999);
        assert_eq!(r633kp_57aa64_blend(0x8000, 0, 1000), 500);
        assert_eq!(r633kp_57aa64_blend(0xFFFF, 1000, 2000), 1999);
        assert_eq!(
            r633kp_57aa64_advance(0, 0x8000, 0x1_8000),
            (2, 0x2_0000, false)
        );
        assert_eq!(
            r633kp_57aa64_advance(5, 0xFFFF_FF00, 0x200),
            (5, 0x100, true)
        );
        assert_eq!(r633kp_57aa64_push_words(true, true), 2);
        assert_eq!(r633kp_57aa64_push_words(false, true), 1);
        assert_eq!(R633KP_57AA64_WORD_BYTES, 2);
        assert_eq!(R633KP_57AA64_PREV_WORD, 12);
        assert_eq!(R633KP_57AA64_NEXT_WORD, 14);
    }

    #[test]
    fn r633kp_4a0b10_login() {
        all("4A0B10.state", 0);
        all("4A0B10.enabled", 1);
        all("4A0B10.work", 0);
        all("4A0B10.buf", 0x6576_6952);
        all("4A0B10.mode", 0);
        assert_eq!(r633kp_4a0x30_step(3, 9, 9), (2, true, false));
        assert_eq!(r633kp_4a0x30_step(0, 0, 0), (0, false, false));
        assert_eq!(r633kp_4a0x30_step(1, 1, 0), (2, true, false));
        assert_eq!(r633kp_4a0x30_step(1, 7, 1), (0, false, false));
        assert_eq!(r633kp_4a0x30_step(1, 0, 0), (0, false, true));
        assert_eq!(r633kp_4a0x30_finish(false, 1, 9), 2);
        assert_eq!(r633kp_4a0x30_finish(true, 0, 9), 2);
        assert_eq!(r633kp_4a0x30_finish(true, 1, 7), 7);
        assert_eq!(r633kp_4a0b10_call_id(0), 0);
        assert_eq!(r633kp_4a0b10_call_id(1), 768);
        assert_eq!(r633kp_4a0b10_call_id(2), 0);
    }

    #[test]
    fn r633kp_587900_stream_read() {
        assert_eq!(r633kp_587900_shift(0), 0);
        assert_eq!(r633kp_587900_shift(0x0002_0000), 2);
        assert_eq!(r633kp_587900_bytes(0, 5), 5);
        assert_eq!(r633kp_587900_bytes(0x0002_0000, 5), 20);
        assert!(r633kp_587900_needs_refill(4, 4));
        assert!(!r633kp_587900_needs_refill(3, 4));
        assert_eq!(r633kp_587900_take(10, 7, 5), (3, 2));
        assert_eq!(r633kp_587900_take(4, 0, 5), (4, 1));
        assert_eq!(r633kp_587900_take(10, 0, 5), (5, 0));
        assert_eq!(r633kp_587900_zero_bytes(4, 0x0002_0000), 16);
        assert_eq!(R633KP_587900_PTR_OFF, 0);
        assert_eq!(R633KP_587900_AVAIL_OFF, 4);
        assert_eq!(R633KP_587900_POS_OFF, 8);
        assert_eq!(R633KP_587900_HANDLE_OFF, 12);
        assert_eq!(R633KP_587900_SHIFT_FIELD, 14);
        assert_eq!(R633KP_587900_COUNT_OFF, 18);
    }
}
