// SPDX-License-Identifier: MIT OR Apache-2.0
// kımıltı (kimilti) — Copyright (C) 2026 Kaan (github.com/cykaan)
//! Small vector, quaternion and matrix helpers (f64, column vectors, glTF conventions).

pub type V3 = [f64; 3];
/// Quaternion as glTF stores it: [x, y, z, w].
pub type Q = [f64; 4];
/// Column-major 4x4 matrix, as glTF stores it.
pub type M4 = [f64; 16];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn mul(a: V3, b: V3) -> V3 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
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
pub fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
pub fn norm(a: V3) -> V3 {
    let l = len(a);
    if l > 0.0 {
        scale(a, 1.0 / l)
    } else {
        a
    }
}
pub fn lerp(a: V3, b: V3, t: f64) -> V3 {
    add(a, scale(sub(b, a), t))
}

pub const QI: Q = [0.0, 0.0, 0.0, 1.0];

/// Rotation of `deg` degrees about `axis` (right-handed).
pub fn q_axis_angle(axis: V3, deg: f64) -> Q {
    let a = norm(axis);
    let h = deg.to_radians() * 0.5;
    let s = h.sin();
    [a[0] * s, a[1] * s, a[2] * s, h.cos()]
}
pub fn q_mul(a: Q, b: Q) -> Q {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
pub fn q_rot(q: Q, v: V3) -> V3 {
    let u = [q[0], q[1], q[2]];
    let t = scale(cross(u, v), 2.0);
    add(add(v, scale(t, q[3])), cross(u, t))
}
/// From `a` to `b` the short way, `t` (0..1) of the way.
/// Angle between two turns, in degrees.
pub fn q_angle(a: Q, b: Q) -> f64 {
    let [x, y, z, _] = q_mul([-a[0], -a[1], -a[2], a[3]], b);
    2.0 * len([x, y, z]).min(1.0).asin().to_degrees()
}
pub fn q_lerp(a: Q, b: Q, t: f64) -> Q {
    let near = (0..4).map(|k| a[k] * b[k]).sum::<f64>();
    let s = if near < 0.0 { -t } else { t };
    q_norm(std::array::from_fn(|k| a[k] * (1.0 - t) + b[k] * s))
}

pub fn q_norm(q: Q) -> Q {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 0.0 {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    } else {
        QI
    }
}

pub const M_ID: M4 = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// T * R * S, the glTF node transform.
pub fn m_trs(t: V3, r: Q, s: V3) -> M4 {
    let [x, y, z, w] = q_norm(r);
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz, wx, wy, wz) = (x * y, x * z, y * z, w * x, w * y, w * z);
    [
        (1.0 - 2.0 * (yy + zz)) * s[0],
        2.0 * (xy + wz) * s[0],
        2.0 * (xz - wy) * s[0],
        0.0,
        2.0 * (xy - wz) * s[1],
        (1.0 - 2.0 * (xx + zz)) * s[1],
        2.0 * (yz + wx) * s[1],
        0.0,
        2.0 * (xz + wy) * s[2],
        2.0 * (yz - wx) * s[2],
        (1.0 - 2.0 * (xx + yy)) * s[2],
        0.0,
        t[0],
        t[1],
        t[2],
        1.0,
    ]
}
pub fn m_mul(a: &M4, b: &M4) -> M4 {
    let mut o = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            o[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    o
}
pub fn m_point(m: &M4, p: V3) -> V3 {
    [
        m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
        m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
        m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14],
    ]
}
pub fn m_dir(m: &M4, d: V3) -> V3 {
    [
        m[0] * d[0] + m[4] * d[1] + m[8] * d[2],
        m[1] * d[0] + m[5] * d[1] + m[9] * d[2],
        m[2] * d[0] + m[6] * d[1] + m[10] * d[2],
    ]
}

/// Split a matrix without shear into translation, rotation and scale.
pub fn m_decompose(m: &M4) -> (V3, Q, V3) {
    let t = [m[12], m[13], m[14]];
    let c0 = [m[0], m[1], m[2]];
    let c1 = [m[4], m[5], m[6]];
    let c2 = [m[8], m[9], m[10]];
    let mut s = [len(c0), len(c1), len(c2)];
    if dot(cross(c0, c1), c2) < 0.0 {
        s[0] = -s[0];
    }
    let inv = |v: V3, k: f64| {
        if k.abs() > 1e-12 {
            scale(v, 1.0 / k)
        } else {
            v
        }
    };
    let (r0, r1, r2) = (inv(c0, s[0]), inv(c1, s[1]), inv(c2, s[2]));
    // Rotation matrix (columns r0 r1 r2) to quaternion.
    let (m00, m11, m22) = (r0[0], r1[1], r2[2]);
    let tr = m00 + m11 + m22;
    let q = if tr > 0.0 {
        let k = (tr + 1.0).sqrt() * 2.0;
        [
            (r1[2] - r2[1]) / k,
            (r2[0] - r0[2]) / k,
            (r0[1] - r1[0]) / k,
            0.25 * k,
        ]
    } else if m00 > m11 && m00 > m22 {
        let k = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [
            0.25 * k,
            (r1[0] + r0[1]) / k,
            (r2[0] + r0[2]) / k,
            (r1[2] - r2[1]) / k,
        ]
    } else if m11 > m22 {
        let k = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [
            (r1[0] + r0[1]) / k,
            0.25 * k,
            (r2[1] + r1[2]) / k,
            (r2[0] - r0[2]) / k,
        ]
    } else {
        let k = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [
            (r2[0] + r0[2]) / k,
            (r2[1] + r1[2]) / k,
            0.25 * k,
            (r0[1] - r1[0]) / k,
        ]
    };
    (t, q_norm(q), s)
}

/// Inverse of an affine matrix (last row 0 0 0 1); `None` when it is singular.
pub fn m_inverse(m: &M4) -> Option<M4> {
    let a = |r: usize, c: usize| m[c * 4 + r];
    let det = a(0, 0) * (a(1, 1) * a(2, 2) - a(1, 2) * a(2, 1))
        - a(0, 1) * (a(1, 0) * a(2, 2) - a(1, 2) * a(2, 0))
        + a(0, 2) * (a(1, 0) * a(2, 1) - a(1, 1) * a(2, 0));
    if det.abs() < 1e-15 || !det.is_finite() {
        return None;
    }
    let inv_det = 1.0 / det;
    let i: [[f64; 3]; 3] = std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            let (r1, r2) = ((c + 1) % 3, (c + 2) % 3);
            let (c1, c2) = ((r + 1) % 3, (r + 2) % 3);
            (a(r1, c1) * a(r2, c2) - a(r1, c2) * a(r2, c1)) * inv_det
        })
    });
    let t = [m[12], m[13], m[14]];
    let mut o = M_ID;
    for (r, row) in i.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            o[c * 4 + r] = *v;
        }
        o[12 + r] = -(row[0] * t[0] + row[1] * t[1] + row[2] * t[2]);
    }
    Some(o)
}
