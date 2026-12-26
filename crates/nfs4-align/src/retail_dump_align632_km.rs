//! Round 632 Batch KM -- dump-numeric alignment of 12 T2 functions (699..740 B).
//!
//! Evidence is limited to the Hex-Rays body, the byte-pinned code in the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`; never raw VA indexing), and the state
//! extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! Eleven code ranges are byte-identical in 7/7 dumps.  `sub_51E990` is 6/7 raw:
//! the `pause` dump has a five-byte `E9` relative jump at its entry (Frida hook);
//! its remaining 719 bytes hash to the same sha256 as the other six dump bodies
//! (`52830f...`, fnv64 0xe6a9...), so after stripping the entry hook the body is
//! pinned in 7/7 dumps (total 8663 bytes) and the row is `verified`.
//! The const tables below are the dumped globals/immediates that drive the models;
//! `R632KM_U32_OBS` / `R632KM_U64_OBS` hold the observed value in each of the seven
//! dumps in `R632KM_DUMPS` order.  The tests are table-driven over those constants.

#![allow(dead_code)]

pub const R632KM_DUMPS: [&str; 7] = crate::common::DUMPS;

pub type R632KmFn = crate::common::FnMeta;

pub const R632KM_FUNCS: [R632KmFn; 12] = [
    R632KmFn {
        name: "sub_55F9E0",
        ea: 0x0055_F9E0,
        size: 699,
        sha256: "47c9beb1cb9c86092d0baeabeaab03eb9a9e09c63461a83c9a0147cb7f5370d9",
        fnv64: 0x4085_6AF9_DD6F_BD88,
        semantic: "span scan: v1=2*9EECBC; a1!=0 reloads lo=9EECAC, hi=9EECB8-1, cursor=0, base=9EEC98; snapshot 9EECD8=9EECCC, 9EECC0=9EEC9C, 9EECD4=9EECD0; forward while lo<=hi: probe 55FCA0, on first hit save start; advance x4+=4*stride, x+=stride, y+=v4, next v4=2*stride+v4; after loop rewind base-v1, x4-=4*stride, x-=stride; backward while lo-1>=cursor returns 1 on first hit after a gap",
        test: "r632km_55f9e0_span_scan",
    },
    R632KmFn {
        name: "sub_423830",
        ea: 0x0042_3830,
        size: 704,
        sha256: "08fbadf87c3f60a099925350bfa83d260ce1ec15d283e9137fb531603b1b72f2",
        fnv64: 0xD8BF_703D_65E5_FC38,
        semantic: "state-window blip planner: 7C4BEC==1 -> gate; state 166/167 && [472]==10 && word[320]!=0 -> 42E1F0(64); state 1033..1100: rand%4000>3990 -> (gate? extra rand) pitch=(rand&31)+64; state 201..314: rand%5000>4950 -> 42E1F0(64); state 361..444 or 854..949: rand%5000>4990 -> 42E1F0(64); state 11/12 && [1476]<=4: rand%5000>4900 -> 42E1F0(rand%80); gate off consumes one extra rand occasionally",
        test: "r632km_423830_blip_windows",
    },
    R632KmFn {
        name: "sub_524CB0",
        ea: 0x0052_4CB0,
        size: 711,
        sha256: "48f0f6a83db449993be4eb240a7aa0f49fa77c12711b267fb4f65c04a347ec22",
        fnv64: 0x6FB9_2AFE_63D6_A2B6,
        semantic: "HUD needle state builder: 5070B0(a2+52)->4 floats; word[a1+21/23/25/27]=(int)(v*65536)>>2; 524670(a2+8)->a1; 524950(a2+20)->+9, 524950(a2+88)->+15; flag word +31: bit0=byte1110&1, bit1=[2568]>=64, bits2-3=word1524&3, bit4=byte1105, bit5=[1296]>0x3DCCCCCD, bit6=[1300]>0x3DCCCCCD, bits7-10=byte1107&15, bit11=[1136]!=0, bit12=word420!=0; diff=[508]-[512] clamp [-10,10]; word+29=65A9D0*diff + (7C4CF0? 65A9D0-word248 : word248)",
        test: "r632km_524cb0_needle_state",
    },
    R632KmFn {
        name: "sub_5014E0",
        ea: 0x0050_14E0,
        size: 715,
        sha256: "2b9857dc5c9bc8a978d072bf4f80fe797a3ba600523248d95cd8ff5a9881998a",
        fnv64: 0xA413_69DB_BEDF_CB7B,
        semantic: "engine scalar: if word[420]!=0 -> 0; v=(float)i32[464]; if v>0 v*=(1-(f56c+f574)*0.5*0.25); if byte1109 && |f43c|>0: when f500 and v have opposite signs v*=max(0.85-0.0056*|f43c|,0.55); else if i1084 in (13.4,26.7] check i1280>0.15&v>0 or f500<-0.15&v<0, if i1084>26.7 check i1280>0.05&v>0 or f500<-0.05&v<0 -> if |f500|*2<1 v*=that; if |f43c|>40 v/=clamp(|f43c|*0.015,1.0,1.5); v*=1/128; v*=rpm*1.5/360; clamp [-1,1]",
        test: "r632km_5014e0_engine_scalar",
    },
    R632KmFn {
        name: "sub_41B400",
        ea: 0x0041_B400,
        size: 717,
        sha256: "f3b309fa5e25d319a7e2a1a984dfd2f3cd00cc1c8cdaabd6df9bcf159e9c2767",
        fnv64: 0x268D_44B4_BD29_6F37,
        semantic: "ring-tracking target: dir = (7C4CF0 != (byte[1449]&2)) ? -1 : 1; step=max(2*|(int)(f[2072]-41C590(a2,byte[1450]&1))|,4); forward distance from a1[248] to 41B2D0(a1) modulo 65A9D0; if distance>=step step by dir with wrap; probe 41C550 until free; row = 64F1A4 + 84*idx; out[0..3] = row[0..3] + a1[164..172]*41C590 - a1[8..16]",
        test: "r632km_41b400_ring_target",
    },
    R632KmFn {
        name: "sub_4CF750",
        ea: 0x004C_F750,
        size: 723,
        sha256: "84156d4f14e7affe8e4807e583ee2f26567366533b345e5e4140df86e490bddf",
        fnv64: 0x5C70_B348_6131_4F3D,
        semantic: "race UI frame: rec=43C660(a1[4]); if rec[645]!=0 -> (7C4CA0==2 ? 4CFBE0 : 0), return 1; if 7C4BF4==3 scan i<661A64: 810A7C[i]!=0 && 810ABC[80*v8+10*i]==7 -> 4D8050; if *4CEE80!=0: v9=7C4CEC; for j<8: eta=[661AC8[j]+556]+1 < v9 && kind=[+684]!=4 -> v9=eta; v2 = now>=limit ? max(deadline-now,0) : deadline-limit; spec 4D4E80(v2,0xFF808080); pulse when 7C4CA0!=0 && 0<v2<640 && v2%64<3; 4D6BF0(7C4CB0?7C4CA8:0,13); 87F364[20*rec[434]]==0 -> 4D6E40",
        test: "r632km_4cf750_race_frame",
    },
    R632KmFn {
        name: "sub_51E990",
        ea: 0x0051_E990,
        size: 724,
        sha256: "a69708892531dc2eb1f6d3c0ed9f52707d75262144f8c205de2666794e2107ec",
        fnv64: 0x8A94_73D4_37EA_D7A2,
        semantic: "dial layout: 519FA0(853A90)->v4; if 853B6C==0: 51E530(+36,40,392,568,0x3F10063F) + four 51DC70 quads (428/432/44 bounds, colour 0x20000000 or 0x20FFFFFF); four 51E420 UV quads: (8,32,20) u 134..178 v 360..426; (8,32,548) u 178..192; (8,32,40) u 193..262; (14,20,20) u 132..172 v 430..470 when 853B6C!=0 else v 472..512; each in 1/512 units, texture 7CB094; return 428*v4/640",
        test: "r632km_51e990_dial_layout",
    },
    R632KmFn {
        name: "sub_56A178",
        ea: 0x0056_A178,
        size: 728,
        sha256: "b185c5a904f1fa531914881333068df1e7412d513cd087e0a6a6cf752814fcdb",
        fnv64: 0xB67D_0C90_F01A_9941,
        semantic: "scanf numeric core: skip chars with IsTable[c+1]&2; flags&2 -> return 0; decrement count; sign '+/-'; require IsTable[c+1]&0x20 or '.'; digit run (flags&0x10 accumulates hi word); '.' run requires digit first when no leading digits; exponent e/E (unless flags&0x10) optional sign then digit run else count=0; unget final char; return count (whitespace skipped count added, sign not counted); flags&1 assign, flags&0x10 integer, flags&0x20/0x40 double, flags&4 8-byte store",
        test: "r632km_56a178_number_scan",
    },
    R632KmFn {
        name: "sub_4CE1A0",
        ea: 0x004C_E1A0,
        size: 730,
        sha256: "735db1abef9aee26ddf5333e107a4b2aaf5a083ded4b8c983c242d16b4eaa957",
        fnv64: 0xFBF6_BF55_BCA6_CF01,
        semantic: "dial texture-node list: mode=7C8580; flags= mode==1 ? 67 : 66; if 7C8590==0 flags|=8; if 442760()==2 flags|=8; if mode!=0 and 828FD8+10816-828FD0 <= 828FD4: for i<12, j<12: base=7C9B40+416*i+32*j; if (b[52]&b[20]&b[436]&b[468])==0 emit 64-byte node (ptr+64, flags, base+0/416/448/32, 7C85AC); cursor=(828FD8+64*n+31)&~31; last node next=0; 510B20; overflow check",
        test: "r632km_4ce1a0_texture_nodes",
    },
    R632KmFn {
        name: "sub_4B3F30",
        ea: 0x004B_3F30,
        size: 734,
        sha256: "72d5ab7783b500a7851865a13d54d9a9a4186618a5f9e8de0fa8b188d6b56881",
        fnv64: 0x2E3D_9917_4C30_C0C8,
        semantic: "bar pulse: 4B3A20(a2,a5,a4,out,...); hi digit at a2+a5*64+2606 (else 0), shift digit at +2605 (else 5); n=1<<shift; phase=((3*hi + (9E6D54>>1)) % n)/n*2; if phase>1 phase=2-phase; char +2603=='O'(79) with mask&0xC0: alpha=max(0.25,phase)*1.5*a8, byte=clamp((int)(phase*255)); else alpha=max(0.25,1-phase)*1.5*a8, byte=clamp((int)((1-phase)*255)); src=0xFF000000|a7, colour=byte-modulate(src,a6); 4B3560 then 510AB0/510A70",
        test: "r632km_4b3f30_bar_pulse",
    },
    R632KmFn {
        name: "sub_47E4C0",
        ea: 0x0047_E4C0,
        size: 738,
        sha256: "92cd6a99e7bae99120c50a8c22321f74a6e77e2dd200db15e82e2107d0688786",
        fnv64: 0xBABB_14F2_8F50_19DA,
        semantic: "text/shadow layout: if 7C3CC4==0 return; v8=(68C824>>16)*a4+result+1, v9=a3*((i16*)&68C824)[1]+a2+1; if (7C8287C0&1)==0 and 4EC810()!=0 and overlap [v8,v8+a4)x[v9,v9+a3) with (821B30,821B34) -> 68C830=1; if 68C834>3 reset + 47DC20(1); if 68C838!=0 return 47DDF0; y=v8; if 68C820>10 || flags&9 -> y=v8 else 30*(10-68C820)+v8; if 68C820<15 && 7C3CC0==0 && flags&9==0: rows=6 (n<=10) else 6-(n-10); row i at 25*i+y+1+rows; 536110(-1,v8)",
        test: "r632km_47e4c0_text_shadow",
    },
    R632KmFn {
        name: "sub_44B0F0",
        ea: 0x0044_B0F0,
        size: 740,
        sha256: "e14863b0d89c4809f90046714cd7e12a75bc21151bd1cc76895d714dd957c7bc",
        fnv64: 0x1651_306C_72EF_27D9,
        semantic: "dual channel HUD meter: chA bytes 2560/2561: both -> (f2492+f2496)*0.5*10, 448540(a1,2,6,8,b2560,val,0); only first -> f2492*10; only second -> f2496*10; none && 2564 -> 448540(a1,3,6,8,0,0,0); state2564. chB bytes 2562/2563: both -> (f2500+f2504)*0.5*10 arg=b2563; first only -> kind4 arg b2562; second only -> kind4 arg b2563; none && 2565 -> kind5; state2565. 593221=0.5, 593225=10.0",
        test: "r632km_44b0f0_meter_channels",
    },
];

pub const R632KM_TOTAL_BYTES: u32 = 8663;

/// `sub_51E990` entry hook in `pause`: bytes `e9 6f 3a d1 0b` (E9 rel32).
pub const R632KM_51E990_PAUSE_HEAD: [u8; 5] = [0xE9, 0x6F, 0x3A, 0xD1, 0x0B];
pub const R632KM_51E990_PAUSE_SHA256: &str =
    "74447309410b22cd776e2285aa334dc65315a8321ce5c9147f04cef97dd40aa8";
pub const R632KM_51E990_PAUSE_FNV64: u64 = 0xAF4D_319D_40AB_E8D7;
/// Raw (un-normalised) bodies equal to `R632KM_FUNCS[6].sha256`: the six non-pause dumps.
pub const R632KM_51E990_RAW_PINNED_DUMPS: u8 = 6;
/// Bytes `[5..724]` of the pause body; equal to bytes `[5..724]` of the canonical body.
pub const R632KM_51E990_BODY_SUFFIX_SHA256: &str =
    "52830f71c09ebf7975326dddcf6405744055535bc8a08ac2161e8b856ba6b0ba";
pub const R632KM_51E990_BODY_SUFFIX_FNV64: u64 = 0xE6A9_7C43_DA24_7CDB;
/// All seven dumps pin the same body once the pause entry hook is removed.
pub const R632KM_51E990_NORMALIZED_DUMPS: u8 = 7;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R632KM_DUMPS)
// ---------------------------------------------------------------------------

pub type R632KmObs = crate::common::ObsRow;

pub const R632KM_U32_OBS: &[R632KmObs] = &[
    R632KmObs {
        label: "9EECBC",
        ea: 0x009EECBC,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECAC",
        ea: 0x009EECAC,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECB8",
        ea: 0x009EECB8,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EEC98",
        ea: 0x009EEC98,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECCC",
        ea: 0x009EECCC,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EEC9C",
        ea: 0x009EEC9C,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECD0",
        ea: 0x009EECD0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECDC",
        ea: 0x009EECDC,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECE8",
        ea: 0x009EECE8,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECF0",
        ea: 0x009EECF0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECEC",
        ea: 0x009EECEC,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECF4",
        ea: 0x009EECF4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECD8",
        ea: 0x009EECD8,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECFC",
        ea: 0x009EECFC,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECC0",
        ea: 0x009EECC0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EED00",
        ea: 0x009EED00,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECD4",
        ea: 0x009EECD4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EED04",
        ea: 0x009EED04,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "9EECF8",
        ea: 0x009EECF8,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "7C4BEC",
        ea: 0x007C4BEC,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "59EDD6",
        ea: 0x0059EDD6,
        vals: [
            0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000,
        ],
    },
    R632KmObs {
        label: "65A9D0",
        ea: 0x0065A9D0,
        vals: [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0x0, 0x43F],
    },
    R632KmObs {
        label: "7C4CF0",
        ea: 0x007C4CF0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "59BD28",
        ea: 0x0059BD28,
        vals: [
            0x3BB78034, 0x3BB78034, 0x3BB78034, 0x3BB78034, 0x3BB78034, 0x3BB78034, 0x3BB78034,
        ],
    },
    R632KmObs {
        label: "59BD2C",
        ea: 0x0059BD2C,
        vals: [
            0x3F59999A, 0x3F59999A, 0x3F59999A, 0x3F59999A, 0x3F59999A, 0x3F59999A, 0x3F59999A,
        ],
    },
    R632KmObs {
        label: "59BD30",
        ea: 0x0059BD30,
        vals: [
            0x3F0CCCCD, 0x3F0CCCCD, 0x3F0CCCCD, 0x3F0CCCCD, 0x3F0CCCCD, 0x3F0CCCCD, 0x3F0CCCCD,
        ],
    },
    R632KmObs {
        label: "59BD34",
        ea: 0x0059BD34,
        vals: [
            0xBD4CCCCD, 0xBD4CCCCD, 0xBD4CCCCD, 0xBD4CCCCD, 0xBD4CCCCD, 0xBD4CCCCD, 0xBD4CCCCD,
        ],
    },
    R632KmObs {
        label: "59BD38",
        ea: 0x0059BD38,
        vals: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R632KmObs {
        label: "59BD48",
        ea: 0x0059BD48,
        vals: [
            0x42200000, 0x42200000, 0x42200000, 0x42200000, 0x42200000, 0x42200000, 0x42200000,
        ],
    },
    R632KmObs {
        label: "59BD58",
        ea: 0x0059BD58,
        vals: [
            0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000, 0x3FC00000,
        ],
    },
    R632KmObs {
        label: "59BD5C",
        ea: 0x0059BD5C,
        vals: [
            0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000, 0x3C000000,
        ],
    },
    R632KmObs {
        label: "59BD60",
        ea: 0x0059BD60,
        vals: [
            0x3B360B61, 0x3B360B61, 0x3B360B61, 0x3B360B61, 0x3B360B61, 0x3B360B61, 0x3B360B61,
        ],
    },
    R632KmObs {
        label: "59BD64",
        ea: 0x0059BD64,
        vals: [
            0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000, 0xBF800000,
        ],
    },
    R632KmObs {
        label: "64F1A4",
        ea: 0x0064F1A4,
        vals: [
            0x5C3702C, 0x32A702C, 0x335702C, 0x32C702C, 0x32A702C, 0x0, 0x322702C,
        ],
    },
    R632KmObs {
        label: "7C4CA0",
        ea: 0x007C4CA0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "7C4BF4",
        ea: 0x007C4BF4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "661A64",
        ea: 0x00661A64,
        vals: [0x8, 0x8, 0x8, 0x8, 0x8, 0x0, 0x8],
    },
    R632KmObs {
        label: "7C4CEC",
        ea: 0x007C4CEC,
        vals: [0x2, 0x2, 0x2, 0x2, 0x2, 0x2, 0x2],
    },
    R632KmObs {
        label: "853B5C",
        ea: 0x00853B5C,
        vals: [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0x0, 0x1D6],
    },
    R632KmObs {
        label: "853B60",
        ea: 0x00853B60,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "853B64",
        ea: 0x00853B64,
        vals: [0x200, 0x200, 0x200, 0x200, 0x200, 0x0, 0x200],
    },
    R632KmObs {
        label: "7C4CB0",
        ea: 0x007C4CB0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "7C4CA8",
        ea: 0x007C4CA8,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "87F364",
        ea: 0x0087F364,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "810A7C",
        ea: 0x00810A7C,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "810ABC",
        ea: 0x00810ABC,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "661AC8[0]",
        ea: 0x00661AC8,
        vals: [
            0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x0, 0x661D98,
        ],
    },
    R632KmObs {
        label: "661AC8[1]",
        ea: 0x00661ACC,
        vals: [
            0x66286C, 0x66286C, 0x66286C, 0x66286C, 0x66286C, 0x0, 0x66286C,
        ],
    },
    R632KmObs {
        label: "661AC8[2]",
        ea: 0x00661AD0,
        vals: [
            0x663340, 0x663340, 0x663340, 0x663340, 0x663340, 0x0, 0x663340,
        ],
    },
    R632KmObs {
        label: "661AC8[3]",
        ea: 0x00661AD4,
        vals: [
            0x663E14, 0x663E14, 0x663E14, 0x663E14, 0x663E14, 0x0, 0x663E14,
        ],
    },
    R632KmObs {
        label: "661AC8[4]",
        ea: 0x00661AD8,
        vals: [
            0x6648E8, 0x6648E8, 0x6648E8, 0x6648E8, 0x6648E8, 0x0, 0x6648E8,
        ],
    },
    R632KmObs {
        label: "661AC8[5]",
        ea: 0x00661ADC,
        vals: [
            0x6653BC, 0x6653BC, 0x6653BC, 0x6653BC, 0x6653BC, 0x0, 0x6653BC,
        ],
    },
    R632KmObs {
        label: "661AC8[6]",
        ea: 0x00661AE0,
        vals: [
            0x665E90, 0x665E90, 0x665E90, 0x665E90, 0x665E90, 0x0, 0x665E90,
        ],
    },
    R632KmObs {
        label: "661AC8[7]",
        ea: 0x00661AE4,
        vals: [
            0x666964, 0x666964, 0x666964, 0x666964, 0x666964, 0x0, 0x666964,
        ],
    },
    R632KmObs {
        label: "661D98+556",
        ea: 0x00661FC4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "661D98+684",
        ea: 0x00662044,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "853A90",
        ea: 0x00853A90,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "853B6C",
        ea: 0x00853B6C,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "8554A4",
        ea: 0x008554A4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "7CB094",
        ea: 0x007CB094,
        vals: [0x10DC, 0x10DC, 0x10DC, 0x10DC, 0x10DC, 0x0, 0x10DC],
    },
    R632KmObs {
        label: "IsTable+0x0",
        ea: 0x005C4180,
        vals: [
            0x1010100, 0x1010100, 0x1010100, 0x1010100, 0x1010100, 0x1010100, 0x1010100,
        ],
    },
    R632KmObs {
        label: "IsTable+0x10",
        ea: 0x005C4190,
        vals: [
            0x1010101, 0x1010101, 0x1010101, 0x1010101, 0x1010101, 0x1010101, 0x1010101,
        ],
    },
    R632KmObs {
        label: "IsTable+0x20",
        ea: 0x005C41A0,
        vals: [
            0xC0C0A01, 0xC0C0A01, 0xC0C0A01, 0xC0C0A01, 0xC0C0A01, 0xC0C0A01, 0xC0C0A01,
        ],
    },
    R632KmObs {
        label: "IsTable+0x30",
        ea: 0x005C41B0,
        vals: [
            0x3838380C, 0x3838380C, 0x3838380C, 0x3838380C, 0x3838380C, 0x3838380C, 0x3838380C,
        ],
    },
    R632KmObs {
        label: "IsTable+0x40",
        ea: 0x005C41C0,
        vals: [
            0x58580C0C, 0x58580C0C, 0x58580C0C, 0x58580C0C, 0x58580C0C, 0x58580C0C, 0x58580C0C,
        ],
    },
    R632KmObs {
        label: "IsTable+0x50",
        ea: 0x005C41D0,
        vals: [
            0x48484848, 0x48484848, 0x48484848, 0x48484848, 0x48484848, 0x48484848, 0x48484848,
        ],
    },
    R632KmObs {
        label: "7C8580",
        ea: 0x007C8580,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1],
    },
    R632KmObs {
        label: "7C8590",
        ea: 0x007C8590,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1],
    },
    R632KmObs {
        label: "7C85C0",
        ea: 0x007C85C0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "828FD8",
        ea: 0x00828FD8,
        vals: [
            0x53DDCA0, 0x2A4FD40, 0x2ACCE80, 0x2A6D940, 0x2A4DEE0, 0x2A11A20, 0x29B3620,
        ],
    },
    R632KmObs {
        label: "828FD0",
        ea: 0x00828FD0,
        vals: [
            0x53A1A10, 0x2A11A10, 0x2AC1A10, 0x2A31A10, 0x2A11A10, 0x2A11A10, 0x2991A10,
        ],
    },
    R632KmObs {
        label: "828FD4",
        ea: 0x00828FD4,
        vals: [
            0x7FFF9C, 0x7FFF9C, 0x7FFF9C, 0x7FFF9C, 0x7FFF9C, 0x7FFF9C, 0x7FFF9C,
        ],
    },
    R632KmObs {
        label: "7C8598",
        ea: 0x007C8598,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "7C85A4",
        ea: 0x007C85A4,
        vals: [
            0x342F4D35, 0x3412230D, 0x3412C39D, 0x3451CC25, 0x34535D8D, 0x0, 0x3413642D,
        ],
    },
    R632KmObs {
        label: "7C85A8",
        ea: 0x007C85A8,
        vals: [
            0x3F56A830, 0x3F32F1DA, 0x3F33B676, 0x3B449BA6, 0x3C2C0832, 0x0, 0x3F347B12,
        ],
    },
    R632KmObs {
        label: "9E6D54",
        ea: 0x009E6D54,
        vals: [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650],
    },
    R632KmObs {
        label: "5987EA",
        ea: 0x005987EA,
        vals: [
            0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000, 0x40000000,
        ],
    },
    R632KmObs {
        label: "5987FA",
        ea: 0x005987FA,
        vals: [
            0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000, 0x3E800000,
        ],
    },
    R632KmObs {
        label: "59880A",
        ea: 0x0059880A,
        vals: [
            0x437F0000, 0x437F0000, 0x437F0000, 0x437F0000, 0x437F0000, 0x437F0000, 0x437F0000,
        ],
    },
    R632KmObs {
        label: "7C3CC4",
        ea: 0x007C3CC4,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "8287C0",
        ea: 0x008287C0,
        vals: [0x8, 0x8, 0x8, 0x8, 0x8, 0x8, 0x8],
    },
    R632KmObs {
        label: "821B30",
        ea: 0x00821B30,
        vals: [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38],
    },
    R632KmObs {
        label: "821B34",
        ea: 0x00821B34,
        vals: [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67],
    },
    R632KmObs {
        label: "68C830",
        ea: 0x0068C830,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "68C834",
        ea: 0x0068C834,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "68C838",
        ea: 0x0068C838,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "68C820",
        ea: 0x0068C820,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "7C3CC0",
        ea: 0x007C3CC0,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "7C3C10",
        ea: 0x007C3C10,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "68C824",
        ea: 0x0068C824,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    },
    R632KmObs {
        label: "593221",
        ea: 0x00593221,
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R632KmObs {
        label: "593225",
        ea: 0x00593225,
        vals: [
            0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000,
        ],
    },
];

pub struct R632KmU64Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u64; 7],
}

pub const R632KM_U64_OBS: &[R632KmU64Obs] = &[
    R632KmU64Obs {
        label: "59BD18",
        ea: 0x0059BD18,
        vals: [
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
            0x3FE0000000000000,
        ],
    },
    R632KmU64Obs {
        label: "59BD20",
        ea: 0x0059BD20,
        vals: [
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
            0x3FD0000000000000,
        ],
    },
    R632KmU64Obs {
        label: "59BD40",
        ea: 0x0059BD40,
        vals: [
            0xBFC3333333333333,
            0xBFC3333333333333,
            0xBFC3333333333333,
            0xBFC3333333333333,
            0xBFC3333333333333,
            0xBFC3333333333333,
            0xBFC3333333333333,
        ],
    },
    R632KmU64Obs {
        label: "59BD50",
        ea: 0x0059BD50,
        vals: [
            0x3F8EB851EB851EB8,
            0x3F8EB851EB851EB8,
            0x3F8EB851EB851EB8,
            0x3F8EB851EB851EB8,
            0x3F8EB851EB851EB8,
            0x3F8EB851EB851EB8,
            0x3F8EB851EB851EB8,
        ],
    },
    R632KmU64Obs {
        label: "5987F2",
        ea: 0x005987F2,
        vals: [
            0x4000000000000000,
            0x4000000000000000,
            0x4000000000000000,
            0x4000000000000000,
            0x4000000000000000,
            0x4000000000000000,
            0x4000000000000000,
        ],
    },
    R632KmU64Obs {
        label: "598802",
        ea: 0x00598802,
        vals: [
            0x3FF8000000000000,
            0x3FF8000000000000,
            0x3FF8000000000000,
            0x3FF8000000000000,
            0x3FF8000000000000,
            0x3FF8000000000000,
            0x3FF8000000000000,
        ],
    },
    R632KmU64Obs {
        label: "598812",
        ea: 0x00598812,
        vals: [
            0x406FE00000000000,
            0x406FE00000000000,
            0x406FE00000000000,
            0x406FE00000000000,
            0x406FE00000000000,
            0x406FE00000000000,
            0x406FE00000000000,
        ],
    },
];

// ---------------------------------------------------------------------------
// sub_55F9E0 -- periodic span scan (all 19 snapshot globals are zero in the dumps)
// ---------------------------------------------------------------------------

pub const R632KM_55F9E0_SLOT_MUL: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Km55f9e0Span {
    pub lo: i32,
    pub hi: i32,
    pub cursor: i32,
    pub base: i32,
}

/// `a1 != 0` reloads `(lo, hi, cursor, base)` from `9EECAC`, `9EECB8 - 1`, `0`, `9EEC98`.
pub fn r632km_55f9e0_span(
    a1: i32,
    ac: i32,
    b8: i32,
    c98: i32,
    cur: R632Km55f9e0Span,
) -> R632Km55f9e0Span {
    if a1 != 0 {
        R632Km55f9e0Span {
            lo: ac,
            hi: b8 - 1,
            cursor: 0,
            base: c98,
        }
    } else {
        cur
    }
}

pub fn r632km_55f9e0_forward_ok(lo: i32, hi: i32) -> bool {
    lo <= hi
}

pub fn r632km_55f9e0_rewind_ok(lo: i32, cursor: i32) -> bool {
    lo - 1 >= cursor
}

/// Next `v4` inside the forward loop: `2 * dword_9EECBC + v4`.
pub fn r632km_55f9e0_next_v4(v4: i32, stride: i32) -> i32 {
    R632KM_55F9E0_SLOT_MUL * stride + v4
}

/// Forward row deltas `(y += v4, x += stride, x4 += 4 * stride)`.
pub fn r632km_55f9e0_forward_deltas(v4: i32, stride: i32) -> (i32, i32, i32) {
    (v4, stride, 4 * stride)
}

/// Backward row decrement: `v4 -= 2 * stride`.
pub fn r632km_55f9e0_rewind_v4(v4: i32, stride: i32) -> i32 {
    v4 - R632KM_55F9E0_SLOT_MUL * stride
}

/// The state copy after the forward loop: `base - v1` and `x4 - 4 * stride`.
pub fn r632km_55f9e0_rewind_base(base: i32, stride: i32) -> i32 {
    base - R632KM_55F9E0_SLOT_MUL * stride
}

// ---------------------------------------------------------------------------
// sub_423830 -- state-window blip planner
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R632Km423830Fire {
    None,
    Rolled,
    Fixed64,
    Blip,
}

/// True when the `166/167` pre-blip fires: `[a1+472] == 10 && word[a1+320] != 0`.
pub fn r632km_423830_special_clock(state: i32, field472: i32, word320: u16) -> bool {
    (state == 166 || state == 167) && field472 == 10 && word320 != 0
}

/// `state 11/12 && [a1+1476] <= 4` opens the tail call window.
pub fn r632km_423830_tail_open(state: i32, field1476: i32) -> bool {
    (state == 11 || state == 12) && field1476 <= 4
}

/// Classify one `rand()` draw `r` (raw 32-bit) for the state windows of the body.
pub fn r632km_423830_fire(state: i32, r: u32) -> R632Km423830Fire {
    if (1033..=1100).contains(&state) {
        if r % 4000 > 3990 {
            return R632Km423830Fire::Rolled;
        }
    } else if state > 200 && state < 315 {
        if r % 5000 > 4950 {
            return R632Km423830Fire::Fixed64;
        }
    } else if (state > 360 && state < 445) || (state > 853 && state < 950) {
        if r % 5000 > 4990 {
            return R632Km423830Fire::Fixed64;
        }
    } else if state == 11 || state == 12 {
        if r % 5000 > 4900 {
            return R632Km423830Fire::Blip;
        }
    }
    R632Km423830Fire::None
}

/// `(rand & 0x1F) + 64` -> 64..=95.
pub fn r632km_423830_rolled_pitch(r: u32) -> u32 {
    (r & 0x1F) + 64
}

/// Tail blip: `rand % 0x50` -> 0..=79.
pub fn r632km_423830_blip_pitch(r: u32) -> u32 {
    r % 0x50
}

// ---------------------------------------------------------------------------
// sub_524CB0 -- HUD needle state builder
// ---------------------------------------------------------------------------

pub const R632KM_524CB0_TEXTURE_SCALE: f32 = 65_536.0;
pub const R632KM_524CB0_WORD_PERIOD_ADDR: u32 = 0x0065_A9D0;
pub const R632KM_524CB0_FLAG_MASK_KNOWN: u16 = 0x1FFF;

/// `(int)(v * 65536.0) >> 2` for the four transformed coordinates.
pub fn r632km_524cb0_fixed(v: f32) -> i32 {
    ((v * R632KM_524CB0_TEXTURE_SCALE) as i32) >> 2
}

/// Flag word at `+31`: bits 0..12 as assembled by the 524CB0 body.
#[allow(clippy::too_many_arguments)]
pub fn r632km_524cb0_flags(
    byte1110: u8,
    v2568: i32,
    word1524: u16,
    byte1105: u8,
    v1296: i32,
    v1300: i32,
    byte1107: u8,
    v1136: i32,
    word420: u16,
) -> u16 {
    let mut f: u16 = 0;
    f |= (byte1110 & 1) as u16;
    if v2568 >= 64 {
        f |= 1 << 1;
    }
    f |= ((word1524 & 3) << 2) as u16;
    if byte1105 != 0 {
        f |= 1 << 4;
    }
    if v1296 > 1_036_831_949 {
        f |= 1 << 5;
    }
    if v1300 > 1_036_831_949 {
        f |= 1 << 6;
    }
    f |= ((byte1107 & 0x0F) as u16) << 7;
    if v1136 != 0 {
        f |= 1 << 11;
    }
    if word420 != 0 {
        f |= 1 << 12;
    }
    f
}

/// `[a2+508] - [a2+512]` clamped to `[-10, 10]`.
pub fn r632km_524cb0_diff(d508: i32, d512: i32) -> i32 {
    let v = d508 - d512;
    if v > 10 {
        10
    } else if v < -10 {
        -10
    } else {
        v
    }
}

/// `word[a1+29] = period * diff + (7C4CF0 ? period - word248 : word248)` (i16 store).
pub fn r632km_524cb0_needle_angle(diff: i32, word248: i32, alt_zero: bool, period: i32) -> i16 {
    let base = period.wrapping_mul(diff);
    let add = if alt_zero { period - word248 } else { word248 };
    base.wrapping_add(add) as i16
}

// ---------------------------------------------------------------------------
// sub_5014E0 -- engine scalar
// ---------------------------------------------------------------------------

pub fn r632km_5014e0_center(i464: i32, f56c: f32, f574: f32) -> f32 {
    let mut v = i464 as f32;
    if v > 0.0 {
        let factor = 1.0 - ((f56c as f64 + f574 as f64) * 0.5 * 0.25);
        v = (v as f64 * factor) as f32;
    }
    v
}

/// Full scalar pipeline: `[a1+420]` gate, `[a1+464]` input, `[a1+56C]/[a1+574]`
/// blend, `[a1+1109]` / `[a1+43C]` / `[a1+500]` / `[a1+1084]` / `[a1+1280]`
/// branches, then `x/128 * rpm*1.5/360` clamped to `[-1, 1]`.
#[allow(clippy::too_many_arguments)]
pub fn r632km_5014e0_value(
    word420: u16,
    i464: i32,
    f56c: f32,
    f574: f32,
    byte1109: u8,
    f43c: f32,
    f500: f32,
    i1084_bits: i32,
    i1280_bits: i32,
    rpm: f32,
) -> f32 {
    if word420 != 0 {
        return 0.0;
    }
    let mut v = r632km_5014e0_center(i464, f56c, f574);
    let x = f43c.abs();
    if byte1109 != 0 && x > 0.0 {
        if (f500 < 0.0 && v > 0.0) || (f500 > 0.0 && v < 0.0) {
            let k = (0.85 - x * 0.0056).max(0.55);
            v *= k;
        }
    } else {
        let mut hit = false;
        if i1084_bits <= 1_104_517_530 {
            if i1084_bits > 1_096_181_350 {
                if i1280_bits > 1_041_865_114 && v > 0.0 {
                    hit = true;
                }
                if f500 < -0.15 && v < 0.0 {
                    hit = true;
                }
            }
        } else {
            if i1280_bits > 1_028_443_341 && v > 0.0 {
                hit = true;
            }
            if f500 < -0.05 && v < 0.0 {
                hit = true;
            }
        }
        if hit {
            let k = f500.abs() * 2.0;
            if k < 1.0 {
                v *= k;
            }
        }
    }
    if x > 40.0 {
        let k = (x * 0.015).clamp(1.0, 1.5);
        v /= k;
    }
    v *= 0.0078125;
    v *= rpm * 1.5 * 0.002_777_778;
    v.clamp(-1.0, 1.0)
}

// ---------------------------------------------------------------------------
// sub_41B400 -- ring-tracking target
// ---------------------------------------------------------------------------

pub fn r632km_41b400_direction(gate_7c4cf0: u32, byte1449: u8) -> i32 {
    if gate_7c4cf0 != ((byte1449 & 2) != 0) as u32 {
        -1
    } else {
        1
    }
}

/// `v34 = max(2 * |(int)(f2072 - pulled)|, 4)`.
pub fn r632km_41b400_step(f2072: f32, pulled: f32) -> i32 {
    let diff = (f2072 - pulled) as i32;
    let step = 2 * diff.abs();
    if step < 4 {
        4
    } else {
        step
    }
}

/// Forward ring distance from `state` to `cur` on a ring of size `lap`.
pub fn r632km_41b400_forward(cur: i32, state: i32, lap: i32) -> i32 {
    if state > 0 {
        if cur - state >= 0 {
            cur - state
        } else {
            lap + cur - state
        }
    } else if cur - state < lap {
        cur - state
    } else {
        cur - state - lap
    }
}

/// `state + delta` wrapped once into `[0, lap)`.
pub fn r632km_41b400_wrap_add(state: i32, delta: i32, lap: i32) -> i32 {
    if delta < 0 {
        if state + delta >= 0 {
            state + delta
        } else {
            lap + state + delta
        }
    } else if state + delta < lap {
        state + delta
    } else {
        state + delta - lap
    }
}

/// Probe forward (`dir` = +1/-1) while `blocked` holds; returns the free slot.
pub fn r632km_41b400_probe(slot: i32, dir: i32, lap: i32, blocked: &[bool]) -> i32 {
    let mut s = slot;
    let mut guard = 0;
    while blocked.get(s as usize).copied().unwrap_or(false) && guard <= lap {
        s = r632km_41b400_wrap_add(s, dir, lap);
        guard += 1;
    }
    s
}

/// `out[i] = entry[i] + add[i] * scale - origin[i]`.
pub fn r632km_41b400_target(
    entry: [f32; 3],
    add: [f32; 3],
    origin: [f32; 3],
    scale: f32,
) -> [f32; 3] {
    [
        entry[0] + add[0] * scale - origin[0],
        entry[1] + add[1] * scale - origin[1],
        entry[2] + add[2] * scale - origin[2],
    ]
}

// ---------------------------------------------------------------------------
// sub_4CF750 -- race UI frame dispatcher
// ---------------------------------------------------------------------------

pub const R632KM_4CF750_BAR_COLOR: u32 = 0xFF80_8080;

/// `v2 = now >= limit ? max(deadline - now, 0) : deadline - limit`.
pub fn r632km_4cf750_span_ahead(now: i32, deadline: i32, limit: i32) -> i32 {
    if now >= limit {
        let v = deadline - now;
        if v < 0 {
            0
        } else {
            v
        }
    } else {
        deadline - limit
    }
}

/// `v9 = min(limit, eta + 1)` over entries whose kind is not 4.
pub fn r632km_4cf750_eta_min(limit: i32, etas: &[i32], kinds: &[i32]) -> i32 {
    let mut v = limit;
    for (i, eta) in etas.iter().enumerate() {
        let kind = kinds.get(i).copied().unwrap_or(0);
        if eta + 1 < v && kind != 4 {
            v = eta + 1;
        }
    }
    v
}

/// `7C4CA0 != 0 && 0 < v2 < 640 && v2 % 64 < 3`.
pub fn r632km_4cf750_pulse(flag_7c4ca0: u32, v2: i32) -> bool {
    flag_7c4ca0 != 0 && v2 > 0 && v2 < 640 && v2 % 64 < 3
}

/// The per-vehicle grid `810ABC[80 * v8 + 10 * i]` compares to 7.
pub fn r632km_4cf750_kind_is_7(kind: u32) -> bool {
    kind == 7
}

// ---------------------------------------------------------------------------
// sub_51E990 -- dial quad layout (row is partial because of the pause hook)
// ---------------------------------------------------------------------------

/// UV rectangle in units of 1/512 (so every dumped layout constant is exact).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R632Km51e990Quad {
    pub arg0: i32,
    pub arg1: i32,
    pub arg2: i32,
    pub u0: u16,
    pub v0: u16,
    pub u1: u16,
    pub v1: u16,
}

pub const R632KM_51E990_MAIN_QUADS: [R632Km51e990Quad; 3] = [
    R632Km51e990Quad {
        arg0: 8,
        arg1: 32,
        arg2: 20,
        u0: 134,
        v0: 360,
        u1: 178,
        v1: 426,
    },
    R632Km51e990Quad {
        arg0: 8,
        arg1: 32,
        arg2: 548,
        u0: 178,
        v0: 360,
        u1: 192,
        v1: 426,
    },
    R632Km51e990Quad {
        arg0: 8,
        arg1: 32,
        arg2: 40,
        u0: 193,
        v0: 360,
        u1: 262,
        v1: 426,
    },
];

pub const R632KM_51E990_BADGE_QUAD: R632Km51e990Quad = R632Km51e990Quad {
    arg0: 14,
    arg1: 20,
    arg2: 20,
    u0: 132,
    v0: 430,
    u1: 172,
    v1: 470,
};

/// `u, v` pair of the badge quad: `(0.921875, 1.0)` when `853B6C == 0`, else
/// `(0.83984375, 0.91796875)` (same units of 1/512).
pub fn r632km_51e990_badge_v(range_853b6c: u32) -> (u16, u16) {
    if range_853b6c != 0 {
        (430, 470)
    } else {
        (472, 512)
    }
}

/// `853B6C == 0` builds the four geometry quads (51E530 + four 51DC70 calls).
pub fn r632km_51e990_build_geometry(range_853b6c: u32) -> bool {
    range_853b6c == 0
}

pub const R632KM_51E990_RETURN_NUM: i32 = 428;
pub const R632KM_51E990_RETURN_DEN: i32 = 640;

pub fn r632km_51e990_return(v4: i32) -> i32 {
    R632KM_51E990_RETURN_NUM * v4 / R632KM_51E990_RETURN_DEN
}

pub const R632KM_51E990_FILL_COLOR: u32 = 0x3F10_063F;
pub const R632KM_51E990_FRAME_COLOR: u32 = 0x20FF_FFFF;

// ---------------------------------------------------------------------------
// sub_56A178 -- scanf numeric core
// ---------------------------------------------------------------------------

#[inline]
pub fn r632km_56a178_is_space(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' || c == 0x0B || c == 0x0C
}

#[inline]
pub fn r632km_56a178_is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

/// Numeric scan core. Returns `(consumed, valid)`. `consumed` mimics the
/// `sub_56A178` return value: digits and separators counted from the integer
/// digit loop on, leading whitespace `i` added at the end, sign not counted.
pub fn r632km_56a178_scan(input: &[u8], integer_mode: bool) -> (u32, bool) {
    let len = input.len();
    let mut i = 0usize;
    while i < len && r632km_56a178_is_space(input[i]) {
        i += 1;
    }
    let skipped = i as u32;
    if i >= len {
        return (0, false);
    }
    let mut c = input[i];
    i += 1;
    if c == b'+' || c == b'-' {
        if i >= len {
            return (0, false);
        }
        c = input[i];
        i += 1;
    }
    if !r632km_56a178_is_digit(c) && c != b'.' {
        return (0, false);
    }
    let mut v3: u32 = 0;
    let mut leading_digits = false;
    if r632km_56a178_is_digit(c) {
        leading_digits = true;
        loop {
            v3 += 1;
            if i >= len {
                return (v3 + skipped, true);
            }
            c = input[i];
            i += 1;
            if !r632km_56a178_is_digit(c) {
                break;
            }
        }
    }
    if c == b'.' {
        if i >= len {
            return (v3 + skipped, v3 > 0);
        }
        c = input[i];
        i += 1;
        if !leading_digits && !r632km_56a178_is_digit(c) {
            return (0, false);
        }
        v3 += 1;
        loop {
            if !r632km_56a178_is_digit(c) {
                break;
            }
            v3 += 1;
            if i >= len {
                return (v3 + skipped, true);
            }
            c = input[i];
            i += 1;
        }
    }
    if !integer_mode && (c == b'e' || c == b'E') {
        v3 += 1;
        if i >= len {
            return (v3 + skipped, true);
        }
        c = input[i];
        i += 1;
        if c == b'+' || c == b'-' {
            v3 += 1;
            if i >= len {
                return (v3 + skipped, true);
            }
            c = input[i];
            i += 1;
        }
        if r632km_56a178_is_digit(c) {
            loop {
                v3 += 1;
                if i >= len {
                    return (v3 + skipped, true);
                }
                c = input[i];
                i += 1;
                if !r632km_56a178_is_digit(c) {
                    break;
                }
            }
        } else {
            v3 = 0;
        }
    }
    if v3 > 0 {
        (v3 + skipped, true)
    } else {
        (0, false)
    }
}

/// Integer-flag (0x10) accumulation of the `HIWORD(v30)` digit register.
pub fn r632km_56a178_int(input: &[u8]) -> Option<i32> {
    let mut i = 0usize;
    while i < input.len() && r632km_56a178_is_space(input[i]) {
        i += 1;
    }
    if i >= input.len() {
        return None;
    }
    let mut neg = false;
    if input[i] == b'+' || input[i] == b'-' {
        neg = input[i] == b'-';
        i += 1;
    }
    let start = i;
    let mut v: i32 = 0;
    while i < input.len() && r632km_56a178_is_digit(input[i]) {
        v = v.wrapping_mul(10).wrapping_add((input[i] - b'0') as i32);
        i += 1;
    }
    if i == start {
        return None;
    }
    Some(if neg { -v } else { v })
}

// ---------------------------------------------------------------------------
// sub_4CE1A0 -- dial texture-node list
// ---------------------------------------------------------------------------

pub const R632KM_4CE1A0_ROWS: i32 = 12;
pub const R632KM_4CE1A0_LAYER_BYTES: u32 = 416;
pub const R632KM_4CE1A0_CELL_BYTES: u32 = 32;
pub const R632KM_4CE1A0_NODE_BYTES: u32 = 64;
pub const R632KM_4CE1A0_POOL_BYTES: u32 = 10_816; // 169 * 64

#[inline]
pub fn r632km_4ce1a0_flags(mode_7c8580: u32, flag_7c8590: u32, mode_is_2: bool) -> u16 {
    let mut v: u16 = if mode_7c8580 == 1 { 67 } else { 66 };
    if flag_7c8590 == 0 {
        v |= 8;
    }
    if mode_is_2 {
        v |= 8;
    }
    v
}

/// Emit condition: `(b52 & b20 & b436 & b468) == 0`.
pub fn r632km_4ce1a0_emit(b20: u8, b52: u8, b436: u8, b468: u8) -> bool {
    (b52 & b20 & b436 & b468) == 0
}

/// First free-space gate: `cursor + 10816 - base <= limit` (wrapping u32 math).
pub fn r632km_4ce1a0_room(cursor: u32, base: u32, limit: u32) -> bool {
    cursor
        .wrapping_add(R632KM_4CE1A0_POOL_BYTES)
        .wrapping_sub(base)
        <= limit
}

/// `((cursor + 64 * count) + 31) & !31`.
pub fn r632km_4ce1a0_node_end(cursor: u32, count: u32) -> u32 {
    cursor
        .wrapping_add(count * R632KM_4CE1A0_NODE_BYTES)
        .wrapping_add(31)
        & !31u32
}

/// Overflow check after the cursor update: `next - base > limit`.
pub fn r632km_4ce1a0_overflow(next: u32, base: u32, limit: u32) -> bool {
    next.wrapping_sub(base) > limit
}

/// The six 32-byte cell field offsets (`52,20,436,468,0,416`) for cell `(i, j)`.
pub fn r632km_4ce1a0_cell_offsets(i: u32, j: u32) -> [u32; 6] {
    let base = R632KM_4CE1A0_LAYER_BYTES * i + R632KM_4CE1A0_CELL_BYTES * j;
    [
        base + 52,
        base + 20,
        base + 436,
        base + 468,
        base,
        base + 416,
    ]
}

// ---------------------------------------------------------------------------
// sub_4B3F30 -- bar pulse / colour modulate
// ---------------------------------------------------------------------------

pub const R632KM_4B3F30_PHASE_SHIFT: f32 = 0.25;
pub const R632KM_4B3F30_ALPHA_GAIN: f64 = 1.5;
pub const R632KM_4B3F30_CHANNEL_SCALE: f64 = 255.0;

#[inline]
pub fn r632km_4b3f30_digit(c: u8) -> Option<i32> {
    if c.is_ascii_digit() {
        Some((c - b'0') as i32)
    } else {
        None
    }
}

/// `v21` from the two config digits and `ticks = dword_9E6D54`.
pub fn r632km_4b3f30_phase(hi_digit: u8, shift_digit: u8, ticks: u32) -> f32 {
    let v9 = r632km_4b3f30_digit(hi_digit).unwrap_or(0);
    let shift = r632km_4b3f30_digit(shift_digit).unwrap_or(5);
    let n = 1i32 << shift;
    let v24 = 3 * v9;
    let v23 = (ticks >> 1) as i32;
    let v33 = (v24 + v23) % n;
    let mut v21 = (v33 as f64) / (n as f64) * 2.0;
    if v21 > 1.0 {
        v21 = 2.0 - v21;
    }
    v21 as f32
}

/// Alpha gain `v25`; `is_o` = char at +2603 is `'O'` with mask&0xC0.
pub fn r632km_4b3f30_alpha(phase: f32, is_o: bool, level: f32) -> f32 {
    let base = if is_o {
        phase.max(0.25)
    } else {
        (1.0 - phase).max(0.25)
    };
    (base as f64 * R632KM_4B3F30_ALPHA_GAIN * level as f64) as f32
}

/// Top colour byte `v14`: `clamp((int)(phase*255))` for `'O'`, else `(1-phase)*255`.
pub fn r632km_4b3f30_channel(phase: f32, is_o: bool) -> u8 {
    let raw = if is_o {
        (phase as f64) * R632KM_4B3F30_CHANNEL_SCALE
    } else {
        (1.0 - phase as f64) * R632KM_4B3F30_CHANNEL_SCALE
    };
    let iv = raw as i32;
    iv.clamp(0, 255) as u8
}

/// Per-byte modulation: `((a * (c & 0x00FF00FF)) >> 8) & 0x00FF00FF |
/// (a * ((c & 0xFF00FF00) >> 8)) & 0xFF00FF00`.
pub fn r632km_4b3f30_modulate(color: u32, a6: u8) -> u32 {
    let a = a6 as u32;
    let lo = ((a * (color & 0x00FF_00FF)) >> 8) & 0x00FF_00FF;
    let hi = (a * ((color & 0xFF00_FF00) >> 8)) & 0xFF00_FF00;
    lo | hi
}

// ---------------------------------------------------------------------------
// sub_47E4C0 -- text/shadow layout
// ---------------------------------------------------------------------------

#[inline]
pub fn r632km_47e4c0_gate(gate_7c3cc4: u32) -> bool {
    gate_7c3cc4 != 0
}

/// `v8 = hi16 * a4 + result + 1`, `v9 = a3 * slope16 + a2 + 1`.
pub fn r632km_47e4c0_origin(
    hi16: i16,
    slope16: i16,
    result: i32,
    a2: i32,
    a3: i32,
    a4: i32,
) -> (i32, i32) {
    (
        (hi16 as i32) * a4 + result + 1,
        a3 * (slope16 as i32) + a2 + 1,
    )
}

/// Overlap test against `(x821B30, x821B34)`; the body additionally needs
/// `(7C8287C0 & 1) == 0` and `sub_4EC810() != 0`.
pub fn r632km_47e4c0_overlap(v8: i32, a4: i32, v9: i32, a3: i32, x30: u32, x34: u32) -> bool {
    let x30 = x30 as i32;
    let x34 = x34 as i32;
    x30 > v8 && a4 + v8 > x30 && x34 > v9 && a3 + v9 > x34
}

/// `v12`: `v8` when `68C820 > 10` or flags bits 0/3 are set, else the 30-step ramp.
pub fn r632km_47e4c0_text_y(v8: i32, field_68c820: i32, flags_8287c0: u32) -> i32 {
    if field_68c820 > 10 || flags_8287c0 & 0x9 != 0 {
        v8
    } else {
        30 * (10 - field_68c820) + v8
    }
}

/// Number of shadow rows: 6 for n<=10, `6-(n-10)` for 11..=14, 0 from 15.
pub fn r632km_47e4c0_shadow_rows(field_68c820: i32) -> i32 {
    if field_68c820 >= 15 {
        0
    } else if field_68c820 <= 10 {
        6
    } else {
        6 - (field_68c820 - 10)
    }
}

/// Row i of the shadow block: `25 * i + y + 1 + rows`.
pub fn r632km_47e4c0_shadow_y(i: i32, y: i32, rows: i32) -> i32 {
    25 * i + y + 1 + rows
}

// ---------------------------------------------------------------------------
// sub_44B0F0 -- dual-channel HUD meter
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R632Km44b0f0Call {
    pub kind: i32,
    pub x: i32,
    pub y: i32,
    pub arg: i32,
    pub value: f32,
}

pub const R632KM_44B0F0_SPAN: f32 = 0.5;
pub const R632KM_44B0F0_GAIN: f32 = 10.0;

/// Channel A (flag bytes at `+2560/+2561`, floats at `+2492/+2496`, state `+2564`).
pub fn r632km_44b0f0_channel_a(
    b2560: u8,
    b2561: u8,
    f2492: f32,
    f2496: f32,
    state2564: u8,
) -> (Option<R632Km44b0f0Call>, u8) {
    if b2560 != 0 && b2561 != 0 {
        let v = (f2492 + f2496) * R632KM_44B0F0_SPAN;
        (
            Some(R632Km44b0f0Call {
                kind: 2,
                x: 8,
                y: 6,
                arg: b2560 as i32,
                value: v * R632KM_44B0F0_GAIN,
            }),
            1,
        )
    } else if b2560 != 0 {
        (
            Some(R632Km44b0f0Call {
                kind: 2,
                x: 8,
                y: 6,
                arg: b2560 as i32,
                value: f2492 * R632KM_44B0F0_GAIN,
            }),
            1,
        )
    } else if b2561 != 0 {
        (
            Some(R632Km44b0f0Call {
                kind: 2,
                x: 8,
                y: 6,
                arg: b2561 as i32,
                value: f2496 * R632KM_44B0F0_GAIN,
            }),
            1,
        )
    } else if state2564 != 0 {
        (
            Some(R632Km44b0f0Call {
                kind: 3,
                x: 8,
                y: 6,
                arg: 0,
                value: 0.0,
            }),
            0,
        )
    } else {
        (None, 0)
    }
}

/// Channel B (flag bytes at `+2562/+2563`, floats at `+2500/+2504`, state `+2565`).
pub fn r632km_44b0f0_channel_b(
    b2562: u8,
    b2563: u8,
    f2500: f32,
    f2504: f32,
    state2565: u8,
) -> (Option<R632Km44b0f0Call>, u8) {
    if b2562 != 0 && b2563 != 0 {
        let v = (f2500 + f2504) * R632KM_44B0F0_SPAN;
        (
            Some(R632Km44b0f0Call {
                kind: 2,
                x: 10,
                y: 6,
                arg: b2563 as i32,
                value: v * R632KM_44B0F0_GAIN,
            }),
            1,
        )
    } else if b2562 != 0 {
        (
            Some(R632Km44b0f0Call {
                kind: 4,
                x: 10,
                y: 6,
                arg: b2562 as i32,
                value: f2500 * R632KM_44B0F0_GAIN,
            }),
            1,
        )
    } else if b2563 != 0 {
        (
            Some(R632Km44b0f0Call {
                kind: 4,
                x: 10,
                y: 6,
                arg: b2563 as i32,
                value: f2504 * R632KM_44B0F0_GAIN,
            }),
            1,
        )
    } else if state2565 != 0 {
        (
            Some(R632Km44b0f0Call {
                kind: 5,
                x: 10,
                y: 6,
                arg: 0,
                value: 0.0,
            }),
            0,
        )
    } else {
        (None, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R632KM_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u32 obs {label}"))
            .vals
    }

    fn obs64(label: &str) -> [u64; 7] {
        R632KM_U64_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u64 obs {label}"))
            .vals
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() <= 1e-5, "{a} != {b}");
    }

    #[test]
    fn r632km_table_pins() {
        assert_eq!(R632KM_FUNCS.len(), 12);
        let mut total = 0u32;
        for f in &R632KM_FUNCS {
            total += f.size as u32;
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert_ne!(f.fnv64, 0, "{}", f.name);
            assert!(f.test.starts_with("r632km_"));
        }
        assert_eq!(total, R632KM_TOTAL_BYTES);
        assert_eq!(R632KM_TOTAL_BYTES, 8663);
        assert_eq!(R632KM_U32_OBS.len(), 92);
        assert_eq!(R632KM_U64_OBS.len(), 7);
        let mut labels: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for o in R632KM_U32_OBS {
            assert!(labels.insert(o.label), "duplicate {}", o.label);
        }
        let mut slabs: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for o in R632KM_U64_OBS {
            assert!(slabs.insert(o.label), "duplicate {}", o.label);
        }
        // sub_51E990: six dumps share one body; pause carries a 5-byte E9 entry hook
        // whose remaining 719 bytes equal the canonical suffix -> 7/7 normalized.
        assert_eq!(R632KM_FUNCS[6].name, "sub_51E990");
        assert_eq!(
            R632KM_FUNCS[6].sha256,
            "a69708892531dc2eb1f6d3c0ed9f52707d75262144f8c205de2666794e2107ec"
        );
        assert_eq!(R632KM_FUNCS[6].fnv64, 0x8A94_73D4_37EA_D7A2);
        assert_eq!(
            R632KM_51E990_PAUSE_SHA256,
            "74447309410b22cd776e2285aa334dc65315a8321ce5c9147f04cef97dd40aa8"
        );
        assert_eq!(R632KM_51E990_PAUSE_FNV64, 0xAF4D_319D_40AB_E8D7);
        assert_eq!(R632KM_51E990_RAW_PINNED_DUMPS, 6);
        assert_eq!(R632KM_51E990_NORMALIZED_DUMPS, 7);
        assert_eq!(R632KM_51E990_PAUSE_HEAD, [0xE9, 0x6F, 0x3A, 0xD1, 0x0B]);
        assert_eq!(
            R632KM_51E990_BODY_SUFFIX_SHA256,
            "52830f71c09ebf7975326dddcf6405744055535bc8a08ac2161e8b856ba6b0ba"
        );
        assert_eq!(R632KM_51E990_BODY_SUFFIX_FNV64, 0xE6A9_7C43_DA24_7CDB);
        // pause[0..5] = E9 rel32 -> 0x0C232404; pause[5..724] == canonical[5..724].
        let hook_rel = i32::from_le_bytes([0x6F, 0x3A, 0xD1, 0x0B]);
        assert_eq!(0x0051_E990i64 + 5 + hook_rel as i64, 0x0C23_2404);
        total -= R632KM_FUNCS[6].size as u32;
        assert_eq!(total, 8663 - 724);
    }

    #[test]
    fn r632km_55f9e0_span_scan() {
        for l in [
            "9EECBC", "9EECAC", "9EECB8", "9EEC98", "9EECCC", "9EEC9C", "9EECD0", "9EECDC",
            "9EECE8", "9EECF0", "9EECEC", "9EECF4", "9EECD8", "9EECFC", "9EECC0", "9EED00",
            "9EECD4", "9EED04", "9EECF8",
        ] {
            assert_eq!(obs(l), [0; 7], "{l}");
        }
        let zero = R632Km55f9e0Span {
            lo: 0,
            hi: 0,
            cursor: 0,
            base: 0,
        };
        let reloaded = r632km_55f9e0_span(1, 0, 0, 0, zero);
        assert_eq!(
            reloaded,
            R632Km55f9e0Span {
                lo: 0,
                hi: -1,
                cursor: 0,
                base: 0
            }
        );
        let cur = R632Km55f9e0Span {
            lo: 7,
            hi: 9,
            cursor: 3,
            base: 11,
        };
        assert_eq!(r632km_55f9e0_span(0, 0, 0, 0, cur), cur);
        assert!(!r632km_55f9e0_forward_ok(reloaded.lo, reloaded.hi));
        assert!(!r632km_55f9e0_rewind_ok(reloaded.lo, reloaded.cursor));
        assert!(r632km_55f9e0_forward_ok(cur.lo, cur.hi));
        assert!(r632km_55f9e0_rewind_ok(cur.lo, cur.cursor));
        assert!(!r632km_55f9e0_rewind_ok(0, 0));
        // Forward v4 sequence for stride 1: 0,2,4,6,8 (constant 2*stride).
        let mut v4 = 0;
        let mut seq = vec![v4];
        for _ in 0..4 {
            v4 = r632km_55f9e0_next_v4(v4, 1);
            seq.push(v4);
        }
        assert_eq!(seq, vec![0, 2, 4, 6, 8]);
        assert_eq!(r632km_55f9e0_forward_deltas(6, 1), (6, 1, 4));
        assert_eq!(r632km_55f9e0_forward_deltas(12, 3), (12, 3, 12));
        assert_eq!(r632km_55f9e0_rewind_v4(14, 1), 12);
        assert_eq!(r632km_55f9e0_rewind_base(11, 1), 9);
        assert_eq!(r632km_55f9e0_rewind_base(0, 0), 0);
    }

    #[test]
    fn r632km_423830_blip_windows() {
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert!(r632km_423830_special_clock(166, 10, 1));
        assert!(r632km_423830_special_clock(167, 10, 0x8000));
        assert!(!r632km_423830_special_clock(166, 9, 1));
        assert!(!r632km_423830_special_clock(168, 10, 1));
        assert!(!r632km_423830_special_clock(166, 10, 0));
        assert!(r632km_423830_tail_open(11, 4));
        assert!(r632km_423830_tail_open(12, 0));
        assert!(!r632km_423830_tail_open(11, 5));
        assert!(!r632km_423830_tail_open(10, 0));
        assert!(!r632km_423830_tail_open(13, 0));
        use R632Km423830Fire::*;
        let cases: &[(i32, u32, R632Km423830Fire)] = &[
            (1033, 3990, None),
            (1033, 3991, Rolled),
            (1100, 7991, Rolled),
            (1100, 7990, None),
            (1032, 3991, None),
            (1101, 3991, None),
            (200, 4951, None),
            (201, 4950, None),
            (201, 4951, Fixed64),
            (314, 9951, Fixed64),
            (315, 4951, None),
            (360, 4991, None),
            (361, 4990, None),
            (361, 4991, Fixed64),
            (444, 9991, Fixed64),
            (445, 4991, None),
            (853, 4991, None),
            (854, 4991, Fixed64),
            (949, 4991, Fixed64),
            (950, 4991, None),
            (10, 4901, None),
            (11, 4900, None),
            (11, 4901, Blip),
            (12, 9901, Blip),
            (13, 4901, None),
        ];
        for &(state, r, want) in cases {
            assert_eq!(r632km_423830_fire(state, r), want, "state {state} r {r}");
        }
        assert_eq!(r632km_423830_rolled_pitch(0), 64);
        assert_eq!(r632km_423830_rolled_pitch(0x1F), 95);
        assert_eq!(r632km_423830_rolled_pitch(0x20), 64);
        assert_eq!(r632km_423830_rolled_pitch(0xFFFF_FFFF), 95);
        assert_eq!(r632km_423830_blip_pitch(0), 0);
        assert_eq!(r632km_423830_blip_pitch(79), 79);
        assert_eq!(r632km_423830_blip_pitch(80), 0);
        assert_eq!(r632km_423830_blip_pitch(0xFFFF_FFFF), 15);
    }

    #[test]
    fn r632km_524cb0_needle_state() {
        assert_eq!(obs("59EDD6"), [0x4780_0000; 7]);
        assert_eq!(f32::from_bits(obs("59EDD6")[0]), 65_536.0);
        assert_eq!(obs("65A9D0"), [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F]);
        assert_eq!(obs("7C4CF0"), [0; 7]);
        assert_eq!(r632km_524cb0_fixed(1.0), 16_384);
        assert_eq!(r632km_524cb0_fixed(0.0), 0);
        assert_eq!(r632km_524cb0_fixed(-4.0), -65_536);
        // One bit at a time, then all known bits together.
        let z = |b0: u8, n: i32, w: u16, b1: u8, a: i32, c: i32, b2: u8, d: i32, e: u16| {
            r632km_524cb0_flags(b0, n, w, b1, a, c, b2, d, e)
        };
        assert_eq!(z(0, 0, 0, 0, 0, 0, 0, 0, 0), 0);
        assert_eq!(z(1, 0, 0, 0, 0, 0, 0, 0, 0), 0x0001);
        assert_eq!(z(0, 63, 0, 0, 0, 0, 0, 0, 0), 0);
        assert_eq!(z(0, 64, 0, 0, 0, 0, 0, 0, 0), 0x0002);
        assert_eq!(z(0, 0, 2, 0, 0, 0, 0, 0, 0), 0x0008);
        assert_eq!(z(0, 0, 3, 0, 0, 0, 0, 0, 0), 0x000C);
        assert_eq!(z(0, 0, 0, 1, 0, 0, 0, 0, 0), 0x0010);
        assert_eq!(z(0, 0, 0, 0, 1_036_831_949, 0, 0, 0, 0), 0);
        assert_eq!(z(0, 0, 0, 0, 1_036_831_950, 0, 0, 0, 0), 0x0020);
        assert_eq!(z(0, 0, 0, 0, 0, 1_036_831_950, 0, 0, 0), 0x0040);
        assert_eq!(z(0, 0, 0, 0, 0, 0, 5, 0, 0), 0x0280);
        assert_eq!(z(0, 0, 0, 0, 0, 0, 0, 1, 0), 0x0800);
        assert_eq!(z(0, 0, 0, 0, 0, 0, 0, 0, 1), 0x1000);
        assert_eq!(
            z(1, 64, 3, 1, 1_036_831_950, 1_036_831_950, 0xF, 1, 1),
            0x1FFF
        );
        assert_eq!(R632KM_524CB0_FLAG_MASK_KNOWN, 0x1FFF);
        let dc: &[(i32, i32, i32)] = &[
            (0, 0, 0),
            (20, 0, 10),
            (0, 20, -10),
            (5, 3, 2),
            (-6, -3, -3),
            (10, -10, 10),
            (-10, 10, -10),
            (10, 0, 10),
            (0, -10, 10),
        ];
        for &(a, b, want) in dc {
            assert_eq!(r632km_524cb0_diff(a, b), want, "{a}-{b}");
        }
        assert_eq!(r632km_524cb0_needle_angle(5, 7, false, 1087), 5442);
        assert_eq!(r632km_524cb0_needle_angle(5, 7, true, 1087), 6515);
        assert_eq!(r632km_524cb0_needle_angle(-10, 123, false, 1087), -10_747);
        assert_eq!(r632km_524cb0_needle_angle(0, 0, true, 0), 0);
    }

    #[test]
    fn r632km_5014e0_engine_scalar() {
        for (label, bits, value) in [
            ("59BD28", 0x3BB7_8034u32, 0.0056f32),
            ("59BD2C", 0x3F59_999A, 0.85),
            ("59BD30", 0x3F0C_CCCD, 0.55),
            ("59BD34", 0xBD4C_CCCD, -0.05),
            ("59BD38", 0x4000_0000, 2.0),
            ("59BD48", 0x4220_0000, 40.0),
            ("59BD58", 0x3FC0_0000, 1.5),
            ("59BD5C", 0x3C00_0000, 0.0078125),
            ("59BD60", 0x3B36_0B61, 0.002_777_778),
            ("59BD64", 0xBF80_0000, -1.0),
        ] {
            assert_eq!(obs(label), [bits; 7], "{label}");
            close(f32::from_bits(bits), value);
        }
        for (label, bits, value) in [
            ("59BD18", 0x3FE0_0000_0000_0000u64, 0.5f64),
            ("59BD20", 0x3FD0_0000_0000_0000, 0.25),
            ("59BD40", 0xBFC3_3333_3333_3333, -0.15),
            ("59BD50", 0x3F8E_B851_EB85_1EB8, 0.015),
        ] {
            assert_eq!(obs64(label), [bits; 7], "{label}");
            assert!((f64::from_bits(bits) - value).abs() < 1e-12);
        }
        close(r632km_5014e0_center(100, 0.0, 0.0), 100.0);
        close(r632km_5014e0_center(100, 4.0, 4.0), 0.0);
        close(r632km_5014e0_center(-100, 4.0, 4.0), -100.0);
        // gate
        close(
            r632km_5014e0_value(1, 100, 0.0, 0.0, 0, 0.0, 0.0, 0, 0, 240.0),
            0.0,
        );
        // plain scale: rpm 240 -> 1.0; 100/128
        close(
            r632km_5014e0_value(0, 100, 0.0, 0.0, 0, 0.0, 0.0, 0, 0, 240.0),
            100.0 / 128.0,
        );
        // phase A sign-opposite factor 0.85 - 50*0.0056 = 0.57
        close(
            r632km_5014e0_value(0, 100, 0.0, 0.0, 1, 50.0, -1.0, 0, 0, 240.0),
            57.0 / 128.0,
        );
        // phase A same sign -> unchanged; |f43c| 50 > 40 but clamp k = max(0.75,1) = 1
        close(
            r632km_5014e0_value(0, 100, 0.0, 0.0, 1, 50.0, 1.0, 0, 0, 240.0),
            100.0 / 128.0,
        );
        // phase A floor 0.55: 0.85 - 200*0.0056 = -0.27 -> 0.55; phase C 200*0.015=3 -> 1.5
        close(
            r632km_5014e0_value(0, 100, 0.0, 0.0, 1, 200.0, -1.0, 0, 0, 240.0),
            55.0 / 1.5 / 128.0,
        );
        // phase C upper clamp: 100*0.015 = 1.5 exactly
        close(
            r632km_5014e0_value(0, 128, 0.0, 0.0, 0, 100.0, 0.0, 0, 0, 240.0),
            128.0 / 1.5 / 128.0,
        );
        // phase C lower clamp: 50*0.015 = 0.75 -> 1.0
        close(
            r632km_5014e0_value(0, 128, 0.0, 0.0, 0, 50.0, 0.0, 0, 0, 240.0),
            1.0,
        );
        // upper band (i1084 > 26.7): 100 * 0.4 / 128
        close(
            r632km_5014e0_value(
                0,
                100,
                0.0,
                0.0,
                0,
                0.0,
                -0.2,
                30.0f32.to_bits() as i32,
                0.1f32.to_bits() as i32,
                240.0,
            ),
            0.3125,
        );
        // mid band (13.4 < i1084 <= 26.7): 100 * 0.2 / 128
        close(
            r632km_5014e0_value(
                0,
                100,
                0.0,
                0.0,
                0,
                0.0,
                -0.1,
                20.0f32.to_bits() as i32,
                0.2f32.to_bits() as i32,
                240.0,
            ),
            0.15625,
        );
        // i1084 <= 13.4: no phase-B scaling
        close(
            r632km_5014e0_value(0, 100, 0.0, 0.0, 0, 0.0, -0.2, 0, 0, 240.0),
            100.0 / 128.0,
        );
        // f500 == 0 in the mid band: k = 0
        close(
            r632km_5014e0_value(
                0,
                100,
                0.0,
                0.0,
                0,
                0.0,
                0.0,
                20.0f32.to_bits() as i32,
                0.2f32.to_bits() as i32,
                240.0,
            ),
            0.0,
        );
        // negative v in the upper band with f500 < -0.05: k = 0.4
        close(
            r632km_5014e0_value(
                0,
                -100,
                0.0,
                0.0,
                0,
                0.0,
                -0.2,
                30.0f32.to_bits() as i32,
                0.1f32.to_bits() as i32,
                240.0,
            ),
            -40.0 / 128.0,
        );
        // finite clamp to 1.0: 40/128 * 1000*1.5/360 = 1.302
        close(
            r632km_5014e0_value(
                0,
                100,
                0.0,
                0.0,
                0,
                0.0,
                -0.2,
                30.0f32.to_bits() as i32,
                0.1f32.to_bits() as i32,
                1000.0,
            ),
            1.0,
        );
        // finite clamp to -1.0
        close(
            r632km_5014e0_value(0, -100, 0.0, 0.0, 0, 100.0, 0.0, 0, 0, 1000.0),
            -1.0,
        );
    }

    #[test]
    fn r632km_41b400_ring_target() {
        assert_eq!(obs("7C4CF0"), [0; 7]);
        let laps = obs("65A9D0");
        assert_eq!(laps[0], 0x43F);
        assert_eq!(laps[5], 0);
        let ptrs = obs("64F1A4");
        assert_eq!(ptrs[0], 0x05C3_702C);
        assert_eq!(ptrs[5], 0);
        assert_eq!(r632km_41b400_direction(0, 0), 1);
        assert_eq!(r632km_41b400_direction(0, 2), -1);
        assert_eq!(r632km_41b400_direction(1, 2), 1);
        assert_eq!(r632km_41b400_direction(1, 0), -1);
        let sc: &[(f32, f32, i32)] = &[
            (10.0, 0.0, 20),
            (1.0, 0.0, 4),
            (0.0, 0.0, 4),
            (2.9, 0.0, 4),
            (3.0, 0.0, 6),
            (-10.0, 0.0, 20),
            (10.0, 20.0, 20),
            (20.0, 10.0, 20),
        ];
        for &(a, b, want) in sc {
            assert_eq!(r632km_41b400_step(a, b), want, "{a} {b}");
        }
        let lap = 1087;
        let fc: &[(i32, i32, i32)] = &[
            (250, 100, 150),
            (50, 100, 1037),
            (50, 0, 50),
            (50, -5, 55),
            (2000, 0, 913),
            (2000, -5, 918),
        ];
        for &(cur, state, want) in fc {
            assert_eq!(
                r632km_41b400_forward(cur, state, lap),
                want,
                "{cur} {state}"
            );
        }
        let wc: &[(i32, i32, i32)] = &[
            (100, 5, 105),
            (1085, 5, 3),
            (2, -5, 1084),
            (1000, 100, 13),
            (100, -100, 0),
            (50, -60, 1077),
            (200, -250, 1037),
        ];
        for &(state, delta, want) in wc {
            assert_eq!(
                r632km_41b400_wrap_add(state, delta, lap),
                want,
                "{state} {delta}"
            );
        }
        let blocked = [false, false, false, true, true, false, false];
        assert_eq!(r632km_41b400_probe(3, 1, 7, &blocked), 5);
        assert_eq!(r632km_41b400_probe(4, -1, 7, &blocked), 2);
        assert_eq!(r632km_41b400_probe(0, 1, 7, &blocked), 0);
        // row 0 of 64F1A4 (pairfinal 0x5C3702C): -0.901886, -0.049759, 1.904556
        let entry = [-0.901_886, -0.049_758_91, 1.904_556_3];
        let add = [1.0, 2.0, 3.0];
        let origin = [0.5, 0.5, 0.5];
        let out = r632km_41b400_target(entry, add, origin, 2.0);
        close(out[0], -0.901_886 + 2.0 - 0.5);
        close(out[1], -0.049_758_91 + 4.0 - 0.5);
        close(out[2], 1.904_556_3 + 6.0 - 0.5);
        let zero = r632km_41b400_target(entry, [0.0; 3], [0.0; 3], 1.0);
        assert_eq!(zero, entry);
    }

    #[test]
    fn r632km_4cf750_race_frame() {
        assert_eq!(obs("7C4CA0"), [0; 7]);
        assert_eq!(obs("7C4BF4"), [0; 7]);
        assert_eq!(obs("661A64"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("7C4CEC"), [2; 7]);
        assert_eq!(obs("853B64"), [0x200, 0x200, 0x200, 0x200, 0x200, 0, 0x200]);
        assert_eq!(obs("853B60"), [0; 7]);
        assert_eq!(obs("853B5C"), [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]);
        assert_eq!(obs("7C4CB0"), [0; 7]);
        assert_eq!(obs("7C4CA8"), [0; 7]);
        assert_eq!(obs("87F364"), [0; 7]);
        assert_eq!(obs("810A7C"), [0; 7]);
        assert_eq!(obs("810ABC"), [0; 7]);
        assert_eq!(obs("661D98+556"), [0; 7]);
        assert_eq!(obs("661D98+684"), [0; 7]);
        let ptrs0 = obs("661AC8[0]");
        assert_eq!(ptrs0[0], 0x661D98);
        assert_eq!(ptrs0[5], 0);
        let ptrs7 = obs("661AC8[7]");
        assert_eq!(ptrs7[0], 0x666964);
        assert_eq!(ptrs7[5], 0);
        let now = obs("853B5C");
        let limit = obs("853B64");
        let deadline = obs("853B60");
        let want = [0, -512, -512, 0, 0, 0, -512];
        for i in 0..7 {
            assert_eq!(
                r632km_4cf750_span_ahead(now[i] as i32, deadline[i] as i32, limit[i] as i32),
                want[i],
                "dump {i}"
            );
        }
        assert_eq!(r632km_4cf750_span_ahead(999, 0, 512), 0);
        assert_eq!(r632km_4cf750_span_ahead(100, 200, 512), -312);
        assert_eq!(r632km_4cf750_span_ahead(100, 150, 512), -362);
        assert_eq!(r632km_4cf750_eta_min(2, &[0; 8], &[0; 8]), 1);
        assert_eq!(r632km_4cf750_eta_min(2, &[], &[]), 2);
        assert_eq!(
            r632km_4cf750_eta_min(9, &[5, 0, 3, 9, 1, 7, 2, 8], &[0; 8]),
            1
        );
        assert_eq!(
            r632km_4cf750_eta_min(9, &[5, 0, 3, 9, 1, 7, 2, 8], &[0, 4, 0, 0, 0, 0, 0, 0]),
            2
        );
        assert_eq!(r632km_4cf750_eta_min(2, &[0, 0], &[4, 4]), 2);
        let pc: &[(u32, i32, bool)] = &[
            (0, 1, false),
            (1, 0, false),
            (1, 1, true),
            (1, 2, true),
            (1, 3, false),
            (1, 64, true),
            (1, 65, true),
            (1, 66, true),
            (1, 67, false),
            (1, 639, false),
            (1, 640, false),
            (1, -1, false),
            (1, 576, true),
        ];
        for &(flag, v2, want) in pc {
            assert_eq!(r632km_4cf750_pulse(flag, v2), want, "{flag} {v2}");
        }
        assert_eq!(R632KM_4CF750_BAR_COLOR, 0xFF80_8080);
        assert_eq!((-8_355_712i32) as u32, R632KM_4CF750_BAR_COLOR);
        assert!(r632km_4cf750_kind_is_7(7));
        assert!(!r632km_4cf750_kind_is_7(6));
    }

    #[test]
    fn r632km_51e990_dial_layout() {
        assert_eq!(obs("853A90"), [0; 7]);
        assert_eq!(obs("853B6C"), [0; 7]);
        assert_eq!(obs("8554A4"), [0; 7]);
        assert_eq!(
            obs("7CB094"),
            [0x10DC, 0x10DC, 0x10DC, 0x10DC, 0x10DC, 0, 0x10DC]
        );
        assert_eq!(R632KM_51E990_MAIN_QUADS.len(), 3);
        let q = &R632KM_51E990_MAIN_QUADS;
        assert_eq!((q[0].u0, q[0].v0, q[0].u1, q[0].v1), (134, 360, 178, 426));
        assert_eq!((q[1].u0, q[1].v0, q[1].u1, q[1].v1), (178, 360, 192, 426));
        assert_eq!((q[2].u0, q[2].v0, q[2].u1, q[2].v1), (193, 360, 262, 426));
        assert_eq!((q[0].arg0, q[0].arg1, q[0].arg2), (8, 32, 20));
        assert_eq!((q[1].arg0, q[1].arg1, q[1].arg2), (8, 32, 548));
        assert_eq!((q[2].arg0, q[2].arg1, q[2].arg2), (8, 32, 40));
        assert_eq!(
            (
                R632KM_51E990_BADGE_QUAD.arg0,
                R632KM_51E990_BADGE_QUAD.arg1,
                R632KM_51E990_BADGE_QUAD.arg2
            ),
            (14, 20, 20)
        );
        assert_eq!(
            (R632KM_51E990_BADGE_QUAD.u0, R632KM_51E990_BADGE_QUAD.u1),
            (132, 172)
        );
        for quad in R632KM_51E990_MAIN_QUADS
            .iter()
            .chain([R632KM_51E990_BADGE_QUAD].iter())
        {
            assert!(quad.u0 < quad.u1 && quad.u1 <= 512);
            assert!(quad.v0 < quad.v1 && quad.v1 <= 512);
        }
        // each dumped decimal constant maps exactly onto the 1/512 grid
        close(0.26171875, 134.0 / 512.0);
        close(0.703125, 360.0 / 512.0);
        close(0.34765625, 178.0 / 512.0);
        close(0.83203125, 426.0 / 512.0);
        close(0.375, 192.0 / 512.0);
        close(0.376953125, 193.0 / 512.0);
        close(0.51171875, 262.0 / 512.0);
        close(0.2578125, 132.0 / 512.0);
        close(0.83984375, 430.0 / 512.0);
        close(0.3359375, 172.0 / 512.0);
        close(0.91796875, 470.0 / 512.0);
        close(0.921875, 472.0 / 512.0);
        close(1.0, 512.0 / 512.0);
        assert_eq!(r632km_51e990_badge_v(0), (472, 512));
        assert_eq!(r632km_51e990_badge_v(1), (430, 470));
        assert!(r632km_51e990_build_geometry(0));
        assert!(!r632km_51e990_build_geometry(1));
        assert_eq!(r632km_51e990_return(640), 428);
        assert_eq!(r632km_51e990_return(320), 214);
        assert_eq!(r632km_51e990_return(0), 0);
        assert_eq!(r632km_51e990_return(1024), 684);
        assert_eq!(R632KM_51E990_FILL_COLOR, 1_058_014_783u32);
        assert_eq!(R632KM_51E990_FRAME_COLOR, 553_648_127u32);
        assert_eq!(R632KM_51E990_RETURN_NUM, 428);
        assert_eq!(R632KM_51E990_RETURN_DEN, 640);
    }

    #[test]
    fn r632km_56a178_number_scan() {
        assert_eq!(obs("IsTable+0x0"), [0x0101_0100; 7]);
        let w20 = obs("IsTable+0x20")[0];
        let w30 = obs("IsTable+0x30")[0];
        assert_eq!(w20, 0x0C0C_0A01);
        assert_eq!(w30, 0x3838_380C);
        // IsTable[c+1]: space (0x20 -> slot 0x21) has 0x02, '0' (0x30 -> 0x31) has 0x20.
        assert_eq!((w20 >> 8) & 0xFF, 0x0A);
        assert_ne!(((w20 >> 8) & 0xFF) & 2, 0);
        assert_eq!((w30 >> 8) & 0xFF, 0x38);
        assert_ne!(((w30 >> 8) & 0xFF) & 0x20, 0);
        // slot 0x30 is not a digit (low byte 0x0C), but 0x31..0x33 are.
        assert_eq!(w30 & 0xFF, 0x0C);
        for k in 1..=3 {
            assert_eq!((w30 >> (8 * k)) & 0xFF, 0x38, "slot {}", 0x30 + k);
        }
        let cases: &[(&[u8], bool, u32, bool)] = &[
            (b"12", false, 2, true),
            (b" -12", false, 3, true),
            (b"+.5e2", false, 4, true),
            (b"1.", false, 1, true),
            (b".5", false, 2, true),
            (b"1.e5", false, 4, true),
            (b"1e5x", false, 3, true),
            (b"1e+x", false, 0, false),
            (b"1e+", false, 3, true),
            (b"12.5", true, 4, true),
            (b"12e5", true, 2, true),
            (b"abc", false, 0, false),
            (b".", false, 0, false),
            (b"", false, 0, false),
            (b"  ", false, 0, false),
            (b"0x10", false, 1, true),
            (b"  \t7", false, 4, true),
        ];
        for &(input, int_mode, consumed, valid) in cases {
            assert_eq!(
                r632km_56a178_scan(input, int_mode),
                (consumed, valid),
                "{:?} int={int_mode}",
                String::from_utf8_lossy(input)
            );
        }
        assert_eq!(r632km_56a178_int(b"42"), Some(42));
        assert_eq!(r632km_56a178_int(b"-42"), Some(-42));
        assert_eq!(r632km_56a178_int(b"  +7"), Some(7));
        assert_eq!(r632km_56a178_int(b"12.5"), Some(12));
        assert_eq!(r632km_56a178_int(b"abc"), None);
        assert_eq!(r632km_56a178_int(b""), None);
        assert_eq!(r632km_56a178_int(b"7e5"), Some(7));
    }

    #[test]
    fn r632km_4ce1a0_texture_nodes() {
        assert_eq!(obs("7C8580"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("7C8590"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("7C85C0"), [0; 7]);
        assert_eq!(obs("828FD4"), [0x7FFF_9C; 7]);
        assert_eq!(obs("7C8598"), [0; 7]);
        for i in 0..7 {
            let cursor = obs("828FD8")[i];
            let base = obs("828FD0")[i];
            let limit = obs("828FD4")[i];
            assert!(
                r632km_4ce1a0_room(cursor, base, limit),
                "dump {i} room {cursor:#x} {base:#x} {limit:#x}"
            );
            assert!(!r632km_4ce1a0_overflow(cursor, base, limit), "dump {i}");
            let end = r632km_4ce1a0_node_end(cursor, 0);
            assert_eq!(end, (cursor + 31) & !31, "dump {i}");
        }
        assert!(!r632km_4ce1a0_room(100, 0, 50));
        assert!(r632km_4ce1a0_room(0, 0, 10_816));
        assert!(!r632km_4ce1a0_room(1, 0, 10_816));
        assert_eq!(r632km_4ce1a0_node_end(0x1000, 0), 0x1000);
        assert_eq!(r632km_4ce1a0_node_end(0x1000, 1), 0x1040);
        assert_eq!(r632km_4ce1a0_node_end(0x1001, 1), 0x1060);
        assert_eq!(r632km_4ce1a0_node_end(0x05C3_702C, 3), 0x05C3_7100);
        assert!(r632km_4ce1a0_overflow(0x41, 0, 0x40));
        assert!(!r632km_4ce1a0_overflow(0x40, 0, 0x40));
        assert_eq!(r632km_4ce1a0_flags(1, 1, false), 67);
        assert_eq!(r632km_4ce1a0_flags(1, 1, true), 75);
        assert_eq!(r632km_4ce1a0_flags(1, 0, false), 75);
        assert_eq!(r632km_4ce1a0_flags(0, 1, false), 66);
        assert_eq!(r632km_4ce1a0_flags(2, 1, false), 66);
        assert_eq!(r632km_4ce1a0_flags(0, 0, false), 74);
        assert_eq!(r632km_4ce1a0_flags(0, 0, true), 74);
        let ec: &[(u8, u8, u8, u8, bool)] = &[
            (0, 0, 0, 0, true),
            (1, 1, 1, 1, false),
            (0xFF, 0x7F, 0xFF, 0xFF, false),
            (0xFF, 0x7F, 0xFF, 0x80, true),
            (0x10, 0xF0, 0x10, 0x10, false),
            (0x10, 0xF0, 0x10, 0x20, true),
        ];
        for &(a, b, c, d, want) in ec {
            assert_eq!(r632km_4ce1a0_emit(a, b, c, d), want, "{a} {b} {c} {d}");
        }
        assert_eq!(r632km_4ce1a0_cell_offsets(0, 0), [52, 20, 436, 468, 0, 416]);
        assert_eq!(
            r632km_4ce1a0_cell_offsets(11, 11),
            [
                416 * 11 + 32 * 11 + 52,
                416 * 11 + 32 * 11 + 20,
                416 * 11 + 32 * 11 + 436,
                416 * 11 + 32 * 11 + 468,
                416 * 11 + 32 * 11,
                416 * 11 + 32 * 11 + 416
            ]
        );
        assert_eq!(R632KM_4CE1A0_ROWS * R632KM_4CE1A0_ROWS, 144);
        assert_eq!(R632KM_4CE1A0_POOL_BYTES / R632KM_4CE1A0_NODE_BYTES, 169);
    }

    #[test]
    fn r632km_4b3f30_bar_pulse() {
        assert_eq!(obs("5987EA"), [0x4000_0000; 7]);
        assert_eq!(obs("5987FA"), [0x3E80_0000; 7]);
        assert_eq!(obs("59880A"), [0x437F_0000; 7]);
        assert_eq!(obs64("5987F2"), [0x4000_0000_0000_0000; 7]);
        assert_eq!(obs64("598802"), [0x3FF8_0000_0000_0000; 7]);
        assert_eq!(obs64("598812"), [0x406F_E000_0000_0000; 7]);
        for i in 0..7 {
            let _ = obs("9E6D54")[i];
        }
        close(f32::from_bits(obs("5987EA")[0]), 2.0);
        close(f32::from_bits(obs("5987FA")[0]), 0.25);
        close(f32::from_bits(obs("59880A")[0]), 255.0);
        assert!((f64::from_bits(obs64("5987F2")[0]) - 2.0).abs() < 1e-12);
        assert!((f64::from_bits(obs64("598802")[0]) - 1.5).abs() < 1e-12);
        assert!((f64::from_bits(obs64("598812")[0]) - 255.0).abs() < 1e-12);
        // phase cases: hi='2' -> 3*2=6, shift='2' -> n=4
        close(r632km_4b3f30_phase(b'2', b'2', 0), 1.0); // (6+0)%4=2 -> 2/4*2=1
        close(r632km_4b3f30_phase(b'2', b'2', 2), 0.5); // v23=1 -> 3 -> 1.5 -> 0.5
        close(r632km_4b3f30_phase(b'3', b'1', 0), 1.0); // (9+0)%2=1 -> 1/2*2=1
        close(r632km_4b3f30_phase(b'3', b'1', 2), 0.0); // (9+1)%2=0
        close(r632km_4b3f30_phase(b'0', b'Z', 0), 0.0); // shift fallback 5 -> n=32
        close(r632km_4b3f30_phase(b'1', b'Z', 0), 0.1875); // 3 -> 3/32*2
        close(r632km_4b3f30_phase(b'Z', b'1', 0), 0.0); // hi fallback 0
        close(r632km_4b3f30_phase(b'Z', b'Z', 0), 0.0);
        close(r632km_4b3f30_phase(b'9', b'0', 0), 0.0); // n=1 -> 0 always
        close(r632km_4b3f30_alpha(1.0, true, 1.0), 1.5);
        close(r632km_4b3f30_alpha(0.5, false, 1.0), 0.75);
        close(r632km_4b3f30_alpha(0.1, true, 1.0), 0.375);
        close(r632km_4b3f30_alpha(0.1, false, 1.0), 1.35);
        close(r632km_4b3f30_alpha(0.5, false, 0.5), 0.375);
        assert_eq!(r632km_4b3f30_channel(1.0, true), 255);
        assert_eq!(r632km_4b3f30_channel(0.5, false), 127);
        assert_eq!(r632km_4b3f30_channel(0.1, true), 25);
        assert_eq!(r632km_4b3f30_channel(0.1, false), 229);
        assert_eq!(r632km_4b3f30_modulate(0x1122_3344, 0), 0);
        assert_eq!(r632km_4b3f30_modulate(0x1122_3344, 255), 0x1021_3243);
        assert_eq!(r632km_4b3f30_modulate(0, 255), 0);
    }

    #[test]
    fn r632km_47e4c0_text_shadow() {
        assert_eq!(obs("7C3CC4"), [0; 7]);
        assert_eq!(obs("8287C0"), [8; 7]);
        assert_eq!(obs("68C820"), [0; 7]);
        assert_eq!(obs("68C824"), [0; 7]);
        assert_eq!(obs("68C830"), [0; 7]);
        assert_eq!(obs("68C834"), [0; 7]);
        assert_eq!(obs("68C838"), [0; 7]);
        assert_eq!(obs("7C3CC0"), [0; 7]);
        assert_eq!(obs("7C3C10"), [0; 7]);
        assert_eq!(
            obs("821B30"),
            [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38]
        );
        assert_eq!(
            obs("821B34"),
            [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67]
        );
        // gate is zero in every dump -> the body returns the input untouched.
        for i in 0..7 {
            assert!(!r632km_47e4c0_gate(obs("7C3CC4")[i]));
        }
        assert!(r632km_47e4c0_gate(1));
        assert_eq!(r632km_47e4c0_origin(0, 0, 10, 20, 4, 5), (11, 21));
        assert_eq!(r632km_47e4c0_origin(2, 3, 10, 20, 4, 5), (21, 33));
        assert_eq!(r632km_47e4c0_origin(-1, -2, 10, 20, 4, 5), (6, 13));
        assert_eq!(r632km_47e4c0_origin(0, 0, 0, 0, 0, 0), (1, 1));
        // text y: 8287C0=8 in every dump -> always the plain v8 branch.
        for i in 0..7 {
            assert_eq!(
                r632km_47e4c0_text_y(123, obs("68C820")[i] as i32, obs("8287C0")[i]),
                123
            );
        }
        assert_eq!(r632km_47e4c0_text_y(100, 0, 0), 400);
        assert_eq!(r632km_47e4c0_text_y(100, 3, 0), 310);
        assert_eq!(r632km_47e4c0_text_y(100, 10, 0), 100);
        assert_eq!(r632km_47e4c0_text_y(100, 11, 0), 100);
        assert_eq!(r632km_47e4c0_text_y(100, 20, 0), 100);
        assert_eq!(r632km_47e4c0_text_y(100, 3, 1), 100);
        assert_eq!(r632km_47e4c0_text_y(100, 3, 8), 100);
        let rows: &[(i32, i32)] = &[
            (0, 6),
            (5, 6),
            (10, 6),
            (11, 5),
            (12, 4),
            (13, 3),
            (14, 2),
            (15, 0),
            (20, 0),
        ];
        for &(n, want) in rows {
            assert_eq!(r632km_47e4c0_shadow_rows(n), want, "n {n}");
        }
        assert_eq!(r632km_47e4c0_shadow_y(0, 100, 6), 107);
        assert_eq!(r632km_47e4c0_shadow_y(1, 100, 6), 132);
        assert_eq!(r632km_47e4c0_shadow_y(5, 100, 6), 232);
        assert_eq!(r632km_47e4c0_shadow_y(0, 100, 2), 103);
        let oc: &[(i32, i32, i32, i32, u32, u32, bool)] = &[
            (0, 100, 0, 100, 50, 50, true),
            (0, 100, 0, 100, 99, 50, true),
            (0, 100, 0, 100, 100, 50, false),
            (0, 100, 0, 100, 100, 100, false),
            (0, 100, 0, 100, 50, 100, false),
            (100, 100, 0, 100, 50, 50, false),
            (0, 100, 0, 100, 1, 1, true),
            (0, 100, 0, 100, 0, 0, false),
            (0, 100, 0, 100, 0, 100, false),
        ];
        for &(v8, a4, v9, a3, x30, x34, want) in oc {
            assert_eq!(
                r632km_47e4c0_overlap(v8, a4, v9, a3, x30, x34),
                want,
                "{v8} {a4} {v9} {a3} {x30} {x34}"
            );
        }
    }

    #[test]
    fn r632km_44b0f0_meter_channels() {
        assert_eq!(obs("593221"), [0x3F00_0000; 7]);
        assert_eq!(obs("593225"), [0x4120_0000; 7]);
        close(f32::from_bits(obs("593221")[0]), 0.5);
        close(f32::from_bits(obs("593225")[0]), 10.0);
        // channel A
        let (c, s) = r632km_44b0f0_channel_a(1, 1, 1.0, 2.0, 0);
        let c = c.unwrap();
        assert_eq!((c.kind, c.x, c.y, c.arg), (2, 8, 6, 1));
        close(c.value, 15.0);
        assert_eq!(s, 1);
        let (c, s) = r632km_44b0f0_channel_a(1, 0, 2.0, 9.0, 0);
        let c = c.unwrap();
        assert_eq!((c.kind, c.x, c.y, c.arg), (2, 8, 6, 1));
        close(c.value, 20.0);
        assert_eq!(s, 1);
        let (c, s) = r632km_44b0f0_channel_a(0, 1, 9.0, 3.0, 0);
        let c = c.unwrap();
        assert_eq!((c.kind, c.x, c.y, c.arg), (2, 8, 6, 1));
        close(c.value, 30.0);
        assert_eq!(s, 1);
        let (c, s) = r632km_44b0f0_channel_a(2, 2, 1.0, 3.0, 0);
        let c = c.unwrap();
        assert_eq!(c.arg, 2);
        close(c.value, 20.0);
        let (c, s) = r632km_44b0f0_channel_a(0, 0, 0.0, 0.0, 1);
        let c = c.unwrap();
        assert_eq!((c.kind, c.x, c.y, c.arg), (3, 8, 6, 0));
        close(c.value, 0.0);
        assert_eq!(s, 0);
        let (c, s) = r632km_44b0f0_channel_a(0, 0, 0.0, 0.0, 0);
        assert!(c.is_none());
        assert_eq!(s, 0);
        // channel B
        let (c, s) = r632km_44b0f0_channel_b(1, 1, 1.0, 2.0, 0);
        let c = c.unwrap();
        assert_eq!((c.kind, c.x, c.y, c.arg), (2, 10, 6, 1));
        close(c.value, 15.0);
        assert_eq!(s, 1);
        let (c, s) = r632km_44b0f0_channel_b(1, 0, 2.0, 0.0, 0);
        let c = c.unwrap();
        assert_eq!((c.kind, c.x, c.y, c.arg), (4, 10, 6, 1));
        close(c.value, 20.0);
        assert_eq!(s, 1);
        let (c, s) = r632km_44b0f0_channel_b(0, 1, 0.0, 3.0, 0);
        let c = c.unwrap();
        assert_eq!((c.kind, c.x, c.y, c.arg), (4, 10, 6, 1));
        close(c.value, 30.0);
        assert_eq!(s, 1);
        let (c, s) = r632km_44b0f0_channel_b(1, 2, 1.0, 3.0, 0);
        let c = c.unwrap();
        assert_eq!((c.kind, c.x, c.y, c.arg), (2, 10, 6, 2));
        close(c.value, 20.0);
        assert_eq!(s, 1);
        let (c, s) = r632km_44b0f0_channel_b(0, 0, 0.0, 0.0, 1);
        let c = c.unwrap();
        assert_eq!((c.kind, c.x, c.y, c.arg), (5, 10, 6, 0));
        close(c.value, 0.0);
        assert_eq!(s, 0);
        let (c, s) = r632km_44b0f0_channel_b(0, 0, 0.0, 0.0, 0);
        assert!(c.is_none());
        assert_eq!(s, 0);
    }
}
