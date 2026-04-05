use std::sync::Arc;

use crate::{util::sphere_uv, vec2, Color, Ray, Texture, Vec2};

pub trait Background: Send + Sync {
    fn sample(&self, r: &Ray) -> Color;
}

pub struct SolidBackground(Color);

impl SolidBackground {
    pub fn new(albedo: Color) -> Self {
        Self(albedo)
    }
}

impl Background for SolidBackground {
    fn sample(&self, _r: &Ray) -> Color {
        self.0
    }
}

pub struct GradientBackground {
    top: Color,
    bottom: Color,
}

impl GradientBackground {
    pub fn new(top: Color, bottom: Color) -> Self {
        Self { top, bottom }
    }
}

impl Background for GradientBackground {
    fn sample(&self, r: &Ray) -> Color {
        let unit_direction = r.direction.unit();
        let a = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - a) * self.bottom + a * self.top
    }
}

pub struct SphereMapBackground(Arc<dyn Texture>);

impl SphereMapBackground {
    pub fn new(texture: Arc<dyn Texture>) -> Self {
        Self(texture)
    }
}

impl Background for SphereMapBackground {
    fn sample(&self, r: &Ray) -> Color {
        let unit_direction = r.direction.unit();
        let uv = sphere_uv(&unit_direction);
        self.0.sample(&uv, &unit_direction)
    }
}

pub struct CubeMapBackground([Arc<dyn Texture>; 6]);

impl CubeMapBackground {
    pub fn new(textures: [Arc<dyn Texture>; 6]) -> Self {
        Self(textures)
    }

    pub fn from_sides(
        right: Arc<dyn Texture>,
        left: Arc<dyn Texture>,
        top: Arc<dyn Texture>,
        bottom: Arc<dyn Texture>,
        front: Arc<dyn Texture>,
        back: Arc<dyn Texture>,
    ) -> Self {
        Self([right, left, top, bottom, front, back])
    }
}

impl Background for CubeMapBackground {
    fn sample(&self, r: &Ray) -> Color {
        let v = &r.direction;
        let v_abs = v.abs();

        let face_index: usize;
        let ma: f64;
        let mut uv: Vec2;

        if v_abs.z() >= v_abs.x() && v_abs.z() >= v_abs.y() {
            // front/back
            face_index = if v.z() < 0.0 { 5 } else { 4 };
            ma = 0.5 / v_abs.z();
            uv = vec2!(if v.z() < 0.0 { -v.x() } else { v.x() }, v.y());
        } else if v_abs.y() >= v_abs.x() {
            // top/bottom
            face_index = if v.y() < 0.0 { 3 } else { 2 };
            ma = 0.5 / v_abs.y();
            uv = vec2!(v.x(), if v.y() < 0.0 { v.z() } else { -v.z() });
        } else {
            // left/right
            face_index = if v.x() < 0.0 { 1 } else { 0 };
            ma = 0.5 / v_abs.x();
            uv = vec2!(if v.x() < 0.0 { v.z() } else { -v.z() }, v.y());
        }

        uv = uv * ma + 0.5;
        self.0[face_index].sample(&uv, &v.unit())
    }
}
