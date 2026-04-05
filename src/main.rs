use std::sync::Arc;

use clap::Parser;

pub mod aabb;
pub mod background;
pub mod camera;
pub mod color;
mod hit;
mod image;
pub mod interval;
pub mod loader;
pub mod material;
pub mod math;
pub mod object;
pub mod perlin;
pub mod ray;
pub mod scene;
pub mod texture;
pub mod tracer;
pub mod thread_pool;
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

use crate::loader::load_scene;
use crate::thread_pool::render_threaded;
use crate::thread_pool::render_unthreaded;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None, disable_help_flag = true)]
struct Args {
    #[arg(short, long, default_value_t = 256)]
    width: usize,

    #[arg(short, long, default_value_t = 256)]
    height: usize,

    #[arg(short, long, default_value_t = 10)]
    samples: i32,

    #[arg(short, long, default_value_t = 10)]
    depth: i32,

    #[arg(short, long, default_value_t = 0)]
    threads: usize,

    #[arg(long, action = clap::ArgAction::Help)]
    help: (),

    scene: String
}

fn main() {
    let args = Args::parse();

    let scene = load_scene(args.scene).unwrap_or_else(|e| panic!("{}", e));

    let tracer = Tracer::new(Arc::new(scene), args.width, args.height, args.samples, args.depth);

    if args.threads == 0 {
        render_unthreaded(&tracer); 
    } else {
        render_threaded(args.threads, &tracer);
    }
}
