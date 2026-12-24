//! Round 633 Batch KQ -- dump-numeric alignment of 24 functions (281..311 B, callers=0).
//!
//! Evidence is limited to the Hex-Rays body (`re/decompiled/all/`), byte-pinned code in
//! the seven sparse, ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`, `kit.row(...)`, `kit.write_ledger(...)`; never
//! raw VA indexing), and the state extracts in `docs/data/pairfinal_state.json` /
//! `docs/data/gstate_frame1435_state.json`.
//!
//! All twenty-four code ranges are byte-identical in 7/7 dumps (7097 bytes total).  The
//! const tables below are the dumped globals/immediates that drive the models; `R633KQ_OBS`
//! holds the observed dword in each of the seven dumps in `R633KQ_DUMPS` order.  The tests
//! are table-driven over those constants.

#![allow(dead_code)]

pub const R633KQ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R633KqFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R633KQ_FUNCS: [R633KqFn; 24] = [
    R633KqFn {
        name: "sub_4F7040",
        ea: 0x004F_7040,
        size: 281,
        sha256: "4ba249f5faf94f2a2366afab317d8920dd28fae09b3850016461d3a08dd7f213",
        fnv64: 0xA95214CCBB925AA5,
        semantic: "chase camera (mode 2/6): pos += (target-pos)*double0.015625 for x,y,z; 5470C0 norm helper chain; 5073F0(0.06f, a1+52); 5076B0; other modes 4F7020",
        test: "r633kq_4f7040_model",
    },
    R633KqFn {
        name: "sub_4E1130",
        ea: 0x004E_1130,
        size: 285,
        sha256: "3b8a19034b0eb170882dea31cc036f03ca293e3fb89cead9c3f0feb35936f48d",
        fnv64: 0xF70CE52A39A23658,
        semantic: "dialog labels for slot a2: 4E04D0(a1,tbl,a3,a2!=0); if 7C3EC8[34*slot]!=0 tbl[0..1]=0x80FF01/0x7F0001 + 0x10000000*slot; v7=base+0x17F0001 else base+2; v8=base+0x180FF01 else base+0x102; v10=base+2,v11=base+0x102; byte7C3EC0[136*slot]&8 -> v9=base+0x302; &4 -> v12=base+0x202; 4E0450(a1, v3, slot!=0)",
        test: "r633kq_4e1130_model",
    },
    R633KqFn {
        name: "fn",
        ea: 0x0054_E0E0,
        size: 285,
        sha256: "a89771d9ac946349660b9d928653ae43890a1fc5398b9951bb1372ed7381e7ed",
        fnv64: 0x4A003D11652B0BEC,
        semantic: "keyboard hook (code 0, 9ED64C!=0): if modgate 5C4338 && lParam bit29: 9->15, 27->1, ctrl+32->57 else chain; else ctrl down: 27->1 else chain; else 91/92/93/44 pass through; 5C433C callback overrides handled flag; handled -> return 1 else CallNextHookEx",
        test: "r633kq_fn_model",
    },
    R633KqFn {
        name: "sub_464A10",
        ea: 0x0046_4A10,
        size: 287,
        sha256: "387ed674d4f6660c1b1c44b16014b72a84c60a98d2c3a388ad4cb48ad2eff31a",
        fnv64: 0x728D7BD571DCEB28,
        semantic: "car dealer UI: 475E50->49F820(money); CarColorChange/CarColorSelect byte+8 clear bit0, set if 473090()==1||472E50()!=0; sprintf 682318; 4647A0; CarBuyButton clear bit0, set if 476BF0()<money; dword_5B2650+8 |=1 then clear if 472A50()!=0; return 0",
        test: "r633kq_464a10_model",
    },
    R633KqFn {
        name: "sub_5139C0",
        ea: 0x0051_39C0,
        size: 287,
        sha256: "4d7eeac83adf6e8e6171b8ecfb7e63bb267095c92a5e87732887c05f10b3b7ef",
        fnv64: 0x0002170773B76AF3,
        semantic: "menu wiring: 517470/517360; 7C4BEC=0; Escape->v[33]=513B00; Logon->v[33]=513C50, 4F1720(3)&&517A40() ? 491060(v) : byte+8|=1; Create->v[33]=4A12B0; AccountInfo->v[17]=513B30; if 825D44&&5BEED8: 5BEED8=0, if 4F1720(3)&&517A40() 513C50(); return 0",
        test: "r633kq_5139c0_model",
    },
    R633KqFn {
        name: "sub_466410",
        ea: 0x0046_6410,
        size: 288,
        sha256: "3d36dd89df104ebec7883e75b5067e78e9fbf50cced52eb494651a9265f634c1",
        fnv64: 0xE8BBD84397E20F6A,
        semantic: "wizard state: a1==3 -> *out=1; a1!=1 -> *out=0; a1==1: compare cost(4819F0) to budget; < -> *out=0; != -> *out=1 plus payment loop i=1..682520, sum 475E20 for slots< i, 476B80(-sum)!=-1 -> mark done, 451320, 465FC0(0), 465DD0, 4661C0(0), 5057A0; return 2",
        test: "r633kq_466410_model",
    },
    R633KqFn {
        name: "sub_515E40",
        ea: 0x0051_5E40,
        size: 289,
        sha256: "d60f1f2a732d09598a894e29d87edd11ded6b6aca5a6688fb3f3a6ea4160c98d",
        fnv64: 0xA48C8DE1470DE70D,
        semantic: "list comparator: a4!=0, word[a4+156]: 1->word@+50, 2->byte@+828, 3->word@+48; equal 0, left>right -1 else 1; default strcmp(a3,a2) same order mapping (descending)",
        test: "r633kq_515e40_model",
    },
    R633KqFn {
        name: "sub_4AF000",
        ea: 0x004A_F000,
        size: 290,
        sha256: "0384610bb0aa5b314ce5b6c4e9990e8b5cb63abccfd98c37a1d3a99bc7c3a17e",
        fnv64: 0xE421B5640126062B,
        semantic: "draw label: a2!=0 -> color pair (-1,-1) else (-7104,-176); y=word[a1+12], h=word[a1+14]; byte[a1+94]!=0 ? 49F990(ptr,y,0,h,0,v5)+49F240 : 49F990(ptr,y+22,0,h,0,v5); 537A20(18,h,a1); word[a1+92]!=0 -> 5378D0(v6,v6,v6,v6); return 0",
        test: "r633kq_4af000_model",
    },
    R633KqFn {
        name: "sub_49FBB0",
        ea: 0x0049_FBB0,
        size: 292,
        sha256: "7897c94b71cd12c2cd132926c7a4a4250dccedd906b445fb4b2c2370ce73ff4a",
        fnv64: 0x8CCACAE9A48B0591,
        semantic: "letter-spaced text: 49F4B0(a3); advance v15=(int)(553A70()*double0.4); len=strlen(a1); align a5 1/4 -> start=a4-v15*len, 2/5 -> a4-v15*len/2, else a4; for i<len: sprintf(\"%c \",a1[i]), x=a2-width/2, 49DB30(a6), 49E6D0(str,x,start+v15*i); return i",
        test: "r633kq_49fbb0_model",
    },
    R633KqFn {
        name: "sub_571C50",
        ea: 0x0057_1C50,
        size: 292,
        sha256: "841ce309d5dcbd8e0ee51577def02cb3cac4ba1740cc809e8c0f2aefafe859ca",
        fnv64: 0xDD5F8D03D2A4BC3C,
        semantic: "flush queued records: if a1[43]!=0: hdr[0..6]=dword_5C7638,a1[9..13]; ++dword_5C7638; v2=a1[7]; if v2: if *(v2+8)==0: call [a1[3]+44]; v3=a1[7]; byte[v3+12]=0; for v9<word[v3+132]-1 while mask!=0: if mask&(1<<v9): clear bit, call [a1[3]+80](hdr,v4+v3+136,24); v4+=100; 545B30(a1[7]); a1[7]=0; else call [a1[3]+80](hdr,a1+9,24); a1[43]=a1[42]=0; return 1",
        test: "r633kq_571c50_model",
    },
    R633KqFn {
        name: "sub_57A57C",
        ea: 0x0057_A57C,
        size: 293,
        sha256: "9cfad44690672cc5b1e048b00c52400ecff192ec8666d5844b9c5542460be6b8",
        fnv64: 0xFF3DB943111B73B3,
        semantic: "video resampler row: if byte[a1+17]: write byte[a1+14]/[15] at a3-2/-1; v5=*a4 pitch, v6=a2-1; sub_5829F0 unless a2==1, a1[1]=HIWORD(v16); signed-byte linear blend of low/high bytes: out[2*v6+...]=((frac*next<<8>>16)+((prev<<8)*(0xFFFF-frac)>>16))>>8; store sample bytes at a1+14/15; phase += a1[2]; index += HIWORD(phase); byte17=1",
        test: "r633kq_57a57c_model",
    },
    R633KqFn {
        name: "sub_585EE8",
        ea: 0x0058_5EE8,
        size: 294,
        sha256: "e2f2f41555be5e33c707ed5220fa2fb370e87fe936d46abd51de1796ee924f52",
        fnv64: 0x0E9DDD300F3FF49D,
        semantic: "16-bit sample ring append: pos=a1[851], cap=a1[849]; pos>=cap -> -1; pos+=n; over=pos-cap; copy=min(a1[850],n-max(over,0)) to &a1[432-a1[850]+417]; then for each remaining 432-entry chunk: 588CE0(ptr,1), a1[850]=432, copy, advance; zero over tail words; return 1",
        test: "r633kq_585ee8_model",
    },
    R633KqFn {
        name: "sub_47EC30",
        ea: 0x0047_EC30,
        size: 295,
        sha256: "27a417325f17b5da8927ac24496a9b227245f23265d85fe28625ad6b380be5d3",
        fnv64: 0xD1130BCA25D34AC3,
        semantic: "pause init: 68C830/834/838=0; 5B38D8=200; word_68C828=1; HIWORD(68C824)=1; if 7C3CC0==0: 7C3CC8=200,7C3CCC=0,7C3CC4=0; 49EA30; save 729290; sprintf(\"%s%s\",4FC9D0(),\"%sphotos.qfs\"); 729290=4922C0; LOWORD(68C824)=534620(name[0]); restore 729290; Pause item: callback 47EBE0, +92=530080, clear bit0; CreditMode byte+8 &=0x7E; return 0",
        test: "r633kq_47ec30_model",
    },
    R633KqFn {
        name: "sub_464670",
        ea: 0x0046_4670,
        size: 297,
        sha256: "679c6e61ce049f1304ca4fa34c219e76d286a42a98ec581a934119e8a02eba93",
        fnv64: 0x304F1D30AE60A40D,
        semantic: "car purchase result: money=475E50; if 476BF0()>=money: 6822A0=530080, 6822A4=473580(6822B8); 6822A8; 49F820; sprintf(\"%s: %s\",530080,name); 6822AC/B0=530080; 481A00(0,0,0,464600); else 6822A0=530080(1), 481E40(0); return 0",
        test: "r633kq_464670_model",
    },
    R633KqFn {
        name: "sub_577840",
        ea: 0x0057_7840,
        size: 299,
        sha256: "c629fbe425a945813d647b08a9485bf57ed273e19eadcb537a2b13df03b5b5c0",
        fnv64: 0xA9B331497C93C009,
        semantic: "job teardown: null or a1[5]==0 -> 0; v4=a1[5], v5=*(v4+4); if 56E120(9EC374,a1,a1): if a1[10]: a1[10]=0, loop <=4 while cb(v5+8)!=0: 576DA0(v4,0xFF)->stop else 5467E0(0)?5521E0:5467A0(1); then 5467E0?5521E0:5467A0(3), cb(v5+4); 56DF30(9EC358,a1); if 56E120(9EC358,a1,a1)==0 -> 0; remove from 4 critical sections v4+56/84/120/148, 555510(*(v4+8)); if byte[v4+16]: 545B30(v4), a1[5]=0; return 1",
        test: "r633kq_577840_model",
    },
    R633KqFn {
        name: "sub_4BC940",
        ea: 0x004B_C940,
        size: 301,
        sha256: "b656310234e88923f920be836dcbe060836b329d19865963893558c498042266",
        fnv64: 0x498FA025CC73F923,
        semantic: "track variant lookup: if 729284==0 && byte[a1+89]!=0 && word[a1+94]!=2: idx=(int[a1+90]>>16); if word[a1+14]!=word_5B926E[idx] || word_5B9258[idx]!=word[a1+12]: set both from word_5B9258/word_5B926E[idx]; if word[a1+94]==2: 4BC660,4B8DE0,4B9290,4BB080(..,0),4BB080(..,1) else 4BA9C0,4B8DE0,4B9290,4B9450(..,0); return 0",
        test: "r633kq_4bc940_model",
    },
    R633KqFn {
        name: "sub_586478",
        ea: 0x0058_6478,
        size: 301,
        sha256: "c2d2b3742d12fa23b1a357d28887a651690255fd80af56c1cdf617d9f55b03d0",
        fnv64: 0x588B59EF7ADBD74E,
        semantic: "32-bit sample ring append: same ring layout as 585EE8 with 4-byte samples: pos=a1[851],cap=a1[849]; >=cap -> -1; over=pos+n-cap; copy=min(a1[850],n-over) to &a1[432-a1[850]+417]; per 432-entry chunk: 588CE0(ptr,0), count=432, 586458 copy; zero over tail dwords; return 1",
        test: "r633kq_586478_model",
    },
    R633KqFn {
        name: "sub_4862C0",
        ea: 0x0048_62C0,
        size: 302,
        sha256: "e5bb3412294c6c2844541b5784658c0b9c2e9b05b8632dbc9872775dadab9bfa",
        fnv64: 0x61D16C127D20BFCD,
        semantic: "customize UI state: if 7273A4!=7273A0 switch 7273A4 -> 0:485AD0 1:485AF0 2:485AA0 3:485A70; DescriptionBox byte+8 bit7 = (byte_726EF0[0]==0); if 7274B0: clear bit0; 487C50()==0 -> set bit0; else 7273A0==0: 489520, 488FF0==1 ? strcmp(530080)==0 -> set bit0 : set; if 7274B4: 487C50()!=0 ? clear bit0 : set bit0; return 0",
        test: "r633kq_4862c0_model",
    },
    R633KqFn {
        name: "sub_55B940",
        ea: 0x0055_B940,
        size: 304,
        sha256: "7ff66138355bbef5142754e9b0275092892e360f515873b57fec96c83abe9ba6",
        fnv64: 0x78FA25A2D2DE0E6E,
        semantic: "dial result: *a6=0; 55B040()==0 -> 5C5A20=-1; 54FE30; v8==-2 -> 5C5A24=0,5C5A20=0; v10=550390: v10<-1 -> retry branch; v10<=-1 -> 5C5A24=aRetry&&nz?&5AA7C0:\"Retry\" or 0, 5C5A20=-1; v10!=0: 54FED0()!=0 || 5C5A24!=0 -> 5C5A20=0 else retry text,-1; v10==0 -> 5C5A24=aMode&&nz?&5AA7C0:\"Mode\", 5C5A20=0; return 1",
        test: "r633kq_55b940_model",
    },
    R633KqFn {
        name: "sub_54E220",
        ea: 0x0054_E220,
        size: 305,
        sha256: "1bec3211ac52e29fa36371f4f1d1845c43503f74ad1009df5960d17af08aa722",
        fnv64: 0x749899AD6E59DB40,
        semantic: "window proc: only a1!=0 && hWnd==hWnd; if LOWORD(wParam)!=0 && HIWORD(wParam)==0: *out=DefWindowProcA(hWnd,msg,LOWORD,lParam), 5C4368=1, if 5C4334!=0 && dwThreadId==0: dwThreadId=SetWindowsHookExA(2,fn,0,0); if 5C4348 call; return 1; else: 5C4348 if 5C4368, 5C4368=0; if 5C4334&&dwThreadId: UnhookWindowsHookEx, dwThreadId=0; ShowCursor(1); 547C8C; *out=DefWindowProcA(hWnd,msg,wParam,lParam); return 1",
        test: "r633kq_54e220_model",
    },
    R633KqFn {
        name: "sub_575870",
        ea: 0x0057_5870,
        size: 305,
        sha256: "e1b82e955d83f5dfd8a3c33bf697c6690a5aa174f532ad567f6ca5d859a804a9",
        fnv64: 0x2AF886F22F5FACB9,
        semantic: "modem cleanup: 5C79AC=5469B0(); while 5C79A8!=0: 575810; i<16: v2=A11EB0[i] if !=0: 5756D0; if *v2!=0: EnterCriticalSection(5C79B0); state=*v2: ==3 PurgeComm(5), zero +560/+564; >3==4 PurgeComm(0xF),CloseHandle,delay +40/+588,--5C79A8,slot=0; ==2 PurgeComm(0xA), zero +12/+16; *v2=0; Leave; if slot still !=0 575520(v2); delay__0(5C79AC); 5C79AC=0",
        test: "r633kq_575870_model",
    },
    R633KqFn {
        name: "sub_49D260",
        ea: 0x0049_D260,
        size: 306,
        sha256: "6f1f2ab2208d2504f07fd67e9e7b936f63b1697166c8b7c8a92134a5969f83a1",
        fnv64: 0xE0FB3433C3A724C4,
        semantic: "HUD four-bar totals: 49DBA0(0.3f); time=476BF0(7C4B80); 49C5F0(72B4B4,&v13,&v10,&v14,&v11); total=72B570+574+578+57C; 49F820(total); sprintf(72B428,\"%s: %s\"); 49CE80(3,v13,72B570,time) (4,v14,72B574) (5,v10,72B578) (6,v11,72B57C); 49DBA0(0); return 0",
        test: "r633kq_49d260_model",
    },
    R633KqFn {
        name: "sub_4F34C0",
        ea: 0x004F_34C0,
        size: 308,
        sha256: "daaf16e85686166db175e94394151a1fdf42ccb95498f1d9395fe8aab100aaec",
        fnv64: 0xE694E346798EACAB,
        semantic: "code bucket bump: return a1+1 for a2 in 4,5,8,9,12,13,16,17,20,21 (descending compare tree: <6 >=4; >6 <10 >=8; >=10 >=12; >14 <22: <18 >=16; >=18 >=20), else a1; a3!=0 copies 513 bytes first",
        test: "r633kq_4f34c0_model",
    },
    R633KqFn {
        name: "sub_47CD70",
        ea: 0x0047_CD70,
        size: 311,
        sha256: "23063088564db56eddd8fa4cd98fe47fa5eefa32cde1068f4af57a5b7aaab88d",
        fnv64: 0xC1106AA83D7F4B41,
        semantic: "race page selector (a1==1): v11=4819F0(); v3=68C63C; hidden ecx v2: if 68C63C<=v2: if v11<v2: v11==0 -> label5 (4x530080, 4820F0(cb=47CC50,len=29,kind=4,byte_7C3C50)); else if v11<=v2 -> 47C4F0(2,v2); else if v11==2 -> *out=1; else: switch v11: 0 -> 7C3C4C=(v2+cur)%v3, 68C624=47C720(v2); 1->label5; 2->label6; 3->*out=1; a1==3 -> *out=1,49EA00; return 0",
        test: "r633kq_47cd70_model",
    },
];

pub const R633KQ_TOTAL_BYTES: u32 = 7097;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R633KQ_DUMPS)
// ---------------------------------------------------------------------------

pub struct R633KqObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R633KQ_OBS: &[R633KqObs] = &[
    R633KqObs {
        label: "4F7040.blend_lo",
        ea: 0x0059_A595,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "4F7040.blend_hi",
        ea: 0x0059_A599,
        vals: [0x3F900000; 7],
    },
    R633KqObs {
        label: "4E1130.rec0_word",
        ea: 0x007C_3EC8,
        vals: [0x3F; 7],
    },
    R633KqObs {
        label: "4E1130.rec1_word",
        ea: 0x007C_3F50,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "4E1130.rec0_flags",
        ea: 0x007C_3EC0,
        vals: [0xFF; 7],
    },
    R633KqObs {
        label: "4E1130.rec1_flags",
        ea: 0x007C_3F48,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "54E0E0.installed",
        ea: 0x009E_D64C,
        vals: [0x1; 7],
    },
    R633KqObs {
        label: "54E0E0.modgate",
        ea: 0x005C_4338,
        vals: [0x1; 7],
    },
    R633KqObs {
        label: "54E0E0.callback",
        ea: 0x005C_433C,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "464A10.dialog_obj",
        ea: 0x005B_2650,
        vals: [0x69DA0C; 7],
    },
    R633KqObs {
        label: "464A10.dialog_flag",
        ea: 0x0069_DA14,
        vals: [0x40; 7],
    },
    R633KqObs {
        label: "5139C0.backfire",
        ea: 0x007C_4BEC,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "5139C0.logon_pending",
        ea: 0x0082_5D44,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "5139C0.logon_auto",
        ea: 0x005B_EED8,
        vals: [0x1; 7],
    },
    R633KqObs {
        label: "466410.wallet_slots",
        ea: 0x0068_2520,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "466410.cursor",
        ea: 0x007C_4CDC,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "515E40.head",
        ea: 0x0051_5E40,
        vals: [0x83E58955; 7],
    },
    R633KqObs {
        label: "4AF000.head",
        ea: 0x004A_F000,
        vals: [0x89555153; 7],
    },
    R633KqObs {
        label: "49FBB0.scale_lo",
        ea: 0x0059_7A75,
        vals: [0x9999999A; 7],
    },
    R633KqObs {
        label: "49FBB0.scale_hi",
        ea: 0x0059_7A79,
        vals: [0x3FD99999; 7],
    },
    R633KqObs {
        label: "571C50.seq",
        ea: 0x005C_7638,
        vals: [0x1; 7],
    },
    R633KqObs {
        label: "57A57C.head",
        ea: 0x0057_A57C,
        vals: [0x55575653; 7],
    },
    R633KqObs {
        label: "585EE8.head",
        ea: 0x0058_5EE8,
        vals: [0x55575651; 7],
    },
    R633KqObs {
        label: "47EC30.c830",
        ea: 0x0068_C830,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47EC30.c834",
        ea: 0x0068_C834,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47EC30.c838",
        ea: 0x0068_C838,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47EC30.pause_timer",
        ea: 0x005B_38D8,
        vals: [0xFA; 7],
    },
    R633KqObs {
        label: "47EC30.pause_word",
        ea: 0x0068_C828,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47EC30.pause_hi",
        ea: 0x0068_C826,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47EC30.pause_lo",
        ea: 0x0068_C824,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47EC30.reset_gate",
        ea: 0x007C_3CC0,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47EC30.reset_time",
        ea: 0x007C_3CC8,
        vals: [0x44, 0x44, 0x44, 0x44, 0x44, 0xFFFFFDD8, 0xFFFFFDD8],
    },
    R633KqObs {
        label: "47EC30.reset_b",
        ea: 0x007C_3CCC,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47EC30.reset_c",
        ea: 0x007C_3CC4,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47EC30.memo",
        ea: 0x0072_9290,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x321D740, 0x0],
    },
    R633KqObs {
        label: "464670.buy_a",
        ea: 0x0068_22A0,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "464670.buy_b",
        ea: 0x0068_22A4,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "464670.buy_c",
        ea: 0x0068_22A8,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "464670.buy_d",
        ea: 0x0068_22AC,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "464670.buy_e",
        ea: 0x0068_22B0,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "464670.buy_name",
        ea: 0x0068_22B8,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "577840.pending_list",
        ea: 0x009E_C374,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "577840.done_list",
        ea: 0x009E_C358,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "4BC940.table_gate",
        ea: 0x0072_9284,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1],
    },
    R633KqObs {
        label: "4BC940.x0",
        ea: 0x005B_9258,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x13, 0x6],
    },
    R633KqObs {
        label: "4BC940.y0",
        ea: 0x005B_926E,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x14F, 0x5A],
    },
    R633KqObs {
        label: "4BC940.x1",
        ea: 0x005B_925A,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x1B, 0x6],
    },
    R633KqObs {
        label: "4BC940.y1",
        ea: 0x005B_9270,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x177, 0x5A],
    },
    R633KqObs {
        label: "586478.head",
        ea: 0x0058_6478,
        vals: [0x55575651; 7],
    },
    R633KqObs {
        label: "4862C0.a4",
        ea: 0x0072_73A4,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "4862C0.a0",
        ea: 0x0072_73A0,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "4862C0.desc_byte",
        ea: 0x0072_6EF0,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "4862C0.desc_obj",
        ea: 0x0072_74B0,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "4862C0.second_obj",
        ea: 0x0072_74B4,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "55B940.result",
        ea: 0x005C_5A20,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "55B940.message",
        ea: 0x005C_5A24,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "54E220.hook_gate",
        ea: 0x005C_4334,
        vals: [0x1; 7],
    },
    R633KqObs {
        label: "54E220.key_active",
        ea: 0x005C_4368,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1],
    },
    R633KqObs {
        label: "54E220.callback",
        ea: 0x005C_4348,
        vals: [0x548DD8; 7],
    },
    R633KqObs {
        label: "575870.active",
        ea: 0x005C_79A8,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "575870.timer",
        ea: 0x005C_79AC,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "575870.slot0",
        ea: 0x00A1_1EB0,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "575870.slot15",
        ea: 0x00A1_1EEC,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "575870.cs",
        ea: 0x005C_79B0,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "49D260.f570",
        ea: 0x0072_B570,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "49D260.f574",
        ea: 0x0072_B574,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "49D260.f578",
        ea: 0x0072_B578,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "49D260.f57c",
        ea: 0x0072_B57C,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "49D260.gstate",
        ea: 0x007C_4B80,
        vals: [0x1; 7],
    },
    R633KqObs {
        label: "49D260.box",
        ea: 0x0072_B4B4,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "4F34C0.head",
        ea: 0x004F_34C0,
        vals: [0x81E58955; 7],
    },
    R633KqObs {
        label: "47CD70.roll_mod",
        ea: 0x0068_C63C,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47CD70.roll_cur",
        ea: 0x007C_3C4C,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47CD70.desc_byte",
        ea: 0x007C_3C50,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47CD70.t0",
        ea: 0x0068_C5C4,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47CD70.t1",
        ea: 0x0068_C5C8,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47CD70.t2",
        ea: 0x0068_C5CC,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47CD70.t3",
        ea: 0x0068_C5D0,
        vals: [0x0; 7],
    },
    R633KqObs {
        label: "47CD70.page",
        ea: 0x0068_C624,
        vals: [0x0; 7],
    },
];

pub fn r633kq_obs(label: &str) -> [u32; 7] {
    for o in R633KQ_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// sub_4F7040 -- chase camera position blend (281 B)
// ---------------------------------------------------------------------------

pub const R633KQ_4F7040_MODE_A: u32 = 2;
pub const R633KQ_4F7040_MODE_B: u32 = 6;
pub const R633KQ_4F7040_BLEND_F64_BITS: u64 = 0x3F90_0000_0000_0000; // 0.015625
pub const R633KQ_4F7040_TAIL_F32: f32 = 0.06;
pub const R633KQ_4F7040_TARGET_OFF: u32 = 1980;
pub const R633KQ_4F7040_POS_OFF: u32 = 88;

pub fn r633kq_4f7040_uses_chase(mode: u32) -> bool {
    mode == R633KQ_4F7040_MODE_A || mode == R633KQ_4F7040_MODE_B
}

pub fn r633kq_4f7040_blend(pos: f32, target: f32) -> f32 {
    let k = f64::from_bits(R633KQ_4F7040_BLEND_F64_BITS) as f32;
    (target - pos) * k + pos
}

pub fn r633kq_4f7040_step(pos: [f32; 3], target: [f32; 3]) -> [f32; 3] {
    [
        r633kq_4f7040_blend(pos[0], target[0]),
        r633kq_4f7040_blend(pos[1], target[1]),
        r633kq_4f7040_blend(pos[2], target[2]),
    ]
}

// ---------------------------------------------------------------------------
// sub_4E1130 -- per-slot dialog label tokens (285 B)
// ---------------------------------------------------------------------------

pub const R633KQ_4E1130_TAG: u32 = 0x1000_0000;
pub const R633KQ_4E1130_MSG0: u32 = 0x0080_FF01;
pub const R633KQ_4E1130_MSG1: u32 = 0x007F_0001;
pub const R633KQ_4E1130_V7_ON: u32 = 0x017F_0001;
pub const R633KQ_4E1130_V8_ON: u32 = 0x0180_FF01;
pub const R633KQ_4E1130_V7_OFF: u32 = 0x2;
pub const R633KQ_4E1130_V8_OFF: u32 = 0x102;
pub const R633KQ_4E1130_V9: u32 = 0x302;
pub const R633KQ_4E1130_V12: u32 = 0x202;
pub const R633KQ_4E1130_FLAG8: u8 = 8;
pub const R633KQ_4E1130_FLAG4: u8 = 4;

pub fn r633kq_4e1130_base(slot: u32) -> u32 {
    slot.wrapping_shl(28)
}

pub fn r633kq_4e1130_msg(slot: u32) -> [u32; 2] {
    let b = r633kq_4e1130_base(slot);
    [b + R633KQ_4E1130_MSG0, b + R633KQ_4E1130_MSG1]
}

pub fn r633kq_4e1130_v7(slot: u32, has_record: bool) -> u32 {
    r633kq_4e1130_base(slot)
        + if has_record {
            R633KQ_4E1130_V7_ON
        } else {
            R633KQ_4E1130_V7_OFF
        }
}

pub fn r633kq_4e1130_v8(slot: u32, has_record: bool) -> u32 {
    r633kq_4e1130_base(slot)
        + if has_record {
            R633KQ_4E1130_V8_ON
        } else {
            R633KQ_4E1130_V8_OFF
        }
}

pub fn r633kq_4e1130_v9(slot: u32, flags: u8) -> Option<u32> {
    (flags & R633KQ_4E1130_FLAG8 != 0).then(|| r633kq_4e1130_base(slot) + R633KQ_4E1130_V9)
}

pub fn r633kq_4e1130_v12(slot: u32, flags: u8) -> Option<u32> {
    (flags & R633KQ_4E1130_FLAG4 != 0).then(|| r633kq_4e1130_base(slot) + R633KQ_4E1130_V12)
}

pub fn r633kq_4e1130_armed_for(rec_word: u32, flags: u8) -> (bool, bool) {
    let both = R633KQ_4E1130_FLAG8 | R633KQ_4E1130_FLAG4;
    (rec_word != 0, flags & both == both)
}

// ---------------------------------------------------------------------------
// fn @ 0x0054E0E0 -- keyboard hook key mapping (285 B)
// ---------------------------------------------------------------------------

pub const R633KQ_54E0E0_ALT_BIT: u32 = 0x2000_0000;

pub fn r633kq_54e0e0_armed(installed: u32, modgate: u32, alt_bit: bool) -> bool {
    installed != 0 && modgate != 0 && alt_bit
}

pub fn r633kq_54e0e0_key(wparam: u32, ctrl_down: bool, alt_dialog: bool) -> Option<u32> {
    if alt_dialog {
        match wparam {
            9 => Some(15),
            27 => Some(1),
            32 if ctrl_down => Some(57),
            _ => None,
        }
    } else if ctrl_down {
        if wparam == 27 {
            Some(1)
        } else {
            None
        }
    } else {
        match wparam {
            91 | 92 | 93 | 44 => Some(wparam),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// sub_464A10 -- car dealer menu flags (287 B)
// ---------------------------------------------------------------------------

pub const R633KQ_464A10_DIALOG_OBJ: u32 = 0x005B_2650;

pub fn r633kq_464a10_color_visible(screen_one: bool, mode_nonzero: bool) -> bool {
    screen_one || mode_nonzero
}

pub fn r633kq_464a10_buy_bit0(money: f32, price: f32) -> bool {
    money < price
}

pub fn r633kq_464a10_dialog_bit0(gate_nonzero: bool) -> bool {
    !gate_nonzero
}

// ---------------------------------------------------------------------------
// sub_5139C0 -- menu callback wiring / login gate (287 B)
// ---------------------------------------------------------------------------

pub const R633KQ_5139C0_WIRES: [(&str, u32, u32); 4] = [
    ("Escape", 33, 0x0051_3B00),
    ("Logon", 33, 0x0051_3C50),
    ("Create", 33, 0x004A_12B0),
    ("AccountInfo", 17, 0x0051_3B30),
];

pub fn r633kq_5139c0_wire(name: &str) -> Option<(u32, u32)> {
    R633KQ_5139C0_WIRES
        .iter()
        .find(|w| w.0 == name)
        .map(|w| (w.1, w.2))
}

pub fn r633kq_5139c0_login_visible(gate3: bool, gate_a40: bool) -> bool {
    gate3 && gate_a40
}

pub fn r633kq_5139c0_autologin_reset(d44: u32, dee8: u32) -> bool {
    d44 != 0 && dee8 != 0
}

// ---------------------------------------------------------------------------
// sub_466410 -- wizard screen / payment confirmation (288 B)
// ---------------------------------------------------------------------------

pub const R633KQ_466410_RET: u32 = 2;

pub fn r633kq_466410_screen(screen: u32, out: &mut u32) -> u32 {
    if screen == 3 {
        *out = 1;
        return R633KQ_466410_RET;
    }
    if screen != 1 {
        *out = 0;
        return R633KQ_466410_RET;
    }
    *out = 1;
    R633KQ_466410_RET
}

pub fn r633kq_466410_loop_iters(slots: u32) -> u32 {
    slots.saturating_add(1)
}

pub fn r633kq_466410_budget_ok(budget: i32, cost: i32) -> bool {
    budget >= cost
}

// ---------------------------------------------------------------------------
// sub_515E40 -- list comparator (289 B)
// ---------------------------------------------------------------------------

pub const R633KQ_515E40_SELECTOR_OFF: u32 = 156;

pub fn r633kq_515e40_key_off(kind: u16) -> Option<u32> {
    match kind {
        1 => Some(50),
        2 => Some(828),
        3 => Some(48),
        _ => None,
    }
}

pub fn r633kq_515e40_key_width(kind: u16) -> u32 {
    match kind {
        1 | 3 => 2,
        2 => 1,
        _ => 0,
    }
}

pub fn r633kq_515e40_order(cmp: i32) -> i32 {
    if cmp == 0 {
        0
    } else if cmp > 0 {
        -1
    } else {
        1
    }
}

pub fn r633kq_515e40_cmp(kind: u16, left: u32, right: u32) -> Option<i32> {
    r633kq_515e40_key_off(kind)?;
    Some(r633kq_515e40_order(left as i32 - right as i32))
}

// ---------------------------------------------------------------------------
// sub_4AF000 -- label draw / colour pair (290 B)
// ---------------------------------------------------------------------------

pub const R633KQ_4AF000_COLORS: [(i32, i32); 2] = [(-1, -1), (-7104, -176)];

pub fn r633kq_4af000_colors(a2_nonzero: bool) -> (i32, i32) {
    if a2_nonzero {
        R633KQ_4AF000_COLORS[0]
    } else {
        R633KQ_4AF000_COLORS[1]
    }
}

pub fn r633kq_4af000_text_y(y: i32, hat_visible: bool) -> i32 {
    if hat_visible {
        y
    } else {
        y + 22
    }
}

pub fn r633kq_4af000_extra(v: u16) -> bool {
    v != 0
}

// ---------------------------------------------------------------------------
// sub_49FBB0 -- letter-spaced text layout (292 B)
// ---------------------------------------------------------------------------

pub const R633KQ_49FBB0_SCALE_F64_BITS: u64 = 0x3FD9_9999_9999_999A; // 0.4

pub fn r633kq_49fbb0_advance(unit: i32) -> i32 {
    (unit as f64 * f64::from_bits(R633KQ_49FBB0_SCALE_F64_BITS)) as i32
}

pub fn r633kq_49fbb0_start(align: u32, a4: i32, advance: i32, len: i32) -> i32 {
    let span = advance * len;
    match align {
        1 | 4 => a4 - span,
        2 | 5 => a4 - span / 2,
        _ => a4,
    }
}

pub fn r633kq_49fbb0_char_y(start: i32, advance: i32, i: i32) -> i32 {
    start + advance * i
}

pub fn r633kq_49fbb0_char_x(a2: i32, glyph_width: i32) -> i32 {
    a2 - glyph_width / 2
}

// ---------------------------------------------------------------------------
// sub_571C50 -- queued record flush (292 B)
// ---------------------------------------------------------------------------

pub const R633KQ_571C50_HEADER_FIELDS: [u32; 6] = [0x005C_7638, 9, 10, 11, 12, 13];
pub const R633KQ_571C50_VT_OFFSETS: [u32; 2] = [44, 80];
pub const R633KQ_571C50_RECORD_BASE: u32 = 136;
pub const R633KQ_571C50_RECORD_STRIDE: u32 = 100;
pub const R633KQ_571C50_COPY_BYTES: u32 = 24;

pub fn r633kq_571c50_header(seq: u32, fields: [u32; 5]) -> [u32; 6] {
    [seq, fields[0], fields[1], fields[2], fields[3], fields[4]]
}

pub fn r633kq_571c50_seq_next(seq: u32) -> u32 {
    seq.wrapping_add(1)
}

/// Bytes `v9 = 0..` while `v9 + 1 < count`, clearing each set bit and visiting it.
pub fn r633kq_571c50_scan_bits(mask: u32, count: u32, mut visit: impl FnMut(u32)) -> u32 {
    let mut m = mask;
    let mut i = 0u32;
    let mut calls = 0u32;
    while m != 0 && i + 1 < count {
        if m & (1 << i) != 0 {
            m &= !(1 << i);
            visit(i);
            calls += 1;
        }
        i += 1;
    }
    calls
}

pub fn r633kq_571c50_record_addr(base: u32, bit: u32) -> u32 {
    base + R633KQ_571C50_RECORD_BASE + R633KQ_571C50_RECORD_STRIDE * bit
}

// ---------------------------------------------------------------------------
// sub_57A57C -- video resampler row blend (293 B)
// ---------------------------------------------------------------------------

pub const R633KQ_57A57C_FULL: u32 = 0xFFFF;

pub fn r633kq_57a57c_blend_byte(prev: i8, next: i8, frac: u32) -> u8 {
    let p = ((prev as i32) as u32) << 8;
    let n = ((next as i32) as u32) << 8;
    let t1 = n.wrapping_mul(frac) >> 16;
    let t2 = p.wrapping_mul(R633KQ_57A57C_FULL - frac) >> 16;
    (t1.wrapping_add(t2) >> 8) as u8
}

pub fn r633kq_57a57c_blend_sample(prev: u16, next: u16, frac: u32) -> u16 {
    let lo = r633kq_57a57c_blend_byte(prev as i8, next as i8, frac) as u16;
    let hi = r633kq_57a57c_blend_byte((prev >> 8) as i8, (next >> 8) as i8, frac) as u16;
    lo | (hi << 8)
}

// ---------------------------------------------------------------------------
// sub_585EE8 (294 B) / sub_586478 (301 B) -- ring buffer append
// ---------------------------------------------------------------------------

pub const R633KQ_RING_ELEMS: u32 = 432;
pub const R633KQ_RING_FIRST: u32 = 417;
pub const R633KQ_585EE8_ELEM_BYTES: u32 = 2;
pub const R633KQ_585EE8_FLUSH_ARG: u32 = 1;
pub const R633KQ_586478_ELEM_BYTES: u32 = 4;
pub const R633KQ_586478_FLUSH_ARG: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R633KqRingPlan {
    pub new_pos: u32,
    pub wrap: u32,
    pub first: u32,
    pub rest: u32,
    pub zero: u32,
}

pub fn r633kq_ring_plan(pos: u32, cap: u32, count: u32, n: u32) -> Option<R633KqRingPlan> {
    if pos >= cap {
        return None;
    }
    let new_pos = pos.wrapping_add(n);
    let over = new_pos as i64 - cap as i64;
    let (wrap, avail) = if over <= 0 {
        (0, n)
    } else {
        (over as u32, n.wrapping_sub(over as u32))
    };
    let first = count.min(avail);
    let rest = avail - first;
    Some(R633KqRingPlan {
        new_pos,
        wrap,
        first,
        rest,
        zero: wrap,
    })
}

pub fn r633kq_ring_dest(count: u32) -> u32 {
    R633KQ_RING_ELEMS - count + R633KQ_RING_FIRST
}

pub fn r633kq_585ee8_plan(pos: u32, cap: u32, count: u32, n: u32) -> Option<R633KqRingPlan> {
    r633kq_ring_plan(pos, cap, count, n)
}

pub fn r633kq_586478_plan(pos: u32, cap: u32, count: u32, n: u32) -> Option<R633KqRingPlan> {
    r633kq_ring_plan(pos, cap, count, n)
}

// ---------------------------------------------------------------------------
// sub_47EC30 -- pause menu initialisation (295 B)
// ---------------------------------------------------------------------------

pub const R633KQ_47EC30_CS: [u32; 3] = [0x0068_C830, 0x0068_C834, 0x0068_C838];
pub const R633KQ_47EC30_PAUSE_TIMER: u32 = 0x005B_38D8;
pub const R633KQ_47EC30_TIMEOUT: u32 = 200;
pub const R633KQ_47EC30_PAUSE_WORD: u32 = 0x0068_C828;

pub fn r633kq_47ec30_resets(flag_7c3cc0: u32) -> bool {
    flag_7c3cc0 == 0
}

pub fn r633kq_47ec30_word(hi: u16, lo: u16) -> u32 {
    ((hi as u32) << 16) | lo as u32
}

pub fn r633kq_47ec30_credit_mask(old: u8) -> u8 {
    old & 0x7E
}

// ---------------------------------------------------------------------------
// sub_464670 -- car purchase outcome (297 B)
// ---------------------------------------------------------------------------

pub const R633KQ_464670_RESULT_DWORDS: [u32; 5] = [
    0x0068_22A0,
    0x0068_22A4,
    0x0068_22A8,
    0x0068_22AC,
    0x0068_22B0,
];
pub const R633KQ_464670_NAME: u32 = 0x0068_22B8;
pub const R633KQ_464670_CALLBACK: u32 = 0x0046_4600;

pub fn r633kq_464670_success(money: f32, price: f32) -> bool {
    money >= price
}

// ---------------------------------------------------------------------------
// sub_577840 -- job teardown (299 B)
// ---------------------------------------------------------------------------

pub const R633KQ_577840_PENDING_LIST: u32 = 0x009E_C374;
pub const R633KQ_577840_DONE_LIST: u32 = 0x009E_C358;
pub const R633KQ_577840_CS_OFFSETS: [u32; 4] = [56, 84, 120, 148];
pub const R633KQ_577840_RETRY_MAX: u32 = 4;

pub fn r633kq_577840_enter(a1_present: bool, field5_nonzero: bool) -> bool {
    a1_present && field5_nonzero
}

// ---------------------------------------------------------------------------
// sub_4BC940 -- track variant refresh (301 B)
// ---------------------------------------------------------------------------

pub const R633KQ_4BC940_TABLE_X: u32 = 0x005B_9258;
pub const R633KQ_4BC940_TABLE_Y: u32 = 0x005B_926E;

pub fn r633kq_4bc940_gate(d729284: u32, byte89: u8, word94: u16) -> bool {
    d729284 == 0 && byte89 != 0 && word94 != 2
}

pub fn r633kq_4bc940_idx(packed: i32) -> u16 {
    (packed >> 16) as u16
}

pub fn r633kq_4bc940_needs(x: u16, y: u16, tx: u16, ty: u16) -> bool {
    y != ty || tx != x
}

// ---------------------------------------------------------------------------
// sub_4862C0 -- customise UI state (302 B)
// ---------------------------------------------------------------------------

pub const R633KQ_4862C0_SWITCH_CB: [u32; 4] = [0x0048_5AD0, 0x0048_5AF0, 0x0048_5AA0, 0x0048_5A70];

pub fn r633kq_4862c0_switch_target(cur: u32, last: u32) -> Option<u32> {
    if cur == last {
        return None;
    }
    R633KQ_4862C0_SWITCH_CB.get(cur as usize).copied()
}

pub fn r633kq_4862c0_desc_bit(byte_726ef0: u8) -> u8 {
    if byte_726ef0 != 0 {
        0
    } else {
        0x80
    }
}

pub fn r633kq_4862c0_second_enabled(visible: bool) -> bool {
    !visible
}

// ---------------------------------------------------------------------------
// sub_55B940 -- dial outcome state (304 B)
// ---------------------------------------------------------------------------

pub fn r633kq_55b940_msg(override_nonzero: bool, base: &'static str) -> &'static str {
    if override_nonzero {
        "&unk_5AA7C0"
    } else {
        base
    }
}

pub fn r633kq_55b940_class(v10: i32) -> u8 {
    if v10 < -1 {
        2
    } else if v10 == -1 {
        1
    } else if v10 == 0 {
        0
    } else {
        2
    }
}

pub fn r633kq_55b940_mode_result(override_nonzero: bool) -> (&'static str, i32) {
    (r633kq_55b940_msg(override_nonzero, "Mode"), 0)
}

pub fn r633kq_55b940_retry_result(override_nonzero: bool) -> (&'static str, i32) {
    (r633kq_55b940_msg(override_nonzero, "Retry"), -1)
}

// ---------------------------------------------------------------------------
// sub_54E220 -- window proc hook lifecycle (305 B)
// ---------------------------------------------------------------------------

pub fn r633kq_54e220_is_keydown(wparam: u32) -> bool {
    (wparam & 0xFFFF) != 0 && (wparam >> 16) == 0
}

pub fn r633kq_54e220_install_hook(gate: u32, thread_id: u32) -> bool {
    gate != 0 && thread_id == 0
}

// ---------------------------------------------------------------------------
// sub_575870 -- modem cleanup (305 B)
// ---------------------------------------------------------------------------

pub const R633KQ_575870_SLOTS: u32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R633KqPortAction {
    pub purge: Option<u32>,
    pub zero_a: u32,
    pub zero_b: u32,
    pub closes: bool,
}

pub fn r633kq_575870_action(state: u32) -> R633KqPortAction {
    match state {
        2 => R633KqPortAction {
            purge: Some(0xA),
            zero_a: 12,
            zero_b: 16,
            closes: false,
        },
        3 => R633KqPortAction {
            purge: Some(5),
            zero_a: 560,
            zero_b: 564,
            closes: false,
        },
        4 => R633KqPortAction {
            purge: Some(0xF),
            zero_a: 0,
            zero_b: 0,
            closes: true,
        },
        _ => R633KqPortAction {
            purge: None,
            zero_a: 0,
            zero_b: 0,
            closes: false,
        },
    }
}

pub fn r633kq_575870_launch(active: u32) -> bool {
    active != 0
}

// ---------------------------------------------------------------------------
// sub_49D260 -- HUD four-bar totals (306 B)
// ---------------------------------------------------------------------------

pub const R633KQ_49D260_SERIES: [(u32, u32); 4] = [
    (3, 0x0072_B570),
    (4, 0x0072_B574),
    (5, 0x0072_B578),
    (6, 0x0072_B57C),
];
pub const R633KQ_49D260_ALPHA: f32 = 0.3;

pub fn r633kq_49d260_total(v: [f32; 4]) -> f32 {
    v[0] + v[1] + v[2] + v[3]
}

// ---------------------------------------------------------------------------
// sub_4F34C0 -- code bucket bump (308 B)
// ---------------------------------------------------------------------------

pub fn r633kq_4f34c0_bump(code: u32) -> bool {
    matches!(code, 4 | 5 | 8 | 9 | 12 | 13 | 16 | 17 | 20 | 21)
}

/// Literal translation of the compare tree in the Hex-Rays body.
pub fn r633kq_4f34c0_tree(code: u32) -> bool {
    if code < 0xE {
        if code < 6 {
            if code >= 4 {
                return true;
            }
        } else if code > 6 {
            if code < 0xA {
                if code >= 8 {
                    return true;
                }
            } else if code >= 0xC {
                return true;
            }
        }
    } else if code > 0xE && code < 0x16 {
        if code < 0x12 {
            if code >= 0x10 {
                return true;
            }
        } else if code >= 0x14 {
            return true;
        }
    }
    false
}

pub fn r633kq_4f34c0_apply(base: u32, code: u32) -> u32 {
    base + r633kq_4f34c0_bump(code) as u32
}

// ---------------------------------------------------------------------------
// sub_47CD70 -- race page selector (311 B)
// ---------------------------------------------------------------------------

pub const R633KQ_47CD70_SUCCESS_DWORDS: [u32; 4] =
    [0x0068_C5C4, 0x0068_C5C8, 0x0068_C5CC, 0x0068_C5D0];
pub const R633KQ_47CD70_ROLL_MOD: u32 = 0x0068_C63C;
pub const R633KQ_47CD70_DESC: [u32; 3] = [0x007C_3C50, 29, 4];

pub fn r633kq_47cd70_roll(cur: u32, add: u32, modulo: u32) -> u32 {
    add.wrapping_add(cur) % modulo
}

pub fn r633kq_47cd70_forced_select(selector: u32, state: u32) -> bool {
    selector == 3 || (selector == 1 && (state == 2 || state == 3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r633kq_table_pins() {
        assert_eq!(R633KQ_FUNCS.len(), 24);
        assert_eq!(R633KQ_DUMPS.len(), 7);
        let mut total = 0u32;
        for (i, f) in R633KQ_FUNCS.iter().enumerate() {
            total += f.size as u32;
            assert!((281..=311).contains(&f.size), "{} size {}", f.name, f.size);
            assert_eq!(f.sha256.len(), 64, "{} sha", f.name);
            assert!(f.test.starts_with("r633kq_"), "{} test", f.name);
            assert!(R633KQ_FUNCS[..i].iter().all(|o| o.sha256 != f.sha256));
            assert!(R633KQ_FUNCS[..i].iter().all(|o| o.ea != f.ea));
        }
        assert_eq!(total, 7097);
        assert_eq!(total, R633KQ_TOTAL_BYTES);
        let mut labels = std::collections::BTreeSet::new();
        for o in R633KQ_OBS {
            assert!(labels.insert(o.label), "duplicate label {}", o.label);
            assert_eq!(o.vals.len(), 7);
        }
        assert_eq!(labels.len(), 79);
    }

    #[test]
    fn r633kq_dump_observations() {
        // 4F7040 double constant 0.015625 reconstructed from the two dumped dwords.
        let lo = r633kq_obs("4F7040.blend_lo");
        let hi = r633kq_obs("4F7040.blend_hi");
        assert_eq!(lo, [0; 7]);
        assert_eq!(hi, [0x3F90_0000; 7]);
        let d = f64::from_bits(((hi[0] as u64) << 32) | lo[0] as u64);
        assert_eq!(d.to_bits(), R633KQ_4F7040_BLEND_F64_BITS);
        // 49FBB0 double constant 0.4 reconstructed from the two dumped dwords.
        let lo = r633kq_obs("49FBB0.scale_lo");
        let hi = r633kq_obs("49FBB0.scale_hi");
        let s = f64::from_bits(((hi[0] as u64) << 32) | lo[0] as u64);
        assert_eq!(s.to_bits(), R633KQ_49FBB0_SCALE_F64_BITS);
        assert_eq!(s, 0.4);
    }

    #[test]
    fn r633kq_4f7040_model() {
        let hi = r633kq_obs("4F7040.blend_hi")[0];
        let lo = r633kq_obs("4F7040.blend_lo")[0];
        assert_eq!(f64::from_bits(((hi as u64) << 32) | lo as u64), 0.015625);
        assert_eq!(R633KQ_4F7040_TAIL_F32.to_bits(), 0x3D75_C28F);
        assert!(r633kq_4f7040_uses_chase(2));
        assert!(r633kq_4f7040_uses_chase(6));
        assert!(!r633kq_4f7040_uses_chase(0));
        assert_eq!(r633kq_4f7040_blend(0.0, 64.0), 1.0);
        assert_eq!(r633kq_4f7040_blend(10.0, 10.0), 10.0);
        assert_eq!(
            r633kq_4f7040_step([0.0; 3], [64.0, 32.0, 16.0]),
            [1.0, 0.5, 0.25]
        );
        assert_eq!(R633KQ_4F7040_TARGET_OFF, 1980);
        assert_eq!(R633KQ_4F7040_POS_OFF, 88);
    }

    #[test]
    fn r633kq_4e1130_model() {
        let w0 = r633kq_obs("4E1130.rec0_word")[0];
        let f0 = r633kq_obs("4E1130.rec0_flags")[0] as u8;
        let w1 = r633kq_obs("4E1130.rec1_word")[0];
        let f1 = r633kq_obs("4E1130.rec1_flags")[0] as u8;
        assert_eq!((w0, f0, w1, f1), (0x3F, 0xFF, 0, 0));
        assert_eq!(r633kq_4e1130_msg(0), [0x0080_FF01, 0x007F_0001]);
        assert_eq!(r633kq_4e1130_v7(0, w0 != 0), 0x017F_0001);
        assert_eq!(r633kq_4e1130_v8(0, w0 != 0), 0x0180_FF01);
        assert_eq!(r633kq_4e1130_v9(0, f0), Some(0x302));
        assert_eq!(r633kq_4e1130_v12(0, f0), Some(0x202));
        assert_eq!(r633kq_4e1130_v7(0, w1 != 0), 2);
        assert_eq!(r633kq_4e1130_v8(0, w1 != 0), 0x102);
        assert_eq!(r633kq_4e1130_v9(0, f1), None);
        assert_eq!(r633kq_4e1130_v12(0, f1), None);
        assert_eq!(r633kq_4e1130_v9(1, 0xFF), Some(0x1000_0302));
        assert_eq!(
            r633kq_4e1130_msg(1),
            [0x1000_0000 + 0x0080_FF01, 0x1000_0000 + 0x007F_0001]
        );
        assert_eq!(r633kq_4e1130_armed_for(0x3F, 0xFF), (true, true));
    }

    #[test]
    fn r633kq_fn_model() {
        assert_eq!(r633kq_obs("54E0E0.installed"), [1; 7]);
        assert_eq!(r633kq_obs("54E0E0.modgate"), [1; 7]);
        assert_eq!(r633kq_obs("54E0E0.callback"), [0; 7]);
        assert!(r633kq_54e0e0_armed(1, 1, true));
        assert!(!r633kq_54e0e0_armed(1, 1, false));
        assert!(r633kq_54e0e0_armed(0, 1, true) == false);
        assert_eq!(r633kq_54e0e0_key(9, false, true), Some(15));
        assert_eq!(r633kq_54e0e0_key(27, false, true), Some(1));
        assert_eq!(r633kq_54e0e0_key(32, true, true), Some(57));
        assert_eq!(r633kq_54e0e0_key(32, false, true), None);
        assert_eq!(r633kq_54e0e0_key(91, false, true), None);
        assert_eq!(r633kq_54e0e0_key(27, true, false), Some(1));
        assert_eq!(r633kq_54e0e0_key(9, true, false), None);
        assert_eq!(r633kq_54e0e0_key(91, false, false), Some(91));
        assert_eq!(r633kq_54e0e0_key(92, false, false), Some(92));
        assert_eq!(r633kq_54e0e0_key(93, false, false), Some(93));
        assert_eq!(r633kq_54e0e0_key(44, false, false), Some(44));
        assert_eq!(r633kq_54e0e0_key(27, false, false), None);
        assert_eq!(R633KQ_54E0E0_ALT_BIT, 0x2000_0000);
    }

    #[test]
    fn r633kq_464a10_model() {
        assert_eq!(r633kq_obs("464A10.dialog_obj"), [0x69DA0C; 7]);
        let flag = r633kq_obs("464A10.dialog_flag")[0];
        assert_eq!(flag, 0x40);
        assert_eq!(flag & 1, 0);
        assert!(r633kq_464a10_color_visible(true, false));
        assert!(r633kq_464a10_color_visible(false, true));
        assert!(!r633kq_464a10_color_visible(false, false));
        assert!(r633kq_464a10_buy_bit0(100.0, 200.0));
        assert!(!r633kq_464a10_buy_bit0(300.0, 200.0));
        assert!(!r633kq_464a10_dialog_bit0(true));
        assert!(r633kq_464a10_dialog_bit0(false));
        assert_eq!(R633KQ_464A10_DIALOG_OBJ, 0x005B_2650);
    }

    #[test]
    fn r633kq_5139c0_model() {
        assert_eq!(r633kq_obs("5139C0.backfire"), [0; 7]);
        assert_eq!(r633kq_obs("5139C0.logon_pending"), [0; 7]);
        assert_eq!(r633kq_obs("5139C0.logon_auto"), [1; 7]);
        assert_eq!(r633kq_5139c0_wire("Escape"), Some((33, 0x0051_3B00)));
        assert_eq!(r633kq_5139c0_wire("Logon"), Some((33, 0x0051_3C50)));
        assert_eq!(r633kq_5139c0_wire("Create"), Some((33, 0x004A_12B0)));
        assert_eq!(r633kq_5139c0_wire("AccountInfo"), Some((17, 0x0051_3B30)));
        assert_eq!(r633kq_5139c0_wire("Other"), None);
        assert!(r633kq_5139c0_login_visible(true, true));
        assert!(!r633kq_5139c0_login_visible(true, false));
        assert!(!r633kq_5139c0_autologin_reset(0, 1));
        assert!(r633kq_5139c0_autologin_reset(1, 1));
    }

    #[test]
    fn r633kq_466410_model() {
        assert_eq!(r633kq_obs("466410.wallet_slots"), [0; 7]);
        assert_eq!(r633kq_obs("466410.cursor"), [0; 7]);
        let mut out = 7;
        assert_eq!(r633kq_466410_screen(3, &mut out), 2);
        assert_eq!(out, 1);
        out = 7;
        assert_eq!(r633kq_466410_screen(0, &mut out), 2);
        assert_eq!(out, 0);
        out = 0;
        assert_eq!(r633kq_466410_screen(1, &mut out), 2);
        assert_eq!(out, 1);
        assert_eq!(r633kq_466410_loop_iters(0), 1);
        assert_eq!(r633kq_466410_loop_iters(3), 4);
        assert!(r633kq_466410_budget_ok(50, 50));
        assert!(!r633kq_466410_budget_ok(49, 50));
    }

    #[test]
    fn r633kq_515e40_model() {
        assert_eq!(r633kq_obs("515E40.head"), [0x83E5_8955; 7]);
        assert_eq!(r633kq_515e40_key_off(1), Some(50));
        assert_eq!(r633kq_515e40_key_off(2), Some(828));
        assert_eq!(r633kq_515e40_key_off(3), Some(48));
        assert_eq!(r633kq_515e40_key_off(0), None);
        assert_eq!(r633kq_515e40_key_width(1), 2);
        assert_eq!(r633kq_515e40_key_width(2), 1);
        assert_eq!(r633kq_515e40_key_width(3), 2);
        assert_eq!(r633kq_515e40_cmp(1, 7, 7), Some(0));
        assert_eq!(r633kq_515e40_cmp(1, 8, 7), Some(-1));
        assert_eq!(r633kq_515e40_cmp(3, 6, 7), Some(1));
        assert_eq!(r633kq_515e40_cmp(9, 1, 2), None);
        assert_eq!(r633kq_515e40_order(0), 0);
        assert_eq!(R633KQ_515E40_SELECTOR_OFF, 156);
    }

    #[test]
    fn r633kq_4af000_model() {
        assert_eq!(r633kq_obs("4AF000.head"), [0x8955_5153; 7]);
        assert_eq!(r633kq_4af000_colors(true), (-1, -1));
        assert_eq!(r633kq_4af000_colors(false), (-7104, -176));
        assert_eq!(r633kq_4af000_text_y(100, true), 100);
        assert_eq!(r633kq_4af000_text_y(100, false), 122);
        assert!(r633kq_4af000_extra(1));
        assert!(!r633kq_4af000_extra(0));
    }

    #[test]
    fn r633kq_49fbb0_model() {
        let lo = r633kq_obs("49FBB0.scale_lo")[0];
        let hi = r633kq_obs("49FBB0.scale_hi")[0];
        assert_eq!(hi, 0x3FD9_9999);
        assert_eq!(
            f64::from_bits(((hi as u64) << 32) | lo as u64).to_bits(),
            R633KQ_49FBB0_SCALE_F64_BITS
        );
        assert_eq!(r633kq_49fbb0_advance(20), 8);
        assert_eq!(r633kq_49fbb0_advance(10), 4);
        assert_eq!(r633kq_49fbb0_start(1, 100, 8, 3), 76);
        assert_eq!(r633kq_49fbb0_start(4, 100, 8, 3), 76);
        assert_eq!(r633kq_49fbb0_start(2, 100, 8, 3), 88);
        assert_eq!(r633kq_49fbb0_start(5, 100, 8, 3), 88);
        assert_eq!(r633kq_49fbb0_start(0, 100, 8, 3), 100);
        assert_eq!(r633kq_49fbb0_char_y(76, 8, 2), 92);
        assert_eq!(r633kq_49fbb0_char_x(50, 9), 46);
    }

    #[test]
    fn r633kq_571c50_model() {
        assert_eq!(r633kq_obs("571C50.seq"), [1; 7]);
        assert_eq!(
            r633kq_571c50_header(1, [0xA, 0xB, 0xC, 0xD, 0xE]),
            [1, 0xA, 0xB, 0xC, 0xD, 0xE]
        );
        assert_eq!(
            R633KQ_571C50_HEADER_FIELDS,
            [0x005C_7638, 9, 10, 11, 12, 13]
        );
        assert_eq!(r633kq_571c50_seq_next(1), 2);
        let mut seen = Vec::new();
        assert_eq!(r633kq_571c50_scan_bits(0b101, 3, |b| seen.push(b)), 1);
        assert_eq!(seen, vec![0]);
        assert_eq!(r633kq_571c50_record_addr(0x1000, 0), 0x1000 + 136);
        assert_eq!(r633kq_571c50_record_addr(0x1000, 2), 0x1000 + 136 + 200);
        assert_eq!(R633KQ_571C50_VT_OFFSETS, [44, 80]);
    }

    #[test]
    fn r633kq_57a57c_model() {
        assert_eq!(r633kq_obs("57A57C.head"), [0x5557_5653; 7]);
        assert_eq!(r633kq_57a57c_blend_byte(0, 100, 0), 0);
        assert_eq!(r633kq_57a57c_blend_byte(0, 100, 0x8000), 50);
        assert_eq!(r633kq_57a57c_blend_byte(0, 100, 0xFFFF), 0x63);
        assert_eq!(r633kq_57a57c_blend_sample(0, 0x6464, 0x8000), 0x3232);
        assert_eq!(r633kq_57a57c_blend_sample(0x0100, 0x0200, 0x8000), 0x0100);
    }

    #[test]
    fn r633kq_585ee8_model() {
        assert_eq!(r633kq_obs("585EE8.head"), [0x5557_5651; 7]);
        assert_eq!(r633kq_585ee8_plan(1000, 1000, 432, 10), None);
        assert_eq!(
            r633kq_585ee8_plan(0, 1000, 432, 50),
            Some(R633KqRingPlan {
                new_pos: 50,
                wrap: 0,
                first: 50,
                rest: 0,
                zero: 0
            })
        );
        let p = r633kq_585ee8_plan(990, 1000, 432, 30).unwrap();
        assert_eq!(
            (p.new_pos, p.wrap, p.first, p.rest, p.zero),
            (1020, 20, 10, 0, 20)
        );
        let p = r633kq_585ee8_plan(0, 1000, 10, 50).unwrap();
        assert_eq!(
            (p.new_pos, p.wrap, p.first, p.rest, p.zero),
            (50, 0, 10, 40, 0)
        );
        assert_eq!(r633kq_ring_dest(432), 417);
        assert_eq!(r633kq_ring_dest(10), 839);
        assert_eq!(R633KQ_585EE8_ELEM_BYTES, 2);
        assert_eq!(R633KQ_585EE8_FLUSH_ARG, 1);
    }

    #[test]
    fn r633kq_47ec30_model() {
        for label in ["47EC30.c830", "47EC30.c834", "47EC30.c838"] {
            assert_eq!(r633kq_obs(label), [0; 7], "{label}");
        }
        assert_eq!(r633kq_obs("47EC30.pause_timer"), [0xFA; 7]);
        assert_eq!(r633kq_obs("47EC30.pause_word"), [0; 7]);
        assert_eq!(r633kq_obs("47EC30.pause_hi"), [0; 7]);
        assert_eq!(r633kq_obs("47EC30.pause_lo"), [0; 7]);
        assert_eq!(r633kq_obs("47EC30.reset_gate"), [0; 7]);
        let t = r633kq_obs("47EC30.reset_time");
        assert_eq!(t[..5], [0x44; 5]);
        assert_eq!(t[5..], [0xFFFF_FDD8; 2]);
        assert_eq!(r633kq_obs("47EC30.reset_b"), [0; 7]);
        assert_eq!(r633kq_obs("47EC30.reset_c"), [0; 7]);
        let memo = r633kq_obs("47EC30.memo");
        assert_eq!(memo, [0, 0, 0, 0, 0, 0x0321_D740, 0]);
        assert!(r633kq_47ec30_resets(0));
        assert!(!r633kq_47ec30_resets(1));
        assert_eq!(r633kq_47ec30_word(1, 0x1234), 0x0001_1234);
        assert_eq!(r633kq_47ec30_credit_mask(0xFF), 0x7E);
        assert_eq!(R633KQ_47EC30_TIMEOUT, 200);
        assert_eq!(R633KQ_47EC30_PAUSE_TIMER, 0x005B_38D8);
        assert_eq!(R633KQ_47EC30_PAUSE_WORD, 0x0068_C828);
    }

    #[test]
    fn r633kq_464670_model() {
        for label in [
            "464670.buy_a",
            "464670.buy_b",
            "464670.buy_c",
            "464670.buy_d",
            "464670.buy_e",
            "464670.buy_name",
        ] {
            assert_eq!(r633kq_obs(label), [0; 7], "{label}");
        }
        assert!(r633kq_464670_success(100.0, 100.0));
        assert!(r633kq_464670_success(150.0, 100.0));
        assert!(!r633kq_464670_success(99.0, 100.0));
        assert_eq!(R633KQ_464670_RESULT_DWORDS.len(), 5);
        assert_eq!(R633KQ_464670_NAME, 0x0068_22B8);
        assert_eq!(R633KQ_464670_CALLBACK, 0x0046_4600);
    }

    #[test]
    fn r633kq_577840_model() {
        assert_eq!(r633kq_obs("577840.pending_list"), [0; 7]);
        assert_eq!(r633kq_obs("577840.done_list"), [0; 7]);
        assert!(!r633kq_577840_enter(false, true));
        assert!(!r633kq_577840_enter(true, false));
        assert!(r633kq_577840_enter(true, true));
        assert_eq!(R633KQ_577840_CS_OFFSETS, [56, 84, 120, 148]);
        assert_eq!(R633KQ_577840_RETRY_MAX, 4);
        assert_eq!(R633KQ_577840_PENDING_LIST, 0x009E_C374);
        assert_eq!(R633KQ_577840_DONE_LIST, 0x009E_C358);
    }

    #[test]
    fn r633kq_4bc940_model() {
        let g = r633kq_obs("4BC940.table_gate");
        assert_eq!(g, [1, 1, 1, 1, 1, 0, 1]);
        let x0 = r633kq_obs("4BC940.x0");
        let y0 = r633kq_obs("4BC940.y0");
        let x1 = r633kq_obs("4BC940.x1");
        let y1 = r633kq_obs("4BC940.y1");
        assert_eq!(x0, [6, 6, 6, 6, 6, 0x13, 6]);
        assert_eq!(y0, [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x14F, 0x5A]);
        assert_eq!(x1, [6, 6, 6, 6, 6, 0x1B, 6]);
        assert_eq!(y1, [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x177, 0x5A]);
        for i in 0..7 {
            assert_eq!(r633kq_4bc940_gate(g[i], 1, 1), g[i] == 0);
        }
        assert!(!r633kq_4bc940_needs(6, 0x5A, x0[0] as u16, y0[0] as u16));
        assert!(r633kq_4bc940_needs(5, 0x5A, x0[0] as u16, y0[0] as u16));
        assert!(r633kq_4bc940_needs(6, 0x5B, x0[0] as u16, y0[0] as u16));
        assert_eq!(r633kq_4bc940_idx(0x1234_5678), 0x1234);
        assert_eq!(R633KQ_4BC940_TABLE_X, 0x005B_9258);
        assert_eq!(R633KQ_4BC940_TABLE_Y, 0x005B_926E);
    }

    #[test]
    fn r633kq_586478_model() {
        assert_eq!(r633kq_obs("586478.head"), [0x5557_5651; 7]);
        assert_eq!(R633KQ_586478_ELEM_BYTES, 4);
        assert_eq!(R633KQ_586478_FLUSH_ARG, 0);
        assert_eq!(
            r633kq_586478_plan(0, 1000, 432, 50),
            Some(R633KqRingPlan {
                new_pos: 50,
                wrap: 0,
                first: 50,
                rest: 0,
                zero: 0
            })
        );
        let p = r633kq_586478_plan(990, 1000, 432, 30).unwrap();
        assert_eq!(
            (p.new_pos, p.wrap, p.first, p.rest, p.zero),
            (1020, 20, 10, 0, 20)
        );
        let p = r633kq_586478_plan(0, 1000, 10, 50).unwrap();
        assert_eq!(
            (p.new_pos, p.wrap, p.first, p.rest, p.zero),
            (50, 0, 10, 40, 0)
        );
        assert_eq!(r633kq_586478_plan(1000, 1000, 432, 1), None);
    }

    #[test]
    fn r633kq_4862c0_model() {
        assert_eq!(r633kq_obs("4862C0.a4"), [0; 7]);
        assert_eq!(r633kq_obs("4862C0.a0"), [0; 7]);
        assert_eq!(r633kq_obs("4862C0.desc_byte"), [0; 7]);
        assert_eq!(r633kq_obs("4862C0.desc_obj"), [0; 7]);
        assert_eq!(r633kq_obs("4862C0.second_obj"), [0; 7]);
        assert_eq!(r633kq_4862c0_switch_target(0, 1), Some(0x0048_5AD0));
        assert_eq!(r633kq_4862c0_switch_target(1, 0), Some(0x0048_5AF0));
        assert_eq!(r633kq_4862c0_switch_target(2, 0), Some(0x0048_5AA0));
        assert_eq!(r633kq_4862c0_switch_target(3, 0), Some(0x0048_5A70));
        assert_eq!(r633kq_4862c0_switch_target(1, 1), None);
        assert_eq!(r633kq_4862c0_switch_target(4, 0), None);
        assert_eq!(r633kq_4862c0_desc_bit(0), 0x80);
        assert_eq!(r633kq_4862c0_desc_bit(1), 0);
        assert!(r633kq_4862c0_second_enabled(false));
        assert!(!r633kq_4862c0_second_enabled(true));
    }

    #[test]
    fn r633kq_55b940_model() {
        assert_eq!(r633kq_obs("55B940.result"), [0; 7]);
        assert_eq!(r633kq_obs("55B940.message"), [0; 7]);
        assert_eq!(r633kq_55b940_msg(false, "Mode"), "Mode");
        assert_eq!(r633kq_55b940_msg(true, "Mode"), "&unk_5AA7C0");
        assert_eq!(r633kq_55b940_class(-2), 2);
        assert_eq!(r633kq_55b940_class(-1), 1);
        assert_eq!(r633kq_55b940_class(0), 0);
        assert_eq!(r633kq_55b940_class(5), 2);
        assert_eq!(r633kq_55b940_mode_result(false), ("Mode", 0));
        assert_eq!(r633kq_55b940_retry_result(false), ("Retry", -1));
        assert_eq!(r633kq_55b940_retry_result(true), ("&unk_5AA7C0", -1));
    }

    #[test]
    fn r633kq_54e220_model() {
        assert_eq!(r633kq_obs("54E220.hook_gate"), [1; 7]);
        assert_eq!(r633kq_obs("54E220.key_active"), [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(r633kq_obs("54E220.callback"), [0x0054_8DD8; 7]);
        assert!(r633kq_54e220_is_keydown(0x41));
        assert!(!r633kq_54e220_is_keydown(0));
        assert!(!r633kq_54e220_is_keydown(0x0001_0041));
        assert!(r633kq_54e220_install_hook(1, 0));
        assert!(!r633kq_54e220_install_hook(0, 0));
        assert!(!r633kq_54e220_install_hook(1, 7));
    }

    #[test]
    fn r633kq_575870_model() {
        assert_eq!(r633kq_obs("575870.active"), [0; 7]);
        assert_eq!(r633kq_obs("575870.timer"), [0; 7]);
        assert_eq!(r633kq_obs("575870.slot0"), [0; 7]);
        assert_eq!(r633kq_obs("575870.slot15"), [0; 7]);
        assert_eq!(r633kq_obs("575870.cs"), [0; 7]);
        assert_eq!(
            r633kq_575870_action(2),
            R633KqPortAction {
                purge: Some(0xA),
                zero_a: 12,
                zero_b: 16,
                closes: false
            }
        );
        assert_eq!(
            r633kq_575870_action(3),
            R633KqPortAction {
                purge: Some(5),
                zero_a: 560,
                zero_b: 564,
                closes: false
            }
        );
        assert_eq!(
            r633kq_575870_action(4),
            R633KqPortAction {
                purge: Some(0xF),
                zero_a: 0,
                zero_b: 0,
                closes: true
            }
        );
        assert_eq!(r633kq_575870_action(1).purge, None);
        assert_eq!(R633KQ_575870_SLOTS, 16);
        assert!(!r633kq_575870_launch(0));
        assert!(r633kq_575870_launch(1));
    }

    #[test]
    fn r633kq_49d260_model() {
        for label in ["49D260.f570", "49D260.f574", "49D260.f578", "49D260.f57c"] {
            assert_eq!(r633kq_obs(label), [0; 7], "{label}");
        }
        assert_eq!(r633kq_obs("49D260.gstate"), [1; 7]);
        assert_eq!(r633kq_obs("49D260.box"), [0; 7]);
        assert_eq!(r633kq_49d260_total([0.5, 0.25, 0.125, 0.125]), 1.0);
        assert_eq!(R633KQ_49D260_SERIES[0], (3, 0x0072_B570));
        assert_eq!(R633KQ_49D260_SERIES[1], (4, 0x0072_B574));
        assert_eq!(R633KQ_49D260_SERIES[2], (5, 0x0072_B578));
        assert_eq!(R633KQ_49D260_SERIES[3], (6, 0x0072_B57C));
        assert_eq!(R633KQ_49D260_ALPHA.to_bits(), 0x3E99_999A);
    }

    #[test]
    fn r633kq_4f34c0_model() {
        assert_eq!(r633kq_obs("4F34C0.head"), [0x81E5_8955; 7]);
        let expected = [4u32, 5, 8, 9, 12, 13, 16, 17, 20, 21];
        for c in 0..0x30u32 {
            assert_eq!(r633kq_4f34c0_bump(c), r633kq_4f34c0_tree(c), "code {c}");
            assert_eq!(r633kq_4f34c0_bump(c), expected.contains(&c), "code {c}");
        }
        assert_eq!(r633kq_4f34c0_apply(0x100, 4), 0x101);
        assert_eq!(r633kq_4f34c0_apply(0x100, 6), 0x100);
        assert_eq!(r633kq_4f34c0_apply(0x100, 21), 0x101);
    }

    #[test]
    fn r633kq_47cd70_model() {
        assert_eq!(r633kq_obs("47CD70.roll_mod"), [0; 7]);
        assert_eq!(r633kq_obs("47CD70.roll_cur"), [0; 7]);
        assert_eq!(r633kq_obs("47CD70.desc_byte"), [0; 7]);
        for label in [
            "47CD70.t0",
            "47CD70.t1",
            "47CD70.t2",
            "47CD70.t3",
            "47CD70.page",
        ] {
            assert_eq!(r633kq_obs(label), [0; 7], "{label}");
        }
        assert_eq!(r633kq_47cd70_roll(5, 7, 10), 2);
        assert!(r633kq_47cd70_forced_select(3, 9));
        assert!(r633kq_47cd70_forced_select(1, 2));
        assert!(r633kq_47cd70_forced_select(1, 3));
        assert!(!r633kq_47cd70_forced_select(1, 0));
        assert!(!r633kq_47cd70_forced_select(0, 2));
        assert_eq!(R633KQ_47CD70_DESC, [0x007C_3C50, 29, 4]);
        assert_eq!(R633KQ_47CD70_SUCCESS_DWORDS.len(), 4);
        assert_eq!(R633KQ_47CD70_ROLL_MOD, 0x0068_C63C);
    }
}
