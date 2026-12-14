# Five-minute video script

Target length: about 4:30–5:00. Record the screen and read this narration naturally. Show the demo running, the three comparison images, the bug image, and the README commands.

## 0:00–0:30 — Introduction

“Hi, this is my CS116A final project, Soft Shadows and Depth of Field Using Distributed Ray Tracing. I started from my Rust ray tracer and extended it with distributed samples. The goal is to replace one exact ray per pixel and one exact point on the light with a controlled set of samples, so the renderer can approximate effects that are naturally integrals.”

## 0:30–1:20 — Baseline and result

“This first image is the baseline with a point light. Its shadows have a hard boundary. This second image uses the same scene and camera, but samples a rectangular area light. The shadow boundary becomes a penumbra because different light samples are visible from different points on the surface. The small sample-count images show the tradeoff: eight samples are faster but noisier, while 32 and 96 samples converge toward a smoother result.”

## 1:20–2:10 — Anti-aliasing and depth of field

“For anti-aliasing, I jitter the sample location inside every pixel instead of always shooting through the pixel center. In the camera, I also sample a disk-shaped lens. Every lens sample aims at the same focus plane, so the focused sphere stays sharp while objects at other depths blur. The no-DOF image uses an aperture of zero and provides the controlled comparison.”

## 2:10–3:15 — Core code and math

“The main implementation is in src/main.rs. AreaLight stores the rectangular light dimensions. In radiance, I sample a point on that rectangle, create a shadow ray, and average the visible-light contribution. Camera::ray samples the lens disk and offsets the ray origin and target consistently. The render loop adds jitter to the pixel coordinates and averages the samples before tone mapping.”

“The surface normal is oriented with front_face, so back-face hits are handled consistently. Shadow and bounce rays start at point plus the normal times EPS. That prevents a ray from immediately intersecting the surface that spawned it. The renderer also includes a Möller–Trumbore triangle intersection with a zero-area guard, reflection, refraction, Schlick Fresnel, and a total-internal-reflection fallback.”

## 3:15–4:00 — Bug and validation

“This is the controlled bug render made with the epsilon fix disabled. Starting the shadow ray exactly at the hit point can cause self-intersection and surface acne. The corrected render enables the offset and removes that self-hit. I also ran cargo test. The tests cover degenerate triangles, total internal reflection, and reflection-vector length.”

## 4:00–4:40 — Measurement and references

“The final measurement records 640 by 400 pixels, 96 camera samples per pixel, 12 light samples per camera sample, one scene triangle, single-threaded rendering, and the available hardware thread count reported by the program. The implementation was guided by Cook, Porter, and Carpenter on distributed ray tracing; Cook on stochastic sampling; and Pharr, Jakob, and Humphreys on cameras, film sampling, and physically based rendering.”

## 4:40–5:00 — Close

“The result is a small, reproducible Rust renderer where the technique is visible in the code and in the image comparisons. The README contains the clean-clone build command and identifies each implementation location. Thank you.”

