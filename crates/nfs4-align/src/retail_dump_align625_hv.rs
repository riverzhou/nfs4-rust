//! Round 625 Batch HV -- dump-numeric alignment of 26 short functions (74-79 B).
//!
//! Every body is byte-identical in all 7 dumps (`kit.code_pin`), and every
//! global/table below was read through `tools/research/dump_align_kit.py`
//! (ranges-mapped dumps; never raw VA indexing). Pointer occurrences in the
//! dumps are quoted where the IDA caller count is zero.

#![allow(dead_code)]

pub const R625HV_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R625HV_NAMES: [&str; 26] = [
    "sub_53C8A0",
    "sub_56BDD0",
    "sub_5804C0",
    "sub_4B3040",
    "sub_53C2F0",
    "sub_551C90",
    "sub_56BA10",
    "sub_56E250",
    "sub_5771D0",
    "sub_476EA0",
    "sub_4A1EE0",
    "sub_583E38",
    "sub_585BD4",
    "sub_486060",
    "sub_487500",
    "sub_487550",
    "sub_487A50",
    "sub_48E300",
    "sub_459E10",
    "sub_4A1510",
    "sub_4B2600",
    "sub_54C140",
    "sub_56E480",
    "sub_58A084",
    "sub_58A0D3",
    "sub_58A3DE",
];

pub const R625HV_EAS: [u32; 26] = [
    0x0053_C8A0,
    0x0056_BDD0,
    0x0058_04C0,
    0x004B_3040,
    0x0053_C2F0,
    0x0055_1C90,
    0x0056_BA10,
    0x0056_E250,
    0x0057_71D0,
    0x0047_6EA0,
    0x004A_1EE0,
    0x0058_3E38,
    0x0058_5BD4,
    0x0048_6060,
    0x0048_7500,
    0x0048_7550,
    0x0048_7A50,
    0x0048_E300,
    0x0045_9E10,
    0x004A_1510,
    0x004B_2600,
    0x0054_C140,
    0x0056_E480,
    0x0058_A084,
    0x0058_A0D3,
    0x0058_A3DE,
];

pub const R625HV_SIZES: [u16; 26] = [
    74, 74, 74, 75, 75, 75, 75, 75, 75, 76, 76, 76, 76, 77, 77, 77, 77, 77, 79, 79, 79, 79, 79, 79,
    79, 79,
];

pub const R625HV_CODE_SHA256: [&str; 26] = [
    "8f672b93d6afbc6aae5b3631f6048c13e131e206ff39b21ed8b531d700ce8f4b",
    "072ff7e790edc02b248453b8154f96e0c6531e08735cdab404b675f20078a3f6",
    "87afae4538287a5d74ba13814bba22702d59abe2354b493704f559373355cccf",
    "4b06994e12da12082d394215a49b77e30219290a524708d358ef988a1dbe148e",
    "7f435e329e7a4c82dfd3bfb2bab0175b943a751bbd1aa0a650381c4698e31088",
    "512b2b68fd93e94c421326c377cf49205687a91ab75340ee022a154aee070fb1",
    "beb5b3fe8e3558e9ecf22978754927631152b7d23c40b153ab705194aad282fe",
    "0a2591a20f88915ae4e314ec09500527c431e1d0b4d157bd232e336db478d52e",
    "f90edefc5ebf9edbc3b507b925467ddd16c1f192b69ef238c19f348b97563d51",
    "84d5b453bd0b1bb64ca50c1d1caee7d1d4a5f4eb94e4149ac0701c28f3f7589a",
    "10d6b167e784ea3d40ba57aa8c129e2045efbdb1a5e86a2d19d313bd0b790cab",
    "a24770c918234114a250f90fadeafceba231caba915329cfbce4960f1c86ed88",
    "2ffa2b690980a836bffdb9ea07cb0a39529c86e3919a6c1ab6d2b23fcbe05a7f",
    "fc288bf5d204584ed6891b71310ab9664b7d7955e2887b7f8d03f91a4c9ff065",
    "a98fb36d3083cdd830fdb962da45bad2d514d8538acb4fa41a48c14f28e31144",
    "d59ad821a6c940dc0b3e3f22bd2c3e37372a8b53c01497d68238eb886e5a20ca",
    "7f6ef9fbade1e65acaac6d2197e2f88cd771fea36fcf18810e7a2c9a189c9682",
    "37f28752d052401d3b4cc9b0a38665b20c909a51feb3aa9c4e98b384d2b1f3a9",
    "2af5978f5742ff05b4803128d8851baf6a9f7a3037705ee343182414e99cebc7",
    "be7c51cd83031733655f359950d4767b8796a1581008d4d0f63e8f423e2c9813",
    "1353a1935bd7fb7a897bf6c2a3819c04fab7de07ca5966a95585d514cba6c059",
    "4ae90ca467304209cb5ad62d03e26147c971e1448ecdedbdeb67532c15eddc3c",
    "5de4eed812085fb0a20c79e353d27ff35ee857539ab25c47a1dc1a7b869a350e",
    "9fc2d5903dd99fe76a33e5b80e1183780bbe7efd70967d942a7b6ef217281958",
    "3c1e2d54f13cf536d8d3db0f28050504a707ebcd0a8b441ff00e3398c4df68af",
    "2eed9f44213e34e3ca7e4f91f5a7a257b77c59fa3b67de88af57e9d87641ce7b",
];

pub const R625HV_CODE_FNV64: [u64; 26] = [
    0xF157_8474_67F6_7CA9,
    0x5034_C3FB_9BBA_814D,
    0xEB06_B288_F074_7491,
    0xD3E7_A574_3CD7_712E,
    0xDC3C_2906_60B0_144F,
    0xF682_A182_61A0_4698,
    0x2A3C_72BE_DA07_05BB,
    0x92E5_6A57_2515_0560,
    0x3704_7B6B_7D4D_FAA5,
    0x76E0_4286_36ED_BD49,
    0x60F6_1F4A_97EB_0ED1,
    0x99E8_0DC4_E97D_A228,
    0x5850_E179_7020_B212,
    0x27D9_3DDD_64D5_4934,
    0x4DA0_AA82_082D_D030,
    0xD023_CAA4_6FAE_5580,
    0xA774_C407_F739_1F66,
    0x95DC_F416_66F6_B4D2,
    0x721E_C57D_759F_4724,
    0x3A92_1FE1_AB17_94B7,
    0xDAC4_1EB7_EA65_F493,
    0x2F03_0BD3_51E5_93FD,
    0xEC61_3959_6CA6_5785,
    0xC2D1_D344_A45B_1142,
    0x1A54_1AEA_76ED_AA09,
    0x4092_26E1_9863_8778,
];

/// All 26 code pins are identical in 7/7 dumps.
pub const R625HV_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// Shared dump tables.
// ---------------------------------------------------------------------------

/// `off_5C6D88` -> 256-dword palette in every dump.
pub const R625HV_PALETTE_PTR: [u32; 7] = [0x00A1_133C; 7];
pub const R625HV_PALETTE_SHA256_6DUMPS: &str =
    "96c325ce8fad9ef31c17046ebdb6e3e1d5317f1e12bdf949a86e4f061dff3b5e";
pub const R625HV_PALETTE_SHA256_DIALOG: &str =
    "4017b8df56d7149b27f28caddf00949ce2930426a47d08c8833b15e411038e9f";
pub const R625HV_PALETTE_HEAD: [u32; 24] = [
    0x0000_0000,
    0x1F00_0000,
    0x3F00_0000,
    0x5F00_0000,
    0x7F00_0000,
    0x9F00_0000,
    0xBF00_0000,
    0xDF00_0000,
    0xFF00_0000,
    0xFF24_2424,
    0xFF48_4848,
    0xFF6D_6D6D,
    0xFF91_9191,
    0xFFB6_B6B6,
    0xFFDA_DADA,
    0xFFFF_FFFF,
    0xFFFC_FCFC,
    0xFFDC_DCDC,
    0xFFCC_CCCC,
    0xFFC0_C0C0,
    0xFFB0_B0B0,
    0xFFA4_A4A4,
    0xFF98_9898,
    0xFF88_8888,
];

/// IAT slots used as EnterCriticalSection / LeaveCriticalSection in 56E250
/// and 56E480 (first five dumps vs dialog/pause).
pub const R625HV_58F4F0_DUMP: [u32; 7] = [
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x77B8_00C0,
    0x77B8_00C0,
];
pub const R625HV_58F5D0_DUMP: [u32; 7] = [
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x77B7_E8C0,
    0x77B7_E8C0,
];

/// Video-mode table globals: 0x727524=20 rows, rows at 0x727528, stride 69
/// dwords / 276 B; the selected row is 17. 0x487A50 copies row[1] to
/// 0x7C3D24 and row[3] to 0x7C3D28, while 0x487880 copies the row for
/// 0x487500/0x487550 (v5 = row[4] = 0x10 offset).
pub const R625HV_VIDEO_INDEX_DUMP: [u32; 7] = [17; 7];
pub const R625HV_VIDEO_WIDTH_DUMP: [u32; 7] = [0x0F00; 7];
pub const R625HV_VIDEO_BPP_DUMP: [u32; 7] = [0x20; 7];
pub const R625HV_VIDEO_COUNT_DUMP: [u32; 7] = [20; 7];
pub const R625HV_VIDEO_ROW17_HEAD: [u32; 5] = [0x12, 0x0F00, 0x0870, 0x20, 0x1];
pub const R625HV_VIDEO_ROW17_SHA256: &str =
    "bb807def7ed096eb9357b91fe1ed62968db0bfa2b2f6dc9ec8ed8768bebb36a9";
pub const R625HV_VIDEO_T1_ROW17_SHA256: &str =
    "aac129c066d52f279c58e945516c6a2992f4de2e24629c81f19330387a65609a";
pub const R625HV_VIDEO_T2_ROW17_SHA256: &str =
    "4777b9d258fa9ca641bbd794ec943b4d40c3c45c4e744d83b815d056fdca0f97";
pub const R625HV_VIDEO_ROW_STRIDE_DWORDS: usize = 69;
pub const R625HV_VIDEO_ROW_STRIDE_BYTES: usize = 276;

// ---------------------------------------------------------------------------
// sub_53C8A0: 0x85356C = a1[1]; notify sub_517360(31, &0x85356C, 0, 0x53C590)
// when sub_517470(2) != 0; return 1.
// ---------------------------------------------------------------------------
pub const R625HV_53C8A0_85356C: [u32; 7] = [0; 7];
pub const R625HV_53C8A0_853540_20DW: [u32; 7] = [0; 7];
pub const R625HV_53C8A0_SELECTOR: u32 = 2;
pub const R625HV_53C8A0_MESSAGE: u32 = 31;
pub const R625HV_53C8A0_CALLBACK: u32 = 0x0053_C590;
pub const R625HV_53C8A0_SLOT_53A9C4: u32 = 0x0053_C8A0;

// ---------------------------------------------------------------------------
// sub_56BDD0: expand count triples (b,g,r) into little-endian 0xFF000000 |
// (b<<16) | (g<<8) | r dwords; return the advanced source pointer.
// ---------------------------------------------------------------------------
pub const R625HV_56BDD0_SLOT_5C6E0C: u32 = 0x0056_BDD0;
pub const R625HV_56BDD0_SLOT_5C6E0C_REFS: u32 = 14;

// ---------------------------------------------------------------------------
// sub_5804C0: COM-style helper around 0x9ED650 / 0x9EDAC0 and IID 0x5C9690.
// ---------------------------------------------------------------------------
pub const R625HV_5804C0_9ED650: [u32; 7] = [0; 7];
pub const R625HV_5804C0_9EDAC0: [u32; 7] = [0; 7];
pub const R625HV_5804C0_IID: [u8; 16] = [
    0xE0, 0xF3, 0xA6, 0xB3, 0x43, 0x2B, 0xCF, 0x11, 0xA2, 0xDE, 0x00, 0xAA, 0x00, 0xB9, 0x33, 0x56,
];
pub const R625HV_5804C0_IID_SHA256: &str =
    "eed8d6675a93dbd48b7f456da84b927303c118613a957f9ccd38aa2e2c4c5c1b";
pub const R625HV_5804C0_SLOT_5C8E68: u32 = 0x0058_04C0;

// ---------------------------------------------------------------------------
// sub_4B3040: clear words 46/47, default word 45=3 and word 44=280.
// ---------------------------------------------------------------------------
pub const R625HV_4B3040_DEFAULT_W44: u16 = 280;
pub const R625HV_4B3040_DEFAULT_W45: u16 = 3;
pub const R625HV_4B3040_SLOT_5B5ACC: u32 = 0x004B_3040;

// ---------------------------------------------------------------------------
// sub_53C2F0: reject index > 0x103; append a1[1] to 0x8AF55C[0x8AF558++]
// only when a1[0] != 0; return 1.
// ---------------------------------------------------------------------------
pub const R625HV_53C2F0_LIMIT: i32 = 0x103;
pub const R625HV_53C2F0_COUNT: [u32; 7] = [0; 7];
pub const R625HV_53C2F0_FIRST: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_551C90: copy 3-byte RGB triples whose (src[0] | src[1]<<8 | src[2]<<16)
// is non-zero; the destination advances for skipped triples too (bytes left
// untouched). Return AL = last processed triple's blue-or-zero value.
// ---------------------------------------------------------------------------
pub const R625HV_551C90_SLOT_5C4440: u32 = 0x0055_1C90;

// ---------------------------------------------------------------------------
// sub_56BA10: palette lookup through 0x5C6D88: each byte index selects the
// 4-byte palette entry and emits its first three bytes.
// ---------------------------------------------------------------------------
pub const R625HV_56BA10_SLOT_5C6DBC: u32 = 0x0056_BA10;

// ---------------------------------------------------------------------------
// sub_56E250: EnterCS(a1+24); if a1+8 != 0 call a1+16(a1+8, a1+20) while the
// CS is held, otherwise -1; LeaveCS(a1+24); return the handler result.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// sub_5771D0: decrement a1+8 floor at 0; if still >0 return 1; else if a2[1]
// <=0 return 1; decrement a2[1]; call 0x576D20(a1, a2[0]); if it returns 0
// set a2[1]=0; return 1.
// ---------------------------------------------------------------------------
pub const R625HV_5771D0_HELPER: u32 = 0x0057_6D20;

// ---------------------------------------------------------------------------
// sub_476EA0: unsigned compare of bytes at +2: -1 / 0 / 1.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// sub_4A1EE0: sub_4A1BB0(*(u32*)(a1+0x0A)>>16, *(u32*)(a1+0x0C)>>16,
// *(u32*)(a1+0x66)>>16); return 0.
// ---------------------------------------------------------------------------
pub const R625HV_4A1EE0_HELPER: u32 = 0x004A_1BB0;

// ---------------------------------------------------------------------------
// sub_583E38: zero dwords 9,10,1..4; set dword 7=a3, 8=a2; *a6=0x583C84,
// *a7=0x583C80; return 260.
// ---------------------------------------------------------------------------
pub const R625HV_583E38_OUT_A: u32 = 0x0058_3C84;
pub const R625HV_583E38_OUT_B: u32 = 0x0058_3C80;
pub const R625HV_583E38_RET: u32 = 260;

// ---------------------------------------------------------------------------
// sub_585BD4: zero fields; a2+20=1, a2+28=0, a2+32=0, a2+24=a1,
// words +4..+10=0; *a5=0x585A20, *a6=0; return 144.
// ---------------------------------------------------------------------------
pub const R625HV_585BD4_OUT_A: u32 = 0x0058_5A20;
pub const R625HV_585BD4_RET: u32 = 144;

// ---------------------------------------------------------------------------
// sub_486060: sub_4860C0(); return 0.
// ---------------------------------------------------------------------------
pub const R625HV_486060_HELPER: u32 = 0x0048_60C0;

// ---------------------------------------------------------------------------
// sub_48E300: zero 0x728CD4/0x728CD8, then 0x52AD90, 0x526130, 0x5261D0,
// 0x526160(0x7C3C10, 0x7C4CE4), 0x540C10; return a1.
// ---------------------------------------------------------------------------
pub const R625HV_48E300_728CD4: [u32; 7] = [0; 7];
pub const R625HV_48E300_728CD8: [u32; 7] = [0; 7];
pub const R625HV_48E300_7C3C10: [u32; 7] = [0; 7];
pub const R625HV_48E300_7C4CE4: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_459E10: odd/even counters at 0x6813AC/B0/B4/BC; dispatch
// 0x5469D0(0x8287A4, 0x6813C0) every fourth frame; return old 0x6813BC.
// ---------------------------------------------------------------------------
pub const R625HV_459E10_AC: [u32; 7] = [1164, 1078, 1079, 1640, 1643, 0, 1241];
pub const R625HV_459E10_B0: [u32; 7] = [582, 539, 539, 820, 821, 0, 620];
pub const R625HV_459E10_B4: [u32; 7] = [291, 269, 269, 410, 410, 0, 310];
pub const R625HV_459E10_BC: [u32; 7] = [1164, 1078, 1079, 1640, 1643, 0, 1241];
pub const R625HV_459E10_C0: [u32; 7] = [0x0DB8, 0x0D1C, 0x0D1C, 0x0D1C, 0x0D1C, 0x0CF0, 0x0D40];
pub const R625HV_459E10_OBJ0: [u32; 7] = [0x0DAC, 0x0D10, 0x0D10, 0x0D10, 0x0D10, 0x0CE4, 0x0D34];
pub const R625HV_459E10_OBJ: u32 = 0x0082_87A4;
pub const R625HV_459E10_C0_GLOBAL: u32 = 0x0068_13C0;
pub const R625HV_459E10_DISPATCH: u32 = 0x0054_69D0;

// ---------------------------------------------------------------------------
// sub_4A1510: 0x484600() returns 0x726D18; 0x451930(0x726D18) -> v2;
// 0x480100(0, v2), 0x480100(1, v2==0), return 0x480100(2, v2).
// 0x480100 writes table 0x726C28[idx] = (v==0 ? 1 : 0).
// ---------------------------------------------------------------------------
pub const R625HV_4A1510_726D18_DUMP: [u32; 7] = [0; 7];
pub const R625HV_4A1510_726C28_DUMP: [u32; 7] = [0; 7];
pub const R625HV_4A1510_OBJECT: u32 = 0x0072_6D18;

// ---------------------------------------------------------------------------
// sub_4B2600: word 20=word 6, word 19=word 7, word 21=320, word 22=192;
// return 0.
// ---------------------------------------------------------------------------
pub const R625HV_4B2600_W21: u16 = 320;
pub const R625HV_4B2600_W22: u16 = 192;
pub const R625HV_4B2600_SLOT_5B6258: u32 = 0x004B_2600;

// ---------------------------------------------------------------------------
// sub_54C140: split a2 on ',' (temporarily writing NUL), call 0x54C120(a1,
// token) for each token, store results at *a3++, restore the comma, and stop
// after the NUL-terminated token. Return the last 0x54C120 result.
// ---------------------------------------------------------------------------
pub const R625HV_54C140_HELPER: u32 = 0x0054_C120;
pub const R625HV_54C140_COMMA: u8 = b',';

// ---------------------------------------------------------------------------
// sub_56E480: EnterCS(a1+24); v=0x56DDB0(a2,a3); if v==0 or
// 0x56DDD0(a1,v)!=0 return v, else return 0; LeaveCS(a1+24).
// ---------------------------------------------------------------------------
pub const R625HV_56E480_HELPER_A: u32 = 0x0056_DDB0;
pub const R625HV_56E480_HELPER_B: u32 = 0x0056_DDD0;

// ---------------------------------------------------------------------------
// sub_58A084/0D3/3DE: lazy TAPI32.DLL import dispatch. If slot==0 call
// 0x589CF8(name,&slot); failure stores -1 and returns 0x80000049; slot==-1
// returns 0x80000049; otherwise return slot(a1,a2,a3,a4).
// ---------------------------------------------------------------------------
pub const R625HV_58A_HELPER: u32 = 0x0058_9CF8;
pub const R625HV_58A_ERR: u32 = 0x8000_0049;
pub const R625HV_58A_DLL: &str = "TAPI32.DLL";

pub const R625HV_58A084_SLOT_ADDR: u32 = 0x005C_AB78;
pub const R625HV_58A084_SLOT_DUMP: [u32; 7] = [0; 7];
pub const R625HV_58A084_NAME_ADDR: u32 = 0x005C_980C;
pub const R625HV_58A084_NAME: &str = "lineCompleteCall";

pub const R625HV_58A0D3_SLOT_ADDR: u32 = 0x005C_AB7C;
pub const R625HV_58A0D3_SLOT_DUMP: [u32; 7] = [0; 7];
pub const R625HV_58A0D3_NAME_ADDR: u32 = 0x005C_9820;
pub const R625HV_58A0D3_NAME: &str = "lineCompleteTransfer";

pub const R625HV_58A3DE_SLOT_ADDR: u32 = 0x005C_ABA4;
pub const R625HV_58A3DE_SLOT_DUMP: [u32; 7] = [0; 7];
pub const R625HV_58A3DE_NAME_ADDR: u32 = 0x005C_98F4;
pub const R625HV_58A3DE_NAME: &str = "lineDevSpecificFeature";

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R625HV_CODE_SHA256[i].len(), 64);
        assert_ne!(R625HV_CODE_FNV64[i], 0);
        assert!(R625HV_EAS[i] >= 0x0040_0000);
        assert!(R625HV_CODE_SAME[i]);
    }

    #[test]
    fn r625hv_53c8a0_store_85356c_and_register() {
        assert_pin(0);
        assert_eq!(R625HV_EAS[0], 0x0053_C8A0);
        assert_eq!(R625HV_SIZES[0], 74);
        assert_eq!(R625HV_53C8A0_85356C, [0u32; 7]);

        struct S {
            g85356c: u32,
            log: Vec<(u32, u32, u32)>,
        }
        fn model(s: &mut S, a1_word4: u32, query_nonzero: bool) -> i32 {
            s.g85356c = a1_word4;
            if query_nonzero {
                s.log.push((31, s.g85356c, 0x0053_C590));
            }
            1
        }
        let mut s = S {
            g85356c: R625HV_53C8A0_85356C[0],
            log: Vec::new(),
        };
        assert_eq!(model(&mut s, 0x1111_2222, true), 1);
        assert_eq!(s.g85356c, 0x1111_2222);
        assert_eq!(s.log, vec![(31, 0x1111_2222, 0x0053_C590)]);
        assert_eq!(R625HV_53C8A0_SELECTOR, 2);
        assert_eq!(R625HV_53C8A0_MESSAGE, 31);
        let mut s = S {
            g85356c: 0,
            log: Vec::new(),
        };
        assert_eq!(model(&mut s, 0xCAFE_BABE, false), 1);
        assert_eq!(s.g85356c, 0xCAFE_BABE);
        assert!(s.log.is_empty());
    }

    #[test]
    fn r625hv_56bdd0_bgr24_to_bgrx32() {
        assert_pin(1);
        assert_eq!(R625HV_EAS[1], 0x0056_BDD0);
        assert_eq!(R625HV_SIZES[1], 74);
        assert_eq!(R625HV_56BDD0_SLOT_5C6E0C, 0x0056_BDD0);
        assert_eq!(R625HV_56BDD0_SLOT_5C6E0C_REFS, 14);

        fn model(src: &[u8], count: usize) -> (Vec<u32>, usize) {
            let mut out = Vec::with_capacity(count);
            let mut i = 0usize;
            for _ in 0..count {
                let r = src[i] as u32;
                let g = src[i + 1] as u32;
                let b = src[i + 2] as u32;
                out.push(0xFF00_0000 | (b << 16) | (g << 8) | r);
                i += 3;
            }
            (out, i)
        }
        let triples: Vec<u8> = R625HV_PALETTE_HEAD
            .iter()
            .flat_map(|e| [*e as u8, (*e >> 8) as u8, (*e >> 16) as u8])
            .collect();
        let (out, used) = model(&triples, 24);
        let want: Vec<u32> = R625HV_PALETTE_HEAD
            .iter()
            .map(|e| 0xFF00_0000 | (e & 0x00FF_FFFF))
            .collect();
        assert_eq!(out, want);
        assert_eq!(used, 72);
        assert_eq!(out[0], 0xFF00_0000);
        assert_eq!(out[9], 0xFF24_2424);
        assert_eq!(out[15], 0xFFFF_FFFF);
        assert_eq!(model(&triples, 0), (Vec::<u32>::new(), 0));
        let (two, used2) = model(&triples, 2);
        assert_eq!(two.len(), 2);
        assert_eq!(used2, 6);
        assert_eq!(two[1], 0xFF00_0000);
        // explicit B,G,R ordering
        assert_eq!(model(&[1, 2, 3], 1).0[0], 0xFF03_0201);
    }

    #[test]
    fn r625hv_5804c0_com_register_unregister() {
        assert_pin(2);
        assert_eq!(R625HV_EAS[2], 0x0058_04C0);
        assert_eq!(R625HV_SIZES[2], 74);
        assert_eq!(R625HV_5804C0_9ED650, [0u32; 7]);
        assert_eq!(R625HV_5804C0_9EDAC0, [0u32; 7]);
        assert_eq!(R625HV_5804C0_IID_SHA256.len(), 64);
        assert_eq!(R625HV_5804C0_IID[0], 0xE0);
        assert_eq!(R625HV_5804C0_IID[15], 0x56);
        assert_eq!(R625HV_5804C0_SLOT_5C8E68, 0x0058_04C0);

        fn model(
            g_obj: &mut u32,
            g_count: &mut u32,
            a1: Option<u32>,
            create_ret: u32,
            created: u32,
            release_ret: u32,
            log: &mut Vec<String>,
        ) -> u32 {
            if let Some(p) = a1 {
                log.push(format!("query:{p:#x}:0x5c9690"));
                let r = create_ret;
                if r == 0 {
                    *g_obj = created;
                    *g_count += 1;
                }
                r
            } else {
                let p = *g_obj;
                log.push(format!("release:{p:#x}"));
                let r = release_ret;
                *g_obj = 0;
                *g_count += 1;
                r
            }
        }
        let mut obj = 0u32;
        let mut cnt = 0u32;
        let mut log = Vec::new();
        assert_eq!(
            model(
                &mut obj,
                &mut cnt,
                Some(0x1000),
                0,
                0x005E_0040,
                0,
                &mut log
            ),
            0
        );
        assert_eq!(cnt, 1);
        assert_eq!(obj, 0x005E_0040);
        assert_eq!(log, vec!["query:0x1000:0x5c9690"]);

        let mut obj = 0u32;
        let mut cnt = 0u32;
        let mut log = Vec::new();
        assert_eq!(
            model(
                &mut obj,
                &mut cnt,
                Some(0x1000),
                0x8000_4005,
                0x005E_0040,
                0,
                &mut log
            ),
            0x8000_4005
        );
        assert_eq!(cnt, 0);
        assert_eq!(obj, 0);

        let mut obj = 0x005E_0040u32;
        let mut cnt = 5u32;
        let mut log = Vec::new();
        assert_eq!(
            model(&mut obj, &mut cnt, None, 0, 0, 0x8000_4015, &mut log),
            0x8000_4015
        );
        assert_eq!(obj, 0);
        assert_eq!(cnt, 6);
        assert_eq!(log, vec!["release:0x5e0040"]);
    }

    #[test]
    fn r625hv_4b3040_word_defaults_58_5a_5c_5e() {
        assert_pin(3);
        assert_eq!(R625HV_EAS[3], 0x004B_3040);
        assert_eq!(R625HV_SIZES[3], 75);
        assert_eq!(R625HV_4B3040_DEFAULT_W44, 280);
        assert_eq!(R625HV_4B3040_DEFAULT_W45, 3);
        assert_eq!(R625HV_4B3040_SLOT_5B5ACC, 0x004B_3040);

        fn model(w: &mut [u16; 48]) {
            w[46] = 0;
            w[47] = 0;
            if w[45] == 0 {
                w[45] = 3;
            }
            if w[44] == 0 {
                w[44] = 280;
            }
        }
        let cases = [
            (0u16, 0u16, 280u16, 3u16),
            (7, 0, 7, 3),
            (0, 9, 280, 9),
            (7, 9, 7, 9),
        ];
        for (w44, w45, want44, want45) in cases {
            let mut w = [0xAAAAu16; 48];
            w[44] = w44;
            w[45] = w45;
            w[46] = 0x1234;
            w[47] = 0x5678;
            model(&mut w);
            assert_eq!(w[44], want44, "w44 from {w44}");
            assert_eq!(w[45], want45, "w45 from {w45}");
            assert_eq!(w[46], 0);
            assert_eq!(w[47], 0);
            for (i, &v) in w.iter().enumerate() {
                if !(44..=47).contains(&i) {
                    assert_eq!(v, 0xAAAA, "word {i}");
                }
            }
        }
    }

    #[test]
    fn r625hv_53c2f0_append_under_limit_103() {
        assert_pin(4);
        assert_eq!(R625HV_EAS[4], 0x0053_C2F0);
        assert_eq!(R625HV_SIZES[4], 75);
        assert_eq!(R625HV_53C2F0_COUNT, [0u32; 7]);
        assert_eq!(R625HV_53C2F0_LIMIT, 0x103);

        struct T {
            count: u32,
            values: Vec<u32>,
        }
        fn model(t: &mut T, a1_active: bool, a1_value: u32, a2: i32) -> i32 {
            if a2 > R625HV_53C2F0_LIMIT {
                return 0;
            }
            if a1_active {
                let idx = t.count as usize;
                if idx >= t.values.len() {
                    t.values.push(a1_value);
                } else {
                    t.values[idx] = a1_value;
                }
                t.count += 1;
            }
            1
        }
        let cases = [
            (0x103, true, 0x11, 1, 1u32),
            (0x104, true, 0x22, 0, 1),
            (260, true, 0x33, 0, 1),
            (-1, true, 0x44, 1, 2),
            (0, false, 0x55, 1, 2),
            (0, true, 0x66, 1, 3),
        ];
        let mut t = T {
            count: R625HV_53C2F0_COUNT[0],
            values: vec![R625HV_53C2F0_FIRST[0]; 16],
        };
        for (a2, active, value, ret, want_count) in cases {
            assert_eq!(model(&mut t, active, value, a2), ret, "a2={a2}");
            assert_eq!(t.count, want_count, "a2={a2}");
        }
        assert_eq!(&t.values[..3], &[0x11, 0x44, 0x66]);
        let mut empty = T {
            count: 0,
            values: vec![0xDEAD_BEEF; 4],
        };
        assert_eq!(model(&mut empty, false, 99, 0), 1);
        assert_eq!(empty.count, 0);
        assert!(empty.values.iter().all(|&v| v == 0xDEAD_BEEF));
    }

    #[test]
    fn r625hv_551c90_copy_nontransparent_rgb24() {
        assert_pin(5);
        assert_eq!(R625HV_EAS[5], 0x0055_1C90);
        assert_eq!(R625HV_SIZES[5], 75);
        assert_eq!(R625HV_551C90_SLOT_5C4440, 0x0055_1C90);

        fn model(src_pixels: &[[u8; 3]], dst: &mut Vec<u8>) -> u8 {
            let mut last = 0u8;
            for (i, p) in src_pixels.iter().enumerate() {
                let v = (p[0] as u32) | ((p[1] as u32) << 8) | ((p[2] as u32) << 16);
                if v == 0 {
                    last = 0;
                } else {
                    dst[i * 3] = p[0];
                    dst[i * 3 + 1] = p[1];
                    dst[i * 3 + 2] = p[2];
                    last = p[2];
                }
            }
            last
        }
        let src = [[0, 0, 0], [1, 2, 3], [0, 0, 0], [4, 5, 6]];
        let mut dst = vec![0xAAu8; 12];
        assert_eq!(model(&src, &mut dst), 6);
        assert_eq!(
            dst,
            vec![0xAA, 0xAA, 0xAA, 1, 2, 3, 0xAA, 0xAA, 0xAA, 4, 5, 6]
        );

        let src = [[1, 2, 3], [0, 0, 0]];
        let mut dst = vec![0x55u8; 6];
        assert_eq!(model(&src, &mut dst), 0);
        assert_eq!(dst, vec![1, 2, 3, 0x55, 0x55, 0x55]);

        let src: [[u8; 3]; 0] = [];
        let mut dst = vec![0x77u8; 0];
        assert_eq!(model(&src, &mut dst), 0);
        let cases: [([u8; 3], bool); 5] = [
            ([0, 0, 0], false),
            ([0, 0, 1], true),
            ([0, 1, 0], true),
            ([1, 0, 0], true),
            ([255, 255, 255], true),
        ];
        for (p, opaque) in cases {
            let mut d = vec![0xEEu8; 3];
            model(&[p], &mut d);
            assert_eq!(d != vec![0xEEu8; 3], opaque, "triple {p:?}");
        }
    }

    #[test]
    fn r625hv_56ba10_palette_lookup_24bit() {
        assert_pin(6);
        assert_eq!(R625HV_EAS[6], 0x0056_BA10);
        assert_eq!(R625HV_SIZES[6], 75);
        assert_eq!(R625HV_56BA10_SLOT_5C6DBC, 0x0056_BA10);
        assert_eq!(R625HV_PALETTE_PTR, [0x00A1_133C; 7]);
        assert_eq!(R625HV_PALETTE_SHA256_6DUMPS.len(), 64);
        assert_eq!(R625HV_PALETTE_SHA256_DIALOG.len(), 64);
        assert_eq!(R625HV_PALETTE_HEAD[0], 0);
        assert_eq!(R625HV_PALETTE_HEAD[9], 0xFF24_2424);
        assert_eq!(R625HV_PALETTE_HEAD[15], 0xFFFF_FFFF);
        assert_eq!(R625HV_PALETTE_HEAD[23], 0xFF88_8888);

        fn lookup(indices: &[u8]) -> Vec<u8> {
            let mut out = Vec::new();
            for &i in indices {
                let e = R625HV_PALETTE_HEAD[i as usize];
                out.push(e as u8);
                out.push((e >> 8) as u8);
                out.push((e >> 16) as u8);
            }
            out
        }
        let idx: Vec<u8> = (0u8..24).collect();
        let out = lookup(&idx);
        assert_eq!(out.len(), 72);
        assert_eq!(&out[0..3], &[0x00, 0x00, 0x00]);
        assert_eq!(&out[1 * 3..1 * 3 + 3], &[0x00, 0x00, 0x00]);
        assert_eq!(&out[8 * 3..8 * 3 + 3], &[0x00, 0x00, 0x00]);
        assert_eq!(&out[9 * 3..9 * 3 + 3], &[0x24, 0x24, 0x24]);
        assert_eq!(&out[15 * 3..15 * 3 + 3], &[0xFF, 0xFF, 0xFF]);
        assert_eq!(&out[16 * 3..16 * 3 + 3], &[0xFC, 0xFC, 0xFC]);
        assert_eq!(&out[23 * 3..23 * 3 + 3], &[0x88, 0x88, 0x88]);
        assert_eq!(lookup(&[]), Vec::<u8>::new());
        let cases = [
            (1u8, [0u8, 0, 0]),
            (9, [0x24, 0x24, 0x24]),
            (17, [0xDC, 0xDC, 0xDC]),
        ];
        for (i, want) in cases {
            assert_eq!(&lookup(&[i])[..], &want, "palette {i}");
        }
    }

    #[test]
    fn r625hv_56e250_critical_section_invoke() {
        assert_pin(7);
        assert_eq!(R625HV_EAS[7], 0x0056_E250);
        assert_eq!(R625HV_SIZES[7], 75);
        assert_eq!(R625HV_58F4F0_DUMP.len(), 7);
        assert_eq!(R625HV_58F5D0_DUMP.len(), 7);
        assert_eq!(R625HV_58F4F0_DUMP[0], 0x778E_00C0);
        assert_eq!(R625HV_58F4F0_DUMP[5], 0x77B8_00C0);
        assert_eq!(R625HV_58F5D0_DUMP[2], 0x778D_E8C0);

        fn model(
            cs: u32,
            arg8: u32,
            arg14: u32,
            handler: &dyn Fn(u32, u32) -> i32,
            log: &mut Vec<String>,
        ) -> i32 {
            log.push(format!("enter:{cs:#x}"));
            let r = if arg8 != 0 {
                log.push(format!("call:{arg8:#x}:{arg14:#x}"));
                handler(arg8, arg14)
            } else {
                -1
            };
            log.push(format!("leave:{cs:#x}"));
            r
        }
        let mut log = Vec::new();
        let r = model(0x1111, 0x2222, 0x3333, &|a, b| (a + b) as i32, &mut log);
        assert_eq!(r, 0x5555);
        assert_eq!(
            log,
            vec!["enter:0x1111", "call:0x2222:0x3333", "leave:0x1111"]
        );
        let mut log = Vec::new();
        let called = std::cell::Cell::new(0u32);
        let r = model(
            0x4444,
            0,
            0x3333,
            &|_, _| {
                called.set(called.get() + 1);
                99
            },
            &mut log,
        );
        assert_eq!(r, -1);
        assert_eq!(called.get(), 0);
        assert_eq!(log, vec!["enter:0x4444", "leave:0x4444"]);
    }

    #[test]
    fn r625hv_5771d0_lazy_refill_counter() {
        assert_pin(8);
        assert_eq!(R625HV_EAS[8], 0x0057_71D0);
        assert_eq!(R625HV_SIZES[8], 75);
        assert_eq!(R625HV_5771D0_HELPER, 0x0057_6D20);

        struct A {
            f8: i32,
        }
        struct B {
            ptr: u32,
            count: i32,
        }
        fn model(a: &mut A, b: &mut B, helper_ret: i32, log: &mut Vec<String>) -> i32 {
            if a.f8 > 0 {
                a.f8 -= 1;
            }
            if a.f8 > 0 {
                return 1;
            }
            if b.count <= 0 {
                return 1;
            }
            let v6 = b.ptr;
            b.count -= 1;
            log.push(format!("576d20:{v6:#x}"));
            if helper_ret == 0 {
                b.count = 0;
            }
            1
        }
        let mut a = A { f8: 2 };
        let mut b = B {
            ptr: 0xABCD,
            count: 3,
        };
        let mut log = Vec::new();
        assert_eq!(model(&mut a, &mut b, 0, &mut log), 1);
        assert_eq!((a.f8, b.count), (1, 3));
        assert!(log.is_empty());
        assert_eq!(model(&mut a, &mut b, 0, &mut log), 1);
        assert_eq!((a.f8, b.count), (0, 0));
        assert_eq!(log, vec!["576d20:0xabcd"]);

        let mut a = A { f8: 0 };
        let mut b = B { ptr: 7, count: 2 };
        let mut log = Vec::new();
        assert_eq!(model(&mut a, &mut b, 5, &mut log), 1);
        assert_eq!(b.count, 1, "helper != 0 keeps decremented count");
        assert_eq!(log, vec!["576d20:0x7"]);

        let mut a = A { f8: 0 };
        let mut b = B { ptr: 7, count: 0 };
        let mut log = Vec::new();
        assert_eq!(model(&mut a, &mut b, 0, &mut log), 1);
        assert_eq!(b.count, 0);
        assert!(log.is_empty());
    }

    #[test]
    fn r625hv_476ea0_byte_compare_offset2() {
        assert_pin(9);
        assert_eq!(R625HV_EAS[9], 0x0047_6EA0);
        assert_eq!(R625HV_SIZES[9], 76);

        fn model(a: &[u8; 3], b: &[u8; 3]) -> i32 {
            if a[2] < b[2] {
                -1
            } else if a[2] == b[2] {
                0
            } else {
                1
            }
        }
        let cases = [
            ([0xAA, 0xBB, 0], [0xCC, 0xDD, 0], 0),
            ([0, 0, 0], [0, 0, 1], -1),
            ([0, 0, 1], [0, 0, 0], 1),
            ([0, 0, 255], [0, 0, 254], 1),
            ([0, 0, 127], [0, 0, 128], -1),
            ([1, 2, 128], [3, 4, 128], 0),
        ];
        for (a, b, want) in cases {
            assert_eq!(model(&a, &b), want, "{a:?} vs {b:?}");
        }
        // bytes at offset 0/1 must not matter
        assert_eq!(model(&[0xFF, 0xFF, 7], &[0, 0, 7]), 0);
        assert_eq!(model(&[0, 0, 7], &[0xFF, 0xFF, 7]), 0);
    }

    #[test]
    fn r625hv_4a1ee0_shift16_call_4a1bb0() {
        assert_pin(10);
        assert_eq!(R625HV_EAS[10], 0x004A_1EE0);
        assert_eq!(R625HV_SIZES[10], 76);
        assert_eq!(R625HV_4A1EE0_HELPER, 0x004A_1BB0);

        fn read_i32(mem: &[u8], off: usize) -> i32 {
            i32::from_le_bytes(mem[off..off + 4].try_into().unwrap())
        }
        fn model(mem: &[u8], log: &mut Vec<(i32, i32, i32)>) -> i32 {
            let a = read_i32(mem, 0x0A) >> 16;
            let b = read_i32(mem, 0x0C) >> 16;
            let c = read_i32(mem, 0x66) >> 16;
            log.push((a, b, c));
            0
        }
        let mut mem = [0u8; 0x80];
        mem[0x0A..0x0E].copy_from_slice(&[0x00, 0x00, 0x34, 0x12]);
        mem[0x0C..0x10].copy_from_slice(&[0x34, 0x12, 0x78, 0x56]);
        mem[0x66..0x6A].copy_from_slice(&[0x00, 0x00, 0x00, 0x80]);
        let mut log = Vec::new();
        assert_eq!(model(&mem, &mut log), 0);
        assert_eq!(log, vec![(0x1234, 0x5678, -32768)]);

        let mut mem = [0u8; 0x80];
        mem[0x0A..0x0E].copy_from_slice(&0x0005_0003u32.to_le_bytes());
        mem[0x0C..0x10].copy_from_slice(&0x0007_0002u32.to_le_bytes());
        mem[0x66..0x6A].copy_from_slice(&0x0009_0004u32.to_le_bytes());
        let mut log = Vec::new();
        assert_eq!(model(&mem, &mut log), 0);
        // +0x0A read = (bytes[0x0A..0x0E]) after the second write
        let mem10 = i32::from_le_bytes(mem[0x0A..0x0E].try_into().unwrap()) >> 16;
        assert_eq!(log, vec![(mem10, 0x0007, 0x0009)]);
    }

    #[test]
    fn r625hv_583e38_init_object_fields() {
        assert_pin(11);
        assert_eq!(R625HV_EAS[11], 0x0058_3E38);
        assert_eq!(R625HV_SIZES[11], 76);
        assert_eq!(R625HV_583E38_OUT_A, 0x0058_3C84);
        assert_eq!(R625HV_583E38_OUT_B, 0x0058_3C80);
        assert_eq!(R625HV_583E38_RET, 260);

        struct R {
            obj: [u32; 12],
            out_a: u32,
            out_b: u32,
        }
        fn model(r: &mut R, a2: u32, a3: u32) -> u32 {
            let a1 = &mut r.obj;
            a1[9] = 0;
            a1[10] = 0;
            a1[1] = 0;
            a1[2] = 0;
            a1[3] = 0;
            a1[4] = 0;
            a1[7] = a3;
            a1[8] = a2;
            r.out_a = 0x0058_3C84;
            r.out_b = 0x0058_3C80;
            260
        }
        let mut r = R {
            obj: [0xAAAA_AAAA; 12],
            out_a: 0,
            out_b: 0,
        };
        assert_eq!(model(&mut r, 0x1111_2222, 0x3333_4444), 260);
        assert_eq!(&r.obj[1..5], &[0, 0, 0, 0]);
        assert_eq!(r.obj[7], 0x3333_4444);
        assert_eq!(r.obj[8], 0x1111_2222);
        assert_eq!(r.obj[9], 0);
        assert_eq!(r.obj[10], 0);
        assert_eq!(r.obj[0], 0xAAAA_AAAA);
        assert_eq!(r.obj[5], 0xAAAA_AAAA);
        assert_eq!(r.obj[6], 0xAAAA_AAAA);
        assert_eq!(r.obj[11], 0xAAAA_AAAA);
        assert_eq!(r.out_a, 0x0058_3C84);
        assert_eq!(r.out_b, 0x0058_3C80);
    }

    #[test]
    fn r625hv_585bd4_init_object_fields() {
        assert_pin(12);
        assert_eq!(R625HV_EAS[12], 0x0058_5BD4);
        assert_eq!(R625HV_SIZES[12], 76);
        assert_eq!(R625HV_585BD4_OUT_A, 0x0058_5A20);
        assert_eq!(R625HV_585BD4_RET, 144);

        struct R {
            obj: [u32; 12],
            out_a: u32,
            out_b: u32,
        }
        fn model(r: &mut R, a1: u32) -> u32 {
            let d = &mut r.obj;
            d[5] = 1;
            d[7] = 0;
            d[8] = 0;
            // words at +4/+6 and +8/+10 are the two dwords below.
            d[1] = 0;
            d[2] = 0;
            d[6] = a1;
            r.out_a = 0x0058_5A20;
            r.out_b = 0;
            144
        }
        let mut r = R {
            obj: [0xAAAA_AAAA; 12],
            out_a: 0,
            out_b: 0xDEAD,
        };
        assert_eq!(model(&mut r, 0x1234_5678), 144);
        assert_eq!(r.obj[1], 0);
        assert_eq!(r.obj[2], 0);
        assert_eq!(r.obj[3], 0xAAAA_AAAA);
        assert_eq!(r.obj[4], 0xAAAA_AAAA);
        assert_eq!(r.obj[5], 1);
        assert_eq!(r.obj[6], 0x1234_5678);
        assert_eq!(r.obj[7], 0);
        assert_eq!(r.obj[8], 0);
        assert_eq!(r.obj[0], 0xAAAA_AAAA);
        assert_eq!(r.obj[9], 0xAAAA_AAAA);
        assert_eq!(r.out_a, 0x0058_5A20);
        assert_eq!(r.out_b, 0);
    }

    #[test]
    fn r625hv_486060_call_4860c0() {
        assert_pin(13);
        assert_eq!(R625HV_EAS[13], 0x0048_6060);
        assert_eq!(R625HV_SIZES[13], 77);
        assert_eq!(R625HV_486060_HELPER, 0x0048_60C0);
        let mut log = Vec::new();
        fn model(log: &mut Vec<u32>) -> i32 {
            log.push(0x0048_60C0);
            0
        }
        assert_eq!(model(&mut log), 0);
        assert_eq!(log, vec![0x0048_60C0]);
    }

    #[test]
    fn r625hv_487500_clear_bit0_if_mode_flag_zero() {
        assert_pin(14);
        assert_eq!(R625HV_EAS[14], 0x0048_7500);
        assert_eq!(R625HV_SIZES[14], 77);
        assert_eq!(R625HV_VIDEO_INDEX_DUMP, [17u32; 7]);
        assert_eq!(R625HV_VIDEO_ROW17_HEAD[4], 1);
        assert_eq!(R625HV_VIDEO_ROW17_HEAD[1], 0x0F00);
        assert_eq!(R625HV_VIDEO_ROW17_HEAD[3], 0x20);
        assert_eq!(R625HV_VIDEO_ROW17_SHA256.len(), 64);

        fn model(flags: u8, v5: u32) -> u8 {
            let mut f = flags & 0xFE;
            if v5 == 0 {
                f |= 1;
            }
            f
        }
        let cases = [
            (0x00u8, 1u32, 0x00u8),
            (0x01, 1, 0x00),
            (0x80, 1, 0x80),
            (0xFF, 1, 0xFE),
            (0x00, 0, 0x01),
            (0x01, 0, 0x01),
            (0x80, 0, 0x81),
            (0xFF, 0, 0xFF),
        ];
        for (flags, v5, want) in cases {
            assert_eq!(model(flags, v5), want, "flags={flags:#x} v5={v5}");
        }
        assert_eq!(model(0x01, R625HV_VIDEO_ROW17_HEAD[4]), 0x00);
        assert_eq!(model(0x00, R625HV_VIDEO_ROW17_HEAD[4]), 0x00);
        assert_eq!(
            R625HV_VIDEO_ROW_STRIDE_DWORDS * 4,
            R625HV_VIDEO_ROW_STRIDE_BYTES
        );
    }

    #[test]
    fn r625hv_487550_mask_7e_set_81_if_mode_flag_zero() {
        assert_pin(15);
        assert_eq!(R625HV_EAS[15], 0x0048_7550);
        assert_eq!(R625HV_SIZES[15], 77);
        assert_eq!(R625HV_VIDEO_INDEX_DUMP, [17u32; 7]);
        assert_eq!(R625HV_VIDEO_ROW17_HEAD[4], 1);
        assert_eq!(R625HV_VIDEO_T1_ROW17_SHA256.len(), 64);
        assert_eq!(R625HV_VIDEO_T2_ROW17_SHA256.len(), 64);

        fn model(flags: u8, v5: u32) -> u8 {
            let mut f = flags & 0x7E;
            if v5 == 0 {
                f |= 0x81;
            }
            f
        }
        let cases = [
            (0x00u8, 1u32, 0x00u8),
            (0x01, 1, 0x00),
            (0x80, 1, 0x00),
            (0x81, 1, 0x00),
            (0xFF, 1, 0x7E),
            (0x00, 0, 0x81),
            (0x01, 0, 0x81),
            (0x80, 0, 0x81),
            (0x7E, 0, 0xFF),
            (0xFF, 0, 0xFF),
        ];
        for (flags, v5, want) in cases {
            assert_eq!(model(flags, v5), want, "flags={flags:#x} v5={v5}");
        }
        assert_eq!(model(0x01, R625HV_VIDEO_ROW17_HEAD[4]), 0x00);
        assert_eq!(model(0x7E, R625HV_VIDEO_ROW17_HEAD[4]), 0x7E);
        assert_eq!(model(0x80, 0), 0x81);
    }

    #[test]
    fn r625hv_487a50_select_video_mode_row() {
        assert_pin(16);
        assert_eq!(R625HV_EAS[16], 0x0048_7A50);
        assert_eq!(R625HV_SIZES[16], 77);
        assert_eq!(R625HV_VIDEO_COUNT_DUMP, [20u32; 7]);
        assert_eq!(R625HV_VIDEO_WIDTH_DUMP, [0x0F00u32; 7]);
        assert_eq!(R625HV_VIDEO_BPP_DUMP, [0x20u32; 7]);
        assert_eq!(R625HV_VIDEO_ROW17_HEAD[1], 0x0F00);
        assert_eq!(R625HV_VIDEO_ROW17_HEAD[3], 0x20);
        assert_eq!(R625HV_VIDEO_ROW17_HEAD[4], 1);
        assert_eq!(R625HV_VIDEO_T1_ROW17_SHA256.len(), 64);
        assert_eq!(R625HV_VIDEO_T2_ROW17_SHA256.len(), 64);

        fn model(idx: u32, row: &[u32; 5]) -> (u32, u32) {
            let mut eax = idx;
            eax = eax << 4;
            eax += idx;
            eax = eax << 2;
            eax += idx;
            assert_eq!(eax as usize, idx as usize * 69);
            let _ = R625HV_VIDEO_ROW_STRIDE_BYTES;
            (row[1], row[3])
        }
        let (w, bpp) = model(R625HV_VIDEO_INDEX_DUMP[0], &R625HV_VIDEO_ROW17_HEAD);
        assert_eq!(w, R625HV_VIDEO_WIDTH_DUMP[0]);
        assert_eq!(bpp, R625HV_VIDEO_BPP_DUMP[0]);
        assert_eq!((w, bpp), (3840, 32));
        let row0 = [0x1u32, 0x280, 0x1E0, 0x20, 0x1];
        assert_eq!(model(0, &row0), (0x280, 0x20));
        assert_eq!(0x280, 640);
        assert_eq!(0x1E0, 480);
        assert_eq!(R625HV_VIDEO_ROW17_HEAD[0], 0x12);
    }

    #[test]
    fn r625hv_48e300_zero_728cd4_728cd8_sequence() {
        assert_pin(17);
        assert_eq!(R625HV_EAS[17], 0x0048_E300);
        assert_eq!(R625HV_SIZES[17], 77);
        assert_eq!(R625HV_48E300_728CD4, [0u32; 7]);
        assert_eq!(R625HV_48E300_728CD8, [0u32; 7]);
        assert_eq!(R625HV_48E300_7C3C10, [0u32; 7]);
        assert_eq!(R625HV_48E300_7C4CE4, [0u32; 7]);

        fn model(g: &mut [u32; 2], a1: u32, log: &mut Vec<String>) -> u32 {
            g[0] = 0;
            g[1] = 0;
            log.push("52AD90".to_string());
            log.push("526130".to_string());
            log.push("5261D0".to_string());
            log.push(format!(
                "526160:{},{}",
                R625HV_48E300_7C3C10[0], R625HV_48E300_7C4CE4[0]
            ));
            log.push("540C10".to_string());
            a1
        }
        let mut g = [0x1111_2222u32, 0x3333_4444];
        let mut log = Vec::new();
        assert_eq!(model(&mut g, 0x1234_5678, &mut log), 0x1234_5678);
        assert_eq!(g, [0, 0]);
        assert_eq!(
            log,
            vec!["52AD90", "526130", "5261D0", "526160:0,0", "540C10"]
        );
    }

    #[test]
    fn r625hv_459e10_quarter_counter_dispatch() {
        assert_pin(18);
        assert_eq!(R625HV_EAS[18], 0x0045_9E10);
        assert_eq!(R625HV_SIZES[18], 79);
        assert_eq!(R625HV_459E10_BC, R625HV_459E10_AC);
        for i in 0..7 {
            assert_eq!(R625HV_459E10_B0[i], R625HV_459E10_AC[i] / 2, "dump {i}");
            assert_eq!(R625HV_459E10_B4[i], R625HV_459E10_AC[i] / 4, "dump {i}");
            assert_eq!(R625HV_459E10_C0[i] - R625HV_459E10_OBJ0[i], 12, "dump {i}");
        }
        assert_eq!(R625HV_459E10_OBJ, 0x0082_87A4);
        assert_eq!(R625HV_459E10_C0_GLOBAL, 0x0068_13C0);

        struct C {
            ac: u32,
            b0: u32,
            b4: u32,
            bc: u32,
        }
        fn step(c: &mut C, log: &mut Vec<(u32, u32)>) -> u32 {
            c.ac = c.ac.wrapping_add(1);
            let ret = c.bc;
            c.bc = c.bc.wrapping_add(1);
            if (c.ac & 1) == 0 {
                c.b0 = c.b0.wrapping_add(1);
                if (c.b0 & 1) == 0 {
                    c.b4 = c.b4.wrapping_add(1);
                    log.push((R625HV_459E10_OBJ, R625HV_459E10_C0[0]));
                }
            }
            ret
        }
        let mut c = C {
            ac: 0,
            b0: 0,
            b4: 0,
            bc: 0,
        };
        let mut log = Vec::new();
        let rets: Vec<u32> = (0..8).map(|_| step(&mut c, &mut log)).collect();
        assert_eq!(rets, vec![0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!((c.ac, c.b0, c.b4, c.bc), (8, 4, 2, 8));
        assert_eq!(
            log,
            vec![
                (R625HV_459E10_OBJ, R625HV_459E10_C0[0]),
                (R625HV_459E10_OBJ, R625HV_459E10_C0[0])
            ]
        );

        let mut c = C {
            ac: R625HV_459E10_AC[0],
            b0: R625HV_459E10_B0[0],
            b4: R625HV_459E10_B4[0],
            bc: R625HV_459E10_BC[0],
        };
        let mut log = Vec::new();
        let rets: Vec<u32> = (0..4).map(|_| step(&mut c, &mut log)).collect();
        assert_eq!(rets, vec![1164, 1165, 1166, 1167]);
        assert_eq!((c.ac, c.b0, c.b4, c.bc), (1168, 584, 292, 1168));
        assert_eq!(log, vec![(0x0082_87A4, 0x0DB8)]);
    }

    #[test]
    fn r625hv_4a1510_present_flags_726c28() {
        assert_pin(19);
        assert_eq!(R625HV_EAS[19], 0x004A_1510);
        assert_eq!(R625HV_SIZES[19], 79);
        assert_eq!(R625HV_4A1510_726D18_DUMP, [0u32; 7]);
        assert_eq!(R625HV_4A1510_726C28_DUMP, [0u32; 7]);
        assert_eq!(R625HV_4A1510_OBJECT, 0x0072_6D18);

        fn store(t: &mut [i32; 3], idx: usize, v: i32) -> i32 {
            let r = if v == 0 { 1 } else { 0 };
            t[idx] = r;
            r
        }
        fn model(v3: u32, v2: i32, t: &mut [i32; 3], log: &mut Vec<String>) -> i32 {
            log.push(format!("484600->{v3:#x}"));
            log.push(format!("451930({v3:#x})->{v2}"));
            store(t, 0, v2);
            store(t, 1, (v2 == 0) as i32);
            let r = store(t, 2, v2);
            log.push(format!("480100(0,{v2})"));
            log.push(format!("480100(1,{})", (v2 == 0) as i32));
            log.push(format!("480100(2,{v2})"));
            r
        }
        let cases = [0i32, 1, -1, 0x8000_4005u32 as i32];
        for v2 in cases {
            let mut t = [9i32; 3];
            let mut log = Vec::new();
            let r = model(R625HV_4A1510_OBJECT, v2, &mut t, &mut log);
            let eq = (v2 == 0) as i32;
            assert_eq!(r, eq, "v2={v2}");
            assert_eq!(t, [eq, 1 - eq, eq], "v2={v2}");
            assert_eq!(log[0], "484600->0x726d18");
            assert_eq!(log[1], format!("451930(0x726d18)->{v2}"));
        }
        let mut t = [0i32; 3];
        let mut log = Vec::new();
        assert_eq!(model(R625HV_4A1510_OBJECT, 0, &mut t, &mut log), 1);
        assert_eq!(t, [1, 0, 1]);
        assert_eq!(
            log,
            vec![
                "484600->0x726d18",
                "451930(0x726d18)->0",
                "480100(0,0)",
                "480100(1,1)",
                "480100(2,0)"
            ]
        );
    }

    #[test]
    fn r625hv_4b2600_copy_words_set_320x192() {
        assert_pin(20);
        assert_eq!(R625HV_EAS[20], 0x004B_2600);
        assert_eq!(R625HV_SIZES[20], 79);
        assert_eq!(R625HV_4B2600_W21, 320);
        assert_eq!(R625HV_4B2600_W22, 192);
        assert_eq!(R625HV_4B2600_SLOT_5B6258, 0x004B_2600);

        fn model(w: &mut [u16; 32]) -> i32 {
            w[20] = w[6];
            w[19] = w[7];
            w[21] = 320;
            w[22] = 192;
            0
        }
        for (w6, w7) in [(0x1234u16, 0x5678u16), (0, 0xFFFF), (0xFFFF, 0)] {
            let mut w = [0xAAAAu16; 32];
            w[6] = w6;
            w[7] = w7;
            assert_eq!(model(&mut w), 0);
            assert_eq!(w[20], w6);
            assert_eq!(w[19], w7);
            assert_eq!(w[21], 320);
            assert_eq!(w[22], 192);
            for (i, &v) in w.iter().enumerate() {
                if !(19..=22).contains(&i) && i != 6 && i != 7 {
                    assert_eq!(v, 0xAAAA, "word {i}");
                }
            }
            assert_eq!(w[6], w6);
            assert_eq!(w[7], w7);
        }
    }

    #[test]
    fn r625hv_54c140_csv_split_restore_commas() {
        assert_pin(21);
        assert_eq!(R625HV_EAS[21], 0x0054_C140);
        assert_eq!(R625HV_SIZES[21], 79);
        assert_eq!(R625HV_54C140_HELPER, 0x0054_C120);
        assert_eq!(R625HV_54C140_COMMA, 0x2C);

        fn model(base: u32, csv: &mut [u8], out: &mut Vec<u32>, log: &mut Vec<String>) -> u32 {
            let mut start = 0usize;
            let mut last = 0u32;
            loop {
                let mut i = start;
                while csv[i] != b',' && csv[i] != 0 {
                    i += 1;
                }
                let comma = if csv[i] == b',' { Some(i) } else { None };
                if let Some(p) = comma {
                    csv[p] = 0;
                }
                let token = String::from_utf8(csv[start..i].to_vec()).unwrap();
                log.push(token.clone());
                let r = base.wrapping_add(token.len() as u32);
                out.push(r);
                last = r;
                match comma {
                    Some(p) => {
                        csv[p] = b',';
                        start = p + 1;
                    }
                    None => break,
                }
            }
            last
        }
        let cases: [(&[u8], Vec<&str>); 5] = [
            (&b"1,22,333"[..], vec!["1", "22", "333"]),
            (&b""[..], vec![""]),
            (&b","[..], vec!["", ""]),
            (&b"a,,b"[..], vec!["a", "", "b"]),
            (&b"single"[..], vec!["single"]),
        ];
        for (input, tokens) in cases {
            let mut buf = input.to_vec();
            buf.push(0);
            let original = buf.clone();
            let mut out = Vec::new();
            let mut log = Vec::new();
            let last = model(0x1000, &mut buf, &mut out, &mut log);
            assert_eq!(buf, original, "commas restored for {input:?}");
            assert_eq!(log, tokens, "tokens for {input:?}");
            assert_eq!(out.len(), tokens.len());
            for (r, t) in out.iter().zip(tokens.iter()) {
                assert_eq!(*r, 0x1000 + t.len() as u32);
            }
            assert_eq!(last, *out.last().unwrap());
        }
    }

    #[test]
    fn r625hv_56e480_critical_section_insert() {
        assert_pin(22);
        assert_eq!(R625HV_EAS[22], 0x0056_E480);
        assert_eq!(R625HV_SIZES[22], 79);
        assert_eq!(R625HV_56E480_HELPER_A, 0x0056_DDB0);
        assert_eq!(R625HV_56E480_HELPER_B, 0x0056_DDD0);
        assert_eq!(R625HV_58F4F0_DUMP[0], 0x778E_00C0);
        assert_eq!(R625HV_58F5D0_DUMP[0], 0x778D_E8C0);

        fn model(cs: u32, ddb0: Option<u32>, ddd0_ret: i32, log: &mut Vec<String>) -> Option<u32> {
            log.push(format!("enter:{cs:#x}"));
            let v = ddb0;
            let ret = match v {
                None => None,
                Some(p) => {
                    log.push(format!("56ddd0:{p:#x}"));
                    if ddd0_ret != 0 {
                        Some(p)
                    } else {
                        None
                    }
                }
            };
            log.push(format!("leave:{cs:#x}"));
            ret
        }
        let mut log = Vec::new();
        assert_eq!(model(0x1111, None, 0, &mut log), None);
        assert_eq!(log, vec!["enter:0x1111", "leave:0x1111"]);

        let mut log = Vec::new();
        assert_eq!(model(0x1111, Some(0x5555), 0, &mut log), None);
        assert_eq!(log, vec!["enter:0x1111", "56ddd0:0x5555", "leave:0x1111"]);
        let mut log = Vec::new();
        assert_eq!(model(0x1111, Some(0x5555), 1, &mut log), Some(0x5555));
        assert_eq!(log, vec!["enter:0x1111", "56ddd0:0x5555", "leave:0x1111"]);
        let mut log = Vec::new();
        assert_eq!(model(0x1111, Some(0x5555), -1, &mut log), Some(0x5555));
    }

    /// Shared lazy-import dispatcher model for 58A084 / 58A0D3 / 58A3DE.
    fn dispatch_model(
        slot: &mut i32,
        name: &str,
        resolve: &dyn Fn(&mut i32) -> u32,
        call: &dyn Fn(&str) -> u32,
        log: &mut Vec<String>,
    ) -> u32 {
        if *slot == 0 {
            log.push(format!("resolve:{name}"));
            let r = resolve(slot);
            if r != 0 {
                *slot = -1;
                return r;
            }
        }
        if *slot == -1 {
            return 0x8000_0049;
        }
        let r = call(name);
        log.push(format!("call:{name}->{r:#x}"));
        r
    }

    fn dispatch_test(slot_addr: u32, name_addr: u32, name: &str, slot_dump: [u32; 7]) {
        assert_eq!(slot_dump, [0u32; 7]);
        let mut log = Vec::new();
        let resolves = std::cell::Cell::new(0u32);
        let calls = std::cell::Cell::new(0u32);
        let mut slot = 0i32;
        let r = dispatch_model(
            &mut slot,
            name,
            &|s| {
                resolves.set(resolves.get() + 1);
                *s = 0x7000_1234;
                0
            },
            &|_| {
                calls.set(calls.get() + 1);
                0x55
            },
            &mut log,
        );
        assert_eq!(r, 0x55);
        assert_eq!(slot, 0x7000_1234);
        assert_eq!(resolves.get(), 1);
        assert_eq!(calls.get(), 1);
        assert_eq!(
            log,
            vec![format!("resolve:{name}"), format!("call:{name}->0x55")]
        );

        // cached slot: resolver must not run
        let resolves = std::cell::Cell::new(0u32);
        let mut log = Vec::new();
        let r = dispatch_model(
            &mut slot,
            name,
            &|_| {
                resolves.set(resolves.get() + 1);
                0x8000_0049
            },
            &|_| 0x77,
            &mut log,
        );
        assert_eq!(r, 0x77);
        assert_eq!(resolves.get(), 0);
        assert_eq!(log, vec![format!("call:{name}->0x77")]);

        // resolver failure: slot becomes -1, returns error, no call
        let mut slot = 0i32;
        let mut log = Vec::new();
        let calls = std::cell::Cell::new(0u32);
        let r = dispatch_model(
            &mut slot,
            name,
            &|s| {
                *s = 0;
                0x8000_0049
            },
            &|_| {
                calls.set(calls.get() + 1);
                0
            },
            &mut log,
        );
        assert_eq!(r, 0x8000_0049);
        assert_eq!(slot, -1);
        assert_eq!(calls.get(), 0);
        assert_eq!(log, vec![format!("resolve:{name}")]);

        // -1 slot: immediate error, no resolver, no call
        let mut log = Vec::new();
        let resolves = std::cell::Cell::new(0u32);
        let calls = std::cell::Cell::new(0u32);
        let r = dispatch_model(
            &mut slot,
            name,
            &|_| {
                resolves.set(resolves.get() + 1);
                0
            },
            &|_| {
                calls.set(calls.get() + 1);
                0
            },
            &mut log,
        );
        assert_eq!(r, 0x8000_0049);
        assert_eq!((resolves.get(), calls.get()), (0, 0));
        assert!(log.is_empty());
        let _ = (slot_addr, name_addr);
        let _ = R625HV_58A_HELPER;
        let _ = R625HV_58A_DLL;
        let _ = R625HV_58A_ERR;
    }

    #[test]
    fn r625hv_58a084_line_complete_call_dispatch() {
        assert_pin(23);
        assert_eq!(R625HV_EAS[23], 0x0058_A084);
        assert_eq!(R625HV_SIZES[23], 79);
        assert_eq!(R625HV_58A084_SLOT_ADDR, 0x005C_AB78);
        assert_eq!(R625HV_58A084_NAME_ADDR, 0x005C_980C);
        assert_eq!(R625HV_58A084_NAME, "lineCompleteCall");
        assert_eq!(R625HV_58A084_NAME.len(), 16);
        assert_eq!(R625HV_58A_HELPER, 0x0058_9CF8);
        assert_eq!(R625HV_58A_ERR, 0x8000_0049);
        assert_eq!(R625HV_58A_DLL, "TAPI32.DLL");
        dispatch_test(
            0x005C_AB78,
            0x005C_980C,
            R625HV_58A084_NAME,
            R625HV_58A084_SLOT_DUMP,
        );
    }

    #[test]
    fn r625hv_58a0d3_line_complete_transfer_dispatch() {
        assert_pin(24);
        assert_eq!(R625HV_EAS[24], 0x0058_A0D3);
        assert_eq!(R625HV_SIZES[24], 79);
        assert_eq!(R625HV_58A0D3_SLOT_ADDR, 0x005C_AB7C);
        assert_eq!(R625HV_58A0D3_NAME_ADDR, 0x005C_9820);
        assert_eq!(R625HV_58A0D3_NAME, "lineCompleteTransfer");
        assert_eq!(R625HV_58A0D3_NAME.len(), 20);
        dispatch_test(
            0x005C_AB7C,
            0x005C_9820,
            R625HV_58A0D3_NAME,
            R625HV_58A0D3_SLOT_DUMP,
        );
    }

    #[test]
    fn r625hv_58a3de_line_dev_specific_feature_dispatch() {
        assert_pin(25);
        assert_eq!(R625HV_EAS[25], 0x0058_A3DE);
        assert_eq!(R625HV_SIZES[25], 79);
        assert_eq!(R625HV_58A3DE_SLOT_ADDR, 0x005C_ABA4);
        assert_eq!(R625HV_58A3DE_NAME_ADDR, 0x005C_98F4);
        assert_eq!(R625HV_58A3DE_NAME, "lineDevSpecificFeature");
        assert_eq!(R625HV_58A3DE_NAME.len(), 22);
        dispatch_test(
            0x005C_ABA4,
            0x005C_98F4,
            R625HV_58A3DE_NAME,
            R625HV_58A3DE_SLOT_DUMP,
        );
    }
}
