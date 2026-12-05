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
    @location(0) normal: vec4<f32>,
}





/***** INPUT *****/
@group(0) @binding(0) var<uniform> camera: CameraUniform;
@group(1) @binding(0) var<uniform> transforms: Transforms;





/***** MAIN *****/
@vertex
fn vs_main(v: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = camera.view_proj * transforms.transforms * vec4<f32>(v.position, 1.0);
    out.normal = camera.view_proj * transforms.transforms * vec4<f32>(v.normal, 1.0);
    return out;
}
