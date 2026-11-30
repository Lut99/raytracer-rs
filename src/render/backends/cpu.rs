//  COMMON.rs
//    by Lut99
//
//  Description:
//!   Contains some common functions across CPU-based renderers.
//

use crate::hitlist::HitList;
use crate::math::{Color, Ray, Vec3, fty, random};
use crate::specifications::materials::RayOrPDF;
use crate::specifications::objects::pdf::PDF;
use crate::specifications::scene::{Background, Environment};


/***** LIBRARY *****/
/// Computes an Rgba quadruplet based on what the Ray hits.
///
/// # Arguments
/// - `ray`: The [`Ray`] who's color to compute.
/// - `world`: A [`HitTree`] that describes what to render.
/// - `depth`: The maximum number of times we bounce.
/// - `env`: An [`Environment`]-struct relating properties about the environment.
///
/// # Returns
/// A new [`Rgba`] struct that contains the matched color.
pub fn ray_color(ray: Ray, world: &HitList, depth: usize, env: &Environment) -> Color {
    // We stop if there is no more to bounce
    if depth == 0 {
        return Color::BLACK;
    }

    // Try to find the object that hits closest
    match world.hit_full(ray, 0.001, fty::INFINITY, env) {
        Some(record) => {
            // Compute if the material emits anything
            let color_from_emission = record.emitted();

            // Scatter the ray now we've found it
            match record.scatter(ray, env) {
                // Return the recursive bounce of the returned ray + whatever we ourselves emit
                Some(rec) => {
                    // Update: _if_ we hit, then compensate the found color value for the bias
                    // introduced by the scattering PDF

                    // Decide how to bounce the ray; either simply, if it's a specular material;
                    // but if it's stochastic, we get the PDF.
                    let pdf = match rec.ray_or_pdf {
                        RayOrPDF::Ray(scatter) => return rec.attenuation * ray_color(scatter, world, depth - 1, env),
                        RayOrPDF::PDF(pdf) => pdf,
                    };

                    if world.has_lights() {
                        // Compute the new scatter, which is from either the material or the lights
                        // distribution, randomly
                        let lights_pdf = world.light_pdf();
                        let scatter: Ray = Ray::with_time(
                            record.data.hit,
                            if random::fty() < 0.5 {
                                pdf.sample(ray.time, record.data.hit).unit()
                            } else {
                                lights_pdf.sample(ray.time, record.data.hit).unit()
                            },
                            ray.time,
                        );

                        // Compute the PDF values based on the scatter, which averages the found one with the lights one
                        let comb_pdf_value = 0.5 * pdf.value(scatter, env) + 0.5 * lights_pdf.value(scatter, env);
                        let scattering_pdf = record.pdf(ray, env, scatter);

                        // Finally, use them in the result
                        let sample_color = ray_color(scatter, world, depth - 1, env);
                        color_from_emission + ((rec.attenuation * scattering_pdf * sample_color) / comb_pdf_value)
                    } else {
                        // If there are no lights in the scene, use the material PDF only
                        let scatter = Ray::with_time(record.data.hit, pdf.sample(ray.time, record.data.hit).unit(), ray.time);
                        let sample_color = ray_color(scatter, world, depth - 1, env);
                        color_from_emission + (rec.attenuation * sample_color)
                    }
                },

                // We can simply return the emitted color
                None => color_from_emission,
            }
        },

        // Otherwise, return the background color
        None => match env.background {
            Background::IlluminatedSky => {
                // Skybox of old
                let udir: Vec3 = ray.direct.unit();
                let t: fty = 0.5 * (udir.y + 1.0);
                ((1.0 - t) * Color::new(1.0, 1.0, 1.0, 0.0) + t * Color::new(0.5, 0.7, 1.0, 0.0)).opaque()
            },

            Background::Color(color) => color,
            Background::None => Color::BLACK,
        },
    }
}
