//! Round 634 Batch KY -- dump-numeric alignment of 24 functions (826..866 B, T2).
//!
//! Evidence is restricted to the Hex-Rays bodies in `re/decompiled/all`, the
//! byte-pinned code in seven ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! and `Dump.u32()`; never raw VA indexing), and the state extracts in
//! `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All 24 code ranges are byte-identical in 7/7 dumps (20357 bytes total).
//! `R634KY_OBS` holds the u32 observed at `va` in each of the seven dumps in
//! `R634KY_DUMPS` order; the constant tables and tests are table-driven over those.

#![allow(dead_code)]

pub const R634KY_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R634KyFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R634KY_FUNCS: [R634KyFn; 24] = [
    R634KyFn {
        name: "sub_40AE70",
        ea: 0x0040AE70,
        size: 854,
        sha256: "04c24544dcda70f87093c91f16a84f654223248b61a83ffc82beadd91224a7d9",
        fnv64: 0x57E314A29E80CDBA,
        semantic: "pick/aim target: if flags[504]&1 && a1[2352] && a1[2356]: sign = odd(*(a1+1460)+20) ? ((853B5C&0x20) ? -2.0 : 2.0) : (a1[2360] ? 2.0 : -2.0); out = a1+8 + sign*(a1+52..60) (first block stores a1+8 + 3.0*(a1+76..84), then overwritten); else base = xi(a1+2084)>3.0 ? a1+8 : a1+8+(a1+20); score for other racers (661A88[i], byte+4, not self): dist=|other+8-base|; if dist<=100.0 and 5470C0 comparison passes: score=(int)(100.0-dist) (fistp), +30 when self&1 && other&0x20, +10 if player marker && other[1732]<0, +10 if other==player+100, +40 when self&0x20 && other&1, +40 if other+0x80<0.5, +40 if other[2348]!=0, -20 if other&0x10, -30 if geom > -3.0; keep max strictly greater; output = best+8..+16",
        test: "r634ky_40ae70_pick",
    },
    R634KyFn {
        name: "sub_426FE0",
        ea: 0x00426FE0,
        size: 832,
        sha256: "ca13d4fd8d04c61fbf29c127d84b962c94ff5539c7dc9266906d8f6191a003c1",
        fnv64: 0x54385A23B63BC31A,
        semantic: "agent event roll: 439AB0(a2,state); state+248 gates on windows: 0..35, 371..381, 930..951 -> 0x1EAA; 601..605, 882..893 and 745..757 -> 0x1EC3; other states 36..370 (outside 745..757), 606..744, 758..881, 894..929, >951 -> no roll; 5474D8() % 0x1F40 > limit -> 42E1F0(rng&0x7F) and next draw %100+28 (first path); if 439AB0==0 and roll > 0x1F0E -> 42E1F0(rng&0x7F) with next draw %70+28; 7C4BEC==1 selects v23 mode",
        test: "r634ky_426fe0_event_roll",
    },
    R634KyFn {
        name: "sub_45D8C0",
        ea: 0x0045D8C0,
        size: 844,
        sha256: "21509eae24439a849e168f4ccf2746b31e1c3ec99343b3f04553806dd0f01512",
        fnv64: 0x85645074244BDEF8,
        semantic: "contact solve: n=*(*(a1+308)+1448); for i<n with byte[1452+20*i+19]&3: 439520(a1+248,i,&v31,&v11); radius=(v31<<8)*2^-16; pos=(v11[0]*2^-16, v11[1]*2^-16, v12*2^-16); dist=hypot(x-v24[2], z-v24[4]); if radius+v24[39] > dist && radius*2.0 > v24[55]: 45D690 -> 437ED0: 1 -> 4E9C80, push position by radius*normal, 45BA50(...,1.0); v24[107]=15.0 and 393227; <0 -> v24[107]=0.1491*v103+5.0 and 393226; v24[114] event word, contact at 111..113",
        test: "r634ky_45d8c0_contacts",
    },
    R634KyFn {
        name: "sub_462F30",
        ea: 0x00462F30,
        size: 852,
        sha256: "4cbe28ab0b2d29ccc2c95dd4afbcd86c68ece63da14fb32bc182d09cc4462a5d",
        fnv64: 0x883908EDE66B8F2D,
        semantic: "race result action: a1==3 -> *a2=1, return 2; a1!=1 -> 0; 4819F0 poll; poll<0 or poll>v3 -> 0; *a2=1; poll==v3 -> 2; else 451060(7C4B80,7C4CE0), v24=hiword(*(5B21E4+116)), 451120/451150/451890, clear v12[512*v24] block to -1 (8 rows x 16), 451090 + 452560 on fail, v16[0]=-1, 452FD0 when v12[512*v24]!=-1, v15[12]=452C20!=-1, v15[13]=v24, 4512E0, 4512C0, 476B80(-v14[2]); 462890/462900; v14[7*j+28]>=10 -> set bit in 7C4810; new bit -> *a2=0, 681DF0=530080(1), 481E40(0); return 6",
        test: "r634ky_462f30_result",
    },
    R634KyFn {
        name: "sub_468010",
        ea: 0x00468010,
        size: 846,
        sha256: "cec50d33212a90b2b68afaca947cb2d3a9624047058eaa704c236f5d296b20d6",
        fnv64: 0x0AC37B054CF97982,
        semantic: "menu label draw: colour 0xFF34F9D5, or 0xFFFFE440 when a2!=0, OR 0xFF000000; a3 temporarily replaces the label with '*'; x=xi(a1+10), add text measure (49F240) offsets; widget width=xi(a1+102): measured+27<=width -> center; else wrap lines=(measured+27-width/2)/measured, clamp to strlen-1; 729284==0 -> frame 537B20(32,32) and box; word[a1+94]=(xi(a1+92)+1)%30, text suppressed when xi(a1+92)>=15 and a2==0; 49F990(0,colour), 51A120(480,0); restores masked label",
        test: "r634ky_468010_label",
    },
    R634KyFn {
        name: "sub_46A640",
        ea: 0x0046A640,
        size: 857,
        sha256: "2ddbe1188a5ba4f0bab09874638e7287e3a4ab2726a214eb80e3998e3cd091cf",
        fnv64: 0x319F951D9C58874D,
        semantic: "quad chain B (word2==0): flags=word3; 5B2B94=flags&1 via 9E800C(104); per node a1[6]!=0: flags&4 -> copy 8 floats a1[8..15] to four nodes +24/28; flags&2 -> keep; else defaults (0,0),(1,0),(1,1),(0,1); 5B2B9C=flags&0x40 via 9E800C(13); 5B2B90=*(a1[6]+4) via 9E800C(1); if byte[a1[6]+8]&8 -> 469840(*(node+16)); flags&0x10 -> 46A370(v6,v7,v4,v8); else if byte[a1[6]+8]&0x10 -> any byte20&0x10 ? 455750 : (any byte20&1 ? 9E800C(706,1)/9E7FEC(v6,v7,v8,v4)/9E800C(706,0) : 9E7FEC(v6,v7,v8,v4)); else 455600(v6,v7,v4,v8); next=*node while word2==0; clear 5B2B94 via 9E800C(104,0)",
        test: "r634ky_46a640_quads",
    },
    R634KyFn {
        name: "sub_46AC50",
        ea: 0x0046AC50,
        size: 848,
        sha256: "381b02494273ee5972698827bd8d6553d938d87c0c1db73c86e03eaaa8d8bd48",
        fnv64: 0x10674B6026685DCA,
        semantic: "quad chain A (word2==1, same word3 flags): 5B2B94=flags&1 -> 9E800C(104); 5B2B98=flags&8?0:8287D0 -> 9E800C(21); 5B2BAC=flags&0x80?0:1 when 5B2BA0>0 -> 9E800C(106); 5B2B9C=flags&0x40 -> 9E800C(13); per node with a1[6]!=0: flags&4 -> copy UV from a1[8..13] to node+24/28; flags&2 -> keep; else defaults (0,0),(1,0),(1,1); 5B2B90=*(a1[6]+4) via 9E800C(1); flags&0x20 -> 455870, else any byte20 -> 454CD0 else fade 5B0830/5B0834 + 9E8014; next while next!=0 && word2==1 && word3==flags",
        test: "r634ky_46ac50_quads",
    },
    R634KyFn {
        name: "sub_46B400",
        ea: 0x0046B400,
        size: 848,
        sha256: "eb62e3ecf5676521932780ad4838e8f1f738fb3bfdb5758fab4badd7b9a68a85",
        fnv64: 0xA8879BA6ED301E65,
        semantic: "second body of sub_46AC50 (own EA, 4 code bytes differ at 0x23b/23c/312/313: branch targets): quad chain A, same 5B2B94/98/9C/BAC/90 event transitions, UV copy flags&4 / keep flags&2 / defaults (0,0),(1,0),(1,1), flags&0x20 455870, byte20 454CD0, fade 5B0830/5B0834 + 9E8014, loop while word2==1 && word3==flags",
        test: "r634ky_46b400_quads",
    },
    R634KyFn {
        name: "sub_46BC80",
        ea: 0x0046BC80,
        size: 846,
        sha256: "91fd1c5813e3b65786b74da1b34b0d9634f33550b047c6e932dacb81c9ccf23d",
        fnv64: 0x73E694B65E687AD8,
        semantic: "alpha-fade chain (word2==3): byte7&0x80 -> 5B2B94=0 via 9E800C(104,0), copy +16 from a1[16..18]; a1[6]!=0 -> xy 24/28 from a1[8..13], 5B2B90=a1[6]->9E800C(1); if any node byte20 !=0 -> 454CD0 else alpha(v+8)=(1-v+12)*flt_5B0830+flt_5B0834 then 9E8014; byte7&0x40 -> 5B2B94=1 via 9E800C(104,1), copy +16 from a1[29..31], xy from a1[21..26] when a1[20]!=0, draw; next=*node until word2!=3",
        test: "r634ky_46bc80_fade",
    },
    R634KyFn {
        name: "sub_46BFD0",
        ea: 0x0046BFD0,
        size: 828,
        sha256: "aa35ad20b8555b6e492f73db3642f0743cc2d8f1de505ffcf8e632e31187c09c",
        fnv64: 0xE4F423ADDA426376,
        semantic: "3-node colour/fade chain (word4 == 3): skip node when (byte20(A)&byte20(B)&byte20(C)) != 0; else if (A|B|C)&0x10 -> 457EF0; else set 5B2B94 via 9E800C(104,0) and copy xy at 24/28 from node +32..52 when node+24!=0 (else second set +84..104 when byte7&0x40); changed id -> 5B2B90=id and 9E800C(1,id); draw 9E8014(A,B,C) with 9E800C(706,1)/(706,0) bracket when any byte20 bit0; +7 bit0x40 -> 5B2B94=1, 9E800C(104,1), second xy set +84..104 and same draw; next=*node, stop when word2!=3 (default 6)",
        test: "r634ky_46bfd0_chain",
    },
    R634KyFn {
        name: "sub_487E40",
        ea: 0x00487E40,
        size: 841,
        sha256: "3f814a8cbf6d2004094237a168954665aca4b90db586ae525f53c627ddd770b2",
        fnv64: 0x6B3775B6453A44D7,
        semantic: "font probe table: v2=*(a1+176); for k=0..7 inspect pointer at 5B7A18+92*v2+8*k; non-null -> store (i16)534620() into 5B7A1C+92*v2+8*k, null -> -1; tail 488CB0",
        test: "r634ky_487e40_fonts",
    },
    R634KyFn {
        name: "sub_4A21C0",
        ea: 0x004A21C0,
        size: 866,
        sha256: "db87392823c08d45726948de3f1929b2eb2741e8b5b6de94d7ac2f2c76d4d345",
        fnv64: 0xBAD10EF102064398,
        semantic: "track cutout setup: copy 4FC9D0() base path, append 'art', 473580(72B82C), strncat, append '.qfs'; 729290=4922C0(path, ~(strlen+1)); 47EE80 font probes Cutout, Cutout2, Base, Base2, Left set word+48=534620(); restore 729290; NextSlide/PrevSlide handlers=4A2110/4A2140 and flags byte8 &= ~1; 4A18E0(72B82C,path,5B874C) load; if 0 && 547DE0()==0 -> 5B874C=1 retry; then 54C4A0(16), 54C355, 54CF60, 551970(16), 54CA40, 551990, 551B50, 545B30, Slides word+48=535060(), 54CA30, 551E40; 72B844=9E6D54; if 5B8754!=0 clear and 526230; return 0",
        test: "r634ky_4a21c0_cutout",
    },
    R634KyFn {
        name: "sub_4C9050",
        ea: 0x004C9050,
        size: 849,
        sha256: "b2a11b112171b29d8b725ecaac1ca2d336996e7da190ec69d3ea63c265213bf1",
        fnv64: 0x1DE4206F0D40A450,
        semantic: "track ambient setup: 54CFA0(a3,a2) -> 7C8A78=0 when null; 54C3A0 text; parse strstr keys (atoi*flt_5994F3=1/360) -> 7C8AA4, 7C8AA8; third atoi*10 -> 7C8A94; flags 7C8A98=strstr!=0, 7C8A9C=strstr==0, 7C8AA0=strstr!=0; always cascade 7C8A7C..90 = a4*3000.0 then successive *3000.0 six times, with 5471E0/5471C0 interpolator calls on 7C8AA4/AA8; 5334F0(7); 7C8A78=1",
        test: "r634ky_4c9050_track_light",
    },
    R634KyFn {
        name: "sub_4CEB30",
        ea: 0x004CEB30,
        size: 845,
        sha256: "f82849bf9342b69dc25c123910fe2aeeaaaf39765e436867f0b7018ca115cc47",
        fnv64: 0xA9AF06F9D60CAA03,
        semantic: "HUD speed digits: count = 2 when 7C4BEC==1 else 1; for i: v16 = 5*speed/6 where speed=*(*(dword_661A88[index]+1140)+376); label = 400 + 50*k with 500-step gates 4250,4750,...,8750 (<=4250 -> 400, <=8750 -> 850, >8750 -> 900); suffix 'H' when 853A98>320 else 'L'; second i==0 item patches byte[3]='B' and draws 175x80 at y=0; 7C4CF8 dims; 853A98<=320 draws 'LSPD' two 128x64 halves",
        test: "r634ky_4ceb30_speed",
    },
    R634KyFn {
        name: "sub_4D4490",
        ea: 0x004D4490,
        size: 864,
        sha256: "0dac2263dca09718a125bb937253feabb78382b9bbfe6c21ec7856d87ec4e27b",
        fnv64: 0xB861426460AEFB61,
        semantic: "opponent HUD tag: p=4CEE80(a1); p[5]!=0 && p[1]==1: progress=min(a2+1248, *(a2+1140)+376); high = 5*376/6 < progress; 4CEED0(3,p[1],&v10); scaled quad from flt_7CB088/8C=4.5: x0=4.5*57+v11, y0=4.5*66+v10, w=4.5*10=45, h=4.5*18=81; 469170(1,dword_7CB094); three 9E7FEC quads; 4D4C00(progress); extra x=x0+45+4.5, y=y0+81*0.5-4.5; 52F950(flt_7CB078=2.25); 5C09A0=0xFFC0C0C0; v23=byte1107-1; v24=4FDBF0; same-racer && (853B5C&0x10)==0 -> colour 0x9FFA0000 if v24-1>=v23 else 0x9FFAFA00; high progress && same && race value-2!=v23 -> 0x9FFA0000; tag 'R' when v23==-1, 'N' when 0, else '0'+v23; 52FA80/52FB30 measure, 52F670",
        test: "r634ky_4d4490_tag",
    },
    R634KyFn {
        name: "sub_4E1A40",
        ea: 0x004E1A40,
        size: 859,
        sha256: "c4411b8efc033d7538a8d804e19136cb6519c2a1293a3521d68f470517a1ab37",
        fnv64: 0xEF6C307A7ABEB9A1,
        semantic: "track glows load: copy 768 B unk_5BCAF8 -> 81ACF4; for i<32: key 'glow%d', GetPrivateProfileStringA('TrackGlows', key, '', buf,256, FileName); if nonempty sscanf '[%d,%d,%d,%d], %d, %d, %d, %f, (%d, %d), T%d' into a,b,g,r,z,p0,p1,rate,xi,yi,tag; pack colour r|g<<8|b<<16|a<<24; word+2=z; byte+6=p0, byte+7=p1; float+8=rate; dword+12=xi<<6, +16=yi<<6, +20=tag; return 31",
        test: "r634ky_4e1a40_glows",
    },
    R634KyFn {
        name: "sub_4E6720",
        ea: 0x004E6720,
        size: 835,
        sha256: "ad781d8adfe462bc48a6938b796a55392873ebbb57669604bafd8671702752cf",
        fnv64: 0x29E3D69427352B43,
        semantic: "HUD list widget: xi(a1+12) and xi(a1+146); 537820(0xFF000006 x4), 537950(0xFF004BBE, 0xFF000006 x2); dash loop k < xi(a1+146)-10 at x=xi(a1+12)+5+k with colour 0xFF000F26 when (1+k)%4 >= 2 else 0xFF02132A (537F30); xi(a1+10)+4 then add byte(a1+132+i) for i < xi(a1+142), draw 537820(0xFF041658 x4); for j=1..n-1 x=xi(a1+10)-3+sum byte widths[0..j] and draw 537820(0xFF041658,0xFF000006,0xFF041658); return n",
        test: "r634ky_4e6720_dashes",
    },
    R634KyFn {
        name: "sub_4EA9F0",
        ea: 0x004EA9F0,
        size: 826,
        sha256: "a05fbae621aba6d0771a6eec003615fbdfa8c03be49abb138719b0b357c2693c",
        fnv64: 0x1A9866C8B3FAB6B1,
        semantic: "grid roster refresh: 4EADA0; 7C4D30 &= 2; if 82651C != 2: 4EB870 + 4FBF90(31); for i < hiword(826566): v=4FBBA0(); if v != -1 copy name from 82159C+60*v+12 to 7C4D64+112*i, per-slot 60-byte fields -> 473410(byte 8215B3), bit0 of 8215D7, bytes D3..D6, 8217D0 bits 1..4 and 0, three dwords from 8217C4; power-zero (8217CC[7*v]&0x7FFFFFFF)==0 selects slot 0; clear 8 x (8215A4[60*j]=0, 8215A0[15*j]=0); 484B80",
        test: "r634ky_4ea9f0_roster",
    },
    R634KyFn {
        name: "sub_4FE800",
        ea: 0x004FE800,
        size: 862,
        sha256: "10d5a0fd55a3b2b107c274d28fd111827aca1351dff7444e54957cd31e924951",
        fnv64: 0x48C045BB60483F1E,
        semantic: "driver assist state: gate = *(*(a1+536)+56)!=0 && 7C4D84[28* *(a1+488)]==1 && byte1135==0 && 853B58!=0 && 853B64+60<=853B5C; else clear byte1103 and return 0; if byte1107!=0 clear byte1103; if byte1102==byte1107: |547600()|>=flt_59BBE8(0.5) or byte1101<=0x80 or byte1104!=0 or 1107 not 1/2 or 1135!=0 or 1103!=0 -> complex retrigger: sets 1102=2 (or 1, clears 1105=-1, dwords 1076/1080/1084=0) or 1102=0,1103=1; if 1103!=0: 1107!=0 -> return 1103; else swap bytes 1101/1100; else clear 1103; return 1103",
        test: "r634ky_4fe800_gate",
    },
    R634KyFn {
        name: "sub_5041C0",
        ea: 0x005041C0,
        size: 857,
        sha256: "9b0e99a4851d96946e4b6df65f08c70ec16e500efd8b1b77cb81b9b7343ea278",
        fnv64: 0x68E71B64BFFD37D3,
        semantic: "platform/backend init by mode a1: 0 -> 55A9A0/55A9F0, 9E800C(10,2),(3,0),9E8010,(4,0),8287CC=8287C8=0,6=0,2=0,8287D0=8287D8=0,469570,5BEFA4=v5; 1/2 -> setenv(a3), 10=2, 9E8010, 4=1, CC=C8=1, 2=0, 21=4, D0=D8=1, 5BEFA4=0x800000; 3 -> desktop bpp<8 message; 55A9A0/55A9F0, 9E7FE4, 9E7FF8(1,2,1), 504140, 10=2, 104=0, 9E8010, 4=1, CC=C8=1, 6=1, 2=0, 21=4 -> D0=D8=(ret!=0); 9E801C -> 5BEFA4 = (v13[116]&0xF==1) ? 0x800000 : v13[112]/2; default 504530(a3,5)",
        test: "r634ky_5041c0_mode",
    },
    R634KyFn {
        name: "sub_508770",
        ea: 0x00508770,
        size: 859,
        sha256: "3d36a4f822a8378f4553d38d7cb8488e4375d85c29a533dc4adc571e7ed2966d",
        fnv64: 0xC42FBD6B719A39EA,
        semantic: "FCE track mesh load: copy defaults 828F68..84; '%s.fce'; 54C0B0(&v26) -> null size/data -> null; 545990(size), 548660, 4EF280 -> null -> 545B30; 7C4CF4 -> 4ECCF0; '%s00.tga'; flags[504]&0x20 switch 7C4CE4 {0,1,4,5 -> 54BE60 reload; default only when 505380()!=0 && 54BE60}; else 54C0B0 reload; data && size && 54BE60 ok -> if a3: palette from 4 bytes, 4EDF60, store 3 dwords at +2592..2600; v29 = (7C4BEC!=1 && v20==661A88[7C4D24]) ? &7CBADC : null; flags&8 -> 508610; 4EF920(...,v24,v28,1,v29)!=0 -> 4EFE50, null; v29 -> 4D16B0(*((v22)+1998),v28,v22); return data",
        test: "r634ky_508770_load",
    },
    R634KyFn {
        name: "sub_53BFA0",
        ea: 0x0053BFA0,
        size: 839,
        sha256: "201320b050ab1206d6ef1e1f306e75ee2abd5d759cd0713b523ed29951ce02b4",
        fnv64: 0xE7C1A48B2A16FD0F,
        semantic: "list row render: v16=8AF424[6*a2]; a2<8: row colour 0xFF908080 when state!=0 && 8287C0&1, else 0xFFFFFFFF when 8AF53C==a2 or state!=0, else 0xFF28B4D7; tick box colour 0xFF00EE00 when (flags35&0x10)!=0 else 0xFF73C8FF; border colour 0xFF00000C for gold row else 0xFFC8C8C8; 49F4F0/460580/53B330/460540 rows; text 530080(789 + ((flags35&4)==0)); 8AF090[a2+60]=*(a1+4); 8AF554=a1 when 8AF53C==a2; 53B610 when 4E5530(...)-1==a2 or 8AF1AC>=8; return 1",
        test: "r634ky_53bfa0_rows",
    },
    R634KyFn {
        name: "sub_564154",
        ea: 0x00564154,
        size: 855,
        sha256: "26b272dada15362b25ed8cd7198c00ee1f66c61a87c3852ba515c3bda510a95f",
        fnv64: 0xA6A44ECB69B1AE9C,
        semantic: "raster record scan: a1==0 -> -8; base=a1+(byte3&2?8:4); 563C10/563C28 ctx, 54B904; step 563D88; while 5799D0(&v34,&v33): 253 -> remember pointer; 254 -> cell outside v27..v28 / v29..v30 -> reset ctx, else 563DC8 append u32 at v31[38+count]; error<0 -> 54B91C then 54B010 drain; cmd<38 -> store 26-fields and v31[cmd]=v34; cmd36 -> flag=v40=579530; after stream append one more when cell in box; count==0 -> return error; count==1 -> 564F18 clear bytes 54,55; count>1 -> per id clear byte54 and set byte55=v35, last record byte54=1; 54B91C; return v37 (-9 initial)",
        test: "r634ky_564154_scan",
    },
    R634KyFn {
        name: "sub_577360",
        ea: 0x00577360,
        size: 845,
        sha256: "9d9737a72e1426858376071657724a21a621451c92f55756c60ede6cacd109ff",
        fnv64: 0x817CF63CF6D1AAA6,
        semantic: "packet ring init: c=max(a4,6,byte[a2+30]); half=2^shift/2, span=half-1; header=512 when byte[a2+31]==0 else 256; size=header+((c+21)&~3)*(span+half)+176; allocate 545990('PKTBUF',size) when a1+20 null; v8[3]=c, v8[10]=word(a1+46), byte+16=allocated, v8[1]=a2, byte+17=5C7A10++, byte+19=0, v8[2]=555490(v8+44); v8[11]=1,v8[12]=0; four 56DE80 lists; span zero entries 56DF30; v5 entries with sequence via 56E0A0; v8[5]=v12,v8[6]=v14,v8[7]=header; a2 virtual +0 (577220) and +4; wait loop 5467E0/54A830/a1+24 callback; timeout 5C5790; return v8!=0",
        test: "r634ky_577360_ring",
    },

];

#[derive(Clone, Copy, Debug)]
pub struct R634KyObs {
    pub label: &'static str,
    pub va: u32,
    pub v: [u32; 7],
}

pub const R634KY_OBS: [R634KyObs; 125] = [
    R634KyObs {
        label: "4EA9F0.mode",
        va: 0x0082651C,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4EA9F0.roster",
        va: 0x00826566,
        v: [
            0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000, 0x00010000,
        ],
    },
    R634KyObs {
        label: "4EA9F0.ctx",
        va: 0x007C4D30,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4EA9F0.power",
        va: 0x008217CC,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4EA9F0.colour",
        va: 0x008215A0,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4EA9F0.dest",
        va: 0x007C4D64,
        v: [
            0x65766952, 0x65766952, 0x65766952, 0x65766952, 0x65766952, 0x65766952, 0x65766952,
        ],
    },
    R634KyObs {
        label: "46BFD0.active",
        va: 0x005B2B94,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46BFD0.id",
        va: 0x005B2B90,
        v: [
            0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000,
        ],
    },
    R634KyObs {
        label: "426FE0.mode",
        va: 0x007C4BEC,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "426FE0.slot",
        va: 0x007C4D24,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "426FE0.race",
        va: 0x007C4B80,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "426FE0.raceidx",
        va: 0x007C4CE0,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "53BFA0.v16",
        va: 0x008AF424,
        v: [
            0x0000007B, 0x0000007B, 0x0000007B, 0x0000007B, 0x0000007B, 0x0000007B, 0x0000007B,
        ],
    },
    R634KyObs {
        label: "53BFA0.sel",
        va: 0x008AF53C,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "53BFA0.flags",
        va: 0x008287C0,
        v: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
        ],
    },
    R634KyObs {
        label: "53BFA0.offset",
        va: 0x008AF538,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "53BFA0.count",
        va: 0x008AF1A8,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "487E40.ptr0",
        va: 0x005B7A18,
        v: [
            0x00596680, 0x00596680, 0x00596680, 0x00596680, 0x00596680, 0x00596680, 0x00596680,
        ],
    },
    R634KyObs {
        label: "487E40.val0",
        va: 0x005B7A1C,
        v: [
            0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C, 0x0000000C,
        ],
    },
    R634KyObs {
        label: "487E40.ptr1",
        va: 0x005B7A20,
        v: [
            0x00596685, 0x00596685, 0x00596685, 0x00596685, 0x00596685, 0x00596685, 0x00596685,
        ],
    },
    R634KyObs {
        label: "487E40.val1",
        va: 0x005B7A24,
        v: [
            0x0000000D, 0x0000000D, 0x0000000D, 0x0000000D, 0x0000000D, 0x0000000D, 0x0000000D,
        ],
    },
    R634KyObs {
        label: "45D8C0.f292d",
        va: 0x0059392D,
        v: [
            0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000,
        ],
    },
    R634KyObs {
        label: "45D8C0.f2931",
        va: 0x00593931,
        v: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R634KyObs {
        label: "45D8C0.f2935",
        va: 0x00593935,
        v: [
            0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000,
        ],
    },
    R634KyObs {
        label: "45D8C0.d293dhi",
        va: 0x00593941,
        v: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R634KyObs {
        label: "45D8C0.f2945",
        va: 0x00593945,
        v: [
            0x3E18B62B, 0x3E18B62B, 0x3E18B62B, 0x3E18B62B, 0x3E18B62B, 0x3E18B62B, 0x3E18B62B,
        ],
    },
    R634KyObs {
        label: "45D8C0.f2949",
        va: 0x00593949,
        v: [
            0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000,
        ],
    },
    R634KyObs {
        label: "45D8C0.f0974",
        va: 0x005B0974,
        v: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R634KyObs {
        label: "4CEB30.mode",
        va: 0x007C4BEC,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4CEB30.hi",
        va: 0x00853A98,
        v: [
            0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000280, 0x00000F00,
        ],
    },
    R634KyObs {
        label: "4CEB30.dim",
        va: 0x007C4CF8,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4CEB30.slot",
        va: 0x007C4D24,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "577360.serial",
        va: 0x005C7A10,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "577360.timeout",
        va: 0x005C5790,
        v: [
            0x00000190, 0x00000190, 0x00000190, 0x00000190, 0x00000190, 0x00000190, 0x00000190,
        ],
    },
    R634KyObs {
        label: "577360.pool",
        va: 0x005C3998,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "577360.ready",
        va: 0x009EC374,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "468010.mode",
        va: 0x00729284,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
        ],
    },
    R634KyObs {
        label: "46BC80.active",
        va: 0x005B2B94,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46BC80.id",
        va: 0x005B2B90,
        v: [
            0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46BC80.f0830",
        va: 0x005B0830,
        v: [
            0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000,
        ],
    },
    R634KyObs {
        label: "46BC80.f0834",
        va: 0x005B0834,
        v: [
            0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46AC50.active",
        va: 0x005B2B94,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46AC50.ctx98",
        va: 0x005B2B98,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46AC50.ctx9c",
        va: 0x005B2B9C,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46AC50.ctxac",
        va: 0x005B2BAC,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0xFFFFFFFF, 0xFFFFFFFF,
        ],
    },
    R634KyObs {
        label: "46AC50.ctxa0",
        va: 0x005B2BA0,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46AC50.refd0",
        va: 0x008287D0,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "46AC50.id",
        va: 0x005B2B90,
        v: [
            0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46AC50.f0830",
        va: 0x005B0830,
        v: [
            0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000,
        ],
    },
    R634KyObs {
        label: "46AC50.f0834",
        va: 0x005B0834,
        v: [
            0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46B400.active",
        va: 0x005B2B94,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46B400.ctx98",
        va: 0x005B2B98,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46B400.ctx9c",
        va: 0x005B2B9C,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46B400.ctxac",
        va: 0x005B2BAC,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0xFFFFFFFF, 0xFFFFFFFF,
        ],
    },
    R634KyObs {
        label: "46B400.ctxa0",
        va: 0x005B2BA0,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46B400.refd0",
        va: 0x008287D0,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "46B400.id",
        va: 0x005B2B90,
        v: [
            0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46B400.f0830",
        va: 0x005B0830,
        v: [
            0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000,
        ],
    },
    R634KyObs {
        label: "46B400.f0834",
        va: 0x005B0834,
        v: [
            0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4C9050.ready",
        va: 0x007C8A78,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
        ],
    },
    R634KyObs {
        label: "4C9050.f94f3",
        va: 0x005994F3,
        v: [
            0x3B360B61, 0x3B360B61, 0x3B360B61, 0x3B360B61, 0x3B360B61, 0x3B360B61, 0x3B360B61,
        ],
    },
    R634KyObs {
        label: "4C9050.f94f7",
        va: 0x005994F7,
        v: [
            0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000,
        ],
    },
    R634KyObs {
        label: "4C9050.aa4",
        va: 0x007C8AA4,
        v: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x00000000, 0x3F000000,
        ],
    },
    R634KyObs {
        label: "4C9050.aa8",
        va: 0x007C8AA8,
        v: [
            0x3E6147AE, 0x3E6147AE, 0x3E6147AE, 0x3E6147AE, 0x3E6147AE, 0x00000000, 0x3E6147AE,
        ],
    },
    R634KyObs {
        label: "4C9050.d4fb",
        va: 0x005994FB,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4C9050.d4ff",
        va: 0x005994FF,
        v: [
            0x40A77000, 0x40A77000, 0x40A77000, 0x40A77000, 0x40A77000, 0x40A77000, 0x40A77000,
        ],
    },
    R634KyObs {
        label: "462F30.race",
        va: 0x007C4B80,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "462F30.raceidx",
        va: 0x007C4CE0,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "462F30.seen",
        va: 0x007C4810,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "462F30.car",
        va: 0x005B21E4,
        v: [
            0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C, 0x0069F44C,
        ],
    },
    R634KyObs {
        label: "462F30.tab",
        va: 0x0068AB00,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "462F30.objs",
        va: 0x005B2254,
        v: [
            0x0069FBF4, 0x0069FBF4, 0x0069FBF4, 0x0069FBF4, 0x0069FBF4, 0x0069FBF4, 0x0069FBF4,
        ],
    },
    R634KyObs {
        label: "40AE70.count",
        va: 0x00661A60,
        v: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000000, 0x00000008,
        ],
    },
    R634KyObs {
        label: "40AE70.flags",
        va: 0x00853B5C,
        v: [
            0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6,
        ],
    },
    R634KyObs {
        label: "40AE70.f1297",
        va: 0x00591297,
        v: [
            0x40400000, 0x40400000, 0x40400000, 0x40400000, 0x40400000, 0x40400000, 0x40400000,
        ],
    },
    R634KyObs {
        label: "40AE70.f12a7",
        va: 0x005912A7,
        v: [
            0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000, 0x42C80000,
        ],
    },
    R634KyObs {
        label: "40AE70.d129f",
        va: 0x0059129F,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "40AE70.d12a3",
        va: 0x005912A3,
        v: [
            0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000,
        ],
    },
    R634KyObs {
        label: "40AE70.d12af",
        va: 0x005912AF,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "40AE70.d12b3",
        va: 0x005912B3,
        v: [
            0xC0080000, 0xC0080000, 0xC0080000, 0xC0080000, 0xC0080000, 0xC0080000, 0xC0080000,
        ],
    },
    R634KyObs {
        label: "564154.rec0",
        va: 0x009EF3B8,
        v: [
            0x000004A0, 0x000004A0, 0x000004A0, 0x000004A0, 0x000004A0, 0x00000020, 0x000004A0,
        ],
    },
    R634KyObs {
        label: "564154.rec1",
        va: 0x009EF3E4,
        v: [
            0x07400728, 0x07400728, 0x07400C50, 0x07400728, 0x07400728, 0x4040257F, 0x4040007F,
        ],
    },
    R634KyObs {
        label: "46A640.active",
        va: 0x005B2B94,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46A640.id",
        va: 0x005B2B90,
        v: [
            0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46A640.ctx9c",
        va: 0x005B2B9C,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "46A640.ctx98",
        va: 0x005B2B98,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "5041C0.c8",
        va: 0x008287C8,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "5041C0.cc",
        va: 0x008287CC,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "5041C0.d0",
        va: 0x008287D0,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "5041C0.d8",
        va: 0x008287D8,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "5041C0.dc",
        va: 0x008287DC,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "5041C0.efa4",
        va: 0x005BEFA4,
        v: [
            0x20000000, 0x20000000, 0x20000000, 0x20000000, 0x20000000, 0x20000000, 0x20000000,
        ],
    },
    R634KyObs {
        label: "4E1A40.col0",
        va: 0x0081ACF4,
        v: [
            0xFFDEEAEB, 0xFFDEEAEB, 0xFFDEEAEB, 0xFFDEEAEB, 0xFFDEEAEB, 0x00000000, 0xFFDEEAEB,
        ],
    },
    R634KyObs {
        label: "4E1A40.zw0",
        va: 0x0081ACF8,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4E1A40.rate0",
        va: 0x0081ACFC,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4E1A40.x0",
        va: 0x0081AD00,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4E1A40.y0",
        va: 0x0081AD04,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4E1A40.tag0",
        va: 0x0081AD08,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4E1A40.col1",
        va: 0x0081AD0C,
        v: [
            0xB9FFFFFF, 0xB9FFFFFF, 0xB9FFFFFF, 0xB9FFFFFF, 0xB9FFFFFF, 0x00000000, 0xB9FFFFFF,
        ],
    },
    R634KyObs {
        label: "508770.f68",
        va: 0x00828F68,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "508770.f74",
        va: 0x00828F74,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "508770.mode4",
        va: 0x007C4CE4,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "508770.flag",
        va: 0x007C4CF4,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "508770.mode",
        va: 0x007C4BEC,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4FE800.b58",
        va: 0x00853B58,
        v: [
            0x00000001, 0x00000000, 0x00000000, 0x00000001, 0x00000001, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4FE800.b64",
        va: 0x00853B64,
        v: [
            0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000000, 0x00000200,
        ],
    },
    R634KyObs {
        label: "4FE800.b5c",
        va: 0x00853B5C,
        v: [
            0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6,
        ],
    },
    R634KyObs {
        label: "4FE800.fbbe8",
        va: 0x0059BBE8,
        v: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R634KyObs {
        label: "4FE800.rd84",
        va: 0x007C4D84,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "4D4490.f078",
        va: 0x007CB078,
        v: [
            0x40100000, 0x40100000, 0x40100000, 0x40100000, 0x40100000, 0x00000000, 0x40100000,
        ],
    },
    R634KyObs {
        label: "4D4490.f088",
        va: 0x007CB088,
        v: [
            0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000,
        ],
    },
    R634KyObs {
        label: "4D4490.f08c",
        va: 0x007CB08C,
        v: [
            0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000,
        ],
    },
    R634KyObs {
        label: "4D4490.d094",
        va: 0x007CB094,
        v: [
            0x000010DC, 0x000010DC, 0x000010DC, 0x000010DC, 0x000010DC, 0x00000000, 0x000010DC,
        ],
    },
    R634KyObs {
        label: "4D4490.g967",
        va: 0x00599967,
        v: [
            0x42640000, 0x42640000, 0x42640000, 0x42640000, 0x42640000, 0x42640000, 0x42640000,
        ],
    },
    R634KyObs {
        label: "4D4490.g96b",
        va: 0x0059996B,
        v: [
            0x42840000, 0x42840000, 0x42840000, 0x42840000, 0x42840000, 0x42840000, 0x42840000,
        ],
    },
    R634KyObs {
        label: "4D4490.g96f",
        va: 0x0059996F,
        v: [
            0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000,
        ],
    },
    R634KyObs {
        label: "4D4490.g973",
        va: 0x00599973,
        v: [
            0x41900000, 0x41900000, 0x41900000, 0x41900000, 0x41900000, 0x41900000, 0x41900000,
        ],
    },
    R634KyObs {
        label: "4D4490.g977",
        va: 0x00599977,
        v: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R634KyObs {
        label: "4D4490.g97b",
        va: 0x0059997B,
        v: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R634KyObs {
        label: "4A21C0.ctx",
        va: 0x00729290,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0321D740, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4A21C0.b82c",
        va: 0x0072B82C,
        v: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R634KyObs {
        label: "4A21C0.retry",
        va: 0x005B874C,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "4A21C0.pending",
        va: 0x005B8754,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R634KyObs {
        label: "4A21C0.tick",
        va: 0x009E6D54,
        v: [
            0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650,
        ],
    },
    R634KyObs {
        label: "4A21C0.mode",
        va: 0x00729284,
        v: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
        ],
    },
];

/// (0,0),(1,0),(1,1),(0,1): default UV of the 4-vertex quad body (sub_46A640).
pub const R634KY_46A640_UV: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
/// (0,0),(1,0),(1,1): default UV written by the 3-vertex quad body (sub_46AC50/46B400).
pub const R634KY_46AC50_UV: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
/// Widget/font keys resolved by sub_4A21C0 before NextSlide/PrevSlide get handlers.
pub const R634KY_4A21C0_PROBES: [&str; 5] = ["Cutout", "Cutout2", "Base", "Base2", "Left"];

pub fn r634ky_4ea9f0_power(v10: u32, power_zero: bool) -> u32 {
    if power_zero {
        0
    } else {
        v10
    }
}

/// 8217D0 bits 1,2,3,4 and 0 are stored into 7C4D88/90/94/98/9C.
pub fn r634ky_4ea9f0_glow_bits(x: u8) -> [u8; 5] {
    [
        (x >> 1) & 1,
        (x >> 2) & 1,
        (x >> 3) & 1,
        (x >> 4) & 1,
        x & 1,
    ]
}

pub fn r634ky_46bfd0_process(a: u8, b: u8, c: u8) -> bool {
    (a & b & c) == 0
}
pub fn r634ky_46bfd0_force(a: u8, b: u8, c: u8) -> u8 {
    (a | b | c) & 0x10
}
pub fn r634ky_46bfd0_overlay(a: u8, b: u8, c: u8) -> bool {
    ((a | b | c) & 1) != 0
}
pub fn r634ky_46bfd0_continue(word2: Option<u16>) -> bool {
    word2 == Some(3)
}
pub fn r634ky_46bfd0_second(flags: u8) -> bool {
    (flags & 0x40) != 0
}

/// The state+248 mod gate of sub_426FE0: Some(limit) = roll against this limit.
pub fn r634ky_426fe0_limit(state: i32) -> Option<u32> {
    let inw = |lo: i32, hi: i32| state >= lo && state <= hi;
    if inw(0, 35) || inw(371, 381) || inw(930, 951) {
        Some(0x1EAA)
    } else if inw(601, 605) || inw(882, 893) || inw(745, 757) {
        Some(0x1EC3)
    } else {
        None
    }
}
pub fn r634ky_426fe0_roll_fires(roll: u32, limit: u32) -> bool {
    roll % 0x1F40 > limit
}
pub fn r634ky_426fe0_seed(draw: u32, second_path: bool) -> u32 {
    if second_path {
        draw % 0x46 + 28
    } else {
        draw % 0x64 + 28
    }
}

pub fn r634ky_4e6720_dash_color(k: u32) -> u32 {
    if ((1 + k) % 4) >= 2 {
        0xFF00_0F26
    } else {
        0xFF02_132A
    }
}
pub fn r634ky_4e6720_columns(x0: i32, widths: &[u8]) -> Vec<i32> {
    let total: i32 = widths.iter().map(|&w| w as i32).sum();
    let mut out = vec![x0 + 4 + total];
    let mut acc = 0i32;
    for j in 0..widths.len().saturating_sub(1) {
        acc += widths[j] as i32;
        out.push(x0 - 3 + acc);
    }
    out
}

pub fn r634ky_53bfa0_row_color(a1_nonzero: bool, flags_8287c0: u32, selected: bool) -> u32 {
    if a1_nonzero && (flags_8287c0 & 1) != 0 {
        0xFF90_8080
    } else if selected || a1_nonzero {
        0xFFFF_FFFF
    } else {
        0xFF28_B4D7
    }
}
pub fn r634ky_53bfa0_border(v13: u32) -> u32 {
    if v13 == 0xFF28_B4D7 {
        0xFF00_000C
    } else {
        0xFFC8_C8C8
    }
}
pub fn r634ky_53bfa0_tick(flags35: u8) -> u32 {
    if flags35 & 0x10 != 0 {
        0xFF00_EE00
    } else {
        0xFF73_C8FF
    }
}
pub fn r634ky_53bfa0_pager(done: bool, count: i32) -> bool {
    done || count >= 8
}

pub fn r634ky_487e40_probe(ptr_nonzero: bool, measured: i16) -> i32 {
    if ptr_nonzero {
        measured as i32
    } else {
        -1
    }
}
/// k-th far pointer dword index: 5B7A18 + 23*v2 + 2*k; its value is the next dword.
pub fn r634ky_487e40_slot(v2: usize, k: usize) -> usize {
    23 * v2 + 2 * k
}

pub fn r634ky_45d8c0_radius(speed: i16) -> f64 {
    ((speed as i32) << 8) as f64 * f32::from_bits(0x3780_0000) as f64
}
pub fn r634ky_45d8c0_gate(radius: f64, v39: f32, dist: f64, v55: f32) -> bool {
    radius + v39 as f64 > dist && radius * 2.0 > v55 as f64
}
pub fn r634ky_45d8c0_slow(v103: f32) -> f32 {
    v103 * f32::from_bits(0x3E18_B62B) + 5.0
}
pub fn r634ky_45d8c0_event(v27: i32, v103: f32) -> u32 {
    if v27 == 1 {
        393_226
    } else if v27 == 2 {
        if v103 > 2.0 {
            393_227
        } else {
            0
        }
    } else if v27 < 0 {
        393_226
    } else {
        0
    }
}
pub fn r634ky_45d8c0_timer(v27: i32, v103: f32) -> f32 {
    if v27 == 2 && v103 > 2.0 {
        15.0
    } else if v27 < 0 {
        r634ky_45d8c0_slow(v103)
    } else {
        0.0
    }
}

pub fn r634ky_4ceb30_bucket(speed: i32) -> i32 {
    let t = 5 * speed / 6;
    let mut digits = 0;
    while digits < 10 && t > 4250 + 500 * digits {
        digits += 1;
    }
    400 + 50 * digits
}
pub fn r634ky_4ceb30_suffix(hi: i32) -> &'static str {
    if hi > 320 {
        "H"
    } else {
        "L"
    }
}
pub fn r634ky_4ceb30_items(mode: i32) -> usize {
    if mode == 1 {
        2
    } else {
        1
    }
}
pub fn r634ky_4ceb30_patch_b(s: &str) -> String {
    let mut b = s.as_bytes().to_vec();
    if b.len() > 3 {
        b[3] = b'B';
    }
    String::from_utf8(b).unwrap()
}

pub fn r634ky_577360_pkt_size(a4: i32, byte30: u8, shift: u32, byte31: u8) -> u32 {
    let n = a4.max(6).max(byte30 as i32);
    let half = (1u32 << shift) / 2;
    let span = half - 1;
    let header = if byte31 == 0 { 512 } else { 256 };
    let rows = (n as u32 + 21) & !3u32;
    header + rows * (span + half) + 176
}
pub fn r634ky_577360_span(shift: u32) -> u32 {
    (1u32 << shift) / 2 - 1
}

pub fn r634ky_468010_base_color(a2_nonzero: bool) -> u32 {
    if a2_nonzero {
        0xFFFF_E440
    } else {
        0xFF34_F9D5
    }
}
pub fn r634ky_468010_blink(xi92: u32) -> (u16, bool) {
    (((xi92 + 1) % 30) as u16, xi92 < 15)
}
pub fn r634ky_468010_wrap(measured: i32, width: i32) -> (i32, u32) {
    if measured + 27 <= width {
        (width / 2 + 1 - measured / 2, 0)
    } else {
        let lines = measured + 27 - width / 2;
        (0, lines as u32 / measured as u32)
    }
}
pub fn r634ky_468010_clamp_lines(lines: u32, chars: u32) -> u32 {
    lines.min(chars.saturating_sub(1))
}

pub fn r634ky_46bc80_fade_value(v12: f32, scale: f32, bias: f32) -> f32 {
    (1.0 - v12) * scale + bias
}
pub fn r634ky_46bc80_continue(word2: Option<u16>) -> bool {
    word2 == Some(3)
}

/// Desired [5B2B94, 5B2B98, 5B2BAC, 5B2B9C] for the dump constants 8287D0=1, 5B2BA0=1.
pub fn r634ky_46ac50_state(flags: u16) -> [u32; 4] {
    [
        (flags & 1 != 0) as u32,
        if flags & 8 != 0 { 0 } else { 1 },
        if flags & 0x80 != 0 { 0 } else { 1 },
        (flags & 0x40 != 0) as u32,
    ]
}
pub fn r634ky_46ac50_uv_mode(flags: u16) -> u8 {
    if flags & 4 != 0 {
        1
    } else if flags & 2 != 0 {
        2
    } else {
        0
    }
}
pub fn r634ky_46ac50_continue(flags: u16, word2: u16, word3: u16) -> bool {
    word2 == 1 && word3 == flags
}

pub fn r634ky_4c9050_key_seconds(v: i32) -> f32 {
    v as f32 * f32::from_bits(0x3B36_0B61)
}
pub fn r634ky_4c9050_third(v: i32) -> f32 {
    v as f32 * 10.0
}
pub fn r634ky_4c9050_cascade(a4: f64) -> [f64; 6] {
    let mut out = [0.0f64; 6];
    let mut cur = a4 * 3000.0;
    for slot in &mut out {
        *slot = cur;
        cur *= 3000.0;
    }
    out
}
pub fn r634ky_4c9050_flags(a: bool, b: bool, c: bool) -> [bool; 3] {
    [a, !b, c]
}

pub fn r634ky_462f30_action(action: i32) -> u8 {
    match action {
        3 => 2,
        1 => 1,
        _ => 0,
    }
}
/// 0 = leave flag as is, 2 = immediate success, 6 = run the race-resolution body.
pub fn r634ky_462f30_poll(poll: i32, limit: i32) -> u8 {
    if poll < 0 || limit < poll {
        0
    } else if poll == limit {
        2
    } else {
        6
    }
}
/// OR bit LOBYTE(id) for ids >= 10 into 7C4810; bool = at least one new bit.
pub fn r634ky_462f30_mask(ids: &[i32]) -> (u32, bool) {
    let mut mask = 0u32;
    let mut added = false;
    for &id in ids {
        if id >= 10 {
            let bit = 1u32.wrapping_shl(id as u32);
            if mask & bit == 0 {
                added = true;
            }
            mask |= bit;
        }
    }
    (mask, added)
}

pub fn r634ky_40ae70_sign(odd: bool, flags: u32, high_flag: bool) -> f32 {
    if odd {
        if flags & 0x20 != 0 {
            -2.0
        } else {
            2.0
        }
    } else if high_flag {
        2.0
    } else {
        -2.0
    }
}
/// Final store: base (a1+8) + sign*(a1+52..60); the interim base+3*(a1+76..84) is overwritten.
pub fn r634ky_40ae70_aim(base: [f32; 3], v52: [f32; 3], sign: f32) -> [f32; 3] {
    [
        base[0] + sign * v52[0],
        base[1] + sign * v52[1],
        base[2] + sign * v52[2],
    ]
}
pub fn r634ky_40ae70_base(use_20: bool, pos: [f32; 3], off20: [f32; 3]) -> [f32; 3] {
    if use_20 {
        [pos[0] + off20[0], pos[1] + off20[1], pos[2] + off20[2]]
    } else {
        pos
    }
}
pub fn r634ky_40ae70_base_score(dist: f32) -> i32 {
    (100.0 - dist) as i32
}
pub fn r634ky_40ae70_bonus(
    self_flags: u8,
    other_flags: u8,
    extra_tens: u8,
    f80_lt_half: bool,
    f2348: bool,
    geom_gt_minus3: bool,
) -> i32 {
    let mut s = 0;
    if self_flags & 1 != 0 && other_flags & 0x20 != 0 {
        s += 30 + (extra_tens.min(2) as i32) * 10;
    }
    if self_flags & 0x20 != 0 && other_flags & 1 != 0 {
        s += 40;
    }
    if f80_lt_half {
        s += 40;
    }
    if f2348 {
        s += 40;
    }
    if other_flags & 0x10 != 0 {
        s -= 20;
    }
    if geom_gt_minus3 {
        s -= 30;
    }
    s
}
pub fn r634ky_40ae70_best(scores: &[i32]) -> Option<usize> {
    let mut best = 0i32;
    let mut at = None;
    for (i, &s) in scores.iter().enumerate() {
        if s > best {
            best = s;
            at = Some(i);
        }
    }
    at
}

/// 1=253 sentinel pointer, 2=254 cell, 3=header field (<38), 0=ignored command.
pub fn r634ky_564154_cmd(cmd: u16) -> u8 {
    match cmd {
        253 => 1,
        254 => 2,
        0..=37 => 3,
        _ => 0,
    }
}
pub fn r634ky_564154_in_box(v5: i32, v6: i32, bounds: [i32; 4]) -> bool {
    v6 >= bounds[0] && v6 <= bounds[1] && v5 >= bounds[2] && v5 <= bounds[3]
}
pub fn r634ky_564154_record_offset(count: u32) -> u32 {
    4 * count
}
pub fn r634ky_564154_error(a1_null: bool, v37: i32) -> i32 {
    if a1_null {
        -8
    } else {
        v37
    }
}

pub fn r634ky_46a640_uv_mode(flags: u16) -> u8 {
    if flags & 4 != 0 {
        1
    } else if flags & 2 != 0 {
        2
    } else {
        0
    }
}
/// 1=46A370, 2=455750, 3=9E7FEC with 706 bracket, 4=9E7FEC, 5=455600.
pub fn r634ky_46a640_path(flags: u16, other_byte8_10: bool, any20_10: bool, any20_1: bool) -> u8 {
    if flags & 0x10 != 0 {
        1
    } else if !other_byte8_10 {
        5
    } else if any20_10 {
        2
    } else if any20_1 {
        3
    } else {
        4
    }
}

/// [dword_9E800C(10), 4, 8287CC, 8287C8, 8287D0, 8287D8] assigned by sub_5041C0.
pub fn r634ky_5041c0_core(mode: u32, d21_ok: bool) -> Option<[u32; 6]> {
    match mode {
        0 => Some([2, 0, 0, 0, 0, 0]),
        1 | 2 => Some([2, 1, 1, 1, 1, 1]),
        3 => Some([2, 1, 1, 1, d21_ok as u32, d21_ok as u32]),
        _ => None,
    }
}
pub fn r634ky_5041c0_efa4(bits: u32, width: u32) -> u32 {
    if bits & 0xF == 1 {
        0x0080_0000
    } else {
        width / 2
    }
}

pub fn r634ky_4e1a40_pack(a: u8, b: u8, g: u8, r: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16 | (a as u32) << 24
}
pub fn r634ky_4e1a40_shl6(v: i32) -> i32 {
    v << 6
}

pub fn r634ky_508770_custom_tga(flags20: bool, mode: u32, allow: bool) -> bool {
    if !flags20 {
        false
    } else {
        match mode {
            0 | 1 | 4 | 5 => true,
            _ => allow,
        }
    }
}
pub fn r634ky_508770_selected(mode_7c4bec: u32, v20: u32, current: u32) -> bool {
    mode_7c4bec != 1 && v20 == current
}
pub fn r634ky_508770_apply_flag(flags504: u8) -> bool {
    flags504 & 8 != 0
}

/// Gate terms from sub_4FE800 before the mode table and 59BBE8 check.
pub fn r634ky_4fe800_gate_ok(
    p56_nonzero: bool,
    d84: u32,
    b1135: u8,
    b58: u32,
    b64: u32,
    b5c: u32,
) -> bool {
    p56_nonzero && d84 == 1 && b1135 == 0 && b58 != 0 && b64 + 60 <= b5c
}
pub fn r634ky_4fe800_budget(b58: u32, b64: u32, b5c: u32) -> bool {
    b58 != 0 && b64 + 60 <= b5c
}
pub fn r634ky_4fe800_level_hit(metric: f32) -> bool {
    metric.abs() >= f32::from_bits(0x3F00_0000)
}

pub fn r634ky_4d4490_origin(scale: f32, v11: f32, v10: f32) -> (f32, f32) {
    (scale * 57.0 + v11, scale * 66.0 + v10)
}
pub fn r634ky_4d4490_quad(x0: f32, y0: f32, scale: f32) -> [f32; 8] {
    let w = 10.0 * scale;
    let h = 18.0 * scale;
    [x0, y0, x0 + w, y0, x0 + w, y0 + h, x0, y0 + h]
}
pub fn r634ky_4d4490_tag_color(
    default_color: u32,
    v24: i32,
    v23: i32,
    same_racer_ok: bool,
    high_override: bool,
) -> u32 {
    let mut c = default_color;
    if same_racer_ok {
        c = if v24 - 1 >= v23 {
            0x9FFA_0000
        } else {
            0x9FFA_FA00
        };
    }
    if high_override {
        c = 0x9FFA_0000;
    }
    c
}
pub fn r634ky_4d4490_label(b1107: u8) -> char {
    let v = b1107 as i32 - 1;
    if v <= 0 {
        if v == -1 {
            'R'
        } else {
            'N'
        }
    } else {
        char::from(b'0' + v as u8)
    }
}

pub fn r634ky_4a21c0_not_len(len_with_nul: u32) -> u32 {
    !len_with_nul
}
pub fn r634ky_4a21c0_flags(old: u8) -> u8 {
    old & !1
}
pub fn r634ky_4a21c0_retry(loaded_zero: bool, available: bool) -> bool {
    loaded_zero && available
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R634KY_OBS
            .iter()
            .find(|o| o.label == label)
            .map(|o| o.v)
            .unwrap_or_else(|| panic!("missing observation {label}"))
    }

    #[test]
    fn r634ky_obs_table_well_formed() {
        assert_eq!(R634KY_DUMPS.len(), 7);
        assert_eq!(R634KY_FUNCS.len(), 24);
        assert_eq!(R634KY_OBS.len(), 125);
        let mut labels = std::collections::BTreeSet::new();
        for o in &R634KY_OBS {
            assert!(labels.insert(o.label), "duplicate {}", o.label);
            assert!(o.label.len() >= 8);
        }
        let mut names = std::collections::BTreeSet::new();
        let mut tests = std::collections::BTreeSet::new();
        for f in &R634KY_FUNCS {
            assert!(names.insert(f.name), "duplicate {}", f.name);
            assert!(tests.insert(f.test), "duplicate test {}", f.test);
            assert_eq!(f.sha256.len(), 64);
            assert_ne!(f.fnv64, 0);
            assert!(f.semantic.len() > 40);
            assert!(f.test.starts_with("r634ky_"));
        }
        let total: u32 = R634KY_FUNCS.iter().map(|f| f.size as u32).sum();
        assert_eq!(total, 20_357);
        assert!(R634KY_FUNCS.windows(2).all(|w| w[0].ea < w[1].ea));
    }

    #[test]
    fn r634ky_4ea9f0_roster() {
        assert_eq!(obs("4EA9F0.mode"), [0x00000000; 7]);
        assert_eq!(obs("4EA9F0.roster"), [0x00010000; 7]);
        assert_eq!(obs("4EA9F0.ctx"), [0x00000000; 7]);
        assert_eq!(obs("4EA9F0.power"), [0x00000000; 7]);
        assert_eq!(obs("4EA9F0.colour"), [0x00000000; 7]);
        assert_eq!(obs("4EA9F0.dest"), [0x65766952; 7]);
        assert_eq!(r634ky_4ea9f0_power(7, false), 7);
        assert_eq!(r634ky_4ea9f0_power(7, true), 0);
        for x in 0u8..=255 {
            let b = r634ky_4ea9f0_glow_bits(x);
            assert_eq!(
                b,
                [
                    (x >> 1) & 1,
                    (x >> 2) & 1,
                    (x >> 3) & 1,
                    (x >> 4) & 1,
                    x & 1
                ]
            );
        }
        assert_eq!(r634ky_4ea9f0_glow_bits(0x11), [0, 0, 0, 1, 1]);
        assert_eq!(r634ky_4ea9f0_glow_bits(0x0E), [1, 1, 1, 0, 0]);
        assert_eq!((obs("4EA9F0.roster")[0] >> 16) as usize, 1);
    }

    #[test]
    fn r634ky_46bfd0_chain() {
        assert_eq!(obs("46BFD0.active"), [0x00000000; 7]);
        assert_eq!(
            obs("46BFD0.id"),
            [0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000]
        );
        // 0046BFEA..0046C006: the body is entered only when the three +20 bytes AND to zero.
        assert!(r634ky_46bfd0_process(0x10, 0x30, 0x00));
        assert!(!r634ky_46bfd0_process(0x10, 0x30, 0x10));
        assert!(!r634ky_46bfd0_process(0x11, 0x11, 0x11));
        assert_eq!(r634ky_46bfd0_force(0, 0x14, 0x20), 0x10);
        assert_eq!(r634ky_46bfd0_force(0, 0x04, 0x20), 0);
        assert!(r634ky_46bfd0_overlay(0, 0, 1));
        assert!(r634ky_46bfd0_continue(Some(3)));
        assert!(!r634ky_46bfd0_continue(None));
        assert!(!r634ky_46bfd0_continue(Some(6)));
        assert!(r634ky_46bfd0_second(0x40));
        assert!(!r634ky_46bfd0_second(0x80));
    }

    #[test]
    fn r634ky_426fe0_event_roll() {
        assert_eq!(obs("426FE0.mode"), [0x00000000; 7]);
        assert_eq!(obs("426FE0.slot"), [0x00000000; 7]);
        assert_eq!(obs("426FE0.race"), [0x00000001; 7]);
        assert_eq!(obs("426FE0.raceidx"), [0x00000001; 7]);
        assert_eq!(r634ky_426fe0_limit(0), Some(0x1EAA));
        assert_eq!(r634ky_426fe0_limit(35), Some(0x1EAA));
        assert_eq!(r634ky_426fe0_limit(36), None);
        assert_eq!(r634ky_426fe0_limit(371), Some(0x1EAA));
        assert_eq!(r634ky_426fe0_limit(381), Some(0x1EAA));
        assert_eq!(r634ky_426fe0_limit(382), None);
        assert_eq!(r634ky_426fe0_limit(602), Some(0x1EC3));
        assert_eq!(r634ky_426fe0_limit(745), Some(0x1EC3));
        assert_eq!(r634ky_426fe0_limit(757), Some(0x1EC3));
        assert_eq!(r634ky_426fe0_limit(758), None);
        assert_eq!(r634ky_426fe0_limit(883), Some(0x1EC3));
        assert_eq!(r634ky_426fe0_limit(930), Some(0x1EAA));
        assert_eq!(r634ky_426fe0_limit(951), Some(0x1EAA));
        assert_eq!(r634ky_426fe0_limit(952), None);
        assert!(r634ky_426fe0_roll_fires(0x1EAA + 1, 0x1EAA));
        assert!(!r634ky_426fe0_roll_fires(0x1EAA, 0x1EAA));
        assert_eq!(r634ky_426fe0_seed(100, false), 28);
        // 004270E3..004270E5: remainder (0..99) + 0x1C is passed as ecx; no wrap at 100.
        assert_eq!(r634ky_426fe0_seed(99, false), 127);
        assert_eq!(r634ky_426fe0_seed(70, true), 28);
        // 004272E1..004272E3: remainder (0..69) + 0x1C; no wrap at 70.
        assert_eq!(r634ky_426fe0_seed(69, true), 97);
    }

    #[test]
    fn r634ky_4e6720_dashes() {
        assert_eq!(r634ky_4e6720_dash_color(0), 0xFF02_132A);
        assert_eq!(r634ky_4e6720_dash_color(1), 0xFF00_0F26);
        assert_eq!(r634ky_4e6720_dash_color(2), 0xFF00_0F26);
        assert_eq!(r634ky_4e6720_dash_color(3), 0xFF02_132A);
        assert_eq!(
            r634ky_4e6720_columns(100, &[10, 20, 30]),
            vec![164, 107, 127]
        );
        assert_eq!(r634ky_4e6720_columns(50, &[7]), vec![61]);
        assert_eq!(r634ky_4e6720_columns(50, &[]), vec![54]);
    }

    #[test]
    fn r634ky_53bfa0_rows() {
        assert_eq!(obs("53BFA0.v16"), [0x0000007B; 7]);
        assert_eq!(obs("53BFA0.sel"), [0x00000000; 7]);
        assert_eq!(obs("53BFA0.flags"), [0x00000008; 7]);
        assert_eq!(obs("53BFA0.offset"), [0x00000000; 7]);
        assert_eq!(obs("53BFA0.count"), [0x00000000; 7]);
        assert_eq!(r634ky_53bfa0_row_color(false, 8, false), 0xFF28_B4D7);
        assert_eq!(r634ky_53bfa0_row_color(false, 8, true), 0xFFFF_FFFF);
        assert_eq!(r634ky_53bfa0_row_color(true, 8, false), 0xFFFF_FFFF);
        assert_eq!(r634ky_53bfa0_row_color(true, 9, false), 0xFF90_8080);
        assert_eq!(r634ky_53bfa0_border(0xFF28_B4D7), 0xFF00_000C);
        assert_eq!(r634ky_53bfa0_border(0xFFFF_FFFF), 0xFFC8_C8C8);
        assert_eq!(r634ky_53bfa0_tick(0x10), 0xFF00_EE00);
        assert_eq!(r634ky_53bfa0_tick(0x00), 0xFF73_C8FF);
        assert!(r634ky_53bfa0_pager(true, 0));
        assert!(r634ky_53bfa0_pager(false, 8));
        assert!(!r634ky_53bfa0_pager(false, 7));
    }

    #[test]
    fn r634ky_487e40_fonts() {
        assert_eq!(obs("487E40.ptr0"), [0x00596680; 7]);
        assert_eq!(obs("487E40.val0"), [0x0000000C; 7]);
        assert_eq!(obs("487E40.ptr1"), [0x00596685; 7]);
        assert_eq!(obs("487E40.val1"), [0x0000000D; 7]);
        assert_eq!(r634ky_487e40_probe(true, 12), 12);
        assert_eq!(r634ky_487e40_probe(false, 12), -1);
        assert_eq!(r634ky_487e40_probe(true, -2), -2);
        assert_eq!(r634ky_487e40_slot(0, 0), 0);
        assert_eq!(r634ky_487e40_slot(0, 7), 14);
        assert_eq!(r634ky_487e40_slot(1, 0), 23);
        assert_eq!(r634ky_487e40_slot(3, 5), 79);
    }

    #[test]
    fn r634ky_45d8c0_contacts() {
        assert_eq!(obs("45D8C0.f292d"), [0x37800000; 7]);
        assert_eq!(obs("45D8C0.f2931"), [0x40000000; 7]);
        assert_eq!(obs("45D8C0.f2935"), [0x47800000; 7]);
        assert_eq!(obs("45D8C0.d293dhi"), [0x40000000; 7]);
        assert_eq!(obs("45D8C0.f2945"), [0x3E18B62B; 7]);
        assert_eq!(obs("45D8C0.f2949"), [0x40A00000; 7]);
        assert_eq!(obs("45D8C0.f0974"), [0x3F800000; 7]);
        assert_eq!(r634ky_45d8c0_radius(256), 1.0);
        assert_eq!(r634ky_45d8c0_radius(0), 0.0);
        assert_eq!(r634ky_45d8c0_radius(-512), -2.0);
        assert!(r634ky_45d8c0_gate(1.0, 0.5, 1.25, 1.5));
        assert!(!r634ky_45d8c0_gate(1.0, 0.5, 1.5, 1.5));
        assert!(!r634ky_45d8c0_gate(1.0, 0.5, 1.0, 2.0));
        assert!((r634ky_45d8c0_slow(0.0) - 5.0).abs() < 1e-5);
        assert!((r634ky_45d8c0_slow(2.0) - (0.1491 * 2.0 + 5.0)).abs() < 1e-4);
        assert_eq!(r634ky_45d8c0_event(1, 0.0), 393_226);
        assert_eq!(r634ky_45d8c0_event(2, 2.5), 393_227);
        assert_eq!(r634ky_45d8c0_event(2, 2.0), 0);
        assert_eq!(r634ky_45d8c0_event(-1, 1.0), 393_226);
        assert_eq!(r634ky_45d8c0_event(0, 1.0), 0);
        assert_eq!(r634ky_45d8c0_timer(2, 2.5), 15.0);
        assert_eq!(r634ky_45d8c0_timer(2, 2.0), 0.0);
        assert_eq!(r634ky_45d8c0_timer(-1, 0.0), 5.0);
        assert_eq!(r634ky_45d8c0_timer(1, 0.0), 0.0);
    }

    #[test]
    fn r634ky_4ceb30_speed() {
        assert_eq!(obs("4CEB30.mode"), [0x00000000; 7]);
        assert_eq!(
            obs("4CEB30.hi"),
            [0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000280, 0x00000F00]
        );
        assert_eq!(obs("4CEB30.dim"), [0x00000000; 7]);
        assert_eq!(obs("4CEB30.slot"), [0x00000000; 7]);
        assert_eq!(r634ky_4ceb30_bucket(0), 400);
        assert_eq!(r634ky_4ceb30_bucket(5100), 400); // 5*5100/6 = 4250
        assert_eq!(r634ky_4ceb30_bucket(5101), 400);
        assert_eq!(r634ky_4ceb30_bucket(5102), 450);
        assert_eq!(r634ky_4ceb30_bucket(10500), 850); // t = 8750
        assert_eq!(r634ky_4ceb30_bucket(10501), 850);
        assert_eq!(r634ky_4ceb30_bucket(10502), 900); // t = 8751
        assert_eq!(r634ky_4ceb30_bucket(100_000), 900);
        assert_eq!(r634ky_4ceb30_suffix(321), "H");
        assert_eq!(r634ky_4ceb30_suffix(320), "L");
        assert_eq!(r634ky_4ceb30_items(1), 2);
        assert_eq!(r634ky_4ceb30_items(0), 1);
        assert_eq!(r634ky_4ceb30_items(2), 1);
        assert_eq!(r634ky_4ceb30_patch_b("400L"), "400B");
        assert_eq!(r634ky_4ceb30_patch_b("850H"), "850B");
    }

    #[test]
    fn r634ky_577360_ring() {
        assert_eq!(obs("577360.serial"), [0x00000001; 7]);
        assert_eq!(obs("577360.timeout"), [0x00000190; 7]);
        assert_eq!(obs("577360.pool"), [0x00000000; 7]);
        assert_eq!(obs("577360.ready"), [0x00000000; 7]);
        assert_eq!(r634ky_577360_span(2), 1);
        assert_eq!(r634ky_577360_span(8), 127);
        assert_eq!(r634ky_577360_pkt_size(0, 0, 2, 1), 504);
        assert_eq!(r634ky_577360_pkt_size(0, 0, 2, 0), 760);
        assert_eq!(r634ky_577360_pkt_size(10, 4, 2, 1), 516);
        assert_eq!(r634ky_577360_pkt_size(10, 16, 2, 1), 540);
        assert_eq!(r634ky_577360_pkt_size(6, 0, 3, 1), 600);
        assert_eq!(r634ky_577360_pkt_size(21, 0, 2, 1), 552);
    }

    #[test]
    fn r634ky_468010_label() {
        assert_eq!(
            obs("468010.mode"),
            [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001]
        );
        assert_eq!(r634ky_468010_base_color(false), 0xFF34_F9D5);
        assert_eq!(r634ky_468010_base_color(true), 0xFFFF_E440);
        assert_eq!(r634ky_468010_blink(0), (1, true));
        assert_eq!(r634ky_468010_blink(14), (15, true));
        assert_eq!(r634ky_468010_blink(15), (16, false));
        assert_eq!(r634ky_468010_blink(29), (0, false));
        assert_eq!(r634ky_468010_wrap(20, 200), (91, 0));
        assert_eq!(r634ky_468010_wrap(100, 50), (0, 1));
        assert_eq!(r634ky_468010_clamp_lines(99, 10), 9);
        assert_eq!(r634ky_468010_clamp_lines(4, 10), 4);
        assert_eq!(r634ky_468010_clamp_lines(4, 0), 0);
    }

    #[test]
    fn r634ky_46bc80_fade() {
        assert_eq!(obs("46BC80.active"), [0x00000000; 7]);
        assert_eq!(
            obs("46BC80.id"),
            [0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000]
        );
        assert_eq!(
            obs("46BC80.f0830"),
            [0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000]
        );
        assert_eq!(
            obs("46BC80.f0834"),
            [0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x00000000]
        );
        let scale = f32::from_bits(0x3F4C_CCCD);
        let bias = f32::from_bits(0x3E4C_CCCD);
        assert!((r634ky_46bc80_fade_value(0.25, scale, bias) - 0.8).abs() < 1e-6);
        assert!((r634ky_46bc80_fade_value(0.0, scale, bias) - 1.0).abs() < 1e-6);
        assert!((r634ky_46bc80_fade_value(1.0, scale, bias) - 0.2).abs() < 1e-6);
        assert!(r634ky_46bc80_continue(Some(3)));
        assert!(!r634ky_46bc80_continue(Some(6)));
        assert!(!r634ky_46bc80_continue(None));
    }

    #[test]
    fn r634ky_46ac50_quads() {
        assert_eq!(obs("46AC50.active"), [0x00000000; 7]);
        assert_eq!(
            obs("46AC50.ctx98"),
            [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000]
        );
        assert_eq!(obs("46AC50.ctx9c"), [0x00000000; 7]);
        assert_eq!(
            obs("46AC50.ctxac"),
            [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0xFFFFFFFF, 0xFFFFFFFF]
        );
        assert_eq!(
            obs("46AC50.ctxa0"),
            [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000]
        );
        assert_eq!(obs("46AC50.refd0"), [0x00000001; 7]);
        assert_eq!(
            obs("46AC50.id"),
            [0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000]
        );
        assert_eq!(
            obs("46AC50.f0830"),
            [0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000]
        );
        assert_eq!(
            obs("46AC50.f0834"),
            [0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x00000000]
        );
        assert_eq!(r634ky_46ac50_state(0), [0, 1, 1, 0]);
        assert_eq!(r634ky_46ac50_state(0x40), [0, 1, 1, 1]);
        assert_eq!(r634ky_46ac50_state(0x01), [1, 1, 1, 0]);
        assert_eq!(r634ky_46ac50_state(0x08), [0, 0, 1, 0]);
        assert_eq!(r634ky_46ac50_state(0x80), [0, 1, 0, 0]);
        assert_eq!(r634ky_46ac50_uv_mode(4), 1);
        assert_eq!(r634ky_46ac50_uv_mode(2), 2);
        assert_eq!(r634ky_46ac50_uv_mode(0), 0);
        assert_eq!(r634ky_46ac50_uv_mode(6), 1);
        assert!(r634ky_46ac50_continue(5, 1, 5));
        assert!(!r634ky_46ac50_continue(5, 1, 4));
        assert!(!r634ky_46ac50_continue(5, 0, 5));
        assert_eq!(R634KY_46AC50_UV, [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]);
    }

    #[test]
    fn r634ky_46b400_quads() {
        assert_eq!(obs("46B400.active"), [0x00000000; 7]);
        assert_eq!(
            obs("46B400.ctx98"),
            [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000]
        );
        assert_eq!(obs("46B400.ctx9c"), [0x00000000; 7]);
        assert_eq!(
            obs("46B400.ctxac"),
            [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0xFFFFFFFF, 0xFFFFFFFF]
        );
        assert_eq!(
            obs("46B400.ctxa0"),
            [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000]
        );
        assert_eq!(obs("46B400.refd0"), [0x00000001; 7]);
        assert_eq!(
            obs("46B400.id"),
            [0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000]
        );
        assert_eq!(
            obs("46B400.f0830"),
            [0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000]
        );
        assert_eq!(
            obs("46B400.f0834"),
            [0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x00000000]
        );
        // sub_46B400 has its own EA but the same 848-byte body semantics as sub_46AC50.
        let a = R634KY_FUNCS
            .iter()
            .find(|f| f.name == "sub_46AC50")
            .unwrap();
        let b = R634KY_FUNCS
            .iter()
            .find(|f| f.name == "sub_46B400")
            .unwrap();
        assert_eq!(a.size, b.size);
        assert_ne!(a.ea, b.ea);
        assert_ne!(a.sha256, b.sha256);
        assert_ne!(a.fnv64, b.fnv64);
        assert_eq!(r634ky_46ac50_state(0), [0, 1, 1, 0]);
        assert_eq!(r634ky_46ac50_uv_mode(6), 1);
        assert!(r634ky_46ac50_continue(0x41, 1, 0x41));
        assert_eq!(R634KY_46AC50_UV[2], [1.0, 1.0]);
    }

    #[test]
    fn r634ky_4c9050_track_light() {
        assert_eq!(
            obs("4C9050.ready"),
            [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001]
        );
        assert_eq!(obs("4C9050.f94f3"), [0x3B360B61; 7]);
        assert_eq!(obs("4C9050.f94f7"), [0x41200000; 7]);
        assert_eq!(
            obs("4C9050.aa4"),
            [0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x00000000, 0x3F000000]
        );
        assert_eq!(
            obs("4C9050.aa8"),
            [0x3E6147AE, 0x3E6147AE, 0x3E6147AE, 0x3E6147AE, 0x3E6147AE, 0x00000000, 0x3E6147AE]
        );
        assert_eq!(obs("4C9050.d4fb"), [0x00000000; 7]);
        assert_eq!(obs("4C9050.d4ff"), [0x40A77000; 7]);
        assert!((r634ky_4c9050_key_seconds(360) - 1.0).abs() < 1e-5);
        assert!((r634ky_4c9050_key_seconds(180) - 0.5).abs() < 1e-5);
        assert_eq!(r634ky_4c9050_third(3), 30.0);
        let c = r634ky_4c9050_cascade(1e-9);
        assert!((c[0] - 3e-6).abs() < 1e-18);
        assert!((c[1] - 9e-3).abs() < 1e-15);
        assert!((c[2] - c[1] * 3000.0).abs() / c[2] < 1e-12);
        assert_eq!(r634ky_4c9050_flags(true, false, true), [true, true, true]);
        assert_eq!(
            r634ky_4c9050_flags(false, true, false),
            [false, false, false]
        );
    }

    #[test]
    fn r634ky_462f30_result() {
        assert_eq!(obs("462F30.race"), [0x00000001; 7]);
        assert_eq!(obs("462F30.raceidx"), [0x00000001; 7]);
        assert_eq!(obs("462F30.seen"), [0x00000000; 7]);
        assert_eq!(obs("462F30.car"), [0x0069F44C; 7]);
        assert_eq!(obs("462F30.tab"), [0x00000000; 7]);
        assert_eq!(obs("462F30.objs"), [0x0069FBF4; 7]);
        assert_eq!(r634ky_462f30_action(3), 2);
        assert_eq!(r634ky_462f30_action(1), 1);
        assert_eq!(r634ky_462f30_action(0), 0);
        assert_eq!(r634ky_462f30_action(2), 0);
        assert_eq!(r634ky_462f30_poll(2, 5), 6);
        assert_eq!(r634ky_462f30_poll(5, 5), 2);
        assert_eq!(r634ky_462f30_poll(-1, 5), 0);
        assert_eq!(r634ky_462f30_poll(6, 5), 0);
        assert_eq!(r634ky_462f30_mask(&[]), (0, false));
        assert_eq!(r634ky_462f30_mask(&[9, 10, 10]), (1 << 10, true));
        assert_eq!(r634ky_462f30_mask(&[31, 30]), (0xC000_0000, true));
        assert_eq!(r634ky_462f30_mask(&[10, 10]), (1 << 10, true));
    }

    #[test]
    fn r634ky_40ae70_pick() {
        assert_eq!(
            obs("40AE70.count"),
            [0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000000, 0x00000008]
        );
        assert_eq!(
            obs("40AE70.flags"),
            [0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6]
        );
        assert_eq!(obs("40AE70.f1297"), [0x40400000; 7]);
        assert_eq!(obs("40AE70.f12a7"), [0x42C80000; 7]);
        assert_eq!(obs("40AE70.d129f"), [0x00000000; 7]);
        assert_eq!(obs("40AE70.d12a3"), [0x3FE00000; 7]);
        assert_eq!(obs("40AE70.d12af"), [0x00000000; 7]);
        assert_eq!(obs("40AE70.d12b3"), [0xC0080000; 7]);
        assert_eq!(r634ky_40ae70_sign(true, 0x20, false), -2.0);
        assert_eq!(r634ky_40ae70_sign(true, 0x00, true), 2.0);
        assert_eq!(r634ky_40ae70_sign(false, 0x20, true), 2.0);
        assert_eq!(r634ky_40ae70_sign(false, 0x20, false), -2.0);
        assert_eq!(
            r634ky_40ae70_aim([1.0, 2.0, 3.0], [0.5, -1.0, 2.0], 2.0),
            [2.0, 0.0, 7.0]
        );
        assert_eq!(
            r634ky_40ae70_base(false, [1.0, 2.0, 3.0], [9.0, 9.0, 9.0]),
            [1.0, 2.0, 3.0]
        );
        assert_eq!(
            r634ky_40ae70_base(true, [1.0, 2.0, 3.0], [0.5, 0.5, 0.5]),
            [1.5, 2.5, 3.5]
        );
        assert_eq!(r634ky_40ae70_base_score(100.0), 0);
        assert_eq!(r634ky_40ae70_base_score(33.75), 66);
        assert_eq!(r634ky_40ae70_bonus(0, 0, 0, false, false, false), 0);
        assert_eq!(r634ky_40ae70_bonus(1, 0x20, 2, false, false, false), 50);
        assert_eq!(r634ky_40ae70_bonus(0x20, 1, 0, false, false, false), 40);
        assert_eq!(r634ky_40ae70_bonus(0, 0x10, 0, true, true, true), 30);
        assert_eq!(r634ky_40ae70_best(&[10, 40, 40, 20]), Some(1));
        assert_eq!(r634ky_40ae70_best(&[-5, 0]), None);
    }

    #[test]
    fn r634ky_564154_scan() {
        assert_eq!(
            obs("564154.rec0"),
            [0x000004A0, 0x000004A0, 0x000004A0, 0x000004A0, 0x000004A0, 0x00000020, 0x000004A0]
        );
        assert_eq!(
            obs("564154.rec1"),
            [0x07400728, 0x07400728, 0x07400C50, 0x07400728, 0x07400728, 0x4040257F, 0x4040007F]
        );
        assert_eq!(r634ky_564154_cmd(253), 1);
        assert_eq!(r634ky_564154_cmd(254), 2);
        assert_eq!(r634ky_564154_cmd(37), 3);
        assert_eq!(r634ky_564154_cmd(38), 0);
        assert_eq!(r634ky_564154_cmd(300), 0);
        assert!(r634ky_564154_in_box(5, 6, [0, 10, 4, 8]));
        assert!(!r634ky_564154_in_box(3, 6, [0, 10, 4, 8]));
        assert_eq!(r634ky_564154_record_offset(0), 0);
        assert_eq!(r634ky_564154_record_offset(3), 12);
        assert_eq!(r634ky_564154_error(true, 5), -8);
        assert_eq!(r634ky_564154_error(false, -9), -9);
    }

    #[test]
    fn r634ky_46a640_quads() {
        assert_eq!(obs("46A640.active"), [0x00000000; 7]);
        assert_eq!(
            obs("46A640.id"),
            [0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000]
        );
        assert_eq!(obs("46A640.ctx9c"), [0x00000000; 7]);
        assert_eq!(
            obs("46A640.ctx98"),
            [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000]
        );
        assert_eq!(r634ky_46a640_uv_mode(4), 1);
        assert_eq!(r634ky_46a640_uv_mode(2), 2);
        assert_eq!(r634ky_46a640_uv_mode(0x10), 0);
        assert_eq!(r634ky_46a640_path(0x10, false, false, false), 1);
        assert_eq!(r634ky_46a640_path(0, false, true, true), 5);
        assert_eq!(r634ky_46a640_path(0, true, true, false), 2);
        assert_eq!(r634ky_46a640_path(0, true, false, true), 3);
        assert_eq!(r634ky_46a640_path(0, true, false, false), 4);
        assert_eq!(R634KY_46A640_UV[3], [0.0, 1.0]);
    }

    #[test]
    fn r634ky_5041c0_mode() {
        assert_eq!(obs("5041C0.c8"), [0x00000001; 7]);
        assert_eq!(obs("5041C0.cc"), [0x00000001; 7]);
        assert_eq!(obs("5041C0.d0"), [0x00000001; 7]);
        assert_eq!(obs("5041C0.d8"), [0x00000001; 7]);
        assert_eq!(obs("5041C0.dc"), [0x00000000; 7]);
        assert_eq!(obs("5041C0.efa4"), [0x20000000; 7]);
        assert_eq!(r634ky_5041c0_core(0, false), Some([2, 0, 0, 0, 0, 0]));
        assert_eq!(r634ky_5041c0_core(1, false), Some([2, 1, 1, 1, 1, 1]));
        assert_eq!(r634ky_5041c0_core(2, false), Some([2, 1, 1, 1, 1, 1]));
        assert_eq!(r634ky_5041c0_core(3, true), Some([2, 1, 1, 1, 1, 1]));
        assert_eq!(r634ky_5041c0_core(3, false), Some([2, 1, 1, 1, 0, 0]));
        assert_eq!(r634ky_5041c0_core(4, false), None);
        assert_eq!(r634ky_5041c0_efa4(1, 640), 0x0080_0000);
        assert_eq!(r634ky_5041c0_efa4(0x11, 640), 0x0080_0000);
        assert_eq!(r634ky_5041c0_efa4(2, 640), 320);
        assert_eq!(r634ky_5041c0_efa4(0, 800), 400);
    }

    #[test]
    fn r634ky_4e1a40_glows() {
        assert_eq!(
            obs("4E1A40.col0"),
            [0xFFDEEAEB, 0xFFDEEAEB, 0xFFDEEAEB, 0xFFDEEAEB, 0xFFDEEAEB, 0x00000000, 0xFFDEEAEB]
        );
        assert_eq!(obs("4E1A40.zw0"), [0x00000000; 7]);
        assert_eq!(obs("4E1A40.rate0"), [0x00000000; 7]);
        assert_eq!(obs("4E1A40.x0"), [0x00000000; 7]);
        assert_eq!(obs("4E1A40.y0"), [0x00000000; 7]);
        assert_eq!(obs("4E1A40.tag0"), [0x00000000; 7]);
        assert_eq!(
            obs("4E1A40.col1"),
            [0xB9FFFFFF, 0xB9FFFFFF, 0xB9FFFFFF, 0xB9FFFFFF, 0xB9FFFFFF, 0x00000000, 0xB9FFFFFF]
        );
        assert_eq!(r634ky_4e1a40_pack(0xFF, 0xDE, 0xEA, 0xEB), 0xFFDE_EAEB);
        assert_eq!(r634ky_4e1a40_pack(0xB9, 0xFF, 0xFF, 0xFF), 0xB9FF_FFFF);
        assert_eq!(r634ky_4e1a40_shl6(1), 64);
        assert_eq!(r634ky_4e1a40_shl6(2), 128);
        assert_eq!(r634ky_4e1a40_shl6(-1), -64);
        // The default slot 0 colour read back from 81ACF4 is the packed 0xFFDEEAEB.
        assert_eq!(
            r634ky_4e1a40_pack(0xFF, 0xDE, 0xEA, 0xEB),
            obs("4E1A40.col0")[0]
        );
    }

    #[test]
    fn r634ky_508770_load() {
        assert_eq!(obs("508770.f68"), [0x00000000; 7]);
        assert_eq!(obs("508770.f74"), [0x00000000; 7]);
        assert_eq!(obs("508770.mode4"), [0x00000000; 7]);
        assert_eq!(obs("508770.flag"), [0x00000000; 7]);
        assert_eq!(obs("508770.mode"), [0x00000000; 7]);
        assert!(r634ky_508770_custom_tga(true, 0, false));
        assert!(r634ky_508770_custom_tga(true, 5, false));
        assert!(r634ky_508770_custom_tga(true, 1, false));
        assert!(r634ky_508770_custom_tga(true, 4, false));
        assert!(!r634ky_508770_custom_tga(true, 2, false));
        assert!(r634ky_508770_custom_tga(true, 2, true));
        assert!(!r634ky_508770_custom_tga(false, 0, true));
        assert!(r634ky_508770_selected(0, 5, 5));
        assert!(!r634ky_508770_selected(1, 5, 5));
        assert!(!r634ky_508770_selected(0, 5, 6));
        assert!(r634ky_508770_apply_flag(0x08));
        assert!(!r634ky_508770_apply_flag(0x20));
    }

    #[test]
    fn r634ky_4fe800_gate() {
        assert_eq!(
            obs("4FE800.b58"),
            [0x00000001, 0x00000000, 0x00000000, 0x00000001, 0x00000001, 0x00000000, 0x00000000]
        );
        assert_eq!(
            obs("4FE800.b64"),
            [0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000200, 0x00000000, 0x00000200]
        );
        assert_eq!(
            obs("4FE800.b5c"),
            [0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6]
        );
        assert_eq!(obs("4FE800.fbbe8"), [0x3F000000; 7]);
        assert_eq!(obs("4FE800.rd84"), [0x00000001; 7]);
        assert!(r634ky_4fe800_gate_ok(true, 1, 0, 1, 512, 572));
        assert!(!r634ky_4fe800_gate_ok(true, 1, 0, 0, 512, 572));
        assert!(!r634ky_4fe800_gate_ok(true, 1, 0, 1, 512, 571));
        assert!(!r634ky_4fe800_gate_ok(true, 0, 0, 1, 512, 572));
        assert!(!r634ky_4fe800_gate_ok(true, 1, 1, 1, 512, 572));
        assert!(!r634ky_4fe800_gate_ok(false, 1, 0, 1, 512, 572));
        let budget: Vec<bool> = (0..7)
            .map(|i| {
                r634ky_4fe800_budget(
                    obs("4FE800.b58")[i],
                    obs("4FE800.b64")[i],
                    obs("4FE800.b5c")[i],
                )
            })
            .collect();
        assert_eq!(budget, vec![false, false, false, true, true, false, false]);
        assert!(r634ky_4fe800_level_hit(0.5));
        assert!(r634ky_4fe800_level_hit(-0.6));
        assert!(!r634ky_4fe800_level_hit(0.49));
    }

    #[test]
    fn r634ky_4d4490_tag() {
        assert_eq!(
            obs("4D4490.f078"),
            [0x40100000, 0x40100000, 0x40100000, 0x40100000, 0x40100000, 0x00000000, 0x40100000]
        );
        assert_eq!(
            obs("4D4490.f088"),
            [0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000]
        );
        assert_eq!(
            obs("4D4490.f08c"),
            [0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000]
        );
        assert_eq!(
            obs("4D4490.d094"),
            [0x000010DC, 0x000010DC, 0x000010DC, 0x000010DC, 0x000010DC, 0x00000000, 0x000010DC]
        );
        assert_eq!(obs("4D4490.g967"), [0x42640000; 7]);
        assert_eq!(obs("4D4490.g96b"), [0x42840000; 7]);
        assert_eq!(obs("4D4490.g96f"), [0x41200000; 7]);
        assert_eq!(obs("4D4490.g973"), [0x41900000; 7]);
        assert_eq!(obs("4D4490.g977"), [0x40000000; 7]);
        assert_eq!(obs("4D4490.g97b"), [0x3F000000; 7]);
        let s = f32::from_bits(obs("4D4490.f088")[0]);
        assert_eq!(s, 4.5);
        let (x, y) = r634ky_4d4490_origin(s, 0.0, 0.0);
        assert_eq!((x, y), (256.5, 297.0));
        assert_eq!(
            r634ky_4d4490_quad(256.5, 297.0, 4.5),
            [256.5, 297.0, 301.5, 297.0, 301.5, 378.0, 256.5, 378.0]
        );
        assert_eq!(
            r634ky_4d4490_tag_color(0xFFC0_C0C0, 0, 0, false, false),
            0xFFC0_C0C0
        );
        assert_eq!(
            r634ky_4d4490_tag_color(0xFFC0_C0C0, 3, 1, true, false),
            0x9FFA_0000
        );
        // 004D4731..004D4741: dec v24, cmp v23, jge -> 0x9FFA0000; below -> 0x9FFAFA00.
        assert_eq!(
            r634ky_4d4490_tag_color(0xFFC0_C0C0, 2, 1, true, false),
            0x9FFA_0000
        );
        assert_eq!(
            r634ky_4d4490_tag_color(0xFFC0_C0C0, 1, 1, true, false),
            0x9FFA_FA00
        );
        assert_eq!(
            r634ky_4d4490_tag_color(0xFFC0_C0C0, 0, 0, false, true),
            0x9FFA_0000
        );
        assert_eq!(r634ky_4d4490_label(0), 'R');
        assert_eq!(r634ky_4d4490_label(1), 'N');
        assert_eq!(r634ky_4d4490_label(2), '1');
        assert_eq!(r634ky_4d4490_label(13), '<'); // 48 + 12
    }

    #[test]
    fn r634ky_4a21c0_cutout() {
        assert_eq!(
            obs("4A21C0.ctx"),
            [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0321D740, 0x00000000]
        );
        assert_eq!(obs("4A21C0.b82c"), [0x00000000; 7]);
        assert_eq!(obs("4A21C0.retry"), [0x00000001; 7]);
        assert_eq!(obs("4A21C0.pending"), [0x00000001; 7]);
        assert_eq!(
            obs("4A21C0.tick"),
            [0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650]
        );
        assert_eq!(
            obs("4A21C0.mode"),
            [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001]
        );
        assert_eq!(r634ky_4a21c0_not_len(0), u32::MAX);
        assert_eq!(r634ky_4a21c0_not_len(10), !10u32);
        assert_eq!(r634ky_4a21c0_flags(0xFF), 0xFE);
        assert_eq!(r634ky_4a21c0_flags(0x01), 0x00);
        assert_eq!(r634ky_4a21c0_flags(0x00), 0x00);
        assert!(r634ky_4a21c0_retry(true, true));
        assert!(!r634ky_4a21c0_retry(false, true));
        assert!(!r634ky_4a21c0_retry(true, false));
        assert_eq!(
            R634KY_4A21C0_PROBES,
            ["Cutout", "Cutout2", "Base", "Base2", "Left"]
        );
    }
}
