# Ray Tracing in One Weekend (Rust)

A Rust implementation inspired by Peter Shirley's [Ray Tracing in One Weekend](https://raytracing.github.io/), following the same overall structure and ideas (rays, hittables, materials, recursive scattering), with a few custom scene/material choices.

This project renders ASCII `P3` PPM images to `stdout`, so the usual workflow is to redirect output into a `.ppm` file.

## Status

- Single-binary Rust ray tracer
- Modularized source (camera, materials, geometry, math, color output)
- Includes sample render outputs (`.ppm`) and GitHub-displayable previews (`.png`)

## What's Implemented

- `Vec3` math utilities and ray primitives
- Sphere intersections and a `Hittable` trait
- `HittableList` scene container
- Lambertian diffuse material
- Metal material with fuzz
- Simple emissive (`DiffuseLight`) material
- Gamma correction (`gamma=2`) when writing colors
- Multi-sampling anti-aliasing
- Recursive ray bounce depth limit

## Project Layout

- `src/main.rs` - scene setup and camera render invocation
- `src/camera.rs` - camera setup, sampling, render loop, recursive ray color
- `src/material.rs` - material trait and material implementations
- `src/sphere.rs` / `src/hittable*.rs` - geometry and hit abstraction
- `src/vec3.rs`, `src/ray.rs`, `src/color.rs` - math and color output
- `src/interval.rs`, `src/constants.rs`, `src/rtweekend.rs` - shared helpers/re-exports

## Build and Run

```bash
cargo run --release > image.ppm
```

Notes:
- Progress messages are written to `stderr`.
- The current default scene in `src/main.rs` renders at `1920x1200`, `1000` samples/pixel, and max depth `50`.

## Viewing / Converting PPM Output

The renderer emits ASCII PPM (`P3`) data. A few common options:

```bash
# macOS Preview-friendly PNG conversion
sips -s format png image.ppm --out image.png
```

```bash
# Open the PPM directly in many image viewers
open image.ppm
```

## Render Examples

GitHub does not display `.ppm` files inline. The previews below are PNG conversions generated from the checked-in `.ppm` outputs, and each image links to its original `.ppm` file.

### `image.ppm`

[![Preview generated from image.ppm](screenshots/image_from_ppm.png)](image.ppm)

### `image_1000samples_50depth.ppm`

[![Preview generated from image_1000samples_50depth.ppm](screenshots/image_1000samples_50depth_from_ppm.png)](image_1000samples_50depth.ppm)

## Existing Output Files

- `image.ppm`
- `image_1000samples_50depth.ppm`
- `image.png` (additional PNG image already present in the repo)

## Acknowledgment

Concepts and progression are based on Peter Shirley's *Ray Tracing in One Weekend* series:
- https://raytracing.github.io/
