use std::f64::consts::PI;

use crate::{
    ray::Ray,
    util::random_in_unit_disk,
    vec3::{Point3, Vec3},
};

pub struct Camera {
    u: Vec3,
    v: Vec3,
    lens_radius: f64,
    origin: Point3,
    ll_corner: Point3,
    vertical: Vec3,
    horizontal: Vec3,
}

impl Camera {
    fn new(
        origin: Point3,
        dest: Point3,
        vfov: f64,
        vup: Vec3,
        aspect_ratio: f64,
        aperture: f64,
        focus_dist: f64,
    ) -> Self {
        let theta = vfov * PI / 180.0;
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h;
        let viewport_width = aspect_ratio * viewport_height;

        let w = (dest - origin).unit();
        let u = w.cross(vup).unit();
        let v = w.cross(u);

        let horizontal = focus_dist * viewport_width * u;
        let vertical = focus_dist * viewport_height * v;
        let ll_corner = origin + focus_dist * w - horizontal / 2.0 - vertical / 2.0;
        let lens_radius = aperture / 2.0;
        Self {
            origin,
            lens_radius,
            ll_corner,
            u,
            v,
            horizontal,
            vertical,
        }
    }

    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let rd = self.lens_radius * random_in_unit_disk();
        let offset = self.u * rd.0 + self.v * rd.1;
        Ray::new(
            self.origin + offset,
            self.ll_corner + s * self.horizontal + t * self.vertical - self.origin - offset,
        )
    }
}

pub struct CameraBuilder {
    origin: Option<Point3>,
    dest: Option<Point3>,
    vfov: Option<f64>,
    vup: Option<Vec3>,
    aspect_ratio: Option<f64>,
    aperture: f64,
    focus_dist: Option<f64>,
}

impl CameraBuilder {
    pub fn new() -> Self {
        Self {
            vfov: None,
            origin: None,
            dest: None,
            vup: None,
            aspect_ratio: None,
            aperture: 0.0,
            focus_dist: None,
        }
    }

    pub fn with_view(mut self, origin: Point3, dest: Point3, vfov: f64) -> Self {
        self.origin = Some(origin);
        self.dest = Some(dest);
        self.vfov = Some(vfov);
        self
    }

    pub fn with_vup(mut self, vup: Vec3) -> Self {
        self.vup = Some(vup);
        self
    }

    pub fn with_aspect_ratio(mut self, aspect_ratio: f64) -> Self {
        self.aspect_ratio = Some(aspect_ratio);
        self
    }

    pub fn with_dof(mut self, aperture: f64, focus_dist: f64) -> Self {
        self.aperture = aperture;
        self.focus_dist = Some(focus_dist);
        self
    }

    pub fn build(self) -> Camera {
        let focus_dist = self.focus_dist.unwrap_or(1.0);
        Camera::new(
            self.origin.unwrap(),
            self.dest.unwrap(),
            self.vfov.unwrap(),
            self.vup.unwrap(),
            self.aspect_ratio.unwrap(),
            self.aperture,
            focus_dist,
        )
    }
}
