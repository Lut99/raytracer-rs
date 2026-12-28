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

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
}





/***** INPUT *****/
@group(0) @binding(0) var<uniform> camera: CameraUniform;





/***** MAIN *****/
@vertex
fn vs_main(@builtin(instance_index) i: u32) -> VertexOutput {
    var out: VertexOutput;
    let ix = i % 3;
    let iy = i / 3;
    if ix == 0 {
        out.clip_position = vec4<f32>(      f32(iy), 0.0, 0.0, 1.0);
    } else if ix == 1 {
        out.clip_position = vec4<f32>(1.0 + f32(iy), 0.0, 0.0, 1.0);
    } else if ix == 2 {
        out.clip_position = vec4<f32>(      f32(iy), 1.0, 0.0, 1.0);
    }
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4(1.0, 0.0, 0.0, 1.0);
}
