mod vec3;
mod color;
mod ray;
mod sphere;
mod hittable;
mod hittable_list;
mod rtweekend;
mod constants;
mod interval;
mod camera;
mod material;

use crate::rtweekend::*;
use std::io;
use std::sync::Arc;

fn main() -> io::Result<()>{

    // World
    let mut world = HittableList::new();

    let material_ground = Arc::new(Lambertian::new(Color::new(0.8, 0.8, 0.0)));
    let material_center = Arc::new(Metal::new(Color::new(0.1, 0.2, 0.5), 0.0));
    let material_left = Arc::new(Metal::new(Color::new(0.8, 0.8, 0.8), 0.7));
    let material_right = Arc::new(DiffuseLight::new(Color::new(0.8, 0.6, 0.2), 10.0));

    world.add(Box::new(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0, material_ground)));
    world.add(Box::new(Sphere::new(Point3::new(0.0, 0.0, -1.2), 0.5, material_center)));
    world.add(Box::new(Sphere::new(Point3::new(-1.0, 0.0, -1.0), 0.5, material_left)));
    world.add(Box::new(Sphere::new(Point3::new(1.0, 0.0, -1.0), 0.5, material_right)));

    let mut cam = Camera::default();
    cam.aspect_ratio = 16.0 / 10.0;
    cam.image_width = 1920;
    cam.samples_per_pixel = 1000;
    cam.max_depth = 50;

    cam.render(&world)?;
    Ok(()) 
}
