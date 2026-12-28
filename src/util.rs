/// Converts an angle measured in degrees to radians.
#[inline]
pub fn deg_to_rad(degrees: f64) -> f64 {
    (degrees * std::f64::consts::PI) / 180.0
}

pub mod interval {
    /// A half-open-to-sealed mathematical interval with configurable endpoints.
    pub struct Interval {
        /// Inclusive or exclusive lower bound as defined by the caller.
        pub min: f64,
        /// Inclusive or exclusive upper bound as defined by the caller.
        pub max: f64,
    }

    impl Interval {
        /// Creates an interval from a minimum and maximum endpoint.
        pub fn new(min: f64, max: f64) -> Self {
            Self { min, max }
        }

        /// Returns the difference between the maximum and minimum endpoints.
        pub fn size(&self) -> f64 {
            self.max - self.min
        }

        /// Returns whether `x` is within the inclusive interval bounds.
        pub fn contains(&self, x: f64) -> bool {
            self.min <= x && x <= self.max
        }

        /// Returns whether `x` is strictly inside both interval bounds.
        pub fn surrounds(&self, x: f64) -> bool {
            self.min < x && x < self.max
        }

        /// Returns `x` constrained to the interval bounds.
        ///
        /// Values below [`min`](Self::min) are returned as the minimum endpoint,
        /// values above [`max`](Self::max) are returned as the maximum endpoint,
        /// and values already within the bounds are unchanged.
        pub fn clamp(&self, x: f64) -> f64 {
            if x < self.min { return self.min; }
            if x > self.max { return self.max; }
            x // else return x
        }

        /// An interval that contains no finite value.
        pub const EMPTY: Self = Self {
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
        };

        /// An interval spanning all representable f64 values.
        pub const UNIVERSE: Self = Self {
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
        };
    }
}

/// Types for writing image data in the Netpbm PPM format.
pub mod ppm {
    use std::fmt;

    /// Header values written at the beginning of a PPM image.
    pub struct PPM {
        // https://en.wikipedia.org/wiki/Netpbm
        /// PPM format identifier, such as `P3`.
        pub bmp_type: &'static str,
        /// Image width in pixels.
        pub image_width: u32,
        /// Image height in pixels.
        pub image_height: u32,
        /// Maximum value of each color channel.
        pub color_maxval: u8,
    }

    impl fmt::Display for PPM {
        /// Formats the PPM identifier, dimensions, and channel maximum.
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(
                f,
                "{}\n{} {}\n{}",
                self.bmp_type, self.image_width, self.image_height, self.color_maxval
            )
        }
    }
}

/// RGB color values and color arithmetic.
pub mod color {
    use crate::util::interval::Interval;
    use crate::util::vec3::Vec3;
    use std::fmt;
    use std::ops;

    /// An RGB color with each channel stored as an 8-bit value.
    #[derive(Clone, Copy)]
    pub struct Color {
        /// Red channel, in the range 0–255.
        pub r: u8,
        /// Green channel, in the range 0–255.
        pub g: u8,
        /// Blue channel, in the range 0–255.
        pub b: u8,
    }

    impl Color {
        /// Creates a color from normalized red, green, and blue components.
        ///
        /// Components are scaled to the 8-bit channel range.
        pub fn new(r: f64, g: f64, b: f64) -> Self {
            let intensity = Interval::new(0.0, 0.999);
            Self {
                r: (256.0 * intensity.clamp(r)) as u8,
                g: (256.0 * intensity.clamp(g)) as u8,
                b: (256.0 * intensity.clamp(b)) as u8,
            }
        }

        /// Creates a color from the `x`, `y`, and `z` components of a vector.
        pub fn from_vec(v: Vec3) -> Self {
            let intensity = Interval::new(0.0, 0.999);
            Self {
                r: (256.0 * intensity.clamp(v.x)) as u8,
                g: (256.0 * intensity.clamp(v.y)) as u8,
                b: (256.0 * intensity.clamp(v.z)) as u8,
            }
        }
    }

    impl fmt::Display for Color {
        /// Formats the channels as three space-separated decimal values.
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "{} {} {}", self.r, self.g, self.b)
        }
    }

    /// Adds channels independently, saturating at 255.
    impl ops::Add for Color {
        type Output = Self;
        fn add(self, rhs: Self) -> Self::Output {
            Self {
                r: self.r.saturating_add(rhs.r),
                g: self.g.saturating_add(rhs.g),
                b: self.b.saturating_add(rhs.b),
            }
        }
    }

    /// Subtracts channels independently, saturating at 0.
    impl ops::Sub for Color {
        type Output = Self;
        fn sub(self, rhs: Self) -> Self::Output {
            Self {
                r: self.r.saturating_sub(rhs.r),
                g: self.g.saturating_sub(rhs.g),
                b: self.b.saturating_sub(rhs.b),
            }
        }
    }

    /// Multiplies channels independently and scales each product back to 0–255.
    impl ops::Mul for Color {
        type Output = Self;
        fn mul(self, rhs: Self) -> Self::Output {
            Self {
                r: (self.r as u16 * rhs.r as u16 / 255) as u8,
                g: (self.g as u16 * rhs.g as u16 / 255) as u8,
                b: (self.b as u16 * rhs.b as u16 / 255) as u8,
            }
        }
    }

    /// Multiplies every channel by a scalar.
    impl ops::Mul<f64> for Color {
        type Output = Self;
        fn mul(self, scalar: f64) -> Self::Output {
            Self {
                r: (scalar * self.r as f64) as u8,
                g: (scalar * self.g as f64) as u8,
                b: (scalar * self.b as f64) as u8,
            }
        }
    }

    /// Multiplies every channel by a scalar.
    impl ops::Mul<Color> for f64 {
        type Output = Color;
        fn mul(self, color: Color) -> Color {
            Color {
                r: (self * color.r as f64) as u8,
                g: (self * color.g as f64) as u8,
                b: (self * color.b as f64) as u8,
            }
        }
    }

    /// Divides every channel by a scalar.
    impl ops::Div<f64> for Color {
        type Output = Color;
        fn div(self, scalar: f64) -> Self::Output {
            self * (1.0 / scalar)
        }
    }

    /// Negates the color; saturating unsigned channels result in black.
    impl ops::Neg for Color {
        type Output = Self;
        fn neg(self) -> Self::Output {
            Self {
                r: 0u8.saturating_sub(self.r),
                g: 0u8.saturating_sub(self.g),
                b: 0u8.saturating_sub(self.b),
            }
        }
    }

    /// Adds another color to this one, saturating channels at 255.
    impl ops::AddAssign for Color {
        fn add_assign(&mut self, other: Self) {
            *self = Self {
                r: self.r.saturating_add(other.r),
                g: self.g.saturating_add(other.g),
                b: self.b.saturating_add(other.b),
            };
        }
    }

    /// Multiplies every channel by a scalar in place.
    impl ops::MulAssign<f64> for Color {
        fn mul_assign(&mut self, rhs: f64) {
            *self = Self {
                r: (self.r as f64 * rhs) as u8,
                g: (self.g as f64 * rhs) as u8,
                b: (self.b as f64 * rhs) as u8,
            };
        }
    }

    /// Divides every channel by a scalar in place.
    impl ops::DivAssign<f64> for Color {
        fn div_assign(&mut self, rhs: f64) {
            *self *= 1.0 / rhs;
        }
    }
}

/// Three-dimensional vectors and vector arithmetic.
pub mod vec3 {
    use std::fmt;
    use std::ops;

    /// A three-component vector of 64-bit floating-point values.
    #[derive(Clone, Copy)]
    pub struct Vec3 {
        /// The x component.
        pub x: f64,
        /// The y component.
        pub y: f64,
        /// The z component.
        pub z: f64,
    }

    // Function Impls
    impl Vec3 {
        /// Creates a vector from its x, y, and z components.
        pub fn new(x: f64, y: f64, z: f64) -> Self {
            Self { x, y, z }
        }

        /// Returns the vector's Euclidean length.
        pub fn length(&self) -> f64 {
            self.length_squared().sqrt()
        }

        /// Returns the square of the vector's Euclidean length.
        pub fn length_squared(&self) -> f64 {
            (self.x * self.x) + (self.y * self.y) + (self.z * self.z)
        }

        /// Returns the dot product of two vectors.
        pub fn dot(lhs: &Vec3, rhs: &Vec3) -> f64 {
            lhs.x * rhs.x + lhs.y * rhs.y + lhs.z * rhs.z
        }

        /// Returns the cross product of two vectors.
        pub fn cross(lhs: &Vec3, rhs: &Vec3) -> Vec3 {
            Vec3 {
                x: lhs.y * rhs.z - lhs.z * rhs.y,
                y: lhs.z * rhs.x - lhs.x * rhs.z,
                z: lhs.x * rhs.y - lhs.y * rhs.x,
            }
        }

        /// Returns the vector scaled to unit length.
        ///
        /// `v` is expected to be non-zero.
        pub fn unit_vector(v: Vec3) -> Vec3 {
            let length = v.length();
            v / length
        }
    }

    impl fmt::Display for Vec3 {
        /// Formats the vector as three comma-separated components in angle brackets.
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "<{}, {}, {}>", self.x, self.y, self.z)
        }
    }

    // Operators
    /// Adds vectors component-wise.
    impl ops::Add for Vec3 {
        // Vec3 + Vec3
        type Output = Self;
        fn add(self, rhs: Self) -> Self::Output {
            Self {
                x: self.x + rhs.x,
                y: self.y + rhs.y,
                z: self.z + rhs.z,
            }
        }
    }

    /// Subtracts vectors component-wise.
    impl ops::Sub for Vec3 {
        // Vec3 - Vec3
        type Output = Self;
        fn sub(self, rhs: Self) -> Self::Output {
            Self {
                x: self.x - rhs.x,
                y: self.y - rhs.y,
                z: self.z - rhs.z,
            }
        }
    }

    /// Multiplies vectors component-wise.
    impl ops::Mul for Vec3 {
        // Vec3 * Vec3
        type Output = Self;
        fn mul(self, rhs: Self) -> Self::Output {
            Self {
                x: self.x * rhs.x,
                y: self.y * rhs.y,
                z: self.z * rhs.z,
            }
        }
    }

    /// Multiplies each vector component by a scalar.
    impl ops::Mul<f64> for Vec3 {
        // Vec3 * scalar
        type Output = Self;
        fn mul(self, scalar: f64) -> Self::Output {
            Self {
                x: scalar * self.x,
                y: scalar * self.y,
                z: scalar * self.z,
            }
        }
    }

    /// Multiplies each vector component by a scalar.
    impl ops::Mul<Vec3> for f64 {
        // scalar * Vec3
        type Output = Vec3;
        fn mul(self, vec: Vec3) -> Vec3 {
            Vec3 {
                x: self * vec.x,
                y: self * vec.y,
                z: self * vec.z,
            }
        }
    }

    /// Divides each vector component by a scalar.
    impl ops::Div<f64> for Vec3 {
        type Output = Vec3;
        fn div(self, scalar: f64) -> Self::Output {
            self * (1.0 / scalar)
        }
    }

    /// Negates each vector component.
    impl ops::Neg for Vec3 {
        type Output = Self;
        fn neg(self) -> Self::Output {
            Self {
                x: -self.x,
                y: -self.y,
                z: -self.z,
            }
        }
    }
    /// Adds another vector to this one in place.
    impl ops::AddAssign for Vec3 {
        fn add_assign(&mut self, other: Self) {
            *self = Self {
                x: self.x + other.x,
                y: self.y + other.y,
                z: self.z + other.z,
            };
        }
    }

    /// Multiplies each vector component by a scalar in place.
    impl ops::MulAssign<f64> for Vec3 {
        fn mul_assign(&mut self, rhs: f64) {
            *self = Self {
                x: self.x * rhs,
                y: self.y * rhs,
                z: self.z * rhs,
            };
        }
    }

    /// Divides each vector component by a scalar in place.
    impl ops::DivAssign<f64> for Vec3 {
        fn div_assign(&mut self, rhs: f64) {
            *self *= 1.0 / rhs;
        }
    }
}
