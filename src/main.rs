use macroquad::prelude::*;

const METAL: Color = Color::new(0.20, 0.21, 0.22, 1.0);
const MARK: Color = Color::new(0.88, 0.87, 0.82, 1.0);
const SKY: Color = Color::new(0.80, 0.56, 0.43, 1.0);
const SEA: Color = Color::new(0.16, 0.20, 0.23, 1.0);

const PITCH_RATE: f32 = 1.0;
const ROLL_RATE: f32 = 1.8;
const YAW_RATE: f32 = 0.4;
const BANK_TURN_RATE: f32 = 0.5;
const SEA_SIZE: f32 = 9000.0;

struct Plane {
    pos: Vec3,
    rot: Quat,
    speed: f32,
}

fn start() -> Plane {
    Plane { pos: vec3(0.0, 120.0, 0.0), rot: Quat::IDENTITY, speed: 90.0 }
}

fn axis(a: KeyCode, b: KeyCode) -> f32 {
    is_key_down(a) as i32 as f32 - is_key_down(b) as i32 as f32
}

fn fly(p: &mut Plane, pitch: f32, roll: f32, yaw: f32, power: f32, dt: f32) {
    p.speed = (p.speed + power * 30.0 * dt).clamp(40.0, 220.0);
    let bank = (p.rot * Vec3::X).y;
    // left of p.rot turns around the world's up (banking makes you turn),
    // right of p.rot turns around the plane's own axes (your controls)
    p.rot = Quat::from_rotation_y(bank * BANK_TURN_RATE * dt)
        * p.rot
        * Quat::from_rotation_x(pitch * PITCH_RATE * dt)
        * Quat::from_rotation_z(-roll * ROLL_RATE * dt)
        * Quat::from_rotation_y(-yaw * YAW_RATE * dt);
    p.rot = p.rot.normalize();
    p.pos += p.rot * vec3(0.0, 0.0, -p.speed * dt);
    if p.pos.y < 2.0 {
        *p = start();
    }
}

fn world(p: &Plane, screen: &RenderTarget) {
    let fwd = p.rot * vec3(0.0, 0.0, -1.0);
    let up = p.rot * Vec3::Y;
    let camera = Camera3D {
        position: p.pos,
        target: p.pos + fwd,
        up,
        fovy: 1.1,
        z_near: 1.0,
        z_far: 20000.0,
        render_target: Some(screen.clone()),
        ..Default::default()
    };
    set_camera(&camera);
    clear_background(SKY);

    draw_plane(vec3(p.pos.x, 0.0, p.pos.z), vec2(SEA_SIZE, SEA_SIZE), None, SEA);
    set_default_camera();

    // the world is drawn tiny and stretched, so the pixels stay chunky... hahaha... chunky.
    let size = vec2(screen_width(), screen_height());
    let params = DrawTextureParams { dest_size: Some(size), flip_y: true, ..Default::default() };
    draw_texture_ex(&screen.texture, 0.0, 0.0, WHITE, params);
}

fn quad(a: Vec2, b: Vec2, c: Vec2, d: Vec2, col: Color) {
    draw_triangle(a, b, c, col);
    draw_triangle(a, c, d, col);
}

fn cockpit(p: &Plane, font: &Font) {
    let (w, h) = (screen_width(), screen_height());
    let at = |x: f32, y: f32| vec2(x * w, y * h);
    quad(at(0.0, 0.0), at(0.04, 0.0), at(0.14, 0.72), at(0.0, 0.78), METAL);
    quad(at(1.0, 0.0), at(0.96, 0.0), at(0.86, 0.72), at(1.0, 0.78), METAL);
    quad(at(0.0, 0.74), at(0.25, 0.66), at(0.25, 1.0), at(0.0, 1.0), METAL);
    quad(at(0.25, 0.66), at(0.75, 0.66), at(0.75, 1.0), at(0.25, 1.0), METAL);
    quad(at(0.75, 0.66), at(1.0, 0.74), at(1.0, 1.0), at(0.75, 1.0), METAL);
    text(font, &format!("speed {:.0}", p.speed), 0.29 * w, 0.85 * h);
    text(font, &format!("alt {:.0}", p.pos.y), 0.65 * w, 0.85 * h);
    let m = at(0.5, 0.45);
    draw_line(m.x - 12.0, m.y, m.x + 12.0, m.y, 2.0, MARK);
    draw_line(m.x, m.y - 6.0, m.x, m.y, 2.0, MARK);
}

fn text(font: &Font, t: &str, x: f32, y: f32) {
    draw_text_ex(t, x, y, TextParams { font: Some(font), font_size: (screen_height() * 0.035) as u16, color: WHITE, ..Default::default() });
}

fn config() -> Conf {
    Conf { window_title: "flight 0.1".into(), window_width: 1280, window_height: 720, ..Default::default() }
}

#[macroquad::main(config)]
async fn main() {
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/font.ttf")).unwrap();
    let mut plane = start();
    let screen = render_target_ex(320, 180, RenderTargetParams { depth: true, ..Default::default() });
    screen.texture.set_filter(FilterMode::Nearest);
    let mut in_menu = true;

    loop {
        if in_menu {
            clear_background(BLACK);
            let h = screen_height();
            text(&font, "flight 0.1", 40.0, h * 0.10);
            text(&font, "made by viztini", 40.0, h * 0.16);
            text(&font, "press enter", 40.0, h * 0.26);
            in_menu = !is_key_pressed(KeyCode::Enter);
        } else {
            let dt = get_frame_time().min(0.05);
            let pitch = axis(KeyCode::S, KeyCode::W);
            let roll = axis(KeyCode::D, KeyCode::A);
            let yaw = axis(KeyCode::E, KeyCode::Q);
            let power = axis(KeyCode::LeftShift, KeyCode::LeftControl);
            fly(&mut plane, pitch, roll, yaw, power, dt);

            if is_key_pressed(KeyCode::Escape) {
                in_menu = true;
            }

            world(&plane, &screen);
            cockpit(&plane, &font);
        }
        next_frame().await
    }
}
