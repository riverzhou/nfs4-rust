// NFS4 THRASH-compatible vertex shader.
//
// The original game hands the renderer *pre-transformed* vertices (D3D
// TLVertex: screen-space XYZ, RHW, diffuse colour, specular, UV). This shader
// reproduces that contract on Vulkan:
//   * x,y are pixels in a top-left origin screen space
//   * z is the depth value in [0, 1] (Vulkan convention)
//   * rhw is 1/w, used to rebuild a perspective-correct clip position
//
// Colour is packed exactly like D3DCOLOR (0xAARRGGBB).

struct Push {
    viewport: vec2<f32>,
    _pad: vec2<f32>,
    tint: vec4<f32>,
    /// x = depth bias (NDC), y = gamma, z = alpha reference, w = alpha func.
    params: vec4<f32>,
    fog_color: vec4<f32>,
    /// x = mode (0 linear, 1 exp, 2 exp2), y = density, z = near, w = far.
    fog_params: vec4<f32>,
    /// Retail fragment flags; bit 1 alpha test, bit 2 perspective UV.
    flags: u32,
    /// Round713: runtime 1.0 (written in draw_range).  Optimization barrier
    /// for ndc_from_px; see the comment there.
    one: f32,
    /// x = fogDepthNear, y = fogDepthFar (retail remaps the fog coordinate with
    /// these before applying the distance curve).
    fog_depth: vec2<f32>,
};

@group(0) @binding(2) var<uniform> push: Push;

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) rhw: f32,
    /// Round716: retail reads inColor/inSpec as B8G8R8A8_UNORM vertex
    /// attributes (RDC VkVertexInputAttributeDescription), i.e. the GPU's
    /// fixed-function UNORM conversion produces the floats.  Use the same
    /// format in our pipeline instead of unpacking the D3DCOLOR in WGSL.
    @location(2) color: vec4<f32>,
    @location(3) specular: vec4<f32>,
    @location(4) uv: vec2<f32>,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    /// Round706: retail's vertex shader hands the rasterizer gl_Position.w = 1
    /// and the *premultiplied* texture coordinate inUvRhw = uv * rhw (the
    /// same f32 product the game's CPU vertex transform produced), see the
    /// same-run RDC vertex buffer at event 890: inUvRhw=(0.014741,0.014741)
    /// where inUvAffine=(1,1) and rhw=0.014741.  Its fragment shader then
    /// divides the linearly interpolated premultiplied coordinate by the
    /// linearly interpolated rhw.  Using the hardware perspective-correct
    /// interpolator with clip.w = 1/rhw instead recomputes 1/(1/rhw) and is
    /// off by a few ULP, which flips the final UNORM8 rounding on a sparse set
    /// of pixels (tick451).  Interpolate uv*rhw linearly and divide, exactly
    /// as retail.
    @location(0) @interpolate(linear) uv_rhw: vec2<f32>,
    /// Retail vertex shader has gl_Position.w = 1, so color/specular are
    /// linearly interpolated in screen space.  Keep clip.w=1/rhw for the
    /// project's negative-rhw near-plane clipping convention, but mark these
    /// outputs linear to reproduce retail interpolation.
    @location(1) @interpolate(linear) color: vec4<f32>,
    /// Linearly interpolated rhw (retail fragUvRhw.z); fogCoordinate is
    /// 1 / max(abs(interpolatedRhw), 1e-6).
    @location(2) @interpolate(linear) fog_w: f32,
    @location(3) @interpolate(linear) spec: vec3<f32>,
    /// Screen-space (affine) UV when retail flag bit 2 is clear.
    @location(4) @interpolate(linear) uv_linear: vec2<f32>,
};


/// Round707: correctly rounded (to f32) value of 2*px/extent - 1, matching
/// retail's CPU-side NDC (inScreenPositionRhw.xy) bit for bit.
///
/// Round713: the TwoSum low term below used to be folded to 0 by the NVIDIA
/// shader compiler on the RTX 4090, so the shader produced ndc_y = 0xbf6ebd83
/// for draw 789 vertex 0 (px=72.814476, extent=2160) instead of retail's
/// 0xbf6ebd82 (the IEEE f32 TwoSum error there is 4.5776367e-5).  The 1-ULP
/// NDC difference moved the interpolated uv by ~5e-5 and flipped 23 pixels.
/// Two barriers are needed:
///   * `b` is multiplied by a runtime `one` (1.0 from the push block) so the
///     compiler cannot reassociate a - (d - (d - a)) to 0;
///   * the `d - b` and `-extent - b` terms go through explicit fma() calls so
///     the multiply by `one` cannot be contracted into them (the fused form
///     is exact == a when one == 1 and would drop the error term again).
/// The GlslStd450 Fma on the division residual is honoured by the driver.
/// With these barriers the RTX 4090 returns the oracle NDC bits for draw
/// 789's vertices again (was 1 ULP off); the formula matches all 58082
/// VB106-matched trace axes in the f32 model.
fn ndc_from_px(px: f32, extent: f32, one: f32) -> f32 {
    let a = px * 2.0;
    let d = a - extent;
    // TwoSum error of  a - extent  (exact low part e).
    let b = (d - a) * one;
    let e = (a - fma(-b, one, d)) + fma(-b, one, -extent);
    let r0 = d / extent;
    // Exact residual of r0*extent against d, plus the TwoSum low part.
    let f = fma(-r0, extent, d);
    return r0 + (f + e) / extent;
}

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    // Vulkan NDC: x right, y down, z 0..1.
    // Round707: recover the CPU's original NDC from our screen-space Rvx
    // x/y.  The old x/W*2-1 rounded twice (x/W then *2-1), 1-2 ULP off the
    // oracle inScreenPositionRhw.xy (RDC ResourceId::106); (2x-W)/W was
    // better but still loses the low bit when x < W/4 (the 2x-W subtract
    // rounds).  The oracle NDC equals the correctly rounded value of
    // 2*x/W-1 (gate x_ndc_exact = matched for P447), so compute it with a
    // TwoSum error term for 2x-W plus one FMA division refinement.  This
    // reproduces the RDC NDC bits for 28990/30042 main-scene trace vertices
    // (the remainder are generated geometry absent from the RDC VB) vs
    // 28392 for (2x-W)/W and 2097 for x/W*2-1.
    let ndc_x = ndc_from_px(in.pos.x, push.viewport.x, push.one);
    let ndc_y = ndc_from_px(in.pos.y, push.viewport.y, push.one);
    // Round706: retail's vertex shader is gl_Position = vec4(inScreen.x,
    // inScreen.y, z + bias, 1.0) -- w is EXACTLY 1.0
    // (retail_vulkana_vert.spvasm: inScreenPositionRhw.x/y are already NDC,
    // shader.frag path unfazed).  Keeping clip.w = 1/rhw (the old
    // "negative-rhw near-plane clipping" convention) made the rasterizer's
    // perspective divide round the screen position of 1-ULP-different vertices
    // (e.g. 3/36 of draw 429's screen coords, 362/3834 of draw 462's), which
    // perturbs the interpolated UV/colour and flips the last UNORM8 bit on
    // a sparse set of pixels.  Use w=1 for every positive rhw exactly like retail; only the
    // project's negative-rhw near-plane-clipped vertices keep the old w.
    let w = select(1.0, 1.0 / in.rhw, in.rhw < 0.0);
    // Retail expands z with fmax(0,z) then fmin(1,z) before the vertex
    // shader adds the depth-bias term.
    let z = (clamp(in.pos.z, 0.0, 1.0) + push.params.x) * w;
    out.clip = vec4<f32>(ndc_x * w, ndc_y * w, z, w);
    out.uv_rhw = in.uv * in.rhw;
    out.uv_linear = in.uv;
    out.fog_w = in.rhw;
    out.color = in.color;
    out.spec = in.specular.rgb;
    return out;
}

fn alpha_pass(func: u32, a: f32, reference: f32) -> bool {
    // D3D CMP_* encoding: 1 NEVER, 2 LESS, 3 EQUAL, 4 LESSEQUAL, 5 GREATER,
    // 6 NOTEQUAL, 7 GREATEREQUAL, 8 ALWAYS.  The EQUAL/NOTEQUAL epsilon is the
    // retail vulkana SPIR-V immediate `%float_0_00196078443` (0.00196078443,
    // = 0.5/255; shader.frag.spvasm:133,278,309), the same constant used for
    // the colour-key RGB threshold.  The old 0.00196 was the naga-compiled
    // replay shader's rounded value, not retail.
    switch func {
        case 1u: { return false; }
        case 2u: { return a < reference; }
        case 3u: { return abs(a - reference) <= 0.00196078443; }
        case 4u: { return a <= reference; }
        case 5u: { return a > reference; }
        case 6u: { return abs(a - reference) > 0.00196078443; }
        case 7u: { return a >= reference; }
        case 8u: { return true; }
        default: { return true; }
    }
}

/// Float `!=` in WGSL is compiled by naga to OpFOrdNotEqual (ordered: false
/// when either operand is NaN), but the retail vulkana SPIR-V uses
/// OpFUnordNotEqual for its five float "not equal" tests (gamma at
/// shader.frag.spvasm:444, fogDepthNear/Far at :511/:518, fog near/far at
/// :545/:552).  `==` is OpFOrdEqual (false for NaN), so negating it has
/// exactly the FUnordNotEqual truth table, including NaN.
fn ne_unord(a: f32, b: f32) -> bool {
    return !(a == b);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let flags = push.flags;
    // Retail flag bit 2: 1 = perspective-correct UV, 0 = affine (screen-space)
    // UV.  Retail's fragment shader computes fragUvRhw.xy / interpolatedRhw
    // (shader.frag.spvasm:177-195); uv_rhw was premultiplied in the VS above
    // and both inputs are linear in screen space (retail gl_Position.w = 1).
    let uv = select(in.uv_linear, in.uv_rhw / vec2<f32>(in.fog_w), (flags & 4u) != 0u && abs(in.fog_w) > 0.000001);
    let t = textureSample(tex, samp, uv);

    // Retail flag bit 0: black/transparent colour key.
    if (flags & 1u) != 0u {
        // Retail 0x100316D0 / SPIR-V (shader.frag.spvasm:203-242):
        // rgbBlack = (r<=eps) OR (g<=eps) OR (b<=eps), from the short-circuit
        // OpPhi chain at :222-234.  (The earlier AND reading was wrong.)
        let black = t.r <= 0.00196078443
            || t.g <= 0.00196078443
            || t.b <= 0.00196078443;
        // Retail alpha threshold immediate is %float_0_00100000005.
        if t.a <= 0.00100000005 || black {
            discard;
        }
    }

    // Retail flag bit 1: D3D alpha test on the texture alpha (not the
    // vertex-modulated alpha).
    if (flags & 2u) != 0u {
        let func = u32(push.params.w);
        if func != 0u && !alpha_pass(func, t.a, push.params.z) {
            discard;
        }
    }

    let c = in.color * push.tint;
    var rgb = t.rgb * c.rgb;
    var a = t.a * c.a;

    // Retail flag bit 5: discard fully transparent fragments.
    if (flags & 32u) != 0u && a == 0.0 {
        discard;
    }

    // Retail flag bit 3: add per-vertex specular.
    if (flags & 8u) != 0u {
        rgb = min(rgb + in.spec, vec3<f32>(1.0));
    }

    // Retail fragment shader (shader.frag.spvasm:362-378) has this extra
    // discard after the specular add: finalColor.a < 0.005 AND
    // (r+g+b) < 0.005 -> OpKill.  It was wrongly removed in Fix-041.
    if a < 0.005 && (rgb.r + rgb.g + rgb.b) < 0.005 {
        discard;
    }

    // GPU fog (vulkana modes: 1 linear, 2 exp, 3 exp2).
    let fog_mode = u32(push.fog_params.x);
    if fog_mode != 0u {
        // Retail: fogCoordinate = 1/|rhw|, then remapped by fogDepthNear/Far.
        var d = 1.0 / max(abs(in.fog_w), 0.000001);
        let near_depth = push.fog_depth.x;
        let far_depth = push.fog_depth.y;
        let depth_range = far_depth - near_depth;
        if ((ne_unord(near_depth, 0.0) || ne_unord(far_depth, 1.0)) && depth_range > 0.0) {
            d = (d - near_depth) / depth_range;
        }
        let density = push.fog_params.y;
        // Round706: retail keeps *visibility* (1 = no fog, 0 = full fog) and
        // mixes in that form: FMix(FogColor, finalColor.rgb, visibility)
        // (retail_vulkana_frag.spvasm:384-399).  The old code formed the fog
        // amount 1-visibility, clamped it and called mix(rgb, fog, amount):
        // 1-(1-v) is not bit-identical to v in f32 and the operands of FMix
        // were swapped, which moved pixels at tick451 across a UNORM8 rounding
        // boundary.  Mirror the retail operand order and clamp here.
        var visibility = 1.0;
        if fog_mode == 1u {
            // Retail FogVisibility() linear branch: if
            // (near != 0 || far != 1) && (far - near) > 0, visibility =
            // clamp((far - fogCoordinate) / (far - near), 0, 1); otherwise 1.
            let near = push.fog_params.z;
            let far = push.fog_params.w;
            if (ne_unord(near, 0.0) || ne_unord(far, 1.0)) && far > near {
                visibility = clamp((far - d) / (far - near), 0.0, 1.0);
            }
        } else if fog_mode == 2u {
            // Retail FogVisibility exp branch: exp(-max(density*d, 0)).
            visibility = exp(-max(density * d, 0.0));
        } else if fog_mode == 3u {
            let x = density * d;
            // Retail FogVisibility exp2 branch: x = density*d; exp(-x*x).
            visibility = exp(-x * x);
        }
        rgb = mix(push.fog_color.rgb, rgb, visibility);
    }

    // Gamma (state 46, float bit pattern; 1.0 = off).  Retail applies the
    // INVERSE exponent: pow(rgb, 1 / max(gamma, 0.25)).  Its guard is only
    // FUnordNotEqual(gamma, 1.0), so gamma <= 0 still runs with max(gamma,0.25)
    // and a NaN gamma also takes the pow branch.
    let gamma = push.params.y;
    if ne_unord(gamma, 1.0) {
        rgb = pow(
            clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)),
            vec3<f32>(1.0 / max(gamma, 0.25)),
        );
    }
    // Retail flag bit 4: force opaque output.
    if (flags & 16u) != 0u {
        a = 1.0;
    }
    return vec4<f32>(rgb, a);
}
