//  SIMPLE.rs
//    by Lut99
//
//  Description:
//!   Defines simple materials that don't do lighting.
//

use super::Material;


/***** LIBRARY *****/
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct StaticColor {
    color: [f32; 4],
}
