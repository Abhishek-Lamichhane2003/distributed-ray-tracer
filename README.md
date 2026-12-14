# Soft Shadows and Depth of Field

This is my CS116A final project. I started with the Rust ray tracer I had been building and extended it into a small distributed ray tracer. My main focus is showing how sampling changes hard shadows and camera focus.

The project builds on the Sampling and Distributed Ray Tracing lectures and also uses ideas from Mesh Rendering and Refraction/Fresnel. I kept the implementation in one Rust source file so it is easy to follow while I explain it.

## How to run it

You need Rust and Cargo installed. From the project folder, run:

```bash
cargo test
cargo run --release
```

The program creates the `renders/` folder and writes the comparison images there. The main image is `renders/hero_soft_shadows_dof.png`.

## Where the important code is

The implementation is in `src/main.rs`:

- `Camera::ray` samples a disk-shaped lens for depth of field.
- `AreaLight` and the light-sampling loop in `radiance` create soft shadows.
- The sample loop in `render` jitters the ray inside each pixel for anti-aliasing.
- `EPS` and the offset ray origins prevent self-intersection and shadow acne.
- `hit_record`, `Sphere::hit`, and `Plane::hit` handle front and back faces.
- `Triangle::hit` uses Möller–Trumbore intersection and rejects degenerate triangles.
- `reflect`, `refract`, and `schlick` handle reflection, refraction, Fresnel, and total internal reflection.

## Images produced

- `baseline_hard_shadows.png`: point-light comparison image.
- `hero_soft_shadows_dof.png`: final image using the distributed samples.
- `samples_08.png` and `samples_32.png`: sample-count comparison.
- `comparison_no_dof.png`: same scene with the lens aperture set to zero.
- `bug_without_epsilon.png`: controlled version with the epsilon fix disabled.

## Measurement

The recorded run used 640 x 400 pixels, 96 camera samples per pixel, 12 area-light samples, one scene triangle, and single-threaded rendering. On the computer used for this run, the full set of renders took about 39.42 seconds. The machine reported 8 available threads and model `Mac15,12`. The command used was `cargo run --release`.

## Assets and references

The scene is procedural and is created in `build_scene`, so there are no external models, textures, or environment maps in this project. The academic references and what I used from each one are in `references.md`.

## Poster and video

`poster.pdf` is the poster export, and `make_poster.py` regenerates it. `VIDEO_SCRIPT.md` contains the narration I will use for the required five-minute video. `PRESENTATION_SCRIPT.md` contains my three-minute in-class presentation notes.

After I upload the video, I will replace the following line with the actual link:

`Video link: TO BE ADDED`

