use std::{sync::Arc};

use crate::{
    camera::Camera, color::Color, interval::Interval, object::Object3D, ray::Ray, rgb, scene::Scene,
};

pub struct Tracer {
    pub scene: Arc<Scene>,
    pub camera: Camera,
    pub width: usize,
    pub height: usize,
    pub samples_per_pixel: i32,
    pub max_depth: i32,

    pixel_samples_scale: f64,
}

impl Tracer {
    pub fn new(
        scene: Arc<Scene>,
        width: usize,
        height: usize,
        samples_per_pixel: i32,
        max_depth: i32,
    ) -> Self {
        let pixel_samples_scale = 1.0 / samples_per_pixel as f64;
        let camera = scene.camera.render_camera(width, height);
        Tracer {
            scene,
            camera,
            width,
            height,
            samples_per_pixel,
            max_depth,
            pixel_samples_scale,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }
    pub fn samples_per_pixel(&self) -> i32 {
        self.samples_per_pixel
    }
    pub fn max_depth(&self) -> i32 {
        self.max_depth
    }

    pub fn call(self: &Tracer, i: usize, j: usize) -> (u8, u8, u8) {
        let mut pixel_color = rgb!(0.0, 0.0, 0.0);
        for _ in 0..self.samples_per_pixel {
            let r = self.camera.get_ray(i, j);
            pixel_color += self.ray_color(&r, self.max_depth, &self.scene.world);
        }
        (self.pixel_samples_scale * pixel_color).to_pixel()
    }

    fn ray_color(&self, r: &Ray, depth: i32, world: &Box<dyn Object3D>) -> Color {
        // If we've exceeded the ray bounce limit, no more light is gathered.
        if depth <= 0 {
            return rgb!(0.0, 0.0, 0.0);
        }

        if let Some(rec) = world.hit(r, Interval::from(0.001)) {
            let emitted = rec.material.emitted(&rec.uv, &rec.p);
            if let Some((attenuation, scattered)) = rec.material.scatter(r, &rec) {
                let scatter_color = self.ray_color(&scattered, depth - 1, world) * attenuation;
                emitted + scatter_color
            } else {
                emitted
            }
        } else {
            self.scene.background.sample(&r)
        }
    }
}
