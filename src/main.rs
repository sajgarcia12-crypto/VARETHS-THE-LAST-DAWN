mod input;
mod menu;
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
    let mut menu = menu::Menu::new().await;
    let mut player = player::Player::new();
    let mut in_game = false;

    loop {
        let delta = get_frame_time().min(1.0 / 30.0);

        if in_game {
            if is_key_pressed(KeyCode::Escape) {
                in_game = false;
            } else {
                let controls = input::read_controls();
                player.update(delta, controls);
            }

            clear_background(Color::from_rgba(18, 20, 29, 255));
            world::draw_world();
            player.draw();
            input::draw_controls();
            draw_text("VARETHS - PROTOTIPO", 20.0, 32.0, 24.0, LIGHTGRAY);
            draw_text("ESC: VOLVER AL MENU", 20.0, 58.0, 18.0, GRAY);
        } else {
            clear_background(BLACK);
            if let menu::MenuAction::StartGame(_slot) = menu.update().await {
                player = player::Player::new();
                in_game = true;
            }
            menu.draw();
        }

        next_frame().await;
    }
}
