use std::sync::Arc;

use rand::random;

use crate::{
    color::Color,
    hit::Hit,
    ray::Ray,
    rgb,
    texture::{SolidColor, Texture},
    Point3, Vec2, Vec3,
};

pub trait Material: Send + Sync {
    fn scatter(&self, _r_in: &Ray, _rec: &Hit) -> Option<(Color, Ray)> {
        None
    }
    fn emitted(&self, _uv: &Vec2, _p: &Point3) -> Color {
        rgb!(0.0, 0.0, 0.0)
    }
}

pub struct Lambert {
    texture: Arc<dyn Texture>,
}

impl Lambert {
    pub fn new(texture: Arc<dyn Texture>) -> Self {
        Lambert { texture }
    }

    pub fn solid(albedo: Color) -> Self {
        Self::new(Arc::new(SolidColor::new(albedo)))
    }
}

impl Material for Lambert {
    fn scatter(
        &self,
        r_in: &crate::ray::Ray,
        rec: &crate::hit::Hit,
    ) -> Option<(Color, crate::ray::Ray)> {
        let mut scatter_direction = rec.normal + Vec3::random_unit();

        // Catch degenerate scatter direction
        if scatter_direction.near_zero() {
            scatter_direction = rec.normal;
        }

        Some((
            self.texture.sample(&rec.uv, &rec.p),
            Ray::new(rec.p, scatter_direction, r_in.time),
        ))
    }
}

pub struct Metal {
    texture: Arc<dyn Texture>,
    fuzz: f64,
}

impl Metal {
    pub fn new(texture: Arc<dyn Texture>, fuzz: f64) -> Self {
        Metal { texture, fuzz }
    }

    pub fn solid(albedo: Color, fuzz: f64) -> Self {
        Self::new(Arc::new(SolidColor::new(albedo)), fuzz)
    }
}

impl Material for Metal {
    fn scatter(
        &self,
        r_in: &crate::ray::Ray,
        rec: &crate::hit::Hit,
    ) -> Option<(crate::color::Color, crate::ray::Ray)> {
        let reflected = r_in.direction.reflect(&rec.normal);
        let reflected = reflected.unit() + (self.fuzz * Vec3::random_unit());
        let scattered = Ray::new(rec.p, reflected, r_in.time);
        if scattered.direction.dot(&rec.normal) <= 0.0 {
            return None;
        }
        Some((self.texture.sample(&rec.uv, &rec.p), scattered))
    }
}

pub struct Dielectric {
    // Refractive index in vacuum or air, or the ratio of the material's refractive index over
    // the refractive index of the enclosing media
    refraction_index: f64,
}

impl Dielectric {
    pub fn new(refraction_index: f64) -> Self {
        Dielectric { refraction_index }
    }

    fn reflectance(cosine: f64, refraction_index: f64) -> f64 {
        // Use Schlick's approximation for reflectance.
        let r0 = (1.0 - refraction_index) / (1.0 + refraction_index);
        let r0 = r0 * r0;
        r0 + (1.0 - r0) * ((1.0 - cosine).powf(5.0))
    }
}

impl Material for Dielectric {
    fn scatter(
        &self,
        r_in: &crate::ray::Ray,
        rec: &crate::hit::Hit,
    ) -> Option<(crate::color::Color, crate::ray::Ray)> {
        let attenuation = rgb!(1.0, 1.0, 1.0);
        let ri = if rec.front_face {
            1.0 / self.refraction_index
        } else {
            self.refraction_index
        };

        let unit_direction = r_in.direction.unit();

        let cos_theta = (-unit_direction).dot(&rec.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        let cannot_refract = ri * sin_theta > 1.0;

        let direction = if cannot_refract || Dielectric::reflectance(cos_theta, ri) > random() {
            unit_direction.reflect(&rec.normal)
        } else {
            unit_direction.refract(&rec.normal, ri)
        };

        Some((attenuation, Ray::new(rec.p, direction, r_in.time)))
    }
}

pub struct DiffuseLight(Arc<dyn Texture>);

impl DiffuseLight {
    pub fn new(texture: Arc<dyn Texture>) -> Self {
        Self(texture)
    }
}

impl Material for DiffuseLight {
    fn emitted(&self, uv: &Vec2, p: &Point3) -> Color {
        self.0.sample(uv, p)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use crate::{hit::Hit, point, rgb, vec2, vec3, Point3, Ray, Vec2, Vec3};

    #[test]
    fn test_lambert_scatter() {
        let mat = Arc::new(Lambert::solid(rgb!(0.1, 0.2, 0.3)));
        let r = Ray::new(point!(0.0), vec3!(0.0, 1.0, 0.0), 0.75);

        let hit = Hit::new(
            10.0,
            point!(0.0, 10.0, 0.0),
            &r,
            vec3!(0.0, -1.0, 0.0),
            mat.clone(),
            vec2!(0.5, 0.0),
        );

        let scat = mat.scatter(&r, &hit);

        assert!(scat.is_some());
        let (att, ray) = scat.unwrap();

        assert_eq!(att, rgb!(0.1, 0.2, 0.3));
        assert_eq!(ray.origin, point!(0.0, 10.0, 0.0));
        assert_ne!(ray.direction, r.direction);
        assert!(!ray.direction.near_zero());
        assert_eq!(ray.time, 0.75);
    }

    #[test]
    fn test_metal_scatter() {
        let mat = Arc::new(Metal::solid(rgb!(0.1, 0.2, 0.3), 0.0));
        let r = Ray::new(point!(0.0), vec3!(0.0, 1.0, 0.0), 0.75);

        let hit = Hit::new(
            10.0,
            point!(1.0),
            &r,
            vec3!(-2.0_f64.sqrt(), -2.0_f64.sqrt(), 0.0),
            mat.clone(),
            vec2!(0.5, 0.0),
        );

        let scat = mat.scatter(&r, &hit);

        assert!(scat.is_some());
        let (att, ray) = scat.unwrap();

        assert_eq!(att, rgb!(0.1, 0.2, 0.3));
        assert_eq!(ray.origin, point!(1.0));
        assert_eq!(ray.direction, vec3!(-0.8, -0.6, 0.0));
        assert_eq!(ray.time, 0.75);
    }

    #[test]
    fn test_dielectric_scatter() {
        let mat = Arc::new(Dielectric::new(1.5));
        let r = Ray::new(point!(0.0), vec3!(0.0, 1.0, 0.0), 0.75);

        let hit = Hit::new(
            10.0,
            point!(1.0),
            &r,
            vec3!(-2.0_f64.sqrt(), -2.0_f64.sqrt(), 0.0),
            mat.clone(),
            vec2!(0.5, 0.0),
        );

        let scat = mat.scatter(&r, &hit);

        assert!(scat.is_some());
        let (att, ray) = scat.unwrap();

        assert_eq!(att, rgb!(1.0));
        assert_eq!(ray.origin, point!(1.0));
        assert!(!ray.direction.near_zero());
        assert_eq!(ray.time, 0.75);
    }
}
