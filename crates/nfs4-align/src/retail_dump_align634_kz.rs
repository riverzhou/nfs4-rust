//! Round 634 Batch KZ -- dump-numeric alignment of 24 functions (867..941 B).
//!
//! Evidence is restricted to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! state extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! 23/24 code ranges are byte-identical in 7/7 dumps; `sub_51E5F0` is identical in 6/7
//! (`pause` carries a five-byte E9 entry hook). `R634KZ_OBS` holds the observed value in
//! each of the seven dumps, in `R634KZ_DUMPS` order; the constant tables and tests below
//! are table-driven over those values.

#![allow(dead_code)]

pub const R634KZ_DUMPS: [&str; 7] = crate::common::DUMPS;

pub type R634KzFn = crate::common::FnMeta;

pub const R634KZ_FUNCS: [R634KzFn; 24] = [
    R634KzFn {
        name: "sub_4980C0",
        ea: 0x004980C0,
        size: 867,
        sha256: "8590c69051348f25742dfce446d63783352f15ae168aec12224e9b4750737da5",
        fnv64: 0x8867348C5C1C8616,
        semantic: "channel slot cleanup: count=(7C4BEC==1)?2:1; kind 0..4 selects one of 72B370/378/380, 72B3C0, 72B3A8/B0/B8, 72B388/A0/90/98, 72B3C8/D0; first non-zero pair calls 526550 and clears flags",
        test: "r634kz_4980c0_cleanup",
    },
    R634KzFn {
        name: "sub_426C70",
        ea: 0x00426C70,
        size: 868,
        sha256: "ddd9a71cdffdfbaaf9071e8c40c862ad5188d31457adb5963b7980d0e6bf6089",
        fnv64: 0xE3EE4527468CD80D,
        semantic: "time-trial respawn check: lap slot at +248; 5474D8 rand normalized by 8000: slot 49..63 or 578..598 fires when rem>0x1EC3; 864..879/<=14/387..406/763..766/778..782 fires at >0x1EAA; if 439AB0()==0 fallback fires at >0x1F0E; 42E1F0(rand&0x7F)",
        test: "r634kz_426c70_timer",
    },
    R634KzFn {
        name: "sub_48EBA0",
        ea: 0x0048EBA0,
        size: 870,
        sha256: "587e3660e24f5fff3456c9060335c649bb5f404bec55928cd35341b59f8b1332",
        fnv64: 0x0B697BBCDFB3407F,
        semantic: "typed config apply: type=5B669C[4*a2]; dest=5B66A0[4*a2][70*a1] with length 68DB34[70*a1]; switch type 0..12: u8/u16/u32 48E760, float 48E7C0, string copy, list 48E910/48E9F0/48EB30 resize via 487C70/489460 append 489740/4897B0/4898D0, type 5 enum name via 530080 or 5C09A8[2363], type 11 486BB0",
        test: "r634kz_48eba0_typed",
    },
    R634KzFn {
        name: "sub_4DF090",
        ea: 0x004DF090,
        size: 877,
        sha256: "1ce874e50efdceb9b118333da840360a4bad02c52d73760218ee91a256147859",
        fnv64: 0xB12A4ECDC3F8DB59,
        semantic: "input mapping scan: 4668E0; up to two 16-dword rows at 81AAC0 (2nd row only when 7C4BEC==1); each dword indexes funcs_466D22: field0=(v20-v19)>>1, fields1..2 bytes, 11 option gates -> 0x10/0x20 + last state 1..9 written to 81AC38[4*i+3]; then 32 bits from 466C40 packed MSB-first into ring 81A8A0[(81A9B8+1)&31]; 4DF880",
        test: "r634kz_4df090_scan",
    },
    R634KzFn {
        name: "sub_5286B0",
        ea: 0x005286B0,
        size: 878,
        sha256: "5e70423ce2e990883b40c83a4e2728ea51fc74b1dc19c44468ce427be08b9f18",
        fnv64: 0x6230785C59E3CBD5,
        semantic: "particle update (600 x 128 B at 87F76C): tick&1 spawns 5285B0(0)/(1) + 547C8C(this,128); per active particle: lifetime speed v11, angle wrap 2pi with +-0.25 flip rule at 59EF8D/59EF95, cos/sin, v11 position 59EFA5=1/64 integration, alpha byte fade (u8 * v11), field7 += v9[48], scale by v8, count--, 527BC0 on death; tick&2 rotates and fades 80..83",
        test: "r634kz_5286b0_particles",
    },
    R634KzFn {
        name: "sub_4FF6B0",
        ea: 0x004FF6B0,
        size: 879,
        sha256: "fb35abc4bc07316d6ccd87460d9277ea2edaefb642510d9e1555df1dcf697844",
        fnv64: 0xFDC8B8378787CFEE,
        semantic: "gauge/speed display: v13=clamp(*[180],[0.75,1]); 4 outputs 1320..1332 from 5C0820[0..31] (index via 808+80*i/472), 1244 -> (v+1)*0.5, scale v13, dword224 mode 1/2 gives *0.9/*0.8 after *0.25, 7C4CD0|7C4D30&1 gives *1.41; charge v8=(1-1400*0.5)*v7; |1084|<=10 -> v8+1; else 1084*v8+1 with z 1.75 (1356>0.15 and +596==1 sets 2416=0.25) or 1.5",
        test: "r634kz_4ff6b0_gauge",
    },
    R634KzFn {
        name: "sub_4F73B0",
        ea: 0x004F73B0,
        size: 880,
        sha256: "9902234c1e0aa3ae8505af3d7f9baa203413ee8ceaca1ffb26bb4dd41e5fed45",
        fnv64: 0xA247E7677B8EB818,
        semantic: "race load sequence: cumulative 5BCEFC..5BCF2C (0.25,0.25,0.5,1,20,1,35,1,1,2,19,10,9) pushed through 4E7B80 at 11 checkpoints; 469170(13,1), 487840 -> 5BEF98, 51A710, 519890, 51A080, 46D6E0(0,0), 4E79B0, 4CE5E0, 4C6620, 552110, 4C6C30, 4F7340 between; 82581C!=0, 539CF0/444220/520F20 !=0 -> return 1; else 0",
        test: "r634kz_4f73b0_load",
    },
    R634KzFn {
        name: "sub_487180",
        ea: 0x00487180,
        size: 882,
        sha256: "5a4972994c90a60b44e7aa62f15668ce47932a72e9e1c852f8d34d870e51a109",
        fnv64: 0x0745EBD6CD088B18,
        semantic: "loading screen: 7274E0<800 -> last=7274DC, advance clamp(6*(9E6D54-last),2,15), cur=min(cur+advance,800); if 7274E8+15<time or word96==0: 7274E8+=15, slot 7274E4=(+1)%4, 'glb%d' + list 'rg%02d' (map i<7?7-i:i+1) up to v12=14 or 15*7274E0/400; then 5B7734=14*(7274E0-400)/400 remapped, 'gl%02d' when changed; returns 5B7734",
        test: "r634kz_487180_loading",
    },
    R634KzFn {
        name: "sub_4458B0",
        ea: 0x004458B0,
        size: 883,
        sha256: "8d287271f76699525a153bb204bb4630ba8749dbb7b2b961ad23cb550e6b9a81",
        fnv64: 0x2AEECC3823BF4C5C,
        semantic: "track setup: 444700/445440 + memset; for i<7C4D44=8: offset = 5BCEFC..5BCF10 (sum 23) + (2*i or 2*i+1)*5BCF14/(2*count), 4E7B80, 4F7340, 4456E0(7C4D64+112*i), 444420(661D98+693*i), 445090(661A88[i],66CAD8+1124*i,i); mode4 & !7C4BE4 copies 80+40 B; mode1: 661D08=661D10=661A88[0], 661D0C=661D14=661A8C(0x66286C); else 661D08=661D10=661A88[7C4D24], 661D0C=661D14=0",
        test: "r634kz_4458b0_track_setup",
    },
    R634KzFn {
        name: "sub_521B00",
        ea: 0x00521B00,
        size: 889,
        sha256: "f5dfa1ff5b57d88ce7460a101c2a8764db0b2e4a3148a9fca4340e6a0b94879e",
        fnv64: 0xFA39D06395DF58DC,
        semantic: "3D entry append: a8 clamp 1..15; template 5E062C+1512*a7 copied into 867504+13844*a7 when slot empty; two 2D distance gates vs 59ED05=100; 8 s16 offsets (coord-center)*59ED09=256 for two points + inset 5BEE54=0.075 corners; vertex at 20+24*count, meta at 12820+2*count, mode byte at 12308+count (hi nibble=v8, lo nibble=2 if a6==2 else rand&1); count=(count+1)%512, used++ until 512",
        test: "r634kz_521b00_append",
    },
    R634KzFn {
        name: "sub_5588C0",
        ea: 0x005588C0,
        size: 893,
        sha256: "08a8f3cb74f8398a3624f09ecabc1f937d56868b8fecafa4d459f2fe8e216c1e",
        fnv64: 0x622599C7848D5E38,
        semantic: "TCP accept loop: byte75=1, while !byte74: drop conn when agent says 0 or 9E6D54>+52; fd_sets with listen +24 or client +76/+56; timeout 25000 us; select; accept -> +28, +52=4*5C397C+clock; +56 writable -> +40=1, except -> +40=0 and clear slot; per-connection 558680/5587B0/Unlock; byte75=0",
        test: "r634kz_5588c0_accept",
    },
    R634KzFn {
        name: "sub_53CC00",
        ea: 0x0053CC00,
        size: 894,
        sha256: "19edc09943c25fe300cb555c9fa5a12274d2aabe299ba12b0ed064425a43ae9c",
        fnv64: 0x5A5DCA9661757619,
        semantic: "scoreboard row append: rows at 8AF2D0, ++row[70] when selected; row[71]<8; gates row[69] vs *(v8+4), row[68] vs a2; color = selected&&hl?0xFF908080 : current||selected?0xFFFFFFFF : 0xFF28B4D7; fill color = B?0xFF73C8FF:A, num color B?0xFF00000C:0xFFC8C8C8; text at offsets [4]+8AF538+4, [10], [16] u8+36, [22] v9[10], [34] sum(11..13), [28] mode 7C4BF4 1->11,2->12,else 13; store id at row[60+idx]; ++row[71]; finish when last or full",
        test: "r634kz_53cc00_row",
    },
    R634KzFn {
        name: "sub_55D2D0",
        ea: 0x0055D2D0,
        size: 895,
        sha256: "835c4a409b6605f33b100137551e1f4368be71d5f122b6cdae8bb680336fc77f",
        fnv64: 0xDC8A8B655400EF56,
        semantic: "network worker per slot: 104-byte slot at 9EDAF0; busy=1; while 5C5DAC==0: 56DFD0 next request, drop when byte17>+100; switch req+8: 0 option flags (byte36 bit0 -> (5,1); bits1/2 -> 3/19 and |0x20; bits3/4/5 -> 0x800/0x100/0x200), 2 5677A0+567440, 3 5677A0+567610, 4 567300, 5 567B50, 6 55D160(...,5,1)+567900, 7 566F70, 8 timeout=0, 9 55D160(+20,2053,1)+plib_free, 10 56E120; failure byte16=-2 and timeout=546BA0, success byte16=1; callback +32 and byte12|=8",
        test: "r634kz_55d2d0_worker",
    },
    R634KzFn {
        name: "sub_45AE10",
        ea: 0x0045AE10,
        size: 900,
        sha256: "f61d64e15b19835c396d8fc3fbc51f376132b3e7f4d3fb1c1107e20d66b7694e",
        fnv64: 0xDED0283900333426,
        semantic: "collision response: 546FE0(a3, basis); rotate three points (a1+5,a1+22 and a2[0..2]) by basis; 5470C0 scale; subtract v*scale then clamp component |v|>5B0980=22 by 0.958 (z by 0.975 when scale>0.9), add back; write rotated back through a1[13..21]",
        test: "r634kz_45ae10_response",
    },
    R634KzFn {
        name: "sub_500AD0",
        ea: 0x00500AD0,
        size: 903,
        sha256: "7487bd0c31865fbb7af9e317ffa09b050dd2673e6dbaf81c74ec187147e8ce06",
        fnv64: 0x4243681D395409A5,
        semantic: "AI throttle/build: mag=hypot(a2+1C,a2+24); 59BCAC=0.15 slope gate, ratio 1.5/2.0 for modes 1/2; 0.95-0.25*x clamped min 0.5, 0.7 for classic/modes 1/2; blend a2+2C by (a2+2C + mag - base)*factor; boost gate byte1107==2 & speed>=0.95 & charge>=0.85 & int(*(1140)+376)*0.85 >= a1+1248; scale a2+1C and a2+24 (0.5*ratio when 7C4CD0==0) ; clamp a2+2C to a1+544; 1252==1 restores float",
        test: "r634kz_500ad0_drive",
    },
    R634KzFn {
        name: "sub_45C960",
        ea: 0x0045C960,
        size: 908,
        sha256: "a6bcaa7897664213e7ece4a722ffe8853e05e3e43ca15cc9d520e1c60cb41523",
        fnv64: 0xD22DFCA1D1002482,
        semantic: "separation test: 9 rand values into 6813D0..F0; *a2[36..38] into 6813F4..414, *a1[36..38] into 681418..438; loop 4: diffs a2[2..4]-a1[2..4], 6 rand values, 45BC80 -> 0 break, 3 -> 45C320(a,b,0), 4 -> 45C320(a,b,1), 45C790(a,b,diff) returned",
        test: "r634kz_45c960_line_test",
    },
    R634KzFn {
        name: "sub_563DC8",
        ea: 0x00563DC8,
        size: 908,
        sha256: "2bcca9377c0f607570d12cfd83603292f76f5c76a1cc0e383732d111ac0be7da",
        fnv64: 0x5651B9CD93196FB2,
        semantic: "sound entry: pack a3+4..7 >>24; 563D2C; clamp v31 0..127; index 564B1C(v27,a2+44); table 9EF3B8[25*idx]; +51 byte, +/-100*(word28-a5)+a7, +579530; v11[7]=(a3+5>>24)<<16, v11[9]=(a2+112)<<16, v11[10]=max(dword[ptr],0x7fffffff), v11[8]=((dword[ptr+4]<<16)-v11[9])/v11[10]; byte44=a6*clamp(v16,-128..127)/127; other fields; 579560 result",
        test: "r634kz_563dc8_voice",
    },
    R634KzFn {
        name: "sub_4A40D0",
        ea: 0x004A40D0,
        size: 917,
        sha256: "ebcb97c56c4c85e7916b190b3417909c578e549e74baad7180457a328b3a2975",
        fnv64: 0xA6BE51F1D68CFB35,
        semantic: "race end/placement: mode 7C4BEC==0; scan 661A64 racers state 684 in 2..5; if all or 853B3C!=0: 7C4CA0==1 -> limit=853B5C-853B64+2, if 853B60-853B64>=limit state=4 v14=6 else state=6 v14=7, apply to 661A7C; 74140C=1; 661A80 -> 7 if 661C88[0] state 6 or (3 && 676==1) else 6; else 661A84 -> 2, 3 if 661CC8[0] state 6 else if !7C4CA0 and no state-3 racers -> 3 and set 661C48 states 7; lap record table 7C4830+380*v0+20*7C4CE4 vs 7C4CA0, 472920",
        test: "r634kz_4a40d0_finish",
    },
    R634KzFn {
        name: "sub_51E5F0",
        ea: 0x0051E5F0,
        size: 919,
        sha256: "f195db9864bd3b63d403806b57776c02afc3384c4e0c804d26acd91dc82e3382",
        fnv64: 0xEA2318DA22BDDB19,
        semantic: "HUD panel: 519FA0(853A90,&v1,&v3,&v2,&v4); v6=32*v4/960, v7=21*v3/640, v8=16*v3/640, v5=(3*v3+320)/640; v1+=v3/20, v2+=v4/20+v6, v3=18*v3/20, v4=18*v4/20; 5 quads 51DC70 colors 0x3F10063F/0x20000000/0x20FFFFFF; 3 textured quads 51E030 UV (0.26171875..0.51171875, 0.703125..0.83203125) with 7CB094",
        test: "r634kz_51e5f0_panel",
    },
    R634KzFn {
        name: "sub_4A3430",
        ea: 0x004A3430,
        size: 921,
        sha256: "f3675513a0eac91faeb2bb4f7dc9a13e425285a462a5e223995a2d36b05b5345",
        fnv64: 0x81A38BF1F0653018,
        semantic: "race HUD score: 4A4C50(0,7C4D24); if 82651C==2: mode0 i=result[169]-1 in 0..7 -> 7C4BD8=5B8808[8*v4+i] (v4 from 7C4D54/7C4D10); mode1 +=5B8868[8*v5+i] with 5B9E18[42*7C4C9C] and 5B88C8[8*v5+i]; mode2: 5B8928; 7C4BDC==0 -> 85356C=2, 7C4BDC=1, 7C4BD8>0x7fff &=0x7fff, 853570=7C4BD8, 517360",
        test: "r634kz_4a3430_score",
    },
    R634KzFn {
        name: "sub_558C40",
        ea: 0x00558C40,
        size: 931,
        sha256: "cbdefe320487acb1a232a1ab4792574011cdcfcc6e7fcdf85215aff06d0551c2",
        fnv64: 0x996072E472E8766D,
        semantic: "TCP client connect state machine: allocate 'TCPDATA' block (WSAData.iMaxUdpDg-2 or 1024); +20=block; while connecting: cached peer +80 miss -> socket 5584D0, connect, WSAEWOULDBLOCK 10035 -> poll up to 1000 ms, +40 set; error filter keeps retry for 0x271E/10022/0x273F..0x2743/10056/0x274D/0x2750/0x2751, else abort; cached +76..+72 copied and +40=1; returns +40",
        test: "r634kz_558c40_connect",
    },
    R634KzFn {
        name: "sub_55C0A0",
        ea: 0x0055C0A0,
        size: 932,
        sha256: "f094ad016ac4f29d31bbc6e86a193bbc9958146bf77cf5426fa3622bd2d450cc",
        fnv64: 0x18F346291ADB15D3,
        semantic: "player profile select: if 9ED650==0 55C450; a1 in 0..9ED658-1 copies 20-byte record 9ED660+20*a1 (v3[0],v3[1],byte19,sub_56AD10->dword12) and maps record bytes 12/13 into flag dword16: bits 2,4,8,16,0x800 then when bit4 clear 32 (13&4),64 (12&0x40),128 (12&0x80),256 (13&1),512 (13&2),1024 (12&0x20); out-of-range -1 with byte_9EDAB1==0: defaults 9ED664=640,9ED668=480,9EDAB0,5C44C5=120 and bits from 9EDAB6/B3/B7/B4; returns 0/1",
        test: "r634kz_55c0a0_profile",
    },
    R634KzFn {
        name: "sub_4DC260",
        ea: 0x004DC260,
        size: 936,
        sha256: "5006ff82377ad2426d651807765c0fe12a8514cb1213906a6f775ec6ff5a042a",
        fnv64: 0x179A3457FA900C6B,
        semantic: "map polyline build: clamp 7C3DB0/7C3E10/7C3E70 to [1,4]; 4EC610; loop 65A9D0=1087 points stride 84 at 64F1A4, step 1087>>7=8 -> 136 points + closing point = 137 (81153C), x,y at 810D3C/810D40, bbox min/max; 811544=-(maxx+minx)*0.5, 811548=0.5*-(maxy+miny); normalize by max r^2 (811540=1/v16); 16 colors 7C4D8C stride 112 (alpha*4 clamp 24..255) -> 81A590 = 0xFF000000|v9<<16|v10<<8|v11",
        test: "r634kz_4dc260_map",
    },
    R634KzFn {
        name: "sub_448870",
        ea: 0x00448870,
        size: 941,
        sha256: "acb743a5705959719f8aeb2bca14d80fffe8f22d10b8c99648ddb846d5932627",
        fnv64: 0x11E74D4C716A812F,
        semantic: "opponent selector: 41CCE0/41CC00; scan 661A60 racers skipping self and byte+4==0, accept race slot +1476==v29 or v29+-1, compare 248 slot to v28 with wrap 65A9D0; scan 5E05B0=12 objects 5CF3B0+548*i: field+62 and 41CCE0(field+62,+416) near v29, compare v28/+-1 with wrap; candidate pos = 64F1A4+84*v28 base + 24..32*a5 + 36..44*a3; 439830; visible when flags byte+8: !0x40,!0x80,low5!=0,!=0xE and distance 59311D=0.8",
        test: "r634kz_448870_select",
    },
];

pub type R634KzObs = crate::common::ObsRow;

#[rustfmt::skip]
pub const R634KZ_OBS: [R634KzObs; 315] = [
    crate::obs_row!("4980C0.mode", 0x007C4BEC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t370", 0x0072B370, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t378", 0x0072B378, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t380", 0x0072B380, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t388", 0x0072B388, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t390", 0x0072B390, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t398", 0x0072B398, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t3a0", 0x0072B3A0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t3a8", 0x0072B3A8, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t3b0", 0x0072B3B0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t3b8", 0x0072B3B8, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t3c0", 0x0072B3C0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t3c8", 0x0072B3C8, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4980C0.t3d0", 0x0072B3D0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("426C70.mode", 0x007C4BEC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("48EBA0.type0", 0x005B669C, [11, 11, 11, 11, 11, 11, 11]),
    crate::obs_row!("48EBA0.type1", 0x005B66AC, [1, 1, 1, 1, 1, 1, 1]),
    crate::obs_row!("48EBA0.type2", 0x005B66BC, [1, 1, 1, 1, 1, 1, 1]),
    crate::obs_row!("48EBA0.type3", 0x005B66CC, [1, 1, 1, 1, 1, 1, 1]),
    crate::obs_row!("48EBA0.dst0", 0x005B66A0, [6871868, 6871868, 6871868, 6871868, 6871868, 6871868, 6871868]),
    crate::obs_row!("48EBA0.dst1", 0x005B66B0, [6871872, 6871872, 6871872, 6871872, 6871872, 6871872, 6871872]),
    crate::obs_row!("48EBA0.dst2", 0x005B66C0, [6871874, 6871874, 6871874, 6871874, 6871874, 6871874, 6871874]),
    crate::obs_row!("48EBA0.dst3", 0x005B66D0, [6871876, 6871876, 6871876, 6871876, 6871876, 6871876, 6871876]),
    crate::obs_row!("48EBA0.len", 0x0068DB34, [4, 4, 4, 4, 4, 6, 4]),
    crate::obs_row!("48EBA0.len70", 0x0068DC4C, [6, 6, 6, 6, 6, 6, 6]),
    crate::obs_row!("48EBA0.names", 0x005C09A8, [5896434, 5896434, 5896434, 5896434, 5896434, 5896434, 5896434]),
    crate::obs_row!("48EBA0.name0.0", 0x0059F8F2, [2019906667, 2019906667, 2019906667, 2019906667, 2019906667, 2019906667, 2019906667]),
    crate::obs_row!("48EBA0.name0.1", 0x0059F8F6, [1635013492, 1635013492, 1635013492, 1635013492, 1635013492, 1635013492, 1635013492]),
    crate::obs_row!("48EBA0.name0.2", 0x0059F8FA, [1852404850, 1852404850, 1852404850, 1852404850, 1852404850, 1852404850, 1852404850]),
    crate::obs_row!("48EBA0.name0.3", 0x0059F8FE, [1684949351, 1684949351, 1684949351, 1684949351, 1684949351, 1684949351, 1684949351]),
    crate::obs_row!("48EBA0.name0.4", 0x0059F902, [1795192933, 1795192933, 1795192933, 1795192933, 1795192933, 1795192933, 1795192933]),
    crate::obs_row!("48EBA0.str0.0", 0x0059585F, [7929976, 7929976, 7929976, 7929976, 7929976, 7929976, 7929976]),
    crate::obs_row!("48EBA0.str0.1", 0x00595863, [1869181552, 1869181552, 1869181552, 1869181552, 1869181552, 1869181552, 1869181552]),
    crate::obs_row!("48EBA0.str0.2", 0x00595867, [2037672306, 2037672306, 2037672306, 2037672306, 2037672306, 2037672306, 2037672306]),
    crate::obs_row!("4DF090.w0", 0x0081AAC0, [8323073, 8323073, 8323073, 8323073, 8323073, 0, 8323073]),
    crate::obs_row!("4DF090.w1", 0x0081AAC4, [8453889, 8453889, 8453889, 8453889, 8453889, 0, 8453889]),
    crate::obs_row!("4DF090.w2", 0x0081AAC8, [25100289, 25100289, 25100289, 25100289, 25100289, 0, 25100289]),
    crate::obs_row!("4DF090.w3", 0x0081AACC, [25231105, 25231105, 25231105, 25231105, 25231105, 0, 25231105]),
    crate::obs_row!("4DF090.w4", 0x0081AAD0, [2, 2, 2, 2, 2, 0, 2]),
    crate::obs_row!("4DF090.w5", 0x0081AAD4, [1026, 1026, 1026, 1026, 1026, 0, 1026]),
    crate::obs_row!("4DF090.w6", 0x0081AAD8, [1308635396, 1308635396, 1308635396, 1308635396, 1308635396, 0, 1308635396]),
    crate::obs_row!("4DF090.w7", 0x0081AADC, [1282, 1282, 1282, 1282, 1282, 0, 1282]),
    crate::obs_row!("4DF090.w13", 0x0081AAF4, [1241523204, 1241523204, 1241523204, 1241523204, 1241523204, 0, 1241523204]),
    crate::obs_row!("4DF090.index", 0x0081A9B8, [291, 269, 269, 410, 410, 0, 310]),
    crate::obs_row!("4DF090.first", 0x0081A8A0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4DF090.out", 0x0081AC38, [0, 0, 0, 0, 117440512, 0, 0]),
    crate::obs_row!("4DF090.slot", 0x0081AAC0, [8323073, 8323073, 8323073, 8323073, 8323073, 0, 8323073]),
    crate::obs_row!("4DF090.slot4", 0x0081AAD0, [2, 2, 2, 2, 2, 0, 2]),
    crate::obs_row!("4DF090.mode", 0x007C4BEC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("5286B0.tick", 0x00853B5C, [559, 466, 468, 669, 674, 0, 470]),
    crate::obs_row!("5286B0.table", 0x0087F76C, [13, 59, 58, 56, 53, 0, 57]),
    crate::obs_row!("5286B0.mode", 0x007C4BEC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("5286B0.c25.lo", 0x0059EF8D, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("5286B0.c25.hi", 0x0059EF91, [1070596096, 1070596096, 1070596096, 1070596096, 1070596096, 1070596096, 1070596096]),
    crate::obs_row!("5286B0.cm25.lo", 0x0059EF95, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("5286B0.cm25.hi", 0x0059EF99, [3218079744, 3218079744, 3218079744, 3218079744, 3218079744, 3218079744, 3218079744]),
    crate::obs_row!("5286B0.two_pi", 0x0059EF9D, [1086918619, 1086918619, 1086918619, 1086918619, 1086918619, 1086918619, 1086918619]),
    crate::obs_row!("5286B0.dt.lo", 0x0059EFA5, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("5286B0.dt.hi", 0x0059EFA9, [1066401792, 1066401792, 1066401792, 1066401792, 1066401792, 1066401792, 1066401792]),
    crate::obs_row!("4FF6B0.spd0", 0x005C0820, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4FF6B0.spd1", 0x005C0824, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4FF6B0.spd2", 0x005C0828, [1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912]),
    crate::obs_row!("4FF6B0.spd3", 0x005C082C, [1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773]),
    crate::obs_row!("4FF6B0.spd4", 0x005C0830, [1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672]),
    crate::obs_row!("4FF6B0.spd5", 0x005C0834, [1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773]),
    crate::obs_row!("4FF6B0.spd6", 0x005C0838, [1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912]),
    crate::obs_row!("4FF6B0.spd7", 0x005C083C, [1064514355, 1064514355, 1064514355, 1064514355, 1064514355, 1064514355, 1064514355]),
    crate::obs_row!("4FF6B0.spd8", 0x005C0840, [1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912]),
    crate::obs_row!("4FF6B0.spd9", 0x005C0844, [1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912]),
    crate::obs_row!("4FF6B0.spd10", 0x005C0848, [1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672]),
    crate::obs_row!("4FF6B0.spd11", 0x005C084C, [1064514355, 1064514355, 1064514355, 1064514355, 1064514355, 1064514355, 1064514355]),
    crate::obs_row!("4FF6B0.spd12", 0x005C0850, [1064514355, 1064514355, 1064514355, 1064514355, 1064514355, 1064514355, 1064514355]),
    crate::obs_row!("4FF6B0.spd13", 0x005C0854, [1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773]),
    crate::obs_row!("4FF6B0.spd14", 0x005C0858, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4FF6B0.spd15", 0x005C085C, [1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912]),
    crate::obs_row!("4FF6B0.spd16", 0x005C0860, [1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672]),
    crate::obs_row!("4FF6B0.spd17", 0x005C0864, [1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672]),
    crate::obs_row!("4FF6B0.spd18", 0x005C0868, [1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773]),
    crate::obs_row!("4FF6B0.spd19", 0x005C086C, [1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773]),
    crate::obs_row!("4FF6B0.spd20", 0x005C0870, [1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773]),
    crate::obs_row!("4FF6B0.spd21", 0x005C0874, [1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773]),
    crate::obs_row!("4FF6B0.spd22", 0x005C0878, [1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773]),
    crate::obs_row!("4FF6B0.spd23", 0x005C087C, [1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773, 1061997773]),
    crate::obs_row!("4FF6B0.spd24", 0x005C0880, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4FF6B0.spd25", 0x005C0884, [1063172178, 1063172178, 1063172178, 1063172178, 1063172178, 1063172178, 1063172178]),
    crate::obs_row!("4FF6B0.spd26", 0x005C0888, [1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912]),
    crate::obs_row!("4FF6B0.spd27", 0x005C088C, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4FF6B0.spd28", 0x005C0890, [1063172178, 1063172178, 1063172178, 1063172178, 1063172178, 1063172178, 1063172178]),
    crate::obs_row!("4FF6B0.spd29", 0x005C0894, [1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912]),
    crate::obs_row!("4FF6B0.spd30", 0x005C0898, [1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912, 1061158912]),
    crate::obs_row!("4FF6B0.spd31", 0x005C089C, [1059523133, 1059523133, 1059523133, 1059523133, 1059523133, 1059523133, 1059523133]),
    crate::obs_row!("4FF6B0.half", 0x0059BC00, [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]),
    crate::obs_row!("4FF6B0.qtr.lo", 0x0059BC08, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4FF6B0.qtr.hi", 0x0059BC0C, [1070596096, 1070596096, 1070596096, 1070596096, 1070596096, 1070596096, 1070596096]),
    crate::obs_row!("4FF6B0.mode2.lo", 0x0059BC10, [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378]),
    crate::obs_row!("4FF6B0.mode2.hi", 0x0059BC14, [1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817]),
    crate::obs_row!("4FF6B0.mode1.lo", 0x0059BC18, [3435973837, 3435973837, 3435973837, 3435973837, 3435973837, 3435973837, 3435973837]),
    crate::obs_row!("4FF6B0.mode1.hi", 0x0059BC1C, [1072483532, 1072483532, 1072483532, 1072483532, 1072483532, 1072483532, 1072483532]),
    crate::obs_row!("4FF6B0.boost", 0x0059BC20, [1068792545, 1068792545, 1068792545, 1068792545, 1068792545, 1068792545, 1068792545]),
    crate::obs_row!("4FF6B0.clamp10", 0x0059BC24, [1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 1092616192]),
    crate::obs_row!("4FF6B0.z175", 0x0059BC28, [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672]),
    crate::obs_row!("4FF6B0.z15", 0x0059BC2C, [1069547520, 1069547520, 1069547520, 1069547520, 1069547520, 1069547520, 1069547520]),
    crate::obs_row!("4FF6B0.cd0", 0x007C4CD0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4FF6B0.d30", 0x007C4D30, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4F73B0.s0", 0x005BCEFC, [1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000]),
    crate::obs_row!("4F73B0.s1", 0x005BCF00, [1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000]),
    crate::obs_row!("4F73B0.s2", 0x005BCF04, [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]),
    crate::obs_row!("4F73B0.s3", 0x005BCF08, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4F73B0.s4", 0x005BCF0C, [1101004800, 1101004800, 1101004800, 1101004800, 1101004800, 1101004800, 1101004800]),
    crate::obs_row!("4F73B0.s5", 0x005BCF10, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4F73B0.s6", 0x005BCF14, [1108082688, 1108082688, 1108082688, 1108082688, 1108082688, 1108082688, 1108082688]),
    crate::obs_row!("4F73B0.s7", 0x005BCF18, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4F73B0.s8", 0x005BCF1C, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4F73B0.s9", 0x005BCF20, [1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824]),
    crate::obs_row!("4F73B0.s10", 0x005BCF24, [1100480512, 1100480512, 1100480512, 1100480512, 1100480512, 1100480512, 1100480512]),
    crate::obs_row!("4F73B0.s11", 0x005BCF28, [1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 1092616192]),
    crate::obs_row!("4F73B0.s12", 0x005BCF2C, [1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616]),
    crate::obs_row!("4F73B0.stage", 0x0082581C, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("487180.now", 0x009E6D54, [4066, 3960, 3962, 4527, 4527, 2328, 5712]),
    crate::obs_row!("487180.cur", 0x007274E0, [800, 800, 800, 800, 800, 96, 800]),
    crate::obs_row!("487180.last", 0x007274DC, [1413, 1381, 1398, 1385, 1391, 2327, 3396]),
    crate::obs_row!("487180.ticks", 0x007274E8, [1931, 1901, 1910, 1905, 1912, 2326, 3461]),
    crate::obs_row!("487180.slot", 0x007274E4, [3, 2, 3, 2, 3, 3, 1]),
    crate::obs_row!("487180.prev", 0x005B7738, [14, 14, 14, 14, 14, 4294967295, 14]),
    crate::obs_row!("487180.idx", 0x005B7734, [14, 14, 14, 14, 14, 14, 14]),
    crate::obs_row!("487180.glb.0", 0x005964CE, [627207271, 627207271, 627207271, 627207271, 627207271, 627207271, 627207271]),
    crate::obs_row!("487180.glb.1", 0x005964D2, [1735524452, 1735524452, 1735524452, 1735524452, 1735524452, 1735524452, 1735524452]),
    crate::obs_row!("487180.rg.0", 0x005964D4, [807757682, 807757682, 807757682, 807757682, 807757682, 807757682, 807757682]),
    crate::obs_row!("487180.rg.1", 0x005964D8, [1728078898, 1728078898, 1728078898, 1728078898, 1728078898, 1728078898, 1728078898]),
    crate::obs_row!("487180.gl.0", 0x005964DB, [807758951, 807758951, 807758951, 807758951, 807758951, 807758951, 807758951]),
    crate::obs_row!("487180.gl.1", 0x005964DF, [620782642, 620782642, 620782642, 620782642, 620782642, 620782642, 620782642]),
    crate::obs_row!("487180.amf.0", 0x005963C5, [1028017473, 1028017473, 1028017473, 1028017473, 1028017473, 1028017473, 1028017473]),
    crate::obs_row!("487180.amf.1", 0x005963C9, [622879781, 622879781, 622879781, 622879781, 622879781, 622879781, 622879781]),
    crate::obs_row!("487180.amf.2", 0x005963CD, [1680156787, 1680156787, 1680156787, 1680156787, 1680156787, 1680156787, 1680156787]),
    crate::obs_row!("487180.amf.3", 0x005963D1, [8233, 8233, 8233, 8233, 8233, 8233, 8233]),
    crate::obs_row!("4458B0.count", 0x007C4D44, [8, 8, 8, 8, 8, 8, 8]),
    crate::obs_row!("4458B0.mode", 0x007C4BF4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4458B0.not4", 0x007C4BE4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4458B0.sel", 0x007C4D24, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4458B0.classic", 0x007C4BEC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4458B0.p08", 0x00661D08, [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248]),
    crate::obs_row!("4458B0.p0c", 0x00661D0C, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4458B0.p10", 0x00661D10, [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248]),
    crate::obs_row!("4458B0.p14", 0x00661D14, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4458B0.first", 0x00661A88, [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248]),
    crate::obs_row!("4458B0.second", 0x00661A8C, [6695020, 6695020, 6695020, 6695020, 6695020, 0, 6695020]),
    crate::obs_row!("4458B0.st0", 0x005BCEFC, [1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000]),
    crate::obs_row!("4458B0.st1", 0x005BCF00, [1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000]),
    crate::obs_row!("4458B0.st2", 0x005BCF04, [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]),
    crate::obs_row!("4458B0.st3", 0x005BCF08, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4458B0.st4", 0x005BCF0C, [1101004800, 1101004800, 1101004800, 1101004800, 1101004800, 1101004800, 1101004800]),
    crate::obs_row!("4458B0.st5", 0x005BCF10, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4458B0.st6", 0x005BCF14, [1108082688, 1108082688, 1108082688, 1108082688, 1108082688, 1108082688, 1108082688]),
    crate::obs_row!("521B00.table", 0x00867504, [102248312, 58699544, 59421352, 58797944, 58694112, 0, 58175256]),
    crate::obs_row!("521B00.tpl0", 0x005E062C, [1095761920, 1095761920, 1095761920, 1095761920, 1095761920, 0, 1095761920]),
    crate::obs_row!("521B00.tpl1", 0x005E0630, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216]),
    crate::obs_row!("521B00.tpl2", 0x005E0634, [3235905536, 3235905536, 3235905536, 3235905536, 3235905536, 0, 3235905536]),
    crate::obs_row!("521B00.tpl3", 0x005E0638, [1112252856, 1112252856, 1112252856, 1112252856, 1112252856, 0, 1112252856]),
    crate::obs_row!("521B00.tpl4", 0x005E063C, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216]),
    crate::obs_row!("521B00.tpl5", 0x005E0640, [1119060418, 1119060418, 1119060418, 1119060418, 1119060418, 0, 1119060418]),
    crate::obs_row!("521B00.inset", 0x005BEE54, [1033476506, 1033476506, 1033476506, 1033476506, 1033476506, 1033476506, 1033476506]),
    crate::obs_row!("521B00.radius", 0x0059ED05, [1120403456, 1120403456, 1120403456, 1120403456, 1120403456, 1120403456, 1120403456]),
    crate::obs_row!("521B00.scale", 0x0059ED09, [1132462080, 1132462080, 1132462080, 1132462080, 1132462080, 1132462080, 1132462080]),
    crate::obs_row!("5588C0.rate", 0x005C397C, [128, 128, 128, 128, 128, 128, 128]),
    crate::obs_row!("5588C0.now", 0x009E6D54, [4066, 3960, 3962, 4527, 4527, 2328, 5712]),
    crate::obs_row!("5588C0.lock", 0x005C3A24, [11800544, 2035680, 2035680, 42930144, 2035680, 11014112, 2035680]),
    crate::obs_row!("5588C0.data.0", 0x005AA2B0, [1146110804, 1146110804, 1146110804, 1146110804, 1146110804, 1146110804, 1146110804]),
    crate::obs_row!("5588C0.data.1", 0x005AA2B4, [4281409, 4281409, 4281409, 4281409, 4281409, 4281409, 4281409]),
    crate::obs_row!("53CC00.rows", 0x008AF2D0, [153071880, 109490440, 110211336, 109621512, 109490440, 109490440, 108966152]),
    crate::obs_row!("53CC00.table", 0x008AF424, [123, 123, 123, 123, 123, 123, 123]),
    crate::obs_row!("53CC00.hl", 0x008287C0, [8, 8, 8, 8, 8, 8, 8]),
    crate::obs_row!("53CC00.cur", 0x008AF53C, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("53CC00.dy", 0x008AF538, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("53CC00.lastrow", 0x008AF554, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("53CC00.list", 0x008AF08C, [9105544, 9105544, 9105544, 9105544, 9105544, 9105544, 9105544]),
    crate::obs_row!("53CC00.rowsbase", 0x008AF090, [153072008, 109490568, 110211464, 109621640, 109490568, 109490568, 108966280]),
    crate::obs_row!("53CC00.mode", 0x007C4BF4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("55D2D0.slots", 0x009EDAF0, [465764352, 464912384, 464912384, 464977920, 464846848, 466288640, 419037184]),
    crate::obs_row!("55D2D0.stop", 0x005C5DAC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45AE10.c09.lo", 0x005938DD, [3435973837, 3435973837, 3435973837, 3435973837, 3435973837, 3435973837, 3435973837]),
    crate::obs_row!("45AE10.c09.hi", 0x005938E1, [1072483532, 1072483532, 1072483532, 1072483532, 1072483532, 1072483532, 1072483532]),
    crate::obs_row!("45AE10.c0975.lo", 0x005938E5, [858993459, 858993459, 858993459, 858993459, 858993459, 858993459, 858993459]),
    crate::obs_row!("45AE10.c0975.hi", 0x005938E9, [1072640819, 1072640819, 1072640819, 1072640819, 1072640819, 1072640819, 1072640819]),
    crate::obs_row!("45AE10.damp", 0x005B097C, [1064648573, 1064648573, 1064648573, 1064648573, 1064648573, 1064648573, 1064648573]),
    crate::obs_row!("45AE10.limit", 0x005B0980, [1102053376, 1102053376, 1102053376, 1102053376, 1102053376, 1102053376, 1102053376]),
    crate::obs_row!("500AD0.slope", 0x0059BCAC, [1041865114, 1041865114, 1041865114, 1041865114, 1041865114, 1041865114, 1041865114]),
    crate::obs_row!("500AD0.two", 0x0059BCB0, [1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824]),
    crate::obs_row!("500AD0.five", 0x0059BCB4, [1084227584, 1084227584, 1084227584, 1084227584, 1084227584, 1084227584, 1084227584]),
    crate::obs_row!("500AD0.mode1", 0x0059BCB8, [1069547520, 1069547520, 1069547520, 1069547520, 1069547520, 1069547520, 1069547520]),
    crate::obs_row!("500AD0.quarter", 0x0059BCBC, [1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000]),
    crate::obs_row!("500AD0.base95", 0x0059BCC0, [1064514355, 1064514355, 1064514355, 1064514355, 1064514355, 1064514355, 1064514355]),
    crate::obs_row!("500AD0.half", 0x0059BCC4, [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]),
    crate::obs_row!("500AD0.c85", 0x0059BCC8, [1062836634, 1062836634, 1062836634, 1062836634, 1062836634, 1062836634, 1062836634]),
    crate::obs_row!("500AD0.cd0", 0x007C4CD0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("500AD0.classic", 0x007C4BEC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("500AD0.mode", 0x007C4BF4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("500AD0.tick", 0x00853B5C, [559, 466, 468, 669, 674, 0, 470]),
    crate::obs_row!("45C960.r0", 0x006813D0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.r1", 0x006813D4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.r2", 0x006813D8, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.r3", 0x006813DC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.r4", 0x006813E0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.r5", 0x006813E4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.r6", 0x006813E8, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.r7", 0x006813EC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.r8", 0x006813F0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.q0", 0x0068143C, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.q1", 0x00681440, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.q2", 0x00681444, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.q3", 0x00681448, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.q4", 0x0068144C, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("45C960.q5", 0x00681450, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("563DC8.table", 0x009EF3B8, [1184, 1184, 1184, 1184, 1184, 32, 1184]),
    crate::obs_row!("563DC8.mul", 0x009F033C, [64, 64, 64, 64, 64, 0, 64]),
    crate::obs_row!("4A40D0.classic", 0x007C4BEC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A40D0.nracers", 0x00661A64, [8, 8, 8, 8, 8, 0, 8]),
    crate::obs_row!("4A40D0.flag3c", 0x00853B3C, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A40D0.flagca0", 0x007C4CA0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A40D0.has80", 0x00661A80, [1, 1, 1, 1, 1, 0, 1]),
    crate::obs_row!("4A40D0.has84", 0x00661A84, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A40D0.endcode", 0x0074140C, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A40D0.sel", 0x007C4CE4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A40D0.racers", 0x00661A88, [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248]),
    crate::obs_row!("4A40D0.list88", 0x00661C88, [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248]),
    crate::obs_row!("4A40D0.listc8", 0x00661CC8, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A40D0.tick", 0x00853B5C, [559, 466, 468, 669, 674, 0, 470]),
    crate::obs_row!("4A40D0.t60", 0x00853B60, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A40D0.t64", 0x00853B64, [512, 512, 512, 512, 512, 0, 512]),
    crate::obs_row!("51E5F0.rect", 0x00853A90, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("51E5F0.tex", 0x007CB094, [4316, 4316, 4316, 4316, 4316, 0, 4316]),
    crate::obs_row!("4A3430.sel", 0x007C4D24, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.gate", 0x0082651C, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.mode", 0x007C4BF4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.d54", 0x007C4D54, [7, 7, 7, 7, 7, 7, 7]),
    crate::obs_row!("4A3430.d10", 0x007C4D10, [1, 1, 1, 1, 1, 1, 1]),
    crate::obs_row!("4A3430.c9c", 0x007C4C9C, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.ce4", 0x007C4CE4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.n", 0x00741404, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.score", 0x007C4BD8, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.set", 0x007C4BDC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.bf8", 0x007C4BF8, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.cmp", 0x00689FBC, [22, 22, 22, 22, 22, 22, 22]),
    crate::obs_row!("4A3430.code", 0x0085356C, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.word", 0x00853570, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.rid", 0x005B9E18, [5, 5, 5, 5, 5, 5, 5]),
    crate::obs_row!("4A3430.t0_0", 0x005B8808, [10, 10, 10, 10, 10, 10, 10]),
    crate::obs_row!("4A3430.t0_1", 0x005B880C, [8, 8, 8, 8, 8, 8, 8]),
    crate::obs_row!("4A3430.t0_2", 0x005B8810, [6, 6, 6, 6, 6, 6, 6]),
    crate::obs_row!("4A3430.t0_3", 0x005B8814, [5, 5, 5, 5, 5, 5, 5]),
    crate::obs_row!("4A3430.t0_4", 0x005B8818, [4, 4, 4, 4, 4, 4, 4]),
    crate::obs_row!("4A3430.t0_5", 0x005B881C, [3, 3, 3, 3, 3, 3, 3]),
    crate::obs_row!("4A3430.t0_6", 0x005B8820, [2, 2, 2, 2, 2, 2, 2]),
    crate::obs_row!("4A3430.t0_7", 0x005B8824, [1, 1, 1, 1, 1, 1, 1]),
    crate::obs_row!("4A3430.t1_0", 0x005B8868, [10, 10, 10, 10, 10, 10, 10]),
    crate::obs_row!("4A3430.t1_1", 0x005B886C, [8, 8, 8, 8, 8, 8, 8]),
    crate::obs_row!("4A3430.t1_2", 0x005B8870, [6, 6, 6, 6, 6, 6, 6]),
    crate::obs_row!("4A3430.t1_3", 0x005B8874, [5, 5, 5, 5, 5, 5, 5]),
    crate::obs_row!("4A3430.t1_4", 0x005B8878, [4, 4, 4, 4, 4, 4, 4]),
    crate::obs_row!("4A3430.t1_5", 0x005B887C, [3, 3, 3, 3, 3, 3, 3]),
    crate::obs_row!("4A3430.t1_6", 0x005B8880, [2, 2, 2, 2, 2, 2, 2]),
    crate::obs_row!("4A3430.t1_7", 0x005B8884, [1, 1, 1, 1, 1, 1, 1]),
    crate::obs_row!("4A3430.t2_0", 0x005B88C8, [12, 12, 12, 12, 12, 12, 12]),
    crate::obs_row!("4A3430.t2_1", 0x005B88CC, [6, 6, 6, 6, 6, 6, 6]),
    crate::obs_row!("4A3430.t2_2", 0x005B88D0, [4, 4, 4, 4, 4, 4, 4]),
    crate::obs_row!("4A3430.t2_3", 0x005B88D4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.t2_4", 0x005B88D8, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.t2_5", 0x005B88DC, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.t2_6", 0x005B88E0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.t2_7", 0x005B88E4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("4A3430.t3_0", 0x005B8928, [1, 1, 1, 1, 1, 1, 1]),
    crate::obs_row!("4A3430.t3_1", 0x005B892C, [4, 4, 4, 4, 4, 4, 4]),
    crate::obs_row!("4A3430.t3_2", 0x005B8930, [8, 8, 8, 8, 8, 8, 8]),
    crate::obs_row!("4A3430.t3_3", 0x005B8934, [10, 10, 10, 10, 10, 10, 10]),
    crate::obs_row!("4A3430.t3_4", 0x005B8938, [20, 20, 20, 20, 20, 20, 20]),
    crate::obs_row!("4A3430.t3_5", 0x005B893C, [40, 40, 40, 40, 40, 40, 40]),
    crate::obs_row!("4A3430.t3_6", 0x005B8940, [60, 60, 60, 60, 60, 60, 60]),
    crate::obs_row!("4A3430.t3_7", 0x005B8944, [80, 80, 80, 80, 80, 80, 80]),
    crate::obs_row!("558C40.rate", 0x005C397C, [128, 128, 128, 128, 128, 128, 128]),
    crate::obs_row!("558C40.lock", 0x005C3A24, [11800544, 2035680, 2035680, 42930144, 2035680, 11014112, 2035680]),
    crate::obs_row!("558C40.obj", 0x005C3998, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("558C40.data.0", 0x005AA2B0, [1146110804, 1146110804, 1146110804, 1146110804, 1146110804, 1146110804, 1146110804]),
    crate::obs_row!("558C40.data.1", 0x005AA2B4, [4281409, 4281409, 4281409, 4281409, 4281409, 4281409, 4281409]),
    crate::obs_row!("55C0A0.inited", 0x009ED650, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("55C0A0.count", 0x009ED658, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("55C0A0.records", 0x009ED660, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("55C0A0.defw", 0x009ED664, [640, 640, 640, 640, 640, 640, 640]),
    crate::obs_row!("55C0A0.defh", 0x009ED668, [480, 480, 480, 480, 480, 480, 480]),
    crate::obs_row!("55C0A0.bb0", 0x009EDAB0, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("55C0A0.bb1", 0x009EDAB1, [1, 1, 1, 1, 1, 1, 1]),
    crate::obs_row!("55C0A0.bb3", 0x009EDAB3, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("55C0A0.bb4", 0x009EDAB4, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("55C0A0.bb6", 0x009EDAB6, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("55C0A0.bb7", 0x009EDAB7, [0, 0, 0, 0, 0, 0, 0]),
    crate::obs_row!("55C0A0.c44c5", 0x005C44C5, [120, 120, 120, 120, 120, 120, 120]),
    crate::obs_row!("4DC260.s0", 0x007C3DB0, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4DC260.s1", 0x007C3E10, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4DC260.s2", 0x007C3E70, [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]),
    crate::obs_row!("4DC260.count", 0x0065A9D0, [1087, 1087, 1087, 1087, 1087, 0, 1087]),
    crate::obs_row!("4DC260.pts", 0x0064F1A4, [96694316, 53112876, 53833772, 53243948, 53112876, 0, 52588588]),
    crate::obs_row!("4DC260.nout", 0x0081153C, [137, 137, 137, 137, 137, 0, 137]),
    crate::obs_row!("4DC260.x0", 0x00810D3C, [1061687501, 1061687501, 1061687501, 1061687501, 1061687501, 0, 1061687501]),
    crate::obs_row!("4DC260.y0", 0x00810D40, [1038809566, 1038809566, 1038809566, 1038809566, 1038809566, 0, 1038809566]),
    crate::obs_row!("4DC260.cx", 0x00811544, [1144305862, 1144305862, 1144305862, 1144305862, 1144305862, 0, 1144305862]),
    crate::obs_row!("4DC260.cy", 0x00811548, [1120939728, 1120939728, 1120939728, 1120939728, 1120939728, 0, 1120939728]),
    crate::obs_row!("4DC260.half", 0x00599C73, [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]),
    crate::obs_row!("4DC260.color", 0x0081A590, [4294048767, 4294048767, 4294048767, 4294048767, 4294048767, 0, 4294048767]),
    crate::obs_row!("4DC260.c0", 0x007C4D8C, [2161299398, 2161299398, 2161299398, 2161299398, 2161299398, 2161299398, 2161299398]),
    crate::obs_row!("448870.nracers", 0x00661A60, [8, 8, 8, 8, 8, 0, 8]),
    crate::obs_row!("448870.racers", 0x00661A88, [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248]),
    crate::obs_row!("448870.count", 0x0065A9D0, [1087, 1087, 1087, 1087, 1087, 0, 1087]),
    crate::obs_row!("448870.nobj", 0x005E05B0, [12, 12, 12, 12, 12, 0, 12]),
    crate::obs_row!("448870.objs", 0x005CF3B0, [4294967294, 4294967294, 4294967294, 4294967294, 4294967294, 0, 4294967294]),
    crate::obs_row!("448870.pts", 0x0064F1A4, [96694316, 53112876, 53833772, 53243948, 53112876, 0, 52588588]),
    crate::obs_row!("448870.dist.lo", 0x0059311D, [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378]),
    crate::obs_row!("448870.dist.hi", 0x00593121, [1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817]),
];

pub fn r634kz_obs(label: &str) -> [u32; 7] {
    for o in &R634KZ_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// 4980C0 -- channel slot cleanup
// ---------------------------------------------------------------------------

pub const R634KZ_4980C0_FLAG: u32 = 0x007C_4BEC;

pub fn r634kz_4980c0_slots(mode: u32) -> u32 {
    if mode == 1 {
        2
    } else {
        1
    }
}

/// Kind 0 clears `0x72B370/378/380` in the decompiled priority order.
/// Bits: 1 = 370, 2 = 378, 4 = 380.
pub fn r634kz_4980c0_clear0(a: bool, b: bool, c: bool) -> u8 {
    if b && a {
        0b011
    } else if c && a {
        0b101
    } else if c {
        0b100
    } else if b {
        0b010
    } else if a {
        0b001
    } else {
        0
    }
}

pub fn r634kz_4980c0_first(flags: &[bool]) -> Option<u32> {
    flags.iter().position(|v| *v).map(|i| i as u32)
}

// ---------------------------------------------------------------------------
// 426C70 -- time-trial respawn timer
// ---------------------------------------------------------------------------

pub const R634KZ_426C70_WINDOW: u32 = 0x1F40;
pub const R634KZ_426C70_LAP_LO: u32 = 0x1EC3;
pub const R634KZ_426C70_OPEN_LO: u32 = 0x1EAA;
pub const R634KZ_426C70_FALLBACK_LO: u32 = 0x1F0E;

pub fn r634kz_426c70_threshold(slot: u32) -> Option<u32> {
    if (49..=63).contains(&slot) || (578..=598).contains(&slot) {
        Some(R634KZ_426C70_LAP_LO)
    } else if (864..=879).contains(&slot)
        || slot <= 0xE
        || (387..=406).contains(&slot)
        || (763..=766).contains(&slot)
        || (778..=782).contains(&slot)
    {
        Some(R634KZ_426C70_OPEN_LO)
    } else {
        None
    }
}

pub fn r634kz_426c70_due(slot: u32, tick: u32) -> bool {
    match r634kz_426c70_threshold(slot) {
        Some(th) => tick % R634KZ_426C70_WINDOW > th,
        None => false,
    }
}

pub fn r634kz_426c70_retry_due(tick: u32) -> bool {
    tick % R634KZ_426C70_WINDOW > R634KZ_426C70_FALLBACK_LO
}

// ---------------------------------------------------------------------------
// 48EBA0 -- typed config apply
// ---------------------------------------------------------------------------

pub fn r634kz_48eba0_store_width(kind: u32) -> u32 {
    match kind {
        0 => 1,
        1 => 2,
        2 | 3 | 4 | 6 | 12 => 4,
        _ => 0,
    }
}

pub fn r634kz_48eba0_store(kind: u32, raw: u32) -> Option<u32> {
    match kind {
        0 => Some(raw & 0xFF),
        1 => Some(raw & 0xFFFF),
        2 | 3 | 4 | 12 => Some(raw),
        _ => None,
    }
}

/// `sscanf(s, "kEnum%d", &i) == 1`
pub fn r634kz_48eba0_parse_kenum(s: &str) -> Option<u32> {
    let rest = s.strip_prefix("kEnum")?;
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}

/// Linear strcmp scan over the 2363 names at `off_5C09A8`.
pub fn r634kz_48eba0_known(known: &[&str], s: &str) -> Option<usize> {
    known.iter().position(|x| *x == s)
}

// ---------------------------------------------------------------------------
// 4DF090 -- input mapping scan
// ---------------------------------------------------------------------------

/// 11 option gates: gates[0] sets 0x10, gates[1] sets 0x20, gates[2..10]
/// set the last matched state 1..9 (later matches overwrite).
pub fn r634kz_4df090_flags(gates: &[bool; 11], hits: &[bool; 11]) -> u8 {
    let mut flags = 0u8;
    let mut last = 0u8;
    for i in 0..11 {
        if gates[i] && hits[i] {
            if i == 0 {
                flags |= 0x10;
            } else if i == 1 {
                flags |= 0x20;
            } else {
                last = (i - 1) as u8;
            }
        }
    }
    flags | last
}

/// 32 bits packed MSB-first (`v2 >>= 1; if hit { v2 |= 0x80000000 }`).
pub fn r634kz_4df090_pack32(gates: &[bool; 32], hits: &[bool; 32]) -> u32 {
    let mut v = 0u32;
    for i in 0..32 {
        v >>= 1;
        if gates[i] && hits[i] {
            v |= 0x8000_0000;
        }
    }
    v
}

pub fn r634kz_4df090_ring_head(counter: u32) -> u32 {
    counter.wrapping_add(1) & 0x1F
}

// ---------------------------------------------------------------------------
// 5286B0 -- particle update
// ---------------------------------------------------------------------------

pub fn r634kz_5286b0_lifetime(count: u32, start: u32, speed: f32) -> f32 {
    ((count as i64 - start as i64) as f64 * speed as f64) as f32
}

/// Field 13 adjustment when `*(v9+64) != 0`: acceleration alignment clamped
/// around the dumped +-0.25 thresholds.
pub fn r634kz_5286b0_angle_sign(v: f32, alignment: f64, can_flip: bool) -> f32 {
    if !can_flip {
        return v;
    }
    if alignment > 0.25 {
        -v.abs()
    } else if alignment >= -0.25 {
        v
    } else {
        v.abs()
    }
}

pub fn r634kz_5286b0_integrate(pos: f32, vel: f32, dt: f32) -> f32 {
    pos + vel * dt
}

/// `byte83 -= (int)((double)u8_87 * v11)` (double multiply, truncate, 8-bit store).
pub fn r634kz_5286b0_fade_byte(base: u8, rate: u8, v11: f32) -> u8 {
    let dec = (rate as f64 * v11 as f64) as i32;
    base.wrapping_sub(dec as u8)
}

/// `--count; if byte83 == 0 count = 0; if (byte122 != 0 && count == 0) 527BC0`.
pub fn r634kz_5286b0_advance(count: u32, byte83: u8, respawn: bool) -> (u32, bool) {
    let mut c = count.wrapping_sub(1);
    if byte83 == 0 {
        c = 0;
    }
    (c, respawn && c == 0)
}

// ---------------------------------------------------------------------------
// 4FF6B0 -- gauge / speed display
// ---------------------------------------------------------------------------

pub const R634KZ_4FF6B0_SPEED_BITS: [u32; 32] = [
    0x3F80_0000,
    0x3F80_0000,
    0x3F40_0000,
    0x3F4C_CCCD,
    0x3F7A_E148,
    0x3F4C_CCCD,
    0x3F40_0000,
    0x3F73_3333,
    0x3F40_0000,
    0x3F40_0000,
    0x3F7A_E148,
    0x3F73_3333,
    0x3F73_3333,
    0x3F4C_CCCD,
    0x3F80_0000,
    0x3F40_0000,
    0x3F7A_E148,
    0x3F7A_E148,
    0x3F4C_CCCD,
    0x3F4C_CCCD,
    0x3F4C_CCCD,
    0x3F4C_CCCD,
    0x3F4C_CCCD,
    0x3F4C_CCCD,
    0x3F80_0000,
    0x3F5E_B852,
    0x3F40_0000,
    0x3F80_0000,
    0x3F5E_B852,
    0x3F40_0000,
    0x3F40_0000,
    0x3F27_0A3D,
];

pub fn r634kz_4ff6b0_scale(v: f32) -> f32 {
    let bits = v.to_bits() as i32;
    if bits > 0x3F80_0000 {
        1.0
    } else if bits < 0x3F40_0000 {
        0.75
    } else {
        v
    }
}

pub fn r634kz_4ff6b0_table_value(idx: u32) -> f32 {
    f32::from_bits(R634KZ_4FF6B0_SPEED_BITS[(idx & 31) as usize])
}

pub fn r634kz_4ff6b0_drive(v9: f32, scale: f32, mode: u32) -> f32 {
    let v10 = v9 * scale;
    let q = 0.25_f64;
    let f = match mode {
        2 => q * 0.8,
        1 => q * 0.9,
        _ => q,
    };
    (v10 as f64 * f) as f32
}

pub fn r634kz_4ff6b0_output(prev: f32, add: f32, v9: f32, boost: bool) -> f32 {
    let mut o = (prev + add) * v9;
    if boost {
        o *= 1.41;
    }
    o
}

pub fn r634kz_4ff6b0_charge(prev: f32, decay: f32, v7: f32, boost: bool, far: bool) -> f32 {
    let mut v8 = (1.0_f64 - decay as f64 * 0.5) as f32 * v7;
    if boost {
        v8 *= 1.41;
    }
    if far {
        prev * v8 + 1.0
    } else {
        v8 + 1.0
    }
}

/// Returns `(near, far, special, limit_2416)` for the 1304..1316 fields.
pub fn r634kz_4ff6b0_far(a: f32, v8: f32, special: bool) -> (f32, f32, bool, f32) {
    let z = a * v8;
    let f = if special { 1.75 } else { 1.5 };
    let set = if special { 0.25 } else { 0.0 };
    (z + 1.0, z * f + 1.0, special, set)
}

// ---------------------------------------------------------------------------
// 4F73B0 -- race load sequence
// ---------------------------------------------------------------------------

pub const R634KZ_4F73B0_STEPS: [u32; 13] = [
    0x3E80_0000,
    0x3E80_0000,
    0x3F00_0000,
    0x3F80_0000,
    0x41A0_0000,
    0x3F80_0000,
    0x420C_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x4000_0000,
    0x4198_0000,
    0x4120_0000,
    0x4110_0000,
];

pub fn r634kz_4f73b0_step(i: usize) -> f32 {
    f32::from_bits(R634KZ_4F73B0_STEPS[i])
}

/// The 13 running values passed to `sub_4E7B80` (the final call adds 19+10+9).
pub fn r634kz_4f73b0_cumulative() -> [f32; 13] {
    let mut out = [0.0f32; 13];
    let mut s = 0.0f32;
    for i in 0..13 {
        s += r634kz_4f73b0_step(i);
        out[i] = s;
    }
    out
}

pub fn r634kz_4f73b0_result(not_ready: u32, sub_fail: bool) -> u32 {
    if not_ready != 0 || sub_fail {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 487180 -- loading screen
// ---------------------------------------------------------------------------

/// Returns `(new_cur, new_last)`.
pub fn r634kz_487180_step(cur: u32, now: u32, last: u32) -> (u32, u32) {
    if cur < 800 {
        let mut adv = 6u64 * now.wrapping_sub(last) as u64;
        if adv < 2 {
            adv = 2;
        }
        if adv > 15 {
            adv = 15;
        }
        let mut c = cur + adv as u32;
        if c > 800 {
            c = 800;
        }
        (c, now)
    } else {
        (cur, last)
    }
}

/// `v3 = i >= 7 ? i + 1 : 7 - i`
pub fn r634kz_487180_spinner(i: u32) -> u32 {
    if i >= 7 {
        i + 1
    } else {
        7 - i
    }
}

pub fn r634kz_487180_ring_index(p: u32) -> u32 {
    if p >= 400 {
        14
    } else {
        15 * p / 400
    }
}

/// `5B7734` when `400 < cur < 800`, else `None`.
pub fn r634kz_487180_title_index(cur: u32) -> Option<u32> {
    if cur > 400 && cur < 800 {
        let v = 14 * (cur - 400) / 400;
        Some(if v >= 7 { v + 1 } else { 7 - v })
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 4458B0 -- track setup
// ---------------------------------------------------------------------------

pub fn r634kz_4458b0_track(base: f32, step: f32, i: u32, count: u32, odd: bool) -> f32 {
    let n = 2 * i + odd as u32;
    (n as f64 * step as f64 / (2 * count) as f64 + base as f64) as f32
}

/// Returns `[661D08, 661D0C, 661D10, 661D14]`.
pub fn r634kz_4458b0_selection(
    mode: u32,
    sel: u32,
    first: u32,
    second: u32,
    pick: impl Fn(u32) -> u32,
) -> [u32; 4] {
    if mode == 1 {
        [first, second, first, second]
    } else {
        let v = pick(sel);
        [v, 0, v, 0]
    }
}

// ---------------------------------------------------------------------------
// 521B00 -- 3D entry append
// ---------------------------------------------------------------------------

pub fn r634kz_521b00_zoom(a8: i32) -> u8 {
    if a8 < 1 {
        1
    } else if a8 > 15 {
        15
    } else {
        a8 as u8
    }
}

pub fn r634kz_521b00_quant(v: f32) -> i16 {
    let x = (v as f64 * 256.0).round();
    x.clamp(i16::MIN as f64, i16::MAX as f64) as i16
}

pub fn r634kz_521b00_vertex_base(count: u32) -> u32 {
    20 + 24 * count
}

pub fn r634kz_521b00_meta_base(count: u32) -> u32 {
    12820 + 2 * count
}

pub fn r634kz_521b00_mode_flag_byte(count: u32) -> u32 {
    12308 + count
}

pub fn r634kz_521b00_advance(count: u32, used: u32) -> (u32, u32) {
    let c = (count + 1) % 512;
    let u = if used < 512 { used + 1 } else { used };
    (c, u)
}

// ---------------------------------------------------------------------------
// 5588C0 -- TCP accept loop
// ---------------------------------------------------------------------------

pub const R634KZ_5588C0_TIMEOUT_US: i32 = 25000;
pub const R634KZ_5588C0_FD_CAP: usize = 64;

pub fn r634kz_5588c0_client_dead(now: u32, deadline: u32) -> bool {
    now > deadline
}

pub fn r634kz_5588c0_rearm(now: u32, rate: u32) -> u32 {
    now.wrapping_add(4 * rate)
}

/// `Some(new +40)` when the pending connection became ready, `None` otherwise.
pub fn r634kz_5588c0_ready_state(except: bool, write: bool) -> Option<u32> {
    if except {
        Some(0)
    } else if write {
        Some(1)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 53CC00 -- scoreboard row append
// ---------------------------------------------------------------------------

pub const R634KZ_53CC00_SEL_HL: u32 = 0xFF90_8080;
pub const R634KZ_53CC00_NS: u32 = 0xFF28_B4D7;
pub const R634KZ_53CC00_FILL_NS: u32 = 0xFF73_C8FF;
pub const R634KZ_53CC00_FILL_S: u32 = 0xFF00_000C;
pub const R634KZ_53CC00_NUM_NS: u32 = 0xFFC8_C8C8;

pub fn r634kz_53cc00_row_color(selected: bool, hl: bool, current: bool) -> u32 {
    if selected && hl {
        R634KZ_53CC00_SEL_HL
    } else if current || selected {
        0xFFFF_FFFF
    } else {
        R634KZ_53CC00_NS
    }
}

pub fn r634kz_53cc00_fill(color: u32) -> u32 {
    if color == R634KZ_53CC00_NS {
        R634KZ_53CC00_FILL_NS
    } else {
        color
    }
}

pub fn r634kz_53cc00_num_color(color: u32) -> u32 {
    if color == R634KZ_53CC00_NS {
        R634KZ_53CC00_FILL_S
    } else {
        R634KZ_53CC00_NUM_NS
    }
}

pub fn r634kz_53cc00_mode_pick(mode: u32, vals: [i32; 3]) -> i32 {
    match mode {
        1 => vals[0],
        2 => vals[1],
        _ => vals[2],
    }
}

// ---------------------------------------------------------------------------
// 55D2D0 -- network worker
// ---------------------------------------------------------------------------

pub const R634KZ_55D2D0_STRIDE: u32 = 104;

/// Case 0: returns `(v8, v7)` passed to `sub_55D160(..., v8, v7)`.
pub fn r634kz_55d2d0_case0_options(opt: u8) -> (u32, u32) {
    let mut v8 = 3u32;
    let mut v7 = 0u32;
    if opt & 1 != 0 {
        v7 = 1;
        v8 = 5;
    } else {
        if opt & 2 != 0 {
            v8 = 19;
        }
        if opt & 4 != 0 {
            v8 |= 0x20;
        }
    }
    if opt & 8 != 0 {
        v8 |= 0x800;
    }
    if opt & 0x10 != 0 {
        v8 |= 0x100;
    }
    if opt & 0x20 != 0 {
        v8 |= 0x200;
    }
    (v8, v7)
}

pub fn r634kz_55d2d0_handler(kind: u32) -> &'static str {
    match kind {
        0 => "case0-flags",
        1 => "noop",
        2 => "5677A0+567440",
        3 => "5677A0+567610",
        4 => "567300",
        5 => "567B50",
        6 => "55D160(5,1)+567900",
        7 => "566F70",
        8 => "timeout0",
        9 => "55D160(2053,1)+free",
        10 => "56E120",
        _ => "none",
    }
}

/// `byte16` after a dispatch attempt.
pub fn r634kz_55d2d0_status(success: bool, failed: bool) -> i8 {
    if success {
        1
    } else if failed {
        -2
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 45AE10 -- collision response
// ---------------------------------------------------------------------------

pub fn r634kz_45ae10_damp(scale: f64, v: [f32; 3]) -> [f32; 3] {
    let z_factor = if scale > 0.9 { 0.975_f64 } else { 0.958_f64 };
    let mut out = v;
    for i in 0..3 {
        let f = if i == 2 { z_factor } else { 0.958_f64 };
        if (out[i] as f64).abs() > 22.0 {
            out[i] = (out[i] as f64 * f) as f32;
        }
    }
    out
}

pub fn r634kz_45ae10_rotate(v: [f32; 3], m: [f32; 9]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for j in 0..3 {
        let mut s = 0.0f32;
        for i in 0..3 {
            s += v[i] * m[i * 3 + j];
        }
        out[j] = s;
    }
    out
}

// ---------------------------------------------------------------------------
// 500AD0 -- AI throttle/build
// ---------------------------------------------------------------------------

pub fn r634kz_500ad0_speed_ratio(v14: f32, mag: f32) -> f32 {
    if mag == 0.0 {
        1.0
    } else {
        v14 / mag
    }
}

pub fn r634kz_500ad0_gear_factor(mode: u32) -> f32 {
    match mode {
        1 => 1.5,
        2 => 2.0,
        _ => 1.0,
    }
}

pub fn r634kz_500ad0_damp_factor(classic: u32, mode: u32, x: f32) -> f32 {
    if classic > 1 || mode == 1 || mode == 2 {
        0.7
    } else {
        (0.95 - 0.25 * x).max(0.5)
    }
}

pub fn r634kz_500ad0_blend(cur: f32, mag: f32, base: f32, factor: f32) -> f32 {
    (cur + mag - base) * factor
}

pub fn r634kz_500ad0_boost_gate(byte1107: u8, speed: f32, charge: f32) -> bool {
    byte1107 == 2 && speed >= f32::from_bits(1064514355) && charge >= f32::from_bits(1062836634)
}

pub fn r634kz_500ad0_speed_decay(ratio: f32, d0: bool) -> f32 {
    if d0 {
        ratio
    } else {
        ratio * 0.5
    }
}

pub fn r634kz_500ad0_limit(v: f32, limit: f32) -> f32 {
    v.min(limit)
}

// ---------------------------------------------------------------------------
// 45C960 -- separation test
// ---------------------------------------------------------------------------

pub fn r634kz_45c960_weights(rand: &[f32; 9], axis: [f32; 3]) -> [f32; 9] {
    let mut out = [0.0f32; 9];
    for g in 0..3 {
        for k in 0..3 {
            out[g * 3 + k] = rand[g * 3 + k] * axis[g];
        }
    }
    out
}

pub fn r634kz_45c960_sep_pair(code: u32) -> Option<u32> {
    match code {
        3 => Some(0),
        4 => Some(1),
        _ => None,
    }
}

pub fn r634kz_45c960_delta(a: [f32; 5], b: [f32; 5]) -> [f32; 3] {
    [b[2] - a[2], b[3] - a[3], b[4] - a[4]]
}

// ---------------------------------------------------------------------------
// 563DC8 -- sound entry
// ---------------------------------------------------------------------------

pub fn r634kz_563dc8_clamp127(v: i32) -> i32 {
    v.clamp(0, 127)
}

pub fn r634kz_563dc8_clamp_s8(v: i32) -> i32 {
    v.clamp(-128, 127)
}

pub fn r634kz_563dc8_pan(v: i32, a6: i32) -> i32 {
    a6 * v / 127
}

pub fn r634kz_563dc8_brightness(
    base: u16,
    level: i32,
    a5: i32,
    flag_add: bool,
    add: i32,
    extra: i32,
) -> i32 {
    let mut v = base as i32 - 100 * (level - a5);
    if flag_add {
        v += add;
    }
    v + extra
}

pub fn r634kz_563dc8_slope(len: i32, start16: i32, end: i32) -> i32 {
    let den = if len < 0 { i32::MAX } else { len };
    (end.wrapping_shl(16) - start16) / den
}

// ---------------------------------------------------------------------------
// 4A40D0 -- race end / placement
// ---------------------------------------------------------------------------

pub fn r634kz_4a40d0_continues(state: u32) -> bool {
    (2..=5).contains(&state)
}

pub fn r634kz_4a40d0_lap_limit(now: u32, start: u32) -> u32 {
    now.wrapping_sub(start).wrapping_add(2)
}

pub fn r634kz_4a40d0_reached(elapsed_now: u32, base: u32, limit: u32) -> bool {
    elapsed_now.wrapping_sub(base) >= limit
}

/// `(state, v14)` for the leader and followers in the 7C4CA0==1 branch.
pub fn r634kz_4a40d0_finish_code(done: bool) -> (u32, u32) {
    if done {
        (4, 6)
    } else {
        (6, 7)
    }
}

/// `dword_74140C` selection.
pub fn r634kz_4a40d0_end_code(
    has_80: bool,
    has_84: bool,
    state_80: u32,
    p676_80: u32,
    state_c8: u32,
    has_state3: bool,
) -> u32 {
    if has_80 {
        if state_80 == 6 || (state_80 == 3 && p676_80 == 1) {
            7
        } else {
            6
        }
    } else if has_84 {
        if state_c8 == 6 {
            3
        } else if !has_state3 {
            3
        } else {
            2
        }
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 51E5F0 -- HUD panel
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R634Kz51e5f0Layout {
    pub v1: i32,
    pub v2: i32,
    pub v3: i32,
    pub v4: i32,
    pub v5: i32,
    pub v6: i32,
    pub v7: i32,
    pub v8: i32,
}

pub fn r634kz_51e5f0_layout(v1: i32, v3: i32, v2: i32, v4: i32) -> R634Kz51e5f0Layout {
    let v6 = 32 * v4 / 960;
    let v7 = 21 * v3 / 640;
    let v8 = 16 * v3 / 640;
    let v5 = (3 * v3 + 320) / 640;
    let nv1 = v1 + v3 / 20;
    let nv2 = v2 + v4 / 20 + v6;
    let nv3 = 18 * v3 / 20;
    let nv4 = 18 * v4 / 20;
    R634Kz51e5f0Layout {
        v1: nv1,
        v2: nv2,
        v3: nv3,
        v4: nv4,
        v5,
        v6,
        v7,
        v8,
    }
}

pub fn r634kz_51e5f0_inner(x: i32, w: i32, h: i32) -> (i32, i32, i32) {
    (x + w / 20, 21 * w / 640, 16 * w / 640)
}

// ---------------------------------------------------------------------------
// 4A3430 -- race HUD score
// ---------------------------------------------------------------------------

pub const R634KZ_4A3430_T8808: [i32; 8] = [10, 8, 6, 5, 4, 3, 2, 1];
pub const R634KZ_4A3430_T8868: [i32; 8] = [10, 8, 6, 5, 4, 3, 2, 1];
pub const R634KZ_4A3430_T88C8: [i32; 8] = [12, 6, 4, 0, 0, 0, 0, 0];
pub const R634KZ_4A3430_T8928: [i32; 8] = [1, 4, 8, 10, 20, 40, 60, 80];

pub fn r634kz_4a3430_index(place: i32) -> Option<usize> {
    let i = place - 1;
    if (0..=7).contains(&i) {
        Some(i as usize)
    } else {
        None
    }
}

pub fn r634kz_4a3430_table(variant: u32, i: usize) -> i32 {
    match variant {
        0 => R634KZ_4A3430_T8808[i],
        1 => R634KZ_4A3430_T8868[i],
        2 => R634KZ_4A3430_T88C8[i],
        _ => R634KZ_4A3430_T8928[i],
    }
}

pub fn r634kz_4a3430_wrap_final(score: u32) -> u16 {
    if score > 0x7FFF {
        (score & 0x7FFF) as u16
    } else {
        score as u16
    }
}

// ---------------------------------------------------------------------------
// 558C40 -- TCP client connect state machine
// ---------------------------------------------------------------------------

pub fn r634kz_558c40_retryable(err: u32) -> bool {
    if err == 0 {
        return false;
    }
    if err >= 0x2742 {
        if err > 0x2742 {
            if err >= 0x274D {
                if err > 0x274D && (err < 0x2750 || err >= 0x2752) {
                    return false;
                }
            } else if err > 0x2743 && err != 10056 {
                return false;
            }
        }
    } else if err < 0x273F && (err < 0x271E || (err > 0x271E && err != 10022)) {
        return false;
    }
    true
}

pub fn r634kz_558c40_recv_block_bytes(max_udp: u16) -> u16 {
    if max_udp != 0 {
        max_udp - 2
    } else {
        1024
    }
}

pub fn r634kz_558c40_timeout_ms(rate: u32) -> u32 {
    1000 / rate
}

// ---------------------------------------------------------------------------
// 55C0A0 -- player profile select
// ---------------------------------------------------------------------------

pub fn r634kz_55c0a0_in_range(a1: i32, count: u32) -> bool {
    a1 >= 0 && (a1 as u32) < count
}

pub fn r634kz_55c0a0_default_allowed(a1: i32, byte_ab1: u8) -> bool {
    a1 == -1 && byte_ab1 == 0
}

pub fn r634kz_55c0a0_flags(rec12: u8, rec13: u8) -> u32 {
    let mut f = 0u32;
    if rec12 & 8 != 0 {
        f |= 2;
    }
    if rec12 & 4 != 0 {
        f |= 4;
    }
    if rec12 & 0x10 != 0 {
        f |= 8;
    }
    if rec12 & 2 != 0 {
        f |= 16;
    }
    if rec13 & 8 != 0 {
        f |= 0x800;
    }
    if f & 4 == 0 {
        if rec13 & 4 != 0 {
            f |= 32;
        }
        if rec12 & 0x40 != 0 {
            f |= 64;
        }
        if rec12 & 0x80 != 0 {
            f |= 128;
        }
        if rec13 & 1 != 0 {
            f |= 0x100;
        }
        if rec13 & 2 != 0 {
            f |= 0x200;
        }
        if rec12 & 0x20 != 0 {
            f |= 0x400;
        }
    }
    f
}

pub fn r634kz_55c0a0_default_flags(ab6: u8, ab3: u8, ab7: u8, ab4: u8) -> u32 {
    let mut f = 0u32;
    if ab6 & 1 != 0 {
        f |= 2;
    }
    if ab3 & 1 != 0 {
        f |= 4;
    }
    if ab7 > 1 && ab4 != 0 {
        f |= 8;
    }
    f
}

// ---------------------------------------------------------------------------
// 4DC260 -- map polyline build
// ---------------------------------------------------------------------------

pub fn r634kz_4dc260_clamp_scale(bits: u32) -> u32 {
    if bits < 0x3F80_0000 {
        0x3F80_0000
    } else if bits > 0x4080_0000 {
        0x4080_0000
    } else {
        bits
    }
}

pub fn r634kz_4dc260_stride(n: i32) -> i32 {
    n / 128
}

/// Number of loop iterations plus the closing duplicate point.
pub fn r634kz_4dc260_point_count(n: u32, stride: u32) -> u32 {
    let mut c = 0u32;
    let mut i = 0i64;
    while i < n as i64 {
        i += stride as i64;
        c += 1;
    }
    c + 1
}

pub fn r634kz_4dc260_center(min: f32, max: f32) -> f32 {
    -(max + min) * 0.5
}

pub fn r634kz_4dc260_pack(v9: u32, v10: u32, v11: u32) -> u32 {
    0xFF00_0000 | ((v9 & 0xFF) << 16) | ((v10 & 0xFF) << 8) | (v11 & 0xFF)
}

pub fn r634kz_4dc260_alpha(v8: u32) -> u32 {
    (v8 * 4).min(255).max(24)
}

// ---------------------------------------------------------------------------
// 448870 -- opponent selector
// ---------------------------------------------------------------------------

pub fn r634kz_448870_slot_match(a: u32, b: u32) -> bool {
    a == b || a.wrapping_sub(1) == b || a.wrapping_add(1) == b
}

pub fn r634kz_448870_wrap_below(v: i32, n: u32) -> i32 {
    if v - 1 < 0 {
        v - 1 + n as i32
    } else {
        v - 1
    }
}

pub fn r634kz_448870_wrap_above(v: i32, n: u32) -> i32 {
    if v + 1 >= n as i32 {
        v + 1 - n as i32
    } else {
        v + 1
    }
}

pub fn r634kz_448870_visible(flags: u8, distance: f64) -> bool {
    (flags & 0x40) == 0
        && (flags & 0x80) == 0
        && (flags & 0x1F) != 0
        && (flags & 0x1F) != 0xE
        && distance >= 0.8
}

pub fn r634kz_448870_pos(base: [f32; 3], a: [f32; 3], a3: f32, b: [f32; 3], a5: f32) -> [f32; 3] {
    [
        base[0] + a[0] * a3 + b[0] * a5,
        base[1] + a[1] * a3 + b[1] * a5,
        base[2] + a[2] * a3 + b[2] * a5,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r634kz_obs(label)
    }

    fn obs_one(label: &str) -> u32 {
        let v = obs(label);
        assert!(
            v.iter().all(|x| *x == v[0]),
            "{label} differs across dumps: {v:?}"
        );
        v[0]
    }

    fn obs64(lo: &str, hi: &str) -> f64 {
        f64::from_bits(((obs_one(hi) as u64) << 32) | obs_one(lo) as u64)
    }

    fn obs_bytes(prefix: &str, nwords: usize) -> Vec<u8> {
        let mut v = Vec::new();
        for i in 0..nwords {
            v.extend_from_slice(&obs_one(&format!("{prefix}.{i}")).to_le_bytes());
        }
        if let Some(end) = v.iter().position(|b| *b == 0) {
            v.truncate(end);
        }
        v
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "{a} != {b}");
    }

    fn close64(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    #[test]
    fn r634kz_obs_table_well_formed() {
        assert_eq!(R634KZ_OBS.len(), 315);
        let mut labels = std::collections::BTreeSet::new();
        for o in &R634KZ_OBS {
            assert!(labels.insert(o.label), "duplicate {}", o.label);
        }
        for f in &R634KZ_FUNCS {
            let prefix = &f.name[4..];
            assert!(
                R634KZ_OBS.iter().any(|o| o.label.starts_with(prefix)),
                "no observation for {}",
                f.name
            );
            assert!(!f.semantic.is_empty());
            assert!(!f.test.is_empty());
        }
        let mut names = std::collections::BTreeSet::new();
        for f in &R634KZ_FUNCS {
            assert!(names.insert(f.name), "duplicate function {}", f.name);
        }
        assert_eq!(R634KZ_FUNCS.len(), 24);
        assert_eq!(R634KZ_DUMPS.len(), 7);
    }

    #[test]
    fn r634kz_4980c0_cleanup() {
        assert_eq!(obs("4980C0.mode"), [0; 7]);
        for l in [
            "4980C0.t370",
            "4980C0.t378",
            "4980C0.t380",
            "4980C0.t388",
            "4980C0.t390",
            "4980C0.t398",
            "4980C0.t3a0",
            "4980C0.t3a8",
            "4980C0.t3b0",
            "4980C0.t3b8",
            "4980C0.t3c0",
            "4980C0.t3c8",
            "4980C0.t3d0",
        ] {
            assert_eq!(obs(l), [0; 7], "{l}");
        }
        assert_eq!(r634kz_4980c0_slots(0), 1);
        assert_eq!(r634kz_4980c0_slots(1), 2);
        assert_eq!(r634kz_4980c0_slots(2), 1);
        assert_eq!(r634kz_4980c0_clear0(false, false, false), 0);
        assert_eq!(r634kz_4980c0_clear0(true, false, false), 0b001);
        assert_eq!(r634kz_4980c0_clear0(true, true, false), 0b011);
        assert_eq!(r634kz_4980c0_clear0(false, true, true), 0b100);
        assert_eq!(r634kz_4980c0_clear0(true, false, true), 0b101);
        assert_eq!(r634kz_4980c0_clear0(false, true, false), 0b010);
        assert_eq!(r634kz_4980c0_first(&[false, true, true]), Some(1));
        assert_eq!(r634kz_4980c0_first(&[false, false, false]), None);
        assert_eq!(r634kz_4980c0_first(&[false, false, false, true]), Some(3));
    }

    #[test]
    fn r634kz_426c70_timer() {
        assert_eq!(obs("426C70.mode"), [0; 7]);
        assert_eq!(R634KZ_426C70_WINDOW, 8000);
        assert_eq!(r634kz_426c70_threshold(48), None);
        assert_eq!(r634kz_426c70_threshold(49), Some(0x1EC3));
        assert_eq!(r634kz_426c70_threshold(63), Some(0x1EC3));
        assert_eq!(r634kz_426c70_threshold(64), None);
        assert_eq!(r634kz_426c70_threshold(578), Some(0x1EC3));
        assert_eq!(r634kz_426c70_threshold(598), Some(0x1EC3));
        assert_eq!(r634kz_426c70_threshold(599), None);
        assert_eq!(r634kz_426c70_threshold(0), Some(0x1EAA));
        assert_eq!(r634kz_426c70_threshold(14), Some(0x1EAA));
        assert_eq!(r634kz_426c70_threshold(15), None);
        assert_eq!(r634kz_426c70_threshold(387), Some(0x1EAA));
        assert_eq!(r634kz_426c70_threshold(406), Some(0x1EAA));
        assert_eq!(r634kz_426c70_threshold(407), None);
        assert_eq!(r634kz_426c70_threshold(763), Some(0x1EAA));
        assert_eq!(r634kz_426c70_threshold(766), Some(0x1EAA));
        assert_eq!(r634kz_426c70_threshold(767), None);
        assert_eq!(r634kz_426c70_threshold(778), Some(0x1EAA));
        assert_eq!(r634kz_426c70_threshold(782), Some(0x1EAA));
        assert_eq!(r634kz_426c70_threshold(783), None);
        assert_eq!(r634kz_426c70_threshold(864), Some(0x1EAA));
        assert_eq!(r634kz_426c70_threshold(879), Some(0x1EAA));
        assert_eq!(r634kz_426c70_threshold(880), None);
        assert!(!r634kz_426c70_due(49, 0x1EC3));
        assert!(r634kz_426c70_due(49, 0x1EC4));
        assert!(r634kz_426c70_due(49, 0x1F3F));
        assert!(!r634kz_426c70_due(0, 0x1EAA));
        assert!(r634kz_426c70_due(0, 0x1EAB));
        assert!(!r634kz_426c70_retry_due(0x1F0E));
        assert!(r634kz_426c70_retry_due(0x1F0F));
    }

    #[test]
    fn r634kz_48eba0_typed() {
        assert_eq!(obs("48EBA0.type0"), [11; 7]);
        assert_eq!(obs("48EBA0.type1"), [1; 7]);
        assert_eq!(obs("48EBA0.type2"), [1; 7]);
        assert_eq!(obs("48EBA0.type3"), [1; 7]);
        assert_eq!(obs("48EBA0.dst0"), [0x0068_DB3C; 7]);
        assert_eq!(obs("48EBA0.dst1"), [0x0068_DB40; 7]);
        assert_eq!(obs("48EBA0.dst2"), [0x0068_DB42; 7]);
        assert_eq!(obs("48EBA0.len"), [4, 4, 4, 4, 4, 6, 4]);
        assert_eq!(obs("48EBA0.len70"), [6; 7]);
        assert_eq!(obs("48EBA0.names"), [0x0059_F8F2; 7]);
        assert_eq!(obs_bytes("48EBA0.name0", 5), b"kTextStartingIndex");
        assert_eq!(obs("48EBA0.str0.0"), [0x0079_0078; 7]); // 0x59585F holds the ASCII pair "x", "y" with NUL separators
        assert_eq!(r634kz_48eba0_store_width(0), 1);
        assert_eq!(r634kz_48eba0_store_width(1), 2);
        assert_eq!(r634kz_48eba0_store_width(2), 4);
        assert_eq!(r634kz_48eba0_store_width(6), 4);
        assert_eq!(r634kz_48eba0_store_width(7), 0);
        assert_eq!(r634kz_48eba0_store(0, 0x1234_5678), Some(0x78));
        assert_eq!(r634kz_48eba0_store(1, 0x1234_5678), Some(0x5678));
        assert_eq!(r634kz_48eba0_store(2, 0x1234_5678), Some(0x1234_5678));
        assert_eq!(r634kz_48eba0_store(5, 0x1234_5678), None);
        assert_eq!(r634kz_48eba0_parse_kenum("kEnum12"), Some(12));
        assert_eq!(r634kz_48eba0_parse_kenum("kEnum0"), Some(0));
        assert_eq!(r634kz_48eba0_parse_kenum("kEnumX"), None);
        assert_eq!(r634kz_48eba0_parse_kenum("kTextStartingIndex"), None);
        assert_eq!(
            r634kz_48eba0_known(
                &["kTextStartingIndex", "kTextSuspension"],
                "kTextSuspension"
            ),
            Some(1)
        );
        assert_eq!(r634kz_48eba0_known(&["kTextStartingIndex"], "nope"), None);
    }

    #[test]
    fn r634kz_4df090_scan() {
        assert_eq!(
            obs("4DF090.w0"),
            [
                0x007F_0001,
                0x007F_0001,
                0x007F_0001,
                0x007F_0001,
                0x007F_0001,
                0,
                0x007F_0001
            ]
        );
        assert_eq!(
            obs("4DF090.w1"),
            [
                0x0080_FF01,
                0x0080_FF01,
                0x0080_FF01,
                0x0080_FF01,
                0x0080_FF01,
                0,
                0x0080_FF01
            ]
        );
        assert_eq!(obs("4DF090.w4"), [2, 2, 2, 2, 2, 0, 2]);
        assert_eq!(
            obs("4DF090.w5"),
            [
                0x0000_0402,
                0x0000_0402,
                0x0000_0402,
                0x0000_0402,
                0x0000_0402,
                0,
                0x0000_0402
            ]
        );
        assert_eq!(
            obs("4DF090.w6"),
            [
                0x4E00_3104,
                0x4E00_3104,
                0x4E00_3104,
                0x4E00_3104,
                0x4E00_3104,
                0,
                0x4E00_3104
            ]
        );
        assert_eq!(
            obs("4DF090.w13"),
            [
                0x4A00_2404,
                0x4A00_2404,
                0x4A00_2404,
                0x4A00_2404,
                0x4A00_2404,
                0,
                0x4A00_2404
            ]
        );
        assert_eq!(
            obs("4DF090.index"),
            [0x123, 0x10D, 0x10D, 0x19A, 0x19A, 0, 0x136]
        );
        assert_eq!(obs("4DF090.first"), [0; 7]);
        assert_eq!(obs("4DF090.out"), [0, 0, 0, 0, 0x0700_0000, 0, 0]);
        assert_eq!(
            obs("4DF090.slot"),
            [
                0x007F_0001,
                0x007F_0001,
                0x007F_0001,
                0x007F_0001,
                0x007F_0001,
                0,
                0x007F_0001
            ]
        );
        assert_eq!(obs("4DF090.slot4"), [2, 2, 2, 2, 2, 0, 2]);
        assert_eq!(obs("4DF090.mode"), [0; 7]);
        assert_eq!(
            r634kz_4df090_flags(&[true; 11], &[true; 11]),
            0x10 | 0x20 | 9
        );
        assert_eq!(r634kz_4df090_flags(&[false; 11], &[true; 11]), 0);
        let mut gates = [false; 11];
        gates[2] = true;
        let mut hits = [false; 11];
        hits[2] = true;
        assert_eq!(r634kz_4df090_flags(&gates, &hits), 1);
        assert_eq!(r634kz_4df090_flags(&[true; 11], &[false; 11]), 0);
        assert_eq!(r634kz_4df090_pack32(&[false; 32], &[true; 32]), 0);
        assert_eq!(r634kz_4df090_pack32(&[true; 32], &[false; 32]), 0);
        assert_eq!(r634kz_4df090_pack32(&[true; 32], &[true; 32]), 0xFFFF_FFFF);
        let mut g = [false; 32];
        let mut h = [false; 32];
        g[0] = true;
        h[0] = true;
        assert_eq!(r634kz_4df090_pack32(&g, &h), 1);
        g[0] = false;
        g[31] = true;
        h[31] = true;
        assert_eq!(r634kz_4df090_pack32(&g, &h), 0x8000_0000);
        assert_eq!(r634kz_4df090_ring_head(0), 1);
        assert_eq!(r634kz_4df090_ring_head(0x1F), 0);
        assert_eq!(r634kz_4df090_ring_head(0x123), 4);
    }

    #[test]
    fn r634kz_5286b0_particles() {
        assert_eq!(obs("5286B0.tick"), [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(obs("5286B0.table"), [0xD, 0x3B, 0x3A, 0x38, 0x35, 0, 0x39]);
        assert_eq!(obs("5286B0.mode"), [0; 7]);
        close64(obs64("5286B0.c25.lo", "5286B0.c25.hi"), 0.25);
        close64(obs64("5286B0.cm25.lo", "5286B0.cm25.hi"), -0.25);
        close(f32::from_bits(obs_one("5286B0.two_pi")), 6.28318548);
        close64(obs64("5286B0.dt.lo", "5286B0.dt.hi"), 0.015625);
        assert_eq!(
            obs("5286B0.tick").iter().filter(|x| **x & 1 != 0).count(),
            2
        );
        close(r634kz_5286b0_lifetime(100, 40, 0.5), 30.0);
        close(r634kz_5286b0_angle_sign(0.5, 0.5, true), -0.5);
        close(r634kz_5286b0_angle_sign(0.5, 0.0, true), 0.5);
        close(r634kz_5286b0_angle_sign(-0.5, -0.5, true), 0.5);
        close(r634kz_5286b0_angle_sign(0.5, 0.5, false), 0.5);
        close(r634kz_5286b0_integrate(10.0, 4.0, 0.015625), 10.0625);
        assert_eq!(r634kz_5286b0_fade_byte(100, 10, 0.5), 95);
        assert_eq!(r634kz_5286b0_fade_byte(0, 10, 0.5), 251);
        assert_eq!(r634kz_5286b0_advance(5, 10, true), (4, false));
        assert_eq!(r634kz_5286b0_advance(1, 0, true), (0, true));
        assert_eq!(r634kz_5286b0_advance(1, 0, false), (0, false));
    }

    #[test]
    fn r634kz_4ff6b0_gauge() {
        for i in 0..32 {
            assert_eq!(
                obs_one(&format!("4FF6B0.spd{i}")),
                R634KZ_4FF6B0_SPEED_BITS[i],
                "spd{i}"
            );
        }
        close(f32::from_bits(obs_one("4FF6B0.half")), 0.5);
        close64(obs64("4FF6B0.qtr.lo", "4FF6B0.qtr.hi"), 0.25);
        close64(obs64("4FF6B0.mode2.lo", "4FF6B0.mode2.hi"), 0.8);
        close64(obs64("4FF6B0.mode1.lo", "4FF6B0.mode1.hi"), 0.9);
        close(f32::from_bits(obs_one("4FF6B0.boost")), 1.41);
        close(f32::from_bits(obs_one("4FF6B0.clamp10")), 10.0);
        close(f32::from_bits(obs_one("4FF6B0.z175")), 1.75);
        close(f32::from_bits(obs_one("4FF6B0.z15")), 1.5);
        assert_eq!(obs("4FF6B0.cd0"), [0; 7]);
        assert_eq!(obs("4FF6B0.d30"), [0; 7]);
        close(r634kz_4ff6b0_scale(1.2), 1.0);
        close(r634kz_4ff6b0_scale(0.5), 0.75);
        close(r634kz_4ff6b0_scale(0.8), 0.8);
        close(r634kz_4ff6b0_scale(1.0), 1.0);
        close(r634kz_4ff6b0_table_value(0), 1.0);
        close(r634kz_4ff6b0_table_value(2), 0.75);
        close(r634kz_4ff6b0_table_value(31), 0.6525);
        close(r634kz_4ff6b0_drive(1.0, 1.0, 0), 0.25);
        close(r634kz_4ff6b0_drive(1.0, 1.0, 1), 0.225);
        close(r634kz_4ff6b0_drive(1.0, 1.0, 2), 0.2);
        close(r634kz_4ff6b0_output(0.0, 2.0, 0.5, false), 1.0);
        close(r634kz_4ff6b0_output(1.0, 2.0, 0.5, true), 2.115);
        close(r634kz_4ff6b0_charge(1.2, 0.2, 0.8, false, false), 1.72);
        close(r634kz_4ff6b0_charge(1.2, 0.2, 0.8, false, true), 1.864);
        close(
            r634kz_4ff6b0_charge(1.2, 0.2, 0.8, true, false),
            (0.9_f32 * 0.8) * 1.41 + 1.0,
        );
        let (near, far, sp, lim) = r634kz_4ff6b0_far(2.0, 0.5, false);
        close(near, 2.0);
        close(far, 2.5);
        assert!(!sp);
        close(lim, 0.0);
        let (near, far, sp, lim) = r634kz_4ff6b0_far(2.0, 0.5, true);
        close(near, 2.0);
        close(far, 2.75);
        assert!(sp);
        close(lim, 0.25);
    }

    #[test]
    fn r634kz_4f73b0_load() {
        let want = [
            0.25f32, 0.25, 0.5, 1.0, 20.0, 1.0, 35.0, 1.0, 1.0, 2.0, 19.0, 10.0, 9.0,
        ];
        for i in 0..13 {
            close(f32::from_bits(obs_one(&format!("4F73B0.s{i}"))), want[i]);
            close(r634kz_4f73b0_step(i), want[i]);
        }
        assert_eq!(obs("4F73B0.stage"), [0; 7]);
        let c = r634kz_4f73b0_cumulative();
        let expect = [
            0.25f32, 0.5, 1.0, 2.0, 22.0, 23.0, 58.0, 59.0, 60.0, 62.0, 81.0, 91.0, 100.0,
        ];
        for i in 0..13 {
            close(c[i], expect[i]);
        }
        assert_eq!(r634kz_4f73b0_result(0, false), 0);
        assert_eq!(r634kz_4f73b0_result(1, false), 1);
        assert_eq!(r634kz_4f73b0_result(0, true), 1);
    }

    #[test]
    fn r634kz_487180_loading() {
        assert_eq!(
            obs("487180.now"),
            [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650]
        );
        assert_eq!(
            obs("487180.cur"),
            [0x320, 0x320, 0x320, 0x320, 0x320, 0x60, 0x320]
        );
        assert_eq!(
            obs("487180.last"),
            [0x585, 0x565, 0x576, 0x569, 0x56F, 0x917, 0xD44]
        );
        assert_eq!(
            obs("487180.ticks"),
            [0x78B, 0x76D, 0x776, 0x771, 0x778, 0x916, 0xD85]
        );
        assert_eq!(obs("487180.slot"), [3, 2, 3, 2, 3, 3, 1]);
        assert_eq!(
            obs("487180.prev"),
            [0xE, 0xE, 0xE, 0xE, 0xE, 0xFFFF_FFFF, 0xE]
        );
        assert_eq!(obs("487180.idx"), [0xE; 7]);
        assert_eq!(obs_bytes("487180.glb", 2), b"glb%d");
        assert_eq!(obs_bytes("487180.rg", 2), b"rg%02d");
        assert_eq!(obs_bytes("487180.gl", 2), b"gl%02d");
        assert_eq!(obs_bytes("487180.amf", 4), b"AMF=%d %s(%d) ");
        assert_eq!(r634kz_487180_step(0, 100, 100), (2, 100));
        assert_eq!(r634kz_487180_step(0, 101, 100), (6, 101));
        assert_eq!(r634kz_487180_step(799, 10000, 0), (800, 10000));
        assert_eq!(r634kz_487180_step(800, 20000, 0), (800, 0));
        assert_eq!(r634kz_487180_spinner(0), 7);
        assert_eq!(r634kz_487180_spinner(6), 1);
        assert_eq!(r634kz_487180_spinner(7), 8);
        assert_eq!(r634kz_487180_spinner(13), 14);
        assert_eq!(r634kz_487180_ring_index(0), 0);
        assert_eq!(r634kz_487180_ring_index(399), 14);
        assert_eq!(r634kz_487180_ring_index(400), 14);
        assert_eq!(r634kz_487180_title_index(400), None);
        assert_eq!(r634kz_487180_title_index(800), None);
        assert_eq!(r634kz_487180_title_index(401), Some(7));
        assert_eq!(r634kz_487180_title_index(500), Some(4));
        assert_eq!(r634kz_487180_title_index(600), Some(8));
        assert_eq!(r634kz_487180_title_index(799), Some(14));
    }

    #[test]
    fn r634kz_4458b0_track_setup() {
        assert_eq!(obs("4458B0.count"), [8; 7]);
        assert_eq!(obs("4458B0.mode"), [0; 7]);
        assert_eq!(obs("4458B0.not4"), [0; 7]);
        assert_eq!(obs("4458B0.sel"), [0; 7]);
        assert_eq!(obs("4458B0.classic"), [0; 7]);
        assert_eq!(
            obs("4458B0.p08"),
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(obs("4458B0.p0c"), [0; 7]);
        assert_eq!(
            obs("4458B0.p10"),
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(obs("4458B0.p14"), [0; 7]);
        assert_eq!(
            obs("4458B0.first"),
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(
            obs("4458B0.second"),
            [0x66286C, 0x66286C, 0x66286C, 0x66286C, 0x66286C, 0, 0x66286C]
        );
        let mut base = 0.0f32;
        for i in 0..6 {
            base += f32::from_bits(obs_one(&format!("4458B0.st{i}")));
        }
        close(base, 23.0);
        let step = f32::from_bits(obs_one("4458B0.st6"));
        close(step, 35.0);
        close(r634kz_4458b0_track(base, step, 0, 8, false), 23.0);
        close(r634kz_4458b0_track(base, step, 0, 8, true), 25.1875);
        close(r634kz_4458b0_track(base, step, 7, 8, true), 55.8125);
        let first = 0x661D98;
        let second = 0x66286C;
        let sel = |i: u32| if i == 0 { first } else { 0xDEAD };
        assert_eq!(
            r634kz_4458b0_selection(0, 0, first, second, sel),
            [first, 0, first, 0]
        );
        assert_eq!(
            r634kz_4458b0_selection(1, 0, first, second, sel),
            [first, second, first, second]
        );
        assert_eq!(
            r634kz_4458b0_selection(0, 1, first, second, sel),
            [0xDEAD, 0, 0xDEAD, 0]
        );
    }

    #[test]
    fn r634kz_521b00_append() {
        assert_eq!(
            obs("521B00.table"),
            [
                0x0618_2F78,
                0x037F_AF18,
                0x038A_B2A8,
                0x0381_2F78,
                0x037F_99E0,
                0,
                0x0377_AF18
            ]
        );
        assert_eq!(
            obs("521B00.tpl0"),
            [
                0x4150_0000,
                0x4150_0000,
                0x4150_0000,
                0x4150_0000,
                0x4150_0000,
                0,
                0x4150_0000
            ]
        );
        assert_eq!(
            obs("521B00.tpl1"),
            [
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000,
                0x3F80_0000,
                0,
                0x3F80_0000
            ]
        );
        assert_eq!(
            obs("521B00.tpl2"),
            [
                0xC0E0_0000,
                0xC0E0_0000,
                0xC0E0_0000,
                0xC0E0_0000,
                0xC0E0_0000,
                0,
                0xC0E0_0000
            ]
        );
        assert_eq!(
            obs("521B00.tpl3"),
            [
                0x424B_A1B8,
                0x424B_A1B8,
                0x424B_A1B8,
                0x424B_A1B8,
                0x424B_A1B8,
                0,
                0x424B_A1B8
            ]
        );
        close(f32::from_bits(obs_one("521B00.inset")), 0.075);
        close(f32::from_bits(obs_one("521B00.radius")), 100.0);
        close(f32::from_bits(obs_one("521B00.scale")), 256.0);
        assert_eq!(r634kz_521b00_zoom(-5), 1);
        assert_eq!(r634kz_521b00_zoom(0), 1);
        assert_eq!(r634kz_521b00_zoom(8), 8);
        assert_eq!(r634kz_521b00_zoom(15), 15);
        assert_eq!(r634kz_521b00_zoom(16), 15);
        assert_eq!(r634kz_521b00_quant(1.0), 256);
        assert_eq!(r634kz_521b00_quant(-1.0), -256);
        assert_eq!(r634kz_521b00_quant(0.00390625), 1);
        assert_eq!(r634kz_521b00_quant(100.0), 25600);
        assert_eq!(r634kz_521b00_vertex_base(0), 20);
        assert_eq!(r634kz_521b00_vertex_base(511), 12284);
        assert_eq!(r634kz_521b00_meta_base(0), 12820);
        assert_eq!(r634kz_521b00_mode_flag_byte(0), 12308);
        assert_eq!(r634kz_521b00_mode_flag_byte(511), 12819);
        assert_eq!(r634kz_521b00_advance(0, 0), (1, 1));
        assert_eq!(r634kz_521b00_advance(511, 511), (0, 512));
        assert_eq!(r634kz_521b00_advance(0, 512), (1, 512));
    }

    #[test]
    fn r634kz_5588c0_accept() {
        assert_eq!(obs("5588C0.rate"), [128; 7]);
        assert_eq!(
            obs("5588C0.now"),
            [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650]
        );
        assert_eq!(R634KZ_5588C0_TIMEOUT_US, 25000);
        assert_eq!(R634KZ_5588C0_FD_CAP, 64);
        assert_eq!(obs_bytes("5588C0.data", 2), b"TCPDATA");
        assert!(r634kz_5588c0_client_dead(11, 10));
        assert!(!r634kz_5588c0_client_dead(10, 10));
        assert_eq!(r634kz_5588c0_rearm(1000, 128), 1512);
        assert_eq!(r634kz_5588c0_ready_state(true, true), Some(0));
        assert_eq!(r634kz_5588c0_ready_state(false, true), Some(1));
        assert_eq!(r634kz_5588c0_ready_state(false, false), None);
    }

    #[test]
    fn r634kz_53cc00_row() {
        assert_eq!(
            obs("53CC00.rows"),
            [
                0x091F_B108,
                0x0686_B108,
                0x0691_B108,
                0x0688_B108,
                0x0686_B108,
                0x0686_B108,
                0x067E_B108
            ]
        );
        assert_eq!(obs("53CC00.table"), [0x7B; 7]);
        assert_eq!(obs("53CC00.hl"), [8; 7]);
        assert_eq!(obs("53CC00.cur"), [0; 7]);
        assert_eq!(obs("53CC00.dy"), [0; 7]);
        assert_eq!(obs("53CC00.lastrow"), [0; 7]);
        assert_eq!(obs("53CC00.list"), [0x008A_F088; 7]);
        assert_eq!(obs("53CC00.mode"), [0; 7]);
        assert_eq!(R634KZ_53CC00_SEL_HL as i32, -7307136);
        assert_eq!(R634KZ_53CC00_NS as i32, -14109481);
        assert_eq!(R634KZ_53CC00_FILL_NS as i32, -9189121);
        assert_eq!(R634KZ_53CC00_FILL_S as i32, -16777204);
        assert_eq!(R634KZ_53CC00_NUM_NS as i32, -3618616);
        assert_eq!(
            r634kz_53cc00_row_color(true, true, false),
            R634KZ_53CC00_SEL_HL
        );
        assert_eq!(r634kz_53cc00_row_color(true, false, false), 0xFFFF_FFFF);
        assert_eq!(r634kz_53cc00_row_color(false, true, true), 0xFFFF_FFFF);
        assert_eq!(
            r634kz_53cc00_row_color(false, true, false),
            R634KZ_53CC00_NS
        );
        assert_eq!(r634kz_53cc00_fill(R634KZ_53CC00_NS), R634KZ_53CC00_FILL_NS);
        assert_eq!(r634kz_53cc00_fill(0xFFFF_FFFF), 0xFFFF_FFFF);
        assert_eq!(
            r634kz_53cc00_num_color(R634KZ_53CC00_NS),
            R634KZ_53CC00_FILL_S
        );
        assert_eq!(
            r634kz_53cc00_num_color(R634KZ_53CC00_SEL_HL),
            R634KZ_53CC00_NUM_NS
        );
        assert_eq!(r634kz_53cc00_mode_pick(0, [11, 12, 13]), 13);
        assert_eq!(r634kz_53cc00_mode_pick(1, [11, 12, 13]), 11);
        assert_eq!(r634kz_53cc00_mode_pick(2, [11, 12, 13]), 12);
        assert_eq!(r634kz_53cc00_mode_pick(3, [11, 12, 13]), 13);
    }

    #[test]
    fn r634kz_55d2d0_worker() {
        assert_eq!(
            obs("55D2D0.slots"),
            [
                0x1BC3_0000,
                0x1BB6_0000,
                0x1BB6_0000,
                0x1BB7_0000,
                0x1BB5_0000,
                0x1BCB_0000,
                0x18FA_0000
            ]
        );
        assert_eq!(obs("55D2D0.stop"), [0; 7]);
        assert_eq!(R634KZ_55D2D0_STRIDE, 104);
        assert_eq!(r634kz_55d2d0_case0_options(0), (3, 0));
        assert_eq!(r634kz_55d2d0_case0_options(1), (5, 1));
        assert_eq!(r634kz_55d2d0_case0_options(2), (19, 0));
        assert_eq!(r634kz_55d2d0_case0_options(4), (0x23, 0));
        assert_eq!(r634kz_55d2d0_case0_options(3), (5, 1));
        assert_eq!(r634kz_55d2d0_case0_options(8), (0x803, 0));
        assert_eq!(r634kz_55d2d0_case0_options(0x10), (0x103, 0));
        assert_eq!(r634kz_55d2d0_case0_options(0x20), (0x203, 0));
        assert_eq!(r634kz_55d2d0_handler(0), "case0-flags");
        assert_eq!(r634kz_55d2d0_handler(6), "55D160(5,1)+567900");
        assert_eq!(r634kz_55d2d0_handler(9), "55D160(2053,1)+free");
        assert_eq!(r634kz_55d2d0_handler(10), "56E120");
        assert_eq!(r634kz_55d2d0_handler(11), "none");
        assert_eq!(r634kz_55d2d0_status(true, false), 1);
        assert_eq!(r634kz_55d2d0_status(false, true), -2);
        assert_eq!(r634kz_55d2d0_status(false, false), 0);
    }

    #[test]
    fn r634kz_45ae10_response() {
        close64(obs64("45AE10.c09.lo", "45AE10.c09.hi"), 0.9);
        close64(obs64("45AE10.c0975.lo", "45AE10.c0975.hi"), 0.975);
        close(f32::from_bits(obs_one("45AE10.damp")), 0.958);
        close(f32::from_bits(obs_one("45AE10.limit")), 22.0);
        let lo = r634kz_45ae10_damp(0.5, [30.0, -30.0, 30.0]);
        close(lo[0], 30.0 * 0.958);
        close(lo[1], -30.0 * 0.958);
        close(lo[2], 30.0 * 0.958);
        let hi = r634kz_45ae10_damp(0.95, [30.0, -30.0, 30.0]);
        close(hi[0], 30.0 * 0.958);
        close(hi[1], -30.0 * 0.958);
        close(hi[2], 30.0 * 0.975);
        let small = r634kz_45ae10_damp(0.95, [10.0, 10.0, 10.0]);
        assert_eq!(small, [10.0, 10.0, 10.0]);
        let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(r634kz_45ae10_rotate([1.0, 2.0, 3.0], id), [1.0, 2.0, 3.0]);
        let m = [0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0];
        assert_eq!(r634kz_45ae10_rotate([1.0, 2.0, 3.0], m), [3.0, 1.0, 2.0]);
    }

    #[test]
    fn r634kz_500ad0_drive() {
        close(f32::from_bits(obs_one("500AD0.slope")), 0.15);
        close(f32::from_bits(obs_one("500AD0.two")), 2.0);
        close(f32::from_bits(obs_one("500AD0.five")), 5.0);
        close(f32::from_bits(obs_one("500AD0.mode1")), 1.5);
        close(f32::from_bits(obs_one("500AD0.quarter")), 0.25);
        close(f32::from_bits(obs_one("500AD0.base95")), 0.95);
        close(f32::from_bits(obs_one("500AD0.half")), 0.5);
        close(f32::from_bits(obs_one("500AD0.c85")), 0.85);
        assert_eq!(obs("500AD0.cd0"), [0; 7]);
        assert_eq!(obs("500AD0.classic"), [0; 7]);
        assert_eq!(obs("500AD0.mode"), [0; 7]);
        assert_eq!(
            obs("500AD0.tick"),
            [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]
        );
        close(r634kz_500ad0_speed_ratio(0.5, 1.0), 0.5);
        close(r634kz_500ad0_speed_ratio(0.5, 0.0), 1.0);
        close(r634kz_500ad0_gear_factor(0), 1.0);
        close(r634kz_500ad0_gear_factor(1), 1.5);
        close(r634kz_500ad0_gear_factor(2), 2.0);
        close(r634kz_500ad0_damp_factor(0, 0, 1.0), 0.7);
        close(r634kz_500ad0_damp_factor(0, 0, 0.0), 0.95);
        close(r634kz_500ad0_damp_factor(0, 0, 2.0), 0.5);
        close(r634kz_500ad0_damp_factor(2, 0, 0.0), 0.7);
        close(r634kz_500ad0_damp_factor(0, 1, 0.0), 0.7);
        close(r634kz_500ad0_damp_factor(0, 2, 0.0), 0.7);
        close(r634kz_500ad0_blend(1.0, 3.0, 1.0, 0.5), 1.5);
        assert!(r634kz_500ad0_boost_gate(2, 0.95, 0.85));
        assert!(!r634kz_500ad0_boost_gate(1, 0.95, 0.85));
        assert!(!r634kz_500ad0_boost_gate(2, 0.94, 0.85));
        assert!(!r634kz_500ad0_boost_gate(2, 0.95, 0.84));
        close(r634kz_500ad0_speed_decay(0.4, true), 0.4);
        close(r634kz_500ad0_speed_decay(0.4, false), 0.2);
        close(r634kz_500ad0_limit(5.0, 3.0), 3.0);
        close(r634kz_500ad0_limit(2.0, 3.0), 2.0);
    }

    #[test]
    fn r634kz_45c960_line_test() {
        for i in 0..9 {
            assert_eq!(obs(&format!("45C960.r{i}")), [0; 7]);
        }
        for i in 0..6 {
            assert_eq!(obs(&format!("45C960.q{i}")), [0; 7]);
        }
        let rnd = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let w = r634kz_45c960_weights(&rnd, [2.0, 3.0, 4.0]);
        assert_eq!(w[..3], [2.0, 4.0, 6.0]);
        assert_eq!(w[3..6], [12.0, 15.0, 18.0]);
        assert_eq!(w[6..9], [28.0, 32.0, 36.0]);
        assert_eq!(r634kz_45c960_sep_pair(3), Some(0));
        assert_eq!(r634kz_45c960_sep_pair(4), Some(1));
        assert_eq!(r634kz_45c960_sep_pair(0), None);
        assert_eq!(
            r634kz_45c960_delta([0.0, 0.0, 1.0, 2.0, 3.0], [0.0, 0.0, 4.0, 6.0, 8.0]),
            [3.0, 4.0, 5.0]
        );
    }

    #[test]
    fn r634kz_563dc8_voice() {
        assert_eq!(
            obs("563DC8.table"),
            [0x4A0, 0x4A0, 0x4A0, 0x4A0, 0x4A0, 0x20, 0x4A0]
        );
        assert_eq!(obs("563DC8.mul"), [0x40, 0x40, 0x40, 0x40, 0x40, 0, 0x40]);
        assert_eq!(r634kz_563dc8_clamp127(-1), 0);
        assert_eq!(r634kz_563dc8_clamp127(128), 127);
        assert_eq!(r634kz_563dc8_clamp127(77), 77);
        assert_eq!(r634kz_563dc8_clamp_s8(-200), -128);
        assert_eq!(r634kz_563dc8_clamp_s8(200), 127);
        assert_eq!(r634kz_563dc8_pan(127, 64), 64);
        assert_eq!(r634kz_563dc8_pan(-127, 64), -64);
        assert_eq!(r634kz_563dc8_pan(0, 64), 0);
        assert_eq!(r634kz_563dc8_brightness(500, 3, 1, false, 0, 0), 300);
        assert_eq!(r634kz_563dc8_brightness(500, 3, 1, true, 25, 7), 332);
        assert_eq!(r634kz_563dc8_slope(100, 100 << 16, 200), 65536);
        assert_eq!(r634kz_563dc8_slope(-1, 0, 32767), 0);
        assert_eq!(r634kz_563dc8_slope(1, 0, 65535), 65535 << 16);
    }

    #[test]
    fn r634kz_4a40d0_finish() {
        assert_eq!(obs("4A40D0.classic"), [0; 7]);
        assert_eq!(obs("4A40D0.nracers"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("4A40D0.flag3c"), [0; 7]);
        assert_eq!(obs("4A40D0.flagca0"), [0; 7]);
        assert_eq!(obs("4A40D0.has80"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("4A40D0.has84"), [0; 7]);
        assert_eq!(obs("4A40D0.endcode"), [0; 7]);
        assert_eq!(obs("4A40D0.sel"), [0; 7]);
        assert_eq!(
            obs("4A40D0.racers"),
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(
            obs("4A40D0.list88"),
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(obs("4A40D0.listc8"), [0; 7]);
        assert_eq!(
            obs("4A40D0.tick"),
            [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]
        );
        assert_eq!(obs("4A40D0.t60"), [0; 7]);
        assert_eq!(
            obs("4A40D0.t64"),
            [0x200, 0x200, 0x200, 0x200, 0x200, 0, 0x200]
        );
        assert!(r634kz_4a40d0_continues(2));
        assert!(r634kz_4a40d0_continues(5));
        assert!(!r634kz_4a40d0_continues(1));
        assert!(!r634kz_4a40d0_continues(6));
        assert_eq!(r634kz_4a40d0_lap_limit(0x22F, 0x200), 49);
        assert!(!r634kz_4a40d0_reached(0x22F, 0x200, 49));
        assert!(r634kz_4a40d0_reached(0x22F, 0x200, 47));
        assert!(r634kz_4a40d0_reached(0x232, 0x200, 49));
        assert!(!r634kz_4a40d0_reached(0x232, 0x200, 51));
        assert_eq!(r634kz_4a40d0_finish_code(true), (4, 6));
        assert_eq!(r634kz_4a40d0_finish_code(false), (6, 7));
        assert_eq!(r634kz_4a40d0_end_code(true, false, 6, 0, 0, false), 7);
        assert_eq!(r634kz_4a40d0_end_code(true, false, 3, 1, 0, false), 7);
        assert_eq!(r634kz_4a40d0_end_code(true, false, 3, 0, 0, false), 6);
        assert_eq!(r634kz_4a40d0_end_code(false, true, 0, 0, 6, true), 3);
        assert_eq!(r634kz_4a40d0_end_code(false, true, 0, 0, 2, true), 2);
        assert_eq!(r634kz_4a40d0_end_code(false, true, 0, 0, 2, false), 3);
        assert_eq!(r634kz_4a40d0_end_code(false, false, 0, 0, 0, false), 1);
    }

    #[test]
    fn r634kz_51e5f0_panel() {
        assert_eq!(obs("51E5F0.rect"), [0; 7]);
        assert_eq!(
            obs("51E5F0.tex"),
            [0x10DC, 0x10DC, 0x10DC, 0x10DC, 0x10DC, 0, 0x10DC]
        );
        let l = r634kz_51e5f0_layout(100, 640, 200, 960);
        assert_eq!(l.v6, 32);
        assert_eq!(l.v7, 21);
        assert_eq!(l.v8, 16);
        assert_eq!(l.v5, (3 * 640 + 320) / 640);
        assert_eq!(l.v1, 100 + 32);
        assert_eq!(l.v2, 200 + 48 + 32);
        assert_eq!(l.v3, 18 * 640 / 20);
        assert_eq!(l.v4, 18 * 960 / 20);
        assert_eq!(r634kz_51e5f0_inner(100, 640, 960), (132, 21, 16));
        assert_eq!(f32::from_bits(1058014783u32).to_bits(), 0x3F10_063F);
        assert_eq!(0x20000000u32, 536870912u32);
        assert_eq!(0x20FFFFFFu32, 553648127u32);
        close(f32::from_bits(0x3E86_0000), 0.26171875);
        close(f32::from_bits(0x3F34_0000), 0.703125);
        close(f32::from_bits(0x3EB2_0000), 0.34765625);
        close(f32::from_bits(0x3F55_0000), 0.83203125);
        close(f32::from_bits(0x3EC0_0000), 0.375);
        close(f32::from_bits(0x3EC1_0000), 0.376953125);
        close(f32::from_bits(0x3F03_0000), 0.51171875);
    }

    #[test]
    fn r634kz_4a3430_score() {
        assert_eq!(obs("4A3430.sel"), [0; 7]);
        assert_eq!(obs("4A3430.gate"), [0; 7]);
        assert_eq!(obs("4A3430.mode"), [0; 7]);
        assert_eq!(obs("4A3430.d54"), [7; 7]);
        assert_eq!(obs("4A3430.d10"), [1; 7]);
        assert_eq!(obs("4A3430.c9c"), [0; 7]);
        assert_eq!(obs("4A3430.ce4"), [0; 7]);
        assert_eq!(obs("4A3430.n"), [0; 7]);
        assert_eq!(obs("4A3430.score"), [0; 7]);
        assert_eq!(obs("4A3430.set"), [0; 7]);
        assert_eq!(obs("4A3430.bf8"), [0; 7]);
        assert_eq!(obs("4A3430.cmp"), [0x16; 7]);
        assert_eq!(obs("4A3430.code"), [0; 7]);
        assert_eq!(obs("4A3430.word"), [0; 7]);
        assert_eq!(obs("4A3430.rid"), [5; 7]);
        for i in 0..8 {
            assert_eq!(
                obs(&format!("4A3430.t0_{i}"))[0] as i32,
                R634KZ_4A3430_T8808[i]
            );
            assert_eq!(
                obs(&format!("4A3430.t1_{i}"))[0] as i32,
                R634KZ_4A3430_T8868[i]
            );
            assert_eq!(
                obs(&format!("4A3430.t2_{i}"))[0] as i32,
                R634KZ_4A3430_T88C8[i]
            );
            assert_eq!(
                obs(&format!("4A3430.t3_{i}"))[0] as i32,
                R634KZ_4A3430_T8928[i]
            );
        }
        assert_eq!(r634kz_4a3430_index(1), Some(0));
        assert_eq!(r634kz_4a3430_index(8), Some(7));
        assert_eq!(r634kz_4a3430_index(0), None);
        assert_eq!(r634kz_4a3430_index(9), None);
        assert_eq!(r634kz_4a3430_table(0, 0), 10);
        assert_eq!(r634kz_4a3430_table(0, 7), 1);
        assert_eq!(r634kz_4a3430_table(1, 0), 10);
        assert_eq!(r634kz_4a3430_table(2, 0), 12);
        assert_eq!(r634kz_4a3430_table(3, 7), 80);
        assert_eq!(r634kz_4a3430_wrap_final(0x8000), 0);
        assert_eq!(r634kz_4a3430_wrap_final(0x7FFF), 0x7FFF);
        assert_eq!(r634kz_4a3430_wrap_final(123), 123);
    }

    #[test]
    fn r634kz_558c40_connect() {
        assert_eq!(obs("558C40.rate"), [128; 7]);
        // 5C3998 is the allocator pool pointer handed to sub_545990; it is null in all 7 dumps
        // (0x8AF088 is a different global, see batch 607).
        assert_eq!(obs("558C40.obj"), [0; 7]);
        assert_eq!(obs_bytes("558C40.data", 2), b"TCPDATA");
        assert_eq!(r634kz_558c40_recv_block_bytes(0), 1024);
        assert_eq!(r634kz_558c40_recv_block_bytes(2048), 2046);
        assert_eq!(r634kz_558c40_timeout_ms(128), 7);
        assert_eq!(r634kz_558c40_timeout_ms(500), 2);
        assert_eq!(r634kz_558c40_timeout_ms(2000), 0);
        let retry: [u32; 11] = [
            0x271E, 10022, 0x273F, 0x2740, 0x2741, 0x2742, 0x2743, 10056, 0x274D, 0x2750, 0x2751,
        ];
        let fail: [u32; 11] = [
            1, 0x271D, 0x2727, 0x273E, 0x2744, 0x2747, 0x2749, 0x274C, 0x274E, 0x2752, 0x2753,
        ];
        for e in retry {
            assert!(r634kz_558c40_retryable(e), "err {e}");
        }
        for e in fail {
            assert!(!r634kz_558c40_retryable(e), "err {e}");
        }
        assert!(!r634kz_558c40_retryable(0));
    }

    #[test]
    fn r634kz_55c0a0_profile() {
        assert_eq!(obs("55C0A0.inited"), [0; 7]);
        assert_eq!(obs("55C0A0.count"), [0; 7]);
        assert_eq!(obs("55C0A0.records"), [0; 7]);
        assert_eq!(obs("55C0A0.defw"), [0x280; 7]);
        assert_eq!(obs("55C0A0.defh"), [0x1E0; 7]);
        assert_eq!(obs("55C0A0.bb0"), [0; 7]);
        assert_eq!(obs("55C0A0.bb1"), [1; 7]);
        assert_eq!(obs("55C0A0.bb3"), [0; 7]);
        assert_eq!(obs("55C0A0.bb4"), [0; 7]);
        assert_eq!(obs("55C0A0.bb6"), [0; 7]);
        assert_eq!(obs("55C0A0.bb7"), [0; 7]);
        assert_eq!(obs("55C0A0.c44c5"), [120; 7]);
        assert!(!r634kz_55c0a0_in_range(-1, 0));
        assert!(!r634kz_55c0a0_in_range(0, 0));
        assert!(r634kz_55c0a0_in_range(0, 1));
        assert!(!r634kz_55c0a0_in_range(1, 1));
        assert!(r634kz_55c0a0_default_allowed(-1, 0));
        assert!(!r634kz_55c0a0_default_allowed(-1, 1));
        assert!(!r634kz_55c0a0_default_allowed(0, 0));
        assert_eq!(
            r634kz_55c0a0_flags(0x80 | 0x40 | 0x20, 0x0F),
            0x800 | 32 | 64 | 128 | 0x100 | 0x200 | 0x400
        );
        assert_eq!(r634kz_55c0a0_flags(0x04, 0x0F), 0x800 | 4);
        assert_eq!(r634kz_55c0a0_flags(0, 8), 0x800);
        assert_eq!(r634kz_55c0a0_default_flags(0, 0, 0, 0), 0);
        assert_eq!(r634kz_55c0a0_default_flags(1, 1, 2, 1), 2 | 4 | 8);
        assert_eq!(r634kz_55c0a0_default_flags(0, 0, 1, 1), 0);
    }

    #[test]
    fn r634kz_4dc260_map() {
        assert_eq!(obs("4DC260.s0"), [0x3F80_0000; 7]);
        assert_eq!(obs("4DC260.s1"), [0x3F80_0000; 7]);
        assert_eq!(obs("4DC260.s2"), [0x3F80_0000; 7]);
        assert_eq!(
            obs("4DC260.count"),
            [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F]
        );
        assert_eq!(obs("4DC260.nout"), [0x89, 0x89, 0x89, 0x89, 0x89, 0, 0x89]);
        assert_eq!(
            obs("4DC260.x0"),
            [
                0x3F48_10CD,
                0x3F48_10CD,
                0x3F48_10CD,
                0x3F48_10CD,
                0x3F48_10CD,
                0,
                0x3F48_10CD
            ]
        );
        assert_eq!(
            obs("4DC260.y0"),
            [
                0x3DEA_F9DE,
                0x3DEA_F9DE,
                0x3DEA_F9DE,
                0x3DEA_F9DE,
                0x3DEA_F9DE,
                0,
                0x3DEA_F9DE
            ]
        );
        assert_eq!(
            obs("4DC260.cx"),
            [
                0x4434_B8C6,
                0x4434_B8C6,
                0x4434_B8C6,
                0x4434_B8C6,
                0x4434_B8C6,
                0,
                0x4434_B8C6
            ]
        );
        close(f32::from_bits(obs("4DC260.cx")[0]), 722.887085);
        assert_eq!(
            obs("4DC260.cy"),
            [
                0x42D0_2ED0,
                0x42D0_2ED0,
                0x42D0_2ED0,
                0x42D0_2ED0,
                0x42D0_2ED0,
                0,
                0x42D0_2ED0
            ]
        );
        close(f32::from_bits(obs("4DC260.cy")[0]), 104.091431);
        close(f32::from_bits(obs_one("4DC260.half")), 0.5);
        assert_eq!(
            obs("4DC260.color"),
            [
                0xFFF1_FBFF,
                0xFFF1_FBFF,
                0xFFF1_FBFF,
                0xFFF1_FBFF,
                0xFFF1_FBFF,
                0,
                0xFFF1_FBFF
            ]
        );
        assert_eq!(obs("4DC260.c0"), [0x80D2_CFC6; 7]);
        assert_eq!(r634kz_4dc260_clamp_scale(0x3F00_0000), 0x3F80_0000);
        assert_eq!(r634kz_4dc260_clamp_scale(0x3F80_0000), 0x3F80_0000);
        assert_eq!(r634kz_4dc260_clamp_scale(0x4000_0000), 0x4000_0000);
        assert_eq!(r634kz_4dc260_clamp_scale(0x4100_0000), 0x4080_0000);
        assert_eq!(r634kz_4dc260_stride(1087), 8);
        assert_eq!(r634kz_4dc260_stride(-1087), -8);
        assert_eq!(r634kz_4dc260_point_count(1087, 8), 137);
        assert_eq!(r634kz_4dc260_point_count(0, 8), 1);
        close(r634kz_4dc260_center(1.0, 3.0), -2.0);
        assert_eq!(r634kz_4dc260_pack(0xF1, 0xFB, 0xFF), 0xFFF1_FBFF);
        assert_eq!(r634kz_4dc260_pack(0, 0, 0), 0xFF00_0000);
        assert_eq!(r634kz_4dc260_alpha(0), 24);
        assert_eq!(r634kz_4dc260_alpha(10), 40);
        assert_eq!(r634kz_4dc260_alpha(100), 255);
    }

    #[test]
    fn r634kz_448870_select() {
        assert_eq!(obs("448870.nracers"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            obs("448870.racers"),
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(
            obs("448870.count"),
            [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F]
        );
        assert_eq!(obs("448870.nobj"), [12, 12, 12, 12, 12, 0, 12]);
        assert_eq!(
            obs("448870.objs"),
            [
                0xFFFF_FFFE,
                0xFFFF_FFFE,
                0xFFFF_FFFE,
                0xFFFF_FFFE,
                0xFFFF_FFFE,
                0,
                0xFFFF_FFFE
            ]
        );
        close64(obs64("448870.dist.lo", "448870.dist.hi"), 0.8);
        assert!(r634kz_448870_slot_match(5, 5));
        assert!(r634kz_448870_slot_match(5, 4));
        assert!(r634kz_448870_slot_match(5, 6));
        assert!(!r634kz_448870_slot_match(5, 7));
        assert_eq!(r634kz_448870_wrap_below(0, 1087), 1086);
        assert_eq!(r634kz_448870_wrap_below(5, 1087), 4);
        assert_eq!(r634kz_448870_wrap_above(1086, 1087), 0);
        assert_eq!(r634kz_448870_wrap_above(5, 1087), 6);
        assert!(r634kz_448870_visible(0x03, 0.8));
        assert!(!r634kz_448870_visible(0x03, 0.79));
        assert!(!r634kz_448870_visible(0x43, 1.0));
        assert!(!r634kz_448870_visible(0x83, 1.0));
        assert!(!r634kz_448870_visible(0xE0, 1.0));
        assert!(!r634kz_448870_visible(0x00, 1.0));
        assert!(r634kz_448870_visible(0x0D, 1.0));
        assert_eq!(
            r634kz_448870_pos(
                [1.0, 2.0, 3.0],
                [10.0, 20.0, 30.0],
                2.0,
                [0.5, 0.25, 0.125],
                4.0
            ),
            [1.0 + 20.0 + 2.0, 2.0 + 40.0 + 1.0, 3.0 + 60.0 + 0.5]
        );
    }
}
