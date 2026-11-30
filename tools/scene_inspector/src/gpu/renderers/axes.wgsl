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
    @location(0) position: f32,
    @location(1) axis: u32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) axis: f32,
}





/***** INPUT *****/
@group(0) @binding(0) var<uniform> camera: CameraUniform;





/***** MAIN *****/
@vertex
fn vs_main(v: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    if v.axis == 0 {
        out.clip_position = camera.view_proj * vec4<f32>(v.position, 0.0, 0.0, 1.0);
    } else if v.axis == 1 {
        out.clip_position = camera.view_proj * vec4<f32>(0.0, v.position, 0.0, 1.0);
    } else {
        out.clip_position = camera.view_proj * vec4<f32>(0.0, 0.0, v.position, 1.0);
    }
    out.axis = f32(v.axis);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    if in.axis == 0.0 {
        return vec4<f32>(1.0, 0.0, 0.0, 1.0);
    } else if in.axis == 1.0 {
        return vec4<f32>(0.0, 1.0, 0.0, 1.0);
    } else {
        return vec4<f32>(0.0, 0.0, 1.0, 1.0);
    }
}
