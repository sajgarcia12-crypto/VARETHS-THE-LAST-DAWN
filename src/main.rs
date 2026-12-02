mod input;
mod player;
mod world;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "VARETHS: THE LAST DAWN".to_owned(),
        window_width: 960,
        window_height: 540,
        high_dpi: true,
        fullscreen: false,
        sample_count: 1,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut player = player::Player::new();

    loop {
        let delta = get_frame_time().min(1.0 / 30.0);
        let controls = input::read_controls();

        player.update(delta, controls);
        clear_background(Color::from_rgba(18, 20, 29, 255));

        world::draw_world();
        player.draw();
        input::draw_controls();

        draw_text("VARETHS - PROTOTIPO RUST", 20.0, 32.0, 24.0, LIGHTGRAY);
        draw_text("Joystick / A-D o flechas | Saltar / espacio", 20.0, 58.0, 18.0, GRAY);

        next_frame().await;
    }
}
