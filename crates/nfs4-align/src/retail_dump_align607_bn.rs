//! Round 607 batch BN -- dump-numeric alignment of eight analysis_only rows.
//!
//! Every number below was read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (never by indexing `full.bin` with a
//! VA): `build/rdc/pairfinal.full.bin` and the six capture dumps used by rounds
//! 594-601.  The helpers `build/recon/agent_round607/batch_bn/oracle_bn607.py`
//! additionally execute the dumped x86-32 bodies with Unicorn against the same
//! dump memory (call targets stubbed and recorded).
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00552130 | `sub_552130` | `0x9E6D54` = [4066,3960,3962,4527,4527,2328,5712]; pairfinal == `input.menu.tick_ms` 4066 |
//! | 0x0057C5F0 | `sub_57C5F0` | 7/7 code `31 C0 C3` (`xor eax,eax; ret`) |
//! | 0x00546BB0 | `nullsub_1` | 7/7 code `C3`; `0x5C3A28 = 0x5C3A2C = 0x546BB0` in all dumps |
//! | 0x004F8610 | `sub_4F8610` | verified (Round648) | 172 global slots `0x825DE0..0x82608C` all zero in 7/7 dumps; slot counts 45/42/10/66/9; case 3 calls GetProcAddress 67x (0x825FAC written twice); Round648 full bind oracle captures all 173 call names + per-call slot map on 7/7 dumps |
//! | 0x0043CBA0 | `sub_43CBA0` | 6/7 dumps: `0x660DF0[2*i] = 0x65A9F0 + 800*i` for i=1..31, odd entries 0; records carry the decompiled per-slot constants |
//! | 0x00456000 | `sub_456000` | `flt_5B0830/flt_5B0834` = 0.8/0.2 (4 dumps), 0.2/0.0 (gstatecheck2), 1.0/0.0 (dialog,pause); Round642 live material-node pools (flags=4) give 78 observed-state oracle runs, route(byte vis)/weight bit-exact |
//! | 0x004D6080 | `sub_4D6080` | `flt_599A87..` = 0.5/100/0.25/24/6/4/110/0.01 in 7/7; layout 72/27/4.5/4.5/4316 in 6/7; HUD item 0 gate = (1,1,type 0); racer[0]+1368 floats all 0 |
//! | 0x004B10B0 | `sub_4B10B0` | 7/7 code; live dialog widget table (576 entries, 0x68DB34/0x118) gives 3 lists at 0x690C6C/0x690E9C/0x6910CC; dump-code oracle matches the model (Round641) |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

pub const R607BN_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub fn r607bn_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

// ---------------------------------------------------------------------------
// Code pins (all seven dumps have the same bytes for every target)
// ---------------------------------------------------------------------------

pub const R607BN_552130_EA: u32 = 0x00552130;
pub const R607BN_552130_SIZE: usize = 6;
pub const R607BN_552130_SHA256: &str =
    "87bb77fb8cc5f79e7fdfa329412cdc8f2e0a1ceb2d2aa24533e21e8e6b561728";
pub const R607BN_552130_FNV1A64: u64 = 0x91C8D91D19A9D55E;
pub const R607BN_552130_HEAD_FNV1A64: u64 = 0x91C8D91D19A9D55E;
pub const R607BN_552130_HEAD: [u8; 6] = [0xA1, 0x54, 0x6D, 0x9E, 0x00, 0xC3];
pub const R607BN_552130_CODE: [u8; 6] = [0xA1, 0x54, 0x6D, 0x9E, 0x00, 0xC3];

pub const R607BN_57C5F0_EA: u32 = 0x0057C5F0;
pub const R607BN_57C5F0_SIZE: usize = 3;
pub const R607BN_57C5F0_SHA256: &str =
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf";
pub const R607BN_57C5F0_FNV1A64: u64 = 0x437EAA18167BA675;
pub const R607BN_57C5F0_HEAD_FNV1A64: u64 = 0x437EAA18167BA675;
pub const R607BN_57C5F0_HEAD: [u8; 3] = [0x31, 0xC0, 0xC3];
pub const R607BN_57C5F0_CODE: [u8; 3] = [0x31, 0xC0, 0xC3];

pub const R607BN_546BB0_EA: u32 = 0x00546BB0;
pub const R607BN_546BB0_SIZE: usize = 1;
pub const R607BN_546BB0_SHA256: &str =
    "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e";
pub const R607BN_546BB0_FNV1A64: u64 = 0xAF647E4C8602FFD2;
pub const R607BN_546BB0_HEAD_FNV1A64: u64 = 0xAF647E4C8602FFD2;
pub const R607BN_546BB0_HEAD: [u8; 1] = [0xC3];
pub const R607BN_546BB0_CODE: [u8; 1] = [0xC3];

pub const R607BN_4F8610_EA: u32 = 0x004F8610;
pub const R607BN_4F8610_SIZE: usize = 9314;
pub const R607BN_4F8610_SHA256: &str =
    "def7d408d39fad97d44e255512f3a84522eff27c45bad079a9b1e5ed706db833";
pub const R607BN_4F8610_FNV1A64: u64 = 0x48C5CE30C7192CA5;
pub const R607BN_4F8610_HEAD_FNV1A64: u64 = 0x643EA535D9186B95;
pub const R607BN_4F8610_HEAD: [u8; 32] = [
    0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
    0x83, 0xF8, 0x05, 0x0F, 0x87, 0x2B, 0x24, 0x00, 0x00, 0xFF, 0x24, 0x85, 0xF8, 0x85, 0x4F, 0x00,
];

pub const R607BN_43CBA0_EA: u32 = 0x0043CBA0;
pub const R607BN_43CBA0_SIZE: usize = 3922;
pub const R607BN_43CBA0_SHA256: &str =
    "b756c5e7e9e794a7f1797bbe9c3d2a4462cda411982b2db1ad54db6359301d30";
pub const R607BN_43CBA0_FNV1A64: u64 = 0xC8CC6AE5CEF0BF88;
pub const R607BN_43CBA0_HEAD_FNV1A64: u64 = 0xDD516127B4ED9286;
pub const R607BN_43CBA0_HEAD: [u8; 32] = [
    0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xB8, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82,
    0x00, 0x00, 0x00, 0x8B, 0x15, 0xEC, 0x4B, 0x7C, 0x00, 0x83, 0xFA, 0x01, 0x75, 0x04, 0x89, 0xD0,
];

pub const R607BN_456000_EA: u32 = 0x00456000;
pub const R607BN_456000_SIZE: usize = 3063;
pub const R607BN_456000_SHA256: &str =
    "0c4d574bb1c0df33b26e0a09814b4128eabc9c218d7ad2dfc2b7fb7a0ac072ab";
pub const R607BN_456000_FNV1A64: u64 = 0xE8DF6E4A69289D59;
pub const R607BN_456000_HEAD_FNV1A64: u64 = 0x2E900E155EF9865A;
pub const R607BN_456000_HEAD: [u8; 32] = [
    0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xC8, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00, 0x00, 0x00,
    0x89, 0x45, 0xEA, 0x89, 0x55, 0xEE, 0x89, 0x5D, 0xF2, 0x89, 0x4D, 0xF6, 0x8B, 0x45, 0xEA, 0x8A,
];

pub const R607BN_4D6080_EA: u32 = 0x004D6080;
pub const R607BN_4D6080_SIZE: usize = 2916;
pub const R607BN_4D6080_SHA256: &str =
    "a627d09ae0db636cdd27410f1f9f5925f459dc41ddf6b61221832a2946f8b01c";
pub const R607BN_4D6080_FNV1A64: u64 = 0x6B4877F6DF510617;
pub const R607BN_4D6080_HEAD_FNV1A64: u64 = 0xA123BA83CC19559D;
pub const R607BN_4D6080_HEAD: [u8; 32] = [
    0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xC4, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82,
    0x00, 0x00, 0x00, 0x89, 0x45, 0x32, 0x89, 0x55, 0x22, 0x8B, 0x45, 0x32, 0xE8, 0xDF, 0x8D, 0xFF,
];

pub const R607BN_4B10B0_EA: u32 = 0x004B10B0;
pub const R607BN_4B10B0_SIZE: usize = 1951;
pub const R607BN_4B10B0_SHA256: &str =
    "6ab0ec7839dac1aa08c329ed9fdcb062470e6891e9b1dbc73b001fe6391c425e";
pub const R607BN_4B10B0_FNV1A64: u64 = 0x78EC64F57349F0F5;
pub const R607BN_4B10B0_HEAD_FNV1A64: u64 = 0x53BC62CBC7BE67FE;
pub const R607BN_4B10B0_HEAD: [u8; 32] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x3C, 0x89, 0x45, 0xC4, 0x89, 0x55, 0xC8, 0x89, 0x5D, 0xFC, 0x31,
    0xD2, 0x89, 0x55, 0xCC, 0x8B, 0x45, 0xC4, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8D, 0x55, 0xD0,
];

// ---------------------------------------------------------------------------
// 0x00552130 sub_552130 -- return dword_9E6D54 (millisecond tick)
// ---------------------------------------------------------------------------
pub const R607BN_552130_GLOBAL_TICK: u32 = 0x009E_6D54;
pub const R607BN_552130_GLOBAL_TICK_PLUS_ONE: u32 = 0x009E_6D50;

pub const R607BN_552130_TICK: [u32; 7] = [
    0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650,
];
pub const R607BN_552130_TICK_PLUS_ONE: [u32; 7] = [
    0x00000FE3, 0x00000F79, 0x00000F7B, 0x000011B0, 0x000011B0, 0x0000091B, 0x00001651,
];
pub const R607BN_552130_CACHED_LAST: [u32; 7] = [
    0x00000B56, 0x00000B42, 0x00000B43, 0x00000B47, 0x00000B44, 0x00000908, 0x0000152F,
];
pub const R607BN_552130_LAST_BASE: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `sub_552130`: `mov eax, [0x9E6D54]; ret` -- the global is returned unchanged.
pub fn r607bn_552130(tick_global: u32) -> u32 {
    tick_global
}

// ---------------------------------------------------------------------------
// 0x0057C5F0 sub_57C5F0 -- constant zero (3 bytes: xor eax,eax; ret)
// ---------------------------------------------------------------------------
/// `sub_57C5F0`: always returns 0.  Callers: sub_565E00, sub_565E18, sub_56631C.
pub fn r607bn_57c5f0() -> i32 {
    0
}

// ---------------------------------------------------------------------------
// 0x00546BB0 nullsub_1 -- empty body (1 byte: ret)
// ---------------------------------------------------------------------------
/// `nullsub_1`: no observable effect.  Callers: sub_546BB4, sub_546BE0, sub_57FD40.
pub fn r607bn_nullsub_1() {}

pub const R607BN_546BB0_CALLBACKS: [[u32; 2]; 7] = [
    [0x00546BB0, 0x00546BB0],
    [0x00546BB0, 0x00546BB0],
    [0x00546BB0, 0x00546BB0],
    [0x00546BB0, 0x00546BB0],
    [0x00546BB0, 0x00546BB0],
    [0x00546BB0, 0x00546BB0],
    [0x00546BB0, 0x00546BB0],
];

// ---------------------------------------------------------------------------
// 0x004F8610 sub_4F8610 -- 172-slot networking DLL entry-point binder
// ---------------------------------------------------------------------------
pub const R607BN_4F8610_SLOT_BASE: u32 = 0x0082_5DE0;
pub const R607BN_4F8610_SLOT_TOTAL: usize = 172;
pub const R607BN_4F8610_SLOT_COUNTS: [usize; 5] = [45, 42, 10, 66, 9];
/// GetProcAddress calls made by case 0..4; case 3 resolves 67 names into 66
/// distinct globals because `dword_825FAC` is assigned twice (two names).
pub const R607BN_4F8610_GETPROC_CALLS: [usize; 5] = [45, 42, 10, 67, 9];
pub const R607BN_4F8610_SENTINEL: u32 = 0x004F_85E0;
pub const R607BN_4F8610_MISSING: u32 = 0x004F_85C0;
pub const R607BN_4F8610_DUP_SLOT: u32 = 0x0082_5FAC;
pub const R607BN_4F8610_DUP_CALLS: usize = 2;

/// Round648 full-path oracle: for each case 0..4 the names handed to
/// `GetProcAddress` in call order (173 calls, 67 in case 3).  Captured by
/// running the dumped 0x4F8610 with a recording GetProcAddress stub; all
/// seven dumps produced the same pointer/string sequence.
pub const R607BN_4F8610_CALL_NAMES: [&[&str]; 5] = [
    &[
        "NPSDLL_CheckVersionString",
        "NPSConnectToServer",
        "NPSInitIdleCallback",
        "NPSAddCommChannel",
        "NPSAddCommChannelAtSlot",
        "NPSRequestSlotPosition",
        "NPSFreeSlotPosition",
        "NPSSetChannelClosed",
        "NPSGetSlotList",
        "NPSQueryCommChannel",
        "NPSCloseCommChannel",
        "NPSLogOffServer",
        "NPSGetUserList",
        "NPSStartGame",
        "NPSGetMyUserData",
        "NPSSetMyUserData",
        "NPSGetUserData",
        "NPSSendMessage",
        "NPSSendLoggedMessage",
        "NPSSendCommand",
        "NPSGetUserCount",
        "NPSGetCommChannelCount",
        "NPSGetLastCommError",
        "NPSInitializeCommProfile",
        "NPSGetCommProfile",
        "NPSStartGameServer",
        "NPSGetUsersOnServer",
        "NPSGetRIFFList",
        "NPSGetServerInfo",
        "NPSGetReadyList",
        "NPSSetCommChannelFlags",
        "NPSSetServerFlags",
        "NPSReadGameMessage",
        "NPSGetServerList",
        "NPSSetHeartbeatTimeout",
        "NPSGetHeartbeatTimeout",
        "NPSSetCommChannelData",
        "NPSGetCommChannelData",
        "NPSSendFileToPlugIn",
        "NPSBootUserFromChannel",
        "NPSLocatePlayer",
        "NPSTerminateGameServer",
        "NPSGetGameServersList",
        "NPSStartGameServerOnHost",
        "NPSSetTimeoutRate",
    ],
    &[
        "NPSUserLogin",
        "NPSLogOutUser",
        "NPSLogOutGameUser",
        "NPSCreateEaAccount",
        "NPSUpdateEaAccount",
        "NPSGetFirstGamePersona",
        "NPSGetNextGamePersona",
        "NPSSelectGamePersona",
        "NPSCreateGamePersona",
        "NPSUpdateGamePersona",
        "NPSDeleteGamePersona",
        "NPSGetPersonaInfo",
        "NPSGetPersonaInfoByName",
        "NPSUpdateGameBlob",
        "NPSGetFirstBuddy",
        "NPSGetNextBuddy",
        "NPSAddToBuddyList",
        "NPSAddToBuddyListByName",
        "NPSRemoveFromBuddyList",
        "NPSClearBuddyList",
        "NPSGetBuddyInfo",
        "NPSGetBuddyInfoByName",
        "NPSGetGameVersion",
        "NPSGetNextServer",
        "NPSGetFirstServerData",
        "NPSGetNextServerData",
        "NPSGetGenericHighScoreData",
        "NPSPutGenericHighScoreData",
        "NPSGetPlayerRank",
        "NPSGetGenericFieldRanking",
        "NPSGetFirstTopPlayer",
        "NPSGetNextTopPlayer",
        "NPSGetFirstLeaderBoard",
        "NPSGetNextLeaderBoard",
        "NPSFileBugReport",
        "NPSDeleteGenericHighScoreData",
        "NPSLOGINCLIENTDLL_CheckVersionString",
        "NPSGetMail",
        "NPSSendMail",
        "NPSGetFirstMail",
        "NPSGetNextMail",
        "NPSDeleteMail",
    ],
    &[
        "AnalyzeInit",
        "AnalyzeClose",
        "AnalyzeSetInternals",
        "AnalyzeSetProtocol",
        "AnalyzeProtocolInit",
        "AnalyzeProtocolClose",
        "AnalyzeProtocolPing",
        "AnalyzeLatency",
        "AnalyzeThroughput",
        "AnalyzeHops",
    ],
    &[
        "SetVerboseMode",
        "SetLobbyMode",
        "GetLastNPSError",
        "GetErrorString",
        "ConnectToLobbyServer",
        "DisconnectFromLobbyServer",
        "ChangeUserInformation",
        "GetLobbyUserInformation",
        "SetLobbyUserInformation",
        "RequestPingUpdate",
        "FindLobbyCommID",
        "ConnectToRoomServer",
        "SetRoomServerSleep",
        "SetRoomClosed",
        "SetLobbyServerSleep",
        "DisconnectFromRoomServer",
        "ChangeToRoom",
        "ChangeToRoomAtSlot",
        "ConnectToRoomLobby",
        "ChangeToCreatedRoom",
        "ChangeToCreatedRoomAtSlot",
        "ChangeRoomInformation",
        "BootUserFromRoom",
        "LeaveRoom",
        "SendChatToRoom",
        "SendChatToUserInRoom",
        "SendChatToUsersInRoom",
        "SendChatToLobby",
        "SendChatToBuddy",
        "SendLoggedChatToRoom",
        "SendLoggedChatToUserInRoom",
        "SendLoggedChatToUsersInRoom",
        "SendLoggedChatToLobby",
        "SendLoggedChatToBuddy",
        "RoomReadyPlayer",
        "StartGameServer",
        "GetGameServerInfo",
        "RegisterChatCallbacks",
        "RegisterListCallbacks",
        "RegisterStatusCallbacks",
        "RegisterFindCallbacks",
        "GetCurrentRoomName",
        "GetLobbyUserCount",
        "GetRoomServerUserCount",
        "GetRoomUserCount",
        "GetFirstLobby",
        "ConnectToRoomLobby",
        "StartSinglePlayerGame",
        "KickUserOutOfSystem",
        "KickUserOutOfRoom",
        "SendSystemMessageToRoom",
        "SendChatToAllUsersLoggedIn",
        "SendLoggedChatToAllUsersLoggedIn",
        "ExitCommunicate",
        "InitCommunicate",
        "NPSClientDLL_CheckVersionString",
        "GetRoomListFromPartialName",
        "GetLobbyListFromPartialName",
        "GetUserListFromPartialName",
        "UpdateLobbyList",
        "UpdateRoomList",
        "UpdateRoomUserList",
        "GetRoomUpdate",
        "SetAnalyzeConnectionRange",
        "UpdateRoomSlotList",
        "RoomRequestSlot",
        "RoomFreeSlot",
    ],
    &[
        "NPSPush_EnQPatch",
        "NPSPush_EnQSystemPatch",
        "NPSPush_DeQPatch",
        "NPSPush_StartUpdates",
        "NPSPush_GetStatus",
        "NPSPush_GetUpdateStatus",
        "NPSPush_GetPath_PBA",
        "NPSPush_Cancel",
        "NPSPush_Abort",
    ],
];

/// Slot index (within the case slice, 0-based) written by each call of
/// `R607BN_4F8610_CALL_NAMES`; derived from the per-case unique resolver
/// values in the oracle run.  Case 3 call 18 is overwritten by call 46 (both
/// are `ConnectToRoomLobby` and both write slot 0x825FAC = local index 18).
pub const R607BN_4F8610_CALL_SLOTS: [&[u8]; 5] = [
    &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 22, 17, 18, 19, 20, 21, 23, 25, 26,
        14, 24, 40, 41, 27, 42, 43, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 44,
    ],
    &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 27,
        28, 24, 25, 29, 30, 31, 32, 33, 34, 35, 26, 36, 37, 38, 39, 40, 41,
    ],
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 18, 46,
        47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65,
    ],
    &[0, 1, 2, 3, 4, 5, 6, 7, 8],
];

/// Oracle index of the call that finally wins a case-local slot.  For the
/// duplicated case-3 slot this is call 46, not call 18.
pub fn r607bn_4f8610_call_slot(case: u32, call: usize) -> Option<u8> {
    R607BN_4F8610_CALL_SLOTS
        .get(case as usize)?
        .get(call)
        .copied()
}

pub fn r607bn_4f8610_call_name(case: u32, call: usize) -> Option<&'static str> {
    R607BN_4F8610_CALL_NAMES
        .get(case as usize)?
        .get(call)
        .copied()
}

pub fn r607bn_4f8610_slot_start(case: u32) -> Option<u32> {
    if case >= 5 {
        return None;
    }
    let mut start = R607BN_4F8610_SLOT_BASE;
    for &count in &R607BN_4F8610_SLOT_COUNTS[..case as usize] {
        start += 4 * count as u32;
    }
    Some(start)
}

pub fn r607bn_4f8610_slot_end(case: u32) -> Option<u32> {
    let start = r607bn_4f8610_slot_start(case)?;
    Some(start + 4 * R607BN_4F8610_SLOT_COUNTS[case as usize] as u32 - 4)
}

pub fn r607bn_4f8610_slot_count(case: u32) -> Option<usize> {
    R607BN_4F8610_SLOT_COUNTS.get(case as usize).copied()
}

pub fn r607bn_4f8610_getproc_calls(case: u32) -> Option<usize> {
    R607BN_4F8610_GETPROC_CALLS.get(case as usize).copied()
}

/// One slot after the `if (a2 == (HMODULE)-1)` / `GetProcAddress` / fallback
/// ladder: sentinel handle -1 selects `sub_4F85E0`, a null GetProcAddress
/// result selects `sub_4F85C0`, otherwise the resolved pointer is stored.
pub fn r607bn_4f8610_slot_value(handle: i32, resolved: Option<u32>) -> u32 {
    if handle == -1 {
        R607BN_4F8610_SENTINEL
    } else {
        resolved.unwrap_or(R607BN_4F8610_MISSING)
    }
}

/// Return value of the switch: cases 0..4 return a2 (or -1 for the sentinel
/// handle), case 5 returns a2 directly, everything else returns -1.
pub fn r607bn_4f8610_return_value(case: u32, handle: i32) -> i32 {
    if case <= 4 {
        if handle == -1 {
            -1
        } else {
            handle
        }
    } else if case == 5 {
        handle
    } else {
        -1
    }
}

pub const R607BN_4F8610_DUMP_SLOTS: [[u32; 172]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
];

// ---------------------------------------------------------------------------
// 0x0043CBA0 sub_43CBA0 -- build 32 car-slot records at 0x65A9F0 (800 B stride)
// ---------------------------------------------------------------------------
pub const R607BN_43CBA0_TABLE_ADDR: u32 = 0x0066_0DF0;
pub const R607BN_43CBA0_RECORD_BASE: u32 = 0x0065_A9F0;
pub const R607BN_43CBA0_RECORD_STRIDE: u32 = 800;
pub const R607BN_43CBA0_RACER_PTR: u32 = 0x0066_1D98;
pub const R607BN_43CBA0_RECORD_DWORDS: usize = 100;
/// `dword_661B88[0]` == racer_by_slot[0] == 0x661D98 in the six populated dumps.
pub const R607BN_43CBA0_RACER_PTR_GLOBAL: u32 = 0x0066_1B88;
pub const R607BN_43CBA0_RACER_PTR_VALUE: u32 = 0x0066_1D98;
/// Floats copied from racer+8/+12/+16 into record+20/+24/+28 (record 1 dump).
pub const R607BN_43CBA0_RACER_POS: [u32; 3] = [0xC2A1C493, 0x4104D4AA, 0x428209E8];
/// 36 bytes copied from racer+52 into record+44 (record 1 dump).
pub const R607BN_43CBA0_RACER_COPY: [u32; 9] = [
    0xBF161377, 0x34C80000, 0xBF4F5E14, 0x3DD14000, 0x3F7DF200, 0xBD977000, 0x3F4DB800, 0xBE013000,
    0xBF14E200,
];
pub const R607BN_43CBA0_DEFAULT_40: u32 = 0xC040_0000;
pub const R607BN_43CBA0_DEFAULT_200: u32 = 0xFFFF_FFFF;
pub const R607BN_43CBA0_DEFAULT_212: u32 = 0x4020_0000;
pub const R607BN_43CBA0_FLIP_INDEX: u32 = 16;
pub const R607BN_43CBA0_FLIP_WORD: usize = 83; // +332
pub const R607BN_43CBA0_FLIP_BASE: u32 = 4;
pub const R607BN_43CBA0_FLIP_VALUE: u32 = 5;

/// Base record initialised before the per-slot `switch (i)` for i=1..24.
/// i=15 and i=20 take the switch `default: continue;` and only keep this base.
/// i=25..31 are skipped in these dumps because `dword_681DD4[0] == 0`.
pub fn r607bn_43cba0_base_record(index: u32) -> Option<[u32; 100]> {
    if !(1..=24).contains(&index) {
        return None;
    }
    let mut rec = [0u32; 100];
    rec[0] = index;
    rec[1] = R607BN_43CBA0_RACER_PTR;
    rec[2] = R607BN_43CBA0_RACER_PTR;
    rec[5..8].copy_from_slice(&R607BN_43CBA0_RACER_POS);
    rec[10] = R607BN_43CBA0_DEFAULT_40;
    rec[11..20].copy_from_slice(&R607BN_43CBA0_RACER_COPY);
    rec[50] = R607BN_43CBA0_DEFAULT_200;
    rec[53] = R607BN_43CBA0_DEFAULT_212;
    Some(rec)
}

/// Apply the per-index switch words/bytes (`flipped` = dword_7C4CF0 != 0).
pub fn r607bn_43cba0_record(index: u32, flipped: bool) -> Option<[u32; 100]> {
    let mut rec = r607bn_43cba0_base_record(index)?;
    for &(case, off, value) in &R607BN_43CBA0_SWITCH_WORDS {
        if case as u32 == index {
            rec[(off / 4) as usize] = value;
        }
    }
    for &(case, off, value) in &R607BN_43CBA0_SWITCH_BYTES {
        if case as u32 == index {
            let word = &mut rec[(off / 4) as usize];
            let shift = 8 * (off % 4);
            *word = (*word & !(0xFFu32 << shift)) | ((value as u32) << shift);
        }
    }
    if index == R607BN_43CBA0_FLIP_INDEX && flipped {
        rec[R607BN_43CBA0_FLIP_WORD] = R607BN_43CBA0_FLIP_VALUE;
    }
    Some(rec)
}

pub fn r607bn_43cba0_record_bytes(rec: &[u32; 100]) -> [u8; 400] {
    let mut out = [0u8; 400];
    for (i, word) in rec.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    out
}

pub const R607BN_43CBA0_SWITCH_WORDS: [(u8, u16, u32); 193] = [
    (1, 80, 0x00000000),
    (1, 204, 0x00000002),
    (1, 212, 0x3FC00000),
    (1, 224, 0x00000001),
    (1, 228, 0x00000000),
    (1, 236, 0xBE99999A),
    (1, 240, 0x3ECCCCCD),
    (1, 244, 0xC0000000),
    (1, 248, 0x00000000),
    (2, 80, 0x00000000),
    (2, 204, 0x00000002),
    (2, 208, 0x00000000),
    (2, 212, 0x3FC00000),
    (2, 224, 0x00000002),
    (2, 228, 0x00000000),
    (2, 236, 0x00000000),
    (2, 240, 0x3F000000),
    (2, 244, 0x3F400000),
    (3, 80, 0x3D23D70A),
    (3, 204, 0x00000001),
    (3, 208, 0x00000001),
    (3, 224, 0x00000000),
    (3, 228, 0x00000001),
    (3, 236, 0x00000000),
    (3, 240, 0x3FB9999A),
    (3, 244, 0xC0900000),
    (3, 252, 0x3E800000),
    (3, 256, 0x3E4CCCCD),
    (4, 80, 0x3CF5C28F),
    (4, 204, 0x00000001),
    (4, 208, 0x00000001),
    (4, 224, 0x00000000),
    (4, 228, 0x00000001),
    (4, 236, 0x00000000),
    (4, 240, 0x3FA66666),
    (4, 244, 0xC0500000),
    (4, 252, 0x3E800000),
    (4, 256, 0x00000000),
    (5, 80, 0x3D6147AE),
    (5, 204, 0x00000001),
    (5, 208, 0x00000001),
    (5, 224, 0x00000000),
    (5, 228, 0x00000001),
    (5, 236, 0x00000000),
    (5, 240, 0x3FE66666),
    (5, 244, 0xC0A66666),
    (5, 252, 0x3E800000),
    (5, 256, 0x3E4CCCCD),
    (6, 80, 0x00000000),
    (6, 204, 0x00000001),
    (6, 208, 0x00000001),
    (6, 224, 0x00000000),
    (6, 228, 0x00000001),
    (6, 236, 0x00000000),
    (6, 240, 0x00000000),
    (6, 244, 0xC04CCCCD),
    (6, 252, 0x3E800000),
    (6, 256, 0x3E4CCCCD),
    (7, 80, 0x00000000),
    (7, 204, 0x00000001),
    (7, 208, 0x00000001),
    (7, 224, 0x00000000),
    (7, 228, 0x00000001),
    (7, 260, 0x4099999A),
    (7, 264, 0x3FCCCCCD),
    (7, 268, 0x4099999A),
    (7, 272, 0x3A83126F),
    (7, 276, 0xFFFFFFFF),
    (7, 280, 0x00000000),
    (7, 284, 0x00000000),
    (8, 80, 0x00000000),
    (8, 204, 0x00000000),
    (8, 208, 0x00000001),
    (8, 224, 0x00000000),
    (8, 228, 0x00000000),
    (8, 292, 0x40C00000),
    (8, 312, 0x00000000),
    (8, 316, 0x3E4CCCCD),
    (8, 320, 0x00000001),
    (8, 324, 0x00000001),
    (9, 80, 0x00000000),
    (9, 204, 0x00000001),
    (9, 208, 0x00000001),
    (9, 224, 0x00000000),
    (9, 228, 0x00000001),
    (10, 80, 0x3C23D70A),
    (10, 204, 0x00000000),
    (10, 224, 0x00000001),
    (10, 228, 0x00000001),
    (10, 236, 0x40000000),
    (10, 240, 0x3ED58106),
    (10, 244, 0xC019999A),
    (10, 352, 0x3E0B4396),
    (11, 80, 0x3E2E147B),
    (11, 204, 0x00000001),
    (11, 224, 0x00000000),
    (11, 228, 0x00000001),
    (11, 236, 0x00000000),
    (11, 240, 0x40000000),
    (11, 244, 0x3F19999A),
    (11, 352, 0x00000000),
    (12, 80, 0x3C54FDF4),
    (12, 204, 0x00000001),
    (12, 224, 0x00000000),
    (12, 228, 0x00000001),
    (12, 236, 0xC0200000),
    (12, 240, 0x3FA978D5),
    (12, 244, 0xC0200000),
    (12, 352, 0x00000000),
    (13, 80, 0x3C54FDF4),
    (13, 204, 0x00000001),
    (13, 224, 0x00000000),
    (13, 228, 0x00000001),
    (13, 236, 0xC0200000),
    (13, 240, 0x3FA978D5),
    (13, 244, 0x40200000),
    (13, 352, 0x00000000),
    (14, 80, 0x00000000),
    (14, 204, 0x00000000),
    (14, 208, 0x00000001),
    (14, 224, 0x00000000),
    (14, 228, 0x00000001),
    (14, 320, 0x00000001),
    (14, 324, 0x00000001),
    (14, 344, 0x3FC00000),
    (14, 348, 0x3BA3D70A),
    (16, 80, 0x00000000),
    (16, 204, 0x00000000),
    (16, 224, 0x00000000),
    (16, 228, 0x00000000),
    (16, 328, 0x00000000),
    (16, 332, 0x00000004),
    (16, 336, 0xFFFFFFFF),
    (16, 340, 0x00000000),
    (17, 80, 0x00000000),
    (17, 204, 0x00000001),
    (17, 208, 0x00000001),
    (17, 224, 0x00000000),
    (17, 228, 0x00000000),
    (17, 328, 0x00000000),
    (17, 332, 0x00000000),
    (17, 336, 0xFFFFFFFF),
    (17, 340, 0x00000000),
    (18, 80, 0x00000000),
    (18, 204, 0x00000000),
    (18, 208, 0x00000001),
    (18, 224, 0x00000000),
    (18, 228, 0x00000000),
    (18, 320, 0x00000001),
    (19, 80, 0x00000000),
    (19, 204, 0x00000000),
    (19, 208, 0x00000001),
    (19, 224, 0x00000000),
    (19, 228, 0x00000000),
    (19, 356, 0x00000000),
    (19, 360, 0x3C23D70A),
    (19, 364, 0x00000000),
    (19, 368, 0x00000000),
    (21, 80, 0x3A280000),
    (21, 204, 0x00000001),
    (21, 208, 0x00000001),
    (21, 224, 0x00000000),
    (21, 228, 0x00000001),
    (22, 80, 0x3A280000),
    (22, 204, 0x00000001),
    (22, 208, 0x00000001),
    (22, 224, 0x00000000),
    (22, 228, 0x00000001),
    (22, 236, 0x00000000),
    (22, 240, 0x40400000),
    (22, 244, 0xC1200000),
    (23, 80, 0x00000000),
    (23, 204, 0x00000001),
    (23, 208, 0x00000001),
    (23, 212, 0x40400000),
    (23, 224, 0x00000000),
    (23, 228, 0x00000001),
    (23, 260, 0x40900000),
    (23, 264, 0x3FC00000),
    (23, 268, 0x40900000),
    (23, 280, 0x00000000),
    (23, 284, 0x00000000),
    (23, 288, 0x00000000),
    (24, 80, 0x3CF5C28F),
    (24, 204, 0x00000001),
    (24, 208, 0x00000001),
    (24, 224, 0x00000000),
    (24, 228, 0x00000001),
    (24, 260, 0x4099999A),
    (24, 264, 0x3FCCCCCD),
    (24, 268, 0x4099999A),
    (24, 280, 0x00000000),
    (24, 284, 0x00000000),
];
pub const R607BN_43CBA0_SWITCH_BYTES: [(u8, u8, u8); 55] = [
    (1, 105, 1),
    (2, 105, 1),
    (3, 92, 1),
    (3, 93, 1),
    (3, 94, 1),
    (3, 95, 1),
    (3, 99, 1),
    (3, 100, 1),
    (3, 101, 1),
    (3, 105, 1),
    (3, 109, 1),
    (3, 112, 1),
    (4, 91, 1),
    (4, 93, 1),
    (4, 94, 1),
    (4, 105, 1),
    (4, 109, 1),
    (4, 112, 1),
    (5, 91, 1),
    (5, 92, 1),
    (5, 94, 1),
    (5, 105, 1),
    (5, 109, 1),
    (5, 112, 1),
    (6, 91, 1),
    (6, 92, 1),
    (6, 93, 1),
    (6, 105, 1),
    (6, 109, 1),
    (6, 112, 1),
    (7, 99, 1),
    (7, 100, 1),
    (7, 101, 1),
    (7, 105, 1),
    (11, 91, 1),
    (11, 95, 1),
    (11, 100, 1),
    (11, 101, 1),
    (11, 105, 1),
    (12, 95, 1),
    (12, 99, 1),
    (12, 101, 1),
    (12, 105, 1),
    (13, 95, 1),
    (13, 99, 1),
    (13, 100, 1),
    (13, 105, 1),
    (16, 91, 1),
    (16, 92, 1),
    (16, 93, 1),
    (16, 94, 1),
    (24, 91, 1),
    (24, 92, 1),
    (24, 93, 1),
    (24, 94, 1),
];

pub const R607BN_43CBA0_TABLE: [[u32; 64]; 7] = [
    [
        0x00000000, 0x00000000, 0x0065AD10, 0x00000000, 0x0065B030, 0x00000000, 0x0065B350,
        0x00000000, 0x0065B670, 0x00000000, 0x0065B990, 0x00000000, 0x0065BCB0, 0x00000000,
        0x0065BFD0, 0x00000000, 0x0065C2F0, 0x00000000, 0x0065C610, 0x00000000, 0x0065C930,
        0x00000000, 0x0065CC50, 0x00000000, 0x0065CF70, 0x00000000, 0x0065D290, 0x00000000,
        0x0065D5B0, 0x00000000, 0x0065D8D0, 0x00000000, 0x0065DBF0, 0x00000000, 0x0065DF10,
        0x00000000, 0x0065E230, 0x00000000, 0x0065E550, 0x00000000, 0x0065E870, 0x00000000,
        0x0065EB90, 0x00000000, 0x0065EEB0, 0x00000000, 0x0065F1D0, 0x00000000, 0x0065F4F0,
        0x00000000, 0x0065F810, 0x00000000, 0x0065FB30, 0x00000000, 0x0065FE50, 0x00000000,
        0x00660170, 0x00000000, 0x00660490, 0x00000000, 0x006607B0, 0x00000000, 0x00660AD0,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x0065AD10, 0x00000000, 0x0065B030, 0x00000000, 0x0065B350,
        0x00000000, 0x0065B670, 0x00000000, 0x0065B990, 0x00000000, 0x0065BCB0, 0x00000000,
        0x0065BFD0, 0x00000000, 0x0065C2F0, 0x00000000, 0x0065C610, 0x00000000, 0x0065C930,
        0x00000000, 0x0065CC50, 0x00000000, 0x0065CF70, 0x00000000, 0x0065D290, 0x00000000,
        0x0065D5B0, 0x00000000, 0x0065D8D0, 0x00000000, 0x0065DBF0, 0x00000000, 0x0065DF10,
        0x00000000, 0x0065E230, 0x00000000, 0x0065E550, 0x00000000, 0x0065E870, 0x00000000,
        0x0065EB90, 0x00000000, 0x0065EEB0, 0x00000000, 0x0065F1D0, 0x00000000, 0x0065F4F0,
        0x00000000, 0x0065F810, 0x00000000, 0x0065FB30, 0x00000000, 0x0065FE50, 0x00000000,
        0x00660170, 0x00000000, 0x00660490, 0x00000000, 0x006607B0, 0x00000000, 0x00660AD0,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x0065AD10, 0x00000000, 0x0065B030, 0x00000000, 0x0065B350,
        0x00000000, 0x0065B670, 0x00000000, 0x0065B990, 0x00000000, 0x0065BCB0, 0x00000000,
        0x0065BFD0, 0x00000000, 0x0065C2F0, 0x00000000, 0x0065C610, 0x00000000, 0x0065C930,
        0x00000000, 0x0065CC50, 0x00000000, 0x0065CF70, 0x00000000, 0x0065D290, 0x00000000,
        0x0065D5B0, 0x00000000, 0x0065D8D0, 0x00000000, 0x0065DBF0, 0x00000000, 0x0065DF10,
        0x00000000, 0x0065E230, 0x00000000, 0x0065E550, 0x00000000, 0x0065E870, 0x00000000,
        0x0065EB90, 0x00000000, 0x0065EEB0, 0x00000000, 0x0065F1D0, 0x00000000, 0x0065F4F0,
        0x00000000, 0x0065F810, 0x00000000, 0x0065FB30, 0x00000000, 0x0065FE50, 0x00000000,
        0x00660170, 0x00000000, 0x00660490, 0x00000000, 0x006607B0, 0x00000000, 0x00660AD0,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x0065AD10, 0x00000000, 0x0065B030, 0x00000000, 0x0065B350,
        0x00000000, 0x0065B670, 0x00000000, 0x0065B990, 0x00000000, 0x0065BCB0, 0x00000000,
        0x0065BFD0, 0x00000000, 0x0065C2F0, 0x00000000, 0x0065C610, 0x00000000, 0x0065C930,
        0x00000000, 0x0065CC50, 0x00000000, 0x0065CF70, 0x00000000, 0x0065D290, 0x00000000,
        0x0065D5B0, 0x00000000, 0x0065D8D0, 0x00000000, 0x0065DBF0, 0x00000000, 0x0065DF10,
        0x00000000, 0x0065E230, 0x00000000, 0x0065E550, 0x00000000, 0x0065E870, 0x00000000,
        0x0065EB90, 0x00000000, 0x0065EEB0, 0x00000000, 0x0065F1D0, 0x00000000, 0x0065F4F0,
        0x00000000, 0x0065F810, 0x00000000, 0x0065FB30, 0x00000000, 0x0065FE50, 0x00000000,
        0x00660170, 0x00000000, 0x00660490, 0x00000000, 0x006607B0, 0x00000000, 0x00660AD0,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x0065AD10, 0x00000000, 0x0065B030, 0x00000000, 0x0065B350,
        0x00000000, 0x0065B670, 0x00000000, 0x0065B990, 0x00000000, 0x0065BCB0, 0x00000000,
        0x0065BFD0, 0x00000000, 0x0065C2F0, 0x00000000, 0x0065C610, 0x00000000, 0x0065C930,
        0x00000000, 0x0065CC50, 0x00000000, 0x0065CF70, 0x00000000, 0x0065D290, 0x00000000,
        0x0065D5B0, 0x00000000, 0x0065D8D0, 0x00000000, 0x0065DBF0, 0x00000000, 0x0065DF10,
        0x00000000, 0x0065E230, 0x00000000, 0x0065E550, 0x00000000, 0x0065E870, 0x00000000,
        0x0065EB90, 0x00000000, 0x0065EEB0, 0x00000000, 0x0065F1D0, 0x00000000, 0x0065F4F0,
        0x00000000, 0x0065F810, 0x00000000, 0x0065FB30, 0x00000000, 0x0065FE50, 0x00000000,
        0x00660170, 0x00000000, 0x00660490, 0x00000000, 0x006607B0, 0x00000000, 0x00660AD0,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x0065AD10, 0x00000000, 0x0065B030, 0x00000000, 0x0065B350,
        0x00000000, 0x0065B670, 0x00000000, 0x0065B990, 0x00000000, 0x0065BCB0, 0x00000000,
        0x0065BFD0, 0x00000000, 0x0065C2F0, 0x00000000, 0x0065C610, 0x00000000, 0x0065C930,
        0x00000000, 0x0065CC50, 0x00000000, 0x0065CF70, 0x00000000, 0x0065D290, 0x00000000,
        0x0065D5B0, 0x00000000, 0x0065D8D0, 0x00000000, 0x0065DBF0, 0x00000000, 0x0065DF10,
        0x00000000, 0x0065E230, 0x00000000, 0x0065E550, 0x00000000, 0x0065E870, 0x00000000,
        0x0065EB90, 0x00000000, 0x0065EEB0, 0x00000000, 0x0065F1D0, 0x00000000, 0x0065F4F0,
        0x00000000, 0x0065F810, 0x00000000, 0x0065FB30, 0x00000000, 0x0065FE50, 0x00000000,
        0x00660170, 0x00000000, 0x00660490, 0x00000000, 0x006607B0, 0x00000000, 0x00660AD0,
        0x00000000,
    ],
];

pub const R607BN_43CBA0_RECORD_FNV: [[u64; 32]; 7] = [
    [
        0x2C1B93DAAFB34265,
        0x781CE7AC06800D7B,
        0xAD86097801EE5C86,
        0xB439B2FA563191AF,
        0xB8A505417776F25A,
        0x8AA6C7E3B0A03EF5,
        0xB9763ADDD6EEF52D,
        0x02C5854264414D92,
        0xB6918A7952DFEB14,
        0xEF80666C9CD1748A,
        0x36EA6234485ACD04,
        0xCBDBAE90FF1CB01E,
        0x8533A7CCE104FF60,
        0xDCAF7CE5578BC657,
        0xBAB801F8D11209B8,
        0x86FAF0F6E973728D,
        0x49622B120DF75663,
        0xE044C2A8F6FD63EF,
        0xAFB42D49267D6840,
        0x51A534148A0341CC,
        0x88584035CEF461A6,
        0xAAA01C1ED54D333C,
        0xE39DA45221918BC8,
        0xF5DA398B2B938C39,
        0x8AE555F651BB8F2F,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
    ],
    [
        0x2C1B93DAAFB34265,
        0x781CE7AC06800D7B,
        0xD17A26AB066AAD04,
        0xB439B2FA563191AF,
        0xB8A505417776F25A,
        0x8AA6C7E3B0A03EF5,
        0xB9763ADDD6EEF52D,
        0x02C5854264414D92,
        0xB6918A7952DFEB14,
        0xEF80666C9CD1748A,
        0x36EA6234485ACD04,
        0xCBDBAE90FF1CB01E,
        0x8533A7CCE104FF60,
        0xDCAF7CE5578BC657,
        0xBAB801F8D11209B8,
        0x86FAF0F6E973728D,
        0x0362A2B2E6177DE7,
        0xE044C2A8F6FD63EF,
        0xAFB42D49267D6840,
        0x51A534148A0341CC,
        0x88584035CEF461A6,
        0xAAA01C1ED54D333C,
        0xE39DA45221918BC8,
        0xF5DA398B2B938C39,
        0x8AE555F651BB8F2F,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
    ],
    [
        0x2C1B93DAAFB34265,
        0x781CE7AC06800D7B,
        0xE60C457CC3CEE020,
        0xB439B2FA563191AF,
        0xB8A505417776F25A,
        0x8AA6C7E3B0A03EF5,
        0xB9763ADDD6EEF52D,
        0x02C5854264414D92,
        0xB6918A7952DFEB14,
        0xEF80666C9CD1748A,
        0x36EA6234485ACD04,
        0xCBDBAE90FF1CB01E,
        0x8533A7CCE104FF60,
        0xDCAF7CE5578BC657,
        0xBAB801F8D11209B8,
        0x86FAF0F6E973728D,
        0x899AAFD9E5194667,
        0xE044C2A8F6FD63EF,
        0xAFB42D49267D6840,
        0x51A534148A0341CC,
        0x88584035CEF461A6,
        0xAAA01C1ED54D333C,
        0xE39DA45221918BC8,
        0xF5DA398B2B938C39,
        0x8AE555F651BB8F2F,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
    ],
    [
        0x2C1B93DAAFB34265,
        0x781CE7AC06800D7B,
        0xCE3A9F84FB7C9397,
        0xB439B2FA563191AF,
        0xB8A505417776F25A,
        0x8AA6C7E3B0A03EF5,
        0xB9763ADDD6EEF52D,
        0x02C5854264414D92,
        0xB6918A7952DFEB14,
        0xEF80666C9CD1748A,
        0x36EA6234485ACD04,
        0xCBDBAE90FF1CB01E,
        0x8533A7CCE104FF60,
        0xDCAF7CE5578BC657,
        0xBAB801F8D11209B8,
        0x86FAF0F6E973728D,
        0x6D84519B10111397,
        0xE044C2A8F6FD63EF,
        0xAFB42D49267D6840,
        0x51A534148A0341CC,
        0x88584035CEF461A6,
        0xAAA01C1ED54D333C,
        0xE39DA45221918BC8,
        0xF5DA398B2B938C39,
        0x8AE555F651BB8F2F,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
    ],
    [
        0x2C1B93DAAFB34265,
        0x781CE7AC06800D7B,
        0xB19A955B47E76721,
        0xB439B2FA563191AF,
        0xB8A505417776F25A,
        0x8AA6C7E3B0A03EF5,
        0xB9763ADDD6EEF52D,
        0x02C5854264414D92,
        0xB6918A7952DFEB14,
        0xEF80666C9CD1748A,
        0x36EA6234485ACD04,
        0xCBDBAE90FF1CB01E,
        0x8533A7CCE104FF60,
        0xDCAF7CE5578BC657,
        0xBAB801F8D11209B8,
        0x86FAF0F6E973728D,
        0x0362A2B2E6177DE7,
        0xE044C2A8F6FD63EF,
        0xAFB42D49267D6840,
        0x51A534148A0341CC,
        0x88584035CEF461A6,
        0xAAA01C1ED54D333C,
        0xE39DA45221918BC8,
        0xF5DA398B2B938C39,
        0x8AE555F651BB8F2F,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
    ],
    [
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
    ],
    [
        0x2C1B93DAAFB34265,
        0x781CE7AC06800D7B,
        0xFC17464E6DCC46C4,
        0xB439B2FA563191AF,
        0xB8A505417776F25A,
        0x8AA6C7E3B0A03EF5,
        0xB9763ADDD6EEF52D,
        0x02C5854264414D92,
        0xB6918A7952DFEB14,
        0xEF80666C9CD1748A,
        0x36EA6234485ACD04,
        0xCBDBAE90FF1CB01E,
        0x8533A7CCE104FF60,
        0xDCAF7CE5578BC657,
        0xBAB801F8D11209B8,
        0x86FAF0F6E973728D,
        0x1FDF5D00EFD712F7,
        0xE044C2A8F6FD63EF,
        0xAFB42D49267D6840,
        0x51A534148A0341CC,
        0x88584035CEF461A6,
        0xAAA01C1ED54D333C,
        0xE39DA45221918BC8,
        0xB40F98050570039C,
        0x8AE555F651BB8F2F,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
        0x2C1B93DAAFB34265,
    ],
];

pub const R607BN_43CBA0_GLOBALS: [[u32; 4]; 7] = [
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
];

pub const R607BN_43CBA0_REC1_PAIRFINAL_DUMP: [u32; 100] = [
    0x00000001, 0x00661D98, 0x00661D98, 0x00000000, 0x00000000, 0xC2A1C493, 0x4104D4AA, 0x428209E8,
    0x00000000, 0x00000000, 0xC0400000, 0xBF161377, 0x34C80000, 0xBF4F5E14, 0x3DD14000, 0x3F7DF200,
    0xBD977000, 0x3F4DB800, 0xBE013000, 0xBF14E200, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000100, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0xFFFFFFFF, 0x00000002, 0x00000000, 0x3FC00000, 0x00000000, 0x00000000,
    0x00000001, 0x00000000, 0x00000000, 0xBE99999A, 0x3ECCCCCD, 0xC0000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R607BN_43CBA0_REC2_PAIRFINAL_DUMP: [u32; 100] = [
    0x00000002, 0x00661D98, 0x00661D98, 0x00000000, 0x00000000, 0xC29F7EBF, 0x410A0E70, 0x428064D1,
    0x00000000, 0x00000000, 0xC0400000, 0xBF161377, 0x34C80000, 0xBF4F5E14, 0x3DD14000, 0x3F7DF200,
    0xBD977000, 0x3F4DB800, 0xBE013000, 0xBF14E200, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000100, 0x00000000, 0x00000000, 0x00000000, 0x00000429, 0x00000085,
    0xC2A1C493, 0x4102C579, 0x428209E8, 0x05DA7A85, 0x05DA7ACD, 0x05DA7B2D, 0x05DA7B39, 0x3DD14000,
    0x3F7DF200, 0xBD977000, 0x3F4DB800, 0xBE013000, 0xBF14E200, 0x0061173C, 0x05DA9118, 0x05DA8885,
    0x00000000, 0x00000000, 0xFFFFFFFF, 0x00000002, 0x00000000, 0x3FC00000, 0x00000000, 0x00000000,
    0x00000002, 0x00000000, 0x00000000, 0x00000000, 0x3F000000, 0x3F400000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R607BN_43CBA0_REC16_PAIRFINAL_DUMP: [u32; 100] = [
    0x00000010, 0x00661D98, 0x00661D98, 0x00000000, 0x00000000, 0xC2A7310E, 0x4115F1F0, 0x42860350,
    0xC02D8F67, 0x3F88EA2C, 0x3FFE59E7, 0xBF032554, 0xBC35FCE7, 0xBF5BCF8D, 0x3DBC87E4, 0x3F7E480A,
    0xBD8AD0CB, 0x3F5A8B76, 0xBDE916D9, 0xBF02033D, 0x00000000, 0x00000000, 0x01000000, 0x00010101,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000428, 0x00000085,
    0xC2A7310E, 0x4115F1F0, 0x42860350, 0x05DA7B39, 0x05DA7B2D, 0x05DA7995, 0x05DA78A5, 0x3DD1B000,
    0x3F7DF000, 0xBD978000, 0x3F4DEC00, 0xBE015800, 0xBF149800, 0x0061173C, 0x05DA90BD, 0x05DA880D,
    0x00010001, 0x00000000, 0xFFFFFFFF, 0x00000000, 0x00000000, 0x40200000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000001, 0x00000004, 0xFFFFFFFF, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R607BN_43CBA0_REC23_PAUSE_DUMP: [u32; 100] = [
    0x00000017, 0x00661D98, 0x00661D98, 0x00000000, 0x00000000, 0xC2A21A59, 0x41202AAC, 0x42719522,
    0x00000000, 0x00000000, 0xC0400000, 0x3F7FD507, 0x00000000, 0xBD144F16, 0x3C4D7FA3, 0x3F702665,
    0x3EB13DF3, 0x3D0B2062, 0xBEB15BB9, 0x3F6FFE14, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0000042A, 0x00000085,
    0xC2A21A59, 0x41202AAC, 0x42719522, 0x03397BA5, 0x03397B99, 0x03397A85, 0x03397A91, 0x3DD16000,
    0x3F7DF000, 0xBD980000, 0x3F4DB600, 0xBE016000, 0xBF14E200, 0x0061173C, 0x03399180, 0x03398915,
    0x00010001, 0x00000000, 0xFFFFFFFF, 0x00000001, 0x00000001, 0x40400000, 0x00000000, 0x00000000,
    0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x40900000, 0x3FC00000, 0x40900000, 0x00000000, 0x00000000, 0x00000000, 0x3DB22D0E,
    0x0000164C, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

// ---------------------------------------------------------------------------
// 0x00456000 sub_456000 -- four-material visibility / blend dispatch
// ---------------------------------------------------------------------------
/// f32 bit patterns of `flt_5B0830` (k) and `flt_5B0834` (b) in the 7 dumps.
pub const R607BN_456000_ROUTE_CALL124: u8 = 1;
pub const R607BN_456000_ROUTE_BLEND124: u8 = 2;
pub const R607BN_456000_ROUTE_CALL143: u8 = 4;
pub const R607BN_456000_ROUTE_BLEND143: u8 = 8;
pub const R607BN_456000_ROUTE_BLEND4: u8 = 16;
pub const R607BN_456000_ROUTE_RET_A3_8: u8 = 32;
pub const R607BN_456000_ROUTE_RET_RESULT: u8 = 64;
pub const R607BN_456000_ROUTE_RET_F: u8 = 128;

/// `1.0 / field8` (65535.0 for +-0), then `1 - r` if the reciprocal bits are
/// <= 1.0, else 0.  This is the value that is blended with k/b before the
/// temporary +8 store is restored.
pub fn r607bn_456000_fold(field8_bits: u32) -> f32 {
    let reciprocal = if field8_bits & 0x7FFF_FFFF != 0 {
        1.0f32 / f32::from_bits(field8_bits)
    } else {
        65535.0f32
    };
    if reciprocal.to_bits() <= 0x3F80_0000 {
        1.0 - reciprocal
    } else {
        0.0
    }
}

/// New temporary `+8` f32 bits: `k * fold + b`, with each operation rounded to
/// f32 exactly like the x87 `fstp dword` stores of the original.
pub fn r607bn_456000_weight(field8_bits: u32, k_bits: u32, b_bits: u32) -> u32 {
    let folded = r607bn_456000_fold(field8_bits);
    let out = f32::from_bits(k_bits) * folded + f32::from_bits(b_bits);
    out.to_bits()
}

/// Visibility bytes in decompiler order `[a1+20, a2+20, a4+20, a3+20]`.
/// Returns the operation bitmask chosen by the nested branch tree.
pub fn r607bn_456000_route(vis: [u8; 4]) -> u8 {
    let [a, b, d, c] = vis;
    if (a & b & d & c) != 0 {
        return R607BN_456000_ROUTE_RET_RESULT;
    }
    if (a | b | d | c) == 0 {
        return R607BN_456000_ROUTE_BLEND4 | R607BN_456000_ROUTE_RET_A3_8;
    }
    let mut ops = 0u8;
    if (a & b & d) == 0 {
        if (a | b | d) != 0 {
            ops |= R607BN_456000_ROUTE_CALL124;
        } else {
            ops |= R607BN_456000_ROUTE_BLEND124;
        }
        if (a & d & c) == 0 {
            if (a | d | c) != 0 {
                return ops | R607BN_456000_ROUTE_CALL143 | R607BN_456000_ROUTE_RET_F;
            }
            return ops | R607BN_456000_ROUTE_BLEND143 | R607BN_456000_ROUTE_RET_A3_8;
        }
        return ops | R607BN_456000_ROUTE_RET_RESULT;
    }
    R607BN_456000_ROUTE_CALL143 | R607BN_456000_ROUTE_RET_F
}

pub const R607BN_456000_FADE: [[u32; 2]; 7] = [
    [0x3F4CCCCD, 0x3E4CCCCD],
    [0x3F4CCCCD, 0x3E4CCCCD],
    [0x3E4CCCCD, 0x00000000],
    [0x3F4CCCCD, 0x3E4CCCCD],
    [0x3F4CCCCD, 0x3E4CCCCD],
    [0x3F800000, 0x00000000],
    [0x3F800000, 0x00000000],
];
pub const R607BN_456000_WEIGHT_INPUTS: [u32; 6] = [
    0x00000000, 0x3F000000, 0x3F800000, 0x40000000, 0x40800000, 0x41000000,
];
pub const R607BN_456000_WEIGHT_OUT: [[u32; 6]; 7] = [
    [
        0x3E4CCCCD, 0x3E4CCCCD, 0x3E4CCCCD, 0x3F19999A, 0x3F4CCCCD, 0x3F666666,
    ],
    [
        0x3E4CCCCD, 0x3E4CCCCD, 0x3E4CCCCD, 0x3F19999A, 0x3F4CCCCD, 0x3F666666,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x3DCCCCCD, 0x3E19999A, 0x3E333333,
    ],
    [
        0x3E4CCCCD, 0x3E4CCCCD, 0x3E4CCCCD, 0x3F19999A, 0x3F4CCCCD, 0x3F666666,
    ],
    [
        0x3E4CCCCD, 0x3E4CCCCD, 0x3E4CCCCD, 0x3F19999A, 0x3F4CCCCD, 0x3F666666,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x3F000000, 0x3F400000, 0x3F600000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x3F000000, 0x3F400000, 0x3F600000,
    ],
];

/// Index = a1*8 + a2*4 + a4*2 + a3 (visibility bytes), value = route mask.
pub const R607BN_456000_ROUTE_TABLE: [u8; 16] = [
    48, 134, 133, 133, 41, 133, 133, 133, 133, 133, 133, 65, 133, 133, 132, 64,
];

// ---------------------------------------------------------------------------
// 0x004D6080 sub_4D6080 -- four HUD percentage bars (0/1/2 layout switch)
// ---------------------------------------------------------------------------
pub const R607BN_4D6080_HUD_STATE: u32 = 0x007C_3D68;
pub const R607BN_4D6080_SCALE: u32 = 0x42C8_0000; // 100.0
pub const R607BN_4D6080_AVG: u32 = 0x3E80_0000; // 0.25
pub const R607BN_4D6080_BAR_LOW: u32 = 0xFF68_6274; // -9936268
pub const R607BN_4D6080_BAR_MID: u32 = 0xFFB3_5600; // -5024256
pub const R607BN_4D6080_BAR_HIGH: u32 = 0xFFB3_0000; // -5046272
pub const R607BN_4D6080_TEXT_LOW: u32 = 0xFF9C_9C9C; // -6513508
pub const R607BN_4D6080_TEXT_MID: u32 = 0xFFFF_7B00; // -34048
pub const R607BN_4D6080_TEXT_HIGH: u32 = 0xFFFF_0000; // -65536

/// `(int)(value * scale)`, capped at 100 from above (negatives pass through).
pub fn r607bn_4d6080_percent(value: f32, scale: f32) -> i32 {
    let v = (value * scale) as i32;
    if v >= 100 {
        100
    } else {
        v
    }
}

/// `(int)((v0+v1+v2+v3) * avg * scale)`, capped at 100.
pub fn r607bn_4d6080_avg_percent(values: [f32; 4], avg: f32, scale: f32) -> i32 {
    let sum = ((values[0] + values[1]) + values[2]) + values[3];
    r607bn_4d6080_percent(sum * avg, scale)
}

/// Case-1 bar fill colour (`v89` in the decompilation).
pub fn r607bn_4d6080_bar_color(pct: i32) -> u32 {
    if pct < 67 {
        if pct >= 33 {
            R607BN_4D6080_BAR_MID
        } else {
            R607BN_4D6080_BAR_LOW
        }
    } else {
        R607BN_4D6080_BAR_HIGH
    }
}

/// Case-0/2 text colour (`dword_5C09A0` in the decompilation).
pub fn r607bn_4d6080_text_color(pct: i32) -> u32 {
    if pct < 67 {
        if pct >= 33 {
            R607BN_4D6080_TEXT_MID
        } else {
            R607BN_4D6080_TEXT_LOW
        }
    } else {
        R607BN_4D6080_TEXT_HIGH
    }
}

pub const R607BN_4D6080_CONSTS: [[u32; 21]; 7] = [
    [
        0x3F000000, 0x42C80000, 0x3E800000, 0x41C00000, 0x40C00000, 0x40800000, 0x42DC0000,
        0x3C23D70A, 0x402CCCCD, 0x40100000, 0x42900000, 0x41D80000, 0x40900000, 0x40900000,
        0x000010DC, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000870,
    ],
    [
        0x3F000000, 0x42C80000, 0x3E800000, 0x41C00000, 0x40C00000, 0x40800000, 0x42DC0000,
        0x3C23D70A, 0x402CCCCD, 0x40100000, 0x42900000, 0x41D80000, 0x40900000, 0x40900000,
        0x000010DC, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000870,
    ],
    [
        0x3F000000, 0x42C80000, 0x3E800000, 0x41C00000, 0x40C00000, 0x40800000, 0x42DC0000,
        0x3C23D70A, 0x402CCCCD, 0x40100000, 0x42900000, 0x41D80000, 0x40900000, 0x40900000,
        0x000010DC, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000870,
    ],
    [
        0x3F000000, 0x42C80000, 0x3E800000, 0x41C00000, 0x40C00000, 0x40800000, 0x42DC0000,
        0x3C23D70A, 0x402CCCCD, 0x40100000, 0x42900000, 0x41D80000, 0x40900000, 0x40900000,
        0x000010DC, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000870,
    ],
    [
        0x3F000000, 0x42C80000, 0x3E800000, 0x41C00000, 0x40C00000, 0x40800000, 0x42DC0000,
        0x3C23D70A, 0x402CCCCD, 0x40100000, 0x42900000, 0x41D80000, 0x40900000, 0x40900000,
        0x000010DC, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000870,
    ],
    [
        0x3F000000, 0x42C80000, 0x3E800000, 0x41C00000, 0x40C00000, 0x40800000, 0x42DC0000,
        0x3C23D70A, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x000001E0,
    ],
    [
        0x3F000000, 0x42C80000, 0x3E800000, 0x41C00000, 0x40C00000, 0x40800000, 0x42DC0000,
        0x3C23D70A, 0x402CCCCD, 0x40100000, 0x42900000, 0x41D80000, 0x40900000, 0x40900000,
        0x000010DC, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000008, 0x00000870,
    ],
];
pub const R607BN_4D6080_HUD: [[[u32; 3]; 4]; 7] = [
    [
        [0x00000001, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x65726957, 0x00000000, 0x00000000],
    ],
    [
        [0x00000001, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x65726957, 0x00000000, 0x00000000],
    ],
    [
        [0x00000001, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x65726957, 0x00000000, 0x00000000],
    ],
    [
        [0x00000001, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x65726957, 0x00000000, 0x00000000],
    ],
    [
        [0x00000001, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x65726957, 0x00000000, 0x00000000],
    ],
    [
        [0x00000001, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x65726957, 0x00000000, 0x00000000],
    ],
    [
        [0x00000001, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x00000000, 0x00000001, 0x00000000],
        [0x65726957, 0x00000000, 0x00000000],
    ],
];
pub const R607BN_4D6080_STATS: [[u32; 12]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x004F4310, 0x00512D00,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x004F4310, 0x00512D00,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x004F4310, 0x00512D00,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x004F4310, 0x00512D00,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x004F4310, 0x00512D00,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x004F4310, 0x00512D00,
    ],
];
pub const R607BN_4D6080_PERCENT: [[i32; 4]; 7] = [
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
];

/// Observed 0x5BBD5C..0x5BBDDC: four 32-byte Rvx written by sub_4D6080 case 0's second
/// dword_9E7FEC call. Dumps 0..4 and 6 are identical; dialog (index 5) has zero x/y
/// and 0xFFFFFFFF colours (layout globals are zero there).
pub const R607BN_4D6080_QUAD: [[u32; 32]; 7] = [
    [
        0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF8010, 0x00000000, 0x3F130000,
        0x3F650000, 0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF0000, 0x00000000,
        0x3F1A0000, 0x3F650000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00, 0xFFFF0000,
        0x00000000, 0x3F1A0000, 0x3F680000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00,
        0xFFFF8010, 0x00000000, 0x3F130000, 0x3F680000,
    ],
    [
        0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF8010, 0x00000000, 0x3F130000,
        0x3F650000, 0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF0000, 0x00000000,
        0x3F1A0000, 0x3F650000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00, 0xFFFF0000,
        0x00000000, 0x3F1A0000, 0x3F680000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00,
        0xFFFF8010, 0x00000000, 0x3F130000, 0x3F680000,
    ],
    [
        0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF8010, 0x00000000, 0x3F130000,
        0x3F650000, 0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF0000, 0x00000000,
        0x3F1A0000, 0x3F650000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00, 0xFFFF0000,
        0x00000000, 0x3F1A0000, 0x3F680000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00,
        0xFFFF8010, 0x00000000, 0x3F130000, 0x3F680000,
    ],
    [
        0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF8010, 0x00000000, 0x3F130000,
        0x3F650000, 0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF0000, 0x00000000,
        0x3F1A0000, 0x3F650000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00, 0xFFFF0000,
        0x00000000, 0x3F1A0000, 0x3F680000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00,
        0xFFFF8010, 0x00000000, 0x3F130000, 0x3F680000,
    ],
    [
        0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF8010, 0x00000000, 0x3F130000,
        0x3F650000, 0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF0000, 0x00000000,
        0x3F1A0000, 0x3F650000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00, 0xFFFF0000,
        0x00000000, 0x3F1A0000, 0x3F680000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00,
        0xFFFF8010, 0x00000000, 0x3F130000, 0x3F680000,
    ],
    [
        0x00000000, 0x00000000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F130000,
        0x3F650000, 0x00000000, 0x00000000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000,
        0x3F1A0000, 0x3F650000, 0x00000000, 0x00000000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF,
        0x00000000, 0x3F1A0000, 0x3F680000, 0x00000000, 0x00000000, 0x37800080, 0x3F7FFF00,
        0xFFFFFFFF, 0x00000000, 0x3F130000, 0x3F680000,
    ],
    [
        0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF8010, 0x00000000, 0x3F130000,
        0x3F650000, 0x454ED000, 0x43924000, 0x37800080, 0x3F7FFF00, 0xFFFF0000, 0x00000000,
        0x3F1A0000, 0x3F650000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00, 0xFFFF0000,
        0x00000000, 0x3F1A0000, 0x3F680000, 0x454ED000, 0x439B4000, 0x37800080, 0x3F7FFF00,
        0xFFFF8010, 0x00000000, 0x3F130000, 0x3F680000,
    ],
];
/// dword_7CB40C (sub_4CEED0(5, 1)) rectangle: x0=0, y0=3282, x1=342, y1=3831 (6 dumps).
pub const R607BN_4D6080_ITEM_RECT: [u32; 4] = [0x00000000, 0x454D2000, 0x43AB0000, 0x456F7000];
pub const R607BN_4D6080_CASE0_ROW_H_BITS: u32 = 0x41900000; // 18.0
pub const R607BN_4D6080_CASE0_BAR_W_BITS: u32 = 0x43F78000; // 495.0
pub const R607BN_4D6080_CASE0_TEXT_H_BITS: u32 = 0x425C8000; // 55.125
pub const R607BN_4D6080_CASE0_FILL: u32 = 0xFFFF8010; // -32752
pub const R607BN_4D6080_CASE0_EDGE: u32 = 0xFFFF0000; // -65536

// ---------------------------------------------------------------------------
// 0x004B10B0 sub_4B10B0 -- scrolling list key-navigation state machine
// ---------------------------------------------------------------------------
/// Reuse the full pure state machine model already in
/// `retail_align_batch258` (ported from the same 0x4B10B0 decompilation).
pub use crate::retail_align_batch258::{sub_4b10b0_navigate, NavInput, NavResult, NavState};
pub const R607BN_4B10B0_POPUP_REMEMBERED: u32 = 0x0074_19E0;
pub const R607BN_4B10B0_LIST_STATES: u32 = 0x0072_66C8;

pub const R607BN_4B10B0_GLOBALS: [[u32; 3]; 7] = [
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
];
pub const R607BN_4B10B0_LIST_GLOBALS: [[u32; 8]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r607bn_code_pins_match_seven_dump_hashes() {
        assert_eq!(R607BN_552130_CODE, [0xA1, 0x54, 0x6D, 0x9E, 0x00, 0xC3]);
        assert_eq!(R607BN_57C5F0_CODE, [0x31, 0xC0, 0xC3]);
        assert_eq!(R607BN_546BB0_CODE, [0xC3]);
        assert_eq!(
            [
                R607BN_552130_SIZE,
                R607BN_57C5F0_SIZE,
                R607BN_546BB0_SIZE,
                R607BN_4F8610_SIZE,
                R607BN_43CBA0_SIZE,
                R607BN_456000_SIZE,
                R607BN_4D6080_SIZE,
                R607BN_4B10B0_SIZE,
            ],
            [6, 3, 1, 9314, 3922, 3063, 2916, 1951]
        );
        assert_eq!(
            r607bn_fnv1a64(&R607BN_552130_HEAD),
            R607BN_552130_HEAD_FNV1A64
        );
        assert_eq!(
            r607bn_fnv1a64(&R607BN_57C5F0_HEAD),
            R607BN_57C5F0_HEAD_FNV1A64
        );
        assert_eq!(
            r607bn_fnv1a64(&R607BN_546BB0_HEAD),
            R607BN_546BB0_HEAD_FNV1A64
        );
        assert_eq!(
            r607bn_fnv1a64(&R607BN_4F8610_HEAD),
            R607BN_4F8610_HEAD_FNV1A64
        );
        assert_eq!(
            r607bn_fnv1a64(&R607BN_43CBA0_HEAD),
            R607BN_43CBA0_HEAD_FNV1A64
        );
        assert_eq!(
            r607bn_fnv1a64(&R607BN_456000_HEAD),
            R607BN_456000_HEAD_FNV1A64
        );
        assert_eq!(
            r607bn_fnv1a64(&R607BN_4D6080_HEAD),
            R607BN_4D6080_HEAD_FNV1A64
        );
        assert_eq!(
            r607bn_fnv1a64(&R607BN_4B10B0_HEAD),
            R607BN_4B10B0_HEAD_FNV1A64
        );
        assert_eq!(R607BN_552130_SHA256.len(), 64);
        assert_eq!(R607BN_4F8610_HEAD.len(), 32);
        assert_eq!(R607BN_4B10B0_HEAD.len(), 32);
    }

    #[test]
    fn r607bn_552130_tick_matches_pairfinal_state_and_dumps() {
        assert_eq!(
            R607BN_552130_TICK,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        for d in 0..7 {
            assert_eq!(r607bn_552130(R607BN_552130_TICK[d]), R607BN_552130_TICK[d]);
            if d == 5 {
                assert_eq!(R607BN_552130_TICK_PLUS_ONE[d], R607BN_552130_TICK[d] + 3);
            } else {
                assert_eq!(R607BN_552130_TICK_PLUS_ONE[d], R607BN_552130_TICK[d] + 1);
            }
            assert_eq!(R607BN_552130_LAST_BASE[d], 0);
        }
        // pairfinal_state.json scalars["input.menu.tick_ms"] == 4066.
        assert_eq!(R607BN_552130_TICK[0], 4066);
        assert_eq!(R607BN_552130_CACHED_LAST[0], 2902);
        assert_eq!(R607BN_552130_GLOBAL_TICK, 0x009E_6D54);
    }

    #[test]
    fn r607bn_57c5f0_and_nullsub_1_match_dump_code_and_pointers() {
        for _ in 0..3 {
            assert_eq!(r607bn_57c5f0(), 0);
        }
        r607bn_nullsub_1();
        for d in 0..7 {
            assert_eq!(
                R607BN_546BB0_CALLBACKS[d],
                [R607BN_546BB0_EA, R607BN_546BB0_EA]
            );
            assert_eq!(R607BN_546BB0_CALLBACKS[d][0], 0x0054_6BB0);
        }
    }

    #[test]
    fn r607bn_4f8610_slots_and_return_paths_match_dumps() {
        let starts = [
            0x0082_5DE0u32,
            0x0082_5E94,
            0x0082_5F3C,
            0x0082_5F64,
            0x0082_606C,
        ];
        let ends = [
            0x0082_5E90u32,
            0x0082_5F38,
            0x0082_5F60,
            0x0082_6068,
            0x0082_608C,
        ];
        for case in 0..5u32 {
            assert_eq!(r607bn_4f8610_slot_start(case), Some(starts[case as usize]));
            assert_eq!(r607bn_4f8610_slot_end(case), Some(ends[case as usize]));
            assert_eq!(
                r607bn_4f8610_slot_count(case),
                Some(R607BN_4F8610_SLOT_COUNTS[case as usize])
            );
            assert_eq!(
                r607bn_4f8610_getproc_calls(case),
                Some(R607BN_4F8610_GETPROC_CALLS[case as usize])
            );
        }
        assert_eq!(r607bn_4f8610_slot_start(5), None);
        assert_eq!(r607bn_4f8610_slot_end(5), None);
        assert_eq!(r607bn_4f8610_slot_count(5), None);
        assert_eq!(r607bn_4f8610_getproc_calls(5), None);
        assert_eq!(R607BN_4F8610_SLOT_COUNTS.iter().sum::<usize>(), 172);
        assert_eq!(R607BN_4F8610_GETPROC_CALLS.iter().sum::<usize>(), 173);
        assert_eq!(R607BN_4F8610_GETPROC_CALLS[3], 67);
        assert_eq!(R607BN_4F8610_SLOT_COUNTS[3], 66);
        assert_eq!(
            R607BN_4F8610_DUP_SLOT,
            starts[3] + 4 * 18 // 0x825FAC
        );
        assert_eq!(R607BN_4F8610_DUP_CALLS, 2);
        assert_eq!(ends[4] + 4, starts[0] + 4 * 172);
        // 7 dumps x 172 slots are all zero: the DLL was never bound in these captures.
        let mut zero_count = 0usize;
        for d in 0..7 {
            for i in 0..172 {
                assert_eq!(R607BN_4F8610_DUMP_SLOTS[d][i], 0, "dump {d} slot {i}");
                zero_count += 1;
            }
        }
        assert_eq!(zero_count, 1204);
        // Slot value ladder and switch return value.
        assert_eq!(
            r607bn_4f8610_slot_value(-1, Some(0xDEAD_BEEF)),
            R607BN_4F8610_SENTINEL
        );
        assert_eq!(
            r607bn_4f8610_slot_value(0x1234_5678, None),
            R607BN_4F8610_MISSING
        );
        assert_eq!(
            r607bn_4f8610_slot_value(0x1234_5678, Some(0xCAFE_BABE)),
            0xCAFE_BABE
        );
        for case in 0..5 {
            assert_eq!(r607bn_4f8610_return_value(case, -1), -1);
            assert_eq!(r607bn_4f8610_return_value(case, 0x1234_5678), 0x1234_5678);
        }
        assert_eq!(r607bn_4f8610_return_value(5, 0x1234_5678), 0x1234_5678);
        assert_eq!(r607bn_4f8610_return_value(5, -1), -1);
        assert_eq!(r607bn_4f8610_return_value(6, 0x1234_5678), -1);
        assert_eq!(r607bn_4f8610_return_value(99, 0x1234_5678), -1);
    }

    #[test]
    fn r607bn_43cba0_records_match_six_dumps() {
        let zero = [0u8; 400];
        let zero_fnv = r607bn_fnv1a64(&zero);
        for d in 0..7 {
            assert_eq!(R607BN_43CBA0_GLOBALS[d], [0, 0, 0, 0]);
            for i in 0..32usize {
                assert_eq!(R607BN_43CBA0_TABLE[d][2 * i + 1], 0);
                let p = R607BN_43CBA0_TABLE[d][2 * i];
                if d == 5 || i == 0 {
                    assert_eq!(p, 0, "dump {d} index {i}");
                } else {
                    assert_eq!(
                        p,
                        R607BN_43CBA0_RECORD_BASE + R607BN_43CBA0_RECORD_STRIDE * i as u32,
                        "dump {d} index {i}"
                    );
                }
            }
        }
        // dialog capture: table and all 32 record images are zero (init not run).
        for i in 0..32 {
            assert_eq!(R607BN_43CBA0_RECORD_FNV[5][i], zero_fnv);
        }
        // The other six dumps: record 1 is an exact full-record match; every
        // untouched record matches by 400-byte FNV-1a; i=25..31 stay all zero.
        let rec1 = r607bn_43cba0_record(1, false).unwrap();
        assert_eq!(rec1, R607BN_43CBA0_REC1_PAIRFINAL_DUMP);
        for d in 0..7 {
            if d == 5 {
                continue;
            }
            for i in 1..32usize {
                if i == 2 || i == 16 || (d == 6 && i == 23) {
                    continue;
                }
                let expected = match r607bn_43cba0_record(i as u32, false) {
                    Some(rec) => r607bn_fnv1a64(&r607bn_43cba0_record_bytes(&rec)),
                    None => zero_fnv,
                };
                assert_eq!(
                    expected, R607BN_43CBA0_RECORD_FNV[d][i],
                    "dump {d} index {i}"
                );
            }
        }
        // i=15 and i=20 only have the base record (switch default).
        for i in [15u32, 20] {
            let rec = r607bn_43cba0_record(i, false).unwrap();
            assert_eq!(rec[0], i);
            assert_eq!(rec[10], R607BN_43CBA0_DEFAULT_40);
            assert_eq!(rec[50], R607BN_43CBA0_DEFAULT_200);
            assert_eq!(rec[53], R607BN_43CBA0_DEFAULT_212);
            assert_eq!(rec[20..30], [0u32; 10]);
            assert_eq!(rec[59..100], [0u32; 41]);
        }
        // Dirty records: the switch fields survive the later runtime updates.
        let rec2 = r607bn_43cba0_record(2, false).unwrap();
        for &(off, val) in &[
            (204u16, 2u32),
            (212, 0x3FC0_0000),
            (224, 2),
            (240, 0x3F00_0000),
            (244, 0x3F40_0000),
        ] {
            assert_eq!(rec2[(off / 4) as usize], val);
            assert_eq!(
                R607BN_43CBA0_REC2_PAIRFINAL_DUMP[(off / 4) as usize],
                val,
                "rec2 +{off}"
            );
        }
        assert_eq!((R607BN_43CBA0_REC2_PAIRFINAL_DUMP[26] >> 8) & 0xFF, 1);
        let rec16 = r607bn_43cba0_record(16, false).unwrap();
        assert_eq!(rec16[83], 4);
        assert_eq!(r607bn_43cba0_record(16, true).unwrap()[83], 5);
        assert_eq!(R607BN_43CBA0_REC16_PAIRFINAL_DUMP[83], 4);
        assert_eq!(R607BN_43CBA0_REC16_PAIRFINAL_DUMP[84], 0xFFFF_FFFF);
        assert_eq!(R607BN_43CBA0_REC16_PAIRFINAL_DUMP[82], 1); // runtime dirty (+328)
        assert_eq!(rec16[82], 0);
        assert_eq!(R607BN_43CBA0_REC16_PAIRFINAL_DUMP[22] >> 24, 1);
        assert_eq!(
            R607BN_43CBA0_REC16_PAIRFINAL_DUMP[23] & 0x00FF_FFFF,
            0x0001_0101
        );
        let rec23 = r607bn_43cba0_record(23, false).unwrap();
        for &(off, val) in &[
            (260u16, 0x4090_0000u32),
            (264, 0x3FC0_0000),
            (268, 0x4090_0000),
            (204, 1),
            (212, 0x4040_0000),
            (208, 1),
            (228, 1),
        ] {
            assert_eq!(rec23[(off / 4) as usize], val);
            assert_eq!(
                R607BN_43CBA0_REC23_PAUSE_DUMP[(off / 4) as usize],
                val,
                "rec23 +{off}"
            );
        }
        assert_eq!(R607BN_43CBA0_REC23_PAUSE_DUMP[71], 0x3DB2_2D0E);
        assert_eq!(R607BN_43CBA0_REC23_PAUSE_DUMP[72], 0x0000_164C);
        assert_eq!(rec23[71], 0);
        assert_eq!(rec23[72], 0);
        assert_eq!(R607BN_43CBA0_RACER_PTR_VALUE, 0x0066_1D98);
        assert_eq!(R607BN_43CBA0_RECORD_BASE, 0x0065_A9F0);
    }

    #[test]
    fn r607bn_456000_weights_and_routes_match_dump_constants() {
        assert_eq!(
            R607BN_456000_FADE,
            [
                [1061997773, 1045220557],
                [1061997773, 1045220557],
                [1045220557, 0],
                [1061997773, 1045220557],
                [1061997773, 1045220557],
                [1065353216, 0],
                [1065353216, 0],
            ]
        );
        assert_eq!(f32::from_bits(R607BN_456000_FADE[0][0]), 0.8);
        assert_eq!(f32::from_bits(R607BN_456000_FADE[0][1]), 0.2);
        assert_eq!(f32::from_bits(R607BN_456000_FADE[2][0]), 0.2);
        assert_eq!(f32::from_bits(R607BN_456000_FADE[5][0]), 1.0);
        for d in 0..7 {
            let [k, b] = R607BN_456000_FADE[d];
            for (i, &inp) in R607BN_456000_WEIGHT_INPUTS.iter().enumerate() {
                assert_eq!(
                    r607bn_456000_weight(inp, k, b),
                    R607BN_456000_WEIGHT_OUT[d][i],
                    "dump {d} input {i}"
                );
            }
        }
        // pairfinal 0.8/0.2: 4.0 -> 0.8, 2.0 -> 0.6, 0/0.5/1.0 -> 0.2.
        assert_eq!(
            r607bn_456000_weight(0x4080_0000, 0x3F4C_CCCD, 0x3E4C_CCCD),
            0x3F4C_CCCD
        );
        assert_eq!(
            r607bn_456000_weight(0x4000_0000, 0x3F4C_CCCD, 0x3E4C_CCCD),
            0x3F19_999A
        );
        assert_eq!(
            r607bn_456000_weight(0x0000_0000, 0x3F4C_CCCD, 0x3E4C_CCCD),
            0x3E4C_CCCD
        );
        assert_eq!(
            r607bn_456000_weight(0x3F80_0000, 0x3F4C_CCCD, 0x3E4C_CCCD),
            0x3E4C_CCCD
        );
        assert_eq!(
            r607bn_456000_weight(0x3F00_0000, 0x3F4C_CCCD, 0x3E4C_CCCD),
            0x3E4C_CCCD
        );
        for i in 0..16u8 {
            let vis = [(i >> 3) & 1, (i >> 2) & 1, (i >> 1) & 1, i & 1];
            assert_eq!(
                r607bn_456000_route(vis),
                R607BN_456000_ROUTE_TABLE[i as usize]
            );
        }
        assert_eq!(
            r607bn_456000_route([1, 1, 1, 1]),
            R607BN_456000_ROUTE_RET_RESULT
        );
        assert_eq!(
            r607bn_456000_route([0, 0, 0, 0]),
            R607BN_456000_ROUTE_BLEND4 | R607BN_456000_ROUTE_RET_A3_8
        );
        assert_eq!(
            r607bn_456000_route([1, 1, 1, 0]),
            R607BN_456000_ROUTE_CALL143 | R607BN_456000_ROUTE_RET_F
        );
        assert_eq!(
            r607bn_456000_route([0, 1, 0, 0]),
            R607BN_456000_ROUTE_CALL124
                | R607BN_456000_ROUTE_BLEND143
                | R607BN_456000_ROUTE_RET_A3_8
        );
    }

    /// Round 642 — `sub_456000` re-run with the **live** material quads walked
    /// out of every dump's material-node pool (node: +0 next, +4 word2 == 0,
    /// +6 flags == 4, +8..+20 four material pointers, +24 light pointer).
    /// Pools: pairfinal 1371, gstatecheck 1220, gstatecheck2 1220, inputlive
    /// 1369, inputlive2 1375, pause 309 nodes; dialog has no such pool.
    ///
    /// For each visited node the dumped 0x456000 body ran under Unicorn with
    /// EAX/EDX/ECX/EBX = the quad's p0/p1/p2/p3; 9E7FEC/9E8014/4584F0 were
    /// stubbed to record their arguments.  78 (dump x distinct raw `+20`
    /// visibility tuple) runs match `r607bn_456000_route` bit-for-bit — also
    /// for non-0/1 bytes (16, 10, 160, 192, 224, ...).  The temporary `+8`
    /// bits read at the stubs match `r607bn_456000_weight` for k/b = .8/.2,
    /// .2/0 and 1/0.  Retval: RET_F observed as the 0xA5A5 stub return,
    /// RET_A3_8 as `a3 + 8` bits, RET_RESULT as `low | (low & a3) << 8`.
    #[test]
    fn r642_456000_live_material_nodes_match_dump_oracle() {
        // (raw vis [a1+20, a2+20, a4+20, a3+20], route, ret low16, a3+8 low16)
        const LIVE_ROUTES: [([u8; 4], u8, u16, u16); 78] = [
            ([0, 0, 0, 0], 48, 60796, 60796),      // pairfinal 0000
            ([0, 0, 0, 2], 134, 42405, 40690),     // pairfinal 0001
            ([0, 0, 1, 0], 133, 42405, 64643),     // pairfinal 0010
            ([0, 0, 16, 16], 133, 42405, 7317),    // pairfinal 0011
            ([0, 2, 0, 2], 133, 42405, 14294),     // pairfinal 0101
            ([0, 2, 16, 16], 133, 42405, 56668),   // pairfinal 0111
            ([1, 0, 1, 0], 133, 42405, 27342),     // pairfinal 1010
            ([1, 0, 16, 16], 133, 42405, 8562),    // pairfinal 1011
            ([1, 9, 0, 9], 133, 42405, 3081),      // pairfinal 1101
            ([1, 1, 16, 16], 133, 42405, 10810),   // pairfinal 1111
            ([0, 0, 0, 0], 48, 2415, 2415),        // gstatecheck 0000
            ([0, 0, 0, 2], 134, 42405, 30930),     // gstatecheck 0001
            ([0, 0, 1, 0], 133, 42405, 14353),     // gstatecheck 0010
            ([0, 0, 10, 2], 133, 42405, 6530),     // gstatecheck 0011
            ([0, 8, 0, 0], 41, 63383, 63383),      // gstatecheck 0100
            ([0, 2, 0, 2], 133, 42405, 11854),     // gstatecheck 0101
            ([0, 16, 10, 2], 133, 42405, 43877),   // gstatecheck 0111
            ([8, 0, 0, 0], 133, 42405, 9475),      // gstatecheck 1000
            ([1, 0, 1, 0], 133, 42405, 12260),     // gstatecheck 1010
            ([224, 0, 10, 10], 133, 42405, 29026), // gstatecheck 1011
            ([8, 8, 0, 0], 133, 42405, 63335),     // gstatecheck 1100
            ([10, 10, 0, 16], 133, 42405, 56073),  // gstatecheck 1101
            ([9, 8, 1, 0], 133, 42405, 53916),     // gstatecheck 1110
            ([10, 16, 10, 16], 133, 42405, 22187), // gstatecheck 1111
            ([0, 0, 0, 0], 48, 2415, 2415),        // gstatecheck2 0000
            ([0, 0, 0, 2], 134, 42405, 30930),     // gstatecheck2 0001
            ([0, 0, 1, 0], 133, 42405, 14353),     // gstatecheck2 0010
            ([0, 0, 10, 2], 133, 42405, 6530),     // gstatecheck2 0011
            ([0, 8, 0, 0], 41, 63383, 63383),      // gstatecheck2 0100
            ([0, 2, 0, 2], 133, 42405, 11854),     // gstatecheck2 0101
            ([0, 16, 10, 2], 133, 42405, 43877),   // gstatecheck2 0111
            ([8, 0, 0, 0], 133, 42405, 9475),      // gstatecheck2 1000
            ([1, 0, 1, 0], 133, 42405, 12260),     // gstatecheck2 1010
            ([224, 0, 10, 10], 133, 42405, 29026), // gstatecheck2 1011
            ([8, 8, 0, 0], 133, 42405, 63335),     // gstatecheck2 1100
            ([10, 10, 0, 16], 133, 42405, 56073),  // gstatecheck2 1101
            ([9, 8, 1, 0], 133, 42405, 53916),     // gstatecheck2 1110
            ([10, 16, 10, 16], 133, 42405, 22187), // gstatecheck2 1111
            ([0, 0, 0, 0], 48, 60433, 60433),      // inputlive 0000
            ([0, 0, 0, 2], 134, 42405, 6091),      // inputlive 0001
            ([0, 0, 1, 0], 133, 42405, 30254),     // inputlive 0010
            ([0, 0, 16, 16], 133, 42405, 11925),   // inputlive 0011
            ([0, 2, 0, 2], 133, 42405, 8294),      // inputlive 0101
            ([0, 2, 16, 16], 133, 42405, 9589),    // inputlive 0111
            ([1, 0, 1, 0], 133, 42405, 40963),     // inputlive 1010
            ([1, 0, 16, 16], 133, 42405, 13170),   // inputlive 1011
            ([1, 9, 0, 9], 133, 42405, 40013),     // inputlive 1101
            ([1, 1, 16, 16], 133, 42405, 15418),   // inputlive 1111
            ([0, 0, 0, 0], 48, 6911, 6911),        // inputlive2 0000
            ([0, 0, 0, 2], 134, 42405, 46267),     // inputlive2 0001
            ([0, 0, 1, 0], 133, 42405, 28619),     // inputlive2 0010
            ([0, 0, 16, 16], 133, 42405, 35470),   // inputlive2 0011
            ([0, 16, 0, 0], 41, 45550, 45550),     // inputlive2 0100
            ([0, 2, 0, 2], 133, 42405, 1954),      // inputlive2 0101
            ([0, 10, 16, 0], 133, 42405, 0),       // inputlive2 0110
            ([0, 6, 2, 160], 133, 42405, 49440),   // inputlive2 0111
            ([192, 0, 0, 0], 133, 42405, 45835),   // inputlive2 1000
            ([10, 0, 0, 6], 133, 42405, 53283),    // inputlive2 1001
            ([1, 0, 1, 0], 133, 42405, 35252),     // inputlive2 1010
            ([160, 0, 2, 10], 133, 42405, 48730),  // inputlive2 1011
            ([16, 16, 0, 0], 133, 42405, 0),       // inputlive2 1100
            ([10, 2, 0, 10], 133, 42405, 1340),    // inputlive2 1101
            ([6, 2, 160, 0], 133, 42405, 0),       // inputlive2 1110
            ([10, 16, 10, 10], 65, 2570, 28086),   // inputlive2 1111
            ([0, 0, 0, 0], 48, 12556, 12556),      // pause 0000
            ([0, 0, 0, 1], 134, 42405, 50225),     // pause 0001
            ([0, 0, 8, 0], 133, 42405, 13993),     // pause 0010
            ([0, 0, 1, 1], 133, 42405, 52077),     // pause 0011
            ([0, 4, 0, 0], 41, 28918, 28918),      // pause 0100
            ([0, 1, 0, 1], 133, 42405, 7533),      // pause 0101
            ([0, 1, 8, 1], 133, 42405, 6136),      // pause 0111
            ([8, 0, 0, 0], 133, 42405, 62483),     // pause 1000
            ([8, 0, 8, 0], 133, 42405, 6193),      // pause 1010
            ([8, 0, 8, 8], 65, 2056, 63128),       // pause 1011
            ([8, 8, 0, 0], 133, 42405, 54729),     // pause 1100
            ([8, 8, 0, 9], 133, 42405, 55127),     // pause 1101
            ([9, 8, 1, 0], 133, 42405, 54729),     // pause 1110
            ([10, 16, 2, 6], 65, 514, 60386),      // pause 1111
        ];
        for (i, (vis, route, ret16, a3_low16)) in LIVE_ROUTES.iter().enumerate() {
            let got = r607bn_456000_route(*vis);
            assert_eq!(got, *route, "live material node {i}: {vis:?}");
            if *route & R607BN_456000_ROUTE_RET_F != 0 {
                assert_eq!(*ret16, 0xa5a5, "RET_F node {i}");
            } else if *route & R607BN_456000_ROUTE_RET_A3_8 != 0 {
                assert_eq!(*ret16, *a3_low16, "RET_A3_8 node {i}");
            } else {
                let [a, b, d, c] = *vis;
                let low = if (a & b & d & c) != 0 {
                    a & b & d
                } else {
                    d & a
                };
                let expected = u16::from(low) | (u16::from(low & c) << 8);
                assert_eq!(*ret16, expected, "RET_RESULT node {i}");
            }
        }
        // Temporary +8 bits seen at the 9E7FEC/9E8014 stubs on live structs.
        const LIVE_WEIGHTS: [(u32, u32, u32, u32); 25] = [
            (0x42d1f4ec, 0x3f4ccccd, 0x3e4ccccd, 0x3f7e0c93), // inputlive2 0000
            (0x42cda889, 0x3f4ccccd, 0x3e4ccccd, 0x3f7e0223), // inputlive2 0000
            (0x42c9d15f, 0x3f4ccccd, 0x3e4ccccd, 0x3f7df86f), // inputlive2 0000
            (0x42c51aff, 0x3f4ccccd, 0x3e4ccccd, 0x3f7dec03), // inputlive2 0000
            (0x3f800000, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // inputlive2 0100
            (0x3f7eb30b, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // inputlive2 0100
            (0x3f7eb1ee, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // inputlive2 0100
            (0x3e4b0797, 0x3e4ccccd, 0x00000000, 0x0),        // gstatecheck2 0000
            (0x3e4b0a38, 0x3e4ccccd, 0x00000000, 0x0),        // gstatecheck2 0000
            (0x3e4b06cb, 0x3e4ccccd, 0x00000000, 0x0),        // gstatecheck2 0000
            (0x3e4b096f, 0x3e4ccccd, 0x00000000, 0x0),        // gstatecheck2 0000
            (0x3f7c1d8f, 0x3f800000, 0x00000000, 0x0),        // pause 0001
            (0x4247e582, 0x3f800000, 0x00000000, 0x3f7ae09a), // pause 0001
            (0x3f7c310c, 0x3f800000, 0x00000000, 0x0),        // pause 0001
            (0x3f7e0ddf, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // pairfinal 0000
            (0x3f7e037e, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // pairfinal 0000
            (0x3f7df9d6, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // pairfinal 0000
            (0x3f7ded7c, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // pairfinal 0000
            (0x3e4b0797, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // gstatecheck 0000
            (0x3e4b0a38, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // gstatecheck 0000
            (0x3e4b06cb, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // gstatecheck 0000
            (0x3e4b096f, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // gstatecheck 0000
            (0x3e494459, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // gstatecheck 0100
            (0x3e492503, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // gstatecheck 0100
            (0x3e48f797, 0x3f4ccccd, 0x3e4ccccd, 0x3e4ccccd), // gstatecheck 0100
        ];
        for (i, (inp, k, b, out)) in LIVE_WEIGHTS.iter().enumerate() {
            assert_eq!(r607bn_456000_weight(*inp, *k, *b), *out, "live weight {i}");
        }
    }

    #[test]
    fn r607bn_4d6080_percent_colour_and_hud_state_match_dumps() {
        assert_eq!(R607BN_4D6080_SCALE, 0x42C8_0000);
        assert_eq!(R607BN_4D6080_AVG, 0x3E80_0000);
        assert_eq!(f32::from_bits(R607BN_4D6080_SCALE), 100.0);
        assert_eq!(f32::from_bits(R607BN_4D6080_AVG), 0.25);
        // flt_599A87..flt_599AA3 are identical in all seven dumps.
        for d in 0..7 {
            assert_eq!(
                R607BN_4D6080_CONSTS[d][0..8],
                [
                    0x3F00_0000,
                    0x42C8_0000,
                    0x3E80_0000,
                    0x41C0_0000,
                    0x40C0_0000,
                    0x4080_0000,
                    0x42DC_0000,
                    0x3C23_D70A,
                ]
            );
            assert_eq!(R607BN_4D6080_CONSTS[d][15], 0); // dword_7CB0B8
            assert_eq!(R607BN_4D6080_CONSTS[d][16], 0); // dword_7C4CD4
            assert_eq!(R607BN_4D6080_CONSTS[d][17], 0); // dword_7C4BEC
            assert_eq!(R607BN_4D6080_CONSTS[d][18], 0); // dword_7C3C10
            assert_eq!(R607BN_4D6080_CONSTS[d][19], 8); // dword_8287C0
            assert_eq!(R607BN_4D6080_HUD[d][0], [1, 1, 0]);
            assert_eq!(R607BN_4D6080_HUD[d][1], [0, 1, 0]);
            assert_eq!(R607BN_4D6080_HUD[d][2], [0, 1, 0]);
            assert_eq!(R607BN_4D6080_HUD[d][3][1], 0);
            assert_eq!(R607BN_4D6080_STATS[d][0..10], [0u32; 10]);
            if d == 5 {
                assert_eq!(R607BN_4D6080_STATS[d][10..12], [0, 0]);
            } else {
                assert_eq!(R607BN_4D6080_STATS[d][10..12], [0x004F_4310, 0x0051_2D00]);
            }
            assert_eq!(R607BN_4D6080_PERCENT[d], [0, 0, 0, 0]);
        }
        for d in 0..7 {
            if d == 5 {
                // dialog: HUD layout globals are zero, screen height 480.
                assert_eq!(R607BN_4D6080_CONSTS[d][8..15], [0, 0, 0, 0, 0, 0, 0]);
                assert_eq!(R607BN_4D6080_CONSTS[d][20], 480);
            } else {
                assert_eq!(
                    R607BN_4D6080_CONSTS[d][8..15],
                    [
                        0x402C_CCCD,
                        0x4010_0000,
                        0x4290_0000,
                        0x41D8_0000,
                        0x4090_0000,
                        0x4090_0000,
                        0x10DC,
                    ]
                );
                assert_eq!(R607BN_4D6080_CONSTS[d][14], 4316); // dword_7CB094
                assert_eq!(R607BN_4D6080_CONSTS[d][20], 2160);
            }
        }
        // pairfinal_state.json scalars["display.screen_height"] == 2160.
        assert_eq!(R607BN_4D6080_CONSTS[0][20], 2160);
        // The dump's racer stats are all zero -> all four percentages are 0.
        assert_eq!(r607bn_4d6080_percent(0.0, 100.0), 0);
        assert_eq!(r607bn_4d6080_avg_percent([0.0; 4], 0.25, 100.0), 0);
        // Threshold probes around the 33/67 branches.
        for &(pct, bar, text) in &[
            (-1i32, 0xFF68_6274u32, 0xFF9C_9C9Cu32),
            (0, 0xFF68_6274, 0xFF9C_9C9C),
            (32, 0xFF68_6274, 0xFF9C_9C9C),
            (33, 0xFFB3_5600, 0xFFFF_7B00),
            (66, 0xFFB3_5600, 0xFFFF_7B00),
            (67, 0xFFB3_0000, 0xFFFF_0000),
            (100, 0xFFB3_0000, 0xFFFF_0000),
        ] {
            assert_eq!(r607bn_4d6080_bar_color(pct), bar);
            assert_eq!(r607bn_4d6080_text_color(pct), text);
        }
        assert_eq!(r607bn_4d6080_percent(0.33, 100.0), 33);
        assert_eq!(r607bn_4d6080_percent(0.67, 100.0), 67);
        assert_eq!(r607bn_4d6080_percent(1.5, 100.0), 100);
        assert_eq!(r607bn_4d6080_percent(-0.5, 100.0), -50);
        assert_eq!(
            r607bn_4d6080_avg_percent([1.0, 1.0, 1.0, 1.0], 0.25, 100.0),
            100
        );
    }

    /// Round 638: the active HUD item path (a1 = 0,1,2 -> type 0 / case 0) is
    /// visible in the dump's 0x5BBD5C draw buffer. The final Rvx quad of the
    /// case-0 second `dword_9E7FEC` call is checked against the dump rect
    /// 0x7CB40C and the dumped constants.
    #[test]
    fn r607bn_4d6080_case0_vertex_quad_matches_dump() {
        // 4CEED0(5, a2) rectangle for HUD items 0..2 is the same in 6 dumps.
        assert_eq!(
            R607BN_4D6080_ITEM_RECT,
            [0, 0x454D_2000, 0x43AB_0000, 0x456F_7000]
        );
        let x0 = f32::from_bits(R607BN_4D6080_ITEM_RECT[0]);
        let y0 = f32::from_bits(R607BN_4D6080_ITEM_RECT[1]);
        let x1 = f32::from_bits(R607BN_4D6080_ITEM_RECT[2]);
        let y1 = f32::from_bits(R607BN_4D6080_ITEM_RECT[3]);
        assert_eq!((x0, y0, x1, y1), (0.0, 3282.0, 342.0, 3831.0));
        // HUD item 0: w7=1 gate, w23=0 -> case 0.  Items 1/2 also type 0.
        for d in 0..7 {
            assert_eq!(R607BN_4D6080_HUD[d][0], [1, 1, 0]);
            assert_eq!(R607BN_4D6080_HUD[d][1], [0, 1, 0]);
            assert_eq!(R607BN_4D6080_HUD[d][2], [0, 1, 0]);
        }
        // Case 0 constants (from the dumped table): flt_7CB084=27, flt_7CB08C=4.5,
        // flt_7CB088=4.5, flt_599A9B=4.0, flt_599A9F=110.0, flt_599AA3=0.01.
        assert_eq!(R607BN_4D6080_CONSTS[0][11], 0x41D8_0000); // 27.0
        for d in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R607BN_4D6080_CONSTS[d][5], 0x4080_0000); // 4.0
            assert_eq!(R607BN_4D6080_CONSTS[d][6], 0x42DC_0000); // 110.0
            assert_eq!(R607BN_4D6080_CONSTS[d][12], 0x4090_0000); // 4.5
            assert_eq!(R607BN_4D6080_CONSTS[d][13], 0x4090_0000); // 4.5
        }
        let row_h = f32::from_bits(R607BN_4D6080_CONSTS[0][13])
            * f32::from_bits(R607BN_4D6080_CONSTS[0][5]); // v94 = 4.5 * 4.0
        let bar_w = f32::from_bits(R607BN_4D6080_CONSTS[0][13])
            * f32::from_bits(R607BN_4D6080_CONSTS[0][6]); // v95 = 4.5 * 110.0
        assert_eq!(row_h.to_bits(), R607BN_4D6080_CASE0_ROW_H_BITS);
        assert_eq!(bar_w.to_bits(), R607BN_4D6080_CASE0_BAR_W_BITS);
        assert_eq!(row_h, 18.0);
        assert_eq!(bar_w, 495.0);
        // v87 = v67 + 27 = 3282 + 27 = 3309; percent=0 -> v96 = 0 -> right x = 3309.
        let quad_x = y0 + 27.0;
        assert_eq!(quad_x, 3309.0);
        // The four loop rows start at y = x0 + 4.5 and advance by text_h + row_h + 4.5
        // after each row; the last written top y is y0 + 4.5 + 4*text_h + 3*(row_h+4.5).
        let text_h = f32::from_bits(R607BN_4D6080_CASE0_TEXT_H_BITS);
        assert_eq!(text_h, 55.125);
        let last_top = 4.5 + 4.0 * text_h + 3.0 * (row_h + 4.5);
        assert_eq!(last_top, 292.5);
        assert_eq!(last_top + row_h, 310.5);
        // The drawn fill width is pct*bar_w*0.01 = 0.0 at pct = 0.
        let pct = R607BN_4D6080_PERCENT[0][0];
        assert_eq!(pct, 0);
        assert_eq!(last_top + row_h * pct as f32, last_top);

        // The case-0 second draw writes four Rvx vertices with these colours.
        assert_eq!(R607BN_4D6080_CASE0_FILL, 0xFFFF_8010);
        assert_eq!(R607BN_4D6080_CASE0_EDGE, 0xFFFF_0000);
        let u_top = 0x3F13_0000u32;
        let u_right = 0x3F1A_0000u32;
        let v_top = 0x3F65_0000u32;
        let v_bottom = 0x3F68_0000u32;
        let z = 0x3780_0080u32;
        let rhw = 0x3F7FFF00u32;
        for d in [0usize, 1, 2, 3, 4, 6] {
            let q = R607BN_4D6080_QUAD[d];
            // four vertices: x = 3309, top y = 292.5, bottom y = 310.5.
            for v in 0..4 {
                assert_eq!(q[8 * v], quad_x.to_bits(), "dump {d} v{v} x");
                assert_eq!(q[8 * v + 2], z, "dump {d} v{v} z");
                assert_eq!(q[8 * v + 3], rhw, "dump {d} v{v} rhw");
                assert_eq!(q[8 * v + 5], 0, "dump {d} v{v} specular");
            }
            assert_eq!(q[1], last_top.to_bits(), "dump {d} v0 y");
            assert_eq!(q[9], last_top.to_bits(), "dump {d} v1 y");
            assert_eq!(q[17], (last_top + row_h).to_bits(), "dump {d} v2 y");
            assert_eq!(q[25], (last_top + row_h).to_bits(), "dump {d} v3 y");
            assert_eq!(q[4], R607BN_4D6080_CASE0_FILL, "dump {d} v0 colour");
            assert_eq!(q[12], R607BN_4D6080_CASE0_EDGE, "dump {d} v1 colour");
            assert_eq!(q[20], R607BN_4D6080_CASE0_EDGE, "dump {d} v2 colour");
            assert_eq!(q[28], R607BN_4D6080_CASE0_FILL, "dump {d} v3 colour");
            assert_eq!((q[6], q[7]), (u_top, v_top), "dump {d} v0 uv");
            assert_eq!((q[14], q[15]), (u_right, v_top), "dump {d} v1 uv");
            assert_eq!((q[22], q[23]), (u_right, v_bottom), "dump {d} v2 uv");
            assert_eq!((q[30], q[31]), (u_top, v_bottom), "dump {d} v3 uv");
        }
        // Dialog has no HUD layout numbers -> its buffer was not produced by case 0.
        assert_eq!(R607BN_4D6080_QUAD[5][0], 0);
        assert_eq!(R607BN_4D6080_QUAD[5][1], 0);
        assert_eq!(R607BN_4D6080_QUAD[5][4], 0xFFFF_FFFF);
        assert_eq!(R607BN_4D6080_QUAD[5][12], 0xFFFF_FFFF);
    }

    #[test]
    fn r607bn_4b10b0_globals_match_dumps() {
        for d in 0..7 {
            assert_eq!(R607BN_4B10B0_GLOBALS[d], [0, 0, 0]);
            assert!(R607BN_4B10B0_LIST_GLOBALS[d].iter().all(|&x| x == 0));
        }
        assert_eq!(R607BN_4B10B0_POPUP_REMEMBERED, 0x0074_19E0);
        assert_eq!(R607BN_4B10B0_GLOBALS[0][0], 0);
    }

    #[test]
    fn r607bn_4b10b0_oracle_cases_match_dump_code_model() {
        // Inputs were executed by oracle_bn607.py on the dumped 0x4B10B0 body
        // (pairfinal; all seven dumps produced identical results).
        {
            let st = NavState {
                selected: 2,
                pointer: 2,
                page_value: 5,
                page_size: 0,
                top: 0,
                bottom: 4,
                subpopup: true,
            };
            let input = NavInput {
                key: 0x5000,
                count: 10,
                mode_flag: false,
                available: None,
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 0 handled");
            assert_eq!(got.state.selected, 3, "case 0 selected");
            assert_eq!(got.state.page_size, 5, "case 0 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 4), "case 0 window");
            assert_eq!(got.state.subpopup, true, "case 0 subpopup");
            assert_eq!(got.state.pointer, 2, "case 0 pointer");
            assert_eq!(got.audio, false, "case 0 audio");
            assert_eq!(got.refresh, false, "case 0 refresh");
            assert_eq!(got.callback, false, "case 0 callback");
            assert_eq!(got.list_xy, Some((0, 56)), "case 0 list_xy");
        }
        {
            let st = NavState {
                selected: 4,
                pointer: 4,
                page_value: 5,
                page_size: 0,
                top: 0,
                bottom: 4,
                subpopup: true,
            };
            let input = NavInput {
                key: 0x5000,
                count: 10,
                mode_flag: false,
                available: None,
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 1 handled");
            assert_eq!(got.state.selected, 5, "case 1 selected");
            assert_eq!(got.state.page_size, 5, "case 1 page_size");
            assert_eq!((got.state.top, got.state.bottom), (1, 5), "case 1 window");
            assert_eq!(got.state.subpopup, true, "case 1 subpopup");
            assert_eq!(got.state.pointer, 4, "case 1 pointer");
            assert_eq!(got.audio, false, "case 1 audio");
            assert_eq!(got.refresh, false, "case 1 refresh");
            assert_eq!(got.callback, false, "case 1 callback");
            assert_eq!(got.list_xy, Some((0, 72)), "case 1 list_xy");
        }
        {
            let st = NavState {
                selected: 3,
                pointer: 3,
                page_value: 2,
                page_size: 0,
                top: 0,
                bottom: 1,
                subpopup: false,
            };
            let input = NavInput {
                key: 0x000D,
                count: 10,
                mode_flag: false,
                available: None,
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 2 handled");
            assert_eq!(got.state.selected, 3, "case 2 selected");
            assert_eq!(got.state.page_size, 2, "case 2 page_size");
            assert_eq!((got.state.top, got.state.bottom), (2, 3), "case 2 window");
            assert_eq!(got.state.subpopup, true, "case 2 subpopup");
            assert_eq!(got.state.pointer, 3, "case 2 pointer");
            assert_eq!(got.audio, true, "case 2 audio");
            assert_eq!(got.refresh, true, "case 2 refresh");
            assert_eq!(got.callback, false, "case 2 callback");
            assert_eq!(got.list_xy, Some((0, 24)), "case 2 list_xy");
        }
        {
            let avail: [i16; 10] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
            let st = NavState {
                selected: 4,
                pointer: 4,
                page_value: 8,
                page_size: 0,
                top: 0,
                bottom: 7,
                subpopup: true,
            };
            let input = NavInput {
                key: 0x000D,
                count: 10,
                mode_flag: true,
                available: Some(&avail),
                popup_remembered: 9,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 3 handled");
            assert_eq!(got.state.selected, 4, "case 3 selected");
            assert_eq!(got.state.page_size, 8, "case 3 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 7), "case 3 window");
            assert_eq!(got.state.subpopup, false, "case 3 subpopup");
            assert_eq!(got.state.pointer, 4, "case 3 pointer");
            assert_eq!(got.audio, true, "case 3 audio");
            assert_eq!(got.refresh, true, "case 3 refresh");
            assert_eq!(got.callback, true, "case 3 callback");
            assert_eq!(got.list_xy, None, "case 3 list_xy");
        }
        {
            let avail: [i16; 10] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
            let st = NavState {
                selected: 4,
                pointer: 4,
                page_value: 8,
                page_size: 0,
                top: 0,
                bottom: 7,
                subpopup: true,
            };
            let input = NavInput {
                key: 0x000D,
                count: 10,
                mode_flag: true,
                available: Some(&avail),
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 4 handled");
            assert_eq!(got.state.selected, 4, "case 4 selected");
            assert_eq!(got.state.page_size, 8, "case 4 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 7), "case 4 window");
            assert_eq!(got.state.subpopup, false, "case 4 subpopup");
            assert_eq!(got.state.pointer, 4, "case 4 pointer");
            assert_eq!(got.audio, true, "case 4 audio");
            assert_eq!(got.refresh, true, "case 4 refresh");
            assert_eq!(got.callback, true, "case 4 callback");
            assert_eq!(got.list_xy, None, "case 4 list_xy");
        }
        {
            let st = NavState {
                selected: 4,
                pointer: 4,
                page_value: 8,
                page_size: 0,
                top: 0,
                bottom: 7,
                subpopup: true,
            };
            let input = NavInput {
                key: 0x001B,
                count: 10,
                mode_flag: false,
                available: None,
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 5 handled");
            assert_eq!(got.state.selected, 4, "case 5 selected");
            assert_eq!(got.state.page_size, 8, "case 5 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 7), "case 5 window");
            assert_eq!(got.state.subpopup, false, "case 5 subpopup");
            assert_eq!(got.state.pointer, 4, "case 5 pointer");
            assert_eq!(got.audio, true, "case 5 audio");
            assert_eq!(got.refresh, true, "case 5 refresh");
            assert_eq!(got.callback, false, "case 5 callback");
            assert_eq!(got.list_xy, None, "case 5 list_xy");
        }
        {
            let st = NavState {
                selected: 4,
                pointer: 4,
                page_value: 8,
                page_size: 0,
                top: 0,
                bottom: 7,
                subpopup: true,
            };
            let input = NavInput {
                key: 0x000D,
                count: 10,
                mode_flag: false,
                available: None,
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 6 handled");
            assert_eq!(got.state.selected, 4, "case 6 selected");
            assert_eq!(got.state.page_size, 8, "case 6 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 7), "case 6 window");
            assert_eq!(got.state.subpopup, false, "case 6 subpopup");
            assert_eq!(got.state.pointer, 4, "case 6 pointer");
            assert_eq!(got.audio, true, "case 6 audio");
            assert_eq!(got.refresh, true, "case 6 refresh");
            assert_eq!(got.callback, false, "case 6 callback");
            assert_eq!(got.list_xy, None, "case 6 list_xy");
        }
        {
            let avail: [i16; 6] = [0, 0, 1, 0, 0, 1];
            let st = NavState {
                selected: 2,
                pointer: 2,
                page_value: 5,
                page_size: 0,
                top: 0,
                bottom: 4,
                subpopup: false,
            };
            let input = NavInput {
                key: 0x4D00,
                count: 6,
                mode_flag: false,
                available: Some(&avail),
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 7 handled");
            assert_eq!(got.state.selected, 5, "case 7 selected");
            assert_eq!(got.state.page_size, 5, "case 7 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 4), "case 7 window");
            assert_eq!(got.state.subpopup, false, "case 7 subpopup");
            assert_eq!(got.state.pointer, 5, "case 7 pointer");
            assert_eq!(got.audio, false, "case 7 audio");
            assert_eq!(got.refresh, false, "case 7 refresh");
            assert_eq!(got.callback, true, "case 7 callback");
            assert_eq!(got.list_xy, None, "case 7 list_xy");
        }
        {
            let avail: [i16; 6] = [0, 0, 1, 0, 0, 1];
            let st = NavState {
                selected: 2,
                pointer: 2,
                page_value: 5,
                page_size: 0,
                top: 0,
                bottom: 4,
                subpopup: false,
            };
            let input = NavInput {
                key: 0x4B00,
                count: 6,
                mode_flag: false,
                available: Some(&avail),
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 8 handled");
            assert_eq!(got.state.selected, 5, "case 8 selected");
            assert_eq!(got.state.page_size, 5, "case 8 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 4), "case 8 window");
            assert_eq!(got.state.subpopup, false, "case 8 subpopup");
            assert_eq!(got.state.pointer, 5, "case 8 pointer");
            assert_eq!(got.audio, false, "case 8 audio");
            assert_eq!(got.refresh, false, "case 8 refresh");
            assert_eq!(got.callback, true, "case 8 callback");
            assert_eq!(got.list_xy, None, "case 8 list_xy");
        }
        {
            let st = NavState {
                selected: 2,
                pointer: 2,
                page_value: 5,
                page_size: 0,
                top: 2,
                bottom: 6,
                subpopup: true,
            };
            let input = NavInput {
                key: 0x4800,
                count: 10,
                mode_flag: false,
                available: None,
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 9 handled");
            assert_eq!(got.state.selected, 1, "case 9 selected");
            assert_eq!(got.state.page_size, 5, "case 9 page_size");
            assert_eq!((got.state.top, got.state.bottom), (1, 5), "case 9 window");
            assert_eq!(got.state.subpopup, true, "case 9 subpopup");
            assert_eq!(got.state.pointer, 2, "case 9 pointer");
            assert_eq!(got.audio, false, "case 9 audio");
            assert_eq!(got.refresh, false, "case 9 refresh");
            assert_eq!(got.callback, false, "case 9 callback");
            assert_eq!(got.list_xy, Some((0, 8)), "case 9 list_xy");
        }
        {
            let st = NavState {
                selected: 4,
                pointer: 4,
                page_value: 3,
                page_size: 0,
                top: 3,
                bottom: 5,
                subpopup: true,
            };
            let input = NavInput {
                key: 0x4900,
                count: 10,
                mode_flag: false,
                available: None,
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 10 handled");
            assert_eq!(got.state.selected, 1, "case 10 selected");
            assert_eq!(got.state.page_size, 3, "case 10 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 2), "case 10 window");
            assert_eq!(got.state.subpopup, true, "case 10 subpopup");
            assert_eq!(got.state.pointer, 4, "case 10 pointer");
            assert_eq!(got.audio, false, "case 10 audio");
            assert_eq!(got.refresh, false, "case 10 refresh");
            assert_eq!(got.callback, false, "case 10 callback");
            assert_eq!(got.list_xy, Some((0, 24)), "case 10 list_xy");
        }
        {
            let st = NavState {
                selected: 1,
                pointer: 1,
                page_value: 3,
                page_size: 0,
                top: 0,
                bottom: 2,
                subpopup: true,
            };
            let input = NavInput {
                key: 0x5100,
                count: 10,
                mode_flag: false,
                available: None,
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 11 handled");
            assert_eq!(got.state.selected, 4, "case 11 selected");
            assert_eq!(got.state.page_size, 3, "case 11 page_size");
            assert_eq!((got.state.top, got.state.bottom), (3, 5), "case 11 window");
            assert_eq!(got.state.subpopup, true, "case 11 subpopup");
            assert_eq!(got.state.pointer, 1, "case 11 pointer");
            assert_eq!(got.audio, false, "case 11 audio");
            assert_eq!(got.refresh, false, "case 11 refresh");
            assert_eq!(got.callback, false, "case 11 callback");
            assert_eq!(got.list_xy, Some((0, 24)), "case 11 list_xy");
        }
        {
            let st = NavState {
                selected: 2,
                pointer: 2,
                page_value: 5,
                page_size: 0,
                top: 0,
                bottom: 4,
                subpopup: true,
            };
            let input = NavInput {
                key: 0x9999,
                count: 10,
                mode_flag: false,
                available: None,
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 0, "case 12 handled");
            assert_eq!(got.state.selected, 2, "case 12 selected");
            assert_eq!(got.state.page_size, 5, "case 12 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 4), "case 12 window");
            assert_eq!(got.state.subpopup, true, "case 12 subpopup");
            assert_eq!(got.state.pointer, 2, "case 12 pointer");
            assert_eq!(got.audio, false, "case 12 audio");
            assert_eq!(got.refresh, false, "case 12 refresh");
            assert_eq!(got.callback, false, "case 12 callback");
            assert_eq!(got.list_xy, None, "case 12 list_xy");
        }
        {
            let st = NavState {
                selected: 3,
                pointer: 3,
                page_value: 2,
                page_size: 0,
                top: 0,
                bottom: 1,
                subpopup: false,
            };
            let input = NavInput {
                key: 0x000D,
                count: 10,
                mode_flag: false,
                available: None,
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 7,
                field38_hi: 8,
                field40_hi: 9,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 13 handled");
            assert_eq!(got.state.selected, 3, "case 13 selected");
            assert_eq!(got.state.page_size, 2, "case 13 page_size");
            assert_eq!((got.state.top, got.state.bottom), (2, 3), "case 13 window");
            assert_eq!(got.state.subpopup, true, "case 13 subpopup");
            assert_eq!(got.state.pointer, 3, "case 13 pointer");
            assert_eq!(got.audio, true, "case 13 audio");
            assert_eq!(got.refresh, true, "case 13 refresh");
            assert_eq!(got.callback, false, "case 13 callback");
            assert_eq!(got.list_xy, Some((12, 31)), "case 13 list_xy");
        }
        {
            let avail: [i16; 6] = [0, 0, 1, 0, 0, 1];
            let st = NavState {
                selected: 0,
                pointer: 0,
                page_value: 5,
                page_size: 0,
                top: 0,
                bottom: 4,
                subpopup: false,
            };
            let input = NavInput {
                key: 0x4D00,
                count: 6,
                mode_flag: false,
                available: Some(&avail),
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 14 handled");
            assert_eq!(got.state.selected, 2, "case 14 selected");
            assert_eq!(got.state.page_size, 5, "case 14 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 4), "case 14 window");
            assert_eq!(got.state.subpopup, false, "case 14 subpopup");
            assert_eq!(got.state.pointer, 2, "case 14 pointer");
            assert_eq!(got.audio, false, "case 14 audio");
            assert_eq!(got.refresh, false, "case 14 refresh");
            assert_eq!(got.callback, true, "case 14 callback");
            assert_eq!(got.list_xy, None, "case 14 list_xy");
        }
        {
            let avail: [i16; 6] = [0, 0, 0, 1, 0, 1];
            let st = NavState {
                selected: 1,
                pointer: 1,
                page_value: 5,
                page_size: 0,
                top: 0,
                bottom: 4,
                subpopup: false,
            };
            let input = NavInput {
                key: 0x4D00,
                count: 6,
                mode_flag: false,
                available: Some(&avail),
                popup_remembered: 0,
                callback_present: true,
                field36_hi: 0,
                field38_hi: 0,
                field40_hi: 0,
            };
            let got = sub_4b10b0_navigate(&st, &input);
            assert_eq!(got.handled, 2, "case 15 handled");
            assert_eq!(got.state.selected, 3, "case 15 selected");
            assert_eq!(got.state.page_size, 5, "case 15 page_size");
            assert_eq!((got.state.top, got.state.bottom), (0, 4), "case 15 window");
            assert_eq!(got.state.subpopup, false, "case 15 subpopup");
            assert_eq!(got.state.pointer, 3, "case 15 pointer");
            assert_eq!(got.audio, false, "case 15 audio");
            assert_eq!(got.refresh, false, "case 15 refresh");
            assert_eq!(got.callback, true, "case 15 callback");
            assert_eq!(got.list_xy, None, "case 15 list_xy");
        }
    }
    /// Round 641: dialog's full 576-entry widget table (0x68DB34, stride 280)
    /// holds three live list widgets whose handler slot +0xD0 is 0x4B10B0 and
    /// whose sub-popup state word +96 is 1/2/3: MAIN_CAR_SELECTOR 0x690C6C,
    /// MAIN_LOCATION_CASCADE 0x690E9C, MAIN_OPPONENT_CASCADE 0x6910CC.  Running
    /// the dumped 0x4B10B0 body on those dump objects (side-effect callees
    /// captured) matches `sub_4b10b0_navigate` for every live-state key and for
    /// the state chain the dump code itself produces (Enter closes, arrows move
    /// and change the pointer, Enter reopens).  The mouse-inside confirm branch
    /// was probed by moving the dump's hit-test point into the live widget rect.
    /// Cache: build/recon/round641/partial_s3_oracle{,_chain}.json.
    #[test]
    fn r641_s3_4b10b0_live_dialog_list_widgets_match_dump_oracle() {
        let cars_avail: [i16; 22] = [
            257, 257, 0, 0, 257, 257, 257, 257, 257, 0, 257, 257, 257, 257, 257, 257, 0, 0, 0, 0,
            0, 0,
        ];
        let tracks_avail: [i16; 19] = [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let opcars_avail: [i16; 21] = [
            257, 257, 257, 257, 257, 257, 257, 0, 0, 257, 257, 257, 257, 257, 0, 257, 257, 257,
            257, 257, 257,
        ];
        struct Live<'a> {
            addr: u32,
            name: &'a str,
            state: NavState,
            count: i32,
            avail: &'a [i16],
            callback: bool,
            f36: i32,
            f38: i32,
            f40: i32,
        }
        let lives = [
            Live {
                addr: 0x0069_0C6C,
                name: "MAIN_CAR_SELECTOR",
                state: NavState {
                    selected: 0,
                    pointer: 10,
                    page_value: 9,
                    page_size: 9,
                    top: 0,
                    bottom: 8,
                    subpopup: true,
                },
                count: 22,
                avail: &cars_avail,
                callback: false,
                f36: 375,
                f38: 157,
                f40: 30,
            },
            Live {
                addr: 0x0069_0E9C,
                name: "MAIN_LOCATION_CASCADE",
                state: NavState {
                    selected: 0,
                    pointer: 0,
                    page_value: 9,
                    page_size: 9,
                    top: 0,
                    bottom: 8,
                    subpopup: true,
                },
                count: 19,
                avail: &tracks_avail,
                callback: true,
                f36: 415,
                f38: 167,
                f40: 30,
            },
            Live {
                addr: 0x0069_10CC,
                name: "MAIN_OPPONENT_CASCADE",
                state: NavState {
                    selected: 0,
                    pointer: 2,
                    page_value: 9,
                    page_size: 9,
                    top: 0,
                    bottom: 8,
                    subpopup: true,
                },
                count: 21,
                avail: &opcars_avail,
                callback: false,
                f36: 455,
                f38: 177,
                f40: 30,
            },
        ];
        // Oracle results after the dump-code Enter closed the sub-popup:
        // keys 0x5000, 0x5100, 0x4900, 0x4800, in that order.
        let after_enter: [[(i32, i32, i32); 4]; 3] = [
            [(11, 3, 11), (20, 12, 20), (11, 3, 11), (10, 3, 11)],
            [(1, 0, 8), (10, 9, 17), (1, 0, 8), (0, 0, 8)],
            [(3, 0, 8), (12, 9, 17), (3, 0, 8), (2, 0, 8)],
        ];
        for (i, live) in lives.iter().enumerate() {
            assert_eq!(live.state.page_size, 9, "{}", live.name);
            assert_eq!(live.avail.len() as i32, live.count, "{}", live.name);
            let x = live.f40 / 2 + live.f38;
            let base_y = live.f36 + 8;
            let nav = |key: u16, st: &NavState| {
                sub_4b10b0_navigate(
                    st,
                    &NavInput {
                        key,
                        count: live.count,
                        mode_flag: false,
                        available: Some(live.avail),
                        popup_remembered: 0,
                        callback_present: live.callback,
                        field36_hi: live.f36,
                        field38_hi: live.f38,
                        field40_hi: live.f40,
                    },
                )
            };
            // 0x4B00/0x4D00 are unhandled while the sub-popup is open.
            for key in [0x4B00u16, 0x4D00, 0x9999] {
                let got = nav(key, &live.state);
                assert_eq!(got.handled, 0, "{} key {:#x}", live.name, key);
                assert_eq!(got.state, live.state, "{} key {:#x}", live.name, key);
                assert_eq!(got.list_xy, None);
            }
            // Enter/Escape close the live sub-popup through the non-mode path
            // (mouse outside the widget rect in the dialog dump).
            for key in [13u16, 27] {
                let got = nav(key, &live.state);
                assert_eq!(got.handled, 2, "{} close key {:#x}", live.name, key);
                assert_eq!(got.state.subpopup, false);
                assert_eq!(got.state.selected, 0);
                assert_eq!(got.state.pointer, live.state.pointer);
                assert_eq!((got.audio, got.refresh), (true, true));
                assert_eq!(got.callback, false);
                assert_eq!(got.list_xy, None);
                assert_eq!(got.popup_remembered, 0, "Enter path does not write it");
            }
            let down = nav(0x5000, &live.state);
            assert_eq!(down.handled, 2);
            assert_eq!(down.state.selected, 1);
            assert_eq!((down.state.top, down.state.bottom), (0, 8));
            assert_eq!(down.list_xy, Some((x, 16 + live.f36 + 8)));
            let page_down = nav(0x5100, &live.state);
            assert_eq!(
                (
                    page_down.state.selected,
                    page_down.state.top,
                    page_down.state.bottom
                ),
                (9, 9, 17)
            );
            assert_eq!(page_down.list_xy, Some((x, base_y)));
            for key in [0x4800u16, 0x4900] {
                let got = nav(key, &live.state);
                assert_eq!(got.handled, 2);
                assert_eq!(
                    (got.state.selected, got.state.top, got.state.bottom),
                    (0, 0, 8)
                );
                assert_eq!(got.list_xy, Some((x, base_y)));
            }
            // The dump-code Enter closes the popup; arrows then follow the
            // persistent pointer (and fire the +88 callback where present).
            let closed = nav(13, &live.state).state;
            assert_eq!(closed.subpopup, false);
            let p1 = live.state.pointer + 1;
            let r1 = nav(0x4D00, &closed);
            assert_eq!((r1.state.selected, r1.state.pointer), (p1, p1));
            assert_eq!((r1.handled, r1.audio, r1.refresh), (2, false, false));
            assert_eq!(r1.list_xy, None);
            assert_eq!(r1.callback, live.callback);
            let r2 = nav(0x4D00, &r1.state);
            assert_eq!((r2.state.selected, r2.state.pointer), (p1 + 1, p1 + 1));
            assert_eq!(r2.callback, live.callback);
            let l1 = nav(0x4B00, &r2.state);
            assert_eq!((l1.state.selected, l1.state.pointer), (p1, p1));
            let l2 = nav(0x4B00, &l1.state);
            assert_eq!(
                (l2.state.selected, l2.state.pointer),
                (live.state.pointer, live.state.pointer)
            );
            // Enter reopens the popup: selected = pointer, window recentred,
            // dword_7419E0 = selected (new NavResult.popup_remembered output).
            let reopened = nav(13, &l2.state);
            let p0 = live.state.pointer;
            let top = if p0 < 9 { 0 } else { p0 - 8 };
            let bottom = if p0 < 9 { 8 } else { p0 };
            assert_eq!(reopened.handled, 2);
            assert_eq!((reopened.audio, reopened.refresh), (true, true));
            assert_eq!(reopened.state.subpopup, true);
            assert_eq!(reopened.state.selected, p0);
            assert_eq!((reopened.state.top, reopened.state.bottom), (top, bottom));
            assert_eq!(reopened.list_xy, Some((x, 16 * (p0 - top) + live.f36 + 8)));
            assert_eq!(reopened.popup_remembered, p0);
            assert_eq!(reopened.callback, false);
            // Continue the dump chain with the reopened state.
            let mut st = reopened.state;
            for (step, key) in [0x5000u16, 0x5100, 0x4900, 0x4800].into_iter().enumerate() {
                let got = nav(key, &st);
                let (sel, top, bottom) = after_enter[i][step];
                assert_eq!(
                    (got.state.selected, got.state.top, got.state.bottom),
                    (sel, top, bottom),
                    "{} chain {:#x}",
                    live.name,
                    key
                );
                assert_eq!(got.handled, 2);
                assert_eq!(
                    got.list_xy,
                    Some((x, 16 * (sel - top) + live.f36 + 8)),
                    "{} chain {:#x}",
                    live.name,
                    key
                );
                st = got.state;
            }
            let esc = nav(27, &st);
            assert_eq!(esc.state.subpopup, false);
            assert_eq!((esc.audio, esc.refresh), (true, true));
            assert_eq!(esc.list_xy, None);
            // Mouse-inside confirm branch (hit test true): pointer becomes the
            // selected row; no geometry is produced (goto LABEL_96).
            let hit = sub_4b10b0_navigate(
                &live.state,
                &NavInput {
                    key: 13,
                    count: live.count,
                    mode_flag: true,
                    available: Some(live.avail),
                    popup_remembered: 0,
                    callback_present: live.callback,
                    field36_hi: live.f36,
                    field38_hi: live.f38,
                    field40_hi: live.f40,
                },
            );
            assert_eq!(hit.handled, 2, "{} hit confirm", live.name);
            assert_eq!(hit.state.subpopup, false);
            assert_eq!(hit.state.selected, 0);
            assert_eq!(hit.state.pointer, 0);
            assert_eq!((hit.audio, hit.refresh), (true, true));
            assert_eq!(hit.list_xy, None);
            assert_eq!(hit.callback, false);
            assert_eq!(hit.popup_remembered, 0, "confirm branch only reads it");
            assert_ne!(live.addr, 0);
        }
    }

    #[test]
    fn r648_4f8610_full_bind_oracle_matches_all_172_slots() {
        // Dumped 0x4F8610 executed by the Round648 oracle with EDX=0x12345678
        // and a recording GetProcAddress stub returning per-(case,call) values:
        //   ok      : 0x2000_0000 | case<<16 | (call*0x11)
        //   missing : 0
        //   unbind  : EDX=0xFFFFFFFF
        // The 173 call names and their slot indices are the captured tables.
        let slot_base = R607BN_4F8610_SLOT_BASE;
        let mut all_final_names: Vec<&str> = Vec::new();
        for case in 0..5usize {
            let names = R607BN_4F8610_CALL_NAMES[case];
            let slot_map = R607BN_4F8610_CALL_SLOTS[case];
            assert_eq!(names.len(), R607BN_4F8610_GETPROC_CALLS[case]);
            assert_eq!(slot_map.len(), names.len());
            assert_eq!(r607bn_4f8610_call_name(case as u32, 0), Some(names[0]));
            assert_eq!(r607bn_4f8610_call_name(case as u32, names.len()), None);
            assert_eq!(r607bn_4f8610_call_slot(case as u32, names.len()), None);
            // Every local slot is covered; only case 3's slot 18 is written twice.
            let mut hits = [0u8; 66];
            for &s in slot_map {
                hits[s as usize] += 1;
            }
            for (i, &h) in hits
                .iter()
                .enumerate()
                .take(R607BN_4F8610_SLOT_COUNTS[case])
            {
                if case == 3 && i == 18 {
                    // calls 18 and 46 both bind ConnectToRoomLobby into slot 18
                    assert_eq!(h, 2, "case 3 slot 18 written twice");
                    continue;
                }
                assert_eq!(h, 1, "case {case} slot {i}");
            }
            if case == 3 {
                assert_eq!(slot_map[18], 18);
                assert_eq!(slot_map[46], 18);
                assert_eq!(names[18], "ConnectToRoomLobby");
                assert_eq!(names[46], "ConnectToRoomLobby");
                assert_eq!(r607bn_4f8610_call_slot(3, 18), Some(18));
                assert_eq!(r607bn_4f8610_call_slot(3, 46), Some(18));
            } else {
                assert_eq!(
                    slot_map.iter().copied().max(),
                    Some((names.len() - 1) as u8)
                );
            }
            // Simulate the "ok" oracle run: last writer wins each slot.
            let mut final_slots: Vec<(u8, &str)> = Vec::new();
            for (call, &s) in slot_map.iter().enumerate() {
                let name = names[call];
                assert_eq!(r607bn_4f8610_call_slot(case as u32, call), Some(s));
                let pos = final_slots.iter().position(|&(x, _)| x == s);
                match pos {
                    Some(p) => final_slots[p] = (s, name),
                    None => final_slots.push((s, name)),
                }
            }
            assert_eq!(final_slots.len(), R607BN_4F8610_SLOT_COUNTS[case]);
            let count = R607BN_4F8610_SLOT_COUNTS[case];
            assert_eq!(
                r607bn_4f8610_slot_start(case as u32),
                Some(slot_base + 4 * all_final_names.len() as u32)
            );
            for &(s, name) in &final_slots {
                all_final_names.push(name);
                assert!((s as usize) < count);
            }
            if case == 3 {
                assert_eq!(
                    final_slots.iter().find(|&&(s, _)| s == 18).map(|&(_, n)| n),
                    Some("ConnectToRoomLobby")
                );
            }
        }
        assert_eq!(all_final_names.len(), R607BN_4F8610_SLOT_TOTAL);
        let mut distinct = all_final_names.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), 172); // the two ConnectToRoomLobby names are the only text duplicate
        assert_eq!(R607BN_4F8610_CALL_NAMES[0][0], "NPSDLL_CheckVersionString");
        assert_eq!(R607BN_4F8610_CALL_NAMES[0][44], "NPSSetTimeoutRate");
        assert_eq!(R607BN_4F8610_CALL_NAMES[1][0], "NPSUserLogin");
        assert_eq!(R607BN_4F8610_CALL_NAMES[1][41], "NPSDeleteMail");
        assert_eq!(R607BN_4F8610_CALL_NAMES[2][0], "AnalyzeInit");
        assert_eq!(R607BN_4F8610_CALL_NAMES[2][9], "AnalyzeHops");
        assert_eq!(R607BN_4F8610_CALL_NAMES[3][0], "SetVerboseMode");
        assert_eq!(R607BN_4F8610_CALL_NAMES[3][66], "RoomFreeSlot");
        assert_eq!(R607BN_4F8610_CALL_NAMES[4][0], "NPSPush_EnQPatch");
        assert_eq!(R607BN_4F8610_CALL_NAMES[4][8], "NPSPush_Abort");
        // Oracle value witnesses (dump code, synthetic resolver):
        // case 3 ok: slot 0x825FAC (= global 115) finally holds call 46's value
        //   (0x2003_0000 | 46*0x11) = 0x2003_030E; call 18's 0x2003_0132 is lost.
        // case 0 ok: slot 14 holds call 25's value 0x2000_01A9, call 14 writes
        //   slot 15 (0x2000_00EE), and call 23 writes slot 25 (the scalar ladder
        //   is not in address order).
        let v18 = 0x2000_0000u32 | 3u32 << 16 | 18 * 0x11;
        let v46 = 0x2000_0000u32 | 3u32 << 16 | 46 * 0x11;
        assert_eq!((v18, v46), (0x2003_0132, 0x2003_030E));
        assert_eq!(
            R607BN_4F8610_CALL_SLOTS[3][46] as u32 * 4 + 0x0082_5F64,
            0x0082_5FAC
        );
        assert_eq!(R607BN_4F8610_DUP_SLOT, 0x0082_5FAC);
        assert_eq!(R607BN_4F8610_CALL_SLOTS[0][25], 14);
        assert_eq!(R607BN_4F8610_CALL_SLOTS[0][14], 15);
        assert_eq!(R607BN_4F8610_CALL_SLOTS[0][23], 25);
    }
}
