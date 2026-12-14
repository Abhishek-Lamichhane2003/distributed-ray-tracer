use glam::Vec3;
use image::{ImageBuffer, Rgb};
use rand::{rngs::StdRng, Rng, SeedableRng};

const EPS: f32 = 1.0e-4;
const MAX_DEPTH: u32 = 5;
const LIGHT_SAMPLES: u32 = 12;

#[derive(Clone, Copy, Debug)]
struct Ray {
    origin: Vec3,
    direction: Vec3,
}
impl Ray {
    fn new(origin: Vec3, direction: Vec3) -> Self {
        Self {
            origin,
            direction: direction.normalize(),
        }
    }
    fn at(self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }
}

#[derive(Clone, Copy)]
struct Material {
    albedo: Vec3,
    roughness: f32,
    metallic: f32,
    transmission: f32,
    ior: f32,
}
fn diffuse(albedo: Vec3, roughness: f32) -> Material {
    Material {
        albedo,
        roughness,
        metallic: 0.0,
        transmission: 0.0,
        ior: 1.5,
    }
}
#[derive(Clone, Copy)]
struct Hit {
    t: f32,
    point: Vec3,
    normal: Vec3,
    front_face: bool,
    material: Material,
}
fn hit_record(t: f32, point: Vec3, outward: Vec3, ray: Ray, material: Material) -> Hit {
    let front_face = ray.direction.dot(outward) < 0.0;
    Hit {
        t,
        point,
        normal: if front_face { outward } else { -outward },
        front_face,
        material,
    }
}

trait Shape {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit>;
}

struct Sphere {
    center: Vec3,
    radius: f32,
    material: Material,
}
impl Shape for Sphere {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let oc = ray.origin - self.center;
        let half_b = oc.dot(ray.direction);
        let discriminant = half_b * half_b - (oc.length_squared() - self.radius * self.radius);
        if discriminant < 0.0 {
            return None;
        }
        let root = discriminant.sqrt();
        let mut t = -half_b - root;
        if t < t_min || t > t_max {
            t = -half_b + root;
        }
        if t < t_min || t > t_max {
            return None;
        }
        let point = ray.at(t);
        Some(hit_record(
            t,
            point,
            (point - self.center) / self.radius,
            ray,
            self.material,
        ))
    }
}

struct Plane {
    point: Vec3,
    normal: Vec3,
    material: Material,
}
impl Shape for Plane {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let denominator = self.normal.dot(ray.direction);
        if denominator.abs() < 1.0e-6 {
            return None;
        }
        let t = (self.point - ray.origin).dot(self.normal) / denominator;
        if t < t_min || t > t_max {
            return None;
        }
        Some(hit_record(
            t,
            ray.at(t),
            self.normal.normalize(),
            ray,
            self.material,
        ))
    }
}

struct Triangle {
    a: Vec3,
    b: Vec3,
    c: Vec3,
    material: Material,
}
impl Shape for Triangle {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let edge1 = self.b - self.a;
        let edge2 = self.c - self.a;
        let cross = ray.direction.cross(edge2);
        let determinant = edge1.dot(cross);
        // A zero-area triangle has no valid surface and must be ignored.
        if determinant.abs() < 1.0e-7 {
            return None;
        }
        let inverse = 1.0 / determinant;
        let s = ray.origin - self.a;
        let u = inverse * s.dot(cross);
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        let q = s.cross(edge1);
        let v = inverse * ray.direction.dot(q);
        if v < 0.0 || u + v > 1.0 {
            return None;
        }
        let t = inverse * edge2.dot(q);
        if t < t_min || t > t_max {
            return None;
        }
        Some(hit_record(
            t,
            ray.at(t),
            edge1.cross(edge2).normalize(),
            ray,
            self.material,
        ))
    }
}

struct Camera {
    origin: Vec3,
    lower_left: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
    lens_radius: f32,
}
impl Camera {
    fn new(
        look_from: Vec3,
        look_at: Vec3,
        aspect: f32,
        vfov: f32,
        aperture: f32,
        focus_dist: f32,
    ) -> Self {
        let half_height = (vfov.to_radians() / 2.0).tan();
        let viewport_height = 2.0 * half_height;
        let viewport_width = aspect * viewport_height;
        let w = (look_from - look_at).normalize();
        let u = Vec3::Y.cross(w).normalize();
        let v = w.cross(u);
        let horizontal = focus_dist * viewport_width * u;
        let vertical = focus_dist * viewport_height * v;
        Self {
            origin: look_from,
            lower_left: look_from - horizontal / 2.0 - vertical / 2.0 - focus_dist * w,
            horizontal,
            vertical,
            lens_radius: aperture / 2.0,
        }
    }
    fn ray(&self, s: f32, t: f32, rng: &mut StdRng) -> Ray {
        let disk = self.lens_radius * random_disk(rng);
        let offset = disk.x * self.horizontal.normalize() + disk.y * self.vertical.normalize();
        Ray::new(
            self.origin + offset,
            self.lower_left + s * self.horizontal + t * self.vertical - self.origin - offset,
        )
    }
}

struct AreaLight {
    center: Vec3,
    half_width: f32,
    half_height: f32,
    intensity: Vec3,
}
struct Scene {
    spheres: Vec<Sphere>,
    planes: Vec<Plane>,
    triangles: Vec<Triangle>,
    light: AreaLight,
    fix_epsilon: bool,
}
impl Scene {
    fn hit(&self, ray: Ray) -> Option<Hit> {
        let mut closest = f32::INFINITY;
        let mut result = None;
        for shape in self
            .spheres
            .iter()
            .map(|s| s as &dyn Shape)
            .chain(self.planes.iter().map(|p| p as &dyn Shape))
            .chain(self.triangles.iter().map(|t| t as &dyn Shape))
        {
            if let Some(hit) = shape.hit(ray, EPS, closest) {
                closest = hit.t;
                result = Some(hit);
            }
        }
        result
    }
    fn occluded(&self, ray: Ray, max_t: f32) -> bool {
        self.spheres
            .iter()
            .any(|s| s.hit(ray, EPS, max_t).is_some())
            || self.planes.iter().any(|p| p.hit(ray, EPS, max_t).is_some())
            || self
                .triangles
                .iter()
                .any(|t| t.hit(ray, EPS, max_t).is_some())
    }
}

fn random_disk(rng: &mut StdRng) -> Vec3 {
    loop {
        let p = Vec3::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0), 0.0);
        if p.length_squared() < 1.0 {
            return p;
        }
    }
}
fn random_sphere(rng: &mut StdRng) -> Vec3 {
    loop {
        let p = Vec3::new(
            rng.gen_range(-1.0..1.0),
            rng.gen_range(-1.0..1.0),
            rng.gen_range(-1.0..1.0),
        );
        if p.length_squared() > 1.0e-6 && p.length_squared() < 1.0 {
            return p.normalize();
        }
    }
}

fn reflect(direction: Vec3, normal: Vec3) -> Vec3 {
    direction - 2.0 * direction.dot(normal) * normal
}
fn refract(direction: Vec3, normal: Vec3, eta_ratio: f32) -> Option<Vec3> {
    let cos_theta = (-direction).dot(normal).min(1.0);
    let perpendicular = eta_ratio * (direction + cos_theta * normal);
    let parallel_sq = 1.0 - perpendicular.length_squared();
    if parallel_sq < 0.0 {
        None
    } else {
        Some(perpendicular - parallel_sq.sqrt() * normal)
    }
}
fn schlick(cosine: f32, refraction_index: f32) -> f32 {
    let r0 = ((1.0 - refraction_index) / (1.0 + refraction_index)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}

fn radiance(scene: &Scene, ray: Ray, depth: u32, rng: &mut StdRng) -> Vec3 {
    if depth == 0 {
        return Vec3::ZERO;
    }
    let Some(hit) = scene.hit(ray) else {
        return sky(ray.direction);
    };
    let mut direct = Vec3::ZERO;
    for _ in 0..LIGHT_SAMPLES {
        let disk = random_disk(rng);
        let sample = scene.light.center
            + Vec3::new(
                disk.x * scene.light.half_width,
                0.0,
                disk.y * scene.light.half_height,
            );
        let to_light = sample - hit.point;
        let distance = to_light.length();
        let shadow_origin = if scene.fix_epsilon {
            hit.point + hit.normal * EPS * 4.0
        } else {
            hit.point
        };
        let shadow_ray = Ray::new(shadow_origin, to_light);
        if !scene.occluded(shadow_ray, distance - EPS) {
            direct += hit.normal.dot(shadow_ray.direction).max(0.0) * scene.light.intensity
                / (distance * distance);
        }
    }
    direct /= LIGHT_SAMPLES as f32;
    let material = hit.material;
    let mut color = material.albedo * direct;
    let front_ratio = if hit.front_face {
        1.0 / material.ior
    } else {
        material.ior
    };
    let cosine = (-ray.direction).dot(hit.normal).min(1.0);
    let reflect_probability = if material.transmission > 0.0 {
        schlick(cosine, front_ratio)
    } else {
        material.metallic
    };
    let scattered_direction = if rng.gen::<f32>() < reflect_probability {
        reflect(ray.direction, hit.normal)
    } else if material.transmission > 0.0 {
        refract(ray.direction, hit.normal, front_ratio)
            .unwrap_or_else(|| reflect(ray.direction, hit.normal))
    } else {
        (hit.normal + material.roughness * random_sphere(rng)).normalize()
    };
    let scattered = Ray::new(hit.point + hit.normal * EPS * 4.0, scattered_direction);
    let bounce_weight = if material.transmission > 0.0 {
        material.albedo
    } else {
        material.albedo * 0.12
    };
    color += bounce_weight * radiance(scene, scattered, depth - 1, rng);
    color
}

fn sky(direction: Vec3) -> Vec3 {
    let t = 0.5 * (direction.y + 1.0);
    (1.0 - t) * Vec3::new(0.95, 0.97, 1.0) + t * Vec3::new(0.22, 0.40, 0.70)
}
fn tonemap(color: Vec3) -> Vec3 {
    Vec3::new(
        color.x / (1.0 + color.x),
        color.y / (1.0 + color.y),
        color.z / (1.0 + color.z),
    )
    .powf(1.0 / 2.2)
}

fn build_scene() -> (Scene, Camera) {
    let red = diffuse(Vec3::new(0.78, 0.08, 0.06), 0.28);
    let orange = diffuse(Vec3::new(0.86, 0.38, 0.05), 0.28);
    let blue = diffuse(Vec3::new(0.05, 0.20, 0.78), 0.28);
    let purple = diffuse(Vec3::new(0.45, 0.10, 0.70), 0.28);
    let ground = diffuse(Vec3::splat(0.72), 0.75);
    let scene = Scene {
        spheres: vec![
            Sphere {
                center: Vec3::new(-2.1, 0.75, 0.7),
                radius: 0.75,
                material: red,
            },
            Sphere {
                center: Vec3::new(-0.7, 0.75, -0.2),
                radius: 0.75,
                material: orange,
            },
            Sphere {
                center: Vec3::new(0.7, 0.75, -1.1),
                radius: 0.75,
                material: blue,
            },
            Sphere {
                center: Vec3::new(2.1, 0.75, -2.0),
                radius: 0.75,
                material: purple,
            },
        ],
        planes: vec![Plane {
            point: Vec3::ZERO,
            normal: Vec3::Y,
            material: ground,
        }],
        triangles: vec![Triangle {
            a: Vec3::new(-3.0, 0.0, -2.0),
            b: Vec3::new(-2.5, 0.0, -1.2),
            c: Vec3::new(-2.0, 0.0, -2.0),
            material: ground,
        }],
        light: AreaLight {
            center: Vec3::new(-1.5, 4.0, 2.0),
            half_width: 1.2,
            half_height: 0.9,
            intensity: Vec3::new(15.0, 14.5, 13.0),
        },
        fix_epsilon: true,
    };
    let camera = Camera::new(
        Vec3::new(0.0, 2.7, 7.4),
        Vec3::new(0.0, 0.75, 0.0),
        640.0 / 400.0,
        38.0,
        0.45,
        7.7,
    );
    (scene, camera)
}

fn render(scene: &Scene, camera: &Camera, path: &str, samples: u32) {
    let width = 640u32;
    let height = 400u32;
    let mut rng = StdRng::seed_from_u64(116);
    let mut image = ImageBuffer::<Rgb<u8>, Vec<u8>>::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let mut pixel = Vec3::ZERO;
            for _ in 0..samples {
                let u = (x as f32 + rng.gen::<f32>()) / (width - 1) as f32;
                let v = 1.0 - (y as f32 + rng.gen::<f32>()) / (height - 1) as f32;
                pixel += radiance(scene, camera.ray(u, v, &mut rng), MAX_DEPTH, &mut rng);
            }
            let color = tonemap(pixel / samples as f32).clamp(Vec3::ZERO, Vec3::ONE);
            image.put_pixel(
                x,
                y,
                Rgb([
                    (255.0 * color.x) as u8,
                    (255.0 * color.y) as u8,
                    (255.0 * color.z) as u8,
                ]),
            );
        }
    }
    image.save(path).expect("could not save image");
}

fn main() {
    std::fs::create_dir_all("renders").expect("could not create renders directory");
    let (mut scene, camera) = build_scene();
    scene.light.half_width = 0.0;
    scene.light.half_height = 0.0;
    render(&scene, &camera, "renders/baseline_hard_shadows.png", 48);
    scene.light.half_width = 1.2;
    scene.light.half_height = 0.9;
    scene.fix_epsilon = false;
    render(&scene, &camera, "renders/bug_without_epsilon.png", 48);
    scene.fix_epsilon = true;
    render(&scene, &camera, "renders/samples_08.png", 8);
    render(&scene, &camera, "renders/samples_32.png", 32);
    render(&scene, &camera, "renders/hero_soft_shadows_dof.png", 96);
    let no_dof_camera = Camera::new(
        Vec3::new(0.0, 2.7, 7.4),
        Vec3::new(0.0, 0.75, 0.0),
        640.0 / 400.0,
        38.0,
        0.0,
        7.7,
    );
    render(&scene, &no_dof_camera, "renders/comparison_no_dof.png", 48);
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    println!(
        "Rendered 640x400 at 96 samples/pixel, {} light samples, depth {}, {} scene triangles, {} available threads",
        LIGHT_SAMPLES, MAX_DEPTH, scene.triangles.len(), threads
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn degenerate_triangle_is_ignored() {
        let m = diffuse(Vec3::ONE, 0.0);
        let t = Triangle {
            a: Vec3::ZERO,
            b: Vec3::X,
            c: Vec3::X,
            material: m,
        };
        assert!(t
            .hit(Ray::new(Vec3::new(0.0, 0.0, 1.0), -Vec3::Z), EPS, 10.0)
            .is_none());
    }
    #[test]
    fn total_internal_reflection_returns_none() {
        let direction = Vec3::new(0.9, 0.0, 0.435).normalize();
        assert!(refract(direction, Vec3::Y, 1.5).is_none());
    }
    #[test]
    fn reflection_preserves_length() {
        let reflected = reflect(Vec3::new(1.0, -1.0, 0.0).normalize(), Vec3::Y);
        assert!((reflected.length() - 1.0).abs() < 1.0e-5);
    }
}
