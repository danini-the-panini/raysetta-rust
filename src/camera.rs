use rand::random;
use serde::Deserialize;

use crate::{
    math::{Point3, Vec2, Vec3},
    ray::Ray,
};

#[derive(Debug, Copy, Clone, Default, Deserialize)]
pub struct CameraOpts {
    pub vfov: f64,        // Vertical view angle (field of view)
    pub lookat: Point3,   // Point camera is looking at
    pub lookfrom: Point3, // Point camera is looking from
    pub vup: Vec3,        // Camera-relative "up" direction

    pub defocus_angle: f64, // Variation angle of rays through each pixel
    pub focus_dist: f64,    // Distance from camera lookfrom point to plane of perfect focus
}

impl CameraOpts {
    pub fn new(
        vfov: f64,
        lookfrom: Point3,
        lookat: Point3,
        vup: Vec3,
        defocus_angle: f64,
        focus_dist: f64,
    ) -> Self {
        CameraOpts {
            vfov,
            lookfrom,
            lookat,
            vup,
            defocus_angle,
            focus_dist,
        }
    }

    pub fn render_camera(&self, image_width: usize, image_height: usize) -> Camera {
        Camera::new(self, image_width, image_height)
    }
}

#[derive(Debug, Copy, Clone, Default)]
pub struct Camera {
    opts: CameraOpts,
    center: Point3,       // Camera center
    pixel00_loc: Point3,  // Location of pixel 0, 0
    pixel_delta_u: Vec3,  // Offset to pixel to the right
    pixel_delta_v: Vec3,  // Offset to pixel below
    defocus_disk_u: Vec3, // Defocus disk horizontal radius
    defocus_disk_v: Vec3, // Defocus disk vertical radius
}

impl Camera {
    pub fn new(opts: &CameraOpts, image_width: usize, image_height: usize) -> Self {
        let center = opts.lookfrom;

        // Determine viewport dimensions.
        let theta = opts.vfov.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * opts.focus_dist;
        let viewport_width = viewport_height * (image_width as f64 / image_height as f64);

        // Calculate the u,v,w unit basis vectors for the camera coordinate frame.
        let w = (opts.lookfrom - opts.lookat).unit();
        let u = opts.vup.cross(&w).unit();
        let v = w.cross(&u);

        // Calculate the vectors across the horizontal and down the vertical viewport edges.
        let viewport_u = viewport_width * u; // Vector across viewport horizontal edge
        let viewport_v = viewport_height * -v; // Vector down viewport vertical edge

        // Calculate the horizontal and vertical delta vectors from pixel to pixel.
        let pixel_delta_u = viewport_u / image_width as f64;
        let pixel_delta_v = viewport_v / image_height as f64;

        // Calculate the location of the upper left pixel.
        let viewport_upper_left =
            center - (opts.focus_dist * w) - viewport_u / 2.0 - viewport_v / 2.0;
        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

        // Calculate the camera defocus disk basis vectors.
        let defocus_radius = opts.focus_dist * (opts.defocus_angle / 2.0).to_radians().tan();
        let defocus_disk_u = u * defocus_radius;
        let defocus_disk_v = v * defocus_radius;

        Camera {
            opts: *opts,
            center,
            pixel00_loc,
            pixel_delta_u,
            pixel_delta_v,
            defocus_disk_u,
            defocus_disk_v,
        }
    }

    pub fn viewport(&mut self, image_width: i32, image_height: i32) {
        self.center = self.opts.lookfrom;

        // Determine viewport dimensions.
        let theta = self.opts.vfov.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * self.opts.focus_dist;
        let viewport_width = viewport_height * (image_width as f64 / image_height as f64);

        // Calculate the u,v,w unit basis vectors for the camera coordinate frame.
        let w = (self.opts.lookfrom - self.opts.lookat).unit();
        let u = self.opts.vup.cross(&w).unit();
        let v = w.cross(&u);

        // Calculate the vectors across the horizontal and down the vertical viewport edges.
        let viewport_u = viewport_width * u; // Vector across viewport horizontal edge
        let viewport_v = viewport_height * -v; // Vector down viewport vertical edge

        // Calculate the horizontal and vertical delta vectors from pixel to pixel.
        self.pixel_delta_u = viewport_u / image_width as f64;
        self.pixel_delta_v = viewport_v / image_height as f64;

        // Calculate the location of the upper left pixel.
        let viewport_upper_left =
            self.center - (self.opts.focus_dist * w) - viewport_u / 2.0 - viewport_v / 2.0;
        self.pixel00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);

        // Calculate the camera defocus disk basis vectors.
        let defocus_radius =
            self.opts.focus_dist * (self.opts.defocus_angle / 2.0).to_radians().tan();
        self.defocus_disk_u = u * defocus_radius;
        self.defocus_disk_v = v * defocus_radius;
    }

    pub fn get_ray(&self, i: usize, j: usize) -> Ray {
        // Construct a camera ray originating from the defocus disk and directed at a randomly
        // sampled point around the pixel location i, j.

        let offset = Vec2::sample_square();
        let pixel_sample = self.pixel00_loc
            + ((i as f64 + offset.x()) * self.pixel_delta_u)
            + ((j as f64 + offset.y()) * self.pixel_delta_v);

        let ray_origin = if self.opts.defocus_angle <= 0.0 {
            self.center
        } else {
            self.defocus_disk_sample()
        };
        let ray_direction = pixel_sample - ray_origin;
        let ray_time = random();

        Ray::new(ray_origin, ray_direction, ray_time)
    }

    fn defocus_disk_sample(&self) -> Point3 {
        // Returns a random point in the camera defocus disk.
        let p = Vec3::random_in_unit_disk();
        self.center + (p.x() * self.defocus_disk_u) + (p.y() * self.defocus_disk_v)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_ray() {
        let cam = Camera::new(&CameraOpts::default(), 100, 100);
        let ray = cam.get_ray(50, 50);
        assert_eq!(ray.origin, cam.opts.lookfrom);
    }
}
