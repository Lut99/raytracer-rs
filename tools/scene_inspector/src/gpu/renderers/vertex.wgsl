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

struct Transforms {
    transforms: mat4x4<f32>,
}

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
}





/***** INPUT *****/
@group(0) @binding(0) var<uniform> camera: CameraUniform;
@group(2) @binding(0) var<uniform> transforms: Transforms;





/***** MAIN *****/
@vertex
fn vs_main(v: VertexInput) -> VertexOutput {
    // Compute the "real" object position
    let pos = transforms.transforms * vec4<f32>(v.position, 1.0);

    // Populate the output by computing the rest
    var out: VertexOutput;
    out.clip_position = camera.view_proj * pos;
    out.pos = pos.xyz;
    out.normal = (transforms.transforms * vec4<f32>(v.normal, 1.0)).xyz;
    return out;
}
