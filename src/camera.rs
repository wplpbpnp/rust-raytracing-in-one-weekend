use crate::hittable::*;
use crate::ray::Ray;
use crate::interval::Interval;
use crate::vec3::{Point3, Vec3, unit_vector};
use std::io::{self, Write};
use crate::color::*;
use crate::constants::*;
use rand::Rng;
use crate::material::Material;

#[derive(Copy, Clone, Debug, Default)]
pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: usize,
    pub samples_per_pixel: usize,
    pub max_depth: usize,

    image_height: usize,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,    // Offset pixel to the right
    pixel_delta_v: Vec3,    // Offset pixel below
    pixel_samples_scale: f64,   // Color scale factor for a sum of pixel samples
}

impl Camera {
    
    pub fn render(&mut self, world: &dyn Hittable) -> io::Result<()> {
        self.initialize();

         // Render
        let mut out = io::BufWriter::new(io::stdout().lock());
        let mut err = io::stderr().lock();

        writeln!(out, "P3")?;
        writeln!(out, "{} {}", self.image_width, self.image_height)?;
        writeln!(out, "255")?;

        for j in 0..self.image_height {
            write!(err, "\rScanlines remaining: {} ", self.image_height - j)?;
            err.flush()?;

            for i in 0..self.image_width {
                let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                
                for _sample in 0..self.samples_per_pixel {
                    let r = self.get_ray(i, j);
                    pixel_color += self.ray_color(&r, self.max_depth, world);
                }
                write_color(&mut out, &(pixel_color * self.pixel_samples_scale))?;
            }
        }


        writeln!(err, "\rDone.                     ")?;
        Ok(())
    }
    
    fn ray_color(&self, r: &Ray, depth: usize, world: &dyn Hittable) -> Color {
        if depth <= 0 { return Color::new(0.0, 0.0, 0.0); }

        if let Some(rec) = world.hit(r, Interval::new(0.001, INFINITY)) {
            if let Some((attenuation, scattered)) = rec.mat.scatter(r, &rec) {
                return attenuation * self.ray_color(&scattered, depth - 1, world);
            }
            else if let Some(emitted) = rec.mat.emit() {
                return emitted;
            }
            return Color::new(0.0, 0.0, 0.0);
        }   

        // let unit_direction = unit_vector(r.direction());
        // let a = 0.5 * (unit_direction.y() + 1.0);
        // Color::new(1.0, 1.0, 1.0) * (1.0 - a) + Color::new(0.5, 0.7, 1.0) * a
        Color::new(0.1, 0.1, 0.1) 
    }

    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as usize;
        self.image_height = self.image_height.max(1);

        self.pixel_samples_scale = 1.0 / self.samples_per_pixel as f64;

        self.center = Point3::new(0.0, 0.0, 0.0);

        // Determine viewport dimensions
        let focal_length = 1.0;
        let viewport_height = 2.0;
        let viewport_width = viewport_height * (self.image_width as f64 / self.image_height as f64);

        // Calculate the vectors across the horizontal and down the vertical viewport edges
        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        // Calculate the horizontal and vertical delta vectors from pixel to pixel
        self.pixel_delta_u = viewport_u / self.image_width as f64;
        self.pixel_delta_v = viewport_v / self.image_height as f64;

        // Calculate the location of the upper left pixel
        let viewport_upper_left = self.center
                                - Vec3::new(0.0, 0.0, focal_length)
                                - viewport_u / 2.0 - viewport_v / 2.0;
        self.pixel00_loc = viewport_upper_left + (self.pixel_delta_u + self.pixel_delta_v) * 0.5;   
    }

    fn get_ray(&self, i: usize, j: usize) -> Ray {
        // Construct a camera ray from the origin directed at random sampled point around pixel i, j
        let offset = self.sample_square();
        let pixel_sample = self.pixel00_loc
                            + (self.pixel_delta_u * (i as f64 + offset.x()))
                            + (self.pixel_delta_v * (j as f64 + offset.y()));

        let ray_origin = self.center;
        let ray_direction = pixel_sample - ray_origin;
        Ray::new(ray_origin, ray_direction)
    }

    fn sample_square(&self) -> Vec3 {
        // Vec3 to a random point in the [-.5, -.5]-[.5, .5] unit square
        let mut rng = rand::rng();
        Vec3::new(rng.random_range(-0.5..0.5), rng.random_range(-0.5..0.5), 0.0)
    }
}
