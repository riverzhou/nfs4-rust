//! Round 633 Batch KT -- dump-numeric alignment of 24 functions (397..448 B, T2, callers=0/1).
//!
//! Evidence is limited to the Hex-Rays body, the byte-pinned code in the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`, `kit.row(...)`, `kit.write_ledger(...)`;
//! never raw VA indexing), and the extracts in docs/data/*_state.json and the journal.
//! All 24 code ranges are byte-identical in 7/7 dumps (10132 bytes total).
//! The const tables below are the dumped globals/immediates that drive the models;
//! `R633KT_OBS` holds the observed dword in each of the seven dumps in `R633KT_DUMPS` order.

#![allow(dead_code)]

pub const R633KT_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R633KtFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R633KT_FUNCS: [R633KtFn; 24] = [
    R633KtFn {
        name: "sub_47F990",
        ea: 0x0047F990,
        size: 397,
        sha256: "bace903b8a9ffcbdb661e8b3f4e950af4fc45f98694deb0250913a2017eef9ad",
        fnv64: 0x45D10853FEA619E0,
        semantic: "control rebind: if a1!=0: 729284?49DD00(0.6f); 479F10; 726BB4=1; DEAD_CANCEL cb=47F3C0; for i<7C471C: 548660(i, 7267B4+64*i); 547C8C(_,236); 8 slider widgets (X,Y,Z,RotX,RotY,RotZ,SlideA,SlideB); 47F730(a1,0); DZ_JOYSEL cb=47F940 if 729284 else 47F8F0; return 0",
        test: "r633kt_47f990_control_setup",
    },
    R633KtFn {
        name: "sub_5847F4",
        ea: 0x005847F4,
        size: 398,
        sha256: "884d94c61e43a43d92ddccf7d70ceec8393677897e86a912acdae959211adc55",
        fnv64: 0x3D1DB18EA7F35567,
        semantic: "ring16 consume: if rd>=cap return -1; out=a3; pending=word[28]; if req<=pending: copy req entries from +30, shift tail down, pending-=req; else copy all; chunk=min(req-pending, max(cap-rd,0)); a1[2]=15*rd/28+a1[4]; 587F00; rd=rd+chunk-*a1; if space==chunk zero fill; else copy *a1<0 entries back to +30; return 1",
        test: "r633kt_5847f4_ring16_consume",
    },
    R633KtFn {
        name: "sub_586060",
        ea: 0x00586060,
        size: 398,
        sha256: "ba312942c0bad9b28b64240bacbe2de3e26a1eca1fb035d2d949894f9927ddd9",
        fnv64: 0xB7FD41868AF04535,
        semantic: "decoder drain: a1[849] ptr nonzero else -1; req<=0 ->1; while req>0: if rem(+3408)<=0: 588CE0(a1,1), rem=432; n=min(req,total(+3400)-pos(+3404),rem); 585E98(frame+1668+4*(432-rem),src,n); src+=2n; pos+=n; req-=n; rem-=n; if pos==total fetch 5C8F8C(+3396); null -> zero/clear return1; *p==0 -> header a1[1]=p[1], a1[2]=8, a1[0]=p+2; else 588BF4; pos=0; return1",
        test: "r633kt_586060_decoder_buffer",
    },
    R633KtFn {
        name: "sub_4715D0",
        ea: 0x004715D0,
        size: 399,
        sha256: "1bad48876dad9d7d8f25a7885f22be16dbb86ae993c34ce37febf6011a98b0a8",
        fnv64: 0x4958C4E627AA3D58,
        semantic: "camera bindings: copy 7C3C98..A4 (4 dwords) to 689E78..84; ESCAPE cb=4714C0; ASSISTS cb=530080(); if 729284==0: CAM1..CAM4 and CAM1c..CAM4c cb 541800/541840/541880/5418C0 repeated; return0",
        test: "r633kt_4715d0_camera_bindings",
    },
    R633KtFn {
        name: "sub_515B20",
        ea: 0x00515B20,
        size: 401,
        sha256: "fc0ef0f20c9ea602ed27d8ff32984295119b43f7619fab9e9e0d02c33c70b962",
        fnv64: 0xA2EB92914C886F8B,
        semantic: "join overlay: *a2=0; a1==3 -> *a2=1; a1!=1 ->0; sub_4819F0==1 -> *a2=1; text=4820E0, len=strlen+1; empty ->0; 547C8C(len-1,832); copy text to 853228; v11=4E5350(852758,text,515DE0,853228); if v11: find widget join in table 68DB34 stride 70 dwords from word[22]>>16 until table[i]==0; on match word[v13+26]=i-word[v13+24]; if v11 && word_853258!=1: byte_853250=0, 5163F0(1), else 515A70(59E755, word_853258!=1, i); return0",
        test: "r633kt_515b20_join_overlay",
    },
    R633KtFn {
        name: "sub_5831D4",
        ea: 0x005831D4,
        size: 401,
        sha256: "602c3c4042b7dc3a31326a6cf2d2d2277f824dc2a148c471bc506b45dcf9628e",
        fnv64: 0x1A7AB56792D15337,
        semantic: "ring f32 consume: if rd(a1[7])>=cap(a1[6]) return -1; out=a3; pending=a1[8]; if req>pending: copy pending floats from a1[9..] to out; chunk=min(req-pending,max(cap-rd,0)); a1[3]=15*rd/28+a1[5]; 565C10; rd=rd+chunk-*a1; if space==chunk: zero count; else copy *a1<0 entries back to a1[9..]; return1; else copy req from a1[9..], shift remaining down, pending-=req",
        test: "r633kt_5831d4_ringf32_consume",
    },
    R633KtFn {
        name: "sub_46F290",
        ea: 0x0046F290,
        size: 409,
        sha256: "e0a7964d74ece25cd453b8d941e3625dc0e94b2078a0d679baa061aa19b08ccc",
        fnv64: 0xCA2483BCD81BE76D,
        semantic: "import item: slot=689DAC; clear name byte at 689530[136*slot]; strncpy(a1+300); clear 689561[136*slot]; kind=HIBYTE(word[a1+36]): 4->4, 6->2, else 1; 68952C[34*slot]=kind; vtable+12(a2,a1+4,&v6,0)!=0 ->1; vtable+44(v6,589CE0) or vtable0(v6,5C95C0,&689448[slot]) !=0 -> close,return1; 46EF20(slot,9)!=0 -> close, ++689DAC, return1; else return 0",
        test: "r633kt_46f290_import_item",
    },
    R633KtFn {
        name: "sub_442780",
        ea: 0x00442780,
        size: 412,
        sha256: "2f2ed1c83182416b484c3fccb0dfd68e5d7ad3817e9efee924a40de7cbb3d473",
        fnv64: 0xF817887032CD16C0,
        semantic: "showcase menu flags: 441D20; 72B830=7C4B94; SHOWCASE flags |=1, clear if 472A50; CAR_COLOR_SELECT flags 0x81 if 472EA0||473090==1 else 0x7E; CAR_COLOR_CHANGE bit0 same condition; if 472BE0==0||472C30!=0: convertible options5/6 |=1, 7C4BA0=0; else options3 clears bit0, option4 &=0x7E; if 472C30!=0 7C4BA0=1; CARCOMPARE bit0 if 472EA0; return0",
        test: "r633kt_442780_showcase_flags",
    },
    R633KtFn {
        name: "sub_49BE40",
        ea: 0x0049BE40,
        size: 414,
        sha256: "42a30c81780d3034a36ebdf52fc65c290341d6247f209a9a3a46f17a1a3fd152",
        fnv64: 0x1551F6FC5A2C571F,
        semantic: "records sheets: 72B40C=7C4CE4; MMB/MMT flags |=0x80 unless mode==4; RecordDelete cb=49AE70; mode==3: HP sheet cb=49AFA0 word118=0, 72B3F0=two 534620, other sheet word118=3, lapbut/lapcas |=0x81; else: sheet cb=49B540 word118=0, HP word118=3, lap buttons &=0x7E",
        test: "r633kt_49be40_record_sheet",
    },
    R633KtFn {
        name: "sub_4A0780",
        ea: 0x004A0780,
        size: 414,
        sha256: "4fdf9f6bfc4a32a6c14d00fe7014ab77c78d7624cf6213d37ff04b1cfa2aec96",
        fnv64: 0x5936F09C17DDF348,
        semantic: "menu transition: 44FED0; 451930(72B700); if 4A1620()>=12: 530080(1)->72B654; 481E40(...,192); *a2=0; return0; else memset+4534E0->v19, strncpy(72B700), 4522C0; copy buffer to 7C4B30; 7C4B80=v17; 49F820(68BFA0,v19); *a2=1; 476730(2); 7C4CE0=68BE08[0]; 477540; 4509D0; 5057A0(v17); 450FC0(1,...,0); v23!=0: [5B86A4+96]=mainCr, 7C4CDC=679522>>16, 477220, 4C2870, 5057A0; else reset 7C4CDC/7C4B40/7C4B94=0, 682310=1, text=cr_show, 464850; return5",
        test: "r633kt_4a0780_menu_transition",
    },
    R633KtFn {
        name: "sub_549118",
        ea: 0x00549118,
        size: 416,
        sha256: "0fa6dc759869de42dcdccf39dc8a4540ac08cc607f6698914e75e6c6a30d7ace",
        fnv64: 0xE03AEEAE308F4547,
        semantic: "audio format init: a5!=0: clear 9E6D60/61 with 5487C0/54DCB0, 9E6D80; else flags=9E6D6C; v=9E6D78(a2)<=0 -> 9E6D68=v, 9E6D63=1, return0; rate from flags priority 0x800:22050, 0x400:16000, 0x1000:32000, 0x2000:-21436, 0x200:11025 else 9E6D68=-8; store rate at 9E6D70 low word, flags 9E6D64, atexit flag, 5651A8, 9E6DBC callback, 9E6D7C(flags,a2)->9E6D68; if >=0: 5487C0(5490F0)/flag60, 54DCB0/flag61, 9E6D68=0; flag63=1",
        test: "r633kt_549118_audio_format",
    },
    R633KtFn {
        name: "sub_584380",
        ea: 0x00584380,
        size: 426,
        sha256: "949e554d96c4292e3abe722f2cf174735eb205aaa616aba6bb58bbc353e8de29",
        fnv64: 0xB6780C803EC33634,
        semantic: "ring stereo s16->f32: if src(+28)==0 return -1; out(+24)=a4; while req>0: if pending(+40)!=0 583E90 consumes; else if rd(+36)+27>=cap(+32): if src!=1 advance 30*rd/28, rd+=28, overshoot shrinks req by 28-over and out by 8*over; 5C8F8C; read 4 s16 at src -> store floats +4..+16, rd=0, src+=8 else zero 2*req dwords; else 30*rd/28 + ptr -> +20, *(+0)=28, 565A90, req-=28, rd+=28; after loop out+=8*req; while req<0 store 8 bytes into +44+8*pending, pending++, out+=8; return1",
        test: "r633kt_584380_ring_stereo16",
    },
    R633KtFn {
        name: "sub_4E1890",
        ea: 0x004E1890,
        size: 427,
        sha256: "c797ac8c4e9cc17cfc1e7261ce83a4fa2cc06439f5222e017d2eaa5543124288",
        fnv64: 0xA44031E7CCEFEEED,
        semantic: "glow ini write: for i in 0..32: KeyName=\"glow%d\"; String=\"[%d,%d,%d,%d], %d, %d, %d, %0.2f, (%d, %d), T%d\" from dword 81ACF4[6i] bytes hi..lo, word+4>>16, bytes at +6/+7, float +8, signed /64 +12/+16, +20; WritePrivateProfileStringA(track glows, key, value, FileName(825830)); return last i",
        test: "r633kt_4e1890_glow_ini",
    },
    R633KtFn {
        name: "sub_584C0C",
        ea: 0x00584C0C,
        size: 429,
        sha256: "dc7438f8e2d690c1c40bc6fa0d62bc563516c33faf786f6706f722dc936af17b",
        fnv64: 0x6E0AF60918125FA4,
        semantic: "ring16 with sync: out=a3; pending=word+36; if req<=pending: copy req from +38, shift tail, pending-=req; return1; else copy all; limit=max(cap-rd-27,0), take=min(req-pending,limit); a1[8]=15*rd/28+a1[4]; 587F00; rd=rd+take-take; copy negative *a1 words from out to +38; pending=v23; out-=2*v19; if cap-rd<28: word148=word6, word150=word4, *(+152)=584A28; if v32>0 584A28(a1,v32,out); return1",
        test: "r633kt_584c0c_ring16_sync",
    },
    R633KtFn {
        name: "sub_586240",
        ea: 0x00586240,
        size: 429,
        sha256: "c761ffaa3d482692a9d2d49e86bf02011b1d6e1785703ce2c4ea97d672135f24",
        fnv64: 0x37740AB85D08A1D0,
        semantic: "decoder drain with 16-bit state: if +3408!=0 flush 5663E4; while req>0: if word+3412>=total(+3400): p=566348(+3404,...)->+3396; null: zero 2*req if acc!=0, pos=0,total=0, return acc; if *p!=0 588BF4 else a1[1]=p[1], a1[2]=8,a1[0]=p+2; pos=0; if(--rem at +3414<=0) 588CE0, rem=432; n=min(req,total-pos,rem); 585E98(a1+1668+4*(432-rem),src,n); src+=2n; pos+=n; acc+=n; req-=n; rem-=n; return acc",
        test: "r633kt_586240_decoder_buffer16",
    },
    R633KtFn {
        name: "sub_419300",
        ea: 0x00419300,
        size: 431,
        sha256: "e66b5f64286db754b866cd9ce85890402312d6ee21c6d7808fd9cc21bf5140ba",
        fnv64: 0x12929C77E042A98D,
        semantic: "state machine: if !41BC40() return0; switch word[1668]: 2/5 return state; 3: if 418E70(a1,2)==0&&418DC0==0 -> state=1; else if 418FE0!=0 -> state=4; 4: if 418FE0!=0: +2052=0,419880, if 418E70(a1,2)==0&&418DC0==0 -> state=1; else if 418FE0==0 -> state=3; default/1: state=1, run label4 pipeline, 418E70(a1,0)!=0 -> state=3, 418DC0!=0 -> state=3; return state/a1",
        test: "r633kt_419300_state_machine",
    },
    R633KtFn {
        name: "sub_4B3320",
        ea: 0x004B3320,
        size: 434,
        sha256: "e69befe1c640d2c84599ee7a370ca2962b922aabe054db71a8c2db084857908c",
        fnv64: 0x079D6DE53DA652EC,
        semantic: "font/asset slots: zero 741BB0/741BBC/741BAC/741BB4/741BA8; if 741BCC!=0: 54CF60(0,chr0); if 8287C0&1: 4B3180; channel= (8287C0&1)?4:7; 534AD0(channel,chr); 54CF60(glw0): 32x32 -> 534AD0(0,glw), 741BBC=size, 741BC0=12 else 741BBC=0; if mode 7C4BF4==4: 54CF60(shat): 64x64 -> 534AD0(channel,shat), 741BB0=0; 54CF60(engs): 32x32 -> 534AD0(7,engs), 741BB4=0; return a1",
        test: "r633kt_4b3320_asset_slots",
    },
    R633KtFn {
        name: "sub_583C84",
        ea: 0x00583C84,
        size: 434,
        sha256: "9a8cff8e80aa57d8059d17bb65e60a7dd090fb0ae58ed07df36e4b2c0af113b9",
        fnv64: 0x26DDE7AD1EF29CBC,
        semantic: "ring f32 stereo consume: if a1[9]>=a1[8] return -1; out=a3; if req > pending>>1: copy pending floats from a1[11..]; chunk=min(req-pending/2,max(a1[8]-a1[9],0)); a1[5]=30*a1[9]/28; 565A90; a1[9]+=chunk-*a1; if space==chunk: zero count 2*(...); else align v26=(v18%28)-28 (==-28->0), copy 2*v26<0 entries from out to a1[11..]; return1; else direct: n=2*req, copy n from a1[11..], shift remaining, pending-=n; return1",
        test: "r633kt_583c84_ringf32_stereo",
    },
    R633KtFn {
        name: "sub_585A20",
        ea: 0x00585A20,
        size: 435,
        sha256: "f7c262a376ceb0aa428913440a604987455dad730969a1823a584249499c9c5d",
        fnv64: 0x363E80576A7C3741,
        semantic: "ring stereo s16: if src(+20)==0 return -1; out(+16)=a4; while req>0: if pending(+32)!=0 585500 consumes; else if rd(+28)+27>=cap(+24): if src!=1: 30*rd/28 -> +12, *a1=28, 587FB0, rd+=28, over=rd-cap, req-=28-over, out-=4*over; 5C8F8C; read 4 words at src -> +6=w0,+4=w1,+10=w2,+8=w3, rd=0, src+=8 else zero 2*req words; else: 30*rd/28 -> +12, *a1=28, 587FB0, req-=28, rd+=28; after loop out+=4*req; while req<0: store 4 bytes at +36+4*pending, pending++, out+=4; return1",
        test: "r633kt_585a20_ring16_stereo",
    },
    R633KtFn {
        name: "sub_48ACD0",
        ea: 0x0048ACD0,
        size: 444,
        sha256: "0f0978d4f44c3ff15628b44fd5254b2bfee4198850f575466ed594105989c49e",
        fnv64: 0x825A9D93373D9D9A,
        semantic: "mouse/scale dispatch: dx=821B30-(word[a2+34]), dy=821B34-(word[a2+36]); if 487C50(a1)==0 or code<13 return 0; code==0x4800 -> 48AA60(a1,a2,0), return2; code==0x5000 -> 48A910(a1,a2,0), return2; code>13 other ->0; code==13: v9=2; 48ABA0(a1,dx,dy)!=0 ->2; if !48AC90 && char[a1+10]>=0 48B0E0(0); if count>=487C50 ->2; r=48AB00(a1,821B30,821B34): 0->2, 1->48AA60(a1,a2,1), 3->48A910(a1,a2,1); return2",
        test: "r633kt_48acd0_mouse_dispatch",
    },
    R633KtFn {
        name: "sub_583800",
        ea: 0x00583800,
        size: 444,
        sha256: "aa17dd86c03f48b31ae1d598d3c6b7082c86681bbfc146d3e7cc5f8ed0b3c568",
        fnv64: 0x95CDA06DFE727DCA,
        semantic: "ring s16 pairs -> f32: if src(+20)==0 return -1; out(+16)=a4; while req>0: if pending(+32)!=0 5833B0 consumes; else if rd(+28)+27>=cap(+24): if src!=1 && cap>rd: 15*rd/28 -> +12, *a1=28, 565C10, rd+=28, over=rd-cap, req-=28-over, out-=4*over; 5C8F8C; pair at src -> floats +4/+8, rd=0, src+=8 else zero req dwords; else: blocks=28*((cap-rd)/28); if req<blocks blocks=28*((req+27)/28); 15*rd/28 -> +12; *a1=blocks; 565C10; req-=blocks; rd+=blocks; after loop out+=4*req; while req<0 store dword +36+4*pending, pending++, out+=4; return1",
        test: "r633kt_583800_ringf32_pairs",
    },
    R633KtFn {
        name: "sub_4A96D0",
        ea: 0x004A96D0,
        size: 445,
        sha256: "f1897fc1d4d66ef2212d319721a98703261c067c12d3cf88176aab628f5fc66d",
        fnv64: 0x8CE39FC66486A577,
        semantic: "numeric edit: state=word+92; if state!=0: if !=1 return0; key<13 goto 4A8160(+128,15,key,+120,0); key==13: state=0,count=0, sscanf(+128,\"%f\",&v6); if byte+94==1 && (v6<+96||v6>+100) 4A9670(lo,hi), v5=0; if v5==1 store at **(+116), call +144 if nonzero; flags+8&=~0x20; return2; key==27: state=0,count=0,flags&=~0x20; return2; else 4A8160; return2; state==0: key!=13 or *(a1+116)==0 return0; state=1,count=0,memset a2, flags|=0x20; return2",
        test: "r633kt_4a96d0_numeric_input",
    },
    R633KtFn {
        name: "sub_4A8480",
        ea: 0x004A8480,
        size: 447,
        sha256: "29806024f207a360d93f67d2ed20b0f5c818bf9733d2cda20d63bb8b3820a301",
        fnv64: 0xD140658369490D3C,
        semantic: "text field draw: template v5[0..63]=7415D0 256B, v5[64]=a1; color=-13305387(0xFF34F9D5) if a2==0 else -7104(0xFFFFE440), |=0xFF000000; x=word[a1+12], y=word[a1+14]; 49F4B0(0); if *(a1+88)!=0 draw icon string at (49F240(...)+x,y,color); if *(a1+116)!=0: if edit state word+92==1: 49FA40(+124, v7+x,y,-1,*(+120),3,0xFF800000,1); else fmt \"%d %s\" for byte+104 1/2 with +108/+112 else \"%d\", draw at v7+x,y,color; return0",
        test: "r633kt_4a8480_text_field_draw",
    },
    R633KtFn {
        name: "sub_514C90",
        ea: 0x00514C90,
        size: 448,
        sha256: "bbad697c6d895364666293a1fe60d81cc5d19f16f1804ad92ff5deff53393ed9",
        fnv64: 0xF50C1F0E4220833B,
        semantic: "timer draw: t=byte[a3+a7+132]; if a2>=9 return0; color = *(a7+150)>>16==a4 ? 0xFFFFFFFF : (*(a1+1292)?0xFF34F9D5:0xFF800000); a3==0: 49F4F0(a1+4, a5+(t>>1),0,5,color,t), return1; a3==2: elapsed=difftime(time(),*(a1+48)); <0.01 ->0.01; sprintf(\"%.0f\", elapsed*(1/86400)); draw, return1; a3==1: elapsed from *(a1+44); <0.01 ->1.0; v=elapsed*(1/86400); <1.0 ->0; draw; return1; else return1",
        test: "r633kt_514c90_timer_draw",
    },
];

pub const R633KT_TOTAL_BYTES: u32 = 10132;

/// Dump observations: label, virtual address, seven dwords (order = R633KT_DUMPS).
pub struct R633KtObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R633KT_OBS: &[R633KtObs] = &[
    R633KtObs {
        label: "47F990.mode",
        ea: 0x00729284,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
        ],
    },
    R633KtObs {
        label: "47F990.count",
        ea: 0x007C471C,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R633KtObs {
        label: "47F990.flag",
        ea: 0x00726BB4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "47F990.slider",
        ea: 0x007267B4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "47F990.dead",
        ea: 0x00595FA2,
        vals: [
            0x44414544, 0x44414544, 0x44414544, 0x44414544, 0x44414544, 0x44414544, 0x44414544,
        ],
    },
    R633KtObs {
        label: "47F990.slr_x",
        ea: 0x00595FAE,
        vals: [
            0x45444C53, 0x45444C53, 0x45444C53, 0x45444C53, 0x45444C53, 0x45444C53, 0x45444C53,
        ],
    },
    R633KtObs {
        label: "47F990.joy",
        ea: 0x00596019,
        vals: [
            0x4A5F5A44, 0x4A5F5A44, 0x4A5F5A44, 0x4A5F5A44, 0x4A5F5A44, 0x4A5F5A44, 0x4A5F5A44,
        ],
    },
    R633KtObs {
        label: "4715D0.src0",
        ea: 0x007C3C98,
        vals: [
            0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000001, 0x00000001,
        ],
    },
    R633KtObs {
        label: "4715D0.src3",
        ea: 0x007C3CA4,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000002, 0x00000002,
        ],
    },
    R633KtObs {
        label: "4715D0.dst0",
        ea: 0x00689E78,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4715D0.dst3",
        ea: 0x00689E84,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4715D0.escape",
        ea: 0x0059443A,
        vals: [
            0x61637365, 0x61637365, 0x61637365, 0x61637365, 0x61637365, 0x61637365, 0x61637365,
        ],
    },
    R633KtObs {
        label: "4715D0.cam1c",
        ea: 0x0059445D,
        vals: [
            0x316D6163, 0x316D6163, 0x316D6163, 0x316D6163, 0x316D6163, 0x316D6163, 0x316D6163,
        ],
    },
    R633KtObs {
        label: "515B20.table0",
        ea: 0x0068DB34,
        vals: [
            0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000006, 0x00000004,
        ],
    },
    R633KtObs {
        label: "515B20.state",
        ea: 0x00852758,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "515B20.dst",
        ea: 0x00853228,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "515B20.flags",
        ea: 0x00853250,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "515B20.state_word",
        ea: 0x00853258,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "515B20.join",
        ea: 0x0059E750,
        vals: [
            0x6E696F6A, 0x6E696F6A, 0x6E696F6A, 0x6E696F6A, 0x6E696F6A, 0x6E696F6A, 0x6E696F6A,
        ],
    },
    R633KtObs {
        label: "46F290.count",
        ea: 0x00689DAC,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R633KtObs {
        label: "46F290.kind0",
        ea: 0x0068952C,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R633KtObs {
        label: "46F290.name",
        ea: 0x00689530,
        vals: [
            0x65726957, 0x65726957, 0x65726957, 0x65726957, 0x65726957, 0x65726957, 0x65726957,
        ],
    },
    R633KtObs {
        label: "46F290.ptr0",
        ea: 0x00689448,
        vals: [
            0x0DB97664, 0x181A2F1C, 0x181929AC, 0x1819DC8C, 0x18185D44, 0x06FEDBE4, 0x17FB5514,
        ],
    },
    R633KtObs {
        label: "46F290.guid",
        ea: 0x00589CE0,
        vals: [
            0x00000018, 0x00000018, 0x00000018, 0x00000018, 0x00000018, 0x00000018, 0x00000018,
        ],
    },
    R633KtObs {
        label: "46F290.vt",
        ea: 0x005C95C0,
        vals: [
            0x5944E682, 0x5944E682, 0x5944E682, 0x5944E682, 0x5944E682, 0x5944E682, 0x5944E682,
        ],
    },
    R633KtObs {
        label: "442780.show",
        ea: 0x007C4B94,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "442780.ba0",
        ea: 0x007C4BA0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "442780.out",
        ea: 0x0072B830,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "442780.showcase",
        ea: 0x00592CD3,
        vals: [
            0x776F6873, 0x776F6873, 0x776F6873, 0x776F6873, 0x776F6873, 0x776F6873, 0x776F6873,
        ],
    },
    R633KtObs {
        label: "442780.color",
        ea: 0x00592CDC,
        vals: [
            0x5F524143, 0x5F524143, 0x5F524143, 0x5F524143, 0x5F524143, 0x5F524143, 0x5F524143,
        ],
    },
    R633KtObs {
        label: "442780.cmp",
        ea: 0x00592D52,
        vals: [
            0x63726163, 0x63726163, 0x63726163, 0x63726163, 0x63726163, 0x63726163, 0x63726163,
        ],
    },
    R633KtObs {
        label: "49BE40.ce4",
        ea: 0x007C4CE4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "49BE40.mode",
        ea: 0x007C4BF4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "49BE40.sort",
        ea: 0x0072B3F0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "49BE40.out",
        ea: 0x0072B40C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "49BE40.rec",
        ea: 0x0072B418,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "49BE40.records",
        ea: 0x0059781E,
        vals: [
            0x4F434552, 0x4F434552, 0x4F434552, 0x4F434552, 0x4F434552, 0x4F434552, 0x4F434552,
        ],
    },
    R633KtObs {
        label: "49BE40.lapbut",
        ea: 0x0059782C,
        vals: [
            0x4F434552, 0x4F434552, 0x4F434552, 0x4F434552, 0x4F434552, 0x4F434552, 0x4F434552,
        ],
    },
    R633KtObs {
        label: "4A0780.b40",
        ea: 0x007C4B40,
        vals: [
            0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A,
        ],
    },
    R633KtObs {
        label: "4A0780.cdc",
        ea: 0x007C4CDC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4A0780.g2310",
        ea: 0x00682310,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4A0780.ce0",
        ea: 0x007C4CE0,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R633KtObs {
        label: "4A0780.be08",
        ea: 0x0068BE08,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4A0780.b654",
        ea: 0x0072B654,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4A0780.b30",
        ea: 0x007C4B30,
        vals: [
            0x65766952, 0x65766952, 0x65766952, 0x65766952, 0x65766952, 0x65766952, 0x65766952,
        ],
    },
    R633KtObs {
        label: "4A0780.b80",
        ea: 0x007C4B80,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R633KtObs {
        label: "4A0780.u679522",
        ea: 0x00679522,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4A0780.crshow",
        ea: 0x00597AA9,
        vals: [
            0x735F7263, 0x735F7263, 0x735F7263, 0x735F7263, 0x735F7263, 0x735F7263, 0x735F7263,
        ],
    },
    R633KtObs {
        label: "4A0780.maincr",
        ea: 0x00597AB1,
        vals: [
            0x6E69616D, 0x6E69616D, 0x6E69616D, 0x6E69616D, 0x6E69616D, 0x6E69616D, 0x6E69616D,
        ],
    },
    R633KtObs {
        label: "549118.bytes60",
        ea: 0x009E6D60,
        vals: [
            0x01010101, 0x01010101, 0x01010101, 0x01010101, 0x01010101, 0x01010101, 0x01010101,
        ],
    },
    R633KtObs {
        label: "549118.d64",
        ea: 0x009E6D64,
        vals: [
            0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000808,
        ],
    },
    R633KtObs {
        label: "549118.d68",
        ea: 0x009E6D68,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "549118.d6c",
        ea: 0x009E6D6C,
        vals: [
            0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000808,
        ],
    },
    R633KtObs {
        label: "549118.d70",
        ea: 0x009E6D70,
        vals: [
            0x00005622, 0x00005622, 0x00005622, 0x00005622, 0x00005622, 0x00005622, 0x00005622,
        ],
    },
    R633KtObs {
        label: "549118.dbc",
        ea: 0x009E6DBC,
        vals: [
            0x00568500, 0x00568500, 0x00568500, 0x00568500, 0x00568500, 0x00568500, 0x00568500,
        ],
    },
    R633KtObs {
        label: "4E1890.e0p",
        ea: 0x0081ACF4,
        vals: [
            0xFFDEEAEB, 0xFFDEEAEB, 0xFFDEEAEB, 0xFFDEEAEB, 0xFFDEEAEB, 0x00000000, 0xFFDEEAEB,
        ],
    },
    R633KtObs {
        label: "4E1890.e0f",
        ea: 0x0081ACFC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4E1890.e1p",
        ea: 0x0081AD0C,
        vals: [
            0xB9FFFFFF, 0xB9FFFFFF, 0xB9FFFFFF, 0xB9FFFFFF, 0xB9FFFFFF, 0x00000000, 0xB9FFFFFF,
        ],
    },
    R633KtObs {
        label: "4E1890.e1w",
        ea: 0x0081AD10,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
        ],
    },
    R633KtObs {
        label: "4E1890.e1f",
        ea: 0x0081AD14,
        vals: [
            0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000,
        ],
    },
    R633KtObs {
        label: "4E1890.e2p",
        ea: 0x0081AD24,
        vals: [
            0xFFFFFFD2, 0xFFFFFFD2, 0xFFFFFFD2, 0xFFFFFFD2, 0xFFFFFFD2, 0x00000000, 0xFFFFFFD2,
        ],
    },
    R633KtObs {
        label: "4E1890.e2f",
        ea: 0x0081AD2C,
        vals: [
            0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x40A00000, 0x00000000, 0x40A00000,
        ],
    },
    R633KtObs {
        label: "4E1890.trackglows",
        ea: 0x00599F46,
        vals: [
            0x63617274, 0x63617274, 0x63617274, 0x63617274, 0x63617274, 0x63617274, 0x63617274,
        ],
    },
    R633KtObs {
        label: "4B3320.gate",
        ea: 0x00741BCC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x067E5070, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4B3320.flags",
        ea: 0x008287C0,
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
        ],
    },
    R633KtObs {
        label: "4B3320.bb0",
        ea: 0x00741BB0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4B3320.bbc",
        ea: 0x00741BBC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4B3320.bc0",
        ea: 0x00741BC0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4B3320.ba8",
        ea: 0x00741BA8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4B3320.bb4",
        ea: 0x00741BB4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "4B3320.chr",
        ea: 0x0059873E,
        vals: [
            0x30726863, 0x30726863, 0x30726863, 0x30726863, 0x30726863, 0x30726863, 0x30726863,
        ],
    },
    R633KtObs {
        label: "4B3320.shat",
        ea: 0x00598748,
        vals: [
            0x74616873, 0x74616873, 0x74616873, 0x74616873, 0x74616873, 0x74616873, 0x74616873,
        ],
    },
    R633KtObs {
        label: "48ACD0.x",
        ea: 0x00821B30,
        vals: [
            0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x00000167, 0x00000038,
        ],
    },
    R633KtObs {
        label: "48ACD0.y",
        ea: 0x00821B34,
        vals: [
            0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000000CA, 0x00000067,
        ],
    },
    R633KtObs {
        label: "4A8480.template",
        ea: 0x007415D0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KtObs {
        label: "514C90.fmin",
        ea: 0x0059E69B,
        vals: [
            0x3C23D70A, 0x3C23D70A, 0x3C23D70A, 0x3C23D70A, 0x3C23D70A, 0x3C23D70A, 0x3C23D70A,
        ],
    },
    R633KtObs {
        label: "514C90.sc_lo",
        ea: 0x0059E69F,
        vals: [
            0xA0CE5129, 0xA0CE5129, 0xA0CE5129, 0xA0CE5129, 0xA0CE5129, 0xA0CE5129, 0xA0CE5129,
        ],
    },
    R633KtObs {
        label: "514C90.sc_hi",
        ea: 0x0059E6A3,
        vals: [
            0x3EE845C8, 0x3EE845C8, 0x3EE845C8, 0x3EE845C8, 0x3EE845C8, 0x3EE845C8, 0x3EE845C8,
        ],
    },
];

pub fn r633kt_obs(label: &str) -> [u32; 7] {
    for o in R633KT_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// Numeric models derived from the dumped code and globals
// ---------------------------------------------------------------------------

// ------------------------------- 47F990 ------------------------------------

pub const R633KT_47F990_STEP_F32_BITS: u32 = 0x3F19_999A;
pub const R633KT_47F990_SLIDERS: usize = 8;
pub const R633KT_47F990_SLIDER_DWORD_STRIDE: u32 = 16;
pub const R633KT_47F990_SLIDER0: u32 = 0x0072_67B4;
pub const R633KT_47F990_SLIDER_LINE: u32 = 236;
pub const R633KT_47F990_JOY_CB: [u32; 2] = [0x0047_F940, 0x0047_F8F0];
pub const R633KT_47F990_DEAD_CB: u32 = 0x0047_F3C0;

pub fn r633kt_47f990_slider_addr(i: u32) -> u32 {
    R633KT_47F990_SLIDER0 + 4 * R633KT_47F990_SLIDER_DWORD_STRIDE * i
}

pub fn r633kt_47f990_joy_cb(flag_729284: u32) -> u32 {
    if flag_729284 != 0 {
        R633KT_47F990_JOY_CB[0]
    } else {
        R633KT_47F990_JOY_CB[1]
    }
}

pub fn r633kt_47f990_stepped(feature_on: bool) -> bool {
    feature_on
}

// ------------------------------- 5847F4 ------------------------------------

pub const R633KT_5847F4_ENTRY_BYTES: u32 = 2;
pub const R633KT_5847F4_DATA_OFF: u32 = 30;
pub const R633KT_5847F4_PENDING_OFF: u32 = 28;
pub const R633KT_5847F4_SCALE_NUM: i32 = 15;
pub const R633KT_5847F4_SCALE_DEN: i32 = 28;

pub fn r633kt_5847f4_precheck(rd: i32, cap: i32) -> i32 {
    if rd >= cap {
        -1
    } else {
        0
    }
}

pub fn r633kt_5847f4_take(pending: u32, requested: u32) -> u32 {
    pending.min(requested)
}

pub fn r633kt_5847f4_scaled(rd: i32) -> i32 {
    R633KT_5847F4_SCALE_NUM * rd / R633KT_5847F4_SCALE_DEN
}

pub fn r633kt_5847f4_space(cap: i32, rd: i32) -> i32 {
    (cap - rd).max(0)
}

pub fn r633kt_5847f4_extra(space: i32, requested: i32, pending: u32) -> i32 {
    let remaining = (requested - pending as i32).max(0);
    space.min(remaining).max(0)
}

pub fn r633kt_5847f4_ring_offset(i: u32) -> u32 {
    R633KT_5847F4_DATA_OFF + R633KT_5847F4_ENTRY_BYTES * i
}

pub fn r633kt_5847f4_consume(
    pending: &mut u32,
    requested: u32,
    data: &mut Vec<u16>,
    out: &mut Vec<u16>,
) -> u32 {
    let n = (*pending).min(requested) as usize;
    out.extend(data.drain(..n));
    *pending -= n as u32;
    n as u32
}

// ------------------------------- 586060 ------------------------------------

pub const R633KT_586060_PTR_OFF: u32 = 3396;
pub const R633KT_586060_TOTAL_OFF: u32 = 3400;
pub const R633KT_586060_POS_OFF: u32 = 3404;
pub const R633KT_586060_REM_OFF: u32 = 3408;
pub const R633KT_586060_BASE_OFF: u32 = 1668;
pub const R633KT_586060_CHUNK: i32 = 432;

pub fn r633kt_586060_precheck(has_ptr: bool, requested: i32) -> i32 {
    if !has_ptr {
        -1
    } else if requested <= 0 {
        1
    } else {
        0
    }
}

pub fn r633kt_586060_chunk(requested: i32, total: i32, pos: i32, rem: i32) -> i32 {
    let avail = (total - pos).max(0);
    requested.min(avail).min(rem.max(0)).max(0)
}

pub fn r633kt_586060_frame_offset(rem: i32) -> u32 {
    R633KT_586060_BASE_OFF + 4 * (R633KT_586060_CHUNK - rem) as u32
}

pub fn r633kt_586060_narrow_header(second: u8, ptr: u32) -> (u32, u32, u32) {
    (second as u32, 8, ptr + 2)
}

pub fn r633kt_586060_zeroed_words(requested: i32) -> i32 {
    2 * requested
}

// ------------------------------- 4715D0 ------------------------------------

pub const R633KT_4715D0_SRC: u32 = 0x007C_3C98;
pub const R633KT_4715D0_DST: u32 = 0x0068_9E78;
pub const R633KT_4715D0_DWORDS: u32 = 4;
pub const R633KT_4715D0_CAM_CB: [u32; 4] = [0x0054_1800, 0x0054_1840, 0x0054_1880, 0x0054_18C0];
pub const R633KT_4715D0_CAM_NAMES: [&str; 8] = [
    "cam1", "cam2", "cam3", "cam4", "cam1c", "cam2c", "cam3c", "cam4c",
];
pub const R633KT_4715D0_ESCAPE_CB: u32 = 0x0047_14C0;

pub fn r633kt_4715d0_cam_cb(i: usize) -> Option<u32> {
    if i < R633KT_4715D0_CAM_NAMES.len() {
        Some(R633KT_4715D0_CAM_CB[i % 4])
    } else {
        None
    }
}

pub fn r633kt_4715d0_cams_visible(flag_729284: u32) -> bool {
    flag_729284 == 0
}

// ------------------------------- 515B20 ------------------------------------

pub const R633KT_515B20_CTX: u32 = 0x0085_2758;
pub const R633KT_515B20_DST: u32 = 0x0085_3228;
pub const R633KT_515B20_FLAG_BYTE: u32 = 0x0085_3250;
pub const R633KT_515B20_STATE_WORD: u32 = 0x0085_3258;
pub const R633KT_515B20_TABLE: u32 = 0x0068_DB34;
pub const R633KT_515B20_TABLE_STRIDE_DWORDS: u32 = 70;
pub const R633KT_515B20_TABLE_STRIDE_BYTES: u32 = 280;
pub const R633KT_515B20_LINE_SEP: u32 = 832;
pub const R633KT_515B20_JOIN_WIDGET: &str = "join";

pub fn r633kt_515b20_early(a1: u32, sub_4819f0_is_1: bool) -> Option<u8> {
    if a1 != 1 {
        Some(if a1 == 3 { 1 } else { 0 })
    } else if sub_4819f0_is_1 {
        Some(1)
    } else {
        None
    }
}

pub fn r633kt_515b20_slot_offset(slot: u32) -> u32 {
    slot * R633KT_515B20_TABLE_STRIDE_BYTES
}

pub fn r633kt_515b20_find_widget(table: &[u32], start: u32, target: &[u32]) -> Option<u32> {
    let stride = R633KT_515B20_TABLE_STRIDE_DWORDS as usize;
    let mut i = start as usize;
    loop {
        let base = i * stride;
        if table.get(base).copied().unwrap_or(0) == 0 {
            return None;
        }
        if base + target.len() <= table.len() && &table[base..base + target.len()] == target {
            return Some(i as u32);
        }
        i += 1;
    }
}

pub fn r633kt_515b20_relative(i: u32, base: u32) -> u16 {
    (i as u16).wrapping_sub(base as u16)
}

pub fn r633kt_515b20_error(v11: bool, state_word: u16) -> bool {
    v11 && state_word != 1
}

pub fn r633kt_515b20_text_len(strlen_plus_1: u32) -> u32 {
    strlen_plus_1.saturating_sub(1)
}

// ------------------------------- 5831D4 ------------------------------------

pub const R633KT_5831D4_ENTRY_BYTES: u32 = 4;
pub const R633KT_5831D4_DATA_OFF: u32 = 36;
pub const R633KT_5831D4_PENDING_OFF: u32 = 32;
pub const R633KT_5831D4_OUT_OFF: u32 = 16;

pub fn r633kt_5831d4_precheck(rd: i32, cap: i32) -> i32 {
    if rd >= cap {
        -1
    } else {
        0
    }
}

pub fn r633kt_5831d4_scaled(rd: i32) -> i32 {
    15 * rd / 28
}

pub fn r633kt_5831d4_space(cap: i32, rd: i32) -> i32 {
    (cap - rd).max(0)
}

pub fn r633kt_5831d4_extra(space: i32, requested: i32, pending: u32) -> i32 {
    let remaining = (requested - pending as i32).max(0);
    space.min(remaining).max(0)
}

pub fn r633kt_5831d4_data_offset(i: u32) -> u32 {
    R633KT_5831D4_DATA_OFF + R633KT_5831D4_ENTRY_BYTES * i
}

pub fn r633kt_5831d4_consume(
    pending: &mut u32,
    requested: u32,
    data: &mut Vec<u32>,
    out: &mut Vec<u32>,
) -> u32 {
    let n = (*pending).min(requested) as usize;
    out.extend(data.drain(..n));
    *pending -= n as u32;
    n as u32
}

// ------------------------------- 46F290 ------------------------------------

pub const R633KT_46F290_NAME_BASE: u32 = 0x0068_9530;
pub const R633KT_46F290_KIND_BASE: u32 = 0x0068_952C;
pub const R633KT_46F290_PTR_BASE: u32 = 0x0068_9448;
pub const R633KT_46F290_STRIDE_BYTES: u32 = 136;
pub const R633KT_46F290_STRIDE_DWORDS: u32 = 34;
pub const R633KT_46F290_NAME_OFFSET: u32 = 4;
pub const R633KT_46F290_SOURCE_NAME_OFF: u32 = 300;
pub const R633KT_46F290_PROBE_ITEM: u32 = 9;

pub fn r633kt_46f290_kind(hi: u8) -> u32 {
    match hi {
        4 => 4,
        6 => 2,
        _ => 1,
    }
}

pub fn r633kt_46f290_slot_bytes(slot: u32) -> u32 {
    slot * R633KT_46F290_STRIDE_BYTES
}

pub fn r633kt_46f290_kind_word(slot: u32) -> u32 {
    R633KT_46F290_KIND_BASE + R633KT_46F290_STRIDE_BYTES * slot
}

pub fn r633kt_46f290_name_word(slot: u32) -> u32 {
    R633KT_46F290_NAME_BASE + R633KT_46F290_STRIDE_BYTES * slot
}

pub fn r633kt_46f290_finish(
    slot: u32,
    vtable12_ok: bool,
    open_ok: bool,
    meth9_ok: bool,
) -> (u32, u32) {
    if !vtable12_ok || !open_ok {
        (slot, 1)
    } else if !meth9_ok {
        (slot + 1, 1)
    } else {
        (slot, 0)
    }
}

// ------------------------------- 442780 ------------------------------------

pub const R633KT_442780_FLAG_BIT0: u8 = 0x01;
pub const R633KT_442780_FLAG_81: u8 = 0x81;
pub const R633KT_442780_FLAG_7E: u8 = 0x7E;

pub fn r633kt_442780_set(current: u8, mask: u8) -> u8 {
    current | mask
}

pub fn r633kt_442780_clear(current: u8, mask: u8) -> u8 {
    current & !mask
}

pub fn r633kt_442780_color_select(current: u8, on: bool) -> u8 {
    if on {
        current | 0x81
    } else {
        current & 0x7E
    }
}

pub fn r633kt_442780_color_change(current: u8, on: bool) -> u8 {
    if on {
        current | 0x01
    } else {
        current & !0x01
    }
}

pub fn r633kt_442780_showcase(current: u8, hidden: bool) -> u8 {
    let shown = current | 0x01;
    if hidden {
        shown & !0x01
    } else {
        shown
    }
}

pub fn r633kt_442780_convertible_branch(be0_is_zero: bool, c30_nonzero: bool) -> bool {
    be0_is_zero || c30_nonzero
}

pub fn r633kt_442780_ba0(be0_is_zero: bool, c30_nonzero: bool, previous: u32) -> u32 {
    if c30_nonzero {
        1
    } else if be0_is_zero {
        0
    } else {
        previous
    }
}

// ------------------------------- 49BE40 ------------------------------------

pub const R633KT_49BE40_FLAG_80: u8 = 0x80;
pub const R633KT_49BE40_FLAG_81: u8 = 0x81;
pub const R633KT_49BE40_CLEAR_7E: u8 = 0x7E;
pub const R633KT_49BE40_CB_HP: u32 = 0x0049_AFA0;
pub const R633KT_49BE40_CB_REC: u32 = 0x0049_B540;
pub const R633KT_49BE40_CB_DELETE: u32 = 0x0049_AE70;
pub const R633KT_49BE40_MODE_RECORDS: u32 = 3;
pub const R633KT_49BE40_MODE_MM: u32 = 4;

pub fn r633kt_49be40_mmb_flag(mode: u32, current: u8) -> u8 {
    let flagged = current | R633KT_49BE40_FLAG_80;
    if mode == R633KT_49BE40_MODE_MM {
        flagged & !R633KT_49BE40_FLAG_80
    } else {
        flagged
    }
}

pub fn r633kt_49be40_side_flag(mode: u32, current: u8) -> u8 {
    if mode == R633KT_49BE40_MODE_RECORDS {
        current | R633KT_49BE40_FLAG_81
    } else {
        current & R633KT_49BE40_CLEAR_7E
    }
}

pub fn r633kt_49be40_is_hp(mode: u32, is_hp: bool) -> bool {
    let active = if mode == R633KT_49BE40_MODE_RECORDS {
        is_hp
    } else {
        !is_hp
    };
    active
}

pub fn r633kt_49be40_sheet_cb(mode: u32, is_hp: bool) -> Option<u32> {
    if r633kt_49be40_is_hp(mode, is_hp) {
        Some(if is_hp {
            R633KT_49BE40_CB_HP
        } else {
            R633KT_49BE40_CB_REC
        })
    } else {
        None
    }
}

pub fn r633kt_49be40_sheet_word(mode: u32, is_hp: bool) -> u16 {
    if r633kt_49be40_is_hp(mode, is_hp) {
        0
    } else {
        3
    }
}

// ------------------------------- 4A0780 ------------------------------------

pub const R633KT_4A0780_RESULT: u32 = 5;
pub const R633KT_4A0780_EARLY_GATE: u32 = 12;
pub const R633KT_4A0780_B654: u32 = 0x0072_B654;
pub const R633KT_4A0780_B80: u32 = 0x007C_4B80;
pub const R633KT_4A0780_B30: u32 = 0x007C_4B30;

pub fn r633kt_4a0780_early(v23: u32) -> bool {
    v23 >= R633KT_4A0780_EARLY_GATE
}

pub fn r633kt_4a0780_text(v23: u32, maincr: u32, crshow: u32) -> u32 {
    if v23 != 0 {
        maincr
    } else {
        crshow
    }
}

pub fn r633kt_4a0780_branch(
    v23: u32,
    unk_679522: u32,
    prev_b40: u32,
    prev_cdc: u32,
    prev_b94: u32,
) -> (u32, u32, u32, bool) {
    if v23 != 0 {
        (prev_b40, unk_679522 >> 16, prev_b94, false)
    } else {
        (0, 0, 0, true)
    }
}

// ------------------------------- 549118 ------------------------------------

pub const R633KT_549118_RATE_22050: u16 = 22050;
pub const R633KT_549118_RATE_16000: u16 = 16000;
pub const R633KT_549118_RATE_32000: u16 = 32000;
pub const R633KT_549118_RATE_44100: u16 = 44100;
pub const R633KT_549118_RATE_11025: u16 = 11025;
pub const R633KT_549118_ERR_RATE: i32 = -8;
pub const R633KT_549118_ERR_GENERIC: i32 = -8;

pub fn r633kt_549118_rate(flags: u32) -> Option<u16> {
    if flags & 0x800 != 0 {
        Some(R633KT_549118_RATE_22050)
    } else if flags & 0x400 != 0 {
        Some(R633KT_549118_RATE_16000)
    } else if flags & 0x1000 != 0 {
        Some(R633KT_549118_RATE_32000)
    } else if flags & 0x2000 != 0 {
        Some(R633KT_549118_RATE_44100)
    } else if flags & 0x200 != 0 {
        Some(R633KT_549118_RATE_11025)
    } else {
        None
    }
}

pub fn r633kt_549118_error_rc(rate: Option<u16>) -> i32 {
    if rate.is_some() {
        0
    } else {
        R633KT_549118_ERR_RATE
    }
}

pub fn r633kt_549118_lowword_s16(v: i32) -> u16 {
    v as u16
}

// ------------------------------- 584380 ------------------------------------

pub const R633KT_584380_FRAME: i32 = 28;
pub const R633KT_584380_LAST: i32 = 27;
pub const R633KT_584380_DWORDS_PER_FRAME: i32 = 8;
pub const R633KT_584380_SAMPLES: usize = 4;

pub fn r633kt_584380_precheck(src: u32) -> i32 {
    if src == 0 {
        -1
    } else {
        0
    }
}

pub fn r633kt_584380_scaled(rd: i32) -> i32 {
    30 * rd / 28
}

pub fn r633kt_584380_need_new(rd: i32, cap: i32) -> bool {
    rd + R633KT_584380_LAST >= cap
}

pub fn r633kt_584380_overshoot(rd: i32, cap: i32) -> i32 {
    (rd + R633KT_584380_FRAME - cap).max(0)
}

pub fn r633kt_584380_retreat(out: u32, over: i32) -> u32 {
    (out as i32 - R633KT_584380_DWORDS_PER_FRAME * over) as u32
}

pub fn r633kt_584380_s16_to_f32(w: i16) -> f32 {
    w as f32
}

pub fn r633kt_584380_zero_dwords(v4: i32) -> i32 {
    2 * v4
}

// ------------------------------- 4E1890 ------------------------------------

pub const R633KT_4E1890_COUNT: u32 = 32;
pub const R633KT_4E1890_RECORD_BYTES: u32 = 24;
pub const R633KT_4E1890_BASE: u32 = 0x0081_ACF4;
pub const R633KT_4E1890_FILE_NAME: u32 = 0x0082_5830;
pub const R633KT_4E1890_KEY_PREFIX: &str = "glow";

pub fn r633kt_4e1890_key(i: u32) -> String {
    format!("{}{i}", R633KT_4E1890_KEY_PREFIX)
}

pub fn r633kt_4e1890_record(i: u32) -> u32 {
    R633KT_4E1890_BASE + R633KT_4E1890_RECORD_BYTES * i
}

pub fn r633kt_4e1890_unpack(d: u32) -> [u8; 4] {
    [d as u8, (d >> 8) as u8, (d >> 16) as u8, (d >> 24) as u8]
}

pub fn r633kt_4e1890_div64(x: i32) -> i32 {
    x / 64
}

pub fn r633kt_4e1890_format() -> &'static str {
    "[%d,%d,%d,%d], %d, %d, %d, %0.2f, (%d, %d), T%d"
}

// ------------------------------- 584C0C ------------------------------------

pub const R633KT_584C0C_PENDING_OFF: u32 = 36;
pub const R633KT_584C0C_DATA_OFF: u32 = 38;
pub const R633KT_584C0C_LOW_SPACE: i32 = 28;
pub const R633KT_584C0C_SYNC_CB: u32 = 0x0058_4A28;

pub fn r633kt_584c0c_limit(cap: i32, rd: i32) -> i32 {
    (cap - rd - 27).max(0)
}

pub fn r633kt_584c0c_take(limit: i32, remaining: i32) -> i32 {
    limit.min(remaining).max(0)
}

pub fn r633kt_584c0c_scaled(rd: i32) -> i32 {
    15 * rd / 28
}

pub fn r633kt_584c0c_low_space(cap: i32, rd_after: i32) -> bool {
    cap - rd_after < R633KT_584C0C_LOW_SPACE
}

pub fn r633kt_584c0c_sync_words(word4: u16, word6: u16) -> (u16, u16) {
    (word6, word4)
}

pub fn r633kt_584c0c_direct(pending: u16, requested: u32) -> bool {
    requested <= pending as u32
}

pub fn r633kt_584c0c_take_direct(pending: u16, requested: u32) -> u32 {
    (pending as u32).min(requested)
}

// ------------------------------- 586240 ------------------------------------

pub const R633KT_586240_BASE_OFF: u32 = 1668;
pub const R633KT_586240_TOTAL_OFF: u32 = 3400;
pub const R633KT_586240_POS_OFF: u32 = 3412;
pub const R633KT_586240_REM_OFF: u32 = 3414;
pub const R633KT_586240_ACC_OFF: u32 = 3408;
pub const R633KT_586240_SRC_OFF: u32 = 3396;
pub const R633KT_586240_CHUNK: u32 = 432;

pub fn r633kt_586240_chunk(requested: i32, total: i32, pos: u16, rem: u16) -> i32 {
    let avail = (total - pos as i32).max(0);
    requested.min(avail).min(rem as i32).max(0)
}

pub fn r633kt_586240_refill_needed(pos: u16, total: i32) -> bool {
    pos as i32 >= total
}

pub fn r633kt_586240_buffer_offset(rem: i32) -> u32 {
    R633KT_586240_BASE_OFF + 4 * (R633KT_586240_CHUNK as i32 - rem) as u32
}

pub fn r633kt_586240_null_reset(acc: u32) -> (u32, u16, u32) {
    (0, 0, acc)
}

// ------------------------------- 419300 ------------------------------------

pub const R633KT_419300_STATE_OFF: u32 = 1668;
pub const R633KT_419300_SCRATCH_OFF: u32 = 2052;

#[derive(Clone, Copy, Debug)]
pub struct R633Kt419Flags {
    pub enabled: bool,
    pub e0_zero: bool,
    pub e2_zero: bool,
    pub dc_zero: bool,
    pub fe_zero: bool,
}

pub fn r633kt_419300_next(state: u32, f: R633Kt419Flags) -> u32 {
    if !f.enabled {
        return state;
    }
    match state {
        3 => {
            if f.e2_zero && f.dc_zero {
                1
            } else if !f.fe_zero {
                4
            } else {
                3
            }
        }
        4 => {
            if !f.fe_zero {
                if f.e2_zero && f.dc_zero {
                    1
                } else {
                    4
                }
            } else {
                3
            }
        }
        2 | 5 => state,
        _ => {
            let mut s = 1;
            if !f.e0_zero {
                s = 3;
            }
            if !f.dc_zero {
                s = 3;
            }
            s
        }
    }
}

// ------------------------------- 4B3320 ------------------------------------

pub const R633KT_4B3320_CHANNEL_MASK: u32 = 1;
pub const R633KT_4B3320_CHANNEL_LOW: u32 = 4;
pub const R633KT_4B3320_CHANNEL_HIGH: u32 = 7;
pub const R633KT_4B3320_MODE_MM: u32 = 4;
pub const R633KT_4B3320_GLOW_DIM: u16 = 32;
pub const R633KT_4B3320_SHATTER_DIM: u16 = 64;
pub const R633KT_4B3320_GLOW_FIELD: u8 = 12;

pub fn r633kt_4b3320_channel(flags_8287c0: u32) -> u32 {
    if flags_8287c0 & R633KT_4B3320_CHANNEL_MASK != 0 {
        R633KT_4B3320_CHANNEL_LOW
    } else {
        R633KT_4B3320_CHANNEL_HIGH
    }
}

pub fn r633kt_4b3320_glow_ok(w: u16, h: u16) -> bool {
    w == R633KT_4B3320_GLOW_DIM && h == R633KT_4B3320_GLOW_DIM
}

pub fn r633kt_4b3320_shatter_ok(w: u16, h: u16) -> bool {
    w == R633KT_4B3320_SHATTER_DIM && h == R633KT_4B3320_SHATTER_DIM
}

pub fn r633kt_4b3320_glow_record(valid: bool, size: u32) -> (u32, u8) {
    if valid {
        (size, R633KT_4B3320_GLOW_FIELD)
    } else {
        (0, 0)
    }
}

// ------------------------------- 583C84 ------------------------------------

pub const R633KT_583C84_FLOAT_BYTES: u32 = 4;
pub const R633KT_583C84_DATA_OFF: u32 = 44;

pub fn r633kt_583c84_precheck(rd: i32, cap: i32) -> i32 {
    if rd >= cap {
        -1
    } else {
        0
    }
}

pub fn r633kt_583c84_branch(requested: i32, pending: i32) -> bool {
    requested > (pending >> 1)
}

pub fn r633kt_583c84_direct_count(requested: i32, pending: i32) -> u32 {
    (2 * requested).max(0).min(pending.max(0)) as u32
}

pub fn r633kt_583c84_scaled(rd: i32) -> i32 {
    30 * rd / 28
}

pub fn r633kt_583c84_space(cap: i32, rd: i32) -> i32 {
    (cap - rd).max(0)
}

pub fn r633kt_583c84_chunk(space: i32, requested: i32, pending: i32) -> i32 {
    let remaining = (requested - (pending >> 1)).max(0);
    space.min(remaining).max(0)
}

pub fn r633kt_583c84_realign(v18: i32) -> i32 {
    let v26 = v18 % 28 - 28;
    if v26 == -28 {
        0
    } else {
        2 * v26
    }
}

pub fn r633kt_583c84_consume(
    pending: &mut u32,
    requested: u32,
    data: &mut Vec<u32>,
    out: &mut Vec<u32>,
) -> u32 {
    let n = (2 * requested).min(*pending) as usize;
    out.extend(data.drain(..n));
    *pending -= n as u32;
    n as u32
}

// ------------------------------- 585A20 ------------------------------------

pub const R633KT_585A20_SRC_OFF: u32 = 20;
pub const R633KT_585A20_OUT_OFF: u32 = 16;
pub const R633KT_585A20_CAP_OFF: u32 = 24;
pub const R633KT_585A20_RD_OFF: u32 = 28;
pub const R633KT_585A20_PENDING_OFF: u32 = 32;
pub const R633KT_585A20_DATA_OFF: u32 = 36;

pub fn r633kt_585a20_precheck(src: u32) -> i32 {
    if src == 0 {
        -1
    } else {
        0
    }
}

pub fn r633kt_585a20_scaled(rd: i32) -> i32 {
    30 * rd / 28
}

pub fn r633kt_585a20_need_new(rd: i32, cap: i32) -> bool {
    rd + 27 >= cap
}

pub fn r633kt_585a20_overshoot(rd: i32, cap: i32) -> i32 {
    (rd + 28 - cap).max(0)
}

pub fn r633kt_585a20_retreat(out: u32, over: i32) -> u32 {
    (out as i32 - 4 * over) as u32
}

pub fn r633kt_585a20_pack(w0: u16, w1: u16, w2: u16, w3: u16) -> (u32, u32) {
    (
        w1 as u32 | ((w0 as u32) << 16),
        w3 as u32 | ((w2 as u32) << 16),
    )
}

pub fn r633kt_585a20_zero_words(v4: i32) -> i32 {
    2 * v4
}

// ------------------------------- 48ACD0 ------------------------------------

pub fn r633kt_48acd0_delta(full: u32, rect_word: u32) -> u32 {
    full.wrapping_sub(rect_word >> 16)
}

pub fn r633kt_48acd0_dispatch(enabled: bool, code: u16) -> u8 {
    if !enabled || code < 13 {
        0
    } else {
        match code {
            13 => 1,
            0x4800 => 2,
            0x5000 => 3,
            _ => 0,
        }
    }
}

pub fn r633kt_48acd0_rc(action: u8) -> u8 {
    if action == 0 {
        0
    } else {
        2
    }
}

pub fn r633kt_48acd0_probe_branch(v6: u32) -> Option<u8> {
    match v6 {
        1 => Some(1),
        3 => Some(2),
        _ => None,
    }
}

// ------------------------------- 583800 ------------------------------------

pub const R633KT_583800_SRC_OFF: u32 = 20;
pub const R633KT_583800_OUT_OFF: u32 = 16;
pub const R633KT_583800_CAP_OFF: u32 = 24;
pub const R633KT_583800_RD_OFF: u32 = 28;
pub const R633KT_583800_PENDING_OFF: u32 = 32;
pub const R633KT_583800_DATA_OFF: u32 = 36;

pub fn r633kt_583800_precheck(src: u32) -> i32 {
    if src == 0 {
        -1
    } else {
        0
    }
}

pub fn r633kt_583800_need_new(rd: i32, cap: i32) -> bool {
    rd + 27 >= cap
}

pub fn r633kt_583800_blocks(cap: i32, rd: i32, requested: i32) -> i32 {
    let avail = cap - rd;
    if avail <= 0 || requested <= 0 {
        return 0;
    }
    let mut blocks = 28 * (avail / 28);
    if requested < blocks {
        blocks = 28 * ((requested + 27) / 28);
    }
    blocks
}

pub fn r633kt_583800_overshoot(rd: i32, cap: i32) -> i32 {
    (rd + 28 - cap).max(0)
}

pub fn r633kt_583800_retreat(out: u32, over: i32) -> u32 {
    (out as i32 - 4 * over) as u32
}

pub fn r633kt_583800_pair_to_f32(w0: u16, w1: u16) -> (f32, f32) {
    (w0 as i16 as f32, w1 as i16 as f32)
}

// ------------------------------- 4A96D0 ------------------------------------

pub const R633KT_4A96D0_STATE_OFF: u32 = 92;
pub const R633KT_4A96D0_BOUNDED_BYTE: u32 = 94;
pub const R633KT_4A96D0_LO_OFF: u32 = 96;
pub const R633KT_4A96D0_HI_OFF: u32 = 100;
pub const R633KT_4A96D0_VALUE_PTR_OFF: u32 = 116;
pub const R633KT_4A96D0_COUNT_OFF: u32 = 120;
pub const R633KT_4A96D0_BUF_OFF: u32 = 128;
pub const R633KT_4A96D0_CB_OFF: u32 = 144;
pub const R633KT_4A96D0_FLAGS_OFF: u32 = 8;
pub const R633KT_4A96D0_EDIT_BIT: u8 = 0x20;
pub const R633KT_4A96D0_BUF_LIMIT: u32 = 15;
pub const R633KT_4A96D0_KEY_ENTER: u32 = 13;
pub const R633KT_4A96D0_KEY_ESCAPE: u32 = 27;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R633Kt4a96Action {
    None,
    StartEdit,
    Edit,
    Commit,
    Cancel,
}

pub fn r633kt_4a96d0_action(state: u16, key: u32, has_value_ptr: bool) -> R633Kt4a96Action {
    match state {
        0 => {
            if key == R633KT_4A96D0_KEY_ENTER && has_value_ptr {
                R633Kt4a96Action::StartEdit
            } else {
                R633Kt4a96Action::None
            }
        }
        1 => match key {
            R633KT_4A96D0_KEY_ENTER => R633Kt4a96Action::Commit,
            R633KT_4A96D0_KEY_ESCAPE => R633Kt4a96Action::Cancel,
            _ => R633Kt4a96Action::Edit,
        },
        _ => R633Kt4a96Action::None,
    }
}

pub fn r633kt_4a96d0_commit_ok(parse_ok: bool, bounded: bool, inside: bool) -> bool {
    parse_ok && !(bounded && !inside)
}

pub fn r633kt_4a96d0_bounds_reset(bounded: bool, inside: bool) -> bool {
    bounded && !inside
}

pub fn r633kt_4a96d0_set_edit_flag(f: u8) -> u8 {
    f | R633KT_4A96D0_EDIT_BIT
}

pub fn r633kt_4a96d0_clear_edit_flag(f: u8) -> u8 {
    f & !R633KT_4A96D0_EDIT_BIT
}

// ------------------------------- 4A8480 ------------------------------------

pub const R633KT_4A8480_TEMPLATE: u32 = 0x0074_15D0;
pub const R633KT_4A8480_TEMPLATE_BYTES: usize = 256;
pub const R633KT_4A8480_TEMPLATE_DWORDS: usize = 64;
pub const R633KT_4A8480_FIELD_DWORDS: usize = 65;
pub const R633KT_4A8480_COLOR_FOCUS: u32 = 0xFF34_F9D5;
pub const R633KT_4A8480_COLOR_IDLE: u32 = 0xFFFF_E440;
pub const R633KT_4A8480_COLOR_ALPHA: u32 = 0xFF80_0000;

pub fn r633kt_4a8480_color(a2_nonzero: bool) -> u32 {
    if a2_nonzero {
        R633KT_4A8480_COLOR_IDLE
    } else {
        R633KT_4A8480_COLOR_FOCUS
    }
}

pub fn r633kt_4a8480_format(kind: u8) -> &'static str {
    match kind {
        1 | 2 => "%d %s",
        _ => "%d",
    }
}

pub fn r633kt_4a8480_suffix_off(kind: u8) -> u32 {
    match kind {
        1 => 108,
        2 => 112,
        _ => 0,
    }
}

pub fn r633kt_4a8480_is_edit(word92: u16) -> bool {
    word92 == 1
}

pub fn r633kt_4a8480_text_x(v7: i32, word12: u16) -> i32 {
    v7 + word12 as i16 as i32
}

// ------------------------------- 514C90 ------------------------------------

pub const R633KT_514C90_MIN_F32_BITS: u32 = 0x3C23_D70A;
pub const R633KT_514C90_SCALE_LO: u32 = 0xA0CE_5129;
pub const R633KT_514C90_SCALE_HI: u32 = 0x3EE8_45C8;
pub const R633KT_514C90_COLOR_SELECTED: u32 = 0xFFFF_FFFF;
pub const R633KT_514C90_COLOR_FLASH: u32 = 0xFF34_F9D5;
pub const R633KT_514C90_COLOR_NORMAL: u32 = 0xFF80_0000;

pub fn r633kt_514c90_valid(a2: u32) -> bool {
    a2 < 9
}

pub fn r633kt_514c90_color(is_current: bool, a1_1292: u32) -> u32 {
    if is_current {
        R633KT_514C90_COLOR_SELECTED
    } else if a1_1292 != 0 {
        R633KT_514C90_COLOR_FLASH
    } else {
        R633KT_514C90_COLOR_NORMAL
    }
}

pub fn r633kt_514c90_scale() -> f64 {
    let bits = ((R633KT_514C90_SCALE_HI as u64) << 32) | R633KT_514C90_SCALE_LO as u64;
    f64::from_bits(bits)
}

pub fn r633kt_514c90_min() -> f32 {
    f32::from_bits(R633KT_514C90_MIN_F32_BITS)
}

pub fn r633kt_514c90_elapsed(now: f64, stored: f64, floor: f64, scale: f64, clamp_min: f64) -> f64 {
    let mut d = now - stored;
    if d < 0.01 {
        d = floor;
    }
    let mut v = d * scale;
    if v < clamp_min {
        v = clamp_min;
    }
    v
}

pub fn r633kt_514c90_anchor(a5: u32, header_byte: u8) -> u32 {
    a5 + (header_byte as u32 >> 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r633kt_obs(label)
    }

    #[test]
    fn r633kt_table_pins() {
        assert_eq!(R633KT_FUNCS.len(), 24);
        let sizes: [u16; 24] = [
            397, 398, 398, 399, 401, 401, 409, 412, 414, 414, 416, 426, 427, 429, 429, 431, 434,
            434, 435, 444, 444, 445, 447, 448,
        ];
        for (f, s) in R633KT_FUNCS.iter().zip(sizes) {
            assert_eq!(f.size, s, "{}", f.name);
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert_ne!(f.fnv64, 0, "{}", f.name);
            assert!(!f.semantic.is_empty(), "{}", f.name);
            assert!(f.test.starts_with("r633kt_"), "{}", f.name);
        }
        assert_eq!(
            R633KT_FUNCS.iter().map(|f| f.size as u32).sum::<u32>(),
            R633KT_TOTAL_BYTES
        );
        assert_eq!(R633KT_DUMPS.len(), 7);
        assert_eq!(R633KT_OBS.len(), 78);
        for (i, a) in R633KT_OBS.iter().enumerate() {
            for b in &R633KT_OBS[i + 1..] {
                assert_ne!(a.label, b.label);
                assert_ne!(a.ea, b.ea);
            }
        }
        let mut names = R633KT_FUNCS.iter().map(|f| f.name).collect::<Vec<_>>();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 24);
    }

    #[test]
    fn r633kt_47f990_control_setup() {
        let mode = obs("47F990.mode");
        assert_eq!(mode, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("47F990.count"), [1; 7]);
        assert_eq!(obs("47F990.flag"), [0; 7]);
        assert_eq!(obs("47F990.slider"), [0; 7]);
        assert_eq!(obs("47F990.dead"), [0x4441_4544; 7]);
        assert_eq!(obs("47F990.slr_x"), [0x4544_4C53; 7]);
        assert_eq!(obs("47F990.joy"), [0x4A5F_5A44; 7]);
        assert_eq!(f32::from_bits(R633KT_47F990_STEP_F32_BITS), 0.6);
        assert_eq!(R633KT_47F990_SLIDERS, 8);
        assert_eq!(R633KT_47F990_SLIDER_LINE, 236);
        assert_eq!(R633KT_47F990_DEAD_CB, 0x0047_F3C0);
        assert_eq!(r633kt_47f990_slider_addr(0), 0x0072_67B4);
        assert_eq!(r633kt_47f990_slider_addr(1), 0x0072_67B4 + 64);
        assert_eq!(r633kt_47f990_slider_addr(7), 0x0072_67B4 + 64 * 7);
        assert_eq!(r633kt_47f990_joy_cb(mode[0]), 0x0047_F940);
        assert_eq!(r633kt_47f990_joy_cb(mode[5]), 0x0047_F8F0);
        assert!(r633kt_47f990_stepped(mode[0] != 0));
        assert!(!r633kt_47f990_stepped(mode[5] != 0));
    }

    #[test]
    fn r633kt_5847f4_ring16_consume() {
        assert_eq!(r633kt_5847f4_precheck(28, 28), -1);
        assert_eq!(r633kt_5847f4_precheck(27, 28), 0);
        assert_eq!(r633kt_5847f4_take(5, 2), 2);
        assert_eq!(r633kt_5847f4_take(2, 5), 2);
        assert_eq!(r633kt_5847f4_scaled(28), 15);
        assert_eq!(r633kt_5847f4_scaled(56), 30);
        assert_eq!(r633kt_5847f4_space(28, 10), 18);
        assert_eq!(r633kt_5847f4_space(10, 28), 0);
        assert_eq!(r633kt_5847f4_extra(18, 10, 5), 5);
        assert_eq!(r633kt_5847f4_extra(2, 10, 5), 2);
        assert_eq!(r633kt_5847f4_extra(18, 4, 5), 0);
        assert_eq!(r633kt_5847f4_ring_offset(0), 30);
        assert_eq!(r633kt_5847f4_ring_offset(3), 36);
        assert_eq!(R633KT_5847F4_ENTRY_BYTES, 2);
        assert_eq!(R633KT_5847F4_PENDING_OFF, 28);
        assert_eq!(R633KT_5847F4_DATA_OFF, 30);
        let mut pending = 5u32;
        let mut data = vec![10u16, 20, 30, 40, 50];
        let mut out = Vec::new();
        assert_eq!(
            r633kt_5847f4_consume(&mut pending, 2, &mut data, &mut out),
            2
        );
        assert_eq!(out, vec![10, 20]);
        assert_eq!(data, vec![30, 40, 50]);
        assert_eq!(pending, 3);
        assert_eq!(
            r633kt_5847f4_consume(&mut pending, 10, &mut data, &mut out),
            3
        );
        assert_eq!(out, vec![10, 20, 30, 40, 50]);
        assert_eq!(pending, 0);
    }

    #[test]
    fn r633kt_586060_decoder_buffer() {
        assert_eq!(r633kt_586060_precheck(false, 5), -1);
        assert_eq!(r633kt_586060_precheck(true, 0), 1);
        assert_eq!(r633kt_586060_precheck(true, -3), 1);
        assert_eq!(r633kt_586060_precheck(true, 5), 0);
        assert_eq!(r633kt_586060_chunk(10, 100, 95, 432), 5);
        assert_eq!(r633kt_586060_chunk(10, 100, 95, 3), 3);
        assert_eq!(r633kt_586060_chunk(10, 100, 100, 432), 0);
        assert_eq!(r633kt_586060_chunk(10, 100, 90, 2), 2);
        assert_eq!(r633kt_586060_frame_offset(432), 1668);
        assert_eq!(r633kt_586060_frame_offset(0), 3396);
        assert_eq!(r633kt_586060_frame_offset(430), 1676);
        assert_eq!(r633kt_586060_narrow_header(7, 0x1000), (7, 8, 0x1002));
        assert_eq!(r633kt_586060_zeroed_words(10), 20);
        assert_eq!(R633KT_586060_CHUNK, 432);
        assert_eq!(R633KT_586060_PTR_OFF, 3396);
        assert_eq!(R633KT_586060_TOTAL_OFF, 3400);
        assert_eq!(R633KT_586060_POS_OFF, 3404);
        assert_eq!(R633KT_586060_REM_OFF, 3408);
    }

    #[test]
    fn r633kt_4715d0_camera_bindings() {
        assert_eq!(obs("4715D0.src0"), [2, 2, 2, 2, 2, 1, 1]);
        assert_eq!(obs("4715D0.src3"), [1, 1, 1, 1, 1, 2, 2]);
        assert_eq!(obs("4715D0.dst0"), [0; 7]);
        assert_eq!(obs("4715D0.dst3"), [0; 7]);
        assert_eq!(obs("4715D0.escape"), [0x6163_7365; 7]);
        assert_eq!(obs("4715D0.cam1c"), [0x316D_6163; 7]);
        assert_eq!(R633KT_4715D0_DWORDS, 4);
        assert_eq!(R633KT_4715D0_DST, 0x0068_9E78);
        assert_eq!(R633KT_4715D0_SRC, 0x007C_3C98);
        assert_eq!(R633KT_4715D0_ESCAPE_CB, 0x0047_14C0);
        for (i, name) in R633KT_4715D0_CAM_NAMES.iter().enumerate() {
            assert!(name.starts_with("cam"));
            assert_eq!(
                r633kt_4715d0_cam_cb(i),
                Some(R633KT_4715D0_CAM_CB[i % 4]),
                "{name}"
            );
        }
        assert_eq!(r633kt_4715d0_cam_cb(8), None);
        assert_eq!(r633kt_4715d0_cam_cb(0), Some(0x0054_1800));
        assert_eq!(r633kt_4715d0_cam_cb(3), Some(0x0054_18C0));
        assert_eq!(r633kt_4715d0_cam_cb(4), Some(0x0054_1800));
        assert!(r633kt_4715d0_cams_visible(0));
        assert!(!r633kt_4715d0_cams_visible(1));
    }

    #[test]
    fn r633kt_515b20_join_overlay() {
        assert_eq!(obs("515B20.table0"), [4, 4, 4, 4, 4, 6, 4]);
        assert_eq!(obs("515B20.state"), [0; 7]);
        assert_eq!(obs("515B20.dst"), [0; 7]);
        assert_eq!(obs("515B20.flags"), [0; 7]);
        assert_eq!(obs("515B20.state_word"), [0; 7]);
        assert_eq!(obs("515B20.join"), [0x6E69_6F6A; 7]);
        assert_eq!(R633KT_515B20_JOIN_WIDGET, "join");
        assert_eq!(R633KT_515B20_LINE_SEP, 832);
        assert_eq!(r633kt_515b20_slot_offset(1), 280);
        assert_eq!(r633kt_515b20_slot_offset(4), 1120);
        assert_eq!(r633kt_515b20_early(1, true), Some(1));
        assert_eq!(r633kt_515b20_early(3, false), Some(1));
        assert_eq!(r633kt_515b20_early(2, false), Some(0));
        assert_eq!(r633kt_515b20_early(1, false), None);
        let mut table = vec![0u32; 280];
        table[70] = 1;
        table[140] = 0x6E69_6F6A;
        table[141] = 0x6425_0000;
        assert_eq!(
            r633kt_515b20_find_widget(&table, 1, &[0x6E69_6F6A, 0x6425_0000]),
            Some(2)
        );
        assert_eq!(r633kt_515b20_find_widget(&table, 1, &[0xDEAD_BEEF]), None);
        assert_eq!(r633kt_515b20_relative(7, 5), 2);
        assert_eq!(r633kt_515b20_relative(2, 5), 0xFFFD);
        assert!(r633kt_515b20_error(true, 0));
        assert!(!r633kt_515b20_error(true, 1));
        assert!(!r633kt_515b20_error(false, 0));
        assert_eq!(r633kt_515b20_text_len(10), 9);
        assert_eq!(r633kt_515b20_text_len(1), 0);
    }

    #[test]
    fn r633kt_5831d4_ringf32_consume() {
        assert_eq!(r633kt_5831d4_precheck(28, 28), -1);
        assert_eq!(r633kt_5831d4_precheck(27, 28), 0);
        assert_eq!(r633kt_5831d4_scaled(28), 15);
        assert_eq!(r633kt_5831d4_scaled(56), 30);
        assert_eq!(r633kt_5831d4_space(28, 10), 18);
        assert_eq!(r633kt_5831d4_space(10, 28), 0);
        assert_eq!(r633kt_5831d4_extra(18, 10, 5), 5);
        assert_eq!(r633kt_5831d4_extra(2, 10, 5), 2);
        assert_eq!(r633kt_5831d4_extra(18, 4, 5), 0);
        assert_eq!(r633kt_5831d4_data_offset(0), 36);
        assert_eq!(r633kt_5831d4_data_offset(3), 48);
        assert_eq!(R633KT_5831D4_ENTRY_BYTES, 4);
        assert_eq!(R633KT_5831D4_PENDING_OFF, 32);
        assert_eq!(R633KT_5831D4_OUT_OFF, 16);
        let mut pending = 3u32;
        let mut data = vec![0x3F80_0000u32, 0x4000_0000, 0x4040_0000];
        let mut out = Vec::new();
        assert_eq!(
            r633kt_5831d4_consume(&mut pending, 2, &mut data, &mut out),
            2
        );
        assert_eq!(out, vec![0x3F80_0000, 0x4000_0000]);
        assert_eq!(data, vec![0x4040_0000]);
        assert_eq!(pending, 1);
        assert_eq!(f32::from_bits(out[0]), 1.0);
        assert_eq!(f32::from_bits(out[1]), 2.0);
    }

    #[test]
    fn r633kt_46f290_import_item() {
        assert_eq!(obs("46F290.count"), [1; 7]);
        assert_eq!(obs("46F290.kind0"), [1; 7]);
        assert_eq!(obs("46F290.name"), [0x6572_6957; 7]);
        assert_eq!(
            obs("46F290.ptr0"),
            [
                0x0DB9_7664,
                0x181A_2F1C,
                0x1819_29AC,
                0x1819_DC8C,
                0x1818_5D44,
                0x06FE_DBE4,
                0x17FB_5514
            ]
        );
        assert_eq!(obs("46F290.guid"), [0x18; 7]);
        assert_eq!(obs("46F290.vt"), [0x5944_E682; 7]);
        let want = [1u32, 1, 1, 1, 4, 1, 2, 1, 1];
        for (hi, w) in want.iter().enumerate() {
            assert_eq!(r633kt_46f290_kind(hi as u8), *w, "hi={hi}");
        }
        assert_eq!(r633kt_46f290_kind(0xFF), 1);
        assert_eq!(r633kt_46f290_slot_bytes(2), 272);
        assert_eq!(r633kt_46f290_kind_word(1), 0x0068_952C + 136);
        assert_eq!(r633kt_46f290_name_word(1), 0x0068_9530 + 136);
        assert_eq!(R633KT_46F290_STRIDE_BYTES, 136);
        assert_eq!(R633KT_46F290_STRIDE_DWORDS * 4, 136);
        assert_eq!(R633KT_46F290_SOURCE_NAME_OFF, 300);
        assert_eq!(R633KT_46F290_PROBE_ITEM, 9);
        assert_eq!(r633kt_46f290_finish(1, true, true, true), (1, 0));
        assert_eq!(r633kt_46f290_finish(1, false, true, true), (1, 1));
        assert_eq!(r633kt_46f290_finish(1, true, false, true), (1, 1));
        assert_eq!(r633kt_46f290_finish(1, true, true, false), (2, 1));
    }

    #[test]
    fn r633kt_442780_showcase_flags() {
        assert_eq!(obs("442780.show"), [0; 7]);
        assert_eq!(obs("442780.ba0"), [0; 7]);
        assert_eq!(obs("442780.out"), [0; 7]);
        assert_eq!(obs("442780.showcase"), [0x776F_6873; 7]);
        assert_eq!(obs("442780.color"), [0x5F52_4143; 7]);
        assert_eq!(obs("442780.cmp"), [0x6372_6163; 7]);
        assert_eq!(r633kt_442780_set(0, 1), 1);
        assert_eq!(r633kt_442780_clear(0x81, 1), 0x80);
        assert_eq!(r633kt_442780_color_select(0x10, true), 0x91);
        assert_eq!(r633kt_442780_color_select(0x91, false), 0x10);
        assert_eq!(r633kt_442780_color_change(0, true), 1);
        assert_eq!(r633kt_442780_color_change(1, false), 0);
        assert_eq!(r633kt_442780_showcase(0, false), 1);
        assert_eq!(r633kt_442780_showcase(1, true), 0);
        assert!(r633kt_442780_convertible_branch(true, false));
        assert!(r633kt_442780_convertible_branch(false, true));
        assert!(!r633kt_442780_convertible_branch(false, false));
        assert_eq!(r633kt_442780_ba0(true, false, 7), 0);
        assert_eq!(r633kt_442780_ba0(false, true, 7), 1);
        assert_eq!(r633kt_442780_ba0(false, false, 7), 7);
        assert_eq!(R633KT_442780_FLAG_BIT0, 1);
        assert_eq!(R633KT_442780_FLAG_81, 0x81);
        assert_eq!(R633KT_442780_FLAG_7E, 0x7E);
    }

    #[test]
    fn r633kt_49be40_record_sheet() {
        assert_eq!(obs("49BE40.ce4"), [0; 7]);
        assert_eq!(obs("49BE40.mode"), [0; 7]);
        assert_eq!(obs("49BE40.sort"), [0; 7]);
        assert_eq!(obs("49BE40.out"), [0; 7]);
        assert_eq!(obs("49BE40.rec"), [0; 7]);
        assert_eq!(obs("49BE40.records"), [0x4F43_4552; 7]);
        assert_eq!(obs("49BE40.lapbut"), [0x4F43_4552; 7]);
        assert_eq!(r633kt_49be40_mmb_flag(3, 0), 0x80);
        assert_eq!(r633kt_49be40_mmb_flag(4, 0), 0);
        assert_eq!(r633kt_49be40_mmb_flag(4, 0x81), 0x01);
        assert_eq!(r633kt_49be40_side_flag(3, 0), 0x81);
        assert_eq!(r633kt_49be40_side_flag(4, 0x81), 0);
        assert_eq!(r633kt_49be40_side_flag(0, 0x81), 0);
        assert_eq!(r633kt_49be40_side_flag(4, 0xFF), 0x7E);
        assert!(r633kt_49be40_is_hp(3, true));
        assert!(!r633kt_49be40_is_hp(3, false));
        assert!(!r633kt_49be40_is_hp(4, true));
        assert!(r633kt_49be40_is_hp(4, false));
        assert_eq!(r633kt_49be40_sheet_cb(3, true), Some(0x0049_AFA0));
        assert_eq!(r633kt_49be40_sheet_cb(3, false), None);
        assert_eq!(r633kt_49be40_sheet_cb(4, true), None);
        assert_eq!(r633kt_49be40_sheet_cb(4, false), Some(0x0049_B540));
        assert_eq!(r633kt_49be40_sheet_word(3, true), 0);
        assert_eq!(r633kt_49be40_sheet_word(3, false), 3);
        assert_eq!(r633kt_49be40_sheet_word(4, true), 3);
        assert_eq!(R633KT_49BE40_CB_DELETE, 0x0049_AE70);
        assert_eq!(R633KT_49BE40_MODE_RECORDS, 3);
        assert_eq!(R633KT_49BE40_MODE_MM, 4);
    }

    #[test]
    fn r633kt_4a0780_menu_transition() {
        assert_eq!(obs("4A0780.b40"), [10; 7]);
        assert_eq!(obs("4A0780.cdc"), [0; 7]);
        assert_eq!(obs("4A0780.g2310"), [0; 7]);
        assert_eq!(obs("4A0780.ce0"), [1; 7]);
        assert_eq!(obs("4A0780.be08"), [0; 7]);
        assert_eq!(obs("4A0780.b654"), [0; 7]);
        assert_eq!(obs("4A0780.b30"), [0x6576_6952; 7]);
        assert_eq!(obs("4A0780.b80"), [1; 7]);
        assert_eq!(obs("4A0780.u679522"), [0; 7]);
        assert_eq!(obs("4A0780.crshow"), [0x735F_7263; 7]);
        assert_eq!(obs("4A0780.maincr"), [0x6E69_616D; 7]);
        assert_eq!(R633KT_4A0780_RESULT, 5);
        assert_eq!(R633KT_4A0780_EARLY_GATE, 12);
        assert_eq!(R633KT_4A0780_B654, 0x0072_B654);
        assert_eq!(R633KT_4A0780_B80, 0x007C_4B80);
        assert_eq!(R633KT_4A0780_B30, 0x007C_4B30);
        assert!(!r633kt_4a0780_early(11));
        assert!(r633kt_4a0780_early(12));
        assert!(!r633kt_4a0780_early(0));
        assert_eq!(r633kt_4a0780_text(1, 2, 3), 2);
        assert_eq!(r633kt_4a0780_text(0, 2, 3), 3);
        assert_eq!(
            r633kt_4a0780_branch(1, 0x0005_0000, 10, 7, 9),
            (10, 5, 9, false)
        );
        assert_eq!(r633kt_4a0780_branch(1, 0, 10, 7, 9), (10, 0, 9, false));
        assert_eq!(
            r633kt_4a0780_branch(0, 0x0005_0000, 10, 7, 9),
            (0, 0, 0, true)
        );
    }

    #[test]
    fn r633kt_549118_audio_format() {
        assert_eq!(obs("549118.bytes60"), [0x0101_0101; 7]);
        assert_eq!(obs("549118.d64"), [0x0000_0808; 7]);
        assert_eq!(obs("549118.d68"), [0; 7]);
        assert_eq!(obs("549118.d6c"), [0x0000_0808; 7]);
        assert_eq!(obs("549118.d70"), [0x0000_5622; 7]);
        assert_eq!(obs("549118.dbc"), [0x0056_8500; 7]);
        assert_eq!(
            r633kt_549118_rate(obs("549118.d6c")[0]),
            Some(R633KT_549118_RATE_22050)
        );
        assert_eq!(obs("549118.d70")[0] as u16, 22050);
        assert_eq!(r633kt_549118_rate(0x808), Some(22050));
        assert_eq!(r633kt_549118_rate(0x400), Some(16000));
        assert_eq!(r633kt_549118_rate(0x1000), Some(32000));
        assert_eq!(r633kt_549118_rate(0x2000), Some(44100));
        assert_eq!(r633kt_549118_rate(0x200), Some(11025));
        assert_eq!(r633kt_549118_rate(0), None);
        assert_eq!(r633kt_549118_rate(1), None);
        assert_eq!(r633kt_549118_rate(0x400 | 0x800), Some(22050));
        assert_eq!(r633kt_549118_rate(0x400 | 0x1000), Some(16000));
        assert_eq!(r633kt_549118_rate(0x1000 | 0x2000), Some(32000));
        assert_eq!(r633kt_549118_rate(0x2000 | 0x200), Some(44100));
        assert_eq!(r633kt_549118_lowword_s16(-21436), 44100);
        assert_eq!(r633kt_549118_error_rc(Some(1)), 0);
        assert_eq!(r633kt_549118_error_rc(None), -8);
        assert_eq!(R633KT_549118_RATE_44100, 0xAC44);
    }

    #[test]
    fn r633kt_584380_ring_stereo16() {
        assert_eq!(r633kt_584380_precheck(0), -1);
        assert_eq!(r633kt_584380_precheck(1), 0);
        assert_eq!(r633kt_584380_scaled(28), 30);
        assert_eq!(r633kt_584380_scaled(56), 60);
        assert_eq!(r633kt_584380_scaled(14), 15);
        assert!(r633kt_584380_need_new(1, 28));
        assert!(!r633kt_584380_need_new(0, 28));
        assert!(r633kt_584380_need_new(21, 48));
        assert!(!r633kt_584380_need_new(20, 48));
        assert_eq!(r633kt_584380_overshoot(20, 48), 0);
        assert_eq!(r633kt_584380_overshoot(21, 48), 1);
        assert_eq!(r633kt_584380_overshoot(30, 48), 10);
        assert_eq!(r633kt_584380_retreat(0x1000, 2), 0x0FF0);
        assert_eq!(r633kt_584380_s16_to_f32(-32768), -32768.0);
        assert_eq!(r633kt_584380_s16_to_f32(32767), 32767.0);
        assert_eq!(r633kt_584380_s16_to_f32(-1), -1.0);
        assert_eq!(r633kt_584380_zero_dwords(5), 10);
        assert_eq!(R633KT_584380_FRAME, 28);
        assert_eq!(R633KT_584380_LAST, 27);
        assert_eq!(R633KT_584380_SAMPLES, 4);
        assert_eq!(R633KT_584380_DWORDS_PER_FRAME, 8);
    }

    #[test]
    fn r633kt_4e1890_glow_ini() {
        let zero_7 = [0u32; 7];
        assert_eq!(
            obs("4E1890.e0p"),
            [
                0xFFDE_EAEB,
                0xFFDE_EAEB,
                0xFFDE_EAEB,
                0xFFDE_EAEB,
                0xFFDE_EAEB,
                0,
                0xFFDE_EAEB
            ]
        );
        assert_eq!(obs("4E1890.e0f"), zero_7);
        assert_eq!(
            obs("4E1890.e1p"),
            [
                0xB9FF_FFFF,
                0xB9FF_FFFF,
                0xB9FF_FFFF,
                0xB9FF_FFFF,
                0xB9FF_FFFF,
                0,
                0xB9FF_FFFF
            ]
        );
        assert_eq!(obs("4E1890.e1w"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(
            obs("4E1890.e1f"),
            [
                0x4090_0000,
                0x4090_0000,
                0x4090_0000,
                0x4090_0000,
                0x4090_0000,
                0,
                0x4090_0000
            ]
        );
        assert_eq!(
            obs("4E1890.e2p"),
            [
                0xFFFF_FFD2,
                0xFFFF_FFD2,
                0xFFFF_FFD2,
                0xFFFF_FFD2,
                0xFFFF_FFD2,
                0,
                0xFFFF_FFD2
            ]
        );
        assert_eq!(
            obs("4E1890.e2f"),
            [
                0x40A0_0000,
                0x40A0_0000,
                0x40A0_0000,
                0x40A0_0000,
                0x40A0_0000,
                0,
                0x40A0_0000
            ]
        );
        assert_eq!(obs("4E1890.trackglows"), [0x6361_7274; 7]);
        assert_eq!(f32::from_bits(obs("4E1890.e1f")[0]), 4.5);
        assert_eq!(f32::from_bits(obs("4E1890.e2f")[0]), 5.0);
        assert_eq!(R633KT_4E1890_COUNT, 32);
        assert_eq!(R633KT_4E1890_RECORD_BYTES, 24);
        assert_eq!(R633KT_4E1890_FILE_NAME, 0x0082_5830);
        for i in 0..=32 {
            assert_eq!(r633kt_4e1890_record(i), 0x0081_ACF4 + 24 * i);
        }
        assert_eq!(r633kt_4e1890_record(32), 0x0081_ACF4 + 768);
        assert_eq!(r633kt_4e1890_unpack(0xFFDE_EAEB), [0xEB, 0xEA, 0xDE, 0xFF]);
        assert_eq!(r633kt_4e1890_unpack(0xB9FF_FFFF), [0xFF, 0xFF, 0xFF, 0xB9]);
        assert_eq!(r633kt_4e1890_div64(64), 1);
        assert_eq!(r633kt_4e1890_div64(63), 0);
        assert_eq!(r633kt_4e1890_div64(-64), -1);
        assert_eq!(r633kt_4e1890_div64(-65), -1);
        assert_eq!(r633kt_4e1890_key(0), "glow0");
        assert_eq!(r633kt_4e1890_key(31), "glow31");
        assert_eq!(
            r633kt_4e1890_format(),
            "[%d,%d,%d,%d], %d, %d, %d, %0.2f, (%d, %d), T%d"
        );
    }

    #[test]
    fn r633kt_584c0c_ring16_sync() {
        assert_eq!(r633kt_584c0c_limit(100, 20), 53);
        assert_eq!(r633kt_584c0c_limit(20, 20), 0);
        assert_eq!(r633kt_584c0c_limit(30, 20), 0);
        assert_eq!(r633kt_584c0c_limit(100, 50), 23);
        assert_eq!(r633kt_584c0c_take(53, 100), 53);
        assert_eq!(r633kt_584c0c_take(53, 10), 10);
        assert_eq!(r633kt_584c0c_take(53, -1), 0);
        assert_eq!(r633kt_584c0c_scaled(28), 15);
        assert_eq!(r633kt_584c0c_scaled(56), 30);
        assert!(r633kt_584c0c_low_space(100, 73));
        assert!(!r633kt_584c0c_low_space(100, 72));
        assert_eq!(r633kt_584c0c_sync_words(4, 6), (6, 4));
        assert!(r633kt_584c0c_direct(5, 5));
        assert!(!r633kt_584c0c_direct(5, 6));
        assert_eq!(r633kt_584c0c_take_direct(5, 10), 5);
        assert_eq!(r633kt_584c0c_take_direct(5, 3), 3);
        assert_eq!(R633KT_584C0C_SYNC_CB, 0x0058_4A28);
        assert_eq!(R633KT_584C0C_LOW_SPACE, 28);
        assert_eq!(R633KT_584C0C_PENDING_OFF, 36);
        assert_eq!(R633KT_584C0C_DATA_OFF, 38);
    }

    #[test]
    fn r633kt_586240_decoder_buffer16() {
        assert_eq!(r633kt_586240_chunk(10, 100, 95, 432), 5);
        assert_eq!(r633kt_586240_chunk(10, 100, 95, 3), 3);
        assert_eq!(r633kt_586240_chunk(10, 100, 100, 432), 0);
        assert_eq!(r633kt_586240_chunk(10, 100, 90, 2), 2);
        assert!(r633kt_586240_refill_needed(100, 100));
        assert!(!r633kt_586240_refill_needed(99, 100));
        assert_eq!(r633kt_586240_buffer_offset(432), 1668);
        assert_eq!(r633kt_586240_buffer_offset(0), 3396);
        assert_eq!(r633kt_586240_buffer_offset(430), 1676);
        assert_eq!(r633kt_586240_null_reset(77), (0, 0, 77));
        assert_eq!(R633KT_586240_CHUNK, 432);
        assert_eq!(R633KT_586240_TOTAL_OFF, 3400);
        assert_eq!(R633KT_586240_POS_OFF, 3412);
        assert_eq!(R633KT_586240_REM_OFF, 3414);
        assert_eq!(R633KT_586240_ACC_OFF, 3408);
        assert_eq!(R633KT_586240_SRC_OFF, 3396);
    }

    #[test]
    fn r633kt_419300_state_machine() {
        let f = |enabled: bool, e0_zero: bool, e2_zero: bool, dc_zero: bool, fe_zero: bool| {
            R633Kt419Flags {
                enabled,
                e0_zero,
                e2_zero,
                dc_zero,
                fe_zero,
            }
        };
        for state in 0..6 {
            assert_eq!(
                r633kt_419300_next(state, f(false, false, false, false, false)),
                state
            );
        }
        assert_eq!(
            r633kt_419300_next(2, f(true, false, false, false, false)),
            2
        );
        assert_eq!(
            r633kt_419300_next(5, f(true, false, false, false, false)),
            5
        );
        assert_eq!(r633kt_419300_next(3, f(true, false, true, true, false)), 1);
        assert_eq!(
            r633kt_419300_next(3, f(true, false, false, false, false)),
            4
        );
        assert_eq!(r633kt_419300_next(3, f(true, false, false, true, true)), 3);
        assert_eq!(
            r633kt_419300_next(4, f(true, false, false, false, false)),
            4
        );
        assert_eq!(r633kt_419300_next(4, f(true, false, true, true, false)), 1);
        assert_eq!(r633kt_419300_next(4, f(true, false, true, true, true)), 3);
        assert_eq!(r633kt_419300_next(4, f(true, false, false, false, true)), 3);
        assert_eq!(r633kt_419300_next(1, f(true, false, true, true, true)), 3);
        assert_eq!(r633kt_419300_next(1, f(true, true, true, false, true)), 3);
        assert_eq!(r633kt_419300_next(1, f(true, true, false, true, true)), 1);
        assert_eq!(
            r633kt_419300_next(0, f(true, false, false, false, false)),
            3
        );
        assert_eq!(r633kt_419300_next(0, f(true, true, false, true, false)), 1);
        assert_eq!(R633KT_419300_STATE_OFF, 1668);
        assert_eq!(R633KT_419300_SCRATCH_OFF, 2052);
    }

    #[test]
    fn r633kt_4b3320_asset_slots() {
        assert_eq!(obs("4B3320.gate"), [0, 0, 0, 0, 0, 0x067E_5070, 0]);
        assert_eq!(obs("4B3320.flags"), [8; 7]);
        assert_eq!(obs("4B3320.bb0"), [0; 7]);
        assert_eq!(obs("4B3320.bbc"), [0; 7]);
        assert_eq!(obs("4B3320.bc0"), [0; 7]);
        assert_eq!(obs("4B3320.ba8"), [0; 7]);
        assert_eq!(obs("4B3320.bb4"), [0; 7]);
        assert_eq!(obs("4B3320.chr"), [0x3072_6863; 7]);
        assert_eq!(obs("4B3320.shat"), [0x7461_6873; 7]);
        assert_eq!(r633kt_4b3320_channel(8), 7);
        assert_eq!(r633kt_4b3320_channel(9), 4);
        assert_eq!(r633kt_4b3320_channel(1), 4);
        assert_eq!(r633kt_4b3320_channel(0), 7);
        assert_eq!(r633kt_4b3320_channel(obs("4B3320.flags")[0]), 7);
        assert!(r633kt_4b3320_glow_ok(32, 32));
        assert!(!r633kt_4b3320_glow_ok(31, 32));
        assert!(!r633kt_4b3320_glow_ok(32, 64));
        assert!(r633kt_4b3320_shatter_ok(64, 64));
        assert!(!r633kt_4b3320_shatter_ok(63, 64));
        assert_eq!(r633kt_4b3320_glow_record(true, 4096), (4096, 12));
        assert_eq!(r633kt_4b3320_glow_record(false, 4096), (0, 0));
        assert_eq!(R633KT_4B3320_MODE_MM, 4);
        assert_eq!(R633KT_4B3320_GLOW_DIM, 32);
        assert_eq!(R633KT_4B3320_SHATTER_DIM, 64);
    }

    #[test]
    fn r633kt_583c84_ringf32_stereo() {
        assert_eq!(r633kt_583c84_precheck(28, 28), -1);
        assert_eq!(r633kt_583c84_precheck(27, 28), 0);
        assert!(r633kt_583c84_branch(3, 4));
        assert!(!r633kt_583c84_branch(2, 4));
        assert!(r633kt_583c84_branch(3, 5));
        assert_eq!(r633kt_583c84_direct_count(2, 5), 4);
        assert_eq!(r633kt_583c84_direct_count(3, 4), 4);
        assert_eq!(r633kt_583c84_direct_count(0, 5), 0);
        assert_eq!(r633kt_583c84_scaled(28), 30);
        assert_eq!(r633kt_583c84_scaled(14), 15);
        assert_eq!(r633kt_583c84_space(100, 90), 10);
        assert_eq!(r633kt_583c84_space(90, 100), 0);
        assert_eq!(r633kt_583c84_chunk(40, 40, 50), 15);
        assert_eq!(r633kt_583c84_chunk(5, 40, 50), 5);
        assert_eq!(r633kt_583c84_chunk(40, 10, 50), 0);
        assert_eq!(r633kt_583c84_realign(30), -52);
        assert_eq!(r633kt_583c84_realign(28), 0);
        assert_eq!(r633kt_583c84_realign(56), 0);
        assert_eq!(r633kt_583c84_realign(29), -54);
        let mut pending = 5u32;
        let mut data = vec![1u32, 2, 3, 4, 5, 6, 7];
        let mut out = Vec::new();
        assert_eq!(
            r633kt_583c84_consume(&mut pending, 2, &mut data, &mut out),
            4
        );
        assert_eq!(out, vec![1, 2, 3, 4]);
        assert_eq!(data, vec![5, 6, 7]);
        assert_eq!(pending, 1);
        assert_eq!(
            r633kt_583c84_consume(&mut pending, 2, &mut data, &mut out),
            1
        );
        assert_eq!(out, vec![1, 2, 3, 4, 5]);
        assert_eq!(pending, 0);
        assert_eq!(R633KT_583C84_FLOAT_BYTES, 4);
        assert_eq!(R633KT_583C84_DATA_OFF, 44);
    }

    #[test]
    fn r633kt_585a20_ring16_stereo() {
        assert_eq!(r633kt_585a20_precheck(0), -1);
        assert_eq!(r633kt_585a20_precheck(1), 0);
        assert_eq!(r633kt_585a20_scaled(28), 30);
        assert_eq!(r633kt_585a20_scaled(56), 60);
        assert!(r633kt_585a20_need_new(1, 28));
        assert!(!r633kt_585a20_need_new(0, 28));
        assert!(r633kt_585a20_need_new(21, 48));
        assert!(!r633kt_585a20_need_new(20, 48));
        assert_eq!(r633kt_585a20_overshoot(20, 48), 0);
        assert_eq!(r633kt_585a20_overshoot(21, 48), 1);
        assert_eq!(r633kt_585a20_overshoot(30, 48), 10);
        assert_eq!(r633kt_585a20_retreat(0x1000, 3), 0x0FF4);
        assert_eq!(
            r633kt_585a20_pack(1, 2, 3, 4),
            (0x0001_0002u32, 0x0003_0004u32)
        );
        assert_eq!(r633kt_585a20_zero_words(3), 6);
        assert_eq!(R633KT_585A20_SRC_OFF, 20);
        assert_eq!(R633KT_585A20_OUT_OFF, 16);
        assert_eq!(R633KT_585A20_CAP_OFF, 24);
        assert_eq!(R633KT_585A20_RD_OFF, 28);
        assert_eq!(R633KT_585A20_PENDING_OFF, 32);
        assert_eq!(R633KT_585A20_DATA_OFF, 36);
    }

    #[test]
    fn r633kt_48acd0_mouse_dispatch() {
        let x = obs("48ACD0.x");
        let y = obs("48ACD0.y");
        assert_eq!(x, [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38]);
        assert_eq!(y, [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67]);
        assert_eq!(r633kt_48acd0_delta(x[0], 0), 365);
        assert_eq!(r633kt_48acd0_delta(x[0], 7 << 16), 358);
        assert_eq!(r633kt_48acd0_delta(x[6], 0), 0x38);
        assert_eq!(r633kt_48acd0_dispatch(true, 12), 0);
        assert_eq!(r633kt_48acd0_dispatch(true, 13), 1);
        assert_eq!(r633kt_48acd0_dispatch(true, 14), 0);
        assert_eq!(r633kt_48acd0_dispatch(true, 0x4800), 2);
        assert_eq!(r633kt_48acd0_dispatch(true, 0x5000), 3);
        assert_eq!(r633kt_48acd0_dispatch(true, 20480), 3);
        assert_eq!(r633kt_48acd0_dispatch(false, 13), 0);
        assert_eq!(r633kt_48acd0_rc(0), 0);
        assert_eq!(r633kt_48acd0_rc(1), 2);
        assert_eq!(r633kt_48acd0_rc(3), 2);
        assert_eq!(r633kt_48acd0_probe_branch(0), None);
        assert_eq!(r633kt_48acd0_probe_branch(1), Some(1));
        assert_eq!(r633kt_48acd0_probe_branch(2), None);
        assert_eq!(r633kt_48acd0_probe_branch(3), Some(2));
        assert_eq!(r633kt_48acd0_probe_branch(4), None);
    }

    #[test]
    fn r633kt_583800_ringf32_pairs() {
        assert_eq!(r633kt_583800_precheck(0), -1);
        assert_eq!(r633kt_583800_precheck(1), 0);
        assert_eq!(r633kt_583800_blocks(100, 20, 50), 56);
        assert_eq!(r633kt_583800_blocks(100, 20, 10), 28);
        assert_eq!(r633kt_583800_blocks(100, 20, 60), 56);
        assert_eq!(r633kt_583800_blocks(100, 20, 56), 56);
        assert_eq!(r633kt_583800_blocks(100, 20, 57), 56);
        assert_eq!(r633kt_583800_blocks(48, 20, 100), 28);
        assert_eq!(r633kt_583800_blocks(48, 20, 10), 28);
        assert_eq!(r633kt_583800_blocks(20, 20, 10), 0);
        assert!(r633kt_583800_need_new(1, 28));
        assert!(!r633kt_583800_need_new(0, 28));
        assert_eq!(r633kt_583800_overshoot(20, 48), 0);
        assert_eq!(r633kt_583800_overshoot(21, 48), 1);
        assert_eq!(r633kt_583800_retreat(0x1000, 2), 0x0FF8);
        assert_eq!(r633kt_583800_pair_to_f32(0xFFFF, 0x8000), (-1.0, -32768.0));
        assert_eq!(r633kt_583800_pair_to_f32(0x7FFF, 0), (32767.0, 0.0));
        assert_eq!(R633KT_583800_SRC_OFF, 20);
        assert_eq!(R633KT_583800_OUT_OFF, 16);
        assert_eq!(R633KT_583800_CAP_OFF, 24);
        assert_eq!(R633KT_583800_RD_OFF, 28);
        assert_eq!(R633KT_583800_PENDING_OFF, 32);
        assert_eq!(R633KT_583800_DATA_OFF, 36);
    }

    #[test]
    fn r633kt_4a96d0_numeric_input() {
        assert_eq!(
            r633kt_4a96d0_action(0, 13, true),
            R633Kt4a96Action::StartEdit
        );
        assert_eq!(r633kt_4a96d0_action(0, 13, false), R633Kt4a96Action::None);
        assert_eq!(r633kt_4a96d0_action(0, 14, true), R633Kt4a96Action::None);
        assert_eq!(r633kt_4a96d0_action(2, 13, true), R633Kt4a96Action::None);
        assert_eq!(r633kt_4a96d0_action(1, 13, true), R633Kt4a96Action::Commit);
        assert_eq!(r633kt_4a96d0_action(1, 27, true), R633Kt4a96Action::Cancel);
        assert_eq!(r633kt_4a96d0_action(1, 0, true), R633Kt4a96Action::Edit);
        assert_eq!(r633kt_4a96d0_action(1, 13, false), R633Kt4a96Action::Commit);
        assert_eq!(r633kt_4a96d0_action(1, 14, true), R633Kt4a96Action::Edit);
        assert!(r633kt_4a96d0_commit_ok(true, false, false));
        assert!(r633kt_4a96d0_commit_ok(true, true, true));
        assert!(!r633kt_4a96d0_commit_ok(true, true, false));
        assert!(!r633kt_4a96d0_commit_ok(false, false, true));
        assert!(r633kt_4a96d0_bounds_reset(true, false));
        assert!(!r633kt_4a96d0_bounds_reset(true, true));
        assert!(!r633kt_4a96d0_bounds_reset(false, false));
        assert_eq!(r633kt_4a96d0_set_edit_flag(0), 0x20);
        assert_eq!(r633kt_4a96d0_clear_edit_flag(0x20), 0);
        assert_eq!(r633kt_4a96d0_clear_edit_flag(0x30), 0x10);
        assert_eq!(R633KT_4A96D0_STATE_OFF, 92);
        assert_eq!(R633KT_4A96D0_BOUNDED_BYTE, 94);
        assert_eq!(R633KT_4A96D0_LO_OFF, 96);
        assert_eq!(R633KT_4A96D0_HI_OFF, 100);
        assert_eq!(R633KT_4A96D0_VALUE_PTR_OFF, 116);
        assert_eq!(R633KT_4A96D0_COUNT_OFF, 120);
        assert_eq!(R633KT_4A96D0_BUF_OFF, 128);
        assert_eq!(R633KT_4A96D0_CB_OFF, 144);
        assert_eq!(R633KT_4A96D0_FLAGS_OFF, 8);
        assert_eq!(R633KT_4A96D0_BUF_LIMIT, 15);
        assert_eq!(R633KT_4A96D0_KEY_ENTER, 13);
        assert_eq!(R633KT_4A96D0_KEY_ESCAPE, 27);
    }

    #[test]
    fn r633kt_4a8480_text_field_draw() {
        assert_eq!(obs("4A8480.template"), [0; 7]);
        assert_eq!(r633kt_4a8480_color(false), 0xFF34_F9D5);
        assert_eq!(r633kt_4a8480_color(true), 0xFFFF_E440);
        assert_eq!(r633kt_4a8480_format(0), "%d");
        assert_eq!(r633kt_4a8480_format(1), "%d %s");
        assert_eq!(r633kt_4a8480_format(2), "%d %s");
        assert_eq!(r633kt_4a8480_format(3), "%d");
        assert_eq!(r633kt_4a8480_suffix_off(0), 0);
        assert_eq!(r633kt_4a8480_suffix_off(1), 108);
        assert_eq!(r633kt_4a8480_suffix_off(2), 112);
        assert_eq!(r633kt_4a8480_suffix_off(3), 0);
        assert!(r633kt_4a8480_is_edit(1));
        assert!(!r633kt_4a8480_is_edit(0));
        assert!(!r633kt_4a8480_is_edit(2));
        assert_eq!(r633kt_4a8480_text_x(100, 0xFFF6), 90);
        assert_eq!(r633kt_4a8480_text_x(100, 12), 112);
        assert_eq!(R633KT_4A8480_TEMPLATE_BYTES, 256);
        assert_eq!(R633KT_4A8480_TEMPLATE_DWORDS, 64);
        assert_eq!(R633KT_4A8480_FIELD_DWORDS, 65);
        assert_eq!(R633KT_4A8480_COLOR_ALPHA, 0xFF80_0000);
        assert_eq!(R633KT_4A8480_COLOR_FOCUS, 0xFF34_F9D5);
        assert_eq!(R633KT_4A8480_COLOR_IDLE, 0xFFFF_E440);
        assert_eq!(R633KT_4A8480_TEMPLATE, 0x0074_15D0);
    }

    #[test]
    fn r633kt_514c90_timer_draw() {
        assert_eq!(obs("514C90.fmin"), [0x3C23_D70A; 7]);
        assert_eq!(obs("514C90.sc_lo"), [0xA0CE_5129; 7]);
        assert_eq!(obs("514C90.sc_hi"), [0x3EE8_45C8; 7]);
        assert_eq!(r633kt_514c90_min(), 0.01f32);
        assert_eq!(r633kt_514c90_scale(), 1.0 / 86400.0);
        assert!(r633kt_514c90_valid(0));
        assert!(r633kt_514c90_valid(8));
        assert!(!r633kt_514c90_valid(9));
        assert_eq!(r633kt_514c90_color(true, 0), 0xFFFF_FFFF);
        assert_eq!(r633kt_514c90_color(false, 0), 0xFF80_0000);
        assert_eq!(r633kt_514c90_color(false, 1), 0xFF34_F9D5);
        let s = r633kt_514c90_scale();
        assert_eq!(r633kt_514c90_elapsed(0.0, 0.0, 1.0, s, 1.0), 1.0);
        assert_eq!(r633kt_514c90_elapsed(0.0, 0.0, 0.01, s, 0.0), 0.01 * s);
        assert_eq!(r633kt_514c90_elapsed(1.0, 0.0, 0.01, s, 0.0), s);
        assert_eq!(r633kt_514c90_elapsed(86400.0, 0.0, 0.01, s, 1.0), 1.0);
        assert_eq!(r633kt_514c90_elapsed(10.0, 0.0, 1.0, s, 1.0), 1.0);
        assert_eq!(r633kt_514c90_elapsed(10.0, 0.0, 1.0, s, 0.0), 10.0 * s);
        assert_eq!(r633kt_514c90_anchor(100, 7), 103);
        assert_eq!(r633kt_514c90_anchor(100, 8), 104);
        assert_eq!(r633kt_514c90_anchor(100, 0), 100);
    }
}
