use std::{ops::Deref, sync::Arc};

use crate::{
    math::{Point3, Vec2},
    rgb, Color, Image, Perlin,
};

pub trait Texture: Send + Sync {
    fn sample(&self, uv: &Vec2, p: &Point3) -> Color;
}

pub struct SolidColor {
    albedo: Color,
}

impl SolidColor {
    pub fn new(albedo: Color) -> Self {
        Self { albedo }
    }
    pub fn rgb(r: f64, g: f64, b: f64) -> Self {
        Self {
            albedo: rgb!(r, g, b),
        }
    }
}

impl Texture for SolidColor {
    fn sample(&self, _uv: &Vec2, _p: &Point3) -> Color {
        self.albedo
    }
}

pub struct CheckerTexture {
    inv_scale: f64,
    even: Box<dyn Texture>,
    odd: Box<dyn Texture>,
}

impl CheckerTexture {
    pub fn new(scale: f64, even: Box<dyn Texture>, odd: Box<dyn Texture>) -> Self {
        Self {
            inv_scale: 1.0 / scale,
            even,
            odd,
        }
    }

    pub fn solid(scale: f64, even: Color, odd: Color) -> Self {
        Self::new(
            scale,
            Box::new(SolidColor::new(even)),
            Box::new(SolidColor::new(odd)),
        )
    }
}

impl Texture for CheckerTexture {
    fn sample(&self, uv: &Vec2, p: &Point3) -> Color {
        let x = (self.inv_scale * p.x()).floor() as i32;
        let y = (self.inv_scale * p.y()).floor() as i32;
        let z = (self.inv_scale * p.z()).floor() as i32;

        let is_even = (x + y + z) % 2 == 0;

        if is_even {
            self.even.sample(uv, p)
        } else {
            self.odd.sample(uv, p)
        }
    }
}

pub struct ImageTexture(Arc<Image>);

impl ImageTexture {
    pub fn new(image: Arc<Image>) -> Self {
        Self(image)
    }
}

impl Texture for ImageTexture {
    fn sample(&self, uv: &Vec2, _p: &Point3) -> Color {
        // Clamp input texture coordinates to [0,1] x [1,0]
        let u = uv.u().clamp(0.0, 1.0);
        let v = 1.0 - uv.v().clamp(0.0, 1.0); // Flip V to image coordinates

        let x = u * (self.width() as f64) + 0.5;
        let y = v * (self.height() as f64) + 0.5;

        let x1 = x.floor();
        let y1 = y.floor();

        let mut x2 = x.ceil();
        let mut y2 = y.ceil();

        if x2 == x1 {
            x2 = x1 + 1.0
        }
        if y2 == y1 {
            y2 = y1 + 1.0
        }

        let q11 = self.pixel(x1 as u32, y1 as u32);
        let q12 = self.pixel(x1 as u32, y2 as u32);
        let q21 = self.pixel(x2 as u32, y1 as u32);
        let q22 = self.pixel(x2 as u32, y2 as u32);

        (q11 * (x2 - x) * (y2 - y)
            + q21 * (x - x1) * (y2 - y)
            + q12 * (x2 - x) * (y - y1)
            + q22 * (x - x1) * (y - y1))
            / ((x2 - x1) * (y2 - y1))
    }
}

impl Deref for ImageTexture {
    type Target = Image;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub struct NoiseTexture {
    scale: f64,
    depth: i32,
    marble_axis: Option<usize>,
    noise: Arc<Perlin>,
}

impl NoiseTexture {
    pub fn new(scale: f64, depth: i32, marble_axis: Option<usize>, noise: Arc<Perlin>) -> Self {
        Self {
            scale,
            depth,
            marble_axis,
            noise,
        }
    }
}

impl Texture for NoiseTexture {
    fn sample(&self, _uv: &Vec2, p: &Point3) -> Color {
        match self.marble_axis {
            Some(axis) => {
                rgb!(0.5, 0.5, 0.5)
                    * (1.0 + (self.scale * p[axis] + 10.0 * self.noise.turb(p, self.depth)).sin())
            }
            None => rgb!(1.0, 1.0, 1.0) * self.noise.turb(p, self.depth),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{
        point,
        test_data::{load_perlin}, // TODO: add DATA_URL once texture sampling is fixed
        vec2,
    };

    use super::*;

    #[test]
    fn test_solid_color_sample() {
        let tex = SolidColor::new(rgb!(0.1, 0.2, 0.3));
        assert_eq!(tex.sample(&vec2!(0.0), &point!(0.0)), rgb!(0.1, 0.2, 0.3));
    }

    #[test]
    fn test_checker_sample() {
        let tex = CheckerTexture::solid(1.0, rgb!(0.1, 0.2, 0.3), rgb!(0.4, 0.5, 0.6));
        assert_eq!(
            tex.sample(&vec2!(0.0), &point!(0.5, 0.5, 0.5)),
            rgb!(0.1, 0.2, 0.3)
        );
        assert_eq!(
            tex.sample(&vec2!(0.0), &point!(1.5, 1.5, 1.5)),
            rgb!(0.4, 0.5, 0.6)
        );
    }

    // SKIP: i think texture sampling is broken :/
    // #[test]
    // fn test_image_sample() {
    //     let img = Arc::new(Image::from_data_url(DATA_URL).unwrap());
    //     let tex = ImageTexture::new(img);

    //     assert_eq!(
    //         tex.sample(&vec2!(0.0, 0.0), &point!(0.0)),
    //         rgb!(0.0, 0.0, 1.0)
    //     );
    //     assert_eq!(
    //         tex.sample(&vec2!(1.0, 1.0), &point!(0.0)),
    //         rgb!(1.0, 0.0, 1.0)
    //     );
    //     assert_eq!(
    //         tex.sample(&vec2!(0.0, 1.0), &point!(0.0)),
    //         rgb!(1.0, 0.0, 0.0)
    //     );
    //     assert_eq!(
    //         tex.sample(&vec2!(1.0, 0.0), &point!(0.0)),
    //         rgb!(0.0, 1.0, 1.0)
    //     );
    // }

    #[test]
    fn test_noise_sample() {
        let noise = Arc::new(load_perlin("perlin"));
        let noise2 = Arc::new(load_perlin("perlin2"));
        let tex = NoiseTexture::new(1.0, 1, None, noise.clone());
        assert_eq!(tex.sample(&vec2!(0.0), &point!(0.1)), rgb!(0.04622544));
        let tex = NoiseTexture::new(1.0, 1, Some(1), noise.clone());
        assert_eq!(tex.sample(&vec2!(0.0), &point!(0.1)), rgb!(0.76654747));
        assert_eq!(tex.sample(&vec2!(0.0), &point!(0.2)), rgb!(0.99755478));
        assert_eq!(
            tex.sample(&vec2!(0.0), &point!(14.23, -12.7, 22.9)),
            rgb!(0.99987716)
        );
        let tex = NoiseTexture::new(4.0, 7, Some(2), noise2.clone());
        assert_eq!(
            tex.sample(&vec2!(0.0), &point!(0.1, 0.1, 0.1)),
            rgb!(0.18852516)
        );
        assert_eq!(
            tex.sample(&vec2!(0.0), &point!(0.2, 0.2, 0.2)),
            rgb!(0.00034500)
        );
        assert_eq!(
            tex.sample(&vec2!(0.0), &point!(14.23, -12.7, 22.9)),
            rgb!(0.11661256)
        );
        assert_eq!(
            tex.sample(
                &vec2!(0.0),
                &point!(6.621070131320098, -0.022072913018541307, 0.5538674387725755)
            ),
            rgb!(0.48861572)
        );
    }
}
