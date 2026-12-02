mod input;
mod intro;
mod menu;
mod player;
mod save;
mod world;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "VARETHS: THE LAST DAWN - PRE-ALFA".to_owned(),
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
    let mut intro_scene: Option<intro::Intro> = None;
    let mut active_slot: usize = 0;
    let mut in_game = false;
    let mut save_timer = 0.0_f32;

    loop {
        let delta = get_frame_time().min(1.0 / 30.0);

        if let Some(cinematic) = intro_scene.as_mut() {
            let finished = cinematic.update(delta);
            cinematic.draw();

            if finished {
                intro_scene = None;
                player = player::Player::new();
                let _ = save::save_slot(active_slot, save::SlotSave::fresh()).await;
                save_timer = 0.0;
                in_game = true;
            }
        } else if in_game {
            if is_key_pressed(KeyCode::Escape) || pause_button_pressed() {
                let position = player.position();
                let _ = save::save_slot(active_slot, save::SlotSave {
                    player_x: position.x,
                    player_y: position.y,
                    intro_seen: true,
                }).await;
                in_game = false;
                menu.refresh_slots().await;
            } else {
                let controls = input::read_controls();
                player.update(delta, controls);
                save_timer += delta;

                // Autosave each active slot independently.
                if save_timer >= 5.0 {
                    let position = player.position();
                    let _ = save::save_slot(active_slot, save::SlotSave {
                        player_x: position.x,
                        player_y: position.y,
                        intro_seen: true,
                    }).await;
                    save_timer = 0.0;
                }
            }

            clear_background(Color::from_rgba(18, 20, 29, 255));
            world::draw_world();
            player.draw();
            input::draw_controls();
            draw_text("VARETHS - PRE-ALFA", 20.0, 32.0, 24.0, LIGHTGRAY);
            draw_text("MUEVETE Y EXPLORA", 20.0, 58.0, 16.0, GRAY);
            let pause = pause_button_rect();
            draw_rectangle(pause.x, pause.y, pause.w, pause.h, Color::from_rgba(25, 36, 50, 220));
            draw_rectangle_lines(pause.x, pause.y, pause.w, pause.h, 1.5, Color::from_rgba(190, 205, 215, 220));
            draw_text("PAUSA", pause.x + 19.0, pause.y + 24.0, 16.0, WHITE);
        } else {
            clear_background(BLACK);
            if let menu::MenuAction::StartGame(slot) = menu.update().await {
                active_slot = slot;
                if let Some(data) = save::load_slot(slot).await {
                    player = player::Player::new();
                    player.set_position(vec2(data.player_x, data.player_y));
                    in_game = true;
                } else {
                    intro_scene = Some(intro::Intro::new());
                }
            }
            menu.draw();
        }

        next_frame().await;
    }
}

fn pause_button_rect() -> Rect {
    Rect::new(screen_width() - 112.0, 16.0, 96.0, 36.0)
}

fn pause_button_pressed() -> bool {
    let button = pause_button_rect();
    if is_mouse_button_pressed(MouseButton::Left) && button.contains(mouse_position().into()) {
        return true;
    }
    touches().iter().any(|touch| {
        touch.phase == TouchPhase::Started && button.contains(touch.position)
    })
}
