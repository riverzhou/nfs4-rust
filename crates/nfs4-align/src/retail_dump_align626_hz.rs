//! Round 626 Batch HZ -- dump-numeric alignment of 26 functions (88..92 B, T1).
//!
//! Evidence is limited to the decompiled bodies (`re/decompiled/all/<EA>_<name>.c`)
//! plus the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`;
//! never raw VA indexing). All 26 bodies are byte-identical in 7/7 dumps.
//! Every target has `callers=0`, so the models below are driven by dumped
//! globals/immediates and synthetic inputs; external callees are opaque closures.
//!
//! Groups:
//! * 8 x 88 B TAPI lazy thunks (`58A559..58BB48`) that resolve a named export
//!   once into a global slot and cache `-1` on failure.
//! * 4 x 88 B: `4AF3F0` teardown, `5055B0` handler chain, `55A31D` ctor vptr,
//!   `56B580` nibble pack.
//! * 14 x 89..92 B misc bodies (`487AA0..576AD0`).
//!
//! Runtime patch note: `sub_487AA0` is the only target whose dumped bytes differ
//! from the on-disk image. Both 7-byte `cmp dword ptr [0x8287CC], 0` sequences
//! (0x487AB2 and 0x487AD1) are replaced in all 7 dumps by `EB 10` + 5 x NOP, so
//! the runtime body sets then unconditionally clears the flag bits; the two
//! `0x8287CC && 0x7C3D48` guards seen in the decompiled C are gone.

#![allow(dead_code)]

pub const R626HZ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R626HZ_NAMES: [&str; 26] = [
    "sub_4AF3F0",
    "sub_5055B0",
    "sub_55A31D",
    "sub_56B580",
    "sub_58A559",
    "sub_58A5B1",
    "sub_58A609",
    "sub_58A661",
    "sub_58A6B9",
    "sub_58A711",
    "sub_58BAF0",
    "sub_58BB48",
    "sub_487AA0",
    "sub_4A8020",
    "sub_52E540",
    "sub_574C70",
    "sub_4BFD60",
    "sub_513BF0",
    "sub_54E720",
    "sub_570310",
    "sub_497A60",
    "sub_4B32C0",
    "sub_56DA50",
    "sub_4B2FA0",
    "sub_546A40",
    "sub_576AD0",
];

pub const R626HZ_EAS: [u32; 26] = [
    0x004AF3F0, 0x005055B0, 0x0055A31D, 0x0056B580, 0x0058A559, 0x0058A5B1, 0x0058A609, 0x0058A661,
    0x0058A6B9, 0x0058A711, 0x0058BAF0, 0x0058BB48, 0x00487AA0, 0x004A8020, 0x0052E540, 0x00574C70,
    0x004BFD60, 0x00513BF0, 0x0054E720, 0x00570310, 0x00497A60, 0x004B32C0, 0x0056DA50, 0x004B2FA0,
    0x00546A40, 0x00576AD0,
];

pub const R626HZ_SIZES: [u16; 26] = [
    88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 89, 89, 89, 89, 90, 90, 90, 90, 91, 91, 91, 92,
    92, 92,
];

pub const R626HZ_CODE_SHA256: [&str; 26] = [
    "5070684028f5f336b4a6ba05f1978d163ceb28dc59576d9495a223414608b65e",
    "c959ab3f8df85a867d6db071bee2d5efb9626696d37a7d8762b9ced347af438f",
    "ad6f5f60d151cf666572a5266e1ebc1ef4c50032f30b2cf581d572bb8bd55133",
    "c1f7c3543759570ae965a0581ad66b95fab70df4d08cb10597ec5239660ab996",
    "9692c4af238efa92405d07f05946180eafcc9d6f23e409d4ee76b4f427b957b5",
    "54f6f1d175ef2b637e556794ff13666c4055d53c057286d2cfc571b511f02b66",
    "13fc34b4a60aa31ca16a224b4f1acdee3d34608afaedaeda9c545018807b7a03",
    "55ec518901f16aa33ce083953555a3b18537a3b3f0e682ffae0a62079c25f4ad",
    "7d541452cf2ae67c56a1a3572d7862745d6b97c805c85c763f78e9f0b9919692",
    "574f06768e5f8221b1a9321ff697e0359ef6cb17e06fe0af4fb78f7af9b151e5",
    "9129d065e5caca111b2249de9ed7acfa4b0d8df07e5bfd7bfcf4197c54613c2f",
    "ba7db842ed21d0752b91282ad3f883cdb955ece1d6f737244c7b64d92ee547ba",
    "54d38354912c7f2d86eb573feb82abd98507f5d3c190129a0d2ffae942b0a7df",
    "4312a9fda01c40ee71b9a563a31ec9e1e966e83a1940e3e3858994ac898d6774",
    "1ef7d4a4893a65c5cc57d1e3b91fdd558343644cad13f75c30c924924e500221",
    "5c9f67f126f8f2dd288838b374187e086b72549f0a44914feb351546428d5a84",
    "a9b662b264810440bd9da594e82d3ca2e158e167a298afb940139eb28f689a8e",
    "c0789e3665e5e8d413965e102563b68107c6c76caea9ff788810401416bbe247",
    "e3ecfcc14a9dbdc1d1d27ae47bbf0b912ead1a0f29fec7f65f24328672148858",
    "4e6f243bbaae837655c40304cfa0a2eac7967cb1646ee778313d8507752d1a79",
    "9736a821b5a7482ea81d4b7b6ca640970880901ef23b00f8efec43624b019601",
    "37c95d54437776a411331f26576683cd8403bf49e1bd6e631acf2a751c8a36e8",
    "5306e6f1ae748cba2a3c4fef9f704a602fb25364b525dca894d3332c1e03d802",
    "13e6e6a591bd77f915d3d5208a3a55bcbf9e38eb16e7b17f4d15c65df246efcf",
    "37be552e9cb5d428a4206e7abb1a122be1c30e85b562a65e779aed45a7804bcc",
    "2a0044a7bfc546272d7102581cd8f1d79caa38b078572c59f510380e5fa2d330",
];

pub const R626HZ_CODE_FNV64: [u64; 26] = [
    0xCE07A332A54296CA,
    0xB9D8A441EDEB9878,
    0x86570C072AFEF828,
    0xD1A7E5988C90F0EA,
    0x028D3267E977D795,
    0xC51ED268A44E455D,
    0x83F019A6C5F19F44,
    0xF3B2E1BAC0BDD1D8,
    0x0CDFAE42703F68F0,
    0xBA35CF9778981B5F,
    0x13978210C9C8597E,
    0x304BF409CA5F546E,
    0xC38D49C0E95DE783,
    0xB53581B1917852DB,
    0x60FAED5C9134DD15,
    0xD033CB1B28C5E91A,
    0xA7B59A2E5682B58B,
    0xC088F5DE52AD82A0,
    0x66F6BCCD6A0B88D8,
    0xA5F8B72719775A58,
    0xA51F4A25D7BD06F7,
    0x38B6042E6404AF97,
    0xEF3C3C9E602ACB53,
    0x7331D72670B794A9,
    0xBEF0706DB6A05DE0,
    0x01D398203A40EC9E,
];

pub const R626HZ_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// 8 x 88 B TAPI lazy thunks: slot, export name string, resolver 0x589CF8.
// All slots are 0 in all seven dumps; the resolver is only called when empty.
// ---------------------------------------------------------------------------
pub const R626HZ_THUNK_NAMES: [&str; 8] = [
    "lineForward",
    "lineForwardA",
    "lineForwardW",
    "lineGatherDigits",
    "lineGatherDigitsA",
    "lineGatherDigitsW",
    "lineInitializeExA",
    "lineInitializeExW",
];

pub const R626HZ_THUNK_GLOBALS: [u32; 8] = [
    0x005C_ABB8,
    0x005C_ABBC,
    0x005C_ABC0,
    0x005C_ABC4,
    0x005C_ABC8,
    0x005C_ABCC,
    0x005C_ACD4,
    0x005C_ACD8,
];

pub const R626HZ_THUNK_STRING_PTRS: [u32; 8] = [
    0x005C_993C,
    0x005C_9948,
    0x005C_9958,
    0x005C_9968,
    0x005C_997C,
    0x005C_9990,
    0x005C_9E8C,
    0x005C_9EA0,
];

pub const R626HZ_THUNK_ERROR: u32 = 0x8000_0049;
pub const R626HZ_THUNK_RESOLVER: u32 = 0x0058_9CF8;
/// All eight slots are zero in all seven dumps.
pub const R626HZ_THUNK_GLOBAL_DUMP: [[u32; 7]; 8] = [[0; 7]; 8];

// ---------------------------------------------------------------------------
// sub_4AF3F0: teardown field a1[35] via 0x545B30, zero a1[24..25] and 0x68C620.
// ---------------------------------------------------------------------------
pub const R626HZ_4AF3F0_GLOBAL: u32 = 0x0068_C620;
pub const R626HZ_4AF3F0_GLOBAL_DUMP: [u32; 7] = [0; 7];
pub const R626HZ_4AF3F0_FIELD_TEARDOWN: usize = 35; // +0x8C
pub const R626HZ_4AF3F0_FIELD_A: usize = 24; // +0x60
pub const R626HZ_4AF3F0_FIELD_B: usize = 25; // +0x64
pub const R626HZ_4AF3F0_CALL: u32 = 0x0054_5B30;

// ---------------------------------------------------------------------------
// sub_5055B0: install vtable[0] at +0x2C, register vtable[1..] via 0x4EBC00.
// ---------------------------------------------------------------------------
pub const R626HZ_5055B0_TABLE: u32 = 0x005B_EB50;
pub const R626HZ_5055B0_ENTRIES: [u32; 4] = [0x005B_E958, 0x005B_E9C8, 0x005B_EA70, 0x005B_EAE0];
pub const R626HZ_5055B0_ENTRIES_DUMP: [[u32; 7]; 4] = [
    [0x005B_E958; 7],
    [0x005B_E9C8; 7],
    [0x005B_EA70; 7],
    [0x005B_EAE0; 7],
];
pub const R626HZ_5055B0_NULL_INDEX: usize = 4;
pub const R626HZ_5055B0_SLOT: usize = 44; // +0x2C
pub const R626HZ_5055B0_CALL: u32 = 0x004E_BC00;

// ---------------------------------------------------------------------------
// sub_55A31D: exception-string ctor 0x5727D4 then vptr word 25 = 0x5AB9F4.
// ---------------------------------------------------------------------------
pub const R626HZ_55A31D_VTABLE: u32 = 0x005A_B9F4;
pub const R626HZ_55A31D_VTABLE_ENTRIES: [u32; 2] = [0x0055_A375, 0x0055_A3FC];
pub const R626HZ_55A31D_VTABLE_DUMP: [[u32; 2]; 7] = [[0x0055_A375, 0x0055_A3FC]; 7];
pub const R626HZ_55A31D_VPTR_WORD: usize = 25; // +0x64
pub const R626HZ_55A31D_CTOR: u32 = 0x0057_27D4;

// ---------------------------------------------------------------------------
// sub_56B580: pack low nibbles of src into consecutive nibbles of dst.
// ---------------------------------------------------------------------------
pub const R626HZ_56B580_MASK_LOW: u8 = 0x0F;
pub const R626HZ_56B580_MASK_HIGH: u8 = 0xF0;
pub const R626HZ_56B580_SHIFT: u32 = 4;

// ---------------------------------------------------------------------------
// sub_487AA0: runtime-patched flag update on two dumped objects.
// ---------------------------------------------------------------------------
pub const R626HZ_487AA0_OBJ_A: u32 = 0x005B_79C0;
pub const R626HZ_487AA0_OBJ_B: u32 = 0x005B_79DC;
pub const R626HZ_487AA0_COND_A: u32 = 0x0082_87CC;
pub const R626HZ_487AA0_COND_B: u32 = 0x007C_3D48;
pub const R626HZ_487AA0_PTR_A_DUMP: [u32; 7] = [0x006C_F994; 7];
pub const R626HZ_487AA0_PTR_B_DUMP: [u32; 7] = [0x006C_FAAC; 7];
pub const R626HZ_487AA0_COND_A_DUMP: [u32; 7] = [1; 7];
pub const R626HZ_487AA0_COND_B_DUMP: [u32; 7] = [1; 7];
pub const R626HZ_487AA0_FLAG_A_DUMP: [u8; 7] = [0x40; 7];
pub const R626HZ_487AA0_FLAG_B_DUMP: [u8; 7] = [0x00; 7];
pub const R626HZ_487AA0_OR_A: u8 = 0x01;
pub const R626HZ_487AA0_OR_B: u8 = 0x81;
pub const R626HZ_487AA0_AND_A: u8 = 0xFE;
pub const R626HZ_487AA0_AND_B: u8 = 0x7E;
pub const R626HZ_487AA0_PATCH_SITES: [u32; 2] = [0x0048_7AB2, 0x0048_7AD1];
pub const R626HZ_487AA0_PATCH_OP: [u8; 2] = [0xEB, 0x10];
pub const R626HZ_487AA0_PATCH_TAIL_NOP: u8 = 0x90;
pub const R626HZ_487AA0_DISK_CMP_OP: [u8; 2] = [0x83, 0x3D];

// ---------------------------------------------------------------------------
// sub_4A8020: query dword_7414C8 via 0x535480 into two words, copy fields.
// ---------------------------------------------------------------------------
pub const R626HZ_4A8020_GLOBAL: u32 = 0x0074_14C8;
pub const R626HZ_4A8020_GLOBAL_DUMP: [u32; 7] = [0; 7];
pub const R626HZ_4A8020_QUERY: u32 = 0x0053_5480;
pub const R626HZ_4A8020_SRC_A: usize = 6; // +0x0C
pub const R626HZ_4A8020_SRC_B: usize = 7; // +0x0E
pub const R626HZ_4A8020_DST_A: usize = 20; // +0x28
pub const R626HZ_4A8020_DST_B: usize = 19; // +0x26
pub const R626HZ_4A8020_DST_LO: usize = 21; // +0x2A
pub const R626HZ_4A8020_DST_HI: usize = 22; // +0x2C

// ---------------------------------------------------------------------------
// sub_52E540: parse stream request; on error log "STREAM_requeststate ...".
// ---------------------------------------------------------------------------
pub const R626HZ_52E540_PARSE: u32 = 0x0052_C700;
pub const R626HZ_52E540_LOOKUP: u32 = 0x0052_C980;
pub const R626HZ_52E540_LOG: u32 = 0x0040_10E0;
pub const R626HZ_52E540_LOG_STRING: u32 = 0x0059_F704;
/// First dword at 0x59F704 is `STRE` = 0x45525453 in all seven dumps.
pub const R626HZ_52E540_LOG_HEAD_DUMP: [u32; 7] = [0x4552_5453; 7];
pub const R626HZ_52E540_LOG_TEXT: &[u8] = b"STREAM_requeststate - invalid stream handle\n";

// ---------------------------------------------------------------------------
// sub_574C70: try 0x5751A0, step 0x574EE0(arg 2*0x5C397C), one retry with
// 0x5AAEB0 ("ATE1Q0X4"); returns -2 when a try fails.
// ---------------------------------------------------------------------------
pub const R626HZ_574C70_TRY: u32 = 0x0057_51A0;
pub const R626HZ_574C70_STEP: u32 = 0x0057_4EE0;
pub const R626HZ_574C70_GLOBAL: u32 = 0x005C_397C;
pub const R626HZ_574C70_GLOBAL_DUMP: [u32; 7] = [128; 7];
pub const R626HZ_574C70_STEP_ARG: u32 = 256; // 2 * 128
pub const R626HZ_574C70_RETRY_ARG: u32 = 0x005A_AEB0;
pub const R626HZ_574C70_RETRY_TEXT: &[u8] = b"ATE1Q0X4\0";
pub const R626HZ_574C70_FAIL: i32 = -2;

// ---------------------------------------------------------------------------
// sub_4BFD60: index 0x741CC4 == -1 in all dumps -> early return, no table read.
// ---------------------------------------------------------------------------
pub const R626HZ_4BFD60_INDEX: u32 = 0x0074_1CC4;
pub const R626HZ_4BFD60_INDEX_DUMP: [u32; 7] = [u32::MAX; 7];
pub const R626HZ_4BFD60_TABLE: u32 = 0x0074_1CD4;
pub const R626HZ_4BFD60_STR_TABLE: u32 = 0x007C_3E88;
pub const R626HZ_4BFD60_STRIDE: u32 = 136; // idx*17*8
pub const R626HZ_4BFD60_STR_OFFSET: u32 = 4;
pub const R626HZ_4BFD60_NEEDLE: u32 = 0x0059_8BDA;
pub const R626HZ_4BFD60_NEEDLE_TEXT: &[u8] = b"Microsoft\0";
pub const R626HZ_4BFD60_PREP: u32 = 0x004B_FE20;
pub const R626HZ_4BFD60_FIND: u32 = 0x0054_C3D0;
pub const R626HZ_4BFD60_FALLBACK: u32 = 0x0046_E960;

// ---------------------------------------------------------------------------
// sub_513BF0: if state 0x5179C0()==0 restore(-99) via 0x517680; else clear
// 5696-byte buffer, word0=2, word1414=0, register 0x513E80, submit 0x466E10.
// ---------------------------------------------------------------------------
pub const R626HZ_513BF0_STATE: u32 = 0x0051_79C0;
pub const R626HZ_513BF0_RESTORE: u32 = 0x0051_7680;
pub const R626HZ_513BF0_FAIL_ARG: i32 = -99; // 0xFFFFFF9D
pub const R626HZ_513BF0_CLEAR: u32 = 0x0054_7C8C;
pub const R626HZ_513BF0_BUFFER_BYTES: u32 = 5696; // 0x1640
pub const R626HZ_513BF0_BUFFER_DWORDS: usize = 1424;
pub const R626HZ_513BF0_WORD0: u32 = 2;
pub const R626HZ_513BF0_WORD1414: usize = 1414; // offset 0x1618
pub const R626HZ_513BF0_REGISTER: u32 = 0x0048_20C0;
pub const R626HZ_513BF0_CALLBACK: u32 = 0x0051_3E80;
pub const R626HZ_513BF0_SUBMIT: u32 = 0x0046_6E10;

// ---------------------------------------------------------------------------
// sub_54E720: if a1!=0 && a2==hWnd (0x9EDAA8): call 0x55CAA0 with flags from
// a4 low byte, eax=lo16(a5), edx=hi16(a5), ecx=0; always return 0.
// ---------------------------------------------------------------------------
pub const R626HZ_54E720_HWND_ADDR: u32 = 0x009E_DAA8;
pub const R626HZ_54E720_HWND_DUMP: [u32; 7] = [
    0x0026_0594,
    0x00ED_0200,
    0x004F_068A,
    0x08F1_05FE,
    0x03AE_074C,
    0x0270_0CEE,
    0x0CEB_0750,
];
pub const R626HZ_54E720_CALL: u32 = 0x0055_CAA0;

// ---------------------------------------------------------------------------
// sub_570310: walk list at +0xA8 with 0x56E3A0, apply 0x56DF30 to +0x70.
// ---------------------------------------------------------------------------
pub const R626HZ_570310_LIST_OFFSET: u32 = 0xA8;
pub const R626HZ_570310_OUT_OFFSET: u32 = 0x70;
pub const R626HZ_570310_NEXT: u32 = 0x0056_E3A0;
pub const R626HZ_570310_APPLY: u32 = 0x0056_DF30;
pub const R626HZ_570310_PRED: u32 = 0x0056_FC80;
pub const R626HZ_570310_RETURN: i32 = 1;

// ---------------------------------------------------------------------------
// sub_497A60: mode dispatch (3 -> flag 1, 0; !=1 -> flag 0, 0; 1 -> probe).
// ---------------------------------------------------------------------------
pub const R626HZ_497A60_PROBE: u32 = 0x0048_19F0;
pub const R626HZ_497A60_HANDLER: u32 = 0x0049_79C0;
pub const R626HZ_497A60_RET: i32 = 11;

// ---------------------------------------------------------------------------
// sub_4B32C0: cache dword_741BCC = load(sprintf("%s3dobj.fsh", prefix(11)), 16).
// ---------------------------------------------------------------------------
pub const R626HZ_4B32C0_CACHE: u32 = 0x0074_1BCC;
pub const R626HZ_4B32C0_CACHE_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0x067E_5070, 0];
pub const R626HZ_4B32C0_PREFIX_ARG: u32 = 11;
pub const R626HZ_4B32C0_PREFIX: u32 = 0x004F_C9D0;
pub const R626HZ_4B32C0_FMT: u32 = 0x0059_8732;
pub const R626HZ_4B32C0_FMT_TEXT: &[u8] = b"%s3dobj.fsh\0";
pub const R626HZ_4B32C0_FORMAT: u32 = 0x0054_5E80;
pub const R626HZ_4B32C0_LOAD: u32 = 0x0054_8540;
pub const R626HZ_4B32C0_LOAD_SIZE: u32 = 16;

// ---------------------------------------------------------------------------
// sub_56DA50: audio state dispatch. All seven dumps: flag=0, b8=0 -> return
// eax untouched (fall-through), level byte = 16.
// ---------------------------------------------------------------------------
pub const R626HZ_56DA50_FLAG: u32 = 0x005C_7150;
pub const R626HZ_56DA50_PTR: u32 = 0x005C_712C;
pub const R626HZ_56DA50_LEVEL: u32 = 0x005C_448C;
pub const R626HZ_56DA50_B8: u32 = 0x005C_70B8;
pub const R626HZ_56DA50_B4: u32 = 0x005C_70B4;
pub const R626HZ_56DA50_SRC: u32 = 0x005C_70D4;
pub const R626HZ_56DA50_CC: u32 = 0x005C_70CC;
pub const R626HZ_56DA50_FLAG_DUMP: [u32; 7] = [0; 7];
pub const R626HZ_56DA50_PTR_DUMP: [u32; 7] = [0; 7];
pub const R626HZ_56DA50_LEVEL_DUMP: [u8; 7] = [16; 7];
pub const R626HZ_56DA50_B8_DUMP: [u32; 7] = [0; 7];
pub const R626HZ_56DA50_B4_DUMP: [u32; 7] = [0; 7];
pub const R626HZ_56DA50_SRC_DUMP: [u32; 7] = [0; 7];
pub const R626HZ_56DA50_CC_DUMP: [u32; 7] = [0; 7];
pub const R626HZ_56DA50_COPY: u32 = 0x0054_8660;
pub const R626HZ_56DA50_LEN: u32 = 64;
pub const R626HZ_56DA50_POST: u32 = 0x0056_D6E0;
pub const R626HZ_56DA50_ALT: u32 = 0x0056_D8C0;

// ---------------------------------------------------------------------------
// sub_4B2FA0: copy words 6,7,44 into 20,19,21; word22 = (scale+5)*word45.
// ---------------------------------------------------------------------------
pub const R626HZ_4B2FA0_SCALE_GLOBAL: u32 = 0x0074_1A58;
pub const R626HZ_4B2FA0_SCALE_DUMP: [u16; 7] = [0; 7];
pub const R626HZ_4B2FA0_SRC_A: usize = 6;
pub const R626HZ_4B2FA0_SRC_B: usize = 7;
pub const R626HZ_4B2FA0_SRC_C: usize = 44;
pub const R626HZ_4B2FA0_SRC_D: usize = 45;
pub const R626HZ_4B2FA0_DST_A: usize = 20;
pub const R626HZ_4B2FA0_DST_B: usize = 19;
pub const R626HZ_4B2FA0_DST_C: usize = 21;
pub const R626HZ_4B2FA0_DST_D: usize = 22;
pub const R626HZ_4B2FA0_ADD: u16 = 5;

// ---------------------------------------------------------------------------
// sub_546A40: timeout = 1000*a2 / (dword_5C397C or 100); wait via 0x5464B0.
// ---------------------------------------------------------------------------
pub const R626HZ_546A40_DIVISOR: u32 = 0x005C_397C;
pub const R626HZ_546A40_DIVISOR_DUMP: [u32; 7] = [128; 7];
pub const R626HZ_546A40_DEFAULT_DIVISOR: u32 = 100;
pub const R626HZ_546A40_SCALE: u32 = 1000;
pub const R626HZ_546A40_WAIT: u32 = 0x0054_64B0;

// ---------------------------------------------------------------------------
// sub_576AD0: tick with countdown, callback, vtable probe, ctx counter.
// ---------------------------------------------------------------------------
pub const R626HZ_576AD0_CTX_FIELD: usize = 5; // a1[5] -> ctx
pub const R626HZ_576AD0_COUNT_FIELD: usize = 10; // a1[10] countdown
pub const R626HZ_576AD0_CB_FIELD: usize = 8; // a1[8] callback
pub const R626HZ_576AD0_CTX_COUNTER: usize = 8; // ctx[8]
pub const R626HZ_576AD0_CLEANUP: u32 = 0x0057_6660;
pub const R626HZ_576AD0_RELEASE: u32 = 0x0057_65F0;

#[cfg(test)]
mod tests {
    use super::*;

    const ARGS: [u32; 7] = [
        0x1111_0001,
        0x2222_0002,
        0x3333_0003,
        0x4444_0004,
        0x5555_0005,
        0x6666_0006,
        0x7777_0007,
    ];

    #[test]
    fn r626hz_code_pins_for_all_26() {
        assert_eq!(R626HZ_DUMPS.len(), 7);
        assert_eq!(R626HZ_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R626HZ_EAS[i],
                u32::from_str_radix(&R626HZ_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R626HZ_CODE_SHA256[i].len(), 64);
            assert!(R626HZ_CODE_SHA256[i].bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(R626HZ_CODE_SHA256[i]
                .bytes()
                .all(|b| !b.is_ascii_uppercase()));
            assert_ne!(R626HZ_CODE_FNV64[i], 0);
            assert!(R626HZ_CODE_SAME[i]);
            total += R626HZ_SIZES[i] as usize;
        }
        assert_eq!(total, 2321);
        assert_eq!(R626HZ_SIZES.iter().filter(|&&s| s == 88).count(), 12);
        assert_eq!(R626HZ_SIZES.iter().filter(|&&s| s == 89).count(), 4);
        assert_eq!(R626HZ_SIZES.iter().filter(|&&s| s == 90).count(), 4);
        assert_eq!(R626HZ_SIZES.iter().filter(|&&s| s == 91).count(), 3);
        assert_eq!(R626HZ_SIZES.iter().filter(|&&s| s == 92).count(), 3);
    }

    fn thunk_model(
        slot: &mut u32,
        name_ptr: u32,
        resolver: impl FnOnce(u32, &mut u32) -> i32,
        dispatch: impl FnOnce(u32, &[u32; 7]) -> i32,
    ) -> i32 {
        if *slot == 0 {
            let hr = resolver(name_ptr, slot);
            if hr != 0 {
                *slot = u32::MAX;
                return hr;
            }
        }
        if *slot == u32::MAX {
            return R626HZ_THUNK_ERROR as i32;
        }
        dispatch(*slot, &ARGS)
    }

    #[test]
    fn r626hz_tapi_thunks_resolve_cache_and_errors() {
        assert_eq!(R626HZ_THUNK_NAMES.len(), 8);
        assert_eq!(R626HZ_THUNK_GLOBALS.len(), 8);
        assert_eq!(R626HZ_THUNK_STRING_PTRS.len(), 8);
        assert!(R626HZ_THUNK_GLOBALS.windows(2).all(|w| w[0] < w[1]));
        assert!(R626HZ_THUNK_STRING_PTRS.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(
            R626HZ_THUNK_NAMES,
            [
                "lineForward",
                "lineForwardA",
                "lineForwardW",
                "lineGatherDigits",
                "lineGatherDigitsA",
                "lineGatherDigitsW",
                "lineInitializeExA",
                "lineInitializeExW"
            ]
        );
        assert_eq!(R626HZ_THUNK_ERROR, 0x8000_0049);
        assert_eq!(R626HZ_THUNK_ERROR as i32, -2_147_483_575);
        assert_eq!(R626HZ_THUNK_RESOLVER, 0x0058_9CF8);

        for i in 0..8 {
            assert_eq!(R626HZ_THUNK_GLOBAL_DUMP[i], [0; 7]);

            // Cached non-sentinel slot: resolver is skipped; all 7 args pass.
            let mut slot = 0x4000_0000u32 + i as u32 * 0x100;
            let expect = slot;
            let mut seen = (0u32, [0u32; 7]);
            let r = thunk_model(
                &mut slot,
                R626HZ_THUNK_STRING_PTRS[i],
                |_, _| panic!("cached slot must not resolve"),
                |ptr, args| {
                    seen = (ptr, *args);
                    0x5500 + i as i32
                },
            );
            assert_eq!(r, 0x5500 + i as i32);
            assert_eq!(seen, (expect, ARGS));
            assert_eq!(slot, expect);

            // Sentinel slot: straight to the error code, no call.
            let mut sentinel = u32::MAX;
            let r = thunk_model(
                &mut sentinel,
                R626HZ_THUNK_STRING_PTRS[i],
                |_, _| panic!("sentinel must not resolve"),
                |_, _| panic!("sentinel must not dispatch"),
            );
            assert_eq!(r, R626HZ_THUNK_ERROR as i32);
            assert_eq!(sentinel, u32::MAX);

            // Empty slot, resolver success: dispatch through the new pointer.
            let mut slot = 0u32;
            let mut resolver_seen = (0u32, 0u32);
            let resolved = 0x7000_0000u32 + i as u32;
            let r = thunk_model(
                &mut slot,
                R626HZ_THUNK_STRING_PTRS[i],
                |name, out| {
                    resolver_seen = (name, *out);
                    *out = resolved;
                    0
                },
                |ptr, args| {
                    assert_eq!(ptr, resolved);
                    assert_eq!(*args, ARGS);
                    0x6600 + i as i32
                },
            );
            assert_eq!(r, 0x6600 + i as i32);
            assert_eq!(resolver_seen, (R626HZ_THUNK_STRING_PTRS[i], 0));
            assert_eq!(slot, resolved);

            // A filled non-sentinel slot resolves: dispatch again, no resolver.
            let r = thunk_model(
                &mut slot,
                R626HZ_THUNK_STRING_PTRS[i],
                |_, _| panic!("filled slot must not resolve"),
                |ptr, args| {
                    assert_eq!(ptr, resolved);
                    assert_eq!(*args, ARGS);
                    0x6700 + i as i32
                },
            );
            assert_eq!(r, 0x6700 + i as i32);
            assert_eq!(slot, resolved);

            // Empty slot, resolver failure: store -1 and return HRESULT.
            let mut slot = 0u32;
            let hr = 0x8007_007Eu32 as i32;
            let r = thunk_model(
                &mut slot,
                R626HZ_THUNK_STRING_PTRS[i],
                |name, out| {
                    assert_eq!(name, R626HZ_THUNK_STRING_PTRS[i]);
                    assert_eq!(*out, 0);
                    hr
                },
                |_, _| panic!("resolver failure must not dispatch"),
            );
            assert_eq!(r, hr);
            assert_eq!(slot, u32::MAX);
        }
    }

    #[test]
    fn r626hz_4af3f0_teardown_resets_fields() {
        assert_eq!(R626HZ_4AF3F0_GLOBAL, 0x0068_C620);
        assert_eq!(R626HZ_4AF3F0_GLOBAL_DUMP, [0; 7]);
        assert_eq!(R626HZ_4AF3F0_FIELD_TEARDOWN * 4, 0x8C);
        assert_eq!(R626HZ_4AF3F0_FIELD_A * 4, 0x60);
        assert_eq!(R626HZ_4AF3F0_FIELD_B * 4, 0x64);
        assert_eq!(R626HZ_4AF3F0_CALL, 0x0054_5B30);

        fn model(
            a: &mut [u32; 36],
            global: &mut u32,
            a2: u32,
            teardown: &mut impl FnMut(u32, u32),
        ) -> usize {
            if a[35] != 0 {
                teardown(a[35], a2);
                a[35] = 0;
            }
            a[24] = 0;
            a[25] = 0;
            *global = 0;
            36
        }

        let mut a = [0u32; 36];
        a[35] = 0xABC;
        a[24] = 7;
        a[25] = 8;
        let mut global = 0x1234_5678;
        let mut calls = Vec::new();
        let ret = model(&mut a, &mut global, 0x99, &mut |v, a2| calls.push((v, a2)));
        assert_eq!(ret, 36);
        assert_eq!(calls, vec![(0xABC, 0x99)]);
        assert_eq!(a[35], 0);
        assert_eq!(a[24], 0);
        assert_eq!(a[25], 0);
        assert_eq!(global, 0);

        // Inactive field: no teardown call, fields still cleared.
        let mut a = [0u32; 36];
        a[24] = 5;
        a[25] = 6;
        let mut global = 9;
        let ret = model(&mut a, &mut global, 0x99, &mut |_, _| {
            panic!("no teardown when field is zero")
        });
        assert_eq!(ret, 36);
        assert_eq!(a[24], 0);
        assert_eq!(a[25], 0);
        assert_eq!(global, 0);
    }

    #[test]
    fn r626hz_5055b0_installs_handler_chain() {
        assert_eq!(R626HZ_5055B0_TABLE, 0x005B_EB50);
        assert_eq!(
            R626HZ_5055B0_ENTRIES,
            [0x005B_E958, 0x005B_E9C8, 0x005B_EA70, 0x005B_EAE0]
        );
        for (i, &entry) in R626HZ_5055B0_ENTRIES.iter().enumerate() {
            assert_eq!(R626HZ_5055B0_ENTRIES_DUMP[i], [entry; 7]);
        }
        assert_eq!(R626HZ_5055B0_NULL_INDEX, 4);
        assert_eq!(R626HZ_5055B0_SLOT, 0x2C);
        assert_eq!(R626HZ_5055B0_CALL, 0x004E_BC00);

        fn model(
            obj: &mut [u32; 16],
            table: &[u32],
            register: &mut impl FnMut(&mut [u32; 16], u32),
        ) -> i32 {
            obj[11] = table[0];
            let mut i = 1;
            while table[i] != 0 {
                register(obj, table[i]);
                i += 1;
            }
            obj[11] = table[0];
            0
        }

        // The dumped table is the four non-null entries followed by null at 4.
        let mut table = R626HZ_5055B0_ENTRIES.to_vec();
        table.push(0);
        assert_eq!(table[R626HZ_5055B0_NULL_INDEX], 0);
        let mut obj = [0u32; 16];
        let mut seen = Vec::new();
        let ret = model(&mut obj, &table, &mut |o, h| {
            seen.push(h);
            o[15] = h; // handler sees a live object
        });
        assert_eq!(ret, 0);
        assert_eq!(
            seen,
            vec![0x005B_E9C8, 0x005B_EA70, 0x005B_EAE0],
            "loop starts at i=1 and stops at the null terminator"
        );
        assert_eq!(obj[11], 0x005B_E958);
        assert_eq!(obj[15], 0x005B_EAE0);

        // Only vtable[0]: no callbacks, slot still installed.
        let mut obj = [0u32; 16];
        let ret = model(&mut obj, &[0x1111_2222, 0], &mut |_, _| {
            panic!("no handlers")
        });
        assert_eq!(ret, 0);
        assert_eq!(obj[11], 0x1111_2222);
    }

    #[test]
    fn r626hz_55a31d_sets_exception_string_vtable() {
        assert_eq!(R626HZ_55A31D_VTABLE, 0x005A_B9F4);
        assert_eq!(R626HZ_55A31D_VTABLE_ENTRIES, [0x0055_A375, 0x0055_A3FC]);
        for entry in R626HZ_55A31D_VTABLE_DUMP {
            assert_eq!(entry, R626HZ_55A31D_VTABLE_ENTRIES);
        }
        assert_eq!(R626HZ_55A31D_VPTR_WORD * 4, 0x64);
        assert_eq!(R626HZ_55A31D_CTOR, 0x0057_27D4);

        fn model(a: &mut [u32; 32], base: &mut impl FnMut(&mut [u32; 32])) {
            base(a);
            a[25] = R626HZ_55A31D_VTABLE;
        }

        let mut a = [0u32; 32];
        a[0] = 0xDEAD_BEEF;
        model(&mut a, &mut |o| {
            assert_eq!(o[0], 0xDEAD_BEEF);
            o[3] = 0x1111;
        });
        assert_eq!(a[25], 0x005A_B9F4);
        assert_eq!(a[3], 0x1111);
        assert_eq!(a[0], 0xDEAD_BEEF);
        assert_eq!(a[24], 0);
        assert_eq!(a[26], 0);
    }

    #[test]
    fn r626hz_56b580_packs_low_nibbles() {
        assert_eq!(R626HZ_56B580_MASK_LOW, 0x0F);
        assert_eq!(R626HZ_56B580_MASK_HIGH, 0xF0);
        assert_eq!(R626HZ_56B580_SHIFT, 4);

        fn model(dst: &mut [u8], src: &[u8], count: i32) -> i32 {
            let mut result: i32 = 0;
            if count > 0 {
                while result < count {
                    let i = result as usize;
                    let idx = i >> 1;
                    let nibble = src[i] & 0x0F;
                    if result & 1 != 0 {
                        dst[idx] = (dst[idx] & 0x0F) | (nibble << 4);
                    } else {
                        dst[idx] = (dst[idx] & 0xF0) | nibble;
                    }
                    result += 1;
                }
            }
            result
        }

        let mut dst = [0x34u8, 0x56];
        let src = [0xABu8, 0xCD, 0xEF, 0x12];
        assert_eq!(model(&mut dst, &src, 4), 4);
        assert_eq!(dst, [0xDB, 0x2F]);

        let mut dst = [0x34u8, 0x56];
        assert_eq!(model(&mut dst, &src, 0), 0);
        assert_eq!(dst, [0x34, 0x56]);
        assert_eq!(model(&mut dst, &src, -1), 0);
        assert_eq!(dst, [0x34, 0x56]);

        let mut dst = [0x34u8, 0x56];
        assert_eq!(model(&mut dst, &src, 1), 1);
        assert_eq!(dst, [0x3B, 0x56]);
        let mut dst = [0x34u8, 0x56];
        assert_eq!(model(&mut dst, &src, 3), 3);
        assert_eq!(dst, [0xDB, 0x5F]);
    }

    #[test]
    fn r626hz_487aa0_patched_flag_update() {
        assert_eq!(R626HZ_487AA0_OBJ_A, 0x005B_79C0);
        assert_eq!(R626HZ_487AA0_OBJ_B, 0x005B_79DC);
        assert_eq!(R626HZ_487AA0_COND_A, 0x0082_87CC);
        assert_eq!(R626HZ_487AA0_COND_B, 0x007C_3D48);
        assert_eq!(R626HZ_487AA0_PTR_A_DUMP, [0x006C_F994; 7]);
        assert_eq!(R626HZ_487AA0_PTR_B_DUMP, [0x006C_FAAC; 7]);
        assert_eq!(R626HZ_487AA0_COND_A_DUMP, [1; 7]);
        assert_eq!(R626HZ_487AA0_COND_B_DUMP, [1; 7]);
        assert_eq!(R626HZ_487AA0_FLAG_A_DUMP, [0x40; 7]);
        assert_eq!(R626HZ_487AA0_FLAG_B_DUMP, [0x00; 7]);
        assert_eq!(R626HZ_487AA0_PATCH_SITES, [0x0048_7AB2, 0x0048_7AD1]);
        assert_eq!(R626HZ_487AA0_PATCH_OP, [0xEB, 0x10]);
        assert_eq!(R626HZ_487AA0_PATCH_TAIL_NOP, 0x90);
        assert_eq!(R626HZ_487AA0_DISK_CMP_OP, [0x83, 0x3D]);
        assert_eq!(R626HZ_487AA0_OR_A, 0x01);
        assert_eq!(R626HZ_487AA0_OR_B, 0x81);
        assert_eq!(R626HZ_487AA0_AND_A, 0xFE);
        assert_eq!(R626HZ_487AA0_AND_B, 0x7E);

        // Dumped runtime body: set then unconditionally clear (patch EB 10
        // jumps over both guards). All seven captures start at 0x40 / 0x00.
        fn runtime_model(flag_a: &mut u8, flag_b: &mut u8) -> i32 {
            *flag_a |= R626HZ_487AA0_OR_A;
            *flag_a &= R626HZ_487AA0_AND_A;
            *flag_b |= R626HZ_487AA0_OR_B;
            *flag_b &= R626HZ_487AA0_AND_B;
            0
        }

        // On-disk decompiled body: the clears are guarded by cond.
        fn disk_model(flag_a: &mut u8, flag_b: &mut u8, cond: bool) -> i32 {
            *flag_a |= R626HZ_487AA0_OR_A;
            if cond {
                *flag_a &= R626HZ_487AA0_AND_A;
            }
            *flag_b |= R626HZ_487AA0_OR_B;
            if cond {
                *flag_b &= R626HZ_487AA0_AND_B;
            }
            0
        }

        for i in 0..7 {
            let mut fa = R626HZ_487AA0_FLAG_A_DUMP[i];
            let mut fb = R626HZ_487AA0_FLAG_B_DUMP[i];
            assert_eq!(runtime_model(&mut fa, &mut fb), 0);
            assert_eq!(fa, 0x40);
            assert_eq!(fb, 0x00);

            let mut fa = R626HZ_487AA0_FLAG_A_DUMP[i];
            let mut fb = R626HZ_487AA0_FLAG_B_DUMP[i];
            assert_eq!(
                disk_model(
                    &mut fa,
                    &mut fb,
                    R626HZ_487AA0_COND_A_DUMP[i] != 0 && R626HZ_487AA0_COND_B_DUMP[i] != 0
                ),
                0
            );
            assert_eq!(fa, 0x40);
            assert_eq!(fb, 0x00);
        }

        // Where the two versions would diverge: cond=false leaves bits set
        // on disk, but the dumped runtime still clears them.
        let mut fa = 0x40;
        let mut fb = 0x00;
        disk_model(&mut fa, &mut fb, false);
        assert_eq!((fa, fb), (0x41, 0x81));
        let mut fa = 0x40;
        let mut fb = 0x00;
        runtime_model(&mut fa, &mut fb);
        assert_eq!((fa, fb), (0x40, 0x00));
        let mut fa = 0xFF;
        let mut fb = 0xFF;
        runtime_model(&mut fa, &mut fb);
        assert_eq!((fa, fb), (0xFE, 0x7E));
    }

    #[test]
    fn r626hz_4a8020_copies_fields_and_query_words() {
        assert_eq!(R626HZ_4A8020_GLOBAL, 0x0074_14C8);
        assert_eq!(R626HZ_4A8020_GLOBAL_DUMP, [0; 7]);
        assert_eq!(R626HZ_4A8020_QUERY, 0x0053_5480);
        assert_eq!(R626HZ_4A8020_SRC_A * 2, 0x0C);
        assert_eq!(R626HZ_4A8020_SRC_B * 2, 0x0E);
        assert_eq!(R626HZ_4A8020_DST_A * 2, 0x28);
        assert_eq!(R626HZ_4A8020_DST_B * 2, 0x26);
        assert_eq!(R626HZ_4A8020_DST_LO * 2, 0x2A);
        assert_eq!(R626HZ_4A8020_DST_HI * 2, 0x2C);

        fn model(a: &mut [u16; 32], query: impl FnOnce(u32) -> [u16; 2], global: u32) -> i32 {
            let out = query(global);
            a[20] = a[6];
            a[19] = a[7];
            a[21] = out[0];
            a[22] = out[1];
            0
        }

        let mut a = [0u16; 32];
        a[6] = 0x1111;
        a[7] = 0x2222;
        a[20] = 0xAAAA;
        a[19] = 0xBBBB;
        a[21] = 0xCCCC;
        a[22] = 0xDDDD;
        let ret = model(
            &mut a,
            |g| {
                assert_eq!(g, 0);
                [0x3333, 0x4444]
            },
            R626HZ_4A8020_GLOBAL_DUMP[0],
        );
        assert_eq!(ret, 0);
        assert_eq!(a[20], 0x1111);
        assert_eq!(a[19], 0x2222);
        assert_eq!(a[21], 0x3333);
        assert_eq!(a[22], 0x4444);
        assert_eq!(a[8], 0);
    }

    #[test]
    fn r626hz_52e540_request_lookup_paths() {
        assert_eq!(R626HZ_52E540_PARSE, 0x0052_C700);
        assert_eq!(R626HZ_52E540_LOOKUP, 0x0052_C980);
        assert_eq!(R626HZ_52E540_LOG, 0x0040_10E0);
        assert_eq!(R626HZ_52E540_LOG_STRING, 0x0059_F704);
        assert_eq!(R626HZ_52E540_LOG_HEAD_DUMP, [0x4552_5453; 7]);
        assert_eq!(
            R626HZ_52E540_LOG_TEXT,
            b"STREAM_requeststate - invalid stream handle\n"
        );
        assert_eq!(R626HZ_52E540_LOG_TEXT.len(), 44);

        fn model(
            parse: impl FnOnce() -> Option<u32>,
            lookup: impl FnOnce(u32) -> Option<u32>,
            log: &mut impl FnMut(u32),
        ) -> u32 {
            match parse() {
                Some(key) => lookup(key).unwrap_or(0),
                None => {
                    log(R626HZ_52E540_LOG_STRING);
                    0
                }
            }
        }

        // Parse failure: log the dumped message string, return 0, no lookup.
        let mut logged = Vec::new();
        let r = model(
            || None,
            |_| panic!("lookup must not run on parse failure"),
            &mut |s| logged.push(s),
        );
        assert_eq!(r, 0);
        assert_eq!(logged, vec![0x0059_F704]);

        // Lookup hit: return the dword at node+4.
        let mut logged = Vec::new();
        let r = model(
            || Some(7),
            |key| {
                assert_eq!(key, 7);
                Some(0xABCD_1234)
            },
            &mut |_| logged.push(0),
        );
        assert_eq!(r, 0xABCD_1234);
        assert!(logged.is_empty());

        // Lookup miss: return 0, no log.
        let mut logged = Vec::new();
        let r = model(|| Some(7), |_| None, &mut |_| logged.push(0));
        assert_eq!(r, 0);
        assert!(logged.is_empty());
    }

    #[test]
    fn r626hz_574c70_retries_once() {
        assert_eq!(R626HZ_574C70_TRY, 0x0057_51A0);
        assert_eq!(R626HZ_574C70_STEP, 0x0057_4EE0);
        assert_eq!(R626HZ_574C70_GLOBAL, 0x005C_397C);
        assert_eq!(R626HZ_574C70_GLOBAL_DUMP, [128; 7]);
        assert_eq!(R626HZ_574C70_STEP_ARG, 2 * 128);
        assert_eq!(R626HZ_574C70_RETRY_ARG, 0x005A_AEB0);
        assert_eq!(R626HZ_574C70_RETRY_TEXT, b"ATE1Q0X4\0");
        assert_eq!(R626HZ_574C70_FAIL, -2);

        fn model(
            first_arg: u32,
            try_fn: &mut impl FnMut(u32) -> bool,
            step: &mut impl FnMut(u32) -> i32,
        ) -> i32 {
            if !try_fn(first_arg) {
                return R626HZ_574C70_FAIL;
            }
            let r = step(R626HZ_574C70_STEP_ARG);
            if r != 0 {
                return r;
            }
            if !try_fn(R626HZ_574C70_RETRY_ARG) {
                return R626HZ_574C70_FAIL;
            }
            step(R626HZ_574C70_STEP_ARG)
        }

        // First try fails: -2, no step.
        let mut tries = Vec::new();
        let r = model(
            0x1234,
            &mut |a| {
                tries.push(a);
                false
            },
            &mut |_| panic!("step must not run"),
        );
        assert_eq!(r, -2);
        assert_eq!(tries, vec![0x1234]);

        // Try succeeds, step returns nonzero: no retry.
        let mut tries = Vec::new();
        let r = model(
            0x1234,
            &mut |a| {
                tries.push(a);
                true
            },
            &mut |a| {
                assert_eq!(a, 256);
                7
            },
        );
        assert_eq!(r, 7);
        assert_eq!(tries, vec![0x1234]);

        // Step returns 0; second try uses 0x5AAEB0 and fails -> -2.
        let mut tries = Vec::new();
        let mut steps = 0;
        let r = model(
            0x1234,
            &mut |a| {
                tries.push(a);
                tries.len() == 1
            },
            &mut |a| {
                assert_eq!(a, 256);
                steps += 1;
                0
            },
        );
        assert_eq!(r, -2);
        assert_eq!(tries, vec![0x1234, 0x005A_AEB0]);
        assert_eq!(steps, 1);

        // Step returns 0; retry succeeds and second step returns 0x33.
        let mut tries = Vec::new();
        let mut steps = Vec::new();
        let r = model(
            0x1234,
            &mut |a| {
                tries.push(a);
                true
            },
            &mut |a| {
                steps.push(a);
                if steps.len() == 1 {
                    0
                } else {
                    0x33
                }
            },
        );
        assert_eq!(r, 0x33);
        assert_eq!(tries, vec![0x1234, 0x005A_AEB0]);
        assert_eq!(steps, vec![256, 256]);
    }

    #[test]
    fn r626hz_4bfd60_strstr_or_fallback() {
        assert_eq!(R626HZ_4BFD60_INDEX, 0x0074_1CC4);
        assert_eq!(R626HZ_4BFD60_INDEX_DUMP, [u32::MAX; 7]);
        assert_eq!(R626HZ_4BFD60_TABLE, 0x0074_1CD4);
        assert_eq!(R626HZ_4BFD60_STR_TABLE, 0x007C_3E88);
        assert_eq!(R626HZ_4BFD60_STRIDE, 136);
        assert_eq!(R626HZ_4BFD60_STRIDE, 17 * 8);
        assert_eq!(R626HZ_4BFD60_STR_OFFSET, 4);
        assert_eq!(R626HZ_4BFD60_NEEDLE, 0x0059_8BDA);
        assert_eq!(R626HZ_4BFD60_NEEDLE_TEXT, b"Microsoft\0");
        assert_eq!(R626HZ_4BFD60_PREP, 0x004B_FE20);
        assert_eq!(R626HZ_4BFD60_FIND, 0x0054_C3D0);
        assert_eq!(R626HZ_4BFD60_FALLBACK, 0x0046_E960);

        fn model(
            idx: u32,
            table: &[u32],
            prep: &mut impl FnMut(),
            find: &mut impl FnMut(u32) -> Option<u32>,
            fallback: &mut impl FnMut(u32) -> u32,
        ) -> Option<u32> {
            if idx == u32::MAX {
                return None;
            }
            prep();
            let entry = R626HZ_4BFD60_STR_TABLE
                + idx.wrapping_mul(R626HZ_4BFD60_STRIDE)
                + R626HZ_4BFD60_STR_OFFSET;
            match find(entry) {
                Some(hit) => Some(hit),
                None => {
                    let word = table[(idx * 2) as usize];
                    Some(fallback(word >> 16))
                }
            }
        }

        // Dump state: index == -1 -> no prep, no find, no table read.
        let mut table = vec![0u32; 16];
        let r = model(
            R626HZ_4BFD60_INDEX_DUMP[0],
            &table,
            &mut || panic!("no prep"),
            &mut |_| panic!("no find"),
            &mut |_| panic!("no fallback"),
        );
        assert_eq!(r, None);

        // Index 3: entry = base + 3*136 + 4, match returns immediately.
        let mut table = vec![0u32; 16];
        table[6] = 0x1234_5678;
        let mut prepped = 0;
        let mut entry_seen = 0;
        let r = model(
            3,
            &table,
            &mut || prepped += 1,
            &mut |entry| {
                entry_seen = entry;
                Some(0x77)
            },
            &mut |_| panic!("match must not fall back"),
        );
        assert_eq!(r, Some(0x77));
        assert_eq!(prepped, 1);
        assert_eq!(entry_seen, 0x007C_3E88 + 3 * 136 + 4);

        // No match: fallback(word[idx*2] >> 16).
        let mut prepped = 0;
        let r = model(3, &table, &mut || prepped += 1, &mut |_| None, &mut |w| {
            assert_eq!(w, 0x1234);
            0x55
        });
        assert_eq!(r, Some(0x55));
        assert_eq!(prepped, 1);
    }

    #[test]
    fn r626hz_513bf0_state_check_or_restore() {
        assert_eq!(R626HZ_513BF0_STATE, 0x0051_79C0);
        assert_eq!(R626HZ_513BF0_RESTORE, 0x0051_7680);
        assert_eq!(R626HZ_513BF0_FAIL_ARG, -99);
        assert_eq!(R626HZ_513BF0_FAIL_ARG as u32, 0xFFFF_FF9D);
        assert_eq!(R626HZ_513BF0_CLEAR, 0x0054_7C8C);
        assert_eq!(R626HZ_513BF0_BUFFER_BYTES, 5696);
        assert_eq!(R626HZ_513BF0_BUFFER_BYTES, 0x1640);
        assert_eq!(
            R626HZ_513BF0_BUFFER_BYTES as usize,
            R626HZ_513BF0_BUFFER_DWORDS * 4
        );
        assert_eq!(R626HZ_513BF0_WORD0, 2);
        assert_eq!(R626HZ_513BF0_WORD1414 * 4, 0x1618);
        assert_eq!(R626HZ_513BF0_REGISTER, 0x0048_20C0);
        assert_eq!(R626HZ_513BF0_CALLBACK, 0x0051_3E80);
        assert_eq!(R626HZ_513BF0_SUBMIT, 0x0046_6E10);

        fn model(
            state: &mut impl FnMut() -> i32,
            restore: &mut impl FnMut(i32) -> i32,
            clear: &mut impl FnMut(&mut [u32; 1424]),
            register: &mut impl FnMut(u32),
            submit: &mut impl FnMut(&[u32; 1424]) -> i32,
        ) -> i32 {
            if state() == 0 {
                return restore(R626HZ_513BF0_FAIL_ARG);
            }
            let mut buf = [0xDEAD_BEEFu32; 1424];
            clear(&mut buf);
            buf[0] = R626HZ_513BF0_WORD0;
            buf[R626HZ_513BF0_WORD1414] = 0;
            register(R626HZ_513BF0_CALLBACK);
            submit(&buf)
        }

        // state()==0 -> restore(-99) and nothing else.
        let mut r = model(
            &mut || 0,
            &mut |arg| {
                assert_eq!(arg, -99);
                -99
            },
            &mut |_| panic!("no clear"),
            &mut |_| panic!("no register"),
            &mut |_| panic!("no submit"),
        );
        assert_eq!(r, -99);

        // state()!=0 -> clear 1424 words, word0=2, word1414=0, register, submit.
        let mut cleared = 0;
        let mut registered = Vec::new();
        let mut submitted = 0;
        r = model(
            &mut || 1,
            &mut |_| panic!("no restore"),
            &mut |buf| {
                cleared += 1;
                buf.fill(0);
            },
            &mut |cb| registered.push(cb),
            &mut |buf| {
                submitted += 1;
                assert_eq!(buf[0], 2);
                assert_eq!(buf[1414], 0);
                assert!(buf[1..1414].iter().all(|&w| w == 0));
                assert!(buf[1415..].iter().all(|&w| w == 0));
                0x4242
            },
        );
        assert_eq!(r, 0x4242);
        assert_eq!(cleared, 1);
        assert_eq!(registered, vec![0x0051_3E80]);
        assert_eq!(submitted, 1);
    }

    #[test]
    fn r626hz_54e720_window_message_match() {
        assert_eq!(R626HZ_54E720_HWND_ADDR, 0x009E_DAA8);
        assert_eq!(
            R626HZ_54E720_HWND_DUMP,
            [
                0x0026_0594,
                0x00ED_0200,
                0x004F_068A,
                0x08F1_05FE,
                0x03AE_074C,
                0x0270_0CEE,
                0x0CEB_0750
            ]
        );
        assert_eq!(R626HZ_54E720_CALL, 0x0055_CAA0);

        #[derive(Debug, PartialEq)]
        struct Call {
            ecx: u32,
            eax: u32,
            edx: u32,
            ebx: u32,
        }

        fn model(a1: u32, a2: u32, a4: u32, a5: u32, hwnd: u32) -> Option<Call> {
            if a1 != 0 && a2 == hwnd {
                let mut flags = 0u32;
                if a4 & 0x01 != 0 {
                    flags |= 1;
                }
                if a4 & 0x02 != 0 {
                    flags |= 2;
                }
                if a4 & 0x10 != 0 {
                    flags |= 4;
                }
                Some(Call {
                    ecx: 0,
                    eax: a5 & 0xFFFF,
                    edx: (a5 >> 16) & 0xFFFF,
                    ebx: flags,
                })
            } else {
                None
            }
        }

        for &hwnd in &R626HZ_54E720_HWND_DUMP {
            assert_eq!(
                model(1, hwnd, 0x13, 0x1234_ABCD, hwnd),
                Some(Call {
                    ecx: 0,
                    eax: 0xABCD,
                    edx: 0x1234,
                    ebx: 7
                })
            );
            assert_eq!(model(1, hwnd ^ 1, 0x13, 0x1234_ABCD, hwnd), None);
            assert_eq!(model(0, hwnd, 0x13, 0x1234_ABCD, hwnd), None);
        }
        // Only low byte bits 0,1,4 feed the flags; a5 splits into two words.
        assert_eq!(
            model(1, 0, 0, 0xFFFF_0000, 0),
            Some(Call {
                ecx: 0,
                eax: 0,
                edx: 0xFFFF,
                ebx: 0
            })
        );
        assert_eq!(
            model(1, 0, 0xEC, 0x0000_0001, 0).unwrap().ebx,
            0,
            "bits other than 0x01/0x02/0x10 are ignored"
        );
    }

    #[test]
    fn r626hz_570310_walks_handler_list() {
        assert_eq!(R626HZ_570310_LIST_OFFSET, 0xA8);
        assert_eq!(R626HZ_570310_LIST_OFFSET, 168);
        assert_eq!(R626HZ_570310_OUT_OFFSET, 0x70);
        assert_eq!(R626HZ_570310_OUT_OFFSET, 112);
        assert_eq!(R626HZ_570310_NEXT, 0x0056_E3A0);
        assert_eq!(R626HZ_570310_APPLY, 0x0056_DF30);
        assert_eq!(R626HZ_570310_PRED, 0x0056_FC80);
        assert_eq!(R626HZ_570310_RETURN, 1);

        fn model(items: &[u32], apply: &mut impl FnMut(u32, u32)) -> i32 {
            let mut i = 0usize;
            let mut next = || -> Option<u32> {
                let v = items.get(i).copied();
                i += 1;
                v
            };
            while let Some(item) = next() {
                apply(R626HZ_570310_OUT_OFFSET, item);
            }
            1
        }

        let mut seen = Vec::new();
        assert_eq!(model(&[], &mut |o, h| seen.push((o, h))), 1);
        assert!(seen.is_empty());

        let mut seen = Vec::new();
        assert_eq!(model(&[0x11, 0x22, 0x33], &mut |o, h| seen.push((o, h))), 1);
        assert_eq!(seen, vec![(0x70, 0x11), (0x70, 0x22), (0x70, 0x33)]);
    }

    #[test]
    fn r626hz_497a60_mode_dispatch() {
        assert_eq!(R626HZ_497A60_PROBE, 0x0048_19F0);
        assert_eq!(R626HZ_497A60_HANDLER, 0x0049_79C0);
        assert_eq!(R626HZ_497A60_RET, 11);

        fn model(
            mode: u32,
            probe: &mut impl FnMut() -> u32,
            handler: &mut impl FnMut(),
        ) -> (u8, i32) {
            let mut flag = 0u8;
            if mode == 3 {
                flag = 1;
                return (flag, 0);
            }
            if mode != 1 {
                return (flag, 0);
            }
            let p = probe();
            flag = 1;
            if p == 1 {
                return (flag, 0);
            }
            handler();
            (flag, 11)
        }

        assert_eq!(
            model(3, &mut || panic!("no probe"), &mut || panic!("no handler")),
            (1, 0)
        );
        assert_eq!(
            model(0, &mut || panic!("no probe"), &mut || panic!("no handler")),
            (0, 0)
        );
        assert_eq!(
            model(2, &mut || panic!("no probe"), &mut || panic!("no handler")),
            (0, 0)
        );
        assert_eq!(model(1, &mut || 1, &mut || panic!("no handler")), (1, 0));
        let mut called = false;
        assert_eq!(model(1, &mut || 0, &mut || called = true), (1, 11));
        assert!(called);
        let mut called = false;
        assert_eq!(model(1, &mut || 7, &mut || called = true), (1, 11));
        assert!(called, "only probe result == 1 takes the success path");
    }

    #[test]
    fn r626hz_4b32c0_caches_fsh_path() {
        assert_eq!(R626HZ_4B32C0_CACHE, 0x0074_1BCC);
        assert_eq!(R626HZ_4B32C0_CACHE_DUMP, [0, 0, 0, 0, 0, 0x067E_5070, 0]);
        assert_eq!(R626HZ_4B32C0_PREFIX_ARG, 11);
        assert_eq!(R626HZ_4B32C0_PREFIX, 0x004F_C9D0);
        assert_eq!(R626HZ_4B32C0_FMT, 0x0059_8732);
        assert_eq!(R626HZ_4B32C0_FMT_TEXT, b"%s3dobj.fsh\0");
        assert_eq!(R626HZ_4B32C0_FORMAT, 0x0054_5E80);
        assert_eq!(R626HZ_4B32C0_LOAD, 0x0054_8540);
        assert_eq!(R626HZ_4B32C0_LOAD_SIZE, 16);

        fn model(
            a1: u32,
            cache: &mut u32,
            prefix: &mut impl FnMut(u32) -> String,
            load: &mut impl FnMut(&str, u32) -> u32,
        ) -> u32 {
            if *cache == 0 {
                let p = prefix(11);
                let path = format!("{}3dobj.fsh", p);
                *cache = load(&path, 16);
            }
            a1
        }

        let mut cache = 0u32;
        let mut seen = String::new();
        let r = model(
            0x1234,
            &mut cache,
            &mut |arg| {
                assert_eq!(arg, 11);
                "CARS\\X\\".to_string()
            },
            &mut |p, n| {
                seen = format!("{}:{}", p, n);
                0xABC
            },
        );
        assert_eq!(r, 0x1234);
        assert_eq!(cache, 0xABC);
        assert_eq!(seen, "CARS\\X\\3dobj.fsh:16");

        // Non-zero cache: prefix/load are skipped, a1 still returned.
        let r = model(
            0x5678,
            &mut cache,
            &mut |_| panic!("cached prefix must not run"),
            &mut |_, _| panic!("cached load must not run"),
        );
        assert_eq!(r, 0x5678);
        assert_eq!(cache, 0xABC);

        // Of the seven dump values only the dialog capture is already cached.
        let cached = R626HZ_4B32C0_CACHE_DUMP.iter().filter(|&&c| c != 0).count();
        assert_eq!(cached, 1);
        assert_eq!(R626HZ_4B32C0_CACHE_DUMP[5], 0x067E_5070);
    }

    #[test]
    fn r626hz_56da50_audio_state_dispatch() {
        assert_eq!(R626HZ_56DA50_FLAG, 0x005C_7150);
        assert_eq!(R626HZ_56DA50_PTR, 0x005C_712C);
        assert_eq!(R626HZ_56DA50_LEVEL, 0x005C_448C);
        assert_eq!(R626HZ_56DA50_B8, 0x005C_70B8);
        assert_eq!(R626HZ_56DA50_B4, 0x005C_70B4);
        assert_eq!(R626HZ_56DA50_SRC, 0x005C_70D4);
        assert_eq!(R626HZ_56DA50_CC, 0x005C_70CC);
        assert_eq!(R626HZ_56DA50_FLAG_DUMP, [0; 7]);
        assert_eq!(R626HZ_56DA50_PTR_DUMP, [0; 7]);
        assert_eq!(R626HZ_56DA50_LEVEL_DUMP, [16; 7]);
        assert_eq!(R626HZ_56DA50_B8_DUMP, [0; 7]);
        assert_eq!(R626HZ_56DA50_B4_DUMP, [0; 7]);
        assert_eq!(R626HZ_56DA50_SRC_DUMP, [0; 7]);
        assert_eq!(R626HZ_56DA50_CC_DUMP, [0; 7]);
        assert_eq!(R626HZ_56DA50_COPY, 0x0054_8660);
        assert_eq!(R626HZ_56DA50_LEN, 64);
        assert_eq!(R626HZ_56DA50_POST, 0x0056_D6E0);
        assert_eq!(R626HZ_56DA50_ALT, 0x0056_D8C0);

        fn model(
            flag: u32,
            ptr: u32,
            level: u8,
            b8: u32,
            b4: u32,
            cc: u32,
            this: u32,
            copy: &mut impl FnMut(u32, u32, u32, u32) -> u32,
            post: &mut impl FnMut(u32, u32) -> u32,
            alt: &mut impl FnMut(u32) -> u32,
        ) -> Option<u32> {
            if flag != 0 {
                let r = copy(R626HZ_56DA50_SRC, ptr, this, R626HZ_56DA50_LEN);
                if level <= 8 {
                    return Some(post(ptr, ptr + R626HZ_56DA50_LEN));
                }
                return Some(r);
            } else if b8 != 0 && b4 == 4 {
                return Some(alt(cc));
            }
            None
        }

        // Dump state: flag=0, b8=0 -> fall-through.
        let r = model(
            0,
            0,
            16,
            0,
            0,
            0,
            0,
            &mut |_, _, _, _| panic!("no copy"),
            &mut |_, _| panic!("no post"),
            &mut |_| panic!("no alt"),
        );
        assert_eq!(r, None);

        // flag!=0, level<=8 -> copy then post(ptr, ptr+64).
        let mut copied = Vec::new();
        let mut posted = Vec::new();
        let r = model(
            1,
            0x1000,
            8,
            0,
            0,
            0,
            0x55,
            &mut |src, ptr, this, len| {
                copied.push((src, ptr, this, len));
                0x111
            },
            &mut |a, b| {
                posted.push((a, b));
                0x222
            },
            &mut |_| panic!("no alt"),
        );
        assert_eq!(r, Some(0x222));
        assert_eq!(copied, vec![(0x005C_70D4, 0x1000, 0x55, 64)]);
        assert_eq!(posted, vec![(0x1000, 0x1040)]);

        // flag!=0, level>8 -> copy result is returned, no post.
        let r = model(
            1,
            0x1000,
            9,
            0,
            0,
            0,
            0x55,
            &mut |_, _, _, _| 0x111,
            &mut |_, _| panic!("no post above level 8"),
            &mut |_| panic!("no alt"),
        );
        assert_eq!(r, Some(0x111));

        // flag==0, b8!=0 and b4==4 -> alt(dword_5C70CC).
        let r = model(
            0,
            0,
            16,
            1,
            4,
            0x77,
            0x55,
            &mut |_, _, _, _| panic!("no copy"),
            &mut |_, _| panic!("no post"),
            &mut |cc| {
                assert_eq!(cc, 0x77);
                0x333
            },
        );
        assert_eq!(r, Some(0x333));

        // flag==0, b8!=0 but b4!=4 -> fall-through.
        let r = model(
            0,
            0,
            16,
            1,
            5,
            0x77,
            0x55,
            &mut |_, _, _, _| panic!("no copy"),
            &mut |_, _| panic!("no post"),
            &mut |_| panic!("no alt"),
        );
        assert_eq!(r, None);
    }

    #[test]
    fn r626hz_4b2fa0_copies_and_scales_words() {
        assert_eq!(R626HZ_4B2FA0_SCALE_GLOBAL, 0x0074_1A58);
        assert_eq!(R626HZ_4B2FA0_SCALE_DUMP, [0; 7]);
        assert_eq!(R626HZ_4B2FA0_SRC_A * 2, 0x0C);
        assert_eq!(R626HZ_4B2FA0_SRC_B * 2, 0x0E);
        assert_eq!(R626HZ_4B2FA0_SRC_C * 2, 0x58);
        assert_eq!(R626HZ_4B2FA0_SRC_D * 2, 0x5A);
        assert_eq!(R626HZ_4B2FA0_DST_A * 2, 0x28);
        assert_eq!(R626HZ_4B2FA0_DST_B * 2, 0x26);
        assert_eq!(R626HZ_4B2FA0_DST_C * 2, 0x2A);
        assert_eq!(R626HZ_4B2FA0_DST_D * 2, 0x2C);
        assert_eq!(R626HZ_4B2FA0_ADD, 5);

        fn model(a: &mut [u16; 46], scale: u16) -> i32 {
            a[20] = a[6];
            a[19] = a[7];
            a[21] = a[44];
            a[22] = scale.wrapping_add(5).wrapping_mul(a[45]);
            0
        }

        let mut a = [0u16; 46];
        a[6] = 0x1111;
        a[7] = 0x2222;
        a[44] = 0x3333;
        a[45] = 4;
        assert_eq!(model(&mut a, R626HZ_4B2FA0_SCALE_DUMP[0]), 0);
        assert_eq!(a[20], 0x1111);
        assert_eq!(a[19], 0x2222);
        assert_eq!(a[21], 0x3333);
        assert_eq!(a[22], 20); // (0 + 5) * 4

        // 16-bit wrap: (0xFFFF + 5) = 4; 4 * 0x4001 = 0x10004 -> 4.
        let mut a = [0u16; 46];
        a[45] = 0x4001;
        model(&mut a, 0xFFFF);
        assert_eq!(a[22], 4);
    }

    #[test]
    fn r626hz_546a40_wait_with_scaled_timeout() {
        assert_eq!(R626HZ_546A40_DIVISOR, 0x005C_397C);
        assert_eq!(R626HZ_546A40_DIVISOR_DUMP, [128; 7]);
        assert_eq!(R626HZ_546A40_DEFAULT_DIVISOR, 100);
        assert_eq!(R626HZ_546A40_SCALE, 1000);
        assert_eq!(R626HZ_546A40_WAIT, 0x0054_64B0);

        fn model(
            a1: u32,
            a3: u32,
            a2: u32,
            divisor: u32,
            wait: &mut impl FnMut(u32, [u32; 2], u32) -> u32,
        ) -> bool {
            let d = if divisor == 0 {
                R626HZ_546A40_DEFAULT_DIVISOR
            } else {
                divisor
            };
            let timeout = R626HZ_546A40_SCALE.wrapping_mul(a2) / d;
            wait(1, [a1, a3], timeout) == a1
        }

        let mut seen = None;
        assert!(model(0xAA, 0xBB, 64, 128, &mut |n, h, t| {
            seen = Some((n, h, t));
            0xAA
        }));
        assert_eq!(seen, Some((1, [0xAA, 0xBB], 500)));

        let mut timeout = 0;
        assert!(model(0xAA, 0xBB, 1, 128, &mut |_, _, t| {
            timeout = t;
            0xAA
        }));
        assert_eq!(timeout, 7); // 1000 / 128

        assert!(model(0xAA, 0xBB, 1, 0, &mut |_, _, t| {
            assert_eq!(t, 10); // default divisor 100
            0xAA
        }));
        assert!(!model(0xAA, 0xBB, 64, 128, &mut |_, _, _| 0xBB));
        assert!(!model(0xAA, 0xBB, 64, 128, &mut |_, _, _| 0xCC));
    }

    #[test]
    fn r626hz_576ad0_tick_callback_and_ctx_count() {
        assert_eq!(R626HZ_576AD0_CTX_FIELD, 5);
        assert_eq!(R626HZ_576AD0_COUNT_FIELD, 10);
        assert_eq!(R626HZ_576AD0_CB_FIELD, 8);
        assert_eq!(R626HZ_576AD0_CTX_COUNTER, 8);
        assert_eq!(R626HZ_576AD0_CLEANUP, 0x0057_6660);
        assert_eq!(R626HZ_576AD0_RELEASE, 0x0057_65F0);

        fn model(
            a: &mut [u32; 12],
            ctx: &mut [u32; 12],
            a2: u32,
            cb: &mut impl FnMut(u32) -> u32,
            probe: &mut impl FnMut(u32) -> i32,
            cleanup: &mut impl FnMut(u32, u32),
            release: &mut impl FnMut(u32, u32),
        ) -> i32 {
            a[10] = a[10].wrapping_sub(1);
            if a[10] == 0 {
                a[10] = cb(a[5]);
            }
            if a[10] == 0 || probe(a[5]) == 0 {
                cleanup(a[5], a2);
                return 1;
            }
            let old = ctx[8] as i32;
            ctx[8] = old.wrapping_sub(1) as u32;
            if old > 0 {
                return 1;
            }
            release(a[5], 0);
            1
        }

        // 1. Countdown still > 0, probe succeeds: ctx counter decrements.
        let mut a = [0u32; 12];
        a[5] = 0x100;
        a[10] = 2;
        let mut ctx = [0u32; 12];
        ctx[8] = 3;
        let mut cleanup_called = false;
        let mut release_called = false;
        let r = model(
            &mut a,
            &mut ctx,
            0x99,
            &mut |_| panic!("no cb while countdown > 0"),
            &mut |c| {
                assert_eq!(c, 0x100);
                1
            },
            &mut |_, _| cleanup_called = true,
            &mut |_, _| release_called = true,
        );
        assert_eq!(r, 1);
        assert_eq!(a[10], 1);
        assert_eq!(ctx[8], 2);
        assert!(!cleanup_called && !release_called);

        // 2. Countdown hits 0: callback refills it with 5; ctx old=0 -> release.
        let mut a = [0u32; 12];
        a[5] = 0x100;
        a[10] = 1;
        let mut ctx = [0u32; 12];
        ctx[8] = 0;
        let mut released = Vec::new();
        let r = model(
            &mut a,
            &mut ctx,
            0x99,
            &mut |c| {
                assert_eq!(c, 0x100);
                5
            },
            &mut |_| 1,
            &mut |_, _| panic!("no cleanup"),
            &mut |c, v| released.push((c, v)),
        );
        assert_eq!(r, 1);
        assert_eq!(a[10], 5);
        assert_eq!(ctx[8], 0xFFFF_FFFF);
        assert_eq!(released, vec![(0x100, 0)]);

        // 3. Countdown hits 0 and callback returns 0 -> cleanup, no probe.
        let mut a = [0u32; 12];
        a[5] = 0x100;
        a[10] = 1;
        let mut ctx = [0u32; 12];
        let mut cleaned = Vec::new();
        let r = model(
            &mut a,
            &mut ctx,
            0x99,
            &mut |_| 0,
            &mut |_| panic!("no probe when countdown zero"),
            &mut |c, x| cleaned.push((c, x)),
            &mut |_, _| panic!("no release"),
        );
        assert_eq!(r, 1);
        assert_eq!(a[10], 0);
        assert_eq!(cleaned, vec![(0x100, 0x99)]);

        // 4. Countdown > 0 but probe returns 0 -> cleanup.
        let mut a = [0u32; 12];
        a[5] = 0x100;
        a[10] = 3;
        let mut ctx = [0u32; 12];
        let mut cleaned = Vec::new();
        let r = model(
            &mut a,
            &mut ctx,
            0x99,
            &mut |_| panic!("no cb"),
            &mut |_| 0,
            &mut |c, x| cleaned.push((c, x)),
            &mut |_, _| panic!("no release"),
        );
        assert_eq!(r, 1);
        assert_eq!(a[10], 2);
        assert_eq!(cleaned, vec![(0x100, 0x99)]);

        // 5. Countdown hits 0, callback returns 7, probe succeeds, ctx old=3.
        let mut a = [0u32; 12];
        a[5] = 0x100;
        a[10] = 1;
        let mut ctx = [0u32; 12];
        ctx[8] = 3;
        let r = model(
            &mut a,
            &mut ctx,
            0x99,
            &mut |_| 7,
            &mut |_| 1,
            &mut |_, _| panic!("no cleanup"),
            &mut |_, _| panic!("no release"),
        );
        assert_eq!(r, 1);
        assert_eq!(a[10], 7);
        assert_eq!(ctx[8], 2);
    }
}
