//! Round 622 Batch GW -- dump-numeric alignment of 14 T1 functions (147-148 B).
//!
//! Evidence: every code byte, direct `call rel32` target, immediate and quoted
//! global below comes from the seven sparse read-only dumps (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`)
//! read through `tools/research/dump_align_kit.py` (ranges sidecars; never
//! indexed by VA). All 14 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea, size)["same"] == true`).
//!
//! Byte-level notes where the Hex-Rays listing is incomplete:
//! * `sub_415D60` also reads `dword_5CCE24` and stores a dead local (`0x4E`/`0x4F`)
//!   before the `dword_87EE74 + 1 < 14` gate; the local is never read again.
//! * `sub_4F2790` passes three arguments to `sub_4F25A0`: eax=9600, edx=100, ebx=8.
//! * `sub_53ABF0` begins with a `0x404`-byte fill at `0x8AF558` (x86 `memset` with
//!   the caller's BL); the saved `ecx` argument is not read by the body.
//! * `sub_55E7F0` pushes `-6` for `GetWindowLongA` across the `sub_54F8C0` call.

#![allow(dead_code)]

pub const R622GW_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R622GW_NAMES: [&str; 14] = [
    "sub_411190",
    "sub_415D60",
    "sub_418E70",
    "sub_431A10",
    "sub_4889F0",
    "sub_4F2790",
    "sub_507610",
    "sub_518BD0",
    "sub_522AD0",
    "sub_52B360",
    "sub_5339E0",
    "sub_53ABF0",
    "sub_55E7F0",
    "sub_572250",
];

pub const R622GW_EAS: [u32; 14] = [
    0x0041_1190,
    0x0041_5D60,
    0x0041_8E70,
    0x0043_1A10,
    0x0048_89F0,
    0x004F_2790,
    0x0050_7610,
    0x0051_8BD0,
    0x0052_2AD0,
    0x0052_B360,
    0x0053_39E0,
    0x0053_ABF0,
    0x0055_E7F0,
    0x0057_2250,
];

pub const R622GW_SIZES: [u16; 14] = [
    148, 147, 147, 148, 148, 148, 148, 148, 148, 147, 147, 147, 147, 148,
];

pub const R622GW_SHA256: [&str; 14] = [
    "b17484883d2fbaa978ac7a80e6d448307a9e8b83515649272ff87ecf7115a3cb",
    "41bacf347c304461e5e9013300099d1557bd92919c2cbfb831558ba96fce7d2a",
    "238462643344dc5e2211a89bb3d33684f65552bd0040411cb9ab1b95af4f7622",
    "72a68c1e37bbcebe678476672eacc13cba399fd333226c26e2bcc6c5399c755e",
    "e5c5dbd573e7bf61eb2ce89bd53479b7e38d1eabaf3329f6186acefd3f60e3d3",
    "0ed7ff66625c700eb2550f21c38eb9348c1f2741f561e26c2043389d6d659570",
    "94ecc1c847f80a9c5ff82dd1a7dac2bde83668a6a84fa0e9b880758b5d32d442",
    "ffc4c9d32a29851b9d61c7e31d23f27b1f6e654703e9d747d23b4b1934926ae6",
    "7363840e8655c67aa9b85ea511256e771538b1a965c7b6536114349e8166df7a",
    "ce20a9f22de69f9e498898dfb7980d59ed9346cb5485b75977740163a3043569",
    "c183a258d1dc8befc775535220c0c435a43535481cd8ae61730bab449cc78c5d",
    "3e08c76d276811312b1cd6f2dea0e3819aaf19bd8b09ff1213918ca834cac586",
    "d80d75b54aa2b4a428462d4b5f9954f08c3969fe889cd0be9dfacc2536a4b0b7",
    "3b368c824dd78bbc0b6ff0ac6f5ead988c7e9fa12488127a1bc8547c5cd304b6",
];

pub const R622GW_FNV64: [u64; 14] = [
    0xEDB5_C9E0_F1DE_41E0,
    0x4A4D_EC1E_E4E9_5E42,
    0xDE76_4407_275A_89F7,
    0x6D29_3BBD_B092_82AC,
    0x9262_F8E2_C597_66C3,
    0x8C47_2570_44FD_A994,
    0x072F_F997_6860_4EB0,
    0xAD2A_EA42_237B_6494,
    0x7B2B_F781_82E0_F5B3,
    0x728C_860A_7D53_80FA,
    0xF97B_214E_290A_6BCD,
    0x321D_A892_8A07_22F0,
    0x05CF_ECB6_83C7_0D44,
    0x4C12_F2E7_B8DD_BA86,
];

pub const R622GW_CODE_HEX: [&str; 14] = [
    "525589e583ec0c8945f48b45f4f680aa050000017407ba01000000eb0231d28b45f48b80f8000000e8d3b300008b45f4d8a81808000083ec04db1c24588945fcdb45fcd95df8d945f8d9e1d95df8817df80000a0407e38d945f8d80d00185900d9e8dee18b45f4d88804080000d998040800008b45f481b8040800000c9356417d0d8b45f4c780040800000c93564189ec5d5ac3",
    "5351525589e583ec088945f8a124ce5c0085c0764583f8017449a174ee87004083f80e7d1b8b55f8b851000000e88ed6ffff31dbba0200000031c0e890d5ffffa174ee870083c00283f80e7d3f31c0e82cd5ffff85c07414eb32c745fc4f000000ebb7c745fc4e000000ebaee81fe1ffffbb4c00000031c931d231c0e86fd7ffff31db31d231c0e844d5ffff89ec5d5a595bc3",
    "5589e583ec1c8945e48955e88b45e48b80f80000008945fce8d3feffff01c08945f031d28955eceb068b45ecff45ec8b45ec3b057c1a66007d538b45ec8b0485481c66008945f88b45f8f680c40600001074d68b55fc8b45f88b80f8000000e8ec3a00008945f4837df4007e058b45f4eb058b45f4f7d88b55e883c2160355f039d07da5b80100000089ec5dc331c089ec5dc3",
    "56575589e583ec148945ec8955f0895df4894df8e8f7fdffff8945fc837dfc00750431c0eb688b75ec8b7dfc578a0688073c0074108a460183c60288470183c7023c0075e85f8b45f08b55fc8942208b45f48b55fc8942248b45f883782800740c8b55f88b52288b45fc89422c8b55f88b52288b45fc8950288b45f88b55fc89422c8b45fc8b55f88942288b45fc89ec5d5f5ec3",
    "5589e583ec148945ec8955f031d28955fc8955f88b45ec8b80d40000008945f48b45fc3b45f0741c837df40074168b45f48945f88b45f48b008945f48b45fcff45fcebdc8b45fc3b45f0740631c089ec5dc3837df80075108b45f48b008b55ec8982d4000000eb0a8b45f48b108b45f889108b45f4e8c6f2ffff8b45ecff88840000008b45ece8d5faffffb80100000089ec5dc3",
    "5351525589e583ec10a198395c008945f0ba100000008b0d40448200891598395c0085c9750ae8d52c0600a340448200833dfc3d820000754cc745f480250000c745f864000000c745fc08000000ba0100000089151c658200b899a35900e88d550600b89da35900e8536f060085c074068915043e82008b5dfc8b55f88b45f4e88bfdffff8b45f0a398395c0089ec5d5a595bc3",
    "5589e583ec048945fc8b45fcd900d84d088b450cd9188b45fcd94004d84d088b450cd958048b45fcd94008d84d088b450cd958088b45fcd9400cd84d088b450cd9580c8b45fcd94010d84d088b450cd958108b45fcd94014d84d088b450cd958148b45fcd94018d84d088b450cd958188b45fcd9401cd84d088b450cd9581c8b45fcd94020d84d088b450cd9582089ec5dc20800",
    "5351525589e583ec048945fc837dfc0074278b55fcbb4f000000b8d8288500b9d8288500e82744030030e4890dcc288500882527298500eb0fb816020000e86d740100a3cc288500b8fd020000e85e74010068708c51006a00b9d02885006a00bb01000000bacc2885006a00a3d028850089d8e8b88df6ff8b1d341b82008b15301b820031c0d1fbe8b33afdff89ec5d5a595bc3",
    "53515589e583ec0c8945f88955f48b45f8ba0100000005f8000000e8906df1ff8b55f88982740200008b45f88b8074020000e8a9abfeff8b45f483c0388b4df483c1448b5df883c3088b55f86a0083c234508b45f88b8000030000e8b0e8fcffd95dfc8b45fc8b55f88982f00100008b45f8d980dc000000dc1d5eed5900dfe09e730b8b55f48b45f8e812ffffff89ec5d595bc3",
    "525589e583ec048945fc8b155c3b85008b45fc8990580200008b45fcc7805c020000000000008b45fcc78064020000000000008b45fcc7806c020000000000008b45fcc78074020000000000008b45fcc78060020000000000008b45fcc78068020000000000008b45fcc78070020000000000008b45fcc78078020000000000008b45fcc780a00200000000000089ec5d5ac3",
    "5589e583ec208945e08955e4885df8884dfc8b55e48b45e0e8639501008945e88b45e883c0108945ec8b45e88b5002c1fa108b45e88b4004c1f8100fafd08955f0c06df803c06dfc03c06d080331d28955f4eb068b45f4ff45f48b45f43b45f07d2b31c08a45f8c1e00a80cc8089c231c08a45fcc1e00509c231c08a450809c28b45f401c00345ec668910ebc789ec5dc20400",
    "5351525589e583ec088945f831d28955fcba04040000b858f58a00e87cd00000a18cf08a008b108d04d500000000bbf0c2530001d031c9c1e00531d20590f08a00e8faa9faff833d1c658200027410a158f58a00c704855cf58a00ffffffffa18cf08a00833801750f8b55f8bb5cf58a00b802000000eb0d8b55f8bb5cf58a00b801000000e8b648f1ff8b45fc89ec5d5a595b",
    "53515289c331d2891588eb9e00833dcc5e5c00ff7509b80a0000005a595bc36afae8aa10ffff502eff15bcf75800ba0100000089c1e86600000089c285c0753ae8db02000085c0743ce8a2030000e87dfeffffb8f4010000e8437ffeff89da89c8e83a00000083f80a741ae8b002000085c074a231c05a595bc3e851feffff89d05a595bc3e846feffffb80a0000005a595bc3",
    "535152558b1598765c0031db85d2740cbb0100000089d85d5a595bc36828ab5a002eff15d4f55800a398765c0085c07513891d94765c00891d90765c0089d85d5a595bc3576838ab5a00502eff1598f55800684cab5a008b3d98765c0057a390765c002eff1598f558008b2d90765c00a394765c0085ed741185c0740dbb010000005f89d85d5a595bc331db5f89d85d5a595bc3",
];

pub const R622GW_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[(0x28, 0x0041_C590)],
    &[
        (0x2D, 0x0041_3420),
        (0x3B, 0x0041_3330),
        (0x4F, 0x0041_32E0),
        (0x6C, 0x0041_3EF0),
        (0x7C, 0x0041_3550),
        (0x87, 0x0041_3330),
    ],
    &[(0x18, 0x0041_8D60), (0x5F, 0x0041_C9C0)],
    &[(0x14, 0x0043_1820)],
    &[(0x75, 0x0048_7D30), (0x86, 0x0048_8550)],
    &[
        (0x26, 0x0055_5490),
        (0x5E, 0x0055_7D80),
        (0x68, 0x0055_9750),
        (0x80, 0x004F_25A0),
    ],
    &[],
    &[
        (0x24, 0x0054_D020),
        (0x3E, 0x0053_0080),
        (0x4D, 0x0053_0080),
        (0x73, 0x0048_1A00),
        (0x88, 0x004E_C710),
    ],
    &[
        (0x1B, 0x0043_9880),
        (0x32, 0x0050_D6B0),
        (0x5B, 0x004F_13E0),
        (0x89, 0x0052_2A70),
    ],
    &[],
    &[(0x18, 0x0054_CF60)],
    &[
        (0x1B, 0x0054_7C8C),
        (0x41, 0x004E_5630),
        (0x85, 0x0044_F530),
    ],
    &[
        (0x21, 0x0054_F8C0),
        (0x35, 0x0055_E890),
        (0x40, 0x0055_EB10),
        (0x49, 0x0055_EBE0),
        (0x4E, 0x0055_E6C0),
        (0x58, 0x0054_6790),
        (0x61, 0x0055_E890),
        (0x6B, 0x0055_EB10),
        (0x7A, 0x0055_E6C0),
        (0x85, 0x0055_E6C0),
    ],
    &[],
];

// ---- dump observations (identical in 7/7 dumps unless stated otherwise) ----

pub const R622GW_FLT_591800_BITS: u32 = 0x3BA3_D70A; // 0.005f
pub const R622GW_411190_THRESHOLD_BITS: u32 = 0x40A0_0000; // 5.0f
pub const R622GW_411190_FLOOR_BITS: u32 = 0x4156_930C; // 13.4109f
pub const R622GW_415D60_COUNTER: [u32; 7] = [0; 7]; // 0x87EE74
pub const R622GW_415D60_MODE: [u32; 7] = [0; 7]; // 0x5CCE24
pub const R622GW_418E70_COUNT: [u32; 7] = [0; 7]; // 0x661A7C
pub const R622GW_418E70_TABLE: [u32; 7] = [0; 7]; // 0x661C48[0]
pub const R622GW_4F2790_GLOBALS: [[u32; 5]; 7] = [[0; 5]; 7]; // 5C3998,824440,823DFC,82651C,823E04
pub const R622GW_4F2790_IPX: &str = "IPX"; // 0x59A399
pub const R622GW_4F2790_TCP: &str = "TCP gather"; // 0x59A39D
pub const R622GW_518BD0_PAIR: [[u32; 2]; 7] = [
    [365, 460],
    [365, 460],
    [365, 460],
    [365, 460],
    [365, 460],
    [359, 202],
    [56, 103],
]; // 0x821B30, 0x821B34
pub const R622GW_522AD0_THRESHOLD_BITS: u64 = 0x402E_0000_0000_0000; // 15.0
pub const R622GW_52B360_VALUE: [u32; 7] = [559, 466, 468, 669, 674, 0, 470]; // 0x853B5C
pub const R622GW_5339E0_PALETTE_INDEX: u32 = 0; // 0x7C4D24
pub const R622GW_5339E0_PALETTE: [u8; 3] = [0xC6, 0xCF, 0xD2]; // 0x7C4D8C/8D/8E
pub const R622GW_53ABF0_INDEX: u32 = 0; // *0x8AF088 via 0x8AF08C
pub const R622GW_55E7F0_WINDOW_MODE: i32 = -1; // 0x5C5ECC
pub const R622GW_572250_FUNCS: [&str; 3] = [
    "rasapi32.dll",
    "RasEnumConnectionsA",
    "RasGetProjectionInfoA",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn r622gw_decode(hex: &str) -> Vec<u8> {
        assert_eq!(hex.len() % 2, 0);
        hex.as_bytes()
            .chunks_exact(2)
            .map(|p| {
                assert!(p
                    .iter()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b)));
                let hi = (p[0] as char).to_digit(16).unwrap() as u8;
                let lo = (p[1] as char).to_digit(16).unwrap() as u8;
                (hi << 4) | lo
            })
            .collect()
    }

    fn r622gw_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r622gw_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r622gw_find(code: &[u8], pat: &[u8]) -> usize {
        code.windows(pat.len())
            .position(|w| w == pat)
            .unwrap_or_else(|| panic!("pattern {:02X?} not found", pat))
    }

    fn r622gw_count(code: &[u8], pat: &[u8]) -> usize {
        code.windows(pat.len()).filter(|w| *w == pat).count()
    }

    #[test]
    fn r622gw_code_table_matches_dump_constants() {
        assert_eq!(
            R622GW_DUMPS,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog",
                "pause"
            ]
        );
        assert_eq!(R622GW_NAMES.len(), 14);
        assert_eq!(R622GW_EAS.len(), 14);
        assert_eq!(R622GW_SIZES.len(), 14);
        assert_eq!(R622GW_SHA256.len(), 14);
        assert_eq!(R622GW_FNV64.len(), 14);
        assert_eq!(R622GW_CODE_HEX.len(), 14);
        assert_eq!(R622GW_DIRECT_CALLS.len(), 14);

        let mut calls = 0usize;
        let mut total = 0usize;
        for i in 0..14 {
            let code = r622gw_decode(R622GW_CODE_HEX[i]);
            assert_eq!(code.len(), R622GW_SIZES[i] as usize, "{}", R622GW_NAMES[i]);
            assert_eq!(r622gw_fnv64(&code), R622GW_FNV64[i], "{}", R622GW_NAMES[i]);
            assert_eq!(R622GW_SHA256[i].len(), 64);
            assert!(R622GW_SHA256[i]
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            for &(off, target) in R622GW_DIRECT_CALLS[i] {
                assert_eq!(
                    r622gw_call_target(&code, R622GW_EAS[i], off as usize),
                    Some(target),
                    "{} call +{:#x}",
                    R622GW_NAMES[i],
                    off
                );
                calls += 1;
            }
            total += code.len();
        }
        assert_eq!(
            calls,
            1 + 6 + 2 + 1 + 2 + 4 + 0 + 5 + 4 + 0 + 1 + 3 + 10 + 0
        );
        assert_eq!(calls, 39);
        assert_eq!(total, 6 * 147 + 8 * 148);
        assert_eq!(total, 2066);
        assert_eq!(R622GW_SIZES.iter().filter(|&&s| s == 147).count(), 6);
        assert_eq!(R622GW_SIZES.iter().filter(|&&s| s == 148).count(), 8);
        assert_eq!(R622GW_EAS[0], 0x0041_1190);
        assert_eq!(R622GW_SIZES[0], 148);
        assert_eq!(R622GW_EAS[13], 0x0057_2250);
        assert_eq!(R622GW_SIZES[13], 148);
        assert_eq!(
            R622GW_SHA256[0],
            "b17484883d2fbaa978ac7a80e6d448307a9e8b83515649272ff87ecf7115a3cb"
        );
        assert_eq!(R622GW_FNV64[0], 0xEDB5_C9E0_F1DE_41E0);
        assert_eq!(
            R622GW_SHA256[13],
            "3b368c824dd78bbc0b6ff0ac6f5ead988c7e9fa12488127a1bc8547c5cd304b6"
        );
        assert_eq!(R622GW_FNV64[13], 0x4C12_F2E7_B8DD_BA86);
    }

    #[test]
    fn r622gw_411190_truncates_delta_decays_above_5_and_clamps_floor() {
        assert_eq!(R622GW_FLT_591800_BITS, 0x3BA3_D70A);
        assert_eq!(f32::from_bits(R622GW_FLT_591800_BITS), 0.005_f32);
        assert_eq!(R622GW_411190_THRESHOLD_BITS, 0x40A0_0000);
        assert_eq!(f32::from_bits(R622GW_411190_THRESHOLD_BITS), 5.0_f32);
        assert_eq!(R622GW_411190_FLOOR_BITS, 0x4156_930C);
        assert!((f32::from_bits(R622GW_411190_FLOOR_BITS) - 13.4109_f32).abs() < 1e-5);

        fn tick(raw_delta: f32, current: f32) -> f32 {
            let truncated = (raw_delta as i32) as f32;
            let magnitude = truncated.abs();
            if magnitude > f32::from_bits(R622GW_411190_THRESHOLD_BITS) {
                let mut v = (1.0 - magnitude * f32::from_bits(R622GW_FLT_591800_BITS)) * current;
                if v < f32::from_bits(R622GW_411190_FLOOR_BITS) {
                    v = f32::from_bits(R622GW_411190_FLOOR_BITS);
                }
                v
            } else {
                current
            }
        }
        assert_eq!(tick(5.0, 100.0), 100.0);
        assert_eq!(tick(-5.0, 100.0), 100.0);
        assert_eq!(tick(5.9, 100.0), 100.0); // (int) truncation happens before fabs
        assert!((tick(6.0, 100.0) - 97.0).abs() < 1e-4);
        assert!((tick(-6.0, 100.0) - 97.0).abs() < 1e-4);
        assert!((tick(10.0, 100.0) - 95.0).abs() < 1e-4);
        assert_eq!(tick(100.0, 10.0), f32::from_bits(R622GW_411190_FLOOR_BITS));
        assert_eq!(tick(5.0, 0.0), 0.0);

        let code = r622gw_decode(R622GW_CODE_HEX[0]);
        assert_eq!(
            r622gw_find(&code, &[0xF6, 0x80, 0xAA, 0x05, 0, 0, 0x01]),
            13
        );
        assert_eq!(r622gw_find(&code, &[0x8B, 0x80, 0xF8, 0, 0, 0]), 34);
        assert_eq!(r622gw_find(&code, &[0xD8, 0xA8, 0x18, 0x08, 0, 0]), 48);
        assert_eq!(
            r622gw_find(&code, &[0x81, 0x7D, 0xF8, 0, 0, 0xA0, 0x40]),
            78
        );
        assert_eq!(r622gw_find(&code, &[0xD8, 0x0D, 0, 0x18, 0x59, 0]), 90);
        assert_eq!(r622gw_find(&code, &[0xD8, 0x88, 0x04, 0x08, 0, 0]), 103);
        assert_eq!(r622gw_find(&code, &[0xD9, 0x98, 0x04, 0x08, 0, 0]), 109);
        assert_eq!(
            r622gw_find(
                &code,
                &[0x81, 0xB8, 0x04, 0x08, 0, 0, 0x0C, 0x93, 0x56, 0x41]
            ),
            118
        );
        assert_eq!(
            r622gw_find(
                &code,
                &[0xC7, 0x80, 0x04, 0x08, 0, 0, 0x0C, 0x93, 0x56, 0x41]
            ),
            133
        );
    }

    #[test]
    fn r622gw_415d60_counter_gates_and_dispatch_chain() {
        assert_eq!(R622GW_415D60_COUNTER, [0u32; 7]);
        assert_eq!(R622GW_415D60_MODE, [0u32; 7]);

        fn step(counter: u32, probe_4132e0: u32) -> (u32, Vec<u32>) {
            let mut log = Vec::new();
            if counter + 1 < 14 {
                log.push(0x0041_3420);
                log.push(0x0041_3330);
            }
            let result = counter + 2;
            if result >= 14 {
                return (result, log);
            }
            if probe_4132e0 != 0 {
                return (probe_4132e0, log);
            }
            log.push(0x0041_3EF0);
            log.push(0x0041_3550);
            log.push(0x0041_3330);
            (0, log)
        }
        let (r, log) = step(0, 0);
        assert_eq!(r, 0);
        assert_eq!(
            log,
            vec![
                0x0041_3420,
                0x0041_3330,
                0x0041_3EF0,
                0x0041_3550,
                0x0041_3330
            ]
        );
        let (r, log) = step(0, 7);
        assert_eq!(r, 7);
        assert_eq!(log, vec![0x0041_3420, 0x0041_3330]);
        let (r, log) = step(12, 0);
        assert_eq!(r, 14);
        assert_eq!(log, vec![0x0041_3420, 0x0041_3330]);
        let (r, log) = step(13, 0);
        assert_eq!(r, 15);
        assert!(log.is_empty());

        let code = r622gw_decode(R622GW_CODE_HEX[1]);
        assert_eq!(r622gw_find(&code, &[0xA1, 0x24, 0xCE, 0x5C, 0]), 12);
        assert_eq!(r622gw_find(&code, &[0xA1, 0x74, 0xEE, 0x87, 0]), 26);
        assert_eq!(r622gw_find(&code, &[0x83, 0xF8, 0x0E]), 32);
        assert_eq!(r622gw_find(&code, &[0xB8, 0x51, 0, 0, 0]), 40);
        assert_eq!(r622gw_find(&code, &[0xBA, 0x02, 0, 0, 0]), 52);
        assert_eq!(r622gw_find(&code, &[0xBB, 0x4C, 0, 0, 0]), 113);
        assert_eq!(r622gw_find(&code, &[0xC7, 0x45, 0xFC, 0x4F, 0, 0, 0]), 90);
        assert_eq!(r622gw_find(&code, &[0xC7, 0x45, 0xFC, 0x4E, 0, 0, 0]), 99);
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[1], 0x2D),
            Some(0x0041_3420)
        );
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[1], 0x4F),
            Some(0x0041_32E0)
        );
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[1], 0x87),
            Some(0x0041_3330)
        );
    }

    #[test]
    fn r622gw_418e70_empty_table_returns_zero_and_mask_plus_22_threshold() {
        assert_eq!(R622GW_418E70_COUNT, [0u32; 7]);
        assert_eq!(R622GW_418E70_TABLE, [0u32; 7]);

        fn scan(entities: &[(i32, u8)], v9: i32, a2: i32, twice_418d60: i32) -> bool {
            for &(pos, flags) in entities {
                if flags & 0x10 == 0 {
                    continue;
                }
                let distance = (pos - v9).abs();
                if distance < twice_418d60 + a2 + 22 {
                    return true;
                }
            }
            false
        }
        assert_eq!(scan(&[], 0, 2, 40), false);
        assert_eq!(scan(&[(63, 0x10)], 0, 2, 40), true);
        assert_eq!(scan(&[(64, 0x10)], 0, 2, 40), false);
        assert_eq!(scan(&[(-63, 0x10)], 0, 2, 40), true);
        assert_eq!(scan(&[(63, 0x10)], 0, 0, 42), true);
        assert_eq!(scan(&[(64, 0x10)], 0, 0, 42), false);
        assert_eq!(scan(&[(10, 0x00)], 10, 2, 40), false);
        assert_eq!(scan(&[(10, 0x11)], 10, 2, 40), true);

        let code = r622gw_decode(R622GW_CODE_HEX[2]);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x80, 0xF8, 0, 0, 0]), 15);
        assert_eq!(r622gw_find(&code, &[0x3B, 0x05, 0x7C, 0x1A, 0x66, 0]), 50);
        assert_eq!(
            r622gw_find(&code, &[0x8B, 0x04, 0x85, 0x48, 0x1C, 0x66, 0]),
            61
        );
        assert_eq!(
            r622gw_find(&code, &[0xF6, 0x80, 0xC4, 0x06, 0, 0, 0x10]),
            74
        );
        assert_eq!(r622gw_find(&code, &[0x83, 0xC2, 0x16]), 122);
        assert_eq!(r622gw_find(&code, &[0xB8, 0x01, 0, 0, 0]), 132);
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[2], 0x18),
            Some(0x0041_8D60)
        );
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[2], 0x5F),
            Some(0x0041_C9C0)
        );
    }

    #[test]
    fn r622gw_431a10_copies_name_sets_fields_and_prepends_child() {
        fn copy_nul(src: &[u8]) -> Vec<u8> {
            let mut out = Vec::new();
            for &b in src {
                out.push(b);
                if b == 0 {
                    break;
                }
            }
            out
        }
        assert_eq!(copy_nul(b"abc\0"), b"abc\0");
        assert_eq!(copy_nul(b"\0"), b"\0");
        assert_eq!(copy_nul(b"a\0ignored"), b"a\0");

        struct Node {
            name: Vec<u8>,
            a2: u32,
            a4: u32,
            next: Option<usize>,
            parent: usize,
        }
        struct List {
            head: Option<usize>,
            nodes: Vec<Node>,
        }
        let node_addr = |i: usize| 0x2000usize + 0x30 * i;
        fn insert(
            list: &mut List,
            node_addr: &dyn Fn(usize) -> usize,
            owner: usize,
            name: &[u8],
            a2: u32,
            a4: u32,
        ) -> usize {
            let idx = list.nodes.len();
            let own = node_addr(idx);
            let old = list.head;
            if let Some(o) = old {
                list.nodes[o].parent = own;
            }
            list.nodes.push(Node {
                name: copy_nul(name).to_vec(),
                a2,
                a4,
                next: old,
                parent: owner,
            });
            list.head = Some(idx);
            own
        }
        let owner = 0x1000usize;
        let mut list = List {
            head: None,
            nodes: Vec::new(),
        };
        let n0 = insert(&mut list, &node_addr, owner, b"one\0", 11, 22);
        assert_eq!(n0, node_addr(0));
        assert_eq!(list.head, Some(0));
        assert_eq!(list.nodes[0].parent, owner);
        assert_eq!(list.nodes[0].next, None);
        assert_eq!(list.nodes[0].a2, 11);
        assert_eq!(list.nodes[0].a4, 22);
        assert_eq!(list.nodes[0].name, b"one\0");
        let n1 = insert(&mut list, &node_addr, owner, b"two\0", 33, 44);
        assert_eq!(list.head, Some(1));
        assert_eq!(list.nodes[1].next, Some(0));
        assert_eq!(list.nodes[1].parent, owner);
        assert_eq!(list.nodes[0].parent, n1);
        assert_eq!(list.nodes[1].name, b"two\0");
        assert_eq!(n1, node_addr(1));
        assert_eq!(list.nodes[0].a2, 11);

        let code = r622gw_decode(R622GW_CODE_HEX[3]);
        assert_eq!(r622gw_find(&code, &[0x89, 0x42, 0x20]), 76);
        assert_eq!(r622gw_find(&code, &[0x89, 0x42, 0x24]), 85);
        assert_eq!(r622gw_find(&code, &[0x83, 0x78, 0x28, 0]), 91);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x52, 0x28]), 100);
        assert_eq!(r622gw_find(&code, &[0x89, 0x42, 0x2C]), 106);
        assert_eq!(r622gw_find(&code, &[0x89, 0x50, 0x28]), 118);
        assert_eq!(r622gw_find(&code, &[0x89, 0x42, 0x28]), 136);
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[3], 0x14),
            Some(0x0043_1820)
        );
    }

    #[test]
    fn r622gw_4889f0_unlinks_by_index_decrements_count_and_forwards_arg() {
        struct Link {
            next: Option<usize>,
            freed_with: Option<u32>,
        }
        struct Chain {
            head: Option<usize>,
            nodes: Vec<Link>,
            count: i32,
        }
        fn remove(chain: &mut Chain, index: i32, arg: u32) -> bool {
            let mut prev: Option<usize> = None;
            let mut cur = chain.head;
            let mut seen = 0i32;
            while seen != index && cur.is_some() {
                prev = cur;
                cur = chain.nodes[cur.unwrap()].next;
                seen += 1;
            }
            if seen != index {
                return false;
            }
            let cur = cur.expect("the retail body dereferences v6 once the index matches");
            let next = chain.nodes[cur].next;
            match prev {
                Some(p) => chain.nodes[p].next = next,
                None => chain.head = next,
            }
            chain.nodes[cur].freed_with = Some(arg);
            chain.count -= 1;
            true
        }
        fn chain(n: usize) -> Chain {
            Chain {
                head: if n == 0 { None } else { Some(0) },
                nodes: (0..n)
                    .map(|i| Link {
                        next: if i + 1 < n { Some(i + 1) } else { None },
                        freed_with: None,
                    })
                    .collect(),
                count: n as i32,
            }
        }
        let mut c = chain(3);
        assert!(remove(&mut c, 1, 0xAA));
        assert_eq!(c.head, Some(0));
        assert_eq!(c.nodes[0].next, Some(2));
        assert_eq!(c.nodes[1].freed_with, Some(0xAA));
        assert_eq!(c.count, 2);
        assert!(!remove(&mut c, 5, 0xBB));
        assert_eq!(c.count, 2);
        let mut c = chain(2);
        assert!(remove(&mut c, 0, 0xCC));
        assert_eq!(c.head, Some(1));
        assert_eq!(c.count, 1);
        assert!(remove(&mut c, 0, 0xDD));
        assert_eq!(c.head, None);
        assert_eq!(c.nodes[1].freed_with, Some(0xDD));
        assert_eq!(c.count, 0);
        let mut c = chain(3);
        assert!(remove(&mut c, 2, 0xEE));
        assert_eq!(c.nodes[1].next, None);
        assert_eq!(c.count, 2);
        assert!(!remove(&mut c, 4, 0xEF));
        assert_eq!(c.count, 2);

        let code = r622gw_decode(R622GW_CODE_HEX[4]);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x80, 0xD4, 0, 0, 0]), 23);
        assert_eq!(r622gw_find(&code, &[0x3B, 0x45, 0xF0]), 35);
        assert_eq!(r622gw_find(&code, &[0x89, 0x82, 0xD4, 0, 0, 0]), 96);
        assert_eq!(r622gw_find(&code, &[0xFF, 0x88, 0x84, 0, 0, 0]), 125);
        assert_eq!(r622gw_find(&code, &[0xB8, 0x01, 0, 0, 0]), 139);
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[4], 0x75),
            Some(0x0048_7D30)
        );
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[4], 0x86),
            Some(0x0048_8550)
        );
    }

    #[test]
    fn r622gw_4f2790_zero_snapshot_runs_full_gated_init_and_restores_timer() {
        assert_eq!(R622GW_4F2790_GLOBALS, [[0u32; 5]; 7]);
        assert_eq!(R622GW_4F2790_IPX.len(), 3);
        assert_eq!(R622GW_4F2790_TCP.len(), 10);

        fn init(
            saved_timer: u32,
            crit: u32,
            inited: u32,
            tcp_ok: u32,
            log: &mut Vec<u32>,
        ) -> (u32, u32, u32, u32) {
            let mut crit = crit;
            let mut protocol = 0u32;
            let mut tcp_flag = 0u32;
            let mut timer = 16u32;
            if crit == 0 {
                log.push(0x0055_5490);
                crit = 1;
            }
            if inited == 0 {
                protocol = 1;
                log.push(0x0055_7D80);
                log.push(0x0055_9750);
                if tcp_ok != 0 {
                    tcp_flag = 1;
                }
                log.push(0x004F_25A0);
            }
            timer = saved_timer;
            (timer, crit, protocol, tcp_flag)
        }
        let mut log = Vec::new();
        let (timer, crit, protocol, tcp_flag) = init(0, 0, 0, 1, &mut log);
        assert_eq!(timer, 0);
        assert_eq!(crit, 1);
        assert_eq!(protocol, 1);
        assert_eq!(tcp_flag, 1);
        assert_eq!(
            log,
            vec![0x0055_5490, 0x0055_7D80, 0x0055_9750, 0x004F_25A0]
        );
        let mut log = Vec::new();
        let (timer, crit, protocol, tcp_flag) = init(77, 1, 1, 0, &mut log);
        assert_eq!(timer, 77);
        assert_eq!(crit, 1);
        assert_eq!(protocol, 0);
        assert_eq!(tcp_flag, 0);
        assert!(log.is_empty());

        let code = r622gw_decode(R622GW_CODE_HEX[5]);
        assert_eq!(r622gw_find(&code, &[0xA1, 0x98, 0x39, 0x5C, 0]), 9);
        assert_eq!(r622gw_find(&code, &[0xBA, 0x10, 0, 0, 0]), 17);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x0D, 0x40, 0x44, 0x82, 0]), 22);
        assert_eq!(r622gw_find(&code, &[0x89, 0x15, 0x98, 0x39, 0x5C, 0]), 28);
        assert_eq!(
            r622gw_find(&code, &[0x83, 0x3D, 0xFC, 0x3D, 0x82, 0, 0]),
            48
        );
        assert_eq!(
            r622gw_find(&code, &[0xC7, 0x45, 0xF4, 0x80, 0x25, 0, 0]),
            57
        );
        assert_eq!(r622gw_find(&code, &[0xC7, 0x45, 0xF8, 0x64, 0, 0, 0]), 64);
        assert_eq!(r622gw_find(&code, &[0xC7, 0x45, 0xFC, 0x08, 0, 0, 0]), 71);
        assert_eq!(r622gw_find(&code, &[0xBA, 0x01, 0, 0, 0]), 78);
        assert_eq!(r622gw_find(&code, &[0x89, 0x15, 0x1C, 0x65, 0x82, 0]), 83);
        assert_eq!(r622gw_find(&code, &[0xB8, 0x99, 0xA3, 0x59, 0]), 89);
        assert_eq!(r622gw_find(&code, &[0xB8, 0x9D, 0xA3, 0x59, 0]), 99);
        assert_eq!(r622gw_find(&code, &[0x89, 0x15, 0x04, 0x3E, 0x82, 0]), 113);
        assert_eq!(r622gw_find(&code, &[0xA3, 0x98, 0x39, 0x5C, 0]), 136);
    }

    #[test]
    fn r622gw_507610_scales_nine_floats_and_returns_destination() {
        let src = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let mut dst = [0.0f32; 9];
        fn scale9(src: &[f32; 9], factor: f32, dst: &mut [f32; 9]) -> *mut f32 {
            for i in 0..9 {
                dst[i] = src[i] * factor;
            }
            dst.as_mut_ptr()
        }
        let ptr = scale9(&src, 2.5, &mut dst);
        assert_eq!(ptr, dst.as_mut_ptr());
        assert_eq!(dst, [2.5, 5.0, 7.5, 10.0, 12.5, 15.0, 17.5, 20.0, 22.5]);
        let mut identity = [0.0f32; 9];
        scale9(&src, 1.0, &mut identity);
        assert_eq!(identity, src);

        let code = r622gw_decode(R622GW_CODE_HEX[6]);
        assert_eq!(r622gw_count(&code, &[0xD8, 0x4D, 0x08]), 9);
        assert_eq!(r622gw_find(&code, &[0xD9, 0x40, 0x20]), 130);
        assert_eq!(r622gw_find(&code, &[0xD9, 0x58, 0x20]), 139);
        assert_eq!(r622gw_find(&code, &[0xC2, 0x08, 0x00]), 145);
        for off in [0x00usize, 0x04, 0x08, 0x0C, 0x10, 0x14, 0x18, 0x1C, 0x20] {
            let fld = if off == 0 {
                vec![0xD9, 0x00]
            } else {
                vec![0xD9, 0x40, off as u8]
            };
            let fst = if off == 0 {
                vec![0xD9, 0x18]
            } else {
                vec![0xD9, 0x58, off as u8]
            };
            assert_eq!(r622gw_count(&code, &fld), 1, "fld +{:#x}", off);
            assert_eq!(r622gw_count(&code, &fst), 1, "fst +{:#x}", off);
        }
    }

    #[test]
    fn r622gw_518bd0_name_or_defaults_and_half_frame_budget() {
        assert_eq!(
            R622GW_518BD0_PAIR,
            [
                [365, 460],
                [365, 460],
                [365, 460],
                [365, 460],
                [365, 460],
                [359, 202],
                [56, 103]
            ]
        );
        assert_eq!(
            R622GW_518BD0_PAIR.map(|p| p[1] >> 1),
            [230, 230, 230, 230, 230, 101, 51]
        );
        let mut log = Vec::new();
        let (buf, cc, d0) = prepare(None, &mut log);
        assert_eq!(buf, [0u8; 79]);
        assert_eq!(cc, 534);
        assert_eq!(d0, 765);
        assert_eq!(log, vec![0x0053_0080, 0x0053_0080, 0x0048_1A00]);
        let mut log = Vec::new();
        let long_name = [b'a'; 100];
        let (buf, cc, d0) = prepare(Some(&long_name), &mut log);
        assert_eq!(cc, 0);
        assert_eq!(d0, 765);
        assert_eq!(&buf[..], &[b'a'; 79]);
        assert_eq!(log, vec![0x0054_D020, 0x0053_0080, 0x0048_1A00]);

        fn prepare(name: Option<&[u8]>, log: &mut Vec<u32>) -> ([u8; 79], u32, u32) {
            let mut buf = [0u8; 79];
            let cc;
            if let Some(s) = name {
                let take = s.len().min(79);
                buf[..take].copy_from_slice(&s[..take]);
                cc = 0;
                log.push(0x0054_D020);
            } else {
                cc = 534;
                log.push(0x0053_0080);
            }
            log.push(0x0053_0080);
            log.push(0x0048_1A00);
            (buf, cc, 765)
        }

        let code = r622gw_decode(R622GW_CODE_HEX[7]);
        assert_eq!(r622gw_find(&code, &[0xBB, 0x4F, 0, 0, 0]), 21);
        assert_eq!(r622gw_find(&code, &[0xB8, 0xD8, 0x28, 0x85, 0]), 26);
        assert_eq!(r622gw_find(&code, &[0x88, 0x25, 0x27, 0x29, 0x85, 0]), 49);
        assert_eq!(r622gw_find(&code, &[0xB8, 0x16, 0x02, 0, 0]), 57);
        assert_eq!(r622gw_find(&code, &[0xA3, 0xCC, 0x28, 0x85, 0]), 67);
        assert_eq!(r622gw_find(&code, &[0xB8, 0xFD, 0x02, 0, 0]), 72);
        assert_eq!(r622gw_find(&code, &[0x68, 0x70, 0x8C, 0x51, 0]), 82);
        assert_eq!(r622gw_find(&code, &[0xA3, 0xD0, 0x28, 0x85, 0]), 108);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x1D, 0x34, 0x1B, 0x82, 0]), 120);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x15, 0x30, 0x1B, 0x82, 0]), 126);
        assert_eq!(r622gw_find(&code, &[0xD1, 0xFB]), 134);
    }

    #[test]
    fn r622gw_522ad0_float_threshold_and_argument_layout() {
        assert_eq!(R622GW_522AD0_THRESHOLD_BITS, 0x402E_0000_0000_0000);
        assert_eq!(f64::from_bits(R622GW_522AD0_THRESHOLD_BITS), 15.0f64);
        assert_eq!(15.0f64.to_bits(), R622GW_522AD0_THRESHOLD_BITS);
        fn dispatch(x: f32) -> bool {
            (x as f64) < f64::from_bits(R622GW_522AD0_THRESHOLD_BITS)
        }
        assert!(dispatch(14.999));
        assert!(dispatch(0.0));
        assert!(dispatch(-1.0));
        assert!(!dispatch(15.0));
        assert!(!dispatch(15.000001));

        let code = r622gw_decode(R622GW_CODE_HEX[8]);
        assert_eq!(r622gw_find(&code, &[0xBA, 0x01, 0, 0, 0]), 17);
        assert_eq!(r622gw_find(&code, &[0x05, 0xF8, 0, 0, 0]), 22);
        assert_eq!(r622gw_find(&code, &[0x89, 0x82, 0x74, 0x02, 0, 0]), 35);
        assert_eq!(r622gw_find(&code, &[0x83, 0xC0, 0x38]), 58);
        assert_eq!(r622gw_find(&code, &[0x83, 0xC1, 0x44]), 64);
        assert_eq!(r622gw_find(&code, &[0x83, 0xC3, 0x08]), 70);
        assert_eq!(r622gw_find(&code, &[0x83, 0xC2, 0x34]), 78);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x80, 0, 0x03, 0, 0]), 85);
        assert_eq!(r622gw_find(&code, &[0x89, 0x82, 0xF0, 0x01, 0, 0]), 105);
        assert_eq!(r622gw_find(&code, &[0xD9, 0x80, 0xDC, 0, 0, 0]), 114);
        assert_eq!(r622gw_find(&code, &[0xDC, 0x1D, 0x5E, 0xED, 0x59, 0]), 120);
        assert_eq!(r622gw_find(&code, &[0xDF, 0xE0]), 126);
        assert_eq!(r622gw_find(&code, &[0x73, 0x0B]), 129);
    }

    #[test]
    fn r622gw_52b360_copies_dump_timer_and_zeroes_nine_words() {
        let offsets = [
            0x25cu32, 0x264, 0x26c, 0x274, 0x260, 0x268, 0x270, 0x278, 0x2a0,
        ];
        fn apply(r: &mut [u32; 169], value: u32) {
            r[0x258 / 4] = value;
            for &off in &[
                0x25c, 0x264, 0x26c, 0x274, 0x260, 0x268, 0x270, 0x278, 0x2a0,
            ] {
                r[off / 4] = 0;
            }
        }
        for value in R622GW_52B360_VALUE {
            let mut r = [0xDEAD_BEEFu32; 169];
            apply(&mut r, value);
            assert_eq!(r[150], value);
            for &off in &offsets {
                assert_eq!(r[(off / 4) as usize], 0, "offset {:#x}", off);
            }
            assert_eq!(r[0], 0xDEAD_BEEF);
            assert_eq!(r[149], 0xDEAD_BEEF);
            assert_eq!(r[159], 0xDEAD_BEEF);
            assert_eq!(r[167], 0xDEAD_BEEF);
        }
        assert_eq!(R622GW_52B360_VALUE.iter().filter(|&&v| v == 0).count(), 1);
        assert_eq!(R622GW_52B360_VALUE[0], 559);
        assert_eq!(R622GW_52B360_VALUE[6], 470);

        let code = r622gw_decode(R622GW_CODE_HEX[9]);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x15, 0x5C, 0x3B, 0x85, 0]), 10);
        assert_eq!(r622gw_find(&code, &[0x89, 0x90, 0x58, 0x02, 0, 0]), 19);
        for off in offsets {
            let mut pat = vec![
                0xC7,
                0x80,
                (off & 0xFF) as u8,
                ((off >> 8) & 0xFF) as u8,
                0,
                0,
            ];
            pat.extend_from_slice(&[0, 0, 0, 0]);
            assert_eq!(r622gw_count(&code, &pat), 1, "offset {:#x}", off);
        }
    }

    #[test]
    fn r622gw_5339e0_packs_rgb555_words_from_dump_palette_fields() {
        assert_eq!(R622GW_5339E0_PALETTE_INDEX, 0);
        assert_eq!(R622GW_5339E0_PALETTE, [0xC6, 0xCF, 0xD2]);
        fn pack(bits_10_14: u8, bits_5_9: u8, bits_0_4: u8) -> u16 {
            0x8000
                | (((bits_10_14 >> 3) as u16) << 10)
                | (((bits_5_9 >> 3) as u16) << 5)
                | ((bits_0_4 >> 3) as u16)
        }
        let p = pack(
            R622GW_5339E0_PALETTE[0],
            R622GW_5339E0_PALETTE[1],
            R622GW_5339E0_PALETTE[2],
        );
        assert_eq!(pack(0, 0, 0), 0x8000);
        assert_eq!(pack(0xFF, 0, 0), 0xFC00);
        assert_eq!(p, 0xE33A);
        assert_eq!(p & 0x8000, 0x8000);
        assert_eq!((p >> 10) & 0x1F, 24); // 0xC6 >> 3
        assert_eq!((p >> 5) & 0x1F, 25); // 0xCF >> 3
        assert_eq!(p & 0x1F, 26); // 0xD2 >> 3
        assert_eq!(pack(0xFF, 0xFF, 0xFF), 0xFFFF);
        let words_for = |w: i16, h: i16| -> usize { w as i32 as usize * h as i32 as usize };
        assert_eq!(words_for(4, 3), 12);
        assert_eq!(words_for(0, 3), 0);
        assert_eq!(words_for(2, 2), 4);

        let code = r622gw_decode(R622GW_CODE_HEX[10]);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x50, 0x02]), 44);
        assert_eq!(r622gw_find(&code, &[0xC1, 0xFA, 0x10]), 47);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x40, 0x04]), 53);
        assert_eq!(r622gw_find(&code, &[0xC1, 0xF8, 0x10]), 56);
        assert_eq!(r622gw_find(&code, &[0x0F, 0xAF, 0xD0]), 59);
        assert_eq!(r622gw_find(&code, &[0xC0, 0x6D, 0xF8, 0x03]), 65);
        assert_eq!(r622gw_find(&code, &[0xC0, 0x6D, 0xFC, 0x03]), 69);
        assert_eq!(r622gw_find(&code, &[0xC0, 0x6D, 0x08, 0x03]), 73);
        assert_eq!(r622gw_find(&code, &[0xC1, 0xE0, 0x0A]), 103);
        assert_eq!(r622gw_find(&code, &[0x80, 0xCC, 0x80]), 106);
        assert_eq!(r622gw_find(&code, &[0xC1, 0xE0, 0x05]), 116);
        assert_eq!(r622gw_find(&code, &[0x66, 0x89, 0x10]), 136);
        assert_eq!(r622gw_find(&code, &[0xC2, 0x04, 0x00]), 144);
    }

    #[test]
    fn r622gw_53abf0_zero_index_selects_mode_one_and_clears_default_slots() {
        assert_eq!(R622GW_53ABF0_INDEX, 0);
        assert_eq!(0x8AF090u32 + 288 * R622GW_53ABF0_INDEX, 0x008A_F090);
        fn mode_for(index: u32) -> u32 {
            if index == 1 {
                2
            } else {
                1
            }
        }
        assert_eq!(mode_for(0), 1);
        assert_eq!(mode_for(1), 2);
        assert_eq!(mode_for(2), 1);
        assert_eq!(1028u32, 0x404);
        assert_eq!(1028u32 / 4, 257);
        assert_eq!(72 * 4, 288);
        assert_ne!(0x82651Cu32, 2); // dump value is 0 -> store -1 at 0x8AF55C[0]
        assert_eq!(0x8AF558u32, 0x008A_F558);

        let code = r622gw_decode(R622GW_CODE_HEX[11]);
        assert_eq!(r622gw_find(&code, &[0xBA, 0x04, 0x04, 0, 0]), 17);
        assert_eq!(r622gw_find(&code, &[0xB8, 0x58, 0xF5, 0x8A, 0]), 22);
        assert_eq!(r622gw_find(&code, &[0xA1, 0x8C, 0xF0, 0x8A, 0]), 32);
        assert_eq!(r622gw_find(&code, &[0x8D, 0x04, 0xD5, 0, 0, 0, 0]), 39);
        assert_eq!(r622gw_find(&code, &[0xBB, 0xF0, 0xC2, 0x53, 0]), 46);
        assert_eq!(r622gw_find(&code, &[0xC1, 0xE0, 0x05]), 55);
        assert_eq!(r622gw_find(&code, &[0x05, 0x90, 0xF0, 0x8A, 0]), 60);
        assert_eq!(
            r622gw_find(&code, &[0x83, 0x3D, 0x1C, 0x65, 0x82, 0, 2]),
            70
        );
        assert_eq!(
            r622gw_find(
                &code,
                &[0xC7, 0x04, 0x85, 0x5C, 0xF5, 0x8A, 0, 0xFF, 0xFF, 0xFF, 0xFF]
            ),
            84
        );
        assert_eq!(r622gw_find(&code, &[0x83, 0x38, 0x01]), 100);
        assert_eq!(r622gw_find(&code, &[0xBB, 0x5C, 0xF5, 0x8A, 0]), 108);
        assert_eq!(r622gw_find(&code, &[0xB8, 0x02, 0, 0, 0]), 113);
        assert_eq!(r622gw_find(&code, &[0xB8, 0x01, 0, 0, 0]), 128);
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[11], 0x1B),
            Some(0x0054_7C8C)
        );
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[11], 0x41),
            Some(0x004E_5630)
        );
        assert_eq!(
            r622gw_call_target(&code, R622GW_EAS[11], 0x85),
            Some(0x0044_F530)
        );
    }

    #[test]
    fn r622gw_55e7f0_dump_window_mode_returns_ten_and_zeroes_status() {
        assert_eq!(R622GW_55E7F0_WINDOW_MODE, -1);
        fn early(mode: i32) -> Option<i32> {
            if mode == -1 {
                Some(10)
            } else {
                None
            }
        }
        assert_eq!(early(R622GW_55E7F0_WINDOW_MODE), Some(10));
        assert_eq!(early(0), None);
        assert_eq!(0x1F4u32, 500);

        let code = r622gw_decode(R622GW_CODE_HEX[12]);
        assert_eq!(r622gw_find(&code, &[0x89, 0x15, 0x88, 0xEB, 0x9E, 0]), 7);
        assert_eq!(
            r622gw_find(&code, &[0x83, 0x3D, 0xCC, 0x5E, 0x5C, 0, 0xFF]),
            13
        );
        assert_eq!(r622gw_find(&code, &[0xB8, 0x0A, 0, 0, 0]), 22);
        assert_eq!(r622gw_find(&code, &[0x6A, 0xFA]), 31);
        assert_eq!(
            r622gw_find(&code, &[0x2E, 0xFF, 0x15, 0xBC, 0xF7, 0x58, 0]),
            39
        );
        assert_eq!(r622gw_find(&code, &[0xBA, 0x01, 0, 0, 0]), 46);
        assert_eq!(r622gw_find(&code, &[0xB8, 0xF4, 0x01, 0, 0]), 83);
        assert_eq!(r622gw_find(&code, &[0x83, 0xF8, 0x0A]), 102);
        assert_eq!(R622GW_DIRECT_CALLS[12].len(), 10);
        assert_eq!(R622GW_DIRECT_CALLS[12][9], (0x85, 0x0055_E6C0));
    }

    #[test]
    fn r622gw_572250_lazy_loads_rasapi32_and_requires_both_proc_addresses() {
        assert_eq!(
            R622GW_572250_FUNCS,
            [
                "rasapi32.dll",
                "RasEnumConnectionsA",
                "RasGetProjectionInfoA"
            ]
        );
        assert_eq!(R622GW_572250_FUNCS[0].len(), 12);
        assert_eq!(R622GW_572250_FUNCS[1].len(), 19);
        assert_eq!(R622GW_572250_FUNCS[2].len(), 21);
        #[derive(Default)]
        struct Ras {
            module: u32,
            enum_fn: u32,
            proj_fn: u32,
        }
        fn ensure(
            st: &mut Ras,
            load: impl FnOnce() -> u32,
            sym: impl Fn(u32, &str) -> u32,
        ) -> bool {
            if st.module != 0 {
                return true;
            }
            st.module = load();
            if st.module == 0 {
                st.enum_fn = 0;
                st.proj_fn = 0;
                return false;
            }
            st.enum_fn = sym(st.module, R622GW_572250_FUNCS[1]);
            st.proj_fn = sym(st.module, R622GW_572250_FUNCS[2]);
            st.enum_fn != 0 && st.proj_fn != 0
        }
        let mut st = Ras::default();
        assert!(!ensure(&mut st, || 0, |_, _| unreachable!()));
        assert_eq!((st.module, st.enum_fn, st.proj_fn), (0, 0, 0));
        let mut st = Ras::default();
        assert!(ensure(
            &mut st,
            || 0x1000,
            |h, n| {
                assert_eq!(h, 0x1000);
                if n == "RasEnumConnectionsA" {
                    0x2000
                } else {
                    0x3000
                }
            }
        ));
        assert_eq!(
            (st.module, st.enum_fn, st.proj_fn),
            (0x1000, 0x2000, 0x3000)
        );
        let mut st = Ras {
            module: 0x1000,
            enum_fn: 0x2000,
            proj_fn: 0x3000,
        };
        assert!(ensure(&mut st, || unreachable!(), |_, _| unreachable!()));
        let mut st = Ras::default();
        assert!(!ensure(
            &mut st,
            || 0x1000,
            |_, n| {
                if n == "RasEnumConnectionsA" {
                    0x2000
                } else {
                    0
                }
            }
        ));
        assert_eq!((st.enum_fn, st.proj_fn), (0x2000, 0));

        let code = r622gw_decode(R622GW_CODE_HEX[13]);
        assert_eq!(r622gw_find(&code, &[0x8B, 0x15, 0x98, 0x76, 0x5C, 0]), 4);
        assert_eq!(r622gw_find(&code, &[0x68, 0x28, 0xAB, 0x5A, 0]), 28);
        assert_eq!(
            r622gw_find(&code, &[0x2E, 0xFF, 0x15, 0xD4, 0xF5, 0x58, 0]),
            33
        );
        assert_eq!(r622gw_find(&code, &[0xA3, 0x98, 0x76, 0x5C, 0]), 40);
        assert_eq!(r622gw_find(&code, &[0x89, 0x1D, 0x94, 0x76, 0x5C, 0]), 49);
        assert_eq!(r622gw_find(&code, &[0x89, 0x1D, 0x90, 0x76, 0x5C, 0]), 55);
        assert_eq!(r622gw_find(&code, &[0x68, 0x38, 0xAB, 0x5A, 0]), 69);
        assert_eq!(
            r622gw_find(&code, &[0x2E, 0xFF, 0x15, 0x98, 0xF5, 0x58, 0]),
            75
        );
        assert_eq!(r622gw_find(&code, &[0x68, 0x4C, 0xAB, 0x5A, 0]), 82);
        assert_eq!(r622gw_find(&code, &[0xA3, 0x90, 0x76, 0x5C, 0]), 94);
        assert_eq!(r622gw_find(&code, &[0xA3, 0x94, 0x76, 0x5C, 0]), 112);
    }
}
