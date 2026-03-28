use std::ops;

use crate::{int, interval::Interval, math::Point3, ray::Ray};

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct AABB {
    pub x: Interval,
    pub y: Interval,
    pub z: Interval,
}

impl AABB {
    pub fn new(x: Interval, y: Interval, z: Interval) -> Self {
        let mut aabb = AABB { x, y, z };
        aabb.pad_to_minimums();
        aabb
    }
    pub fn universe() -> Self {
        AABB::new(
            Interval::universe(),
            Interval::universe(),
            Interval::universe(),
        )
    }

    pub fn from_points(a: &Point3, b: &Point3) -> Self {
        // Treat the two points a and b as extrema for the bounding box, so we don't require a
        // particular minimum/maximum coordinate order.
        AABB::new(
            if a[0] <= b[0] {
                int!(a[0], b[0])
            } else {
                int!(b[0], a[0])
            },
            if a[1] <= b[1] {
                int!(a[1], b[1])
            } else {
                int!(b[1], a[1])
            },
            if a[2] <= b[2] {
                int!(a[2], b[2])
            } else {
                int!(b[2], a[2])
            },
        )
    }

    pub fn axis_interval(&self, n: usize) -> &Interval {
        match n {
            1 => &self.y,
            2 => &self.z,
            _ => &self.x,
        }
    }

    pub fn hit(&self, r: &Ray, ray_t: Interval) -> bool {
        let mut ray_t = ray_t;
        let ray_orig = &r.origin;
        let ray_dir = &r.direction;

        for axis in 0..3 {
            let ax = self.axis_interval(axis);
            let adinv = 1.0 / ray_dir[axis];

            let t0 = (ax.min - ray_orig[axis]) * adinv;
            let t1 = (ax.max - ray_orig[axis]) * adinv;

            if t0 < t1 {
                if t0 > ray_t.min {
                    ray_t.min = t0
                }
                if t1 < ray_t.max {
                    ray_t.max = t1
                }
            } else {
                if t1 > ray_t.min {
                    ray_t.min = t1
                }
                if t0 < ray_t.max {
                    ray_t.max = t0
                }
            }

            if ray_t.max <= ray_t.min {
                return false;
            }
        }

        true
    }

    pub fn longest_axis(&self) -> usize {
        if self.x.size() > self.y.size() {
            if self.x.size() > self.z.size() {
                0
            } else {
                2
            }
        } else if self.y.size() > self.z.size() {
            1
        } else {
            2
        }
    }

    fn pad_to_minimums(&mut self) {
        let delta = 0.0001;
        if self.x.size() < delta {
            self.x += delta
        }
        if self.y.size() < delta {
            self.y += delta
        }
        if self.z.size() < delta {
            self.z += delta
        }
    }
}

impl ops::Index<i32> for AABB {
    type Output = Interval;

    fn index(&self, i: i32) -> &Interval {
        match i {
            1 => &self.y,
            2 => &self.z,
            _ => &self.x,
        }
    }
}

impl ops::IndexMut<i32> for AABB {
    fn index_mut(&mut self, i: i32) -> &mut Interval {
        match i {
            1 => &mut self.y,
            2 => &mut self.z,
            _ => &mut self.x,
        }
    }
}

impl ops::Add for AABB {
    type Output = AABB;

    fn add(self, rhs: Self) -> Self::Output {
        AABB::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl ops::AddAssign for AABB {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl ops::AddAssign<&AABB> for AABB {
    fn add_assign(&mut self, rhs: &Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

#[cfg(test)]
mod test {
    use crate::{point, vec3, Point3, Vec3};

    use super::*;

    #[test]
    fn test_from_points() {
        assert_eq!(
            AABB::from_points(&point!(1.0, -2.0, 3.0), &point!(-4.0, 5.0, -6.0)),
            AABB::new(int!(-4.0, 1.0), int!(-2.0, 5.0), int!(-6.0, 3.0))
        )
    }

    #[test]
    fn test_add() {
        assert_eq!(
            AABB::new(int!(-1.0, 2.0), int!(-3.0, 4.0), int!(-5.0, 6.0))
                + AABB::new(int!(2.0, 3.0), int!(3.0, 4.0), int!(-6.0, 7.0)),
            AABB::new(int!(-1.0, 3.0), int!(-3.0, 4.0), int!(-6.0, 7.0))
        );
    }

    #[test]
    fn test_add_assign() {
        let mut bbox = AABB::new(int!(-1.0, 2.0), int!(-3.0, 4.0), int!(-5.0, 6.0));
        bbox += AABB::new(int!(2.0, 3.0), int!(3.0, 4.0), int!(-6.0, 7.0));
        assert_eq!(
            bbox,
            AABB::new(int!(-1.0, 3.0), int!(-3.0, 4.0), int!(-6.0, 7.0))
        );
    }

    #[test]
    fn test_index() {
        let bbox = AABB::new(int!(1.0, 2.0), int!(3.0, 4.0), int!(5.0, 6.0));
        assert_eq!(bbox[0], int!(1.0, 2.0));
        assert_eq!(bbox[1], int!(3.0, 4.0));
        assert_eq!(bbox[2], int!(5.0, 6.0));
    }

    #[test]
    fn test_index_mut() {
        let mut bbox = AABB::new(int!(0.0, 99.0), int!(0.0, 99.0), int!(0.0, 99.0));
        bbox[0] = int!(1.0, 2.0);
        bbox[1] = int!(3.0, 4.0);
        bbox[2] = int!(5.0, 6.0);
        assert_eq!(
            bbox,
            AABB::new(int!(1.0, 2.0), int!(3.0, 4.0), int!(5.0, 6.0))
        );
    }

    #[test]
    fn test_hit() {
        let bbox = AABB::new(int!(1.0, 2.0), int!(3.0, 4.0), int!(5.0, 6.0));

        assert!(bbox.hit(
            &Ray::new(point!(0.0), vec3!(1.5, 3.5, 5.5), 0.0),
            int!(0.001, 1000.0)
        ));
        assert!(!bbox.hit(
            &Ray::new(point!(0.0), vec3!(1.5, 3.5, 5.5), 0.0),
            int!(30.0, 1000.0)
        ));
        assert!(!bbox.hit(
            &Ray::new(point!(0.0), vec3!(1.0, -1.0, 1.0), 0.0),
            int!(0.001, 1000.0)
        ));
    }

    #[test]
    fn test_longest_axis() {
        assert_eq!(
            AABB::new(int!(0.0, 10.0), int!(0.0, 1.0), int!(0.0, 1.0)).longest_axis(),
            0
        );
        assert_eq!(
            AABB::new(int!(0.0, 1.0), int!(0.0, 10.0), int!(0.0, 1.0)).longest_axis(),
            1
        );
        assert_eq!(
            AABB::new(int!(0.0, 1.0), int!(0.0, 1.0), int!(0.0, 10.0)).longest_axis(),
            2
        );
    }
}
