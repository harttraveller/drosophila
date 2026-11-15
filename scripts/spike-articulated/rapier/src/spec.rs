//! The test fly of `../spec.json`, read as written, and its kinematics in f64.
//!
//! Nothing in this file touches Rapier: `leg_points` is the protocol's formula, used to place
//! the bodies and, separately, to check what Rapier's own forward kinematics gives.
use serde_json::Value;

pub struct LegSpec {
    pub name: String,
    pub hip: [f64; 3],
    pub azimuth: f64,
    pub side: f64,
    pub gait_offset: f64,
}

pub struct Spec {
    pub gravity: [f64; 3],
    pub body_mass: f64,
    pub body_inertia: [f64; 3],
    pub belly: Vec<([f64; 3], f64)>,
    pub legs: Vec<LegSpec>,
    pub seg_radius: f64,
    /// coxa, femur, tibia
    pub seg_len: [f64; 3],
    pub seg_mass: [f64; 3],
    pub foot_radius: f64,
    pub friction: f64,
    /// protract, lift, flex
    pub low: [f64; 3],
    pub high: [f64; 3],
    pub stand: [f64; 3],
    pub kp: f64,
    pub kd: f64,
    pub torque_limit: f64,
    pub drop: f64,
    pub gait_frequency: f64,
    pub stance_fraction: f64,
    pub protract_amplitude: f64,
    pub lift_amplitude: f64,
    pub starts_at: f64,
    pub ramp: f64,
    pub steps: Vec<f64>,
    pub stand_seconds: f64,
    pub step_seconds: f64,
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

impl Spec {
    pub fn load(path: &std::path::Path) -> Spec {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let j: Value = serde_json::from_str(&text).expect("spec.json");
        let seg = &j["segments"];
        let joints = &j["joints"];
        let gait = &j["gait"];
        let per_joint = |key: &str| [f(&joints["protract"][key]), f(&joints["lift"][key]), f(&joints["flex"][key])];
        let per_seg = |key: &str| [f(&seg["coxa"][key]), f(&seg["femur"][key]), f(&seg["tibia"][key])];
        Spec {
            gravity: v3(&j["gravity"]),
            body_mass: f(&j["body"]["mass"]),
            body_inertia: v3(&j["body"]["inertia_diagonal"]),
            belly: j["body"]["belly_spheres"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| (v3(&s["at"]), f(&s["radius"])))
                .collect(),
            legs: j["legs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| {
                    let name = l["name"].as_str().unwrap().to_string();
                    LegSpec {
                        gait_offset: f(&gait["offsets"][&name]),
                        name,
                        hip: v3(&l["hip"]),
                        azimuth: f(&l["azimuth"]),
                        side: f(&l["side"]),
                    }
                })
                .collect(),
            seg_radius: f(&seg["radius"]),
            seg_len: per_seg("length"),
            seg_mass: per_seg("mass"),
            foot_radius: f(&j["foot"]["radius"]),
            friction: f(&j["foot"]["friction"]),
            low: per_joint("low"),
            high: per_joint("high"),
            stand: per_joint("stand"),
            kp: f(&j["servo"]["kp"]),
            kd: f(&j["servo"]["kd"]),
            torque_limit: f(&j["servo"]["torque_limit"]),
            drop: f(&j["start"]["drop"]),
            gait_frequency: f(&gait["frequency"]),
            stance_fraction: f(&gait["stance_fraction"]),
            protract_amplitude: f(&gait["protract_amplitude"]),
            lift_amplitude: f(&gait["lift_amplitude"]),
            starts_at: f(&gait["starts_at"]),
            ramp: f(&gait["ramp"]),
            steps: j["steps"].as_array().unwrap().iter().map(f).collect(),
            stand_seconds: f(&j["tests"]["stand_seconds"]),
            step_seconds: f(&j["tests"]["step_seconds"]),
        }
    }

    pub fn total_mass(&self) -> f64 {
        self.body_mass + 6.0 * self.seg_mass.iter().sum::<f64>()
    }

    /// The protocol's leg, in the body frame: hip, far end of the coxa, of the femur and of
    /// the tibia (the foot's centre), for joint angles `q` = (protract, lift, flex).
    pub fn leg_points(&self, leg: usize, q: [f64; 3]) -> [[f64; 3]; 4] {
        let l = &self.legs[leg];
        let az = l.azimuth - l.side * q[0];
        let o = [az.cos(), az.sin(), 0.0];
        let along = |e: f64| [o[0] * e.cos(), o[1] * e.cos(), e.sin()];
        let add = |p: [f64; 3], d: [f64; 3], len: f64| [p[0] + len * d[0], p[1] + len * d[1], p[2] + len * d[2]];
        let p0 = l.hip;
        let p1 = add(p0, o, self.seg_len[0]);
        let p2 = add(p1, along(q[1]), self.seg_len[1]);
        let p3 = add(p2, along(q[1] - q[2]), self.seg_len[2]);
        [p0, p1, p2, p3]
    }

    /// Height of the body's centre above the ground with every joint at `stand` and the feet
    /// just touching (the protocol rounds this to 0.870).
    pub fn stand_height(&self) -> f64 {
        let p = self.leg_points(0, self.stand);
        -p[3][2] + self.foot_radius
    }

    /// The servo targets at time `t` of the step test: `stand` before `starts_at`, the tripod
    /// gait after it. Exactly the protocol's formulas.
    pub fn gait_targets(&self, t: f64) -> [[f64; 3]; 6] {
        let mut out = [self.stand; 6];
        if t < self.starts_at {
            return out;
        }
        let ramp = ((t - self.starts_at) / self.ramp).min(1.0);
        let a = self.protract_amplitude * ramp;
        let h = self.lift_amplitude * ramp;
        for (i, leg) in self.legs.iter().enumerate() {
            let x = self.gait_frequency * (t - self.starts_at) + leg.gait_offset;
            let p = x - x.floor();
            if p < self.stance_fraction {
                out[i][0] = a * (1.0 - 2.0 * p / self.stance_fraction);
            } else {
                let u = (p - self.stance_fraction) / (1.0 - self.stance_fraction);
                out[i][0] = a * (2.0 * u - 1.0);
                out[i][1] = self.stand[1] + h * (std::f64::consts::PI * u).sin();
            }
        }
        out
    }

    /// True while leg `leg` is commanded to be in stance at time `t` (gait running).
    pub fn in_stance(&self, leg: usize, t: f64) -> bool {
        let x = self.gait_frequency * (t - self.starts_at) + self.legs[leg].gait_offset;
        x - x.floor() < self.stance_fraction
    }
}
