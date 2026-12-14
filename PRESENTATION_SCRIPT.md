# Three-minute in-class presentation

“My project is Soft Shadows and Depth of Field Using Distributed Ray Tracing. I extended my Rust ray tracer with three related sampling effects: jittered pixel samples for anti-aliasing, samples over a rectangular area light for soft shadows, and samples over a thin camera lens for depth of field.

The key idea is that a pixel is not represented by one exact ray. Instead, the renderer estimates an average over many nearby rays. For soft shadows, each ray tests a different point on the area light. Some points are blocked and some are visible, which creates a penumbra instead of a hard edge. For depth of field, rays begin at different positions on the lens but aim at the same focus plane.

The implementation is in src/main.rs. The functions Camera::ray, radiance, reflect, refract, and Triangle::hit correspond directly to the camera, lighting, reflection, refraction, and mesh-intersection math. I also use an epsilon offset when launching a new ray, orient normals with a front-face flag, reject degenerate triangles, and fall back to reflection when refraction produces total internal reflection.

The main visual result is the before-and-after pair: the point-light image has sharp shadows, while the rectangular area-light image has soft penumbrae. The sample strip shows that more samples reduce noise at the cost of render time. The depth-of-field comparison keeps the middle sphere focused while the nearer and farther objects blur.

My measurements state the resolution, samples, light samples, triangle count, thread count, hardware, and render time. The research grounding comes from Cook, Porter, and Carpenter’s distributed ray tracing paper, Cook’s stochastic sampling paper, and the Physically Based Rendering textbook. These sources shaped the sampling strategy, the camera model, and the measurement approach.”

