//! Round 67: complete control-flow, display-string and voice-gain models for
//! the two sibling audio/display routines `sub_42AD90` (0x0042AD90, 2931
//! bytes) and `sub_42B920` (0x0042B920, 3042 bytes).
//!
//! Both models were written from the complete x86 instruction stream in the
//! retail database, using `re/decompiled/all/0042AD90_sub_42AD90.c` and
//! `0042B920_sub_42B920.c` only as a cross-check.  The decompiler leaves some
//! `__usercall` arguments unnamed (`v34`..`v39`, `v53`/`v58`/`v69`) and in
//! `sub_42B920` prints `sub_472920(*(_DWORD *)v137)` while the bytes at
//! 0x42BBB2/0x42BC81/0x42BD93 really load the selected car index `v141` from
//! `[ebp+0x1BA]`; the instruction stream is authoritative here.
//!
//! Every direct call site is explicit in the models below:
//! * `sub_42AD90`: language prefix switch, `<10` / `>=10` display-name
//!   branches, all twelve `sub_4206F0` ids in order, the twelve
//!   `sub_4F7340` / `sub_4E7B80` gain steps, the 19-byte Tloc table copied
//!   from 0x5AED08, `sub_4FC9D0(6)+"siren"`, and the
//!   `sub_5474D8()` EAX-low32 `% 6 + 1` `"copspch%d"` branch.
//! * `sub_42B920`: the six language cases and their suffix table
//!   (`off_5AED34`, 0x59254D..0x592565), the `dword_7C4BEC == 1` three-car
//!   path and the `else` two-car path with every `sub_472920` /
//!   `sub_472690` / `sub_4A0540` / `sub_42FA90` / `sub_42AA20` argument,
//!   the 19-byte Tloc table at 0x5AED20, the 19-entry `dword_5AE978` table
//!   write to `dword_5CEFEC`, the four weather outcomes of `"tram%02d"`,
//!   the `[2, 6, 7, 3, 4, 10]` `sub_4206F0` id order, the seven
//!   `sub_4F7340` calls and the eight (or seven) `sub_4E7B80` gain steps.
//!
//! The gains in both routines are *different projections* of the twelve
//! globals at 0x5BCEFC..0x5BCF28:
//! * `sub_42AD90` adds the first eleven (`0x5BCEFC..0x5BCF24`, sum 81.0 with
//!   the pairfinal dump) and scales the twelfth (`0x5BCF28`, 10.0).
//! * `sub_42B920` adds only the first ten (`0x5BCEFC..0x5BCF20`, sum 62.0)
//!   and scales the eleventh (`0x5BCF24`, 19.0); the twelfth (`0x5BCF28`) is
//!   never read by `sub_42B920`.  Its first two values are therefore 63.9
//!   and 65.8, not the 82.0 / 83.0 produced by the previous simplified model.

#![allow(clippy::too_many_arguments)]

/// The twelve voice gains `flt_5BCEFC..flt_5BCF28` as captured by the
/// pairfinal dump: 0.25, 0.25, 0.5, 1, 20, 1, 35, 1, 1, 2, 19 and 10.
pub const SUB_42AD90_GAIN_DUMP: [f32; 12] = [
    0.25, 0.25, 0.5, 1.0, 20.0, 1.0, 35.0, 1.0, 1.0, 2.0, 19.0, 10.0,
];

/// The 19 bytes copied from `0x5AED08` into `v70[65]` by `sub_42AD90`
/// (`movsd` x4, `movsw`, `movsb`).
pub const SUB_42AD90_TLOC_TABLE: [u8; 19] = [
    12, 15, 10, 13, 16, 14, 11, 0, 0, 0, 0, 1, 2, 3, 0, 1, 2, 3, 8,
];

/// The 19 bytes copied from `0x5AED20` into `v138[72]` by `sub_42B920`.
pub const SUB_42B920_TLOC_TABLE: [u8; 19] = [
    12, 15, 10, 13, 16, 14, 11, 17, 17, 17, 0, 1, 2, 3, 4, 5, 6, 7, 8,
];

/// The seven pointers copied from `off_5AED34` (0x59254D..0x592565) into
/// `v138[65..71]` and indexed by `dword_7C3C10` when the `"cnt"`/`"lap"`
/// names are assembled.  Index six is present in the data even though the
/// language switch only has cases 0..5.
pub const SUB_42B920_LANGUAGE_SUFFIX: [&str; 7] = ["eng", "ger", "frn", "spn", "itl", "eng", "eng"];

/// The six directory suffixes appended to `sub_4FC9D0(7)` by `sub_42B920`.
pub const SUB_42B920_LANGUAGE_DIR: [&str; 6] = [
    "English\\",
    "German\\",
    "French\\",
    "Spanish\\",
    "Italian\\",
    "Swedish\\",
];

/// `dword_5AE9C4`, 50 dwords (0x5AE9C4..0x5AEA8C) read for the first and
/// second car displays of `sub_42B920`.
pub const SUB_42B920_TABLE_5AE9C4: [u32; 50] = [
    0x46, 0x64, 0x64, 0x69, 0x55, 0x5a, 0x41, 0x5a, 0x50, 0x46, 0x46, 0x46, 0x41, 0x50, 0x46, 0x46,
    0x55, 0x46, 0x50, 0x46, 0x5a, 0x5a, 0x32, 0x4b, 0x64, 0x64, 0x46, 0x46, 0x46, 0x46, 0x46, 0x5f,
    0x46, 0x46, 0x46, 0x46, 0x55, 0x50, 0x5a, 0x46, 0x46, 0x50, 0x46, 0x46, 0x46, 0x46, 0x46, 0x46,
    0x46, 0x46,
];

/// `dword_5AEA8C`, 50 dwords (0x5AEA8C..0x5AEB54) read for the last
/// (`dword_5CEFE8`) car display of `sub_42B920`.
pub const SUB_42B920_TABLE_5AEA8C: [u32; 50] = [
    0x46, 0x32, 0x50, 0x64, 0x4b, 0x41, 0x46, 0x3c, 0x50, 0x46, 0x46, 0x46, 0x3c, 0x32, 0x3c, 0x46,
    0x5a, 0x46, 0x28, 0x41, 0x4b, 0x46, 0x32, 0x41, 0x46, 0x55, 0x46, 0x46, 0x46, 0x46, 0x46, 0x3c,
    0x41, 0x46, 0x46, 0x28, 0x50, 0x3c, 0x32, 0x46, 0x46, 0x3c, 0x3c, 0x46, 0x46, 0x46, 0x46, 0x46,
    0x46, 0x46,
];

/// `dword_5AE978`, the 19-entry dword table indexed by `dword_7C4CE4` and
/// stored in `dword_5CEFEC` by `sub_42B920` at 0x42C375.
pub const SUB_42B920_TABLE_5AE978: [u32; 19] = [
    0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x3f, 0x3f, 0x4b, 0x4b, 0x4b,
    0x2d, 0x4b, 0x4b,
];

/// `sub_42AD90` voice-level formula: `(f64)(sum(g[0..11]))` in call order,
/// then optionally `+ f64::from(g[11]) * scale`, finally stored to `f32`.
pub fn sub_42ad90_gain(gains: &[f32; 12], scale: Option<f64>) -> f32 {
    let mut sum = 0.0f64;
    for gain in &gains[..11] {
        sum += f64::from(*gain);
    }
    if let Some(scale) = scale {
        sum += f64::from(gains[11]) * scale;
    }
    sum as f32
}

/// `sub_42B920` voice-level formula: the first ten gains sum, then
/// `gains[10] * scale` where `None` stands for the final call's implicit
/// factor 1.0 (the plain `fadd flt_5BCF24` at 0x42C4E4).  `gains[11]` is
/// deliberately absent.
pub fn sub_42b920_gain(gains: &[f32; 12], scale: Option<f64>) -> f32 {
    let mut sum = 0.0f64;
    for gain in &gains[..10] {
        sum += f64::from(*gain);
    }
    sum += f64::from(gains[10]) * scale.unwrap_or(1.0);
    sum as f32
}

/// `sub_4A0540`: append a backslash unless the string is empty or already
/// ends in one.  The routine never touches EDX, which is why the EDX=1 set
/// before its call sites survives into `sub_42FA90` / `sub_42AA20`.
pub fn sub_4a0540_append_backslash(path: &mut String) {
    if path.is_empty() || !path.ends_with('\\') {
        path.push('\\');
    }
}

/// Host boundary for `sub_42AD90`.
pub trait Sub42Ad90Host {
    /// `sub_4FC9D0(EAX=index)`: return the prefix string for the table slot.
    fn call_4fc9d0(&mut self, index: u32) -> String;
    /// `sub_4206F0(EAX=name, EDX=id, EBX=ebx)`.
    fn call_4206f0(&mut self, name: &str, id: i32, ebx: i32);
    /// `sub_4F7340()`.
    fn call_4f7340(&mut self);
    /// `sub_4E7B80(float)`; the returned value becomes `sub_42AD90`'s EAX.
    fn call_4e7b80(&mut self, value: f32) -> u32;
    /// `sub_5474D8()` return value in EAX.  At 0x42B865 `xor edx,edx`
    /// precedes `call sub_4E7B80`, which preserves EDX (`push edx` /
    /// `pop edx`), and `sub_5474D8` itself never writes EDX; the following
    /// `div edi` therefore divides EDX:EAX = 0:eax, i.e. only its low 32 bits.
    fn call_5474d8(&mut self) -> u32;
}

/// Inputs and globals read by `sub_42AD90`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub42Ad90Context {
    /// The `__usercall` EAX argument (`v71`): 1 selects officerA/B/C, else
    /// officerD/E/F in the `< 10` sub-case.
    pub param_a1: i32,
    /// `dword_7C3C10` language switch.
    pub dword_7c3c10: u32,
    /// `dword_7C4CE4` Tloc/branch index (0..=18 addresses the 19-byte stack
    /// copy; larger values read beyond it in the original and are outside
    /// this valid retail-state model).
    pub dword_7c4ce4: u32,
    /// Contents of local `v69` when the language switch hits its default.
    pub stale_prefix: String,
    pub gains: [f32; 12],
}

impl Default for Sub42Ad90Context {
    fn default() -> Self {
        Self {
            param_a1: 0,
            dword_7c3c10: 0,
            dword_7c4ce4: 0,
            stale_prefix: String::new(),
            gains: SUB_42AD90_GAIN_DUMP,
        }
    }
}

fn emit_42ad90(
    host: &mut impl Sub42Ad90Host,
    name: &str,
    id: i32,
    gains: &[f32; 12],
    scale: Option<f64>,
) -> u32 {
    host.call_4206f0(name, id, 0);
    host.call_4f7340();
    let gain = sub_42ad90_gain(gains, scale);
    host.call_4e7b80(gain)
}

/// Full `sub_42AD90` model.  Returns the value returned by the last
/// `sub_4E7B80` call.
pub fn sub_42ad90_upgrade(ctx: &Sub42Ad90Context, host: &mut impl Sub42Ad90Host) -> u32 {
    let mut prefix = ctx.stale_prefix.clone();
    match ctx.dword_7c3c10 {
        0 | 3 | 4 | 5 => {
            let root = host.call_4fc9d0(7);
            let dir = if ctx.dword_7c4ce4 == 0 || ctx.dword_7c4ce4 == 5 {
                "British\\"
            } else {
                "English\\"
            };
            prefix = format!("{root}{dir}");
        }
        1 => {
            let root = host.call_4fc9d0(7);
            prefix = format!("{root}German\\");
        }
        2 => {
            let root = host.call_4fc9d0(7);
            prefix = format!("{root}French\\");
        }
        _ => {}
    }

    let (n1, n2, n3, n4, n5) = if ctx.dword_7c4ce4 < 10 {
        if ctx.param_a1 == 1 {
            ("officerA", "officerB", "officerC", "dispA", "helicop")
        } else {
            ("officerD", "officerE", "officerF", "dispA", "helicop")
        }
    } else {
        ("officer1", "officer2", "officer3", "dispatch", "helicop")
    };

    let gains = &ctx.gains;
    let _ = emit_42ad90(host, &format!("{prefix}{n1}"), 11, gains, None);
    let _ = emit_42ad90(host, &format!("{prefix}{n2}"), 12, gains, Some(0.1));
    let _ = emit_42ad90(host, &format!("{prefix}{n3}"), 13, gains, Some(0.2));
    let _ = emit_42ad90(host, &format!("{prefix}{n4}"), 14, gains, Some(0.3));
    let _ = emit_42ad90(host, &format!("{prefix}{n5}"), 27, gains, Some(0.4));

    let tloc = SUB_42AD90_TLOC_TABLE[ctx.dword_7c4ce4 as usize];
    for (label, id, scale) in [
        ("C1Tloc", 23, Some(0.5)),
        ("C2Tloc", 24, Some(0.6)),
        ("C3Tloc", 25, Some(0.6)),
        ("DpTloc", 26, Some(0.7)),
        ("HCTloc", 28, Some(0.8)),
    ] {
        let name = format!("{prefix}{label}{tloc:02}");
        let _ = emit_42ad90(host, &name, id, gains, scale);
    }

    let siren_root = host.call_4fc9d0(6);
    let _ = emit_42ad90(host, &format!("{siren_root}siren"), 5, gains, Some(0.9));

    let counter = host.call_5474d8();
    let cops = counter % 6 + 1;
    emit_42ad90(host, &format!("{prefix}copspch{cops}"), 8, gains, None)
}

/// Host boundary for `sub_42B920`.
pub trait Sub42b920Host {
    /// `sub_4FC9D0(EAX=index)`.
    fn call_4fc9d0(&mut self, index: u32) -> String;
    /// `sub_472690(EAX=car_index, EDX=buffer)`: return the formatted path.
    fn call_472690(&mut self, racer: i32) -> String;
    /// `sub_4A0540(EAX=path)`: normalize the buffer in place.
    fn call_4a0540(&mut self, path: &mut String);
    /// `sub_42FA90(EAX=path, EDX=a2)`.
    fn call_42fa90(&mut self, path: &str, a2: i32);
    /// `sub_42AA20(EAX=path, EDX=a2)`.
    fn call_42aa20(&mut self, path: &str, a2: i32);
    /// `*sub_472920(EAX=car_index)`: the first dword of the resolved racer
    /// object, used as the index into `dword_5AE9C4` / `dword_5AEA8C`.
    fn racer_object_word(&mut self, racer: i32) -> u32;
    /// `sub_4206F0(EAX=name, EDX=id, EBX=ebx)`.
    fn call_4206f0(&mut self, name: &str, id: i32, ebx: i32);
    /// `sub_4F7340()`.
    fn call_4f7340(&mut self);
    /// `sub_4E7B80(float)`; the returned value becomes `sub_42B920`'s EAX.
    fn call_4e7b80(&mut self, value: f32) -> u32;
}

/// Inputs and globals read/written by `sub_42B920`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub42b920Context {
    pub dword_7c3c10: u32,
    pub dword_7c4bec: u32,
    /// 0..=18 addresses the 19-byte Tloc and `dword_5AE978` tables.
    pub dword_7c4ce4: u32,
    pub dword_7c4d24: u32,
    pub dword_7c4d54: u32,
    pub dword_7c4ec8: i32,
    pub dword_7c4de8: i32,
    /// Global class table; at least `28 * 8` entries are consumed.
    pub dword_7c4d78: Vec<i32>,
    pub dword_689fbc: i32,
    pub dword_7c4cfc: u32,
    pub dword_7c4cf8: u32,
    /// Local `v137` contents when the language switch hits its default.
    pub stale_prefix: String,
    /// Local `v138[dword_7C3C10+65]` suffix when the index is outside the
    /// seven-entry pointer table copied from `off_5AED34`.
    pub stale_suffix: String,
    pub dword_5cefe0: u32,
    pub dword_5cefe4: u32,
    pub dword_5cefe8: u32,
    pub dword_5cefec: u32,
    pub gains: [f32; 12],
}

impl Default for Sub42b920Context {
    fn default() -> Self {
        Self {
            dword_7c3c10: 0,
            dword_7c4bec: 0,
            dword_7c4ce4: 0,
            dword_7c4d24: 0,
            dword_7c4d54: 0,
            dword_7c4ec8: -1,
            dword_7c4de8: -1,
            dword_7c4d78: vec![-1; 28 * 8],
            dword_689fbc: -1,
            dword_7c4cfc: 0,
            dword_7c4cf8: 0,
            stale_prefix: String::new(),
            stale_suffix: String::new(),
            dword_5cefe0: 0,
            dword_5cefe4: 0,
            dword_5cefe8: 0,
            dword_5cefec: 0,
            gains: SUB_42AD90_GAIN_DUMP,
        }
    }
}

/// Globals written by `sub_42B920` plus its return value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub42b920Outcome {
    pub dword_5cefe0: u32,
    pub dword_5cefe4: u32,
    pub dword_5cefe8: u32,
    pub dword_5cefec: u32,
    pub returned: u32,
}

fn checked_car(raw: i32, sentinel: i32) -> i32 {
    if raw < 0 || raw > 0x31 || raw == sentinel {
        0
    } else {
        raw
    }
}

enum CarCall {
    Relocate(i32),
    Bank(i32),
}

fn run_car_display(host: &mut impl Sub42b920Host, racer: i32, call: CarCall) -> String {
    let mut path = host.call_472690(racer);
    host.call_4a0540(&mut path);
    path.push_str("car");
    match call {
        CarCall::Relocate(a2) => host.call_42fa90(&path, a2),
        CarCall::Bank(a2) => host.call_42aa20(&path, a2),
    }
    path
}

/// Full `sub_42B920` model.
pub fn sub_42b920_upgrade(
    ctx: &Sub42b920Context,
    host: &mut impl Sub42b920Host,
) -> Sub42b920Outcome {
    let mut outcome = Sub42b920Outcome {
        dword_5cefe0: ctx.dword_5cefe0,
        dword_5cefe4: ctx.dword_5cefe4,
        dword_5cefe8: ctx.dword_5cefe8,
        dword_5cefec: ctx.dword_5cefec,
        returned: 0,
    };
    let gains = &ctx.gains;

    let mut prefix = ctx.stale_prefix.clone();
    let mut suffix = ctx.stale_suffix.clone();
    if ctx.dword_7c3c10 <= 5 {
        let root = host.call_4fc9d0(7);
        prefix = format!(
            "{root}{}",
            SUB_42B920_LANGUAGE_DIR[ctx.dword_7c3c10 as usize]
        );
        suffix = SUB_42B920_LANGUAGE_SUFFIX[ctx.dword_7c3c10 as usize].to_string();
    } else if (ctx.dword_7c3c10 as usize) < SUB_42B920_LANGUAGE_SUFFIX.len() {
        suffix = SUB_42B920_LANGUAGE_SUFFIX[ctx.dword_7c3c10 as usize].to_string();
    }

    if ctx.dword_7c4bec == 1 {
        // First car: dword_7C4D78[0], always sub_42FA90(path, 0).
        let racer = ctx.dword_7c4d78[0];
        let index = host.racer_object_word(racer);
        outcome.dword_5cefe0 = SUB_42B920_TABLE_5AE9C4[index as usize];
        run_car_display(host, racer, CarCall::Relocate(0));
        outcome.returned = host.call_4e7b80(sub_42b920_gain(gains, Some(0.1)));

        // Second car: dword_7C4DE8, sub_42FA90(path, 1).
        let racer = ctx.dword_7c4de8;
        let index = host.racer_object_word(racer);
        outcome.dword_5cefe4 = SUB_42B920_TABLE_5AE9C4[index as usize];
        run_car_display(host, racer, CarCall::Relocate(1));
        outcome.returned = host.call_4e7b80(sub_42b920_gain(gains, Some(0.2)));

        // Third car: dword_7C4EC8 when dword_7C4D54 != 0 else 0, then the
        // signed 0..=0x31 / sentinel guard, then sub_42AA20(path, 1).
        let raw = if ctx.dword_7c4d54 != 0 {
            ctx.dword_7c4ec8
        } else {
            0
        };
        let racer = checked_car(raw, ctx.dword_689fbc);
        let index = host.racer_object_word(racer);
        outcome.dword_5cefe8 = SUB_42B920_TABLE_5AEA8C[index as usize];
        run_car_display(host, racer, CarCall::Bank(1));
        outcome.returned = host.call_4e7b80(sub_42b920_gain(gains, Some(0.3)));
    } else {
        // First car: dword_7C4D78[28 * dword_7C4D24], not bounds checked.
        let racer = ctx.dword_7c4d78[28 * ctx.dword_7c4d24 as usize];
        let index = host.racer_object_word(racer);
        outcome.dword_5cefe0 = SUB_42B920_TABLE_5AE9C4[index as usize];
        run_car_display(host, racer, CarCall::Relocate(0));
        outcome.returned = host.call_4e7b80(sub_42b920_gain(gains, Some(0.1)));

        // Second car: the other class slot (28 when dword_7C4D24 == 0,
        // otherwise 0), then the same guard and sub_42AA20(path, 1).
        let table_index = if ctx.dword_7c4d24 == 0 { 28 } else { 0 };
        let raw = ctx.dword_7c4d78[table_index];
        let racer = checked_car(raw, ctx.dword_689fbc);
        let index = host.racer_object_word(racer);
        outcome.dword_5cefe8 = SUB_42B920_TABLE_5AEA8C[index as usize];
        run_car_display(host, racer, CarCall::Bank(1));
        outcome.returned = host.call_4e7b80(sub_42b920_gain(gains, Some(0.2)));
    }

    // 0x42C04A compares dword_7C4BF4 with 3 but has no conditional jump;
    // both paths continue identically into this refresh.
    host.call_4f7340();

    // "Gen": sub_4FC9D0(6) + "Gen", id 2, then a 4F7340 refresh.
    let sfx_root = host.call_4fc9d0(6);
    host.call_4206f0(&format!("{sfx_root}Gen"), 2, 0);
    host.call_4f7340();

    // "cnt": language prefix + "cnt" + suffix-language, id 6.
    host.call_4206f0(&format!("{prefix}cnt{suffix}"), 6, 0);
    outcome.returned = host.call_4e7b80(sub_42b920_gain(gains, Some(0.4)));
    host.call_4f7340();

    // "lap": language prefix + "lap" + suffix-language, id 7.
    host.call_4206f0(&format!("{prefix}lap{suffix}"), 7, 0);
    outcome.returned = host.call_4e7b80(sub_42b920_gain(gains, Some(0.5)));
    host.call_4f7340();

    // "tram": a fresh sub_4FC9D0(6), "%stram%02d" with the Tloc byte, then
    // the dword_7C4CFC / dword_7C4CF8 weather suffix, id 3.
    let tram_root = host.call_4fc9d0(6);
    let tloc = SUB_42B920_TLOC_TABLE[ctx.dword_7c4ce4 as usize];
    let mut tram = format!("{tram_root}tram{tloc:02}");
    if ctx.dword_7c4cfc != 0 && ctx.dword_7c4cf8 != 0 {
        tram.push_str("nw");
    } else if ctx.dword_7c4cfc != 0 {
        tram.push('w');
    } else if ctx.dword_7c4cf8 != 0 {
        tram.push('n');
    }
    host.call_4206f0(&tram, 3, 0);
    outcome.returned = host.call_4e7b80(sub_42b920_gain(gains, Some(0.7)));
    outcome.dword_5cefec = SUB_42B920_TABLE_5AE978[ctx.dword_7c4ce4 as usize];
    host.call_4f7340();

    // "rain": sub_4FC9D0(6) + "rain", id 4, refresh before the gain.
    let rain_root = host.call_4fc9d0(6);
    host.call_4206f0(&format!("{rain_root}rain"), 4, 0);
    host.call_4f7340();
    outcome.returned = host.call_4e7b80(sub_42b920_gain(gains, Some(0.8)));

    // "vocasst": language prefix + "vocasst", id 10, refresh and the final
    // unscaled sum of the first ten gains plus the eleventh gain.
    host.call_4206f0(&format!("{prefix}vocasst"), 10, 0);
    host.call_4f7340();
    outcome.returned = host.call_4e7b80(sub_42b920_gain(gains, None));
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Record42ad90 {
        lookups: Vec<u32>,
        displays: Vec<(String, i32, i32)>,
        refreshes: usize,
        gains: Vec<f32>,
        counter_calls: usize,
        counter: u32,
        events: Vec<&'static str>,
        next_gain_return: u32,
    }

    impl Sub42Ad90Host for Record42ad90 {
        fn call_4fc9d0(&mut self, index: u32) -> String {
            self.lookups.push(index);
            self.events.push("4fc9d0");
            match index {
                7 => "Data\\Audio\\Speech\\".to_string(),
                6 => "Data\\Audio\\SFX\\".to_string(),
                other => format!("prefix{other}\\"),
            }
        }

        fn call_4206f0(&mut self, name: &str, id: i32, ebx: i32) {
            self.displays.push((name.to_string(), id, ebx));
            self.events.push("4206f0");
        }

        fn call_4f7340(&mut self) {
            self.refreshes += 1;
            self.events.push("4f7340");
        }

        fn call_4e7b80(&mut self, value: f32) -> u32 {
            self.gains.push(value);
            self.events.push("4e7b80");
            let result = self.next_gain_return;
            self.next_gain_return = self.next_gain_return.wrapping_add(1);
            result
        }

        fn call_5474d8(&mut self) -> u32 {
            self.counter_calls += 1;
            self.events.push("5474d8");
            self.counter
        }
    }

    fn ad90_names(host: &Record42ad90) -> Vec<String> {
        host.displays.iter().map(|d| d.0.clone()).collect()
    }

    fn ad90_ids(host: &Record42ad90) -> Vec<i32> {
        host.displays.iter().map(|d| d.1).collect()
    }

    #[test]
    fn sub_42ad90_upgrade_language_prefixes_and_stale_default() {
        let cases = [
            (0u32, 1u32, "English\\"),
            (0, 0, "British\\"),
            (0, 5, "British\\"),
            (1, 1, "German\\"),
            (2, 1, "French\\"),
            (3, 1, "English\\"),
            (3, 0, "British\\"),
            (4, 5, "British\\"),
            (5, 0, "British\\"),
            (5, 1, "English\\"),
        ];
        for (lang, ce4, dir) in cases {
            let ctx = Sub42Ad90Context {
                param_a1: 1,
                dword_7c3c10: lang,
                dword_7c4ce4: ce4,
                ..Default::default()
            };
            let mut host = Record42ad90::default();
            sub_42ad90_upgrade(&ctx, &mut host);
            assert_eq!(host.lookups, vec![7, 6], "lang={lang} ce4={ce4}");
            assert_eq!(
                host.displays[0].0,
                format!("Data\\Audio\\Speech\\{dir}officerA"),
                "lang={lang} ce4={ce4}"
            );
            assert_eq!(host.displays.len(), 12);
        }

        // Switch default: the decompiler leaves v69 untouched and no
        // sub_4FC9D0(7) call happens; the siren still fetches slot 6.
        let ctx = Sub42Ad90Context {
            param_a1: 0,
            dword_7c3c10: 7,
            dword_7c4ce4: 1,
            stale_prefix: "Stale\\".to_string(),
            ..Default::default()
        };
        let mut host = Record42ad90::default();
        sub_42ad90_upgrade(&ctx, &mut host);
        assert_eq!(host.lookups, vec![6]);
        assert_eq!(host.displays[0].0, "Stale\\officerD");
        assert_eq!(host.displays[1].0, "Stale\\officerE");
        assert_eq!(host.displays[2].0, "Stale\\officerF");
        assert_eq!(host.displays[3].0, "Stale\\dispA");
        assert_eq!(host.displays[10].0, "Data\\Audio\\SFX\\siren");
    }

    #[test]
    fn sub_42ad90_upgrade_sub_branches_tloc_and_counter() {
        assert_eq!(
            SUB_42AD90_TLOC_TABLE,
            [12, 15, 10, 13, 16, 14, 11, 0, 0, 0, 0, 1, 2, 3, 0, 1, 2, 3, 8]
        );
        let ids = [11, 12, 13, 14, 27, 23, 24, 25, 26, 28, 5, 8];
        for ce4 in 0..19u32 {
            for a1 in [1, 2] {
                let ctx = Sub42Ad90Context {
                    param_a1: a1,
                    dword_7c3c10: 0,
                    dword_7c4ce4: ce4,
                    ..Default::default()
                };
                let mut host = Record42ad90::default();
                let ret = sub_42ad90_upgrade(&ctx, &mut host);
                let dir = if ce4 == 0 || ce4 == 5 {
                    "British\\"
                } else {
                    "English\\"
                };
                let p = format!("Data\\Audio\\Speech\\{dir}");
                let (a, b, c, d, e) = if ce4 < 10 {
                    if a1 == 1 {
                        ("officerA", "officerB", "officerC", "dispA", "helicop")
                    } else {
                        ("officerD", "officerE", "officerF", "dispA", "helicop")
                    }
                } else {
                    ("officer1", "officer2", "officer3", "dispatch", "helicop")
                };
                let t = SUB_42AD90_TLOC_TABLE[ce4 as usize];
                let expected = vec![
                    format!("{p}{a}"),
                    format!("{p}{b}"),
                    format!("{p}{c}"),
                    format!("{p}{d}"),
                    format!("{p}{e}"),
                    format!("{p}C1Tloc{t:02}"),
                    format!("{p}C2Tloc{t:02}"),
                    format!("{p}C3Tloc{t:02}"),
                    format!("{p}DpTloc{t:02}"),
                    format!("{p}HCTloc{t:02}"),
                    "Data\\Audio\\SFX\\siren".to_string(),
                    format!("{p}copspch1"),
                ];
                assert_eq!(ad90_names(&host), expected, "ce4={ce4} a1={a1}");
                assert_eq!(ad90_ids(&host), ids);
                assert!(host.displays.iter().all(|d| d.2 == 0));
                assert_eq!(host.refreshes, 12);
                assert_eq!(ret, 11);
            }
        }

        // `div edi` divides 0:eax because EDX is zeroed before the
        // EDX-preserving sub_4E7B80 call and sub_5474D8 preserves EDX.
        for (counter, expected) in [(0u32, 1u32), (5, 6), (6, 1), (u32::MAX, 4)] {
            let ctx = Sub42Ad90Context {
                param_a1: 1,
                dword_7c3c10: 0,
                dword_7c4ce4: 1,
                ..Default::default()
            };
            let mut host = Record42ad90 {
                counter,
                ..Default::default()
            };
            sub_42ad90_upgrade(&ctx, &mut host);
            assert_eq!(
                host.displays.last().unwrap().0,
                format!("Data\\Audio\\Speech\\English\\copspch{expected}"),
                "counter={counter}"
            );
        }
    }

    #[test]
    fn sub_42ad90_upgrade_call_order_and_gain_chain() {
        let ctx = Sub42Ad90Context {
            param_a1: 1,
            dword_7c3c10: 0,
            dword_7c4ce4: 10,
            ..Default::default()
        };
        let mut host = Record42ad90 {
            next_gain_return: 100,
            ..Default::default()
        };
        let ret = sub_42ad90_upgrade(&ctx, &mut host);
        assert_eq!(ret, 111);
        let p = "Data\\Audio\\Speech\\English\\";
        let expected_names = vec![
            format!("{p}officer1"),
            format!("{p}officer2"),
            format!("{p}officer3"),
            format!("{p}dispatch"),
            format!("{p}helicop"),
            format!("{p}C1Tloc00"),
            format!("{p}C2Tloc00"),
            format!("{p}C3Tloc00"),
            format!("{p}DpTloc00"),
            format!("{p}HCTloc00"),
            "Data\\Audio\\SFX\\siren".to_string(),
            format!("{p}copspch1"),
        ];
        assert_eq!(ad90_names(&host), expected_names);
        assert_eq!(
            ad90_ids(&host),
            [11, 12, 13, 14, 27, 23, 24, 25, 26, 28, 5, 8]
        );
        let bits: Vec<u32> = host.gains.iter().map(|g| g.to_bits()).collect();
        assert_eq!(
            bits,
            [
                81.0f32.to_bits(),
                82.0f32.to_bits(),
                83.0f32.to_bits(),
                84.0f32.to_bits(),
                85.0f32.to_bits(),
                86.0f32.to_bits(),
                87.0f32.to_bits(),
                87.0f32.to_bits(),
                88.0f32.to_bits(),
                89.0f32.to_bits(),
                90.0f32.to_bits(),
                81.0f32.to_bits(),
            ]
        );
        assert_eq!(host.refreshes, 12);
        assert_eq!(host.counter_calls, 1);
        let mut expected_events = vec!["4fc9d0"];
        for _ in 0..10 {
            expected_events.extend(["4206f0", "4f7340", "4e7b80"]);
        }
        expected_events.extend([
            "4fc9d0", "4206f0", "4f7340", "4e7b80", "5474d8", "4206f0", "4f7340", "4e7b80",
        ]);
        assert_eq!(host.events, expected_events);

        // Synthetic gains prove first-eleven sum plus scaled twelfth.
        let mut synth = ctx.clone();
        synth.gains = [
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
        ];
        let mut host = Record42ad90::default();
        sub_42ad90_upgrade(&synth, &mut host);
        let bits: Vec<u32> = host.gains.iter().map(|g| g.to_bits()).collect();
        assert_eq!(
            bits,
            [
                0x4284_0000u32,
                0x4286_6666,
                0x4288_cccd,
                0x428b_3333,
                0x428d_999a,
                0x4290_0000,
                0x4292_6666,
                0x4292_6666,
                0x4294_cccd,
                0x4297_3333,
                0x4299_999a,
                0x4284_0000,
            ]
        );
    }

    #[derive(Default)]
    struct Record42b920 {
        lookups: Vec<u32>,
        car_path_requests: Vec<i32>,
        normalizations: Vec<(String, String)>,
        engine_calls: Vec<(String, i32)>,
        bank_calls: Vec<(String, i32)>,
        racer_lookups: Vec<i32>,
        racer_words: Vec<u32>,
        displays: Vec<(String, i32, i32)>,
        refreshes: usize,
        gains: Vec<u32>,
        events: Vec<&'static str>,
        next_gain_return: u32,
    }

    impl Sub42b920Host for Record42b920 {
        fn call_4fc9d0(&mut self, index: u32) -> String {
            self.lookups.push(index);
            self.events.push("4fc9d0");
            match index {
                7 => "Data\\Audio\\Speech\\".to_string(),
                6 => "Data\\Audio\\SFX\\".to_string(),
                other => format!("prefix{other}\\"),
            }
        }

        fn call_472690(&mut self, racer: i32) -> String {
            self.car_path_requests.push(racer);
            self.events.push("472690");
            format!("Cars\\racer{racer}.fce")
        }

        fn call_4a0540(&mut self, path: &mut String) {
            let before = path.clone();
            sub_4a0540_append_backslash(path);
            self.normalizations.push((before, path.clone()));
            self.events.push("4a0540");
        }

        fn call_42fa90(&mut self, path: &str, a2: i32) {
            self.engine_calls.push((path.to_string(), a2));
            self.events.push("42fa90");
        }

        fn call_42aa20(&mut self, path: &str, a2: i32) {
            self.bank_calls.push((path.to_string(), a2));
            self.events.push("42aa20");
        }

        fn racer_object_word(&mut self, racer: i32) -> u32 {
            self.racer_lookups.push(racer);
            self.events.push("472920");
            if racer >= 0 {
                self.racer_words.get(racer as usize).copied().unwrap_or(0)
            } else {
                0
            }
        }

        fn call_4206f0(&mut self, name: &str, id: i32, ebx: i32) {
            self.displays.push((name.to_string(), id, ebx));
            self.events.push("4206f0");
        }

        fn call_4f7340(&mut self) {
            self.refreshes += 1;
            self.events.push("4f7340");
        }

        fn call_4e7b80(&mut self, value: f32) -> u32 {
            self.gains.push(value.to_bits());
            self.events.push("4e7b80");
            let result = self.next_gain_return;
            self.next_gain_return = self.next_gain_return.wrapping_add(1);
            result
        }
    }

    fn b920_names(host: &Record42b920) -> Vec<String> {
        host.displays.iter().map(|d| d.0.clone()).collect()
    }

    fn b920_ids(host: &Record42b920) -> Vec<i32> {
        host.displays.iter().map(|d| d.1).collect()
    }

    #[test]
    fn sub_42b920_upgrade_language_prefixes_and_suffixes() {
        let dirs = [
            "English\\",
            "German\\",
            "French\\",
            "Spanish\\",
            "Italian\\",
            "Swedish\\",
        ];
        let suffixes = ["eng", "ger", "frn", "spn", "itl", "eng"];
        for lang in 0..6u32 {
            let mut ctx = Sub42b920Context {
                dword_7c3c10: lang,
                dword_7c4ce4: 12,
                ..Default::default()
            };
            ctx.dword_7c4d78[0] = 1;
            ctx.dword_7c4d78[28] = 2;
            let mut host = Record42b920::default();
            host.racer_words = vec![0, 0, 0];
            sub_42b920_upgrade(&ctx, &mut host);
            assert_eq!(host.lookups, vec![7, 6, 6, 6], "lang={lang}");
            let speech = format!("Data\\Audio\\Speech\\{}", dirs[lang as usize]);
            let suffix = suffixes[lang as usize];
            let expected = vec![
                "Data\\Audio\\SFX\\Gen".to_string(),
                format!("{speech}cnt{suffix}"),
                format!("{speech}lap{suffix}"),
                "Data\\Audio\\SFX\\tram02".to_string(),
                "Data\\Audio\\SFX\\rain".to_string(),
                format!("{speech}vocasst"),
            ];
            assert_eq!(b920_names(&host), expected, "lang={lang}");
            assert_eq!(b920_ids(&host), [2, 6, 7, 3, 4, 10]);
            assert!(host.displays.iter().all(|d| d.2 == 0));
        }

        // Default switch: v137 stays stale and no slot-7 lookup occurs.
        // dword_7C3C10=6 still finds the seventh pointer ("eng") copied from
        // off_5AED34; dword_7C3C10=7 models the stale out-of-table read.
        for (lang, stale_suffix, effective_suffix) in [(6u32, "zzz", "eng"), (7, "stale", "stale")]
        {
            let mut ctx = Sub42b920Context {
                dword_7c3c10: lang,
                dword_7c4ce4: 12,
                stale_prefix: "Stale\\".to_string(),
                stale_suffix: stale_suffix.to_string(),
                ..Default::default()
            };
            ctx.dword_7c4d78[0] = 1;
            ctx.dword_7c4d78[28] = 2;
            let mut host = Record42b920::default();
            host.racer_words = vec![0, 0, 0];
            sub_42b920_upgrade(&ctx, &mut host);
            assert_eq!(host.lookups, vec![6, 6, 6], "lang={lang}");
            assert_eq!(host.displays[1].0, format!("Stale\\cnt{effective_suffix}"));
            assert_eq!(host.displays[2].0, format!("Stale\\lap{effective_suffix}"));
            assert_eq!(host.displays[5].0, "Stale\\vocasst");
        }
    }

    #[test]
    fn sub_42b920_upgrade_bec1_car_subcases_globals_and_args() {
        let mut ctx = Sub42b920Context {
            dword_7c4bec: 1,
            dword_7c4ce4: 10,
            dword_7c4d54: 1,
            dword_7c4ec8: 7,
            dword_7c4de8: 5,
            dword_7c4cfc: 1,
            dword_7c4cf8: 1,
            dword_689fbc: 99,
            ..Default::default()
        };
        ctx.dword_7c4d78[0] = 3;
        let mut host = Record42b920 {
            next_gain_return: 100,
            ..Default::default()
        };
        host.racer_words = vec![0; 10];
        host.racer_words[3] = 10;
        host.racer_words[5] = 20;
        host.racer_words[7] = 30;
        let out = sub_42b920_upgrade(&ctx, &mut host);
        assert_eq!(host.racer_lookups, [3, 5, 7]);
        assert_eq!(host.car_path_requests, [3, 5, 7]);
        assert_eq!(out.dword_5cefe0, SUB_42B920_TABLE_5AE9C4[10]);
        assert_eq!(out.dword_5cefe4, SUB_42B920_TABLE_5AE9C4[20]);
        assert_eq!(out.dword_5cefe8, SUB_42B920_TABLE_5AEA8C[30]);
        assert_eq!(out.dword_5cefec, SUB_42B920_TABLE_5AE978[10]);
        assert_eq!(out.returned, 107);
        assert_eq!(host.refreshes, 7);
        assert_eq!(b920_ids(&host), [2, 6, 7, 3, 4, 10]);
        assert_eq!(
            host.engine_calls,
            [
                ("Cars\\racer3.fce\\car".to_string(), 0),
                ("Cars\\racer5.fce\\car".to_string(), 1),
            ]
        );
        assert_eq!(host.bank_calls, [("Cars\\racer7.fce\\car".to_string(), 1)]);
        assert_eq!(host.normalizations.len(), 3);
        assert_eq!(
            host.normalizations[0],
            (
                "Cars\\racer3.fce".to_string(),
                "Cars\\racer3.fce\\".to_string()
            )
        );
        assert_eq!(
            host.gains,
            [
                0x427f_999au32,
                0x4283_999a,
                0x4287_6666,
                0x428b_3333,
                0x428f_0000,
                0x4296_999a,
                0x429a_6666,
                0x42a2_0000,
            ]
        );
        assert_eq!(host.displays[3].0, "Data\\Audio\\SFX\\tram00nw");
        assert_eq!(
            host.events,
            [
                "4fc9d0", "472920", "472690", "4a0540", "42fa90", "4e7b80", "472920", "472690",
                "4a0540", "42fa90", "4e7b80", "472920", "472690", "4a0540", "42aa20", "4e7b80",
                "4f7340", "4fc9d0", "4206f0", "4f7340", "4206f0", "4e7b80", "4f7340", "4206f0",
                "4e7b80", "4f7340", "4fc9d0", "4206f0", "4e7b80", "4f7340", "4fc9d0", "4206f0",
                "4f7340", "4e7b80", "4206f0", "4f7340", "4e7b80",
            ]
        );

        // The first two cars have no range check at all.
        let mut first_two = ctx.clone();
        first_two.dword_7c4d78[0] = -1;
        first_two.dword_7c4de8 = 50;
        let mut host = Record42b920::default();
        host.racer_words = vec![0; 10];
        sub_42b920_upgrade(&first_two, &mut host);
        assert_eq!(host.racer_lookups[..2], [-1, 50]);
        assert_eq!(host.car_path_requests[..2], [-1, 50]);

        // Third car guard: <0, >0x31 and the sentinel collapse to 0.
        for (d54, ec8, sentinel, expected) in [
            (0u32, 7i32, 99i32, 0i32),
            (1, 50, 99, 0),
            (1, -1, 99, 0),
            (1, 99, 99, 0),
            (1, 49, 99, 49),
        ] {
            let mut guarded = ctx.clone();
            guarded.dword_7c4d54 = d54;
            guarded.dword_7c4ec8 = ec8;
            guarded.dword_689fbc = sentinel;
            let mut host = Record42b920::default();
            host.racer_words = vec![0; 10];
            sub_42b920_upgrade(&guarded, &mut host);
            assert_eq!(
                host.racer_lookups[2], expected,
                "d54={d54} ec8={ec8} sentinel={sentinel}"
            );
        }
    }

    #[test]
    fn sub_42b920_upgrade_else_car_subcases_globals_and_args() {
        let mut ctx = Sub42b920Context {
            dword_7c4bec: 0,
            dword_7c4d24: 2,
            dword_7c4ce4: 10,
            dword_5cefe0: 111,
            dword_5cefe4: 0xABCD_EF01,
            dword_5cefe8: 222,
            dword_5cefec: 333,
            dword_689fbc: 99,
            ..Default::default()
        };
        ctx.dword_7c4d78[28 * 2] = 4;
        ctx.dword_7c4d78[0] = 6;
        let mut host = Record42b920 {
            next_gain_return: 100,
            ..Default::default()
        };
        host.racer_words = vec![0; 10];
        host.racer_words[4] = 11;
        host.racer_words[6] = 22;
        let out = sub_42b920_upgrade(&ctx, &mut host);
        assert_eq!(host.racer_lookups, [4, 6]);
        assert_eq!(host.car_path_requests, [4, 6]);
        assert_eq!(out.dword_5cefe0, SUB_42B920_TABLE_5AE9C4[11]);
        assert_eq!(out.dword_5cefe4, 0xABCD_EF01);
        assert_eq!(out.dword_5cefe8, SUB_42B920_TABLE_5AEA8C[22]);
        assert_eq!(out.dword_5cefec, SUB_42B920_TABLE_5AE978[10]);
        assert_eq!(out.returned, 106);
        assert_eq!(host.refreshes, 7);
        assert_eq!(b920_ids(&host), [2, 6, 7, 3, 4, 10]);
        assert_eq!(
            host.engine_calls,
            [("Cars\\racer4.fce\\car".to_string(), 0)]
        );
        assert_eq!(host.bank_calls, [("Cars\\racer6.fce\\car".to_string(), 1)]);
        assert_eq!(
            host.gains,
            [
                0x427f_999au32,
                0x4283_999a,
                0x428b_3333,
                0x428f_0000,
                0x4296_999a,
                0x429a_6666,
                0x42a2_0000,
            ]
        );
        assert_eq!(host.gains.len(), 7);
        assert_eq!(
            host.events,
            [
                "4fc9d0", "472920", "472690", "4a0540", "42fa90", "4e7b80", "472920", "472690",
                "4a0540", "42aa20", "4e7b80", "4f7340", "4fc9d0", "4206f0", "4f7340", "4206f0",
                "4e7b80", "4f7340", "4206f0", "4e7b80", "4f7340", "4fc9d0", "4206f0", "4e7b80",
                "4f7340", "4fc9d0", "4206f0", "4f7340", "4e7b80", "4206f0", "4f7340", "4e7b80",
            ]
        );

        // dword_7C4D24==0 selects table[0] for car1 and table[28] for
        // car2; non-zero selects table[28*d24] and table[0].
        let mut zero = ctx.clone();
        zero.dword_7c4d78[0] = 8;
        zero.dword_7c4d78[28] = 9;
        zero.dword_7c4d78[28 * 2] = 10;
        let mut host = Record42b920::default();
        host.racer_words = vec![0; 10];
        sub_42b920_upgrade(&zero, &mut host);
        assert_eq!(host.racer_lookups, [10, 8]);
        zero.dword_7c4d24 = 0;
        let mut host = Record42b920::default();
        host.racer_words = vec![0; 10];
        sub_42b920_upgrade(&zero, &mut host);
        assert_eq!(host.racer_lookups, [8, 9]);

        // Only the second car goes through the range/sentinel guard.
        for (raw, expected) in [(50i32, 0i32), (-1, 0), (99, 0), (49, 49)] {
            let mut guarded = ctx.clone();
            guarded.dword_7c4d78[0] = raw;
            let mut host = Record42b920::default();
            host.racer_words = vec![0; 10];
            sub_42b920_upgrade(&guarded, &mut host);
            assert_eq!(host.racer_lookups[1], expected, "raw={raw}");
        }
        let mut unchecked = ctx.clone();
        unchecked.dword_7c4d78[28 * 2] = 75;
        let mut host = Record42b920::default();
        host.racer_words = vec![0; 10];
        sub_42b920_upgrade(&unchecked, &mut host);
        assert_eq!(host.racer_lookups[0], 75);
    }

    #[test]
    fn sub_42b920_upgrade_tram_weather_tloc_and_rain_table() {
        assert_eq!(
            SUB_42B920_TLOC_TABLE,
            [12, 15, 10, 13, 16, 14, 11, 17, 17, 17, 0, 1, 2, 3, 4, 5, 6, 7, 8]
        );
        assert_eq!(
            SUB_42B920_TABLE_5AE978,
            [
                0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x4b, 0x3f, 0x3f, 0x4b,
                0x4b, 0x4b, 0x2d, 0x4b, 0x4b
            ]
        );
        assert_eq!(
            SUB_42B920_LANGUAGE_SUFFIX,
            ["eng", "ger", "frn", "spn", "itl", "eng", "eng"]
        );
        assert_eq!(SUB_42B920_TABLE_5AE9C4.len(), 50);
        assert_eq!(SUB_42B920_TABLE_5AEA8C.len(), 50);
        assert_eq!(SUB_42B920_TABLE_5AE9C4[49], 0x46);
        assert_eq!(SUB_42B920_TABLE_5AEA8C[31], 0x3c);

        for ce4 in 0..19u32 {
            let mut ctx = Sub42b920Context {
                dword_7c4ce4: ce4,
                ..Default::default()
            };
            ctx.dword_7c4d78[0] = 1;
            ctx.dword_7c4d78[28] = 2;
            let mut host = Record42b920::default();
            host.racer_words = vec![0, 0, 0];
            let out = sub_42b920_upgrade(&ctx, &mut host);
            let t = SUB_42B920_TLOC_TABLE[ce4 as usize];
            assert_eq!(
                host.displays[3].0,
                format!("Data\\Audio\\SFX\\tram{t:02}"),
                "ce4={ce4}"
            );
            assert_eq!(host.displays[3].1, 3);
            assert_eq!(out.dword_5cefec, SUB_42B920_TABLE_5AE978[ce4 as usize]);
        }

        for (cfc, cf8, suffix) in [(0u32, 0u32, ""), (1, 0, "w"), (0, 1, "n"), (1, 1, "nw")] {
            let mut ctx = Sub42b920Context {
                dword_7c4ce4: 12,
                dword_7c4cfc: cfc,
                dword_7c4cf8: cf8,
                ..Default::default()
            };
            ctx.dword_7c4d78[0] = 1;
            ctx.dword_7c4d78[28] = 2;
            let mut host = Record42b920::default();
            host.racer_words = vec![0, 0, 0];
            sub_42b920_upgrade(&ctx, &mut host);
            assert_eq!(
                host.displays[3].0,
                format!("Data\\Audio\\SFX\\tram02{suffix}"),
                "cfc={cfc} cf8={cf8}"
            );
        }

        let mut path = String::new();
        sub_4a0540_append_backslash(&mut path);
        assert_eq!(path, "\\");
        let mut path = "abc\\".to_string();
        sub_4a0540_append_backslash(&mut path);
        assert_eq!(path, "abc\\");
        let mut path = "abc".to_string();
        sub_4a0540_append_backslash(&mut path);
        assert_eq!(path, "abc\\");
    }

    #[test]
    fn sub_42b920_upgrade_gain_chain_uses_5bcf24_not_5bcf28() {
        let mut ctx = Sub42b920Context {
            dword_7c4bec: 1,
            dword_7c4ce4: 10,
            dword_7c4d54: 1,
            dword_7c4ec8: 2,
            dword_7c4de8: 1,
            dword_689fbc: 99,
            gains: [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 1000.0,
            ],
            ..Default::default()
        };
        ctx.dword_7c4d78[0] = 0;
        let mut host = Record42b920::default();
        host.racer_words = vec![0; 10];
        let out = sub_42b920_upgrade(&ctx, &mut host);
        assert_eq!(out.returned, 7);
        assert_eq!(
            host.gains,
            [
                0x4260_6666u32,
                0x4264_cccd,
                0x4269_3333,
                0x426d_999a,
                0x4272_0000,
                0x427a_cccd,
                0x427f_3333,
                0x4284_0000,
            ]
        );

        // The twelfth gain (0x5BCF28) is never read by sub_42B920.
        let mut no_twelfth = ctx.clone();
        no_twelfth.gains[11] = 0.0;
        let mut host2 = Record42b920::default();
        host2.racer_words = vec![0; 10];
        sub_42b920_upgrade(&no_twelfth, &mut host2);
        assert_eq!(host2.gains, host.gains);

        // Changing gains[10] moves every non-final gain by 10*scale.
        let mut changed_eleventh = ctx.clone();
        changed_eleventh.gains[10] = 21.0;
        let mut host3 = Record42b920::default();
        host3.racer_words = vec![0; 10];
        sub_42b920_upgrade(&changed_eleventh, &mut host3);
        assert_eq!(host3.gains[1], 59.2f32.to_bits());
        assert_eq!(host3.gains[7], 76.0f32.to_bits());

        // Else branch: two car gains, then cnt/lap/tram/rain/vocasst.
        let mut other = ctx.clone();
        other.dword_7c4bec = 0;
        other.dword_7c4d24 = 0;
        other.dword_7c4d78[0] = 0;
        other.dword_7c4d78[28] = 1;
        let mut host4 = Record42b920::default();
        host4.racer_words = vec![0; 10];
        let out4 = sub_42b920_upgrade(&other, &mut host4);
        assert_eq!(out4.returned, 6);
        assert_eq!(
            host4.gains,
            [
                0x4260_6666u32,
                0x4264_cccd,
                0x426d_999a,
                0x4272_0000,
                0x427a_cccd,
                0x427f_3333,
                0x4284_0000,
            ]
        );
    }
}
