mod hittable;
use hittable::hittable_objects::*;
mod camera;
mod ray;
mod util;
use camera::Camera;
use util::vec3::Vec3;

use crate::hittable::HittableList;

/// Builds the sample scene, creates a camera, and renders it to `output.ppm`.
fn main() -> Result<(), std::io::Error>{
    // Set up world
    let mut world = HittableList {
        objects: Vec::new(),
    };

    world.add(Sphere::new(Vec3::new(0.0, 0.0, -1.0), 0.5));
    world.add(Sphere::new(Vec3::new(0.0, -100.5, -1.0), 100.0));

    let camera = Camera::BIG_TEST;

    println!("Rendering in {}x{}", camera.image_width(), camera.image_height());
    camera.render("renders/big.ppm", world)
}
