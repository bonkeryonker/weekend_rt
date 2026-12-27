# weekend_rt

A small Rust ray tracer based on [_Ray Tracing in One Weekend_](https://raytracing.github.io/books/RayTracingInOneWeekend.html).

> **Work in progress:** this project is still under active development.

## Overview

`weekend_rt` renders a simple 3D scene containing spheres and writes the result as a P3 PPM image. The renderer currently includes:

- Basic rays and 3D vectors
- Sphere and hittable-object intersections
- Surface-normal visualization
- A camera and 16:9 viewport
- A sky-gradient background
- PPM image output
- A progress indicator while rendering

## Building and running

Install the Rust toolchain, then build and run the project from the repository root:

```bash
cargo run
```

The default scene is rendered at 3840×2160 and saved to:

```text
renders/big.ppm
```

Other example output can be found in [`renders/`](renders).

## Project structure

```text
src/
├── camera.rs   # Camera geometry and rendering loop
├── hittable.rs # Hittable objects and intersection records
├── main.rs     # Sample scene setup
├── ray.rs      # Rays and surface/background coloring
└── util.rs     # Vectors, colors, intervals, and PPM output
```

## Image format

The output is a P3 Netpbm PPM file, which can be opened by many image viewers or converted with tools such as ImageMagick:

```bash
convert renders/big.ppm renders/big.png
```
