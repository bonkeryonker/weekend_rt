/// Rays and a simple ray-based color gradient.
use crate::{
    hittable::{Hittable, HittableList},
    util::{color::Color, interval::Interval, vec3::Vec3},
};

/// A ray represented by an origin and a direction.
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    /// Creates a ray from an origin point and a direction vector.
    ///
    /// The direction need not be normalized; it is used directly by [`Ray::at`].
    pub fn new(origin_point: Vec3, direction_vector: Vec3) -> Self {
        Self {
            origin: origin_point,
            direction: direction_vector,
        }
    }

    /// Returns the point at parameter `t` along the ray.
    ///
    /// Negative values evaluate behind the ray's origin.
    pub fn at(&self, t: f64) -> Vec3 {
        self.origin + (t * self.direction)
    }

    /// Colors a hit on the sphere using its surface normal, or the background using a
    /// white-to-blue gradient based on the ray's normalized y direction.
    ///
    /// Sphere normal components are remapped from `[-1, 1]` to `[0, 1]` before conversion
    /// to 8-bit color channels.
    pub fn ray_color(r: Ray, world: &HittableList) -> Color {
        if let Some(record) = world.hit(&r, Interval::new(0.0, f64::INFINITY)) {
            return Color::from_vec(0.5 * (record.normal + Vec3::new(1.0, 1.0, 1.0)));
        }

        let unit_direction = Vec3::unit_vector(r.direction);
        let a = 0.5 * (unit_direction.y + 1.0);

        (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
    }
}
