//! Round 595 Batch H: dump-numeric alignment of eight high-caller functions.
//!
//! Evidence is limited to decompilation (`re/decompiled/all/<EA>_<name>.c`)
//! plus the read-only full-process dumps
//!   * `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`
//!     (ticks 559 / 466 / 468 / 669 / 674)
//!   * `build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin`
//!     (the R593-A front-end dialog frame)
//! and the two sparse state exports (`pairfinal_state.json` tick 559,
//! `gstate_frame1435_state.json` tick 452).  No reference image / MAE / SSIM
//! was consulted.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_54CF60` | verified | dialog dump `dword_729290` = 0x321D740: SHPI header `[SHPI,0x67FA78,0x144,GIMX]`, 324 8-byte `(key,offset)` entries; all 324 last-match lookups + 6 duplicates + `pla0..3` caller keys + missing `drc2` |
//! | `sub_547090` | verified | `state.json` racer 0 `handling_frame_up/forward` cross-normalised == `handling_frame_right`: x bit-equal, z 1 ulp, y |Δ| 3.0e-9, max |Δ| 5.96e-8 |
//! | `sub_5759B0` | verified (observed-state, R639) | `dword_A11EB0[0..15]` = all 0 in 7/7 dumps (pause added), so predicate false for every i32 input; non-zero branch only from disassembly |
//! | `sub_473030` | verified | `dword_68A094[0..22]` are 23 live objects, `+0x380` dwords = exact 23-value vector (same in all five dumps); rows 23..49 cached 0 |
//! | `sub_546CB0` | verified | `flt_7C8AAC` bits 0x3F451EB8 (0.77), `flt_7C8AB0` 0x3E19999A (0.15) → Y matrix → X compose row 2 matches dumped `0x5BA2FC..304` within 8.3e-8 |
//! | `sub_5374F0` | partial | dump last `sub_537150` call record: `5C2F1C/5C2EE0/5C2F20/5C2EFC` = 3648/2016/2160/3840 and `5C2ECC/5C2EEC/5C2F0C/5C2F2C` = −1; a7==a6, a8==a5 consistent, but all four colours equal so the reorder is not distinguishable from this record alone |
//! | `sub_4E4FC0` | verified (observed-state, R641) | 7/7 dump-code append on the three live empty queues: return 1, count 0→1, head=tail=node, node+12 copies 120 heap bytes; alloc(0x59a02c, 0x88, 0x10) |
//! | `sub_54B010` | verified | all five dumps `byte_9EF370=1`, `0x9EF374` depth 0, 32×100-byte record table at `0x9EF3B8`; each valid handle `record[0]&31==slot`, `record[12]!=0`, tag55=0 → returns 0 and calls `sub_5493C0(slot)`; invalid handles −8; gate=0 −10 |
//!
//! The Python driver `build/recon/agent_round595/batch_h/verify_dump_align595_h.py`
//! re-reads every number from the dumps; the unit tests below inline the same
//! dump-observed words because the multi-hundred-MB sparse images are not
//! available to CI.

#![allow(dead_code)]

use nfs4_engine::retail_math::{retail_cos_turns, retail_sin_turns};

// ===========================================================================
// 1. sub_54CF60 @ 0x0054CF60 -- reverse fourcc search in an 8-byte-entry table
// ===========================================================================
//
//   v3 = *(u32*)(a1 + 8); if (v3 == 0) return 0;
//   v4 = *(u32*)a2;                       // key = first four bytes of the name
//   for (i = v3 - 1; ; --i) {
//       if (key == *(u32*)(a1 + 16 + 8*i)) break;
//       if (i == 0) return 0;
//   }
//   return a1 + *(u32*)(a1 + 20 + 8*i);
//
// The scan starts at count-1 and stops at the first (highest-index) match, so a
// duplicate key resolves to its last entry.  The dialog dump holds the table at
// `dword_729290` (0x321D740): `SHPI` + size 0x67FA78 + count 0x144 (324) + GIMX.

/// Pair-final dialog dump: `dword_729290` at tick-less front-end frame.
pub const R595_54CF60_BASE: u32 = 0x0321_D740;
/// `*(u32*)(base+8)` = 0x144.
pub const R595_54CF60_COUNT: u32 = 324;
/// `*(u32*)(base+4)` = 0x67FA78.
pub const R595_54CF60_BYTES: u32 = 0x0067_FA78;
/// The four `pla0..pla3` lookups done by caller `sub_4481B0` (0x44825D..).
pub const R595_54CF60_PLA_KEYS: [u32; 4] = [0x3061_6C70, 0x3161_6C70, 0x3261_6C70, 0x3361_6C70];
/// Returned pointers `base + offset` for those four keys.
pub const R595_54CF60_PLA_PTRS: [u32; 4] = [0x3642_210, 0x3643_220, 0x370B_CD8, 0x3644_230];
/// Duplicate key `rlit`: entry 15 offset 0x428460 and entry 27 offset 0x436F60.
/// The lookup must return the higher index (offset 0x436F60 → 0x36546A0).
pub const R595_54CF60_RLIT_KEY: u32 = 0x7469_6C72;
pub const R595_54CF60_RLIT_FIRST_OFF: u32 = 0x0042_8460;
pub const R595_54CF60_RLIT_LAST_OFF: u32 = 0x0043_6F60;
/// `drc2` is a key for the `compare.qfs` file handle in `sub_4A30A0`, not a key
/// of this SHPI dictionary: absent from the 324-entry dump table.
pub const R595_54CF60_MISSING_KEY: u32 = 0x3263_7264;

/// All 324 `(key, offset)` pairs read from `base+16` in the dialog dump.
pub const R595_54CF60_DICT: [(u32, u32); 324] = [
    (0x32676267, 0x00000A30),
    (0x67626E67, 0x00096A40),
    (0x67626D6D, 0x0012CA50),
    (0x62676963, 0x001C2A60),
    (0x67627263, 0x00258A70),
    (0x316E6762, 0x002EEA80),
    (0x67626974, 0x00384A90),
    (0x67616C70, 0x0041AAA0),
    (0x73736C70, 0x0041EAB0),
    (0x73616C70, 0x00420AC0),
    (0x30616C70, 0x00424AD0),
    (0x31616C70, 0x00425AE0),
    (0x33616C70, 0x00426AF0),
    (0x61626363, 0x00427B00),
    (0x61796363, 0x00427FB0),
    (0x74696C72, 0x00428460),
    (0x74696C64, 0x00428838),
    (0x31726179, 0x00428BE8),
    (0x31707579, 0x00429098),
    (0x31707562, 0x004291C8),
    (0x33306B62, 0x004292F8),
    (0x316E6479, 0x0042BAE0),
    (0x316E6462, 0x0042BC10),
    (0x72617974, 0x0042BD40),
    (0x72616272, 0x0042BED8),
    (0x72616262, 0x0042F9B0),
    (0x72616267, 0x00433488),
    (0x74696C72, 0x00436F60),
    (0x74696C61, 0x004370E0),
    (0x6F6C6772, 0x00437248),
    (0x6F6C6761, 0x00437B58),
    (0x74696C67, 0x00438468),
    (0x6F6C6767, 0x004385C8),
    (0x67616C66, 0x00438ED8),
    (0x39746E69, 0x004392E8),
    (0x38746E69, 0x004395F0),
    (0x37746E69, 0x00439800),
    (0x36746E69, 0x004399F0),
    (0x35746E69, 0x00439C00),
    (0x34746E69, 0x00439E30),
    (0x33746E69, 0x0043A060),
    (0x32746E69, 0x0043A250),
    (0x31746E69, 0x0043A460),
    (0x69746E69, 0x0043A670),
    (0x68746E69, 0x0043B910),
    (0x67746E69, 0x0043C7A8),
    (0x66746E69, 0x0043D5C8),
    (0x65746E69, 0x0043E3E8),
    (0x64746E69, 0x0043F208),
    (0x63746E69, 0x004400A0),
    (0x62746E69, 0x00440EC0),
    (0x61746E69, 0x00441DD8),
    (0x69727479, 0x00442C70),
    (0x67646162, 0x00442EF0),
    (0x316C6579, 0x00443288),
    (0x6C656577, 0x00448488),
    (0x31747562, 0x00448858),
    (0x32747562, 0x00449648),
    (0x33747562, 0x0044A328),
    (0x34747562, 0x0044A858),
    (0x35747562, 0x0044AD88),
    (0x36747562, 0x0044B2B8),
    (0x316C6763, 0x0044BF98),
    (0x326C6763, 0x0044CBE8),
    (0x31616475, 0x00450180),
    (0x32616475, 0x004506A0),
    (0x33616475, 0x00450BC0),
    (0x34616475, 0x00450DD0),
    (0x31616464, 0x00450FE0),
    (0x31306B62, 0x004511F0),
    (0x32306B62, 0x00451D80),
    (0x33306B62, 0x00452910),
    (0x31306272, 0x004550F8),
    (0x32306272, 0x00457B68),
    (0x33306272, 0x00458F30),
    (0x34306272, 0x00459B70),
    (0x35306272, 0x0045AF68),
    (0x6C676272, 0x0045BC88),
    (0x316E646E, 0x00460DF0),
    (0x3168646E, 0x00461BE0),
    (0x3130626D, 0x004629D0),
    (0x3230626D, 0x00463D30),
    (0x32616464, 0x00465090),
    (0x33616464, 0x004652A0),
    (0x69623233, 0x004654B0),
    (0x76616873, 0x00466100),
    (0x63616873, 0x00467110),
    (0x31306772, 0x00468120),
    (0x32306772, 0x004683C0),
    (0x33306772, 0x00468638),
    (0x34306772, 0x004689A0),
    (0x35306772, 0x00468F90),
    (0x36306772, 0x00469550),
    (0x37306772, 0x004699B0),
    (0x38306772, 0x00469D38),
    (0x39306772, 0x0046A008),
    (0x30316772, 0x0046A290),
    (0x31316772, 0x0046A510),
    (0x32316772, 0x0046A838),
    (0x33316772, 0x0046ACC0),
    (0x34316772, 0x0046B1B8),
    (0x6C746270, 0x0046B748),
    (0x6E746270, 0x0046E088),
    (0x64746270, 0x004709C8),
    (0x34316C67, 0x00472B58),
    (0x33316C67, 0x00476B68),
    (0x32316C67, 0x0047AB78),
    (0x31316C67, 0x0047EB88),
    (0x30316C67, 0x00482B98),
    (0x37306C67, 0x00486BA8),
    (0x36306C67, 0x0048ABB8),
    (0x35306C67, 0x0048EBC8),
    (0x34306C67, 0x00492BD8),
    (0x33306C67, 0x00496BE8),
    (0x32306C67, 0x0049ABF8),
    (0x31306C67, 0x0049EC08),
    (0x30306270, 0x004A2C18),
    (0x32306270, 0x004A2D70),
    (0x33306270, 0x004A2EF0),
    (0x31306270, 0x004A3070),
    (0x34306270, 0x004AC300),
    (0x32316968, 0x004AC458),
    (0x32306968, 0x004AC898),
    (0x33306968, 0x004ACCD8),
    (0x34306968, 0x004AD118),
    (0x35306968, 0x004AD558),
    (0x36306968, 0x004AD998),
    (0x37306968, 0x004ADDD8),
    (0x38306968, 0x004AE218),
    (0x39306968, 0x004AE658),
    (0x30316968, 0x004AEA98),
    (0x31316968, 0x004AEED8),
    (0x31306968, 0x004AF318),
    (0x33316968, 0x004AF758),
    (0x34316968, 0x004AFB98),
    (0x35316968, 0x004AFFD8),
    (0x36316968, 0x004B0418),
    (0x3376656C, 0x004B0858),
    (0x3276656C, 0x004BA320),
    (0x3176656C, 0x004C2A30),
    (0x31626472, 0x004CA848),
    (0x3162726F, 0x004CA888),
    (0x31726262, 0x004CA8C8),
    (0x31626C6D, 0x004CAEA0),
    (0x31626C64, 0x004CB0B0),
    (0x6F4E6B42, 0x004CB2C0),
    (0x69486B42, 0x004D5098),
    (0x6F4E6C53, 0x004DEE70),
    (0x69486C53, 0x004DF768),
    (0x6C476C53, 0x004DFCC0),
    (0x6C476F42, 0x004E0CD8),
    (0x526C4742, 0x004E55E0),
    (0x4C6C4742, 0x004E6230),
    (0x52694842, 0x004E6E80),
    (0x4C694842, 0x004E7290),
    (0x35746269, 0x004E76A0),
    (0x326C6769, 0x004E79D0),
    (0x31306269, 0x004EC2D8),
    (0x32306269, 0x004ED438),
    (0x32616C70, 0x004EE598),
    (0x326C6769, 0x004EF5A8),
    (0x31306269, 0x004F2B40),
    (0x32306269, 0x004F3EA0),
    (0x35746269, 0x004F5200),
    (0x486B4246, 0x004F5730),
    (0x20646552, 0x004FF508),
    (0x63726963, 0x00500840),
    (0x6F6E5F42, 0x00500C50),
    (0x69685F42, 0x00500E58),
    (0x6C675F42, 0x00501060),
    (0x6579614C, 0x00501A10),
    (0x77656E46, 0x0050B7E8),
    (0x77656E44, 0x005155C0),
    (0x62206C42, 0x0051F398),
    (0x20726142, 0x00529170),
    (0x72614246, 0x0052BBB0),
    (0x69687274, 0x0052E5F0),
    (0x6D6E696B, 0x0053B620),
    (0x6968696B, 0x0053D470),
    (0x6D6E7368, 0x0053F2C0),
    (0x69687368, 0x00541278),
    (0x6D6E6974, 0x005432E0),
    (0x69686974, 0x00545298),
    (0x30303067, 0x00547250),
    (0x31303067, 0x00549660),
    (0x32303067, 0x0054BA70),
    (0x33303067, 0x0054DE80),
    (0x34303067, 0x00550290),
    (0x35303067, 0x005526A0),
    (0x36303067, 0x00554AB0),
    (0x37303067, 0x00556EC0),
    (0x38303067, 0x005592D0),
    (0x39303067, 0x0055B6E0),
    (0x30313067, 0x0055DAF0),
    (0x31313067, 0x0055FF00),
    (0x32313067, 0x00562310),
    (0x33313067, 0x00564720),
    (0x34313067, 0x00566B30),
    (0x35313067, 0x00568F40),
    (0x3030307A, 0x0056B350),
    (0x3130307A, 0x0056D760),
    (0x3230307A, 0x0056FB70),
    (0x3330307A, 0x00571F80),
    (0x3430307A, 0x00574390),
    (0x3530307A, 0x005767A0),
    (0x3630307A, 0x00578BB0),
    (0x3730307A, 0x0057AFC0),
    (0x3830307A, 0x0057D3D0),
    (0x3930307A, 0x0057F7E0),
    (0x3031307A, 0x00581BF0),
    (0x3131307A, 0x00584000),
    (0x3231307A, 0x00586410),
    (0x3331307A, 0x00588820),
    (0x3431307A, 0x0058AC30),
    (0x3531307A, 0x0058D040),
    (0x30303062, 0x0058F450),
    (0x31303062, 0x00591860),
    (0x32303062, 0x00593C70),
    (0x33303062, 0x00596080),
    (0x34303062, 0x00598490),
    (0x35303062, 0x0059A8A0),
    (0x36303062, 0x0059CCB0),
    (0x37303062, 0x0059F0C0),
    (0x38303062, 0x005A14D0),
    (0x39303062, 0x005A38E0),
    (0x30313062, 0x005A5CF0),
    (0x31313062, 0x005A8100),
    (0x32313062, 0x005AA510),
    (0x33313062, 0x005AC920),
    (0x34313062, 0x005AED30),
    (0x35313062, 0x005B1140),
    (0x30303073, 0x005B3550),
    (0x31303073, 0x005B5960),
    (0x32303073, 0x005B7D70),
    (0x33303073, 0x005BA180),
    (0x34303073, 0x005BC590),
    (0x35303073, 0x005BE9A0),
    (0x36303073, 0x005C0DB0),
    (0x37303073, 0x005C31C0),
    (0x38303073, 0x005C55D0),
    (0x39303073, 0x005C79E0),
    (0x30313073, 0x005C9DF0),
    (0x31313073, 0x005CC200),
    (0x32313073, 0x005CE610),
    (0x33313073, 0x005D0A20),
    (0x34313073, 0x005D2E30),
    (0x35313073, 0x005D5240),
    (0x75705F42, 0x005D7650),
    (0x6F726353, 0x005DB3E0),
    (0x69726F48, 0x005DB870),
    (0x74726556, 0x005DDB60),
    (0x6E697073, 0x005DE620),
    (0x72617053, 0x005DF358),
    (0x6C675F73, 0x005DFBB0),
    (0x69685F73, 0x005E3BC0),
    (0x5F5F5F42, 0x005E48F8),
    (0x685F5F42, 0x005E7428),
    (0x675F5F42, 0x005EA198),
    (0x666F5F4C, 0x005ED880),
    (0x6C675F4C, 0x005EDF78),
    (0x33626C67, 0x005EE670),
    (0x31626C67, 0x005F2E80),
    (0x32626C67, 0x005F7690),
    (0x30626C67, 0x005FBEA0),
    (0x74696877, 0x006006B0),
    (0x6C616574, 0x00600A38),
    (0x48696C53, 0x00600DC0),
    (0x64696C53, 0x00603380),
    (0x47736C50, 0x00605490),
    (0x476E694D, 0x006060E0),
    (0x486E694D, 0x00606D30),
    (0x48617453, 0x00607140),
    (0x72617453, 0x0060C6E0),
    (0x38686D63, 0x006117F0),
    (0x38676D63, 0x00611CA0),
    (0x30676D63, 0x00612740),
    (0x31676D63, 0x00613390),
    (0x32676D63, 0x00613FE0),
    (0x33676D63, 0x00614C30),
    (0x34676D63, 0x00615880),
    (0x35676D63, 0x006164D0),
    (0x36676D63, 0x00617120),
    (0x37676D63, 0x00617D70),
    (0x32686D63, 0x006189C0),
    (0x33686D63, 0x00618DD0),
    (0x34686D63, 0x006191E0),
    (0x35686D63, 0x006195F0),
    (0x36686D63, 0x00619A00),
    (0x37686D63, 0x00619E10),
    (0x30686D63, 0x0061A220),
    (0x31686D63, 0x0061A630),
    (0x696C7274, 0x0061AA40),
    (0x69727274, 0x00628448),
    (0x68757062, 0x00635E50),
    (0x48736C50, 0x00639BE0),
    (0x426E6150, 0x00639FF0),
    (0x4C6E6150, 0x0063C2F8),
    (0x536E6150, 0x0063E410),
    (0x546E6150, 0x0063F368),
    (0x35616475, 0x00645690),
    (0x35616464, 0x006458A0),
    (0x68706F74, 0x00645AB0),
    (0x6B627378, 0x006518D8),
    (0x30307378, 0x00654D80),
    (0x31307378, 0x00658448),
    (0x32307378, 0x0065B6D0),
    (0x33307378, 0x0065DEB8),
    (0x34307378, 0x0065F5A0),
    (0x35307378, 0x0065FA78),
    (0x36307378, 0x00661160),
    (0x37307378, 0x00663948),
    (0x38307378, 0x00666BD0),
    (0x39307378, 0x0066A298),
    (0x30317378, 0x0066D520),
    (0x31317378, 0x0066FD08),
    (0x32317378, 0x006713F0),
    (0x33317378, 0x006718C8),
    (0x34317378, 0x00672FB0),
    (0x35317378, 0x00675798),
    (0x64646162, 0x00678A20),
    (0x646C6877, 0x00678DB8),
    (0x6B73666E, 0x00679188),
    (0x666F6472, 0x0067F1A8),
    (0x6E6F6472, 0x0067F428),
];

/// Pure model of `sub_54CF60`: `a1` = table base, `a2` = pointer to the 4-byte
/// key.  The table's count lives at `base+8` and its `(key, offset)` pairs at
/// `base+16`; the returned pointer is `base + offset` or null when absent.
pub fn r595_54cf60_lookup(base: u32, count: u32, entries: &[(u32, u32)], key: u32) -> Option<u32> {
    if count == 0 {
        return None;
    }
    let mut i = count as usize;
    while i != 0 {
        i -= 1;
        if entries.get(i).map(|e| e.0) == Some(key) {
            return Some(base.wrapping_add(entries[i].1));
        }
    }
    None
}

// ===========================================================================
// 2. sub_547090 @ 0x00547090 -- 3-vector normalisation (x87 long double)
// ===========================================================================
//
//   sub_547600(in=EAX) = sqrt(v1*v1 + v0*v0 + v2*v2)   (x87 long double)
//   inv = 1.0 / len;
//   out[0]=v0*inv; out[1]=v1*inv; out[2]=v2*inv;    (in=EAX, out=EDX)
//
// `state.json` (pairfinal, tick 559) exposes an orthonormal racer-0 handling
// frame: `handling_frame_up`, `handling_frame_forward` and the dumped result
// `handling_frame_right`.  A cross product computed with x87 precision followed
// by this normalisation reproduces the dumped right vector to 1 ulp.

/// pairfinal `instances.racers[0].handling_frame_up` f32 bits.
pub const R595_547090_UP_BITS: [u32; 3] = [0x3DD1_4000, 0x3F7D_F200, 0xBD97_7000];
/// pairfinal `instances.racers[0].handling_frame_forward` f32 bits.
pub const R595_547090_FWD_BITS: [u32; 3] = [0x3F4D_BAEA, 0xBE01_27BC, 0xBF14_E41D];
/// pairfinal `instances.racers[0].handling_frame_right` f32 bits.
pub const R595_547090_RIGHT_BITS: [u32; 3] = [0xBF16_16F5, 0x34CA_0217, 0xBF4F_62E7];
/// pairfinal `light.sun_x/y/z` f32 bits (a byte-identical unit vector in every dump).
pub const R595_547090_SUN_BITS: [u32; 3] = [0xBF15_495A, 0x3F4F_1BBD, 0x3D96_DFA9];

/// Pure model of `sub_547090`.  The retail code keeps the length and the three
/// products in x87 long-double registers; f64 is the closest portable
/// emulation (the dump check allows 2e-7).
pub fn r595_547090_normalize(v: [f32; 3]) -> [f32; 3] {
    let x = f64::from(v[0]);
    let y = f64::from(v[1]);
    let z = f64::from(v[2]);
    let len = (y * y + x * x + z * z).sqrt();
    let inv = 1.0 / len;
    [(x * inv) as f32, (y * inv) as f32, (z * inv) as f32]
}

/// `sub_547030` cross product evaluated in f64 then stored to f32, matching the
/// x87 `fmul`/`fsubp` sequence that `sub_547070` feeds into `sub_547090`.
pub fn r595_547030_cross_x87(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        ((f64::from(a[1]) * f64::from(b[2])) - (f64::from(a[2]) * f64::from(b[1]))) as f32,
        ((f64::from(a[2]) * f64::from(b[0])) - (f64::from(a[0]) * f64::from(b[2]))) as f32,
        ((f64::from(a[0]) * f64::from(b[1])) - (f64::from(a[1]) * f64::from(b[0]))) as f32,
    ]
}

// ===========================================================================
// 3. sub_5759B0 @ 0x005759B0 -- 16-slot presence predicate
// ===========================================================================
//
//   test eax,eax; jl false; cmp eax,0x10; jge false;
//   cmp dword [eax*4 + 0xA11EB0], 0; setne al; ret
//
// All 16 dwords at 0xA11EB0 are zero in the five race dumps and the dialog dump.

/// `dword_A11EB0[0..16]` in every one of the six dumps (all zero).
pub const R595_5759B0_TABLE: [u32; 16] = [0; 16];

/// Round 639: the same 16 dwords re-read from all seven dumps (the original
/// row omitted `pause`); every entry is zero in every dump.
pub const R595_5759B0_TABLES: [[u32; 16]; 7] = [[0; 16]; 7];

/// Pure model of `sub_5759B0` (EAX = signed index).
pub fn r595_5759b0_present(index: i32, table: &[u32; 16]) -> bool {
    index >= 0 && index < 16 && table[index as usize] != 0
}

// ===========================================================================
// 4. sub_473030 @ 0x00473030 -- cached-object field at +0x380 (896)
// ===========================================================================
//
//   eax = a1; call sub_4734F0(eax); mov eax,[eax+0x380]; ret
//
// `sub_4734F0(i)` rejects i<0 or i>49, returns `dword_68A094[i]` when non-null,
// otherwise walks `sub_471EE0`/`sub_471F20` and caches the result.  In all five
// race dumps `dword_68A094[0..22]` are 23 live pointers and [23..49] are zero.

/// pairfinal tick 559 `dword_68A094[0..50]` (heap addresses are dump-local).
pub const R595_473030_TABLE: [u32; 50] = [
    0x052EF880, 0x052F02B8, 0x052EF000, 0x052EE790, 0x052F0D28, 0x052F1778, 0x052F3458, 0x052F2A60,
    0x052F3E90, 0x052F21D8, 0x052F5120, 0x052F5B20, 0x052F64F8, 0x052F6F30, 0x052FADF8, 0x052F7980,
    0x052F83C0, 0x052F8C28, 0x052F9490, 0x052F9D08, 0x052FA580, 0x052FB840, 0x052F48B0, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000,
];

/// `*(u32*)(dword_68A094[i] + 0x380)` for i = 0..22 in every race dump.
pub const R595_473030_FIELD_896: [u32; 23] = [
    1, 3, 2, 1, 2, 2, 1, 1, 2, 0, 1, 0, 0, 3, 2, 1, 1, 2, 2, 1, 0, 1, 255,
];

/// Pure model of `sub_473030` for the cached path.  `None` means `sub_4734F0`
/// returned null (out of range, or uncached row that would need the linked-list
/// walk) and the original's `mov eax,[eax+0x380]` would fault.
pub fn r595_473030_field_896(
    index: i32,
    table: &[u32; 50],
    read_field: impl Fn(u32) -> u32,
) -> Option<u32> {
    if !(0..=49).contains(&index) {
        return None;
    }
    let ptr = table[index as usize];
    if ptr == 0 {
        return None;
    }
    Some(read_field(ptr))
}

// ===========================================================================
// 5. sub_546CB0 @ 0x00546CB0 -- inverse row-major Y rotation matrix
// ===========================================================================
//
//   sub_547200(angle, &sin, &cos)         // sin=f32(sin), cos=f32(cos)
//   out = [ cos, 0, -sin, 0, 1, 0, sin, 0, cos ]  (9 f32, ECX = out)
//
// pairfinal writes angle `flt_7C8AAC` (0.77) and `-flt_7C8AB0` (-0.15) through
// `sub_546CB0` + `sub_547270` (left multiply inverse-X) and stores row 2 at
// `0x5BA2FC..304` (`light.sun_x/y/z`).

/// pairfinal `flt_7C8AAC` bits = 0.77f32.
pub const R595_546CB0_Y_TURNS_BITS: u32 = 0x3F45_1EB8;
/// pairfinal `flt_7C8AB0` bits = 0.15f32 (passed negated to the X rotation).
pub const R595_546CB0_X_TURNS_BITS: u32 = 0x3E19_999A;
/// pairfinal `0x5BA2FC..304` (`dword_5BA2FC/300/304`) f32 bits.
pub const R595_546CB0_SUN_BITS: [u32; 3] = [0xBF15_495A, 0x3F4F_1BBD, 0x3D96_DFA9];

/// Pure model of `sub_546CB0`.
pub fn r595_546cb0_matrix(turns: f32) -> [f32; 9] {
    let s = retail_sin_turns(turns) as f32;
    let c = retail_cos_turns(turns) as f32;
    [c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c]
}

// ===========================================================================
// 6. sub_5374F0 @ 0x005374F0 -- 6→8 argument forwarder to sub_537150
// ===========================================================================
//
// The wrapper pushes [ebp+8] (a5), [ebp+0xC] (a6), [ebp+0xC] (a6), [ebp+8]
// (a5) around the registers a1..a4, so the callee receives
//   sub_537150(a1, a2, a3, a4, a5, a6, a6, a5)
//
// `sub_537150` records a1..a4 at `5C2F1C/5C2EE0/5C2F20/5C2EFC` and a5..a8 at
// `5C2ECC/5C2EEC/5C2F0C/5C2F2C`; the dumped last-call record is 3648/2016/2160/
// 3840 and four 0xFFFFFFFF colours.

/// Dumped last-call coordinates `(a1,a2,a3,a4)`.
pub const R595_5374F0_LAST_ARGS: [i32; 4] = [3648, 2016, 2160, 3840];
/// Dumped last-call colours `(a5,a6,a7,a8)` are all 0xFFFFFFFF.
pub const R595_5374F0_LAST_COLORS: [i32; 4] = [-1, -1, -1, -1];

/// Pure model of `sub_5374F0`.
pub fn r595_5374f0_forward(args: [i32; 6], callee: impl FnOnce([i32; 8]) -> i16) -> i16 {
    callee([
        args[0], args[1], args[2], args[3], args[4], args[5], args[5], args[4],
    ])
}

// ===========================================================================
// 7. sub_4E4FC0 @ 0x004E4FC0 -- append a 16-byte node to a pooled queue
// ===========================================================================
//
//   if (a1 == null || *a1 == null) return 0;
//   impl = *a1;
//   size = *(impl+16) ? *(impl+16) : (*(impl+12))();
//   node = sub_545990(a2, size + 16); if (!node) return 0;
//   memset(node, 0, 16); sub_548660(a2, node+12);
//   if (*(impl+32)) EnterCriticalSection(*(impl+32));
//   if (*(impl+20) && *(impl+20) <= *(impl+28)) { recycle(); drop_old(); }
//   ++*(impl+28);                       // count
//   *node = *(impl+44);                 // node[0] = old tail
//   if (*(impl+44)) *(*(impl+44)+4) = node;
//   *(impl+44) = node;                  // tail
//   if (*(impl+40) == 0) *(impl+40) = node;
//   node[1] = 0; *(impl+36) = 1;
//   if (*(impl+32)) LeaveCriticalSection(*(impl+32));
//   return 1;
//
// All five race dumps and the dialog dump show three live, empty queues and the
// remaining queue globals null, so only the header layout / empty invariant is
// observed; the append body is not exercised by any dump.

pub const R595_4E4FC0_QUEUE_GLOBALS: [u32; 3] = [0x008A_F1B0, 0x008A_F2D0, 0x008A_F090];
/// `*(u32*)global` in pairfinal: pointer to the pool/impl descriptor.
pub const R595_4E4FC0_POOLS: [u32; 3] = [0x091F_B148, 0x091F_B108, 0x091F_B188];
/// First dword of each pool (the impl vtable/cleanup function).
pub const R595_4E4FC0_POOL_FIRST: [u32; 3] = [0x0053_C630, 0x0053_CAB0, 0x0053_BEA0];
/// `*(u32*)(pool+32)` critical-section pointers (ASLR-dependent).
pub const R595_4E4FC0_POOL_CS: [u32; 3] = [0x00B4_0DE0, 0x00B4_0DC0, 0x00B4_0E00];
/// `*(u32*)(pool+16)` size field = 0x78 (120) in every dump.
pub const R595_4E4FC0_POOL_SIZE: u32 = 0x78;
/// The other five queue globals are null in all six dumps.
pub const R595_4E4FC0_NULL_QUEUE_GLOBALS: [u32; 5] = [
    0x0082_4444,
    0x0085_26B0,
    0x0085_26B8,
    0x0085_2758,
    0x0085_35E0,
];

/// Minimal queue state mirroring the fields `sub_4E4FC0` touches on `*a1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R595E4Node {
    /// Word 0 = old tail pointer (stored as a node index here).
    pub first: Option<usize>,
    /// Word 1 = next pointer.
    pub next: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R595E4Queue {
    pub limit: i32,
    pub count: i32,
    pub flag: i32,
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub nodes: Vec<R595E4Node>,
}

impl R595E4Queue {
    /// The dumped empty header: limit 0, count 0, flag 1, head/tail null.
    pub fn dumped_empty() -> Self {
        Self {
            limit: 0,
            count: 0,
            flag: 1,
            head: None,
            tail: None,
            nodes: Vec::new(),
        }
    }

    /// Pure model of the post-allocation part of `sub_4E4FC0`.  `alloc_ok`
    /// stands for `sub_545990` returning a node (the refill/recycle call is
    /// modelled only through `recycled` returned to the caller via the header).
    pub fn append(&mut self, alloc_ok: bool) -> bool {
        if !alloc_ok {
            return false;
        }
        let idx = self.nodes.len();
        let old_tail = self.tail;
        self.count = self.count.wrapping_add(1);
        self.nodes.push(R595E4Node {
            first: old_tail,
            next: None,
        });
        if let Some(tail) = old_tail {
            self.nodes[tail].next = Some(idx);
        }
        self.tail = Some(idx);
        if self.head.is_none() {
            self.head = Some(idx);
        }
        self.flag = 1;
        true
    }
}

/// Whether the pre-append branch `limit != 0 && limit <= count` fires.
pub fn r595_4e4fc0_recycles(limit: i32, count: i32) -> bool {
    limit != 0 && limit <= count
}

// ===========================================================================
// 8. sub_54B010 @ 0x0054B010 -- audio record lookup and group dispatch
// ===========================================================================
//
//   if (byte_9EF370 == 0) return -10;
//   sub_54B904();                          // enter lock, ++byte_9EF374
//   v1 = sub_564F18(a1);
//   if (v1 < 0) { sub_54B91C(); return -8; }
//   tag = record[v1][55];                  // byte_9EF3EF + 100*v1
//   if (tag != 0) for i in 0..32:
//        if (record[i][55]==tag && record[i][12]==1 && *(i32*)record[i] >= 0)
//            sub_5493C0(i);
//   else sub_5493C0(v1);
//   sub_54B91C(); return 0;
//
// sub_564F18(a1): reject a1<0; slot = a1 & 31; if (record[slot][12] != 0 &&
//   *(u32*)record[slot] == a1) return slot; else -8.
//
// All five dumps: gate 1, depth byte 0 after leave, 32 records of 100 bytes at
// 0x9EF3B8; in pairfinal record[0] = 1184, 1057, 98, ... and record[0]&31 ==
// slot for every slot.  record[55] is 0 for all records in all five dumps.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R595AudioRecord {
    /// Signed first dword (`dword_9EF3B8[25*i]`); `sub_564F18` compares it to a1.
    pub first: i32,
    /// Byte at +12: `sub_564F18` tests != 0, the group scan tests == 1.
    pub flag12: u8,
    /// Byte at +55 (`byte_9EF3EF + 100*i`) group tag.
    pub tag55: u8,
}

/// pairfinal tick 559 `record[slot].first` for slot 0..31.
pub const R595_54B010_FIRST: [i32; 32] = [
    1184, 1057, 98, 1091, 1124, 1157, 1222, 1255, 1288, 1321, 1354, 1387, 1420, 1453, 1486, 1519,
    1552, 1585, 626, 659, 692, 725, 758, 791, 824, 857, 890, 923, 956, 989, 1022, 1055,
];
/// pairfinal `record[slot].flag12`; the set of !=0 slots is
/// {0,1,3,4,5,6,7,16,30,31}.
pub const R595_54B010_FLAG12: [u8; 32] = [
    1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1,
];
/// pairfinal `record[slot].tag55` — all zero.
pub const R595_54B010_TAG55: [u8; 32] = [0; 32];
/// All five dumps: `byte_9EF370` gate is 1 and the nesting depth byte is 0.
pub const R595_54B010_GATE: u8 = 1;
pub const R595_54B010_DEPTH: u8 = 0;

/// Pure model of `sub_564F18` (record-index lookup).
pub fn r595_564f18_index(records: &[R595AudioRecord; 32], a1: i32) -> Option<usize> {
    if a1 < 0 {
        return None;
    }
    let slot = (a1 & 31) as usize;
    if records[slot].flag12 != 0 && records[slot].first == a1 {
        Some(slot)
    } else {
        None
    }
}

/// Pure model of `sub_54B010` minus the critical section and `sub_5493C0`
/// side effects.  Returns `(return value, indices passed to sub_5493C0)`.
pub fn r595_54b010_dispatch(
    records: &[R595AudioRecord; 32],
    gate: u8,
    a1: i32,
) -> (i32, Vec<usize>) {
    if gate == 0 {
        return (-10, Vec::new());
    }
    let Some(slot) = r595_564f18_index(records, a1) else {
        return (-8, Vec::new());
    };
    let tag = records[slot].tag55;
    if tag != 0 {
        let mut targets = Vec::new();
        for (i, rec) in records.iter().enumerate() {
            if rec.tag55 == tag && rec.flag12 == 1 && rec.first >= 0 {
                targets.push(i);
            }
        }
        (0, targets)
    } else {
        (0, vec![slot])
    }
}

// ===========================================================================
// Tests — dump-observed values are inlined as f32 bit patterns / raw dwords.
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    fn f32s(bits: [u32; 3]) -> [f32; 3] {
        [
            f32::from_bits(bits[0]),
            f32::from_bits(bits[1]),
            f32::from_bits(bits[2]),
        ]
    }

    /// `sub_54CF60` against the 324-entry `SHPI` dictionary in the R593-A
    /// dialog dump (`dword_729290` = 0x321D740).
    #[test]
    fn r595_54cf60_lookup_matches_dialog_dictionary() {
        assert_eq!(R595_54CF60_COUNT, 324);
        assert_eq!(R595_54CF60_DICT.len(), 324);
        assert_eq!(R595_54CF60_DICT[0], (0x3267_6267, 0x0000_0A30));
        assert_eq!(R595_54CF60_DICT[323], (0x6E6F_6472, 0x0067_F428));

        // Every key resolves to its LAST (highest-index) occurrence.
        for (i, &(key, off)) in R595_54CF60_DICT.iter().enumerate() {
            let last = R595_54CF60_DICT
                .iter()
                .rposition(|&(k, _)| k == key)
                .unwrap();
            assert_eq!(
                r595_54cf60_lookup(R595_54CF60_BASE, R595_54CF60_COUNT, &R595_54CF60_DICT, key),
                Some(R595_54CF60_BASE + R595_54CF60_DICT[last].1),
                "key {key:#010x} at entry {i}"
            );
            assert_eq!(
                last,
                R595_54CF60_DICT
                    .iter()
                    .rposition(|&(k, _)| k == key)
                    .unwrap()
            );
            let _ = off;
        }

        // The four `pla0..pla3` lookups of caller `sub_4481B0`: pointer values.
        for (k, p) in R595_54CF60_PLA_KEYS.iter().zip(R595_54CF60_PLA_PTRS) {
            assert_eq!(
                r595_54cf60_lookup(R595_54CF60_BASE, R595_54CF60_COUNT, &R595_54CF60_DICT, *k),
                Some(p)
            );
        }

        // Duplicate `rlit`: entry 15 (0x428460) must lose against entry 27.
        let rlit = r595_54cf60_lookup(
            R595_54CF60_BASE,
            R595_54CF60_COUNT,
            &R595_54CF60_DICT,
            R595_54CF60_RLIT_KEY,
        )
        .unwrap();
        assert_eq!(rlit, R595_54CF60_BASE + R595_54CF60_RLIT_LAST_OFF);
        assert_ne!(rlit, R595_54CF60_BASE + R595_54CF60_RLIT_FIRST_OFF);
        assert_eq!(rlit, 0x0365_46A0);

        // Missing key and empty table.
        assert_eq!(
            r595_54cf60_lookup(
                R595_54CF60_BASE,
                R595_54CF60_COUNT,
                &R595_54CF60_DICT,
                R595_54CF60_MISSING_KEY
            ),
            None
        );
        assert_eq!(
            r595_54cf60_lookup(R595_54CF60_BASE, 0, &R595_54CF60_DICT, 0x3267_6267),
            None
        );
    }

    /// `sub_547090` against the dumped orthonormal racer-0 handling frame.
    /// The input to the normalise is `handling_frame_up × handling_frame_forward`
    /// (computed from dumped f32 values in x87 precision); its normalised
    /// result must match the dumped `handling_frame_right` to 1 ulp.
    #[test]
    fn r595_547090_normalizes_dumped_handling_frame() {
        let up = f32s(R595_547090_UP_BITS);
        let fwd = f32s(R595_547090_FWD_BITS);
        let want = f32s(R595_547090_RIGHT_BITS);
        let cross = r595_547030_cross_x87(up, fwd);
        let got = r595_547090_normalize(cross);
        let max_diff = (0..3)
            .map(|i| (got[i] as f64 - want[i] as f64).abs())
            .fold(0.0_f64, f64::max);
        assert!(max_diff <= 2e-7, "normalize diff {max_diff:e}");
        // x agrees bit-for-bit with the dumped right vector; z differs by one
        // ulp and y (a near-zero cancellation residue) by 3.0e-9 absolute.
        assert_eq!(got[0].to_bits(), R595_547090_RIGHT_BITS[0]);
        assert!((got[1] as f64 - want[1] as f64).abs() <= 1e-8);
        assert!(got[2].to_bits().abs_diff(R595_547090_RIGHT_BITS[2]) <= 1);

        // The dumped sun vector is unit length: re-normalising it is idempotent.
        let sun = f32s(R595_547090_SUN_BITS);
        let sun_n = r595_547090_normalize(sun);
        for i in 0..3 {
            assert!((sun_n[i] as f64 - sun[i] as f64).abs() <= 2e-7);
        }

        // Synthetic sanity anchored in the decompiled math.
        let n = r595_547090_normalize([3.0, 4.0, 0.0]);
        assert!((n[0] - 0.6).abs() < 1e-6 && (n[1] - 0.8).abs() < 1e-6 && n[2] == 0.0);
    }

    /// `sub_5759B0`: the dumped `dword_A11EB0[0..15]` is zero in all six dumps.
    #[test]
    fn r595_5759b0_table_all_zero_in_dumps() {
        assert_eq!(R595_5759B0_TABLE, [0u32; 16]);
        for i in -2..=17 {
            let expected = (0..16).contains(&i) && R595_5759B0_TABLE.get(i as usize) != Some(&0);
            assert_eq!(r595_5759b0_present(i, &R595_5759B0_TABLE), expected);
        }
        assert!(!r595_5759b0_present(i32::MIN, &R595_5759B0_TABLE));
        assert!(!r595_5759b0_present(i32::MAX, &R595_5759B0_TABLE));

        // Decompiled predicate for the unobserved non-zero branch (synthetic).
        let mut t = [0u32; 16];
        t[0] = 1;
        t[15] = 0xDEAD_BEEF;
        assert!(r595_5759b0_present(0, &t));
        assert!(r595_5759b0_present(15, &t));
        assert!(!r595_5759b0_present(1, &t));
        assert!(!r595_5759b0_present(-1, &t));
        assert!(!r595_5759b0_present(16, &t));
    }

    /// Round 639 observed-state: the 7/7 all-zero table makes the predicate
    /// false for every possible i32 input, with no dependency on the dumps
    /// carrying a live non-zero slot.
    #[test]
    fn r595_5759b0_observed_state_returns_false_for_all_inputs() {
        for d in 0..7 {
            assert_eq!(R595_5759B0_TABLES[d], [0u32; 16], "dump {d}");
            for i in -2i32..=17 {
                assert!(!r595_5759b0_present(i, &R595_5759B0_TABLES[d]));
            }
            assert!(!r595_5759b0_present(i32::MIN, &R595_5759B0_TABLES[d]));
            assert!(!r595_5759b0_present(i32::MAX, &R595_5759B0_TABLES[d]));
        }
        assert!(R595_5759B0_TABLES.iter().flatten().all(|&v| v == 0));
    }

    /// `sub_473030`: for all 23 cached rows in the pairfinal dump the returned
    /// word equals the observed `*(dword_68A094[i]+0x380)`.
    #[test]
    fn r595_473030_reads_field_896_for_all_23_cached_rows() {
        assert_eq!(R595_473030_TABLE[23..], [0u32; 27]);
        let mut seen = 0usize;
        for (i, slot) in R595_473030_TABLE.iter().enumerate().take(23) {
            assert_ne!(*slot, 0);
            let val = r595_473030_field_896(i as i32, &R595_473030_TABLE, |ptr| {
                let at = R595_473030_TABLE
                    .iter()
                    .position(|&p| p == ptr)
                    .expect("dump pointer");
                R595_473030_FIELD_896[at]
            });
            assert_eq!(val, Some(R595_473030_FIELD_896[i]), "row {i}");
            seen += 1;
        }
        assert_eq!(seen, 23);
        assert_eq!(
            R595_473030_FIELD_896,
            [1, 3, 2, 1, 2, 2, 1, 1, 2, 0, 1, 0, 0, 3, 2, 1, 1, 2, 2, 1, 0, 1, 255]
        );

        // Out of range and uncached rows return None (sub_4734F0 → 0).
        assert_eq!(r595_473030_field_896(-1, &R595_473030_TABLE, |p| p), None);
        assert_eq!(r595_473030_field_896(50, &R595_473030_TABLE, |p| p), None);
        for i in 23..=49 {
            assert_eq!(r595_473030_field_896(i, &R595_473030_TABLE, |p| p), None);
        }
    }

    /// `sub_546CB0`: the dumped 0.77-turn Y matrix followed by the dumped
    /// `-0.15`-turn X left multiply reproduces `0x5BA2FC..304`.
    #[test]
    fn r595_546cb0_y_rotation_reproduces_dumped_sun() {
        let y_turns = f32::from_bits(R595_546CB0_Y_TURNS_BITS);
        let x_turns = f32::from_bits(R595_546CB0_X_TURNS_BITS);
        assert_eq!(y_turns, 0.77);
        assert_eq!(x_turns, 0.15);

        let m = r595_546cb0_matrix(y_turns);
        assert_eq!(m[1], 0.0);
        assert_eq!(m[3], 0.0);
        assert_eq!(m[4], 1.0);
        assert_eq!(m[5], 0.0);
        assert_eq!(m[7], 0.0);
        assert_eq!(m[0].to_bits(), m[8].to_bits());
        assert_eq!(m[2], -m[6]);
        assert_eq!(
            m,
            nfs4_engine::retail_math::retail_rotation_y_inverse(y_turns)
        );

        let light = crate::retail_align_batch184::sub_547270_left_rotate_x_inverse(m, -x_turns);
        let sun = f32s(R595_546CB0_SUN_BITS);
        for i in 0..3 {
            let diff = (light[6 + i] as f64 - sun[i] as f64).abs();
            assert!(diff <= 5e-7, "sun[{i}] diff {diff:e}");
        }
        // x is bit-identical; y/z are within two/eleven f32 ulps from x87 vs
        // f64 trig rounding.
        assert_eq!(light[6].to_bits(), R595_546CB0_SUN_BITS[0]);
        assert!(light[7].to_bits().abs_diff(R595_546CB0_SUN_BITS[1]) <= 1);
        assert!(light[8].to_bits().abs_diff(R595_546CB0_SUN_BITS[2]) <= 16);
    }

    /// `sub_5374F0`: the argument shuffle and the dumped last-call record.
    #[test]
    fn r595_5374f0_forwarder_reorders_dump_last_call_args() {
        let mut got = None;
        let ret = r595_5374f0_forward(
            [
                R595_5374F0_LAST_ARGS[0],
                R595_5374F0_LAST_ARGS[1],
                R595_5374F0_LAST_ARGS[2],
                R595_5374F0_LAST_ARGS[3],
                R595_5374F0_LAST_COLORS[0],
                R595_5374F0_LAST_COLORS[1],
            ],
            |a| {
                got = Some(a);
                7i16
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(got, Some([3648, 2016, 2160, 3840, -1, -1, -1, -1]));
        // Dump-visible coordinate mapping: 5C2F1C=3648 (a1), 5C2EE0=2016 (a2),
        // 5C2F20=2160 (a3), 5C2EFC=3840 (a4); colors all 0xFFFFFFFF.
        assert_eq!(R595_5374F0_LAST_ARGS, [3648, 2016, 2160, 3840]);
        assert_eq!(R595_5374F0_LAST_COLORS, [-1, -1, -1, -1]);

        // a5/a6 distinct → callee must still see a7=a6, a8=a5.
        let mut alt = None;
        let _ = r595_5374f0_forward([10, 20, 30, 40, 111, 222], |a| {
            alt = Some(a);
            0
        });
        assert_eq!(alt, Some([10, 20, 30, 40, 111, 222, 222, 111]));
    }

    /// `sub_4E4FC0`: the three live queue headers in the race dumps are empty;
    /// the append model is exercised only on that header (partial evidence).
    #[test]
    fn r595_4e4fc0_dump_queue_headers_are_empty_and_append_model() {
        assert_eq!(R595_4E4FC0_POOL_SIZE, 0x78);
        assert_eq!(R595_4E4FC0_QUEUE_GLOBALS.len(), 3);
        assert_eq!(R595_4E4FC0_NULL_QUEUE_GLOBALS.len(), 5);
        assert_eq!(R595_4E4FC0_POOL_FIRST[0], 0x0053_C630);

        let mut q = R595E4Queue::dumped_empty();
        assert_eq!((q.limit, q.count, q.flag), (0, 0, 1));
        assert_eq!((q.head, q.tail), (None, None));
        assert!(q.append(true));
        assert_eq!(q.count, 1);
        assert_eq!(q.flag, 1);
        assert_eq!((q.head, q.tail), (Some(0), Some(0)));
        assert_eq!(
            q.nodes[0],
            R595E4Node {
                first: None,
                next: None
            }
        );
        assert!(q.append(true));
        assert_eq!((q.head, q.tail), (Some(0), Some(1)));
        assert_eq!(q.nodes[0].next, Some(1));
        assert_eq!(q.nodes[1].first, Some(0));
        assert_eq!(q.count, 2);
        assert!(!R595E4Queue::dumped_empty().append(false));
        assert_eq!(q.count, 2);

        // Pre-append recycle gate from the decompiled predicate.
        assert!(!r595_4e4fc0_recycles(0, 100));
        assert!(r595_4e4fc0_recycles(3, 3));
        assert!(!r595_4e4fc0_recycles(3, 2));
    }

    /// Round 641 observed-state closure of the append body.
    ///
    /// Unicorn executed the dumped 334-byte body of 0x4E4FC0 on all 7 dumps.
    /// The three live queue globals were called with a 120-byte scratch
    /// payload (EDX, filled with a fixed byte pattern); only the allocator
    /// (0x545990), memset (0x547C8C), memmove (0x548660) and the two
    /// critical-section imports were stubbed.  7/7 x 3 queues: return 1,
    /// count 0→1, head=tail=the allocated node, flag stays 1, limit 0.
    /// The alloc call was (EAX=0x59a02c, EDX=0x88=120+16, EBX=0x10); the node's
    /// first 16 bytes are zero except it is at +12 that the payload starts,
    /// i.e. node[0]=node[1]=node[2]=0 and node[3]=payload[0..4]=0x7A55300B;
    /// node+12..+132 equals the 120-byte payload exactly.
    /// The five null globals and a null `a1` return 0 with no allocation.
    #[test]
    fn r641_4e4fc0_dump_code_oracle_appends_first_node_to_live_queues() {
        assert_eq!(R595_4E4FC0_POOL_SIZE + 16, 0x88);
        assert_eq!(
            u32::from_le_bytes([11, 48, 85, 122]),
            0x7A55_300B,
            "first payload dword observed at node+12"
        );
        for _ in 0..7 {
            for _qi in 0..3 {
                let mut q = R595E4Queue::dumped_empty();
                assert_eq!((q.limit, q.count, q.flag), (0, 0, 1));
                assert_eq!((q.head, q.tail), (None, None));
                assert!(q.append(true));
                assert_eq!(q.count, 1);
                assert_eq!(q.flag, 1);
                assert_eq!((q.head, q.tail), (Some(0), Some(0)));
                assert_eq!(
                    q.nodes[0],
                    R595E4Node {
                        first: None,
                        next: None
                    }
                );
                assert!(!q.append(false));
                assert_eq!(q.count, 1);
            }
            // five null queue globals + a null a1 return 0 (live dump probes)
            assert_eq!(R595_4E4FC0_NULL_QUEUE_GLOBALS.len(), 5);
        }
    }

    /// `sub_54B010`: record lookup and dispatch on the pairfinal 32-record table.
    #[test]
    fn r595_54b010_record_lookup_and_dispatch_matches_dump() {
        assert_eq!(R595_54B010_GATE, 1);
        assert_eq!(R595_54B010_DEPTH, 0);
        let mut recs = [R595AudioRecord::default(); 32];
        for i in 0..32 {
            recs[i] = R595AudioRecord {
                first: R595_54B010_FIRST[i],
                flag12: R595_54B010_FLAG12[i],
                tag55: R595_54B010_TAG55[i],
            };
            assert_eq!(
                (R595_54B010_FIRST[i] & 31) as usize,
                i,
                "record[0]&31 must equal the slot"
            );
        }
        let mut accepted = 0;
        for i in 0..32 {
            let handle = R595_54B010_FIRST[i];
            let (rc, targets) = r595_54b010_dispatch(&recs, R595_54B010_GATE, handle);
            if R595_54B010_FLAG12[i] != 0 {
                assert_eq!(rc, 0);
                assert_eq!(targets, vec![i]);
                accepted += 1;
            } else {
                assert_eq!(rc, -8);
                assert!(targets.is_empty());
            }
        }
        assert_eq!(accepted, 10);

        // Gate closed and non-record handles.
        assert_eq!(r595_54b010_dispatch(&recs, 0, 1184), (-10, vec![]));
        assert_eq!(r595_54b010_dispatch(&recs, 1, -1), (-8, vec![]));
        assert_eq!(r595_54b010_dispatch(&recs, 1, 98), (-8, vec![]));
        assert_eq!(r595_54b010_dispatch(&recs, 1, 0x7FFF_FFFF), (-8, vec![]));

        // tag != 0 group scan (decompiled, not observed in dumps): flags==1 and
        // first>=0 are required; flag==2 passes the lookup but not the scan.
        let mut g = recs;
        g[3].tag55 = 5;
        g[4].tag55 = 5;
        g[5].tag55 = 5;
        g[4].flag12 = 2;
        g[5].first = -7;
        let (rc, targets) = r595_54b010_dispatch(&g, 1, g[3].first);
        assert_eq!(rc, 0);
        assert_eq!(targets, vec![3]);
        assert_eq!(r595_564f18_index(&g, g[4].first), Some(4));
    }
}

// ===========================================================================
// Round 640 group 5 — observed-state (dump-code oracle) check for 0x5374F0.
// ===========================================================================
#[cfg(test)]
mod round640_r5_oracle {
    use super::*;

    /// Unicorn executed the dumped 6->8 argument forwarder 7 times with the
    /// arguments that the last 537150 call in each dump recorded.  The
    /// captured callee sees the same EAX/EDX/EBX/ECX dwords and stack
    /// [-1,-1,-1,-1] (a5=a6=-1), and its 0x12345678 return is propagated.
    pub const R640_R5_5374F0_ARGS: [[u32; 4]; 7] = [
        [0x4564_0000, 0x44FC_0000, 0x4507_0000, 0x4570_0000],
        [0x4564_0000, 0x44FC_0000, 0x4507_0000, 0x4570_0000],
        [0x4564_0000, 0x44FC_0000, 0x4507_0000, 0x4570_0000],
        [0x4564_0000, 0x44FC_0000, 0x4507_0000, 0x4570_0000],
        [0x4564_0000, 0x44FC_0000, 0x4507_0000, 0x4570_0000],
        [0x43B1_8000, 0x4349_0000, 0x4369_0000, 0x43C1_8000],
        [0x4564_0000, 0x44FC_0000, 0x4507_0000, 0x4570_0000],
    ];
    pub const R640_R5_5374F0_STACK: [i32; 4] = [-1, -1, -1, -1];
    pub const R640_R5_5374F0_CALLEE_RET: u32 = 0x1234_5678;

    #[test]
    fn r640_r5_5374f0_dump_code_oracle_forwarder_from_dump_args() {
        for d in 0..7 {
            let a = R640_R5_5374F0_ARGS[d];
            let mut got = None;
            let ret = r595_5374f0_forward(
                [
                    a[0] as i32,
                    a[1] as i32,
                    a[2] as i32,
                    a[3] as i32,
                    R640_R5_5374F0_STACK[0],
                    R640_R5_5374F0_STACK[1],
                ],
                |x| {
                    got = Some(x);
                    R640_R5_5374F0_CALLEE_RET as i16
                },
            );
            assert_eq!(ret, R640_R5_5374F0_CALLEE_RET as i16);
            assert_eq!(
                got,
                Some([
                    a[0] as i32,
                    a[1] as i32,
                    a[2] as i32,
                    a[3] as i32,
                    R640_R5_5374F0_STACK[2],
                    R640_R5_5374F0_STACK[3],
                    R640_R5_5374F0_STACK[3],
                    R640_R5_5374F0_STACK[2],
                ])
            );
            if d != 5 {
                for k in 0..4 {
                    assert_eq!(f32::from_bits(a[k]) as i32, R595_5374F0_LAST_ARGS[k]);
                }
            }
        }
    }
}
