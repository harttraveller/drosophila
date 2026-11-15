//! Three-vectors, rotations and Featherstone's spatial (six-dimensional)
//! vectors, as plain arrays.
//!
//! A spatial velocity is a body's turning rate followed by the velocity of
//! the point of the body at its frame's origin, both in the body's own frame.
//! A spatial force is a moment about that origin followed by a force.

// Matrix arithmetic written by index reads as the mathematics does.
#![allow(clippy::needless_range_loop)]

use super::exact::sin_cos;

pub type V3 = [f64; 3];
pub type M3 = [[f64; 3]; 3];
pub type V6 = [f64; 6];
pub type M6 = [[f64; 6]; 6];

pub const ID3: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `m v`.
pub fn mv(m: &M3, v: V3) -> V3 {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}

/// `m^T v`.
pub fn mtv(m: &M3, v: V3) -> V3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}

pub fn mm(a: &M3, b: &M3) -> M3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

pub fn transpose(a: &M3) -> M3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[j][i];
        }
    }
    out
}

/// The matrix that takes `b` to `a x b`.
pub fn skew(a: V3) -> M3 {
    [[0.0, -a[2], a[1]], [a[2], 0.0, -a[0]], [-a[1], a[0], 0.0]]
}

/// The rotation by `angle` about the unit vector `axis`.
pub fn rotation(axis: V3, angle: f64) -> M3 {
    let (s, c) = sin_cos(angle);
    let k = skew(axis);
    let kk = mm(&k, &k);
    let mut out = ID3;
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] += s * k[i][j] + (1.0 - c) * kk[i][j];
        }
    }
    out
}

/// A unit quaternion, scalar first, as a rotation matrix.
pub fn matrix_of(q: [f64; 4]) -> M3 {
    let [w, x, y, z] = q;
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - w * z),
            2.0 * (x * z + w * y),
        ],
        [
            2.0 * (x * y + w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - w * x),
        ],
        [
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

/// A quaternion turned by a rotation vector given in its own frame, and made
/// a unit again.
/// The unit quaternion, scalar first, of a rotation given as a matrix whose
/// columns are the turned axes. The inverse of [`matrix_of`], with the scalar
/// part not negative.
pub fn quaternion_of(m: &M3) -> [f64; 4] {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [
            s / 4.0,
            (m[2][1] - m[1][2]) / s,
            (m[0][2] - m[2][0]) / s,
            (m[1][0] - m[0][1]) / s,
        ]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [
            (m[2][1] - m[1][2]) / s,
            s / 4.0,
            (m[0][1] + m[1][0]) / s,
            (m[0][2] + m[2][0]) / s,
        ]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [
            (m[0][2] - m[2][0]) / s,
            (m[0][1] + m[1][0]) / s,
            s / 4.0,
            (m[1][2] + m[2][1]) / s,
        ]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [
            (m[1][0] - m[0][1]) / s,
            (m[0][2] + m[2][0]) / s,
            (m[1][2] + m[2][1]) / s,
            s / 4.0,
        ]
    };
    if q[0] < 0.0 { q.map(|part| -part) } else { q }
}

pub fn turned(q: [f64; 4], by: V3) -> [f64; 4] {
    let angle = dot(by, by).sqrt();
    if angle == 0.0 {
        return q;
    }
    let (s, c) = sin_cos(angle / 2.0);
    let [x, y, z] = scale(by, s / angle);
    let [a, b, d, e] = q;
    let out = [
        a * c - b * x - d * y - e * z,
        a * x + b * c + d * z - e * y,
        a * y - b * z + d * c + e * x,
        a * z + b * y - d * x + e * c,
    ];
    let size = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2] + out[3] * out[3]).sqrt();
    out.map(|part| part / size)
}

pub fn head(v: &V6) -> V3 {
    [v[0], v[1], v[2]]
}

pub fn tail(v: &V6) -> V3 {
    [v[3], v[4], v[5]]
}

pub fn join(a: V3, b: V3) -> V6 {
    [a[0], a[1], a[2], b[0], b[1], b[2]]
}

pub fn add6(a: &V6, b: &V6) -> V6 {
    let mut out = *a;
    for i in 0..6 {
        out[i] += b[i];
    }
    out
}

pub fn dot6(a: &V6, b: &V6) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] + a[4] * b[4] + a[5] * b[5]
}

pub fn m6v(m: &M6, v: &V6) -> V6 {
    let mut out = [0.0; 6];
    for i in 0..6 {
        out[i] = dot6(&m[i], v);
    }
    out
}

/// The cross product of two spatial velocities.
pub fn cross_motion(v: &V6, u: &V6) -> V6 {
    join(
        cross(head(v), head(u)),
        add(cross(head(v), tail(u)), cross(tail(v), head(u))),
    )
}

/// The cross product of a spatial velocity with a spatial force.
pub fn cross_force(v: &V6, f: &V6) -> V6 {
    join(
        add(cross(head(v), head(f)), cross(tail(v), tail(f))),
        cross(head(v), tail(f)),
    )
}

/// A change of coordinates from a parent's frame to a child's: the child's
/// axes as the rows of `e`, and the child's origin at `r` in the parent's
/// frame.
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub e: M3,
    pub r: V3,
}

impl Transform {
    /// A velocity in the parent's frame, in the child's.
    pub fn motion(&self, v: &V6) -> V6 {
        join(
            mv(&self.e, head(v)),
            mv(&self.e, sub(tail(v), cross(self.r, head(v)))),
        )
    }

    /// A force in the child's frame, in the parent's.
    pub fn force_back(&self, f: &V6) -> V6 {
        let linear = mtv(&self.e, tail(f));
        join(add(mtv(&self.e, head(f)), cross(self.r, linear)), linear)
    }

    /// An inertia in the child's frame, in the parent's: `x^T i x` for the
    /// six by six matrix `x` of this transform.
    pub fn inertia_back(&self, inertia: &M6) -> M6 {
        let er = mm(&self.e, &skew(self.r));
        let mut x = [[0.0; 6]; 6];
        for i in 0..3 {
            for j in 0..3 {
                x[i][j] = self.e[i][j];
                x[i + 3][j + 3] = self.e[i][j];
                x[i + 3][j] = -er[i][j];
            }
        }
        let mut ix = [[0.0; 6]; 6];
        for a in 0..6 {
            for b in 0..6 {
                for k in 0..6 {
                    ix[a][b] += inertia[a][k] * x[k][b];
                }
            }
        }
        let mut out = [[0.0; 6]; 6];
        for a in 0..6 {
            for b in 0..6 {
                for k in 0..6 {
                    out[a][b] += x[k][a] * ix[k][b];
                }
            }
        }
        out
    }
}

/// The spatial inertia of a body of mass `mass` whose centre is at `centre`
/// and whose rotational inertia about that centre is `about`.
pub fn spatial_inertia(mass: f64, centre: V3, about: &M3) -> M6 {
    let cx = skew(centre);
    let cxcxt = mm(&cx, &transpose(&cx));
    let mut out = [[0.0; 6]; 6];
    for a in 0..3 {
        for b in 0..3 {
            out[a][b] = about[a][b] + mass * cxcxt[a][b];
            out[a][b + 3] = mass * cx[a][b];
            out[a + 3][b] = -mass * cx[a][b];
        }
        out[a + 3][a + 3] = mass;
    }
    out
}

/// Solves `a x = b` for a six by six `a` by elimination with pivoting.
pub fn solve6(a: &M6, b: &V6) -> V6 {
    let mut m = *a;
    let mut x = *b;
    for i in 0..6 {
        let mut pivot = i;
        for row in i + 1..6 {
            if m[row][i].abs() > m[pivot][i].abs() {
                pivot = row;
            }
        }
        m.swap(i, pivot);
        x.swap(i, pivot);
        for row in i + 1..6 {
            let factor = m[row][i] / m[i][i];
            for column in i..6 {
                m[row][column] -= factor * m[i][column];
            }
            x[row] -= factor * x[i];
        }
    }
    for i in (0..6).rev() {
        for column in i + 1..6 {
            x[i] -= m[i][column] * x[column];
        }
        x[i] /= m[i][i];
    }
    x
}
