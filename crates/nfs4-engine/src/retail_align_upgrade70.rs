//! Round 70: full control-flow models for three remaining complex `partial`
//! routines (`sub_4D1C80`, `sub_4D3CF0`, `sub_4F5480`).
//!
//! Every branch is taken from the retail x86 instruction stream
//! (`re/decompiled/all/*.c` cross-checked against IDA disassembly), not from
//! the earlier simplified helpers. The models keep the register/stack
//! calling convention of the callees in the observable call log and model
//! x87 rounding explicitly (`fistp` / `__CHP` round to nearest-even).

#![allow(clippy::too_many_arguments)]

pub type Mat3 = [f32; 9];

/// Row-vector times row-major 3x3 matrix exactly as the retail x87 length-9
/// unrolled blocks compute it: `out[k] = sum_i v[i] * m[i*3 + k]`.
#[inline]
pub fn vec_mul_mat(v: &[f32; 3], m: &Mat3) -> [f32; 3] {
    [
        v[0] * m[0] + v[1] * m[3] + v[2] * m[6],
        v[0] * m[1] + v[1] * m[4] + v[2] * m[7],
        v[0] * m[2] + v[1] * m[5] + v[2] * m[8],
    ]
}

#[inline]
fn round_ties_even_f64(x: f64) -> i32 {
    x.round_ties_even() as i32
}

// ---------------------------------------------------------------------------
// sub_4D1C80
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub4d1c80Car {
    /// `+0x34`: 3x3 matrix fed to `sub_546FE0`.
    pub mat34: Mat3,
    /// `+0x4C`: three floats copied into the local `v64` before `sub_4F02B0`.
    pub color4c: [f32; 3],
    /// `+0xA18`: string-table id passed to `sub_4EDAE0`.
    pub char_id_a18: u32,
    /// `+0x990`: angle negated / passed to `sub_547340`.
    pub angle990: f32,
    /// `+0x5F4`: `v49[381]`, checked by the `_LDASH` gate and after `546D10`.
    pub field_5f4: u32,
    /// `[*(car+0x218) + 0x10]`, compared with 1.
    pub hud_x10: u32,
    /// `[*(car+0x218) + 0x24]`, non-zero enables the `_TOP` filter.
    pub hud_x24: u32,
    /// `[*(car+0x474) + 0x178]` (int) used by RPM / sizes.
    pub aux474_178: i32,
    /// `[*(car+0x474) + 0x17C]` (float) used by `_MPH`.
    pub aux474_17c: f32,
    /// `+0x43C` float used by `_MPH`.
    pub field_43c: f32,
    /// `+0x464` int; `_W` angle is `-60 * field_464 / 65536`.
    pub field_464: i32,
    /// `+0x4E0` int speed used by `_RPM`.
    pub field_4e0: i32,
    /// `v49[580]` selects `dword_8AA470` vs `[dword_8AA39C+4]`.
    pub field_910: u32,
    /// Bytes at `car + 0xA84 + index`, addressed by `sub_4EDAE0` results.
    pub flags_a84: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4d1c80State {
    pub a1_value: u32,
    /// `a1[1]`, used to index `dword_661968`.
    pub a1_kind_index: usize,
    pub type_table: Vec<u32>,
    pub dword_7c4cf4: u32,
    pub dword_7c4cf8: u32,
    pub dword_7cbad4: u32,
    pub dword_7c4d24: u32,
    pub dword_853a10: u32,
    pub dword_8aa470: u32,
    pub dword_8aa39c_plus4: u32,
    /// `dword_5BA2FC` is a 3-float row vector, not a 3x3 matrix.
    pub vec_5ba2fc: [f32; 3],
    pub dword_80bae0: f32,
    pub dword_80badc: f32,
    pub dword_80bae8: f32,
    pub dword_80bae4: f32,
    pub car: Sub4d1c80Car,
    pub items: Vec<String>,
}

impl Default for Sub4d1c80State {
    fn default() -> Self {
        let mut type_table = vec![0u32; 4];
        type_table[1] = 1;
        Self {
            a1_value: 0x1000_0000,
            a1_kind_index: 1,
            type_table,
            dword_7c4cf4: 0,
            dword_7c4cf8: 0,
            dword_7cbad4: 1,
            dword_7c4d24: 0,
            dword_853a10: 0x853A10,
            dword_8aa470: 0x8AA470,
            dword_8aa39c_plus4: 0x8AA39C,
            vec_5ba2fc: [1.0, 0.0, 0.0],
            dword_80bae0: 0.0,
            dword_80badc: 0.0,
            dword_80bae8: 0.0,
            dword_80bae4: 0.0,
            car: Sub4d1c80Car::default(),
            items: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4d1c80Locals {
    pub out_mat: Mat3,
    pub out_f2b0: Mat3,
    pub mat_120: Mat3,
    pub mat_d8: Mat3,
    pub mat_144: Mat3,
    pub mat_b4: Mat3,
    pub mat_70: Mat3,
    pub vec_58: [f32; 3],
    pub color90: [u32; 4],
    pub edf60_neg_alpha: f32,
    pub edf60_alpha_int: i32,
    pub value_fc: [u32; 3],
}

impl Default for Sub4d1c80Locals {
    fn default() -> Self {
        Self {
            out_mat: [0.0; 9],
            out_f2b0: [0.0; 9],
            mat_120: [0.0; 9],
            mat_d8: [0.0; 9],
            mat_144: [0.0; 9],
            mat_b4: [0.0; 9],
            mat_70: [0.0; 9],
            vec_58: [0.0; 3],
            color90: [0; 4],
            edf60_neg_alpha: 0.0,
            edf60_alpha_int: 0,
            value_fc: [0; 3],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sub4d1c80Call {
    Sub4d1c40,
    Sub4d1b70,
    Sub50dc00,
    Sub51a2c0 {
        eax: u32,
        ebx: u32,
        edx: u32,
    },
    Sub50c580 {
        edx: u32,
    },
    Sub50c200 {
        edx: u32,
    },
    Sub4edae0 {
        eax: u32,
        needle: &'static str,
    },
    Sub4f0080,
    Sub546fe0 {
        src_offset: u32,
    },
    Sub4f0260 {
        matrix: Mat3,
    },
    Sub4f02b0 {
        input: [f32; 3],
    },
    /// `sign = -1` for the `-angle` call filling `v144`, `+1` for `vB4`.
    Sub547340 {
        angle: f32,
        sign: i8,
    },
    Sub4f0280 {
        matrix: Mat3,
        slot: &'static str,
    },
    Sub4f01e0 {
        eax: u32,
        edx: u32,
    },
    Sub4f0240 {
        eax: u32,
    },
    Sub4f0370 {
        eax: u32,
    },
    Strstr {
        index: usize,
        needle: &'static str,
    },
    Sub4edf60 {
        color: [u32; 4],
    },
    Sub546d10 {
        angle: f32,
    },
    Sub4d1950 {
        j: u32,
        a5: u32,
        a6: u32,
        text: Option<[u32; 3]>,
    },
    Sub539f80,
}

pub trait Sub4d1c80Host {
    fn call(
        &mut self,
        call: Sub4d1c80Call,
        locals: &mut Sub4d1c80Locals,
        state: &mut Sub4d1c80State,
    ) -> u32;
}

/// Full branch- and call-faithful model of `sub_4D1C80` (0x004D1C80).
pub fn sub_4d1c80_upgrade(
    state: &mut Sub4d1c80State,
    locals: &mut Sub4d1c80Locals,
    host: &mut impl Sub4d1c80Host,
) -> u32 {
    let ty = state.type_table[state.a1_kind_index];
    let v51 = ty == 1;
    let mut v43 = ty == 3;
    let mut v52 = ty == 2;
    if state.dword_7c4cf4 != 0 {
        v43 = ty == 2;
        v52 = ty == 3;
    }
    let mut result = 0u32;
    if !v51 || {
        let r = host.call(Sub4d1c80Call::Sub4d1c40, locals, state);
        result = r;
        r != 0
    } {
        result = host.call(Sub4d1c80Call::Sub4d1b70, locals, state);
        if result != 0 && state.dword_7cbad4 != 0 {
            let mut v45 = 1u32;
            let mut v46 = 1u32;
            let v53 = if state.car.field_910 != 0 {
                state.dword_8aa470
            } else {
                state.dword_8aa39c_plus4
            };
            let mut v47 = host.call(Sub4d1c80Call::Sub50dc00, locals, state);
            host.call(
                Sub4d1c80Call::Sub51a2c0 {
                    eax: state.dword_853a10,
                    ebx: state.dword_7c4cf4,
                    edx: 0x50,
                },
                locals,
                state,
            );
            if state.dword_7c4cf8 != 0 {
                v47 = host.call(Sub4d1c80Call::Sub50c580 { edx: v47 }, locals, state);
                let r = host.call(Sub4d1c80Call::Sub50c200 { edx: v47 }, locals, state);
                v47 = r;
            }
            let j = host.call(
                Sub4d1c80Call::Sub4edae0 {
                    eax: state.car.char_id_a18,
                    needle: ":ORM",
                },
                locals,
                state,
            ) as i32;
            if j >= 0 && state.car.flags_a84.get(j as usize).copied().unwrap_or(0) != 0 {
                v45 = 0;
            }
            let j = host.call(
                Sub4d1c80Call::Sub4edae0 {
                    eax: state.car.char_id_a18,
                    needle: ":OLM",
                },
                locals,
                state,
            ) as i32;
            if j >= 0 && state.car.flags_a84.get(j as usize).copied().unwrap_or(0) != 0 {
                v46 = 0;
            }
            host.call(Sub4d1c80Call::Sub4f0080, locals, state);
            host.call(Sub4d1c80Call::Sub546fe0 { src_offset: 0x34 }, locals, state);
            locals.mat_120 = locals.out_mat;

            // dword_5BA2FC (3 floats) * local matrix 120, unrolled x87 order.
            locals.vec_58 = vec_mul_mat(&state.vec_5ba2fc, &locals.mat_120);
            for i in 0..3 {
                locals.vec_58[i] =
                    (locals.vec_58[i] as f64 * f64::from_bits(0x3f8a_98ef_606a_63be)) as f32;
            }
            locals.mat_70[0..3].copy_from_slice(&locals.vec_58);
            host.call(
                Sub4d1c80Call::Sub4f0260 {
                    matrix: locals.mat_70,
                },
                locals,
                state,
            );
            host.call(
                Sub4d1c80Call::Sub4f02b0 {
                    input: state.car.color4c,
                },
                locals,
                state,
            );
            locals.mat_d8 = locals.out_f2b0;
            let angle = state.car.angle990;
            host.call(
                Sub4d1c80Call::Sub547340 {
                    angle: -angle,
                    sign: -1,
                },
                locals,
                state,
            );
            locals.mat_144 = locals.out_mat;
            host.call(Sub4d1c80Call::Sub547340 { angle, sign: 1 }, locals, state);
            locals.mat_b4 = locals.out_mat;
            for i in 0..9 {
                locals.mat_144[i] =
                    (locals.mat_144[i] as f64 * f64::from_bits(0x3f8a_98ef_606a_63be)) as f32;
                locals.mat_b4[i] =
                    (locals.mat_b4[i] as f64 * f64::from_bits(0x3f8a_98ef_606a_63be)) as f32;
            }
            host.call(
                Sub4d1c80Call::Sub4f0280 {
                    matrix: locals.mat_b4,
                    slot: "matb4_pre",
                },
                locals,
                state,
            );

            let mut j = 0usize;
            loop {
                if j >= state.items.len() {
                    return host.call(Sub4d1c80Call::Sub539f80, locals, state);
                }
                let v50 = host.call(
                    Sub4d1c80Call::Strstr {
                        index: j,
                        needle: ":S",
                    },
                    locals,
                    state,
                ) != 0;
                host.call(
                    Sub4d1c80Call::Sub4f01e0 {
                        eax: 0xFF,
                        edx: 0x3F,
                    },
                    locals,
                    state,
                );
                host.call(Sub4d1c80Call::Sub4f0240 { eax: 1 }, locals, state);
                host.call(Sub4d1c80Call::Sub4f0370 { eax: v47 }, locals, state);
                let top_skip = state.car.hud_x24 != 0
                    && host.call(
                        Sub4d1c80Call::Strstr {
                            index: j,
                            needle: "_TOP",
                        },
                        locals,
                        state,
                    ) != 0;
                if !top_skip {
                    let prefix = if v51 {
                        host.call(
                            Sub4d1c80Call::Strstr {
                                index: j,
                                needle: ":B",
                            },
                            locals,
                            state,
                        )
                    } else if v43 {
                        host.call(
                            Sub4d1c80Call::Strstr {
                                index: j,
                                needle: ":R",
                            },
                            locals,
                            state,
                        )
                    } else if v52 {
                        host.call(
                            Sub4d1c80Call::Strstr {
                                index: j,
                                needle: ":L",
                            },
                            locals,
                            state,
                        )
                    } else {
                        host.call(
                            Sub4d1c80Call::Strstr {
                                index: j,
                                needle: ":F",
                            },
                            locals,
                            state,
                        )
                    } != 0;
                    if prefix {
                        let mut skip = false;
                        if host.call(
                            Sub4d1c80Call::Strstr {
                                index: j,
                                needle: "_LDASH",
                            },
                            locals,
                            state,
                        ) != 0
                        {
                            if state.car.hud_x10 == 1 || state.car.field_5f4 != 0 {
                                host.call(Sub4d1c80Call::Sub4f0240 { eax: 0 }, locals, state);
                                host.call(
                                    Sub4d1c80Call::Sub4f0370 { eax: 0xFFFF_FFFF },
                                    locals,
                                    state,
                                );
                                locals.color90 =
                                    [(v47 >> 16) & 0xFF, (v47 >> 8) & 0xFF, v47 & 0xFF, 0x7F];
                                host.call(
                                    Sub4d1c80Call::Sub4edf60 {
                                        color: locals.color90,
                                    },
                                    locals,
                                    state,
                                );
                                let a = (1.0 - locals.edf60_neg_alpha as f64)
                                    * (locals.edf60_alpha_int as f64)
                                    * 0.5;
                                let mut alpha = 0xFF - round_ties_even_f64(a);
                                alpha = alpha.clamp(0, 0xFF);
                                host.call(
                                    Sub4d1c80Call::Sub4f01e0 {
                                        eax: alpha as u32,
                                        edx: 0x3F,
                                    },
                                    locals,
                                    state,
                                );
                            } else {
                                skip = true;
                            }
                        }
                        if !skip {
                            if host.call(
                                Sub4d1c80Call::Strstr {
                                    index: j,
                                    needle: "_RPM",
                                },
                                locals,
                                state,
                            ) != 0
                            {
                                let a = state.dword_80bae0 as f64;
                                let b = state.dword_80badc as f64;
                                let c = b
                                    + (state.car.field_4e0 as f64) * (a - b)
                                        / (state.car.aux474_178 as f64);
                                let c = c as f32;
                                let bounded = if c < b as f32 {
                                    b as f32
                                } else if c > a as f32 {
                                    a as f32
                                } else {
                                    c
                                };
                                let mut ang = -bounded;
                                if state.dword_7c4cf4 != 0 {
                                    ang = f32::from_bits(ang.to_bits() ^ 0x8000_0000);
                                }
                                host.call(Sub4d1c80Call::Sub546d10 { angle: ang }, locals, state);
                                if state.car.field_5f4 != 0 || state.car.hud_x10 == 1 {
                                    host.call(Sub4d1c80Call::Sub4f0240 { eax: 0 }, locals, state);
                                    host.call(
                                        Sub4d1c80Call::Sub4f0370 { eax: 0xFFFF_FFFF },
                                        locals,
                                        state,
                                    );
                                }
                                host.call(
                                    Sub4d1c80Call::Sub4d1950 {
                                        j: j as u32,
                                        a5: u32::from(v50),
                                        a6: 0,
                                        text: Some(locals.value_fc),
                                    },
                                    locals,
                                    state,
                                );
                            } else if host.call(
                                Sub4d1c80Call::Strstr {
                                    index: j,
                                    needle: "_MPH",
                                },
                                locals,
                                state,
                            ) != 0
                            {
                                let a = state.dword_80bae8 as f64;
                                let b = state.dword_80bae4 as f64;
                                let c = b
                                    + (state.car.field_43c.abs() as f64) * (a - b)
                                        / (state.car.aux474_17c as f64);
                                let c = c as f32;
                                let bounded = if c < b as f32 {
                                    b as f32
                                } else if c > a as f32 {
                                    a as f32
                                } else {
                                    c
                                };
                                let mut ang = -bounded;
                                if state.dword_7c4cf4 != 0 {
                                    ang = f32::from_bits(ang.to_bits() ^ 0x8000_0000);
                                }
                                host.call(Sub4d1c80Call::Sub546d10 { angle: ang }, locals, state);
                                if state.car.field_5f4 != 0 || state.car.hud_x10 == 1 {
                                    host.call(Sub4d1c80Call::Sub4f0240 { eax: 0 }, locals, state);
                                    host.call(
                                        Sub4d1c80Call::Sub4f0370 { eax: 0xFFFF_FFFF },
                                        locals,
                                        state,
                                    );
                                }
                                host.call(
                                    Sub4d1c80Call::Sub4d1950 {
                                        j: j as u32,
                                        a5: u32::from(v50),
                                        a6: 0,
                                        text: Some(locals.value_fc),
                                    },
                                    locals,
                                    state,
                                );
                            } else if host.call(
                                Sub4d1c80Call::Strstr {
                                    index: j,
                                    needle: "_W",
                                },
                                locals,
                                state,
                            ) != 0
                            {
                                let raw = (state.car.field_464.wrapping_mul(-60)) as f32;
                                let ang = raw * f32::from_bits(0x3780_0000);
                                host.call(Sub4d1c80Call::Sub546d10 { angle: ang }, locals, state);
                                host.call(
                                    Sub4d1c80Call::Sub4d1950 {
                                        j: j as u32,
                                        a5: u32::from(v50),
                                        a6: 0,
                                        text: Some(locals.value_fc),
                                    },
                                    locals,
                                    state,
                                );
                            } else if host.call(
                                Sub4d1c80Call::Strstr {
                                    index: j,
                                    needle: "_DM",
                                },
                                locals,
                                state,
                            ) != 0
                            {
                                if v46 != 0 {
                                    host.call(
                                        Sub4d1c80Call::Sub4f0280 {
                                            matrix: locals.mat_144,
                                            slot: "mat144",
                                        },
                                        locals,
                                        state,
                                    );
                                    host.call(
                                        Sub4d1c80Call::Sub4d1950 {
                                            j: j as u32,
                                            a5: u32::from(v50),
                                            a6: v53,
                                            text: None,
                                        },
                                        locals,
                                        state,
                                    );
                                }
                            } else if host.call(
                                Sub4d1c80Call::Strstr {
                                    index: j,
                                    needle: "_PM",
                                },
                                locals,
                                state,
                            ) != 0
                            {
                                if v45 != 0 {
                                    host.call(
                                        Sub4d1c80Call::Sub4f0280 {
                                            matrix: locals.mat_b4,
                                            slot: "matb4",
                                        },
                                        locals,
                                        state,
                                    );
                                    host.call(
                                        Sub4d1c80Call::Sub4d1950 {
                                            j: j as u32,
                                            a5: u32::from(v50),
                                            a6: v53,
                                            text: None,
                                        },
                                        locals,
                                        state,
                                    );
                                }
                            } else {
                                host.call(
                                    Sub4d1c80Call::Sub4d1950 {
                                        j: j as u32,
                                        a5: u32::from(v50),
                                        a6: 0,
                                        text: None,
                                    },
                                    locals,
                                    state,
                                );
                            }
                        }
                    }
                }
                j += 1;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    // ------------------------------------------------------------------
    // sub_4D1C80 test host
    // ------------------------------------------------------------------
    struct Host80 {
        calls: Vec<Sub4d1c80Call>,
        ret_1c40: u32,
        ret_1b70: u32,
        ret_50dc00: u32,
        ret_50c580: u32,
        ret_50c200: u32,
        orm_idx: i32,
        olm_idx: i32,
        mat120: Mat3,
        mat_f2b0: Mat3,
        rot_minus: Mat3,
        rot_plus: Mat3,
        neg_alpha: f32,
        alpha_int: i32,
    }

    impl Default for Host80 {
        fn default() -> Self {
            Self {
                calls: Vec::new(),
                ret_1c40: 1,
                ret_1b70: 1,
                ret_50dc00: 0,
                ret_50c580: 0,
                ret_50c200: 0,
                orm_idx: -1,
                olm_idx: -1,
                mat120: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                mat_f2b0: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                rot_minus: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                rot_plus: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                neg_alpha: 0.25,
                alpha_int: 200,
            }
        }
    }

    impl Sub4d1c80Host for Host80 {
        fn call(
            &mut self,
            call: Sub4d1c80Call,
            locals: &mut Sub4d1c80Locals,
            state: &mut Sub4d1c80State,
        ) -> u32 {
            let r = match &call {
                Sub4d1c80Call::Sub4d1c40 => self.ret_1c40,
                Sub4d1c80Call::Sub4d1b70 => self.ret_1b70,
                Sub4d1c80Call::Sub50dc00 => self.ret_50dc00,
                Sub4d1c80Call::Sub50c580 { .. } => self.ret_50c580,
                Sub4d1c80Call::Sub50c200 { .. } => self.ret_50c200,
                Sub4d1c80Call::Sub4edae0 { needle, .. } => {
                    if *needle == ":ORM" {
                        self.orm_idx as u32
                    } else {
                        self.olm_idx as u32
                    }
                }
                Sub4d1c80Call::Sub546fe0 { .. } => {
                    locals.out_mat = self.mat120;
                    0
                }
                Sub4d1c80Call::Sub4f02b0 { .. } => {
                    locals.out_f2b0 = self.mat_f2b0;
                    0
                }
                Sub4d1c80Call::Sub547340 { sign, .. } => {
                    locals.out_mat = if *sign < 0 {
                        self.rot_minus
                    } else {
                        self.rot_plus
                    };
                    0
                }
                Sub4d1c80Call::Sub4edf60 { .. } => {
                    locals.edf60_neg_alpha = self.neg_alpha;
                    locals.edf60_alpha_int = self.alpha_int;
                    0
                }
                Sub4d1c80Call::Sub546d10 { angle } => {
                    locals.value_fc = [angle.to_bits(), 0, 0];
                    0
                }
                Sub4d1c80Call::Strstr { index, needle } => {
                    u32::from(state.items[*index].contains(*needle))
                }
                _ => 0,
            };
            self.calls.push(call);
            r
        }
    }

    #[test]
    fn batch80_sub_4d1c80_gate_and_override() {
        // Type 1 calls sub_4D1C40 first; a zero return exits immediately.
        let mut st = Sub4d1c80State::default();
        let mut lc = Sub4d1c80Locals::default();
        let mut h = Host80::default();
        h.ret_1c40 = 0;
        assert_eq!(sub_4d1c80_upgrade(&mut st, &mut lc, &mut h), 0);
        assert_eq!(h.calls, vec![Sub4d1c80Call::Sub4d1c40]);

        // Non type-1 skips the guard; sub_4D1B70 == 0 exits before any work.
        st = Sub4d1c80State::default();
        st.a1_kind_index = 3;
        h = Host80::default();
        h.ret_1b70 = 0;
        assert_eq!(sub_4d1c80_upgrade(&mut st, &mut lc, &mut h), 0);
        assert_eq!(h.calls, vec![Sub4d1c80Call::Sub4d1b70]);

        // dword_7C4CF4 swaps the :R/:L flags: type 2 then matches :R.
        st = Sub4d1c80State::default();
        st.type_table[1] = 2;
        st.a1_kind_index = 1;
        st.dword_7c4cf4 = 1;
        st.items = vec![":R".to_string()];
        let mut h = Host80::default();
        assert_eq!(sub_4d1c80_upgrade(&mut st, &mut lc, &mut h), 0);
        assert!(h.calls.contains(&Sub4d1c80Call::Strstr {
            index: 0,
            needle: ":R"
        }));
        assert!(!h
            .calls
            .iter()
            .any(|c| matches!(c, Sub4d1c80Call::Strstr { needle: ":L", .. })));
        assert!(h.calls.iter().any(|c| matches!(
            c,
            Sub4d1c80Call::Sub4d1950 {
                j: 0,
                a5: 0,
                a6: 0,
                text: None
            }
        )));
        assert!(!h
            .calls
            .iter()
            .any(|c| matches!(c, Sub4d1c80Call::Sub4d1c40)));
    }

    #[test]
    fn batch80_sub_4d1c80_preamble_matrix_and_call_args() {
        let mut st = Sub4d1c80State::default();
        st.type_table[1] = 1;
        st.dword_7c4cf4 = 7;
        st.dword_7c4cf8 = 1;
        st.dword_853a10 = 0x853A10;
        st.vec_5ba2fc = [2.0, 0.0, 0.0];
        st.car.angle990 = 0.75;
        st.car.color4c = [1.0, 2.0, 3.0];
        st.car.flags_a84 = vec![0, 0];
        st.car.hud_x24 = 0;
        let mut h = Host80::default();
        h.ret_50dc00 = 0x0012_3456;
        h.ret_50c580 = 0x00AB_CDEF;
        h.mat120 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        h.mat_f2b0 = [2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        h.rot_minus = [3.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        h.rot_plus = [4.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        st.items = vec![":B".to_string()];
        let mut lc = Sub4d1c80Locals::default();
        assert_eq!(sub_4d1c80_upgrade(&mut st, &mut lc, &mut h), 0);
        assert_eq!(
            h.calls
                .iter()
                .find(|c| matches!(c, Sub4d1c80Call::Sub50c580 { .. })),
            Some(&Sub4d1c80Call::Sub50c580 { edx: 0x0012_3456 })
        );
        assert_eq!(
            h.calls
                .iter()
                .find(|c| matches!(c, Sub4d1c80Call::Sub50c200 { .. })),
            Some(&Sub4d1c80Call::Sub50c200 { edx: 0x00AB_CDEF })
        );
        assert!(h.calls.contains(&Sub4d1c80Call::Sub51a2c0 {
            eax: 0x853A10,
            ebx: 7,
            edx: 0x50
        }));
        assert_eq!(lc.mat_120[0], 1.0);
        assert_eq!(lc.mat_d8[0], 2.0);
        assert_eq!(lc.vec_58[0], (2.0f64 / 77.0) as f32);
        assert_eq!(lc.mat_70[0], lc.vec_58[0]);
        assert_eq!(lc.mat_144[0], (3.0f64 / 77.0) as f32);
        assert_eq!(lc.mat_b4[0], (4.0f64 / 77.0) as f32);
        assert!(h.calls.contains(&Sub4d1c80Call::Sub547340 {
            angle: -0.75,
            sign: -1
        }));
        assert!(h.calls.contains(&Sub4d1c80Call::Sub547340 {
            angle: 0.75,
            sign: 1
        }));
        assert!(h.calls.iter().any(|c| matches!(
            c,
            Sub4d1c80Call::Sub4f0280 {
                slot: "matb4_pre",
                ..
            }
        )));
    }

    #[test]
    fn batch80_sub_4d1c80_top_and_ldash_branches() {
        let mut st = Sub4d1c80State::default();
        st.dword_7c4cf8 = 0;
        st.dword_7c4cf4 = 0;
        st.car.hud_x24 = 1;
        st.car.hud_x10 = 1;
        st.car.flags_a84 = vec![0, 0];
        st.items = vec![":B_TOP".to_string(), ":B_LDASH".to_string()];
        let mut h = Host80::default();
        h.ret_50dc00 = 0x0012_3456;
        h.neg_alpha = 0.25;
        h.alpha_int = 200;
        let mut lc = Sub4d1c80Locals::default();
        sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        assert_eq!(lc.color90, [0x12, 0x34, 0x56, 0x7F]);
        // (1-0.25)*200*0.5 = 75 -> alpha 180.
        assert!(h.calls.contains(&Sub4d1c80Call::Sub4f01e0 {
            eax: 180,
            edx: 0x3F
        }));
        assert!(h.calls.contains(&Sub4d1c80Call::Sub4f0240 { eax: 0 }));
        assert!(h
            .calls
            .contains(&Sub4d1c80Call::Sub4f0370 { eax: 0xFFFF_FFFF }));
        let drawn: Vec<(usize, u32)> = h
            .calls
            .iter()
            .filter_map(|c| match c {
                Sub4d1c80Call::Sub4d1950 { j, a5, a6, .. } => {
                    Some((*j as usize, (*a5 << 16) | *a6))
                }
                _ => None,
            })
            .collect();
        assert_eq!(drawn, vec![(1, 0)]);

        // _LDASH gate fails without hud_x10==1 / field_5f4: item is skipped.
        let mut st = Sub4d1c80State::default();
        st.car.hud_x10 = 0;
        st.car.field_5f4 = 0;
        st.car.flags_a84 = vec![0, 0];
        st.items = vec![":B_LDASH".to_string()];
        let mut h = Host80::default();
        let mut lc = Sub4d1c80Locals::default();
        sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        assert!(!h
            .calls
            .iter()
            .any(|c| matches!(c, Sub4d1c80Call::Sub4d1950 { .. })));
        assert!(h.calls.contains(&Sub4d1c80Call::Sub4f0240 { eax: 1 }));
        assert!(!h.calls.contains(&Sub4d1c80Call::Sub4f0240 { eax: 0 }));
    }

    #[test]
    fn batch80_sub_4d1c80_rpm_mph_w_branches() {
        // RPM: B + speed*(A-B)/max = 0 + 50*100/100 = 50 -> -50.
        let mut st = Sub4d1c80State::default();
        st.car.flags_a84 = vec![0, 0];
        st.dword_80bae0 = 100.0;
        st.dword_80badc = 0.0;
        st.car.field_4e0 = 50;
        st.car.aux474_178 = 100;
        st.items = vec![":B_RPM".to_string()];
        let mut h = Host80::default();
        let mut lc = Sub4d1c80Locals::default();
        let _ = sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        assert!(h.calls.contains(&Sub4d1c80Call::Sub546d10 { angle: -50.0 }));
        assert!(h.calls.contains(&Sub4d1c80Call::Sub4d1950 {
            j: 0,
            a5: 0,
            a6: 0,
            text: Some([(-50.0f32).to_bits(), 0, 0])
        }));
        // Clamp the upper end at A=100: speed 200 -> -100.
        st.car.field_4e0 = 200;
        h = Host80::default();
        sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        assert!(h
            .calls
            .contains(&Sub4d1c80Call::Sub546d10 { angle: -100.0 }));

        // dword_7C4CF4 flips the sign bit after the clamp.
        st.dword_7c4cf4 = 1;
        st.car.field_4e0 = 50;
        h = Host80::default();
        sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        assert!(h.calls.contains(&Sub4d1c80Call::Sub546d10 { angle: 50.0 }));

        // MPH: |field_43c| * (80bae8-80bae4)/aux17c + 80bae4.
        let mut st = Sub4d1c80State::default();
        st.car.flags_a84 = vec![0, 0];
        st.dword_80bae8 = 100.0;
        st.dword_80bae4 = 0.0;
        st.car.field_43c = -50.0;
        st.car.aux474_17c = 100.0;
        st.items = vec![":B_MPH".to_string()];
        let mut h = Host80::default();
        let mut lc = Sub4d1c80Locals::default();
        sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        assert!(h.calls.contains(&Sub4d1c80Call::Sub546d10 { angle: -50.0 }));

        // W: -60 * field_464 / 65536.
        let mut st = Sub4d1c80State::default();
        st.car.flags_a84 = vec![0, 0];
        st.car.field_464 = 2;
        st.items = vec![":B_W".to_string()];
        let mut h = Host80::default();
        let mut lc = Sub4d1c80Locals::default();
        sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        let expected = (-120.0f32) * f32::from_bits(0x3780_0000);
        assert!(h
            .calls
            .contains(&Sub4d1c80Call::Sub546d10 { angle: expected }));
    }

    #[test]
    fn batch80_sub_4d1c80_dm_pm_and_olm_gate() {
        let mut st = Sub4d1c80State::default();
        st.dword_7c4cf8 = 0;
        st.car.flags_a84 = vec![0, 0];
        st.dword_8aa470 = 0x1111_2222;
        st.dword_8aa39c_plus4 = 0x3333_4444;
        st.car.field_910 = 1;
        st.items = vec![":B_DM".to_string(), ":B_PM".to_string()];
        let mut h = Host80::default();
        let mut lc = Sub4d1c80Locals::default();
        sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        assert!(h
            .calls
            .iter()
            .any(|c| matches!(c, Sub4d1c80Call::Sub4f0280 { slot: "mat144", .. })));
        assert!(h
            .calls
            .iter()
            .any(|c| matches!(c, Sub4d1c80Call::Sub4f0280 { slot: "matb4", .. })));
        let dm: Vec<_> = h
            .calls
            .iter()
            .filter(|c| {
                matches!(
                    c,
                    Sub4d1c80Call::Sub4d1950 {
                        a6: 0x1111_2222,
                        ..
                    }
                )
            })
            .collect();
        assert_eq!(dm.len(), 2);

        // field_910 == 0 selects [dword_8AA39C + 4].
        st.car.field_910 = 0;
        st.items = vec![":B_DM".to_string()];
        h = Host80::default();
        sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        assert!(h.calls.contains(&Sub4d1c80Call::Sub4d1950 {
            j: 0,
            a5: 0,
            a6: 0x3333_4444,
            text: None
        }));

        // :OLM flag table non-zero zeroes v46 -> _DM is not drawn.
        st.car.field_910 = 1;
        st.car.flags_a84 = vec![1, 0];
        st.items = vec![":B_DM".to_string()];
        h = Host80::default();
        h.olm_idx = 0;
        let mut lc = Sub4d1c80Locals::default();
        sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        assert!(!h
            .calls
            .iter()
            .any(|c| matches!(c, Sub4d1c80Call::Sub4d1950 { .. })));
    }

    #[test]
    fn batch80_sub_4d1c80_prefix_flag_matrix_and_pm_suppression() {
        for (ty, over, needle) in [
            (1u32, 0u32, ":B".to_string()),
            (2, 0, ":L".to_string()),
            (3, 0, ":R".to_string()),
            (2, 1, ":R".to_string()),
            (3, 1, ":L".to_string()),
            (1, 1, ":B".to_string()),
        ] {
            let mut st = Sub4d1c80State::default();
            st.type_table[1] = ty;
            st.dword_7c4cf4 = over;
            st.car.flags_a84 = vec![0, 0];
            st.items = vec![format!("{needle}_NONE")];
            let mut h = Host80::default();
            let mut lc = Sub4d1c80Locals::default();
            sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
            assert!(h.calls.contains(&Sub4d1c80Call::Strstr {
                index: 0,
                needle: match needle.as_str() {
                    ":B" => ":B",
                    ":L" => ":L",
                    _ => ":R",
                }
            }));
            assert!(h
                .calls
                .iter()
                .any(|c| matches!(c, Sub4d1c80Call::Sub4d1950 { j: 0, .. })));
        }
        // :ORM flag zeroes v45 -> _PM is suppressed.
        let mut st = Sub4d1c80State::default();
        st.car.flags_a84 = vec![1, 1];
        st.items = vec![":B_PM".to_string()];
        let mut h = Host80::default();
        h.orm_idx = 0;
        h.olm_idx = 1;
        let mut lc = Sub4d1c80Locals::default();
        sub_4d1c80_upgrade(&mut st, &mut lc, &mut h);
        assert!(!h
            .calls
            .iter()
            .any(|c| matches!(c, Sub4d1c80Call::Sub4d1950 { .. })));
    }
}

// ---------------------------------------------------------------------------
// sub_4D3CF0
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub4d3cf0Gauge {
    /// `*(v70 + 4)`.
    pub field04: u32,
    /// `*(v70 + 0xC)`.
    pub field0c: u32,
    /// `*(v70 + 0x50)` (20th dword): 2 -> `sub_4D4490`, 1 -> main path.
    pub mode50: u32,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sub4d3cf0Car {
    /// `[*(a2 + 0x474) + 0x178]`.
    pub aux_474_178: i32,
    /// `[*(a2 + 0x474) + 0x0C]`.
    pub aux_474_0c: i32,
    /// `*(a2 + 0x4E0)`.
    pub speed_4e0: i32,
    /// `*(unsigned char*)(a2 + 0x453)`.
    pub gear_453: u8,
    /// `*(a2 + 0x1E8)`.
    pub field_1e8: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4d3cf0Globals {
    pub flt_7cb074: f32,
    pub flt_7cb088: f32,
    pub flt_7cb08c: f32,
    pub flt_7cb06c: f32,
    pub dword_7c4bec: u32,
    pub dword_7c3c10: u32,
    pub dword_7c4d24: u32,
    pub dword_853b5c: u32,
    pub dword_853a98: i32,
    pub dword_853a9c: i32,
    pub word_7cb090: u16,
    pub word_7cb092: u16,
    pub dword_7cb094: u32,
    pub dword_7cb0b8: u32,
    pub flt_5bb0bc: f32,
    pub flt_5bb0c0: f32,
    pub flt_5bb0dc: f32,
    pub flt_5bb0e0: f32,
    pub flt_5bb0fc: f32,
    pub flt_5bb100: f32,
    pub flt_5bb11c: f32,
    pub flt_5bb120: f32,
    pub dword_5c09a0: u32,
    pub dword_5bb0a4: u32,
    pub dword_5bb0a8: u32,
    pub dword_5bb0c4: u32,
    pub dword_5bb0c8: u32,
    pub dword_5bb0e4: u32,
    pub dword_5bb0e8: u32,
    pub dword_5bb104: u32,
    pub dword_5bb108: u32,
    pub dword_5bb124: u32,
    pub dword_5bb128: u32,
    pub dword_5bb144: u32,
    pub dword_5bb148: u32,
}

impl Default for Sub4d3cf0Globals {
    fn default() -> Self {
        Self {
            flt_7cb074: 0.0,
            flt_7cb088: 1.0,
            flt_7cb08c: 1.0,
            flt_7cb06c: 0.0,
            dword_7c4bec: 0,
            dword_7c3c10: 0,
            dword_7c4d24: 0,
            dword_853b5c: 0,
            dword_853a98: 0,
            dword_853a9c: 0,
            word_7cb090: 1,
            word_7cb092: 1,
            dword_7cb094: 0,
            dword_7cb0b8: 0,
            flt_5bb0bc: 0.0,
            flt_5bb0c0: 0.0,
            flt_5bb0dc: 0.0,
            flt_5bb0e0: 0.0,
            flt_5bb0fc: 0.0,
            flt_5bb100: 0.0,
            flt_5bb11c: 0.0,
            flt_5bb120: 0.0,
            dword_5c09a0: 0,
            dword_5bb0a4: 0,
            dword_5bb0a8: 0,
            dword_5bb0c4: 0,
            dword_5bb0c8: 0,
            dword_5bb0e4: 0,
            dword_5bb0e8: 0,
            dword_5bb104: 0,
            dword_5bb108: 0,
            dword_5bb124: 0,
            dword_5bb128: 0,
            dword_5bb144: 0,
            dword_5bb148: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4d3cf0State {
    pub a1_value: u32,
    pub a2_addr: u32,
    pub gauge: Sub4d3cf0Gauge,
    pub car: Sub4d3cf0Car,
    pub globals: Sub4d3cf0Globals,
}

impl Default for Sub4d3cf0State {
    fn default() -> Self {
        Self {
            a1_value: 2,
            a2_addr: 0x2000_0000,
            gauge: Sub4d3cf0Gauge {
                field04: 2,
                field0c: 1,
                mode50: 1,
            },
            car: Sub4d3cf0Car {
                aux_474_178: 1000,
                aux_474_0c: 12,
                speed_4e0: 600,
                gear_453: 4,
                field_1e8: 0x1234,
            },
            globals: Sub4d3cf0Globals::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4d3cf0Locals {
    /// `v47..v50` after `sub_4CEED0`: the rectangle written by the HUD.
    pub report: [f32; 4],
    pub var_64: f32,
    pub char_buf: [u8; 2],
    pub string90: String,
    pub var_2c: u32,
    pub var_4: f32,
    pub var_1c: f32,
    pub var_6c: i32,
    pub var_24: i32,
    pub var_18: i32,
    pub var_14: i32,
    pub var_34: i32,
    pub var_30: i32,
    pub var_40: i32,
    pub var_3c: i32,
    pub v70: u32,
}

impl Default for Sub4d3cf0Locals {
    fn default() -> Self {
        Self {
            report: [0.0; 4],
            var_64: 0.0,
            char_buf: [0; 2],
            string90: String::new(),
            var_2c: 0,
            var_4: 0.0,
            var_1c: 0.0,
            var_6c: 0,
            var_24: 0,
            var_18: 0,
            var_14: 0,
            var_34: 0,
            var_30: 0,
            var_40: 0,
            var_3c: 0,
            v70: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sub4d3cf0Eax {
    Char5,
    Handle(u32),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sub4d3cf0Call {
    Sub4cee80 {
        a1: u32,
    },
    Sub4ceed0 {
        eax: u32,
        edx: u32,
    },
    Sub4fdbf0 {
        a2: u32,
    },
    Sub4d2960 {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: u32,
        mode: u32,
    },
    Sub52f950 {
        arg: f32,
    },
    Sub52fa80 {
        arg: Sub4d3cf0Eax,
    },
    Sub52fb30 {
        arg: Sub4d3cf0Eax,
    },
    Sub52f670 {
        eax: Sub4d3cf0Eax,
        edx: i32,
        ebx: i32,
    },
    Sub530080 {
        id: u32,
    },
    Sub469170 {
        eax: u32,
        edx: u32,
    },
    Sub4d4980 {
        arg: f32,
    },
    Sub4d47f0 {
        arg0: f32,
        arg1: f32,
        arg2: f32,
        eax: u32,
        ebx: u32,
        edx: u32,
    },
    Sub4d4490 {
        a1: u32,
        a2: u32,
    },
    Dword9e7fec,
    Dword9e7fc8,
    Sprintf {
        comma: bool,
        a: i32,
        b: i32,
    },
}

pub trait Sub4d3cf0Host {
    fn call(
        &mut self,
        call: Sub4d3cf0Call,
        locals: &mut Sub4d3cf0Locals,
        state: &mut Sub4d3cf0State,
    ) -> u32;
}

/// Full model of `sub_4D3CF0` (0x004D3CF0, 1952 bytes).
pub fn sub_4d3cf0_upgrade(
    state: &mut Sub4d3cf0State,
    locals: &mut Sub4d3cf0Locals,
    host: &mut impl Sub4d3cf0Host,
) -> u32 {
    let v70 = host.call(
        Sub4d3cf0Call::Sub4cee80 { a1: state.a1_value },
        locals,
        state,
    );
    locals.v70 = v70;
    if state.gauge.mode50 == 2 {
        return host.call(
            Sub4d3cf0Call::Sub4d4490 {
                a1: state.a1_value,
                a2: state.a2_addr,
            },
            locals,
            state,
        );
    }
    if state.gauge.field0c == 0 || state.gauge.field04 == 1 {
        return v70;
    }

    let aux178 = state.car.aux_474_178;
    let aux0c = state.car.aux_474_0c;
    let v4 = state.car.speed_4e0.min(aux178);
    let speed_f = v4 as f32;
    locals.var_64 = speed_f;
    let v56 = state.gauge.mode50 == 1;
    let v78 = 5i32.wrapping_mul(aux178) / 6;
    let v51 = (v78 as f32) < speed_f;
    let v60 = state.gauge.field04;
    let v55 = u32::from(state.globals.dword_7c4bec == 1);
    host.call(Sub4d3cf0Call::Sub4ceed0 { eax: 1, edx: v60 }, locals, state);
    if v55 == 1 && state.a1_value == 1 {
        let d = ((state.globals.dword_853a9c as f64) * 0.5) as f32;
        locals.report[0] += d;
        locals.report[2] += d;
    }
    let v63 = (state.car.gear_453 as i32) - 1;
    let v62 = host.call(
        Sub4d3cf0Call::Sub4fdbf0 { a2: state.a2_addr },
        locals,
        state,
    );
    let var8 = locals.report[2] - locals.report[0];
    let var10 = locals.report[3] - locals.report[1];
    let mut g = state.globals.clone();

    if v56 {
        host.call(
            Sub4d3cf0Call::Sub4d2960 {
                x: locals.report[1],
                y: locals.report[0],
                w: var10,
                h: var8,
                color: 0xFF10_0020,
                mode: 0,
            },
            locals,
            state,
        );
        let w90 = state.globals.word_7cb090 as f64;
        let w92 = state.globals.word_7cb092 as f64;
        let v9 = 1.0 / (2.0 * w90);
        g.flt_5bb0bc = (v9 + 0.25) as f32;
        g.flt_5bb0c0 = (1.0 / (w92 * 2.0)) as f32;
        g.flt_5bb0dc = (0.25 + 64.0 / w90 - v9) as f32;
        g.flt_5bb0e0 = g.flt_5bb0c0;
        g.flt_5bb11c = g.flt_5bb0bc;
        let v76 = g.flt_5bb0c0;
        g.flt_5bb0fc = g.flt_5bb0dc;
        g.flt_5bb100 = (64.0 / w92 - g.flt_5bb0c0 as f64) as f32;
        g.flt_5bb120 = g.flt_5bb100;
        if state.a1_value == 1 {
            g.flt_5bb0e0 = (v76 as f64 + 0.25) as f32;
            g.flt_5bb100 = (g.flt_5bb100 as f64 + 0.25) as f32;
            g.flt_5bb120 = (g.flt_5bb120 as f64 + 0.25) as f32;
            g.flt_5bb0c0 = (g.flt_5bb0c0 as f64 + 0.25) as f32;
        }
        host.call(
            Sub4d3cf0Call::Sub52f950 {
                arg: state.globals.flt_7cb074,
            },
            locals,
            state,
        );
        g.dword_5c09a0 = 0xFFC0_C0C0;
        if v62 != 0
            && state.globals.dword_7c4d24 == state.car.field_1e8
            && (state.globals.dword_853b5c & 0x10) == 0
        {
            g.dword_5c09a0 = if (v62 as i32 - 1) >= v63 {
                0x9FFA_0000
            } else {
                0x9FFA_FA00
            };
        }
        if v51 && (state.globals.dword_853b5c & 0x10) == 0 && aux0c - 2 != v63 {
            g.dword_5c09a0 = 0x9FFA_0000;
        }
        let ch = if v63 > 0 {
            b'0'.wrapping_add(v63 as u8)
        } else if v63 == -1 {
            b'R'
        } else {
            b'N'
        };
        locals.char_buf = [ch, 0];
        let w = f32::from_bits(host.call(
            Sub4d3cf0Call::Sub52fa80 {
                arg: Sub4d3cf0Eax::Char5,
            },
            locals,
            state,
        ));
        let var34 = round_ties_even_f64(w as f64 + state.globals.flt_7cb088 as f64 * 6.0);
        let h = f32::from_bits(host.call(
            Sub4d3cf0Call::Sub52fb30 {
                arg: Sub4d3cf0Eax::Char5,
            },
            locals,
            state,
        ));
        let var30 = round_ties_even_f64(h as f64 + state.globals.flt_7cb08c as f64 * 6.0);
        let y = round_ties_even_f64(locals.report[2] as f64 - var30 as f64);
        let x = round_ties_even_f64(locals.report[3] as f64 - var34 as f64);
        host.call(
            Sub4d3cf0Call::Sub52f670 {
                eax: Sub4d3cf0Eax::Text(
                    String::from_utf8_lossy(&locals.char_buf[..1]).into_owned(),
                ),
                edx: x,
                ebx: y,
            },
            locals,
            state,
        );
        let v18 = state.globals.dword_853a98 as f64;
        let v19 = state.globals.dword_853a9c as f64;
        let var38 = (((locals.report[3] as f64 - locals.report[1] as f64) * 0.5)
            - v18 * 32.0 * (f32::from_bits(0x3acc_cccd) as f64)) as f32;
        let var4c = (((locals.report[2] as f64 - locals.report[0] as f64) * 0.5)
            - 32.0 * v19 * 0.0020833334419876337) as f32;
        locals.report[0] += var4c;
        locals.report[1] += var38;
        locals.report[3] = (0.0015625000232830644 * (v18 * 64.0) + locals.report[1] as f64) as f32;
        locals.report[2] = (0.0020833334419876337 * (64.0 * v19) + locals.report[0] as f64) as f32;
        g.dword_5bb0a4 = locals.report[1].to_bits();
        g.dword_5bb0a8 = locals.report[0].to_bits();
        g.dword_5bb0c4 = locals.report[3].to_bits();
        g.dword_5bb0c8 = locals.report[0].to_bits();
        g.dword_5bb0e4 = locals.report[3].to_bits();
        g.dword_5bb0e8 = locals.report[2].to_bits();
        g.dword_5bb104 = locals.report[1].to_bits();
        g.dword_5bb108 = locals.report[2].to_bits();
        state.globals = g;
        host.call(
            Sub4d3cf0Call::Sub469170 {
                eax: 1,
                edx: state.globals.dword_7cb094,
            },
            locals,
            state,
        );
        host.call(Sub4d3cf0Call::Dword9e7fec, locals, state);
        return host.call(Sub4d3cf0Call::Sub4d4980 { arg: speed_f }, locals, state);
    }

    host.call(
        Sub4d3cf0Call::Sub4d2960 {
            x: locals.report[1],
            y: locals.report[0],
            w: var10,
            h: var8,
            color: 0x5F10_063F,
            mode: 1,
        },
        locals,
        state,
    );
    host.call(
        Sub4d3cf0Call::Sub52f950 {
            arg: state.globals.flt_7cb074,
        },
        locals,
        state,
    );
    g.dword_5c09a0 = 0xFF08_4AC6;
    locals.var_2c = host.call(Sub4d3cf0Call::Sub530080 { id: 0x38C }, locals, state);
    locals.var_6c =
        round_ties_even_f64(locals.report[1] as f64 + state.globals.flt_7cb088 as f64 * 4.0);
    locals.var_24 = round_ties_even_f64(locals.report[0] as f64);
    host.call(
        Sub4d3cf0Call::Sub52f670 {
            eax: Sub4d3cf0Eax::Handle(locals.var_2c),
            edx: locals.var_6c,
            ebx: locals.var_24,
        },
        locals,
        state,
    );
    if state.globals.dword_7cb0b8 == 0 {
        let w = f32::from_bits(host.call(
            Sub4d3cf0Call::Sub52fa80 {
                arg: Sub4d3cf0Eax::Handle(locals.var_2c),
            },
            locals,
            state,
        ));
        locals.var_14 = round_ties_even_f64(w as f64 + locals.report[1] as f64);
        locals.var_2c = host.call(Sub4d3cf0Call::Sub530080 { id: 0x38D }, locals, state);
        let w2 = f32::from_bits(host.call(
            Sub4d3cf0Call::Sub52fa80 {
                arg: Sub4d3cf0Eax::Handle(locals.var_2c),
            },
            locals,
            state,
        ));
        locals.var_34 = round_ties_even_f64(w2 as f64);
        locals.var_6c = round_ties_even_f64(
            (locals.report[3] as f64 - locals.var_34 as f64)
                - state.globals.flt_7cb088 as f64 * 4.0,
        );
        if locals.var_6c > locals.var_14 {
            host.call(
                Sub4d3cf0Call::Sub52f670 {
                    eax: Sub4d3cf0Eax::Handle(locals.var_2c),
                    edx: locals.var_6c,
                    ebx: locals.var_24,
                },
                locals,
                state,
            );
        }
    }
    locals.var_1c = (((locals.report[2] as f64 - locals.report[0] as f64) * 0.699999988079071)
        + locals.report[0] as f64) as f32;
    let speed_int = round_ties_even_f64(locals.var_64 as f64);
    locals.var_40 = speed_int / 1000;
    locals.var_3c = (speed_int / 100) % 10;
    host.call(
        Sub4d3cf0Call::Sub52f950 {
            arg: state.globals.flt_7cb06c,
        },
        locals,
        state,
    );
    if v51 && aux0c - 2 != v63 {
        g.dword_5c09a0 = 0x9FFA_0000;
    } else {
        g.dword_5c09a0 = 0xFFC0_C0C0;
    }
    let comma = matches!(state.globals.dword_7c3c10, 1 | 2 | 5);
    locals.string90 = if comma {
        format!("{},{}", locals.var_40, locals.var_3c)
    } else {
        format!("{}.{}", locals.var_40, locals.var_3c)
    };
    host.call(
        Sub4d3cf0Call::Sprintf {
            comma,
            a: locals.var_40,
            b: locals.var_3c,
        },
        locals,
        state,
    );
    let w = f32::from_bits(host.call(
        Sub4d3cf0Call::Sub52fa80 {
            arg: Sub4d3cf0Eax::Text(locals.string90.clone()),
        },
        locals,
        state,
    ));
    locals.var_34 = round_ties_even_f64(w as f64);
    let h = f32::from_bits(host.call(
        Sub4d3cf0Call::Sub52fb30 {
            arg: Sub4d3cf0Eax::Text(locals.string90.clone()),
        },
        locals,
        state,
    ));
    locals.var_30 = round_ties_even_f64(h as f64);
    let center_y =
        (locals.report[3] as f64 - locals.report[1] as f64) * 0.5 + locals.report[1] as f64;
    locals.var_6c = round_ties_even_f64(center_y - (locals.var_34 / 2) as f64);
    locals.var_24 = round_ties_even_f64(
        ((locals.report[2] as f64 - locals.report[0] as f64) * 0.4000000059604645
            + locals.report[0] as f64)
            - 0.5 * locals.var_30 as f64,
    );
    host.call(
        Sub4d3cf0Call::Sub52f670 {
            eax: Sub4d3cf0Eax::Text(locals.string90.clone()),
            edx: locals.var_6c,
            ebx: locals.var_24,
        },
        locals,
        state,
    );
    g.dword_5bb124 = locals.report[1].to_bits();
    g.dword_5bb128 = locals.var_1c.to_bits();
    g.dword_5bb144 = locals.report[3].to_bits();
    g.dword_5bb148 = locals.var_1c.to_bits();
    state.globals = g;
    host.call(Sub4d3cf0Call::Sub469170 { eax: 1, edx: 0 }, locals, state);
    host.call(Sub4d3cf0Call::Dword9e7fc8, locals, state);
    let c = state.globals.flt_7cb088 as f64;
    let arg0 = (locals.report[1] as f64 + c * 4.0) as f32;
    let arg1 = (locals.report[3] as f64 - c * 2.0) as f32;
    let arg2 = (locals.var_1c as f64 + c * 2.0) as f32;
    let ebx = if state.globals.dword_7c4d24 == state.car.field_1e8 {
        v62
    } else {
        0
    };
    host.call(
        Sub4d3cf0Call::Sub4d47f0 {
            arg0,
            arg1,
            arg2,
            eax: (aux0c - 2) as u32,
            ebx,
            edx: v63 as u32,
        },
        locals,
        state,
    )
}

#[cfg(test)]
mod tests3cf0 {
    use super::*;

    struct Host31 {
        calls: Vec<Sub4d3cf0Call>,
        report: [f32; 4],
        v70: u32,
        ret_4fdbf0: u32,
        ret_4d4490: u32,
        ret_4d4980: u32,
        ret_4d47f0: u32,
        w5: f32,
        h5: f32,
        w38c: f32,
        w38d: f32,
        wtext: f32,
        htext: f32,
    }

    impl Default for Host31 {
        fn default() -> Self {
            Self {
                calls: Vec::new(),
                report: [10.0, 20.0, 300.0, 400.0],
                v70: 0x3000_0000,
                ret_4fdbf0: 5,
                ret_4d4490: 0xAAAA_5555,
                ret_4d4980: 0x1111_2222,
                ret_4d47f0: 0x3333_4444,
                w5: 100.0,
                h5: 50.0,
                w38c: 30.0,
                w38d: 40.0,
                wtext: 50.0,
                htext: 20.0,
            }
        }
    }

    impl Sub4d3cf0Host for Host31 {
        fn call(
            &mut self,
            call: Sub4d3cf0Call,
            locals: &mut Sub4d3cf0Locals,
            state: &mut Sub4d3cf0State,
        ) -> u32 {
            let r = match &call {
                Sub4d3cf0Call::Sub4cee80 { .. } => self.v70,
                Sub4d3cf0Call::Sub4ceed0 { .. } => {
                    locals.report = self.report;
                    0
                }
                Sub4d3cf0Call::Sub4fdbf0 { .. } => self.ret_4fdbf0,
                Sub4d3cf0Call::Sub4d4490 { .. } => self.ret_4d4490,
                Sub4d3cf0Call::Sub4d4980 { .. } => self.ret_4d4980,
                Sub4d3cf0Call::Sub4d47f0 { .. } => self.ret_4d47f0,
                Sub4d3cf0Call::Sub530080 { id } => *id,
                Sub4d3cf0Call::Sub52fa80 { arg } => match arg {
                    Sub4d3cf0Eax::Char5 => self.w5.to_bits(),
                    Sub4d3cf0Eax::Handle(0x38C) => self.w38c.to_bits(),
                    Sub4d3cf0Eax::Handle(0x38D) => self.w38d.to_bits(),
                    _ => self.wtext.to_bits(),
                },
                Sub4d3cf0Call::Sub52fb30 { arg } => match arg {
                    Sub4d3cf0Eax::Char5 => self.h5.to_bits(),
                    _ => self.htext.to_bits(),
                },
                _ => {
                    let _ = state;
                    0
                }
            };
            self.calls.push(call);
            r
        }
    }

    #[test]
    fn batch80_sub_4d3cf0_gates() {
        // mode 2 dispatches straight to sub_4D4490(a1, a2).
        let mut st = Sub4d3cf0State::default();
        st.gauge.mode50 = 2;
        let mut lc = Sub4d3cf0Locals::default();
        let mut h = Host31::default();
        assert_eq!(sub_4d3cf0_upgrade(&mut st, &mut lc, &mut h), 0xAAAA_5555);
        assert_eq!(
            h.calls,
            vec![
                Sub4d3cf0Call::Sub4cee80 { a1: st.a1_value },
                Sub4d3cf0Call::Sub4d4490 {
                    a1: st.a1_value,
                    a2: st.a2_addr
                }
            ]
        );

        // *(v70+0xC)==0 and *(v70+4)==1 both return v70 without drawing.
        for (f0c, f04) in [(0u32, 2u32), (1, 1)] {
            let mut st = Sub4d3cf0State::default();
            st.gauge.field0c = f0c;
            st.gauge.field04 = f04;
            let mut h = Host31::default();
            let mut lc = Sub4d3cf0Locals::default();
            assert_eq!(sub_4d3cf0_upgrade(&mut st, &mut lc, &mut h), h.v70);
            assert_eq!(h.calls, vec![Sub4d3cf0Call::Sub4cee80 { a1: st.a1_value }]);
        }
    }

    #[test]
    fn batch80_sub_4d3cf0_mode1_full_path() {
        let mut st = Sub4d3cf0State::default();
        st.globals.dword_7c4d24 = st.car.field_1e8;
        st.globals.dword_853a98 = 1000;
        st.globals.dword_853a9c = 2000;
        st.globals.word_7cb090 = 100;
        st.globals.word_7cb092 = 200;
        st.globals.flt_7cb088 = 10.0;
        st.globals.flt_7cb08c = 20.0;
        st.globals.dword_7cb094 = 0xABCD;
        let mut h = Host31::default();
        let mut lc = Sub4d3cf0Locals::default();
        assert_eq!(sub_4d3cf0_upgrade(&mut st, &mut lc, &mut h), 0x1111_2222);
        assert_eq!(
            h.calls[3],
            Sub4d3cf0Call::Sub4d2960 {
                x: 20.0,
                y: 10.0,
                w: 380.0,
                h: 290.0,
                color: 0xFF10_0020,
                mode: 0
            }
        );
        assert_eq!(lc.char_buf, [b'3', 0]);
        assert!(h.calls.contains(&Sub4d3cf0Call::Sub52f670 {
            eax: Sub4d3cf0Eax::Text("3".to_string()),
            edx: 240,
            ebx: 130,
        }));
        // Glyph widths: round(100 + 10*6)=160, round(50 + 20*6)=170.
        // Then report[3]=400, report[2]=300 produce the two offset ints.
        assert_eq!(st.globals.flt_5bb0bc, 0.255);
        assert_eq!(st.globals.flt_5bb0c0, 0.0025);
        assert_eq!(st.globals.flt_5bb0dc, 0.885);
        assert_eq!(st.globals.flt_5bb0fc, 0.885);
        assert_eq!(st.globals.flt_5bb0e0, 0.0025);
        assert_eq!(st.globals.flt_5bb100, 0.3175);
        assert_eq!(st.globals.flt_5bb120, 0.3175);
        assert_eq!(st.globals.flt_5bb11c, 0.255);
        assert_eq!(st.globals.dword_5c09a0, 0x9FFA_0000);
        // x87 constants: (400-20)*0.5 - 1000*32*0.0015625 = 140.
        assert_eq!(lc.report[1], 160.0);
        assert!((lc.report[0] - 21.666668).abs() < 1e-4);
        assert_eq!(lc.report[3], 260.0);
        assert!((lc.report[2] - 288.33334).abs() < 1e-3);
        assert_eq!(st.globals.dword_5bb0a4, lc.report[1].to_bits());
        assert_eq!(st.globals.dword_5bb0a8, lc.report[0].to_bits());
        assert_eq!(st.globals.dword_5bb0c4, lc.report[3].to_bits());
        assert_eq!(st.globals.dword_5bb0c8, lc.report[0].to_bits());
        assert_eq!(st.globals.dword_5bb0e4, lc.report[3].to_bits());
        assert_eq!(st.globals.dword_5bb0e8, lc.report[2].to_bits());
        assert_eq!(st.globals.dword_5bb104, lc.report[1].to_bits());
        assert_eq!(st.globals.dword_5bb108, lc.report[2].to_bits());
        assert!(h.calls.contains(&Sub4d3cf0Call::Sub469170 {
            eax: 1,
            edx: 0xABCD
        }));
        assert_eq!(
            h.calls.last(),
            Some(&Sub4d3cf0Call::Sub4d4980 { arg: 600.0 })
        );
    }

    #[test]
    fn batch80_sub_4d3cf0_mode0_full_path() {
        let mut st = Sub4d3cf0State::default();
        st.gauge.mode50 = 0;
        st.globals.dword_7c4d24 = st.car.field_1e8;
        st.globals.dword_7c3c10 = 1;
        st.globals.flt_7cb088 = 10.0;
        st.globals.flt_7cb08c = 20.0;
        let mut h = Host31::default();
        let mut lc = Sub4d3cf0Locals::default();
        assert_eq!(sub_4d3cf0_upgrade(&mut st, &mut lc, &mut h), 0x3333_4444);
        assert_eq!(lc.string90, "0,6");
        assert!(h.calls.contains(&Sub4d3cf0Call::Sprintf {
            comma: true,
            a: 0,
            b: 6
        }));
        assert!(h.calls.contains(&Sub4d3cf0Call::Sub530080 { id: 0x38C }));
        assert!(h.calls.contains(&Sub4d3cf0Call::Sub530080 { id: 0x38D }));
        assert!(h.calls.contains(&Sub4d3cf0Call::Sub52f670 {
            eax: Sub4d3cf0Eax::Handle(0x38C),
            edx: 60,
            ebx: 10
        }));
        assert!(h.calls.contains(&Sub4d3cf0Call::Sub52f670 {
            eax: Sub4d3cf0Eax::Handle(0x38D),
            edx: 320,
            ebx: 10
        }));
        assert!(h.calls.contains(&Sub4d3cf0Call::Sub52f670 {
            eax: Sub4d3cf0Eax::Text("0,6".to_string()),
            edx: 185,
            ebx: 116
        }));
        assert_eq!(lc.var_1c, 213.0);
        assert_eq!(st.globals.dword_5bb124, 20.0f32.to_bits());
        assert_eq!(st.globals.dword_5bb128, 213.0f32.to_bits());
        assert_eq!(st.globals.dword_5bb144, 400.0f32.to_bits());
        assert_eq!(st.globals.dword_5bb148, 213.0f32.to_bits());
        assert_eq!(st.globals.dword_5c09a0, 0xFFC0_C0C0);
        assert_eq!(
            h.calls.last(),
            Some(&Sub4d3cf0Call::Sub4d47f0 {
                arg0: 60.0,
                arg1: 380.0,
                arg2: 233.0,
                eax: 10,
                ebx: 5,
                edx: 3
            })
        );
        // Without comma mode the format switches to "%d.%d".
        let mut st = Sub4d3cf0State::default();
        st.gauge.mode50 = 0;
        st.globals.dword_7c3c10 = 3;
        let mut h = Host31::default();
        let mut lc = Sub4d3cf0Locals::default();
        sub_4d3cf0_upgrade(&mut st, &mut lc, &mut h);
        assert_eq!(lc.string90, "0.6");
        assert!(h.calls.contains(&Sub4d3cf0Call::Sprintf {
            comma: false,
            a: 0,
            b: 6
        }));
    }

    #[test]
    fn batch80_sub_4d3cf0_a1_one_adjusts_metrics() {
        let mut st = Sub4d3cf0State::default();
        st.a1_value = 1;
        st.globals.dword_7c4bec = 1;
        st.globals.word_7cb090 = 100;
        st.globals.word_7cb092 = 200;
        st.globals.flt_7cb088 = 10.0;
        st.globals.flt_7cb08c = 20.0;
        st.globals.dword_853a9c = 2000;
        let mut h = Host31::default();
        let mut lc = Sub4d3cf0Locals::default();
        sub_4d3cf0_upgrade(&mut st, &mut lc, &mut h);
        // report[0]/[2] += 2000*0.5 = 1000 before the x87 recentring.
        assert!((lc.report[0] - 1021.6667).abs() < 1e-3);
        assert!((lc.report[2] - 1288.3334).abs() < 1e-3);
        assert_eq!(st.globals.flt_5bb0e0, 0.2525);
        assert_eq!(st.globals.flt_5bb0c0, 0.2525);
        assert_eq!(st.globals.flt_5bb100, 0.5675);
        assert_eq!(st.globals.flt_5bb120, 0.5675);
    }

    #[test]
    fn batch80_sub_4d3cf0_v51_highlight_and_b8_skip() {
        // speed 900 > 5*1000/6 = 833 -> v51 true, aux0c-2 != v63 -> highlight.
        let mut st = Sub4d3cf0State::default();
        st.car.speed_4e0 = 900;
        let mut h = Host31::default();
        let mut lc = Sub4d3cf0Locals::default();
        let _ = sub_4d3cf0_upgrade(&mut st, &mut lc, &mut h);
        assert_eq!(st.globals.dword_5c09a0, 0x9FFA_0000);

        // Same v51 branch on the non-1 gauge path; dword_7CB0B8 != 0 skips
        // the 0x38D handle and the second glyph placement call.
        let mut st = Sub4d3cf0State::default();
        st.gauge.mode50 = 0;
        st.car.speed_4e0 = 900;
        st.globals.dword_7cb0b8 = 1;
        let mut h = Host31::default();
        let mut lc = Sub4d3cf0Locals::default();
        let _ = sub_4d3cf0_upgrade(&mut st, &mut lc, &mut h);
        assert_eq!(st.globals.dword_5c09a0, 0x9FFA_0000);
        assert!(h.calls.contains(&Sub4d3cf0Call::Sub530080 { id: 0x38C }));
        assert!(!h.calls.contains(&Sub4d3cf0Call::Sub530080 { id: 0x38D }));
    }
}

// ---------------------------------------------------------------------------
// sub_4F5480
// ---------------------------------------------------------------------------

/// `flt_5BFC80[0..4]` read from the retail data section.
pub const SUB_4F5480_BLEND_TABLE: [f32; 4] = [
    f32::from_bits(0x3f80_0000),
    f32::from_bits(0x3f7a_e148),
    f32::from_bits(0x3f6e_147b),
    f32::from_bits(0x3f66_6666),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4f5480Car {
    /// `+0x08`.
    pub pos08: [f32; 3],
    /// `+0x14` (a 3-vector read at start and rewritten in the `0xDC` block).
    pub vec14: [f32; 3],
    /// `+0x34` (row 0 also feeds the local scaled vector).
    pub mat34: Mat3,
    /// `+0x40` / `+0x48`: branch A of the threshold test.
    pub f40: f32,
    pub f48: f32,
    /// `+0x4C` (row 0 also feeds the local scaled vector).
    pub mat4c: Mat3,
    pub field58: f32,
    pub field60: f32,
    pub steer7c: f32,
    pub steer80: f32,
    pub steer84: f32,
    pub scale90: f32,
    pub scale94: f32,
    pub scale98: f32,
    pub mode_a0: u32,
    /// `+0xA4` 9-float copy `v89`.
    pub mat_a4: Mat3,
    pub f_c8: f32,
    pub f_cc: f32,
    pub f_d0: f32,
    pub f_dc: f32,
    /// `+0xF8`: 20-dword report copied to `v87`.
    pub report_f8: [u32; 20],
    pub f_19c: f32,
    pub index_1d8: u32,
}

impl Default for Sub4f5480Car {
    fn default() -> Self {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        Self {
            pos08: [0.0; 3],
            vec14: [0.0; 3],
            mat34: identity,
            f40: 0.0,
            f48: 0.0,
            mat4c: identity,
            field58: 0.0,
            field60: 0.0,
            steer7c: 0.0,
            steer80: 0.0,
            steer84: 0.0,
            scale90: 1.0,
            scale94: 0.0,
            scale98: 1.0,
            mode_a0: 0,
            mat_a4: identity,
            f_c8: 0.0,
            f_cc: 0.0,
            f_d0: 0.0,
            f_dc: 1.0,
            report_f8: [0; 20],
            f_19c: 0.0,
            index_1d8: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4f5480State {
    pub a1_addr: u32,
    pub car: Sub4f5480Car,
    /// `dword_676134` as float.
    pub dword_676134: f32,
    /// `dword_676138` as float.
    pub dword_676138: f32,
    /// Byte `[report[17] + 8]` read when `report[16] != 0`.
    pub report17_byte8: u8,
}

impl Default for Sub4f5480State {
    fn default() -> Self {
        Self {
            a1_addr: 0x4000_0000,
            car: Sub4f5480Car::default(),
            dword_676134: 0.87,
            dword_676138: 0.0,
            report17_byte8: 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub4f5480Locals {
    pub vec14: [f32; 3],
    pub vec5c: [f32; 3],
    pub vec38: [f32; 3],
    pub vec80: [f32; 3],
    pub vec50: [f32; 3],
    pub vec44: [f32; 3],
    pub vec2c: [f32; 3],
    pub vec98: [f32; 3],
    pub report154: [u32; 20],
    pub vec_e0: Mat3,
    pub arr_bc: [f32; 9],
    pub arr_8c: [u32; 3],
    pub mat104: Mat3,
    pub var10: f32,
    pub var18: f32,
    pub var1c: f32,
    pub var20: f32,
    pub var74: f32,
    pub var70: f32,
    pub var6c_f32: f32,
    pub var4: u32,
    pub var14: f32,
    pub arg0: f32,
    pub arg4: f32,
    pub arg8: f32,
}

impl Default for Sub4f5480Locals {
    fn default() -> Self {
        Self {
            vec14: [0.0; 3],
            vec5c: [0.0; 3],
            vec38: [0.0; 3],
            vec80: [0.0; 3],
            vec50: [0.0; 3],
            vec44: [0.0; 3],
            vec2c: [0.0; 3],
            vec98: [0.0; 3],
            report154: [0; 20],
            vec_e0: [0.0; 9],
            arr_bc: [0.0; 9],
            arr_8c: [0; 3],
            mat104: [0.0; 9],
            var10: 0.0,
            var18: 0.0,
            var1c: 0.0,
            var20: 0.0,
            var74: 0.0,
            var70: 0.0,
            var6c_f32: 0.0,
            var4: 0,
            var14: 0.0,
            arg0: 0.0,
            arg4: 0.0,
            arg8: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sub4f5480Call {
    /// `phase 0`: `&vec14`, `phase 1`: `&vec5c`.
    Sub4e9c80 {
        phase: u8,
    },
    /// `phase 0`: `(vec14, vec38)`, `phase 1`: `(vec14, vec80)`,
    /// `phase 2`: `(car.quat14, vec5c)`.
    Sub5470c0 {
        phase: u8,
    },
    Sub439fe0,
    Sub4395f0,
    Sub45ba50 {
        stack0: f32,
        stack1: f32,
    },
    Sub5073f0 {
        weight: f32,
    },
    Sub546fe0,
}

pub trait Sub4f5480Host {
    fn call(
        &mut self,
        call: Sub4f5480Call,
        locals: &mut Sub4f5480Locals,
        state: &mut Sub4f5480State,
    ) -> u32;
}

/// Full model of `sub_4F5480` (0x004F5480, 1684 bytes). Returns AX.
pub fn sub_4f5480_upgrade(
    state: &mut Sub4f5480State,
    locals: &mut Sub4f5480Locals,
    host: &mut impl Sub4f5480Host,
) -> u16 {
    locals.vec14 = state.car.vec14;
    locals.vec_e0 = state.car.mat_a4;
    host.call(Sub4f5480Call::Sub4e9c80 { phase: 0 }, locals, state);
    for i in 0..3 {
        locals.vec38[i] = state.car.mat34[i] * state.car.scale90;
        locals.vec80[i] = state.car.mat4c[i] * state.car.scale98;
    }
    locals.vec50[0] =
        f32::from_bits(host.call(Sub4f5480Call::Sub5470c0 { phase: 0 }, locals, state));
    locals.vec50[1] = -state.car.scale94;
    locals.vec50[2] =
        f32::from_bits(host.call(Sub4f5480Call::Sub5470c0 { phase: 1 }, locals, state));
    let p = vec_mul_mat(&locals.vec50, &state.car.mat34);
    for i in 0..3 {
        locals.vec44[i] = state.car.pos08[i] + p[i] + state.car.vec14[i] * 0.03125;
    }
    locals.report154 = state.car.report_f8;
    host.call(Sub4f5480Call::Sub439fe0, locals, state);
    let flag_byte = if locals.report154[16] != 0 {
        state.report17_byte8
    } else {
        1
    };
    let v8 = flag_byte & 0x1F;
    if locals.report154[16] != 0
        && ((locals.report154[18] >> 16) != 0)
        && v8 != 0
        && v8 != 0x0E
        && locals.report154[19] == 0
    {
        host.call(Sub4f5480Call::Sub4395f0, locals, state);
        locals.vec5c = [locals.arr_bc[3], locals.arr_bc[4], locals.arr_bc[5]];
        locals.var10 = 1.0 - (locals.arg4 - locals.vec5c[1]).abs();
        locals.var18 =
            f32::from_bits(host.call(Sub4f5480Call::Sub5470c0 { phase: 2 }, locals, state));
        let blend = !(locals.var10 >= state.dword_676134)
            && !(locals.var18 >= 0.0)
            && !(locals.arg4 <= locals.vec5c[1]);
        if blend {
            locals.vec5c[1] = 0.0;
            host.call(Sub4f5480Call::Sub4e9c80 { phase: 1 }, locals, state);
            let idx = state.car.index_1d8 as usize;
            let tbl = if idx < SUB_4F5480_BLEND_TABLE.len() {
                SUB_4F5480_BLEND_TABLE[idx]
            } else {
                0.0
            };
            host.call(
                Sub4f5480Call::Sub45ba50 {
                    stack0: state.car.f_19c * 0.03125,
                    stack1: tbl,
                },
                locals,
                state,
            );
        } else {
            locals.var74 = (state.car.f_c8 + f32::from_bits(locals.arr_8c[0])) * 0.5;
            locals.var70 = (state.car.f_cc + f32::from_bits(locals.arr_8c[1])) * 0.5;
            locals.var6c_f32 = (state.car.f_d0 + f32::from_bits(locals.arr_8c[2])) * 0.5;
            host.call(Sub4f5480Call::Sub5073f0 { weight: 0.5 }, locals, state);
        }
    }
    if !(state.car.f_dc > 0.0) {
        locals.arg0 = locals.vec_e0[3];
        locals.arg4 = locals.vec_e0[4];
        locals.arg8 = locals.vec_e0[5];
        let neg = -state.car.f_dc;
        locals.vec98 = [neg * locals.arg0, neg * locals.arg4, neg * locals.arg8];
        for i in 0..3 {
            state.car.pos08[i] += locals.vec98[i];
        }
        state.car.f_dc = 0.0;
        host.call(Sub4f5480Call::Sub546fe0, locals, state);
        locals.vec2c = vec_mul_mat(&state.car.vec14, &locals.mat104);
        if locals.vec2c[2] < state.dword_676138 {
            locals.vec2c[2] = 0.0;
        }
        state.car.vec14 = vec_mul_mat(&locals.vec2c, &locals.vec_e0);
    }
    if state.car.mode_a0 == 2 {
        return (state.a1_addr & 0xFFFF) as u16;
    }
    let a80 = (state.car.steer80 as f64).abs();
    let a7c = (state.car.steer7c as f64).abs();
    let a84 = (state.car.steer84 as f64).abs();
    let thr = f64::from_bits(0x3fef_1c71_c71c_71c7);
    if a80 > thr || a7c > thr || a84 > thr {
        let (x, base_a, base_b) = if a80 > thr {
            (state.car.steer80, state.car.f40, state.car.f48)
        } else if a7c > thr {
            (state.car.steer7c, state.car.mat34[0], state.car.mat34[2])
        } else {
            (state.car.steer84, state.car.mat4c[0], state.car.mat4c[2])
        };
        locals.var14 = if x > 0.0 { 1.0 } else { -1.0 };
        locals.var1c = locals.var14 * base_a - locals.arg0;
        locals.var20 = locals.arg8 - locals.var14 * base_b;
        if locals.var1c.abs() > 0.02 || locals.var20.abs() > 0.02 {
            locals.var4 = 2;
        }
    }
    if locals.var4 != 0 {
        locals.var1c = locals.var1c.clamp(-0.5, 0.5);
        locals.var20 = locals.var20.clamp(-0.5, 0.5);
        state.car.field60 = locals.var1c;
        state.car.field58 = locals.var20;
        (locals.var20.to_bits() & 0xFFFF) as u16
    } else {
        state.car.field60 = 0.0;
        state.car.field58 = 0.0;
        (state.a1_addr & 0xFFFF) as u16
    }
}

#[cfg(test)]
mod tests5480 {
    use super::*;

    struct Host48 {
        calls: Vec<Sub4f5480Call>,
        ret_5470: [f32; 3],
        bc: [f32; 9],
        out3: [f32; 3],
        mat104: Mat3,
    }

    impl Default for Host48 {
        fn default() -> Self {
            Self {
                calls: Vec::new(),
                ret_5470: [0.0; 3],
                bc: [0.0; 9],
                out3: [0.0; 3],
                mat104: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            }
        }
    }

    impl Sub4f5480Host for Host48 {
        fn call(
            &mut self,
            call: Sub4f5480Call,
            locals: &mut Sub4f5480Locals,
            _state: &mut Sub4f5480State,
        ) -> u32 {
            let r = match &call {
                Sub4f5480Call::Sub5470c0 { phase } => self.ret_5470[*phase as usize].to_bits(),
                Sub4f5480Call::Sub4395f0 => {
                    locals.arr_bc = self.bc;
                    locals.arr_8c = [
                        self.out3[0].to_bits(),
                        self.out3[1].to_bits(),
                        self.out3[2].to_bits(),
                    ];
                    0
                }
                Sub4f5480Call::Sub546fe0 => {
                    locals.mat104 = self.mat104;
                    0
                }
                _ => 0,
            };
            self.calls.push(call);
            r
        }
    }

    #[test]
    fn batch80_sub_4f5480_early_and_steering_thresholds() {
        // mode_a0 == 2 still runs the vector preamble but returns before the
        // threshold state machine.
        let mut st = Sub4f5480State::default();
        st.car.mode_a0 = 2;
        st.car.f_dc = 1.0;
        let mut lc = Sub4f5480Locals::default();
        let mut h = Host48::default();
        let ret = sub_4f5480_upgrade(&mut st, &mut lc, &mut h);
        assert_eq!(ret, (st.a1_addr & 0xFFFF) as u16);
        assert_eq!(st.car.field58, 0.0);
        assert_eq!(st.car.field60, 0.0);

        // abs values below dbl_59A4D5 (0.972222...) return with no writes.
        let mut st = Sub4f5480State::default();
        st.car.f_dc = 1.0;
        st.car.steer7c = 0.5;
        st.car.steer80 = -0.9;
        st.car.steer84 = 0.97;
        let mut h = Host48::default();
        let ret = sub_4f5480_upgrade(&mut st, &mut lc, &mut h);
        assert_eq!(ret, (st.a1_addr & 0xFFFF) as u16);
        assert_eq!(st.car.field58, 0.0);
        assert_eq!(st.car.field60, 0.0);
        assert!(!h
            .calls
            .iter()
            .any(|c| matches!(c, Sub4f5480Call::Sub4395f0)));

        // Branch A: |steer80| > thr, sign +, base (f40=2, f48=3), clamp.
        st = Sub4f5480State::default();
        st.car.f_dc = 1.0;
        st.car.steer80 = 1.0;
        st.car.f40 = 2.0;
        st.car.f48 = 2.3;
        lc = Sub4f5480Locals::default();
        lc.arg0 = 1.0;
        lc.arg8 = 2.0;
        let mut h = Host48::default();
        let ret = sub_4f5480_upgrade(&mut st, &mut lc, &mut h);
        assert_eq!(lc.var1c, 0.5);
        assert!((lc.var20 + 0.3).abs() < 1e-6);
        assert_eq!(st.car.field60, 0.5);
        assert!((st.car.field58 + 0.3).abs() < 1e-6);
        assert_eq!(ret, (lc.var20.to_bits() & 0xFFFF) as u16);
        assert_eq!(lc.var4, 2);
    }

    #[test]
    fn batch80_sub_4f5480_branch_b_c_and_zero_state() {
        // Branch B uses mat34[0], mat34[2]; result inside dead zone -> zero.
        let mut st = Sub4f5480State::default();
        st.car.f_dc = 1.0;
        st.car.steer7c = -1.0;
        st.car.mat34 = [0.1, 0.0, 0.2, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut lc = Sub4f5480Locals::default();
        lc.arg0 = -0.1;
        lc.arg8 = -0.2;
        let mut h = Host48::default();
        let _ = sub_4f5480_upgrade(&mut st, &mut lc, &mut h);
        assert_eq!(lc.var4, 0);
        assert_eq!(st.car.field58, 0.0);
        assert_eq!(st.car.field60, 0.0);

        // Branch C uses mat4c[0], mat4c[2] with sign -1.
        let mut st = Sub4f5480State::default();
        st.car.f_dc = 1.0;
        st.car.steer84 = -1.0;
        st.car.mat4c = [0.5, 0.0, 0.25, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut lc = Sub4f5480Locals::default();
        lc.arg0 = 0.0;
        lc.arg8 = 0.5;
        let mut h = Host48::default();
        let _ = sub_4f5480_upgrade(&mut st, &mut lc, &mut h);
        // var1c = -1*0.5 - 0 = -0.5; var20 = 0.5 - (-1)*0.25 = 0.75 -> 0.5
        assert_eq!(lc.var1c, -0.5);
        assert_eq!(lc.var20, 0.5);
        assert_eq!(st.car.field60, -0.5);
        assert_eq!(st.car.field58, 0.5);
    }

    #[test]
    fn batch80_sub_4f5480_dc_block_updates_vectors() {
        let mut st = Sub4f5480State::default();
        st.car.f_dc = -1.0;
        st.car.pos08 = [10.0, 20.0, 30.0];
        st.car.vec14 = [1.0, 2.0, 3.0];
        st.car.mat_a4 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        st.dword_676138 = 10.0;
        st.car.steer7c = 0.0;
        st.car.steer80 = 0.0;
        st.car.steer84 = 0.0;
        let mut lc = Sub4f5480Locals::default();
        lc.arg0 = 99.0;
        lc.arg4 = 99.0;
        lc.arg8 = 99.0;
        let mut h = Host48::default();
        let _ = sub_4f5480_upgrade(&mut st, &mut lc, &mut h);
        // vec_E0[3..6] = (0,1,0); vec98 = -(-1)*that = (0,1,0).
        assert_eq!(lc.vec98, [0.0, 1.0, 0.0]);
        assert_eq!(st.car.pos08, [10.0, 21.0, 30.0]);
        assert_eq!(st.car.f_dc, 0.0);
        // vec2c = vec14 * I = (1,2,3); 3 < 10 -> z=0; then back through I.
        assert_eq!(st.car.vec14, [1.0, 2.0, 0.0]);
        assert!(h.calls.contains(&Sub4f5480Call::Sub546fe0));
    }

    #[test]
    fn batch80_sub_4f5480_render_callbacks_and_blend() {
        // Trigger the 4395F0 path: report[16] != 0, report[18] hiword != 0,
        // report[17]->byte8 & 0x1F is neither 0 nor 14, report[19] == 0.
        let mut st = Sub4f5480State::default();
        st.report17_byte8 = 3;
        st.car.report_f8[16] = 1;
        st.car.report_f8[18] = 0x0001_0000;
        st.car.report_f8[19] = 0;
        st.car.f_dc = 1.0;
        st.car.f_19c = 32.0;
        st.car.index_1d8 = 2;
        let mut lc = Sub4f5480Locals::default();
        lc.arg4 = 0.6;
        let mut h = Host48::default();
        h.ret_5470[2] = -1.0; // var18 < 0
        h.bc[3..6].copy_from_slice(&[1.0, 0.1, 2.0]); // vec5c[1] = 0.1
        h.out3 = [10.0, 20.0, 30.0];
        let _ = sub_4f5480_upgrade(&mut st, &mut lc, &mut h);
        // var10 = 1 - |0.6-0.1| = 0.5 < 0.87; var18=-1<0; arg4>vec5c[1].
        assert!((lc.var10 - 0.5).abs() < 1e-6);
        assert_eq!(lc.vec5c[1], 0.0);
        assert!(h.calls.contains(&Sub4f5480Call::Sub4e9c80 { phase: 1 }));
        assert!(h.calls.contains(&Sub4f5480Call::Sub45ba50 {
            stack0: 1.0,
            stack1: SUB_4F5480_BLEND_TABLE[2],
        }));
        assert!(!h.calls.contains(&Sub4f5480Call::Sub5073f0 { weight: 0.5 }));

        // Normal path: var10 >= threshold -> 5073F0(0.5, &v89).
        let mut lc = Sub4f5480Locals::default();
        lc.arg4 = 0.6;
        let mut h = Host48::default();
        h.ret_5470[2] = -1.0;
        h.bc[3..6].copy_from_slice(&[1.0, 0.6, 2.0]);
        h.out3 = [100.0, 200.0, 300.0];
        let mut st = st.clone();
        let _ = sub_4f5480_upgrade(&mut st, &mut lc, &mut h);
        assert!(h.calls.contains(&Sub4f5480Call::Sub5073f0 { weight: 0.5 }));
        assert_eq!(lc.var74, (st.car.f_c8 + 100.0) * 0.5);
        assert_eq!(lc.var70, (st.car.f_cc + 200.0) * 0.5);
        assert_eq!(lc.var6c_f32, (st.car.f_d0 + 300.0) * 0.5);
        assert!(!h
            .calls
            .iter()
            .any(|c| matches!(c, Sub4f5480Call::Sub45ba50 { .. })));
    }

    #[test]
    fn batch80_sub_4f5480_report_gate_variants() {
        for (report16, report18, byte8, report19) in [
            (0u32, 0x0001_0000u32, 3u8, 0u32),
            (1, 0, 3, 0),
            (1, 0x0001_0000, 0, 0),
            (1, 0x0001_0000, 14, 0),
            (1, 0x0001_0000, 3, 1),
        ] {
            let mut st = Sub4f5480State::default();
            st.report17_byte8 = byte8;
            st.car.report_f8[16] = report16;
            st.car.report_f8[18] = report18;
            st.car.report_f8[19] = report19;
            st.car.f_dc = 1.0;
            let mut lc = Sub4f5480Locals::default();
            let mut h = Host48::default();
            let _ = sub_4f5480_upgrade(&mut st, &mut lc, &mut h);
            assert!(!h
                .calls
                .iter()
                .any(|c| matches!(c, Sub4f5480Call::Sub4395f0)));
            assert!(!h
                .calls
                .iter()
                .any(|c| matches!(c, Sub4f5480Call::Sub5073f0 { .. })));
        }
    }
}
