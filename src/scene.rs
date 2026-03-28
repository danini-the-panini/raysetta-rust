use crate::{background::Background, camera::CameraOpts, object::Object3D};

pub struct Scene {
    pub world: Box<dyn Object3D>,
    pub camera: CameraOpts,
    pub background: Box<dyn Background>,
}
