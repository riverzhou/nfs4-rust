// Round 736 debug probe: dump the per-sample depth of the 8x MSAA depth
// attachment for a fixed window of the 3840x2160 frame.
//
// `vkCmdCopyImageToBuffer` cannot read a multisampled depth image (copies
// require SAMPLE_COUNT_1_BIT), which is why the Round 735 attempt returned
// garbage.  A compute shader can `textureLoad` each sample of the depth
// texture directly; the result lands in a host-visible storage buffer.
//
// Window: x = [1664, 2016), y = [896, 976) covers both residual clusters
// (x=1711 y=930..935 and x=1937..1959 y=942..945).  Layout of the output is
// row-major, 8 f32 per pixel, sample index innermost (s0..s7).

const X0: i32 = 1664;
const Y0: i32 = 896;
const WIDTH: i32 = 352;
const HEIGHT: i32 = 80;

@group(0) @binding(0) var depth_tex: texture_depth_multisampled_2d;
@group(0) @binding(1) var<storage, read_write> out_depth: array<f32>;
@group(0) @binding(2) var color_tex: texture_multisampled_2d<f32>;
@group(0) @binding(3) var<storage, read_write> out_color: array<vec4<f32>>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if gid.x >= u32(WIDTH) || gid.y >= u32(HEIGHT) {
        return;
    }
    let px = vec2<i32>(X0 + i32(gid.x), Y0 + i32(gid.y));
    let base = (gid.y * u32(WIDTH) + gid.x) * 8u;
    for (var s: i32 = 0; s < 8; s = s + 1) {
        out_depth[base + u32(s)] = textureLoad(depth_tex, px, s);
        out_color[base + u32(s)] = textureLoad(color_tex, px, s);
    }
}
