use std::rc::Rc;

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

#[derive(Parser, Debug)]
#[command(version, about, long_about = None, disable_help_flag = true)]
struct Args {
    #[arg(short, long, default_value_t = 256)]
    width: i32,

    #[arg(short, long, default_value_t = 256)]
    height: i32,

    #[arg(short, long, default_value_t = 10)]
    samples: i32,

    #[arg(short, long, default_value_t = 10)]
    depth: i32,

    #[arg(short, long)]
    output: Option<String>,

    #[arg(long, action = clap::ArgAction::Help)]
    help: (),

    scene: String
}

fn main() {
    let args = Args::parse();

    let scene = load_scene(args.scene).unwrap_or_else(|e| panic!("{}", e));

    let tracer = Tracer::new(Rc::new(scene), args.width, args.height, args.samples, args.depth);

    println!(
        "P3\n{} {}\n255",
        args.width, args.height
    );

    for j in 0..args.height {
        for i in 0..args.width {
            eprint!(
                "\rProgress: {}% ",
                (((j as f64) / (args.height as f64)) * 100.0) as u8
            );
            let color = tracer.call(i, j);
            println!("{} {} {}", color.0, color.1, color.2);
        }
    }

    eprintln!("\rDone.                   ");
}
