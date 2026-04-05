use std::{collections::HashMap, fs, sync::Arc};

use serde::Deserialize;
use serde_with::serde_as;

use crate::{
    CameraOpts, Color, Object3D, Perlin, Vec3, background::{CubeMapBackground, GradientBackground, SolidBackground, SphereMapBackground}, material::{Dielectric, DiffuseLight, Lambert, Metal}, object::{BVH, Box3D, Quad, Sphere, Tri}, perlin::POINT_COUNT, texture::{CheckerTexture, ImageTexture, NoiseTexture, SolidColor}
};

#[serde_as]
#[derive(Deserialize)]
#[serde(tag = "type")]
enum Noise {
    Perlin {
        #[serde_as(as = "[_; POINT_COUNT]")]
        randvec: [Vec3; POINT_COUNT],
        #[serde_as(as = "[_; POINT_COUNT]")]
        perm_x: [usize; POINT_COUNT],
        #[serde_as(as = "[_; POINT_COUNT]")]
        perm_y: [usize; POINT_COUNT],
        #[serde_as(as = "[_; POINT_COUNT]")]
        perm_z: [usize; POINT_COUNT],
    },
}

#[derive(Deserialize)]
struct Image {
    data: String,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum Texture {
    SolidColor { albedo: Color },
    Checker { scale: f64, even: Box<Texture>, odd: Box<Texture> },
    Image { image: String },
    Noise { scale: f64, depth: i32, marble_axis: Option<usize>, noise: String },
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum Material {
    Lambertian { texture: String },
    Metal { texture: String, fuzz: f64 },
    Dielectric { refraction_index: f64 },
    DiffuseLight { texture: String },
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum Object {
    Sphere { center: Vec3, radius: f64, material: String },
    MovingSphere { center1: Vec3, center2: Vec3, radius: f64, material: String },
    Quad { q: Vec3, u: Vec3, v: Vec3, material: String },
    Tri { a: Vec3, b: Vec3, c: Vec3, material: String },
    Box { a: Vec3, b: Vec3, material: String },
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum Background {
    Solid { albedo: Color },
    Gradient { top: Color, bottom: Color },
    SphereMap { texture: String },
    CubeMap { textures: [String; 6] },
}

#[derive(Deserialize)]
struct Scene {
    noises: HashMap<String, Noise>,
    images: HashMap<String, Image>,
    textures: HashMap<String, Texture>,
    materials: HashMap<String, Material>,
    world: HashMap<String, Object>,
    camera: CameraOpts,
    background: Background,
}

struct Loader {
    scene: Scene,
    noises: HashMap<String, Arc<Perlin>>,
    images: HashMap<String, Arc<crate::Image>>,
    textures: HashMap<String, Arc<dyn crate::Texture>>,
    materials: HashMap<String, Arc<dyn crate::Material>>
}

impl Loader {
    fn new(scene: Scene) -> Self {
        Self {
            scene,
            noises: Default::default(),
            images: Default::default(),
            textures: Default::default(),
            materials: Default::default()
        }
    }

    fn load_deps(&mut self) -> Result<(), String> {
        self.make_noises();
        self.make_images()?;
        self.make_textures()?;
        self.make_materials()?;
        Ok(())
    }

    fn make_noises(&mut self) {
        for (name, noise) in self.scene.noises.iter() {
            self.noises.insert(name.to_owned(), match noise {
                Noise::Perlin { randvec, perm_x, perm_y, perm_z } => {
                    Arc::new(Perlin::import(
                        randvec.clone(),
                        perm_x.clone(),
                        perm_y.clone(),
                        perm_z.clone()
                    ))
                }
            });
        }
    }

    fn make_images(&mut self) -> Result<(), String> {
        for (name, image) in self.scene.images.iter() {
            self.images.insert(name.to_owned(), Arc::new(crate::Image::from_data_url(image.data.as_ref()).map_err(|e| {
                format!("failed to load image: {}", e)
            })?));
        }
        Ok(())
    }

    fn make_texture(&self, tex: &Texture) -> Result<Box<dyn crate::Texture>, String> {
        Ok(match tex {
            Texture::SolidColor { albedo } => {
                Box::new(SolidColor::new(*albedo))
            },
            Texture::Checker { scale, even, odd } => {
                Box::new(CheckerTexture::new(*scale, self.make_texture(even)?, self.make_texture(odd)?))
            },
            Texture::Image { image } => {
                Box::new(ImageTexture::new(self.get_image(image)?))
            },
            Texture::Noise { scale, depth, marble_axis, noise } => {
                Box::new(NoiseTexture::new(*scale, *depth, *marble_axis, self.get_noise(noise)?))
            }
        })
    }

    fn make_textures(&mut self) -> Result<(), String> {
        for (name, tex) in self.scene.textures.iter() {
            self.textures.insert(name.to_owned(), Arc::from(self.make_texture(tex)?));
        }
        Ok(())
    }

    fn make_materials(&mut self) -> Result<(), String> {
        for (name, mat) in self.scene.materials.iter() {
            self.materials.insert(name.to_owned(), match mat {
                Material::Lambertian { texture } => {
                    Arc::new(Lambert::new(self.get_texture(texture)?))
                },
                Material::Metal { texture, fuzz } => {
                    Arc::new(Metal::new(self.get_texture(texture)?, *fuzz))
                },
                Material::Dielectric { refraction_index } => {
                    Arc::new(Dielectric::new(*refraction_index))
                }
                Material::DiffuseLight { texture } => {
                    Arc::new(DiffuseLight::new(self.get_texture(texture)?))
                }
            });
        }
        Ok(())
    }

    fn make_scene(&self) -> Result<crate::Scene, String> {
        Ok(crate::Scene {
            world: self.make_world()?,
            camera: self.scene.camera,
            background: self.make_background()?,
        })
    }

    fn make_world(&self) -> Result<Box<BVH>, String> {
        Ok(Box::new(BVH::new(
            self.scene.world
                .iter()
                .map(|(_, value)| self.make_object(value))
                .collect::<Result<Vec<Box<dyn Object3D>>, String>>()?,
        )))
    }

    fn make_object(&self, obj: &Object) -> Result<Box<dyn Object3D>, String> {
        Ok(match obj {
            Object::Sphere { center, radius, material } => {
                Box::new(Sphere::new(*center, *radius, self.get_material(material)?))
            },
            Object::MovingSphere { center1, center2, radius, material } => {
                Box::new(Sphere::new_moving(*center1, *center2, *radius, self.get_material(material)?))
            },
            Object::Quad { q, u, v, material } => {
                Box::new(Quad::new(*q, *u, *v, self.get_material(material)?))
            },
            Object::Box { a, b, material } => {
                Box::new(Box3D::new(*a, *b, self.get_material(material)?))
            },
            Object::Tri { a, b, c, material } => {
                Box::new(Tri::new(*a, *b, *c, self.get_material(material)?))
            }
        })
    }

    fn make_background(&self) -> Result<Box<dyn crate::background::Background>, String> {
        Ok(match &self.scene.background {
            Background::Solid { albedo } => {
                Box::new(SolidBackground::new(*albedo))
            },
            Background::Gradient { top, bottom } => {
                Box::new(GradientBackground::new(*top, *bottom))
            },
            Background::SphereMap { texture } => {
                Box::new(SphereMapBackground::new(self.get_texture(texture)?))
            },
            Background::CubeMap { textures } => {
                Box::new(CubeMapBackground::new(
                    [
                        self.get_texture(&textures[0])?,
                        self.get_texture(&textures[1])?,
                        self.get_texture(&textures[2])?,
                        self.get_texture(&textures[3])?,
                        self.get_texture(&textures[4])?,
                        self.get_texture(&textures[5])?,
                    ]
                ))
            }
        })
    }

    fn get_material(&self, name: &str) -> Result<Arc<dyn crate::Material>, String> {
        if let Some(mat) = self.materials.get(name) {
            Ok(mat.clone())
        } else {
            Err(format!("unknown material {}", name))
        }
    }

    fn get_texture(&self, name: &str) -> Result<Arc<dyn crate::Texture>, String> {
        if let Some(tex) = self.textures.get(name) {
            Ok(tex.clone())
        } else {
            Err(format!("unknown texture {}", name))
        }
    }

    fn get_image(&self, name: &str) -> Result<Arc<crate::Image>, String> {
        if let Some(img) = self.images.get(name) {
            Ok(img.clone())
        } else {
            Err(format!("unknown image {}", name))
        }
    }

    fn get_noise(&self, name: &str) -> Result<Arc<Perlin>, String> {
        if let Some(noise) = self.noises.get(name) {
            Ok(noise.clone())
        } else {
            Err(format!("unknown noise {}", name))
        }
    }
}

pub fn load_scene(path: String) -> Result<crate::Scene, String> {
    let source = fs::read_to_string(&path).map_err(|e| format!("error loading file: {}", e))?;
    let scene: Scene =
        serde_json::from_str(source.as_ref()).map_err(|e| format!("error parsing file: {}", e))?;

    let mut loader = Loader::new(scene);
    loader.load_deps()?;
    loader.make_scene()
}
