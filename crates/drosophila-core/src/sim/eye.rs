//! The compound eyes: two lattices of ommatidia that sample the world by casting
//! one ray each.
//!
//! What the eyes see is read in two ways, and both are always computed.
//!
//! - **Light per ommatidium**: the radiance each ommatidium receives. This is
//!   the input to the photoreceptors, for a harness that drives them one by one
//!   (plan phase 5, stage 5; open question Q023).
//! - **Measured features**: image motion, a looming object and a small moving
//!   object, per eye. These go to the cells that carry such features. The eye
//!   of the fly computes them with its own neurons; here they are computed from
//!   the geometry of the scene, which is a departure from the fly
//!   (`vault/record/deviations.md`, section 4).
//!
//! Angles are radians. In the head's frame x is forwards, y is to the left and
//! z is up. Azimuth is measured from straight ahead, positive to the left;
//! elevation from the horizon, positive upwards.
//!
//! Which ommatidia an eye has is the connectome dataset's: by default the eyes
//! are those of the MaleCNS animal. Where each ommatidium looks is laid out by a
//! rule of this project's, since the dataset does not give it (open question
//! Q023).

use serde::{Deserialize, Serialize};

/// A vector in millimetres, or a direction.
pub type Vector = [f64; 3];

pub(crate) fn add(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn sub(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn scale(a: Vector, by: f64) -> Vector {
    [a[0] * by, a[1] * by, a[2] * by]
}

pub(crate) fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn length(a: Vector) -> f64 {
    dot(a, a).sqrt()
}

/// The part of `a` at right angles to the unit vector `along`.
fn across(a: Vector, along: Vector) -> Vector {
    sub(a, scale(along, dot(a, along)))
}

/// A rotation: its columns are the head's forward, left and up in the world.
pub type Rotation = [Vector; 3];

/// The rotation of a body that faces along `yaw`, is pitched nose down by
/// `pitch` and rolled left side down by `roll`.
pub fn rotation(yaw: f64, pitch: f64, roll: f64) -> Rotation {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let (sr, cr) = roll.sin_cos();
    // Yaw about up, then pitch about the body's left, then roll about its nose
    // (negative, since a positive roll puts the left side down).
    let forward = [cy * cp, sy * cp, -sp];
    let left = [-sy * cr - cy * sp * sr, cy * cr - sy * sp * sr, -cp * sr];
    let up = [-sy * sr + cy * sp * cr, cy * sr + sy * sp * cr, cp * cr];
    [forward, left, up]
}

/// A direction in the head's frame, taken to the world's.
pub(crate) fn to_world(rotation: &Rotation, a: Vector) -> Vector {
    add(
        add(scale(rotation[0], a[0]), scale(rotation[1], a[1])),
        scale(rotation[2], a[2]),
    )
}

/// A direction in the world's frame, taken to the head's.
pub(crate) fn to_head(rotation: &Rotation, a: Vector) -> Vector {
    [
        dot(rotation[0], a),
        dot(rotation[1], a),
        dot(rotation[2], a),
    ]
}

/// What a ray met.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    /// How far along the ray, mm.
    pub distance: f64,
    /// The radiance that comes back along the ray, 0 to 1.
    pub luminance: f64,
    /// How the surface there moves, mm/s, in the world's frame.
    pub velocity: Vector,
    /// Whether the surface has a pattern an eye could see moving. A surface of
    /// one even colour gives no image motion however it moves.
    pub textured: bool,
    /// Which compact object, if it is one: its place in [`Scene::blobs`].
    pub blob: Option<usize>,
}

/// A compact object an eye can see as a whole: something that can loom, or be a
/// small moving target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blob {
    pub centre: Vector,
    /// The radius of the sphere that encloses it, mm.
    pub radius: f64,
    pub velocity: Vector,
}

/// What an eye looks at.
pub trait Scene {
    /// The nearest surface along a ray from `origin` in the unit direction
    /// `direction`, if any.
    fn cast(&self, origin: Vector, direction: Vector) -> Option<Hit>;

    /// The radiance from a direction in which the ray meets nothing.
    fn sky(&self, direction: Vector) -> f64;

    /// The compact objects in the scene.
    fn blobs(&self) -> Vec<Blob>;
}

/// Where the head is and how it moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// The two eyes, left then right, mm.
    pub eyes: [Vector; 2],
    pub rotation: Rotation,
    /// The head's velocity, mm/s, and its rate of turning, rad/s, both in the
    /// world's frame.
    pub velocity: Vector,
    pub spin: Vector,
}

/// The numbers of the lattice. Hand-set (open question Q023): the dataset says
/// which ommatidia an eye has and how they neighbour each other, not where
/// each one looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EyeShape {
    /// The angle between neighbouring ommatidia.
    pub spacing: f64,
    /// The hex coordinates of the ommatidium at the middle of the eye. The
    /// dataset's authors take 18, 19.
    pub middle: (f64, f64),
    /// Where that ommatidium of the left eye looks: its azimuth and elevation.
    /// The right eye is the mirror image.
    pub centre: (f64, f64),
    /// An object below this angular size is a small target.
    pub small_target: f64,
}

impl Default for EyeShape {
    fn default() -> Self {
        Self {
            spacing: 5.0_f64.to_radians(),
            middle: (18.0, 19.0),
            centre: (70.0_f64.to_radians(), 0.0),
            small_target: 20.0_f64.to_radians(),
        }
    }
}

/// Image motion over one eye, each in rad/s.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Flow {
    /// Horizontal motion, front to back positive: what a turn away from this
    /// eye's side, or walking forwards past things, gives.
    pub yaw: f64,
    /// Vertical motion, upwards positive.
    pub pitch: f64,
    /// Rotation of the image about the head's forward axis, as when the head
    /// rolls right side down.
    pub roll: f64,
    /// Expansion from straight ahead, as when moving forwards. It is the
    /// speed divided by the distance of what is seen.
    pub forward: f64,
    /// The motion that moving to the left gives.
    pub side: f64,
    /// The motion that rising gives.
    pub lift: f64,
}

/// A compact object as one eye sees it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Seen {
    /// Its angular size.
    pub size: f64,
    /// How fast that size grows, rad/s. Negative when it shrinks.
    pub expansion: f64,
    /// Where its centre is, in the head's frame.
    pub azimuth: f64,
    pub elevation: f64,
    /// How fast its centre moves across the eye, rad/s.
    pub speed: f64,
    /// Which object: its place in [`Scene::blobs`].
    pub blob: usize,
}

/// Everything the two eyes report at one moment. Left, then right.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    /// The radiance on each ommatidium, 0 to 1, in the order of
    /// [`Eyes::directions`].
    pub light: [Vec<f64>; 2],
    /// The mean of `light`.
    pub mean: [f64; 2],
    pub flow: [Flow; 2],
    /// The largest object that is growing on the eye, if any.
    pub loom: [Option<Seen>; 2],
    /// The largest small object that moves across the eye, if any.
    pub target: [Option<Seen>; 2],
}

/// How each ommatidium's viewing direction is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EyeGeometry {
    /// The project's uniform 5° spherical rule ([`EyeShape::default`]).
    #[default]
    Uniform,
    /// Measured ommatidial viewing directions from `Zhao 2025` female micro-CT
    /// optics mapped onto MaleCNS medulla hex coordinates (`eye-directions-malecns-v1.0.csv`).
    Measured,
}

/// Optical settings of the simulated compound eyes.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EyeOptics {
    pub geometry: EyeGeometry,
    /// Full width at half maximum of each ommatidium's Gaussian angular
    /// acceptance function, in degrees (`Behnia 2014`: 5.7°; `Juusola 2017`:
    /// 7.7° light-adapted, 9.47° dark-adapted). `0.0` casts one central ray.
    pub acceptance_deg: f64,
}

impl EyeOptics {
    pub fn is_default(&self) -> bool {
        self.geometry == EyeGeometry::Uniform && self.acceptance_deg == 0.0
    }
}

/// The two eyes of a fly.
///
/// An ommatidium is named by the two hex coordinates of the column of the
/// medulla it feeds, as the connectome dataset names it. By default the eyes
/// have the ommatidia of the MaleCNS animal: 880 on the left and 892 on the
/// right ([`crate::data::eye_columns`]).
///
/// Where each looks is either laid out by a uniform 5° spherical rule
/// ([`EyeGeometry::Uniform`], the default so existing recordings and tests are
/// unchanged) or taken from `Zhao 2025`'s measured micro-CT eye map mapped onto
/// MaleCNS ([`EyeGeometry::Measured`], `vault/design/eye geometry and phototransduction.md`).
#[derive(Debug, Clone, PartialEq)]
pub struct Eyes {
    pub shape: EyeShape,
    /// The direction each ommatidium looks in, in the head's frame, with its
    /// azimuth and elevation. Left eye, then right.
    directions: [Vec<(Vector, f64, f64)>; 2],
    /// The hex coordinates of each, in the same order.
    hexes: [Vec<(u8, u8)>; 2],
    /// Angular standard deviation of the Gaussian acceptance function (radians);
    /// 0.0 means a single central ray per ommatidium.
    acceptance_sigma: f64,
}

impl Default for Eyes {
    fn default() -> Self {
        let columns = crate::data::eye_columns("malecns-v1.0").expect("the crate carries them");
        let side = |left: bool| -> Vec<(u8, u8)> {
            columns
                .iter()
                .filter(|column| column.left == left)
                .map(|column| (column.hex1, column.hex2))
                .collect()
        };
        Self::new(EyeShape::default(), &side(true), &side(false))
    }
}

/// Standard deviation in radians of a Gaussian with full width at half maximum `fwhm_deg`.
fn fwhm_deg_to_sigma(fwhm_deg: f64) -> f64 {
    if fwhm_deg <= 0.0 {
        0.0
    } else {
        fwhm_deg.to_radians() / (2.0 * (2.0 * std::f64::consts::LN_2).sqrt())
    }
}

impl Eyes {
    /// MaleCNS eyes configured by `optics` (uniform or `Zhao 2025` measured
    /// viewing directions, with optional Gaussian acceptance blur).
    pub fn from_optics(optics: EyeOptics) -> Self {
        let mut eyes = match optics.geometry {
            EyeGeometry::Uniform => Self::default(),
            EyeGeometry::Measured => Self::measured(),
        };
        eyes.acceptance_sigma = fwhm_deg_to_sigma(optics.acceptance_deg);
        eyes
    }

    /// MaleCNS eyes using the measured `Zhao 2025` viewing directions.
    pub fn measured() -> Self {
        let rows = crate::data::eye_directions("malecns-v1.0").expect("the crate carries them");
        let mut directions = [Vec::new(), Vec::new()];
        let mut hexes = [Vec::new(), Vec::new()];
        for row in rows {
            let eye = usize::from(!row.left);
            let ray = row.direction;
            let len = length(ray);
            let unit = if len > 0.0 {
                scale(ray, 1.0 / len)
            } else {
                ray
            };
            directions[eye].push((
                unit,
                unit[1].atan2(unit[0]),
                unit[2].clamp(-1.0, 1.0).asin(),
            ));
            hexes[eye].push((row.hex1, row.hex2));
        }
        Self {
            shape: EyeShape::default(),
            directions,
            hexes,
            acceptance_sigma: 0.0,
        }
    }

    /// Sets the Gaussian angular acceptance FWHM in degrees (`0.0` for single-ray).
    pub fn with_acceptance_deg(mut self, fwhm_deg: f64) -> Self {
        self.acceptance_sigma = fwhm_deg_to_sigma(fwhm_deg);
        self
    }

    /// Eyes with these ommatidia, each named by its hex coordinates.
    pub fn new(shape: EyeShape, left: &[(u8, u8)], right: &[(u8, u8)]) -> Self {
        let (azimuth, elevation) = shape.centre;
        let middle = direction(azimuth, elevation);
        // At the middle of the left eye: towards the front, and up.
        let front = [azimuth.sin(), -azimuth.cos(), 0.0];
        let up = cross(front, middle);
        let look = |&(hex1, hex2): &(u8, u8), mirror: bool| {
            let p = f64::from(hex1) - shape.middle.0;
            let q = f64::from(hex2) - shape.middle.1;
            let forwards = shape.spacing * 3.0_f64.sqrt() / 2.0 * (p - q);
            let upwards = shape.spacing / 2.0 * (p + q);
            let away = forwards.hypot(upwards);
            let mut ray = if away == 0.0 {
                middle
            } else {
                let along = add(scale(front, forwards / away), scale(up, upwards / away));
                add(scale(middle, away.cos()), scale(along, away.sin()))
            };
            if mirror {
                ray[1] = -ray[1];
            }
            (ray, ray[1].atan2(ray[0]), ray[2].clamp(-1.0, 1.0).asin())
        };
        Self {
            shape,
            directions: [
                left.iter().map(|hex| look(hex, false)).collect(),
                right.iter().map(|hex| look(hex, true)).collect(),
            ],
            hexes: [left.to_vec(), right.to_vec()],
            acceptance_sigma: 0.0,
        }
    }

    /// The number of ommatidia in an eye. 0 is the left eye.
    pub fn count(&self, eye: usize) -> usize {
        self.directions[eye].len()
    }

    /// The direction each ommatidium of an eye looks in, in the head's frame.
    pub fn directions(&self, eye: usize) -> impl Iterator<Item = Vector> + '_ {
        self.directions[eye]
            .iter()
            .map(|&(direction, _, _)| direction)
    }

    /// The hex coordinates of each ommatidium of an eye, in the order of
    /// [`Eyes::directions`] and of a [`View`]'s `light`.
    pub fn hexes(&self, eye: usize) -> &[(u8, u8)] {
        &self.hexes[eye]
    }

    /// Whether a direction in the head's frame, with something of angular
    /// radius `half` around it, falls in an eye's field of view: within that,
    /// and three quarters of a spacing, of where some ommatidium looks.
    fn in_field(&self, eye: usize, towards: Vector, half: f64) -> bool {
        let reach = (half + 0.75 * self.shape.spacing).min(std::f64::consts::PI);
        let nearest = self.directions[eye]
            .iter()
            .map(|&(ray, _, _)| dot(ray, towards))
            .fold(-1.0, f64::max);
        nearest >= reach.cos()
    }

    /// What the eyes see of a scene from a pose.
    pub fn look(&self, scene: &dyn Scene, pose: &Pose) -> View {
        // Degree-5 7-point 2D isotropic Gaussian quadrature ring (radius 2*sigma,
        // centre weight 1/2, 6 ring rays at 60 deg intervals with weight 1/12 each).
        const RING: [(f64, f64); 6] = [
            (1.0, 0.0),
            (0.5, 0.866_025_403_784_438_6),
            (-0.5, 0.866_025_403_784_438_6),
            (-1.0, 0.0),
            (-0.5, -0.866_025_403_784_438_6),
            (0.5, -0.866_025_403_784_438_6),
        ];
        let blur = self.acceptance_sigma > 0.0;
        let (sin_r, cos_r) = (2.0 * self.acceptance_sigma).sin_cos();

        let mut view = View::default();
        let blobs = scene.blobs();
        for eye in 0..2 {
            let origin = pose.eyes[eye];
            let side = if eye == 0 { 1.0 } else { -1.0 };
            let mut light = Vec::with_capacity(self.directions[eye].len());
            // Sums for each kind of image motion, and of the squared template.
            let mut sums = [0.0; 6];
            let mut norms = [0.0; 6];
            for &(ray, azimuth, elevation) in &self.directions[eye] {
                let world = to_world(&pose.rotation, ray);
                let hit = scene.cast(origin, world);
                let centre_light = hit.map_or_else(|| scene.sky(world), |hit| hit.luminance);
                // The image motion each kind of movement of the head would
                // give at this ommatidium, for a unit of that movement.
                let east = [-azimuth.sin(), azimuth.cos(), 0.0];
                let north = [
                    -elevation.sin() * azimuth.cos(),
                    -elevation.sin() * azimuth.sin(),
                    elevation.cos(),
                ];
                let sampled = if blur {
                    let mut acc = 0.5 * centre_light;
                    for &(ce, cn) in &RING {
                        let tangent = add(scale(east, ce), scale(north, cn));
                        let local = add(scale(ray, cos_r), scale(tangent, sin_r));
                        let sample_world = to_world(&pose.rotation, local);
                        let lum = scene
                            .cast(origin, sample_world)
                            .map_or_else(|| scene.sky(sample_world), |h| h.luminance);
                        acc += lum / 12.0;
                    }
                    acc
                } else {
                    centre_light
                };
                light.push(sampled);
                let templates = [
                    scale(east, side * elevation.cos()),
                    north,
                    cross(ray, [1.0, 0.0, 0.0]),
                    scale(across([1.0, 0.0, 0.0], ray), -1.0),
                    scale(across([0.0, 1.0, 0.0], ray), -1.0),
                    scale(across([0.0, 0.0, 1.0], ray), -1.0),
                ];
                let motion = hit
                    .filter(|hit| hit.textured && hit.distance > 1e-9)
                    .map(|hit| {
                        // How the point seen moves relative to the eye, across
                        // the line of sight, less what the head's own turning
                        // adds.
                        let relative = sub(hit.velocity, pose.velocity);
                        let image = sub(
                            scale(across(relative, world), 1.0 / hit.distance),
                            cross(pose.spin, world),
                        );
                        to_head(&pose.rotation, image)
                    });
                for (kind, template) in templates.iter().enumerate() {
                    norms[kind] += dot(*template, *template);
                    if let Some(motion) = motion {
                        sums[kind] += dot(motion, *template);
                    }
                }
            }
            let measure = |kind: usize| {
                if norms[kind] > 0.0 {
                    sums[kind] / norms[kind]
                } else {
                    0.0
                }
            };
            view.flow[eye] = Flow {
                yaw: measure(0),
                // The mean upward motion, not a fit: an ommatidium that sees
                // nothing moving counts as zero.
                pitch: sums[1] / light.len().max(1) as f64,
                roll: measure(2),
                forward: measure(3),
                side: measure(4),
                lift: measure(5),
            };
            view.mean[eye] = light.iter().sum::<f64>() / light.len().max(1) as f64;
            view.light[eye] = light;

            for (index, blob) in blobs.iter().enumerate() {
                let Some(seen) = self.see(scene, pose, eye, index, blob) else {
                    continue;
                };
                if seen.expansion > 0.0 && view.loom[eye].is_none_or(|best| seen.size > best.size) {
                    view.loom[eye] = Some(seen);
                }
                if seen.size < self.shape.small_target
                    && seen.speed > 0.0
                    && view.target[eye].is_none_or(|best| seen.size > best.size)
                {
                    view.target[eye] = Some(seen);
                }
            }
        }
        view
    }

    /// One compact object as one eye sees it, or nothing if it is out of the
    /// eye's field or hidden.
    fn see(
        &self,
        scene: &dyn Scene,
        pose: &Pose,
        eye: usize,
        index: usize,
        blob: &Blob,
    ) -> Option<Seen> {
        let origin = pose.eyes[eye];
        let offset = sub(blob.centre, origin);
        let distance = length(offset);
        if distance < 1e-9 {
            return None;
        }
        let towards = scale(offset, 1.0 / distance);
        let inside = distance <= blob.radius;
        let size = if inside {
            std::f64::consts::PI
        } else {
            2.0 * (blob.radius / distance).asin()
        };
        let head = to_head(&pose.rotation, towards);
        let azimuth = head[1].atan2(head[0]);
        let elevation = head[2].clamp(-1.0, 1.0).asin();
        if !self.in_field(eye, head, size / 2.0) {
            return None;
        }
        // Hidden if something else is met first on the way to its centre.
        if !inside {
            match scene.cast(origin, towards) {
                Some(hit) if hit.blob == Some(index) => {}
                Some(hit) if hit.distance < distance - blob.radius => return None,
                _ => {}
            }
        }
        let relative = sub(blob.velocity, pose.velocity);
        let closing = dot(offset, relative) / distance;
        let expansion = if inside {
            0.0
        } else {
            -2.0 * blob.radius * closing
                / (distance * (distance * distance - blob.radius * blob.radius).sqrt())
        };
        let image = sub(
            scale(across(relative, towards), 1.0 / distance),
            cross(pose.spin, towards),
        );
        Some(Seen {
            size,
            expansion,
            azimuth,
            elevation,
            speed: length(image),
            blob: index,
        })
    }
}

fn direction(azimuth: f64, elevation: f64) -> Vector {
    [
        elevation.cos() * azimuth.cos(),
        elevation.cos() * azimuth.sin(),
        elevation.sin(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sphere of textured wall all round at one distance, turning about the
    /// vertical, with one dark ball in it.
    struct Drum {
        radius: f64,
        turn: f64,
        ball: Option<Blob>,
    }

    impl Scene for Drum {
        fn cast(&self, origin: Vector, direction: Vector) -> Option<Hit> {
            if let Some(ball) = self.ball {
                let offset = sub(origin, ball.centre);
                let b = dot(offset, direction);
                let c = dot(offset, offset) - ball.radius * ball.radius;
                let root = b * b - c;
                if root >= 0.0 && -b - root.sqrt() > 0.0 {
                    return Some(Hit {
                        distance: -b - root.sqrt(),
                        luminance: 0.0,
                        velocity: ball.velocity,
                        textured: false,
                        blob: Some(0),
                    });
                }
            }
            // The eye is taken to be at the centre.
            let point = add(origin, scale(direction, self.radius));
            Some(Hit {
                distance: self.radius,
                luminance: 0.5,
                velocity: cross([0.0, 0.0, self.turn], point),
                textured: true,
                blob: None,
            })
        }

        fn sky(&self, _direction: Vector) -> f64 {
            1.0
        }

        fn blobs(&self) -> Vec<Blob> {
            self.ball.into_iter().collect()
        }
    }

    fn still() -> Pose {
        Pose {
            eyes: [[0.0; 3]; 2],
            rotation: rotation(0.0, 0.0, 0.0),
            velocity: [0.0; 3],
            spin: [0.0; 3],
        }
    }

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn the_eyes_have_the_ommatidia_of_the_animal() {
        let eyes = Eyes::default();
        assert_eq!((eyes.count(0), eyes.count(1)), (880, 892));
        assert_eq!(eyes.hexes(1)[0], (1, 7));
        // The same ommatidium of the two eyes looks in mirror-image directions.
        let at = |eye: usize, hex: (u8, u8)| {
            let index = eyes
                .hexes(eye)
                .iter()
                .position(|&found| found == hex)
                .unwrap();
            eyes.directions(eye).nth(index).unwrap()
        };
        let (left, right) = (at(0, (18, 19)), at(1, (18, 19)));
        assert!(close(left[0], right[0], 1e-12) && close(left[1], -right[1], 1e-12));
        // The middle of the left eye looks 70 degrees to the left, level.
        let middle = [
            70.0_f64.to_radians().cos(),
            70.0_f64.to_radians().sin(),
            0.0,
        ];
        assert!(close(dot(left, middle), 1.0, 1e-12));
        // Neighbours along each of the three hex axes are one spacing apart,
        // near the middle.
        for neighbour in [(19, 19), (18, 20), (19, 20)] {
            let apart = dot(left, at(0, neighbour)).clamp(-1.0, 1.0).acos();
            assert!(
                close(apart, eyes.shape.spacing, 1e-3),
                "{neighbour:?} {apart}"
            );
        }
        // Both coordinates larger is higher (the dorsal rim is there); the first
        // larger and the second smaller is further forwards.
        assert!(at(0, (25, 26))[2] > left[2] + 0.3);
        let forwards = at(0, (22, 15));
        assert!(forwards[0] > left[0] + 0.3 && close(forwards[2], 0.0, 1e-9));
        for eye in 0..2 {
            assert!(
                eyes.directions(eye)
                    .all(|ray| close(length(ray), 1.0, 1e-12))
            );
        }
        // Eyes of another animal: any ommatidia can be given.
        let small = Eyes::new(EyeShape::default(), &[(18, 19)], &[(18, 19), (19, 19)]);
        assert_eq!((small.count(0), small.count(1)), (1, 2));
    }

    #[test]
    fn a_turning_drum_and_a_turning_head_give_opposite_motion() {
        let eyes = Eyes::default();
        // The drum turns to the left (anticlockwise from above) at 1 rad/s: on
        // the left the image moves front to back, on the right back to front.
        let drum = Drum {
            radius: 50.0,
            turn: 1.0,
            ball: None,
        };
        let view = eyes.look(&drum, &still());
        assert!(close(view.flow[0].yaw, 1.0, 1e-9), "{:?}", view.flow[0]);
        assert!(close(view.flow[1].yaw, -1.0, 1e-9));
        // One eye cannot tell a turn from moving forwards: both give it front to
        // back motion. The two eyes together can, since a turn gives them
        // opposite signs.
        assert!(view.flow[0].forward > 0.1);
        // (Nearly opposite: the two eyes do not have quite the same ommatidia.)
        assert!(close(view.flow[0].forward, -view.flow[1].forward, 0.03));
        assert!(view.flow[0].lift.abs() < 1e-9);
        assert!(close(view.mean[0], 0.5, 1e-12));
        assert_eq!(view.light[0].len(), eyes.count(0));

        // A head that turns left at the same rate in a still drum sees the
        // reverse, and a head that turns with the drum sees no motion.
        let fixed = Drum {
            radius: 50.0,
            turn: 0.0,
            ball: None,
        };
        let mut pose = still();
        pose.spin = [0.0, 0.0, 1.0];
        let view = eyes.look(&fixed, &pose);
        assert!(close(view.flow[0].yaw, -1.0, 1e-9) && close(view.flow[1].yaw, 1.0, 1e-9));
        let view = eyes.look(&drum, &pose);
        assert!(view.flow[0].yaw.abs() < 1e-9 && view.flow[1].yaw.abs() < 1e-9);
    }

    #[test]
    fn moving_forwards_gives_expansion_on_both_eyes() {
        let eyes = Eyes::default();
        let fixed = Drum {
            radius: 50.0,
            turn: 0.0,
            ball: None,
        };
        let mut pose = still();
        pose.velocity = [25.0, 0.0, 0.0];
        let view = eyes.look(&fixed, &pose);
        // Speed over distance: 25 mm/s past a wall 50 mm away.
        assert!(close(view.flow[0].forward, 0.5, 1e-9), "{:?}", view.flow[0]);
        assert!(close(view.flow[1].forward, 0.5, 1e-9));
        // Front to back on both sides.
        assert!(view.flow[0].yaw > 0.1 && close(view.flow[0].yaw, view.flow[1].yaw, 0.03));
        // Rising gives lift, and the image moves down.
        pose.velocity = [0.0, 0.0, 25.0];
        let view = eyes.look(&fixed, &pose);
        assert!(close(view.flow[0].lift, 0.5, 1e-9) && view.flow[0].pitch < -0.1);
        // A wall of one even colour gives none.
        struct Blank;
        impl Scene for Blank {
            fn cast(&self, _origin: Vector, _direction: Vector) -> Option<Hit> {
                None
            }
            fn sky(&self, _direction: Vector) -> f64 {
                0.8
            }
            fn blobs(&self) -> Vec<Blob> {
                Vec::new()
            }
        }
        let view = eyes.look(&Blank, &pose);
        assert_eq!(view.flow[0], Flow::default());
        assert!(close(view.mean[1], 0.8, 1e-12));
    }

    #[test]
    fn an_approaching_ball_looms_on_the_eye_that_sees_it() {
        let eyes = Eyes::default();
        // A ball of radius 5 mm, 50 mm off to the left, coming at 100 mm/s.
        let mut drum = Drum {
            radius: 500.0,
            turn: 0.0,
            ball: Some(Blob {
                centre: [0.0, 50.0, 0.0],
                radius: 5.0,
                velocity: [0.0, -100.0, 0.0],
            }),
        };
        let view = eyes.look(&drum, &still());
        let loom = view.loom[0].expect("the left eye sees it");
        assert!(view.loom[1].is_none(), "it is out of the right eye's field");
        assert!(close(loom.size, 2.0 * (0.1_f64).asin(), 1e-12));
        // d(size)/dt = 2 r v / (d sqrt(d^2 - r^2)).
        assert!(close(
            loom.expansion,
            1000.0 / (50.0 * 2475.0_f64.sqrt()),
            1e-9
        ));
        assert!(close(loom.azimuth, std::f64::consts::FRAC_PI_2, 1e-9) && loom.elevation == 0.0);
        // It darkens the ommatidia it covers.
        assert!(view.mean[0] < 0.5 && close(view.mean[1], 0.5, 1e-12));
        // Coming straight on, its centre does not move across the eye, so it is
        // a loom and not a moving target.
        assert!(view.target[0].is_none());

        // Going away it does not loom. Passing by, it is a small moving target.
        drum.ball.as_mut().unwrap().velocity = [0.0, 100.0, 0.0];
        assert!(eyes.look(&drum, &still()).loom[0].is_none());
        drum.ball.as_mut().unwrap().velocity = [100.0, 0.0, 0.0];
        let view = eyes.look(&drum, &still());
        let target = view.target[0].expect("a small object moving across the eye");
        assert!(close(target.speed, 2.0, 1e-9) && target.blob == 0);

        // Straight ahead, both eyes see it.
        drum.ball = Some(Blob {
            centre: [50.0, 0.0, 0.0],
            radius: 5.0,
            velocity: [-100.0, 0.0, 0.0],
        });
        let view = eyes.look(&drum, &still());
        assert!(view.loom[0].is_some() && view.loom[1].is_some());
        // Behind the head, neither does.
        drum.ball.as_mut().unwrap().centre = [-50.0, 0.0, 0.0];
        drum.ball.as_mut().unwrap().velocity = [100.0, 0.0, 0.0];
        let view = eyes.look(&drum, &still());
        assert!(view.loom[0].is_none() && view.loom[1].is_none());
    }

    #[test]
    fn a_rotation_puts_the_head_where_the_body_says() {
        // Facing north, the head's forward is the world's y and its left is -x.
        let facing = rotation(std::f64::consts::FRAC_PI_2, 0.0, 0.0);
        assert!(close(facing[0][1], 1.0, 1e-12) && close(facing[1][0], -1.0, 1e-12));
        // Nose down, forward points below the horizon; left side down, left does.
        assert!(rotation(0.0, 0.3, 0.0)[0][2] < 0.0);
        assert!(rotation(0.0, 0.0, 0.3)[1][2] < 0.0);
        let turned = rotation(0.4, 0.2, -0.3);
        let there = to_world(&turned, [0.2, -0.5, 0.7]);
        let back = to_head(&turned, there);
        assert!(close(back[0], 0.2, 1e-12) && close(back[1], -0.5, 1e-12));
        assert!(close(dot(turned[0], turned[1]), 0.0, 1e-12));
        assert!(close(length(cross(turned[0], turned[1])), 1.0, 1e-12));
    }

    #[test]
    fn measured_eyes_and_acceptance_blur_behave_physically() {
        let measured = Eyes::measured();
        assert_eq!((measured.count(0), measured.count(1)), (880, 892));
        assert_eq!(
            measured,
            Eyes::from_optics(EyeOptics {
                geometry: EyeGeometry::Measured,
                acceptance_deg: 0.0,
            })
        );
        // Uniform luminance is preserved exactly by the 7-ray Gaussian quadrature.
        let drum = Drum {
            radius: 100.0,
            turn: 0.0,
            ball: None,
        };
        let blurred = Eyes::from_optics(EyeOptics {
            geometry: EyeGeometry::Measured,
            acceptance_deg: 5.7,
        });
        let v_pin = measured.look(&drum, &still());
        let v_blur = blurred.look(&drum, &still());
        assert!(close(v_pin.mean[0], 0.5, 1e-12));
        assert!(close(v_blur.mean[0], 0.5, 1e-12));
        assert!(close(v_blur.mean[1], 0.5, 1e-12));

        // Across a sharp vertical step edge (luminance 1 for y > 0, 0 for y <= 0),
        // pinhole rays are strictly binary {0, 1}, while 5.7 deg Gaussian blur
        // produces intermediate values on ommatidia near the boundary.
        struct StepEdge;
        impl Scene for StepEdge {
            fn cast(&self, _origin: Vector, direction: Vector) -> Option<Hit> {
                Some(Hit {
                    distance: 10.0,
                    luminance: if direction[1] > 0.0 { 1.0 } else { 0.0 },
                    velocity: [0.0; 3],
                    textured: true,
                    blob: None,
                })
            }
            fn sky(&self, _direction: Vector) -> f64 {
                0.0
            }
            fn blobs(&self) -> Vec<Blob> {
                Vec::new()
            }
        }
        let edge_pin = measured.look(&StepEdge, &still());
        let edge_blur = blurred.look(&StepEdge, &still());
        assert!(edge_pin.light[0].iter().all(|&v| v == 0.0 || v == 1.0));
        let intermediate = edge_blur.light[0]
            .iter()
            .filter(|&&v| v > 0.0 && v < 1.0)
            .count();
        assert!(
            intermediate > 0,
            "Gaussian acceptance blur must soften a sharp edge"
        );
    }
}
