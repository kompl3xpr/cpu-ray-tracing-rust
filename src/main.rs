mod camera;
mod object;
mod ray;
mod util;
mod vec3;
mod world;

use camera::*;
use object::{
    hittable::Sphere,
    material::{Dielectric, Diffuse, Metal},
};

use util::*;
use vec3::*;

use image::{ImageFormat, RgbImage};
use rand::random;
use world::World;

const ASPECT_RATIO: f64 = 16.0 / 9.0;
const WIDTH: u32 = 800;
const HEIGHT: u32 = (WIDTH as f64 / ASPECT_RATIO) as u32;
const SAMPLE_COUNT: usize = 20;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut image = RgbImage::new(WIDTH, HEIGHT);

    let origin = Point3::new(9.2, 0.2, 7.0);
    let dest = Point3::new(10.0, 0.2, -1.0);
    let focus_dist = (dest - origin).len();
    let camera = CameraBuilder::new()
        .with_view(origin, dest, 15.0)
        .with_vup(Vec3(0.0, 1.0, 0.0))
        .with_aspect_ratio(ASPECT_RATIO)
        .with_dof(0.2, focus_dist)
        .build();

    let world = world_of_example_1();

    for j in (0..HEIGHT).rev() {
        for i in 0..WIDTH {
            let mut color = Color::new(0.0, 0.0, 0.0);
            for _ in 0..SAMPLE_COUNT {
                let u = (i as f64 + random::<f64>()) / (WIDTH - 1) as f64;
                let v = (j as f64 + random::<f64>()) / (HEIGHT - 1) as f64;
                let ray = camera.get_ray(u, v);
                color += world.get_color(&ray);
            }
            color /= SAMPLE_COUNT as f64;
            image.put_pixel(i, HEIGHT - 1 - j, pixel_from(color));
        }
    }
    image.save_with_format("./images/test.jpg", ImageFormat::Jpeg)?;
    Ok(())
}

fn world_of_example_1() -> World {
    World::new()
        .add(Sphere::new(
            Point3::new(12.0, 1.5, -4.0),
            2.0,
            Diffuse::new(Color::new(0.2, 0.2, 0.5)),
        ))
        .add(Sphere::new(
            Point3::new(10.0, 0.0, -1.0),
            0.5,
            Dielectric::new(1.2),
        ))
        .add(Sphere::new(
            Point3::new(8.8, 0.5, -2.5),
            1.0,
            Metal::new(Color::new(1.0, 0.55, 0.1), 0.01),
        ))
        .add(Sphere::new(
            Point3::new(9.6, -0.35, -0.6),
            0.15,
            Metal::new(Color::new(0.7, 0.7, 1.0), 0.1),
        ))
        .add(Sphere::new(
            Point3::new(10.8, 0.1, 0.0),
            0.6,
            Diffuse::new(Color::new(0.7, 0.05, 0.05)),
        ))
        .add(Sphere::new(
            Point3::new(10.0, -1000.5, -1.0),
            1000.0,
            Metal::new(Color::new(0.7, 0.7, 0.7), 0.4),
        ))
        .add(Sphere::new(
            Point3::new(8.6, -0.15, -1.2),
            0.35,
            Dielectric::new(2.4),
        ))
}
