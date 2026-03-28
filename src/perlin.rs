use rand::{seq::SliceRandom, rngs::ThreadRng};

use crate::{vec3, Point3, Vec3};

pub const POINT_COUNT: usize = 256;

#[derive(Debug)]
pub struct Perlin {
    randvec: [Vec3; POINT_COUNT],
    perm_x: [usize; POINT_COUNT],
    perm_y: [usize; POINT_COUNT],
    perm_z: [usize; POINT_COUNT],
}

fn vec_to_arr<T: Default + Copy>(vec: &Vec<T>) -> [T; POINT_COUNT] {
    let mut arr: [T; POINT_COUNT] = [T::default(); POINT_COUNT];
    for i in 0..POINT_COUNT {
        arr[i] = vec[i]
    }
    arr
}

impl Default for Perlin {
    fn default() -> Self {
        Perlin {
            randvec: [Vec3::default(); POINT_COUNT],
            perm_x: core::array::from_fn(|i| i),
            perm_y: core::array::from_fn(|i| i),
            perm_z: core::array::from_fn(|i| i),
        }
    }
}

impl Perlin {
    pub fn new() -> Self {
        let mut p = Perlin::default();
        for i in 0..POINT_COUNT {
            p.randvec[i] = Vec3::random_in_range(-1.0, 1.0).unit();
        }
        let mut rng = ThreadRng::default();
        p.perm_x.shuffle(&mut rng);
        p.perm_y.shuffle(&mut rng);
        p.perm_z.shuffle(&mut rng);
        p
    }

    pub fn import(
        randvec: [Vec3; POINT_COUNT],
        perm_x: [usize; POINT_COUNT],
        perm_y: [usize; POINT_COUNT],
        perm_z: [usize; POINT_COUNT],
    ) -> Self {
        Self {
            randvec,
            perm_x,
            perm_y,
            perm_z,
        }
    }

    pub fn import_vec(
        randvec: &Vec<Vec3>,
        perm_x: &Vec<usize>,
        perm_y: &Vec<usize>,
        perm_z: &Vec<usize>,
    ) -> Self {
        Self {
            randvec: vec_to_arr(randvec),
            perm_x: vec_to_arr(perm_x),
            perm_y: vec_to_arr(perm_y),
            perm_z: vec_to_arr(perm_z),
        }
    }

    pub fn noise(&self, p: &Point3) -> f64 {
        let fp = p.floored();
        let vec = *p - fp;
        let i = fp.x() as i32;
        let j = fp.y() as i32;
        let k = fp.z() as i32;

        let mut c = [[[Vec3::default(); 2]; 2]; 2];

        for di in 0..2 {
            for dj in 0..2 {
                for dk in 0..2 {
                    c[di][dj][dk] = self.randvec[self.perm_x[((i + di as i32) & 255) as usize]
                        ^ self.perm_y[((j + dj as i32) & 255) as usize]
                        ^ self.perm_z[((k + dk as i32) & 255) as usize]]
                }
            }
        }

        Self::perlin_interp(&c, &vec)
    }

    pub fn turb(&self, p: &Point3, depth: i32) -> f64 {
        let mut accum = 0.0;
        let mut temp_p = *p;
        let mut weight = 1.0;

        for _ in 0..depth {
            accum += weight * self.noise(&temp_p);
            weight *= 0.5;
            temp_p *= 2.0;
        }

        accum.abs()
    }

    fn perlin_interp(c: &[[[Vec3; 2]; 2]; 2], vec: &Vec3) -> f64 {
        let v = vec.smoothed();
        let mut accum = 0.0;

        for i in 0..2 {
            for j in 0..2 {
                for k in 0..2 {
                    let fi = i as f64;
                    let fj = j as f64;
                    let fk = k as f64;
                    let weight = *vec - vec3!(fi, fj, fk);
                    accum += (fi * v.x() + (1.0 - fi) * (1.0 - v.x()))
                        * (fj * v.y() + (1.0 - fj) * (1.0 - v.y()))
                        * (fk * v.z() + (1.0 - fk) * (1.0 - v.z()))
                        * c[i][j][k].dot(&weight);
                }
            }
        }

        accum
    }
}

#[cfg(test)]
mod test {
    use crate::{assert_in_delta, point, test_data::load_perlin, Point3};

    #[test]
    fn test_noise() {
        let perlin = load_perlin("perlin");

        assert_in_delta!(perlin.noise(&point!(0.1, 0.1, 0.1)), -0.04622544629246537);
        assert_in_delta!(perlin.noise(&point!(1.1, 0.1, 0.1)), -0.012540283862857101);
        assert_in_delta!(perlin.noise(&point!(0.1, 1.1, 0.1)), 0.18181925381251057);
        assert_in_delta!(perlin.noise(&point!(0.1, 0.1, 1.1)), -0.18654193387951584);
        assert_in_delta!(perlin.noise(&point!(-1.1, 0.1, 0.1)), -0.13154809954349786);
        assert_in_delta!(perlin.noise(&point!(0.1, -1.1, 0.1)), -0.025795820720820983);
        assert_in_delta!(perlin.noise(&point!(0.1, 0.1, -1.1)), 0.06715251051503039);
    }

    #[test]
    fn test_turb() {
        let perlin = load_perlin("perlin");

        assert_in_delta!(perlin.turb(&point!(0.1, 0.1, 0.1), 3), 0.1823456737790779);
        assert_in_delta!(perlin.turb(&point!(1.1, 0.1, 0.1), 3), 0.08277404031514893);
        assert_in_delta!(perlin.turb(&point!(0.1, 1.1, 0.1), 3), 0.2263034505521392);
        assert_in_delta!(perlin.turb(&point!(0.1, 0.1, 1.1), 3), 0.004011034868672533);
        assert_in_delta!(perlin.turb(&point!(-1.1, 0.1, 0.1), 3), 0.22401491156674008);
        assert_in_delta!(perlin.turb(&point!(0.1, -1.1, 0.1), 3), 0.09552910970458893);
        assert_in_delta!(perlin.turb(&point!(0.1, 0.1, -1.1), 3), 0.07459185313278975);
    }
}
