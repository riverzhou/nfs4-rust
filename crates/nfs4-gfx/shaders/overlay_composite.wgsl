// Full-screen composite shader for the split race overlay/HUD layers
// (retail 0x1002A3A0 / 0x1002A1F0, 6 vertices at vertex offset 99994).
//
// The layer textures are rendered at the swapchain extent with the same
// top-left screen-space convention as the main scene pass, so sampling with
// uv=(0,0) at NDC (-1,-1) preserves the layer orientation exactly.

@group(0) @binding(0) var layer_tex: texture_2d<f32>;
@group(0) @binding(1) var layer_samp: sampler;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
    var positions = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, 1.0),
    );
    var uvs = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );
    var out: VsOut;
    out.clip = vec4<f32>(positions[vid], 0.0, 1.0);
    out.uv = uvs[vid];
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let c = textureSample(layer_tex, layer_samp, in.uv);
    // Round706: the retail composite pass does NOT run a dedicated copy
    // shader.  In the same-run RDC the layer composite (event 1242, pipeline
    // 551) binds the SAME thrash shader modules as the scene/glow passes
    // (fragment ResourceId 155, vertex 154), with flags=0 and neutral
    // tint/gamma.  The thrash fragment shader ends with
    //   if (a < 0.005 && r + g + b < 0.005) discard;
    // (shader.frag.spvasm:363-378; crates/nfs4-gfx/shaders/thrash.wgsl:161-166).
    // Without it the layer's 1/255 additive glow fringe (alpha 0) survives the
    // straight-alpha composite: out.r = layer.r + main.r*(1-layer.a) adds one
    // R level on 1,690 px at tick451.  The RDC PixelHistory shows the retail
    // composite's shaderOut is 0 where the layer texel is (1/255,0,0,0), and
    // 11/255 where it is (11/255,0,0,0) (sum >= 0.005), confirming the test.
    if (c.a < 0.005 && (c.r + c.g + c.b) < 0.005) {
        discard;
    }
    return c;
}
