#![windows_subsystem = "windows"]

use nannou::image;
use nannou::image::{DynamicImage, GenericImageView};
use nannou::prelude::*;
use nannou::rand::{thread_rng, Rng};
use std::env;
use std::process::exit;

const EXPLOSION_DUR: f32 = 0.9; // seconds the explosion plays
const FADE_DUR: f32 = 2.0; // seconds for the logo to fade back in

#[derive(Clone, Copy)]
enum Phase {
    // Seconds remaining before the next missile launches.
    Waiting(f32),
    // Missile flying toward the logo.
    Flying,
    // Explosion playing at the impact point; logo hidden. Holds elapsed seconds.
    Exploding(f32),
    // Logo fading back in. Holds elapsed seconds.
    Respawning(f32),
}

struct Model {
    image: DynamicImage,
    dvd_rect: Rect,
    dvd_vel: Vec2,
    m_pos: Option<Vec2>,
    // Logo opacity, 0.0 (gone) to 1.0 (fully visible).
    logo_alpha: f32,
    phase: Phase,
    // Nose position of the missile.
    missile_pos: Vec2,
    // Facing angle in radians (0 = right, PI = left).
    missile_dir: f32,
    missile_speed: f32,
    impact_pos: Vec2,
}

fn main() {
    let flag = env::args().nth(1).unwrap_or_default();
    if flag.starts_with("/c") || flag.starts_with("/p") {
        println!("Configuration menu and in-window preview are not implemented");
        exit(0);
    }
    nannou::app(model).update(update).run();
}

fn change_color(image: &DynamicImage) -> DynamicImage {
    image.huerotate(thread_rng().gen_range(120..240))
}

fn model(app: &App) -> Model {
    let primary_window_id = app
        .new_window()
        .event(window_event)
        .view(view)
        .fullscreen()
        .visible(false)
        .build()
        .unwrap();

    let primary_window = app.window(primary_window_id).unwrap();
    primary_window.set_cursor_visible(false);

    let img_data = include_bytes!("../assets/dvd_logo.png");
    let image = change_color(&image::load_from_memory(img_data).unwrap().thumbnail(
        app.window_rect().w() as u32 / 6,
        app.window_rect().h() as u32 / 6,
    ));
    let rect = Rect::from_x_y_w_h(
        0.0,
        0.0,
        image.dimensions().0 as f32,
        image.dimensions().1 as f32,
    );

    Model {
        image,
        dvd_rect: rect,
        // Velocity is in pixels per second.
        dvd_vel: Vec2::new(200.0, 200.0),
        m_pos: None,
        logo_alpha: 1.0,
        phase: Phase::Waiting(8.0),
        missile_pos: Vec2::ZERO,
        missile_dir: 0.0,
        missile_speed: 1000.0,
        impact_pos: Vec2::ZERO,
    }
}

fn window_event(app: &App, model: &mut Model, event: WindowEvent) {
    if app.time > 0.1 {
        match event {
            WindowEvent::MouseMoved(pos) => {
                if model.m_pos.is_none() {
                    model.m_pos = Some(pos);
                }
                if model.m_pos.unwrap() != pos {
                    app.quit();
                }
            }
            WindowEvent::MousePressed(..)
            | WindowEvent::KeyPressed(..)
            | WindowEvent::MouseWheel(..) => app.quit(),
            _ => (),
        }
    }
}

fn update(app: &App, model: &mut Model, _update: Update) {
    // Reveal the window only once wgpu has had time to initialize, so the
    // first thing shown is the black frame (no white flash on startup).
    if app.elapsed_frames() == 0 && app.time > 0.2 {
        app.main_window().set_visible(true);
    }

    let win = app.window_rect();
    let dt = app.duration.since_prev_update.secs() as f32;

    // Move and bounce the logo, except while the explosion is playing.
    let exploding = matches!(model.phase, Phase::Exploding(_));
    if !exploding {
        model.dvd_rect = model
            .dvd_rect
            .shift_x(model.dvd_vel.x * dt)
            .shift_y(model.dvd_vel.y * dt);

        if model.dvd_rect.left() <= win.left() {
            model.dvd_vel.x = model.dvd_vel.x.abs();
            model.image = change_color(&model.image);
        } else if model.dvd_rect.right() >= win.right() {
            model.dvd_vel.x = -model.dvd_vel.x.abs();
            model.image = change_color(&model.image);
        }
        if model.dvd_rect.bottom() <= win.bottom() {
            model.dvd_vel.y = model.dvd_vel.y.abs();
            model.image = change_color(&model.image);
        } else if model.dvd_rect.top() >= win.top() {
            model.dvd_vel.y = -model.dvd_vel.y.abs();
            model.image = change_color(&model.image);
        }
    }

    match model.phase {
        Phase::Waiting(t) => {
            model.logo_alpha = 1.0;
            let t = t - dt;
            if t <= 0.0 {
                // Launch from whichever off-screen corner is farthest from
                // the logo, so the missile never pops up right next to it.
                let logo = model.dvd_rect.xy();
                let m = 140.0;
                let corners = [
                    vec2(win.left() - m, win.top() + m),
                    vec2(win.right() + m, win.top() + m),
                    vec2(win.left() - m, win.bottom() - m),
                    vec2(win.right() + m, win.bottom() - m),
                ];
                let start = *corners
                    .iter()
                    .max_by(|a, b| {
                        a.distance_squared(logo)
                            .partial_cmp(&b.distance_squared(logo))
                            .unwrap()
                    })
                    .unwrap();
                let dir = (logo - start).normalize_or_zero();
                model.missile_pos = start;
                model.missile_dir = dir.y.atan2(dir.x);
                model.phase = Phase::Flying;
            } else {
                model.phase = Phase::Waiting(t);
            }
        }
        Phase::Flying => {
            model.logo_alpha = 1.0;
            let target = model.dvd_rect.xy();
            let to = target - model.missile_pos;
            let dist = to.length();
            let dir = if dist > 0.001 { to / dist } else { vec2(1.0, 0.0) };
            model.missile_pos += dir * model.missile_speed * dt;
            model.missile_dir = dir.y.atan2(dir.x);
            let hit_dist = model.dvd_rect.w().max(model.dvd_rect.h()) * 0.5 + 20.0;
            if dist <= hit_dist {
                model.impact_pos = target;
                model.logo_alpha = 0.0;
                model.phase = Phase::Exploding(0.0);
            }
        }
        Phase::Exploding(e) => {
            model.logo_alpha = 0.0;
            let e = e + dt;
            if e >= EXPLOSION_DUR {
                // Respawn the logo somewhere central; it will fade in.
                let nx = thread_rng().gen_range(win.left() * 0.5..win.right() * 0.5);
                let ny = thread_rng().gen_range(win.bottom() * 0.5..win.top() * 0.5);
                model.dvd_rect =
                    Rect::from_x_y_w_h(nx, ny, model.dvd_rect.w(), model.dvd_rect.h());
                model.logo_alpha = 0.0;
                model.phase = Phase::Respawning(0.0);
            } else {
                model.phase = Phase::Exploding(e);
            }
        }
        Phase::Respawning(p) => {
            let p = p + dt;
            model.logo_alpha = (p / FADE_DUR).clamp(0.0, 1.0);
            if p >= FADE_DUR {
                model.logo_alpha = 1.0;
                model.phase = Phase::Waiting(thread_rng().gen_range(5.0..10.0));
            } else {
                model.phase = Phase::Respawning(p);
            }
        }
    }
}

fn draw_missile(draw: &Draw, pos: Vec2, facing: f32, time: f32) {
    let fwd = vec2(facing.cos(), facing.sin());
    let perp = vec2(-fwd.y, fwd.x);
    let l = 95.0_f32; // body length, nose to tail
    let rw = 8.0_f32; // body half-width
    let nose = pos;
    let cone = nose - fwd * 22.0; // base of the nose cone
    let tail = nose - fwd * l;

    // Exhaust flames (drawn first so they sit behind the missile).
    let flick = 0.5 + 0.5 * (time * 38.0).sin();
    let flen = 45.0 + flick * 40.0 + random_f32() * 12.0;
    draw.tri()
        .points(tail + perp * 13.0, tail - perp * 13.0, tail - fwd * flen)
        .color(srgba(1.0, 0.35, 0.05, 0.85));
    draw.tri()
        .points(tail + perp * 9.0, tail - perp * 9.0, tail - fwd * (flen * 0.7))
        .color(srgba(1.0, 0.7, 0.15, 0.9));
    draw.tri()
        .points(tail + perp * 5.0, tail - perp * 5.0, tail - fwd * (flen * 0.42))
        .color(srgba(1.0, 1.0, 0.8, 0.95));

    let fin = srgb(0.45, 0.45, 0.48);

    // Rear tail fins.
    draw.tri()
        .points(tail + fwd * 20.0 + perp * rw, tail + perp * rw, tail + perp * (rw + 15.0))
        .color(fin);
    draw.tri()
        .points(tail + fwd * 20.0 - perp * rw, tail - perp * rw, tail - perp * (rw + 15.0))
        .color(fin);

    // Body.
    draw.quad()
        .points(
            cone + perp * rw,
            cone - perp * rw,
            tail - perp * rw,
            tail + perp * rw,
        )
        .color(srgb(0.78, 0.78, 0.81));

    // Nose cone.
    draw.tri()
        .points(nose, cone + perp * rw, cone - perp * rw)
        .color(srgb(0.7, 0.7, 0.73));

    // Front canard fins.
    let cpos = nose - fwd * 40.0;
    draw.tri()
        .points(cpos + perp * rw, cpos + perp * (rw + 11.0), cpos - fwd * 13.0 + perp * rw)
        .color(fin);
    draw.tri()
        .points(cpos - perp * rw, cpos - perp * (rw + 11.0), cpos - fwd * 13.0 - perp * rw)
        .color(fin);

    // Colored bands near the nose (yellow then brown).
    let b1 = nose - fwd * 30.0;
    draw.quad()
        .points(
            b1 + perp * rw,
            b1 - perp * rw,
            b1 - fwd * 4.0 - perp * rw,
            b1 - fwd * 4.0 + perp * rw,
        )
        .color(srgb(0.85, 0.65, 0.1));
    let b2 = nose - fwd * 36.0;
    draw.quad()
        .points(
            b2 + perp * rw,
            b2 - perp * rw,
            b2 - fwd * 4.0 - perp * rw,
            b2 - fwd * 4.0 + perp * rw,
        )
        .color(srgb(0.5, 0.3, 0.1));
}

fn draw_explosion(draw: &Draw, pos: Vec2, p: f32) {
    let p = p.clamp(0.0, 1.0);

    // Bright initial flash.
    if p < 0.25 {
        let a = (1.0 - p / 0.25) * 0.9;
        draw.ellipse()
            .xy(pos)
            .radius(90.0 + p * 120.0)
            .color(srgba(1.0, 1.0, 0.95, a));
    }

    // Fireball with a hotter core.
    let fb_r = 40.0 + p * 150.0;
    let fb_a = (1.0 - p) * 0.9;
    draw.ellipse()
        .xy(pos)
        .radius(fb_r)
        .color(srgba(1.0, 0.45, 0.1, fb_a));
    draw.ellipse()
        .xy(pos)
        .radius(fb_r * 0.55)
        .color(srgba(1.0, 0.85, 0.3, fb_a));

    // Expanding shockwave ring.
    let ring_r = 60.0 + p * 230.0;
    let ring_a = (1.0 - p) * 0.7;
    draw.ellipse()
        .xy(pos)
        .radius(ring_r)
        .no_fill()
        .stroke_weight(6.0 * (1.0 - p) + 1.0)
        .stroke(srgba(1.0, 0.8, 0.4, ring_a));

    // Flying debris.
    let n = 10;
    for i in 0..n {
        let ang = (i as f32 / n as f32) * TAU + 0.3;
        let spread = 0.6 + 0.4 * (((i * 7) % 5) as f32 / 5.0);
        let d = (50.0 + p * 270.0) * spread;
        let pp = pos + vec2(ang.cos(), ang.sin()) * d;
        let s = (1.0 - p) * 9.0;
        draw.ellipse()
            .xy(pp)
            .radius(s.max(0.0))
            .color(srgba(1.0, 0.5, 0.15, (1.0 - p) * 0.9));
    }
}

fn view(app: &App, model: &Model, frame: Frame) {
    let draw = app.draw();

    // Logo, with fade-in handled by an overlay that thins out as alpha rises.
    if model.logo_alpha > 0.001 {
        let texture = wgpu::Texture::from_image(app, &model.image);
        draw.texture(&texture)
            .xy(model.dvd_rect.xy())
            .wh(model.dvd_rect.wh());
        if model.logo_alpha < 0.999 {
            draw.rect()
                .xy(model.dvd_rect.xy())
                .wh(model.dvd_rect.wh())
                .color(srgba(0.0, 0.0, 0.0, 1.0 - model.logo_alpha));
        }
    }

    if matches!(model.phase, Phase::Flying) {
        draw_missile(&draw, model.missile_pos, model.missile_dir, app.time);
    }

    if let Phase::Exploding(e) = model.phase {
        draw_explosion(&draw, model.impact_pos, e / EXPLOSION_DUR);
    }

    frame.clear(BLACK);
    draw.to_frame(app, &frame).unwrap();
}
