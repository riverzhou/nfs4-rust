//! Round 612 Batch DU -- dump-numeric alignment of 28 tiny functions (51..55 B).
//!
//! Code bytes, direct-call targets and observed globals come from the seven
//! sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) via
//! `tools/research/dump_align_kit.py`, which maps VAs through each
//! `*.full.bin.ranges.json` sidecar.  No reference image or perceptual metric
//! is used.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x00511730 | 51 | `sub_511730` | if dword_8290A0 not in {0,1} and i32(dword_7C4BEC)>=2: dword_7C4BEC=0; then dword_8290A0=0 |
//! | 0x005135E0 | 51 | `sub_5135E0` | AL in '0'..'9' | '-' | '+' |
//! | 0x0055C940 | 51 | `sub_55C940` | if dword_5C5D28==0: zero(0x5C70A0,0xB8); dword_5C5D28=1; atexit(0x55C980) |
//! | 0x004092A0 | 52 | `sub_4092A0` | v2=dword[a1+0x298]; if byte[v2+1]!=0 return 0; byte[v2+1]=1; return 1 |
//! | 0x00409550 | 52 | `sub_409550` | same one-shot byte at dword[a1+0x774]+1 |
//! | 0x0048E0F0 | 52 | `sub_48E0F0` | byte[a1+8]&=~1; if dword_7C4BF4 in {1,2,4}: |=1; return 0 |
//! | 0x004A37D0 | 52 | `sub_4A37D0` | zero(0x7C4BF8,0x42); zero(0x7C4C3A,0x62); zero(0x7C4BD8,8) |
//! | 0x004AB680 | 52 | `sub_4AB680` | if byte[result+0x76]!=0xFF return a2, else return result |
//! | 0x005211A0 | 52 | `sub_5211A0` | if 82581C==0 && i32(7C4BE4)<=1: 5BF26C=1,5BF270=1; call 523B00; return call 51CC90() |
//! | 0x00528CE0 | 52 | `sub_528CE0` | zero(0x87F76C,0x12C00); zero(0x89236C,0x5DC0); zero(0x89812C,0x80) |
//! | 0x005520C0 | 52 | `sub_5520C0` | if dword_5C4350==0: =call 555490(); dword_9E94D4=1; zero(0x5C3AD0,0x80) |
//! | 0x0057FD40 | 52 | `sub_57FD40` | 5732E4(eax=1,edx=a1,ebx=a2,ecx=old_ebx); p=[0x5C5F4C](ret); if [p+4]==0: [0x5C3A28](); ExitProcess(ret); else return -1 |
//! | 0x00471FC0 | 53 | `sub_471FC0` | r=471F70(); while r: if *r==a1 return r; r=471F90(); return 0 |
//! | 0x004895E0 | 53 | `sub_4895E0` | ret=dword[a1+8]&0x10000000; byte[a1+0xB]&=~0x10; if a2==0 |=0x10; return ret |
//! | 0x0049EC60 | 53 | `sub_49EC60` | 72B5CC=0; 72B5D0=0; 72B5BC=-1; r=505380(); if r: 5B846C=24; return r |
//! | 0x00549EB0 | 53 | `sub_549EB0` | 52E200(dword[a1+4],a2); dword[dword[a1]+44*i8[a1+0x17]+0x24]=dword[a2+8]; return 1 |
//! | 0x0042E0B0 | 54 | `sub_42E0B0` | if dword_5AEBF4==0 return a1; arg=(a1!=0 && dword_7C4BEC==1)?17:16; return 42CDF0(arg) |
//! | 0x00431790 | 54 | `sub_431790` | GetModuleHandleA(NULL) with 6 stacked words; ShellExecuteA(hmod,0x592848 "open",a1,NULL,NULL,1); return 1 |
//! | 0x00475BD0 | 54 | `sub_475BD0` | v=4734F0(a1); if v==0 return 0x80; return u16[v+0x384] |
//! | 0x0048AC90 | 54 | `sub_48AC90` | if 488AF0(a1)==0 return 0; return 48AB00(a1,a2,a3)!=0 |
//! | 0x004C6620 | 54 | `sub_4C6620` | if dword_7C4BE4==0: zero(0x7421B0,0x40D28); rep movsd 0x629 dwords 0x7C3C04->0x7421B0 |
//! | 0x005047C0 | 54 | `sub_5047C0` | v=5669F0(eax=this,edx=0x40,ebx=0x59A758,ebp=0x59A710); clamp to 32..512; return v<<20 |
//! | 0x0052A990 | 54 | `sub_52A990` | return (dword[0x8981C4+232*a1]==0) |
//! | 0x005532A0 | 54 | `sub_5532A0` | key=[bx,dx], ecx=8, ebx=[a1+0x44], edx=[a1+0x48], fn=0x5529A0 -> 56A8C0; if r: return i32[r+1]>>24; else 0 |
//! | 0x0055B130 | 54 | `sub_55B130` | v=max_signed(a1,a2); if v>=256 return 256; smallest 1<<i (i>=5) >= v |
//! | 0x00574000 | 54 | `sub_574000` | call [0x9E7FDC](a2); r=call [0x9E7FF4](a3); A1E350=r; if r: [a1+0x20]=[r]; [5C8E7C]=a1; [a1+0x28]=[r+4]; return 1; else 0 |
//! | 0x005808B0 | 54 | `sub_5808B0` | if A1E350==0 return EAX untouched; [0x9E7FFC](A1E350); A1E350=0; 56AEF0([5C449C]); return 56AEF0([5C44A0]) |
//! | 0x00427D90 | 55 | `sub_427D90` | for i in 0..39: if byte[0x5CEF98+i]==1: =2; returns last i = 38 |

#![allow(dead_code)]

/// Dump order used by every `R612DU_*` per-dump array.
pub const R612DU_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, and SHA-256/FNV-1a of the dumped code bytes (identical 7/7).
pub const R612DU_EAS: [u32; 28] = [
    0x00511730, 0x005135E0, 0x0055C940, 0x004092A0, 0x00409550, 0x0048E0F0, 0x004A37D0, 0x004AB680,
    0x005211A0, 0x00528CE0, 0x005520C0, 0x0057FD40, 0x00471FC0, 0x004895E0, 0x0049EC60, 0x00549EB0,
    0x0042E0B0, 0x00431790, 0x00475BD0, 0x0048AC90, 0x004C6620, 0x005047C0, 0x0052A990, 0x005532A0,
    0x0055B130, 0x00574000, 0x005808B0, 0x00427D90,
];

pub const R612DU_SIZES: [u16; 28] = [
    51, 51, 51, 52, 52, 52, 52, 52, 52, 52, 52, 52, 53, 53, 53, 53, 54, 54, 54, 54, 54, 54, 54, 54,
    54, 54, 54, 55,
];

pub const R612DU_CODE_SHA256: [&str; 28] = [
    "52a335cc1117265a4267a6a123b849d902401d37ef4198db70f2988b03891a7b",
    "bf5eabf31d08e35f7ae68ce61d5e505abd87bd05b641ecbf6f28117b3b03e5b3",
    "b1f3a3edea846240f5bfe55be06c07b6532c3b0bb00ee989d577775e8a81e329",
    "cd7f22f9c675a8192712303e35e3bb51dd132e8d4f33eb0a3a866e140025f28c",
    "38fc1906606341d14b1be4f73138dc1d3c47c7f559671c7d6d249059b27d6dff",
    "01ec2a1a5f046dd34e24e510e792df86fc3b18ea9827a6362cca1c8c8d97859b",
    "b9aa146fa1f1b5bc4c229fcbfd30a86a703b56683311934ae61de9b9f5e648a5",
    "6b6b493b484854966b88217c1d5ed99ddf0eb61b2855d666675ddaa3220b79ce",
    "f1127e6d17406691b5cfab8111dcee0c53a279a4d14fbb1c800f918a6c715093",
    "284f761738da2e0be2e46c11837ffbede2b64a4f5344e88f70b9d8f939b4a0cf",
    "7483a4b31b4cd15edeb4b748f844cbe3a46e4506db063ac2b23fe86ffcda277c",
    "27dd029cb705eb5717d87a109f8dd54f83358de165e0d2233ddb7eb40859739e",
    "fb04d67d1ae6770d3c45702f23877e100e4e172fcaf5c13d117b452e8dee6850",
    "a0f8b4b21db340cab188a56ce1ea8640f3a5cab2f40285e7579979ce11f789db",
    "39a7d7601a8592c15bfb50796d84138a477a4c366c5d18086a1491a4e8517445",
    "b771e8fcc684fcaa2803b5770546b8eb92a490cbbf27c678e65f7f02ebdef50a",
    "76e5590b0edeed393f2c987d90803f3e28486eef6c089327180da66e27913042",
    "1f1dee4487093d50dc3feaa0b2a7b0516da8eaf484fb98ade1e08ab8b1e535ce",
    "2983148a2d13d4801b8d756bde486728c0d5363b4a32a2bbd2cdaad8ba3ad7a9",
    "65906cac936ef4c38f98bc1e120669d3f438749571b7b87a990f508a753431ee",
    "0bdd1e5930de00b680c24f7197b399a8f34654651adbb53b39f2813812f8af2b",
    "a5a635ff45b51107eb7e4cc5e1f6417b58191e4af01abdde63265bd98b5eecea",
    "6e4193bac486276e796d28192973a9218f4265761d9a38efdc1650f692d7a9f0",
    "086f50c3f98e2fde10f7427d8af61c0b5b0970986b246e51fd3e80f638b3db93",
    "939acd7c8794c561df0c0b27cf6853fa5a98c192e61ab842940199724cb3d8f9",
    "38f5853247565f6c12373da924a0c972a47a550d46befad7232413e1f3982582",
    "f959749446d4a9bef7ea1c11f3a25d9aa0bf3c28893cb36ce1ef725e343d064f",
    "24d2254fb5a058f7931c1d701afe8a59ea35257046d9d8b9e0d287598c84b99d",
];

pub const R612DU_CODE_FNV64: [u64; 28] = [
    0x2582E15A7ECD7B66,
    0xD5362FE2AEEA30F0,
    0x91673D97120B2B19,
    0x5A88968F8A840706,
    0x2A99748A224C724D,
    0xE0D2CE2C746156C8,
    0xE660AC49BD48D1D8,
    0xF92FFF6AFE92D90F,
    0xE4C197B9F520293F,
    0x87A8699C9127FC3C,
    0x1C187529EC4D3DB2,
    0xCE5EAE95787818BA,
    0x4FF2277ABB53E81E,
    0xCB3274908A0D06E9,
    0x4FAB916C55DE34C8,
    0xC911E33DC3354F2D,
    0x4A58AB3B93EFC9EF,
    0x41102572338766E0,
    0x1082DA864B84A47C,
    0xAF69DCE189BE6EF9,
    0x427F82BF2AF6C3C4,
    0xB33BBC44F024676C,
    0x6FFCE9B054FD798D,
    0xE7440431CFC375B5,
    0x458331C8A2CD7612,
    0x52BE718EE62F7E3C,
    0x9D6133F8C6F4397C,
    0xE0A9AA4258F74E3D,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R612DU_CODE: [&[u8]; 28] = [
    &[
        0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xA0, 0x90, 0x82, 0x00, 0x83, 0xFA, 0x01,
        0x74, 0x15, 0x85, 0xD2, 0x74, 0x11, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x02, 0x7C, 0x08,
        0x31, 0xF6, 0x89, 0x35, 0xEC, 0x4B, 0x7C, 0x00, 0x31, 0xFF, 0x89, 0x3D, 0xA0, 0x90, 0x82,
        0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x88, 0x45, 0xFC, 0x80, 0x7D, 0xFC, 0x30, 0x72, 0x06,
        0x80, 0x7D, 0xFC, 0x39, 0x76, 0x12, 0x80, 0x7D, 0xFC, 0x2D, 0x75, 0x06, 0xB0, 0x01, 0x89,
        0xEC, 0x5D, 0xC3, 0x80, 0x7D, 0xFC, 0x2B, 0x75, 0x06, 0xB0, 0x01, 0x89, 0xEC, 0x5D, 0xC3,
        0x30, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x83, 0x3D, 0x28, 0x5D, 0x5C, 0x00, 0x00, 0x74, 0x01, 0xC3, 0x52, 0x51, 0xBA, 0xB8, 0x00,
        0x00, 0x00, 0xB8, 0xA0, 0x70, 0x5C, 0x00, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x2C, 0xB3,
        0xFE, 0xFF, 0xB8, 0x80, 0xC9, 0x55, 0x00, 0x89, 0x0D, 0x28, 0x5D, 0x5C, 0x00, 0xE8, 0x28,
        0xCF, 0xFF, 0xFF, 0x59, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0x98,
        0x02, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x78, 0x01, 0x00, 0x75, 0x10,
        0x8B, 0x45, 0xFC, 0xC6, 0x40, 0x01, 0x01, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0x74,
        0x07, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x78, 0x01, 0x00, 0x75, 0x10,
        0x8B, 0x45, 0xFC, 0xC6, 0x40, 0x01, 0x01, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x60,
        0x08, 0xFE, 0x8B, 0x15, 0xF4, 0x4B, 0x7C, 0x00, 0x83, 0xFA, 0x01, 0x74, 0x0A, 0x83, 0xFA,
        0x02, 0x74, 0x05, 0x83, 0xFA, 0x04, 0x75, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x01,
        0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x42, 0x00, 0x00, 0x00, 0xB8, 0xF8, 0x4B, 0x7C, 0x00, 0xE8,
        0xA9, 0x44, 0x0A, 0x00, 0xBA, 0x62, 0x00, 0x00, 0x00, 0xB8, 0x3A, 0x4C, 0x7C, 0x00, 0xE8,
        0x9A, 0x44, 0x0A, 0x00, 0xBA, 0x08, 0x00, 0x00, 0x00, 0xB8, 0xD8, 0x4B, 0x7C, 0x00, 0xE8,
        0x8B, 0x44, 0x0A, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
        0x8B, 0x45, 0xEC, 0x80, 0x78, 0x76, 0xFF, 0x74, 0x18, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xF8,
        0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x1C, 0x58, 0x82, 0x00, 0x00, 0x75, 0x24, 0x83, 0x3D,
        0xE4, 0x4B, 0x7C, 0x00, 0x01, 0x7F, 0x1B, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x89, 0x1D, 0x6C,
        0xF2, 0x5B, 0x00, 0x89, 0x1D, 0x70, 0xF2, 0x5B, 0x00, 0xE8, 0x34, 0x29, 0x00, 0x00, 0xE8,
        0xBF, 0xBA, 0xFF, 0xFF, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x00, 0x2C, 0x01, 0x00, 0xB8, 0x6C, 0xF7, 0x87, 0x00, 0xE8,
        0x99, 0xEF, 0x01, 0x00, 0xBA, 0xC0, 0x5D, 0x00, 0x00, 0xB8, 0x6C, 0x23, 0x89, 0x00, 0xE8,
        0x8A, 0xEF, 0x01, 0x00, 0xBA, 0x80, 0x00, 0x00, 0x00, 0xB8, 0x2C, 0x81, 0x89, 0x00, 0xE8,
        0x7B, 0xEF, 0x01, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x83, 0x3D, 0x50, 0x43, 0x5C, 0x00, 0x00, 0x74, 0x1D, 0xB9, 0x01, 0x00, 0x00,
        0x00, 0xBA, 0x80, 0x00, 0x00, 0x00, 0xB8, 0xD0, 0x3A, 0x5C, 0x00, 0x89, 0x0D, 0xD4, 0x94,
        0x9E, 0x00, 0xE8, 0xA7, 0x5B, 0xFF, 0xFF, 0x5A, 0x59, 0xC3, 0xE8, 0xA3, 0x33, 0x00, 0x00,
        0xA3, 0x50, 0x43, 0x5C, 0x00, 0xEB, 0xD7,
    ],
    &[
        0x51, 0x89, 0xD9, 0x89, 0xD3, 0x89, 0xC2, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x93, 0x35,
        0xFF, 0xFF, 0x89, 0xC2, 0xFF, 0x15, 0x4C, 0x5F, 0x5C, 0x00, 0x83, 0x78, 0x04, 0x00, 0x74,
        0x07, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x59, 0xC3, 0xFF, 0x15, 0x28, 0x3A, 0x5C, 0x00, 0x52,
        0x2E, 0xFF, 0x15, 0xF8, 0xF4, 0x58, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0xA2, 0xFF, 0xFF, 0xFF, 0x89,
        0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x18, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x3B, 0x45,
        0xF8, 0x75, 0x07, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3, 0xE8, 0xA3, 0xFF, 0xFF, 0xFF,
        0xEB, 0xDF, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
        0x8B, 0x40, 0x08, 0x25, 0x00, 0x00, 0x00, 0x10, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x80,
        0x60, 0x0B, 0xEF, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x07, 0x8B, 0x45, 0xF4, 0x80, 0x48, 0x0B,
        0x10, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0x15, 0xCC,
        0xB5, 0x72, 0x00, 0x89, 0x15, 0xD0, 0xB5, 0x72, 0x00, 0x89, 0x1D, 0xBC, 0xB5, 0x72, 0x00,
        0xE8, 0xFD, 0x66, 0x06, 0x00, 0x85, 0xC0, 0x74, 0x0A, 0xC7, 0x05, 0x6C, 0x84, 0x5B, 0x00,
        0x18, 0x00, 0x00, 0x00, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC1, 0x8D, 0x5A, 0x08, 0x8B, 0x40, 0x04, 0xE8, 0x41, 0x43, 0xFE, 0xFF,
        0x0F, 0xBE, 0x51, 0x17, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0,
        0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x8B, 0x11, 0x01, 0xC2, 0x8B, 0x03, 0x89, 0x42, 0x24,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xF4, 0xEB, 0x5A, 0x00,
        0x00, 0x74, 0x20, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x10, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00,
        0x01, 0x75, 0x07, 0xB8, 0x11, 0x00, 0x00, 0x00, 0xEB, 0x05, 0xB8, 0x10, 0x00, 0x00, 0x00,
        0xE8, 0x0E, 0xED, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x6A, 0x01, 0x6A, 0x00,
        0x6A, 0x00, 0x8B, 0x45, 0xFC, 0x50, 0x68, 0x48, 0x28, 0x59, 0x00, 0x6A, 0x00, 0x2E, 0xFF,
        0x15, 0x88, 0xF5, 0x58, 0x00, 0x50, 0x2E, 0xFF, 0x15, 0xA8, 0xF4, 0x58, 0x00, 0xB8, 0x01,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x0F, 0xD9,
        0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x09, 0xB8, 0x80, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0x66, 0x8B, 0x80, 0x84, 0x03, 0x00, 0x00,
        0x25, 0xFF, 0xFF, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x8B, 0x45, 0xF4, 0xE8, 0x49, 0xDE, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x17, 0x8B, 0x5D, 0xFC,
        0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0x47, 0xFE, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x05,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x00, 0x75,
        0x20, 0xBA, 0x28, 0x0D, 0x04, 0x00, 0xB8, 0xB0, 0x21, 0x74, 0x00, 0xB9, 0x29, 0x06, 0x00,
        0x00, 0xBF, 0xB0, 0x21, 0x74, 0x00, 0xBE, 0x04, 0x3C, 0x7C, 0x00, 0xE8, 0x3E, 0x16, 0x08,
        0x00, 0xF3, 0xA5, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0xBD, 0x10, 0xA7, 0x59, 0x00, 0xBB, 0x58, 0xA7, 0x59, 0x00, 0xBA,
        0x40, 0x00, 0x00, 0x00, 0xE8, 0x18, 0x22, 0x06, 0x00, 0x83, 0xF8, 0x20, 0x7F, 0x05, 0xB8,
        0x20, 0x00, 0x00, 0x00, 0x3D, 0x00, 0x02, 0x00, 0x00, 0x7C, 0x05, 0xB8, 0x00, 0x02, 0x00,
        0x00, 0xC1, 0xE0, 0x14, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8D, 0x04,
        0xD5, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD0, 0x83, 0x3C, 0xC5,
        0xC4, 0x81, 0x89, 0x00, 0x00, 0x74, 0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x83, 0xEC, 0x08, 0x68, 0xA0, 0x29, 0x55, 0x00, 0x66, 0x89, 0x5C, 0x24, 0x04, 0x66,
        0x89, 0x54, 0x24, 0x06, 0xB9, 0x08, 0x00, 0x00, 0x00, 0x8B, 0x58, 0x44, 0x8B, 0x50, 0x48,
        0x8D, 0x44, 0x24, 0x04, 0xE8, 0xF9, 0x75, 0x01, 0x00, 0x85, 0xC0, 0x74, 0x06, 0x8B, 0x40,
        0x01, 0xC1, 0xF8, 0x18, 0x83, 0xC4, 0x08, 0x59, 0xC3,
    ],
    &[
        0x53, 0x39, 0xD0, 0x7E, 0x1F, 0x89, 0xC3, 0x3D, 0x00, 0x01, 0x00, 0x00, 0x7D, 0x1A, 0x51,
        0xB8, 0x05, 0x00, 0x00, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x88, 0xC1, 0xD3, 0xE2, 0x39,
        0xDA, 0x7D, 0x10, 0x40, 0xEB, 0xF0, 0x89, 0xD0, 0xEB, 0xDD, 0xBA, 0x00, 0x01, 0x00, 0x00,
        0x89, 0xD0, 0x5B, 0xC3, 0x59, 0x89, 0xD0, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC3, 0x52, 0xFF, 0x15, 0xDC, 0x7F, 0x9E, 0x00, 0xFF, 0x15, 0xF4, 0x7F,
        0x9E, 0x00, 0xA3, 0x50, 0xE3, 0xA1, 0x00, 0x85, 0xC0, 0x75, 0x03, 0x59, 0x5B, 0xC3, 0x8B,
        0x10, 0x89, 0x53, 0x20, 0x8B, 0x40, 0x04, 0x89, 0x1D, 0x7C, 0x8E, 0x5C, 0x00, 0x89, 0x43,
        0x28, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x8B, 0x15, 0x50, 0xE3, 0xA1, 0x00, 0x85, 0xD2, 0x75, 0x02, 0x5A, 0xC3, 0x51, 0x53,
        0x52, 0xFF, 0x15, 0xFC, 0x7F, 0x9E, 0x00, 0x31, 0xDB, 0xA1, 0x9C, 0x44, 0x5C, 0x00, 0x89,
        0x1D, 0x50, 0xE3, 0xA1, 0x00, 0xE8, 0x18, 0xA6, 0xFE, 0xFF, 0xA1, 0xA0, 0x44, 0x5C, 0x00,
        0xE8, 0x0E, 0xA6, 0xFE, 0xFF, 0x5B, 0x59, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x27, 0x7D, 0x18, 0x8B, 0x45, 0xFC, 0x80,
        0xB8, 0x98, 0xEF, 0x5C, 0x00, 0x01, 0x75, 0xE8, 0x8B, 0x45, 0xFC, 0xC6, 0x80, 0x98, 0xEF,
        0x5C, 0x00, 0x02, 0xEB, 0xDC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)` (dump bytes).
pub const R612DU_CALLS: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[(27, 0x00547C8C), (43, 0x00559898)],
    &[],
    &[],
    &[],
    &[(14, 0x00547C8C), (29, 0x00547C8C), (44, 0x00547C8C)],
    &[],
    &[(39, 0x00523B00), (44, 0x0051CC90)],
    &[(14, 0x00547C8C), (29, 0x00547C8C), (44, 0x00547C8C)],
    &[(32, 0x00547C8C), (40, 0x00555490)],
    &[(12, 0x005732E4)],
    &[(9, 0x00471F70), (40, 0x00471F90)],
    &[],
    &[(30, 0x00505380)],
    &[(10, 0x0052E200)],
    &[(45, 0x0042CDF0)],
    &[],
    &[(12, 0x004734F0)],
    &[(18, 0x00488AF0), (36, 0x0048AB00)],
    &[(41, 0x00547C8C)],
    &[(19, 0x005669F0)],
    &[],
    &[(34, 0x0056A8C0)],
    &[],
    &[],
    &[(35, 0x0056AEF0), (45, 0x0056AEF0)],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R612DU_DUMPS order).
// ---------------------------------------------------------------------------

pub const R612DU_8290A0: [u32; 7] = [0; 7];
pub const R612DU_7C4BEC: [u32; 7] = [0; 7];
pub const R612DU_5C5D28: [u32; 7] = [1; 7];
pub const R612DU_7C4BF4: [u32; 7] = [0; 7];
pub const R612DU_82581C: [u32; 7] = [0; 7];
pub const R612DU_7C4BE4: [u32; 7] = [0; 7];
pub const R612DU_5BF26C: [u32; 7] = [0, 0, 0, 0, 0, 1, 1];
pub const R612DU_5BF270: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];
pub const R612DU_5C4350: [u32; 7] = [
    0x00B40FA0, 0x001F0FA0, 0x001F0FA0, 0x028F0FA0, 0x001F0FA0, 0x00A80FA0, 0x001F0FA0,
];
pub const R612DU_9E94D4: [u32; 7] = [0; 7];
pub const R612DU_5C3AD0_DW0: [u32; 7] = [0, 0, 0, 1, 0, 0, 0];
pub const R612DU_5C3AD0_DW4: [u32; 7] = [0, 0, 0, 0, 0x100, 0, 0];
pub const R612DU_5C5F4C: [u32; 7] = [0x00560AFC; 7];
pub const R612DU_5C3A28: [u32; 7] = [0x00546BB0; 7];
pub const R612DU_58F4F8_EXITPROCESS: [u32; 7] = [
    0x761A6A20, 0x761A6A20, 0x761A6A20, 0x761A6A20, 0x761A6A20, 0x76736A20, 0x76736A20,
];
pub const R612DU_72B5CC: [u32; 7] = [0xD, 0xD, 0xD, 0xD, 0xD, 0, 0];
pub const R612DU_72B5D0: [u32; 7] = [0x77A, 0x764, 0x768, 0x768, 0x768, 0x944, 0x1679];
pub const R612DU_72B5BC: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];
pub const R612DU_5B846C: [u32; 7] = [0x29; 7];
pub const R612DU_5AEBF4: [u32; 7] = [1; 7];
pub const R612DU_58F588_GETMODULEHANDLEA: [u32; 7] = [
    0x761A0D00, 0x761A0D00, 0x761A0D00, 0x761A0D00, 0x761A0D00, 0x76730D00, 0x76730D00,
];
pub const R612DU_58F4A8_SHELLEXECUTEA: [u32; 7] = [
    0x7596C540, 0x7596C540, 0x7596C540, 0x7596C540, 0x7596C540, 0x76E3C540, 0x76E3C540,
];
pub const R612DU_7C3C04_DW0: [u32; 7] = [0x18A4; 7];
pub const R612DU_7421B0_DW0: [u32; 7] = [0x18A4, 0x18A4, 0x18A4, 0x18A4, 0x18A4, 0, 0x18A4];
/// Per dump: how many of the 0x629 copied dwords actually differ between 7C3C04 and 7421B0.
pub const R612DU_7C3C04_DIFF_DWORDS: [u16; 7] = [22, 21, 21, 22, 22, 357, 21];
pub const R612DU_5CEF98_ONES: [u8; 7] = [4, 4, 4, 3, 3, 0, 4];
pub const R612DU_5CEF98_TWOS: [u8; 7] = [0; 7];
pub const R612DU_9E7FDC: [u32; 7] = [
    0x71291CB0, 0x734E2420, 0x734E2420, 0x734E2420, 0x734E2420, 0x73201A20, 0x73201A20,
];
pub const R612DU_9E7FF4: [u32; 7] = [
    0x712916E0, 0x734E1E40, 0x734E1E40, 0x734E1E40, 0x734E1E40, 0x73201450, 0x73201450,
];
pub const R612DU_9E7FFC: [u32; 7] = [
    0x71291C40, 0x734E23B0, 0x734E23B0, 0x734E23B0, 0x734E23B0, 0x732019B0, 0x732019B0,
];
pub const R612DU_A1E350: [u32; 7] = [0; 7];
pub const R612DU_5C8E7C: [u32; 7] = [0; 7];
pub const R612DU_5C449C: [u32; 7] = [0; 7];
pub const R612DU_5C44A0: [u32; 7] = [
    0x052E0830, 0x02950830, 0x02A00830, 0x02970830, 0x02950830, 0x02950830, 0x028D0830,
];
pub const R612DU_59A710: [u32; 7] = [0x3453464E; 7];
pub const R612DU_59A758: [u32; 7] = [0x486E774F; 7];
pub const R612DU_898AD4: [u32; 7] = [
    0x00666964, 0x00666964, 0x00666964, 0x00666964, 0x00666964, 0, 0x00666964,
];
pub const R612DU_87F76C_DW0: [u32; 7] = [0xD, 0x3B, 0x3A, 0x38, 0x35, 0, 0x39];
/// Name string at 0x00592848 (`open`) read from all 7 dumps.
pub const R612DU_592848_OP: &[u8] = b"open\0";

/// Decode the `call rel32` target stored at `off` in a dumped body.
pub fn r612du_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function models (EA order)
// ===========================================================================

/// `sub_511730` @ 0x00511730: `edx = dword_8290A0`; skip everything unless
/// `edx != 0 && edx != 1 && i32(dword_7C4BEC) >= 2`; in that case clear
/// dword_7C4BEC.  Always clear dword_8290A0.  No return value is consumed.
pub fn r612du_511730(dword_8290a0: &mut u32, dword_7c4bec: &mut u32) {
    let current = *dword_8290a0;
    if current != 0 && current != 1 && (*dword_7c4bec as i32) >= 2 {
        *dword_7c4bec = 0;
    }
    *dword_8290a0 = 0;
}

/// `sub_5135E0` @ 0x005135E0: AL is a digit, '-' or '+'.
pub fn r612du_5135e0(a1: u8) -> bool {
    (0x30..=0x39).contains(&a1) || a1 == 0x2D || a1 == 0x2B
}

/// `sub_55C940` @ 0x0055C940: one-shot init guarded by dword_5C5D28.  The guard
/// is set to 1 (ECX) *after* zeroing 0xB8 bytes at 0x5C70A0 but *before*
/// calling 0x559898 (atexit thunk, 0x559898 -> 0x559830) with 0x55C980 (EAX).
pub const R612DU_5C70A0: u32 = 0x005C_70A0;
pub const R612DU_55C940_LEN: u32 = 0xB8;
pub const R612DU_55C980: u32 = 0x0055_C980;

pub fn r612du_55c940(
    dword_5c5d28: &mut u32,
    mut zero_bytes: impl FnMut(u32, u32),
    mut atexit: impl FnMut(u32),
) {
    if *dword_5c5d28 == 0 {
        zero_bytes(R612DU_5C70A0, R612DU_55C940_LEN);
        *dword_5c5d28 = 1;
        atexit(R612DU_55C980);
    }
}

/// `sub_4092A0` @ 0x004092A0: grab `v2 = dword[a1 + 0x298]`; if byte[v2+1] is
/// non-zero return 0 without writing, otherwise set it to 1 and return 1.
pub const R612DU_4092A0_FIELD: u32 = 0x298;

pub fn r612du_4092a0(
    a1: u32,
    load_ptr: impl FnOnce(u32) -> u32,
    read_byte: impl FnOnce(u32) -> u8,
    write_byte: impl FnOnce(u32, u8),
) -> u32 {
    let v2 = load_ptr(a1.wrapping_add(R612DU_4092A0_FIELD));
    if read_byte(v2.wrapping_add(1)) != 0 {
        return 0;
    }
    write_byte(v2.wrapping_add(1), 1);
    1
}

/// `sub_409550` @ 0x00409550: same one-shot byte test, field offset 0x774.
pub const R612DU_409550_FIELD: u32 = 0x774;

pub fn r612du_409550(
    a1: u32,
    load_ptr: impl FnOnce(u32) -> u32,
    read_byte: impl FnOnce(u32) -> u8,
    write_byte: impl FnOnce(u32, u8),
) -> u32 {
    let v2 = load_ptr(a1.wrapping_add(R612DU_409550_FIELD));
    if read_byte(v2.wrapping_add(1)) != 0 {
        return 0;
    }
    write_byte(v2.wrapping_add(1), 1);
    1
}

/// `sub_48E0F0` @ 0x0048E0F0: clear bit 0 of byte[a1+8]; set it again when
/// dword_7C4BF4 is 1, 2 or 4.  Always returns 0.
pub fn r612du_48e0f0(byte_at_a1_plus_8: &mut u8, dword_7c4bf4: u32) -> u32 {
    *byte_at_a1_plus_8 &= !1u8;
    if matches!(dword_7c4bf4, 1 | 2 | 4) {
        *byte_at_a1_plus_8 |= 1;
    }
    0
}

/// `sub_4A37D0` @ 0x004A37D0: three consecutive zero-bytes calls
/// (`sub_547C8C` = memset0 via `sub_547CA1` with EBX=0).
pub const R612DU_4A37D0_CALLS: [(u32, u32); 3] =
    [(0x007C_4BF8, 0x42), (0x007C_4C3A, 0x62), (0x007C_4BD8, 8)];

pub fn r612du_4a37d0(mut zero_bytes: impl FnMut(u32, u32)) {
    for (dst, len) in R612DU_4A37D0_CALLS {
        zero_bytes(dst, len);
    }
}

/// `sub_4AB680` @ 0x004AB680: EAX=result, EBX=a2.  If byte[result+0x76] is
/// 0xFF return result, otherwise return a2.  The two `inc [ebp-8]/[ebp-4]`
/// write dead stack copies only.
pub fn r612du_4ab680(result: u32, a2: u32, byte_76: u8) -> u32 {
    if byte_76 != 0xFF {
        a2
    } else {
        result
    }
}

/// `sub_5211A0` @ 0x005211A0: if dword_82581C==0 and i32(dword_7C4BE4)<=1,
/// set dword_5BF26C=dword_5BF270=1, call 0x523B00, then return 0x51CC90().
/// Otherwise EAX is untouched (`None`).
pub fn r612du_5211a0(
    dword_82581c: u32,
    dword_7c4be4: i32,
    dword_5bf26c: &mut u32,
    dword_5bf270: &mut u32,
    mut call_523b00: impl FnMut(),
    mut call_51cc90: impl FnMut() -> i32,
) -> Option<i32> {
    if dword_82581c == 0 && dword_7c4be4 <= 1 {
        *dword_5bf26c = 1;
        *dword_5bf270 = 1;
        call_523b00();
        return Some(call_51cc90());
    }
    None
}

/// `sub_528CE0` @ 0x00528CE0: three zero-bytes calls for contiguous regions
/// 0x87F76C (+0x12C00) -> 0x89236C (+0x5DC0) -> 0x89812C (+0x80).
pub const R612DU_528CE0_CALLS: [(u32, u32); 3] = [
    (0x0087_F76C, 0x12C00),
    (0x0089_236C, 0x5DC0),
    (0x0089_812C, 0x80),
];

pub fn r612du_528ce0(mut zero_bytes: impl FnMut(u32, u32)) {
    for (dst, len) in R612DU_528CE0_CALLS {
        zero_bytes(dst, len);
    }
}

/// `sub_5520C0` @ 0x005520C0: lazily create the critical-section pointer by
/// calling 0x555490 (stored in dword_5C4350); set dword_9E94D4=1 (ECX=1);
/// then zero 0x80 bytes at 0x5C3AD0.
pub const R612DU_5C3AD0: u32 = 0x005C_3AD0;
pub const R612DU_5C3AD0_LEN: u32 = 0x80;

pub fn r612du_5520c0(
    dword_5c4350: &mut u32,
    dword_9e94d4: &mut u32,
    make_critical_section: impl FnOnce() -> u32,
    mut zero_bytes: impl FnMut(u32, u32),
) {
    if *dword_5c4350 == 0 {
        *dword_5c4350 = make_critical_section();
    }
    *dword_9e94d4 = 1;
    zero_bytes(R612DU_5C3AD0, R612DU_5C3AD0_LEN);
}

/// `sub_57FD40` @ 0x0057FD40 (EAX=a1, EDX=a2, EBX=old_ebx):
/// `r = sub_5732E4(eax=1, edx=a1, ebx=a2, ecx=old_ebx)`; `p = [0x5C5F4C]()`
/// (called with EAX=EDX=r); if dword[p+4]==0, call [0x5C3A28]() then
/// ExitProcess(r) (no return -> `None`), else return -1.
pub const R612DU_57FD40_5C5F4C: u32 = 0x005C_5F4C;
pub const R612DU_57FD40_5C3A28: u32 = 0x005C_3A28;
pub const R612DU_57FD40_EXITPROCESS_IAT: u32 = 0x0058_F4F8;

pub fn r612du_57fd40(
    a1: u32,
    a2: u32,
    old_ebx: u32,
    call_5732e4: impl FnOnce(u32, u32, u32, u32) -> u32,
    call_5c5f4c: impl FnOnce(u32) -> u32,
    dword_at_plus_4: impl FnOnce(u32) -> u32,
    call_5c3a28: impl FnOnce(),
    exit_process: impl FnOnce(u32),
) -> Option<i32> {
    let ret = call_5732e4(1, a1, a2, old_ebx);
    let table = call_5c5f4c(ret);
    if dword_at_plus_4(table) == 0 {
        call_5c3a28();
        exit_process(ret);
        None
    } else {
        Some(-1)
    }
}

/// `sub_471FC0` @ 0x00471FC0: linked-list lookup by first dword.  `first`
/// wraps 0x471F70 (head, 0 = null), `next` wraps 0x471F90 (following node),
/// `value_of` reads `*node`.  Returns the matching node address or 0.
pub fn r612du_471fc0(
    a1: u32,
    first: impl FnOnce() -> u32,
    mut next: impl FnMut() -> u32,
    value_of: impl Fn(u32) -> u32,
) -> u32 {
    let mut result = first();
    while result != 0 {
        if value_of(result) == a1 {
            return result;
        }
        result = next();
    }
    0
}

/// `sub_4895E0` @ 0x004895E0 (EAX=a1, EDX=a2): save dword[a1+8] & 0x10000000;
/// clear bit 0x10 of byte[a1+0xB]; set it when a2==0; return saved value.
pub fn r612du_4895e0(dword_at_a1_plus_8: u32, byte_at_a1_plus_11: &mut u8, a2: u32) -> u32 {
    let saved = dword_at_a1_plus_8 & 0x1000_0000;
    *byte_at_a1_plus_11 &= !0x10u8;
    if a2 == 0 {
        *byte_at_a1_plus_11 |= 0x10;
    }
    saved
}

/// `sub_49EC60` @ 0x0049EC60: clear 0x72B5CC/0x72B5D0, set 0x72B5BC = -1,
/// then `r = sub_505380()`; if r != 0 set dword_5B846C = 0x18.  Return r.
pub fn r612du_49ec60(
    dword_72b5cc: &mut u32,
    dword_72b5d0: &mut u32,
    dword_72b5bc: &mut u32,
    dword_5b846c: &mut u32,
    call_505380: impl FnOnce() -> i32,
) -> i32 {
    *dword_72b5cc = 0;
    *dword_72b5d0 = 0;
    *dword_72b5bc = 0xFFFF_FFFF;
    let result = call_505380();
    if result != 0 {
        *dword_5b846c = 0x18;
    }
    result
}

/// `sub_549EB0` @ 0x00549EB0 (EAX=a1, EDX=a2): call 0x52E200(dword[a1+4], a2);
/// then `idx = i8[a1+0x17]`, `slot = dword[a1] + 44*idx + 0x24`, store
/// dword[a2+8] there.  Returns 1.  (44*idx is `((idx*3)*4-idx)*4`.)
pub fn r612du_549eb0(
    a1: u32,
    a2: u32,
    read_u32: impl Fn(u32) -> u32,
    read_i8: impl FnOnce(u32) -> i8,
    mut write_u32: impl FnMut(u32, u32),
    call_52e200: impl FnOnce(u32, u32),
) -> i32 {
    call_52e200(read_u32(a1.wrapping_add(4)), a2);
    let idx = read_i8(a1.wrapping_add(0x17)) as i32;
    let base = read_u32(a1);
    let addr = base
        .wrapping_add(idx.wrapping_mul(44) as u32)
        .wrapping_add(0x24);
    write_u32(addr, read_u32(a2.wrapping_add(8)));
    1
}

/// `sub_42E0B0` @ 0x0042E0B0 (EAX=result): if dword_5AEBF4==0 return result;
/// choose 17 iff result!=0 && dword_7C4BEC==1, else 16; return 0x42CDF0(arg).
pub fn r612du_42e0b0(
    result: u32,
    dword_5aebf4: u32,
    dword_7c4bec: u32,
    call_42cdf0: impl FnOnce(u32) -> u32,
) -> u32 {
    if dword_5aebf4 == 0 {
        return result;
    }
    let arg = if result != 0 && dword_7c4bec == 1 {
        17
    } else {
        16
    };
    call_42cdf0(arg)
}

/// `sub_431790` @ 0x00431790 (EAX=a1): six words (1,0,0,a1,0x592848,0) are
/// pushed; the first call (GetModuleHandleA @ 0x58F588) consumes the first
/// word (0) and returns the module handle in EAX; the remaining five stacked
/// words stay.  Then EAX is pushed and ShellExecuteA @ 0x58F4A8 is called with
/// (hwnd=hmod, "open", a1, NULL, NULL, 1).  Return 1.
pub const R612DU_OP_592848: u32 = 0x0059_2848;
pub const R612DU_IAT_58F588: u32 = 0x0058_F588;
pub const R612DU_IAT_58F4A8: u32 = 0x0058_F4A8;

pub fn r612du_431790(
    a1: u32,
    get_module_handle_a: impl FnOnce() -> u32,
    shell_execute_a: impl FnOnce(u32, u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    let hmod = get_module_handle_a();
    shell_execute_a(hmod, R612DU_OP_592848, a1, 0, 0, 1);
    1
}

/// `sub_475BD0` @ 0x00475BD0 (EAX=a1): v=sub_4734F0(a1); return 0x80 when
/// v==0, else the zero-extended word at v+0x384.
pub fn r612du_475bd0(
    a1: u32,
    call_4734f0: impl FnOnce(u32) -> u32,
    read_u16: impl FnOnce(u32) -> u16,
) -> u32 {
    let v = call_4734f0(a1);
    if v == 0 {
        0x80
    } else {
        read_u16(v.wrapping_add(0x384)) as u32
    }
}

/// `sub_48AC90` @ 0x0048AC90 (EAX=a1, EDX=a2, EBX=a3): if 0x488AF0(a1)==0
/// return 0; else return 0x48AB00(a1,a2,a3)!=0.
pub fn r612du_48ac90(
    a1: u32,
    a2: u32,
    a3: u32,
    call_488af0: impl FnOnce(u32) -> u32,
    call_48ab00: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    if call_488af0(a1) == 0 {
        return 0;
    }
    u32::from(call_48ab00(a1, a2, a3) != 0)
}

/// `sub_4C6620` @ 0x004C6620: when dword_7C4BE4==0, zero 0x40D28 bytes at
/// 0x7421B0 then `rep movsd` 0x629 dwords from 0x7C3C04 to 0x7421B0.
pub const R612DU_4C6620_DST: u32 = 0x0074_21B0;
pub const R612DU_4C6620_SRC: u32 = 0x007C_3C04;
pub const R612DU_4C6620_LEN: u32 = 0x40D28;
pub const R612DU_4C6620_DWORDS: u32 = 0x629;

pub fn r612du_4c6620(
    dword_7c4be4: u32,
    mut zero_bytes: impl FnMut(u32, u32),
    mut copy_dwords: impl FnMut(u32, u32, u32),
) {
    if dword_7c4be4 == 0 {
        zero_bytes(R612DU_4C6620_DST, R612DU_4C6620_LEN);
        copy_dwords(R612DU_4C6620_DST, R612DU_4C6620_SRC, R612DU_4C6620_DWORDS);
    }
}

/// `sub_5047C0` @ 0x005047C0: call 0x5669F0(eax=this, edx=0x40, ebx=0x59A758,
/// ebp=0x59A710); clamp signed result to [32, 512]; return v << 20.
pub const R612DU_5047C0_EDX: u32 = 0x40;
pub const R612DU_5047C0_EBX: u32 = 0x0059_A758;
pub const R612DU_5047C0_EBP: u32 = 0x0059_A710;

pub fn r612du_5047c0(this: u32, call_5669f0: impl FnOnce(u32, u32, u32, u32) -> i32) -> i32 {
    let mut v = call_5669f0(
        this,
        R612DU_5047C0_EDX,
        R612DU_5047C0_EBX,
        R612DU_5047C0_EBP,
    );
    if v <= 32 {
        v = 32;
    }
    if v >= 512 {
        v = 512;
    }
    v << 20
}

/// `sub_52A990` @ 0x0052A990: return dword[0x8981C4 + 232*a1] == 0.
pub const R612DU_52A990_TABLE: u32 = 0x0089_81C4;
pub const R612DU_52A990_STRIDE: u32 = 232;

pub fn r612du_52a990(a1: u32, read_dword: impl FnOnce(u32) -> u32) -> u32 {
    let addr = R612DU_52A990_TABLE.wrapping_add(a1.wrapping_mul(R612DU_52A990_STRIDE));
    u32::from(read_dword(addr) == 0)
}

/// `sub_5532A0` @ 0x005532A0: build the 4-byte key {bx, dx} on the stack,
/// put 0x5529A0 (comparator) on the stack, ECX=8, EBX=dword[eax+0x44],
/// EDX=dword[eax+0x48], EAX=&key; call 0x56A8C0 (bsearch).  If it returns r,
/// return arithmetic `(dword at r+1) >> 24`; else 0.
pub const R612DU_5532A0_COMPARE: u32 = 0x0055_29A0;
pub const R612DU_5532A0_ECX: u32 = 8;

pub fn r612du_5532a0(
    bx: u16,
    dx: u16,
    a1: u32,
    read_u32: impl Fn(u32) -> u32,
    lookup: impl FnOnce([u16; 2], u32, u32, u32, u32) -> u32,
    read_i32: impl FnOnce(u32) -> i32,
) -> i32 {
    let ebx = read_u32(a1.wrapping_add(0x44));
    let edx = read_u32(a1.wrapping_add(0x48));
    let r = lookup([bx, dx], R612DU_5532A0_ECX, ebx, edx, R612DU_5532A0_COMPARE);
    if r == 0 {
        return 0;
    }
    read_i32(r.wrapping_add(1)) >> 24
}

/// `sub_55B130` @ 0x0055B130 (EAX=a1, EDX=a2): a1 = max_signed(a1, a2);
/// if a1 >= 256 return 256; return the smallest 1<<i (i starts at 5) >= a1.
pub fn r612du_55b130(a1: i32, a2: i32) -> i32 {
    let mut v = a1;
    if v <= a2 {
        v = a2;
    }
    if v >= 256 {
        return 256;
    }
    let mut i = 5u32;
    while (1i32 << i) < v {
        i += 1;
    }
    1i32 << i
}

/// `sub_574000` @ 0x00574000 (EAX=a1, EDX=a2, ECX=a3): call [0x9E7FDC](a2),
/// then `r = [0x9E7FF4](a3)`; store r in dword_A1E350.  If r==0 return 0;
/// else dword[a1+0x20]=dword[r], dword_5C8E7C=a1, dword[a1+0x28]=dword[r+4],
/// return 1.
pub const R612DU_574000_9E7FDC: u32 = 0x009E_7FDC;
pub const R612DU_574000_9E7FF4: u32 = 0x009E_7FF4;

pub fn r612du_574000(
    a1: u32,
    a2: u32,
    a3: u32,
    call_9e7fdc: impl FnOnce(u32),
    call_9e7ff4: impl FnOnce(u32) -> u32,
    dword_a1e350: &mut u32,
    dword_5c8e7c: &mut u32,
    read_u32: impl Fn(u32) -> u32,
    mut write_u32: impl FnMut(u32, u32),
) -> u32 {
    call_9e7fdc(a2);
    let result = call_9e7ff4(a3);
    *dword_a1e350 = result;
    if result == 0 {
        return 0;
    }
    let first = read_u32(result);
    write_u32(a1.wrapping_add(0x20), first);
    let second = read_u32(result.wrapping_add(4));
    *dword_5c8e7c = a1;
    write_u32(a1.wrapping_add(0x28), second);
    1
}

/// `sub_5808B0` @ 0x005808B0: if dword_A1E350==0 return with EAX untouched
/// (`None`); else call [0x9E7FFC](dword_A1E350), set dword_A1E350=0, call
/// 0x56AEF0(dword_5C449C), then return 0x56AEF0(dword_5C44A0).
pub const R612DU_5808B0_9E7FFC: u32 = 0x009E_7FFC;

pub fn r612du_5808b0(
    dword_a1e350: &mut u32,
    dword_5c449c: u32,
    dword_5c44a0: u32,
    call_9e7ffc: impl FnOnce(u32),
    mut call_56aef0: impl FnMut(u32) -> u32,
) -> Option<u32> {
    let old = *dword_a1e350;
    if old == 0 {
        return None;
    }
    call_9e7ffc(old);
    *dword_a1e350 = 0;
    call_56aef0(dword_5c449c);
    Some(call_56aef0(dword_5c44a0))
}

/// `sub_427D90` @ 0x00427D90: for i in 0..39, if byte[0x5CEF98+i]==1 set it
/// to 2.  EAX ends up as the last i (38) in every path.
pub const R612DU_5CEF98: u32 = 0x005C_EF98;
pub const R612DU_427D90_LEN: usize = 39;

pub fn r612du_427d90(bytes: &mut [u8; R612DU_427D90_LEN]) -> i32 {
    let mut result = 0i32;
    for i in 0..R612DU_427D90_LEN {
        if bytes[i] == 1 {
            bytes[i] = 2;
        }
        result = i as i32;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;

    fn fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r612du_code_table_matches_hashes_sizes_and_call_targets() {
        assert_eq!(R612DU_EAS.len(), 28);
        assert_eq!(R612DU_SIZES.len(), 28);
        assert_eq!(R612DU_CODE.len(), 28);
        assert_eq!(R612DU_CALLS.len(), 28);
        let mut total = 0usize;
        for i in 0..28 {
            assert_eq!(R612DU_CODE[i].len(), R612DU_SIZES[i] as usize, "size {}", i);
            assert_eq!(fnv64(R612DU_CODE[i]), R612DU_CODE_FNV64[i], "fnv {}", i);
            assert_eq!(R612DU_CODE_SHA256[i].len(), 64, "sha {}", i);
            let mut calls = 0usize;
            for &(off, target) in R612DU_CALLS[i] {
                assert_eq!(
                    r612du_call_target(R612DU_CODE[i], R612DU_EAS[i], off as usize),
                    Some(target),
                    "call {} +{}",
                    i,
                    off
                );
                calls += 1;
            }
            total += calls;
        }
        assert_eq!(total, 26);
    }

    #[test]
    fn r612du_dump_constants_match_observed_spread() {
        // Values read through kit.load() from the 7 sparse dumps.
        assert_eq!(R612DU_8290A0, [0; 7]);
        assert_eq!(R612DU_7C4BEC, [0; 7]);
        assert_eq!(R612DU_5C5D28, [1; 7]);
        assert_eq!(R612DU_7C4BF4, [0; 7]);
        assert_eq!(R612DU_82581C, [0; 7]);
        assert_eq!(R612DU_7C4BE4, [0; 7]);
        assert_eq!(R612DU_5BF26C, [0, 0, 0, 0, 0, 1, 1]);
        assert_eq!(R612DU_5BF270, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(
            R612DU_5C4350,
            [0x00B40FA0, 0x001F0FA0, 0x001F0FA0, 0x028F0FA0, 0x001F0FA0, 0x00A80FA0, 0x001F0FA0]
        );
        assert_eq!(R612DU_9E94D4, [0; 7]);
        assert_eq!(R612DU_5C3AD0_DW0, [0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(R612DU_5C3AD0_DW4, [0, 0, 0, 0, 0x100, 0, 0]);
        assert_eq!(R612DU_5C5F4C, [0x00560AFC; 7]);
        assert_eq!(R612DU_5C3A28, [0x00546BB0; 7]);
        assert_eq!(R612DU_5C3AD0, 0x005C3AD0);
        assert_eq!(R612DU_5AEBF4, [1; 7]);
        assert_eq!(R612DU_5B846C, [0x29; 7]);
        assert_eq!(
            R612DU_72B5D0,
            [0x77A, 0x764, 0x768, 0x768, 0x768, 0x944, 0x1679]
        );
        assert_eq!(R612DU_7C3C04_DW0, [0x18A4; 7]);
        assert_eq!(
            R612DU_7421B0_DW0,
            [0x18A4, 0x18A4, 0x18A4, 0x18A4, 0x18A4, 0, 0x18A4]
        );
        assert_eq!(R612DU_5CEF98_ONES, [4, 4, 4, 3, 3, 0, 4]);
        assert_eq!(R612DU_5CEF98_TWOS, [0; 7]);
        assert_eq!(R612DU_A1E350, [0; 7]);
        assert_eq!(R612DU_5C449C, [0; 7]);
        assert_eq!(R612DU_5C44A0[0], 0x052E0830);
        assert_eq!(R612DU_59A710, [0x3453464E; 7]);
        assert_eq!(R612DU_59A758, [0x486E774F; 7]);
        assert_eq!(R612DU_898AD4[0], 0x00666964);
        assert_eq!(R612DU_898AD4[5], 0);
        assert_eq!(R612DU_87F76C_DW0, [0xD, 0x3B, 0x3A, 0x38, 0x35, 0, 0x39]);
        assert_eq!(R612DU_592848_OP, b"open\0");
        assert_eq!(R612DU_7C3C04_DIFF_DWORDS, [22, 21, 21, 22, 22, 357, 21]);
        // 0x87F76C + 0x12C00 = 0x89236C; + 0x5DC0 = 0x89812C.
        assert_eq!(0x0087F76Cu32.wrapping_add(0x12C00), 0x0089236C);
        assert_eq!(0x0089236Cu32.wrapping_add(0x5DC0), 0x0089812C);
        assert_eq!(0x7C3C04u32 + 0x629 * 4, 0x7C3C04 + 0x18A4);
    }

    #[test]
    fn r612du_511730_resets_two_globals() {
        let mut a = 2u32;
        let mut b = 2u32;
        r612du_511730(&mut a, &mut b);
        assert_eq!((a, b), (0, 0));

        let mut a = 1u32;
        let mut b = 9u32;
        r612du_511730(&mut a, &mut b);
        assert_eq!((a, b), (0, 9), "8290A0==1 skips the 7C4BEC clear");

        let mut a = 0u32;
        let mut b = 9u32;
        r612du_511730(&mut a, &mut b);
        assert_eq!((a, b), (0, 9), "8290A0==0 skips the 7C4BEC clear");

        let mut a = 0x8000_0000u32;
        let mut b = 2u32;
        r612du_511730(&mut a, &mut b);
        assert_eq!((a, b), (0, 0), "u32 compare is not1/not0, signed b >= 2");

        let mut a = 3u32;
        let mut b = 1u32;
        r612du_511730(&mut a, &mut b);
        assert_eq!((a, b), (0, 1), "7C4BEC < 2 is left alone");

        let mut a = 3u32;
        let mut b = (-1i32) as u32;
        r612du_511730(&mut a, &mut b);
        assert_eq!((a, b), (0, u32::MAX), "negative 7C4BEC is below 2");

        // All 7 dumps hold 0/0, so the observed post-state stays 0/0.
        let mut a = R612DU_8290A0[0];
        let mut b = R612DU_7C4BEC[0];
        r612du_511730(&mut a, &mut b);
        assert_eq!((a, b), (0, 0));
    }

    #[test]
    fn r612du_5135e0_accepts_digits_and_signs() {
        for c in b'0'..=b'9' {
            assert!(r612du_5135e0(c), "digit {}", c as char);
        }
        assert!(r612du_5135e0(b'-'));
        assert!(r612du_5135e0(b'+'));
        for c in [0u8, b' ', b'/', b'.', b':', b'A', b'a', 0x7F, 0xFF] {
            assert!(!r612du_5135e0(c), "reject {c}");
        }
    }

    #[test]
    fn r612du_55c940_initialises_once() {
        let mut flag = 0u32;
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        r612du_55c940(
            &mut flag,
            |p, n| log.borrow_mut().push(("zero", p, n)),
            |f| log.borrow_mut().push(("atexit", f, 0)),
        );
        assert_eq!(flag, 1);
        assert_eq!(
            *log.borrow(),
            vec![
                ("zero", 0x005C70A0u32, 0xB8u32),
                ("atexit", 0x0055C980u32, 0)
            ]
        );
        r612du_55c940(
            &mut flag,
            |_, _| panic!("guard non-zero: must not clear"),
            |_| panic!("guard non-zero: must not register"),
        );
        assert_eq!(flag, 1);

        // Observed dword_5C5D28 is 1 in all 7 dumps.
        let mut observed = R612DU_5C5D28[0];
        r612du_55c940(&mut observed, |_, _| panic!(), |_| panic!());
        assert_eq!(observed, 1);
    }

    #[test]
    fn r612du_4092a0_sets_flag_byte_once() {
        let v2 = 0x3000u32;
        let flag = Cell::new(0u8);
        let ret = r612du_4092a0(
            0x2000,
            |a| {
                assert_eq!(a, 0x2000 + 0x298);
                v2
            },
            |a| {
                assert_eq!(a, v2 + 1);
                flag.get()
            },
            |a, v| {
                assert_eq!(a, v2 + 1);
                flag.set(v);
            },
        );
        assert_eq!((ret, flag.get()), (1, 1));
        let ret = r612du_4092a0(
            0x2000,
            |_| v2,
            |a| {
                assert_eq!(a, v2 + 1);
                flag.get()
            },
            |_, _| panic!("already-set flag must not be rewritten"),
        );
        assert_eq!((ret, flag.get()), (0, 1));
    }

    #[test]
    fn r612du_409550_sets_flag_byte_once() {
        let v2 = 0x4000u32;
        let flag = Cell::new(0u8);
        let ret = r612du_409550(
            0x2000,
            |a| {
                assert_eq!(a, 0x2000 + 0x774);
                v2
            },
            |a| {
                assert_eq!(a, v2 + 1);
                flag.get()
            },
            |a, v| {
                assert_eq!(a, v2 + 1);
                flag.set(v);
            },
        );
        assert_eq!((ret, flag.get()), (1, 1));
        let ret = r612du_409550(
            0x2000,
            |_| v2,
            |a| {
                assert_eq!(a, v2 + 1);
                flag.get()
            },
            |_, _| panic!("already-set flag must not be rewritten"),
        );
        assert_eq!((ret, flag.get()), (0, 1));
    }

    #[test]
    fn r612du_48e0f0_recomputes_bit0_from_mode() {
        for mode in 1u32..=5 {
            let mut b = 0xFFu8;
            assert_eq!(r612du_48e0f0(&mut b, mode), 0);
            let expected = if [1, 2, 4].contains(&mode) {
                0xFF
            } else {
                0xFE
            };
            assert_eq!(b, expected, "mode {}", mode);
        }
        let mut b = 0u8;
        assert_eq!(r612du_48e0f0(&mut b, 0), 0);
        assert_eq!(b, 0);
        let mut b = 0x54u8;
        assert_eq!(r612du_48e0f0(&mut b, 4), 0);
        assert_eq!(b, 0x55);
        // All 7 dumps hold dword_7C4BF4 = 0 -> bit 0 stays clear.
        let mut b = 0xFFu8;
        assert_eq!(r612du_48e0f0(&mut b, R612DU_7C4BF4[0]), 0);
        assert_eq!(b, 0xFE);
    }

    #[test]
    fn r612du_4a37d0_zeroes_three_regions() {
        let log = RefCell::new(Vec::<(u32, u32)>::new());
        r612du_4a37d0(|p, n| log.borrow_mut().push((p, n)));
        assert_eq!(
            *log.borrow(),
            vec![(0x007C4BF8, 0x42), (0x007C4C3A, 0x62), (0x007C4BD8, 8)]
        );
        assert_eq!(0x007C4BF8u32 + 0x42, 0x007C4C3A);
    }

    #[test]
    fn r612du_4ab680_selects_on_byte76() {
        assert_eq!(r612du_4ab680(0x1111, 0x2222, 0xFF), 0x1111);
        assert_eq!(r612du_4ab680(0x1111, 0x2222, 0xFE), 0x2222);
        assert_eq!(r612du_4ab680(0x1111, 0x2222, 0), 0x2222);
        assert_eq!(r612du_4ab680(0, 0x2222, 0xFF), 0);
    }

    #[test]
    fn r612du_5211a0_sets_flags_and_calls_two_routines() {
        let mut g1 = 7u32;
        let mut g2 = 8u32;
        let log = RefCell::new(Vec::<&'static str>::new());
        let out = r612du_5211a0(
            0,
            0,
            &mut g1,
            &mut g2,
            || log.borrow_mut().push("523b00"),
            || {
                log.borrow_mut().push("51cc90");
                0x1234
            },
        );
        assert_eq!(out, Some(0x1234));
        assert_eq!((g1, g2), (1, 1));
        assert_eq!(*log.borrow(), vec!["523b00", "51cc90"]);

        let mut h1 = 7u32;
        let mut h2 = 8u32;
        let out = r612du_5211a0(1, 0, &mut h1, &mut h2, || panic!(), || panic!());
        assert_eq!(out, None, "82581C!=0 skips and leaves EAX untouched");
        assert_eq!((h1, h2), (7, 8));

        let mut k1 = 7u32;
        let mut k2 = 8u32;
        let out = r612du_5211a0(0, 2, &mut k1, &mut k2, || panic!(), || panic!());
        assert_eq!(out, None, "7C4BE4 > 1 skips");
        assert_eq!((k1, k2), (7, 8));

        let mut m1 = 0u32;
        let mut m2 = 0u32;
        let out = r612du_5211a0(0, -1, &mut m1, &mut m2, || {}, || 5);
        assert_eq!(out, Some(5), "signed compare: -1 <= 1 runs");
        assert_eq!((m1, m2), (1, 1));

        // Observed dumps: 82581C=0, 7C4BE4=0; dialog/pause already show 5BF26C=1.
        let (mut s1, mut s2) = (R612DU_5BF26C[5], R612DU_5BF270[5]);
        let out = r612du_5211a0(
            R612DU_82581C[5],
            R612DU_7C4BE4[5] as i32,
            &mut s1,
            &mut s2,
            || {},
            || 42,
        );
        assert_eq!(out, Some(42));
        assert_eq!((s1, s2), (1, 1));
    }

    #[test]
    fn r612du_528ce0_zeroes_three_contiguous_chunks() {
        let log = RefCell::new(Vec::<(u32, u32)>::new());
        r612du_528ce0(|p, n| log.borrow_mut().push((p, n)));
        assert_eq!(
            *log.borrow(),
            vec![
                (0x0087F76C, 0x12C00),
                (0x0089236C, 0x5DC0),
                (0x0089812C, 0x80)
            ]
        );
        assert_eq!(0x0087F76Cu32 + 0x12C00, 0x0089236C);
        assert_eq!(0x0089236Cu32 + 0x5DC0, 0x0089812C);
        assert_eq!(0x12C00u32 + 0x5DC0 + 0x80, 0x18A40);
    }

    #[test]
    fn r612du_5520c0_creates_section_once_and_flags() {
        let mut sec = 0u32;
        let mut d = 0u32;
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        r612du_5520c0(
            &mut sec,
            &mut d,
            || {
                log.borrow_mut().push(("create", 0, 0));
                0x1234
            },
            |p, n| log.borrow_mut().push(("zero", p, n)),
        );
        assert_eq!(sec, 0x1234);
        assert_eq!(d, 1, "dword_9E94D4 is set to ECX=1");
        assert_eq!(
            *log.borrow(),
            vec![("create", 0, 0), ("zero", 0x5C3AD0, 0x80)]
        );
        r612du_5520c0(
            &mut sec,
            &mut d,
            || panic!("non-null dword_5C4350 must not be recreated"),
            |p, n| assert_eq!((p, n), (0x5C3AD0, 0x80)),
        );
        assert_eq!((sec, d), (0x1234, 1));

        // 0x5C4350 is non-NULL in all 7 dumps -> the observed path skips 0x555490.
        let mut observed = R612DU_5C4350[0];
        let mut flag = 0u32;
        r612du_5520c0(&mut observed, &mut flag, || panic!(), |_, _| {});
        assert_eq!(observed, 0x00B40FA0);
        assert_eq!(flag, 1);
    }

    #[test]
    fn r612du_57fd40_forwards_args_and_chooses_exit_or_minus_one() {
        let log = RefCell::new(Vec::<(&'static str, u32, u32, u32, u32)>::new());
        let ret = r612du_57fd40(
            0xA1,
            0xA2,
            0xE1,
            |e, d, b, c| {
                log.borrow_mut().push(("5732e4", e, d, b, c));
                0x4444
            },
            |r| {
                log.borrow_mut().push(("5c5f4c", r, 0, 0, 0));
                0x9000
            },
            |p| {
                assert_eq!(p, 0x9000);
                1
            },
            || panic!("[p+4]!=0 must not call 5C3A28"),
            |_| panic!("[p+4]!=0 must not exit"),
        );
        assert_eq!(ret, Some(-1));
        assert_eq!(
            *log.borrow(),
            vec![("5732e4", 1, 0xA1, 0xA2, 0xE1), ("5c5f4c", 0x4444, 0, 0, 0)]
        );

        let log2 = RefCell::new(Vec::<(&'static str, u32, u32, u32, u32)>::new());
        let ret = r612du_57fd40(
            0xA1,
            0xA2,
            0xE1,
            |_, _, _, _| 0x1111,
            |_| 0x9000,
            |p| {
                assert_eq!(p, 0x9000);
                0
            },
            || log2.borrow_mut().push(("5c3a28", 0, 0, 0, 0)),
            |r| log2.borrow_mut().push(("exit", r, 0, 0, 0)),
        );
        assert_eq!(ret, None, "ExitProcess never returns");
        assert_eq!(
            *log2.borrow(),
            vec![("5c3a28", 0, 0, 0, 0), ("exit", 0x1111, 0, 0, 0)]
        );
    }

    #[test]
    fn r612du_471fc0_walks_until_value_matches() {
        let calls = Cell::new(0u32);
        let nodes = [0x2000u32, 0x3000u32, 0x4000u32];
        let vals = [5u32, 9u32, 7u32];
        let read = |p: u32| vals[nodes.iter().position(|&n| n == p).unwrap()];
        let ret = r612du_471fc0(
            9,
            || {
                calls.set(calls.get() + 1);
                nodes[0]
            },
            || {
                let k = calls.get() as usize;
                calls.set(k as u32 + 1);
                if k < nodes.len() {
                    nodes[k]
                } else {
                    0
                }
            },
            read,
        );
        assert_eq!(ret, 0x3000);
        assert_eq!(
            calls.get(),
            2,
            "iterates head then one next; stops at match"
        );

        let calls = Cell::new(0u32);
        let ret = r612du_471fc0(
            1,
            || {
                calls.set(1);
                nodes[0]
            },
            || {
                let k = calls.get() as usize;
                calls.set(k as u32 + 1);
                if k < nodes.len() {
                    nodes[k]
                } else {
                    0
                }
            },
            read,
        );
        assert_eq!(ret, 0);
        assert_eq!(calls.get(), 4, "three nodes + one null next call");

        let ret = r612du_471fc0(5, || 0, || panic!("empty head must not advance"), read);
        assert_eq!(ret, 0);
    }

    #[test]
    fn r612du_4895e0_saves_mask_and_toggles_bit() {
        let mut b = 0xFFu8;
        assert_eq!(r612du_4895e0(0x1000_0000, &mut b, 0), 0x1000_0000);
        assert_eq!(b, 0xFF, "clear then set back when a2==0");
        let mut b = 0xFFu8;
        assert_eq!(r612du_4895e0(0xEFFF_FFFF, &mut b, 7), 0x0000_0000);
        assert_eq!(b, 0xEF);
        let mut b = 0u8;
        assert_eq!(r612du_4895e0(0x0FFF_FFFF, &mut b, 0), 0);
        assert_eq!(b, 0x10);
        let mut b = 0x10u8;
        assert_eq!(r612du_4895e0(0x1000_0001, &mut b, 1), 0x1000_0000);
        assert_eq!(b, 0);
    }

    #[test]
    fn r612du_49ec60_resets_globals_and_returns_callee_result() {
        let mut cc = 99u32;
        let mut d0 = 88u32;
        let mut bc = 77u32;
        let mut g = 66u32;
        let ret = r612du_49ec60(&mut cc, &mut d0, &mut bc, &mut g, || 0);
        assert_eq!(ret, 0);
        assert_eq!((cc, d0, bc, g), (0, 0, 0xFFFF_FFFF, 66));
        let ret = r612du_49ec60(&mut cc, &mut d0, &mut bc, &mut g, || 0x55);
        assert_eq!(ret, 0x55);
        assert_eq!((cc, d0, bc, g), (0, 0, 0xFFFF_FFFF, 0x18));

        // Observed dumps: 72B5CC is 0xD in 5 dumps, 0 in dialog/pause;
        // starting from the former the call resets all three fields.
        let mut a = R612DU_72B5CC[0];
        let mut b = R612DU_72B5D0[0];
        let mut c = R612DU_72B5BC[0];
        let mut d = R612DU_5B846C[0];
        assert_eq!(r612du_49ec60(&mut a, &mut b, &mut c, &mut d, || 1), 1);
        assert_eq!((a, b, c, d), (0, 0, 0xFFFF_FFFF, 0x18));
    }

    #[test]
    fn r612du_549eb0_writes_dword_via_signed_byte_index() {
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let base = Cell::new(0x6000u32);
        let idx = Cell::new(3i8);
        let ret = r612du_549eb0(
            0x1000,
            0x2000,
            |a| match a {
                0x1004 => 0x1111,
                0x1000 => base.get(),
                0x2008 => 0xCAFE_BABE,
                _ => panic!("unexpected read {a:#x}"),
            },
            |a| {
                assert_eq!(a, 0x1017);
                idx.get()
            },
            |a, v| log.borrow_mut().push(("write", a, v)),
            |p, q| log.borrow_mut().push(("52e200", p, q)),
        );
        assert_eq!(ret, 1);
        assert_eq!(
            *log.borrow(),
            vec![
                ("52e200", 0x1111, 0x2000),
                ("write", 0x6000 + 3 * 44 + 0x24, 0xCAFE_BABE)
            ]
        );

        let log = RefCell::new(Vec::<(u32, u32)>::new());
        let ret = r612du_549eb0(
            0x1000,
            0x2000,
            |a| match a {
                0x1004 => 0,
                0x1000 => 0x6000,
                0x2008 => 7,
                _ => panic!(),
            },
            |_| -1i8,
            |a, v| log.borrow_mut().push((a, v)),
            |_, _| {},
        );
        assert_eq!(ret, 1);
        assert_eq!(*log.borrow(), vec![(0x6000u32.wrapping_sub(44) + 0x24, 7)]);
    }

    #[test]
    fn r612du_42e0b0_selects_arg_16_or_17() {
        let seen = Cell::new(0u32);
        assert_eq!(
            r612du_42e0b0(5, 1, 1, |a| {
                seen.set(a);
                0xAAAA
            }),
            0xAAAA
        );
        assert_eq!(seen.get(), 17);
        assert_eq!(
            r612du_42e0b0(0, 1, 1, |a| {
                seen.set(a);
                0
            }),
            0
        );
        assert_eq!(seen.get(), 16);
        assert_eq!(
            r612du_42e0b0(5, 1, 0, |a| {
                seen.set(a);
                0
            }),
            0
        );
        assert_eq!(seen.get(), 16);
        assert_eq!(
            r612du_42e0b0(5, 1, 2, |a| {
                seen.set(a);
                0
            }),
            0
        );
        assert_eq!(seen.get(), 16);
        assert_eq!(r612du_42e0b0(0x77, 0, 1, |_| panic!()), 0x77);
        // 5AEBF4 is 1 and 7C4BEC is 0 in all 7 dumps -> arg 16 for non-zero input.
        assert_eq!(
            r612du_42e0b0(5, R612DU_5AEBF4[0], R612DU_7C4BEC[0], |a| {
                seen.set(a);
                0
            }),
            0
        );
        assert_eq!(seen.get(), 16);
    }

    #[test]
    fn r612du_431790_shell_executes_open_with_module_handle() {
        let seen = Cell::new(0u32);
        let ret = r612du_431790(
            0x7777,
            || 0x5555,
            |h, o, f, p, d, s| {
                assert_eq!((h, o, f, p, d, s), (0x5555, 0x592848, 0x7777, 0, 0, 1));
                seen.set(h);
                42
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(seen.get(), 0x5555);
        let ret = r612du_431790(
            0x7777,
            || 0,
            |h, o, f, p, d, s| {
                assert_eq!((h, o, f, p, d, s), (0, 0x592848, 0x7777, 0, 0, 1));
                0
            },
        );
        assert_eq!(ret, 1);
    }

    #[test]
    fn r612du_475bd0_reads_u16_or_defaults_to_128() {
        assert_eq!(
            r612du_475bd0(
                0x42,
                |a| {
                    assert_eq!(a, 0x42);
                    0
                },
                |_| panic!()
            ),
            0x80
        );
        assert_eq!(
            r612du_475bd0(
                0x42,
                |_| 0x2000,
                |a| {
                    assert_eq!(a, 0x2384);
                    0xABCDu16
                }
            ),
            0xABCD
        );
        assert_eq!(r612du_475bd0(0, |_| 1, |_| 0xFFFF), 0xFFFF);
    }

    #[test]
    fn r612du_48ac90_is_first_and_second() {
        let second = Cell::new(0u32);
        assert_eq!(
            r612du_48ac90(
                1,
                2,
                3,
                |a| {
                    assert_eq!(a, 1);
                    0
                },
                |_, _, _| {
                    second.set(1);
                    1
                }
            ),
            0
        );
        assert_eq!(second.get(), 0, "first==0 must not call the second routine");
        assert_eq!(
            r612du_48ac90(
                1,
                2,
                3,
                |a| {
                    assert_eq!(a, 1);
                    7
                },
                |a, b, c| {
                    assert_eq!((a, b, c), (1, 2, 3));
                    0
                }
            ),
            0
        );
        assert_eq!(
            r612du_48ac90(
                1,
                2,
                3,
                |_| 7,
                |a, b, c| {
                    assert_eq!((a, b, c), (1, 2, 3));
                    9
                }
            ),
            1
        );
    }

    #[test]
    fn r612du_4c6620_zeroes_then_copies_6308_bytes() {
        let log = RefCell::new(Vec::<(&'static str, u32, u32, u32)>::new());
        r612du_4c6620(
            0,
            |p, n| log.borrow_mut().push(("zero", p, n, 0)),
            |d, s, c| log.borrow_mut().push(("movsd", d, s, c)),
        );
        assert_eq!(
            *log.borrow(),
            vec![
                ("zero", 0x7421B0, 0x40D28, 0),
                ("movsd", 0x7421B0, 0x7C3C04, 0x629)
            ]
        );
        assert_eq!(0x629u32 * 4, 0x18A4);
        r612du_4c6620(1, |_, _| panic!(), |_, _, _| panic!());
        r612du_4c6620(0xFFFF_FFFF, |_, _| panic!(), |_, _, _| panic!());
    }

    #[test]
    fn r612du_5047c0_clamps_calibrated_shift() {
        let seen = RefCell::new(Vec::<(u32, u32, u32, u32)>::new());
        let run = |v: i32| {
            r612du_5047c0(0x1234, |a, d, b, bp| {
                seen.borrow_mut().push((a, d, b, bp));
                v
            })
        };
        assert_eq!(run(-5), 32 << 20);
        assert_eq!(run(0), 32 << 20);
        assert_eq!(run(32), 32 << 20);
        assert_eq!(run(33), 33 << 20);
        assert_eq!(run(64), 64 << 20);
        assert_eq!(run(511), 511 << 20);
        assert_eq!(run(512), 512 << 20);
        assert_eq!(run(1000), 512 << 20);
        assert_eq!(run(i32::MAX), 512 << 20);
        assert_eq!(*seen.borrow(), vec![(0x1234, 0x40, 0x59A758, 0x59A710); 9]);
        assert_eq!(run(100), 100 << 20);
    }

    #[test]
    fn r612du_52a990_tests_zero_at_232_byte_stride() {
        assert_eq!(
            r612du_52a990(0, |a| {
                assert_eq!(a, 0x8981C4);
                0
            }),
            1
        );
        assert_eq!(r612du_52a990(1, |_| 7), 0);
        assert_eq!(
            r612du_52a990(10, |a| {
                assert_eq!(a, 0x898AD4);
                0x00666964
            }),
            0
        );
        assert_eq!(
            r612du_52a990(57, |a| {
                assert_eq!(a, 0x89B56C);
                0
            }),
            1
        );
        // The only non-zero observed entry among the probed slots is a1=10.
        let v = R612DU_898AD4[0];
        assert_eq!(r612du_52a990(10, |_| v), 0);
        assert_eq!(r612du_52a990(10, |_| R612DU_898AD4[5]), 1);
    }

    #[test]
    fn r612du_5532a0_looks_up_key_and_sign_extends_high_byte() {
        let seen = RefCell::new(Vec::<([u16; 2], u32, u32, u32, u32)>::new());
        let ret = r612du_5532a0(
            0x1234,
            0x5678,
            0x2000,
            |a| match a {
                0x2044 => 0x3000,
                0x2048 => 5,
                _ => panic!(),
            },
            |key, ecx, ebx, edx, func| {
                seen.borrow_mut().push((key, ecx, ebx, edx, func));
                0x4000
            },
            |a| {
                assert_eq!(a, 0x4001);
                0x7F00_0000
            },
        );
        assert_eq!(ret, 0x7F);
        assert_eq!(
            *seen.borrow(),
            vec![([0x1234u16, 0x5678u16], 8, 0x3000, 5, 0x0055_29A0)]
        );

        let ret = r612du_5532a0(
            1,
            2,
            0x10,
            |_| 0,
            |_, _, _, _, _| 0,
            |_| panic!("null lookup result has no payload"),
        );
        assert_eq!(ret, 0);
        let ret = r612du_5532a0(
            1,
            2,
            0x10,
            |_| 0,
            |_, _, _, _, _| 0x100,
            |a| {
                assert_eq!(a, 0x101);
                i32::MIN
            },
        );
        assert_eq!(ret, -128, "SAR 24 replicates the sign bit");
    }

    #[test]
    fn r612du_55b130_rounds_up_to_power_of_two() {
        for (a, b, want) in [
            (1, 1, 32),
            (32, 0, 32),
            (33, 0, 64),
            (64, 0, 64),
            (65, 0, 128),
            (128, 0, 128),
            (129, 0, 256),
            (255, 0, 256),
            (256, 0, 256),
            (1000, -5, 256),
            (5, 40, 64),
            (5, 33, 64),
            (-5, -9, 32),
        ] {
            assert_eq!(r612du_55b130(a, b), want, "({a},{b})");
        }
        // 1<<i loop is signed: 32 >= any negative v, so it returns at i=5.
        assert_eq!(r612du_55b130(i32::MIN, i32::MIN), 32);
    }

    #[test]
    fn r612du_574000_stores_lookup_pair_and_global_owner() {
        let mem = RefCell::new(HashMap::<u32, u32>::from([
            (0x5000, 0x1111_2222),
            (0x5004, 0x3333_4444),
            (0x1020, 0),
            (0x1028, 0),
        ]));
        let log = RefCell::new(Vec::<(&'static str, u32)>::new());
        let mut slot = 0u32;
        let mut owner = 0u32;
        let ret = r612du_574000(
            0x1000,
            0xA2,
            0xA3,
            |p| {
                assert_eq!(p, 0xA2);
                log.borrow_mut().push(("9e7fdc", p));
            },
            |p| {
                assert_eq!(p, 0xA3);
                log.borrow_mut().push(("9e7ff4", p));
                0x5000
            },
            &mut slot,
            &mut owner,
            |a| *mem.borrow().get(&a).unwrap_or(&0),
            |a, v| {
                log.borrow_mut().push(("write", a));
                mem.borrow_mut().insert(a, v);
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(slot, 0x5000);
        assert_eq!(owner, 0x1000);
        assert_eq!(mem.borrow().get(&0x1020), Some(&0x1111_2222));
        assert_eq!(mem.borrow().get(&0x1028), Some(&0x3333_4444));
        assert_eq!(
            *log.borrow(),
            vec![
                ("9e7fdc", 0xA2),
                ("9e7ff4", 0xA3),
                ("write", 0x1020),
                ("write", 0x1028)
            ]
        );

        let mut slot = 0x99u32;
        let mut owner = 0x77u32;
        let ret = r612du_574000(
            0x1000,
            1,
            2,
            |_| {},
            |_| 0,
            &mut slot,
            &mut owner,
            |_| panic!("null result must not be read"),
            |_, _| panic!("null result must not write"),
        );
        assert_eq!(ret, 0);
        assert_eq!((slot, owner), (0, 0x77));
    }

    #[test]
    fn r612du_5808b0_releases_and_frees_two_globals() {
        let calls = RefCell::new(Vec::<(&'static str, u32)>::new());
        let mut slot = 0x5000u32;
        let out = r612du_5808b0(
            &mut slot,
            0x77,
            0x88,
            |p| calls.borrow_mut().push(("9e7ffc", p)),
            |v| {
                calls.borrow_mut().push(("56aef0", v));
                if v == 0x77 {
                    10
                } else {
                    20
                }
            },
        );
        assert_eq!(out, Some(20));
        assert_eq!(slot, 0);
        assert_eq!(
            *calls.borrow(),
            vec![("9e7ffc", 0x5000), ("56aef0", 0x77), ("56aef0", 0x88)]
        );

        let mut slot = 0u32;
        let out = r612du_5808b0(
            &mut slot,
            0x77,
            0x88,
            |_| panic!("null A1E350 must not call 9E7FFC"),
            |_| panic!("null A1E350 must not free"),
        );
        assert_eq!(out, None);
        assert_eq!(slot, 0);
    }

    #[test]
    fn r612du_427d90_upgrades_ones_and_returns_38() {
        let mut bytes = [0u8; 39];
        bytes[3..7].copy_from_slice(&[1, 1, 1, 1]);
        let ret = r612du_427d90(&mut bytes);
        assert_eq!(ret, 38);
        assert_eq!(&bytes[..8], &[0, 0, 0, 2, 2, 2, 2, 0]);
        assert_eq!(bytes.iter().filter(|&&b| b == 2).count(), 4);
        assert_eq!(bytes.iter().filter(|&&b| b == 1).count(), 0);
        let ret = r612du_427d90(&mut bytes);
        assert_eq!(ret, 38);
        assert_eq!(bytes.iter().filter(|&&b| b == 2).count(), 4);

        let mut zeros = [0u8; 39];
        assert_eq!(r612du_427d90(&mut zeros), 38);
        assert!(zeros.iter().all(|&b| b == 0));

        let mut mixed = [0u8; 39];
        mixed[3..6].copy_from_slice(&[1, 1, 1]);
        mixed[10] = 2;
        mixed[38] = 1;
        assert_eq!(r612du_427d90(&mut mixed), 38);
        assert_eq!(mixed.iter().filter(|&&b| b == 2).count(), 5);
        assert_eq!(mixed.iter().filter(|&&b| b == 1).count(), 0);
    }
}
