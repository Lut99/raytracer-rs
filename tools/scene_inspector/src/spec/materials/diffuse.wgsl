//  DIFFUSE FRAGMENT.wgsl
//    by Lut99
//  
//  Description:
//    This file implements the fragment shader for diffuse materials.
//


/***** SPEC *****/
struct Diffuse {
    color: vec4<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) normal: vec4<f32>,
}





/***** INPUT *****/
@group(2) @binding(0) var<uniform> mat: Diffuse;





/***** MAIN *****/
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return mat.color;
}
