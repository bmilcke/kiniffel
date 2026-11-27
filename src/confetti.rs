use macroquad::prelude::*;
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy)]
enum ConfettiShape {
    Rect,
    Ribbon,
    Diamond,
    Circle,
}

#[derive(Debug, Clone)]
struct ConfettiPiece {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    w: f32,
    h: f32,
    rot: f32,
    rot_speed: f32,
    flip: f32,
    flip_speed: f32,
    sway_phase: f32,
    sway_freq: f32,
    sway_amp: f32,
    color: Color,
    shape: ConfettiShape,
    front_layer: bool,
    life: f32,
    max_life: f32,
}

const PALETTE: [Color; 9] = [
    Color::new(0.98, 0.80, 0.18, 1.0), // Rich Gold
    Color::new(0.92, 0.28, 0.30, 1.0), // Festive Red
    Color::new(0.18, 0.72, 0.44, 1.0), // Emerald Green
    Color::new(0.22, 0.60, 0.96, 1.0), // Bright Royal Blue
    Color::new(0.98, 0.52, 0.18, 1.0), // Tangerine
    Color::new(0.72, 0.42, 0.94, 1.0), // Lavender Violet
    Color::new(0.98, 0.44, 0.68, 1.0), // Rose Pink
    Color::new(0.24, 0.84, 0.82, 1.0), // Turquoise
    Color::new(0.99, 0.96, 0.86, 1.0), // Warm Ivory Sparkle
];

pub struct ConfettiSystem {
    pieces: Vec<ConfettiPiece>,
    active: bool,
    elapsed: f32,
    second_burst_done: bool,
    spawn_accum: f32,
    rng: u64,
}

impl ConfettiSystem {
    pub fn new() -> Self {
        Self {
            pieces: Vec::with_capacity(260),
            active: false,
            elapsed: 0.0,
            second_burst_done: false,
            spawn_accum: 0.0,
            rng: 0x51A7_9E37_4F2B_C813,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active || !self.pieces.is_empty()
    }

    pub fn clear(&mut self) {
        self.active = false;
        self.pieces.clear();
        self.elapsed = 0.0;
        self.second_burst_done = false;
        self.spawn_accum = 0.0;
    }

    pub fn trigger(&mut self, sw: f32, sh: f32, seed: u64) {
        self.pieces.clear();
        self.active = true;
        self.elapsed = 0.0;
        self.second_burst_done = false;
        self.spawn_accum = 0.0;
        self.rng = seed ^ 0xA5A5_5A5A_1234_5678;
        if self.rng == 0 {
            self.rng = 0xCAFE_BABE_1337_0001;
        }

        // Left & right celebration cannons
        self.spawn_cannon(sw * 0.12, sh * 0.78, -PI * 0.34, 0.48, 520.0, 900.0, 56);
        self.spawn_cannon(sw * 0.88, sh * 0.78, -PI * 0.66, 0.48, 520.0, 900.0, 56);
        // Immediate top celebration cascade
        for _ in 0..64 {
            let x = self.rand_range(sw * 0.04, sw * 0.96);
            let y = self.rand_range(-sh * 0.18, sh * 0.18);
            let vx = self.rand_range(-70.0, 70.0);
            let vy = self.rand_range(50.0, 180.0);
            self.push_piece(x, y, vx, vy);
        }
    }

    /// Stop spawning new confetti pieces after 6.5 s so the celebration winds down naturally.
    const SPAWN_STOP_SECONDS: f32 = 6.5;
    /// Smoothly fade out any remaining pieces over the final 1.2 s.
    const FADE_START_SECONDS: f32 = 8.8;
    /// Confetti stops completely 10 s after it triggered.
    pub const MAX_SECONDS: f32 = 10.0;

    pub fn update(&mut self, dt: f32, sw: f32, sh: f32) {
        if !self.active && self.pieces.is_empty() {
            return;
        }
        self.elapsed += dt;

        // Once 10 s passed: stop the celebration completely.
        if self.elapsed >= Self::MAX_SECONDS {
            self.active = false;
            self.pieces.clear();
            return;
        }

        // Secondary twin pop for extra joy
        if self.active && !self.second_burst_done && self.elapsed >= 0.62 {
            self.second_burst_done = true;
            self.spawn_cannon(sw * 0.22, sh * 0.22, -PI * 0.25, 0.9, 220.0, 460.0, 26);
            self.spawn_cannon(sw * 0.78, sh * 0.22, -PI * 0.75, 0.9, 220.0, 460.0, 26);
        }

        // Gentle ongoing confetti rain until SPAWN_STOP_SECONDS, then let remaining pieces drift out
        if self.active && self.elapsed < Self::SPAWN_STOP_SECONDS {
            self.spawn_accum += dt * 22.0;
            while self.spawn_accum >= 1.0 {
                self.spawn_accum -= 1.0;
                if self.pieces.len() < 230 {
                    let x = self.rand_range(sw * 0.03, sw * 0.97);
                    let y = self.rand_range(-24.0, -6.0);
                    let vx = self.rand_range(-42.0, 42.0);
                    let vy = self.rand_range(65.0, 145.0);
                    self.push_piece(x, y, vx, vy);
                }
            }
        } else if self.elapsed >= Self::SPAWN_STOP_SECONDS {
            self.active = false;
        }

        let gravity = 390.0f32;
        let drag_x = (-1.65 * dt).exp();
        let drag_y = (-0.72 * dt).exp();

        for p in &mut self.pieces {
            p.life += dt;
            p.vx *= drag_x;
            p.vy = (p.vy + gravity * dt) * drag_y;
            // Terminal flutter speed so pieces drift gracefully
            if p.vy > 210.0 {
                p.vy = 210.0 + (p.vy - 210.0) * 0.92;
            }
            let sway = (p.life * p.sway_freq + p.sway_phase).sin() * p.sway_amp;
            p.x += (p.vx + sway) * dt;
            p.y += p.vy * dt;
            p.rot += p.rot_speed * dt;
            p.flip += p.flip_speed * dt;
        }

        self.pieces
            .retain(|p| p.life < p.max_life && p.y < sh + 40.0 && p.x > -60.0 && p.x < sw + 60.0);
    }

    pub fn draw_layer(&self, front_layer: bool) {
        let global_fade = if self.elapsed > Self::FADE_START_SECONDS {
            ((Self::MAX_SECONDS - self.elapsed) / (Self::MAX_SECONDS - Self::FADE_START_SECONDS))
                .clamp(0.0, 1.0)
        } else {
            1.0
        };
        if global_fade <= 0.0 {
            return;
        }
        for p in &self.pieces {
            if p.front_layer != front_layer {
                continue;
            }
            let piece_fade = if p.life > p.max_life - 0.8 {
                ((p.max_life - p.life) / 0.8).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let fade = piece_fade * global_fade;
            let flip_cos = p.flip.cos();
            let scale_y = flip_cos.abs().max(0.18);
            // Subtle light shimmer depending on which side of the confetti faces the viewer
            let shade = if flip_cos >= 0.0 { 1.0 } else { 0.78 };
            let col = Color::new(
                (p.color.r * shade).min(1.0),
                (p.color.g * shade).min(1.0),
                (p.color.b * shade).min(1.0),
                p.color.a * fade * if front_layer { 0.94 } else { 0.84 },
            );

            match p.shape {
                ConfettiShape::Circle => {
                    draw_ellipse(
                        p.x,
                        p.y,
                        p.w * 0.5,
                        p.w * 0.5 * scale_y,
                        p.rot,
                        col,
                    );
                }
                ConfettiShape::Diamond => {
                    let hw = p.w * 0.55;
                    let hh = p.h * 0.55 * scale_y;
                    let (s, c) = p.rot.sin_cos();
                    let rot_pt = |lx: f32, ly: f32| vec2(p.x + lx * c - ly * s, p.y + lx * s + ly * c);
                    let top = rot_pt(0.0, -hh);
                    let right = rot_pt(hw, 0.0);
                    let bottom = rot_pt(0.0, hh);
                    let left = rot_pt(-hw, 0.0);
                    draw_triangle(top, right, bottom, col);
                    draw_triangle(top, bottom, left, col);
                }
                ConfettiShape::Rect | ConfettiShape::Ribbon => {
                    let hw = p.w * 0.5;
                    let hh = p.h * 0.5 * scale_y;
                    let (s, c) = p.rot.sin_cos();
                    let rot_pt = |lx: f32, ly: f32| vec2(p.x + lx * c - ly * s, p.y + lx * s + ly * c);
                    let p0 = rot_pt(-hw, -hh);
                    let p1 = rot_pt(hw, -hh);
                    let p2 = rot_pt(hw, hh);
                    let p3 = rot_pt(-hw, hh);
                    draw_triangle(p0, p1, p2, col);
                    draw_triangle(p0, p2, p3, col);
                }
            }
        }
    }

    fn spawn_cannon(
        &mut self,
        ox: f32,
        oy: f32,
        base_angle: f32,
        spread: f32,
        min_speed: f32,
        max_speed: f32,
        count: usize,
    ) {
        for _ in 0..count {
            let ang = base_angle + self.rand_range(-spread, spread);
            let spd = self.rand_range(min_speed, max_speed);
            let vx = ang.cos() * spd;
            let vy = ang.sin() * spd;
            let jx = self.rand_range(-14.0, 14.0);
            let jy = self.rand_range(-14.0, 14.0);
            self.push_piece(ox + jx, oy + jy, vx, vy);
        }
    }

    fn push_piece(&mut self, x: f32, y: f32, vx: f32, vy: f32) {
        let color = PALETTE[(self.next_u64() as usize) % PALETTE.len()];
        let shape_roll = (self.next_u64() % 10) as u8;
        let (shape, w, h) = match shape_roll {
            0..=4 => (
                ConfettiShape::Rect,
                self.rand_range(8.5, 13.5),
                self.rand_range(5.0, 8.5),
            ),
            5..=7 => (
                ConfettiShape::Ribbon,
                self.rand_range(12.0, 17.0),
                self.rand_range(3.5, 5.2),
            ),
            8 => (
                ConfettiShape::Diamond,
                self.rand_range(9.0, 12.5),
                self.rand_range(9.0, 12.5),
            ),
            _ => (
                ConfettiShape::Circle,
                self.rand_range(7.0, 10.5),
                self.rand_range(7.0, 10.5),
            ),
        };
        let front_layer = (self.next_u64() % 100) < 42;
        let rot = self.rand_range(0.0, 2.0 * PI);
        let rot_speed = self.rand_range(-6.5, 6.5);
        let flip = self.rand_range(0.0, 2.0 * PI);
        let flip_speed = self.rand_range(4.5, 11.5);
        let sway_phase = self.rand_range(0.0, 2.0 * PI);
        let sway_freq = self.rand_range(2.2, 4.8);
        let sway_amp = self.rand_range(18.0, 56.0);
        let max_life = self.rand_range(5.0, 8.5);
        self.pieces.push(ConfettiPiece {
            x,
            y,
            vx,
            vy,
            w,
            h,
            rot,
            rot_speed,
            flip,
            flip_speed,
            sway_phase,
            sway_freq,
            sway_amp,
            color,
            shape,
            front_layer,
            life: 0.0,
            max_life,
        });
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn rand_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u64 << 24) as f32)
    }

    fn rand_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.rand_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_confetti_stops_after_ten_seconds() {
        let mut c = ConfettiSystem::new();
        c.trigger(1280.0, 800.0, 42);
        assert!(c.is_active());

        // Simulate 1 second: still active
        for _ in 0..60 {
            c.update(1.0 / 60.0, 1280.0, 800.0);
        }
        assert!(c.is_active());

        // Simulate past 10 seconds total: completely stopped and cleared
        for _ in 0..(9 * 60 + 5) {
            c.update(1.0 / 60.0, 1280.0, 800.0);
        }
        assert!(!c.is_active());
    }
}
