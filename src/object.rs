use std::{cmp::Ordering, sync::Arc};

use crate::{
    aabb::AABB, hit::Hit, int, interval::Interval, math::Point3, point, ray::Ray, util::sphere_uv,
    vec2, vec3, Material, Vec2, Vec3,
};

pub trait Object3D : Send + Sync {
    fn hit(&self, r: &Ray, ray_t: Interval) -> Option<Hit>;
    fn bounding_box(&self) -> &AABB;
}

pub struct Sphere {
    center: Point3,
    center_vec: Vec3,
    radius: f64,
    is_moving: bool,
    material: Arc<dyn Material>,
    bbox: AABB,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64, material: Arc<dyn Material>) -> Self {
        let rvec = vec3!(radius, radius, radius);
        let bbox = AABB::from_points(&(center - rvec), &(center + rvec));
        Sphere {
            center,
            center_vec: vec3!(0.0, 0.0, 0.0),
            radius,
            is_moving: false,
            material,
            bbox,
        }
    }

    pub fn new_moving(
        center1: Point3,
        center2: Point3,
        radius: f64,
        material: Arc<dyn Material>,
    ) -> Self {
        let rvec = vec3!(radius, radius, radius);
        let box1 = AABB::from_points(&(center1 - rvec), &(center1 + rvec));
        let box2 = AABB::from_points(&(center2 - rvec), &(center2 + rvec));
        let bbox: AABB = box1 + box2;
        Sphere {
            center: center1,
            center_vec: center2 - center1,
            radius,
            is_moving: true,
            material,
            bbox,
        }
    }

    fn sphere_center(&self, time: f64) -> Point3 {
        self.center + time * self.center_vec
    }
}

impl Object3D for Sphere {
    fn hit(&self, r: &crate::ray::Ray, ray_t: Interval) -> Option<Hit> {
        let center = if self.is_moving {
            self.sphere_center(r.time)
        } else {
            self.center
        };

        let oc = center - r.origin;
        let a = r.direction.length_squared();
        let h = r.direction.dot(&oc);
        let c = oc.length_squared() - self.radius * self.radius;

        let discriminant = h * h - a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();

        // Find the nearest root that lies in the acceptable range.
        let mut root = (h - sqrtd) / a;
        if !ray_t.surrounds(root) {
            root = (h + sqrtd) / a;
            if !ray_t.surrounds(root) {
                return None;
            }
        }

        let p = r.at(root);
        let normal = (p - center) / self.radius;

        return Some(Hit::new(
            root,
            p,
            r,
            normal,
            self.material.clone(),
            sphere_uv(&normal),
        ));
    }

    fn bounding_box(&self) -> &AABB {
        &self.bbox
    }
}

pub struct Group {
    objects: Vec<Box<dyn Object3D>>,
    bbox: AABB,
}

impl Group {
    pub fn new(objects: Vec<Box<dyn Object3D>>) -> Self {
        let bbox = objects
            .iter()
            .map(|obj| *obj.bounding_box())
            .reduce(|a, b| a + b)
            .unwrap();
        Self { objects, bbox }
    }
}

impl Object3D for Group {
    fn hit(&self, r: &Ray, ray_t: Interval) -> Option<Hit> {
        let mut hit: Option<Hit> = None;
        let mut closest_so_far = ray_t.max;

        self.objects.iter().for_each(|object| {
            if let Some(tmp) = object.hit(r, Interval::new(ray_t.min, closest_so_far)) {
                closest_so_far = tmp.t;
                hit = Some(tmp);
            }
        });

        hit
    }

    fn bounding_box(&self) -> &AABB {
        &self.bbox
    }
}

enum BVHNode {
    Branch { left: Box<BVH>, right: Box<BVH> },
    Leaf(Box<dyn Object3D>),
}

pub struct BVH {
    tree: BVHNode,
    bbox: AABB,
}

fn box_compare(a: &Box<dyn Object3D>, b: &Box<dyn Object3D>, axis: i32) -> Ordering {
    let a_axis = a.bounding_box()[axis];
    let b_axis = b.bounding_box()[axis];
    a_axis.min.total_cmp(&b_axis.min)
}

fn box_x_compare(a: &Box<dyn Object3D>, b: &Box<dyn Object3D>) -> Ordering {
    box_compare(a, b, 0)
}
fn box_y_compare(a: &Box<dyn Object3D>, b: &Box<dyn Object3D>) -> Ordering {
    box_compare(a, b, 1)
}
fn box_z_compare(a: &Box<dyn Object3D>, b: &Box<dyn Object3D>) -> Ordering {
    box_compare(a, b, 2)
}

impl BVH {
    pub fn new(mut objects: Vec<Box<dyn Object3D>>) -> Self {
        let mut bbox = AABB::default();
        for obj in objects.iter() {
            bbox += obj.bounding_box()
        }

        let comparator = match bbox.longest_axis() {
            0 => box_x_compare,
            1 => box_y_compare,
            _ => box_z_compare,
        };

        match objects.len() {
            0 => panic!("no elements in BVH constructor"),
            1 => BVH {
                tree: BVHNode::Leaf(objects.pop().unwrap()),
                bbox,
            },
            _ => {
                objects.sort_unstable_by(comparator);

                let left = BVH::new(objects.drain(objects.len() / 2..).collect());
                let right = BVH::new(objects);
                BVH {
                    tree: BVHNode::Branch {
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                    bbox,
                }
            }
        }
    }
}

impl Object3D for BVH {
    fn hit(&self, r: &Ray, ray_t: Interval) -> Option<Hit> {
        if !self.bbox.hit(&r, ray_t) {
            return None;
        };
        match &self.tree {
            BVHNode::Leaf(leaf) => leaf.hit(&r, ray_t),
            BVHNode::Branch { left, right } => {
                let hit_left = left.hit(&r, ray_t);
                let t_max = if let Some(rec) = &hit_left {
                    rec.t
                } else {
                    ray_t.max
                };
                let hit_right = right.hit(&r, Interval::new(ray_t.min, t_max));

                hit_right.or(hit_left)
            }
        }
    }

    fn bounding_box(&self) -> &AABB {
        &self.bbox
    }
}

struct Planar {
    q: Point3,
    u: Vec3,
    v: Vec3,
    material: Arc<dyn Material>,

    normal: Vec3,
    d: f64,
    w: Vec3,
}

impl Planar {
    fn new(q: Point3, u: Vec3, v: Vec3, material: Arc<dyn Material>) -> Self {
        let n = u.cross(&v);
        let normal = n.unit();
        Self {
            q,
            u,
            v,
            material,
            normal,
            d: normal.dot(&q),
            w: n / n.dot(&n),
        }
    }

    fn hit(&self, r: &Ray, ray_t: Interval, interior: fn(f64, f64) -> Option<Vec2>) -> Option<Hit> {
        let denom = self.normal.dot(&r.direction);

        // No hit if the ray is parallel to the plane.
        if denom.abs() < 1e-8 {
            return None;
        };

        // Return if the hit point parameter t is outside the ray interval.
        let t = (self.d - self.normal.dot(&r.origin)) / denom;
        if !ray_t.surrounds(t) {
            return None;
        }

        // Determine the hit point lies within the planar shape using its plane coordinates.
        let intersection = r.at(t);
        let planar_hitpt_vector = intersection - self.q;
        let alpha = self.w.dot(&planar_hitpt_vector.cross(&self.v));
        let beta = self.w.dot(&self.u.cross(&planar_hitpt_vector));

        match interior(alpha, beta) {
            Some(uv) => Some(Hit::new(
                t,
                intersection,
                r,
                self.normal,
                self.material.to_owned(),
                uv,
            )),
            None => None,
        }
    }
}

pub struct Quad {
    planar: Planar,
    bbox: AABB,
}

impl Quad {
    pub fn new(q: Point3, u: Vec3, v: Vec3, material: Arc<dyn Material>) -> Self {
        // Compute the bounding box of all four vertices.
        let bbox_diagonal1 = AABB::from_points(&q, &(q + u + v));
        let bbox_diagonal2 = AABB::from_points(&(q + u), &(q + v));
        let bbox = bbox_diagonal1 + bbox_diagonal2;

        Self {
            planar: Planar::new(q, u, v, material),
            bbox,
        }
    }

    fn interior(a: f64, b: f64) -> Option<Vec2> {
        let unit_interval = int!(0.0, 1.0);
        // Given the hit point in plane coordinates, return None if it is outside the
        // primitive, otherwise return the UV coordinates.

        if !unit_interval.surrounds(a) || !unit_interval.surrounds(b) {
            return None;
        }

        // TODO: uv coordinates
        Some(vec2!(a, b))
    }
}

impl Object3D for Quad {
    fn hit(&self, r: &Ray, ray_t: Interval) -> Option<Hit> {
        self.planar.hit(r, ray_t, Self::interior)
    }

    fn bounding_box(&self) -> &AABB {
        &self.bbox
    }
}

pub struct Tri {
    planar: Planar,
    bbox: AABB,
}

impl Tri {
    pub fn new(a: Point3, b: Vec3, c: Vec3, material: Arc<dyn Material>) -> Self {
        // Compute the bounding box of all four vertices.
        let bbox_diagonal1 = AABB::from_points(&a, &b);
        let bbox_diagonal2 = AABB::from_points(&a, &c);
        let bbox = bbox_diagonal1 + bbox_diagonal2;

        Self {
            planar: Planar::new(a, b - a, c - a, material),
            bbox,
        }
    }

    fn interior(a: f64, b: f64) -> Option<Vec2> {
        // Given the hit point in plane coordinates, return None if it is outside the
        // primitive, otherwise return the UV coordinates.

        if a > 0.0 && b > 0.0 && a + b < 1.0 {
            return None;
        }

        // TODO: uv coordinates
        Some(vec2!(a, b))
    }
}

impl Object3D for Tri {
    fn hit(&self, r: &Ray, ray_t: Interval) -> Option<Hit> {
        self.planar.hit(r, ray_t, Self::interior)
    }

    fn bounding_box(&self) -> &AABB {
        &self.bbox
    }
}

pub struct Box3D(Group);

impl Box3D {
    pub fn new(a: Point3, b: Point3, material: Arc<dyn Material>) -> Self {
        // Returns the 3D box (six sides) that contains the two opposite vertices a & b.

        let mut sides: Vec<Box<dyn Object3D>> = Vec::default();

        // Construct the two opposite vertices with the minimum and maximum coordinates.
        let min = point!(a.x().min(b.x()), a.y().min(b.y()), a.z().min(b.z()));
        let max = point!(a.x().max(b.x()), a.y().max(b.y()), a.z().max(b.z()));

        let dx = vec3!(max.x() - min.x(), 0.0, 0.0);
        let dy = vec3!(0.0, max.y() - min.y(), 0.0);
        let dz = vec3!(0.0, 0.0, max.z() - min.z());

        sides.push(Box::new(Quad::new(
            point!(min.x(), min.y(), max.z()),
            dx,
            dy,
            material.to_owned(),
        ))); // front
        sides.push(Box::new(Quad::new(
            point!(max.x(), min.y(), max.z()),
            -dz,
            dy,
            material.to_owned(),
        ))); // right
        sides.push(Box::new(Quad::new(
            point!(max.x(), min.y(), min.z()),
            -dx,
            dy,
            material.to_owned(),
        ))); // back
        sides.push(Box::new(Quad::new(
            point!(min.x(), min.y(), min.z()),
            dz,
            dy,
            material.to_owned(),
        ))); // left
        sides.push(Box::new(Quad::new(
            point!(min.x(), max.y(), max.z()),
            dx,
            -dz,
            material.to_owned(),
        ))); // top
        sides.push(Box::new(Quad::new(
            point!(min.x(), min.y(), min.z()),
            dx,
            dz,
            material.to_owned(),
        ))); // bottom

        Self(Group::new(sides))
    }
}

impl Object3D for Box3D {
    fn hit(&self, r: &Ray, ray_t: Interval) -> Option<Hit> {
        self.0.hit(r, ray_t)
    }

    fn bounding_box(&self) -> &AABB {
        self.0.bounding_box()
    }
}

#[cfg(test)]
mod test {
    use crate::{int, point};

    use super::*;

    #[derive(Debug, PartialEq)]
    struct Mat(i32);
    impl Material for Mat {
        fn scatter(&self, _r_in: &Ray, _rec: &Hit) -> Option<(crate::Color, Ray)> {
            None
        }
    }
    #[test]
    fn test_sphere_hit() {
        let sphere = Sphere::new(point!(5.0), 1.0, Arc::new(Mat(0)));

        let hit = sphere.hit(
            &Ray::new(point!(5.0, 0.0, 5.0), vec3!(0.0, 1.0, 0.0), 0.0),
            int!(0.001, 1000.0),
        );
        assert!(hit.is_some());
        let hit = hit.unwrap();
        assert_eq!(hit.p, point!(5.0, 4.0, 5.0));
        assert_eq!(hit.normal, vec3!(0.0, -1.0, 0.0));
        assert_eq!(hit.t, 4.0);
        assert_eq!(hit.uv, vec2!(0.5, 0.0));
        assert!(hit.front_face);
        assert!(Arc::ptr_eq(&hit.material, &sphere.material));

        // from inside
        let hit = sphere.hit(
            &Ray::new(point!(5.0), vec3!(0.0, 1.0, 0.0), 0.0),
            int!(0.001, 1000.0),
        );
        assert!(hit.is_some());
        let hit = hit.unwrap();
        assert_eq!(hit.p, point!(5.0, 6.0, 5.0));
        assert_eq!(hit.normal, vec3!(0.0, -1.0, 0.0));
        assert_eq!(hit.t, 1.0);
        assert_eq!(hit.uv, vec2!(0.5, 1.0));
        assert!(!hit.front_face);
        assert!(Arc::ptr_eq(&hit.material, &sphere.material));

        // half in range
        let hit = sphere.hit(
            &Ray::new(point!(5.0, 0.0, 5.0), vec3!(0.0, 1.0, 0.0), 0.0),
            int!(5.0, 1000.0),
        );
        assert!(hit.is_some());
        let hit = hit.unwrap();
        assert_eq!(hit.p, point!(5.0, 6.0, 5.0));
        assert_eq!(hit.normal, vec3!(0.0, -1.0, 0.0));
        assert_eq!(hit.t, 6.0);
        assert_eq!(hit.uv, vec2!(0.5, 1.0));
        assert!(!hit.front_face);
        assert!(Arc::ptr_eq(&hit.material, &sphere.material));

        // out of range
        let hit = sphere.hit(
            &Ray::new(point!(5.0, 0.0, 5.0), vec3!(0.0, 1.0, 0.0), 0.0),
            int!(10.0, 1000.0),
        );
        assert!(hit.is_none());
    }

    #[test]
    fn test_sphere_bounding_box() {
        let sphere = Sphere::new(point!(5.0), 1.0, Arc::new(Mat(0)));

        assert_eq!(
            sphere.bounding_box(),
            &AABB::from_points(&point!(4.0, 4.0, 4.0), &point!(6.0, 6.0, 6.0))
        );
    }

    #[test]
    fn test_bvh_hit() {
        let mat1: Arc<dyn Material> = Arc::new(Mat(0));
        let mat2: Arc<dyn Material> = Arc::new(Mat(1));
        let mat3: Arc<dyn Material> = Arc::new(Mat(2));

        let sphere1 = Sphere::new(point!(1.0, 2.0, 3.0), 1.0, mat1.clone());
        let sphere2 = Sphere::new(point!(6.0, 7.0, 8.0), 1.0, mat2.clone());
        let sphere3 = Sphere::new(point!(-2.0, -3.0, -4.0), 1.0, mat3.clone());

        let bvh = BVH::new(vec![
            Box::new(sphere1),
            Box::new(sphere2),
            Box::new(sphere3),
        ]);

        let hit = bvh.hit(
            &Ray::new(point!(1.0, 0.0, 3.0), vec3!(0.0, 1.0, 0.0), 0.0),
            int!(0.0, 1000.0),
        );
        assert!(hit.is_some());
        assert!(Arc::ptr_eq(&hit.unwrap().material, &mat1));

        let hit = bvh.hit(
            &Ray::new(point!(6.0, 0.0, 8.0), vec3!(0.0, 1.0, 0.0), 0.0),
            int!(0.0, 1000.0),
        );
        assert!(hit.is_some());
        assert!(Arc::ptr_eq(&hit.unwrap().material, &mat2));

        let hit = bvh.hit(
            &Ray::new(point!(-2.0, 0.0, -4.0), vec3!(0.0, -1.0, 0.0), 0.0),
            int!(0.0, 1000.0),
        );
        assert!(hit.is_some());
        assert!(Arc::ptr_eq(&hit.unwrap().material, &mat3));

        let hit = bvh.hit(
            &Ray::new(point!(10.0), vec3!(0.0, 1.0, 0.0), 0.0),
            int!(0.0, 1000.0),
        );
        assert!(hit.is_none());
    }

    #[test]
    fn test_bvh_bounding_box() {
        let sphere1 = Sphere::new(point!(1.0, 2.0, 3.0), 1.0, Arc::new(Mat(0)));
        let sphere2 = Sphere::new(point!(6.0, 7.0, 8.0), 1.0, Arc::new(Mat(1)));
        let sphere3 = Sphere::new(point!(-2.0, -3.0, -4.0), 1.0, Arc::new(Mat(2)));

        let bvh = BVH::new(vec![
            Box::new(sphere1),
            Box::new(sphere2),
            Box::new(sphere3),
        ]);

        assert_eq!(
            bvh.bounding_box(),
            &AABB::from_points(&point!(-3.0, -4.0, -5.0), &point!(7.0, 8.0, 9.0))
        );
    }
}
