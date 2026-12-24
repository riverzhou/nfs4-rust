//! Round 634 Batch LA -- dump-numeric alignment of 24 functions (942..996 B).
//!
//! Evidence is restricted to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! state extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! 23 of 24 code ranges are byte-identical in 7/7 dumps (22313 bytes). `sub_51EEA0` is
//! identical in 6/7; the `pause` dump has a 5-byte `E9` entry detour and the remaining
//! 956 bytes are byte-identical to the decompiled body.
//!
//! `R634LA_OBS` holds the observed value in each of the seven dumps, in `R634LA_DUMPS`
//! order; the constant tables and tests below are table-driven over those values.

#![allow(dead_code)]

pub const R634LA_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R634LaFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R634LA_FUNCS: [R634LaFn; 24] = [
    R634LaFn {
        name: "sub_4B7290",
        ea: 0x004B7290,
        size: 942,
        sha256: "01bf6641ba55392c8df1d7c5e36cfc10bfaab456cfca41bd2a8f902d0008916c",
        fnv64: 0x9E892D4E8EF90E58,
        semantic: "car asset selector (a1+200): cases 1..6/8..13 pick fce name via 4B6E70..4B71F0; case 4/6 uses hi16(a1+204), case 5 uses 7C4CE4, case 8 gates on 7C4D04 (0 -> fields 228/236=0, else index 7C4D04-5 or 4B71F0(7C4D04-1) with 228=index+5), cases 9..13 read 72B848, 72B84C, 4B7170/4B7130, 68BFD4[0], 72B830; text at +256 '%s%s' + aFce, +288 'tr.TGA' for case 5 else '%s00.TGA', +320 'fedata.fsh'",
        test: "r634la_4b7290_asset_path",
    },
    R634LaFn {
        name: "sub_428290",
        ea: 0x00428290,
        size: 944,
        sha256: "9c79569e4fbf861a2671c9806f92685a3245caf8c6b11c277f2ecb302054aa73",
        fnv64: 0xCD2CDAFBC87CA444,
        semantic: "nearest-obstacle top-N: scan 64F194 entries of 64F1A8 stride 96, require dword[23]!=0 and hi16(5CEFC0+18j+2)<0; distance 4293F0(best...); if score 5CEFC0[j] > distance, insert (entry, meta, dist, x,y,z) into sorted top a2 slots then copy up to a2 records into 5CED9C[49*a1+27+10i] and count 5CEE04[49*a1]",
        test: "r634la_428290_topn",
    },
    R634LaFn {
        name: "sub_4C1AE0",
        ea: 0x004C1AE0,
        size: 945,
        sha256: "62f36c54cf55b296832f408aef17c8d93f31841ff3f57bf30b0b69214a43cbae",
        fnv64: 0x28C605974530B68A,
        semantic: "race state reset: zero struct; 7C3C04=6308; copy 5BD118/5BD11C -> 7C3C08/0C; pair flags 7C3C98=hi(503EF0(0,2)); 7C3CA0=5, 7C3CA4=1, 7C3C9C=3, 7C3CE0/7C3CD8=1, 7C4D04=2, 7C4D00=7, 7C4CEC=2, 7C3D10/14/18=1/2/3, 7C4D38=4, 7C3D60=1.0f, 7C3CF0..7C3D08=100, 7C4708/0C/18=100, 7C4710=50; 7C3C10!=0 -> 7C3E20=7C3DC0=2 else 0; 41F3C0() -> 7C3D0C=2 else 0; qmemcpy 1.0f into 7C4B64/7C4BB8, copy string 598C6C to 7C3C50, if 7C3E88[0]!=0 clear 7C4B60",
        test: "r634la_4c1ae0_reset",
    },
    R634LaFn {
        name: "sub_4ED390",
        ea: 0x004ED390,
        size: 952,
        sha256: "86100420868a1588879418b37c039176e197e4dc6ee0d18b4f7eb3ac79f247de",
        fnv64: 0x6E98C7D0211F5821,
        semantic: "instance morph blend: t=a6 clamped to [0,1], keep=1-t; reject null a1 or a2 outside [0,a1[71]); count=a1[a2+328]; for each of count instances advance 9 floats; when old blend < t and squared delta sum < a7*a7: store t, OR 1 into flags dword, lerp 6 floats out1=(1-t)*inA+t*inB and out2=(1-t)*inC+t*inD; OR 2 into result; tail 4ED0E0(a1,a2)|result",
        test: "r634la_4ed390_blend",
    },
    R634LaFn {
        name: "sub_5544A0",
        ea: 0x005544A0,
        size: 957,
        sha256: "11de617ee6e624d88f779e5c031d5154315a5e48f57ef8cc275366af0e5cf3be",
        fnv64: 0x7A11EBB60236D535,
        semantic: "network/session pump: store 5469B0() handle at 9E9510[0], clear +4/+24; loop while +4==0: 56E030() event else 546A20(handle); event[8] switches: 1 copy event string, 545B30(event[7]), 54D640 parse, 5646F0/564590/5646C0, 54D970 + plib_free/plib_malloc, possibly clear event[8]/[6]/[2]; 2 parse event[7]; 3 free when 9E9510[8]!=0; 4 clear 9E9510[8]; then 56DF30(event), clear +24, 546790(1); exit frees 9E9510[8], delay__0(*(9E9510)), clear handle",
        test: "r634la_5544a0_events",
    },
    R634LaFn {
        name: "sub_4FAF20",
        ea: 0x004FAF20,
        size: 961,
        sha256: "0d276d08384524d2b4237d4deda361259dad4209d84e55bd717e4c94657f3a21",
        fnv64: 0xF32E320D495B2908,
        semantic: "registry server settings: lpData!=null and a1 nonempty -> SubKey = 'SOFTWARE\\Electronic Arts\\Network Play System\\System' + asc_59B882 + a1, RegOpenKeyExA, query Login/Lobby/PatchServerIP to lpData+0/256/512 and *ServerPort into dwords 192/193/194 via 55A520; then open base key and for each zero field re-query default names (+ '_0'); close key",
        test: "r634la_4faf20_registry",
    },
    R634LaFn {
        name: "sub_51EEA0",
        ea: 0x0051EEA0,
        size: 961,
        sha256: "2b28daafd809bd9d1ae3910f5a2015884ab734d8e258a26840da6d6f345cbe21",
        fnv64: 0xAA6EAB19A780B81D,
        semantic: "race HUD frame: if 825D88==0: 51EDC0(), 8554A4=-8*abs(853B6C); if 853B24==0: 519FA0(853A90,&v43,..,&v42) -> 855478..85549C = int(v41 * 0.1/0.2/0.22/0.6/0.75/0.9), int(v42 * 0.11/0.185/0.09/0.02), + 85547C/480 override 0.3/0.32 when 7C4BF4==3; v43 += v41*8554A4/640; 520E40(flt_7CB06C,-256,v43,v41+v43,v42*0.02,4); timer 520E40(flt_7CB078,-8421377,...,v40-v42*0.025,4) when (9E6D54&0x80) && mode in 1..3 && 741410!=0; 8554A0=52C380(); 4A5700(0,1,0); route mode 0..4 -> 520880/520B90/51F800/(7C4BEC?5203D0:51FC50)/51F270; 52F810",
        test: "r634la_51eea0_hud",
    },
    R634LaFn {
        name: "sub_4063D0",
        ea: 0x004063D0,
        size: 965,
        sha256: "1488143bf9399f9c8f7bcc79607fff39627d6f6aaf2d9a8d6b1e586d3a505a63",
        fnv64: 0xB40124B7ADCC0A56,
        semantic: "player glyph size/column update: a1+664 object valid with *v1!=0 and v1[15]!=0 -> v15=v1[4]; 546ED0(&5CBC30, v15+8); v12=sqrt(f38^2+f30^2)*0.01; v13=v12*1.2; word+4 = 2*(int)(*(float*)(v15+2084)*v13*(1/6)), min 20; half-width offset = -(hi16(word+2))/2 when 7C4CF0 != !(byte(v15+1449)&2) else -(...)/-2; wrap pos(v15+248)+off into [0,65A9D0); store word+2",
        test: "r634la_4063d0_bounds",
    },
    R634LaFn {
        name: "sub_467770",
        ea: 0x00467770,
        size: 966,
        sha256: "17abef1458f35c5551aab1f4e815af6b91f1bf2bb241956fa1038b85bd1677c6",
        fnv64: 0x7DF20857985EA2F4,
        semantic: "15 x 537820(a,b,c,d) gradient rectangle calls: call 0 uses 0xD8000008 x4; call 6 uses 0xFF004BBE on corners 0/3 and 0xFF120844 on 1/2; call 13 uses 0xFF004BBE on corners 0/1 and 0xFF120844 on 2/3; all other 12 calls use 0xFF120844 x4",
        test: "r634la_467770_gradient",
    },
    R634LaFn {
        name: "sub_46B750",
        ea: 0x0046B750,
        size: 966,
        sha256: "4d926877a2e7c78a839c7c93fd28797bc1622164f0af3a268117aab60ccc7a68",
        fnv64: 0x476D4B57EE4CBAE2,
        semantic: "quad list state sync: bits at a1+6; bit1 -> 5B2B94=1/0 via 9E800C(104,..); bit8 -> 5B2B98=0 else 8287D0 via 9E800C(21,..); bit0x80 -> 5B2BAC=0/1 (5B2BA0>0) via 9E800C(106,..); bit0x40 -> 5B2B9C=1/0 via 9E800C(13,..); walk linked list while next word+4==0 and word+6 unchanged: hosted quad: bit4 copies 8 floats to the four corners' +24/+28, else if !(bit2) writes default UVs (0,0)(1,0)(1,1)(0,1); sync 5B2B90 to quad dword+4 via 9E800C(1,..); bit0x20 -> 456000, non-zero vertex flags -> 454E60, else alpha+fog f8 = 5B0830*(1-f12)+5B0834 and 9E7FEC",
        test: "r634la_46b750_quad",
    },
    R634LaFn {
        name: "sub_414760",
        ea: 0x00414760,
        size: 967,
        sha256: "43282c386f604c4c13324c89e209082849ca1167641cb2037c8abdd3a0292a8b",
        fnv64: 0x1C4F6BC84BAD52B6,
        semantic: "AI event dispatch: if 4132E0(1) -> 35/38 events with sub_5474D8 rolls > 0x1E (>30) / > 0x32 (>50) and 413F90(0/1); else if 7C4CA0==1 and *(*(*(a1+1456)+1460)+44) <= 0x40000000 -> 35/38/118 events, roll > 0x32; else -> roll>0x32 picks 117 vs 35, extra roll>0x1E, >0x3C then 140/119; always 5CCE00[2*(a1+1736)] = 0xFFFF and 413330 at end",
        test: "r634la_414760_route",
    },
    R634LaFn {
        name: "sub_455C30",
        ea: 0x00455C30,
        size: 967,
        sha256: "3ee5fc36478ccd78b21b9b0338e0bb03b4cdcde9b99a22eaf61a22f013c1e469",
        fnv64: 0x0AAA2168E102E01C,
        semantic: "quad batch: aggregate byte +20 over a1 quads of 4 vertex indices (stride 4, vertex stride 32) into OR v20 and AND v21; if v21==0: v20!=0 -> for each quad 454E60(v0,v1,v3,v2); else per vertex if sign bit of dword(v+12) clear and bits <= 1.0 then v10=1-f12 else 0, store f8=5B0830*v10+5B0834, then 9E7FD0(a1,a2,a3)",
        test: "r634la_455c30_batch",
    },
    R634LaFn {
        name: "sub_4DE520",
        ea: 0x004DE520,
        size: 968,
        sha256: "3ec871b11180246292cb54d25938e23e0d7ecfa939558ebd5d32f1e3012838dc",
        fnv64: 0xC914C2450E3B3D2C,
        semantic: "grid line mesh: if 4DE8F0()!=0 and 7CB0B8==0: rect 81154C[4*a1] x1/y1/x2/y2 +/- margins 7CB08C/7CB088; v17=(y2-y1)*0.125, v5=(x2-x1)*0.1, doubled when 853A98<640; step x=(int)(853A98*(v17*1/640)), step y=(int)(853A9C*(v5*1/480)); loops start at mid-step from min corner, stop at >= max or 62 vertices, each iteration writes 2 vertices at (pos,y1)/(pos,y2) then (x1,pos)/(x2,pos); 469170(1,0); 9E7FAC(vertices/2, v4, &5BC794)",
        test: "r634la_4de520_grid",
    },
    R634LaFn {
        name: "sub_412F00",
        ea: 0x00412F00,
        size: 969,
        sha256: "e39479ca03219ca38c6e1d79aaf233367f399240914035fdc4cf4168af722676",
        fnv64: 0x5FAC3917B01D581C,
        semantic: "roster text rows for mode 7C4BF4==3: prefix = 'B_0' when 7C3C10 in {0,3,4,5} and 7C4CE4 in {0,5}, else off_5ACE74[7C3C10]; copy 5CCDF8=0, first row=15; for i<661A60: row dwords +260 = *(*(661D58[i]+536)+20), +324 = *(661D58[i]+488); name 472590, colour 45E400(byte 7C4D8D[112*i]); when row+260 < 0x32 and 472EA0()==0: 472920/472720 name tail, suffix 'Ipspchn' if 7C4CE4<10 else 'Ipspch', append prefix; custom colour 99 when (row324<=1 && 7C4BEC==1) or row324==7C4D24 or flat index 42/24; 412A00(row, tmp, 15+row, colour, row324)",
        test: "r634la_412f00_roster",
    },
    R634LaFn {
        name: "sub_427810",
        ea: 0x00427810,
        size: 975,
        sha256: "1fd59a3a809105541ade73be66fed2b7057f2d1b7508faaa10d205e5176bfc50",
        fnv64: 0xC46D1DF9E2BB8649,
        semantic: "race ranking update for slot a1: record *(&5CED9C[49*a1+47]); 0 -> return; 427710(rec,a2); 427520(rec+8,rec+20,off_5AE5E0); 7C4BEC==1 -> distance arg 49152 if a1!=0 else 0x3FFF; else if 43DED0() not in {1,2} -> 429350(); 4293F0(a1,&5CEF24,rec,rec,d); v20=d; if d: v19=427440(...)/d; v18=d*d; budget = *(*(v16+536)+32)==1 ? *(*(v16+1140)+376)+1000 : +2000, minus 500 if u16(v16+420)>5; loop i<*(v16+2108): code at +2116 8->(v11?9:8), 10->(v11?11:10); if type(+2112) in {5,3} && code>-1 -> 42CDF0 else 42CB70; flags +504&0x20: +1732&0x10 ? 427670(v18,v17) : 42ED40, 5256A0(v11); else +1110!=0 -> 42DF90 and mark [v14+4]=1; else if [v14+4]!=0 -> 42E0B0 and clear",
        test: "r634la_427810_rank",
    },
    R634LaFn {
        name: "sub_492FF0",
        ea: 0x00492FF0,
        size: 975,
        sha256: "974d6601385712db6795e65a69d8bdc24e4f3957d7dee6e95d6f74a0432eeb6d",
        fnv64: 0x4F6E82B66620C4E7,
        semantic: "race menu result handler: if 729430!=0 v7=729430 and clear; else 491990(72939C), compare hi16(*(72939C+24)) with v12, if differ 490500 -> copy word+26 to +28; +26 = v12 (or 100 when -1); v13=49EA40(); if word!=0: 480190()!=0 -> 484A70 else 490D60(72939C,v13) and if 7C4BEC>1 460660; when v7!=0: 729398=v7; case 5: v9=&68DB34[70*hi16(22)+70*hi16(24)]; if 490CA0(...)==v9 -> v7=3 else if *v9==6 v8=v9[24], non-zero -> strcmp scan 68C884[12*i], i<68DB30; cases 6,10..17 -> 491F00, v6=0; case 9 -> 491F00+4920F0; v7 in {1,3} -> 492560 when not base 68C870; v6!=0 -> call 72939C+16 function, return 0; result map 10->5,11->4,12->3,13->6,14->2,15->1,17->7; default row[6] string -> 47ED80(...,'PSE_CONTINUE') != 0 -> 1",
        test: "r634la_492ff0_result",
    },
    R634LaFn {
        name: "sub_4DBC20",
        ea: 0x004DBC20,
        size: 978,
        sha256: "727bbe09f6c0c6b03224817ba92dabfc3da3486e3f54a830cd81bc31b3fc8141",
        fnv64: 0x30D029DEEFABECA9,
        semantic: "skid quad emit: v29=*(a2+1736); v30=87F398[20*v29]; v25=4CEE80(a1); if a3!=0 and 87F364[20*v29]!=0: 4DBA60(a1, 64F1A4+84*v30 floats, &v21); heading v31/v32 from 64F1A4+84*v30+36/+44, rotated by (81A574,81A570) when *(v25+19) not in {0,2}; len=599C67; sign = 7C4CF4 ? -1 : 1; quad=(cx+sign*len*v31, cy-len*v32, cx-sign*len*v31, cy+len*v32); if 81A5D0[a1]==0 append to buffer 81156C (count+=2, writes 8 floats + colour 0xFF339955); else clip both points against 7CBAC4[a1] rect via 4D0EF0",
        test: "r634la_4dbc20_quad",
    },
    R634LaFn {
        name: "sub_542FF0",
        ea: 0x00542FF0,
        size: 982,
        sha256: "50186e27a80934a1f59ab0ab35f4e8209938b6e20f0a16ca751b1e5b9bcaa599",
        fnv64: 0xA3A97802AD551754,
        semantic: "trail particle update: v12=*(a1+4); if 853B5C - 8B1C28[v12] > 1: v14=439B00(a1); 8B1C28[v12]=853B5C; decrement 8C1650[100*v12+5*i] to 8B1C18; 546E80(8B6748[v12]); for j<a2: v15=&8B1C48[2400*v12+3j], v16=&8B6748[2400*v12+3j]; if 8B1BCC==2 && byte(v15+8)==0: v16[0]+=(54CE80()>>4)*5A9D9B, v16[2]+=(54CEF0()>>4)*5A9D9B; dx=x-*(a1+8), dy=y-*(a1+12), dz=z-*(a1+16); in range dy,|dx|,|dz|<=half -> continue; else byte(v15+8)=v14, out-of-range axis snaps to opposite bound, other axes pick random spans (80/90/70 rand+28) and write a1+8+(dx,dy,dz)",
        test: "r634la_542ff0_particles",
    },
    R634LaFn {
        name: "sub_4637A0",
        ea: 0x004637A0,
        size: 983,
        sha256: "3318304db7179b3978566c53040a40e7cd4fc5fdcdc4a094d3865af1cecf5d2d",
        fnv64: 0xAAE6F4F425E0E431,
        semantic: "race menu state machine (*(682108+88)): 0 -> flags|8, return 0; 1 -> if 676170==0 state=0+463C10 else clear flags&0xF7, 681EE0=0, 463C10, 451120(7C4CE0), 451150(&v18[676174+13]), v23= v16[676178+8] max 20, 505F40, state=2, 453090(v16) switch 0/1/2 with 530080/463DB0/477220 and 481E40(463720) when 681EE0!=0; 2 -> 463CE0()!=0 state=4; 4 -> 484B80; 505FA0()!=0: 49F820(v25), sprintf(681E60,...), 681EE0=&681E60, 481E40(463750), state=3 else state=6; 5 -> *(5B21AC+108)=4, 4890B0(1,676178)x2, 5060A0()!=0 state=6; 6 -> if 505FA0()!=0 4890B0(0,...)x2, *(5B21AC+108)=0xFF0B5BC8, state=7, 484B80(1), 681EE0=530080, 481E40(4636E0)",
        test: "r634la_4637a0_flow",
    },
    R634LaFn {
        name: "sub_55A580",
        ea: 0x0055A580,
        size: 985,
        sha256: "766008cee4eb0a2ea2e2664f7ad1e598cd0d85bba17c28d7349c184f55184801",
        fnv64: 0xABC68B3DD6993F22,
        semantic: "THRASH driver loader: LoadLibraryA(a1), on failure LoadLibraryA(a1+'a'); if module: fill 33 function slots 9E7FA0..9E8020 via GetProcAddress (about/clearwin/clip16/drawline/drawpoint/drawquad/drawtri/drawtrif/drawtrim/drawtris/flushwin/init/is/lock/win/pageflip/readrect/restore/selectdi/setstate/settexture/setvideo/sync/talloc/reset/tupdate/unlock/window/writerec); v2=1, 5C39B4=0; 9E800C(31,104) when present; if 9E801C null return 1; v4=about(v5[0]); magic 33444658 or 33444632 -> 5C39B4=1; return 1",
        test: "r634la_55a580_loader",
    },
    R634LaFn {
        name: "sub_49CE80",
        ea: 0x0049CE80,
        size: 987,
        sha256: "2e640171febb8966926561bc488754e80df8273b95a2479ec6c66ef6cbdfba43",
        fnv64: 0xE34527D4EE501458,
        semantic: "gauge row: v14=(s32 at 5B9256+2*a1 >> 16)+8; disabled = 490430() || 4AA050()==0 || (a3&0x7FFFFFFF)==0 || *(float*)&a3 > a4; alpha = disabled ? 102 : 255; 4AA380() if !=255 and <alpha -> alpha; palette bases 0xFFFF0000/0xFFFF8000/0xFF064FC6/0xFF043B97/0x59FFFFFF, when disabled OR alpha<<24 into each (0xFF0000/0xFF8000/0x64FC6/0x43B97/0xFFFFFF), draw 534620/535480, 536110((alpha<<24)|0xFFFFFF, v14); if scale a2 !=0 draw 5378D0 bars and 49F820/49F240; final 49F990(2,(alpha<<24)|0xFFFFFF)",
        test: "r634la_49ce80_gauge",
    },
    R634LaFn {
        name: "sub_544AF0",
        ea: 0x00544AF0,
        size: 988,
        sha256: "ad006574ab7006a61eb434e2369b8cdb129f1af02aed38716dcd18d5ead9c31b",
        fnv64: 0xE6DD0A18E5824EA0,
        semantic: "swap-chain recreate/reconfigure: if 54F8D0()!=8C196C: refresh, 54F8E0(), fill 108-byte desc {108, 4103, 16512 if 8C1984!=0 else 16448, w=8C1978, h=8C197C, 32, 4, 844715353}, call vtbl+24; failure -> 8C1984=2; 54CA10; if 8C1984==1 && 5C596C!=8C1968: update 8C1968, mode v22=2 if 8C1980 else 1, 560630(1); 54CA30; vtbl+96 result 0x887601C2 -> vtbl+108 (0x8876024B early return else fail); vtbl+100, vtbl+128, per-row 560A7C; rect [0,0,w-1,h-1], Point=8C1970, v12=(w*v22+origin.x, h*v22+origin.y), ClientToScreen, vtbl+116, 56-byte present params {56,1,1,1}, vtbl+132 (borderless) or vtbl+20 (fullscreen)",
        test: "r634la_544af0_swapchain",
    },
    R634LaFn {
        name: "sub_4B6900",
        ea: 0x004B6900,
        size: 995,
        sha256: "54231198f0fc1c246c3aca29c64e3b84cc0a9af4383f107915c0647efedef147",
        fnv64: 0xD4AACEDB53247979,
        semantic: "car object init: flags byte8 |= 0x10; +276=0; +268=4B68B0; +152/156/160 = +164/168/172; hi16(a1+198) in 1..3 or 8..10 or word200 in {11,12,13} -> +272=4B5330 else 4B5FE0; word112!=0 ? (+100 ?= &5B935C) : +100=0; defaults 244=0, 212=255, bytes 262/260/259=0, 261=1, 208=0, words 38/40=-1,42/44=0, 232/236/228=-1, 240=0, byte263=0, flags|=8; free +264 (4B6E70+545B30), +248/+96 via 4EFE50, +252 via 545B30; +264=545990(a2,416); +244=4EDBF0(); loop 4B8160 while byte260!=0 && ret!=0 && dword(264)+412!=8; scale +176..196 = +116..136 * dbl_598962 (1/360); 825D84&&word200!=5 -> +156=0x3F3D70A4; 825D84 -> zero +188/+192/+196; +140..148=+164..172; zero +216/+220/+224",
        test: "r634la_4b6900_init",
    },
    R634LaFn {
        name: "sub_425770",
        ea: 0x00425770,
        size: 996,
        sha256: "100ef71b8c87366cd8d9840ada22b35d8e76d34dd15dc37488d6567dbd3a1f46",
        fnv64: 0x85413976354D4CC0,
        semantic: "traffic random sound events: 7C4BEC==1 -> special (v34=49152 if a3!=0 else 0x3FFF); pos=(a1+248): [125,135] -> rand%8000>7900 then 42E1F0(rand&0x7F) and rand%100>50 -> second 42E1F0; [157,165] -> rand%8000>7900 then 42E1F0(rand&0x7F) with rand%90+28; [500,510] -> rand%8000>7900 then 42E1F0; pos<36 or [205,972] -> rand%8000>7900 then rand%70+28; [73,75]/[121,124]/[146,148] and *(a1+1476)<=5 -> rand%2000>1990 then 42E1F0(rand&0x7F) and extra rand((rand&0x3F)+64)",
        test: "r634la_425770_events",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R634LaObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R634LA_OBS: [R634LaObs; 253] = [
    R634LaObs { label: "4B7290.g4B40", ea: 0x007C4B40, vals: [0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A] },
    R634LaObs { label: "4B7290.g4B94", ea: 0x007C4B94, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4B7290.g4CE4", ea: 0x007C4CE4, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4B7290.g4D04", ea: 0x007C4D04, vals: [0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002] },
    R634LaObs { label: "4B7290.gB848", ea: 0x0072B848, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4B7290.gB84C", ea: 0x0072B84C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4B7290.gBFD4", ea: 0x0068BFD4, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4B7290.gB830", ea: 0x0072B830, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4B7290.gB9310", ea: 0x005B9310, vals: [0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF] },
    R634LaObs { label: "4B7290.g1BD0", ea: 0x00741BD0, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4B7290.strTr", ea: 0x005989A2, vals: [0x542E7274, 0x542E7274, 0x542E7274, 0x542E7274, 0x542E7274, 0x542E7274, 0x542E7274] },
    R634LaObs { label: "4B7290.str00", ea: 0x005989A9, vals: [0x542E3030, 0x542E3030, 0x542E3030, 0x542E3030, 0x542E3030, 0x542E3030, 0x542E3030] },
    R634LaObs { label: "4B7290.strFed", ea: 0x005989B5, vals: [0x61646566, 0x61646566, 0x61646566, 0x61646566, 0x61646566, 0x61646566, 0x61646566] },
    R634LaObs { label: "428290.cnt", ea: 0x0064F194, vals: [0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000000, 0x00000008] },
    R634LaObs { label: "428290.tbl", ea: 0x0064F1A8, vals: [0x05BAD740, 0x0321D740, 0x032CD740, 0x0323D740, 0x0321D740, 0x00000000, 0x0319D740] },
    R634LaObs { label: "428290.out0", ea: 0x005CED9C, vals: [0x00000004, 0x00000004, 0x00000004, 0x00000003, 0x00000003, 0x00000000, 0x00000004] },
    R634LaObs { label: "428290.cnt0", ea: 0x005CEE04, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "428290.meta0", ea: 0x005CEFC0, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "428290.top0", ea: 0x005CEF24, vals: [0xC29F7FC3, 0xC29FAE4B, 0xC29FAE4B, 0xC29F120E, 0xC29F0C14, 0x00000000, 0xC29FAE4B] },
    R634LaObs { label: "4C1AE0.c04", ea: 0x007C3C04, vals: [0x000018A4, 0x000018A4, 0x000018A4, 0x000018A4, 0x000018A4, 0x000018A4, 0x000018A4] },
    R634LaObs { label: "4C1AE0.ca0", ea: 0x007C3CA0, vals: [0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005] },
    R634LaObs { label: "4C1AE0.ca4", ea: 0x007C3CA4, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000002, 0x00000002] },
    R634LaObs { label: "4C1AE0.c9c", ea: 0x007C3C9C, vals: [0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003, 0x00000003] },
    R634LaObs { label: "4C1AE0.c98", ea: 0x007C3C98, vals: [0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000001, 0x00000001] },
    R634LaObs { label: "4C1AE0.c08", ea: 0x007C3C08, vals: [0x00320004, 0x00320004, 0x00320004, 0x00320004, 0x00320004, 0x00320004, 0x00320004] },
    R634LaObs { label: "4C1AE0.c0c", ea: 0x007C3C0C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.c48", ea: 0x007C3C48, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.c4c", ea: 0x007C3C4C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.d04", ea: 0x007C4D04, vals: [0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002] },
    R634LaObs { label: "4C1AE0.d00", ea: 0x007C4D00, vals: [0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007] },
    R634LaObs { label: "4C1AE0.d10", ea: 0x007C4D10, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001] },
    R634LaObs { label: "4C1AE0.cec", ea: 0x007C4CEC, vals: [0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002] },
    R634LaObs { label: "4C1AE0.d38", ea: 0x007C4D38, vals: [0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004] },
    R634LaObs { label: "4C1AE0.d24", ea: 0x007C3D24, vals: [0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00] },
    R634LaObs { label: "4C1AE0.d28", ea: 0x007C3D28, vals: [0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020] },
    R634LaObs { label: "4C1AE0.d60", ea: 0x007C3D60, vals: [0x3F7B9DCF, 0x3F7B9DCF, 0x3F7B9DCF, 0x3F7B9DCF, 0x3F7B9DCF, 0x3F7B9DCF, 0x3F7B9DCF] },
    R634LaObs { label: "4C1AE0.f4", ea: 0x007274F4, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.cf0", ea: 0x007C3CF0, vals: [0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000061, 0x00000061] },
    R634LaObs { label: "4C1AE0.ce0", ea: 0x007C3CE0, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001] },
    R634LaObs { label: "4C1AE0.d1c", ea: 0x007C471C, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001] },
    R634LaObs { label: "4C1AE0.d20", ea: 0x007C4720, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.d54", ea: 0x007C3D54, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001] },
    R634LaObs { label: "4C1AE0.d48", ea: 0x007C3D48, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001] },
    R634LaObs { label: "4C1AE0.d4c", ea: 0x007C3D4C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.d3c", ea: 0x007C3D3C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.d40", ea: 0x007C3D40, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.d2c", ea: 0x007C3D2C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.d2b", ea: 0x007C3D2C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.d20v", ea: 0x007C3D20, vals: [0x00000011, 0x00000011, 0x00000011, 0x00000011, 0x00000011, 0x00000011, 0x00000011] },
    R634LaObs { label: "4C1AE0.b64", ea: 0x007C4B64, vals: [0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000] },
    R634LaObs { label: "4C1AE0.bb8", ea: 0x007C4BB8, vals: [0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000] },
    R634LaObs { label: "4C1AE0.d18", ea: 0x007C4718, vals: [0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064] },
    R634LaObs { label: "4C1AE0.d10v", ea: 0x007C4710, vals: [0x00000032, 0x00000032, 0x00000032, 0x00000032, 0x00000032, 0x00000032, 0x00000032] },
    R634LaObs { label: "4C1AE0.d28v", ea: 0x007C3D28, vals: [0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020] },
    R634LaObs { label: "4C1AE0.d34", ea: 0x007C3D34, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001] },
    R634LaObs { label: "4C1AE0.d50", ea: 0x007C3D50, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.c10", ea: 0x007C3C10, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4C1AE0.e20", ea: 0x007C3E20, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001] },
    R634LaObs { label: "4C1AE0.dc0", ea: 0x007C3DC0, vals: [0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004] },
    R634LaObs { label: "4C1AE0.b51", ea: 0x007C4B51, vals: [0x0080D2CF, 0x0080D2CF, 0x0080D2CF, 0x0080D2CF, 0x0080D2CF, 0x0080D2CF, 0x0080D2CF] },
    R634LaObs { label: "4C1AE0.b64v", ea: 0x007C4B64, vals: [0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000] },
    R634LaObs { label: "4C1AE0.ba4", ea: 0x007C4BA4, vals: [0x7F0083A0, 0x7F0083A0, 0x7F0083A0, 0x7F0083A0, 0x7F0083A0, 0x7F0083A0, 0x7F0083A0] },
    R634LaObs { label: "4C1AE0.ba5", ea: 0x007C4BA5, vals: [0x007F0083, 0x007F0083, 0x007F0083, 0x007F0083, 0x007F0083, 0x007F0083, 0x007F0083] },
    R634LaObs { label: "4ED390.code", ea: 0x004ED390, vals: [0x55575153, 0x55575153, 0x55575153, 0x55575153, 0x55575153, 0x55575153, 0x55575153] },
    R634LaObs { label: "5544A0.ptr", ea: 0x009E9510, vals: [0x052EE0B0, 0x0295E0B0, 0x02A0E0B0, 0x0297E0B0, 0x0295E0B0, 0x0295E0B0, 0x028DE0B0] },
    R634LaObs { label: "5544A0.code", ea: 0x005544A0, vals: [0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153, 0x56525153] },
    R634LaObs { label: "4FAF20.sys", ea: 0x005BD1E0, vals: [0x54464F53, 0x54464F53, 0x54464F53, 0x54464F53, 0x54464F53, 0x54464F53, 0x54464F53] },
    R634LaObs { label: "4FAF20.sep", ea: 0x0059B882, vals: [0x6F4C005C, 0x6F4C005C, 0x6F4C005C, 0x6F4C005C, 0x6F4C005C, 0x6F4C005C, 0x6F4C005C] },
    R634LaObs { label: "4FAF20.login", ea: 0x0059B884, vals: [0x69676F4C, 0x69676F4C, 0x69676F4C, 0x69676F4C, 0x69676F4C, 0x69676F4C, 0x69676F4C] },
    R634LaObs { label: "4FAF20.lobby", ea: 0x0059B892, vals: [0x62626F4C, 0x62626F4C, 0x62626F4C, 0x62626F4C, 0x62626F4C, 0x62626F4C, 0x62626F4C] },
    R634LaObs { label: "4FAF20.patch", ea: 0x0059B8A0, vals: [0x63746150, 0x63746150, 0x63746150, 0x63746150, 0x63746150, 0x63746150, 0x63746150] },
    R634LaObs { label: "4FAF20.loginp", ea: 0x0059B8AE, vals: [0x69676F4C, 0x69676F4C, 0x69676F4C, 0x69676F4C, 0x69676F4C, 0x69676F4C, 0x69676F4C] },
    R634LaObs { label: "51EEA0.gB24", ea: 0x00853B24, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001] },
    R634LaObs { label: "51EEA0.gD54", ea: 0x009E6D54, vals: [0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650] },
    R634LaObs { label: "51EEA0.g41410", ea: 0x00741410, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "51EEA0.gB6C", ea: 0x00853B6C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "51EEA0.f06C", ea: 0x007CB06C, vals: [0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000] },
    R634LaObs { label: "51EEA0.f078", ea: 0x007CB078, vals: [0x40100000, 0x40100000, 0x40100000, 0x40100000, 0x40100000, 0x00000000, 0x40100000] },
    R634LaObs { label: "51EEA0.mode", ea: 0x007C4BF4, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "51EEA0.flag", ea: 0x007C4BEC, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "51EEA0.EC71.lo", ea: 0x0059EC71, vals: [0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A] },
    R634LaObs { label: "51EEA0.EC71.hi", ea: 0x0059EC75, vals: [0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999] },
    R634LaObs { label: "51EEA0.EC79.lo", ea: 0x0059EC79, vals: [0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A] },
    R634LaObs { label: "51EEA0.EC79.hi", ea: 0x0059EC7D, vals: [0x3FC99999, 0x3FC99999, 0x3FC99999, 0x3FC99999, 0x3FC99999, 0x3FC99999, 0x3FC99999] },
    R634LaObs { label: "51EEA0.EC81.lo", ea: 0x0059EC81, vals: [0xC28F5C29, 0xC28F5C29, 0xC28F5C29, 0xC28F5C29, 0xC28F5C29, 0xC28F5C29, 0xC28F5C29] },
    R634LaObs { label: "51EEA0.EC81.hi", ea: 0x0059EC85, vals: [0x3FCC28F5, 0x3FCC28F5, 0x3FCC28F5, 0x3FCC28F5, 0x3FCC28F5, 0x3FCC28F5, 0x3FCC28F5] },
    R634LaObs { label: "51EEA0.EC89.lo", ea: 0x0059EC89, vals: [0x33333333, 0x33333333, 0x33333333, 0x33333333, 0x33333333, 0x33333333, 0x33333333] },
    R634LaObs { label: "51EEA0.EC89.hi", ea: 0x0059EC8D, vals: [0x3FE33333, 0x3FE33333, 0x3FE33333, 0x3FE33333, 0x3FE33333, 0x3FE33333, 0x3FE33333] },
    R634LaObs { label: "51EEA0.EC91.lo", ea: 0x0059EC91, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "51EEA0.EC91.hi", ea: 0x0059EC95, vals: [0x3FE80000, 0x3FE80000, 0x3FE80000, 0x3FE80000, 0x3FE80000, 0x3FE80000, 0x3FE80000] },
    R634LaObs { label: "51EEA0.EC99.lo", ea: 0x0059EC99, vals: [0xCCCCCCCD, 0xCCCCCCCD, 0xCCCCCCCD, 0xCCCCCCCD, 0xCCCCCCCD, 0xCCCCCCCD, 0xCCCCCCCD] },
    R634LaObs { label: "51EEA0.EC99.hi", ea: 0x0059EC9D, vals: [0x3FECCCCC, 0x3FECCCCC, 0x3FECCCCC, 0x3FECCCCC, 0x3FECCCCC, 0x3FECCCCC, 0x3FECCCCC] },
    R634LaObs { label: "51EEA0.ECA1.lo", ea: 0x0059ECA1, vals: [0xC28F5C29, 0xC28F5C29, 0xC28F5C29, 0xC28F5C29, 0xC28F5C29, 0xC28F5C29, 0xC28F5C29] },
    R634LaObs { label: "51EEA0.ECA1.hi", ea: 0x0059ECA5, vals: [0x3FBC28F5, 0x3FBC28F5, 0x3FBC28F5, 0x3FBC28F5, 0x3FBC28F5, 0x3FBC28F5, 0x3FBC28F5] },
    R634LaObs { label: "51EEA0.ECA9.lo", ea: 0x0059ECA9, vals: [0x7AE147AE, 0x7AE147AE, 0x7AE147AE, 0x7AE147AE, 0x7AE147AE, 0x7AE147AE, 0x7AE147AE] },
    R634LaObs { label: "51EEA0.ECA9.hi", ea: 0x0059ECAD, vals: [0x3FC7AE14, 0x3FC7AE14, 0x3FC7AE14, 0x3FC7AE14, 0x3FC7AE14, 0x3FC7AE14, 0x3FC7AE14] },
    R634LaObs { label: "51EEA0.ECB1.lo", ea: 0x0059ECB1, vals: [0x70A3D70A, 0x70A3D70A, 0x70A3D70A, 0x70A3D70A, 0x70A3D70A, 0x70A3D70A, 0x70A3D70A] },
    R634LaObs { label: "51EEA0.ECB1.hi", ea: 0x0059ECB5, vals: [0x3FB70A3D, 0x3FB70A3D, 0x3FB70A3D, 0x3FB70A3D, 0x3FB70A3D, 0x3FB70A3D, 0x3FB70A3D] },
    R634LaObs { label: "51EEA0.ECB9.lo", ea: 0x0059ECB9, vals: [0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B] },
    R634LaObs { label: "51EEA0.ECB9.hi", ea: 0x0059ECBD, vals: [0x3F947AE1, 0x3F947AE1, 0x3F947AE1, 0x3F947AE1, 0x3F947AE1, 0x3F947AE1, 0x3F947AE1] },
    R634LaObs { label: "51EEA0.ECC1.lo", ea: 0x0059ECC1, vals: [0x33333333, 0x33333333, 0x33333333, 0x33333333, 0x33333333, 0x33333333, 0x33333333] },
    R634LaObs { label: "51EEA0.ECC1.hi", ea: 0x0059ECC5, vals: [0x3FD33333, 0x3FD33333, 0x3FD33333, 0x3FD33333, 0x3FD33333, 0x3FD33333, 0x3FD33333] },
    R634LaObs { label: "51EEA0.ECC9.lo", ea: 0x0059ECC9, vals: [0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B] },
    R634LaObs { label: "51EEA0.ECC9.hi", ea: 0x0059ECCD, vals: [0x3FD47AE1, 0x3FD47AE1, 0x3FD47AE1, 0x3FD47AE1, 0x3FD47AE1, 0x3FD47AE1, 0x3FD47AE1] },
    R634LaObs { label: "51EEA0.ECD1.lo", ea: 0x0059ECD1, vals: [0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A] },
    R634LaObs { label: "51EEA0.ECD1.hi", ea: 0x0059ECD5, vals: [0x3F999999, 0x3F999999, 0x3F999999, 0x3F999999, 0x3F999999, 0x3F999999, 0x3F999999] },
    R634LaObs { label: "4063D0.gA9D0", ea: 0x0065A9D0, vals: [0x0000043F, 0x0000043F, 0x0000043F, 0x0000043F, 0x0000043F, 0x00000000, 0x0000043F] },
    R634LaObs { label: "4063D0.cf0", ea: 0x007C4CF0, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4063D0.117F.lo", ea: 0x0059117F, vals: [0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B, 0x47AE147B] },
    R634LaObs { label: "4063D0.117F.hi", ea: 0x00591183, vals: [0x3F847AE1, 0x3F847AE1, 0x3F847AE1, 0x3F847AE1, 0x3F847AE1, 0x3F847AE1, 0x3F847AE1] },
    R634LaObs { label: "4063D0.1187.lo", ea: 0x00591187, vals: [0x33333333, 0x33333333, 0x33333333, 0x33333333, 0x33333333, 0x33333333, 0x33333333] },
    R634LaObs { label: "4063D0.1187.hi", ea: 0x0059118B, vals: [0x3FF33333, 0x3FF33333, 0x3FF33333, 0x3FF33333, 0x3FF33333, 0x3FF33333, 0x3FF33333] },
    R634LaObs { label: "4063D0.118F.lo", ea: 0x0059118F, vals: [0x55555555, 0x55555555, 0x55555555, 0x55555555, 0x55555555, 0x55555555, 0x55555555] },
    R634LaObs { label: "4063D0.118F.hi", ea: 0x00591193, vals: [0x3FC55555, 0x3FC55555, 0x3FC55555, 0x3FC55555, 0x3FC55555, 0x3FC55555, 0x3FC55555] },
    R634LaObs { label: "467770.code", ea: 0x00467770, vals: [0x55525153, 0x55525153, 0x55525153, 0x55525153, 0x55525153, 0x55525153, 0x55525153] },
    R634LaObs { label: "46B750.f830", ea: 0x005B0830, vals: [0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000] },
    R634LaObs { label: "46B750.f834", ea: 0x005B0834, vals: [0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x00000000] },
    R634LaObs { label: "46B750.g2B90", ea: 0x005B2B90, vals: [0x000010D6, 0x000010D5, 0xFFFFFFFF, 0x000010D7, 0x000010D4, 0x0000100B, 0x00000000] },
    R634LaObs { label: "46B750.g2B94", ea: 0x005B2B94, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "46B750.g2B98", ea: 0x005B2B98, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000] },
    R634LaObs { label: "46B750.g2B9C", ea: 0x005B2B9C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "46B750.g2BA0", ea: 0x005B2BA0, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000000] },
    R634LaObs { label: "46B750.g2BAC", ea: 0x005B2BAC, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0xFFFFFFFF, 0xFFFFFFFF] },
    R634LaObs { label: "46B750.g87D0", ea: 0x008287D0, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001] },
    R634LaObs { label: "46B750.fn7FEC", ea: 0x009E7FEC, vals: [0x71221260, 0x73471260, 0x73471260, 0x73471260, 0x73471260, 0x73191260, 0x73191260] },
    R634LaObs { label: "46B750.fn800C", ea: 0x009E800C, vals: [0x71221360, 0x73471360, 0x73471360, 0x73471360, 0x73471360, 0x73191360, 0x73191360] },
    R634LaObs { label: "414760.gCA0", ea: 0x007C4CA0, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "414760.wCE00", ea: 0x005CCE00, vals: [0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x0000FFFF, 0x00000000, 0x0000FFFF] },
    R634LaObs { label: "414760.wCE02", ea: 0x005CCE02, vals: [0xFFFF0000, 0xFFFF0000, 0xFFFF0000, 0xFFFF0000, 0xFFFF0000, 0x00000000, 0xFFFF0000] },
    R634LaObs { label: "455C30.f830", ea: 0x005B0830, vals: [0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000] },
    R634LaObs { label: "455C30.f834", ea: 0x005B0834, vals: [0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x00000000] },
    R634LaObs { label: "455C30.fn9FD0", ea: 0x009E7FD0, vals: [0x71221280, 0x73471280, 0x73471280, 0x73471280, 0x73471280, 0x73191280, 0x73191280] },
    R634LaObs { label: "4DE520.f088", ea: 0x007CB088, vals: [0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000] },
    R634LaObs { label: "4DE520.f08C", ea: 0x007CB08C, vals: [0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000] },
    R634LaObs { label: "4DE520.wA98", ea: 0x00853A98, vals: [0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000280, 0x00000F00] },
    R634LaObs { label: "4DE520.wA9C", ea: 0x00853A9C, vals: [0x00000870, 0x00000870, 0x00000870, 0x00000870, 0x00000870, 0x000001E0, 0x00000870] },
    R634LaObs { label: "4DE520.rx1", ea: 0x0081154C, vals: [0x42990000, 0x42990000, 0x42990000, 0x42990000, 0x42990000, 0x00000000, 0x42990000] },
    R634LaObs { label: "4DE520.ry1", ea: 0x00811550, vals: [0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x40900000] },
    R634LaObs { label: "4DE520.rx2", ea: 0x00811554, vals: [0x4403A000, 0x4403A000, 0x4403A000, 0x4403A000, 0x4403A000, 0x00000000, 0x4403A000] },
    R634LaObs { label: "4DE520.ry2", ea: 0x00811558, vals: [0x43C3C000, 0x43C3C000, 0x43C3C000, 0x43C3C000, 0x43C3C000, 0x00000000, 0x43C3C000] },
    R634LaObs { label: "4DE520.fn9FAC", ea: 0x009E7FAC, vals: [0x71221200, 0x73471200, 0x73471200, 0x73471200, 0x73471200, 0x73191200, 0x73191200] },
    R634LaObs { label: "4DE520.CEB.lo", ea: 0x00599CEB, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4DE520.CEB.hi", ea: 0x00599CEF, vals: [0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000] },
    R634LaObs { label: "4DE520.CF3.lo", ea: 0x00599CF3, vals: [0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A] },
    R634LaObs { label: "4DE520.CF3.hi", ea: 0x00599CF7, vals: [0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999, 0x3FB99999] },
    R634LaObs { label: "4DE520.CFB.lo", ea: 0x00599CFB, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4DE520.CFB.hi", ea: 0x00599CFF, vals: [0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000] },
    R634LaObs { label: "4DE520.D03.lo", ea: 0x00599D03, vals: [0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A, 0x9999999A] },
    R634LaObs { label: "4DE520.D03.hi", ea: 0x00599D07, vals: [0x3F599999, 0x3F599999, 0x3F599999, 0x3F599999, 0x3F599999, 0x3F599999, 0x3F599999] },
    R634LaObs { label: "4DE520.D0B.lo", ea: 0x00599D0B, vals: [0x11111111, 0x11111111, 0x11111111, 0x11111111, 0x11111111, 0x11111111, 0x11111111] },
    R634LaObs { label: "4DE520.D0B.hi", ea: 0x00599D0F, vals: [0x3F611111, 0x3F611111, 0x3F611111, 0x3F611111, 0x3F611111, 0x3F611111, 0x3F611111] },
    R634LaObs { label: "4DE520.D13.lo", ea: 0x00599D13, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4DE520.D13.hi", ea: 0x00599D17, vals: [0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000, 0x3FE00000] },
    R634LaObs { label: "412F00.tbl", ea: 0x005ACE74, vals: [0x00591DE2, 0x00591DE2, 0x00591DE2, 0x00591DE2, 0x00591DE2, 0x00591DE2, 0x00591DE2] },
    R634LaObs { label: "412F00.count", ea: 0x00661A60, vals: [0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000000, 0x00000008] },
    R634LaObs { label: "412F00.rows", ea: 0x00661D58, vals: [0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00000000, 0x00661D98] },
    R634LaObs { label: "412F00.bytes", ea: 0x007C4D8D, vals: [0x0080D2CF, 0x0080D2CF, 0x0080D2CF, 0x0080D2CF, 0x0080D2CF, 0x0180D2CF, 0x0080D2CF] },
    R634LaObs { label: "412F00.ce4", ea: 0x007C4CE4, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "412F00.c10", ea: 0x007C3C10, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "412F00.mode", ea: 0x007C4BF4, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "412F00.cdf8", ea: 0x005CCDF8, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "427810.out0", ea: 0x005CED9C, vals: [0x00000004, 0x00000004, 0x00000004, 0x00000003, 0x00000003, 0x00000000, 0x00000004] },
    R634LaObs { label: "427810.meta", ea: 0x005CEF24, vals: [0xC29F7FC3, 0xC29FAE4B, 0xC29FAE4B, 0xC29F120E, 0xC29F0C14, 0x00000000, 0xC29FAE4B] },
    R634LaObs { label: "427810.tbl", ea: 0x005AE5E0, vals: [0x00661DAC, 0x00661DAC, 0x00661DAC, 0x00661DAC, 0x00661DAC, 0x005CEF84, 0x00661DAC] },
    R634LaObs { label: "427810.rec0", ea: 0x005CEE58, vals: [0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00000000, 0x00661D98] },
    R634LaObs { label: "492FF0.g930", ea: 0x00729430, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "492FF0.p939C", ea: 0x0072939C, vals: [0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C8D0, 0x0068C870] },
    R634LaObs { label: "492FF0.o398", ea: 0x00729398, vals: [0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005] },
    R634LaObs { label: "492FF0.nDB30", ea: 0x0068DB30, vals: [0x00000009, 0x00000009, 0x00000009, 0x00000009, 0x00000009, 0x0000002F, 0x00000009] },
    R634LaObs { label: "492FF0.tbl", ea: 0x0068C884, vals: [0x005973C8, 0x005973C8, 0x005973C8, 0x005973C8, 0x005973C8, 0x00598CA6, 0x005973C8] },
    R634LaObs { label: "492FF0.row", ea: 0x0068DB34, vals: [0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000004, 0x00000006, 0x00000004] },
    R634LaObs { label: "492FF0.base", ea: 0x0068C870, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x004A1460, 0x00000000] },
    R634LaObs { label: "4DBC20.f9C67", ea: 0x00599C67, vals: [0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000] },
    R634LaObs { label: "4DBC20.c1A4", ea: 0x0064F1A4, vals: [0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0x00000000, 0x0322702C] },
    R634LaObs { label: "4DBC20.cBAC4", ea: 0x007CBAC4, vals: [0x0081154C, 0x0081154C, 0x0081154C, 0x0081154C, 0x0081154C, 0x00000000, 0x0081154C] },
    R634LaObs { label: "4DBC20.fA570", ea: 0x0081A570, vals: [0x3F533B90, 0x3F533B90, 0x3F533B90, 0x3F533B90, 0x3F533B90, 0x00000000, 0x00000000] },
    R634LaObs { label: "4DBC20.fA574", ea: 0x0081A574, vals: [0xBF10A055, 0xBF10A055, 0xBF10A055, 0xBF10A055, 0xBF10A055, 0x00000000, 0x00000000] },
    R634LaObs { label: "4DBC20.cf4", ea: 0x007C4CF4, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4DBC20.bufcnt", ea: 0x0081156C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4DBC20.mode", ea: 0x0081A5D0, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4DBC20.f398", ea: 0x0087F398, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4DBC20.f364", ea: 0x0087F364, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "542FF0.s9B", ea: 0x005A9D9B, vals: [0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000] },
    R634LaObs { label: "542FF0.s9F", ea: 0x005A9D9F, vals: [0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000] },
    R634LaObs { label: "542FF0.gB5C", ea: 0x00853B5C, vals: [0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6] },
    R634LaObs { label: "542FF0.limMin", ea: 0x008B1C00, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "542FF0.limMax", ea: 0x008B1C04, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "542FF0.half", ea: 0x008B1BFC, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "542FF0.randSpan", ea: 0x008B1C08, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "542FF0.count", ea: 0x008B1C18, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "542FF0.mode", ea: 0x008B1BCC, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "542FF0.last", ea: 0x008B1C28, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4637A0.sys", ea: 0x00682108, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4637A0.flag8", ea: 0x00682110, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4637A0.state88", ea: 0x00682160, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4637A0.g6170", ea: 0x00676170, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4637A0.g6174", ea: 0x00676174, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4637A0.g6178", ea: 0x00676178, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4637A0.g61E0", ea: 0x00681EE0, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4637A0.g21AC", ea: 0x005B21AC, vals: [0x0069F67C, 0x0069F67C, 0x0069F67C, 0x0069F67C, 0x0069F67C, 0x0069F67C, 0x0069F67C] },
    R634LaObs { label: "4637A0.ce0", ea: 0x007C4CE0, vals: [0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001] },
    R634LaObs { label: "55A580.p00", ea: 0x009E7FA0, vals: [0x712913B0, 0x734E1B10, 0x734E1B10, 0x734E1B10, 0x734E1B10, 0x73201120, 0x73201120] },
    R634LaObs { label: "55A580.p01", ea: 0x009E7FA4, vals: [0x71291430, 0x734E1B90, 0x734E1B90, 0x734E1B90, 0x734E1B90, 0x732011A0, 0x732011A0] },
    R634LaObs { label: "55A580.p02", ea: 0x009E7FA8, vals: [0x71221240, 0x73471240, 0x73471240, 0x73471240, 0x73471240, 0x73191240, 0x73191240] },
    R634LaObs { label: "55A580.p03", ea: 0x009E7FAC, vals: [0x71221200, 0x73471200, 0x73471200, 0x73471200, 0x73471200, 0x73191200, 0x73191200] },
    R634LaObs { label: "55A580.p04", ea: 0x009E7FB0, vals: [0x71291340, 0x734E1AA0, 0x734E1AA0, 0x734E1AA0, 0x734E1AA0, 0x732010B0, 0x732010B0] },
    R634LaObs { label: "55A580.p05", ea: 0x009E7FB4, vals: [0x71291D20, 0x734E2490, 0x734E2490, 0x734E2490, 0x734E2490, 0x73201A90, 0x73201A90] },
    R634LaObs { label: "55A580.p06", ea: 0x009E7FB8, vals: [0x71291B50, 0x734E22C0, 0x734E22C0, 0x734E22C0, 0x734E22C0, 0x732018C0, 0x732018C0] },
    R634LaObs { label: "55A580.p07", ea: 0x009E7FBC, vals: [0x71221340, 0x73471340, 0x73471340, 0x73471340, 0x73471340, 0x73191340, 0x73191340] },
    R634LaObs { label: "55A580.p08", ea: 0x009E7FC0, vals: [0x712917A0, 0x734E1F00, 0x734E1F00, 0x734E1F00, 0x734E1F00, 0x73201510, 0x73201510] },
    R634LaObs { label: "55A580.p09", ea: 0x009E7FC4, vals: [0x71221320, 0x73471320, 0x73471320, 0x73471320, 0x73471320, 0x73191320, 0x73191320] },
    R634LaObs { label: "55A580.p10", ea: 0x009E7FC8, vals: [0x712211E0, 0x734711E0, 0x734711E0, 0x734711E0, 0x734711E0, 0x731911E0, 0x731911E0] },
    R634LaObs { label: "55A580.p11", ea: 0x009E7FCC, vals: [0x71291190, 0x734E18F0, 0x734E18F0, 0x734E18F0, 0x734E18F0, 0x73200F00, 0x73200F00] },
    R634LaObs { label: "55A580.p12", ea: 0x009E7FD0, vals: [0x71221280, 0x73471280, 0x73471280, 0x73471280, 0x73471280, 0x73191280, 0x73191280] },
    R634LaObs { label: "55A580.p13", ea: 0x009E7FD4, vals: [0x71291840, 0x734E1FB0, 0x734E1FB0, 0x734E1FB0, 0x734E1FB0, 0x732015B0, 0x732015B0] },
    R634LaObs { label: "55A580.p14", ea: 0x009E7FD8, vals: [0x71291960, 0x734E20D0, 0x734E20D0, 0x734E20D0, 0x734E20D0, 0x732016D0, 0x732016D0] },
    R634LaObs { label: "55A580.p15", ea: 0x009E7FDC, vals: [0x71291CB0, 0x734E2420, 0x734E2420, 0x734E2420, 0x734E2420, 0x73201A20, 0x73201A20] },
    R634LaObs { label: "55A580.p16", ea: 0x009E7FE0, vals: [0x71291740, 0x734E1EA0, 0x734E1EA0, 0x734E1EA0, 0x734E1EA0, 0x732014B0, 0x732014B0] },
    R634LaObs { label: "55A580.p17", ea: 0x009E7FE4, vals: [0x712918F0, 0x734E2060, 0x734E2060, 0x734E2060, 0x734E2060, 0x73201660, 0x73201660] },
    R634LaObs { label: "55A580.p18", ea: 0x009E7FE8, vals: [0x71221380, 0x73471380, 0x73471380, 0x73471380, 0x73471380, 0x73191380, 0x73191380] },
    R634LaObs { label: "55A580.p19", ea: 0x009E7FEC, vals: [0x71221260, 0x73471260, 0x73471260, 0x73471260, 0x73471260, 0x73191260, 0x73191260] },
    R634LaObs { label: "55A580.p20", ea: 0x009E7FF0, vals: [0x712914C0, 0x734E1C20, 0x734E1C20, 0x734E1C20, 0x734E1C20, 0x73201230, 0x73201230] },
    R634LaObs { label: "55A580.p21", ea: 0x009E7FF4, vals: [0x712916E0, 0x734E1E40, 0x734E1E40, 0x734E1E40, 0x734E1E40, 0x73201450, 0x73201450] },
    R634LaObs { label: "55A580.p22", ea: 0x009E7FF8, vals: [0x712919D0, 0x734E2140, 0x734E2140, 0x734E2140, 0x734E2140, 0x73201740, 0x73201740] },
    R634LaObs { label: "55A580.p23", ea: 0x009E7FFC, vals: [0x71291C40, 0x734E23B0, 0x734E23B0, 0x734E23B0, 0x734E23B0, 0x732019B0, 0x732019B0] },
    R634LaObs { label: "55A580.p24", ea: 0x009E8000, vals: [0x71221300, 0x73471300, 0x73471300, 0x73471300, 0x73471300, 0x73191300, 0x73191300] },
    R634LaObs { label: "55A580.p25", ea: 0x009E8004, vals: [0x71291BB0, 0x734E2320, 0x734E2320, 0x734E2320, 0x734E2320, 0x73201920, 0x73201920] },
    R634LaObs { label: "55A580.p26", ea: 0x009E8008, vals: [0x71291A60, 0x734E21D0, 0x734E21D0, 0x734E21D0, 0x734E21D0, 0x732017D0, 0x732017D0] },
    R634LaObs { label: "55A580.p27", ea: 0x009E800C, vals: [0x71221360, 0x73471360, 0x73471360, 0x73471360, 0x73471360, 0x73191360, 0x73191360] },
    R634LaObs { label: "55A580.p28", ea: 0x009E8010, vals: [0x712211D0, 0x734711D0, 0x734711D0, 0x734711D0, 0x734711D0, 0x731911D0, 0x731911D0] },
    R634LaObs { label: "55A580.p29", ea: 0x009E8014, vals: [0x712212E0, 0x734712E0, 0x734712E0, 0x734712E0, 0x734712E0, 0x731912E0, 0x731912E0] },
    R634LaObs { label: "55A580.p30", ea: 0x009E8018, vals: [0x71291670, 0x734E1DD0, 0x734E1DD0, 0x734E1DD0, 0x734E1DD0, 0x732013E0, 0x732013E0] },
    R634LaObs { label: "55A580.p31", ea: 0x009E801C, vals: [0x71291130, 0x734E1890, 0x734E1890, 0x734E1890, 0x734E1890, 0x73200EA0, 0x73200EA0] },
    R634LaObs { label: "55A580.p32", ea: 0x009E8020, vals: [0x712916D0, 0x734E1E30, 0x734E1E30, 0x734E1E30, 0x734E1E30, 0x73201440, 0x73201440] },
    R634LaObs { label: "55A580.mod", ea: 0x005C3D18, vals: [0x71220000, 0x73470000, 0x73470000, 0x73470000, 0x73470000, 0x73190000, 0x73190000] },
    R634LaObs { label: "55A580.ready", ea: 0x005C39B4, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "49CE80.len", ea: 0x005B9256, vals: [0x00060000, 0x00060000, 0x00060000, 0x00060000, 0x00060000, 0x00130000, 0x00060000] },
    R634LaObs { label: "49CE80.a1x8", ea: 0x005B9258, vals: [0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x001B0013, 0x00060006] },
    R634LaObs { label: "544AF0.origin", ea: 0x008C1970, vals: [0x00000110, 0x00000110, 0x00000110, 0x00000110, 0x00000110, 0x00000110, 0x00000110] },
    R634LaObs { label: "544AF0.originY", ea: 0x008C1974, vals: [0x000000C0, 0x000000C0, 0x000000C0, 0x000000C0, 0x000000C0, 0x000000C0, 0x000000C0] },
    R634LaObs { label: "544AF0.w", ea: 0x008C1978, vals: [0x00000060, 0x00000060, 0x00000060, 0x00000060, 0x00000060, 0x00000060, 0x00000060] },
    R634LaObs { label: "544AF0.h", ea: 0x008C197C, vals: [0x00000060, 0x00000060, 0x00000060, 0x00000060, 0x00000060, 0x00000060, 0x00000060] },
    R634LaObs { label: "544AF0.full", ea: 0x008C1984, vals: [0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002] },
    R634LaObs { label: "544AF0.mode80", ea: 0x008C1980, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "544AF0.cur", ea: 0x008C196C, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "544AF0.prev", ea: 0x008C1968, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "544AF0.swap", ea: 0x008C1988, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4B6900.g935C", ea: 0x005B935C, vals: [0x3FA00000, 0x3FA00000, 0x3FA00000, 0x3FA00000, 0x3FA00000, 0x3FA00000, 0x3FA00000] },
    R634LaObs { label: "4B6900.dbg", ea: 0x00825D84, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "4B6900.8962.lo", ea: 0x00598962, vals: [0x16C16C16, 0x16C16C16, 0x16C16C16, 0x16C16C16, 0x16C16C16, 0x16C16C16, 0x16C16C16] },
    R634LaObs { label: "4B6900.8962.hi", ea: 0x00598966, vals: [0x3F66C16C, 0x3F66C16C, 0x3F66C16C, 0x3F66C16C, 0x3F66C16C, 0x3F66C16C, 0x3F66C16C] },
    R634LaObs { label: "425770.flag", ea: 0x007C4BEC, vals: [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000] },
    R634LaObs { label: "425770.code", ea: 0x00425770, vals: [0x89555651, 0x89555651, 0x89555651, 0x89555651, 0x89555651, 0x89555651, 0x89555651] },
];

pub fn r634la_obs(label: &str) -> [u32; 7] {
    for o in R634LA_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// 4B7290 -- car asset selector
// ---------------------------------------------------------------------------

pub fn r634la_4b7290_case(selector: u16) -> Option<u16> {
    if matches!(selector, 1..=6 | 8..=13) {
        Some(selector)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R634La4bCase8 {
    Stop,
    MappedIndex(u32),
    RandomIndex(u32),
}

pub fn r634la_4b7290_case8(d04: u32) -> R634La4bCase8 {
    if d04 == 0 {
        R634La4bCase8::Stop
    } else if d04 >= 5 {
        R634La4bCase8::RandomIndex(d04 - 5)
    } else {
        R634La4bCase8::MappedIndex(d04 - 1)
    }
}

/// The high branch writes 228 = (7C4D04 - 5) + 5, so 228 equals 7C4D04 itself.
pub fn r634la_4b7290_case8_high_out(d04: u32) -> Option<u32> {
    if d04 >= 5 {
        Some(d04)
    } else {
        None
    }
}

pub fn r634la_4b7290_tga_name(selector: u16, stem: &str) -> String {
    if selector == 5 {
        "tr.TGA".to_string()
    } else {
        format!("{stem}00.TGA")
    }
}

pub fn r634la_4b7290_fsh_name() -> &'static str {
    "fedata.fsh"
}

/// case 3: redraw while count > 2 and the freshly drawn index equals the previous one.
pub fn r634la_4b7290_pick_allowed(count: u32, pick: u32, prev: u32) -> bool {
    count <= 2 || pick != prev
}

// ---------------------------------------------------------------------------
// 428290 -- nearest-obstacle top-N
// ---------------------------------------------------------------------------

pub fn r634la_428290_candidate(flag23: u32, score_hi: i32) -> bool {
    flag23 != 0 && score_hi < 0
}

/// Insert `dist` into the ascending top-N slots (limit = slots.len()).
pub fn r634la_428290_insert(dist: i32, slots: &mut [i32]) -> bool {
    let mut at = None;
    for (i, s) in slots.iter().enumerate() {
        if dist < *s {
            at = Some(i);
            break;
        }
    }
    let Some(k) = at else { return false };
    for m in (k + 1..slots.len()).rev() {
        slots[m] = slots[m - 1];
    }
    slots[k] = dist;
    true
}

// ---------------------------------------------------------------------------
// 4C1AE0 -- race state reset defaults
// ---------------------------------------------------------------------------

/// (7C3E20, 7C3DC0) from the 7C3C10 flag.
pub fn r634la_4c1ae0_reset_pair(c10: u32) -> (u32, u32) {
    if c10 != 0 {
        (2, 2)
    } else {
        (0, 0)
    }
}

/// 7C4B60 starts at 1 and is cleared when 7C3E88[0] != 0.
pub fn r634la_4c1ae0_font_gate(e88: u32) -> u32 {
    if e88 != 0 {
        0
    } else {
        1
    }
}

/// 7C3C04, 7C3CA0, 7C3CA4, 7C3C9C, 7C4D04, 7C4D00, 7C4CEC, 7C4D38.
pub fn r634la_4c1ae0_defaults() -> [u32; 8] {
    [6308, 5, 1, 3, 2, 7, 2, 4]
}

/// 7C3CF0, 7C3CFC, 7C3D00, 7C3D08, 7C3D04.
pub fn r634la_4c1ae0_scalar_defaults() -> [u32; 5] {
    [100, 100, 100, 100, 100]
}

/// 7C3C10 gate plus the two probe-driven fields.
pub fn r634la_4c1ae0_probe_fields(c10: u32, probe_41f3c0: bool) -> (u32, u32, u32) {
    let (e20, dc0) = r634la_4c1ae0_reset_pair(c10);
    (e20, dc0, if probe_41f3c0 { 2 } else { 0 })
}

// ---------------------------------------------------------------------------
// 4ED390 -- instance morph blend
// ---------------------------------------------------------------------------

pub fn r634la_4ed390_clamp01(x: f32) -> f32 {
    if x >= 0.0 {
        if x > 1.0 {
            1.0
        } else {
            x
        }
    } else {
        0.0
    }
}

pub fn r634la_4ed390_lerp(from: f32, to: f32, t: f32) -> f32 {
    (1.0 - t) * from + t * to
}

pub fn r634la_4ed390_in_radius(dx: f32, dy: f32, dz: f32, radius: f32) -> bool {
    dx * dx + dy * dy + dz * dz < radius * radius
}

pub fn r634la_4ed390_allowed(index: i32, count: i32) -> bool {
    index >= 0 && index < count
}

// ---------------------------------------------------------------------------
// 5544A0 -- network/session event pump
// ---------------------------------------------------------------------------

pub fn r634la_5544a0_action(kind: u32) -> &'static str {
    match kind {
        1 => "parse_record",
        2 => "parse_buffer",
        3 => "release",
        4 => "clear",
        _ => "none",
    }
}

// ---------------------------------------------------------------------------
// 4FAF20 -- registry server settings
// ---------------------------------------------------------------------------

pub fn r634la_4faf20_subkey(prefix: &str, sep: &str, leaf: &str) -> String {
    format!("{prefix}{sep}{leaf}")
}

/// lpData byte offsets for login/lobby/patch server IP strings.
pub fn r634la_4faf20_offset(which: usize) -> u32 {
    [0u32, 256, 512][which]
}

/// dword index (from lpData) of login/lobby/patch server port.
pub fn r634la_4faf20_port_dword(which: usize) -> u32 {
    192 + which as u32
}

/// byte offset of that port dword.
pub fn r634la_4faf20_port_byte(which: usize) -> u32 {
    (192 + which as u32) * 4
}

// ---------------------------------------------------------------------------
// 51EEA0 -- race HUD frame
// ---------------------------------------------------------------------------

pub fn r634la_51eea0_bar_width(center: i32) -> i32 {
    (-8i64 * (center as i64).abs()) as i32
}

pub fn r634la_51eea0_x_shift(v41: i32, bar: i32) -> i32 {
    ((v41 as i64 * bar as i64) / 640) as i32
}

/// Field order: 855478, 85547C, 855480, 855484, 855488, 85548C,
/// 855498, 855490, 855494, 85549C.
pub fn r634la_51eea0_scale(v41: i32, v42: i32, mode3: bool) -> [i32; 10] {
    let a = v41 as f64;
    let b = v42 as f64;
    let c = |x: f64| x as i32;
    [
        c(a * 0.1),
        c(a * if mode3 { 0.3 } else { 0.2 }),
        c(a * if mode3 { 0.32 } else { 0.22 }),
        c(a * 0.6),
        c(a * 0.75),
        c(a * 0.9),
        c(b * 0.11),
        c(b * 0.185),
        c(b * 0.09),
        c(b * 0.02),
    ]
}

pub fn r634la_51eea0_y(v40: i32, v42: i32) -> i32 {
    (v40 as f64 - v42 as f64 * 0.025) as i32
}

pub fn r634la_51eea0_route(mode: u32, flag_7c4bec: u32) -> u32 {
    match mode {
        0 => 0x0052_0880,
        1 => 0x0052_0B90,
        2 => 0x0051_F800,
        3 => {
            if flag_7c4bec != 0 {
                0x0052_03D0
            } else {
                0x0051_FC50
            }
        }
        4 => 0x0051_F270,
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 4063D0 -- player glyph size / column
// ---------------------------------------------------------------------------

pub fn r634la_4063d0_width(f34: f32, f38: f32, f2084: f32) -> i32 {
    let h = ((f38 as f64) * (f38 as f64) + (f34 as f64) * (f34 as f64)).sqrt();
    let v12 = (h * 0.01) as f32;
    let v13 = (v12 as f64 * 1.2) as f32;
    let w = 2 * ((f2084 as f64) * (v13 as f64) * (1.0 / 6.0)) as i32;
    if w < 20 {
        20
    } else {
        w
    }
}

pub fn r634la_4063d0_offset(width_hi: i32, flag_cf0: i32, trail_bit2: bool) -> i32 {
    let cond = flag_cf0 != (!trail_bit2) as i32;
    if cond {
        -(width_hi) / 2
    } else {
        -(width_hi) / -2
    }
}

pub fn r634la_4063d0_wrap(pos: i32, off: i32, limit: i32) -> i32 {
    (pos + off).rem_euclid(limit)
}

// ---------------------------------------------------------------------------
// 467770 -- 15-call gradient rectangle
// ---------------------------------------------------------------------------

pub const R634LA_467770_CA: u32 = 0xD800_0008;
pub const R634LA_467770_CB: u32 = 0xFF12_0844;
pub const R634LA_467770_CC: u32 = 0xFF00_4BBE;

/// 0 = A, 1 = B, 2 = C per corner of the 15 `537820` calls.
pub const R634LA_467770_CALLS: [[u8; 4]; 15] = [
    [0, 0, 0, 0],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 1, 1, 2],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 2, 1, 1],
    [1, 1, 1, 1],
];

pub fn r634la_467770_color(call: usize, corner: usize) -> u32 {
    match R634LA_467770_CALLS[call][corner] {
        0 => R634LA_467770_CA,
        1 => R634LA_467770_CB,
        _ => R634LA_467770_CC,
    }
}

// ---------------------------------------------------------------------------
// 46B750 -- quad-list state sync
// ---------------------------------------------------------------------------

/// Generic state sync: returns Some(new) when the requested state differs.
pub fn r634la_46b750_sync(
    bits: u16,
    mask: u16,
    cur: u32,
    on: u32,
    off: u32,
    gate: bool,
) -> Option<u32> {
    if !gate {
        return None;
    }
    let target = if bits & mask != 0 { on } else { off };
    if target == cur {
        None
    } else {
        Some(target)
    }
}

/// None means "leave the hosted quad UVs untouched".
pub fn r634la_46b750_uv(bits: u16, custom: [f32; 8]) -> Option<[f32; 8]> {
    if bits & 4 != 0 {
        Some(custom)
    } else if bits & 2 == 0 {
        Some([0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0])
    } else {
        None
    }
}

pub fn r634la_46b750_fade(v12: f32, f830: f32, f834: f32) -> f32 {
    f830 * (1.0 - v12) + f834
}

// ---------------------------------------------------------------------------
// 414760 -- AI event dispatch
// ---------------------------------------------------------------------------

/// 0 = probe branch (4132E0(1)), 1 = 7C4CA0==1 && cmp <= 0x40000000, 2 = else.
pub fn r634la_414760_branch(probe: bool, mode_7c4ca0: u32, cmp: i32) -> u8 {
    if probe {
        0
    } else if mode_7c4ca0 == 1 && cmp <= 0x4000_0000 {
        1
    } else {
        2
    }
}

/// `sub_5474D8(100, 0) % 100 > threshold`.
pub fn r634la_414760_roll(roll: u32, threshold: u32) -> bool {
    roll % 100 > threshold
}

// ---------------------------------------------------------------------------
// 455C30 -- quad batch
// ---------------------------------------------------------------------------

pub fn r634la_455c30_agg(flags: &[u8]) -> (u8, u8) {
    let first = *flags.first().unwrap_or(&0);
    let mut or = first;
    let mut and = first;
    for &f in flags.iter().skip(1) {
        or |= f;
        and &= f;
    }
    (or, and)
}

/// 0 = no-op, 1 = 454E60 per quad, 2 = fade + 9E7FD0.
pub fn r634la_455c30_path(or: u8, and: u8) -> u8 {
    if and != 0 {
        0
    } else if or != 0 {
        1
    } else {
        2
    }
}

pub fn r634la_455c30_fade(v12_bits: u32, f830: f32, f834: f32) -> f32 {
    let sign_clear = v12_bits >> 31 == 0;
    let v10 = if sign_clear && v12_bits <= 0x3F80_0000 {
        1.0 - f32::from_bits(v12_bits)
    } else {
        0.0
    };
    f830 * v10 + f834
}

// ---------------------------------------------------------------------------
// 4DE520 -- grid line mesh
// ---------------------------------------------------------------------------

pub fn r634la_4de520_rect(
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    mx: f32,
    my: f32,
) -> [f32; 4] {
    [x1 + mx, y1 + my, x2 - mx, y2 - my]
}

/// Returns the truncated integer (vertical, horizontal) step.
pub fn r634la_4de520_steps(
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    mx: f32,
    my: f32,
    w: u32,
    h: u32,
) -> (i32, i32) {
    let v14 = x1 + mx;
    let v13 = y1 + my;
    let v6 = x2 - mx;
    let v7 = y2 - my;
    let mut v17 = ((v7 - v13) as f64 * 0.125) as f32;
    let mut v5 = ((v6 - v14) as f64 * 0.1) as f32;
    if w < 640 {
        v17 *= 2.0;
        v5 *= 2.0;
    }
    let v16 = (w as f64 * (v17 as f64 * 0.0015625)) as f32;
    let sx = v16 as i32;
    let v8 = (h as f64 * (v5 as f64 * (1.0 / 480.0))) as f32;
    let sy = v8 as i32;
    (sx, sy)
}

/// Number of quads emitted by both loops; each loop iteration emits 2 vertices and
/// both loops share the 62-vertex cap and increment the step by the truncated value.
pub fn r634la_4de520_quads(
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    mx: f32,
    my: f32,
    w: u32,
    h: u32,
) -> usize {
    let (sx, sy) = r634la_4de520_steps(x1, y1, x2, y2, mx, my, w, h);
    let v14 = x1 + mx;
    let v13 = y1 + my;
    let v6 = x2 - mx;
    let v7 = y2 - my;
    let mut v18 = 0usize;
    let mut i = sx as f64 * 0.5 + v13 as f64;
    loop {
        if i >= v7 as f64 || v18 >= 62 {
            break;
        }
        v18 += 2;
        i += sx as f64;
    }
    let mut j = sy as f64 * 0.5 + v14 as f64;
    loop {
        if j >= v6 as f64 || v18 >= 62 {
            break;
        }
        v18 += 2;
        j += sy as f64;
    }
    v18 / 2
}

// ---------------------------------------------------------------------------
// 412F00 -- roster text rows (mode 3)
// ---------------------------------------------------------------------------

/// 0 = no row build, 1 = 'B_0' prefix, 2 = off_5ACE74 prefix.
pub fn r634la_412f00_prefix(mode: u32, c10: u32, ce4: u32) -> u8 {
    if mode != 3 {
        return 0;
    }
    if matches!(c10, 0 | 3 | 4 | 5) && matches!(ce4, 0 | 5) {
        1
    } else {
        2
    }
}

/// ce4 < 10 selects the first of the two name-suffix layouts.
pub fn r634la_412f00_name_variant(ce4: u32) -> bool {
    ce4 < 10
}

/// 7C4BEC==1 shortcut or 7C4D24 car-index match.
pub fn r634la_412f00_eligible(entry324: u32, flag_7c4bec: u32, car_c24: u32) -> bool {
    (entry324 <= 1 && flag_7c4bec == 1) || entry324 == car_c24
}

pub fn r634la_412f00_flat_index(idx: i32) -> bool {
    idx == 42 || idx == 24
}

pub const R634LA_412F00_OFF_COUNT: u32 = 260;
pub const R634LA_412F00_OFF_CAR: u32 = 324;

// ---------------------------------------------------------------------------
// 427810 -- race ranking update
// ---------------------------------------------------------------------------

pub fn r634la_427810_penalty(sel32: u32, val376: u32, w420: u16) -> u32 {
    let base = if sel32 == 1 { 1000 } else { 2000 };
    base + val376 - if w420 > 5 { 500 } else { 0 }
}

pub fn r634la_427810_state_code(code: u32, changed: bool) -> u32 {
    match code {
        8 => {
            if changed {
                9
            } else {
                8
            }
        }
        10 => {
            if changed {
                11
            } else {
                10
            }
        }
        _ => code,
    }
}

/// Some(d) only when 7C4BEC==1; a1 != 0 raises the cap from 0x3FFF to 49152.
pub fn r634la_427810_budget(flag_7c4bec: u32, a1: u32) -> Option<u32> {
    if flag_7c4bec == 1 {
        Some(if a1 != 0 { 49152 } else { 0x3FFF })
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 492FF0 -- race menu result handler
// ---------------------------------------------------------------------------

pub fn r634la_492ff0_out(code: u32) -> u32 {
    match code {
        10 => 5,
        11 => 4,
        12 => 3,
        13 => 6,
        14 => 2,
        15 => 1,
        17 => 7,
        _ => 0,
    }
}

pub fn r634la_492ff0_slot(w22_hi: i32, w24_hi: i32) -> i32 {
    70 * w22_hi + 70 * w24_hi
}

pub fn r634la_492ff0_word(v12: i32) -> u16 {
    if v12 == -1 {
        100
    } else {
        v12 as u16
    }
}

// ---------------------------------------------------------------------------
// 4DBC20 -- skid quad emit
// ---------------------------------------------------------------------------

pub fn r634la_4dbc20_rotate(x: f32, y: f32, c: f32, s: f32) -> [f32; 2] {
    [x * c - y * s, y * c + x * s]
}

pub fn r634la_4dbc20_skid_quad(
    cx: f32,
    cy: f32,
    side_x: f32,
    side_y: f32,
    len: f32,
    flip: bool,
) -> [f32; 4] {
    let sign = if flip { -1.0 } else { 1.0 };
    [
        cx + sign * len * side_x,
        cy - len * side_y,
        cx - sign * len * side_x,
        cy + len * side_y,
    ]
}

pub const R634LA_4DBC20_COLOR: u32 = 0xFF33_9955;

// ---------------------------------------------------------------------------
// 542FF0 -- trail particle update
// ---------------------------------------------------------------------------

pub fn r634la_542ff0_in_range(
    x: f32,
    y: f32,
    z: f32,
    ymin: f32,
    ymax: f32,
    half: f32,
) -> bool {
    y >= ymin && y <= ymax && x.abs() <= half && z.abs() <= half
}

/// Out-of-range axis snaps to the opposite bound (note the flipped sign).
pub fn r634la_542ff0_wrap_axis(v: f32, half: f32) -> f32 {
    if v > half {
        -half
    } else if v < -half {
        half
    } else {
        v
    }
}

pub fn r634la_542ff0_refresh(now: u32, prev: u32) -> bool {
    now.wrapping_sub(prev) > 1
}

pub fn r634la_542ff0_clamp(v: f32, lo: f32, hi: f32) -> f32 {
    if v > hi {
        hi
    } else if v < lo {
        lo
    } else {
        v
    }
}

// ---------------------------------------------------------------------------
// 4637A0 -- race menu state machine
// ---------------------------------------------------------------------------

/// Unconditional/conditional next state; `probe` is the branch's helper result.
pub fn r634la_4637a0_next(state: u32, probe: bool) -> u32 {
    match state {
        1 => 2,
        2 => {
            if probe {
                4
            } else {
                2
            }
        }
        4 => {
            if probe {
                3
            } else {
                6
            }
        }
        5 => {
            if probe {
                6
            } else {
                5
            }
        }
        6 => 7,
        _ => state,
    }
}

pub fn r634la_4637a0_floor20(v: i32) -> i32 {
    if v < 20 {
        20
    } else {
        v
    }
}

pub fn r634la_4637a0_flag0(flags: u8) -> u8 {
    flags | 8
}

pub const R634LA_4637A0_HUD_COLOR: u32 = 0xFF0B_5BC8;

// ---------------------------------------------------------------------------
// 55A580 -- THRASH driver loader
// ---------------------------------------------------------------------------

pub const R634LA_55A580_PROCS: usize = 33;

pub fn r634la_55a580_magic(v: u32) -> bool {
    v == 860112472 || v == 860112434
}

pub fn r634la_55a580_alt(name: &str) -> String {
    format!("{name}a")
}

/// (return value, 5C39B4 loaded-flag).
pub fn r634la_55a580_finish(
    load_ok: bool,
    about_present: bool,
    magic_ok: bool,
) -> (bool, bool) {
    if !load_ok {
        return (false, false);
    }
    if !about_present {
        return (true, false);
    }
    (true, magic_ok)
}

pub fn r634la_55a580_init_state(setstate_present: bool) -> Option<(u32, u32)> {
    if setstate_present {
        Some((31, 104))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 49CE80 -- gauge row
// ---------------------------------------------------------------------------

pub fn r634la_49ce80_row_y(word: i32) -> i32 {
    (word >> 16) + 8
}

pub fn r634la_49ce80_alpha(disabled: bool, override_alpha: u32) -> u32 {
    let base = if disabled { 102 } else { 255 };
    if override_alpha != 255 && override_alpha < base {
        override_alpha
    } else {
        base
    }
}

pub fn r634la_49ce80_color(alpha: u32, base: u32) -> u32 {
    (alpha << 24) + base
}

pub fn r634la_49ce80_disabled(
    probe_490430: bool,
    probe_4aa050: bool,
    data_nonzero: bool,
    value_bits: u32,
    limit: f32,
) -> bool {
    probe_490430
        || !probe_4aa050
        || !data_nonzero
        || (value_bits & 0x7FFF_FFFF) == 0
        || f32::from_bits(value_bits) > limit
}

pub const R634LA_49CE80_PALETTE: [u32; 5] =
    [0xFFFF_0000, 0xFFFF_8000, 0xFF06_4FC6, 0xFF04_3B97, 0x59FF_FFFF];
pub const R634LA_49CE80_BASE: [u32; 5] =
    [0xFF0000, 0xFF8000, 0x064FC6, 0x043B97, 0xFFFFFF];

// ---------------------------------------------------------------------------
// 544AF0 -- device/swap-chain reconfigure
// ---------------------------------------------------------------------------

pub fn r634la_544af0_rect(w: u32, h: u32) -> [i32; 4] {
    [0, 0, w as i32 - 1, h as i32 - 1]
}

pub fn r634la_544af0_scale(mode80: u32) -> u32 {
    if mode80 != 0 {
        2
    } else {
        1
    }
}

pub fn r634la_544af0_scaled(origin: i32, extent: u32, scale: u32) -> i32 {
    origin + (extent as i32) * (scale as i32)
}

pub fn r634la_544af0_desc_type(full: u32) -> u32 {
    if full != 0 {
        16512
    } else {
        16448
    }
}

pub const R634LA_544AF0_FMT: [u32; 4] = [4103, 32, 4, 844715353];
pub const R634LA_544AF0_SIZE: u32 = 108;

pub fn r634la_544af0_retryable(hr: i32) -> bool {
    hr == -2005532222 || hr == -2005532132
}

pub fn r634la_544af0_early_return(hr: i32) -> bool {
    hr == -2005532085
}

// ---------------------------------------------------------------------------
// 4B6900 -- car object init
// ---------------------------------------------------------------------------

/// 0 = +272 is 4B5330, 1 = +272 is 4B5FE0.
pub fn r634la_4b6900_mode(hi198: i32, word200: u16) -> u8 {
    if matches!(hi198, 1..=3 | 8..=10) || matches!(word200, 11 | 12 | 13) {
        0
    } else {
        1
    }
}

pub fn r634la_4b6900_scale(src: f32, factor: f64) -> f32 {
    (src as f64 * factor) as f32
}

pub fn r634la_4b6900_ptr100(word112: u16, cur100: u32, default_ptr: u32) -> u32 {
    if word112 != 0 {
        if cur100 == 0 {
            default_ptr
        } else {
            cur100
        }
    } else {
        0
    }
}

pub fn r634la_4b6900_debug_force(dbg_825d84: u32, word200: u16) -> Option<u32> {
    if dbg_825d84 != 0 && word200 != 5 {
        Some(1060991140)
    } else {
        None
    }
}

pub fn r634la_4b6900_flags(flags: u8) -> u8 {
    flags | 0x10 | 0x08
}

// ---------------------------------------------------------------------------
// 425770 -- traffic random sound events
// ---------------------------------------------------------------------------

pub fn r634la_425770_group(pos: i32) -> u8 {
    let mut g = 0u8;
    if (125..=135).contains(&pos) {
        g |= 1;
    }
    if (157..=165).contains(&pos) {
        g |= 2;
    }
    if (500..=510).contains(&pos) {
        g |= 4;
    }
    if pos < 36 || (205..=972).contains(&pos) {
        g |= 8;
    }
    if (73..=75).contains(&pos) || (121..=124).contains(&pos) || (146..=148).contains(&pos) {
        g |= 16;
    }
    g
}

pub fn r634la_425770_rare(roll: u32) -> bool {
    roll % 8000 > 7900
}

pub fn r634la_425770_last_rare(roll: u32) -> bool {
    roll % 2000 > 1990
}

pub fn r634la_425770_special_budget(flag_7c4bec: u32, a3: bool) -> Option<u32> {
    if flag_7c4bec == 1 {
        Some(if a3 { 49152 } else { 0x3FFF })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r634la_obs(label)
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    fn d64_obs(label: &str) -> [f64; 7] {
        let lo = obs(&format!("{label}.lo"));
        let hi = obs(&format!("{label}.hi"));
        let mut out = [0.0f64; 7];
        for i in 0..7 {
            out[i] = f64::from_bits(((hi[i] as u64) << 32) | lo[i] as u64);
        }
        out
    }

    #[test]
    fn r634la_table_well_formed() {
        assert_eq!(R634LA_DUMPS.len(), 7);
        assert_eq!(R634LA_FUNCS.len(), 24);
        assert_eq!(R634LA_OBS.len(), 253);
        let mut labels = std::collections::BTreeSet::new();
        for o in &R634LA_OBS {
            assert!(labels.insert(o.label), "duplicate {}", o.label);
        }
        let mut names = std::collections::BTreeSet::new();
        let mut total = 0u32;
        for f in &R634LA_FUNCS {
            assert!(names.insert(f.name), "duplicate {}", f.name);
            assert!(!f.semantic.is_empty() && !f.test.is_empty());
            let prefix = &f.name[4..];
            assert!(
                R634LA_OBS.iter().any(|o| o.label.starts_with(prefix)),
                "no observation for {}",
                f.name
            );
            total += f.size as u32;
        }
        assert_eq!(total, 23274);
        assert_eq!(total - 961, 22313);
    }

    #[test]
    fn r634la_4b7290_asset_path() {
        assert_eq!(obs("4B7290.g4B40"), [10u32; 7]);
        assert_eq!(obs("4B7290.g4B94"), [0; 7]);
        assert_eq!(obs("4B7290.g4CE4"), [0; 7]);
        assert_eq!(obs("4B7290.g4D04"), [2; 7]);
        assert_eq!(obs("4B7290.gB848"), [0; 7]);
        assert_eq!(obs("4B7290.gB84C"), [0; 7]);
        assert_eq!(obs("4B7290.gBFD4"), [0; 7]);
        assert_eq!(obs("4B7290.gB830"), [0; 7]);
        assert_eq!(obs("4B7290.gB9310"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs("4B7290.g1BD0"), [0; 7]);
        assert_eq!(obs("4B7290.strTr")[0].to_le_bytes(), *b"tr.T");
        assert_eq!(obs("4B7290.str00")[0].to_le_bytes(), *b"00.T");
        assert_eq!(obs("4B7290.strFed")[0].to_le_bytes(), *b"feda");
        assert_eq!(r634la_4b7290_tga_name(5, "foo"), "tr.TGA");
        assert_eq!(r634la_4b7290_tga_name(1, "hel"), "hel00.TGA");
        assert_eq!(r634la_4b7290_tga_name(8, ""), "00.TGA");
        assert_eq!(r634la_4b7290_fsh_name(), "fedata.fsh");

        for s in [1u16, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13] {
            assert_eq!(r634la_4b7290_case(s), Some(s));
        }
        for s in [0u16, 7, 14, 0xFFFF] {
            assert_eq!(r634la_4b7290_case(s), None);
        }
        assert_eq!(r634la_4b7290_case8(0), R634La4bCase8::Stop);
        assert_eq!(r634la_4b7290_case8(2), R634La4bCase8::MappedIndex(1));
        assert_eq!(r634la_4b7290_case8(4), R634La4bCase8::MappedIndex(3));
        assert_eq!(r634la_4b7290_case8(5), R634La4bCase8::RandomIndex(0));
        assert_eq!(r634la_4b7290_case8(9), R634La4bCase8::RandomIndex(4));
        assert_eq!(r634la_4b7290_case8_high_out(0), None);
        assert_eq!(r634la_4b7290_case8_high_out(2), None);
        assert_eq!(r634la_4b7290_case8_high_out(5), Some(5));
        assert_eq!(r634la_4b7290_case8_high_out(9), Some(9));
        // 7C4D04=2 takes the 4B71F0(1) branch; the high branch reproduces 228=d04.
        assert!(matches!(
            r634la_4b7290_case8(obs("4B7290.g4D04")[0]),
            R634La4bCase8::MappedIndex(1)
        ));
        assert!(r634la_4b7290_pick_allowed(2, 7, 7));
        assert!(!r634la_4b7290_pick_allowed(3, 7, 7));
        assert!(r634la_4b7290_pick_allowed(3, 7, 8));
        assert!(!r634la_4b7290_pick_allowed(8, 0, 0));
        assert!(r634la_4b7290_pick_allowed(8, 0, 1));
    }

    #[test]
    fn r634la_428290_topn() {
        assert_eq!(obs("428290.cnt"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("428290.out0"), [4, 4, 4, 3, 3, 0, 4]);
        assert_eq!(obs("428290.cnt0"), [0; 7]);
        assert_eq!(obs("428290.meta0"), [0; 7]);
        assert_eq!(obs("428290.tbl")[0], 0x05BA_D740);
        assert_eq!(obs("428290.top0")[0], 0xC29F_7FC3);
        assert_eq!(obs("428290.top0")[5], 0);

        assert!(r634la_428290_candidate(1, -1));
        assert!(!r634la_428290_candidate(0, -1));
        assert!(!r634la_428290_candidate(1, 0));
        assert!(!r634la_428290_candidate(1, 2));
        let mut slots = [100_000i32; 3];
        assert!(r634la_428290_insert(50, &mut slots));
        assert!(r634la_428290_insert(10, &mut slots));
        assert!(r634la_428290_insert(30, &mut slots));
        assert_eq!(slots, [10, 30, 50]);
        assert!(!r634la_428290_insert(200, &mut slots));
        assert_eq!(slots, [10, 30, 50]);
        assert!(r634la_428290_insert(0, &mut slots));
        assert_eq!(slots, [0, 10, 30]);
    }

    #[test]
    fn r634la_4c1ae0_reset() {
        assert_eq!(obs("4C1AE0.c04"), [6308u32; 7]);
        assert_eq!(obs("4C1AE0.ca0"), [5; 7]);
        assert_eq!(obs("4C1AE0.c9c"), [3; 7]);
        assert_eq!(obs("4C1AE0.d04"), [2; 7]);
        assert_eq!(obs("4C1AE0.d00"), [7; 7]);
        assert_eq!(obs("4C1AE0.d10"), [1; 7]);
        assert_eq!(obs("4C1AE0.cec"), [2; 7]);
        assert_eq!(obs("4C1AE0.d38"), [4; 7]);
        assert_eq!(obs("4C1AE0.ce0"), [1; 7]);
        assert_eq!(obs("4C1AE0.d60"), [0x3F7B_9DCF; 7]);
        assert_eq!(obs("4C1AE0.f4"), [0; 7]);
        assert_eq!(obs("4C1AE0.cf0"), [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(obs("4C1AE0.d24"), [0xF00; 7]);
        assert_eq!(obs("4C1AE0.d28"), [0x20; 7]);
        assert_eq!(obs("4C1AE0.ca4"), [1, 1, 1, 1, 1, 2, 2]);
        assert_eq!(obs("4C1AE0.c98"), [2, 2, 2, 2, 2, 1, 1]);
        assert_eq!(obs("4C1AE0.b64")[0], 0x3F80_0000);
        assert_eq!(obs("4C1AE0.c10"), [0; 7]);
        assert_eq!(obs("4C1AE0.e20"), [1; 7]);
        assert_eq!(obs("4C1AE0.dc0"), [4; 7]);

        assert_eq!(r634la_4c1ae0_defaults(), [6308, 5, 1, 3, 2, 7, 2, 4]);
        assert_eq!(r634la_4c1ae0_scalar_defaults(), [100; 5]);
        assert_eq!(r634la_4c1ae0_reset_pair(0), (0, 0));
        assert_eq!(r634la_4c1ae0_reset_pair(1), (2, 2));
        assert_eq!(r634la_4c1ae0_reset_pair(0xFFFF_FFFF), (2, 2));
        assert_eq!(r634la_4c1ae0_probe_fields(0, false), (0, 0, 0));
        assert_eq!(r634la_4c1ae0_probe_fields(1, true), (2, 2, 2));
        assert_eq!(r634la_4c1ae0_font_gate(0), 1);
        assert_eq!(r634la_4c1ae0_font_gate(1), 0);
    }

    #[test]
    fn r634la_4ed390_blend() {
        assert_eq!(obs("4ED390.code"), [0x5557_5153u32; 7]);
        assert_eq!(r634la_4ed390_clamp01(-1.0), 0.0);
        assert_eq!(r634la_4ed390_clamp01(0.0), 0.0);
        assert_eq!(r634la_4ed390_clamp01(0.25), 0.25);
        assert_eq!(r634la_4ed390_clamp01(1.0), 1.0);
        assert_eq!(r634la_4ed390_clamp01(2.0), 1.0);
        assert_eq!(r634la_4ed390_clamp01(f32::NAN), 0.0);
        close(r634la_4ed390_lerp(2.0, 6.0, 0.25), 3.0);
        close(r634la_4ed390_lerp(2.0, 6.0, 0.0), 2.0);
        close(r634la_4ed390_lerp(2.0, 6.0, 1.0), 6.0);
        assert!(!r634la_4ed390_in_radius(3.0, 4.0, 0.0, 5.0));
        assert!(r634la_4ed390_in_radius(3.0, 4.0, 0.0, 5.01));
        assert!(r634la_4ed390_in_radius(0.0, 0.0, 0.0, 0.1));
        assert!(r634la_4ed390_allowed(0, 1));
        assert!(r634la_4ed390_allowed(4, 5));
        assert!(!r634la_4ed390_allowed(5, 5));
        assert!(!r634la_4ed390_allowed(-1, 5));
    }

    #[test]
    fn r634la_5544a0_events() {
        assert_eq!(
            obs("5544A0.ptr"),
            [
                0x052E_E0B0, 0x0295_E0B0, 0x02A0_E0B0, 0x0297_E0B0, 0x0295_E0B0, 0x0295_E0B0,
                0x028D_E0B0
            ]
        );
        assert!(obs("5544A0.ptr").iter().all(|&v| v != 0));
        assert_eq!(obs("5544A0.code"), [0x5652_5153u32; 7]);
        assert_eq!(r634la_5544a0_action(1), "parse_record");
        assert_eq!(r634la_5544a0_action(2), "parse_buffer");
        assert_eq!(r634la_5544a0_action(3), "release");
        assert_eq!(r634la_5544a0_action(4), "clear");
        for k in [0u32, 5, 6, 0xFFFF] {
            assert_eq!(r634la_5544a0_action(k), "none");
        }
    }

    #[test]
    fn r634la_4faf20_registry() {
        assert_eq!(obs("4FAF20.sys")[0].to_le_bytes(), *b"SOFT");
        assert_eq!((obs("4FAF20.sep")[0] & 0xFF) as u8, b'\\');
        assert_eq!(obs("4FAF20.login")[0].to_le_bytes(), *b"Logi");
        assert_eq!(obs("4FAF20.lobby")[0].to_le_bytes(), *b"Lobb");
        assert_eq!(obs("4FAF20.patch")[0].to_le_bytes(), *b"Patc");
        assert_eq!(obs("4FAF20.loginp")[0].to_le_bytes(), *b"Logi");
        let sys = "SOFTWARE\\Electronic Arts\\Network Play System\\System";
        assert_eq!(
            r634la_4faf20_subkey(sys, "\\", "Host"),
            "SOFTWARE\\Electronic Arts\\Network Play System\\System\\Host"
        );
        assert_eq!(r634la_4faf20_subkey("A", "\\", "B"), "A\\B");
        assert_eq!(
            [
                r634la_4faf20_offset(0),
                r634la_4faf20_offset(1),
                r634la_4faf20_offset(2)
            ],
            [0, 256, 512]
        );
        assert_eq!(
            [
                r634la_4faf20_port_dword(0),
                r634la_4faf20_port_dword(1),
                r634la_4faf20_port_dword(2)
            ],
            [192, 193, 194]
        );
        assert_eq!(
            [
                r634la_4faf20_port_byte(0),
                r634la_4faf20_port_byte(1),
                r634la_4faf20_port_byte(2)
            ],
            [768, 772, 776]
        );
    }

    #[test]
    fn r634la_51eea0_hud() {
        assert_eq!(obs("51EEA0.gB24"), [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(obs("51EEA0.gB6C"), [0; 7]);
        assert_eq!(
            obs("51EEA0.gD54"),
            [0x0FE2, 0x0F78, 0x0F7A, 0x11AF, 0x11AF, 0x0918, 0x1650]
        );
        assert_eq!(obs("51EEA0.g41410"), [0; 7]);
        assert_eq!(
            obs("51EEA0.f06C"),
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
            obs("51EEA0.f078"),
            [
                0x4010_0000,
                0x4010_0000,
                0x4010_0000,
                0x4010_0000,
                0x4010_0000,
                0,
                0x4010_0000
            ]
        );
        assert_eq!(obs("51EEA0.mode"), [0; 7]);
        assert_eq!(obs("51EEA0.flag"), [0; 7]);

        let doubles: [(&str, f64); 13] = [
            ("51EEA0.EC71", 0.1),
            ("51EEA0.EC79", 0.2),
            ("51EEA0.EC81", 0.22),
            ("51EEA0.EC89", 0.6),
            ("51EEA0.EC91", 0.75),
            ("51EEA0.EC99", 0.9),
            ("51EEA0.ECA1", 0.11),
            ("51EEA0.ECA9", 0.185),
            ("51EEA0.ECB1", 0.09),
            ("51EEA0.ECB9", 0.02),
            ("51EEA0.ECC1", 0.3),
            ("51EEA0.ECC9", 0.32),
            ("51EEA0.ECD1", 0.025),
        ];
        for (label, value) in doubles {
            let got = d64_obs(label);
            for i in 0..7 {
                assert_eq!(got[i].to_bits(), value.to_bits(), "{label} dump {i}");
            }
        }
        assert_eq!(f32::from_bits(obs("51EEA0.f06C")[0]), 4.5);
        assert_eq!(f32::from_bits(obs("51EEA0.f078")[0]), 2.25);

        assert_eq!(
            r634la_51eea0_scale(100, 50, false),
            [10, 20, 22, 60, 75, 90, 5, 9, 4, 1]
        );
        assert_eq!(
            r634la_51eea0_scale(100, 50, true),
            [10, 30, 32, 60, 75, 90, 5, 9, 4, 1]
        );
        assert_eq!(r634la_51eea0_bar_width(0), 0);
        assert_eq!(r634la_51eea0_bar_width(10), -80);
        assert_eq!(r634la_51eea0_bar_width(-10), -80);
        assert_eq!(r634la_51eea0_x_shift(640, -80), -80);
        assert_eq!(r634la_51eea0_x_shift(320, -80), -40);
        assert_eq!(r634la_51eea0_x_shift(100, 0), 0);
        assert_eq!(r634la_51eea0_y(1000, 400), 990);
        let mode = obs("51EEA0.mode")[0];
        let flag = obs("51EEA0.flag")[0];
        assert_eq!(r634la_51eea0_route(mode, flag), 0x0052_0880);
        assert_eq!(r634la_51eea0_route(1, 0), 0x0052_0B90);
        assert_eq!(r634la_51eea0_route(2, 0), 0x0051_F800);
        assert_eq!(r634la_51eea0_route(3, 0), 0x0051_FC50);
        assert_eq!(r634la_51eea0_route(3, 1), 0x0052_03D0);
        assert_eq!(r634la_51eea0_route(4, 0), 0x0051_F270);
        assert_eq!(r634la_51eea0_route(5, 0), 0);
    }

    #[test]
    fn r634la_4063d0_bounds() {
        assert_eq!(obs("4063D0.gA9D0"), [1087, 1087, 1087, 1087, 1087, 0, 1087]);
        assert_eq!(obs("4063D0.cf0"), [0; 7]);
        let d117f = d64_obs("4063D0.117F");
        let d1187 = d64_obs("4063D0.1187");
        let d118f = d64_obs("4063D0.118F");
        for i in 0..7 {
            assert_eq!(d117f[i].to_bits(), 0.01f64.to_bits());
            assert_eq!(d1187[i].to_bits(), 1.2f64.to_bits());
            assert_eq!(d118f[i].to_bits(), (1.0f64 / 6.0).to_bits(), "dump {i}");
        }
        assert_eq!(r634la_4063d0_width(0.0, 0.0, 0.0), 20);
        assert_eq!(r634la_4063d0_width(0.0, 0.0, 12345.0), 20);
        assert_eq!(r634la_4063d0_width(3.0, 4.0, 10_000.0), 200);
        assert_eq!(r634la_4063d0_width(3.0, 4.0, 1_000_000.0), 20_000);
        assert_eq!(r634la_4063d0_offset(10, 0, false), -5);
        assert_eq!(r634la_4063d0_offset(10, 0, true), 5);
        assert_eq!(r634la_4063d0_offset(-10, 0, false), 5);
        assert_eq!(r634la_4063d0_offset(-10, 0, true), -5);
        assert_eq!(r634la_4063d0_offset(10, 1, false), 5);
        assert_eq!(r634la_4063d0_offset(10, 1, true), -5);
        assert_eq!(r634la_4063d0_wrap(5, -10, 100), 95);
        assert_eq!(r634la_4063d0_wrap(95, 10, 100), 5);
        assert_eq!(r634la_4063d0_wrap(50, 10, 100), 60);
        assert_eq!(r634la_4063d0_wrap(0, -1, 1087), 1086);
        assert_eq!(r634la_4063d0_wrap(5, 1083, 1087), 1);
    }

    #[test]
    fn r634la_467770_gradient() {
        assert_eq!(obs("467770.code"), [0x5552_5153u32; 7]);
        assert_eq!(R634LA_467770_CALLS.len(), 15);
        let mut counts = [0u32; 3];
        for call in &R634LA_467770_CALLS {
            for &k in call {
                counts[k as usize] += 1;
            }
        }
        assert_eq!(counts, [4, 52, 4]);
        assert_eq!((-671_088_632i32) as u32, R634LA_467770_CA);
        assert_eq!((-15_595_452i32) as u32, R634LA_467770_CB);
        assert_eq!((-16_757_826i32) as u32, R634LA_467770_CC);
        assert_eq!(r634la_467770_color(0, 0), 0xD800_0008);
        assert_eq!(r634la_467770_color(0, 3), 0xD800_0008);
        assert_eq!(r634la_467770_color(1, 0), 0xFF12_0844);
        assert_eq!(r634la_467770_color(6, 0), 0xFF00_4BBE);
        assert_eq!(r634la_467770_color(6, 1), 0xFF12_0844);
        assert_eq!(r634la_467770_color(6, 2), 0xFF12_0844);
        assert_eq!(r634la_467770_color(6, 3), 0xFF00_4BBE);
        assert_eq!(r634la_467770_color(13, 0), 0xFF00_4BBE);
        assert_eq!(r634la_467770_color(13, 1), 0xFF00_4BBE);
        assert_eq!(r634la_467770_color(13, 2), 0xFF12_0844);
        assert_eq!(r634la_467770_color(13, 3), 0xFF12_0844);
        assert_eq!(r634la_467770_color(14, 3), 0xFF12_0844);
    }

    #[test]
    fn r634la_46b750_quad() {
        assert_eq!(
            obs("46B750.f830"),
            [
                0x3F4C_CCCD,
                0x3F4C_CCCD,
                0x3E4C_CCCD,
                0x3F4C_CCCD,
                0x3F4C_CCCD,
                0x3F80_0000,
                0x3F80_0000
            ]
        );
        assert_eq!(
            obs("46B750.f834"),
            [0x3E4C_CCCD, 0x3E4C_CCCD, 0, 0x3E4C_CCCD, 0x3E4C_CCCD, 0, 0]
        );
        assert_eq!(obs("46B750.g2B98"), [1, 1, 1, 1, 1, 0, 0]);
        assert_eq!(obs("46B750.g2BA0"), [1, 1, 1, 1, 1, 0, 0]);
        assert_eq!(
            obs("46B750.g2BAC"),
            [1, 1, 1, 1, 1, 0xFFFF_FFFF, 0xFFFF_FFFF]
        );
        assert_eq!(obs("46B750.g87D0"), [1; 7]);
        assert_eq!(obs("46B750.g2B94"), [0; 7]);
        assert_eq!(obs("46B750.g2B9C"), [0; 7]);

        let f830 = obs("46B750.f830");
        let f834 = obs("46B750.f834");
        let g2b98 = obs("46B750.g2B98");
        let g2ba0 = obs("46B750.g2BA0");
        let g2bac = obs("46B750.g2BAC");
        let g87d0 = obs("46B750.g87D0");
        for i in 0..7 {
            let a = f32::from_bits(f830[i]);
            let b = f32::from_bits(f834[i]);
            close(r634la_46b750_fade(0.25, a, b), a * 0.75 + b);
            close(r634la_46b750_fade(0.0, a, b), a + b);
            close(r634la_46b750_fade(1.0, a, b), b);
            let gate = g2ba0[i] != 0;
            assert_eq!(
                r634la_46b750_sync(0x80, 0x80, g2bac[i], 0, 1, gate),
                if gate && g2bac[i] != 0 { Some(0) } else { None }
            );
            assert_eq!(
                r634la_46b750_sync(0, 0x80, g2bac[i], 0, 1, gate),
                if gate && g2bac[i] != 1 { Some(1) } else { None }
            );
            assert_eq!(
                r634la_46b750_sync(0, 8, g2b98[i], 0, g87d0[i], true),
                if g2b98[i] != g87d0[i] {
                    Some(g87d0[i])
                } else {
                    None
                }
            );
        }
        assert_eq!(r634la_46b750_sync(1, 1, 0, 1, 0, true), Some(1));
        assert_eq!(r634la_46b750_sync(1, 1, 1, 1, 0, true), None);
        assert_eq!(r634la_46b750_sync(0, 1, 1, 1, 0, true), Some(0));
        assert_eq!(r634la_46b750_sync(0x40, 0x40, 0, 1, 0, true), Some(1));
        assert_eq!(r634la_46b750_sync(8, 8, 1, 0, 1, true), Some(0));

        let custom = [9.0f32; 8];
        assert_eq!(
            r634la_46b750_uv(0, custom),
            Some([0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0])
        );
        assert_eq!(r634la_46b750_uv(2, custom), None);
        assert_eq!(r634la_46b750_uv(4, custom), Some(custom));
        assert_eq!(r634la_46b750_uv(6, custom), Some(custom));
    }

    #[test]
    fn r634la_414760_route() {
        assert_eq!(obs("414760.gCA0"), [0; 7]);
        assert_eq!(obs("414760.wCE00"), [0x0000_FFFF, 0x0000_FFFF, 0x0000_FFFF, 0x0000_FFFF, 0x0000_FFFF, 0, 0x0000_FFFF]);
        assert_eq!(obs("414760.wCE02"), [0xFFFF_0000, 0xFFFF_0000, 0xFFFF_0000, 0xFFFF_0000, 0xFFFF_0000, 0, 0xFFFF_0000]);
        assert_eq!(r634la_414760_branch(true, 1, 0), 0);
        assert_eq!(r634la_414760_branch(false, 1, 0x4000_0000), 1);
        assert_eq!(r634la_414760_branch(false, 1, 0x4000_0001), 2);
        assert_eq!(r634la_414760_branch(false, 0, 0), 2);
        assert_eq!(r634la_414760_branch(false, 2, 0), 2);
        assert_eq!(r634la_414760_branch(false, 1, -1), 1);
        assert!(r634la_414760_roll(31, 30));
        assert!(!r634la_414760_roll(30, 30));
        assert!(r634la_414760_roll(51, 50));
        assert!(!r634la_414760_roll(50, 50));
        assert!(r634la_414760_roll(61, 60));
        assert!(!r634la_414760_roll(60, 60));
        assert!(!r634la_414760_roll(100, 60));
        assert!(r634la_414760_roll(161, 60));
    }

    #[test]
    fn r634la_455c30_batch() {
        assert_eq!(
            obs("455C30.f830"),
            [
                0x3F4C_CCCD,
                0x3F4C_CCCD,
                0x3E4C_CCCD,
                0x3F4C_CCCD,
                0x3F4C_CCCD,
                0x3F80_0000,
                0x3F80_0000
            ]
        );
        assert_eq!(
            obs("455C30.f834"),
            [0x3E4C_CCCD, 0x3E4C_CCCD, 0, 0x3E4C_CCCD, 0x3E4C_CCCD, 0, 0]
        );
        assert!(obs("455C30.fn9FD0").iter().all(|&v| v != 0));
        assert_eq!(obs("455C30.fn9FD0")[0], 0x7122_1280);

        assert_eq!(r634la_455c30_agg(&[0, 0, 0]), (0, 0));
        assert_eq!(r634la_455c30_agg(&[1, 0, 3]), (3, 0));
        assert_eq!(r634la_455c30_agg(&[3, 1, 3]), (3, 1));
        assert_eq!(r634la_455c30_agg(&[0x80, 0x80]), (0x80, 0x80));
        assert_eq!(r634la_455c30_path(0, 0), 2);
        assert_eq!(r634la_455c30_path(4, 0), 1);
        assert_eq!(r634la_455c30_path(4, 4), 0);
        assert_eq!(r634la_455c30_path(0, 1), 0);
        assert_eq!(r634la_455c30_path(1, 1), 0);

        let f830 = obs("455C30.f830");
        let f834 = obs("455C30.f834");
        for i in 0..7 {
            let a = f32::from_bits(f830[i]);
            let b = f32::from_bits(f834[i]);
            close(r634la_455c30_fade(0x3F00_0000, a, b), a * 0.5 + b);
            close(r634la_455c30_fade(0, a, b), a + b);
            close(r634la_455c30_fade(0x4000_0000, a, b), b);
            close(r634la_455c30_fade(0xBF80_0000, a, b), b);
        }
    }

    #[test]
    fn r634la_4de520_grid() {
        assert_eq!(
            obs("4DE520.wA98"),
            [0xF00, 0xF00, 0xF00, 0xF00, 0xF00, 0x280, 0xF00]
        );
        assert_eq!(
            obs("4DE520.wA9C"),
            [0x870, 0x870, 0x870, 0x870, 0x870, 0x1E0, 0x870]
        );
        assert_eq!(
            obs("4DE520.f088"),
            [0x4090_0000, 0x4090_0000, 0x4090_0000, 0x4090_0000, 0x4090_0000, 0, 0x4090_0000]
        );
        assert_eq!(
            obs("4DE520.f08C"),
            [0x4090_0000, 0x4090_0000, 0x4090_0000, 0x4090_0000, 0x4090_0000, 0, 0x4090_0000]
        );
        assert_eq!(
            obs("4DE520.rx1"),
            [
                0x4299_0000,
                0x4299_0000,
                0x4299_0000,
                0x4299_0000,
                0x4299_0000,
                0,
                0x4299_0000
            ]
        );
        let doubles: [(&str, f64); 6] = [
            ("4DE520.CEB", 0.125),
            ("4DE520.CF3", 0.1),
            ("4DE520.CFB", 2.0),
            ("4DE520.D03", 0.0015625),
            ("4DE520.D0B", 0.0020833333333333333),
            ("4DE520.D13", 0.5),
        ];
        for (label, value) in doubles {
            let got = d64_obs(label);
            for i in 0..7 {
                assert_eq!(got[i].to_bits(), value.to_bits(), "{label} dump {i}");
            }
        }
        let rx1 = obs("4DE520.rx1");
        let ry1 = obs("4DE520.ry1");
        let rx2 = obs("4DE520.rx2");
        let ry2 = obs("4DE520.ry2");
        let w = obs("4DE520.wA98");
        let h = obs("4DE520.wA9C");
        let mx = obs("4DE520.f08C");
        let my = obs("4DE520.f088");
        for i in 0..7 {
            let (x1, y1, x2, y2) = (
                f32::from_bits(rx1[i]),
                f32::from_bits(ry1[i]),
                f32::from_bits(rx2[i]),
                f32::from_bits(ry2[i]),
            );
            let (sx, sy) = r634la_4de520_steps(
                x1,
                y1,
                x2,
                y2,
                f32::from_bits(mx[i]),
                f32::from_bits(my[i]),
                w[i],
                h[i],
            );
            let quads = r634la_4de520_quads(
                x1,
                y1,
                x2,
                y2,
                f32::from_bits(mx[i]),
                f32::from_bits(my[i]),
                w[i],
                h[i],
            );
            if i < 5 || i == 6 {
                let rect = r634la_4de520_rect(
                    x1,
                    y1,
                    x2,
                    y2,
                    f32::from_bits(mx[i]),
                    f32::from_bits(my[i]),
                );
                assert_eq!(rect, [81.0, 9.0, 522.0, 387.0]);
                assert_eq!((sx, sy), (283, 198));
                assert_eq!(quads, 3);
            } else {
                assert_eq!((x1, y1, x2, y2), (0.0, 0.0, 0.0, 0.0));
                assert_eq!((sx, sy), (0, 0));
                assert_eq!(quads, 0);
            }
        }
        assert_eq!(f32::from_bits(rx1[0]), 76.5);
        assert_eq!(f32::from_bits(ry1[0]), 4.5);
        assert_eq!(f32::from_bits(rx2[0]), 526.5);
        assert_eq!(f32::from_bits(ry2[0]), 391.5);
    }

    #[test]
    fn r634la_412f00_roster() {
        assert_eq!(obs("412F00.tbl"), [0x0059_1DE2u32; 7]);
        assert_eq!(obs("412F00.count"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("412F00.rows"), [0x0066_1D98, 0x0066_1D98, 0x0066_1D98, 0x0066_1D98, 0x0066_1D98, 0, 0x0066_1D98]);
        assert_eq!(obs("412F00.ce4"), [0; 7]);
        assert_eq!(obs("412F00.c10"), [0; 7]);
        assert_eq!(obs("412F00.mode"), [0; 7]);
        assert_eq!(obs("412F00.cdf8"), [0; 7]);
        assert_eq!(obs("412F00.bytes")[0], 0x0080_D2CF);
        assert_eq!(obs("412F00.bytes")[5], 0x0180_D2CF);
        assert_eq!(R634LA_412F00_OFF_COUNT, 260);
        assert_eq!(R634LA_412F00_OFF_CAR, 324);

        assert_eq!(r634la_412f00_prefix(0, 0, 0), 0);
        assert_eq!(r634la_412f00_prefix(3, 0, 0), 1);
        assert_eq!(r634la_412f00_prefix(3, 3, 5), 1);
        assert_eq!(r634la_412f00_prefix(3, 4, 0), 1);
        assert_eq!(r634la_412f00_prefix(3, 5, 5), 1);
        assert_eq!(r634la_412f00_prefix(3, 1, 0), 2);
        assert_eq!(r634la_412f00_prefix(3, 0, 6), 2);
        assert_eq!(r634la_412f00_prefix(2, 0, 0), 0);
        assert!(r634la_412f00_name_variant(0));
        assert!(r634la_412f00_name_variant(9));
        assert!(!r634la_412f00_name_variant(10));
        assert!(r634la_412f00_eligible(1, 1, 9));
        assert!(!r634la_412f00_eligible(2, 1, 9));
        assert!(r634la_412f00_eligible(7, 0, 7));
        assert!(!r634la_412f00_eligible(7, 0, 8));
        assert!(r634la_412f00_flat_index(42));
        assert!(r634la_412f00_flat_index(24));
        assert!(!r634la_412f00_flat_index(43));
    }

    #[test]
    fn r634la_427810_rank() {
        assert_eq!(obs("427810.out0"), [4, 4, 4, 3, 3, 0, 4]);
        assert_eq!(
            obs("427810.meta"),
            [0xC29F_7FC3, 0xC29F_AE4B, 0xC29F_AE4B, 0xC29F_120E, 0xC29F_0C14, 0, 0xC29F_AE4B]
        );
        assert_eq!(obs("427810.tbl"), [0x0066_1DAC, 0x0066_1DAC, 0x0066_1DAC, 0x0066_1DAC, 0x0066_1DAC, 0x005C_EF84, 0x0066_1DAC]);
        assert_eq!(obs("427810.rec0"), [0x0066_1D98, 0x0066_1D98, 0x0066_1D98, 0x0066_1D98, 0x0066_1D98, 0, 0x0066_1D98]);

        assert_eq!(r634la_427810_penalty(1, 100, 1), 1100);
        assert_eq!(r634la_427810_penalty(0, 100, 6), 1600);
        assert_eq!(r634la_427810_penalty(1, 100, 6), 600);
        assert_eq!(r634la_427810_penalty(2, 0, 5), 2000);
        assert_eq!(r634la_427810_penalty(2, 0, 6), 1500);
        assert_eq!(r634la_427810_state_code(8, false), 8);
        assert_eq!(r634la_427810_state_code(8, true), 9);
        assert_eq!(r634la_427810_state_code(10, false), 10);
        assert_eq!(r634la_427810_state_code(10, true), 11);
        assert_eq!(r634la_427810_state_code(7, true), 7);
        assert_eq!(r634la_427810_state_code(11, true), 11);
        assert_eq!(r634la_427810_budget(0, 0), None);
        assert_eq!(r634la_427810_budget(1, 0), Some(0x3FFF));
        assert_eq!(r634la_427810_budget(1, 1), Some(49152));
        assert_eq!(r634la_427810_budget(2, 1), None);
    }

    #[test]
    fn r634la_492ff0_result() {
        assert_eq!(obs("492FF0.g930"), [0; 7]);
        assert_eq!(obs("492FF0.p939C"), [0x0068_C870, 0x0068_C870, 0x0068_C870, 0x0068_C870, 0x0068_C870, 0x0068_C8D0, 0x0068_C870]);
        assert_eq!(obs("492FF0.o398"), [5; 7]);
        assert_eq!(obs("492FF0.nDB30"), [9, 9, 9, 9, 9, 0x2F, 9]);
        assert_eq!(obs("492FF0.row"), [4, 4, 4, 4, 4, 6, 4]);
        assert_eq!(obs("492FF0.tbl"), [0x0059_73C8, 0x0059_73C8, 0x0059_73C8, 0x0059_73C8, 0x0059_73C8, 0x0059_8CA6, 0x0059_73C8]);
        assert_eq!(obs("492FF0.base")[0], 0);

        let want = [(10u32, 5u32), (11, 4), (12, 3), (13, 6), (14, 2), (15, 1), (17, 7)];
        for (code, code_result) in want {
            assert_eq!(r634la_492ff0_out(code), code_result);
        }
        for code in [0u32, 1, 2, 3, 4, 5, 6, 7, 9, 16, 18, 0xFFFF] {
            assert_eq!(r634la_492ff0_out(code), 0, "code {code}");
        }
        assert_eq!(r634la_492ff0_slot(1, 2), 210);
        assert_eq!(r634la_492ff0_slot(0, 0), 0);
        assert_eq!(r634la_492ff0_slot(70, 1), 4970);
        assert_eq!(r634la_492ff0_word(-1), 100);
        assert_eq!(r634la_492ff0_word(77), 77);
        assert_eq!(r634la_492ff0_word(-2), 0xFFFE);
    }

    #[test]
    fn r634la_4dbc20_quad() {
        assert_eq!(obs("4DBC20.f9C67"), [0x4120_0000; 7]);
        assert_eq!(obs("4DBC20.cf4"), [0; 7]);
        assert_eq!(obs("4DBC20.bufcnt"), [0; 7]);
        assert_eq!(obs("4DBC20.mode"), [0; 7]);
        assert_eq!(obs("4DBC20.f398"), [0; 7]);
        assert_eq!(obs("4DBC20.f364"), [0; 7]);
        assert_eq!(obs("4DBC20.cBAC4")[0], 0x0081_154C);
        assert_eq!(obs("4DBC20.fA570")[0], 0x3F53_3B90);
        assert_eq!(obs("4DBC20.fA574")[0], 0xBF10_A055);
        assert_eq!(obs("4DBC20.fA570")[5], 0);
        assert_eq!(obs("4DBC20.fA574")[6], 0);
        assert_eq!(f32::from_bits(obs("4DBC20.f9C67")[0]), 10.0);
        assert_eq!(R634LA_4DBC20_COLOR, 0xFF33_9955);
        assert_eq!((-13_395_627i32) as u32, R634LA_4DBC20_COLOR);

        let s = f32::from_bits(obs("4DBC20.fA570")[0]);
        let c = f32::from_bits(obs("4DBC20.fA574")[0]);
        let r = r634la_4dbc20_rotate(1.0, 0.0, c, s);
        assert_eq!(r, [c, s]);
        let r = r634la_4dbc20_rotate(0.0, 1.0, c, s);
        assert_eq!(r, [-s, c]);
        assert_eq!(r634la_4dbc20_rotate(0.0, 0.0, c, s), [0.0, 0.0]);

        let q = r634la_4dbc20_skid_quad(100.0, 200.0, 0.6, 0.8, 10.0, false);
        for (got, want) in q.iter().zip([106.0f32, 192.0, 94.0, 208.0]) {
            close(*got, want);
        }
        let q = r634la_4dbc20_skid_quad(100.0, 200.0, 0.6, 0.8, 10.0, true);
        for (got, want) in q.iter().zip([94.0f32, 192.0, 106.0, 208.0]) {
            close(*got, want);
        }
    }

    #[test]
    fn r634la_542ff0_particles() {
        assert_eq!(obs("542FF0.s9B"), [0x3780_0000; 7]);
        assert_eq!(obs("542FF0.s9F"), [0x4000_0000; 7]);
        assert_eq!(
            obs("542FF0.gB5C"),
            [0x022F, 0x01D2, 0x01D4, 0x029D, 0x02A2, 0, 0x01D6]
        );
        for label in [
            "542FF0.limMin",
            "542FF0.limMax",
            "542FF0.half",
            "542FF0.randSpan",
            "542FF0.count",
            "542FF0.mode",
            "542FF0.last",
        ] {
            assert_eq!(obs(label), [0; 7], "{label}");
        }
        close(f32::from_bits(obs("542FF0.s9B")[0]), 1.5258789e-5);
        assert_eq!(f32::from_bits(obs("542FF0.s9F")[0]), 2.0);

        assert!(r634la_542ff0_in_range(4.0, 2.0, 1.0, 1.0, 9.0, 5.0));
        assert!(r634la_542ff0_in_range(5.0, 1.0, -5.0, 1.0, 9.0, 5.0));
        assert!(!r634la_542ff0_in_range(6.0, 2.0, 1.0, 1.0, 9.0, 5.0));
        assert!(!r634la_542ff0_in_range(4.0, 0.0, 1.0, 1.0, 9.0, 5.0));
        assert!(!r634la_542ff0_in_range(4.0, 2.0, -6.0, 1.0, 9.0, 5.0));
        assert!(r634la_542ff0_in_range(0.0, 0.0, 0.0, 0.0, 0.0, 0.0));

        assert_eq!(r634la_542ff0_wrap_axis(6.0, 5.0), -5.0);
        assert_eq!(r634la_542ff0_wrap_axis(-6.0, 5.0), 5.0);
        assert_eq!(r634la_542ff0_wrap_axis(5.0, 5.0), 5.0);
        assert_eq!(r634la_542ff0_wrap_axis(-5.0, 5.0), -5.0);
        assert_eq!(r634la_542ff0_wrap_axis(3.0, 5.0), 3.0);
        assert_eq!(r634la_542ff0_clamp(10.0, 1.0, 9.0), 9.0);
        assert_eq!(r634la_542ff0_clamp(0.0, 1.0, 9.0), 1.0);
        assert_eq!(r634la_542ff0_clamp(5.0, 1.0, 9.0), 5.0);
        assert!(r634la_542ff0_refresh(10, 8));
        assert!(!r634la_542ff0_refresh(10, 9));
        assert!(!r634la_542ff0_refresh(10, 10));
        assert!(!r634la_542ff0_refresh(0, u32::MAX));
    }

    #[test]
    fn r634la_4637a0_flow() {
        for label in [
            "4637A0.sys",
            "4637A0.flag8",
            "4637A0.state88",
            "4637A0.g6170",
            "4637A0.g6174",
            "4637A0.g6178",
            "4637A0.g61E0",
        ] {
            assert_eq!(obs(label), [0; 7], "{label}");
        }
        assert_eq!(obs("4637A0.g21AC"), [0x0069_F67C; 7]);
        assert_eq!(obs("4637A0.ce0"), [1; 7]);
        assert_eq!(R634LA_4637A0_HUD_COLOR, (-16_032_824i32) as u32);
        assert_eq!(R634LA_4637A0_HUD_COLOR, 0xFF0B_5BC8);

        assert_eq!(r634la_4637a0_next(0, false), 0);
        assert_eq!(r634la_4637a0_next(1, false), 2);
        assert_eq!(r634la_4637a0_next(2, false), 2);
        assert_eq!(r634la_4637a0_next(2, true), 4);
        assert_eq!(r634la_4637a0_next(4, false), 6);
        assert_eq!(r634la_4637a0_next(4, true), 3);
        assert_eq!(r634la_4637a0_next(5, false), 5);
        assert_eq!(r634la_4637a0_next(5, true), 6);
        assert_eq!(r634la_4637a0_next(6, false), 7);
        assert_eq!(r634la_4637a0_next(7, false), 7);
        assert_eq!(r634la_4637a0_next(3, true), 3);
        assert_eq!(r634la_4637a0_next(99, true), 99);
        assert_eq!(r634la_4637a0_floor20(0), 20);
        assert_eq!(r634la_4637a0_floor20(19), 20);
        assert_eq!(r634la_4637a0_floor20(20), 20);
        assert_eq!(r634la_4637a0_floor20(21), 21);
        assert_eq!(r634la_4637a0_floor20(-5), 20);
        assert_eq!(r634la_4637a0_flag0(0), 8);
        assert_eq!(r634la_4637a0_flag0(0xF7), 0xFF);
        assert_eq!(r634la_4637a0_flag0(8), 8);
    }

    #[test]
    fn r634la_55a580_loader() {
        assert_eq!(R634LA_55A580_PROCS, 33);
        for i in 0..R634LA_55A580_PROCS {
            let v = obs(&format!("55A580.p{i:02}"));
            assert!(v.iter().all(|&x| x != 0), "slot {i}");
        }
        assert_eq!(obs("55A580.p00")[0], 0x7129_13B0);
        assert_eq!(obs("55A580.p00")[1], 0x734E_1B10);
        assert_eq!(obs("55A580.p32")[0], 0x7129_16D0);
        assert_eq!(obs("55A580.p32")[1], 0x734E_1E30);
        assert_eq!(obs("55A580.p32")[5], 0x7320_1440);
        assert!(obs("55A580.mod").iter().all(|&v| v != 0));
        assert_eq!(
            obs("55A580.mod"),
            [
                0x7122_0000, 0x7347_0000, 0x7347_0000, 0x7347_0000, 0x7347_0000, 0x7319_0000,
                0x7319_0000
            ]
        );
        assert_eq!(obs("55A580.ready"), [0; 7]);

        assert_eq!(860112472u32, 0x3344_4658);
        assert_eq!(860112434u32, 0x3344_4632);
        assert!(r634la_55a580_magic(860112472));
        assert!(r634la_55a580_magic(860112434));
        for v in [0u32, 1, 0x3344_4659, 0x3344_4631, 0xFFFF_FFFF] {
            assert!(!r634la_55a580_magic(v), "{v:#x}");
        }
        assert_eq!(r634la_55a580_alt("foo.dll"), "foo.dlla");
        assert_eq!(
            r634la_55a580_finish(true, true, true),
            (true, true)
        );
        assert_eq!(
            r634la_55a580_finish(true, true, false),
            (true, false)
        );
        assert_eq!(
            r634la_55a580_finish(true, false, true),
            (true, false)
        );
        assert_eq!(
            r634la_55a580_finish(false, true, true),
            (false, false)
        );
        assert_eq!(r634la_55a580_init_state(true), Some((31, 104)));
        assert_eq!(r634la_55a580_init_state(false), None);
    }

    #[test]
    fn r634la_49ce80_gauge() {
        assert_eq!(obs("49CE80.len"), [0x0006_0000, 0x0006_0000, 0x0006_0000, 0x0006_0000, 0x0006_0000, 0x0013_0000, 0x0006_0000]);
        assert_eq!(obs("49CE80.a1x8")[0], 0x0006_0006);
        assert_eq!(obs("49CE80.a1x8")[5], 0x001B_0013);
        let lens = obs("49CE80.len");
        let mut rows = [0i32; 7];
        for i in 0..7 {
            rows[i] = r634la_49ce80_row_y(lens[i] as i32);
        }
        assert_eq!(rows, [14, 14, 14, 14, 14, 27, 14]);
        assert_eq!(r634la_49ce80_row_y(0), 8);

        assert_eq!(r634la_49ce80_alpha(false, 255), 255);
        assert_eq!(r634la_49ce80_alpha(true, 255), 102);
        assert_eq!(r634la_49ce80_alpha(false, 200), 200);
        assert_eq!(r634la_49ce80_alpha(false, 50), 50);
        assert_eq!(r634la_49ce80_alpha(true, 200), 102);
        assert_eq!(r634la_49ce80_alpha(true, 50), 50);
        assert_eq!(r634la_49ce80_color(255, 0xFFFFFF), 0xFFFF_FFFF);
        assert_eq!(r634la_49ce80_color(102, 0xFFFFFF), 0x66FF_FFFF);
        assert_eq!(r634la_49ce80_color(102, 0xFF0000), 0x66FF_0000);
        assert_eq!(r634la_49ce80_color(102, 0x064FC6), 0x6606_4FC6);
        assert_eq!(r634la_49ce80_color(102, 0x043B97), 0x6604_3B97);
        assert_eq!(r634la_49ce80_color(102, 0xFF8000), 0x66FF_8000);

        assert_eq!(R634LA_49CE80_PALETTE[0], (-65536i32) as u32);
        assert_eq!(R634LA_49CE80_PALETTE[1], (-32768i32) as u32);
        assert_eq!(R634LA_49CE80_PALETTE[2], (-16_363_578i32) as u32);
        assert_eq!(R634LA_49CE80_PALETTE[3], (-16_499_817i32) as u32);
        assert_eq!(R634LA_49CE80_PALETTE[4], 1_509_949_439u32);
        for i in 0..5 {
            assert_eq!(
                r634la_49ce80_color(102, R634LA_49CE80_BASE[i]),
                (102u32 << 24) + R634LA_49CE80_BASE[i]
            );
        }

        assert!(r634la_49ce80_disabled(true, true, true, 0x3F80_0000, 1.0));
        assert!(r634la_49ce80_disabled(false, false, true, 0x3F80_0000, 1.0));
        assert!(r634la_49ce80_disabled(false, true, false, 0x3F80_0000, 1.0));
        assert!(r634la_49ce80_disabled(false, true, true, 0, 1.0));
        assert!(r634la_49ce80_disabled(false, true, true, 0x8000_0000, 1.0));
        assert!(r634la_49ce80_disabled(false, true, true, 0x4020_0000, 1.0));
        assert!(!r634la_49ce80_disabled(false, true, true, 0x3F80_0000, 1.0));
        assert!(!r634la_49ce80_disabled(false, true, true, 0x3F00_0000, 1.0));
        assert!(r634la_49ce80_disabled(false, true, true, 0x3F00_0000, 0.25));
    }

    #[test]
    fn r634la_544af0_swapchain() {
        assert_eq!(obs("544AF0.origin"), [272u32; 7]);
        assert_eq!(obs("544AF0.originY"), [192; 7]);
        assert_eq!(obs("544AF0.w"), [96; 7]);
        assert_eq!(obs("544AF0.h"), [96; 7]);
        assert_eq!(obs("544AF0.full"), [2; 7]);
        assert_eq!(obs("544AF0.mode80"), [0; 7]);
        assert_eq!(obs("544AF0.cur"), [0; 7]);
        assert_eq!(obs("544AF0.prev"), [0; 7]);
        assert_eq!(obs("544AF0.swap"), [0; 7]);
        assert_eq!(R634LA_544AF0_SIZE, 108);
        assert_eq!(R634LA_544AF0_FMT, [4103, 32, 4, 844_715_353]);
        assert_eq!(844_715_353u32, 0x3259_5559);

        assert_eq!(r634la_544af0_rect(96, 96), [0, 0, 95, 95]);
        assert_eq!(r634la_544af0_scale(0), 1);
        assert_eq!(r634la_544af0_scale(1), 2);
        assert_eq!(r634la_544af0_scaled(272, 96, 1), 368);
        assert_eq!(r634la_544af0_scaled(192, 96, 1), 288);
        assert_eq!(r634la_544af0_scaled(272, 96, 2), 464);
        let w = obs("544AF0.w");
        let h = obs("544AF0.h");
        let origin = obs("544AF0.origin");
        let origin_y = obs("544AF0.originY");
        let full = obs("544AF0.full");
        for i in 0..7 {
            let scale = r634la_544af0_scale(obs("544AF0.mode80")[i]);
            let rect = r634la_544af0_rect(w[i], h[i]);
            assert_eq!(rect, [0, 0, w[i] as i32 - 1, h[i] as i32 - 1]);
            assert_eq!(
                r634la_544af0_scaled(origin[i] as i32, w[i], scale),
                origin[i] as i32 + w[i] as i32
            );
            assert_eq!(
                r634la_544af0_scaled(origin_y[i] as i32, h[i], scale),
                origin_y[i] as i32 + h[i] as i32
            );
            assert_eq!(r634la_544af0_desc_type(full[i]), 16512);
        }
        assert_eq!(r634la_544af0_desc_type(0), 16448);

        assert_eq!((-2_005_532_222i32) as u32, 0x8876_01C2);
        assert_eq!((-2_005_532_132i32) as u32, 0x8876_021C);
        assert_eq!((-2_005_532_085i32) as u32, 0x8876_024B);
        assert!(r634la_544af0_retryable(-2_005_532_222));
        assert!(r634la_544af0_retryable(-2_005_532_132));
        assert!(!r634la_544af0_retryable(-2_005_532_085));
        assert!(!r634la_544af0_retryable(0));
        assert!(r634la_544af0_early_return(-2_005_532_085));
        assert!(!r634la_544af0_early_return(-2_005_532_222));
        assert!(!r634la_544af0_early_return(0));
    }

    #[test]
    fn r634la_4b6900_init() {
        assert_eq!(obs("4B6900.g935C"), [0x3FA0_0000u32; 7]);
        assert_eq!(obs("4B6900.dbg"), [0; 7]);
        assert_eq!(obs("4B6900.8962.lo"), [0x16C1_6C16u32; 7]);
        assert_eq!(obs("4B6900.8962.hi"), [0x3F66_C16Cu32; 7]);
        assert_eq!(f32::from_bits(obs("4B6900.g935C")[0]), 1.25);
        let factor = d64_obs("4B6900.8962");
        for i in 0..7 {
            assert_eq!(factor[i].to_bits(), 0x3F66_C16C_16C1_6C16);
            close(r634la_4b6900_scale(360.0, factor[i]), 1.0);
            close(r634la_4b6900_scale(180.0, factor[i]), 0.5);
            close(r634la_4b6900_scale(0.0, factor[i]), 0.0);
        }

        for hi in [1, 2, 3, 8, 9, 10] {
            assert_eq!(r634la_4b6900_mode(hi, 0), 0, "hi {hi}");
            assert_eq!(r634la_4b6900_mode(hi, 4), 0, "hi {hi}");
        }
        for hi in [-1, 0, 4, 5, 6, 7, 11, 99] {
            assert_eq!(r634la_4b6900_mode(hi, 0), 1, "hi {hi}");
            assert_eq!(r634la_4b6900_mode(hi, 200), 1, "hi {hi}");
        }
        for w in [11u16, 12, 13] {
            assert_eq!(r634la_4b6900_mode(4, w), 0, "word {w}");
        }
        for w in [0u16, 5, 10, 14, 99] {
            assert_eq!(r634la_4b6900_mode(4, w), 1, "word {w}");
        }
        assert_eq!(r634la_4b6900_ptr100(0, 0, 0x5B93_5C), 0);
        assert_eq!(r634la_4b6900_ptr100(1, 0, 0x5B93_5C), 0x5B93_5C);
        assert_eq!(r634la_4b6900_ptr100(1, 7, 0x5B93_5C), 7);
        assert_eq!(r634la_4b6900_debug_force(0, 5), None);
        assert_eq!(r634la_4b6900_debug_force(0, 6), None);
        assert_eq!(r634la_4b6900_debug_force(1, 5), None);
        assert_eq!(r634la_4b6900_debug_force(1, 6), Some(1_060_991_140));
        assert_eq!(r634la_4b6900_debug_force(1, 0), Some(0x3F3D_70A4));
        assert_eq!(r634la_4b6900_flags(0), 0x18);
        assert_eq!(r634la_4b6900_flags(0x80), 0x98);
    }

    #[test]
    fn r634la_425770_events() {
        assert_eq!(obs("425770.flag"), [0; 7]);
        assert_eq!(obs("425770.code"), [0x8955_5651u32; 7]);

        assert_eq!(r634la_425770_group(35), 8);
        assert_eq!(r634la_425770_group(36), 0);
        assert_eq!(r634la_425770_group(72), 0);
        assert_eq!(r634la_425770_group(73), 16);
        assert_eq!(r634la_425770_group(75), 16);
        assert_eq!(r634la_425770_group(76), 0);
        assert_eq!(r634la_425770_group(120), 0);
        assert_eq!(r634la_425770_group(121), 16);
        assert_eq!(r634la_425770_group(124), 16);
        assert_eq!(r634la_425770_group(125), 1);
        assert_eq!(r634la_425770_group(135), 1);
        assert_eq!(r634la_425770_group(136), 0);
        assert_eq!(r634la_425770_group(145), 0);
        assert_eq!(r634la_425770_group(146), 16);
        assert_eq!(r634la_425770_group(148), 16);
        assert_eq!(r634la_425770_group(149), 0);
        assert_eq!(r634la_425770_group(156), 0);
        assert_eq!(r634la_425770_group(157), 2);
        assert_eq!(r634la_425770_group(165), 2);
        assert_eq!(r634la_425770_group(166), 0);
        assert_eq!(r634la_425770_group(204), 0);
        assert_eq!(r634la_425770_group(205), 8);
        assert_eq!(r634la_425770_group(499), 8);
        // 500..=510 is a subset of 205..=972: both independent spawn blocks fire.
        assert_eq!(r634la_425770_group(500), 12);
        assert_eq!(r634la_425770_group(510), 12);
        assert_eq!(r634la_425770_group(511), 8);
        assert_eq!(r634la_425770_group(972), 8);
        assert_eq!(r634la_425770_group(973), 0);

        assert!(!r634la_425770_rare(7900));
        assert!(r634la_425770_rare(7901));
        assert!(!r634la_425770_rare(8000));
        assert!(!r634la_425770_rare(15_900));
        assert!(r634la_425770_rare(15_901));
        assert!(!r634la_425770_last_rare(1990));
        assert!(r634la_425770_last_rare(1991));
        assert!(!r634la_425770_last_rare(2000));
        assert!(r634la_425770_last_rare(3991));
        assert_eq!(r634la_425770_special_budget(0, false), None);
        assert_eq!(r634la_425770_special_budget(0, true), None);
        assert_eq!(r634la_425770_special_budget(1, false), Some(0x3FFF));
        assert_eq!(r634la_425770_special_budget(1, true), Some(49152));
        assert_eq!(r634la_425770_special_budget(2, true), None);
    }
}

