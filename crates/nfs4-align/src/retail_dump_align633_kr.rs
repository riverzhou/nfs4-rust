//! Round 633 Batch KR -- dump-numeric alignment of 24 functions (313..349 B, T2, 0/1 callers).
//!
//! Evidence is limited to the Hex-Rays bodies in `re/decompiled/all/`, the byte-pinned code
//! and the scalar/string observations read from the seven sparse, ranges-mapped dumps via
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`; never raw VA
//! indexing), and the state extracts in `docs/data/pairfinal_state.json` /
//! `docs/data/gstate_frame1435_state.json`.
//!
//! `R633KR_FUNCS` pins address, size, sha256 and fnv64 for all 24 code ranges. 23/24 are
//! byte-identical in 7/7 dumps. `sub_496260` was captured with three inline capture
//! patches in all seven dumps: a 6-byte `E9 rel32 90` hook at +129 (the trampoline
//! displacement differs for pairfinal / dialog+pause), and two 7-byte `EB 07 90*5`
//! branch forces at +260 and +301 replacing `cmp dword [0x8287CC],0` (consistent with
//! the dumped 8287CC=1). Restoring those three spans from the static exe body yields
//! one 336-byte body, byte-identical to the static exe (`7fbd28...`), in 7/7 dumps.
//! The raw modal dump sha (`1b2747...`) is kept in `R633KR_FUNCS`; the row is verified
//! on the hook-normalized body.
//!
//! `R633KR_OBS` stores the scalar read at each address in `R633KR_DUMPS` (== `kit.NAMES`)
//! order; `width` is the read width in bytes. `R633KR_STRS` stores the NUL-terminated
//! literals the bodies cite. All tests are table-driven over these constants plus the
//! small pure helper models below.

#![allow(dead_code)]

pub const R633KR_DUMPS: [&str; 7] = crate::common::DUMPS;

#[derive(Clone, Copy, Debug)]
pub struct R633KrFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub test: &'static str,
}

pub const R633KR_FUNCS: [R633KrFn; 24] = [
    R633KrFn {
        name: "sub_47F560",
        ea: 0x0047F560,
        size: 313,
        sha256: "f460bf5b56a793891e1ce417b574b7d73a4ebc995c616add3c152b315d5d1b7d",
        fnv64: 0xD3A593F1DB052A12,
        test: "r633kr_47f560_blend",
    },
    R633KrFn {
        name: "sub_57BAE0",
        ea: 0x0057BAE0,
        size: 313,
        sha256: "3e1abf4759f9a5817945a783b48068f1e289a76cca91053d2ee144171d7e1eb4",
        fnv64: 0x659CB5BC45F16C7A,
        test: "r633kr_57bae0_keyframe",
    },
    R633KrFn {
        name: "sub_577220",
        ea: 0x00577220,
        size: 316,
        sha256: "42bd643445b0be5c406e0237e1cd12344d236c6b1d5aede940e583762af2c716",
        fnv64: 0x48361B7D2D772334,
        test: "r633kr_577220_queue",
    },
    R633KrFn {
        name: "sub_4E5BA0",
        ea: 0x004E5BA0,
        size: 321,
        sha256: "4956fc35ce66f7e5cca59de9413b5bb6ad37670061f049fc94ed458967368b39",
        fnv64: 0x2719A28E1D26B4D4,
        test: "r633kr_4e5ba0_timeline",
    },
    R633KrFn {
        name: "sub_57ACEC",
        ea: 0x0057ACEC,
        size: 323,
        sha256: "af15be9fc2ff1baeb7eca6ff9e39da2abd2e54a9c74204be3dc57765f81cf270",
        fnv64: 0x4436E3B1D5EE976B,
        test: "r633kr_57acec_word",
    },
    R633KrFn {
        name: "sub_5719B0",
        ea: 0x005719B0,
        size: 324,
        sha256: "6aa62253ccf29bd4d8383d1ecfbb2a397f2861bd02458d2c91c80a7a29a0eb19",
        fnv64: 0x968999063E38BEEC,
        test: "r633kr_5719b0_server",
    },
    R633KrFn {
        name: "sub_516170",
        ea: 0x00516170,
        size: 327,
        sha256: "1be269ba49d2feaf91073f04b9a03b99708b2b051335f7757a1122b4887c0515",
        fnv64: 0xD2FCB6A1F5450385,
        test: "r633kr_516170_menu",
    },
    R633KrFn {
        name: "sub_5593B0",
        ea: 0x005593B0,
        size: 328,
        sha256: "355129bc924a6584ad30d5a730cdfb8365f8e9cd593634f81541150747335e47",
        fnv64: 0x24E2744DCA43CAF7,
        test: "r633kr_5593b0_listener",
    },
    R633KrFn {
        name: "sub_574AA0",
        ea: 0x00574AA0,
        size: 329,
        sha256: "e28596700e31fd00f7f48b833694d1fdf2a8c704eaae695175ab9fd44909b4d8",
        fnv64: 0xCE6FD8F7203A512D,
        test: "r633kr_574aa0_block",
    },
    R633KrFn {
        name: "sub_4A7E10",
        ea: 0x004A7E10,
        size: 330,
        sha256: "6c90b015bbec3c9f4756e1ce3dc315a86b6769fcd665cfdb4320b68fc859620e",
        fnv64: 0xE6A757946D1AFF4A,
        test: "r633kr_4a7e10_offsets",
    },
    R633KrFn {
        name: "sub_540FC0",
        ea: 0x00540FC0,
        size: 333,
        sha256: "3fa6ab46d893e2fcc7831b5c53fb367e0fe0e1c4f78786f72201caead37d8b1e",
        fnv64: 0xD8384E35808565BE,
        test: "r633kr_540fc0_alloc",
    },
    R633KrFn {
        name: "sub_496260",
        ea: 0x00496260,
        size: 336,
        // Raw modal dump body (4/7), i.e. the static body with the three capture patches.
        sha256: "1b27473e612a9dd953696d3ec370e57a5f4f4e83188ae0ea3b85d5ff97306b5b",
        fnv64: 0x5DA468B23F7ECABB,
        test: "r633kr_496260_graph",
    },
    R633KrFn {
        name: "sub_4EC0B0",
        ea: 0x004EC0B0,
        size: 336,
        sha256: "6744745937a7d1eb47a3a0fb683027b146feee567f0053b2ce191357f3f93cd7",
        fnv64: 0x590525A6F3206EF5,
        test: "r633kr_4ec0b0_compact",
    },
    R633KrFn {
        name: "sub_54516F",
        ea: 0x0054516F,
        size: 338,
        sha256: "2a61431f0ac85a2282bdb270bf5d71939583fdef6ddab023b5df1bdcde668201",
        fnv64: 0xB0F66581C1D516F8,
        test: "r633kr_54516f_log",
    },
    R633KrFn {
        name: "sub_4AB2C0",
        ea: 0x004AB2C0,
        size: 339,
        sha256: "e92953da3d620af02f21c2e739b54539e8dee0e088a4464f1de785bafb5c7abf",
        fnv64: 0xB9C7211C3EAA03AE,
        test: "r633kr_4ab2c0_logo",
    },
    R633KrFn {
        name: "sub_41EEB0",
        ea: 0x0041EEB0,
        size: 340,
        sha256: "051b0bdd459ffc197d956436e5f24a07d29aa93da21417d92677f732dd30b4ac",
        fnv64: 0x495816926B56208E,
        test: "r633kr_41eeb0_sheet",
    },
    R633KrFn {
        name: "sub_548C58",
        ea: 0x00548C58,
        size: 340,
        sha256: "6a80aeee415986d10eb5aa8ebcf1904434e36930811fe3e8bf28b0408987ca15",
        fnv64: 0xBDF10A8B054C4CEE,
        test: "r633kr_548c58_batch",
    },
    R633KrFn {
        name: "sub_46BB20",
        ea: 0x0046BB20,
        size: 341,
        sha256: "dbdb9b380a39a7a6776d0d48ed36111a7b5a8e261fe03f75b1e995759870f0c2",
        fnv64: 0xCE4CCE04ACD0935F,
        test: "r633kr_46bb20_gain",
    },
    R633KrFn {
        name: "sub_57A6B0",
        ea: 0x0057A6B0,
        size: 341,
        sha256: "bdf2b8ba770e05dc75638e96165a148c089bfbc4d7bc9d7e8c72853473008bb1",
        fnv64: 0x6CC96765DBECC537,
        test: "r633kr_57a6b0_byte",
    },
    R633KrFn {
        name: "sub_571430",
        ea: 0x00571430,
        size: 342,
        sha256: "d9ba030d9f176ae6b4bcf06041594b333bf4513c8df2c18c4e98e6c77ff4a0dd",
        fnv64: 0x920C4F30A775AEF5,
        test: "r633kr_571430_retry",
    },
    R633KrFn {
        name: "sub_4A89E0",
        ea: 0x004A89E0,
        size: 344,
        sha256: "5c646b57c20b1ea7224a270877bfc1f2548d424641bd2ba9553d747c743afa73",
        fnv64: 0xD17012803167EA72,
        test: "r633kr_4a89e0_text",
    },
    R633KrFn {
        name: "sub_48E130",
        ea: 0x0048E130,
        size: 345,
        sha256: "eb48586858fdcff0fde305ed5a052870fc1a5d865fbbe65a6cec319f7d1ab08d",
        fnv64: 0x71BEAC6FC7780FCD,
        test: "r633kr_48e130_audio",
    },
    R633KrFn {
        name: "sub_4A7470",
        ea: 0x004A7470,
        size: 346,
        sha256: "eaf20c68f74d76f8268e792b3e441fa55b9bb1d61af32c916f8a5520453d436d",
        fnv64: 0xCA8ED7D7AF782F16,
        test: "r633kr_4a7470_slide",
    },
    R633KrFn {
        name: "sub_4F3160",
        ea: 0x004F3160,
        size: 349,
        sha256: "ba3da717e31cc428559b3ecbc80a137e4d7b459492f5e0e8e156798a1bd4668e",
        fnv64: 0x2DF1F6A1CEBF6C0D,
        test: "r633kr_4f3160_profile",
    },
];

pub const R633KR_TOTAL_BYTES: u32 = 7994;

#[derive(Clone, Copy, Debug)]
pub struct R633KrObs {
    pub label: &'static str,
    pub ea: u32,
    pub width: u8,
    pub vals: [u32; 7],
}

pub const R633KR_OBS: [R633KrObs; 81] = [
    R633KrObs {
        label: "47F560.bias",
        ea: 0x00595F96,
        width: 4,
        vals: [0xBDCCCCCD; 7],
    },
    R633KrObs {
        label: "47F560.ctx",
        ea: 0x0072672C,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "47F560.cache0",
        ea: 0x007266E8,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "47F560.cache1",
        ea: 0x007266EC,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "57BAE0.unit_lo",
        ea: 0x005AB424,
        width: 4,
        vals: [0x8D54D68B; 7],
    },
    R633KrObs {
        label: "57BAE0.unit_hi",
        ea: 0x005AB428,
        width: 4,
        vals: [0x3EEFFF93; 7],
    },
    R633KrObs {
        label: "4E5BA0.saved",
        ea: 0x0081B008,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "5719B0.hi",
        ea: 0x005C5774,
        width: 4,
        vals: [0x1C2; 7],
    },
    R633KrObs {
        label: "5719B0.lo",
        ea: 0x005C5778,
        width: 4,
        vals: [0x64; 7],
    },
    R633KrObs {
        label: "5719B0.ctx",
        ea: 0x005C3998,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "516170.state",
        ea: 0x00826518,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "516170.view",
        ea: 0x007C4BEC,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "516170.w50e",
        ea: 0x0082650E,
        width: 2,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "516170.w50c",
        ea: 0x0082650C,
        width: 2,
        vals: [0x1; 7],
    },
    R633KrObs {
        label: "516170.flag",
        ea: 0x008535AC,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "516170.arg",
        ea: 0x0085356C,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "516170.last",
        ea: 0x007C4D3C,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "516170.base",
        ea: 0x00852EE0,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "516170.tag",
        ea: 0x00853228,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "5593B0.ctx",
        ea: 0x005C3998,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "5593B0.lock",
        ea: 0x005C3A24,
        width: 4,
        vals: [
            0xB40FE0, 0x1F0FE0, 0x1F0FE0, 0x28F0FE0, 0x1F0FE0, 0xA80FE0, 0x1F0FE0,
        ],
    },
    R633KrObs {
        label: "574AA0.heap0",
        ea: 0x009E6C4C,
        width: 4,
        vals: [
            0x52E0040, 0x2950040, 0x2A00040, 0x2970040, 0x2950040, 0x2950040, 0x28D0040,
        ],
    },
    R633KrObs {
        label: "574AA0.heap1",
        ea: 0x009E6C50,
        width: 4,
        vals: [
            0x52E0040, 0x2950040, 0x2A00040, 0x2970040, 0x2950040, 0x2950040, 0x28D0040,
        ],
    },
    R633KrObs {
        label: "574AA0.heap2",
        ea: 0x009E6C54,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "4A7E10.cur",
        ea: 0x007414CC,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "4A7E10.bbE",
        ea: 0x005B8BBE,
        width: 4,
        vals: [0x1E0008; 7],
    },
    R633KrObs {
        label: "4A7E10.be2",
        ea: 0x005B8BE2,
        width: 4,
        vals: [0x170002; 7],
    },
    R633KrObs {
        label: "4A7E10.ae0",
        ea: 0x005B8BAE,
        width: 4,
        vals: [0x1C0000; 7],
    },
    R633KrObs {
        label: "4A7E10.ae2",
        ea: 0x005B8BB0,
        width: 4,
        vals: [0x30001C; 7],
    },
    R633KrObs {
        label: "4A7E10.bd2",
        ea: 0x005B8BD2,
        width: 4,
        vals: [0x16001E; 7],
    },
    R633KrObs {
        label: "4A7E10.bd4",
        ea: 0x005B8BD4,
        width: 4,
        vals: [0x2A0016; 7],
    },
    R633KrObs {
        label: "496260.g",
        ea: 0x007C3C10,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "496260.copy0",
        ea: 0x00729E78,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "496260.copy1",
        ea: 0x00729E7C,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "496260.flags",
        ea: 0x008287C0,
        width: 4,
        vals: [0x8; 7],
    },
    R633KrObs {
        label: "496260.fog",
        ea: 0x008287D4,
        width: 4,
        vals: [0x1; 7],
    },
    R633KrObs {
        label: "496260.view",
        ea: 0x007C4BEC,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "496260.z",
        ea: 0x008287CC,
        width: 4,
        vals: [0x1; 7],
    },
    R633KrObs {
        label: "54516F.enable",
        ea: 0x005C38B4,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "54516F.indent",
        ea: 0x005C38B8,
        width: 4,
        vals: [0xFFFFFFFF; 7],
    },
    R633KrObs {
        label: "54516F.buf0",
        ea: 0x009E6B20,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "4AB2C0.a",
        ea: 0x00825D84,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "4AB2C0.b",
        ea: 0x00661980,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "46BB20.reset",
        ea: 0x005B2B94,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "46BB20.prev0",
        ea: 0x005B2B90,
        width: 4,
        vals: [0x10D6, 0x10D5, 0xFFFFFFFF, 0x10D7, 0x10D4, 0x100B, 0x0],
    },
    R633KrObs {
        label: "46BB20.fn",
        ea: 0x009E800C,
        width: 4,
        vals: [
            0x71221360, 0x73471360, 0x73471360, 0x73471360, 0x73471360, 0x73191360, 0x73191360,
        ],
    },
    R633KrObs {
        label: "571430.reset",
        ea: 0x005C5778,
        width: 4,
        vals: [0x64; 7],
    },
    R633KrObs {
        label: "48E130.ce4",
        ea: 0x007C3CE4,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "48E130.obj",
        ea: 0x005B7EAC,
        width: 4,
        vals: [0x6A4BCC; 7],
    },
    R633KrObs {
        label: "48E130.cd8",
        ea: 0x00728CD8,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "48E130.cdc",
        ea: 0x00728CDC,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "48E130.cd4",
        ea: 0x00728CD4,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "48E130.ce4b",
        ea: 0x00728CE4,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "48E130.ce0",
        ea: 0x00728CE0,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "4F3160.gate",
        ea: 0x00824654,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "4F3160.max",
        ea: 0x00824674,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "4F3160.fn",
        ea: 0x00824658,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "4F3160.tbl0",
        ea: 0x00824678,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "4F3160.tbl4",
        ea: 0x0082467C,
        width: 4,
        vals: [0x0; 7],
    },
    R633KrObs {
        label: "4A7470.w58.00",
        ea: 0x005B9258,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x13, 0x6],
    },
    R633KrObs {
        label: "4A7470.w58.01",
        ea: 0x005B925A,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x1B, 0x6],
    },
    R633KrObs {
        label: "4A7470.w58.02",
        ea: 0x005B925C,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x25, 0x6],
    },
    R633KrObs {
        label: "4A7470.w58.03",
        ea: 0x005B925E,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x2F, 0x6],
    },
    R633KrObs {
        label: "4A7470.w58.04",
        ea: 0x005B9260,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x3A, 0x6],
    },
    R633KrObs {
        label: "4A7470.w58.05",
        ea: 0x005B9262,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x44, 0x6],
    },
    R633KrObs {
        label: "4A7470.w58.06",
        ea: 0x005B9264,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x4E, 0x6],
    },
    R633KrObs {
        label: "4A7470.w58.07",
        ea: 0x005B9266,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x58, 0x6],
    },
    R633KrObs {
        label: "4A7470.w58.08",
        ea: 0x005B9268,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x62, 0x6],
    },
    R633KrObs {
        label: "4A7470.w58.09",
        ea: 0x005B926A,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x6C, 0x6],
    },
    R633KrObs {
        label: "4A7470.w58.10",
        ea: 0x005B926C,
        width: 2,
        vals: [0x6, 0x6, 0x6, 0x6, 0x6, 0x76, 0x6],
    },
    R633KrObs {
        label: "4A7470.w6e.00",
        ea: 0x005B926E,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x14F, 0x5A],
    },
    R633KrObs {
        label: "4A7470.w6e.01",
        ea: 0x005B9270,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x177, 0x5A],
    },
    R633KrObs {
        label: "4A7470.w6e.02",
        ea: 0x005B9272,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x19F, 0x5A],
    },
    R633KrObs {
        label: "4A7470.w6e.03",
        ea: 0x005B9274,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x1C7, 0x5A],
    },
    R633KrObs {
        label: "4A7470.w6e.04",
        ea: 0x005B9276,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x1EF, 0x5A],
    },
    R633KrObs {
        label: "4A7470.w6e.05",
        ea: 0x005B9278,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x217, 0x5A],
    },
    R633KrObs {
        label: "4A7470.w6e.06",
        ea: 0x005B927A,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x23F, 0x5A],
    },
    R633KrObs {
        label: "4A7470.w6e.07",
        ea: 0x005B927C,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x267, 0x5A],
    },
    R633KrObs {
        label: "4A7470.w6e.08",
        ea: 0x005B927E,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x28F, 0x5A],
    },
    R633KrObs {
        label: "4A7470.w6e.09",
        ea: 0x005B9280,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x2B7, 0x5A],
    },
    R633KrObs {
        label: "4A7470.w6e.10",
        ea: 0x005B9282,
        width: 2,
        vals: [0x5A, 0x5A, 0x5A, 0x5A, 0x5A, 0x2DF, 0x5A],
    },
];

#[derive(Clone, Copy, Debug)]
pub struct R633KrStr {
    pub label: &'static str,
    pub ea: u32,
    pub text: &'static str,
}

pub const R633KR_STRS: [R633KrStr; 23] = [
    R633KrStr {
        label: "5719B0.netsrvr",
        ea: 0x005AAB20,
        text: "NETSRVR",
    },
    R633KrStr {
        label: "516170.escape",
        ea: 0x0059E761,
        text: "escape",
    },
    R633KrStr {
        label: "516170.fmt",
        ea: 0x0059E768,
        text: "%s %s",
    },
    R633KrStr {
        label: "516170.shiftme",
        ea: 0x0059E76E,
        text: "shiftme",
    },
    R633KrStr {
        label: "5593B0.socket",
        ea: 0x005AA2B8,
        text: "socket",
    },
    R633KrStr {
        label: "496260.gamma",
        ea: 0x00597539,
        text: "GAMMA_INTENSITY",
    },
    R633KrStr {
        label: "496260.persp",
        ea: 0x00597549,
        text: "GRAPH_PERSP",
    },
    R633KrStr {
        label: "496260.lens",
        ea: 0x00597555,
        text: "GRAPH_LENSFLARE",
    },
    R633KrStr {
        label: "496260.fog",
        ea: 0x00597565,
        text: "GRAPH_FOG",
    },
    R633KrStr {
        label: "496260.wide",
        ea: 0x0059756F,
        text: "WIDESCREEN_BUTTON",
    },
    R633KrStr {
        label: "496260.car",
        ea: 0x00597581,
        text: "CARSHADE",
    },
    R633KrStr {
        label: "496260.zbuf",
        ea: 0x0059758A,
        text: "Z_BUFFER",
    },
    R633KrStr {
        label: "496260.proj",
        ea: 0x00597593,
        text: "PROJ_TEX",
    },
    R633KrStr {
        label: "54516F.mode",
        ea: 0x005A9E0C,
        text: "at",
    },
    R633KrStr {
        label: "54516F.fmt",
        ea: 0x005A9E11,
        text: "%s  %lX%lX\n",
    },
    R633KrStr {
        label: "4AB2C0.glow",
        ea: 0x0059827D,
        text: "glow",
    },
    R633KrStr {
        label: "4AB2C0.nfslogo",
        ea: 0x00598282,
        text: "nfslogo",
    },
    R633KrStr {
        label: "4A89E0.asc",
        ea: 0x00598082,
        text: "_",
    },
    R633KrStr {
        label: "48E130.b00",
        ea: 0x00596E7D,
        text: "B00",
    },
    R633KrStr {
        label: "48E130.next",
        ea: 0x00596E81,
        text: "going to next audio segment %d\n",
    },
    R633KrStr {
        label: "4F3160.e6",
        ea: 0x0059A3E6,
        text: "",
    },
    R633KrStr {
        label: "4F3160.e7",
        ea: 0x0059A3E7,
        text: "",
    },
    R633KrStr {
        label: "4F3160.e8",
        ea: 0x0059A3E8,
        text: "",
    },
];

pub fn r633kr_obs(label: &str) -> [u32; 7] {
    for o in R633KR_OBS.iter() {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

pub fn r633kr_str(label: &str) -> &'static str {
    for s in R633KR_STRS.iter() {
        if s.label == label {
            return s.text;
        }
    }
    panic!("unknown string label: {label}");
}

// ---------------------------------------------------------------------------
// 47F560 -- renormalize a two-weight blend when the weights cross or stop summing to 1
// ---------------------------------------------------------------------------
pub const R633KR_47F560_EPS_BITS: u32 = 0x3DCC_CCCD; // 0.1f
pub const R633KR_47F560_BIAS_BITS: u32 = 0xBDCC_CCCD; // -0.1f

pub fn r633kr_47f560_renormalize(w0: f32, w1: f32) -> bool {
    let eps = f32::from_bits(R633KR_47F560_EPS_BITS);
    (1.0f32 - w0) < w1 || (1.0f32 - w0 - w1).abs() < eps
}

pub fn r633kr_47f560_cache_hit(w0: f32, w1: f32, c0: f32, c1: f32) -> bool {
    w0 == c0 && w1 == c1
}

/// `sub_4BC770(value, which)` argument when exactly one cached weight mismatches.
pub fn r633kr_47f560_snap(w0: f32, w1: f32, c0: f32, c1: f32) -> Option<(f32, u32)> {
    let bias = f32::from_bits(R633KR_47F560_BIAS_BITS);
    if w0 == c0 {
        if w1 == c1 {
            None
        } else {
            Some((1.0f32 - w0 + bias, 1))
        }
    } else {
        Some((1.0f32 - w1 + bias, 0))
    }
}

// ---------------------------------------------------------------------------
// 57BAE0 -- 16.16 fixed-point keyframe sampler (two float channels per point)
// ---------------------------------------------------------------------------
pub const R633KR_57BAE0_UNIT_LO: u32 = 0x8D54_D68B;
pub const R633KR_57BAE0_UNIT_HI: u32 = 0x3EEF_FF93;
pub const R633KR_57BAE0_EMIT_PREV: u8 = 29;
pub const R633KR_57BAE0_EMIT_CUR: u8 = 28;

pub fn r633kr_57bae0_unit() -> f64 {
    let bits = ((R633KR_57BAE0_UNIT_HI as u64) << 32) | R633KR_57BAE0_UNIT_LO as u64;
    f64::from_bits(bits)
}

pub fn r633kr_57bae0_frac(frac16: u32) -> f64 {
    frac16 as f64 * r633kr_57bae0_unit()
}

pub fn r633kr_57bae0_lerp(lo: f32, hi: f32, frac16: u32) -> f32 {
    let t = r633kr_57bae0_frac(frac16);
    (hi as f64 * t + lo as f64 * (1.0 - t)) as f32
}

/// Accumulate a 16.16 step: returns (low 16 bits kept in a1[1], carry added to the
/// index, `byte[28]` flag = low >= rate, i.e. the decompiled `result < v13` test false).
pub fn r633kr_57bae0_step(acc: u32, rate: u32) -> (u32, u32, bool) {
    let sum = acc.wrapping_add(rate);
    let low = sum & 0xFFFF;
    (low, sum >> 16, low >= rate)
}

pub fn r633kr_57bae0_emits(flag: u8) -> bool {
    flag != 0
}

// ---------------------------------------------------------------------------
// 577220 -- queue pump (drains a deferred list, then primes the progress flag once)
// ---------------------------------------------------------------------------
pub const R633KR_577220_OFF_DONE: u32 = 18; // byte[v1+18]
pub const R633KR_577220_OFF_CURSOR: u32 = 112; // dword[v1+112]
pub const R633KR_577220_OFF_MARK: u32 = 148; // v1 + 148

/// `LABEL_9`: on the first visit `byte[v1+18]` is clear, so the result is true iff the
/// popped mark is neither -1 nor the current cursor; later visits always return false.
pub fn r633kr_577220_prime(done: bool, mark: i32, cursor: u32) -> bool {
    !done && mark != -1 && mark as u32 != cursor
}

pub fn r633kr_577220_advance(ready: bool, state_nonzero: bool) -> bool {
    ready || state_nonzero
}

// ---------------------------------------------------------------------------
// 4E5BA0 -- timeline segment update: clamp the two counters, then run segment hooks
// ---------------------------------------------------------------------------
pub fn r633kr_4e5ba0_limit(v7: i32, hi: i32) -> u16 {
    let d = v7 - hi;
    if d <= 0 {
        0
    } else {
        d as u16
    }
}

pub fn r633kr_4e5ba0_high_word(v: u32) -> i32 {
    (v >> 16) as i32
}

pub fn r633kr_4e5ba0_should_copy(cur: u32, v7: i32, d_hi: i32) -> bool {
    (cur >> 16) as i32 > v7 - d_hi
}

pub fn r633kr_4e5ba0_priority(flag: bool) -> u32 {
    if flag {
        2
    } else {
        3
    }
}

// ---------------------------------------------------------------------------
// 57ACEC -- 16-bit channel interpolation between two 4-word keyframe records
// ---------------------------------------------------------------------------
pub fn r633kr_57acec_channel(frac: u32, lo: u16, hi: u16) -> u16 {
    let a = ((0xFFFFu32 - frac) * lo as u32) >> 16;
    let b = (frac * hi as u32) >> 16;
    (a + b) as u16
}

pub fn r633kr_57acec_pair(frac: u32, lo: [u16; 2], hi: [u16; 2]) -> [u16; 2] {
    [
        r633kr_57acec_channel(frac, lo[0], hi[0]),
        r633kr_57acec_channel(frac, lo[1], hi[1]),
    ]
}

pub fn r633kr_57acec_step(acc: u32, rate: u32) -> (u32, u32) {
    let sum = acc.wrapping_add(rate);
    (sum & 0xFFFF, sum >> 16)
}

// ---------------------------------------------------------------------------
// 5719B0 -- NETSRVR listener object factory
// ---------------------------------------------------------------------------
pub const R633KR_5719B0_DEFAULT_SLOTS: u32 = 32;
pub const R633KR_5719B0_SLOT_BYTES: u32 = 100;
pub const R633KR_5719B0_OVERHEAD: u32 = 236;
pub const R633KR_5719B0_STATE_BYTES: u32 = 0x34;
pub const R633KR_5719B0_NAME_BYTES: usize = 16;

pub fn r633kr_5719b0_slot_count(n: u32) -> u32 {
    if n == 0 {
        R633KR_5719B0_DEFAULT_SLOTS
    } else {
        n
    }
}

pub fn r633kr_5719b0_object_bytes(slots: u32) -> u32 {
    R633KR_5719B0_SLOT_BYTES * (slots - 2) + R633KR_5719B0_OVERHEAD
}

// ---------------------------------------------------------------------------
// 516170 -- menu/post-race init; seeds the shared prompt flag and installs callbacks
// ---------------------------------------------------------------------------
pub const R633KR_516170_STATE_WRITE: u32 = 3;
pub const R633KR_516170_VIEW_WRITE: u32 = 4;

pub fn r633kr_516170_init_pair() -> (u32, u32) {
    (R633KR_516170_STATE_WRITE, R633KR_516170_VIEW_WRITE)
}

pub fn r633kr_516170_seed(ok: bool, w50e: u16, w50c: u16) -> bool {
    ok && w50e == 0 && w50c == 0
}

pub fn r633kr_516170_fallback(ok: bool, w50c: u16) -> bool {
    !ok && w50c == 0
}

/// Final `dword_8535AC` value: 1 when the prompt counter is nonzero, otherwise the ok
/// branch seeds 1 only for w50e==0 and the not-ok branch copies `base` (dword_852EE0).
pub fn r633kr_516170_flag(ok: bool, w50e: u16, w50c: u16, prev: u32, base: u32) -> u32 {
    if w50c != 0 {
        1
    } else if ok {
        if w50e == 0 {
            1
        } else {
            prev
        }
    } else {
        base
    }
}

// ---------------------------------------------------------------------------
// 5593B0 -- TCP listener + accept-pump object factory
// ---------------------------------------------------------------------------
pub const R633KR_5593B0_OBJECT_BYTES: u32 = 76;
pub const R633KR_5593B0_BACKLOG: i32 = 5;
pub const R633KR_5593B0_NAME_LEN: i32 = 16;
pub const R633KR_5593B0_SLOTS: u32 = 2;

pub fn r633kr_5593b0_listen_ok(sock: i32, listen_rc: i32) -> bool {
    sock != -1 && listen_rc == 0
}

pub fn r633kr_5593b0_ready(flag75: u8, flag74: u8) -> bool {
    flag75 != 0 && flag75 == flag74
}

// ---------------------------------------------------------------------------
// 574AA0 -- pool-block append: align the request, memmove the tail, split >64 B
// ---------------------------------------------------------------------------
pub const R633KR_574AA0_SPLIT_THRESHOLD: u32 = 64;

pub fn r633kr_574aa0_need(size: u32, align: u32) -> u32 {
    (((size + 16) + align - 1) & !(align - 1)) - 16
}

pub fn r633kr_574aa0_split(remaining_after: u32) -> bool {
    remaining_after > R633KR_574AA0_SPLIT_THRESHOLD
}

// ---------------------------------------------------------------------------
// 4A7E10 -- two anchored label rows: offsets come from two 8-entry tables
// ---------------------------------------------------------------------------
pub const R633KR_4A7E10_FALLBACK: (i32, i32) = (0x1E, 0x17);
pub const R633KR_4A7E10_TABLE_X: [i32; 8] = [0x1C, 0x30, 0x38, 0x30, 0x1C, 0x08, 0x00, 0x08];
pub const R633KR_4A7E10_TABLE_Y: [i32; 8] = [0x16, 0x2A, 0x32, 0x2A, 0x16, 0x02, -6, 0x02];

pub fn r633kr_4a7e10_deltas(v8: i32, fallback: bool) -> Option<(i32, i32)> {
    if v8 == -1 {
        if fallback {
            Some(R633KR_4A7E10_FALLBACK)
        } else {
            None
        }
    } else {
        Some((
            R633KR_4A7E10_TABLE_X[v8 as usize],
            R633KR_4A7E10_TABLE_Y[v8 as usize],
        ))
    }
}

pub fn r633kr_4a7e10_high16(v: u32) -> i32 {
    (v >> 16) as i32
}

// ---------------------------------------------------------------------------
// 540FC0 -- allocate and release the 5-piece control object
// ---------------------------------------------------------------------------
pub const R633KR_540FC0_OBJECT_BYTES: u32 = 112;
pub const R633KR_540FC0_FIELD_A: usize = 24;
pub const R633KR_540FC0_FIELD_B: usize = 25;
pub const R633KR_540FC0_FIELD_C: usize = 26;
pub const R633KR_540FC0_FIELD_D: usize = 27;

pub fn r633kr_540fc0_field(index: usize) -> Option<u32> {
    match index {
        R633KR_540FC0_FIELD_A | R633KR_540FC0_FIELD_C => Some(5),
        R633KR_540FC0_FIELD_B | R633KR_540FC0_FIELD_D => Some(260),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 496260 -- render-graph pass setup
// ---------------------------------------------------------------------------
pub const R633KR_496260_GAMMA_ARG_BITS: u32 = 0x3F19_999A; // 0.6f

pub fn r633kr_496260_graph_name(lensflare: bool) -> &'static str {
    if lensflare {
        "GRAPH_LENSFLARE"
    } else {
        "GRAPH_PERSP"
    }
}

pub fn r633kr_496260_bit0(flags: u32) -> bool {
    flags & 1 != 0
}

pub fn r633kr_496260_fog_named(fog_flag: u32) -> bool {
    fog_flag == 0
}

pub fn r633kr_496260_widescreen_keeps(view: u32) -> bool {
    view == 1
}

pub fn r633kr_496260_clears(z_flag: u32) -> bool {
    z_flag != 0
}

/// Byte spans replaced by capture-time inline patches in all seven dumps.
/// `(129..135)` is the `E9 rel32 90` hook, `(260..267)` and `(301..308)` are the two
/// `EB 07 90 90 90 90 90` branch forces.
pub const R633KR_496260_PATCH_SLOTS: [(u16, u16); 3] = [(129, 135), (260, 267), (301, 308)];
/// Static exe bytes at `129..135`: `or byte ptr [eax+8],1` followed by the first two
/// bytes (`83 3d`) of the following `cmp dword [0x8287d4],0`.
pub const R633KR_496260_ORIG_SLOT0: [u8; 6] = [0x80, 0x48, 0x08, 0x01, 0x83, 0x3D];
/// Capture branch force at both `cmp dword [0x8287CC],0` sites.
pub const R633KR_496260_BRANCH_FORCE: [u8; 7] = [0xEB, 0x07, 0x90, 0x90, 0x90, 0x90, 0x90];
/// Static exe bytes at both branch sites.
pub const R633KR_496260_ORIG_CMP_8287CC: [u8; 7] = [0x83, 0x3D, 0xCC, 0x87, 0x82, 0x00, 0x00];
/// `E9 rel32 90` displacement word at +129, in R633KR_DUMPS order.
pub const R633KR_496260_HOOK_REL32: [u32; 7] = [
    0x70D8_B0F0, // pairfinal
    0x72FD_B0F0, // gstatecheck
    0x72FD_B0F0, // gstatecheck2
    0x72FD_B0F0, // inputlive
    0x72FD_B0F0, // inputlive2
    0x72CF_B0F0, // dialog
    0x72CF_B0F0, // pause
];
/// Static exe body after restoring the three capture-patched spans.
pub const R633KR_496260_STATIC_SHA256: &str =
    "7fbd2808cb62c286b0c2ed9c2c4bb43066c5fc4083d5ddc9a18af5740a9b56aa";
pub const R633KR_496260_STATIC_FNV64: u64 = 0xFCF5_27A4_6A5D_4CD4;
/// All seven dumps reduce to the static body once the three patches are undone.
pub const R633KR_496260_NORMALIZED_DUMPS: u8 = 7;

// ---------------------------------------------------------------------------
// 4EC0B0 -- prune out-of-range quad references, compact the list, reset the tag
// ---------------------------------------------------------------------------
pub const R633KR_4EC0B0_QUAD_BASE: u32 = 32772;
pub const R633KR_4EC0B0_LIMIT: u32 = 4095;
pub const R633KR_4EC0B0_ENTRY_WORDS: u32 = 4;

pub fn r633kr_4ec0b0_keep(tag: u32, limit: u32) -> bool {
    tag > limit
}

pub fn r633kr_4ec0b0_followup(limit: u32, capacity: u32) -> bool {
    limit < capacity
}

// ---------------------------------------------------------------------------
// 54516F -- rdtsc trace record flush (gated off in all seven dumps)
// ---------------------------------------------------------------------------
pub fn r633kr_54516f_enabled(flag: u32) -> bool {
    flag != 0
}

pub fn r633kr_54516f_indent_after(width: u32) -> u32 {
    width.wrapping_sub(1)
}

pub fn r633kr_54516f_delta(now: u64, stamp: u64) -> u64 {
    now.wrapping_sub(stamp)
}

pub fn r633kr_54516f_payload_len(prefix: u8) -> usize {
    prefix as usize
}

// ---------------------------------------------------------------------------
// 4AB2C0 -- glow / nfslogo button draw
// ---------------------------------------------------------------------------
pub const R633KR_4AB2C0_COL_A: u32 = 0xA000_0060;
pub const R633KR_4AB2C0_COL_B: u32 = 0xA000_0050;
pub const R633KR_4AB2C0_COL_C: u32 = 0xD000_0020;
pub const R633KR_4AB2C0_COL_D: u32 = 0xD000_0010;

pub fn r633kr_4ab2c0_logo_branch(a: u32, b: u32) -> bool {
    a == 0 || b == 0
}

pub fn r633kr_4ab2c0_box(w: u16, h: u16) -> (u16, u16) {
    (if w == 0 { 32 } else { w }, if h == 0 { 32 } else { h })
}

pub fn r633kr_4ab2c0_text_color(packed: i32) -> u32 {
    (((packed >> 16) as u32) << 24).wrapping_add(0x00FF_FFFF)
}

// ---------------------------------------------------------------------------
// 41EEB0 -- sprite-sheet cell index -> (row, fixed fraction, sub-index, total)
// ---------------------------------------------------------------------------
pub const R633KR_41EEB0_MAX_WIDTH: u16 = 400;
pub const R633KR_41EEB0_DEFAULT_WIDTH: u32 = 6;

pub fn r633kr_41eeb0_width(w: u16) -> u32 {
    if w != 0 && w <= R633KR_41EEB0_MAX_WIDTH {
        w as u32
    } else {
        R633KR_41EEB0_DEFAULT_WIDTH
    }
}

/// Returns (row after modulo, ((index % width) << 16) / width, a4 % total, total).
pub fn r633kr_41eeb0_plan(
    cols: u16,
    w: u16,
    index: u32,
    mode2: bool,
) -> Option<(u32, u32, u32, u32)> {
    let cw = r633kr_41eeb0_width(w);
    let span = (cols as u32).wrapping_sub(1);
    let row = index / cw;
    if mode2 && span <= row {
        return None;
    }
    let row = row % span;
    let sub = index % cw;
    let frac = (sub << 16) / cw;
    let total = span * cw;
    Some((row, frac, index % total, total))
}

// ---------------------------------------------------------------------------
// 548C58 -- VirtualAlloc-backed batch channel conversion
// ---------------------------------------------------------------------------
pub const R633KR_548C58_SLACK: u32 = 20000;
pub const R633KR_548C58_SAMPLE_BYTES: u32 = 8;
pub const R633KR_548C58_ALLOC_FLAGS: u32 = 0x3000;
pub const R633KR_548C58_PROTECT: u32 = 4;

pub fn r633kr_548c58_alloc_bytes(n: u32) -> u32 {
    R633KR_548C58_SAMPLE_BYTES
        .wrapping_mul(n)
        .wrapping_add(R633KR_548C58_SLACK)
}

pub fn r633kr_548c58_span(n: u32, first: i32, count: i32) -> u32 {
    if count > 0 {
        (count - first + 1) as u32
    } else {
        n
    }
}

pub fn r633kr_548c58_flip(count: i32) -> bool {
    count == 1
}

// ---------------------------------------------------------------------------
// 46BB20 -- apply four channel volume/pan pointers and report the gain change
// ---------------------------------------------------------------------------
pub fn r633kr_46bb20_reset(old: u32) -> Option<(u32, u32)> {
    if old != 0 {
        Some((104, 0))
    } else {
        None
    }
}

pub fn r633kr_46bb20_gain_event(prev: u32, next: u32) -> (u32, Option<u32>) {
    if next != 0 {
        if prev != next {
            (next, Some(next))
        } else {
            (prev, None)
        }
    } else if prev != 0 {
        (0, Some(0))
    } else {
        (0, None)
    }
}

// ---------------------------------------------------------------------------
// 57A6B0 -- 8-bit two-channel keyframe sampler (four bytes per record)
// ---------------------------------------------------------------------------
pub fn r633kr_57a6b0_channel(frac: u32, lo: u8, hi: u8) -> u8 {
    let lo16 = (lo as u32) << 8;
    let hi16 = (hi as u32) << 8;
    let a = (frac * hi16) >> 16;
    let b = ((0xFFFFu32 - frac) * lo16) >> 16;
    ((a + b) >> 8) as u8
}

pub fn r633kr_57a6b0_pair(frac: u32, lo: [u8; 2], hi: [u8; 2]) -> [u8; 2] {
    [
        r633kr_57a6b0_channel(frac, lo[0], hi[0]),
        r633kr_57a6b0_channel(frac, lo[1], hi[1]),
    ]
}

pub fn r633kr_57a6b0_step(acc: u32, rate: u32) -> (u32, u32, bool) {
    let sum = acc.wrapping_add(rate);
    let low = sum & 0xFFFF;
    (low, sum >> 16, low >= rate)
}

// ---------------------------------------------------------------------------
// 571430 -- server retry/slot pump
// ---------------------------------------------------------------------------
pub fn r633kr_571430_retry_state(prev: u32, reset: u32) -> (u32, bool) {
    if prev < 2 {
        (reset, true)
    } else {
        (prev - 1, false)
    }
}

pub fn r633kr_571430_slot_active(mask: u32, bit: u32) -> bool {
    mask & (1u32 << bit) != 0
}

pub fn r633kr_571430_tick(counter: u32) -> (u32, bool) {
    if counter != 0 {
        (counter - 1, true)
    } else {
        (counter.wrapping_sub(1), false)
    }
}

// ---------------------------------------------------------------------------
// 4A89E0 -- record line: two color variants, optional suffix timer modulo 30
// ---------------------------------------------------------------------------
pub const R633KR_4A89E0_COLOR_BASE: u32 = 0xFF34_F9D5;
pub const R633KR_4A89E0_COLOR_ALT: u32 = 0xFFFF_E440;
pub const R633KR_4A89E0_PERIOD: u32 = 30;
pub const R633KR_4A89E0_HALF: u32 = 15;

pub fn r633kr_4a89e0_color(a2_nonzero: bool) -> u32 {
    if a2_nonzero {
        R633KR_4A89E0_COLOR_ALT
    } else {
        R633KR_4A89E0_COLOR_BASE
    }
}

pub fn r633kr_4a89e0_next_index(dword92: u32) -> u32 {
    ((dword92 >> 16) + 1) % R633KR_4A89E0_PERIOD
}

pub fn r633kr_4a89e0_show_suffix(dword92: u32) -> bool {
    (dword92 >> 16) < R633KR_4A89E0_HALF
}

pub fn r633kr_4a89e0_x(x0: i16, prefix_w: i32) -> i32 {
    x0 as i32 + prefix_w + 10
}

// ---------------------------------------------------------------------------
// 48E130 -- audio segment pump (4 segments, 35 tick dwell)
// ---------------------------------------------------------------------------
pub const R633KR_48E130_TICK_LIMIT: u32 = 35;
pub const R633KR_48E130_SEGMENTS: u32 = 4;

pub fn r633kr_48e130_arm(ce4: u32, cd8: u32, a: bool, b: bool) -> bool {
    ce4 == 0 && cd8 != 0 && (a || b)
}

pub fn r633kr_48e130_count(cd8: u32, ce4: u32, b: bool) -> bool {
    cd8 != 0 && b && ce4 != 0
}

pub fn r633kr_48e130_expired(ticks: u32) -> bool {
    ticks > R633KR_48E130_TICK_LIMIT
}

pub fn r633kr_48e130_next_segment(count: u32) -> (u32, bool) {
    let next = count + 1;
    if next >= R633KR_48E130_SEGMENTS {
        (0, true)
    } else {
        (next, false)
    }
}

// ---------------------------------------------------------------------------
// 4A7470 -- record row slide in/out
// ---------------------------------------------------------------------------
pub fn r633kr_4a7470_limit(a42: i16, table: u16) -> i16 {
    (214 - a42 as i32).max(table as i32) as i16
}

pub fn r633kr_4a7470_grow(cur: i16, limit: i16) -> Option<i16> {
    if cur < limit {
        Some(cur.wrapping_add(12).min(limit))
    } else {
        None
    }
}

pub fn r633kr_4a7470_shrink(cur: i16, floor: i16) -> Option<i16> {
    if cur > floor {
        Some(cur.wrapping_sub(12).max(floor))
    } else {
        None
    }
}

pub fn r633kr_4a7470_x(a42: i16, a40: i16) -> i16 {
    a42.wrapping_add(a40)
}

// ---------------------------------------------------------------------------
// 4F3160 -- profile name loader (66-dword stride table, 1052-byte request block)
// ---------------------------------------------------------------------------
pub const R633KR_4F3160_ENTRY_DWORDS: u32 = 66;
pub const R633KR_4F3160_NAME_DWORD: u32 = 1;
pub const R633KR_4F3160_MAX_OUT: u32 = 1052;

pub fn r633kr_4f3160_gate_open(gate: u32) -> bool {
    gate == 0
}

pub fn r633kr_4f3160_pick(index: u32, max: u32, gate: u32) -> u32 {
    if index > max {
        gate
    } else {
        index
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r633kr_obs(label)
    }

    #[test]
    fn r633kr_table_pins() {
        assert_eq!(R633KR_FUNCS.len(), 24);
        assert_eq!(R633KR_TOTAL_BYTES, 7994);
        let sizes: [u16; 24] = [
            313, 313, 316, 321, 323, 324, 327, 328, 329, 330, 333, 336, 336, 338, 339, 340, 340,
            341, 341, 342, 344, 345, 346, 349,
        ];
        let mut total = 0u32;
        for (i, f) in R633KR_FUNCS.iter().enumerate() {
            assert_eq!(f.size, sizes[i], "{}", f.name);
            assert!(f.name.starts_with("sub_"), "{}", f.name);
            assert!(f.ea >= 0x0040_0000, "{}", f.name);
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert!(f
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert_ne!(f.fnv64, 0, "{}", f.name);
            assert!(f.test.starts_with("r633kr_"), "{}", f.name);
            total += f.size as u32;
        }
        assert_eq!(total, R633KR_TOTAL_BYTES);
        for (i, a) in R633KR_FUNCS.iter().enumerate() {
            for b in &R633KR_FUNCS[i + 1..] {
                assert_ne!(a.name, b.name);
                assert_ne!(a.ea, b.ea);
                assert_ne!(a.test, b.test);
            }
        }
        assert_eq!(R633KR_DUMPS.len(), 7);
        assert_eq!(R633KR_OBS.len(), 81);
        assert_eq!(R633KR_STRS.len(), 23);
        for (i, a) in R633KR_OBS.iter().enumerate() {
            assert!([1, 2, 4].contains(&a.width), "{}", a.label);
            assert_eq!(R633KR_DUMPS.len(), a.vals.len());
            for b in &R633KR_OBS[i + 1..] {
                assert_ne!(a.label, b.label);
            }
            // reads may be deliberately unaligned (e.g. 0x5B8BBE, 0x5B8BD2 high-word reads).
        }
        for (i, a) in R633KR_STRS.iter().enumerate() {
            for b in &R633KR_STRS[i + 1..] {
                assert_ne!(a.label, b.label);
            }
        }
        // the one divergent code range is recorded in the module header.
        assert_eq!(R633KR_FUNCS[11].name, "sub_496260");
        assert_eq!(R633KR_FUNCS[11].size, 336);
        assert_eq!(R633KR_496260_NORMALIZED_DUMPS, 7);
    }

    #[test]
    fn r633kr_47f560_blend() {
        assert_eq!(obs("47F560.bias"), [0xBDCC_CCCD; 7]);
        assert_eq!(f32::from_bits(obs("47F560.bias")[0]), -0.1);
        assert_eq!(obs("47F560.ctx"), [0; 7]);
        assert_eq!(obs("47F560.cache0"), [0; 7]);
        assert_eq!(obs("47F560.cache1"), [0; 7]);
        assert_eq!(R633KR_47F560_EPS_BITS, 0x3DCC_CCCD);
        assert_eq!(f32::from_bits(R633KR_47F560_EPS_BITS), 0.1);
        assert!(r633kr_47f560_renormalize(0.6, 0.5));
        assert!(r633kr_47f560_renormalize(0.5, 0.45));
        assert!(!r633kr_47f560_renormalize(0.5, 0.3));
        assert!(r633kr_47f560_renormalize(1.2, 0.0));
        assert!(r633kr_47f560_cache_hit(0.0, 0.0, 0.0, 0.0));
        assert!(!r633kr_47f560_cache_hit(0.6, 0.4, 0.0, 0.0));
        assert_eq!(r633kr_47f560_snap(0.0, 0.0, 0.0, 0.0), None);
        assert_eq!(
            r633kr_47f560_snap(0.0, 0.3, 0.0, 0.0),
            Some((1.0f32 - 0.1f32, 1))
        );
        assert_eq!(
            r633kr_47f560_snap(0.6, 0.0, 0.0, 0.0),
            Some((1.0f32 - 0.1f32, 0))
        );
    }

    #[test]
    fn r633kr_57bae0_keyframe() {
        let bits = ((obs("57BAE0.unit_hi")[0] as u64) << 32) | obs("57BAE0.unit_lo")[0] as u64;
        assert_eq!(bits, 0x3EEF_FF93_8D54_D68B);
        assert_eq!(obs("57BAE0.unit_lo"), [0x8D54_D68B; 7]);
        assert_eq!(obs("57BAE0.unit_hi"), [0x3EEF_FF93; 7]);
        assert_eq!(r633kr_57bae0_frac(0), 0.0);
        assert!((r633kr_57bae0_frac(0x10000) - 0.999_948_3).abs() < 1e-6);
        assert_eq!(r633kr_57bae0_lerp(10.0, 20.0, 0), 10.0);
        assert!((r633kr_57bae0_lerp(10.0, 20.0, 0x10000) - 19.999_483).abs() < 1e-3);
        assert_eq!(r633kr_57bae0_step(0x1000, 0x1000), (0x2000, 0, true));
        assert_eq!(r633kr_57bae0_step(0x8000, 0x10000), (0x8000, 1, false));
        assert_eq!(r633kr_57bae0_step(0, 0x10000), (0, 1, false));
        assert_eq!(r633kr_57bae0_step(0xFFFE, 4), (2, 1, false));
        assert!(r633kr_57bae0_emits(R633KR_57BAE0_EMIT_PREV));
        assert!(r633kr_57bae0_emits(R633KR_57BAE0_EMIT_CUR));
        assert!(!r633kr_57bae0_emits(0));
    }

    #[test]
    fn r633kr_577220_queue() {
        assert_eq!(R633KR_577220_OFF_DONE, 0x12);
        assert_eq!(R633KR_577220_OFF_CURSOR, 0x70);
        assert_eq!(R633KR_577220_OFF_MARK, 0x94);
        assert_eq!(R633KR_577220_OFF_MARK - R633KR_577220_OFF_CURSOR, 36);
        assert!(!r633kr_577220_prime(true, 3, 5));
        assert!(!r633kr_577220_prime(false, -1, 5));
        assert!(!r633kr_577220_prime(false, 5, 5));
        assert!(r633kr_577220_prime(false, 3, 5));
        assert!(!r633kr_577220_advance(false, false));
        assert!(r633kr_577220_advance(true, false));
        assert!(r633kr_577220_advance(false, true));
        assert_eq!(
            R633KR_FUNCS
                .iter()
                .find(|f| f.name == "sub_577220")
                .unwrap()
                .size,
            316
        );
    }

    #[test]
    fn r633kr_4e5ba0_timeline() {
        assert_eq!(obs("4E5BA0.saved"), [0; 7]);
        assert_eq!(r633kr_4e5ba0_limit(100, 80), 20);
        assert_eq!(r633kr_4e5ba0_limit(50, 50), 0);
        assert_eq!(r633kr_4e5ba0_limit(40, 50), 0);
        assert_eq!(r633kr_4e5ba0_high_word(0x0012_0040), 0x12);
        assert!(!r633kr_4e5ba0_should_copy(0x0012_0000, 100, 80));
        assert!(r633kr_4e5ba0_should_copy(0x0019_0000, 100, 80));
        assert_eq!(r633kr_4e5ba0_priority(false), 3);
        assert_eq!(r633kr_4e5ba0_priority(true), 2);
    }

    #[test]
    fn r633kr_57acec_word() {
        assert_eq!(r633kr_57acec_channel(0, 11, 22), 10);
        assert_eq!(r633kr_57acec_channel(0xFFFF, 7, 200), 199);
        assert_eq!(r633kr_57acec_channel(0x8000, 100, 300), 199);
        assert_eq!(r633kr_57acec_pair(0, [11, 22], [200, 300]), [10, 21]);
        assert_eq!(r633kr_57acec_pair(0xFFFF, [11, 22], [200, 300]), [199, 299]);
        assert_eq!(r633kr_57acec_step(0xFFFE, 4), (2, 1));
        assert_eq!(r633kr_57acec_step(0x1000, 0x1000), (0x2000, 0));
        assert_eq!(r633kr_57acec_step(0x8000, 0x10000), (0x8000, 1));
    }

    #[test]
    fn r633kr_5719b0_server() {
        assert_eq!(obs("5719B0.hi"), [0x1C2; 7]);
        assert_eq!(obs("5719B0.lo"), [0x64; 7]);
        assert_eq!(obs("5719B0.ctx"), [0; 7]);
        assert_eq!(r633kr_str("5719B0.netsrvr"), "NETSRVR");
        assert_eq!(r633kr_5719b0_slot_count(0), 32);
        assert_eq!(r633kr_5719b0_slot_count(64), 64);
        assert_eq!(r633kr_5719b0_object_bytes(32), 3236);
        assert_eq!(r633kr_5719b0_object_bytes(10), 1036);
        assert_eq!(R633KR_5719B0_STATE_BYTES, 52);
        assert_eq!(R633KR_5719B0_NAME_BYTES, 16);
        // the global 450/100 pair is also what the 516170 / 571430 init path reads.
        assert_eq!(obs("5719B0.hi")[0], 450);
        assert_eq!(obs("5719B0.lo")[0], 100);
    }

    #[test]
    fn r633kr_516170_menu() {
        assert_eq!(obs("516170.state"), [0; 7]);
        assert_eq!(obs("516170.view"), [0; 7]);
        assert_eq!(obs("516170.w50e"), [0; 7]);
        assert_eq!(obs("516170.w50c"), [1; 7]);
        assert_eq!(obs("516170.flag"), [0; 7]);
        assert_eq!(obs("516170.arg"), [0; 7]);
        assert_eq!(obs("516170.last"), [0; 7]);
        assert_eq!(obs("516170.base"), [0; 7]);
        assert_eq!(obs("516170.tag"), [0; 7]);
        assert_eq!(r633kr_str("516170.escape"), "escape");
        assert_eq!(r633kr_str("516170.fmt"), "%s %s");
        assert_eq!(r633kr_str("516170.shiftme"), "shiftme");
        assert_eq!(r633kr_516170_init_pair(), (3, 4));
        assert!(!r633kr_516170_seed(true, 0, 1));
        assert!(r633kr_516170_seed(true, 0, 0));
        assert!(!r633kr_516170_fallback(true, 0));
        assert!(!r633kr_516170_fallback(false, 1));
        assert!(r633kr_516170_fallback(false, 0));
        // dumped counter 82650C==1 -> final flag is unconditionally 1.
        assert_eq!(r633kr_516170_flag(false, 0, 1, 0, 0), 1);
        assert_eq!(r633kr_516170_flag(true, 0, 0, 7, 9), 1);
        assert_eq!(r633kr_516170_flag(true, 2, 0, 7, 9), 7);
        assert_eq!(r633kr_516170_flag(false, 0, 0, 7, 9), 9);
    }

    #[test]
    fn r633kr_5593b0_listener() {
        assert_eq!(obs("5593B0.ctx"), [0; 7]);
        let lock = obs("5593B0.lock");
        assert!(lock.iter().all(|&v| v != 0));
        assert_eq!(obs("5593B0.lock")[0], 0x00B4_0FE0);
        assert_eq!(r633kr_str("5593B0.socket"), "socket");
        assert_eq!(R633KR_5593B0_OBJECT_BYTES, 76);
        assert_eq!(R633KR_5593B0_BACKLOG, 5);
        assert_eq!(R633KR_5593B0_NAME_LEN, 16);
        assert_eq!(R633KR_5593B0_SLOTS, 2);
        assert!(r633kr_5593b0_listen_ok(0, 0));
        assert!(!r633kr_5593b0_listen_ok(-1, 0));
        assert!(!r633kr_5593b0_listen_ok(0, 1));
        assert!(r633kr_5593b0_ready(1, 1));
        assert!(!r633kr_5593b0_ready(1, 0));
        assert!(!r633kr_5593b0_ready(0, 0));
    }

    #[test]
    fn r633kr_574aa0_block() {
        assert_eq!(obs("574AA0.heap0"), obs("574AA0.heap1"));
        assert!(obs("574AA0.heap0").iter().all(|&v| v != 0));
        assert_eq!(obs("574AA0.heap2"), [0; 7]);
        assert_eq!(obs("574AA0.heap0")[0], 0x052E_0040);
        assert_eq!(r633kr_574aa0_need(0, 16), 0);
        assert_eq!(r633kr_574aa0_need(1, 16), 16);
        assert_eq!(r633kr_574aa0_need(17, 16), 32);
        assert_eq!(r633kr_574aa0_need(64, 64), 112);
        assert!(!r633kr_574aa0_split(64));
        assert!(r633kr_574aa0_split(65));
    }

    #[test]
    fn r633kr_4a7e10_offsets() {
        assert_eq!(obs("4A7E10.cur"), [0; 7]);
        assert_eq!(r633kr_4a7e10_high16(obs("4A7E10.bbE")[0]), 0x1E);
        assert_eq!(r633kr_4a7e10_high16(obs("4A7E10.be2")[0]), 0x17);
        assert_eq!(r633kr_4a7e10_high16(obs("4A7E10.ae0")[0]), 0x1C);
        assert_eq!(r633kr_4a7e10_high16(obs("4A7E10.ae2")[0]), 0x30);
        assert_eq!(r633kr_4a7e10_high16(obs("4A7E10.bd2")[0]), 0x16);
        assert_eq!(r633kr_4a7e10_high16(obs("4A7E10.bd4")[0]), 0x2A);
        assert_eq!(r633kr_4a7e10_deltas(-1, true), Some((0x1E, 0x17)));
        assert_eq!(r633kr_4a7e10_deltas(-1, false), None);
        let want = [
            (0x1C, 0x16),
            (0x30, 0x2A),
            (0x38, 0x32),
            (0x30, 0x2A),
            (0x1C, 0x16),
            (0x08, 0x02),
            (0x00, -6),
            (0x08, 0x02),
        ];
        for (i, w) in want.iter().enumerate() {
            assert_eq!(r633kr_4a7e10_deltas(i as i32, true), Some(*w));
        }
    }

    #[test]
    fn r633kr_540fc0_alloc() {
        assert_eq!(R633KR_540FC0_OBJECT_BYTES, 112);
        assert_eq!(r633kr_540fc0_field(24), Some(5));
        assert_eq!(r633kr_540fc0_field(26), Some(5));
        assert_eq!(r633kr_540fc0_field(25), Some(260));
        assert_eq!(r633kr_540fc0_field(27), Some(260));
        assert_eq!(r633kr_540fc0_field(23), None);
        assert_eq!(r633kr_540fc0_field(28), None);
        assert_eq!(
            R633KR_FUNCS
                .iter()
                .find(|f| f.name == "sub_540FC0")
                .unwrap()
                .size,
            333
        );
    }

    #[test]
    fn r633kr_496260_graph() {
        assert_eq!(obs("496260.g"), [0; 7]);
        assert_eq!(obs("496260.copy0"), [0; 7]);
        assert_eq!(obs("496260.copy1"), [0; 7]);
        assert_eq!(obs("496260.flags"), [0x8; 7]);
        assert_eq!(obs("496260.fog"), [1; 7]);
        assert_eq!(obs("496260.view"), [0; 7]);
        assert_eq!(obs("496260.z"), [1; 7]);
        assert_eq!(r633kr_str("496260.gamma"), "GAMMA_INTENSITY");
        assert_eq!(r633kr_str("496260.persp"), "GRAPH_PERSP");
        assert_eq!(r633kr_str("496260.lens"), "GRAPH_LENSFLARE");
        assert_eq!(r633kr_str("496260.fog"), "GRAPH_FOG");
        assert_eq!(r633kr_str("496260.wide"), "WIDESCREEN_BUTTON");
        assert_eq!(r633kr_str("496260.car"), "CARSHADE");
        assert_eq!(r633kr_str("496260.zbuf"), "Z_BUFFER");
        assert_eq!(r633kr_str("496260.proj"), "PROJ_TEX");
        assert_eq!(f32::from_bits(R633KR_496260_GAMMA_ARG_BITS), 0.6);
        // dumped 8287C0=8: bit0 clear -> GRAPH_PERSP and CARSHADE flag not set.
        assert!(!r633kr_496260_bit0(obs("496260.flags")[0]));
        assert_eq!(r633kr_496260_graph_name(false), "GRAPH_PERSP");
        assert_eq!(r633kr_496260_graph_name(true), "GRAPH_LENSFLARE");
        assert!(!r633kr_496260_fog_named(obs("496260.fog")[0]));
        assert!(!r633kr_496260_widescreen_keeps(obs("496260.view")[0]));
        assert!(r633kr_496260_clears(obs("496260.z")[0]));
        // The raw dump bodies are the static exe body with three capture patches:
        // +129..135 E9 rel32 90 (hook), +260..267 and +301..308 EB 07 90*5.
        assert_eq!(
            R633KR_496260_PATCH_SLOTS,
            [(129, 135), (260, 267), (301, 308)]
        );
        assert_eq!(
            R633KR_496260_ORIG_SLOT0,
            [0x80, 0x48, 0x08, 0x01, 0x83, 0x3D]
        );
        assert_eq!(
            R633KR_496260_BRANCH_FORCE,
            [0xEB, 0x07, 0x90, 0x90, 0x90, 0x90, 0x90]
        );
        assert_eq!(
            R633KR_496260_ORIG_CMP_8287CC,
            [0x83, 0x3D, 0xCC, 0x87, 0x82, 0x00, 0x00]
        );
        assert_eq!(
            R633KR_496260_HOOK_REL32,
            [
                0x70D8_B0F0,
                0x72FD_B0F0,
                0x72FD_B0F0,
                0x72FD_B0F0,
                0x72FD_B0F0,
                0x72CF_B0F0,
                0x72CF_B0F0
            ]
        );
        assert_eq!(
            R633KR_496260_STATIC_SHA256,
            "7fbd2808cb62c286b0c2ed9c2c4bb43066c5fc4083d5ddc9a18af5740a9b56aa"
        );
        assert_eq!(R633KR_496260_STATIC_FNV64, 0xFCF5_27A4_6A5D_4CD4);
        // Every capture hook jumps to a different trampoline; all other bytes agree.
        assert_ne!(R633KR_496260_HOOK_REL32[0], R633KR_496260_HOOK_REL32[1]);
        assert_ne!(R633KR_496260_HOOK_REL32[1], R633KR_496260_HOOK_REL32[5]);
        // 8287CC=1 in 7/7 -> the forced path is the one the static cmp would take.
        assert_eq!(obs("496260.z")[0], 1);
    }

    #[test]
    fn r633kr_4ec0b0_compact() {
        assert_eq!(R633KR_4EC0B0_QUAD_BASE, 32772);
        assert_eq!(R633KR_4EC0B0_LIMIT, 4095);
        assert_eq!(R633KR_4EC0B0_ENTRY_WORDS, 4);
        assert_eq!(R633KR_4EC0B0_QUAD_BASE / 4, 8193);
        assert!(r633kr_4ec0b0_keep(4096, 4095));
        assert!(!r633kr_4ec0b0_keep(4095, 4095));
        assert!(!r633kr_4ec0b0_keep(0, 4095));
        assert!(r633kr_4ec0b0_followup(4095, 4096));
        assert!(!r633kr_4ec0b0_followup(4095, 4095));
    }

    #[test]
    fn r633kr_54516f_log() {
        assert_eq!(obs("54516F.enable"), [0; 7]);
        assert_eq!(obs("54516F.indent"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs("54516F.buf0"), [0; 7]);
        assert_eq!(r633kr_str("54516F.mode"), "at");
        assert_eq!(r633kr_str("54516F.fmt"), "%s  %lX%lX\n");
        assert!(!r633kr_54516f_enabled(obs("54516F.enable")[0]));
        assert!(r633kr_54516f_enabled(1));
        assert_eq!(
            r633kr_54516f_indent_after(obs("54516F.indent")[0]),
            0xFFFF_FFFE
        );
        assert_eq!(r633kr_54516f_payload_len(5), 5);
        assert_eq!(r633kr_54516f_delta(0x1_0000_0000, 0xFFFF_FFF0), 0x10);
        assert_eq!(r633kr_54516f_delta(0x20, 0x20), 0);
    }

    #[test]
    fn r633kr_4ab2c0_logo() {
        assert_eq!(obs("4AB2C0.a"), [0; 7]);
        assert_eq!(obs("4AB2C0.b"), [0; 7]);
        assert_eq!(r633kr_str("4AB2C0.glow"), "glow");
        assert_eq!(r633kr_str("4AB2C0.nfslogo"), "nfslogo");
        assert_eq!(R633KR_4AB2C0_COL_A, (-1610612640i32) as u32);
        assert_eq!(R633KR_4AB2C0_COL_B, (-1610612656i32) as u32);
        assert_eq!(R633KR_4AB2C0_COL_C, (-805306336i32) as u32);
        assert_eq!(R633KR_4AB2C0_COL_D, (-805306352i32) as u32);
        assert!(r633kr_4ab2c0_logo_branch(
            obs("4AB2C0.a")[0],
            obs("4AB2C0.b")[0]
        ));
        assert!(r633kr_4ab2c0_logo_branch(0, 5));
        assert!(!r633kr_4ab2c0_logo_branch(1, 5));
        assert_eq!(r633kr_4ab2c0_box(0, 0), (32, 32));
        assert_eq!(r633kr_4ab2c0_box(16, 0), (16, 32));
        assert_eq!(r633kr_4ab2c0_text_color(0x00FF_0000), 0xFFFF_FFFF);
        assert_eq!(r633kr_4ab2c0_text_color(0x0001_0000), 0x01FF_FFFF);
        assert_eq!(r633kr_4ab2c0_text_color(0), 0x00FF_FFFF);
    }

    #[test]
    fn r633kr_41eeb0_sheet() {
        assert_eq!(R633KR_41EEB0_MAX_WIDTH, 400);
        assert_eq!(r633kr_41eeb0_width(0), 6);
        assert_eq!(r633kr_41eeb0_width(6), 6);
        assert_eq!(r633kr_41eeb0_width(400), 400);
        assert_eq!(r633kr_41eeb0_width(401), 6);
        assert_eq!(r633kr_41eeb0_width(65535), 6);
        assert_eq!(r633kr_41eeb0_plan(5, 0, 7, false), Some((1, 10922, 7, 24)));
        assert_eq!(r633kr_41eeb0_plan(5, 0, 24, true), None);
        assert_eq!(r633kr_41eeb0_plan(5, 0, 24, false), Some((0, 0, 0, 24)));
        assert_eq!(r633kr_41eeb0_plan(5, 6, 3, true), Some((0, 32768, 3, 24)));
        assert_eq!(r633kr_41eeb0_plan(3, 8, 16, true), None);
        assert_eq!(
            r633kr_41eeb0_plan(3, 8, 12, false),
            Some((1, 32768, 12, 16))
        );
    }

    #[test]
    fn r633kr_548c58_batch() {
        assert_eq!(r633kr_548c58_alloc_bytes(0), 20000);
        assert_eq!(r633kr_548c58_alloc_bytes(100), 20800);
        assert_eq!(r633kr_548c58_alloc_bytes(1), 20008);
        assert_eq!(R633KR_548C58_ALLOC_FLAGS, 0x3000);
        assert_eq!(R633KR_548C58_PROTECT, 4);
        assert_eq!(r633kr_548c58_span(100, 2, 10), 9);
        assert_eq!(r633kr_548c58_span(100, 0, 10), 11);
        assert_eq!(r633kr_548c58_span(100, 5, 0), 100);
        assert!(r633kr_548c58_flip(1));
        assert!(!r633kr_548c58_flip(2));
        assert!(!r633kr_548c58_flip(0));
        assert_eq!(
            R633KR_FUNCS
                .iter()
                .find(|f| f.name == "sub_548C58")
                .unwrap()
                .size,
            340
        );
    }

    #[test]
    fn r633kr_46bb20_gain() {
        assert_eq!(obs("46BB20.reset"), [0; 7]);
        assert_eq!(
            obs("46BB20.prev0"),
            [0x10D6, 0x10D5, 0xFFFF_FFFF, 0x10D7, 0x10D4, 0x100B, 0x0]
        );
        assert!(obs("46BB20.fn").iter().all(|&v| v != 0));
        assert_eq!(obs("46BB20.fn")[0], 0x7122_1360);
        assert_eq!(r633kr_46bb20_reset(0), None);
        assert_eq!(r633kr_46bb20_reset(1), Some((104, 0)));
        assert_eq!(r633kr_46bb20_gain_event(1, 2), (2, Some(2)));
        assert_eq!(r633kr_46bb20_gain_event(2, 2), (2, None));
        assert_eq!(r633kr_46bb20_gain_event(3, 0), (0, Some(0)));
        assert_eq!(r633kr_46bb20_gain_event(0, 0), (0, None));
    }

    #[test]
    fn r633kr_57a6b0_byte() {
        assert_eq!(r633kr_57a6b0_channel(0, 11, 22), 10);
        assert_eq!(r633kr_57a6b0_channel(0x8000, 0, 100), 50);
        assert_eq!(r633kr_57a6b0_channel(0xFFFF, 7, 200), 199);
        assert_eq!(r633kr_57a6b0_channel(0x8000, 100, 100), 99);
        assert_eq!(r633kr_57a6b0_pair(0x8000, [0, 100], [100, 0]), [50, 49]);
        assert_eq!(r633kr_57a6b0_step(0x1000, 0x1000), (0x2000, 0, true));
        assert_eq!(r633kr_57a6b0_step(0x8000, 0x10000), (0x8000, 1, false));
        assert_eq!(r633kr_57a6b0_step(0xFFFE, 4), (2, 1, false));
    }

    #[test]
    fn r633kr_571430_retry() {
        assert_eq!(obs("571430.reset"), [0x64; 7]);
        assert_eq!(r633kr_571430_retry_state(0, 100), (100, true));
        assert_eq!(r633kr_571430_retry_state(1, 100), (100, true));
        assert_eq!(r633kr_571430_retry_state(2, 100), (1, false));
        assert_eq!(r633kr_571430_retry_state(5, 100), (4, false));
        assert!(r633kr_571430_slot_active(0b1010, 1));
        assert!(r633kr_571430_slot_active(0b1010, 3));
        assert!(!r633kr_571430_slot_active(0b1010, 0));
        assert_eq!(r633kr_571430_tick(1), (0, true));
        assert_eq!(r633kr_571430_tick(2), (1, true));
        assert_eq!(r633kr_571430_tick(0), (0xFFFF_FFFF, false));
    }

    #[test]
    fn r633kr_4a89e0_text() {
        assert_eq!(r633kr_str("4A89E0.asc"), "_");
        assert_eq!(r633kr_4a89e0_color(false), 0xFF34_F9D5);
        assert_eq!(r633kr_4a89e0_color(true), 0xFFFF_E440);
        assert_eq!(R633KR_4A89E0_COLOR_BASE, (-13305387i32) as u32);
        assert_eq!(R633KR_4A89E0_COLOR_ALT, (-7104i32) as u32);
        assert_eq!(r633kr_4a89e0_next_index(0), 1);
        assert_eq!(r633kr_4a89e0_next_index(14 << 16), 15);
        assert_eq!(r633kr_4a89e0_next_index(29 << 16), 0);
        assert!(r633kr_4a89e0_show_suffix(14 << 16));
        assert!(!r633kr_4a89e0_show_suffix(15 << 16));
        assert_eq!(r633kr_4a89e0_x(100, 20), 130);
    }

    #[test]
    fn r633kr_48e130_audio() {
        assert_eq!(obs("48E130.ce4"), [0; 7]);
        assert_eq!(obs("48E130.obj"), [0x6A4BCC; 7]);
        assert_eq!(obs("48E130.cd8"), [0; 7]);
        assert_eq!(obs("48E130.cdc"), [0; 7]);
        assert_eq!(obs("48E130.cd4"), [0; 7]);
        assert_eq!(obs("48E130.ce4b"), [0; 7]);
        assert_eq!(obs("48E130.ce0"), [0; 7]);
        assert_eq!(r633kr_str("48E130.b00"), "B00");
        assert_eq!(
            r633kr_str("48E130.next"),
            "going to next audio segment %d\n"
        );
        assert_eq!(R633KR_48E130_TICK_LIMIT, 35);
        assert_eq!(R633KR_48E130_SEGMENTS, 4);
        assert!(!r633kr_48e130_arm(0, 0, false, false));
        assert!(r633kr_48e130_arm(0, 1, true, false));
        assert!(!r633kr_48e130_arm(1, 1, true, true));
        assert!(r633kr_48e130_count(1, 1, true));
        assert!(!r633kr_48e130_count(0, 1, true));
        assert!(!r633kr_48e130_expired(35));
        assert!(r633kr_48e130_expired(36));
        assert_eq!(r633kr_48e130_next_segment(3), (0, true));
        assert_eq!(r633kr_48e130_next_segment(2), (3, false));
        assert_eq!(r633kr_48e130_next_segment(0), (1, false));
    }

    #[test]
    fn r633kr_4a7470_slide() {
        let label = |p: &str, i: usize| format!("4A7470.{p}.{i:02}");
        for d in 0..7 {
            let mut w58 = [0u32; 11];
            let mut w6e = [0u32; 11];
            for i in 0..11 {
                w58[i] = r633kr_obs(&label("w58", i))[d];
                w6e[i] = r633kr_obs(&label("w6e", i))[d];
            }
            if d == 5 {
                assert_eq!(w58, [19, 27, 37, 47, 58, 68, 78, 88, 98, 108, 118]);
                assert_eq!(w6e, [335, 375, 415, 455, 495, 535, 575, 615, 655, 695, 735]);
            } else {
                assert_eq!(w58, [6; 11]);
                assert_eq!(w6e, [90; 11]);
            }
        }
        assert_eq!(r633kr_4a7470_limit(200, 19), 19);
        assert_eq!(r633kr_4a7470_limit(200, 6), 14);
        assert_eq!(r633kr_4a7470_limit(100, 6), 114);
        assert_eq!(r633kr_4a7470_grow(20, 32), Some(32));
        assert_eq!(r633kr_4a7470_grow(20, 40), Some(32));
        assert_eq!(r633kr_4a7470_grow(40, 40), None);
        assert_eq!(r633kr_4a7470_shrink(100, 80), Some(88));
        assert_eq!(r633kr_4a7470_shrink(85, 80), Some(80));
        assert_eq!(r633kr_4a7470_shrink(80, 80), None);
        assert_eq!(r633kr_4a7470_x(100, 20), 120);
    }

    #[test]
    fn r633kr_4f3160_profile() {
        assert_eq!(obs("4F3160.gate"), [0; 7]);
        assert_eq!(obs("4F3160.max"), [0; 7]);
        assert_eq!(obs("4F3160.fn"), [0; 7]);
        assert_eq!(obs("4F3160.tbl0"), [0; 7]);
        assert_eq!(obs("4F3160.tbl4"), [0; 7]);
        assert_eq!(r633kr_str("4F3160.e6"), "");
        assert_eq!(r633kr_str("4F3160.e7"), "");
        assert_eq!(r633kr_str("4F3160.e8"), "");
        assert_eq!(R633KR_4F3160_ENTRY_DWORDS, 66);
        assert_eq!(R633KR_4F3160_ENTRY_DWORDS * 4, 264);
        assert_eq!(R633KR_4F3160_NAME_DWORD, 1);
        assert_eq!(R633KR_4F3160_MAX_OUT, 1052);
        assert!(r633kr_4f3160_gate_open(obs("4F3160.gate")[0]));
        assert!(!r633kr_4f3160_gate_open(1));
        assert_eq!(r633kr_4f3160_pick(5, 0, 0), 0);
        assert_eq!(r633kr_4f3160_pick(0, 0, 0), 0);
        assert_eq!(r633kr_4f3160_pick(2, 10, 0), 2);
    }
}
