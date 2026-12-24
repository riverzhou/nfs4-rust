//! Round 624 Batch HO -- dump-numeric alignment of 14 functions (218-222 B).
//!
//! Evidence: every code hash, immediate, table entry and global below was read
//! from the seven sparse read-only dumps through `tools/research/dump_align_kit.py`
//! (ranges sidecars; never indexed by VA). All 14 bodies are byte-identical in
//! 7/7 dumps (`kit.code_pin(ea, size)`); the SHA-256/FNV-64 pins live in the
//! tables below.
//!
//! Dump coverage notes:
//! * `sub_481450`: dword_729284 is 1 in six dumps and 0 in `dialog`, so the
//!   colour path is only reachable in `dialog`; the two float biases and the
//!   fade value are pinned from all seven dumps.
//! * `sub_510270`: dword_852E34 is 0 in all seven dumps, so the body returns 0
//!   immediately there; the 0x1E00 timeout gate and all five compared fields
//!   are pinned as zero.
//! * `sub_4CD850`: the 169-record tail loop reproduces 169/169 records in five
//!   dumps (pairfinal/gstatecheck/inputlive/inputlive2/pause); gstatecheck2 has
//!   stale contents and dialog has no mapping at 0x7C9B40.  The struct `a1`
//!   itself is not captured in the dumps, so its matrix/offset fields are
//!   model-tested with the pinned constants.
//! * `sub_42E5A0`: dword_7C4CE4 is 0 in all seven dumps; the 84-byte driver
//!   table bytes are identical in six dumps (dialog has a null base).

#![allow(dead_code)]

pub const R624HO_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R624HO_NAMES: [&str; 14] = [
    "sub_481450",
    "sub_504060",
    "sub_510270",
    "sub_402ED0",
    "sub_4155F0",
    "sub_55D730",
    "sub_4A7780",
    "sub_504640",
    "sub_54FB40",
    "sub_5608A6",
    "sub_4CD850",
    "sub_4F7160",
    "sub_55D160",
    "sub_42E5A0",
];

pub const R624HO_EAS: [u32; 14] = [
    0x0048_1450,
    0x0050_4060,
    0x0051_0270,
    0x0040_2ED0,
    0x0041_55F0,
    0x0055_D730,
    0x004A_7780,
    0x0050_4640,
    0x0054_FB40,
    0x0056_08A6,
    0x004C_D850,
    0x004F_7160,
    0x0055_D160,
    0x0042_E5A0,
];

pub const R624HO_SIZES: [u16; 14] = [
    218, 218, 218, 219, 219, 219, 220, 220, 220, 220, 221, 221, 221, 222,
];

pub const R624HO_CODE_SHA256: [&str; 14] = [
    "7d72bb2e7b9bdfe66b76fb4768f4efd330350f097cda34b575652557fbafa98a",
    "55f0e5cc9b75fefe58013688f2afdc489b15adaaf5e2486ac95064a4058ea733",
    "c5fea614ab6777016c1e67b23ed7f5914a5e867d5e68881086fb39cc5e724574",
    "3aa94d68995e360dee9c0d561b4263d6eb1d28df3de3931cce48f9e2a2373b69",
    "973ef6987bdee6c376514da28f3b4e1f3de0272015bd7a4b218543b338562b75",
    "76c229cb3682748c835cc83a8ee1b1869c218114f4ccc506e5ded0ee2d2a5347",
    "1e91db398e4528b83bfbde8853230f1111cbb8eabc1502684efca1bfdce347cc",
    "1c21d605407def3a75ffecdb8a24730be0929d6726272fb4485287431916679d",
    "59e8408ef92f3356b848505d7242a479c42629d6ca789d07b4de25555d8ef4b6",
    "c8249fef79233b131877667a6b5c522cf044f449fed4056c47e5b0fc44e9b30f",
    "0e83bb06f8823aa5d47ab519f82bfd69998d0eb5c0007f66ac859c9639f160d7",
    "7b3f6fd45b86f05d0112412ce51afb3f39ed27c5190fc75386c711ae5676b432",
    "ec59ac5e59d6077169c89e5381860ef64deac84c5e9deebcfdbdf81059c82d86",
    "752be66c53dd384263a68aa3dbee1d777b3a39b9992fd82a366551f07698be52",
];

pub const R624HO_CODE_FNV64: [u64; 14] = [
    0xF025_C774_5788_55A2,
    0x1500_7259_4BDE_677D,
    0xF0DC_8F20_1A02_1693,
    0x9512_9D44_C48E_1129,
    0xF91A_1FBF_5B4E_0453,
    0x8004_FE33_F6A8_BE9F,
    0x6A51_C543_59A8_D3B3,
    0xA767_CD06_CB6C_14A5,
    0xCE46_2BDB_6AB9_F810,
    0x23FD_F463_0DA2_AFEC,
    0xAC42_6CE4_6786_67D0,
    0x8B42_152F_FBB4_E78E,
    0xC677_373A_37BE_F178,
    0xA418_4581_3F2A_9028,
];

// ---------------------------------------------------------------------------
// sub_481450: fade colour + panel rectangle from rounded float fields.
// The Hex-Rays listing for this body omits the argument preparation; the x86
// disassembly shows _CHP (0x546C28, rint) feeding the rectangle call.
// ---------------------------------------------------------------------------
pub const R624HO_481450_FLAG_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R624HO_481450_FADE_DUMP: [u32; 7] = [255; 7];
pub const R624HO_481450_OFFSET_DUMP: [u32; 7] = [0; 7];
pub const R624HO_481450_X_BIAS_BITS: u32 = 0xC1F0_0000; // -30.0f32 at 0x596053
pub const R624HO_481450_Y_BIAS_BITS: u32 = 0xC270_0000; // -60.0f32 at 0x596057
pub const R624HO_481450_FADE_SCALE: u32 = 60;
pub const R624HO_481450_RECT_W: i32 = 20;

// ---------------------------------------------------------------------------
// sub_504060: DirectX / DLL failure message tables + FreeLibrary.
// ---------------------------------------------------------------------------
pub const R624HO_504060_DX_TABLE: [u32; 6] = [
    0x0059_CA64,
    0x0059_CAB1,
    0x0059_CB08,
    0x0059_CB6A,
    0x0059_CBCD,
    0x0059_CC29,
];
pub const R624HO_504060_DLL_TABLE: [u32; 6] = [
    0x0059_CC80,
    0x0059_CCA3,
    0x0059_CCD7,
    0x0059_CD03,
    0x0059_CD38,
    0x0059_CD65,
];
pub const R624HO_504060_CAPTION_A: u32 = 0x0059_C663;
pub const R624HO_504060_CAPTION_B: u32 = 0x0059_C664;
pub const R624HO_504060_VERSION_LIMIT: u32 = 5;
pub const R624HO_504060_MB_FLAGS: u32 = 0x30;
pub const R624HO_504060_DX_MSG0: &str =
    "The Microsoft DirectX 6 drivers must be installed for Need For Speed to run!";
pub const R624HO_504060_DLL_MSG0: &str = "A required DLL was not found. (%s)";

// ---------------------------------------------------------------------------
// sub_510270: 0x1E00 timeout snapshot + five-field change detector.
// ---------------------------------------------------------------------------
pub const R624HO_510270_ENABLE_DUMP: [u32; 7] = [0; 7];
pub const R624HO_510270_LAST_DUMP: [u32; 7] = [0; 7];
pub const R624HO_510270_NOW_DUMP: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
pub const R624HO_510270_SNAP_DUMP: [u32; 7] = [0; 7];
pub const R624HO_510270_FIELDS_DUMP: [[u32; 5]; 7] = [[0; 5]; 7];
pub const R624HO_510270_TIMEOUT: u32 = 0x1E00; // 7680
pub const R624HO_510270_CMD: u32 = 0x19; // 25

// ---------------------------------------------------------------------------
// sub_402ED0: speed-ramp selection, frame counter and two 0x80 flips.
// ---------------------------------------------------------------------------
pub const R624HO_402ED0_FRAME_DUMP: [u32; 7] = [0; 7];
pub const R624HO_402ED0_FLAG_DUMP: [u32; 7] = [0; 7];
pub const R624HO_402ED0_MIRROR_DUMP: [u32; 7] = [0; 7];
pub const R624HO_402ED0_FAST_BITS: u32 = 0x3F98_51EC; // 1.1900001f
pub const R624HO_402ED0_SLOW_BITS: u32 = 0x3F4C_CCCD; // 0.8f
pub const R624HO_402ED0_FRAME_ABS_LIMIT: i32 = 13;
pub const R624HO_402ED0_PTR_OFF: usize = 0x5B0;
pub const R624HO_402ED0_VALUE_OFF: usize = 0x804;
pub const R624HO_402ED0_FLIP_OFF: usize = 0x807;
pub const R624HO_402ED0_FLAGS_OFF: usize = 0x5A9;
pub const R624HO_402ED0_FLIP_BIT: u8 = 0x80;

// ---------------------------------------------------------------------------
// sub_4155F0: random 50/100 gate and menu item updates.
// ---------------------------------------------------------------------------
pub const R624HO_4155F0_COUNTER_DUMP: [u32; 7] = [0; 7];
pub const R624HO_4155F0_RAND_MOD: u32 = 100;
pub const R624HO_4155F0_RAND_LIMIT: u32 = 50;
pub const R624HO_4155F0_COUNT_LIMIT: u32 = 14;
pub const R624HO_4155F0_ITEM_A: u32 = 54;
pub const R624HO_4155F0_ITEM_B: u32 = 50;
pub const R624HO_4155F0_ADD_A: u32 = 3;
pub const R624HO_4155F0_ADD_B: u32 = 2;

// ---------------------------------------------------------------------------
// sub_55D730: one-time audio tables (0xD00 + 48*count bytes).
// ---------------------------------------------------------------------------
pub const R624HO_55D730_TABLE1_DUMP: [u32; 7] = [
    465_764_352,
    464_912_384,
    464_912_384,
    464_977_920,
    464_846_848,
    466_288_640,
    419_037_184,
];
pub const R624HO_55D730_TABLE2_DUMP: [u32; 7] = [
    465_829_888,
    464_977_920,
    464_977_920,
    465_043_456,
    464_912_384,
    466_354_176,
    419_102_720,
];
pub const R624HO_55D730_OBJ_DUMP: [u32; 7] = [
    11_800_320, 2_035_456, 2_035_456, 42_929_920, 2_035_456, 11_013_888, 2_035_456,
];
pub const R624HO_55D730_LAST_DUMP: [u32; 7] = [u32::MAX; 7];
pub const R624HO_55D730_DEFAULT_COUNT: u32 = 64;
pub const R624HO_55D730_BLOCK_BYTES: u32 = 0xD00;
pub const R624HO_55D730_RECORD_BYTES: u32 = 48;

// ---------------------------------------------------------------------------
// sub_4A7780: "rnet" check + CAR_SELECT_OBJ3DP1/P2 flag updates.
// ---------------------------------------------------------------------------
pub const R624HO_4A7780_RNET: &str = "rnet";
pub const R624HO_4A7780_SELECT1: &str = "CAR_SELECT_OBJ3DP1";
pub const R624HO_4A7780_SELECT2: &str = "CAR_SELECT_OBJ3DP2";
pub const R624HO_4A7780_LAST_OFF: usize = 0x64;
pub const R624HO_4A7780_NEW_OFF: usize = 0x68;
pub const R624HO_4A7780_ZERO16_OFF: usize = 0x7A;
pub const R624HO_4A7780_KEY_OFF: usize = 0x5A;
pub const R624HO_4A7780_LIST_OFF: usize = 0x74;
pub const R624HO_4A7780_NAME_OFF: usize = 0x18;
pub const R624HO_4A7780_KIND_OFF: usize = 0x5C;
pub const R624HO_4A7780_FLAG_OFF: usize = 0x106;

// ---------------------------------------------------------------------------
// sub_504640: GlobalMemoryStatus thresholds and low-memory message tables.
// ---------------------------------------------------------------------------
pub const R624HO_504640_MEM_TABLE: [u32; 6] = [
    0x0059_D512,
    0x0059_D59F,
    0x0059_D667,
    0x0059_D722,
    0x0059_D7D3,
    0x0059_D861,
];
pub const R624HO_504640_MEM_CAPTION: [u32; 6] = [
    0x0059_D903,
    0x0059_D90B,
    0x0059_D913,
    0x0059_D921,
    0x0059_D92D,
    0x0059_D938,
];
pub const R624HO_504640_DISK_TABLE: [u32; 6] = [
    0x0059_D940,
    0x0059_D9AC,
    0x0059_DA3E,
    0x0059_DAE2,
    0x0059_DB7D,
    0x0059_DBF6,
];
pub const R624HO_504640_DISK_CAPTION: [u32; 6] = [
    0x0059_DC7F,
    0x0059_DC87,
    0x0059_DC8F,
    0x0059_DC9D,
    0x0059_DCA9,
    0x0059_DCB4,
];
pub const R624HO_504640_STRUCT_BYTES: u32 = 0x20;
pub const R624HO_504640_MEM_LIMIT: u32 = 0x0200_0000;
pub const R624HO_504640_ALLOC_REQUEST: u32 = 0x0010_0000;
pub const R624HO_504640_MB_FLAGS: u32 = 0x31;
pub const R624HO_504640_MEM_MSG0: &str =
    "Your system resources may be too low to run Need For Speed.";
pub const R624HO_504640_DISK_MSG0: &str = "Your hard drive has less than 1MB free space.";

// ---------------------------------------------------------------------------
// sub_54FB40: MediaControl 364-byte probe + 32-byte vtable call.
// ---------------------------------------------------------------------------
pub const R624HO_54FB40_OBJ_DUMP: [u32; 7] = [0; 7];
pub const R624HO_54FB40_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R624HO_54FB40_LAST_DUMP: [u32; 7] = [0; 7];
pub const R624HO_54FB40_CALLBACK: u32 = 0x0055_14D0;
pub const R624HO_54FB40_PROBE_SIZE: u32 = 0x16C; // 364
pub const R624HO_54FB40_OUT_A: usize = 0x1A8;
pub const R624HO_54FB40_OUT_B: usize = 0x1AC;
pub const R624HO_54FB40_FLAGS: usize = 0x173;
pub const R624HO_54FB40_FLAG_BIT: u8 = 8;
pub const R624HO_54FB40_VT_PROBE: usize = 0x2C; // +44
pub const R624HO_54FB40_VT_READ: usize = 0x20; // +32

// ---------------------------------------------------------------------------
// sub_5608A6: two-channel blend using six overlapping 32-bit lookup tables.
// ---------------------------------------------------------------------------
pub const R624HO_5608A6_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R624HO_5608A6_T0: u32 = 0x009E_9540;
pub const R624HO_5608A6_T8: u32 = 0x009E_9AC8;
pub const R624HO_5608A6_T9: u32 = 0x009E_9EE0;
pub const R624HO_5608A6_T3: u32 = 0x009E_A3A8;
pub const R624HO_5608A6_T5: u32 = 0x009E_A5A8;
pub const R624HO_5608A6_T7: u32 = 0x009E_A7A8;
pub const R624HO_5608A6_MASK: u32 = 0x7F7F_7F7F;
pub const R624HO_5608A6_IDX_MASK: u32 = 0x1FF;

// ---------------------------------------------------------------------------
// sub_4CD850: billboard point transform tail (169 x 32-byte records).
// ---------------------------------------------------------------------------
pub const R624HO_4CD850_COUNT: usize = 169;
pub const R624HO_4CD850_A6_BITS: u32 = 0x342F_4D35;
pub const R624HO_4CD850_A7_BITS: u32 = 0x3F56_A830;
pub const R624HO_4CD850_FLT_8598_DUMP: [u32; 7] = [0; 7];
pub const R624HO_4CD850_FLAG_8580_DUMP: [u32; 7] = [1; 7];
pub const R624HO_4CD850_FLAG_8590_DUMP: [u32; 7] = [1; 7];
pub const R624HO_4CD850_SRC_VA: u32 = 0x007C_9354;
pub const R624HO_4CD850_SRC2_VA: u32 = 0x007C_8B68;
pub const R624HO_4CD850_OUT_VA: u32 = 0x007C_9B40;
pub const R624HO_4CD850_MATRIX_OFF: usize = 0x44; // a1[17]
pub const R624HO_4CD850_SAMPLE0_SRC: [u32; 3] = [0x0000_0000, 0x0000_0000, 0xA5A5_A5A5];
pub const R624HO_4CD850_SAMPLE0_OUT: (u32, u32, u32) = (0xA5A5_A5A5, 0x342F_4D35, 0x3F56_A830);
pub const R624HO_4CD850_SAMPLE1_SRC: [u32; 3] = [0x0000_0000, 0x3F80_0000, 0x9F9F_9F9F];
pub const R624HO_4CD850_SAMPLE1_OUT: (u32, u32, u32) = (0x9F9F_9F9F, 0x342F_4D35, 0x3FEB_5418);
pub const R624HO_4CD850_SAMPLE168_SRC: [u32; 3] = [0x4140_0000, 0x4140_0000, 0xB0B0_B0B0];
pub const R624HO_4CD850_SAMPLE168_OUT: (u32, u32, u32) = (0xB0B0_B0B0, 0x4140_0000, 0x414D_6A83);

// ---------------------------------------------------------------------------
// sub_4F7160: disable CD autoplay via HKCU/HKLM AudioCD\shell registry value.
// ---------------------------------------------------------------------------
pub const R624HO_4F7160_PROBE_DUMP: [u32; 7] = [127; 7];
pub const R624HO_4F7160_FLAG_DUMP: [u32; 7] = [0; 7];
pub const R624HO_4F7160_SUBKEY_VA: u32 = 0x0059_A6E4;
pub const R624HO_4F7160_SUBKEY: &str = "SOFTWARE\\Classes\\AudioCD\\shell";
pub const R624HO_4F7160_VALUE_NAME_VA: u32 = 0x0059_A59D; // empty string (default value)
pub const R624HO_4F7160_PLAY_VA: u32 = 0x0059_A59E;
pub const R624HO_4F7160_PLAY: &str = "play";
pub const R624HO_4F7160_SET_NAME_VA: u32 = 0x0059_A5A4; // empty string
pub const R624HO_4F7160_SET_DATA_VA: u32 = 0x0059_A5A3; // single zero byte
pub const R624HO_4F7160_KEY: u32 = 0x8000_0002; // HKEY_LOCAL_MACHINE
pub const R624HO_4F7160_ACCESS: u32 = 0xF003F;
pub const R624HO_4F7160_CB_DATA: u32 = 5;
pub const R624HO_4F7160_REG_SZ: u32 = 1;

// ---------------------------------------------------------------------------
// sub_55D160: split at '|' (0x7C), or fall back to sub_566F90 + dispatch.
// ---------------------------------------------------------------------------
pub const R624HO_55D160_DELIM: u8 = 0x7C; // 124
pub const R624HO_55D160_BUF_BYTES: usize = 264; // 66 dwords
pub const R624HO_55D160_FRAME: usize = 0x118;
pub const R624HO_55D160_OBJ_VA: u32 = 0x009E_DAF8;
pub const R624HO_55D160_CB: u32 = 0x0055_CE20;

// ---------------------------------------------------------------------------
// sub_42E5A0: 84-byte driver table, byte 82/83 with four driver-id ranges.
// ---------------------------------------------------------------------------
pub const R624HO_42E5A0_MODE_DUMP: [u32; 7] = [0; 7];
pub const R624HO_42E5A0_TABLE_BASE: [u32; 7] = [
    0x05C3_702C,
    0x032A_702C,
    0x0335_702C,
    0x032C_702C,
    0x032A_702C,
    0,
    0x0322_702C,
];
pub const R624HO_42E5A0_STRIDE: usize = 84;
pub const R624HO_42E5A0_OFF_LO: usize = 82;
pub const R624HO_42E5A0_OFF_HI: usize = 83;

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R624HO_CODE_SHA256[i].len(), 64);
        assert_ne!(R624HO_CODE_FNV64[i], 0);
        assert_eq!(R624HO_NAMES.len(), 14);
        assert!(R624HO_EAS[i] >= 0x0040_0000);
    }

    // ------------------------------------------------------------------
    // sub_481450
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_481450_fade_color_and_panel_rect() {
        assert_pin(0);
        assert_eq!(R624HO_EAS[0], 0x0048_1450);
        assert_eq!(R624HO_SIZES[0], 218);
        assert_eq!(R624HO_481450_FLAG_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R624HO_481450_FADE_DUMP, [255; 7]);
        assert_eq!(R624HO_481450_OFFSET_DUMP, [0; 7]);
        assert_eq!(
            R624HO_481450_X_BIAS_BITS,
            f32::from_bits(0xC1F0_0000).to_bits()
        );
        assert_eq!(f32::from_bits(R624HO_481450_X_BIAS_BITS), -30.0);
        assert_eq!(f32::from_bits(R624HO_481450_Y_BIAS_BITS), -60.0);
        let color = ((R624HO_481450_FADE_SCALE * 255 / 255) << 24) + 32;
        assert_eq!(color, 0x3C00_0020);

        fn rint_i(v: f32) -> i32 {
            v.round_ties_even() as i32
        }
        assert_eq!(rint_i(10.5), 10);
        assert_eq!(rint_i(11.5), 12);

        // Returns (rect x, y, right, bottom) only when the fade is full.
        let model = |flag: u32,
                     fade: u32,
                     offs: u32,
                     a: [f32; 4],
                     log: &mut Vec<(&'static str, [i32; 4])>|
         -> Option<[i32; 4]> {
            if flag != 0 {
                return None; // returns eax = a1 unchanged
            }
            if fade < 255 {
                return None; // returns the computed colour
            }
            let v20 = rint_i(
                a[2] + f32::from_bits(R624HO_481450_X_BIAS_BITS)
                    + f32::from_bits(R624HO_481450_Y_BIAS_BITS),
            );
            let t = rint_i(a[3] - a[1]);
            let y = rint_i(a[1]) + (t - offs as i32) / 2;
            let rect = [y, v20 - 1, R624HO_481450_RECT_W + v20 - 1, offs as i32 + y];
            log.push(("537B20:rect", rect));
            Some(rect)
        };
        let mut log = Vec::new();
        let a = [1.4f32, 1.4, 100.6, 130.4];
        assert_eq!(model(1, 255, 0, a, &mut log), None);
        assert_eq!(model(0, 254, 0, a, &mut log), None);
        assert!(log.is_empty());
        assert_eq!(model(0, 255, 0, a, &mut log), Some([65, 10, 30, 65]));
        assert_eq!(log, vec![("537B20:rect", [65, 10, 30, 65])]);
        log.clear();
        assert_eq!(model(0, 255, 2, a, &mut log), Some([64, 10, 30, 66]));
        // A negative rounded delta uses C-style truncation toward zero.
        let b = [0.0f32, 0.0, 80.0, -5.0];
        // rint(-5.0) = -5, (-5)/2 = -2 in C and Rust
        assert_eq!(model(0, 255, 0, b, &mut log), Some([-2, -11, 9, -2]));
    }

    // ------------------------------------------------------------------
    // sub_504060
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_504060_directx_dll_error_tables_and_free() {
        assert_pin(1);
        assert_eq!(R624HO_EAS[1], 0x0050_4060);
        assert_eq!(R624HO_SIZES[1], 218);
        assert_eq!(R624HO_504060_DX_TABLE.len(), 6);
        assert_eq!(R624HO_504060_DLL_TABLE.len(), 6);
        assert_eq!(R624HO_504060_DX_TABLE[0], 0x0059_CA64);
        assert_eq!(R624HO_504060_DX_TABLE[5], 0x0059_CC29);
        assert_eq!(R624HO_504060_DLL_TABLE[0], 0x0059_CC80);
        assert_eq!(R624HO_504060_DLL_TABLE[5], 0x0059_CD65);
        assert_eq!(R624HO_504060_CAPTION_B - R624HO_504060_CAPTION_A, 1);
        assert_eq!(R624HO_504060_VERSION_LIMIT, 5);
        assert_eq!(R624HO_504060_MB_FLAGS, 0x30);
        assert!(R624HO_504060_DX_MSG0.starts_with("The Microsoft DirectX 6 drivers"));
        assert_eq!(R624HO_504060_DLL_MSG0, "A required DLL was not found. (%s)");

        let model = |version: u32,
                     lang: usize,
                     load_ok: bool,
                     log: &mut Vec<(&'static str, usize)>|
         -> bool {
            if version < R624HO_504060_VERSION_LIMIT {
                log.push(("dx-msg", lang));
                log.push(("abort", 0));
                return false;
            }
            if !load_ok {
                log.push(("dll-msg", lang));
                log.push(("abort", 0));
                return false;
            }
            log.push(("FreeLibrary", 0));
            true
        };
        let mut log = Vec::new();
        assert!(!model(4, 0, true, &mut log));
        assert_eq!(log, vec![("dx-msg", 0), ("abort", 0)]);
        log.clear();
        assert!(!model(5, 5, false, &mut log));
        assert_eq!(log, vec![("dll-msg", 5), ("abort", 0)]);
        log.clear();
        assert!(model(5, 0, true, &mut log));
        assert_eq!(log, vec![("FreeLibrary", 0)]);
        assert_eq!(R624HO_504060_DX_TABLE[0], 0x0059_CA64);
        assert_eq!(R624HO_504060_DLL_TABLE[5], 0x0059_CD65);
    }

    // ------------------------------------------------------------------
    // sub_510270
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_510270_timeout_snapshot_and_five_field_change() {
        assert_pin(2);
        assert_eq!(R624HO_EAS[2], 0x0051_0270);
        assert_eq!(R624HO_SIZES[2], 218);
        assert_eq!(R624HO_510270_ENABLE_DUMP, [0; 7]);
        assert_eq!(R624HO_510270_LAST_DUMP, [0; 7]);
        assert_eq!(
            R624HO_510270_NOW_DUMP,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert!(R624HO_510270_NOW_DUMP
            .iter()
            .all(|&v| v < R624HO_510270_TIMEOUT));
        assert_eq!(R624HO_510270_SNAP_DUMP, [0; 7]);
        assert_eq!(R624HO_510270_FIELDS_DUMP, [[0u32; 5]; 7]);
        assert_eq!(R624HO_510270_TIMEOUT, 7680);
        assert_eq!(R624HO_510270_CMD, 0x19);

        #[derive(Clone)]
        struct S {
            enable: u32,
            last: u32,
            snap: u32,
            fields: [u32; 5],
        }
        // a1 layout: 0x28, 0x24 (byte), 0x34, 0x30, 0x2c
        let model = |s: &mut S,
                     a28: u32,
                     a24: u8,
                     a34: u32,
                     a30: u32,
                     a2c: u32,
                     now: u32,
                     log: &mut Vec<(&'static str, u32)>|
         -> u32 {
            if s.enable == 0 {
                return 0;
            }
            if s.last.wrapping_add(R624HO_510270_TIMEOUT) <= now {
                s.last = now;
                s.snap = 0;
                log.push(("517360", R624HO_510270_CMD));
            }
            if s.fields[0] == a28
                && s.fields[1] == a24 as u32
                && s.fields[2] == a34
                && s.fields[3] == a30
                && s.fields[4] == a2c
            {
                0
            } else {
                1
            }
        };
        let mut s = S {
            enable: 0,
            last: 0,
            snap: 0,
            fields: [0; 5],
        };
        let mut log = Vec::new();
        assert_eq!(model(&mut s, 0, 0, 0, 0, 0, 5712, &mut log), 0);
        assert!(log.is_empty());
        s.enable = 1;
        assert_eq!(model(&mut s, 0, 0, 0, 0, 0, 5712, &mut log), 0);
        assert!(log.is_empty());
        assert_eq!(model(&mut s, 0, 0, 0, 0, 0, 7680, &mut log), 0);
        assert_eq!(log, vec![("517360", 0x19)]);
        assert_eq!(s.last, 7680);
        assert_eq!(s.snap, 0);
        // next check at 10000 does not retrigger
        assert_eq!(model(&mut s, 0, 0, 0, 0, 0, 10000, &mut log), 0);
        assert_eq!(log.len(), 1);
        // a single changed field returns 1
        assert_eq!(model(&mut s, 0, 0, 0, 0, 1, 10000, &mut log), 1);
        s.fields = [7, 2, 3, 4, 5];
        assert_eq!(model(&mut s, 7, 2, 3, 4, 5, 10000, &mut log), 0);
        assert_eq!(model(&mut s, 7, 3, 3, 4, 5, 10000, &mut log), 1);
        // timeout is inclusive: last + 7680 <= now triggers
        s.last = 0;
        s.fields = [0; 5];
        assert_eq!(model(&mut s, 0, 0, 0, 0, 0, 7679, &mut log), 0);
        assert_eq!(s.last, 0);
        assert_eq!(model(&mut s, 0, 0, 0, 0, 0, 7680, &mut log), 0);
        assert_eq!(s.last, 7680);
    }

    // ------------------------------------------------------------------
    // sub_402ED0
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_402ed0_ramp_selection_and_flip_bits() {
        assert_pin(3);
        assert_eq!(R624HO_EAS[3], 0x0040_2ED0);
        assert_eq!(R624HO_SIZES[3], 219);
        assert_eq!(R624HO_402ED0_FRAME_DUMP, [0; 7]);
        assert_eq!(R624HO_402ED0_FLAG_DUMP, [0; 7]);
        assert_eq!(R624HO_402ED0_MIRROR_DUMP, [0; 7]);
        assert_eq!(R624HO_402ED0_FAST_BITS, 1.1900001f32.to_bits());
        assert_eq!(R624HO_402ED0_SLOW_BITS, 0.8f32.to_bits());
        assert_eq!(f32::from_bits(R624HO_402ED0_SLOW_BITS), 0.8);
        assert_eq!(R624HO_402ED0_FRAME_ABS_LIMIT, 13);
        assert_eq!(R624HO_402ED0_PTR_OFF, 1456);
        assert_eq!(R624HO_402ED0_VALUE_OFF, 2052);
        assert_eq!(R624HO_402ED0_FLIP_OFF, 2055);
        assert_eq!(R624HO_402ED0_FLAGS_OFF, 1449);

        #[derive(Clone)]
        struct S {
            ptr: u32,
            frame: i32,
            flag: u32,
            mirror: u32,
            value: u32,
            flip: u8,
            flags: u8,
            ret: u32,
        }
        let model = |s: &mut S, log: &mut Vec<&'static str>| -> u32 {
            if s.ptr == 0 {
                log.push("401670:1.19");
                return s.ret;
            }
            if s.frame.abs() <= R624HO_402ED0_FRAME_ABS_LIMIT {
                log.push("4026B0:0");
                return s.ret;
            }
            log.push("40CF60:1");
            if s.flag != 0 {
                log.push("401670:0.8");
                return s.ret;
            }
            s.value = 0x3E80_0000; // stand-in for sub_401630 return
            log.push("401630");
            log.push("40CF60:1");
            if s.mirror != 0 {
                s.flip ^= R624HO_402ED0_FLIP_BIT;
                log.push("flip:mirror");
            }
            if s.flags & 2 != 0 {
                s.flip ^= R624HO_402ED0_FLIP_BIT;
                log.push("flip:flags");
            }
            s.ret
        };
        let mut s = S {
            ptr: 0,
            frame: 0,
            flag: 0,
            mirror: 0,
            value: 0,
            flip: 0,
            flags: 0,
            ret: 0x1234_5678,
        };
        let mut log = Vec::new();
        assert_eq!(model(&mut s, &mut log), 0x1234_5678);
        assert_eq!(log, vec!["401670:1.19"]);
        log.clear();
        s.ptr = 1;
        s.frame = 13;
        assert_eq!(model(&mut s, &mut log), 0x1234_5678);
        assert_eq!(log, vec!["4026B0:0"]);
        log.clear();
        s.frame = -13;
        model(&mut s, &mut log);
        assert_eq!(log, vec!["4026B0:0"]);
        log.clear();
        s.frame = 14;
        s.flag = 1;
        model(&mut s, &mut log);
        assert_eq!(log, vec!["40CF60:1", "401670:0.8"]);
        log.clear();
        s.flag = 0;
        s.flags = 2;
        model(&mut s, &mut log);
        assert_eq!(s.flip, 0x80);
        assert_eq!(s.value, 0x3E80_0000);
        assert_eq!(log, vec!["40CF60:1", "401630", "40CF60:1", "flip:flags"]);
        // both conditions flip twice -> back to the original byte
        log.clear();
        s.mirror = 1;
        s.flip = 0;
        model(&mut s, &mut log);
        assert_eq!(s.flip, 0);
        assert_eq!(
            log,
            vec![
                "40CF60:1",
                "401630",
                "40CF60:1",
                "flip:mirror",
                "flip:flags"
            ]
        );
        log.clear();
        s.mirror = 1;
        s.flags = 0;
        model(&mut s, &mut log);
        assert_eq!(s.flip, 0x80);
    }

    // ------------------------------------------------------------------
    // sub_4155F0
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_4155f0_random_gate_and_menu_calls() {
        assert_pin(4);
        assert_eq!(R624HO_EAS[4], 0x0041_55F0);
        assert_eq!(R624HO_SIZES[4], 219);
        assert_eq!(R624HO_4155F0_COUNTER_DUMP, [0; 7]);
        assert_eq!(R624HO_4155F0_RAND_MOD, 100);
        assert_eq!(R624HO_4155F0_RAND_LIMIT, 50);
        assert_eq!(R624HO_4155F0_COUNT_LIMIT, 14);
        assert_eq!(R624HO_4155F0_ITEM_A, 54);
        assert_eq!(R624HO_4155F0_ITEM_B, 50);

        let model = |a1: u32,
                     rem: u32,
                     r4132e0: u32,
                     dw: u32,
                     a2: u32,
                     r413e80: bool,
                     log: &mut Vec<(&'static str, u32)>|
         -> u32 {
            if a1 == 0 && rem > R624HO_4155F0_RAND_LIMIT && r4132e0 == 0 {
                log.push(("4132E0:0", 0));
                return 0;
            }
            if dw + R624HO_4155F0_ADD_A >= R624HO_4155F0_COUNT_LIMIT {
                return 0;
            }
            if r413e80 {
                log.push(("413DA0:0", a2));
            }
            log.push(("413550:1", R624HO_4155F0_ITEM_A));
            log.push(("413330:1", a2));
            if a1 != 0 && dw + R624HO_4155F0_ADD_B < R624HO_4155F0_COUNT_LIMIT {
                log.push(("413F20", a2));
                log.push(("413550:0", R624HO_4155F0_ITEM_B));
                log.push(("413330:0", a2));
            } else {
                log.push(("413DA0:1", a2));
            }
            0
        };
        let mut log = Vec::new();
        model(1, 0, 0, 0, 7, true, &mut log);
        assert_eq!(
            log,
            vec![
                ("413DA0:0", 7),
                ("413550:1", 54),
                ("413330:1", 7),
                ("413F20", 7),
                ("413550:0", 50),
                ("413330:0", 7),
            ]
        );
        // a1 == 0 and remainder <= 50 skips the random gate
        log.clear();
        model(0, 50, 0, 0, 3, false, &mut log);
        assert_eq!(log[0], ("413550:1", 54));
        assert_eq!(log.last(), Some(&("413DA0:1", 3)));
        // a1 == 0, remainder > 50 and sub_4132E0(0) == 0 -> return
        log.clear();
        model(0, 51, 0, 0, 3, true, &mut log);
        assert_eq!(log, vec![("4132E0:0", 0)]);
        // non-zero sub_4132E0 lets it through
        log.clear();
        model(0, 51, 1, 0, 3, false, &mut log);
        assert_eq!(log[0], ("413550:1", 54));
        // count limit: dw + 3 >= 14 returns early
        log.clear();
        model(1, 0, 0, 11, 3, true, &mut log);
        assert!(log.is_empty());
        model(1, 0, 0, 12, 3, true, &mut log);
        assert!(log.is_empty());
        // a1 == 0 skips the second-stage item block
        log.clear();
        model(0, 0, 0, 0, 9, false, &mut log);
        assert_eq!(
            log,
            vec![("413550:1", 54), ("413330:1", 9), ("413DA0:1", 9),]
        );
    }

    // ------------------------------------------------------------------
    // sub_55D730
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_55d730_one_time_audio_tables() {
        assert_pin(5);
        assert_eq!(R624HO_EAS[5], 0x0055_D730);
        assert_eq!(R624HO_SIZES[5], 219);
        assert_eq!(R624HO_55D730_TABLE1_DUMP[0], 465_764_352);
        assert_eq!(R624HO_55D730_TABLE2_DUMP[0], 465_829_888);
        assert_eq!(R624HO_55D730_OBJ_DUMP[0], 11_800_320);
        assert_eq!(R624HO_55D730_LAST_DUMP, [u32::MAX; 7]);
        assert_eq!(R624HO_55D730_DEFAULT_COUNT, 64);
        assert_eq!(R624HO_55D730_BLOCK_BYTES, 3328);
        assert_eq!(R624HO_55D730_RECORD_BYTES, 48);

        let model = |flag: &mut u32,
                     a1: u32,
                     alloc: &mut dyn FnMut(u32) -> u32,
                     log: &mut Vec<String>|
         -> u32 {
            if *flag != 0 {
                return 1;
            }
            let count = if a1 == 0 { 64 } else { a1 };
            log.push(format!("566DA0:{count}"));
            log.push("56DE80".to_string());
            log.push("56DE80".to_string());
            let p1 = alloc(0xD00);
            log.push("56EE10:3328".to_string());
            let bytes = count * 48;
            let p2 = alloc(bytes);
            log.push(format!("56EE10:{bytes}"));
            for i in 0..count {
                log.push(format!("56DF30:{}", p2 + i * 48));
            }
            *flag = p1;
            log.push(format!("555490:{p1}"));
            log.push("9EDB18=-1".to_string());
            log.push("atexit:55D650".to_string());
            1
        };
        let mut flag = R624HO_55D730_TABLE1_DUMP[0];
        let mut log = Vec::new();
        let mut alloc = |n: u32| 0xA000_0000 + n;
        assert_eq!(model(&mut flag, 0, &mut alloc, &mut log), 1);
        assert!(log.is_empty());
        assert_eq!(flag, 465_764_352);

        let mut flag = 0u32;
        log.clear();
        let mut allocs = Vec::new();
        let mut alloc = |n: u32| {
            allocs.push(n);
            0xB000_0000 + n
        };
        assert_eq!(model(&mut flag, 0, &mut alloc, &mut log), 1);
        assert_eq!(allocs, vec![0xD00, 64 * 48]);
        assert_eq!(flag, 0xB000_0D00);
        assert_eq!(log[0], "566DA0:64");
        assert_eq!(log.iter().filter(|s| s.starts_with("56DF30:")).count(), 64);
        assert!(log.contains(&"56EE10:3328".to_string()));
        assert!(log.contains(&"56EE10:3072".to_string()));
        assert_eq!(log.last().unwrap(), "atexit:55D650");

        let mut flag = 0u32;
        log.clear();
        allocs.clear();
        let mut alloc = |n: u32| {
            allocs.push(n);
            0xC000_0000 + n
        };
        model(&mut flag, 5, &mut alloc, &mut log);
        assert_eq!(allocs, vec![0xD00, 5 * 48]);
        assert_eq!(log[0], "566DA0:5");
        assert_eq!(log.iter().filter(|s| s.starts_with("56DF30:")).count(), 5);
    }

    // ------------------------------------------------------------------
    // sub_4A7780
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_4a7780_rnet_select_and_obj_flags() {
        assert_pin(6);
        assert_eq!(R624HO_EAS[6], 0x004A_7780);
        assert_eq!(R624HO_SIZES[6], 220);
        assert_eq!(R624HO_4A7780_RNET, "rnet");
        assert_eq!(R624HO_4A7780_SELECT1, "CAR_SELECT_OBJ3DP1");
        assert_eq!(R624HO_4A7780_SELECT2, "CAR_SELECT_OBJ3DP2");
        assert_eq!(R624HO_4A7780_SELECT1.len(), 18);
        assert_eq!(R624HO_4A7780_SELECT2.len(), 18);
        assert_eq!(R624HO_4A7780_LAST_OFF, 100);
        assert_eq!(R624HO_4A7780_NEW_OFF, 104);
        assert_eq!(R624HO_4A7780_ZERO16_OFF, 122);
        assert_eq!(R624HO_4A7780_KIND_OFF, 92);
        assert_eq!(R624HO_4A7780_FLAG_OFF, 262);

        #[derive(Clone)]
        struct S {
            name: u32,
            key: u32,
            kind: u16,
            last: u32,
            new: u32,
            list: u32,
            zero16: u16,
            targets: [u8; 3],
        }
        let model = |s: &mut S, rnet: bool, log: &mut Vec<(&'static str, u32)>| -> usize {
            let mut changed = s.last != s.new;
            log.push(("47ED80", s.name));
            if rnet {
                changed = false;
            }
            s.last = s.new;
            s.zero16 = 0;
            log.push(("4731F0", s.new));
            log.push(("4A7A60", s.last));
            if changed {
                if s.kind == 0 {
                    log.push(("47EE80:1", 0x0059_8019));
                    s.targets[0] = 1;
                }
                if s.kind == 1 {
                    log.push(("47EE80:1", 0x0059_802C));
                    s.targets[1] = 1;
                }
            }
            s.targets[2] as usize
        };
        let mut s = S {
            name: 0x11,
            key: 0x22,
            kind: 0,
            last: 5,
            new: 7,
            list: 0x33,
            zero16: 0xFFFF,
            targets: [0; 3],
        };
        let mut log = Vec::new();
        model(&mut s, false, &mut log);
        assert_eq!(s.last, 7);
        assert_eq!(s.zero16, 0);
        assert_eq!(s.targets, [1, 0, 0]);
        assert!(log.contains(&("4731F0", 7)));
        assert!(log.contains(&("47EE80:1", 0x0059_8019)));
        assert!(!log.contains(&("47EE80:1", 0x0059_802C)));
        // no change -> no flag update
        log.clear();
        s.targets = [0; 3];
        model(&mut s, false, &mut log);
        assert_eq!(s.targets, [0; 3]);
        assert!(!log.iter().any(|x| x.0.starts_with("47EE80")));
        // rnet match suppresses the flag update even with a changed index
        s.last = 1;
        s.new = 2;
        s.kind = 1;
        log.clear();
        model(&mut s, true, &mut log);
        assert_eq!(s.targets, [0; 3]);
        assert_eq!(s.last, 2);
        // kind 1 without rnet sets the second target
        s.last = 3;
        s.new = 4;
        model(&mut s, false, &mut log);
        assert_eq!(s.targets, [0, 1, 0]);
        assert!(log.contains(&("47EE80:1", 0x0059_802C)));
        // kind 2 sets neither
        s.targets = [0; 3];
        s.kind = 2;
        s.last = 4;
        s.new = 5;
        model(&mut s, false, &mut log);
        assert_eq!(s.targets, [0; 3]);
    }

    // ------------------------------------------------------------------
    // sub_504640
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_504640_memory_status_and_message_tables() {
        assert_pin(7);
        assert_eq!(R624HO_EAS[7], 0x0050_4640);
        assert_eq!(R624HO_SIZES[7], 220);
        assert_eq!(R624HO_504640_MEM_TABLE[0], 0x0059_D512);
        assert_eq!(R624HO_504640_MEM_TABLE[5], 0x0059_D861);
        assert_eq!(R624HO_504640_MEM_CAPTION[0], 0x0059_D903);
        assert_eq!(R624HO_504640_DISK_TABLE[0], 0x0059_D940);
        assert_eq!(R624HO_504640_DISK_TABLE[5], 0x0059_DBF6);
        assert_eq!(R624HO_504640_DISK_CAPTION[5], 0x0059_DCB4);
        assert_eq!(R624HO_504640_STRUCT_BYTES, 32);
        assert_eq!(R624HO_504640_MEM_LIMIT, 0x0200_0000);
        assert_eq!(R624HO_504640_ALLOC_REQUEST, 0x0010_0000);
        assert_eq!(R624HO_504640_MB_FLAGS, 0x31);
        assert!(R624HO_504640_MEM_MSG0.starts_with("Your system resources may be too low"));
        assert!(R624HO_504640_DISK_MSG0.starts_with("Your hard drive has less than 1MB free"));

        let model = |avail_phys: u32,
                     avail_page: u32,
                     alloc_ok: bool,
                     mb_ret: u32,
                     log: &mut Vec<&'static str>|
         -> i32 {
            let sum = avail_phys.wrapping_add(avail_page);
            if sum < R624HO_504640_MEM_LIMIT {
                log.push("msg:mem");
                if mb_ret == 2 {
                    log.push("abort");
                    return -1;
                }
            }
            let result = if alloc_ok { 1 } else { 0 };
            if result == 0 {
                log.push("msg:disk");
                if mb_ret == 2 {
                    log.push("abort");
                    return -1;
                }
            }
            result
        };
        let mut log = Vec::new();
        assert_eq!(model(0x0100_0000, 0x00FF_FFFF, true, 1, &mut log), 1);
        assert_eq!(log, vec!["msg:mem"]);
        log.clear();
        assert_eq!(model(0x0100_0000, 0x0100_0000, true, 1, &mut log), 1);
        assert!(log.is_empty());
        log.clear();
        assert_eq!(model(0x0100_0000, 0x00FF_FFFF, true, 2, &mut log), -1);
        assert_eq!(log, vec!["msg:mem", "abort"]);
        log.clear();
        assert_eq!(model(0x0200_0000, 0, false, 1, &mut log), 0);
        assert_eq!(log, vec!["msg:disk"]);
        log.clear();
        assert_eq!(model(0x0200_0000, 0, false, 2, &mut log), -1);
        assert_eq!(log, vec!["msg:disk", "abort"]);
    }

    // ------------------------------------------------------------------
    // sub_54FB40
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_54fb40_mediacontrol_probe_and_vtable_calls() {
        assert_pin(8);
        assert_eq!(R624HO_EAS[8], 0x0054_FB40);
        assert_eq!(R624HO_SIZES[8], 220);
        assert_eq!(R624HO_54FB40_OBJ_DUMP, [0; 7]);
        assert_eq!(R624HO_54FB40_COUNT_DUMP, [0; 7]);
        assert_eq!(R624HO_54FB40_LAST_DUMP, [0; 7]);
        assert_eq!(R624HO_54FB40_CALLBACK, 0x0055_14D0);
        assert_eq!(R624HO_54FB40_PROBE_SIZE, 364);
        assert_eq!(R624HO_54FB40_OUT_A, 0x1A8);
        assert_eq!(R624HO_54FB40_OUT_B, 0x1AC);
        assert_eq!(R624HO_54FB40_FLAGS, 0x173);
        assert_eq!(R624HO_54FB40_FLAG_BIT, 8);
        assert_eq!(R624HO_54FB40_VT_PROBE, 44);
        assert_eq!(R624HO_54FB40_VT_READ, 32);

        let model = |obj_present: bool,
                     probe_ret: u16,
                     v14: u32,
                     v15: u32,
                     flags: u8,
                     has2: bool,
                     has3: bool,
                     has4: bool,
                     has5: bool,
                     g490: i32,
                     g494: u32,
                     log: &mut Vec<&'static str>|
         -> (bool, Option<u32>, Option<u32>, Option<u32>, Option<u32>) {
            let mut o2 = None;
            let mut o3 = None;
            let mut o4 = None;
            let mut o5 = None;
            if !obj_present {
                return (false, o2, o3, o4, o5);
            }
            log.push("vt+44:364");
            if probe_ret & 0xFFFF != 0 {
                return (false, o2, o3, o4, o5);
            }
            if has2 {
                o2 = Some(v14);
            }
            if has4 {
                o4 = Some(v15);
            }
            if has3 {
                o3 = Some(u32::from(flags & R624HO_54FB40_FLAG_BIT != 0));
            }
            if has5 {
                log.push("vt+32:1,0,0,5514D0");
                o5 = Some(g494);
            }
            (g490 > 0, o2, o3, o4, o5)
        };
        let mut log = Vec::new();
        assert_eq!(
            model(false, 0, 0, 0, 0, true, true, true, true, 1, 2, &mut log),
            (false, None, None, None, None)
        );
        assert!(log.is_empty());
        assert_eq!(
            model(true, 1, 0, 0, 0, true, true, true, true, 1, 2, &mut log).0,
            false
        );
        log.clear();
        let (ok, o2, o3, o4, o5) = model(
            true, 0, 111, 222, 8, true, true, true, true, 1, 0x99, &mut log,
        );
        assert!(ok);
        assert_eq!(
            (o2, o3, o4, o5),
            (Some(111), Some(1), Some(222), Some(0x99))
        );
        assert_eq!(log, vec!["vt+44:364", "vt+32:1,0,0,5514D0"]);
        log.clear();
        let (_, _, o3, _, o5) = model(true, 0, 0, 0, 0, false, true, false, false, 0, 5, &mut log);
        assert_eq!(o3, Some(0));
        assert_eq!(o5, None);
        assert_eq!(log, vec!["vt+44:364"]);
        // optional output pointers: has2 false leaves it untouched
        let (ok, o2, _, _, _) = model(true, 0, 7, 0, 0, false, false, false, false, 1, 0, &mut log);
        assert!(ok);
        assert_eq!(o2, None);
    }

    // ------------------------------------------------------------------
    // sub_5608A6
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_5608a6_two_channel_blend_tables() {
        assert_pin(9);
        assert_eq!(R624HO_EAS[9], 0x0056_08A6);
        assert_eq!(R624HO_SIZES[9], 220);
        assert_eq!(R624HO_5608A6_COUNT_DUMP, [0; 7]);
        assert_eq!(R624HO_5608A6_MASK, 0x7F7F_7F7F);
        assert_eq!(R624HO_5608A6_IDX_MASK, 0x1FF);
        assert_eq!(R624HO_5608A6_T0, 0x009E_9540);
        assert_eq!(R624HO_5608A6_T8, 0x009E_9AC8);
        assert_eq!(R624HO_5608A6_T9, 0x009E_9EE0);
        assert_eq!(R624HO_5608A6_T3, 0x009E_A3A8);
        assert_eq!(R624HO_5608A6_T5, 0x009E_A5A8);
        assert_eq!(R624HO_5608A6_T7, 0x009E_A7A8);

        // Entries sampled from the pairfinal dump at the indices reached by the
        // three test vectors below.
        fn t0(i: usize) -> u32 {
            match i {
                0 => 0,
                202 => 0x0016_0016,
                219 => 0x001A_001B,
                353 => 0x001F_001F,
                _ => panic!("unpinned T0 index {i}"),
            }
        }
        fn t8(i: usize) -> u32 {
            match i {
                84 => 0x0100_0120,
                101 => 0x0220_0220,
                127 => 0x03C0_03C0,
                134 => 0x0420_0440,
                _ => panic!("unpinned T8 index {i}"),
            }
        }
        fn t9(i: usize) -> u32 {
            match i {
                0 => 0,
                194 => 0xD000_D000,
                211 => 0xF000_F800,
                305 => 0xF800_F800,
                _ => panic!("unpinned T9 index {i}"),
            }
        }
        fn t3(i: usize) -> u32 {
            match i {
                0 => 0x2C82_1871,
                0x33 => 0x4603_B0A4,
                0x44 => 0x4E84_38B5,
                0x7F => 0x6C06_10F0,
                _ => panic!("unpinned T3 index {i}"),
            }
        }
        fn t5(i: usize) -> u32 {
            match i {
                0 => 0x0000_B18F,
                0x55 => 0x000F_C826,
                0x7F => 0x000F_5071,
                _ => panic!("unpinned T5 index {i}"),
            }
        }
        fn t7(i: usize) -> u32 {
            match i {
                0 => 0xD381_6800,
                0x66 => 0x1B0F_2800,
                0x7F => 0x2C8E_9800,
                _ => panic!("unpinned T7 index {i}"),
            }
        }
        fn blend(a: u32, b: u32) -> (u32, u32, u32, u32, u32) {
            let v6 = a.wrapping_add(b);
            let v7 = (v6 >> 1) & R624HO_5608A6_MASK;
            let b0 = (v7 & 0xFF) as usize;
            let b1 = ((v7 >> 8) & 0xFF) as usize;
            let b2 = ((v7 >> 16) & 0xFF) as usize;
            let b3 = (v7 >> 24) as usize;
            let v9 = t5(b1).wrapping_add(t7(b0));
            let v10 = v9.wrapping_add(t3(b3));
            let v11 = v9.wrapping_add(t3(b2));
            let o0 = t8(((v10 >> 11) & 0x1FF) as usize)
                .wrapping_add(t9((v10 >> 23) as usize))
                .wrapping_add(t0((v10 & 0x1FF) as usize));
            let o1 = t0((v11 & 0x1FF) as usize)
                .wrapping_add(t9((v11 >> 23) as usize))
                .wrapping_add(t8(((v11 >> 11) & 0x1FF) as usize));
            (v7, v10, v11, o0, o1)
        }
        assert_eq!(
            blend(0, 0),
            (0, 0x0004_3200, 0x0004_3200, 0x0420_0440, 0x0420_0440)
        );
        assert_eq!(
            blend(0x1122_3344, 0x5566_7788),
            (
                0x3344_5566,
                0x6122_A0CA,
                0x69A3_28DB,
                0xD116_D136,
                0xF23A_FA3B
            )
        );
        assert_eq!(
            blend(0xFFFF_FFFF, 0xFFFF_FFFF),
            (
                0x7F7F_7F7F,
                0x98A3_F961,
                0x98A3_F961,
                0xFBDF_FBDF,
                0xFBDF_FBDF
            )
        );
        // The 0x11223344 vector uses the pinned T5/T7/T3 entries.
        assert_eq!(t5(0x55), 0x000F_C826);
        assert_eq!(t7(0x66), 0x1B0F_2800);
        assert_eq!(t3(0x33), 0x4603_B0A4);
        assert_eq!(t3(0x44), 0x4E84_38B5);

        // Loop: count from a3, write two dwords per iteration, return last o1.
        let run = |a3: u32, pairs: &[(u32, u32)], log: &mut Vec<u32>| -> u32 {
            let mut count = a3;
            let mut idx = 0usize;
            let mut last = 0;
            loop {
                let (a, b) = pairs[idx];
                idx += 1;
                let (_, _, _, o0, o1) = blend(a, b);
                log.push(o0);
                log.push(o1);
                last = o1;
                count = count.wrapping_sub(1);
                if count == 0 {
                    break;
                }
            }
            last
        };
        let mut writes = Vec::new();
        let last = run(2, &[(0, 0), (0x1122_3344, 0x5566_7788)], &mut writes);
        assert_eq!(last, 0xF23A_FA3B);
        assert_eq!(
            writes,
            vec![0x0420_0440, 0x0420_0440, 0xD116_D136, 0xF23A_FA3B]
        );
        assert_eq!(
            run(1, &[(0xFFFF_FFFF, 0xFFFF_FFFF)], &mut Vec::new()),
            0xFBDF_FBDF
        );
    }

    // ------------------------------------------------------------------
    // sub_4CD850
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_4cd850_billboard_transform_tail() {
        assert_pin(10);
        assert_eq!(R624HO_EAS[10], 0x004C_D850);
        assert_eq!(R624HO_SIZES[10], 221);
        assert_eq!(R624HO_4CD850_COUNT, 169);
        assert_eq!(R624HO_4CD850_A6_BITS, 0x342F_4D35);
        assert_eq!(R624HO_4CD850_A7_BITS, 0x3F56_A830);
        assert_eq!(R624HO_4CD850_FLT_8598_DUMP, [0; 7]);
        assert_eq!(R624HO_4CD850_FLAG_8580_DUMP, [1; 7]);
        assert_eq!(R624HO_4CD850_FLAG_8590_DUMP, [1; 7]);
        assert_eq!(R624HO_4CD850_SRC_VA, 0x007C_9354);
        assert_eq!(R624HO_4CD850_SRC2_VA, 0x007C_8B68);
        assert_eq!(R624HO_4CD850_OUT_VA, 0x007C_9B40);
        assert_eq!(R624HO_4CD850_MATRIX_OFF, 0x44);
        assert_eq!(R624HO_4CD850_OUT_VA - R624HO_4CD850_SRC_VA, 0x7EC);

        let a6 = f32::from_bits(R624HO_4CD850_A6_BITS);
        let a7 = f32::from_bits(R624HO_4CD850_A7_BITS);
        assert_eq!(a6, 1.6326233e-7);
        assert_eq!(a7, 0.83850384);
        let tail = |src: [u32; 3]| -> (u32, u32, u32) {
            (
                src[2],
                (f32::from_bits(src[0]) + a6).to_bits(),
                (f32::from_bits(src[1]) + a7).to_bits(),
            )
        };
        assert_eq!(tail(R624HO_4CD850_SAMPLE0_SRC), R624HO_4CD850_SAMPLE0_OUT);
        assert_eq!(tail(R624HO_4CD850_SAMPLE1_SRC), R624HO_4CD850_SAMPLE1_OUT);
        assert_eq!(
            tail(R624HO_4CD850_SAMPLE168_SRC),
            R624HO_4CD850_SAMPLE168_OUT
        );
        assert_eq!(R624HO_4CD850_SAMPLE168_OUT.1, 12.0f32.to_bits());

        // q = -(a1[3]) * (a1[20], a1[21], a1[22]) (the middle matrix column).
        let q = |a: &[f32; 26]| -> [f32; 3] {
            let s = -a[3];
            [s * a[20], s * a[21], s * a[22]]
        };
        let mut a = [0.0f32; 26];
        a[3] = 2.0;
        a[20] = 1.5;
        a[21] = -2.0;
        a[22] = 0.25;
        assert_eq!(q(&a), [-3.0, 4.0, -0.5]);
        assert_eq!(q(&a)[0].to_bits(), (-3.0f32).to_bits());
        assert_eq!(q(&a)[1].to_bits(), 4.0f32.to_bits());
        assert_eq!(q(&a)[2].to_bits(), (-0.5f32).to_bits());

        // Loop writes 32-byte records for indices 0..=a2-1 and returns the
        // last record pointer (a2 == 0 returns sub_454100's result).
        let model = |a2: u32, a5: u32, a3: u32| -> (u32, u32) {
            let mut v14 = a2;
            let mut out = a5;
            let mut src = a3;
            let mut last = a5;
            let mut calls = 0u32;
            if v14 == 0 {
                return (a5, 0);
            }
            // sub_454100(a2, a4, q, a1+17, a5) fills the whole array.
            calls += 1;
            loop {
                v14 = v14.wrapping_sub(1);
                if v14 == u32::MAX {
                    break;
                }
                last = out;
                let _ = src;
                src += 12;
                out += 32;
                calls += 1;
            }
            (last, calls)
        };
        let (last, calls) = model(3, 0x1000, 0x2000);
        assert_eq!(last, 0x1040);
        assert_eq!(calls, 4);
        assert_eq!(model(0, 0x1000, 0x2000), (0x1000, 0));
    }

    // ------------------------------------------------------------------
    // sub_4F7160
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_4f7160_autoplay_registry_disable() {
        assert_pin(11);
        assert_eq!(R624HO_EAS[11], 0x004F_7160);
        assert_eq!(R624HO_SIZES[11], 221);
        assert_eq!(R624HO_4F7160_PROBE_DUMP, [127; 7]);
        assert_eq!(R624HO_4F7160_FLAG_DUMP, [0; 7]);
        assert_eq!(R624HO_4F7160_SUBKEY_VA, 0x0059_A6E4);
        assert_eq!(R624HO_4F7160_SUBKEY, "SOFTWARE\\Classes\\AudioCD\\shell");
        assert_eq!(R624HO_4F7160_VALUE_NAME_VA, 0x0059_A59D);
        assert_eq!(R624HO_4F7160_PLAY_VA, 0x0059_A59E);
        assert_eq!(R624HO_4F7160_PLAY, "play");
        assert_eq!(R624HO_4F7160_SET_NAME_VA, 0x0059_A5A4);
        assert_eq!(R624HO_4F7160_SET_DATA_VA, 0x0059_A5A3);
        assert_eq!(R624HO_4F7160_PLAY_VA - R624HO_4F7160_VALUE_NAME_VA, 1);
        assert_eq!(R624HO_4F7160_SET_NAME_VA - R624HO_4F7160_SET_DATA_VA, 1);
        assert_eq!(R624HO_4F7160_KEY, 0x8000_0002);
        assert_eq!(R624HO_4F7160_ACCESS, 0xF003F);
        assert_eq!(R624HO_4F7160_CB_DATA, 5);
        assert_eq!(R624HO_4F7160_REG_SZ, 1);

        let model = |open_ok: bool,
                     query_ok: bool,
                     data: &str,
                     log: &mut Vec<&'static str>|
         -> (i32, u32) {
            let mut flag = 1u32;
            if !open_ok {
                flag = 0;
                return (2, flag);
            }
            if !query_ok {
                flag = 0;
            } else if data == R624HO_4F7160_PLAY {
                log.push("RegSetValueExA:\"\":REG_SZ:0:1");
            } else {
                flag = 0;
            }
            log.push("RegFlushKey");
            log.push("RegCloseKey");
            (0, flag)
        };
        let mut log = Vec::new();
        assert_eq!(model(false, true, "play", &mut log), (2, 0));
        assert!(log.is_empty());
        log.clear();
        assert_eq!(model(true, false, "play", &mut log), (0, 0));
        assert_eq!(log, vec!["RegFlushKey", "RegCloseKey"]);
        log.clear();
        assert_eq!(model(true, true, "play", &mut log), (0, 1));
        assert_eq!(
            log,
            vec![
                "RegSetValueExA:\"\":REG_SZ:0:1",
                "RegFlushKey",
                "RegCloseKey"
            ]
        );
        log.clear();
        assert_eq!(model(true, true, "stop", &mut log), (0, 0));
        assert!(!log.iter().any(|s| s.starts_with("RegSetValueExA")));
    }

    // ------------------------------------------------------------------
    // sub_55D160
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_55d160_pipe_split_and_parse() {
        assert_pin(12);
        assert_eq!(R624HO_EAS[12], 0x0055_D160);
        assert_eq!(R624HO_SIZES[12], 221);
        assert_eq!(R624HO_55D160_DELIM, b'|');
        assert_eq!(R624HO_55D160_DELIM as u32, 124);
        assert_eq!(R624HO_55D160_BUF_BYTES, 264);
        assert_eq!(R624HO_55D160_BUF_BYTES / 4, 66);
        assert_eq!(R624HO_55D160_FRAME, 0x118);
        assert_eq!(R624HO_55D160_OBJ_VA, 0x009E_DAF8);
        assert_eq!(R624HO_55D160_CB, 0x0055_CE20);

        let model = |input: &[u8],
                     a3: bool,
                     parse_rc: u32,
                     parsed_out: u32,
                     log: &mut Vec<(&'static str, u32)>|
         -> (u32, Vec<u8>, Option<usize>) {
            let mut buf = vec![0u8; R624HO_55D160_BUF_BYTES];
            let mut v10 = 0u32;
            let mut v11 = 0u32;
            let mut v9 = None;
            let mut i = 0usize;
            while i < input.len() && input[i] != 0 && input[i] != R624HO_55D160_DELIM {
                i += 1;
            }
            let found = i < input.len() && input[i] == R624HO_55D160_DELIM;
            if found {
                buf[..i].copy_from_slice(&input[..i]);
                v9 = Some(i + 1);
            } else {
                log.push(("566F90", 0));
                v11 = parse_rc;
                v10 = parsed_out;
                buf[0] = 0;
            }
            if a3 && v11 == 0 {
                log.push(("56E5E0", R624HO_55D160_OBJ_VA));
                log.push(("56E5E0:cb", R624HO_55D160_CB));
            }
            (v10, buf, v9)
        };
        let mut log = Vec::new();
        let (rc, buf, v9) = model(b"abc|def", true, 99, 77, &mut log);
        assert_eq!(rc, 0);
        assert_eq!(&buf[..3], b"abc");
        assert_eq!(buf[3], 0);
        assert_eq!(v9, Some(4));
        assert_eq!(
            log,
            vec![("56E5E0", 0x009E_DAF8), ("56E5E0:cb", 0x0055_CE20)]
        );
        // a3 == 0 suppresses dispatch even when parsing succeeded
        log.clear();
        let (rc, _, v9) = model(b"abc|def", false, 0, 0, &mut log);
        assert_eq!(rc, 0);
        assert_eq!(v9, Some(4));
        assert!(log.is_empty());
        // leading delimiter -> empty prefix, rest starts at index 1
        log.clear();
        let (_, buf, v9) = model(b"|x", true, 0, 0, &mut log);
        assert_eq!(buf[0], 0);
        assert_eq!(v9, Some(1));
        // no delimiter -> sub_566F90 called; non-zero status suppresses dispatch
        log.clear();
        let (rc, buf, v9) = model(b"abc", true, 7, 0x1234, &mut log);
        assert_eq!(rc, 0x1234);
        assert_eq!(buf[0], 0);
        assert_eq!(v9, None);
        assert_eq!(log, vec![("566F90", 0)]);
        // no delimiter, status 0 -> dispatch with the empty buffer
        log.clear();
        let (rc, _, v9) = model(b"abc", true, 0, 0x55, &mut log);
        assert_eq!(rc, 0x55);
        assert_eq!(v9, None);
        assert_eq!(
            log,
            vec![
                ("566F90", 0),
                ("56E5E0", 0x009E_DAF8),
                ("56E5E0:cb", 0x0055_CE20)
            ]
        );
        // a3 == 0 with no delimiter still calls sub_566F90 but not dispatch
        log.clear();
        let (rc, _, _) = model(b"abc", false, 0, 0x66, &mut log);
        assert_eq!(rc, 0x66);
        assert_eq!(log, vec![("566F90", 0)]);
    }

    // ------------------------------------------------------------------
    // sub_42E5A0
    // ------------------------------------------------------------------
    #[test]
    fn r624ho_42e5a0_driver_profile_bytes() {
        assert_pin(13);
        assert_eq!(R624HO_EAS[13], 0x0042_E5A0);
        assert_eq!(R624HO_SIZES[13], 222);
        assert_eq!(R624HO_42E5A0_MODE_DUMP, [0; 7]);
        assert_eq!(R624HO_42E5A0_TABLE_BASE[0], 0x05C3_702C);
        assert_eq!(R624HO_42E5A0_TABLE_BASE[5], 0);
        assert_eq!(R624HO_42E5A0_TABLE_BASE[6], 0x0322_702C);
        assert_eq!(R624HO_42E5A0_STRIDE, 84);
        assert_eq!(R624HO_42E5A0_OFF_LO, 82);
        assert_eq!(R624HO_42E5A0_OFF_HI, 83);

        // pairfinal table bytes at base 0x05C3702C, offset 84*v2+82/83.
        fn pair(v2: i32) -> (u8, u8) {
            match v2 {
                0 => (0, 0),
                652 => (1, 1),
                1229 => (89, 195),
                1231 => (210, 1),
                1339 => (210, 1),
                2000 => (255, 255),
                _ => panic!("unpinned driver id {v2}"),
            }
        }
        let model = |mode: u32, v2: i32, v3: i32, b: (u8, u8)| -> u8 {
            if mode == 12 && (652..=696).contains(&v2) {
                return if v3 > 7 { b.1 } else { b.0 };
            }
            if (mode == 12 && (1229..=1264).contains(&v2))
                || (mode == 16 && (1339..=1371).contains(&v2))
            {
                return if v3 > 5 { b.1 } else { b.0 };
            }
            if b.0 > b.1 {
                b.0
            } else {
                b.1
            }
        };
        assert_eq!(model(0, 0, 0, pair(0)), 0);
        assert_eq!(model(0, 2000, 0, pair(2000)), 255);
        // mode 0 in all seven dumps: the max of bytes 82 and 83
        assert_eq!(model(0, 1229, 0, pair(1229)), 195);
        assert_eq!(model(0, 1231, 0, pair(1231)), 210);
        // mode 12, first range 652..=696: threshold is v3 > 7
        assert_eq!(model(12, 652, 7, pair(652)), 1);
        assert_eq!(model(12, 652, 8, pair(652)), 1);
        // mode 12, second range 1229..=1264: threshold is v3 > 5
        assert_eq!(model(12, 1229, 5, pair(1229)), 89);
        assert_eq!(model(12, 1229, 6, pair(1229)), 195);
        assert_eq!(model(12, 1231, 5, pair(1231)), 210);
        assert_eq!(model(12, 1231, 6, pair(1231)), 1);
        // mode 16, range 1339..=1371
        assert_eq!(model(16, 1339, 5, pair(1339)), 210);
        assert_eq!(model(16, 1339, 6, pair(1339)), 1);
        // mode 16 does not match 1229; mode 12 does not match 1339
        assert_eq!(model(16, 1229, 6, pair(1229)), 195);
        assert_eq!(model(12, 1339, 6, pair(1339)), 210);
        // outside ranges -> max
        assert_eq!(model(12, 697, 9, pair(652)), 1);
    }
}
