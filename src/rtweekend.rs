// Re-export common types/functions
pub use crate::constants::*;
pub use crate::color::*;
pub use crate::ray::*;
pub use crate::vec3::*;
pub use crate::hittable::*;
pub use crate::hittable_list::*;
pub use crate::sphere::*;
pub use crate::interval::*;
pub use crate::camera::*;
pub use crate::material::*;

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}
