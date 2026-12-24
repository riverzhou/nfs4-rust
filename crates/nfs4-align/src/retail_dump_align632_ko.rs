//! Round 632 Batch KO -- dump-numeric alignment of 12 functions (779..801 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays body, the byte-pinned code in the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`; never raw VA indexing), and the state
//! extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (9518 bytes total).  The
//! const tables below are the dumped globals/immediates that drive the models;
//! `R632KO_OBS` holds the observed value in each of the seven dumps in `R632KO_DUMPS`
//! order.  The tests are table-driven over those constants.

#![allow(dead_code)]

pub const R632KO_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R632KoFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R632KO_FUNCS: [R632KoFn; 12] = [
    R632KoFn {
        name: "sub_520880",
        ea: 0x0052_0880,
        size: 779,
        sha256: "dbfac1681b54bd755fd8950cdeea6a7965babcda808b316e8f2db0e84c681042",
        fnv64: 0xE458_89D9_3703_CFCE,
        semantic: "scoreboard column draw: four header rows (530080+sprintf, 520E40 at 0xFF00FFFF) over column pairs (0,1)(1,3)(3,4)(4,5) at y=v25[8]; for i<dword_741404[0]: item=4A5850(0,i,0,0), y=i*v25[7]+v25[6], eid=item[171]; left 4A4EF0/530080(id==1) at color 0xFFAAAAAA else -1 across (v25[0],v25[1]); separator at y-v25[9] (color 0xFFFFFF00 if byte[item+504]&4 else -1) across (v25[1],v25[3]); right-anchored separator at y+v25[9] color -1 across (v25[2],v25[3]); right 52C270/530080(id==1, v25[4]) at 0xFFAA0000 else -1 across (v25[3],v25[4]); bottom rule at y across (v25[4],v25[5]); returns final i",
        test: "r632ko_520880_scoreboard_columns",
    },
    R632KoFn {
        name: "sub_43FD10",
        ea: 0x0043_FD10,
        size: 787,
        sha256: "160158e467161b1fb00103bf3195605ef6efa1d5abfbe922f4f7f4803957a754",
        fnv64: 0xCB17_9DE5_90DE_73C5,
        semantic: "profile setup: idx=43E1D0(dword[a1+12]); -1 -> 43DB90(dword[a1+12],8), 4414E0; entry=660FBC+68*idx (17 dwords): dword[a1+200]=entry[15], a1[20..28]=entry[1..3], kind=entry[0]; kind 1/3: a1[228]=1, a1[8]=a1[4], copy 36 B from 5C3A3C to a1+44, 43BB50(a1,a1+20), f[a1+84]=entry[13], kind 3 also 43ECA0(a1,a1+20,?,6.0); kind 2: a1[228]=0, copy entry+16 36 B, f84=entry[13], 43ECA0(a1,a1+20,0,6.0); kind 4..10: 43DB90(dword[a1+12], codes 9,2,7,10,12,13,14), 4414E0; default: a1[228]=0, copy entry+16, f84=entry[13]; returns a1 / 4414E0",
        test: "r632ko_43fd10_profile_dispatch",
    },
    R632KoFn {
        name: "sub_46E630",
        ea: 0x0046_E630,
        size: 788,
        sha256: "5e1ff7dd5d99daafc8b8f508037e4a4f729021364080c86f3b7a932e732744c3",
        fnv64: 0x674C_EA84_5FAC_E2AE,
        semantic: "add 136-byte item (34 dwords) to table 68844C: gate count=689DB0<30 && a1<16 && 689448[a1]!=0 && 68952C[34*a1]&8; ms = a2[13]==0xFFFFFF ? -1 : 1000*a2[13] -> +8; +16=a2[14]; +20 = a2[16]==-1 ? -1 : a2[16]+48; +24=a2[17]; +28 = a2[15]==0/1 ? 1 : 2; +32=&689DB4 (a2[15]==1 -> 689DB4=4, else 0, mode 2 also 689DB8=4); +36 -> record+120; +44 = kind flag (0:4,1:8,2:16,3..7:16,8/10/11/12:24,9:48); +48=record+52; copy 48 B a2+1 -> +52; +120=100*a2[18]; +132=*a2; base +0=52,+4=34,+12=2000; virtual table off_5B2BD0[*a2] call +72 must return 0; 46EAF0; return 689DB0++",
        test: "r632ko_46e630_enqueue_item",
    },
    R632KoFn {
        name: "sub_424750",
        ea: 0x0042_4750,
        size: 791,
        sha256: "0a3a6edc55dbc9e692271414101256aa861c0e3438e6e500d4220cd4700ebbc3",
        fnv64: 0x8C1F_A0BB_FC12_685A,
        semantic: "backfire timer: gate flag 7C4BEC==1 (v28) and a3?49152:0x3FFF; pos=a1[62] in [752,990] -> e=5CEBC0+28*a1[122]; count!=0: decrement word[e+8], on 0 -> 42E1F0(byte[e+13]), word[e+8]=word[e+10], --count; else rand()%8000>7925: kind=rand()%3+17; kind 19 -> count=1 else rand()%5+3; reload=(rand&0xF)+16; byte13=(rand&0x3F)+64; byte14=(rand&0x3F)+64; e[1] = v28 ? v30 : (7C4CF4 ? (rand&0x3FFF)+49152 : (rand&0x3FFF)+0x2000); after: v29==0 and pos in (223,317)/(355,420)/(785,850): rand()%200>190 -> pitch=rand()&0x7F (gate off consumes one more rand) and 42E1F0(pitch)",
        test: "r632ko_424750_backfire_timers",
    },
    R632KoFn {
        name: "sub_426390",
        ea: 0x0042_6390,
        size: 791,
        sha256: "14abbc89d803472f01e627e73a6399370859982d6ea0baf216fc642800cc4e73",
        fnv64: 0x33B9_59D2_BEE9_0A5F,
        semantic: "four random backfire/lookup blocks keyed on pos=a1[248] and gate=7C4BEC==1: (A) pos in [90,150]/[190,220]/[260,290] -> rand()%8000>7950 -> pitch=rand()&0x7F, delay=rand()%100+28 (gate off +1 rand) -> 42E1F0; (B) pos in [90,290] -> >7950 -> pitch=rand()&0x7F -> 42E1F0; (C) pos<=90 or [350,425] or [600,850] -> >7900 -> pitch=rand()&0x7F, delay=rand()%70+28 (gate off +1, then one more rand) -> 42E1F0; (D) pos in [475,555] -> >7950 -> pitch=rand()&0x7F, delay=rand()%80+28 (gate off +1, then one more rand) -> 42E1F0",
        test: "r632ko_426390_backfire_bands",
    },
    R632KoFn {
        name: "sub_44B500",
        ea: 0x0044_B500,
        size: 794,
        sha256: "c4251cca557f39553de70ca8c8fc3ef8ac7853f99d375fa4f1498faa4569c885",
        fnv64: 0x0792_34B6_043B_8CEA,
        semantic: "lookup id = word[a1+420]!=0 || ptr[a1+80*a2+808]==0 ? dword[a1+472] : byte[ptr[a1+80*a2+812]+8]&0x1F; if dword[a1+2316]!=0: row=216*dword[a1+224]+9*id at 5BFE00 (36 B/lane): active=dword[row+12]; if active: lo=f32[row+4], hi=f32[row+8]; if f[a1+4*a2+0x9BC] <= f32[row+0]: lo/hi mantissa nonzero && f[a1+0x19C] > lo -> 5283A0(a3,a2), a2>=2 -> byte[a1+2560+a2]=byte[row+28], t=(f412-lo)/hi*0.5 clamped to [0,0.5] -> f[a1+4*a2+0x9BC], companion f[a1+4*a2+0x2492]; else (above threshold): 5283A0, if dword[row+16]!=1 -> byte[a1+2560+a2]=byte[row+28]",
        test: "r632ko_44b500_lane_thresholds",
    },
    R632KoFn {
        name: "sub_4161A0",
        ea: 0x0041_61A0,
        size: 795,
        sha256: "706c839e15eb2c1ea34c0e7a54b0361af79e2bba89a24f7a5a2486eb8ad583d5",
        fnv64: 0x9CEF_DCC6_0DCA_08B3,
        semantic: "race message dispatch: primary v7 = 79 if 5CCE24==0, 78 if ==1; return if 87EE74+2>=14; a3==1: !4132E0(2) -> v6=41D060, 87EE68==0 && (i16)v6%16 != (5CCE1E>>16)%16 -> 413420(102), 413F90(2,&v6,a1); 7 -> (v7,84); 8 -> (v7,85); 10 -> (v7,103); 11 -> (v7,104); 13 -> (v7,105); 14 -> speed msg: scale=3.6 if 7C3DC0 in {2,3} or (4 and 7C3C10!=0) else 2.23698997, v8=(int)(f32[a1+2084]*scale), >280..>100 step 20 -> codes 100..91; 15->87; 16->89; 17->90; 18->(v7,87) then v6=41D060, 413F90(2,&v6,a1); default none",
        test: "r632ko_4161a0_race_messages",
    },
    R632KoFn {
        name: "sub_467020",
        ea: 0x0046_7020,
        size: 797,
        sha256: "2753234af9e5277b02b7492515a4bcf0db8c4cfb743e8fd23a44173938255b59",
        fnv64: 0xF456_3484_1B64_8525,
        semantic: "HUD init: 68603C=4673B0, 686034=4676C0, 686038=467340, 684A44=0, width 684A3C=400, pad 684A40=130, x0 684A2C=120, y0 684A30=175, 684A48=684A50=-1; copy asc_594072 '...' -> 683628, 547C8C(175,280); record1=684A54 stride 70 dwords (280 B): kind 4, word6=x0+30=150, word7=20*n+y0+40, +22='...' ptr, word46=0, dword27=0xFF34F9D5; n++; record2: kind 37, word21=3*400/4=300, word22=7, word20=(400>>1)+120-(word10>>17), word19=20*n+175+40, dword23=0xFF002299, dword24=-1, dword22=0; n++; record3: kind 6, dword23=530080(...), 466FA0, word20=(400>>1)+120-(word10>>17), word19=130+175-word22-8; n++; 826074(0), 826070(2,0,1); copy 4FC9D0() and 'games/EAS/NFSHS/NFS4' into memo buffers; call 82606C; 686268=1",
        test: "r632ko_467020_hud_init_records",
    },
    R632KoFn {
        name: "sub_49C010",
        ea: 0x0049_C010,
        size: 798,
        sha256: "e21968d46185c1873a4435520e0b34fb22ab296e47932734a414f63b27ea7188",
        fnv64: 0x1308_CF09_CD45_1DD6,
        semantic: "persona score/notification record: rec=7C4D64+112*dword[a1+488], v41=dword[rec+20]; early out if dword[dword[a1+536]+20]==689FBC or !(byte[a1+504]&1); if 49AAC0(dword[a1+560]): copy rec name to buf+4, 472590(v41) to +15, 473580(v41,0/1) to +271/+527; buf[784]=a1[560], buf[788]=a1[668], buf[796]=(7C4BF4==4), word[800]=1; 49A940(4); v39=49AA50(0); v44 = 2 if v39 && a1[560]<v39[784] else 4; 49ABE0(buf copy); min nonzero of dword[a1+568+4*i], i<7C4CEC(2); if min!=0 && (min<v45 || v45==0): copy rec/name pair -> v34/v35, 49AD30(v36,v34,min,v35,1), return v44|1; return v44",
        test: "r632ko_49c010_persona_notify",
    },
    R632KoFn {
        name: "sub_52A9D0",
        ea: 0x0052_A9D0,
        size: 798,
        sha256: "4ceda8f072007f5d94cec11966488b1b8123d90eb0db81c1c65bf5d200781c4e",
        fnv64: 0xC08F_706C_1CC0_98B9,
        semantic: "10 timer slots of 232 B (58 dwords) at 8981C4: if slot[0]!=0: v5=52A200(slot); if *slot[10]==0x6544414D: slot[7]+=slot[49]; slot[6]+=slot[7]>>16; word[30]=0; 52E200; slot[10]=52A260; null -> 52ACF0, return 1; while slot[6]-v5<67: step again until ptr null or *ptr==0x6B44414D, null -> return 1; v2=52A0E0(slot); !=0: 5569C0, tiles 16x16 over slot[50]/slot[51], first tile sets v3=52A2D0(slot,52A200(slot)); if *slot[10]!=0x6544414D slot[12]=v2; 52E200, 52A120(slot,slot[6]), 52A230, step, null -> return 1; else 52A2D0(slot,52A200(slot)); return 0",
        test: "r632ko_52a9d0_timer_slots",
    },
    R632KoFn {
        name: "sub_484610",
        ea: 0x0048_4610,
        size: 799,
        sha256: "b7041f8f6698e283f211883838ccab99ced206f9e0e52e7d94f383a45041b95c",
        fnv64: 0x5909_4885_F0E3_7745,
        semantic: "HUD hint: only if 726CF8!=0 || 726E5C!=0; v2=481880(), -1 -> 482770() -> 726BD0=-1/1 else 726BD0=0; if v2==-1 || v2!=5B7604 || 726BD0==-1: 5B7604=-1; 5B8468=0.9f; if 5B7604==-1: if 726BD4==821B30 && 726BD8==821B34 && 9E6D54>726BEC && 5B7604!=v2: 5B7604=v2, 726BF0=0, 726BF4=*(table+4*v2) (726BD0==1 -> 726E5C else 726CF8); 49F1F0(&v1,0): v3=v1+3, 726BE4=v0+14, 726BE8=v3, 726BDC=min(821B30, 630-(v0+14)), 726BE0=821B34+22 or 821B34-v3-8 if v3+821B34+22>460; else 726BD4/BD8=821B30/34, 726BEC=9E6D54+100; if 726BF4!=0: 5B7604==-1 ? alpha=max(alpha-15,0) & clear when <=0 : alpha=min(alpha+10,255); draw (alpha<<24)+0x00ACFFFF and 9DC2FB+0x1000000*alpha, 537950(alpha<<24), 729284!=0 ? 49F990(0,0xFF488CFD) : 49F1A0(726BE0-1,330,...); 5B8468=1.0f",
        test: "r632ko_484610_hint_fade",
    },
    R632KoFn {
        name: "sub_4309A0",
        ea: 0x0043_09A0,
        size: 801,
        sha256: "1f6243bf3af4c74ebf0731590352a6b5289cffedc008d15fafed81a6d1765f51",
        fnv64: 0x13FA_74BA_08F4_6F54,
        semantic: "glow pass: 4 systems (5CBD4C, 132 dwords each) x 3 lights (v21=base+11+39*j); 54BB90 output: require v15 in [-2.0,100.0], |v14[0]|<=100.0, v21[38]!=0; v24 = *v21 ? v21+2 (3x3 basis) : 5C3A3C; v10=v15-86FA98; if *(v21[38]+88)!=0 && 853B5C < v21[1]: color bits 0x7FFFFF00/0xFFFF7F7F, slot=853B5C+i, alpha=(i&2)?1.0:0.5, angle=(i%12)*(1/12), rand, 4E9740, pos = basis*(v21[38]+92..100) + v21[11..13]; 4E3020(pos, slot, alpha,...); 4E3020(pos, -1, 0.2,...); return 4F0240(...)",
        test: "r632ko_4309a0_glow_lights",
    },
];

pub const R632KO_TOTAL_BYTES: u32 = 9518;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R632KO_DUMPS)
// ---------------------------------------------------------------------------

pub struct R632KoObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R632KO_OBS: &[R632KoObs] = &[
    R632KoObs {
        label: "520880.alpha",
        ea: 0x007CB074,
        vals: [
            0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x0, 0x402CCCCD,
        ],
    },
    R632KoObs {
        label: "520880.count",
        ea: 0x00741404,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "43FD10.kind0",
        ea: 0x00660FBC,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1],
    },
    R632KoObs {
        label: "43FD10.f84_0",
        ea: 0x00660FF0,
        vals: [
            0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x0, 0x3F800000,
        ],
    },
    R632KoObs {
        label: "43FD10.a200_0",
        ea: 0x00660FF8,
        vals: [0x2D, 0x2D, 0x2D, 0x2D, 0x2D, 0x0, 0x2D],
    },
    R632KoObs {
        label: "43FD10.kind1",
        ea: 0x00661000,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "43FD10.f84_1",
        ea: 0x00661034,
        vals: [
            0x3FCE6BDC, 0x3FCE6BDC, 0x3FCE6BDC, 0x3FCE6BDC, 0x3FCE6BDC, 0x0, 0x3FCE6BDC,
        ],
    },
    R632KoObs {
        label: "43FD10.a200_1",
        ea: 0x0066103C,
        vals: [0x11C, 0x11C, 0x11C, 0x11C, 0x11C, 0x0, 0x11C],
    },
    R632KoObs {
        label: "43FD10.identity0",
        ea: 0x005C3A3C,
        vals: [0x3F800000; 7],
    },
    R632KoObs {
        label: "43FD10.identity1",
        ea: 0x005C3A40,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "46E630.count",
        ea: 0x00689DB0,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "46E630.db4",
        ea: 0x00689DB4,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "46E630.db8",
        ea: 0x00689DB8,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "46E630.flags0",
        ea: 0x0068952C,
        vals: [0x1; 7],
    },
    R632KoObs {
        label: "46E630.ptr0",
        ea: 0x00689448,
        vals: [
            0xDB97664, 0x181A2F1C, 0x181929AC, 0x1819DC8C, 0x18185D44, 0x6FEDBE4, 0x17FB5514,
        ],
    },
    R632KoObs {
        label: "46E630.off0",
        ea: 0x005B2BD0,
        vals: [0x5C95D0; 7],
    },
    R632KoObs {
        label: "424750.gate",
        ea: 0x007C4BEC,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "424750.cf4",
        ea: 0x007C4CF4,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "424750.entry",
        ea: 0x005CEBC0,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "426390.gate",
        ea: 0x007C4BEC,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "44B500.half_lo",
        ea: 0x00593255,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "44B500.half_hi",
        ea: 0x00593259,
        vals: [0x3FE00000; 7],
    },
    R632KoObs {
        label: "44B500.half",
        ea: 0x0059325D,
        vals: [0x3F000000; 7],
    },
    R632KoObs {
        label: "44B500.flag0",
        ea: 0x005BFE10,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "44B500.byte7_0",
        ea: 0x005BFE1C,
        vals: [0x1; 7],
    },
    R632KoObs {
        label: "44B500.byte8_0",
        ea: 0x005BFE20,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "44B500.f0_0",
        ea: 0x005BFE00,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "44B500.lo_2",
        ea: 0x005BFE4C,
        vals: [0x40A00000; 7],
    },
    R632KoObs {
        label: "44B500.hi_2",
        ea: 0x005BFE50,
        vals: [0x41A00000; 7],
    },
    R632KoObs {
        label: "44B500.active_2",
        ea: 0x005BFE54,
        vals: [0x4; 7],
    },
    R632KoObs {
        label: "44B500.f4_2",
        ea: 0x005BFE58,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "44B500.byte7_2",
        ea: 0x005BFE64,
        vals: [0x7; 7],
    },
    R632KoObs {
        label: "44B500.byte8_2",
        ea: 0x005BFE68,
        vals: [0x4; 7],
    },
    R632KoObs {
        label: "4161A0.mode",
        ea: 0x005CCE24,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "4161A0.limit",
        ea: 0x0087EE74,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "4161A0.gate68",
        ea: 0x0087EE68,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "4161A0.sample16",
        ea: 0x005CCE1E,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "4161A0.scaleA",
        ea: 0x00591DA8,
        vals: [0x40666666; 7],
    },
    R632KoObs {
        label: "4161A0.scaleB",
        ea: 0x00591DAC,
        vals: [0x400F2AD8; 7],
    },
    R632KoObs {
        label: "4161A0.view",
        ea: 0x007C3DC0,
        vals: [0x4; 7],
    },
    R632KoObs {
        label: "4161A0.z10",
        ea: 0x007C3C10,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "467020.ptr0",
        ea: 0x0068603C,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "467020.ptr1",
        ea: 0x00686034,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "467020.ptr2",
        ea: 0x00686038,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "467020.w",
        ea: 0x00684A3C,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "467020.pad_h",
        ea: 0x00684A40,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "467020.x0",
        ea: 0x00684A2C,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "467020.y0",
        ea: 0x00684A30,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "467020.inited",
        ea: 0x00686268,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "49C010.sentinel",
        ea: 0x00689FBC,
        vals: [0x16; 7],
    },
    R632KoObs {
        label: "49C010.count",
        ea: 0x007C4CEC,
        vals: [0x2; 7],
    },
    R632KoObs {
        label: "49C010.z4",
        ea: 0x007C4BF4,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "49C010.name0",
        ea: 0x007C4D64,
        vals: [0x65766952; 7],
    },
    R632KoObs {
        label: "49C010.v41_0",
        ea: 0x007C4D78,
        vals: [0xA; 7],
    },
    R632KoObs {
        label: "49C010.name1",
        ea: 0x007C4DD4,
        vals: [
            0x656341, 0x646C6957, 0x65726353, 0x656341, 0x65676F42, 0x65676F42, 0x646C6957,
        ],
    },
    R632KoObs {
        label: "49C010.v41_1",
        ea: 0x007C4DE8,
        vals: [0x7, 0x0, 0xA, 0x7, 0x7, 0x0, 0x7],
    },
    R632KoObs {
        label: "49C010.name2",
        ea: 0x007C4E44,
        vals: [
            0x65676F42, 0x65656C53, 0x656341, 0x65676F42, 0x6C6C7542, 0x65656C53, 0x6C6C7542,
        ],
    },
    R632KoObs {
        label: "49C010.v41_2",
        ea: 0x007C4E58,
        vals: [0x6, 0x7, 0x7, 0x6, 0x0, 0xA, 0xA],
    },
    R632KoObs {
        label: "52A9D0.active0",
        ea: 0x008981C4,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "52A9D0.active1",
        ea: 0x008982AC,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "52A9D0.active2",
        ea: 0x00898394,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "52A9D0.active3",
        ea: 0x0089847C,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "52A9D0.active4",
        ea: 0x00898564,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "52A9D0.active5",
        ea: 0x0089864C,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "52A9D0.active6",
        ea: 0x00898734,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "52A9D0.active7",
        ea: 0x0089881C,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "52A9D0.active8",
        ea: 0x00898904,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "52A9D0.active9",
        ea: 0x008989EC,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "484610.enable0",
        ea: 0x00726CF8,
        vals: [0x72B6BC; 7],
    },
    R632KoObs {
        label: "484610.enable1",
        ea: 0x00726E5C,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "484610.sel",
        ea: 0x005B7604,
        vals: [0x0, 0x0, 0x0, 0x0, 0x0, 0xFFFFFFFF, 0xFFFFFFFF],
    },
    R632KoObs {
        label: "484610.bd0",
        ea: 0x00726BD0,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "484610.tint",
        ea: 0x005B8468,
        vals: [0x3F800000; 7],
    },
    R632KoObs {
        label: "484610.bd4",
        ea: 0x00726BD4,
        vals: [0x167; 7],
    },
    R632KoObs {
        label: "484610.bd8",
        ea: 0x00726BD8,
        vals: [0xCA; 7],
    },
    R632KoObs {
        label: "484610.w30",
        ea: 0x00821B30,
        vals: [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38],
    },
    R632KoObs {
        label: "484610.w34",
        ea: 0x00821B34,
        vals: [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67],
    },
    R632KoObs {
        label: "484610.now",
        ea: 0x009E6D54,
        vals: [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650],
    },
    R632KoObs {
        label: "484610.deadline",
        ea: 0x00726BEC,
        vals: [0x479, 0x462, 0x465, 0x464, 0x466, 0x8DF, 0xC82],
    },
    R632KoObs {
        label: "484610.alpha",
        ea: 0x00726BF0,
        vals: [0xBE, 0xBE, 0xC8, 0xC8, 0xB4, 0x0, 0x0],
    },
    R632KoObs {
        label: "484610.hold",
        ea: 0x00726BF4,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "484610.flag729284",
        ea: 0x00729284,
        vals: [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1],
    },
    R632KoObs {
        label: "484610.bd0_x",
        ea: 0x00726BE0,
        vals: [0xE0, 0xE0, 0xE0, 0xE0, 0xE0, 0x0, 0x0],
    },
    R632KoObs {
        label: "484610.bd4_x",
        ea: 0x00726BE4,
        vals: [0xC9, 0xC9, 0xC9, 0xC9, 0xC9, 0x0, 0x0],
    },
    R632KoObs {
        label: "484610.bd8_x",
        ea: 0x00726BE8,
        vals: [0xF, 0xF, 0xF, 0xF, 0xF, 0x0, 0x0],
    },
    R632KoObs {
        label: "4309A0.sys0",
        ea: 0x005CBD4C,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "4309A0.y0",
        ea: 0x0086FA98,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "4309A0.lo_lo",
        ea: 0x005927F4,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "4309A0.lo_hi",
        ea: 0x005927F8,
        vals: [0xC0000000; 7],
    },
    R632KoObs {
        label: "4309A0.hi_lo",
        ea: 0x005927FC,
        vals: [0x0; 7],
    },
    R632KoObs {
        label: "4309A0.hi_hi",
        ea: 0x00592800,
        vals: [0x40590000; 7],
    },
    R632KoObs {
        label: "4309A0.phase_step",
        ea: 0x00592804,
        vals: [0x3DAAAAAB; 7],
    },
    R632KoObs {
        label: "4309A0.clock",
        ea: 0x00853B5C,
        vals: [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0x0, 0x1D6],
    },
];

pub fn r632ko_obs(label: &str) -> [u32; 7] {
    for o in R632KO_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// 520880 -- scoreboard column draw
// ---------------------------------------------------------------------------

pub const R632KO_520880_COL_HEADER: u32 = 0xFF00_FFFF;
pub const R632KO_520880_COL_LEFT_ALT: u32 = 0xFFAA_AAAA;
pub const R632KO_520880_COL_RIGHT_ALT: u32 = 0xFFAA_0000;
pub const R632KO_520880_COL_SEP_ALT: u32 = 0xFFFF_FF00;
pub const R632KO_520880_COL_EMPTY: u32 = 0xFFFF_FFFF;
pub const R632KO_520880_HEADER_PAIRS: [(u8, u8); 4] = [(0, 1), (1, 3), (3, 4), (4, 5)];
pub const R632KO_520880_ITEM_ENGINE_DWORD: u32 = 171;
pub const R632KO_520880_ITEM_FLAG_BYTE: u32 = 504;
pub const R632KO_520880_ITEM_FLAG_BIT: u32 = 4;

pub fn r632ko_520880_row_y(i: i32, stride: i32, top: i32) -> i32 {
    i * stride + top
}

pub fn r632ko_520880_sep_y(row_y: i32, gap: i32, below: bool) -> i32 {
    if below {
        row_y + gap
    } else {
        row_y - gap
    }
}

pub fn r632ko_520880_left_color(engine_id: u32) -> u32 {
    if engine_id == 1 {
        R632KO_520880_COL_LEFT_ALT
    } else {
        R632KO_520880_COL_EMPTY
    }
}

pub fn r632ko_520880_right_color(engine_id: u32) -> u32 {
    if engine_id == 1 {
        R632KO_520880_COL_RIGHT_ALT
    } else {
        R632KO_520880_COL_EMPTY
    }
}

pub fn r632ko_520880_sep_color(flags: u32) -> u32 {
    if flags & R632KO_520880_ITEM_FLAG_BIT != 0 {
        R632KO_520880_COL_SEP_ALT
    } else {
        R632KO_520880_COL_EMPTY
    }
}

// ---------------------------------------------------------------------------
// 43FD10 -- profile table dispatch (68-byte / 17-dword entries at 660FBC)
// ---------------------------------------------------------------------------

pub const R632KO_43FD10_BASE: u32 = 0x0066_0FBC;
pub const R632KO_43FD10_STRIDE: u32 = 68;
pub const R632KO_43FD10_FIELDS: u32 = 17;
pub const R632KO_43FD10_ACTION_DWORD: u32 = 200;
pub const R632KO_43FD10_FLOAT_DWORD: u32 = 84;
pub const R632KO_43FD10_FLAG_DWORD: u32 = 228;
pub const R632KO_43FD10_COPY_DST: u32 = 44;
pub const R632KO_43FD10_COPY_BYTES: u32 = 36;
pub const R632KO_43FD10_COPY_SRC_OFF: u32 = 16;
pub const R632KO_43FD10_IDENTITY: u32 = 0x005C_3A3C;
pub const R632KO_43FD10_ERROR_CODE_FATAL: u32 = 8;
pub const R632KO_43FD10_ERROR_CODES: [u32; 7] = [9, 2, 7, 10, 12, 13, 14];
pub const R632KO_43FD10_CASE3_ARG: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R632Ko43Action {
    Type1,
    Type2,
    Type3,
    Error(u32),
    Default,
}

pub fn r632ko_43fd10_action(kind: u32) -> R632Ko43Action {
    match kind {
        1 => R632Ko43Action::Type1,
        2 => R632Ko43Action::Type2,
        3 => R632Ko43Action::Type3,
        4..=10 => R632Ko43Action::Error(R632KO_43FD10_ERROR_CODES[(kind - 4) as usize]),
        _ => R632Ko43Action::Default,
    }
}

pub fn r632ko_43fd10_type1(kind: u32) -> bool {
    kind == 1 || kind == 3
}

#[derive(Clone, Copy, Debug)]
pub struct R632Ko43Entry {
    pub kind: [u32; 7],
    pub f84: [u32; 7],
    pub a200: [u32; 7],
    pub next: [u32; 7],
}

pub const R632KO_43FD10_ENTRIES: [R632Ko43Entry; 7] = [
    R632Ko43Entry {
        kind: [1, 1, 1, 1, 1, 0, 1],
        f84: [
            0x3F80_0000,
            0x3F80_0000,
            0x3F80_0000,
            0x3F80_0000,
            0x3F80_0000,
            0,
            0x3F80_0000,
        ],
        a200: [45, 45, 45, 45, 45, 0, 45],
        next: [60, 60, 60, 60, 60, 0, 60],
    },
    R632Ko43Entry {
        kind: [0, 0, 0, 0, 0, 0, 0],
        f84: [
            0x3FCE_6BDC,
            0x3FCE_6BDC,
            0x3FCE_6BDC,
            0x3FCE_6BDC,
            0x3FCE_6BDC,
            0,
            0x3FCE_6BDC,
        ],
        a200: [284, 284, 284, 284, 284, 0, 284],
        next: [320, 320, 320, 320, 320, 0, 320],
    },
    R632Ko43Entry {
        kind: [1; 7],
        f84: [0x3F50_C536; 7],
        a200: [295; 7],
        next: [310; 7],
    },
    R632Ko43Entry {
        kind: [1; 7],
        f84: [0x4098_F3D4; 7],
        a200: [557; 7],
        next: [572; 7],
    },
    R632Ko43Entry {
        kind: [1; 7],
        f84: [0x4032_B670; 7],
        a200: [750; 7],
        next: [765; 7],
    },
    R632Ko43Entry {
        kind: [1; 7],
        f84: [0x3F9F_FFFE; 7],
        a200: [1020; 7],
        next: [1042; 7],
    },
    R632Ko43Entry {
        kind: [1; 7],
        f84: [0x40D9_77A8; 7],
        a200: [392; 7],
        next: [407; 7],
    },
];

pub fn r632ko_43fd10_entry_offset(idx: u32) -> u32 {
    R632KO_43FD10_BASE + R632KO_43FD10_STRIDE * idx
}

// ---------------------------------------------------------------------------
// 46E630 -- enqueue 136-byte (34-dword) item into 68844C
// ---------------------------------------------------------------------------

pub const R632KO_46E630_MAX: u32 = 30;
pub const R632KO_46E630_SLOTS: u32 = 16;
pub const R632KO_46E630_REC_DWORDS: u32 = 34;
pub const R632KO_46E630_REC_BYTES: u32 = 136;
pub const R632KO_46E630_KIND_FLAGS: [u32; 13] = [4, 8, 16, 16, 16, 16, 16, 16, 24, 48, 24, 24, 24];
pub const R632KO_46E630_SENTINEL: u32 = 0x00FF_FFFF;
pub const R632KO_46E630_O_BASE: u32 = 0;
pub const R632KO_46E630_O_KIND: u32 = 4;
pub const R632KO_46E630_O_MS: u32 = 8;
pub const R632KO_46E630_O_2000: u32 = 12;
pub const R632KO_46E630_O_FLAGS: u32 = 44;
pub const R632KO_46E630_O_COPY: u32 = 52;
pub const R632KO_46E630_COPY_BYTES: u32 = 48;
pub const R632KO_46E630_O_SCORE: u32 = 120;
pub const R632KO_46E630_O_A2_0: u32 = 132;
pub const R632KO_46E630_BASE_CONST: u32 = 52;
pub const R632KO_46E630_STRIDE_CONST: u32 = 34;
pub const R632KO_46E630_2000_CONST: u32 = 2000;

pub fn r632ko_46e630_gate(count: u32, slot: u32, slot_ptr: u32, flags: u32) -> bool {
    count < R632KO_46E630_MAX && slot < R632KO_46E630_SLOTS && slot_ptr != 0 && (flags & 8) != 0
}

pub fn r632ko_46e630_flag(kind: u32) -> Option<u32> {
    R632KO_46E630_KIND_FLAGS.get(kind as usize).copied()
}

pub fn r632ko_46e630_ms(v: u32) -> i32 {
    if v == R632KO_46E630_SENTINEL {
        -1
    } else {
        v as i32 * 1000
    }
}

pub fn r632ko_46e630_level(v: u32) -> i32 {
    if v == u32::MAX {
        -1
    } else {
        v as i32 + 48
    }
}

pub fn r632ko_46e630_pct(v: u32) -> i32 {
    v as i32 * 100
}

/// (a1+28 value, 689DB4, 689DB8==4)
pub fn r632ko_46e630_mode(mode: u32) -> (u32, u32, bool) {
    match mode {
        0 => (1, 0, false),
        1 => (1, 4, false),
        _ => (2, 0, true),
    }
}

pub fn r632ko_46e630_copy_dst(slot: u32) -> u32 {
    slot * R632KO_46E630_REC_BYTES + R632KO_46E630_O_COPY
}

pub fn r632ko_46e630_score_dst(slot: u32) -> u32 {
    slot * R632KO_46E630_REC_BYTES + R632KO_46E630_O_SCORE
}

// ---------------------------------------------------------------------------
// 424750 -- backfire timer / random roll
// ---------------------------------------------------------------------------

pub const R632KO_424750_POS_LO: i32 = 752;
pub const R632KO_424750_POS_HI: i32 = 990;
pub const R632KO_424750_ENTRY_BYTES: u32 = 28;
pub const R632KO_424750_RAND_MOD: u32 = 0x1F40;
pub const R632KO_424750_TRIGGER: u32 = 0x1EF5;
pub const R632KO_424750_KIND_BASE: u32 = 17;
pub const R632KO_424750_KIND_MOD: u32 = 3;
pub const R632KO_424750_KIND_19: u8 = 19;
pub const R632KO_424750_COUNT_MOD: u32 = 5;
pub const R632KO_424750_COUNT_BASE: u32 = 3;
pub const R632KO_424750_RELOAD_MASK: u32 = 0xF;
pub const R632KO_424750_RELOAD_BASE: u32 = 16;
pub const R632KO_424750_PITCH_MASK: u32 = 0x3F;
pub const R632KO_424750_PITCH_BASE: u32 = 64;
pub const R632KO_424750_GATE_ON: u32 = 49152;
pub const R632KO_424750_GATE_OFF: u32 = 0x3FFF;
pub const R632KO_424750_PARAM_MASK: u32 = 0x3FFF;
pub const R632KO_424750_PARAM_BASE: u32 = 0x2000;
pub const R632KO_424750_PARAM_HI: u32 = 49152;
pub const R632KO_424750_SECOND_MOD: u32 = 0xC8;
pub const R632KO_424750_SECOND_TRIGGER: u32 = 0xBE;
pub const R632KO_424750_SECOND_PITCH_MASK: u32 = 0x7F;
pub const R632KO_424750_FALLBACK_RANGES: [(i32, i32); 3] = [(223, 317), (355, 420), (785, 850)];

pub fn r632ko_424750_main_range(pos: i32) -> bool {
    (R632KO_424750_POS_LO..=R632KO_424750_POS_HI).contains(&pos)
}

pub fn r632ko_424750_fallback_range(pos: i32) -> bool {
    R632KO_424750_FALLBACK_RANGES
        .iter()
        .any(|&(lo, hi)| pos > lo && pos < hi)
}

pub fn r632ko_424750_rand_hit(rem: u32) -> bool {
    rem > R632KO_424750_TRIGGER
}

pub fn r632ko_424750_second_hit(rem: u32) -> bool {
    rem > R632KO_424750_SECOND_TRIGGER
}

pub fn r632ko_424750_kind(rand3: u32) -> u8 {
    (rand3 % R632KO_424750_KIND_MOD + R632KO_424750_KIND_BASE) as u8
}

pub fn r632ko_424750_count(kind: u8, rand5: u32) -> u32 {
    if kind == R632KO_424750_KIND_19 {
        1
    } else {
        rand5 % R632KO_424750_COUNT_MOD + R632KO_424750_COUNT_BASE
    }
}

pub fn r632ko_424750_reload(rand16: u32) -> u16 {
    (rand16 & R632KO_424750_RELOAD_MASK) as u16 + R632KO_424750_RELOAD_BASE as u16
}

pub fn r632ko_424750_pitch(rand6: u32) -> u8 {
    (rand6 & R632KO_424750_PITCH_MASK) as u8 + R632KO_424750_PITCH_BASE as u8
}

pub fn r632ko_424750_param(gate: bool, a3_nonzero: bool, cf4: bool, rand14: u32) -> u32 {
    if gate {
        if a3_nonzero {
            R632KO_424750_GATE_ON
        } else {
            R632KO_424750_GATE_OFF
        }
    } else if cf4 {
        (rand14 & R632KO_424750_PARAM_MASK) + R632KO_424750_PARAM_HI
    } else {
        (rand14 & R632KO_424750_PARAM_MASK) + R632KO_424750_PARAM_BASE
    }
}

/// decrement word[e+8]; when it reaches 0 reload word[e+10] and return true.
pub fn r632ko_424750_tick(timer: u16, reload: u16) -> (u16, bool) {
    let t = timer.wrapping_sub(1);
    if t == 0 {
        (reload, true)
    } else {
        (t, false)
    }
}

// ---------------------------------------------------------------------------
// 426390 -- four random backfire bands keyed on pos = a1[248]
// ---------------------------------------------------------------------------

pub const R632KO_426390_MOD: u32 = 0x1F40;
pub const R632KO_426390_TRIG_A: u32 = 0x1F0E;
pub const R632KO_426390_TRIG_C: u32 = 0x1EDC;
pub const R632KO_426390_TRIG_D: u32 = 0x1F0E;
pub const R632KO_426390_DELAY_BASE: u32 = 28;
pub const R632KO_426390_DELAY_MOD_A: u32 = 0x64;
pub const R632KO_426390_DELAY_MOD_C: u32 = 0x46;
pub const R632KO_426390_DELAY_MOD_D: u32 = 0x50;
pub const R632KO_426390_PITCH_MASK: u32 = 0x7F;
pub const R632KO_426390_RANGES_A: [(i32, i32); 3] = [(90, 150), (190, 220), (260, 290)];
pub const R632KO_426390_RANGE_B: (i32, i32) = (90, 290);
pub const R632KO_426390_RANGES_C: [(i32, i32); 2] = [(350, 425), (600, 850)];
pub const R632KO_426390_RANGE_C_LO: i32 = 90;
pub const R632KO_426390_RANGE_D: (i32, i32) = (475, 555);

pub fn r632ko_426390_in_a(pos: i32) -> bool {
    R632KO_426390_RANGES_A
        .iter()
        .any(|&(lo, hi)| (lo..=hi).contains(&pos))
}

pub fn r632ko_426390_in_b(pos: i32) -> bool {
    (R632KO_426390_RANGE_B.0..=R632KO_426390_RANGE_B.1).contains(&pos)
}

pub fn r632ko_426390_in_c(pos: i32) -> bool {
    pos <= R632KO_426390_RANGE_C_LO
        || R632KO_426390_RANGES_C
            .iter()
            .any(|&(lo, hi)| (lo..=hi).contains(&pos))
}

pub fn r632ko_426390_in_d(pos: i32) -> bool {
    (R632KO_426390_RANGE_D.0..=R632KO_426390_RANGE_D.1).contains(&pos)
}

pub fn r632ko_426390_trigger(rem: u32, threshold: u32) -> bool {
    rem > threshold
}

pub fn r632ko_426390_pitch(rand: u32) -> u32 {
    rand & R632KO_426390_PITCH_MASK
}

pub fn r632ko_426390_delay_a(rand: u32) -> u32 {
    rand % R632KO_426390_DELAY_MOD_A + R632KO_426390_DELAY_BASE
}

pub fn r632ko_426390_delay_c(rand: u32) -> u32 {
    rand % R632KO_426390_DELAY_MOD_C + R632KO_426390_DELAY_BASE
}

pub fn r632ko_426390_delay_d(rand: u32) -> u32 {
    rand % R632KO_426390_DELAY_MOD_D + R632KO_426390_DELAY_BASE
}

/// gate == true means 7C4BEC==1: the leading rand() is skipped.
pub fn r632ko_426390_gate_draws(gate: bool) -> u32 {
    if gate {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 44B500 -- 36-byte / 9-dword lane rows at 5BFE00 (216 dwords per state)
// ---------------------------------------------------------------------------

pub const R632KO_44B500_BASE: u32 = 0x005B_FE00;
pub const R632KO_44B500_ROW_BYTES: u32 = 36;
pub const R632KO_44B500_ROW_DWORDS: u32 = 9;
pub const R632KO_44B500_STATE_DWORDS: u32 = 216;
pub const R632KO_44B500_STATE_BYTES: u32 = 864;
pub const R632KO_44B500_O_ACTIVE: u32 = 12;
pub const R632KO_44B500_O_FLAG: u32 = 16;
pub const R632KO_44B500_O_BYTE7: u32 = 28;
pub const R632KO_44B500_O_BYTE8: u32 = 32;
pub const R632KO_44B500_ROW_ID_MASK: u32 = 0x1F;

#[derive(Clone, Copy, Debug)]
pub struct R632Ko44Row {
    pub idx: u32,
    pub f0_bits: u32,
    pub lo_bits: u32,
    pub hi_bits: u32,
    pub active: u32,
    pub f4: u32,
    pub d5: u32,
    pub d6_bits: u32,
    pub b7: u8,
    pub b8: u8,
}

pub const R632KO_44B500_ROWS: [R632Ko44Row; 7] = [
    R632Ko44Row {
        idx: 0,
        f0_bits: 0,
        lo_bits: 0x0000_0000,
        hi_bits: 0x0000_0000,
        active: 0,
        f4: 0,
        d5: 0,
        d6_bits: 0,
        b7: 1,
        b8: 0,
    },
    R632Ko44Row {
        idx: 2,
        f0_bits: 0x0000_0000,
        lo_bits: 0x40A0_0000,
        hi_bits: 0x41A0_0000,
        active: 4,
        f4: 0,
        d5: 2,
        d6_bits: 0x3DCC_CCCD,
        b7: 7,
        b8: 4,
    },
    R632Ko44Row {
        idx: 4,
        f0_bits: 0x3F80_0000,
        lo_bits: 0x40A0_0000,
        hi_bits: 0x41A0_0000,
        active: 12,
        f4: 1,
        d5: 3,
        d6_bits: 0x0000_0000,
        b7: 1,
        b8: 0,
    },
    R632Ko44Row {
        idx: 9,
        f0_bits: 0x0000_0000,
        lo_bits: 0x4100_0000,
        hi_bits: 0x41A0_0000,
        active: 1,
        f4: 0,
        d5: 1,
        d6_bits: 0x3CF5_C28F,
        b7: 16,
        b8: 16,
    },
    R632Ko44Row {
        idx: 25,
        f0_bits: 0x0000_0000,
        lo_bits: 0x40A0_0000,
        hi_bits: 0x41A0_0000,
        active: 10,
        f4: 0,
        d5: 3,
        d6_bits: 0x0000_0000,
        b7: 3,
        b8: 2,
    },
    R632Ko44Row {
        idx: 26,
        f0_bits: 0x0000_0000,
        lo_bits: 0x40A0_0000,
        hi_bits: 0x41A0_0000,
        active: 11,
        f4: 0,
        d5: 11,
        d6_bits: 0x3DCC_CCCD,
        b7: 7,
        b8: 4,
    },
    R632Ko44Row {
        idx: 27,
        f0_bits: 0x0000_0000,
        lo_bits: 0x0000_0000,
        hi_bits: 0x0000_0000,
        active: 11,
        f4: 2,
        d5: 11,
        d6_bits: 0x3C23_D70A,
        b7: 7,
        b8: 0,
    },
];

pub fn r632ko_44b500_row_index(state: u32, id: u32) -> u32 {
    R632KO_44B500_STATE_DWORDS * state + R632KO_44B500_ROW_DWORDS * id
}

pub fn r632ko_44b500_float_index(state: u32, id: u32) -> u32 {
    R632KO_44B500_STATE_BYTES * state + R632KO_44B500_ROW_BYTES * id
}

pub fn r632ko_44b500_row(idx: u32) -> Option<R632Ko44Row> {
    R632KO_44B500_ROWS.iter().copied().find(|r| r.idx == idx)
}

/// FCMP / FCOMP result: CF|PF set == !(current > threshold), unordered included.
pub fn r632ko_44b500_below_threshold(current: f32, threshold: f32) -> bool {
    !(current > threshold)
}

pub fn r632ko_44b500_window_nonzero(lo_bits: u32, hi_bits: u32) -> bool {
    (lo_bits & 0x7FFF_FFFF) != 0 && (hi_bits & 0x7FFF_FFFF) != 0
}

pub fn r632ko_44b500_blend(cur: f32, lo: f32, hi: f32) -> f32 {
    (cur - lo) / hi * 0.5
}

pub fn r632ko_44b500_clamp(v: f32) -> f32 {
    if v < 0.0 {
        0.0
    } else if v > 0.5 {
        0.5
    } else {
        v
    }
}

pub fn r632ko_44b500_update(
    current: f32,
    threshold: f32,
    lo: f32,
    hi: f32,
    field412: f32,
) -> Option<f32> {
    if r632ko_44b500_below_threshold(current, threshold)
        && r632ko_44b500_window_nonzero(lo.to_bits(), hi.to_bits())
        && field412 > lo
    {
        Some(r632ko_44b500_clamp(r632ko_44b500_blend(field412, lo, hi)))
    } else {
        None
    }
}

pub fn r632ko_44b500_override_id(win_flag: u32, lane_ptr: u32, default_id: u32, byte8: u8) -> u32 {
    if win_flag != 0 || lane_ptr == 0 {
        default_id
    } else {
        (byte8 & R632KO_44B500_ROW_ID_MASK as u8) as u32
    }
}

// ---------------------------------------------------------------------------
// 4161A0 -- race message dispatch and speed band
// ---------------------------------------------------------------------------

pub const R632KO_4161A0_EVENT_LIMIT: u32 = 12;
pub const R632KO_4161A0_PRIMARY_MODE0: u16 = 79;
pub const R632KO_4161A0_PRIMARY_MODE1: u16 = 78;
pub const R632KO_4161A0_SPECIAL_MOD: u16 = 16;
pub const R632KO_4161A0_SPECIAL_CODE: u16 = 102;
pub const R632KO_4161A0_SPEED_SCALE_A: f32 = 3.6;
pub const R632KO_4161A0_SPEED_SCALE_B: f32 = 2.236_989_97;
pub const R632KO_4161A0_SPEED_THRESHOLDS: [i32; 10] =
    [280, 260, 240, 220, 200, 180, 160, 140, 120, 100];
pub const R632KO_4161A0_SPEED_CODES: [u16; 10] = [100, 99, 98, 97, 96, 95, 94, 93, 92, 91];

pub fn r632ko_4161a0_events_enabled(v87ee74: u32) -> bool {
    v87ee74 + 2 < 14
}

pub fn r632ko_4161a0_default_primary(mode: u32) -> Option<u16> {
    match mode {
        0 => Some(R632KO_4161A0_PRIMARY_MODE0),
        1 => Some(R632KO_4161A0_PRIMARY_MODE1),
        _ => None,
    }
}

pub fn r632ko_4161a0_uses_v7(event: u32) -> bool {
    matches!(event, 7 | 8 | 10 | 11 | 13 | 18)
}

pub fn r632ko_4161a0_secondary(event: u32) -> u16 {
    match event {
        7 => 84,
        8 => 85,
        10 => 103,
        11 => 104,
        13 => 105,
        15 => 87,
        16 => 89,
        17 => 90,
        18 => 87,
        _ => 0,
    }
}

pub fn r632ko_4161a0_speed_scale(view_mode: u32, z10: u32) -> f32 {
    if view_mode == 2 || view_mode == 3 || (view_mode == 4 && z10 != 0) {
        R632KO_4161A0_SPEED_SCALE_A
    } else {
        R632KO_4161A0_SPEED_SCALE_B
    }
}

pub fn r632ko_4161a0_speed_code(v8: i32) -> Option<u16> {
    for i in 0..R632KO_4161A0_SPEED_THRESHOLDS.len() {
        if v8 > R632KO_4161A0_SPEED_THRESHOLDS[i] {
            return Some(R632KO_4161A0_SPEED_CODES[i]);
        }
    }
    None
}

pub fn r632ko_4161a0_mod16_ne(v6: i16, sample: u32) -> bool {
    (v6 as i32 % 16) != ((sample as i32 >> 16) % 16)
}

// ---------------------------------------------------------------------------
// 467020 -- HUD init records (280-byte / 70-dword records at 684A54)
// ---------------------------------------------------------------------------

pub const R632KO_467020_WIDTH: u32 = 400;
pub const R632KO_467020_PAD_H: u32 = 130;
pub const R632KO_467020_X0: u32 = 120;
pub const R632KO_467020_Y0: u32 = 175;
pub const R632KO_467020_STRIDE_DWORDS: u32 = 70;
pub const R632KO_467020_STRIDE_BYTES: u32 = 280;
pub const R632KO_467020_RECORD_KINDS: [u16; 3] = [4, 37, 6];
pub const R632KO_467020_COL0: u32 = 0xFF34_F9D5;
pub const R632KO_467020_COL1: u32 = 0xFF00_2299;
pub const R632KO_467020_REC0_X: u32 = 150;
pub const R632KO_467020_INIT_TEXT: &[u8] = b"...";
pub const R632KO_467020_PATH: &[u8] = b"games/EAS/NFSHS/NFS4";
pub const R632KO_467020_FN_PTRS: [u32; 3] = [0x0046_73B0, 0x0046_76C0, 0x0046_7340];

pub fn r632ko_467020_rec_y(count: u32) -> u16 {
    (20 * count + R632KO_467020_Y0 + 40) as u16
}

pub fn r632ko_467020_band_width() -> u16 {
    (3 * R632KO_467020_WIDTH / 4) as u16
}

pub fn r632ko_467020_center_x(w10: u32) -> u16 {
    ((R632KO_467020_WIDTH >> 1) + R632KO_467020_X0 - (w10 >> 17)) as u16
}

pub fn r632ko_467020_rec2_y(w22: u32) -> u16 {
    (R632KO_467020_PAD_H + R632KO_467020_Y0 - w22 - 8) as u16
}

// ---------------------------------------------------------------------------
// 49C010 -- 112-byte persona records at 7C4D64
// ---------------------------------------------------------------------------

pub const R632KO_49C010_BASE: u32 = 0x007C_4D64;
pub const R632KO_49C010_STRIDE: u32 = 112;
pub const R632KO_49C010_V41_OFF: u32 = 20;
pub const R632KO_49C010_SENTINEL: u32 = 0x16;
pub const R632KO_49C010_SLOTS: u32 = 2;
pub const R632KO_49C010_BUF_BYTES: u32 = 804;
pub const R632KO_49C010_FLAG_ENABLE_BIT: u8 = 1;
pub const R632KO_49C010_FLAG_PRIORITY: u8 = 2;
pub const R632KO_49C010_FLAG_OTHER: u8 = 4;
pub const R632KO_49C010_FLAG_FIRED: u8 = 1;

pub fn r632ko_49c010_stride(idx: u32) -> u32 {
    R632KO_49C010_STRIDE * idx
}

pub fn r632ko_49c010_early(link20: u32, sentinel: u32) -> bool {
    link20 == sentinel
}

pub fn r632ko_49c010_enabled(flags: u8) -> bool {
    flags & R632KO_49C010_FLAG_ENABLE_BIT != 0
}

pub fn r632ko_49c010_min_slot(slots: &[u32]) -> u32 {
    let mut m = 0u32;
    for &s in slots {
        if s != 0 && (m == 0 || s < m) {
            m = s;
        }
    }
    m
}

pub fn r632ko_49c010_compare_flag(has_prev: bool, my: u32, prev: u32) -> u8 {
    if has_prev && my < prev {
        R632KO_49C010_FLAG_PRIORITY
    } else {
        R632KO_49C010_FLAG_OTHER
    }
}

pub fn r632ko_49c010_priority(base: u8, min: u32, v45: u32) -> u8 {
    if min != 0 && (min < v45 || v45 == 0) {
        base | R632KO_49C010_FLAG_FIRED
    } else {
        base
    }
}

pub fn r632ko_49c010_v76(z4: u32) -> u32 {
    if z4 == 4 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 52A9D0 -- ten 232-byte timer slots at 8981C4
// ---------------------------------------------------------------------------

pub const R632KO_52A9D0_BASE: u32 = 0x0089_81C4;
pub const R632KO_52A9D0_SLOTS: usize = 10;
pub const R632KO_52A9D0_STRIDE_DWORDS: u32 = 58;
pub const R632KO_52A9D0_STRIDE_BYTES: u32 = 232;
pub const R632KO_52A9D0_MAGIC_A: u32 = 0x6544_414D;
pub const R632KO_52A9D0_MAGIC_B: u32 = 0x6B44_414D;
pub const R632KO_52A9D0_GAP: i32 = 67;
pub const R632KO_52A9D0_TILE_STEP: u32 = 16;

pub fn r632ko_52a9d0_advance(t6: i32, f7: i32, inc49: i32) -> (i32, i32) {
    let f = f7.wrapping_add(inc49);
    (t6.wrapping_add(f >> 16), f)
}

pub fn r632ko_52a9d0_catchup(cur: i32, v5: i32) -> bool {
    cur - v5 < R632KO_52A9D0_GAP
}

pub fn r632ko_52a9d0_magic_a(v: u32) -> bool {
    v == R632KO_52A9D0_MAGIC_A
}

pub fn r632ko_52a9d0_magic_b(v: u32) -> bool {
    v == R632KO_52A9D0_MAGIC_B
}

pub fn r632ko_52a9d0_slot_bytes(i: u32) -> u32 {
    R632KO_52A9D0_STRIDE_BYTES * i
}

pub fn r632ko_52a9d0_tiles(v50: u32, v51: u32) -> u32 {
    let a = (v51 + R632KO_52A9D0_TILE_STEP - 1) / R632KO_52A9D0_TILE_STEP;
    let b = (v50 + R632KO_52A9D0_TILE_STEP - 1) / R632KO_52A9D0_TILE_STEP;
    a * b
}

// ---------------------------------------------------------------------------
// 484610 -- HUD hint fade and placement
// ---------------------------------------------------------------------------

pub const R632KO_484610_TINT_09: u32 = 0x3F66_6666;
pub const R632KO_484610_TINT_10: u32 = 0x3F80_0000;
pub const R632KO_484610_ALPHA_STEP_UP: i32 = 10;
pub const R632KO_484610_ALPHA_STEP_DOWN: i32 = 15;
pub const R632KO_484610_ALPHA_MAX: i32 = 255;
pub const R632KO_484610_HOLD_TICKS: u32 = 100;
pub const R632KO_484610_BOX_W: i32 = 630;
pub const R632KO_484610_BOX_H: i32 = 460;
pub const R632KO_484610_HEAD_H: i32 = 14;
pub const R632KO_484610_TEXT_PAD: i32 = 3;
pub const R632KO_484610_TOP_GAP: i32 = 22;
pub const R632KO_484610_BOTTOM_GAP: i32 = 8;
pub const R632KO_484610_COL_A: u32 = 0x00AC_FFFF;
pub const R632KO_484610_COL_B: u32 = 0xFF48_8CFD;
pub const R632KO_484610_BOX_Y: i32 = 330;

pub fn r632ko_484610_enabled(ptr0: u32, ptr1: u32) -> bool {
    ptr0 != 0 || ptr1 != 0
}

pub fn r632ko_484610_viewport_same(bd4: u32, bd8: u32, w30: u32, w34: u32) -> bool {
    bd4 == w30 && bd8 == w34
}

pub fn r632ko_484610_cooldown_ready(now: u32, deadline: u32) -> bool {
    now > deadline
}

pub fn r632ko_484610_alpha_step(hold_active: bool, alpha: i32) -> (i32, bool) {
    if hold_active {
        (
            (alpha + R632KO_484610_ALPHA_STEP_UP).min(R632KO_484610_ALPHA_MAX),
            true,
        )
    } else {
        let a = if alpha > 0 {
            alpha - R632KO_484610_ALPHA_STEP_DOWN
        } else {
            alpha
        };
        (a, a > 0)
    }
}

pub fn r632ko_484610_box_left(x: i32, v0: i32) -> i32 {
    if v0 + R632KO_484610_HEAD_H + x > R632KO_484610_BOX_W {
        R632KO_484610_BOX_W - (v0 + R632KO_484610_HEAD_H)
    } else {
        x
    }
}

pub fn r632ko_484610_box_top(y: i32, v3: i32) -> i32 {
    if v3 + y + R632KO_484610_TOP_GAP > R632KO_484610_BOX_H {
        y - v3 - R632KO_484610_BOTTOM_GAP
    } else {
        y + R632KO_484610_TOP_GAP
    }
}

// ---------------------------------------------------------------------------
// 4309A0 -- glow pass over 4 systems x 3 lights
// ---------------------------------------------------------------------------

pub const R632KO_4309A0_SYSTEMS: u32 = 4;
pub const R632KO_4309A0_LIGHTS: u32 = 3;
pub const R632KO_4309A0_SYS_DWORDS: u32 = 132;
pub const R632KO_4309A0_LIGHT_DWORDS: u32 = 39;
pub const R632KO_4309A0_LIGHT0_DWORD: u32 = 11;
pub const R632KO_4309A0_GLOW_PTR_DWORD: u32 = 38;
pub const R632KO_4309A0_MATRIX_DWORD: u32 = 2;
pub const R632KO_4309A0_ORIGIN_DWORD: u32 = 11;
pub const R632KO_4309A0_BOUND_LO: f64 = -2.0;
pub const R632KO_4309A0_BOUND_HI: f64 = 100.0;
pub const R632KO_4309A0_Y_OFFSET: f32 = 0.0;
pub const R632KO_4309A0_PHASE_STEP_BITS: u32 = 0x3DAA_AAAB;
pub const R632KO_4309A0_ALPHA_HI_BITS: u32 = 0x3F80_0000;
pub const R632KO_4309A0_ALPHA_LO_BITS: u32 = 0x3F00_0000;
pub const R632KO_4309A0_RESERVE_A: u32 = 0x7FFF_FF00;
pub const R632KO_4309A0_RESERVE_B: u32 = 0xFFFF_7F7F;
pub const R632KO_4309A0_SHADOW_ALPHA: f32 = 0.2;

pub fn r632ko_4309a0_bounds_ok(v15: f64, v14x: f64) -> bool {
    v15 >= R632KO_4309A0_BOUND_LO
        && v15 <= R632KO_4309A0_BOUND_HI
        && v14x.abs() <= R632KO_4309A0_BOUND_HI
}

pub fn r632ko_4309a0_alpha(i: u32) -> f32 {
    if i & 2 != 0 {
        f32::from_bits(R632KO_4309A0_ALPHA_HI_BITS)
    } else {
        f32::from_bits(R632KO_4309A0_ALPHA_LO_BITS)
    }
}

pub fn r632ko_4309a0_angle(i: u32) -> f32 {
    (i % 12) as f32 * (1.0 / 12.0)
}

pub fn r632ko_4309a0_sys_dword(i: u32) -> u32 {
    R632KO_4309A0_SYS_DWORDS * i
}

pub fn r632ko_4309a0_light_dword(i: u32, j: u32) -> u32 {
    R632KO_4309A0_SYS_DWORDS * i + R632KO_4309A0_LIGHT0_DWORD + R632KO_4309A0_LIGHT_DWORDS * j
}

pub fn r632ko_4309a0_live(glow88: u32, limit: u32, clock: u32) -> bool {
    glow88 != 0 && clock < limit
}

// ---------------------------------------------------------------------------
// Tests: table-driven over the constants / dump observations above.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r632ko_obs(label)
    }

    #[test]
    fn r632ko_table_pins() {
        assert_eq!(R632KO_FUNCS.len(), 12);
        assert_eq!(R632KO_TOTAL_BYTES, 9518);
        let sizes: [u16; 12] = [779, 787, 788, 791, 791, 794, 795, 797, 798, 798, 799, 801];
        for (f, s) in R632KO_FUNCS.iter().zip(sizes) {
            assert_eq!(f.size, s, "{}", f.name);
            assert_eq!(f.test, f.test, "{}", f.name);
        }
        assert_eq!(
            R632KO_FUNCS.iter().map(|f| f.size as u32).sum::<u32>(),
            R632KO_TOTAL_BYTES
        );
        assert_eq!(R632KO_DUMPS.len(), 7);
        assert_eq!(R632KO_OBS.len(), 93);
        // observation addresses are strictly ascending in table order only inside groups;
        // labels are unique, which is what r632ko_obs relies on.
        for (i, a) in R632KO_OBS.iter().enumerate() {
            for b in &R632KO_OBS[i + 1..] {
                assert_ne!(a.label, b.label);
            }
        }
    }

    #[test]
    fn r632ko_520880_scoreboard_columns() {
        let alpha = obs("520880.alpha");
        assert_eq!(
            alpha,
            [
                0x402C_CCCD,
                0x402C_CCCD,
                0x402C_CCCD,
                0x402C_CCCD,
                0x402C_CCCD,
                0,
                0x402C_CCCD
            ]
        );
        assert_eq!(f32::from_bits(alpha[0]), 2.7f32);
        assert_eq!(obs("520880.count"), [0; 7]);

        assert_eq!(R632KO_520880_COL_HEADER, 0xFF00_FFFF);
        assert_eq!(R632KO_520880_COL_LEFT_ALT, 0xFFAA_AAAA);
        assert_eq!(R632KO_520880_COL_RIGHT_ALT, 0xFFAA_0000);
        assert_eq!(R632KO_520880_COL_SEP_ALT, 0xFFFF_FF00);
        assert_eq!(R632KO_520880_COL_EMPTY, 0xFFFF_FFFF);
        assert_eq!(R632KO_520880_HEADER_PAIRS, [(0, 1), (1, 3), (3, 4), (4, 5)]);
        assert_eq!(R632KO_520880_ITEM_ENGINE_DWORD * 4, 684);
        assert_eq!(R632KO_520880_ITEM_FLAG_BYTE, 504);

        assert_eq!(r632ko_520880_row_y(0, 24, 40), 40);
        assert_eq!(r632ko_520880_row_y(3, 24, 40), 112);
        assert_eq!(r632ko_520880_sep_y(112, 2, false), 110);
        assert_eq!(r632ko_520880_sep_y(112, 2, true), 114);
        assert_eq!(r632ko_520880_left_color(1), 0xFFAA_AAAA);
        assert_eq!(r632ko_520880_left_color(0), 0xFFFF_FFFF);
        assert_eq!(r632ko_520880_right_color(1), 0xFFAA_0000);
        assert_eq!(r632ko_520880_right_color(2), 0xFFFF_FFFF);
        assert_eq!(r632ko_520880_sep_color(4), 0xFFFF_FF00);
        assert_eq!(r632ko_520880_sep_color(0xFFFFFFFB), 0xFFFF_FFFF);
        // dumped list length is 0 -> the body loop runs zero times and returns 0.
        assert_eq!(obs("520880.count")[0], 0);
    }

    #[test]
    fn r632ko_43fd10_profile_dispatch() {
        assert_eq!(obs("43FD10.kind0"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(
            obs("43FD10.f84_0"),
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
        assert_eq!(obs("43FD10.a200_0"), [45, 45, 45, 45, 45, 0, 45]);
        assert_eq!(obs("43FD10.kind1"), [0; 7]);
        assert_eq!(
            obs("43FD10.f84_1"),
            [
                0x3FCE_6BDC,
                0x3FCE_6BDC,
                0x3FCE_6BDC,
                0x3FCE_6BDC,
                0x3FCE_6BDC,
                0,
                0x3FCE_6BDC
            ]
        );
        assert_eq!(
            obs("43FD10.a200_1"),
            [0x11C, 0x11C, 0x11C, 0x11C, 0x11C, 0, 0x11C]
        );
        assert_eq!(obs("43FD10.identity0"), [0x3F80_0000; 7]);
        assert_eq!(obs("43FD10.identity1"), [0; 7]);

        assert_eq!(R632KO_43FD10_STRIDE, 68);
        assert_eq!(R632KO_43FD10_FIELDS, 17);
        assert_eq!(r632ko_43fd10_entry_offset(1), R632KO_43FD10_BASE + 68);
        assert_eq!(R632KO_43FD10_COPY_SRC_OFF, 16);
        assert_eq!(R632KO_43FD10_COPY_BYTES, 36);

        for (i, e) in R632KO_43FD10_ENTRIES.iter().enumerate() {
            if i < 2 {
                assert_eq!(e.kind, obs(&format!("43FD10.kind{i}")));
                assert_eq!(e.f84, obs(&format!("43FD10.f84_{i}")));
                assert_eq!(e.a200, obs(&format!("43FD10.a200_{i}")));
            }
            assert_eq!(e.kind.len(), 7);
            assert_eq!(e.a200.len(), 7);
        }
        assert_eq!(f32::from_bits(R632KO_43FD10_ENTRIES[0].f84[0]), 1.0);
        assert!((f32::from_bits(R632KO_43FD10_ENTRIES[1].f84[0]) - 1.6125).abs() < 0.001);
        assert_eq!(R632KO_43FD10_ENTRIES[5].a200[0], 1020);
        assert_eq!(R632KO_43FD10_ENTRIES[6].next[0], 407);

        assert_eq!(r632ko_43fd10_action(0), R632Ko43Action::Default);
        assert_eq!(r632ko_43fd10_action(1), R632Ko43Action::Type1);
        assert_eq!(r632ko_43fd10_action(2), R632Ko43Action::Type2);
        assert_eq!(r632ko_43fd10_action(3), R632Ko43Action::Type3);
        let want: [u32; 7] = [9, 2, 7, 10, 12, 13, 14];
        for k in 4..=10u32 {
            assert_eq!(
                r632ko_43fd10_action(k),
                R632Ko43Action::Error(want[(k - 4) as usize])
            );
        }
        assert_eq!(r632ko_43fd10_action(11), R632Ko43Action::Default);
        assert_eq!(r632ko_43fd10_action(0xFFFF_FFFF), R632Ko43Action::Default);
        assert!(r632ko_43fd10_type1(1));
        assert!(r632ko_43fd10_type1(3));
        assert!(!r632ko_43fd10_type1(2));
        assert!(!r632ko_43fd10_type1(4));
        assert_eq!(R632KO_43FD10_ERROR_CODE_FATAL, 8);
    }

    #[test]
    fn r632ko_46e630_enqueue_item() {
        assert_eq!(obs("46E630.count"), [0; 7]);
        assert_eq!(obs("46E630.db4"), [0; 7]);
        assert_eq!(obs("46E630.db8"), [0; 7]);
        assert_eq!(obs("46E630.flags0"), [1; 7]);
        assert_eq!(obs("46E630.off0"), [0x005C_95D0; 7]);
        let ptr0 = obs("46E630.ptr0");
        assert!(ptr0.iter().all(|&p| p != 0));
        assert_eq!(ptr0.len(), 7);

        assert_eq!(R632KO_46E630_MAX, 30);
        assert_eq!(R632KO_46E630_SLOTS, 16);
        assert_eq!(R632KO_46E630_REC_DWORDS, 34);
        assert_eq!(R632KO_46E630_REC_BYTES, 136);
        assert_eq!(R632KO_46E630_KIND_FLAGS[0], 4);
        assert_eq!(R632KO_46E630_KIND_FLAGS[1], 8);
        assert_eq!(R632KO_46E630_KIND_FLAGS[2], 16);
        for k in 3..=7 {
            assert_eq!(R632KO_46E630_KIND_FLAGS[k], 16);
        }
        assert_eq!(R632KO_46E630_KIND_FLAGS[8], 24);
        assert_eq!(R632KO_46E630_KIND_FLAGS[9], 48);
        assert_eq!(R632KO_46E630_KIND_FLAGS[10], 24);
        assert_eq!(R632KO_46E630_KIND_FLAGS[11], 24);
        assert_eq!(R632KO_46E630_KIND_FLAGS[12], 24);
        for k in 0..13u32 {
            assert_eq!(
                r632ko_46e630_flag(k),
                Some(R632KO_46E630_KIND_FLAGS[k as usize])
            );
        }
        assert_eq!(r632ko_46e630_flag(13), None);

        // dumped slot 0 exists and its flag word is 1 (bit 3 clear): the gate rejects.
        assert!(!r632ko_46e630_gate(0, 0, ptr0[0], obs("46E630.flags0")[0]));
        assert!(r632ko_46e630_gate(0, 0, ptr0[0], 8));
        assert!(!r632ko_46e630_gate(30, 0, 1, 8));
        assert!(!r632ko_46e630_gate(0, 16, 1, 8));
        assert!(!r632ko_46e630_gate(0, 0, 0, 8));

        assert_eq!(r632ko_46e630_ms(0x00FF_FFFF), -1);
        assert_eq!(r632ko_46e630_ms(42), 42_000);
        assert_eq!(r632ko_46e630_level(u32::MAX), -1);
        assert_eq!(r632ko_46e630_level(100), 148);
        assert_eq!(r632ko_46e630_pct(18), 1800);
        assert_eq!(r632ko_46e630_mode(0), (1, 0, false));
        assert_eq!(r632ko_46e630_mode(1), (1, 4, false));
        assert_eq!(r632ko_46e630_mode(2), (2, 0, true));
        assert_eq!(r632ko_46e630_mode(99), (2, 0, true));
        assert_eq!(r632ko_46e630_copy_dst(2), 2 * 136 + 52);
        assert_eq!(r632ko_46e630_score_dst(1), 136 + 120);
        assert_eq!(R632KO_46E630_2000_CONST, 2000);
        assert_eq!(R632KO_46E630_O_BASE, 0);
        assert_eq!(R632KO_46E630_O_KIND, 4);
        assert_eq!(R632KO_46E630_O_MS, 8);
        assert_eq!(R632KO_46E630_O_A2_0, 132);
    }

    #[test]
    fn r632ko_424750_backfire_timers() {
        assert_eq!(obs("424750.gate"), [0; 7]);
        assert_eq!(obs("424750.cf4"), [0; 7]);
        assert_eq!(obs("424750.entry"), [0; 7]);

        assert_eq!(R632KO_424750_RAND_MOD, 8000);
        assert_eq!(R632KO_424750_TRIGGER, 7925);
        assert_eq!(R632KO_424750_SECOND_MOD, 200);
        assert_eq!(R632KO_424750_SECOND_TRIGGER, 190);
        assert_eq!(R632KO_424750_ENTRY_BYTES, 28);
        assert!(r632ko_424750_main_range(752));
        assert!(r632ko_424750_main_range(990));
        assert!(!r632ko_424750_main_range(751));
        assert!(!r632ko_424750_main_range(991));
        // fallback ranges are strict on both ends
        assert!(!r632ko_424750_fallback_range(223));
        assert!(r632ko_424750_fallback_range(224));
        assert!(r632ko_424750_fallback_range(316));
        assert!(!r632ko_424750_fallback_range(317));
        assert!(!r632ko_424750_fallback_range(355));
        assert!(r632ko_424750_fallback_range(356));
        assert!(!r632ko_424750_fallback_range(420));
        assert!(r632ko_424750_fallback_range(419));
        assert!(r632ko_424750_fallback_range(786));
        assert!(!r632ko_424750_fallback_range(850));
        assert!(r632ko_424750_rand_hit(7926));
        assert!(!r632ko_424750_rand_hit(7925));
        assert!(r632ko_424750_second_hit(191));
        assert!(!r632ko_424750_second_hit(190));

        assert_eq!(r632ko_424750_kind(0), 17);
        assert_eq!(r632ko_424750_kind(1), 18);
        assert_eq!(r632ko_424750_kind(2), 19);
        assert_eq!(r632ko_424750_kind(5), 19);
        assert_eq!(r632ko_424750_count(17, 0), 3);
        assert_eq!(r632ko_424750_count(17, 4), 7);
        assert_eq!(r632ko_424750_count(18, 4), 7);
        assert_eq!(r632ko_424750_count(19, 4), 1);
        assert_eq!(r632ko_424750_reload(0), 16);
        assert_eq!(r632ko_424750_reload(0xF), 31);
        assert_eq!(r632ko_424750_pitch(0), 64);
        assert_eq!(r632ko_424750_pitch(0x3F), 127);
        assert_eq!(r632ko_424750_pitch(0x40), 64);

        assert_eq!(r632ko_424750_param(true, true, false, 0), 49152);
        assert_eq!(r632ko_424750_param(true, false, false, 0), 0x3FFF);
        assert_eq!(r632ko_424750_param(false, false, true, 0), 49152);
        assert_eq!(r632ko_424750_param(false, false, false, 0), 0x2000);
        assert_eq!(r632ko_424750_param(false, false, false, 0x3FFF), 0x5FFF);
        assert_eq!(r632ko_424750_param(false, false, true, 0x3FFF), 0xFFFF);

        assert_eq!(r632ko_424750_tick(1, 20), (20, true));
        assert_eq!(r632ko_424750_tick(21, 20), (20, false));
        assert_eq!(r632ko_424750_tick(2, 20), (1, false));
    }

    #[test]
    fn r632ko_426390_backfire_bands() {
        assert_eq!(obs("426390.gate"), [0; 7]);
        assert_eq!(R632KO_426390_MOD, 8000);
        assert_eq!(R632KO_426390_TRIG_A, 7950);
        assert_eq!(R632KO_426390_TRIG_C, 7900);
        assert_eq!(R632KO_426390_DELAY_BASE, 28);

        let a_yes = [90, 150, 190, 220, 260, 290];
        for &p in &a_yes {
            assert!(r632ko_426390_in_a(p), "a {p}");
        }
        for &p in &[0, 89, 151, 189, 221, 259, 291] {
            assert!(!r632ko_426390_in_a(p), "a {p}");
        }
        assert!(r632ko_426390_in_b(90));
        assert!(r632ko_426390_in_b(290));
        assert!(!r632ko_426390_in_b(89));
        assert!(!r632ko_426390_in_b(291));
        for &p in &[0, 90, 350, 425, 600, 850] {
            assert!(r632ko_426390_in_c(p), "c {p}");
        }
        for &p in &[91, 349, 426, 599, 851] {
            assert!(!r632ko_426390_in_c(p), "c {p}");
        }
        assert!(r632ko_426390_in_d(475));
        assert!(r632ko_426390_in_d(555));
        assert!(!r632ko_426390_in_d(474));
        assert!(!r632ko_426390_in_d(556));

        assert!(r632ko_426390_trigger(7951, R632KO_426390_TRIG_A));
        assert!(!r632ko_426390_trigger(7950, R632KO_426390_TRIG_A));
        assert!(r632ko_426390_trigger(7901, R632KO_426390_TRIG_C));
        assert!(!r632ko_426390_trigger(7900, R632KO_426390_TRIG_C));
        assert!(!r632ko_426390_trigger(7950, R632KO_426390_TRIG_D));
        assert_eq!(r632ko_426390_pitch(0xFF), 127);
        assert_eq!(r632ko_426390_pitch(0x80), 0);
        assert_eq!(r632ko_426390_pitch(0x7F), 127);
        assert_eq!(r632ko_426390_delay_a(0), 28);
        assert_eq!(r632ko_426390_delay_a(99), 127);
        assert_eq!(r632ko_426390_delay_a(100), 28);
        assert_eq!(r632ko_426390_delay_c(0), 28);
        assert_eq!(r632ko_426390_delay_c(69), 97);
        assert_eq!(r632ko_426390_delay_d(0), 28);
        assert_eq!(r632ko_426390_delay_d(79), 107);
        assert_eq!(r632ko_426390_gate_draws(true), 0);
        assert_eq!(r632ko_426390_gate_draws(false), 1);
    }

    #[test]
    fn r632ko_44b500_lane_thresholds() {
        let half = ((obs("44B500.half_hi")[0] as u64) << 32) | obs("44B500.half_lo")[0] as u64;
        assert_eq!(f64::from_bits(half), 0.5);
        assert_eq!(f32::from_bits(obs("44B500.half")[0]), 0.5f32);
        assert_eq!(obs("44B500.flag0"), [0; 7]);
        assert_eq!(obs("44B500.byte7_0"), [1; 7]);
        assert_eq!(obs("44B500.byte8_0"), [0; 7]);
        assert_eq!(obs("44B500.f0_0"), [0; 7]);
        assert_eq!(obs("44B500.lo_2"), [0x40A0_0000; 7]);
        assert_eq!(obs("44B500.hi_2"), [0x41A0_0000; 7]);
        assert_eq!(obs("44B500.active_2"), [4; 7]);
        assert_eq!(obs("44B500.f4_2"), [0; 7]);
        assert_eq!(obs("44B500.byte7_2"), [7; 7]);
        assert_eq!(obs("44B500.byte8_2"), [4; 7]);

        assert_eq!(R632KO_44B500_ROW_BYTES, 36);
        assert_eq!(R632KO_44B500_ROW_DWORDS, 9);
        assert_eq!(R632KO_44B500_STATE_DWORDS, 216);
        assert_eq!(R632KO_44B500_STATE_BYTES, 864);
        assert_eq!(r632ko_44b500_row_index(1, 2), 216 + 18);
        assert_eq!(r632ko_44b500_float_index(1, 2), 864 + 72);
        assert_eq!(r632ko_44b500_float_index(0, 2) + 24, 36 * 2 + 24);

        let r2 = r632ko_44b500_row(2).unwrap();
        assert_eq!(r2.active, 4);
        assert_eq!(r2.b7, 7);
        assert_eq!(r2.b8, 4);
        assert_eq!(f32::from_bits(r2.lo_bits), 5.0f32);
        assert_eq!(f32::from_bits(r2.hi_bits), 20.0f32);
        assert_eq!(r632ko_44b500_row(0).unwrap().b7, 1);
        assert_eq!(r632ko_44b500_row(4).unwrap().f4, 1);
        assert_eq!(r632ko_44b500_row(9).unwrap().b7, 16);
        assert!(r632ko_44b500_row(3).is_none());

        assert!(r632ko_44b500_below_threshold(4.0, 4.0));
        assert!(r632ko_44b500_below_threshold(3.0, 4.0));
        assert!(!r632ko_44b500_below_threshold(5.0, 4.0));
        assert!(r632ko_44b500_below_threshold(f32::NAN, 4.0));
        assert!(r632ko_44b500_window_nonzero(r2.lo_bits, r2.hi_bits));
        assert!(!r632ko_44b500_window_nonzero(0, r2.hi_bits));
        assert!(!r632ko_44b500_window_nonzero(r2.lo_bits, 0x8000_0000));
        assert_eq!(r632ko_44b500_blend(15.0, 5.0, 20.0), 0.25);
        assert_eq!(r632ko_44b500_blend(1.0, 5.0, 20.0), -0.1);
        assert_eq!(r632ko_44b500_clamp(-1.0), 0.0);
        assert_eq!(r632ko_44b500_clamp(0.25), 0.25);
        assert_eq!(r632ko_44b500_clamp(0.75), 0.5);
        assert_eq!(r632ko_44b500_update(0.0, 0.0, 5.0, 20.0, 15.0), Some(0.25));
        assert_eq!(r632ko_44b500_update(0.0, 0.0, 5.0, 20.0, 5.0), None);
        assert_eq!(r632ko_44b500_update(1.0, 0.0, 5.0, 20.0, 15.0), None);
        assert_eq!(r632ko_44b500_update(4.0, 0.0, 0.0, 20.0, 15.0), None);
        assert_eq!(r632ko_44b500_override_id(1, 123, 7, 0x1F), 7);
        assert_eq!(r632ko_44b500_override_id(0, 0, 7, 0x1F), 7);
        assert_eq!(r632ko_44b500_override_id(0, 123, 7, 0xFF), 31);
    }

    #[test]
    fn r632ko_4161a0_race_messages() {
        assert_eq!(obs("4161A0.mode"), [0; 7]);
        assert_eq!(obs("4161A0.limit"), [0; 7]);
        assert_eq!(obs("4161A0.gate68"), [0; 7]);
        assert_eq!(obs("4161A0.sample16"), [0; 7]);
        assert_eq!(obs("4161A0.scaleA"), [0x4066_6666; 7]);
        assert_eq!(obs("4161A0.scaleB"), [0x400F_2AD8; 7]);
        assert_eq!(obs("4161A0.view"), [4; 7]);
        assert_eq!(obs("4161A0.z10"), [0; 7]);

        assert_eq!(f32::from_bits(0x4066_6666), 3.6f32);
        assert!((f32::from_bits(0x400F_2AD8) - 2.23698997f32).abs() < 1e-6);
        assert!(r632ko_4161a0_events_enabled(0));
        assert!(r632ko_4161a0_events_enabled(11));
        assert!(!r632ko_4161a0_events_enabled(12));
        assert_eq!(
            r632ko_4161a0_default_primary(obs("4161A0.mode")[0]),
            Some(79)
        );
        assert_eq!(r632ko_4161a0_default_primary(1), Some(78));
        assert_eq!(r632ko_4161a0_default_primary(2), None);

        assert!(r632ko_4161a0_uses_v7(7));
        assert!(r632ko_4161a0_uses_v7(8));
        assert!(r632ko_4161a0_uses_v7(10));
        assert!(r632ko_4161a0_uses_v7(11));
        assert!(r632ko_4161a0_uses_v7(13));
        assert!(r632ko_4161a0_uses_v7(18));
        assert!(!r632ko_4161a0_uses_v7(1));
        assert!(!r632ko_4161a0_uses_v7(14));
        assert_eq!(r632ko_4161a0_secondary(7), 84);
        assert_eq!(r632ko_4161a0_secondary(8), 85);
        assert_eq!(r632ko_4161a0_secondary(10), 103);
        assert_eq!(r632ko_4161a0_secondary(11), 104);
        assert_eq!(r632ko_4161a0_secondary(13), 105);
        assert_eq!(r632ko_4161a0_secondary(15), 87);
        assert_eq!(r632ko_4161a0_secondary(16), 89);
        assert_eq!(r632ko_4161a0_secondary(17), 90);
        assert_eq!(r632ko_4161a0_secondary(18), 87);
        assert_eq!(r632ko_4161a0_secondary(1), 0);
        assert_eq!(r632ko_4161a0_secondary(14), 0);
        assert_eq!(R632KO_4161A0_SPECIAL_CODE, 102);
        assert_eq!(R632KO_4161A0_SPECIAL_MOD, 16);

        // dump: view_mode=4 and z10=0 -> 2.23698997 branch
        assert_eq!(
            r632ko_4161a0_speed_scale(obs("4161A0.view")[0], obs("4161A0.z10")[0]),
            f32::from_bits(0x400F_2AD8)
        );
        assert_eq!(r632ko_4161a0_speed_scale(2, 0), 3.6);
        assert_eq!(r632ko_4161a0_speed_scale(3, 0), 3.6);
        assert_eq!(r632ko_4161a0_speed_scale(4, 1), 3.6);
        assert_eq!(r632ko_4161a0_speed_scale(0, 1), f32::from_bits(0x400F_2AD8));

        assert_eq!(r632ko_4161a0_speed_code(281), Some(100));
        assert_eq!(r632ko_4161a0_speed_code(280), Some(99));
        assert_eq!(r632ko_4161a0_speed_code(261), Some(99));
        assert_eq!(r632ko_4161a0_speed_code(260), Some(98));
        assert_eq!(r632ko_4161a0_speed_code(201), Some(96));
        assert_eq!(r632ko_4161a0_speed_code(101), Some(91));
        assert_eq!(r632ko_4161a0_speed_code(100), None);
        assert_eq!(r632ko_4161a0_speed_code(-5), None);
        for (i, &t) in R632KO_4161A0_SPEED_THRESHOLDS.iter().enumerate() {
            assert_eq!(
                r632ko_4161a0_speed_code(t + 1),
                Some(R632KO_4161A0_SPEED_CODES[i])
            );
        }
        assert!(r632ko_4161a0_mod16_ne(1, 0));
        assert!(!r632ko_4161a0_mod16_ne(0, 0));
        assert!(r632ko_4161a0_mod16_ne(15, 1 << 16));
        assert!(!r632ko_4161a0_mod16_ne(15, 15 << 16));
    }

    #[test]
    fn r632ko_467020_hud_init_records() {
        assert_eq!(obs("467020.ptr0"), [0; 7]);
        assert_eq!(obs("467020.ptr1"), [0; 7]);
        assert_eq!(obs("467020.ptr2"), [0; 7]);
        assert_eq!(obs("467020.w"), [0; 7]);
        assert_eq!(obs("467020.pad_h"), [0; 7]);
        assert_eq!(obs("467020.x0"), [0; 7]);
        assert_eq!(obs("467020.y0"), [0; 7]);
        assert_eq!(obs("467020.inited"), [0; 7]);

        assert_eq!(R632KO_467020_WIDTH, 400);
        assert_eq!(R632KO_467020_PAD_H, 130);
        assert_eq!(R632KO_467020_X0, 120);
        assert_eq!(R632KO_467020_Y0, 175);
        assert_eq!(R632KO_467020_STRIDE_DWORDS, 70);
        assert_eq!(R632KO_467020_STRIDE_BYTES, 280);
        assert_eq!(R632KO_467020_RECORD_KINDS, [4, 37, 6]);
        assert_eq!(R632KO_467020_COL0, 0xFF34_F9D5);
        assert_eq!(R632KO_467020_COL1, 0xFF00_2299);
        assert_eq!(R632KO_467020_INIT_TEXT, b"...");
        assert_eq!(R632KO_467020_PATH, b"games/EAS/NFSHS/NFS4");
        assert_eq!(
            R632KO_467020_FN_PTRS,
            [0x0046_73B0, 0x0046_76C0, 0x0046_7340]
        );
        assert_eq!(R632KO_467020_REC0_X, 150);
        assert_eq!(r632ko_467020_rec_y(0), 215);
        assert_eq!(r632ko_467020_rec_y(1), 235);
        assert_eq!(r632ko_467020_rec_y(2), 255);
        assert_eq!(r632ko_467020_band_width(), 300);
        assert_eq!(r632ko_467020_center_x(0), 320);
        assert_eq!(r632ko_467020_center_x(1 << 17), 319);
        assert_eq!(r632ko_467020_rec2_y(7), 290);
    }

    #[test]
    fn r632ko_49c010_persona_notify() {
        assert_eq!(obs("49C010.sentinel"), [0x16; 7]);
        assert_eq!(obs("49C010.count"), [2; 7]);
        assert_eq!(obs("49C010.z4"), [0; 7]);
        assert_eq!(obs("49C010.name0"), [u32::from_le_bytes(*b"Rive"); 7]);
        assert_eq!(obs("49C010.v41_0"), [10; 7]);
        assert_eq!(
            obs("49C010.name1"),
            [0x656341, 0x646C6957, 0x65726353, 0x656341, 0x65676F42, 0x65676F42, 0x646C6957]
        );
        assert_eq!(obs("49C010.v41_1"), [7, 0, 10, 7, 7, 0, 7]);
        assert_eq!(
            obs("49C010.name2"),
            [0x65676F42, 0x65656C53, 0x656341, 0x65676F42, 0x6C6C7542, 0x65656C53, 0x6C6C7542]
        );
        assert_eq!(obs("49C010.v41_2"), [6, 7, 7, 6, 0, 10, 10]);

        assert_eq!(R632KO_49C010_BASE, 0x007C_4D64);
        assert_eq!(R632KO_49C010_STRIDE, 112);
        assert_eq!(R632KO_49C010_V41_OFF, 20);
        assert_eq!(R632KO_49C010_SLOTS, 2);
        assert_eq!(r632ko_49c010_stride(0), 0);
        assert_eq!(r632ko_49c010_stride(1), 112);
        assert_eq!(r632ko_49c010_stride(2), 224);
        assert!(r632ko_49c010_early(0x16, R632KO_49C010_SENTINEL));
        assert!(!r632ko_49c010_early(0x15, R632KO_49C010_SENTINEL));
        assert!(r632ko_49c010_enabled(1));
        assert!(r632ko_49c010_enabled(0xFF));
        assert!(!r632ko_49c010_enabled(0));
        assert!(!r632ko_49c010_enabled(2));
        assert_eq!(r632ko_49c010_min_slot(&[0, 0]), 0);
        assert_eq!(r632ko_49c010_min_slot(&[0, 9]), 9);
        assert_eq!(r632ko_49c010_min_slot(&[10, 9]), 9);
        assert_eq!(r632ko_49c010_min_slot(&[9, 10]), 9);
        assert_eq!(r632ko_49c010_compare_flag(true, 5, 10), 2);
        assert_eq!(r632ko_49c010_compare_flag(true, 10, 10), 4);
        assert_eq!(r632ko_49c010_compare_flag(false, 5, 10), 4);
        assert_eq!(r632ko_49c010_priority(2, 5, 10), 3);
        assert_eq!(r632ko_49c010_priority(4, 5, 10), 5);
        assert_eq!(r632ko_49c010_priority(4, 10, 10), 4);
        assert_eq!(r632ko_49c010_priority(4, 5, 0), 5);
        assert_eq!(r632ko_49c010_priority(4, 0, 10), 4);
        assert_eq!(r632ko_49c010_v76(4), 1);
        assert_eq!(r632ko_49c010_v76(0), 0);
        assert_eq!(R632KO_49C010_BUF_BYTES, 804);
    }

    #[test]
    fn r632ko_52a9d0_timer_slots() {
        for i in 0..10 {
            assert_eq!(obs(&format!("52A9D0.active{i}")), [0; 7], "slot {i}");
        }
        assert_eq!(R632KO_52A9D0_SLOTS, 10);
        assert_eq!(R632KO_52A9D0_STRIDE_DWORDS, 58);
        assert_eq!(R632KO_52A9D0_STRIDE_BYTES, 232);
        assert_eq!(R632KO_52A9D0_MAGIC_A, 0x6544_414D);
        assert_eq!(R632KO_52A9D0_MAGIC_B, 0x6B44_414D);
        assert_eq!(R632KO_52A9D0_GAP, 67);
        assert_eq!(r632ko_52a9d0_slot_bytes(9), 2088);

        assert_eq!(r632ko_52a9d0_advance(100, 0, 0), (100, 0));
        assert_eq!(r632ko_52a9d0_advance(100, 0, 0xFFFF), (100, 0xFFFF));
        assert_eq!(r632ko_52a9d0_advance(100, 0xFFFF, 1), (101, 0x1_0000));
        assert_eq!(r632ko_52a9d0_advance(100, 0x1_0000, 0), (101, 0x1_0000));
        assert_eq!(r632ko_52a9d0_advance(100, -1, 0), (99, -1));
        assert!(r632ko_52a9d0_catchup(66, 0));
        assert!(!r632ko_52a9d0_catchup(67, 0));
        assert!(r632ko_52a9d0_catchup(100, 40));
        assert!(!r632ko_52a9d0_catchup(107, 40));
        assert!(r632ko_52a9d0_magic_a(0x6544_414D));
        assert!(!r632ko_52a9d0_magic_a(0x6B44_414D));
        assert!(r632ko_52a9d0_magic_b(0x6B44_414D));
        assert!(!r632ko_52a9d0_magic_b(0x6544_414D));
        assert_eq!(r632ko_52a9d0_tiles(0, 0), 0);
        assert_eq!(r632ko_52a9d0_tiles(16, 16), 1);
        assert_eq!(r632ko_52a9d0_tiles(32, 48), 6);
        assert_eq!(r632ko_52a9d0_tiles(17, 1), 2);
    }

    #[test]
    fn r632ko_484610_hint_fade() {
        assert_eq!(obs("484610.enable0"), [0x72B6BC; 7]);
        assert_eq!(obs("484610.enable1"), [0; 7]);
        assert_eq!(obs("484610.sel"), [0, 0, 0, 0, 0, 0xFFFF_FFFF, 0xFFFF_FFFF]);
        assert_eq!(obs("484610.bd0"), [0; 7]);
        assert_eq!(obs("484610.tint"), [0x3F80_0000; 7]);
        assert_eq!(obs("484610.bd4"), [0x167; 7]);
        assert_eq!(obs("484610.bd8"), [0xCA; 7]);
        assert_eq!(
            obs("484610.w30"),
            [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38]
        );
        assert_eq!(
            obs("484610.w34"),
            [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67]
        );
        assert_eq!(
            obs("484610.now"),
            [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650]
        );
        assert_eq!(
            obs("484610.deadline"),
            [0x479, 0x462, 0x465, 0x464, 0x466, 0x8DF, 0xC82]
        );
        assert_eq!(obs("484610.alpha"), [0xBE, 0xBE, 0xC8, 0xC8, 0xB4, 0, 0]);
        assert_eq!(obs("484610.hold"), [0; 7]);
        assert_eq!(obs("484610.flag729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("484610.bd0_x"), [0xE0, 0xE0, 0xE0, 0xE0, 0xE0, 0, 0]);
        assert_eq!(obs("484610.bd4_x"), [0xC9, 0xC9, 0xC9, 0xC9, 0xC9, 0, 0]);
        assert_eq!(obs("484610.bd8_x"), [0xF, 0xF, 0xF, 0xF, 0xF, 0, 0]);

        assert_eq!(f32::from_bits(R632KO_484610_TINT_09), 0.9f32);
        assert_eq!(f32::from_bits(R632KO_484610_TINT_10), 1.0f32);
        assert_eq!(R632KO_484610_ALPHA_MAX, 255);
        assert_eq!(R632KO_484610_HOLD_TICKS, 100);
        assert_eq!(R632KO_484610_BOX_W, 630);
        assert_eq!(R632KO_484610_BOX_H, 460);
        assert_eq!(R632KO_484610_HEAD_H, 14);
        assert_eq!(R632KO_484610_TEXT_PAD, 3);
        assert_eq!(R632KO_484610_TOP_GAP, 22);
        assert_eq!(R632KO_484610_BOTTOM_GAP, 8);
        assert_eq!(R632KO_484610_COL_A, 0x00AC_FFFF);
        assert_eq!(R632KO_484610_COL_B, 0xFF48_8CFD);

        assert!(r632ko_484610_enabled(
            obs("484610.enable0")[0],
            obs("484610.enable1")[0]
        ));
        assert!(!r632ko_484610_enabled(0, 0));
        // dumped pairfinal viewport cache (359,202) differs from current (365,460).
        assert!(!r632ko_484610_viewport_same(
            obs("484610.bd4")[0],
            obs("484610.bd8")[0],
            obs("484610.w30")[0],
            obs("484610.w34")[0]
        ));
        assert!(r632ko_484610_viewport_same(365, 460, 365, 460));
        assert!(r632ko_484610_cooldown_ready(
            obs("484610.now")[0],
            obs("484610.deadline")[0]
        ));
        assert!(!r632ko_484610_cooldown_ready(0x479, 0x479));
        assert!(r632ko_484610_cooldown_ready(0x47A, 0x479));

        assert_eq!(r632ko_484610_alpha_step(true, 190), (200, true));
        assert_eq!(r632ko_484610_alpha_step(true, 250), (255, true));
        assert_eq!(r632ko_484610_alpha_step(false, 10), (-5, false));
        assert_eq!(r632ko_484610_alpha_step(false, 20), (5, true));
        assert_eq!(r632ko_484610_alpha_step(false, 0), (0, false));

        assert_eq!(r632ko_484610_box_left(365, 187), 365);
        assert_eq!(r632ko_484610_box_left(500, 187), 630 - 201);
        assert_eq!(r632ko_484610_box_top(460, 12), 440);
        assert_eq!(r632ko_484610_box_top(100, 12), 122);
    }

    #[test]
    fn r632ko_4309a0_glow_lights() {
        assert_eq!(obs("4309A0.sys0"), [0; 7]);
        assert_eq!(obs("4309A0.y0"), [0; 7]);
        assert_eq!(obs("4309A0.lo_lo"), [0; 7]);
        assert_eq!(obs("4309A0.lo_hi"), [0xC000_0000; 7]);
        assert_eq!(obs("4309A0.hi_lo"), [0; 7]);
        assert_eq!(obs("4309A0.hi_hi"), [0x4059_0000; 7]);
        assert_eq!(obs("4309A0.phase_step"), [0x3DAA_AAAB; 7]);
        assert_eq!(
            obs("4309A0.clock"),
            [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]
        );

        let lo = ((obs("4309A0.lo_hi")[0] as u64) << 32) | obs("4309A0.lo_lo")[0] as u64;
        let hi = ((obs("4309A0.hi_hi")[0] as u64) << 32) | obs("4309A0.hi_lo")[0] as u64;
        assert_eq!(f64::from_bits(lo), -2.0);
        assert_eq!(f64::from_bits(hi), 100.0);
        assert_eq!(
            f32::from_bits(R632KO_4309A0_PHASE_STEP_BITS),
            1.0f32 / 12.0f32
        );
        assert_eq!(R632KO_4309A0_SYSTEMS, 4);
        assert_eq!(R632KO_4309A0_LIGHTS, 3);
        assert_eq!(R632KO_4309A0_SYS_DWORDS, 132);
        assert_eq!(R632KO_4309A0_LIGHT_DWORDS, 39);
        assert_eq!(R632KO_4309A0_LIGHT0_DWORD, 11);
        assert_eq!(R632KO_4309A0_GLOW_PTR_DWORD, 38);
        assert_eq!(R632KO_4309A0_ORIGIN_DWORD, 11);
        assert_eq!(R632KO_4309A0_MATRIX_DWORD, 2);
        assert_eq!(R632KO_4309A0_RESERVE_A, 0x7FFF_FF00);
        assert_eq!(R632KO_4309A0_RESERVE_B, 0xFFFF_7F7F);
        assert_eq!(R632KO_4309A0_SHADOW_ALPHA, 0.2f32);

        assert!(r632ko_4309a0_bounds_ok(-2.0, 100.0));
        assert!(r632ko_4309a0_bounds_ok(100.0, -100.0));
        assert!(!r632ko_4309a0_bounds_ok(-2.0001, 0.0));
        assert!(!r632ko_4309a0_bounds_ok(100.0001, 0.0));
        assert!(!r632ko_4309a0_bounds_ok(0.0, 100.0001));
        assert!(r632ko_4309a0_bounds_ok(0.0, -100.0));
        assert_eq!(r632ko_4309a0_alpha(0), 0.5);
        assert_eq!(r632ko_4309a0_alpha(1), 0.5);
        assert_eq!(r632ko_4309a0_alpha(2), 1.0);
        assert_eq!(r632ko_4309a0_alpha(3), 1.0);
        assert_eq!(r632ko_4309a0_alpha(4), 0.5);
        assert_eq!(r632ko_4309a0_angle(0), 0.0);
        assert!((r632ko_4309a0_angle(3) - 0.25).abs() < 1e-6);
        assert_eq!(r632ko_4309a0_angle(12), 0.0);
        assert_eq!(r632ko_4309a0_sys_dword(3), 396);
        assert_eq!(r632ko_4309a0_light_dword(1, 2), 132 + 11 + 78);
        assert_eq!(r632ko_4309a0_light_dword(3, 0), 396 + 11);
        assert!(r632ko_4309a0_live(1, 10, 9));
        assert!(!r632ko_4309a0_live(0, 10, 9));
        assert!(!r632ko_4309a0_live(1, 10, 10));
        assert_eq!(obs("4309A0.clock")[0], 0x22F);
    }
}
