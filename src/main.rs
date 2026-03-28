pub mod aabb;
pub mod background;
pub mod camera;
pub mod color;
mod hit;
mod image;
pub mod interval;
pub mod material;
pub mod math;
pub mod object;
pub mod perlin;
pub mod ray;
pub mod scene;
pub mod texture;
pub mod tracer;
mod util;

#[cfg(test)]
mod test_data;

pub use aabb::AABB;
pub use camera::{Camera, CameraOpts};
pub use color::Color;
pub use image::Image;
pub use interval::Interval;
pub use material::Material;
pub use math::Point3;
pub use math::Vec2;
pub use math::Vec3;
pub use object::Object3D;
pub use perlin::Perlin;
pub use ray::Ray;
pub use scene::Scene;
pub use texture::Texture;
pub use tracer::Tracer;

fn main() {
    println!("Hello, world!");
}
