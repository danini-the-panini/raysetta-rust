use std::fs;

use crate::{vec3, Perlin, Vec3};

#[cfg(test)]
#[macro_export]
macro_rules! assert_in_delta {
    ($left:expr, $right:expr, $delta:expr) => {
        assert!(
            ($left - $right).abs() < $delta,
            "{:?} - {:?} = {:?}",
            $left,
            $right,
            ($left - $right).abs()
        )
    };
    ($left:expr, $right:expr) => {
        assert_in_delta!($left, $right, crate::util::EPSILON)
    };
}

pub const DATA_URL: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAMAAAACB\
    AMAAABvWnspAAAAGXRFWHRDb21tZW50AENyZWF0ZWQgd2l0aCBHSU1QV4EOFwAAABJQTFRFAAD/AP\
    8AAP///wAA/wD///8Ad5zkcwAAAA5JREFUeJxjMnRguvIAAASVAip9IttgAAAAAElFTkSuQmCC";

pub fn load_perlin(name: &str) -> Perlin {
    let data = json::parse(&fs::read_to_string(format!("fixtures/{name}.json")).unwrap()).unwrap();

    let randvec: Vec<Vec3> = data["randvec"]
        .members()
        .map(|x| {
            vec3!(
                x[0].as_f64().unwrap(),
                x[1].as_f64().unwrap(),
                x[2].as_f64().unwrap()
            )
        })
        .collect();

    let perm_x: Vec<usize> = data["perm_x"]
        .members()
        .map(|x| x.as_usize().unwrap())
        .collect();

    let perm_y: Vec<usize> = data["perm_y"]
        .members()
        .map(|x| x.as_usize().unwrap())
        .collect();

    let perm_z: Vec<usize> = data["perm_z"]
        .members()
        .map(|x| x.as_usize().unwrap())
        .collect();

    Perlin::import_vec(&randvec, &perm_x, &perm_y, &perm_z)
}
