//! Round 633 Batch KS -- dump-numeric alignment of 24 short functions (351..395 B, T2).
//!
//! Evidence is limited to the Hex-Rays bodies under `re/decompiled/all/`, the bytes
//! read from the seven ranges-mapped dumps via `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`), and the dumped globals recorded in
//! `R633KS_OBS`.  All 24 code ranges are byte-identical in 7/7 dumps (8878 bytes).
//! Every model below is a pure table/decision kernel over those dumped numbers; the
//! tests are table-driven over `R633KS_FUNCS`, `R633KS_OBS` and the decompiled constants.

#![allow(dead_code)]

pub const R633KS_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];
pub const R633KS_TOTAL_BYTES: u32 = 8878;

#[derive(Clone, Copy, Debug)]
pub struct R633KsFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R633KS_FUNCS: [R633KsFn; 24] = [
    R633KsFn {
        name: "sub_541110",
        ea: 0x00541110,
        size: 351,
        sha256: "e98c0e903f45b47b9a983a4958a91670b7a3135a53d4c2e152a9815b0bbb8c93",
        fnv64: 0x29D5DA1D070B965E,
        semantic: "wire tag 0x5A9CD8: gate a2==9 && dword[a1+92]!=0; 112-byte record, +96/+104 = 5-byte slots (tags 0x5A9CD9/0x5A9CDA), +100/+108 = 260-byte slots (tags 0x5A9CDB/0x5A9CDC); 53DE60(1); 53F490(rec,5,0); 5405E0(rec,1); free +96,+104,+100,+108,rec via 545B30, zero each; return 1",
        test: "r633ks_541110_bundle_mode5",
    },
    R633KsFn {
        name: "sub_541270",
        ea: 0x00541270,
        size: 351,
        sha256: "dda2848225f3d9dcb66be86a8c17e421f7951d7cc4394f30716c947b3ddbfbb8",
        fnv64: 0xD9228CD419188456,
        semantic: "wire tag 0x5A9CDD: same 112-byte record + 5,5,260,260 slot alloc/free shape, tags 0x5A9CDE..0x5A9CE1; 53F490(rec,4,0); return 1",
        test: "r633ks_541270_bundle_mode4",
    },
    R633KsFn {
        name: "sub_541530",
        ea: 0x00541530,
        size: 351,
        sha256: "373fce11fdb6b284dd0b9d678c36bba4e588e086fb66ec9906ca0ce6172a7806",
        fnv64: 0x21F3A76E43CFB827,
        semantic: "wire tag 0x5A9CE7: same 112-byte record + 5,5,260,260 slot alloc/free shape, tags 0x5A9CE8..0x5A9CEB; 53F490(rec,2,0); return 1",
        test: "r633ks_541530_bundle_mode2",
    },
    R633KsFn {
        name: "sub_541690",
        ea: 0x00541690,
        size: 361,
        sha256: "e005932edebd4fdcbebd61ccb6949972289fec2b61fe4e0f2c914c7422f9bedc",
        fnv64: 0x2ED6C5A02D386A22,
        semantic: "wire tag 0x5A9CEC: same 112-byte record + 5,5,260,260 slot alloc/free shape, tags 0x5A9CED..0x5A9CF0; 53F490(rec,3,dword[a1+228]-5); return 1",
        test: "r633ks_541690_bundle_mode3",
    },
    R633KsFn {
        name: "sub_4B6D10",
        ea: 0x004B6D10,
        size: 352,
        sha256: "5ac12c6f460447285a1119f8504b1f95a470bf6ba0facffeefa6b0e7fb1493ff",
        fnv64: 0x4EC4B154D6D457FC,
        semantic: "copy dword[a1+152/156/160/176/180] and f32[a1+184] to 0x741B84..0x741B98; 4E99D0(a1) x3; byte[a1+8]&=~0x20; byte[a1+208]=0; if +264: 4B6E70, 545B30, clear; if +248: 4EFE50, clear +248/+92; if +96: 4EFE50, clear; if +252: 545B30, clear; +244=0; +92=0; return a1",
        test: "r633ks_4b6d10_reset_fields",
    },
    R633KsFn {
        name: "sub_4AE780",
        ea: 0x004AE780,
        size: 355,
        sha256: "099bda6de55cbef3ec576a24e1c27c23d274a1357dc8719855ce5e4bb36ca4d3",
        fnv64: 0x515319603F845600,
        semantic: "idx=dword[a1+94]>>16; word[a1+12]=word_5B9258[idx]+140; word[a1+14]=word_5B926E[idx]; word[a1+120] default 2000; word[a1+126]=word[a1+120]-1; +100/+118/+124=0; ten 534620() draws into +104,+106,+110,+112,+108,+114,+116,+128,+130,+132; if dword_8287C0&1: two more draws into lo/hi word_7419E8",
        test: "r633ks_4ae780_panel_init",
    },
    R633KsFn {
        name: "sub_48B720",
        ea: 0x0048B720,
        size: 358,
        sha256: "7f8c794f5e12989dbf706c55138dc92240cf85bc743ec91e06460d232bb0e432",
        fnv64: 0xB03A55316B165C38,
        semantic: "mode=dword_7C4BEC==1; dword_728CD0=a1; copy 0x60 from 7C3DC8 (+7C3E28 if mode) else 7C3D68 to 728B3C/728B9C; 487880(tmp); dword_728CC4 = tmp[1]<512; dword_728CC8=472EA0(dword_7C4B40=10); dword_728CCC=472EA0(dword_7C4B94=0); if mode: 728B10=1, 48B890(1,a1), copy 0x28 from 728B14 to 728BFC; 728B10=0, 48B890(0,a1); v5=47EE80(a1,\"maineffects\"); sprintf(v5[22], mode?\"gnbg\":\"gbg2\"); 4AB490; return 0",
        test: "r633ks_48b720_effect_setup",
    },
    R633KsFn {
        name: "sub_52EC40",
        ea: 0x0052EC40,
        size: 359,
        sha256: "4c823f1f7b4efb9ec9f78eb970f2ed15e5e2663141c562491c1f07d194d27644",
        fnv64: 0xF38CB8671D049C8D,
        semantic: "word[a1+124] default 2000; word[a1+96]=0; v5=47F320(dword[a1+28],&v4,a2); if v5!=0 && v4: word[a1+122]=*v4; dword_898B20=i32[a1+120]>>16; word[a1+128]=word[a1+122]; word[a1+130]=word[a1+124]-1; word[a1+106]=0; 12x 534620 into +102,+104,+108,+106,+110,+120,+112,+114,+116,+118,+132,+134",
        test: "r633ks_52ec40_panel_range",
    },
    R633KsFn {
        name: "sub_551320",
        ea: 0x00551320,
        size: 359,
        sha256: "255d4f63c35d4f20a81ea5bb90cfee7449ab3e3cca17eb9619eaee0df96098f3",
        fnv64: 0x16AE4C980E8A3DC0,
        semantic: "rects v18=[a2,a4,a2+a3,a4+a5], v19=[a7,a8,a9+a7,a10+a8]; a11: (a11&3)==3 -> 32, &2 -> 16, &1 -> 64; &4 -> |2; &8 -> |4; &0x10 -> v12 byte1=0x80; v12=0x01000000; if flag!=0: 547C8C, v12|=0x800, v17[0]=100; 54F680(a1,v18); 54F680(a6,v19); return vtable[a6][5](a6,v19,a1,v18,v12,v15)==0",
        test: "r633ks_551320_quad_flags",
    },
    R633KsFn {
        name: "sub_4EECD0",
        ea: 0x004EECD0,
        size: 364,
        sha256: "b6508756c5c70823cb65f52d94003858d73c62a8a3a192bb4054785c3d2644e5",
        fnv64: 0x9D50BCD92399BEA9,
        semantic: "v6=&a1[8*a1[a2+264]+2062]+a1[8]; v4=&a1[14*a3+2062+14*a1[a2+392]]+a1[7]; v5=132*(a3+a1[a2+392])+a1[1]; dst+8/+12/+16 = v6 + 32*src[1..3]; floats dst+32..52 <- src+32,44,36,48,40,52; word[dst+6]=word[src]; dst byte+7 |= 1/2/4/8 for src byte+28 bits 4/8/1/2",
        test: "r633ks_4eecd0_build_records",
    },
    R633KsFn {
        name: "sub_55F130",
        ea: 0x0055F130,
        size: 367,
        sha256: "be4f1fba4a5b3d571dd7b4e91b32b158ef110ea5f2b4234e8240738de00305de",
        fnv64: 0xA8D277876FFA1E50,
        semantic: "9EEB68=a1; 5C5ED4=a2; 9EEB88=0; a1[15]=-1; a1[14]=0; 9EEB84=1; 5C5ED0=5469B0(); 0 -> return a1[14]; CS(5C3A24); 5465A0(55EFE0,0,1,&9EEB40); ok: 546AA0(2,{5C5ED0,9EEB40}); while !9EEB84: callback a1[6]()!=0 break; 5467E0(0)? (54A790()<0 break else 546790(0)); a1[14]==0 break; 546790(1000/dword_5C397C=7); if !9EEB84 || 9EEB88!=9: 55F0E0(); else 9EEB88=1; if a1[14]!=0 && 9EEB88==9 && 9EEB7C: a1[15]=575C60(); delay(5C5ED0); 5C5ED0=0; return a1[14]",
        test: "r633ks_55f130_net_loop",
    },
    R633KsFn {
        name: "sub_48B360",
        ea: 0x0048B360,
        size: 368,
        sha256: "ddbfbd64206842983beb53081e356ac7123a9ac39b51a131dbf10a11f1bd52e3",
        fnv64: 0x4F4CF57BA892A06E,
        semantic: "489460(5B7B2C); sprintf \"Head %d\" (487C70-1); alloc strlen+1, copy; 4896D0(mgr,487C70-1,1,buf); 4897B0(mgr,487C70-1,40); for i<487C50: sprintf \"Cell(%d,%d)\" (i,487C70-1); alloc; 489130(mgr,i,?,487C70-1,1); return 0",
        test: "r633ks_48b360_road_labels",
    },
    R633KsFn {
        name: "sub_486780",
        ea: 0x00486780,
        size: 369,
        sha256: "77f33da60861456be4f50edfe1b0335ca6eb25a4b73e38c0767c1f73e778bb6a",
        fnv64: 0xEC5BA51869084295,
        semantic: "v18=4819F0(); *a2=0; v19=4820E0(); if a1==3 || (a1==1 && v18==1): *a2=1; else if a1==1 && v18==0 && v19 && *v19: if 7274BC()!=0: 726ED8/DC/E0=530080 x3, strcpy aName,v19, 481A00(1,&726ED8,&726EDC,2,0,0,0,4866B0); else strcpy aName,v19, 7274B8(), 726ED0=530080(1), 726ED4=&aName, 481E40(2,...,256,0); *a2=0; return 0",
        test: "r633ks_486780_name_event",
    },
    R633KsFn {
        name: "sub_47CA10",
        ea: 0x0047CA10,
        size: 370,
        sha256: "4449a13585ecea65552c6a74b08049c204eed6882553a18f94e4dda4c48f695b",
        fnv64: 0xF852118E829527B2,
        semantic: "*a2=0; a1==1: v2=4819F0(); v2==1 -> *a2=1; v2>=2 -> switch 4826E0 {0:82651C=0,1:68C814=0,3:68C818=0,4:7C4D40=0}; v2==0 -> dword_68C804: 0: 4820E0 -> 47C200 && 4F1A30(...,1) -> *a2=1, return 5; 1: 4F1A30(\"gamename\",2) -> *a2=1, return 5; 2: 82650C=1, 7C4BEC=2, 51B210()!=0 -> 481E20(1), 492760, *a2=1, return 5 else 7C4BEC=0; then 49EA00; a1==3 -> *a2=1, 49EA00; return 0",
        test: "r633ks_47ca10_ready_event",
    },
    R633KsFn {
        name: "sub_4C6A70",
        ea: 0x004C6A70,
        size: 371,
        sha256: "546bcb658eb249fde939ad7912b40ce58f2534b4102e1e8d9892f082c277ba6a",
        fnv64: 0xA62B3E5A3A396E7E,
        semantic: "v30=dword_853B5C/8 (arithmetic shift); v26=4C65E0(v30), v28=4C65E0(v30+1); *a1=word[v26+1], *a2=word[v26]; if v26==v28: v3=flt_5C3A30 (zero); else 6x 4C6380 (3 from v26, 3 from v28), each *flt_598E0D (2^-16); v18[i]=(b[i]-a[i])*flt_598E11 (8.0); copy 3 dwords; return",
        test: "r633ks_4c6a70_axis_delta",
    },
    R633KsFn {
        name: "sub_515FF0",
        ea: 0x00515FF0,
        size: 373,
        sha256: "30c2aca40896724af10eb23e3ccd027f9b9a574a056df041c0759b68dfaaee4a",
        fnv64: 0x89538929CC29783F,
        semantic: "width=a3[a7+132]; v15 = i32[a7+150]>>16==a4 ? -1 : word[v13+24]==1 ? 0xFF800000 : v13[828]==4 ? 0xFF908080 : 0xFF34F9D5; v11==0: 49F4F0(v13,a5+(w>>1),0,5,v15,w); v11==1: sprintf(\"%d\",i32[v13+12]>>16), 49F4F0; v11==2||3: 530080(v11), 49F4F0; return 1",
        test: "r633ks_515ff0_row_label",
    },
    R633KsFn {
        name: "sub_4BE220",
        ea: 0x004BE220,
        size: 377,
        sha256: "62440591c92e8593993c030eb33c3de261c4fdbc98810aa5625329aecc39059f",
        fnv64: 0xD4B6D12CFF6AB97A,
        semantic: "7x 534620 into +148,+150,+156,+152,+154,+158,+160; if word[a1+168]==0: +168=word[a1+12], +166=0; +164=0,+162=0; 4A5700(0,1,0); i<dword_741404[0]: item=4A5850(0,i,0,0); if 0 break; if (7C4D24==item[122] || (7C4BEC==1 && item[122]==1)) && (i32[a1+96]>>16)<=i: word[a1+162]=i-word[a1+98]+1; return a1; return item",
        test: "r633ks_4be220_select_row",
    },
    R633KsFn {
        name: "sub_4A0990",
        ea: 0x004A0990,
        size: 379,
        sha256: "248c8f4588b00220bae45bb1567ff57f2047dacf8c6ebcb6db74424a4e7f3456",
        fnv64: 0xAE9B0D333825EA6D,
        semantic: "*a2=0; a1==3 -> *a2=1, return 2; a1==1: v14=4819F0(): 3 -> *a2=1, return 2; 2 -> 484B80, 72B664=530080, 72B668=484600(), 72B66C=530080, 72B670=530080, 481A00(2,...); else if 72B5B8==0 || v14<=1: copy 4820E0 to &72B700; if 4C1920()==0: 484B80, 4A06D0(4A0990,0), return 2; 451930(&72B700); 72B65C=530080(1); 484B80; 481E40(...,192,4A0780); return 0",
        test: "r633ks_4a0990_state_event",
    },
    R633KsFn {
        name: "sub_515450",
        ea: 0x00515450,
        size: 385,
        sha256: "c1e0a8a4a17586d59e680806183541e9e4ecda771e36930745a65386b2e29618",
        fnv64: 0xC3ACA1772C571DE5,
        semantic: "517470(a1)?517360(...,0) (twice), then 517360 x2; menus via 47EE80: escape -> [33]=515690, create -> [33]=5159C0, join -> [33]=5158D0; sprintf(8526F0,\"%s %s\",852EE8,530080()); shiftme -> [22]=&8526F0; lobbylist -> [43]=&852758,[41]=515FF0,[42]=5158D0; dword_852754=545990(25600); 4E55E0(&852758); 45F2B0(); 53B000(); return 0",
        test: "r633ks_515450_menu_bind",
    },
    R633KsFn {
        name: "sub_57AE3C",
        ea: 0x0057AE3C,
        size: 387,
        sha256: "285a21b7ad06de0aa3276b328f384269dcf61a37ba92f943c3fabb0c9d38fca6",
        fnv64: 0xEA64C40BCB21880F,
        semantic: "state [idx,frac,step,...], bytes +20/+21: if byte21: emit word9 -> out[-1], word8 -> out[-2]; if byte20: emit word7, word6; *idx=0; if a2!=1: 582B10(a2-1,out,*a4,a1,v16,step>>16,step<<16); frac=hi16(v16); out[4*(a2-1)] = two-word mix(prev pair, next pair, frac); prev=next; sum=frac+step; word3=0; new_idx=(sum>>16)+idx; frac=sum; if sum<step byte20=0 else byte20=1, load word6/7=next pair; byte21=1; return new_idx",
        test: "r633ks_57ae3c_fixed_point",
    },
    R633KsFn {
        name: "sub_534940",
        ea: 0x00534940,
        size: 390,
        sha256: "3533e1991b4a87b89d65d21108a77bb9f023a38a9fb8096354dd89fd4c6507f3",
        fnv64: 0x4BD0EA2584EAD33B,
        semantic: "kind=*a2: 3 -> (126,16), 4 -> (120,16), 6 -> (125,32), else 4010E0(\"FeThrash_talloc type not...\"); v18=alloc(((bytes/8)<<10)+20); v19=alloc(4116); 547C8C(size); if a4==0: 547C96(a1); byte[v18]=code; word[v18+4]=word[v18+6]=32; 532920(v19,v18,32,&a4,a2); frees; return 4690D0(a1,a1,*a2,0,0)",
        test: "r633ks_534940_thrash_buffer",
    },
    R633KsFn {
        name: "sub_4B2E10",
        ea: 0x004B2E10,
        size: 393,
        sha256: "704ac6d01384be1cc26f57e448d910bc32631ee90edce09d6aeaf1cd27d6bd27",
        fnv64: 0xCA1ED45F6F578D01,
        semantic: "a3<13 or other -> 0; a3==0x4800 -> 4B2CE0(...,0), 2; a3==0x5000 -> 4B2C50(...,0), 2; a3==13: 2; if word[a1+90]==1 || !4B2DE0(a1,821B30,821B34): 4B30D0(0), 2; if word[a1+90]>=word[a1+104] return 2; v5=4B2D60(a1,821B30,821B34): 0 -> 2; 1 -> 4B2CE0(...,1), 2; 3 -> 4B2C50(...,1), 2; else 2",
        test: "r633ks_4b2e10_type_route",
    },
    R633KsFn {
        name: "sub_513830",
        ea: 0x00513830,
        size: 393,
        sha256: "209b6eaf79acb92662d81cd9b8bab434518a60766f2cddc460c25d0c603fd0c0",
        fnv64: 0x03D05927D175BF27,
        semantic: "*a5=0; if a1!=0: skip a4 newline rows; skip a3 comma fields stopping on CR/LF/end; token = bytes until comma/CR/LF, or up to len-1 when buffer ends (original dec); len>0 -> copy to a5, NUL, return 1; else 0 (also 0 when row or field missing)",
        test: "r633ks_513830_csv_field",
    },
    R633KsFn {
        name: "sub_4F2890",
        ea: 0x004F2890,
        size: 395,
        sha256: "e6defe0890c6cab7c24b5df9c6a73c775f9bdd790187e4e89cc032ffab17bc2a",
        fnv64: 0x98373557E31E6E6F,
        semantic: "54A790(); n=dword_823DFC; n>=7 -> 0; strstr(a2,\"DirectPlay\"): absent -> 823E18[11n]=1 and copy a2; present: contains IPX -> \"DirectPlay IPX\", else contains TCP -> \"DirectPlay TCP\" (15 bytes); byte_823E16[44n]=0; copy 16 B *a1 to 823E08+44n+24; dword_823E1C[11n]=1; dword_823DFC=n+1; return 1",
        test: "r633ks_4f2890_adapter_append",
    },
];

// Dump observations (kit.load() / ranges-mapped reads only; order = R633KS_DUMPS)
pub struct R633KsObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R633KS_OBS: &[R633KsObs] = &[
    R633KsObs {
        label: "541110.tag",
        ea: 0x005A9CD8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "541270.tag",
        ea: 0x005A9CDD,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "541530.tag",
        ea: 0x005A9CE7,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "541690.tag",
        ea: 0x005A9CEC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4B6D10.g84",
        ea: 0x00741B84,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4AE780.tblA",
        ea: 0x005B9258,
        vals: [
            0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x00060006, 0x001B0013, 0x00060006,
        ],
    },
    R633KsObs {
        label: "4AE780.tblB",
        ea: 0x005B926E,
        vals: [
            0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x0177014F, 0x005A005A,
        ],
    },
    R633KsObs {
        label: "4AE780.gate",
        ea: 0x008287C0,
        vals: [
            0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
        ],
    },
    R633KsObs {
        label: "4AE780.pair",
        ea: 0x007419E8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "48B720.mode",
        ea: 0x007C4BEC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "48B720.g40",
        ea: 0x007C4B40,
        vals: [
            0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A,
        ],
    },
    R633KsObs {
        label: "48B720.dcc4",
        ea: 0x00728CC4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "48B720.dcc8",
        ea: 0x00728CC8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "48B720.b10",
        ea: 0x00728B10,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "48B720.cdc8",
        ea: 0x007C3DC8,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R633KsObs {
        label: "52EC40.g20",
        ea: 0x00898B20,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "55F130.tick",
        ea: 0x005C397C,
        vals: [
            0x00000080, 0x00000080, 0x00000080, 0x00000080, 0x00000080, 0x00000080, 0x00000080,
        ],
    },
    R633KsObs {
        label: "55F130.ed0",
        ea: 0x005C5ED0,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "55F130.ed4",
        ea: 0x005C5ED4,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "48B360.mgr",
        ea: 0x005B7B2C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "486780.mode",
        ea: 0x007274BC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "47CA10.c804",
        ea: 0x0068C804,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "47CA10.50c",
        ea: 0x0082650C,
        vals: [
            0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        ],
    },
    R633KsObs {
        label: "47CA10.mode",
        ea: 0x007C4BEC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4C6A70.count",
        ea: 0x00853B5C,
        vals: [
            0x0000022F, 0x000001D2, 0x000001D4, 0x0000029D, 0x000002A2, 0x00000000, 0x000001D6,
        ],
    },
    R633KsObs {
        label: "4C6A70.scale0",
        ea: 0x00598E0D,
        vals: [
            0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000, 0x37800000,
        ],
    },
    R633KsObs {
        label: "4C6A70.scale1",
        ea: 0x00598E11,
        vals: [
            0x41000000, 0x41000000, 0x41000000, 0x41000000, 0x41000000, 0x41000000, 0x41000000,
        ],
    },
    R633KsObs {
        label: "4C6A70.zero",
        ea: 0x005C3A30,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4BE220.count",
        ea: 0x00741404,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4BE220.d24",
        ea: 0x007C4D24,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4BE220.mode",
        ea: 0x007C4BEC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4A0990.b5b8",
        ea: 0x0072B5B8,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4A0990.b700",
        ea: 0x0072B700,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "515450.sEscape",
        ea: 0x0059E6E8,
        vals: [
            0x61637365, 0x61637365, 0x61637365, 0x61637365, 0x61637365, 0x61637365, 0x61637365,
        ],
    },
    R633KsObs {
        label: "515450.sLobby",
        ea: 0x0059E709,
        vals: [
            0x62626F6C, 0x62626F6C, 0x62626F6C, 0x62626F6C, 0x62626F6C, 0x62626F6C, 0x62626F6C,
        ],
    },
    R633KsObs {
        label: "515450.d754",
        ea: 0x00852754,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4B2E10.a30",
        ea: 0x00821B30,
        vals: [
            0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x00000167, 0x00000038,
        ],
    },
    R633KsObs {
        label: "4B2E10.a34",
        ea: 0x00821B34,
        vals: [
            0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000000CA, 0x00000067,
        ],
    },
    R633KsObs {
        label: "4F2890.count",
        ea: 0x00823DFC,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4F2890.e1c",
        ea: 0x00823E1C,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4F2890.e08",
        ea: 0x00823E08,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
    R633KsObs {
        label: "4F2890.e16",
        ea: 0x00823E16,
        vals: [
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
    },
];

pub fn r633ks_obs(label: &str) -> [u32; 7] {
    for o in R633KS_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// 541110 / 541270 / 541530 / 541690 -- tagged 112-byte records
// ---------------------------------------------------------------------------

pub const R633KS_541XXX_HEAP_SIZE: u32 = 112;
pub const R633KS_541XXX_SLOT_SIZES: [u32; 4] = [5, 5, 260, 260];
pub const R633KS_541XXX_SLOT_OFFSETS: [u32; 4] = [96, 104, 100, 108];
pub const R633KS_541110_MODE: u32 = 5;
pub const R633KS_541270_MODE: u32 = 4;
pub const R633KS_541530_MODE: u32 = 2;
pub const R633KS_541690_MODE: u32 = 3;
pub const R633KS_541XXX_RETURN: u32 = 1;

pub fn r633ks_541xxx_gate(a2: u32, flag_92: u32) -> bool {
    a2 == 9 && flag_92 != 0
}

pub fn r633ks_541690_stage(a1_228: u32) -> u32 {
    a1_228 - 5
}

/// `None` means the gate was closed and the body skipped all allocations.
/// The function still falls through to `return 1`.
pub fn r633ks_541xxx_plan(gate: bool, mode: u32, stage: u32) -> Option<(u32, u32, u32)> {
    if !gate {
        return None;
    }
    Some((R633KS_541XXX_HEAP_SIZE, mode, stage))
}

// ---------------------------------------------------------------------------
// 4B6D10 -- reset per-actor effect state
// ---------------------------------------------------------------------------

pub const R633KS_4B6D10_COPY_FIELDS: [u32; 6] = [152, 156, 160, 176, 180, 184];
pub const R633KS_4B6D10_GLOBAL_FIRST: u32 = 0x0074_1B84;
pub const R633KS_4B6D10_GLOBAL_LAST: u32 = 0x0074_1B98;
pub const R633KS_4B6D10_FLAG_MASK: u8 = 0x20;
pub const R633KS_4B6D10_ZERO_BYTE: u32 = 208;
pub const R633KS_4B6D10_OPTIONAL_FIELDS: [u32; 4] = [264, 248, 96, 252];

pub fn r633ks_4b6d10_clear_flag(flags: u8) -> u8 {
    flags & !R633KS_4B6D10_FLAG_MASK
}

/// 0 = untouched, 1 = 4B6E70 + 545B30, 2 = 4EFE50 (also clears +92),
/// 3 = 4EFE50, 4 = 545B30.
pub fn r633ks_4b6d10_ops(a264: bool, a248: bool, a96: bool, a252: bool) -> [u8; 4] {
    [
        if a264 { 1 } else { 0 },
        if a248 { 2 } else { 0 },
        if a96 { 3 } else { 0 },
        if a252 { 4 } else { 0 },
    ]
}

// ---------------------------------------------------------------------------
// 4AE780 -- panel label setup (table lookup + 10 random fills)
// ---------------------------------------------------------------------------

pub const R633KS_4AE780_POS_BASE: u16 = 140;
pub const R633KS_4AE780_LIMIT_DEFAULT: u16 = 2000;
pub const R633KS_4AE780_RAND_FIELDS: [u32; 10] = [104, 106, 110, 112, 108, 114, 116, 128, 130, 132];
pub const R633KS_4AE780_TAIL_RAND_FIELDS: [u32; 2] = [0x0074_19E8, 0x0074_19EA];

pub fn r633ks_4ae780_index(packed: i32) -> u32 {
    (packed >> 16) as u32
}

pub fn r633ks_4ae780_pos(a_word: u16, b_word: u16) -> (u16, u16) {
    (a_word.wrapping_add(R633KS_4AE780_POS_BASE), b_word)
}

pub fn r633ks_4ae780_span(limit: u16) -> (u16, u16) {
    let count = if limit == 0 {
        R633KS_4AE780_LIMIT_DEFAULT
    } else {
        limit
    };
    (count, count - 1)
}

// ---------------------------------------------------------------------------
// 48B720 -- main-effects stream setup
// ---------------------------------------------------------------------------

pub const R633KS_48B720_EFFECT_BYTES: u32 = 0x60;
pub const R633KS_48B720_COPY2_BYTES: u32 = 0x28;
pub const R633KS_48B720_SHORT_LIMIT: u32 = 512;
pub const R633KS_48B720_MODE_CONTEXTS: [u32; 2] = [0x007C_3DC8, 0x007C_3E28];
pub const R633KS_48B720_PLAIN_CONTEXT: u32 = 0x007C_3D68;

pub fn r633ks_48b720_blocks(mode: bool) -> ([u32; 2], u32) {
    if mode {
        (R633KS_48B720_MODE_CONTEXTS, 0)
    } else {
        ([R633KS_48B720_PLAIN_CONTEXT, 0], 0)
    }
}

pub fn r633ks_48b720_tag(mode: bool) -> &'static str {
    if mode {
        "gnbg"
    } else {
        "gbg2"
    }
}

pub fn r633ks_48b720_short(v: u32) -> bool {
    v < R633KS_48B720_SHORT_LIMIT
}

// ---------------------------------------------------------------------------
// 52EC40 -- URL/range panel setup
// ---------------------------------------------------------------------------

pub const R633KS_52EC40_RAND_FIELDS: [u32; 12] =
    [102, 104, 108, 106, 110, 120, 112, 114, 116, 118, 132, 134];
pub const R633KS_52EC40_DEFAULT_LIMIT: u16 = 2000;

/// Returns (word[122], word[128], word[130]).
pub fn r633ks_52ec40_bounds(
    limit: u16,
    prior_first: u16,
    found: bool,
    first: u16,
) -> (u16, u16, u16) {
    let count = if limit == 0 {
        R633KS_52EC40_DEFAULT_LIMIT
    } else {
        limit
    };
    let w122 = if found { first } else { prior_first };
    (w122, w122, count - 1)
}

// ---------------------------------------------------------------------------
// 551320 -- quad blit descriptor
// ---------------------------------------------------------------------------

pub const R633KS_551320_MODE_QUAD: u32 = 32;
pub const R633KS_551320_MODE_TWO: u32 = 16;
pub const R633KS_551320_MODE_ONE: u32 = 64;
pub const R633KS_551320_MODE_WRAP: u32 = 2;
pub const R633KS_551320_MODE_INVERT: u32 = 4;
pub const R633KS_551320_V12_BASE: u32 = 0x0100_0000;
pub const R633KS_551320_V12_BYTE1: u32 = 0x0000_8000;
pub const R633KS_551320_V12_TAIL: u32 = 0x0000_0800;
pub const R633KS_551320_V17_FIRST: u32 = 100;

pub fn r633ks_551320_mode(a11: u8) -> u32 {
    let mut mode = if a11 & 3 == 3 {
        R633KS_551320_MODE_QUAD
    } else if a11 & 2 != 0 {
        R633KS_551320_MODE_TWO
    } else if a11 & 1 != 0 {
        R633KS_551320_MODE_ONE
    } else {
        0
    };
    if a11 & 4 != 0 {
        mode |= R633KS_551320_MODE_WRAP;
    }
    if a11 & 8 != 0 {
        mode |= R633KS_551320_MODE_INVERT;
    }
    mode
}

pub fn r633ks_551320_v12(a11: u8, mode: u32) -> u32 {
    let mut v12 = R633KS_551320_V12_BASE;
    if a11 & 0x10 != 0 {
        v12 = (v12 & !0x0000_FF00) | R633KS_551320_V12_BYTE1;
    }
    if mode != 0 {
        v12 |= R633KS_551320_V12_TAIL;
    }
    v12
}

pub fn r633ks_551320_quad(x: i32, y: i32, w: i32, h: i32) -> [i32; 4] {
    [x, y, x.wrapping_add(w), y.wrapping_add(h)]
}

pub fn r633ks_551320_blit_ok(vtable_ret: u32) -> bool {
    vtable_ret == 0
}

// ---------------------------------------------------------------------------
// 4EECD0 -- build translated 132-byte records
// ---------------------------------------------------------------------------

pub const R633KS_4EECD0_RECORD_BYTES: u32 = 132;
pub const R633KS_4EECD0_SRC_BASE: u32 = 2062;
pub const R633KS_4EECD0_CHILD_STRIDE: u32 = 8;
pub const R633KS_4EECD0_SRC_STRIDE: u32 = 14;
pub const R633KS_4EECD0_VERTEX_SCALE: u32 = 32;

pub fn r633ks_4eecd0_dst_off(step_sum: u32, base_word1: u32) -> u32 {
    R633KS_4EECD0_RECORD_BYTES * step_sum + base_word1
}

pub fn r633ks_4eecd0_child_off(child_slot: u32, base_word8: u32) -> u32 {
    4 * (R633KS_4EECD0_CHILD_STRIDE * child_slot + R633KS_4EECD0_SRC_BASE) + 4 * base_word8
}

pub fn r633ks_4eecd0_src_off(a3: u32, lane_base: u32, base_word7: u32) -> u32 {
    4 * (R633KS_4EECD0_SRC_STRIDE * a3
        + R633KS_4EECD0_SRC_BASE
        + R633KS_4EECD0_SRC_STRIDE * lane_base)
        + 4 * base_word7
}

pub fn r633ks_4eecd0_permute(src: [f32; 6]) -> [f32; 6] {
    [src[0], src[3], src[1], src[4], src[2], src[5]]
}

pub fn r633ks_4eecd0_flags(bits: u8) -> u8 {
    (if bits & 4 != 0 { 1 } else { 0 })
        | (if bits & 8 != 0 { 2 } else { 0 })
        | (if bits & 1 != 0 { 4 } else { 0 })
        | (if bits & 2 != 0 { 8 } else { 0 })
}

// ---------------------------------------------------------------------------
// 55F130 -- network pump loop
// ---------------------------------------------------------------------------

pub const R633KS_55F130_SLEEP_BASE: u32 = 1000;
pub const R633KS_55F130_LOOP_FIELD: u32 = 56;
pub const R633KS_55F130_HANDLE_FIELD: u32 = 60;

pub fn r633ks_55f130_tick(rate: u32) -> u32 {
    R633KS_55F130_SLEEP_BASE / rate
}

pub fn r633ks_55f130_init() -> (i32, u32) {
    (-1, 0)
}

pub fn r633ks_55f130_record_handler(ok: bool, code_is_9: bool, handler: bool) -> bool {
    ok && code_is_9 && handler
}

// ---------------------------------------------------------------------------
// 48B360 -- "Head %d"/"Cell(%d,%d)" row labels
// ---------------------------------------------------------------------------

pub const R633KS_48B360_ROW_HEIGHT: u32 = 40;
pub const R633KS_48B360_HEAD_FMT: &str = "Head %d";
pub const R633KS_48B360_CELL_FMT: &str = "Cell(%d,%d)";

pub fn r633ks_48b360_head(n: i32) -> String {
    format!("Head {}", n - 1)
}

pub fn r633ks_48b360_cell(i: i32, n: i32) -> String {
    format!("Cell({},{})", i, n - 1)
}

pub fn r633ks_48b360_alloc_len(s: &str) -> u32 {
    s.len() as u32 + 1
}

// ---------------------------------------------------------------------------
// 486780 -- name prompt event
// ---------------------------------------------------------------------------

pub fn r633ks_486780_ready(a1: u32, v18: u32) -> bool {
    a1 == 3 || (a1 == 1 && v18 == 1)
}

/// (path tag 1 = 481A00 three-dword variant, 2 = 481E40 one-dword variant).
pub fn r633ks_486780_branch(
    a1: u32,
    v18: u32,
    name_present: bool,
    mode_nonzero: bool,
) -> Option<(u32, &'static str)> {
    if a1 == 1 && v18 == 0 && name_present {
        if mode_nonzero {
            Some((1, "481A00"))
        } else {
            Some((2, "481E40"))
        }
    } else {
        None
    }
}

pub const R633KS_486780_MODE_NAME_LEN: u32 = 256;

// ---------------------------------------------------------------------------
// 47CA10 -- ready/state event
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R633Ks47Ca10Result {
    pub flag: u8,
    pub ret: u32,
}

pub fn r633ks_47ca10_clear_target(code: u32) -> Option<u32> {
    match code {
        0 => Some(0x0082_651C),
        1 => Some(0x0068_C814),
        3 => Some(0x0068_C818),
        4 => Some(0x007C_4D40),
        _ => None,
    }
}

pub fn r633ks_47ca10_event(
    arg1: u32,
    v2: u32,
    c804: u32,
    lookup_ok: bool,
    de_ok: bool,
    spawn_ok: bool,
) -> R633Ks47Ca10Result {
    let mut flag = 0u8;
    let mut ret = 0u32;
    if arg1 == 1 {
        if v2 == 1 {
            flag = 1;
        } else if v2 == 0 {
            match c804 {
                0 => {
                    if lookup_ok && de_ok {
                        flag = 1;
                        ret = 5;
                    }
                }
                1 => {
                    if de_ok {
                        flag = 1;
                        ret = 5;
                    }
                }
                2 => {
                    if spawn_ok {
                        flag = 1;
                        ret = 5;
                    }
                }
                _ => {}
            }
        }
    }
    if arg1 == 3 {
        flag = 1;
    }
    R633Ks47Ca10Result { flag, ret }
}

// ---------------------------------------------------------------------------
// 4C6A70 -- axis delta from two 4C6380 records
// ---------------------------------------------------------------------------

pub const R633KS_4C6A70_COUNT_DIV: i32 = 8;
pub const R633KS_4C6A70_SCALE_BITS: u32 = 0x3780_0000;
pub const R633KS_4C6A70_DELTA_BITS: u32 = 0x4100_0000;

pub fn r633ks_4c6a70_pair(count: i32) -> (i32, i32) {
    let base = count >> 3;
    (base, base + 1)
}

pub fn r633ks_4c6a70_scaled(raw: i32) -> f32 {
    raw as f32 * f32::from_bits(R633KS_4C6A70_SCALE_BITS)
}

pub fn r633ks_4c6a70_delta(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let k = f32::from_bits(R633KS_4C6A70_DELTA_BITS);
    [(b[0] - a[0]) * k, (b[1] - a[1]) * k, (b[2] - a[2]) * k]
}

// ---------------------------------------------------------------------------
// 515FF0 -- lobby list row label
// ---------------------------------------------------------------------------

pub const R633KS_515FF0_COL_SELECTED: u32 = 0xFFFF_FFFF;
pub const R633KS_515FF0_COL_STATE_A: u32 = 0xFF80_0000;
pub const R633KS_515FF0_COL_STATE_B: u32 = 0xFF90_8080;
pub const R633KS_515FF0_COL_DEFAULT: u32 = 0xFF34_F9D5;

pub fn r633ks_515ff0_color(selected: bool, word24: u16, cls828: u8) -> u32 {
    if selected {
        R633KS_515FF0_COL_SELECTED
    } else if word24 == 1 {
        R633KS_515FF0_COL_STATE_A
    } else if cls828 == 4 {
        R633KS_515FF0_COL_STATE_B
    } else {
        R633KS_515FF0_COL_DEFAULT
    }
}

pub fn r633ks_515ff0_x(a5: i32, width: u8) -> i32 {
    a5 + ((width as i32) >> 1)
}

/// (sprintf "%d" text, uses 530080 lookup).
pub fn r633ks_515ff0_mode(mode: u32) -> (bool, bool) {
    (mode == 1, mode == 2 || mode == 3)
}

// ---------------------------------------------------------------------------
// 4BE220 -- roster row setup / selection
// ---------------------------------------------------------------------------

pub const R633KS_4BE220_RAND_FIELDS: [u32; 7] = [148, 150, 156, 152, 154, 158, 160];

pub fn r633ks_4be220_predicate(
    chosen: u32,
    mode: u32,
    item_key: u32,
    limit_hi: u32,
    i: u32,
) -> bool {
    (chosen == item_key || (mode == 1 && item_key == 1)) && limit_hi <= i
}

pub fn r633ks_4be220_offset(i: u32, low: u16) -> u16 {
    (i - low as u32 + 1) as u16
}

pub fn r633ks_4be220_span(word168: u16, word12: u16) -> u16 {
    if word168 == 0 {
        word12
    } else {
        word168
    }
}

// ---------------------------------------------------------------------------
// 4A0990 -- name prompt state event
// ---------------------------------------------------------------------------

pub const R633KS_4A0990_LIST_SIZE: u32 = 192;

pub fn r633ks_4a0990_event(arg1: u32, state: u32, gate_zero: bool) -> (u8, u32) {
    if arg1 == 3 {
        return (1, 2);
    }
    if arg1 == 1 {
        if state == 3 {
            return (1, 2);
        }
        if state == 2 {
            return (0, 0);
        }
        if state <= 1 && gate_zero {
            return (0, 2);
        }
    }
    (0, 0)
}

// ---------------------------------------------------------------------------
// 515450 -- lobby menu binding
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R633Ks515450Entry {
    pub name: &'static str,
    pub handler: u32,
    pub field: u32,
}

pub const R633KS_515450_MENU: [R633Ks515450Entry; 5] = [
    R633Ks515450Entry {
        name: "escape",
        handler: 0x0051_5690,
        field: 33,
    },
    R633Ks515450Entry {
        name: "create",
        handler: 0x0051_59C0,
        field: 33,
    },
    R633Ks515450Entry {
        name: "join",
        handler: 0x0051_58D0,
        field: 33,
    },
    R633Ks515450Entry {
        name: "shiftme",
        handler: 0,
        field: 22,
    },
    R633Ks515450Entry {
        name: "lobbylist",
        handler: 0,
        field: 43,
    },
];

pub const R633KS_515450_LOBBY_ALLOC: u32 = 25600;

pub fn r633ks_515450_handler(name: &str) -> Option<u32> {
    R633KS_515450_MENU
        .iter()
        .find(|e| e.name == name)
        .and_then(|e| {
            if e.handler != 0 {
                Some(e.handler)
            } else {
                None
            }
        })
}

pub fn r633ks_515450_lobby_extra(name: &str) -> Option<(u32, u32)> {
    if name == "lobbylist" {
        Some((0x0051_5FF0, 0x0051_58D0))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 57AE3C -- 16.16 fixed-point sampler
// ---------------------------------------------------------------------------

pub fn r633ks_57ae3c_mix(prev: i16, next: i16, frac: u32) -> u16 {
    let a = 0xFFFFu32
        .wrapping_sub(frac)
        .wrapping_mul(prev as i32 as u32)
        >> 16;
    let b = frac.wrapping_mul(next as i32 as u32) >> 16;
    a.wrapping_add(b) as u16
}

/// (new index, new frac, byte+20 flag).
pub fn r633ks_57ae3c_step(index: u32, frac: u32, step: u32) -> (u32, u32, bool) {
    let sum = frac.wrapping_add(step);
    (index.wrapping_add(sum >> 16), sum, sum >= step)
}

// ---------------------------------------------------------------------------
// 534940 -- FeThrash_talloc type table
// ---------------------------------------------------------------------------

pub const R633KS_534940_TYPES: [(u32, u8, u32); 3] = [(3, 126, 16), (4, 120, 16), (6, 125, 32)];
pub const R633KS_534940_AUX_BYTES: u32 = 4116;
pub const R633KS_534940_HDR_WORDS: u16 = 32;

pub fn r633ks_534940_type(kind: u32) -> Option<(u8, u32)> {
    R633KS_534940_TYPES
        .iter()
        .find(|&&(k, _, _)| k == kind)
        .map(|&(_, code, bytes)| (code, bytes))
}

pub fn r633ks_534940_alloc(bytes: u32) -> u32 {
    ((bytes / 8) << 10) + 20
}

// ---------------------------------------------------------------------------
// 4B2E10 -- map type route
// ---------------------------------------------------------------------------

pub const R633KS_4B2E10_TYPE_ENTRY: u16 = 13;
pub const R633KS_4B2E10_TYPE_FLUSH: u16 = 0x4800;
pub const R633KS_4B2E10_TYPE_RESET: u16 = 0x5000;

pub fn r633ks_4b2e10_route(a3: u16) -> u32 {
    match a3 {
        R633KS_4B2E10_TYPE_ENTRY | R633KS_4B2E10_TYPE_FLUSH | R633KS_4B2E10_TYPE_RESET => 2,
        _ => 0,
    }
}

/// 0 = none, 1 = 4B2CE0 path, 2 = plain 2 return, 3 = 4B2C50 path.
pub fn r633ks_4b2e10_v5_action(v5: u32) -> u8 {
    match v5 {
        0 => 0,
        1 => 1,
        3 => 3,
        _ => 2,
    }
}

// ---------------------------------------------------------------------------
// 513830 -- a4-th row, a3-th comma field of an in-memory CSV buffer
// ---------------------------------------------------------------------------

pub fn r633ks_513830_field(data: &[u8], row: u32, field: u32) -> Option<&[u8]> {
    let n = data.len();
    let mut pos = 0usize;
    for _ in 0..row {
        let mut next = None;
        while pos < n {
            if data[pos] == b'\n' {
                next = Some(pos + 1);
                break;
            }
            pos += 1;
        }
        match next {
            Some(p) => pos = p,
            None => return None,
        }
    }
    let mut p = pos;
    for _ in 0..field {
        loop {
            if p >= n {
                return None;
            }
            match data[p] {
                b'\n' | b'\r' => return None,
                b',' => {
                    p += 1;
                    break;
                }
                _ => p += 1,
            }
        }
    }
    if p >= n {
        return None;
    }
    let start = p;
    loop {
        if p >= n {
            // The retail body decrements the end pointer before taking the length.
            if p == start {
                return None;
            }
            p -= 1;
            break;
        }
        match data[p] {
            b',' | b'\r' | b'\n' => break,
            _ => p += 1,
        }
    }
    if p > start {
        Some(&data[start..p])
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 4F2890 -- DirectPlay adapter table append
// ---------------------------------------------------------------------------

pub const R633KS_4F2890_RECORD: u32 = 44;
pub const R633KS_4F2890_NAME_LIMIT: u32 = 15;
pub const R633KS_4F2890_TERM_OFF: u32 = 14;
pub const R633KS_4F2890_FLAG_OFF: u32 = 16;
pub const R633KS_4F2890_STATE_OFF: u32 = 20;
pub const R633KS_4F2890_PAYLOAD_OFF: u32 = 24;
pub const R633KS_4F2890_CAP: u32 = 7;
pub const R633KS_4F2890_TABLE: u32 = 0x0082_3E08;

pub fn r633ks_4f2890_probe(probe: &str) -> Option<&'static str> {
    if !probe.contains("DirectPlay") {
        None
    } else if probe.contains("IPX") {
        Some("DirectPlay IPX")
    } else if probe.contains("TCP") {
        Some("DirectPlay TCP")
    } else {
        None
    }
}

pub fn r633ks_4f2890_next(count: u32) -> Option<(u32, u32)> {
    if count < R633KS_4F2890_CAP {
        Some((count, count + 1))
    } else {
        None
    }
}

pub fn r633ks_4f2890_record_base(index: u32) -> u32 {
    R633KS_4F2890_TABLE + R633KS_4F2890_RECORD * index
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r633ks_obs(label)
    }

    #[test]
    fn r633ks_table_pins() {
        assert_eq!(R633KS_FUNCS.len(), 24);
        assert_eq!(R633KS_TOTAL_BYTES, 8878);
        let sizes: [u16; 24] = [
            351, 351, 351, 361, 352, 355, 358, 359, 359, 364, 367, 368, 369, 370, 371, 373, 377,
            379, 385, 387, 390, 393, 393, 395,
        ];
        for (f, s) in R633KS_FUNCS.iter().zip(sizes) {
            assert_eq!(f.size, s, "{}", f.name);
        }
        assert_eq!(
            R633KS_FUNCS.iter().map(|f| f.size as u32).sum::<u32>(),
            R633KS_TOTAL_BYTES
        );
        assert_eq!(R633KS_DUMPS.len(), 7);
        assert_eq!(R633KS_OBS.len(), 42);
        for (i, a) in R633KS_OBS.iter().enumerate() {
            for b in &R633KS_OBS[i + 1..] {
                assert_ne!(a.label, b.label);
            }
        }
        for (i, a) in R633KS_FUNCS.iter().enumerate() {
            assert_eq!(a.sha256.len(), 64, "{}", a.name);
            assert!(a.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(a.ea >= 0x0040_0000 && a.fnv64 != 0, "{}", a.name);
            assert!(a.test.starts_with("r633ks_"), "{}", a.name);
            for b in &R633KS_FUNCS[i + 1..] {
                assert_ne!(a.test, b.test);
                assert_ne!(a.ea, b.ea);
            }
        }
    }

    #[test]
    fn r633ks_541110_bundle_mode5() {
        assert_eq!(obs("541110.tag"), [0; 7]);
        assert_eq!(R633KS_541110_MODE, 5);
        assert_eq!(R633KS_541XXX_HEAP_SIZE, 112);
        assert_eq!(R633KS_541XXX_SLOT_SIZES, [5, 5, 260, 260]);
        assert_eq!(R633KS_541XXX_SLOT_OFFSETS, [96, 104, 100, 108]);
        assert!(!r633ks_541xxx_gate(8, 1));
        assert!(r633ks_541xxx_gate(9, 1));
        assert!(!r633ks_541xxx_gate(9, 0));
        assert_eq!(
            r633ks_541xxx_plan(true, R633KS_541110_MODE, 0),
            Some((112, 5, 0))
        );
        assert_eq!(r633ks_541xxx_plan(false, 5, 0), None);
        assert_eq!(R633KS_541XXX_RETURN, 1);
    }

    #[test]
    fn r633ks_541270_bundle_mode4() {
        assert_eq!(obs("541270.tag"), [0; 7]);
        assert_eq!(R633KS_541270_MODE, 4);
        assert_eq!(
            r633ks_541xxx_plan(true, R633KS_541270_MODE, 0),
            Some((112, 4, 0))
        );
        assert_eq!(R633KS_541XXX_SLOT_SIZES, [5, 5, 260, 260]);
    }

    #[test]
    fn r633ks_541530_bundle_mode2() {
        assert_eq!(obs("541530.tag"), [0; 7]);
        assert_eq!(R633KS_541530_MODE, 2);
        assert_eq!(
            r633ks_541xxx_plan(true, R633KS_541530_MODE, 0),
            Some((112, 2, 0))
        );
        assert!(r633ks_541xxx_gate(9, 0x40));
    }

    #[test]
    fn r633ks_541690_bundle_mode3() {
        assert_eq!(obs("541690.tag"), [0; 7]);
        assert_eq!(R633KS_541690_MODE, 3);
        assert_eq!(r633ks_541690_stage(5), 0);
        assert_eq!(r633ks_541690_stage(12), 7);
        assert_eq!(
            r633ks_541xxx_plan(true, R633KS_541690_MODE, r633ks_541690_stage(10)),
            Some((112, 3, 5))
        );
    }

    #[test]
    fn r633ks_4b6d10_reset_fields() {
        assert_eq!(obs("4B6D10.g84"), [0; 7]);
        assert_eq!(R633KS_4B6D10_COPY_FIELDS, [152, 156, 160, 176, 180, 184]);
        assert_eq!(R633KS_4B6D10_GLOBAL_LAST - R633KS_4B6D10_GLOBAL_FIRST, 0x14);
        assert_eq!(r633ks_4b6d10_clear_flag(0xFF), 0xDF);
        assert_eq!(r633ks_4b6d10_clear_flag(0x20), 0x00);
        assert_eq!(r633ks_4b6d10_clear_flag(0x3F), 0x1F);
        assert_eq!(r633ks_4b6d10_ops(true, true, true, true), [1, 2, 3, 4]);
        assert_eq!(r633ks_4b6d10_ops(false, false, false, false), [0, 0, 0, 0]);
        assert_eq!(R633KS_4B6D10_OPTIONAL_FIELDS, [264, 248, 96, 252]);
        assert_eq!(R633KS_4B6D10_ZERO_BYTE, 208);
    }

    #[test]
    fn r633ks_4ae780_panel_init() {
        let a = obs("4AE780.tblA");
        let b = obs("4AE780.tblB");
        assert_eq!(
            a,
            [0x60006, 0x60006, 0x60006, 0x60006, 0x60006, 0x1B0013, 0x60006]
        );
        assert_eq!(
            b,
            [0x5A005A, 0x5A005A, 0x5A005A, 0x5A005A, 0x5A005A, 0x177014F, 0x5A005A]
        );
        assert_eq!(obs("4AE780.gate"), [8; 7]);
        assert_eq!(obs("4AE780.pair"), [0; 7]);
        assert_eq!(
            r633ks_4ae780_pos((a[0] & 0xFFFF) as u16, (b[0] & 0xFFFF) as u16),
            (146, 90)
        );
        assert_eq!(
            r633ks_4ae780_pos((a[5] & 0xFFFF) as u16, (b[5] & 0xFFFF) as u16),
            (159, 335)
        );
        assert_eq!(r633ks_4ae780_span(0), (2000, 1999));
        assert_eq!(r633ks_4ae780_span(1), (1, 0));
        assert_eq!(r633ks_4ae780_index(0x0003_0000), 3);
        assert_eq!(R633KS_4AE780_RAND_FIELDS.len(), 10);
        assert_eq!(R633KS_4AE780_TAIL_RAND_FIELDS, [0x0074_19E8, 0x0074_19EA]);
    }

    #[test]
    fn r633ks_48b720_effect_setup() {
        assert_eq!(obs("48B720.mode"), [0; 7]);
        assert_eq!(obs("48B720.g40"), [10; 7]);
        assert_eq!(obs("48B720.dcc4"), [0; 7]);
        assert_eq!(obs("48B720.dcc8"), [0; 7]);
        assert_eq!(obs("48B720.b10"), [0; 7]);
        assert_eq!(obs("48B720.cdc8"), [1; 7]);
        assert_eq!(r633ks_48b720_blocks(false), ([0x007C_3D68, 0], 0));
        assert_eq!(r633ks_48b720_blocks(true), ([0x007C_3DC8, 0x007C_3E28], 0));
        assert_eq!(r633ks_48b720_tag(false), "gbg2");
        assert_eq!(r633ks_48b720_tag(true), "gnbg");
        assert!(r633ks_48b720_short(511));
        assert!(!r633ks_48b720_short(512));
        assert_eq!(R633KS_48B720_COPY2_BYTES, 40);
        assert_eq!(R633KS_48B720_EFFECT_BYTES, 0x60);
    }

    #[test]
    fn r633ks_52ec40_panel_range() {
        assert_eq!(obs("52EC40.g20"), [0; 7]);
        assert_eq!(R633KS_52EC40_RAND_FIELDS.len(), 12);
        assert_eq!(r633ks_52ec40_bounds(0, 7, false, 9), (7, 7, 1999));
        assert_eq!(r633ks_52ec40_bounds(100, 7, false, 9), (7, 7, 99));
        assert_eq!(r633ks_52ec40_bounds(100, 7, true, 9), (9, 9, 99));
        assert_eq!(r633ks_52ec40_bounds(1, 65535, false, 0), (65535, 65535, 0));
    }

    #[test]
    fn r633ks_551320_quad_flags() {
        assert_eq!(r633ks_551320_mode(3), 32);
        assert_eq!(r633ks_551320_mode(2), 16);
        assert_eq!(r633ks_551320_mode(1), 64);
        assert_eq!(r633ks_551320_mode(0), 0);
        assert_eq!(r633ks_551320_mode(0x0F), 38);
        assert_eq!(r633ks_551320_mode(0x1F), 38);
        let m = r633ks_551320_mode(0x1F);
        assert_eq!(r633ks_551320_v12(0x1F, m), 0x0100_8800);
        assert_eq!(r633ks_551320_v12(0x10, 0), 0x0100_8000);
        assert_eq!(r633ks_551320_v12(0x00, 0), 0x0100_0000);
        assert_eq!(r633ks_551320_v12(0x00, 1), 0x0100_0800);
        assert_eq!(r633ks_551320_quad(10, 20, 30, 40), [10, 20, 40, 60]);
        assert!(r633ks_551320_blit_ok(0));
        assert!(!r633ks_551320_blit_ok(1));
        assert_eq!(R633KS_551320_V17_FIRST, 100);
    }

    #[test]
    fn r633ks_4eecd0_build_records() {
        assert_eq!(R633KS_4EECD0_RECORD_BYTES, 132);
        assert_eq!(r633ks_4eecd0_dst_off(2, 8), 272);
        assert_eq!(r633ks_4eecd0_child_off(0, 0), 8248);
        assert_eq!(r633ks_4eecd0_src_off(0, 0, 0), 8248);
        assert_eq!(r633ks_4eecd0_child_off(1, 0), 8280);
        assert_eq!(
            r633ks_4eecd0_permute([1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
            [1.0, 4.0, 2.0, 5.0, 3.0, 6.0]
        );
        assert_eq!(r633ks_4eecd0_flags(0x0F), 0x0F);
        assert_eq!(r633ks_4eecd0_flags(0x04), 1);
        assert_eq!(r633ks_4eecd0_flags(0x08), 2);
        assert_eq!(r633ks_4eecd0_flags(0x01), 4);
        assert_eq!(r633ks_4eecd0_flags(0x02), 8);
        assert_eq!(r633ks_4eecd0_flags(0), 0);
    }

    #[test]
    fn r633ks_55f130_net_loop() {
        assert_eq!(obs("55F130.tick"), [128; 7]);
        assert_eq!(obs("55F130.ed0"), [0; 7]);
        assert_eq!(obs("55F130.ed4"), [0; 7]);
        assert_eq!(r633ks_55f130_tick(128), 7);
        assert_eq!(r633ks_55f130_tick(1000), 1);
        assert_eq!(r633ks_55f130_init(), (-1, 0));
        assert!(r633ks_55f130_record_handler(true, true, true));
        assert!(!r633ks_55f130_record_handler(false, true, true));
        assert!(!r633ks_55f130_record_handler(true, false, true));
        assert!(!r633ks_55f130_record_handler(true, true, false));
        assert_eq!(R633KS_55F130_LOOP_FIELD, 56);
        assert_eq!(R633KS_55F130_HANDLE_FIELD, 60);
    }

    #[test]
    fn r633ks_48b360_road_labels() {
        assert_eq!(obs("48B360.mgr"), [0; 7]);
        assert_eq!(r633ks_48b360_head(4), "Head 3");
        assert_eq!(r633ks_48b360_head(1), "Head 0");
        assert_eq!(r633ks_48b360_cell(2, 5), "Cell(2,4)");
        assert_eq!(r633ks_48b360_alloc_len("Head 3"), 7);
        assert_eq!(r633ks_48b360_alloc_len("Cell(2,4)"), 10);
        assert_eq!(R633KS_48B360_ROW_HEIGHT, 40);
        assert_eq!(R633KS_48B360_HEAD_FMT, "Head %d");
        assert_eq!(R633KS_48B360_CELL_FMT, "Cell(%d,%d)");
    }

    #[test]
    fn r633ks_486780_name_event() {
        assert_eq!(obs("486780.mode"), [0; 7]);
        assert!(r633ks_486780_ready(3, 0));
        assert!(r633ks_486780_ready(1, 1));
        assert!(!r633ks_486780_ready(1, 0));
        assert!(!r633ks_486780_ready(2, 1));
        assert_eq!(r633ks_486780_branch(1, 0, true, true), Some((1, "481A00")));
        assert_eq!(r633ks_486780_branch(1, 0, true, false), Some((2, "481E40")));
        assert_eq!(r633ks_486780_branch(1, 0, false, true), None);
        assert_eq!(r633ks_486780_branch(1, 1, true, true), None);
        assert_eq!(R633KS_486780_MODE_NAME_LEN, 256);
    }

    #[test]
    fn r633ks_47ca10_ready_event() {
        assert_eq!(obs("47CA10.c804"), [0; 7]);
        assert_eq!(obs("47CA10.50c"), [1; 7]);
        assert_eq!(obs("47CA10.mode"), [0; 7]);
        assert_eq!(r633ks_47ca10_clear_target(0), Some(0x0082_651C));
        assert_eq!(r633ks_47ca10_clear_target(1), Some(0x0068_C814));
        assert_eq!(r633ks_47ca10_clear_target(2), None);
        assert_eq!(r633ks_47ca10_clear_target(3), Some(0x0068_C818));
        assert_eq!(r633ks_47ca10_clear_target(4), Some(0x007C_4D40));
        let r = r633ks_47ca10_event(1, 1, 0, false, false, false);
        assert_eq!((r.flag, r.ret), (1, 0));
        let r = r633ks_47ca10_event(3, 0, 0, false, false, false);
        assert_eq!((r.flag, r.ret), (1, 0));
        let r = r633ks_47ca10_event(1, 0, 0, true, true, false);
        assert_eq!((r.flag, r.ret), (1, 5));
        let r = r633ks_47ca10_event(1, 0, 0, true, false, false);
        assert_eq!((r.flag, r.ret), (0, 0));
        let r = r633ks_47ca10_event(1, 0, 1, false, true, false);
        assert_eq!((r.flag, r.ret), (1, 5));
        let r = r633ks_47ca10_event(1, 0, 2, false, false, true);
        assert_eq!((r.flag, r.ret), (1, 5));
        let r = r633ks_47ca10_event(1, 0, 2, false, false, false);
        assert_eq!((r.flag, r.ret), (0, 0));
        let r = r633ks_47ca10_event(1, 2, 0, true, true, true);
        assert_eq!((r.flag, r.ret), (0, 0));
    }

    #[test]
    fn r633ks_4c6a70_axis_delta() {
        assert_eq!(obs("4C6A70.scale0"), [0x3780_0000; 7]);
        assert_eq!(obs("4C6A70.scale1"), [0x4100_0000; 7]);
        assert_eq!(obs("4C6A70.zero"), [0; 7]);
        let c = obs("4C6A70.count");
        assert_eq!(c, [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]);
        assert_eq!(r633ks_4c6a70_pair(559), (69, 70));
        assert_eq!(r633ks_4c6a70_pair(466), (58, 59));
        assert_eq!(r633ks_4c6a70_pair(0), (0, 1));
        assert_eq!(r633ks_4c6a70_scaled(65536), 1.0);
        assert_eq!(f32::from_bits(R633KS_4C6A70_SCALE_BITS), 2f32.powi(-16));
        assert_eq!(f32::from_bits(R633KS_4C6A70_DELTA_BITS), 8.0);
        assert_eq!(
            r633ks_4c6a70_delta([0.0, 1.0, 2.0], [2.0, 3.0, 4.0]),
            [16.0, 16.0, 16.0]
        );
    }

    #[test]
    fn r633ks_515ff0_row_label() {
        assert_eq!(r633ks_515ff0_color(true, 1, 4), 0xFFFF_FFFF);
        assert_eq!(r633ks_515ff0_color(false, 1, 4), 0xFF80_0000);
        assert_eq!(r633ks_515ff0_color(false, 0, 4), 0xFF90_8080);
        assert_eq!(r633ks_515ff0_color(false, 0, 0), 0xFF34_F9D5);
        assert_eq!(r633ks_515ff0_x(100, 9), 104);
        assert_eq!(r633ks_515ff0_x(5, 8), 9);
        assert_eq!(r633ks_515ff0_mode(1), (true, false));
        assert_eq!(r633ks_515ff0_mode(2), (false, true));
        assert_eq!(r633ks_515ff0_mode(3), (false, true));
        assert_eq!(r633ks_515ff0_mode(0), (false, false));
        assert_eq!(R633KS_515FF0_COL_SELECTED.swap_bytes(), 0xFFFF_FFFF);
    }

    #[test]
    fn r633ks_4be220_select_row() {
        assert_eq!(obs("4BE220.count"), [0; 7]);
        assert_eq!(obs("4BE220.d24"), [0; 7]);
        assert_eq!(obs("4BE220.mode"), [0; 7]);
        assert!(r633ks_4be220_predicate(3, 0, 3, 0, 0));
        assert!(!r633ks_4be220_predicate(3, 0, 3, 1, 0));
        assert!(r633ks_4be220_predicate(3, 0, 3, 2, 2));
        assert!(r633ks_4be220_predicate(0, 1, 1, 0, 0));
        assert!(!r633ks_4be220_predicate(0, 0, 1, 0, 0));
        assert_eq!(r633ks_4be220_offset(5, 3), 3);
        assert_eq!(r633ks_4be220_span(0, 12), 12);
        assert_eq!(r633ks_4be220_span(7, 12), 7);
        assert_eq!(R633KS_4BE220_RAND_FIELDS.len(), 7);
    }

    #[test]
    fn r633ks_4a0990_state_event() {
        assert_eq!(obs("4A0990.b5b8"), [0; 7]);
        assert_eq!(obs("4A0990.b700"), [0; 7]);
        assert_eq!(r633ks_4a0990_event(3, 0, false), (1, 2));
        assert_eq!(r633ks_4a0990_event(1, 3, false), (1, 2));
        assert_eq!(r633ks_4a0990_event(1, 2, false), (0, 0));
        assert_eq!(r633ks_4a0990_event(1, 0, true), (0, 2));
        assert_eq!(r633ks_4a0990_event(1, 0, false), (0, 0));
        assert_eq!(r633ks_4a0990_event(1, 1, true), (0, 2));
        assert_eq!(r633ks_4a0990_event(2, 0, true), (0, 0));
        assert_eq!(R633KS_4A0990_LIST_SIZE, 192);
    }

    #[test]
    fn r633ks_515450_menu_bind() {
        assert_eq!(obs("515450.sEscape"), [0x6163_7365; 7]);
        assert_eq!(obs("515450.sLobby"), [0x6262_6F6C; 7]);
        assert_eq!(obs("515450.d754"), [0; 7]);
        assert_eq!(r633ks_515450_handler("escape"), Some(0x0051_5690));
        assert_eq!(r633ks_515450_handler("create"), Some(0x0051_59C0));
        assert_eq!(r633ks_515450_handler("join"), Some(0x0051_58D0));
        assert_eq!(r633ks_515450_handler("shiftme"), None);
        assert_eq!(r633ks_515450_handler("lobbylist"), None);
        assert_eq!(
            r633ks_515450_lobby_extra("lobbylist"),
            Some((0x0051_5FF0, 0x0051_58D0))
        );
        assert_eq!(r633ks_515450_lobby_extra("escape"), None);
        assert_eq!(R633KS_515450_LOBBY_ALLOC, 25600);
        let entries: Vec<(&str, u32)> = R633KS_515450_MENU
            .iter()
            .map(|e| (e.name, e.field))
            .collect();
        assert!(entries.contains(&("shiftme", 22)));
        assert!(entries.contains(&("lobbylist", 43)));
    }

    #[test]
    fn r633ks_57ae3c_fixed_point() {
        assert_eq!(r633ks_57ae3c_mix(1024, 3072, 0), 1023);
        assert_eq!(r633ks_57ae3c_mix(1024, 3072, 0x8000), 2047);
        assert_eq!(r633ks_57ae3c_mix(-1, 0, 0), 0xFFFF);
        assert_eq!(r633ks_57ae3c_mix(1024, 3072, 0xFFFF), 3071);
        assert_eq!(
            r633ks_57ae3c_step(3, 0xFFFF_0000, 0x0002_0000),
            (4, 0x10000, false)
        );
        assert_eq!(r633ks_57ae3c_step(3, 0x4000, 0x4000), (3, 0x8000, true));
        assert_eq!(r633ks_57ae3c_step(3, 0, 0), (3, 0, true));
        assert_eq!(r633ks_57ae3c_step(3, 0xFFFF, 1), (4, 0x10000, true));
    }

    #[test]
    fn r633ks_534940_thrash_buffer() {
        assert_eq!(r633ks_534940_type(3), Some((126, 16)));
        assert_eq!(r633ks_534940_type(4), Some((120, 16)));
        assert_eq!(r633ks_534940_type(6), Some((125, 32)));
        assert_eq!(r633ks_534940_type(5), None);
        assert_eq!(r633ks_534940_type(0), None);
        assert_eq!(r633ks_534940_alloc(16), 2068);
        assert_eq!(r633ks_534940_alloc(32), 4116);
        assert_eq!(R633KS_534940_AUX_BYTES, 4116);
        assert_eq!(R633KS_534940_HDR_WORDS, 32);
    }

    #[test]
    fn r633ks_4b2e10_type_route() {
        let a = obs("4B2E10.a30");
        let b = obs("4B2E10.a34");
        assert_eq!(a, [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38]);
        assert_eq!(b, [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67]);
        for &t in &[13u16, 0x4800, 0x5000] {
            assert_eq!(r633ks_4b2e10_route(t), 2);
        }
        for &t in &[0u16, 12, 14, 0x47FF, 0x5001, 0xFFFF] {
            assert_eq!(r633ks_4b2e10_route(t), 0);
        }
        assert_eq!(r633ks_4b2e10_v5_action(0), 0);
        assert_eq!(r633ks_4b2e10_v5_action(1), 1);
        assert_eq!(r633ks_4b2e10_v5_action(3), 3);
        assert_eq!(r633ks_4b2e10_v5_action(2), 2);
    }

    #[test]
    fn r633ks_513830_csv_field() {
        let csv = b"alpha,beta,gamma\none,two,three\n";
        assert_eq!(r633ks_513830_field(csv, 0, 0), Some(&b"alpha"[..]));
        assert_eq!(r633ks_513830_field(csv, 0, 1), Some(&b"beta"[..]));
        assert_eq!(r633ks_513830_field(csv, 0, 2), Some(&b"gamma"[..]));
        assert_eq!(r633ks_513830_field(csv, 1, 0), Some(&b"one"[..]));
        assert_eq!(r633ks_513830_field(csv, 1, 1), Some(&b"two"[..]));
        assert_eq!(r633ks_513830_field(csv, 1, 2), Some(&b"three"[..]));
        assert_eq!(r633ks_513830_field(csv, 2, 0), None);
        assert_eq!(r633ks_513830_field(csv, 0, 3), None);
        assert_eq!(r633ks_513830_field(b"a,b", 0, 1), None);
        assert_eq!(r633ks_513830_field(b"a,b\n", 0, 1), Some(&b"b"[..]));
        assert_eq!(r633ks_513830_field(b"", 0, 0), None);
        assert_eq!(r633ks_513830_field(b"a,,b\n", 0, 1), None);
    }

    #[test]
    fn r633ks_4f2890_adapter_append() {
        assert_eq!(obs("4F2890.count"), [0; 7]);
        assert_eq!(obs("4F2890.e1c"), [0; 7]);
        assert_eq!(obs("4F2890.e08"), [0; 7]);
        assert_eq!(obs("4F2890.e16"), [0; 7]);
        assert_eq!(
            r633ks_4f2890_probe("DirectPlay IPX"),
            Some("DirectPlay IPX")
        );
        assert_eq!(
            r633ks_4f2890_probe("DirectPlay TCP"),
            Some("DirectPlay TCP")
        );
        assert_eq!(r633ks_4f2890_probe("DirectPlay"), None);
        assert_eq!(r633ks_4f2890_probe("IPX"), None);
        assert_eq!(r633ks_4f2890_next(0), Some((0, 1)));
        assert_eq!(r633ks_4f2890_next(6), Some((6, 7)));
        assert_eq!(r633ks_4f2890_next(7), None);
        assert_eq!(r633ks_4f2890_record_base(0), 0x0082_3E08);
        assert_eq!(r633ks_4f2890_record_base(1), 0x0082_3E34);
        assert_eq!(r633ks_4f2890_record_base(6), 0x0082_3F10);
        assert_eq!(R633KS_4F2890_RECORD, 44);
        assert_eq!(R633KS_4F2890_TERM_OFF, 14);
        assert_eq!(R633KS_4F2890_FLAG_OFF, 16);
        assert_eq!(R633KS_4F2890_STATE_OFF, 20);
        assert_eq!(R633KS_4F2890_PAYLOAD_OFF, 24);
        assert_eq!(R633KS_4F2890_NAME_LIMIT, 15);
    }
}
