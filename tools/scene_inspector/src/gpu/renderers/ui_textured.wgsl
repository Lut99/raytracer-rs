//  UI.wgsl
//    by Lut99
//  
//  Description:
//    This file implements the shader for the UI renderer.
//


/***** SPEC *****/
struct VertexInput {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: u32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
}





/***** MAIN *****/
@vertex
fn vs_main(v: VertexInput) -> VertexOutput {
    let color = unpack4xU8(v.color);

    var out: VertexOutput;
    out.clip_position = vec4<f32>(v.pos, 0.0, 1.0);
    out.color = vec4<f32>(f32(color.x) / 255.0, f32(color.y) / 255.0, f32(color.z) / 255.0, f32(color.w) / 255.0);
    out.uv = v.uv;
    return out;
}



@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var sam: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
    // return textureSample(tex, sam, in.uv);
}
