//  DIFFUSE FRAGMENT.wgsl
//    by Lut99
//  
//  Description:
//    This file implements the fragment shader for diffuse materials.
//


/***** SPEC *****/
struct DiffuseLight {
    color: vec4<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
}





/***** INPUT *****/
@group(3) @binding(0) var<uniform> mat: DiffuseLight;





/***** MAIN *****/
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return mat.color;
}
