use crate::util::color::{self, Color};
/// Camera geometry and pixel sampling locations.
use crate::util::vec3::Vec3;
use crate::{hittable::HittableList, ray::Ray, util::ppm::PPM};
use indicatif::{ProgressBar, ProgressStyle};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::thread::current;
use std::time::Duration;

/// A camera viewport and the locations used to sample its pixels.
pub struct Camera {
    /// Height of the viewport in world units.
    pub viewport_height: f64,
    /// Width of the viewport in world units.
    pub viewport_width: f64,
    /// Distance from the camera center to the viewport.
    pub focal_length: f64,
    /// Position of the camera in world space.
    pub camera_center: Vec3,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    pixel_samples_scale: f64,
    viewport_u: Vec3,
    viewport_v: Vec3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    viewport_upper_left: Vec3,
    pixel00_loc: Vec3,
}

impl Camera {
    /// Camera settings used by the default sample render (400x225).
    pub const TEST: Self = Self {
        viewport_height: 2.0,
        viewport_width: 32.0 / 9.0,
        focal_length: 1.0,
        camera_center: Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        image_width: 400,
        image_height: 225,
        samples_per_pixel: 100,
        pixel_samples_scale: 1.0 / 100.0,
        viewport_u: Vec3 {
            x: 32.0 / 9.0,
            y: 0.0,
            z: 0.0,
        },
        viewport_v: Vec3 {
            x: 0.0,
            y: -2.0,
            z: 0.0,
        },
        pixel_delta_u: Vec3 {
            x: 2.0 / 225.0,
            y: 0.0,
            z: 0.0,
        },
        pixel_delta_v: Vec3 {
            x: 0.0,
            y: -2.0 / 225.0,
            z: 0.0,
        },
        viewport_upper_left: Vec3 {
            x: -16.0 / 9.0,
            y: 1.0,
            z: -1.0,
        },
        pixel00_loc: Vec3 {
            x: -399.0 / 225.0,
            y: 224.0 / 225.0,
            z: -1.0,
        },
    };

    /// Camera settings used by the sample scene at 4K resolution (3840x2160).
    pub const BIG_TEST: Self = Self {
        viewport_height: 2.0,
        viewport_width: 32.0 / 9.0,
        focal_length: 1.0,
        camera_center: Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        image_width: 3840,
        image_height: 2160,
        samples_per_pixel: 100,
        pixel_samples_scale: 1.0 / 100.0,
        viewport_u: Vec3 {
            x: 32.0 / 9.0,
            y: 0.0,
            z: 0.0,
        },
        viewport_v: Vec3 {
            x: 0.0,
            y: -2.0,
            z: 0.0,
        },
        pixel_delta_u: Vec3 {
            x: 1.0 / 1080.0,
            y: 0.0,
            z: 0.0,
        },
        pixel_delta_v: Vec3 {
            x: 0.0,
            y: -1.0 / 1080.0,
            z: 0.0,
        },
        viewport_upper_left: Vec3 {
            x: -16.0 / 9.0,
            y: 1.0,
            z: -1.0,
        },
        pixel00_loc: Vec3 {
            x: -16.0 / 9.0 + 1.0 / 2160.0,
            y: 1.0 - 1.0 / 2160.0,
            z: -1.0,
        },
    };

    /// Creates a camera and calculates its viewport and pixel sampling offsets.
    ///
    /// `viewport_width` and `viewport_height` define viewport size, while
    /// `image_width` and `image_height` determine pixel spacing.
    pub fn new(
        viewport_height: f64,
        viewport_width: f64,
        image_width: u32,
        image_height: u32,
        focal_length: f64,
        camera_center: Vec3,
    ) -> Self {
        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);
        let pixel_delta_u = viewport_u / image_width as f64;
        let pixel_delta_v = viewport_v / image_height as f64;
        let viewport_upper_left =
            camera_center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);
        let samples_per_pixel = 10;
        let pixel_samples_scale = 1.0 / samples_per_pixel as f64;

        Self {
            viewport_height,
            viewport_width,
            focal_length,
            camera_center,
            image_width,
            image_height,
            samples_per_pixel,
            pixel_samples_scale,
            viewport_u,
            viewport_v,
            pixel_delta_u,
            pixel_delta_v,
            viewport_upper_left,
            pixel00_loc,
        }
    }

    /// Returns the world-space location of the center of the viewport's first pixel.
    pub fn get_pixel_origin(&self) -> Vec3 {
        self.pixel00_loc
    }

    /// Returns the world-space offset between horizontally adjacent pixels.
    pub fn get_pixel_du(&self) -> Vec3 {
        self.pixel_delta_u
    }

    /// Returns the world-space offset between vertically adjacent pixels.
    pub fn get_pixel_dv(&self) -> Vec3 {
        self.pixel_delta_v
    }

    /// Renders the configured camera view to a P3 PPM file.
    ///
    /// `filepath` is created or truncated, and `world` supplies the scene geometry.
    pub fn render(&self, filepath: &str, world: HittableList) -> io::Result<()> {
        if self.image_width == 0 || self.image_height == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Image dimensions must be greater than zero",
            ));
        }

        let out_file = File::create(filepath)?;
        let mut writer = BufWriter::new(out_file);

        let headers = PPM {
            bmp_type: "P3",
            image_width: self.image_width,
            image_height: self.image_height,
            color_maxval: 255,
        };

        writeln!(writer, "{}", headers)?;

        // Set up progress spinner
        let progress = ProgressBar::new_spinner();
        progress.set_style(
            ProgressStyle::with_template("{spinner:.green} {msg}")
                .unwrap()
                .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏", "✓"])
        );
        progress.set_message("Rendering...");
        progress.enable_steady_tick(Duration::from_millis(100));

        // Check if pixel_samples_scale is scaled correctly based on samples_per_pixel.
        // If it isn't we'll do a dirty hack below to fix it.
        // (This should never happen under normal use)
        let correct_sample_scaling = self.pixel_samples_scale == (1.0 / self.samples_per_pixel as f64);
        if !correct_sample_scaling {
            eprintln!("Incorrect pixel sample scaling.\n(pixel_samples_scale should be the reciprocal of samples_per_pixel)");
            eprintln!("Correcting...");
        }

        for j in 0..headers.image_height {
            progress.set_message(format!("Rendering row {}/{}", j + 1, headers.image_height));
            for i in 0..headers.image_width {               
                let mut r_sum = 0.0;
                let mut g_sum = 0.0;
                let mut b_sum = 0.0;
                for _sample in 0..self.samples_per_pixel {
                    let current_sample = Ray::ray_color(self.get_ray(i,j), &world);
                    r_sum += current_sample.r as f64;
                    g_sum += current_sample.g as f64;
                    b_sum += current_sample.b as f64;
                }

                // Dirty hack to check if the pixel_sample_scale is not scaled properly with the
                // samples_per_pixel.
                // This should only happen in cases where the user manually changes the `samples_per_pixel`
                // value of one of camera presets without updating its `pixel_samples_scale`. 
                let px_color: Color;
                if !correct_sample_scaling {
                    let corrected_samples_scale = 1.0 / self.samples_per_pixel as f64;
                    px_color = Color {
                        r: (r_sum * corrected_samples_scale) as u8,
                        g: (g_sum * corrected_samples_scale) as u8,
                        b: (b_sum * corrected_samples_scale) as u8,
                    };
                }
                else {
                    px_color = Color {
                    r: (r_sum * self.pixel_samples_scale) as u8,
                    g: (g_sum * self.pixel_samples_scale) as u8,
                    b: (b_sum * self.pixel_samples_scale) as u8,
                };
                }
                
                writeln!(writer, "{}", px_color)?;
            }
        }

        writer.flush()?;
        progress.finish_with_message("Render complete");
        Ok(())
    }

    /// Gets image_width
    pub fn image_width(&self) -> u32 {
        self.image_width
    }

    /// Gets image_height
    pub fn image_height(&self) -> u32 {
        self.image_height
    }

    /// Construct a camera ray originiating from the origin and directed at a randomly sampled
    /// point around the pixel location (i,j).
    fn get_ray(&self, i: u32, j: u32) -> Ray {
        let offset = Camera::sample_square();
        let pixel_sample = self.pixel00_loc
                                + ((i as f64 + offset.x) * self.pixel_delta_u)
                                + ((j as f64 + offset.y) * self.pixel_delta_v);
        
        let ray_origin = self.camera_center;
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }

    /// Returns the vector to a random point in the \[-.5, -.5\] to \[+.5,+.5\] unit square.
    fn sample_square() -> Vec3 {
        Vec3::new(rand::random::<f64>() - 0.5, rand::random::<f64>() - 0.5, 0.0)
    }
}
