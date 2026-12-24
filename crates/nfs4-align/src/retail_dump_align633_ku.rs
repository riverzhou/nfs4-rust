//! Round 633 Batch KU -- dump-numeric alignment of 24 functions (448..507 B, T2).
//!
//! Evidence is limited to the Hex-Rays body, the byte-pinned code in the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`; never raw VA indexing), and the dumped
//! globals observed across those seven dumps.
//!
//! All twenty-four code ranges are byte-identical in 7/7 dumps (11411 bytes total).
//! `R633KU_OBS` holds the value of each observed global in `R633KU_DUMPS` order.
//! The tests are table-driven over the function metadata, the dumped observations and
//! the constant tables below.

#![allow(dead_code)]

pub const R633KU_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub struct R633KuFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R633KU_FUNCS: [R633KuFn; 24] = [
    R633KuFn {
        name: "sub_5865F0",
        ea: 0x0058_65F0,
        size: 448,
        sha256: "af31dc32daacada4089283d0afcca4a697b337c98c0b09df067744e17b0784a0",
        fnv64: 0x501F_7E76_41F7_B96D,
        semantic: "streaming ring consume: a1[849]==0 -> -1; a2<=0 -> 1; pull from ring a1[417..] (432 dwords) while a1[851]<a1[850]; refill a1[852]=432 via 588CE0; take=min(left,want,avail); empty stream byte tag -> 588BF4 or header a1[1]=byte1, a1[2]=8, a1[0]=ptr+2; else zero-fill and reset totals; return 1",
        test: "r633ku_5865f0_stream_ring",
    },
    R633KuFn {
        name: "sub_4C1570",
        ea: 0x004C_1570,
        size: 450,
        sha256: "62482d4639d62e19abdb7924b8a52aea9ceed6702b4729eb3cc51a56d50dd4ea",
        fnv64: 0xFCC5_8DF7_0AC4_4155,
        semantic: "per-frame state tick on 741CC8: gate 4C14E0(obj) && unchanged; if (7C4BE4<=1 || 8290B0==2): float[obj+220]>=0 -> 741CD0=0; word[obj+420]!=0 -> 4C1850+4C1890; else handle 741CCC, 741CC0 reload 2, 741D60 countdown, 7C470C/7C4714/7C4718/7C4710 branches; negative signal latches 741CD0=1 once; other mode resets via 4C1850+4C1890",
        test: "r633ku_4c1570_state_tick",
    },
    R633KuFn {
        name: "sub_466530",
        ea: 0x0046_6530,
        size: 452,
        sha256: "8242b03b22cde3c3a610d8ba9e672d4e671da462bb39f69601d28674bb050f51",
        fnv64: 0xA905_DC14_EEC0_D4BA,
        semantic: "race time summary: 4510F0 -> v9[25], 49C5F0(v13); if sum(v11,v17,v15,v13[0])<=0: add 475E20() for i=1..682520+1 while v9[3]<i; if 476BF0()<total -> 6824C0=530080(), 6824C4=0, 481E40(0), return 2; else 49F820(total), sprintf to 6824D0, set C0/C4/C8/CC, 481A00(0,0,0,466410); else C0=530080(), C4=0, 481E40(0); return 2",
        test: "r633ku_466530_time_summary",
    },
    R633KuFn {
        name: "sub_558190",
        ea: 0x0055_8190,
        size: 454,
        sha256: "c58f3f7a8df8969ccab04afda25d105a8700196d8fd29532d0c69b5ebf5a86e2",
        fnv64: 0xF44F_A560_B959_EA4E,
        semantic: "network select loop: deadline=556150()+4; AF(6) port 0x452; select+recvfrom(512) under CS 5C3A24; accept 4-byte packets via 558030 -> 557FF0; on select error stop; heartbeat when 9ED3A8!=0 && deadline<556150() -> 557FF0, deadline+=60000; timeout sets 9ED402=4096, 557FF0, 9ED3A4=1",
        test: "r633ku_558190_net_loop",
    },
    R633KuFn {
        name: "sub_442480",
        ea: 0x0044_2480,
        size: 457,
        sha256: "5c277b1eafc9ec6b90b6f5cb218c7765c54facbbf6f8bc61e25b72e06d891ff3",
        fnv64: 0xEB8E_E9A6_282B_8CE9,
        semantic: "menu enable flags: 72B830=7C4B40; item byte[+8] through 47EE80: CarColorSelect (clear 0x7E, set 0x81 if 472EA0()||473090()==1||472E50()), CarColorChange (bit0), Convertible options (472BE0()==0||472C30() -> set, 7C4B4C=0 else clear; 472C30 sets 7C4B4C=1), Carcompare (bit0 if 472EA0()||7C4BEC>1), Showcase (bit0, cleared if 7C4BEC<=1 && 472A50()); return 0",
        test: "r633ku_442480_menu_flags",
    },
    R633KuFn {
        name: "sub_5835D4",
        ea: 0x0058_35D4,
        size: 457,
        sha256: "4734bdb6456af8d280f32bd0e52a438a5864707aa5f59658f145b9ef38033b9d",
        fnv64: 0x0669_9B9E_DFF2_01B0,
        semantic: "float ring append/consume: fields +40 count, +44 data, +16 out ptr, +28 read, +32 cap, +272 hook; if a2>count flush count floats then take min(cap-read-27, a2-count) clamped >=0, *a1=take, +12=15*read/28+base, 565C10; copy take floats back; hook=58340C with saved +4/+8 and tail call; else copy a2 floats out and shift count",
        test: "r633ku_5835d4_float_ring",
    },
    R633KuFn {
        name: "sub_5342A0",
        ea: 0x0053_42A0,
        size: 460,
        sha256: "ec9c617e06cb5fe79df74489b0f42875a5be631d19aca4dddf7d8d1305ed2d7f",
        fnv64: 0x9FA7_4739_CDA5_EE64,
        semantic: "viewport flag pass: for i<a1 each triple a3[0..3] at stride 32 structs in a2; flags byte +20: z=+12 outside [0,680F94) -> 16; else y=+4 <0 or <680F80 -> 8, >680F84 -> 4; x=+0 <0 or <680F78 -> 1, >680F7C -> 2; a3 += 3",
        test: "r633ku_5342a0_viewport_flags",
    },
    R633KuFn {
        name: "sub_54EAD0",
        ea: 0x0054_EAD0,
        size: 461,
        sha256: "3ff1a4d16ffe9841b8ffe644463e53721e8924ad298205471c9b990d03e75fbf",
        fnv64: 0xFA6A_2461_1896_D76A,
        semantic: "main Win32 message loop: 54E920(&9ED650) -> hWnd; 5469B0/546A20/delay; 9EDAB1 selects SetForegroundWindow vs GetClientRect+ClientToScreen -> 9EDAB8/9EDABC; SetActiveWindow, 9ED64C=1; pump GetMessageA with CS 5C4350, 54DF20 hook, Translate/DispatchMessageA; quit callback 5C435C else 54A6A0(54DCC0,1,10); destroy on 5C4324; hide cursor when 9EDAB1 && 55B040() && !55AF90()",
        test: "r633ku_54ead0_message_loop",
    },
    R633KuFn {
        name: "sub_4A9110",
        ea: 0x004A_9110,
        size: 468,
        sha256: "54f92485399ce37e7f5a7c9fecf0e4f339dbcfdcf542547f9342a833f7313a1b",
        fnv64: 0x09F7_CB80_F69C_0CFC,
        semantic: "integer text edit key: state +92; idle Enter(13) with ptr+108 -> state=1, len+112=0, memset, flags|=0x20, return 2; editing: key<13 append via 4A8160(+116,5,key,+112,1); key==13 commit sscanf %d, range check byte+94/95/96 -> 4A90B0 and reject, else *ptr=value and call +124, clear 0x20; key==27 cancel; return 2",
        test: "r633ku_4a9110_int_edit",
    },
    R633KuFn {
        name: "sub_5852D4",
        ea: 0x0058_52D4,
        size: 471,
        sha256: "75ba179311b3e53279ed265853ebb0e21d399ac746f2e09c21e72cffc0539c4c",
        fnv64: 0xE1D3_9507_DC55_4B16,
        semantic: "16-bit stream buffer: a1[7]>=a1[6] -> -1; a1[4]=out; tag=*(int*)(a1+30): count=tag>>16, fast if a2<=tag>>17 copy 2*a2 words from +36 then shift remaining inline words (+34) ; else emit count words, room=cap-read, want=a2-count/2, take=min(want,room), *a1=take, +12=30*read/28+base, 587FB0; zero leftover when room==take else align to 28 words",
        test: "r633ku_5852d4_word_stream",
    },
    R633KuFn {
        name: "sub_47D700",
        ea: 0x0047_D700,
        size: 473,
        sha256: "6e699b58bd5ae42b8f346e33b8a680333db9cc5b3ecf3952c16ffb48e68dde1f",
        fnv64: 0xA12C_D824_C153_B00E,
        semantic: "network menu reset/setup: if 826512: 481FF0(this), 826512=0; 4FBAE0, 44F500; zero 826518/82651C/7C4D3C/7C4BF4/7C4BEC; Escape_1 hook +132=47D8E0; disable RaceNet unless 4F1720()&&517A40(), IPX/TCP unless 4F1720(), Modem unless 68C63C (51B4B0 probe); if 7C3C18 disable RaceNet_0/Modem_0/Serial; TCP_0/Modem_1/Serial_0 get hooks 47D010/47D140/47D0C0",
        test: "r633ku_47d700_net_menu",
    },
    R633KuFn {
        name: "sub_4F4130",
        ea: 0x004F_4130,
        size: 473,
        sha256: "cbed7fa3459cf77bc4dfd02b0e08da1995104e44b788c982e514e3956ec6bae3",
        fnv64: 0x246F_FE21_DE12_C986,
        semantic: "object transform refresh: byte[+4] gate -> 4F3BF0(obj); if dword[+312]==0 || (dword[+324]==0 && word[+320]!=0): row=64F1A4+84*idx; copy 9 floats: src 36/40/44 -> dst 164/168/172, src 12/16/20/24/28/32 -> dst 176..196; 3 dwords src 0/4/8 -> dst 200/204/208; dst 212=4F3C90(idx); +468=1; +472=+468&0x1F; return it",
        test: "r633ku_4f4130_object_refresh",
    },
    R633KuFn {
        name: "sub_576870",
        ea: 0x0057_6870,
        size: 477,
        sha256: "c441203ee2b412e557aac029e9902e26ec252d83f84ecf9cb957a1cfda450bec",
        fnv64: 0xD53E_D597_BB73_54BF,
        semantic: "network transaction send: body=max(a3,6,byte[a2+30]); hdr=byte[a2+31]?254:508, total=hdr+36; if a1==0 return total; buffer=545990('pktbuf',total,5C3998) when +20 null; fill header (word +14=5C79F4++, byte +12=owned, +8=word[a1+46], +6=hdr, +5=owned+...), fn ptr 557310, virtual *a2() and +24() polling, timeout a1[40]=1e9, fallback 5C5790=400, 56E120 unlink on timeout; return 1/0",
        test: "r633ku_576870_packet_send",
    },
    R633KuFn {
        name: "sub_48DD50",
        ea: 0x0048_DD50,
        size: 478,
        sha256: "9d1620ee176c8f1d4f3ea4d9de9018e13d63c953b8fe57117013c7b84f79bcc9",
        fnv64: 0x74B8_4690_5A72_0A3D,
        semantic: "race option latch: v4=byte[43C660(1)+504]&0x20; 7C3E28=728B18, 7C3E2C=728B14; enable/count-1 pairs from 728B1C/20/38/34 -> 7C3E30/80, 34/78, 44/84, 58/7C; 728B28 -> 4DDF90(7C3E70, 728B28-1, 1) else (7C3E74,0); v4 -> 7C3E50=728B30!=0 else 7C3E4C=728B2C!=0; row=68DB34+70*(word[a1+22]+word[a1+24]); if row[0]==6 && 47ED80(row[6],'pshud_cancel_0',v4) copy 728B3C over 7C3E28",
        test: "r633ku_48dd50_option_latch",
    },
    R633KuFn {
        name: "sub_586800",
        ea: 0x0058_6800,
        size: 480,
        sha256: "4e72c639f396c5b095c45f6128d0e51d1bd4fff5a6467eb8ce04bb9a4fa544ac",
        fnv64: 0xC1A1_3DA7_6236_0119,
        semantic: "second stream ring: flush a1[3408] via 5663E4(a1[3404],n,a3); loop a2>0: if word[3412]>=dword[3400] refill via 566348(a1[3404], &a1[3400], a2) -> a1[3396], null -> zero/reset; byte tag -> 588BF4 or header a1[4]=byte1, a1[8]=8, a1[0]=ptr+2; avail word[3414]==0 -> 588CE0, 432; copy min(total-used,want,avail) dwords from +1668+4*(432-avail); update 3412/3414/3408; return a1[3408]",
        test: "r633ku_586800_second_ring",
    },
    R633KuFn {
        name: "sub_584130",
        ea: 0x0058_4130,
        size: 488,
        sha256: "2e8ebc9f22ec46bb066274e2b312aea53fbff138740a26372d36c7f2708087fb",
        fnv64: 0x9343_9F00_8E69_E6E3,
        semantic: "8-byte pair ring: count=*(int*)(a1+46)>>16; a1[6]=a3; if count>=a2 copy a2 pairs (a1[13],a1[14]) -> out (+24) then shift remaining pairs; else emit count pairs, want=a2-count, take=min(cap[40]-read[36]-27,want) clamped, *a1=take, a1[20]=30*read/28+a1[28], 565A90; copy take pairs back from out; hook at +508=583F00 with saved +4/+8/+12/+16 -> +492..+504; tail call; return 1",
        test: "r633ku_584130_pair_ring",
    },
    R633KuFn {
        name: "sub_584E10",
        ea: 0x0058_4E10,
        size: 488,
        sha256: "95a2ec6f380b3a6d6a1666abe4805b6f7570969e2ddff948a88e0c99810b480c",
        fnv64: 0x3060_97F9_74BA_3272,
        semantic: "16-bit stream writer: if a1[16]==0 -> -1; a1[12]=a4; loop a2>0: pending word[a1+28]!=0 -> 5849C0(dword[a1+26]>>16, +30, &a1[12], n); else if used[24]+27>=cap[20]: block finish when cap>used: v=15*used/28; a1[0]=28; a1[8]=v+ptr; 587F00; advance +24+=28, out ptr -=2*(used+28-cap); 5C8F8C; consume 8-byte header block (word+6=w0, word+4=w1, +24=0, ptr+8); else take 28*((cap-used)/28) (round-up when short), a1[0]=chunk, a1[8]=15*used/28+ptr, 587F00, used+=chunk; tail: out+=2*left, while left<0 push word to queue+30+2*count, pending word++",
        test: "r633ku_584e10_word_writer",
    },
    R633KuFn {
        name: "sub_4A8EC0",
        ea: 0x004A_8EC0,
        size: 489,
        sha256: "14d68b0370a822659b2573cb193de9a1dbdebbb43197183e56fb59c5c022496f",
        fnv64: 0x5CEC_46F6_F066_28F0,
        semantic: "numeric text draw: copy 256-byte template 7416D0; color = a2?0xFFFFE440:0xFF34F9D5; x=word[a1+12], y=word[a1+14]; 49F4B0(0); if ptr[+88] draw background 49F990(ptr,x,0,y,0,color); if ptr[+108]: state word[92]==1 -> sprintf('%s',+116), 49FA40(str,x+width,0,y,0,-1,len[112],3,0xFF800000,1) else build '%d %s' from suffix ptr 100 (mode 97==1) / 104 (mode==2) or '%d', 49F990(str,x+width,0,y,0,color); return 0",
        test: "r633ku_4a8ec0_numeric_draw",
    },
    R633KuFn {
        name: "sub_4464C0",
        ea: 0x0044_64C0,
        size: 491,
        sha256: "44d48ff58d22c0e814d378bbe469a3be9fb06943ed736cff16cf691f046ba90d",
        fnv64: 0x9F59_2E2B_202B_5692,
        semantic: "color slot init/tick: on masked init byte_6711C0|=1 and 5B0500[0]= (7C4BF4==3?0xFFFF0000:0xFF9F9FFF); if a1!=0 set color again, 6711B8=6711BC=0, 6711B4=0, return 1; else write 675FF4[b8]=4E9740(b4, 5B0500[bc==0]), 675FF4[b8+1]=4E9740(...), 675FF4[b8+2]=5B0500[bc]; advance b8=(b8+1)%24; on wrap toggle bc when (b4+1)%8==0, b4=(b4+1)%8; return bc|b8|b4",
        test: "r633ku_4464c0_color_ring",
    },
    R633KuFn {
        name: "sub_476930",
        ea: 0x0047_6930,
        size: 492,
        sha256: "fb37ec3729f534154483f1f67079f8e9db44ed0c72fe7e23df11c38606f94765",
        fnv64: 0x36FB_7E00_8183_DAEF,
        semantic: "opponent list filter: memset(a2,1); for count=68AB0C: 68BC74[i]=0xFF1A7C6B; mask 4: 4510C0(7C4B80,68BE08[i])==0 -> 68BBA8[i]=0 and color=0xFF908080; mask 8: !=0 -> same; mask 0x20: 451060(...)!=0 -> same; mask 0x10: 451060(...)==0 -> same; returns count",
        test: "r633ku_476930_list_filter",
    },
    R633KuFn {
        name: "sub_4E59A0",
        ea: 0x004E_59A0,
        size: 492,
        sha256: "9575350a3e37aab952a62175f3e9a6857e241c1d447b205b70251131a0b58b42",
        fnv64: 0x806A_4C23_8699_238B,
        semantic: "list panel init: zero +150..+160, +172=0, byte+158=1; defaults if zero: word142=10, word144=1, word146=280, word148=16*word142+8; per-column cell byte[132+i]=(word146)/(word144) when first zero; if ptr[+24]: copy string + append '_sb' (59A02E), 492550()+47EE80() -> ptr[+180], backref dword[child+172]=this; else ptr[+180]=0; return a1",
        test: "r633ku_4e59a0_panel_init",
    },
    R633KuFn {
        name: "sub_4A9C90",
        ea: 0x004A_9C90,
        size: 502,
        sha256: "55cdf1232aa39f34444ca44c82403c8e5b039fa5b60c548f457e7e502f67a262",
        fnv64: 0xAB43_0ED8_51D8_D818,
        semantic: "float text edit key: state+92==0: Enter(13) with ptr+116 -> state=1, len+120=0, memset, flags|=0x20, return 2; state==1: key<13 append 4A8160(+128,15,key,+120,0); key==13 commit sscanf %f, scaled=(int)(v*65536.0), range byte+94/96/100 -> 4A9C20 and reject, else *ptr[116]=scaled, callback +144, clear 0x20; key==27 cancel; return 2",
        test: "r633ku_4a9c90_float_edit",
    },
    R633KuFn {
        name: "sub_4A7860",
        ea: 0x004A_7860,
        size: 503,
        sha256: "a31540e9c508421acc46df57bc00c156440de6758acac063a02bea27a5d553e3",
        fnv64: 0x6D73_C5C8_5915_6FD2,
        semantic: "list navigation key: ptr[116]==0 -> 0; word[122]==0: Enter(13) or 0x4D00 -> 4A7700, 42E0F0(37,127), return 2; word[122]!=0: 0xD -> if 4EC990(): 4A7780, accept path 4730C0(**ptr)==index[104] -> 47A500(492550() item, sub[90]>>16); 27 -> 4A7740; 0x4800 -> index=clamp(index-1,0,count-1), 4A76A0; 0x4B00 -> same as 0xD path; 0x5000 -> index+1 clamp, 4A76A0; 42E0F0(37,127) all handled; return 2 else 0",
        test: "r633ku_4a7860_list_nav",
    },
    R633KuFn {
        name: "sub_47E9E0",
        ea: 0x0047_E9E0,
        size: 507,
        sha256: "0744c807c5809cbf4b5d61e85817ffc2fe29c9b3734f0f6534e0661c8449bf6e",
        fnv64: 0xEFBD_831C_F6AE_C981,
        semantic: "pause/photo menu: 7C3CC4==0 -> 0; 68C838!=0 -> Pause_2 byte|=1, Creditmode|=0x81, return 0; else clear bit0 (0xFE) / 0x7E; if 7C3CC0==0 || 54CE50()!=0 || 68C820<10: limit=54CE50()?10:60; if ++68C820>limit: 68C820=0; 68C830->0 and 68C834++ else 68C834=0; save 729290, sprintf('%s' + 'PhotosQfs_0' path), 47E430() picks (&5B38DC)[3*v], 54CFA0; 68C824 low=535060(), high=(5474D8()&1)+1; 68C828=(5474D8()&1)+1; restore 729290; return 0 else result",
        test: "r633ku_47e9e0_pause_photo",
    },
];

pub const R633KU_TOTAL_BYTES: u32 = 11411;

pub struct R633KuObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R633KU_OBS: &[R633KuObs] = &[
    R633KuObs {
        label: "5865F0.fnptr",
        ea: 0x005C_8F8C,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4C1570.obj",
        ea: 0x0074_1CC8,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4C1570.limit",
        ea: 0x007C_4BE4,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4C1570.mode",
        ea: 0x0082_90B0,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4C1570.cd0",
        ea: 0x0074_1CD0,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4C1570.ccc",
        ea: 0x0074_1CCC,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4C1570.cc0",
        ea: 0x0074_1CC0,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4C1570.d60",
        ea: 0x0074_1D60,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4C1570.g470c",
        ea: 0x007C_470C,
        vals: [0x64; 7],
    },
    R633KuObs {
        label: "4C1570.g4710",
        ea: 0x007C_4710,
        vals: [0x32; 7],
    },
    R633KuObs {
        label: "4C1570.g4714",
        ea: 0x007C_4714,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4C1570.g4718",
        ea: 0x007C_4718,
        vals: [0x64; 7],
    },
    R633KuObs {
        label: "466530.cdc",
        ea: 0x007C_4CDC,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "466530.cnt",
        ea: 0x0068_2520,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "466530.c0",
        ea: 0x0068_24C0,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "466530.c4",
        ea: 0x0068_24C4,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "466530.c8",
        ea: 0x0068_24C8,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "466530.cc",
        ea: 0x0068_24CC,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "558190.a8",
        ea: 0x009E_D3A8,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "558190.a4",
        ea: 0x009E_D3A4,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "558190.402",
        ea: 0x009E_D402,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "442480.b40",
        ea: 0x007C_4B40,
        vals: [0xA; 7],
    },
    R633KuObs {
        label: "442480.b4c",
        ea: 0x007C_4B4C,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "442480.bec",
        ea: 0x007C_4BEC,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "5342A0.h94",
        ea: 0x0068_0F94,
        vals: [0x3F800000; 7],
    },
    R633KuObs {
        label: "5342A0.h80",
        ea: 0x0068_0F80,
        vals: [0x42F00000, 0x42F00000, 0x0, 0x42F00000, 0x42F00000, 0x0, 0x0],
    },
    R633KuObs {
        label: "5342A0.h84",
        ea: 0x0068_0F84,
        vals: [0x44FF0000, 0x44FF0000, 0x45070000, 0x44FF0000, 0x44FF0000, 0x43F00000, 0x45070000],
    },
    R633KuObs {
        label: "5342A0.h78",
        ea: 0x0068_0F78,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "5342A0.h7c",
        ea: 0x0068_0F7C,
        vals: [0x45700000, 0x45700000, 0x45700000, 0x45700000, 0x45700000, 0x44200000, 0x45700000],
    },
    R633KuObs {
        label: "54EAD0.320",
        ea: 0x005C_4320,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "54EAD0.324",
        ea: 0x005C_4324,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "54EAD0.ab8",
        ea: 0x009E_DAB8,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "54EAD0.abc",
        ea: 0x009E_DABC,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "54EAD0.64c",
        ea: 0x009E_D64C,
        vals: [0x1; 7],
    },
    R633KuObs {
        label: "54EAD0.ab1",
        ea: 0x009E_DAB1,
        vals: [0x1; 7],
    },
    R633KuObs {
        label: "47D700.512",
        ea: 0x0082_6512,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47D700.518",
        ea: 0x0082_6518,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47D700.51c",
        ea: 0x0082_651C,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47D700.d3c",
        ea: 0x007C_4D3C,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47D700.bf4",
        ea: 0x007C_4BF4,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47D700.bec",
        ea: 0x007C_4BEC,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47D700.c63c",
        ea: 0x0068_C63C,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47D700.c18",
        ea: 0x007C_3C18,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4F4130.tbl",
        ea: 0x0064_F1A4,
        vals: [0x5C3702C, 0x32A702C, 0x335702C, 0x32C702C, 0x32A702C, 0x0, 0x322702C],
    },
    R633KuObs {
        label: "576870.79f4",
        ea: 0x005C_79F4,
        vals: [0x1; 7],
    },
    R633KuObs {
        label: "576870.5790",
        ea: 0x005C_5790,
        vals: [0x190; 7],
    },
    R633KuObs {
        label: "576870.3998",
        ea: 0x005C_3998,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "576870.374",
        ea: 0x009E_C374,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "576870.358",
        ea: 0x009E_C358,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "48DD50.b18",
        ea: 0x0072_8B18,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "48DD50.b14",
        ea: 0x0072_8B14,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "48DD50.b1c",
        ea: 0x0072_8B1C,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "48DD50.b20",
        ea: 0x0072_8B20,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "48DD50.b38",
        ea: 0x0072_8B38,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "48DD50.b28",
        ea: 0x0072_8B28,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "48DD50.b30",
        ea: 0x0072_8B30,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "48DD50.b2c",
        ea: 0x0072_8B2C,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "48DD50.b34",
        ea: 0x0072_8B34,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "48DD50.e38",
        ea: 0x007C_3E38,
        vals: [0x1; 7],
    },
    R633KuObs {
        label: "48DD50.e3c",
        ea: 0x007C_3E3C,
        vals: [0x1; 7],
    },
    R633KuObs {
        label: "48DD50.e70",
        ea: 0x007C_3E70,
        vals: [0x3F800000; 7],
    },
    R633KuObs {
        label: "48DD50.db34",
        ea: 0x0068_DB34,
        vals: [0x4, 0x4, 0x4, 0x4, 0x4, 0x6, 0x4],
    },
    R633KuObs {
        label: "4A8EC0.buf0",
        ea: 0x0074_16D0,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4A8EC0.buf4",
        ea: 0x0074_16D4,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4464C0.c0",
        ea: 0x0067_11C0,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4464C0.b4",
        ea: 0x0067_11B4,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4464C0.b8",
        ea: 0x0067_11B8,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4464C0.bc",
        ea: 0x0067_11BC,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4464C0.col0",
        ea: 0x005B_0500,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "4464C0.col1",
        ea: 0x005B_0504,
        vals: [0xFF2F2F7F; 7],
    },
    R633KuObs {
        label: "4464C0.ff4",
        ea: 0x0067_5FF4,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "476930.cnt",
        ea: 0x0068_AB0C,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "476930.idx0",
        ea: 0x0068_BC74,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "476930.ba8",
        ea: 0x0068_BBA8,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "476930.e08",
        ea: 0x0068_BE08,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "476930.b80",
        ea: 0x007C_4B80,
        vals: [0x1; 7],
    },
    R633KuObs {
        label: "4E59A0.sfx0",
        ea: 0x0059_A02E,
        vals: [0x62735F; 7],
    },
    R633KuObs {
        label: "4E59A02.sfx4",
        ea: 0x0059_A032,
        vals: [0x16C16C16; 7],
    },
    R633KuObs {
        label: "4A9C90.scale",
        ea: 0x0059_8133,
        vals: [0x47800000; 7],
    },
    R633KuObs {
        label: "47E9E0.cc4",
        ea: 0x007C_3CC4,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47E9E0.c838",
        ea: 0x0068_C838,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47E9E0.cc0",
        ea: 0x007C_3CC0,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47E9E0.c820",
        ea: 0x0068_C820,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47E9E0.c830",
        ea: 0x0068_C830,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47E9E0.c834",
        ea: 0x0068_C834,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47E9E0.c824",
        ea: 0x0068_C824,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47E9E0.c828",
        ea: 0x0068_C828,
        vals: [0x0; 7],
    },
    R633KuObs {
        label: "47E9E0.290",
        ea: 0x0072_9290,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x321D740, 0x0],
    },
    R633KuObs {
        label: "47E9E0.38dc",
        ea: 0x005B_38DC,
        vals: [0x594B06; 7],
    },
];

pub fn r633ku_obs(label: &str) -> [u32; 7] {
    for o in R633KU_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}
// ---------------------------------------------------------------------------
// 5865F0 -- streaming ring consume (432-dword ring at a1+417)
// ---------------------------------------------------------------------------
pub const R633KU_5865F0_STATE: u32 = 849;
pub const R633KU_5865F0_TOTAL: u32 = 850;
pub const R633KU_5865F0_USED: u32 = 851;
pub const R633KU_5865F0_AVAIL: u32 = 852;
pub const R633KU_5865F0_RING_BASE_DWORD: u32 = 417;
pub const R633KU_5865F0_RING_DWORDS: u32 = 432;
pub const R633KU_5865F0_HDR_TAG: u32 = 0;
pub const R633KU_5865F0_HDR_LEN: u32 = 1;
pub const R633KU_5865F0_HDR_STEP: u32 = 8;
pub const R633KU_5865F0_RET_EMPTY: i32 = -1;
pub const R633KU_5865F0_RET_OK: i32 = 1;
pub const R633KU_5865F0_FN_PTR: u32 = 0x005C_8F8C;

pub fn r633ku_5865f0_take(total: u32, used: u32, avail: u32, need: u32) -> u32 {
    total.saturating_sub(used).min(need).min(avail)
}
pub fn r633ku_5865f0_src(avail: u32) -> u32 {
    R633KU_5865F0_RING_DWORDS - avail
}
pub fn r633ku_5865f0_header_span(tag: u8) -> u32 {
    if tag == 0 {
        R633KU_5865F0_HDR_LEN + 1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 4C1570 -- per-frame state tick
// ---------------------------------------------------------------------------
pub const R633KU_4C1570_OBJ: u32 = 0x0074_1CC8;
pub const R633KU_4C1570_F_LIMIT: u32 = 0x007C_4BE4;
pub const R633KU_4C1570_F_MODE: u32 = 0x0082_90B0;
pub const R633KU_4C1570_F_CD0: u32 = 0x0074_1CD0;
pub const R633KU_4C1570_F_CCC: u32 = 0x0074_1CCC;
pub const R633KU_4C1570_F_CC0: u32 = 0x0074_1CC0;
pub const R633KU_4C1570_F_D60: u32 = 0x0074_1D60;
pub const R633KU_4C1570_F_470C: u32 = 0x007C_470C;
pub const R633KU_4C1570_F_4710: u32 = 0x007C_4710;
pub const R633KU_4C1570_F_4714: u32 = 0x007C_4714;
pub const R633KU_4C1570_F_4718: u32 = 0x007C_4718;
pub const R633KU_4C1570_OBJ_SIGN: u32 = 220;
pub const R633KU_4C1570_OBJ_WORD: u32 = 420;
pub const R633KU_4C1570_OBJ_MASK: u32 = 412;
pub const R633KU_4C1570_MASK_ABS: u32 = 0x7FFF_FFFF;
pub const R633KU_4C1570_MODE_SKIP: u32 = 2;
pub const R633KU_4C1570_RELOAD: u32 = 2;
pub const R633KU_4C1570_SOUND_ARG: u32 = 10000;

pub fn r633ku_4c1570_runs(limit: u32, mode: u32) -> bool {
    limit <= 1 || mode == R633KU_4C1570_MODE_SKIP
}
pub fn r633ku_4c1570_damage_nonzero(v: u32) -> bool {
    v & R633KU_4C1570_MASK_ABS != 0
}
pub fn r633ku_4c1570_tick(counter: u32) -> (u32, bool) {
    if counter == 0 {
        (0, false)
    } else {
        (counter - 1, counter == 1)
    }
}

// ---------------------------------------------------------------------------
// 466530 -- race time summary
// ---------------------------------------------------------------------------
pub const R633KU_466530_F_FMT: u32 = 0x0068_24D0;
pub const R633KU_466530_F_C0: u32 = 0x0068_24C0;
pub const R633KU_466530_F_C4: u32 = 0x0068_24C4;
pub const R633KU_466530_F_C8: u32 = 0x0068_24C8;
pub const R633KU_466530_F_CC: u32 = 0x0068_24CC;
pub const R633KU_466530_F_PLAYERS: u32 = 0x0068_2520;
pub const R633KU_466530_F_ARG: u32 = 0x007C_4CDC;
pub const R633KU_466530_CONTINUE_FN: u32 = 0x0046_6410;
pub const R633KU_466530_RETURN: i32 = 2;
pub const R633KU_466530_FIRST_INDEX: u32 = 1;

pub fn r633ku_466530_need_summary(sum: f32) -> bool {
    sum <= 0.0
}
pub fn r633ku_466530_extra_rounds(players: u32, listed: u32) -> u32 {
    let mut n = 0;
    let mut i = R633KU_466530_FIRST_INDEX;
    while i <= players + 1 {
        if listed < i {
            n += 1;
        }
        i += 1;
    }
    n
}
pub fn r633ku_466530_record_beaten(record: f64, total: f64) -> bool {
    record < total
}

// ---------------------------------------------------------------------------
// 558190 -- network select loop
// ---------------------------------------------------------------------------
pub const R633KU_558190_FAMILY: u16 = 6;
pub const R633KU_558190_PORT: u16 = 0x0452;
pub const R633KU_558190_RECV_BYTES: u32 = 512;
pub const R633KU_558190_FIRST_EXTRA_MS: u32 = 4;
pub const R633KU_558190_PERIOD_MS: u32 = 60000;
pub const R633KU_558190_PROBE_WORD: u16 = 4096;
pub const R633KU_558190_F_ACTIVE: u32 = 0x009E_D3A8;
pub const R633KU_558190_F_DONE: u32 = 0x009E_D3A4;
pub const R633KU_558190_F_PROBE: u32 = 0x009E_D402;
pub const R633KU_558190_CRIT: u32 = 0x005C_3A24;
pub const R633KU_558190_CLOCK_FN: u32 = 0x0055_6150;

pub fn r633ku_558190_packet_ok(n: i32, accepted: bool) -> bool {
    n == 4 && accepted
}
pub fn r633ku_558190_heartbeat_due(now_ms: u32, deadline_ms: u32) -> bool {
    deadline_ms < now_ms
}
pub fn r633ku_558190_next_deadline(now_ms: u32) -> u32 {
    now_ms.wrapping_add(R633KU_558190_PERIOD_MS)
}

// ---------------------------------------------------------------------------
// 442480 -- menu item enable flags
// ---------------------------------------------------------------------------
pub const R633KU_442480_F_B830: u32 = 0x0072_B830;
pub const R633KU_442480_F_B40: u32 = 0x007C_4B40;
pub const R633KU_442480_F_B4C: u32 = 0x007C_4B4C;
pub const R633KU_442480_F_BEC: u32 = 0x007C_4BEC;
pub const R633KU_442480_ITEM_FLAG: u32 = 8;
pub const R633KU_442480_BIT0: u8 = 1;
pub const R633KU_442480_SELECT_CLEAR: u8 = 0x7E;
pub const R633KU_442480_SELECT_SET: u8 = 0x81;
pub const R633KU_442480_CLEAR_BIT0: u8 = 0xFE;
pub const R633KU_442480_TO_ITEM: u32 = 0x0047_EE80;

pub fn r633ku_442480_select(old: u8, active: bool) -> u8 {
    let m = old & R633KU_442480_SELECT_CLEAR;
    if active {
        m | R633KU_442480_SELECT_SET
    } else {
        m
    }
}
pub fn r633ku_442480_toggle(old: u8, enabled: bool) -> u8 {
    if enabled {
        old | R633KU_442480_BIT0
    } else {
        old & !R633KU_442480_BIT0
    }
}
pub fn r633ku_442480_showcase(old: u8, hide: bool) -> u8 {
    let m = old | R633KU_442480_BIT0;
    if hide {
        m & R633KU_442480_CLEAR_BIT0
    } else {
        m
    }
}

// ---------------------------------------------------------------------------
// 5835D4 -- float ring append/consume (28-byte blocks)
// ---------------------------------------------------------------------------
pub const R633KU_5835D4_COUNT: u32 = 40;
pub const R633KU_5835D4_DATA: u32 = 44;
pub const R633KU_5835D4_DST: u32 = 16;
pub const R633KU_5835D4_READ: u32 = 28;
pub const R633KU_5835D4_CAP: u32 = 32;
pub const R633KU_5835D4_BLOCK: u32 = 28;
pub const R633KU_5835D4_GUARD: u32 = 27;
pub const R633KU_5835D4_SCALE_NUM: u32 = 15;
pub const R633KU_5835D4_SCALE_DEN: u32 = 28;
pub const R633KU_5835D4_HOOK: u32 = 272;
pub const R633KU_5835D4_SAVED_A: u32 = 264;
pub const R633KU_5835D4_TAIL_FN: u32 = 0x0058_340C;

pub fn r633ku_5835d4_room(cap: u32, read: u32) -> u32 {
    cap.saturating_sub(read).saturating_sub(R633KU_5835D4_GUARD)
}
pub fn r633ku_5835d4_mapped(read: u32) -> u32 {
    R633KU_5835D4_SCALE_NUM * read / R633KU_5835D4_SCALE_DEN
}
pub fn r633ku_5835d4_take(room: u32, want: u32) -> u32 {
    room.min(want)
}

// ---------------------------------------------------------------------------
// 5342A0 -- viewport flag pass (3 indices per entry)
// ---------------------------------------------------------------------------
pub const R633KU_5342A0_VERTEX_STRIDE: u32 = 32;
pub const R633KU_5342A0_FLAG_OFF: u32 = 20;
pub const R633KU_5342A0_X_OFF: u32 = 0;
pub const R633KU_5342A0_Y_OFF: u32 = 4;
pub const R633KU_5342A0_Z_OFF: u32 = 12;
pub const R633KU_5342A0_INDICES: usize = 3;
pub const R633KU_5342A0_OUT_Z: u8 = 16;
pub const R633KU_5342A0_OUT_Y_LO: u8 = 8;
pub const R633KU_5342A0_OUT_Y_HI: u8 = 4;
pub const R633KU_5342A0_OUT_X_LO: u8 = 1;
pub const R633KU_5342A0_OUT_X_HI: u8 = 2;
pub const R633KU_5342A0_B_XMIN: u32 = 0x0068_0F78;
pub const R633KU_5342A0_B_XMAX: u32 = 0x0068_0F7C;
pub const R633KU_5342A0_B_YMIN: u32 = 0x0068_0F80;
pub const R633KU_5342A0_B_YMAX: u32 = 0x0068_0F84;
pub const R633KU_5342A0_B_ZMAX: u32 = 0x0068_0F94;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R633Ku5342Bounds {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
    pub z_max: i32,
}

/// Raw dwords as read from `pairfinal` (x_max=3840.0f, y_min=120.0f,
/// y_max=2040.0f, z_max=1.0f; h80/h84/h7c differ in gstatecheck2/dialog).
pub const R633KU_5342_BOUNDS_PAIRFINAL: R633Ku5342Bounds = R633Ku5342Bounds {
    x_min: 0,
    x_max: 0x4570_0000,
    y_min: 0x42F0_0000,
    y_max: 0x44FF_0000,
    z_max: 0x3F80_0000,
};

pub fn r633ku_5342a0_flags(x: i32, y: i32, z: i32, b: &R633Ku5342Bounds) -> u8 {
    if z < 0 || z >= b.z_max {
        return R633KU_5342A0_OUT_Z;
    }
    let mut f = 0u8;
    if y < 0 || y < b.y_min {
        f = R633KU_5342A0_OUT_Y_LO;
    } else if y > b.y_max {
        f = R633KU_5342A0_OUT_Y_HI;
    }
    if x < 0 || x < b.x_min {
        f |= R633KU_5342A0_OUT_X_LO;
    } else if x > b.x_max {
        f |= R633KU_5342A0_OUT_X_HI;
    }
    f
}

// ---------------------------------------------------------------------------
// 54EAD0 -- Win32 message loop
// ---------------------------------------------------------------------------
pub const R633KU_54EAD0_F_320: u32 = 0x005C_4320;
pub const R633KU_54EAD0_F_324: u32 = 0x005C_4324;
pub const R633KU_54EAD0_F_AB8: u32 = 0x009E_DAB8;
pub const R633KU_54EAD0_F_ABC: u32 = 0x009E_DABC;
pub const R633KU_54EAD0_F_64C: u32 = 0x009E_D64C;
pub const R633KU_54EAD0_F_AB1: u32 = 0x009E_DAB1;
pub const R633KU_54EAD0_F_650: u32 = 0x009E_D650;
pub const R633KU_54EAD0_F_660: u32 = 0x009E_D660;
pub const R633KU_54EAD0_F_IDLE: u32 = 0x009E_94D4;
pub const R633KU_54EAD0_F_CRIT: u32 = 0x005C_4350;
pub const R633KU_54EAD0_F_QUIT: u32 = 0x005C_435C;
pub const R633KU_54EAD0_PUMP_FN: u32 = 0x0054_DCC0;
pub const R633KU_54EAD0_PUMP_ARG: u32 = 1;
pub const R633KU_54EAD0_PUMP_DEPTH: u32 = 10;

pub fn r633ku_54ead0_should_translate(idle: u32, hook_nonzero: bool) -> bool {
    idle == 0 && !hook_nonzero
}
pub fn r633ku_54ead0_hide_cursor(flag: u32, active: u32, other: u32) -> bool {
    flag != 0 && active != 0 && other == 0
}

// ---------------------------------------------------------------------------
// 4A9110 -- integer text-edit key handler
// ---------------------------------------------------------------------------
pub const R633KU_4A9110_STATE: u32 = 92;
pub const R633KU_4A9110_STATE_IDLE: u16 = 0;
pub const R633KU_4A9110_STATE_EDIT: u16 = 1;
pub const R633KU_4A9110_FLAGS: u32 = 8;
pub const R633KU_4A9110_FLAG_EDIT: u8 = 0x20;
pub const R633KU_4A9110_RANGE_FLAG: u32 = 94;
pub const R633KU_4A9110_MIN: u32 = 95;
pub const R633KU_4A9110_MAX: u32 = 96;
pub const R633KU_4A9110_PTR: u32 = 108;
pub const R633KU_4A9110_LEN: u32 = 112;
pub const R633KU_4A9110_TEXT: u32 = 116;
pub const R633KU_4A9110_CALLBACK: u32 = 124;
pub const R633KU_4A9110_KEY_ENTER: u16 = 13;
pub const R633KU_4A9110_KEY_ESC: u16 = 27;
pub const R633KU_4A9110_MAX_DIGITS: u32 = 5;
pub const R633KU_4A9110_RET_CONSUMED: i32 = 2;
pub const R633KU_4A9110_RET_IGNORED: i32 = 0;
pub const R633KU_4A9110_APPEND_FN: u32 = 0x004A_8160;
pub const R633KU_4A9110_RANGE_FN: u32 = 0x004A_90B0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R633KuKeyAct {
    Ignore,
    Start,
    Append,
    Commit,
    Cancel,
}

pub fn r633ku_4a9110_in_range(v: u8, lo: u8, hi: u8) -> bool {
    (lo..=hi).contains(&v)
}
pub fn r633ku_4a9110_key_act(state: u16, key: u16, has_ptr: bool) -> R633KuKeyAct {
    if state == R633KU_4A9110_STATE_IDLE {
        if key == R633KU_4A9110_KEY_ENTER && has_ptr {
            R633KuKeyAct::Start
        } else {
            R633KuKeyAct::Ignore
        }
    } else if state == R633KU_4A9110_STATE_EDIT {
        if key < R633KU_4A9110_KEY_ENTER {
            R633KuKeyAct::Append
        } else if key == R633KU_4A9110_KEY_ENTER {
            R633KuKeyAct::Commit
        } else if key == R633KU_4A9110_KEY_ESC {
            R633KuKeyAct::Cancel
        } else {
            R633KuKeyAct::Append
        }
    } else {
        R633KuKeyAct::Ignore
    }
}

// ---------------------------------------------------------------------------
// 5852D4 -- 16-bit word stream buffer (28-word blocks, 30/28 position map)
// ---------------------------------------------------------------------------
pub const R633KU_5852D4_TAG: u32 = 30;
pub const R633KU_5852D4_BLOCK: u32 = 28;
pub const R633KU_5852D4_POS_NUM: u32 = 30;
pub const R633KU_5852D4_POS_DEN: u32 = 28;
pub const R633KU_5852D4_WORD_BYTES: u32 = 2;
pub const R633KU_5852D4_DATA_WORD: u32 = 36;
pub const R633KU_5852D4_PENDING_WORD: u32 = 32;
pub const R633KU_5852D4_TAIL_WORD: u32 = 34;
pub const R633KU_5852D4_OUT: u32 = 16;
pub const R633KU_5852D4_READ: u32 = 28;
pub const R633KU_5852D4_CAP: u32 = 24;
pub const R633KU_5852D4_BASE: u32 = 20;
pub const R633KU_5852D4_STATE3: u32 = 12;
pub const R633KU_5852D4_FRAME_FN: u32 = 0x0058_7FB0;

pub fn r633ku_5852d4_count(tag: u32) -> u32 {
    tag >> 16
}
pub fn r633ku_5852d4_fast_limit(tag: u32) -> u32 {
    tag >> 17
}
pub fn r633ku_5852d4_room(cap: u32, read: u32) -> u32 {
    cap.saturating_sub(read)
}
pub fn r633ku_5852d4_pos(read: u32, base: u32) -> u32 {
    R633KU_5852D4_POS_NUM * read / R633KU_5852D4_POS_DEN + base
}
pub fn r633ku_5852d4_take(want: u32, room: u32) -> u32 {
    want.min(room)
}

// ---------------------------------------------------------------------------
// 47D700 -- network menu reset/setup
// ---------------------------------------------------------------------------
pub const R633KU_47D700_F_512: u32 = 0x0082_6512;
pub const R633KU_47D700_F_518: u32 = 0x0082_6518;
pub const R633KU_47D700_F_51C: u32 = 0x0082_651C;
pub const R633KU_47D700_F_D3C: u32 = 0x007C_4D3C;
pub const R633KU_47D700_F_BF4: u32 = 0x007C_4BF4;
pub const R633KU_47D700_F_BEC: u32 = 0x007C_4BEC;
pub const R633KU_47D700_F_C63C: u32 = 0x0068_C63C;
pub const R633KU_47D700_F_C18: u32 = 0x007C_3C18;
pub const R633KU_47D700_ITEM_FLAG: u32 = 8;
pub const R633KU_47D700_HOOK: u32 = 132;
pub const R633KU_47D700_DISABLED: u8 = 1;
pub const R633KU_47D700_HOOK_ESCAPE: u32 = 0x0047_D8E0;
pub const R633KU_47D700_HOOK_TCP: u32 = 0x0047_D010;
pub const R633KU_47D700_HOOK_MODEM: u32 = 0x0047_D140;
pub const R633KU_47D700_HOOK_SERIAL: u32 = 0x0047_D0C0;

pub fn r633ku_47d700_net_enabled(host: u32, other: u32) -> bool {
    host != 0 && other != 0
}
pub fn r633ku_47d700_flag_after(old: u8, disable: bool) -> u8 {
    if disable {
        old | R633KU_47D700_DISABLED
    } else {
        old & !R633KU_47D700_DISABLED
    }
}

// ---------------------------------------------------------------------------
// 4F4130 -- object transform refresh from the 84-byte table
// ---------------------------------------------------------------------------
pub const R633KU_4F4130_TABLE_PTR: u32 = 0x0064_F1A4;
pub const R633KU_4F4130_ROW_STRIDE: u32 = 84;
pub const R633KU_4F4130_SUB: u32 = 248;
pub const R633KU_4F4130_SRC_A: u32 = 36;
pub const R633KU_4F4130_DST_A: u32 = 164;
pub const R633KU_4F4130_SRC_B: u32 = 12;
pub const R633KU_4F4130_DST_B: u32 = 176;
pub const R633KU_4F4130_SRC_D: u32 = 0;
pub const R633KU_4F4130_DST_D: u32 = 200;
pub const R633KU_4F4130_CALLBACK: u32 = 0x004F_3C90;
pub const R633KU_4F4130_GATE_A: u32 = 312;
pub const R633KU_4F4130_GATE_B: u32 = 324;
pub const R633KU_4F4130_GATE_WORD: u32 = 320;
pub const R633KU_4F4130_FLAG_SET: u32 = 468;
pub const R633KU_4F4130_FLAG_MASK: u32 = 0x1F;
pub const R633KU_4F4130_FLAG_COPY: u32 = 472;
pub const R633KU_4F4130_ENABLE_BYTE: u32 = 4;

pub fn r633ku_4f4130_row(idx: u32) -> u32 {
    R633KU_4F4130_ROW_STRIDE * idx
}
pub fn r633ku_4f4130_copy_enabled(a: u32, b: u32, w: u16) -> bool {
    a == 0 || (b == 0 && w != 0)
}
pub fn r633ku_4f4130_rounded_flag() -> u32 {
    1 & R633KU_4F4130_FLAG_MASK
}

// ---------------------------------------------------------------------------
// 576870 -- network transaction send
// ---------------------------------------------------------------------------
pub const R633KU_576870_MIN_BODY: u32 = 6;
pub const R633KU_576870_SHORT_HDR: u32 = 254;
pub const R633KU_576870_LONG_HDR: u32 = 508;
pub const R633KU_576870_HDR_EXTRA: u32 = 36;
pub const R633KU_576870_TIMEOUT: u32 = 1_000_000_000;
pub const R633KU_576870_FALLBACK_MS: u32 = 0x190;
pub const R633KU_576870_F_ID: u32 = 0x005C_79F4;
pub const R633KU_576870_F_FALLBACK: u32 = 0x005C_5790;
pub const R633KU_576870_F_POOL: u32 = 0x005C_3998;
pub const R633KU_576870_F_LIST_A: u32 = 0x009E_C374;
pub const R633KU_576870_F_LIST_B: u32 = 0x009E_C358;
pub const R633KU_576870_PKT_FN: u32 = 0x0055_7310;
pub const R633KU_576870_NEW_FN: u32 = 0x0054_5990;
pub const R633KU_576870_UNLINK_FN: u32 = 0x0056_E120;
pub const R633KU_576870_FRAME_FN: u32 = 0x0056_DF30;

pub fn r633ku_576870_buf_bytes(flag31: u8) -> u32 {
    if flag31 == 0 {
        R633KU_576870_LONG_HDR + R633KU_576870_HDR_EXTRA
    } else {
        R633KU_576870_SHORT_HDR + R633KU_576870_HDR_EXTRA
    }
}
pub fn r633ku_576870_count(a3: u32, b30: u8) -> u32 {
    a3.max(R633KU_576870_MIN_BODY).max(b30 as u32)
}

// ---------------------------------------------------------------------------
// 48DD50 -- race option latch
// ---------------------------------------------------------------------------
pub const R633KU_48DD50_F_B18: u32 = 0x0072_8B18;
pub const R633KU_48DD50_F_B14: u32 = 0x0072_8B14;
pub const R633KU_48DD50_F_B1C: u32 = 0x0072_8B1C;
pub const R633KU_48DD50_F_B20: u32 = 0x0072_8B20;
pub const R633KU_48DD50_F_B38: u32 = 0x0072_8B38;
pub const R633KU_48DD50_F_B28: u32 = 0x0072_8B28;
pub const R633KU_48DD50_F_B30: u32 = 0x0072_8B30;
pub const R633KU_48DD50_F_B2C: u32 = 0x0072_8B2C;
pub const R633KU_48DD50_F_B34: u32 = 0x0072_8B34;
pub const R633KU_48DD50_F_E38: u32 = 0x007C_3E38;
pub const R633KU_48DD50_F_E3C: u32 = 0x007C_3E3C;
pub const R633KU_48DD50_F_E70: u32 = 0x007C_3E70;
pub const R633KU_48DD50_F_ROW: u32 = 0x0068_DB34;
pub const R633KU_48DD50_ENTRY_DWORDS: u32 = 70;
pub const R633KU_48DD50_ENTRY_KIND: i32 = 6;
pub const R633KU_48DD50_ROW_LO: u32 = 22;
pub const R633KU_48DD50_ROW_HI: u32 = 24;
pub const R633KU_48DD50_ITEM_MASK_OFF: u32 = 504;
pub const R633KU_48DD50_ITEM_MASK: u8 = 0x20;

pub fn r633ku_48dd50_pair(src: u32) -> (u32, u32) {
    if src != 0 {
        (1, src - 1)
    } else {
        (0, 0)
    }
}
pub fn r633ku_48dd50_flag(v4: bool, b30: u32, b2c: u32) -> (u32, u32) {
    if v4 {
        ((b30 != 0) as u32, 0)
    } else {
        (0, (b2c != 0) as u32)
    }
}
pub fn r633ku_48dd50_row(lo: u32, hi: u32) -> u32 {
    R633KU_48DD50_ENTRY_DWORDS * (lo + hi)
}

// ---------------------------------------------------------------------------
// 586800 -- second stream ring (432 dwords at a1+1668)
// ---------------------------------------------------------------------------
pub const R633KU_586800_RING_DWORDS: u32 = 432;
pub const R633KU_586800_RING_BASE: u32 = 1668;
pub const R633KU_586800_TOTAL: u32 = 3400;
pub const R633KU_586800_TAKEN: u32 = 3408;
pub const R633KU_586800_USED: u32 = 3412;
pub const R633KU_586800_AVAIL: u32 = 3414;
pub const R633KU_586800_HANDLE: u32 = 3404;
pub const R633KU_586800_CHUNK_PTR: u32 = 3396;
pub const R633KU_586800_FILL_FN: u32 = 0x0056_6348;
pub const R633KU_586800_FREE_FN: u32 = 0x0056_63E4;
pub const R633KU_586800_HEADER_LEN: u32 = 8;

pub fn r633ku_586800_take(total: u32, used: u32, avail: u32, need: u32) -> u32 {
    total.saturating_sub(used).min(need).min(avail)
}
pub fn r633ku_586800_src(avail: u32) -> u32 {
    R633KU_586800_RING_DWORDS - avail
}
pub fn r633ku_586800_loop_left(total: u32, used: u32) -> u32 {
    total.saturating_sub(used)
}

// ---------------------------------------------------------------------------
// 584130 -- 8-byte pair ring
// ---------------------------------------------------------------------------
pub const R633KU_584130_RECORD_BYTES: u32 = 8;
pub const R633KU_584130_COUNT_DWORD: u32 = 46;
pub const R633KU_584130_COUNT_WORD: u32 = 48;
pub const R633KU_584130_PAYLOAD: u32 = 52;
pub const R633KU_584130_STATE: u32 = 24;
pub const R633KU_584130_READ: u32 = 36;
pub const R633KU_584130_CAP: u32 = 40;
pub const R633KU_584130_SAVED: u32 = 492;
pub const R633KU_584130_HOOK: u32 = 508;
pub const R633KU_584130_TAIL_FN: u32 = 0x0058_3F00;
pub const R633KU_584130_FRAME_FN: u32 = 0x0056_5A90;
pub const R633KU_584130_BLOCK: u32 = 28;
pub const R633KU_584130_GUARD: u32 = 27;
pub const R633KU_584130_SCALE_NUM: u32 = 30;
pub const R633KU_584130_SCALE_DEN: u32 = 28;

pub fn r633ku_584130_count(cnt_dword: u32) -> u32 {
    cnt_dword >> 16
}
pub fn r633ku_584130_room(cap: u32, read: u32) -> u32 {
    cap.saturating_sub(read).saturating_sub(R633KU_584130_GUARD)
}
pub fn r633ku_584130_pos(read: u32) -> u32 {
    R633KU_584130_SCALE_NUM * read / R633KU_584130_SCALE_DEN
}
pub fn r633ku_584130_take(room: u32, want: u32) -> u32 {
    room.min(want)
}

// ---------------------------------------------------------------------------
// 584E10 -- 16-bit word stream writer
// ---------------------------------------------------------------------------
pub const R633KU_584E10_OUT: u32 = 12;
pub const R633KU_584E10_CUR: u32 = 16;
pub const R633KU_584E10_CAP: u32 = 20;
pub const R633KU_584E10_USED: u32 = 24;
pub const R633KU_584E10_QCOUNT: u32 = 26;
pub const R633KU_584E10_PENDING: u32 = 28;
pub const R633KU_584E10_QUEUE: u32 = 30;
pub const R633KU_584E10_BLOCK: u32 = 28;
pub const R633KU_584E10_GUARD: u32 = 27;
pub const R633KU_584E10_POS_NUM: u32 = 15;
pub const R633KU_584E10_POS_DEN: u32 = 28;
pub const R633KU_584E10_WORD_BYTES: u32 = 2;
pub const R633KU_584E10_FRAME_FN: u32 = 0x0058_7F00;
pub const R633KU_584E10_HEADER_BYTES: u32 = 8;

pub fn r633ku_584e10_down(avail: u32) -> u32 {
    R633KU_584E10_BLOCK * (avail / R633KU_584E10_BLOCK)
}
pub fn r633ku_584e10_up(need: u32) -> u32 {
    R633KU_584E10_BLOCK * ((need + R633KU_584E10_GUARD) / R633KU_584E10_BLOCK)
}
pub fn r633ku_584e10_pos(used: u32, base: u32) -> u32 {
    R633KU_584E10_POS_NUM * used / R633KU_584E10_POS_DEN + base
}
pub fn r633ku_584e10_room(used: u32, cap: u32) -> u32 {
    cap.saturating_sub(used)
}

// ---------------------------------------------------------------------------
// 4A8EC0 -- numeric text draw
// ---------------------------------------------------------------------------
pub const R633KU_4A8EC0_COLOR_NORMAL: u32 = 0xFF34_F9D5;
pub const R633KU_4A8EC0_COLOR_EDIT: u32 = 0xFFFF_E440;
pub const R633KU_4A8EC0_TEMPLATE: u32 = 0x0074_16D0;
pub const R633KU_4A8EC0_BUF_BYTES: u32 = 256;
pub const R633KU_4A8EC0_TEXT_PTR: u32 = 88;
pub const R633KU_4A8EC0_VALUE_PTR: u32 = 108;
pub const R633KU_4A8EC0_STATE: u32 = 92;
pub const R633KU_4A8EC0_TEXT: u32 = 116;
pub const R633KU_4A8EC0_LEN: u32 = 112;
pub const R633KU_4A8EC0_SUFFIX_KIND: u32 = 97;
pub const R633KU_4A8EC0_SUFFIX_A: u32 = 100;
pub const R633KU_4A8EC0_SUFFIX_B: u32 = 104;
pub const R633KU_4A8EC0_X: u32 = 12;
pub const R633KU_4A8EC0_Y: u32 = 14;
pub const R633KU_4A8EC0_EDIT_STATE: u16 = 1;
pub const R633KU_4A8EC0_FONT: u32 = 3;
pub const R633KU_4A8EC0_ALPHA_MASK: u32 = 0xFF80_0000;
pub const R633KU_4A8EC0_ARG: u32 = 1;

pub fn r633ku_4a8ec0_color(editing: bool) -> u32 {
    if editing {
        R633KU_4A8EC0_COLOR_EDIT
    } else {
        R633KU_4A8EC0_COLOR_NORMAL
    }
}
pub fn r633ku_4a8ec0_suffix_kind(mode: u8, has_a: bool, has_b: bool) -> u8 {
    if mode == 1 && has_a {
        1
    } else if mode == 2 && has_b {
        2
    } else {
        0
    }
}
pub fn r633ku_4a8ec0_edit_args() -> (u32, u32, u32, u32) {
    (0xFFFF_FFFF, R633KU_4A8EC0_FONT, R633KU_4A8EC0_ALPHA_MASK, R633KU_4A8EC0_ARG)
}

// ---------------------------------------------------------------------------
// 4464C0 -- color slot init/tick
// ---------------------------------------------------------------------------
pub const R633KU_4464C0_COLOR_ALT: u32 = 0xFFFF_0000;
pub const R633KU_4464C0_COLOR_BASE: u32 = 0xFF9F_9FFF;
pub const R633KU_4464C0_MODE_KEY: u32 = 3;
pub const R633KU_4464C0_RING: u32 = 24;
pub const R633KU_4464C0_GROUPS: u32 = 8;
pub const R633KU_4464C0_INIT_MASK: u8 = 1;
pub const R633KU_4464C0_F_INIT: u32 = 0x0067_11C0;
pub const R633KU_4464C0_F_B4: u32 = 0x0067_11B4;
pub const R633KU_4464C0_F_B8: u32 = 0x0067_11B8;
pub const R633KU_4464C0_F_BC: u32 = 0x0067_11BC;
pub const R633KU_4464C0_F_COL0: u32 = 0x005B_0500;
pub const R633KU_4464C0_F_RING: u32 = 0x0067_5FF4;
pub const R633KU_4464C0_MAKER_FN: u32 = 0x004E_9740;
pub const R633KU_4464C0_MODE_GLOBAL: u32 = 0x007C_4BF4;

pub fn r633ku_4464c0_color(mode: u32) -> u32 {
    if mode == R633KU_4464C0_MODE_KEY {
        R633KU_4464C0_COLOR_ALT
    } else {
        R633KU_4464C0_COLOR_BASE
    }
}
pub fn r633ku_4464c0_slots(ring: u32) -> [u32; 3] {
    [
        ring,
        (ring + 1) % R633KU_4464C0_RING,
        (ring + 2) % R633KU_4464C0_RING,
    ]
}
pub fn r633ku_4464c0_advance(ring: u32, group: u32, toggle: u32) -> (u32, u32, u32) {
    let r = (ring + 1) % R633KU_4464C0_RING;
    let mut g = group;
    let mut t = toggle;
    if r == 0 {
        if (g + 1) % R633KU_4464C0_GROUPS == 0 {
            t = (t == 0) as u32;
        }
        g = (g + 1) % R633KU_4464C0_GROUPS;
    }
    (r, g, t)
}

// ---------------------------------------------------------------------------
// 476930 -- opponent list filter
// ---------------------------------------------------------------------------
pub const R633KU_476930_COLOR_DEFAULT: u32 = 0xFF1A_7C6B;
pub const R633KU_476930_COLOR_FILTERED: u32 = 0xFF90_8080;
pub const R633KU_476930_MASK_A: u32 = 4;
pub const R633KU_476930_MASK_B: u32 = 8;
pub const R633KU_476930_MASK_C: u32 = 0x20;
pub const R633KU_476930_MASK_D: u32 = 0x10;
pub const R633KU_476930_F_CNT: u32 = 0x0068_AB0C;
pub const R633KU_476930_F_COLOR: u32 = 0x0068_BC74;
pub const R633KU_476930_F_STATE: u32 = 0x0068_BBA8;
pub const R633KU_476930_F_ENTRY: u32 = 0x0068_BE08;
pub const R633KU_476930_F_CTX: u32 = 0x007C_4B80;
pub const R633KU_476930_FN_A: u32 = 0x0045_10C0;
pub const R633KU_476930_FN_B: u32 = 0x0045_1060;

pub fn r633ku_476930_filtered(flags: u32, m10c0: bool, m1060: bool) -> bool {
    ((flags & R633KU_476930_MASK_A) != 0 && !m10c0)
        || ((flags & R633KU_476930_MASK_B) != 0 && m10c0)
        || ((flags & R633KU_476930_MASK_C) != 0 && m1060)
        || ((flags & R633KU_476930_MASK_D) != 0 && !m1060)
}
pub fn r633ku_476930_color(filtered: bool) -> u32 {
    if filtered {
        R633KU_476930_COLOR_FILTERED
    } else {
        R633KU_476930_COLOR_DEFAULT
    }
}

// ---------------------------------------------------------------------------
// 4E59A0 -- list panel init
// ---------------------------------------------------------------------------
pub const R633KU_4E59A0_F_PANEL: u32 = 0;
pub const R633KU_4E59A0_OFF_PTR: u32 = 24;
pub const R633KU_4E59A0_TABLE: u32 = 132;
pub const R633KU_4E59A0_W_RAW: u32 = 142;
pub const R633KU_4E59A0_W_COLS: u32 = 144;
pub const R633KU_4E59A0_W_TOTAL: u32 = 146;
pub const R633KU_4E59A0_W_H: u32 = 148;
pub const R633KU_4E59A0_W_W: u32 = 150;
pub const R633KU_4E59A0_DEFAULT_RAW: u16 = 10;
pub const R633KU_4E59A0_DEFAULT_COLS: u16 = 1;
pub const R633KU_4E59A0_DEFAULT_TOTAL: u16 = 280;
pub const R633KU_4E59A0_HEIGHT_STEP: u16 = 16;
pub const R633KU_4E59A0_HEIGHT_BASE: u16 = 8;
pub const R633KU_4E59A0_DEFAULT_BYTE: u8 = 1;
pub const R633KU_4E59A0_SUFFIX: u32 = 0x0059_A02E;
pub const R633KU_4E59A0_CHILD: u32 = 180;
pub const R633KU_4E59A0_BACKREF: u32 = 172;
pub const R633KU_4E59A0_MAKE_FN: u32 = 0x0049_2550;
pub const R633KU_4E59A0_FIND_FN: u32 = 0x0047_EE80;

pub fn r633ku_4e59a0_defaults(w: [u16; 4]) -> [u16; 4] {
    let mut r = w;
    if r[0] == 0 {
        r[0] = R633KU_4E59A0_DEFAULT_RAW;
    }
    if r[1] == 0 {
        r[1] = R633KU_4E59A0_DEFAULT_COLS;
    }
    if r[2] == 0 {
        r[2] = R633KU_4E59A0_DEFAULT_TOTAL;
    }
    if r[3] == 0 {
        r[3] = R633KU_4E59A0_HEIGHT_STEP * r[0] + R633KU_4E59A0_HEIGHT_BASE;
    }
    r
}
pub fn r633ku_4e59a0_cell(total: u16, cols: u16) -> u8 {
    (total / cols.max(1)) as u8
}

// ---------------------------------------------------------------------------
// 4A9C90 -- float text edit key (65536 scale)
// ---------------------------------------------------------------------------
pub const R633KU_4A9C90_SCALE: f32 = 65536.0;
pub const R633KU_4A9C90_SCALE_BITS: u32 = 0x4780_0000;
pub const R633KU_4A9C90_F_SCALE: u32 = 0x0059_8133;
pub const R633KU_4A9C90_STATE: u32 = 92;
pub const R633KU_4A9C90_STATE_IDLE: u16 = 0;
pub const R633KU_4A9C90_STATE_EDIT: u16 = 1;
pub const R633KU_4A9C90_FLAGS: u32 = 8;
pub const R633KU_4A9C90_FLAG_EDIT: u8 = 0x20;
pub const R633KU_4A9C90_RANGE_FLAG: u32 = 94;
pub const R633KU_4A9C90_MIN: u32 = 96;
pub const R633KU_4A9C90_MAX: u32 = 100;
pub const R633KU_4A9C90_PTR: u32 = 116;
pub const R633KU_4A9C90_LEN: u32 = 120;
pub const R633KU_4A9C90_TEXT: u32 = 128;
pub const R633KU_4A9C90_CALLBACK: u32 = 144;
pub const R633KU_4A9C90_MAX_DIGITS: u32 = 15;
pub const R633KU_4A9C90_KEY_ENTER: u16 = 13;
pub const R633KU_4A9C90_KEY_ESC: u16 = 27;
pub const R633KU_4A9C90_APPEND_FN: u32 = 0x004A_8160;
pub const R633KU_4A9C90_RANGE_FN: u32 = 0x004A_9C20;

pub fn r633ku_4a9c90_scale(text_value: f32) -> i32 {
    (text_value * R633KU_4A9C90_SCALE) as i32
}
pub fn r633ku_4a9c90_in_range(scaled: i32, lo: i32, hi: i32) -> bool {
    (lo..=hi).contains(&scaled)
}

// ---------------------------------------------------------------------------
// 4A7860 -- list navigation key
// ---------------------------------------------------------------------------
pub const R633KU_4A7860_PTR: u32 = 116;
pub const R633KU_4A7860_EDIT: u32 = 122;
pub const R633KU_4A7860_INDEX: u32 = 104;
pub const R633KU_4A7860_COUNT: u32 = 108;
pub const R633KU_4A7860_SUB: u32 = 90;
pub const R633KU_4A7860_KEY_ENTER: u16 = 13;
pub const R633KU_4A7860_KEY_ESC: u16 = 27;
pub const R633KU_4A7860_KEY_UP: u16 = 0x4D00;
pub const R633KU_4A7860_KEY_HOME: u16 = 0x4800;
pub const R633KU_4A7860_KEY_END: u16 = 0x4B00;
pub const R633KU_4A7860_KEY_DOWN: u16 = 0x5000;
pub const R633KU_4A7860_SOUND_A: u32 = 37;
pub const R633KU_4A7860_SOUND_B: u32 = 127;
pub const R633KU_4A7860_RET_CONSUMED: i32 = 2;
pub const R633KU_4A7860_VISIBLE_FN: u32 = 0x004E_C990;
pub const R633KU_4A7860_ACCEPT_FN: u32 = 0x0047_30C0;

pub fn r633ku_4a7860_step(index: i32, delta: i32, count: i32) -> i32 {
    let v = index + delta;
    if v >= 0 {
        if v > count - 1 {
            count - 1
        } else {
            v
        }
    } else {
        0
    }
}
pub fn r633ku_4a7860_is_accept(key: u16) -> bool {
    key == R633KU_4A7860_KEY_ENTER || key == R633KU_4A7860_KEY_UP
}

// ---------------------------------------------------------------------------
// 47E9E0 -- pause / photo menu
// ---------------------------------------------------------------------------
pub const R633KU_47E9E0_F_CC4: u32 = 0x007C_3CC4;
pub const R633KU_47E9E0_F_C838: u32 = 0x0068_C838;
pub const R633KU_47E9E0_F_CC0: u32 = 0x007C_3CC0;
pub const R633KU_47E9E0_F_C820: u32 = 0x0068_C820;
pub const R633KU_47E9E0_F_C830: u32 = 0x0068_C830;
pub const R633KU_47E9E0_F_C834: u32 = 0x0068_C834;
pub const R633KU_47E9E0_F_C824: u32 = 0x0068_C824;
pub const R633KU_47E9E0_F_C828: u32 = 0x0068_C828;
pub const R633KU_47E9E0_F_290: u32 = 0x0072_9290;
pub const R633KU_47E9E0_F_TABLE: u32 = 0x005B_38DC;
pub const R633KU_47E9E0_TABLE_STRIDE: u32 = 3;
pub const R633KU_47E9E0_FLAG_SET: u8 = 0x81;
pub const R633KU_47E9E0_FLAG_CLEAR: u8 = 0x7E;
pub const R633KU_47E9E0_QUIET_LIMIT: u32 = 10;
pub const R633KU_47E9E0_BUSY_LIMIT: u32 = 60;
pub const R633KU_47E9E0_PROBE_FN: u32 = 0x0054_CE50;
pub const R633KU_47E9E0_PATH_FN: u32 = 0x004F_C9D0;
pub const R633KU_47E9E0_ALLOC_FN: u32 = 0x0049_22C0;

pub fn r633ku_47e9e0_menu_flag(old: u8, locked: bool) -> u8 {
    if locked {
        old | R633KU_47E9E0_FLAG_SET
    } else {
        old & R633KU_47E9E0_FLAG_CLEAR
    }
}
pub fn r633ku_47e9e0_period(ext: bool) -> u32 {
    if ext {
        R633KU_47E9E0_QUIET_LIMIT
    } else {
        R633KU_47E9E0_BUSY_LIMIT
    }
}
pub fn r633ku_47e9e0_roll(counter: u32, limit: u32, phase: u32) -> Option<u32> {
    if counter + 1 > limit {
        Some(if phase != 0 { phase + 1 } else { 0 })
    } else {
        None
    }
}
pub fn r633ku_47e9e0_table_off(v: u32) -> u32 {
    R633KU_47E9E0_TABLE_STRIDE * v
}

// ---------------------------------------------------------------------------
// Table-driven tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r633ku_obs(label)
    }

    fn pin(name: &str) -> &'static R633KuFn {
        R633KU_FUNCS
            .iter()
            .find(|f| f.name == name)
            .expect("function in table")
    }

    #[test]
    fn r633ku_table_pins() {
        assert_eq!(R633KU_FUNCS.len(), 24);
        assert_eq!(R633KU_TOTAL_BYTES, 11411);
        assert_eq!(
            R633KU_FUNCS.iter().map(|f| f.size as u32).sum::<u32>(),
            R633KU_TOTAL_BYTES
        );
        for f in R633KU_FUNCS.iter() {
            assert!(f.sha256.len() == 64, "{}", f.name);
            assert!(f.fnv64 != 0, "{}", f.name);
            assert!(f.size >= 448 && f.size <= 507, "{}", f.name);
            assert!(f.test.starts_with("r633ku_"), "{}", f.name);
        }
        assert_eq!(R633KU_OBS.len(), 89);
        for (i, a) in R633KU_OBS.iter().enumerate() {
            for b in &R633KU_OBS[i + 1..] {
                assert_ne!(a.label, b.label);
            }
        }
        assert_eq!(R633KU_DUMPS.len(), 7);
    }

    #[test]
    fn r633ku_5865f0_stream_ring() {
        let f = pin("sub_5865F0");
        assert_eq!(f.size, 448);
        assert_eq!(f.ea, 0x0058_65F0);
        assert_eq!(obs("5865F0.fnptr"), [0; 7]);
        assert_eq!(R633KU_5865F0_RING_DWORDS, 432);
        assert_eq!(R633KU_5865F0_RING_BASE_DWORD, 417);
        assert_eq!(R633KU_5865F0_HDR_STEP, 8);
        assert_eq!(R633KU_5865F0_RET_EMPTY, -1);
        assert_eq!(R633KU_5865F0_RET_OK, 1);
        assert_eq!(r633ku_5865f0_take(100, 40, 32, 50), 32);
        assert_eq!(r633ku_5865f0_take(100, 40, 100, 50), 50);
        assert_eq!(r633ku_5865f0_take(100, 90, 100, 50), 10);
        assert_eq!(r633ku_5865f0_src(432), 0);
        assert_eq!(r633ku_5865f0_src(400), 32);
        assert_eq!(r633ku_5865f0_header_span(0), 2);
        assert_eq!(r633ku_5865f0_header_span(1), 0);
    }

    #[test]
    fn r633ku_4c1570_state_tick() {
        assert_eq!(pin("sub_4C1570").size, 450);
        assert_eq!(obs("4C1570.obj"), [0; 7]);
        assert_eq!(obs("4C1570.limit"), [0; 7]);
        assert_eq!(obs("4C1570.mode"), [0; 7]);
        assert_eq!(obs("4C1570.cd0"), [0; 7]);
        assert_eq!(obs("4C1570.ccc"), [0; 7]);
        assert_eq!(obs("4C1570.cc0"), [0; 7]);
        assert_eq!(obs("4C1570.d60"), [0; 7]);
        assert_eq!(obs("4C1570.g470c"), [0x64; 7]);
        assert_eq!(obs("4C1570.g4710"), [0x32; 7]);
        assert_eq!(obs("4C1570.g4714"), [0; 7]);
        assert_eq!(obs("4C1570.g4718"), [0x64; 7]);
        assert!(r633ku_4c1570_runs(0, 0));
        assert!(r633ku_4c1570_runs(1, 0));
        assert!(r633ku_4c1570_runs(2, 2));
        assert!(!r633ku_4c1570_runs(2, 0));
        assert!(!r633ku_4c1570_damage_nonzero(0x8000_0000));
        assert!(r633ku_4c1570_damage_nonzero(1));
        assert_eq!(r633ku_4c1570_tick(0), (0, false));
        assert_eq!(r633ku_4c1570_tick(1), (0, true));
        assert_eq!(r633ku_4c1570_tick(9), (8, false));
        assert_eq!(R633KU_4C1570_MODE_SKIP, 2);
        assert_eq!(R633KU_4C1570_RELOAD, 2);
        assert_eq!(R633KU_4C1570_SOUND_ARG, 10000);
    }

    #[test]
    fn r633ku_466530_time_summary() {
        assert_eq!(pin("sub_466530").size, 452);
        assert_eq!(obs("466530.cdc"), [0; 7]);
        assert_eq!(obs("466530.cnt"), [0; 7]);
        assert_eq!(obs("466530.c0"), [0; 7]);
        assert_eq!(obs("466530.c4"), [0; 7]);
        assert_eq!(obs("466530.c8"), [0; 7]);
        assert_eq!(obs("466530.cc"), [0; 7]);
        assert!(r633ku_466530_need_summary(0.0));
        assert!(r633ku_466530_need_summary(-1.5));
        assert!(!r633ku_466530_need_summary(0.25));
        assert_eq!(r633ku_466530_extra_rounds(0, 0), 1);
        assert_eq!(r633ku_466530_extra_rounds(3, 3), 1);
        assert_eq!(r633ku_466530_extra_rounds(3, 0), 4);
        assert!(r633ku_466530_record_beaten(10.0, 11.0));
        assert!(!r633ku_466530_record_beaten(11.0, 11.0));
        assert_eq!(R633KU_466530_RETURN, 2);
        assert_eq!(R633KU_466530_F_PLAYERS, 0x0068_2520);
    }

    #[test]
    fn r633ku_558190_net_loop() {
        assert_eq!(pin("sub_558190").size, 454);
        assert_eq!(obs("558190.a8"), [0; 7]);
        assert_eq!(obs("558190.a4"), [0; 7]);
        assert_eq!(obs("558190.402"), [0; 7]);
        assert_eq!(R633KU_558190_FAMILY, 6);
        assert_eq!(R633KU_558190_PORT, 0x0452);
        assert_eq!(R633KU_558190_PORT, 1106);
        assert_eq!(R633KU_558190_RECV_BYTES, 512);
        assert_eq!(R633KU_558190_PROBE_WORD, 4096);
        assert_eq!(R633KU_558190_PERIOD_MS, 60000);
        assert!(r633ku_558190_packet_ok(4, true));
        assert!(!r633ku_558190_packet_ok(4, false));
        assert!(!r633ku_558190_packet_ok(5, true));
        assert!(r633ku_558190_heartbeat_due(100, 99));
        assert!(!r633ku_558190_heartbeat_due(100, 100));
        assert_eq!(r633ku_558190_next_deadline(100), 60100);
    }

    #[test]
    fn r633ku_442480_menu_flags() {
        assert_eq!(pin("sub_442480").size, 457);
        assert_eq!(obs("442480.b40"), [0xA; 7]);
        assert_eq!(obs("442480.b4c"), [0; 7]);
        assert_eq!(obs("442480.bec"), [0; 7]);
        assert_eq!(r633ku_442480_select(0xFF, false), 0x7E);
        assert_eq!(r633ku_442480_select(0xFF, true), 0xFF);
        assert_eq!(r633ku_442480_select(0x00, true), 0x81);
        assert_eq!(r633ku_442480_toggle(0x00, true), 0x01);
        assert_eq!(r633ku_442480_toggle(0xFF, false), 0xFE);
        assert_eq!(r633ku_442480_showcase(0x00, false), 0x01);
        assert_eq!(r633ku_442480_showcase(0xFF, true), 0xFE);
        assert_eq!(R633KU_442480_SELECT_CLEAR, 0x7E);
        assert_eq!(R633KU_442480_SELECT_SET, 0x81);
        assert_eq!(R633KU_442480_F_B830, 0x0072_B830);
    }

    #[test]
    fn r633ku_5835d4_float_ring() {
        assert_eq!(pin("sub_5835D4").size, 457);
        assert_eq!(R633KU_5835D4_BLOCK, 28);
        assert_eq!(R633KU_5835D4_GUARD, 27);
        assert_eq!(R633KU_5835D4_SCALE_NUM, 15);
        assert_eq!(R633KU_5835D4_SCALE_DEN, 28);
        assert_eq!(R633KU_5835D4_HOOK, 272);
        assert_eq!(r633ku_5835d4_room(100, 28), 45);
        assert_eq!(r633ku_5835d4_room(28, 28), 0);
        assert_eq!(r633ku_5835d4_room(20, 28), 0);
        assert_eq!(r633ku_5835d4_mapped(28), 15);
        assert_eq!(r633ku_5835d4_mapped(56), 30);
        assert_eq!(r633ku_5835d4_take(45, 100), 45);
        assert_eq!(r633ku_5835d4_take(45, 10), 10);
        assert_eq!(R633KU_5835D4_TAIL_FN, 0x0058_340C);
    }

    #[test]
    fn r633ku_5342a0_viewport_flags() {
        assert_eq!(pin("sub_5342A0").size, 460);
        let b = R633KU_5342_BOUNDS_PAIRFINAL;
        assert_eq!(f32::from_bits(R633KU_5342_BOUNDS_PAIRFINAL.x_max as u32), 3840.0);
        assert_eq!(f32::from_bits(R633KU_5342_BOUNDS_PAIRFINAL.y_max as u32), 2040.0);
        assert_eq!(f32::from_bits(R633KU_5342_BOUNDS_PAIRFINAL.z_max as u32), 1.0);
        assert_eq!(obs("5342A0.h94"), [0x3F80_0000; 7]);
        assert_eq!(obs("5342A0.h78"), [0; 7]);
        // pairfinal: x_max=0x45700000, y_min=0x42F00000, y_max=0x44FF0000.
        // dialog (index 5) uses 640x480: h7c=0x44200000, h84=0x43F00000, h80=0.
        // gstatecheck2 (index 2): h7c=0x45700000, h84=0x45070000, h80=0.
        let h80 = obs("5342A0.h80");
        assert_eq!(&h80[..2], &[0x42F0_0000, 0x42F0_0000]);
        assert_eq!(h80[2], 0);
        assert_eq!(&h80[3..5], &[0x42F0_0000, 0x42F0_0000]);
        assert_eq!(h80[5], 0);
        assert_eq!(h80[6], 0);
        let h84 = obs("5342A0.h84");
        assert_eq!(&h84[..2], &[0x44FF_0000, 0x44FF_0000]);
        assert_eq!(h84[2], 0x4507_0000);
        assert_eq!(&h84[3..5], &[0x44FF_0000, 0x44FF_0000]);
        assert_eq!(h84[5], 0x43F0_0000);
        assert_eq!(h84[6], 0x4507_0000);
        let h7c = obs("5342A0.h7c");
        assert_eq!(&h7c[..5], &[0x4570_0000; 5]);
        assert_eq!(h7c[5], 0x4420_0000);
        assert_eq!(h7c[6], 0x4570_0000);
        assert_eq!(f32::from_bits(h7c[5]), 640.0);
        assert_eq!(f32::from_bits(h84[5]), 480.0);
        assert_eq!(R633KU_5342A0_VERTEX_STRIDE, 32);
        assert_eq!(R633KU_5342A0_FLAG_OFF, 20);
        assert_eq!(r633ku_5342a0_flags(10, 10, 0, &b), 8);
        assert_eq!(r633ku_5342a0_flags(10, 10, -1, &b), 16);
        assert_eq!(r633ku_5342a0_flags(10, 100, 0, &b), 8);
        assert_eq!(r633ku_5342a0_flags(10, 0x7FFF_FFFF, 0, &b), 4);
        assert_eq!(r633ku_5342a0_flags(-1, 0x4300_0000, 0, &b), 1);
        assert_eq!(r633ku_5342a0_flags(0x7FFF_FFFF, 0x4300_0000, 0, &b), 2);
        assert_eq!(r633ku_5342a0_flags(0, 0x4300_0000, 0x7FFF_FFFF, &b), 16);
        assert_eq!(r633ku_5342a0_flags(0x7FFF_FFFF, 0, 0, &b), 0x0A);
    }

    #[test]
    fn r633ku_54ead0_message_loop() {
        assert_eq!(pin("sub_54EAD0").size, 461);
        assert_eq!(obs("54EAD0.320"), [0; 7]);
        assert_eq!(obs("54EAD0.324"), [0; 7]);
        assert_eq!(obs("54EAD0.ab8"), [0; 7]);
        assert_eq!(obs("54EAD0.abc"), [0; 7]);
        assert_eq!(obs("54EAD0.64c"), [1; 7]);
        assert_eq!(obs("54EAD0.ab1"), [1; 7]);
        assert!(r633ku_54ead0_should_translate(0, false));
        assert!(!r633ku_54ead0_should_translate(0, true));
        assert!(!r633ku_54ead0_should_translate(1, false));
        assert!(r633ku_54ead0_hide_cursor(1, 1, 0));
        assert!(!r633ku_54ead0_hide_cursor(1, 1, 1));
        assert!(!r633ku_54ead0_hide_cursor(0, 1, 0));
        assert_eq!(R633KU_54EAD0_PUMP_FN, 0x0054_DCC0);
        assert_eq!(R633KU_54EAD0_PUMP_ARG, 1);
        assert_eq!(R633KU_54EAD0_PUMP_DEPTH, 10);
    }

    #[test]
    fn r633ku_4a9110_int_edit() {
        assert_eq!(pin("sub_4A9110").size, 468);
        assert_eq!(R633KU_4A9110_KEY_ENTER, 13);
        assert_eq!(R633KU_4A9110_KEY_ESC, 27);
        assert_eq!(R633KU_4A9110_MAX_DIGITS, 5);
        assert!(r633ku_4a9110_in_range(5, 5, 9));
        assert!(r633ku_4a9110_in_range(9, 5, 9));
        assert!(!r633ku_4a9110_in_range(4, 5, 9));
        assert_eq!(
            r633ku_4a9110_key_act(0, 13, true),
            R633KuKeyAct::Start
        );
        assert_eq!(
            r633ku_4a9110_key_act(0, 13, false),
            R633KuKeyAct::Ignore
        );
        assert_eq!(
            r633ku_4a9110_key_act(1, b'7' as u16, false),
            R633KuKeyAct::Append
        );
        assert_eq!(
            r633ku_4a9110_key_act(1, 13, false),
            R633KuKeyAct::Commit
        );
        assert_eq!(
            r633ku_4a9110_key_act(1, 27, false),
            R633KuKeyAct::Cancel
        );
        assert_eq!(
            r633ku_4a9110_key_act(1, 20, false),
            R633KuKeyAct::Append
        );
        assert_eq!(
            r633ku_4a9110_key_act(2, 13, true),
            R633KuKeyAct::Ignore
        );
        assert_eq!(R633KU_4A9110_FLAG_EDIT, 0x20);
        assert_eq!(R633KU_4A9110_RET_CONSUMED, 2);
    }

    #[test]
    fn r633ku_5852d4_word_stream() {
        assert_eq!(pin("sub_5852D4").size, 471);
        assert_eq!(R633KU_5852D4_BLOCK, 28);
        assert_eq!(R633KU_5852D4_POS_NUM, 30);
        assert_eq!(R633KU_5852D4_WORD_BYTES, 2);
        assert_eq!(r633ku_5852d4_count(0x0003_0000), 3);
        assert_eq!(r633ku_5852d4_fast_limit(0x0003_0000), 1);
        assert_eq!(r633ku_5852d4_fast_limit(0x0004_0000), 2);
        assert_eq!(r633ku_5852d4_room(100, 28), 72);
        assert_eq!(r633ku_5852d4_room(28, 28), 0);
        assert_eq!(r633ku_5852d4_room(20, 28), 0);
        assert_eq!(r633ku_5852d4_pos(28, 20), 50);
        assert_eq!(r633ku_5852d4_pos(56, 20), 80);
        assert_eq!(r633ku_5852d4_take(99, 72), 72);
        assert_eq!(r633ku_5852d4_take(10, 72), 10);
        assert_eq!(R633KU_5852D4_BASE, 20);
    }

    #[test]
    fn r633ku_47d700_net_menu() {
        assert_eq!(pin("sub_47D700").size, 473);
        assert_eq!(obs("47D700.512"), [0; 7]);
        assert_eq!(obs("47D700.518"), [0; 7]);
        assert_eq!(obs("47D700.51c"), [0; 7]);
        assert_eq!(obs("47D700.d3c"), [0; 7]);
        assert_eq!(obs("47D700.bf4"), [0; 7]);
        assert_eq!(obs("47D700.bec"), [0; 7]);
        assert_eq!(obs("47D700.c63c"), [0; 7]);
        assert_eq!(obs("47D700.c18"), [0; 7]);
        assert!(r633ku_47d700_net_enabled(1, 1));
        assert!(!r633ku_47d700_net_enabled(0, 1));
        assert!(!r633ku_47d700_net_enabled(1, 0));
        assert_eq!(r633ku_47d700_flag_after(0, true), 1);
        assert_eq!(r633ku_47d700_flag_after(1, false), 0);
        assert_eq!(r633ku_47d700_flag_after(3, false), 2);
        assert_eq!(R633KU_47D700_HOOK, 132);
        assert_eq!(R633KU_47D700_HOOK_ESCAPE, 0x0047_D8E0);
        assert_eq!(R633KU_47D700_HOOK_TCP, 0x0047_D010);
        assert_eq!(R633KU_47D700_HOOK_MODEM, 0x0047_D140);
        assert_eq!(R633KU_47D700_HOOK_SERIAL, 0x0047_D0C0);
    }

    #[test]
    fn r633ku_4f4130_object_refresh() {
        assert_eq!(pin("sub_4F4130").size, 473);
        assert_eq!(obs("4F4130.tbl")[0], 0x05C3_702C);
        assert_eq!(obs("4F4130.tbl")[1], 0x032A_702C);
        assert_eq!(obs("4F4130.tbl")[5], 0);
        assert_eq!(R633KU_4F4130_ROW_STRIDE, 84);
        assert_eq!(R633KU_4F4130_SUB, 248);
        assert_eq!(r633ku_4f4130_row(0), 0);
        assert_eq!(r633ku_4f4130_row(3), 252);
        assert_eq!(R633KU_4F4130_SRC_A + 8, 44);
        assert_eq!(R633KU_4F4130_SRC_B + 20, 32);
        assert_eq!(R633KU_4F4130_DST_B - R633KU_4F4130_DST_A, 12);
        assert_eq!(R633KU_4F4130_DST_D - R633KU_4F4130_DST_B, 24);
        assert!(r633ku_4f4130_copy_enabled(0, 0, 0));
        assert!(r633ku_4f4130_copy_enabled(1, 0, 7));
        assert!(!r633ku_4f4130_copy_enabled(1, 0, 0));
        assert!(!r633ku_4f4130_copy_enabled(1, 1, 7));
        assert_eq!(r633ku_4f4130_rounded_flag(), 1);
        assert_eq!(R633KU_4F4130_FLAG_SET, 468);
        assert_eq!(R633KU_4F4130_FLAG_COPY, 472);
    }

    #[test]
    fn r633ku_576870_packet_send() {
        assert_eq!(pin("sub_576870").size, 477);
        assert_eq!(obs("576870.79f4"), [1; 7]);
        assert_eq!(obs("576870.5790"), [0x190; 7]);
        assert_eq!(obs("576870.3998"), [0; 7]);
        assert_eq!(obs("576870.374"), [0; 7]);
        assert_eq!(obs("576870.358"), [0; 7]);
        assert_eq!(R633KU_576870_MIN_BODY, 6);
        assert_eq!(r633ku_576870_buf_bytes(0), 544);
        assert_eq!(r633ku_576870_buf_bytes(1), 290);
        assert_eq!(r633ku_576870_buf_bytes(2), 290);
        assert_eq!(r633ku_576870_count(0, 0), 6);
        assert_eq!(r633ku_576870_count(1, 30), 30);
        assert_eq!(r633ku_576870_count(50, 30), 50);
        assert_eq!(R633KU_576870_TIMEOUT, 1_000_000_000);
        assert_eq!(R633KU_576870_FALLBACK_MS, 400);
        assert_eq!(R633KU_576870_HDR_EXTRA, 36);
    }

    #[test]
    fn r633ku_48dd50_option_latch() {
        assert_eq!(pin("sub_48DD50").size, 478);
        assert_eq!(obs("48DD50.b18"), [0; 7]);
        assert_eq!(obs("48DD50.b14"), [0; 7]);
        assert_eq!(obs("48DD50.b1c"), [0; 7]);
        assert_eq!(obs("48DD50.b20"), [0; 7]);
        assert_eq!(obs("48DD50.b38"), [0; 7]);
        assert_eq!(obs("48DD50.b28"), [0; 7]);
        assert_eq!(obs("48DD50.b30"), [0; 7]);
        assert_eq!(obs("48DD50.b2c"), [0; 7]);
        assert_eq!(obs("48DD50.b34"), [0; 7]);
        assert_eq!(obs("48DD50.e38"), [1; 7]);
        assert_eq!(obs("48DD50.e3c"), [1; 7]);
        assert_eq!(obs("48DD50.e70"), [0x3F80_0000; 7]);
        assert_eq!(obs("48DD50.db34")[0], 4);
        assert_eq!(obs("48DD50.db34")[5], 6);
        assert_eq!(r633ku_48dd50_pair(0), (0, 0));
        assert_eq!(r633ku_48dd50_pair(5), (1, 4));
        assert_eq!(r633ku_48dd50_flag(true, 7, 0), (1, 0));
        assert_eq!(r633ku_48dd50_flag(false, 7, 3), (0, 1));
        assert_eq!(r633ku_48dd50_flag(false, 7, 0), (0, 0));
        assert_eq!(r633ku_48dd50_row(0, 1), 70);
        assert_eq!(r633ku_48dd50_row(2, 3), 350);
        assert_eq!(R633KU_48DD50_ENTRY_KIND, 6);
    }

    #[test]
    fn r633ku_586800_second_ring() {
        assert_eq!(pin("sub_586800").size, 480);
        assert_eq!(R633KU_586800_RING_DWORDS, 432);
        assert_eq!(R633KU_586800_RING_BASE, 1668);
        assert_eq!(R633KU_586800_RING_BASE, 417 * 4);
        assert_eq!(R633KU_586800_HEADER_LEN, 8);
        assert_eq!(r633ku_586800_take(100, 40, 20, 50), 20);
        assert_eq!(r633ku_586800_take(100, 40, 100, 50), 50);
        assert_eq!(r633ku_586800_take(100, 90, 100, 50), 10);
        assert_eq!(r633ku_586800_src(400), 32);
        assert_eq!(r633ku_586800_loop_left(100, 40), 60);
        assert_eq!(R633KU_586800_FILL_FN, 0x0056_6348);
        assert_eq!(R633KU_586800_FREE_FN, 0x0056_63E4);
    }

    #[test]
    fn r633ku_584130_pair_ring() {
        assert_eq!(pin("sub_584130").size, 488);
        assert_eq!(R633KU_584130_RECORD_BYTES, 8);
        assert_eq!(r633ku_584130_count(0x0005_0000), 5);
        assert_eq!(R633KU_584130_PAYLOAD, 52);
        assert_eq!(r633ku_584130_room(100, 28), 45);
        assert_eq!(r633ku_584130_room(28, 28), 0);
        assert_eq!(r633ku_584130_pos(28), 30);
        assert_eq!(r633ku_584130_pos(56), 60);
        assert_eq!(r633ku_584130_take(45, 100), 45);
        assert_eq!(r633ku_584130_take(45, 10), 10);
        assert_eq!(R633KU_584130_HOOK, 508);
        assert_eq!(R633KU_584130_SAVED, 492);
        assert_eq!(R633KU_584130_SAVED + 16, R633KU_584130_HOOK);
        assert_eq!(R633KU_584130_TAIL_FN, 0x0058_3F00);
    }

    #[test]
    fn r633ku_584e10_word_writer() {
        assert_eq!(pin("sub_584E10").size, 488);
        assert_eq!(R633KU_584E10_BLOCK, 28);
        assert_eq!(R633KU_584E10_GUARD, 27);
        assert_eq!(r633ku_584e10_down(100), 84);
        assert_eq!(r633ku_584e10_down(27), 0);
        assert_eq!(r633ku_584e10_up(1), 28);
        assert_eq!(r633ku_584e10_up(28), 28);
        assert_eq!(r633ku_584e10_up(29), 56);
        assert_eq!(r633ku_584e10_pos(28, 30), 45);
        assert_eq!(r633ku_584e10_pos(56, 30), 60);
        assert_eq!(r633ku_584e10_room(24, 100), 76);
        assert_eq!(r633ku_584e10_room(100, 100), 0);
        assert_eq!(R633KU_584E10_HEADER_BYTES, 8);
        assert_eq!(R633KU_584E10_QUEUE, 30);
        assert_eq!(R633KU_584E10_PENDING, 28);
        assert_eq!(R633KU_584E10_OUT, 12);
    }

    #[test]
    fn r633ku_4a8ec0_numeric_draw() {
        assert_eq!(pin("sub_4A8EC0").size, 489);
        assert_eq!(R633KU_4A8EC0_COLOR_NORMAL, 0xFF34_F9D5);
        assert_eq!(R633KU_4A8EC0_COLOR_EDIT, 0xFFFF_E440);
        assert_eq!(R633KU_4A8EC0_COLOR_EDIT, 0xFFFF_0000 | 0xE440);
        assert_eq!(R633KU_4A8EC0_BUF_BYTES, 256);
        assert_eq!(R633KU_4A8EC0_ALPHA_MASK, 0xFF80_0000);
        assert_eq!(r633ku_4a8ec0_color(false), 0xFF34_F9D5);
        assert_eq!(r633ku_4a8ec0_color(true), 0xFFFF_E440);
        assert_eq!(r633ku_4a8ec0_suffix_kind(1, true, false), 1);
        assert_eq!(r633ku_4a8ec0_suffix_kind(1, false, true), 0);
        assert_eq!(r633ku_4a8ec0_suffix_kind(2, true, true), 2);
        assert_eq!(r633ku_4a8ec0_suffix_kind(0, true, true), 0);
        assert_eq!(r633ku_4a8ec0_edit_args(), (0xFFFF_FFFF, 3, 0xFF80_0000, 1));
        assert_eq!(obs("4A8EC0.buf0"), [0; 7]);
        assert_eq!(obs("4A8EC0.buf4"), [0; 7]);
    }

    #[test]
    fn r633ku_4464c0_color_ring() {
        assert_eq!(pin("sub_4464C0").size, 491);
        assert_eq!(R633KU_4464C0_COLOR_ALT, 0xFFFF_0000);
        assert_eq!(R633KU_4464C0_COLOR_BASE, 0xFF9F_9FFF);
        assert_eq!(obs("4464C0.c0"), [0; 7]);
        assert_eq!(obs("4464C0.b4"), [0; 7]);
        assert_eq!(obs("4464C0.b8"), [0; 7]);
        assert_eq!(obs("4464C0.bc"), [0; 7]);
        assert_eq!(obs("4464C0.col0"), [0; 7]);
        assert_eq!(obs("4464C0.col1"), [0xFF2F_2F7F; 7]);
        assert_eq!(obs("4464C0.ff4"), [0; 7]);
        assert_eq!(r633ku_4464c0_color(3), 0xFFFF_0000);
        assert_eq!(r633ku_4464c0_color(0), 0xFF9F_9FFF);
        assert_eq!(r633ku_4464c0_color(2), 0xFF9F_9FFF);
        assert_eq!(r633ku_4464c0_slots(0), [0, 1, 2]);
        assert_eq!(r633ku_4464c0_slots(22), [22, 23, 0]);
        assert_eq!(r633ku_4464c0_slots(23), [23, 0, 1]);
        assert_eq!(r633ku_4464c0_advance(0, 0, 0), (1, 0, 0));
        assert_eq!(r633ku_4464c0_advance(22, 0, 0), (23, 0, 0));
        assert_eq!(r633ku_4464c0_advance(23, 6, 0), (0, 7, 0));
        assert_eq!(r633ku_4464c0_advance(23, 7, 0), (0, 0, 1));
        assert_eq!(r633ku_4464c0_advance(23, 7, 1), (0, 0, 0));
        assert_eq!(r633ku_4464c0_advance(0, 7, 0), (1, 7, 0));
    }

    #[test]
    fn r633ku_476930_list_filter() {
        assert_eq!(pin("sub_476930").size, 492);
        assert_eq!(R633KU_476930_COLOR_DEFAULT, 0xFF1A_7C6B);
        assert_eq!(R633KU_476930_COLOR_FILTERED, 0xFF90_8080);
        assert_eq!(obs("476930.cnt"), [0; 7]);
        assert_eq!(obs("476930.idx0"), [0; 7]);
        assert_eq!(obs("476930.ba8"), [0; 7]);
        assert_eq!(obs("476930.e08"), [0; 7]);
        assert_eq!(obs("476930.b80"), [1; 7]);
        assert!(!r633ku_476930_filtered(4, true, false));
        assert!(r633ku_476930_filtered(4, false, false));
        assert!(r633ku_476930_filtered(8, true, false));
        assert!(!r633ku_476930_filtered(8, false, false));
        assert!(r633ku_476930_filtered(0x20, false, true));
        assert!(!r633ku_476930_filtered(0x20, false, false));
        assert!(r633ku_476930_filtered(0x10, false, false));
        assert!(!r633ku_476930_filtered(0x10, false, true));
        assert!(!r633ku_476930_filtered(0, true, true));
        assert_eq!(r633ku_476930_color(false), 0xFF1A_7C6B);
        assert_eq!(r633ku_476930_color(true), 0xFF90_8080);
    }

    #[test]
    fn r633ku_4e59a0_panel_init() {
        assert_eq!(pin("sub_4E59A0").size, 492);
        assert_eq!(r633ku_4e59a0_defaults([0, 0, 0, 0]), [10, 1, 280, 168]);
        assert_eq!(r633ku_4e59a0_defaults([10, 1, 280, 168]), [10, 1, 280, 168]);
        assert_eq!(r633ku_4e59a0_defaults([20, 0, 0, 0]), [20, 1, 280, 328]);
        assert_eq!(r633ku_4e59a0_defaults([0, 4, 0, 0]), [10, 4, 280, 168]);
        assert_eq!(r633ku_4e59a0_cell(280, 1), 24);
        assert_eq!(r633ku_4e59a0_cell(280, 4), 70);
        assert_eq!(r633ku_4e59a0_cell(255, 1), 255);
        assert_eq!(obs("4E59A0.sfx0")[0], 0x0062_735F);
        assert_eq!(obs("4E59A0.sfx0")[0].to_le_bytes(), *b"_sb\0");
        assert_eq!(R633KU_4E59A0_SUFFIX, 0x0059_A02E);
        assert_eq!(R633KU_4E59A0_DEFAULT_BYTE, 1);
        assert_eq!(R633KU_4E59A0_CHILD, 180);
        assert_eq!(R633KU_4E59A0_BACKREF, 172);
    }

    #[test]
    fn r633ku_4a9c90_float_edit() {
        assert_eq!(pin("sub_4A9C90").size, 502);
        assert_eq!(R633KU_4A9C90_SCALE_BITS, 0x4780_0000);
        assert_eq!(R633KU_4A9C90_SCALE, 65536.0);
        assert_eq!(f32::from_bits(R633KU_4A9C90_SCALE_BITS), 65536.0);
        assert_eq!(obs("4A9C90.scale"), [0x4780_0000; 7]);
        assert_eq!(r633ku_4a9c90_scale(1.0), 65536);
        assert_eq!(r633ku_4a9c90_scale(0.5), 32768);
        assert_eq!(r633ku_4a9c90_scale(-1.0), -65536);
        assert_eq!(r633ku_4a9c90_scale(1.5), 98304);
        assert!(r633ku_4a9c90_in_range(90959, 90959, 99999));
        assert!(!r633ku_4a9c90_in_range(90958, 90959, 99999));
        assert!(!r633ku_4a9c90_in_range(100000, 90959, 99999));
        assert_eq!(R633KU_4A9C90_KEY_ENTER, 13);
        assert_eq!(R633KU_4A9C90_KEY_ESC, 27);
        assert_eq!(R633KU_4A9C90_MAX_DIGITS, 15);
        assert_eq!(R633KU_4A9C90_F_SCALE, 0x0059_8133);
    }

    #[test]
    fn r633ku_4a7860_list_nav() {
        assert_eq!(pin("sub_4A7860").size, 503);
        assert_eq!(R633KU_4A7860_KEY_UP, 19712);
        assert_eq!(R633KU_4A7860_KEY_HOME, 0x4800);
        assert_eq!(R633KU_4A7860_KEY_END, 0x4B00);
        assert_eq!(R633KU_4A7860_KEY_DOWN, 20480);
        assert_eq!(r633ku_4a7860_step(2, -1, 5), 1);
        assert_eq!(r633ku_4a7860_step(0, -1, 5), 0);
        assert_eq!(r633ku_4a7860_step(4, 1, 5), 4);
        assert_eq!(r633ku_4a7860_step(0, 1, 5), 1);
        assert_eq!(r633ku_4a7860_step(2, 1, 1), 0);
        assert!(r633ku_4a7860_is_accept(13));
        assert!(r633ku_4a7860_is_accept(0x4D00));
        assert!(!r633ku_4a7860_is_accept(27));
        assert!(!r633ku_4a7860_is_accept(0x4800));
        assert_eq!(R633KU_4A7860_SOUND_A, 37);
        assert_eq!(R633KU_4A7860_SOUND_B, 127);
        assert_eq!(R633KU_4A7860_INDEX, 104);
        assert_eq!(R633KU_4A7860_COUNT, 108);
    }

    #[test]
    fn r633ku_47e9e0_pause_photo() {
        assert_eq!(pin("sub_47E9E0").size, 507);
        assert_eq!(obs("47E9E0.cc4"), [0; 7]);
        assert_eq!(obs("47E9E0.c838"), [0; 7]);
        assert_eq!(obs("47E9E0.cc0"), [0; 7]);
        assert_eq!(obs("47E9E0.c820"), [0; 7]);
        assert_eq!(obs("47E9E0.c830"), [0; 7]);
        assert_eq!(obs("47E9E0.c834"), [0; 7]);
        assert_eq!(obs("47E9E0.c824"), [0; 7]);
        assert_eq!(obs("47E9E0.c828"), [0; 7]);
        let mut r = obs("47E9E0.290");
        assert_eq!(r[0], 0);
        assert_eq!(r[5], 0x0321_D740);
        r[5] = 0;
        assert_eq!(r, [0; 7]);
        assert_eq!(obs("47E9E0.38dc")[0], 0x0059_4B06);
        assert_eq!(r633ku_47e9e0_menu_flag(0, true), 0x81);
        assert_eq!(r633ku_47e9e0_menu_flag(0xFF, true), 0xFF);
        assert_eq!(r633ku_47e9e0_menu_flag(0xFF, false), 0x7E);
        assert_eq!(r633ku_47e9e0_menu_flag(0, false), 0);
        assert_eq!(r633ku_47e9e0_period(true), 10);
        assert_eq!(r633ku_47e9e0_period(false), 60);
        assert_eq!(r633ku_47e9e0_roll(9, 10, 0), None);
        assert_eq!(r633ku_47e9e0_roll(10, 10, 0), Some(0));
        assert_eq!(r633ku_47e9e0_roll(10, 10, 1), Some(2));
        assert_eq!(r633ku_47e9e0_roll(59, 60, 0), None);
        assert_eq!(r633ku_47e9e0_roll(60, 60, 0), Some(0));
        assert_eq!(r633ku_47e9e0_table_off(0), 0);
        assert_eq!(r633ku_47e9e0_table_off(1), 3);
        assert_eq!(r633ku_47e9e0_table_off(2), 6);
    }
}
