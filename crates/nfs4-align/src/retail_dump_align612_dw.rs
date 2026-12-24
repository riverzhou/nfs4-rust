//! Round 612 Batch DW -- dump-numeric alignment of 28 tiny functions (58..61 B).
//!
//! Every code byte, direct call target and observed global below was read from the
//! seven sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) via
//! `tools/research/dump_align_kit.py`, which maps VAs through each
//! `*.full.bin.ranges.json` sidecar.  No perceptual or reference-image data is used.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x00451EE0 | 58 | `sub_451EE0` | if dword_67EC0C!=0 free it; dword_67EC0C=0; memset_(0x67EB44,0,0xC8); returns 1 |
//! | 0x004AA110 | 58 | `sub_4AA110` | calls 0x4A9FD0 (EDX preserved =0), then word_5B926E[i]=40*i+450 for i in 0..11 |
//! | 0x004D1910 | 58 | `sub_4D1910` | if dword_7CBAD0!=0 && dword_7CBACC!=0: release(dword_7CBAD0), 0x547C8C(0x7CBACC,0x40020), dword_7CBAD0=0; returns EAX |
//! | 0x005215E0 | 58 | `sub_5215E0` | *a2=dword_8554B0[a1] (movsd, scaled index wraps); returns 4 |
//! | 0x0052E340 | 58 | `sub_52E340` | 0x52C700(a1,&v2,&v3); on success returns *(u32)(v2+0x28); on failure 0x4010E0(0x59F62C), returns 0 |
//! | 0x00552C90 | 58 | `sub_552C90` | if dword_5C4464!=0 call [[dword_5B9A48]+0x18](dword_5C4464, ecx=0); dword_5C4464=ECX; dword_5C4460=0; returns EAX |
//! | 0x00489850 | 59 | `sub_489850` | v4=0x4884E0(a1,a2); if nonnull dword[v4+0x14]=a3 and returns 1; else returns 0 |
//! | 0x004C00F0 | 59 | `sub_4C00F0` | if dword_741CC4!=-1: 0x4C0410(), emit (i32)*(dword_741CD6+8*i)>>16, then (i32)*(dword_741CD2+8*i)>>16; returns last EAX |
//! | 0x00519F60 | 59 | `sub_519F60` | a1[0]=a2; a1[1]=ebx; a1[2]=ecx; a1[3]=[esp+8]; returns [esp+8] (ret 4) |
//! | 0x00557FF0 | 59 | `sub_557FF0` | EnterCriticalSection(cs); sendto(socket,0x9ED3C2,66,0,addr,14); LeaveCriticalSection(cs) |
//! | 0x0042C510 | 60 | `sub_42C510` | for i in 0..39: dword[0x5CF1F4+8*i]=-1 and dword[0x5CF1F8+8*i]=-1; returns EAX=38 |
//! | 0x00438550 | 60 | `sub_438550` | dword_7C3D3C=(dword_7C3D3C+1)%4 (signed idiv); calls 0x438250; returns its EAX |
//! | 0x0043A6F0 | 60 | `sub_43A6F0` | dword_65A9EC=a1; a2==0 -> 0x43A620(a1,a3); a2==2 -> 0x43A650(a1); else returns a2 |
//! | 0x00487840 | 60 | `sub_487840` | calls 0x487810; if dword_7C3D20>=dword_727524 (signed) dword_7C3D20=0; returns dword_727528[69*dword_7C3D20] |
//! | 0x004BFC50 | 60 | `sub_4BFC50` | dword_741CB0=-1; dword_741CB4=0; 0x469170(eax=0xE,edx=0,ecx=0); returns a1 (post-inc on dead copy) |
//! | 0x00510A10 | 60 | `sub_510A10` | r=0x503F00(&dword_828FD4,this); dword_828FD0=r; s=r+31; dword_828FD8=s with low byte=s&0xE0; dword_828FD4-=100; returns AX=(s&0xFF)|((s&0xE0)<<8) |
//! | 0x00511580 | 60 | `sub_511580` | calls 0x46CE70,0x4F7340,0x4CD670,0x4F7340,0x542610,0x4F7340,0x5239D0,0x4F7340,0x5398C0,0x511210,0x510A00; returns last EAX |
//! | 0x00515690 | 60 | `sub_515690` | if 0x517470(3)!=0: 0x517360(eax=12,edx=0,ebx=0); 0x4E4E70(eax=0x852758); returns 3 (saved a1 unused) |
//! | 0x00518060 | 60 | `sub_518060` | if dword_853688!=0 call [0x826050]; if dword[obj+0x54]!=0 call it (ecx=obj,edx=0,eax=result); else returns obj |
//! | 0x005183B0 | 60 | `sub_5183B0` | same shape as 0x518060 with guard dword_85368C and enter [0x826054] |
//! | 0x005183F0 | 60 | `sub_5183F0` | same shape as 0x518060 with guard dword_853690 and enter [0x826054] |
//! | 0x0052C1B0 | 60 | `sub_52C1B0` | p=dword_661AC8; dword[p+0x2AC]=4; dword[p+0x2BC]=dword_853B60-dword_853B64+2; returns p |
//! | 0x0052C6C0 | 60 | `sub_52C6C0` | AX==0 -> 2; AX==1 -> 4; else 8 |
//! | 0x00431AE0 | 61 | `sub_431AE0` | next=dword[head+0x28]; 0x431860(head); while next: nn=dword[next+0x28]; 0x431860(next); ret=nn; next=nn |
//! | 0x00472070 | 61 | `sub_472070` | i=0x471EE0(&iter); count=0; while i!=0: count++, i=0x471F20(&iter); dword_68A090=count; returns count |
//! | 0x00482030 | 61 | `sub_482030` | dword_726BFC=a1; dword_726C00=a2; dword_726C9C=0; dword_726C14=6; byte_726C10=1; returns AX=(a2&0xFF)|0x0100 |
//! | 0x004893D0 | 61 | `sub_4893D0` | if (i32)0x487C50(a1)-1 < (i32)a2 return 0; v6=0x488450(a1,a2); return 0x4889F0(a1,v6) |
//! | 0x00489650 | 61 | `sub_489650` | old=dword[a1+8]&0x4000000; byte[a1+0xB]&=~4; if a2==0 |=4; 0x488CB0(a1); returns old |

#![allow(dead_code)]

/// Dump order used by every `R612DW_*` per-dump array.
pub const R612DW_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R612DW_EAS: [u32; 28] = [
    0x00451EE0, 0x004AA110, 0x004D1910, 0x005215E0, 0x0052E340, 0x00552C90, 0x00489850, 0x004C00F0,
    0x00519F60, 0x00557FF0, 0x0042C510, 0x00438550, 0x0043A6F0, 0x00487840, 0x004BFC50, 0x00510A10,
    0x00511580, 0x00515690, 0x00518060, 0x005183B0, 0x005183F0, 0x0052C1B0, 0x0052C6C0, 0x00431AE0,
    0x00472070, 0x00482030, 0x004893D0, 0x00489650,
];

pub const R612DW_SIZES: [u16; 28] = [
    58, 58, 58, 58, 58, 58, 59, 59, 59, 59, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 61,
    61, 61, 61, 61,
];

pub const R612DW_CODE_SHA256: [&str; 28] = [
    "f3f53a7f4192c453d8ac74964d762fd8431dcb69edbfbf7504ab69559277a83a",
    "2037908599bb66b1d3fd87d6569b5cfdde5608e2b44fefbdbc08fa493e096b6d",
    "75f3f4924f317467e2cc9bdf2e3244af0a3614e5f94d20b02933d51874addb3a",
    "54abb3f249736c7e9c0b8f7451c955f5f83985df20d00ddc4a156ab012d9a460",
    "884337841eb3488ee9c3dee3c5e4ba9735634f72d048b71ca011d4491dde8e8a",
    "6fd29b7383ce41b74f1e925205f271e2bd8d4a5279d79d47cdffbd1553ab18a2",
    "759a65d42629d974d7943638cb5d67087b3633db5796b40bdf591cbad4126b0f",
    "ba30777807820faac8f5f0d3f5f2c670feedb894c02ddc69f248c1a5bfe10bcf",
    "55dae56700163cbf1a5c8c87f479e103be899911f7a2cfb0741c65cd2661fc2b",
    "f01721717762aa4f380b8b8783fb64f94143cde494904fa3a53473d1627396b9",
    "683b2740f53a856c8d73f11cb33529cadb9bbde053d61e5def322be0330662fe",
    "7a4b78aa0a61281000f97b0c42a84bb068ac1438f8ac1a99cdfa087a8c2ef968",
    "7f3238516171ff723aa532a98aa1f064fb8fdf136151dc6aae7f05bc705b8c2c",
    "706f207f2f06f02f464787eeb29c3071a3ae24bd5ddbfe3ffd5891586482672f",
    "d408cb9c3fa017980c6a425beb622e01c3add96391ee953340bc877414115ae6",
    "100a3467a8967a63fbb751ebd169aae35d9acab67ee9616bbca5bd2d81c86423",
    "c6254dafe52cac824815b42cd245cd03f6229d407af7414e336b935cb7a1b64f",
    "8eb0704c2b82bc767a2a9d78c3cab5a64dbd5cd75473909b19fc7cf15dce7977",
    "731fcf74b15d33c19e4399adf7b13ec4d962d72ba6e1385f9b6e6a100ede56e4",
    "9c7332d2bb6e06e9b1ee64628571ab0d14b4e467cd2fac6e64b9ddffad5cf29c",
    "176ae58006d64833f32f1f0c89d472da149e5227819f212278d98a2220295a4d",
    "9d7675154327bac1ebd51fe160c92f63a723aac76d4e24152865943da0d206d5",
    "6a7822ca03f574ea3e906cd8bb848c0091d91658d829991a4de9430806e8b53f",
    "191994a5b3c6649b1f121b82356219424deb7f0449cc97a19ad92565a8cafbcf",
    "bbec32e7eb4470017395912135b24565edf77f90cbf9e64261252b1a071d4e75",
    "6bb12dc6f8286e3efc568ad350b71a3af89b5601bd798c5d1053d13cbaf89a57",
    "cbdd64f6ce111ca1c30e153853ba0d44c40f622e0b45456738b0cfe44a2c2bb0",
    "7186e2c5da3e517961ead00398fd52121ece531e77f7a92ecf6c139d63530c74",
];

pub const R612DW_CODE_FNV64: [u64; 28] = [
    0x50B2519049B0F9D6,
    0x9F8C98344B270B74,
    0x3876E2F931E0F368,
    0x626049FA7F149220,
    0x3029ED125A5D79C7,
    0x1586DBEEA8CEA259,
    0xB756F87FA8760B8D,
    0x2C0D5952FBA9E8AA,
    0xE20492B5C5C0F105,
    0x30D481C7EE0F3753,
    0x59FC07F1C487A051,
    0x540BD106EB6BEACD,
    0x0B9231CEB9526B3A,
    0x3484E9D0D559588A,
    0xFFD79080A03839B8,
    0x015E645D1CB3F110,
    0xB3F0FC0251046E5A,
    0xFA48A087A3B57488,
    0x411327C366687924,
    0x50652E2853BE4D14,
    0x12EA1AA4A08F2310,
    0x59595588F2DDFEA3,
    0x3225B152113D504C,
    0x501D4883F4A3AA30,
    0x1B05082EFBCCF631,
    0xD35AC35F42FA8EAF,
    0xB49DC96698BA409C,
    0xD9A78C819E1D53A7,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R612DW_CODE: [&[u8]; 28] = [
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x0C, 0xEC, 0x67, 0x00, 0x85, 0xD2, 0x74,
        0x07, 0x89, 0xD0, 0xE8, 0x49, 0x3E, 0x0F, 0x00, 0xBB, 0xC8, 0x00, 0x00, 0x00, 0xB8, 0x44,
        0xEB, 0x67, 0x00, 0x31, 0xC9, 0x31, 0xD2, 0x89, 0x0D, 0x0C, 0xEC, 0x67, 0x00, 0xE8, 0x00,
        0x4D, 0x0F, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0xE8, 0xB2, 0xFE, 0xFF, 0xFF, 0x89,
        0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x0B, 0x7D,
        0x16, 0x6B, 0x45, 0xFC, 0x28, 0x05, 0xC2, 0x01, 0x00, 0x00, 0x8B, 0x55, 0xFC, 0x66, 0x89,
        0x04, 0x55, 0x6E, 0x92, 0x5B, 0x00, 0xEB, 0xDE, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xD0, 0xBA, 0x7C, 0x00, 0x85, 0xD2, 0x74, 0x27,
        0x83, 0x3D, 0xCC, 0xBA, 0x7C, 0x00, 0x00, 0x74, 0x1E, 0x89, 0xD0, 0xE8, 0x21, 0xE5, 0x01,
        0x00, 0xBA, 0x20, 0x00, 0x04, 0x00, 0xB8, 0xCC, 0xBA, 0x7C, 0x00, 0x31, 0xDB, 0xE8, 0x4C,
        0x63, 0x07, 0x00, 0x89, 0x1D, 0xD0, 0xBA, 0x7C, 0x00, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC,
        0x8B, 0x75, 0xF8, 0xC1, 0xE6, 0x02, 0x81, 0xC6, 0xB0, 0x54, 0x85, 0x00, 0x8B, 0x7D, 0xFC,
        0xB9, 0x04, 0x00, 0x00, 0x00, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8,
        0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8D,
        0x5D, 0xFC, 0x8D, 0x55, 0xF8, 0xE8, 0xA7, 0xE3, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x11, 0x68,
        0x2C, 0xF6, 0x59, 0x00, 0xE8, 0x79, 0x2D, 0xED, 0xFF, 0x83, 0xC4, 0x04, 0x31, 0xC0, 0xEB,
        0x06, 0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x28, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x83, 0x3D, 0x64, 0x44, 0x5C, 0x00, 0x00, 0x75, 0x0C, 0x31, 0xDB, 0x89,
        0x1D, 0x60, 0x44, 0x5C, 0x00, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x15, 0x48, 0x9A, 0x5B, 0x00,
        0xA1, 0x64, 0x44, 0x5C, 0x00, 0x31, 0xC9, 0xFF, 0x52, 0x18, 0x89, 0x0D, 0x64, 0x44, 0x5C,
        0x00, 0x31, 0xDB, 0x89, 0x1D, 0x60, 0x44, 0x5C, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0xE8, 0x76, 0xEC, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83,
        0x7D, 0xFC, 0x00, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF8, 0x8B,
        0x55, 0xFC, 0x89, 0x42, 0x14, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0xC4, 0x1C, 0x74, 0x00, 0xFF, 0x74, 0x2D, 0xE8, 0x0F, 0x03,
        0x00, 0x00, 0xA1, 0xC4, 0x1C, 0x74, 0x00, 0x8B, 0x04, 0xC5, 0xD6, 0x1C, 0x74, 0x00, 0xC1,
        0xF8, 0x10, 0xE8, 0xBB, 0xE8, 0xFA, 0xFF, 0xA1, 0xC4, 0x1C, 0x74, 0x00, 0x8B, 0x04, 0xC5,
        0xD2, 0x1C, 0x74, 0x00, 0xC1, 0xF8, 0x10, 0xE8, 0xA7, 0xE8, 0xFA, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x89, 0x4D, 0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xF0, 0x89, 0x02, 0x8B, 0x45, 0xF8, 0x8B,
        0x55, 0xF0, 0x89, 0x42, 0x04, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF0, 0x89, 0x42, 0x08, 0x8B,
        0x45, 0x08, 0x8B, 0x55, 0xF0, 0x89, 0x42, 0x0C, 0x89, 0xEC, 0x5D, 0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x8B, 0x15, 0x24, 0x3A, 0x5C, 0x00, 0x52, 0xFF, 0x15, 0xF0,
        0xF4, 0x58, 0x00, 0x6A, 0x0E, 0x53, 0x6A, 0x00, 0x6A, 0x42, 0x68, 0xC2, 0xD3, 0x9E, 0x00,
        0x8B, 0x0D, 0xAC, 0xD3, 0x9E, 0x00, 0x51, 0xE8, 0x6A, 0x68, 0x03, 0x00, 0x8B, 0x1D, 0x24,
        0x3A, 0x5C, 0x00, 0x53, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x27, 0x7D, 0x1B, 0x8B, 0x45, 0xFC,
        0xBE, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0x34, 0xC5, 0xF4, 0xF1, 0x5C, 0x00, 0x8B, 0x45, 0xFC,
        0x89, 0x34, 0xC5, 0xF8, 0xF1, 0x5C, 0x00, 0xEB, 0xD9, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xA1, 0x3C, 0x3D, 0x7C, 0x00, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB9, 0x04, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC,
        0x8B, 0x55, 0xFC, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC, 0xA3,
        0x3C, 0x3D, 0x7C, 0x00, 0xE8, 0xCA, 0xFC, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
        0xA3, 0xEC, 0xA9, 0x65, 0x00, 0x8B, 0x45, 0xFC, 0x85, 0xC0, 0x76, 0x09, 0x83, 0xF8, 0x02,
        0x74, 0x10, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF8, 0xE8, 0x04, 0xFF, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF8, 0xE8, 0x28, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0xE8, 0xC6, 0xFF, 0xFF, 0xFF, 0xA1, 0x20, 0x3D, 0x7C, 0x00,
        0x3B, 0x05, 0x24, 0x75, 0x72, 0x00, 0x7C, 0x08, 0x31, 0xC9, 0x89, 0x0D, 0x20, 0x3D, 0x7C,
        0x00, 0x8B, 0x15, 0x20, 0x3D, 0x7C, 0x00, 0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xC1,
        0xE0, 0x02, 0x01, 0xD0, 0x8B, 0x04, 0x85, 0x28, 0x75, 0x72, 0x00, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0xFF, 0xFF, 0xFF,
        0xFF, 0xB8, 0x0E, 0x00, 0x00, 0x00, 0x31, 0xC9, 0x89, 0x15, 0xB0, 0x1C, 0x74, 0x00, 0x31,
        0xD2, 0x89, 0x0D, 0xB4, 0x1C, 0x74, 0x00, 0xE8, 0xF6, 0x94, 0xFA, 0xFF, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xB8, 0xD4, 0x8F, 0x82, 0x00, 0xE8, 0xE2, 0x34, 0xFF, 0xFF, 0xA3,
        0xD0, 0x8F, 0x82, 0x00, 0x83, 0xC0, 0x1F, 0xA3, 0xD8, 0x8F, 0x82, 0x00, 0x8B, 0x15, 0xD4,
        0x8F, 0x82, 0x00, 0x8A, 0x25, 0xD8, 0x8F, 0x82, 0x00, 0x83, 0xEA, 0x64, 0x80, 0xE4, 0xE0,
        0x89, 0x15, 0xD4, 0x8F, 0x82, 0x00, 0x88, 0x25, 0xD8, 0x8F, 0x82, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0xE8, 0xB8, 0xF5, 0xFF, 0xE8, 0xB3, 0x5D, 0xFE, 0xFF, 0xE8, 0xDE,
        0xC0, 0xFB, 0xFF, 0xE8, 0xA9, 0x5D, 0xFE, 0xFF, 0xE8, 0x74, 0x10, 0x03, 0x00, 0xE8, 0x9F,
        0x5D, 0xFE, 0xFF, 0xE8, 0x2A, 0x24, 0x01, 0x00, 0xE8, 0x95, 0x5D, 0xFE, 0xFF, 0xE8, 0x10,
        0x83, 0x02, 0x00, 0xE8, 0x5B, 0xFC, 0xFF, 0xFF, 0xE8, 0x46, 0xF4, 0xFF, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xB8, 0x03, 0x00, 0x00,
        0x00, 0xE8, 0xCB, 0x1D, 0x00, 0x00, 0x85, 0xC0, 0x74, 0x0E, 0xB8, 0x0C, 0x00, 0x00, 0x00,
        0x31, 0xDB, 0x31, 0xD2, 0xE8, 0xA9, 0x1C, 0x00, 0x00, 0xB8, 0x58, 0x27, 0x85, 0x00, 0xE8,
        0xAF, 0xF7, 0xFC, 0xFF, 0xB8, 0x03, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55,
        0xFC, 0x83, 0x3D, 0x88, 0x36, 0x85, 0x00, 0x00, 0x74, 0x1D, 0xFF, 0x15, 0x50, 0x60, 0x82,
        0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45,
        0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55,
        0xFC, 0x83, 0x3D, 0x8C, 0x36, 0x85, 0x00, 0x00, 0x74, 0x1D, 0xFF, 0x15, 0x54, 0x60, 0x82,
        0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45,
        0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55,
        0xFC, 0x83, 0x3D, 0x90, 0x36, 0x85, 0x00, 0x00, 0x74, 0x1D, 0xFF, 0x15, 0x54, 0x60, 0x82,
        0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45,
        0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xA1, 0xC8, 0x1A, 0x66, 0x00, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x8B, 0x15, 0x64, 0x3B, 0x85, 0x00, 0xC7, 0x80, 0xAC, 0x02, 0x00, 0x00,
        0x04, 0x00, 0x00, 0x00, 0xA1, 0x60, 0x3B, 0x85, 0x00, 0x29, 0xD0, 0x89, 0xC2, 0x8B, 0x45,
        0xFC, 0x83, 0xC2, 0x02, 0x89, 0x90, 0xBC, 0x02, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x66, 0x83, 0x7D, 0xF8, 0x00, 0x75,
        0x09, 0xC7, 0x45, 0xFC, 0x02, 0x00, 0x00, 0x00, 0xEB, 0x1C, 0x66, 0x83, 0x7D, 0xF8, 0x01,
        0x75, 0x0E, 0xC7, 0x45, 0xFC, 0x04, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D,
        0xC3, 0xC7, 0x45, 0xFC, 0x08, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x28,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0x66, 0xFD, 0xFF, 0xFF, 0x83, 0x7D, 0xF8, 0x00,
        0x74, 0x19, 0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x28, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0xE8,
        0x4F, 0xFD, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x89, 0x45, 0xF8, 0xEB, 0xE1, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0x8D, 0x45, 0xF4,
        0xE8, 0x5C, 0xFE, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x10, 0x8B,
        0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8D, 0x45, 0xF4, 0xE8, 0x85, 0xFE, 0xFF, 0xFF, 0xEB, 0xE7,
        0x8B, 0x45, 0xF8, 0xA3, 0x90, 0xA0, 0x68, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45,
        0xF8, 0xA3, 0xFC, 0x6B, 0x72, 0x00, 0x8B, 0x45, 0xFC, 0xB9, 0x06, 0x00, 0x00, 0x00, 0xA3,
        0x00, 0x6C, 0x72, 0x00, 0x31, 0xD2, 0xB4, 0x01, 0x89, 0x15, 0x9C, 0x6C, 0x72, 0x00, 0x89,
        0x0D, 0x14, 0x6C, 0x72, 0x00, 0x88, 0x25, 0x10, 0x6C, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0x59,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
        0xE8, 0x6C, 0xE8, 0xFF, 0xFF, 0x48, 0x3B, 0x45, 0xF8, 0x7D, 0x06, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0xC3, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0x55, 0xF0, 0xFF, 0xFF, 0x89, 0x45,
        0xFC, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF4, 0xE8, 0xE7, 0xF5, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
        0x8B, 0x40, 0x08, 0x25, 0x00, 0x00, 0x00, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x80,
        0x60, 0x0B, 0xFB, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x07, 0x8B, 0x45, 0xF4, 0x80, 0x48, 0x0B,
        0x04, 0x8B, 0x45, 0xF4, 0xE8, 0x2A, 0xF6, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R612DW_CALLS: [&[(u8, u32)]; 28] = [
    &[(18, 0x545D40), (43, 0x546C10)],
    &[(9, 0x4A9FD0)],
    &[(26, 0x4EFE50), (43, 0x547C8C)],
    &[],
    &[(20, 0x52C700), (34, 0x4010E0)],
    &[],
    &[(21, 0x4884E0)],
    &[(12, 0x4C0410), (32, 0x46E9D0), (52, 0x46E9D0)],
    &[],
    &[(37, 0x58E884)],
    &[],
    &[(49, 0x438250)],
    &[(39, 0x43A620), (51, 0x43A650)],
    &[(5, 0x487810)],
    &[(37, 0x469170)],
    &[(9, 0x503F00)],
    &[
        (3, 0x46CE70),
        (8, 0x4F7340),
        (13, 0x4CD670),
        (18, 0x4F7340),
        (23, 0x542610),
        (28, 0x4F7340),
        (33, 0x5239D0),
        (38, 0x4F7340),
        (43, 0x5398C0),
        (48, 0x511210),
        (53, 0x510A00),
    ],
    &[(16, 0x517470), (34, 0x517360), (44, 0x4E4E70)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(21, 0x431860), (44, 0x431860)],
    &[(15, 0x471EE0), (38, 0x471F20)],
    &[],
    &[(15, 0x487C50), (38, 0x488450), (52, 0x4889F0)],
    &[(49, 0x488CB0)],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R612DW_DUMPS order).
// ---------------------------------------------------------------------------

pub const R612DW_67EC0C: [u32; 7] = [
    0x1C18C0, 0x1E1668, 0x1E1668, 0x1F1650, 0x1E1650, 0x1F1580, 0x1E1590,
];
pub const R612DW_7CBAD0: [u32; 7] = [
    0x5DB1408, 0x3421408, 0x34D1408, 0x3441408, 0x3421408, 0x0, 0x33A1408,
];
pub const R612DW_7CBACC: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1];
pub const R612DW_5C4464: [u32; 7] = [
    0x92DF9D0, 0x694F9D0, 0x69FF9D0, 0x696F9D0, 0x694F9D0, 0x694F9D0, 0x68CF9D0,
];
pub const R612DW_5C4460: [u32; 7] = [0x190, 0x190, 0x190, 0x190, 0x190, 0x190, 0x190];
pub const R612DW_5B9A48: [u32; 7] = [
    0x5C59F4, 0x5C59F4, 0x5C59F4, 0x5C59F4, 0x5C59F4, 0x5C59F4, 0x5C59F4,
];
pub const R612DW_741CC4: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];
pub const R612DW_5C3A24: [u32; 7] = [
    0xB40FE0, 0x1F0FE0, 0x1F0FE0, 0x28F0FE0, 0x1F0FE0, 0xA80FE0, 0x1F0FE0,
];
pub const R612DW_9ED3AC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_58F4F0: [u32; 7] = [
    0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x77B800C0, 0x77B800C0,
];
pub const R612DW_58F5D0: [u32; 7] = [
    0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x77B7E8C0, 0x77B7E8C0,
];
pub const R612DW_7C3D3C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_65A9EC: [u32; 7] = [
    0x828FE8, 0x828FE8, 0x828FE8, 0x828FE8, 0x828FE8, 0x0, 0x828FE8,
];
pub const R612DW_7C3D20: [u32; 7] = [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11];
pub const R612DW_727524: [u32; 7] = [0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14];
pub const R612DW_741CB0: [u32; 7] = [0x31, 0x31, 0x31, 0x31, 0x31, 0x0, 0x32];
pub const R612DW_741CB4: [u32; 7] = [
    0xFF9696C8, 0xFF9696C8, 0xFF9696C8, 0xFF9696C8, 0xFF9696C8, 0x0, 0xFF9696C8,
];
pub const R612DW_828FD0: [u32; 7] = [
    0x53A1A10, 0x2A11A10, 0x2AC1A10, 0x2A31A10, 0x2A11A10, 0x2A11A10, 0x2991A10,
];
pub const R612DW_828FD4: [u32; 7] = [
    0x7FFF9C, 0x7FFF9C, 0x7FFF9C, 0x7FFF9C, 0x7FFF9C, 0x7FFF9C, 0x7FFF9C,
];
pub const R612DW_828FD8: [u32; 7] = [
    0x53DDCA0, 0x2A4FD40, 0x2ACCE80, 0x2A6D940, 0x2A4DEE0, 0x2A11A20, 0x29B3620,
];
pub const R612DW_853688: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_85368C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_853690: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_826050: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_826054: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_661AC8: [u32; 7] = [
    0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x0, 0x661D98,
];
pub const R612DW_853B60: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_853B64: [u32; 7] = [0x200, 0x200, 0x200, 0x200, 0x200, 0x0, 0x200];
pub const R612DW_68A090: [u32; 7] = [0x17, 0x17, 0x17, 0x17, 0x17, 0x17, 0x17];
pub const R612DW_726BFC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_726C00: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_726C9C: [u32; 7] = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
pub const R612DW_726C14: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_8554B0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x7000000, 0x0, 0x0];

/// [[dword_5B9A48]+0x18] (vtable entry 6) in each dump.
pub const R612DW_VT6: [u32; 7] = [
    0x55B750, 0x55B750, 0x55B750, 0x55B750, 0x55B750, 0x55B750, 0x55B750,
];
/// dword_727528[69*dword_7C3D20] observed in each dump.
pub const R612DW_727528_AT_IDX: [u32; 7] = [0x12, 0x12, 0x12, 0x12, 0x12, 0x12, 0x12];
/// First dword of the object at 0x852758.
pub const R612DW_852758_HEAD0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DW_726C10: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];

/// `word_5B926E[0..11]` in six dumps (after the wear updater clamps to 90).
pub const R612DW_5B926E_PAIRFINAL: [u16; 11] = [90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90];
/// `word_5B926E[0..11]` in the dialog dump (335 + 40*i).
pub const R612DW_5B926E_DIALOG: [u16; 11] = [335, 375, 415, 455, 495, 535, 575, 615, 655, 695, 735];

/// First `[0x5CF1F4+8*i, 0x5CF1F8+8*i]` pair in each dump.
pub const R612DW_CF1F4_HEAD: [[u32; 2]; 7] = [
    [0xFFFFFFFF, 0xFFFFFFFF],
    [0xFFFFFFFF, 0xFFFFFFFF],
    [0xFFFFFFFF, 0xFFFFFFFF],
    [0xFFFFFFFF, 0xFFFFFFFF],
    [0xFFFFFFFF, 0xFFFFFFFF],
    [0x00000000, 0x00000000],
    [0xFFFFFFFF, 0xFFFFFFFF],
];
pub const R612DW_CF1F4_LAST: [u32; 2] = [0xFFFFFFFF, 0xFFFFFFFF];

/// SHA-256 of the 66-byte buffer at 0x9ED3C2 (all zero bytes, identical 7/7).
pub const R612DW_BUF_9ED3C2_SHA256: &str =
    "efbb03b7a7f6fd3c29391d4d0281e1830a85caadd831c3f04716faca4107a42e";
/// NUL-terminated message at 0x59F62C, identical in all 7 dumps.
pub const R612DW_STREAM_ERR: &str = "STREAM_state - invalid stream handle\n";

/// Decode the `call rel32` target stored at `off` in a dumped body.
pub fn r612dw_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies (EA order)
// ===========================================================================

/// `sub_451EE0` @ 0x00451EE0: if `dword_67EC0C != 0` call nfree_ (0x545D40);
/// then `dword_67EC0C = 0`, memset_(0x67EB44, 0, 0xC8) (0x546C10), return 1.
pub fn r612dw_451ee0(
    g_67ec0c: &mut u32,
    free: impl FnOnce(u32),
    clear: impl FnOnce(u32, u32),
) -> u32 {
    if *g_67ec0c != 0 {
        free(*g_67ec0c);
    }
    *g_67ec0c = 0;
    clear(0x0067_EB44, 0xC8);
    1
}

/// `sub_4AA110` @ 0x004AA110: calls sub_4A9FD0 (which leaves EDX untouched, and
/// the caller zeroed EDX, so the loop starts at 0), then for i in 0..11 writes
/// `word_5B926E[i] = (u16)(40 * i + 450)`.
pub fn r612dw_4aa110(before: impl FnOnce(), table: &mut [u16; 11]) {
    before();
    for (i, slot) in table.iter_mut().enumerate() {
        *slot = (40 * i + 450) as u16;
    }
}

/// `sub_4D1910` @ 0x004D1910: if `dword_7CBAD0 != 0 && dword_7CBACC != 0`
/// release `dword_7CBAD0` via 0x4EFE50, call 0x547C8C(0x7CBACC, 0x40020),
/// store `dword_7CBAD0 = 0`, and return that call's EAX.  Otherwise EAX of the
/// caller is untouched (`None`).
pub fn r612dw_4d1910(
    g_7cbad0: &mut u32,
    g_7cbacc: u32,
    release: impl FnOnce(u32),
    reset: impl FnOnce(u32, u32) -> u32,
) -> Option<u32> {
    if *g_7cbad0 != 0 && g_7cbacc != 0 {
        release(*g_7cbad0);
        let ret = reset(0x007C_BACC, 0x0004_0020);
        *g_7cbad0 = 0;
        Some(ret)
    } else {
        None
    }
}

/// `sub_5215E0` @ 0x005215E0: `*a2 = dword_8554B0[a1]` (movsd copy of 4 bytes);
/// returns 4.  The scaled index wraps at 32 bits.
pub fn r612dw_5215e0(index: u32, read: impl FnOnce(u32) -> u32) -> (u32, u32) {
    let addr = 0x0085_54B0u32.wrapping_add(index.wrapping_mul(4));
    (4, read(addr))
}

/// `sub_52E340` @ 0x0052E340: lookup via 0x52C700(a1, &v2, &v3).  On success
/// return `*(u32 *)(v2 + 0x28)`; on failure call 0x4010E0(0x59F62C) and return 0.
pub fn r612dw_52e340(
    a1: u32,
    lookup: impl FnOnce(u32) -> Option<u32>,
    load: impl FnOnce(u32) -> u32,
    report: impl FnOnce(u32),
) -> u32 {
    match lookup(a1) {
        Some(v2) => load(v2.wrapping_add(0x28)),
        None => {
            report(0x0059_F62C);
            0
        }
    }
}

/// `sub_552C90` @ 0x00552C90: `dword_5B9A48` is a vtable pointer, entry +0x18
/// is called with EAX = dword_5C4464 and ECX = 0; after the call ECX is stored
/// into dword_5C4464.  Then dword_5C4460 = 0.  Returns the call's EAX
/// (`None` when dword_5C4464 == 0, where EAX is caller-owned).
pub fn r612dw_552c90(
    g_5c4464: &mut u32,
    g_5c4460: &mut u32,
    call_vt6: impl FnOnce(u32) -> (u32, u32),
) -> Option<u32> {
    let out = if *g_5c4464 != 0 {
        let (eax, ecx) = call_vt6(*g_5c4464);
        *g_5c4464 = ecx;
        Some(eax)
    } else {
        None
    };
    *g_5c4460 = 0;
    out
}

/// `sub_489850` @ 0x00489850: `v4 = sub_4884E0(a1, a2)`; if non-null set
/// `dword[v4 + 0x14] = a3` and return 1, else return 0.
pub fn r612dw_489850(
    a1: u32,
    a2: u32,
    a3: u32,
    lookup: impl FnOnce(u32, u32) -> Option<u32>,
    write: impl FnOnce(u32, u32),
) -> u32 {
    match lookup(a1, a2) {
        Some(v4) => {
            write(v4.wrapping_add(0x14), a3);
            1
        }
        None => 0,
    }
}

/// `sub_4C00F0` @ 0x004C00F0: if dword_741CC4 == -1 no call is made and EAX is
/// caller-owned.  Otherwise call 0x4C0410, then emit
/// `(i32) *(dword_741CD6 + 8*idx) >> 16` via 0x46E9D0 and then
/// `(i32) *(dword_741CD2 + 8*idx) >> 16`; returns the second call's EAX.
pub fn r612dw_4c00f0(
    g_741cc4: u32,
    prepare: impl FnOnce(),
    mut read_i32: impl FnMut(u32) -> i32,
    mut emit: impl FnMut(i32) -> u32,
) -> Option<u32> {
    if g_741cc4 == u32::MAX {
        return None;
    }
    prepare();
    let first = read_i32(g_741cc4.wrapping_mul(8).wrapping_add(0x0074_1CD6)) >> 16;
    let _ = emit(first);
    let second = read_i32(g_741cc4.wrapping_mul(8).wrapping_add(0x0074_1CD2)) >> 16;
    Some(emit(second))
}

/// `sub_519F60` @ 0x00519F60: stores `[a2, ebx, ecx, [esp+8]]` into a1[0..4]
/// (i.e. out[0]=a2, out[1]=a4, out[2]=a3, out[3]=a5) and returns a5.
pub fn r612dw_519f60(out: &mut [u32; 4], a2: u32, a3: u32, a4: u32, a5: u32) -> u32 {
    out[0] = a2;
    out[1] = a4;
    out[2] = a3;
    out[3] = a5;
    a5
}

/// `sub_557FF0` @ 0x00557FF0: EnterCriticalSection(cs); sendto(socket, 0x9ED3C2,
/// 66, 0, addr, 14); LeaveCriticalSection(cs).  The imported functions live at
/// IAT slots 0x58F4F0 / 0x58F5D0; 0x58E884 is a jmp to sendto's IAT slot.
pub fn r612dw_557ff0(
    cs: u32,
    socket: u32,
    addr: u32,
    enter: impl FnOnce(u32),
    send: impl FnOnce(u32, u32, u32, u32, u32, u32),
    leave: impl FnOnce(u32),
) {
    enter(cs);
    send(socket, 0x009E_D3C2, 0x42, 0, addr, 0xE);
    leave(cs);
}

/// `sub_42C510` @ 0x0042C510: for i in 0..39 writes -1 to the two dwords at
/// `0x5CF1F4 + 8*i` and `0x5CF1F8 + 8*i`; the loop leaves EAX = 38.
pub fn r612dw_42c510(entries: &mut [[u32; 2]; 39]) -> u32 {
    for entry in entries.iter_mut() {
        *entry = [u32::MAX, u32::MAX];
    }
    38
}

/// `sub_438550` @ 0x00438550: `dword_7C3D3C = (i32)(dword_7C3D3C + 1) % 4` (idiv
/// remainder), then tail-calls 0x438250 and returns its EAX.
pub fn r612dw_438550(counter: &mut u32, after: impl FnOnce() -> u32) -> u32 {
    let incremented = (*counter as i32).wrapping_add(1);
    *counter = (incremented % 4) as u32;
    after()
}

/// `sub_43A6F0` @ 0x0043A6F0: `dword_65A9EC = a1`; a2 == 0 calls
/// 0x43A620(a1, a3); a2 == 2 calls 0x43A650(a1); otherwise returns a2.
pub fn r612dw_43a6f0(
    a1: u32,
    a2: u32,
    a3: u32,
    g_65a9ec: &mut u32,
    call_620: impl FnOnce(u32, u32) -> u32,
    call_650: impl FnOnce(u32) -> u32,
) -> u32 {
    *g_65a9ec = a1;
    if a2 == 0 {
        call_620(a1, a3)
    } else if a2 == 2 {
        call_650(a1)
    } else {
        a2
    }
}

/// `sub_487840` @ 0x00487840: calls 0x487810, then if
/// `(i32)dword_7C3D20 >= (i32)dword_727524` sets dword_7C3D20 = 0, and returns
/// dword_727528[69 * dword_7C3D20].
pub fn r612dw_487840(
    index: &mut u32,
    limit: u32,
    before: impl FnOnce(),
    read_slot: impl FnOnce(usize) -> u32,
) -> u32 {
    before();
    if (*index as i32) >= (limit as i32) {
        *index = 0;
    }
    read_slot((*index as usize) * 69)
}

/// `sub_4BFC50` @ 0x004BFC50: dword_741CB0 = -1; dword_741CB4 = 0; calls
/// 0x469170(eax=0xE, edx=0, ecx=0); returns a1 (the post-call increment is on
/// a dead stack copy).
pub fn r612dw_4bfc50(
    a1: u32,
    g_741cb0: &mut u32,
    g_741cb4: &mut u32,
    initialize: impl FnOnce(u32, u32, u32),
) -> u32 {
    *g_741cb0 = u32::MAX;
    *g_741cb4 = 0;
    initialize(0xE, 0, 0);
    a1
}

/// `sub_510A10` @ 0x00510A10: `r = sub_503F00(&dword_828FD4, this)`;
/// `dword_828FD0 = r`; `s = r + 31`; `dword_828FD8 = s` with its low byte
/// replaced by `s & 0xE0`; `dword_828FD4 -= 100`; returns AX =
/// `(s & 0xFF) | ((s & 0xE0) << 8)`.
pub fn r612dw_510a10(
    probe: impl FnOnce(u32) -> u32,
    g_828fd0: &mut u32,
    g_828fd4: &mut u32,
    g_828fd8: &mut u32,
) -> u16 {
    let r = probe(0x0082_8FD4);
    *g_828fd0 = r;
    let s = r.wrapping_add(0x1F);
    let low = s & 0xFF;
    let hi = s & 0xE0;
    *g_828fd8 = (s & 0xFFFF_FF00) | hi;
    *g_828fd4 = g_828fd4.wrapping_sub(0x64);
    ((hi << 8) | low) as u16
}

/// `sub_511580` @ 0x00511580: eleven unconditional calls in a fixed order;
/// returns the last call's EAX.
pub const R612DW_511580_SEQ: [u32; 11] = [
    0x0046_CE70,
    0x004F_7340,
    0x004C_D670,
    0x004F_7340,
    0x0054_2610,
    0x004F_7340,
    0x0052_39D0,
    0x004F_7340,
    0x0053_98C0,
    0x0051_1210,
    0x0051_0A00,
];

pub fn r612dw_511580(mut call: impl FnMut(u32) -> u32) -> u32 {
    let mut ret = 0;
    for &target in R612DW_511580_SEQ.iter() {
        ret = call(target);
    }
    ret
}

/// `sub_515690` @ 0x00515690: `if sub_517470(3) != 0 { sub_517360(12, 0, 0); }`
/// then `sub_4E4E70(0x852758)`; returns 3.  The saved EAX (=a1) is never read.
pub fn r612dw_515690(
    probe: impl FnOnce(u32) -> u32,
    schedule: impl FnOnce(u32, u32, u32),
    finish: impl FnOnce(u32) -> u32,
) -> u32 {
    if probe(3) != 0 {
        schedule(0xC, 0, 0);
    }
    finish(0x0085_2758);
    3
}

fn r612dw_5180xx(
    obj: u32,
    guard: u32,
    enter: impl FnOnce() -> u32,
    field54: impl FnOnce(u32) -> u32,
    call: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    if guard != 0 {
        let v = enter();
        if field54(obj) != 0 {
            return call(obj, 0, v);
        }
    }
    obj
}

/// `sub_518060` @ 0x00518060: if dword_853688 != 0 call [0x826050]; if
/// `dword[obj+0x54] != 0` call it with (ecx=obj, edx=0, eax=result); else
/// return obj.
pub fn r612dw_518060(
    obj: u32,
    guard: u32,
    enter: impl FnOnce() -> u32,
    field54: impl FnOnce(u32) -> u32,
    call: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    r612dw_5180xx(obj, guard, enter, field54, call)
}

/// `sub_5183B0` @ 0x005183B0: same shape, guard dword_85368C, enter [0x826054].
pub fn r612dw_5183b0(
    obj: u32,
    guard: u32,
    enter: impl FnOnce() -> u32,
    field54: impl FnOnce(u32) -> u32,
    call: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    r612dw_5180xx(obj, guard, enter, field54, call)
}

/// `sub_5183F0` @ 0x005183F0: same shape, guard dword_853690, enter [0x826054].
pub fn r612dw_5183f0(
    obj: u32,
    guard: u32,
    enter: impl FnOnce() -> u32,
    field54: impl FnOnce(u32) -> u32,
    call: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    r612dw_5180xx(obj, guard, enter, field54, call)
}

/// `sub_52C1B0` @ 0x0052C1B0: p = dword_661AC8; `dword[p+0x2AC] = 4`;
/// `dword[p+0x2BC] = dword_853B60 - dword_853B64 + 2`; returns p.
pub fn r612dw_52c1b0(p: u32, g_853b60: u32, g_853b64: u32, mut write: impl FnMut(u32, u32)) -> u32 {
    write(p.wrapping_add(0x2AC), 4);
    write(
        p.wrapping_add(0x2BC),
        g_853b60.wrapping_sub(g_853b64).wrapping_add(2),
    );
    p
}

/// `sub_52C6C0` @ 0x0052C6C0: compares only AX: 0 -> 2, 1 -> 4, else 8.
pub fn r612dw_52c6c0(a1: u16) -> u32 {
    match a1 {
        0 => 2,
        1 => 4,
        _ => 8,
    }
}

/// `sub_431AE0` @ 0x00431AE0: next = dword[a1+0x28]; call 0x431860(a1); while
/// next != 0: nn = dword[next+0x28]; call 0x431860(next); result = nn;
/// next = nn.  Returns the last 0x431860 EAX (or the first call's EAX when the
/// chain has one node).
pub fn r612dw_431ae0(
    head: u32,
    next_of: impl Fn(u32) -> u32,
    mut visit: impl FnMut(u32) -> u32,
) -> u32 {
    let mut next = next_of(head);
    let mut ret = visit(head);
    while next != 0 {
        let nn = next_of(next);
        visit(next);
        ret = nn;
        next = nn;
    }
    ret
}

/// `sub_472070` @ 0x00472070: count = 0; i = sub_471EE0(&iter); while i != 0 {
/// count++; i = sub_471F20(&iter); } dword_68A090 = count; return count.
pub fn r612dw_472070(
    mut first: impl FnMut() -> u32,
    mut next: impl FnMut() -> u32,
    g_68a090: &mut u32,
) -> u32 {
    let mut i = first();
    let mut count = 0u32;
    while i != 0 {
        count += 1;
        i = next();
    }
    *g_68a090 = count;
    count
}

/// State written by `sub_482030` @ 0x00482030.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct R612DW_482030State {
    pub g_726bfc: u32,
    pub g_726c00: u32,
    pub g_726c9c: u32,
    pub g_726c14: u32,
    pub g_726c10: u8,
}

/// `sub_482030` @ 0x00482030: dword_726BFC = a1; dword_726C00 = a2;
/// dword_726C9C = 0; dword_726C14 = 6; byte_726C10 = 1; returns AX =
/// `(a2 & 0xFF) | 0x0100`.
pub fn r612dw_482030(a1: u32, a2: u32, state: &mut R612DW_482030State) -> u16 {
    state.g_726bfc = a1;
    state.g_726c00 = a2;
    state.g_726c9c = 0;
    state.g_726c14 = 6;
    state.g_726c10 = 1;
    ((a2 & 0xFF) as u16) | 0x0100
}

/// `sub_4893D0` @ 0x004893D0: if `(i32)sub_487C50(a1) - 1 < (i32)a2` return 0;
/// otherwise `v6 = sub_488450(a1, a2)` and return `sub_4889F0(a1, v6)`.
pub fn r612dw_4893d0(
    a1: u32,
    a2: u32,
    count: impl FnOnce(u32) -> i32,
    get: impl FnOnce(u32, u32) -> u32,
    finish: impl FnOnce(u32, u32) -> u32,
) -> u32 {
    if count(a1).wrapping_sub(1) < a2 as i32 {
        return 0;
    }
    let v6 = get(a1, a2);
    finish(a1, v6)
}

/// `sub_489650` @ 0x00489650: old = dword[a1+8] & 0x0400_0000; clear bit 2 of
/// byte[a1+0xB]; if a2 == 0 set it; call 0x488CB0(a1); return old.
pub fn r612dw_489650(flags_8: &mut u32, byte_11: &mut u8, a2: u32, notify: impl FnOnce()) -> u32 {
    let old = *flags_8 & 0x0400_0000;
    *byte_11 &= !4u8;
    if a2 == 0 {
        *byte_11 |= 4u8;
    }
    notify();
    old
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r612dw_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R612DW_EAS.len(), 28);
        assert_eq!(R612DW_SIZES.len(), 28);
        assert_eq!(R612DW_CODE.len(), 28);
        assert_eq!(R612DW_CALLS.len(), 28);
        assert_eq!(R612DW_EAS[0], 0x0045_1EE0);
        assert_eq!(R612DW_SIZES[0], 58);
        assert_eq!(R612DW_EAS[27], 0x0048_9650);
        assert_eq!(R612DW_SIZES[27], 61);
        let mut total = 0usize;
        for i in 0..28 {
            assert_eq!(
                R612DW_CODE[i].len(),
                R612DW_SIZES[i] as usize,
                "EA {:#x}",
                R612DW_EAS[i]
            );
            for &(off, target) in R612DW_CALLS[i] {
                assert_eq!(
                    r612dw_call_target(R612DW_CODE[i], R612DW_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R612DW_EAS[i],
                    off
                );
                total += 1;
            }
        }
        assert_eq!(total, 40);
        assert_eq!(
            R612DW_CODE_SHA256[0],
            "f3f53a7f4192c453d8ac74964d762fd8431dcb69edbfbf7504ab69559277a83a"
        );
    }

    #[test]
    fn r612dw_451ee0_frees_ptr_then_clears_200_bytes_at_67eb44() {
        assert_eq!(R612DW_CALLS[0], &[(18, 0x0054_5D40), (43, 0x0054_6C10)]);
        assert!(R612DW_67EC0C.iter().all(|&v| v != 0));
        for &v in &R612DW_67EC0C {
            let mut g = v;
            let mut freed = None;
            let mut cleared = None;
            let ret = r612dw_451ee0(
                &mut g,
                |p| freed = Some(p),
                |dst, len| cleared = Some((dst, len)),
            );
            assert_eq!(ret, 1);
            assert_eq!(g, 0);
            assert_eq!(freed, Some(v));
            assert_eq!(cleared, Some((0x0067_EB44, 0xC8)));
        }
        let mut g = 0u32;
        let mut free_hit = false;
        let mut cleared = None;
        let ret = r612dw_451ee0(
            &mut g,
            |_| free_hit = true,
            |dst, len| cleared = Some((dst, len)),
        );
        assert_eq!(ret, 1);
        assert!(!free_hit);
        assert_eq!(cleared, Some((0x0067_EB44, 0xC8)));
    }

    #[test]
    fn r612dw_4aa110_sets_11_words_to_40i_plus_450() {
        assert_eq!(R612DW_CALLS[1], &[(9, 0x004A_9FD0)]);
        assert_eq!(R612DW_5B926E_PAIRFINAL, [90u16; 11]);
        assert_eq!(
            R612DW_5B926E_DIALOG,
            [335, 375, 415, 455, 495, 535, 575, 615, 655, 695, 735]
        );
        let mut table = [0xFFFFu16; 11];
        let mut before_hits = 0u32;
        r612dw_4aa110(|| before_hits += 1, &mut table);
        assert_eq!(before_hits, 1);
        assert_eq!(
            table,
            [450, 490, 530, 570, 610, 650, 690, 730, 770, 810, 850]
        );
    }

    #[test]
    fn r612dw_4d1910_guard_releases_and_resets_7cbacc() {
        assert_eq!(R612DW_CALLS[2], &[(26, 0x004E_FE50), (43, 0x0054_7C8C)]);
        let mut hits = 0;
        for i in 0..7 {
            let mut g = R612DW_7CBAD0[i];
            let acc = R612DW_7CBACC[i];
            let mut released = None;
            let mut reset_args = None;
            let ret = r612dw_4d1910(
                &mut g,
                acc,
                |p| released = Some(p),
                |a, b| {
                    reset_args = Some((a, b));
                    0x55AA
                },
            );
            if R612DW_7CBAD0[i] != 0 && acc != 0 {
                hits += 1;
                assert_eq!(ret, Some(0x55AA));
                assert_eq!(g, 0);
                assert_eq!(released, Some(R612DW_7CBAD0[i]));
                assert_eq!(reset_args, Some((0x007C_BACC, 0x0004_0020)));
            } else {
                assert_eq!(ret, None);
                assert_eq!(g, R612DW_7CBAD0[i]);
                assert_eq!(released, None);
                assert_eq!(reset_args, None);
            }
        }
        assert_eq!(hits, 6);
        let mut g = 5u32;
        let ret = r612dw_4d1910(
            &mut g,
            0,
            |_| panic!("release must not run"),
            |_, _| panic!("reset must not run"),
        );
        assert_eq!((ret, g), (None, 5));
    }

    #[test]
    fn r612dw_5215e0_copies_8554b0_word_and_returns_4() {
        assert_eq!(R612DW_CALLS[3], &[]);
        assert_eq!(R612DW_8554B0, [0, 0, 0, 0, 0x0700_0000, 0, 0]);
        for (i, &v) in R612DW_8554B0.iter().enumerate() {
            let mut addr = None;
            let (ret, copied) = r612dw_5215e0(i as u32, |a| {
                addr = Some(a);
                v
            });
            assert_eq!(addr, Some(0x0085_54B0 + 4 * i as u32));
            assert_eq!((ret, copied), (4, v));
        }
        let (ret, copied) = r612dw_5215e0(0x4000_0000, |a| {
            assert_eq!(a, 0x0085_54B0);
            0x1234_5678
        });
        assert_eq!((ret, copied), (4, 0x1234_5678));
    }

    #[test]
    fn r612dw_52e340_reads_field40_or_reports_stream_state() {
        assert_eq!(R612DW_CALLS[4], &[(20, 0x0052_C700), (34, 0x0040_10E0)]);
        assert_eq!(R612DW_STREAM_ERR, "STREAM_state - invalid stream handle\n");
        let ret = r612dw_52e340(
            0x1234,
            |arg| {
                assert_eq!(arg, 0x1234);
                Some(0x2000)
            },
            |addr| {
                assert_eq!(addr, 0x2000 + 0x28);
                0xDEAD_BEEF
            },
            |_| panic!("report must not run on success"),
        );
        assert_eq!(ret, 0xDEAD_BEEF);
        let mut reported = None;
        let ret = r612dw_52e340(
            9,
            |_| None,
            |_| panic!("load must not run"),
            |p| reported = Some(p),
        );
        assert_eq!(ret, 0);
        assert_eq!(reported, Some(0x0059_F62C));
    }

    #[test]
    fn r612dw_552c90_calls_vt6_and_zeroes_5c4460() {
        assert_eq!(R612DW_CALLS[5], &[]);
        assert!(R612DW_5C4464.iter().all(|&v| v != 0));
        assert_eq!(R612DW_5C4460, [0x190; 7]);
        assert_eq!(R612DW_5B9A48, [0x5C59F4; 7]);
        assert_eq!(R612DW_VT6, [0x55B750; 7]);
        for &obj in &R612DW_5C4464 {
            let mut g = obj;
            let mut g4460 = 0x190;
            let mut seen = None;
            let ret = r612dw_552c90(&mut g, &mut g4460, |p| {
                seen = Some(p);
                (0x99, 0x1234)
            });
            assert_eq!(seen, Some(obj));
            assert_eq!(ret, Some(0x99));
            assert_eq!((g, g4460), (0x1234, 0));
        }
        let mut g = 0;
        let mut g4460 = 3;
        let ret = r612dw_552c90(&mut g, &mut g4460, |_| panic!("must not call"));
        assert_eq!((ret, g, g4460), (None, 0, 0));
    }

    #[test]
    fn r612dw_489850_sets_word5_of_lookup_result() {
        assert_eq!(R612DW_CALLS[6], &[(21, 0x0048_84E0)]);
        let ret = r612dw_489850(
            0x11,
            0x22,
            0x3333,
            |a1, a2| {
                assert_eq!((a1, a2), (0x11, 0x22));
                Some(0x1000)
            },
            |addr, value| assert_eq!((addr, value), (0x1014, 0x3333)),
        );
        assert_eq!(ret, 1);
        let ret = r612dw_489850(1, 2, 3, |_, _| None, |_, _| panic!("must not write"));
        assert_eq!(ret, 0);
    }

    #[test]
    fn r612dw_4c00f0_reads_two_shifted_table_words() {
        assert_eq!(
            R612DW_CALLS[7],
            &[(12, 0x004C_0410), (32, 0x0046_E9D0), (52, 0x0046_E9D0)]
        );
        assert_eq!(R612DW_741CC4, [u32::MAX; 7]);
        for &idx in &R612DW_741CC4 {
            let ret = r612dw_4c00f0(
                idx,
                || panic!("prepare must not run"),
                |_| panic!("read must not run"),
                |_| panic!("emit must not run"),
            );
            assert_eq!(ret, None);
        }
        let idx = 3u32;
        let mut prepared = 0;
        let mut reads = Vec::new();
        let mut emitted = Vec::new();
        let ret = r612dw_4c00f0(
            idx,
            || prepared += 1,
            |addr| {
                reads.push(addr);
                if addr == 0x0074_1CD6 + 8 * idx {
                    0x1234_5678
                } else {
                    0x8000_0000u32 as i32
                }
            },
            |v| {
                emitted.push(v);
                0x77
            },
        );
        assert_eq!(prepared, 1);
        assert_eq!(reads, vec![0x0074_1CD6 + 8 * idx, 0x0074_1CD2 + 8 * idx]);
        assert_eq!(emitted, vec![0x1234, -0x8000]);
        assert_eq!(ret, Some(0x77));
    }

    #[test]
    fn r612dw_519f60_stores_a2_ebx_ecx_a5_and_returns_a5() {
        assert_eq!(R612DW_CALLS[8], &[]);
        let mut out = [0u32; 4];
        let ret = r612dw_519f60(&mut out, 0xA2, 0xC3, 0xB4, 0xA5);
        assert_eq!(out, [0xA2, 0xB4, 0xC3, 0xA5]);
        assert_eq!(ret, 0xA5);
    }

    #[test]
    fn r612dw_557ff0_critical_section_sendto_66_and_leave() {
        assert_eq!(R612DW_CALLS[9], &[(37, 0x0058_E884)]);
        assert!(R612DW_5C3A24.iter().all(|&v| v != 0));
        assert_eq!(R612DW_9ED3AC, [0; 7]);
        assert_eq!(
            R612DW_58F4F0,
            [
                0x778E_00C0,
                0x778E_00C0,
                0x778E_00C0,
                0x778E_00C0,
                0x778E_00C0,
                0x77B8_00C0,
                0x77B8_00C0
            ]
        );
        assert_eq!(
            R612DW_58F5D0,
            [
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x77B7_E8C0,
                0x77B7_E8C0
            ]
        );
        assert_eq!(
            R612DW_BUF_9ED3C2_SHA256,
            "efbb03b7a7f6fd3c29391d4d0281e1830a85caadd831c3f04716faca4107a42e"
        );
        let log = std::cell::RefCell::new(Vec::<&'static str>::new());
        let send_args = std::cell::Cell::new((0u32, 0u32, 0u32, 0u32, 0u32, 0u32));
        r612dw_557ff0(
            0x00B4_0FE0,
            0,
            0x1122_3344,
            |cs| {
                log.borrow_mut().push("enter");
                assert_eq!(cs, 0x00B4_0FE0);
            },
            |s, buf, len, flags, to, tolen| {
                log.borrow_mut().push("send");
                send_args.set((s, buf, len, flags, to, tolen));
            },
            |cs| {
                log.borrow_mut().push("leave");
                assert_eq!(cs, 0x00B4_0FE0);
            },
        );
        assert_eq!(*log.borrow(), vec!["enter", "send", "leave"]);
        assert_eq!(send_args.get(), (0, 0x009E_D3C2, 66, 0, 0x1122_3344, 14));
    }

    #[test]
    fn r612dw_42c510_fills_39_pairs_with_minus_one() {
        assert_eq!(R612DW_CALLS[10], &[]);
        let mut entries = [[0u32; 2]; 39];
        entries[0] = [7, 8];
        entries[38] = [9, 10];
        let ret = r612dw_42c510(&mut entries);
        assert_eq!(ret, 38);
        assert!(entries.iter().all(|e| *e == [u32::MAX; 2]));
        assert_eq!(
            R612DW_CF1F4_HEAD,
            [
                [u32::MAX, u32::MAX],
                [u32::MAX, u32::MAX],
                [u32::MAX, u32::MAX],
                [u32::MAX, u32::MAX],
                [u32::MAX, u32::MAX],
                [0, 0],
                [u32::MAX, u32::MAX]
            ]
        );
        assert_eq!(R612DW_CF1F4_LAST, [u32::MAX, u32::MAX]);
    }

    #[test]
    fn r612dw_438550_increments_7c3d3c_mod4_and_calls_438250() {
        assert_eq!(R612DW_CALLS[11], &[(49, 0x0043_8250)]);
        assert_eq!(R612DW_7C3D3C, [0; 7]);
        for &start in &R612DW_7C3D3C {
            let mut c = start;
            let mut called = 0;
            let ret = r612dw_438550(&mut c, || {
                called += 1;
                0x77
            });
            assert_eq!((c, called, ret), (1, 1, 0x77));
        }
        for (start, expect) in [
            (1u32, 2u32),
            (2, 3),
            (3, 0),
            (6, 3),
            (u32::MAX, 0),
            (u32::MAX - 1, u32::MAX),
        ] {
            let mut c = start;
            assert_eq!(r612dw_438550(&mut c, || 0), 0);
            assert_eq!(c, expect, "start {start:#x}");
        }
    }

    #[test]
    fn r612dw_43a6f0_stores_65a9ec_and_dispatches_0_or_2() {
        assert_eq!(R612DW_CALLS[12], &[(39, 0x0043_A620), (51, 0x0043_A650)]);
        assert_eq!(
            R612DW_65A9EC,
            [
                0x0082_8FE8,
                0x0082_8FE8,
                0x0082_8FE8,
                0x0082_8FE8,
                0x0082_8FE8,
                0,
                0x0082_8FE8
            ]
        );
        let mut g = 0;
        let ret = r612dw_43a6f0(
            0x1234,
            0,
            0x5678,
            &mut g,
            |a1, a3| {
                assert_eq!((a1, a3), (0x1234, 0x5678));
                0xA
            },
            |_| panic!("650 must not run"),
        );
        assert_eq!((ret, g), (0xA, 0x1234));
        let mut g = 0;
        let ret = r612dw_43a6f0(
            0x1234,
            2,
            0x5678,
            &mut g,
            |_, _| panic!("620 must not run"),
            |a1| {
                assert_eq!(a1, 0x1234);
                0xB
            },
        );
        assert_eq!((ret, g), (0xB, 0x1234));
        for a2 in [1u32, 3, 4, 0xFFFF_FFFF] {
            let mut g = 0;
            let ret = r612dw_43a6f0(7, a2, 9, &mut g, |_, _| panic!(), |_| panic!());
            assert_eq!((ret, g), (a2, 7));
        }
    }

    #[test]
    fn r612dw_487840_wraps_index_and_reads_69_stride_table() {
        assert_eq!(R612DW_CALLS[13], &[(5, 0x0048_7810)]);
        assert_eq!(R612DW_7C3D20, [17; 7]);
        assert_eq!(R612DW_727524, [20; 7]);
        assert_eq!(R612DW_727528_AT_IDX, [18; 7]);
        for i in 0..7 {
            let mut idx = R612DW_7C3D20[i];
            let mut before = 0;
            let mut slot = None;
            let ret = r612dw_487840(
                &mut idx,
                R612DW_727524[i],
                || before += 1,
                |s| {
                    slot = Some(s);
                    18
                },
            );
            assert_eq!((before, idx, slot, ret), (1, 17, Some(69 * 17), 18));
        }
        let mut idx = 20;
        let mut slot = None;
        let ret = r612dw_487840(
            &mut idx,
            20,
            || {},
            |s| {
                slot = Some(s);
                0x99
            },
        );
        assert_eq!((idx, slot, ret), (0, Some(0), 0x99));
    }

    #[test]
    fn r612dw_4bfc50_stores_sentinels_and_calls_469170_e() {
        assert_eq!(R612DW_CALLS[14], &[(37, 0x0046_9170)]);
        assert_eq!(R612DW_741CB0, [0x31, 0x31, 0x31, 0x31, 0x31, 0, 0x32]);
        assert_eq!(
            R612DW_741CB4,
            [
                0xFF96_96C8,
                0xFF96_96C8,
                0xFF96_96C8,
                0xFF96_96C8,
                0xFF96_96C8,
                0,
                0xFF96_96C8
            ]
        );
        let mut b0 = 0;
        let mut b4 = 0;
        let mut args = None;
        let ret = r612dw_4bfc50(0xCAFE, &mut b0, &mut b4, |a, b, c| args = Some((a, b, c)));
        assert_eq!(
            (ret, b0, b4, args),
            (0xCAFE, u32::MAX, 0, Some((0xE, 0, 0)))
        );
    }

    #[test]
    fn r612dw_510a10_rounds_low_byte_and_subtracts_100() {
        assert_eq!(R612DW_CALLS[15], &[(9, 0x0050_3F00)]);
        assert_eq!(R612DW_828FD4, [0x007F_FF9C; 7]);
        assert!(R612DW_828FD0.iter().all(|&v| v != 0));
        for &ret_val in &[0x053A_1A10u32, 0, 0xFFFF_FFFF, 0x1234_560F] {
            let mut d0 = 0;
            let mut d4 = 0x0080_0000;
            let mut d8 = 0;
            let mut arg = None;
            let ax = r612dw_510a10(
                |a| {
                    arg = Some(a);
                    ret_val
                },
                &mut d0,
                &mut d4,
                &mut d8,
            );
            assert_eq!(arg, Some(0x0082_8FD4));
            assert_eq!(d0, ret_val);
            let s = ret_val.wrapping_add(0x1F);
            assert_eq!(d4, 0x007F_FF9C);
            assert_eq!(d8, (s & 0xFFFF_FF00) | (s & 0xE0));
            assert_eq!(ax, ((s & 0xE0) << 8 | (s & 0xFF)) as u16);
        }
    }

    #[test]
    fn r612dw_511580_calls_eleven_targets_in_order() {
        assert_eq!(R612DW_CALLS[16].len(), 11);
        let log = std::cell::RefCell::new(Vec::new());
        let ret = r612dw_511580(|target| {
            log.borrow_mut().push(target);
            target
        });
        assert_eq!(*log.borrow(), R612DW_511580_SEQ.to_vec());
        assert_eq!(ret, 0x0051_0A00);
        assert_eq!(
            R612DW_CALLS[16],
            &[
                (3, 0x0046_CE70),
                (8, 0x004F_7340),
                (13, 0x004C_D670),
                (18, 0x004F_7340),
                (23, 0x0054_2610),
                (28, 0x004F_7340),
                (33, 0x0052_39D0),
                (38, 0x004F_7340),
                (43, 0x0053_98C0),
                (48, 0x0051_1210),
                (53, 0x0051_0A00)
            ]
        );
    }

    #[test]
    fn r612dw_515690_probes_3_then_schedules_12() {
        assert_eq!(
            R612DW_CALLS[17],
            &[(16, 0x0051_7470), (34, 0x0051_7360), (44, 0x004E_4E70)]
        );
        assert_eq!(R612DW_852758_HEAD0, [0; 7]);
        let mut probed = Vec::new();
        let mut sched = Vec::new();
        let mut finished = Vec::new();
        let ret = r612dw_515690(
            |n| {
                probed.push(n);
                1
            },
            |a, b, c| sched.push((a, b, c)),
            |p| {
                finished.push(p);
                0x99
            },
        );
        assert_eq!(probed, vec![3]);
        assert_eq!(sched, vec![(0xC, 0, 0)]);
        assert_eq!(finished, vec![0x0085_2758u32]);
        assert_eq!(ret, 3);
        let mut probed = Vec::new();
        let ret = r612dw_515690(
            |n| {
                probed.push(n);
                0
            },
            |_, _, _| panic!("schedule must not run"),
            |p| {
                assert_eq!(p, 0x0085_2758);
                0
            },
        );
        assert_eq!(ret, 3);
        assert_eq!(probed, vec![3]);
    }

    #[test]
    fn r612dw_518060_guard_853688_then_calls_field54() {
        assert_eq!(R612DW_CALLS[18], &[]);
        assert_eq!(R612DW_853688, [0; 7]);
        assert_eq!(R612DW_826050, [0; 7]);
        for &g in &R612DW_853688 {
            let ret = r612dw_518060(
                0x1234,
                g,
                || panic!("enter must not run"),
                |_| panic!("field must not run"),
                |_, _, _| panic!("call must not run"),
            );
            assert_eq!(ret, 0x1234);
        }
        let ret = r612dw_518060(
            0x1234,
            1,
            || 0xABC,
            |obj| {
                assert_eq!(obj, 0x1234);
                7
            },
            |obj, d, e| {
                assert_eq!((obj, d, e), (0x1234, 0, 0xABC));
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        let ret = r612dw_518060(
            0x1234,
            1,
            || 0xABC,
            |_| 0,
            |_, _, _| panic!("call must not run"),
        );
        assert_eq!(ret, 0x1234);
    }

    #[test]
    fn r612dw_5183b0_guard_85368c_then_calls_field54() {
        assert_eq!(R612DW_CALLS[19], &[]);
        assert_eq!(R612DW_85368C, [0; 7]);
        assert_eq!(R612DW_826054, [0; 7]);
        for &g in &R612DW_85368C {
            let ret = r612dw_5183b0(
                0x2222,
                g,
                || panic!("enter must not run"),
                |_| panic!("field must not run"),
                |_, _, _| panic!("call must not run"),
            );
            assert_eq!(ret, 0x2222);
        }
        let ret = r612dw_5183b0(
            0x2222,
            1,
            || 0xDEF,
            |_| 1,
            |obj, d, e| {
                assert_eq!((obj, d, e), (0x2222, 0, 0xDEF));
                0x88
            },
        );
        assert_eq!(ret, 0x88);
        assert_eq!(
            r612dw_5183b0(0x2222, 1, || 0, |_| 0, |_, _, _| panic!()),
            0x2222
        );
    }

    #[test]
    fn r612dw_5183f0_guard_853690_then_calls_field54() {
        assert_eq!(R612DW_CALLS[20], &[]);
        assert_eq!(R612DW_853690, [0; 7]);
        assert_eq!(R612DW_826054, [0; 7]);
        for &g in &R612DW_853690 {
            let ret = r612dw_5183f0(
                0x3333,
                g,
                || panic!("enter must not run"),
                |_| panic!("field must not run"),
                |_, _, _| panic!("call must not run"),
            );
            assert_eq!(ret, 0x3333);
        }
        let ret = r612dw_5183f0(
            0x3333,
            1,
            || 0x123,
            |_| 1,
            |obj, d, e| {
                assert_eq!((obj, d, e), (0x3333, 0, 0x123));
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(
            r612dw_5183f0(0x3333, 1, || 0, |_| 0, |_, _, _| panic!()),
            0x3333
        );
    }

    #[test]
    fn r612dw_52c1b0_writes_2ac_4_and_2bc_delta_plus_2() {
        assert_eq!(R612DW_CALLS[21], &[]);
        assert_eq!(
            R612DW_661AC8,
            [
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0x0066_1D98,
                0,
                0x0066_1D98
            ]
        );
        assert_eq!(R612DW_853B60, [0; 7]);
        assert_eq!(R612DW_853B64, [0x200, 0x200, 0x200, 0x200, 0x200, 0, 0x200]);
        let mut writes = Vec::new();
        let ret = r612dw_52c1b0(0x0066_1D98, 0, 0x200, |a, v| writes.push((a, v)));
        assert_eq!(ret, 0x0066_1D98);
        assert_eq!(
            writes,
            vec![(0x0066_1D98 + 0x2AC, 4), (0x0066_1D98 + 0x2BC, 0xFFFF_FE02)]
        );
    }

    #[test]
    fn r612dw_52c6c0_maps_0_1_else_to_2_4_8() {
        assert_eq!(R612DW_CALLS[22], &[]);
        assert_eq!(r612dw_52c6c0(0), 2);
        assert_eq!(r612dw_52c6c0(1), 4);
        for v in [2u16, 3, 0xFFFF, 0x100] {
            assert_eq!(r612dw_52c6c0(v), 8);
        }
    }

    #[test]
    fn r612dw_431ae0_walks_28_chain_and_calls_431860() {
        assert_eq!(R612DW_CALLS[23], &[(21, 0x0043_1860), (44, 0x0043_1860)]);
        let next = |p: u32| -> u32 {
            match p {
                0x10 => 0x20,
                0x20 => 0x30,
                _ => 0,
            }
        };
        let visited = std::cell::RefCell::new(Vec::new());
        let ret = r612dw_431ae0(0x10, next, |p| {
            visited.borrow_mut().push(p);
            0x99
        });
        assert_eq!(*visited.borrow(), vec![0x10, 0x20, 0x30]);
        assert_eq!(ret, 0);
        let ret = r612dw_431ae0(0x30, next, |p| {
            assert_eq!(p, 0x30);
            0xAB
        });
        assert_eq!(ret, 0xAB);
    }

    #[test]
    fn r612dw_472070_counts_471ee0_471f20_iterations() {
        assert_eq!(R612DW_CALLS[24], &[(15, 0x0047_1EE0), (38, 0x0047_1F20)]);
        assert_eq!(R612DW_68A090, [0x17; 7]);
        let mut g = 0;
        let mut n = 0;
        let ret = r612dw_472070(
            || 1,
            || {
                n += 1;
                if n < 3 {
                    1
                } else {
                    0
                }
            },
            &mut g,
        );
        assert_eq!((ret, g, n), (3, 3, 3));
        let mut g = 9;
        let mut next_called = 0;
        let ret = r612dw_472070(
            || 0,
            || {
                next_called += 1;
                1
            },
            &mut g,
        );
        assert_eq!((ret, g, next_called), (0, 0, 0));
    }

    #[test]
    fn r612dw_482030_initialises_five_globals_and_returns_ax() {
        assert_eq!(R612DW_CALLS[25], &[]);
        assert_eq!(R612DW_726BFC, [0; 7]);
        assert_eq!(R612DW_726C00, [0; 7]);
        assert_eq!(R612DW_726C9C, [0xFF; 7]);
        assert_eq!(R612DW_726C14, [0; 7]);
        assert_eq!(R612DW_726C10, [0; 7]);
        let mut s = R612DW_482030State {
            g_726bfc: 1,
            g_726c00: 2,
            g_726c9c: 3,
            g_726c14: 4,
            g_726c10: 5,
        };
        let ax = r612dw_482030(0x1234_5678, 0xABCD_EF42, &mut s);
        assert_eq!(ax, 0x0142);
        assert_eq!(
            s,
            R612DW_482030State {
                g_726bfc: 0x1234_5678,
                g_726c00: 0xABCD_EF42,
                g_726c9c: 0,
                g_726c14: 6,
                g_726c10: 1
            }
        );
        assert_eq!(r612dw_482030(0, 0x100, &mut s), 0x0100);
    }

    #[test]
    fn r612dw_4893d0_checks_count_minus_one_then_two_calls() {
        assert_eq!(
            R612DW_CALLS[26],
            &[(15, 0x0048_7C50), (38, 0x0048_8450), (52, 0x0048_89F0)]
        );
        let ret = r612dw_4893d0(
            0x1234,
            4,
            |_| 5,
            |a1, a2| {
                assert_eq!((a1, a2), (0x1234, 4));
                0x99
            },
            |a1, v| {
                assert_eq!((a1, v), (0x1234, 0x99));
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        let ret = r612dw_4893d0(
            0x1234,
            5,
            |_| 5,
            |_, _| panic!("get must not run"),
            |_, _| panic!("finish must not run"),
        );
        assert_eq!(ret, 0);
        let ret = r612dw_4893d0(
            0,
            0,
            |_| 0,
            |_, _| panic!("get must not run"),
            |_, _| panic!("finish must not run"),
        );
        assert_eq!(ret, 0);
    }

    #[test]
    fn r612dw_489650_returns_and_restores_flag_0x4000000() {
        assert_eq!(R612DW_CALLS[27], &[(49, 0x0048_8CB0)]);
        let mut flags = 0x0400_0001;
        let mut b = 0xFF;
        let mut called = 0;
        let ret = r612dw_489650(&mut flags, &mut b, 1, || called += 1);
        assert_eq!((ret, b, called, flags), (0x0400_0000, 0xFB, 1, 0x0400_0001));
        let mut flags = 0x0;
        let mut b = 0x00;
        let mut called = 0;
        let ret = r612dw_489650(&mut flags, &mut b, 0, || called += 1);
        assert_eq!((ret, b, called, flags), (0, 0x04, 1, 0));
        let mut flags = 0xFBFF_FFFF;
        let mut b = 0xFF;
        let ret = r612dw_489650(&mut flags, &mut b, 2, || {});
        assert_eq!((ret, b), (0, 0xFB));
    }
}
