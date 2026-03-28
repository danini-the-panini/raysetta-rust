use std::{fmt::Display, io::Cursor, u8::MAX};

use base64::prelude::*;
use image::{ImageReader, DynamicImage, GenericImageView, ImageError, ImageFormat};
use regex::Regex;

use crate::{rgb, util::gamma_to_linear, Color};

#[derive(Debug)]
pub struct Error {
    message: String,
}

impl std::error::Error for Error {}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Failed to load image: {}", self.message)
    }
}

impl From<ImageError> for Error {
    fn from(value: ImageError) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}

impl From<base64::DecodeError> for Error {
    fn from(value: base64::DecodeError) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}

pub struct Image {
    image: DynamicImage,
}

impl Image {
    pub fn new(path: &str) -> Result<Self, Error> {
        Ok(Self {
            image: ImageReader::open(path)?.decode()?,
        })
    }

    pub fn from_data_url(data_url: &str) -> Result<Self, Error> {
        let re = Regex::new(r"\Adata:(image/(?:[a-z\-\.]+));base64,((?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?)\z").unwrap();
        if let Some(capture) = re.captures(&data_url) {
            let (_, [mime_type, data]) = capture.extract();

            let format = ImageFormat::from_mime_type(mime_type).ok_or(Error {
                message: format!("invalid mime type {}", mime_type),
            })?;

            let data = BASE64_STANDARD.decode(data)?;
            let image = ImageReader::with_format(Cursor::new(data), format).decode()?;

            Ok(Image { image })
        } else {
            Err(Error {
                message: "not correct data url".to_string(),
            })
        }
    }

    pub fn width(&self) -> u32 {
        self.image.width()
    }

    pub fn height(&self) -> u32 {
        self.image.height()
    }

    pub fn pixel(&self, i: u32, j: u32) -> Color {
        let pixel = self
            .image
            .get_pixel(i.clamp(0, self.width() - 1), j.clamp(0, self.height() - 1));
        let c = pixel.0.map(|e| e as f64 / MAX as f64);

        let r = gamma_to_linear(c[0], 2.2);
        let g = gamma_to_linear(c[1], 2.2);
        let b = gamma_to_linear(c[2], 2.2);

        rgb!(r, g, b)
    }
}

#[cfg(test)]
mod test {
    use crate::{rgb, test_data::DATA_URL};

    use super::*;

    #[test]
    fn test_from_data_url() {
        let img = Image::from_data_url(DATA_URL);
        assert!(img.is_ok());
        let img = img.unwrap();
        assert_eq!(img.width(), 3);
        assert_eq!(img.height(), 2);

        let img = Image::from_data_url("invalid");
        assert!(img.is_err());
    }

    #[test]
    fn test_pixel() {
        let img = Image::from_data_url(DATA_URL).unwrap();

        assert_eq!(img.pixel(0, 0), rgb!(1.0, 0.0, 0.0));
        assert_eq!(img.pixel(1, 0), rgb!(0.0, 1.0, 0.0));
        assert_eq!(img.pixel(2, 0), rgb!(1.0, 0.0, 1.0));
        assert_eq!(img.pixel(0, 1), rgb!(0.0, 0.0, 1.0));
        assert_eq!(img.pixel(1, 1), rgb!(1.0, 1.0, 0.0));
        assert_eq!(img.pixel(2, 1), rgb!(0.0, 1.0, 1.0));
    }
}
