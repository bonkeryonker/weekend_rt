use crate::ray::Ray;
use crate::util::{interval::Interval, vec3::Vec3};

/// Details about the location where a ray intersects a hittable object.
pub struct HitRecord {
    /// Point of intersection in world space.
    pub p: Vec3,
    /// Surface normal at the intersection, oriented against the incoming ray.
    pub normal: Vec3,
    /// Ray parameter at which the intersection occurred.
    pub t: f64,
    /// Whether the ray hit the object's exterior side.
    pub front_face: bool,
}

impl HitRecord {
    /// Orientates the stored normal toward the incoming ray.
    ///
    /// `outward_normal` is expected to point away from the object's surface.
    fn set_face_normal(&mut self, ray: &Ray, outward_normal: Vec3) {
        // Sets the hit record normal vector.
        // NOTE: the parameter `outward_normal` is assumed to have unit length
        self.front_face = Vec3::dot(&ray.direction, &outward_normal) < 0.0;
        self.normal = if self.front_face {
            outward_normal
        } else {
            -outward_normal
        };
    }
}

/// Describes an object that can be intersected by a ray.
///
/// Unlike APIs that take a mutable hit-record parameter and fill it in on a hit,
/// [`hit`](Self::hit) returns the result directly: `Some(record)` contains the
/// newly constructed hit record, and `None` means the ray missed.
pub trait Hittable {
    /// Tests a ray for an intersection within `ray_t` and returns hit details.
    fn hit(&self, ray: &Ray, ray_t: Interval) -> Option<HitRecord>;
}

/// An ordered collection of objects that can be tested for ray intersections.
pub struct HittableList {
    /// Objects in the list, stored as trait objects.
    pub objects: Vec<Box<dyn Hittable>>,
}

impl HittableList {
    /// Adds an owned hittable object to this list.
    pub fn add<T: Hittable + 'static>(&mut self, object: T) {
        self.objects.push(Box::new(object));
    }

    /// Removes all objects while keeping the list reusable.
    pub fn clear(&mut self) {
        self.objects.clear();
    }
}

impl Hittable for HittableList {
    /// Finds the closest intersection among all objects in the list.
    fn hit(&self, ray: &Ray, ray_t: Interval) -> Option<HitRecord> {
        let mut closest_hit = None;
        let mut closest_so_far = ray_t.max;

        for object in &self.objects {
            if let Some(record) = object.hit(ray, Interval::new(ray_t.min, closest_so_far)) {
                closest_so_far = record.t;
                closest_hit = Some(record);
            }
        }

        closest_hit
    }
}

pub mod hittable_objects {
    use super::{HitRecord, Hittable};
    use crate::ray::Ray;
    use crate::util::{interval::Interval, vec3::Vec3};

    /// A spherical object with a center and radius in world space.
    pub struct Sphere {
        center: Vec3,
        radius: f64,
    }

    impl Sphere {
        /// Creates a sphere at `center` with the specified radius.
        pub fn new(center: Vec3, radius: f64) -> Self {
            Self {
                center: center,
                radius: f64::max(0.0, radius),
            }
        }

        /// Returns the sphere's center in world space.
        pub fn center(&self) -> Vec3 {
            self.center
        }

        /// Returns the sphere's radius.
        pub fn radius(&self) -> f64 {
            self.radius
        }
    }

    impl Hittable for Sphere {
        /// Finds the nearest valid intersection with this sphere.
        fn hit(&self, ray: &Ray, ray_t: Interval) -> Option<HitRecord> {
            let oc = self.center - ray.origin;
            let a = ray.direction.length_squared();
            let h = Vec3::dot(&ray.direction, &oc);
            let c = oc.length_squared() - self.radius * self.radius;
            let discriminant = h * h - a * c;

            if discriminant < 0.0 {
                // No real roots, sphere may be behind camera!
                return None;
            }

            let sqrtd = discriminant.sqrt();

            // Find nearest root that lies in acceptable range
            // so we don't render spheres that are behind other spheres
            let mut root = (h - sqrtd) / a;
            if !ray_t.surrounds(root) {
                root = (h + sqrtd) / a;
                if !ray_t.surrounds(root) {
                    return None;
                }
            }

            let t = root;
            let p = ray.at(t);
            let outward_normal = (p - self.center) / self.radius;

            let mut record = HitRecord {
                p,
                normal: outward_normal,
                t,
                front_face: false,
            };
            record.set_face_normal(ray, outward_normal);

            Some(record)
        }
    }
}
