//  DIFFUSE FRAGMENT.wgsl
//    by Lut99
//  
//  Description:
//    This file implements the fragment shader for diffuse materials.
//


/***** SPEC *****/
struct Lights {
    lights: array<mat2x4<f32>>,
}

struct Diffuse {
    color: vec4<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
}





/***** INPUT *****/
@group(1) @binding(0) var<storage> lights: Lights;
@group(3) @binding(0) var<uniform> mat: Diffuse;





/***** MAIN *****/
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    const ambient_strength = 0.1;
    // NOTE: The first light is the ambient lighting stub, always present
    let light_count = arrayLength(&lights.lights);
    let mat_color: vec4<f32> = mat.color;

    // First, loop thru all lights and compute the distance of this point to all points
    var total_distance_2 = 0.0;
    for (var i: u32 = 1; i < light_count; i++) {
        let pos: vec4<f32> = lights.lights[i][0];
    
        let dist = pos.xyz - in.pos;
        total_distance_2 += dist.x * dist.x + dist.y * dist.y + dist.z * dist.z;
    }

    // Loop thru all lights
    var overall_light = (1.0 / f32(light_count)) * lights.lights[0][1];
    for (var i: u32 = 1; i < light_count; i++) {
        let pos: vec4<f32> = lights.lights[i][0];
        let color: vec4<f32> = lights.lights[i][1];

        // Compute the distance of this pixel to the light
        let dist = pos.xyz - in.pos;
        let dist_2 = dist.x * dist.x + dist.y * dist.y + dist.z * dist.z;
        
        // Define the ambient lighting for this light
        let ambient_color = color * ambient_strength;
        let light_dir = normalize(dist);
        let diff_strength = max(dot(in.normal, light_dir), 0.0);
        let diff_color = color * diff_strength;

        // Compute the fraction of this light's contribution to the overall
        let frac = dist_2 / total_distance_2;
        overall_light += frac * (ambient_color + diff_color);
    }

    // Return the result
    let result = overall_light.xyz * mat_color.xyz;
    return vec4<f32>(result, 1.0);
}
