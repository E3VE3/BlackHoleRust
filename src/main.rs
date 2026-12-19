mod controls;
mod physics;

use controls::*;
use macroquad::prelude::*;
use miniquad::conf::{AppleGfxApi, Platform};

const PANEL: f32 = 286.0;
const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
uniform mat4 Model;
uniform mat4 Projection;
varying vec2 uv;
void main() { uv = texcoord; gl_Position = Projection * Model * vec4(position, 1.0); }";

fn window_conf() -> Conf {
    Conf {
        window_title: "BlackHole | Schwarzschild Observatory".to_owned(),
        window_width: 1280,
        window_height: 800,
        high_dpi: true,
        platform: Platform {
            apple_gfx_api: AppleGfxApi::OpenGl,
            ..Default::default()
        },
        ..Default::default()
    }
}

struct Simulation {
    inclination: f32,
    azimuth: f32,
    distance: f32,
    exposure: f32,
    speed: f32,
    mass_millions: f32,
    time: f64,
    paused: bool,
    lensing: bool,
    disk: bool,
    stars: bool,
    high_quality: bool,
}
impl Default for Simulation {
    fn default() -> Self {
        Self {
            inclination: 76.0,
            azimuth: 0.0,
            distance: 28.0,
            exposure: 1.25,
            speed: 8.0,
            mass_millions: 4.3,
            time: 0.0,
            paused: false,
            lensing: true,
            disk: true,
            stars: true,
            high_quality: true,
        }
    }
}

fn panel(s: &mut Simulation, left: f32) {
    draw_rectangle(
        left,
        0.0,
        PANEL,
        screen_height(),
        Color::from_rgba(16, 20, 22, 255),
    );
    draw_line(
        left,
        0.0,
        left,
        screen_height(),
        1.0,
        Color::from_rgba(43, 49, 50, 255),
    );
    let x = left + 22.0;
    label("OBSERVATORY", x, 35.0, 18.0, ACCENT);
    label("Schwarzschild", x, 66.0, 28.0, TEXT);
    label("Non-rotating / a = 0", x, 90.0, 18.0, MUTED);
    let pause = if s.paused { "Resume" } else { "Pause" };
    if button(Rect::new(x, 112.0, 116.0, 34.0), pause, s.paused) {
        s.paused = !s.paused;
    }
    if button(Rect::new(x + 126.0, 112.0, 116.0, 34.0), "Reset", false) {
        *s = Simulation::default();
    }
    label("VIEW", x, 182.0, 17.0, MUTED);
    for (i, (title, angle)) in [("Edge", 88.0), ("Inclined", 76.0), ("Face", 12.0)]
        .iter()
        .enumerate()
    {
        if button(
            Rect::new(x + i as f32 * 83.0, 195.0, 76.0, 30.0),
            title,
            (s.inclination - angle).abs() < 1.0,
        ) {
            s.inclination = *angle;
        }
    }
    let display = format!("{:.0} deg", s.inclination);
    slider(
        x,
        254.0,
        "Inclination",
        &mut s.inclination,
        (1.0, 89.5),
        &display,
    );
    let display = format!("{:.1} Rs", s.distance);
    slider(
        x,
        310.0,
        "Distance",
        &mut s.distance,
        (18.0, 48.0),
        &display,
    );
    let display = format!("{:.2}", s.exposure);
    slider(x, 366.0, "Exposure", &mut s.exposure, (0.2, 3.0), &display);
    let display = format!("{:.1}x", s.speed);
    slider(x, 422.0, "Time rate", &mut s.speed, (0.0, 40.0), &display);
    let display = format!("{:.1} M Msun", s.mass_millions);
    slider(
        x,
        478.0,
        "Mass",
        &mut s.mass_millions,
        (1.0, 20.0),
        &display,
    );
    toggle(x, 535.0, "Gravitational lensing", &mut s.lensing);
    toggle(x, 568.0, "Accretion disk", &mut s.disk);
    toggle(x, 601.0, "Background stars", &mut s.stars);
    toggle(x, 634.0, "Full resolution", &mut s.high_quality);
    let mass = s.mass_millions as f64 * 1e6;
    label(
        &format!("Rs  {:.0} km", physics::radius_km(mass)),
        x,
        683.0,
        18.0,
        TEXT,
    );
    label(
        &format!("Photon sphere  {:.1} Rs", physics::PHOTON_SPHERE),
        x,
        708.0,
        17.0,
        MUTED,
    );
    label(
        &format!("Disk inner edge  {:.0} Rs", physics::ISCO),
        x,
        731.0,
        17.0,
        MUTED,
    );
    label(
        &format!(
            "Orbit at ISCO  {:.0} s",
            std::f64::consts::TAU / physics::orbital_frequency(physics::ISCO)
                * physics::time_unit(mass)
        ),
        x,
        754.0,
        17.0,
        MUTED,
    );
}

#[macroquad::main(window_conf)]
async fn main() {
    for path in [
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "C:/Windows/Fonts/arial.ttf",
    ] {
        if std::path::Path::new(path).exists()
            && let Ok(font) = load_ttf_font(path).await
        {
            controls::set_font(font);
            break;
        }
    }
    let args: Vec<String> = std::env::args().collect();
    let capture = args
        .windows(2)
        .find(|a| a[0] == "--capture")
        .map(|a| a[1].clone());
    let mut s = Simulation::default();
    if let Some(time) = args.windows(2).find(|a| a[0] == "--time") {
        s.time = time[1]
            .parse::<f64>()
            .expect("--time must be a finite non-negative number");
        assert!(
            s.time.is_finite() && s.time >= 0.0,
            "--time must be finite and non-negative"
        );
    }
    if args.iter().any(|a| a == "--no-lensing") {
        s.lensing = false;
    }
    if args.iter().any(|a| a == "--no-disk") {
        s.disk = false;
    }
    if let Some(view) = args.windows(2).find(|a| a[0] == "--view") {
        s.inclination = match view[1].as_str() {
            "face" => 12.0,
            "edge" => 88.0,
            _ => 76.0,
        };
    }
    let shader = load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: include_str!("black_hole.frag"),
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("Resolution", UniformType::Float2),
                UniformDesc::new("Eye", UniformType::Float3),
                UniformDesc::new("Forward", UniformType::Float3),
                UniformDesc::new("Right", UniformType::Float3),
                UniformDesc::new("Up", UniformType::Float3),
                UniformDesc::new("Time", UniformType::Float1),
                UniformDesc::new("Exposure", UniformType::Float1),
                UniformDesc::new("Lensing", UniformType::Float1),
                UniformDesc::new("Disk", UniformType::Float1),
                UniformDesc::new("Stars", UniformType::Float1),
            ],
            ..Default::default()
        },
    )
    .expect("Failed to compile the black hole shader");
    let white = Texture2D::from_rgba8(1, 1, &[255, 255, 255, 255]);
    let mut render = render_target(994, 800);
    render.texture.set_filter(FilterMode::Linear);
    let mut previous_mouse = Vec2::ZERO;
    let mut frames = 0;
    loop {
        // A native minimum size keeps the fixed inspector legible.
        if screen_width() < 900.0 || screen_height() < 780.0 {
            request_new_screen_size(screen_width().max(900.0), screen_height().max(780.0));
        }
        let height = screen_height();
        let scene_width = screen_width() - PANEL;
        let mouse = Vec2::from(mouse_position());
        if frames > 2 && capture.is_none() && mouse.x < scene_width {
            if is_mouse_button_down(MouseButton::Left)
                && !is_mouse_button_pressed(MouseButton::Left)
            {
                let delta = mouse - previous_mouse;
                s.azimuth -= delta.x * 0.005;
                s.inclination = (s.inclination + delta.y * 0.15).clamp(1.0, 89.5);
            }
            s.distance = (s.distance - mouse_wheel().1.clamp(-4.0, 4.0) * 0.7).clamp(18.0, 48.0);
        }
        previous_mouse = mouse;
        if is_key_pressed(KeyCode::Space) {
            s.paused = !s.paused;
        }
        if is_key_pressed(KeyCode::R) {
            s = Simulation::default();
        }
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if !s.paused && capture.is_none() {
            s.time += get_frame_time().min(0.1) as f64 * s.speed as f64;
        }
        let scale = if s.high_quality { 1.0 } else { 0.5 };
        let rw = (scene_width * scale).max(1.0) as u32;
        let rh = (height * scale).max(1.0) as u32;
        if render.texture.width() as u32 != rw || render.texture.height() as u32 != rh {
            render = render_target(rw, rh);
            render.texture.set_filter(FilterMode::Linear);
        }
        let theta = s.inclination.to_radians();
        let eye = vec3(
            theta.sin() * s.azimuth.cos(),
            theta.cos(),
            theta.sin() * s.azimuth.sin(),
        ) * s.distance;
        let forward = -eye.normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward).normalize();
        shader.set_uniform("Resolution", (scene_width, height));
        shader.set_uniform("Eye", eye);
        shader.set_uniform("Forward", forward);
        shader.set_uniform("Right", right);
        shader.set_uniform("Up", up);
        shader.set_uniform("Time", s.time as f32);
        shader.set_uniform("Exposure", s.exposure);
        shader.set_uniform("Lensing", if s.lensing { 1.0f32 } else { 0.0 });
        shader.set_uniform("Disk", if s.disk { 1.0f32 } else { 0.0 });
        shader.set_uniform("Stars", if s.stars { 1.0f32 } else { 0.0 });
        set_camera(&Camera2D {
            render_target: Some(render.clone()),
            ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, rw as f32, rh as f32))
        });
        clear_background(BLACK);
        gl_use_material(&shader);
        draw_texture_ex(
            &white,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(rw as f32, rh as f32)),
                ..Default::default()
            },
        );
        gl_use_default_material();
        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(
            &render.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(scene_width, height)),
                flip_y: true,
                ..Default::default()
            },
        );
        panel(&mut s, scene_width);
        label("BlackHole", 30.0, 47.0, 32.0, TEXT);
        label("SCHWARZSCHILD / NULL GEODESICS", 31.0, 72.0, 16.0, MUTED);
        label(
            &format!("t  {:.1} Rs/c", s.time),
            30.0,
            height - 30.0,
            19.0,
            TEXT,
        );
        label(
            &format!("{} FPS", get_fps()),
            210.0,
            height - 30.0,
            17.0,
            MUTED,
        );
        frames += 1;
        if (capture.is_some() && frames == 8) || is_key_pressed(KeyCode::F12) {
            let path = capture.clone().unwrap_or_else(|| {
                format!(
                    "{}/captures/blackhole-{}.png",
                    env!("CARGO_MANIFEST_DIR"),
                    (get_time() * 1000.0) as u64
                )
            });
            if let Some(parent) = std::path::Path::new(&path)
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
            {
                std::fs::create_dir_all(parent).expect("Could not create screenshot directory");
            }
            get_screen_data().export_png(&path);
            println!("Saved {path}");
            if capture.is_some() {
                break;
            }
        }
        next_frame().await;
    }
}
