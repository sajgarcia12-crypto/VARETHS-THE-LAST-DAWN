use macroquad::prelude::*;

#[derive(Clone, Copy, Default)]
pub struct Controls {
    pub move_x: f32,
    pub jump_pressed: bool,
}

const JOYSTICK_CENTER: Vec2 = vec2(92.0, 0.0);
const JOYSTICK_RADIUS: f32 = 54.0;
const JUMP_RADIUS: f32 = 43.0;

pub fn read_controls() -> Controls {
    let screen_h = screen_height();
    let center = vec2(JOYSTICK_CENTER.x, screen_h - 92.0);
    let jump_center = vec2(screen_width() - 92.0, screen_h - 92.0);

    let mut controls = Controls::default();

    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        controls.move_x -= 1.0;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        controls.move_x += 1.0;
    }
    controls.jump_pressed = is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Up);

    for touch in touches() {
        let pos = touch.position;
        if pos.distance(center) <= JOYSTICK_RADIUS * 2.0 && pos.x < screen_width() * 0.55 {
            let offset = pos - center;
            controls.move_x = (offset.x / JOYSTICK_RADIUS).clamp(-1.0, 1.0);
        }

        if pos.distance(jump_center) <= JUMP_RADIUS * 1.65
            && touch.phase == TouchPhase::Started
        {
            controls.jump_pressed = true;
        }
    }

    controls
}

pub fn draw_controls() {
    let screen_h = screen_height();
    let center = vec2(JOYSTICK_CENTER.x, screen_h - 92.0);
    let jump_center = vec2(screen_width() - 92.0, screen_h - 92.0);

    draw_circle(center.x, center.y, JOYSTICK_RADIUS, Color::from_rgba(90, 100, 125, 75));
    draw_circle_lines(center.x, center.y, JOYSTICK_RADIUS, 3.0, Color::from_rgba(190, 200, 220, 170));
    draw_circle(center.x, center.y, 19.0, Color::from_rgba(205, 215, 235, 180));

    draw_circle(jump_center.x, jump_center.y, JUMP_RADIUS, Color::from_rgba(105, 70, 95, 150));
    draw_circle_lines(jump_center.x, jump_center.y, JUMP_RADIUS, 3.0, PINK);
    let label = "SALTO";
    let size = measure_text(label, None, 18, 1.0);
    draw_text(label, jump_center.x - size.width / 2.0, jump_center.y + 6.0, 18.0, WHITE);
}
