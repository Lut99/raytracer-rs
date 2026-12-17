//  UI.wgsl
//    by Lut99
//  
//  Description:
//    This file implements the shader for the UI renderer.
//


/***** SPEC *****/
struct Locals {
    width: f32,
    height: f32,
    pixels_per_point: f32,
}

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





/***** HELPERS *****/
/// Unpacks eGUI's logical coordinates to wgpu coordinates.
/// See: <https://github.com/emilk/egui/blob/main/crates/egui-wgpu/src/egui.wgsl>
fn position_from_screen(screen_pos: vec2<f32>) -> vec4<f32> {
    return vec4<f32>(
        2.0 * screen_pos.x / locals.width - 1.0,
        1.0 - 2.0 * screen_pos.y / locals.height,
        0.0,
        1.0,
    );
}

/// Unpacks eGUI's colors to wgpu coordinates.
/// See: <https://github.com/emilk/egui/blob/main/crates/egui-wgpu/src/egui.wgsl>
fn unpack_color(color: u32) -> vec4<f32> {
    return vec4<f32>(
        f32(color & 255u),
        f32((color >> 8u) & 255u),
        f32((color >> 16u) & 255u),
        f32((color >> 24u) & 255u),
    ) / 255.0;
}





/***** MAIN *****/
@group(0) @binding(0) var<uniform> locals: Locals;

@vertex
fn vs_main(v: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = position_from_screen(v.pos);
    out.color = unpack_color(v.color);
    out.uv = v.uv;
    return out;
}



@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var sam: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Incredible.
    // <https://github.com/emilk/egui/blob/main/crates/egui-wgpu/src/egui.wgsl>
    return in.color * textureSample(tex, sam, in.uv);
}
