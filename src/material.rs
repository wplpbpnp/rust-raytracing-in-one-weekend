use crate::ray::Ray;
use crate::hittable::HitRecord;
use crate::color::Color;
use crate::vec3::{Vec3, unit_vector, dot};

pub trait Material {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord) -> Option<(Color, Ray)> {
        None
    }

    fn emit(&self) -> Option<Color> {
        None
    }
}

pub struct Lambertian {
    albedo: Color,
}

impl Lambertian {
    pub fn new(albedo: Color) -> Self {
        Self { albedo, }
    }   
}

impl Material for Lambertian {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord) -> Option<(Color, Ray)> {
        let mut scatter_direction = rec.normal + Vec3::random_unit_vector();

        if scatter_direction.near_zero() {
            scatter_direction = rec.normal;
        }

        Some((self.albedo, Ray::new(rec.p, scatter_direction)))
    }
}

pub struct Metal {
    albedo: Color,
    fuzz: f64,
}

impl Metal {
    pub fn new(albedo: Color, fuzz: f64) -> Self {
        Self { albedo, fuzz: fuzz.min(1.0), }
    }   
}

impl Material for Metal {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord) -> Option<(Color, Ray)> {
        let mut reflected = r_in.direction().reflect(&rec.normal);
        reflected = unit_vector(reflected) + Vec3::random_unit_vector() * self.fuzz;
        let scattered = Ray::new(rec.p, reflected);
        if dot(scattered.direction(), rec.normal) > 0.0 {
            return Some((self.albedo, scattered));
        }

        None
    }
}

pub struct DiffuseLight {
    albedo: Color,
    light_strength: f64,
}

impl DiffuseLight {
    pub fn new(albedo: Color, light_strength: f64) -> Self {
        Self { albedo, light_strength, }
    }
}

impl Material for DiffuseLight {
    fn emit(&self) -> Option<Color> {
        Some(self.albedo * self.light_strength)
    }
}
