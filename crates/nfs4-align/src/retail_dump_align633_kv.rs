//! Round 633 Batch KV -- dump-numeric alignment of 24 functions (507..565 B, callers=0/1).
//!
//! Evidence is limited to the Hex-Rays body, the byte-pinned code in the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`; never raw VA indexing), and the state
//! values read from those dumps into `R633KV_OBS`.
//!
//! All twenty-four code ranges are byte-identical in 7/7 dumps (12773 bytes total).
//! The consts/functions below model the dumped globals/immediates; the tests are
//! table-driven over them and over the per-dump observations.

#![allow(dead_code)]

pub const R633KV_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub struct R633KvFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R633KV_FUNCS: [R633KvFn; 24] = [
    R633KvFn {
        name: "sub_489980",
        ea: 0x00489980,
        size: 507,
        sha256: "a6e316cbcd2efea3712c10e19795aa6aed9dd90f57ba4517690ae613ab1ea2ad",
        fnv64: 0x42081B0F3EE4E9D0,
        semantic: "list comparator dispatch: ctx=global 728B0C; if ctx[140]==-1 compare 488490(ctx,*a1) vs 488490(ctx,*a2): -1 if less, 1 if greater, 0 equal; else dir=4884E0(ctx,ctx[140]), recA/B=488A90(488490(ctx,*aN)); if dir[6]==0 swap; text ptrs rec[1] (fallback empty); switch dir[5]: 0 strcmp, 1 int sscanf %d default 0 difference, 2 float sscanf %f default 0 difference, 3/4/5 callback 49F680/49F590/49F770; default 0",
        test: "r633kv_489980_sort_dispatch",
    },
    R633KvFn {
        name: "sub_53C6A0",
        ea: 0x0053C6A0,
        size: 507,
        sha256: "e88f8c52af66151533bd555b34f8737e060e6706486d9ee1b3b146ee4850c889",
        fnv64: 0xC52DEC078BE20403,
        semantic: "cursor list append: if *a1!=0 ++dword_8AF1D8[60]; if dword_8AF1D8[61]>=8 return 1; idx==0 && dword_8AF1D8[59]!=0: require [59]==*(a1+4), set [58]=a2; idx==0 && [58]!=a2 return 1; colour: self&&(8287C0&1) -> 53B290(idx), 0xFF908080; elif 8AF53C==a2||self -> 0xFFFFFFFF; else 0xFF28B4D7 remapped 0xFF73C8FF; 49F4F0(a1+8, ...); 460580(*(a1+40)>>16, dword_8AF1D8[0]+dword_8AF538+(dword_8AF1D8[4]>>1), dword_8AF1D8[0]); append *(a1+4) to unk_8AF1B0[60+idx++]; if 8AF53C==a2 8AF554=a1; if 4E5530(&dword_8AF090[72*...])-1==a2 || idx>=8: 53B610(); return 1",
        test: "r633kv_53c6a0_color_slots",
    },
    R633KvFn {
        name: "sub_4A8690",
        ea: 0x004A8690,
        size: 514,
        sha256: "c0b0610dd38ecbc92199dcc35dcd4bf7f093a924b3ad772e4cb489e1e6769780",
        fnv64: 0xB434DC91DEEEDEAB,
        semantic: "numeric edit field state machine: word[a1+92] 0=idle,1=editing; a3 key, a2 cursor; idle key 13 && dword[a1+116]!=0: state=1, len[a1+120]=0, memset(a3), sprintf(a1+124, %d, **ptr), byte[a1+8]|=0x20, rc2; editing: key!=13 -> 4A8160(a1+124,12,key,a1+120,1) rc2; key13 -> state=0, len=0, sscanf %d; ok && bounded(byte[a1+94]) && value out of [a1+96,a1+100] -> 4A8640(lo,hi) reject; store **ptr; if [a1+136]!=0 && changed call it; clear 0x20; key27 cancels state/bit; rc2; returns 0/2",
        test: "r633kv_4a8690_edit_step",
    },
    R633KvFn {
        name: "sub_470020",
        ea: 0x00470020,
        size: 516,
        sha256: "bf5ddae83559498331506d4517473dbbb5bdb5443da513531a707a8a811bde0a",
        fnv64: 0xAE3405244C1B39B0,
        semantic: "menu widget text init: dword_7419EC=1; 9 calls 47EE80(name): FUN.TXT1 x=word_5B9268+156 y=word_5B927E; FUN.TXT2 x=5B9258+150 y=5B926E; FUN.TXT3 x=5B925A+150 y=5B9270; FUN.TXT4 x=5B925C+150 y=5B9272; FUN.TXT56 x=5B925E+150 y=low16(5B9274); FUN.TXT7 x=5B9260+150 y=high16(5B9274); FUN.TXT8 x=5B9262+150 y=5B9278; FUN.TXT9 x=5B9264+150 y=5B927A; FUN.TXT10 x=5B9266+150 y=5B927C; write u16 fields +12 and +14 if non-null; return 0",
        test: "r633kv_470020_menu_table",
    },
    R633KvFn {
        name: "sub_45EE50",
        ea: 0x0045EE50,
        size: 520,
        sha256: "17f3ac343353212313f9bc2daadc1b2c36b34ff4f0bb2ac50c29612241f8bb96",
        fnv64: 0x65A9932CA85BDA13,
        semantic: "chat panel init: sprintf(681898, Version: %s, a450); if 517470()!=0 set 7C4BEC=4, 826518=3; byte[*(a1+40)+8]&=0x7E; if 7C4BEC>=2: 492430(a1); 681714=(729284 ? strcmp(...,pause)==0 : (68171C=0)); if 729284==0: 4 buttons 681884[i]=47EE80(bchat/bwhisper/bboot/baddremovebudd) with callbacks 460A10/460A50/53AC90/53AB90, then 53A6E0(); rect 6817F0=275, 6817F4=394, 6817F8=614, 6817FC=409; else 547C8C(_,200), byte |=0x81",
        test: "r633kv_45ee50_menu_layout",
    },
    R633KvFn {
        name: "sub_4B0EA0",
        ea: 0x004B0EA0,
        size: 521,
        sha256: "6eae6dbeebb6205586f2ff27c61c59bacac1c169465a82b3c64f4011036f9d45",
        fnv64: 0x4C07B0E0108B5F38,
        semantic: "field init/seed: if word[a1+120]==0 set 2000; word[a1+96]=0; 47F320(*(a1+28),&v5,a2); if ok && v5: word[a1+118]=*v5; word[a1+124]=word[a1+118]; word[a1+126]=word[a1+120]-1; word[a1+102]=0; then 12x 534620 into words 98,100,104,102,106,116,108,110,112,114,128,130; if (8287C0&1): low/high of dword_7419E8 get 2 more 534620",
        test: "r633kv_4b0ea0_span_init",
    },
    R633KvFn {
        name: "sub_514450",
        ea: 0x00514450,
        size: 523,
        sha256: "ea08ebee50fc87a43ab07af03094824360f0a9dd27601223a9e5bfde97a4a1d3",
        fnv64: 0x218648D2F62EB837,
        semantic: "async session start: w=47EE80(492550(...)); reject null or w[43]==0; 8526AC=w; 547C8C(_,1292); chan=byte[w+158]!=0?2:3; 4E5630(w[43],chan,8526AC,0); 8526AC=0; require byte_85292C!=0 && 480190()==0; 517920(); 517360(_,0); while 517470()!=0 poll with 517890()==0 else 517980,0; copy wide string 85292C to 7C4B30 and 853570; dword_85356C=dword_852960; dword_853568=0; 517360(_, &85356C); poll loop with 853568 guard/pages; require 514FF0()!=0; 852958=time(); 517980(); return 5",
        test: "r633kv_514450_flow_gate",
    },
    R633KvFn {
        name: "sub_584580",
        ea: 0x00584580,
        size: 524,
        sha256: "96db28aa573df068907324278a6410cb4bebf9d78f9e6a6d933a7d3c8540eb89",
        fnv64: 0x66D90CCBC815E4F6,
        semantic: "28-byte frame stream -> 8-byte records (4 i16 -> f32 at struct+4/+8/+12/+16): flush +48 pending via 5663E4; if +40 block bytes call 583E90; else if +36+27 < +32: 565A90, +20=30*+36/28+frame, +48+=28, +36+=28, a2-=28; at frame boundary 565A90(30*+36/28): +36+=28, overshoot=+36-+32, +16-=8*overshoot, +48+=28-overshoot, a2-=28-overshoot; header=566348(+44,+32): if nonnull 4 i16 -> 4 f32, +36=0, +28=header+8; else zero 8*a2, +16+=8*a2, a2=0; leftover a2<0: copy -8*a2 from +24 to +52+8*+40, +40+=-a2, +48+=-a2; return +48",
        test: "r633kv_584580_frame_stream",
    },
    R633KvFn {
        name: "sub_45F060",
        ea: 0x0045F060,
        size: 526,
        sha256: "7b5000fc97032fb53a0fafb21f9d3d6493b84dfbcca813aa820ac6ba56805bb3",
        fnv64: 0x2B71DC56E844003F,
        semantic: "race/menu UI route: 53A7B0(); if word_82650C==0 && word_8264CE==33: 4FBF90, 484B80, return 11; if 82651C==2 && 729288==0 && 517470()==0: clear 7C4D3C / 852EE0+8535AC via 517360 twice when 5168D0()==0 or (517490()!=0 && 516810()==0); if 7C4BEC<2: set byte[*(a1+40)+8]|=0x81 if a1 && *(a1+40), return 0; if 68171C!=0 || 4E9F60()!=0 || 4EA920()==0: if 82650E==0 || 82651C==2 return 0; else zero 681714/6817EC/7C4D3C, return 3; else 4EA9F0, 68171C=v2; if 82651C!=2 return 6; 852EE0=0; if 729288==0 517980(); if 82650E!=0: zero 68171C, two 517360, return 0; return 6",
        test: "r633kv_45f060_route_gate",
    },
    R633KvFn {
        name: "sub_4A8B40",
        ea: 0x004A8B40,
        size: 526,
        sha256: "e89aa6161930653c243606cdc114e59092f8ec59bd57433912ff57fe9921960d",
        fnv64: 0xCD0F5E74340AA4F9,
        semantic: "text input edit state: word[a1+92] 0=idle,1=editing; idle: key 13 only and dword[a1+100]!=0 start: state=1; if dword[a1+96]!=0 strncpy(a2,[96]) else **([100])=HIBYTE(key); byte[([102]>>16)+[100]-1]=0; byte[a1+8]|=0x20; rc2; editing: key13 -> state=0, restore a2 from [96] when set, call [108] when set, clear 0x20; key27 -> state=0, clear 0x20; key8 or 21248 -> erase last byte when strlen([100])+1!=1; other -> append (u8)key when ([102]>>16)>strlen([100]); rc2; else rc0",
        test: "r633kv_4a8b40_key_edit",
    },
    R633KvFn {
        name: "sub_4EF520",
        ea: 0x004EF520,
        size: 526,
        sha256: "b84a77614812a0243d246688d4eb36fc01d8634917ce2584e6f95f33138b33ed",
        fnv64: 0x7593740774D950BD,
        semantic: "per-row string cache: alloc 2*a4*a4+8 via 545990; if a3: four alpha bytes a3+0/+4/+8/+12; per-index dword tables a1+2148/2212/2276 indexed by 4EF310(a1,a3); for i<dword[a1+16]: record=a2+16+8*i, ptr=a2+*(record+4); if word[ptr+4]!=0 && word[ptr+6]!=0: 4EEC50(buf, ptr+19, u16(ptr+4), u16(ptr+2),0,0,a4, alpha bytes, 3 tables); h=4EDBF0(buf[0],buf[1]); dword[a1+7992+4*i]=h; 4EDC50(h,buf+8,buf[1],buf[0]); else slot=0; free buf; return i",
        test: "r633kv_4ef520_cache_slots",
    },
    R633KvFn {
        name: "sub_55B4F0",
        ea: 0x0055B4F0,
        size: 527,
        sha256: "ebf1fa43e43a4b59cafc36a6356481a741b3e504bd014b53b6b97a2ef563d831",
        fnv64: 0x63BF2E6A4F74720A,
        semantic: "palette blit: scale=dword_5C59A4[a1[2]]; src=5748E0(dword_5C3998,a1[1]); n=u16(src+2)*u16(src+4)/2; swap nibbles of each source byte -> src+16..; 548660(a3,A1133C,?,64); if dword_5C5980[mode]==-1 h=55B3A0(src,mode) else h=56C3A0(1,table[mode]); out=55B820(); rows=min(u16(h+4),a1[3]), cols=min(u16(h+2),a1[3]); row loop 548660(dst, (scale*row*a1[3]>>3)+out, dst, (cols*scale)>>3), dst += (scale*width)>>3; if mode 1/2 9E8004(a1[4],out,A1133C) else 9E8004(a1[4],out,0); free src,h,out; return 1",
        test: "r633kv_55b4f0_nibble_blit",
    },
    R633KvFn {
        name: "sub_46A9A0",
        ea: 0x0046A9A0,
        size: 529,
        sha256: "76902accab0f50ec6d296b525d6595f1010b5077864e6ab8c5cbe30d916a9b00",
        fnv64: 0x9CB8EB79B5AC822F,
        semantic: "list walk: do v7=a1[2], v8=a1[3], v4=a1[4], flags=word[a1+6]; flags&1 sets 5B2B94=1 and 9E800C(104,1) on change else clears; if ref=a1[6]!=0: flags&4 copies six f32 a1[32..37] to v7/v8/v4 +24/+28; else flags&2==0 sets identity rects (v7[24]=0,v7[28]=0,v8[24]=1,v8[28]=0,v4[24]=1,v4[28]=1); flags&0x40 sets 5B2B9C=1 and 9E800C(13,1) else clears; id=*(ref+4): when 5B2B90!=id set it and 9E800C(1,id); elif ref==0 && 5B2B90!=0 clear; if ref byte[8]&8: 469840(*(v7+16)); 454CD0(v7,v8,v4); a1=*a1 while a1 && word[a1+4]==1; if 5B2B94!=0 clear and 9E800C(104,0); return a1",
        test: "r633kv_46a9a0_chain_rects",
    },
    R633KvFn {
        name: "sub_573DE0",
        ea: 0x00573DE0,
        size: 530,
        sha256: "8c0532ea27534e0f23864f4f12a74023473834fc5f11c5f26fa8439a212f9289",
        fnv64: 0x5C75F4989682CD1D,
        semantic: "display/render init: height = arg==0?480 : arg==-1?768 : arg; 580780(a1,height); if 5C3908==0: r=580620(), return if 0; atexit(573D50); 5C39BC=func; q=5808F0(1); code = height==502?17 : height==822?18 : q==0?1:q; 9E7FF8(code,2,1); free 5C44D4/5C44D8/5C450C/5C4510 via 56AEF0 and zero; if 5C3984!=0: 551E40 then clear; 5C3908=1; 574140(); if 5C3938>1 574140(); 5C3928=5C44AC; 5C392C=5C44B0; 5C3930=(u8)5C44C4; RegFlushKey(HKEY_CLASSES_ROOT); return 1",
        test: "r633kv_573de0_mode_init",
    },
    R633KvFn {
        name: "sub_585C20",
        ea: 0x00585C20,
        size: 532,
        sha256: "371ddbf856469ca2fd8fdcb39c52776db614edf7387eae3c0de8c4b0041f3194",
        fnv64: 0x29AC98BE2F79ED81,
        semantic: "28-byte frame -> 4-byte (4 u16) stream: flush +40 pending via 5663E4; while a2>0: if +32 block feed 585500(+32,+44,+16,a2); else if +28+27 >= +24: if frame head exists 587FB0(v=15*+28/28, +12); +28+=28; base=+24; overshoot=+28-base; a2-=28-overshoot; +16-=4*overshoot; +40+=28-overshoot; header=566348(+36,base); +20=header; if header: word[+6]=h[0], word[+4]=h[1], word[+10]=h[2], word[+8]=h[3], +28=0, +20=h+8; else zero 4*a2, +16+=4*a2, a2=0; else 587FB0(15*+28/28), +40+=28, +28+=28, a2-=28; leftover a2<0: copy 4*-a2 from +16 to +44+4*+32, +32+=-a2, +40+=-a2; return +40",
        test: "r633kv_585c20_frame_stream",
    },
    R633KvFn {
        name: "sub_479600",
        ea: 0x00479600,
        size: 536,
        sha256: "f0c488e340514429fd199de76491001b161ba0820ecb9dc226eba180092a6459",
        fnv64: 0x08E62699F43D4C59,
        semantic: "control HUD layout: mode 7C4BEC==1 -> base 15 else 19; if 729284!=0: bar=200; mode1 -> width 110, x0 60 else width 165, x0 150; banner 17; gap 125; else bar=153; mode1 -> x0 200 else 267; width 113; gap 70; banner 20; build localized path from 4FC9D0()+control.qfs, 4922C0(); four pairs 534620 -> u16 at 68C32C..68C338; loop i=0..11 sprintf(jy%2d), space->0, word[68C3DA+i]=534620(); word[a1+88]=-1; return 479B20()",
        test: "r633kv_479600_layout_table",
    },
    R633KvFn {
        name: "sub_4A9450",
        ea: 0x004A9450,
        size: 541,
        sha256: "f8d5cfc9b8b31e2d48c2fffd5f55814272578efb1431ba89c895e3c43fbf0de3",
        fnv64: 0x463653430C43651B,
        semantic: "float text field draw: copy 256-byte template 7417D0; colour = a2!=0 ? 0xFFFFE440 : 0xFF34F9D5; x=word[a1+12], y=word[a1+14]; 49F4B0(0); if icon [a1+88]: v11=49F240(icon), 49F990(icon,x,0,y,0,colour); if [a1+116]: word[a1+92]==1 -> sprintf(%s,a1+128), 49FA40(str,v11+x,0,y,0,-1,dword[a1+120],3,-1,1); else prec=(1..6)?dword[a1+124]:6; suffix tag byte[a1+104] 1 with [a1+108] or 2 with [a1+112] -> %.*f %s of **(float**)[116] else %.*f; 49F990; return 0",
        test: "r633kv_4a9450_value_text",
    },
    R633KvFn {
        name: "sub_4B2290",
        ea: 0x004B2290,
        size: 542,
        sha256: "87618e28ff1ecca8c680dd95fb7a4e4c950aeaddb2b5416c08f17fbf75886457",
        fnv64: 0x97F5C4844A6F3F25,
        semantic: "drag-scroll HUD: pressed=4EC810()==13; 4B2230(); 741A4C=a2; 5B9308=(int)(5B9308+flt_741A50); 5B930C=(int)(5B930C+flt_741A54); colour=a2?0xFFFFFFFF:0xFF000040; if 8287C0&1 469170(6,1); 537950(colour); if 8287C0&1 469170(6,0); 4B1BA0(u16(a1+10),u16(a1+12),192,320,&5B9308,&5B930C,&5B9304); if dragging 741A40!=0: if !pressed: clear 741A40, byte[a1+8]&=~0x20, return 0; else add 821B30-741A44 and 821B34-741A48, save; elif pressed && 741A4C!=0: save 741A44=821B30, 741A48=821B34, flt_741A50=741A40, flt_741A54=741A40, 741A40=1, byte[a1+8]|=0x20; return 0",
        test: "r633kv_4b2290_drag_scroll",
    },
    R633KvFn {
        name: "sub_5857A4",
        ea: 0x005857A4,
        size: 544,
        sha256: "5f2172baa12379eafb8240845310c010ecc9cef2e7c4143feef7192d966bc559",
        fnv64: 0x651A639C9A3B0B7E,
        semantic: "4-byte item queue splice: item = 2 u16; out=a3; limit=+38>>16; if limit>=a2: copy a2 pairs from a1+44/+46 to out, compact remaining pairs down by 4*i into +44, word[+40]=removed, return 1; else copy limit pairs; rem=a2-limit; chunk=min(+32-+28-27,rem) clamped >=0; +0=chunk; +12=30*+28/28 + +20; 587FB0; frame shift bookkeeping on +28 with chunk, +16-=4*overshoot; save words +6/+4/+10/+8 to +264/+266/+268/+270; *(dword*)(+272)=58557C; if rem-chunk>0 call 58557C(v4,rem-chunk,out); return 1",
        test: "r633kv_5857a4_queue_transfer",
    },
    R633KvFn {
        name: "sub_583A00",
        ea: 0x00583A00,
        size: 545,
        sha256: "b8a63781758e2b8685de6df762a385b9241a730dbe2cb0b3fea66e2b26f0dd4f",
        fnv64: 0xEEE61600FBDC7932,
        semantic: "28-byte frame -> 8-byte float pair stream: flush +40 via 5663E4; if +32 block feed 5833B0(+32,+44,+16,a2); else if +28+27 >= +24: if +24>+28: 565C10(v=15*+28/28,+12); +28+=28; overshoot=+28-+24; a2-=28-overshoot; +16-=4*overshoot; +40+=28-overshoot; header=566348(+36,+24); +20=header; if header: *(f32*)+4=h[0], *(f32*)+8=h[1], +28=0, +20=h+8; else zero 4*a2, +16+=4*a2, a2=0; else n=min(28*((+24-+28)/28), 28*((a2+27)/28)); 565C10(15*+28/28); +40+=n; +28+=n; a2-=n; leftover a2<0: copy 4*-a2 to +44+4*+32, +32+=-a2, +40+=-a2; return +40",
        test: "r633kv_583a00_frame_stream",
    },
    R633KvFn {
        name: "sub_518D10",
        ea: 0x00518D10,
        size: 552,
        sha256: "6d50b900f168f322c00f019942bce5db7f0be6c184048d6c191d27b2edc4944b",
        fnv64: 0x3A621BBDFD4D1DD8,
        semantic: "global key handler: return unless word_82650E==0; key a2: 513/521/541/672 -> memset + word_82650E=1; 527 -> memset + word_82650E gets cx (decompiled value open); 514 -> if 82650C!=0: obj=518B50(*(a3)); else require memcmp(byte_826178,a3,4)==0, set 82650E=1, obj=518B50(*(a3)); if obj call vtable+7; 515 -> if 82650C!=0: if 8535E8!=*(a3) 4F2C20(a3+4,*(a3)); else if byte[a3+100]==1: dword_826168[0]=1, dword_826178=*(a3); other keys return",
        test: "r633kv_518d10_key_dispatch",
    },
    R633KvFn {
        name: "sub_49A710",
        ea: 0x0049A710,
        size: 556,
        sha256: "998f9f609d7eea872a13e679a0952b5386a1826fd115c3637e344a3ed499015c",
        fnv64: 0xAA9529FA45B6A3EF,
        semantic: "record comparator: mode=dword_72B408; v5=*a1, v6=*a2; mode 1/4: dword[v5+784] vs dword[v6+784] ascending; mode 2: stricmp(a3,v6+4); mode 3: stricmp(a3,v6+15); mode 5: float[v5+788] vs [v6+788] (a<b -> 1, a>b -> -1); mode 6: word[v5+792] same inverted; mode 7: dword[v5+796] same inverted; if primary==0: tiebreak ascending dword[v5+784] vs [v6+784], return 0 when equal",
        test: "r633kv_49a710_sort_modes",
    },
    R633KvFn {
        name: "sub_585040",
        ea: 0x00585040,
        size: 564,
        sha256: "1e5680f8bf96a5dfef69a943f8b6e466ee4be9d961a02ca8555f83a72624ac57",
        fnv64: 0xE488897B274C52C1,
        semantic: "28-byte frame -> 2-byte u16 stream with 8-byte header: flush +32 via 5663E4; while a2>0: if word[+36]!=0 feed 5849C0(u16(+34>>16),+38,+12,a2); else if +24+27 >= +20: if +20>+24: 587F00(v=15*+24/28,+8); +24+=28; overshoot=+24-+20; +12-=2*overshoot; +32+=28-overshoot; a2-=28-overshoot; header=566348(+28,+20); +16=header; if header: word[+6]=h[0], word[+4]=h[1], +24=0, +16=h+8; else zero 2*a2, +12+=2*a2, a2=0; else n=min(28*((+20-+24)/28), 28*((a2+27)/28)); 587F00(15*+24/28); +32+=n; +24+=n; a2-=n; leftover a2<0: copy 2*-a2 to +38+2*capacity, word[+36]+=-a2, +32+=-a2; return +32",
        test: "r633kv_585040_short_stream",
    },
    R633KvFn {
        name: "sub_4A99E0",
        ea: 0x004A99E0,
        size: 565,
        sha256: "6435a2193742b2e8a18438449bbcebdc349e7bc5d6fd71aaf9391a57a6f30531",
        fnv64: 0xB9500A9AEC5C60AA,
        semantic: "scaled float text field draw: copy 256-byte template 7418D0; colour = a2!=0 ? 0xFFFFE440 : 0xFF34F9D5; x=word[a1+12], y=word[a1+14]; 49F4B0(0); icon [a1+88] via 49F240/49F990(colour); if [a1+116]: word[a1+92]==1 -> sprintf(%s,a1+128), 49FA40(...,-1,dword[a1+120],3,0xFF800000,1); else prec=(1..6)?dword[a1+124]:6; suffix tag 1 with [a1+108] or 2 with [a1+112] -> %.*f %s else %.*f, value = (double)**(int**)[116] * flt_59810B (0x37800000); 49F990; return 0",
        test: "r633kv_4a99e0_scaled_text",
    },
];

pub const R633KV_TOTAL_BYTES: u32 = 12773;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R633KV_DUMPS)
// ---------------------------------------------------------------------------

pub const R633KV_OBS: &[(&str, u32, [u32; 7])] = &[
    ("489980.ctx", 0x00728B0C, [0; 7]),
    ("53C6A0.flags", 0x008287C0, [0x00000008; 7]),
    ("53C6A0.cnt60", 0x008AF2C8, [0; 7]),
    ("53C6A0.cnt61", 0x008AF2CC, [0; 7]),
    (
        "53C6A0.slot0",
        0x008AF1B0,
        [
            0x091FB148, 0x0686B148, 0x0691B148, 0x0688B148, 0x0686B148, 0x0686B148, 0x067EB148,
        ],
    ),
    ("53C6A0.cur", 0x008AF53C, [0; 7]),
    ("470020.enabled", 0x007419EC, [0; 7]),
    (
        "470020.u9258",
        0x005B9258,
        [
            0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x001B0013, 0x00060006,
        ],
    ),
    (
        "470020.u925A",
        0x005B925A,
        [
            0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x0025001B, 0x00060006,
        ],
    ),
    (
        "470020.u925C",
        0x005B925C,
        [
            0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x002F0025, 0x00060006,
        ],
    ),
    (
        "470020.u925E",
        0x005B925E,
        [
            0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x003A002F, 0x00060006,
        ],
    ),
    (
        "470020.u9260",
        0x005B9260,
        [
            0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x0044003A, 0x00060006,
        ],
    ),
    (
        "470020.u9262",
        0x005B9262,
        [
            0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x004E0044, 0x00060006,
        ],
    ),
    (
        "470020.u9264",
        0x005B9264,
        [
            0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x0058004E, 0x00060006,
        ],
    ),
    (
        "470020.u9266",
        0x005B9266,
        [
            0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00620058, 0x00060006,
        ],
    ),
    (
        "470020.u9268",
        0x005B9268,
        [
            0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x006C0062, 0x00060006,
        ],
    ),
    (
        "470020.u926E",
        0x005B926E,
        [
            0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x0177014F, 0x005A005A,
        ],
    ),
    (
        "470020.u9270",
        0x005B9270,
        [
            0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x019F0177, 0x005A005A,
        ],
    ),
    (
        "470020.u9272",
        0x005B9272,
        [
            0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x01C7019F, 0x005A005A,
        ],
    ),
    (
        "470020.u9274",
        0x005B9274,
        [
            0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x01EF01C7, 0x005A005A,
        ],
    ),
    (
        "470020.u9278",
        0x005B9278,
        [
            0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x023F0217, 0x005A005A,
        ],
    ),
    (
        "470020.u927A",
        0x005B927A,
        [
            0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x0267023F, 0x005A005A,
        ],
    ),
    (
        "470020.u927C",
        0x005B927C,
        [
            0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x028F0267, 0x005A005A,
        ],
    ),
    (
        "470020.u927E",
        0x005B927E,
        [
            0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x02B7028F, 0x005A005A,
        ],
    ),
    ("45EE50.mode", 0x007C4BEC, [0; 7]),
    ("45EE50.force_panel", 0x00826518, [0; 7]),
    ("45EE50.hud_mode", 0x00681714, [0; 7]),
    ("45EE50.w681714", 0x00681714, [0; 7]),
    ("45EE50.d68171C", 0x0068171C, [0; 7]),
    ("45EE50.r6817F0", 0x006817F0, [0; 7]),
    ("45EE50.r6817F4", 0x006817F4, [0; 7]),
    ("45EE50.r6817F8", 0x006817F8, [0; 7]),
    ("45EE50.r6817FC", 0x006817FC, [0; 7]),
    ("45EE50.b681884", 0x00681884, [0; 7]),
    (
        "45EE50.pause_flag",
        0x00729284,
        [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0, 0x00000001,
        ],
    ),
    ("4B0EA0.flag", 0x008287C0, [0x00000008; 7]),
    ("4B0EA0.seed", 0x007419E8, [0; 7]),
    ("514450.v8526AC", 0x008526AC, [0; 7]),
    ("514450.v85292C", 0x0085292C, [0; 7]),
    ("514450.v85356C", 0x0085356C, [0; 7]),
    ("514450.v853568", 0x00853568, [0; 7]),
    ("514450.v852960", 0x00852960, [0; 7]),
    ("514450.v852958", 0x00852958, [0; 7]),
    ("45F060.w82650C", 0x0082650C, [0x00000001; 7]),
    ("45F060.w8264CE", 0x008264CE, [0; 7]),
    ("45F060.d82651C", 0x0082651C, [0; 7]),
    ("45F060.d729288", 0x00729288, [0; 7]),
    ("45F060.v7C4D3C", 0x007C4D3C, [0; 7]),
    ("45F060.v852EE0", 0x00852EE0, [0; 7]),
    ("45F060.v8535AC", 0x008535AC, [0; 7]),
    ("45F060.w82650E", 0x0082650E, [0; 7]),
    ("45F060.d68171C", 0x0068171C, [0; 7]),
    ("45F060.d6817EC", 0x006817EC, [0; 7]),
    ("45F060.d7C4BEC", 0x007C4BEC, [0; 7]),
    ("45F060.w681714", 0x00681714, [0; 7]),
    ("55B4F0.arrA", 0x005C59A4, [0; 7]),
    ("55B4F0.ctx", 0x005C3998, [0; 7]),
    ("55B4F0.tbl", 0x005C5980, [0xFFFFFFFF; 7]),
    ("55B4F0.vA1133C", 0x00A1133C, [0, 0, 0, 0, 0, 0x00FFFFFF, 0]),
    ("46A9A0.v5B2B94", 0x005B2B94, [0; 7]),
    ("46A9A0.v5B2B9C", 0x005B2B9C, [0; 7]),
    (
        "46A9A0.v5B2B90",
        0x005B2B90,
        [
            0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0,
        ],
    ),
    ("573DE0.inited", 0x005C3908, [0x00000001; 7]),
    ("573DE0.atexit", 0x005C39BC, [0x00573D80; 7]),
    (
        "573DE0.p44D4",
        0x005C44D4,
        [
            0x052E00A8, 0x029500A8, 0x02A000A8, 0x029700A8, 0x029500A8, 0x029500A8, 0x028D00A8,
        ],
    ),
    (
        "573DE0.p44D8",
        0x005C44D8,
        [
            0x052E0830, 0x02950830, 0x02A00830, 0x02970830, 0x02950830, 0x02950830, 0x028D0830,
        ],
    ),
    (
        "573DE0.p450C",
        0x005C450C,
        [
            0x052E00A8, 0x029500A8, 0x02A000A8, 0x029700A8, 0x029500A8, 0x029500A8, 0x028D00A8,
        ],
    ),
    (
        "573DE0.p4510",
        0x005C4510,
        [
            0x052E0830, 0x02950830, 0x02A00830, 0x02970830, 0x02950830, 0x02950830, 0x028D0830,
        ],
    ),
    ("573DE0.v3984", 0x005C3984, [0; 7]),
    ("573DE0.c3938", 0x005C3938, [0x00000002; 7]),
    ("573DE0.w3928", 0x005C3928, [0x00000280; 7]),
    ("573DE0.w392C", 0x005C392C, [0x000001E0; 7]),
    ("573DE0.w3930", 0x005C3930, [0x00000010; 7]),
    ("573DE0.w44AC", 0x005C44AC, [0x00000280; 7]),
    ("573DE0.w44B0", 0x005C44B0, [0x000001E0; 7]),
    ("573DE0.w44C4", 0x005C44C4, [0x00017810; 7]),
    ("479600.mode", 0x007C4BEC, [0; 7]),
    (
        "479600.v729284",
        0x00729284,
        [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0, 0x00000001,
        ],
    ),
    ("479600.v5B37E8", 0x005B37E8, [0x00000014; 7]),
    ("479600.v729290", 0x00729290, [0, 0, 0, 0, 0, 0x0321D740, 0]),
    ("479600.d68C340", 0x0068C340, [0; 7]),
    ("479600.d68C440", 0x0068C440, [0; 7]),
    ("479600.d68C438", 0x0068C438, [0; 7]),
    ("479600.d68C43C", 0x0068C43C, [0; 7]),
    ("479600.d68C32C", 0x0068C32C, [0; 7]),
    ("479600.d68C338", 0x0068C338, [0; 7]),
    ("479600.d68C33C", 0x0068C33C, [0; 7]),
    ("4A9450.tmpl", 0x007417D0, [0; 7]),
    ("4B2290.d741A4C", 0x00741A4C, [0; 7]),
    ("4B2290.w5B9308", 0x005B9308, [0x000004D2; 7]),
    ("4B2290.w5B930C", 0x005B930C, [0x000004D2; 7]),
    ("4B2290.v741A40", 0x00741A40, [0; 7]),
    ("4B2290.v741A44", 0x00741A44, [0; 7]),
    ("4B2290.v741A48", 0x00741A48, [0; 7]),
    ("4B2290.v741A50", 0x00741A50, [0; 7]),
    ("4B2290.v741A54", 0x00741A54, [0; 7]),
    (
        "4B2290.w821B30",
        0x00821B30,
        [
            0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x00000167, 0x00000038,
        ],
    ),
    (
        "4B2290.w821B34",
        0x00821B34,
        [
            0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000000CA, 0x00000067,
        ],
    ),
    ("4B2290.f5B9304", 0x005B9304, [0x449A4000; 7]),
    ("518D10.w82650C", 0x0082650C, [0x00000001; 7]),
    ("518D10.w82650E", 0x0082650E, [0; 7]),
    ("518D10.d826168", 0x00826168, [0; 7]),
    ("518D10.b826178", 0x00826178, [0; 7]),
    ("518D10.d8535E8", 0x008535E8, [0; 7]),
    ("49A710.mode", 0x0072B408, [0; 7]),
    ("4A99E0.tmpl", 0x007418D0, [0; 7]),
    ("4A99E0.scale", 0x0059810B, [0x37800000; 7]),
];

pub fn r633kv_obs(label: &str) -> [u32; 7] {
    for o in R633KV_OBS {
        if o.0 == label {
            return o.2;
        }
    }
    panic!("unknown observation label: {label}");
}

pub fn r633kv_obs_at(ea: u32) -> [u32; 7] {
    for o in R633KV_OBS {
        if o.1 == ea {
            return o.2;
        }
    }
    panic!("unknown observation address: {ea:#010X}");
}

// ---------------------------------------------------------------------------
// 489980 -- list comparator dispatch
// ---------------------------------------------------------------------------

pub const R633KV_489980_CTX: u32 = 0x0072_8B0C;
pub const R633KV_489980_MODE_FIELD: u32 = 140;
pub const R633KV_489980_ORDER_DWORD: u32 = 6;
pub const R633KV_489980_KIND_DWORD: u32 = 5;
pub const R633KV_489980_DIRECT_MODE: i32 = -1;
pub const R633KV_489980_CALLBACKS: [u32; 3] = [0x0049_F680, 0x0049_F590, 0x0049_F770];

pub fn r633kv_489980_order(a: u32, b: u32) -> i32 {
    if a > b {
        1
    } else if a < b {
        -1
    } else {
        0
    }
}

pub fn r633kv_489980_parsed(success: bool, value: i32) -> i32 {
    if success {
        value
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 53C6A0 -- cursor/list append and colour selection
// ---------------------------------------------------------------------------

pub const R633KV_53C6A0_LIMIT: u32 = 8;
pub const R633KV_53C6A0_SLOTS: [u32; 4] = [60, 61, 59, 58];
pub const R633KV_53C6A0_COLOR_ALT: u32 = 0xFF90_8080;
pub const R633KV_53C6A0_COLOR_NONE: u32 = 0xFFFF_FFFF;
pub const R633KV_53C6A0_COLOR_LIVE: u32 = 0xFF28_B4D7;
pub const R633KV_53C6A0_COLOR_QUIET: u32 = 0xFF73_C8FF;

pub fn r633kv_53c6a0_full(count: u32) -> bool {
    count >= R633KV_53C6A0_LIMIT
}

pub fn r633kv_53c6a0_color(self_key: bool, same_target: bool, flag_bit: bool) -> u32 {
    let v6 = if self_key && flag_bit {
        R633KV_53C6A0_COLOR_ALT
    } else if same_target || self_key {
        R633KV_53C6A0_COLOR_NONE
    } else {
        R633KV_53C6A0_COLOR_LIVE
    };
    if v6 == R633KV_53C6A0_COLOR_LIVE {
        R633KV_53C6A0_COLOR_QUIET
    } else {
        v6
    }
}

// ---------------------------------------------------------------------------
// 4A8690 -- numeric text edit state machine
// ---------------------------------------------------------------------------

pub const R633KV_4A8690_KEY_ENTER: u16 = 13;
pub const R633KV_4A8690_KEY_ESC: u16 = 27;
pub const R633KV_4A8690_DIGIT_LIMIT: u32 = 12;
pub const R633KV_4A8690_EDIT_BIT: u8 = 0x20;
pub const R633KV_4A8690_STATE_FIELD: u32 = 92;
pub const R633KV_4A8690_EDIT_BUF: u32 = 124;
pub const R633KV_4A8690_EDIT_LEN: u32 = 120;
pub const R633KV_4A8690_MIN_FIELD: u32 = 96;
pub const R633KV_4A8690_MAX_FIELD: u32 = 100;
pub const R633KV_4A8690_BOUNDED_BYTE: u32 = 94;
pub const R633KV_4A8690_VALUE_PTR: u32 = 116;
pub const R633KV_4A8690_CALLBACK: u32 = 136;

pub const R633KV_4A8690_IGNORE: u8 = 0;
pub const R633KV_4A8690_START: u8 = 1;
pub const R633KV_4A8690_APPEND: u8 = 2;
pub const R633KV_4A8690_COMMIT: u8 = 3;
pub const R633KV_4A8690_CANCEL: u8 = 4;

pub fn r633kv_4a8690_step(state: u16, key: u16) -> u8 {
    match state {
        0 if key == R633KV_4A8690_KEY_ENTER => R633KV_4A8690_START,
        0 => R633KV_4A8690_IGNORE,
        1 => match key {
            R633KV_4A8690_KEY_ENTER => R633KV_4A8690_COMMIT,
            R633KV_4A8690_KEY_ESC => R633KV_4A8690_CANCEL,
            _ => R633KV_4A8690_APPEND,
        },
        _ => R633KV_4A8690_IGNORE,
    }
}

pub fn r633kv_4a8690_range_ok(parse_ok: bool, bounded: bool, value: i32, lo: i32, hi: i32) -> bool {
    parse_ok && (!bounded || (value >= lo && value <= hi))
}

pub fn r633kv_4a8690_commit(old: i32, new: i32) -> (i32, bool) {
    (new, old != new)
}

// ---------------------------------------------------------------------------
// 470020 -- nine-item menu text widget init
// ---------------------------------------------------------------------------

pub const R633KV_470020_FLAG: u32 = 0x0074_19EC;
pub const R633KV_470020_X_STEP: u16 = 150;
pub const R633KV_470020_Y_STEP: u16 = 156;
pub const R633KV_470020_WIDGET_X: u32 = 12;
pub const R633KV_470020_WIDGET_Y: u32 = 14;

pub struct R633kv470020Row {
    pub name: &'static str,
    pub x_addr: u32,
    pub x_add: u16,
    pub y_addr: u32,
    pub y_high: bool,
    pub pair_x: u16,
    pub dialog_x: u16,
    pub pair_y: u16,
    pub dialog_y: u16,
}

pub const R633KV_470020_ROWS: [R633kv470020Row; 9] = [
    R633kv470020Row {
        name: "FUN.TXT1",
        x_addr: 0x005B_9268,
        x_add: 156,
        y_addr: 0x005B_927E,
        y_high: false,
        pair_x: 162,
        dialog_x: 254,
        pair_y: 90,
        dialog_y: 655,
    },
    R633kv470020Row {
        name: "FUN.TXT2",
        x_addr: 0x005B_9258,
        x_add: 150,
        y_addr: 0x005B_926E,
        y_high: false,
        pair_x: 156,
        dialog_x: 169,
        pair_y: 90,
        dialog_y: 335,
    },
    R633kv470020Row {
        name: "FUN.TXT3",
        x_addr: 0x005B_925A,
        x_add: 150,
        y_addr: 0x005B_9270,
        y_high: false,
        pair_x: 156,
        dialog_x: 177,
        pair_y: 90,
        dialog_y: 375,
    },
    R633kv470020Row {
        name: "FUN.TXT4",
        x_addr: 0x005B_925C,
        x_add: 150,
        y_addr: 0x005B_9272,
        y_high: false,
        pair_x: 156,
        dialog_x: 187,
        pair_y: 90,
        dialog_y: 415,
    },
    R633kv470020Row {
        name: "FUN.TXT56",
        x_addr: 0x005B_925E,
        x_add: 150,
        y_addr: 0x005B_9274,
        y_high: false,
        pair_x: 156,
        dialog_x: 197,
        pair_y: 90,
        dialog_y: 455,
    },
    R633kv470020Row {
        name: "FUN.TXT7",
        x_addr: 0x005B_9260,
        x_add: 150,
        y_addr: 0x005B_9274,
        y_high: true,
        pair_x: 156,
        dialog_x: 208,
        pair_y: 90,
        dialog_y: 495,
    },
    R633kv470020Row {
        name: "FUN.TXT8",
        x_addr: 0x005B_9262,
        x_add: 150,
        y_addr: 0x005B_9278,
        y_high: false,
        pair_x: 156,
        dialog_x: 218,
        pair_y: 90,
        dialog_y: 535,
    },
    R633kv470020Row {
        name: "FUN.TXT9",
        x_addr: 0x005B_9264,
        x_add: 150,
        y_addr: 0x005B_927A,
        y_high: false,
        pair_x: 156,
        dialog_x: 228,
        pair_y: 90,
        dialog_y: 575,
    },
    R633kv470020Row {
        name: "FUN.TXT10",
        x_addr: 0x005B_9266,
        x_add: 150,
        y_addr: 0x005B_927C,
        y_high: false,
        pair_x: 156,
        dialog_x: 238,
        pair_y: 90,
        dialog_y: 615,
    },
];

pub fn r633kv_470020_x(raw: u32, x_add: u16) -> u16 {
    (raw as u16).wrapping_add(x_add)
}

pub fn r633kv_470020_y(raw: u32, high: bool) -> u16 {
    if high {
        (raw >> 16) as u16
    } else {
        raw as u16
    }
}

// ---------------------------------------------------------------------------
// 45EE50 -- chat panel init
// ---------------------------------------------------------------------------

pub const R633KV_45EE50_FLAG: u32 = 0x007C_4BEC;
pub const R633KV_45EE50_FORCE_FLAG: u32 = 4;
pub const R633KV_45EE50_FORCE_PANEL: u32 = 3;
pub const R633KV_45EE50_HUD_MODE: u32 = 0x0082_6518;
pub const R633KV_45EE50_BUTTONS: [(&str, u32); 4] = [
    ("bchat", 0x0046_0A10),
    ("bwhisper", 0x0046_0A50),
    ("bboot", 0x0053_AC90),
    ("baddremovebudd", 0x0053_AB90),
];
pub const R633KV_45EE50_LAYOUT: [u32; 4] = [0x0068_17F0, 0x0068_17F4, 0x0068_17F8, 0x0068_17FC];
pub const R633KV_45EE50_LAYOUT_VALUES: [u32; 4] = [275, 394, 614, 409];
pub const R633KV_45EE50_PANEL_MASKS: [u8; 2] = [0x7E, 0x81];

pub fn r633kv_45ee50_layout(active: bool) -> [u32; 4] {
    if active {
        R633KV_45EE50_LAYOUT_VALUES
    } else {
        [0; 4]
    }
}

// ---------------------------------------------------------------------------
// 4B0EA0 -- field state/seed init
// ---------------------------------------------------------------------------

pub const R633KV_4B0EA0_DEFAULT_SPAN: u16 = 2000;
pub const R633KV_4B0EA0_STATE_FIELDS: [u32; 12] =
    [98, 100, 104, 102, 106, 116, 108, 110, 112, 114, 128, 130];
pub const R633KV_4B0EA0_SPAN_FIELD: u32 = 120;
pub const R633KV_4B0EA0_FIRST_LAST_FIELD: u32 = 118;
pub const R633KV_4B0EA0_LAST_FIELD: u32 = 126;
pub const R633KV_4B0EA0_SEED_PAIR: u32 = 0x0074_19E8;

pub fn r633kv_4b0ea0_span(current: u16) -> u16 {
    if current == 0 {
        R633KV_4B0EA0_DEFAULT_SPAN
    } else {
        current
    }
}

pub fn r633kv_4b0ea0_last(span: u16) -> u16 {
    span.wrapping_sub(1)
}

pub fn r633kv_4b0ea0_seed_count(flag_bit: bool) -> u32 {
    if flag_bit {
        14
    } else {
        12
    }
}

// ---------------------------------------------------------------------------
// 514450 -- async session start flow
// ---------------------------------------------------------------------------

pub const R633KV_514450_WAIT_MS: u32 = 1292;
pub const R633KV_514450_SUCCESS: u32 = 5;
pub const R633KV_514450_FAILURE: u32 = 0;

pub fn r633kv_514450_mode(flag: u8) -> u32 {
    if flag != 0 {
        2
    } else {
        3
    }
}

pub fn r633kv_514450_status(ok: bool) -> u32 {
    if ok {
        R633KV_514450_SUCCESS
    } else {
        R633KV_514450_FAILURE
    }
}

// ---------------------------------------------------------------------------
// 584580 -- 28-byte frame stream with 4 x i16 -> f32 output
// ---------------------------------------------------------------------------

pub const R633KV_584580_FRAME_BYTES: u32 = 28;
pub const R633KV_584580_HEADER_BYTES: u32 = 8;
pub const R633KV_584580_OUTPUT_STRIDE: u32 = 8;
pub const R633KV_584580_OUTPUT_FIELDS: u32 = 4;
pub const R633KV_584580_SCALE_NUM: u32 = 30;
pub const R633KV_584580_SCALE_DEN: u32 = 28;
pub const R633KV_584580_AHEAD: u32 = 27;

pub fn r633kv_584580_frame_need(consumed: u32, frame_len: u32) -> bool {
    consumed + R633KV_584580_AHEAD >= frame_len
}

pub fn r633kv_584580_scaled(consumed: u32) -> u32 {
    R633KV_584580_SCALE_NUM * consumed / R633KV_584580_SCALE_DEN
}

pub fn r633kv_584580_out_bytes(items: i32) -> i32 {
    R633KV_584580_OUTPUT_STRIDE as i32 * items
}

pub fn r633kv_584580_sample(value: i16) -> f32 {
    value as f32
}

// ---------------------------------------------------------------------------
// 45F060 -- race/menu UI route gate
// ---------------------------------------------------------------------------

pub const R633KV_45F060_PANEL_MODE: u16 = 33;
pub const R633KV_45F060_RETURN_PANEL: u32 = 11;
pub const R633KV_45F060_RETURN_MSG: u32 = 3;
pub const R633KV_45F060_RETURN_RACE: u32 = 6;
pub const R633KV_45F060_MASK: u8 = 0x81;
pub const R633KV_45F060_HIGH_FLAG: u32 = 2;

pub fn r633kv_45f060_open_panel(w50c: u16, w4ce: u16) -> Option<u32> {
    if w50c == 0 && w4ce == R633KV_45F060_PANEL_MODE {
        Some(R633KV_45F060_RETURN_PANEL)
    } else {
        None
    }
}

pub fn r633kv_45f060_status(suppress: u16, mode: u32) -> u32 {
    if suppress == 0 || mode == 2 {
        0
    } else {
        R633KV_45F060_RETURN_MSG
    }
}

// ---------------------------------------------------------------------------
// 4A8B40 -- text input edit state
// ---------------------------------------------------------------------------

pub const R633KV_4A8B40_KEY_ENTER: u16 = 13;
pub const R633KV_4A8B40_KEY_ESC: u16 = 27;
pub const R633KV_4A8B40_KEY_BACKSPACE: u16 = 8;
pub const R633KV_4A8B40_KEY_SPECIAL_ERASE: u16 = 21248;
pub const R633KV_4A8B40_EDIT_BIT: u8 = 0x20;

pub const R633KV_4A8B40_ACTION_IGNORE: u8 = 0;
pub const R633KV_4A8B40_ACTION_BEGIN: u8 = 1;
pub const R633KV_4A8B40_ACTION_COMMIT: u8 = 2;
pub const R633KV_4A8B40_ACTION_CANCEL: u8 = 3;
pub const R633KV_4A8B40_ACTION_ERASE: u8 = 4;
pub const R633KV_4A8B40_ACTION_APPEND: u8 = 5;

pub fn r633kv_4a8b40_step(state: u16, key: u16) -> u8 {
    if state == 0 {
        return if key == R633KV_4A8B40_KEY_ENTER {
            R633KV_4A8B40_ACTION_BEGIN
        } else {
            R633KV_4A8B40_ACTION_IGNORE
        };
    }
    if state != 1 {
        return R633KV_4A8B40_ACTION_IGNORE;
    }
    match key {
        R633KV_4A8B40_KEY_ENTER => R633KV_4A8B40_ACTION_COMMIT,
        R633KV_4A8B40_KEY_ESC => R633KV_4A8B40_ACTION_CANCEL,
        R633KV_4A8B40_KEY_BACKSPACE | R633KV_4A8B40_KEY_SPECIAL_ERASE => R633KV_4A8B40_ACTION_ERASE,
        _ => R633KV_4A8B40_ACTION_APPEND,
    }
}

pub fn r633kv_4a8b40_append_slot(len: usize, max_len: u32) -> Option<usize> {
    if len < max_len as usize {
        Some(len)
    } else {
        None
    }
}

pub fn r633kv_4a8b40_erase_slot(len: usize) -> Option<usize> {
    if len == 0 {
        None
    } else {
        Some(len - 1)
    }
}

// ---------------------------------------------------------------------------
// 4EF520 -- per-row string cache
// ---------------------------------------------------------------------------

pub const R633KV_4EF520_ARRAYS: [u32; 3] = [2148, 2212, 2276];
pub const R633KV_4EF520_CACHE_OFFSET: u32 = 7992;
pub const R633KV_4EF520_COUNT_FIELD: u32 = 16;
pub const R633KV_4EF520_RECORD_STRIDE: u32 = 8;
pub const R633KV_4EF520_TEXT_OFFSET: u32 = 19;

pub fn r633kv_4ef520_alloc(a4: u32) -> u32 {
    2 * a4 * a4 + 8
}

pub fn r633kv_4ef520_col(which: usize, idx: u32) -> u32 {
    R633KV_4EF520_ARRAYS[which] + 4 * idx
}

pub fn r633kv_4ef520_slot(i: u32) -> u32 {
    R633KV_4EF520_CACHE_OFFSET + 4 * i
}

pub fn r633kv_4ef520_has_text(w4: u16, w6: u16) -> bool {
    w4 != 0 && w6 != 0
}

// ---------------------------------------------------------------------------
// 55B4F0 -- palette blit
// ---------------------------------------------------------------------------

pub const R633KV_55B4F0_NIBBLE_MASK: u8 = 0x0F;
pub const R633KV_55B4F0_BLOCK: u32 = 64;

pub fn r633kv_55b4f0_nibble_swap(b: u8) -> u8 {
    (b >> 4) | (b << 4)
}

pub fn r633kv_55b4f0_texels(width: u32, height: u32) -> u32 {
    width * height / 2
}

pub fn r633kv_55b4f0_scaled(v: u32) -> u32 {
    v >> 3
}

pub fn r633kv_55b4f0_force_upload(mode: u32) -> bool {
    mode == 1 || mode == 2
}

pub fn r633kv_55b4f0_upload_color(mode: u32, color: u32) -> u32 {
    if r633kv_55b4f0_force_upload(mode) {
        color
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 46A9A0 -- list walk with rect/park/light state
// ---------------------------------------------------------------------------

pub const R633KV_46A9A0_KIND_SELF: u16 = 1;
pub const R633KV_46A9A0_FLAG_EDGE: u16 = 1;
pub const R633KV_46A9A0_FLAG_KEEP: u16 = 2;
pub const R633KV_46A9A0_FLAG_RECT: u16 = 4;
pub const R633KV_46A9A0_FLAG_SUB: u16 = 0x40;
pub const R633KV_46A9A0_REF_BIT: u8 = 8;
pub const R633KV_46A9A0_IDENTITY: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];

pub fn r633kv_46a9a0_rect(
    flags: u16,
    has_ref: bool,
    custom: [[f32; 2]; 3],
) -> Option<[[f32; 2]; 3]> {
    if !has_ref {
        return None;
    }
    if flags & R633KV_46A9A0_FLAG_RECT != 0 {
        Some(custom)
    } else if flags & R633KV_46A9A0_FLAG_KEEP == 0 {
        Some(R633KV_46A9A0_IDENTITY)
    } else {
        None
    }
}

pub fn r633kv_46a9a0_slot(prev: u32, cur: u32, has_ref: bool) -> Option<u32> {
    if has_ref {
        if prev != cur {
            Some(cur)
        } else {
            None
        }
    } else if prev != 0 {
        Some(0)
    } else {
        None
    }
}

pub fn r633kv_46a9a0_chain(link_nonnull: bool, tag: u16) -> bool {
    link_nonnull && tag == R633KV_46A9A0_KIND_SELF
}

// ---------------------------------------------------------------------------
// 573DE0 -- display/render init
// ---------------------------------------------------------------------------

pub const R633KV_573DE0_MODE_DEFAULT: u32 = 480;
pub const R633KV_573DE0_MODE_AUTO: u32 = 768;
pub const R633KV_573DE0_WIDTH_A: u32 = 502;
pub const R633KV_573DE0_WIDTH_B: u32 = 822;
pub const R633KV_573DE0_CODE_A: u32 = 17;
pub const R633KV_573DE0_CODE_B: u32 = 18;

pub fn r633kv_573de0_height(sel: i32) -> u32 {
    match sel {
        0 => R633KV_573DE0_MODE_DEFAULT,
        -1 => R633KV_573DE0_MODE_AUTO,
        other => other as u32,
    }
}

pub fn r633kv_573de0_mode_code(sel: i32, queried: u32) -> u32 {
    if sel == R633KV_573DE0_WIDTH_A as i32 {
        R633KV_573DE0_CODE_A
    } else if sel == R633KV_573DE0_WIDTH_B as i32 {
        R633KV_573DE0_CODE_B
    } else if queried == 0 {
        1
    } else {
        queried
    }
}

// ---------------------------------------------------------------------------
// 585C20 -- 28-byte frame stream with 4 x u16 output
// ---------------------------------------------------------------------------

pub const R633KV_585C20_FRAME_BYTES: u32 = 28;
pub const R633KV_585C20_HEADER_BYTES: u32 = 8;
pub const R633KV_585C20_OUTPUT_STRIDE: u32 = 4;
pub const R633KV_585C20_OUTPUT_FIELDS: u32 = 4;
pub const R633KV_585C20_SCALE_NUM: u32 = 15;
pub const R633KV_585C20_SCALE_DEN: u32 = 28;
pub const R633KV_585C20_AHEAD: u32 = 27;

pub fn r633kv_585c20_scaled(used: u32) -> u32 {
    R633KV_585C20_SCALE_NUM * used / R633KV_585C20_SCALE_DEN
}

pub fn r633kv_585c20_need(used: u32, len: u32) -> bool {
    used + R633KV_585C20_AHEAD >= len
}

pub fn r633kv_585c20_out_bytes(items: i32) -> i32 {
    R633KV_585C20_OUTPUT_STRIDE as i32 * items
}

pub fn r633kv_585c20_next_frame(ptr: u32) -> u32 {
    ptr + R633KV_585C20_HEADER_BYTES
}

// ---------------------------------------------------------------------------
// 479600 -- control HUD layout selection
// ---------------------------------------------------------------------------

pub const R633KV_479600_MODE_ON: u32 = 1;
pub const R633KV_479600_GAP: [u32; 2] = [125, 70];

pub struct R633kv479600Case {
    pub mode_one: bool,
    pub hud: bool,
    pub stride: u32,
    pub bar: u32,
    pub width: u32,
    pub x0: u32,
    pub banner: u32,
    pub gap: u32,
}

pub const R633KV_479600_CASES: [R633kv479600Case; 4] = [
    R633kv479600Case {
        mode_one: true,
        hud: true,
        stride: 15,
        bar: 200,
        width: 110,
        x0: 60,
        banner: 17,
        gap: 125,
    },
    R633kv479600Case {
        mode_one: false,
        hud: true,
        stride: 19,
        bar: 200,
        width: 165,
        x0: 150,
        banner: 17,
        gap: 125,
    },
    R633kv479600Case {
        mode_one: true,
        hud: false,
        stride: 15,
        bar: 153,
        width: 113,
        x0: 200,
        banner: 20,
        gap: 70,
    },
    R633kv479600Case {
        mode_one: false,
        hud: false,
        stride: 19,
        bar: 153,
        width: 113,
        x0: 267,
        banner: 20,
        gap: 70,
    },
];

pub fn r633kv_479600_stride(mode: u32) -> u32 {
    if mode == R633KV_479600_MODE_ON {
        15
    } else {
        19
    }
}

pub fn r633kv_479600_bar(hud: bool) -> u32 {
    if hud {
        200
    } else {
        153
    }
}

pub fn r633kv_479600_width(mode: u32, hud: bool) -> u32 {
    if hud {
        if mode == R633KV_479600_MODE_ON {
            110
        } else {
            165
        }
    } else {
        113
    }
}

pub fn r633kv_479600_x0(mode: u32, hud: bool) -> u32 {
    if hud {
        if mode == R633KV_479600_MODE_ON {
            60
        } else {
            150
        }
    } else if mode == R633KV_479600_MODE_ON {
        200
    } else {
        267
    }
}

pub fn r633kv_479600_banner(hud: bool) -> u32 {
    if hud {
        17
    } else {
        20
    }
}

pub fn r633kv_479600_gap(hud: bool) -> u32 {
    if hud {
        R633KV_479600_GAP[0]
    } else {
        R633KV_479600_GAP[1]
    }
}

// ---------------------------------------------------------------------------
// 4A9450 -- float text field draw
// ---------------------------------------------------------------------------

pub const R633KV_4A9450_COLOR_INACTIVE: u32 = 0xFF34_F9D5;
pub const R633KV_4A9450_COLOR_ACTIVE: u32 = 0xFFFF_E440;
pub const R633KV_4A9450_TEMPLATE: u32 = 0x0074_17D0;
pub const R633KV_4A9450_PRECISION: i32 = 6;
pub const R633KV_4A9450_SUFFIX_EDIT: u32 = 92;
pub const R633KV_4A9450_TEXT_FIELD: u32 = 116;

pub fn r633kv_4a9450_color(hot: bool) -> u32 {
    if hot {
        R633KV_4A9450_COLOR_ACTIVE
    } else {
        R633KV_4A9450_COLOR_INACTIVE
    }
}

pub fn r633kv_4a9450_precision(requested: i32) -> i32 {
    if requested <= 0 || requested > R633KV_4A9450_PRECISION {
        R633KV_4A9450_PRECISION
    } else {
        requested
    }
}

pub fn r633kv_4a9450_suffix_kind(tag: u8, has_a: u32, has_b: u32) -> u8 {
    if tag == 1 && has_a != 0 {
        1
    } else if tag == 2 && has_b != 0 {
        2
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 4B2290 -- drag-scroll HUD
// ---------------------------------------------------------------------------

pub const R633KV_4B2290_COLOR_NORMAL: u32 = 0xFFFF_FFFF;
pub const R633KV_4B2290_COLOR_DIM: u32 = 0xFF00_0040;
pub const R633KV_4B2290_KEY_DRAG: u32 = 13;
pub const R633KV_4B2290_UI_KEY: u32 = 6;
pub const R633KV_4B2290_STRETCH_X: u32 = 192;
pub const R633KV_4B2290_STRETCH_Y: u32 = 320;
pub const R633KV_4B2290_EDIT_BIT: u8 = 0x20;

pub fn r633kv_4b2290_color(active: bool) -> u32 {
    if active {
        R633KV_4B2290_COLOR_NORMAL
    } else {
        R633KV_4B2290_COLOR_DIM
    }
}

pub fn r633kv_4b2290_add(base: i32, delta: f32) -> i32 {
    (base as f64 + delta as f64) as i32
}

pub fn r633kv_4b2290_next(dragging: u32, is_key13: bool, a2_nonzero: bool) -> (u32, bool) {
    if dragging != 0 {
        if is_key13 {
            (1, true)
        } else {
            (0, false)
        }
    } else if is_key13 && a2_nonzero {
        (1, true)
    } else {
        (0, false)
    }
}

// ---------------------------------------------------------------------------
// 5857A4 -- 4-byte item queue splice
// ---------------------------------------------------------------------------

pub const R633KV_5857A4_FRAME_BYTES: u32 = 28;
pub const R633KV_5857A4_SCALE_NUM: u32 = 30;
pub const R633KV_5857A4_ITEM_BYTES: u32 = 4;
pub const R633KV_5857A4_ITEM_WORDS: u32 = 2;
pub const R633KV_5857A4_AHEAD: u32 = 27;
pub const R633KV_5857A4_SAVED_FIELDS: [u32; 4] = [264, 266, 268, 270];
pub const R633KV_5857A4_CALLBACK_FIELD: u32 = 272;
pub const R633KV_5857A4_CALLBACK: u32 = 0x0058_557C;

pub fn r633kv_5857a4_direct(limit: u32, want: u32) -> bool {
    limit >= want
}

pub fn r633kv_5857a4_chunk(space: u32, used: u32, pending: u32) -> u32 {
    let cap = space as i64 - used as i64 - R633KV_5857A4_AHEAD as i64;
    let want = pending as i64;
    let c = if cap <= want { cap } else { want };
    if c < 0 {
        0
    } else {
        c as u32
    }
}

pub fn r633kv_5857a4_scaled(used: u32) -> u32 {
    R633KV_5857A4_SCALE_NUM * used / 28
}

// ---------------------------------------------------------------------------
// 583A00 -- 28-byte frame stream with 2 x f32 output
// ---------------------------------------------------------------------------

pub const R633KV_583A00_FRAME_BYTES: u32 = 28;
pub const R633KV_583A00_HEADER_BYTES: u32 = 8;
pub const R633KV_583A00_SCALE_NUM: u32 = 15;
pub const R633KV_583A00_SCALE_DEN: u32 = 28;
pub const R633KV_583A00_AHEAD: u32 = 27;
pub const R633KV_583A00_OUTPUT_STRIDE: u32 = 4;

pub fn r633kv_583a00_scaled(used: u32) -> u32 {
    R633KV_583A00_SCALE_NUM * used / R633KV_583A00_SCALE_DEN
}

pub fn r633kv_583a00_need(used: u32, len: u32) -> bool {
    used + R633KV_583A00_AHEAD >= len
}

pub fn r633kv_583a00_whole(avail: u32) -> u32 {
    R633KV_583A00_FRAME_BYTES * (avail / R633KV_583A00_FRAME_BYTES)
}

pub fn r633kv_583a00_roundup(want: u32) -> u32 {
    R633KV_583A00_FRAME_BYTES * ((want + R633KV_583A00_AHEAD) / R633KV_583A00_FRAME_BYTES)
}

pub fn r633kv_583a00_out_bytes(items: i32) -> i32 {
    R633KV_583A00_OUTPUT_STRIDE as i32 * items
}

// ---------------------------------------------------------------------------
// 518D10 -- global key handler
// ---------------------------------------------------------------------------

pub const R633KV_518D10_KEY_CLOSE: u16 = 513;
pub const R633KV_518D10_KEY_SELECT: u16 = 514;
pub const R633KV_518D10_KEY_STATUS: u16 = 515;
pub const R633KV_518D10_KEY_SWALLOW: u16 = 527;
pub const R633KV_518D10_KEY_SET: u16 = 521;
pub const R633KV_518D10_KEY_SET_B: u16 = 541;
pub const R633KV_518D10_KEY_SET_C: u16 = 672;

pub const R633KV_518D10_PATH_IGNORE: u8 = 0;
pub const R633KV_518D10_PATH_SET: u8 = 1;
pub const R633KV_518D10_PATH_SELECT: u8 = 2;
pub const R633KV_518D10_PATH_STATUS: u8 = 3;
pub const R633KV_518D10_PATH_SWALLOW: u8 = 4;

pub fn r633kv_518d10_path(key: u16) -> u8 {
    match key {
        R633KV_518D10_KEY_CLOSE
        | R633KV_518D10_KEY_SET
        | R633KV_518D10_KEY_SET_B
        | R633KV_518D10_KEY_SET_C => R633KV_518D10_PATH_SET,
        R633KV_518D10_KEY_SELECT => R633KV_518D10_PATH_SELECT,
        R633KV_518D10_KEY_STATUS => R633KV_518D10_PATH_STATUS,
        R633KV_518D10_KEY_SWALLOW => R633KV_518D10_PATH_SWALLOW,
        _ => R633KV_518D10_PATH_IGNORE,
    }
}

pub fn r633kv_518d10_open(early_flag: u16) -> bool {
    early_flag == 0
}

// ---------------------------------------------------------------------------
// 49A710 -- record comparator by mode
// ---------------------------------------------------------------------------

pub const R633KV_49A710_MODE_ADDR: u32 = 0x0072_B408;
pub const R633KV_49A710_TEXT_A: u32 = 4;
pub const R633KV_49A710_TEXT_B: u32 = 15;
pub const R633KV_49A710_INT_FIELD: u32 = 784;
pub const R633KV_49A710_FLOAT_FIELD: u32 = 788;
pub const R633KV_49A710_WORD_FIELD: u32 = 792;
pub const R633KV_49A710_DWORD_FIELD: u32 = 796;

pub fn r633kv_49a710_ascending(a: i64, b: i64) -> i32 {
    if a < b {
        -1
    } else if a > b {
        1
    } else {
        0
    }
}

pub fn r633kv_49a710_descending(a: f32, b: f32) -> i32 {
    if a < b {
        1
    } else if a > b {
        -1
    } else {
        0
    }
}

pub fn r633kv_49a710_tiebreak(a: u32, b: u32) -> Option<i32> {
    if a < b {
        Some(-1)
    } else if a > b {
        Some(1)
    } else {
        None
    }
}

pub fn r633kv_49a710_text_offset(mode: u32) -> Option<u32> {
    match mode {
        2 => Some(R633KV_49A710_TEXT_A),
        3 => Some(R633KV_49A710_TEXT_B),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 585040 -- 28-byte frame stream with u16 item buffer
// ---------------------------------------------------------------------------

pub const R633KV_585040_FRAME_BYTES: u32 = 28;
pub const R633KV_585040_HEADER_BYTES: u32 = 8;
pub const R633KV_585040_SCALE_NUM: u32 = 15;
pub const R633KV_585040_SCALE_DEN: u32 = 28;
pub const R633KV_585040_ITEM_BYTES: u32 = 2;
pub const R633KV_585040_AHEAD: u32 = 27;

pub fn r633kv_585040_scaled(used: u32) -> u32 {
    R633KV_585040_SCALE_NUM * used / R633KV_585040_SCALE_DEN
}

pub fn r633kv_585040_out_bytes(items: i32) -> i32 {
    R633KV_585040_ITEM_BYTES as i32 * items
}

pub fn r633kv_585040_capacity(packed: u32) -> u32 {
    packed >> 16
}

pub fn r633kv_585040_need(used: u32, len: u32) -> bool {
    used + R633KV_585040_AHEAD >= len
}

pub fn r633kv_585040_whole(avail: u32) -> u32 {
    R633KV_585040_FRAME_BYTES * (avail / R633KV_585040_FRAME_BYTES)
}

pub fn r633kv_585040_roundup(want: u32) -> u32 {
    R633KV_585040_FRAME_BYTES * ((want + R633KV_585040_AHEAD) / R633KV_585040_FRAME_BYTES)
}

// ---------------------------------------------------------------------------
// 4A99E0 -- scaled (1/65536) float text field draw
// ---------------------------------------------------------------------------

pub const R633KV_4A99E0_COLOR_ACTIVE: u32 = 0xFFFF_E440;
pub const R633KV_4A99E0_COLOR_INACTIVE: u32 = 0xFF34_F9D5;
pub const R633KV_4A99E0_SCALE_BITS: u32 = 0x3780_0000;
pub const R633KV_4A99E0_TEMPLATE: u32 = 0x0074_18D0;
pub const R633KV_4A99E0_TINT_ARG: u32 = 0xFF80_0000;

pub fn r633kv_4a99e0_color(hot: bool) -> u32 {
    if hot {
        R633KV_4A99E0_COLOR_ACTIVE
    } else {
        R633KV_4A99E0_COLOR_INACTIVE
    }
}

pub fn r633kv_4a99e0_precision(requested: i32) -> i32 {
    if requested <= 0 || requested > 6 {
        6
    } else {
        requested
    }
}

pub fn r633kv_4a99e0_value(raw: i32, unit: f32) -> f64 {
    raw as f64 * unit as f64
}

// ---------------------------------------------------------------------------
// Tests: table-driven over the constants / dump observations above.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r633kv_obs(label)
    }

    #[test]
    fn r633kv_table_pins() {
        assert_eq!(R633KV_FUNCS.len(), 24);
        assert_eq!(R633KV_TOTAL_BYTES, 12773);
        let sizes: [u16; 24] = [
            507, 507, 514, 516, 520, 521, 523, 524, 526, 526, 526, 527, 529, 530, 532, 536, 541,
            542, 544, 545, 552, 556, 564, 565,
        ];
        for (f, s) in R633KV_FUNCS.iter().zip(sizes) {
            assert_eq!(f.size, s, "{}", f.name);
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert_ne!(f.fnv64, 0, "{}", f.name);
            assert!(f.test.starts_with("r633kv_"), "{}", f.name);
        }
        assert_eq!(
            R633KV_FUNCS.iter().map(|f| f.size as u32).sum::<u32>(),
            R633KV_TOTAL_BYTES
        );
        for (i, a) in R633KV_FUNCS.iter().enumerate() {
            for b in &R633KV_FUNCS[i + 1..] {
                assert_ne!(a.name, b.name);
                assert_ne!(a.test, b.test);
            }
        }
        assert_eq!(R633KV_DUMPS.len(), 7);
        for (i, a) in R633KV_OBS.iter().enumerate() {
            for b in &R633KV_OBS[i + 1..] {
                assert_ne!(a.0, b.0);
            }
            assert_eq!(r633kv_obs(a.0), a.2);
            assert_eq!(r633kv_obs_at(a.1), a.2);
        }
    }

    #[test]
    fn r633kv_489980_sort_dispatch() {
        assert_eq!(obs("489980.ctx"), [0; 7]);
        assert_eq!(r633kv_489980_order(3, 2), 1);
        assert_eq!(r633kv_489980_order(2, 2), 0);
        assert_eq!(r633kv_489980_order(1, 2), -1);
        assert_eq!(r633kv_489980_parsed(false, 7), 0);
        assert_eq!(r633kv_489980_parsed(true, 7), 7);
        assert_eq!(R633KV_489980_DIRECT_MODE, -1);
        assert_eq!(R633KV_489980_ORDER_DWORD, 6);
        assert_eq!(R633KV_489980_KIND_DWORD, 5);
        assert_eq!(
            R633KV_489980_CALLBACKS,
            [0x0049_F680, 0x0049_F590, 0x0049_F770]
        );
        assert_eq!(R633KV_489980_MODE_FIELD, 140);
    }

    #[test]
    fn r633kv_53c6a0_color_slots() {
        assert_eq!(obs("53C6A0.flags"), [8; 7]);
        assert_eq!(obs("53C6A0.cnt60"), [0; 7]);
        assert_eq!(obs("53C6A0.cnt61"), [0; 7]);
        assert_eq!(obs("53C6A0.cur"), [0; 7]);
        assert_eq!(obs("53C6A0.slot0")[0], 0x091F_B148);
        assert_eq!(obs("53C6A0.slot0")[5], 0x0686_B148);
        assert_eq!(R633KV_53C6A0_SLOTS, [60, 61, 59, 58]);
        assert_eq!(R633KV_53C6A0_LIMIT, 8);
        assert!(!r633kv_53c6a0_full(7));
        assert!(r633kv_53c6a0_full(8));
        assert_eq!(r633kv_53c6a0_color(true, false, true), 0xFF90_8080);
        assert_eq!(r633kv_53c6a0_color(true, false, false), 0xFFFF_FFFF);
        assert_eq!(r633kv_53c6a0_color(false, true, false), 0xFFFF_FFFF);
        assert_eq!(r633kv_53c6a0_color(false, false, false), 0xFF73_C8FF);
    }

    #[test]
    fn r633kv_4a8690_edit_step() {
        assert_eq!(r633kv_4a8690_step(0, 13), 1);
        assert_eq!(r633kv_4a8690_step(0, 12), 0);
        assert_eq!(r633kv_4a8690_step(1, 8), 2);
        assert_eq!(r633kv_4a8690_step(1, 13), 3);
        assert_eq!(r633kv_4a8690_step(1, 27), 4);
        assert_eq!(r633kv_4a8690_step(2, 13), 0);
        assert!(r633kv_4a8690_range_ok(true, false, 999, 0, 1));
        assert!(r633kv_4a8690_range_ok(true, true, 5, 0, 5));
        assert!(!r633kv_4a8690_range_ok(true, true, 6, 0, 5));
        assert!(!r633kv_4a8690_range_ok(false, false, 5, 0, 5));
        assert_eq!(r633kv_4a8690_commit(1, 2), (2, true));
        assert_eq!(r633kv_4a8690_commit(2, 2), (2, false));
        assert_eq!(R633KV_4A8690_DIGIT_LIMIT, 12);
        assert_eq!(R633KV_4A8690_EDIT_BIT, 0x20);
    }

    #[test]
    fn r633kv_470020_menu_table() {
        assert_eq!(obs("470020.enabled"), [0; 7]);
        assert_eq!(R633KV_470020_ROWS.len(), 9);
        assert_eq!(R633KV_470020_WIDGET_X, 12);
        assert_eq!(R633KV_470020_WIDGET_Y, 14);
        for r in R633KV_470020_ROWS {
            let xv = r633kv_obs_at(r.x_addr);
            let yv = r633kv_obs_at(r.y_addr);
            assert_eq!(r633kv_470020_x(xv[0], r.x_add), r.pair_x, "{}", r.name);
            assert_eq!(r633kv_470020_x(xv[5], r.x_add), r.dialog_x, "{}", r.name);
            assert_eq!(r633kv_470020_y(yv[0], r.y_high), r.pair_y, "{}", r.name);
            assert_eq!(r633kv_470020_y(yv[5], r.y_high), r.dialog_y, "{}", r.name);
        }
        assert_eq!(r633kv_470020_y(obs("470020.u9274")[0], false), 90);
        assert_eq!(r633kv_470020_y(obs("470020.u9274")[0], true), 90);
    }

    #[test]
    fn r633kv_45ee50_menu_layout() {
        assert_eq!(obs("45EE50.mode"), [0; 7]);
        assert_eq!(obs("45EE50.force_panel"), [0; 7]);
        assert_eq!(obs("45EE50.hud_mode"), [0; 7]);
        assert_eq!(obs("45EE50.w681714"), [0; 7]);
        assert_eq!(obs("45EE50.d68171C"), [0; 7]);
        assert_eq!(obs("45EE50.b681884"), [0; 7]);
        assert_eq!(obs("45EE50.pause_flag"), [1, 1, 1, 1, 1, 0, 1]);
        for a in R633KV_45EE50_LAYOUT {
            assert_eq!(r633kv_45ee50_layout(false), [0; 4]);
            let _ = a;
        }
        for label in [
            "45EE50.r6817F0",
            "45EE50.r6817F4",
            "45EE50.r6817F8",
            "45EE50.r6817FC",
        ] {
            assert_eq!(obs(label), [0; 7]);
        }
        assert_eq!(R633KV_45EE50_LAYOUT_VALUES, [275, 394, 614, 409]);
        assert_eq!(r633kv_45ee50_layout(true), R633KV_45EE50_LAYOUT_VALUES);
        assert_eq!(R633KV_45EE50_BUTTONS.len(), 4);
        assert_eq!(R633KV_45EE50_BUTTONS[3], ("baddremovebudd", 0x0053_AB90));
        assert_eq!(0x7Fu8 & R633KV_45EE50_PANEL_MASKS[0], 0x7E);
        assert_eq!(0x7Fu8 | R633KV_45EE50_PANEL_MASKS[1], 0xFF);
    }

    #[test]
    fn r633kv_4b0ea0_span_init() {
        assert_eq!(obs("4B0EA0.flag"), [8; 7]);
        assert_eq!(obs("4B0EA0.seed"), [0; 7]);
        assert_eq!(r633kv_4b0ea0_span(0), 2000);
        assert_eq!(r633kv_4b0ea0_span(5), 5);
        assert_eq!(r633kv_4b0ea0_last(2000), 1999);
        assert_eq!(r633kv_4b0ea0_last(0), 65535);
        assert_eq!(r633kv_4b0ea0_seed_count(false), 12);
        assert_eq!(r633kv_4b0ea0_seed_count(true), 14);
        assert_eq!(R633KV_4B0EA0_STATE_FIELDS.len(), 12);
        assert_eq!(R633KV_4B0EA0_SPAN_FIELD, 120);
        assert_eq!(R633KV_4B0EA0_FIRST_LAST_FIELD, 118);
        assert_eq!(R633KV_4B0EA0_LAST_FIELD, 126);
    }

    #[test]
    fn r633kv_514450_flow_gate() {
        for label in [
            "514450.v8526AC",
            "514450.v85292C",
            "514450.v85356C",
            "514450.v853568",
            "514450.v852960",
            "514450.v852958",
        ] {
            assert_eq!(obs(label), [0; 7]);
        }
        assert_eq!(r633kv_514450_mode(0), 3);
        assert_eq!(r633kv_514450_mode(1), 2);
        assert_eq!(r633kv_514450_mode(0x80), 2);
        assert_eq!(r633kv_514450_status(true), 5);
        assert_eq!(r633kv_514450_status(false), 0);
        assert_eq!(R633KV_514450_WAIT_MS, 1292);
    }

    #[test]
    fn r633kv_584580_frame_stream() {
        assert!(!r633kv_584580_frame_need(0, 28));
        assert!(r633kv_584580_frame_need(1, 28));
        assert!(r633kv_584580_frame_need(0, 27));
        assert_eq!(r633kv_584580_scaled(28), 30);
        assert_eq!(r633kv_584580_scaled(14), 15);
        assert_eq!(r633kv_584580_out_bytes(3), 24);
        assert_eq!(r633kv_584580_out_bytes(-2), -16);
        assert_eq!(r633kv_584580_sample(-2), -2.0);
        assert_eq!(R633KV_584580_FRAME_BYTES, 28);
        assert_eq!(R633KV_584580_HEADER_BYTES, 8);
        assert_eq!(R633KV_584580_OUTPUT_FIELDS, 4);
        assert_eq!(R633KV_584580_AHEAD, 27);
    }

    #[test]
    fn r633kv_45f060_route_gate() {
        assert_eq!(obs("45F060.w82650C"), [1; 7]);
        for label in [
            "45F060.w8264CE",
            "45F060.d82651C",
            "45F060.d729288",
            "45F060.v7C4D3C",
            "45F060.v852EE0",
            "45F060.v8535AC",
            "45F060.w82650E",
            "45F060.d68171C",
            "45F060.d6817EC",
            "45F060.d7C4BEC",
            "45F060.w681714",
        ] {
            assert_eq!(obs(label), [0; 7]);
        }
        assert_eq!(r633kv_45f060_open_panel(0, 33), Some(11));
        assert_eq!(r633kv_45f060_open_panel(1, 33), None);
        assert_eq!(r633kv_45f060_open_panel(0, 32), None);
        assert_eq!(r633kv_45f060_status(0, 0), 0);
        assert_eq!(r633kv_45f060_status(1, 2), 0);
        assert_eq!(r633kv_45f060_status(1, 0), 3);
        assert_eq!(R633KV_45F060_MASK, 0x81);
    }

    #[test]
    fn r633kv_4a8b40_key_edit() {
        let table = [
            (0u16, 13u16, 1u8),
            (0, 1, 0),
            (1, 13, 2),
            (1, 27, 3),
            (1, 8, 4),
            (1, 21248, 4),
            (1, 9, 5),
            (1, 28, 5),
            (2, 13, 0),
        ];
        for (state, key, want) in table {
            assert_eq!(r633kv_4a8b40_step(state, key), want);
        }
        assert_eq!(r633kv_4a8b40_append_slot(0, 0), None);
        assert_eq!(r633kv_4a8b40_append_slot(0, 1), Some(0));
        assert_eq!(r633kv_4a8b40_append_slot(3, 4), Some(3));
        assert_eq!(r633kv_4a8b40_append_slot(4, 4), None);
        assert_eq!(r633kv_4a8b40_erase_slot(0), None);
        assert_eq!(r633kv_4a8b40_erase_slot(1), Some(0));
    }

    #[test]
    fn r633kv_4ef520_cache_slots() {
        assert_eq!(r633kv_4ef520_alloc(0), 8);
        assert_eq!(r633kv_4ef520_alloc(2), 16);
        assert_eq!(r633kv_4ef520_col(0, 0), 2148);
        assert_eq!(r633kv_4ef520_col(1, 3), 2224);
        assert_eq!(r633kv_4ef520_col(2, 0), 2276);
        assert_eq!(r633kv_4ef520_slot(0), 7992);
        assert_eq!(r633kv_4ef520_slot(10), 8032);
        assert!(r633kv_4ef520_has_text(1, 1));
        assert!(!r633kv_4ef520_has_text(1, 0));
        assert_eq!(R633KV_4EF520_TEXT_OFFSET, 19);
        assert_eq!(R633KV_4EF520_RECORD_STRIDE, 8);
        assert_eq!(R633KV_4EF520_COUNT_FIELD, 16);
    }

    #[test]
    fn r633kv_55b4f0_nibble_blit() {
        assert_eq!(r633kv_55b4f0_nibble_swap(0xAB), 0xBA);
        assert_eq!(r633kv_55b4f0_nibble_swap(0x0F), 0xF0);
        assert_eq!(r633kv_55b4f0_texels(8, 4), 16);
        assert_eq!(r633kv_55b4f0_scaled(64), 8);
        assert!(r633kv_55b4f0_force_upload(1));
        assert!(r633kv_55b4f0_force_upload(2));
        assert!(!r633kv_55b4f0_force_upload(0));
        assert_eq!(obs("55B4F0.tbl"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs("55B4F0.arrA"), [0; 7]);
        assert_eq!(obs("55B4F0.ctx"), [0; 7]);
        assert_eq!(obs("55B4F0.vA1133C"), [0, 0, 0, 0, 0, 0x00FF_FFFF, 0]);
        assert_eq!(r633kv_55b4f0_upload_color(1, 0x1234), 0x1234);
        assert_eq!(r633kv_55b4f0_upload_color(3, 0x1234), 0);
        assert_eq!(R633KV_55B4F0_BLOCK, 64);
        assert_eq!(R633KV_55B4F0_NIBBLE_MASK, 0x0F);
    }

    #[test]
    fn r633kv_46a9a0_chain_rects() {
        assert_eq!(obs("46A9A0.v5B2B94"), [0; 7]);
        assert_eq!(obs("46A9A0.v5B2B9C"), [0; 7]);
        assert_eq!(
            obs("46A9A0.v5B2B90"),
            [0x10D6, 0x10D5, 0xFFFF_FFFF, 0x10D7, 0x10D4, 0x100B, 0]
        );
        let custom = [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]];
        assert_eq!(r633kv_46a9a0_rect(4, true, custom), Some(custom));
        assert_eq!(
            r633kv_46a9a0_rect(0, true, custom),
            Some(R633KV_46A9A0_IDENTITY)
        );
        assert_eq!(r633kv_46a9a0_rect(2, true, custom), None);
        assert_eq!(r633kv_46a9a0_rect(4, false, custom), None);
        assert_eq!(r633kv_46a9a0_slot(1, 2, true), Some(2));
        assert_eq!(r633kv_46a9a0_slot(2, 2, true), None);
        assert_eq!(r633kv_46a9a0_slot(3, 3, false), Some(0));
        assert_eq!(r633kv_46a9a0_slot(0, 3, false), None);
        assert!(r633kv_46a9a0_chain(true, 1));
        assert!(!r633kv_46a9a0_chain(true, 0));
        assert!(!r633kv_46a9a0_chain(false, 1));
    }

    #[test]
    fn r633kv_573de0_mode_init() {
        assert_eq!(r633kv_573de0_height(0), 480);
        assert_eq!(r633kv_573de0_height(-1), 768);
        assert_eq!(r633kv_573de0_height(640), 640);
        assert_eq!(r633kv_573de0_mode_code(502, 0), 17);
        assert_eq!(r633kv_573de0_mode_code(822, 0), 18);
        assert_eq!(r633kv_573de0_mode_code(640, 0), 1);
        assert_eq!(r633kv_573de0_mode_code(640, 55), 55);
        assert_eq!(obs("573DE0.inited"), [1; 7]);
        assert_eq!(obs("573DE0.atexit"), [0x0057_3D80; 7]);
        assert_eq!(obs("573DE0.c3938"), [2; 7]);
        assert_eq!(obs("573DE0.w3928"), [0x280; 7]);
        assert_eq!(obs("573DE0.w392C"), [0x1E0; 7]);
        assert_eq!(obs("573DE0.w3930"), [0x10; 7]);
        assert_eq!(obs("573DE0.w44AC"), obs("573DE0.w3928"));
        assert_eq!(obs("573DE0.w44B0"), obs("573DE0.w392C"));
        assert_eq!(obs("573DE0.w44C4")[0] & 0xFF, obs("573DE0.w3930")[0]);
        assert_eq!(obs("573DE0.p44D4"), obs("573DE0.p450C"));
        assert_eq!(obs("573DE0.p44D8"), obs("573DE0.p4510"));
        assert_eq!(obs("573DE0.v3984"), [0; 7]);
    }

    #[test]
    fn r633kv_585c20_frame_stream() {
        assert_eq!(r633kv_585c20_scaled(28), 15);
        assert_eq!(r633kv_585c20_scaled(14), 7);
        assert!(!r633kv_585c20_need(0, 28));
        assert!(r633kv_585c20_need(1, 28));
        assert_eq!(r633kv_585c20_out_bytes(8), 32);
        assert_eq!(r633kv_585c20_out_bytes(-3), -12);
        assert_eq!(r633kv_585c20_next_frame(0x1000), 0x1008);
        assert_eq!(R633KV_585C20_OUTPUT_FIELDS, 4);
        assert_eq!(R633KV_585C20_FRAME_BYTES, 28);
        assert_eq!(R633KV_585C20_HEADER_BYTES, 8);
        assert_eq!(R633KV_585C20_OUTPUT_STRIDE, 4);
    }

    #[test]
    fn r633kv_479600_layout_table() {
        for c in R633KV_479600_CASES {
            let m = if c.mode_one { 1u32 } else { 0u32 };
            assert_eq!(r633kv_479600_stride(m), c.stride);
            assert_eq!(r633kv_479600_bar(c.hud), c.bar);
            assert_eq!(r633kv_479600_width(m, c.hud), c.width);
            assert_eq!(r633kv_479600_x0(m, c.hud), c.x0);
            assert_eq!(r633kv_479600_banner(c.hud), c.banner);
            assert_eq!(r633kv_479600_gap(c.hud), c.gap);
        }
        assert_eq!(obs("479600.mode"), [0; 7]);
        assert_eq!(obs("479600.v729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("479600.v5B37E8"), [0x14; 7]);
        assert_eq!(obs("479600.v729290")[5], 0x0321_D740);
        for label in [
            "479600.d68C340",
            "479600.d68C440",
            "479600.d68C438",
            "479600.d68C43C",
            "479600.d68C32C",
            "479600.d68C338",
            "479600.d68C33C",
        ] {
            assert_eq!(obs(label), [0; 7]);
        }
    }

    #[test]
    fn r633kv_4a9450_value_text() {
        assert_eq!(obs("4A9450.tmpl"), [0; 7]);
        assert_eq!(r633kv_4a9450_color(true), 0xFFFF_E440);
        assert_eq!(r633kv_4a9450_color(false), 0xFF34_F9D5);
        for (req, want) in [(-1, 6), (0, 6), (1, 1), (6, 6), (7, 6)] {
            assert_eq!(r633kv_4a9450_precision(req), want);
        }
        assert_eq!(r633kv_4a9450_suffix_kind(1, 1, 0), 1);
        assert_eq!(r633kv_4a9450_suffix_kind(2, 0, 1), 2);
        assert_eq!(r633kv_4a9450_suffix_kind(1, 0, 1), 0);
        assert_eq!(r633kv_4a9450_suffix_kind(0, 1, 1), 0);
        assert_eq!(R633KV_4A9450_TEMPLATE, 0x0074_17D0);
        assert_eq!(R633KV_4A9450_SUFFIX_EDIT, 92);
        assert_eq!(R633KV_4A9450_TEXT_FIELD, 116);
        assert_eq!(R633KV_4A9450_PRECISION, 6);
    }

    #[test]
    fn r633kv_4b2290_drag_scroll() {
        assert_eq!(obs("4B2290.d741A4C"), [0; 7]);
        assert_eq!(obs("4B2290.w5B9308"), [1234; 7]);
        assert_eq!(obs("4B2290.w5B930C"), [1234; 7]);
        assert_eq!(obs("4B2290.f5B9304"), [0x449A_4000; 7]);
        assert_eq!(obs("4B2290.v741A40"), [0; 7]);
        assert_eq!(obs("4B2290.v741A44"), [0; 7]);
        assert_eq!(obs("4B2290.v741A48"), [0; 7]);
        assert_eq!(obs("4B2290.v741A50"), [0; 7]);
        assert_eq!(obs("4B2290.v741A54"), [0; 7]);
        assert_eq!(
            obs("4B2290.w821B30"),
            [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38]
        );
        assert_eq!(
            obs("4B2290.w821B34"),
            [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67]
        );
        assert_eq!(f32::from_bits(obs("4B2290.f5B9304")[0]), 1234.0f32);
        assert_eq!(r633kv_4b2290_color(false), 0xFF00_0040);
        assert_eq!(r633kv_4b2290_color(true), 0xFFFF_FFFF);
        assert_eq!(r633kv_4b2290_add(1234, 0.0), 1234);
        assert_eq!(r633kv_4b2290_add(1234, 2.9), 1236);
        assert_eq!(r633kv_4b2290_next(1, true, false), (1, true));
        assert_eq!(r633kv_4b2290_next(1, false, true), (0, false));
        assert_eq!(r633kv_4b2290_next(0, true, true), (1, true));
        assert_eq!(r633kv_4b2290_next(0, true, false), (0, false));
    }

    #[test]
    fn r633kv_5857a4_queue_transfer() {
        assert!(r633kv_5857a4_direct(10, 10));
        assert!(!r633kv_5857a4_direct(10, 11));
        assert_eq!(r633kv_5857a4_chunk(100, 28, 50), 45);
        assert_eq!(r633kv_5857a4_chunk(100, 28, 10), 10);
        assert_eq!(r633kv_5857a4_chunk(30, 28, 50), 0);
        assert_eq!(r633kv_5857a4_scaled(28), 30);
        assert_eq!(R633KV_5857A4_SAVED_FIELDS, [264, 266, 268, 270]);
        assert_eq!(R633KV_5857A4_CALLBACK_FIELD, 272);
        assert_eq!(R633KV_5857A4_CALLBACK, 0x0058_557C);
        assert_eq!(R633KV_5857A4_ITEM_BYTES, 4);
        assert_eq!(R633KV_5857A4_ITEM_WORDS, 2);
    }

    #[test]
    fn r633kv_583a00_frame_stream() {
        assert_eq!(r633kv_583a00_scaled(28), 15);
        assert!(!r633kv_583a00_need(0, 28));
        assert!(r633kv_583a00_need(1, 28));
        assert_eq!(r633kv_583a00_whole(50), 28);
        assert_eq!(r633kv_583a00_whole(27), 0);
        assert_eq!(r633kv_583a00_roundup(1), 28);
        assert_eq!(r633kv_583a00_roundup(28), 28);
        assert_eq!(r633kv_583a00_roundup(29), 56);
        assert_eq!(r633kv_583a00_out_bytes(3), 12);
        assert_eq!(R633KV_583A00_HEADER_BYTES, 8);
        assert_eq!(R633KV_583A00_OUTPUT_STRIDE, 4);
    }

    #[test]
    fn r633kv_518d10_key_dispatch() {
        let keys = [
            (513u16, 1u8),
            (514, 2),
            (515, 3),
            (527, 4),
            (521, 1),
            (541, 1),
            (672, 1),
            (512, 0),
            (516, 0),
            (518, 0),
            (519, 0),
            (520, 0),
            (528, 0),
            (540, 0),
            (542, 0),
            (671, 0),
            (673, 0),
        ];
        for (key, want) in keys {
            assert_eq!(r633kv_518d10_path(key), want);
        }
        assert_eq!(obs("518D10.w82650C"), [1; 7]);
        assert_eq!(obs("518D10.w82650E"), [0; 7]);
        assert_eq!(obs("518D10.d826168"), [0; 7]);
        assert_eq!(obs("518D10.b826178"), [0; 7]);
        assert_eq!(obs("518D10.d8535E8"), [0; 7]);
        assert!(r633kv_518d10_open(0));
        assert!(!r633kv_518d10_open(1));
    }

    #[test]
    fn r633kv_49a710_sort_modes() {
        assert_eq!(obs("49A710.mode"), [0; 7]);
        assert_eq!(r633kv_49a710_ascending(1, 2), -1);
        assert_eq!(r633kv_49a710_ascending(2, 2), 0);
        assert_eq!(r633kv_49a710_descending(1.0, 2.0), 1);
        assert_eq!(r633kv_49a710_descending(2.0, 1.0), -1);
        assert_eq!(r633kv_49a710_descending(1.0, 1.0), 0);
        assert_eq!(r633kv_49a710_tiebreak(1, 2), Some(-1));
        assert_eq!(r633kv_49a710_tiebreak(2, 1), Some(1));
        assert_eq!(r633kv_49a710_tiebreak(2, 2), None);
        assert_eq!(r633kv_49a710_text_offset(2), Some(4));
        assert_eq!(r633kv_49a710_text_offset(3), Some(15));
        assert_eq!(r633kv_49a710_text_offset(1), None);
        assert_eq!(R633KV_49A710_INT_FIELD, 784);
        assert_eq!(R633KV_49A710_FLOAT_FIELD, 788);
        assert_eq!(R633KV_49A710_WORD_FIELD, 792);
        assert_eq!(R633KV_49A710_DWORD_FIELD, 796);
        assert_eq!(R633KV_49A710_MODE_ADDR, 0x0072_B408);
    }

    #[test]
    fn r633kv_585040_short_stream() {
        assert_eq!(r633kv_585040_scaled(28), 15);
        assert_eq!(r633kv_585040_out_bytes(5), 10);
        assert_eq!(r633kv_585040_capacity(0x000A_0001), 10);
        assert!(!r633kv_585040_need(0, 28));
        assert!(r633kv_585040_need(1, 28));
        assert_eq!(r633kv_585040_whole(50), 28);
        assert_eq!(r633kv_585040_roundup(1), 28);
        assert_eq!(r633kv_585040_roundup(29), 56);
        assert_eq!(R633KV_585040_HEADER_BYTES, 8);
    }

    #[test]
    fn r633kv_4a99e0_scaled_text() {
        assert_eq!(obs("4A99E0.tmpl"), [0; 7]);
        assert_eq!(obs("4A99E0.scale"), [0x3780_0000; 7]);
        assert_eq!(f32::from_bits(obs("4A99E0.scale")[0]), 1.0 / 65536.0);
        assert_eq!(r633kv_4a99e0_value(65536, 1.0 / 65536.0), 1.0);
        assert_eq!(r633kv_4a99e0_value(32768, 1.0 / 65536.0), 0.5);
        assert_eq!(r633kv_4a99e0_color(true), 0xFFFF_E440);
        assert_eq!(r633kv_4a99e0_color(false), 0xFF34_F9D5);
        assert_eq!(r633kv_4a99e0_precision(0), 6);
        assert_eq!(r633kv_4a99e0_precision(3), 3);
        assert_eq!(R633KV_4A99E0_TINT_ARG, 0xFF80_0000);
        assert_eq!(R633KV_4A99E0_TEMPLATE, 0x0074_18D0);
        assert_eq!(R633KV_4A99E0_SCALE_BITS, 0x3780_0000);
    }
}
