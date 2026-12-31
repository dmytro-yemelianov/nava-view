//! The whole circle round the hero in one low, wide picture: ahead is its
//! middle, behind are both its ends. A map shows all sides at once, and so
//! does the small picture beside one.
//!
//! It is made of flat strips side by side, each looking its own way and so
//! narrow that nothing in it is stretched. Two strips have the same height at
//! the edge they share, so walls go on from one to the next.

use crate::death;
use crate::hud::Pen;
use crate::hurt::Hurt;
use crate::palette::RAMP_RED;
use crate::render::{draw_room, Camera, Canvas, Frame, Tall};
use crate::view::View;
use crate::{sprites, states};
use nava_scene::{Dir8, Scene};
use std::f32::consts::{PI, TAU};

/// How many strips there are: an eighth of a turn is two of them, so the ways
/// of the compass are at their edges and at their middles.
const STRIPS: usize = 16;

/// The columns of strip `i` in a picture `w` wide.
fn columns(i: usize, w: usize) -> std::ops::Range<usize> {
    i * w / STRIPS..(i + 1) * w / STRIPS
}

/// The column of the way `angle` when the middle looks along `ahead`.
fn column(angle: f32, ahead: f32, w: usize) -> i32 {
    let turn = ((angle - ahead) / TAU + 0.5).rem_euclid(1.0);
    (turn * w as f32) as i32
}

/// The world all round: no hands, and nothing of where the eye leans, as it
/// looks every way at once.
fn draw_world(scene: &Scene, cam: &Camera, view: &View, canvas: &mut Canvas) {
    let (w, h) = (canvas.width, canvas.height);
    let (assets, time) = (view.assets(), view.clock);
    let mut tall = Tall::new(w, h);
    for i in 0..STRIPS {
        let own = columns(i, w);
        let mut c = cam.clone();
        c.angle += ((i as f32 + 0.5) / STRIPS as f32 - 0.5) * TAU;
        c.half_fov = PI / STRIPS as f32;
        let size = (own.len(), h);
        let fr = Frame::new(scene, &c, assets, time, size, (h / 2) as f32);
        let mut strip = Tall::new(own.len(), h);
        let (depth, masked) = draw_room(&fr, &mut strip);
        sprites::draw_all(&fr, &mut strip, &depth, masked);
        for (to, x) in own.enumerate() {
            tall.col(x).copy_from_slice(strip.col(to));
        }
    }
    tall.lay(canvas);
    let whole = Frame::new(scene, cam, assets, time, (w, h), (h / 2) as f32);
    states::finish(&whole, canvas);
}

/// The names of the four ways along the top, north in red, and a small mark
/// at the bottom where ahead is.
fn marks(p: &mut Pen, ahead: f32) {
    let (w, h, u) = (p.c.width as i32, p.c.height as i32, p.unit as i32);
    for (way, name) in [
        (Dir8::N, "N"),
        (Dir8::E, "E"),
        (Dir8::S, "S"),
        (Dir8::W, "W"),
    ] {
        let at = column(way.angle(), ahead, p.c.width) - 4 * u;
        let ink = if way == Dir8::N {
            RAMP_RED * 16 + 11
        } else {
            p.a.c16[15]
        };
        // One behind the hero is half at each end.
        for x in [at - w, at, at + w] {
            p.text(x + u, 2 * u, name, 0);
            p.text(x, u, name, ink);
        }
    }
    for i in 0..4 * u {
        p.rect(w / 2 - i / 2 - u, h - 4 * u + i, i / 2 * 2 + 2 * u, 1, 0);
        p.rect(w / 2 - i / 2, h - 4 * u + i, i / 2 * 2 + 1, 1, p.a.c16[15]);
    }
}

impl View {
    /// Draws all that is round the hero, with the ways named.
    pub fn render_around(&self, canvas: &mut Canvas) {
        let (w, h) = (canvas.width, canvas.height);
        if w < 8 * STRIPS || h < 8 || canvas.pixels.len() < w * h {
            return;
        }
        let Some(scene) = self.scene() else {
            canvas.pixels.fill(0);
            return;
        };
        let unit = (h / 60).max(1);
        let mut cam = self.camera(scene);
        cam.unit = Some(unit);
        cam.mark = None;
        // The edges of this picture are not the hero's sides.
        cam.hurt = Hurt::default();
        if let Some(look) = &scene.hero.engulfed {
            states::engulfed(look, self.assets(), self.clock, canvas);
        } else {
            draw_world(scene, &cam, self, canvas);
        }
        death::gloom(self.assets(), cam.gloom, unit, canvas);
        let a = self.assets();
        marks(&mut Pen { c: canvas, a, unit }, cam.angle);
    }
}
