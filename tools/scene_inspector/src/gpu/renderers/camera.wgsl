//  VERTEX.wgsl
//    by Lut99
//  
//  Description:
//    This file implements the vertex shader for most of the renderers.
//


/***** SPEC *****/
struct CameraUniform {
    view_proj: mat4x4<f32>,
}

struct VertexInput {
    @location(0) pos: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
}





/***** INPUT *****/
@group(0) @binding(0) var<uniform> camera: CameraUniform;





/***** MAIN *****/
@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    // Write the result to out
    var out: VertexOutput;
    out.clip_position = camera.view_proj * vec4<f32>(in.pos, 1.0);
    return out;
}

@fragment
fn fs_main_viewport(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4(1.0, 0.0, 0.0, 1.0);
}

@fragment
fn fs_main_camera(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4(1.0, 0.0, 0.0, 1.0);
}
