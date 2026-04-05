use std::sync::Arc;

use crate::{
    material::Material,
    math::{Point3, Vec2, Vec3},
    ray::Ray,
};

pub struct Hit {
    pub t: f64,
    pub p: Point3,
    pub normal: Vec3,
    pub front_face: bool,
    pub material: Arc<dyn Material>,
    pub uv: Vec2,
}

impl Hit {
    pub fn new(
        t: f64,
        p: Point3,
        r: &Ray,
        outward_normal: Vec3,
        material: Arc<dyn Material>,
        uv: Vec2,
    ) -> Self {
        let front_face = r.direction.dot(&outward_normal) < 0.0;
        Hit {
            t,
            p,
            front_face,
            normal: if front_face {
                outward_normal
            } else {
                -outward_normal
            },
            material,
            uv,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{point, vec2, vec3};

    use super::*;

    #[derive(Debug, PartialEq)]
    struct Mat;
    impl Material for Mat {
        fn scatter(&self, _r_in: &Ray, _rec: &Hit) -> Option<(crate::Color, Ray)> {
            None
        }
    }

    #[test]
    fn test_new() {
        let p = point!(1.0);
        let r = Ray::new(point!(0.0), vec3!(0.5), 0.0);

        let norm = vec3!(-0.4, -0.5, -0.6);
        let hit = Hit::new(2.0, p, &r, norm, Arc::new(Mat), vec2!(0.0));
        assert!(hit.front_face);
        assert_eq!(hit.normal, norm);

        let norm = vec3!(0.6, 0.5, 0.4);
        let hit = Hit::new(2.0, p, &r, norm, Arc::new(Mat), vec2!(0.0));
        assert!(!hit.front_face);
        assert_eq!(hit.normal, -norm);
    }
}
