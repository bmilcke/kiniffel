use macroquad::prelude::*;
use std::f32::consts::PI;
use std::sync::OnceLock;

pub const ROLL_DURATION: f32 = 0.62;
pub const HOLD_LERP_SPEED: f32 = 10.5;
pub const DIE_CORNER_RADIUS: f32 = 0.24;

#[derive(Debug, Clone)]
pub struct DieVisual {
    pub value: u8,
    pub held: bool,
    /// 0.0 = in roll arena, 1.0 = seated in the "Behalten" rail
    pub hold_lerp: f32,
    /// Animation progress 0.0..=1.0 (1.0 = resting)
    pub roll_t: f32,
    pub is_rolling: bool,
    /// Starting orientation when a roll begins
    pub start_rot: Quat,
    /// Final resting orientation showing `value` on top
    pub end_rot: Quat,
    /// Extra tumble rotations during roll (radians around X, Y, Z)
    pub spin_euler: Vec3,
    /// Random slight lateral scatter during roll
    pub scatter_start: Vec2,
    /// Subtle resting tilt so each die feels hand-tossed
    pub rest_yaw: f32,
    pub rest_pitch: f32,
    /// Screen bounding box from last draw (for mouse hit-testing)
    pub last_rect: Rect,
}

impl DieVisual {
    pub fn new(index: usize, initial_value: u8) -> Self {
        let rest_yaw = ((index as f32) - 2.0) * 0.11 + if index % 2 == 0 { 0.10 } else { -0.10 };
        let rest_pitch = 0.25 + ((index % 2) as f32) * 0.04;
        let end_rot = target_rot_for_value(initial_value, rest_yaw, rest_pitch);
        Self {
            value: initial_value,
            held: false,
            hold_lerp: 0.0,
            roll_t: 1.0,
            is_rolling: false,
            start_rot: end_rot,
            end_rot,
            spin_euler: Vec3::ZERO,
            scatter_start: Vec2::ZERO,
            rest_yaw,
            rest_pitch,
            last_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
        }
    }

    pub fn trigger_roll(&mut self, new_value: u8, index: usize, rng_seed: u64) {
        self.value = new_value;
        self.start_rot = self.current_rot();
        let h1 = hash_f32(rng_seed ^ ((index as u64).wrapping_mul(0x9E37_79B9)));
        let h2 = hash_f32(rng_seed.wrapping_mul(31) ^ ((index as u64).wrapping_mul(0xBF58_476D)));
        let h3 = hash_f32(rng_seed.wrapping_mul(127) ^ ((index as u64).wrapping_mul(0x94D0_49BB)));

        self.rest_yaw = (h1 - 0.5) * 0.34 + if h1 > 0.5 { 0.08 } else { -0.08 };
        self.rest_pitch = 0.24 + (h2 - 0.5) * 0.10;
        self.end_rot = target_rot_for_value(new_value, self.rest_yaw, self.rest_pitch);

        // Full multi-axis tumble (2 to 4 half-turns plus extra twist)
        let sx = (2.0 + (h1 * 2.0).floor()) * PI * if h2 > 0.5 { 1.0 } else { -1.0 };
        let sy = (2.0 + (h2 * 2.0).floor()) * PI * if h3 > 0.5 { 1.0 } else { -1.0 };
        let sz = (1.0 + (h3 * 2.0).floor()) * PI * if h1 > 0.5 { 1.0 } else { -1.0 };
        self.spin_euler = vec3(sx, sy, sz);

        self.scatter_start = vec2((h1 - 0.5) * 84.0, -70.0 - h2 * 55.0);
        self.roll_t = 0.0;
        self.is_rolling = true;
    }

    pub fn update(&mut self, dt: f32) {
        let target_hold = if self.held { 1.0 } else { 0.0 };
        let diff = target_hold - self.hold_lerp;
        self.hold_lerp += diff * (dt * HOLD_LERP_SPEED).min(1.0);
        if (self.hold_lerp - target_hold).abs() < 0.002 {
            self.hold_lerp = target_hold;
        }

        if self.is_rolling {
            self.roll_t += dt / ROLL_DURATION;
            if self.roll_t >= 1.0 {
                self.roll_t = 1.0;
                self.is_rolling = false;
            }
        }
    }

    pub fn current_rot(&self) -> Quat {
        if !self.is_rolling {
            return self.end_rot;
        }
        let t = self.roll_t.clamp(0.0, 1.0);
        // Smooth ease-out for spin decay so the die visibly settles onto its final face
        let ease = 1.0 - (1.0 - t).powi(3);
        let remaining = 1.0 - ease;
        let spin = Quat::from_euler(
            EulerRot::XYZ,
            self.spin_euler.x * remaining,
            self.spin_euler.y * remaining,
            self.spin_euler.z * remaining,
        );
        self.end_rot * spin
    }

    /// Parabolic bounce height in world units (0.0 on felt, up to ~2.1 at peak toss).
    pub fn bounce_height(&self) -> f32 {
        if !self.is_rolling {
            return 0.0;
        }
        let t = self.roll_t.clamp(0.0, 1.0);
        if t < 0.58 {
            let u = t / 0.58;
            4.0 * u * (1.0 - u) * 2.15
        } else if t < 0.84 {
            let u = (t - 0.58) / 0.26;
            4.0 * u * (1.0 - u) * 0.72
        } else {
            let u = (t - 0.84) / 0.16;
            4.0 * u * (1.0 - u) * 0.16
        }
    }
}

fn hash_f32(mut x: u64) -> f32 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    x ^= x >> 31;
    ((x >> 40) as f32) / ((1u64 << 24) as f32)
}

/// Base orientation that puts `value` (1..=6) facing +Z (toward the viewer),
/// then applies a natural overhead viewing tilt so side faces show 3D depth.
pub fn target_rot_for_value(value: u8, rest_yaw: f32, rest_pitch: f32) -> Quat {
    // Face mapping on the unit cube:
    // +Z = 1, -Z = 6, +Y = 2, -Y = 5, +X = 3, -X = 4
    let face_to_top = match value {
        1 => Quat::IDENTITY,
        6 => Quat::from_rotation_x(PI),
        2 => Quat::from_rotation_x(PI * 0.5),
        5 => Quat::from_rotation_x(-PI * 0.5),
        3 => Quat::from_rotation_y(-PI * 0.5),
        4 => Quat::from_rotation_y(PI * 0.5),
        _ => Quat::IDENTITY,
    };
    let tilt = Quat::from_euler(EulerRot::YXZ, rest_yaw, rest_pitch, rest_yaw * 0.45);
    tilt * face_to_top
}

struct CubeFace {
    value: u8,
    normal: Vec3,
    u: Vec3,
    v: Vec3,
}

const CUBE_FACES: [CubeFace; 6] = [
    // +Z: 1
    CubeFace {
        value: 1,
        normal: Vec3::new(0.0, 0.0, 1.0),
        u: Vec3::new(1.0, 0.0, 0.0),
        v: Vec3::new(0.0, 1.0, 0.0),
    },
    // -Z: 6
    CubeFace {
        value: 6,
        normal: Vec3::new(0.0, 0.0, -1.0),
        u: Vec3::new(-1.0, 0.0, 0.0),
        v: Vec3::new(0.0, 1.0, 0.0),
    },
    // +Y: 2
    CubeFace {
        value: 2,
        normal: Vec3::new(0.0, 1.0, 0.0),
        u: Vec3::new(1.0, 0.0, 0.0),
        v: Vec3::new(0.0, 0.0, -1.0),
    },
    // -Y: 5
    CubeFace {
        value: 5,
        normal: Vec3::new(0.0, -1.0, 0.0),
        u: Vec3::new(1.0, 0.0, 0.0),
        v: Vec3::new(0.0, 0.0, 1.0),
    },
    // +X: 3
    CubeFace {
        value: 3,
        normal: Vec3::new(1.0, 0.0, 0.0),
        u: Vec3::new(0.0, 0.0, -1.0),
        v: Vec3::new(0.0, 1.0, 0.0),
    },
    // -X: 4
    CubeFace {
        value: 4,
        normal: Vec3::new(-1.0, 0.0, 0.0),
        u: Vec3::new(0.0, 0.0, 1.0),
        v: Vec3::new(0.0, 1.0, 0.0),
    },
];

struct RoundedQuad {
    verts: [Vec3; 4],
    center: Vec3,
    normal: Vec3,
    is_flat: bool,
}

fn project_to_rounded_cube(q: Vec3, radius: f32) -> (Vec3, Vec3) {
    let s = 1.0 - radius;
    let clamped = vec3(q.x.clamp(-s, s), q.y.clamp(-s, s), q.z.clamp(-s, s));
    let diff = q - clamped;
    let normal = diff.normalize();
    let pos = clamped + normal * radius;
    (pos, normal)
}

fn build_rounded_cube_mesh() -> Vec<RoundedQuad> {
    let r = DIE_CORNER_RADIUS;
    let s = 1.0 - r;
    // Equal-angle bevel sampling along 0°, 15°, 30°, 45° for smooth spherical corners & cylindrical edges
    let t1 = s + r * (PI / 12.0).tan();
    let t2 = s + r * (PI / 6.0).tan();
    let grid = [-1.0, -t2, -t1, -s, 0.0, s, t1, t2, 1.0];
    let n = grid.len() - 1;

    let mut quads = Vec::with_capacity(6 * n * n);
    for face in &CUBE_FACES {
        for j in 0..n {
            for i in 0..n {
                let u0 = grid[i];
                let u1 = grid[i + 1];
                let v0 = grid[j];
                let v1 = grid[j + 1];

                let (p00, n00) =
                    project_to_rounded_cube(face.normal + face.u * u0 + face.v * v0, r);
                let (p10, n10) =
                    project_to_rounded_cube(face.normal + face.u * u1 + face.v * v0, r);
                let (p11, n11) =
                    project_to_rounded_cube(face.normal + face.u * u1 + face.v * v1, r);
                let (p01, n01) =
                    project_to_rounded_cube(face.normal + face.u * u0 + face.v * v1, r);

                let center = (p00 + p10 + p11 + p01) * 0.25;
                let normal = (n00 + n10 + n11 + n01).normalize();
                let is_flat =
                    u0 >= -s - 1e-4 && u1 <= s + 1e-4 && v0 >= -s - 1e-4 && v1 <= s + 1e-4;

                quads.push(RoundedQuad {
                    verts: [p00, p10, p11, p01],
                    center,
                    normal,
                    is_flat,
                });
            }
        }
    }
    quads
}

fn rounded_cube_mesh() -> &'static [RoundedQuad] {
    static MESH: OnceLock<Vec<RoundedQuad>> = OnceLock::new();
    MESH.get_or_init(build_rounded_cube_mesh)
}

fn pip_offsets(value: u8) -> &'static [(f32, f32)] {
    const D: f32 = 0.45;
    match value {
        1 => &[(0.0, 0.0)],
        2 => &[(-D, -D), (D, D)],
        3 => &[(-D, -D), (0.0, 0.0), (D, D)],
        4 => &[(-D, -D), (D, -D), (-D, D), (D, D)],
        5 => &[(-D, -D), (D, -D), (0.0, 0.0), (-D, D), (D, D)],
        6 => &[(-D, -D), (D, -D), (-D, 0.0), (D, 0.0), (-D, D), (D, D)],
        _ => &[],
    }
}

/// Draw a single 3D-projected rounded cube die centered at `center` with visual half-size `half_px`.
pub fn draw_die_3d(
    center: Vec2,
    half_px: f32,
    rot: Quat,
    lift: f32,
    held: bool,
    hovered: bool,
    can_interact: bool,
    dimmed: bool,
) -> Rect {
    // Ground shadow on the green felt
    let shadow_offset = vec2(6.0 + lift * 10.0, 10.0 + lift * 14.0);
    let shadow_scale = 1.0 + lift * 0.14;
    let shadow_alpha = (0.34 - lift * 0.09).clamp(0.10, 0.34);
    draw_ellipse(
        center.x + shadow_offset.x,
        center.y + shadow_offset.y,
        half_px * 1.10 * shadow_scale,
        half_px * 0.86 * shadow_scale,
        0.0,
        Color::new(0.02, 0.08, 0.05, shadow_alpha),
    );

    // Subtle glowing selection halo when held or hovered
    if held {
        draw_circle(
            center.x,
            center.y,
            half_px * 1.36,
            Color::new(0.96, 0.78, 0.24, 0.22),
        );
    } else if hovered && can_interact {
        draw_circle(
            center.x,
            center.y,
            half_px * 1.30,
            Color::new(1.0, 1.0, 1.0, 0.14),
        );
    }

    // Perspective projection helper
    let cam_dist = 5.4f32;
    let scale_boost = 1.0 + lift * 0.13;
    let draw_center = vec2(center.x, center.y - lift * 22.0);
    let proj_scale = half_px * 4.45 * scale_boost;

    let project = |p: Vec3| -> Vec2 {
        let z = (cam_dist - p.z).max(1.2);
        let f = proj_scale / z;
        vec2(draw_center.x + p.x * f, draw_center.y - p.y * f)
    };

    let light_dir = vec3(-0.38, 0.54, 0.75).normalize();
    let fill_dir = vec3(0.42, -0.28, 0.52).normalize();
    let view_pos = vec3(0.0, 0.0, cam_dist);

    // Transform & collect front-facing quads of the rounded 3D cube
    let mesh = rounded_cube_mesh();
    let mut visible_quads: Vec<(f32, [Vec2; 4], Color)> = Vec::with_capacity(220);

    for quad in mesh {
        let w0 = rot * quad.verts[0];
        let w1 = rot * quad.verts[1];
        let w2 = rot * quad.verts[2];
        let w3 = rot * quad.verts[3];

        let s0 = project(w0);
        let s1 = project(w1);
        let s2 = project(w2);
        let s3 = project(w3);

        // Exact 2D projected winding test: front-facing quads have negative signed area
        // (because screen Y points downward while world +Y points upward).
        let area1 = (s1.x - s0.x) * (s2.y - s0.y) - (s1.y - s0.y) * (s2.x - s0.x);
        let area2 = (s2.x - s0.x) * (s3.y - s0.y) - (s2.y - s0.y) * (s3.x - s0.x);
        if area1 >= 0.0 && area2 >= 0.0 {
            continue;
        }

        let c_world = rot * quad.center;
        let n_world = (rot * quad.normal).normalize();
        let to_cam = (view_pos - c_world).normalize();
        let ndotv = n_world.dot(to_cam).clamp(0.0, 1.0);

        let diffuse = n_world.dot(light_dir).max(0.0);
        let fill = n_world.dot(fill_dir).max(0.0) * 0.12;
        let half_vec = (light_dir + to_cam).normalize();
        let spec_pow = if quad.is_flat { 18.0 } else { 22.0 };
        let spec_strength = if quad.is_flat { 0.05 } else { 0.22 };
        let spec = n_world.dot(half_vec).max(0.0).powf(spec_pow) * spec_strength;

        let shade = 0.68 + 0.30 * diffuse + fill;
        let mut r = (0.98 * shade + spec).min(1.0);
        let mut g = (0.96 * shade + spec).min(1.0);
        let mut b = (0.90 * shade + spec * 0.92).min(1.0);

        // Warm golden body tint & golden silhouette rim on held dice;
        // crisp natural contour shading on normal dice.
        if held {
            let rim = (1.0 - ndotv).powf(1.65) * 0.62;
            r = (r * 1.02 * (1.0 - rim) + 0.88 * rim).min(1.0);
            g = (g * 0.98 * (1.0 - rim) + 0.65 * rim).min(1.0);
            b = (b * 0.85 * (1.0 - rim) + 0.14 * rim).min(1.0);
        } else {
            let edge_shadow = 1.0 - (1.0 - ndotv).powf(2.6) * 0.28;
            r *= edge_shadow;
            g *= edge_shadow;
            b *= edge_shadow;
        }

        if hovered && can_interact && !held {
            r = (r + 0.04).min(1.0);
            g = (g + 0.04).min(1.0);
            b = (b + 0.03).min(1.0);
        }

        if dimmed {
            r *= 0.84;
            g *= 0.86;
            b *= 0.84;
        }

        visible_quads.push((c_world.z, [s0, s1, s2, s3], Color::new(r, g, b, 1.0)));
    }

    // Painter's sort back-to-front
    visible_quads.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    for (_cz, pts, col) in visible_quads {
        draw_triangle(pts[0], pts[1], pts[2], col);
        draw_triangle(pts[0], pts[2], pts[3], col);
    }

    // Draw projected circular pips on each visible flat face
    // All pips (1 through 6) share the exact same dark charcoal color and uniform radius.
    let pip_r = 0.155f32;
    let pip_color = Color::new(0.11, 0.12, 0.16, 1.0);

    for face in &CUBE_FACES {
        let n = rot * face.normal;
        let face_center = n;
        let to_cam = (view_pos - face_center).normalize();
        if n.dot(to_cam) <= 0.05 {
            continue;
        }

        let u = rot * face.u;
        let v = rot * face.v;
        let diffuse = n.dot(light_dir).clamp(0.0, 1.0);
        let pip_rim = Color::new(1.0, 0.99, 0.96, 0.36 * diffuse);

        for &(px, py) in pip_offsets(face.value) {
            let pc3 = n * 1.001 + u * px + v * py;
            let pc = project(pc3);

            // Subtle lower rim highlight for carved-pip depth
            let rim_p3 = pc3 + u * 0.022 - v * 0.026;
            let rim_center = project(rim_p3);
            draw_projected_disc(rim_center, rim_p3, u, v, pip_r * 1.04, &project, pip_rim);

            draw_projected_disc(pc, pc3, u, v, pip_r, &project, pip_color);
        }
    }

    Rect::new(
        draw_center.x - half_px * 1.25,
        draw_center.y - half_px * 1.25,
        half_px * 2.5,
        half_px * 2.5,
    )
}

fn draw_projected_disc<F: Fn(Vec3) -> Vec2>(
    center_2d: Vec2,
    center_3d: Vec3,
    u: Vec3,
    v: Vec3,
    radius: f32,
    project: &F,
    color: Color,
) {
    const SEGS: usize = 16;
    let mut pts = [Vec2::ZERO; SEGS];
    for (i, pt) in pts.iter_mut().enumerate() {
        let a = (i as f32) * (2.0 * PI / (SEGS as f32));
        let p3 = center_3d + u * (a.cos() * radius) + v * (a.sin() * radius);
        *pt = project(p3);
    }
    for i in 0..SEGS {
        let next = (i + 1) % SEGS;
        draw_triangle(center_2d, pts[i], pts[next], color);
    }
}
